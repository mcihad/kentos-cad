//! The blocks a zoning plan's roads leave (ada; docs/adr/9255 §3–§5): the plan's boundary without the ground its
//! roads take and without the areas drawn by hand, the corners between two roads made by the plan's rule, each block
//! divided by the lines drawn in it. Without a boundary the blocks are what the roads close round, and the roads'
//! outer edge is given beside them.
//!
//! Every ring starts at its lowest vertex (by x, then y, to a tenth of a millimetre) and the blocks are in that order, so
//! the same plan gives the same blocks whatever order its lines were drawn in. The independent reference is
//! `scripts/fixtures/plan_block_cases.py` (`fixtures/plan-blocks/v1/cases.json`).

use crate::api::Op;
use crate::coords::Coords;
use crate::geom::arrangement::{Area, Ring, Rule, Source, edge_box, reverse_edge};
use crate::geom::bulge::{bulge_path_edges, bulge_ring_area};
use crate::geom::intersect::{Edge, closest_on_edge, point_at, ray_edge};
use crate::geom::overlay::overlay;
use crate::geom::region::{area_source, inside_area, net_area, ring_edges, split_area};
use crate::geom::ring_corners::{Corner, shape_corners};
use crate::geometry::Bounds;
use crate::op;
use crate::ops::plan_roads::{Network, PlanRoad, network, network_box, ring_at, travel};
use crate::vec2::{Vec2, cross, dot};
use kentos_num::{PI, atan2, maximum, round_half_up};

/// A line that divides the blocks it crosses (bölme çizgisi).
#[derive(Clone, Debug, PartialEq)]
pub struct PlanCut {
    pub pts: Vec<Vec2>,
    pub bulges: Option<Vec<f64>>,
}

crate::json_struct!(PlanCut { pts, bulges });

/// How far a corner goes back along an edge by the width of the road the edge faces.
#[derive(Clone, Debug, PartialEq)]
pub struct CornerStep {
    /// Roads narrower than this, m.
    pub below: f64,
    /// The measure there, m: how far a cut starts from the corner, or an arc's radius. 0: no corner.
    pub size: f64,
}

crate::json_struct!(CornerStep { below, size });

/// The plan's corner rule (köşe kırığı): a block's corner between two roads is cut straight, each edge set back by
/// the width of its own road, or rounded by the larger of the two measures.
#[derive(Clone, Debug, PartialEq)]
pub struct CornerRule {
    /// Rounded (yay) instead of cut straight (kırık).
    pub round: bool,
    /// By width, the narrowest first.
    pub steps: Vec<CornerStep>,
    /// The measure for the roads no step names.
    pub beyond: f64,
}

crate::json_struct!(CornerRule {
    round,
    steps,
    beyond
});

impl CornerRule {
    /// No corner is made.
    pub fn none() -> CornerRule {
        CornerRule {
            round: false,
            steps: Vec::new(),
            beyond: 0.0,
        }
    }

    /// The measure on an edge that faces a road `width` wide.
    pub fn size(&self, width: f64) -> f64 {
        self.steps
            .iter()
            .find(|s| width < s.below)
            .map_or(self.beyond, |s| s.size)
    }

    /// The corner between the edge that faces a road `before` wide and the next, that faces one `after` wide.
    pub fn between(&self, before: f64, after: f64) -> Option<Corner> {
        let (a, b) = (self.size(before), self.size(after));
        (a > 0.0 && b > 0.0 && a.is_finite() && b.is_finite()).then(|| {
            if self.round {
                Corner::Round(maximum(a, b))
            } else {
                Corner::Cut(a, b)
            }
        })
    }
}

/// A block's corner flatter than this is a bend of its road, not a corner, radians (30°).
const BEND: f64 = PI / 6.0;
/// A smaller block than this is no block, m²: what is left between two edges that all but meet.
pub const SMALLEST_BLOCK: f64 = 1.0;

/// What the plan's roads leave.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanFaces {
    pub blocks: Vec<Area>,
    /// The roads' outer edges where the plan has no boundary.
    pub outline: Vec<Ring>,
    /// Pieces smaller than a block, left out.
    pub crumbs: usize,
    /// Corners made by the rule, whole and for want of room smaller.
    pub corners: [usize; 2],
}

crate::json_struct!(out PlanFaces { blocks, outline, crumbs, corners });

/// The plan's blocks: `boundary` (empty: none) without the ground of `roads` and without the `fixed` areas, the
/// corners between two roads by `rule`, divided by `cuts`.
pub fn plan_blocks(
    roads: &[PlanRoad],
    boundary: &[Area],
    fixed: &[Area],
    cuts: &[PlanCut],
    rule: &CornerRule,
) -> PlanFaces {
    let mut out = PlanFaces {
        blocks: Vec::new(),
        outline: Vec::new(),
        crumbs: 0,
        corners: [0, 0],
    };
    let Some(o) = boundary
        .iter()
        .chain(fixed)
        .find_map(|a| a.outer.pts.first().copied())
        .or_else(|| roads.iter().find_map(|r| r.pts.first().copied()))
    else {
        return out;
    };
    let net = network(roads, boundary, o);
    let taken = covered(&net, fixed, o);
    let (sheet, frame) = match boundary {
        [] => match frame_round(&net, fixed, o) {
            Some((area, corner)) => (area_source(std::slice::from_ref(&area)), Some(corner)),
            None => return out,
        },
        list => (area_source(list), None),
    };
    let left = if taken.edges.is_empty() {
        overlay(&[sheet], Rule::First)
    } else {
        overlay(&[sheet, taken], Rule::FirstNotOthers)
    };
    for mut area in left {
        let outside = frame.is_some_and(|f| area.outer.pts.contains(&f));
        if outside {
            for hole in &area.holes {
                let (ring, made) = cornered(hole, &net, roads, rule, o);
                count(&mut out.corners, made);
                // The edge as the roads' own outline: counter-clockwise.
                out.outline.push(from_lowest(&backwards(&ring)));
            }
            continue;
        }
        if net_area(&area) < SMALLEST_BLOCK {
            out.crumbs += 1;
            continue;
        }
        let (outer, made) = cornered(&area.outer, &net, roads, rule, o);
        count(&mut out.corners, made);
        area.outer = outer;
        for hole in &mut area.holes {
            let (ring, made) = cornered(hole, &net, roads, rule, o);
            count(&mut out.corners, made);
            *hole = ring;
        }
        for piece in divided(&area, cuts) {
            if net_area(&piece) < SMALLEST_BLOCK {
                out.crumbs += 1;
                continue;
            }
            let mut holes: Vec<Ring> = piece.holes.iter().map(from_lowest).collect();
            holes.sort_by(|a, b| lower(&a.pts[0], &b.pts[0]));
            out.blocks.push(Area {
                outer: from_lowest(&piece.outer),
                holes,
            });
        }
    }
    out.blocks
        .sort_by(|a, b| lower(&a.outer.pts[0], &b.outer.pts[0]));
    out.outline.sort_by(|a, b| lower(&a.pts[0], &b.pts[0]));
    out
}

fn count(sum: &mut [usize; 2], made: [usize; 2]) {
    sum[0] += made[0];
    sum[1] += made[1];
}

/// By x, then y, to a tenth of a millimetre: the last digits of a computed place change with the order its lines were
/// met in, the block's start and its turn among the blocks do not.
fn lower(a: &Vec2, b: &Vec2) -> std::cmp::Ordering {
    let at = |v: f64| round_half_up(v * 1e4);
    at(a.x)
        .total_cmp(&at(b.x))
        .then(at(a.y).total_cmp(&at(b.y)))
}

/// What the roads and the fixed areas cover, as one source: every ring runs counter-clockwise, so a place is covered
/// where any of them goes round it.
fn covered(net: &Network, fixed: &[Area], o: Vec2) -> Source {
    let mut all: Vec<Area> = net
        .rings()
        .iter()
        .map(|ring| Area {
            outer: ring_at(ring, o),
            holes: Vec::new(),
        })
        .collect();
    all.extend(fixed.iter().cloned());
    area_source(&all)
}

/// A rectangle well outside everything the plan has, for a plan without a boundary, and its lowest corner.
fn frame_round(net: &Network, fixed: &[Area], o: Vec2) -> Option<(Area, Vec2)> {
    let mut b: Option<Bounds> = network_box(net);
    for e in fixed.iter().flat_map(|a| ring_edges(&a.outer)) {
        let e = edge_box(&e);
        let e = Bounds {
            min_x: e.min_x - o.x,
            min_y: e.min_y - o.y,
            max_x: e.max_x - o.x,
            max_y: e.max_y - o.y,
        };
        b = Some(b.map_or(e, |b| Bounds {
            min_x: kentos_num::minimum(b.min_x, e.min_x),
            min_y: kentos_num::minimum(b.min_y, e.min_y),
            max_x: kentos_num::maximum(b.max_x, e.max_x),
            max_y: kentos_num::maximum(b.max_y, e.max_y),
        }));
    }
    let b = b?;
    let pad = 100.0;
    let (x0, y0) = (b.min_x - pad + o.x, b.min_y - pad + o.y);
    let (x1, y1) = (b.max_x + pad + o.x, b.max_y + pad + o.y);
    let corner = Vec2::new(x0, y0);
    Some((
        Area {
            outer: Ring {
                pts: Coords::plane(vec![
                    corner,
                    Vec2::new(x1, y0),
                    Vec2::new(x1, y1),
                    Vec2::new(x0, y1),
                ]),
                bulges: None,
            },
            holes: Vec::new(),
        },
        corner,
    ))
}

/// A block's ring with its corners between two roads made: the block lies on its left, so its corners turn left.
fn cornered(
    ring: &Ring,
    net: &Network,
    roads: &[PlanRoad],
    rule: &CornerRule,
    o: Vec2,
) -> (Ring, [usize; 2]) {
    let ring = straightened(ring);
    let edges = ring_edges(&ring);
    let n = edges.len();
    let beside: Vec<Option<usize>> = edges
        .iter()
        .map(|e| {
            let m = point_at(e, 0.5);
            net.road_beside(Vec2::new(m.x - o.x, m.y - o.y))
        })
        .collect();
    let want: Vec<Option<Corner>> = (0..n)
        .map(|i| {
            let before = (i + n - 1) % n;
            let (a, b) = (beside[before]?, beside[i]?);
            if !(roads[a].corners && roads[b].corners) {
                return None;
            }
            let (u, v) = (travel(&edges[before], true), travel(&edges[i], false));
            if atan2(cross(u, v), dot(u, v)) < BEND {
                return None;
            }
            rule.between(roads[a].width, roads[b].width)
        })
        .collect();
    let shaped = shape_corners(&ring, &want);
    (shaped.ring, [shaped.whole, shaped.smaller])
}

/// The ring without the vertices its edges pass straight through (within a micrometre): where a road has a vertex
/// its sides have one, and a corner near it would find no room.
fn straightened(ring: &Ring) -> Ring {
    let n = ring.pts.len();
    if n < 4 || ring.pts.has_z() {
        return ring.clone();
    }
    let bulge = |i: usize| {
        ring.bulges
            .as_ref()
            .and_then(|b| b.get(i).copied())
            .unwrap_or(0.0)
    };
    let mut kept: Vec<usize> = (0..n).collect();
    let mut i = 0;
    while i < kept.len() && kept.len() > 3 {
        let m = kept.len();
        let (a, b, c) = (kept[(i + m - 1) % m], kept[i], kept[(i + 1) % m]);
        let through = bulge(a) == 0.0 && bulge(b) == 0.0 && {
            let e = Edge::Seg {
                a: ring.pts[a],
                b: ring.pts[c],
            };
            let at = closest_on_edge(&e, ring.pts[b]);
            at.d <= kentos_num::tol::TOUCH.metres() && at.t > 0.0 && at.t < 1.0
        };
        if through {
            kept.remove(i);
        } else {
            i += 1;
        }
    }
    let bulges: Vec<f64> = kept.iter().map(|&i| bulge(i)).collect();
    Ring {
        pts: ring.pts.pick(&kept),
        bulges: bulges.iter().any(|b| *b != 0.0).then_some(bulges),
    }
}

/// The ring starting at its lowest vertex.
fn from_lowest(ring: &Ring) -> Ring {
    let n = ring.pts.len();
    let first = (0..n)
        .min_by(|&a, &b| lower(&ring.pts[a], &ring.pts[b]))
        .unwrap_or(0);
    let order: Vec<usize> = (0..n).map(|k| (first + k) % n).collect();
    Ring {
        pts: ring.pts.pick(&order),
        bulges: ring.bulges.as_ref().map(|b| {
            order
                .iter()
                .map(|&i| b.get(i).copied().unwrap_or(0.0))
                .collect()
        }),
    }
}

/// The ring the other way round.
fn backwards(ring: &Ring) -> Ring {
    let ccw = bulge_ring_area(&ring.pts, ring.bulges.as_deref()) > 0.0;
    crate::geom::region::orient_ring(ring, !ccw)
}

/// The block divided by the lines that cross it. A line's end inside the block goes on the way it points to the first
/// thing it meets, the block's edge or another line: it was drawn to divide the block, and a road made narrower later
/// leaves it short.
fn divided(area: &Area, cuts: &[PlanCut]) -> Vec<Area> {
    let rim: Vec<Edge> = std::iter::once(&area.outer)
        .chain(&area.holes)
        .flat_map(ring_edges)
        .collect();
    let b = {
        let mut b = crate::geometry::empty_bounds();
        for e in &rim {
            let e = edge_box(e);
            crate::geometry::extend_bounds(&mut b, Vec2::new(e.min_x, e.min_y), 0.0);
            crate::geometry::extend_bounds(&mut b, Vec2::new(e.max_x, e.max_y), 0.0);
        }
        b
    };
    let mut lines: Vec<Vec<Edge>> = cuts
        .iter()
        .map(|c| {
            bulge_path_edges(&c.pts, c.bulges.as_deref(), false)
                .into_iter()
                .filter(|e| crate::geom::arrangement::edge_len(e) > 1e-9)
                .collect::<Vec<Edge>>()
        })
        .filter(|edges| {
            edges.iter().map(edge_box).any(|e| {
                e.min_x <= b.max_x && e.max_x >= b.min_x && e.min_y <= b.max_y && e.max_y >= b.min_y
            })
        })
        .collect();
    if lines.is_empty() {
        return vec![area.clone()];
    }
    for k in 0..lines.len() {
        // The end first: what is added goes after it, so the start is still the first edge.
        for at_end in [true, false] {
            let edge = if at_end {
                lines[k].last().copied()
            } else {
                lines[k].first().map(reverse_edge)
            };
            let Some(edge) = edge else {
                continue;
            };
            let p = point_at(&edge, 1.0);
            if !inside_area(area, p) {
                continue;
            }
            let others = || {
                rim.iter().chain(
                    lines
                        .iter()
                        .enumerate()
                        .filter(|(j, _)| *j != k)
                        .flat_map(|(_, l)| l.iter()),
                )
            };
            if others().any(|e| closest_on_edge(e, p).d <= 1e-6) {
                continue;
            }
            let u = travel(&edge, true);
            let reach = others()
                .flat_map(|e| ray_edge(p, u, e, 0.0))
                .min_by(f64::total_cmp);
            if let Some(t) = reach {
                // A millimetre past it, so the two surely cross; what sticks out divides nothing.
                let to = Vec2::new(p.x + u.x * (t + 1e-3), p.y + u.y * (t + 1e-3));
                match (edge, at_end) {
                    // A straight line grows: its old end makes no vertex on the blocks.
                    (Edge::Seg { a, .. }, true) => {
                        if let Some(last) = lines[k].last_mut() {
                            *last = Edge::Seg { a, b: to };
                        }
                    }
                    (Edge::Seg { a, .. }, false) => lines[k][0] = Edge::Seg { a: to, b: a },
                    (Edge::Arc { .. }, _) => lines[k].push(Edge::Seg { a: p, b: to }),
                }
            }
        }
    }
    let edges: Vec<Edge> = lines.into_iter().flatten().collect();
    split_area(
        area,
        &Source {
            edges,
            points: None,
            cut: Some(true),
            rise: None,
        },
    )
}

pub(crate) static OPS: &[Op] = &[op!(
    "planBlocks",
    |roads: Vec<PlanRoad>,
     boundary: Vec<Area>,
     fixed: Vec<Area>,
     cuts: Vec<PlanCut>,
     rule: CornerRule| plan_blocks(&roads, &boundary, &fixed, &cuts, &rule)
)];
