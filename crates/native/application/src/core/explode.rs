//! `cad.entities.explode` v1 (docs/adr/0302, Patlat): objects named by their persistent ids broken one level, as one
//! undo step “Patlat”. The pieces are the shared core's (`ops::explode::explode_entity`, a block's `Blocks::explode`),
//! written through `cad.entities.edit`'s `explode` operation ([`crate::edit`]); the Patlat tool, the headless server,
//! Python and MCP run it. The shared cases are `fixtures/commands/v1/cad.entities.explode.json` and its `.curves`
//! and `.z` files.
//!
//! An item of an associative array (docs/adr/0300) brings its whole array: every item's insert is exploded and the
//! array is removed in the same step, so its objects are independent. A dimension without its own text writes its
//! value as the project shows it (`Format::dimension`). Its pieces lie in the plane its points share; when they share
//! none, its Zs are its values, not a plane: its pieces are in plan and Patlat says so (`elevation_lost`,
//! docs/adr/9407 decision 26).

use std::collections::HashSet;

use kentos_commands::{
    ArrayId, CommandResult, CommandWarning, EditOperation, EntitiesEdit, EntitiesEditPlan,
    EntitiesEdited, EntitiesExplode, Entity, EntityEdit, ExplodeDensity, LayerNodeType,
    MAX_EXPLODE_VERTICES,
};
use kentos_domain::{Document, Uuid};
use kentos_geometry_core::api::json::Json;
use kentos_geometry_core::block::Blocks;
use kentos_geometry_core::entity::{Entity as CoreEntity, dimension_geom};
use kentos_geometry_core::geom::dimension::layout_dimension;
use kentos_geometry_core::ops::curve_cuts::Cut;
use kentos_geometry_core::ops::explode::{Density, dimension_plane, explode_with};
use kentos_geometry_core::store::Store;
use kentos_project::format::Format;

use crate::ExecutionContext;
use crate::blocks::core_entity;
use crate::checks::{self, Stop, error};
use crate::codes;
use crate::edit;
use crate::geometry::{drawing_font, edit_geometry, shape};
use crate::trim::relay;

/// What the check gives: the edit, its warnings, and the arrays the exploded items empty.
struct Checked {
    change: EntitiesEdit,
    warnings: Vec<CommandWarning>,
    arrays: Vec<ArrayId>,
}

/// A dimension's measured value as the project shows it: what its exploded text says when it has none of its own.
fn value_text(e: &Entity, f: &Format) -> String {
    let Entity::Dimension(d) = e else {
        return String::new();
    };
    if d.text.as_deref().is_some_and(|t| !t.is_empty()) {
        return String::new();
    }
    let s = shape(e);
    let Some(l) = dimension_geom(&s).and_then(|g| layout_dimension(&g)) else {
        return String::new();
    };
    f.dimension(l.prefix, l.unit, l.value)
}

/// A block's object exploded from the insert `from` (docs/adr/0144): an `add` with the object's own layer when the
/// drawing has it as a layer (else the insert's), its colour and line weight (the insert's when it has none: the
/// core gives them), its attributes and label.
fn block_piece(
    doc: &Document,
    from: &str,
    geometry: kentos_commands::EntityGeometry,
    piece: &CoreEntity,
) -> EntityEdit {
    let field = |name: &str| piece.rest.iter().find(|(k, _)| k == name).map(|(_, v)| v);
    let text = |name: &str| match field(name) {
        Some(Json::Str(s)) => Some(s.clone()),
        _ => None,
    };
    let layer_id = text("layerId").filter(|id| {
        doc.layers()
            .get(id)
            .is_some_and(|n| n.kind == LayerNodeType::Layer)
    });
    let line_weight = match field("lineWeight") {
        Some(Json::Num(w)) => Some(*w),
        _ => None,
    };
    let attrs = match field("attrs") {
        Some(Json::Obj(fields)) => Some(
            fields
                .iter()
                .filter_map(|(k, v)| match v {
                    Json::Str(s) => Some((k.clone(), s.clone())),
                    _ => None,
                })
                .collect(),
        ),
        _ => None,
    };
    EntityEdit::Add {
        from: from.to_owned(),
        geometry,
        keep_data: None,
        layer_id,
        color: text("color"),
        line_weight,
        attrs,
        label: text("label"),
    }
}

/// The ids to explode: the input's, then the other items of every associative array one of them is an item of,
/// in the arrays' order; and those arrays.
fn with_arrays(doc: &Document, uids: &[String]) -> (Vec<String>, Vec<ArrayId>) {
    let mut all: Vec<String> = uids.to_vec();
    let mut seen: HashSet<String> = uids.iter().cloned().collect();
    let mut arrays = Vec::new();
    for uid in uids {
        let Some((array, _)) = Uuid::parse_str(uid).ok().and_then(|u| doc.array_of_item(u)) else {
            continue;
        };
        if arrays.contains(&array.id) {
            continue;
        }
        arrays.push(array.id);
        for item in &array.items {
            if let Some(u) = item.uid {
                let text = Uuid::from_bytes(u.0).to_string();
                if seen.insert(text.clone()) {
                    all.push(text);
                }
            }
        }
    }
    (all, arrays)
}

/// The density an exploded curve takes (docs/adr/0308), checked.
fn density(d: Option<ExplodeDensity>) -> Result<Option<Density>, Stop> {
    let bad = |message: &str, path: &str| {
        Stop::failed(error(
            codes::INVALID_DENSITY,
            message.to_owned(),
            Some(path.into()),
        ))
    };
    Ok(match d {
        None => None,
        Some(ExplodeDensity::Count { segments }) => {
            if !(1..=MAX_EXPLODE_VERTICES).contains(&segments) {
                return Err(bad(
                    "Bölüm sayısı 1 ile 100 000 arasında olmalı.",
                    "density.segments",
                ));
            }
            Some(Density::Count(segments))
        }
        Some(ExplodeDensity::Step { length }) => {
            if !(length > 0.0 && length.is_finite()) {
                return Err(bad(
                    "Aralık sıfırdan büyük bir sayı olmalı.",
                    "density.length",
                ));
            }
            Some(Density::Step(length))
        }
        Some(ExplodeDensity::Deviation { tolerance }) => {
            if !(tolerance > 0.0 && tolerance.is_finite()) {
                return Err(bad(
                    "Sapma sıfırdan büyük bir sayı olmalı.",
                    "density.tolerance",
                ));
            }
            Some(Density::Deviation(tolerance))
        }
    })
}

/// Whether `e` is a curve Patlat turns into one polyline, its data kept (docs/adr/0308).
fn curve(e: &Entity) -> bool {
    matches!(
        e,
        Entity::Circle(_)
            | Entity::Arc(_)
            | Entity::Ellipse(_)
            | Entity::Spline(_)
            | Entity::Nurbs(_)
    )
}

/// The checks in the contract's order, and the edit they make.
fn check(doc: &Document, store: Option<&Store>, input: &EntitiesExplode) -> Result<Checked, Stop> {
    checks::uids(&input.uids, "Patlatılacak nesne verilmedi.")?;
    let density = density(input.density)?;
    checks::revision(doc, input.expected_revision.as_deref())?;
    let (all, arrays) = with_arrays(doc, &input.uids);
    let found = checks::named(doc, &all)?;
    let (open, locked) = checks::skip_locked(doc, found)?;
    let f = Format::of(doc.settings());
    let font = drawing_font(doc.settings().drawing_font);
    // The attributes as their definitions say, whichever show now (docs/adr/9510): a hidden value is not lost.
    let store = store.filter(|_| doc.settings().attribute_display.is_none());
    let own_blocks: Option<Blocks> = store
        .is_none()
        .then(|| crate::blocks::core_blocks_in(doc.blocks(), font));
    let blocks = store.map_or_else(|| own_blocks.as_ref(), |s| Some(s.blocks()));
    let mut changes = Vec::new();
    let mut not: Option<(usize, String)> = None;
    let mut skipped = 0;
    let mut walls_made_plain = 0;
    let mut openings_made_plain = 0;
    let mut arcs_as_nurbs = 0;
    let mut arcs_sampled = 0;
    let mut dimensions_in_plan = 0;
    for (at, slot, e, uid) in open {
        if let Entity::Insert(i) = e
            && crate::blocks::contains_space_separator(doc, i.block)
        {
            return Err(Stop::failed(error(codes::NOT_EXPLODABLE,
                "Blok mahal ayırıcı verisi içeriyor; sınır rolünü kaybetmemek için patlatılmadı. Ayırıcıları bağımsız çizimde tutun.".into(),
                Some(format!("uids[{at}]")))));
        }
        // A wall goes as it is drawn, joined with the walls round it (docs/adr/0340 §5).
        if let Entity::Wall(w) = e {
            let Some(pieces) = crate::walls::joined_pieces(doc, slot, w) else {
                skipped += 1;
                not.get_or_insert((
                    at,
                    "Duvar çizilemiyor: bir yayı duvarın kalınlığından dar.".into(),
                ));
                continue;
            };
            changes.push(EntityEdit::Remove { uid: uid.clone() });
            for piece in pieces {
                let Some(geometry) = edit_geometry(piece.shape.clone()) else {
                    continue;
                };
                changes.push(EntityEdit::Add {
                    from: uid.clone(),
                    geometry,
                    keep_data: None,
                    layer_id: None,
                    color: piece.color.clone(),
                    line_weight: piece.line_weight,
                    attrs: None,
                    label: None,
                });
            }
            walls_made_plain += 1;
            continue;
        }
        // An opening goes as its symbol's plain pieces (docs/adr/0341 §3).
        if let Entity::Opening(o) = e {
            changes.push(EntityEdit::Remove { uid: uid.clone() });
            let place: Vec<kentos_geometry_core::Vec2> = o
                .opening
                .place
                .iter()
                .map(|q| kentos_geometry_core::Vec2::new(q.x, q.y))
                .collect();
            let spec = kentos_formats::openings::spec(&o.opening);
            for piece in kentos_geometry_core::geom::opening::symbol(&place, &spec) {
                if let Some(geometry) = edit_geometry(piece) {
                    changes.push(EntityEdit::add(uid.clone(), geometry, None));
                }
            }
            openings_made_plain += 1;
            continue;
        }
        let insert = matches!(e, Entity::Insert(_));
        // A dimension with Zs its points do not share: its pieces are drawn in plan (docs/adr/9407 decision 26).
        let mut in_plan = false;
        let cut = match (e, blocks) {
            (Entity::Insert(_), Some(blocks)) => {
                let (cut, n, sampled) = blocks.explode_counted(&core_entity(e));
                if matches!(cut, Cut::Pieces(_)) {
                    arcs_as_nurbs += n;
                    arcs_sampled += sampled;
                }
                cut
            }
            _ => {
                let s = shape(e);
                in_plan =
                    matches!(e, Entity::Dimension(_)) && s.has_z() && dimension_plane(&s).is_none();
                explode_with(&s, &value_text(e, &f), font, density)
            }
        };
        match cut {
            Cut::Error(message) => {
                skipped += 1;
                not.get_or_insert((at, message));
            }
            Cut::Pieces(pieces) => {
                dimensions_in_plan += usize::from(in_plan);
                changes.push(EntityEdit::Remove { uid: uid.clone() });
                for piece in pieces {
                    let Some(geometry) = edit_geometry(piece.shape.clone()) else {
                        continue;
                    };
                    changes.push(if insert {
                        block_piece(doc, uid, geometry, &piece)
                    } else {
                        // A curve's one polyline is the same thing drawn otherwise: its data go with it.
                        EntityEdit::add(uid.clone(), geometry, curve(e).then_some(true))
                    });
                }
            }
        }
    }
    if changes.is_empty() {
        let (at, message) = not.unwrap_or((0, "Patlatılacak bir nesne yok.".into()));
        return Err(Stop::failed(error(
            codes::NOT_EXPLODABLE,
            message,
            Some(format!("uids[{at}]")),
        )));
    }
    let mut warnings: Vec<CommandWarning> = locked.into_iter().collect();
    if walls_made_plain > 0 {
        warnings.push(CommandWarning {
            code: codes::SEMANTICS_LOST.into(),
            message: format!(
                "{walls_made_plain} duvar düz çizgiler ve taramalar oldu: stili, bileşenleri, katı, yüksekliği ve birleşimleri artık taşınmıyor; komşu duvarlar onlarla birleşmez."
            ),
            path: Some("uids".into()),
        });
    }
    if openings_made_plain > 0 {
        warnings.push(CommandWarning {
            code: codes::SEMANTICS_LOST.into(),
            message: format!(
                "{openings_made_plain} açıklık düz çizgiler ve yaylar oldu: türü, numarası, yükseklikleri ve duvarına bağı artık taşınmıyor; duvarı onun yerinde kapanır."
            ),
            path: Some("uids".into()),
        });
    }
    if arcs_as_nurbs > 0 {
        // A path with arcs under unequal factors is an exact NURBS now (docs/adr/1008): its vertices are not edited
        // as a polyline's any more.
        warnings.push(CommandWarning {
            code: codes::SEMANTICS_LOST.into(),
            message: format!(
                "{arcs_as_nurbs} yaylı çoklu çizgi eşit olmayan ölçek altında kesin NURBS oldu: eğrisi aynı, ama köşe düzenlemesi yerine NURBS düzenlemesi (denetim noktaları) kullanılır."
            ),
            path: Some("uids".into()),
        });
    }
    if arcs_sampled > 0 {
        // A closed, wide or tilted path with arcs under unequal factors has no exact form here (docs/adr/1008): drawn as
        // vertices within 0.1 mm of its elliptic arcs, said.
        warnings.push(CommandWarning {
            code: codes::CURVES_APPROXIMATED.into(),
            message: format!(
                "{arcs_sampled} kapalı, genişlikli ya da kotlu yaylı yol eşit olmayan ölçek altında eliptik yaylarına 0,1 mm içinde köşelerle yazıldı; yayları kesin değil."
            ),
            path: Some("uids".into()),
        });
    }
    if dimensions_in_plan > 0 {
        // Its Zs are its values, a slope's two elevations, not a plane (docs/adr/9407 decision 26): its value stays in
        // its text, its Zs go.
        warnings.push(CommandWarning {
            code: codes::ELEVATION_LOST.into(),
            message: format!(
                "{dimensions_in_plan} ölçünün iki noktası aynı kotta değil: parçaları kotsuz yazıldı, ölçünün kotları korunmadı. Kotlar gerekiyorsa ölçüyü patlatmayın."
            ),
            path: Some("uids".into()),
        });
    }
    if let Some((_, message)) = not {
        warnings.push(CommandWarning {
            code: codes::NOT_EXPLODABLE.into(),
            message: format!("{skipped} nesne patlatılamadığı için atlandı: {message}"),
            path: Some("uids".into()),
        });
    }
    Ok(Checked {
        change: EntitiesEdit {
            operation: EditOperation::Explode,
            changes,
            mixed_dimensions: None,
            expected_revision: None,
        },
        warnings,
        arrays,
    })
}

/// `cad.entities.explode` v1: Patlat.
pub mod entities_explode {
    use super::*;

    pub fn validate(cx: &ExecutionContext<'_>, input: &EntitiesExplode) -> CommandResult<()> {
        match check(cx.doc, cx.store, input) {
            Ok(checked) => CommandResult::Completed {
                output: (),
                warnings: checked.warnings,
            },
            Err(stop) => stop.into(),
        }
    }

    pub fn plan(
        cx: &ExecutionContext<'_>,
        input: &EntitiesExplode,
    ) -> CommandResult<EntitiesEditPlan> {
        plan_in(cx.doc, cx.store, input)
    }

    /// [`plan`] over the document and, when the host has one, its store (the Patlat tool's preview).
    pub fn plan_in(
        doc: &Document,
        store: Option<&Store>,
        input: &EntitiesExplode,
    ) -> CommandResult<EntitiesEditPlan> {
        match check(doc, store, input) {
            Ok(checked) => match edit::plan_in(doc, &checked.change) {
                CommandResult::Completed { output, warnings } => CommandResult::Completed {
                    output,
                    warnings: [checked.warnings, warnings].concat(),
                },
                other => relay(other),
            },
            Err(stop) => stop.into(),
        }
    }

    pub fn execute(
        cx: &mut ExecutionContext<'_>,
        input: EntitiesExplode,
    ) -> CommandResult<EntitiesEdited> {
        crate::call::recorded(
            cx,
            kentos_commands::CAD_ENTITIES_EXPLODE,
            kentos_commands::CAD_ENTITIES_EXPLODE_VERSION,
            input,
            |cx, input| {
                let checked = match check(cx.doc, cx.store, &input) {
                    Ok(checked) => checked,
                    Err(stop) => return stop.into(),
                };
                match edit::execute(cx, checked.change) {
                    CommandResult::Completed { output, warnings } => {
                        // In the same step: the arrays whose items came apart are gone.
                        for id in checked.arrays {
                            cx.doc.remove_array(id);
                        }
                        CommandResult::Completed {
                            output,
                            warnings: [checked.warnings, warnings].concat(),
                        }
                    }
                    other => relay(other),
                }
            },
        )
    }
}
