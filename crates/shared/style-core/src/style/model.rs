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

/// A symbol layer's effects (docs/adr/0226 §2): the switched-on ones, the
/// first of each type; a missing value takes its default.
fn effects(v: &Json) -> Option<Effects> {
    let Json::Arr(items) = v else {
        return None;
    };
    let mut out = Effects::default();
    for e in items {
        if opt_bool(e.get("enabled")) == Some(false) {
            continue;
        }
        let n = |key: &str, default: f64| {
            opt_num(e.get(key))
                .filter(|x| x.is_finite())
                .unwrap_or(default)
        };
        let color = |default: &str| opt_str(e.get("color")).unwrap_or_else(|| default.to_owned());
        let shadow = |distance: f64, blur: f64| Shadow {
            distance: n("distance", distance),
            angle: n("angle", 135.0),
            blur: n("blur", blur),
            color: color("#000000"),
            opacity: n("opacity", 0.5),
        };
        let glow = |spread: f64, blur: f64, c: &str| Glow {
            spread: n("spread", spread),
            blur: n("blur", blur),
            color: color(c),
            opacity: n("opacity", 0.5),
        };
        match e.get("type") {
            Json::Str(t) if t == "dropShadow" && out.drop_shadow.is_none() => {
                out.drop_shadow = Some(shadow(1.0, 1.5));
            }
            Json::Str(t) if t == "outerGlow" && out.outer_glow.is_none() => {
                out.outer_glow = Some(glow(0.5, 1.5, "#FFFFFF"));
            }
            Json::Str(t) if t == "innerShadow" && out.inner_shadow.is_none() => {
                out.inner_shadow = Some(shadow(0.5, 1.0));
            }
            Json::Str(t) if t == "innerGlow" && out.inner_glow.is_none() => {
                out.inner_glow = Some(glow(0.5, 1.0, "#FFFFFF"));
            }
            Json::Str(t) if t == "blur" && out.blur.is_none() => out.blur = Some(n("blur", 1.0)),
            _ => {}
        }
    }
    (!out.is_empty()).then_some(out)
}

// ── Symbol layers ──────────────────────────────────────────────────────

/// What every symbol layer has.
#[derive(Clone, Debug)]
pub struct Base {
    pub enabled: Option<bool>,
    pub opacity: Option<f64>,
    pub unit: Unit,
    /// Its draw effects (docs/adr/0226 §2); None when it has none switched on.
    pub effects: Option<Effects>,
}

/// A shadow (Gölge, İç gölge; docs/adr/0226 §2): its distance and angle
/// (degrees, clockwise from north), blur, colour and opacity, in the
/// layer's unit.
#[derive(Clone, Debug, PartialEq)]
pub struct Shadow {
    pub distance: f64,
    pub angle: f64,
    pub blur: f64,
    pub color: String,
    pub opacity: f64,
}

/// A glow (Dış parıltı, İç parıltı): its spread, blur, colour and opacity.
#[derive(Clone, Debug, PartialEq)]
pub struct Glow {
    pub spread: f64,
    pub blur: f64,
    pub color: String,
    pub opacity: f64,
}

/// A symbol layer's draw effects, each at most once; their order is fixed
/// (docs/adr/0226 §2): shadow, outer glow, the layer (blurred by `blur`),
/// inner shadow, inner glow.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effects {
    pub drop_shadow: Option<Shadow>,
    pub outer_glow: Option<Glow>,
    pub inner_shadow: Option<Shadow>,
    pub inner_glow: Option<Glow>,
    pub blur: Option<f64>,
}

impl Effects {
    fn is_empty(&self) -> bool {
        self.drop_shadow.is_none()
            && self.outer_glow.is_none()
            && self.inner_shadow.is_none()
            && self.inner_glow.is_none()
            && self.blur.is_none()
    }
}

/// A step of a geometry generator (docs/adr/0226 §1).
#[derive(Clone, Debug)]
pub enum Step {
    Centroid,
    PointOnSurface,
    /// `all`, `inner`, `first`, `last`, `ends`.
    Vertices(String),
    Boundary,
    Offset {
        distance: Option<f64>,
    },
    Extend {
        start: Option<f64>,
        end: Option<f64>,
    },
    /// `side`: `both`, `left`, `right`.
    Buffer {
        distance: Option<f64>,
        side: String,
    },
    Envelope,
    Hull,
    Circle {
        radius: Option<f64>,
    },
    Wedge {
        direction: Option<f64>,
        width: Option<f64>,
        radius: Option<f64>,
        inner: Option<f64>,
    },
    Polygon {
        sides: Option<f64>,
        radius: Option<f64>,
        rotation: Option<f64>,
    },
    Translate {
        dx: Option<f64>,
        dy: Option<f64>,
    },
    Rotate {
        angle: Option<f64>,
    },
    Scale {
        x: Option<f64>,
        y: Option<f64>,
    },
    /// A step the engine does not know: its result is empty.
    Unknown,
}

/// Geometri üretici (docs/adr/0226 §1): the object's geometry through its
/// steps, drawn with its own symbol.
#[derive(Clone, Debug)]
pub struct GeometryGenerator {
    pub base: Base,
    pub steps: Vec<Step>,
    pub symbol: Option<Symbol>,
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
    GeometryGenerator(GeometryGenerator),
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
        effects: effects(v.get("effects")),
    }
}

/// A geometry generator's steps (docs/adr/0226 §1).
pub fn steps(v: &Json) -> Vec<Step> {
    match v {
        Json::Arr(items) => items.iter().map(step).collect(),
        _ => Vec::new(),
    }
}

/// A geometry generator's step.
fn step(v: &Json) -> Step {
    let n = |key: &str| fixed::number(v.get(key));
    match v.get("kind") {
        Json::Str(k) => match k.as_str() {
            "centroid" => Step::Centroid,
            "pointOnSurface" => Step::PointOnSurface,
            "vertices" => {
                Step::Vertices(opt_str(v.get("which")).unwrap_or_else(|| "all".to_owned()))
            }
            "boundary" => Step::Boundary,
            "offset" => Step::Offset {
                distance: n("distance"),
            },
            "extend" => Step::Extend {
                start: n("start"),
                end: n("end"),
            },
            "buffer" => Step::Buffer {
                distance: n("distance"),
                side: opt_str(v.get("side")).unwrap_or_else(|| "both".to_owned()),
            },
            "envelope" => Step::Envelope,
            "hull" => Step::Hull,
            "circle" => Step::Circle {
                radius: n("radius"),
            },
            "wedge" => Step::Wedge {
                direction: n("direction"),
                width: n("width"),
                radius: n("radius"),
                inner: n("inner"),
            },
            "polygon" => Step::Polygon {
                sides: n("sides"),
                radius: n("radius"),
                rotation: n("rotation"),
            },
            "translate" => Step::Translate {
                dx: n("dx"),
                dy: n("dy"),
            },
            "rotate" => Step::Rotate { angle: n("angle") },
            "scale" => Step::Scale {
                x: n("x"),
                y: n("y"),
            },
            _ => Step::Unknown,
        },
        _ => Step::Unknown,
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
            "geometryGenerator" => Layer::GeometryGenerator(GeometryGenerator {
                base,
                steps: steps(v.get("steps")),
                symbol: symbol(v.get("symbol")),
            }),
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

// ── Renderers ──────────────────────────────────────────────────────────

/// A symbol from the library (by its index in the program's table; None:
/// the library has no such symbol) or written in place.
#[derive(Clone, Debug)]
pub enum SymbolRef {
    Library(Option<usize>),
    Inline(usize),
}

/// Whether a renderer of this kind draws every object with its one set of symbols (`symbols`): the single one, and
/// those an older file changed by the objects' values, drawn unchanged. Of any other the layer keeps its simple look.
pub fn draws_one_set(kind: &str) -> bool {
    matches!(
        kind,
        "single" | "unclassed" | "proportional" | "bivariate" | "dotDensity" | "chart"
    )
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

    /// The one set of symbols a layer's renderer draws every object with: `single`'s, or the symbols a renderer of a
    /// value's colour, size, dots or chart changed. None for any other renderer (one that chose among symbols by a
    /// value, one drawn for the whole layer, an unknown one): the layer's objects draw with its simple look.
    pub fn read_renderer(&mut self, v: &Json) -> Option<SymbolSet> {
        let Json::Str(kind) = v.get("type") else {
            return None;
        };
        (draws_one_set(kind) && matches!(v.get("symbols"), Json::Obj(_)))
            .then(|| self.read_set(v.get("symbols")))
    }
}
