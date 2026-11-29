//! A QML style read back into a layer style (lib.rs re-exports it).

use super::*;

// ─── Reading ──────────────────────────────────────────────────────────────────────────────────────────

pub(super) type Node<'a, 'i> = roxmltree::Node<'a, 'i>;

pub(super) fn child<'a, 'i>(n: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    n.children()
        .find(|c| c.is_element() && c.tag_name().name() == name)
}

/// A symbol layer's options: QML 3's `<Option type="Map">` or QML 2's `<prop k v>`.
pub(super) fn props(layer: Node<'_, '_>) -> Map<String, Value> {
    let mut m = Map::new();
    if let Some(map) = child(layer, "Option") {
        for o in map.children().filter(|c| c.is_element()) {
            if let (Some(k), Some(v)) = (o.attribute("name"), o.attribute("value")) {
                m.insert(k.into(), json!(v));
            }
        }
    }
    for p in layer
        .children()
        .filter(|c| c.is_element() && c.tag_name().name() == "prop")
    {
        if let (Some(k), Some(v)) = (p.attribute("k"), p.attribute("v")) {
            m.insert(k.into(), json!(v));
        }
    }
    m
}

pub(super) fn prop<'m>(m: &'m Map<String, Value>, k: &str) -> Option<&'m str> {
    m.get(k).and_then(Value::as_str)
}

pub(super) fn prop_num(m: &Map<String, Value>, k: &str) -> Option<f64> {
    prop(m, k).and_then(|v| v.trim().parse::<f64>().ok())
}

/// A QML colour (`r,g,b,a[,rgb:…]`, or `#rrggbb`) as KentOS's; none when it is fully transparent.
pub(super) fn colour_in(text: Option<&str>) -> Option<String> {
    let t = text?.trim();
    if t.starts_with('#') {
        return colour(&json!(t)).map(|(rgb, a)| colour_with(&rgb, Some(a)));
    }
    let p: Vec<u8> = t
        .split(',')
        .take(4)
        .filter_map(|x| x.trim().parse::<u8>().ok())
        .collect();
    if p.len() < 3 {
        return None;
    }
    let a = p.get(3).copied().unwrap_or(255);
    if a == 0 {
        return None;
    }
    let rgb = format!("#{:02x}{:02x}{:02x}", p[0], p[1], p[2]);
    Some(colour_with(&rgb, Some(f64::from(a) / 255.0)))
}

/// A size in QML's unit as KentOS's: the value and its unit, or none (a percentage).
pub(super) fn size_in(v: f64, unit: Option<&str>) -> Option<(f64, &'static str)> {
    Some(match unit.unwrap_or("MM") {
        "MM" => (v, "mm"),
        "Point" => (v * POINT_MM, "mm"),
        "Inch" => (v * 25.4, "mm"),
        "Pixel" => (v, "px"),
        // The map's unit: metres in the projected systems KentOS's projects have.
        "MapUnit" | "RenderMetersInMapUnits" => (v, "m"),
        _ => return None,
    })
}

/// A size in `unit` as `to` (the layer's own unit): the paper units turn into each other, the others only stay.
pub(super) fn size_as(v: f64, unit: Option<&str>, to: &str) -> Option<f64> {
    let (v, u) = size_in(v, unit)?;
    (u == to).then_some(v)
}

/// What a symbol layer has that the reader leaves.
/// A symbol layer's active data-defined properties, in order: the property's name and its expression as QML writes
/// it (a field is `"field"`).
pub(super) fn dd_props(layer: Node<'_, '_>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Some(props) = layer
        .children()
        .find(|c| c.is_element() && c.tag_name().name() == "data_defined_properties")
        .and_then(|d| child(d, "Option"))
        .and_then(|m| {
            m.children()
                .find(|c| c.is_element() && c.attribute("name") == Some("properties"))
        })
    else {
        return out;
    };
    for p in props.children().filter(|c| c.is_element()) {
        let get = |k: &str| {
            p.children()
                .find(|c| c.is_element() && c.attribute("name") == Some(k))
                .and_then(|c| c.attribute("value"))
        };
        if get("active") != Some("true") {
            continue;
        }
        let name = p.attribute("name").unwrap_or("").to_owned();
        let expr = match (get("type"), get("field"), get("expression")) {
            (Some("2"), Some(f), _) => format!("\"{}\"", f.replace('"', "\"\"")),
            (_, _, Some(e)) => e.to_owned(),
            (_, Some(f), None) => format!("\"{}\"", f.replace('"', "\"\"")),
            _ => continue,
        };
        out.push((name, expr));
    }
    out
}

/// One data-defined property KentOS takes: QML's name, the KentOS layer type it goes to, the key it becomes and
/// whether it turns the other way (an angle).
pub(super) type DdTake = (&'static str, &'static str, &'static str, bool);

/// The layer's data-defined values KentOS takes (`supported`); the static value stays the fallback. The others are said.
pub(super) fn take_dd(
    layer: Node<'_, '_>,
    supported: &[DdTake],
    taken: &mut [Value],
    lost: &mut Vec<String>,
    what: &str,
) {
    for (name, q) in dd_props(layer) {
        let Some(&(_, kind, key, negate)) = supported.iter().find(|(p, _, _, _)| *p == name) else {
            lost.push(format!(
                "{what}: QML'in “{name}” veriye bağlı değeri KentOS'un bu katmanında yok; sabit değeri alındı"
            ));
            continue;
        };
        let Some(e) = kentos_value(&q) else {
            lost.push(format!(
                "{what}: “{name}” değerinin “{q}” ifadesi KentOS'un ifadesine çevrilemedi; sabit değeri alındı"
            ));
            continue;
        };
        let Some(t) = taken
            .iter_mut()
            .find(|t| t.get("type").and_then(Value::as_str) == Some(kind))
        else {
            lost.push(format!(
                "{what}: QML'in “{name}” veriye bağlı değerinin katmanı alınmadı; değer alınmadı"
            ));
            continue;
        };
        let expr = if negate { negated(&e) } else { e };
        t[key] = match t.get(key).filter(|f| !f.is_null()).cloned() {
            Some(fallback) => json!({ "expr": expr, "fallback": fallback }),
            None => json!({ "expr": expr }),
        };
    }
}

/// The names of the layer's active data-defined properties.
pub(super) fn dd_names(layer: Node<'_, '_>) -> Vec<String> {
    dd_props(layer).into_iter().map(|(n, _)| n).collect()
}

pub(super) fn read_line(
    m: &Map<String, Value>,
    id: String,
    dd_color: bool,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<Value> {
    let style = prop(m, "line_style").unwrap_or("solid");
    if style == "no" {
        return None;
    }
    let color = colour_in(prop(m, "line_color").or(prop(m, "color")));
    if color.is_none() && !dd_color {
        return None;
    }
    let (width, unit) = size_in(
        prop_num(m, "line_width").unwrap_or(0.26),
        prop(m, "line_width_unit"),
    )
    .unwrap_or_else(|| {
        lost.push(format!(
            "{what}: çizginin yüzde boyu KentOS'ta yok; 0,26 mm alındı"
        ));
        (0.26, "mm")
    });
    let mut l = json!({ "id": id, "type": "simpleLine", "width": width, "unit": unit });
    if let Some(c) = color {
        l["color"] = json!(c);
    }
    let custom = prop(m, "use_custom_dash") == Some("1");
    let dash: Option<Vec<f64>> = if custom {
        let unit_of = prop(m, "customdash_unit");
        let d: Vec<f64> = prop(m, "customdash")
            .unwrap_or("")
            .split(';')
            .filter_map(|p| p.trim().parse::<f64>().ok())
            .filter_map(|v| size_as(v, unit_of, unit))
            .collect();
        if d.is_empty() && !prop(m, "customdash").unwrap_or("").is_empty() {
            lost.push(format!(
                "{what}: kesiklerin birimi çizginin biriminden başka; kesikler alınmadı"
            ));
        }
        (!d.is_empty()).then_some(d)
    } else {
        // Qt's patterns, in widths of the pen (a hairline is one).
        let w = if width > 0.0 { width } else { 1.0 };
        let pattern: &[f64] = match style {
            "dash" => &[4.0, 2.0],
            "dot" => &[1.0, 2.0],
            "dash dot" => &[4.0, 2.0, 1.0, 2.0],
            "dash dot dot" => &[4.0, 2.0, 1.0, 2.0, 1.0, 2.0],
            _ => &[],
        };
        (!pattern.is_empty()).then(|| pattern.iter().map(|p| round3(p * w)).collect())
    };
    if let Some(d) = dash {
        l["dash"] = json!(d);
    }
    l["cap"] = json!(match prop(m, "capstyle").unwrap_or("square") {
        "round" => "round",
        "flat" => "butt",
        _ => "square",
    });
    l["join"] = json!(match prop(m, "joinstyle").unwrap_or("bevel") {
        "round" => "round",
        "miter" => "miter",
        _ => "bevel",
    });
    match prop(m, "ring_filter") {
        Some("1") => l["rings"] = json!("exterior"),
        Some("2") => l["rings"] = json!("interior"),
        _ => {}
    }
    if prop_num(m, "offset").is_some_and(|o| o != 0.0) {
        lost.push(format!("{what}: çizginin paralel kaydırması alınmadı"));
    }
    if prop_num(m, "trim_distance_start").is_some_and(|o| o != 0.0)
        || prop_num(m, "trim_distance_end").is_some_and(|o| o != 0.0)
    {
        lost.push(format!("{what}: çizginin uçlardan kırpması alınmadı"));
    }
    Some(l)
}

/// An ellipse marker's properties as a simple marker's: its shape (`rectangle` a square), its larger side the size
/// (different sides said).
pub(super) fn ellipse_props(
    m: &Map<String, Value>,
    lost: &mut Vec<String>,
    what: &str,
) -> Map<String, Value> {
    let mut pm = m.clone();
    let name = match prop(m, "symbol_name").unwrap_or("circle") {
        "rectangle" => "square",
        n => n,
    };
    pm.insert("name".into(), json!(name));
    let (w, h) = (prop_num(m, "symbol_width"), prop_num(m, "symbol_height"));
    let size = match (w, h) {
        (Some(w), Some(h)) => {
            if (w - h).abs() > 1e-9 {
                lost.push(format!(
                    "{what}: elips işaretinin eni ve boyu farklı; büyüğü boy alındı"
                ));
            }
            w.max(h)
        }
        (Some(x), None) | (None, Some(x)) => x,
        (None, None) => 2.0,
    };
    pm.insert("size".into(), json!(num(size)));
    if let Some(u) = m.get("symbol_width_unit") {
        pm.insert("size_unit".into(), u.clone());
    }
    pm
}

/// A filled marker's properties as a simple marker's: the fill and outline of its fill sub-symbol.
pub(super) fn filled_props(
    layer: Node<'_, '_>,
    m: &Map<String, Value>,
    lost: &mut Vec<String>,
    what: &str,
) -> Map<String, Value> {
    let mut pm = m.clone();
    pm.remove("color");
    pm.insert("outline_style".into(), json!("no"));
    match child(layer, "symbol").and_then(|sub| read_symbol(sub, lost, what)) {
        Some((k, sym)) if k == "fill" => {
            let layers = sym["layers"].as_array().cloned().unwrap_or_default();
            if let Some(c) = layers
                .iter()
                .find(|l| l["type"] == "simpleFill")
                .and_then(|l| l["color"].as_str())
            {
                pm.insert("color".into(), json!(c));
            }
            if let Some(l) = layers.iter().find(|l| l["type"] == "simpleLine")
                && let Some(c) = l["color"].as_str()
            {
                pm.insert("outline_style".into(), json!("solid"));
                pm.insert("outline_color".into(), json!(c));
                pm.insert(
                    "outline_width".into(),
                    json!(num(l["width"].as_f64().unwrap_or(0.0))),
                );
                pm.insert(
                    "outline_width_unit".into(),
                    json!(unit_out(l["unit"].as_str().unwrap_or("mm"))),
                );
            }
        }
        _ => lost.push(format!("{what}: dolgulu işaretin dolgusu alınmadı")),
    }
    pm
}

pub(super) fn read_marker(m: &Map<String, Value>, lost: &mut Vec<String>, what: &str) -> Value {
    let name = prop(m, "name").unwrap_or("circle");
    let shape = SHAPES
        .iter()
        .find(|(_, q)| *q == name)
        .map(|(k, _)| *k)
        .or_else(|| SHAPES_IN.iter().find(|(q, _)| *q == name).map(|(_, k)| *k))
        .unwrap_or_else(|| {
            lost.push(format!(
                "{what}: “{name}” işareti KentOS'ta yok; kare alındı"
            ));
            "square"
        });
    let (size, unit) = size_in(prop_num(m, "size").unwrap_or(2.0), prop(m, "size_unit"))
        .unwrap_or_else(|| {
            lost.push(format!(
                "{what}: işaretin yüzde boyu KentOS'ta yok; 2 mm alındı"
            ));
            (2.0, "mm")
        });
    let fill = colour_in(prop(m, "color"));
    let mut v = json!({ "id": "p", "type": "shape", "shape": shape, "size": size, "unit": unit, "fill": fill });
    if prop(m, "outline_style") != Some("no")
        && let Some(stroke) = colour_in(prop(m, "outline_color"))
    {
        v["stroke"] = json!(stroke);
        let w = prop_num(m, "outline_width").unwrap_or(0.0);
        match size_as(w, prop(m, "outline_width_unit"), unit) {
            Some(w) => v["strokeWidth"] = json!(w),
            None => lost.push(format!(
                "{what}: işaretin çizgi kalınlığının birimi boyununkinden başka; kalınlık alınmadı"
            )),
        }
    }
    if let Some(a) = prop_num(m, "angle").filter(|a| *a != 0.0) {
        // QML turns clockwise, KentOS counter-clockwise.
        v["rotation"] = json!(-a);
    }
    if prop(m, "offset").is_some_and(|o| {
        o.split(',')
            .any(|x| x.trim().parse::<f64>().is_ok_and(|x| x != 0.0))
    }) {
        lost.push(format!("{what}: işaretin kaydırması alınmadı"));
    }
    if prop(m, "horizontal_anchor_point").is_some_and(|a| a != "1")
        || prop(m, "vertical_anchor_point").is_some_and(|a| a != "1")
    {
        lost.push(format!("{what}: işaretin bağlantı noktası alınmadı"));
    }
    if prop(m, "scale_method") == Some("area") {
        lost.push(format!("{what}: işaretin alana göre ölçeklenmesi alınmadı"));
    }
    v
}

thread_local! {
    /// The SVG drawings the QML being read carried (`base64:` in an SVG marker), by the ids the markers refer to.
    static ASSETS: std::cell::RefCell<Vec<StyleAsset>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// An SVG marker as KentOS's: the drawing a `base64:` name carries becomes a library drawing (`assets`), a file's
/// path cannot be read here.
pub(super) fn read_svg_marker(
    m: &Map<String, Value>,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<Value> {
    let name = prop(m, "name").unwrap_or("");
    let encoded = name
        .strip_prefix("base64:")
        .or_else(|| name.strip_prefix("data:image/svg+xml;base64,"));
    let svg = encoded
        .and_then(kentos_formats::style_extras::b64_decode)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .filter(|t| kentos_formats::style_extras::looks_like_svg(t));
    let Some(svg) = svg else {
        lost.push(format!(
            "{what}: SVG işareti “{}” dosyasına bağlı; KentOS çizimin içindeki SVG'yi alır, dosyayı okumaz; işaret alınmadı",
            name.chars().take(60).collect::<String>()
        ));
        return None;
    };
    let id = kentos_formats::style_extras::asset_id("qml", &svg);
    ASSETS.with(|a| {
        let mut a = a.borrow_mut();
        if !a.iter().any(|x| x.id == id) {
            a.push(StyleAsset {
                id: id.clone(),
                name: "QML'den gelen SVG işareti".into(),
                svg,
            });
        }
    });
    let (size, unit) = size_in(prop_num(m, "size").unwrap_or(2.0), prop(m, "size_unit"))
        .unwrap_or_else(|| {
            lost.push(format!(
                "{what}: işaretin yüzde boyu KentOS'ta yok; 2 mm alındı"
            ));
            (2.0, "mm")
        });
    let mut v = json!({ "id": "v", "type": "svg", "asset": id, "size": size, "unit": unit });
    if let Some(c) = colour_in(prop(m, "color")) {
        v["fill"] = json!(c);
    }
    if let Some(c) = colour_in(prop(m, "outline_color")) {
        v["stroke"] = json!(c);
    }
    marker_pose(m, &mut v, lost, what);
    Some(v)
}

/// What a QML marker layer's angle, offset and anchor say about a KentOS marker (the angle turns the other way).
pub(super) fn marker_pose(
    m: &Map<String, Value>,
    v: &mut Value,
    lost: &mut Vec<String>,
    what: &str,
) {
    if let Some(a) = prop_num(m, "angle").filter(|a| *a != 0.0) {
        v["rotation"] = json!(-a);
    }
    if prop(m, "offset").is_some_and(|o| {
        o.split(',')
            .any(|x| x.trim().parse::<f64>().is_ok_and(|x| x != 0.0))
    }) {
        lost.push(format!("{what}: işaretin kaydırması alınmadı"));
    }
    if prop(m, "horizontal_anchor_point").is_some_and(|a| a != "1")
        || prop(m, "vertical_anchor_point").is_some_and(|a| a != "1")
    {
        lost.push(format!("{what}: işaretin bağlantı noktası alınmadı"));
    }
}

/// A font marker as KentOS's text marker: the character, its font, its style (bold, italic), its colour, its outline
/// as the halo.
pub(super) fn read_font_marker(
    m: &Map<String, Value>,
    lost: &mut Vec<String>,
    what: &str,
) -> Value {
    let (size, unit) = size_in(prop_num(m, "size").unwrap_or(2.0), prop(m, "size_unit"))
        .unwrap_or_else(|| {
            lost.push(format!(
                "{what}: işaretin yüzde boyu KentOS'ta yok; 2 mm alındı"
            ));
            (2.0, "mm")
        });
    let mut v = json!({
        "id": "t", "type": "text", "text": prop(m, "chr").unwrap_or(""), "size": size, "unit": unit,
    });
    if let Some(f) = prop(m, "font").filter(|f| !f.is_empty()) {
        v["font"] = json!(f);
    }
    let style = prop(m, "font_style").unwrap_or("");
    if style.to_ascii_lowercase().contains("bold") {
        v["weight"] = json!(700);
    }
    if style.to_ascii_lowercase().contains("italic")
        || style.to_ascii_lowercase().contains("oblique")
    {
        v["italic"] = json!(true);
    }
    if let Some(c) = colour_in(prop(m, "color")) {
        v["color"] = json!(c);
    }
    if prop_num(m, "outline_width").is_some_and(|w| w > 0.0)
        && let Some(c) = colour_in(prop(m, "outline_color"))
    {
        match size_as(
            prop_num(m, "outline_width").unwrap_or(0.0),
            prop(m, "outline_width_unit"),
            unit,
        ) {
            Some(w) => v["halo"] = json!({ "color": c, "width": w }),
            None => lost.push(format!(
                "{what}: yazı işaretinin çizgi kalınlığının birimi boyununkinden başka; hale alınmadı"
            )),
        }
    }
    marker_pose(m, &mut v, lost, what);
    v
}

/// A gradient fill as KentOS's (docs/adr/0571 §1): the type (linear, radial as the sphere; the reflected half-box pair as
/// the cylinder), the box's direction turned by the angle, the two colours; the data-defined ones follow their colours.
/// Returns the layer and the data-defined properties it takes.
pub(super) fn read_gradient(
    layer: Node<'_, '_>,
    m: &Map<String, Value>,
    i: usize,
    lost: &mut Vec<String>,
    what: &str,
) -> (Value, Vec<DdTake>) {
    let pair = |k: &str, default: (f64, f64)| {
        prop(m, k)
            .and_then(|t| {
                let mut it = t.split(',').map(|x| x.trim().parse::<f64>().ok());
                Some((it.next()??, it.next()??))
            })
            .unwrap_or(default)
    };
    let p1 = pair("reference_point1", (0.5, 0.0));
    let p2 = pair("reference_point2", (0.5, 1.0));
    let kind = prop(m, "type")
        .or_else(|| prop(m, "gradient_type"))
        .unwrap_or("0");
    let spread = prop(m, "spread").unwrap_or("0");
    let (mut c1, mut c2) = (
        colour_in(prop(m, "color")),
        colour_in(prop(m, "gradient_color2")),
    );
    if prop(m, "color_type") == Some("1") {
        // QML 4 writes the ramp's colours in the layer's own properties, QML 3 in a `<colorramp>` of its own.
        let r = child(layer, "colorramp").map_or_else(|| m.clone(), props);
        match (colour_in(prop(&r, "color1")), colour_in(prop(&r, "color2"))) {
            (Some(a), Some(b)) => {
                c1 = Some(a);
                c2 = Some(b);
                if prop(&r, "stops").is_some_and(|t| !t.is_empty()) {
                    lost.push(format!(
                        "{what}: degradenin renk rampasının ara durakları alınmadı; ilk ve son rengi alındı"
                    ));
                }
            }
            _ => lost.push(format!(
                "{what}: degradenin renk rampası okunamadı; iki rengi alındı"
            )),
        }
    }
    let half = |a: (f64, f64), b: (f64, f64)| a == (0.0, 0.5) && b == (0.5, 0.5);
    let shape = match kind {
        "1" => "spherical",
        "2" => {
            lost.push(format!(
                "{what}: konik degrade KentOS'ta yok; doğrusal alındı"
            ));
            "linear"
        }
        _ if spread == "1" && half(p1, p2) => "cylinder",
        _ => "linear",
    };
    if shape != "cylinder" && spread != "0" && kind != "1" {
        lost.push(format!(
            "{what}: degradenin yansıtma ve yineleme yayılımı KentOS'ta yok (yalnız kutunun yarısıyla yansıtma silindir olur); alınmadı"
        ));
    }
    let mut g = json!({ "id": format!("g{i}"), "type": "gradientFill", "shape": shape });
    let mut takes: Vec<DdTake> = Vec::new();
    // QML's first colour is where its gradient starts: the box's west or edge, or the sphere's centre.
    let (k1, k2) = if shape == "spherical" {
        ("color2", "color")
    } else {
        ("color", "color2")
    };
    if let Some(c) = c1 {
        g[k1] = json!(c);
    }
    if let Some(c) = c2 {
        g[k2] = json!(c);
    }
    takes.push(("fillColor", "gradientFill", k1, false));
    takes.push(("color2", "gradientFill", k2, false));
    if shape != "spherical" {
        let along = kentos_num::atan2(-(p2.1 - p1.1), p2.0 - p1.0).to_degrees();
        let angle = (prop_num(m, "angle").unwrap_or(0.0) + along).rem_euclid(360.0);
        let angle = round3(angle);
        if angle != 0.0 {
            g["angle"] = json!(angle);
        }
        let standard = |a: (f64, f64), b: (f64, f64)| {
            (a == (0.0, 0.5) && b == (1.0, 0.5))
                || (a == (1.0, 0.5) && b == (0.0, 0.5))
                || (a == (0.5, 0.0) && b == (0.5, 1.0))
                || (a == (0.5, 1.0) && b == (0.5, 0.0))
                || half(a, b)
        };
        if !standard(p1, p2) || angle.rem_euclid(90.0) != 0.0 {
            lost.push(format!(
                "{what}: degradenin uçları QML'de kutunun kesirleriyle verilir; KentOS'ta kutunun doğrultudaki izdüşümüdür; yön alındı, renk geçişinin uzunluğu kutuya oturtuldu"
            ));
        }
    }
    if prop(m, "coordinate_mode") == Some("1") {
        lost.push(format!(
            "{what}: degradenin görünüm kutusuna göre koordinatı alınmadı (KentOS nesnenin kutusunu kullanır)"
        ));
    }
    if prop(m, "offset").is_some_and(|o| {
        o.split(',')
            .any(|x| x.trim().parse::<f64>().is_ok_and(|x| x != 0.0))
    }) {
        lost.push(format!("{what}: degradenin kaydırması alınmadı"));
    }
    (g, takes)
}

/// A point pattern fill as KentOS's pattern (docs/adr/0571 §2): its marker sub-symbol, cell spacing, the half-spacing
/// shift of every second row, rotation and offset.
pub(super) fn read_pattern(
    layer: Node<'_, '_>,
    m: &Map<String, Value>,
    i: usize,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<Value> {
    let Some((k, marker)) = child(layer, "symbol").and_then(|sub| read_symbol(sub, lost, what))
    else {
        lost.push(format!("{what}: nokta deseninin işareti alınmadı"));
        return None;
    };
    if k != "marker" {
        lost.push(format!("{what}: nokta deseninin işareti alınmadı"));
        return None;
    }
    let Some((sx, unit)) = size_in(
        prop_num(m, "distance_x").unwrap_or(15.0),
        prop(m, "distance_x_unit"),
    ) else {
        lost.push(format!(
            "{what}: nokta deseninin yüzde aralığı KentOS'ta yok; desen alınmadı"
        ));
        return None;
    };
    let Some(sy) = size_as(
        prop_num(m, "distance_y").unwrap_or(15.0),
        prop(m, "distance_y_unit"),
        unit,
    ) else {
        lost.push(format!(
            "{what}: nokta deseninin iki aralığının birimi ayrı; desen alınmadı"
        ));
        return None;
    };
    let mut v = json!({
        "id": format!("pt{i}"), "type": "patternFill", "marker": marker, "spacingX": sx, "spacingY": sy, "unit": unit,
    });
    let shift = |k: &str| prop_num(m, k).filter(|x| *x != 0.0);
    match (
        shift("displacement_x").map(|d| size_as(d, prop(m, "displacement_x_unit"), unit)),
        shift("displacement_y"),
    ) {
        (Some(Some(d)), None) if (d - sx / 2.0).abs() < 1e-9 => v["stagger"] = json!(true),
        (None, None) => {}
        _ => lost.push(format!(
            "{what}: nokta deseninin kayması KentOS'un yarım aralık kaymasından başka; alınmadı"
        )),
    }
    if let Some(a) = prop_num(m, "angle").filter(|a| *a != 0.0) {
        // QML turns the grid clockwise, KentOS counter-clockwise.
        v["angle"] = json!(-a);
    }
    let ox = prop_num(m, "offset_x").unwrap_or(0.0);
    let oy = prop_num(m, "offset_y").unwrap_or(0.0);
    if ox != 0.0 || oy != 0.0 {
        match (
            size_as(ox, prop(m, "offset_x_unit"), unit),
            size_as(oy, prop(m, "offset_y_unit"), unit),
        ) {
            // QML counts the offset's y downward, KentOS northward.
            (Some(x), Some(y)) => v["offset"] = json!([x, -y + 0.0]),
            _ => lost.push(format!(
                "{what}: nokta deseninin başlangıç kaymasının birimi aralığınkinden başka; alınmadı"
            )),
        }
    }
    if ["random_deviation_x", "random_deviation_y"]
        .iter()
        .any(|k| prop_num(m, k).is_some_and(|d| d != 0.0))
    {
        lost.push(format!(
            "{what}: nokta deseninin rastgele sapması KentOS'un sapmasıyla aynı değil; alınmadı"
        ));
    }
    Some(v)
}

/// A line pattern fill as KentOS's hatch: its angle, spacing and offset, its line's colour, width and dashes.
pub(super) fn read_hatch(
    layer: Node<'_, '_>,
    m: &Map<String, Value>,
    i: usize,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<Value> {
    let Some((spacing, unit)) = size_in(
        prop_num(m, "distance").unwrap_or(5.0),
        prop(m, "distance_unit"),
    ) else {
        lost.push(format!(
            "{what}: çizgi deseninin yüzde aralığı KentOS'ta yok; tarama alınmadı"
        ));
        return None;
    };
    let angle = prop_num(m, "angle")
        .or_else(|| prop_num(m, "lineangle"))
        .unwrap_or(45.0);
    let Some((k, sym)) = child(layer, "symbol").and_then(|sub| read_symbol(sub, lost, what)) else {
        lost.push(format!("{what}: çizgi deseninin çizgisi alınmadı"));
        return None;
    };
    let line = sym
        .get("layers")
        .and_then(Value::as_array)
        .and_then(|l| l.first())
        .filter(|l| k == "line" && l.get("type").and_then(Value::as_str) == Some("simpleLine"))
        .cloned();
    let Some(line) = line else {
        lost.push(format!(
            "{what}: çizgi deseninin çizgisi basit çizgi değil; tarama alınmadı"
        ));
        return None;
    };
    if sym
        .get("layers")
        .and_then(Value::as_array)
        .is_some_and(|l| l.len() > 1)
    {
        lost.push(format!(
            "{what}: çizgi deseninin çizgisinin yalnız ilk katmanı alındı"
        ));
    }
    let mut h = json!({
        "id": format!("h{i}"), "type": "hatchFill", "angle": angle, "spacing": spacing, "unit": unit,
        "color": line.get("color").cloned().unwrap_or(json!("#000000")), "width": 0.0,
    });
    let same = line.get("unit").and_then(Value::as_str) == Some(unit);
    if same {
        h["width"] = line.get("width").cloned().unwrap_or(json!(0.0));
        if let Some(d) = line.get("dash") {
            h["dash"] = d.clone();
        }
    } else if line
        .get("width")
        .and_then(Value::as_f64)
        .is_some_and(|w| w > 0.0)
    {
        lost.push(format!(
            "{what}: çizgi deseninin çizgisinin birimi aralığınkinden başka; kalınlığı ve kesikleri alınmadı"
        ));
    }
    if let Some(o) = prop_num(m, "offset").filter(|o| *o != 0.0) {
        match size_as(o, prop(m, "offset_unit"), unit) {
            Some(o) => h["offset"] = json!(o),
            None => lost.push(format!(
                "{what}: çizgi deseninin kaydırmasının birimi aralığınkinden başka; alınmadı"
            )),
        }
    }
    Some(h)
}

/// A marker line as KentOS's: its first placement KentOS has, interval, offset along the line, rotation and marker.
pub(super) fn read_marker_line(
    layer: Node<'_, '_>,
    m: &Map<String, Value>,
    i: usize,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<Value> {
    let names = prop(m, "placements")
        .or_else(|| prop(m, "placement"))
        .unwrap_or("Interval");
    let mut placement = None;
    for n in names
        .split(['|', ','])
        .map(str::trim)
        .filter(|n| !n.is_empty())
    {
        let found = PLACEMENTS
            .iter()
            .find(|(_, q)| q.eq_ignore_ascii_case(n))
            .map(|(k, _)| *k);
        match (found, placement) {
            (Some(k), None) => placement = Some(k),
            _ => lost.push(format!(
                "{what}: işaretli çizginin “{n}” yerleşimi alınmadı (KentOS'ta tek yerleşim)"
            )),
        }
    }
    let Some(placement) = placement else {
        lost.push(format!(
            "{what}: işaretli çizginin yerleşimi KentOS'ta yok; katman alınmadı"
        ));
        return None;
    };
    let Some((interval, unit)) = size_in(
        prop_num(m, "interval").unwrap_or(3.0),
        prop(m, "interval_unit"),
    ) else {
        lost.push(format!(
            "{what}: işaretli çizginin yüzde aralığı KentOS'ta yok; katman alınmadı"
        ));
        return None;
    };
    let Some((k, marker)) = child(layer, "symbol").and_then(|sub| read_symbol(sub, lost, what))
    else {
        lost.push(format!("{what}: işaretli çizginin işareti alınmadı"));
        return None;
    };
    if k != "marker" {
        lost.push(format!("{what}: işaretli çizginin işareti alınmadı"));
        return None;
    }
    let mut l = json!({
        "id": format!("m{i}"), "type": "markerLine", "marker": marker, "placement": placement,
        "interval": interval, "unit": unit, "rotate": prop(m, "rotate") != Some("0"),
    });
    if let Some(o) = prop_num(m, "offset_along_line").filter(|o| *o != 0.0) {
        match size_as(o, prop(m, "offset_along_line_unit"), unit) {
            Some(o) => l["offsetAlong"] = json!(o),
            None => lost.push(format!(
                "{what}: işaretli çizginin baştan uzaklığının birimi aralığınkinden başka; alınmadı"
            )),
        }
    }
    match prop(m, "ring_filter") {
        Some("1") => l["rings"] = json!("exterior"),
        Some("2") => l["rings"] = json!("interior"),
        _ => {}
    }
    if prop_num(m, "offset").is_some_and(|o| o != 0.0) {
        lost.push(format!(
            "{what}: işaretli çizginin paralel kaydırması alınmadı"
        ));
    }
    Some(l)
}

/// A QML `<symbol>` as KentOS's, and its class key.
pub(super) fn read_symbol(
    s: Node<'_, '_>,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<(String, Value)> {
    let t = s.attribute("type").unwrap_or("");
    let key = match t {
        "fill" | "line" | "marker" => t.to_owned(),
        other => {
            lost.push(format!("{what}: “{other}” simgesi alınmadı"));
            return None;
        }
    };
    let mut layers = Vec::new();
    for (i, layer) in s
        .children()
        .filter(|c| c.is_element() && c.tag_name().name() == "layer")
        .enumerate()
    {
        let class = layer.attribute("class").unwrap_or("");
        let m = props(layer);
        let names = dd_names(layer);
        let has = |p: &str| names.iter().any(|n| n == p);
        let mut taken: Vec<Value> = Vec::new();
        let mut supported: Vec<DdTake> = Vec::new();
        match (key.as_str(), class) {
            ("fill", "SimpleFill") => {
                supported = vec![
                    ("fillColor", "simpleFill", "color", false),
                    ("outlineColor", "simpleLine", "color", false),
                    ("outlineWidth", "simpleLine", "width", false),
                ];
                if prop(&m, "style").unwrap_or("solid") == "solid" {
                    let c = colour_in(prop(&m, "color"));
                    if c.is_some() || has("fillColor") {
                        let mut f = json!({ "id": format!("f{i}"), "type": "simpleFill" });
                        if let Some(c) = c {
                            f["color"] = json!(c);
                        }
                        taken.push(f);
                    }
                } else if prop(&m, "style") != Some("no") {
                    lost.push(format!(
                        "{what}: “{}” fırça deseni KentOS'un dolgusuna çevrilmedi",
                        prop(&m, "style").unwrap_or("")
                    ));
                }
                if prop(&m, "outline_style").unwrap_or("solid") != "no" {
                    let line: Map<String, Value> = [
                        ("line_color", m.get("outline_color")),
                        ("line_width", m.get("outline_width")),
                        ("line_width_unit", m.get("outline_width_unit")),
                        ("line_style", m.get("outline_style")),
                        ("joinstyle", m.get("joinstyle")),
                    ]
                    .into_iter()
                    .filter_map(|(k, v)| v.map(|v| (k.to_owned(), v.clone())))
                    .collect();
                    if let Some(l) =
                        read_line(&line, format!("o{i}"), has("outlineColor"), lost, what)
                    {
                        taken.push(l);
                    }
                }
                if prop(&m, "offset").is_some_and(|o| {
                    o.split(',')
                        .any(|x| x.trim().parse::<f64>().is_ok_and(|x| x != 0.0))
                }) {
                    lost.push(format!("{what}: dolgunun kaydırması alınmadı"));
                }
            }
            ("fill" | "line", "SimpleLine") => {
                supported = vec![
                    ("outlineWidth", "simpleLine", "width", false),
                    ("outlineColor", "simpleLine", "color", false),
                ];
                if let Some(l) = read_line(&m, format!("l{i}"), has("outlineColor"), lost, what) {
                    taken.push(l);
                }
            }
            ("marker", "SimpleMarker") => {
                supported = vec![
                    ("size", "shape", "size", false),
                    ("angle", "shape", "rotation", true),
                    ("fillColor", "shape", "fill", false),
                    ("outlineColor", "shape", "stroke", false),
                ];
                taken.push(read_marker(&m, lost, what));
            }
            ("marker", "SvgMarker") => {
                supported = vec![
                    ("size", "svg", "size", false),
                    ("angle", "svg", "rotation", true),
                    ("fillColor", "svg", "fill", false),
                    ("outlineColor", "svg", "stroke", false),
                ];
                if let Some(v) = read_svg_marker(&m, lost, what) {
                    taken.push(v);
                }
            }
            ("marker", "FontMarker") => {
                supported = vec![
                    ("size", "text", "size", false),
                    ("angle", "text", "rotation", true),
                    ("fillColor", "text", "color", false),
                    ("char", "text", "text", false),
                ];
                taken.push(read_font_marker(&m, lost, what));
            }
            ("fill", "GradientFill") => {
                let (g, takes) = read_gradient(layer, &m, i, lost, what);
                supported = takes;
                taken.push(g);
            }
            ("fill", "PointPatternFill") => {
                if let Some(v) = read_pattern(layer, &m, i, lost, what) {
                    taken.push(v);
                }
            }
            ("fill", "LinePatternFill") => {
                if let Some(h) = read_hatch(layer, &m, i, lost, what) {
                    taken.push(h);
                }
            }
            ("fill" | "line", "MarkerLine") => {
                if let Some(l) = read_marker_line(layer, &m, i, lost, what) {
                    taken.push(l);
                }
            }
            ("fill", "CentroidFill") => {
                match child(layer, "symbol").and_then(|sub| read_symbol(sub, lost, what)) {
                    Some((k, sym)) if k == "marker" => {
                        let mut c = json!({ "id": format!("c{i}"), "type": "centroidMarker", "marker": sym });
                        if prop(&m, "point_on_surface") == Some("0") {
                            c["position"] = json!("centroid");
                        }
                        taken.push(c);
                    }
                    _ => lost.push(format!("{what}: merkez işaretinin simgesi alınmadı")),
                }
            }
            // QML's other marker and fill layers (docs/adr/0635 §7).
            ("marker", "EllipseMarker") => {
                supported = vec![
                    ("angle", "shape", "rotation", true),
                    ("fillColor", "shape", "fill", false),
                    ("outlineColor", "shape", "stroke", false),
                ];
                taken.push(read_marker(&ellipse_props(&m, lost, what), lost, what));
            }
            ("marker", "FilledMarker") => {
                supported = vec![
                    ("size", "shape", "size", false),
                    ("angle", "shape", "rotation", true),
                ];
                let pm = filled_props(layer, &m, lost, what);
                taken.push(read_marker(&pm, lost, what));
            }
            ("fill", "ShapeburstFill") => {
                lost.push(format!(
                    "{what}: QML'in kenardan yayılan degradesi (ShapeburstFill) KentOS'ta yok; ilk rengiyle düz dolgu alındı"
                ));
                if let Some(c) = colour_in(prop(&m, "color")) {
                    taken.push(json!({ "id": format!("f{i}"), "type": "simpleFill", "color": c }));
                }
            }
            (_, other) => lost.push(format!(
                "{what}: QML'in “{other}” simge katmanı KentOS'un katmanına çevrilmedi"
            )),
        }
        take_dd(layer, &supported, &mut taken, lost, what);
        if layer.attribute("enabled") == Some("0") {
            for l in &mut taken {
                l["enabled"] = json!(false);
            }
        }
        layers.extend(taken);
    }
    if layers.is_empty() {
        return None;
    }
    let mut v = json!({ "type": key, "layers": layers });
    if let Some(a) = s
        .attribute("alpha")
        .and_then(|a| a.parse::<f64>().ok())
        .filter(|a| *a < 1.0)
    {
        v["opacity"] = json!(a);
    }
    Some((key, v))
}

/// The `<symbols>` of a renderer by their names.
pub(super) fn symbols_of(
    renderer: Node<'_, '_>,
    lost: &mut Vec<String>,
) -> std::collections::HashMap<String, (String, Value)> {
    let mut out = std::collections::HashMap::new();
    if let Some(list) = child(renderer, "symbols") {
        for s in list
            .children()
            .filter(|c| c.is_element() && c.tag_name().name() == "symbol")
        {
            let name = s.attribute("name").unwrap_or("").to_owned();
            if let Some(sym) = read_symbol(s, lost, &format!("“{name}” simgesi")) {
                out.insert(name, sym);
            }
        }
    }
    out
}

/// A symbol as a set of KentOS: under its class's key.
pub(super) fn set_of(sym: Option<&(String, Value)>) -> Value {
    match sym {
        Some((k, v)) => json!({ k.clone(): v }),
        None => json!({}),
    }
}

pub(super) fn read_rules(
    parent: Node<'_, '_>,
    symbols: &std::collections::HashMap<String, (String, Value)>,
    lost: &mut Vec<String>,
    count: &mut usize,
) -> Vec<Value> {
    let mut out = Vec::new();
    for r in parent
        .children()
        .filter(|c| c.is_element() && c.tag_name().name() == "rule")
    {
        let label = r
            .attribute("label")
            .filter(|l| !l.is_empty())
            .map_or_else(|| format!("Kural {}", *count + 1), str::to_owned);
        let mut v = json!({ "label": label });
        match r
            .attribute("filter")
            .map(str::trim)
            .filter(|f| !f.is_empty())
        {
            Some(f) if f.eq_ignore_ascii_case("ELSE") => v["isElse"] = json!(true),
            Some(f) => match parse_qgis(f)
                .map(|filter| filter_text(&filter))
                .or_else(|| kentos_formats::style_expr::to_kentos(f))
            {
                Some(filter) => v["filter"] = json!(filter),
                None => {
                    lost.push(format!(
                        "“{label}” kuralının “{f}” süzgeci KentOS'un ifadesine çevrilemedi; kural ve alt kuralları alınmadı"
                    ));
                    continue;
                }
            },
            None => {}
        }
        *count += 1;
        v["id"] = json!(format!("r{count}"));
        if let Some(n) = r.attribute("symbol") {
            v["symbols"] = set_of(symbols.get(n));
        }
        for (attr, key) in [("scalemindenom", "minScale"), ("scalemaxdenom", "maxScale")] {
            if let Some(s) = r
                .attribute(attr)
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|s| *s > 0.0)
            {
                v[key] = json!(s);
            }
        }
        if r.attribute("checkstate") == Some("0") {
            v["enabled"] = json!(false);
        }
        let children = read_rules(r, symbols, lost, count);
        if !children.is_empty() {
            v["children"] = json!(children);
        }
        out.push(v);
    }
    out
}

/// KentOS's renderer of a QML: its `renderer-v2` as the renderer of the same kind.
pub fn read(text: &str) -> Result<Read, String> {
    ASSETS.with(|a| a.borrow_mut().clear());
    let mut read = read_in(text)?;
    read.assets = ASSETS.with(|a| std::mem::take(&mut *a.borrow_mut()));
    Ok(read)
}

/// KentOS's renderer of QML's `<renderer-v2>` and the classes and rules taken; `labels` when the QML has labels
/// (a single symbol KentOS cannot draw is then said, not refused).
pub(super) fn renderer_in(
    r: Node<'_, '_>,
    labels: bool,
    lost: &mut Vec<String>,
) -> Result<(Value, usize), String> {
    if let Some(got) = thematic::read(r, lost) {
        return got;
    }
    let symbols = symbols_of(r, lost);
    let kind = r.attribute("type").unwrap_or("");
    let attr_field = |lost: &mut Vec<String>| -> Option<String> {
        let a = r.attribute("attr").unwrap_or("").trim();
        let bare = a
            .strip_prefix('"')
            .and_then(|x| x.strip_suffix('"'))
            .map_or_else(|| a.to_owned(), |x| x.replace("\"\"", "\""));
        let plain = !bare.is_empty()
            && (a.starts_with('"') || bare.chars().all(|c| c.is_alphanumeric() || c == '_'));
        if plain {
            Some(bare)
        } else {
            lost.push(format!(
                "görünüşün “{a}” ifadesi bir alan değil; KentOS'un ifadesine çevrilemedi"
            ));
            None
        }
    };
    let (renderer, rules) = match kind {
        "singleSymbol" => {
            let sym = child(r, "symbols")
                .and_then(|s| s.children().find(|c| c.is_element()))
                .and_then(|s| s.attribute("name"))
                .and_then(|n| symbols.get(n));
            match sym {
                None if !labels => {
                    return Err("QML'in simgesi KentOS'un çizebileceği bir simge değil.".into());
                }
                // Its labels are taken still (docs/adr/0635 §3).
                None => {
                    lost.push(
                        "QML'in simgesi KentOS'un çizebileceği bir simge değil; görünüş alınmadı"
                            .into(),
                    );
                    (Value::Null, 0)
                }
                Some(_) => (json!({ "type": "single", "symbols": set_of(sym) }), 1),
            }
        }
        "categorizedSymbol" => {
            let Some(field) = attr_field(lost) else {
                return Err("Kategorili görünüşün alanı okunamadı.".into());
            };
            let mut cats = Vec::new();
            let mut other = None;
            let mut n = 0;
            for c in child(r, "categories")
                .into_iter()
                .flat_map(|c| c.children())
                .filter(|c| c.is_element() && c.tag_name().name() == "category")
            {
                let label = c.attribute("label").unwrap_or("");
                let set = set_of(c.attribute("symbol").and_then(|s| symbols.get(s)));
                let enabled = c.attribute("render") != Some("false");
                let vals: Vec<String> = c
                    .children()
                    .filter(|v| v.is_element() && v.tag_name().name() == "val")
                    .filter_map(|v| v.attribute("value").map(str::to_owned))
                    .collect();
                let null = c.attribute("type") == Some("NULL")
                    || (vals.is_empty() && c.attribute("value").is_none_or(str::is_empty));
                n += 1;
                if null && vals.is_empty() {
                    if other.is_some() {
                        lost.push(format!("ikinci “Diğerleri” sınıfı (“{label}”) alınmadı"));
                    } else {
                        other = Some(set);
                    }
                    continue;
                }
                let values = if vals.is_empty() {
                    vec![c.attribute("value").unwrap_or("").to_owned()]
                } else {
                    vals
                };
                for v in values {
                    let mut cat = json!({ "value": v, "label": if label.is_empty() { v.as_str() } else { label }, "symbols": set });
                    if !enabled {
                        cat["enabled"] = json!(false);
                    }
                    cats.push(cat);
                }
            }
            let mut v =
                json!({ "type": "categorized", "expr": format!("[{field}]"), "categories": cats });
            if let Some(o) = other {
                v["other"] = o;
            }
            (v, n)
        }
        "graduatedSymbol" => {
            let Some(field) = attr_field(lost) else {
                return Err("Aralıklı görünüşün alanı okunamadı.".into());
            };
            let mut classes = Vec::new();
            for c in child(r, "ranges")
                .into_iter()
                .flat_map(|c| c.children())
                .filter(|c| c.is_element() && c.tag_name().name() == "range")
            {
                let (Some(lo), Some(hi)) = (
                    c.attribute("lower").and_then(|x| x.parse::<f64>().ok()),
                    c.attribute("upper").and_then(|x| x.parse::<f64>().ok()),
                ) else {
                    continue;
                };
                let cl = json!({
                    "min": lo, "max": hi,
                    "label": c.attribute("label").unwrap_or(""),
                    "symbols": set_of(c.attribute("symbol").and_then(|s| symbols.get(s))),
                });
                if c.attribute("render") == Some("false") {
                    lost.push(format!(
                        "kapalı “{}” sınıfı açık alındı (KentOS'un aralıklarında kapatma yok)",
                        c.attribute("label").unwrap_or("")
                    ));
                }
                classes.push(cl);
            }
            if classes.len() > 1 {
                lost.push("QML'in aralıkları alt sınırı dışarıda bırakır (alt < değer ≤ üst, ilki hariç), KentOS'unkiler üst sınırı (alt ≤ değer < üst, sonuncu hariç); sınıf sınırındaki değer bir üstteki sınıfa geçer".into());
            }
            if child(r, "sizescale").is_some_and(|s| s.attribute("scalemethod").is_some())
                || r.attribute("graduatedMethod") == Some("GraduatedSize")
            {
                lost.push("boya göre aralıklı görünüş renge göre alındı".into());
            }
            let n = classes.len();
            (
                json!({ "type": "graduated", "expr": format!("[{field}]"), "classes": classes }),
                n,
            )
        }
        "RuleRenderer" => {
            let mut count = 0;
            let list = child(r, "rules")
                .map(|top| read_rules(top, &symbols, lost, &mut count))
                .unwrap_or_default();
            (json!({ "type": "rules", "rules": list }), count)
        }
        other => {
            return Err(format!(
                "QML'in “{other}” görünüşü KentOS'a çevrilmedi (tek simge, kategorili, aralıklı ve kurallı görünüş alınır)."
            ));
        }
    };
    Ok((renderer, rules))
}

pub(super) fn read_in(text: &str) -> Result<Read, String> {
    let doc = kentos_formats::xml::document_with_dtd(text)
        .map_err(|_| "Dosya okunabilir bir XML değil.".to_owned())?;
    let root = doc.root_element();
    if root.tag_name().name() != "qgis" {
        return Err("Dosya bir QML stil dosyası değil: kök öğe <qgis> değil.".into());
    }
    let mut lost = Vec::new();
    let classes = labels::read(root, &mut lost);
    let Some(r) = child(root, "renderer-v2") else {
        if classes.is_empty() {
            return Err("QML'de görünüş (renderer-v2) yok.".into());
        }
        let labels = kentos_formats::style_labels::labelling(classes, &mut lost);
        return Ok(Read {
            name: None,
            renderer: Value::Null,
            lost,
            rules: 0,
            assets: Vec::new(),
            labels,
        });
    };
    if child(root, "layerOpacity")
        .and_then(|o| o.text())
        .and_then(|t| t.trim().parse::<f64>().ok())
        .is_some_and(|o| o < 1.0)
    {
        lost.push("katmanın saydamlığı alınmadı (Katman çizimi ayrıdır)".into());
    }
    let (renderer, rules) = renderer_in(r, !classes.is_empty(), &mut lost)?;
    if rules == 0 && classes.is_empty() {
        return Err("QML'de KentOS'un çizebileceği bir sınıf ya da kural yok.".into());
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
