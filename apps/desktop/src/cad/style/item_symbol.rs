//! The picture of a library item as a symbol: what the cards and lists draw for it.

use kentos_native_style::library::{Item, ItemKind, StyleLibrary};
use serde_json::{Value, json};

/// The picture of an item: a symbol, a drawing as a marker of itself, or a
/// template's symbol or look (docs/adr/0176) (`symbolOfItem`).
pub fn symbol_of_item(item: &Item, lib: &StyleLibrary) -> Value {
    match item.kind() {
        ItemKind::Symbol => item.symbol().cloned().unwrap_or(Value::Null),
        ItemKind::Template => kentos_native_style::object_template::preview_symbol(
            item.template().unwrap_or(&Value::Null),
            lib,
        ),
        ItemKind::Asset if item.format() == Some("svg") => json!({ "type": "marker", "layers": [
            { "id": "a", "type": "svg", "asset": item.id(), "size": 14, "fill": "ink" },
        ] }),
        ItemKind::Asset if item.format() == Some("shx") => json!({"type":"marker","layers":[]}),
        ItemKind::Asset => json!({ "type": "marker", "layers": [
            { "id": "a", "type": "raster", "asset": item.id(), "size": 14 },
        ] }),
    }
}
