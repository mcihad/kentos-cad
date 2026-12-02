//! A design vehicle's swept path (src/swept.rs, docs/adr/0915): a straight drive, the circle's steady state
//! √(R² − L²) (and √(R² − L₁² − L₂²) with a trailer on the rear axle), the tractrix after a right-angle corner in closed
//! form, the clearance to a curb, and the refusals.

use kentos_road::swept::{self, SweptError, Trailer, Vehicle};

fn car(wheelbase: f64) -> Vehicle {
    Vehicle {
        wheelbase,
        front: 1.0,
        rear: 1.5,
        width: 2.5,
        trailer: None,
    }
}

fn circle(r: f64, turns: f64, n: usize) -> Vec<[f64; 2]> {
    let m = (n as f64 * turns) as usize;
    (0..=m)
        .map(|k| {
            let a = std::f64::consts::TAU * k as f64 / n as f64;
            [r * kentos_num::sin(a), r - r * kentos_num::cos(a)]
        })
        .collect()
}

#[test]
fn a_straight_drive_keeps_the_rear_on_the_path() {
    let s = swept::drive(&car(6.0), &[[0.0, 0.0], [50.0, 0.0]], 0.5).expect("drives");
    assert!(s.offtracking < 1e-12, "{}", s.offtracking);
    let last = s.samples.last().expect("samples");
    assert!(
        (last.rear[0] - 44.0).abs() < 1e-9 && last.rear[1].abs() < 1e-12,
        "{last:?}"
    );
    assert!((last.distance - 50.0).abs() < 1e-12);
    // The body: 1 m ahead of the front axle, 1.5 m behind the rear, 2.5 m wide.
    assert_eq!(
        last.bodies[0],
        [[51.0, 1.25], [51.0, -1.25], [42.5, -1.25], [42.5, 1.25]]
    );
}

#[test]
fn on_a_circle_the_rear_settles_inside() {
    // Front on R = 20 for three turns: the rear's radius tends to √(R² − L²).
    let s = swept::drive(&car(6.0), &circle(20.0, 3.0, 7200), 0.05).expect("drives");
    let last = s.samples.last().expect("samples");
    let r = kentos_num::hypot(last.rear[0], last.rear[1] - 20.0);
    assert!((r - (400.0_f64 - 36.0).sqrt()).abs() < 1e-3, "{r}");
    assert!(
        (s.offtracking - (20.0 - 364.0_f64.sqrt())).abs() < 1e-3,
        "{}",
        s.offtracking
    );
    let t = Vehicle {
        trailer: Some(Trailer {
            kingpin: 0.0,
            wheelbase: 8.0,
            front: 1.0,
            rear: 1.0,
            width: 2.5,
        }),
        ..car(6.0)
    };
    let s = swept::drive(&t, &circle(20.0, 4.0, 7200), 0.05).expect("drives");
    let last = s.samples.last().expect("samples");
    let ta = last.trailer.expect("a trailer");
    let rt = kentos_num::hypot(ta[0], ta[1] - 20.0);
    assert!((rt - (400.0_f64 - 36.0 - 64.0).sqrt()).abs() < 2e-3, "{rt}");
    assert_eq!(last.bodies.len(), 2);
}

#[test]
fn after_a_right_angle_the_rear_draws_a_tractrix() {
    // Up the y axis to the origin, then east: at the corner the bar is at 90° to the new heading, so after s metres
    // tan(φ/2) = e^(−s/L) and the rear is the front less L (cos φ, sin φ).
    let l = 6.0;
    let s = swept::drive(&car(l), &[[0.0, -10.0], [0.0, 0.0], [5.0, 0.0]], 0.1).expect("drives");
    let last = s.samples.last().expect("samples");
    let phi = 2.0 * kentos_num::atan(kentos_num::exp(-5.0_f64 / l));
    let want = [5.0 - l * kentos_num::cos(phi), -l * kentos_num::sin(phi)];
    assert!(
        (last.rear[0] - want[0]).abs() < 1e-9 && (last.rear[1] - want[1]).abs() < 1e-9,
        "{:?} {want:?}",
        last.rear
    );
}

#[test]
fn the_clearance_to_a_curb() {
    let s = swept::drive(&car(6.0), &[[0.0, 0.0], [30.0, 0.0]], 0.5).expect("drives");
    let d = swept::clearance(&s, &[vec![[-20.0, 3.0], [40.0, 3.0]]])
        .expect("a clearance")
        .distance;
    assert!((d - 1.75).abs() < 1e-12, "{d}");
    let d = swept::clearance(&s, &[vec![[10.0, -5.0], [10.0, 5.0]]])
        .expect("a clearance")
        .distance;
    assert_eq!(d, 0.0);
    // A curb post inside the body meets it.
    let d = swept::clearance(&s, &[vec![[20.0, 0.1], [20.0, 0.2]]])
        .expect("a clearance")
        .distance;
    assert_eq!(d, 0.0);
}

#[test]
fn the_refusals() {
    assert_eq!(
        swept::drive(&car(0.0), &[[0.0, 0.0], [1.0, 0.0]], 0.5).err(),
        Some(SweptError::Vehicle)
    );
    assert_eq!(
        swept::drive(
            &Vehicle {
                rear: -1.0,
                ..car(6.0)
            },
            &[[0.0, 0.0], [1.0, 0.0]],
            0.5
        )
        .err(),
        Some(SweptError::Vehicle)
    );
    assert_eq!(
        swept::drive(&car(6.0), &[[0.0, 0.0], [0.0, 0.0]], 0.5).err(),
        Some(SweptError::Path)
    );
    assert_eq!(
        swept::drive(&car(6.0), &[[0.0, 0.0], [1.0, 0.0]], 0.0).err(),
        Some(SweptError::Path)
    );
}

/// Every number of a drive is a number: no axle, kingpin or body corner is NaN.
fn all_finite(s: &swept::Swept) -> bool {
    s.samples.iter().all(|x| {
        x.front
            .iter()
            .chain(&x.rear)
            .chain(x.trailer.iter().flatten())
            .all(|v| v.is_finite())
            && x.bodies.iter().flatten().flatten().all(|v| v.is_finite())
    })
}

/// A wheelbase the path's coordinates do not tell apart (docs/adr/9406 §5.2). At 4.4·10⁶ m a double's step is
/// 9.3·10⁻¹⁰ m, so a 10⁻¹³ m bar puts both axles on one place and the heading between them has no direction: the
/// drive is refused, not answered with NaN corners. At the origin the same bar is under `NO_LENGTH`, no length
/// either. A trailer's bar the same; a real vehicle there drives.
#[test]
fn a_wheelbase_under_the_coordinates_step_is_refused() {
    let unresolved = Some(SweptError::Unresolved);
    let path = [[500_000.0, 4_400_000.0], [500_010.0, 4_400_000.0]];
    assert_eq!(swept::drive(&car(1e-13), &path, 1.0).err(), unresolved);
    let origin = [[0.0, 0.0], [10.0, 0.0]];
    assert_eq!(swept::drive(&car(1e-13), &origin, 1.0).err(), unresolved);
    let tiny_trailer = Vehicle {
        trailer: Some(Trailer {
            kingpin: 0.5,
            wheelbase: 1e-13,
            front: 1.0,
            rear: 1.0,
            width: 2.5,
        }),
        ..car(6.0)
    };
    assert_eq!(swept::drive(&tiny_trailer, &path, 1.0).err(), unresolved);
    let s = swept::drive(&car(6.0), &path, 1.0).expect("drives");
    assert!(all_finite(&s));
    assert_eq!(
        SweptError::Unresolved.to_string(),
        "aracın dingil aralığı yolun koordinatlarında ayırt edilemeyecek kadar küçük: iki dingil aynı yere düşüyor"
    );
}

#[test]
fn arcs_as_places() {
    // A quarter circle of radius 10 at step 1: ⌈15.7⌉ = 16 pieces, ends on it.
    let p = swept::arc_places([0.0, 0.0], 10.0, 0.0, std::f64::consts::FRAC_PI_2, 1.0);
    assert_eq!(p.len(), 17);
    assert!((p[16][0]).abs() < 1e-12 && (p[16][1] - 10.0).abs() < 1e-12);
    // A bulge of tan(π/8) from (10,0) to (0,10) is the same quarter, counter-clockwise round the origin.
    let q = swept::bulge_places(
        [10.0, 0.0],
        [0.0, 10.0],
        kentos_num::tan(std::f64::consts::PI / 8.0),
        1.0,
    );
    assert_eq!(q.len(), 17);
    for (a, b) in p.iter().zip(&q) {
        assert!(
            (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9,
            "{a:?} {b:?}"
        );
    }
    // A negative bulge goes clockwise: its middle is off the far side.
    let r = swept::bulge_places(
        [10.0, 0.0],
        [0.0, 10.0],
        -kentos_num::tan(std::f64::consts::PI / 8.0),
        1.0,
    );
    let mid = r[8];
    assert!(
        kentos_num::hypot(mid[0] - 10.0, mid[1] - 10.0) - 10.0 < 1e-9,
        "{mid:?}"
    );
}

#[test]
fn a_curb_on_the_line_of_a_body_edge_but_beyond_it_is_apart() {
    // The car's left edge is on y = 1.25 and ends at x = 1.5 at the last sample; a curb on that line from 40 is 38.5 off.
    let s = swept::drive(&car(6.0), &[[0.0, 0.0], [0.5, 0.0]], 0.5).expect("drives");
    let c = swept::clearance(&s, &[vec![[40.0, 1.25], [50.0, 1.25]]]).expect("a clearance");
    assert!((c.distance - 38.5).abs() < 1e-12, "{c:?}");
}
