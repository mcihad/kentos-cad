//! Vertices with Zs and vertices without in one object (docs/adr/9407 §4, decision 12), in the window: the card over
//! the drawing follows the drawing's refused calls; Kapat, a write since the question and another drawing take it away.
//! `work` says what it gave, and a window open on the drawing has the card over it (decision 17; what asked going on
//! as after its own write is the traces' and the windows' tests). Proje ayarları › Genel's Çalışma kotu is written
//! through `cad.settings.set`, and a save of the other settings keeps it. Each module's program is `kentos-cad`'s test
//! (tests/programs/mixed_notice_tests.rs). `screens` draws the card, the card over a window and the row into
//! `.run/gui-evidence/gm24/`.

use iced::Size;
use iced::keyboard::key;
use kentos_ui::snapshot::Input;
use serde_json::{Value, json};

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, call, command, drawing, drive, find_text, offscreen};
use crate::mixed_notice::Event;
use crate::project::{SettingsEvent, settings_message};

const TITLE: &str = "Z'li ve Z'siz köşeler bir nesnede birleşiyor";
const SIZE: Size = Size::new(1440.0, 900.0);

fn line(za: Option<f64>, zb: Option<f64>) -> Value {
    json!({ "kind": "line", "a": { "x": 486_470.0, "y": 4_420_100.0 }, "b": { "x": 486_570.0, "y": 4_420_100.0 },
            "zs": [za, zb] })
}

/// The sample drawing on screen with a line from 10 m to 20 m; the line's persistent id.
fn drawn() -> (App, String) {
    let mut app = app_with_drawing();
    let _ = app.update(Message::WindowResized(SIZE));
    let layer = app.document.as_ref().expect("a drawing").model.layers().active().to_owned();
    let made = command(
        &mut app,
        "cad.entities.create",
        json!({ "layerId": layer, "objects": [{ "geometry": line(Some(10.0), Some(20.0)) }] }),
    );
    let uid = made["output"]["created"][0].as_str().expect("the line's id").to_owned();
    settle(&mut app, Message::Swallowed);
    (app, uid)
}

fn settle(app: &mut App, message: Message) {
    let task = app.update(message);
    drive(app, task);
}

/// Kot ver taking the line's first Z away: one Z of two would stay, so the command asks and writes nothing.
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

/// The line's two Zs as the drawing holds them.
fn zs(app: &App, uid: &str) -> (Option<f64>, Option<f64>) {
    let model = &app.document.as_ref().expect("a drawing").model;
    let slot = model.slot_of(kentos_domain::Uuid::parse_str(uid).expect("an id")).expect("the line");
    let e = serde_json::to_value(model.get(slot).expect("the line")).expect("json");
    // The contract writes a line's Zs in its two points (docs/adr/9407 decision 16).
    (e["a"]["z"].as_f64(), e["b"]["z"].as_f64())
}

fn working_elevation(app: &App) -> Option<f64> {
    app.document.as_ref().expect("a drawing").settings().working_elevation
}

#[test]
fn the_card_follows_the_question_and_kapat_a_write_since_or_another_drawing_take_it_away() {
    let (mut app, uid) = drawn();
    let answer = ask(&mut app, &uid);
    assert_eq!(answer["status"], "needs_input", "{answer}");
    assert_eq!(answer["error"]["code"], "mixed_dimensions");
    assert_eq!(answer["error"]["uids"], json!([uid]));
    assert_eq!(zs(&app, &uid), (Some(10.0), Some(20.0)), "nothing written");
    assert!(shows(&app, TITLE), "the card is over the drawing");
    assert!(shows(&app, "Z'siz yaz"));
    // Another message does not take it away; Kapat does, and writes nothing.
    settle(&mut app, Message::Swallowed);
    assert!(app.mixed.asked.is_some());
    let revision = app.document.as_ref().expect("a drawing").model.revision();
    settle(&mut app, Message::MixedNotice(Event::Close));
    assert!(app.mixed.asked.is_none() && !shows(&app, TITLE));
    assert_eq!(app.document.as_ref().expect("a drawing").model.revision(), revision);
    // A write since the question: the call was asked of the drawing as it was.
    ask(&mut app, &uid);
    assert!(app.mixed.asked.is_some());
    let layer = app.document.as_ref().expect("a drawing").model.layers().active().to_owned();
    command(&mut app, "cad.entities.create", json!({ "layerId": layer, "objects": [{ "geometry": line(None, None) }] }));
    settle(&mut app, Message::Swallowed);
    assert!(app.mixed.asked.is_none(), "a write since takes the card away");
    // Another drawing in a tab of its own takes the card away; back on this one, the question does not come again.
    ask(&mut app, &uid);
    assert!(app.mixed.asked.is_some());
    let a = app.document.as_ref().expect("a drawing").session;
    let dir = crate::files_testing::scratch("karisik-boyut");
    let b = dir.join("b.kcad");
    crate::document::write(&drawing(1).model.to_snapshot_v2(), &b).expect("writes");
    settle(&mut app, Message::Opening(crate::opening::Event::PickedTab(Some(b))));
    // A project type to choose for the bare file may be asked; not this test's.
    app.dialog = None;
    assert_ne!(app.document.as_ref().map(|d| d.session), Some(a), "the other drawing in front");
    assert!(app.mixed.asked.is_none(), "another drawing takes the card away");
    // An answer after the card went is nothing: the call is not run again.
    settle(&mut app, Message::MixedNotice(Event::Answer(kentos_commands::MixedDimensions::Work)));
    assert!(app.mixed.asked.is_none());
    let back = (0..2)
        .find(|&i| {
            settle(&mut app, Message::DocTabs(crate::doc_tabs::Event::Show(i)));
            app.document.as_ref().is_some_and(|d| d.session == a)
        })
        .expect("the first drawing's tab");
    assert!(back < 2);
    assert!(app.mixed.asked.is_none() && !shows(&app, TITLE), "what it was asked before does not come again");
    assert_eq!(zs(&app, &uid), (Some(10.0), Some(20.0)), "nothing written");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `work` says what it gave. A window open on the drawing has the card over it: under the window's dimmed back a press
/// on the card would close the window (docs/adr/9407 decision 17). A question that was not the window's leaves the
/// window open when it is answered.
#[test]
fn work_says_what_it_gave_and_the_card_is_over_a_window() {
    let (mut app, uid) = drawn();
    ask(&mut app, &uid);
    settle(&mut app, Message::MixedNotice(Event::Answer(kentos_commands::MixedDimensions::Work)));
    let said = crate::files_testing::last_said(&app);
    assert!(said.contains("Kot ver: Z'siz köşeler çalışma kotunu (0.000 m) aldı."), "{said}");
    settle(&mut app, Message::Run("edit.undo"));
    ask(&mut app, &uid);
    settle(&mut app, Message::Run("file.settings"));
    assert!(app.dialog.is_some(), "Proje ayarları");
    assert!(app.mixed_notice_view().is_none(), "not under the window");
    assert!(app.mixed_notice_over_window().is_some(), "over it");
    assert!(shows(&app, TITLE));
    settle(&mut app, Message::MixedNotice(Event::Answer(kentos_commands::MixedDimensions::Work)));
    assert!(app.dialog.is_some(), "the question was not the window's");
    assert_eq!(zs(&app, &uid), (Some(0.0), Some(20.0)));
}

#[test]
fn the_answers_run_the_call_again_in_one_undo_step() {
    let (mut app, uid) = drawn();
    ask(&mut app, &uid);
    settle(&mut app, Message::MixedNotice(Event::Answer(kentos_commands::MixedDimensions::Work)));
    // No working elevation set: 0.
    assert_eq!(zs(&app, &uid), (Some(0.0), Some(20.0)));
    assert!(app.mixed.asked.is_none());
    settle(&mut app, Message::Run("edit.undo"));
    assert_eq!(zs(&app, &uid), (Some(10.0), Some(20.0)), "one undo step");
    ask(&mut app, &uid);
    settle(&mut app, Message::MixedNotice(Event::Answer(kentos_commands::MixedDimensions::Drop)));
    assert_eq!(zs(&app, &uid), (None, None));
    let said = crate::files_testing::last_said(&app);
    assert!(said.contains("1 nesne Z'siz yazıldı"), "{said}");
}

#[test]
fn proje_ayarlari_writes_the_working_elevation_through_the_command_and_other_saves_keep_it() {
    let (mut app, uid) = drawn();
    let send = |app: &mut App, e: SettingsEvent| settle(app, settings_message(e));
    settle(&mut app, Message::Run("file.settings"));
    assert!(shows(&app, "Çalışma kotu"), "Genel's row");
    send(&mut app, SettingsEvent::WorkingElevation(-3.5));
    send(&mut app, SettingsEvent::Save);
    assert!(app.project.is_none(), "Kaydet closes the window");
    assert_eq!(working_elevation(&app), Some(-3.5));
    // A setting is an edit of the project, not an undo step (docs/adr/0248 §5): Geri al takes the line away, not it.
    settle(&mut app, Message::Run("edit.undo"));
    assert_eq!(working_elevation(&app), Some(-3.5));
    settle(&mut app, Message::Run("edit.redo"));
    // A save of another setting keeps it; the card's answer takes it.
    settle(&mut app, Message::Run("file.settings"));
    send(&mut app, SettingsEvent::AutoSelect(false));
    send(&mut app, SettingsEvent::Save);
    assert_eq!(working_elevation(&app), Some(-3.5));
    ask(&mut app, &uid);
    settle(&mut app, Message::MixedNotice(Event::Answer(kentos_commands::MixedDimensions::Work)));
    assert_eq!(zs(&app, &uid), (Some(-3.5), Some(20.0)));
    // Genel's Varsayılana döndür: 0, the setting taken away.
    settle(&mut app, Message::Run("file.settings"));
    send(&mut app, SettingsEvent::ResetSection);
    send(&mut app, SettingsEvent::Save);
    assert_eq!(working_elevation(&app), None);
}

/// What each text field in the window shows.
fn fields(app: &App) -> Vec<String> {
    use std::sync::{Arc, Mutex};

    use iced::advanced::widget::operation::TextInput;
    use iced::advanced::widget::{Id, Operation};

    struct Texts(Arc<Mutex<Vec<String>>>);
    impl Operation for Texts {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text_input(&mut self, _: Option<&Id>, _: iced::Rectangle, state: &mut dyn TextInput) {
            if let Ok(mut texts) = self.0.lock() {
                texts.push(state.text().to_owned());
            }
        }
    }
    let texts = Arc::new(Mutex::new(Vec::new()));
    offscreen(SIZE).operate(app.view(), Box::new(Texts(texts.clone())));
    texts.lock().map(|t| t.clone()).unwrap_or_default()
}

/// Çalışma kotu typed as a person types it: clicked, the keys, Enter, Kaydet.
fn type_elevation(app: &mut App, typed: &str) {
    let mut put = |app: &mut App, message| settle(app, message);
    settle(app, Message::Run("file.settings"));
    let mut shot = offscreen(SIZE);
    shot.settle(app, App::view, &mut put);
    let at = crate::typing_tests::field_beside(&mut shot, app, "Çalışma kotu");
    shot.input(app, App::view, &mut put, Input::Click(at));
    shot.input(app, App::view, &mut put, Input::Type(typed.into()));
    shot.input(app, App::view, &mut put, Input::Key(key::Named::Enter));
    settle(app, settings_message(SettingsEvent::Save));
}

#[test]
fn the_working_elevation_is_typed_and_shown_in_the_drawings_unit_to_its_last_digit() {
    let (mut app, _) = drawn();
    // Typed to the tenth of a millimetre, kept: the field does not round it to the drawing's shown decimals.
    type_elevation(&mut app, "1203.7564");
    assert_eq!(working_elevation(&app), Some(1203.7564));
    settle(&mut app, Message::Run("file.settings"));
    assert!(fields(&app).iter().any(|t| t == "1203.7564"), "{:?}", fields(&app));
    settle(&mut app, Message::Project(Box::new(crate::project::Event::Close)));
    // A local millimetre drawing: typed and shown in millimetres, kept in metres as the geometry is.
    let model = &mut app.document.as_mut().expect("a drawing").model;
    let mut s = model.settings().clone();
    (s.srid, s.second_srid, s.custom_crs) = (0, None, None);
    s.drawing_unit = Some(kentos_commands::DrawingUnit::Mm);
    model.set_settings(s);
    type_elevation(&mut app, "1250");
    assert_eq!(working_elevation(&app), Some(1.25));
    type_elevation(&mut app, "2 m + 5 cm");
    assert_eq!(working_elevation(&app), Some(2.05));
    settle(&mut app, Message::Run("file.settings"));
    assert!(fields(&app).iter().any(|t| t == "2050"), "{:?}", fields(&app));
}

/// A picture's name and what is done before it is taken (the drawn line's id given).
type Shot = (&'static str, fn(&mut App, &str));

/// The card over the drawing, Proje ayarları › Genel's row and the card over that window, light and dark, for a person
/// to look at:
///
/// ```text
/// cargo test -p kentos-desktop --lib mixed_notice_tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    crate::drawing_fonts::load();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/gm24");
    std::fs::create_dir_all(&out).expect("a folder");
    let mut update = |app: &mut App, message| {
        let task = app.update(message);
        drive(app, task);
    };
    for (theme, size) in [("light", SIZE), ("dark", Size::new(1100.0, 760.0))] {
        let shots: [Shot; 3] = [
            ("01-kart", |app, uid| {
                let _ = ask(app, uid);
            }),
            ("02-ayar", |app, _| {
                let _ = app.update(Message::Run("file.settings"));
                let _ = app.update(settings_message(SettingsEvent::WorkingElevation(1203.75)));
            }),
            ("03-pencere-ustunde", |app, uid| {
                let _ = ask(app, uid);
                let _ = app.update(Message::Run("file.settings"));
            }),
        ];
        for (name, prepare) in shots {
            let (mut app, uid) = drawn();
            crate::files_testing::themed(&mut app, theme);
            let _ = app.update(Message::WindowResized(size));
            let model = &mut app.document.as_mut().expect("a drawing").model;
            let mut settings = model.settings().clone();
            settings.working_elevation = Some(1203.75);
            model.set_settings(settings);
            prepare(&mut app, &uid);
            let mut snapshot = kentos_ui::snapshot::Snapshot::new(size).expect("a renderer");
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("{name}-{theme}.png"));
            snapshot.render(app.view(), &app.theme()).save(&file).expect("writes");
            println!("{}", file.display());
        }
    }
}
