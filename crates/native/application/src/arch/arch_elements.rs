//! `cad.grids.create`, `cad.columns.create`, `cad.stairs.create`, `cad.ramps.create`, `cad.railings.create` (docs/adr/8045
//! §3) and `cad.beams.create` (docs/adr/8041
//! §1) v1 (docs/adr/0343 §4, plan/cad.md
//! `CAD-ARCH-31`–`36`): grids, columns, stairs and ramps on a named layer, each call one undo step named for its kind
//! (“Aks”, “Kolon”, “Merdiven”, “Rampa”). The tools preview the plan's objects and write through `execute`; Python and
//! an agent give the same points and values and get the same objects. The shared cases are
//! `fixtures/commands/v1/cad.{grids,columns,stairs,ramps}.create.json`.
//!
//! The checks, in order (the first that fails answers): 1. at least one object (`no_objects`), at most
//! `MAX_ARCH_ELEMENTS` (the kind's `invalid_…`); 2. each object in the input's order: its numbers (`not_finite`), its
//! grids (columns: `invalid_uid`, `entity_not_found`, `not_a_grid`, `grids_parallel`), its fields (the kind's
//! `invalid_…`), its level (`level_not_found`); 3. the line weight; 4. the expected revision; 5. the layer; 6. the
//! attributes. How a stair's or a ramp's fields fit are warnings, never a refusal.
//!
//! A stair may be drawn from its height (docs/adr/0704 §1): its risers given or as many as keep each under its highest
//! riser, each `height / risers` high; its cut from a cut height; its walking line fitted to end at its last riser.
//! The stored stair is as before: its points (fitted), its risers, their height and its cut.
//!
//! A grid system (docs/adr/0707) writes its two families of grids and, if asked, a column at every crossing tied to
//! its two grids, in the same step: the grids get their persistent ids before they are written so that the columns
//! can name them. A curved one (docs/adr/0725 §1) its radial grids and its arcs, and their columns, so.

use std::collections::BTreeMap;

use kentos_commands::{
    ArchInfo, BeamsCreate, BeamsCreated, BeamsPlan, ColumnEntity, ColumnFields, ColumnsCreate,
    ColumnsCreated, ColumnsPlan, CommandResult, CommandWarning, Entity, EntityBase, GridEntity,
    GridFields, GridSystem, GridsCreate, GridsCreated, GridsPlan, RadialGridSystem, RailingsCreate,
    RailingsCreated, RailingsPlan, RampEntity, RampFields, RampsCreate, RampsCreated, RampsPlan,
    RoofsCreate, RoofsCreated, RoofsPlan, SeriesSide, StairEntity, StairFields, StairsCreate,
    StairsCreated, StairsPlan, SystemColumns, Vec2,
};
use kentos_domain::arch_follow;
use kentos_domain::{Document, Uuid};
use kentos_geometry_core::geom::arch;

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
use crate::codes;
#[path = "arch_elements/lintels.rs"]
mod lintels;
pub use lintels::{LINTEL_BEARING, LINTEL_HEIGHT, lintel_over};

pub const GRID_STEP: &str = "Aks";
pub const COLUMN_STEP: &str = "Kolon";
pub const STAIR_STEP: &str = "Merdiven";
pub const RAMP_STEP: &str = "Rampa";
/// A beam's undo step (docs/adr/8041 §1).
pub const BEAM_STEP: &str = "Kiriş";
/// The undo step's name of `cad.roofs.create` (docs/adr/8044 §1).
pub const ROOF_STEP: &str = "Çatı";
/// The undo step's name of `cad.railings.create` (docs/adr/8045 §3).
pub const RAILING_STEP: &str = "Korkuluk";

pub(crate) use crate::checks::fail;

type Attrs = Option<BTreeMap<String, String>>;
/// The warnings and the objects as they would be stored, their `id` 0.
type Checked = (Vec<CommandWarning>, Vec<Entity>);
/// An object made: where the input names it, its attributes, and how it is built on its base.
type Made = (String, Attrs, Box<dyn FnOnce(EntityBase) -> Entity>);

/// The kind's `invalid_…` for fields that make none, the field under `path`.
fn valid(problem: Option<(String, String)>, code: &str, path: &str) -> Result<(), Stop> {
    match problem {
        Some((field, words)) => Err(fail(code, words, &format!("{path}.{field}"))),
        None => Ok(()),
    }
}

pub(crate) fn grid_valid(g: &GridFields, path: &str) -> Result<(), Stop> {
    valid(g.problem(), codes::INVALID_GRID, path)
}

pub(crate) fn column_valid(c: &ColumnFields, path: &str) -> Result<(), Stop> {
    valid(c.problem(), codes::INVALID_COLUMN, path)
}

pub(crate) fn stair_valid(s: &StairFields, path: &str) -> Result<(), Stop> {
    valid(s.problem(), codes::INVALID_STAIR, path)?;
    // How its turns hold their winders (docs/adr/8045 §1): their zones in their flights and apart.
    if s.winders.is_some()
        && let kentos_geometry_core::entity::Shape::Stair { pts, stair } =
            kentos_formats::arch_elements::core_stair(s)
        && let Some(why) = kentos_geometry_core::geom::arch::winder_problem(&pts, &stair)
    {
        return Err(fail(codes::INVALID_STAIR, why, &format!("{path}.winders")));
    }
    Ok(())
}

pub(crate) fn ramp_valid(r: &RampFields, path: &str) -> Result<(), Stop> {
    valid(r.problem(), codes::INVALID_RAMP, path)
}

fn finite_each(values: &[(Option<f64>, &str, &str)], path: &str) -> Result<(), Stop> {
    for (v, field, name) in values {
        if let Some(x) = v {
            checks::finite(
                *x,
                name,
                "Sonlu bir sayı verin.",
                &format!("{path}.{field}"),
            )?;
        }
    }
    Ok(())
}

fn points(pts: &[Vec2], path: &str) -> Result<(), Stop> {
    for (k, p) in pts.iter().enumerate() {
        checks::point(
            *p,
            &format!("{}. noktanın", k + 1),
            &format!("{path}.pts[{k}]"),
        )?;
    }
    Ok(())
}

/// The stair's warnings: the core's checks (`stair_short`, `stair_long`, `stair_step_rule`) and, its level's height
/// known, `stair_rise_level`.
pub fn stair_warnings(doc: &Document, s: &StairFields, path: &str) -> Vec<CommandWarning> {
    let shape = kentos_formats::arch_elements::core_stair(s);
    let kentos_geometry_core::entity::Shape::Stair { pts, stair } = &shape else {
        return Vec::new();
    };
    let mut out: Vec<CommandWarning> = arch::stair_checks(pts, stair)
        .into_iter()
        .map(|c| CommandWarning {
            code: c.code.into(),
            message: c.words,
            path: Some(path.into()),
        })
        .collect();
    let height = s.arch.level.as_deref().and_then(|id| {
        doc.settings()
            .arch
            .as_ref()
            .and_then(|a| a.levels.iter().find(|l| l.id == id))
            .and_then(|l| l.height)
    });
    if let Some(h) = height {
        let rise = f64::from(s.risers) * s.riser_height;
        if (rise - h).abs() > 1e-3 {
            out.push(CommandWarning {
                code: codes::STAIR_RISE_LEVEL.into(),
                message: format!(
                    "{} rıht × {} m = {} m; katın yüksekliği {} m. Rıht sayısını ya da yüksekliğini düzeltin.",
                    s.risers,
                    kentos_geometry_core::display::fixed(s.riser_height, 3),
                    kentos_geometry_core::display::fixed(rise, 3),
                    kentos_geometry_core::display::fixed(h, 3)
                ),
                path: Some(path.into()),
            });
        }
    }
    out
}

/// The ramp's warnings: `ramp_slope_mismatch`, `ramp_no_run`.
pub fn ramp_warnings(r: &RampFields, path: &str) -> Vec<CommandWarning> {
    let shape = kentos_formats::arch_elements::core_ramp(r);
    let kentos_geometry_core::entity::Shape::Ramp { pts, ramp } = &shape else {
        return Vec::new();
    };
    arch::ramp_checks(pts, ramp)
        .into_iter()
        .map(|c| CommandWarning {
            code: c.code.into(),
            message: c.words,
            path: Some(path.into()),
        })
        .collect()
}

/// The grid with persistent id `uid`, at `path`: `invalid_uid`, `entity_not_found`, `not_a_grid`.
pub(crate) fn grid_named(doc: &Document, uid: &str, path: &str) -> Result<GridFields, Stop> {
    if !checks::is_uid_text(uid) {
        return Err(fail(
            codes::INVALID_UID,
            format!(
                "“{uid}” geçerli bir nesne kimliği değil; küçük harfli, tireli bir UUID verin."
            ),
            path,
        ));
    }
    let found = kentos_domain::Uuid::parse_str(uid)
        .ok()
        .and_then(|u| doc.slot_of(u))
        .and_then(|s| doc.get(s));
    match found {
        None => Err(fail(
            codes::ENTITY_NOT_FOUND,
            format!("“{uid}” kimlikli nesne çizimde yok. Var olan bir aksın kimliğini verin."),
            path,
        )),
        Some(Entity::Grid(g)) => Ok(*g.grid.clone()),
        Some(_) => Err(fail(
            codes::NOT_A_GRID,
            "Nesne aks değil; kolon yalnız iki aksın kesişimine bağlanır.".into(),
            path,
        )),
    }
}

/// A column settled on two grids named at `path`: `grids_parallel` when they do not cross.
pub(crate) fn settled_on(
    doc: &Document,
    mut c: ColumnFields,
    has_at: bool,
    path: &str,
) -> Result<ColumnFields, Stop> {
    if let Some(ids) = c.grids.clone() {
        if ids.len() != 2 || ids[0] == ids[1] {
            return Err(fail(
                codes::INVALID_COLUMN,
                "Kolon iki ayrı aksın kesişimine bağlanır; iki aks kimliği verin.".into(),
                &format!("{path}.grids"),
            ));
        }
        let a = grid_named(doc, &ids[0], &format!("{path}.grids[0]"))?;
        grid_named(doc, &ids[1], &format!("{path}.grids[1]"))?;
        if !has_at && a.pts.len() == 2 {
            c.at = a.pts[0];
        }
        c = doc.column_settled(&c);
        if c.broken.is_some() {
            return Err(fail(
                codes::GRIDS_PARALLEL,
                "İki aks kesişmiyor (paralel ya da yayları ayrık); kolon onların kesişimine konamaz."
                    .into(),
                &format!("{path}.grids"),
            ));
        }
    }
    Ok(c)
}

fn base(layer: &str, color: &Option<String>, line_weight: Option<f64>, attrs: Attrs) -> EntityBase {
    EntityBase {
        look: Default::default(),
        id: 0,
        layer_id: layer.to_owned(),
        color: color.clone(),
        attrs: attrs.unwrap_or_default(),
        label: None,
        symbol: None,
        line_weight,
        label_pins: Vec::new(),
        attachments: Vec::new(),
    }
}

/// The common tail of every create: the line weight, the revision, the layer, the attributes; the objects made.
fn finish(
    doc: &Document,
    layer: &str,
    line_weight: Option<f64>,
    expected: Option<&str>,
    made: Vec<Made>,
    color: &Option<String>,
    mut warnings: Vec<CommandWarning>,
) -> Result<Checked, Stop> {
    checks::line_weight(line_weight, "lineWeight")?;
    checks::revision(doc, expected)?;
    let mut out = checks::layer(doc, layer)?;
    let mut entities = Vec::with_capacity(made.len());
    for (path, attrs, make) in made {
        let attrs = checks::object_attrs(doc, layer, attrs.as_ref(), &format!("{path}.attrs"))?;
        entities.push(make(base(layer, color, line_weight, attrs)));
    }
    out.append(&mut warnings);
    Ok((out, entities))
}

fn too_many(n: usize, code: &str, what: &str, path: &str) -> Result<(), Stop> {
    if n > kentos_commands::MAX_ARCH_ELEMENTS {
        return Err(fail(
            code,
            format!(
                "Bir çağrıda en çok {} {what} yazılır; {n} verildi.",
                kentos_commands::MAX_ARCH_ELEMENTS
            ),
            path,
        ));
    }
    Ok(())
}

/// The label of the drawing's last grid (by slot), for the first unlabelled grid's.
fn last_grid_label(doc: &Document) -> Option<String> {
    doc.entities()
        .filter_map(|e| match e {
            Entity::Grid(g) => Some(g.grid.label.clone()),
            _ => None,
        })
        .last()
}

fn next_of(prev: &Option<String>) -> String {
    prev.as_deref()
        .map_or_else(|| "A".to_owned(), kentos_commands::next_label)
}

fn grids_check(doc: &Document, input: &GridsCreate) -> Result<Checked, Stop> {
    grids_with_ids(doc, input).map(|(checked, _)| checked)
}

/// `cad.beams.create`'s check (docs/adr/8041 §1): each beam's numbers, its fields, its level.
fn beams_check(doc: &Document, input: &kentos_commands::BeamsCreate) -> Result<Checked, Stop> {
    if input.beams.is_empty() {
        return Err(fail(
            codes::NO_OBJECTS,
            "Yazılacak kiriş verilmedi. En az bir kirişin eksenini ve ölçülerini verin.".into(),
            "beams",
        ));
    }
    too_many(input.beams.len(), codes::INVALID_BEAM, "kiriş", "beams")?;
    let mut made: Vec<Made> = Vec::new();
    for (i, n) in input.beams.iter().enumerate() {
        let at = format!("beams[{i}]");
        points(&n.pts, &at)?;
        finite_each(
            &[
                (Some(n.width), "width", "Genişlik"),
                (Some(n.height), "height", "Yükseklik"),
                (n.offset, "offset", "Kot farkı"),
                (n.base_offset, "baseOffset", "Kattan yükseklik"),
                (n.rise, "rise", "Yükselme"),
            ],
            &at,
        )?;
        let b = kentos_commands::BeamFields {
            pts: n.pts.clone(),
            width: n.width,
            height: n.height,
            justify: n.justify.unwrap_or_default(),
            offset: n.offset.unwrap_or(0.0),
            role: n.role.unwrap_or_default(),
            base_offset: n.base_offset,
            tag: n.tag.clone(),
            material: n.material.clone(),
            member: n.member.clone(),
            // A sloped member (docs/adr/8130); 0 is level.
            rise: n.rise.filter(|r| *r != 0.0),
            covering: n.covering.clone(),
            arch: n.arch.clone().unwrap_or_default(),
        };
        if let Some((field, words)) = b.problem() {
            return Err(fail(codes::INVALID_BEAM, words, &format!("{at}.{field}")));
        }
        crate::walls::level_known(doc, &b.arch, &format!("{at}.arch.level"))?;
        made.push((
            at,
            n.attrs.clone(),
            Box::new(move |base| {
                Entity::Beam(kentos_commands::BeamEntity {
                    base,
                    beam: Box::new(b),
                })
            }),
        ));
    }
    finish(
        doc,
        &input.layer_id,
        input.line_weight,
        input.expected_revision.as_deref(),
        made,
        &input.color,
        Vec::new(),
    )
}

/// `cad.railings.create`'s check (docs/adr/8045 §3): each railing's numbers, its fields (PAİY 38's 1.10 m and 0.10 m when
/// none are given), its level.
fn railings_check(doc: &Document, input: &RailingsCreate) -> Result<Checked, Stop> {
    if input.railings.is_empty() {
        return Err(fail(
            codes::NO_OBJECTS,
            "Yazılacak korkuluk verilmedi. En az bir korkuluğun çizgisini verin.".into(),
            "railings",
        ));
    }
    too_many(
        input.railings.len(),
        codes::INVALID_RAILING,
        "korkuluk",
        "railings",
    )?;
    let mut made: Vec<Made> = Vec::new();
    for (i, n) in input.railings.iter().enumerate() {
        let at = format!("railings[{i}]");
        points(&n.pts, &at)?;
        finite_each(
            &[
                (n.height, "height", "Yükseklik"),
                (n.width, "width", "Küpeşte eni"),
                (n.gap, "gap", "Çubuk aralığı"),
                (n.offset, "offset", "Kot farkı"),
            ],
            &at,
        )?;
        let r = kentos_commands::RailingFields {
            pts: n.pts.clone(),
            closed: n.closed.unwrap_or(false),
            height: n.height.unwrap_or(kentos_commands::RAILING_HEIGHT),
            width: n.width.unwrap_or(kentos_commands::RAILING_WIDTH),
            infill: n.infill.unwrap_or_default(),
            gap: n.gap,
            offset: n.offset.unwrap_or(0.0),
            arch: n.arch.clone().unwrap_or_default(),
        };
        if let Some((field, words)) = r.problem() {
            return Err(fail(
                codes::INVALID_RAILING,
                words,
                &format!("{at}.{field}"),
            ));
        }
        crate::walls::level_known(doc, &r.arch, &format!("{at}.arch.level"))?;
        made.push((
            at,
            n.attrs.clone(),
            Box::new(move |base| {
                Entity::Railing(kentos_commands::RailingEntity {
                    base,
                    railing: Box::new(r),
                })
            }),
        ));
    }
    finish(
        doc,
        &input.layer_id,
        input.line_weight,
        input.expected_revision.as_deref(),
        made,
        &input.color,
        Vec::new(),
    )
}

/// `cad.roofs.create`'s check (docs/adr/8044 §1): each roof's numbers, its fields, its eaves turning out at every
/// corner (a line turning in is not drawn yet: its straight skeleton needs split events), its level.
fn roofs_check(doc: &Document, input: &RoofsCreate) -> Result<Checked, Stop> {
    if input.roofs.is_empty() {
        return Err(fail(
            codes::NO_OBJECTS,
            "Yazılacak çatı verilmedi. En az bir çatının saçak çizgisini ve kenarlarının eğimini verin.".into(),
            "roofs",
        ));
    }
    too_many(input.roofs.len(), codes::INVALID_ROOF, "çatı", "roofs")?;
    let mut made: Vec<Made> = Vec::new();
    for (i, n) in input.roofs.iter().enumerate() {
        let at = format!("roofs[{i}]");
        points(&n.pts, &at)?;
        finite_each(
            &[
                (n.offset, "offset", "Kot farkı"),
                (n.thickness, "thickness", "Kalınlık"),
                (n.overhang, "overhang", "Saçak"),
                (n.gutter, "gutter", "Oluk"),
                (n.snow_guard, "snowGuard", "Kar siperliği"),
            ],
            &at,
        )?;
        for (k, s) in n.slopes.iter().enumerate() {
            if let Some(x) = s {
                checks::finite(
                    *x,
                    "Eğim",
                    "Sonlu bir sayı verin.",
                    &format!("{at}.slopes[{k}]"),
                )?;
            }
        }
        roof_parts_finite(n.parts.as_deref().unwrap_or_default(), &at)?;
        let r = kentos_commands::RoofFields {
            pts: n.pts.clone(),
            slopes: n.slopes.clone(),
            offset: n.offset.unwrap_or(0.0),
            thickness: n.thickness,
            overhang: n.overhang,
            material: n.material.clone(),
            gutter: n.gutter,
            snow_guard: n.snow_guard,
            layers: n.layers.clone().unwrap_or_default(),
            parts: n.parts.clone().unwrap_or_default(),
            arch: n.arch.clone().unwrap_or_default(),
        };
        roof_valid(&r, &at)?;
        crate::walls::level_known(doc, &r.arch, &format!("{at}.arch.level"))?;
        made.push((
            at,
            n.attrs.clone(),
            Box::new(move |base| {
                Entity::Roof(kentos_commands::RoofEntity {
                    base,
                    roof: Box::new(r),
                })
            }),
        ));
    }
    finish(
        doc,
        &input.layer_id,
        input.line_weight,
        input.expected_revision.as_deref(),
        made,
        &input.color,
        Vec::new(),
    )
}

/// `not_finite` for a part's place or size given as NaN or ±∞ (docs/adr/8044 §6), at `{at}.parts[k]`.
pub(crate) fn roof_parts_finite(parts: &[kentos_commands::RoofPart], at: &str) -> Result<(), Stop> {
    for (k, part) in parts.iter().enumerate() {
        let pat = format!("{at}.parts[{k}]");
        let whose = part.kind.whose();
        checks::point(part.at, whose, &format!("{pat}.at"))?;
        for (v, field, what) in [
            (Some(part.width), "width", "eni"),
            (Some(part.depth), "depth", "derinliği"),
            (part.rotation, "rotation", "dönüşü"),
            (part.rise, "rise", "yüksekliği"),
        ] {
            if let Some(v) = v {
                checks::finite(
                    v,
                    &format!("{whose} {what}"),
                    "Sonlu bir sayı verin.",
                    &format!("{pat}.{field}"),
                )?;
            }
        }
    }
    Ok(())
}

/// `invalid_roof` for a roof that cannot be drawn, at `at` (docs/adr/8044 §1, §2, §6): its fields' own rules, an eaves
/// line with an area and every corner turning out (a line turning in is not drawn yet: its straight skeleton needs split
/// events), its parts where they can stand. What `cad.roofs.create` and `cad.arch.edit` both ask.
pub(crate) fn roof_valid(r: &kentos_commands::RoofFields, at: &str) -> Result<(), Stop> {
    if let Some((field, words)) = r.problem() {
        return Err(fail(codes::INVALID_ROOF, words, &format!("{at}.{field}")));
    }
    let core: Vec<kentos_geometry_core::Vec2> = r
        .pts
        .iter()
        .map(|q| kentos_geometry_core::Vec2::new(q.x, q.y))
        .collect();
    let spec = kentos_geometry_core::geom::roof::RoofSpec {
        slopes: r.slopes.clone(),
        gutter: r.gutter,
        ..Default::default()
    };
    match kentos_geometry_core::geom::roof::faces(&core, &spec) {
        Ok(_) => {}
        Err(kentos_geometry_core::geom::roof::Problem::Crossing) => {
            return Err(fail(
                codes::INVALID_ROOF,
                "Saçak çizgisi kendini kesiyor; kesişmeyen bir çizgi çizin.".into(),
                &format!("{at}.pts"),
            ));
        }
        Err(kentos_geometry_core::geom::roof::Problem::Collinear) => {
            return Err(fail(
                codes::INVALID_ROOF,
                "Saçak çizgisinde aynı doğru üzerindeki iki kenarın eğimi farklı (ya da biri kalkan); çatı orada basamak \
                 yapardı. İki kenarın eğimini eşitleyin ya da aradaki noktayı kaldırın."
                    .into(),
                &format!("{at}.pts"),
            ));
        }
        Err(_) => {
            return Err(fail(
                codes::INVALID_ROOF,
                "Saçak çizgisinin alanı yok: noktalar bir doğru üzerinde.".into(),
                &format!("{at}.pts"),
            ));
        }
    }
    // Its parts where they can stand (docs/adr/8044 §6), once its faces are known.
    roof_parts_placed(&core, &spec, &r.parts, at)
}

/// The distance from `p` to the segment from `a` to `b`.
fn segment_distance(
    p: kentos_geometry_core::Vec2,
    a: kentos_geometry_core::Vec2,
    b: kentos_geometry_core::Vec2,
) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    kentos_num::hypot(a.x + dx * t - p.x, a.y + dy * t - p.y)
}

/// `invalid_roof` for a part that cannot stand where it is given (docs/adr/8044 §6): a chimney or a vent whose middle is
/// outside the eaves; a window whose middle is on no face (a flat roof has none) or that runs across a hip, a ridge, a
/// valley or the eaves.
pub(crate) fn roof_parts_placed(
    pts: &[kentos_geometry_core::Vec2],
    spec: &kentos_geometry_core::geom::roof::RoofSpec,
    parts: &[kentos_commands::RoofPart],
    at: &str,
) -> Result<(), Stop> {
    use kentos_commands::RoofPartKind;
    use kentos_geometry_core::geom::roof as core;
    for (k, part) in parts.iter().enumerate() {
        let mine = kentos_formats::arch_elements::core_roof_part(part);
        let words = match part.kind {
            RoofPartKind::Chimney | RoofPartKind::Vent => {
                (!kentos_geometry_core::geometry::point_in_polygon(mine.at, pts)).then(|| {
                    format!(
                        "{} ortası saçak çizgisinin dışında; bacayı çatının üstüne koyun.",
                        part.kind.whose()
                    )
                })
            }
            RoofPartKind::Window if core::part_face(pts, spec, &mine).is_none() => Some(
                "Çatı penceresinin ortası hiçbir çatı yüzünün üstünde değil (düz çatıda pencere konmaz).".to_owned(),
            ),
            RoofPartKind::Window if !core::window_fits(pts, spec, &mine) => Some(
                "Çatı penceresi tek bir yüzün içinde kalmalı: kırmaya, mahyaya, dereye ya da saçağa taşıyor.".to_owned(),
            ),
            RoofPartKind::Window => None,
            // Hung off the gutter (docs/adr/8044 §8): the roof has one, and the downpipe's middle is outside the eaves
            // (or on them), within the gutter's width and its own half of a sloping eaves edge.
            RoofPartKind::Downpipe if spec.gutter.is_none() => Some(
                "İniş borusu oluğa bağlanır; çatının oluğu yok. Önce çatıya oluk verin.".to_owned(),
            ),
            RoofPartKind::Downpipe => {
                let n = pts.len();
                let near = (0..n)
                    .filter(|i| spec.slopes.get(*i).is_some_and(Option::is_some))
                    .map(|i| segment_distance(mine.at, pts[i], pts[(i + 1) % n]))
                    .fold(f64::INFINITY, f64::min);
                let reach = spec.gutter.unwrap_or(0.0) + part.width / 2.0;
                let inside = near > 1e-9 && kentos_geometry_core::geometry::point_in_polygon(mine.at, pts);
                (inside || near > reach + 1e-9).then(|| {
                    "İniş borusunun ortası oluğun altında değil; boruyu eğimli bir saçağın dışına, oluğun altına koyun."
                        .to_owned()
                })
            }
        };
        if let Some(words) = words {
            return Err(fail(
                codes::INVALID_ROOF,
                words,
                &format!("{at}.parts[{k}].at"),
            ));
        }
    }
    // Two roof windows over one another (a second placed where the first is) would draw as one: refused.
    let windows: Vec<(usize, Vec<kentos_geometry_core::Vec2>)> = parts
        .iter()
        .enumerate()
        .filter(|(_, p)| p.kind == RoofPartKind::Window)
        .filter_map(|(k, p)| {
            core::part_ring(pts, spec, &kentos_formats::arch_elements::core_roof_part(p))
                .map(|r| (k, r))
        })
        .collect();
    for (i, (_, a)) in windows.iter().enumerate() {
        for (k, b) in &windows[i + 1..] {
            if rings_overlap(a, b) {
                return Err(fail(
                    codes::INVALID_ROOF,
                    "Çatı penceresi başka bir çatı penceresinin üstüne geliyor; yerini kaydırın."
                        .to_owned(),
                    &format!("{at}.parts[{k}].at"),
                ));
            }
        }
    }
    Ok(())
}

/// Whether two convex rings (roof windows) share some area: a corner of one inside the other, or edges crossing.
fn rings_overlap(a: &[kentos_geometry_core::Vec2], b: &[kentos_geometry_core::Vec2]) -> bool {
    use kentos_geometry_core::geometry::point_in_polygon;
    use kentos_geometry_core::predicates::orient2d;
    if a.iter().any(|p| point_in_polygon(*p, b)) || b.iter().any(|p| point_in_polygon(*p, a)) {
        return true;
    }
    let edges = |r: &[kentos_geometry_core::Vec2]| -> Vec<(kentos_geometry_core::Vec2, kentos_geometry_core::Vec2)> {
        (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()])).collect()
    };
    edges(a).iter().any(|&(p, q)| {
        edges(b).iter().any(|&(r, s)| {
            orient2d(p, q, r) * orient2d(p, q, s) < 0.0
                && orient2d(r, s, p) * orient2d(r, s, q) < 0.0
        })
    })
}

fn validated(checked: Result<Checked, Stop>) -> CommandResult<()> {
    match checked {
        Ok((warnings, _)) => CommandResult::Completed {
            output: (),
            warnings,
        },
        Err(stop) => stop.into(),
    }
}

fn planned<P>(
    doc: &Document,
    checked: Result<Checked, Stop>,
    make: impl FnOnce(Vec<Entity>, String) -> P,
) -> CommandResult<P> {
    match checked {
        Ok((warnings, entities)) => CommandResult::Completed {
            output: make(entities, doc.revision().to_string()),
            warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Writes the objects as one undo step: their ids, slots and the revision.
fn written<P>(
    doc: &mut Document,
    checked: Result<Checked, Stop>,
    step: &str,
    make: impl FnOnce(Vec<String>, Vec<u32>, String) -> P,
) -> CommandResult<P> {
    let (warnings, entities) = match checked {
        Ok(checked) => checked,
        Err(stop) => return stop.into(),
    };
    let slots = match doc.add_many(entities, step) {
        Ok(slots) => slots,
        Err(full) => {
            return Stop::failed(error(codes::SLOTS_EXHAUSTED, full.to_string(), None)).into();
        }
    };
    let uids = slots
        .iter()
        .filter_map(|s| doc.uid(*s))
        .map(|u| u.to_string())
        .collect();
    CommandResult::Completed {
        output: make(
            uids,
            slots.iter().map(|s| s.0).collect(),
            doc.revision().to_string(),
        ),
        warnings,
    }
}

macro_rules! create_command {
    ($module:ident, $input:ty, $plan:ident, $field:ident, $created:ident, $check:ident, $step:expr, $id:ident, $version:ident) => {
        pub mod $module {
            use super::*;

            pub fn validate(cx: &ExecutionContext<'_>, input: &$input) -> CommandResult<()> {
                validated($check(cx.doc, input))
            }

            pub fn plan(cx: &ExecutionContext<'_>, input: &$input) -> CommandResult<$plan> {
                plan_in(cx.doc, input)
            }

            /// [`plan`] on a document: what the tool draws as its preview.
            pub fn plan_in(doc: &Document, input: &$input) -> CommandResult<$plan> {
                planned(doc, $check(doc, input), |$field, revision| $plan {
                    $field,
                    revision,
                })
            }

            pub fn execute(
                cx: &mut ExecutionContext<'_>,
                input: $input,
            ) -> CommandResult<$created> {
                crate::call::recorded(
                    cx,
                    kentos_commands::$id,
                    kentos_commands::$version,
                    input,
                    write_execute,
                )
            }

            fn write_execute(
                cx: &mut ExecutionContext<'_>,
                input: $input,
            ) -> CommandResult<$created> {
                let checked = $check(cx.doc, &input);
                written(cx.doc, checked, $step, |uids, ids, revision| $created {
                    uids,
                    ids,
                    revision,
                })
            }
        }
    };
}

/// `cad.grids.create`: the other kinds' shape, but its objects are written with the ids the check gave them, which a
/// grid system's columns name (docs/adr/0707).
pub mod grids_create {
    use super::*;

    pub fn validate(cx: &ExecutionContext<'_>, input: &GridsCreate) -> CommandResult<()> {
        validated(grids_check(cx.doc, input))
    }

    pub fn plan(cx: &ExecutionContext<'_>, input: &GridsCreate) -> CommandResult<GridsPlan> {
        plan_in(cx.doc, input)
    }

    /// [`plan`] on a document: what the tool draws as its preview.
    pub fn plan_in(doc: &Document, input: &GridsCreate) -> CommandResult<GridsPlan> {
        planned(doc, grids_check(doc, input), |grids, revision| GridsPlan {
            grids,
            revision,
        })
    }

    pub fn execute(
        cx: &mut ExecutionContext<'_>,
        input: GridsCreate,
    ) -> CommandResult<GridsCreated> {
        crate::call::recorded(
            cx,
            kentos_commands::CAD_GRIDS_CREATE,
            kentos_commands::CAD_GRIDS_CREATE_VERSION,
            input,
            write_execute,
        )
    }

    fn write_execute(
        cx: &mut ExecutionContext<'_>,
        input: GridsCreate,
    ) -> CommandResult<GridsCreated> {
        let ((warnings, entities), ids) = match grids_with_ids(cx.doc, &input) {
            Ok(checked) => checked,
            Err(stop) => return stop.into(),
        };
        let slots = match cx
            .doc
            .add_many_with_uids(ids.into_iter().zip(entities).collect(), GRID_STEP)
        {
            Ok(slots) => slots,
            Err(refusal) => {
                return Stop::failed(error(codes::SLOTS_EXHAUSTED, refusal.to_string(), None))
                    .into();
            }
        };
        let uids = slots
            .iter()
            .filter_map(|s| cx.doc.uid(*s))
            .map(|u| u.to_string())
            .collect();
        CommandResult::Completed {
            output: GridsCreated {
                uids,
                ids: slots.iter().map(|s| s.0).collect(),
                revision: cx.doc.revision().to_string(),
            },
            warnings,
        }
    }
}
create_command!(
    columns_create,
    ColumnsCreate,
    ColumnsPlan,
    columns,
    ColumnsCreated,
    columns_check,
    COLUMN_STEP,
    CAD_COLUMNS_CREATE,
    CAD_COLUMNS_CREATE_VERSION
);
create_command!(
    stairs_create,
    StairsCreate,
    StairsPlan,
    stairs,
    StairsCreated,
    stairs_check,
    STAIR_STEP,
    CAD_STAIRS_CREATE,
    CAD_STAIRS_CREATE_VERSION
);
create_command!(
    ramps_create,
    RampsCreate,
    RampsPlan,
    ramps,
    RampsCreated,
    ramps_check,
    RAMP_STEP,
    CAD_RAMPS_CREATE,
    CAD_RAMPS_CREATE_VERSION
);
create_command!(
    roofs_create,
    RoofsCreate,
    RoofsPlan,
    roofs,
    RoofsCreated,
    roofs_check,
    ROOF_STEP,
    CAD_ROOFS_CREATE,
    CAD_ROOFS_CREATE_VERSION
);
create_command!(
    railings_create,
    RailingsCreate,
    RailingsPlan,
    railings,
    RailingsCreated,
    railings_check,
    RAILING_STEP,
    CAD_RAILINGS_CREATE,
    CAD_RAILINGS_CREATE_VERSION
);
create_command!(
    beams_create,
    BeamsCreate,
    BeamsPlan,
    beams,
    BeamsCreated,
    beams_check,
    BEAM_STEP,
    CAD_BEAMS_CREATE,
    CAD_BEAMS_CREATE_VERSION
);

/// The architectural information an object of these kinds carries; none for another.
pub fn arch_of(e: &Entity) -> Option<&ArchInfo> {
    match e {
        Entity::Grid(g) => Some(&g.grid.arch),
        Entity::Column(c) => Some(&c.column.arch),
        Entity::Stair(s) => Some(&s.stair.arch),
        Entity::Ramp(r) => Some(&r.ramp.arch),
        Entity::Beam(b) => Some(&b.beam.arch),
        Entity::Roof(r) => Some(&r.roof.arch),
        Entity::Railing(r) => Some(&r.railing.arch),
        _ => None,
    }
}

#[path = "masses.rs"]
mod masses;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
#[path = "arch_elements/grids.rs"]
mod grids;
use grids::*;
#[path = "arch_elements/element_checks.rs"]
mod element_checks;
pub(crate) use element_checks::*;
pub use masses::{MASS_STEP, masses_create};
