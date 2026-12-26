//! Leaving the drawing on screen: before the window closes or another drawing takes its place, a drawing
//! with unsaved changes is asked about, and the question says what would be lost.

use iced::Task;

use crate::app::{App, Dialog, Message, Then};
use crate::command_rows::{CommandRow, command_row};

/// What the question says, and its confirm button.
pub struct Question {
    pub title: &'static str,
    pub message: String,
    pub detail: String,
    pub confirm: &'static str,
    /// UR-001: “Kaydet ve …”: saved first, the leaving going on once it is saved.
    pub keep: Option<&'static str>,
}

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[command_row!("file.quit", |app, _id| app.quit())];

impl App {
    /// Çıkış (`file.quit`): the main window closed as its × closes it, with the same question over unsaved work.
    fn quit(&mut self) -> Task<Message> {
        match self.windows.main() {
            Some(main) => self.update(Message::CloseRequested(main)),
            // No window of our own yet: nothing to close.
            None => Task::none(),
        }
    }

    /// Leaves for `then`: the question when something would be lost, else at once.
    pub fn leave(&mut self, then: Then) -> Task<Message> {
        if self.document.as_ref().is_some_and(|doc| doc.dirty()) {
            self.dialog = Some(Dialog::Unsaved(then));
            return Task::none();
        }
        self.proceed(then)
    }

    /// Goes on to `then`, the drawing left: its view kept for when it is opened again.
    pub(crate) fn proceed(&mut self, then: Then) -> Task<Message> {
        self.remember_view();
        match then {
            Then::Open => self.open(),
            Then::Close(window) => {
                self.recovery.finish();
                // The windows of their own go with the main window, then the program (windows/, docs/adr/8060).
                self.close_every_window(window)
            }
            Then::NewProject => self.new_project_ready(),
            Then::OpenRecent => self.open_recent_ready(),
            Then::CloseTab => {
                self.close_tab_now();
                // Tümünü kapat goes on with the next one.
                self.close_the_rest()
            }
            Then::CloseAll => {
                self.close_tab_now();
                self.close_all_tabs()
            }
        }
    }

    /// A window closed without its answer: what it held goes with it.
    pub fn close_dialog(&mut self) {
        match self.dialog.take() {
            Some(Dialog::Unsaved(then)) => self.unsaved_declined(then),
            // A module's window keeps what it opened apart from the dialog.
            Some(Dialog::Module(d)) => {
                if let Some(parts) = crate::module_parts::parts() {
                    parts.dialog_closed(self, d.kind);
                }
            }
            Some(Dialog::Own(w)) => w.0.closed(self),
            Some(Dialog::Cad(kind)) => self.cad_dialog_closed(kind),
            None => {}
        }
    }

    /// Vazgeç on the question: the drawing stays as it is.
    pub(crate) fn unsaved_declined(&mut self, then: Then) {
        // Aç's file chosen: the drawing stays, the file is not opened later by another Aç.
        self.open_after_leave = None;
        if then == Then::CloseTab {
            self.stop_closing_tabs();
        }
        if then == Then::OpenRecent {
            self.opening_recent = None
        }
    }

    /// What the question asks before `then` (the drawing on screen decides).
    pub(crate) fn unsaved_question(&self, then: Then) -> Question {
        // Closing with drawings set aside in their tabs unsaved (docs/adr/9347): every one named; the one on screen with
        // them when it has changes too.
        if let (Then::Close(_), false) = (then, self.doc_tabs.unsaved().is_empty()) {
            // By the names their tabs show (two of one project name told apart by their files).
            let mut docs: Vec<&crate::document::Document> =
                self.doc_tabs.parked.iter().map(|p| &p.document).collect();
            docs.extend(self.document.as_ref());
            let titles = crate::doc_tabs::tab_titles(&docs);
            let names: Vec<String> = docs
                .iter()
                .zip(&titles)
                .filter(|(d, _)| d.dirty())
                .map(|(_, t)| format!("“{t}”"))
                .collect();
            return Question {
                title: "Kaydedilmemiş değişiklikler var",
                message: format!(
                    "{} çizimde kaydedilmemiş değişiklik var: {}.",
                    names.len(),
                    names.join(", ")
                ),
                detail: "Kaydetmeden çık hepsinin değişikliklerini bırakır. Saklamak için Vazgeç'e basıp her sekmede Kaydet'i \
                         kullanın; sonra pencereyi yeniden kapatın."
                    .to_owned(),
                confirm: "Kaydetmeden çık",
                keep: None,
            };
        }
        let name = self.document.as_ref().map_or("", |d| d.name());
        let (keep, confirm) = match then {
            Then::Close(_) => ("Kaydet ve çık", "Kaydetmeden çık"),
            Then::CloseTab | Then::CloseAll => ("Kaydet ve kapat", "Kaydetmeden kapat"),
            Then::NewProject => ("Kaydet ve yeni proje aç", "Kaydetmeden yeni proje aç"),
            Then::Open | Then::OpenRecent => ("Kaydet ve aç", "Kaydetmeden aç"),
        };
        Question {
            title: "Kaydedilmemiş değişiklikler var",
            message: format!("“{name}” çiziminde kaydedilmemiş değişiklikler var."),
            detail: "Kaydet ile çizim önce kaydedilir, sonra devam edilir; kaydedilemezse ya da kayıt yeri seçilmezse çizim açık kalır.".to_owned(),
            confirm,
            keep: Some(keep),
        }
    }
}
