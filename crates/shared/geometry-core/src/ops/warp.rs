//! A shape under an affine that is not a similarity: a block placed with unlike factors (`block::place_in`), a sheet's
//! drawing copied into the model. Straight geometry maps exactly, a circle, an arc and an ellipse become the exact
//! ellipse of their image, a path's arc segments straight vertices within 0.1 mm, and texts, notes, blocks, dimensions
//! and hatch patterns keep their shape at their anchor. The independent reference is `scripts/fixtures/warp_cases.py`.

use crate::coords::Coords;
use crate::entity::{HatchAssoc, Shape};
use crate::geom::affine::{Affine, translation};
use crate::geom::arc::{norm_angle, sweep};
use crate::geom::arrangement::Ring;
use crate::geom::bulge::bulge_arc;
use crate::geom::hatch_pattern::carried;
use crate::ops::transform::transform_shape;
use crate::vec2::Vec2;
use kentos_linalg::small::sym2_eigen;
use kentos_num::{PI, TAU, atan2, cos, hypot, maximum, sin};

/// The largest chord error of straight vertices along a curve's image (m;
/// docs/adr/0149's bound).
pub const CHORD: f64 = 1e-4;
/// The widest first step along a curve (radians of its parameter).
const STEP: f64 = PI / 8.0;
/// How many times a step is halved at most.
const DEPTH: u32 = 30;

/// The linear part as [a, b, c, d]: its columns (a, b) and (c, d), the core's `Affine` order.
type Jacobian = [f64; 4];

/// An affine between centred frames, so that no large coordinate is multiplied: x′ = to.x + a·x̄ + c·ȳ,
/// y′ = to.y + b·x̄ + d·ȳ with x̄, ȳ from `from` and `m` = [a, b, c, d].
#[derive(Clone, Debug, PartialEq)]
pub struct Warp {
    pub from: Vec2,
    pub to: Vec2,
    pub m: [f64; 4],
}

impl Warp {
    /// Whether it only turns, scales and perhaps mirrors: every kind then moves exactly, as the modify tools move it.
    pub fn is_similarity(&self) -> bool {
        let [a, b, c, d] = self.m;
        (a == d && b == -c) || (a == -d && b == c)
    }

    /// The centred image of a point (`f(p) − to`).
    fn g(&self, p: Vec2) -> (f64, f64) {
        let (x, y) = (p.x - self.from.x, p.y - self.from.y);
        let [a, b, c, d] = self.m;
        (a * x + c * y, b * x + d * y)
    }

    /// Where a point goes.
    pub fn point(&self, p: Vec2) -> Vec2 {
        let (gx, gy) = self.g(p);
        Vec2::new(self.to.x + gx, self.to.y + gy)
    }
}

fn det(j: &Jacobian) -> f64 {
    j[0] * j[3] - j[1] * j[2]
}

fn lin(j: &Jacobian, v: Vec2) -> Vec2 {
    Vec2::new(j[0] * v.x + j[2] * v.y, j[1] * v.x + j[3] * v.y)
}

/// A shape warped: its geometry, its paths' elevations (outer, holes, then
/// each part's ring and holes; a line's two ends).
#[derive(Clone, Debug, PartialEq)]
pub struct Warped {
    pub shape: Shape,
    pub zs: Vec<Vec<Option<f64>>>,
}

/// The parameters of straight vertices along a curve `point(t)` from `t0` to
/// `t1`, both ends included: equal steps of at most π/8,
/// each halved while its middle's image lies more than [`CHORD`] from the
/// chord of its ends' images.
fn densify(warp: &Warp, point: &dyn Fn(f64) -> Vec2, t0: f64, t1: f64) -> Vec<f64> {
    let n = maximum(((t1 - t0).abs() / STEP).ceil(), 1.0) as usize;
    let mut out = vec![t0];
    for k in 0..n {
        let ta = t0 + (t1 - t0) * k as f64 / n as f64;
        let tb = t0 + (t1 - t0) * (k + 1) as f64 / n as f64;
        split(warp, point, ta, tb, 0, &mut out);
    }
    out
}

fn split(
    warp: &Warp,
    point: &dyn Fn(f64) -> Vec2,
    ta: f64,
    tb: f64,
    depth: u32,
    out: &mut Vec<f64>,
) {
    let tm = (ta + tb) / 2.0;
    if depth < DEPTH && far(warp.g(point(ta)), warp.g(point(tm)), warp.g(point(tb))) {
        split(warp, point, ta, tm, depth + 1, out);
        split(warp, point, tm, tb, depth + 1, out);
    } else {
        out.push(tb);
    }
}

/// Whether `m` lies more than [`CHORD`] from the chord `a`–`b` (centred images).
fn far(a: (f64, f64), m: (f64, f64), b: (f64, f64)) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = hypot(dx, dy);
    if length == 0.0 {
        return hypot(m.0 - a.0, m.1 - a.1) > CHORD;
    }
    (dx * (m.1 - a.1) - dy * (m.0 - a.0)).abs() / length > CHORD
}

/// A ring warped: its vertices, their elevations, whether arcs became straight vertices.
type WarpedRing = (Vec<Vec2>, Vec<Option<f64>>, bool);

/// A path's vertices and elevations under a non-similar warp: every vertex
/// by f, each arc segment's straight vertices between, which take its ends'
/// elevations linearly by angle (docs/adr/0142, rule 3).
fn warp_ring(
    warp: &Warp,
    pts: &[Vec2],
    bulges: &Option<Vec<f64>>,
    zs: Option<&Vec<Option<f64>>>,
    closed: bool,
) -> WarpedRing {
    let n = pts.len();
    let z_at = |i: usize| zs.and_then(|z| z.get(i).copied().flatten());
    let edges = if closed { n } else { n.saturating_sub(1) };
    let (mut out, mut out_z, mut dense) = (Vec::new(), Vec::new(), false);
    for i in 0..n {
        out.push(warp.point(pts[i]));
        out_z.push(z_at(i));
        if i >= edges {
            continue;
        }
        let j = (i + 1) % n;
        let bulge = bulges
            .as_ref()
            .and_then(|b| b.get(i))
            .copied()
            .unwrap_or(0.0);
        let Some(arc) = bulge_arc(pts[i], pts[j], bulge) else {
            continue;
        };
        dense = true;
        let at = |t: f64| {
            let a = arc.a0 + arc.sweep * t;
            Vec2::new(arc.c.x + arc.r * cos(a), arc.c.y + arc.r * sin(a))
        };
        let ts = densify(warp, &at, 0.0, 1.0);
        let (za, zb) = (z_at(i), z_at(j));
        for &t in &ts[1..ts.len() - 1] {
            out.push(warp.point(at(t)));
            out_z.push(match (za, zb) {
                (Some(za), Some(zb)) => Some(za + (zb - za) * t),
                _ => None,
            });
        }
    }
    (out, out_z, dense)
}

/// The ellipse of a curve's image: the curve is
/// c + M·cos t + N·sin t, A = J·[M N]; its major, ratio and axes.
struct Image {
    major: Vec2,
    ratio: f64,
    u1: Vec2,
    u2: Vec2,
    s1: f64,
    s2: f64,
}

fn image_of(j: &Jacobian, m: Vec2, n: Vec2) -> Image {
    let c1 = lin(j, m);
    let c2 = lin(j, n);
    let p = c1.x * c1.x + c2.x * c2.x;
    let s = c1.y * c1.y + c2.y * c2.y;
    let q = c1.x * c1.y + c2.x * c2.y;
    let e = sym2_eigen(p, q, s);
    let s1 = e.larger.sqrt();
    let s2 = maximum(e.smaller, 0.0).sqrt();
    let u1 = Vec2::new(cos(e.angle), sin(e.angle));
    Image {
        major: Vec2::new(s1 * u1.x, s1 * u1.y),
        ratio: s2 / s1,
        u1,
        u2: Vec2::new(-u1.y, u1.x),
        s1,
        s2,
    }
}

impl Image {
    /// The parameter of a point of the image, from its centre.
    fn param(&self, q: (f64, f64)) -> f64 {
        norm_angle(atan2(
            (q.0 * self.u2.x + q.1 * self.u2.y) / self.s2,
            (q.0 * self.u1.x + q.1 * self.u1.y) / self.s1,
        ))
    }
}

/// A text's height, turn (degrees) and width factor at J.
fn text_rule(j: &Jacobian, height: f64, rotation: f64, width: Option<f64>) -> (f64, f64, f64) {
    let rad = rotation * PI / 180.0;
    let lu = lin(j, Vec2::new(cos(rad), sin(rad)));
    let length = hypot(lu.x, lu.y);
    let d = det(j);
    let mut turn = atan2(lu.y, lu.x) * 180.0 / PI;
    if d < 0.0 {
        turn += 180.0;
    }
    turn = ((turn % 360.0) + 360.0) % 360.0;
    (
        height * d.abs() / length,
        turn,
        width.unwrap_or(1.0) * length * length / d.abs(),
    )
}

/// A shape under `warp`, with its paths' elevations `zs`
/// (as [`Warped::zs`]).
pub fn warp_shape(shape: &Shape, zs: &[Vec<Option<f64>>], warp: &Warp) -> Warped {
    if warp.is_similarity() {
        return similar(shape, zs, warp);
    }
    // A raster under an affine: its affine composed exactly, to + J·(corner − from).
    if let Shape::Raster { affine, .. } = shape {
        let Warp { from, to, m: j } = *warp;
        let [x0, a, b, y0, c, d] = *affine;
        let lin = |vx: f64, vy: f64| (j[0] * vx + j[2] * vy, j[1] * vx + j[3] * vy);
        let o = lin(x0 - from.x, y0 - from.y);
        let (col, row) = (lin(a, c), lin(b, d));
        let mut out = shape.clone();
        if let Shape::Raster { affine: next, .. } = &mut out {
            *next = [to.x + o.0, col.0, row.0, to.y + o.1, col.1, row.1];
        }
        return Warped {
            shape: out,
            zs: zs.to_vec(),
        };
    }
    if let Some(done) = common(shape, zs, warp) {
        return done;
    }
    match shape {
        Shape::Polyline {
            pts,
            bulges,
            holes,
            parts,
            closed,
            widths,
        } => {
            // A closed line's closing edge bends as a ring's (docs/adr/0258 §1).
            let (pts2, z, dense) = warp_ring(warp, pts, bulges, zs.first(), *closed);
            let mut out_zs = vec![z];
            let mut curves = dense;
            // Every part of a multi-part polyline, its elevations after the first's (docs/adr/0174).
            let parts = parts.as_ref().map(|ps| {
                let mut out = Vec::with_capacity(ps.len());
                for (k, part) in ps.iter().enumerate() {
                    let (p, z, d) = warp_ring(warp, &part.pts, &part.bulges, zs.get(k + 1), false);
                    out_zs.push(z);
                    curves |= d;
                    out.push(crate::entity::Part {
                        pts: Coords::plane(p),
                        bulges: if d { None } else { part.bulges.clone() },
                        holes: None,
                    });
                }
                out
            });
            Warped {
                shape: Shape::Polyline {
                    pts: Coords::plane(pts2),
                    bulges: if dense { None } else { bulges.clone() },
                    holes: holes.clone(),
                    parts,
                    closed: *closed,
                    // Its widths stay with its vertices while no arc became vertices (docs/adr/0258 §2).
                    widths: if curves { None } else { widths.clone() },
                },
                zs: out_zs,
            }
        }
        Shape::Polygon {
            pts,
            bulges,
            holes,
            parts,
        } => {
            let mut k = 0;
            let mut out_zs = Vec::new();
            let mut dense = false;
            let mut ring = |pts: &[Vec2], bulges: &Option<Vec<f64>>| -> Ring {
                let (p, z, d) = warp_ring(warp, pts, bulges, zs.get(k), true);
                k += 1;
                out_zs.push(z);
                dense |= d;
                Ring {
                    bulges: if d { None } else { bulges.clone() },
                    pts: Coords::plane(p),
                }
            };
            let outer = ring(pts, bulges);
            let holes = holes
                .as_ref()
                .map(|hs| hs.iter().map(|h| ring(&h.pts, &h.bulges)).collect());
            let parts = parts.as_ref().map(|ps| {
                let mut out = Vec::with_capacity(ps.len());
                for part in ps {
                    let own = ring(&part.pts, &part.bulges);
                    let holes = part
                        .holes
                        .as_ref()
                        .map(|hs| hs.iter().map(|h| ring(&h.pts, &h.bulges)).collect());
                    out.push(crate::entity::Part {
                        pts: own.pts,
                        bulges: own.bulges,
                        holes,
                    });
                }
                out
            });
            Warped {
                shape: Shape::Polygon {
                    pts: outer.pts,
                    bulges: outer.bulges,
                    holes,
                    parts,
                },
                zs: out_zs,
            }
        }
        Shape::Circle { c, r, z } => {
            curve(warp, *c, Vec2::new(*r, 0.0), Vec2::new(0.0, *r), None, *z)
        }
        Shape::Arc { c, r, a0, a1, z } => curve(
            warp,
            *c,
            Vec2::new(*r, 0.0),
            Vec2::new(0.0, *r),
            Some((*a0, *a0 + sweep(*a0, *a1))),
            *z,
        ),
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            z,
        } => {
            let n = Vec2::new(-major.y * ratio, major.x * ratio);
            let sw = sweep(*t0, *t1);
            let span = (sw < TAU - 1e-12).then_some((*t0, *t0 + sw));
            curve(warp, *c, *major, n, span, *z)
        }
        // Every other kind is `common`'s.
        _ => Warped {
            shape: shape.clone(),
            zs: zs.to_vec(),
        },
    }
}

/// A shape's paths in the order [`warp_shape`] carries their elevations: a polyline's vertices then its parts', an
/// area's ring and its holes, then each part's ring and holes. A polyline's holes are not warped.
fn paths(shape: &Shape) -> Vec<&Coords> {
    match shape {
        Shape::Polyline { pts, parts, .. } => std::iter::once(pts)
            .chain(parts.iter().flatten().map(|p| &p.pts))
            .collect(),
        Shape::Polygon {
            pts, holes, parts, ..
        } => {
            let mut out: Vec<&Coords> = std::iter::once(pts)
                .chain(holes.iter().flatten().map(|h| &h.pts))
                .collect();
            for p in parts.iter().flatten() {
                out.push(&p.pts);
                out.extend(p.holes.iter().flatten().map(|h| &h.pts));
            }
            out
        }
        _ => Vec::new(),
    }
}

/// [`paths`], to write.
fn paths_mut(shape: &mut Shape) -> Vec<&mut Coords> {
    match shape {
        Shape::Polyline { pts, parts, .. } => std::iter::once(pts)
            .chain(parts.iter_mut().flatten().map(|p| &mut p.pts))
            .collect(),
        Shape::Polygon {
            pts, holes, parts, ..
        } => {
            let mut out: Vec<&mut Coords> = std::iter::once(pts)
                .chain(holes.iter_mut().flatten().map(|h| &mut h.pts))
                .collect();
            for p in parts.iter_mut().flatten() {
                out.push(&mut p.pts);
                out.extend(p.holes.iter_mut().flatten().map(|h| &mut h.pts));
            }
            out
        }
        _ => Vec::new(),
    }
}

/// A shape under `warp` with its own Zs (docs/adr/9407 §3): the warp is in plan, each vertex keeps its Z, a line's
/// ends theirs, a vertex an arc becomes takes the arc's by angle; a path stays in its dimension (XY, at its level, a Z
/// per vertex). An object in a level plane stays in it, a curve that becomes vertices at its Z (decision 18). A
/// spline's points and a NURBS curve's control points keep theirs, and the curve's Z along it is made from them
/// (decision 23).
pub fn warp_in_space(shape: &Shape, warp: &Warp) -> Warped {
    let own: Vec<Vec<Option<f64>>> = match shape {
        Shape::Line { za, zb, .. } => vec![vec![*za, *zb]],
        _ => paths(shape)
            .into_iter()
            .map(|c| (0..c.len()).map(|i| c.z_at(i)).collect())
            .collect(),
    };
    let mut w = warp_shape(shape, &own, warp);
    let likes: Vec<crate::coords::Z> = paths(shape).into_iter().map(|c| c.z().clone()).collect();
    let at = |z: &[Option<f64>], i: usize| z.get(i).copied().flatten();
    match &mut w.shape {
        Shape::Line { za, zb, .. } => {
            if let Some(z) = w.zs.first() {
                (*za, *zb) = (at(z, 0), at(z, 1));
            }
        }
        warped => {
            for ((c, like), z) in paths_mut(warped).into_iter().zip(&likes).zip(&w.zs) {
                let mut out = Coords::begin(like, c.len());
                for (i, &p) in c.iter().enumerate() {
                    out.push(p, at(z, i));
                }
                *c = out;
            }
        }
    }
    w
}

/// `pts` mapped by `m` in plan, each keeping its Z (docs/adr/9407 §3, decision 23).
fn mapped(pts: &Coords, m: &Warp) -> Coords {
    let mut out = pts.clone();
    for (q, p) in out.xy_mut().iter_mut().zip(pts.iter()) {
        *q = m.point(*p);
    }
    out
}

/// The kinds that move by their points:
/// points, lines, a spline's fit points, an xline
/// or a ray by their point and J·dir; texts, notes, blocks, dimensions and
/// hatch patterns kept in shape at their anchor's derivative. None for a
/// path or a curve.
fn common(shape: &Shape, zs: &[Vec<Option<f64>>], m: &Warp) -> Option<Warped> {
    let with = |shape: Shape| Warped {
        shape,
        zs: zs.to_vec(),
    };
    Some(match shape {
        Shape::Point { p, z, parts } => with(Shape::Point {
            p: m.point(*p),
            z: *z,
            parts: parts.as_ref().map(|ps| {
                ps.iter()
                    .map(|q| crate::entity::PointPart {
                        p: m.point(q.p),
                        z: q.z,
                    })
                    .collect()
            }),
        }),
        Shape::Line { a, b, .. } => with(Shape::Line {
            a: m.point(*a),
            b: m.point(*b),
            za: None,
            zb: None,
        }),
        Shape::Spline { pts, closed } => with(Shape::Spline {
            pts: mapped(pts, m),
            closed: *closed,
        }),
        // Its control points mapped, each keeping its Z: exact under an affine map, the curve's shape near it under
        // the others; its fit points no longer describe it (docs/adr/0259 §2).
        Shape::Nurbs {
            degree,
            ctrl,
            knots,
            weights,
            closed,
            periodic,
            ..
        } => with(Shape::Nurbs {
            degree: *degree,
            ctrl: mapped(ctrl, m),
            knots: knots.clone(),
            weights: weights.clone(),
            closed: *closed,
            periodic: *periodic,
            fit: None,
            fit_tolerance: None,
            tangents: None,
        }),
        Shape::Xline { p, dir } | Shape::Ray { p, dir } => {
            let d = lin(&m.m, *dir);
            let l = hypot(d.x, d.y);
            let (p, dir) = (m.point(*p), Vec2::new(d.x / l, d.y / l));
            with(if matches!(shape, Shape::Ray { .. }) {
                Shape::Ray { p, dir }
            } else {
                Shape::Xline { p, dir }
            })
        }
        Shape::Text {
            p,
            text,
            height: h0,
            rotation: rotation_was,
            align,
            width_factor,
            mask,
            box_width,
            line_spacing,
            runs,
            flow,
            face,
            path,
            z,
        } => {
            let (height, rotation, width) = text_rule(&m.m, *h0, *rotation_was, *width_factor);
            // A multi-line text's box takes its letters' change of width (docs/adr/0182).
            let along = height * width / (h0 * width_factor.unwrap_or(1.0));
            let at = m.point(*p);
            // Along a curve, its vertices move and its bulges stay; the curve is seen
            // from the new frame (docs/adr/0196 §3).
            let path = path.as_ref().map(|curve| {
                let vs: Vec<Vec2> = curve
                    .world(*p, *rotation_was)
                    .into_iter()
                    .map(|v| m.point(v))
                    .collect();
                let bulges: Vec<f64> = (0..curve.pts.len()).map(|i| curve.bulge(i)).collect();
                crate::text::along::Curve::framed(&vs, &bulges, rotation)
            });
            with(Shape::Text {
                p: at,
                text: text.clone(),
                height,
                rotation,
                align: *align,
                width_factor: Some(width),
                mask: *mask,
                box_width: box_width.map(|w| w * along),
                line_spacing: *line_spacing,
                runs: runs.clone(),
                flow: flow.as_ref().map(|f| Box::new(f.scaled(height / h0))),
                face: face.clone(),
                path,
                z: *z,
            })
        }
        Shape::Leader {
            arms,
            blocks,
            pts,
            text,
            height,
            rotation,
            arrow,
            arrow_size,
            mask,
            z,
        } => {
            let (height, rotation, _) = text_rule(&m.m, *height, *rotation, None);
            let arms = arms.as_ref().map(|list| {
                list.iter()
                    .map(|a| crate::geom::leader::Arm {
                        pts: a.pts.iter().map(|&p| m.point(p)).collect(),
                    })
                    .collect()
            });
            with(Shape::Leader {
                arms,
                blocks: blocks.clone(),
                pts: pts.iter().map(|&p| m.point(p)).collect(),
                text: text.clone(),
                height,
                rotation,
                arrow: arrow.clone(),
                arrow_size: *arrow_size,
                mask: *mask,
                z: *z,
            })
        }
        Shape::Insert { p, .. } => {
            // The modify tools' similarity at the point: scale √|det J|, turn
            // the angle of J's first column, mirrored when J mirrors.
            let at = m.point(*p);
            let mut out = transform_shape(shape, &nearest_similarity(&m.m));
            if let Shape::Insert { p, .. } = &mut out {
                *p = at;
            }
            with(out)
        }
        // A picture keeps its shape under the similarity at its lower left corner, which
        // goes where the point goes; mirrored, its frame's new corner moves with it
        // (docs/adr/0192 §4).
        Shape::Image { p, .. } => {
            let at = m.point(*p);
            let s = nearest_similarity(&m.m);
            let from = crate::geom::affine::apply(&s, *p);
            let mut out = transform_shape(shape, &s);
            if let Shape::Image { p: corner, .. } = &mut out {
                *corner = Vec2::new(corner.x + at.x - from.x, corner.y + at.y - from.y);
            }
            with(out)
        }
        Shape::Dimension {
            a,
            b,
            c,
            angle,
            style,
            ..
        } => {
            let j = m.m;
            let (na, nb) = (m.point(*a), m.point(*b));
            let nc = c.map(|c| m.point(c));
            let linear_angle = (style.as_deref() == Some("linear")).then(|| {
                let rad = angle.unwrap_or(0.0) * PI / 180.0;
                let d = lin(&j, Vec2::new(cos(rad), sin(rad)));
                atan2(d.y, d.x) * 180.0 / PI
            });
            let mut out = transform_shape(shape, &nearest_similarity(&j));
            if let Shape::Dimension {
                a,
                b,
                c,
                angle,
                style,
                ..
            } = &mut out
            {
                // The similarity's mirror swaps an angle's arms; the points are f's.
                let swapped =
                    matches!(style.as_deref(), Some("angular" | "arcLength")) && det(&j) < 0.0;
                (*a, *b) = if swapped { (nb, na) } else { (na, nb) };
                *c = nc;
                if let Some(l) = linear_angle {
                    *angle = Some(l);
                }
            }
            with(out)
        }
        Shape::Hatch {
            ring,
            holes,
            pattern,
            assoc,
            boundary,
            z,
        } => {
            let j = m.m;
            let pattern = match pattern.kind.as_str() {
                // A pattern or a gradient by the similarity nearest J (docs/adr/0186 §8).
                "pattern" | "gradient" => carried(
                    pattern,
                    atan2(j[1], j[0]) * 180.0 / PI,
                    det(&j).abs().sqrt(),
                    det(&j) < 0.0,
                ),
                _ => {
                    let rad = pattern.angle * PI / 180.0;
                    let d = lin(&j, Vec2::new(cos(rad), sin(rad)));
                    let mut pattern = pattern.clone();
                    pattern.angle = (((atan2(d.y, d.x) * 180.0 / PI) % 180.0) + 180.0) % 180.0;
                    pattern.spacing *= det(&j).abs().sqrt();
                    *pattern
                }
            };
            // Its own origin goes with it (docs/adr/0331 §2).
            let mut pattern = pattern;
            pattern.origin = pattern.origin.map(|o| m.point(o));
            let map = |ps: &Vec<Vec2>| ps.iter().map(|&p| m.point(p)).collect::<Vec<_>>();
            // The exact boundary goes with it (docs/adr/0328 §1).
            with(Shape::Hatch {
                boundary: boundary
                    .as_ref()
                    .and_then(|b| crate::geom::hatch_boundary::mapped(b, &|p| Some(m.point(p)), j)),
                ring: map(ring),
                holes: holes.as_ref().map(|hs| hs.iter().map(map).collect()),
                pattern: Box::new(pattern),
                assoc: assoc.as_ref().map(|a| {
                    Box::new(HatchAssoc {
                        seed: m.point(a.seed),
                        ..*a.clone()
                    })
                }),
                z: *z,
            })
        }
        _ => return None,
    })
}

/// The similarity of the modify tools nearest J for a block or a dimension:
/// scale √|det J|, turned as J's first column, mirrored when J mirrors.
fn nearest_similarity(j: &Jacobian) -> Affine {
    let s = det(j).abs().sqrt();
    let theta = atan2(j[1], j[0]);
    let (c, sn) = (s * cos(theta), s * sin(theta));
    if det(j) < 0.0 {
        [c, sn, sn, -c, 0.0, 0.0]
    } else {
        [c, sn, -sn, c, 0.0, 0.0]
    }
}

/// A circle, an arc or an ellipse (c + M·cos t + N·sin t; `span` the arc's
/// parameters, none for a full curve) in the plane at `z`: the exact ellipse of its image.
fn curve(
    warp: &Warp,
    c: Vec2,
    m: Vec2,
    n: Vec2,
    span: Option<(f64, f64)>,
    z: Option<f64>,
) -> Warped {
    let point = |t: f64| {
        Vec2::new(
            c.x + m.x * cos(t) + n.x * sin(t),
            c.y + m.y * cos(t) + n.y * sin(t),
        )
    };
    let j = warp.m;
    let image = image_of(&j, m, n);
    let (t0, t1) = match span {
        None => (0.0, TAU),
        Some((a0, a1)) => {
            let gc = warp.g(c);
            let (s, e) = (warp.g(point(a0)), warp.g(point(a1)));
            let ts = image.param((s.0 - gc.0, s.1 - gc.1));
            let te = image.param((e.0 - gc.0, e.1 - gc.1));
            if det(&j) > 0.0 { (ts, te) } else { (te, ts) }
        }
    };
    Warped {
        shape: Shape::Ellipse {
            c: warp.point(c),
            major: image.major,
            ratio: image.ratio,
            t0,
            t1,
            z,
        },
        zs: Vec::new(),
    }
}

/// A similarity as the modify tools move a shape, in the centred frames
/// (translated to the source centre, the linear part, translated to the
/// target's: no national coordinate is multiplied); the elevations stay.
fn similar(shape: &Shape, zs: &[Vec<Option<f64>>], warp: &Warp) -> Warped {
    let Warp {
        from,
        to,
        m: [a, b, c, d],
    } = *warp;
    let moved = transform_shape(shape, &translation(-from.x, -from.y));
    let turned = transform_shape(&moved, &[a, b, c, d, 0.0, 0.0]);
    Warped {
        shape: transform_shape(&turned, &translation(to.x, to.y)),
        zs: zs.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::json::{FromJson, Json, to_string};

    /// The reference's cases (scripts/fixtures/warp_cases.py): every shape and its elevations. Coordinates within
    /// the file's metres, every other number within its relative tolerance
    /// (of its size, at least 1), the rest exactly.
    #[test]
    fn every_case_is_warped_as_the_reference_warps_it() {
        let file = Json::parse(include_str!("../../../../../fixtures/warp/v1/cases.json"))
            .expect("cases.json reads");
        let tolerance = file.get("tolerance");
        let metres = f64::from_json(tolerance.get("metres")).expect("metres");
        let relative = f64::from_json(tolerance.get("relative")).expect("relative");
        let Json::Arr(cases) = file.get("cases") else {
            panic!("cases")
        };
        assert_eq!(cases.len(), 2);
        let mut off = Vec::new();
        for case in cases {
            let name = String::from_json(case.get("name")).unwrap_or_default();
            let key = String::from_json(case.get("warp")).expect("a warp");
            let of = file.get("warps").get(&key);
            let warp = Warp {
                from: Vec2::from_json(of.get("from")).expect("from"),
                to: Vec2::from_json(of.get("to")).expect("to"),
                m: <[f64; 4]>::from_json(of.get("m")).expect("m"),
            };
            let shapes = Vec::<Shape>::from_json(case.get("objects")).expect("objects read");
            let zs = Vec::<Vec<Vec<Option<f64>>>>::from_json(case.get("zs")).expect("zs read");
            let warped: Vec<Warped> = shapes
                .iter()
                .zip(&zs)
                .map(|(shape, zs)| warp_shape(shape, zs, &warp))
                .collect();
            let shapes: Vec<Shape> = warped.iter().map(|w| w.shape.clone()).collect();
            let zs: Vec<_> = warped.into_iter().map(|w| w.zs).collect();
            for (what, got) in [("shapes", to_string(&shapes)), ("zs", to_string(&zs))] {
                let got = Json::parse(&got).expect("reads");
                let want = case.get("expected").get(what);
                if let Err(e) = close(&got, want, metres, relative, what) {
                    off.push(format!("{name}: {e}"));
                }
            }
        }
        assert!(
            off.is_empty(),
            "{} durum farklı:\n{}",
            off.len(),
            off.join("\n")
        );
    }

    fn close(a: &Json, e: &Json, metres: f64, relative: f64, path: &str) -> Result<(), String> {
        match (a, e) {
            (Json::Num(x), Json::Num(y)) => {
                let limit = if path.ends_with(".x") || path.ends_with(".y") {
                    metres
                } else {
                    relative * maximum(y.abs(), 1.0)
                };
                if (x - y).abs() <= limit {
                    Ok(())
                } else {
                    Err(format!("{path}: {x} ≠ {y} (fark {:e})", (x - y).abs()))
                }
            }
            (Json::Arr(xs), Json::Arr(ys)) => {
                if xs.len() != ys.len() {
                    return Err(format!("{path}: {} öğe ≠ {}", xs.len(), ys.len()));
                }
                for (i, (x, y)) in xs.iter().zip(ys).enumerate() {
                    close(x, y, metres, relative, &format!("{path}[{i}]"))?;
                }
                Ok(())
            }
            (Json::Obj(xs), Json::Obj(ys)) => {
                for (k, y) in ys {
                    close(a.get(k), y, metres, relative, &format!("{path}.{k}"))?;
                }
                match xs.iter().find(|(k, _)| !ys.iter().any(|(k2, _)| k2 == k)) {
                    Some((k, _)) => Err(format!("{path}.{k}: fazladan alan")),
                    None => Ok(()),
                }
            }
            _ if a == e => Ok(()),
            _ => Err(format!("{path}: {a:?} ≠ {e:?}")),
        }
    }

    #[test]
    fn a_similarity_moves_by_the_centred_frames() {
        let warp = Warp {
            from: Vec2::new(100.0, 200.0),
            to: Vec2::new(487_000.0, 4_420_000.0),
            m: [0.0, 1.0, -1.0, 0.0],
        };
        let w = warp_shape(
            &Shape::Circle {
                c: Vec2::new(110.0, 200.0),
                r: 2.0,
                z: None,
            },
            &[],
            &warp,
        );
        assert_eq!(
            w.shape,
            Shape::Circle {
                c: Vec2::new(487_000.0, 4_420_010.0),
                r: 2.0,
                z: None
            }
        );
    }
}
