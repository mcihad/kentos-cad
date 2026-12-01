//! İmar sembolü in the window (usage review G30-41, docs/adr/9378): signs placed in the plan's decision areas say their
//! values; KAKS written on a sign in Öznitelikler goes to its area, and every sign of the area says it in the same
//! step, back with one undo. `screens` draws the plan with its signs before and after into
//! `.run/gui-evidence/kullanim-9378/`.

use iced::Size;
use kentos_domain::Slot;
use kentos_launch::Module;
use kentos_ui::snapshot::Snapshot;
use serde_json::{Value, json};

use crate::app::{App, Message};
use crate::properties::{Event as Properties, Field};

/// The TAKS/KAKS sign, which says KAKS under TAKS (docs/adr/9399).
const KAKS: &str = "mpyy.uip.yapi-duzeni.taks-kaks";

/// The shared cases' plan: a plan boundary (1) and two decision areas (2: konut, 3: ticaret), a layer for the signs.
fn opened() -> App {
    let cases: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/commands/v1/cad.zoning.symbols.place.json"
    ))
    .expect("cases");
    let snapshot: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_value(cases["setup"].clone()).expect("reads");
    let (mut app, _) = App::boot(None);
    app.program = Some(Module::Map);
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

/// Every kind of sign in every decision area, each at its place.
fn signed(app: &mut App) {
    for kind in ["settlement", "taksKaks", "emsal", "height"] {
        crate::files_testing::command(
            app,
            "cad.zoning.symbols.place",
            json!({ "layerId": "isaret", "kind": kind }),
        );
    }
}

fn attr(app: &App, slot: Slot, key: &str) -> Option<String> {
    app.document
        .as_ref()
        .and_then(|d| d.model.get(slot))
        .and_then(|e| e.base().attrs.get(key).cloned())
}

/// The TAKS/KAKS sign of the first decision area.
fn kaks_sign(app: &App) -> Slot {
    let model = &app.document.as_ref().expect("a drawing").model;
    let area = model.uid(Slot(2)).expect("the area").into_bytes();
    model
        .entities()
        .find(|e| {
            e.base().symbol.as_deref() == Some(KAKS)
                && e.base().look.symbol_of.map(|i| i.0) == Some(area)
        })
        .map(|e| Slot(e.base().id))
        .expect("the TAKS/KAKS sign")
}

#[test]
fn kaks_written_on_a_sign_goes_to_its_area_and_every_sign_says_it() {
    let mut app = opened();
    signed(&mut app);
    let sign = kaks_sign(&app);
    assert_eq!(attr(&app, sign, "KAKS").as_deref(), Some("0.90"));
    app.properties_event(Properties::Commit(
        Field::Attribute(sign, "KAKS".into()),
        "1.20".into(),
    ));
    assert_eq!(attr(&app, Slot(2), "KAKS").as_deref(), Some("1.20"));
    assert_eq!(attr(&app, sign, "KAKS").as_deref(), Some("1.20"));
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!(attr(&app, Slot(2), "KAKS").as_deref(), Some("0.90"));
    assert_eq!(attr(&app, sign, "KAKS").as_deref(), Some("0.90"));
    // The plan check finds nothing of the signs but the empty heights (docs/adr/9383): every area that is built on has
    // one, and neither area says its Hmax, which the Yençok signs show.
    let checked = crate::files_testing::command(&mut app, "cad.zoning.check", json!({}));
    let kinds: Vec<&str> = checked["output"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["kind"].as_str())
        .filter(|k| k.starts_with("symbol"))
        .collect();
    assert_eq!(kinds, ["symbolEmpty", "symbolEmpty"]);
}

#[test]
#[ignore = "pictures: cargo test -p kentos-desktop-map --lib zoning_signs_tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::drawing_fonts::load();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/kullanim-9378");
    std::fs::create_dir_all(&out).expect("a folder");
    let mut update = |app: &mut App, m| {
        let _ = app.update(m);
    };
    for (theme, size) in [
        ("light", Size::new(1440.0, 900.0)),
        ("dark", Size::new(1280.0, 800.0)),
    ] {
        let save = |snapshot: &mut Snapshot, app: &App, name: &str| {
            let file = out.join(format!("{name}-{theme}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes");
            println!("{}", file.display());
        };
        let mut app = opened();
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        signed(&mut app);
        let (x, y) = (487_000.0, 4_420_000.0);
        app.zoom_to_bounds(&kentos_commands::Bounds {
            min_x: x - 5.0,
            min_y: y - 5.0,
            max_x: x + 205.0,
            max_y: y + 105.0,
        });
        let _ = app.update(Message::RibbonTab("plan"));
        let sign = kaks_sign(&app);
        app.selection.set([sign]);
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        save(&mut snapshot, &app, "01-imar-sembolleri");
        app.properties_event(Properties::Commit(
            Field::Attribute(sign, "KAKS".into()),
            "1.20".into(),
        ));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        save(&mut snapshot, &app, "02-kaks-1-20");
    }
}
