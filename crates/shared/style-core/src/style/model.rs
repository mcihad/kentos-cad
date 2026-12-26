//! The style engine's data model as the core reads it (the types of
//! `model/style.ts`, docs/STYLE.md): symbols made of symbol layers, the
//! sets a layer or an object draws with. Symbols arrive as the JSON the app
//! keeps them in; a value written as a formula over attributes is read as
//! one fixed value (`fixed`).
//!
//! Reading is lenient where the TypeScript was: a missing number is NaN, a
//! missing option takes its default, a layer of an unknown type is left out
//! of the drawing (the TypeScript skipped it too).

use std::collections::HashMap;

use kentos_geometry_core::api::json::Json;

use super::fixed;

/// Size unit: paper mm at the plot scale (the default), screen px, metres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Mm,
    Px,
    M,
}

fn num(v: &Json) -> f64 {
    match v {
        Json::Num(x) => *x,
        _ => f64::NAN,
    }
}

fn opt_num(v: &Json) -> Option<f64> {
    match v {
        Json::Num(x) => Some(*x),
        _ => None,
    }
}

fn opt_str(v: &Json) -> Option<String> {
    match v {
        Json::Str(s) => Some(s.clone()),
        _ => None,
    }
}

fn opt_bool(v: &Json) -> Option<bool> {
    match v {
        Json::Bool(b) => Some(*b),
        _ => None,
    }
}

fn pair(v: &Json) -> Option<[f64; 2]> {
    match v {
        Json::Arr(items) if items.len() == 2 => Some([num(&items[0]), num(&items[1])]),
        _ => None,
    }
}

fn numbers(v: &Json) -> Option<Vec<f64>> {
    match v {
        Json::Arr(items) => Some(items.iter().map(num).collect()),
        _ => None,
    }
}

// ── Symbol layers ──────────────────────────────────────────────────────

/// What every symbol layer has.
#[derive(Clone, Debug)]
pub struct Base {
    pub enabled: Option<bool>,
    pub opacity: Option<f64>,
    pub unit: Unit,
}

#[derive(Clone, Debug)]
pub enum MarkerKind {
    Shape {
        shape: String,
        height: Option<f64>,
        fill: Option<String>,
        stroke: Option<String>,
        stroke_width: Option<f64>,
        hole: Option<f64>,
        teeth: Option<f64>,
        teeth_depth: Option<f64>,
        sweep: Option<f64>,
    },
    Svg {
        asset: String,
        fill: Option<String>,
        stroke: Option<String>,
    },
    Text {
        text: Option<String>,
        font: Option<String>,
        weight: Option<f64>,
        italic: Option<bool>,
        color: Option<String>,
        halo: Option<(String, f64)>,
    },
    Raster {
        asset: String,
    },
}

#[derive(Clone, Debug)]
pub struct MarkerLayer {
    pub base: Base,
    pub size: Option<f64>,
    pub rotation: Option<f64>,
    pub offset: Option<[f64; 2]>,
    pub anchor: Option<String>,
    pub kind: MarkerKind,
}

/// A wavy line (`LineWave`), in the layer unit.
#[derive(Clone, Debug)]
pub struct Wave {
    pub shape: String,
    pub length: f64,
    pub amplitude: f64,
    pub spacing: Option<f64>,
    pub connect: Option<bool>,
    pub offset_along: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct SimpleLine {
    pub base: Base,
    pub color: Option<String>,
    pub width: Option<f64>,
    pub dash: Option<Vec<f64>>,
    pub dash_offset: Option<f64>,
    /// Host source diagnostic, carried only by emitted strokes, never painted.
    pub line_type_loss: Option<String>,
    pub cad_marks: Option<Result<super::cad_marks::Marks, String>>,
    pub cap: Option<String>,
    pub join: Option<String>,
    pub offset: Option<f64>,
    pub rings: Option<String>,
    pub wave: Option<Wave>,
    pub blur: Option<f64>,
    pub shift: Option<[f64; 2]>,
}

#[derive(Clone, Debug)]
pub struct MarkerLine {
    pub base: Base,
    /// The marker symbol's layers (None: a layer that is not a marker).
    pub marker: Vec<Option<MarkerLayer>>,
    pub placement: String,
    pub interval: Option<f64>,
    pub offset_along: Option<f64>,
    pub offset: Option<f64>,
    pub rotate: Option<bool>,
    pub rings: Option<String>,
    /// Count and spacing.
    pub group: Option<(f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct HatchFill {
    pub base: Base,
    pub angle: f64,
    pub spacing: f64,
    pub width: f64,
    pub color: Option<String>,
    pub offset: Option<f64>,
    pub dash: Option<Vec<f64>>,
    pub dash_offset: Option<f64>,
    /// How much further along each line starts than the one before it
    /// (a hatch pattern's family, docs/adr/0186 §3).
    pub stagger: Option<f64>,
}

/// A gradient over the area (docs/adr/0186 §3): from `color` to `color2`,
/// `linear` along `angle` (degrees), `cylinder` (the second colour along
/// the middle) or `spherical` (the second colour in the middle); `inverted`
/// runs it the other way. Its frame is the area's own box.
#[derive(Clone, Debug)]
pub struct GradientFill {
    pub base: Base,
    pub color: Option<String>,
    pub color2: Option<String>,
    pub shape: String,
    pub angle: f64,
    pub inverted: bool,
}

#[derive(Clone, Debug)]
pub struct PatternFill {
    pub base: Base,
    pub marker: Vec<Option<MarkerLayer>>,
    pub spacing_x: f64,
    pub spacing_y: f64,
    pub stagger: Option<bool>,
    pub angle: Option<f64>,
    pub offset: Option<[f64; 2]>,
    pub jitter: Option<f64>,
    pub coverage: Option<f64>,
    pub seed: Option<f64>,
}

/// A symbol layer of any class; which ones a symbol draws depends on its
/// type (a fill symbol draws line layers on its edges).
#[derive(Clone, Debug)]
pub enum Layer {
    Marker(MarkerLayer),
    SimpleLine(SimpleLine),
    MarkerLine(MarkerLine),
    SimpleFill {
        base: Base,
        color: Option<String>,
    },
    HatchFill(HatchFill),
    GradientFill(GradientFill),
    PatternFill(PatternFill),
    ImageFill {
        base: Base,
        asset: String,
        tile_size: f64,
        angle: Option<f64>,
    },
    CentroidMarker {
        base: Base,
        marker: Vec<Option<MarkerLayer>>,
        position: Option<String>,
    },
    /// A layer type the engine does not know.
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolType {
    Marker,
    Line,
    Fill,
}

#[derive(Clone, Debug)]
pub struct Symbol {
    pub kind: SymbolType,
    pub layers: Vec<Layer>,
}

fn base(v: &Json) -> Base {
    Base {
        enabled: fixed::truth(v.get("enabled")),
        opacity: opt_num(v.get("opacity")),
        unit: match v.get("unit") {
            Json::Str(s) if s == "px" => Unit::Px,
            Json::Str(s) if s == "m" => Unit::M,
            _ => Unit::Mm,
        },
    }
}

fn marker_layer(v: &Json) -> Option<MarkerLayer> {
    let kind = match v.get("type") {
        Json::Str(t) if t == "shape" => MarkerKind::Shape {
            shape: opt_str(v.get("shape")).unwrap_or_default(),
            height: opt_num(v.get("height")),
            fill: fixed::color(v.get("fill")),
            stroke: fixed::color(v.get("stroke")),
            stroke_width: opt_num(v.get("strokeWidth")),
            hole: opt_num(v.get("hole")),
            teeth: opt_num(v.get("teeth")),
            teeth_depth: opt_num(v.get("teethDepth")),
            sweep: opt_num(v.get("sweep")),
        },
        Json::Str(t) if t == "svg" => MarkerKind::Svg {
            asset: opt_str(v.get("asset")).unwrap_or_default(),
            fill: fixed::color(v.get("fill")),
            stroke: fixed::color(v.get("stroke")),
        },
        Json::Str(t) if t == "text" => MarkerKind::Text {
            text: fixed::text(v.get("text")),
            font: opt_str(v.get("font")),
            weight: opt_num(v.get("weight")),
            italic: opt_bool(v.get("italic")),
            color: fixed::color(v.get("color")),
            halo: match v.get("halo") {
                h @ Json::Obj(_) => Some((
                    opt_str(h.get("color")).unwrap_or_default(),
                    num(h.get("width")),
                )),
                _ => None,
            },
        },
        Json::Str(t) if t == "raster" => MarkerKind::Raster {
            asset: opt_str(v.get("asset")).unwrap_or_default(),
        },
        _ => return None,
    };
    Some(MarkerLayer {
        base: base(v),
        size: fixed::number(v.get("size")),
        rotation: fixed::number(v.get("rotation")),
        offset: pair(v.get("offset")),
        anchor: opt_str(v.get("anchor")),
        kind,
    })
}

/// A marker symbol's layers (inside a marker line, a pattern, a centroid marker).
fn marker_symbol(v: &Json) -> Vec<Option<MarkerLayer>> {
    match v.get("layers") {
        Json::Arr(items) => items.iter().map(marker_layer).collect(),
        _ => Vec::new(),
    }
}

pub fn layer(v: &Json) -> Layer {
    let base = base(v);
    match v.get("type") {
        Json::Str(t) => match t.as_str() {
            "shape" | "svg" | "text" | "raster" => {
                marker_layer(v).map_or(Layer::Unknown, Layer::Marker)
            }
            "simpleLine" => Layer::SimpleLine(SimpleLine {
                base,
                color: fixed::color(v.get("color")),
                width: fixed::number(v.get("width")),
                dash: numbers(v.get("dash")),
                dash_offset: opt_num(v.get("dashOffset")),
                line_type_loss: opt_str(v.get("lineTypeLoss")),
                cad_marks: super::cad_marks::Marks::read(v.get("cadMarks")),
                cap: opt_str(v.get("cap")),
                join: opt_str(v.get("join")),
                offset: fixed::number(v.get("offset")),
                rings: opt_str(v.get("rings")),
                wave: match v.get("wave") {
                    w @ Json::Obj(_) => Some(Wave {
                        shape: opt_str(w.get("shape")).unwrap_or_default(),
                        length: num(w.get("length")),
                        amplitude: num(w.get("amplitude")),
                        spacing: opt_num(w.get("spacing")),
                        connect: opt_bool(w.get("connect")),
                        offset_along: opt_num(w.get("offsetAlong")),
                    }),
                    _ => None,
                },
                blur: opt_num(v.get("blur")),
                shift: pair(v.get("shift")),
            }),
            "markerLine" => Layer::MarkerLine(MarkerLine {
                base,
                marker: marker_symbol(v.get("marker")),
                placement: opt_str(v.get("placement")).unwrap_or_default(),
                interval: opt_num(v.get("interval")),
                offset_along: opt_num(v.get("offsetAlong")),
                offset: fixed::number(v.get("offset")),
                rotate: opt_bool(v.get("rotate")),
                rings: opt_str(v.get("rings")),
                group: match v.get("group") {
                    g @ Json::Obj(_) => Some((num(g.get("count")), num(g.get("spacing")))),
                    _ => None,
                },
            }),
            "simpleFill" => Layer::SimpleFill {
                base,
                color: fixed::color(v.get("color")),
            },
            "hatchFill" => Layer::HatchFill(HatchFill {
                base,
                angle: num(v.get("angle")),
                spacing: num(v.get("spacing")),
                width: num(v.get("width")),
                color: fixed::color(v.get("color")),
                offset: opt_num(v.get("offset")),
                dash: numbers(v.get("dash")),
                dash_offset: opt_num(v.get("dashOffset")),
                stagger: opt_num(v.get("stagger")),
            }),
            "gradientFill" => Layer::GradientFill(GradientFill {
                base,
                color: fixed::color(v.get("color")),
                color2: fixed::color(v.get("color2")),
                shape: opt_str(v.get("shape")).unwrap_or_else(|| "linear".to_owned()),
                angle: opt_num(v.get("angle")).unwrap_or(0.0),
                inverted: opt_bool(v.get("inverted")).unwrap_or(false),
            }),
            "patternFill" => Layer::PatternFill(PatternFill {
                base,
                marker: marker_symbol(v.get("marker")),
                spacing_x: num(v.get("spacingX")),
                spacing_y: num(v.get("spacingY")),
                stagger: opt_bool(v.get("stagger")),
                angle: opt_num(v.get("angle")),
                offset: pair(v.get("offset")),
                jitter: opt_num(v.get("jitter")),
                coverage: opt_num(v.get("coverage")),
                seed: opt_num(v.get("seed")),
            }),
            "imageFill" => Layer::ImageFill {
                base,
                asset: opt_str(v.get("asset")).unwrap_or_default(),
                tile_size: num(v.get("tileSize")),
                angle: opt_num(v.get("angle")),
            },
            "centroidMarker" => Layer::CentroidMarker {
                base,
                marker: marker_symbol(v.get("marker")),
                position: opt_str(v.get("position")),
            },
            _ => Layer::Unknown,
        },
        _ => Layer::Unknown,
    }
}

/// A symbol, or None when the JSON is not one.
pub fn symbol(v: &Json) -> Option<Symbol> {
    let kind = match v.get("type") {
        Json::Str(t) if t == "marker" => SymbolType::Marker,
        Json::Str(t) if t == "line" => SymbolType::Line,
        Json::Str(t) if t == "fill" => SymbolType::Fill,
        _ => return None,
    };
    let layers = match v.get("layers") {
        Json::Arr(items) => items.iter().map(layer).collect(),
        _ => Vec::new(),
    };
    Some(Symbol { kind, layers })
}

// ── Symbol sets ────────────────────────────────────────────────────────

/// A symbol from the library (by its index in the program's table; None:
/// the library has no such symbol) or written in place.
#[derive(Clone, Debug)]
pub enum SymbolRef {
    Library(Option<usize>),
    Inline(usize),
}

/// What an object draws for each class of geometry.
#[derive(Clone, Debug, Default)]
pub struct SymbolSet {
    pub marker: Option<SymbolRef>,
    pub line: Option<SymbolRef>,
    pub fill: Option<SymbolRef>,
}

/// The symbols of a program: library symbols by id, and those written in place.
#[derive(Default)]
pub struct Symbols {
    pub list: Vec<Symbol>,
    by_id: HashMap<String, usize>,
}

impl Symbols {
    pub fn get(&self, r: &SymbolRef) -> Option<&Symbol> {
        match r {
            SymbolRef::Library(i) => i.and_then(|i| self.list.get(i)),
            SymbolRef::Inline(i) => self.list.get(*i),
        }
    }

    /// Reads the library's symbols, by id (a program holds the ones its layer uses).
    pub fn read_library(&mut self, v: &Json) {
        if let Json::Obj(fields) = v {
            for (id, s) in fields {
                if let Some(sym) = symbol(s) {
                    self.list.push(sym);
                    self.by_id.insert(id.clone(), self.list.len() - 1);
                }
            }
        }
    }

    /// Reads a symbol written in place, or a library one's `ref`.
    pub fn read_ref(&mut self, v: &Json) -> Option<SymbolRef> {
        match v {
            Json::Obj(_) => match v.get("ref") {
                Json::Str(id) => Some(self.library_ref(id)),
                _ => {
                    self.list.push(symbol(v)?);
                    Some(SymbolRef::Inline(self.list.len() - 1))
                }
            },
            _ => None,
        }
    }

    /// A library symbol by id, as an object's own symbol refers to it.
    pub fn library_ref(&self, id: &str) -> SymbolRef {
        SymbolRef::Library(self.by_id.get(id).copied())
    }

    pub fn read_set(&mut self, v: &Json) -> SymbolSet {
        SymbolSet {
            marker: self.read_ref(v.get("marker")),
            line: self.read_ref(v.get("line")),
            fill: self.read_ref(v.get("fill")),
        }
    }
}
