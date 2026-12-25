//! What the program is and offers: its name, a file dropped on its window, and whether a command is one of its own. The
//! interface catalog's commands are the program's; a tool's method runs where the ribbon shows it.

use std::path::{Path, PathBuf};

use iced::Task;

use crate::app::{App, Message};
use crate::catalog::catalog;

/// The program's name, in the window's title and on the start screen.
pub const TITLE: &str = "KentOS Mimari";
/// The program's file, its window's class and its Wayland application id.
pub const PROGRAM: &str = "kentos-cad";
/// What it is, under its name.
pub const NOTE: &str = "Mimari çizim ve bina projesi";
/// What a new project is, on the start page and the application menu.
pub const NEW_NOTE: &str = "Bina projesi; metre, 1:100 ve yerel koordinatlarla hemen açılır";
/// What it opens.
pub const OPEN_NOTE: &str = "KentOS projesi, DWG, DXF ya da NCZ çizimi";

/// The drawings a drop on the window opens; a PDF is imported.
const DROPPED_DRAWINGS: [&str; 4] = ["kcad", "dwg", "dxf", "ncz"];

/// The file's extension, lower case (`plan.DWG` → `dwg`).
fn extension(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

impl App {
    /// Whether a command is one of the program's: the interface catalog has it.
    pub fn offers(&self, id: &str) -> bool {
        catalog().get(id).is_some()
    }

    /// A file dropped on the window: a drawing (KCAD, DWG, DXF, NCZ) opens in a tab of its own, the drawing on screen
    /// kept; a PDF opens PDF içe aktar with it; any other file is refused.
    pub(crate) fn drop_drawing(&mut self, path: PathBuf) -> Task<Message> {
        let ext = extension(&path);
        if DROPPED_DRAWINGS.contains(&ext.as_str()) {
            return self.update(Message::Opening(crate::opening::Event::PickedTab(Some(
                path,
            ))));
        }
        if ext == "pdf" {
            if self.document.is_none() {
                self.output(
                    "Açık çizim yok. PDF'i içe aktarmak için önce bir çizim açın (Ctrl+O).",
                );
                return Task::none();
            }
            return self.update(Message::Exchange(Box::new(
                crate::exchange::Event::PdfImport(crate::exchange::pdf_import::Event::Picked(
                    Some(path),
                )),
            )));
        }
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let said = format!(
            "“{name}” açılmaz: {TITLE} çizimleri (KCAD, DWG, DXF, NCZ) açar, PDF'i içe aktarır."
        );
        self.warn(said);
        Task::none()
    }
}
