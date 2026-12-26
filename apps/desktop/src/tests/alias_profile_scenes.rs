//! The pictures of docs/adr/9504 (Standart komut adları): the command line with `JOG` typed, its row Ölçülendirme ›
//! Kırıklı yarıçap; `LA` typed, Katman paneli first; the shortcuts window's group of standard names. `tools_screens`
//! takes them in both themes at 1440×900 and 1100×650:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=standart-satir-jog,standart-satir-la,standart-kisayollar cargo test -p kentos-desktop tools_screens -- --ignored --nocapture
//! ```
//!
//! Test code only.

use iced::advanced::widget::operation;
use kentos_ui::snapshot::Snapshot;

use crate::app::{App, COMMAND_INPUT, Message};
use crate::files_testing::make_cad;
use crate::tools_scenes::{Objects, open};
use crate::tools_screens::Pointed;

/// A CAD drawing.
fn with_drawing(app: &mut App) {
    open(app, Objects::new());
    make_cad(app);
}

fn typed_jog(app: &mut App) {
    with_drawing(app);
    app.command_input = "JOG".into();
}

fn typed_la(app: &mut App) {
    with_drawing(app);
    app.command_input = "LA".into();
}

fn shortcuts(app: &mut App) {
    with_drawing(app);
    let _ = app.update(Message::Run("help.shortcuts"));
}

/// Every scrollable at its end: the window's last groups in sight.
fn to_end(s: &mut Snapshot, app: &mut App) {
    s.operate(app.view(), Box::new(crate::files_testing::SnapAll));
}

/// The command line focused: its list open over what is typed.
fn focus_line(s: &mut Snapshot, app: &mut App) {
    s.operate(
        app.view(),
        Box::new(operation::focusable::focus(COMMAND_INPUT.into())),
    );
}

pub(crate) fn pointed() -> Vec<Pointed> {
    vec![
        ("standart-satir-jog", typed_jog, focus_line),
        ("standart-satir-la", typed_la, focus_line),
        ("standart-kisayollar", shortcuts, to_end),
    ]
}
