//! A unit's scale takes every Z (docs/adr/9407 decision 27): a project's unit changed, a DXF read from another unit
//! or written in one. The nine kinds in a plane carry their plane's `z`, a spline its points' Zs and a NURBS curve its
//! control and fit points' (decisions 16, 18); each is a height and takes the unit's factor, as a point's, a line's and
//! a path's do. The objects are the `.kcad` example's (`fixtures/kcad/v2/xyz.json`).

use kentos_contracts::units::{Scale, scale_entity};
use kentos_contracts::{DrawingUnit, Entity};
use serde_json::Value;

/// The `.kcad` example's drawing objects.
fn example() -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../fixtures/kcad/v2/xyz.json"
    );
    let text = std::fs::read_to_string(path).expect("the example");
    let doc: Value = serde_json::from_str(&text).expect("JSON");
    doc["entities"].as_array().expect("objects").clone()
}

/// Every Z an object's wire holds, in its order: each `z`, and each of a list beside the places (`zs`, `fitZs`).
fn zs_of(v: &Value, out: &mut Vec<Option<f64>>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                match k.as_str() {
                    "z" => out.push(x.as_f64()),
                    "zs" | "fitZs" => {
                        out.extend(x.as_array().into_iter().flatten().map(Value::as_f64))
                    }
                    _ => zs_of(x, out),
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|x| zs_of(x, out)),
        _ => {}
    }
}

fn zs(e: &Entity) -> Vec<Option<f64>> {
    let mut out = Vec::new();
    zs_of(&serde_json::to_value(e).expect("written"), &mut out);
    out
}

#[test]
fn a_units_scale_takes_every_plane_and_curve_z() {
    // Metres to millimetres: every length and every height a thousand times.
    let s = Scale::to_unit(DrawingUnit::Mm);
    let mut kinds = Vec::new();
    for v in example() {
        let kind = v["kind"].as_str().expect("a kind").to_owned();
        let mut e: Entity = serde_json::from_value(v).expect("an object");
        let before = zs(&e);
        scale_entity(&mut e, s);
        let want: Vec<Option<f64>> = before.iter().map(|z| z.map(|z| s.apply(z))).collect();
        assert_eq!(zs(&e), want, "{kind}");
        if before.iter().any(Option::is_some) {
            kinds.push(kind);
        }
    }
    // Each of the nine plane kinds and both curves had Zs to scale.
    kinds.sort();
    kinds.dedup();
    assert_eq!(
        kinds,
        [
            "arc", "circle", "ellipse", "hatch", "image", "insert", "leader", "nurbs", "spline",
            "table", "text"
        ]
    );
}
