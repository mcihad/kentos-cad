//! The KentOS drawing a DWG or DXF keeps beside its own objects (docs/adr/9501; `kentos_formats::dxf::own`): whether
//! the file still draws what KentOS wrote, and the document when it does.
//!
//! A saved file says what drawing it held (`digest`). Read back the same, its KentOS document is the drawing: walls,
//! rooms, relations, sheets and settings come back whole. Read back different, another program changed it, and the
//! file's own drawing is what the user sees: the kept document never replaces it in silence.
use kentos_commands::{ClosedPolylines, DrawingUnit, DxfReadOptions, ImportResult};
use kentos_domain::Document;
use serde_json::Value;

/// How a file's drawing is read to be compared: always the same, whatever the open asks.
pub fn options() -> DxfReadOptions {
    DxfReadOptions {
        unit: Some(DrawingUnit::Mm),
        scale: Some(1.0),
        closed_polylines: ClosedPolylines::Line,
        allow_polyline_loss: true,
        ..Default::default()
    }
}

/// Metres a number of the drawing is compared to. A program that saves a file without touching it may write its
/// numbers with fewer digits; an edit is larger than this.
const DECIMALS: usize = 7;

/// What a drawing read with [`options`] is, as 64 hex digits: its objects, layers, blocks, layouts and styles, not the
/// handles and lines they stood on.
pub fn digest(read: &ImportResult) -> String {
    let mut all = String::new();
    let mut part = |name: &str, items: Vec<Value>| {
        all.push_str(name);
        for v in items {
            let mut text = String::new();
            canonical(&v, &mut text);
            all.push_str(&kentos_commands::encoding::sha256_hex(text.as_bytes()));
        }
    };
    fn of<T: serde::Serialize>(items: &[T]) -> Vec<Value> {
        items
            .iter()
            .map(|i| serde_json::to_value(i).unwrap_or(Value::Null))
            .collect()
    }
    part("nesne", of(&read.entities));
    part("katman", of(&read.layers));
    part("blok", of(&read.blocks));
    part("yerlesim", of(&read.layouts));
    part("yazi", of(&read.text_styles));
    part("olcu", of(&read.dimension_styles));
    part("tablo", of(&read.table_styles));
    part("cizgi", of(&read.line_types));
    kentos_commands::encoding::sha256_hex(all.as_bytes())
}

/// A value as text, its numbers rounded; an object's keys in their order.
fn canonical(v: &Value, out: &mut String) {
    use std::fmt::Write as _;
    match v {
        Value::Number(n) => {
            let x = n.as_f64().unwrap_or(0.0);
            let text = format!("{x:.DECIMALS$}");
            // −0 and 0 are one number.
            let zero = text.bytes().all(|b| matches!(b, b'-' | b'0' | b'.'));
            out.push_str(if zero { "0" } else { &text });
        }
        Value::Array(items) => {
            out.push('[');
            for i in items {
                canonical(i, out);
                out.push(',');
            }
            out.push(']');
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for k in keys {
                let _ = write!(out, "{k:?}:");
                canonical(&map[k], out);
                out.push(',');
            }
            out.push('}');
        }
        other => {
            let _ = write!(out, "{other}");
        }
    }
}

/// What a file keeps, once looked at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kept {
    /// No KentOS document: another program's file, or an export.
    #[default]
    None,
    /// The document, and the file still draws it: it is what opened.
    Whole,
    /// The document, but the drawing was changed since: the file's own drawing opened.
    Changed,
    /// A document cut short: the file's own drawing opened.
    Cut,
}

/// The document of a `.kcad` kept in a file.
pub(crate) fn document(kcad: &[u8]) -> Result<Document, String> {
    let snapshot =
        kentos_kcad::decode(kcad).map_err(|e| format!("Dosyadaki KentOS verisi okunamadı: {e}"))?;
    Document::from_snapshot_v2(snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(x: f64) -> ImportResult {
        let input = kentos_formats::dxf::input_from_json(&format!(
            r##"{{"entities": [{{"id": 1, "layerId": "a", "kind": "line", "attrs": {{}}, "a": {{"x": {x}, "y": 0.0}}, "b": {{"x": 5.0, "y": 0.0}}}}],
                "layers": [], "scale": 100.0, "lengthDecimals": 2, "grads": false}}"##
        ))
        .expect("an input");
        kentos_formats::dxf::read(&kentos_formats::dxf::write(&input).0, &options()).expect("reads")
    }

    #[test]
    fn the_digest_sees_an_edit_not_a_last_digit() {
        let was = digest(&read(1.0));
        assert_eq!(was, digest(&read(1.0)));
        assert_eq!(was, digest(&read(1.0 + 1e-12)), "fewer digits in the file");
        assert_ne!(was, digest(&read(1.000_01)), "a hundredth of a millimetre");
    }
}
