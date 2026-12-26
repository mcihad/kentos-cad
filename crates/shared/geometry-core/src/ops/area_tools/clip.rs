//! Kes, Kesişim, Fark, Simetrik fark, Birleşim and Birleştir:
//! an object's parts inside or outside a set of areas. Areas meet
//! areas in the core's overlay; a path is cut where it crosses the set's
//! boundary and its pieces are kept by where their middles stand (on the
//! boundary is inside); a point by where it stands. A kept vertex keeps its
//! Z and a cut takes the edge's Z there (docs/adr/9407 §3).

use super::{Class, Place, Region, Run, chain_rising, intersect_all, subtract_all};
use crate::coords::Coords;
use crate::geom::arrangement::edge_box;
use crate::geom::arrangement::{Area, TOL, WindingIndex};
use crate::geom::intersect::{Edge, intersect_edges, point_at};
use crate::geometry::{Bounds, empty_bounds, extend_bounds};
use crate::vec2::Vec2;
use kentos_num::hypot;

/// The piece of an edge between parameters `t0` and `t1`, from `p0` to `p1` (exact ends kept).
fn sub_edge(e: &Edge, t0: f64, t1: f64, p0: Vec2, p1: Vec2) -> Edge {
    match *e {
        Edge::Seg { .. } => Edge::Seg { a: p0, b: p1 },
        Edge::Arc { c, r, a0, sweep } => Edge::Arc {
            c,
            r,
            a0: a0 + sweep * t0,
            sweep: sweep * (t1 - t0),
        },
    }
}

/// An edge cut where it crosses `boundary`: its pieces in order, each with the fractions of the edge it runs between.
fn split_edge(e: &Edge, boundary: &[Edge], boxes: &[Bounds]) -> Vec<(Edge, f64, f64)> {
    let bx = edge_box(e);
    let mut cuts: Vec<(f64, Vec2)> = Vec::new();
    for (b, bb) in boundary.iter().zip(boxes) {
        if bb.min_x > bx.max_x + TOL
            || bb.max_x < bx.min_x - TOL
            || bb.min_y > bx.max_y + TOL
            || bb.max_y < bx.min_y - TOL
        {
            continue;
        }
        for h in intersect_edges(e, b) {
            if h.t > 1e-12 && h.t < 1.0 - 1e-12 {
                cuts.push((h.t, h.p));
            }
        }
    }
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
    cuts.dedup_by(|b, a| hypot(b.1.x - a.1.x, b.1.y - a.1.y) <= TOL);
    let (start, end) = (point_at(e, 0.0), point_at(e, 1.0));
    let mut out = Vec::with_capacity(cuts.len() + 1);
    let (mut t0, mut p0) = (0.0, start);
    for (t, p) in cuts {
        if hypot(p.x - p0.x, p.y - p0.y) > TOL {
            out.push((sub_edge(e, t0, t, p0, p), t0, t));
            t0 = t;
            p0 = p;
        }
    }
    if hypot(end.x - p0.x, end.y - p0.y) > TOL || out.is_empty() {
        out.push((sub_edge(e, t0, 1.0, p0, end), t0, 1.0));
    }
    out
}

/// The paths' pieces inside (and on) the areas, or outside them, each with the Zs of its path there.
fn paths_in(paths: &[Run], region: &Region, inside: bool) -> Vec<Run> {
    let boundary = region.edges();
    let boxes: Vec<Bounds> = boundary.iter().map(edge_box).collect();
    let index = WindingIndex::new(boundary);
    let mut out = Vec::new();
    for path in paths {
        let mut kept = Vec::new();
        for (i, e) in path.edges.iter().enumerate() {
            for (piece, t0, t1) in split_edge(e, boundary, &boxes) {
                let place = region.place(&index, point_at(&piece, 0.5));
                if (place != Place::Outside) == inside {
                    kept.push((piece, path.zs_of(i, t0, t1)));
                }
            }
        }
        out.extend(chain_rising(kept, &path.rise));
    }
    out
}

/// An object's parts inside (and on) the areas `cut`, or outside them.
pub fn within(c: &Class, cut: &[Area], inside: bool) -> Class {
    match c {
        Class::Areas(areas) => Class::Areas(if inside {
            intersect_all(areas, cut)
        } else {
            subtract_all(areas, cut)
        }),
        Class::Paths(paths) => {
            if cut.is_empty() {
                return if inside {
                    Class::Paths(Vec::new())
                } else {
                    c.clone()
                };
            }
            Class::Paths(paths_in(paths, &Region::of(cut), inside))
        }
        Class::Points(points) => {
            if cut.is_empty() {
                return if inside {
                    Class::Points(Coords::default())
                } else {
                    c.clone()
                };
            }
            let region = Region::of(cut);
            let index = WindingIndex::new(region.edges());
            let kept: Vec<usize> = (0..points.len())
                .filter(|&i| (region.place(&index, points[i]) != Place::Outside) == inside)
                .collect();
            Class::Points(points.pick(&kept))
        }
        Class::None => Class::None,
    }
}

/// A class's box (none when empty).
pub fn class_box(c: &Class) -> Option<Bounds> {
    let mut b = empty_bounds();
    let mut any = false;
    let add_edge = |e: &Edge, b: &mut Bounds| {
        let eb = edge_box(e);
        extend_bounds(b, Vec2::new(eb.min_x, eb.min_y), 0.0);
        extend_bounds(b, Vec2::new(eb.max_x, eb.max_y), 0.0);
    };
    match c {
        Class::Areas(areas) => {
            for e in super::boundary_edges(areas) {
                add_edge(&e, &mut b);
                any = true;
            }
        }
        Class::Paths(paths) => {
            for e in paths.iter().flatten() {
                add_edge(e, &mut b);
                any = true;
            }
        }
        Class::Points(points) => {
            for &p in points {
                extend_bounds(&mut b, p, 0.0);
                any = true;
            }
        }
        Class::None => {}
    }
    any.then_some(b)
}
