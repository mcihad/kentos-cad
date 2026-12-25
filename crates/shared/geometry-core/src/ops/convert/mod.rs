//! An object's paths and its interior point.

pub mod points;

use crate::entity::Shape;
use crate::geom::bulge::{bulge_arc, bulge_at, bulge_of_sweep};
use crate::geom::intersect::Edge;
use crate::vec2::Vec2;
use kentos_num::{cos, sin};

/// A path of an object: its points and bulges, whether it closes, its part
/// (from 1) and ring (0 the outer ring or the path, 1 … holes).
#[derive(Clone, Debug, PartialEq)]
pub struct PathOf {
    pub pts: Vec<Vec2>,
    pub bulges: Option<Vec<f64>>,
    pub closed: bool,
    pub part: u32,
    pub ring: u32,
}

/// An object's paths in the order of its vertices. An arc is its
/// two ends with its bulge; the other kinds have none.
pub fn paths(s: &Shape) -> Vec<PathOf> {
    let path =
        |pts: &[Vec2], bulges: &Option<Vec<f64>>, closed: bool, part: u32, ring: u32| PathOf {
            pts: pts.to_vec(),
            bulges: bulges.clone(),
            closed,
            part,
            ring,
        };
    match s {
        Shape::Line { a, b, .. } => vec![path(&[*a, *b], &None, false, 1, 0)],
        Shape::Arc { c, r, a0, a1, .. } => {
            let at = |t: f64| Vec2::new(c.x + r * cos(t), c.y + r * sin(t));
            let bulge = Some(vec![bulge_of_sweep(arc_sweep(*a0, *a1)), 0.0]);
            vec![path(&[at(*a0), at(*a1)], &bulge, false, 1, 0)]
        }
        // A closed polyline's path runs round as a ring (docs/adr/0258 §1).
        Shape::Polyline {
            pts,
            bulges,
            parts,
            closed,
            ..
        } => {
            let mut out = vec![path(pts, bulges, *closed, 1, 0)];
            for (p, part) in parts.iter().flatten().zip(2..) {
                out.push(path(&p.pts, &p.bulges, false, part, 0));
            }
            out
        }
        Shape::Polygon {
            pts,
            bulges,
            holes,
            parts,
        } => {
            let mut out = vec![path(pts, bulges, true, 1, 0)];
            for (h, ring) in holes.iter().flatten().zip(1..) {
                out.push(path(&h.pts, &h.bulges, true, 1, ring));
            }
            for (p, part) in parts.iter().flatten().zip(2..) {
                out.push(path(&p.pts, &p.bulges, true, part, 0));
                for (h, ring) in p.holes.iter().flatten().zip(1..) {
                    out.push(path(&h.pts, &h.bulges, true, part, ring));
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// An arc's counter-clockwise sweep from `a0` to `a1`, in (0, 2π].
pub(crate) fn arc_sweep(a0: f64, a1: f64) -> f64 {
    let tau = std::f64::consts::TAU;
    let s = (a1 - a0) % tau;
    if s <= 0.0 { s + tau } else { s }
}

impl PathOf {
    /// How many edges it has.
    pub fn edge_count(&self) -> usize {
        let n = self.pts.len();
        match (self.closed, n) {
            (_, 0 | 1) => 0,
            (true, _) => n,
            (false, _) => n - 1,
        }
    }

    /// Its edge from vertex `i`.
    pub fn edge(&self, i: usize) -> Edge {
        let n = self.pts.len();
        let (a, b) = (self.pts[i], self.pts[(i + 1) % n]);
        match bulge_arc(a, b, bulge_at(self.bulges.as_deref(), i)) {
            Some(arc) => Edge::Arc {
                c: arc.c,
                r: arc.r,
                a0: arc.a0,
                sweep: arc.sweep,
            },
            None => Edge::Seg { a, b },
        }
    }
}
