//! The Zs along a spline and a NURBS curve (docs/adr/9407 decision 21, plan/geometri.md GM-27b): a curve with Zs is a
//! curve in space whose plan does not move with them. A spline's span takes its four points' Zs by the Barry–Goldman
//! steps on the plan's knots; a NURBS curve weighs its control points' Zs as it weighs their places. The chords a
//! computation takes a curve by keep within 0.1 mm of it in space, and a span built from a point without a Z has none
//! inside (§6). Böl's places, a closed curve's area, Patlat's polyline, Ötele's copy and a cut line carry them.
//!
//! The references here are the definitions, evaluated on their own: the Barry–Goldman pyramid and the Cox–de Boor
//! basis, not the Bézier spans and de Boor's steps the core takes.

use kentos_geometry_core::Vec2;
use kentos_geometry_core::coords::Coords;
use kentos_geometry_core::entity::{Entity, Shape};
use kentos_geometry_core::geom::curve_outline::{CURVE_TOL, spline_outline, spline_outline_z};
use kentos_geometry_core::geom::nurbs::{Nurbs, TOLERANCE, outline_z};
use kentos_geometry_core::geom::spline::{catmull_rom_beziers, catmull_rom_z};
use kentos_geometry_core::ops::areas::{area_of_entity, line_source};
use kentos_geometry_core::ops::curve_cuts::{Cut, Geometry};
use kentos_geometry_core::ops::edges::curve_chords;
use kentos_geometry_core::ops::explode::{Density, explode_with};
use kentos_geometry_core::ops::offset::offset_noted;
use kentos_geometry_core::ops::path::{Division, DivisionEnds, division_places};
use kentos_geometry_core::text::Font;
use kentos_linalg::Vec3;
use kentos_num::{hypot, maximum, minimum};

pub(super) const E: f64 = 486_500.0;
pub(super) const N: f64 = 4_412_300.0;
/// A Z far from 0 with a fraction: a value no default could give.
pub(super) const Z0: f64 = 1043.25;

pub(super) fn at(x: f64, y: f64) -> Vec2 {
    Vec2::new(E + x, N + y)
}

/// Fit points at TM coordinates with a turn and uneven steps, their Z rising and falling.
pub(super) fn winding() -> Coords {
    let xy = [
        (0.0, 0.0),
        (10.0, 2.0),
        (12.0, 15.0),
        (40.0, 16.0),
        (41.0, 0.0),
    ];
    Coords::each(
        xy.map(|(x, y)| at(x, y)).to_vec(),
        vec![Z0, Z0 + 3.25, Z0 + 0.75, Z0 + 7.5, Z0 + 5.75],
    )
    .unwrap()
}

/// A plan straight to a millimetre under a Z that climbs and falls metres: chords halved in plan alone would leave
/// their Zs far from the curve's.
fn climbing() -> Coords {
    let xy = [(0.0, 0.0), (10.0, 0.001), (20.0, 0.0), (30.0, 0.001)];
    Coords::each(
        xy.map(|(x, y)| at(x, y)).to_vec(),
        vec![Z0, Z0 + 5.0, Z0 - 3.0, Z0 + 4.0],
    )
    .unwrap()
}

/// The four values span `i` is built from: a closed curve's taken round, an open one's ends mirrored through its
/// first and last values.
fn four<T: Copy>(v: &[T], closed: bool, i: usize, mirror: impl Fn(T, T) -> T) -> [T; 4] {
    let n = v.len() as i64;
    let one = |j: i64| -> T {
        if closed {
            v[((j % n + n) % n) as usize]
        } else if j < 0 {
            mirror(v[1], v[0])
        } else if j >= n {
            mirror(v[v.len() - 2], v[v.len() - 1])
        } else {
            v[j as usize]
        }
    };
    let i = i as i64;
    [one(i - 1), one(i), one(i + 1), one(i + 2)]
}

/// The Barry–Goldman pyramid of four values on knots `t` at `u`.
fn pyramid(v: [f64; 4], t: [f64; 4], u: f64) -> f64 {
    let l = |a: f64, b: f64, ta: f64, tb: f64| (a * (tb - u) + b * (u - ta)) / (tb - ta);
    let (a1, a2, a3) = (
        l(v[0], v[1], t[0], t[1]),
        l(v[1], v[2], t[1], t[2]),
        l(v[2], v[3], t[2], t[3]),
    );
    let (b1, b2) = (l(a1, a2, t[0], t[2]), l(a2, a3, t[1], t[3]));
    l(b1, b2, t[1], t[2])
}

/// The spline in space at fraction `s` of span `i`: its plan's and its Z's pyramids on the centripetal knots of the
/// plan's places.
pub(super) fn on_spline(c: &Coords, closed: bool, i: usize, s: f64) -> Vec3 {
    let p = four(c.xy(), closed, i, |a: Vec2, b: Vec2| {
        Vec2::new(2.0 * b.x - a.x, 2.0 * b.y - a.y)
    });
    let zs: Vec<f64> = c.with_z().map(|(_, z)| z.unwrap()).collect();
    let z = four(&zs, closed, i, |a: f64, b: f64| 2.0 * b - a);
    let step = |a: Vec2, b: Vec2| hypot(b.x - a.x, b.y - a.y).sqrt();
    let t1 = step(p[0], p[1]);
    let t2 = t1 + step(p[1], p[2]);
    let t3 = t2 + step(p[2], p[3]);
    let t = [0.0, t1, t2, t3];
    let u = t1 + (t2 - t1) * s;
    Vec3::new(
        pyramid(p.map(|q| q.x), t, u),
        pyramid(p.map(|q| q.y), t, u),
        pyramid(z, t, u),
    )
}

/// The spline in space, `per` samples a span.
fn spline_samples(c: &Coords, closed: bool, per: usize) -> Vec<Vec3> {
    let spans = if closed { c.len() } else { c.len() - 1 };
    (0..spans)
        .flat_map(|i| (0..=per).map(move |k| on_spline(c, closed, i, k as f64 / per as f64)))
        .collect()
}

fn bezier(b: [f64; 4], s: f64) -> f64 {
    let r = 1.0 - s;
    b[0] * r * r * r + b[1] * 3.0 * r * r * s + b[2] * 3.0 * r * s * s + b[3] * s * s * s
}

fn to_segment(p: Vec3, a: Vec3, b: Vec3) -> f64 {
    let (d, q) = (b - a, p - a);
    let t = if d.len2() == 0.0 {
        0.0
    } else {
        (q.dot(d) / d.len2()).clamp(0.0, 1.0)
    };
    (q - d * t).len()
}

/// How far `p` is from the polyline through `pts` (a ring when `closed`).
fn off(p: Vec3, pts: &[Vec3], closed: bool) -> f64 {
    let n = pts.len();
    let count = if closed { n } else { n - 1 };
    (0..count)
        .map(|i| to_segment(p, pts[i], pts[(i + 1) % n]))
        .fold(f64::INFINITY, minimum)
}

/// The farthest any of `samples` is from the polyline through `pts`.
fn farthest(samples: &[Vec3], pts: &[Vec3], closed: bool) -> f64 {
    samples
        .iter()
        .map(|&p| off(p, pts, closed))
        .fold(0.0, maximum)
}

/// The vertices in space; every one has a Z.
fn in_space(c: &Coords) -> Vec<Vec3> {
    c.with_z()
        .map(|(p, z)| p.with_z(z.expect("a Z at every vertex")))
        .collect()
}

/// The B-spline basis function N(i, p) at `u` inside the domain, by the Cox–de Boor recursion (0/0 as 0).
pub(super) fn basis(k: &[f64], i: usize, p: usize, u: f64) -> f64 {
    if p == 0 {
        return if k[i] <= u && u < k[i + 1] { 1.0 } else { 0.0 };
    }
    let left = if k[i + p] > k[i] {
        (u - k[i]) / (k[i + p] - k[i]) * basis(k, i, p - 1, u)
    } else {
        0.0
    };
    let right = if k[i + p + 1] > k[i + 1] {
        (k[i + p + 1] - u) / (k[i + p + 1] - k[i + 1]) * basis(k, i + 1, p - 1, u)
    } else {
        0.0
    };
    left + right
}

/// A cubic NURBS curve of five control points at TM coordinates, one inner knot, uneven weights.
pub(super) fn cubic() -> (Vec<Vec2>, Vec<f64>, Vec<f64>) {
    (
        [
            (0.0, 0.0),
            (10.0, 30.0),
            (30.0, 30.0),
            (40.0, 0.0),
            (60.0, -20.0),
        ]
        .map(|(x, y)| at(x, y))
        .to_vec(),
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        vec![1.0, 2.0, 0.5, 1.0, 1.5],
    )
}

/// A cubic NURBS shape.
pub(super) fn nurbs(ctrl: Coords, knots: Vec<f64>, weights: Vec<f64>, closed: bool) -> Shape {
    Shape::Nurbs {
        degree: 3,
        ctrl,
        knots,
        weights: Some(weights),
        closed,
        periodic: false,
        fit: None,
        fit_tolerance: None,
        tangents: None,
    }
}

pub(super) fn cubic_shape(zs: Vec<Option<f64>>) -> Shape {
    let (ctrl, knots, weights) = cubic();
    nurbs(Coords::read(ctrl, Some(zs)).unwrap(), knots, weights, false)
}

pub(super) const CUBIC_ZS: [f64; 5] = [Z0, Z0 + 6.5, Z0 - 2.25, Z0 + 4.0, Z0 + 1.5];

#[test]
fn each_span_s_z_is_its_four_points_zs_on_the_plan_s_knots() {
    let c = winding();
    let zs: Vec<Option<f64>> = c.with_z().map(|(_, z)| z).collect();
    for closed in [false, true] {
        let spans = catmull_rom_z(&c, &zs, closed);
        assert_eq!(spans.len(), catmull_rom_beziers(&c, closed).len());
        for (i, z) in spans.iter().enumerate() {
            let z = z.map(|v| v.expect("every point has a Z"));
            // A span's ends are its points' own Zs, bit for bit.
            assert_eq!((Some(z[0]), Some(z[3])), (zs[i], zs[(i + 1) % c.len()]));
            for k in 0..=16 {
                let s = f64::from(k) / 16.0;
                let (want, got) = (on_spline(&c, closed, i, s).z, bezier(z, s));
                assert!((want - got).abs() < 1e-9, "{closed} {i} {s}: {want} {got}");
            }
        }
    }
}

#[test]
fn an_xy_or_a_level_curve_s_chords_are_its_plan_s() {
    let c = winding();
    for closed in [false, true] {
        let plan = spline_outline(&c, closed);
        assert_eq!(
            spline_outline_z(&Coords::plane(c.xy().to_vec()), closed, CURVE_TOL),
            Coords::plane(plan.clone())
        );
        assert_eq!(
            spline_outline_z(
                &Coords::level(c.xy().to_vec(), Z0).unwrap(),
                closed,
                CURVE_TOL
            ),
            Coords::level(plan, Z0).unwrap()
        );
    }
}

#[test]
fn a_spline_with_zs_keeps_within_the_tolerance_of_its_chords_in_space() {
    for c in [winding(), climbing()] {
        for closed in [false, true] {
            let chords = spline_outline_z(&c, closed, CURVE_TOL);
            let pts = in_space(&chords);
            let worst = farthest(&spline_samples(&c, closed, 400), &pts, closed);
            assert!(worst <= CURVE_TOL, "{closed}: {worst}");
            // Every fit point is a vertex, at its own Z.
            for (p, z) in c.with_z() {
                let k = chords.iter().position(|q| *q == p).expect("a fit point");
                assert_eq!(chords.z_at(k), z);
            }
        }
    }
}

#[test]
fn a_spline_span_built_from_a_point_without_a_z_has_none_inside() {
    // Six points, the last without a Z: the last two spans are built from it, the first three are not.
    let xy: Vec<Vec2> = [
        (0.0, 0.0),
        (10.0, 2.0),
        (12.0, 15.0),
        (40.0, 16.0),
        (41.0, 0.0),
        (55.0, -6.0),
    ]
    .map(|(x, y)| at(x, y))
    .to_vec();
    let zs = vec![
        Some(Z0),
        Some(Z0 + 3.25),
        Some(Z0 + 0.75),
        Some(Z0 + 7.5),
        Some(Z0 + 5.75),
        None,
    ];
    let c = Coords::read(xy.clone(), Some(zs.clone())).unwrap();
    let chords = spline_outline_z(&c, false, CURVE_TOL);
    let fourth = chords.iter().position(|p| *p == xy[3]).unwrap();
    assert!((0..=fourth).all(|i| chords.z_at(i).is_some()));
    for i in fourth + 1..chords.len() {
        // A fit point keeps its own; the vertices inside the two spans have none.
        let own = xy.iter().position(|p| *p == chords[i]).map(|k| zs[k]);
        assert_eq!(chords.z_at(i), own.flatten(), "vertex {i}");
    }
    // Those spans are halved as their plan is.
    let plan = spline_outline(&xy, false);
    let from = plan.iter().position(|p| *p == xy[3]).unwrap();
    assert_eq!(&chords[fourth..], &plan[from..]);
}

#[test]
fn a_nurbs_curve_s_z_weighs_its_control_points_zs_as_their_places() {
    let (ctrl, knots, weights) = cubic();
    let zs = CUBIC_ZS.map(Some);
    for w in [None, Some(&weights[..])] {
        let n = Nurbs {
            degree: 3,
            ctrl: &ctrl,
            knots: &knots,
            weights: w,
        };
        for k in 0..20 {
            let u = f64::from(k) / 20.0;
            let (p, z) = n.point_z(u, &zs);
            // The plan bit for bit.
            assert_eq!(p, n.point(u));
            let (mut num, mut den) = (0.0, 0.0);
            for (i, zi) in CUBIC_ZS.iter().enumerate() {
                let nw = basis(&knots, i, 3, u) * w.map_or(1.0, |w| w[i]);
                num += nw * zi;
                den += nw;
            }
            let z = z.expect("every control point has a Z");
            assert!((z - num / den).abs() < 1e-10, "{u}: {z} {}", num / den);
        }
    }
}

#[test]
fn a_nurbs_curve_has_no_z_where_a_control_point_without_one_weighs() {
    let (ctrl, knots, weights) = cubic();
    let n = Nurbs {
        degree: 3,
        ctrl: &ctrl,
        knots: &knots,
        weights: Some(&weights),
    };
    // The last point weighs on the second span only; at the inner knot it does not yet.
    let mut zs = CUBIC_ZS.map(Some);
    zs[4] = None;
    for (u, has) in [
        (0.0, true),
        (0.3, true),
        (0.5, true),
        (0.5001, false),
        (1.0, false),
    ] {
        assert_eq!(n.point_z(u, &zs).1.is_some(), has, "{u}");
    }
    // The first weighs on the first span only, and at the clamped start it is the curve's point.
    let mut zs = CUBIC_ZS.map(Some);
    zs[0] = None;
    for (u, has) in [(0.0, false), (0.3, false), (0.5, true), (1.0, true)] {
        assert_eq!(n.point_z(u, &zs).1.is_some(), has, "{u}");
    }
    // A clamped end is its end point: its own Z though the next has none.
    let mut zs = CUBIC_ZS.map(Some);
    zs[1] = None;
    assert_eq!(n.point_z(0.0, &zs).1, Some(CUBIC_ZS[0]));
    assert_eq!(n.point_z(0.25, &zs).1, None);
}

#[test]
fn a_nurbs_curve_with_zs_keeps_within_the_tolerance_of_its_chords_in_space() {
    let shape = cubic_shape(CUBIC_ZS.map(Some).to_vec());
    let chords = outline_z(&shape);
    let (ctrl, knots, weights) = cubic();
    let n = Nurbs {
        degree: 3,
        ctrl: &ctrl,
        knots: &knots,
        weights: Some(&weights),
    };
    let zs = CUBIC_ZS.map(Some);
    let samples: Vec<Vec3> = (0..=4000)
        .map(|k| {
            let (p, z) = n.point_z(f64::from(k) / 4000.0, &zs);
            p.with_z(z.unwrap())
        })
        .collect();
    let worst = farthest(&samples, &in_space(&chords), false);
    assert!(worst <= TOLERANCE, "{worst}");
    // Without Zs, the plan's own chords; at one level, those at the level.
    let plan = nurbs(
        Coords::plane(ctrl.clone()),
        knots.clone(),
        weights.clone(),
        false,
    );
    assert_eq!(outline_z(&plan), Coords::plane(n.tessellate(TOLERANCE)));
    let level = nurbs(
        Coords::level(ctrl.clone(), Z0).unwrap(),
        knots.clone(),
        weights.clone(),
        false,
    );
    assert_eq!(
        outline_z(&level),
        Coords::level(n.tessellate(TOLERANCE), Z0).unwrap()
    );
}

#[test]
fn bol_s_places_lie_on_the_curve_in_space() {
    let c = winding();
    let shape = Shape::Spline {
        pts: c.clone(),
        closed: false,
    };
    let places = division_places(
        &shape,
        &Division::Parts(7.0),
        false,
        None,
        DivisionEnds::Both,
    );
    assert_eq!(places.len(), 8);
    // Its ends at the end points' own Zs.
    for (place, own) in [(places[0], c.z_at(0)), (places[7], c.z_at(4))] {
        assert!((place.z.unwrap() - own.unwrap()).abs() < 1e-9);
    }
    let curve = spline_samples(&c, false, 2000);
    for p in &places {
        let q = p.at.with_z(p.z.expect("a Z at every place"));
        assert!(off(q, &curve, false) <= CURVE_TOL + 1e-5, "{p:?}");
    }
    // A NURBS curve's too.
    let shape = cubic_shape(CUBIC_ZS.map(Some).to_vec());
    let chords = in_space(&outline_z(&shape));
    for p in division_places(
        &shape,
        &Division::Parts(5.0),
        false,
        None,
        DivisionEnds::None,
    ) {
        let q = p.at.with_z(p.z.expect("a Z at every place"));
        assert!(off(q, &chords, false) < 1e-9, "{p:?}");
    }
}

#[test]
fn a_closed_curve_s_area_lies_at_its_zs() {
    let shape = Shape::Spline {
        pts: winding(),
        closed: true,
    };
    let area = area_of_entity(&shape).expect("an area");
    let (ring, is_ring) = curve_chords(&shape).unwrap();
    assert!(is_ring && ring.has_z() && ring.missing() == 0);
    assert_eq!(area.outer.pts, ring);
    // A closed NURBS curve's ring leaves out the end that comes back to its start.
    let (mut ctrl, knots, weights) = cubic();
    ctrl[4] = ctrl[0];
    let mut zs = CUBIC_ZS.map(Some).to_vec();
    zs[4] = zs[0];
    let shape = nurbs(Coords::read(ctrl, Some(zs)).unwrap(), knots, weights, true);
    let area = area_of_entity(&shape).expect("an area");
    let all = outline_z(&shape);
    assert_eq!(area.outer.pts.len(), all.len() - 1);
    assert_eq!(area.outer.pts.missing(), 0);
    assert_eq!(area.outer.pts.z_at(0), Some(Z0));
}

#[test]
fn patlat_s_polyline_carries_the_curve_s_zs() {
    let shape = cubic_shape(CUBIC_ZS.map(Some).to_vec());
    let Cut::Pieces(pieces) = explode_with(&shape, "", Font::DEFAULT, None) else {
        panic!("pieces");
    };
    let Shape::Polyline { pts, .. } = &pieces[0].shape else {
        panic!("a polyline");
    };
    assert_eq!(*pts, outline_z(&shape));
    // At a density: eight equal pieces in plan, each vertex on the curve in space.
    let spline = Shape::Spline {
        pts: winding(),
        closed: false,
    };
    let Cut::Pieces(pieces) = explode_with(&spline, "", Font::DEFAULT, Some(Density::Count(8)))
    else {
        panic!("pieces");
    };
    let Shape::Polyline { pts, .. } = &pieces[0].shape else {
        panic!("a polyline");
    };
    assert_eq!(pts.len(), 9);
    let curve = spline_samples(&winding(), false, 2000);
    for q in in_space(pts) {
        assert!(off(q, &curve, false) <= CURVE_TOL + 1e-5, "{q:?}");
    }
}

#[test]
fn otele_s_copy_takes_its_chords_zs() {
    let shape = Shape::Spline {
        pts: winding(),
        closed: false,
    };
    let (copy, _) = offset_noted(&shape, 2.0, at(20.0, 30.0));
    let Geometry::Ok(copy) = copy else {
        panic!("a copy");
    };
    let Shape::Polyline { pts, .. } = &copy.shape else {
        panic!("a polyline");
    };
    let (chords, _) = curve_chords(&shape).unwrap();
    let zs: Vec<f64> = chords.with_z().map(|(_, z)| z.unwrap()).collect();
    // Each vertex of the copy at its counterpart's Z: the ends at the ends'.
    assert_eq!(pts.missing(), 0);
    assert!(pts.with_z().all(|(_, z)| zs.contains(&z.unwrap())));
    assert_eq!(
        (pts.z_at(0), pts.z_at(pts.len() - 1)),
        (chords.z_at(0), chords.z_at(chords.len() - 1))
    );
}

#[test]
fn a_curve_as_a_cut_line_brings_its_chords_zs() {
    let shape = Shape::Spline {
        pts: winding(),
        closed: false,
    };
    let source = line_source(&[Entity::new(shape.clone())]);
    let rise = source.rise.expect("the chords' Zs");
    let (chords, _) = curve_chords(&shape).unwrap();
    assert_eq!(source.edges.len(), chords.len() - 1);
    for (i, ends) in rise.iter().enumerate() {
        assert_eq!(*ends, [chords.z_at(i), chords.z_at(i + 1)]);
    }
}
