//! The spatial plan legends' hatches and a hatch's background in the window (usage review G30-36, docs/adr/9382): Desen
//! offers them under Mekânsal plan by their plans, each with a sample drawn from its families; a hatch written with one
//! carries its background, which Özellikler's Arka plan changes in one step. `screens` draws the menu, the hatches and
//! the row into `.run/gui-evidence/kullanim-9382/`.

use iced::Size;
use kentos_ui::snapshot::{Input, Snapshot};
use serde_json::json;

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, make_cad};
use crate::properties::Event as Properties;

const X: f64 = 487_000.0;
const Y: f64 = 4_420_000.0;

/// A drawing with three plots side by side hatched with three legends, their backgrounds the legends'.
fn hatched() -> (App, Vec<kentos_domain::Slot>) {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    let mut uids = Vec::new();
    for k in 0..3 {
        let x = X + 45.0 * f64::from(k);
        let made = crate::files_testing::command(
            &mut app,
            "cad.polygon.create",
            json!({ "layerId": "parsel", "pts": [
                { "x": x, "y": Y }, { "x": x + 40.0, "y": Y },
                { "x": x + 40.0, "y": Y + 30.0 }, { "x": x, "y": Y + 30.0 }
            ] }),
        );
        uids.push(made["output"]["uid"].as_str().map(str::to_owned).unwrap_or_else(|| {
            let slot = made["output"]["id"].as_u64().expect("an id") as u32;
            let doc = &app.document.as_ref().expect("a drawing").model;
            doc.uid(kentos_domain::Slot(slot)).expect("its uid").to_string()
        }));
    }
    let mut slots = Vec::new();
    for (uid, legend) in uids.iter().zip([
        "MPYY_CDP_BAGLIK_BAHCELIK_ALAN",
        "MPYY_CDP_KENTSEL_MESKUN_ALAN",
        "MPYY_CDP_LOJISTIK_BOLGE",
    ]) {
        let background = kentos_interaction::hatch_options::legend_background(legend);
        let made = crate::files_testing::command(
            &mut app,
            "cad.entities.hatch",
            json!({
                "region": { "kind": "objects", "uids": [uid], "associative": false },
                "pattern": { "name": legend },
                "layerId": "parsel",
                "background": background,
            }),
        );
        slots.push(kentos_domain::Slot(
            made["output"]["ids"][0].as_u64().expect("a hatch") as u32,
        ));
    }
    (app, slots)
}

#[test]
fn desen_offers_the_plan_legends_with_their_samples() {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    let _ = app.update(Message::Run("tool.hatch"));
    let menu = app.session.option_choices("D");
    let headers: Vec<&str> = menu
        .iter()
        .filter(|c| c.typed.is_empty() && c.command.is_none())
        .map(|c| c.label.as_str())
        .collect();
    assert_eq!(
        headers,
        [
            "Genel",
            "ANSI",
            "ISO",
            "TS 5319",
            "Mekânsal plan · UİP",
            "Mekânsal plan · NİP",
            "Mekânsal plan · ÇDP",
            "Mekânsal plan · MSP",
            "Degrade"
        ]
    );
    let legend = menu
        .iter()
        .find(|c| c.typed == "MPYY_CDP_KENTSEL_MESKUN_ALAN")
        .expect("a legend");
    assert_eq!(legend.label, "Kentsel meskûn (yerleşik) alan (ÇDP)");
    // Its sample is drawn from its families: its frame and its lines.
    let sample = legend
        .preview
        .and_then(kentos_interaction::hatch_options::swatch_markup)
        .expect("a sample");
    assert!(sample.starts_with("<rect") && sample.contains("<path d=\"M"), "{sample}");
    assert!(matches!(
        crate::icons::from_web(legend.icon),
        kentos_ui::icon::Icon::Svg(_)
    ));
    // Chosen from the menu, the legend's colours come with it.
    let _ = app.update(Message::PromptChoice("D", legend.typed.clone()));
    let prompt = app.session.prompt().text();
    assert!(prompt.contains("Desen (D): Kentsel meskûn (yerleşik) alan (ÇDP)"), "{prompt}");
    assert!(prompt.contains("Arka plan (P): #"), "{prompt}");
}

#[test]
fn a_hatch_s_background_changes_in_its_properties_in_one_step() {
    let (mut app, slots) = hatched();
    let background = |app: &App| match app.document.as_ref().expect("a drawing").model.get(slots[1]) {
        Some(kentos_commands::Entity::Hatch(h)) => h.base.look.background.clone(),
        other => panic!("{other:?}"),
    };
    assert!(background(&app).is_some(), "the legend's background");
    app.properties_event(Properties::HatchBackground(slots[1], Some("#5FBF77".into())));
    assert_eq!(background(&app).as_deref(), Some("#5FBF77"));
    app.properties_event(Properties::HatchBackground(slots[1], None));
    assert_eq!(background(&app), None);
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!(background(&app).as_deref(), Some("#5FBF77"));
}

/// The pictures: Desen's menu at the legends of the ÇDP, and three legend hatches with Özellikler's Arka plan.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib plan_hatches_tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::drawing_fonts::load();
    let out =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/kullanim-9382");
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
        let (mut app, slots) = hatched();
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let _ = app.update(Message::Viewport(crate::viewport::Event::Resized(
            iced::Rectangle::new(
                iced::Point::ORIGIN,
                Size::new(size.width - 312.0, size.height - 240.0),
            ),
        )));
        app.zoom_to_bounds(&kentos_commands::Bounds {
            min_x: X - 8.0,
            min_y: Y - 12.0,
            max_x: X + 140.0,
            max_y: Y + 42.0,
        });
        app.selection.set([slots[0]]);
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        // Özellikler scrolled to the hatch's rows: Desen, Açı, Ölçek, Arka plan.
        let panel = iced::Point::new(size.width - 150.0, size.height - 150.0);
        snapshot.input(&mut app, App::view, &mut update, Input::Scroll(panel, -3.0));
        save(&mut snapshot, &app, "01-plan-taramalari-arka-plan");
        // Desen's menu, scrolled to the legends.
        app.selection.set([]);
        let _ = app.update(Message::Run("tool.hatch"));
        let _ = app.update(Message::PromptChoice("D", "MPYY_CDP_BAGLIK_BAHCELIK_ALAN".into()));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        let chip = iced::Point::new(330.0, size.height - 47.0);
        snapshot.input(&mut app, App::view, &mut update, Input::Click(chip));
        let inside = iced::Point::new(420.0, size.height / 2.0);
        snapshot.input(&mut app, App::view, &mut update, Input::Scroll(inside, -150.0));
        save(&mut snapshot, &app, "02-desen-mekansal-plan");
    }
}
