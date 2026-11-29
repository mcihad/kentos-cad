//! wall_join.rs's tests (kept beside it so the file stays under the size limit; plan/bakim.md BK-40).

use super::*;
use crate::geom::wall::{Component, Justify};

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

fn plain(width: f64) -> Spec {
    Spec {
        width,
        justify: Justify::Center,
        ..Spec::default()
    }
}

fn near(a: Vec2, b: Vec2) -> bool {
    dist(a, b) < 1e-9
}

#[test]
fn a_corner_is_mitred_and_has_no_caps() {
    let s = plain(0.2);
    let a = [v(0.0, 0.0), v(4.0, 0.0)];
    let b = [v(4.0, 0.0), v(4.0, 3.0)];
    let walls = [
        WallIn {
            pts: &a,
            bulges: None,
            spec: &s,
        },
        WallIn {
            pts: &b,
            bulges: None,
            spec: &s,
        },
    ];
    let got = solve(&walls, None);
    assert_eq!(got.joints.len(), 1);
    assert_eq!(got.joints[0].kind, JointKind::Corner);
    let da = got.drawn[0].as_ref().unwrap();
    // The left face (north) ends at the inner corner, the right face (south) at the outer one.
    assert!(near(*da.lines[0][0].line.pts.last().unwrap(), v(3.9, 0.1)));
    assert!(near(*da.lines[1][0].line.pts.last().unwrap(), v(4.1, -0.1)));
    assert_eq!(da.caps.len(), 1, "only the free end");
}

#[test]
fn a_wall_tees_into_another_and_breaks_its_near_face() {
    let s = plain(0.2);
    let host = [v(0.0, 0.0), v(6.0, 0.0)];
    let joiner = [v(3.0, 4.0), v(3.0, 0.0)];
    let walls = [
        WallIn {
            pts: &host,
            bulges: None,
            spec: &s,
        },
        WallIn {
            pts: &joiner,
            bulges: None,
            spec: &s,
        },
    ];
    let got = solve(&walls, None);
    assert_eq!(got.joints[0].kind, JointKind::Tee);
    let h = got.drawn[0].as_ref().unwrap();
    // The north face in two, around the joining wall.
    assert_eq!(h.lines[0].len(), 2);
    assert!(near(*h.lines[0][0].line.pts.last().unwrap(), v(2.9, 0.1)));
    assert!(near(h.lines[0][1].line.pts[0], v(3.1, 0.1)));
    assert_eq!(h.lines[1].len(), 1);
    let j = got.drawn[1].as_ref().unwrap();
    assert!(near(*j.lines[0][0].line.pts.last().unwrap(), v(3.1, 0.1)));
    assert_eq!(j.caps.len(), 1);
}

#[test]
fn a_stronger_core_passes_a_weaker_finish() {
    let c = |t: Option<f64>, p: u8| Component {
        thickness: t,
        priority: Some(p),
        ..Component::default()
    };
    let s = Spec {
        width: 0.2,
        components: vec![c(Some(0.02), 5), c(None, 1), c(Some(0.02), 5)],
        ..Spec::default()
    };
    let host = [v(0.0, 0.0), v(6.0, 0.0)];
    let joiner = [v(3.0, 4.0), v(3.0, 0.0)];
    let walls = [
        WallIn {
            pts: &host,
            bulges: None,
            spec: &s,
        },
        WallIn {
            pts: &joiner,
            bulges: None,
            spec: &s,
        },
    ];
    let got = solve(&walls, None);
    let j = got.drawn[1].as_ref().unwrap();
    // The core's lines reach the host's core (y = 0.08), the finish's faces stop at its face (y = 0.1).
    assert!((j.lines[0][0].line.pts.last().unwrap().y - 0.1).abs() < 1e-9);
    assert!((j.lines[1][0].line.pts.last().unwrap().y - 0.08).abs() < 1e-9);
    let h = got.drawn[0].as_ref().unwrap();
    // The host's finish line meets the joining core and is broken under it: the cores merge.
    assert_eq!(h.lines[1].len(), 2);
    assert_eq!(h.lines[2].len(), 1);
    // The host's finish band is cut where the joining core passes it.
    assert_eq!(h.bands[0].len(), 2);
}

#[test]
fn crossing_walls_interrupt_the_weaker() {
    let s = plain(0.2);
    let a = [v(0.0, 0.0), v(6.0, 0.0)];
    let b = [v(3.0, -3.0), v(3.0, 3.0)];
    let walls = [
        WallIn {
            pts: &a,
            bulges: None,
            spec: &s,
        },
        WallIn {
            pts: &b,
            bulges: None,
            spec: &s,
        },
    ];
    let got = solve(&walls, None);
    assert_eq!(got.joints[0].kind, JointKind::Cross);
    // The first is the host by order: its faces are broken, the other's stop at them.
    let host = got.drawn[0].as_ref().unwrap();
    assert_eq!((host.lines[0].len(), host.lines[1].len()), (2, 2));
    let crosser = got.drawn[1].as_ref().unwrap();
    assert_eq!((crosser.lines[0].len(), crosser.lines[1].len()), (2, 2));
}

#[test]
fn an_acute_corner_is_said_with_its_fix() {
    let s = plain(0.2);
    let a = [v(0.0, 0.0), v(4.0, 0.0)];
    let b = [v(4.0, 0.0), v(0.0, 0.5)];
    let walls = [
        WallIn {
            pts: &a,
            bulges: None,
            spec: &s,
        },
        WallIn {
            pts: &b,
            bulges: None,
            spec: &s,
        },
    ];
    let got = solve(&walls, None);
    assert!(got.joints.is_empty());
    assert_eq!(got.issues[0].code, IssueCode::Acute);
    assert_eq!(got.issues[0].fix.unwrap().mode, JoinMode::Butt);
}
