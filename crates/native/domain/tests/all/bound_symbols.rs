//! Bound symbols (İmar sembolü, docs/adr/9378): a point whose symbol reads a decision area (`look.symbolOf`) takes
//! the area's attributes when it is written and whenever the area changes, in the same undo step; it goes with the
//! area; moved by itself it keeps its bond and its values stay the area's.

use kentos_domain::contracts::{DocumentSnapshotV1, Entity, EntityId};
use kentos_domain::{Document, Slot};
use serde_json::json;

const SIGN: &str = "mpyy.uip.yapi-duzeni.taban-alani-kat-sayisi-taks";

/// A decision area (1) with its values and a plain point (2).
fn drawing() -> Document {
    let snapshot = json!({"format":"kentos.document","version":1,"name":"Bağlı semboller","settings":{"srid":5256,
        "lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000},
        "origin":{"x":0,"y":0},"layers":[{"id":"a","name":"A","type":"layer","visible":true,"locked":false,
        "expanded":true,"style":{"color":"fg","lineType":"continuous","lineWeight":0.18},"children":[]}],
        "activeLayer":"a","entities":[
        {"kind":"polygon","id":1,"layerId":"a","attrs":{"TAKS":"0.30","KAKS":"0.90"},
         "pts":[{"x":0,"y":0},{"x":100,"y":0},{"x":100,"y":100},{"x":0,"y":100}]},
        {"kind":"point","id":2,"layerId":"a","attrs":{},"p":{"x":5,"y":5}}],
        "styles":{"items":[],"categories":[]}});
    Document::from_snapshot(DocumentSnapshotV1::from_json(&snapshot.to_string()).expect("reads"))
        .expect("opens")
}

fn attrs(doc: &Document, slot: Slot) -> Vec<(String, String)> {
    doc.get(slot)
        .map(|e| e.base().attrs.clone().into_iter().collect())
        .unwrap_or_default()
}

/// A sign bound to the area, holding no value of its own, written as one step.
fn place(doc: &mut Document) -> Slot {
    let area = EntityId(doc.uid(Slot(1)).expect("the area").into_bytes());
    let mut sign = doc.get(Slot(2)).cloned().expect("a point");
    let b = sign.base_mut();
    b.symbol = Some(SIGN.into());
    b.look.symbol_of = Some(area);
    b.id = 0;
    doc.add(sign).expect("a slot")
}

#[test]
fn a_sign_says_its_area_s_values_and_follows_them_in_the_same_step() {
    let mut doc = drawing();
    let sign = place(&mut doc);
    // Written with the area's values.
    assert_eq!(attrs(&doc, sign), attrs(&doc, Slot(1)));
    assert_eq!(
        doc.bound_symbols(doc.uid(Slot(1)).expect("an id")),
        vec![sign]
    );
    // KAKS 1.20: the sign says it in the same step; one undo takes both back.
    let mut area = doc.get(Slot(1)).cloned().expect("the area");
    area.base_mut().attrs.insert("KAKS".into(), "1.20".into());
    assert!(doc.update(Slot(1), area));
    assert_eq!(
        doc.get(sign)
            .and_then(|e| e.base().attrs.get("KAKS").cloned())
            .as_deref(),
        Some("1.20")
    );
    assert!(doc.undo().is_some());
    assert_eq!(
        doc.get(sign)
            .and_then(|e| e.base().attrs.get("KAKS").cloned())
            .as_deref(),
        Some("0.90")
    );
    // Moved by itself, given a value of its own: the bond holds and the value is the area's again.
    let mut moved = doc.get(sign).cloned().expect("the sign");
    if let Entity::Point(p) = &mut moved {
        p.p.x = 50.0;
    }
    moved.base_mut().attrs.insert("KAKS".into(), "9".into());
    assert!(doc.update(sign, moved));
    assert_eq!(attrs(&doc, sign), attrs(&doc, Slot(1)));
    // The area deleted: the sign goes with it, back with one undo.
    doc.remove(&[Slot(1)]);
    assert!(doc.get(sign).is_none());
    assert!(doc.undo().is_some());
    assert!(doc.get(sign).is_some());
}
