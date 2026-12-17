//! `cad.zoning.roads.areas` v1 (Yol alanları, docs/adr/9255 §47): the closed areas e-Plan asks of a plan's roads, drawn
//! from their cross-section — every block's sidewalk round it (its edges facing a road moved out by that road's
//! `Kaldirim`, less the block) and every road's median (its band `Refuj` wide, less the other roads' bands). The old
//! areas go by the drawing's rules (docs/adr/9401 §10), in the same step. The headless server, Python and MCP run it
//! from the catalog; the shared cases are `fixtures/commands/v1/cad.zoning.roads.areas.json`
//! (`scripts/fixtures/zoning_road_areas_cases.py`).

use kentos_commands::{
    CommandResult, CommandWarning, EntitiesCreate, EntitiesDelete, Entity, EntityGeometry,
    NewObject, PLAN_ROAD_MEDIAN, PLAN_ROAD_SIDEWALK, PlanPart, RingGeometry, Vec2,
    ZONING_ROAD_AREA_ATTR, ZoningRoadAreas, ZoningRoadAreasMade, ZoningRoadAreasPlan,
};
use kentos_domain::Document;
use kentos_domain::plan_sources::{areas_of, attr_number};
use kentos_geometry_core::Vec2 as P;
use kentos_geometry_core::coords::Coords;
use kentos_geometry_core::geom::arrangement::{Area, Ring};
use kentos_geometry_core::geom::bulge::{bulge_path_edges, segment_mid};
use kentos_geometry_core::geom::intersect::{Edge, closest_on_edge};
use kentos_geometry_core::geom::offset::{OffsetResult, offset_bulge_path};
use kentos_geometry_core::geom::region::{orient_ring, subtract_areas};
use kentos_geometry_core::geom::space::moved_ring;

use crate::checks::{self, Stop, error};
use crate::{ExecutionContext, codes, create, delete, zoning_roads};

/// The undo step's name.
pub const STEP: &str = "Yol alanları";
/// What the areas are, as their attribute says.
pub const SIDEWALK: &str = "kaldırım";
pub const MEDIAN: &str = "refüj";
/// How near a block's edge must run to half a road's width from its axis to face it, m.
const FACES: f64 = 1e-3;

/// A road of the plan as the areas read it.
struct Road {
    edges: Vec<Edge>,
    axis: Vec<P>,
    bulges: Vec<f64>,
    width: f64,
    sidewalk: f64,
    median: f64,
}

impl Road {
    fn distance(&self, p: P) -> f64 {
        self.edges
            .iter()
            .map(|e| closest_on_edge(e, p).d)
            .fold(f64::INFINITY, f64::min)
    }
}

/// The plan's roads, in its order.
fn roads(doc: &Document) -> Vec<Road> {
    doc.plan_slots()
        .filter_map(|s| doc.get(s))
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Road))
        .filter_map(|e| {
            let (width, _, _) = zoning_roads::road_values(e)?;
            let axis: Vec<P> = zoning_roads::centre_line(e)
                .iter()
                .map(|q| P::new(q.x, q.y))
                .collect();
            if axis.len() < 2 {
                return None;
            }
            let bulges = match e {
                Entity::Polyline(p) => p.bulges.clone().unwrap_or_default(),
                _ => Vec::new(),
            };
            let closed = matches!(e, Entity::Polyline(p) if p.closed);
            let positive = |k: &str| attr_number(e, k).filter(|v| *v > 0.0).unwrap_or(0.0);
            Some(Road {
                edges: bulge_path_edges(&axis, Some(&bulges), closed),
                axis,
                bulges,
                width,
                sidewalk: positive(PLAN_ROAD_SIDEWALK),
                median: positive(PLAN_ROAD_MEDIAN),
            })
        })
        .collect()
}

/// How far a block's edge moves out: the sidewalk of the road it faces; else, for an edge within a road's band and its
/// sidewalk (a corner cut between two roads), the widest such sidewalk; else 0.
fn reach(roads: &[Road], mid: P) -> f64 {
    let facing: Vec<&Road> = roads
        .iter()
        .filter(|r| (r.distance(mid) - r.width / 2.0).abs() <= FACES)
        .collect();
    if !facing.is_empty() {
        return facing.iter().map(|r| r.sidewalk).fold(0.0, f64::max);
    }
    roads
        .iter()
        .filter(|r| r.sidewalk > 0.0 && r.distance(mid) <= r.width / 2.0 + r.sidewalk + FACES)
        .map(|r| r.sidewalk)
        .fold(0.0, f64::max)
}

/// The sidewalk round a block's area: its outer ring with each edge moved out by its reach, less the block whole.
fn sidewalk(roads: &[Road], a: &Area) -> Vec<Area> {
    let outer = orient_ring(&a.outer, true);
    let n = outer.pts.len();
    let pts = outer.pts.as_slice();
    let bulge = |i: usize| outer.bulges.as_ref().map_or(0.0, |b| b[i]);
    let reaches: Vec<f64> = (0..n)
        .map(|i| reach(roads, segment_mid(pts[i], pts[(i + 1) % n], bulge(i))))
        .collect();
    if reaches.iter().all(|r| *r == 0.0) {
        return Vec::new();
    }
    let moved = moved_ring(&outer, &reaches);
    let whole = Area {
        outer: outer.clone(),
        holes: Vec::new(),
    };
    subtract_areas(
        &[Area {
            outer: moved,
            holes: Vec::new(),
        }],
        &[whole],
    )
}

/// A road's band `width` wide about its axis, its ends run on straight by `run_on`; none when the offset cannot be.
fn band(r: &Road, width: f64, run_on: f64) -> Option<Area> {
    let mut axis = r.axis.clone();
    let mut bulges: Vec<f64> = (0..axis.len())
        .map(|i| r.bulges.get(i).copied().unwrap_or(0.0))
        .collect();
    if run_on > 0.0 {
        let n = axis.len();
        let first = r.edges.first()?;
        let last = r.edges.last()?;
        let (d0, d1) = (tangent(first, 0.0), tangent(last, 1.0));
        axis.insert(
            0,
            P::new(axis[0].x - d0.x * run_on, axis[0].y - d0.y * run_on),
        );
        bulges.insert(0, 0.0);
        let end = axis[n];
        axis.push(P::new(end.x + d1.x * run_on, end.y + d1.y * run_on));
        bulges.push(0.0);
    }
    let side = |d: f64| match offset_bulge_path(&axis, &bulges, d, false) {
        OffsetResult::Path { pts, bulges } => Some((pts, bulges)),
        OffsetResult::Error { .. } => None,
    };
    let (left, lb) = side(width / 2.0)?;
    let (right, rb) = side(-width / 2.0)?;
    let mut pts = left.clone();
    let mut ring_bulges: Vec<f64> = (0..left.len())
        .map(|i| {
            if i + 1 < left.len() {
                lb.get(i).copied().unwrap_or(0.0)
            } else {
                0.0
            }
        })
        .collect();
    for k in (0..right.len()).rev() {
        pts.push(right[k]);
        ring_bulges.push(if k > 0 {
            -rb.get(k - 1).copied().unwrap_or(0.0)
        } else {
            0.0
        });
    }
    let curved = ring_bulges.iter().any(|b| *b != 0.0);
    Some(Area {
        outer: orient_ring(
            &Ring {
                pts: Coords::plane(pts),
                bulges: curved.then_some(ring_bulges),
            },
            true,
        ),
        holes: Vec::new(),
    })
}

/// The unit direction an edge runs at its parameter `t` (0: its start, 1: its end).
fn tangent(e: &Edge, t: f64) -> P {
    let a = kentos_geometry_core::geom::intersect::point_at(e, t);
    let b = kentos_geometry_core::geom::intersect::point_at(
        e,
        if t < 0.5 { t + 1e-6 } else { t - 1e-6 },
    );
    let (dx, dy) = if t < 0.5 {
        (b.x - a.x, b.y - a.y)
    } else {
        (a.x - b.x, a.y - b.y)
    };
    let l = kentos_num::hypot(dx, dy);
    P::new(dx / l, dy / l)
}

/// A ring as the areas write it: counter-clockwise for an outer ring (clockwise for a hole), from its lowest vertex (by
/// x, then y).
fn written(r: &Ring, ccw: bool) -> (Vec<Vec2>, Option<Vec<f64>>) {
    let r = orient_ring(r, ccw);
    let pts = r.pts.as_slice();
    let n = pts.len();
    let low = (0..n)
        .min_by(|&a, &b| {
            let key = |i: usize| {
                (
                    kentos_num::round_half_up(pts[i].x * 1e4),
                    kentos_num::round_half_up(pts[i].y * 1e4),
                )
            };
            let (ka, kb) = (key(a), key(b));
            ka.0.total_cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
        })
        .unwrap_or(0);
    let out: Vec<Vec2> = (0..n)
        .map(|k| {
            let p = pts[(low + k) % n];
            Vec2 { x: p.x, y: p.y }
        })
        .collect();
    let bulges = r
        .bulges
        .as_ref()
        .filter(|b| b.iter().any(|v| *v != 0.0))
        .map(|b| (0..n).map(|k| b[(low + k) % n]).collect());
    (out, bulges)
}

/// Pieces in the order of their lowest vertex (by x, then y): the same plan gives the same areas.
fn in_order(mut pieces: Vec<Area>) -> Vec<Area> {
    let low = |a: &Area| {
        let (pts, _) = written(&a.outer, true);
        pts.first().map_or((0.0, 0.0), |p| {
            (
                kentos_num::round_half_up(p.x * 1e4),
                kentos_num::round_half_up(p.y * 1e4),
            )
        })
    };
    pieces.sort_by(|a, b| {
        let (ka, kb) = (low(a), low(b));
        ka.0.total_cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
    });
    pieces
}

fn object(a: &Area, what: &str) -> NewObject {
    let (pts, bulges) = written(&a.outer, true);
    let holes: Vec<RingGeometry> = a
        .holes
        .iter()
        .map(|h| {
            let (pts, bulges) = written(h, false);
            RingGeometry {
                pts,
                bulges,
                zs: None,
            }
        })
        .collect();
    NewObject {
        geometry: EntityGeometry::Polygon {
            pts,
            bulges,
            holes: (!holes.is_empty()).then_some(holes),
            zs: None,
            parts: None,
        },
        color: None,
        line_weight: None,
        line_type: None,
        line_pattern: None,
        attrs: Some(std::iter::once((ZONING_ROAD_AREA_ATTR.to_owned(), what.to_owned())).collect()),
        label: None,
        label_of: None,
        label_scale: None,
        symbol: None,
        order: None,
        transparency: None,
        background: None,
    }
}

/// What may be written.
struct Checked {
    sidewalks: u32,
    medians: u32,
    objects: Vec<NewObject>,
    removed: Vec<String>,
    warnings: Vec<CommandWarning>,
}

fn check(doc: &Document, input: &ZoningRoadAreas) -> Result<Checked, Stop> {
    checks::revision(doc, input.expected_revision.as_deref())?;
    let roads = roads(doc);
    if roads.is_empty() {
        return Err(Stop::failed(error(
            codes::NO_ZONING_PLAN,
            "Planın yolu yok: yol alanları yolların kaldırımından ve refüjünden çizilir. Önce Yol ile planın yollarını çizin.".into(),
            None,
        )));
    }
    let warnings = checks::layer(doc, &input.layer_id)?;
    let removed = crate::marks::marked(doc, ZONING_ROAD_AREA_ATTR).map_err(|name| {
        Stop::failed(error(
            codes::LAYER_LOCKED,
            crate::marks::locked_words("Eski yol alanları", &name),
            None,
        ))
    })?;
    let mut objects = Vec::new();
    let mut sidewalks = 0u32;
    for e in doc
        .plan_slots()
        .filter_map(|s| doc.get(s))
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Block))
    {
        for a in areas_of(e) {
            for piece in in_order(sidewalk(&roads, &a)) {
                objects.push(object(&piece, SIDEWALK));
                sidewalks += 1;
            }
        }
    }
    let widest = roads.iter().map(|r| r.width).fold(0.0, f64::max);
    let mut medians = 0u32;
    for (i, r) in roads.iter().enumerate().filter(|(_, r)| r.median > 0.0) {
        let Some(own) = band(r, r.median, 0.0) else {
            continue;
        };
        let others: Vec<Area> = roads
            .iter()
            .enumerate()
            .filter(|(k, _)| *k != i)
            .filter_map(|(_, q)| band(q, q.width, widest / 2.0))
            .collect();
        for piece in in_order(subtract_areas(&[own], &others)) {
            objects.push(object(&piece, MEDIAN));
            medians += 1;
        }
    }
    Ok(Checked {
        sidewalks,
        medians,
        objects,
        removed,
        warnings,
    })
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningRoadAreas) -> CommandResult<()> {
    checks::passed_with(check(cx.doc, input).map(|c| c.warnings))
}

/// What execute would write now; writes nothing.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningRoadAreas,
) -> CommandResult<ZoningRoadAreasPlan> {
    match check(cx.doc, input) {
        Ok(c) => CommandResult::Completed {
            output: ZoningRoadAreasPlan {
                sidewalks: c.sidewalks,
                medians: c.medians,
                objects: c.objects,
                removed: c.removed,
                revision: cx.doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again, takes the old areas away and draws the new ones as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningRoadAreas,
) -> CommandResult<ZoningRoadAreasMade> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_ROADS_AREAS,
        kentos_commands::CAD_ZONING_ROADS_AREAS_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningRoadAreas,
) -> CommandResult<ZoningRoadAreasMade> {
    let c = match check(cx.doc, &input) {
        Ok(c) => c,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(STEP);
    if !c.removed.is_empty() {
        let gone = delete::execute(
            &mut ExecutionContext::new(cx.doc),
            EntitiesDelete {
                uids: c.removed.clone(),
                expected_revision: None,
            },
        );
        if !matches!(gone, CommandResult::Completed { .. }) {
            return crate::trim::relay(gone);
        }
    }
    let created = if c.objects.is_empty() {
        Vec::new()
    } else {
        let made = create::execute(
            &mut ExecutionContext::new(cx.doc),
            EntitiesCreate {
                layer_id: input.layer_id,
                objects: c.objects,
                operation: None,
                expected_revision: None,
            },
        );
        match made {
            CommandResult::Completed { output, .. } => output.created,
            other => return crate::trim::relay(other),
        }
    };
    CommandResult::Completed {
        output: ZoningRoadAreasMade {
            sidewalks: c.sidewalks,
            medians: c.medians,
            created,
            removed: c.removed,
            revision: cx.doc.revision().to_string(),
        },
        warnings: c.warnings,
    }
}
