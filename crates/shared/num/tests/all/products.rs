//! `diff_of_products` against the independent reference in `fixtures/numeric/v1/products.json` (exact fractions in
//! Python, scripts/fixtures/numeric_products.py; not KentOS code): bit for bit, without a tolerance.

use kentos_num::diff_of_products;
use serde_json::Value;

fn bits(v: &Value) -> f64 {
    f64::from_bits(u64::from_str_radix(v.as_str().expect("hex text"), 16).expect("hex bits"))
}

fn same(got: f64, want: f64) -> bool {
    got.to_bits() == want.to_bits() || (got.is_nan() && want.is_nan())
}

#[test]
fn every_case_is_the_nearest_double() {
    let path = format!(
        "{}/../../../fixtures/numeric/v1/products.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture file"))
        .expect("fixture JSON");
    assert_eq!(file["format"], "kentos.numeric-products");
    assert_eq!(file["version"], 1);
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() > 10_000, "{} cases", cases.len());
    let mut failures = Vec::new();
    for c in cases {
        let (a, b, x, y, want) = (
            bits(&c[1]),
            bits(&c[2]),
            bits(&c[3]),
            bits(&c[4]),
            bits(&c[5]),
        );
        // Each product's order does not change it; the other order of the two products negates it (a zero's sign
        // aside: an exact zero difference is +0 both ways).
        let checks = [
            (diff_of_products(a, b, x, y), want, true),
            (diff_of_products(b, a, y, x), want, true),
            (diff_of_products(x, y, a, b), -want, false),
        ];
        for (got, expected, zero_sign) in checks {
            if !(same(got, expected) || (!zero_sign && got == 0.0 && expected == 0.0)) {
                failures.push(format!(
                    "{} diff_of_products({a:e}, {b:e}, {x:e}, {y:e}): {got:e} ≠ {expected:e}",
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

/// Time per call, in a release build: `cargo test -p kentos-num --release -- --ignored --nocapture timing`. Four
/// million cases, half at drawing size, half cross products of nearly parallel rows of map coordinates.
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
    let cases: Vec<[f64; 4]> = (0..n)
        .map(|i| {
            if i % 2 == 0 {
                [(); 4].map(|_| unit() * 2000.0 - 1000.0)
            } else {
                let (x, y, k) = (
                    486_512.34 + unit() * 1e3,
                    4_420_187.52 + unit() * 1e3,
                    1.0 + unit(),
                );
                [x, y * k + unit() * 1e-3, y, x * k]
            }
        })
        .collect();
    for (name, f) in [
        (
            "diff_of_products",
            diff_of_products as fn(f64, f64, f64, f64) -> f64,
        ),
        ("a·b − c·d", |a: f64, b: f64, c: f64, d: f64| {
            a * b - c * d
        }),
    ] {
        let start = std::time::Instant::now();
        let mut sum = 0.0;
        for t in &cases {
            sum += f(
                std::hint::black_box(t[0]),
                std::hint::black_box(t[1]),
                std::hint::black_box(t[2]),
                std::hint::black_box(t[3]),
            );
        }
        let ns = start.elapsed().as_nanos() as f64 / n as f64;
        println!("{name}: {ns:.2} ns ({sum:e})");
    }
}
