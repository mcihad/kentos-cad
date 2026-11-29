//! What a trace can do in an open window (the `dialog` step,
//! fixtures/interaction/README.md): read its title, and find the message a
//! control of it sends, by the words the window shows, as the web's player
//! finds the control in the page and uses it with the mouse and the keyboard.
//! A field is filled over what it held, a check box set, a button pressed; a
//! pressed button that is off sends nothing, as a click on it would. Only a
//! window that answers here can be played; another says so.

use crate::app::{App, Dialog, Message};

/// A control of the open window, by its words.
#[derive(Clone, Copy, Debug)]
pub enum Control<'a> {
    /// The field labelled so, its text replaced by this one.
    Fill(&'a str, &'a str),
    /// The check box with these words, set on or off.
    Check(&'a str, bool),
    /// The button with these words.
    Press(&'a str),
    /// The item with these words of the list named so (the `panel` step's `pick`).
    Pick(&'a str, &'a str),
    /// The table's header with these words, pressed.
    Sort(&'a str),
    /// The n-th row of the table, 1 first, pressed.
    Row(usize),
    /// A key of the box that has the keyboard (`Enter`, `Esc`).
    Key(&'a str),
}

impl std::fmt::Display for Control<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Control::Fill(label, _) => write!(f, "“{label}” alanı"),
            Control::Check(words, _) => write!(f, "“{words}” kutusu"),
            Control::Press(words) => write!(f, "“{words}” düğmesi"),
            Control::Pick(list, item) => write!(f, "“{item}” öğesi (“{list}” listesi)"),
            Control::Sort(header) => write!(f, "“{header}” başlığı"),
            Control::Row(n) => write!(f, "{n}. sonuç satırı"),
            Control::Key(key) => write!(f, "{key} tuşu"),
        }
    }
}

impl App {
    /// The open window's title, as it shows it; a window no trace answers
    /// yet goes by its name in the code.
    pub fn dialog_title(&self) -> Option<String> {
        // A window of its own answers while nothing is open over the drawing (shell/windows/surface.rs).
        if self.dialog.is_none()
            && let Some(title) = self.apart_trace_title()
        {
            return Some(title);
        }
        self.dialog.map(|d| match d {
            Dialog::Gis(kind) => self.gis_dialog_title(kind),
            Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::Terrains) => {
                crate::terrain_window::TITLE.to_owned()
            }
            Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::Platforms) => {
                crate::platform_window::TITLE.to_owned()
            }
            Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::TerrainCloud) => {
                crate::terrain_cloud_window::TITLE.to_owned()
            }
            Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::Drainage) => {
                crate::drainage_window::TITLE.to_owned()
            }
            Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::SurfaceAnalysis) => {
                crate::surface_analysis_window::TITLE.to_owned()
            }
            Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::Grade) => {
                crate::grade_window::TITLE.to_owned()
            }
            Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::ProjectGraph) => {
                crate::project_graph_window::TITLE.to_owned()
            }
            Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::SheetContours) => {
                crate::sheet_contours_window::TITLE.to_owned()
            }
            Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::SectionCheck) => {
                crate::section_check_window::TITLE.to_owned()
            }
            Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::Stockpile) => {
                crate::stockpile_window::TITLE.to_owned()
            }
            // A module's window: its title is the module's (docs/adr/9199 §3.3).
            Dialog::Module(d) => match crate::module_parts::parts(d.module) {
                Some(parts) => parts.dialog_title(d.kind),
                None => format!("{other:?}", other = Dialog::Module(d)),
            },
            Dialog::Own(w) => w.0.title(self),
            other => format!("{other:?}"),
        })
    }

    /// The message `control` of the open window sends; `None` when it sends
    /// nothing (a button that is off, a box already so).
    pub fn dialog_control(&self, control: Control<'_>) -> Result<Option<Message>, String> {
        // The button that moves a window to its own or back is the windows', in every such window.
        if let Some(moved) = self.apart_control(control) {
            return Ok(Some(moved));
        }
        match self.dialog {
            Some(Dialog::Gis(kind)) => self.gis_dialog_control(kind, control),
            Some(Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::Terrains)) => {
                self.terrain_control(control)
            }
            Some(Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::Platforms)) => {
                self.platform_control(control)
            }
            Some(Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::TerrainCloud)) => {
                self.terrain_cloud_control(control)
            }
            Some(Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::Drainage)) => {
                self.drainage_control(control)
            }
            Some(Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::SurfaceAnalysis)) => {
                self.surface_analysis_control(control)
            }
            Some(Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::Grade)) => {
                self.grade_control(control)
            }
            Some(Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::ProjectGraph)) => {
                self.project_graph_control(control)
            }
            Some(Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::SheetContours)) => {
                self.sheet_contours_control(control)
            }
            Some(Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::SectionCheck)) => {
                self.section_check_control(control)
            }
            Some(Dialog::TerrainWork(crate::terrain_work::TerrainDialogKind::Stockpile)) => {
                self.stockpile_control(control)
            }
            Some(Dialog::Own(w)) => w.0.control(self, control),
            Some(Dialog::Module(d)) => match crate::module_parts::parts(d.module) {
                Some(parts) => parts.dialog_control(self, d.kind, control),
                None => Err(format!(
                    "{:?} penceresi izden yanıtlanamıyor",
                    Dialog::Module(d)
                )),
            },
            Some(other) => Err(format!("{other:?} penceresi izden yanıtlanamıyor")),
            None => self
                .apart_trace_control(control)
                .unwrap_or_else(|| Err("açık pencere yok".to_owned())),
        }
    }
}
