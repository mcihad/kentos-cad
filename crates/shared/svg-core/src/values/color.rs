//! Colours (every CSS syntax and keyword, with alpha) and paints (the
//! symbol's colours, references and their fallback chains).

use kentos_num::{maximum, minimum, round_half_up};
use kentos_style_core::js::text::{is_space, slice, trim};

use super::number::{parse_float, parse_hex, split_on};

/// A colour as hex (#RRGGBB) and alpha.
#[derive(Clone, Debug, PartialEq)]
pub struct Color {
    pub hex: String,
    pub alpha: f64,
}

kentos_geometry_core::json_struct!(Color { hex, alpha });

/// Two hex digits of a channel (0–255, rounded; NaN writes "NAN" as JavaScript does).
pub fn hex2(v: f64) -> String {
    let r = round_half_up(maximum(0.0, minimum(255.0, v)));
    if r.is_nan() {
        return "NAN".into();
    }
    format!("{:02X}", r as u32)
}

pub fn clamp01(v: f64) -> f64 {
    maximum(0.0, minimum(1.0, v))
}

fn hsl(h: f64, s: f64, l: f64) -> [f64; 3] {
    let k = |n: f64| (n + h / 30.0) % 12.0;
    let a = s * minimum(l, 1.0 - l);
    let f = |n: f64| l - a * maximum(-1.0, minimum(minimum(k(n) - 3.0, 9.0 - k(n)), 1.0));
    [f(0.0) * 255.0, f(8.0) * 255.0, f(4.0) * 255.0]
}

fn hex_digits(s: &str) -> bool {
    s.bytes()
        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

/// A CSS colour as hex (#RRGGBB) and alpha; None when it is not a colour.
pub fn read_color(v: &str) -> Option<Color> {
    let s = trim(v).to_lowercase();
    if let Some(d) = s.strip_prefix('#')
        && (d.len() == 3 || d.len() == 4)
        && hex_digits(d)
    {
        let b = d.as_bytes();
        let hex: String = format!(
            "#{0}{0}{1}{1}{2}{2}",
            b[0] as char, b[1] as char, b[2] as char
        )
        .to_uppercase();
        let alpha = if d.len() == 4 {
            u32::from_str_radix(&format!("{0}{0}", b[3] as char), 16).unwrap_or(0) as f64 / 255.0
        } else {
            1.0
        };
        return Some(Color { hex, alpha });
    }
    if let Some(d) = s.strip_prefix('#')
        && (d.len() == 6 || d.len() == 8)
        && hex_digits(d)
    {
        let alpha = if d.len() == 8 {
            u32::from_str_radix(&d[6..], 16).unwrap_or(0) as f64 / 255.0
        } else {
            1.0
        };
        return Some(Color {
            hex: format!("#{}", d[..6].to_uppercase()),
            alpha,
        });
    }
    if let Some(rgb) = kentos_style_core::css::named(&s) {
        return Some(Color {
            hex: format!("#{rgb:06X}"),
            alpha: 1.0,
        });
    }
    // `^(rgba?|hsla?)\(([^)]*)\)$`
    let (func, args) = ["rgba(", "rgb(", "hsla(", "hsl("]
        .iter()
        .find_map(|f| s.strip_prefix(f).map(|rest| (*f, rest)))?;
    let inner = args.strip_suffix(')')?;
    if inner.contains(')') {
        return None;
    }
    let parts = split_on(inner, |c| is_space(c) || c == ',' || c == '/');
    if parts.len() < 3 {
        return None;
    }
    let pct = |t: &str, full: f64| {
        if t.ends_with('%') {
            (parse_float(t) * full) / 100.0
        } else {
            parse_float(t)
        }
    };
    let alpha = match parts.get(3) {
        None => 1.0,
        Some(p) => clamp01(pct(p, 1.0)),
    };
    let rgb = if func.starts_with("rgb") {
        [
            pct(parts[0], 255.0),
            pct(parts[1], 255.0),
            pct(parts[2], 255.0),
        ]
    } else {
        hsl(
            ((parse_float(parts[0]) % 360.0) + 360.0) % 360.0,
            clamp01(parse_float(parts[1]) / 100.0),
            clamp01(parse_float(parts[2]) / 100.0),
        )
    };
    if rgb.iter().any(|c| !c.is_finite()) {
        return None;
    }
    Some(Color {
        hex: format!("#{}{}{}", hex2(rgb[0]), hex2(rgb[1]), hex2(rgb[2])),
        alpha,
    })
}

/// A paint once references are followed: none, the symbol's colours or a colour.
#[derive(Clone, Debug, PartialEq)]
pub enum Flat {
    None,
    Fill,
    Stroke,
    Color(Color),
}

/// A paint as written, before references are followed: a plain paint, or
/// references (each one's fallback the next) ending in an optional plain
/// paint. A chain, not nested fallbacks, so a long one never recurses.
#[derive(Clone, Debug, PartialEq)]
pub enum RawPaint {
    Plain(Flat),
    Url {
        ids: Vec<String>,
        fallback: Option<Flat>,
    },
}

/// `^url\(\s*['"]?#([^'")\s]+)['"]?\s*\)\s*(.*)$` (case-insensitive): the id and what follows.
fn url_ref(s: &str) -> Option<(String, &str)> {
    if !s.get(..4).is_some_and(|p| p.eq_ignore_ascii_case("url(")) {
        return None;
    }
    let mut r = s[4..].trim_start_matches(is_space);
    if r.starts_with('\'') || r.starts_with('"') {
        r = &r[1..];
    }
    r = r.strip_prefix('#')?;
    let id_len: usize = r
        .char_indices()
        .find(|&(_, c)| c == '\'' || c == '"' || c == ')' || is_space(c))
        .map_or(r.len(), |(k, _)| k);
    if id_len == 0 {
        return None;
    }
    let id = r[..id_len].to_string();
    let mut r = &r[id_len..];
    if r.starts_with('\'') || r.starts_with('"') {
        r = &r[1..];
    }
    r = r.trim_start_matches(is_space);
    r = r.strip_prefix(')')?;
    r = r.trim_start_matches(is_space);
    // `.` does not match line terminators: the tail must be one line.
    if r.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
        return None;
    }
    Some((id, r))
}

/// One level of `rawPaint`: nothing, a plain paint, or a reference and the text after it.
enum Step<'a> {
    Undefined,
    Plain(Flat),
    Url(String, &'a str),
}

fn paint_step(v: &str) -> Step<'_> {
    let s = trim(v);
    let low = s.to_lowercase();
    if s.is_empty() || low == "inherit" {
        return Step::Undefined;
    }
    if low == "none" || low == "transparent" {
        return Step::Plain(Flat::None);
    }
    if low == "currentcolor" || low.starts_with("param(fill") {
        return Step::Plain(Flat::Fill);
    }
    if low.starts_with("param(stroke") {
        return Step::Plain(Flat::Stroke);
    }
    if let Some((id, tail)) = url_ref(s) {
        return Step::Url(id, tail);
    }
    if low.starts_with("url(") {
        return Step::Plain(Flat::None);
    }
    match read_color(s) {
        Some(c) => Step::Plain(Flat::Color(c)),
        None => Step::Undefined,
    }
}

/// A paint value as written; None when it says nothing (empty, `inherit`, unreadable).
pub fn raw_paint(v: Option<&str>) -> Option<RawPaint> {
    let mut ids = Vec::new();
    let mut text = v?;
    loop {
        match paint_step(text) {
            Step::Url(id, tail) => {
                ids.push(id);
                if tail.is_empty() {
                    return Some(RawPaint::Url {
                        ids,
                        fallback: None,
                    });
                }
                text = tail;
            }
            Step::Plain(p) if ids.is_empty() => return Some(RawPaint::Plain(p)),
            Step::Plain(p) => {
                return Some(RawPaint::Url {
                    ids,
                    fallback: Some(p),
                });
            }
            Step::Undefined if ids.is_empty() => return None,
            Step::Undefined => {
                return Some(RawPaint::Url {
                    ids,
                    fallback: None,
                });
            }
        }
    }
}

pub fn with_alpha(hex: &str, alpha: f64) -> String {
    if alpha < 0.999 {
        format!("{hex}{}", hex2(alpha * 255.0))
    } else {
        hex.to_string()
    }
}

/// Near-black colours (the "black" of icon sets: #000, #1D1D1B, #231F20 …) that become the symbol colour.
pub fn is_near_black(hex: &str) -> bool {
    let r = parse_hex(&slice(hex, 1, Some(3)));
    let g = parse_hex(&slice(hex, 3, Some(5)));
    let b = parse_hex(&slice(hex, 5, Some(7)));
    maximum(maximum(r, g), b) <= 48.0
}

/// A paint value as the model's paint (black is the symbol colour); None when it cannot be read.
pub fn read_paint(v: Option<&str>) -> Option<String> {
    match raw_paint(v)? {
        RawPaint::Url { .. } => None,
        RawPaint::Plain(p) => Some(match p {
            Flat::None => "none".into(),
            Flat::Fill => "fill".into(),
            Flat::Stroke => "stroke".into(),
            Flat::Color(c) if c.hex == "#000000" && c.alpha >= 0.999 => "fill".into(),
            Flat::Color(c) => with_alpha(&c.hex, c.alpha),
        }),
    }
}
