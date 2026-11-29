//! Text in XML (plan/bakim.md BK-52, docs/adr/9401 §16). Every writer of XML escapes its text one way: `&`, `<`, `>`,
//! `"` and `'` as entities, so the same text is right in an element and in an attribute between either quote; a
//! character XML 1.0 does not have (a control character other than tab, line feed and carriage return; U+FFFE,
//! U+FFFF) is left out, since a reader refuses the whole file for it.
//!
//! Formats with a rule of their own keep it: GML counts what it leaves out and keeps a carriage return as `&#13;`,
//! the workbooks write their own codes for control characters, PDF/A's metadata keeps a space for one.
#![forbid(unsafe_code)]

/// Whether XML 1.0 has the character (§2.2, `Char`): tab, line feed, carriage return, U+0020 to U+D7FF, U+E000 to
/// U+FFFD and U+10000 up.
pub fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..)
}

/// `text` as an element's text or an attribute's value, onto `out`.
pub fn escape_into(text: &str, out: &mut String) {
    out.reserve(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if is_xml_char(c) => out.push(c),
            _ => {}
        }
    }
}

/// `text` as an element's text or an attribute's value.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    escape_into(text, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_five_are_entities_and_text_is_kept() {
        assert_eq!(
            escape(r#"a & b < c > "d" 'e'"#),
            "a &amp; b &lt; c &gt; &quot;d&quot; &apos;e&apos;"
        );
        assert_eq!(escape("Ağaç · Şişli · 𝔸"), "Ağaç · Şişli · 𝔸");
        assert_eq!(escape("&amp;"), "&amp;amp;");
    }

    /// What XML 1.0 does not have is left out; tab, line feed and carriage return stay.
    #[test]
    fn what_xml_has_not_is_left_out() {
        assert_eq!(escape("a\u{0}b\u{1}c\u{1f}d\u{7f}e"), "abcd\u{7f}e");
        assert_eq!(escape("a\tb\nc\rd"), "a\tb\nc\rd");
        assert_eq!(escape("x\u{fffe}y\u{ffff}z"), "xyz");
        let mut out = String::from("<t>");
        escape_into("1 < 2", &mut out);
        assert_eq!(out, "<t>1 &lt; 2");
    }
}
