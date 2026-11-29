//! CSS colours as MapLibre styles write them (docs/adr/0208 §9): `#rgb`,
//! `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()`, `hsl()`, `hsla()`
//! (commas or spaces, percentages) and the named colours of CSS Color 4.
//! A colour is `[r, g, b, a]`, each 0 to 1.

pub type Rgba = [f64; 4];

/// A colour of a style's text; none for one that does not read.
pub fn parse(text: &str) -> Option<Rgba> {
    let t = text.trim().to_ascii_lowercase();
    if let Some(hex) = t.strip_prefix('#') {
        let digit = |c: u8| (c as char).to_digit(16).map(f64::from);
        let b = hex.as_bytes();
        let two = |i: usize| Some((digit(b[i])? * 16.0 + digit(b[i + 1])?) / 255.0);
        let one = |i: usize| Some(digit(b[i])? * 17.0 / 255.0);
        return match b.len() {
            3 => Some([one(0)?, one(1)?, one(2)?, 1.0]),
            4 => Some([one(0)?, one(1)?, one(2)?, one(3)?]),
            6 => Some([two(0)?, two(2)?, two(4)?, 1.0]),
            8 => Some([two(0)?, two(2)?, two(4)?, two(6)?]),
            _ => None,
        };
    }
    if t == "transparent" {
        return Some([0.0, 0.0, 0.0, 0.0]);
    }
    if let Some(rgb) = kentos_style_core::css::named(&t) {
        return Some([
            f64::from((rgb >> 16) & 255) / 255.0,
            f64::from((rgb >> 8) & 255) / 255.0,
            f64::from(rgb & 255) / 255.0,
            1.0,
        ]);
    }
    let open = t.find('(')?;
    let name = t[..open].trim();
    let inner = t[open + 1..].strip_suffix(')')?;
    let parts: Vec<&str> = inner
        .split([',', ' ', '/'])
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let num = |p: &str, whole: f64| -> Option<f64> {
        match p.strip_suffix('%') {
            Some(v) => v.parse::<f64>().ok().map(|v| v / 100.0 * whole),
            None => p.parse::<f64>().ok(),
        }
    };
    let alpha = |p: Option<&&str>| -> Option<f64> {
        p.map_or(Some(1.0), |a| num(a, 1.0))
            .map(|a| a.clamp(0.0, 1.0))
    };
    match name {
        "rgb" | "rgba" if parts.len() >= 3 => Some([
            (num(parts[0], 255.0)? / 255.0).clamp(0.0, 1.0),
            (num(parts[1], 255.0)? / 255.0).clamp(0.0, 1.0),
            (num(parts[2], 255.0)? / 255.0).clamp(0.0, 1.0),
            alpha(parts.get(3))?,
        ]),
        "hsl" | "hsla" if parts.len() >= 3 => {
            // Written as decimals, it is computed exactly: a channel that falls on a half rounds up whatever the
            // last digit of a floating-point product says (docs/adr/9401 §15).
            if let Some([r, g, b]) = hsl_exact(parts[0], parts[1], parts[2]) {
                let c = |v: u8| f64::from(v) / 255.0;
                return Some([c(r), c(g), c(b), alpha(parts.get(3))?]);
            }
            let h = parts[0].trim_end_matches("deg").parse::<f64>().ok()?;
            let s = num(parts[1], 1.0)?.clamp(0.0, 1.0);
            let l = num(parts[2], 1.0)?.clamp(0.0, 1.0);
            let [r, g, b] = hsl(h, s, l);
            Some([r, g, b, alpha(parts.get(3))?])
        }
        _ => None,
    }
}

/// A fraction `n / d` (`d > 0`), kept reduced.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Q {
    n: i128,
    d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Q {
    fn new(n: i128, d: i128) -> Option<Self> {
        if d == 0 {
            return None;
        }
        let g = gcd(n, d).max(1) * d.signum();
        Some(Q { n: n / g, d: d / g })
    }
    fn int(n: i128) -> Self {
        Q { n, d: 1 }
    }
    fn add(self, o: Q) -> Option<Q> {
        Q::new(
            self.n
                .checked_mul(o.d)?
                .checked_add(o.n.checked_mul(self.d)?)?,
            self.d.checked_mul(o.d)?,
        )
    }
    fn sub(self, o: Q) -> Option<Q> {
        self.add(Q { n: -o.n, d: o.d })
    }
    fn mul(self, o: Q) -> Option<Q> {
        Q::new(self.n.checked_mul(o.n)?, self.d.checked_mul(o.d)?)
    }
    fn less(self, o: Q) -> Option<bool> {
        Some(self.n.checked_mul(o.d)? < o.n.checked_mul(self.d)?)
    }
    fn min(self, o: Q) -> Option<Q> {
        Some(if o.less(self)? { o } else { self })
    }
    fn max(self, o: Q) -> Option<Q> {
        Some(if self.less(o)? { o } else { self })
    }
}

/// A decimal as written (`-357.5`, `50`, `.25`) as an exact fraction; none for any other spelling (an exponent, more
/// than six decimals), which the floating-point reading takes.
fn decimal(t: &str) -> Option<Q> {
    let (sign, t) = match t.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, t.strip_prefix('+').unwrap_or(t)),
    };
    let (int, frac) = t.split_once('.').unwrap_or((t, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if (int.is_empty() && frac.is_empty())
        || !digits(int)
        || !digits(frac)
        || int.len() > 12
        || frac.len() > 6
    {
        return None;
    }
    let n: i128 = format!("{int}{frac}").parse().ok()?;
    Q::new(sign * n, 10i128.pow(frac.len() as u32))
}

/// A saturation or lightness: a percentage of 1, or a number that is the share itself, clamped to 0…1.
fn share(t: &str) -> Option<Q> {
    let q = match t.strip_suffix('%') {
        Some(v) => decimal(v)?.mul(Q::new(1, 100)?)?,
        None => decimal(t)?,
    };
    q.max(Q::int(0))?.min(Q::int(1))
}

/// HSL to 8-bit RGB (CSS Color 4 §7.1) in exact fractions, each channel rounded half up; none when a part is no plain
/// decimal.
fn hsl_exact(h: &str, s: &str, l: &str) -> Option<[u8; 3]> {
    let h = decimal(h.trim_end_matches("deg"))?;
    // The hue within one turn first: the fractions stay small whatever the turn count.
    let h = Q::new(h.n.rem_euclid(h.d.checked_mul(360)?), h.d)?;
    let (s, l) = (share(s)?, share(l)?);
    let a = s.mul(l.min(Q::int(1).sub(l)?)?)?;
    let channel = |n: i128| -> Option<u8> {
        let k = Q::int(n).add(h.mul(Q::new(1, 30)?)?)?;
        let k = Q::new(k.n.rem_euclid(k.d.checked_mul(12)?), k.d)?;
        let c = k
            .sub(Q::int(3))?
            .min(Q::int(9).sub(k)?)?
            .min(Q::int(1))?
            .max(Q::int(-1))?;
        let v = l.sub(a.mul(c)?)?.max(Q::int(0))?.min(Q::int(1))?;
        // round(v · 255), a half up: ⌊(2·255·n + d) / 2d⌋.
        let x = (v.n.checked_mul(510)?.checked_add(v.d)?).div_euclid(v.d.checked_mul(2)?);
        u8::try_from(x).ok()
    };
    Some([channel(0)?, channel(8)?, channel(4)?])
}

/// HSL to RGB (CSS Color 4 §7.1), for a part that is no plain decimal.
fn hsl(h: f64, s: f64, l: f64) -> [f64; 3] {
    let h = h.rem_euclid(360.0) / 360.0;
    let f = |n: f64| {
        let k = (n + h * 12.0) % 12.0;
        let a = s * l.min(1.0 - l);
        l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    [f(0.0), f(8.0), f(4.0)]
}

/// `#rrggbb` of a colour (its alpha left to an opacity).
pub fn hex(c: Rgba) -> String {
    let b = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", b(c[0]), b(c[1]), b(c[2]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_form() {
        assert_eq!(parse("#f00"), Some([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(
            parse("#FF000080").map(|c| (c[3] * 255.0).round()),
            Some(128.0)
        );
        assert_eq!(parse("rgba(255, 0, 0, 0.5)"), Some([1.0, 0.0, 0.0, 0.5]));
        assert_eq!(parse("rgb(100% 0% 0% / 50%)"), Some([1.0, 0.0, 0.0, 0.5]));
        let c = parse("hsl(120, 100%, 50%)").unwrap();
        assert!((c[1] - 1.0).abs() < 1e-12 && c[0].abs() < 1e-12);
        let c = parse("hsla(30, 19%, 90%, 0.4)").unwrap();
        assert_eq!(hex(c), "#eae6e1");
        assert_eq!(
            parse("Gainsboro"),
            Some([220.0 / 255.0, 220.0 / 255.0, 220.0 / 255.0, 1.0])
        );
        assert_eq!(parse("transparent").map(|c| c[3]), Some(0.0));
        assert_eq!(parse("nope"), None);
        assert_eq!(parse("#12345"), None);
    }

    /// CSS's hsl() against the independent reference (exact fractions, fixtures/style/v1/css-colour.json): a channel
    /// that falls on a half rounds up, whatever the last digit of a floating-point product says.
    #[test]
    fn hsl_is_the_exact_reference() {
        let data: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../../fixtures/style/v1/css-colour.json"
        ))
        .expect("the reference reads");
        let mut wrong = Vec::new();
        for case in data["cases"].as_array().expect("cases") {
            let text = case["text"].as_str().expect("text");
            let c = parse(text).expect("a colour");
            let want = case["hex"].as_str().expect("hex");
            let alpha = case["alpha"].as_f64().unwrap_or(1.0);
            if hex(c) != want || (c[3] - alpha).abs() > 1e-12 {
                wrong.push(format!("{text}: {} want {want}", hex(c)));
            }
        }
        assert!(
            wrong.is_empty(),
            "{} of {}: {:?}",
            wrong.len(),
            data["cases"].as_array().map_or(0, Vec::len),
            &wrong[..wrong.len().min(5)]
        );
    }
}
