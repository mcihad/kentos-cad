//! 3B görünüm in its window (scene3d_view.rs, docs/adr/8060 §9, 8122): it always opens beside the plan in a window of
//! its own and never comes over the drawing.

use iced::keyboard::key::{Named, NativeCode, Physical};
use iced::keyboard::{Key, Modifiers};

use super::*;
use crate::scene3d_window::TITLE;
use crate::windows::{Event as Windows, Surface};

fn escape() -> crate::keys::KeyPress {
    crate::keys::KeyPress {
        key: Key::Named(Named::Escape),
        physical: Physical::Unidentified(NativeCode::Unidentified),
        modifiers: Modifiers::empty(),
        text: None,
        repeat: false,
    }
}

/// Its own window, the platform having made it.
fn opened(app: &mut App) -> iced::window::Id {
    let id = app.windows.of(Surface::Scene3d).expect("its own window").id;
    let _ = app.update(Message::Windows(Windows::Opened(id)));
    id
}

#[test]
fn the_window_always_opens_beside_the_plan_never_over_the_drawing() {
    let mut app = open(building());
    let main = iced::window::Id::unique();
    app.windows.set_main(main);
    // A choice kept from before (over the drawing) is not followed: a 3D view is always apart (docs/adr/8122).
    app.windows.memory.set_apart(Surface::Scene3d, false);
    let _ = app.update(Message::Run("scene3d.view"));
    let id = opened(&mut app);
    // Its own window, named after it; the drawing free; a trace finds it.
    assert_eq!(app.dialog, None);
    assert!(app.is_apart(Surface::Scene3d));
    assert_eq!(app.window_title(id), "3B görünüm — KentOS Mimari");
    assert_eq!(app.dialog_title().as_deref(), Some(TITLE));
    let settings = app.window_settings(Surface::Scene3d);
    assert!(
        !settings.exit_on_close_request,
        "its close is the window's Kapat"
    );
    let _ = app.window_view(id);
    // Nothing offers to bring it over the drawing, and asking does nothing.
    assert!(
        app.dialog_control(crate::traces::Control::Press("Ana pencereye al"))
            .is_err()
    );
    let _ = app.update(Message::Windows(Windows::Apart(Surface::Scene3d, false)));
    assert_eq!(app.dialog, None);
    assert!(app.is_apart(Surface::Scene3d) && app.windows.of(Surface::Scene3d).is_some());
    // Opened again: beside the plan again.
    let _ = app.update(Message::Windows(Windows::Key(id, escape())));
    assert!(app.scene3d_window.is_none());
    let _ = app.update(Message::Run("scene3d.view"));
    assert_eq!(app.dialog, None);
    let id = opened(&mut app);
    // Esc in its own window closes it; so does its close button.
    let _ = app.update(Message::Windows(Windows::Key(id, escape())));
    assert!(app.scene3d_window.is_none());
    assert!(app.windows.of(Surface::Scene3d).is_none());
    let _ = app.update(Message::Run("scene3d.view"));
    let id = opened(&mut app);
    let _ = app.update(Message::Windows(Windows::CloseRequested(id)));
    assert!(app.scene3d_window.is_none());
    // The drawing closed while it is open beside the plan: it closes too.
    let _ = app.update(Message::Run("scene3d.view"));
    let _ = opened(&mut app);
    app.document = None;
    send(&mut app, W::Fit);
    assert!(app.scene3d_window.is_none());
    assert!(app.windows.of(Surface::Scene3d).is_none());
}
