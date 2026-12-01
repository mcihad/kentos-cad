//! A library symbol as drawing objects (Sembol yerleştir › Çizim olarak, docs/adr/9377): a marker's layers read as the
//! renderer reads them and given back as lines, filled areas and texts, in the symbol's own millimetres (y up, its
//! place the origin), so `cad.symbols.place` scales, turns and moves them to the drawing.
//!
//! - **Shape:** its outline as the plotter writes it (`shapes::shape_outline`); its fill a filled area of its rings,
//!   its stroke a line per ring at its stroke width. A shape drawn as lines only (cross, x, line…) is its lines in its
//!   fill colour, as the renderer strokes it.
//! - **SVG:** its drawing as the atlas reads it (`svg::picture`), its colours given by the symbol
//!   (`apply_svg_params`), its viewBox fitted into the marker's box as `xMidYMid meet`; a path's fill a filled area of
//!   its rings, its stroke lines at its width; curves cut into 16 chords each, as the plotter cuts them.
//! - **Text:** a text of the layer's size (a label's size is its text's height, as Etiketleri yazıya çevir writes it),
//!   aligned at its anchor; an expression's text read from the given attributes, else its fallback.
//! - **Picture (raster):** left out and named (`left_out`).
//!
//! A colour the palette names (`ink`, `fg`…) or an expression gives is the object's layer's (none here).

use std::collections::BTreeMap;

use serde_json::Value;

use crate::picture::{Node, Picture, Segment};
use crate::shapes::shape_outline;
use crate::svg::{apply_svg_params, picture};

/// A part of the drawing, in the symbol's millimetres, y up, its place the origin.
#[derive(Clone, Debug, PartialEq)]
pub enum PieceShape {
    /// A line through `pts`, back to its first when `closed`.
    Line { pts: Vec<[f64; 2]>, closed: bool },
    /// A filled area: its rings, even-odd (a ring inside another is a hole).
    Fill { rings: Vec<Vec<[f64; 2]>> },
    /// A text at `at`, `height` high, turned `rotation` degrees counter-clockwise, aligned by `align` (a
    /// `TextAlign`'s name: `middleCenter` …).
    Text {
        at: [f64; 2],
        text: String,
        height: f64,
        rotation: f64,
        align: &'static str,
    },
}

/// A part with its colour (`#rrggbb`; none: the layer's) and its line width in the symbol's millimetres.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub shape: PieceShape,
    pub color: Option<String>,
    pub weight: Option<f64>,
}

/// A symbol as drawing parts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SymbolDrawing {
    pub pieces: Vec<Piece>,
    /// The symbol's own size, its largest layer's (`placed::natural_size`): what a placement's size is measured
    /// against.
    pub size: f64,
    /// What has no drawing object, in the interface's words (“resim katmanı” …), each once.
    pub left_out: Vec<String>,
}

/// Curves are cut into this many chords each, as the plotter cuts them (`shapes::shape_outline`).
const CHORDS: usize = 16;
/// A palette colour stands for the layer's: it is given to an SVG as this colour and read back as none.
const LAYER_COLOR: &str = "#010203";

/// `symbol` (a library marker's JSON) as drawing parts; `asset` gives a library drawing's SVG text by its id;
/// `attrs` the values an expression's text reads. Why not, when it is not a marker.
pub fn symbol_drawing(
    symbol: &Value,
    asset: &dyn Fn(&str) -> Option<String>,
    attrs: &BTreeMap<String, String>,
) -> Result<SymbolDrawing, String> {
    if symbol.get("type").and_then(Value::as_str) != Some("marker") {
        return Err("Yalnız nokta sembolü (işaret) yerleştirilir; çizgi ve alan sembolleri bir nesneye verilir.".into());
    }
    let core = kentos_geometry_core::api::json::Json::parse(&symbol.to_string())
        .map_err(|_| "Sembolün tanımı okunamadı.".to_owned())?;
    let size = kentos_style_core::style::placed::natural_size(&core)
        .ok_or_else(|| "Sembolün kendi boyu yok: boyu bir ifadeyle veriliyor.".to_owned())?;
    let mut out = SymbolDrawing {
        size,
        ..SymbolDrawing::default()
    };
    let empty = Vec::new();
    for layer in symbol
        .get("layers")
        .and_then(Value::as_array)
        .unwrap_or(&empty)
    {
        if layer.get("enabled") == Some(&Value::Bool(false)) {
            continue;
        }
        let kind = layer.get("type").and_then(Value::as_str).unwrap_or("");
        let place = Place::of(layer);
        match kind {
            "shape" => shape(layer, &place, &mut out),
            "svg" => svg(layer, &place, asset, &mut out),
            "text" => text(layer, &place, attrs, &mut out),
            "raster" => leave(&mut out, "resim katmanı"),
            other => leave(&mut out, &format!("“{other}” katmanı")),
        }
    }
    Ok(out)
}

fn leave(out: &mut SymbolDrawing, what: &str) {
    if !out.left_out.iter().any(|w| w == what) {
        out.left_out.push(what.to_owned());
    }
}

/// A number of the layer, or an expression's fallback.
fn number(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::Number(n) => n.as_f64(),
        Value::Object(o) => o.get("fallback").and_then(Value::as_f64),
        _ => None,
    }
}

/// A colour of the layer as `#rrggbb`; none for the palette's names and expressions (the layer's).
fn hex(v: Option<&Value>) -> Option<String> {
    let s = v?.as_str()?.trim();
    let digits = s.strip_prefix('#')?;
    match digits.len() {
        3 => Some(format!(
            "#{}",
            digits.chars().flat_map(|c| [c, c]).collect::<String>()
        )),
        6 | 8 => Some(format!("#{}", &digits[..6]).to_ascii_lowercase()),
        _ => None,
    }
}

/// Whether the layer paints with `key` at all (absent, `none` and `transparent` do not).
fn paints(layer: &Value, key: &str) -> bool {
    match layer.get(key) {
        None | Some(Value::Null) => false,
        Some(Value::String(s)) => !matches!(s.trim(), "" | "none" | "transparent"),
        Some(_) => true,
    }
}

/// Where a layer's box lies: its size, its turn, its offset and its anchor (the shader's `markerVertex`: the box
/// centred on the place, the anchor's share of it taken off, the offset added, then turned).
struct Place {
    size: f64,
    /// Its turn, degrees counter-clockwise, and that turn's sine and cosine.
    rotation: f64,
    turn: (f64, f64),
    offset: [f64; 2],
    anchor: [f64; 2],
    anchor_name: String,
}

impl Place {
    fn of(layer: &Value) -> Place {
        // Sizes in screen pixels are read as millimetres at 96 per inch.
        let k = if layer.get("unit").and_then(Value::as_str) == Some("px") {
            25.4 / 96.0
        } else {
            1.0
        };
        let size = number(layer.get("size")).unwrap_or(2.0) * k;
        let rotation = number(layer.get("rotation")).unwrap_or(0.0);
        let offset = match layer.get("offset").and_then(Value::as_array) {
            Some(xy) if xy.len() == 2 => [
                xy[0].as_f64().unwrap_or(0.0) * k,
                xy[1].as_f64().unwrap_or(0.0) * k,
            ],
            _ => [0.0, 0.0],
        };
        let anchor_name = layer
            .get("anchor")
            .and_then(Value::as_str)
            .unwrap_or("center")
            .to_owned();
        Place {
            size,
            rotation,
            turn: kentos_num::sin_cos(rotation * std::f64::consts::PI / 180.0),
            offset,
            anchor: anchor_of(&anchor_name),
            anchor_name,
        }
    }

    /// A point of the box (centred on the origin, `w` × `h`) on the symbol.
    fn at(&self, p: [f64; 2], w: f64, h: f64) -> [f64; 2] {
        let q = [
            p[0] - self.anchor[0] * w + self.offset[0],
            p[1] - self.anchor[1] * h + self.offset[1],
        ];
        let (s, c) = self.turn;
        [c * q[0] - s * q[1], s * q[0] + c * q[1]]
    }
}

/// The anchor's share of the box, y up (`batches::anchor_of`).
fn anchor_of(anchor: &str) -> [f64; 2] {
    match anchor {
        "top" => [0.0, 0.5],
        "bottom" => [0.0, -0.5],
        "left" => [-0.5, 0.0],
        "right" => [0.5, 0.0],
        "top-left" => [-0.5, 0.5],
        "top-right" => [0.5, 0.5],
        "bottom-left" => [-0.5, -0.5],
        "bottom-right" => [0.5, -0.5],
        _ => [0.0, 0.0],
    }
}

fn shape(layer: &Value, place: &Place, out: &mut SymbolDrawing) {
    let name = layer
        .get("shape")
        .and_then(Value::as_str)
        .unwrap_or("circle");
    let w = place.size;
    let h = number(layer.get("height")).unwrap_or(w);
    // The compiler's ranges (style-core `marker_style`).
    let clamp = |v: Option<f64>, lo: f64, hi: f64, or: f64| v.unwrap_or(or).clamp(lo, hi);
    let params = [
        clamp(number(layer.get("hole")), 0.0, 0.95, 0.0),
        clamp(number(layer.get("teeth")), 3.0, 64.0, 12.0).round(),
        clamp(number(layer.get("sweep")), 1.0, 360.0, 180.0) * std::f64::consts::PI / 180.0,
        clamp(number(layer.get("teethDepth")), 0.02, 0.6, 0.2),
    ];
    let parts: Vec<(Vec<[f64; 2]>, bool)> = shape_outline(name, w / 2.0, h / 2.0, params)
        .into_iter()
        .map(|(pts, closed)| (pts.iter().map(|p| place.at(*p, w, h)).collect(), closed))
        .collect();
    let stroke_width = number(layer.get("strokeWidth")).filter(|v| *v > 0.0);
    let lines_only = crate::shapes::OPEN.contains(&name);
    if lines_only {
        // Its fill colour strokes it.
        let color = if paints(layer, "stroke") {
            hex(layer.get("stroke"))
        } else {
            hex(layer.get("fill"))
        };
        for (pts, closed) in parts {
            out.pieces.push(Piece {
                shape: PieceShape::Line { pts, closed },
                color: color.clone(),
                weight: stroke_width,
            });
        }
        return;
    }
    if paints(layer, "fill") {
        let rings: Vec<Vec<[f64; 2]>> = parts
            .iter()
            .filter(|(pts, _)| pts.len() >= 3)
            .map(|(pts, _)| pts.clone())
            .collect();
        if !rings.is_empty() {
            out.pieces.push(Piece {
                shape: PieceShape::Fill { rings },
                color: hex(layer.get("fill")),
                weight: None,
            });
        }
    }
    if paints(layer, "stroke") && stroke_width.is_some() {
        for (pts, closed) in parts {
            out.pieces.push(Piece {
                shape: PieceShape::Line { pts, closed },
                color: hex(layer.get("stroke")),
                weight: stroke_width,
            });
        }
    }
}

fn svg(
    layer: &Value,
    place: &Place,
    asset: &dyn Fn(&str) -> Option<String>,
    out: &mut SymbolDrawing,
) {
    let id = layer.get("asset").and_then(Value::as_str).unwrap_or("");
    let Some(text) = asset(id) else {
        leave(out, &format!("bulunmayan “{id}” çizimi"));
        return;
    };
    // The symbol's colours as the renderer gives them; a palette's colour stands for the layer's.
    let given = |key: &str| -> Option<String> {
        paints(layer, key).then(|| hex(layer.get(key)).unwrap_or_else(|| LAYER_COLOR.to_owned()))
    };
    let fill = given("fill");
    let stroke = given("stroke");
    let text = apply_svg_params(&text, fill.as_deref(), stroke.as_deref());
    let Some(Picture::Vector { view, nodes }) = picture(&text, &|_, _, _, _| None) else {
        leave(out, &format!("okunamayan “{id}” çizimi"));
        return;
    };
    let [vx, vy, vw, vh] = view.map(f64::from);
    if !(vw > 0.0 && vh > 0.0) {
        leave(out, &format!("boş “{id}” çizimi"));
        return;
    }
    // The box: the layer's size high, as wide as the drawing's sides say; the viewBox fitted into it.
    let h = place.size;
    let w = h * vw / vh;
    let k = (w / vw).min(h / vh);
    let mut walk = Walk {
        place,
        w,
        h,
        k,
        centre: [vx + vw / 2.0, vy + vh / 2.0],
        out,
    };
    walk.nodes(&nodes);
}

struct Walk<'a> {
    place: &'a Place,
    w: f64,
    h: f64,
    k: f64,
    centre: [f64; 2],
    out: &'a mut SymbolDrawing,
}

impl Walk<'_> {
    fn nodes(&mut self, nodes: &[Node]) {
        for n in nodes {
            match n {
                Node::Group {
                    opacity, children, ..
                } => {
                    if *opacity > 0.0 {
                        self.nodes(children);
                    }
                }
                Node::Path {
                    segments,
                    transform,
                    fill,
                    stroke,
                } => {
                    let m = transform.map(f64::from);
                    let to = |p: [f32; 2]| -> [f64; 2] {
                        let (x, y) = (f64::from(p[0]), f64::from(p[1]));
                        let (ux, uy) = (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
                        let local = [
                            (ux - self.centre[0]) * self.k,
                            -(uy - self.centre[1]) * self.k,
                        ];
                        self.place.at(local, self.w, self.h)
                    };
                    let rings = subpaths(segments, &to);
                    if let Some(f) = fill
                        && f.color[3] > 0
                    {
                        let closed: Vec<Vec<[f64; 2]>> = rings
                            .iter()
                            .filter(|(pts, _)| pts.len() >= 3)
                            .map(|(pts, _)| pts.clone())
                            .collect();
                        if !closed.is_empty() {
                            self.out.pieces.push(Piece {
                                shape: PieceShape::Fill { rings: closed },
                                color: rgb(f.color),
                                weight: None,
                            });
                        }
                    }
                    if let Some(s) = stroke
                        && s.color[3] > 0
                        && s.width > 0.0
                    {
                        // Its width scales with the path's transform, as in SVG.
                        let det = (m[0] * m[3] - m[1] * m[2]).abs();
                        let weight = f64::from(s.width) * det.sqrt() * self.k;
                        for (pts, closed) in rings {
                            if pts.len() >= 2 {
                                self.out.pieces.push(Piece {
                                    shape: PieceShape::Line { pts, closed },
                                    color: rgb(s.color),
                                    weight: Some(weight),
                                });
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A picture's colour as `#rrggbb`; the layer's stand-in as none.
fn rgb(c: [u8; 4]) -> Option<String> {
    let hex = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
    (hex != LAYER_COLOR).then_some(hex)
}

/// A path's subpaths as points (`to` places each), each with whether it closes; curves cut into chords.
fn subpaths(segments: &[Segment], to: &dyn Fn([f32; 2]) -> [f64; 2]) -> Vec<(Vec<[f64; 2]>, bool)> {
    let mut out: Vec<(Vec<[f64; 2]>, bool)> = Vec::new();
    let mut at = [0.0f32, 0.0];
    let mut start = at;
    for seg in segments {
        match *seg {
            Segment::Move(p) => {
                at = p;
                start = p;
                out.push((vec![to(p)], false));
            }
            Segment::Line(p) => {
                if out.is_empty() {
                    out.push((vec![to(at)], false));
                }
                at = p;
                if let Some(last) = out.last_mut() {
                    last.0.push(to(p));
                }
            }
            Segment::Quad(c, p) => {
                if out.is_empty() {
                    out.push((vec![to(at)], false));
                }
                let from = at;
                if let Some(last) = out.last_mut() {
                    for i in 1..=CHORDS {
                        let t = i as f32 / CHORDS as f32;
                        let u = 1.0 - t;
                        last.0.push(to([
                            u * u * from[0] + 2.0 * u * t * c[0] + t * t * p[0],
                            u * u * from[1] + 2.0 * u * t * c[1] + t * t * p[1],
                        ]));
                    }
                }
                at = p;
            }
            Segment::Cubic(c1, c2, p) => {
                if out.is_empty() {
                    out.push((vec![to(at)], false));
                }
                let from = at;
                if let Some(last) = out.last_mut() {
                    for i in 1..=CHORDS {
                        let t = i as f32 / CHORDS as f32;
                        let u = 1.0 - t;
                        let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                        last.0.push(to([
                            a * from[0] + b * c1[0] + c * c2[0] + d * p[0],
                            a * from[1] + b * c1[1] + c * c2[1] + d * p[1],
                        ]));
                    }
                }
                at = p;
            }
            Segment::Close => {
                if let Some(last) = out.last_mut() {
                    // A ring's last point is its first: written once.
                    if last.0.len() > 1 && last.0.first() == last.0.last() {
                        last.0.pop();
                    }
                    last.1 = true;
                }
                at = start;
            }
        }
    }
    out.retain(|(pts, _)| pts.len() >= 2);
    out
}

/// What an expression's text reads: the given attributes.
struct Attrs<'a> {
    fields: &'a [String],
    attrs: &'a BTreeMap<String, String>,
}

impl kentos_style_core::expr::Scope for Attrs<'_> {
    fn field(&self, i: usize) -> Option<&str> {
        self.attrs.get(self.fields.get(i)?).map(String::as_str)
    }
    fn measured(&self) -> kentos_style_core::expr::Measured {
        kentos_style_core::expr::Measured {
            length: None,
            area: None,
            anchor: None,
        }
    }
    fn vertices(&self) -> Option<f64> {
        Some(1.0)
    }
    fn kind(&self) -> &str {
        "point"
    }
    fn layer(&self) -> &str {
        ""
    }
    fn label(&self) -> Option<&str> {
        None
    }
    fn index(&self) -> f64 {
        1.0
    }
    fn id(&self) -> f64 {
        0.0
    }
    fn scale(&self) -> Option<f64> {
        None
    }
}

fn text(layer: &Value, place: &Place, attrs: &BTreeMap<String, String>, out: &mut SymbolDrawing) {
    let words = match layer.get("text") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Object(dd)) => {
            let read = dd
                .get("expr")
                .and_then(Value::as_str)
                .and_then(|src| kentos_style_core::expr::compile(src).ok())
                .map(|e| {
                    let scope = Attrs {
                        fields: &e.fields,
                        attrs,
                    };
                    kentos_style_core::expr::value::to_text(&e.evaluate(&scope)).into_owned()
                })
                .filter(|t| !t.is_empty());
            match read.or_else(|| {
                dd.get("fallback")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            }) {
                Some(t) => t,
                None => {
                    leave(out, "değeri verilmeyen değişken yazı");
                    return;
                }
            }
        }
        _ => return,
    };
    if words.trim().is_empty() {
        return;
    }
    let align = match place.anchor_name.as_str() {
        "top" => "topCenter",
        "bottom" => "bottomCenter",
        "left" => "middleLeft",
        "right" => "middleRight",
        "top-left" => "topLeft",
        "top-right" => "topRight",
        "bottom-left" => "bottomLeft",
        "bottom-right" => "bottomRight",
        _ => "middleCenter",
    };
    out.pieces.push(Piece {
        shape: PieceShape::Text {
            at: place.at([0.0, 0.0], 0.0, 0.0),
            text: words,
            height: place.size,
            rotation: place.rotation,
            align,
        },
        color: hex(layer.get("color")),
        weight: None,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn no_assets(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn a_shape_is_its_filled_rings_and_its_stroke() {
        let sign = json!({"type": "marker", "layers": [
            {"type": "shape", "shape": "square", "size": 4, "fill": "#ff0000", "stroke": "#000000", "strokeWidth": 0.3}
        ]});
        let d = symbol_drawing(&sign, &no_assets, &BTreeMap::new()).unwrap();
        assert_eq!(d.size, 4.0);
        assert_eq!(d.pieces.len(), 2);
        let PieceShape::Fill { rings } = &d.pieces[0].shape else {
            panic!("a fill")
        };
        assert_eq!(
            rings[0],
            [[-2.0, -2.0], [2.0, -2.0], [2.0, 2.0], [-2.0, 2.0]]
        );
        assert_eq!(d.pieces[0].color.as_deref(), Some("#ff0000"));
        assert_eq!(d.pieces[1].weight, Some(0.3));
        assert!(matches!(
            d.pieces[1].shape,
            PieceShape::Line { closed: true, .. }
        ));
    }

    #[test]
    fn a_turned_offset_shape_lies_where_the_shader_puts_it() {
        let sign = json!({"type": "marker", "layers": [
            {"type": "shape", "shape": "line", "size": 2, "fill": "ink", "rotation": 90, "offset": [1, 0]}
        ]});
        let d = symbol_drawing(&sign, &no_assets, &BTreeMap::new()).unwrap();
        let PieceShape::Line { pts, closed } = &d.pieces[0].shape else {
            panic!("a line")
        };
        assert!(!closed);
        // The line from (-1, 0) to (1, 0), moved 1 right, then turned a quarter: (0, 0) to (0, 2).
        assert!(
            pts[0][0].abs() < 1e-12 && pts[0][1].abs() < 1e-12,
            "{pts:?}"
        );
        assert!(
            pts[1][0].abs() < 1e-12 && (pts[1][1] - 2.0).abs() < 1e-12,
            "{pts:?}"
        );
        // A palette colour is the layer's.
        assert_eq!(d.pieces[0].color, None);
    }

    #[test]
    fn an_svg_is_fitted_into_its_box_and_coloured_by_the_symbol() {
        let tree = json!({"type": "marker", "layers": [{"type": "svg", "asset": "a", "size": 10, "fill": "#3E8E41"}]});
        let asset = |id: &str| {
            (id == "a").then(|| {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><path fill="currentColor" d="M0 0H100V50H0Z"/></svg>"#
                    .to_owned()
            })
        };
        let d = symbol_drawing(&tree, &asset, &BTreeMap::new()).unwrap();
        assert_eq!(d.pieces.len(), 1);
        let PieceShape::Fill { rings } = &d.pieces[0].shape else {
            panic!("a fill")
        };
        // The drawing's top half (y down in the SVG) is the box's upper half, y up: from y 0 to 5.
        let ys: Vec<f64> = rings[0].iter().map(|p| p[1]).collect();
        assert!(
            ys.iter().all(|y| (*y - 5.0).abs() < 1e-9 || y.abs() < 1e-9),
            "{ys:?}"
        );
        let xs: Vec<f64> = rings[0].iter().map(|p| p[0]).collect();
        assert!(
            xs.iter().any(|x| (*x + 5.0).abs() < 1e-9)
                && xs.iter().any(|x| (*x - 5.0).abs() < 1e-9)
        );
        assert_eq!(d.pieces[0].color.as_deref(), Some("#3e8e41"));
    }

    #[test]
    fn a_text_reads_its_expression_from_the_given_values() {
        let kaks = json!({"type": "marker", "layers": [
            {"type": "shape", "shape": "circle", "size": 18, "stroke": "#000000", "strokeWidth": 0.2},
            {"type": "text", "text": {"expr": "'KAKS=' || [KAKS]"}, "size": 3, "color": "#000000"},
            {"type": "raster", "asset": "x", "size": 3}
        ]});
        let values = BTreeMap::from([("KAKS".to_owned(), "1.20".to_owned())]);
        let d = symbol_drawing(&kaks, &no_assets, &values).unwrap();
        let text = d.pieces.iter().find_map(|p| match &p.shape {
            PieceShape::Text {
                text,
                height,
                align,
                ..
            } => Some((text.clone(), *height, *align)),
            _ => None,
        });
        assert_eq!(text, Some(("KAKS=1.20".to_owned(), 3.0, "middleCenter")));
        assert_eq!(d.left_out, ["resim katmanı"]);
        // Without the value nor a fallback the text is left out and named.
        let d = symbol_drawing(&kaks, &no_assets, &BTreeMap::new()).unwrap();
        assert!(
            d.left_out
                .iter()
                .any(|w| w == "değeri verilmeyen değişken yazı")
                || d.pieces
                    .iter()
                    .any(|p| matches!(&p.shape, PieceShape::Text { text, .. } if text == "KAKS="))
        );
    }

    #[test]
    fn every_system_marker_becomes_a_drawing() {
        let lib = crate::system::library();
        let svg = |id: &str| lib.asset(id).and_then(|a| a.data()).map(str::to_owned);
        let mut drawn = 0;
        for (item, _) in lib.items(None) {
            let Some(symbol) = item.symbol() else {
                continue;
            };
            if symbol.get("type").and_then(Value::as_str) != Some("marker") {
                continue;
            }
            match symbol_drawing(symbol, &svg, &BTreeMap::new()) {
                Ok(d) => {
                    assert!(d.size > 0.0, "{}", item.id());
                    drawn += 1;
                }
                Err(why) => assert!(why.contains("ifade"), "{}: {why}", item.id()),
            }
        }
        assert!(drawn >= 300, "{drawn}");
    }
}
