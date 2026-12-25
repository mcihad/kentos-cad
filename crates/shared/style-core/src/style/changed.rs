//! A symbol with its main colour or its size changed, as a table's borders draw their line symbol
//! (docs/adr/1127 §1).

use kentos_num::maximum;

use super::compile::MM_PER_PX;
use super::model::{Layer, MarkerKind, MarkerLayer, SimpleLine, Symbol, SymbolType, Unit};
use super::place::positive;

/// A shape drawn by its outline (its colour is its stroke's): the shader's `isOpen`.
pub fn open_shape(shape: &str) -> bool {
    matches!(shape, "cross" | "x" | "line" | "arrow" | "chevron" | "arc")
}

fn recolor_marker(m: &mut MarkerLayer, c: &str) {
    match &mut m.kind {
        MarkerKind::Shape {
            shape,
            fill,
            stroke,
            ..
        } => {
            if open_shape(shape) {
                *stroke = Some(c.to_owned());
            } else {
                *fill = Some(c.to_owned());
            }
        }
        MarkerKind::Svg { fill, .. } => *fill = Some(c.to_owned()),
        MarkerKind::Text { color, .. } => *color = Some(c.to_owned()),
        MarkerKind::Raster { .. } => {}
    }
}

fn recolor_markers(layers: &mut [Option<MarkerLayer>], c: &str) {
    for m in layers.iter_mut().flatten() {
        recolor_marker(m, c);
    }
}

/// The symbol with its **main colour** `c` (docs/adr/0213 §2.10): a fill
/// symbol's fills (not its edges), a line symbol's lines and the marks along
/// them, a marker symbol's shapes, drawings and texts.
pub fn with_color(symbol: &Symbol, c: &str) -> Symbol {
    let mut s = symbol.clone();
    for layer in &mut s.layers {
        match (symbol.kind, layer) {
            (SymbolType::Fill, Layer::SimpleFill { color, .. }) => *color = Some(c.to_owned()),
            (SymbolType::Fill, Layer::HatchFill(h)) => h.color = Some(c.to_owned()),
            (SymbolType::Fill, Layer::GradientFill(g)) => g.color = Some(c.to_owned()),
            (SymbolType::Fill, Layer::PatternFill(p)) => recolor_markers(&mut p.marker, c),
            (SymbolType::Fill, Layer::CentroidMarker { marker, .. }) => recolor_markers(marker, c),
            (SymbolType::Line, Layer::SimpleLine(l)) => l.color = Some(c.to_owned()),
            (SymbolType::Line, Layer::MarkerLine(l)) => recolor_markers(&mut l.marker, c),
            (SymbolType::Marker, Layer::Marker(m)) => recolor_marker(m, c),
            _ => {}
        }
    }
    s
}

/// A length in `from` as `to` (paper mm and screen px; metres stay as they are).
fn convert(v: f64, from: Unit, to: Unit) -> f64 {
    match (from, to) {
        (Unit::Mm, Unit::Px) => v / MM_PER_PX,
        (Unit::Px, Unit::Mm) => v * MM_PER_PX,
        _ => v,
    }
}

/// A marker symbol's size in `unit`: its largest layer's (a layer without a size draws 2).
pub fn marker_size(layers: &[&MarkerLayer], unit: Unit) -> f64 {
    layers
        .iter()
        .map(|m| convert(m.size.unwrap_or(2.0), m.base.unit, unit))
        .fold(0.0, maximum)
}

/// A line symbol's width in `unit`: its widest line's.
pub fn line_width(symbol: &Symbol, unit: Unit) -> f64 {
    symbol
        .layers
        .iter()
        .filter_map(|l| match l {
            Layer::SimpleLine(l) => Some(convert(l.width.unwrap_or(0.0), l.base.unit, unit)),
            _ => None,
        })
        .fold(0.0, maximum)
}

fn scale_marker(m: &mut MarkerLayer, k: f64) {
    m.size = Some(m.size.unwrap_or(2.0) * k);
    if let MarkerKind::Shape {
        height: Some(h), ..
    } = &mut m.kind
    {
        *h *= k;
    }
    if let Some(o) = &mut m.offset {
        *o = [o[0] * k, o[1] * k];
    }
}

/// The symbol scaled so its size is `size` in `unit`: a marker symbol's layers grow with their offsets, a line
/// symbol's widths and offsets (and the marks along it); strokes of shapes
/// keep their widths. A symbol without a size is returned as it is.
pub fn with_size(symbol: &Symbol, size: f64, unit: Unit) -> Symbol {
    let mut s = symbol.clone();
    match symbol.kind {
        SymbolType::Marker => {
            let layers: Vec<&MarkerLayer> = symbol
                .layers
                .iter()
                .filter_map(|l| match l {
                    Layer::Marker(m) => Some(m),
                    _ => None,
                })
                .collect();
            let now = marker_size(&layers, unit);
            if !positive(now) {
                return s;
            }
            let k = size / now;
            for l in &mut s.layers {
                if let Layer::Marker(m) = l {
                    scale_marker(m, k);
                }
            }
        }
        SymbolType::Line => {
            let now = line_width(symbol, unit);
            if !positive(now) {
                return s;
            }
            let k = size / now;
            for l in &mut s.layers {
                match l {
                    Layer::SimpleLine(SimpleLine { width, offset, .. }) => {
                        *width = Some(width.unwrap_or(0.0) * k);
                        if let Some(o) = offset {
                            *o *= k;
                        }
                    }
                    Layer::MarkerLine(ml) => {
                        for m in ml.marker.iter_mut().flatten() {
                            scale_marker(m, k);
                        }
                    }
                    _ => {}
                }
            }
        }
        SymbolType::Fill => {}
    }
    s
}
