//! A formula's values: what counts as a number, as true and as empty, their order and their text.

use std::cmp::Ordering;

use crate::{number, text};

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Value {
    #[default]
    Null,
    Num(f64),
    Text(String),
    Bool(bool),
}

impl Value {
    pub fn text(s: impl Into<String>) -> Value {
        Value::Text(s.into())
    }

    /// A number that is not finite is empty.
    pub(crate) fn finite(x: f64) -> Value {
        if x.is_finite() {
            Value::Num(x)
        } else {
            Value::Null
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            Value::Null => true,
            Value::Text(s) => s.is_empty(),
            _ => false,
        }
    }

    pub fn is_true(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Num(x) => *x != 0.0,
            Value::Text(s) => !s.is_empty(),
        }
    }

    /// The number it is or its text writes (`452.13`, the decimal separator a dot); none otherwise.
    pub fn to_number(&self) -> Option<f64> {
        match self {
            Value::Num(x) => Some(*x).filter(|x| x.is_finite()),
            Value::Bool(b) => Some(f64::from(u8::from(*b))),
            Value::Text(s) => {
                let s = text::trim(s);
                // Rust also reads “inf” and “nan”, which are words here.
                let written = s
                    .bytes()
                    .all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E'));
                written
                    .then(|| s.parse::<f64>().ok())
                    .flatten()
                    .filter(|x| x.is_finite())
            }
            Value::Null => None,
        }
    }

    /// Its text: nothing for empty, doğru or yanlış, a number by [`number_text`].
    pub fn to_text(&self) -> String {
        match self {
            Value::Null => String::new(),
            Value::Bool(b) => if *b { "doğru" } else { "yanlış" }.to_owned(),
            Value::Num(x) => number_text(*x),
            Value::Text(s) => s.clone(),
        }
    }

    /// Whether two values are equal: numbers within 1e-9 (relative above 1), text as it is, empty only with empty.
    pub fn equals(&self, other: &Value) -> bool {
        if self.is_empty() || other.is_empty() {
            return self.is_empty() && other.is_empty();
        }
        if matches!(self, Value::Bool(_)) || matches!(other, Value::Bool(_)) {
            return self.is_true() == other.is_true();
        }
        match (self.to_number(), other.to_number()) {
            (Some(a), Some(b)) => (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0),
            _ => self.to_text() == other.to_text(),
        }
    }

    /// Their order: numbers by value, text in the Turkish alphabet's; none when one is empty.
    pub fn compare(&self, other: &Value) -> Option<Ordering> {
        if self.is_empty() || other.is_empty() {
            return None;
        }
        match (self.to_number(), other.to_number()) {
            (Some(a), Some(b)) => a.partial_cmp(&b),
            _ => Some(compare_text(&self.to_text(), &other.to_text())),
        }
    }
}

/// A number's text: an integer as it is, any other to 12 significant digits, so 0.1 + 0.2 writes 0.3.
pub fn number_text(x: f64) -> String {
    if x.trunc() == x || !x.is_finite() {
        number::to_string(x)
    } else {
        number::to_string_precision(x, 12)
    }
}

/// The Turkish alphabet with q, w and x where Latin has them.
const ALPHABET: &str = "abcçdefgğhıijklmnoöpqrsştuüvwxyz";

/// Where a letter sorts: what is no letter first (by code point), then the alphabet, then other letters.
fn place(c: char) -> (u8, u32) {
    if !c.is_alphabetic() {
        return (0, u32::from(c));
    }
    match ALPHABET.chars().position(|a| a == c) {
        Some(i) => (1, u32::try_from(i).unwrap_or(u32::MAX)),
        None => (2, u32::from(c)),
    }
}

/// Two texts in Turkish order, their case apart only when nothing else is (small letters first).
pub fn compare_text(a: &str, b: &str) -> Ordering {
    let (la, lb) = (text::lower_tr(a), text::lower_tr(b));
    la.chars()
        .map(place)
        .cmp(lb.chars().map(place))
        .then_with(|| b.cmp(a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_out_of_text() {
        for (s, n) in [
            ("452.13", Some(452.13)),
            (" 12 ", Some(12.0)),
            ("+.5", Some(0.5)),
            ("5.", Some(5.0)),
            ("1,5", None),
            ("", None),
            ("abc", None),
            ("inf", None),
            (".", None),
            ("1e400", None),
        ] {
            assert_eq!(Value::text(s).to_number(), n, "{s:?}");
        }
    }

    #[test]
    fn text_of_numbers_and_order() {
        assert_eq!(number_text(0.1 + 0.2), "0.3");
        assert_eq!(number_text(600.0), "600");
        assert_eq!(number_text(-0.0), "0");
        assert_eq!(number_text(1234567890.125), "1234567890.13");
        assert_eq!(compare_text("Çınar", "Dut"), Ordering::Less);
        assert_eq!(compare_text("Ceviz", "Çam"), Ordering::Less);
        assert_eq!(compare_text("ılgın", "iğde"), Ordering::Less);
        assert_eq!(compare_text("arsa", "Arsa"), Ordering::Less);
    }
}
