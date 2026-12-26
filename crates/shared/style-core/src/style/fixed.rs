//! A symbol's value written as a formula over an object's attributes (`{ "expr": …, "fallback": … }`), read as one
//! fixed value: what the formula gives an object without attributes, else its fallback. A drawing's symbols draw the
//! same on every object; files written while they did not are still read, and nothing of them disappears: a colour
//! without a value is the drawing's ink, a switch without one is on, a text without one is “…”.

use kentos_formula::{Name, Value};
use kentos_geometry_core::api::json::Json;

/// A formula's value with the fields `field` answers (none: the attribute is empty); None when it does not read.
pub fn worked_out(source: &str, field: &dyn Fn(&str) -> Option<String>) -> Option<Value> {
    let formula = kentos_formula::compile(source).ok()?;
    Some(formula.evaluate(&|name| match name {
        Name::Field(f) => field(f).map_or(Value::Null, Value::Text),
        Name::Variable(_) => Value::Null,
    }))
}

/// `v`'s formula without attributes; None when it has none, or when it does not read.
fn bare(v: &Json) -> Option<Value> {
    match v.get("expr") {
        Json::Str(source) => worked_out(source, &|_| None),
        _ => None,
    }
}

fn plain_text(v: &Json) -> Option<String> {
    match v {
        Json::Str(s) => Some(s.clone()),
        _ => None,
    }
}

pub fn number(v: &Json) -> Option<f64> {
    match v {
        Json::Num(x) => Some(*x),
        Json::Obj(_) => bare(v)
            .and_then(|x| x.to_number())
            .or_else(|| match v.get("fallback") {
                Json::Num(x) => Some(*x),
                _ => None,
            }),
        _ => None,
    }
}

pub fn text(v: &Json) -> Option<String> {
    match v {
        Json::Obj(_) => match bare(v) {
            Some(Value::Null) | None => {
                plain_text(v.get("fallback")).or_else(|| Some("…".to_owned()))
            }
            Some(x) => Some(x.to_text()),
        },
        v => plain_text(v),
    }
}

pub fn color(v: &Json) -> Option<String> {
    match v {
        Json::Obj(_) => bare(v)
            .map(|x| kentos_formula::text::trim(&x.to_text()).to_owned())
            .filter(|c| is_color(c))
            .or_else(|| plain_text(v.get("fallback")))
            .or_else(|| Some("ink".to_owned())),
        v => plain_text(v),
    }
}

/// A switch; one read from an attribute is its fallback, or on.
pub fn truth(v: &Json) -> Option<bool> {
    match v {
        Json::Bool(b) => Some(*b),
        Json::Obj(_) => match v.get("fallback") {
            Json::Bool(b) => Some(*b),
            _ => None,
        },
        _ => None,
    }
}

/// `/^(#[0-9a-f]{6}([0-9a-f]{2})?|ink|paper|fg|fg-dim)$/i`, or a number of the colour index (`aci:1` … `aci:255`)
/// or `byBlock`, an object's own (docs/adr/9507 §6).
fn is_color(s: &str) -> bool {
    match s.strip_prefix('#') {
        Some(hex) => {
            (hex.len() == 6 || hex.len() == 8) && hex.bytes().all(|b| b.is_ascii_hexdigit())
        }
        None => {
            s == "byBlock"
                || s.strip_prefix("aci:")
                    .and_then(|n| n.parse::<u8>().ok())
                    .is_some_and(|n| n > 0)
                || ["ink", "paper", "fg", "fg-dim"]
                    .iter()
                    .any(|c| s.eq_ignore_ascii_case(c))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(s: &str) -> Json {
        Json::parse(s).unwrap()
    }

    #[test]
    fn a_plain_value_is_itself() {
        assert_eq!(number(&json("2.5")), Some(2.5));
        assert_eq!(text(&json(r#""T""#)), Some("T".into()));
        assert_eq!(color(&json(r##""#123456""##)), Some("#123456".into()));
        assert_eq!(truth(&json("false")), Some(false));
        assert_eq!(number(&Json::Null), None);
        assert_eq!(color(&Json::Null), None);
    }

    #[test]
    fn a_formula_is_read_without_attributes_then_its_fallback() {
        assert_eq!(
            number(&json(r#"{"expr":"[En] * 2","fallback":3}"#)),
            Some(3.0)
        );
        assert_eq!(number(&json(r#"{"expr":"4 * 2","fallback":3}"#)), Some(8.0));
        assert_eq!(number(&json(r#"{"expr":"[En]"}"#)), None);
        assert_eq!(
            text(&json(r#"{"expr":"'T' || [Kademe]"}"#)),
            Some("T".into())
        );
        assert_eq!(
            text(&json(r#"{"expr":"eğer(boş([No]), '', [No])"}"#)),
            Some(String::new())
        );
        assert_eq!(
            color(&json(r##"{"expr":"[Renk]","fallback":"#112233"}"##)),
            Some("#112233".into())
        );
    }

    #[test]
    fn what_has_no_value_is_still_drawn() {
        for source in [
            "[Ad]",
            "durum eğer [Ad] = 'a' ise 'b' son",
            "olmayan_işlev([Ad])",
        ] {
            let v = Json::Obj(vec![("expr".to_owned(), Json::Str(source.to_owned()))]);
            assert_eq!(text(&v), Some("…".into()), "{source}");
            assert_eq!(color(&v), Some("ink".into()), "{source}");
            assert_eq!(truth(&v), None, "{source}");
        }
    }

    #[test]
    fn the_library_s_formulas_read() {
        assert_eq!(
            number(&json(r#"{"expr":"varsayılan(sayı([Taç]), 6) * 2"}"#)),
            Some(12.0)
        );
        assert_eq!(
            text(&json(r#"{"expr":"varsayılan([Ad], '')"}"#)),
            Some(String::new())
        );
    }
}
