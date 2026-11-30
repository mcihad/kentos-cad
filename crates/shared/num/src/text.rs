//! Numbers as Turkish text writes them (plan/bakim.md BK-50): a count with its thousands parted by points
//! (`1.234.567`). One writing for every count the interface and its messages say. And the white space a typed value
//! is trimmed of before it is read (BK-88): one set for every reader.

/// `n` with its thousands parted by points: `12400` → `12.400`.
pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// A scale's denominator as a scale is written (docs/adr/9365): no point between its digits, which would read as a
/// decimal one in a project whose decimals are pointed; from 10 000 on its thousands parted by a no-break space:
/// `1000`, `2858`, `25 000`, `1 000 000`. The same in every readout (the status bar, Öznitelikler, the settings, sheets).
pub fn scale_number(n: u64) -> String {
    let digits = n.to_string();
    if n < 10_000 {
        return digits;
    }
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 * 2);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('\u{a0}');
        }
        out.push(c);
    }
    out
}

/// A whole number, rounded half away from zero, with its thousands parted by points and its sign: `-500000.4` →
/// `-500.000`.
pub fn thousands_signed(v: f64) -> String {
    let n = v.round() as i64;
    let text = thousands(n.unsigned_abs());
    if n < 0 { format!("-{text}") } else { text }
}

/// `v` with `places` decimals and a decimal comma, as Rust's formatting rounds it (`2.5` with none → `2`): `1,250`.
/// The text Turkish writes where a window shows a fixed number of decimals.
pub fn comma<V: std::borrow::Borrow<f64>>(v: V, places: usize) -> String {
    let v = *v.borrow();
    format!("{v:.places$}").replace('.', ",")
}

/// `v` with at most `places` decimals, the trailing zeros and a bare point dropped, and a decimal comma: `1.250` with
/// three → `1,25`, `2.0` → `2`. Rounded as Rust's formatting rounds it; with no decimals asked nothing is dropped.
pub fn comma_trimmed<V: std::borrow::Borrow<f64>>(v: V, places: usize) -> String {
    let v = *v.borrow();
    let text = format!("{v:.places$}");
    if !text.contains('.') {
        return text;
    }
    text.trim_end_matches('0')
        .trim_end_matches('.')
        .replace('.', ",")
}

/// `v` in the shortest digits that read back, written out (never with an exponent, so that a field's reader takes
/// it back), and no sign on zero: `27`, `0.9996`, `0.0000001`, `100000000000000000000`. NaN and the infinities as
/// Rust writes them. The text a tool or a field opens with.
pub fn shortest(v: f64) -> String {
    if v == 0.0 {
        return "0".to_owned();
    }
    format!("{v}")
}

/// [`shortest`] with a decimal comma (`0,9996`, `27`, no sign on zero): a stored value as a window or a message shows
/// it.
pub fn comma_shortest(v: f64) -> String {
    shortest(v).replace('.', ",")
}

/// `v` with its sign (`+` or `-`), `places` decimals and a decimal comma, as Rust's formatting rounds it: `+1,250`,
/// `-0,50`. A change or a difference as a table shows it.
pub fn comma_signed(v: f64, places: usize) -> String {
    format!("{v:+.places$}").replace('.', ",")
}

/// A plain decimal as written by hand: digits, at most one point or comma, digits (`118,5`, `723.525`, `12`); none for
/// any other text (a sign, an exponent, grouping as `1.250,50`, words, white space). Read exactly as the decimal says.
pub fn plain_decimal(text: &str) -> Option<f64> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let plain = match text.split_once(['.', ',']) {
        Some((whole, fraction)) => digits(whole) && digits(fraction),
        None => digits(text),
    };
    plain.then(|| text.replace(',', ".").parse().ok()).flatten()
}

/// White space as a typed value is trimmed of (ECMAScript's WhiteSpace and LineTerminator): Unicode's white space
/// without NEL (U+0085), with the byte order mark (U+FEFF). Written out, so that it does not move with the Unicode
/// version of the standard library.
pub fn is_white(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000d}'
            | ' '
            | '\u{00a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

/// `text` without the white space ([`is_white`]) at either end.
pub fn trim_white(text: &str) -> &str {
    text.trim_matches(is_white)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_has_no_point_between_its_digits() {
        assert_eq!(scale_number(1000), "1000");
        assert_eq!(scale_number(2858), "2858");
        assert_eq!(scale_number(25_000), "25\u{a0}000");
        assert_eq!(scale_number(1_000_000), "1\u{a0}000\u{a0}000");
    }

    #[test]
    fn the_shortest_and_the_signed_with_a_comma() {
        assert_eq!(comma_shortest(0.9996), "0,9996");
        assert_eq!(comma_shortest(27.0), "27");
        assert_eq!(comma_shortest(-0.0), "0");
        assert_eq!(comma_shortest(1e21), "1000000000000000000000");
        assert_eq!(comma_signed(1.25, 3), "+1,250");
        assert_eq!(comma_signed(-0.5, 2), "-0,50");
        assert_eq!(comma_signed(0.0, 1), "+0,0");
    }

    #[test]
    fn counts_in_threes() {
        for (n, text) in [
            (0, "0"),
            (7, "7"),
            (999, "999"),
            (1000, "1.000"),
            (12_400, "12.400"),
            (2_199_464, "2.199.464"),
        ] {
            assert_eq!(thousands(n), text);
        }
        assert_eq!(thousands(u64::MAX), "18.446.744.073.709.551.615");
        assert_eq!(thousands_signed(-500_000.4), "-500.000");
        assert_eq!(thousands_signed(0.4), "0");
        assert_eq!(thousands_signed(-0.4), "0");
    }

    #[test]
    fn a_decimal_comma() {
        assert_eq!(comma(1.25, 3), "1,250");
        assert_eq!(comma(-0.004, 2), "-0,00");
        assert_eq!(comma(12.0, 0), "12");
        assert_eq!(comma(f64::NAN, 1), "NaN");
    }

    #[test]
    fn the_shortest_digits_written_out() {
        assert_eq!(shortest(27.0), "27");
        assert_eq!(shortest(0.9996), "0.9996");
        assert_eq!(shortest(-0.0), "0");
        assert_eq!(shortest(-2.5), "-2.5");
        assert_eq!(shortest(1e-7), "0.0000001");
        assert_eq!(shortest(1e20), "100000000000000000000");
        assert_eq!(shortest(0.1 + 0.2), "0.30000000000000004");
        for v in [1.5, 1e-300, 123456.789, -7.25e18] {
            assert_eq!(shortest(v).parse::<f64>(), Ok(v), "{v} reads back");
        }
    }

    #[test]
    fn a_plain_decimal() {
        assert_eq!(plain_decimal("118,5"), Some(118.5));
        assert_eq!(plain_decimal("723.525"), Some(723.525));
        assert_eq!(plain_decimal("12"), Some(12.0));
        for no in ["1.250,50", "tapuda yok", "-1", "1e3", " 1", "1.", ",5", ""] {
            assert_eq!(plain_decimal(no), None, "{no:?}");
        }
    }

    #[test]
    fn white_space_is_unicode_s_without_nel_with_the_byte_order_mark() {
        for c in (0..=0x10FFFF).filter_map(char::from_u32) {
            let unicode = (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}';
            assert_eq!(is_white(c), unicode, "U+{:04X}", c as u32);
        }
        assert_eq!(trim_white("\u{feff}\u{3000} 12,5\t\u{2028}"), "12,5");
        assert_eq!(trim_white("\u{85}x\u{85}"), "\u{85}x\u{85}");
    }

    #[test]
    fn a_decimal_comma_without_trailing_zeros() {
        assert_eq!(comma_trimmed(1.25, 3), "1,25");
        assert_eq!(comma_trimmed(2.0, 2), "2");
        assert_eq!(comma_trimmed(100.0, 0), "100");
        assert_eq!(comma_trimmed(0.1234567, 3), "0,123");
        assert_eq!(comma_trimmed(-0.0004, 3), "-0");
    }
}
