//! A CAD file opened, changed and saved keeps the rest of itself (docs/adr/9510): over the repository's DWG and DXF
//! files, a save without an edit leaves every record as it was, and one with an edit changes only what it changed.
use super::*;
use std::path::Path;
use std::sync::Arc;

use kentos_commands::{DwgVersion, Entity};
use kentos_domain::{Document, Slot};
use kentos_formats::dxf::keep::compare::{lost, rows};
use kentos_formats::watch::Quiet;
use kentos_headless::cad_save::{CadFile, make_in};
use kentos_native_application::cad_open::{Format, Opened, open_in};
use kentos_native_application::cad_own::Kept;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The repository's CAD files of the kind `ending`.
fn files(ending: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut open = vec![root().join("fixtures"), root().join("samples")];
    while let Some(dir) = open.pop() {
        for e in std::fs::read_dir(&dir).expect("a folder") {
            let path = e.expect("an entry").path();
            if path.is_dir() {
                open.push(path);
            } else if path.extension().is_some_and(|e| e == ending) {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

pub(super) fn text(bytes: &[u8], format: Format) -> Vec<u8> {
    match format {
        Format::Dwg => kentos_dwg::bridge(bytes, &mut Quiet)
            .expect("a DWG")
            .dxf()
            .to_vec(),
        _ => bytes.to_vec(),
    }
}

pub(super) fn open(path: &Path, bytes: &[u8]) -> Option<Opened> {
    open_in(path, bytes, Format::of(path)?, None, &mut Quiet).ok()
}

pub(super) fn save(doc: &Document, path: &Path) -> Result<kentos_headless::cad_save::Made, String> {
    let kcad = kentos_kcad::encode(&doc.to_snapshot_v2()).map_err(|e| e.to_string())?;
    let file = CadFile::for_drawing(doc, path).ok_or("a DWG or DXF")?;
    make_in(doc, kcad, file, path.parent(), &mut Quiet).map_err(|e| e.message)
}

/// What a save writes anyway: the next handle, and the dictionary that names the KentOS document; in a file that has
/// one (`own`), that dictionary and its records.
fn written_anyway(kind: &str, own: bool) -> usize {
    match kind {
        "HEADER $HANDSEED" => 1,
        "OBJECTS DICTIONARY" if own => 2,
        "OBJECTS DICTIONARY" => 1,
        "OBJECTS XRECORD" if own => usize::MAX,
        _ => 0,
    }
}

fn untouched(ending: &str, at_least: usize) {
    let mut wrong = Vec::new();
    let mut saved = 0;
    for path in files(ending) {
        let bytes = std::fs::read(&path).expect("the file");
        let Some(opened) = open(&path, &bytes) else {
            continue;
        };
        if opened.document.file_base().is_none() {
            continue;
        }
        let name = path
            .strip_prefix(root())
            .unwrap_or(&path)
            .display()
            .to_string();
        let made = match save(&opened.document, &path) {
            Ok(made) => made,
            Err(e) => {
                wrong.push(format!("{name}: {e}"));
                continue;
            }
        };
        saved += 1;
        if made.base.is_none() {
            wrong.push(format!("{name}: {:?}", made.report.notes.first()));
            continue;
        }
        let format = Format::of(&path).expect("a CAD file");
        let source = text(&bytes, format);
        let own = kentos_formats::dxf::own::read(&source).is_some();
        let rows = rows(&source, &text(&made.bytes, format)).expect("compared");
        for (kind, row) in lost(&rows) {
            if row.source - row.same > written_anyway(&kind, own) {
                wrong.push(format!("{name}: {kind} {row:?}"));
            }
        }
        // Only a DWG's codec gives a record another handle.
        for (kind, row) in rows.iter().filter(|(_, r)| r.renumbered > 0) {
            if format == Format::Dxf {
                wrong.push(format!("{name}: {kind} has other handles {row:?}"));
            }
        }
        // Opened again it is the drawing it was, and stands on the file again.
        let again = open(&path, &made.bytes).expect("opens again");
        if again.kept != Kept::Whole || again.document.file_base().is_none() {
            wrong.push(format!("{name}: opened again {:?}", again.kept));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {saved}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert!(saved >= at_least, "only {saved} files could be saved into");
}

#[test]
fn a_dxf_saved_without_an_edit_is_the_file_it_was() {
    untouched("dxf", 30);
}

#[test]
fn a_dwg_saved_without_an_edit_is_the_file_it_was() {
    untouched("dwg", 4);
}

/// The first line in which two drawings' snapshots differ; none when they are the same. Both as a file keeps them: an
/// object's number in memory is counted again when it is read.
pub(super) fn differs(a: &Document, b: &Document) -> Option<String> {
    let kept = |d: &Document| {
        let bytes = kentos_kcad::encode(&d.to_snapshot_v2()).expect("encodes");
        let read = kentos_kcad::decode(&bytes).expect("decodes");
        Document::from_snapshot_v2(read)
            .expect("a drawing")
            .to_snapshot_v2()
    };
    let (a, b) = (kept(a), kept(b));
    if a == b {
        return None;
    }
    let text = |s| serde_json::to_string_pretty(s).expect("JSON");
    let (a, b) = (text(&a), text(&b));
    let first = a
        .lines()
        .zip(b.lines())
        .enumerate()
        .find(|(_, (x, y))| x != y);
    Some(format!("the document: {first:?}"))
}

/// The lines of a drawing that are one LINE of its file each, no hatch's boundary and in no group (`cad_keep_groups`).
fn lines_of_its_own(doc: &Document, source: &[u8]) -> Vec<Slot> {
    let Some(base) = doc.file_base() else {
        return Vec::new();
    };
    let file = kentos_formats::dxf::keep::parts::File::read(source).expect("a DXF");
    let bounds: std::collections::HashSet<u64> = file
        .entities()
        .iter()
        .filter(|i| i.head.kind == "HATCH")
        .flat_map(|i| i.head.groups().filter(|g| g.code == 330))
        .chain(
            file.objects()
                .iter()
                .filter(|o| o.kind == "GROUP")
                .flat_map(|o| o.groups().filter(|g| g.code == 340)),
        )
        .filter_map(|g| u64::from_str_radix(g.text(), 16).ok())
        .collect();
    let lines: std::collections::HashSet<u64> = file
        .entities()
        .iter()
        .filter(|i| i.head.kind == "LINE" && !bounds.contains(&i.head.handle))
        .map(|i| i.head.handle)
        .collect();
    let by: std::collections::HashMap<&str, &Vec<u64>> = base
        .links
        .model
        .iter()
        .map(|(k, h)| (k.as_str(), h))
        .collect();
    doc.entities_with_uids()
        .filter(|(uid, e)| {
            matches!(e, Entity::Line(_))
                && by
                    .get(uid.to_string().as_str())
                    .is_some_and(|h| h.len() == 1 && lines.contains(&h[0]))
        })
        .map(|(_, e)| Slot(e.base().id))
        .collect()
}

/// One line moved, one copied and one removed: those records change and no other.
#[test]
fn an_edit_changes_its_own_records_only() {
    let mut wrong = Vec::new();
    let mut tried = 0;
    for path in files("dxf").into_iter().chain(files("dwg")) {
        let bytes = std::fs::read(&path).expect("the file");
        let Some(mut opened) = open(&path, &bytes) else {
            continue;
        };
        if opened.document.file_base().is_none() {
            continue;
        }
        let format = Format::of(&path).expect("a CAD file");
        let source = text(&bytes, format);
        let doc = &mut opened.document;
        let lines = lines_of_its_own(doc, &source);
        if lines.len() < 2 {
            continue;
        }
        let Some(Entity::Line(l)) = doc.get(lines[0]).cloned() else {
            continue;
        };
        tried += 1;
        let (mut moved, mut copy) = (l.clone(), l);
        moved.b.x += 0.5;
        copy.a.y += 1.0;
        copy.b.y += 1.0;
        doc.update(lines[0], Entity::Line(moved));
        doc.remove(&lines[1..2]);
        doc.add(Entity::Line(copy)).expect("a place");
        let name = path
            .strip_prefix(root())
            .unwrap_or(&path)
            .display()
            .to_string();
        let made = match save(doc, &path) {
            Ok(made) if made.base.is_some() => made,
            Ok(made) => {
                wrong.push(format!("{name}: {:?}", made.report.notes.first()));
                continue;
            }
            Err(e) => {
                wrong.push(format!("{name}: {e}"));
                continue;
            }
        };
        let rows = rows(&source, &text(&made.bytes, format)).expect("compared");
        for (kind, row) in lost(&rows) {
            let own = match kind.as_str() {
                "ENTITIES LINE" => row.source == row.other && row.source - row.same == 2,
                k if k.starts_with("HEADER $EXT") || k.starts_with("HEADER $LIM") => true,
                k => row.source - row.same <= written_anyway(k, false),
            };
            if !own {
                wrong.push(format!("{name}: {kind} {row:?}"));
            }
        }
        let again = open(&path, &made.bytes).expect("opens again");
        assert_eq!(again.kept, Kept::Whole, "{name}");
        if let Some(why) = differs(&again.document, doc) {
            wrong.push(format!("{name}: {why}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {tried}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert!(tried >= 5, "only {tried} files have two lines");
}

/// A closed polyline of a file is one closed polyline in the drawing, in the drawing and in its blocks.
#[test]
fn a_closed_polyline_opens_as_one_closed_polyline() {
    let mut wrong = Vec::new();
    let mut seen = 0;
    for path in files("dxf").into_iter().chain(files("dwg")) {
        let bytes = std::fs::read(&path).expect("the file");
        let Some(opened) = open(&path, &bytes) else {
            continue;
        };
        let Some(base) = opened.document.file_base() else {
            continue;
        };
        let source = text(&bytes, Format::of(&path).expect("a CAD file"));
        let file = kentos_formats::dxf::keep::parts::File::read(&source).expect("a DXF");
        let closed: std::collections::HashSet<u64> = file
            .entities()
            .iter()
            .chain(file.blocks().iter().flat_map(|b| &b.items))
            .filter(|i| matches!(i.head.kind, "LWPOLYLINE" | "POLYLINE") && !i.paper())
            .filter(|i| {
                let flags = i.head.first(70).and_then(|g| g.text().parse::<i64>().ok());
                flags.is_some_and(|f| f & 1 == 1 && f & 0b101_0000 == 0)
            })
            .map(|i| i.head.handle)
            .collect();
        let by: std::collections::HashMap<&str, &Vec<u64>> = base
            .links
            .model
            .iter()
            .map(|(k, h)| (k.as_str(), h))
            .collect();
        let mut made: Vec<(u64, &Entity)> = opened
            .document
            .entities_with_uids()
            .filter_map(|(uid, e)| {
                let h = by.get(uid.to_string().as_str())?.first()?;
                Some((*h, e))
            })
            .collect();
        for b in opened.document.blocks() {
            let links = base.links.blocks.iter().find(|l| l.name == b.name);
            for (e, h) in b.entities.iter().zip(links.iter().flat_map(|l| &l.objects)) {
                made.extend(h.first().map(|h| (*h, e)));
            }
        }
        for (h, e) in made {
            if !closed.contains(&h) {
                continue;
            }
            seen += 1;
            let whole = match e {
                Entity::Polyline(p) => p.closed,
                Entity::Polygon(_) => true,
                // KentOS's own marked objects are theirs.
                Entity::Wall(_) | Entity::Hatch(_) | Entity::Space(_) => true,
                _ => false,
            };
            if !whole {
                wrong.push(format!("{}: {h:X} is a {}", path.display(), e.kind()));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {seen}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert!(seen > 20, "only {seen} closed polylines");
}

/// A DWG keeps its version, and another program's file is replaced only by the drawing opened from it.
#[test]
fn a_foreign_file_is_saved_over_by_its_own_drawing() {
    let dir = scratch("cad-keep-own");
    let target = dir.join("konut.dwg");
    std::fs::copy(root().join("fixtures/formats/v1/dwg/mm.dwg"), &target).expect("a copy");
    let before = std::fs::read(&target).expect("the file");
    let version = kentos_dwg::version(&before).expect("a DWG");
    assert_ne!(version, DwgVersion::AC1014);
    let mut s = Session::open(&target).expect("opens");
    assert_eq!(s.summary()["path"], target.display().to_string());
    let layer = s.summary()["activeLayer"].as_str().unwrap().to_owned();
    let done = s
        .run(
            "cad.point.create",
            None,
            Op::Execute,
            json!({"layerId": layer, "p": {"x": 1.0, "y": 2.0}}),
        )
        .expect("runs");
    assert_eq!(done["status"], "completed", "{done}");
    s.save(None).expect("saves into its own file");
    let after = std::fs::read(&target).expect("the file");
    assert_eq!(kentos_dwg::version(&after), Ok(version));
    assert_eq!(
        std::fs::read(kentos_headless::cad_save::backup_path(&target)).expect("the .bak"),
        before
    );
    // Changed by another program meanwhile: what it did there is not lost.
    std::fs::write(&target, &before).expect("another program's");
    let refused = s.save(None).expect_err("not the file it stands on");
    assert_eq!(refused.code, "source_overwrite");
    assert_eq!(std::fs::read(&target).expect("the file"), before);
    let _ = std::fs::remove_dir_all(dir);
}

/// A file that had to be written whole loses what KentOS does not read of it: the one it replaced stays apart, and the
/// saves after it do not write over that copy (docs/adr/9516).
#[test]
fn the_original_of_a_file_written_whole_outlives_the_next_saves() {
    use kentos_domain::file_base::FileBase;
    use kentos_headless::cad_save::{REWRITTEN, backup_path, original_path, write};
    let dir = scratch("cad-keep-original");
    let target = dir.join("konut.dwg");
    std::fs::copy(root().join("fixtures/formats/v1/dwg/mm.dwg"), &target).expect("a copy");
    let original = std::fs::read(&target).expect("the file");
    let mut doc = open(&target, &original).expect("opens").document;
    let was = doc.file_base().expect("stands on its file").clone();
    // Nothing is known of which record is which object: the difference cannot go into the file.
    doc.set_file_base(Some(FileBase::new(
        was.bytes.clone(),
        was.dwg,
        was.folder.clone(),
        &was.document,
        Default::default(),
    )));
    let slot = doc
        .entities()
        .next()
        .map(|e| Slot(e.base().id))
        .expect("an object");
    assert_eq!(doc.remove(&[slot]), 1);
    let file = CadFile::for_drawing(&doc, &target).expect("a DWG");

    let first = write(&doc, &target, file).expect("written whole");
    assert!(first.report.notes.iter().any(|n| n.what == REWRITTEN));
    let kept = original_path(&target, 1);
    assert_eq!(std::fs::read(&kept).expect("the original"), original);
    assert!(!backup_path(&target).exists());
    doc.set_file_base(first.base);
    let own = std::fs::read(&target).expect("the file");
    for _ in 0..2 {
        let next = write(&doc, &target, file).expect("saves again");
        assert!(!next.report.notes.iter().any(|n| n.what == REWRITTEN));
        doc.set_file_base(next.base);
    }
    assert_eq!(std::fs::read(&kept).expect("the original"), original);
    assert!(backup_path(&target).exists() && !original_path(&target, 2).exists());

    // Another file written whole under the same name has a copy of its own.
    assert_ne!(own, original);
    let again = kentos_headless::cad_save::Made {
        bytes: Arc::new(own.clone()),
        report: first.report,
        base: None,
    };
    std::fs::write(&target, b"another program's").expect("the file");
    for _ in 0..2 {
        again.keep_backup(&target).expect("kept");
    }
    assert_eq!(
        std::fs::read(original_path(&target, 2)).expect("the second"),
        b"another program's"
    );
    assert!(!original_path(&target, 3).exists());
    assert_eq!(std::fs::read(&kept).expect("the original"), original);
    let _ = std::fs::remove_dir_all(dir);
}
