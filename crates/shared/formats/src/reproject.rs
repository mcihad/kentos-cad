//! An import's objects moved into the project's coordinate system (docs/adr/0222
//! §2): a file whose system is known and is not the project's comes in only when
//! the user asks for the move, never silently (CLAUDE.md §5). Every vertex moves
//! the way Koordinat dönüştür moves a point (docs/adr/0167, 0168: the projections,
//! the datum shift, the project's datum choices). Its Z goes the way its caller's
//! rule says ([`reproject_with`], docs/adr/9407 decision 32), or is dropped;
//! [`reproject`] moves the plane only. Points, lines and paths of straight edges
//! move; any other kind, and an object one of whose vertices the target system
//! does not reach, is left out and said (and no longer counted). The layers'
//! boxes and the view are taken again; a layer left without objects is not
//! imported.

use std::collections::{BTreeMap, HashMap};

use kentos_contracts::{Bounds, Entity, ImportResult, ReportItem, Vec2};
use kentos_geometry_core::crs::{Choice, System, Unreached, transform_in};

use crate::import::{defining_bounds, view_bounds};

/// What a move did: the objects moved (those with a Z among them, counted
/// before a drop) and the vertices, the objects left out by why, and what the
/// move rests on (the datum shift's accuracy in metres, none when not known;
/// its operations, empty when only the projection changed; whether an
/// unofficial operation was used).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moved {
    pub objects: u32,
    pub with_z: u32,
    pub vertices: u64,
    pub left: Vec<(Unreached, u32)>,
    pub kinds_left: u32,
    pub accuracy: Option<f64>,
    pub via: String,
    pub unofficial: bool,
}

/// Why a vertex was not moved, as a report says it.
pub fn why(u: Unreached) -> &'static str {
    match u {
        Unreached::Outside => "projenin sisteminin ulaştığı yerin dışında",
        Unreached::NoLink => "datumlardan birinin WGS 84'e dönüşümü yok",
        Unreached::NoGrid => "datum dönüşümünün ızgarası bu cihazda yok",
        Unreached::OutsideGrid => "datum dönüşümünün ızgarasının dışında",
    }
}

/// A position and its Z's slot: the slot when its list has Zs (a point's, a line end's, a path's column), none when
/// it has none.
type Positions<'a> = dyn FnMut(&mut Vec2, Option<&mut Option<f64>>) + 'a;

/// A path's positions with its column's slots: none for a path without Zs.
fn path_positions(pts: &mut [Vec2], zs: &mut Option<Vec<Option<f64>>>, f: &mut Positions<'_>) {
    match zs {
        Some(zs) if zs.len() == pts.len() => {
            for (p, z) in pts.iter_mut().zip(zs.iter_mut()) {
                f(p, Some(z));
            }
        }
        _ => pts.iter_mut().for_each(|p| f(p, None)),
    }
}

/// Whether a path, its holes and its parts have straight edges only (no bulge): what a move takes exactly.
fn straight(p: &kentos_contracts::PathEntity) -> bool {
    let flat = |b: &Option<Vec<f64>>| b.as_ref().is_none_or(|b| b.iter().all(|x| *x == 0.0));
    flat(&p.bulges)
        && p.holes.iter().flatten().all(|h| flat(&h.bulges))
        && p.parts
            .iter()
            .flatten()
            .all(|q| flat(&q.bulges) && q.holes.iter().flatten().all(|h| flat(&h.bulges)))
}

/// Every position of an object with its Z's slot, mutably, in a fixed order; false for a kind that is not points and
/// straight paths.
fn positions(e: &mut Entity, f: &mut Positions<'_>) -> bool {
    match e {
        Entity::Point(p) => {
            f(&mut p.p, Some(&mut p.z));
            for q in p.parts.iter_mut().flatten() {
                f(&mut q.p, Some(&mut q.z));
            }
            true
        }
        Entity::Line(l) => {
            f(&mut l.a, Some(&mut l.za));
            f(&mut l.b, Some(&mut l.zb));
            true
        }
        Entity::Polyline(p) | Entity::Polygon(p) => {
            if !straight(p) {
                return false;
            }
            path_positions(&mut p.pts, &mut p.zs, f);
            for h in p.holes.iter_mut().flatten() {
                path_positions(&mut h.pts, &mut h.zs, f);
            }
            for q in p.parts.iter_mut().flatten() {
                path_positions(&mut q.pts, &mut q.zs, f);
                for h in q.holes.iter_mut().flatten() {
                    path_positions(&mut h.pts, &mut h.zs, f);
                }
            }
            true
        }
        _ => false,
    }
}

/// Every vertex of an object, mutably, in [`positions`]' order; false for a kind that is not points and straight
/// paths.
fn vertices(e: &mut Entity, f: &mut dyn FnMut(&mut Vec2)) -> bool {
    positions(e, &mut |p, _| f(p))
}

/// Whether one of the object's positions has a Z (docs/adr/9407 decision 32: what a move asks about); false for a
/// kind it does not move. Read in place, as [`positions`] walks them: a path's column only when it has a Z for each
/// vertex's place.
pub fn has_z(e: &Entity) -> bool {
    let column = |pts: &[Vec2], zs: &Option<Vec<Option<f64>>>| {
        zs.as_ref()
            .is_some_and(|zs| zs.len() == pts.len() && zs.iter().any(Option::is_some))
    };
    match e {
        Entity::Point(p) => p.z.is_some() || p.parts.iter().flatten().any(|q| q.z.is_some()),
        Entity::Line(l) => l.za.is_some() || l.zb.is_some(),
        Entity::Polyline(p) | Entity::Polygon(p) => {
            straight(p)
                && (column(&p.pts, &p.zs)
                    || p.holes.iter().flatten().any(|h| column(&h.pts, &h.zs))
                    || p.parts.iter().flatten().any(|q| {
                        column(&q.pts, &q.zs)
                            || q.holes.iter().flatten().any(|h| column(&h.pts, &h.zs))
                    }))
        }
        _ => false,
    }
}

/// The object without its Zs (docs/adr/9407 decision 32, `z: drop`): its points', its line's ends' and its paths'
/// columns gone.
pub fn drop_zs(e: &mut Entity) {
    match e {
        Entity::Point(p) => {
            p.z = None;
            for q in p.parts.iter_mut().flatten() {
                q.z = None;
            }
        }
        Entity::Line(l) => {
            l.za = None;
            l.zb = None;
        }
        Entity::Polyline(p) | Entity::Polygon(p) => {
            p.zs = None;
            for h in p.holes.iter_mut().flatten() {
                h.zs = None;
            }
            for q in p.parts.iter_mut().flatten() {
                q.zs = None;
                for h in q.holes.iter_mut().flatten() {
                    h.zs = None;
                }
            }
        }
        _ => {}
    }
}

/// How a move takes a position and its Z (none when its list has no Zs) to the target, or why it does not.
pub type MoveOne<'a> = dyn FnMut(
        kentos_geometry_core::Vec2,
        Option<f64>,
    ) -> Result<(kentos_geometry_core::Vec2, Option<f64>), Unreached>
    + 'a;

/// One object moved in place by `move_one`, each position with its Z (docs/adr/9407 decision 32: a Z the vertical
/// datum turns is turned with its position). `Err(None)`: a kind that is not points and straight paths; `Err(Some(why))`:
/// a position the target does not reach. The object is unchanged when it is refused.
pub fn move_entity_with(
    e: &mut Entity,
    move_one: &mut MoveOne<'_>,
) -> Result<(), Option<Unreached>> {
    let mut moved = e.clone();
    let mut miss: Option<Unreached> = None;
    let taken = positions(&mut moved, &mut |p, slot| {
        if miss.is_some() {
            return;
        }
        let z = slot.as_deref().copied().flatten();
        match move_one(kentos_geometry_core::Vec2::new(p.x, p.y), z) {
            Ok((q, h)) => {
                *p = Vec2 { x: q.x, y: q.y };
                if let Some(slot) = slot {
                    *slot = h;
                }
            }
            Err(u) => miss = Some(u),
        }
    });
    if !taken {
        return Err(None);
    }
    if let Some(u) = miss {
        return Err(Some(u));
    }
    *e = moved;
    Ok(())
}

/// An object's vertices in the order [`move_entity`] moves them (docs/adr/2500 §1: a preview's shifts pair them);
/// none for a kind that is not points and straight paths.
pub fn points_of(e: &Entity) -> Option<Vec<Vec2>> {
    let mut points = Vec::new();
    let mut copy = e.clone();
    vertices(&mut copy, &mut |p: &mut Vec2| points.push(*p)).then_some(points)
}

/// One object moved from `from` into `to` in place (a bound layer's object and its table's row, docs/adr/0504 §1).
/// `Err(None)`: a kind that is not points and straight paths (an arc does not move exactly); `Err(Some(why))`: a
/// vertex the target does not reach. The object is unchanged when it is refused.
pub fn move_entity(
    e: &mut Entity,
    from: &System,
    to: &System,
    choices: &[Choice],
) -> Result<(), Option<Unreached>> {
    move_entity_with(e, &mut |p, z| {
        transform_in(from, to, p, choices).map(|t| (t.point, z))
    })
}

/// The import's objects moved from `from` into `to`, the project's datum
/// choices taken, their Zs as they are; those not moved are left out and said
/// in the report.
pub fn reproject(
    result: &mut ImportResult,
    from: &System,
    to: &System,
    choices: &[Choice],
) -> Moved {
    let mut plane = |p, z| transform_in(from, to, p, choices).map(|t| (t.point, z));
    reproject_with(result, from, to, choices, &mut plane, false)
}

/// The import's objects moved in place by `move_one` (docs/adr/9407 decision
/// 32: each position with its Z, a Z its rule turns turned with it); `drop`:
/// written without their Zs. What the move rests on is the plane move of the
/// first vertex moved, from `from` into `to` with the project's datum choices.
/// Those not moved are left out and said in the report.
pub fn reproject_with(
    result: &mut ImportResult,
    from: &System,
    to: &System,
    choices: &[Choice],
    move_one: &mut MoveOne<'_>,
    drop: bool,
) -> Moved {
    let mut moved = Moved::default();
    let mut left: HashMap<&'static str, (Unreached, u32)> = HashMap::new();
    let mut kinds_left = 0u32;
    let entities = std::mem::take(&mut result.entities);
    let mut kept = Vec::with_capacity(entities.len());
    let mut first: Option<kentos_geometry_core::Vec2> = None;
    for mut e in entities {
        let with_z = has_z(&e);
        if drop && with_z {
            drop_zs(&mut e);
        }
        let mut miss: Option<Unreached> = None;
        let mut count = 0u64;
        let taken = positions(&mut e, &mut |p, slot| {
            if miss.is_some() {
                return;
            }
            let at = kentos_geometry_core::Vec2::new(p.x, p.y);
            match move_one(at, slot.as_deref().copied().flatten()) {
                Ok((q, h)) => {
                    first.get_or_insert(at);
                    *p = Vec2 { x: q.x, y: q.y };
                    if let Some(slot) = slot {
                        *slot = h;
                    }
                    count += 1;
                }
                Err(u) => miss = Some(u),
            }
        });
        if !taken {
            kinds_left += 1;
            uncount(result, &e);
            continue;
        }
        if let Some(u) = miss {
            left.entry(u.as_str()).or_insert((u, 0)).1 += 1;
            uncount(result, &e);
            continue;
        }
        moved.objects += 1;
        moved.with_z += u32::from(with_z);
        moved.vertices += count;
        kept.push(e);
    }
    if let Some(Ok(t)) = first.map(|at| transform_in(from, to, at, choices)) {
        moved.accuracy = t.accuracy;
        moved.via = t.via;
        moved.unofficial = t.unofficial;
    }
    result.entities = kept;
    let mut reasons: Vec<(Unreached, u32)> = left.into_values().collect();
    reasons.sort_by_key(|(u, _)| u.as_str());
    for (u, n) in &reasons {
        result.report.skipped.push(ReportItem {
            severity: None,
            details: Vec::new(),
            what: "Çevrilemeyen nesne".into(),
            count: *n,
            reason: format!("bir köşesi {}; alınmadı", why(*u)),
            lines: Vec::new(),
        });
    }
    if kinds_left > 0 {
        result.report.skipped.push(ReportItem {
            severity: None,
            details: Vec::new(),
            what: "Eğrili ya da başka türden nesne".into(),
            count: kinds_left,
            reason: "projenin sistemine yalnız noktalar ve düz kenarlı yollar çevrilir; alınmadı"
                .into(),
            lines: Vec::new(),
        });
    }
    moved.left = reasons;
    moved.kinds_left = kinds_left;
    rebox(result);
    moved
}

/// An object left out is not among those the report counts.
fn uncount(result: &mut ImportResult, e: &Entity) {
    if let Some(n) = result.report.counts.get_mut(e.kind()) {
        *n = n.saturating_sub(1);
        if *n == 0 {
            result.report.counts.remove(e.kind());
        }
    }
}

/// The layers' objects by kind and their boxes, the import's box and its
/// view, taken again; a layer left without objects is not imported.
fn rebox(result: &mut ImportResult) {
    #[derive(Default)]
    struct Layer {
        kinds: BTreeMap<String, u32>,
        bounds: Option<Bounds>,
    }
    let mut per: HashMap<&str, Layer> = HashMap::new();
    let mut boxes = Vec::with_capacity(result.entities.len());
    for e in &result.entities {
        let layer = per.entry(e.base().layer_id.as_str()).or_default();
        *layer.kinds.entry(e.kind().to_owned()).or_default() += 1;
        let Some(b) = defining_bounds(e) else {
            continue;
        };
        layer.bounds = Some(match layer.bounds {
            Some(o) => Bounds {
                min_x: o.min_x.min(b.min_x),
                min_y: o.min_y.min(b.min_y),
                max_x: o.max_x.max(b.max_x),
                max_y: o.max_y.max(b.max_y),
            },
            None => b,
        });
        boxes.push(b);
    }
    for layer in &mut result.layers {
        let l = per.remove(layer.name.as_str()).unwrap_or_default();
        layer.count = l.kinds.values().sum();
        layer.kinds = l.kinds;
        layer.bounds = l.bounds;
    }
    result.layers.retain(|l| l.count > 0);
    result.bounds = boxes.iter().copied().reduce(|a, b| Bounds {
        min_x: a.min_x.min(b.min_x),
        min_y: a.min_y.min(b.min_y),
        max_x: a.max_x.max(b.max_x),
        max_y: a.max_y.max(b.max_y),
    });
    result.view = view_bounds(&boxes);
}
