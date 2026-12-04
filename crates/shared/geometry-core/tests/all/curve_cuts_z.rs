//! A cut curve, a bounded copy and a warped curve keep their Zs (docs/adr/9407 decision 23, plan/geometri.md GM-27b).
//! Kır's and Buda's pieces of a NURBS curve are the same curve in space: a piece's place and Z at a parameter are the
//! whole curve's there, and where a control point without a Z weighs the piece has none either. A piece of a curve at a
//! level stays at it, one in plan in plan. A bounded Ötele's copy of an ellipse lies in its plane, and each vertex of a
//! spline's or a NURBS curve's copy is at the curve's Z at the place it is the normal of. A warp moves a curve's points
//! in plan and keeps their Zs.
//!
//! The references are the definitions, evaluated on their own (`curve_z`'s Cox–de Boor basis and Barry–Goldman
//! pyramid), not the knot insertion, de Casteljau halving and de Boor steps the core takes.

use super::curve_z::{CUBIC_ZS, E, N, Z0, at, basis, cubic, cubic_shape, nurbs, on_spline};
use kentos_geometry_core::Vec2;
use kentos_geometry_core::coords::{Coords, Z};
use kentos_geometry_core::entity::{Entity, Shape};
use kentos_geometry_core::geom::intersect::Edge;
use kentos_geometry_core::geom::nurbs::of;
use kentos_geometry_core::ops::curve_cuts::Cut;
use kentos_geometry_core::ops::nurbs_cuts::{break_at, trim};
use kentos_geometry_core::ops::offset_bounded::offset;
use kentos_geometry_core::ops::warp::{Warp, warp_in_space};
use kentos_num::{TAU, hypot, maximum, minimum};

/// A NURBS shape's place (relative to E, N: no TM coordinate rounds it) and Z at `u` inside its domain, by the
/// definition: Σ Nᵢ·wᵢ·Pᵢ / Σ Nᵢ·wᵢ (Cox–de Boor), its Z alike; none where a control point without one weighs.
fn defined(shape: &Shape, u: f64) -> (Vec2, Option<f64>) {
    let Shape::Nurbs {
        degree,
        ctrl,
        knots,
        weights,
        ..
    } = shape
    else {
        panic!("a NURBS curve");
    };
    let (mut x, mut y, mut z, mut den, mut known) = (0.0, 0.0, 0.0, 0.0, true);
    for (i, (p, zi)) in ctrl.with_z().enumerate() {
        let nw = basis(knots, i, *degree, u) * weights.as_ref().map_or(1.0, |w| w[i]);
        if nw == 0.0 {
            continue;
        }
        (x, y, den) = (x + nw * (p.x - E), y + nw * (p.y - N), den + nw);
        match zi {
            Some(zi) => z += nw * zi,
            None => known = false,
        }
    }
    (Vec2::new(x / den, y / den), known.then(|| z / den))
}

/// `piece` is `whole` in space: at 39 parameters inside it, its place and Z are `whole`'s at `back` of the parameter.
/// The place within 10⁻⁸ m: the core inserts knots at TM coordinates, whose last bit is 10⁻⁹ m.
fn same_curve(piece: &Shape, whole: &Shape, back: impl Fn(f64) -> f64) {
    let (a, b) = of(piece).expect("a curve").domain();
    for k in 1..40 {
        let u = a + (b - a) * f64::from(k) / 40.0;
        let ((p, z), (q, w)) = (defined(piece, u), defined(whole, back(u)));
        assert!(hypot(p.x - q.x, p.y - q.y) < 1e-8, "{u}: {p:?} {q:?}");
        match (z, w) {
            (Some(z), Some(w)) => assert!((z - w).abs() < 1e-9, "{u}: {z} {w}"),
            (None, None) => {}
            _ => panic!("{u}: {z:?} {w:?}"),
        }
    }
}

/// The NURBS pieces of a cut.
fn pieces(cut: Cut) -> Vec<Shape> {
    let Cut::Pieces(pieces) = cut else {
        panic!("pieces");
    };
    pieces.into_iter().map(|e| e.shape).collect()
}

fn ctrl_z(s: &Shape) -> &Z {
    match s {
        Shape::Nurbs { ctrl, .. } => ctrl.z(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn kir_s_pieces_are_the_curve_in_space() {
    let whole = cubic_shape(CUBIC_ZS.map(Some).to_vec());
    let c = of(&whole).unwrap();
    // Before, at and after the inner knot.
    for cut in [0.3, 0.5, 0.71] {
        let p = c.point(cut);
        let pieces = pieces(break_at(&Entity::new(whole.clone()), p, p));
        assert_eq!(pieces.len(), 2);
        for piece in &pieces {
            assert!(matches!(ctrl_z(piece), Z::Each(_)), "{piece:?}");
            same_curve(piece, &whole, |u| u);
        }
    }
}

#[test]
fn buda_s_piece_is_the_curve_in_space() {
    let whole = cubic_shape(CUBIC_ZS.map(Some).to_vec());
    let x = at(25.0, 0.0).x;
    let edge = Edge::Seg {
        a: Vec2::new(x, N - 100.0),
        b: Vec2::new(x, N + 100.0),
    };
    // The part past the boundary picked: the piece from the start to the boundary is left.
    let pieces = pieces(trim(&Entity::new(whole.clone()), at(50.0, -10.0), &[edge]));
    assert_eq!(pieces.len(), 1);
    same_curve(&pieces[0], &whole, |u| u);
    let c = of(&pieces[0]).unwrap();
    assert!((c.point(c.domain().1).x - x).abs() < 1e-9);
}

/// A closed curve opened by Kır runs from the second point round past its seam to the first: the part after the seam
/// is the curve's from its start.
#[test]
fn a_closed_curve_opened_by_kir_is_the_curve_in_space() {
    let (mut ctrl, knots, weights) = cubic();
    ctrl[4] = ctrl[0];
    let mut zs = CUBIC_ZS.map(Some).to_vec();
    zs[4] = zs[0];
    let whole = nurbs(Coords::read(ctrl, Some(zs)).unwrap(), knots, weights, true);
    let c = of(&whole).unwrap();
    let pieces = pieces(break_at(
        &Entity::new(whole.clone()),
        c.point(0.3),
        c.point(0.8),
    ));
    assert_eq!(pieces.len(), 1);
    let (a, b) = of(&pieces[0]).unwrap().domain();
    assert!((a - 0.8).abs() < 1e-9 && (b - 1.3).abs() < 1e-9, "{a} {b}");
    same_curve(&pieces[0], &whole, |u| if u > 1.0 { u - 1.0 } else { u });
}

/// The last control point has no Z and weighs only past the inner knot (0.5): a piece before it has every Z, a piece
/// reaching past it has none there, as the whole curve has none.
#[test]
fn a_piece_has_no_z_where_a_control_point_without_one_weighs() {
    let mut zs = CUBIC_ZS.map(Some).to_vec();
    zs[4] = None;
    let whole = cubic_shape(zs);
    let c = of(&whole).unwrap();
    for cut in [0.3, 0.7] {
        let p = c.point(cut);
        let pieces = pieces(break_at(&Entity::new(whole.clone()), p, p));
        assert_eq!(pieces.len(), 2);
        for piece in &pieces {
            same_curve(piece, &whole, |u| u);
        }
        // The first piece ends before the knot when cut at 0.3: built of points with Zs.
        assert_eq!(matches!(ctrl_z(&pieces[0]), Z::Each(_)), cut < 0.5);
        assert!(matches!(ctrl_z(&pieces[1]), Z::Gaps(_)));
    }
}

#[test]
fn a_level_curve_s_pieces_stay_at_its_level_and_a_plan_s_in_plan() {
    let (ctrl, knots, weights) = cubic();
    let level = nurbs(
        Coords::level(ctrl.clone(), Z0).unwrap(),
        knots.clone(),
        weights.clone(),
        false,
    );
    let plan = nurbs(Coords::plane(ctrl), knots, weights, false);
    for (shape, want) in [(level, Z::Level(Z0)), (plan, Z::None)] {
        let p = of(&shape).unwrap().point(0.4);
        for piece in pieces(break_at(&Entity::new(shape.clone()), p, p)) {
            assert_eq!(ctrl_z(&piece), &want);
        }
    }
}

/// The copy's vertices.
fn path(s: &Shape) -> &Coords {
    match s {
        Shape::Polyline { pts, .. } | Shape::Polygon { pts, .. } => pts,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_bounded_copy_of_an_ellipse_lies_in_its_plane() {
    let ellipse = |t1: f64, z: Option<f64>| Shape::Ellipse {
        c: at(0.0, 0.0),
        major: Vec2::new(30.0, 40.0),
        ratio: 0.4,
        t0: 0.0,
        t1,
        z,
    };
    for t1 in [TAU, 2.0] {
        for z in [Some(Z0), None] {
            let copy = offset(&ellipse(t1, z), 2.0, at(100.0, 100.0), 1e-4).expect("a copy");
            assert_eq!(path(&copy.shape).z(), &z.map_or(Z::None, Z::Level), "{t1}");
        }
    }
}

/// Where in [a, b] `f` is least (golden section to the last bits; `f` has one least there).
fn least(f: impl Fn(f64) -> f64, mut a: f64, mut b: f64) -> f64 {
    const G: f64 = 0.618_033_988_749_894_9;
    for _ in 0..120 {
        let (c, d) = (b - G * (b - a), a + G * (b - a));
        if f(c) <= f(d) {
            b = d;
        } else {
            a = c;
        }
    }
    0.5 * (a + b)
}

/// The foot of `v` (relative to E, N) on a curve given by `at` over `spans` spans of parameter 0..1: the span, the
/// parameter in it and the place there in space, nearest `v` in plan.
fn foot(v: Vec2, spans: usize, at: impl Fn(usize, f64) -> (Vec2, f64)) -> (usize, f64, Vec2, f64) {
    let far = |i: usize, s: f64| {
        let (p, _) = at(i, s);
        (p.x - v.x) * (p.x - v.x) + (p.y - v.y) * (p.y - v.y)
    };
    let mut best = (f64::INFINITY, 0, 0.0);
    for i in 0..spans {
        let coarse = (0..=400)
            .map(|k| f64::from(k) / 400.0)
            .min_by(|a, b| far(i, *a).total_cmp(&far(i, *b)))
            .unwrap();
        let s = least(
            |s| far(i, s),
            maximum(coarse - 1.0 / 400.0, 0.0),
            minimum(coarse + 1.0 / 400.0, 1.0),
        );
        if far(i, s) < best.0 {
            best = (far(i, s), i, s);
        }
    }
    let (_, i, s) = best;
    let (p, z) = at(i, s);
    (i, s, p, z)
}

/// A gentle spline (its bends far wider than the copies' 2 m) at TM coordinates, its Z rising and falling.
fn gentle(zs: [Option<f64>; 5]) -> Coords {
    let xy = [
        (0.0, 0.0),
        (20.0, 5.0),
        (40.0, 0.0),
        (60.0, -5.0),
        (80.0, 0.0),
    ];
    Coords::read(xy.map(|(x, y)| at(x, y)).to_vec(), Some(zs.to_vec())).unwrap()
}

const GENTLE_ZS: [f64; 5] = [Z0, Z0 + 3.5, Z0 + 1.25, Z0 + 6.0, Z0 + 2.0];

/// The spline relative to E, N, every point with a Z (`fill` for one without).
fn relative(c: &Coords, fill: f64) -> Coords {
    let xy = c.xy().iter().map(|p| Vec2::new(p.x - E, p.y - N)).collect();
    let zs = c.with_z().map(|(_, z)| z.unwrap_or(fill)).collect();
    Coords::each(xy, zs).unwrap()
}

#[test]
fn a_bounded_copy_of_a_spline_is_at_the_curve_s_z_at_each_vertex_s_foot() {
    let c = gentle(GENTLE_ZS.map(Some));
    let shape = Shape::Spline {
        pts: c.clone(),
        closed: false,
    };
    let copy = offset(&shape, 2.0, at(40.0, 20.0), 1e-4).expect("a copy");
    let pts = path(&copy.shape);
    assert!(pts.len() > 10 && pts.missing() == 0, "{pts:?}");
    let reference = relative(&c, 0.0);
    for (v, z) in pts.with_z() {
        let v = Vec2::new(v.x - E, v.y - N);
        let (_, _, q, zr) = foot(v, 4, |i, s| {
            let p = on_spline(&reference, false, i, s);
            (Vec2::new(p.x, p.y), p.z)
        });
        assert!((hypot(q.x - v.x, q.y - v.y) - 2.0).abs() < 1e-4, "{v:?}");
        assert!((z.unwrap() - zr).abs() < 1e-6, "{v:?}: {z:?} {zr}");
    }
}

/// The first point has no Z: the spans built from it (the first two) have none inside, the copy's vertices there have
/// none; a vertex at a point is at the point's own Z, the rest at the curve's.
#[test]
fn a_bounded_copy_has_no_z_where_its_span_has_none() {
    let mut zs = GENTLE_ZS.map(Some);
    zs[0] = None;
    let c = gentle(zs);
    let shape = Shape::Spline {
        pts: c.clone(),
        closed: false,
    };
    let copy = offset(&shape, 2.0, at(40.0, 20.0), 1e-4).expect("a copy");
    let pts = path(&copy.shape);
    assert!(pts.missing() > 0 && pts.missing() < pts.len(), "{pts:?}");
    let reference = relative(&c, Z0);
    for (v, z) in pts.with_z() {
        let v = Vec2::new(v.x - E, v.y - N);
        let (i, s, _, zr) = foot(v, 4, |i, s| {
            let p = on_spline(&reference, false, i, s);
            (Vec2::new(p.x, p.y), p.z)
        });
        let at_point = !(1e-6..=1.0 - 1e-6).contains(&s);
        let known = if at_point {
            i + usize::from(s > 0.5) != 0
        } else {
            i >= 2
        };
        assert_eq!(z.is_some(), known, "{v:?} in span {i} at {s}");
        if let Some(z) = z {
            assert!((z - zr).abs() < 1e-6, "{v:?}: {z} {zr}");
        }
    }
}

#[test]
fn a_bounded_copy_of_a_nurbs_curve_is_at_the_curve_s_z_at_each_vertex_s_foot() {
    let whole = cubic_shape(CUBIC_ZS.map(Some).to_vec());
    // The weights' spread (4) needs a tolerance above the numbers' safety margin at TM coordinates.
    let copy = offset(&whole, 2.0, at(25.0, 40.0), 1e-3).expect("a copy");
    let pts = path(&copy.shape);
    assert!(pts.len() > 10 && pts.missing() == 0, "{pts:?}");
    for (v, z) in pts.with_z() {
        let v = Vec2::new(v.x - E, v.y - N);
        // The domain's end is outside the basis' half-open spans: the curve up to just before it.
        let (_, _, q, zr) = foot(v, 1, |_, u| {
            let (p, z) = defined(&whole, minimum(u, 1.0 - 1e-12));
            (p, z.unwrap())
        });
        assert!((hypot(q.x - v.x, q.y - v.y) - 2.0).abs() < 1e-3, "{v:?}");
        assert!((z.unwrap() - zr).abs() < 1e-6, "{v:?}: {z:?} {zr}");
    }
}

#[test]
fn a_warp_moves_a_curve_s_points_in_plan_and_keeps_their_zs() {
    let spline = Shape::Spline {
        pts: gentle(GENTLE_ZS.map(Some)),
        closed: false,
    };
    let curve = cubic_shape(CUBIC_ZS.map(Some).to_vec());
    let (from, to) = (at(0.0, 0.0), at(5.0, 5.0));
    let warps = [
        Warp::Affine {
            from,
            to,
            m: [1.1, 0.2, -0.1, 0.9],
        },
        Warp::Projective {
            from,
            to,
            h: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1e-4, 0.0],
        },
    ];
    for warp in &warps {
        for shape in [&spline, &curve] {
            let after = warp_in_space(shape, warp).expect("warped").shape;
            let (before, after) = match (shape, &after) {
                (Shape::Spline { pts: a, .. }, Shape::Spline { pts: b, .. })
                | (Shape::Nurbs { ctrl: a, .. }, Shape::Nurbs { ctrl: b, .. }) => (a, b),
                other => panic!("{other:?}"),
            };
            assert_eq!(after.z(), before.z(), "{warp:?}");
            assert_ne!(after.xy(), before.xy(), "{warp:?}");
        }
    }
}
