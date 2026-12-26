//! Dates and times as text (`time`) against fixtures/date-text/v1/cases.json (`scripts/fixtures/date_text_cases.py`: the
//! grammar and the calendar in Python, no KentOS code): values read and moments written. Everything exactly: moments
//! are whole milliseconds.

use kentos_geometry_core::time::{Read, read, write};
use serde_json::Value;

fn fixture() -> Value {
    let path = format!(
        "{}/../../../fixtures/date-text/v1/cases.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("the fixture")).expect("JSON");
    assert_eq!(file["format"], "kentos.date-text-cases");
    assert_eq!(file["version"], 1);
    file
}

fn num(v: &Value) -> f64 {
    match v {
        Value::String(s) if s == "inf" => f64::INFINITY,
        Value::String(s) if s == "-inf" => f64::NEG_INFINITY,
        _ => v.as_f64().expect("a number"),
    }
}

#[test]
fn values_read_as_the_reference_reads_them() {
    let file = fixture();
    let list = file["reads"].as_array().expect("reads");
    assert!(list.len() >= 60);
    for c in list {
        let t = c["text"].as_str().expect("text");
        let want = match &c["expect"] {
            Value::String(s) if s == "empty" => Read::Empty,
            Value::String(s) if s == "unreadable" => Read::Unreadable,
            v => Read::Moment(num(v)),
        };
        assert_eq!(read(t), want, "{t:?}");
    }
}

#[test]
fn moments_are_written_as_the_reference_does() {
    let file = fixture();
    let list = file["writes"].as_array().expect("writes");
    assert!(!list.is_empty());
    for c in list {
        let got = write(num(&c["ms"]), c["dateOnly"].as_bool().expect("dateOnly"));
        assert_eq!(got, c["expect"].as_str().expect("text"), "{c}");
    }
}
