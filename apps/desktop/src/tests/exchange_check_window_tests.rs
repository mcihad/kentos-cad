//! Dışa aktarma kaybı denetimi (exchange_check_window.rs, docs/adr/1660) on fixtures/exchange/v1/devir.json: the DXF trip
//! loses the measures; a tolerance that is no number is said; Kayıplıları seç selects the objects the losses name;
//! nothing is written to the drawing. And its pictures.

use crate::app::{App, Message};
use crate::exchange_check_window::Event as X;

fn opened() -> App {
    let snapshot: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_str(include_str!("../../../../fixtures/exchange/v1/devir.json"))
            .expect("reads");
    let (mut app, _) = App::boot(None);
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

#[test]
fn a_dxf_trip() {
    let mut app = opened();
    let revision = app.document.as_ref().map(|d| d.model.revision());
    let _ = app.update(Message::Run("file.exchangeCheck"));
    assert!(app.shows(&crate::exchange_check_window::WINDOW));
    assert!(app.exchange_check.answer.is_none(), "Denetle runs it");
    let _ = app.update(crate::exchange_check_window::msg(X::Run));
    let r = app
        .exchange_check
        .answer
        .clone()
        .expect("an answer")
        .expect("checked");
    assert!(r.losses.iter().any(|l| l.kind == "identityLost"), "{:?}", r.losses);
    let _ = app.update(crate::exchange_check_window::msg(X::Select));
    assert_eq!(app.dialog, None);
    assert!(!app.selection.ids().is_empty());
    assert_eq!(
        app.document.as_ref().map(|d| d.model.revision()),
        revision,
        "nothing written"
    );
}

#[test]
fn a_tolerance_that_is_no_number_is_said() {
    let mut app = opened();
    let _ = app.update(Message::Run("file.exchangeCheck"));
    let _ = app.update(crate::exchange_check_window::msg(X::Tolerance("bir".into())));
    let _ = app.update(crate::exchange_check_window::msg(X::Run));
    assert_eq!(
        app.exchange_check.answer,
        Some(Err("Tolerans “bir” bir sayı değil.".into()))
    );
}

/// `.run/gui-evidence/aktarma-kaybi-1660/`:
///
/// ```text
/// cargo test -p kentos-desktop --lib exchange_check_window_tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/aktarma-kaybi-1660");
    std::fs::create_dir_all(&out).expect("a folder");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik-genis"),
        ("dark", Size::new(1100.0, 760.0), "koyu-dar"),
    ] {
        let mut app = opened();
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let _ = app.update(Message::Run("view.zoomExtents"));
        let _ = app.update(Message::Run("file.exchangeCheck"));
        let _ = app.update(crate::exchange_check_window::msg(X::Run));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, m: Message| {
            let _ = app.update(m);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join(format!("1-dxf-{name}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes");
        println!("{}", file.display());
    }
}
