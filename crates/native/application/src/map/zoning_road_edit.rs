//! `cad.zoning.roads.edit` v1 (Yol düzenle, docs/adr/9255 §22): drawn roads take a new width, kind or turning circle
//! in one undo step. The blocks follow at the step's end as for a drawn road, and the width signs bound to a road take
//! its new values (docs/adr/9378). What the change does is said before it is made: the plan's blocks with the new
//! values, how many of them change and the parcels the new width cuts into. The parcels are not laid out again.

use std::collections::HashSet;

use kentos_commands::{
    CommandResult, CommandWarning, Entity, PARCEL_CUT_AREA, PARCEL_LAYER, PlanPart,
    ZoningRoadsEdit, ZoningRoadsEditPlan, ZoningRoadsEdited,
};
use kentos_domain::plan_sources::{area_geometry, areas_of, road_width};
use kentos_domain::{Document, Slot};
use kentos_geometry_core::geom::arrangement::Area;
use kentos_geometry_core::geom::region::{intersect_area_sets, net_area, subtract_areas};

use crate::checks::{self, Stop, error};
use crate::{ExecutionContext, codes, zoning_roads};

/// The undo step's name.
pub const STEP: &str = "Yol düzenle";

/// What may be written: the roads as they would be, the plan's blocks with them, and what changes.
struct Checked {
    changes: Vec<(Slot, Entity, String)>,
    blocks: Vec<Area>,
    changed_blocks: u32,
    parcels: Vec<String>,
    /// The parcels trimmed to the new blocks: their slots, new objects and ids.
    trims: Vec<(Slot, Entity, String)>,
    warnings: Vec<CommandWarning>,
}

/// The parcel `e` trimmed to `blocks`: its largest piece inside them; none when nothing of it is left.
fn trimmed(e: &Entity, blocks: &[Area]) -> Option<Entity> {
    let Entity::Polygon(p) = e else {
        return None;
    };
    let shape = areas_of(e);
    let near: Vec<Area> = blocks
        .iter()
        .filter(|b| shape.iter().any(|s| meet(bounds(s), bounds(b))))
        .cloned()
        .collect();
    let piece = intersect_area_sets(&[shape, near])
        .into_iter()
        .filter(|a| net_area(a) > 0.0)
        .max_by(|a, b| net_area(a).total_cmp(&net_area(b)))?;
    let (pts, bulges, holes) = area_geometry(&piece);
    let mut next = p.clone();
    next.pts = pts;
    next.bulges = bulges;
    next.holes = holes;
    next.zs = None;
    next.parts = None;
    Some(Entity::Polygon(next))
}

/// Whether the object is a road of the plan.
pub fn is_road(e: &Entity) -> bool {
    e.base().look.plan_part == Some(PlanPart::Road) && road_width(e).is_some()
}

/// A block's outline as a key: its vertices' bits, sorted. The arrangement works an unchanged block out from the same
/// edges to the same numbers, so a block the change leaves has the key it had.
fn key(a: &Area) -> Vec<(u64, u64)> {
    let mut out: Vec<(u64, u64)> = std::iter::once(&a.outer)
        .chain(a.holes.iter())
        .flat_map(|r| r.pts.iter().map(|p| (p.x.to_bits(), p.y.to_bits())))
        .collect();
    out.sort_unstable();
    out
}

/// A shape's box: west, south, east, north.
fn bounds(a: &Area) -> [f64; 4] {
    a.outer.pts.iter().fold(
        [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ],
        |b, p| [b[0].min(p.x), b[1].min(p.y), b[2].max(p.x), b[3].max(p.y)],
    )
}

fn meet(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}

/// How much of the parcel's areas lies outside `blocks`, m².
fn outside(parcel: &[Area], blocks: &[Area]) -> f64 {
    let near: Vec<Area> = blocks
        .iter()
        .filter(|b| parcel.iter().any(|p| meet(bounds(p), bounds(b))))
        .cloned()
        .collect();
    subtract_areas(parcel, &near).iter().map(net_area).sum()
}

/// A road's sidewalk, median and bicycle lane given (docs/adr/9255 §46): written to `next` (0 takes one away), the ones
/// not given kept. Two sidewalks, the median and two lanes must leave a carriageway in `width`; a sidewalk or a lane
/// narrower than its regulation's least is said.
fn section(
    next: &mut Entity,
    width: f64,
    input: &ZoningRoadsEdit,
    path: &str,
) -> Result<Vec<CommandWarning>, Stop> {
    use kentos_commands::{
        LEAST_CYCLE, LEAST_SIDEWALK, PLAN_ROAD_CYCLE, PLAN_ROAD_MEDIAN, PLAN_ROAD_SIDEWALK,
    };
    let attrs = &mut next.base_mut().attrs;
    for (value, field) in [
        (input.sidewalk, PLAN_ROAD_SIDEWALK),
        (input.median, PLAN_ROAD_MEDIAN),
        (input.cycle, PLAN_ROAD_CYCLE),
    ] {
        match value {
            Some(v) if v > 0.0 => {
                attrs.insert(field.into(), zoning_roads::number_text(v));
            }
            Some(_) => {
                attrs.remove(field);
            }
            None => {}
        }
    }
    let value = |field: &str| {
        attrs
            .get(field)
            .and_then(|v| v.trim().replace(',', ".").parse::<f64>().ok())
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0)
    };
    let (sidewalk, median, cycle) = (
        value(PLAN_ROAD_SIDEWALK),
        value(PLAN_ROAD_MEDIAN),
        value(PLAN_ROAD_CYCLE),
    );
    let taken = 2.0 * sidewalk + median + 2.0 * cycle;
    if taken > 0.0 && taken >= width {
        return Err(Stop::failed(error(
            codes::PLAN_ROAD_WIDTH,
            format!(
                "Kaldırımlar ({} m), refüj ({} m) ve bisiklet şeritleri ({} m) {} m'lik yolun tamamını kaplıyor; taşıt yoluna yer kalmıyor. Yolu genişletin ya da bunları daraltın.",
                zoning_roads::number_text(2.0 * sidewalk),
                zoning_roads::number_text(median),
                zoning_roads::number_text(2.0 * cycle),
                zoning_roads::number_text(width)
            ),
            Some(path.to_owned()),
        )));
    }
    let mut warnings = Vec::new();
    if sidewalk > 0.0 && sidewalk < LEAST_SIDEWALK && input.sidewalk.is_some() {
        warnings.push(CommandWarning {
            code: codes::SIDEWALK_NARROW.into(),
            message: format!(
                "Kaldırım {} m: Yaya Yolları ve Kaldırımların Tasarım Kuralları Hakkında Yönetmelik'in Ek-2 Tablo-1'indeki en dar ölçü 2,25 m'dir (konut alanında sokak); yine yazıldı.",
                zoning_roads::number_text(sidewalk)
            ),
            path: Some("sidewalk".into()),
        });
    }
    if cycle > 0.0 && cycle < LEAST_CYCLE && input.cycle.is_some() {
        warnings.push(CommandWarning {
            code: codes::CYCLE_NARROW.into(),
            message: format!(
                "Bisiklet şeridi {} m: Bisiklet Yolları Yönetmeliği tek yönlü şeride en az 1,30 m ister (m.4/8, Ek-1), emniyet mesafesi ayrıca; yine yazıldı.",
                zoning_roads::number_text(cycle)
            ),
            path: Some("cycle".into()),
        });
    }
    Ok(warnings)
}

fn check(doc: &Document, input: &ZoningRoadsEdit) -> Result<Checked, Stop> {
    checks::uids(&input.uids, "Düzenlenecek yol yok.")?;
    if input.width.is_none()
        && input.kind.is_none()
        && input.turn.is_none()
        && input.sidewalk.is_none()
        && input.median.is_none()
        && input.cycle.is_none()
    {
        return Err(Stop::failed(error(
            codes::INVALID_INPUT,
            "Yolun yeni değeri verilmedi; genişlik, tür, dönüş dairesi, kaldırım, refüj ya da bisiklet şeridinden en az birini verin.".into(),
            None,
        )));
    }
    let found = checks::named(doc, &input.uids)?;
    for (at, _, e, _) in &found {
        if !is_road(e) {
            return Err(Stop::failed(error(
                codes::NOT_A_PLAN_ROAD,
                "Nesne imar planının yolu değil; genişliği ve türü yalnız planın yollarında değişir. Yolu Yol ya da Plandaki yeri › Yol ile planın yolu yapın.".into(),
                Some(format!("uids[{at}]")),
            )));
        }
    }
    if let Some(w) = input.width {
        zoning_roads::width_ok(w, "Yolun genişliği", "width")?;
    }
    if let Some(t) = input.turn
        && t != 0.0
    {
        zoning_roads::width_ok(t, "Dönüş dairesinin yarıçapı", "turn")?;
    }
    for (value, what, path) in [
        (input.sidewalk, "Kaldırımın genişliği", "sidewalk"),
        (input.median, "Refüjün genişliği", "median"),
        (input.cycle, "Bisiklet şeridinin genişliği", "cycle"),
    ] {
        if let Some(v) = value
            && v != 0.0
        {
            zoning_roads::width_ok(v, what, path)?;
        }
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let layers = doc.layers();
    if let Some((_, _, e, _)) = found
        .iter()
        .find(|(_, _, e, _)| layers.is_locked(&e.base().layer_id))
    {
        let name = layers
            .get(&e.base().layer_id)
            .map_or(e.base().layer_id.as_str(), |n| n.name.as_str())
            .to_owned();
        return Err(Stop::failed(error(
            codes::LAYER_LOCKED,
            format!(
                "Yol kilitli “{name}” katmanında; hiçbir yol değişmedi. Kilidi Katmanlar panelinden açın."
            ),
            None,
        )));
    }
    let mut warnings = Vec::new();
    let mut changes = Vec::new();
    for (at, slot, e, uid) in &found {
        let Some((width, kind, _)) = zoning_roads::road_values(e) else {
            continue;
        };
        let (width, kind) = (input.width.unwrap_or(width), input.kind.unwrap_or(kind));
        let mut next = (*e).clone();
        zoning_roads::road_attrs(&mut next.base_mut().attrs, width, kind, input.turn);
        warnings.extend(section(&mut next, width, input, &format!("uids[{at}]"))?);
        if let Some(w) = zoning_roads::narrow(width, kind, format!("uids[{at}]")) {
            warnings.push(w);
        }
        changes.push((*slot, next, (*uid).clone()));
    }
    // A sidewalk or a lane given to many roads is said once.
    let mut said = HashSet::new();
    warnings.retain(|w| said.insert((w.code.clone(), w.message.clone())));
    let slots: Vec<Slot> = changes.iter().map(|(s, _, _)| *s).collect();
    let roads: Vec<Entity> = changes.iter().map(|(_, e, _)| e.clone()).collect();
    let before = doc
        .plan_faces_with(&[], &[])
        .map(|f| f.blocks)
        .unwrap_or_default();
    let after = doc
        .plan_faces_with(&roads, &slots)
        .map(|f| f.blocks)
        .unwrap_or_default();
    let kept: HashSet<Vec<(u64, u64)>> = before.iter().map(key).collect();
    let changed_blocks = after.iter().filter(|a| !kept.contains(&key(a))).count();
    let mut parcels = Vec::new();
    let mut trims = Vec::new();
    for (_, s) in doc.layer_slots(PARCEL_LAYER) {
        let Some(e) = doc.get(s) else { continue };
        if !matches!(e, Entity::Polygon(_)) {
            continue;
        }
        let shape = areas_of(e);
        if outside(&shape, &after) > outside(&shape, &before) + PARCEL_CUT_AREA
            && let Some(uid) = doc.uid(s)
        {
            parcels.push(uid.to_string());
            if input.trim_parcels
                && let Some(next) = trimmed(e, &after)
            {
                trims.push((s, next, uid.to_string()));
            }
        }
    }
    if !trims.is_empty() && layers.is_locked(PARCEL_LAYER) {
        let name = layers
            .get(PARCEL_LAYER)
            .map_or(PARCEL_LAYER, |n| n.name.as_str())
            .to_owned();
        return Err(Stop::failed(error(
            codes::LAYER_LOCKED,
            format!(
                "Kırpılacak parseller kilitli “{name}” katmanında; hiçbir yol değişmedi. Kilidi Katmanlar panelinden açın ya da parselleri kırpmadan deneyin."
            ),
            Some("trimParcels".into()),
        )));
    }
    if !parcels.is_empty() {
        let what = if trims.is_empty() {
            "parseller yeniden bölünmedi. Adayı Parsellere böl ile yeniden bölün.".to_owned()
        } else {
            format!(
                "{} parsel yeni yol kenarına kırpıldı, yeniden bölünmedi.",
                trims.len()
            )
        };
        warnings.push(CommandWarning {
            code: codes::PARCELS_CUT.into(),
            message: format!(
                "Yolun yeni genişliği {} parsele giriyor; {what}",
                parcels.len()
            ),
            path: None,
        });
    }
    Ok(Checked {
        changes,
        blocks: after,
        changed_blocks: u32::try_from(changed_blocks).unwrap_or(u32::MAX),
        parcels,
        trims,
        warnings,
    })
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningRoadsEdit) -> CommandResult<()> {
    checks::passed(check(cx.doc, input))
}

/// What execute would write now; writes nothing.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningRoadsEdit,
) -> CommandResult<ZoningRoadsEditPlan> {
    plan_in(cx.doc, input)
}

/// [`plan`] over a document (Yol düzenle's preview).
pub fn plan_in(doc: &Document, input: &ZoningRoadsEdit) -> CommandResult<ZoningRoadsEditPlan> {
    match check(doc, input) {
        Ok(c) => {
            let (blocks, _) = zoning_roads::faces_as_polygons(
                doc,
                Some(kentos_geometry_core::ops::plan_blocks::PlanFaces {
                    blocks: c.blocks,
                    outline: Vec::new(),
                    crumbs: 0,
                    corners: [0, 0],
                }),
            );
            CommandResult::Completed {
                output: ZoningRoadsEditPlan {
                    entities: c.changes.into_iter().map(|(_, e, _)| e).collect(),
                    blocks,
                    changed_blocks: c.changed_blocks,
                    parcels: c.parcels,
                    trimmed: c.trims.iter().map(|(_, _, u)| u.clone()).collect(),
                    revision: doc.revision().to_string(),
                },
                warnings: c.warnings,
            }
        }
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and writes the roads' values as one undo step; the blocks follow at its end.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningRoadsEdit,
) -> CommandResult<ZoningRoadsEdited> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_ROADS_EDIT,
        kentos_commands::CAD_ZONING_ROADS_EDIT_VERSION,
        input,
        write,
    )
}

fn write(
    cx: &mut ExecutionContext<'_>,
    input: ZoningRoadsEdit,
) -> CommandResult<ZoningRoadsEdited> {
    let c = match check(cx.doc, &input) {
        Ok(c) => c,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(STEP);
    let blocks = u32::try_from(c.blocks.len()).unwrap_or(u32::MAX);
    let mut uids = Vec::with_capacity(c.changes.len());
    for (slot, entity, uid) in c.changes {
        cx.doc.update(slot, entity);
        uids.push(uid);
    }
    let mut trimmed = Vec::with_capacity(c.trims.len());
    for (slot, entity, uid) in c.trims {
        cx.doc.update(slot, entity);
        trimmed.push(uid);
    }
    CommandResult::Completed {
        output: ZoningRoadsEdited {
            uids,
            blocks,
            changed_blocks: c.changed_blocks,
            parcels: c.parcels,
            trimmed,
            revision: cx.doc.revision().to_string(),
        },
        warnings: c.warnings,
    }
}
