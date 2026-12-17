//! Plan analizi's Plan notları section (docs/adr/9255 §27): the plan's notes as the drawing keeps them, one row a note
//! and a last row for a new one; a note changed, emptied (taken away) or added writes the whole list through
//! `cad.zoning.notes.write`, the block drawn again in its place (right of the plan boundary the first time).

use iced::Fill;
use kentos_commands::ZoningNotesWrite;
use kentos_interaction::Level;
use kentos_native_application::{ExecutionContext, zoning_notes};
use kentos_ui::label;
use kentos_ui::widget::EditCell;
use kentos_ui::widget::property_grid::PropertySheet;

use crate::app::{App, Message};
use crate::plan_analysis_panel::{Event, msg};

/// The section's key.
pub(crate) const NOTES: &str = "not";

/// The notes' rows under their section.
pub(crate) fn rows<'a>(
    app: &'a App,
    sheet: PropertySheet<'a, Message>,
    open: bool,
) -> PropertySheet<'a, Message> {
    let Some(doc) = app.document.as_ref() else {
        return sheet;
    };
    let notes = zoning_notes::notes(&doc.model);
    let mut sheet = sheet.section(
        format!("Plan notları · {}", notes.len()),
        open,
        msg(Event::Toggle(NOTES)),
    );
    if !open {
        return sheet;
    }
    let count = notes.len();
    for (i, note) in notes.into_iter().enumerate() {
        sheet = sheet.row(
            format!("{}.", i + 1),
            EditCell::new(note, move |v| msg(Event::Note(i, v))),
        );
    }
    sheet
        .row(
            "Yeni not",
            EditCell::new(String::new(), move |v| msg(Event::Note(count, v))),
        )
        .note(
            label::caption(
                "Not yazılınca plan sınırının sağına PLAN NOTLARI olarak çizilir; değişince yeniden çizilir. Boş bırakılan not silinir.",
            )
            .style(kentos_ui::style::text::muted)
            .width(Fill),
        )
}

/// Note `at` given `text` (the next one: added; empty: taken away), the list written in one step.
pub(crate) fn set(app: &mut App, at: usize, text: String) {
    let Some(doc) = app.document.as_mut() else {
        return;
    };
    let mut notes = zoning_notes::notes(&doc.model);
    let text = text.trim().to_owned();
    match (at < notes.len(), text.is_empty()) {
        (true, true) => {
            notes.remove(at);
        }
        (true, false) => {
            if notes[at] == text {
                return;
            }
            notes[at] = text;
        }
        (false, false) => notes.push(text),
        (false, true) => return,
    }
    let input = ZoningNotesWrite {
        notes,
        at: None,
        layer_id: None,
        height: None,
        width: None,
        expected_revision: None,
    };
    let result = zoning_notes::execute(&mut ExecutionContext::new(&mut doc.model), input);
    if let Some(done) = app.answered(result) {
        let said = if done.notes == 0 {
            "Plan notları kaldırıldı.".to_owned()
        } else {
            format!("Plan notları yazıldı: {} not.", done.notes)
        };
        app.say(Level::Success, said);
    }
}
