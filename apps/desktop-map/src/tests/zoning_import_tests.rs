//! An imported NCZ plan's zoning signs in the window (usage review G30-43, docs/adr/9379): its settlements and
//! constructions come in as the system library's MPYY signs, and with the zoning profile's decision layer the import's
//! end binds them to the decision area they stand in; a KAKS written on a sign then goes to the area, which the zoning
//! check reads. `screens` draws the imported plan with its bound signs into `.run/gui-evidence/kullanim-9379/`.

use std::path::PathBuf;

use iced::Size;
use kentos_domain::Slot;
use kentos_launch::Module;
use kentos_native_application::zoning_signs;
use kentos_ui::snapshot::Snapshot;
use serde_json::json;

use crate::app::{App, Message};
use crate::properties::{Event as Properties, Field};

/// The NCZ fixture's smart objects stand 1000 m east and north of its origin.
const E: f64 = 421_000.0 + 1000.0;
const N: f64 = 4_448_000.0 + 1000.0;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/formats/v1/ncz/07-akilli-nesneler.ncz")
}

/// A Harita drawing with the zoning profile and one decision area over the plan's settlements and constructions (its
/// slot), the plan imported into it.
fn imported() -> (App, Slot) {
    let mut app = crate::files_testing::app_with_drawing();
    app.program = Some(Module::Map);
    crate::files_testing::make_cad(&mut app);
    crate::files_testing::command(
        &mut app,
        "cad.profiles.apply",
        json!({ "name": "imar-plani" }),
    );
    let layer = {
        let model = &app.document.as_ref().expect("a drawing").model;
        zoning_signs::decision_layer_of(model).expect("the decision layer")
    };
    let made = crate::files_testing::command(
        &mut app,
        "cad.polygon.create",
        json!({ "layerId": layer, "pts": [
            { "x": E - 20.0, "y": N - 45.0 }, { "x": E + 80.0, "y": N - 45.0 },
            { "x": E + 80.0, "y": N + 15.0 }, { "x": E - 20.0, "y": N + 15.0 }
        ] }),
    );
    let area = Slot(made["output"]["id"].as_u64().expect("its id") as u32);
    crate::files_testing::import_drawing(&mut app, "file.import.ncz", fixture());
    (app, area)
}

/// The drawing's zoning signs.
fn signs(app: &App) -> Vec<Slot> {
    let model = &app.document.as_ref().expect("a drawing").model;
    model
        .entities()
        .filter(|e| {
            e.base()
                .symbol
                .as_deref()
                .is_some_and(|s| s.starts_with("mpyy.uip.yapi-duzeni."))
        })
        .map(|e| Slot(e.base().id))
        .collect()
}

fn attr(app: &App, slot: Slot, key: &str) -> Option<String> {
    app.document
        .as_ref()
        .and_then(|d| d.model.get(slot))
        .and_then(|e| e.base().attrs.get(key).cloned())
}

#[test]
fn an_imported_plan_s_signs_are_bound_to_the_decision_area_they_stand_in() {
    let (mut app, area) = imported();
    let model = &app.document.as_ref().expect("a drawing").model;
    let uid = model.uid(area).expect("the area's id").into_bytes();
    let signs = signs(&app);
    assert_eq!(
        signs.len(),
        7,
        "three settlements, the constructions' four signs (TAKS/KAKS one sign, docs/adr/9399)"
    );
    assert!(
        signs.iter().all(|s| model
            .get(*s)
            .and_then(|e| e.base().look.symbol_of)
            .map(|i| i.0)
            == Some(uid)),
        "every sign reads the area"
    );
    // The first sign's values fill the area's empty fields; another sign's different value is kept from it.
    for (key, value) in [
        ("Nizam", "A"),
        ("KatAdedi", "3"),
        ("OnCekme", "5"),
        ("YanCekme", "3"),
        ("ArkaCekme", "4"),
        ("TAKS", "0.30"),
        ("KAKS", "0.90"),
        ("Hmax", "12.50"),
        // The least ratios too (docs/adr/9384).
        ("EnAzTAKS", "0.30"),
        ("EnAzKAKS", "0.65"),
    ] {
        assert_eq!(attr(&app, area, key).as_deref(), Some(value), "{key}");
    }
    assert!(
        crate::files_testing::last_said(&app)
            .starts_with("Sembolleri bağla: 10 imar sembolünden 7 tanesi karar alanına bağlandı, alanlara 10 değer yazıldı; 3 sembol hiçbir karar alanının içinde değil"),
        "{}",
        crate::files_testing::last_said(&app)
    );
    // KAKS written on a sign is the area's: every sign says it, the zoning check reads it.
    let kaks = signs
        .iter()
        .copied()
        .find(|s| {
            app.document
                .as_ref()
                .and_then(|d| d.model.get(*s))
                .and_then(|e| e.base().symbol.as_deref())
                == Some("mpyy.uip.yapi-duzeni.taks-kaks")
        })
        .expect("a TAKS/KAKS sign");
    app.properties_event(Properties::Commit(
        Field::Attribute(kaks, "KAKS".into()),
        "1.20".into(),
    ));
    assert_eq!(attr(&app, area, "KAKS").as_deref(), Some("1.20"));
    assert!(
        signs
            .iter()
            .all(|s| attr(&app, *s, "KAKS").as_deref() == Some("1.20"))
    );
    let checked = crate::files_testing::command(&mut app, "cad.zoning.check", json!({}));
    let unbound: Vec<&serde_json::Value> = checked["output"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter(|f| f["kind"] == "symbolUnbound")
        .collect();
    assert!(unbound.is_empty(), "{unbound:?}");
    // Undo: the KAKS, then the binding (the signs' own values again), then the import.
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!(attr(&app, area, "KAKS").as_deref(), Some("0.90"));
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!(attr(&app, area, "KAKS"), None);
    assert_eq!(attr(&app, signs[0], "Nizam").as_deref(), Some("A"));
    let _ = app.update(Message::Run("edit.undo"));
    assert!(self::signs(&app).is_empty());
}

/// Docs/adr/9384: the plan's function name standing in a closed area of the plan makes a decision area of it when
/// Bağla runs, its use the name as written (no code of the profile's list says it), the name bound to it.
#[test]
fn a_function_name_in_a_closed_area_makes_a_decision_area() {
    let (mut app, _) = imported();
    let model = &app.document.as_ref().expect("a drawing").model;
    let (name, at) = model
        .entities()
        .find_map(|e| match e {
            kentos_commands::Entity::Point(p)
                if p.base.symbol.as_deref() == Some("genel.nokta.imar.fonksiyon-adi") =>
            {
                Some((Slot(p.base.id), p.p))
            }
            _ => None,
        })
        .expect("the function's name");
    // The closed area on the plan's own layer, the function name's.
    let layer = model.get(name).expect("the name").base().layer_id.clone();
    let decisions = |app: &App| {
        let model = &app.document.as_ref().expect("a drawing").model;
        let layer = zoning_signs::decision_layer_of(model).expect("the decision layer");
        model.by_layer(&layer).count()
    };
    let before = decisions(&app);
    crate::files_testing::command(
        &mut app,
        "cad.polygon.create",
        json!({ "layerId": layer, "pts": [
            { "x": at.x - 30.0, "y": at.y - 20.0 }, { "x": at.x + 30.0, "y": at.y - 20.0 },
            { "x": at.x + 30.0, "y": at.y + 20.0 }, { "x": at.x - 30.0, "y": at.y + 20.0 }
        ] }),
    );
    let _ = app.update(Message::Run("zoning.bindSymbols"));
    assert_eq!(
        decisions(&app),
        before + 1,
        "{}",
        crate::files_testing::last_said(&app)
    );
    assert!(
        crate::files_testing::last_said(&app).contains("1 fonksiyon alanından karar alanı kuruldu"),
        "{}",
        crate::files_testing::last_said(&app)
    );
    let model = &app.document.as_ref().expect("a drawing").model;
    let of = model
        .get(name)
        .and_then(|e| e.base().look.symbol_of)
        .expect("bound");
    let area = model
        .slot_of(kentos_domain::Uuid::from_bytes(of.0))
        .expect("the area");
    assert_eq!(
        attr(&app, area, "Kullanim").as_deref(),
        Some("TEKNOLOJİ GELİŞTİRME BÖLGESİ")
    );
}

#[test]
#[ignore = "pictures: cargo test -p kentos-desktop-map --lib zoning_import_tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::drawing_fonts::load();
    let out =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/kullanim-9379");
    std::fs::create_dir_all(&out).expect("a folder");
    let mut update = |app: &mut App, m| {
        let _ = app.update(m);
    };
    for (theme, size) in [
        ("light", Size::new(1440.0, 900.0)),
        ("dark", Size::new(1280.0, 800.0)),
    ] {
        let (mut app, _) = imported();
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        // The drawing area's size before the view is framed (the window's less the ribbon and the panels).
        let _ = app.update(Message::Viewport(crate::viewport::Event::Resized(
            iced::Rectangle::new(
                iced::Point::ORIGIN,
                Size::new(size.width - 312.0, size.height - 240.0),
            ),
        )));
        app.zoom_to_bounds(&kentos_commands::Bounds {
            min_x: E - 25.0,
            min_y: N - 50.0,
            max_x: E + 85.0,
            max_y: N + 20.0,
        });
        let _ = app.update(Message::RibbonTab("plan"));
        let first = signs(&app)[0];
        app.selection.set([first]);
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join(format!("01-ncz-imar-isaretleri-{theme}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes");
        println!("{}", file.display());
    }
}
