//! Yeni proje: a building's drawing, made at once (docs/adr/0802, 8007): metres at 1:100, local coordinates, its ground
//! floor and the technical drawing layers. Proje ayarları changes them later. Unsaved work on screen is asked about
//! first.

use iced::Task;
use kentos_commands::{
    DOCUMENT_VERSION_2, DocumentSnapshotV1, DocumentSnapshotV2, DrawingFont, DrawingUnit,
};
use kentos_project::crs::LOCAL_SRID;
use kentos_project::new_project::{NEW_PROJECT_NAME, NewProject, new_project};

use kentos_interaction::Level;

use crate::app::{App, Message, Then};
use crate::document::Document;

/// The ribbon tab a new project opens on, where Duvar is (docs/adr/8007).
const FIRST_TAB: &str = "arch";

/// What a new project is made with.
pub fn choices() -> NewProject {
    NewProject {
        name: NEW_PROJECT_NAME.to_owned(),
        srid: LOCAL_SRID,
        plot_scale: kentos_project::scales::default_scale(DrawingUnit::M),
        drawing_font: DrawingFont::NEW_PROJECT,
        drawing_unit: None,
        building: true,
    }
}

/// The drawing, without persistent ids or a source record yet: the first save gives them.
pub fn new_document(o: &NewProject) -> Result<Document, String> {
    Document::from_v2(v2_of(new_project(o)?), None)
}

/// A new project's v1 snapshot as a v2 one, without persistent ids yet.
fn v2_of(v1: DocumentSnapshotV1) -> DocumentSnapshotV2 {
    DocumentSnapshotV2 {
        dimension_sets: Vec::new(),
        casework: Vec::new(),
        constraints: Default::default(),
        format: v1.format,
        version: DOCUMENT_VERSION_2,
        name: v1.name,
        settings: v1.settings,
        origin: v1.origin,
        home_view: v1.home_view,
        layers: v1.layers,
        active_layer: v1.active_layer,
        entities: Vec::new(),
        uids: Vec::new(),
        styles: v1.styles,
        blocks: v1.blocks,
        project_id: None,
        migrated_from: None,
        sheets: None,
        requests: Vec::new(),
        arrays: Vec::new(),
    }
}

impl App {
    /// `file.new`: the drawing on screen is left first.
    pub(crate) fn new_project(&mut self) -> Task<Message> {
        self.leave(Then::NewProject)
    }

    /// The drawing on screen is left: the new project goes on screen, on its start view and on the Mimari tab.
    pub(crate) fn new_project_ready(&mut self) -> Task<Message> {
        match new_document(&choices()) {
            Err(e) => self.error(e),
            Ok(doc) => {
                let name = doc.name().to_owned();
                self.show_document(doc);
                self.choose_tab(FIRST_TAB);
                self.say(
                    Level::Success,
                    format!(
                        "“{name}” yeni projesi açıldı: metre, 1:100, yerel koordinatlar. Proje ayarları'ndan değiştirilir."
                    ),
                );
            }
        }
        Task::none()
    }
}
