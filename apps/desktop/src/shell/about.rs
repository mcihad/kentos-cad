//! Hakkında (`help.about`): the program's name, version and platform, the drawing on screen, its coordinate system
//! and the server. Its view is in view.rs: the coordinate system's title is the CAD layer's (crs.rs), which this
//! file does not name.

use crate::app::App;
use crate::command_rows::{CommandRow, command_row};

/// The window as the shell knows it (dialogs.rs).
pub static ABOUT: crate::dialogs::Plain =
    crate::dialogs::Plain::shown("about", "About", App::about_view);

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[command_row!("help.about", |app, _id| app.show(&ABOUT))];
