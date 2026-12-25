//! A drawing file dropped on the window from the system's file manager: it opens in a tab of its own, the drawing on
//! screen kept; a PDF goes to PDF içe aktar (module_surfaces.rs).

use crate::app::Message;

/// The main window's file drops (windows/routing.rs).
pub(crate) fn dropped(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    match event {
        iced::Event::Window(iced::window::Event::FileDropped(path)) => {
            Some(Message::FileDropped(path))
        }
        _ => None,
    }
}
