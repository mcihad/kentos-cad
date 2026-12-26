//! Grup seçimi (docs/adr/9508 §5): picking an object of a group picks the group, while the setting is on. The
//! selection holds the groups by the drawing's objects; they follow the drawing and the setting here.

use kentos_interaction::SelectionGroups;

use crate::app::App;
use crate::command_rows::{CommandRow, command_row};

/// The setting: whether picking an object picks its group.
const KEY: &str = "drafting.groupSelection";

pub(crate) static ROWS: &[CommandRow] = &[command_row!("edit.groupSelection", |app, _id| app
    .toggle_session(KEY, "Grup seçimi"))
.checked(|app, _id| app.settings.bool(KEY))];

impl App {
    /// The groups picking follows: the drawing's selectable ones, none while the setting is off.
    pub(crate) fn follow_groups(&mut self) {
        let on = self.settings.bool(KEY);
        let now = self
            .document
            .as_ref()
            .filter(|_| on)
            .map(|d| (d.session, d.model.generation()));
        if self.cad.groups_followed == Some(now) {
            return;
        }
        self.cad.groups_followed = Some(now);
        let members = match (&self.document, on) {
            (Some(doc), true) => doc
                .model
                .groups()
                .iter()
                .filter(|g| g.selectable != Some(false))
                .map(|g| {
                    g.members
                        .iter()
                        .filter_map(|m| doc.model.object_of(m))
                        .collect()
                })
                .collect(),
            _ => Vec::new(),
        };
        self.selection.follow_groups(SelectionGroups::new(members));
    }
}
