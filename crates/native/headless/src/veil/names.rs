//! The fields a text of an agent's call names (veil.rs, docs/adr/0743 §1), read as a formula's words are read
//! (`kentos-formula`) but never given up on: a text the language refuses (an operator or a function it does not have,
//! an unclosed quote, a stray character) still names its fields. Compiling the text would name none there, and the
//! field would pass.

use std::collections::BTreeSet;

use kentos_formula::text::{fold_turkish, is_space, trim};

/// The words that are the language's own, folded: no field unless in brackets.
const KEYWORDS: [&str; 12] = [
    "VE", "AND", "VEYA", "OR", "DEGIL", "NOT", "DOGRU", "TRUE", "YANLIS", "FALSE", "BOS", "NULL",
];

/// The fields `text` names as an expression, and as a template: each `{…}` is read on its own too, since a quote mark
/// in the plain text before it (`Ali'nin {Ada}`) would hide it.
pub(super) fn named(text: &str) -> BTreeSet<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = BTreeSet::new();
    read(&chars, 0, false, &mut out);
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '{' {
            i += 1;
        } else if chars.get(i + 1) == Some(&'{') {
            i += 2;
        } else {
            i = read(&chars, i + 1, true, &mut out);
        }
    }
    out
}

/// The length of the name at `i`: letters, digits and `_`, not starting with a digit; 0 when none is there.
fn word(chars: &[char], i: usize) -> usize {
    chars[i.min(chars.len())..]
        .iter()
        .enumerate()
        .take_while(|(k, c)| **c == '_' || c.is_alphabetic() || (*k > 0 && c.is_numeric()))
        .count()
}

/// Reads from `i` to the end, or (`braced`) to the `}` that closes the expression: the fields into `out`; where it
/// stopped.
fn read(chars: &[char], mut i: usize, braced: bool, out: &mut BTreeSet<String>) -> usize {
    while let Some(&c) = chars.get(i) {
        let next = chars.get(i + 1).copied();
        if braced && c == '}' {
            return i + 1;
        }
        if c == '/' && next == Some('/') {
            i += chars[i..]
                .iter()
                .position(|c| *c == '\n')
                .unwrap_or(chars.len() - i);
        } else if c == '/' && next == Some('*') {
            i += 2;
            while i < chars.len() && !chars[i..].starts_with(&['*', '/']) {
                i += 1;
            }
            i += 2;
        } else if c == '\'' || c == '"' {
            // A doubled quote closes and opens again: the text goes on either way.
            i += 1;
            while chars.get(i).is_some_and(|d| *d != c) {
                i += 1;
            }
            i += 1;
        } else if c == '[' {
            let end = chars[i..]
                .iter()
                .position(|c| *c == ']')
                .map_or(chars.len(), |k| i + k);
            let name: String = chars[i + 1..end].iter().collect();
            out.insert(trim(&name).to_owned());
            i = end + 1;
        } else if c == '$' || c == '@' {
            // A variable, not a field.
            i += 1 + word(chars, i + 1);
        } else if c.is_ascii_digit() {
            i = number(chars, i);
        } else if let n @ 1.. = word(chars, i) {
            let name: String = chars[i..i + n].iter().collect();
            i += n;
            let after = chars[i..].iter().find(|c| !is_space(**c));
            if after != Some(&'(') && !KEYWORDS.contains(&fold_turkish(&name).as_str()) {
                out.insert(name);
            }
        } else {
            i += 1;
        }
    }
    i
}

/// Where the number at `i` ends: its digits and, only with digits after it, an exponent (`2e5`; the `e` is no field).
fn number(chars: &[char], mut i: usize) -> usize {
    let digits = |mut k: usize| {
        while chars.get(k).is_some_and(char::is_ascii_digit) {
            k += 1;
        }
        k
    };
    i = digits(i);
    if matches!(chars.get(i), Some('e' | 'E')) {
        let from = i + 1 + usize::from(matches!(chars.get(i + 1), Some('+' | '-')));
        let end = digits(from);
        if end > from {
            return end;
        }
    }
    i
}

#[cfg(test)]
mod tests {
    use super::named;

    fn list(text: &str) -> Vec<String> {
        named(text).into_iter().collect()
    }

    #[test]
    fn a_text_the_language_refuses_still_names_its_fields() {
        assert_eq!(list("[Tapu No] gibi '12%'"), ["Tapu No", "gibi"]);
        assert_eq!(list("bilinmeyen(Malik) # TC"), ["Malik", "TC"]);
        assert_eq!(list("[Malik"), ["Malik"]);
        assert_eq!(list("Malik = 'açık"), ["Malik"]);
        assert_eq!(list("2e5 + 3Malik"), ["Malik"]);
        assert!(list("'Malik' || \"TC\" || 'a''Malik'").is_empty());
        assert!(list("$Malik + @TC + boş(1) // Malik").is_empty());
    }

    #[test]
    fn a_template_s_braces_are_read_whatever_stands_before_them() {
        // The text outside the braces is read as an expression too: naming a word more only refuses more.
        assert_eq!(list("Ali'nin {Malik}"), ["Ali", "Malik"]);
        assert_eq!(
            list("Ali'nin {'}' || [Tapu No]} ve {TC"),
            ["Ali", "TC", "Tapu No"]
        );
        assert!(!named("Ali'nin {{Malik}}").contains("Malik"));
    }
}
