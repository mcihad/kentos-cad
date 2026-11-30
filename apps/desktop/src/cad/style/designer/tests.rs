//! Sembol tasarımcısı as the user drives it: a new symbol from Stil
//! yöneticisi, the layer list's edits and their undo, the form's fields as
//! typed (numbers, dashes, colours, expressions), ↑ and ↓, saving to
//! Kitaplığım and to the project, a system symbol's copy, the question on
//! closing, a layer style's symbol handed back with Uygula, pictures taken in.

use crate::gis;
use iced::widget::Id;
use kentos_native_style::designer::{LayerPath, Patch, set};
use kentos_native_style::library::Source;
use kentos_native_style::preview::Geometry;
use kentos_native_style::renderer::GeometryClass;
use serde_json::{Value, json};

use super::{Designer, Edit, Event, Focus, Target, field_id};
use crate::app::{App, Dialog, Message};
use crate::files_testing::{app_with_drawing, scratch};
use crate::style::layer_style::{Event as LayerEvent, Kind, SetAt};
use crate::style::manager::Event as ManagerEvent;

const DOUBLE: &str = "temel.cizgi.cift";

fn de(app: &mut App, e: Event) {
    let _ = app.update(Message::Cad(crate::cad::Event::Designer(Box::new(e))));
}

fn sm(app: &mut App, e: ManagerEvent) {
    let _ = app.update(Message::Cad(crate::cad::Event::StyleManager(Box::new(e))));
}

fn designer(app: &App) -> &Designer {
    app.cad
        .styles
        .designer
        .as_ref()
        .expect("the designer is open")
}

fn layers(app: &App) -> Vec<Value> {
    designer(app).draft.symbol["layers"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

fn types(app: &App) -> Vec<String> {
    layers(app)
        .iter()
        .map(|l| l["type"].as_str().unwrap_or("").to_owned())
        .collect()
}

fn said(app: &App) -> String {
    designer(app)
        .said()
        .map(|(t, _)| t.clone())
        .unwrap_or_default()
}

/// A field typed into on the chosen layer.
fn typed(app: &mut App, key: &str, text: &str, patch: Option<Patch>) {
    let at = designer(app).selected;
    de(
        app,
        Event::Edit(Edit {
            at,
            key: key.into(),
            text: Some(text.into()),
            patch,
            focus: None,
        }),
    );
}

/// The app with the sample drawing, Kitaplığım in a scratch folder and Stil yöneticisi open.
fn with_manager(name: &str) -> (App, std::path::PathBuf) {
    let mut app = app_with_drawing();
    let dir = scratch(name);
    assert_eq!(app.cad.styles.open_user_library(&dir), None);
    let _ = app.update(Message::Run("style.manager"));
    (app, dir)
}

#[test]
fn a_new_symbol_is_made_saved_and_shown_in_the_manager() {
    let (mut app, dir) = with_manager("yeni");
    sm(&mut app, ManagerEvent::NewSymbol("fill"));
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::style::designer::SYMBOL_DESIGNER
        )))
    );
    let d = designer(&app);
    assert_eq!(d.draft.name, "Yeni alan sembolü");
    assert_eq!(d.draft.path, vec!["Sembollerim".to_owned()]);
    assert_eq!(d.title(), "Alan sembolü tasarımcısı");
    assert_eq!(types(&app), ["simpleFill"]);
    assert_eq!(d.sample, Geometry::Area);
    // Unchanged, Vazgeç closes without a question, back to the manager.
    de(&mut app, Event::Close);
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::style::manager::STYLE_MANAGER
        )))
    );
    assert!(app.cad.styles.designer.is_none());

    sm(&mut app, ManagerEvent::NewSymbol("fill"));
    de(&mut app, Event::Add("hatchFill", None));
    de(&mut app, Event::Add("simpleLine", None));
    assert_eq!(types(&app), ["simpleFill", "hatchFill", "simpleLine"]);
    assert_eq!(designer(&app).selected, LayerPath::Top(2));
    assert_eq!(designer(&app).title(), "Alan sembolü tasarımcısı •");
    // An area's line starts at the area's width.
    assert_eq!(layers(&app)[2]["width"], json!(0.25));
    de(&mut app, Event::Name("Bahçe alanı".into()));
    de(&mut app, Event::Path("Sembollerim / Alanlar".into()));
    // Kaydet writes the symbol, closes the window and says where it went.
    de(&mut app, Event::Save);
    assert!(
        app.cad.styles.designer.is_none(),
        "Kaydet closes the designer"
    );
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::style::manager::STYLE_MANAGER
        )))
    );
    let notice = app
        .toasts
        .iter()
        .last()
        .map(|(_, t, _)| t.title().to_owned());
    assert_eq!(notice.as_deref(), Some("“Bahçe alanı” kaydedildi"));
    let id = app
        .cad
        .styles
        .manager
        .as_ref()
        .and_then(|m| m.selected.clone())
        .expect("the manager shows the saved symbol");
    let (item, source) = app.cad.styles.library.get(&id).expect("in the library");
    assert_eq!(source, Source::User);
    assert_eq!(item.name(), "Bahçe alanı");
    assert_eq!(item.path(), ["Sembollerim", "Alanlar"]);
    assert_eq!(
        item.symbol().expect("a symbol")["layers"][1]["type"],
        "hatchFill"
    );
    // Kept in Kitaplığım's file at once.
    let text = std::fs::read_to_string(dir.join(crate::style::user_library::FILE))
        .expect("Kitaplığım's file");
    assert!(text.contains("Bahçe alanı"));
    // The manager shows it where it now is.
    let m = app.cad.styles.manager.as_ref().expect("the manager stays");
    assert_eq!(m.selected.as_deref(), Some(id.as_str()));
    assert_eq!(
        m.at,
        (
            Source::User,
            vec!["Sembollerim".to_owned(), "Alanlar".to_owned()]
        )
    );
    // Opened again, a second Kaydet updates the same item.
    sm(&mut app, ManagerEvent::Edit(id.clone()));
    de(&mut app, Event::Add("patternFill", None));
    de(&mut app, Event::Save);
    assert!(app.cad.styles.designer.is_none());
    let (item, _) = app.cad.styles.library.get(&id).expect("still there");
    assert_eq!(
        item.symbol().expect("a symbol")["layers"]
            .as_array()
            .map(Vec::len),
        Some(4)
    );
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::style::manager::STYLE_MANAGER
        )))
    );
}

#[test]
fn the_list_s_edits_and_their_undo() {
    let (mut app, _dir) = with_manager("liste");
    sm(&mut app, ManagerEvent::NewSymbol("line"));
    assert_eq!(designer(&app).draft.name, "Yeni çizgi sembolü");
    de(&mut app, Event::Add("markerLine", None));
    assert_eq!(designer(&app).selected, LayerPath::Top(1));
    // A layer that places markers takes marker layers too.
    de(&mut app, Event::Add("text", Some(1)));
    assert_eq!(designer(&app).selected, LayerPath::Child(1, 1));
    assert_eq!(layers(&app)[1]["marker"]["layers"][1]["type"], "text");
    de(&mut app, Event::Up);
    assert_eq!(designer(&app).selected, LayerPath::Child(1, 0));
    assert_eq!(layers(&app)[1]["marker"]["layers"][0]["type"], "text");
    de(&mut app, Event::Duplicate);
    assert_eq!(designer(&app).selected, LayerPath::Child(1, 1));
    assert_eq!(layers(&app)[1]["marker"]["layers"][1]["id"], "2");
    de(&mut app, Event::Select(LayerPath::Top(0)));
    de(&mut app, Event::Down);
    assert_eq!(types(&app), ["markerLine", "simpleLine"]);
    de(&mut app, Event::Remove);
    assert_eq!(types(&app), ["markerLine"]);
    // The last layer stays.
    de(&mut app, Event::Select(LayerPath::Top(0)));
    de(&mut app, Event::Remove);
    assert_eq!(types(&app), ["markerLine"]);
    assert_eq!(said(&app), "Sembolün en az bir katmanı olmalı.");
    // Switched off and on.
    de(&mut app, Event::Enabled(LayerPath::Top(0), false));
    assert_eq!(layers(&app)[0]["enabled"], json!(false));
    de(&mut app, Event::Enabled(LayerPath::Top(0), true));
    assert!(layers(&app)[0].get("enabled").is_none());
    // Undo goes back step by step, redo forward.
    de(&mut app, Event::Undo);
    assert_eq!(layers(&app)[0]["enabled"], json!(false));
    de(&mut app, Event::Undo);
    de(&mut app, Event::Undo);
    assert_eq!(types(&app), ["markerLine", "simpleLine"]);
    de(&mut app, Event::Redo);
    assert_eq!(types(&app), ["markerLine"]);
    // ↑ and ↓ with no field holding the keyboard move along the rows.
    de(&mut app, Event::Undo);
    de(&mut app, Event::Select(LayerPath::Top(0)));
    de(
        &mut app,
        Event::Arrow {
            up: false,
            shift: false,
            focus: Focus::default(),
        },
    );
    assert_eq!(designer(&app).selected, LayerPath::Child(0, 0));
    // A field holding the keyboard keeps ↑ ↓ from the list.
    de(
        &mut app,
        Event::Arrow {
            up: false,
            shift: false,
            focus: Focus {
                id: None,
                any: true,
            },
        },
    );
    assert_eq!(designer(&app).selected, LayerPath::Child(0, 0));
}

#[test]
fn fields_as_typed() {
    let (mut app, _dir) = with_manager("alanlar");
    sm(&mut app, ManagerEvent::NewSymbol("line"));
    let width = |app: &App| layers(app)[0]["width"].clone();
    // A comma is the point; the text stays as typed.
    typed(&mut app, "width", "0,5", Some(set("width", json!(0.5))));
    assert_eq!(width(&app), json!(0.5));
    assert_eq!(
        designer(&app).typed.get("width").map(String::as_str),
        Some("0,5")
    );
    // Enter gives the value's own text back.
    de(&mut app, Event::Settle("width".into()));
    assert!(!designer(&app).typed.contains_key("width"));
    // ↑ with the field holding the keyboard: a tenth up, ten with Shift.
    de(
        &mut app,
        Event::Arrow {
            up: true,
            shift: false,
            focus: Focus {
                id: Some(field_id("width")),
                any: true,
            },
        },
    );
    assert_eq!(width(&app), json!(0.6));
    de(
        &mut app,
        Event::Arrow {
            up: false,
            shift: true,
            focus: Focus {
                id: Some(field_id("width")),
                any: true,
            },
        },
    );
    // Not below the field's bound.
    assert_eq!(width(&app), json!(0));
    // Typing within a second is one undo step; Enter ends it.
    de(&mut app, Event::Settle("width".into()));
    typed(&mut app, "width", "1", Some(set("width", json!(1))));
    typed(&mut app, "width", "1.2", Some(set("width", json!(1.2))));
    de(&mut app, Event::Undo);
    assert_eq!(width(&app), json!(0));
    // An unknown field is left alone.
    de(
        &mut app,
        Event::Arrow {
            up: true,
            shift: false,
            focus: Focus {
                id: Some(Id::from("başka")),
                any: true,
            },
        },
    );
    assert_eq!(width(&app), json!(0));
}

#[test]
fn a_system_symbol_is_copied_and_the_copy_opens() {
    let (mut app, _dir) = with_manager("kopya");
    sm(&mut app, ManagerEvent::Press(DOUBLE.into()));
    sm(&mut app, ManagerEvent::Edit(DOUBLE.into()));
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::style::designer::SYMBOL_DESIGNER
        )))
    );
    let Target::Library {
        id: Some(id),
        source: Source::User,
    } = designer(&app).target.clone()
    else {
        panic!("a copy in Kitaplığım");
    };
    assert_ne!(id, DOUBLE);
    let (item, source) = app.cad.styles.library.get(&id).expect("the copy");
    assert_eq!(source, Source::User);
    assert_eq!(item.path().first(), Some(&"Sembollerim"));
    assert_eq!(designer(&app).draft.name, item.name());
    assert_eq!(designer(&app).title(), "Çizgi sembolü tasarımcısı");
    assert!(!designer(&app).dirty());
    // The system symbol itself stays as it was.
    assert!(!app.cad.styles.library.can_edit(DOUBLE));
}

#[test]
fn closing_with_changes_asks_first() {
    let (mut app, _dir) = with_manager("soru");
    sm(&mut app, ManagerEvent::NewSymbol("marker"));
    de(&mut app, Event::Add("text", None));
    // Esc asks; Esc again answers “stay”.
    app.close_dialog();
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::style::designer::SYMBOL_DESIGNER
        )))
    );
    assert!(designer(&app).asking);
    app.close_dialog();
    assert!(!designer(&app).asking);
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::style::designer::SYMBOL_DESIGNER
        )))
    );
    // Kaydetmeden kapat.
    de(&mut app, Event::Close);
    de(&mut app, Event::Discard);
    assert!(app.cad.styles.designer.is_none());
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::style::manager::STYLE_MANAGER
        )))
    );
    let before = app.cad.styles.library.items(Some(Source::User)).len();
    // Kaydet ve kapat.
    sm(&mut app, ManagerEvent::NewSymbol("marker"));
    de(&mut app, Event::Add("text", None));
    de(&mut app, Event::Close);
    de(&mut app, Event::SaveAndClose);
    assert!(app.cad.styles.designer.is_none());
    assert_eq!(
        app.cad.styles.library.items(Some(Source::User)).len(),
        before + 1
    );
}

#[test]
fn a_symbol_that_is_not_valid_is_not_saved() {
    let (mut app, _dir) = with_manager("gecersiz");
    sm(&mut app, ManagerEvent::NewSymbol("fill"));
    let at = designer(&app).selected;
    de(
        &mut app,
        Event::Edit(Edit {
            at,
            key: "color".into(),
            text: None,
            patch: Some(set("color", Value::Null)),
            focus: None,
        }),
    );
    de(&mut app, Event::Save);
    assert_eq!(
        said(&app),
        "Kaydedilemedi: sembol › katman 1: renk geçerli bir renk değil (#RRGGBB, #RRGGBBAA, ink, paper, fg, fg-dim)"
    );
    assert!(designer(&app).dirty());
}

#[test]
fn a_layer_style_s_symbol_is_handed_back_with_uygula() {
    let mut app = app_with_drawing();
    let _ = app.update(Message::Cad(crate::cad::Event::LayerStyle(
        LayerEvent::Open(Some("parsel".into())),
    )));
    let _ = app.update(Message::Cad(crate::cad::Event::LayerStyle(
        LayerEvent::Kind(Kind::Single),
    )));
    let start = super::slot_symbol(&app.cad.styles.library, None, None, GeometryClass::Fill)
        .expect("the default");
    let _ = app.update(Message::Cad(crate::cad::Event::LayerStyle(
        LayerEvent::Design(
            SetAt::Single,
            GeometryClass::Fill,
            "Tek sembol (alan)".into(),
            start,
        ),
    )));
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::style::designer::SYMBOL_DESIGNER
        )))
    );
    assert_eq!(designer(&app).title(), "Tek sembol (alan): alan sembolü");
    de(&mut app, Event::Add("hatchFill", None));
    de(&mut app, Event::Save);
    assert!(app.cad.styles.designer.is_none());
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::style::layer_style::LAYER_STYLE
        )))
    );
    let window = app.cad.styles.layer_style.as_ref().expect("open");
    let got = window
        .single
        .get(GeometryClass::Fill)
        .expect("the slot's symbol");
    assert_eq!(got["layers"][2]["type"], "hatchFill");
    // Nothing reached the library.
    assert!(app.cad.styles.library.items(Some(Source::User)).is_empty());
}

#[test]
fn a_slot_starts_from_what_it_shows() {
    let app = app_with_drawing();
    let lib = &app.cad.styles.library;
    let simple = json!({ "type": "line", "layers": [{ "id": "l", "type": "simpleLine", "color": "#FF0000", "width": 0.5 }] });
    // The plain look the slot shows, not a default.
    assert_eq!(
        super::slot_symbol(lib, None, Some(&simple), GeometryClass::Line),
        Some(simple.clone())
    );
    // A library symbol is copied.
    let linked = json!({ "ref": DOUBLE });
    assert_eq!(
        super::slot_symbol(lib, Some(&linked), Some(&simple), GeometryClass::Line),
        lib.symbol(DOUBLE).cloned()
    );
    // A missing library symbol cannot be edited.
    let gone = json!({ "ref": "silinmis" });
    assert_eq!(
        super::slot_symbol(lib, Some(&gone), Some(&simple), GeometryClass::Line),
        None
    );
}

#[test]
fn a_picture_comes_in_for_an_image_field() {
    let (mut app, _dir) = with_manager("resim");
    sm(&mut app, ManagerEvent::NewSymbol("marker"));
    de(&mut app, Event::Add("svg", None));
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><script>x()</script><circle cx="5" cy="5" r="4"/></svg>"#;
    de(
        &mut app,
        Event::AssetPicked("asset".into(), Some(("agac.svg".into(), svg.to_vec()))),
    );
    assert_eq!(said(&app), "“agac” Kitaplığım'a eklendi.");
    let asset = layers(&app)[1]["asset"].as_str().unwrap_or("").to_owned();
    let item = app
        .cad
        .styles
        .library
        .asset(&asset)
        .expect("in the library");
    assert_eq!(item.path(), ["Çizimlerim"]);
    assert!(!item.data().unwrap_or("").contains("script"));
    // Text that is not a drawing is refused.
    de(
        &mut app,
        Event::AssetPicked("asset".into(), Some(("not.txt".into(), b"hello".to_vec()))),
    );
    assert_eq!(said(&app), "“not.txt” bir SVG çizimi değil.");
}

#[test]
fn the_preview_s_scale() {
    let (mut app, _dir) = with_manager("olcek");
    sm(&mut app, ManagerEvent::NewSymbol("line"));
    assert_eq!(designer(&app).px_per_mm, 4.0);
    de(&mut app, Event::Wheel(1.0));
    assert_eq!(designer(&app).px_per_mm, 5.0);
    de(&mut app, Event::Zoom(1.0 / 1.25));
    assert_eq!(designer(&app).px_per_mm, 4.0);
    for _ in 0..40 {
        de(&mut app, Event::Wheel(-1.0));
    }
    assert_eq!(designer(&app).px_per_mm, 1.0);
    de(&mut app, Event::RealSize);
    assert!((designer(&app).px_per_mm - 96.0 / 25.4).abs() < 1e-12);
    de(&mut app, Event::Sample(Geometry::Bent));
    assert_eq!(designer(&app).sample, Geometry::Bent);
}

#[test]
fn every_layer_type_s_form_builds() {
    let (mut app, _dir) = with_manager("formlar");
    for (kind, types) in [
        (
            "fill",
            &[
                "hatchFill",
                "patternFill",
                "imageFill",
                "simpleLine",
                "markerLine",
                "centroidMarker",
            ][..],
        ),
        ("marker", &["shape", "text", "svg", "raster"][..]),
    ] {
        sm(&mut app, ManagerEvent::NewSymbol(kind));
        let _ = app.view();
        for t in types {
            de(&mut app, Event::Add(t, None));
            let _ = app.view();
        }
        // The expressions' fields, a wave and a rectangle.
        de(&mut app, Event::Select(LayerPath::Top(1)));
        let at = designer(&app).selected;
        de(
            &mut app,
            Event::Edit(Edit {
                at,
                key: "color".into(),
                text: None,
                patch: Some(set("color", json!({ "expr": "", "fallback": "ink" }))),
                focus: Some("color:expr".into()),
            }),
        );
        let _ = app.view();
        de(&mut app, Event::Close);
        de(&mut app, Event::Discard);
    }
    sm(&mut app, ManagerEvent::NewSymbol("line"));
    let at = designer(&app).selected;
    de(
        &mut app,
        Event::Edit(Edit {
            at,
            key: "wave".into(),
            text: None,
            patch: Some(set(
                "wave",
                json!({ "shape": "sine", "length": 5, "amplitude": 0.8, "offsetAlong": 0 }),
            )),
            focus: None,
        }),
    );
    let _ = app.view();
    de(&mut app, Event::Close);
    de(&mut app, Event::Discard);
    // Over Katman stili too.
    let _ = app.update(Message::Cad(crate::cad::Event::LayerStyle(
        LayerEvent::Open(Some("parsel".into())),
    )));
    let _ = app.update(Message::Cad(crate::cad::Event::LayerStyle(LayerEvent::Design(
        SetAt::Single,
        GeometryClass::Marker,
        "Tek sembol (nokta)".into(),
        json!({ "type": "marker", "layers": [{ "id": "0", "type": "shape", "shape": "rectangle", "size": 3 }] }),
    ))));
    let _ = app.view();
    de(&mut app, Event::Close);
    let _ = app.view();
}

/// A key press as the window gives it.
fn press(
    app: &mut App,
    key: iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
    text: Option<&str>,
) {
    use iced::keyboard::key::{NativeCode, Physical};
    let _ = app.update(Message::Key(crate::keys::KeyPress {
        key,
        physical: Physical::Unidentified(NativeCode::Unidentified),
        modifiers,
        text: text.map(str::to_owned),
        repeat: false,
    }));
}

#[test]
fn ctrl_z_and_ctrl_y_undo_and_redo_in_the_designer() {
    use iced::keyboard::{Key, Modifiers};
    let (mut app, _dir) = with_manager("tuslar");
    sm(&mut app, ManagerEvent::NewSymbol("fill"));
    de(&mut app, Event::Add("hatchFill", None));
    assert_eq!(types(&app), ["simpleFill", "hatchFill"]);
    press(
        &mut app,
        Key::Character("z".into()),
        Modifiers::CTRL,
        Some("\u{1a}"),
    );
    assert_eq!(types(&app), ["simpleFill"]);
    press(
        &mut app,
        Key::Character("y".into()),
        Modifiers::CTRL,
        Some("\u{19}"),
    );
    assert_eq!(types(&app), ["simpleFill", "hatchFill"]);
    press(
        &mut app,
        Key::Character("Z".into()),
        Modifiers::CTRL | Modifiers::SHIFT,
        Some("\u{1a}"),
    );
    assert_eq!(
        types(&app),
        ["simpleFill", "hatchFill"],
        "nothing more to redo"
    );
    // The drawing's own undo is not reached.
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::style::designer::SYMBOL_DESIGNER
        )))
    );
    // Esc asks about the changes rather than closing.
    press(
        &mut app,
        Key::Named(iced::keyboard::key::Named::Escape),
        Modifiers::default(),
        None,
    );
    assert!(designer(&app).asking);
}

/// The chosen layer's own keys: Ctrl+↑ and Ctrl+↓ move it, Ctrl+D copies it, Delete removes it unless a field
/// holds the keyboard (the key is then the field's).
#[test]
fn the_chosen_layer_moves_copies_and_goes_by_its_keys() {
    use iced::keyboard::key::Named;
    use iced::keyboard::{Key, Modifiers};
    let (mut app, _dir) = with_manager("katman-tuslari");
    sm(&mut app, ManagerEvent::NewSymbol("fill"));
    de(&mut app, Event::Add("hatchFill", None));
    assert_eq!(types(&app), ["simpleFill", "hatchFill"]);
    press(&mut app, Key::Named(Named::ArrowUp), Modifiers::CTRL, None);
    assert_eq!(
        types(&app),
        ["hatchFill", "simpleFill"],
        "Ctrl+↑ draws the hatch first"
    );
    press(&mut app, Key::Named(Named::ArrowUp), Modifiers::CTRL, None);
    assert_eq!(
        types(&app),
        ["hatchFill", "simpleFill"],
        "already the first"
    );
    press(
        &mut app,
        Key::Named(Named::ArrowDown),
        Modifiers::CTRL,
        None,
    );
    assert_eq!(types(&app), ["simpleFill", "hatchFill"]);
    press(
        &mut app,
        Key::Character("d".into()),
        Modifiers::CTRL,
        Some("\u{4}"),
    );
    assert_eq!(types(&app), ["simpleFill", "hatchFill", "hatchFill"]);
    // Delete's focus check runs as the window's operation; its answer comes back as the event.
    let busy = super::Focus {
        id: None,
        any: true,
    };
    de(&mut app, Event::DeleteKey(busy));
    assert_eq!(
        types(&app).len(),
        3,
        "a field holding the keyboard keeps its Delete"
    );
    let free = super::Focus {
        id: None,
        any: false,
    };
    de(&mut app, Event::DeleteKey(free.clone()));
    assert_eq!(types(&app), ["simpleFill", "hatchFill"]);
    de(&mut app, Event::DeleteKey(free.clone()));
    de(&mut app, Event::DeleteKey(free));
    assert_eq!(types(&app).len(), 1, "the last layer stays");
    press(
        &mut app,
        Key::Character("z".into()),
        Modifiers::CTRL,
        Some("\u{1a}"),
    );
    assert_eq!(types(&app).len(), 2, "each key is one step of the history");
}

/// An ƒ value's expression: Ekle ▾ puts fields, variables and functions where the text ends; ε opens
/// the İfade oluşturucu on it and Tamam writes the text back with the fallback kept.
#[test]
fn an_expression_takes_fields_and_the_builder_s_text() {
    let (mut app, _dir) = with_manager("ifade");
    sm(&mut app, ManagerEvent::NewSymbol("line"));
    let at = designer(&app).selected;
    typed(
        &mut app,
        "width",
        "",
        Some(set("width", json!({ "expr": "", "fallback": 0.5 }))),
    );
    let insert = |app: &mut App, text: &str| {
        de(
            app,
            Event::ExprInsert {
                at,
                key: "width".into(),
                text: text.into(),
            },
        )
    };
    insert(&mut app, "Uzunluk");
    insert(&mut app, "*");
    insert(&mut app, "max(");
    assert_eq!(
        layers(&app)[0]["width"],
        json!({ "expr": "Uzunluk * max(", "fallback": 0.5 })
    );

    // The layer the symbol is for is the drawing's active layer: its fields are offered.
    assert_eq!(
        app.designer_layer().as_deref(),
        Some(app.document.as_ref().unwrap().model.layers().active())
    );
    de(
        &mut app,
        Event::OpenBuilder {
            at,
            key: "width".into(),
        },
    );
    let b = app.gis.builder.as_mut().expect("the builder is open");
    assert_eq!(b.source, "Uzunluk * max(");
    assert!(b.context.starts_with("Çizgi sembolü tasarımcısı"));
    b.source = "[Uzunluk] / 100".into();
    b.check.error = None;
    let _ = app.update(Message::Gis(gis::Event::Builder(
        crate::expression::Event::Ok,
    )));
    assert!(app.gis.builder.is_none());
    assert_eq!(
        layers(&app)[0]["width"],
        json!({ "expr": "[Uzunluk] / 100", "fallback": 0.5 })
    );
    // One undo step back to what Ekle ▾ made.
    de(&mut app, Event::Undo);
    assert_eq!(layers(&app)[0]["width"]["expr"], json!("Uzunluk * max("));
}

/// A generator step's number takes its expression the same way, by `step.i.field`.
#[test]
fn a_step_s_expression_is_written_in_its_step() {
    let layer = json!({
        "type": "geometryGenerator",
        "steps": [
            { "kind": "translate", "dx": 1 },
            { "kind": "circle", "radius": { "expr": "a", "fallback": 2 } }
        ]
    });
    assert_eq!(
        super::expr_text_at(&layer, "step.1.radius").as_deref(),
        Some("a")
    );
    assert_eq!(super::expr_text_at(&layer, "step.0.dx"), None);
    assert!(super::expr_patch(&layer, "step.0.dx", "b").is_none());
    assert!(super::expr_patch(&layer, "step.9.radius", "b").is_none());
    let patch = super::expr_patch(&layer, "step.1.radius", "[Yarıçap]").expect("a patch");
    let next = kentos_native_style::designer::apply_patch(&layer, &patch);
    assert_eq!(
        next["steps"][1]["radius"],
        json!({ "expr": "[Yarıçap]", "fallback": 2 })
    );
    assert_eq!(next["steps"][0], layer["steps"][0]);
}

/// An ƒ expression that does not read says why under its line; an empty one draws the fallback.
#[test]
fn an_expression_s_problem_is_said_where_it_is() {
    use crate::style::fields::expression_problem;
    let fields = [("Yön".to_owned(), 3)];
    assert_eq!(expression_problem("", &fields), None);
    assert_eq!(expression_problem("[Yön] + 90", &fields), None);
    assert_eq!(expression_problem("$alan * 2", &fields), None);
    let said = expression_problem("[Yön] +", &fields).expect("a missing value");
    assert!(said.contains("karakterde"), "{said}");
    assert!(expression_problem("yuvarla(", &fields).is_some());
}

/// G30-09 (docs/adr/9362): Çizim's Kitaplıktan seç… opens the library's drawings as cards, narrowed by name and by
/// place (Bu proje, Kitaplığım, Sistem); a card pressed gives the layer its drawing and closes the cards.
#[test]
fn a_drawing_is_chosen_from_the_cards_by_place() {
    let (mut app, _dir) = with_manager("kart");
    sm(&mut app, ManagerEvent::NewSymbol("marker"));
    de(&mut app, Event::Add("svg", None));
    let at = designer(&app).selected;
    assert_eq!(layers(&app)[at_index(at)]["type"], "svg");
    de(&mut app, Event::PickAsset("asset".into()));
    assert!(designer(&app).picker.is_some());
    let system = crate::style::asset_picker::Filter {
        query: String::new(),
        source: Some(Source::System),
    };
    let items = app.asset_items(&system, false, &|_| false);
    assert!(!items.is_empty(), "the system's drawings");
    assert!(items.iter().all(|(_, s)| *s == Source::System));
    let mine = crate::style::asset_picker::Filter {
        query: String::new(),
        source: Some(Source::User),
    };
    assert!(
        app.asset_items(&mine, false, &|_| false)
            .iter()
            .all(|(_, s)| *s == Source::User)
    );
    let id = items[0].0.id().to_owned();
    de(&mut app, Event::PickerFilter(system));
    de(&mut app, Event::PickerChose(id.clone()));
    assert!(designer(&app).picker.is_none(), "the cards close");
    assert_eq!(layers(&app)[at_index(at)]["asset"], Value::from(id));
}

fn at_index(at: LayerPath) -> usize {
    match at {
        LayerPath::Top(i) => i,
        other => panic!("a top layer: {other:?}"),
    }
}
