//! Numbers as the windows read and write them: a typed number with
//! its first comma a decimal point, a small angle with its fine unit and a small length in millimetres. The core's:
//! CBS's calculators and Harita's windows both use them (docs/adr/9199 §4.3).

use kentos_interaction::{Format, fixed, trim_white};

/// A number as typed: the first comma is a decimal
/// point; empty is none; anything else not a number is NaN.
pub fn read_number(text: &str) -> Option<f64> {
    let t = trim_white(text).replacen(',', ".", 1);
    if t.is_empty() {
        return None;
    }
    Some(if is_number(&t) {
        t.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    })
}

/// A window's number field (plan/bakim.md BK-50): blank is no value; a comma is the decimal point Turkish writes (a
/// point goes too); a finite number, or the field is refused. One reader for every window's fields.
pub fn field_number(text: &str) -> Result<Option<f64>, NotANumber> {
    let t = text.trim().replace(',', ".");
    if t.is_empty() {
        return Ok(None);
    }
    t.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .map(Some)
        .ok_or(NotANumber)
}

/// A field's text that is not a finite number ([`field_number`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotANumber;

/// [`field_number`], refused in words that name the field: “Genişlik: “x” bir sayı değil.”
pub fn field_number_named(text: &str, what: &str) -> Result<Option<f64>, String> {
    field_number(text).map_err(|NotANumber| format!("{what}: “{}” bir sayı değil.", text.trim()))
}

/// [`field_number`] where a blank field and a wrong one both give nothing.
pub fn typed_number(text: &str) -> Option<f64> {
    field_number(text).ok().flatten()
}

/// `^[-+]?(\d+(\.\d*)?|\.\d+)(e[-+]?\d+)?$`, case-insensitive.
fn is_number(t: &str) -> bool {
    let b = t.as_bytes();
    let mut i = usize::from(matches!(b.first(), Some(b'-' | b'+')));
    let digits = |from: usize| b[from..].iter().take_while(|c| c.is_ascii_digit()).count();
    let whole = digits(i);
    i += whole;
    let mut fraction = 0;
    if b.get(i) == Some(&b'.') {
        fraction = digits(i + 1);
        i += 1 + fraction;
    }
    if whole == 0 && fraction == 0 {
        return false;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(b.get(i + 1), Some(b'-' | b'+')));
        let exponent = digits(i + 1 + sign);
        if exponent == 0 {
            return false;
        }
        i += 1 + sign + exponent;
    }
    i == b.len()
}

/// A small angle (a misclosure) with its fine unit: grad with cc (10⁻⁴ g),
/// degrees with seconds.
pub fn small_angle_text(format: &Format, v: f64) -> String {
    if format.angle_unit_label() == "°" {
        format!(
            "{}° ({}″)",
            unsigned(fixed(v, 5)),
            unsigned(fixed(v * 3600.0, 1))
        )
    } else {
        format!(
            "{} g ({} cc)",
            unsigned(fixed(v, 5)),
            unsigned(fixed(v * 10_000.0, 1))
        )
    }
}

/// A small length (a misclosure) in millimetres.
pub fn mm_text(m: f64) -> String {
    format!("{} mm", unsigned(fixed(m * 1000.0, 1)))
}

/// A rounded value that came out as −0 reads as 0 (the web's `unsigned`,
/// `/^-0(\.0*)?$/`).
fn unsigned(text: String) -> String {
    let zero = text.strip_prefix("-0").is_some_and(|rest| {
        rest.is_empty()
            || rest
                .strip_prefix('.')
                .is_some_and(|d| d.bytes().all(|b| b == b'0'))
    });
    if zero { text[1..].to_owned() } else { text }
}

#[cfg(test)]
mod field_tests {
    use super::*;

    /// Blank is none, a comma is the decimal point, and only a finite number goes: `inf` and `NaN` read as numbers
    /// by Rust's parser, and seven windows took them before (plan/bakim.md BK-50).
    #[test]
    fn a_field_takes_a_finite_number_or_nothing() {
        assert_eq!(field_number(""), Ok(None));
        assert_eq!(field_number("  "), Ok(None));
        assert_eq!(field_number(" 1,5 "), Ok(Some(1.5)));
        assert_eq!(field_number("-0.25"), Ok(Some(-0.25)));
        for wrong in ["inf", "-inf", "NaN", "1e999", "abc", "1,2,3"] {
            assert_eq!(field_number(wrong), Err(NotANumber), "{wrong}");
        }
        assert_eq!(
            field_number_named("x ", "Genişlik"),
            Err("Genişlik: “x” bir sayı değil.".to_owned())
        );
        assert_eq!(typed_number("2,5"), Some(2.5));
        assert_eq!(typed_number("y"), None);
    }
}
