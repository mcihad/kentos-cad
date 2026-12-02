//! Reading the shared cases (`fixtures/linalg/v1/*.json`, scripts/fixtures/linalg_cases.py): numbers as IEEE 754 bits
//! in hexadecimal, an answer compared bit for bit; a NaN as a NaN, its sign and payload being the processor's.

use serde_json::Value;

pub fn number(v: &Value) -> f64 {
    f64::from_bits(u64::from_str_radix(v.as_str().expect("hex text"), 16).expect("hex bits"))
}

pub fn numbers(v: &Value) -> Vec<f64> {
    v.as_array().expect("numbers").iter().map(number).collect()
}

/// A file's document, its format and version checked.
pub fn load(name: &str) -> Value {
    let path = format!(
        "{}/../../../fixtures/linalg/v1/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture file"))
        .expect("fixture JSON");
    assert_eq!(file["format"], format!("kentos.linalg-{name}"));
    assert_eq!(file["version"], 1);
    file
}

/// What a case's answer is: a number, numbers, or none (no direction, no inverse).
#[derive(Debug)]
pub enum Got {
    One(f64),
    Many(Vec<f64>),
    None,
}

pub fn same(got: &Got, want: &Value) -> bool {
    let one = |g: f64, w: &Value| match w.as_str() {
        Some("nan") => g.is_nan(),
        _ => g.to_bits() == number(w).to_bits(),
    };
    match (got, want) {
        (Got::None, Value::Null) => true,
        (Got::One(g), w) if w.is_string() => one(*g, w),
        (Got::Many(g), Value::Array(w)) => {
            g.len() == w.len() && g.iter().zip(w).all(|(g, w)| one(*g, w))
        }
        _ => false,
    }
}

/// Fails with the first differing cases.
pub fn report(failures: &[String], total: usize) {
    assert!(
        failures.is_empty(),
        "{} of {total} case(s) differ:\n{}",
        failures.len(),
        failures[..failures.len().min(20)].join("\n")
    );
}
