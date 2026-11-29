//! A MapLibre style read: its values, symbols and renderers (lib.rs re-exports it).

use super::*;

// ── Values ────────────────────────────────────────────────────────────────────

/// A paint or layout value as the reader holds it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Prop {
    Const(Value),
    /// `["match", input, …]`: the field's text and its arms.
    Match {
        field: String,
        arms: Vec<(Vec<String>, Value)>,
        fallback: Value,
    },
    /// `["step", input, …]`: the field's number, the first output and the stops.
    Step {
        field: String,
        base: Value,
        stops: Vec<(f64, Value)>,
    },
    /// A width in metres: the metres.
    Metres(f64),
    /// `["to-color", ["get", f], fallback]` or `["get", f]`: a colour of the field's value, the fallback (or null).
    Data {
        field: String,
        fallback: Value,
    },
}

pub(super) fn prop_of(v: &Value, key: &str, lost: &mut Vec<String>, what: &str) -> Option<Prop> {
    let Some(a) = v.as_array() else {
        return Some(Prop::Const(v.clone()));
    };
    let Some(name) = a.first().and_then(Value::as_str) else {
        return Some(Prop::Const(v.clone()));
    };
    match name {
        "literal" => a.get(1).cloned().map(Prop::Const),
        "rgb" | "rgba" if a.len() >= 4 => {
            let c = |i: usize| a[i].as_f64().map(|x| x.round().clamp(0.0, 255.0) as u8);
            let alpha = a.get(4).and_then(Value::as_f64).unwrap_or(1.0);
            Some(Prop::Const(json!(css_rgba(
                &format!("#{:02x}{:02x}{:02x}", c(1)?, c(2)?, c(3)?),
                alpha
            ))))
        }
        "to-color" if a.len() == 2 && a[1].is_string() => Some(Prop::Const(a[1].clone())),
        "to-color" if a.len() == 3 && a[2].is_string() && operand_field(&a[1]).is_some() => {
            Some(Prop::Data {
                field: operand_field(&a[1])?,
                fallback: a[2].clone(),
            })
        }
        "to-color" if a.len() == 2 && operand_field(&a[1]).is_some() => Some(Prop::Data {
            field: operand_field(&a[1])?,
            fallback: Value::Null,
        }),
        "get" if a.len() == 2 && key.ends_with("color") => Some(Prop::Data {
            field: a[1].as_str()?.to_owned(),
            fallback: Value::Null,
        }),
        "match" if a.len() >= 5 && a.len() % 2 == 1 => {
            let field = operand_field(&a[1])?;
            let mut arms = Vec::new();
            let mut i = 2;
            while i + 1 < a.len() {
                let labels: Vec<String> = labels_of(&a[i])?
                    .into_iter()
                    .map(|l| match l {
                        Lit::Num(x) => num(x),
                        Lit::Text(t) => t,
                    })
                    .collect();
                arms.push((labels, a[i + 1].clone()));
                i += 2;
            }
            Some(Prop::Match {
                field,
                arms,
                fallback: a[a.len() - 1].clone(),
            })
        }
        "step" if a.len() >= 3 && a.len() % 2 == 1 => {
            let field = operand_field(&a[1])?;
            let mut stops = Vec::new();
            let mut i = 3;
            while i + 1 < a.len() {
                stops.push((a[i].as_f64()?, a[i + 1].clone()));
                i += 2;
            }
            Some(Prop::Step {
                field,
                base: a[2].clone(),
                stops,
            })
        }
        "interpolate" if a.len() >= 5 && a[2] == json!(["zoom"]) => {
            let stops: Vec<(f64, f64)> = a[3..]
                .chunks(2)
                .filter_map(|c| Some((c.first()?.as_f64()?, c.get(1)?.as_f64()?)))
                .collect();
            let base2 = a[1].as_array().is_some_and(|b| {
                b.first() == Some(&json!("exponential"))
                    && b.get(1).and_then(Value::as_f64) == Some(2.0)
            });
            if base2 && stops.len() >= 2 && stops.len() * 2 == a.len() - 3 {
                let (z0, v0) = stops[0];
                let w0 = v0 / pow(2.0, z0);
                if stops.iter().all(|(z, v)| {
                    (v - w0 * pow(2.0, *z)).abs() <= 1e-6 * v.abs().max(w0.abs()).max(1e-300)
                }) {
                    return Some(Prop::Metres(w0 * METRES_PER_PX_Z0));
                }
            }
            // Any other curve: its value at the drawing's scale (docs/adr/0635 §12), a stop's own expression
            // (Sivas Kent Rehberi's `case` by road type) interpolated number by number.
            let z = reference_zoom();
            let v = curve_at(a, z)?;
            lost.push(format!(
                "{what}: “{key}” yakınlaştırmaya göre değişen bir eğri; çizimin ölçeğindeki (1:{}) değeri alındı",
                num(scale_of_zoom(z))
            ));
            prop_of(&v, key, lost, what)
        }
        // `["case", ["==", ["get", f], v], out, …, fallback]` on one field is its `match`.
        "case" if a.len() >= 4 && a.len() % 2 == 0 => {
            let mut field: Option<String> = None;
            let mut arms = Vec::new();
            for pair in a[1..a.len() - 1].chunks(2) {
                let cond = pair[0]
                    .as_array()
                    .filter(|c| c.len() == 3 && c[0] == json!("=="));
                let Some(c) = cond else {
                    lost.push(format!(
                        "{what}: “{key}” değerindeki “case” ifadesi KentOS'ta yok; değer alınmadı"
                    ));
                    return None;
                };
                let (f, l) = match (operand_field(&c[1]), lit_of(&c[2])) {
                    (Some(f), Some(l)) => (f, l),
                    _ => match (operand_field(&c[2]), lit_of(&c[1])) {
                        (Some(f), Some(l)) => (f, l),
                        _ => {
                            lost.push(format!(
                                "{what}: “{key}” değerindeki “case” ifadesi KentOS'ta yok; değer alınmadı"
                            ));
                            return None;
                        }
                    },
                };
                if field.as_ref().is_some_and(|g| *g != f) {
                    lost.push(format!(
                        "{what}: “{key}” değerindeki “case” birden çok alana bakıyor; değer alınmadı"
                    ));
                    return None;
                }
                field = Some(f);
                let label = match l {
                    Lit::Num(x) => num(x),
                    Lit::Text(t) => t,
                };
                arms.push((vec![label], pair[1].clone()));
            }
            Some(Prop::Match {
                field: field?,
                arms,
                fallback: a[a.len() - 1].clone(),
            })
        }
        other => {
            lost.push(format!(
                "{what}: “{key}” değerindeki “{other}” ifadesi KentOS'ta yok; değer alınmadı"
            ));
            None
        }
    }
}

/// Which class of a selector a value is read at.
#[derive(Clone, Debug)]
pub(super) enum Class {
    Value(String),
    Other,
    /// A step's interval from this bound.
    Low(f64),
    /// A step's first interval.
    First,
}

impl Prop {
    fn at(&self, class: &Class) -> Value {
        match self {
            Prop::Const(v) => v.clone(),
            Prop::Metres(m) => json!({ "metres": m }),
            Prop::Data { fallback, .. } => fallback.clone(),
            Prop::Match { arms, fallback, .. } => match class {
                Class::Value(s) => arms
                    .iter()
                    .find(|(l, _)| l.contains(s))
                    .map_or_else(|| fallback.clone(), |(_, v)| v.clone()),
                _ => fallback.clone(),
            },
            Prop::Step { base, stops, .. } => match class {
                Class::Low(x) => stops
                    .iter()
                    .rev()
                    .find(|(t, _)| t <= x)
                    .map_or_else(|| base.clone(), |(_, v)| v.clone()),
                _ => base.clone(),
            },
        }
    }
}

/// A layer the reader draws.
pub(super) struct Raw<'a> {
    pub(super) src: &'a StyleLayer,
    pub(super) filter: Option<Filter>,
    pub(super) geometry: Option<Vec<String>>,
    pub(super) paint: Vec<(String, Prop)>,
    pub(super) layout: Map<String, Value>,
    pub(super) disabled: bool,
    pub(super) min_scale: Option<f64>,
    pub(super) max_scale: Option<f64>,
}

impl Raw<'_> {
    fn prop(&self, key: &str) -> Option<&Prop> {
        self.paint.iter().find(|(k, _)| k == key).map(|(_, p)| p)
    }

    fn value(&self, key: &str, class: &Class) -> Option<Value> {
        self.prop(key).map(|p| p.at(class))
    }

    fn number(&self, key: &str, class: &Class) -> Option<f64> {
        self.value(key, class)?.as_f64()
    }

    /// A colour as the symbol layer's value: when the style says it of a field, that expression with the colour as
    /// its fallback.
    fn colour_value(&self, key: &str, colour: &str) -> Value {
        match self.prop(key) {
            Some(Prop::Data { field, .. }) => {
                json!({ "expr": format!("[{field}]"), "fallback": colour })
            }
            _ => json!(colour),
        }
    }

    fn colour(&self, key: &str, class: &Class) -> Option<(String, f64)> {
        css_in(self.value(key, class)?.as_str()?)
    }

    /// That colour, black when the style says none: the specification's default for every colour drawn here.
    fn colour_or_black(&self, key: &str, class: &Class) -> (String, f64) {
        self.colour(key, class).unwrap_or(("#000000".into(), 1.0))
    }

    /// A width: its pixels or its metres.
    fn length(&self, key: &str, class: &Class) -> Option<Len> {
        let v = self.value(key, class)?;
        match v.get("metres").and_then(Value::as_f64) {
            Some(m) => Some(Len::Metres(m)),
            None => v.as_f64().map(Len::Px),
        }
    }
}

pub(super) const READ_KEYS: [&str; 22] = [
    "icon-opacity",
    "text-color",
    "text-opacity",
    "text-halo-color",
    "text-halo-width",
    "fill-color",
    "fill-opacity",
    "fill-outline-color",
    "fill-antialias",
    "line-color",
    "line-width",
    "line-opacity",
    "line-dasharray",
    "circle-radius",
    "circle-color",
    "circle-opacity",
    "circle-stroke-color",
    "circle-stroke-width",
    "circle-stroke-opacity",
    "circle-pitch-alignment",
    "circle-pitch-scale",
    "fill-sort-key",
];

/// Whether a `symbol` layer is a text marker: a text marker the writer made, or a literal single character with no
/// icon (any other literal text is a label).
pub(super) fn is_font_marker(l: &StyleLayer) -> bool {
    l.kind == "symbol"
        && l.layout.get("text-field").is_some_and(Value::is_string)
        && !l.layout.contains_key("icon-image")
        && !l.metadata.contains_key("kentos:label")
        && (l.metadata.get("kentos:symbol") == Some(&json!("marker"))
            || (!l.metadata.contains_key("kentos:symbol")
                && l.layout
                    .get("text-field")
                    .and_then(Value::as_str)
                    .is_some_and(|t| t.chars().count() == 1)))
}

pub(super) fn raw_of<'a>(l: &'a StyleLayer, lost: &mut Vec<String>) -> Option<Raw<'a>> {
    let what = format!("“{}” katmanı", l.id);
    if !matches!(l.kind.as_str(), "fill" | "line" | "circle")
        && !is_font_marker(l)
        && !icons::is_kentos_icon(l)
    {
        match l.kind.as_str() {
            "symbol" if l.layout.contains_key("icon-image") => lost.push(format!(
                "{what}: sprite simgesi (icon-image) KentOS'a alınmadı; sprite'ın resmi okunmaz"
            )),
            "symbol" => lost.push(format!(
                "{what}: etiket katmanı alınmadı; KentOS'ta etiketler ayrıdır"
            )),
            other => lost.push(format!(
                "{what}: “{other}” katmanı KentOS'un çizebileceği bir katman değil, alınmadı"
            )),
        }
        return None;
    }
    let fin = match filter_in(l.filter.as_ref()) {
        Ok(f) => f,
        Err(why) => {
            lost.push(format!("{what}: {why}; katman alınmadı"));
            return None;
        }
    };
    let mut paint = Vec::new();
    let mut ignored: Vec<&str> = Vec::new();
    for (k, v) in &l.paint {
        if !READ_KEYS.contains(&k.as_str()) {
            ignored.push(k);
            continue;
        }
        // A colour's every value is settled here (colour.rs): one that is no colour is left out like an expression.
        if let Some(mut p) = prop_of(v, k, lost, &what)
            && (!k.ends_with("color") || colour::settle(&mut p, k, lost, &what))
        {
            paint.push((k.clone(), p));
        }
    }
    // A layer whose colour is none KentOS can read would draw something else: it is left out.
    let colour_key = match l.kind.as_str() {
        "fill" => "fill-color",
        "line" => "line-color",
        "symbol" => "text-color",
        _ => "circle-color",
    };
    if l.paint.contains_key(colour_key) && !paint.iter().any(|(k, _)| k == colour_key) {
        lost.push(format!(
            "{what}: “{colour_key}” okunamadığı için katman alınmadı"
        ));
        return None;
    }
    for (k, v) in &l.layout {
        if matches!(
            k.as_str(),
            "visibility"
                | "line-cap"
                | "line-join"
                | "line-miter-limit"
                | "line-round-limit"
                | "circle-sort-key"
                | "fill-sort-key"
                | "line-sort-key"
                | "text-field"
                | "text-font"
                | "text-size"
                | "text-rotate"
                | "text-allow-overlap"
                | "text-ignore-placement"
                | "icon-image"
                | "icon-rotate"
                | "icon-allow-overlap"
                | "icon-ignore-placement"
        ) {
            continue;
        }
        let _ = v;
        ignored.push(k);
    }
    if !ignored.is_empty() {
        ignored.sort_unstable();
        lost.push(format!(
            "{what}: {} özellikleri alınmadı",
            ignored.join(", ")
        ));
    }
    Some(Raw {
        src: l,
        filter: fin.filter,
        geometry: fin.geometry,
        paint,
        layout: l.layout.clone(),
        disabled: l.layout.get("visibility") == Some(&json!("none")),
        min_scale: l.max_zoom.map(scale_of_zoom),
        max_scale: l.min_zoom.filter(|z| *z > 0.0).map(scale_of_zoom),
    })
}

// ── Symbols ───────────────────────────────────────────────────────────────────

/// A symbol layer of KentOS read from a style layer, with its opacity.
pub(super) struct Drawn {
    pub(super) symbol: &'static str,
    pub(super) layer: Value,
    pub(super) opacity: f64,
}

pub(super) fn kentos_colour(c: &(String, f64), opacity: f64) -> String {
    colour_with(&c.0, Some((c.1 * opacity).clamp(0.0, 1.0)))
}

pub(super) fn len_parts(l: Len) -> (f64, &'static str) {
    match l {
        Len::Px(p) => (round4(p), "px"),
        Len::Metres(m) => (round4(m), "m"),
    }
}

/// The symbol layers one style layer draws at a class.
pub(super) fn draw(
    raw: &Raw<'_>,
    class: &Class,
    others_fill: bool,
    lost: &mut Vec<String>,
) -> Vec<Drawn> {
    let what = format!("“{}” katmanı", raw.src.id);
    let hint = raw
        .src
        .metadata
        .get("kentos:symbol")
        .and_then(Value::as_str);
    let mut out = Vec::new();
    match raw.src.kind.as_str() {
        "fill" => {
            let colour = raw.colour_or_black("fill-color", class);
            let opacity = raw
                .number("fill-opacity", class)
                .unwrap_or(1.0)
                .clamp(0.0, 1.0);
            out.push(Drawn {
                symbol: "fill",
                layer: json!({ "type": "simpleFill", "color": raw.colour_value("fill-color", &kentos_colour(&colour, 1.0)) }),
                opacity,
            });
            if let Some(o) = raw.colour("fill-outline-color", class) {
                out.push(Drawn {
                    symbol: "fill",
                    layer: json!({
                        "type": "simpleLine", "color": kentos_colour(&o, 1.0),
                        "width": 1, "unit": "px"
                    }),
                    opacity,
                });
            }
        }
        "line" => {
            let colour = raw.colour_or_black("line-color", class);
            let opacity = raw
                .number("line-opacity", class)
                .unwrap_or(1.0)
                .clamp(0.0, 1.0);
            let width = raw.length("line-width", class).unwrap_or(Len::Px(1.0));
            let (w, unit) = len_parts(width);
            let mut l = json!({
                "type": "simpleLine", "color": raw.colour_value("line-color", &kentos_colour(&colour, 1.0)),
                "width": w, "unit": unit,
            });
            if let Some(d) = raw.value("line-dasharray", class).and_then(|d| {
                d.as_array()
                    .map(|a| a.iter().filter_map(Value::as_f64).collect::<Vec<_>>())
            }) && !d.is_empty()
            {
                l["dash"] = json!(d.iter().map(|r| round4(r * w)).collect::<Vec<_>>());
            }
            l["cap"] = json!(match raw.layout.get("line-cap").and_then(Value::as_str) {
                Some("round") => "round",
                Some("square") => "square",
                _ => "butt",
            });
            l["join"] = json!(match raw.layout.get("line-join").and_then(Value::as_str) {
                Some("round") => "round",
                Some("bevel") => "bevel",
                _ => "miter",
            });
            let on_polygons = match (hint, &raw.geometry) {
                (Some("fill"), _) => true,
                (Some(_), _) => false,
                (None, Some(g)) => {
                    g.iter().any(|x| x == "Polygon") && !g.iter().any(|x| x == "LineString")
                }
                (None, None) => others_fill,
            };
            out.push(Drawn {
                symbol: if on_polygons { "fill" } else { "line" },
                layer: l,
                opacity,
            });
        }
        "symbol" if icons::is_kentos_icon(raw.src) => {
            let opacity = raw
                .number("icon-opacity", class)
                .unwrap_or(1.0)
                .clamp(0.0, 1.0);
            out.push(Drawn {
                symbol: "marker",
                layer: icons::marker_of(raw.src),
                opacity,
            });
        }
        "symbol" => {
            let text = raw
                .layout
                .get("text-field")
                .and_then(Value::as_str)
                .unwrap_or("");
            let (size, unit) = match raw.layout.get("text-size") {
                Some(v) => match prop_of(v, "text-size", lost, &what) {
                    Some(Prop::Metres(m)) => (round4(m), "m"),
                    Some(Prop::Const(c)) => (c.as_f64().unwrap_or(16.0), "px"),
                    _ => (16.0, "px"),
                },
                None => (16.0, "px"),
            };
            let stack = raw
                .layout
                .get("text-font")
                .and_then(Value::as_array)
                .and_then(|f| f.first())
                .and_then(Value::as_str)
                .unwrap_or("");
            let colour = raw.colour_or_black("text-color", class);
            let opacity = raw
                .number("text-opacity", class)
                .unwrap_or(1.0)
                .clamp(0.0, 1.0);
            let mut m = json!({
                "type": "text", "text": text, "size": size, "unit": unit,
                "color": raw.colour_value("text-color", &kentos_colour(&colour, 1.0)),
            });
            if let Some(f) = raw.src.metadata.get("kentos:font").and_then(Value::as_str) {
                m["font"] = json!(f);
            }
            if stack.contains("Bold") {
                m["weight"] = json!(700);
            }
            if stack.contains("Italic") {
                m["italic"] = json!(true);
            }
            if let Some(r) = raw.layout.get("text-rotate").and_then(Value::as_f64)
                && r != 0.0
            {
                m["rotation"] = json!(-r);
            }
            if let Some(w) = raw.number("text-halo-width", class).filter(|w| *w > 0.0)
                && let Some(c) = raw.colour("text-halo-color", class)
            {
                m["halo"] = json!({ "color": kentos_colour(&c, 1.0), "width": round4(w) });
            }
            out.push(Drawn {
                symbol: "marker",
                layer: m,
                opacity,
            });
        }
        _ => {
            let radius = raw.length("circle-radius", class).unwrap_or(Len::Px(5.0));
            let (r, unit) = len_parts(radius);
            let fill_o = raw
                .number("circle-opacity", class)
                .unwrap_or(1.0)
                .clamp(0.0, 1.0);
            let stroke_o = raw
                .number("circle-stroke-opacity", class)
                .unwrap_or(1.0)
                .clamp(0.0, 1.0);
            let fill = raw.colour_or_black("circle-color", class);
            let stroke = raw.colour_or_black("circle-stroke-color", class);
            let sw = raw.length("circle-stroke-width", class);
            let stroke_on = sw.is_some_and(|s| match s {
                Len::Px(p) => p > 0.0,
                Len::Metres(m) => m > 0.0,
            }) && stroke_o > 0.0;
            let mut m = json!({
                "type": "shape", "shape": "circle", "size": round4(r * 2.0), "unit": unit,
                "fill": if fill_o > 0.0 { raw.colour_value("circle-color", &kentos_colour(&fill, 1.0)) } else { Value::Null },
            });
            if stroke_on && let Some(s) = sw {
                let (w, su) = len_parts(s);
                if su != unit {
                    lost.push(format!(
                        "{what}: çemberin kenar kalınlığının birimi boyununkinden başka; kalınlık alınmadı"
                    ));
                } else {
                    m["stroke"] =
                        raw.colour_value("circle-stroke-color", &kentos_colour(&stroke, 1.0));
                    m["strokeWidth"] = json!(w);
                }
            }
            // Fill and stroke may differ in opacity: baked into their colours when they do.
            let opacity = if fill_o > 0.0 && stroke_on && (fill_o - stroke_o).abs() > 1e-9 {
                m["fill"] = json!(kentos_colour(&fill, fill_o));
                m["stroke"] = json!(kentos_colour(&stroke, stroke_o));
                1.0
            } else if fill_o > 0.0 {
                fill_o
            } else {
                stroke_o
            };
            out.push(Drawn {
                symbol: "marker",
                layer: m,
                opacity,
            });
        }
    }
    out
}

/// A symbol set from drawn layers: one symbol of each class, an opacity common to its layers its own, else baked
/// into the layers' colours.
pub(super) fn set_of(drawn: Vec<Drawn>, disabled: &[bool]) -> Value {
    let mut set = Map::new();
    for key in ["fill", "line", "marker"] {
        let mine: Vec<(usize, &Drawn)> = drawn
            .iter()
            .enumerate()
            .filter(|(_, d)| d.symbol == key)
            .collect();
        if mine.is_empty() {
            continue;
        }
        let common = mine[0].1.opacity;
        let same = mine.iter().all(|(_, d)| (d.opacity - common).abs() < 1e-9);
        let mut layers = Vec::new();
        for (k, (i, d)) in mine.iter().enumerate() {
            let mut l = d.layer.clone();
            l["id"] = json!(format!("{}{k}", &key[..1]));
            if !same && d.opacity < 1.0 {
                for field in ["color", "fill", "stroke"] {
                    if let Some(c) = l.get(field).and_then(Value::as_str).and_then(css_in) {
                        l[field] =
                            json!(colour_with(&c.0, Some((c.1 * d.opacity).clamp(0.0, 1.0))));
                    }
                }
            }
            if disabled.get(*i).copied().unwrap_or(false) {
                l["enabled"] = json!(false);
            }
            layers.push(l);
        }
        let mut sym = json!({ "type": key, "layers": layers });
        if same && common < 1.0 {
            sym["opacity"] = json!(round3(common));
        }
        set.insert(key.to_owned(), sym);
    }
    Value::Object(set)
}

// ── Renderers ─────────────────────────────────────────────────────────────────

/// The symbols of `raws` at `class`.
pub(super) fn symbols_at(raws: &[&Raw<'_>], class: &Class, lost: &mut Vec<String>) -> Value {
    let fill_on = raws.iter().any(|r| r.src.kind == "fill");
    let mut drawn = Vec::new();
    let mut disabled = Vec::new();
    for r in raws {
        for d in draw(r, class, fill_on, lost) {
            drawn.push(d);
            disabled.push(r.disabled);
        }
    }
    set_of(drawn, &disabled)
}

/// What one selector is.
pub(super) enum Selector {
    Categories(String),
    Steps(String),
}

pub(super) fn selector_of(raws: &[Raw<'_>], lost: &mut Vec<String>) -> Option<Selector> {
    let mut found: Option<Selector> = None;
    for r in raws {
        for (k, p) in &r.paint {
            let (field, is_match) = match p {
                Prop::Match { field, .. } => (field, true),
                Prop::Step { field, .. } => (field, false),
                _ => continue,
            };
            match &found {
                None => {
                    found = Some(if is_match {
                        Selector::Categories(field.clone())
                    } else {
                        Selector::Steps(field.clone())
                    });
                }
                Some(Selector::Categories(f)) if is_match && f == field => {}
                Some(Selector::Steps(f)) if !is_match && f == field => {}
                Some(_) => lost.push(format!(
                    "“{}” katmanının “{k}” değeri başka bir alana ya da türe bağlı; yedek değeri alındı",
                    r.src.id
                )),
            }
        }
    }
    found
}

/// The values a layer's filter allows of `field` when it says exactly that, and the rest of the filter.
pub(super) fn split_members(
    filter: &Option<Filter>,
    field: &str,
) -> (Option<Vec<String>>, Option<Filter>) {
    let members = |f: &Filter| -> Option<Vec<String>> {
        let lit = |p: &Filter| match p {
            Filter::Cmp(Op::Eq, n, l) if n == field => Some(match l {
                Lit::Num(x) => num(*x),
                Lit::Text(t) => t.clone(),
            }),
            _ => None,
        };
        match f {
            Filter::Or(p) => p.iter().map(lit).collect(),
            other => lit(other).map(|v| vec![v]),
        }
    };
    let Some(f) = filter else {
        return (None, None);
    };
    if let Some(m) = members(f) {
        return (Some(m), None);
    }
    if let Filter::And(parts) = f {
        for (i, p) in parts.iter().enumerate() {
            if let Some(m) = members(p) {
                let rest: Vec<Filter> = parts
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, q)| q.clone())
                    .collect();
                return (Some(m), Some(and_of(rest)));
            }
        }
    }
    (None, Some(f.clone()))
}

pub(super) fn and_of(mut parts: Vec<Filter>) -> Filter {
    if parts.len() == 1 {
        parts.remove(0)
    } else {
        Filter::And(parts)
    }
}

/// The bounds a layer's filter puts on `field` (low, high, whether the high is inclusive) and the rest of it.
#[allow(clippy::type_complexity)]
pub(super) fn split_bounds(
    filter: &Option<Filter>,
    field: &str,
) -> (Option<f64>, Option<(f64, bool)>, Option<Filter>) {
    let Some(f) = filter else {
        return (None, None, None);
    };
    let parts: Vec<&Filter> = match f {
        Filter::And(p) => p.iter().collect(),
        other => vec![other],
    };
    let (mut lo, mut hi) = (None, None);
    let mut rest: Vec<Filter> = Vec::new();
    for p in parts {
        match p {
            Filter::Cmp(Op::Ge, n, Lit::Num(x)) if n == field && lo.is_none() => lo = Some(*x),
            Filter::Cmp(Op::Le, n, Lit::Num(x)) if n == field && hi.is_none() => {
                hi = Some((*x, true))
            }
            Filter::Cmp(Op::Lt, n, Lit::Num(x)) if n == field && hi.is_none() => {
                hi = Some((*x, false));
            }
            Filter::Between(n, a, b) if n == field && lo.is_none() && hi.is_none() => {
                lo = Some(*a);
                hi = Some((*b, true));
            }
            // The guard of a field said to be there.
            Filter::Not(i) if matches!(&**i, Filter::Null(n) if n == field) => {}
            other => rest.push(other.clone()),
        }
    }
    (lo, hi, (!rest.is_empty()).then(|| and_of(rest)))
}

pub(super) fn label_of(raw: &Raw<'_>, fallback: String) -> String {
    raw.src
        .metadata
        .get("kentos:class")
        .and_then(Value::as_str)
        .map_or(fallback, str::to_owned)
}

pub(super) fn conj(a: Option<Filter>, b: Option<Filter>) -> Option<Filter> {
    match (a, b) {
        (Some(x), Some(y)) => Some(Filter::And(vec![x, y])),
        (x, None) => x,
        (None, y) => y,
    }
}

/// A rule of the reader's renderer.
pub(super) struct RuleIn {
    pub(super) label: String,
    pub(super) filter: Option<Filter>,
    pub(super) is_else: bool,
    pub(super) min_scale: Option<f64>,
    pub(super) max_scale: Option<f64>,
    pub(super) symbols: Value,
}

pub(super) fn rules_value(rules: Vec<RuleIn>) -> Value {
    let list: Vec<Value> = rules
        .into_iter()
        .enumerate()
        .map(|(i, r)| {
            let mut v =
                json!({ "id": format!("r{}", i + 1), "label": r.label, "symbols": r.symbols });
            if r.is_else {
                v["isElse"] = json!(true);
            } else if let Some(f) = &r.filter {
                v["filter"] = json!(filter_text(f));
            }
            if let Some(s) = r.min_scale {
                v["minScale"] = json!(s);
            }
            if let Some(s) = r.max_scale {
                v["maxScale"] = json!(s);
            }
            v
        })
        .collect();
    json!({ "type": "rules", "rules": list })
}

/// Rules of the same one-field values or ranges as a categorized or a graduated renderer, else none.
pub(super) fn recognised(rules: &[RuleIn]) -> Option<Value> {
    if rules.len() < 2
        || rules
            .iter()
            .any(|r| r.min_scale.is_some() || r.max_scale.is_some())
    {
        return None;
    }
    // Categories: Eq of one field, an ELSE last.
    let mut field: Option<&str> = None;
    let mut cats = Vec::new();
    let mut other = None;
    let mut ok = true;
    for r in rules {
        match &r.filter {
            Some(Filter::Cmp(Op::Eq, f, lit)) if !r.is_else => {
                if field.is_some_and(|x| x != f) {
                    ok = false;
                    break;
                }
                field = Some(f);
                let value = match lit {
                    Lit::Num(x) => num(*x),
                    Lit::Text(t) => t.clone(),
                };
                cats.push(json!({ "value": value, "label": r.label, "symbols": r.symbols }));
            }
            None if r.is_else && other.is_none() => other = Some(r.symbols.clone()),
            _ => {
                ok = false;
                break;
            }
        }
    }
    if ok && let Some(f) = field {
        let mut v = json!({ "type": "categorized", "expr": format!("[{f}]"), "categories": cats });
        if let Some(o) = other {
            v["other"] = o;
        }
        return Some(v);
    }
    // Classes: min ≤ field < max, the last ≤ max, one field.
    let mut field: Option<&str> = None;
    let mut classes = Vec::new();
    let n = rules.len();
    for (k, r) in rules.iter().enumerate() {
        if r.is_else {
            return None;
        }
        let (f, lo, hi, closed) = match &r.filter {
            Some(Filter::And(p)) if p.len() == 2 => match (&p[0], &p[1]) {
                (Filter::Cmp(Op::Ge, f1, Lit::Num(a)), Filter::Cmp(op2, f2, Lit::Num(b)))
                    if f1 == f2 && matches!(op2, Op::Lt) =>
                {
                    (f1.as_str(), *a, *b, false)
                }
                _ => return None,
            },
            Some(Filter::Between(f, a, b)) => (f.as_str(), *a, *b, true),
            _ => return None,
        };
        // Only the last class may take its upper bound.
        if closed != (k + 1 == n) {
            return None;
        }
        if field.is_some_and(|x| x != f) {
            return None;
        }
        field = Some(f);
        classes.push(json!({ "min": lo, "max": hi, "label": r.label, "symbols": r.symbols }));
    }
    let field = field?;
    Some(json!({ "type": "graduated", "expr": format!("[{field}]"), "classes": classes }))
}

/// KentOS's renderer of the style layers `layers`, drawn in this order: one field's `match` or `step` becomes a
/// categorized or a graduated renderer, filters rules, none a single symbol.
pub fn renderer_of(layers: &[&StyleLayer]) -> Result<Read, String> {
    let mut lost = Vec::new();
    let mut families = Vec::new();
    let classes = labels::read(layers, &mut lost, &mut families);
    if !families.is_empty() {
        lost.push(format!(
            "etiketin yazı tipi ({}) alınmadı; KentOS etiketleri projenin yazı tipiyle çizer",
            families.join(", ")
        ));
    }
    // A heat map is a renderer of its own (docs/adr/0635 §5).
    let heats: Vec<&&StyleLayer> = layers.iter().filter(|l| l.kind == "heatmap").collect();
    let raws: Vec<Raw<'_>> = layers
        .iter()
        .filter(|l| !labels::is_label(l) && l.kind != "heatmap")
        .filter_map(|l| raw_of(l, &mut lost))
        .collect();
    if let Some(h) = heats.first() {
        if heats.len() > 1 {
            lost.push(format!(
                "{} ısı haritası katmanından yalnız ilki alındı",
                heats.len()
            ));
        }
        if !raws.is_empty() {
            lost.push(
                "ısı haritasıyla birlikte öbür katmanlar KentOS'un tek görünüşüne alınmadı".into(),
            );
        }
        let renderer = heat::read(h, &mut lost);
        let labels = kentos_formats::style_labels::labelling(classes, &mut lost);
        return Ok(Read {
            name: None,
            renderer,
            lost,
            rules: 1,
            assets: Vec::new(),
            labels,
        });
    }
    if raws.is_empty() && !classes.is_empty() {
        let labels = kentos_formats::style_labels::labelling(classes, &mut lost);
        return Ok(Read {
            name: None,
            renderer: Value::Null,
            lost,
            rules: 0,
            assets: Vec::new(),
            labels,
        });
    }
    if raws.is_empty() {
        return Err(format!(
            "Stilde KentOS'un çizebileceği (fill, line, circle) bir katman yok.{}",
            if lost.is_empty() {
                String::new()
            } else {
                format!(" {}", lost.join("; "))
            }
        ));
    }
    if raws
        .iter()
        .any(|r| r.min_scale.is_some() || r.max_scale.is_some())
    {
        lost.push(
            "yakınlaştırma düzeyleri ölçek paydasına yaklaşık çevrildi (OGC'nin 0,28 mm pikseli, ekvator, 512 pikselli karo)"
                .into(),
        );
    }
    let selector = selector_of(&raws, &mut lost);
    let (renderer, rules) = match selector {
        None => generic(&raws, &mut lost),
        Some(Selector::Categories(field)) => categories(&raws, &field, &mut lost),
        Some(Selector::Steps(field)) => steps(&raws, &field, &mut lost),
    };
    if rules == 0 && classes.is_empty() {
        return Err("Stilde KentOS'un çizebileceği bir sınıf ya da kural yok.".into());
    }
    let labels = kentos_formats::style_labels::labelling(classes, &mut lost);
    Ok(Read {
        name: None,
        renderer: if rules == 0 { Value::Null } else { renderer },
        lost,
        rules,
        assets: Vec::new(),
        labels,
    })
}

/// The layers in runs that draw together: the same filter, scale range.
pub(super) fn runs<'a, 'b>(
    raws: &'b [Raw<'a>],
    key: &dyn Fn(&Raw<'a>) -> String,
) -> Vec<Vec<&'b Raw<'a>>> {
    let mut out: Vec<Vec<&Raw<'a>>> = Vec::new();
    let mut last: Option<String> = None;
    for r in raws {
        let k = key(r);
        if last.as_deref() == Some(k.as_str()) {
            if let Some(run) = out.last_mut() {
                run.push(r);
            }
        } else {
            out.push(vec![r]);
            last = Some(k);
        }
    }
    out
}

pub(super) fn run_key(r: &Raw<'_>) -> String {
    format!(
        "{:?}|{:?}|{:?}",
        r.filter.as_ref().map(filter_text),
        r.min_scale,
        r.max_scale
    )
}

pub(super) fn generic(raws: &[Raw<'_>], lost: &mut Vec<String>) -> (Value, usize) {
    let groups = runs(raws, &run_key);
    let mut rules: Vec<RuleIn> = Vec::new();
    for (i, g) in groups.iter().enumerate() {
        let first = g[0];
        let symbols = symbols_at(g, &Class::First, lost);
        let fallback = format!("Kural {}", i + 1);
        rules.push(RuleIn {
            label: label_of(first, fallback),
            filter: first.filter.clone(),
            is_else: false,
            min_scale: first.min_scale,
            max_scale: first.max_scale,
            symbols,
        });
    }
    if rules.len() == 1
        && rules[0].filter.is_none()
        && rules[0].min_scale.is_none()
        && rules[0].max_scale.is_none()
    {
        let symbols = rules.remove(0).symbols;
        return (json!({ "type": "single", "symbols": symbols }), 1);
    }
    let n = rules.len();
    match recognised(&rules) {
        Some(v) => (v, n),
        None => (rules_value(rules), n),
    }
}

pub(super) fn categories(raws: &[Raw<'_>], field: &str, lost: &mut Vec<String>) -> (Value, usize) {
    let split: Vec<(Option<Vec<String>>, Option<Filter>)> = raws
        .iter()
        .map(|r| split_members(&r.filter, field))
        .collect();
    // Segments: runs of layers with the same members, rest of the filter and scale range.
    let mut segments: Vec<Vec<usize>> = Vec::new();
    for i in 0..raws.len() {
        let same = segments.last().is_some_and(|s| {
            let j = s[0];
            split[j] == split[i]
                && raws[j].min_scale == raws[i].min_scale
                && raws[j].max_scale == raws[i].max_scale
        });
        if same {
            if let Some(s) = segments.last_mut() {
                s.push(i);
            }
        } else {
            segments.push(vec![i]);
        }
    }
    let labels: Map<String, Value> = raws
        .iter()
        .find_map(|r| {
            r.src
                .metadata
                .get("kentos:labels")
                .and_then(Value::as_object)
                .cloned()
        })
        .unwrap_or_default();
    let label_of_value = |v: &str| -> String {
        labels
            .get(v)
            .and_then(Value::as_str)
            .map_or_else(|| v.to_owned(), str::to_owned)
    };
    let direct = segments.len() == 1
        && split[0].1.is_none()
        && raws[0].min_scale.is_none()
        && raws[0].max_scale.is_none();
    let mut cats: Vec<Value> = Vec::new();
    let mut other: Option<Value> = None;
    let mut rules: Vec<RuleIn> = Vec::new();
    let mut count = 0usize;
    for seg in &segments {
        let members = &split[seg[0]].0;
        let rest = split[seg[0]].1.clone();
        let layers: Vec<&Raw<'_>> = seg.iter().map(|i| &raws[*i]).collect();
        let mut values: Vec<String> = Vec::new();
        match members {
            Some(m) => values.extend(m.iter().cloned()),
            None => {
                for r in &layers {
                    for (_, p) in &r.paint {
                        if let Prop::Match { field: f, arms, .. } = p
                            && f == field
                        {
                            for (labels, _) in arms {
                                for l in labels {
                                    if !values.contains(l) {
                                        values.push(l.clone());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        for v in &values {
            let symbols = symbols_at(&layers, &Class::Value(v.clone()), lost);
            let label = label_of_value(v);
            count += 1;
            if direct {
                cats.push(json!({ "value": v, "label": label, "symbols": symbols }));
            } else {
                let lit = match v.parse::<f64>() {
                    Ok(x) if num(x) == *v => Lit::Num(x),
                    _ => Lit::Text(v.clone()),
                };
                rules.push(RuleIn {
                    label,
                    filter: conj(
                        rest.clone(),
                        Some(Filter::Cmp(Op::Eq, field.to_owned(), lit)),
                    ),
                    is_else: false,
                    min_scale: layers[0].min_scale,
                    max_scale: layers[0].max_scale,
                    symbols,
                });
            }
        }
        if members.is_none() {
            let symbols = symbols_at(&layers, &Class::Other, lost);
            count += 1;
            if direct {
                other = Some(symbols);
            } else {
                let any: Vec<Filter> = values
                    .iter()
                    .map(|v| {
                        Filter::Cmp(
                            Op::Eq,
                            field.to_owned(),
                            match v.parse::<f64>() {
                                Ok(x) if num(x) == *v => Lit::Num(x),
                                _ => Lit::Text(v.clone()),
                            },
                        )
                    })
                    .collect();
                let none_of = (!any.is_empty()).then(|| Filter::Not(Box::new(Filter::Or(any))));
                let filter = conj(rest.clone(), none_of);
                rules.push(RuleIn {
                    label: "Diğerleri".into(),
                    is_else: filter.is_none(),
                    filter,
                    min_scale: layers[0].min_scale,
                    max_scale: layers[0].max_scale,
                    symbols,
                });
            }
        }
    }
    if direct {
        let mut v =
            json!({ "type": "categorized", "expr": format!("[{field}]"), "categories": cats });
        if let Some(o) = other {
            v["other"] = o;
        }
        (v, count)
    } else {
        (rules_value(rules), count)
    }
}

pub(super) fn steps(raws: &[Raw<'_>], field: &str, lost: &mut Vec<String>) -> (Value, usize) {
    let mut cuts: Vec<f64> = Vec::new();
    for r in raws {
        for (_, p) in &r.paint {
            if let Prop::Step {
                field: f, stops, ..
            } = p
                && f == field
            {
                cuts.extend(stops.iter().map(|s| s.0));
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    let split: Vec<_> = raws
        .iter()
        .map(|r| split_bounds(&r.filter, field))
        .collect();
    let mut segments: Vec<Vec<usize>> = Vec::new();
    for i in 0..raws.len() {
        let same = segments.last().is_some_and(|s| {
            let j = s[0];
            split[j] == split[i]
                && raws[j].min_scale == raws[i].min_scale
                && raws[j].max_scale == raws[i].max_scale
        });
        if same {
            if let Some(s) = segments.last_mut() {
                s.push(i);
            }
        } else {
            segments.push(vec![i]);
        }
    }
    let labels: Vec<String> = raws
        .iter()
        .find_map(|r| {
            r.src
                .metadata
                .get("kentos:labels")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .map(|l| l.as_str().unwrap_or("").to_owned())
                        .collect()
                })
        })
        .unwrap_or_default();
    let direct = segments.len() == 1
        && split[0].0.is_some()
        && split[0].1.is_some_and(|h| h.1)
        && split[0].2.is_none()
        && raws[0].min_scale.is_none()
        && raws[0].max_scale.is_none();
    let mut classes: Vec<Value> = Vec::new();
    let mut rules: Vec<RuleIn> = Vec::new();
    let mut count = 0usize;
    for seg in &segments {
        let (lo, hi, rest) = split[seg[0]].clone();
        let layers: Vec<&Raw<'_>> = seg.iter().map(|i| &raws[*i]).collect();
        // The interval edges inside the filter's bounds.
        let inside: Vec<f64> = cuts
            .iter()
            .copied()
            .filter(|c| lo.is_none_or(|l| *c > l) && hi.is_none_or(|h| *c < h.0))
            .collect();
        let mut edges: Vec<Option<f64>> = vec![lo];
        edges.extend(inside.iter().map(|c| Some(*c)));
        edges.push(hi.map(|h| h.0));
        for k in 0..edges.len() - 1 {
            let class = match edges[k] {
                Some(x) => Class::Low(x),
                None => Class::First,
            };
            let symbols = symbols_at(&layers, &class, lost);
            let (a, b) = (edges[k], edges[k + 1]);
            let default_label = match (a, b) {
                (Some(a), Some(b)) => format!("{} - {}", num(a), num(b)),
                (Some(a), None) => format!("≥ {}", num(a)),
                (None, Some(b)) => format!("< {}", num(b)),
                (None, None) => "Tümü".into(),
            };
            let label = labels
                .get(count)
                .filter(|l| !l.is_empty())
                .cloned()
                .unwrap_or(default_label);
            count += 1;
            if direct && let (Some(a), Some(b)) = (a, b) {
                classes.push(json!({ "min": a, "max": b, "label": label, "symbols": symbols }));
                continue;
            }
            let mut parts: Vec<Filter> = Vec::new();
            if let Some(a) = a {
                parts.push(Filter::Cmp(Op::Ge, field.to_owned(), Lit::Num(a)));
            }
            if let Some(b) = b {
                let last = k + 2 == edges.len();
                let op = if last && hi.is_some_and(|h| h.1) {
                    Op::Le
                } else {
                    Op::Lt
                };
                parts.push(Filter::Cmp(op, field.to_owned(), Lit::Num(b)));
            }
            let bound = (!parts.is_empty()).then(|| and_of(parts));
            rules.push(RuleIn {
                label,
                filter: conj(rest.clone(), bound),
                is_else: false,
                min_scale: layers[0].min_scale,
                max_scale: layers[0].max_scale,
                symbols,
            });
        }
    }
    if direct {
        (
            json!({ "type": "graduated", "expr": format!("[{field}]"), "classes": classes }),
            count,
        )
    } else {
        (rules_value(rules), count)
    }
}
