//! Paketle's window on the desktop (docs/adr/0596 §5, 2780): it asks the open files (Devir dosyaları); its answer is the
//! input `file.package` gets, and the package made says the open files. Pictures: `teslim-devir-2780`
//! (`open_file_screens`, ignored).

use std::path::PathBuf;

use super::package::Event as P;
use super::tests::{run, send};
use super::{Event, Window};
use crate::app::App;
use crate::files_testing::scratch;

fn window(app: &App) -> &super::package::State {
    match &app.exchange {
        Some(Window::Package(s)) => s,
        _ => panic!("Paketle's window"),
    }
}

/// The exchange sample drawing (fixtures/exchange/v1/devir.json, docs/adr/1660) opened, no layer bound.
fn sample() -> App {
    let snapshot: kentos_commands::DocumentSnapshotV2 = serde_json::from_str(include_str!(
        "../../../../../fixtures/exchange/v1/devir.json"
    ))
    .expect("the sample");
    let (mut app, _) = App::boot(None);
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(crate::app::Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

/// docs/adr/2780: the window asks the open files; DXF ticked, the package made
/// carries the file and the report, and its message names it.
#[test]
fn the_window_asks_the_open_files() {
    let mut app = sample();
    run(&mut app, "file.package");
    let s = window(&app);
    assert!(s.formats.is_empty(), "no open file when it opens");
    send(
        &mut app,
        Event::Package(P::Format(kentos_commands::ExchangeFormat::Dxf)),
    );
    let out = scratch("paket-devir-pencere").join("teslim");
    let input = app.package_input(&out).expect("an input");
    let asked = input.exchange.clone().expect("the open files asked");
    assert_eq!(asked.formats, [kentos_commands::ExchangeFormat::Dxf]);
    let doc = &app.document.as_ref().expect("a drawing").model;
    let planned = kentos_headless::package::plan(doc, &input).expect("planned");
    kentos_headless::package::write(&planned).expect("packed");
    let made: Vec<&str> = planned
        .output
        .files
        .iter()
        .filter(|f| f.kind == kentos_commands::PackagedKind::Exchange)
        .map(|f| f.path.as_str())
        .collect();
    assert_eq!(made.len(), 2, "{made:?}");
    assert!(out.join("devir/devir-raporu.csv").is_file());
    let warned = planned.warnings.iter().any(|w| w.code == "export_losses");
    assert!(warned, "the open files lose the text outside DXF");
    send(
        &mut app,
        Event::Package(P::Done(Ok(Box::new((planned.output, planned.warnings))))),
    );
    let said: Vec<String> = app.log.lines().map(|l| l.text.clone()).collect();
    assert!(
        said.iter()
            .any(|l| l.contains("1 devir dosyası: DXF; kayıpları devir/devir-raporu.csv'de")),
        "{said:?}"
    );
    assert!(
        said.iter()
            .any(|l| l.contains("Devir dosyaları projenin her şeyini taşımaz")),
        "{said:?}"
    );
}

/// The open files' window and the package's message; `.run/gui-evidence/teslim-devir-2780/`:
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib exchange::package_tests::open_file_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures, run by hand"]
fn open_file_screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/teslim-devir-2780");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik-genis"),
        ("dark", Size::new(1100.0, 760.0), "koyu-dar"),
    ] {
        let mut app = sample();
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(crate::app::Message::WindowResized(size));
        let _ = app.update(crate::app::Message::Run("view.zoomExtents"));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut picture = |app: &mut App, label: &str| {
            snapshot.settle(app, App::view, &mut |app: &mut App, message| {
                let _ = app.update(message);
            });
            let path = out.join(format!("{label}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&path)
                .expect("writes the picture");
            println!("{}", path.display());
        };
        run(&mut app, "file.package");
        send(
            &mut app,
            Event::Package(P::Format(kentos_commands::ExchangeFormat::Dxf)),
        );
        picture(&mut app, "1-pencere");
        let target = scratch(&format!("paket-devir-{name}")).join("teslim");
        let input = app.package_input(&target).expect("an input");
        let doc = &app.document.as_ref().expect("a drawing").model;
        let planned = kentos_headless::package::plan(doc, &input).expect("planned");
        kentos_headless::package::write(&planned).expect("packed");
        let _ = app.update(crate::app::Message::DialogClosed);
        send(
            &mut app,
            Event::Package(P::Done(Ok(Box::new((planned.output, planned.warnings))))),
        );
        picture(&mut app, "2-ileti");
        // The report as a spreadsheet would show it, for the owner to read beside the pictures.
        let _ = std::fs::copy(
            target.join("devir/devir-raporu.csv"),
            out.join(format!("devir-raporu-{name}.csv")),
        );
    }
}

/// GIS-046 (docs/adr/1103): a package with a parcel's document not found says it is not whole: no “finds its
/// sources”, the missing file by its path with the object that keeps it and how to bind it again; one without a missing
/// file says the sources are found.
#[test]
fn a_missing_document_is_said_and_the_package_is_not_called_whole() {
    let mut app = sample();
    run(&mut app, "file.package");
    let out = scratch("paket-eksik-belge").join("teslim");
    let input = app.package_input(&out).expect("an input");
    let doc = &app.document.as_ref().expect("a drawing").model;
    let planned = kentos_headless::package::plan(doc, &input).expect("planned");
    let (uid, label) = doc
        .entities_with_uids()
        .map(|(u, e)| (u.to_string(), e.base().label.clone()))
        .next()
        .expect("an object");
    // The whole one first.
    let mut whole = planned.output.clone();
    whole.left.retain(|l| {
        !matches!(
            l.why,
            kentos_commands::LeftWhy::Missing | kentos_commands::LeftWhy::Unreadable
        )
    });
    send(
        &mut app,
        Event::Package(P::Done(Ok(Box::new((whole, Vec::new()))))),
    );
    let said: Vec<String> = app.log.lines().map(|l| l.text.clone()).collect();
    assert!(
        said.iter().any(|l| l.ends_with("kaynaklarını bulur.")),
        "{said:?}"
    );
    // A parcel's PDF missing.
    let mut missing = planned.output;
    missing.left.push(kentos_commands::PackageLeft {
        kind: kentos_commands::PackagedKind::Attachment,
        path: "belgeler/tapu-101-5.pdf".into(),
        why: kentos_commands::LeftWhy::Missing,
        at: uid,
        objects: None,
    });
    let before = app.log.lines().count();
    send(
        &mut app,
        Event::Package(P::Done(Ok(Box::new((missing, Vec::new()))))),
    );
    let said: Vec<String> = app
        .log
        .lines()
        .skip(before)
        .map(|l| l.text.clone())
        .collect();
    assert!(
        said.iter().all(|l| !l.contains("kaynaklarını bulur")),
        "{said:?}"
    );
    assert!(
        said.iter()
            .any(|l| l.contains("Paket eksik: 1 bağlı dosya")),
        "{said:?}"
    );
    let line = said
        .iter()
        .find(|l| l.starts_with("Eksik: “belgeler/tapu-101-5.pdf” bulunamadı"))
        .expect("the file said");
    if let Some(label) = label.filter(|l| !l.trim().is_empty()) {
        assert!(
            line.contains(&format!("“{}” nesnesinde", label.trim())),
            "{line}"
        );
    }
    assert!(line.contains("yeniden bağlayın"), "{line}");
}
