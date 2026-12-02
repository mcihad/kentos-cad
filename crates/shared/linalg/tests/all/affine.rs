//! The affine maps against the independent reference in `fixtures/linalg/v1/affine.json` (each step in exact
//! fractions, rounded to the nearest double, in Python; sines and cosines from mpmath at 320 bits, rounded once;
//! scripts/fixtures/linalg_cases.py): bit for bit.

use kentos_linalg::affine::{self, Affine2, Affine3};
use kentos_linalg::vec::{Vec2, Vec3};

use crate::cases::{Got, load, numbers, report, same};

fn six(m: &[f64]) -> Affine2 {
    std::array::from_fn(|i| m[i])
}

fn twelve(m: &[f64]) -> Affine3 {
    Affine3(std::array::from_fn(|i| m[i]))
}

fn two(v: Vec2) -> Got {
    Got::Many(vec![v.x, v.y])
}

fn three(v: Vec3) -> Got {
    Got::Many(vec![v.x, v.y, v.z])
}

fn answer(op: &str, a: &[Vec<f64>]) -> Got {
    let p2 = |v: &[f64]| Vec2::new(v[0], v[1]);
    let p3 = |v: &[f64]| Vec3::new(v[0], v[1], v[2]);
    match op {
        "compose" => Got::Many(affine::compose(&six(&a[0]), &six(&a[1])).to_vec()),
        "apply" => two(affine::apply(&six(&a[0]), p2(&a[1]))),
        "apply_linear" => two(affine::apply_linear(&six(&a[0]), p2(&a[1]))),
        "determinant" => Got::One(affine::determinant(&six(&a[0]))),
        "rotation" => Got::Many(affine::rotation(a[0][0], p2(&a[1])).to_vec()),
        "scaling" => Got::Many(affine::scaling(a[0][0], p2(&a[1])).to_vec()),
        "mirror" => Got::Many(affine::mirror(p2(&a[0]), p2(&a[1])).to_vec()),
        "from_raster" => {
            let m = affine::from_raster(six(&a[0]));
            let back = affine::to_raster(&m);
            assert_eq!(back.map(f64::to_bits), six(&a[0]).map(f64::to_bits));
            Got::Many(m.to_vec())
        }
        "affine3_apply" => three(twelve(&a[0]).apply(p3(&a[1]))),
        "affine3_then" => Got::Many(twelve(&a[0]).then(&twelve(&a[1])).0.to_vec()),
        "affine3_determinant" => Got::One(twelve(&a[0]).determinant()),
        "affine3_inverse" => match twelve(&a[0]).inverse() {
            Some(m) => Got::Many(m.0.to_vec()),
            None => Got::None,
        },
        "rotation_zyx" => {
            let m = affine::rotation_zyx(a[0][0], a[0][1], a[0][2]);
            Got::Many(m.0.iter().flatten().copied().collect())
        }
        other => panic!("unknown operation {other}"),
    }
}

#[test]
fn every_case_is_the_reference_s_double() {
    let file = load("affine");
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() > 2000, "{} cases", cases.len());
    let mut failures = Vec::new();
    for c in cases {
        let op = c[1].as_str().expect("operation");
        let args: Vec<Vec<f64>> = c[2]
            .as_array()
            .expect("inputs")
            .iter()
            .map(numbers)
            .collect();
        let got = answer(op, &args);
        if !same(&got, &c[3]) {
            failures.push(format!("{} {op} {args:?}: {got:?} ≠ {}", c[0], c[3]));
        }
    }
    report(&failures, cases.len());
}
