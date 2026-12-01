//! Donatı › Kitaplık (usage review UR-024): looking at KentOS's block library changes no drawing; a block placed from
//! it takes in its own definition alone; the whole library comes in only by its own button, one undo step.

use crate::app::{App, Message};
use crate::blocks_library::Event;
use crate::files_testing::{app_with_drawing, make_cad};

fn library(app: &mut App, e: Event) {
    let _ = app.update(Message::Cad(crate::cad::Event::BlocksPanel(crate::blocks_panel::Event::Library(e))));
}

fn blocks(app: &App) -> usize {
    app.document.as_ref().expect("a drawing").model.blocks().len()
}

#[test]
fn looking_at_the_library_changes_nothing_and_a_block_comes_in_alone() {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    let before = blocks(&app);
    let revision = app.document.as_ref().expect("a drawing").model.revision();
    let _ = app.update(Message::Run("block.library"));
    assert_eq!(blocks(&app), before, "no definition taken by looking");
    assert_eq!(app.document.as_ref().expect("a drawing").model.revision(), revision, "nothing written");
    assert!(
        app.cad.blocks_panel.library_shown && app.cad.blocks_panel.library.builtin.is_some(),
        "the library shown"
    );

    let first = crate::fixture_search::fixtures().first().expect("a fixture").name.clone();
    library(&mut app, Event::PlaceBuiltin("kentos-temel", first.clone()));
    assert_eq!(blocks(&app), before + 1, "its definition alone");
    assert!(app.document.as_ref().expect("a drawing").model.block_named(&first).is_some());
    let _ = app.update(Message::Run("tool.cancel"));

    library(&mut app, Event::TakeBuiltin);
    let all = blocks(&app);
    assert!(all > before + 1, "the whole library by its button");
    assert!(app.document.as_mut().expect("a drawing").model.undo().is_some());
    assert_eq!(blocks(&app), before + 1, "one undo step takes the library back");
}

/// UR-024's pictures (`.run/gui-evidence/kullanim-UR-024/`): Donatı › Kitaplık pressed, KentOS's blocks listed.
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn fixture_library_screens() {
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/kullanim-UR-024");
    std::fs::create_dir_all(&out).expect("a folder");
    for (theme, name) in [("light", "acik"), ("dark", "koyu")] {
        let mut app = app_with_drawing();
        let _ = app.settings.choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        make_cad(&mut app);
        app.tab = "arch";
        let _ = app.update(Message::Run("block.library"));
        let mut snapshot = kentos_ui::snapshot::Snapshot::new(iced::Size::new(1440.0, 900.0)).expect("a renderer");
        let mut update = |app: &mut App, m: Message| {
            let _ = app.update(m);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join(format!("donati-kitaplik-{name}.png"));
        snapshot.render(app.view(), &app.theme()).save(&file).expect("writes");
        println!("{}", file.display());
    }
}

/// The map signs (usage review G30-39, docs/adr/9386): a sign placed from KentOS's map library comes in alone, at its
/// size on paper at the drawing scale and Ölçekli, and keeps that size on paper when the scale changes: at 1:1000 its
/// millimetres are metres, at 1:500 half of them.
#[test]
fn a_map_sign_goes_in_at_its_paper_size_and_follows_the_drawing_scale() {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    let doc = app.document.as_mut().expect("a drawing");
    let mut settings = doc.settings().clone();
    settings.plot_scale = 1000.0;
    doc.model.set_settings(settings);
    let _ = app.update(Message::WindowResized(iced::Size::new(1440.0, 900.0)));
    assert!(app.block_libraries().contains(&"kentos-harita"), "no project: every library");
    let signs = crate::fixture_search::library_matches("kentos-harita", "");
    for name in ["Elektrik direği", "Rögar kapağı", "Yangın vanası", "Tek ağaç", "Nirengi noktası", "Hudut taşı (devlet)"] {
        assert!(signs.iter().any(|s| s.name == name), "{name} is listed");
    }
    // A sign by a word it is found by, the furniture's library not searched.
    let found = crate::fixture_search::library_matches("kentos-harita", "hidrant");
    assert_eq!(found.first().map(|s| s.name.as_str()), Some("Yangın vanası"));
    assert!(crate::fixture_search::library_matches("kentos-harita", "lavabo").is_empty());

    let before = blocks(&app);
    library(&mut app, Event::PlaceBuiltin("kentos-harita", "Elektrik direği".into()));
    assert_eq!(blocks(&app), before + 1, "its definition alone");
    assert!(app.memory.block_paper && app.memory.block_annotative, "at its size on paper, Ölçekli");
    assert_eq!(app.session.tool_id(), kentos_interaction::block_insert::ID, "Blok ekle started");

    let at = iced::Point::new(700.0, 450.0);
    for e in [
        crate::viewport::Event::Moved(at),
        crate::viewport::Event::Pressed(at),
        crate::viewport::Event::Released(at),
    ] {
        let _ = app.update(Message::Viewport(e));
    }
    let placed = |app: &App| -> Vec<kentos_commands::InsertEntity> {
        app.document
            .as_ref()
            .expect("a drawing")
            .model
            .entities()
            .filter_map(|e| match e {
                kentos_commands::Entity::Insert(i) => Some(i.clone()),
                _ => None,
            })
            .collect()
    };
    let signs = placed(&app);
    assert_eq!(signs.len(), 1, "one sign placed");
    assert_eq!(signs[0].scale, 1000.0, "a millimetre on paper is a metre at 1:1000");
    assert_eq!(signs[0].annotative.as_ref().map(|a| a.at), Some(1000.0), "tied to the drawing scale");

    let _ = app.update(Message::Run("tool.cancel"));
    crate::files_testing::command(&mut app, "cad.settings.set", serde_json::json!({ "plotScale": 500 }));
    let signs = placed(&app);
    assert_eq!(signs[0].scale, 500.0, "at 1:500 half as large on the ground");
    assert_eq!(signs[0].annotative.as_ref().map(|a| a.at), Some(500.0));
}

/// docs/adr/9386's pictures (`.run/gui-evidence/kullanim-9386/`): KentOS harita işaretleri in Kitaplık, beside the
/// signs placed at 1:1000.
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn map_sign_library_screens() {
    crate::files_testing::usage_shots("9386", "harita-isaretleri", || {
        let mut app = app_with_drawing();
        make_cad(&mut app);
        let doc = app.document.as_mut().expect("a drawing");
        let mut settings = doc.settings().clone();
        settings.plot_scale = 1000.0;
        doc.model.set_settings(settings);
        let _ = app.update(Message::WindowResized(iced::Size::new(1440.0, 900.0)));
        crate::files_testing::command(
            &mut app,
            "cad.blocks.edit",
            serde_json::json!({ "operation": "import", "name": "kentos-harita" }),
        );
        let model = &app.document.as_ref().expect("a drawing").model;
        let layer = "parsel";
        // Beside the drawing's parcel: its first corner.
        let origin = model
            .entities()
            .find_map(|e| match e {
                kentos_commands::Entity::Polygon(p) | kentos_commands::Entity::Polyline(p) => p.pts.first().copied(),
                _ => None,
            })
            .unwrap_or_else(|| model.origin());
        let names: Vec<String> = model.blocks().iter().map(|b| b.name.clone()).collect();
        for (k, name) in names.iter().enumerate() {
            let (col, row) = ((k % 6) as f64, (k / 6) as f64);
            let mut input = serde_json::json!({
                "name": name, "layerId": layer, "scale": 1000.0, "annotative": true,
                "at": { "x": origin.x + 40.0 + 12.0 * col, "y": origin.y + 30.0 - 14.0 * row },
            });
            if name.contains("noktası") {
                input["attributes"] = serde_json::json!({ "NO": format!("{}", 101 + k), "KOT": "812.45" });
            }
            crate::files_testing::command(&mut app, "cad.blocks.insert", input);
        }
        let _ = app.update(Message::Run("view.zoomExtents"));
        let _ = app.update(Message::Run("block.library"));
        library(&mut app, Event::Builtin(Some("kentos-harita")));
        app
    });
}
