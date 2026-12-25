//! The small formulas a drawing holds: a dynamic block's worked-out parameters (`@Genişlik / 2`), the values a
//! sheet's texts are filled with (`[% @ada %]`) and an extension panel's conditions (`adet > 0`). One value at a time,
//! over names the caller answers; no object, layer or geometry is read.
//!
//! - Names: `@ad` is a variable, a bare word or `[iki söz]` a field. Text: `'…'` or `"…"` (a doubled quote inside is
//!   one quote).
//! - Words: ve/and, veya/or, değil/not, doğru/true, yanlış/false, boş/null. Operators: `= != <> < <= > >= + - * / % ^`
//!   and `||` (joins text). Functions: [`functions`].
//! - A value is text, a number, true or false, or empty; arithmetic reads numbers out of text, and an operation on an
//!   empty value or a division by zero is empty.
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

mod functions;
pub mod number;
mod parser;
pub mod text;
mod token;
mod value;

pub use parser::{MAX_DEPTH, MAX_OPERATIONS};
pub use token::variables_replaced;
pub use value::{Value, compare_text, number_text};

use parser::{Node, Parser};

/// Why a formula does not read, and the 1-based place (in UTF-16 code units) it is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulaError {
    pub message: String,
    pub at: usize,
}

impl FormulaError {
    pub(crate) fn new(message: impl Into<String>, at: usize) -> FormulaError {
        FormulaError {
            message: message.into(),
            at,
        }
    }

    /// “12. karakterde: …”, as a dialog says it.
    pub fn text(&self) -> String {
        if self.at > 1 {
            format!("{}. karakterde: {}", self.at, self.message)
        } else {
            self.message.clone()
        }
    }
}

/// A name a formula reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Name<'a> {
    /// A bare word or a name in brackets.
    Field(&'a str),
    /// `@ad`, without its `@`.
    Variable(&'a str),
}

/// A formula read once, worked out any number of times.
#[derive(Clone, Debug)]
pub struct Formula {
    root: Node,
    /// The fields it reads, in the order they first appear.
    pub fields: Vec<String>,
    /// The variables it reads (without `@`), in the order they first appear.
    pub variables: Vec<String>,
}

/// Reads `source`.
pub fn compile(source: &str) -> Result<Formula, FormulaError> {
    let mut parser = Parser::new(token::tokenize(source)?);
    let root = parser.parse()?;
    Ok(Formula {
        root,
        fields: parser.fields,
        variables: parser.variables,
    })
}

impl Formula {
    /// Its value with the names' values from `read`.
    pub fn evaluate(&self, read: &dyn Fn(Name<'_>) -> Value) -> Value {
        parser::evaluate(&self.root, &self.fields, &self.variables, read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(source: &str) -> Value {
        compile(source).expect(source).evaluate(&|name| match name {
            Name::Variable("Genişlik") => Value::Num(3.0),
            Name::Field("ad") => Value::text("Çınar"),
            Name::Field("en sık") => Value::text("4.5"),
            _ => Value::Null,
        })
    }

    #[test]
    fn numbers_and_precedence() {
        for (source, want) in [
            ("1 + 2 * 3", 7.0),
            ("(1 + 2) * 3", 9.0),
            ("2 ^ 3 ^ 2", 512.0),
            ("-2 ^ 2", -4.0),
            ("@Genişlik * 2 + 0.1", 6.1),
            ("[en sık] / 1.5", 3.0),
            ("7 % 4", 3.0),
            ("yuvarla(2.345, 2)", 2.35),
            ("round(-2.5)", -3.0),
            ("abs(@Genişlik - 5)", 2.0),
            ("en_çok(1, 4, 2) - min(3, 2)", 2.0),
            ("eğer(@Genişlik > 2, 1, 0)", 1.0),
            ("kök(16) + tavan(0.2) + taban(1.9)", 6.0),
        ] {
            assert_eq!(value(source), Value::Num(want), "{source}");
        }
        assert_eq!(value("1 / 0"), Value::Null);
        assert_eq!(value("yok + 1"), Value::Null);
    }

    #[test]
    fn text_and_conditions() {
        // `+` and `||` read left to right at one level, and `+` joins what is not two numbers.
        assert_eq!(value("ad || ' ' || 0.1 + 0.2"), Value::text("Çınar 0.10.2"));
        assert_eq!(value("ad || ' ' || (0.1 + 0.2)"), Value::text("Çınar 0.3"));
        assert_eq!(value("doldur(7, 3)"), Value::text("007"));
        assert_eq!(value("içerir(ad, 'cin')"), Value::Bool(true));
        assert_eq!(value("ad > 'Cam' ve ad < 'Dut'"), Value::Bool(true));
        assert_eq!(value("boş(yok) ve değil boş(ad)"), Value::Bool(true));
        assert_eq!(value("yok = boş veya yanlış"), Value::Bool(true));
        assert_eq!(value("'12.0' = 12"), Value::Bool(true));
        assert_eq!(value("'it''s'"), Value::text("it's"));
    }

    #[test]
    fn what_does_not_read_says_where() {
        let at = |s: &str| compile(s).expect_err(s).at;
        assert_eq!(at("1 +"), 4);
        assert_eq!(at("(1"), 3);
        assert_eq!(at("1 2"), 3);
        assert_eq!(at("'a"), 1);
        assert_eq!(at("bilinmez(1)"), 1);
        assert_eq!(at("abs(1, 2)"), 1);
        assert_eq!(at(""), 1);
        let deep = format!("{}1{}", "(".repeat(500), ")".repeat(500));
        assert!(compile(&deep).is_err());
        assert!(compile(&vec!["1"; 3000].join("+")).is_err());
    }

    #[test]
    fn names_are_listed_and_replaced() {
        let f = compile("@Ara + ad + @Ara + [en sık] + '@Metin'").expect("reads");
        assert_eq!(f.variables, ["Ara"]);
        assert_eq!(f.fields, ["ad", "en sık"]);
        let swapped = variables_replaced("@Ara2 + '@Ara' + @Ara", &|name| {
            (name == "Ara").then(|| "(@Ara*2)".to_owned())
        });
        assert_eq!(swapped.as_deref(), Ok("@Ara2 + '@Ara' + (@Ara*2)"));
    }
}
