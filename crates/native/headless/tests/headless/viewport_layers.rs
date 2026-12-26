//! The layers a sheet's viewports freeze or draw otherwise, in the file's own records (docs/adr/9507 §8). The drawing
//! opened is written by `scripts/fixtures/viewport_layers_dxf.py`, not by KentOS.
use super::layer_table::{reopened, saved};
use super::*;
use std::collections::BTreeMap;
use std::path::Path;

use kentos_domain::Document;
use kentos_sheet::kinds::ItemKind;

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/exchange/v1")
}

/// Viewport by viewport: a layer's name → what that viewport says of it.
type Looks = Vec<BTreeMap<String, Value>>;

fn wanted() -> Looks {
    let text = std::fs::read_to_string(fixtures().join("viewport-layers.json")).expect("reads");
    let all: Value = serde_json::from_str(&text).expect("JSON");
    serde_json::from_value(all["viewports"].clone()).expect("the viewports")
}

fn seen(doc: &Document) -> Looks {
    let sheets = doc.sheets().expect("the file's sheet");
    let (book, _) = kentos_sheet::project::read_project_sheets(sheets).expect("a book");
    assert_eq!(book.sheets.len(), 1);
    book.sheets[0]
        .items
        .iter()
        .filter_map(|i| match &i.kind {
            ItemKind::Viewport(v) => Some(v),
            _ => None,
        })
        .map(|v| {
            v.layer_overrides
                .iter()
                .map(|o| {
                    let layer = doc.layers().get(&o.layer).expect("a layer of the drawing");
                    let mut look = serde_json::to_value(o).expect("JSON");
                    look.as_object_mut().expect("an object").remove("layer");
                    (layer.name.clone(), look)
                })
                .collect()
        })
        .collect()
}

fn drawing() -> Session {
    Session::open_in(
        &fixtures().join("viewport-layers.dxf"),
        Some(kentos_commands::FileUnit::M),
    )
    .expect("opens")
}

#[test]
fn a_viewport_s_frozen_layers_and_looks_are_read() {
    assert_eq!(seen(drawing().document()), wanted());
}

#[test]
fn they_are_written_as_the_format_s_own_records() {
    let dir = scratch("viewport-layers");
    for (name, bytes) in saved(&mut drawing(), &dir) {
        let opened = reopened(name, &bytes);
        assert_eq!(seen(&opened.document), wanted(), "{name}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// The same files for a reader outside the program, as `layer_table::files`.
#[test]
#[ignore = "writes files for another reader"]
fn files() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.run/layers/viewports");
    std::fs::create_dir_all(&dir).expect("the folder");
    saved(&mut drawing(), &dir);
}
