//! The fourth round of the 30 November review: Harita's drawing tools (docs/adr/9364).
//!
//! G30-15: in a Harita project Nokta writes to its standard Nokta layer, not the active Çizim layer,
//! and its line says so (Katman (T): Nokta); T turns to the active layer for the session; a drawing without the
//! standard layer writes to the active one as before, its line without the option.

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, make_cad};

/// A Harita project with the standard Nokta layer on top, Çizim active.
fn map_with_points() -> App {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    let doc = app.document.as_mut().expect("a drawing");
    let mut settings = doc.settings().clone();
    settings.cad_work = Some(kentos_commands::CadWork::Map);
    doc.model.set_settings(settings);
    let mut snapshot = doc.model.to_snapshot_v2();
    snapshot
        .layers
        .insert(0, kentos_project::new_project::point_layer());
    doc.model = kentos_domain::Document::from_snapshot_v2(snapshot).expect("read back");
    app
}

fn on_layer(app: &App, layer: &str) -> usize {
    let model = &app.document.as_ref().expect("a drawing").model;
    model
        .entities()
        .filter(|e| e.base().layer_id == layer && e.kind() == "point")
        .count()
}

#[test]
fn nokta_writes_to_the_nokta_layer_and_t_turns_to_the_active_one() {
    let mut app = map_with_points();
    let active = app
        .document
        .as_ref()
        .expect("a drawing")
        .model
        .layers()
        .active()
        .to_owned();
    assert_ne!(active, "nokta", "another layer is active");
    let _ = app.update(Message::Run("tool.point"));
    let line = app.session.prompt().text();
    assert!(line.contains("Katman (T): Nokta"), "{line}");
    let _ = app.submit_line("500,500");
    assert_eq!(on_layer(&app, "nokta"), 1, "the first point on Nokta");
    assert_eq!(on_layer(&app, &active), 0);
    // T: the active layer, kept for the session.
    let _ = app.submit_line("T");
    let line = app.session.prompt().text();
    assert!(!line.contains("Katman (T): Nokta"), "{line}");
    let _ = app.submit_line("510,500");
    assert_eq!(on_layer(&app, &active), 1, "the next on the active layer");
    let _ = app.update(Message::Run("tool.point"));
    let _ = app.submit_line("520,500");
    assert_eq!(on_layer(&app, &active), 2, "the choice kept for the session");
}

#[test]
fn without_the_nokta_layer_points_go_to_the_active_one() {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    let active = app
        .document
        .as_ref()
        .expect("a drawing")
        .model
        .layers()
        .active()
        .to_owned();
    let _ = app.update(Message::Run("tool.point"));
    assert!(!app.session.prompt().text().contains("Katman (T)"));
    let _ = app.submit_line("500,500");
    assert_eq!(on_layer(&app, &active), 1);
}

/// G30-16 (docs/adr/9364): ⌫ deletes the selection as Delete does, in one undo step, only with something selected and
/// no command running.
#[test]
fn backspace_deletes_the_selection_and_nothing_else() {
    let mut app = map_with_points();
    assert_eq!(app.shortcut("Backspace"), None, "nothing selected");
    let _ = app.update(Message::Run("tool.line"));
    let _ = app.submit_line("500,500");
    let _ = app.submit_line("520,500");
    let _ = app.update(Message::Run("tool.cancel"));
    let model = &app.document.as_ref().expect("a drawing").model;
    let line = model
        .entities()
        .find(|e| e.kind() == "line")
        .map(|e| kentos_domain::Slot(e.base().id))
        .expect("the line");
    let _ = app.update(Message::Run("tool.point"));
    app.selection.set([line]);
    assert_eq!(app.shortcut("Backspace"), None, "a command runs: ⌫ is its");
    let _ = app.update(Message::Run("tool.cancel"));
    app.selection.set([line]);
    assert_eq!(app.shortcut("Backspace"), Some("tool.erase"));
    let present = |app: &App| app.document.as_ref().expect("a drawing").model.get(line).is_some();
    let _ = app.update(Message::Run("tool.erase"));
    if app.session.is_running() {
        let _ = app.submit_line("");
    }
    assert!(!present(&app), "deleted");
    let _ = app.update(Message::Run("edit.undo"));
    assert!(present(&app), "one undo step back");
}

/// G30-17 (docs/adr/9364): a method chosen from Yay's list is named on the line before the first point and on the
/// button's face, so the second click's meaning is known.
#[test]
fn the_arc_method_is_named_before_its_first_point() {
    let mut app = map_with_points();
    let _ = app.update(Message::RunMethod {
        id: "tool.arc",
        option: "BMA",
        label: "Başlangıç, merkez, açı",
    });
    let line = app.session.prompt().text();
    assert!(line.contains("Başlangıç, merkez, açı: başlangıç noktasını belirtin"), "{line}");
    let _ = app.update(Message::Run("tool.cancel"));
    // The plain tool: no method, the line says the three points' way.
    let _ = app.update(Message::Run("tool.arc"));
    let line = app.session.prompt().text();
    assert!(!line.contains("Başlangıç, merkez"), "{line}");
    assert_eq!(crate::ribbon_plan::method_short("Başlangıç, merkez, açı"), "B-M-A");
    assert_eq!(crate::ribbon_plan::method_short("Eliptik yay"), "Eliptik yay");
}

/// The pictures of G30-15 and G30-17 (docs/adr/9364), into `.run/gui-evidence/kullanim-9364/`: Nokta's line with its
/// Katman, and Yay's face with the method chosen on top.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib map_drawing_tools_tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::drawing_fonts::load();
    crate::files_testing::usage_shots("9364", "01-nokta-katmani", || {
        let mut app = map_with_points();
        let _ = app.update(Message::Run("tool.point"));
        let _ = app.submit_line("500,500");
        app
    });
    // G30-18 and G30-20 (docs/adr/9365): Birim ve ölçek in a Harita project, its words in the project's axes, its
    // scale without a point.
    crate::files_testing::usage_shots_in("9365", "01-birim-ve-olcek", |theme| {
        use crate::project::settings::{Event as Settings, Section};
        // A CAD project of the core's (Harita's sections are its own package's): the same CAD axes.
        let mut app = app_with_drawing();
        make_cad(&mut app);
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::Run("file.settings"));
        let _ = app.update(Message::Project(Box::new(crate::project::Event::Settings(
            Settings::Section(Section::Units),
        ))));
        app
    });
    // G30-21, G30-22, G30-24 (docs/adr/9366).
    crate::files_testing::usage_shots("9366", "01-coklu-cizgi-satiri", || {
        let mut app = map_with_points();
        let _ = app.update(Message::Run("tool.polyline"));
        for p in ["500,500", "560,500", "560,540"] {
            let _ = app.submit_line(p);
        }
        app
    });
    crate::files_testing::usage_shots("9366", "02-son-alan", || {
        let mut app = map_with_points();
        let _ = app.update(Message::Run("tool.polyline"));
        for p in ["500,500", "600,500", "600,540", "500,540"] {
            let _ = app.submit_line(p);
        }
        let _ = app.submit_line("K");
        app
    });
    crate::files_testing::usage_shots("9366", "03-baslangic-kisayollari", || {
        let mut app = map_with_points();
        let _ = app.update(Message::Run("file.start"));
        app
    });
    crate::files_testing::usage_shots("9364", "02-yay-yontemi", || {
        let mut app = map_with_points();
        let _ = app.update(Message::SplitChosen {
            key: "arc",
            id: "tool.arc",
            option: Some("BMA"),
            label: "Başlangıç, merkez, açı",
        });
        app
    });
}

/// G30-19 (docs/adr/9365): in a project whose angles are grads Yay reads a typed angle in grads (100 is a quarter turn)
/// and names its unit; its result says the sweep in grads.
#[test]
fn the_arc_reads_its_angle_in_the_projects_unit() {
    let mut app = map_with_points();
    {
        let doc = app.document.as_mut().expect("a drawing");
        let mut settings = doc.settings().clone();
        settings.angle_unit = kentos_commands::AngleUnit::Grad;
        doc.model.set_settings(settings);
    }
    let _ = app.update(Message::RunMethod {
        id: "tool.arc",
        option: "BMA",
        label: "Başlangıç, merkez, açı",
    });
    let _ = app.submit_line("510,500");
    let _ = app.submit_line("500,500");
    let line = app.session.prompt().text();
    assert!(line.contains("(g, saat yönünün tersine)"), "{line}");
    let _ = app.submit_line("100");
    let model = &app.document.as_ref().expect("a drawing").model;
    let arc = model
        .entities()
        .filter_map(|e| match e {
            kentos_commands::Entity::Arc(a) => Some(a.clone()),
            _ => None,
        })
        .last()
        .expect("the arc");
    let sweep = (arc.a1 - arc.a0).rem_euclid(std::f64::consts::TAU);
    assert!((sweep - std::f64::consts::FRAC_PI_2).abs() < 1e-9, "a quarter turn: {sweep}");
    let said = crate::files_testing::last_said(&app);
    assert!(said.contains("açı 100.0000 g"), "{said}");
}

/// G30-21 (docs/adr/9366): Çoklu çizgi's line leads with Kapat, Geri and Bitir once there are points to close; the
/// rarer options come after them, so a narrow line folds those first.
#[test]
fn the_polylines_kapat_geri_bitir_lead_the_line() {
    let mut app = map_with_points();
    let _ = app.update(Message::Run("tool.polyline"));
    for p in ["500,500", "560,500", "560,540"] {
        let _ = app.submit_line(p);
    }
    let keys: Vec<&str> = app.session.prompt().options.iter().map(|o| o.key).collect();
    assert_eq!(keys[..3], ["K", "G", "Enter"], "{keys:?}");
}

/// G30-22 (docs/adr/9366): a closed polyline says its area with its perimeter; the next shape's first step keeps the
/// last area on the line.
#[test]
fn a_closed_polyline_says_its_area_and_the_line_keeps_it() {
    let mut app = map_with_points();
    let _ = app.update(Message::Run("tool.polyline"));
    for p in ["500,500", "600,500", "600,540", "500,540"] {
        let _ = app.submit_line(p);
    }
    let _ = app.submit_line("K");
    let said = crate::files_testing::last_said(&app);
    assert!(said.starts_with("Kapalı çoklu çizgi eklendi: çevre 280.000 m, alan 4000"), "{said}");
    let line = app.session.prompt().text();
    assert!(line.contains("son alan: 4000"), "{line}");
}

/// G30-24, G30-33 and G30-25 (docs/adr/9366): shortcuts as a Mac writes them (⌥ for Alt alone too); a theme colour's
/// key said by its name.
#[test]
fn mac_keys_and_theme_colours_are_said_in_words() {
    assert_eq!(crate::keys::mac_keys("Alt+Q"), "⌥Q");
    assert_eq!(crate::keys::mac_keys("Ctrl+Alt+N, Ctrl+O, Ctrl+,"), "⌥⌘N, ⌘O, ⌘,");
    assert_eq!(crate::view::theme_color_words("ink"), Some("Çizim rengi (tema)"));
    assert_eq!(crate::view::theme_color_words("#FF0000"), None);
}
