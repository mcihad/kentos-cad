//! The object groups of another program's file (docs/adr/9510): one made, changed, renamed or dissolved in KentOS
//! reaches the file's GROUP objects, and the others, with the objects KentOS does not read, stay as they were. The
//! file is ezdxf's (scripts/fixtures/dxf_groups_drawing.py); a DWG of it is saved the same way.
use super::*;
use std::collections::BTreeMap;

use kentos_commands::{DwgVersion, Entity};
use kentos_formats::watch::Quiet;

/// A GROUP as the file has it: its description, 70, 71 and its objects in the file's order.
#[derive(Clone, Debug, PartialEq)]
struct Group {
    description: String,
    unnamed: bool,
    selectable: bool,
    members: Vec<String>,
}

type Groups = BTreeMap<String, Group>;

/// The file's text: a DWG's as its codec reads it.
fn text(path: &std::path::Path) -> String {
    let bytes = std::fs::read(path).expect("the file");
    let bytes = match path.extension().and_then(|e| e.to_str()) {
        Some("dwg") => kentos_dwg::bridge(&bytes, &mut Quiet)
            .expect("a DWG")
            .dxf()
            .to_vec(),
        _ => bytes,
    };
    String::from_utf8(bytes).expect("UTF-8")
}

/// The records of a DXF text as their groups.
fn records(text: &str) -> Vec<Vec<(i32, &str)>> {
    let mut lines = text.lines();
    let mut out: Vec<Vec<(i32, &str)>> = Vec::new();
    while let (Some(code), Some(value)) = (lines.next(), lines.next()) {
        let code = code.trim().parse().expect("a group code");
        if code == 0 || out.is_empty() {
            out.push(Vec::new());
        }
        out.last_mut().expect("a record").push((code, value.trim()));
    }
    out
}

fn first<'a>(record: &[(i32, &'a str)], code: i32) -> &'a str {
    record
        .iter()
        .find(|(c, _)| *c == code)
        .map_or("", |(_, v)| v)
}

/// The groups the file's ACAD_GROUP dictionary lists, read without KentOS's reader; and that nothing names a handle
/// the file does not have as a group's object or as an object's group.
fn groups(text: &str) -> BTreeMap<String, Group> {
    let records = records(text);
    let by: BTreeMap<&str, &Vec<(i32, &str)>> = records
        .iter()
        .filter(|r| !first(r, 5).is_empty() && !matches!(r[0].1, "SECTION"))
        .map(|r| (first(r, 5), r))
        .collect();
    let entries = |r: &[(i32, &'_ str)]| -> Vec<(String, String)> {
        r.windows(2)
            .filter(|w| w[0].0 == 3 && matches!(w[1].0, 350 | 360))
            .map(|w| (w[0].1.to_owned(), w[1].1.to_owned()))
            .collect()
    };
    let lists: Vec<String> = records
        .iter()
        .filter(|r| r[0].1 == "DICTIONARY")
        .flat_map(|r| entries(r))
        .filter(|(name, _)| name == "ACAD_GROUP")
        .map(|(_, h)| h)
        .collect();
    let [list] = lists.as_slice() else {
        panic!("{lists:?}");
    };
    let mut out = BTreeMap::new();
    let listed = entries(by[list.as_str()]);
    for (name, h) in &listed {
        let r = by[h.as_str()];
        assert_eq!(r[0].1, "GROUP", "{name}");
        let members = r
            .iter()
            .filter(|(c, _)| *c == 340)
            .map(|(_, h)| {
                let e = by.get(h).unwrap_or_else(|| panic!("{name}: {h}"));
                match e[0].1 {
                    "LINE" => format!("{}", first(e, 20).parse::<f64>().expect("y")),
                    kind => kind.to_owned(),
                }
            })
            .collect();
        let group = Group {
            description: first(r, 300).to_owned(),
            unnamed: first(r, 70) == "1",
            selectable: first(r, 71) == "1",
            members,
        };
        assert!(out.insert(name.clone(), group).is_none(), "{name} twice");
    }
    // Every GROUP is listed.
    let all = records.iter().filter(|r| r[0].1 == "GROUP").count();
    assert_eq!(all, listed.len());
    for r in records.iter().filter(|r| r[0].1 == "LINE") {
        let mut reactors = false;
        for (code, value) in r {
            match code {
                102 => reactors = *value == "{ACAD_REACTORS",
                330 if reactors => assert!(by.contains_key(value), "a reactor {value} of none"),
                _ => {}
            }
        }
    }
    out
}

fn group(description: &str, unnamed: bool, selectable: bool, members: &[&str]) -> Group {
    Group {
        description: description.to_owned(),
        unnamed,
        selectable,
        members: members.iter().map(|m| (*m).to_owned()).collect(),
    }
}

fn source() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/exchange/v1/groups.dxf")
}

/// The ids of the lines at the heights `ys`.
fn lines(s: &Session, ys: &[f64]) -> Vec<String> {
    ys.iter()
        .map(|y| {
            s.document()
                .entities_with_uids()
                .find(|(_, e)| matches!(e, Entity::Line(l) if l.a.y == *y))
                .map(|(uid, _)| uid.to_string())
                .expect("a line at the height")
        })
        .collect()
}

/// `edit` in the DXF and in a DWG of it, each saved into itself: the groups before and after, by the file's kind.
fn saved(
    name: &str,
    source: &[u8],
    edit: impl Fn(&Session) -> Vec<(&'static str, Value)>,
) -> Vec<(String, Groups, Groups)> {
    let dir = scratch(name);
    let mut out = Vec::new();
    for kind in ["dxf", "dwg"] {
        let path = dir.join(format!("gruplar.{kind}"));
        let bytes = match kind {
            "dwg" => kentos_dwg::encode(source, DwgVersion::AC1024).expect("a DWG"),
            _ => source.to_vec(),
        };
        std::fs::write(&path, bytes).expect("a copy");
        let before = text(&path);
        let mut s = Session::open(&path).expect("opens");
        for (command, input) in edit(&s) {
            let done = s
                .run(command, None, Op::Execute, input)
                .expect("the command runs");
            assert_eq!(done["status"], "completed", "{kind}: {done}");
        }
        let done = s.save(None).expect("saves");
        assert!(
            !done.to_string().contains("baştan yazıldı"),
            "{kind}: {done}"
        );
        let after = text(&path);
        let again = Session::open(&path).expect("opens again");
        assert_eq!(
            present(&again),
            present(&s),
            "{kind}: the groups opened again"
        );
        let was = match before.contains("ACAD_GROUP") {
            true => groups(&before),
            false => BTreeMap::new(),
        };
        out.push((kind.to_owned(), was, groups(&after)));
    }
    std::fs::remove_dir_all(dir).expect("removed");
    out
}

/// The drawing's groups with the objects it has, by name.
fn present(s: &Session) -> BTreeMap<String, kentos_commands::ObjectGroup> {
    let doc = s.document();
    kentos_native_application::groups_edit::present(doc, doc.groups())
        .into_iter()
        .map(|g| (g.name.clone(), g))
        .collect()
}

fn edit(action: Value) -> (&'static str, Value) {
    ("cad.groups.edit", json!({ "action": action }))
}

/// The file's four groups, as its script says them.
#[test]
fn another_program_s_groups_are_read_and_an_edit_elsewhere_leaves_them() {
    let source = std::fs::read(source()).expect("the drawing");
    let wanted = BTreeMap::from([
        (
            "KARMA".to_owned(),
            group("Karma takım", false, true, &["1", "2", "LIGHT"]),
        ),
        (
            "SABIT".to_owned(),
            group("Dokunulmayan", false, false, &["3", "4"]),
        ),
        ("*A1".to_owned(), group("", true, true, &["5", "6"])),
        (
            "COZULEN".to_owned(),
            group("", false, true, &["7", "8", "LIGHT"]),
        ),
    ]);
    let moved = |s: &Session| {
        let layer = s.document().layers().leaves()[0].id.clone();
        vec![(
            "cad.point.create",
            json!({"layerId": layer, "p": {"x": 1.0, "y": 20.0}}),
        )]
    };
    for (kind, before, after) in saved("keep-groups-untouched", &source, moved) {
        assert_eq!(before, wanted, "{kind}");
        assert_eq!(after, wanted, "{kind}");
    }
}

/// A group made in KentOS is a GROUP of the file; the file's own are what they were.
#[test]
fn a_group_made_reaches_the_file() {
    let source = std::fs::read(source()).expect("the drawing");
    let make = |s: &Session| {
        vec![
            edit(
                json!({"kind": "create", "uids": lines(s, &[7.0, 1.0]), "name": "Yeni", "description": "Çalışma"}),
            ),
            edit(json!({"kind": "create", "uids": lines(s, &[2.0, 3.0])})),
        ]
    };
    for (kind, mut wanted, after) in saved("keep-groups-made", &source, make) {
        wanted.insert(
            "Yeni".to_owned(),
            group("Çalışma", false, true, &["7", "1"]),
        );
        wanted.insert("*A2".to_owned(), group("", true, true, &["2", "3"]));
        assert_eq!(after, wanted, "{kind}");
    }
}

/// Objects that join and leave a group, its description, its selecting and its name change in the file's own GROUP;
/// the object KentOS does not read stays in it.
#[test]
fn a_group_changed_reaches_the_file() {
    let source = std::fs::read(source()).expect("the drawing");
    let change = |s: &Session| {
        vec![
            edit(
                json!({"kind": "change", "group": "KARMA", "add": lines(s, &[8.0]), "remove": lines(s, &[2.0]),
                    "description": "Değişti", "selectable": false}),
            ),
            edit(json!({"kind": "change", "group": "*A1", "name": "Adlı"})),
        ]
    };
    for (kind, mut wanted, after) in saved("keep-groups-changed", &source, change) {
        wanted.insert(
            "KARMA".to_owned(),
            group("Değişti", false, false, &["1", "LIGHT", "8"]),
        );
        wanted.remove("*A1");
        wanted.insert("Adlı".to_owned(), group("", false, true, &["5", "6"]));
        assert_eq!(after, wanted, "{kind}");
    }
}

/// A dissolved group leaves the file, its objects stay and name it no more; a group whose objects were erased leaves
/// it too, unless an object KentOS does not read is still in it.
#[test]
fn a_group_dissolved_or_erased_leaves_the_file() {
    let source = std::fs::read(source()).expect("the drawing");
    let dissolve = |_: &Session| vec![edit(json!({"kind": "dissolve", "groups": ["COZULEN"]}))];
    for (kind, mut wanted, after) in saved("keep-groups-dissolved", &source, dissolve) {
        assert!(wanted.remove("COZULEN").is_some());
        assert_eq!(after, wanted, "{kind}");
    }
    let erase = |s: &Session| {
        vec![(
            "cad.entities.delete",
            json!({ "uids": lines(s, &[2.0, 5.0, 6.0, 7.0, 8.0]) }),
        )]
    };
    for (kind, mut wanted, after) in saved("keep-groups-erased", &source, erase) {
        wanted.remove("*A1");
        wanted.insert(
            "KARMA".to_owned(),
            group("Karma takım", false, true, &["1", "LIGHT"]),
        );
        wanted.insert("COZULEN".to_owned(), group("", false, true, &["LIGHT"]));
        assert_eq!(after, wanted, "{kind}");
    }
}

/// A file without a list of groups gets one with the first group.
#[test]
fn a_file_without_groups_gets_their_dictionary() {
    let text = std::fs::read_to_string(source()).expect("the drawing");
    let whole = records(&text);
    let list = whole
        .iter()
        .filter(|r| r[0].1 == "DICTIONARY")
        .flat_map(|r| r.windows(2))
        .find(|w| w[0] == (3, "ACAD_GROUP"))
        .map(|w| w[1].1)
        .expect("the list");
    let mut bare = String::new();
    for r in &whole {
        if r[0].1 == "GROUP" || first(r, 5) == list {
            continue;
        }
        let mut skip = false;
        let mut reactors = false;
        for (code, value) in r {
            if *code == 102 {
                reactors = *value == "{ACAD_REACTORS";
            }
            if std::mem::take(&mut skip) || (reactors && *code == 330 && r[0].1 != "DICTIONARY") {
                continue;
            }
            if (*code, *value) == (3, "ACAD_GROUP") {
                skip = true;
                continue;
            }
            bare.push_str(&format!("{code:>3}\n{value}\n"));
        }
    }
    let make = |s: &Session| {
        vec![edit(
            json!({"kind": "create", "uids": lines(s, &[4.0, 1.0]), "name": "İlk"}),
        )]
    };
    for (kind, _, after) in saved("keep-groups-first", bare.as_bytes(), make) {
        let wanted = BTreeMap::from([("İlk".to_owned(), group("", false, true, &["4", "1"]))]);
        assert_eq!(after, wanted, "{kind}");
    }
}
