//! A layer's own symbols (`LayerStyle::renderer`): one set for every object, a symbol per geometry class. The style
//! keeps it as JSON, and the style core reads that JSON as it is.

use kentos_style_core::style::model::draws_one_set;
use serde::Deserialize;
use serde_json::Value;

/// The geometry classes the style engine draws: every object is an area, a
/// set of lines or a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryClass {
    Fill,
    Line,
    Marker,
}

impl GeometryClass {
    /// The key in a symbol set and in a symbol's `type`.
    pub fn key(self) -> &'static str {
        match self {
            GeometryClass::Fill => "fill",
            GeometryClass::Line => "line",
            GeometryClass::Marker => "marker",
        }
    }
}

/// What a layer (mixed geometry) draws for each geometry class: a library
/// symbol (`{"ref": id}`) or a symbol written into the style.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct SymbolSet {
    #[serde(default)]
    pub fill: Option<Value>,
    #[serde(default)]
    pub line: Option<Value>,
    #[serde(default)]
    pub marker: Option<Value>,
}

impl SymbolSet {
    pub fn get(&self, class: GeometryClass) -> Option<&Value> {
        match class {
            GeometryClass::Fill => self.fill.as_ref(),
            GeometryClass::Line => self.line.as_ref(),
            GeometryClass::Marker => self.marker.as_ref(),
        }
    }

    /// Reads a set from the style's JSON; anything else is an empty set.
    pub fn from_value(v: &Value) -> SymbolSet {
        SymbolSet::deserialize(v).unwrap_or_default()
    }
}

/// The set of symbols a layer's renderer draws its objects with; none: the layer keeps its simple look
/// (`draws_one_set`).
pub fn symbols_of(renderer: &Value) -> Option<&Value> {
    let kind = renderer.get("type")?.as_str()?;
    renderer
        .get("symbols")
        .filter(|s| draws_one_set(kind) && s.is_object())
}

/// A library symbol's id, when the reference is one (`{"ref": id}`).
pub fn ref_id(symbol: &Value) -> Option<&str> {
    symbol.get("ref").and_then(Value::as_str)
}
