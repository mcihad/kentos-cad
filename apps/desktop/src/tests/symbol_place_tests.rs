//! Sembol yerleştir in the window (usage review G30-38, docs/adr/9377): the ribbon's Sembol yerleştir opens Stil
//! yöneticisi to pick a point symbol while none is chosen, the choice starts the tool, and each click places the
//! symbol at its own size and turn; drawn so, a 3 mm tree and a 6 mm one side by side. `screens` draws them into
//! `.run/gui-evidence/kullanim-9377/`.

use iced::Size;
use kentos_commands::Entity;
use kentos_ui::snapshot::Snapshot;

use crate::app::{App, Message};
use crate::style::manager::{Event as ManagerEvent, PickTarget};

const TREE: &str = "genel.nokta.doga.agac";
const EMPTY: &str = include_str!("../../../../fixtures/interaction/v1/empty.kcad");

/// An empty CAD drawing at 1:1000 on screen.
fn empty_app() -> App {
    let (mut app, _) = App::boot(None);
    let snapshot = kentos_commands::DocumentSnapshotV1::from_json(EMPTY).expect("reads");
    let doc = crate::document::Document::new(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    crate::files_testing::make_cad(&mut app);
    app
}

fn sm(app: &mut App, e: ManagerEvent) {
    let _ = app.update(Message::Cad(crate::cad::Event::StyleManager(Box::new(e))));
}

fn placed(app: &App) -> Vec<Entity> {
    app.document
        .as_ref()
        .expect("a drawing")
        .model
        .entities()
        .cloned()
        .collect()
}

#[test]
fn the_ribbon_s_button_picks_a_symbol_and_the_tool_places_it() {
    let mut app = empty_app();
    assert!(app.memory.symbol_place.symbol.as_str().is_empty());
    let _ = app.update(Message::Run("tool.symbolPlace"));
    let pick = app
        .cad
        .styles
        .manager
        .as_ref()
        .and_then(|m| m.pick.clone())
        .expect("Stil yöneticisi picks");
    assert_eq!(pick.target, PickTarget::Place);
    sm(&mut app, ManagerEvent::Press(TREE.into()));
    sm(&mut app, ManagerEvent::Choose);
    assert!(app.cad.styles.manager.is_none());
    assert_eq!(app.memory.symbol_place.symbol.as_str(), TREE);
    assert_eq!(app.session.tool_id(), kentos_interaction::symbol_place::ID);
    // Typed as the command line takes it: the size, the turn and a point.
    for typed in ["B", "3", "Ç", "30", "487010,4420010"] {
        app.command_input = typed.into();
        let _ = app.update(Message::CommandSubmitted);
    }
    let all = placed(&app);
    let Some(Entity::Point(p)) = all.last() else {
        panic!("a point: {all:?}");
    };
    assert_eq!(p.base.symbol.as_deref(), Some(TREE));
    let place = p.base.look.symbol_place.expect("its own size");
    assert_eq!((place.size, place.angle), (3.0, 30.0));
    // A second time the button goes straight to the tool with the symbol it had.
    let _ = app.update(Message::Run("tool.cancel"));
    let _ = app.update(Message::Run("tool.symbolPlace"));
    assert!(app.cad.styles.manager.is_none());
    assert_eq!(app.session.tool_id(), kentos_interaction::symbol_place::ID);
}

/// The pictures: the picker on the trees, and the drawing with trees of two sizes and turns, poles at their real size
/// and a tree as a drawing, the Ekle tab open on its Sembol panel.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib symbol_place_tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::drawing_fonts::load();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/kullanim-9377");
    std::fs::create_dir_all(&out).expect("a folder");
    let mut update = |app: &mut App, m| {
        let _ = app.update(m);
    };
    for (theme, size) in [("light", Size::new(1440.0, 900.0)), ("dark", Size::new(1280.0, 800.0))] {
        let save = |snapshot: &mut Snapshot, app: &App, name: &str| {
            let file = out.join(format!("{name}-{theme}.png"));
            snapshot.render(app.view(), &app.theme()).save(&file).expect("writes");
            println!("{}", file.display());
        };
        let mut app = empty_app();
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let _ = app.update(Message::Run("tool.symbolPlace"));
        sm(&mut app, ManagerEvent::Search("ağaç".into()));
        sm(&mut app, ManagerEvent::Press(TREE.into()));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        save(&mut snapshot, &app, "01-sembol-kitapligi");

        let mut app = empty_app();
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let place = |app: &mut App, symbol: &str, at: [f64; 2], size: f64, extra: serde_json::Value| {
            let mut input = serde_json::json!({
                "layerId": "cizim", "symbol": symbol, "at": [{"x": at[0], "y": at[1]}], "size": size
            });
            if let (Some(o), Some(e)) = (input.as_object_mut(), extra.as_object()) {
                o.extend(e.clone());
            }
            crate::files_testing::command(app, "cad.symbols.place", input);
        };
        let (x, y) = (487_000.0, 4_420_000.0);
        place(&mut app, TREE, [x, y], 3.0, serde_json::json!({"angle": 30.0}));
        place(&mut app, TREE, [x + 12.0, y], 6.0, serde_json::json!({}));
        place(&mut app, "genel.nokta.altyapi.elektrik-diregi", [x, y - 12.0], 2.5, serde_json::json!({"unit": "world"}));
        place(&mut app, "genel.nokta.altyapi.elektrik-diregi", [x + 12.0, y - 12.0], 2.5,
            serde_json::json!({"unit": "world", "angle": -45.0}));
        place(&mut app, TREE, [x + 24.0, y - 6.0], 8.0, serde_json::json!({"as": "drawing"}));
        // The symbols whole, with room round them (the drawing's extents are their points').
        app.zoom_to_bounds(&kentos_commands::Bounds {
            min_x: x - 15.0,
            min_y: y - 25.0,
            max_x: x + 40.0,
            max_y: y + 15.0,
        });
        let _ = app.update(Message::RibbonTab("insert"));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        save(&mut snapshot, &app, "02-semboller");
    }
}
