//! The fifth round of the 30 November review: the Görünüm tab (docs/adr/9367, 9368).
//!
//! G30-26: a line's paper width by Çizgi kalınlığının boyu: Kâğıt kalınlığı (held at the drawing scale, a step by its
//! weight zoomed out), Gerçek boy (growing with the world), Ekranda sabit; chosen from the ribbon and the settings.
//! G30-28 to G30-30: the Görünüş group's tools in sight and its launcher on its own rows, the menus offering every value
//! the settings do.

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, make_cad};

/// A CAD drawing with two long lines, 0.35 and 0.70 mm, side by side.
fn two_weights() -> App {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    let layer = app
        .document
        .as_ref()
        .expect("a drawing")
        .model
        .layers()
        .active()
        .to_owned();
    let doc = app.document.as_mut().expect("a drawing");
    // Beside the sample drawing's parcel.
    for (y, w) in [(4_420_100.0, 0.35), (4_420_106.0, 0.70)] {
        let done = kentos_native_application::registry::run(
            &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
            "cad.entities.create",
            kentos_commands::CallOp::Execute,
            serde_json::json!({ "layerId": layer, "objects": [{
                "geometry": { "kind": "line", "a": { "x": 486_470.0, "y": y }, "b": { "x": 486_570.0, "y": y } },
                "lineWeight": w }] }),
        )
        .expect("runs");
        assert_eq!(done["status"], "completed", "{done}");
    }
    app
}

#[test]
fn the_line_weight_size_is_chosen_from_the_ribbon_and_kept() {
    let mut app = two_weights();
    assert_eq!(app.settings.text("graphics.lineWeightSize"), "paper");
    for (id, value) in [
        ("view.lineWeightSize.true", "true"),
        ("view.lineWeightSize.screen", "screen"),
        ("view.lineWeightSize.paper", "paper"),
    ] {
        let _ = app.update(Message::Run(id));
        assert_eq!(app.settings.text("graphics.lineWeightSize"), value, "{id}");
        let styling = app.cad.styles.styling(&app.spatial, &app.settings);
        assert_eq!(
            styling.weight_size,
            crate::viewport::WeightSize::of(value),
            "{id}"
        );
    }
    // Yazıların boyu's values, as the settings offer them (G30-30).
    for (id, value) in [
        ("view.annotationSize.legible", "legible"),
        ("view.annotationSize.screen", "screen"),
        ("view.annotationSize.true", "true"),
    ] {
        let _ = app.update(Message::Run(id));
        assert_eq!(app.settings.text("graphics.annotationSize"), value, "{id}");
    }
}

/// The pictures of G30-26 (docs/adr/9367), into `.run/gui-evidence/kullanim-9367/`: the two lines far out (1:4000)
/// with Kâğıt kalınlığı, close in (1:100) with Gerçek boy, and Görünüş's Çizgi kalınlığı on the ribbon.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib view_tab_tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::drawing_fonts::load();
    // The view set after the window's first frame (it fits the drawing then): the lines' middle at 1:N.
    let at = |name: &str, size: &'static str, scale: f64| {
        use iced::Size;
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../.run/gui-evidence/kullanim-9367");
        std::fs::create_dir_all(&out).expect("a folder");
        for (theme, size_px) in [("light", Size::new(1440.0, 900.0)), ("dark", Size::new(1100.0, 760.0))] {
            let mut app = two_weights();
            crate::files_testing::themed(&mut app, theme);
            let _ = app.update(Message::WindowResized(size_px));
            let _ = app.update(Message::Run(size));
            let mut snapshot = kentos_ui::snapshot::Snapshot::new(size_px).expect("a renderer");
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            app.viewport.camera.center = kentos_interaction::Vec2::new(486_520.0, 4_420_103.0);
            app.viewport.camera.zoom_to_screen_scale(scale);
            snapshot.settle(&mut app, App::view, &mut update);
            let _ = snapshot.render(app.view(), &app.theme());
            let file = out.join(format!("{name}-{theme}.png"));
            snapshot.render(app.view(), &app.theme()).save(&file).expect("writes");
            println!("{}", file.display());
        }
    };
    at("01-uzakta-kagit-kalinligi", "view.lineWeightSize.paper", 4000.0);
    at("02-yakinda-gercek-boy", "view.lineWeightSize.true", 100.0);
    at("05-uzakta-eski-hal-yok", "view.lineWeightSize.true", 4000.0);
    crate::files_testing::usage_shots("9367", "03-gorunum-sekmesi", || {
        let mut app = two_weights();
        let _ = app.update(Message::RibbonTab("view"));
        app
    });
    crate::files_testing::usage_shots("9367", "04-gorunus-ayarlari", || {
        let mut app = two_weights();
        let _ = app.update(Message::Run("view.engineSettings"));
        app
    });
}
