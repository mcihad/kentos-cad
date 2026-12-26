//! Son silineni geri getir and Benzerini ekle (docs/adr/9508).
//!
//! Benzerini ekle starts the drawing tool of an object's kind with the object's layer, colour, weight, attributes and,
//! for a text or a block, its own options, as an object template drawn once (templates.rs): the drawing's own ones
//! come back when the tool ends.

use iced::Task;

use kentos_interaction::clipboard;

use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};

pub(crate) static ROWS: &[CommandRow] = &[command_row!("edit.oops", |app, _id| app
    .restore_erased())
.enabled(|app, _id| app.erased().is_some())];

/// The objects Sil took last in one drawing.
#[derive(Debug, Clone)]
pub(crate) struct Erased {
    session: u64,
    clip: kentos_commands::Clip,
}

impl App {
    pub(crate) fn keep_erased(&mut self, clip: kentos_commands::Clip) {
        if let Some(doc) = &self.document {
            self.cad.erased = Some(Erased {
                session: doc.session,
                clip,
            });
        }
    }

    /// What Sil took last, when it was in the drawing in front.
    fn erased(&self) -> Option<&kentos_commands::Clip> {
        let doc = self.document.as_ref()?;
        self.cad
            .erased
            .as_ref()
            .filter(|e| e.session == doc.session)
            .map(|e| &e.clip)
    }

    /// `edit.oops`: once for each Sil, as its objects are back then.
    fn restore_erased(&mut self) {
        let Some(clip) = self.erased().cloned() else {
            self.output("Geri getirilecek silinmiş nesne yok: bu çizimde Sil henüz kullanılmadı ya da silinenler geri getirildi.");
            return;
        };
        let back = self
            .with_tool(|_, cx| clipboard::restore(&clip, cx))
            .unwrap_or_default();
        if !back.is_empty() {
            self.cad.erased = None;
        }
    }

    /// After a click of Metni düzenle or Benzerini ekle: the words open, or the object's tool starts.
    pub(crate) fn picked_for_tasks(&mut self) -> Task<Message> {
        match self.cad.picked_for.take() {
            Some((true, slot)) => {
                self.edit_words(slot);
                Task::none()
            }
            Some((false, slot)) => self.draw_like(slot),
            None => Task::none(),
        }
    }
}

#[cfg(test)]
#[path = "familiar_commands_tests.rs"]
mod tests;
