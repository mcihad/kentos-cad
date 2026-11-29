//! A style's data-defined values written as QML properties (lib.rs re-exports it).

use super::*;

// ─── Data-defined values ───────────────────────────────────────────────────────────────────────────────

/// A value expression's tokens: fields, numbers, `+ - * / %` and parentheses; anything else (a text, a function,
/// a comparison) is not said across the two languages.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum VTok {
    Field(String),
    Num(String),
    Op(char),
    Open,
    Close,
}

/// The tokens of `src`, KentOS's (`[Ad]` or a bare word a field) or QML's (`"Ad"` or a bare word a field).
pub(super) fn value_tokens(src: &str, qgis: bool) -> Option<Vec<VTok>> {
    let c: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if !qgis && ch == '[' {
            let j = c[i + 1..].iter().position(|&x| x == ']')? + i + 1;
            let name: String = c[i + 1..j].iter().collect::<String>().trim().to_owned();
            if name.is_empty() {
                return None;
            }
            out.push(VTok::Field(name));
            i = j + 1;
        } else if qgis && ch == '"' {
            let mut name = String::new();
            let mut j = i + 1;
            loop {
                let x = *c.get(j)?;
                if x == '"' {
                    if c.get(j + 1) == Some(&'"') {
                        name.push('"');
                        j += 2;
                        continue;
                    }
                    break;
                }
                name.push(x);
                j += 1;
            }
            out.push(VTok::Field(name));
            i = j + 1;
        } else if ch.is_ascii_digit()
            || (ch == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit))
        {
            let mut j = i + 1;
            while j < c.len() && (c[j].is_ascii_digit() || c[j] == '.') {
                j += 1;
            }
            let text: String = c[i..j].iter().collect();
            text.parse::<f64>().ok()?;
            out.push(VTok::Num(text));
            i = j;
        } else if "+-*/%".contains(ch) {
            out.push(VTok::Op(ch));
            i += 1;
        } else if ch == '(' {
            out.push(VTok::Open);
            i += 1;
        } else if ch == ')' {
            out.push(VTok::Close);
            i += 1;
        } else if ch.is_alphabetic() || ch == '_' {
            let mut j = i + 1;
            while j < c.len() && (c[j].is_alphanumeric() || c[j] == '_') {
                j += 1;
            }
            let w: String = c[i..j].iter().collect();
            // A word before a parenthesis is a function; a keyword is no field.
            if c[j..].iter().find(|x| !x.is_whitespace()) == Some(&'(') || !sld::bare_field(&w) {
                return None;
            }
            out.push(VTok::Field(w));
            i = j;
        } else {
            return None;
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Tokens as text: fields by `field`, a space around binary operators, none inside parentheses or after a sign.
pub(super) fn value_text(toks: &[VTok], field: &dyn Fn(&str) -> String) -> String {
    let mut s = String::new();
    let mut prev: Option<&VTok> = None;
    let mut sign = false;
    for t in toks {
        let space = !(prev.is_none()
            || matches!(prev, Some(VTok::Open))
            || matches!(t, VTok::Close)
            || sign);
        if space {
            s.push(' ');
        }
        sign = matches!(t, VTok::Op('-') | VTok::Op('+'))
            && matches!(prev, None | Some(VTok::Op(_)) | Some(VTok::Open));
        match t {
            VTok::Field(n) => s.push_str(&field(n)),
            VTok::Num(n) => s.push_str(n),
            VTok::Op(o) => s.push(*o),
            VTok::Open => s.push('('),
            VTok::Close => s.push(')'),
        }
        prev = Some(t);
    }
    s
}

/// KentOS's value expression as QML's, when it is fields, numbers and arithmetic.
pub(super) fn qgis_value(kentos: &str) -> Option<String> {
    let Some(toks) = value_tokens(kentos, false) else {
        // With functions, word by word (docs/adr/0635 §6).
        return kentos_formats::style_expr::to_qgis(kentos);
    };
    Some(value_text(&toks, &|n| {
        format!("\"{}\"", n.replace('"', "\"\""))
    }))
}

/// QML's value expression as KentOS's, when it is fields, numbers and arithmetic.
pub(super) fn kentos_value(qgis: &str) -> Option<String> {
    let Some(toks) = value_tokens(qgis, true) else {
        return kentos_formats::style_expr::to_kentos(qgis);
    };
    Some(value_text(&toks, &|n| format!("[{n}]")))
}

/// `-(e)`, or `e` when `e` is that already (an angle turned twice comes back as written).
pub(super) fn negated(e: &str) -> String {
    if let Some(inner) = e.strip_prefix("-(").and_then(|r| r.strip_suffix(')')) {
        let mut depth = 0i32;
        let balanced = inner.chars().all(|ch| {
            match ch {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            depth >= 0
        }) && depth == 0;
        if balanced {
            return inner.to_owned();
        }
    }
    format!("-({e})")
}

/// A layer's number at `key`: fixed, or data-defined when its expression says itself in QML's (then QML's
/// property `prop` takes it, `negate` for an angle turned the other way) and the fallback is written.
pub(super) fn num_value(
    layer: &Value,
    key: &str,
    prop: &'static str,
    negate: bool,
    dds: &mut Vec<(&'static str, String)>,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<f64> {
    let v = layer.get(key)?;
    if let Some(e) = v.get("expr").and_then(Value::as_str)
        && let Some(q) = qgis_value(e)
    {
        dds.push((prop, if negate { negated(&q) } else { q }));
        return v.get("fallback").and_then(Value::as_f64);
    }
    sld::fixed_for(layer, key, lost, what, "QML'e").and_then(Value::as_f64)
}

/// A layer's colour at `key`: fixed, or data-defined when its expression says itself in QML's (then QML's property
/// `prop` takes it) and the fallback is written (a transparent colour without one).
pub(super) fn colour_value(
    layer: &Value,
    key: &str,
    prop: &'static str,
    dds: &mut Vec<(&'static str, String)>,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<String> {
    let v = layer.get(key)?;
    if let Some(e) = v.get("expr").and_then(Value::as_str)
        && let Some(q) = qgis_value(e)
    {
        dds.push((prop, q));
        return Some(
            v.get("fallback")
                .and_then(rgba)
                .unwrap_or_else(|| "0,0,0,0".into()),
        );
    }
    sld::fixed_for(layer, key, lost, what, "QML'e").and_then(rgba)
}

/// A symbol layer's `<data_defined_properties>` of expressions.
pub(super) fn dd_xml(dds: &[(&'static str, String)], pad: &str) -> String {
    let mut s = format!("{pad}<data_defined_properties>\n{pad}  <Option type=\"Map\">\n");
    let _ = writeln!(
        s,
        "{pad}    <Option name=\"name\" type=\"QString\" value=\"\"/>"
    );
    if dds.is_empty() {
        let _ = writeln!(s, "{pad}    <Option name=\"properties\"/>");
    } else {
        let _ = writeln!(s, "{pad}    <Option name=\"properties\" type=\"Map\">");
        for (name, e) in dds {
            let _ = writeln!(s, "{pad}      <Option name=\"{name}\" type=\"Map\">");
            let _ = writeln!(
                s,
                "{pad}        <Option name=\"active\" type=\"bool\" value=\"true\"/>"
            );
            let _ = writeln!(
                s,
                "{pad}        <Option name=\"expression\" type=\"QString\" value=\"{}\"/>",
                esc(e)
            );
            let _ = writeln!(
                s,
                "{pad}        <Option name=\"type\" type=\"int\" value=\"3\"/>"
            );
            let _ = writeln!(s, "{pad}      </Option>");
        }
        let _ = writeln!(s, "{pad}    </Option>");
    }
    let _ = writeln!(
        s,
        "{pad}    <Option name=\"type\" type=\"QString\" value=\"collection\"/>"
    );
    let _ = writeln!(s, "{pad}  </Option>\n{pad}</data_defined_properties>");
    s
}

pub(super) fn enabled_of(layer: &Value) -> &'static str {
    if layer.get("enabled") == Some(&Value::Bool(false)) {
        "0"
    } else {
        "1"
    }
}

pub(super) fn layer_open(class: &str, layer: &Value, pad: &str) -> String {
    format!(
        "{pad}<layer class=\"{class}\" enabled=\"{}\" locked=\"0\" pass=\"0\">\n",
        enabled_of(layer)
    )
}

/// What of a layer's KentOS look no QML class here says.
pub(super) fn layer_losses(layer: &Value, lost: &mut Vec<String>, what: &str) {
    if layer
        .get("opacity")
        .and_then(Value::as_f64)
        .is_some_and(|o| o < 1.0)
    {
        lost.push(format!(
            "{what}: katmanın saydamlığı QML'e yazılmadı (renklerin ve simgenin saydamlığı yazılır)"
        ));
    }
    if layer
        .get("effects")
        .and_then(Value::as_array)
        .is_some_and(|e| !e.is_empty())
    {
        lost.push(format!("{what}: katmanın çizim efektleri QML'e yazılmadı"));
    }
}

pub(super) fn line_layer(
    layer: &Value,
    pad: &str,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<String> {
    let unit = layer.get("unit").and_then(Value::as_str).unwrap_or("mm");
    let mut dds = Vec::new();
    let Some(color) = colour_value(layer, "color", "outlineColor", &mut dds, lost, what) else {
        lost.push(format!("{what}: çizginin rengi QML'in renklerinden değil"));
        return None;
    };
    let width =
        num_value(layer, "width", "outlineWidth", false, &mut dds, lost, what).unwrap_or(0.0);
    let cap = match layer.get("cap").and_then(Value::as_str).unwrap_or("butt") {
        "round" => "round",
        "square" => "square",
        _ => "flat",
    };
    let join = match layer.get("join").and_then(Value::as_str).unwrap_or("miter") {
        "round" => "round",
        "bevel" => "bevel",
        _ => "miter",
    };
    let dash: Vec<String> = layer
        .get("dash")
        .and_then(Value::as_array)
        .map(|d| d.iter().filter_map(Value::as_f64).map(num).collect())
        .unwrap_or_default();
    let ring = match layer.get("rings").and_then(Value::as_str) {
        Some("exterior") => "1",
        Some("interior") => "2",
        _ => "0",
    };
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
            lost.push(format!("{what}: çizginin {words} QML'e yazılmadı"));
        }
    }
    layer_losses(layer, lost, what);
    let u = unit_out(unit).to_owned();
    let mut s = layer_open("SimpleLine", layer, pad);
    s.push_str(&options(
        &[
            ("capstyle", cap.into()),
            ("customdash", dash.join(";")),
            ("customdash_unit", u.clone()),
            ("joinstyle", join.into()),
            ("line_color", color),
            ("line_style", "solid".into()),
            ("line_width", num(round3(width))),
            ("line_width_unit", u),
            ("offset", "0".into()),
            ("offset_unit", "MM".into()),
            ("ring_filter", ring.into()),
            (
                "use_custom_dash",
                if dash.is_empty() { "0" } else { "1" }.into(),
            ),
        ],
        &format!("{pad}  "),
    ));
    s.push_str(&dd_xml(&dds, &format!("{pad}  ")));
    let _ = writeln!(s, "{pad}</layer>");
    Some(s)
}

pub(super) fn fill_layer(
    layer: &Value,
    pad: &str,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<String> {
    let mut dds = Vec::new();
    let Some(color) = colour_value(layer, "color", "fillColor", &mut dds, lost, what) else {
        lost.push(format!("{what}: dolgunun rengi QML'in renklerinden değil"));
        return None;
    };
    layer_losses(layer, lost, what);
    // KentOS draws a fill's outline as its own line layer: QML's outline stays off.
    let mut s = layer_open("SimpleFill", layer, pad);
    s.push_str(&options(
        &[
            ("color", color),
            ("joinstyle", "bevel".into()),
            ("offset", "0,0".into()),
            ("offset_unit", "MM".into()),
            ("outline_color", "0,0,0,0".into()),
            ("outline_style", "no".into()),
            ("outline_width", "0".into()),
            ("outline_width_unit", "MM".into()),
            ("style", "solid".into()),
        ],
        &format!("{pad}  "),
    ));
    s.push_str(&dd_xml(&dds, &format!("{pad}  ")));
    let _ = writeln!(s, "{pad}</layer>");
    Some(s)
}

/// What a marker layer's three kinds share: its unit (QML's name), size and angle (each data-defined when its
/// expression says itself), and the losses of what QML's marker layers lack (offset, anchor).
pub(super) fn marker_common(
    layer: &Value,
    default_size: f64,
    dds: &mut Vec<(&'static str, String)>,
    lost: &mut Vec<String>,
    what: &str,
) -> (String, f64, f64) {
    let unit = layer.get("unit").and_then(Value::as_str).unwrap_or("mm");
    let size = num_value(layer, "size", "size", false, dds, lost, what).unwrap_or(default_size);
    // KentOS turns counter-clockwise, QML clockwise.
    let angle = num_value(layer, "rotation", "angle", true, dds, lost, what)
        .map_or(0.0, |r| if r == 0.0 { 0.0 } else { -r });
    if layer
        .get("offset")
        .and_then(Value::as_array)
        .is_some_and(|o| o.iter().any(|v| v.as_f64().is_some_and(|x| x != 0.0)))
    {
        lost.push(format!("{what}: işaretin kaydırması QML'e yazılmadı"));
    }
    if layer
        .get("anchor")
        .and_then(Value::as_str)
        .is_some_and(|a| a != "center")
    {
        lost.push(format!("{what}: işaretin bağlantı noktası QML'e yazılmadı"));
    }
    layer_losses(layer, lost, what);
    (unit_out(unit).to_owned(), size, angle)
}

/// A marker layer as QML's: a shape as `SimpleMarker`, an SVG drawing as `SvgMarker` (its text inside the QML,
/// `base64:`), a text as `FontMarker`.
pub(super) fn marker_layer(
    layer: &Value,
    pad: &str,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<String> {
    let t = layer.get("type").and_then(Value::as_str).unwrap_or("");
    match t {
        "shape" => {}
        "svg" => return svg_marker_layer(layer, pad, lost, what),
        "text" => return font_marker_layer(layer, pad, lost, what),
        _ => {
            lost.push(format!(
                "{what}: “{t}” işareti QML'e yazılmadı (şekil, SVG ve yazı işaretleri yazılır)"
            ));
            return None;
        }
    }
    let shape = layer
        .get("shape")
        .and_then(Value::as_str)
        .unwrap_or("circle");
    let name = match SHAPES.iter().find(|(k, _)| *k == shape) {
        Some(&(_, q)) => q,
        None if shape == "ring" => {
            lost.push(format!("{what}: halka işareti QML'de yok; daire yazıldı"));
            "circle"
        }
        None if shape == "rectangle" => {
            lost.push(format!(
                "{what}: dikdörtgen işaret QML'in basit işaretinde yok; kare yazıldı"
            ));
            "square"
        }
        None => {
            lost.push(format!(
                "{what}: “{shape}” şekli QML'in basit işaretinde yok; işaret yazılmadı"
            ));
            return None;
        }
    };
    let mut dds = Vec::new();
    let (u, size, angle) = marker_common(layer, 2.0, &mut dds, lost, what);
    let fill = colour_value(layer, "fill", "fillColor", &mut dds, lost, what)
        .unwrap_or_else(|| "0,0,0,0".into());
    let stroke = colour_value(layer, "stroke", "outlineColor", &mut dds, lost, what);
    let stroke_width = layer
        .get("strokeWidth")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    if layer.get("height").is_some_and(|v| !v.is_null()) {
        lost.push(format!("{what}: işaretin yüksekliği QML'e yazılmadı"));
    }
    if shape != "ring"
        && layer
            .get("hole")
            .is_some_and(|v| v.as_f64().is_some_and(|h| h > 0.0))
    {
        lost.push(format!("{what}: işaretin deliği QML'e yazılmadı"));
    }
    let mut s = layer_open("SimpleMarker", layer, pad);
    s.push_str(&options(
        &[
            ("angle", num(round3(angle))),
            ("cap_style", "square".into()),
            ("color", fill),
            ("horizontal_anchor_point", "1".into()),
            ("joinstyle", "bevel".into()),
            ("name", name.into()),
            ("offset", "0,0".into()),
            ("offset_unit", "MM".into()),
            (
                "outline_color",
                stroke.clone().unwrap_or_else(|| "0,0,0,0".into()),
            ),
            (
                "outline_style",
                if stroke.is_some() { "solid" } else { "no" }.into(),
            ),
            ("outline_width", num(round3(stroke_width))),
            ("outline_width_unit", u.clone()),
            ("scale_method", "diameter".into()),
            ("size", num(round3(size))),
            ("size_unit", u),
            ("vertical_anchor_point", "1".into()),
        ],
        &format!("{pad}  "),
    ));
    s.push_str(&dd_xml(&dds, &format!("{pad}  ")));
    let _ = writeln!(s, "{pad}</layer>");
    Some(s)
}

/// An SVG marker as `SvgMarker`: the drawing is the library asset's text (put into the layer as `svgData` by the
/// host), inside the QML as `base64:`; its fill and outline colours, size and angle.
pub(super) fn svg_marker_layer(
    layer: &Value,
    pad: &str,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<String> {
    let Some(svg) = layer.get("svgData").and_then(Value::as_str) else {
        lost.push(format!(
            "{what}: SVG işaretinin çizimi kitaplıkta yok; işaret QML'e yazılmadı"
        ));
        return None;
    };
    let mut dds = Vec::new();
    let (u, size, angle) = marker_common(layer, 2.0, &mut dds, lost, what);
    let fill = colour_value(layer, "fill", "fillColor", &mut dds, lost, what)
        .unwrap_or_else(|| "0,0,0,255".into());
    let stroke = colour_value(layer, "stroke", "outlineColor", &mut dds, lost, what);
    let mut s = layer_open("SvgMarker", layer, pad);
    s.push_str(&options(
        &[
            ("angle", num(round3(angle))),
            ("color", fill),
            ("horizontal_anchor_point", "1".into()),
            (
                "name",
                format!(
                    "base64:{}",
                    kentos_formats::style_extras::b64_encode(svg.as_bytes())
                ),
            ),
            ("offset", "0,0".into()),
            ("offset_unit", "MM".into()),
            (
                "outline_color",
                stroke.clone().unwrap_or_else(|| "0,0,0,0".into()),
            ),
            // KentOS's SVG marker has no outline width: a drawing's own strokes take QML's usual 0.2.
            (
                "outline_width",
                if stroke.is_some() { "0.2" } else { "0" }.into(),
            ),
            ("outline_width_unit", u.clone()),
            ("scale_method", "diameter".into()),
            ("size", num(round3(size))),
            ("size_unit", u),
            ("vertical_anchor_point", "1".into()),
        ],
        &format!("{pad}  "),
    ));
    s.push_str(&dd_xml(&dds, &format!("{pad}  ")));
    let _ = writeln!(s, "{pad}</layer>");
    Some(s)
}

/// A text marker as `FontMarker`: QML's marker is one character (the first of the text), its font family and style
/// (KentOS's weight from 600 is bold), colour, halo as the outline, size and angle.
pub(super) fn font_marker_layer(
    layer: &Value,
    pad: &str,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<String> {
    let mut dds = Vec::new();
    let text = layer.get("text");
    let (chr, dd) = match text {
        Some(t) if t.get("expr").is_some() => {
            let fallback = t.get("fallback").and_then(Value::as_str).unwrap_or("");
            let dd = t.get("expr").and_then(Value::as_str).and_then(qgis_value);
            if dd.is_none() {
                lost.push(format!(
                    "{what}: yazı işaretinin metni bir ifadeyle (veriye göre); QML'e yedek değeri yazıldı"
                ));
            }
            (fallback.to_owned(), dd)
        }
        Some(t) => (t.as_str().unwrap_or("").to_owned(), None),
        None => (String::new(), None),
    };
    if let Some(d) = dd {
        dds.push(("char", d));
    }
    if chr.chars().count() > 1 {
        lost.push(format!(
            "{what}: QML'in yazı işareti tek karakterdir; metnin yalnız ilk karakteri yazıldı"
        ));
    }
    let first: String = chr.chars().take(1).collect();
    if first.is_empty() && !dds.iter().any(|(p, _)| *p == "char") {
        lost.push(format!(
            "{what}: yazı işaretinin metni boş; işaret QML'e yazılmadı"
        ));
        return None;
    }
    let (u, size, angle) = marker_common(layer, 2.0, &mut dds, lost, what);
    let color = colour_value(layer, "color", "fillColor", &mut dds, lost, what)
        .unwrap_or_else(|| "0,0,0,255".into());
    let bold = layer
        .get("weight")
        .and_then(Value::as_f64)
        .is_some_and(|w| w >= 600.0);
    let italic = layer.get("italic") == Some(&Value::Bool(true));
    let style = match (bold, italic) {
        (true, true) => "Bold Italic",
        (true, false) => "Bold",
        (false, true) => "Italic",
        (false, false) => "Regular",
    };
    let halo = layer.get("halo").filter(|h| h.is_object());
    let (outline, outline_width) = match halo {
        Some(h) => (
            h.get("color")
                .and_then(rgba)
                .unwrap_or_else(|| "0,0,0,0".into()),
            h.get("width").and_then(Value::as_f64).unwrap_or(0.0),
        ),
        None => ("0,0,0,0".into(), 0.0),
    };
    let mut s = layer_open("FontMarker", layer, pad);
    s.push_str(&options(
        &[
            ("angle", num(round3(angle))),
            ("chr", first),
            ("color", color),
            (
                "font",
                layer
                    .get("font")
                    .and_then(Value::as_str)
                    .unwrap_or("Sans Serif")
                    .to_owned(),
            ),
            ("font_style", style.into()),
            ("horizontal_anchor_point", "1".into()),
            ("joinstyle", "miter".into()),
            ("offset", "0,0".into()),
            ("offset_unit", "MM".into()),
            ("outline_color", outline),
            ("outline_width", num(round3(outline_width))),
            ("outline_width_unit", u.clone()),
            ("size", num(round3(size))),
            ("size_unit", u),
            ("vertical_anchor_point", "1".into()),
        ],
        &format!("{pad}  "),
    ));
    s.push_str(&dd_xml(&dds, &format!("{pad}  ")));
    let _ = writeln!(s, "{pad}</layer>");
    Some(s)
}

/// A gradient as `GradientFill` (docs/adr/0571 §1). QML draws a linear gradient from its first reference point to
/// its second, a radial one from the first outward to the second's distance; its fractions are of the object's box.
/// So KentOS's linear gradient is the box's west-to-east pair turned by the angle (QML turns counter-clockwise too);
/// the sphere is the box's centre out to its corner; the cylinder is the half-box with `spread` reflecting.
pub(super) fn gradient_layer(
    layer: &Value,
    pad: &str,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<String> {
    let mut dds = Vec::new();
    let mut c1 = (
        colour_value(layer, "color", "fillColor", &mut dds, lost, what),
        "fillColor",
    );
    let mut c2 = (
        colour_value(layer, "color2", "color2", &mut dds, lost, what),
        "color2",
    );
    let (Some(_), Some(_)) = (&c1.0, &c2.0) else {
        lost.push(format!(
            "{what}: degradenin iki rengi QML'in renklerinden değil; degrade yazılmadı"
        ));
        return None;
    };
    let shape = layer
        .get("shape")
        .and_then(Value::as_str)
        .unwrap_or("linear");
    let inverted = layer.get("inverted") == Some(&Value::Bool(true));
    // QML's first colour is where its gradient starts: the box's west (linear), its edge (cylinder), its centre (sphere).
    let swap = match shape {
        "spherical" => !inverted,
        _ => inverted,
    };
    if swap {
        std::mem::swap(&mut c1.0, &mut c2.0);
    }
    // The data-defined properties follow their colours.
    for (prop, _) in &mut dds {
        let first = (*prop == "fillColor") != swap;
        *prop = if first { "fillColor" } else { "color2" };
    }
    let (ty, spread, p1, p2) = match shape {
        "spherical" => ("1", "0", "0.5,0.5", "1,1"),
        "cylinder" => ("0", "1", "0,0.5", "0.5,0.5"),
        _ => ("0", "0", "0,0.5", "1,0.5"),
    };
    let angle = if shape == "spherical" {
        0.0
    } else {
        layer.get("angle").and_then(Value::as_f64).unwrap_or(0.0)
    };
    if shape != "spherical" && angle.rem_euclid(90.0) != 0.0 {
        lost.push(format!(
            "{what}: açılı degradenin uçları QML'de kutunun yan kenarlarına oturur (KentOS'ta kutunun doğrultudaki izdüşümüne); 0, 90, 180 ve 270 dışındaki açıda renk geçişi biraz kısalır"
        ));
    }
    layer_losses(layer, lost, what);
    let mut s = layer_open("GradientFill", layer, pad);
    s.push_str(&options(
        &[
            ("angle", num(round3(angle))),
            ("color", c1.0.unwrap_or_default()),
            ("color_type", "0".into()),
            ("coordinate_mode", "0".into()),
            ("gradient_color2", c2.0.unwrap_or_default()),
            ("offset", "0,0".into()),
            ("offset_unit", "MM".into()),
            ("reference_point1", p1.into()),
            ("reference_point1_iscentroid", "0".into()),
            ("reference_point2", p2.into()),
            ("reference_point2_iscentroid", "0".into()),
            ("spread", spread.into()),
            ("type", ty.into()),
        ],
        &format!("{pad}  "),
    ));
    s.push_str(&dd_xml(&dds, &format!("{pad}  ")));
    let _ = writeln!(s, "{pad}</layer>");
    Some(s)
}

/// A point pattern as `PointPatternFill` (docs/adr/0571 §2): the marker's cell spacing, the half-spacing shift of
/// every second row (`stagger`), the rotation and the start offset, its marker the sub-symbol.
pub(super) fn pattern_layer(
    layer: &Value,
    name: &str,
    i: usize,
    pad: &str,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<String> {
    let unit = layer.get("unit").and_then(Value::as_str).unwrap_or("mm");
    let sx = layer.get("spacingX").and_then(Value::as_f64).unwrap_or(0.0);
    let sy = layer.get("spacingY").and_then(Value::as_f64).unwrap_or(0.0);
    if !(sx > 0.0 && sy > 0.0) {
        lost.push(format!("{what}: aralığı olmayan desen QML'e yazılmadı"));
        return None;
    }
    let marker = layer.get("marker").cloned().unwrap_or(Value::Null);
    let at = format!("{pad}  ");
    let sub = symbol_xml(&marker, "marker", &format!("@{name}@{i}"), &at, lost, what)?;
    let more = |key: &str, none: f64| {
        layer
            .get(key)
            .and_then(Value::as_f64)
            .is_some_and(|v| v != none)
    };
    if more("jitter", 0.0) || more("coverage", 1.0) || more("seed", 0.0) {
        lost.push(format!(
            "{what}: desenin rastgele sapması, doluluğu ve tohumu QML'e yazılmadı (QML'in nokta deseninde sabit dizilim vardır)"
        ));
    }
    lost.push(format!(
        "{what}: desenin dizilimi QML'de nesnenin kutusundan, KentOS'ta çizimin başlangıç noktasından başlar; işaretlerin yeri bir hücre kayabilir"
    ));
    layer_losses(layer, lost, what);
    let stagger = layer.get("stagger") == Some(&Value::Bool(true));
    let offset = layer
        .get("offset")
        .and_then(Value::as_array)
        .map(|o| {
            (
                o.first().and_then(Value::as_f64).unwrap_or(0.0),
                o.get(1).and_then(Value::as_f64).unwrap_or(0.0),
            )
        })
        .unwrap_or((0.0, 0.0));
    let u = unit_out(unit).to_owned();
    let mut s = layer_open("PointPatternFill", layer, pad);
    s.push_str(&options(
        &[
            (
                "angle",
                num(round3(
                    // KentOS turns the grid counter-clockwise, QML clockwise.
                    -layer.get("angle").and_then(Value::as_f64).unwrap_or(0.0) + 0.0,
                )),
            ),
            ("clip_mode", "shape".into()),
            ("coordinate_reference", "feature".into()),
            (
                "displacement_x",
                num(round3(if stagger { sx / 2.0 } else { 0.0 })),
            ),
            ("displacement_x_unit", u.clone()),
            ("displacement_y", "0".into()),
            ("displacement_y_unit", u.clone()),
            ("distance_x", num(round3(sx))),
            ("distance_x_unit", u.clone()),
            ("distance_y", num(round3(sy))),
            ("distance_y_unit", u.clone()),
            ("offset_x", num(round3(offset.0))),
            ("offset_x_unit", u.clone()),
            // QML counts the offset's y downward, KentOS northward.
            ("offset_y", num(round3(-offset.1 + 0.0))),
            ("offset_y_unit", u),
            ("outline_width_unit", "MM".into()),
            ("random_deviation_x", "0".into()),
            ("random_deviation_y", "0".into()),
            ("seed", "0".into()),
        ],
        &at,
    ));
    s.push_str(&sub);
    let _ = writeln!(s, "{pad}</layer>");
    Some(s)
}

/// A hatch as QML's line pattern fill: the lines' angle (both counter-clockwise from east), spacing and offset,
/// its line a simple line of the hatch's colour, width and dashes.
pub(super) fn hatch_layer(
    layer: &Value,
    name: &str,
    i: usize,
    pad: &str,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<String> {
    let unit = layer.get("unit").and_then(Value::as_str).unwrap_or("mm");
    let spacing = layer.get("spacing").and_then(Value::as_f64).unwrap_or(0.0);
    if spacing <= 0.0 {
        lost.push(format!("{what}: aralığı olmayan tarama QML'e yazılmadı"));
        return None;
    }
    let line = json!({
        "type": "simpleLine", "color": layer.get("color").cloned().unwrap_or(Value::Null),
        "width": layer.get("width").cloned().unwrap_or(json!(0)), "unit": unit, "cap": "butt",
        "dash": layer.get("dash").cloned().unwrap_or(Value::Null),
    });
    let at = format!("{pad}  ");
    let sub = symbol_xml(
        &json!({ "type": "line", "layers": [line] }),
        "line",
        &format!("@{name}@{i}"),
        &at,
        lost,
        what,
    )?;
    for (key, words) in [
        ("stagger", "kaydırması"),
        ("dashOffset", "kesik başlangıcı"),
    ] {
        if layer
            .get(key)
            .and_then(Value::as_f64)
            .is_some_and(|v| v != 0.0)
        {
            lost.push(format!("{what}: taramanın {words} QML'e yazılmadı"));
        }
    }
    layer_losses(layer, lost, what);
    let u = unit_out(unit).to_owned();
    let mut s = layer_open("LinePatternFill", layer, pad);
    s.push_str(&options(
        &[
            (
                "angle",
                num(round3(
                    layer.get("angle").and_then(Value::as_f64).unwrap_or(0.0),
                )),
            ),
            ("clip_mode", "during_render".into()),
            ("coordinate_reference", "feature".into()),
            ("distance", num(round3(spacing))),
            ("distance_unit", u.clone()),
            (
                "offset",
                num(round3(
                    layer.get("offset").and_then(Value::as_f64).unwrap_or(0.0),
                )),
            ),
            ("offset_unit", u),
        ],
        &at,
    ));
    s.push_str(&sub);
    let _ = writeln!(s, "{pad}</layer>");
    Some(s)
}

/// KentOS's marker line placements and QML's names for them.
pub(super) const PLACEMENTS: [(&str, &str); 7] = [
    ("interval", "Interval"),
    ("vertex", "Vertex"),
    ("innerVertex", "InnerVertices"),
    ("first", "FirstVertex"),
    ("last", "LastVertex"),
    ("center", "CentralPoint"),
    ("segmentCenter", "SegmentCenter"),
];

/// A marker line as QML's: its placement, interval, offset along the line, rotation and marker.
pub(super) fn marker_line_layer(
    layer: &Value,
    name: &str,
    i: usize,
    pad: &str,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<String> {
    let placement = layer.get("placement").and_then(Value::as_str).unwrap_or("");
    let Some(&(_, q)) = PLACEMENTS.iter().find(|(k, _)| *k == placement) else {
        lost.push(format!(
            "{what}: işaretli çizginin “{placement}” yerleşimi QML'de yok; katman yazılmadı"
        ));
        return None;
    };
    let unit = layer.get("unit").and_then(Value::as_str).unwrap_or("mm");
    let marker = layer.get("marker").cloned().unwrap_or(Value::Null);
    let at = format!("{pad}  ");
    let sub = symbol_xml(&marker, "marker", &format!("@{name}@{i}"), &at, lost, what)?;
    for (key, words) in [("offset", "paralel kaydırması"), ("group", "işaret grubu")] {
        if layer
            .get(key)
            .is_some_and(|v| !v.is_null() && v != &json!(0))
        {
            lost.push(format!("{what}: işaretli çizginin {words} QML'e yazılmadı"));
        }
    }
    layer_losses(layer, lost, what);
    let ring = match layer.get("rings").and_then(Value::as_str) {
        Some("exterior") => "1",
        Some("interior") => "2",
        _ => "0",
    };
    let u = unit_out(unit).to_owned();
    let mut s = layer_open("MarkerLine", layer, pad);
    s.push_str(&options(
        &[
            (
                "interval",
                num(round3(
                    layer.get("interval").and_then(Value::as_f64).unwrap_or(3.0),
                )),
            ),
            ("interval_unit", u.clone()),
            ("offset", "0".into()),
            (
                "offset_along_line",
                num(round3(
                    layer
                        .get("offsetAlong")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                )),
            ),
            ("offset_along_line_unit", u),
            ("offset_unit", "MM".into()),
            ("placements", q.into()),
            ("ring_filter", ring.into()),
            (
                "rotate",
                if layer.get("rotate") == Some(&Value::Bool(false)) {
                    "0"
                } else {
                    "1"
                }
                .into(),
            ),
        ],
        &at,
    ));
    s.push_str(&sub);
    let _ = writeln!(s, "{pad}</layer>");
    Some(s)
}

/// A symbol as QML's `<symbol>`, named `name`, of the class `key` (`fill`, `line`, `marker`); none when no layer
/// could be written.
pub(super) fn symbol_xml(
    sym: &Value,
    key: &str,
    name: &str,
    pad: &str,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<String> {
    let layers = sym
        .get("layers")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let inner = format!("{pad}  ");
    let mut body = String::new();
    for (i, layer) in layers.iter().enumerate() {
        let t = layer.get("type").and_then(Value::as_str).unwrap_or("");
        let written = match (key, t) {
            (_, "simpleLine") if key != "marker" => line_layer(layer, &inner, lost, what),
            ("fill", "simpleFill") => fill_layer(layer, &inner, lost, what),
            ("marker", _) => marker_layer(layer, &inner, lost, what),
            ("fill", "centroidMarker") => {
                let marker = layer.get("marker").cloned().unwrap_or(Value::Null);
                let at = format!("{inner}  ");
                match symbol_xml(&marker, "marker", &format!("@{name}@{i}"), &at, lost, what) {
                    Some(m) => {
                        layer_losses(layer, lost, what);
                        let centroid =
                            layer.get("position").and_then(Value::as_str) == Some("centroid");
                        let mut s = layer_open("CentroidFill", layer, &inner);
                        s.push_str(&options(
                            &[
                                ("clip_on_current_part_only", "0".into()),
                                ("clip_points", "0".into()),
                                ("point_on_all_parts", "1".into()),
                                ("point_on_surface", if centroid { "0" } else { "1" }.into()),
                            ],
                            &at,
                        ));
                        s.push_str(&m);
                        let _ = writeln!(s, "{inner}</layer>");
                        Some(s)
                    }
                    None => None,
                }
            }
            ("fill", "hatchFill") => hatch_layer(layer, name, i, &inner, lost, what),
            ("fill", "gradientFill") => gradient_layer(layer, &inner, lost, what),
            ("fill", "patternFill") => pattern_layer(layer, name, i, &inner, lost, what),
            (_, "markerLine") if key != "marker" => {
                marker_line_layer(layer, name, i, &inner, lost, what)
            }
            (_, other) => {
                let words = match other {
                    "hatchFill" => "tarama dolgusu (çizgi simgesinde)",
                    "gradientFill" => "degrade dolgu (çizgi simgesinde)",
                    "patternFill" => "desen dolgusu (çizgi simgesinde)",
                    "imageFill" => "resim dolgusu",
                    "markerLine" => "işaretli çizgi (işaret simgesinde)",
                    "geometryGenerator" => "geometri üretici",
                    "simpleFill" => "dolgu (çizgi simgesinde)",
                    _ => "katman",
                };
                lost.push(format!("{what}: {words} QML'e yazılmadı"));
                None
            }
        };
        if let Some(w) = written {
            body.push_str(&w);
        }
    }
    if body.is_empty() {
        return None;
    }
    if sym
        .get("effects")
        .and_then(Value::as_array)
        .is_some_and(|e| !e.is_empty())
    {
        lost.push(format!("{what}: simgenin çizim efektleri QML'e yazılmadı"));
    }
    let alpha = sym
        .get("opacity")
        .and_then(Value::as_f64)
        .map_or(1.0, |o| o.clamp(0.0, 1.0));
    let mut s = format!(
        "{pad}<symbol alpha=\"{}\" clip_to_extent=\"1\" force_rhr=\"0\" name=\"{}\" type=\"{key}\">\n",
        num(round3(alpha)),
        esc(name)
    );
    s.push_str(&body);
    let _ = writeln!(s, "{pad}</symbol>");
    Some(s)
}

/// The symbol of a set for the QML's class, its library reference resolved.
pub(super) fn set_symbol(
    set: Option<&Value>,
    key: &str,
    library: &dyn Fn(&str) -> Option<Value>,
    lost: &mut Vec<String>,
    what: &str,
) -> Option<Value> {
    let sym = set?.get(key)?;
    match sym.get("ref").and_then(Value::as_str) {
        Some(id) => {
            let found = library(id);
            if found.is_none() {
                lost.push(format!(
                    "{what}: kitaplıkta olmayan “{id}” simgesi yazılmadı"
                ));
            }
            found
        }
        None => Some(sym.clone()),
    }
}

/// The symbols the writer gathers: each one's XML, numbered as QML numbers them.
pub(super) struct Symbols {
    pub(super) key: &'static str,
    pub(super) xml: Vec<String>,
}

impl Symbols {
    /// Adds the set's symbol; its number, or none when nothing of it could be written.
    fn add(
        &mut self,
        set: Option<&Value>,
        library: &dyn Fn(&str) -> Option<Value>,
        lost: &mut Vec<String>,
        what: &str,
    ) -> Option<usize> {
        let sym = set_symbol(set, self.key, library, lost, what)?;
        let n = self.xml.len();
        let x = symbol_xml(&sym, self.key, &n.to_string(), "      ", lost, what)?;
        self.xml.push(x);
        Some(n)
    }
}

pub(super) fn key_of(n: usize) -> String {
    format!("{{00000000-0000-0000-0000-{n:012}}}")
}

/// The QML's one class of symbols for the layer's geometry: areas, lines, points, in that order.
pub(super) fn class_of(kinds: Kinds, lost: &mut Vec<String>) -> (&'static str, u8) {
    let all = [
        (kinds.area, "fill", 2, "alanların"),
        (kinds.line, "line", 1, "çizgilerin"),
        (kinds.point, "marker", 0, "noktaların"),
    ];
    let mut on = all.iter().filter(|k| k.0);
    let (_, key, geom, _) = *on.next().unwrap_or(&all[0]);
    let rest: Vec<&str> = on.map(|k| k.3).collect();
    if !rest.is_empty() && kinds != Kinds::ALL {
        lost.push(format!(
            "QML tek geometri türü içindir; {} simgeleri yazılmadı",
            rest.join(" ve ")
        ));
    }
    (key, geom)
}

pub(super) fn rules_xml(
    rules: &[Value],
    symbols: &mut Symbols,
    library: &dyn Fn(&str) -> Option<Value>,
    lost: &mut Vec<String>,
    out: &mut String,
    pad: &str,
    count: &mut usize,
) {
    for r in rules {
        let label = r
            .get("label")
            .and_then(Value::as_str)
            .unwrap_or("Kural")
            .to_owned();
        let what = format!("“{label}” kuralı");
        let filter = if r.get("isElse") == Some(&Value::Bool(true)) {
            Some("ELSE".to_owned())
        } else {
            match r
                .get("filter")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
            {
                // A filter with functions goes across word by word (docs/adr/0635 §6).
                Some(src) => match parse_filter(src)
                    .map(|f| qgis_text(&f))
                    .or_else(|| kentos_formats::style_expr::to_qgis(src))
                {
                    Some(f) => Some(f),
                    None => {
                        lost.push(format!(
                            "{what}: “{src}” ifadesi QML'in ifadesine çevrilemedi; kural ve alt kuralları yazılmadı"
                        ));
                        continue;
                    }
                },
                None => None,
            }
        };
        let symbol = symbols.add(r.get("symbols"), library, lost, &what);
        *count += 1;
        let mut attrs = format!(" key=\"{}\" label=\"{}\"", key_of(*count), esc(&label));
        if let Some(f) = &filter {
            let _ = write!(attrs, " filter=\"{}\"", esc(f));
        }
        if let Some(n) = symbol {
            let _ = write!(attrs, " symbol=\"{n}\"");
        }
        if let Some(s) = r.get("minScale").and_then(Value::as_f64) {
            let _ = write!(attrs, " scalemindenom=\"{}\"", num(s));
        }
        if let Some(s) = r.get("maxScale").and_then(Value::as_f64) {
            let _ = write!(attrs, " scalemaxdenom=\"{}\"", num(s));
        }
        if r.get("enabled") == Some(&Value::Bool(false)) {
            attrs.push_str(" checkstate=\"0\"");
        }
        let children = r
            .get("children")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if children.is_empty() {
            let _ = writeln!(out, "{pad}<rule{attrs}/>");
        } else {
            let _ = writeln!(out, "{pad}<rule{attrs}>");
            rules_xml(
                &children,
                symbols,
                library,
                lost,
                out,
                &format!("{pad}  "),
                count,
            );
            let _ = writeln!(out, "{pad}</rule>");
        }
    }
}

/// A renderer as QML's `<renderer-v2>` element (its symbols for `key`'s class) and the classes and rules written;
/// nothing when no symbol could be written.
pub(super) fn element(
    renderer: &Value,
    key: &'static str,
    library: &dyn Fn(&str) -> Option<Value>,
    lost: &mut Vec<String>,
) -> (String, usize) {
    let mut symbols = Symbols {
        key,
        xml: Vec::new(),
    };
    let mut body = String::new();
    let mut rules = 0usize;
    let kind = renderer.get("type").and_then(Value::as_str).unwrap_or("");
    let head = match kind {
        "single" => {
            if symbols
                .add(renderer.get("symbols"), library, lost, "Simge")
                .is_some()
            {
                rules = 1;
            }
            "<renderer-v2 type=\"singleSymbol\" symbollevels=\"0\" forceraster=\"0\" enableorderby=\"0\" referencescale=\"-1\">".to_owned()
        }
        "categorized" => {
            let expr = renderer.get("expr").and_then(Value::as_str).unwrap_or("");
            let attr = match field_of(expr) {
                Some(f) => f,
                None => {
                    lost.push(format!(
                        "Kategorili görünüşün “{expr}” ifadesi bir alan değil; QML'in ifadesine çevrilemedi, sınıflar yazılmadı"
                    ));
                    String::new()
                }
            };
            body.push_str("    <categories>\n");
            if !attr.is_empty() {
                let cats = renderer
                    .get("categories")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                for c in &cats {
                    let value = c.get("value").and_then(Value::as_str).unwrap_or("");
                    let label = c
                        .get("label")
                        .and_then(Value::as_str)
                        .filter(|l| !l.is_empty())
                        .unwrap_or(value);
                    let Some(n) = symbols.add(
                        c.get("symbols"),
                        library,
                        lost,
                        &format!("“{label}” sınıfı"),
                    ) else {
                        continue;
                    };
                    rules += 1;
                    let render = c.get("enabled") != Some(&Value::Bool(false));
                    let _ = writeln!(
                        body,
                        "      <category label=\"{}\" render=\"{render}\" symbol=\"{n}\" type=\"string\" uuid=\"{}\" value=\"{}\"/>",
                        esc(label),
                        key_of(rules),
                        esc(value)
                    );
                }
                if let Some(n) =
                    symbols.add(renderer.get("other"), library, lost, "“Diğerleri” sınıfı")
                {
                    rules += 1;
                    let _ = writeln!(
                        body,
                        "      <category label=\"Diğerleri\" render=\"true\" symbol=\"{n}\" type=\"NULL\" uuid=\"{}\" value=\"NULL\"/>",
                        key_of(rules)
                    );
                }
            }
            body.push_str("    </categories>\n");
            format!(
                "<renderer-v2 attr=\"{}\" type=\"categorizedSymbol\" symbollevels=\"0\" forceraster=\"0\" enableorderby=\"0\" referencescale=\"-1\">",
                esc(&attr)
            )
        }
        "graduated" => {
            let expr = renderer.get("expr").and_then(Value::as_str).unwrap_or("");
            let attr = match field_of(expr) {
                Some(f) => f,
                None => {
                    lost.push(format!(
                        "Aralıklı görünüşün “{expr}” ifadesi bir alan değil; QML'in ifadesine çevrilemedi, sınıflar yazılmadı"
                    ));
                    String::new()
                }
            };
            body.push_str("    <ranges>\n");
            if !attr.is_empty() {
                let classes = renderer
                    .get("classes")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                for c in &classes {
                    let (Some(lo), Some(hi)) = (
                        c.get("min").and_then(Value::as_f64),
                        c.get("max").and_then(Value::as_f64),
                    ) else {
                        continue;
                    };
                    let label = c
                        .get("label")
                        .and_then(Value::as_str)
                        .map_or_else(|| format!("{} - {}", num(lo), num(hi)), str::to_owned);
                    let Some(n) = symbols.add(
                        c.get("symbols"),
                        library,
                        lost,
                        &format!("“{label}” sınıfı"),
                    ) else {
                        continue;
                    };
                    rules += 1;
                    let _ = writeln!(
                        body,
                        "      <range label=\"{}\" lower=\"{}\" render=\"true\" symbol=\"{n}\" upper=\"{}\" uuid=\"{}\"/>",
                        esc(&label),
                        num(lo),
                        num(hi),
                        key_of(rules)
                    );
                }
                if rules > 1 {
                    lost.push(
                        "QML'in aralıkları alt sınırı dışarıda bırakır (alt < değer ≤ üst, ilki hariç); sınıf sınırındaki değer bir alttaki sınıfa düşer".into(),
                    );
                }
            }
            body.push_str("    </ranges>\n");
            format!(
                "<renderer-v2 attr=\"{}\" type=\"graduatedSymbol\" graduatedMethod=\"GraduatedColor\" symbollevels=\"0\" forceraster=\"0\" enableorderby=\"0\" referencescale=\"-1\">",
                esc(&attr)
            )
        }
        "rules" => {
            let list = renderer
                .get("rules")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut inner = String::new();
            let mut count = 0usize;
            rules_xml(
                &list,
                &mut symbols,
                library,
                lost,
                &mut inner,
                "      ",
                &mut count,
            );
            rules = count;
            let _ = writeln!(body, "    <rules key=\"{}\">", key_of(0));
            body.push_str(&inner);
            body.push_str("    </rules>\n");
            "<renderer-v2 type=\"RuleRenderer\" symbollevels=\"0\" forceraster=\"0\" enableorderby=\"0\" referencescale=\"-1\">".to_owned()
        }
        other => {
            lost.push(format!(
                "“{other}” görünüşü QML'e yazılmadı (tek simge, kategorili, aralıklı, kurallı, ısı haritası, ters alan, kümeleme ve yayma yazılır)"
            ));
            String::new()
        }
    };
    if symbols.xml.is_empty() {
        rules = 0;
    }
    if rules == 0 || head.is_empty() {
        return (String::new(), 0);
    }
    let mut xml = String::new();
    let _ = writeln!(xml, "  {head}");
    xml.push_str(&body);
    xml.push_str("    <symbols>\n");
    for s in &symbols.xml {
        xml.push_str(s);
    }
    xml.push_str("    </symbols>\n");
    xml.push_str("  </renderer-v2>\n");
    (xml, rules)
}

/// The QML of a layer drawn by `renderer` (the app's JSON) with its objects' `kinds`; library symbols by id through
/// `library`.
pub fn write(
    renderer: &Value,
    classes: &[kentos_formats::style_labels::Class<'_>],
    kinds: Kinds,
    library: &dyn Fn(&str) -> Option<Value>,
) -> Written {
    let mut lost = Vec::new();
    let (key, geom) = class_of(kinds, &mut lost);
    let (element, rules) = match renderer.get("type").and_then(Value::as_str) {
        Some("heatmap" | "inverted" | "cluster" | "displacement") => {
            thematic::element(renderer, key, library, &mut lost)
        }
        _ => element(renderer, key, library, &mut lost),
    };
    let (labeling, label_count) = labels::labeling_xml(classes, geom, &mut lost);
    let mut xml = String::new();
    xml.push_str("<!DOCTYPE qgis PUBLIC 'http://mrcc.com/qgis.dtd' 'SYSTEM'>\n");
    if label_count > 0 {
        xml.push_str("<qgis version=\"4.2.2-KentOS\" styleCategories=\"Symbology|Labeling\" labelsEnabled=\"1\">\n");
    } else {
        xml.push_str("<qgis version=\"4.2.2-KentOS\" styleCategories=\"Symbology\">\n");
    }
    if !element.is_empty() {
        xml.push_str(&element);
    }
    xml.push_str(&labeling);
    let _ = writeln!(xml, "  <layerGeometryType>{geom}</layerGeometryType>");
    xml.push_str("</qgis>\n");
    Written {
        xml,
        lost,
        rules,
        labels: label_count,
    }
}
