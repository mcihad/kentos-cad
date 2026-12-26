//! The natural order (`text::natural`) against the independent reference in `fixtures/natural-order/v1/cases.json`
//! (`scripts/fixtures/natural_order_cases.py`, no KentOS code): every case's order exactly.

use kentos_geometry_core::text::natural::natural_order;
use serde_json::{Value, json};

#[test]
fn names_sort_in_the_natural_order() {
    let path = format!(
        "{}/../../../fixtures/natural-order/v1/cases.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture file"))
        .expect("fixture JSON");
    assert_eq!(file["format"], "kentos.natural-order-cases");
    assert_eq!(file["version"], 1);
    let cases = file["natural"].as_array().expect("cases");
    assert!(cases.len() >= 15, "{} cases", cases.len());
    for c in cases {
        let names: Vec<String> = serde_json::from_value(c["names"].clone()).expect("names");
        assert_eq!(json!(natural_order(&names)), c["expected"], "{}", c["name"]);
    }
}
