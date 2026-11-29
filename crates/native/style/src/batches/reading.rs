//! The core's JSON read into batches (batches.rs re-exports it).

use super::*;

// ── Reading the core's JSON ────────────────────────────────────────────

/// A number of the core's JSON; `null` (a NaN or ±∞ written) counts as 0, as the web's arithmetic has it.
pub(super) fn n(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}

pub(super) fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

pub(super) fn opt_s<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}

pub(super) fn pair(v: &Value, k: &str) -> [f64; 2] {
    let a = v.get(k).and_then(Value::as_array);
    let at = |i: usize| {
        a.and_then(|a| a.get(i))
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
    };
    [at(0), at(1)]
}

pub(super) fn quad(v: &Value, k: &str) -> [f64; 4] {
    let a = v.get(k).and_then(Value::as_array);
    let at = |i: usize| {
        a.and_then(|a| a.get(i))
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
    };
    [at(0), at(1), at(2), at(3)]
}

/// Full source dash list. Native execution normalizes odd recipes without truncation.
pub(super) fn dash_list(v: &Value, k: &str) -> Option<Vec<f64>> {
    v.get(k)
        .and_then(Value::as_array)
        .map(|d| d.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect())
}

pub(super) fn line_type_loss(style: &Value) -> Option<String> {
    opt_s(style, "lineTypeLoss").map(str::to_owned)
}

/// `JSON.stringify` of a string.
pub(super) fn js_str(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// `JSON.stringify` of a number (NaN and ±∞ as null).
pub(super) fn js_num(out: &mut String, x: f64) {
    if x.is_finite() {
        out.push_str(&number::to_string(x));
    } else {
        out.push_str("null");
    }
}

pub(super) fn js_nums(out: &mut String, xs: &[f64]) {
    out.push('[');
    for (i, x) in xs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        js_num(out, *x);
    }
    out.push(']');
}

/// `${x}` of a value that may be null in the web's template strings.
pub(super) fn or_null(x: Option<&str>) -> &str {
    x.unwrap_or("null")
}

/// SVG colours given by the symbol (`applySvgParams`): `param(fill)` and
/// `param(stroke)`, each optionally followed by a default colour, and
/// `currentColor`.
pub fn apply_svg_params(svg: &str, fill: Option<&str>, stroke: Option<&str>) -> String {
    let lower = svg.to_ascii_lowercase();
    let bytes = svg.as_bytes();
    let lb = lower.as_bytes();
    let mut out = String::with_capacity(svg.len());
    let mut i = 0;
    let mut last = 0;
    let space = |b: u8| matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c' | b'\x0b');
    while i < bytes.len() {
        if !lb[i..].starts_with(b"param(") {
            i += 1;
            continue;
        }
        let mut j = i + 6;
        while j < bytes.len() && space(bytes[j]) {
            j += 1;
        }
        let which_fill = if lb[j..].starts_with(b"fill") {
            j += 4;
            true
        } else if lb[j..].starts_with(b"stroke") {
            j += 6;
            false
        } else {
            i += 1;
            continue;
        };
        while j < bytes.len() && space(bytes[j]) {
            j += 1;
        }
        if j >= bytes.len() || bytes[j] != b')' {
            i += 1;
            continue;
        }
        j += 1;
        // The optional default: whitespace, '#', three to eight hex digits (as many as there are).
        let mut default: Option<&str> = None;
        let mut k = j;
        while k < bytes.len() && space(bytes[k]) {
            k += 1;
        }
        if k > j && k < bytes.len() && bytes[k] == b'#' {
            let mut e = k + 1;
            while e < bytes.len() && e - (k + 1) < 8 && bytes[e].is_ascii_hexdigit() {
                e += 1;
            }
            if e - (k + 1) >= 3 {
                default = Some(&svg[k..e]);
                j = e;
            }
        }
        out.push_str(&svg[last..i]);
        let chosen = if which_fill { fill } else { stroke };
        out.push_str(chosen.or(default).unwrap_or("#000000"));
        i = j;
        last = j;
    }
    out.push_str(&svg[last..]);
    out.replace("currentColor", fill.or(stroke).unwrap_or("#000000"))
}

pub(super) struct Looks<'a> {
    pub(super) o: &'a DecodeOptions<'a>,
}

impl Looks<'_> {
    /// A colour as the view draws it (Görünüm kipleri's mode, docs/adr/0195 §1).
    pub(super) fn rgba(&self, color: &str, opacity: f64) -> [f64; 4] {
        let c = rgba(color, opacity, self.o.palette);
        // The ground's colour (a mask's fill, docs/adr/0310 §2) stays the ground in every mode.
        if color == "paper" {
            return c;
        }
        view_rgba(c, self.o.view.mode, self.o.palette)
    }

    /// A batch's effects as the style core wrote them (`EffectSpec::write_json`), colours as the view shows them.
    pub(super) fn effect(&self, e: &Value) -> Effect {
        let shadow = |v: &Value| ShadowFx {
            dx: n(v, "dx"),
            dy: n(v, "dy"),
            blur: n(v, "blur").max(0.0),
            color: self.rgba(s(v, "color"), n(v, "opacity")),
        };
        let glow = |v: &Value| GlowFx {
            spread: n(v, "spread").max(0.0),
            blur: n(v, "blur").max(0.0),
            color: self.rgba(s(v, "color"), n(v, "opacity")),
        };
        Effect {
            unit: Unit::read(e.get("unit")),
            shadow: e.get("shadow").map(shadow),
            glow: e.get("glow").map(glow),
            inner_shadow: e.get("innerShadow").map(shadow),
            inner_glow: e.get("innerGlow").map(glow),
            blur: n(e, "blur").max(0.0),
        }
    }

    /// A fill's colour: its mode, and opaque when Saydamlık is off.
    pub(super) fn fill_rgba(&self, color: &str, opacity: f64) -> [f64; 4] {
        let c = self.rgba(color, opacity);
        [c[0], c[1], c[2], view_alpha(c[3], self.o.view.opaque)]
    }

    /// A fill's opacity as Saydamlık draws it.
    pub(super) fn fill_opacity(&self, opacity: f64) -> f64 {
        view_alpha(opacity, self.o.view.opaque)
    }

    /// A colour's text as the mode draws it (a text's, an SVG parameter's).
    pub(super) fn resolved(&self, color: &str) -> String {
        view_hex(
            resolve(color, self.o.palette),
            self.o.view.mode,
            self.o.palette,
        )
    }

    /// A colour's text as it is: a halo keeps the ground's colour in every mode.
    pub(super) fn resolved_plain(&self, color: &str) -> String {
        resolve(color, self.o.palette).to_owned()
    }

    /// A marker's look (`Looks.look`).
    pub(super) fn look(&self, style: &Value) -> MarkerLook {
        match s(style, "kind") {
            "text" => {
                let size = n(style, "size");
                let color = self.resolved(s(style, "color"));
                let halo = style.get("halo").filter(|h| h.is_object()).map(|h| {
                    (
                        self.resolved_plain(s(h, "color")),
                        n(h, "width") / size.max(1e-9),
                    )
                });
                let font = s(style, "font");
                let weight = n(style, "weight");
                let face = if font == "sans" && weight >= 900.0 {
                    "black"
                } else {
                    font
                };
                let italic = style.get("italic").and_then(Value::as_bool) == Some(true);
                let text = s(style, "text").to_owned();
                let key = format!(
                    "t|{text}|{font}|{}|{italic}|{color}|{}",
                    number::to_string(weight),
                    halo.as_ref().map_or(String::new(), |(c, w)| format!(
                        "{c}/{}",
                        number::to_fixed(*w, 3)
                    ))
                );
                MarkerLook::Image {
                    image: AtlasImage::Text {
                        key,
                        text,
                        font: font_family(face).map(str::to_owned),
                        weight,
                        italic,
                        color,
                        halo,
                    },
                    fit_height: true,
                }
            }
            "svg" => MarkerLook::Image {
                image: self.asset_image(
                    s(style, "asset"),
                    opt_s(style, "fill"),
                    opt_s(style, "stroke"),
                ),
                fit_height: false,
            },
            "raster" => MarkerLook::Image {
                image: self.asset_image(s(style, "asset"), None, None),
                fit_height: false,
            },
            _ => MarkerLook::Shape {
                shape: shape_name(s(style, "shape")).to_owned(),
                fill: opt_s(style, "fill").map(|c| self.rgba(c, 1.0)),
                stroke: opt_s(style, "stroke").map(|c| self.rgba(c, 1.0)),
                stroke_width: n(style, "strokeWidth"),
                params: quad(style, "params"),
            },
        }
    }

    /// An SVG or raster asset of the library (`assetImage`); a crossed box when it is gone.
    pub(super) fn asset_image(
        &self,
        id: &str,
        fill: Option<&str>,
        stroke: Option<&str>,
    ) -> AtlasImage {
        let Some(a) = self.o.library.asset(id) else {
            return AtlasImage::Svg {
                key: format!("missing|{id}"),
                svg: MISSING_SVG.to_owned(),
                width: 24.0,
                height: 24.0,
            };
        };
        let data = a.data().unwrap_or("");
        let (width, height) = a.size().unwrap_or((0.0, 0.0));
        let len = data.encode_utf16().count();
        if a.format() == Some("svg") {
            let fill = fill.map(|c| self.resolved(c));
            let stroke = stroke.map(|c| self.resolved(c));
            AtlasImage::Svg {
                key: format!(
                    "svg|{}|{}|{}|{len}",
                    a.id(),
                    or_null(fill.as_deref()),
                    or_null(stroke.as_deref())
                ),
                svg: apply_svg_params(data, fill.as_deref(), stroke.as_deref()),
                width,
                height,
            }
        } else {
            AtlasImage::Raster {
                key: format!("img|{}|{len}", a.id()),
                url: data.to_owned(),
                width,
                height,
            }
        }
    }

    /// A fill's paint (`Looks.paint`).
    pub(super) fn paint(&self, p: &Value) -> FillPaintBatch {
        match s(p, "kind") {
            "hatch" => FillPaintBatch::Hatch {
                color: self.fill_rgba(s(p, "color"), n(p, "opacity")),
                angle: n(p, "angle"),
                spacing: n(p, "spacing"),
                width: n(p, "width"),
                offset: n(p, "offset"),
                dash: dash_list(p, "dash"),
                dash_offset: n(p, "dashOffset"),
                stagger: n(p, "stagger"),
                unit: Unit::read(p.get("unit")),
            },
            "gradient" => FillPaintBatch::Gradient {
                color: self.fill_rgba(s(p, "color"), n(p, "opacity")),
                color2: self.fill_rgba(s(p, "color2"), n(p, "opacity")),
                shape: n(p, "shape") as u32,
                inverted: p.get("inverted").and_then(Value::as_bool) == Some(true),
                dir: n(p, "dir"),
                from: n(p, "from"),
                to: n(p, "to"),
                centre: pair(p, "centre"),
                radius: n(p, "radius"),
            },
            "pattern" => {
                let m = p.get("mark").unwrap_or(&Value::Null);
                let common = m.get("common").unwrap_or(&Value::Null);
                let size = pair(p, "size");
                let msize = n(m, "size");
                let mheight = n(m, "height");
                let coverage = n(p, "coverage");
                FillPaintBatch::Pattern {
                    shape: shape_name(s(m, "shape")).to_owned(),
                    fill: opt_s(m, "fill").map(|c| self.fill_rgba(c, 1.0)),
                    stroke: opt_s(m, "stroke").map(|c| self.fill_rgba(c, 1.0)),
                    stroke_width: n(m, "strokeWidth"),
                    half: [
                        msize / 2.0,
                        if mheight != 0.0 { mheight } else { msize } / 2.0,
                    ],
                    mark_offset: pair(common, "offset"),
                    mark_rotation: n(common, "rotation"),
                    params: quad(m, "params"),
                    size,
                    stagger: p.get("stagger").and_then(Value::as_bool) == Some(true),
                    angle: n(p, "angle"),
                    offset: pair(p, "offset"),
                    jitter: n(p, "jitter"),
                    coverage,
                    seed: n(p, "seed"),
                    tint: pattern_tint(m, size[0] * size[1]) * coverage,
                    opacity: self.fill_opacity(n(p, "opacity") * n(common, "opacity")),
                    unit: Unit::read(p.get("unit")),
                }
            }
            "raster" => {
                let a = p.get("affine").and_then(Value::as_array);
                let at = |k: usize| {
                    a.and_then(|a| a.get(k))
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0)
                };
                FillPaintBatch::Raster {
                    raster: s(p, "raster").to_owned(),
                    look: s(p, "look").to_owned(),
                    affine: [at(0), at(1), at(2), at(3), at(4), at(5)],
                    size: pair(p, "size"),
                    nearest: p.get("nearest").and_then(Value::as_bool) == Some(true),
                    opacity: self.fill_opacity(n(p, "opacity")),
                }
            }
            "service" => FillPaintBatch::Service {
                service: s(p, "service").to_owned(),
                opacity: self.fill_opacity(n(p, "opacity")),
            },
            "pointcloud" => FillPaintBatch::PointCloud {
                cloud: s(p, "cloud").to_owned(),
                look: s(p, "look").to_owned(),
                color: s(p, "color").to_owned(),
                opacity: self.fill_opacity(n(p, "opacity")),
            },
            "image" => FillPaintBatch::Image {
                image: s(p, "image").to_owned(),
                corner: pair(p, "corner"),
                size: pair(p, "size"),
                angle: n(p, "angle"),
                mirror: p.get("mirror").and_then(Value::as_bool) == Some(true),
                opacity: self.fill_opacity(n(p, "opacity")),
                warped: p.get("warped").and_then(Value::as_bool) == Some(true),
            },
            "tile" => {
                let tile = p.get("tile").unwrap_or(&Value::Null);
                let stagger = s(tile, "kind") == "markers"
                    && tile.get("stagger").and_then(Value::as_bool) == Some(true);
                let size = pair(p, "size");
                let unit = Unit::read(p.get("unit"));
                FillPaintBatch::Tile {
                    image: self.tile_image(tile, size, unit),
                    size: [size[0], size[1] * if stagger { 2.0 } else { 1.0 }],
                    angle: n(p, "angle"),
                    offset: pair(p, "offset"),
                    opacity: self.fill_opacity(n(p, "opacity")),
                    unit,
                }
            }
            _ => FillPaintBatch::Solid {
                color: self.fill_rgba(s(p, "color"), n(p, "opacity")),
            },
        }
    }

    /// A pattern tile: marker looks placed in a cell, sized relative to the tile width (`tileImage`).
    pub(super) fn tile_image(&self, tile: &Value, size: [f64; 2], unit: Unit) -> AtlasImage {
        if s(tile, "kind") == "asset" {
            return self.asset_image(s(tile, "asset"), None, None);
        }
        let world_per_px = MM_PER_PX * self.o.plot_scale / 1000.0;
        let in_tile_unit = |v: f64, u: Unit| {
            if u == unit {
                v
            } else if u == Unit::Px {
                v * world_per_px
            } else {
                v / world_per_px
            }
        };
        let tw = size[0];
        let stagger = tile.get("stagger").and_then(Value::as_bool) == Some(true);
        let draw: Vec<TileMark> = tile
            .get("markers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|m| {
                let common = m.get("common").unwrap_or(&Value::Null);
                let mu = Unit::read(common.get("unit"));
                let w = in_tile_unit(n(m, "size"), mu) / tw;
                let h_raw = if s(m, "kind") == "shape" {
                    n(m, "height")
                } else {
                    n(m, "size")
                };
                let h = in_tile_unit(h_raw, mu) / tw;
                let look = match self.look(m) {
                    MarkerLook::Shape {
                        shape,
                        fill,
                        stroke,
                        stroke_width,
                        params,
                    } => MarkerLook::Shape {
                        shape,
                        fill,
                        stroke,
                        stroke_width: in_tile_unit(stroke_width, mu) / tw,
                        params,
                    },
                    image => image,
                };
                let off = pair(common, "offset");
                TileMark {
                    look,
                    w,
                    h,
                    offset: [in_tile_unit(off[0], mu) / tw, in_tile_unit(off[1], mu) / tw],
                    rotation: n(common, "rotation"),
                }
            })
            .collect();
        // A staggered tile holds two rows (the second half-shifted).
        let aspect = (size[1] / size[0]) * if stagger { 2.0 } else { 1.0 };
        let mut key = String::from("tile|[");
        for (i, m) in draw.iter().enumerate() {
            if i > 0 {
                key.push(',');
            }
            write_tile_mark(&mut key, m);
        }
        key.push_str("]|");
        key.push_str(&number::to_fixed(aspect, 4));
        key.push('|');
        key.push_str(if stagger { "true" } else { "false" });
        AtlasImage::Tile {
            key,
            aspect,
            stagger,
            draw,
        }
    }
}

/// A shape name the shader knows, else a circle (`shapeId`).
pub(super) fn shape_name(shape: &str) -> &str {
    if SHAPE_IDS.contains(&shape) {
        shape
    } else {
        "circle"
    }
}

/// How much of a cell a pattern shape inks, 0–1 (`patternTint`).
pub(super) fn pattern_tint(m: &Value, cell_area: f64) -> f64 {
    let w = n(m, "size");
    let height = n(m, "height");
    let h = if height != 0.0 { height } else { w };
    let shape = s(m, "shape");
    let open = OPEN_SHAPES.contains(&shape);
    let params = quad(m, "params");
    let fill = opt_s(m, "fill").is_some_and(|f| !f.is_empty());
    let stroke = opt_s(m, "stroke").is_some_and(|f| !f.is_empty());
    let mut ink = 0.0;
    if fill && !open {
        ink = w * h * filled_share(shape) * (1.0 - params[0] * params[0]);
    } else if stroke || open {
        let big = w.max(h);
        ink = 3.2 * big * n(m, "strokeWidth").max(0.05 * big);
    }
    (ink / cell_area.max(1e-12)).min(1.0)
}
