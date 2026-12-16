//! A zoning plan's blocks (docs/adr/9255 §3–§5) against the independent reference in
//! `fixtures/plan-blocks/v1/cases.json` (`scripts/fixtures/plan_block_cases.py`, written from the ADR with each
//! block's sides said by hand; no KentOS code), through the op table.

use kentos_geometry_core::api::run_named;
use serde_json::{Value, json};

/// Within a micrometre, the overlay's own tolerance.
const CLOSE: f64 = 1e-6;

fn cases() -> Value {
    let path = format!(
        "{}/../../../fixtures/plan-blocks/v1/cases.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(path).expect("the cases")).expect("JSON")
}

/// A ring's vertices and the bulges after them.
fn ring(r: &Value) -> Vec<(f64, f64, f64)> {
    r["pts"]
        .as_array()
        .expect("pts")
        .iter()
        .enumerate()
        .map(|(i, p)| {
            (
                p["x"].as_f64().expect("x"),
                p["y"].as_f64().expect("y"),
                r["bulges"][i].as_f64().unwrap_or(0.0),
            )
        })
        .collect()
}

fn same_ring(got: &Value, want: &Value, what: &str) {
    let (g, w) = (ring(got), ring(want));
    assert_eq!(g.len(), w.len(), "{what}: {got}\n≠ {want}");
    for (i, (a, b)) in g.iter().zip(&w).enumerate() {
        assert!(
            (a.0 - b.0).abs() <= CLOSE && (a.1 - b.1).abs() <= CLOSE && (a.2 - b.2).abs() <= CLOSE,
            "{what}, {i}. köşe: {a:?} ≠ {b:?}\n{got}\n≠ {want}"
        );
    }
}

fn same_area(got: &Value, want: &Value, what: &str) {
    same_ring(&got["outer"], &want["outer"], what);
    let (g, w) = (
        got["holes"].as_array().expect("holes"),
        want["holes"].as_array().expect("holes"),
    );
    assert_eq!(g.len(), w.len(), "{what}: delikler\n{got}\n≠ {want}");
    for (i, (a, b)) in g.iter().zip(w).enumerate() {
        same_ring(a, b, &format!("{what}, {i}. delik"));
    }
}

fn blocks(c: &Value) -> Value {
    let args = json!([c["roads"], c["boundary"], c["fixed"], c["cuts"], c["rule"]]);
    serde_json::from_str(&run_named("planBlocks", &args.to_string()).expect("planBlocks"))
        .expect("JSON")
}

#[test]
fn the_roads_leave_the_reference_s_blocks() {
    let cases = cases();
    let cases = cases["cases"].as_array().expect("cases");
    assert!(cases.len() >= 20, "{} cases", cases.len());
    for c in cases {
        let name = c["name"].as_str().expect("name");
        let (got, want) = (blocks(c), &c["want"]);
        let (g, w) = (
            got["blocks"].as_array().expect("blocks"),
            want["blocks"].as_array().expect("blocks"),
        );
        assert_eq!(g.len(), w.len(), "{name}: {got}\n≠ {want}");
        for (i, (a, b)) in g.iter().zip(w).enumerate() {
            same_area(a, b, &format!("{name}, {i}. ada"));
        }
        let (g, w) = (
            got["outline"].as_array().expect("outline"),
            want["outline"].as_array().expect("outline"),
        );
        assert_eq!(g.len(), w.len(), "{name}: dış kenar {got}\n≠ {want}");
        for (i, (a, b)) in g.iter().zip(w).enumerate() {
            same_ring(a, b, &format!("{name}, {i}. dış kenar"));
        }
        assert_eq!(got["crumbs"], want["crumbs"], "{name}: kırıntı");
        assert_eq!(got["corners"], want["corners"], "{name}: köşeler");
    }
}

/// The blocks do not depend on the order or the direction the roads were drawn in.
#[test]
fn the_order_and_the_direction_of_the_roads_change_nothing() {
    for c in cases()["cases"].as_array().expect("cases") {
        let name = c["name"].as_str().expect("name");
        let mut turned = c.clone();
        let roads = turned["roads"].as_array_mut().expect("roads");
        roads.reverse();
        for r in roads {
            let n = r["pts"].as_array().expect("pts").len();
            let closed = r["closed"].as_bool().expect("closed");
            if let Some(b) = r["bulges"].as_array() {
                let edges = if closed { n } else { n - 1 };
                let at = |i: usize| b[i].as_f64().expect("bulge");
                let back: Vec<f64> = (0..n)
                    .map(|k| {
                        if closed {
                            -at((2 * n - 2 - k) % n)
                        } else if k < edges {
                            -at(edges - 1 - k)
                        } else {
                            0.0
                        }
                    })
                    .collect();
                r["bulges"] = json!(back);
            }
            r["pts"].as_array_mut().expect("pts").reverse();
            r["turns"].as_array_mut().expect("turns").reverse();
        }
        let (a, b) = (blocks(c), blocks(&turned));
        let (a, b) = (
            a["blocks"].as_array().expect("blocks").clone(),
            b["blocks"].as_array().expect("blocks").clone(),
        );
        assert_eq!(a.len(), b.len(), "{name}");
        for (i, (x, y)) in a.iter().zip(&b).enumerate() {
            same_area(x, y, &format!("{name}, {i}. ada, yollar ters"));
        }
    }
}
