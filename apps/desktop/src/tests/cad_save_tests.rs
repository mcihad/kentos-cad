//! Kaydet as a DWG and a DXF in the window (docs/adr/9501): the drawing goes to its file with its KentOS document and
//! opens again as its own; a failing disk or a stop leaves the file that was there; another program's drawing is
//! asked a file of its own.
use std::io::ErrorKind;
use std::path::Path;

use crate::app::{App, Message, Picker};
use crate::document::{Document, with_kind};
use crate::files_testing::{app_with_drawing, drive, last_said, scratch};
use crate::saving::{Event, Fault, Faults};

fn edit(app: &mut App) {
    let layer = app.document.as_ref().expect("a drawing").layers()[0]
        .id
        .clone();
    let _ = app.update(Message::LayerLocked(layer));
    assert!(app.document.as_ref().expect("a drawing").dirty());
}

fn save(app: &mut App) {
    let task = app.update(Message::Run("file.save"));
    drive(app, task);
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("a folder")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

#[test]
fn a_drawing_is_saved_to_a_dwg_and_opens_as_its_own() {
    let dir = scratch("cad-save");
    for name in ["plan.dwg", "plan.dxf"] {
        let path = dir.join(name);
        let mut app = app_with_drawing();
        app.picker = Picker::File(path.clone());
        edit(&mut app);
        save(&mut app);
        let doc = app.document.as_ref().expect("a drawing");
        assert!(!doc.dirty(), "{}", last_said(&app));
        assert_eq!(doc.path.as_deref(), Some(path.as_path()));
        let was = doc.model.to_snapshot_v2();
        // Its own file: on its path, saved, the same document but for the level state a save adds.
        let back = Document::read(&path).expect("opens");
        assert_eq!(back.path.as_deref(), Some(path.as_path()));
        assert!(!back.dirty() && back.source.is_none());
        let now = back.model.to_snapshot_v2();
        assert_eq!(now.entities, was.entities);
        assert_eq!(now.layers, was.layers);
        // Saved again over itself, without a question; the version before stays beside it.
        let first = std::fs::read(&path).expect("the file");
        app.picker = Picker::Dialog;
        edit(&mut app);
        save(&mut app);
        assert!(
            !app.document.as_ref().expect("a drawing").dirty(),
            "{}",
            last_said(&app)
        );
        assert!(std::fs::read(dir.join(format!("{name}.bak"))).expect("the .bak") == first);
    }
    assert_eq!(
        names(&dir),
        ["plan.dwg", "plan.dwg.bak", "plan.dxf", "plan.dxf.bak"]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_failing_disk_and_a_stop_leave_the_cad_file_that_was_there() {
    let dir = scratch("cad-save-fails");
    let path = dir.join("plan.dxf");
    let mut app = app_with_drawing();
    app.picker = Picker::File(path.clone());
    edit(&mut app);
    save(&mut app);
    let good = std::fs::read(&path).expect("the file");
    for fault in [Fault::Create, Fault::Write, Fault::Sync, Fault::Rename] {
        app.save_faults = Faults {
            fail: Some((fault, ErrorKind::StorageFull)),
            ..Faults::NONE
        };
        edit(&mut app);
        save(&mut app);
        assert!(app.document.as_ref().expect("a drawing").dirty());
        assert!(
            last_said(&app).contains("diskte yer kalmadı"),
            "{}",
            last_said(&app)
        );
        assert!(std::fs::read(&path).expect("the file") == good, "{fault:?}");
        assert_eq!(names(&dir), ["plan.dxf", "plan.dxf.bak"], "{fault:?}");
    }
    app.save_faults = Faults::NONE;
    let task = app.update(Message::Run("file.save"));
    let _ = app.update(Message::Saving(Event::Stop));
    drive(&mut app, task);
    assert!(app.document.as_ref().expect("a drawing").dirty());
    assert!(
        last_said(&app).contains("kaydı durduruldu; dosyaya dokunulmadı"),
        "{}",
        last_said(&app)
    );
    assert!(std::fs::read(&path).expect("the file") == good);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn another_program_s_drawing_gets_a_file_of_its_own() {
    let dir = scratch("cad-save-foreign");
    let source = dir.join("ofis.dxf");
    let bytes = include_bytes!("../../../../fixtures/formats/v1/dxf-units/mm.dxf");
    std::fs::write(&source, bytes).expect("a copy");
    let doc = Document::read(&source).expect("opens");
    assert!(doc.path.is_none() && doc.dirty());
    assert_eq!(
        doc.suggested_file(),
        (Some(dir.clone()), "ofis (KentOS).dxf".to_owned())
    );
    // Chosen all the same, the source is not replaced.
    let mut app = app_with_drawing();
    app.document = Some(doc);
    app.picker = Picker::File(source.clone());
    save(&mut app);
    assert!(app.document.as_ref().expect("a drawing").dirty());
    assert!(
        last_said(&app).contains("bu çizimin açıldığı kaynak dosya"),
        "{}",
        last_said(&app)
    );
    // Another drawing saved over it is refused too, once the file itself is read.
    let mut other = app_with_drawing();
    other.picker = Picker::File(source.clone());
    edit(&mut other);
    save(&mut other);
    assert!(
        last_said(&other).contains("başka bir programın çizimi"),
        "{}",
        last_said(&other)
    );
    assert!(std::fs::read(&source).expect("the source") == bytes);
    assert_eq!(names(&dir), ["ofis.dxf"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_name_without_a_kind_gets_the_suggested_one() {
    let given = |name: &str, suggested: &str| {
        with_kind(name.into(), suggested)
            .to_string_lossy()
            .into_owned()
    };
    assert_eq!(given("plan", "ev.dwg"), "plan.dwg");
    assert_eq!(given("A-101.v2", "ev.dxf"), "A-101.v2.dxf");
    assert_eq!(given("plan.DXF", "ev.dwg"), "plan.DXF");
    assert_eq!(given("plan.kcad", "ev.dwg"), "plan.kcad");
    // A new drawing is a DWG; one on a file keeps its kind.
    let mut app = app_with_drawing();
    let doc = app.document.as_mut().expect("a drawing");
    assert!(doc.suggested_file().1.ends_with(".dwg"));
    doc.path = Some("/tmp/x/plan.kcad".into());
    assert!(doc.suggested_file().1.ends_with(".kcad"));
}

/// “Kaydet ve kapat” whose save is refused at once must not close the drawing at a later, ordinary save.
#[test]
fn a_refused_save_forgets_the_closing_it_was_for() {
    use crate::app::Then;
    let dir = scratch("cad-save-refused-close");
    let source = dir.join("ofis.dxf");
    std::fs::write(
        &source,
        include_bytes!("../../../../fixtures/formats/v1/dxf-units/mm.dxf"),
    )
    .expect("a copy");
    let mut app = app_with_drawing();
    app.document = Some(Document::read(&source).expect("opens"));
    app.picker = Picker::File(source);
    let _ = app.leave(Then::CloseTab);
    let task = app.update(Message::DialogSave);
    drive(&mut app, task);
    assert!(app.save_then.is_none(), "forgotten");
    app.picker = Picker::File(dir.join("ofis (KentOS).dxf"));
    save(&mut app);
    let doc = app.document.as_ref().expect("still open");
    assert!(!doc.dirty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_other_programs_do_not_see_is_said_once() {
    let dir = scratch("cad-save-unseen");
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/kcad/v2/modules.kcad");
    let mut app = app_with_drawing();
    let mut doc = Document::read(&sample).expect("the sample");
    doc.path = None;
    app.document = Some(doc);
    app.picker = Picker::File(dir.join("ev.dwg"));
    let said = |app: &App| {
        app.log
            .lines()
            .filter(|l| l.text.contains("Öbür CAD programları"))
            .count()
    };
    edit(&mut app);
    save(&mut app);
    assert_eq!(said(&app), 1, "{}", last_said(&app));
    edit(&mut app);
    save(&mut app);
    assert!(!app.document.as_ref().expect("a drawing").dirty());
    assert_eq!(said(&app), 1, "not again");
    let _ = std::fs::remove_dir_all(&dir);
}
