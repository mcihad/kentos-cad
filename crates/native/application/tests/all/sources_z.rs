//! A bound GeoPackage layer's Zs (docs/adr/9407 decision 52): its rows move both ways as they are read and written
//! back, their Zs as they are. A table in another system is bound where the rule of decision 32 passes its Zs as they
//! are (the same datum), and refused with the reason where the move would turn them or does not know their heights.

use kentos_commands::CallOp;
use kentos_domain::Document;
use kentos_native_application::{ExecutionContext, registry};
use serde_json::{Value, json};

const X0: f64 = 500_000.0;
const Y0: f64 = 4_400_000.0;

fn run(doc: &mut Document, command: &str, op: CallOp, input: Value) -> Value {
    registry::run(&mut ExecutionContext::new(doc), command, op, input).expect("runs")
}

/// A Harita project in TUREF TM33 with two points with Zs.
fn project() -> Document {
    let at = |dx: f64, dy: f64| json!({ "x": X0 + dx, "y": Y0 + dy });
    let setup = json!({
        "format": "kentos.document", "version": 1, "name": "Bağlı kotlar",
        "settings": { "srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                      "plotScale": 1000, "workspace": "cad" },
        "origin": { "x": 0.0, "y": 0.0 },
        "layers": [{ "id": "noktalar", "name": "Noktalar", "type": "layer", "visible": true, "locked": false,
                     "expanded": true, "geometry": "point",
                     "style": { "color": "fg", "lineType": "continuous", "lineWeight": 0.25 }, "children": [] }],
        "activeLayer": "noktalar",
        "entities": [
            { "kind": "point", "id": 1, "layerId": "noktalar", "attrs": {}, "p": at(0.0, 0.0), "z": 1043.25 },
            { "kind": "point", "id": 2, "layerId": "noktalar", "attrs": {}, "p": at(1234.5, 678.25), "z": 1050.5 }
        ],
        "styles": { "items": [], "categories": [] }
    });
    let snapshot =
        kentos_commands::DocumentSnapshotV1::from_json(&setup.to_string()).expect("setup");
    Document::from_snapshot(snapshot).expect("setup")
}

/// The points written to a GeoPackage table `yer` in EPSG:`srid` at `path`.
fn table_in(srid: u32, path: &std::path::Path) {
    let _ = std::fs::remove_file(path);
    let mut doc = project();
    let input = json!({ "layer": "noktalar", "srid": srid, "z": true, "format": "gpkg",
                        "path": path.display().to_string(), "name": "yer" });
    let answer = run(&mut doc, "cad.layers.export", CallOp::Execute, input);
    assert_eq!(answer["status"], "completed", "{answer}");
}

/// The table bound to a new project in TUREF TM33.
fn bound(path: &std::path::Path) -> (Document, Value) {
    let mut doc = project();
    let input = json!({ "edit": { "kind": "link", "path": path.display().to_string(), "table": "yer",
                                  "reproject": true } });
    let answer = run(&mut doc, "cad.sources.edit", CallOp::Execute, input);
    (doc, answer)
}

#[test]
fn a_table_whose_zs_pass_as_they_are_is_bound_with_them_and_another_is_refused() {
    kentos_data_gpkg::register();
    let folder = std::env::temp_dir().join(format!("kentos-bagli-kot-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("folder");
    // TUREF TM30: the same datum, the Zs pass as they are.
    let same = folder.join("tm30.gpkg");
    table_in(5255, &same);
    let (doc, answer) = bound(&same);
    assert_eq!(answer["status"], "completed", "{answer}");
    let layer = doc.settings().sources[0].layer.clone();
    let mut zs: Vec<f64> = doc
        .by_layer_with_uids(&layer)
        .filter_map(|(_, e)| match e {
            kentos_commands::Entity::Point(p) => p.z,
            _ => None,
        })
        .collect();
    zs.sort_by(f64::total_cmp);
    assert_eq!(zs, [1043.25, 1050.5]);
    // ED50: another datum, the heights not said: not bound, the reason said.
    let other = folder.join("ed50.gpkg");
    table_in(23036, &other);
    let (doc, answer) = bound(&other);
    assert_eq!(answer["status"], "failed", "{answer}");
    assert_eq!(answer["error"]["code"], "crs_mismatch", "{answer}");
    let message = answer["error"]["message"].as_str().unwrap_or("");
    assert!(
        message.contains("2 nesnesinin Z'si var") && message.contains("bağlayın"),
        "{message}"
    );
    assert!(doc.settings().sources.is_empty());
    kentos_data::registry().forget(&same.display().to_string());
    kentos_data::registry().forget(&other.display().to_string());
    let _ = std::fs::remove_dir_all(&folder);
}
