//! Dynamic blocks' copies and arrays of inserts (docs/adr/9518): they open as blocks where the file has them, and a
//! save keeps the file's own names, records and tags. The drawing and what it says are another library's
//! (scripts/fixtures/dxf_dynamic_blocks.py); a DWG of it goes the same way.
use super::cad_keep::{differs, open, save, text};
use super::*;

use kentos_commands::{DwgVersion, Entity, InsertEntity};
use kentos_domain::{Document, Slot};
use kentos_native_application::cad_open::Format;
use kentos_native_application::cad_own::Kept;

fn fixture(ending: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/exchange/v1/dynamic-blocks")
        .with_extension(ending)
}

/// The drawing as a DXF and as a DWG of it.
fn sources() -> Vec<(PathBuf, Vec<u8>)> {
    let dxf = std::fs::read(fixture("dxf")).expect("the drawing");
    let dwg = kentos_dwg::encode(&dxf, DwgVersion::AC1024).expect("a DWG");
    vec![(fixture("dxf"), dxf), (fixture("dwg"), dwg)]
}

fn inserts(doc: &Document) -> Vec<(Slot, String, InsertEntity)> {
    doc.entities()
        .filter_map(|e| match e {
            Entity::Insert(i) => {
                let name = doc.block(i.block).expect("its block").name.clone();
                Some((Slot(i.base.id), name, i.clone()))
            }
            _ => None,
        })
        .collect()
}

/// The names the INSERTs and the BLOCKs of a DXF have, in the file's order, and how many tags of copies it has.
fn named(dxf: &[u8]) -> (Vec<String>, Vec<String>, usize) {
    let dxf = String::from_utf8_lossy(dxf);
    let lines: Vec<&str> = dxf.lines().map(str::trim).collect();
    let (mut kind, mut placed, mut blocks, mut tags) = ("", Vec::new(), Vec::new(), 0);
    for pair in lines.chunks_exact(2) {
        match (pair[0], kind) {
            ("0", _) => kind = pair[1],
            ("2", "INSERT") => placed.push(pair[1].to_owned()),
            ("2", "BLOCK") if !pair[1].to_uppercase().contains("_SPACE") => {
                blocks.push(pair[1].to_owned());
            }
            ("1001", "BLOCK_RECORD") if pair[1] == "AcDbBlockRepBTag" => tags += 1,
            _ => {}
        }
    }
    blocks.sort();
    (placed, blocks, tags)
}

fn count(names: &[String], of: &str) -> usize {
    names.iter().filter(|n| *n == of).count()
}

#[test]
fn copies_and_arrays_open_as_blocks_where_the_file_has_them() {
    let want: Value =
        serde_json::from_slice(&std::fs::read(fixture("json")).expect("the cases")).expect("JSON");
    for (path, bytes) in sources() {
        let doc = open(&path, &bytes).expect("opens").document;
        for (name, objects) in want["blocks"].as_object().expect("blocks") {
            let b = doc.blocks().iter().find(|b| b.name == *name);
            let b = b.unwrap_or_else(|| panic!("{name}: no such block"));
            assert_eq!(Some(b.entities.len() as u64), objects.as_u64(), "{name}");
        }
        assert_eq!(
            doc.blocks().len(),
            want["blocks"].as_object().map_or(0, |b| b.len())
        );
        // The drawing is its inserts alone: nothing was exploded.
        assert_eq!(doc.entities().count(), inserts(&doc).len());
        let got = inserts(&doc);
        let wanted = want["inserts"].as_array().expect("inserts");
        assert_eq!(got.len(), wanted.len(), "{got:?}");
        for ((_, name, i), w) in got.iter().zip(wanted) {
            assert_eq!(Some(name.as_str()), w["block"].as_str());
            let near = |got: f64, key: &str| {
                let want = w[key].as_f64().expect("a number");
                assert!((got - want).abs() < 1e-9, "{name} {key}: {got}, not {want}");
            };
            near(i.p.x, "x");
            near(i.p.y, "y");
            near(i.rotation.to_degrees(), "degrees");
            near(i.scale, "scale");
            assert_eq!(json!(i.base.attrs), w["attributes"], "{name}");
        }
        // Each placement of the array shows its value beside itself: a step from the one before.
        let shown: Vec<_> = got
            .iter()
            .filter(|(_, n, _)| n == "MASA")
            .map(|(_, _, i)| {
                i.attribute_places
                    .get("SIRA")
                    .map(|a| (a.x - i.p.x, a.y - i.p.y))
            })
            .collect();
        for s in &shown {
            match (s, &shown[0]) {
                (Some(s), Some(f)) => assert!((s.0 - f.0).abs() < 1e-9 && (s.1 - f.1).abs() < 1e-9),
                (s, f) => assert_eq!(s, f),
            }
        }
    }
}

/// A copy moved, one copied and one placement of the array moved: the file's blocks stay the ones it had.
#[test]
fn a_save_keeps_the_file_s_own_names_of_the_copies() {
    for (path, bytes) in sources() {
        let format = Format::of(&path).expect("a CAD file");
        let mut opened = open(&path, &bytes).expect("opens");
        let doc = &mut opened.document;
        let all = inserts(doc);
        let find = |name: &str| all.iter().find(|(_, n, _)| n == name).expect("an insert");
        let (at, _, mut wide) = find("KAPI U1").clone();
        wide.p.x += 1.0;
        for p in wide.attribute_places.values_mut() {
            p.x += 1.0;
        }
        doc.update(at, Entity::Insert(wide));
        let (_, _, mut narrow) = find("KAPI U2").clone();
        narrow.p.y += 3.0;
        doc.add(Entity::Insert(narrow)).expect("a place");
        let made = save(doc, &path).expect("saves");
        assert!(made.base.is_some(), "{:?}", made.report.notes);
        let (was, now) = (
            named(&text(&bytes, format)),
            named(&text(&made.bytes, format)),
        );
        assert_eq!(now.1, was.1, "the blocks");
        assert_eq!(now.2, 4, "the tags");
        assert_eq!(
            (count(&now.0, "*U1"), count(&now.0, "*U2")),
            (1, 2),
            "{:?}",
            now.0
        );
        // The array nobody touched is still one record.
        assert_eq!(count(&now.0, "MASA"), 1);
        let mut again = open(&path, &made.bytes).expect("opens again");
        assert_eq!(again.kept, Kept::Whole);
        assert_eq!(differs(&again.document, doc), None);

        // Saved again: a placement of the array moved, the copy's block given a name of its own.
        let doc = &mut again.document;
        let (at, _, mut one) = inserts(doc)
            .into_iter()
            .rfind(|(_, n, _)| n == "MASA")
            .expect("an insert");
        one.p.x += 2.0;
        doc.update(at, Entity::Insert(one));
        let mut block = doc
            .blocks()
            .iter()
            .find(|b| b.name == "KAPI U1")
            .map(|b| kentos_commands::BlockDefinition::clone(b))
            .expect("a block");
        block.name = "GENIS KAPI".into();
        assert!(doc.update_block(block).expect("a name"));
        let made = save(doc, &path).expect("saves");
        assert!(made.base.is_some(), "{:?}", made.report.notes);
        let now = named(&text(&made.bytes, format));
        assert_eq!(
            (count(&now.0, "*U1"), count(&now.0, "GENIS KAPI")),
            (0, 1),
            "{:?}",
            now.0
        );
        assert_eq!(
            (count(&now.1, "*U1"), count(&now.1, "GENIS KAPI")),
            (0, 1),
            "{:?}",
            now.1
        );
        assert_eq!(count(&now.0, "MASA"), 6);
        let again = open(&path, &made.bytes).expect("opens again");
        assert_eq!(differs(&again.document, doc), None);
    }
}
