//! Veri çıkarımı (tables/extract.rs, docs/adr/1030 §8): the window says the shared case's recipe, previews the rows
//! `cad.extract.run` gives without writing, keeps a recipe in a file and reads it back, and places the table through
//! `cad.extract.table`; the pictures for the owner (`screens`).

use std::path::PathBuf;

use crate::app::{App, Message};
use crate::tables::extract::{Col, Event as X};

/// The shared cases, their drawings named as the files the program reads.
fn cases() -> serde_json::Value {
    let text = include_str!("../../../../fixtures/commands/v1/cad.extract.run.json");
    serde_json::from_str(&text.replace(".kcad", ".dxf")).expect("cases")
}

/// The shared cases' folder, its sample drawings written as DXF.
fn folder() -> PathBuf {
    static FOLDER: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    FOLDER
        .get_or_init(|| {
            let samples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/commands/v1/extract");
            let folder = crate::files_testing::scratch("veri-cikarimi");
            for entry in std::fs::read_dir(samples).expect("the samples").flatten() {
                let path = entry.path();
                let from = if path.extension().is_some_and(|e| e == "kcad") {
                    crate::files_testing::drawing_file(&path)
                } else {
                    path
                };
                std::fs::copy(&from, folder.join(from.file_name().expect("a name"))).expect("copied");
            }
            folder
        })
        .clone()
}

/// The shared cases' open drawing, as if saved beside kat2.dxf and aciklama.csv.
fn extract_app() -> App {
    let (mut app, _) = App::boot(None);
    let text = cases()["setup"].to_string().replace(
        "$fixture:commands/v1/extract",
        &folder().display().to_string(),
    );
    let snapshot: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_str(&text).expect("the drawing reads");
    let doc = crate::document::Document::from_v2(snapshot, Some(folder().join("kat1.dxf")))
        .expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

fn send(app: &mut App, e: X) {
    let _ = app.update(crate::tables::extract::msg(e));
}

/// The parts list of the shared case: two drawings, nested blocks, external references, a description table.
fn parts(app: &mut App) {
    let _ = app.update(Message::Run("table.extract"));
    send(app, X::Name("Mobilya listesi".into()));
    send(app, X::Drawings("kat2.dxf".into()));
    send(app, X::Xrefs(true));
    send(app, X::Column(Col::Attribute, true));
    send(app, X::Tag("KOD".into()));
    send(app, X::Column(Col::Joined, true));
    send(app, X::JoinPath("aciklama.csv".into()));
    send(app, X::JoinKey("Blok".into()));
    send(app, X::JoinFields("Açıklama, Birim fiyat".into()));
}

#[test]
fn the_window_previews_the_shared_recipe_without_writing_and_places_its_table() {
    let mut app = extract_app();
    let before = app
        .document
        .as_ref()
        .expect("a drawing")
        .model
        .revision()
        .to_string();
    parts(&mut app);
    assert!(app.shows(&crate::tables::extract::WINDOW));
    let x = app.cad.extract.as_ref().expect("open");
    let out = x
        .result
        .as_ref()
        .expect("a preview")
        .as_ref()
        .expect("rows");
    let cases = cases();
    let want = &cases["cases"][0]["steps"][0]["result"]["output"];
    let rows: Vec<Vec<String>> = out.rows.iter().map(|r| r.cells.clone()).collect();
    let wanted: Vec<Vec<String>> = want["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|r| {
            r["cells"]
                .as_array()
                .expect("cells")
                .iter()
                .map(|c| c.as_str().unwrap_or("").to_owned())
                .collect()
        })
        .collect();
    assert_eq!(rows, wanted, "the window's recipe is the shared case's");
    assert_eq!(out.total.as_ref().expect("a total")[4], "31");
    assert_eq!(
        app.document
            .as_ref()
            .expect("a drawing")
            .model
            .revision()
            .to_string(),
        before,
        "a preview writes nothing"
    );
    // A recipe file reads back as the window wrote it.
    let recipe = app.cad.extract.as_ref().expect("open").recipe();
    let text = kentos_formats::extract::recipe_file(&recipe);
    let mut other = crate::tables::extract::Extract::default();
    other.take(&kentos_formats::extract::read_recipe_file(&text).expect("reads"));
    assert_eq!(other.recipe(), recipe);
    // Tabloyu yerleştir: the window closes and the placement runs.
    send(&mut app, X::Depth("1.5".into()));
    send(&mut app, X::Place);
    assert!(app.dialog.is_none());
}

/// A drawing of more than `PREVIEW_INLINE` lines: the preview runs on its own thread (the window keeps its rows and
/// says how far it is), Durdur stops it and says so, an older thread's answer is dropped and the newest is kept
/// (docs/adr/1131 §3).
#[test]
fn a_large_drawing_previews_on_its_own_thread_and_durdur_stops_it() {
    use crate::tables::extract::PREVIEW_INLINE;
    use crate::tools_scenes::{E, N, Objects, open_edited};
    let (mut app, _) = App::boot(None);
    let mut o = Objects::new();
    for k in 0..=PREVIEW_INLINE {
        let y = N + k as f64;
        o.push("cizim", serde_json::json!({ "kind": "line", "a": { "x": E, "y": y }, "b": { "x": E + 2.0, "y": y } }));
    }
    open_edited(&mut app, o, |_| {});
    let _ = app.update(Message::Run("table.extract"));
    send(&mut app, X::Kind("line", true));
    let x = app.cad.extract.as_ref().expect("open");
    let (generation, watch) = x.running.clone().expect("on its own thread");
    assert!(x.result.is_none(), "nothing yet");
    send(&mut app, X::Stop);
    let x = app.cad.extract.as_ref().expect("open");
    assert!(x.running.is_none());
    assert!(watch.stop.load(std::sync::atomic::Ordering::Relaxed), "the thread is told to stop");
    assert!(x.result.as_ref().is_some_and(|r| r.as_ref().is_err_and(|e| e.contains("durduruldu"))));
    // Its answer, coming late, is not the window's any more; the next preview's is.
    send(&mut app, X::Total(true));
    let newest = app.cad.extract.as_ref().and_then(|x| x.running.clone()).expect("a new preview").0;
    assert!(newest > generation);
    let late = Box::new(Some((kentos_commands::CommandResult::Cancelled, std::time::Duration::ZERO)));
    send(&mut app, X::Previewed(generation, late));
    assert!(app.cad.extract.as_ref().is_some_and(|x| x.running.is_some()), "an older answer is dropped");
    let doc = app.document.as_ref().expect("a drawing");
    let input = kentos_commands::ExtractRun {
        recipe: Some(app.cad.extract.as_ref().expect("open").recipe()),
        table: None,
        base: None,
        drawing_path: None,
        expected_revision: None,
    };
    let answer = kentos_native_application::extract_run::plan_in(&doc.model, &input);
    send(&mut app, X::Previewed(newest, Box::new(Some((answer, std::time::Duration::from_millis(5))))));
    let x = app.cad.extract.as_ref().expect("open");
    assert!(x.running.is_none());
    let out = x.result.clone().expect("an answer").expect("rows");
    assert_eq!(out.occurrences as usize, PREVIEW_INLINE + 1, "every line, once");
}

/// The window with the parts list, the placed table broken into parts with its heading again, wide and narrow, light
/// and dark; `.run/gui-evidence/cad-adv-13/`:
///
/// ```text
/// cargo test -p kentos-desktop --lib extract_window_tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/cad-adv-13");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let themed = |theme: &str| {
        let mut app = extract_app();
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        app
    };
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik-genis"),
        ("dark", Size::new(1100.0, 650.0), "koyu-dar"),
    ] {
        let shot = |snapshot: &mut Snapshot, app: &mut App, file: &str| {
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(app, App::view, &mut update);
            let file = out.join(format!("cad-adv-13-{file}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        // The parts list's window, then its table placed in parts, its heading atop each (one renderer: the drawing's
        // lines are uploaded while the window was shown).
        let mut app = themed(theme);
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        parts(&mut app);
        shot(&mut snapshot, &mut app, "pencere");
        send(&mut app, X::Close);
        let doc = app.document.as_mut().expect("a drawing");
        let recipe = app.cad.extract.as_ref().expect("the window's").recipe();
        let input = serde_json::json!({
            "recipe": recipe, "at": {"x": 26.0, "y": 6.0}, "height": 0.35,
            "breaks": {"height": 2.6, "gap": 1.0}, "base": folder().display().to_string(),
        });
        let answer = kentos_native_application::registry::run(
            &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
            "cad.extract.table",
            kentos_commands::CallOp::Execute,
            input,
        )
        .expect("runs");
        assert_eq!(answer["status"], "completed", "{answer}");
        let _ = app.update(Message::Run("view.zoomExtents"));
        shot(&mut snapshot, &mut app, "tablo-parcalar");
        // The metraj in a window of its own, its recipe as a recipe file gives it before the window opens: wall
        // lengths, the dimensions' measure apart from the override's words, a weight per metre.
        let mut app = themed(theme);
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let metraj = crate::tables::extract::Extract {
            name: "Metraj".into(),
            kinds: vec!["line", "dimension"],
            layers: "Duvar, Ölçü".into(),
            columns: vec![
                Col::Layer,
                Col::Kind,
                Col::Length,
                Col::Measured,
                Col::Shown,
                Col::Overridden,
                Col::Computed,
            ],
            factor: "7.5".into(),
            unit: "kg".into(),
            sort: false,
            ..Default::default()
        };
        app.cad.extract = Some(metraj);
        let _ = app.update(Message::Run("table.extract"));
        shot(&mut snapshot, &mut app, "metraj");
    }
}
