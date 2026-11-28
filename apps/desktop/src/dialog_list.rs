//! The program's windows that are a `DialogWindow` (shell/dialogs.rs; plan/bakim.md BK-30), each once: the one list
//! the shell walks. It stands at the crate's root, above the layers, so that the shell names no layer's window: a new
//! window adds its row here and nothing in the shell changes.

use crate::dialogs::DialogWindow;

pub(crate) static ALL: &[&dyn DialogWindow] = &[
    &crate::flatten_window::WINDOW,
    &crate::clean_report_window::WINDOW,
    &crate::open_report_window::WINDOW,
    &crate::exchange_check_window::WINDOW,
    &crate::catalog_report_window::WINDOW,
];
