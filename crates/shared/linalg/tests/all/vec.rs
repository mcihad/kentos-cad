//! `Vec2` and `Vec3` against the independent reference in `fixtures/linalg/v1/vec.json` (each step in exact fractions,
//! rounded to the nearest double, in Python; scripts/fixtures/linalg_cases.py, not KentOS code): bit for bit, without a
//! tolerance.

use kentos_linalg::vec::{self, Vec2, Vec3};
use kentos_num::tol::{self, Tolerance};
use serde_json::Value;

use crate::cases::{Got, load, number, numbers, report, same};

fn tolerance(name: &str) -> Tolerance {
    match name {
        "NO_LENGTH" => tol::NO_LENGTH,
        "SAME_PLACE" => tol::SAME_PLACE,
        "TOUCH" => tol::TOUCH,
        "PARALLEL" => tol::PARALLEL,
        other => panic!("unknown tolerance {other}"),
    }
}

fn value(t: Tolerance) -> f64 {
    match t.measure() {
        tol::Measure::Length => t.metres(),
        tol::Measure::Ratio => t.ratio_value(),
        tol::Measure::Angle => t.radians(),
    }
}

fn two(v: Vec2) -> Got {
    Got::Many(vec![v.x, v.y])
}

fn three(v: Vec3) -> Got {
    Got::Many(vec![v.x, v.y, v.z])
}

/// The plane's answers. The free functions and the operators are asked too: each must be the method's double.
fn plane(op: &str, a: Vec2, b: Option<Vec2>, s: &Value) -> Got {
    let b = || b.expect("second vector");
    match op {
        "add" => {
            assert!(same_bits2(vec::add(a, b()), a + b()));
            two(a + b())
        }
        "sub" => {
            let d = a - b();
            assert!(same_bits2(vec::sub(a, b()), d));
            two(d)
        }
        "neg" => two(-a),
        "scale" => {
            let k = number(s);
            assert!(same_bits2(a * k, a.scale(k)));
            two(a.scale(k))
        }
        "dot" => {
            assert_eq!(vec::dot(a, b()).to_bits(), a.dot(b()).to_bits());
            Got::One(a.dot(b()))
        }
        "cross" => {
            assert_eq!(vec::cross(a, b()).to_bits(), a.cross(b()).to_bits());
            Got::One(a.cross(b()))
        }
        "perp" => two(a.perp()),
        "lerp" => two(a.lerp(b(), number(s))),
        "len" => Got::One(a.len()),
        "len2" => Got::One(a.len2()),
        "dist" => {
            let d = a.dist(b());
            assert_eq!(vec::dist(a, b()).to_bits(), d.to_bits());
            assert_eq!(vec::dist_xy(a, b()).to_bits(), d.to_bits());
            Got::One(d)
        }
        "dist2" => Got::One(a.dist2(b())),
        "unit" => match a.try_unit(tolerance(s.as_str().expect("tolerance name"))) {
            Some(u) => two(u),
            None => Got::None,
        },
        other => panic!("unknown operation {other}"),
    }
}

fn space(op: &str, a: Vec3, b: Option<Vec3>, s: &Value) -> Got {
    let b = || b.expect("second vector");
    match op {
        "add" => three(a + b()),
        "sub" => three(a - b()),
        "neg" => three(-a),
        "scale" => {
            let k = number(s);
            assert!(same_bits3(a * k, a.scale(k)));
            three(a.scale(k))
        }
        "dot" => Got::One(a.dot(b())),
        "cross" => three(a.cross(b())),
        "lerp" => three(a.lerp(b(), number(s))),
        "len" => Got::One(a.len()),
        "len2" => Got::One(a.len2()),
        "dist" => Got::One(a.dist(b())),
        "dist2" => Got::One(a.dist2(b())),
        "unit" => match a.try_unit(tolerance(s.as_str().expect("tolerance name"))) {
            Some(u) => three(u),
            None => Got::None,
        },
        other => panic!("unknown operation {other}"),
    }
}

fn same_bits2(a: Vec2, b: Vec2) -> bool {
    let eq = |x: f64, y: f64| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan());
    eq(a.x, b.x) && eq(a.y, b.y)
}

fn same_bits3(a: Vec3, b: Vec3) -> bool {
    same_bits2(a.xy(), b.xy()) && (a.z.to_bits() == b.z.to_bits() || (a.z.is_nan() && b.z.is_nan()))
}

#[test]
fn every_case_is_the_reference_s_double() {
    let file = load("vec");
    // The named tolerances are the numeric base's own: a changed value changes the cases.
    for (name, bits) in file["tolerances"].as_object().expect("tolerances") {
        assert_eq!(
            value(tolerance(name)).to_bits(),
            number(bits).to_bits(),
            "{name}"
        );
    }
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() > 5000, "{} cases", cases.len());
    let mut failures = Vec::new();
    for c in cases {
        let (op, a, s, want) = (
            c[1].as_str().expect("operation"),
            numbers(&c[2]),
            &c[4],
            &c[5],
        );
        let b = (!c[3].is_null()).then(|| numbers(&c[3]));
        let got = match a.len() {
            2 => plane(
                op,
                Vec2::new(a[0], a[1]),
                b.as_ref().map(|b| Vec2::new(b[0], b[1])),
                s,
            ),
            3 => space(
                op,
                Vec3::new(a[0], a[1], a[2]),
                b.as_ref().map(|b| Vec3::new(b[0], b[1], b[2])),
                s,
            ),
            n => panic!("a vector of {n}"),
        };
        if !same(&got, want) {
            failures.push(format!("{} {op} {a:?} {b:?} {s}: {got:?} ≠ {want}", c[0]));
        }
    }
    report(&failures, cases.len());
}
