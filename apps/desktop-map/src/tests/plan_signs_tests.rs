//! The plan's road width, plan note and function name signs in the window (usage review G30-41, docs/adr/9383): placed
//! in every decision area and on every road axis beside the building order and density signs, each reading its
//! object; a road axis's width written in Öznitelikler goes to its sign in the same step. `screens` draws the plan into
//! `.run/gui-evidence/kullanim-9383/`.

use iced::Size;
use kentos_domain::Slot;
use kentos_launch::Module;
use kentos_ui::snapshot::Snapshot;
use serde_json::{Value, json};

use crate::app::{App, Message};
use crate::properties::{Event as Properties, Field};

const ROAD: &str = "genel.nokta.imar.yol-genisligi";

/// The road cases' plan: a plan boundary (1), two decision areas (2: konut, 3: ticaret), three road axes (4–6).
fn opened() -> App {
    let cases: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/commands/v1/cad.zoning.symbols.place.json"
    ))
    .expect("cases");
    let setup = cases["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .find(|c| c["name"] == "Toplu: her yol aksına")
        .map(|c| c["setup"].clone())
        .expect("the roads' plan");
    let snapshot: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_value(setup).expect("reads");
    let (mut app, _) = App::boot(None);
    app.program = Some(Module::Map);
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

fn signed(app: &mut App) {
    for kind in [
        "functionName",
        "settlement",
        "taks",
        "kaks",
        "height",
        "planNote",
        "roadWidth",
    ] {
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

fn road_sign(app: &App, road: Slot) -> Slot {
    let model = &app.document.as_ref().expect("a drawing").model;
    let uid = model.uid(road).expect("the road").into_bytes();
    model
        .entities()
        .find(|e| {
            e.base().symbol.as_deref() == Some(ROAD)
                && e.base().look.symbol_of.map(|i| i.0) == Some(uid)
        })
        .map(|e| Slot(e.base().id))
        .expect("the road's sign")
}

#[test]
fn a_road_s_width_written_goes_to_its_sign() {
    let mut app = opened();
    signed(&mut app);
    let sign = road_sign(&app, Slot(4));
    assert_eq!(attr(&app, sign, "Genislik").as_deref(), Some("15"));
    // Written on the sign, it is the road axis's.
    app.properties_event(Properties::Commit(
        Field::Attribute(sign, "Genislik".into()),
        "20".into(),
    ));
    assert_eq!(attr(&app, Slot(4), "Genislik").as_deref(), Some("20"));
    assert_eq!(attr(&app, sign, "Genislik").as_deref(), Some("20"));
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!(attr(&app, Slot(4), "Genislik").as_deref(), Some("15"));
    // The function name and the plan notes read their area.
    let model = &app.document.as_ref().expect("a drawing").model;
    let names: Vec<&str> = model
        .entities()
        .filter(|e| e.base().symbol.as_deref() == Some("genel.nokta.imar.fonksiyon-adi"))
        .filter_map(|e| e.base().attrs.get("Kullanim").map(String::as_str))
        .collect();
    assert_eq!(names, ["konut", "ticaret"]);
}

#[test]
#[ignore = "pictures: cargo test -p kentos-desktop-map --lib plan_signs_tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::drawing_fonts::load();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/kullanim-9383");
    std::fs::create_dir_all(&out).expect("a folder");
    let mut update = |app: &mut App, m| {
        let _ = app.update(m);
    };
    for (theme, size) in [
        ("light", Size::new(1440.0, 900.0)),
        ("dark", Size::new(1280.0, 800.0)),
    ] {
        let mut app = opened();
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        // Each area under its plan notes.
        for (area, notes) in [(Slot(2), "1;3"), (Slot(3), "2")] {
            let uid = app
                .document
                .as_ref()
                .expect("a drawing")
                .model
                .uid(area)
                .expect("its id")
                .to_string();
            crate::files_testing::command(
                &mut app,
                "cad.entities.set",
                json!({ "uids": [uid], "operation": "attributes", "attrs": { "PlanNotlari": notes, "Hmax": "12.50" } }),
            );
        }
        signed(&mut app);
        let _ = app.update(Message::Viewport(crate::viewport::Event::Resized(
            iced::Rectangle::new(
                iced::Point::ORIGIN,
                Size::new(size.width - 312.0, size.height - 240.0),
            ),
        )));
        let (x, y) = (487_000.0, 4_420_000.0);
        app.zoom_to_bounds(&kentos_commands::Bounds {
            min_x: x - 10.0,
            min_y: y - 40.0,
            max_x: x + 220.0,
            max_y: y + 105.0,
        });
        let _ = app.update(Message::RibbonTab("plan"));
        app.selection.set([road_sign(&app, Slot(4))]);
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join(format!("01-plan-isaretleri-{theme}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes");
        println!("{}", file.display());
    }
}
