//! Sembol yerleştir's window and commands (usage review G30-38, docs/adr/9377): Stil yöneticisi picks the point symbol
//! (its categories, search and pictures: MPYY, Genel, BÖHHBÜY, Kitaplığım, Proje), and the choice starts the tool
//! with it; a symbol of Kitaplığım is given as the project's copy, so the file draws it everywhere and the command
//! finds it. `tool.symbolPlace` (the tools' family) asks for the window itself while no symbol has been chosen.

use iced::Task;
use kentos_interaction::symbol_place::LongName;

use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::style::manager::{KindFilter, Pick, PickTarget};

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[command_row!("symbols.library", |app, _id| app
    .pick_symbol_to_place())
.enabled(|app, _id| app.document.is_some())];

impl App {
    /// Stil yöneticisi picking a point symbol to place, starting at the one placed last.
    pub(crate) fn pick_symbol_to_place(&mut self) -> Task<Message> {
        let current =
            Some(self.memory.symbol_place.symbol.as_str().to_owned()).filter(|s| !s.is_empty());
        self.open_style_manager(
            Some(Pick {
                kind: Some(KindFilter::Marker),
                title: "Sembol yerleştir: sembolü seçin".into(),
                current,
                target: PickTarget::Place,
            }),
            None,
        )
    }

    /// The picked symbol becomes the tool's, which starts (a symbol of Kitaplığım as the project's copy).
    pub(crate) fn symbol_to_place_picked(&mut self, id: &str) -> Task<Message> {
        let id = self.project_copy_of(id);
        match LongName::new(&id) {
            Some(name) => self.memory.symbol_place.symbol = name,
            None => {
                self.warn(format!(
                    "“{id}” sembolünün kimliği çok uzun; yerleştirilemez."
                ));
                return Task::none();
            }
        }
        self.start_tool(kentos_interaction::symbol_place::ID)
    }
}
