//! İskelet yöntemi (docs/adr/9255 §54; the research note's recipe, `docs/research/2026-12-16-imar-plani-dunya-araclari.md`
//! §11.3): a block laid out in parcels that each face a road, by the straight skeleton of its outline.
//!
//! 1. **Outline.** A corner cut between two roads (an edge facing no road between two that face one, turning left, its
//!    ends no farther from the sharp corner than the plan's corner rule's largest measure; an arc also tangent to both)
//!    is made sharp again; other arcs become straight edges round them (outside the block). The parcels are cut back
//!    to the block at the end: the corner parcel loses the cut corner.
//! 2. **Strips.** Every edge facing a road moves into the block at one speed, the others stand still: each road edge's
//!    face of the skeleton is its strip. Edges in a row facing one road and turning less than 30° (a road's bend, as
//!    the plan's corner rule reads one) make one front.
//! 3. **Corners squared.** Where two fronts meet at a corner turning left, the corner goes to the wider road (the
//!    longer front of equals, the front before it of equal ones): the strip losing it is cut square to its front from
//!    the far end of the corner's diagonal, and the piece goes to the winner. Not when the foot falls off the loser's
//!    edge, or past what its other end lost.
//! 4. **Cuts.** Each strip is cut square to its front every `frontage` along what of its front is left to it, the
//!    remainder spread, given to the last or kept apart; the ends that took a corner are `corner_extra` wider.
//! 5. **Tidied.** A piece facing no road joins the neighbour it shares the longest edge with.
//!
//! Deterministic: the same block gives the same parcels.

use crate::coords::Coords;
use crate::geom::arrangement::{Area, Ring, Source};
use crate::geom::bulge::{bulge_arc, bulge_at};
use crate::geom::intersect::Edge;
use crate::geom::region::{intersect_areas, net_area, split_area, union_areas};
use crate::geom::roof_skeleton::{Face, Fail, faces};
use crate::vec2::Vec2;
use kentos_num::{PI, cos, hypot, maximum, minimum, sin};

/// The most parcels a block is cut into.
pub const MOST: usize = 500;
/// How near a piece's edge must lie to a front to run along it, m.
const ON: f64 = 1e-6;
/// A bend of a front less than this is the road's bend, not a corner (the plan's corner rule, docs/adr/9255 §4).
const BEND: f64 = PI / 6.0;
/// How far an arc's straight edges may stand off it, m: the skeleton only places the cut lines.
const ARC_OFF: f64 = 0.1;
/// The most straight edges an arc becomes.
const ARC_MOST: usize = 16;

/// What is left of the remainder of a front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remainder {
    /// Shared out: every parcel of the strip equally wide.
    Spread,
    /// Given to the last parcel.
    Last,
    /// A parcel of its own.
    Separate,
}

/// What the block is laid out by.
#[derive(Clone, Debug)]
pub struct SkeletonLayout {
    /// For each edge of the block's outer ring, the road it faces (an index, the same for one road) and its width.
    pub roads: Vec<Option<(usize, f64)>>,
    /// The width of a parcel along its front, m.
    pub frontage: f64,
    /// How much wider a parcel at an end that took a corner is, m.
    pub corner_extra: f64,
    pub remainder: Remainder,
    /// The largest measure of the plan's corner rule, m: how far a cut corner's ends lie from the sharp corner.
    pub corner_measure: f64,
}

/// A parcel: its area and its width along its own front.
#[derive(Clone, Debug)]
pub struct SkeletonParcel {
    pub area: Area,
    pub wide: f64,
}

/// Why a block cannot be laid out by its skeleton.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkeletonFail {
    /// The block has holes.
    Holes,
    /// No edge faces a road.
    NoRoad,
    /// An edge facing a road runs on in one line with one that does not.
    Collinear,
    /// The skeleton could not be had.
    Stuck,
    /// It would make this many parcels, more than [`MOST`].
    TooMany(usize),
}

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

fn unit(a: Vec2, b: Vec2) -> Vec2 {
    let l = hypot(b.x - a.x, b.y - a.y);
    v((b.x - a.x) / l, (b.y - a.y) / l)
}

fn cross(a: Vec2, b: Vec2) -> f64 {
    a.x * b.y - a.y * b.x
}

fn ring_of(pts: Vec<Vec2>) -> Area {
    Area {
        outer: Ring {
            pts: Coords::plane(pts),
            bulges: None,
        },
        holes: Vec::new(),
    }
}

/// The block's outline for the skeleton (step 1): its points, counter-clockwise, and the block edge each of its edges
/// runs along; and whether it is the block's own ring.
fn outline(
    block: &Area,
    roads: &[Option<(usize, f64)>],
    measure: f64,
) -> (Vec<Vec2>, Vec<usize>, bool) {
    let pts = block.outer.pts.as_slice();
    let bulges = block.outer.bulges.as_deref();
    let n = pts.len();
    let straight = |i: usize| bulge_at(bulges, i) == 0.0;
    let tol = 1e-9 * maximum(measure, 1.0);
    // The sharp corner a cut corner stands for, by the edge it cuts.
    let sharp = |i: usize| -> Option<Vec2> {
        let (before, after) = ((i + n - 1) % n, (i + 1) % n);
        if roads[i].is_some() || roads[before].is_none() || roads[after].is_none() {
            return None;
        }
        if !straight(before) || !straight(after) {
            return None;
        }
        let (a, b) = (pts[i], pts[after]);
        let (d1, d2) = (unit(pts[before], a), unit(b, pts[(i + 2) % n]));
        let c = cross(d1, d2);
        if c <= 1e-12 {
            return None;
        }
        let ba = v(b.x - a.x, b.y - a.y);
        let (s, u) = (cross(ba, d2) / c, cross(d1, ba) / c);
        let near = match bulge_arc(a, b, bulge_at(bulges, i)) {
            None => s <= measure + tol && u <= measure + tol,
            // An arc rounding the corner: tangent to both edges, its radius within the rule.
            Some(arc) => {
                let along =
                    |p: Vec2, d: Vec2| ((p.x - arc.c.x) * d.x + (p.y - arc.c.y) * d.y).abs();
                arc.sweep > 0.0
                    && arc.r <= measure + tol
                    && along(a, d1) <= 1e-6 * arc.r
                    && along(b, d2) <= 1e-6 * arc.r
            }
        };
        (s > 0.0 && u > 0.0 && near).then(|| v(a.x + d1.x * s, a.y + d1.y * s))
    };
    let cuts: Vec<Option<Vec2>> = (0..n).map(sharp).collect();
    let mut out: Vec<Vec2> = Vec::with_capacity(n);
    let mut origin: Vec<usize> = Vec::with_capacity(n);
    let mut own = true;
    for j in 0..n {
        if let Some(x) = cuts[j] {
            out.push(x);
            origin.push((j + 1) % n);
            own = false;
            continue;
        }
        if cuts[(j + n - 1) % n].is_some() {
            continue;
        }
        out.push(pts[j]);
        origin.push(j);
        if let Some(arc) = bulge_arc(pts[j], pts[(j + 1) % n], bulge_at(bulges, j)) {
            own = false;
            // Straight edges round the arc: tangent to it where it bows out of the block (counter-clockwise), its
            // chords where it bows in; either way the outline holds the block.
            let off = ARC_OFF / arc.r;
            let step = 2.0 * kentos_num::acos(1.0 / (1.0 + off));
            let pieces =
                ((arc.sweep.abs() / minimum(step, BEND)).ceil() as usize).clamp(1, ARC_MOST);
            let phi = arc.sweep / pieces as f64;
            let at = |t: f64, r: f64| v(arc.c.x + r * cos(t), arc.c.y + r * sin(t));
            if arc.sweep > 0.0 {
                let r = arc.r / cos(phi / 2.0);
                for k in 0..pieces {
                    out.push(at(arc.a0 + phi * (k as f64 + 0.5), r));
                    origin.push(j);
                }
            } else {
                for k in 1..pieces {
                    out.push(at(arc.a0 + phi * k as f64, arc.r));
                    origin.push(j);
                }
            }
        }
    }
    // No edge of no length.
    let mut k = 0;
    while k < out.len() && out.len() > 3 {
        let next = (k + 1) % out.len();
        if hypot(out[next].x - out[k].x, out[next].y - out[k].y) <= 1e-9 * maximum(measure, 1.0) {
            out.remove(next);
            origin.remove(next);
        } else {
            k += 1;
        }
    }
    (out, origin, own)
}

/// A front: the outline's edges in a row facing one road and bending less than [`BEND`] at each joint.
struct Front {
    edges: Vec<usize>,
    road: usize,
    width: f64,
}

fn fronts(pts: &[Vec2], road: &[Option<(usize, f64)>]) -> Vec<Front> {
    let m = pts.len();
    let dir = |k: usize| unit(pts[k], pts[(k + 1) % m]);
    let joins = |k: usize| {
        let prev = (k + m - 1) % m;
        match (road[prev], road[k]) {
            (Some((a, _)), Some((b, _))) if a == b => {
                let (d1, d2) = (dir(prev), dir(k));
                kentos_num::atan2(cross(d1, d2), d1.x * d2.x + d1.y * d2.y).abs() < BEND
            }
            _ => false,
        }
    };
    // Start where a front starts, so none wraps round the ring's first point.
    let first = (0..m)
        .find(|&k| road[k].is_some() && !joins(k))
        .unwrap_or(0);
    let mut out: Vec<Front> = Vec::new();
    for i in 0..m {
        let k = (first + i) % m;
        let Some((r, w)) = road[k] else { continue };
        match out.last_mut() {
            Some(f) if joins(k) && f.edges.last() == Some(&((k + m - 1) % m)) => f.edges.push(k),
            _ => out.push(Front {
                edges: vec![k],
                road: r,
                width: w,
            }),
        }
    }
    out
}

fn face_area(face: &Face) -> Area {
    ring_of(face.iter().map(|(p, _)| *p).collect())
}

fn same(p: Vec2, q: Vec2, tol: f64) -> bool {
    hypot(p.x - q.x, p.y - q.y) <= tol
}

/// The far end of the diagonal between the loser's face and the winner's from the joint: walking the loser's face
/// from the joint end of its edge away from the edge, the last of the first run of points the winner's face has too.
fn diagonal_end(loser: &Face, winner: &Face, at_start: bool, tol: f64) -> Option<Vec2> {
    let k = loser.len();
    let walk: Vec<Vec2> = if at_start {
        (0..k).map(|i| loser[(k - i) % k].0).collect()
    } else {
        (1..k + 1).map(|i| loser[i % k].0).collect()
    };
    let shared = |p: Vec2| winner.iter().any(|(q, _)| same(p, *q, tol));
    // Not past the other end of the loser's edge.
    let walk = &walk[..k - 1];
    let first = walk.iter().position(|p| shared(*p))?;
    let run = walk[first..].iter().take_while(|p| shared(**p)).count();
    (run >= 1).then(|| walk[first + run - 1])
}

/// The pieces of `areas` the segment from `a` to `b` cuts them into.
fn cut_by(areas: &[Area], segments: Vec<Edge>) -> Vec<Area> {
    if segments.is_empty() {
        return areas.to_vec();
    }
    let source = Source {
        edges: segments,
        points: None,
        cut: Some(true),
        rise: None,
    };
    areas
        .iter()
        .flat_map(|a| split_area(a, &source))
        .filter(|p| net_area(p) > ON)
        .collect()
}

fn centroid(a: &Area) -> Vec2 {
    let pts = a.outer.pts.as_slice();
    let ring: Vec<[f64; 2]> = pts.iter().map(|p| [p.x, p.y]).collect();
    crate::geometry::ring_centroid(&ring).map_or(pts[0], |[x, y]| v(x, y))
}

/// How long `a`'s outer ring runs along the segments.
fn along(a: &Area, segments: &[(Vec2, Vec2)]) -> f64 {
    let pts = a.outer.pts.as_slice();
    let n = pts.len();
    (0..n)
        .map(|i| (pts[i], pts[(i + 1) % n]))
        .filter(|(p, q)| {
            segments.iter().any(|(a, b)| {
                crate::geometry::dist_to_segment(*p, *a, *b) <= ON
                    && crate::geometry::dist_to_segment(*q, *a, *b) <= ON
            })
        })
        .map(|(p, q)| hypot(q.x - p.x, q.y - p.y))
        .sum()
}

/// Where the cuts fall along a front `span` long from `from` (step 4): as the strips method cuts.
fn positions(from: f64, span: f64, frontage: f64, remainder: Remainder) -> Vec<f64> {
    if span <= 1e-9 {
        return Vec::new();
    }
    let whole = maximum((span / frontage + 1e-9).floor(), 1.0) as usize;
    match remainder {
        Remainder::Spread => (1..whole)
            .map(|k| from + k as f64 * span / whole as f64)
            .collect(),
        Remainder::Last => (1..whole).map(|k| from + k as f64 * frontage).collect(),
        Remainder::Separate => (1..=whole)
            .map(|k| from + k as f64 * frontage)
            .filter(|c| from + span - c > 1e-6)
            .collect(),
    }
}

/// The ring without repeated points or points the ring runs straight through.
fn tidy(a: Area) -> Area {
    let mut pts: Vec<Vec2> = a.outer.pts.as_slice().to_vec();
    let mut changed = true;
    while changed && pts.len() > 3 {
        changed = false;
        for i in 0..pts.len() {
            let n = pts.len();
            let (p, q, r) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let (l1, l2) = (hypot(q.x - p.x, q.y - p.y), hypot(r.x - q.x, r.y - q.y));
            let c = cross(v(q.x - p.x, q.y - p.y), v(r.x - q.x, r.y - q.y));
            if l1 <= ON
                || l2 <= ON
                || (c.abs() <= 1e-9 * l1 * l2
                    && (q.x - p.x) * (r.x - q.x) + (q.y - p.y) * (r.y - q.y) > 0.0)
            {
                pts.remove(i);
                changed = true;
                break;
            }
        }
    }
    Area {
        outer: Ring {
            pts: Coords::plane(pts),
            bulges: None,
        },
        holes: a.holes,
    }
}

/// The block run counter-clockwise, with its edges' roads.
fn counter_clockwise(
    block: &Area,
    roads: &[Option<(usize, f64)>],
) -> (Area, Vec<Option<(usize, f64)>>) {
    let pts = block.outer.pts.as_slice();
    let n = pts.len();
    let twice: f64 = (0..n).map(|i| cross(pts[i], pts[(i + 1) % n])).sum();
    if twice >= 0.0 {
        return (block.clone(), roads.to_vec());
    }
    // Edge j of the reversed ring is edge n − 2 − j of the ring, run backwards.
    let back = |j: usize| (2 * n - 2 - j) % n;
    let flipped = Area {
        outer: Ring {
            pts: Coords::plane((0..n).map(|j| pts[n - 1 - j]).collect()),
            bulges: block.outer.bulges.as_ref().map(|b| {
                (0..n)
                    .map(|j| -b.get(back(j)).copied().unwrap_or(0.0))
                    .collect()
            }),
        },
        holes: block.holes.clone(),
    };
    (flipped, (0..n).map(|j| roads[back(j)]).collect())
}

/// The block's parcels by its skeleton.
pub fn skeleton_parcels(
    block: &Area,
    layout: &SkeletonLayout,
) -> Result<Vec<SkeletonParcel>, SkeletonFail> {
    if !block.holes.is_empty() {
        return Err(SkeletonFail::Holes);
    }
    if layout.roads.iter().all(Option::is_none) {
        return Err(SkeletonFail::NoRoad);
    }
    let (block, roads) = counter_clockwise(block, &layout.roads);
    let block = &block;
    let (pts, origin, own) = outline(block, &roads, layout.corner_measure);
    let m = pts.len();
    let road: Vec<Option<(usize, f64)>> = origin.iter().map(|o| roads[*o]).collect();
    let speeds: Vec<f64> = road
        .iter()
        .map(|r| if r.is_some() { 1.0 } else { 0.0 })
        .collect();
    let skeleton = faces(&pts, &speeds).map_err(|f| match f {
        Fail::Collinear => SkeletonFail::Collinear,
        Fail::Stuck => SkeletonFail::Stuck,
    })?;
    let size = pts
        .iter()
        .fold(1.0_f64, |s, p| maximum(maximum(s, p.x.abs()), p.y.abs()));
    let tol = 1e-9 * size;
    let length = |k: usize| hypot(pts[(k + 1) % m].x - pts[k].x, pts[(k + 1) % m].y - pts[k].y);
    let fronts = fronts(&pts, &road);
    let mut strips: Vec<Vec<Area>> = fronts
        .iter()
        .map(|f| {
            let parts: Vec<Area> = f
                .edges
                .iter()
                .filter_map(|k| skeleton[*k].as_ref().map(face_area))
                .collect();
            if parts.len() > 1 {
                union_areas(&parts)
            } else {
                parts
            }
        })
        .collect();
    let of: Vec<Option<usize>> = (0..m)
        .map(|k| fronts.iter().position(|f| f.edges.contains(&k)))
        .collect();
    // How much of each front's ends went to a corner, and which ends took one.
    let mut lost = vec![(0.0_f64, 0.0_f64); fronts.len()];
    let mut won = vec![(false, false); fronts.len()];
    let front_len = |f: &Front| f.edges.iter().map(|k| length(*k)).sum::<f64>();
    for vx in 0..m {
        let (ei, eo) = ((vx + m - 1) % m, vx);
        let (Some(fi), Some(fo)) = (of[ei], of[eo]) else {
            continue;
        };
        let (d1, d2) = (unit(pts[ei], pts[vx]), unit(pts[vx], pts[(vx + 1) % m]));
        let turn = kentos_num::atan2(cross(d1, d2), d1.x * d2.x + d1.y * d2.y);
        if fi == fo || turn <= 1e-12 || (fronts[fi].road == fronts[fo].road && turn < BEND) {
            continue;
        }
        let (wi, wo) = (fronts[fi].width, fronts[fo].width);
        let first_wins = if (wi - wo).abs() > 1e-9 {
            wi > wo
        } else {
            let (li, lo) = (front_len(&fronts[fi]), front_len(&fronts[fo]));
            (li - lo).abs() <= 1e-9 || li > lo
        };
        let (win, lose, we, le) = if first_wins {
            (fi, fo, ei, eo)
        } else {
            (fo, fi, eo, ei)
        };
        let (Some(lf), Some(wf)) = (skeleton[le].as_ref(), skeleton[we].as_ref()) else {
            continue;
        };
        // The loser's edge meets the joint at its start when it is the edge out of the vertex.
        let at_start = le == eo;
        let Some(top) = diagonal_end(lf, wf, at_start, tol) else {
            continue;
        };
        let (a, u) = (pts[le], unit(pts[le], pts[(le + 1) % m]));
        let s = (top.x - a.x) * u.x + (top.y - a.y) * u.y;
        let foot = v(a.x + u.x * s, a.y + u.y * s);
        let f = if at_start { s } else { length(le) - s };
        let other = if at_start { lost[lose].1 } else { lost[lose].0 };
        let single = fronts[lose].edges.len() == 1;
        if !(f > tol && f < length(le) - tol) || (single && f + other > length(le) + tol) {
            continue;
        }
        // The loser's strip cut along the foot–top line; the pieces on the joint's side go to the winner.
        let d = unit(foot, top);
        let pieces = cut_by(
            &strips[lose],
            // From the foot on the edge to the diagonal's end, both on the strip's ring: a cut stretched past the ring
            // by less than the overlay's touch would pull the ring to its end.
            vec![Edge::Seg { a: foot, b: top }],
        );
        let before: f64 = strips[lose].iter().map(net_area).sum();
        let after: f64 = pieces.iter().map(net_area).sum();
        if (after - before).abs() > 1e-9 * maximum(before, 1.0) {
            continue;
        }
        let side = |p: Vec2| cross(d, v(p.x - foot.x, p.y - foot.y));
        let joint = side(pts[vx]) > 0.0;
        let (moved, kept): (Vec<Area>, Vec<Area>) = pieces
            .into_iter()
            .partition(|p| (side(centroid(p)) > 0.0) == joint);
        let mut grown = strips[win].clone();
        grown.extend(moved);
        let grown = union_areas(&grown);
        if grown.len() > strips[win].len() {
            continue;
        }
        strips[win] = grown;
        strips[lose] = kept;
        if at_start {
            lost[lose].0 = f;
            won[win].1 = true;
        } else {
            lost[lose].1 = f;
            won[win].0 = true;
        }
    }
    // The cuts of each front (step 4).
    let mut cuts: Vec<Vec<f64>> = Vec::with_capacity(fronts.len());
    let mut count = 0;
    for (i, f) in fronts.iter().enumerate() {
        let total = front_len(f);
        let lead = if won[i].0 { layout.corner_extra } else { 0.0 };
        let tail = if won[i].1 { layout.corner_extra } else { 0.0 };
        let from = lost[i].0 + lead;
        let span = maximum(total - lost[i].1 - tail - from, 0.0);
        let at = positions(from, span, layout.frontage, layout.remainder);
        if strips[i].iter().any(|a| net_area(a) > ON) {
            count += at.len() + 1;
        }
        cuts.push(at);
    }
    if count > MOST {
        return Err(SkeletonFail::TooMany(count));
    }
    let mut pieces: Vec<(Area, usize)> = Vec::new();
    for (i, f) in fronts.iter().enumerate() {
        let bound = strips[i]
            .iter()
            .flat_map(|a| a.outer.pts.as_slice().iter().copied())
            .fold(
                (
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                ),
                |(x0, x1, y0, y1), p| {
                    (
                        minimum(x0, p.x),
                        maximum(x1, p.x),
                        minimum(y0, p.y),
                        maximum(y1, p.y),
                    )
                },
            );
        let reach = 2.0 * hypot(bound.1 - bound.0, bound.3 - bound.2);
        let segments: Vec<Edge> = cuts[i]
            .iter()
            .filter_map(|c| {
                // The edge the cut falls on, and its inward normal there.
                let mut start = 0.0;
                for k in &f.edges {
                    let l = length(*k);
                    if *c <= start + l || Some(k) == f.edges.last() {
                        let (a, u) = (pts[*k], unit(pts[*k], pts[(*k + 1) % m]));
                        let p = v(a.x + u.x * (c - start), a.y + u.y * (c - start));
                        let nn = v(-u.y, u.x);
                        let exit = exit_of(&strips[i], p, nn, reach, tol)?;
                        return Some(Edge::Seg {
                            a: p,
                            b: v(p.x + nn.x * exit, p.y + nn.y * exit),
                        });
                    }
                    start += l;
                }
                None
            })
            .collect();
        pieces.extend(cut_by(&strips[i], segments).into_iter().map(|p| (p, i)));
    }
    // Step 5: a piece facing no road joins its neighbour along the longest shared edge.
    let all_fronts: Vec<(Vec2, Vec2)> = (0..m)
        .filter(|k| road[*k].is_some())
        .map(|k| (pts[k], pts[(k + 1) % m]))
        .collect();
    let mut i = 0;
    while i < pieces.len() {
        if along(&pieces[i].0, &all_fronts) > ON {
            i += 1;
            continue;
        }
        let edges: Vec<(Vec2, Vec2)> = {
            let q = pieces[i].0.outer.pts.as_slice();
            (0..q.len()).map(|k| (q[k], q[(k + 1) % q.len()])).collect()
        };
        let best = (0..pieces.len())
            .filter(|j| *j != i)
            .map(|j| (j, along(&pieces[j].0, &edges)))
            .filter(|(_, l)| *l > ON)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        let joined =
            best.map(|(j, _)| (j, union_areas(&[pieces[j].0.clone(), pieces[i].0.clone()])));
        match joined {
            Some((j, one)) if one.len() == 1 => {
                pieces[j].0 = one
                    .into_iter()
                    .next()
                    .unwrap_or_else(|| pieces[j].0.clone());
                pieces.remove(i);
                i = 0;
            }
            _ => i += 1,
        }
    }
    let mut out = Vec::with_capacity(pieces.len());
    for (p, i) in pieces {
        let own_front: Vec<(Vec2, Vec2)> = fronts[i]
            .edges
            .iter()
            .map(|k| (pts[*k], pts[(*k + 1) % m]))
            .collect();
        let wide = along(&p, &own_front);
        let p = tidy(p);
        if own {
            out.push(SkeletonParcel { area: p, wide });
        } else {
            for q in intersect_areas(&[p, block.clone()]) {
                if net_area(&q) > ON {
                    let straight = q
                        .outer
                        .bulges
                        .as_ref()
                        .is_none_or(|b| b.iter().all(|x| *x == 0.0));
                    out.push(SkeletonParcel {
                        area: if straight { tidy(q) } else { q },
                        wide,
                    });
                }
            }
        }
    }
    Ok(out)
}

/// How far the ray from `p` along `n` runs inside `areas` before it leaves them: the first crossing of their rings
/// past the start.
fn exit_of(areas: &[Area], p: Vec2, n: Vec2, reach: f64, tol: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    for a in areas {
        let q = a.outer.pts.as_slice();
        let k = q.len();
        for i in 0..k {
            let (s0, s1) = (q[i], q[(i + 1) % k]);
            let e = v(s1.x - s0.x, s1.y - s0.y);
            let den = cross(n, e);
            if den.abs() <= 1e-15 {
                continue;
            }
            let w = v(s0.x - p.x, s0.y - p.y);
            let t = cross(w, e) / den;
            let r = cross(w, n) / den;
            if t > tol && t <= reach && (-1e-12..=1.0 + 1e-12).contains(&r) {
                best = Some(best.map_or(t, |b| minimum(b, t)));
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(w: f64, h: f64) -> Area {
        ring_of(vec![v(0.0, 0.0), v(w, 0.0), v(w, h), v(0.0, h)])
    }

    /// The same block where a projected plan has it, about 487 km east and 4 420 km north: the same parcels.
    #[test]
    fn far_from_the_origin_the_parcels_are_the_same() {
        let (x0, y0) = (487000.0, 4420000.0);
        let block = ring_of(vec![
            v(x0, y0),
            v(x0 + 95.0, y0),
            v(x0 + 95.0, y0 + 100.0),
            v(x0, y0 + 100.0),
        ]);
        let layout = SkeletonLayout {
            roads: vec![
                Some((0, 10.0)),
                Some((1, 10.0)),
                Some((2, 10.0)),
                Some((3, 10.0)),
            ],
            frontage: 12.0,
            corner_extra: 0.0,
            remainder: Remainder::Spread,
            corner_measure: 7.0,
        };
        let out = skeleton_parcels(&block, &layout).unwrap();
        let areas: Vec<f64> = out.iter().map(|p| net_area(&p.area)).collect();
        assert_eq!(out.len(), 16, "{areas:?}");
        assert!(areas.iter().all(|a| (a - 593.75).abs() < 1e-6), "{areas:?}");
    }

    /// A block 95 × 100 m with a road on every side, 10 m wide: the corners go to the longer east and west edges,
    /// whose strips are 47.5 m deep and cut every 12.5 m: sixteen parcels of 593.75 m².
    #[test]
    fn a_block_with_four_roads_is_two_strips() {
        let layout = SkeletonLayout {
            roads: vec![
                Some((0, 10.0)),
                Some((1, 10.0)),
                Some((2, 10.0)),
                Some((3, 10.0)),
            ],
            frontage: 12.0,
            corner_extra: 0.0,
            remainder: Remainder::Spread,
            corner_measure: 7.0,
        };
        let out = skeleton_parcels(&rect(95.0, 100.0), &layout).unwrap();
        let areas: Vec<f64> = out.iter().map(|p| net_area(&p.area)).collect();
        assert_eq!(out.len(), 16, "{areas:?}");
        assert!(areas.iter().all(|a| (a - 593.75).abs() < 1e-6), "{areas:?}");
    }
}
