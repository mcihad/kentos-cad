//! A formula's tokens and the places they start at.

use crate::text::is_space;
use crate::{FormulaError, number};

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Tok {
    Num(f64),
    Str(String),
    /// `[iki söz]`.
    Field(String),
    /// `@ad`, without its `@`.
    At(String),
    Word(String),
    Op(&'static str),
    End,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Token {
    pub t: Tok,
    /// 1-based place of its first UTF-16 code unit, as a dialog counts characters.
    pub at: usize,
    /// Its first and last byte in the source.
    pub span: (usize, usize),
}

impl Token {
    /// How a message names it.
    pub fn describe(&self) -> String {
        match &self.t {
            Tok::End => "formülün sonu".into(),
            Tok::Num(v) => format!("“{}”", number::to_string(*v)),
            Tok::Str(v) | Tok::Field(v) | Tok::Word(v) => format!("“{v}”"),
            Tok::Op(v) => format!("“{v}”"),
            Tok::At(v) => format!("“@{v}”"),
        }
    }
}

const OPS: [&str; 18] = [
    "<=", ">=", "!=", "<>", "==", "||", "=", "<", ">", "+", "-", "*", "/", "%", "(", ")", ",", "^",
];

/// The length in bytes of the word at the start of `s`: letters, digits and `_`, no digit first.
fn word(s: &str) -> usize {
    s.char_indices()
        .find(|(i, c)| !(*c == '_' || c.is_alphabetic() || (*i > 0 && c.is_numeric())))
        .map_or(s.len(), |(i, _)| i)
}

/// The length of the number at the start of `s`: digits, a fraction and an exponent; 0 when none starts there.
fn number(s: &str) -> usize {
    let b = s.as_bytes();
    let digits = |mut i: usize| {
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        i
    };
    let mut end = digits(0);
    if b.get(end) == Some(&b'.') && b.get(end + 1).is_some_and(u8::is_ascii_digit) {
        end = digits(end + 1);
    }
    if end > 0 && matches!(b.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(b.get(end + 1), Some(b'+' | b'-')));
        if b.get(end + 1 + sign).is_some_and(u8::is_ascii_digit) {
            end = digits(end + 1 + sign);
        }
    }
    end
}

pub(crate) fn tokenize(source: &str) -> Result<Vec<Token>, FormulaError> {
    let mut out = Vec::new();
    let mut i = 0;
    // The place of byte `i` in UTF-16 units, kept as it goes.
    let mut at = 1;
    while let Some(c) = source[i..].chars().next() {
        let rest = &source[i..];
        let (t, len) = if is_space(c) {
            i += c.len_utf8();
            at += c.len_utf16();
            continue;
        } else if number(rest) > 0 {
            let n = number(rest);
            (Tok::Num(rest[..n].parse().unwrap_or(f64::NAN)), n)
        } else if c == '\'' || c == '"' {
            let mut inside = String::new();
            let mut chars = rest.char_indices().skip(1).peekable();
            let end = loop {
                let Some((k, d)) = chars.next() else {
                    return Err(FormulaError::new("Tırnak kapanmamış.", at));
                };
                if d == c && chars.next_if(|(_, n)| *n == c).is_none() {
                    break k + 1;
                }
                inside.push(d);
            };
            (Tok::Str(inside), end)
        } else if c == '[' {
            let Some(end) = rest.find(']') else {
                return Err(FormulaError::new(
                    "“]” bekleniyordu: alan adı kapanmamış.",
                    at,
                ));
            };
            let name = rest[1..end].trim();
            if name.is_empty() {
                return Err(FormulaError::new(
                    "Köşeli parantez içinde alan adı yok.",
                    at,
                ));
            }
            (Tok::Field(name.to_owned()), end + 1)
        } else if c == '@' && word(&rest[1..]) > 0 {
            let n = word(&rest[1..]);
            (Tok::At(rest[1..1 + n].to_owned()), 1 + n)
        } else if word(rest) > 0 {
            let n = word(rest);
            (Tok::Word(rest[..n].to_owned()), n)
        } else if let Some(op) = OPS.iter().find(|o| rest.starts_with(**o)) {
            (Tok::Op(op), op.len())
        } else {
            return Err(FormulaError::new(
                format!("Anlaşılmayan karakter: “{c}”."),
                at,
            ));
        };
        out.push(Token {
            t,
            at,
            span: (i, i + len),
        });
        at += rest[..len].encode_utf16().count();
        i += len;
    }
    out.push(Token {
        t: Tok::End,
        at,
        span: (i, i),
    });
    Ok(out)
}

/// `source` with the variables `with` answers for (their names without `@`) replaced by its text; what stands in
/// quotes and a longer name stay as they are.
pub fn variables_replaced(
    source: &str,
    with: &dyn Fn(&str) -> Option<String>,
) -> Result<String, FormulaError> {
    let mut out = String::with_capacity(source.len());
    let mut from = 0;
    for token in tokenize(source)? {
        if let Tok::At(name) = &token.t
            && let Some(text) = with(name)
        {
            out.push_str(&source[from..token.span.0]);
            out.push_str(&text);
            from = token.span.1;
        }
    }
    out.push_str(&source[from..]);
    Ok(out)
}
