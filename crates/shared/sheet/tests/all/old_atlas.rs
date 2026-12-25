//! A sheet of an older version with an atlas (a page for each object of a layer): it is read and kept as it is, drawn
//! once without the atlas, and the preflight says so.

use kentos_sheet::display::{Prim, RenderInputs, display_list};
use kentos_sheet::kinds::MapView;
use kentos_sheet::ops::apply;
use kentos_sheet::preflight::{Severity, preflight};
use kentos_sheet::template::{InstanceIds, InstanceOptions, instantiate};
use kentos_sheet::validate::read_book;
use kentos_sheet::{ItemKind, SheetBook};

use crate::common::atlas_template;

/// The book as its file has it: the atlas's layer, filter, order and page names chosen.
fn book() -> SheetBook {
    let t = atlas_template();
    let ids = InstanceIds {
        sheet: "s1".into(),
        master: None,
        items: t.sheet.items.iter().map(|i| i.id.clone()).collect(),
        master_items: Vec::new(),
    };
    let inst = instantiate(&t, &ids, &InstanceOptions::default()).expect("an instance");
    let book = SheetBook {
        sheets: vec![inst.sheet],
        assets: inst.assets,
        ..SheetBook::default()
    };
    let mut v = serde_json::to_value(&book).unwrap();
    v["sheets"][0]["atlas"] = serde_json::json!({
        "layer": "bina", "filter": "$alan > 5", "sort": [{ "expression": "$id" }], "pageName": "ad"
    });
    let read = read_book(&v.to_string()).expect("an older book reads");
    let atlas = &serde_json::to_value(&read).unwrap()["sheets"][0]["atlas"];
    assert_eq!(atlas["filter"], "$alan > 5", "kept as it is");
    read
}

#[test]
fn an_older_book_s_atlas_sheet_is_drawn_once_and_said() {
    let mut book = book();
    let inputs = RenderInputs::default();
    let list = display_list(&book, "s1", &inputs).expect("the sheet is drawn");
    let followed: Vec<_> = book.sheets[0]
        .items
        .iter()
        .filter(|it| matches!(&it.kind, ItemKind::Map(m) if matches!(m.view, MapView::Atlas(_))))
        .map(|it| it.id.clone())
        .collect();
    assert!(!followed.is_empty());
    for id in &followed {
        assert!(
            list.prims
                .iter()
                .any(|p| matches!(p, Prim::Map(m) if m.item == *id && m.view.center.is_none()))
        );
    }
    let found = preflight(&book, "s1", &inputs).expect("the preflight");
    let of = |code: &'static str| found.iter().filter(move |f| f.code == code);
    assert_eq!(of("atlas_dropped").count(), 1);
    assert_eq!(of("map_atlas").count(), followed.len());
    // Warnings, each put right by its fix.
    for f in of("atlas_dropped").chain(of("map_atlas")) {
        assert_eq!(f.severity, Severity::Warning);
        for op in &f.fixes[0].ops {
            book = apply(&book, op).expect("the fix").book;
        }
    }
    let after = preflight(&book, "s1", &inputs).expect("the preflight");
    assert!(
        after
            .iter()
            .all(|f| f.code != "atlas_dropped" && f.code != "map_atlas")
    );
}
