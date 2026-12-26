//! Kaydet as DWG and DXF (docs/adr/9501): every drawing of the shared `.kcad` samples saved and opened again is the
//! same document; a file another program changed opens as that program left it; a foreign file is not replaced.
use super::*;
use std::path::Path;

use kentos_headless::cad_save::{CadFile, backup_path, make};
use kentos_native_application::cad_open::{Format, open_in};
use kentos_native_application::cad_own::Kept;

fn samples() -> Vec<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/kcad/v2");
    let mut all: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("the samples")
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "kcad"))
        .collect();
    all.sort();
    assert!(all.len() > 200, "{} samples", all.len());
    all
}

/// Every sample through `file`, a few threads at a time; what went wrong, by its name.
fn sweep(file: CadFile, name: &str) -> Vec<String> {
    let all = samples();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let wrong = std::sync::Mutex::new(Vec::new());
    let one = |path: &Path| -> Result<(), String> {
        let was = Session::from_bytes(&std::fs::read(path).expect("the sample"))
            .map_err(|e| format!("açılmadı: {e}"))?;
        let snapshot = was.document().to_snapshot_v2();
        let kcad = kentos_kcad::encode(&snapshot).map_err(|e| format!("kcad: {e}"))?;
        let made = make(
            was.document(),
            kcad,
            file,
            &mut kentos_formats::watch::Quiet,
        )
        .map_err(|e| format!("yazılmadı: {e}"))?;
        let format = if file == CadFile::Dxf {
            Format::Dxf
        } else {
            Format::Dwg
        };
        let back = open_in(
            Path::new(name),
            &made.bytes,
            format,
            None,
            &mut kentos_formats::watch::Quiet,
        )
        .map_err(|e| format!("geri açılmadı: {}", e.message))?;
        if back.kept != Kept::Whole {
            return Err(format!("{:?}", back.kept));
        }
        if back.document.to_snapshot_v2() != snapshot {
            return Err("belge aynı değil".into());
        }
        Ok(())
    };
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(path) = all.get(i) else { break };
                    if let Err(e) = one(path) {
                        wrong.lock().expect("the list").push(format!(
                            "{}: {e}",
                            path.file_name().unwrap_or_default().to_string_lossy()
                        ));
                    }
                }
            });
        }
    });
    let mut wrong = wrong.into_inner().expect("the list");
    wrong.sort();
    wrong
}

#[test]
fn every_sample_saved_as_dxf_opens_the_same() {
    let wrong = sweep(CadFile::Dxf, "ornek.dxf");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_sample_saved_as_dwg_opens_the_same() {
    let wrong = sweep(
        CadFile::Dwg(kentos_commands::DwgVersion::AC1032),
        "ornek.dwg",
    );
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

fn sample(name: &str) -> Session {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/kcad/v2")
        .join(name);
    Session::from_bytes(&std::fs::read(&path).expect("the sample")).expect("the sample")
}

#[test]
fn a_saved_cad_file_is_the_drawing_s_own_and_its_last_version_stays_beside_it() {
    let dir = scratch("cad-save-own");
    for name in ["plan.dwg", "plan.dxf"] {
        let target = dir.join(name);
        let mut s = sample("arch-elements.kcad");
        let said = s.save(Some(&target)).expect("saves");
        assert!(said["report"].is_object(), "what other programs do not see");
        assert!(!backup_path(&target).exists(), "nothing was there before");
        let first = std::fs::read(&target).expect("the file");
        // Opened again it is the file's own drawing: edited, it saves over itself without a name.
        let mut again = Session::open(&target).expect("opens");
        assert_eq!(
            again.document().to_snapshot_v2(),
            s.document().to_snapshot_v2()
        );
        assert_eq!(again.summary()["path"], target.display().to_string());
        let layer = again.summary()["activeLayer"].as_str().unwrap().to_owned();
        let done = again
            .run(
                "cad.point.create",
                None,
                Op::Execute,
                json!({"layerId": layer, "p": {"x": 1.0, "y": 2.0}}),
            )
            .expect("runs");
        assert_eq!(done["status"], "completed", "{done}");
        again.save(None).expect("saves over itself");
        assert_eq!(
            std::fs::read(backup_path(&target)).expect("the .bak"),
            first,
            "the version before, whole"
        );
        assert_eq!(
            Session::open(&target)
                .expect("opens")
                .document()
                .to_snapshot_v2(),
            again.document().to_snapshot_v2()
        );
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_file_another_program_changed_opens_as_it_left_it() {
    let dir = scratch("cad-save-changed");
    let target = dir.join("plan.dxf");
    let mut s = Session::new(&kentos_headless::new_drawing(&json!({})).expect("a drawing"))
        .expect("a session");
    let layer = s.summary()["activeLayer"].as_str().unwrap().to_owned();
    let done = s
        .run(
            "cad.point.create",
            None,
            Op::Execute,
            json!({"layerId": layer, "p": {"x": 12.25, "y": 3.5}}),
        )
        .expect("runs");
    assert_eq!(done["status"], "completed", "{done}");
    s.save(Some(&target)).expect("saves");
    let text = std::fs::read_to_string(&target).expect("the file");
    assert!(text.contains("\n12.25\r\n"), "the point's own number");
    std::fs::write(&target, text.replace("\n12.25\r\n", "\n12.75\r\n")).expect("changed");
    let bytes = std::fs::read(&target).expect("the file");
    let opened = open_in(
        &target,
        &bytes,
        Format::Dxf,
        None,
        &mut kentos_formats::watch::Quiet,
    )
    .unwrap_or_else(|e| panic!("{}", e.message));
    assert_eq!(opened.kept, Kept::Changed);
    assert!(
        opened.report.notes[0]
            .reason
            .contains("başka bir programda"),
        "{:?}",
        opened.report.notes[0]
    );
    let xs: Vec<f64> = opened
        .document
        .entities()
        .filter_map(|e| match e {
            kentos_commands::Entity::Point(p) => Some(p.p.x),
            _ => None,
        })
        .collect();
    assert_eq!(xs, [12.75], "the other program's point");
    // It is a source now, not this drawing's file: a save goes elsewhere.
    let mut again = Session::open(&target).expect("opens");
    assert_eq!(again.save(None).expect_err("no file").code, "no_path");
    let refused = again.save(Some(&target)).expect_err("its source");
    assert_eq!(refused.code, "source_overwrite");
    assert_eq!(std::fs::read(&target).expect("the file"), bytes);
    let other = dir.join("yeni.dxf");
    again.save(Some(&other)).expect("saves beside it");
    again.save(None).expect("and over its own file");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn another_program_s_drawing_is_not_replaced() {
    let dir = scratch("cad-save-foreign");
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/formats/v1/dxf-units/mm.dxf");
    let target = dir.join("ofis.dxf");
    std::fs::copy(&source, &target).expect("a copy");
    let before = std::fs::read(&target).expect("the file");
    let mut s = sample("drawing.kcad");
    let refused = s.save(Some(&target)).expect_err("another program's file");
    assert_eq!(refused.code, "source_overwrite");
    assert_eq!(std::fs::read(&target).expect("the file"), before);
    assert!(!backup_path(&target).exists());
    let _ = std::fs::remove_dir_all(dir);
}

/// Another program that opens a saved DWG and saves it again changes no object but writes every record its own way:
/// here the codec's whole reading written as a new file, in another version too. The document still opens.
#[test]
fn a_file_saved_again_elsewhere_unchanged_keeps_its_document() {
    use kentos_commands::DwgVersion;
    let mut wrong = Vec::new();
    for name in [
        "arch-elements.kcad",
        "blocks.kcad",
        "dimensions.kcad",
        "drawing.kcad",
        "hatch-extras.kcad",
        "annotation.kcad",
        "sheets.kcad",
        "constraints.kcad",
    ] {
        let was = sample(name);
        let snapshot = was.document().to_snapshot_v2();
        let kcad = kentos_kcad::encode(&snapshot).expect("kcad");
        let mut quiet = kentos_formats::watch::Quiet;
        let made = make(
            was.document(),
            kcad,
            CadFile::Dwg(DwgVersion::AC1032),
            &mut quiet,
        )
        .expect("made");
        let read = kentos_dwg::bridge(&made.bytes, &mut quiet).expect("read");
        for version in [DwgVersion::AC1032, DwgVersion::AC1027, DwgVersion::AC1018] {
            let again = kentos_dwg::encode(read.dxf(), version).expect("saved again");
            let back = open_in(Path::new("x.dwg"), &again, Format::Dwg, None, &mut quiet)
                .unwrap_or_else(|e| panic!("{name}: {}", e.message));
            if back.kept != Kept::Whole || back.document.to_snapshot_v2() != snapshot {
                wrong.push(format!("{name} {version:?}: {:?}", back.kept));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// How long a save and an open take beside `.kcad`'s; run by hand in release: `cargo test --release -p kentos-headless
/// --test headless cad_save::timing -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, run by hand in release"]
fn timing() {
    use std::time::Instant;
    for count in [10_000_u32, 100_000] {
        let mut s = Session::new(&kentos_headless::new_drawing(&json!({})).expect("a drawing"))
            .expect("a session");
        let layer = s.summary()["activeLayer"].as_str().unwrap().to_owned();
        let mut snapshot = s.document().to_snapshot_v2();
        let done = s
            .run(
                "cad.line.create",
                None,
                Op::Execute,
                json!({"layerId": layer, "a": {"x": 0.0, "y": 0.0}, "b": {"x": 1.0, "y": 0.5}}),
            )
            .expect("runs");
        assert_eq!(done["status"], "completed", "{done}");
        let one = s.document().to_snapshot_v2().entities.remove(0);
        let first = s.document().to_snapshot_v2().uids[0];
        for i in 0..count {
            let mut e = one.clone();
            if let kentos_commands::Entity::Line(l) = &mut e {
                let (x, y) = (f64::from(i % 1000) * 1.25, f64::from(i / 1000) * 2.5);
                l.base.id = i + 1;
                (l.a.x, l.a.y, l.b.x, l.b.y) = (x, y, x + 1.0, y + 0.5);
            }
            snapshot.entities.push(e);
            // Any distinct UUIDv7: its first bytes the time, its last ones the object's number.
            let mut id = first;
            id.0[12..].copy_from_slice(&i.to_be_bytes());
            snapshot.uids.push(id);
        }
        let doc = kentos_domain::Document::from_snapshot_v2(snapshot).expect("a document");
        let t = Instant::now();
        let kcad = kentos_kcad::encode(&doc.to_snapshot_v2()).expect("kcad");
        println!("{count} nesne: kcad {} ms", t.elapsed().as_millis());
        for (file, format) in [
            (CadFile::Dxf, Format::Dxf),
            (
                CadFile::Dwg(kentos_commands::DwgVersion::AC1032),
                Format::Dwg,
            ),
        ] {
            let mut quiet = kentos_formats::watch::Quiet;
            let t = Instant::now();
            let made = make(&doc, kcad.clone(), file, &mut quiet).expect("made");
            let saved = t.elapsed().as_millis();
            let t = Instant::now();
            let back = open_in(Path::new("x"), &made.bytes, format, None, &mut quiet)
                .unwrap_or_else(|e| panic!("{}", e.message));
            assert_eq!(back.kept, Kept::Whole);
            println!(
                "  {file:?}: kaydet {saved} ms, aç {} ms, {} KB",
                t.elapsed().as_millis(),
                made.bytes.len() / 1000
            );
        }
    }
}
