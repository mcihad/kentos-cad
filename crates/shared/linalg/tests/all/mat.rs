//! The small matrices against the independent reference in `fixtures/linalg/v1/mat.json` (each step in exact
//! fractions, rounded to the nearest double, in Python; scripts/fixtures/linalg_cases.py): bit for bit.

use kentos_linalg::mat::{Mat2, Mat3, Mat4, det2, det3};
use kentos_linalg::vec::{Vec2, Vec3};

use crate::cases::{Got, load, numbers, report, same};

fn rows<const N: usize>(m: &[f64]) -> [[f64; N]; N] {
    std::array::from_fn(|r| std::array::from_fn(|c| m[N * r + c]))
}

fn flat<const N: usize>(m: [[f64; N]; N]) -> Vec<f64> {
    m.iter().flatten().copied().collect()
}

fn col16(m: &[f64]) -> Mat4 {
    Mat4(std::array::from_fn(|i| m[i]))
}

fn answer(op: &str, a: &[Vec<f64>]) -> Got {
    match op {
        "det2" => Got::One(det2(a[0][0], a[0][1], a[0][2], a[0][3])),
        "det3" => {
            let m = Mat3(rows(&a[0]));
            assert_eq!(m.det().to_bits(), det3(&m.0).to_bits());
            Got::One(m.det())
        }
        "mat2_apply" => {
            let v = Mat2(rows(&a[0])).apply(Vec2::new(a[1][0], a[1][1]));
            Got::Many(vec![v.x, v.y])
        }
        "mat3_apply" => {
            let v = Mat3(rows(&a[0])).apply(Vec3::new(a[1][0], a[1][1], a[1][2]));
            Got::Many(vec![v.x, v.y, v.z])
        }
        "mat2_mul" => Got::Many(flat(Mat2(rows(&a[0])).mul(&Mat2(rows(&a[1]))).0)),
        "mat3_mul" => Got::Many(flat(Mat3(rows(&a[0])).mul(&Mat3(rows(&a[1]))).0)),
        "mat4_mul" => Got::Many(col16(&a[0]).mul(&col16(&a[1])).0.to_vec()),
        "mat4_apply" => Got::Many(
            col16(&a[0])
                .apply(Vec3::new(a[1][0], a[1][1], a[1][2]))
                .to_vec(),
        ),
        other => panic!("unknown operation {other}"),
    }
}

#[test]
fn every_case_is_the_reference_s_double() {
    let file = load("mat");
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() > 1000, "{} cases", cases.len());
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

/// The 4×4 product is the copy's it replaced (the 3D camera's `M4`, an iterator's sum over k), bit for bit: the sum
/// starts at −0, which leaves its first term as it is, so the written chain is the same double, zeros' signs included.
#[test]
fn the_product_is_the_sum_over_k() {
    let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        match seed >> 61 {
            0 => 0.0,
            1 => -0.0,
            _ => ((seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 1e3,
        }
    };
    for _ in 0..2000 {
        let (a, b) = (
            Mat4(std::array::from_fn(|_| next())),
            Mat4(std::array::from_fn(|_| next())),
        );
        let summed: [f64; 16] = std::array::from_fn(|i| {
            let (r, c) = (i % 4, i / 4);
            (0..4).map(|k| a.at(r, k) * b.at(k, c)).sum()
        });
        assert_eq!(
            a.mul(&b).0.map(f64::to_bits),
            summed.map(f64::to_bits),
            "{a:?} {b:?}"
        );
    }
}

#[test]
fn rows_go_in_column_by_column() {
    let m = Mat4::from_rows([
        [1.0, 2.0, 3.0, 4.0],
        [5.0, 6.0, 7.0, 8.0],
        [9.0, 10.0, 11.0, 12.0],
        [13.0, 14.0, 15.0, 16.0],
    ]);
    assert_eq!(m.at(0, 3), 4.0);
    assert_eq!(m.at(3, 0), 13.0);
    assert_eq!(m.0[1], 5.0);
    assert_eq!(Mat4::IDENTITY.mul(&m), m);
    // Each row's first column plus its last: (1, 5, 9, 13) + (4, 8, 12, 16).
    assert_eq!(m.apply(Vec3::new(1.0, 0.0, 0.0)), [5.0, 13.0, 21.0, 29.0]);
}
