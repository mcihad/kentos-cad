//! A block attribute's field (docs/adr/0317 §1): a text whose `{…}` parts are formulas over the insert's attributes
//! (`No: {NUMARA}`), with `{$y}` and `{$x}` its place (sağa, yukarı) in the project's drawing unit; `{{` and `}}` are
//! plain braces.

use kentos_commands::InsertEntity;
use kentos_formula::{Formula, Name, Value, compile, number_text};

#[derive(Clone, Debug)]
enum Piece {
    Text(String),
    Formula(Formula),
    East,
    North,
}

/// A field read once, filled for any number of inserts.
#[derive(Clone, Debug)]
pub(crate) struct Field(Vec<Piece>);

/// The byte of the brace closing the part that starts `s`; quotes and bracketed names may hold braces.
fn closing(s: &str) -> Option<usize> {
    let mut until = None;
    for (i, c) in s.char_indices() {
        match (until, c) {
            (Some(end), c) if c == end => until = None,
            (Some(_), _) => {}
            (None, '\'' | '"') => until = Some(c),
            (None, '[') => until = Some(']'),
            (None, '}') => return Some(i),
            (None, '{') => return None,
            _ => {}
        }
    }
    None
}

impl Field {
    /// Reads `text`; why not, with the place in it, as a dialog says it.
    pub(crate) fn read(text: &str) -> Result<Field, String> {
        let place = |byte: usize| text[..byte].encode_utf16().count() + 1;
        let mut pieces = Vec::new();
        let mut plain = String::new();
        let mut i = 0;
        while let Some(c) = text[i..].chars().next() {
            let rest = &text[i..];
            if rest.starts_with("{{") || rest.starts_with("}}") {
                plain.push(c);
                i += 2;
            } else if c == '}' {
                return Err(format!(
                    "{}. karakterde: “}}” tek başına; düz ayraç için }}}} yazın.",
                    place(i)
                ));
            } else if c == '{' {
                let inside = &rest[1..];
                let Some(end) = closing(inside) else {
                    return Err(format!(
                        "{}. karakterde: “{{” kapanmamış: formülü “}}” ile kapatın (düz ayraç için {{{{ yazın).",
                        place(i)
                    ));
                };
                let source = &inside[..end];
                if !plain.is_empty() {
                    pieces.push(Piece::Text(std::mem::take(&mut plain)));
                }
                pieces.push(match source.trim() {
                    "" => {
                        return Err(format!(
                            "{}. karakterde: “{{}}” boş: araya bir öznitelik adı yazın.",
                            place(i)
                        ));
                    }
                    "$y" => Piece::East,
                    "$x" => Piece::North,
                    _ => Piece::Formula(compile(source).map_err(|e| {
                        format!("{}. karakterde: {}", place(i + 1) + e.at - 1, e.message)
                    })?),
                });
                i += end + 2;
            } else {
                plain.push(c);
                i += c.len_utf8();
            }
        }
        if !plain.is_empty() {
            pieces.push(Piece::Text(plain));
        }
        Ok(Field(pieces))
    }

    /// Its text for `insert`; `per_metre`: the drawing units in a metre.
    pub(crate) fn fill(&self, insert: &InsertEntity, per_metre: f64) -> String {
        let value = |name: Name<'_>| match name {
            Name::Field(tag) => insert.base.attrs.get(tag).map_or(Value::Null, Value::text),
            Name::Variable(_) => Value::Null,
        };
        self.0
            .iter()
            .map(|piece| match piece {
                Piece::Text(t) => t.clone(),
                Piece::Formula(f) => f.evaluate(&value).to_text(),
                Piece::East => number_text(insert.p.x * per_metre),
                Piece::North => number_text(insert.p.y * per_metre),
            })
            .collect()
    }
}
