//! A double click on an object opens its editor (docs/adr/9506): real presses on the drawing area.

use iced::{Point, Rectangle, Size};
use kentos_commands::DocumentSnapshotV1;

use crate::app::{App, Message, Panel};
use crate::document::Document;
use crate::selecting::tests::{at, click};
use crate::viewport::Event;

/// A trace drawing open in an area of 800 × 600 at 0.125 m per pixel around (`de`, `dn`).
fn drawing(json: &str, de: f64, dn: f64) -> App {
    let (mut app, _) = App::boot(None);
    let snapshot = DocumentSnapshotV1::from_json(json).expect("the drawing reads");
    let doc = Document::new(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    let _ = app.update(Message::Viewport(Event::Resized(Rectangle::new(
        Point::ORIGIN,
        Size::new(800.0, 600.0),
    ))));
    app.viewport.camera.center = kentos_interaction::Vec2::new(487000.0 + de, 4420000.0 + dn);
    app.viewport.camera.scale = 8.0;
    app
}

fn hatch_drawing() -> App {
    drawing(
        include_str!("../../../../fixtures/interaction/v1/hatch.kcad"),
        0.0,
        0.0,
    )
}

fn double_click(app: &mut App, de: f32, dn: f32) {
    click(app, de, dn);
    click(app, de, dn);
}

fn selected(app: &App) -> Vec<u32> {
    app.selection.ids().iter().map(|s| s.0).collect()
}

#[test]
fn a_polyline_opens_in_the_curve_editor_and_a_hatch_in_its_own() {
    let mut app = hatch_drawing();
    click(&mut app, 7.5, 0.0);
    assert!(!app.session.is_running(), "one click only selects");
    click(&mut app, 7.5, 0.0);
    assert_eq!(app.session.tool_id(), "curveEdit");
    assert_eq!(selected(&app), [8]);
    let _ = app.run("tool.cancel");
    let _ = app.run("tool.cancel");
    assert!(!app.session.is_running());
    assert!(
        selected(&app).is_empty(),
        "the next Sil takes only what is picked for it"
    );

    let mut app = hatch_drawing();
    let _ = app.run("tool.hatch");
    click(&mut app, -26.0, -4.0);
    let _ = app.run("tool.cancel");
    app.selection.clear();
    double_click(&mut app, -26.0, -4.0);
    assert_eq!(app.session.tool_id(), "hatchEdit");
}

#[test]
fn a_block_opens_in_the_block_editor_and_one_with_attributes_in_its_values() {
    let mut app = drawing(
        include_str!("../../../../fixtures/interaction/v1/blocks.kcad"),
        10.0,
        8.0,
    );
    // The manhole at (10, 8.5): its inner circle.
    double_click(&mut app, 0.5, 0.5);
    assert!(app.cad.block_editor.is_some());

    let mut app = drawing(
        include_str!("../../../../fixtures/interaction/v1/block-attributes.kcad"),
        10.0,
        8.0,
    );
    app.docks.close(Panel::Properties);
    double_click(&mut app, 0.5, 0.5);
    assert!(app.cad.block_editor.is_none());
    assert_eq!(selected(&app), [3]);
    assert!(app.docks.is_shown(Panel::Properties));
}

#[test]
fn a_line_shows_its_properties() {
    let mut app = crate::selecting::tests::objects();
    app.docks.close(Panel::Properties);
    double_click(&mut app, -14.0, -12.0);
    assert!(!app.session.is_running());
    assert_eq!(selected(&app), [1]);
    assert!(app.docks.is_shown(Panel::Properties));
}

/// Two quick clicks far apart on one object, and Shift's clicks, are not a double click.
#[test]
fn quick_clicks_apart_or_with_shift_open_nothing() {
    let mut app = crate::selecting::tests::objects();
    app.docks.close(Panel::Properties);
    click(&mut app, -14.0, -12.0);
    click(&mut app, -18.0, -12.0);
    assert!(!app.docks.is_shown(Panel::Properties));
    let _ = app.update(Message::Modifiers(iced::keyboard::Modifiers::SHIFT));
    double_click(&mut app, -18.0, -12.0);
    let _ = app.update(Message::Modifiers(iced::keyboard::Modifiers::empty()));
    assert!(!app.docks.is_shown(Panel::Properties));
    assert!(selected(&app).is_empty(), "Shift took it out");
}

/// A right click while a grip is hot opens the grip's menu: its other modes, the base point, copying, the reference, undo
/// and leaving.
#[test]
fn a_right_click_on_a_hot_grip_opens_its_menu() {
    let mut app = crate::selecting::tests::objects();
    click(&mut app, -14.0, -12.0);
    click(&mut app, -24.0, -12.0);
    assert!(app.session.grip_active());
    let p = at(-20.0, -10.0);
    let _ = app.update(Message::Viewport(Event::RightPressed(p)));
    let _ = app.update(Message::Viewport(Event::RightClick(p)));
    assert!(app.session.grip_active(), "the grip stays hot");
    let menu = format!("{:?}", app.drawing_menu_items());
    for word in [
        "Taşı", "Döndür", "Ölçekle", "Aynala", "Taban", "Kopya", "Geri", "Çık",
    ] {
        assert!(menu.contains(word), "{word}: {menu}");
    }
}
