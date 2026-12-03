//! Vertices with Zs and vertices without in one object (docs/adr/9407 §4, decision 12) in every module's program: KentOS
//! Mimari, Harita, Yol and GIS each have Proje ayarları › Genel's Çalışma kotu; a call that would join such vertices
//! writes nothing and asks, the card over the drawing says so, and its buttons, clicked, run the same call again with
//! the answer, one undo step each. The card's own rules are the core's test (mixed_notice_tests.rs).

use iced::Size;
use kentos_launch::Module;
use kentos_ui::snapshot::Input;
use serde_json::{Value, json};

use crate::app::{App, Message};
use crate::files_testing::{
    app_with_drawing, call, command, drive, find_text, last_said, offscreen,
};
use crate::project::{SettingsEvent, settings_message};

const TITLE: &str = "Z'li ve Z'siz köşeler bir nesnede birleşiyor";
const SIZE: Size = Size::new(1440.0, 900.0);

fn line(za: Option<f64>, zb: Option<f64>) -> Value {
    json!({ "kind": "line", "a": { "x": 486_470.0, "y": 4_420_100.0 }, "b": { "x": 486_570.0, "y": 4_420_100.0 },
            "zs": [za, zb] })
}

fn settle(app: &mut App, message: Message) {
    let task = app.update(message);
    drive(app, task);
}

/// The sample drawing as `module`'s project in its program (a CAD drawing of its first work for a CAD module), a line
/// from 10 m to 20 m on it; the line's persistent id.
fn drawn(module: Module) -> (App, String) {
    let mut app = app_with_drawing();
    app.program = Some(module);
    let model = &mut app.document.as_mut().expect("a drawing").model;
    let mut s = model.settings().clone();
    s.workspace = Some(crate::program::type_of(module));
    s.cad_work = crate::program::works_of(module).first().copied();
    model.set_settings(s);
    settle(&mut app, Message::WindowResized(SIZE));
    let layer = app
        .document
        .as_ref()
        .expect("a drawing")
        .model
        .layers()
        .active()
        .to_owned();
    let made = command(
        &mut app,
        "cad.entities.create",
        json!({ "layerId": layer, "objects": [{ "geometry": line(Some(10.0), Some(20.0)) }] }),
    );
    let uid = made["output"]["created"][0]
        .as_str()
        .expect("the line's id")
        .to_owned();
    settle(&mut app, Message::Swallowed);
    (app, uid)
}

/// Kot ver taking the line's first Z away: one Z of two would stay.
fn ask(app: &mut App, uid: &str) -> Value {
    let answer = call(
        app,
        "cad.entities.edit",
        json!({ "operation": "elevation",
                "changes": [{ "kind": "update", "uid": uid, "geometry": line(None, Some(20.0)) }] }),
    );
    settle(app, Message::Swallowed);
    answer
}

fn shows(app: &App, caption: &str) -> bool {
    find_text(&mut offscreen(SIZE), app, caption).is_some()
}

/// A click on the text `caption` on screen, as a person makes it.
fn click(app: &mut App, caption: &str) {
    let mut shot = offscreen(SIZE);
    let mut update = |app: &mut App, message| settle(app, message);
    shot.settle(app, App::view, &mut update);
    let at = find_text(&mut shot, app, caption)
        .unwrap_or_else(|| panic!("“{caption}” is not on screen"));
    shot.input(app, App::view, &mut update, Input::Click(at.center()));
}

/// The line's two Zs as the drawing holds them.
fn zs(app: &App, uid: &str) -> (Option<f64>, Option<f64>) {
    let model = &app.document.as_ref().expect("a drawing").model;
    let slot = model
        .slot_of(kentos_domain::Uuid::parse_str(uid).expect("an id"))
        .expect("the line");
    let e = serde_json::to_value(model.get(slot).expect("the line")).expect("json");
    // The contract writes a line's Zs in its two points (docs/adr/9407 decision 16).
    (e["a"]["z"].as_f64(), e["b"]["z"].as_f64())
}

#[test]
fn every_modules_program_asks_about_mixed_vertices_and_its_answers_write_one_step() {
    for module in Module::ALL {
        let (mut app, uid) = drawn(module);
        // Çalışma kotu, Proje ayarları › Genel.
        settle(&mut app, Message::Run("file.settings"));
        assert!(shows(&app, "Çalışma kotu"), "{module:?}: Genel's row");
        settle(
            &mut app,
            settings_message(SettingsEvent::WorkingElevation(12.5)),
        );
        settle(&mut app, settings_message(SettingsEvent::Save));
        assert_eq!(
            app.document
                .as_ref()
                .expect("a drawing")
                .settings()
                .working_elevation,
            Some(12.5),
            "{module:?}"
        );
        // Asked: nothing written, the card over the drawing.
        let answer = ask(&mut app, &uid);
        assert_eq!(answer["status"], "needs_input", "{module:?}: {answer}");
        assert_eq!(answer["error"]["code"], "mixed_dimensions", "{module:?}");
        assert_eq!(
            zs(&app, &uid),
            (Some(10.0), Some(20.0)),
            "{module:?}: nothing written"
        );
        assert!(shows(&app, TITLE), "{module:?}: the card");
        // Çalışma kotunu ver: the missing Z the working elevation; one undo step.
        let f = app.format();
        click(
            &mut app,
            &format!("Çalışma kotunu ver ({})", f.length(12.5)),
        );
        assert_eq!(zs(&app, &uid), (Some(12.5), Some(20.0)), "{module:?}");
        assert!(
            !shows(&app, TITLE),
            "{module:?}: the card goes with the answer"
        );
        settle(&mut app, Message::Run("edit.undo"));
        assert_eq!(
            zs(&app, &uid),
            (Some(10.0), Some(20.0)),
            "{module:?}: one undo step"
        );
        // Z'siz yaz: the line without Zs, and said.
        ask(&mut app, &uid);
        click(&mut app, "Z'siz yaz");
        assert_eq!(zs(&app, &uid), (None, None), "{module:?}");
        let said = last_said(&app);
        assert!(said.contains("1 nesne Z'siz yazıldı"), "{module:?}: {said}");
    }
}
