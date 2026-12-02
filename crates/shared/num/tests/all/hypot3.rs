//! `hypot3` against the independent reference in `fixtures/numeric/v1/hypot3.json` (exact fractions in Python,
//! scripts/fixtures/numeric_hypot3.py; not KentOS code): bit for bit, without a tolerance.

use kentos_num::{hypot, hypot3};
use serde_json::Value;

fn bits(v: &Value) -> f64 {
    f64::from_bits(u64::from_str_radix(v.as_str().expect("hex text"), 16).expect("hex bits"))
}

#[test]
fn every_case_is_the_nearest_double() {
    let path = format!(
        "{}/../../../fixtures/numeric/v1/hypot3.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture file"))
        .expect("fixture JSON");
    assert_eq!(file["format"], "kentos.numeric-hypot3");
    assert_eq!(file["version"], 1);
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() > 6000, "{} cases", cases.len());
    let mut failures = Vec::new();
    for c in cases {
        let (x, y, z, want) = (bits(&c[1]), bits(&c[2]), bits(&c[3]), bits(&c[4]));
        // Every order and any signs: the length does not know them.
        let orders = [
            hypot3(x, y, z),
            hypot3(x, z, y),
            hypot3(-y, x, z),
            hypot3(y, -z, x),
            hypot3(z, x, -y),
            hypot3(-z, -y, -x),
        ];
        for got in orders {
            if got.to_bits() != want.to_bits() {
                failures.push(format!(
                    "{} hypot3({x:e}, {y:e}, {z:e}) = {got:e} ≠ {want:e}",
                    c[0]
                ));
                break;
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} case(s) differ:\n{}",
        failures.len(),
        cases.len(),
        failures[..failures.len().min(20)].join("\n")
    );
}

/// The plane's cases with a third side zero: `hypot3` is `hypot` there, bit for bit.
#[test]
fn the_plane_s_cases_with_a_zero_third_side() {
    let path = format!(
        "{}/../../../fixtures/numeric/v1/hypot.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture file"))
        .expect("fixture JSON");
    for c in file["cases"].as_array().expect("cases") {
        let (x, y, want) = (bits(&c[1]), bits(&c[2]), bits(&c[3]));
        assert_eq!(hypot3(x, 0.0, y).to_bits(), want.to_bits(), "{x:e} {y:e}");
        assert_eq!(hypot3(-0.0, y, x).to_bits(), hypot(x, y).to_bits());
    }
}

/// Time per call, in a release build: `cargo test -p kentos-num --release -- --ignored --nocapture timing`. Four
/// million triples, half at drawing size, half differences of map coordinates with elevations.
#[test]
#[ignore]
fn timing() {
    let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut unit = move || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let n = 4_000_000;
    let triples: Vec<[f64; 3]> = (0..n)
        .map(|i| {
            if i % 2 == 0 {
                [
                    unit() * 2000.0 - 1000.0,
                    unit() * 2000.0 - 1000.0,
                    unit() * 200.0 - 100.0,
                ]
            } else {
                let mm = |v: f64| (v * 1000.0).round() / 1000.0;
                [
                    mm(486_512.34 + unit() * 1e3) - mm(486_512.34 + unit() * 1e3),
                    mm(4_420_187.52 + unit() * 1e3) - mm(4_420_187.52 + unit() * 1e3),
                    mm(800.0 + unit() * 800.0) - mm(800.0 + unit() * 800.0),
                ]
            }
        })
        .collect();
    for (name, f) in [
        ("hypot3", hypot3 as fn(f64, f64, f64) -> f64),
        ("hypot(x, y), for the plane", |x, y, _| hypot(x, y)),
        ("hypot(hypot(x, y), z)", |x, y, z| hypot(hypot(x, y), z)),
        ("sqrt(x² + y² + z²)", |x: f64, y: f64, z: f64| {
            (x * x + y * y + z * z).sqrt()
        }),
    ] {
        let start = std::time::Instant::now();
        let mut sum = 0.0;
        for t in &triples {
            sum += f(
                std::hint::black_box(t[0]),
                std::hint::black_box(t[1]),
                std::hint::black_box(t[2]),
            );
        }
        let ns = start.elapsed().as_nanos() as f64 / n as f64;
        println!("{name}: {ns:.2} ns ({sum:e})");
    }
}
