//! The unknowns of a constrained drawing (docs/adr/0334 §4): an object's own numbers, laid out one after another, and
//! the parts a constraint names built from them. A point object is its points' east and north; a line its two ends; a
//! circle its centre and radius; an arc its centre, radius and two angles; a path every vertex of every ring of every
//! part; an explicitly named circular edge also varies its bulge. Unnamed bulges stay fixed; a curved edge is never
//! treated as a straight segment. An ellipse has centre, two positive
//! semi-axis lengths and orientation; an elliptical arc also has two unwrapped end parameters.
//! The bounded NURBS adapter varies only the two endpoint poles of an open, nonperiodic, doubly clamped curve.
//! Its interior poles, degree, knots and weights remain source constants.
//! A block placement contributes only its insertion point; rotation, mirror and scale remain source constants.

use crate::entity::Shape;
use crate::geom::arc::sweep;
use crate::geom::bulge::is_arc_bulge;
use crate::vec2::Vec2;
use kentos_num::{TAU, atan2, cos, hypot, sin};

use super::dual::{D, P};
use super::{Element, PointAt};

/// What an unknown measures: it decides its weight in the least-change step and its local origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum VarKind {
    East,
    North,
    Length,
    /// A circular/elliptic angle; weighted by its radius or major semi-axis.
    Angle,
    /// Path arc sagitta relative to its half chord; inactive unless an ArcEdge is named.
    Bulge,
}

/// Where an object's unknowns start, and its rings (part, ring) with where each starts and how many vertices.
#[derive(Clone, Debug, Default)]
pub(super) struct Slot {
    pub start: usize,
    pub rings: Vec<RingAt>,
}

#[derive(Clone, Debug)]
pub(super) struct RingAt {
    pub part: u32,
    pub ring: u32,
    pub start: usize,
    pub count: usize,
    pub closed: bool,
    pub bulges: Vec<f64>,
    pub edge_vars: Vec<usize>,
}

/// The layout of every object's unknowns.
pub(super) struct Model {
    pub x: Vec<f64>,
    pub kinds: Vec<VarKind>,
    /// The object each unknown belongs to.
    pub owner: Vec<usize>,
    /// Endpoint coordinate slots for each path bulge unknown; none for other numbers.
    pub edge_ends: Vec<Option<(usize, usize)>>,
    /// Per object: its slot, none when its kind takes no constraint.
    pub slots: Vec<Option<Slot>>,
}

/// A ring of a path: its part, its ring, its vertices, its bulges and whether it closes.
type RingOf = (u32, u32, Vec<Vec2>, Vec<f64>, bool);

fn rings_of(shape: &Shape) -> Option<Vec<RingOf>> {
    let ring = |pts: &[Vec2], bulges: &Option<Vec<f64>>, closed: bool| {
        (
            pts.to_vec(),
            bulges.clone().unwrap_or_else(|| vec![0.0; pts.len()]),
            closed,
        )
    };
    let mut out = Vec::new();
    let mut add = |part: u32,
                   pts: &[Vec2],
                   bulges: &Option<Vec<f64>>,
                   holes: Option<&Vec<crate::geom::arrangement::Ring>>,
                   closed: bool| {
        let (p, b, c) = ring(pts, bulges, closed);
        out.push((part, 0, p, b, c));
        for (h, hole) in holes.into_iter().flatten().enumerate() {
            let (p, b, _) = ring(&hole.pts, &hole.bulges, true);
            out.push((part, h as u32 + 1, p, b, true));
        }
    };
    match shape {
        Shape::Polygon {
            pts,
            bulges,
            holes,
            parts,
        } => {
            add(0, pts, bulges, holes.as_ref(), true);
            for (k, p) in parts.iter().flatten().enumerate() {
                add(k as u32 + 1, &p.pts, &p.bulges, p.holes.as_ref(), true);
            }
        }
        Shape::Polyline {
            pts,
            bulges,
            holes,
            parts,
            closed,
            ..
        } => {
            add(0, pts, bulges, holes.as_ref(), *closed);
            for (k, p) in parts.iter().flatten().enumerate() {
                add(k as u32 + 1, &p.pts, &p.bulges, p.holes.as_ref(), false);
            }
        }
        _ => return None,
    }
    Some(out)
}

fn nurbs_ends(shape: &Shape) -> Option<(&Vec2, &Vec2)> {
    let Shape::Nurbs {
        ctrl,
        closed: false,
        periodic: false,
        ..
    } = shape
    else {
        return None;
    };
    let n = crate::geom::nurbs::of(shape)?;
    if !n.valid() || ctrl.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
        return None;
    }
    let (lo, hi) = n.domain();
    // Exact clamping, including multiplicity: arbitrary NURBS endpoints need not be their first/last poles.
    if !n.knots[..=n.degree].iter().all(|k| *k == lo)
        || n.knots[n.degree + 1] <= lo
        || !n.knots[ctrl.len()..].iter().all(|k| *k == hi)
        || n.knots[ctrl.len() - 1] >= hi
    {
        return None;
    }
    Some((ctrl.first()?, ctrl.last()?))
}

impl Model {
    /// The unknowns of the objects `used` names (others keep no slot).
    pub fn new(shapes: &[Shape], used: &[bool]) -> Model {
        let mut m = Model {
            x: Vec::new(),
            kinds: Vec::new(),
            owner: Vec::new(),
            edge_ends: Vec::new(),
            slots: vec![None; shapes.len()],
        };
        for (i, shape) in shapes.iter().enumerate() {
            if !used[i] {
                continue;
            }
            let start = m.x.len();
            let push = |m: &mut Model, v: f64, k: VarKind| {
                m.x.push(v);
                m.kinds.push(k);
                m.owner.push(i);
                m.edge_ends.push(None);
            };
            let mut slot = Slot {
                start,
                rings: Vec::new(),
            };
            match shape {
                Shape::Insert { p, .. } => {
                    push(&mut m, p.x, VarKind::East);
                    push(&mut m, p.y, VarKind::North);
                }
                Shape::Point { p, parts, .. } => {
                    push(&mut m, p.x, VarKind::East);
                    push(&mut m, p.y, VarKind::North);
                    for q in parts.iter().flatten() {
                        push(&mut m, q.p.x, VarKind::East);
                        push(&mut m, q.p.y, VarKind::North);
                    }
                }
                Shape::Line { a, b, .. } => {
                    for v in [a, b] {
                        push(&mut m, v.x, VarKind::East);
                        push(&mut m, v.y, VarKind::North);
                    }
                }
                Shape::Circle { c, r, .. } => {
                    push(&mut m, c.x, VarKind::East);
                    push(&mut m, c.y, VarKind::North);
                    push(&mut m, *r, VarKind::Length);
                }
                Shape::Arc { c, r, a0, a1, .. } => {
                    push(&mut m, c.x, VarKind::East);
                    push(&mut m, c.y, VarKind::North);
                    push(&mut m, *r, VarKind::Length);
                    push(&mut m, *a0, VarKind::Angle);
                    push(&mut m, *a1, VarKind::Angle);
                }
                Shape::Ellipse {
                    c,
                    major,
                    ratio,
                    t0,
                    t1,
                    ..
                } => {
                    let a = hypot(major.x, major.y);
                    push(&mut m, c.x, VarKind::East);
                    push(&mut m, c.y, VarKind::North);
                    push(&mut m, a, VarKind::Length);
                    push(&mut m, a * ratio, VarKind::Length);
                    push(&mut m, atan2(major.y, major.x), VarKind::Angle);
                    if sweep(*t0, *t1) < TAU - 1e-12 {
                        push(&mut m, *t0, VarKind::Angle);
                        push(&mut m, t0 + sweep(*t0, *t1), VarKind::Angle);
                    }
                }
                Shape::Nurbs { .. } => {
                    let Some((a, b)) = nurbs_ends(shape) else {
                        continue;
                    };
                    for p in [a, b] {
                        push(&mut m, p.x, VarKind::East);
                        push(&mut m, p.y, VarKind::North);
                    }
                }
                other => {
                    let Some(rings) = rings_of(other) else {
                        continue;
                    };
                    for (part, ring, pts, bulges, closed) in rings {
                        let at = m.x.len();
                        for v in &pts {
                            push(&mut m, v.x, VarKind::East);
                            push(&mut m, v.y, VarKind::North);
                        }
                        // Keep all edge slots, including straight edges, for a stable vertex layout. Only an
                        // explicitly named circular edge activates its bulge; old point/straight-edge bonds keep it.
                        let count = if closed {
                            pts.len()
                        } else {
                            pts.len().saturating_sub(1)
                        };
                        let mut edge_vars = Vec::with_capacity(count);
                        for edge in 0..count {
                            let var = m.x.len();
                            push(
                                &mut m,
                                bulges.get(edge).copied().unwrap_or(0.0),
                                VarKind::Bulge,
                            );
                            m.edge_ends[var] =
                                Some((at + 2 * edge, at + 2 * ((edge + 1) % pts.len())));
                            edge_vars.push(var);
                        }
                        slot.rings.push(RingAt {
                            part,
                            ring,
                            start: at,
                            count: pts.len(),
                            closed,
                            bulges,
                            edge_vars,
                        });
                    }
                }
            }
            m.slots[i] = Some(slot);
        }
        m
    }

    /// The unknowns an element is built from, in order; none when the object has no such part.
    pub fn element_vars(
        &self,
        shapes: &[Shape],
        object: usize,
        element: &Element,
    ) -> Option<Vec<usize>> {
        let slot = self.slots.get(object)?.as_ref()?;
        let s = slot.start;
        let shape = &shapes[object];
        match (element, shape) {
            (Element::Point(at), _) => self.point_vars(shape, slot, *at),
            (
                Element::Segment {
                    part: 0,
                    ring: 0,
                    index: 0,
                },
                Shape::Line { .. },
            ) => Some(vec![s, s + 1, s + 2, s + 3]),
            (
                Element::Segment { part, ring, index },
                Shape::Polygon { .. } | Shape::Polyline { .. },
            ) => {
                let r = slot
                    .rings
                    .iter()
                    .find(|r| r.part == *part && r.ring == *ring)?;
                let i = *index as usize;
                let j = if i + 1 < r.count {
                    i + 1
                } else if r.closed && i + 1 == r.count {
                    0
                } else {
                    return None;
                };
                if i >= r.count || is_arc_bulge(r.bulges.get(i).copied().unwrap_or(0.0)) {
                    return None;
                }
                Some(vec![
                    r.start + 2 * i,
                    r.start + 2 * i + 1,
                    r.start + 2 * j,
                    r.start + 2 * j + 1,
                ])
            }
            (
                Element::ArcEdge { part, ring, index },
                Shape::Polygon { .. } | Shape::Polyline { .. },
            ) => {
                let r = slot
                    .rings
                    .iter()
                    .find(|r| r.part == *part && r.ring == *ring)?;
                let edge = *index as usize;
                let &var = r.edge_vars.get(edge)?;
                if !is_arc_bulge(r.bulges.get(edge).copied().unwrap_or(0.0)) {
                    return None;
                }
                let (a, b) = self.edge_ends[var]?;
                Some(vec![a, a + 1, b, b + 1, var])
            }
            (Element::Circle, Shape::Circle { .. }) => Some(vec![s, s + 1, s + 2]),
            (Element::Circle, Shape::Arc { .. }) => Some(vec![s, s + 1, s + 2]),
            _ => None,
        }
    }

    fn point_vars(&self, shape: &Shape, slot: &Slot, at: PointAt) -> Option<Vec<usize>> {
        let s = slot.start;
        match (at, shape) {
            (PointAt::Node(k), Shape::Point { parts, .. }) => {
                let count = 1 + parts.as_ref().map_or(0, Vec::len);
                ((k as usize) < count).then(|| vec![s + 2 * k as usize, s + 2 * k as usize + 1])
            }
            (PointAt::Node(0), Shape::Insert { .. }) => Some(vec![s, s + 1]),
            (PointAt::Start, Shape::Line { .. } | Shape::Nurbs { .. }) => Some(vec![s, s + 1]),
            (PointAt::End, Shape::Line { .. } | Shape::Nurbs { .. }) => Some(vec![s + 2, s + 3]),
            (PointAt::Center, Shape::Circle { .. } | Shape::Arc { .. } | Shape::Ellipse { .. }) => {
                Some(vec![s, s + 1])
            }
            (PointAt::Start | PointAt::End, Shape::Ellipse { t0, t1, .. }) => {
                let n = if sweep(*t0, *t1) >= TAU - 1e-12 { 5 } else { 7 };
                Some((s..s + n).collect())
            }
            // An arc's ends: from its centre, radius and angle.
            (PointAt::Start, Shape::Arc { .. }) => Some(vec![s, s + 1, s + 2, s + 3]),
            (PointAt::End, Shape::Arc { .. }) => Some(vec![s, s + 1, s + 2, s + 4]),
            (
                PointAt::Vertex { part, ring, index },
                Shape::Polygon { .. } | Shape::Polyline { .. },
            ) => {
                let r = slot
                    .rings
                    .iter()
                    .find(|r| r.part == part && r.ring == ring)?;
                let i = index as usize;
                (i < r.count).then(|| vec![r.start + 2 * i, r.start + 2 * i + 1])
            }
            // A polyline's ends are its first and last vertex of its own path.
            (PointAt::Start, Shape::Polyline { .. }) => {
                let r = slot.rings.first()?;
                Some(vec![r.start, r.start + 1])
            }
            (PointAt::End, Shape::Polyline { .. }) => {
                let r = slot.rings.first()?;
                Some(vec![
                    r.start + 2 * (r.count - 1),
                    r.start + 2 * (r.count - 1) + 1,
                ])
            }
            _ => None,
        }
    }
}

/// An element's value as duals, read from the unknowns `vars` names through `val` (the solver gives each its slot).
pub(super) enum Built {
    Point(P),
    Segment(P, P),
    Circle(P, D),
}

/// A temporary full-ellipse axis uses the same five unknowns as its seam.
pub(super) fn ellipse_axis(v: &[D], index: u8) -> Built {
    let (co, so) = (v[4].cos(), v[4].sin());
    let (x, y) = match index {
        0 => (v[2] * co, v[2] * so),
        1 => (-v[3] * so, v[3] * co),
        2 => (-v[2] * co, -v[2] * so),
        _ => (v[3] * so, -v[3] * co),
    };
    if v[2].v <= 0. || v[3].v <= 0. || v[3].v > v[2].v {
        return Built::Point(P {
            x: D::c(f64::NAN),
            y: D::c(f64::NAN),
        });
    }
    Built::Point(P {
        x: v[0] + x,
        y: v[1] + y,
    })
}

/// Builds an element from its unknowns' duals, in [`Model::element_vars`]' order.
pub(super) fn build(shape: &Shape, element: &Element, v: &[D]) -> Built {
    match element {
        Element::Point(at) => match (at, shape) {
            (PointAt::Start, Shape::Arc { .. }) | (PointAt::End, Shape::Arc { .. }) => {
                let (c, r, a) = (P { x: v[0], y: v[1] }, v[2], v[3]);
                Built::Point(P {
                    x: c.x + r * a.cos(),
                    y: c.y + r * a.sin(),
                })
            }
            (PointAt::Start | PointAt::End, Shape::Ellipse { t0, t1, .. }) => {
                let full = sweep(*t0, *t1) >= TAU - 1e-12;
                let t = if full {
                    D::c(*t0)
                } else if *at == PointAt::Start {
                    v[5]
                } else {
                    v[6]
                };
                // Positive axes and the existing arc branch are part of the geometry, not a relaxed tolerance.
                let valid_axes = v[2].v > 0.0 && v[3].v > 0.0 && v[3].v <= v[2].v;
                let valid_span = full || (v[6].v > v[5].v && v[6].v - v[5].v < TAU - 1e-12);
                if !(valid_axes && valid_span) {
                    return Built::Point(P {
                        x: D::c(f64::NAN),
                        y: D::c(f64::NAN),
                    });
                }
                let (ct, st, co, so) = (t.cos(), t.sin(), v[4].cos(), v[4].sin());
                Built::Point(P {
                    x: v[0] + (v[2] * co * ct - v[3] * so * st),
                    y: v[1] + (v[2] * so * ct + v[3] * co * st),
                })
            }
            _ => Built::Point(P { x: v[0], y: v[1] }),
        },
        Element::Segment { .. } => Built::Segment(P { x: v[0], y: v[1] }, P { x: v[2], y: v[3] }),
        Element::ArcEdge { part, ring, index } => {
            let source =
                crate::ops::subref::edge_of(shape, *part as usize, *ring as usize, *index as usize)
                    .map_or(0.0, |(_, _, b)| b);
            let b = v[4];
            let same_sign = source * b.v > 0.0;
            let same_branch = if source.abs() <= 1.0 {
                b.v.abs() <= 1.0
            } else {
                b.v.abs() > 1.0
            };
            if !is_arc_bulge(b.v) || !same_sign || !same_branch {
                return Built::Circle(
                    P {
                        x: D::c(f64::NAN),
                        y: D::c(f64::NAN),
                    },
                    D::c(f64::NAN),
                );
            }
            let a = P { x: v[0], y: v[1] };
            let z = P { x: v[2], y: v[3] };
            let d = z - a;
            if d.len().v < 1e-12 {
                return Built::Circle(
                    P {
                        x: D::c(f64::NAN),
                        y: D::c(f64::NAN),
                    },
                    D::c(f64::NAN),
                );
            }
            let k = (D::c(1.0) - b * b) / (b * 4.0);
            Built::Circle(
                P {
                    x: (a.x + z.x) * 0.5 - d.y * k,
                    y: (a.y + z.y) * 0.5 + d.x * k,
                },
                d.len() * (D::c(1.0) + b * b) / (b.abs() * 4.0),
            )
        }
        Element::Circle => Built::Circle(P { x: v[0], y: v[1] }, v[2]),
    }
}

/// Writes the unknowns back into their shape.
pub(super) fn write_back(shape: &mut Shape, slot: &Slot, x: &[f64]) {
    let s = slot.start;
    match shape {
        Shape::Insert { p, .. } => *p = Vec2::new(x[s], x[s + 1]),
        Shape::Point { p, parts, .. } => {
            *p = Vec2::new(x[s], x[s + 1]);
            for (k, q) in parts.iter_mut().flatten().enumerate() {
                q.p = Vec2::new(x[s + 2 + 2 * k], x[s + 3 + 2 * k]);
            }
        }
        Shape::Line { a, b, .. } => {
            *a = Vec2::new(x[s], x[s + 1]);
            *b = Vec2::new(x[s + 2], x[s + 3]);
        }
        Shape::Nurbs {
            ctrl,
            fit,
            fit_tolerance,
            tangents,
            ..
        } => {
            let last = ctrl.len() - 1;
            ctrl.set(0, Vec2::new(x[s], x[s + 1]));
            ctrl.set(last, Vec2::new(x[s + 2], x[s + 3]));
            // The source fit describes the old shape; interior poles and the actual NURBS source remain exact.
            *fit = None;
            *fit_tolerance = None;
            *tangents = None;
        }
        Shape::Circle { c, r, .. } => {
            *c = Vec2::new(x[s], x[s + 1]);
            *r = x[s + 2];
        }
        Shape::Arc { c, r, a0, a1, .. } => {
            *c = Vec2::new(x[s], x[s + 1]);
            *r = x[s + 2];
            *a0 = x[s + 3];
            *a1 = x[s + 4];
        }
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            ..
        } => {
            let a = hypot(major.x, major.y);
            let angle = atan2(major.y, major.x);
            let full = sweep(*t0, *t1) >= TAU - 1e-12;
            *c = Vec2::new(x[s], x[s + 1]);
            if x[s + 2] != a || x[s + 4] != angle {
                *major = Vec2::new(x[s + 2] * cos(x[s + 4]), x[s + 2] * sin(x[s + 4]));
            }
            if x[s + 2] != a || x[s + 3] != a * *ratio {
                *ratio = x[s + 3] / x[s + 2];
            }
            if !full {
                // Retain the stored angle chart when only the centre or axes changed.
                *t1 += x[s + 6] - (*t0 + sweep(*t0, *t1));
                *t0 = x[s + 5];
            }
        }
        Shape::Polygon {
            pts,
            bulges,
            holes,
            parts,
            ..
        }
        | Shape::Polyline {
            pts,
            bulges,
            holes,
            parts,
            ..
        } => {
            for at in &slot.rings {
                let ring = match (at.part, at.ring) {
                    (0, 0) => Some((&mut *pts, &mut *bulges)),
                    (0, h) => holes
                        .as_mut()
                        .and_then(|hs| hs.get_mut(h as usize - 1))
                        .map(|r| (&mut r.pts, &mut r.bulges)),
                    (k, 0) => parts
                        .as_mut()
                        .and_then(|ps| ps.get_mut(k as usize - 1))
                        .map(|p| (&mut p.pts, &mut p.bulges)),
                    (k, h) => parts
                        .as_mut()
                        .and_then(|ps| ps.get_mut(k as usize - 1))
                        .and_then(|p| p.holes.as_mut())
                        .and_then(|hs| hs.get_mut(h as usize - 1))
                        .map(|r| (&mut r.pts, &mut r.bulges)),
                };
                if let Some((points, bulges)) = ring {
                    for (i, v) in points.xy_mut().iter_mut().enumerate() {
                        *v = Vec2::new(x[at.start + 2 * i], x[at.start + 2 * i + 1]);
                    }
                    for (i, &var) in at.edge_vars.iter().enumerate() {
                        if x[var] != at.bulges.get(i).copied().unwrap_or(0.0) {
                            let b = bulges.get_or_insert_with(|| vec![0.0; points.len()]);
                            if b.len() <= i {
                                b.resize(i + 1, 0.0);
                            }
                            b[i] = x[var];
                        }
                    }
                }
            }
        }
        _ => {}
    }
}
