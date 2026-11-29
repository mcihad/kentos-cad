//! A layer's look as a MapLibre GL style, version 8 (docs/adr/0560, plan/gis.md CBS-17): a style's `fill`, `line`,
//! `circle` and `symbol` layers over the source the layer's objects are in, written from KentOS's renderers
//! (`single`, `categorized`, `graduated`, `rules`) and read back into them. A categorized or graduated renderer whose
//! classes draw alike in structure becomes one style layer per symbol layer with `match` and `step` expressions in
//! its paint values; one whose classes differ (a width in metres, a dash, another symbol layer count) becomes one
//! style layer per class with a `filter`. Rules become filters, nested rules the parent's filter and the child's,
//! an ELSE rule the negation of its elders. What KentOS's style has and a MapLibre style has not (a hatch, a gradient,
//! a pattern, a marker line, an SVG or text marker, a shape but the circle, a data-defined value, an expression the
//! filter grammar cannot say) is named, never dropped in silence; read back, what MapLibre has and KentOS has not (a
//! zoom curve, a `case`, a label, a `fill-extrusion`) is named too.
//!
//! Units: a size in paper millimetres goes out in CSS pixels at 96 dpi (1 mm = 96/25.4 px; MapLibre has no paper
//! unit); screen pixels stay pixels; metres become a width that grows with the zoom (`interpolate`, exponential base
//! 2, the metre's length at the equator in Web Mercator, 512-pixel tiles), read back as metres. Scale denominators go
//! out as zoom levels at the OGC standard rendering pixel (0.28 mm), as SLD's do (docs/adr/0516). The style is
//! written for a GeoJSON or vector tile source; its fields are the objects' attributes, KentOS's `[Ad]` MapLibre's
//! `["get", "Ad"]`.

use std::fmt::Write as _;

use kentos_num::pow;
use serde_json::{Map, Value, json};

pub use kentos_formats::sld::Kinds;
use kentos_formats::sld::{
    Filter, Lit, Op, colour, colour_with, field_of, filter_text, num, parse_filter, round3,
};

mod colour;
mod heat;
mod icons;
mod labels;
mod zoom;
// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
mod read;
mod read_values;
mod write;
pub use read::*;
pub use read_values::*;
pub use write::*;

use colour::css_in;
pub use icons::SpriteIcon;
use zoom::{METRES_PER_PX_Z0, TOP_ZOOM, scale_of_zoom, zoom_of_scale};

/// CSS pixels in a millimetre at 96 dpi.
pub const PX_PER_MM: f64 = 96.0 / 25.4;

/// What the writer made: the style, what it could not say, the classes and rules written and the style layers.
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    pub json: String,
    pub lost: Vec<String>,
    /// Classes and rules written (a single symbol is one).
    pub rules: usize,
    /// Style layers written.
    pub layers: usize,
    /// The ids of the layers that had no style layer to write.
    pub empty: Vec<String>,
    /// The sprite's icons the style names (docs/adr/0635 §9): its host draws them into the sprite.
    pub icons: Vec<SpriteIcon>,
    /// The label style layers written (docs/adr/0635 §1).
    pub labels: usize,
}

/// A KentOS layer as the writer takes it.
pub struct LayerIn<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub renderer: &'a Value,
    pub kinds: Kinds,
    /// The layer's own opacity (Katman çizimi), multiplied into its symbols'.
    pub opacity: f64,
    /// The style's source this layer's objects are in.
    pub source: &'a str,
    /// The vector tile layer of the source, when it is a vector source.
    pub source_layer: Option<&'a str>,
    /// The style's `label` (one label), when the layer has it.
    pub label: Option<&'a Value>,
    /// The layer's `labels` (how it is labelled), when it has them.
    pub labels: Option<&'a Value>,
}

fn round4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

/// A number as JSON: an integral one without a fraction.
fn n(v: f64) -> Value {
    if v == v.trunc() && v.abs() < 1e15 {
        json!(v as i64)
    } else {
        json!(v)
    }
}

// ─── Expressions ──────────────────────────────────────────────────────────────────────────────────────

fn as_num(f: &str) -> Value {
    json!(["to-number", ["get", f]])
}

fn as_text(f: &str) -> Value {
    json!(["to-string", ["get", f]])
}

fn has(f: &str) -> Value {
    json!(["has", f])
}

fn head(v: &Value) -> Option<&str> {
    v.as_array()?.first()?.as_str()
}

/// `all` of the parts: nested `all`s spliced, a `has` said twice said once, one part alone, none no filter.
fn all_of(parts: Vec<Value>) -> Option<Value> {
    let mut flat: Vec<Value> = Vec::new();
    for p in parts {
        let inner: Vec<Value> = match (head(&p), p.as_array()) {
            (Some("all"), Some(a)) => a[1..].to_vec(),
            _ => vec![p],
        };
        for q in inner {
            if head(&q) == Some("has") && flat.contains(&q) {
                continue;
            }
            flat.push(q);
        }
    }
    match flat.len() {
        0 => None,
        1 => flat.pop(),
        _ => {
            let mut a = vec![json!("all")];
            a.extend(flat);
            Some(Value::Array(a))
        }
    }
}

fn any_of(parts: Vec<Value>) -> Value {
    if parts.len() == 1 {
        return parts.into_iter().next().unwrap_or(Value::Null);
    }
    let mut a = vec![json!("any")];
    a.extend(parts);
    Value::Array(a)
}

fn op_name(op: Op) -> &'static str {
    match op {
        Op::Eq => "==",
        Op::Ne => "!=",
        Op::Lt => "<",
        Op::Le => "<=",
        Op::Gt => ">",
        Op::Ge => ">=",
    }
}

/// A LIKE pattern as an expression over the field's text, for the shapes it has as a prefix, a suffix, a
/// containment and an exact text; others (a wildcard inside, `_`) none.
fn like_expr(field: &str, pattern: &str) -> Option<Value> {
    let (start, rest) = match pattern.strip_prefix('%') {
        Some(r) => (true, r),
        None => (false, pattern),
    };
    let (end, body) = match rest.strip_suffix('%') {
        Some(b) => (true, b),
        None => (false, rest),
    };
    if body.contains(['%', '_', '\\']) || body.is_empty() {
        return None;
    }
    let text = as_text(field);
    let len = body.chars().count();
    let test = match (start, end) {
        (false, false) => json!(["==", text, body]),
        (false, true) => json!(["==", ["slice", text, 0, len], body]),
        (true, true) => json!(["!=", ["index-of", body, text], -1]),
        (true, false) => json!(["==", ["slice", text, ["-", ["length", text], len]], body]),
    };
    Some(json!(["all", has(field), test]))
}

/// A filter as a MapLibre expression, or none when the expression language cannot say it (a LIKE pattern with a
/// wildcard inside).
fn expr(f: &Filter) -> Option<Value> {
    Some(match f {
        Filter::Cmp(op, field, Lit::Num(x)) => {
            json!(["all", has(field), [op_name(*op), as_num(field), n(*x)]])
        }
        Filter::Cmp(op, field, Lit::Text(s)) => {
            json!(["all", has(field), [op_name(*op), as_text(field), s]])
        }
        Filter::Between(field, a, b) => json!([
            "all",
            has(field),
            [">=", as_num(field), n(*a)],
            ["<=", as_num(field), n(*b)]
        ]),
        Filter::Null(field) => json!(["any", ["!", has(field)], ["==", as_text(field), ""]]),
        Filter::Like(field, p) => like_expr(field, p)?,
        Filter::And(parts) => {
            let list: Option<Vec<Value>> = parts.iter().map(expr).collect();
            all_of(list?).unwrap_or(json!(true))
        }
        Filter::Or(parts) => {
            let list: Option<Vec<Value>> = parts.iter().map(expr).collect();
            any_of(list?)
        }
        Filter::Not(inner) => match &**inner {
            Filter::Null(field) => json!(["all", has(field), ["!=", as_text(field), ""]]),
            other => json!(["!", expr(other)?]),
        },
    })
}

// ─── Colours and lengths ──────────────────────────────────────────────────────────────────────────────

/// A colour and its opacity as CSS: `#rrggbb`, or `rgba(r,g,b,a)` when it is not opaque.
fn css_rgba(rgb: &str, a: f64) -> String {
    if a >= 0.9995 {
        return rgb.to_owned();
    }
    let h = &rgb[1..];
    let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
    format!(
        "rgba({},{},{},{})",
        c(0),
        c(2),
        c(4),
        num(round3(a.clamp(0.0, 1.0)))
    )
}

/// A colour as CSS: a theme colour (`fg`, `fg-dim`, `ink`, `paper`, `label`) the paper's, as a sheet prints it
/// (docs/adr/0312 §5), any other as it is.
fn css(v: &Value) -> Option<String> {
    let text = v.as_str()?;
    let (rgb, a) = colour(&json!(kentos_contracts::print_color(text)))?;
    Some(css_rgba(&rgb, a))
}

/// A size in a layer's unit as the style draws it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Len {
    Px(f64),
    Metres(f64),
}

impl Len {
    fn of(v: f64, unit: &str) -> Len {
        match unit {
            "m" => Len::Metres(v),
            "px" => Len::Px(v),
            _ => Len::Px(v * PX_PER_MM),
        }
    }

    fn scaled(self, k: f64) -> Len {
        match self {
            Len::Px(p) => Len::Px(p * k),
            Len::Metres(m) => Len::Metres(m * k),
        }
    }

    fn zoomy(self) -> bool {
        matches!(self, Len::Metres(_))
    }

    fn json(self) -> Value {
        match self {
            Len::Px(p) => n(round4(p)),
            Len::Metres(m) => {
                // Exponential base 2 between two stops grows as 2^zoom exactly: the metre's pixels at every zoom.
                let w0 = m / METRES_PER_PX_Z0;
                json!([
                    "interpolate",
                    ["exponential", 2],
                    ["zoom"],
                    0,
                    w0,
                    TOP_ZOOM as i64,
                    w0 * pow(2.0, TOP_ZOOM)
                ])
            }
        }
    }
}

/// A fixed value of a symbol layer's property, or why not.
fn fixed<'a>(layer: &'a Value, key: &str, lost: &mut Vec<String>, what: &str) -> Option<&'a Value> {
    let v = layer.get(key)?;
    if v.is_object() && v.get("expr").is_some() {
        let fallback = v.get("fallback").filter(|f| !f.is_null());
        lost.push(match fallback {
            Some(_) => format!(
                "{what}: “{key}” bir ifadeyle (veriye göre); MapLibre stiline yedek değeri yazıldı"
            ),
            None => {
                format!("{what}: “{key}” bir ifadeyle (veriye göre); MapLibre stiline yazılamadı")
            }
        });
        return fallback;
    }
    (!v.is_null()).then_some(v)
}

thread_local! {
    /// The zoom a zoom curve is read at: the drawing's scale's (`renderer_of_at`); 1:1000's when none is given.
    static REFERENCE_ZOOM: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
}

fn reference_zoom() -> f64 {
    REFERENCE_ZOOM
        .with(std::cell::Cell::get)
        .unwrap_or_else(|| zoom_of_scale(1000.0))
}

/// A zoom curve's (`["interpolate", kind, ["zoom"], z, v, …]`) value at `z`: a stop's when `z` is at or beyond the
/// ends, else the two stops' values interpolated as the curve says (linear, or exponential by its base); values that
/// are expressions of one shape are interpolated number by number, others take the lower stop's.
fn curve_at(a: &[Value], z: f64) -> Option<Value> {
    let stops: Vec<(f64, &Value)> = a
        .get(3..)?
        .chunks(2)
        .filter_map(|c| Some((c.first()?.as_f64()?, c.get(1)?)))
        .collect();
    let first = stops.first()?;
    let last = stops.last()?;
    if z <= first.0 {
        return Some(first.1.clone());
    }
    if z >= last.0 {
        return Some(last.1.clone());
    }
    let i = stops.iter().rposition(|(s, _)| *s <= z)?;
    let ((z0, v0), (z1, v1)) = (stops[i], stops[i + 1]);
    let kind = a[1].as_array();
    let base = match kind.and_then(|k| k.first()).and_then(Value::as_str) {
        Some("exponential") => kind
            .and_then(|k| k.get(1))
            .and_then(Value::as_f64)
            .unwrap_or(1.0),
        _ => 1.0,
    };
    let t = if (base - 1.0).abs() < 1e-12 {
        (z - z0) / (z1 - z0)
    } else {
        (pow(base, z - z0) - 1.0) / (pow(base, z1 - z0) - 1.0)
    };
    Some(blend(v0, v1, t))
}

fn blend(a: &Value, b: &Value, t: f64) -> Value {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap_or(0.0), y.as_f64().unwrap_or(0.0));
            json!(round8(x + (y - x) * t))
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            Value::Array(x.iter().zip(y).map(|(p, q)| blend(p, q, t)).collect())
        }
        _ => a.clone(),
    }
}

/// `renderer_of` with zoom curves read at the drawing's scale `denominator` (1:N).
pub fn renderer_of_at(layers: &[&StyleLayer], denominator: f64) -> Result<Read, String> {
    let z = (denominator.is_finite() && denominator > 0.0).then(|| zoom_of_scale(denominator));
    let before = REFERENCE_ZOOM.with(|r| r.replace(z));
    let read = renderer_of(layers);
    REFERENCE_ZOOM.with(|r| r.set(before));
    read
}

fn round8(v: f64) -> f64 {
    (v * 1e8).round() / 1e8
}

// ─── Symbols ──────────────────────────────────────────────────────────────────────────────────────────

/// A style layer in the making: what a symbol layer of KentOS draws, in MapLibre's properties.
#[derive(Clone, Debug, PartialEq)]
struct Sl {
    /// MapLibre's layer type: `fill`, `line`, `circle`.
    kind: &'static str,
    /// The symbol it belongs to: `fill`, `line`, `marker`.
    symbol: &'static str,
    paint: Vec<(&'static str, Value)>,
    layout: Vec<(&'static str, Value)>,
    /// A width in metres: its value is a zoom expression, which no data expression can hold.
    zoomy: bool,
    /// What the style layer's metadata carries besides the layer and the symbol (the font a text marker names).
    meta: Vec<(&'static str, Value)>,
}

/// A colour of a symbol layer as the style says it: its CSS colour, or, data-defined by a field, `to-color` of the
/// field with the fixed (or black) colour as its fallback; another expression's fallback is written and said.
fn colour_value(layer: &Value, key: &str, lost: &mut Vec<String>, what: &str) -> Option<Value> {
    if let Some(v) = layer.get(key)
        && let Some(e) = v.get("expr").and_then(Value::as_str)
        && let Some(f) = field_of(e)
    {
        let fallback = v.get("fallback").and_then(css);
        if fallback.is_none() {
            lost.push(format!(
                "{what}: “{key}” [{f}] alanının değeri; yedek renk yok, MapLibre stiline siyah yedekle yazıldı"
            ));
        }
        return Some(json!([
            "to-color",
            ["get", f],
            fallback.unwrap_or_else(|| "#000000".into())
        ]));
    }
    fixed(layer, key, lost, what).and_then(css).map(Value::from)
}

/// The opacity of a symbol layer: its symbol's and its own.
fn opacity_of(layer: &Value, sym: f64, lost: &mut Vec<String>, what: &str) -> f64 {
    if layer
        .get("effects")
        .and_then(Value::as_array)
        .is_some_and(|e| !e.is_empty())
    {
        lost.push(format!(
            "{what}: katmanın çizim efektleri MapLibre stiline yazılmadı"
        ));
    }
    sym * layer
        .get("opacity")
        .and_then(Value::as_f64)
        .map_or(1.0, |o| o.clamp(0.0, 1.0))
}

fn fill_sl(layer: &Value, sym: f64, lost: &mut Vec<String>, what: &str) -> Option<Sl> {
    let Some(color) = colour_value(layer, "color", lost, what) else {
        lost.push(format!("{what}: dolgunun rengi CSS renklerinden değil"));
        return None;
    };
    let opacity = opacity_of(layer, sym, lost, what);
    Some(Sl {
        kind: "fill",
        symbol: "fill",
        paint: vec![
            ("fill-color", json!(color)),
            ("fill-opacity", n(round3(opacity))),
        ],
        layout: vec![],
        zoomy: false,
        meta: vec![],
    })
}

fn line_sl(
    layer: &Value,
    symbol: &'static str,
    sym: f64,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<Sl> {
    let unit = layer.get("unit").and_then(Value::as_str).unwrap_or("mm");
    let Some(color) = colour_value(layer, "color", lost, what) else {
        lost.push(format!("{what}: çizginin rengi CSS renklerinden değil"));
        return None;
    };
    let width = fixed(layer, "width", lost, what)
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    // A hairline is one pixel, as KentOS draws it.
    let w = if width <= 0.0 {
        Len::Px(1.0)
    } else {
        Len::of(width, unit)
    };
    let cap = match layer.get("cap").and_then(Value::as_str).unwrap_or("butt") {
        "round" => "round",
        "square" => "square",
        _ => "butt",
    };
    let join = match layer.get("join").and_then(Value::as_str).unwrap_or("miter") {
        "round" => "round",
        "bevel" => "bevel",
        _ => "miter",
    };
    if layer
        .get("rings")
        .and_then(Value::as_str)
        .is_some_and(|r| r != "all")
    {
        lost.push(format!(
            "{what}: kenar çizgisinin halka seçimi MapLibre stiline yazılmadı"
        ));
    }
    for (key, words) in [
        ("offset", "paralel kaydırması"),
        ("wave", "dalgası"),
        ("blur", "yumuşak kenarı"),
        ("shift", "gölge kaydırması"),
        ("dashOffset", "kesik başlangıcı"),
    ] {
        if layer
            .get(key)
            .is_some_and(|v| !v.is_null() && v != &json!(0))
        {
            lost.push(format!(
                "{what}: çizginin {words} MapLibre stiline yazılmadı"
            ));
        }
    }
    let opacity = opacity_of(layer, sym, lost, what);
    let mut paint = vec![
        ("line-color", json!(color)),
        ("line-width", w.json()),
        ("line-opacity", n(round3(opacity))),
    ];
    // MapLibre's dashes are in widths of the line.
    let dash: Vec<f64> = layer
        .get("dash")
        .and_then(Value::as_array)
        .map(|d| d.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default();
    if !dash.is_empty() {
        let unit_width = if width > 0.0 {
            Some(width)
        } else {
            match unit {
                "px" => Some(1.0),
                "mm" => Some(1.0 / PX_PER_MM),
                _ => None,
            }
        };
        match unit_width {
            Some(uw) => {
                let ratios: Vec<Value> = dash.iter().map(|d| n(round3(d / uw))).collect();
                paint.push(("line-dasharray", Value::Array(ratios)));
            }
            None => lost.push(format!(
                "{what}: kesikler çizgi kalınlığına oranlanamadı (kalınlık sıfır, birim metre); sürekli çizgi yazıldı"
            )),
        }
    }
    Some(Sl {
        kind: "line",
        symbol,
        paint,
        layout: vec![("line-cap", json!(cap)), ("line-join", json!(join))],
        zoomy: w.zoomy(),
        meta: vec![],
    })
}

/// A text marker as a `symbol` layer: its character as `text-field`, its size in `text-size`; the glyph server's font
/// (Noto Sans) draws it, the font the marker names rides in the layer's metadata.
fn text_sl(layer: &Value, sym: f64, lost: &mut Vec<String>, what: &str) -> Option<Sl> {
    let text = match layer.get("text") {
        Some(t) if t.get("expr").is_some() => {
            lost.push(format!(
                "{what}: yazı işaretinin metni bir ifadeyle (veriye göre); MapLibre stiline yedek değeri yazıldı"
            ));
            t.get("fallback").and_then(Value::as_str).unwrap_or("")
        }
        Some(t) => t.as_str().unwrap_or(""),
        None => "",
    };
    if text.is_empty() {
        lost.push(format!(
            "{what}: yazı işaretinin metni boş; MapLibre stiline yazılmadı"
        ));
        return None;
    }
    let unit = layer.get("unit").and_then(Value::as_str).unwrap_or("mm");
    let size = fixed(layer, "size", lost, what)
        .and_then(Value::as_f64)
        .unwrap_or(2.0);
    let bold = layer
        .get("weight")
        .and_then(Value::as_f64)
        .is_some_and(|w| w >= 600.0);
    let italic = layer.get("italic") == Some(&Value::Bool(true));
    if bold && italic {
        lost.push(format!(
            "{what}: yazı işaretinin kalın ve eğik biçimi birlikte MapLibre'nin harf yığınında yok; kalın yazıldı"
        ));
    }
    let font = layer.get("font").and_then(Value::as_str);
    if let Some(f) = font {
        lost.push(format!(
            "{what}: yazı işaretinin “{f}” yazı tipi MapLibre'nin harf sunucusunda (Noto Sans) bulunmayabilir; simge yazı tipleri ve özel karakterler çizilmeyebilir"
        ));
    }
    let opacity = opacity_of(layer, sym, lost, what);
    let mut paint = vec![
        (
            "text-color",
            colour_value(layer, "color", lost, what).unwrap_or_else(|| json!("#000000")),
        ),
        ("text-opacity", n(round3(opacity))),
    ];
    if let Some(h) = layer.get("halo").filter(|h| h.is_object())
        && let Some(c) = h.get("color").and_then(css)
    {
        let w = h.get("width").and_then(Value::as_f64).unwrap_or(0.0);
        if w > 0.0 {
            paint.push(("text-halo-color", json!(c)));
            paint.push(("text-halo-width", Len::of(w, unit).json()));
        }
    }
    let mut layout = vec![
        ("text-field", json!(text)),
        (
            "text-font",
            json!([match (bold, italic) {
                (true, _) => "Noto Sans Bold",
                (false, true) => "Noto Sans Italic",
                _ => "Noto Sans Regular",
            }]),
        ),
        ("text-size", Len::of(size, unit).json()),
        ("text-allow-overlap", json!(true)),
        ("text-ignore-placement", json!(true)),
    ];
    if let Some(r) = fixed(layer, "rotation", lost, what)
        .and_then(Value::as_f64)
        .filter(|r| *r != 0.0)
    {
        // MapLibre turns the text clockwise, KentOS counter-clockwise.
        layout.push(("text-rotate", n(round4(-r))));
    }
    let mut meta = Vec::new();
    if let Some(f) = font {
        meta.push(("kentos:font", json!(f)));
    }
    Some(Sl {
        kind: "symbol",
        symbol: "marker",
        paint,
        layout,
        zoomy: false,
        meta,
    })
}

fn marker_sl(layer: &Value, sym: f64, lost: &mut Vec<String>, what: &str) -> Option<Sl> {
    let t = layer.get("type").and_then(Value::as_str).unwrap_or("");
    if t == "text" {
        return text_sl(layer, sym, lost, what);
    }
    if t == "svg" {
        lost.push(format!(
            "{what}: SVG işareti MapLibre stiline yazılmadı (`icon-image` bir sprite ister, bir stil dosyası sprite taşımaz)"
        ));
        return None;
    }
    if t != "shape" {
        lost.push(format!(
            "{what}: “{t}” işareti MapLibre stiline yazılmadı (şekil işaretleri daire, yazı işaretleri `symbol` katmanı olarak yazılır)"
        ));
        return None;
    }
    let shape = layer
        .get("shape")
        .and_then(Value::as_str)
        .unwrap_or("circle");
    let unit = layer.get("unit").and_then(Value::as_str).unwrap_or("mm");
    // A ring is a circle with no fill: the circle layer says it. Another shape is a sprite's icon, in pixels.
    let icon_shape = shape != "circle" && shape != "ring";
    if icon_shape && unit == "m" {
        lost.push(format!(
            "{what}: metre boylu “{shape}” şekli sprite'ın piksel simgesi olamaz; daire yazıldı"
        ));
    }
    let size = fixed(layer, "size", lost, what)
        .and_then(Value::as_f64)
        .unwrap_or(2.0);
    let radius = Len::of(size, unit).scaled(0.5);
    let fill = colour_value(layer, "fill", lost, what);
    let stroke = colour_value(layer, "stroke", lost, what);
    let stroke_width = layer
        .get("strokeWidth")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let sw = Len::of(stroke_width, unit);
    for (key, words) in [("offset", "kaydırması"), ("hole", "deliği")] {
        let moved = layer.get(key).is_some_and(|v| match v {
            Value::Array(a) => a.iter().any(|x| x.as_f64().is_some_and(|x| x != 0.0)),
            Value::Number(x) => x.as_f64().is_some_and(|x| x != 0.0),
            _ => false,
        });
        if moved {
            lost.push(format!(
                "{what}: işaretin {words} MapLibre stiline yazılmadı"
            ));
        }
    }
    if layer.get("height").is_some_and(|v| !v.is_null()) {
        lost.push(format!(
            "{what}: işaretin yüksekliği MapLibre stiline yazılmadı"
        ));
    }
    let opacity = opacity_of(layer, sym, lost, what);
    if icon_shape && unit != "m" {
        return Some(icon_sl(
            layer,
            shape,
            size,
            unit,
            stroke_width,
            opacity,
            lost,
            what,
        ));
    }
    let (circle_color, circle_opacity) = match fill {
        Some(c) => (c, opacity),
        None => (json!("#000000"), 0.0),
    };
    let (stroke_color, stroke_opacity, stroke_w) = match stroke {
        Some(c) => (c, opacity, sw),
        None => (json!("#000000"), 0.0, Len::Px(0.0)),
    };
    Some(Sl {
        kind: "circle",
        symbol: "marker",
        paint: vec![
            ("circle-radius", radius.json()),
            ("circle-color", json!(circle_color)),
            ("circle-opacity", n(round3(circle_opacity))),
            ("circle-stroke-color", json!(stroke_color)),
            ("circle-stroke-width", stroke_w.json()),
            ("circle-stroke-opacity", n(round3(stroke_opacity))),
        ],
        layout: vec![],
        zoomy: radius.zoomy() || stroke_w.zoomy(),
        meta: vec![],
    })
}

/// A colour of a marker as the sprite draws it: `#rrggbb(aa)` (a theme name the paper's), or none; an expression is
/// said and its fallback taken.
fn icon_colour(layer: &Value, key: &str, lost: &mut Vec<String>, what: &str) -> Option<String> {
    let v = layer.get(key)?;
    let text = match v {
        Value::String(t) => t.clone(),
        Value::Object(o) => {
            lost.push(format!(
                "{what}: işaretin “{key}” rengi bir ifadeyle (veriye göre); sprite'ın simgesi yedek rengiyle çizildi"
            ));
            o.get("fallback")?.as_str()?.to_owned()
        }
        _ => return None,
    };
    colour(&json!(kentos_contracts::print_color(&text))).map(|(rgb, a)| colour_with(&rgb, Some(a)))
}

/// A shape marker as a `symbol` layer of a sprite's icon (docs/adr/0635 §9).
#[allow(clippy::too_many_arguments)]
fn icon_sl(
    layer: &Value,
    shape: &str,
    size: f64,
    unit: &str,
    stroke_width: f64,
    opacity: f64,
    lost: &mut Vec<String>,
    what: &str,
) -> Sl {
    let px = |v: f64| match Len::of(v, unit) {
        Len::Px(p) | Len::Metres(p) => p,
    };
    let fill = icon_colour(layer, "fill", lost, what);
    let stroke = icon_colour(layer, "stroke", lost, what);
    let icon = icons::icon(shape, px(size), fill, stroke, px(stroke_width));
    let mut layout = vec![
        ("icon-image", json!(icon.id)),
        ("icon-allow-overlap", json!(true)),
        ("icon-ignore-placement", json!(true)),
    ];
    if let Some(r) = fixed(layer, "rotation", lost, what)
        .and_then(Value::as_f64)
        .filter(|r| *r != 0.0)
    {
        // MapLibre turns the icon clockwise, KentOS counter-clockwise.
        layout.push(("icon-rotate", n(round4(-r))));
    }
    Sl {
        kind: "symbol",
        symbol: "marker",
        paint: vec![("icon-opacity", n(round3(opacity)))],
        layout,
        zoomy: false,
        meta: vec![("kentos:marker", icons::metadata(&icon))],
    }
}

/// A symbol's style layers, `key` the symbol's class (`fill`, `line`, `marker`).
fn symbol_sls(
    sym: &Value,
    key: &'static str,
    layer_opacity: f64,
    lost: &mut Vec<String>,
    what: &str,
) -> Vec<Sl> {
    let mut out = Vec::new();
    let opacity = layer_opacity
        * sym
            .get("opacity")
            .and_then(Value::as_f64)
            .map_or(1.0, |o| o.clamp(0.0, 1.0));
    if sym
        .get("effects")
        .and_then(Value::as_array)
        .is_some_and(|e| !e.is_empty())
    {
        lost.push(format!(
            "{what}: simgenin çizim efektleri MapLibre stiline yazılmadı"
        ));
    }
    let layers = sym
        .get("layers")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for layer in &layers {
        if layer.get("enabled") == Some(&Value::Bool(false)) {
            continue;
        }
        let t = layer.get("type").and_then(Value::as_str).unwrap_or("");
        let made = match (key, t) {
            ("fill", "simpleFill") => fill_sl(layer, opacity, lost, what),
            ("fill", "simpleLine") => line_sl(layer, "fill", opacity, lost, what),
            ("line", "simpleLine") => line_sl(layer, "line", opacity, lost, what),
            ("marker", _) => marker_sl(layer, opacity, lost, what),
            (_, other) => {
                let words = match other {
                    "hatchFill" => "tarama dolgusu",
                    "gradientFill" => "degrade dolgu (MapLibre'de degrade dolgu yok)",
                    "patternFill" => {
                        "nokta deseni dolgusu (`fill-pattern` bir sprite ister, bir stil dosyası sprite taşımaz)"
                    }
                    "imageFill" => "resim dolgusu",
                    "markerLine" => "işaretli çizgi",
                    "geometryGenerator" => "geometri üretici",
                    "centroidMarker" => "merkez işareti",
                    "simpleFill" => "dolgu (çizgi simgesinde)",
                    _ => "katman",
                };
                lost.push(format!("{what}: {words} MapLibre stiline yazılmadı"));
                None
            }
        };
        out.extend(made);
    }
    out
}

/// What a layer's symbols are written for: the geometry its objects have and its opacity.
#[derive(Clone, Copy)]
struct Cx {
    kinds: Kinds,
    opacity: f64,
}

/// A symbol set's style layers for the kinds asked, its library references through `library`.
fn set_sls(
    set: Option<&Value>,
    cx: Cx,
    library: &dyn Fn(&str) -> Option<Value>,
    lost: &mut Vec<String>,
    what: &str,
) -> Vec<Sl> {
    let Some(set) = set else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (key, on) in [
        ("fill", cx.kinds.area),
        ("line", cx.kinds.line),
        ("marker", cx.kinds.point),
    ] {
        if !on {
            continue;
        }
        let Some(sym) = set.get(key) else {
            continue;
        };
        let sym = match sym.get("ref").and_then(Value::as_str) {
            Some(id) => match library(id) {
                Some(s) => s,
                None => {
                    lost.push(format!(
                        "{what}: kitaplıkta olmayan “{id}” simgesi yazılmadı"
                    ));
                    continue;
                }
            },
            None => sym.clone(),
        };
        let key: &'static str = match key {
            "fill" => "fill",
            "line" => "line",
            _ => "marker",
        };
        out.extend(symbol_sls(&sym, key, cx.opacity, lost, what));
    }
    out
}

// ─── Variants and the style layers ────────────────────────────────────────────────────────────────────

/// What draws together: a class's or a rule's style layers, where it draws.
struct Variant {
    label: String,
    test: Option<Filter>,
    sls: Vec<Sl>,
    min_zoom: Option<f64>,
    max_zoom: Option<f64>,
}

struct Emit<'a> {
    layer: &'a LayerIn<'a>,
    /// More than one kind of object: each style layer says which it draws.
    mixed: bool,
    layers: Vec<Value>,
    zoomed: bool,
}

impl Emit<'_> {
    fn geometry(&self, sl: &Sl) -> Option<Value> {
        if !self.mixed {
            return None;
        }
        match (sl.symbol, sl.kind) {
            ("fill", "line") => Some(json!(["==", ["geometry-type"], "Polygon"])),
            ("line", _) => Some(json!(["==", ["geometry-type"], "LineString"])),
            ("marker", _) => Some(json!(["==", ["geometry-type"], "Point"])),
            _ => None,
        }
    }

    fn push(
        &mut self,
        sl: &Sl,
        test: Option<Value>,
        zoom: (Option<f64>, Option<f64>),
        meta: Map<String, Value>,
    ) {
        let mut paint = Map::new();
        for (k, v) in &sl.paint {
            paint.insert((*k).to_owned(), v.clone());
        }
        let mut layout = Map::new();
        for (k, v) in &sl.layout {
            layout.insert((*k).to_owned(), v.clone());
        }
        let id = format!("{}/{}", self.layer.id, self.layers.len() + 1);
        let mut l = Map::new();
        l.insert("id".into(), json!(id));
        l.insert("type".into(), json!(sl.kind));
        l.insert("source".into(), json!(self.layer.source));
        if let Some(s) = self.layer.source_layer {
            l.insert("source-layer".into(), json!(s));
        }
        if let Some(f) = all_of(self.geometry(sl).into_iter().chain(test).collect()) {
            l.insert("filter".into(), f);
        }
        if let Some(z) = zoom.0 {
            l.insert("minzoom".into(), json!(round8(z.max(0.0))));
        }
        if let Some(z) = zoom.1 {
            l.insert("maxzoom".into(), json!(round8(z.min(24.0))));
        }
        if !layout.is_empty() {
            l.insert("layout".into(), Value::Object(layout));
        }
        l.insert("paint".into(), Value::Object(paint));
        let mut metadata = meta;
        metadata.insert("kentos:layer".into(), json!(self.layer.id));
        metadata.insert("kentos:symbol".into(), json!(sl.symbol));
        for (k, v) in &sl.meta {
            metadata.insert((*k).to_owned(), v.clone());
        }
        l.insert("metadata".into(), Value::Object(metadata));
        self.layers.push(Value::Object(l));
    }

    /// Every variant's style layers with its own filter.
    fn each(&mut self, variants: &[Variant], lost: &mut Vec<String>) {
        for v in variants {
            let test = match &v.test {
                Some(f) => match expr(f) {
                    Some(e) => Some(e),
                    None => {
                        lost.push(format!(
                            "“{}” sınıfının süzgeci MapLibre'nin ifadesine çevrilemedi (gibi'nin içinde joker ya da _); yazılmadı",
                            v.label
                        ));
                        continue;
                    }
                },
                None => None,
            };
            if v.min_zoom.is_some() || v.max_zoom.is_some() {
                self.zoomed = true;
            }
            for sl in &v.sls {
                let mut meta = Map::new();
                meta.insert("kentos:class".into(), json!(v.label));
                self.push(sl, test.clone(), (v.min_zoom, v.max_zoom), meta);
            }
        }
    }
}

/// Whether the variants' style layers have one structure: the same kinds and symbols, layouts and dashes, and
/// nothing in metres.
fn alike(variants: &[&Variant]) -> bool {
    let Some(first) = variants.first() else {
        return false;
    };
    variants.iter().all(|v| {
        v.min_zoom.is_none()
            && v.max_zoom.is_none()
            && v.sls.len() == first.sls.len()
            && v.sls.iter().zip(&first.sls).all(|(a, b)| {
                !a.zoomy
                    && a.kind == b.kind
                    && a.symbol == b.symbol
                    && a.layout == b.layout
                    && a.paint.iter().map(|p| p.0).eq(b.paint.iter().map(|p| p.0))
                    && a.paint.iter().find(|p| p.0 == "line-dasharray")
                        == b.paint.iter().find(|p| p.0 == "line-dasharray")
            })
    })
}

/// The style layers the classes make, one per symbol layer, each paint value that differs across the classes
/// what `pick` makes of the column of the classes' values (the other class last).
fn merged(
    emit: &mut Emit<'_>,
    variants: &[&Variant],
    pick: &dyn Fn(&[Value]) -> Value,
    filter: Option<Value>,
    meta: &Map<String, Value>,
) {
    let first = variants[0];
    for p in 0..first.sls.len() {
        let mut sl = first.sls[p].clone();
        for (k, (name, _)) in first.sls[p].paint.clone().iter().enumerate() {
            let col: Vec<Value> = variants
                .iter()
                .map(|v| v.sls[p].paint[k].1.clone())
                .collect();
            let value = if col.iter().all(|c| c == &col[0]) {
                col[0].clone()
            } else {
                pick(&col)
            };
            sl.paint[k] = (name, value);
        }
        emit.push(&sl, filter.clone(), (None, None), meta.clone());
    }
}

/// A `match` over the field's text: each value its output, the last output the other's.
fn match_of(field: &str, values: &[String], col: &[Value], fallback: &Value) -> Value {
    let mut a = vec![json!("match"), as_text(field)];
    for (v, c) in values.iter().zip(col) {
        a.push(json!(v));
        a.push(c.clone());
    }
    a.push(fallback.clone());
    Value::Array(a)
}

/// A `step` over the field's number: the first class's output, then each class's output from its lower bound.
fn step_of(field: &str, lows: &[f64], col: &[Value]) -> Value {
    let mut a = vec![json!("step"), as_num(field), col[0].clone()];
    for (lo, c) in lows.iter().zip(&col[1..]) {
        a.push(n(*lo));
        a.push(c.clone());
    }
    Value::Array(a)
}

fn rules_variants(
    rules: &[Value],
    parent: Option<&Filter>,
    cx: Cx,
    library: &dyn Fn(&str) -> Option<Value>,
    lost: &mut Vec<String>,
    out: &mut Vec<Variant>,
) {
    // The filters of the siblings before: an ELSE rule is none of them.
    let mut elders: Vec<Filter> = Vec::new();
    let mut unconditional = false;
    for r in rules {
        if r.get("enabled") == Some(&Value::Bool(false)) {
            continue;
        }
        let label = r
            .get("label")
            .and_then(Value::as_str)
            .unwrap_or("Kural")
            .to_owned();
        let what = format!("“{label}” kuralı");
        let is_else = r.get("isElse") == Some(&Value::Bool(true));
        let own = match r
            .get("filter")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
        {
            Some(src) => match parse_filter(src) {
                Some(f) => Some(f),
                None => {
                    lost.push(format!(
                        "{what}: “{src}” ifadesi MapLibre'nin süzgecine çevrilemedi; kural ve alt kuralları yazılmadı"
                    ));
                    continue;
                }
            },
            None => None,
        };
        let own = if is_else {
            if unconditional {
                continue;
            }
            (!elders.is_empty()).then(|| Filter::Not(Box::new(Filter::Or(elders.clone()))))
        } else {
            own
        };
        match (&own, is_else) {
            (Some(f), false) => elders.push(f.clone()),
            (None, false) => unconditional = true,
            _ => {}
        }
        let test = match (parent, own) {
            (Some(p), Some(o)) => Some(Filter::And(vec![p.clone(), o])),
            (Some(p), None) => Some(p.clone()),
            (None, o) => o,
        };
        let sls = set_sls(r.get("symbols"), cx, library, lost, &what);
        let (min_zoom, max_zoom) = (
            r.get("maxScale")
                .and_then(Value::as_f64)
                .filter(|s| *s > 0.0)
                .map(zoom_of_scale),
            r.get("minScale")
                .and_then(Value::as_f64)
                .filter(|s| *s > 0.0)
                .map(zoom_of_scale),
        );
        if !sls.is_empty() {
            out.push(Variant {
                label: label.clone(),
                test: test.clone(),
                sls,
                min_zoom,
                max_zoom,
            });
        }
        if let Some(children) = r.get("children").and_then(Value::as_array) {
            rules_variants(children, test.as_ref(), cx, library, lost, out);
        }
    }
}

// ─── Labels ───────────────────────────────────────────────────────────────────────────────────────────

/// The label class's text as an expression, or why not.
fn label_text(style: &Value) -> Result<Value, String> {
    use kentos_formats::style_labels::Piece;
    let pieces = kentos_formats::style_labels::pieces(style)?;
    let one = |p: &Piece| match p {
        Piece::Field(f) => as_text(f),
        Piece::Text(t) => json!(t),
    };
    Ok(match pieces.as_slice() {
        [p] => one(p),
        _ => {
            let mut a = vec![json!("concat")];
            a.extend(pieces.iter().map(one));
            Value::Array(a)
        }
    })
}

fn label_font(style: &Value) -> Value {
    let bold = style
        .get("weight")
        .and_then(Value::as_u64)
        .is_some_and(|w| w >= 600);
    let italic = style.get("italic") == Some(&Value::Bool(true));
    json!([match (bold, italic) {
        (true, true) => "Noto Sans Bold Italic",
        (true, false) => "Noto Sans Bold",
        (false, true) => "Noto Sans Italic",
        _ => "Noto Sans Regular",
    }])
}

/// The label classes of a layer: (name, condition, style).
fn label_classes<'a>(layer: &'a LayerIn<'a>) -> Vec<(String, Option<String>, &'a Value)> {
    let mode = layer
        .labels
        .and_then(|l| l.get("mode"))
        .and_then(Value::as_str)
        .unwrap_or("single");
    match mode {
        "off" => Vec::new(),
        "rules" => layer
            .labels
            .and_then(|l| l.get("classes"))
            .and_then(Value::as_array)
            .map(|cs| {
                cs.iter()
                    .filter_map(|c| {
                        Some((
                            c.get("name")?.as_str()?.to_owned(),
                            c.get("when").and_then(Value::as_str).map(str::to_owned),
                            c.get("style")?,
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default(),
        _ => layer
            .label
            .map(|s| vec![("Etiket".to_owned(), None, s)])
            .unwrap_or_default(),
    }
}

/// The settings of a label class MapLibre's symbol layer cannot hold.
const LABEL_UNMAPPED: [(&str, &str); 12] = [
    ("callout", "çağrı çizgisi"),
    ("background", "zemin"),
    ("shadow", "gölge"),
    ("stack", "yığma"),
    ("abbreviate", "kısaltma"),
    ("shrink", "küçültme"),
    ("duplicates", "yinelenenleri tek yazma"),
    ("mergeLines", "çizgileri birleştirme"),
    ("minFeaturePx", "en küçük nesne boyu"),
    ("maxSize", "en büyük boy"),
    ("grow", "nesneye göre büyüme"),
    ("outside", "dışarıda çağrı çizgisiyle"),
];

fn label_layers(emit: &mut Emit<'_>, lost: &mut Vec<String>) {
    let layer = emit.layer;
    for (name, when, style) in label_classes(layer) {
        let what = format!("“{name}” etiketi");
        let text = match label_text(style) {
            Ok(t) => t,
            Err(why) => {
                lost.push(format!("{what}: {why}; etiket yazılmadı"));
                continue;
            }
        };
        let test = match when.as_deref().filter(|w| !w.trim().is_empty()) {
            Some(src) => match parse_filter(src).as_ref().and_then(expr) {
                Some(e) => Some(e),
                None => {
                    lost.push(format!(
                        "{what}: “{src}” koşulu MapLibre'nin ifadesine çevrilemedi; etiket yazılmadı"
                    ));
                    continue;
                }
            },
            None => None,
        };
        let unmapped: Vec<&str> = LABEL_UNMAPPED
            .iter()
            .filter(|(k, _)| style.get(*k).is_some_and(|v| !v.is_null()))
            .map(|(_, w)| *w)
            .collect();
        if !unmapped.is_empty() {
            lost.push(format!(
                "{what}: {} MapLibre'nin yazı katmanında yok; yazılmadı",
                unmapped.join(", ")
            ));
        }
        let size = style.get("size").and_then(Value::as_f64).unwrap_or(12.0);
        let color = style
            .get("color")
            .and_then(css_label)
            .unwrap_or_else(|| "#222222".to_owned());
        let halo = style.get("halo");
        let halo_w = halo
            .and_then(|h| h.get("width"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let halo_c = halo
            .and_then(|h| h.get("color"))
            .and_then(css_label)
            .unwrap_or_else(|| "#ffffff".to_owned());
        let kinds = layer.kinds;
        let mut per: Vec<(&'static str, bool)> = Vec::new();
        if kinds.area {
            per.push(("fill", true));
        }
        if kinds.line {
            per.push(("line", true));
        }
        if kinds.point {
            per.push(("marker", true));
        }
        for (symbol, _) in per {
            let mut layout = Map::new();
            layout.insert("text-field".into(), text.clone());
            layout.insert("text-font".into(), label_font(style));
            layout.insert("text-size".into(), n(round4(size)));
            if let Some(a) = style.get("align").and_then(Value::as_str) {
                layout.insert("text-justify".into(), json!(a));
            }
            match symbol {
                "line" => {
                    layout.insert("symbol-placement".into(), json!("line"));
                    if let Some(r) = style.get("repeat").and_then(Value::as_f64) {
                        layout.insert("symbol-spacing".into(), n(round4(r)));
                    }
                    let d = style.get("distance").and_then(Value::as_f64).unwrap_or(2.0);
                    match style.get("position").and_then(Value::as_str) {
                        Some("above") => {
                            layout.insert("text-offset".into(), json!([0, -round3(d / size)]));
                        }
                        Some("below") => {
                            layout.insert("text-offset".into(), json!([0, round3(d / size)]));
                        }
                        _ => {}
                    }
                    if let Some(m) = style.get("line").and_then(Value::as_str)
                        && m == "horizontal"
                    {
                        lost.push(format!(
                            "{what}: yatay çizgi etiketi MapLibre'de çizgiyi izler; çizgi boyunca yazıldı"
                        ));
                    }
                }
                "fill" => {
                    if matches!(
                        style.get("area").and_then(Value::as_str),
                        Some("perimeter" | "boundary")
                    ) {
                        lost.push(format!(
                            "{what}: alanın çevresi boyunca etiket MapLibre'de yok; alanın içine yazıldı"
                        ));
                    }
                }
                _ => {
                    let d = style.get("distance").and_then(Value::as_f64).unwrap_or(2.0);
                    if kentos_formats::style_labels::point_mode(style) == "center" {
                        layout.insert("text-anchor".into(), json!("center"));
                    } else {
                        layout.insert(
                            "text-variable-anchor".into(),
                            json!(["bottom-left", "top-left", "bottom-right", "top-right"]),
                        );
                        layout.insert("text-radial-offset".into(), n(round3(d / size)));
                    }
                }
            }
            if let Some(p) = style.get("priority").and_then(Value::as_u64) {
                layout.insert("symbol-sort-key".into(), json!(10 - p.min(10) as i64));
            }
            if style.get("overlap").and_then(Value::as_str) == Some("always") {
                layout.insert("text-allow-overlap".into(), json!(true));
            }
            let mut paint = Map::new();
            paint.insert("text-color".into(), json!(color));
            if halo_w > 0.0 {
                paint.insert("text-halo-color".into(), json!(halo_c));
                paint.insert("text-halo-width".into(), n(round4(halo_w)));
            }
            let geometry = if emit.mixed {
                Some(json!([
                    "==",
                    ["geometry-type"],
                    match symbol {
                        "fill" => "Polygon",
                        "line" => "LineString",
                        _ => "Point",
                    }
                ]))
            } else {
                None
            };
            let id = format!("{}/{}", layer.id, emit.layers.len() + 1);
            let mut l = Map::new();
            l.insert("id".into(), json!(id));
            l.insert("type".into(), json!("symbol"));
            l.insert("source".into(), json!(layer.source));
            if let Some(s) = layer.source_layer {
                l.insert("source-layer".into(), json!(s));
            }
            if let Some(f) = all_of(geometry.into_iter().chain(test.clone()).collect()) {
                l.insert("filter".into(), f);
            }
            // The label's scale range (pixels per metre) as zoom levels, by its map scale denominator.
            if let Some(ppm) = style
                .get("minScale")
                .and_then(Value::as_f64)
                .filter(|v| *v > 0.0)
            {
                l.insert(
                    "minzoom".into(),
                    n(round4(
                        zoom_of_scale(kentos_formats::style_labels::denominator(ppm))
                            .clamp(0.0, TOP_ZOOM),
                    )),
                );
            }
            if let Some(ppm) = style
                .get("maxScale")
                .and_then(Value::as_f64)
                .filter(|v| *v > 0.0)
            {
                l.insert(
                    "maxzoom".into(),
                    n(round4(
                        zoom_of_scale(kentos_formats::style_labels::denominator(ppm))
                            .clamp(0.0, TOP_ZOOM),
                    )),
                );
            }
            l.insert("layout".into(), Value::Object(layout));
            l.insert("paint".into(), Value::Object(paint));
            l.insert(
                "metadata".into(),
                json!({ "kentos:layer": layer.id, "kentos:label": name }),
            );
            emit.layers.push(Value::Object(l));
        }
    }
}

/// A label's colour (hex; a theme name has no CSS colour) as CSS.
fn css_label(v: &Value) -> Option<String> {
    css(v)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod exchange_tests;
