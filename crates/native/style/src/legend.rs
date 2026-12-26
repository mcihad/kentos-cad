//! The legend of a drawing (plan açıklamaları):
//! for each layer, what its symbols mean.
//!
//! - [`legend_of`]: a layer shows its simple look, one\n//!   row per geometry class it has (named “(alan)”, “(çizgi)”, “(nokta)”
//!   when there are several); objects with a symbol of their own add that
//!   symbol once, under its library name.
//! - [`legend_layers`]: the layers it reads, the top of the list first.
//!
//! It is held to `fixtures/style/v1/legend.json`.

use kentos_contracts::{Entity, LayerStyle};
use serde::Serialize;
use serde_json::Value;

use crate::simple::symbols_of_layer_style;
use crate::symbol_set::{GeometryClass, SymbolSet, ref_id};

/// A row of a layer's legend: what it says and the symbol drawn beside it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LegendEntry {
    pub label: String,
    pub symbol: Option<Value>,
}

fn row(label: impl Into<String>, symbol: Option<Value>) -> LegendEntry {
    LegendEntry {
        label: label.into(),
        symbol,
    }
}

/// A layer's rows.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LegendGroup {
    pub layer_id: String,
    pub layer_name: String,
    pub entries: Vec<LegendEntry>,
}

/// A layer the legend reads.
#[derive(Clone, Copy, Debug)]
pub struct LegendLayer<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub style: &'a LayerStyle,
}

/// What the legend reads besides the layers: their objects and the library.
pub trait LegendSources {
    fn entities(&self, layer: &str) -> Vec<&Entity>;
    /// A library symbol by id.
    fn symbol(&self, id: &str) -> Option<Value>;
    /// A library item's name by id.
    fn item_name(&self, id: &str) -> Option<String>;
}

const ORDER: [GeometryClass; 3] = [
    GeometryClass::Fill,
    GeometryClass::Line,
    GeometryClass::Marker,
];

fn class_name(class: GeometryClass) -> &'static str {
    match class {
        GeometryClass::Fill => "alan",
        GeometryClass::Line => "çizgi",
        GeometryClass::Marker => "nokta",
    }
}

/// An object's geometry class: areas are polygons and hatches, circles and
/// ellipses stay curves; text and dimensions are drawn elsewhere.
fn geometry_class(e: &Entity) -> Option<GeometryClass> {
    match e {
        Entity::Point(_) => Some(GeometryClass::Marker),
        Entity::Polygon(_) | Entity::Hatch(_) => Some(GeometryClass::Fill),
        Entity::Text(_) | Entity::Dimension(_) => None,
        _ => Some(GeometryClass::Line),
    }
}

/// The legend's rows, layer by layer; a layer without rows is left out.
pub fn legend_of(layers: &[LegendLayer<'_>], src: &impl LegendSources) -> Vec<LegendGroup> {
    let mut out = Vec::new();
    for layer in layers {
        let entities = src.entities(layer.id);
        let classes: Vec<GeometryClass> = ORDER
            .into_iter()
            .filter(|c| entities.iter().any(|e| geometry_class(e) == Some(*c)))
            .collect();
        if classes.is_empty() {
            continue;
        }
        let set = SymbolSet::from_value(&symbols_of_layer_style(
            layer.style,
            &layer.style.color,
            layer.style.line_weight,
            false,
        ));
        // The set's symbols for the layer's geometry, one row each when there are several.
        let found: Vec<(GeometryClass, Value)> = classes
            .iter()
            .filter_map(|c| {
                let symbol = set.get(*c)?;
                let symbol = match ref_id(symbol) {
                    Some(id) => src.symbol(id)?,
                    None => symbol.clone(),
                };
                Some((*c, symbol))
            })
            .collect();
        let many = found.len() > 1;
        let mut entries: Vec<LegendEntry> = found
            .into_iter()
            .map(|(c, symbol)| {
                let label = if many {
                    format!("{} ({})", layer.name, class_name(c))
                } else {
                    layer.name.to_owned()
                };
                row(label, Some(symbol))
            })
            .collect();
        // Objects drawn with their own symbol: each symbol once, under its library name.
        let mut own: Vec<&str> = Vec::new();
        for e in &entities {
            if let Some(id) = e.base().symbol.as_deref()
                && !own.contains(&id)
            {
                own.push(id);
            }
        }
        for id in own {
            if let Some(symbol) = src.symbol(id) {
                entries.push(row(
                    src.item_name(id).unwrap_or_else(|| id.to_owned()),
                    Some(symbol),
                ));
            }
        }
        if !entries.is_empty() {
            out.push(LegendGroup {
                layer_id: layer.id.to_owned(),
                layer_name: layer.name.to_owned(),
                entries,
            });
        }
    }
    out
}

/// The layers a legend reads: the top of the list first, only the visible ones when asked.
pub fn legend_layers<'a>(
    leaves: &[(LegendLayer<'a>, bool)],
    visible_only: bool,
) -> Vec<LegendLayer<'a>> {
    leaves
        .iter()
        .filter(|(_, visible)| !visible_only || *visible)
        .map(|(l, _)| *l)
        .collect()
}
