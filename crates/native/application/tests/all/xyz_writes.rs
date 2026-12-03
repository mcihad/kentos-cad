//! The Zs a command writes with its geometry (docs/adr/9407 §3): Parçaları birleştir's part made of a closed path
//! keeps the Zs of its vertices, as a polygon's own parts do. Each vertex is found by its place: the core may start
//! a ring elsewhere.

use kentos_commands::{CallOp, DocumentSnapshotV1, Entity};
use kentos_domain::{Document, Slot};
use kentos_native_application::{ExecutionContext, registry};
use serde_json::{Value, json};

/// A CAD drawing of `entities` on the layer `cizim`.
fn drawing(entities: Vec<Value>) -> Document {
    let s = json!({"format":"kentos.document","version":1,"name":"Kot",
        "settings":{"srid":5254,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"deg","plotScale":1000},
        "origin":{"x":0,"y":0},
        "layers":[{"id":"cizim","name":"cizim","type":"layer","visible":true,"locked":false,"expanded":true,
            "style":{"color":"fg","lineType":"continuous","lineWeight":0.18},"children":[]}],
        "activeLayer":"cizim","entities":entities,"styles":{"items":[],"categories":[]}});
    Document::from_snapshot(DocumentSnapshotV1::from_json(&s.to_string()).expect("reads"))
        .expect("opens")
}

fn run(doc: &mut Document, command: &str, input: Value) {
    let answer = registry::run(
        &mut ExecutionContext::new(doc),
        command,
        CallOp::Execute,
        input,
    )
    .unwrap_or_else(|e| panic!("{command}: {e:?}"));
    assert_eq!(answer["status"], "completed", "{command}: {answer}");
}

fn uid(doc: &Document, id: u32) -> String {
    doc.uid(Slot(id)).expect("an id").to_string()
}

fn pts(list: &[(f64, f64)]) -> Vec<Value> {
    list.iter().map(|(x, y)| json!({"x": x, "y": y})).collect()
}

#[test]
fn a_closed_path_joined_as_a_part_keeps_its_zs() {
    // An area at 5 m and, apart from it, a closed path whose corners are at 1, 2, 3 and 4 m.
    let path = [(20.0, 0.0), (30.0, 0.0), (30.0, 10.0), (20.0, 10.0)];
    let mut doc = drawing(vec![
        json!({"kind":"polygon","id":1,"layerId":"cizim","attrs":{},
            "pts":pts(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]),"zs":[5,5,5,5]}),
        json!({"kind":"polyline","id":2,"layerId":"cizim","attrs":{},"closed":true,"pts":pts(&path),"zs":[1,2,3,4]}),
    ]);
    let (a, b) = (uid(&doc, 1), uid(&doc, 2));
    run(
        &mut doc,
        "cad.areas.edit",
        json!({"work": {"kind": "partsJoin", "ids": [a, b]}}),
    );
    let Some(Entity::Polygon(area)) = doc.get(Slot(1)) else {
        panic!("an area")
    };
    assert_eq!(area.zs, Some(vec![Some(5.0); 4]));
    let parts = area.parts.as_ref().expect("its parts");
    assert_eq!(parts.len(), 1);
    let zs = parts[0].zs.as_ref().expect("the part's Zs");
    assert_eq!(parts[0].pts.len(), 4);
    for (q, z) in parts[0].pts.iter().zip(zs) {
        let k = path
            .iter()
            .position(|&(x, y)| (x, y) == (q.x, q.y))
            .unwrap_or_else(|| panic!("{q:?} is not a corner of the path"));
        assert_eq!(*z, Some(1.0 + k as f64), "{q:?}");
    }
}
