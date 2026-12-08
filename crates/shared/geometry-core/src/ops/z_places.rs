//! Zs by place (docs/adr/9407 decision 51): the processing tools that make new objects out of their inputs (üretme,
//! dönüştürme, genelleştirme) give a result's vertex the Z of the input there. A vertex where an input has one takes
//! its Z (the first input's to give one where several meet), a vertex on an input's straight edge the edge's there
//! ([`z_put_on_segment`]), and anywhere else the inputs' level when all their vertices have the same Z (a flat
//! building, a level contour). A result takes Zs only when every vertex finds one: a Z is never made up, so the rest
//! are written XY and the tool says how many (decision 29). Places are compared in plan, so the XY and the XYZ form of
//! the same inputs give the same vertices.

use std::collections::HashMap;

use crate::coords::{Coords, z_put_on_segment};
use crate::entity::Shape;
use crate::geometry::Bounds;
use crate::store::rtree::PackedTree;
use crate::vec2::Vec2;

/// A straight edge of an input with both ends' Zs.
#[derive(Clone, Copy, Debug)]
struct Edge {
    a: Vec2,
    b: Vec2,
    za: f64,
    zb: f64,
}

/// The inputs' Zs by place.
pub struct ZPlaces {
    vertices: HashMap<(u64, u64), f64>,
    edges: Vec<Edge>,
    tree: PackedTree,
    level: Option<f64>,
    any: bool,
}

/// What [`ZPlaces::lift`] made of a result.
#[derive(Clone, Debug, PartialEq)]
pub enum Lifted {
    /// The inputs have no Z, or the result is a kind that holds none: written as made.
    Plane(Shape),
    /// Every vertex found its Z.
    Carried(Shape),
    /// A vertex found none: written XY (a Z the operation gave some vertices goes too, not to leave a part made
    /// up of some), the tool says so.
    Missing(Shape),
}

impl Lifted {
    /// The shape to write.
    pub fn shape(self) -> Shape {
        match self {
            Lifted::Plane(s) | Lifted::Carried(s) | Lifted::Missing(s) => s,
        }
    }
}

fn key(p: Vec2) -> (u64, u64) {
    // −0 and 0 are one place.
    ((p.x + 0.0).to_bits(), (p.y + 0.0).to_bits())
}

/// Every Z the shapes hold reaches `level`'s answer: the one Z when all are the same and none is missing.
#[derive(Default)]
struct Level {
    z: Option<f64>,
    flat: bool,
    seen: bool,
}

impl Level {
    fn see(&mut self, z: Option<f64>) {
        match (self.seen, z) {
            (false, Some(z)) => {
                self.z = Some(z);
                self.flat = true;
            }
            (false, None) => self.flat = false,
            (true, z) => self.flat &= z == self.z,
        }
        self.seen = true;
    }

    fn get(&self) -> Option<f64> {
        if self.flat { self.z } else { None }
    }
}

/// The places being gathered.
#[derive(Default)]
struct Gather {
    vertices: HashMap<(u64, u64), f64>,
    edges: Vec<Edge>,
    level: Level,
    any: bool,
}

impl Gather {
    fn vertex(&mut self, p: Vec2, z: Option<f64>) {
        self.level.see(z);
        if let Some(z) = z {
            self.any = true;
            self.vertices.entry(key(p)).or_insert(z);
        }
    }

    fn path(&mut self, c: &Coords, bulges: Option<&[f64]>, closed: bool) {
        let n = c.len();
        for (p, z) in c.with_z() {
            self.vertex(p, z);
        }
        let count = if closed && n > 2 {
            n
        } else {
            n.saturating_sub(1)
        };
        for i in 0..count {
            let j = (i + 1) % n;
            let straight = bulges.and_then(|b| b.get(i)).is_none_or(|&b| b == 0.0);
            if let (true, Some(za), Some(zb)) = (straight, c.z_at(i), c.z_at(j)) {
                self.edges.push(Edge {
                    a: c[i],
                    b: c[j],
                    za,
                    zb,
                });
            }
        }
    }

    fn shape(&mut self, s: &Shape) {
        match s {
            Shape::Point { p, z, parts } => {
                self.vertex(*p, *z);
                for q in parts.iter().flatten() {
                    self.vertex(q.p, q.z);
                }
            }
            Shape::Line { a, b, za, zb } => {
                let c = Coords::read_or_plane(vec![*a, *b], Some(&[*za, *zb]));
                self.path(&c, None, false);
            }
            Shape::Polyline {
                pts,
                bulges,
                parts,
                closed,
                ..
            } => {
                self.path(pts, bulges.as_deref(), *closed);
                for q in parts.iter().flatten() {
                    self.path(&q.pts, q.bulges.as_deref(), false);
                }
            }
            Shape::Polygon {
                pts,
                bulges,
                holes,
                parts,
            } => {
                self.path(pts, bulges.as_deref(), true);
                for r in holes.iter().flatten() {
                    self.path(&r.pts, r.bulges.as_deref(), true);
                }
                for q in parts.iter().flatten() {
                    self.path(&q.pts, q.bulges.as_deref(), true);
                    for r in q.holes.iter().flatten() {
                        self.path(&r.pts, r.bulges.as_deref(), true);
                    }
                }
            }
            Shape::Circle { z, .. } | Shape::Arc { z, .. } | Shape::Ellipse { z, .. } => {
                self.level.see(*z);
                self.any |= z.is_some();
            }
            _ => self.level.see(None),
        }
    }
}

impl ZPlaces {
    /// The places of the shapes' vertices and straight edges that have Zs. An arc's edge gives its ends' Zs alone.
    pub fn of<'a>(shapes: impl IntoIterator<Item = &'a Shape>) -> ZPlaces {
        let mut g = Gather::default();
        for s in shapes {
            g.shape(s);
        }
        let tol = kentos_num::tol::TOUCH.metres();
        let boxes: Vec<(u32, Bounds)> = g
            .edges
            .iter()
            .zip(0u32..)
            .map(|(e, k)| {
                let b = Bounds {
                    min_x: kentos_num::minimum(e.a.x, e.b.x) - tol,
                    min_y: kentos_num::minimum(e.a.y, e.b.y) - tol,
                    max_x: kentos_num::maximum(e.a.x, e.b.x) + tol,
                    max_y: kentos_num::maximum(e.a.y, e.b.y) + tol,
                };
                (k, b)
            })
            .collect();
        ZPlaces {
            vertices: g.vertices,
            tree: PackedTree::build(&boxes),
            edges: g.edges,
            level: g.level.get(),
            any: g.any,
        }
    }

    /// Whether an input has a Z.
    pub fn any(&self) -> bool {
        self.any
    }

    /// The inputs' one Z when every vertex of theirs has it.
    pub fn level(&self) -> Option<f64> {
        self.level
    }

    /// The Z at `p`: an input vertex's there, else an input straight edge's there (the first edge's), else the level.
    pub fn z_at(&self, p: Vec2) -> Option<f64> {
        if let Some(&z) = self.vertices.get(&key(p)) {
            return Some(z);
        }
        let mut near = Vec::new();
        self.tree.search(
            &Bounds {
                min_x: p.x,
                min_y: p.y,
                max_x: p.x,
                max_y: p.y,
            },
            &mut near,
        );
        near.sort_unstable();
        near.iter()
            .find_map(|&k| {
                let e = self.edges[k as usize];
                z_put_on_segment(e.a, e.b, Some(e.za), Some(e.zb), p)
            })
            .or(self.level)
    }

    /// The result `s` with its vertices' Zs (a point's, a line's, a path's and every ring's; a circle, arc or ellipse
    /// takes the level alone), when every vertex finds one.
    pub fn lift(&self, s: Shape) -> Lifted {
        if !self.any {
            return Lifted::Plane(s);
        }
        let mut out = s.clone();
        let found = match &mut out {
            Shape::Point { p, z, parts } => {
                let mut all = self.put(*p, z);
                for q in parts.iter_mut().flatten() {
                    all &= self.put(q.p, &mut q.z);
                }
                all
            }
            Shape::Line { a, b, za, zb } => self.put(*a, za) & self.put(*b, zb),
            Shape::Polyline {
                pts, holes, parts, ..
            }
            | Shape::Polygon {
                pts, holes, parts, ..
            } => {
                let mut all = self.ring(pts);
                for r in holes.iter_mut().flatten() {
                    all &= self.ring(&mut r.pts);
                }
                for q in parts.iter_mut().flatten() {
                    all &= self.ring(&mut q.pts);
                    for r in q.holes.iter_mut().flatten() {
                        all &= self.ring(&mut r.pts);
                    }
                }
                all
            }
            Shape::Circle { z, .. } | Shape::Arc { z, .. } | Shape::Ellipse { z, .. } => {
                *z = self.level;
                z.is_some()
            }
            _ => return Lifted::Plane(s),
        };
        if found {
            Lifted::Carried(out)
        } else {
            Lifted::Missing(flat(s))
        }
    }

    fn put(&self, p: Vec2, z: &mut Option<f64>) -> bool {
        *z = self.z_at(p);
        z.is_some()
    }

    fn ring(&self, c: &mut Coords) -> bool {
        let zs: Vec<Option<f64>> = c.iter().map(|&p| self.z_at(p)).collect();
        let all = zs.iter().all(Option::is_some);
        if all {
            *c = Coords::read_or_plane(c.to_vec(), Some(&zs));
        }
        all
    }
}

/// `s` without its Zs.
fn flat(mut s: Shape) -> Shape {
    let plane = |c: &mut Coords| *c = Coords::plane(c.to_vec());
    match &mut s {
        Shape::Point { z, parts, .. } => {
            *z = None;
            for q in parts.iter_mut().flatten() {
                q.z = None;
            }
        }
        Shape::Line { za, zb, .. } => (*za, *zb) = (None, None),
        Shape::Polyline {
            pts, holes, parts, ..
        }
        | Shape::Polygon {
            pts, holes, parts, ..
        } => {
            plane(pts);
            for r in holes.iter_mut().flatten() {
                plane(&mut r.pts);
            }
            for q in parts.iter_mut().flatten() {
                plane(&mut q.pts);
                for r in q.holes.iter_mut().flatten() {
                    plane(&mut r.pts);
                }
            }
        }
        Shape::Circle { z, .. } | Shape::Arc { z, .. } | Shape::Ellipse { z, .. } => *z = None,
        _ => {}
    }
    s
}
