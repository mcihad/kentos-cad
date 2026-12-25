//! An object's interior point: for straight-edged areas GEOS's own (shapely's `representative_point`).

use super::{PathOf, paths};
use crate::entity::{Shape, area_parts};
use crate::geom::centroid::shape_centroid;
use crate::geom::intersect::Edge;
use crate::ops::path::{path_of, point_at_s};
use crate::vec2::Vec2;
use kentos_num::{atan2, hypot, maximum_of, minimum_of, sin};

/// Whether the angle `t` lies on an arc from `a0` sweeping `sweep`.
fn on_sweep(t: f64, a0: f64, sweep: f64) -> bool {
    let tau = std::f64::consts::TAU;
    let d = (if sweep >= 0.0 { t - a0 } else { a0 - t }).rem_euclid(tau);
    d <= sweep.abs()
}

/// The heights the scan line is chosen between: an edge's start and an
/// arc's top and bottom when they are on it.
fn heights(e: &Edge, out: &mut Vec<f64>) {
    match *e {
        Edge::Seg { a, .. } => out.push(a.y),
        Edge::Arc { c, r, a0, sweep } => {
            out.push(c.y + r * sin(a0));
            let half_pi = std::f64::consts::FRAC_PI_2;
            for t in [half_pi, -half_pi] {
                if on_sweep(t, a0, sweep) {
                    out.push(c.y + r * sin(t));
                }
            }
        }
    }
}

/// Where an edge crosses the line y = `scan`, GEOS's rules
/// (InteriorPointArea): a straight edge crosses when its ends are not both
/// above or both below, a horizontal one never, a downward one not at its
/// start, an upward one not at its end, at x0 + (scan − y0) / m; an arc where
/// its circle meets the line within its sweep.
fn crossings(e: &Edge, scan: f64, out: &mut Vec<f64>) {
    match *e {
        Edge::Seg { a, b } => {
            let (y0, y1) = (a.y, b.y);
            if (y0 > scan && y1 > scan) || (y0 < scan && y1 < scan) {
                return;
            }
            if y0 == y1 || (y0 == scan && y1 < scan) || (y1 == scan && y0 < scan) {
                return;
            }
            out.push(if a.x == b.x {
                a.x
            } else {
                let m = (y1 - y0) / (b.x - a.x);
                a.x + (scan - y0) / m
            });
        }
        Edge::Arc { c, r, a0, sweep } => {
            let dy = scan - c.y;
            if !(dy.abs() < r) {
                return;
            }
            let dx = (r * r - dy * dy).sqrt();
            for x in [c.x - dx, c.x + dx] {
                if on_sweep(atan2(dy, x - c.x), a0, sweep) {
                    out.push(x);
                }
            }
        }
    }
}

/// A single-part area's (its rings') widest interval on its scan line: the
/// line halfway between the heights just below and just above the middle
/// of its height range; (width, middle), none when it has no width.
fn widest(rings: &[Vec<Edge>]) -> Option<(f64, Vec2)> {
    let mut ys = Vec::new();
    for e in rings.iter().flatten() {
        heights(e, &mut ys);
    }
    let lo = minimum_of(ys.iter().copied());
    let hi = maximum_of(ys.iter().copied());
    if !(lo < hi) {
        return None;
    }
    let centre = (lo + hi) / 2.0;
    let (mut below, mut above) = (lo, hi);
    for &y in &ys {
        if y <= centre {
            if y > below {
                below = y;
            }
        } else if y < above {
            above = y;
        }
    }
    let scan = (below + above) / 2.0;
    let mut xs = Vec::new();
    for e in rings.iter().flatten() {
        crossings(e, scan, &mut xs);
    }
    xs.sort_by(f64::total_cmp);
    let mut best: Option<(f64, Vec2)> = None;
    for pair in xs.as_chunks::<2>().0.iter() {
        let width = pair[1] - pair[0];
        if width > best.map_or(0.0, |(w, _)| w) {
            best = Some((width, Vec2::new((pair[0] + pair[1]) / 2.0, scan)));
        }
    }
    best
}

/// A path's edges, zero-length ones left out.
fn ring_edges(p: &PathOf) -> Vec<Edge> {
    (0..p.edge_count())
        .filter(|&i| p.pts[i] != p.pts[(i + 1) % p.pts.len()])
        .map(|i| p.edge(i))
        .collect()
}

/// The interior point (§2), on the object always: an area's the middle of
/// the widest interval inside it on its scan line (GEOS's rule, with arcs;
/// the parts' widest, the first of equal ones), its boundary's halfway
/// point when it has no width; a path's halfway point (its first part's);
/// a point itself, a multi-point object's point nearest its points' mean
/// (the first of equally near ones).
pub fn interior_point(s: &Shape) -> Option<Vec2> {
    match s {
        Shape::Point { .. } => {
            let mean = shape_centroid(s)?;
            let mut best: Option<(f64, Vec2)> = None;
            for part in area_parts(s).iter() {
                if let Shape::Point { p, .. } = part {
                    let d = hypot(p.x - mean.x, p.y - mean.y);
                    if best.is_none_or(|(b, _)| d < b) {
                        best = Some((d, *p));
                    }
                }
            }
            best.map(|(_, p)| p)
        }
        Shape::Circle { c, .. } => Some(*c),
        Shape::Polygon { .. } => {
            let mut best: Option<(f64, Vec2)> = None;
            for part in area_parts(s).iter() {
                let rings: Vec<Vec<Edge>> = paths(part).iter().map(ring_edges).collect();
                if let Some((w, p)) = widest(&rings)
                    && best.is_none_or(|(b, _)| w > b)
                {
                    best = Some((w, p));
                }
            }
            best.map(|(_, p)| p).or_else(|| halfway(s))
        }
        _ => halfway(s),
    }
}

/// The point halfway along an object's path: its first part's, an area's
/// outer ring's.
fn halfway(s: &Shape) -> Option<Vec2> {
    let first = area_parts(s).first().cloned()?;
    let path = path_of(&first)?;
    Some(point_at_s(&path, path.length / 2.0))
}
