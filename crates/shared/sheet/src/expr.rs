//! Data-bound values (design §7) through KentOS's small formulas (`kentos-formula`): no language of its own. A
//! `@name` is answered, in this order, by the sheet's variables, the project's and the built-in ones.
//! Bare names are the object's own fields (a table's row); `$alan` and `$uzunluk`, which a table of a
//! layer's objects reads, are fields of their own.
//!
//! A value that is not there is never written as empty text: `[% @ada %]`
//! without a value is `‹ada?›` on the paper, and the preflight says so.

use std::borrow::Cow;

use kentos_formula::{FormulaError, Name, Value, compile};

use crate::model::{VarValue, Variable};

/// The object's measures as an expression writes them.
pub const AREA: &str = "$alan";
pub const LENGTH: &str = "$uzunluk";

/// A name as it is looked up: Turkish letters folded, case ignored (`@Ölçek` is `@olcek`).
pub fn fold(name: &str) -> String {
    kentos_formula::text::fold_turkish(name)
}

/// What answers the names of an expression.
#[derive(Clone, Debug, Default)]
pub struct Scope {
    /// Names that come first (a grid label's `@deger`, `@eksen`), folded, without `@`.
    pub extra: Vec<(String, VarValue)>,
    /// The object's fields (bare names, exact), a table's row's; its measures among them ([`AREA`], [`LENGTH`]).
    pub fields: Vec<(String, VarValue)>,
    pub sheet: Vec<Variable>,
    pub project: Vec<Variable>,
    /// Built-in values (`proje_adi`, `sayfa` …), folded, without `@`.
    pub builtins: Vec<(String, VarValue)>,
}

impl Scope {
    /// The value of `@name` (folded lookup), or of a bare field name (exact).
    pub fn lookup(&self, field: &str) -> Option<&VarValue> {
        if let Some(name) = field.strip_prefix('@') {
            return self.named(name);
        }
        self.fields.iter().find(|(n, _)| n == field).map(|(_, v)| v)
    }

    /// The value of `@name`, its name given without `@`.
    fn named(&self, name: &str) -> Option<&VarValue> {
        let f = fold(name);
        if let Some((_, v)) = self.extra.iter().find(|(n, _)| *n == f) {
            return Some(v);
        }
        // A question left unanswered gives way (docs/adr/8037): a sheet's empty `@ada` reads the book's or the
        // drawing's, and an empty variable a built-in value of its name; with none it stays unanswered.
        let mut unanswered = None;
        for vars in [&self.sheet, &self.project] {
            for v in vars.iter().filter(|v| fold(&v.name) == f) {
                if !v.value.is_null() {
                    return Some(&v.value);
                }
                unanswered.get_or_insert(&v.value);
            }
        }
        match self.builtins.iter().find(|(n, _)| *n == f).map(|(_, v)| v) {
            Some(b) if !b.is_null() => Some(b),
            b => unanswered.or(b),
        }
    }

    /// Adds a built-in value (name without `@`).
    pub fn builtin(&mut self, name: &str, value: VarValue) {
        self.builtins.push((fold(name), value));
    }
}

/// The result of one expression.
#[derive(Clone, Debug, PartialEq)]
pub enum Eval {
    Value(VarValue),
    /// A name with no value: written `‹name?›` (angle quotes every drawing face has, design §7).
    Missing(String),
    /// It does not compile.
    Error(String),
    /// It gave nothing (empty).
    Null,
}

/// `$alan` and `$uzunluk` outside quotes and brackets as the fields `[$alan]` and `[$uzunluk]`.
fn measures_as_fields(source: &str) -> Cow<'_, str> {
    if !source.contains('$') {
        return Cow::Borrowed(source);
    }
    let mut out = String::with_capacity(source.len() + 4);
    // What closes the text or the brackets the reading is inside of (a doubled quote closes and opens again).
    let mut inside: Option<char> = None;
    let mut rest = source;
    while let Some(c) = rest.chars().next() {
        if inside.is_none() && c == '$' {
            let end = rest[1..]
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .map_or(rest.len(), |i| i + 1);
            let word = &rest[..end];
            match [AREA, LENGTH].iter().find(|m| fold(m) == fold(word)) {
                Some(m) => out.extend(["[", m, "]"]),
                None => out.push_str(word),
            }
            rest = &rest[end..];
            continue;
        }
        inside = match inside {
            Some(close) => (c != close).then_some(close),
            None if c == '[' => Some(']'),
            None => matches!(c, '\'' | '"').then_some(c),
        };
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    Cow::Owned(out)
}

fn formula(source: &str) -> Result<kentos_formula::Formula, FormulaError> {
    compile(&measures_as_fields(source))
}

fn to_value(v: Option<&VarValue>) -> Value {
    match v {
        Some(VarValue::Number(x)) => Value::Num(*x),
        Some(VarValue::Bool(b)) => Value::Bool(*b),
        Some(VarValue::Text(t)) => Value::text(t.as_str()),
        Some(VarValue::Null) | None => Value::Null,
    }
}

/// The value of an expression: a number, text or true/false.
pub fn evaluate(source: &str, scope: &Scope) -> Eval {
    let formula = match formula(source) {
        Ok(f) => f,
        Err(e) => return Eval::Error(e.text()),
    };
    let missing = |v: Option<&VarValue>| v.is_none_or(VarValue::is_null);
    // An object without an area (a line) has none to miss.
    let field = formula
        .fields
        .iter()
        .find(|f| !f.starts_with('$') && missing(scope.lookup(f)));
    let variable = formula.variables.iter().find(|n| missing(scope.named(n)));
    if let Some(name) = field.or(variable) {
        return Eval::Missing(name.trim_start_matches('@').to_owned());
    }
    let value = formula.evaluate(&|name| {
        to_value(match name {
            Name::Field(f) => scope.lookup(f),
            Name::Variable(n) => scope.named(n),
        })
    });
    match value {
        Value::Null => Eval::Null,
        Value::Num(x) => Eval::Value(VarValue::Number(x)),
        Value::Bool(b) => Eval::Value(VarValue::Bool(b)),
        Value::Text(t) => Eval::Value(VarValue::Text(t)),
    }
}

/// The value of an expression as text (numbers to 12 significant digits, true/false as “doğru”/“yanlış”).
pub fn evaluate_text(source: &str, scope: &Scope) -> Eval {
    match evaluate(source, scope) {
        Eval::Value(v) => Eval::Value(VarValue::Text(value_text(&v))),
        other => other,
    }
}

/// Whether an expression compiles; the error's text otherwise.
pub fn check(source: &str) -> Result<(), String> {
    formula(source).map(|_| ()).map_err(|e| e.text())
}

/// A `[% … %]` part that could not be written.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub expression: String,
    pub eval: Eval,
}

/// Text with its `[% … %]` parts written, and what could not be.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rendered {
    pub text: String,
    pub problems: Vec<Problem>,
}

/// The mark a value that is not there leaves on the paper.
pub fn missing_mark(name: &str) -> String {
    format!("‹{name}?›")
}

/// Writes `content`'s `[% … %]` parts with `scope`.
pub fn render(content: &str, scope: &Scope) -> Rendered {
    let mut out = Rendered::default();
    let mut rest = content;
    while let Some(start) = rest.find("[%") {
        out.text.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("%]") else {
            out.problems.push(Problem {
                expression: after.to_owned(),
                eval: Eval::Error("“%]” eksik: ifade kapanmamış.".to_owned()),
            });
            out.text.push_str(&rest[start..]);
            return out;
        };
        let expr = after[..end].trim();
        match evaluate_text(expr, scope) {
            Eval::Value(VarValue::Text(t)) => out.text.push_str(&t),
            Eval::Value(v) => out.text.push_str(&value_text(&v)),
            e => {
                let name = match &e {
                    Eval::Missing(n) => n.clone(),
                    Eval::Error(_) => "ifade".to_owned(),
                    _ => "değer".to_owned(),
                };
                out.text.push_str(&missing_mark(&name));
                out.problems.push(Problem {
                    expression: expr.to_owned(),
                    eval: e,
                });
            }
        }
        rest = &after[end + 2..];
    }
    out.text.push_str(rest);
    out
}

/// A value as text, the formulas' way.
pub fn value_text(v: &VarValue) -> String {
    to_value(Some(v)).to_text()
}

/// Whether a text has `[% … %]` parts.
pub fn has_parts(content: &str) -> bool {
    content.contains("[%")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::VarKind;

    fn scope() -> Scope {
        let mut s = Scope::default();
        s.sheet.push(Variable {
            name: "ada".into(),
            label: "Ada".into(),
            kind: VarKind::Text,
            value: VarValue::Text("101".into()),
        });
        s.sheet.push(Variable {
            name: "parsel".into(),
            label: "Parsel".into(),
            kind: VarKind::Text,
            value: VarValue::Null,
        });
        s.builtin("sayfa", VarValue::Number(2.0));
        s.builtin("olcek", VarValue::Text("1/1000".into()));
        s.fields
            .push(("Nitelik".into(), VarValue::Text("Arsa".into())));
        s
    }

    #[test]
    fn a_row_s_measures_are_fields_outside_quotes() {
        assert_eq!(
            measures_as_fields("$alan || '$alan' || [a$alan] || $Uzunluk || $alanlar"),
            "[$alan] || '$alan' || [a$alan] || [$uzunluk] || $alanlar"
        );
        let mut s = scope();
        s.fields.push((AREA.into(), VarValue::Number(612.48)));
        s.fields.push((LENGTH.into(), VarValue::Null));
        assert_eq!(
            evaluate("yuvarla($alan, 1)", &s),
            Eval::Value(VarValue::Number(612.5))
        );
        assert_eq!(evaluate("$uzunluk", &s), Eval::Null, "nothing to miss");
        assert!(check("$baska").is_err());
    }

    #[test]
    fn values_come_from_the_scopes_in_order() {
        let s = scope();
        assert_eq!(
            evaluate("@sayfa + 1", &s),
            Eval::Value(VarValue::Number(3.0))
        );
        assert_eq!(
            evaluate("@Sayfa * 2", &s),
            Eval::Value(VarValue::Number(4.0))
        );
        assert_eq!(
            evaluate("@ölçek", &s),
            Eval::Value(VarValue::Text("1/1000".into()))
        );
        assert_eq!(
            evaluate("@atlas_mahalle", &s),
            Eval::Missing("atlas_mahalle".into()),
            "an older book's atlas is not read"
        );
        assert_eq!(
            evaluate("Nitelik = 'Arsa'", &s),
            Eval::Value(VarValue::Bool(true))
        );
        assert_eq!(evaluate("@parsel", &s), Eval::Missing("parsel".into()));
        assert_eq!(evaluate("@yok", &s), Eval::Missing("yok".into()));
        // An unanswered sheet question gives way to the drawing's value, and to a built-in value of its name.
        let mut s = s;
        s.project.push(Variable {
            name: "parsel".into(),
            label: "Parsel".into(),
            kind: VarKind::Text,
            value: VarValue::Text("12".into()),
        });
        assert_eq!(
            evaluate("@parsel", &s),
            Eval::Value(VarValue::Text("12".into()))
        );
        s.sheet.push(Variable {
            name: "olcek".into(),
            label: "Ölçek".into(),
            kind: VarKind::Text,
            value: VarValue::Null,
        });
        assert_eq!(
            evaluate("@olcek", &s),
            Eval::Value(VarValue::Text("1/1000".into()))
        );
        assert!(matches!(evaluate("1 +", &s), Eval::Error(_)));
        assert_eq!(evaluate("[@yok] || 'a'", &s), Eval::Missing("yok".into()));
    }

    #[test]
    fn text_parts_are_written_and_gaps_marked() {
        let s = scope();
        let r = render(
            "Ada [% @ada %], parsel [% @parsel %], sayfa [% @sayfa %]",
            &s,
        );
        assert_eq!(r.text, "Ada 101, parsel ‹parsel?›, sayfa 2");
        assert_eq!(r.problems.len(), 1);
        assert_eq!(render("düz", &s).text, "düz");
        let open = render("a [% @ada", &s);
        assert_eq!(open.text, "a [% @ada");
        assert_eq!(open.problems.len(), 1);
        assert_eq!(render("[% 1/3 %]", &s).text, "0.333333333333");
    }
}
