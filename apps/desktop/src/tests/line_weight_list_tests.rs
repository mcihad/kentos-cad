//! Line weights past the six (usage review G30-27, docs/adr/9369): every list offers the project's pens by name, the
//! ISO 128 series (1.00, 1.40 and 2.00 mm among them), DXF's other weights and Diğer… for a typed one; a typed weight
//! DXF cannot hold is said with the one a DXF export writes; Proje ayarları' Kalem kalınlıkları names weights and,
//! changed, takes the objects and layers at the old weight with it in one undo step; Ekrandaki kalınlık çarpanı widens
//! the model screen's lines. `screens` draws them into `.run/gui-evidence/kullanim-9369/`.

use kentos_commands::Pen;
use kentos_domain::Slot;

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, find_texts, make_cad};
use crate::project::settings::Section;
use crate::project::settings::pens::Edit as PenEdit;
use crate::project::{SettingsEvent, settings_message};
use crate::weight_ask::{Event as AskEvent, Target};

/// A CAD drawing with two lines, 0.35 and 0.70 mm, and the slots they took.
fn two_lines() -> (App, Vec<Slot>) {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    let doc = app.document.as_mut().expect("a drawing");
    let layer = doc.model.layers().active().to_owned();
    let mut slots = Vec::new();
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
        let id = done["output"]["ids"][0].as_u64().expect("an id");
        slots.push(Slot(u32::try_from(id).expect("a slot")));
    }
    (app, slots)
}

fn weight_of(app: &App, slot: Slot) -> Option<f64> {
    let doc = app.document.as_ref().expect("a drawing");
    doc.model.get(slot).expect("the line").base().line_weight
}

fn send(app: &mut App, e: SettingsEvent) {
    let _ = app.update(settings_message(e));
}

#[test]
fn a_typed_weight_reaches_the_selection_and_dxf_is_said() {
    let (mut app, slots) = two_lines();
    let ask = |app: &mut App, e| {
        let _ = app.update(Message::WeightAsk(e));
    };
    // Öznitelikler's Diğer…: 1,25 typed, the selection takes it.
    ask(&mut app, AskEvent::Open(Target::Objects(vec![slots[0]]), Some(0.35)));
    assert_eq!(app.weight_ask.as_ref().map(|a| a.text.as_str()), Some("0.35"));
    ask(&mut app, AskEvent::Text("1,25".into()));
    assert!(crate::weight_ask::dxf_note(1.25).is_some_and(|n| n.contains("1.20 mm")));
    ask(&mut app, AskEvent::Submit);
    assert!(app.weight_ask.is_none());
    assert_eq!(weight_of(&app, slots[0]), Some(1.25));
    assert_eq!(weight_of(&app, slots[1]), Some(0.70));
    // A weight past 100 mm stays in the window, nothing written.
    ask(&mut app, AskEvent::Open(Target::Objects(vec![slots[1]]), Some(0.70)));
    ask(&mut app, AskEvent::Text("140".into()));
    ask(&mut app, AskEvent::Submit);
    assert!(app.weight_ask.is_some());
    assert_eq!(weight_of(&app, slots[1]), Some(0.70));
    ask(&mut app, AskEvent::Cancel);
    // The ribbon's Kalınlık: the new objects' weight.
    ask(&mut app, AskEvent::Open(Target::Draft, None));
    ask(&mut app, AskEvent::Text("2".into()));
    ask(&mut app, AskEvent::Submit);
    assert_eq!(app.draft.line_weight, Some(2.0));
    // A layer's.
    let layer = app.document.as_ref().expect("a drawing").model.layers().active().to_owned();
    ask(&mut app, AskEvent::Open(Target::Layer(layer.clone()), Some(0.25)));
    ask(&mut app, AskEvent::Text("1.4".into()));
    ask(&mut app, AskEvent::Submit);
    let doc = app.document.as_ref().expect("a drawing");
    assert_eq!(doc.model.layers().get(&layer).expect("the layer").style.line_weight, 1.4);
}

#[test]
fn the_pens_are_named_in_the_settings_and_a_changed_one_takes_the_drawing() {
    let (mut app, slots) = two_lines();
    let _ = app.update(Message::Run("file.settings"));
    send(&mut app, SettingsEvent::Section(Section::Units));
    for (i, (name, weight)) in [("Orta", "0.35"), ("Kalın", "0.70")].into_iter().enumerate() {
        send(&mut app, SettingsEvent::Pen(PenEdit::Add));
        send(&mut app, SettingsEvent::Pen(PenEdit::Name(i, name.into())));
        send(&mut app, SettingsEvent::Pen(PenEdit::Weight(i, weight.into())));
    }
    send(&mut app, SettingsEvent::Save);
    assert!(app.project.is_none(), "Kaydet closes the window");
    let pens = |app: &App| app.document.as_ref().expect("a drawing").settings().pens.clone();
    assert_eq!(
        pens(&app),
        vec![Pen { name: "Orta".into(), weight: 0.35 }, Pen { name: "Kalın".into(), weight: 0.7 }]
    );
    assert_eq!(weight_of(&app, slots[0]), Some(0.35), "naming a weight changes no object");
    // Kalın 0.70 → 1.00: the 0.70 line follows; one undo gives both back.
    let _ = app.update(Message::Run("file.settings"));
    send(&mut app, SettingsEvent::Section(Section::Units));
    send(&mut app, SettingsEvent::Pen(PenEdit::Weight(1, "1".into())));
    send(&mut app, SettingsEvent::Save);
    assert_eq!(weight_of(&app, slots[1]), Some(1.0));
    assert_eq!(pens(&app)[1].weight, 1.0);
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!(weight_of(&app, slots[1]), Some(0.7));
    assert_eq!(pens(&app)[1].weight, 0.7);
    // A name twice keeps Kaydet waiting.
    let _ = app.update(Message::Run("file.settings"));
    send(&mut app, SettingsEvent::Section(Section::Units));
    send(&mut app, SettingsEvent::Pen(PenEdit::Name(1, "orta".into())));
    send(&mut app, SettingsEvent::Save);
    assert!(app.project.is_some(), "a name twice is not saved");
}

#[test]
fn the_screen_factor_is_chosen_from_the_ribbon() {
    let (mut app, _) = two_lines();
    for (id, value, factor) in [
        ("view.lineWeightScale.two", "2", 2.0),
        ("view.lineWeightScale.half", "0.5", 0.5),
        ("view.lineWeightScale.one", "1", 1.0),
    ] {
        let _ = app.update(Message::Run(id));
        assert_eq!(app.settings.text("graphics.lineWeightScale"), value, "{id}");
        let styling = app.cad.styles.styling(&app.spatial, &app.settings);
        assert_eq!(styling.weight_scale, factor, "{id}");
    }
}

/// The pictures of G30-27 (docs/adr/9369), into `.run/gui-evidence/kullanim-9369/`: Kalınlık ▾ with the pens and
/// Diğer kalınlıklar, Diğer…'s window with the DXF note, Kalem kalınlıkları in Proje ayarları, and Görünüş's
/// Çizgi kalınlığı with Çarpan.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib line_weight_list_tests::screens -- --ignored --nocapture"]
fn screens() {
    use iced::{Point, Size};
    use kentos_ui::snapshot::{Input, Snapshot};
    crate::drawing_fonts::load();
    let pens = || {
        let (mut app, slots) = two_lines();
        let doc = app.document.as_mut().expect("a drawing");
        let done = kentos_native_application::settings_set::execute(
            &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
            kentos_commands::SettingsSet {
                pens: Some(vec![
                    Pen { name: "İnce".into(), weight: 0.18 },
                    Pen { name: "Orta".into(), weight: 0.35 },
                    Pen { name: "Kalın".into(), weight: 0.7 },
                    Pen { name: "Pafta çerçevesi".into(), weight: 1.4 },
                ]),
                ..Default::default()
            },
        );
        assert!(matches!(done, kentos_commands::CommandResult::Completed { .. }));
        app.selection.set([slots[0]]);
        app
    };
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/kullanim-9369");
    std::fs::create_dir_all(&out).expect("a folder");
    let mut update = |app: &mut App, message| {
        let _ = app.update(message);
    };
    for (theme, size) in [("light", Size::new(1440.0, 900.0)), ("dark", Size::new(1280.0, 800.0))] {
        let save = |snapshot: &mut Snapshot, app: &App, name: &str| {
            let file = out.join(format!("{name}-{theme}.png"));
            snapshot.render(app.view(), &app.theme()).save(&file).expect("writes");
            println!("{}", file.display());
        };
        // Öznitelikler's Çizgi kalınlığı ▾ for the selected line: Katmana göre, the pens by name, the series, DXF's
        // others and Diğer….
        let mut app = pens();
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        if let Some(field) = find_texts(&mut snapshot, &app, "Orta · 0.35 mm").first().copied() {
            snapshot.input(&mut app, App::view, &mut update, Input::Click(field.center()));
        }
        save(&mut snapshot, &app, "01-kalinlik-listesi");
        // Diğer…'s window: 1,25 typed for the selected line.
        let mut app = pens();
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let selected: Vec<Slot> = app.selection.ids().to_vec();
        let _ = app.update(Message::WeightAsk(AskEvent::Open(Target::Objects(selected), Some(0.35))));
        let _ = app.update(Message::WeightAsk(AskEvent::Text("1,25".into())));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        save(&mut snapshot, &app, "02-diger-kalinlik");
        // Proje ayarları › Birim ve ölçek › Kalem kalınlıkları.
        let mut app = pens();
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let _ = app.update(Message::Run("file.settings"));
        send(&mut app, SettingsEvent::Section(Section::Units));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        let centre = Point::new(size.width / 2.0 + 90.0, size.height / 2.0);
        if let Some(group) = find_texts(&mut snapshot, &app, "Kalem kalınlıkları").first().copied() {
            let lines = ((group.y - size.height * 0.25) / 40.0).max(0.0);
            snapshot.input(&mut app, App::view, &mut update, Input::Scroll(centre, -lines));
        }
        save(&mut snapshot, &app, "03-kalem-kalinliklari");
        // Görünüm › Görünüş › Çizgi kalınlığı ▾ with Boyu and Çarpan.
        let mut app = pens();
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let _ = app.update(Message::RibbonTab("view"));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        if let Some(button) = find_texts(&mut snapshot, &app, "Çizgi kalınlığı").first().copied() {
            snapshot.input(&mut app, App::view, &mut update, Input::Click(button.center()));
        }
        save(&mut snapshot, &app, "04-cizgi-kalinligi-menusu");
    }
}
