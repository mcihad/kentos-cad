//! A zoning plan's road areas (docs/adr/9255 §47): the closed sidewalk and median areas e-Plan asks for, worked out
//! from the plan's blocks and its roads' cross-section. `cad.zoning.roads.areas` draws them; the document's follower
//! redraws them when the roads or the blocks change (§50). One computation for both.
//!
//! - A block's sidewalk: each edge of the block facing a road (its middle half the road's width from the axis, to a
//!   millimetre) moves out by that road's sidewalk; an edge facing none but within a road's band and sidewalk (a corner
//!   cut) by the widest such sidewalk; the others stay. Consecutive moved edges meet where their lines cross
//!   ([`moved_ring`]); the sidewalk is that ring less the block whole.
//! - A road's median: its band the median's width about its axis, less every other road's band (its width, its ends
//!   run on by half the widest road).
//! - Every ring counter-clockwise (a hole clockwise) from its lowest vertex (by x, then y, to a tenth of a millimetre),
//!   straight rings without bulges; a block's or a road's pieces in the order of their lowest vertex.

use crate::coords::Coords;
use crate::geom::arrangement::{Area, Ring};
use crate::geom::bulge::{bulge_path_edges, segment_mid};
use crate::geom::intersect::{Edge, closest_on_edge, point_at};
use crate::geom::offset::{OffsetResult, offset_bulge_path};
use crate::geom::region::{orient_ring, subtract_areas};
use crate::geom::space::moved_ring;
use crate::vec2::Vec2;
use kentos_num::{hypot, maximum, minimum, round_half_up};

/// How near a block's edge must run to half a road's width from its axis to face it, m.
const FACES: f64 = 1e-3;

/// A road as its areas read it: its axis, width, sidewalk on each side and median, m.
#[derive(Clone, Debug, PartialEq)]
pub struct AreaRoad {
    pub pts: Vec<Vec2>,
    /// The bulge of the edge from each vertex; empty: straight.
    pub bulges: Vec<f64>,
    pub closed: bool,
    pub width: f64,
    pub sidewalk: f64,
    pub median: f64,
}

/// The sidewalks (in the blocks' order) and the medians (in the roads' order).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoadAreas {
    pub sidewalks: Vec<Area>,
    pub medians: Vec<Area>,
}

struct Road<'r> {
    road: &'r AreaRoad,
    edges: Vec<Edge>,
}

impl Road<'_> {
    fn distance(&self, p: Vec2) -> f64 {
        self.edges
            .iter()
            .map(|e| closest_on_edge(e, p).d)
            .fold(f64::INFINITY, minimum)
    }
}

/// The plan's road areas from its `blocks` and its `roads`.
pub fn road_areas(blocks: &[Area], roads: &[AreaRoad]) -> RoadAreas {
    let roads: Vec<Road<'_>> = roads
        .iter()
        .filter(|r| r.pts.len() >= 2)
        .map(|r| Road {
            road: r,
            edges: bulge_path_edges(&r.pts, Some(&r.bulges), r.closed),
        })
        .collect();
    let mut out = RoadAreas::default();
    if roads
        .iter()
        .all(|r| r.road.sidewalk <= 0.0 && r.road.median <= 0.0)
    {
        return out;
    }
    for b in blocks {
        out.sidewalks.extend(in_order(sidewalk(&roads, b)));
    }
    let widest = roads.iter().map(|r| r.road.width).fold(0.0, maximum);
    for (i, r) in roads
        .iter()
        .enumerate()
        .filter(|(_, r)| r.road.median > 0.0)
    {
        let Some(own) = band(r, r.road.median, 0.0) else {
            continue;
        };
        let others: Vec<Area> = roads
            .iter()
            .enumerate()
            .filter(|(k, _)| *k != i)
            .filter_map(|(_, q)| band(q, q.road.width, widest / 2.0))
            .collect();
        out.medians
            .extend(in_order(subtract_areas(&[own], &others)));
    }
    out
}

/// How far a block's edge with its middle at `mid` moves out.
fn reach(roads: &[Road<'_>], mid: Vec2) -> f64 {
    let facing: Vec<&Road<'_>> = roads
        .iter()
        .filter(|r| (r.distance(mid) - r.road.width / 2.0).abs() <= FACES)
        .collect();
    if !facing.is_empty() {
        return facing.iter().map(|r| r.road.sidewalk).fold(0.0, maximum);
    }
    roads
        .iter()
        .filter(|r| {
            r.road.sidewalk > 0.0 && r.distance(mid) <= r.road.width / 2.0 + r.road.sidewalk + FACES
        })
        .map(|r| r.road.sidewalk)
        .fold(0.0, maximum)
}

/// The sidewalk round a block: its outer ring with each edge moved out by its reach, less the block whole.
fn sidewalk(roads: &[Road<'_>], a: &Area) -> Vec<Area> {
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

/// The unit direction an edge runs at its start (`t` 0) or its end (`t` 1).
fn tangent(e: &Edge, t: f64) -> Vec2 {
    let a = point_at(e, t);
    let b = point_at(e, if t < 0.5 { t + 1e-6 } else { t - 1e-6 });
    let (dx, dy) = if t < 0.5 {
        (b.x - a.x, b.y - a.y)
    } else {
        (a.x - b.x, a.y - b.y)
    };
    let l = hypot(dx, dy);
    Vec2::new(dx / l, dy / l)
}

/// A road's band `width` wide about its axis, its ends run on straight by `run_on`; none when the offset cannot be.
fn band(r: &Road<'_>, width: f64, run_on: f64) -> Option<Area> {
    let mut axis = r.road.pts.clone();
    let mut bulges: Vec<f64> = (0..axis.len())
        .map(|i| r.road.bulges.get(i).copied().unwrap_or(0.0))
        .collect();
    if run_on > 0.0 && !r.road.closed {
        let n = axis.len();
        let (d0, d1) = (
            tangent(r.edges.first()?, 0.0),
            tangent(r.edges.last()?, 1.0),
        );
        axis.insert(
            0,
            Vec2::new(axis[0].x - d0.x * run_on, axis[0].y - d0.y * run_on),
        );
        bulges.insert(0, 0.0);
        let end = axis[n];
        axis.push(Vec2::new(end.x + d1.x * run_on, end.y + d1.y * run_on));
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

/// The key of a point to a tenth of a millimetre.
fn key(p: Vec2) -> (f64, f64) {
    (round_half_up(p.x * 1e4), round_half_up(p.y * 1e4))
}

/// A ring counter-clockwise (`ccw`) or clockwise from its lowest vertex; no bulges when straight.
fn canonical(r: &Ring, ccw: bool) -> Ring {
    let r = orient_ring(r, ccw);
    let pts = r.pts.as_slice();
    let n = pts.len();
    let low = (0..n)
        .min_by(|&a, &b| {
            let (ka, kb) = (key(pts[a]), key(pts[b]));
            ka.0.total_cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
        })
        .unwrap_or(0);
    let turned: Vec<Vec2> = (0..n).map(|k| pts[(low + k) % n]).collect();
    let bulges = r
        .bulges
        .as_ref()
        .filter(|b| b.iter().any(|v| *v != 0.0))
        .map(|b| (0..n).map(|k| b[(low + k) % n]).collect());
    Ring {
        pts: Coords::plane(turned),
        bulges,
    }
}

/// Pieces written canonically, in the order of their lowest vertex.
fn in_order(pieces: Vec<Area>) -> Vec<Area> {
    let mut out: Vec<Area> = pieces
        .iter()
        .map(|a| Area {
            outer: canonical(&a.outer, true),
            holes: a.holes.iter().map(|h| canonical(h, false)).collect(),
        })
        .collect();
    out.sort_by(|a, b| {
        let first = |a: &Area| {
            a.outer
                .pts
                .as_slice()
                .first()
                .map_or((0.0, 0.0), |p| key(*p))
        };
        let (ka, kb) = (first(a), first(b));
        ka.0.total_cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
    });
    out
}
