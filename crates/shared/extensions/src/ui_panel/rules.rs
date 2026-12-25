//! A panel component's rules (docs/adr/8057 §33): `visibleWhen`, `requiredWhen`
//! and `enabledWhen`, formulas (kentos-formula) over the panel's inputs by their ids. The host works them out as the user
//! changes a value, with no Python: a field shown, asked or usable by the panel's own values.
//!
//! - **Checked at Kapı 1:** a rule compiles against the panel's inputs, each by its id with its type (a number field a
//!   number, a check yes or no, the rest text); a name that is not an input's id and an `@` value are said.
//! - **An id with a hyphen is written in brackets** (`[en-sik]`): bare, `en-sik` reads as a subtraction.
//! - **What a rule reads** ([`holds`]): an input's value as the formula reads it: a number as `4.5`, a check
//!   `true` or `false`, a date ISO, a multiple choice's chosen values joined (`içerir(bilgiler, 'tarih')`), the rest as
//!   written; an empty one is empty. A rule that is not true (empty too) does not hold.

use kentos_formula::text::fold_turkish;
use kentos_formula::{Formula, Name, Value};
use serde_json::Value as Json;

use super::values::Moment;

/// The keys a component's rules are written under.
pub const RULE_KEYS: [&str; 3] = ["visibleWhen", "requiredWhen", "enabledWhen"];

/// A component's rules and worked-out values (values.rs), as written: the formulas read beside its keys.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rules {
    /// Shown only while this holds.
    pub visible_when: Option<String>,
    /// Asked of the user (as `required`) while this holds.
    pub required_when: Option<String>,
    /// Usable (a button pressed, a field typed in) only while this holds.
    pub enabled_when: Option<String>,
    /// Its value, worked out again as the inputs it reads change (`calculate`).
    pub calculate: Option<String>,
    /// Its first value, worked out when the panel opens (`defaultExpr`).
    pub default_expr: Option<String>,
    /// The tab whose page it is on (tabs.rs); none for every page.
    pub tab: Option<String>,
    /// The row whose line it shares (rows.rs); none for a line of its own.
    pub row: Option<String>,
}

impl Rules {
    /// The rules a component's JSON writes; a key that is not text is Kapı 1's to say.
    pub fn of(component: &Json) -> Rules {
        let text = |key: &str| {
            component
                .get(key)
                .and_then(Json::as_str)
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_owned)
        };
        Rules {
            visible_when: text("visibleWhen"),
            required_when: text("requiredWhen"),
            enabled_when: text("enabledWhen"),
            calculate: text("calculate"),
            default_expr: text("defaultExpr"),
            tab: super::tabs::tab_of(component),
            row: super::rows::row_of(component),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.visible_when.is_none()
            && self.required_when.is_none()
            && self.enabled_when.is_none()
            && self.calculate.is_none()
            && self.default_expr.is_none()
            && self.tab.is_none()
    }
}

/// How a formula reads an input's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldType {
    Number,
    Bool,
    /// Text; a date or a moment too, ISO, which compares in time order.
    Text,
}

/// The type an input of `kind` is read as; none for a component that holds no value.
pub fn input_type(kind: &str) -> Option<FieldType> {
    Some(match kind {
        "numberField" => FieldType::Number,
        "checkbox" => FieldType::Bool,
        "dateField" | "dateTimeField" | "textField" | "timeField" | "select" | "multiSelect"
        | "layerPicker" | "fieldPicker" | "featurePicker" | "filePicker" | "crsPicker"
        | "pointPicker" | "shapePicker" | "relationPicker" => FieldType::Text,
        _ => return None,
    })
}

/// The panel's inputs, (id, type), in the body's order.
pub fn inputs_of(body: &[Json]) -> Vec<(String, FieldType)> {
    body.iter()
        .filter_map(|c| {
            let ty = input_type(c.get("type").and_then(Json::as_str)?)?;
            Some((c.get("id").and_then(Json::as_str)?.to_owned(), ty))
        })
        .collect()
}

/// A rule or a worked-out value read once: its formula, the inputs it reads and the moment it reads.
#[derive(Clone, Debug)]
pub struct PanelFormula {
    formula: Formula,
    /// The ids of the inputs it reads, in the order they first appear.
    pub fields: Vec<String>,
    /// Each one's type, beside [`PanelFormula::fields`].
    types: Vec<FieldType>,
    /// What `@tarih` and `@simdi` give; none in a rule.
    moment: Option<Moment>,
}

impl PanelFormula {
    /// `source` read against the panel's inputs, or why not (Kapı 1's words); `other` words an `@` value it does not
    /// read, by its name.
    pub(super) fn read(
        source: &str,
        inputs: &[(String, FieldType)],
        moment: Option<&Moment>,
        other: impl Fn(&str) -> String,
    ) -> Result<PanelFormula, String> {
        let formula = kentos_formula::compile(&moment_calls(source))
            .map_err(|e| format!("{} ({}. karakter).", e.message, e.at))?;
        let mut fields = Vec::new();
        let mut types = Vec::new();
        for name in &formula.fields {
            let Some((id, ty)) = inputs.iter().find(|(id, _)| id == name).or_else(|| {
                let folded = fold_turkish(name);
                inputs.iter().find(|(id, _)| fold_turkish(id) == folded)
            }) else {
                let ids: Vec<&str> = inputs.iter().map(|(id, _)| id.as_str()).collect();
                return Err(format!(
                    "“{name}” paneldeki bir girdinin kimliği değil; girdiler: {} (tireli kimlik köşeli parantezle: [en-sik]).",
                    if ids.is_empty() {
                        "yok".to_owned()
                    } else {
                        ids.join(", ")
                    }
                ));
            };
            fields.push(id.clone());
            types.push(*ty);
        }
        if let Some(name) = formula
            .variables
            .iter()
            .find(|v| moment.is_none() || Moment::name(v).is_none())
        {
            return Err(other(name));
        }
        Ok(PanelFormula {
            formula,
            fields,
            types,
            moment: moment.cloned(),
        })
    }

    /// Its value from the panel's: `value` gives an input's text by its id (module doc); none is empty.
    pub(super) fn evaluate(&self, value: impl Fn(&str) -> Option<String>) -> Value {
        self.formula.evaluate(&|name| match name {
            Name::Field(name) => {
                let Some(at) = self.formula.fields.iter().position(|f| f == name) else {
                    return Value::Null;
                };
                match (value(&self.fields[at]), self.types[at]) {
                    (None, _) => Value::Null,
                    (Some(text), FieldType::Bool) => Value::Bool(text == "true"),
                    (Some(text), FieldType::Number) => Value::text(text)
                        .to_number()
                        .map_or(Value::Null, Value::Num),
                    (Some(text), FieldType::Text) => Value::text(text),
                }
            }
            Name::Variable(name) => match (&self.moment, Moment::name(name)) {
                (Some(m), Some("tarih")) => Value::text(m.today.clone()),
                (Some(m), Some(_)) => Value::text(m.now.clone()),
                _ => Value::Null,
            },
        })
    }
}

/// `source` with `bugün()` written `@tarih` and `şimdi()` written `@simdi` (their other names too), what stands in
/// quotes or brackets as it is. The places after them do not move: `@tarih ` is as long as `bugün()`.
fn moment_calls(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(c) = rest.chars().next() {
        let close = match c {
            '\'' | '"' => Some(c),
            '[' => Some(']'),
            _ => None,
        };
        let length = if let Some(close) = close {
            rest[1..].find(close).map_or(rest.len(), |i| i + 2)
        } else if c.is_alphabetic() || c == '_' || c == '@' {
            let word = rest[c.len_utf8()..]
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .map_or(rest.len(), |i| i + c.len_utf8());
            let name = match fold_turkish(&rest[..word]).as_str() {
                "BUGUN" | "TODAY" => Some("@tarih"),
                "SIMDI" | "NOW" => Some("@simdi"),
                _ => None,
            };
            let call = rest[word..]
                .trim_start()
                .strip_prefix('(')
                .and_then(|r| r.trim_start().strip_prefix(')'));
            if let (Some(name), Some(after)) = (name, call) {
                let written = rest[..rest.len() - after.len()].chars().count();
                out.push_str(&format!("{name:<written$}"));
                rest = after;
                continue;
            }
            word
        } else {
            c.len_utf8()
        };
        out.push_str(&rest[..length]);
        rest = &rest[length..];
    }
    out
}

/// A rule compiled against the panel's inputs, or why not (Kapı 1's words).
pub fn compile(source: &str, inputs: &[(String, FieldType)]) -> Result<PanelFormula, String> {
    PanelFormula::read(source, inputs, None, |name| {
        format!("“@{name}” panel kuralında yok: kural yalnız panelin girdilerini okur.")
    })
}

/// Whether `expr` holds for the panel's values: `value` gives an input's value by its id as the formula reads it
/// (module doc); none is empty.
pub fn holds(expr: &PanelFormula, value: impl Fn(&str) -> Option<String>) -> bool {
    expr.evaluate(value).is_true()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn inputs() -> Vec<(String, FieldType)> {
        inputs_of(&[
            json!({ "type": "select", "id": "tur" }),
            json!({ "type": "numberField", "id": "adet" }),
            json!({ "type": "checkbox", "id": "tamam" }),
            json!({ "type": "multiSelect", "id": "bilgiler" }),
            json!({ "type": "dateField", "id": "gun" }),
            json!({ "type": "text", "text": "yazı" }),
            json!({ "type": "button", "id": "ara" }),
        ])
    }

    /// A rule reads the panel's values by id, typed as its inputs: a number compared as a number, a check as yes or
    /// no, a multiple choice's values as text, a date as ISO; empty does not hold.
    #[test]
    fn a_rule_reads_the_panels_values_by_their_ids_and_types() {
        let inputs = inputs();
        assert_eq!(inputs.len(), 5, "inputs only: no text, no button");
        let values = |id: &str| match id {
            "tur" => Some("Okul".to_owned()),
            "adet" => Some("12".to_owned()),
            "tamam" => Some("true".to_owned()),
            "bilgiler" => Some("alan, tarih".to_owned()),
            "gun" => Some("2026-11-15".to_owned()),
            _ => None,
        };
        for (rule, want) in [
            ("tur = 'Okul'", true),
            ("adet > 9", true),
            ("adet > 100", false),
            ("tamam", true),
            ("içerir(bilgiler, 'tarih')", true),
            ("gun >= '2026-11-01'", true),
            ("tur = 'Lise' or tamam and adet < 20", true),
            ("Adet > 9 ve değil boş(gun)", true),
        ] {
            let expr = compile(rule, &inputs).unwrap_or_else(|e| panic!("{rule}: {e}"));
            assert_eq!(holds(&expr, values), want, "{rule}");
        }
        let unchecked = compile("tamam", &inputs).unwrap();
        assert!(!holds(&unchecked, |_| Some("false".to_owned())));
        let empty = compile("adet > 0", &inputs).unwrap();
        assert!(!holds(&empty, |_| None), "an empty value does not hold");
    }

    /// `bugün()` and `şimdi()` become the moment's `@` values, whatever their spelling; a text, a bracketed name, a
    /// longer word and a word without the call stay, and an error's place does not move.
    #[test]
    fn the_moments_calls_are_its_at_values() {
        for (source, want) in [
            ("bugün()", "@tarih "),
            ("gun < BUGÜN( ) ve x", "gun < @tarih   ve x"),
            ("şimdi() || now()", "@simdi  || @simdi"),
            ("'bugün()' || today()", "'bugün()' || @tarih "),
            ("\"şimdi()\" || [bugün()]", "\"şimdi()\" || [bugün()]"),
            (
                "bugün + yarınbugün() + @bugün",
                "bugün + yarınbugün() + @bugün",
            ),
            (
                "'it''s bugün()' || 'açık bugün()",
                "'it''s bugün()' || 'açık bugün()",
            ),
        ] {
            assert_eq!(moment_calls(source), want, "{source}");
        }
    }

    /// Kapı 1's words: a name that is not an input's id (with the inputs and the bracket hint), an `@` value, an
    /// expression that does not compile.
    #[test]
    fn a_rule_that_names_no_input_or_does_not_compile_is_said() {
        let inputs = inputs();
        let e = compile("mahalle = 'Merkez'", &inputs).unwrap_err();
        assert!(
            e.starts_with("“mahalle” paneldeki bir girdinin kimliği değil; girdiler: tur, adet, tamam, bilgiler, gun"),
            "{e}"
        );
        assert!(
            compile("@proje = 'x'", &inputs)
                .unwrap_err()
                .contains("@proje")
        );
        assert!(
            compile("gun < bugün()", &inputs)
                .unwrap_err()
                .contains("@tarih"),
            "a rule reads the inputs only"
        );
        assert!(compile("tur = ", &inputs).is_err());
        assert!(
            compile("[en-sik] = 'x'", &[("en-sik".to_owned(), FieldType::Text)]).is_ok(),
            "a hyphened id in brackets"
        );
        assert_eq!(
            Rules::of(&json!({ "visibleWhen": " tamam ", "enabledWhen": "" })),
            Rules {
                visible_when: Some("tamam".into()),
                ..Rules::default()
            }
        );
    }
}
