//! A hidden field's value where a free text holds it as words (docs/adr/0738, 0743, 8057 §103): every cut copy is cut
//! by this one rule, the agent's answer by its veil (`kentos_headless::Veil`), the file it has written by
//! `kentos_domain::Document::reading_copy_without`, and the server's cut copies (`snapshot::take`'s `Cut`: the
//! project's `.kcad`, the export job, the preview).

use std::collections::BTreeSet;

use kentos_contracts::Entity;

/// What stands where a hidden value was.
pub const HIDDEN: &str = "‹gizli›";

/// The fewest letters of a value a free text hides as words: a shorter one (`1`, `A`) would cut every count.
pub const LEAST_WORD: usize = 3;

/// The most words a value hidden in a free text has (`Ali Veli`, `12/3 parsel`).
pub const MOST_WORDS: usize = 4;

/// `text` with every value of `values` of [`LEAST_WORD`] letters and more it holds as whole words (up to
/// [`MOST_WORDS`] of them, with what stands between) written [`HIDDEN`], the longest first. A word is a run of letters
/// and digits: `Ali Yılmazlar` holds neither `Ali Yılmaz` nor `Yılmaz`.
pub fn hide_words(text: &str, values: &BTreeSet<String>) -> String {
    if values.is_empty() {
        return text.to_owned();
    }
    // The text in runs: a word (letters and digits) or what stands between two.
    let mut runs: Vec<(bool, &str)> = Vec::new();
    let mut start = 0;
    let mut word = None;
    for (i, c) in text.char_indices() {
        let is_word = c.is_alphanumeric();
        if word != Some(is_word) {
            if let Some(w) = word {
                runs.push((w, &text[start..i]));
            }
            start = i;
            word = Some(is_word);
        }
    }
    if let Some(w) = word {
        runs.push((w, &text[start..]));
    }
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < runs.len() {
        if !runs[i].0 {
            out.push_str(runs[i].1);
            i += 1;
            continue;
        }
        // The longest value starting at this word: one to MOST_WORDS words and what lies between them.
        let mut taken = None;
        let mut end = i;
        let mut words = 0;
        while end < runs.len() && words < MOST_WORDS {
            if runs[end].0 {
                words += 1;
                let phrase: String = runs[i..=end].iter().map(|r| r.1).collect();
                if phrase.chars().count() >= LEAST_WORD && values.contains(&phrase) {
                    taken = Some(end);
                }
            }
            end += 1;
        }
        match taken {
            Some(last) => {
                out.push_str(HIDDEN);
                i = last + 1;
            }
            None => {
                out.push_str(runs[i].1);
                i += 1;
            }
        }
    }
    out
}

/// `entity`'s own words (a text's, a table's cells: an alanlı yazı, a schedule's cell, a label written as text) with
/// every value of `values` they hold as whole words hidden ([`hide_words`]). A text whose words changed keeps no letter
/// formats or bound ranges, whose places its words no longer have. Whether it changed.
pub fn hide_in_entity(entity: &mut Entity, values: &BTreeSet<String>) -> bool {
    if values.is_empty() {
        return false;
    }
    match entity {
        Entity::Text(t) => {
            let words = hide_words(&t.text, values);
            if words == t.text {
                return false;
            }
            t.text = words;
            t.paragraph.runs.clear();
            t.paragraph.fields.clear();
            true
        }
        Entity::Table(t) => {
            let mut changed = false;
            for cell in t.cells.iter_mut().flatten() {
                let words = hide_words(cell, values);
                if words != *cell {
                    *cell = words;
                    changed = true;
                }
            }
            changed
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_hidden_where_it_stands_as_whole_words() {
        let values: BTreeSet<String> = ["Ali Yılmaz", "101", "A"].map(String::from).into();
        assert_eq!(hide_words("Malik: Ali Yılmaz", &values), "Malik: ‹gizli›");
        assert_eq!(
            hide_words("Ada 101, parsel 1010", &values),
            "Ada ‹gizli›, parsel 1010"
        );
        // Not a part of a word, not a value shorter than three letters.
        assert_eq!(
            hide_words("Ali Yılmazlar A blok", &values),
            "Ali Yılmazlar A blok"
        );
        assert_eq!(hide_words("Ali Yılmaz", &BTreeSet::new()), "Ali Yılmaz");
    }
}
