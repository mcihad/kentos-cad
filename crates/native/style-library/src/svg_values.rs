//! The values an SVG drawing's attributes write: declarations, colours (every CSS syntax and keyword, with alpha),
//! transforms, lengths with units and the viewBox mapping with preserveAspectRatio.

use kentos_formula::text::{is_space, trim};
use kentos_num::{PI, cos, maximum, minimum, round_half_up, sin, tan};

use crate::css;
use crate::svg_path::{IDENTITY, Matrix, multiply, number_len};

// ── Numbers and lists ──────────────────────────────────────────────────

/// `parseFloat(s)`: the longest decimal (or Infinity) at the start, after white space; NaN when none.
fn parse_float(s: &str) -> f64 {
    let t = s.trim_start_matches(is_space);
    let b = t.as_bytes();
    let signed = !b.is_empty() && (b[0] == b'+' || b[0] == b'-');
    let rest = if signed { &t[1..] } else { t };
    if rest.starts_with("Infinity") {
        return if signed && b[0] == b'-' {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    let n = number_len(b);
    if n == 0 {
        return f64::NAN;
    }
    t[..n].parse::<f64>().unwrap_or(f64::NAN)
}

/// `s.split(re).filter(Boolean)` for a separator class: runs of the class split, empty parts go.
fn split_on(s: &str, sep: impl Fn(char) -> bool) -> Vec<&str> {
    s.split(sep).filter(|p| !p.is_empty()).collect()
}

/// Every number written in `v` (`/[-+]?(\d+\.?\d*|\.\d+)([eE][-+]?\d+)?/g`).
fn nums(v: Option<&str>) -> Vec<f64> {
    let Some(v) = v else { return Vec::new() };
    let s = v.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let n = number_len(&s[i..]);
        if n > 0 {
            out.push(v[i..i + n].parse::<f64>().unwrap_or(f64::NAN));
            i += n;
        } else {
            i += 1;
        }
    }
    out
}

// ── Declarations ───────────────────────────────────────────────────────

/// A `style` attribute's declaration.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Decl {
    pub prop: String,
    pub value: String,
}

/// `/!\s*important\s*$/i`: where the leftmost such tail starts.
fn important_at(value: &str) -> Option<usize> {
    for (i, c) in value.char_indices() {
        if c != '!' {
            continue;
        }
        let r = value[1 + i..].trim_start_matches(is_space);
        if r.len() >= 9
            && r.is_char_boundary(9)
            && r[..9].eq_ignore_ascii_case("important")
            && r[9..].chars().all(is_space)
        {
            return Some(i);
        }
    }
    None
}

/// The declarations of a `style` attribute (`!important` left off).
pub(crate) fn parse_decls(text: &str) -> Vec<Decl> {
    let mut out = Vec::new();
    for decl in text.split(';') {
        let Some(i) = decl.find(':').filter(|i| *i > 0) else {
            continue;
        };
        let value = trim(&decl[i + 1..]);
        let value = important_at(value).map_or(value, |at| trim(&value[..at]));
        out.push(Decl {
            prop: trim(&decl[..i]).to_lowercase(),
            value: value.to_owned(),
        });
    }
    out
}

// ── Colours ────────────────────────────────────────────────────────────

/// A colour as hex (#RRGGBB) and alpha.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Color {
    pub hex: String,
    pub alpha: f64,
}

/// Two hex digits of a channel (0–255, rounded; NaN writes "NAN" as JavaScript does).
fn hex2(v: f64) -> String {
    let r = round_half_up(maximum(0.0, minimum(255.0, v)));
    if r.is_nan() {
        return "NAN".into();
    }
    format!("{:02X}", r as u32)
}

fn clamp01(v: f64) -> f64 {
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
pub(crate) fn read_color(v: &str) -> Option<Color> {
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
    if let Some(rgb) = css::named(&s) {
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

// ── Transforms, lengths and the viewBox ────────────────────────────────

const FUNCS: [&str; 6] = ["matrix", "translate", "scale", "rotate", "skewX", "skewY"];

/// The transform attribute as a matrix (functions applied left to right, as SVG does).
pub(crate) fn read_transform(v: Option<&str>) -> Matrix {
    let Some(v) = v.filter(|v| !v.is_empty()) else {
        return IDENTITY;
    };
    let mut m = IDENTITY;
    let mut i = 0;
    // `/(matrix|…|skewY)\s*\(([^)]*)\)/g`: a match anywhere, then on after it.
    while i < v.len() {
        let hit = FUNCS.iter().find_map(|f| {
            let rest = v.get(i..)?.strip_prefix(f)?;
            let rest = rest.trim_start_matches(is_space);
            let inner = rest.strip_prefix('(')?;
            let close = inner.find(')')?;
            let end = v.len() - inner.len() + close + 1;
            Some((*f, &inner[..close], end))
        });
        let Some((f, args, end)) = hit else {
            i += v[i..].chars().next().map_or(1, char::len_utf8);
            continue;
        };
        let a = nums(Some(args));
        let get = |k: usize, d: f64| a.get(k).copied().unwrap_or(d);
        let t: Matrix = match f {
            "matrix" if a.len() == 6 => [a[0], a[1], a[2], a[3], a[4], a[5]],
            "translate" => [1.0, 0.0, 0.0, 1.0, get(0, 0.0), get(1, 0.0)],
            "scale" => [
                get(0, 1.0),
                0.0,
                0.0,
                a.get(1).copied().unwrap_or(get(0, 1.0)),
                0.0,
                0.0,
            ],
            "rotate" => {
                let r = (get(0, 0.0) * PI) / 180.0;
                let c = cos(r);
                let s = sin(r);
                let cx = get(1, 0.0);
                let cy = get(2, 0.0);
                [c, s, -s, c, cx - c * cx + s * cy, cy - s * cx - c * cy]
            }
            "skewX" => [1.0, 0.0, tan((get(0, 0.0) * PI) / 180.0), 1.0, 0.0, 0.0],
            "skewY" => [1.0, tan((get(0, 0.0) * PI) / 180.0), 0.0, 1.0, 0.0, 0.0],
            _ => IDENTITY,
        };
        m = multiply(&m, &t);
        i = end;
    }
    m
}

/// Pixels per unit (CSS: 96 px to the inch).
fn px_per(unit: &str) -> Option<f64> {
    Some(match unit {
        "" | "px" => 1.0,
        "mm" => 96.0 / 25.4,
        "cm" => 96.0 / 2.54,
        "in" => 96.0,
        "pt" => 96.0 / 72.0,
        "pc" => 16.0,
        "q" => 96.0 / 101.6,
        _ => return None,
    })
}

const UNITS: [&str; 11] = [
    "px", "mm", "cm", "in", "pt", "pc", "q", "em", "ex", "rem", "%",
];

/// A length: its number and unit (lower case; "" for none).
#[derive(Clone, Debug, PartialEq)]
struct Length {
    value: f64,
    unit: String,
}

fn parse_length(v: Option<&str>) -> Option<Length> {
    let v = v.unwrap_or("");
    let t = v.trim_start_matches(is_space);
    let n = number_len(t.as_bytes());
    if n == 0 {
        return None;
    }
    let value = t[..n].parse::<f64>().unwrap_or(f64::NAN);
    let rest = t[n..].trim_start_matches(is_space);
    let (unit, rest) = match UNITS.iter().find(|u| {
        rest.len() >= u.len()
            && rest.is_char_boundary(u.len())
            && rest[..u.len()].eq_ignore_ascii_case(u)
    }) {
        Some(u) => (u.to_string(), &rest[u.len()..]),
        None => (String::new(), rest),
    };
    if !rest.chars().all(is_space) {
        return None;
    }
    Some(Length { value, unit })
}

/// A length in user units; % against `percent`, em against `em`.
pub(crate) fn to_user(v: Option<&str>, percent: f64, em: f64) -> Option<f64> {
    let l = parse_length(v)?;
    Some(match l.unit.as_str() {
        "%" => (l.value * percent) / 100.0,
        "em" | "rem" => l.value * em,
        "ex" => l.value * em * 0.5,
        u => l.value * px_per(u).unwrap_or(1.0),
    })
}

/// The viewBox → viewport map with preserveAspectRatio (SVG 1.1 §7.8).
pub(crate) fn view_box_transform(vb: &[f64], width: f64, height: f64, par: &str) -> Matrix {
    let get = |k: usize| vb.get(k).copied().unwrap_or(f64::NAN);
    let (x, y, w, h) = (get(0), get(1), get(2), get(3));
    let words: Vec<&str> = split_on(par, is_space)
        .into_iter()
        .filter(|t| *t != "defer")
        .collect();
    let align = words.first().copied().unwrap_or("xMidYMid");
    let mut sx = width / w;
    let mut sy = height / h;
    let mut tx = 0.0;
    let mut ty = 0.0;
    if align != "none" {
        let s = if words.get(1) == Some(&"slice") {
            maximum(sx, sy)
        } else {
            minimum(sx, sy)
        };
        sx = s;
        sy = s;
        let ax = if align.contains("xMid") {
            0.5
        } else if align.contains("xMax") {
            1.0
        } else {
            0.0
        };
        let ay = if align.contains("YMid") {
            0.5
        } else if align.contains("YMax") {
            1.0
        } else {
            0.0
        };
        tx = (width - w * s) * ax;
        ty = (height - h * s) * ay;
    }
    [sx, 0.0, 0.0, sy, tx - x * sx, ty - y * sy]
}

/// A viewBox of a width and a height above 0.
pub(crate) fn view_box_of(v: Option<&str>) -> Option<Vec<f64>> {
    let a = nums(v);
    (a.len() == 4 && a[2] > 0.0 && a[3] > 0.0).then_some(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours() {
        let color = |s: &str| read_color(s).map(|c| (c.hex, c.alpha));
        assert_eq!(color("#abc"), Some(("#AABBCC".into(), 1.0)));
        assert_eq!(
            color("rgb(10% 20% 30% / 0.5)"),
            Some(("#1A334D".into(), 0.5))
        );
        assert_eq!(color("hsl(120, 100%, 25%)"), Some(("#008000".into(), 1.0)));
        assert_eq!(color(" Red "), Some(("#FF0000".into(), 1.0)));
        assert_eq!(color("url(#a)"), None);
    }

    #[test]
    fn declarations() {
        let d = parse_decls("Fill: red ; stroke:#000 ! important;:x; y");
        let d: Vec<(&str, &str)> = d.iter().map(|d| (&*d.prop, &*d.value)).collect();
        assert_eq!(d, [("fill", "red"), ("stroke", "#000")]);
    }

    #[test]
    fn transforms_lengths_and_the_view_box() {
        assert_eq!(
            read_transform(Some("translate(3) scale(2,4)")),
            [2.0, 0.0, 0.0, 4.0, 3.0, 0.0]
        );
        assert_eq!(
            read_transform(Some("scale(2) çöp matrix(1 2)")),
            read_transform(Some("scale(2)"))
        );
        assert_eq!(to_user(Some("1in"), 0.0, 16.0), Some(96.0));
        assert_eq!(to_user(Some("50%"), 80.0, 16.0), Some(40.0));
        assert_eq!(to_user(Some("2 elma"), 0.0, 16.0), None);
        assert_eq!(view_box_of(Some("0 0 10 0")), None);
        // Fitted in the middle, then stretched.
        let vb = [0.0, 0.0, 10.0, 20.0];
        assert_eq!(
            view_box_transform(&vb, 20.0, 20.0, "xMidYMid meet"),
            [1.0, 0.0, 0.0, 1.0, 5.0, 0.0]
        );
        assert_eq!(
            view_box_transform(&vb, 20.0, 20.0, "none"),
            [2.0, 0.0, 0.0, 1.0, 0.0, 0.0]
        );
    }
}
