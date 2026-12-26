//! Where each of Özellikler's rows stands (docs/adr/9509): the general properties first in their usual order, then the
//! object's own values under the headings they are looked for (Metin, Desen, Geometri, Çeşitli…), a value that is only
//! read among those that change. The rows are the panel's as they were worked out; a note keeps its row.

use super::rows::{Row, Section};

/// The general properties' order; what else a kind has among them follows.
const GENERAL: [&str; 6] = [
    "Renk",
    "Katman",
    "Çizgi tipi",
    "Çizgi tipi ölçeği",
    "Çizgi kalınlığı",
    "Saydamlık",
];

/// The row that says what the object is: the list over the grid says it with its count.
pub(super) const KIND: &str = "Nesne türü";

/// Sections that explain rather than hold values: closed until their head is pressed.
pub(crate) const FOLDED: [&str; 2] = ["modelAppearance", "valueOrigin"];

/// A heading the rows of an object's own values go under: its section's id, its name and what it takes; the one
/// that takes the rest shows the rows it names first.
struct Heading {
    id: &'static str,
    title: &'static str,
    rows: &'static [&'static str],
}

const fn heading(id: &'static str, title: &'static str, rows: &'static [&'static str]) -> Heading {
    Heading { id, title, rows }
}

/// The rows every annotation has of its scale and its style.
const STYLED: [&str; 12] = [
    "Ölçü türü",
    "İlişki",
    "Ölçü stili",
    "Kılavuz stili",
    "Stilden ayrılan",
    "Ölçekli",
    "Kendi ölçeği",
    "Diğer ölçekler",
    "Ayrı değerler",
    "Kot",
    "Kat",
    "Fark",
];

/// The headings of a kind, in the order they are shown; `true` beside the one that takes what no other names.
fn headings(kind: &str) -> &'static [(Heading, bool)] {
    match kind {
        "text" => {
            const TEXT: [(Heading, bool); 3] = [
                (
                    heading(
                        "geometry",
                        "Metin",
                        &[
                            "Metin",
                            "Düzenleyicide",
                            "Yazı stili",
                            "Ölçekli",
                            "Hiza",
                            "Yükseklik",
                            "Açı",
                        ],
                    ),
                    true,
                ),
                (
                    heading("place", "Geometri", &["Konum X", "Konum Y", "Z", "Eğri"]),
                    false,
                ),
                (
                    heading("misc", "Çeşitli", &["Kaynak eğri", "Bağlı nesne"]),
                    false,
                ),
            ];
            &TEXT
        }
        "hatch" => {
            const HATCH: [(Heading, bool); 2] = [
                (heading("geometry", "Desen", &[]), true),
                (heading("place", "Geometri", &["Z", "Alan"]), false),
            ];
            &HATCH
        }
        "dimension" => {
            const DIMENSION: [(Heading, bool); 7] = [
                (heading("misc", "Çeşitli", &STYLED), false),
                (heading("geometry", "Çizgiler ve oklar", &[]), true),
                (
                    heading(
                        "text",
                        "Metin",
                        &[
                            "Yazı yüksekliği",
                            "Yazı",
                            "Zemin",
                            "Yazı durumu",
                            "Değerin yeri",
                            "Gerçek ölçü",
                            "Ölçülen uzunluk",
                            "Ölçülen yarıçap",
                            "Ölçülen çap",
                            "Ölçülen açı",
                            "Ölçülen semt",
                            "Ölçülen eğim",
                            "Ölçülen X",
                            "Ölçülen Y",
                        ],
                    ),
                    false,
                ),
                (heading("fit", "Sığdırma", &["Sığdırma"]), false),
                (
                    heading(
                        "units",
                        "Birincil birimler",
                        &["Yuvarlama", "Sıfırlar", "Ondalık işareti", "Açı basamağı"],
                    ),
                    false,
                ),
                (
                    heading("altUnits", "Alternatif birimler", &["Alternatif birim"]),
                    false,
                ),
                (
                    heading(
                        "tolerance",
                        "Toleranslar",
                        &["Tolerans", "Üst sapma", "Alt sapma"],
                    ),
                    false,
                ),
            ];
            &DIMENSION
        }
        "leader" => {
            const LEADER: [(Heading, bool); 3] = [
                (heading("misc", "Çeşitli", &STYLED), false),
                (heading("geometry", "Kılavuz çizgileri", &[]), true),
                (
                    heading(
                        "text",
                        "Metin",
                        &["Not", "Yükseklik", "Dönüş", "Yazı stili", "Zemin"],
                    ),
                    false,
                ),
            ];
            &LEADER
        }
        "table" => {
            const TABLE: [(Heading, bool); 2] = [
                (heading("geometry", "Tablo", &[]), true),
                (
                    heading("place", "Geometri", &["Konum X", "Konum Y", "Z"]),
                    false,
                ),
            ];
            &TABLE
        }
        "insert" => {
            const INSERT: [(Heading, bool); 2] = [
                (heading("geometry", "Geometri", &[]), true),
                (
                    heading("misc", "Çeşitli", &["Blok", "Dönüş", "Aynalı", "Kat"]),
                    false,
                ),
            ];
            &INSERT
        }
        "image" => {
            const IMAGE: [(Heading, bool); 2] = [
                (heading("geometry", "Geometri", &[]), true),
                (
                    heading("misc", "Çeşitli", &["Kaynak", "Kırpma", "Aynalı"]),
                    false,
                ),
            ];
            &IMAGE
        }
        "line" | "arc" | "polyline" | "spline" | "nurbs" => {
            const PATH: [(Heading, bool); 2] = [
                (heading("geometry", "Geometri", &[]), true),
                (
                    heading("misc", "Çeşitli", &["Kapalı", "Ağırlıklı", "Mahal ayırıcı"]),
                    false,
                ),
            ];
            &PATH
        }
        _ => &[],
    }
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

/// Genel: what every object has, in the order it is looked for; its Z goes to `z`, the geometry's.
fn general(rows: Vec<Row>, z: &mut Vec<Row>) -> Vec<Row> {
    let (elevation, mut own): (Vec<_>, Vec<_>) = groups(rows)
        .into_iter()
        .filter(|g| g[0].label != KIND)
        .partition(|g| g[0].label == "Z");
    z.extend(elevation.into_iter().flatten());
    own.sort_by_key(|g| {
        GENERAL
            .iter()
            .position(|name| g[0].label == *name)
            .unwrap_or(GENERAL.len())
    });
    own.into_iter().flatten().collect()
}

/// A section's rows under the headings of `kind`, an empty one left out.
fn split(rows: Vec<Row>, headings: &'static [(Heading, bool)]) -> Vec<Section> {
    let mut parts: Vec<Vec<Vec<Row>>> = headings.iter().map(|_| Vec::new()).collect();
    let rest = headings.iter().position(|(_, rest)| *rest).unwrap_or(0);
    for group in groups(rows) {
        let at = headings
            .iter()
            .position(|(h, _)| h.rows.contains(&group[0].label.as_ref()))
            .unwrap_or(rest);
        parts[at].push(group);
    }
    // The rows the one that takes the rest names come first, in that order.
    let first = headings.get(rest).map_or(&[][..], |(h, _)| h.rows);
    if let Some(part) = parts.get_mut(rest) {
        part.sort_by_key(|g| {
            first
                .iter()
                .position(|name| g[0].label == *name)
                .unwrap_or(first.len())
        });
    }
    headings
        .iter()
        .zip(parts)
        .filter(|(_, rows)| !rows.is_empty())
        .map(|((h, _), rows)| Section {
            id: h.id.into(),
            title: h.title.into(),
            rows: rows.into_iter().flatten().collect(),
        })
        .collect()
}

/// The panel's sections as they are shown; `kind` when one object is, whose own values have their headings.
pub(super) fn arrange(sections: Vec<Section>, kind: Option<&str>) -> Vec<Section> {
    let headings = kind.map_or(&[][..], headings);
    let mut out = Vec::new();
    let mut z = Vec::new();
    let mut last = Vec::new();
    for mut section in sections {
        if section.id == "general" {
            section.rows = general(section.rows, &mut z);
            if !section.rows.is_empty() {
                out.push(section);
            }
            // Several objects' shared Z: their only geometry.
            if !z.is_empty() {
                out.push(Section {
                    id: "geometry".into(),
                    title: "Geometri".into(),
                    rows: std::mem::take(&mut z),
                });
            }
        } else if section.id == "geometry" && !headings.is_empty() {
            out.extend(split(section.rows, headings));
        } else if FOLDED.contains(&section.id.as_ref()) {
            last.push(section);
        } else {
            out.push(section);
        }
    }
    out.extend(last);
    out
}

/// On a locked layer: the rows changed when it is not locked (`open`, the same object's sections worked out so) are
/// marked as held, without their editors.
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
