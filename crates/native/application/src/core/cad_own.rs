//! The KentOS drawing a DWG or DXF keeps beside its own objects (docs/adr/9501; `kentos_formats::dxf::own`): whether
//! the file still draws what KentOS wrote, and the document when it does.
//!
//! A saved file says what drawing it held (`digest`). Read back the same, its KentOS document is the drawing: walls,
//! rooms, relations, sheets and settings come back whole. Read back different, another program changed it, and the
//! file's own drawing is what the user sees: the kept document never replaces it in silence.
use std::path::Path;

use kentos_commands::{
    ClosedPolylines, DocumentSnapshotV2, DrawingUnit, DxfReadOptions, ImportResult,
};
use kentos_domain::Document;
use serde_json::Value;

/// How a file's drawing is read to be compared: always the same, whatever the open asks.
pub fn options() -> DxfReadOptions {
    DxfReadOptions {
        unit: Some(DrawingUnit::Mm),
        scale: Some(1.0),
        closed_polylines: ClosedPolylines::Line,
        allow_polyline_loss: true,
        empty_layers: true,
        ..Default::default()
    }
}

/// Metres a number of the drawing is compared to. A program that saves a file without touching it may write its
/// numbers with fewer digits; an edit is larger than this.
const DECIMALS: usize = 7;

/// What a drawing read with [`options`] is, as 64 hex digits: its objects, layers, blocks, layouts and styles, not the
/// handles and lines they stood on. An empty `0` or Defpoints is not one: every program makes them for itself.
pub fn digest(read: &ImportResult) -> String {
    let own_layer =
        |name: &str| name == "0" || name.eq_ignore_ascii_case(kentos_commands::DEFPOINTS_LAYER);
    let layers: Vec<&kentos_commands::ImportLayer> = read
        .layers
        .iter()
        .filter(|l| l.count > 0 || !own_layer(&l.name))
        .collect();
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
    part("katman", of(&layers));
    // Whether an attribute's place is locked is not said by the older DWG versions: no edit when it is gone.
    let mut blocks = of(&read.blocks);
    for a in blocks
        .iter_mut()
        .filter_map(|b| b.get_mut("attributes")?.as_array_mut())
        .flatten()
    {
        if let Some(a) = a.as_object_mut() {
            a.remove("movable");
        }
    }
    part("blok", blocks);
    part("yerlesim", of(&read.layouts));
    part("yazi", of(&read.text_styles));
    part("olcu", of(&read.dimension_styles));
    part("tablo", of(&read.table_styles));
    part("cizgi", of(&read.line_types));
    // Named only where there is one: a drawing without groups keeps the digest it had.
    if !read.groups.is_empty() {
        part("grup", of(&read.groups));
    }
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

/// The KentOS document kept in a file.
pub(crate) fn snapshot(kept: &[u8]) -> Result<DocumentSnapshotV2, String> {
    kentos_kcad::decode(kept).map_err(|e| format!("Dosyadaki KentOS verisi okunamadı: {e}"))
}

pub(crate) fn document(kept: &[u8]) -> Result<Document, String> {
    Document::from_snapshot_v2(snapshot(kept)?)
}

/// What a drawing's file is not, said the same everywhere (docs/adr/9502).
pub const NOT_A_DRAWING: &str =
    "DWG ya da DXF çizimi değil. KentOS çizimleri DWG ve DXF dosyasıdır.";

/// A drawing file another drawing reads (a reference, a block's source, the other side of a comparison): the KentOS
/// document it keeps while the file still draws it, else the file's own objects.
pub fn drawing(bytes: &[u8], path: &Path) -> Result<DocumentSnapshotV2, String> {
    match whole(bytes)? {
        Found::Own(snapshot) => Ok(*snapshot),
        Found::Foreign(decoded) => crate::cad_source::drawing(bytes, path, decoded.as_deref()),
    }
}

/// What [`whole`] found.
pub(crate) enum Found {
    /// The KentOS document, the file still drawing it.
    Own(Box<DocumentSnapshotV2>),
    /// Another program's drawing, or a KentOS one changed since; a DWG's text as decoded.
    Foreign(Option<Box<kentos_dwg::Bridge>>),
}

/// The KentOS document `bytes` keep, if the file still draws it; refused when they are no DWG or DXF.
pub(crate) fn whole(bytes: &[u8]) -> Result<Found, String> {
    let mut quiet = kentos_formats::watch::Quiet;
    let bridge = if bytes.starts_with(b"AC1") {
        Some(kentos_dwg::bridge(bytes, &mut quiet).map_err(|e| e.message)?)
    } else if kentos_kcad::sniff(bytes) == kentos_kcad::Sniff::Foreign {
        None
    } else {
        return Err(NOT_A_DRAWING.to_owned());
    };
    let own = kentos_formats::dxf::own::read(bridge.as_ref().map_or(bytes, |b| b.dxf()));
    if let Some(Ok(own)) = own {
        let now = match &bridge {
            Some(made) => {
                kentos_dwg::read_bridge(made, &options(), &mut quiet).map_err(|e| e.message)?
            }
            None => kentos_formats::dxf::read(bytes, &options())?,
        };
        if digest(&now) == own.digest {
            return Ok(Found::Own(Box::new(snapshot(&own.document)?)));
        }
    }
    Ok(Found::Foreign(bridge.map(Box::new)))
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
