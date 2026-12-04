//! A NURBS curve built with its points' Zs (docs/adr/9407 decision 25): through fit points it passes each at its Z and
//! its plan is the curve's in plan, bit for bit; its end tangents lift it at the end chords' grades; by its control
//! points it keeps theirs, a closed one's wrapped copies too; a point put on it takes its Z there, one put off it none.
//! TM coordinates (EPSG:5254), Z about 1043 m.

use kentos_geometry_core::Vec2;
use kentos_geometry_core::geom::nurbs::WithZs;
use kentos_geometry_core::geom::nurbs_build::{
    BuildError, by_control, by_control_z, through, through_tangents, through_tangents_z, through_z,
};

const E: f64 = 486_512.0;
const N: f64 = 4_412_334.0;
/// A Z with a decimal fraction no binary one is: a rounding shows in its last bit.
const ONE_Z: f64 = 1043.37;

fn tm(pts: &[(f64, f64)]) -> Vec<Vec2> {
    pts.iter().map(|(x, y)| Vec2::new(E + x, N + y)).collect()
}

/// A stream bed: five points, falling and rising.
fn bed() -> (Vec<Vec2>, Vec<f64>) {
    (
        tm(&[
            (0.0, 0.0),
            (12.0, 7.5),
            (25.0, 3.0),
            (38.0, 11.0),
            (52.0, 6.25),
        ]),
        vec![1043.25, 1044.75, 1044.0, 1045.5, 1044.25],
    )
}

/// A pond's edge, closed.
fn pond() -> (Vec<Vec2>, Vec<f64>) {
    (
        tm(&[
            (60.0, 10.0),
            (80.0, 8.0),
            (86.0, 22.0),
            (70.0, 30.0),
            (56.0, 22.0),
        ]),
        vec![1043.25, 1043.75, 1045.25, 1044.5, 1043.5],
    )
}

/// The curve's Z where it passes `q` (its point nearest it).
fn z_at(c: &WithZs, q: Vec2) -> (f64, f64) {
    let view = c.curve.view();
    let (on, z) = view.point_z(view.closest(q), &c.zs);
    (kentos_num::hypot(on.x - q.x, on.y - q.y), z.expect("a Z"))
}

#[test]
fn a_curve_through_points_with_zs_is_the_plan_curve_and_passes_each_at_its_z() {
    for (pts, zs, closed) in [(bed().0, bed().1, false), (pond().0, pond().1, true)] {
        for degree in [2, 3] {
            let c = through_z(&pts, &zs, degree, closed).expect("a curve");
            // The plan is the curve in plan, bit for bit: each column takes its own steps.
            assert_eq!(c.curve, through(&pts, degree, closed).unwrap(), "{degree}");
            assert_eq!(c.zs.len(), c.curve.ctrl.len());
            for (q, want) in pts.iter().zip(&zs) {
                // In plan within a few of the TM coordinates' last bits (10⁻⁹ m).
                let (off, z) = z_at(&c, *q);
                assert!(off < 1e-8, "{degree} {closed}: {off}");
                assert!((z - want).abs() < 1e-9, "{degree} {closed}: {z} {want}");
            }
            // A closed curve's wrapped control points have their points' Zs.
            if closed {
                let n = c.zs.len() - c.curve.degree;
                assert!((0..c.zs.len()).all(|i| c.zs[i] == c.zs[i % n]));
            }
        }
    }
}

#[test]
fn points_at_one_z_give_a_curve_at_it_bit_for_bit() {
    let (pts, _) = bed();
    let level = vec![ONE_Z; pts.len()];
    let open = through_z(&pts, &level, 3, false).unwrap();
    let closed = through_z(&pond().0, &level, 3, true).unwrap();
    let tangents = through_tangents_z(
        &pts,
        &level,
        3,
        Some(Vec2::new(1.0, 1.0)),
        Some(Vec2::new(1.0, -0.5)),
    )
    .unwrap();
    let ctrl: Vec<Vec2> = pts.clone();
    let wrapped = by_control_z(3, &ctrl, &[Some(ONE_Z); 5], None, true).unwrap();
    for c in [&open, &closed, &tangents, &wrapped] {
        assert!(c.zs.iter().all(|z| *z == Some(ONE_Z)), "{:?}", c.zs);
        let view = c.curve.view();
        let (lo, hi) = view.domain();
        for k in 0..=200 {
            let u = lo + (hi - lo) * f64::from(k) / 200.0;
            assert_eq!(view.point_z(u, &c.zs).1, Some(ONE_Z), "{u}");
        }
    }
}

#[test]
fn end_tangents_lift_the_curve_at_the_end_chords_grades() {
    let (pts, zs) = bed();
    let (s, e) = (Vec2::new(1.0, 1.0), Vec2::new(1.0, -0.5));
    for (start, end) in [(Some(s), Some(e)), (Some(s), None), (None, Some(e))] {
        let c = through_tangents_z(&pts, &zs, 3, start, end).expect("a curve");
        assert_eq!(c.curve, through_tangents(&pts, 3, start, end).unwrap());
        for (q, want) in pts.iter().zip(&zs) {
            let (off, z) = z_at(&c, *q);
            assert!(off < 1e-8 && (z - want).abs() < 1e-9, "{off} {z} {want}");
        }
        // The Z's rise over the run in plan near a constrained end: the end chord's grade.
        let view = c.curve.view();
        let (lo, hi) = view.domain();
        let grade = |a: f64, b: f64| {
            let (pa, za) = view.point_z(a, &c.zs);
            let (pb, zb) = view.point_z(b, &c.zs);
            (zb.unwrap() - za.unwrap()) / kentos_num::hypot(pb.x - pa.x, pb.y - pa.y)
        };
        let chord = |i: usize, j: usize| {
            (zs[j] - zs[i]) / kentos_num::hypot(pts[j].x - pts[i].x, pts[j].y - pts[i].y)
        };
        let h = 1e-6;
        if start.is_some() {
            let got = grade(lo, lo + h);
            assert!((got - chord(0, 1)).abs() < 1e-4, "{got} {}", chord(0, 1));
        }
        if end.is_some() {
            let got = grade(hi - h, hi);
            assert!((got - chord(3, 4)).abs() < 1e-4, "{got} {}", chord(3, 4));
        }
    }
}

#[test]
fn a_curve_by_its_control_points_keeps_their_zs() {
    let (ctrl, _) = bed();
    let zs = [
        Some(1043.25),
        None,
        Some(1044.0),
        Some(1045.5),
        Some(1044.25),
    ];
    let open = by_control_z(3, &ctrl, &zs, None, false).unwrap();
    assert_eq!(open.curve, by_control(3, &ctrl, None, None, false).unwrap());
    assert_eq!(open.zs, zs.to_vec());
    let weights = [1.0, 2.0, 1.0, 0.5, 1.0];
    let closed = by_control_z(2, &ctrl, &zs, Some(&weights), true).unwrap();
    assert_eq!(
        closed.curve,
        by_control(2, &ctrl, Some(&weights), None, true).unwrap()
    );
    assert_eq!(
        closed.zs,
        vec![zs[0], zs[1], zs[2], zs[3], zs[4], zs[0], zs[1]]
    );
}

#[test]
fn a_point_put_on_the_curve_takes_its_z_there_and_one_off_it_none() {
    let (pts, zs) = bed();
    let c = through_z(&pts, &zs, 3, false).unwrap();
    let view = c.curve.view();
    for u in [0.0, 0.13, 0.5, 0.87, 1.0] {
        let (q, z) = view.point_z(u, &c.zs);
        let got = view.z_put_on(&c.zs, q).expect("on the curve");
        assert!((got - z.unwrap()).abs() < 1e-9, "{u}: {got} {z:?}");
        // A millimetre off it, across: none, which would be made up.
        let d = view.derivs(u, 1)[1];
        let l = kentos_num::hypot(d.x, d.y);
        let off = Vec2::new(q.x - d.y / l * 1e-3, q.y + d.x / l * 1e-3);
        assert_eq!(view.z_put_on(&c.zs, off), None, "{u}");
    }
    // A curve in plan has no Z anywhere.
    let flat = vec![None; c.zs.len()];
    assert_eq!(view.z_put_on(&flat, view.point(0.5)), None);
}

#[test]
fn zs_not_one_per_point_are_refused() {
    let (pts, zs) = bed();
    assert!(matches!(
        through_z(&pts, &zs[..4], 3, false),
        Err(BuildError::Invalid(_))
    ));
    assert!(matches!(
        through_tangents_z(&pts, &zs[..4], 3, Some(Vec2::new(1.0, 0.0)), None),
        Err(BuildError::Invalid(_))
    ));
    assert!(matches!(
        by_control_z(3, &pts, &[None; 4], None, false),
        Err(BuildError::Invalid(_))
    ));
}
