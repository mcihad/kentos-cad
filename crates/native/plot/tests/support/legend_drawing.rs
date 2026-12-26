//! A drawing with a legend to check: walls and doors on two shown layers, and a sheet of the system's A4 template,
//! whose viewport shows them.

use kentos_contracts::DocumentSnapshotV1;
use kentos_domain::Document;
use kentos_sheet::model::SheetBook;
use kentos_sheet::template::{InstanceIds, InstanceOptions, instantiate, system_template};
use serde_json::json;

/// The sheet's id.
pub const SHEET: &str = "plan-paftasi";

/// The sheet book: one sheet of the system's A4 template.
pub fn sheet_book() -> SheetBook {
    let t = system_template("sys:genel-a4-dikey").expect("the A4 template");
    let ids = InstanceIds {
        sheet: SHEET.into(),
        master: None,
        items: t.sheet.items.iter().map(|i| i.id.clone()).collect(),
        master_items: Vec::new(),
    };
    let inst = instantiate(t, &ids, &InstanceOptions::default()).expect("an instance");
    SheetBook {
        sheets: vec![inst.sheet],
        assets: inst.assets,
        ..SheetBook::default()
    }
}

/// The project with the sheet in its book.
pub fn document() -> Document {
    let layer = |id: &str, name: &str, color: &str| {
        json!({"id": id, "name": name, "type": "layer", "visible": true, "locked": false, "expanded": true,
               "style": {"color": color, "lineType": "continuous", "lineWeight": 0.35}, "children": []})
    };
    let (x, y) = (400_000.0, 4_400_000.0);
    let drawing = json!({
        "format": "kentos.document", "version": 1, "name": "Plan",
        "settings": {"srid": 5253, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                     "plotScale": 100, "workspace": "cad"},
        "origin": {"x": x, "y": y},
        "layers": [layer("duvar", "Duvar", "#555555"), layer("kapi", "Kapı", "#0090FF")],
        "activeLayer": "duvar",
        "entities": [
            {"kind": "polygon", "id": 1, "layerId": "duvar", "attrs": {},
             "pts": [{"x": x, "y": y}, {"x": x + 8.0, "y": y}, {"x": x + 8.0, "y": y + 6.0}, {"x": x, "y": y + 6.0}]},
            {"kind": "line", "id": 2, "layerId": "kapi", "attrs": {},
             "a": {"x": x + 2.0, "y": y}, "b": {"x": x + 2.9, "y": y}}
        ],
        "styles": {"items": [], "categories": []}
    });
    let snapshot = DocumentSnapshotV1::from_json(&drawing.to_string()).expect("reads");
    let mut doc = Document::from_snapshot(snapshot).expect("opens");
    let kept = kentos_sheet::project::project_sheets(&sheet_book(), |_| None).expect("kept");
    doc.set_sheets(kept).expect("the book");
    doc
}
