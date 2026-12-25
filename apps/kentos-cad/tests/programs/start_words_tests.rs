//! The program in its own words: the start page says what a new project is and what the program opens.

use iced::Size;

use crate::app::{App, Message};
use crate::files_testing::{find_text, offscreen};

#[test]
fn the_start_page_says_what_it_makes_and_opens() {
    let size = Size::new(1280.0, 800.0);
    let (mut app, _) = App::boot(None);
    let _ = app.update(Message::WindowResized(size));
    let _ = app.update(Message::Run("file.start"));
    let mut snapshot = offscreen(size);
    for said in [crate::program::NEW_NOTE, crate::program::OPEN_NOTE] {
        assert!(
            find_text(&mut snapshot, &app, said).is_some(),
            "“{said}” is on the start page"
        );
    }
}
