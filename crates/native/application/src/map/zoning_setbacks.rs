//! `cad.zoning.setbacks.draw` v1 (Yapı yaklaşma sınırı, docs/adr/9255 §19): each parcel's setback line drawn inside it,
//! one undo step “Yapı yaklaşma sınırı”. The shared cases are `fixtures/commands/v1/cad.zoning.setbacks.draw.json`.
//!
//! - **Edges:** one whose middle lies half a road's width from the road's axis is a front (a corner parcel has two);
//!   one facing away from the first front (its outward normal against the front's) a rear; the others sides. A parcel
//!   facing no road takes its longest edge as its front, said.
//! - **Distances:** the block's `OnCekme`, `YanCekme`, `ArkaCekme`, else Planlı Alanlar İmar Yönetmeliği m.23's: front
//!   5 m, side 3 m and 0,50 a storey above 4, rear as the side; a bitişik block's sides 0. The block is the decision
//!   area the parcel's centroid lies in.
//! - **Attached sides (docs/adr/9255 §35):** in a blok block a side shared with another parcel of the block is 0 (the
//!   end parcels keep the side garden on their outer side, blok başı); in an ikiz block the parcels pair by their
//!   numbers, 1 with 2, 3 with 4 …, and the side a pair shares is 0. A side is shared when its middle lies on an edge
//!   of the other parcel (within [`SHARED`]).
//! - **Line:** the parcel cut by each edge's inward offset (the half-planes' intersection: exact for a convex parcel).
//! - **TAKS (PAİY 20/3):** the building area against TAKS × the parcel's area; the smaller governs.

use std::collections::{BTreeMap, HashSet};

use kentos_commands::{
    CommandResult, CommandWarning, Entity, EntityBase, ObjectLook, PARCEL_LAYER, PathEntity,
    SETBACK_LAYER, SetbackRow, ZoningSetbacksDraw, ZoningSetbacksDrawn,
};
use kentos_domain::plan_sources::areas_of;
use kentos_domain::{Document, NewLayer, Slot};
use kentos_geometry_core::geom::centroid::shape_centroid;
use kentos_geometry_core::geom::region::{inside_area, net_area};
use kentos_geometry_core::vec2::Vec2;

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
use crate::codes;
use crate::zoning_layout::{distance_to_segment, lowest_first, road_axes};
use crate::zoning_uses;

/// The undo step's name.
pub const STEP: &str = "Yapı yaklaşma sınırı";

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

fn shoelace(r: &[Vec2]) -> f64 {
    let n = r.len();
    (0..n)
        .map(|i| r[i].x * r[(i + 1) % n].y - r[(i + 1) % n].x * r[i].y)
        .sum::<f64>()
        / 2.0
}

/// The ring where `(p − a)·n ≥ d` (Sutherland–Hodgman against one line).
fn clip(ring: &[Vec2], a: Vec2, n: (f64, f64), d: f64) -> Vec<Vec2> {
    let f = |p: Vec2| (p.x - a.x) * n.0 + (p.y - a.y) * n.1 - d;
    let mut out = Vec::new();
    for i in 0..ring.len() {
        let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
        let (fp, fq) = (f(p), f(q));
        if fp >= -1e-9 {
            out.push(p);
        }
        if (fp > 1e-9 && fq < -1e-9) || (fp < -1e-9 && fq > 1e-9) {
            let k = fp / (fp - fq);
            out.push(v(p.x + k * (q.x - p.x), p.y + k * (q.y - p.y)));
        }
    }
    out
}

/// A parcel's setback distances by its block: front, side, rear.
/// How near an edge's middle must lie to another parcel's edge to be their shared side, m.
pub const SHARED: f64 = 1e-6;

/// A parcel's ring counter-clockwise, its number and the block it lies in.
struct Neighbour {
    ring: Vec<Vec2>,
    number: Option<u64>,
    block: Option<Slot>,
}

fn distances(block: Option<&Entity>) -> (f64, f64, f64) {
    let attr = |k: &str| {
        block
            .and_then(|e| e.base().attrs.get(k))
            .map(|s| s.trim().replace(',', "."))
            .unwrap_or_default()
    };
    let number = |k: &str| {
        attr(k)
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite() && *x >= 0.0)
    };
    let above = (number(zoning_uses::FLOORS_FIELD).unwrap_or(4.0) - 4.0).max(0.0);
    let front = number(zoning_uses::FRONT_FIELD).unwrap_or(5.0);
    let side = if attr(zoning_uses::ORDER_FIELD) == "B" {
        0.0
    } else {
        number(zoning_uses::SIDE_FIELD).unwrap_or(3.0 + 0.5 * above)
    };
    let rear = number(zoning_uses::REAR_FIELD).unwrap_or(3.0 + 0.5 * above);
    (front, side, rear)
}

/// What may be written.
struct Checked {
    lines: Vec<Entity>,
    rows: Vec<SetbackRow>,
    removed: Vec<Slot>,
    warnings: Vec<CommandWarning>,
}

fn is_parcel(e: &Entity) -> bool {
    matches!(e, Entity::Polygon(_)) && e.base().layer_id == PARCEL_LAYER
}

fn centroid_of(e: &Entity) -> Option<kentos_geometry_core::vec2::Vec2> {
    shape_centroid(&crate::geometry::shape(e)).map(|c| v(c.x, c.y))
}

fn check(doc: &Document, input: &ZoningSetbacksDraw) -> Result<Checked, Stop> {
    checks::uids(&input.uids, "Yapı yaklaşma sınırı çizilecek parsel yok.")?;
    let found = checks::named(doc, &input.uids)?;
    let mut parcels: Vec<Slot> = Vec::new();
    let mut seen = HashSet::new();
    for (at, slot, e, _) in found {
        if is_parcel(e) {
            if seen.insert(slot) {
                parcels.push(slot);
            }
        } else if zoning_uses::is_decision(doc, e) {
            let block = areas_of(e);
            for (_, s) in doc.layer_slots(PARCEL_LAYER) {
                let inside = doc.get(s).is_some_and(|p| {
                    is_parcel(p)
                        && centroid_of(p).is_some_and(|c| block.iter().any(|a| inside_area(a, c)))
                });
                if inside && seen.insert(s) {
                    parcels.push(s);
                }
            }
        } else {
            return Err(Stop::failed(error(
                codes::NOT_A_PARCEL,
                "Nesne parsel katmanında bir alan ya da imar planının adası değil; yapı yaklaşma sınırı parsele çizilir."
                    .into(),
                Some(format!("uids[{at}]")),
            )));
        }
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let layers = doc.layers();
    if let Some(node) = layers.get(SETBACK_LAYER)
        && layers.is_locked(SETBACK_LAYER)
    {
        return Err(Stop::failed(error(
            codes::LAYER_LOCKED,
            format!(
                "“{}” katmanı kilitli; Yapı yaklaşma sınırı bu katmana yazar. Kilidi Katmanlar panelinden açın.",
                node.name
            ),
            None,
        )));
    }
    let roads = road_axes(doc);
    let decisions = zoning_uses::decision_slots(doc);
    let block_of = |c: Option<Vec2>| {
        c.and_then(|c| {
            decisions.iter().copied().find(|s| {
                doc.get(*s)
                    .is_some_and(|b| areas_of(b).iter().any(|a| inside_area(a, c)))
            })
        })
    };
    // Every parcel of the drawing: the neighbours a side may be shared with.
    let neighbours: Vec<(Slot, Neighbour)> = doc
        .layer_slots(PARCEL_LAYER)
        .filter_map(|(_, s)| {
            let e = doc.get(s)?;
            if !is_parcel(e) {
                return None;
            }
            let a = areas_of(e)
                .into_iter()
                .max_by(|a, b| net_area(a).total_cmp(&net_area(b)))?;
            let ring: Vec<Vec2> = a.outer.pts.iter().map(|p| v(p.x, p.y)).collect();
            let number = e
                .base()
                .attrs
                .get("Parsel")
                .and_then(|n| n.trim().parse::<u64>().ok());
            Some((
                s,
                Neighbour {
                    ring,
                    number,
                    block: block_of(centroid_of(e)),
                },
            ))
        })
        .collect();
    let mut lines = Vec::new();
    let mut rows = Vec::new();
    let mut empty = Vec::new();
    let mut frontless = Vec::new();
    let mut areas = Vec::new();
    for slot in &parcels {
        let Some(e) = doc.get(*slot) else { continue };
        let Some(area) = areas_of(e)
            .into_iter()
            .max_by(|a, b| net_area(a).total_cmp(&net_area(b)))
        else {
            continue;
        };
        let mut ring: Vec<Vec2> = area.outer.pts.iter().map(|p| v(p.x, p.y)).collect();
        if shoelace(&ring) < 0.0 {
            ring.reverse();
        }
        let number = e.base().attrs.get("Parsel").cloned().unwrap_or_default();
        let c = centroid_of(e);
        let block = c.and_then(|c| {
            decisions
                .iter()
                .filter_map(|s| doc.get(*s))
                .find(|b| areas_of(b).iter().any(|a| inside_area(a, c)))
        });
        let (front, side, rear) = distances(block);
        // The parcels this one is attached to: a blok block's others, an ikiz block's twin.
        let order = block
            .and_then(|b| b.base().attrs.get(zoning_uses::ORDER_FIELD))
            .map(|o| o.trim().to_owned())
            .unwrap_or_default();
        let here = block_of(c);
        let own = number.trim().parse::<u64>().ok();
        let twin = own.map(|n| if n % 2 == 1 { n + 1 } else { n - 1 });
        let partners: Vec<&Neighbour> = neighbours
            .iter()
            .filter(|(s, nb)| {
                *s != *slot
                    && nb.block.is_some()
                    && nb.block == here
                    && match order.as_str() {
                        "BL" => true,
                        "I" => twin.is_some() && nb.number == twin,
                        _ => false,
                    }
            })
            .map(|(_, nb)| nb)
            .collect();
        let n = ring.len();
        let edge = |i: usize| (ring[i], ring[(i + 1) % n]);
        let len = |i: usize| {
            let (a, b) = edge(i);
            kentos_num::hypot(b.x - a.x, b.y - a.y)
        };
        let faces = |i: usize| {
            let (a, b) = edge(i);
            let m = v((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            roads.iter().any(|(axis, w)| {
                axis.windows(2)
                    .any(|s| (distance_to_segment(m, s[0], s[1]) - w / 2.0).abs() < 0.05)
            })
        };
        let mut fronts: Vec<usize> = (0..n).filter(|i| faces(*i)).collect();
        if fronts.is_empty() {
            frontless.push(number.clone());
            let longest = (0..n).fold(0, |b, i| if len(i) > len(b) { i } else { b });
            fronts.push(longest);
        }
        // Outward normals: the ring runs counter-clockwise, so the right of each edge.
        let outward = |i: usize| {
            let (a, b) = edge(i);
            let l = len(i);
            if l > 0.0 {
                ((b.y - a.y) / l, -(b.x - a.x) / l)
            } else {
                (0.0, 0.0)
            }
        };
        let first = outward(fronts[0]);
        let shared = |i: usize| {
            let (a, b) = edge(i);
            let m = v((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            partners.iter().any(|nb| {
                let k = nb.ring.len();
                (0..k).any(|j| distance_to_segment(m, nb.ring[j], nb.ring[(j + 1) % k]) < SHARED)
            })
        };
        let mut cut = ring.clone();
        for i in 0..n {
            let d = if fronts.contains(&i) {
                front
            } else if outward(i).0 * first.0 + outward(i).1 * first.1 < -0.5 {
                rear
            } else if shared(i) {
                0.0
            } else {
                side
            };
            if d <= 0.0 || len(i) == 0.0 || cut.len() < 3 {
                continue;
            }
            let (a, _) = edge(i);
            let o = outward(i);
            cut = clip(&cut, a, (-o.0, -o.1), d);
        }
        let buildable = if cut.len() >= 3 {
            shoelace(&cut).abs()
        } else {
            0.0
        };
        let parcel_area = net_area(&area);
        let taks = block
            .and_then(|b| b.base().attrs.get(zoning_uses::TAKS_FIELD))
            .and_then(|s| s.trim().replace(',', ".").parse::<f64>().ok())
            .filter(|t| t.is_finite() && *t > 0.0);
        let taks_area = taks.map(|t| t * parcel_area);
        rows.push(SetbackRow {
            parcel: doc.uid(*slot).map(|u| u.to_string()).unwrap_or_default(),
            number: number.clone(),
            buildable,
            taks_area,
            taks_governs: taks_area.is_some_and(|t| t < buildable),
        });
        areas.push(area);
        if buildable <= 1e-6 {
            empty.push(number);
            continue;
        }
        let mut pts: Vec<kentos_commands::Vec2> = cut
            .iter()
            .map(|p| kentos_commands::Vec2 { x: p.x, y: p.y })
            .collect();
        lowest_first(&mut pts);
        let mut attrs = BTreeMap::new();
        if let Some(ada) = e.base().attrs.get("Ada") {
            attrs.insert("Ada".to_owned(), ada.clone());
        }
        attrs.insert("Parsel".to_owned(), number_text_of(&number));
        lines.push(Entity::Polyline(PathEntity {
            space_separator: None,
            base: EntityBase {
                id: 0,
                layer_id: SETBACK_LAYER.to_owned(),
                color: None,
                attrs,
                label: None,
                symbol: None,
                line_weight: None,
                label_pins: Vec::new(),
                attachments: Vec::new(),
                look: ObjectLook::default(),
            },
            pts,
            bulges: None,
            holes: None,
            zs: None,
            ms: None,
            parts: None,
            closed: true,
            widths: None,
        }));
    }
    let removed: Vec<Slot> = doc
        .layer_slots(SETBACK_LAYER)
        .map(|(_, s)| s)
        .filter(|s| {
            doc.get(*s)
                .and_then(centroid_of)
                .is_some_and(|c| areas.iter().any(|a| inside_area(a, c)))
        })
        .collect();
    let mut warnings = Vec::new();
    if !empty.is_empty() {
        warnings.push(CommandWarning {
            code: codes::SETBACK_EMPTY.into(),
            message: format!(
                "{} parsel çekmelerine yetmiyor, yapı yaklaşma sınırı çizilmedi: {}.",
                empty.len(),
                empty.join(", ")
            ),
            path: Some("uids".into()),
        });
    }
    if !frontless.is_empty() {
        warnings.push(CommandWarning {
            code: codes::NO_ROAD_FRONT.into(),
            message: format!(
                "{} parsel hiçbir yola bakmıyor; en uzun kenarı ön sayıldı: {}. Cephesiz parsel olmaz (PAİY m.6).",
                frontless.len(),
                frontless.join(", ")
            ),
            path: Some("uids".into()),
        });
    }
    Ok(Checked {
        lines,
        rows,
        removed,
        warnings,
    })
}

/// A parcel's number as its line carries it.
fn number_text_of(n: &str) -> String {
    n.trim().to_owned()
}

/// The setback layer as a new drawing has it: dashed.
fn setback_layer() -> NewLayer {
    let mut layer = NewLayer::layer("Yapı yaklaşma sınırı");
    layer.id = Some(SETBACK_LAYER.to_owned());
    layer.style.line_type = kentos_commands::LineType::Dashed;
    layer
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningSetbacksDraw) -> CommandResult<()> {
    checks::passed_with(check(cx.doc, input).map(|c| c.warnings))
}

/// What it would write: the rows; writes nothing.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningSetbacksDraw,
) -> CommandResult<ZoningSetbacksDrawn> {
    match check(cx.doc, input) {
        Ok(c) => CommandResult::Completed {
            output: ZoningSetbacksDrawn {
                uids: Vec::new(),
                parcels: c.rows,
                removed: c.removed.len() as u32,
                revision: cx.doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and writes the lines as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningSetbacksDraw,
) -> CommandResult<ZoningSetbacksDrawn> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_SETBACKS_DRAW,
        kentos_commands::CAD_ZONING_SETBACKS_DRAW_VERSION,
        input,
        write,
    )
}

fn write(
    cx: &mut ExecutionContext<'_>,
    input: ZoningSetbacksDraw,
) -> CommandResult<ZoningSetbacksDrawn> {
    let c = match check(cx.doc, &input) {
        Ok(c) => c,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(STEP);
    if cx.doc.layers().get(SETBACK_LAYER).is_none()
        && let Err(refusal) = cx.doc.add_layer(setback_layer(), None, false)
    {
        return Stop::failed(error(codes::LAYER_NOT_FOUND, refusal.to_string(), None)).into();
    }
    if !c.removed.is_empty() {
        cx.doc.remove(&c.removed);
    }
    let slots = match cx.doc.add_many(c.lines, STEP) {
        Ok(s) => s,
        Err(full) => {
            return Stop::failed(error(codes::SLOTS_EXHAUSTED, full.to_string(), None)).into();
        }
    };
    CommandResult::Completed {
        output: ZoningSetbacksDrawn {
            uids: slots
                .iter()
                .map(|s| cx.doc.uid(*s).map(|u| u.to_string()).unwrap_or_default())
                .collect(),
            parcels: c.rows,
            removed: c.removed.len() as u32,
            revision: cx.doc.revision().to_string(),
        },
        warnings: c.warnings,
    }
}
