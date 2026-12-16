//! Where each of Öznitelikler's rows stands (docs/adr/9254): first what can be changed, in its sections; under it what
//! can only be read, in one part with a head of its own, Bilgiler. The rows are the panel's as they were worked out;
//! nothing is left out, and a note keeps its row.

use super::rows::{Row, Section};

/// The part of what can only be read: its head, and the id it is folded by.
pub(super) const FACTS: &str = "Bilgiler";
pub(super) const FACTS_ID: &str = "facts";

/// The panel's rows in their two parts.
#[derive(Default)]
pub(super) struct Arranged {
    /// What can be changed, in its sections.
    pub(super) change: Vec<Section>,
    /// What can only be read of those sections, right under the part's head.
    pub(super) facts: Vec<Row>,
    /// The sections that can only be read, under their own heads.
    pub(super) told: Vec<Section>,
}

impl Arranged {
    /// Whether there is anything under Bilgiler.
    pub(super) fn tells(&self) -> bool {
        !self.facts.is_empty() || !self.told.is_empty()
    }
}

/// A piece picked in a block: what the edits under it reach, so it stays over them.
const CONTEXT: &str = "picked-piece";

/// The sections kept whole where something in them changes: the order of their rows is the layer's, its form's or the
/// block's own; or they say how a thing stands and offer what to do about it.
fn kept_whole(id: &str) -> bool {
    matches!(
        id,
        "fields"
            | "attrs"
            | "sharedAttrs"
            | "blockAttrs"
            | "casework"
            | "dimension-set"
            | "elevation"
            | "module"
            | "section"
            | "topology"
    ) || id
        .strip_prefix("blockParams")
        .is_some_and(|group| !group.is_empty())
}

/// The sections whose rows need no head of their own under Bilgiler.
fn plain(id: &str) -> bool {
    matches!(id, "general" | "geometry" | "totals")
}

/// The sections of some of the objects selected (“Ölçüler (3)”): what can only be read of them keeps their name under
/// Bilgiler, for it is not said of the whole selection.
fn of_some(id: &str) -> bool {
    matches!(id, "dimensions" | "leaders" | "scales" | "texts")
}

/// A row changed here, now or once what holds it lets go.
pub(super) fn changes(row: &Row) -> bool {
    row.editor.is_some() || row.held
}

/// Each row with the notes under it; the notes over the first row, which speak of the whole section, on their own.
fn groups(rows: Vec<Row>) -> Vec<Vec<Row>> {
    let mut out: Vec<Vec<Row>> = Vec::new();
    for row in rows {
        match out.last_mut() {
            Some(group) if row.note => group.push(row),
            _ => out.push(vec![row]),
        }
    }
    out
}

/// Whether a group stays among what changes: it is changed here, says why it is not (its type's value), warns (what it
/// warns of is put right by the rows over it), or speaks of the whole section.
fn stays(group: &[Row]) -> bool {
    group[0].note || changes(&group[0]) || group[0].source.is_some() || group.iter().any(|r| r.warn)
}

/// The panel's sections in their two parts. With nothing to change (nothing selected, too many objects) there is one
/// part, as it is.
pub(super) fn arrange(sections: Vec<Section>) -> Arranged {
    let mut out = Arranged::default();
    if !sections.iter().any(|s| s.rows.iter().any(changes)) {
        out.change = sections;
        return out;
    }
    // What the object is comes before its measures, whichever section is first in the panel.
    let mut general = Vec::new();
    for section in sections {
        let changing = section.rows.iter().any(changes);
        if section.id == CONTEXT || (changing && kept_whole(&section.id)) {
            out.change.push(section);
            continue;
        }
        if !changing && !plain(&section.id) {
            out.told.push(section);
            continue;
        }
        let Section { id, title, rows } = section;
        let (mut kept, mut read) = (Vec::new(), Vec::new());
        for group in groups(rows) {
            if changing && stays(&group) {
                kept.extend(group);
            } else {
                read.extend(group);
            }
        }
        if id == "general" {
            general.append(&mut read);
        } else if !of_some(&id) {
            out.facts.append(&mut read);
        } else if !read.is_empty() {
            out.told.push(Section {
                // Folded on its own, not with its twin among what changes.
                id: format!("{id}:{FACTS_ID}").into(),
                title: title.clone(),
                rows: read,
            });
        }
        if !kept.is_empty() {
            out.change.push(Section {
                id,
                title,
                rows: kept,
            });
        }
    }
    general.append(&mut out.facts);
    out.facts = general;
    out
}

/// The measures read first of what is selected, the most looked for first.
const MAIN: [&str; 17] = [
    "Toplam alan",
    "Toplam uzunluk",
    "Alan",
    "Uzunluk",
    "Yay uzunluğu",
    "Çevre",
    "Ölçülen uzunluk",
    "Ölçülen yarıçap",
    "Ölçülen çap",
    "Ölçülen açı",
    "Ölçülen semt",
    "Ölçülen eğim",
    "Semt",
    "Açı",
    "Yarıçap",
    "Hacim",
    "Toplam yükseklik",
];

/// The one or two main measures of what is selected, said over the sections too: Bilgiler is under them, and an area
/// or a length is looked at without scrolling.
pub(super) fn main_measures(arranged: &Arranged) -> Vec<&Row> {
    MAIN.iter()
        .filter_map(|name| {
            arranged
                .facts
                .iter()
                .find(|r| r.label == *name && r.numeric && r.unit.is_some())
        })
        .take(2)
        .collect()
}

/// On a locked layer: the rows changed when it is not locked (`open`, the same object's sections worked out so) keep
/// their places among what changes, without their editors.
pub(super) fn hold(sections: &mut [Section], open: &[Section]) {
    for section in sections {
        let Some(open) = open.iter().find(|o| o.id == section.id) else {
            continue;
        };
        let mut met: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for row in section.rows.iter_mut().filter(|r| !r.note) {
            // Rows of one name (an area in two units) are told apart by their turn.
            let turn = met.entry(row.label.to_string()).or_default();
            let twin = open
                .rows
                .iter()
                .filter(|r| !r.note && r.label == row.label)
                .nth(*turn);
            *turn += 1;
            row.held |= row.editor.is_none() && twin.is_some_and(|r| r.editor.is_some());
        }
    }
}
