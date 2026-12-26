//! What two DXF files hold record by record: how much of one is in the other as it was. The measure of a save
//! (docs/adr/9510): `scripts/cad/kept.py` and the tests ask it of a file and of what a save made of it.
use std::collections::{BTreeMap, HashMap, HashSet};

use super::parts::{Body, File, Groups, Rec, entries};

/// A kind of thing in a file, and how many of them the source has, the other has, and the other has as they were.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub source: usize,
    pub other: usize,
    pub same: usize,
    /// Those of `same` that are there under another handle: a DWG's codec makes some of its records anew.
    pub renumbered: usize,
}

/// Every kind's row by its name: `ENTITIES LINE`, `LAYER`, `HEADER $LTSCALE`, `DICTIONARY ACAD_GROUP`.
pub type Rows = BTreeMap<String, Row>;

type Content = Vec<(i32, Vec<u8>)>;

fn content(text: &[u8]) -> Content {
    Groups::new(text)
        .map(|g| (g.code, g.value.trim_ascii().to_vec()))
        .collect()
}

/// A record without the handles only this file has, and a class without the count of its objects.
fn masked(text: &[u8], shared: &HashSet<u64>, class: bool) -> Content {
    let mut out = content(text);
    for (code, value) in &mut out {
        let names = matches!(*code, 5 | 105 | 320..=369 | 390..=399 | 480..=481);
        let handle = std::str::from_utf8(value)
            .ok()
            .and_then(|v| u64::from_str_radix(v, 16).ok());
        if (names && handle.is_some_and(|h| h != 0 && !shared.contains(&h)))
            || (class && *code == 91)
        {
            value.clear();
        }
    }
    out
}

fn things<'a>(file: &'a File<'a>) -> Vec<(String, u64, &'a [u8])> {
    let mut out = Vec::new();
    let mut put = |kind: String, r: &Rec<'a>| {
        out.push((kind, r.handle, r.text));
    };
    for s in &file.sections {
        match &s.body {
            Body::Tables(tables) => {
                for t in tables {
                    for r in &t.records {
                        put(t.name.to_uppercase(), r);
                    }
                }
            }
            Body::Blocks(blocks) => {
                for b in blocks {
                    put("BLOCKS BLOCK".to_owned(), &b.begin);
                    for r in b.items.iter().flat_map(|i| i.records()) {
                        put(format!("BLOCKS {}", r.kind), r);
                    }
                }
            }
            Body::Entities(items) => {
                for r in items.iter().flat_map(|i| i.records()) {
                    put(format!("ENTITIES {}", r.kind), r);
                }
            }
            Body::Objects(objects) => {
                for r in objects {
                    put(format!("OBJECTS {}", r.kind), r);
                }
            }
            Body::Header(_) | Body::Classes(_) | Body::Other => {}
        }
    }
    for v in file.header() {
        out.push((format!("HEADER {}", v.name), 0, v.text));
    }
    for c in file.classes() {
        let name = c.first(1).map_or("", |g| g.text());
        out.push((format!("CLASSES {name}"), 0, c.text));
    }
    if let Some(root) = file.root() {
        for (name, _) in entries(root) {
            let name = String::from_utf8_lossy(name).trim().to_owned();
            out.push((format!("DICTIONARY {name}"), 0, b""));
        }
    }
    for s in file
        .sections
        .iter()
        .filter(|s| matches!(s.body, Body::Other))
    {
        out.push((format!("SECTION {}", s.name), 0, s.text));
    }
    out
}

/// What of `source` is in `other`.
pub fn rows(source: &[u8], other: &[u8]) -> Result<Rows, String> {
    let (a, b) = (File::read(source)?, File::read(other)?);
    let mut rows = Rows::new();
    let (was, now) = (things(&a), things(&b));
    let handles = |of: &[(String, u64, &[u8])]| of.iter().map(|t| t.1).collect::<HashSet<u64>>();
    let shared: HashSet<u64> = handles(&was)
        .intersection(&handles(&now))
        .copied()
        .collect();
    let class = |kind: &str| kind.starts_with("CLASSES ");
    let mut there: HashMap<(&str, u64), &[u8]> = HashMap::new();
    let mut anew: HashMap<(&str, Content), usize> = HashMap::new();
    for (kind, handle, text) in &now {
        rows.entry(kind.clone()).or_default().other += 1;
        there.insert((kind, *handle), text);
        if !shared.contains(handle) {
            *anew
                .entry((kind, masked(text, &shared, false)))
                .or_default() += 1;
        }
    }
    for (kind, handle, text) in &was {
        let row = rows.entry(kind.clone()).or_default();
        row.source += 1;
        let class = class(kind);
        if there.get(&(kind.as_str(), *handle)).is_some_and(|t| {
            content(t) == content(text) || masked(t, &shared, class) == masked(text, &shared, class)
        }) {
            row.same += 1;
        } else if !shared.contains(handle)
            && let Some(n) = anew.get_mut(&(kind.as_str(), masked(text, &shared, false)))
            && *n > 0
        {
            *n -= 1;
            row.same += 1;
            row.renumbered += 1;
        }
    }
    Ok(rows)
}

/// The rows of which the other does not have everything as it was.
pub fn lost(rows: &Rows) -> Rows {
    rows.iter()
        .filter(|(_, r)| r.same < r.source)
        .map(|(k, r)| (k.clone(), r.clone()))
        .collect()
}
