//! GROUP objects (docs/adr/9508 §5): the drawing's object groups, in the ACAD_GROUP dictionary under their names. The
//! groups of the DXF reference: 300 the description, 70 whether it has no name, 71 whether picking one of its objects
//! picks it, a 340 for each object.

use std::collections::{HashMap, HashSet};

use kentos_contracts::groups::{
    MAX_GROUP_DESCRIPTION, MAX_GROUPS, group_name_problem, next_unnamed_group, same_group_name,
};
use kentos_contracts::{EntityId, ObjectGroup, import_placeholder};

use super::lexer::Lexer;
use super::strings::Decoder;
use super::writer::Out;
use crate::report::Report;

/// The ACAD_GROUP dictionary's handle in a file of KentOS's (writer/template.rs).
pub(super) const DICTIONARY: &str = "C";
/// The longest text a string group of the format holds, characters.
const LINE: usize = 255;

/// Each group's name and its GROUP object's handle, and the objects written; `written` gives an object's handles in
/// the file (an object drawn as several has them all).
pub(super) fn write(
    groups: &[ObjectGroup],
    written: &HashMap<EntityId, Vec<u64>>,
    take: &mut dyn FnMut() -> u64,
) -> (Vec<(String, String)>, String) {
    let mut out = Out::default();
    let mut entries = Vec::new();
    for g in groups {
        let members: Vec<u64> = g
            .members
            .iter()
            .filter_map(|m| written.get(&EntityId::parse(m)?))
            .flatten()
            .copied()
            .collect();
        if members.is_empty() {
            continue;
        }
        let handle = take();
        let name = if g.unnamed() {
            g.name.clone()
        } else {
            super::writer::valid_name(&g.name)
        };
        entries.push((name, format!("{handle:X}")));
        out.str(0, "GROUP");
        out.handle(5, handle);
        out.str(102, "{ACAD_REACTORS");
        out.str(330, DICTIONARY);
        out.str(102, "}");
        out.str(330, DICTIONARY);
        out.str(100, "AcDbGroup");
        let text: String = g
            .description
            .iter()
            .flat_map(|d| d.chars())
            .take(LINE)
            .collect();
        out.str(300, &text);
        out.int(70, i64::from(g.unnamed()));
        out.int(71, i64::from(g.selectable()));
        for m in members {
            out.handle(340, m);
        }
    }
    (entries, out.s)
}

/// A GROUP object as read.
struct Read {
    description: String,
    selectable: bool,
    members: Vec<u64>,
}

/// The file's groups; `places` gives each model object's place among those read. An object of a sheet, or one not
/// read, leaves its group; a group with none left is said in the report.
pub(super) fn read(
    bytes: &[u8],
    dec: Decoder,
    places: &HashMap<u64, usize>,
    report: &mut Report,
) -> Result<Vec<ObjectGroup>, String> {
    let mut lex = Lexer::new(bytes);
    let mut names: Vec<(String, u64)> = Vec::new();
    let mut objects: HashMap<u64, Read> = HashMap::new();
    let mut order = Vec::new();
    // The dictionaries' entries by handle, and the one the root names ACAD_GROUP.
    let mut dictionaries: HashMap<u64, Vec<(String, u64)>> = HashMap::new();
    let mut list: Option<u64> = None;
    while let Some(p) = lex.next()? {
        if p.code != 0 || !(p.is(0, "GROUP") || p.is(0, "DICTIONARY")) {
            continue;
        }
        let group = p.is(0, "GROUP");
        let groups = lex.until_zero()?;
        let hex = |text: &str| u64::from_str_radix(text.trim(), 16).ok();
        let Some(own) = groups
            .iter()
            .find(|g| g.code == 5)
            .and_then(|g| hex(g.text()))
        else {
            continue;
        };
        if group {
            let whole = |code: i32, absent: i64| {
                groups
                    .iter()
                    .find(|g| g.code == code)
                    .and_then(|g| g.text().trim().parse::<i64>().ok())
                    .unwrap_or(absent)
            };
            objects.insert(
                own,
                Read {
                    description: groups
                        .iter()
                        .find(|g| g.code == 300)
                        .map(|g| dec.string(g.value))
                        .unwrap_or_default(),
                    selectable: whole(71, 1) != 0,
                    members: groups
                        .iter()
                        .filter(|g| g.code == 340)
                        .filter_map(|g| hex(g.text()))
                        .collect(),
                },
            );
            order.push(own);
            continue;
        }
        let mut entries = Vec::new();
        let mut name = None;
        for g in &groups {
            match g.code {
                3 => name = Some(dec.string(g.value)),
                350 | 360 => {
                    if let (Some(n), Some(h)) = (name.take(), hex(g.text())) {
                        if list.is_none() && n.eq_ignore_ascii_case("ACAD_GROUP") {
                            list = Some(h);
                        }
                        entries.push((n, h));
                    }
                }
                _ => {}
            }
        }
        dictionaries.insert(own, entries);
    }
    if let Some(entries) = list.and_then(|h| dictionaries.remove(&h)) {
        names = entries;
    }
    // In the dictionary's order; a GROUP it does not name after them, as one without a name.
    let listed: HashSet<u64> = names.iter().map(|(_, h)| *h).collect();
    names.extend(
        order
            .iter()
            .filter(|h| !listed.contains(h))
            .map(|h| (String::new(), *h)),
    );
    let mut out: Vec<ObjectGroup> = Vec::new();
    let mut lost = 0usize;
    for (name, handle) in names {
        let Some(g) = objects.remove(&handle) else {
            continue;
        };
        let mut seen = HashSet::new();
        let members: Vec<String> = g
            .members
            .iter()
            .filter_map(|h| places.get(h).copied())
            .filter(|at| seen.insert(*at))
            .filter_map(|at| Some(import_placeholder(u32::try_from(at).ok()?).to_text()))
            .collect();
        if members.is_empty() || out.len() >= MAX_GROUPS {
            // An empty group is the file's own; one whose objects were not read is told.
            lost += usize::from(!g.members.is_empty());
            continue;
        }
        let name = name.trim().to_owned();
        let taken = out.iter().any(|o| same_group_name(&o.name, &name));
        let name = if group_name_problem(&name).is_some() || taken {
            next_unnamed_group(&out)
        } else {
            name
        };
        let description: String = g
            .description
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(MAX_GROUP_DESCRIPTION)
            .collect();
        out.push(ObjectGroup {
            name,
            description: Some(description).filter(|d| !d.is_empty()),
            selectable: (!g.selectable).then_some(false),
            members,
        });
    }
    if lost > 0 {
        report.note(
            "Grup",
            &format!(
                "{lost} grubun nesneleri modelde yok (paftadakiler gibi); bu gruplar alınmadı"
            ),
            0,
        );
    }
    Ok(out)
}
