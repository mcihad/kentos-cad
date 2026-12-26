//! Öznitelik gösterimi (docs/adr/9510): which of the blocks' attributes show, as their definitions say, all or none;
//! the drawing's setting, written with `cad.settings.set` and kept in the DWG or DXF.

use kentos_commands::{AttributeDisplay, SettingsSet};
use kentos_native_application::{ExecutionContext, settings_set};

use crate::app::App;
use crate::command_rows::{CommandRow, command_row};
use kentos_interaction::Level;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[command_row!("block.attributeDisplay", |app, _id| app
    .next_attribute_display())
.checked(|app, _id| {
    app.document
        .as_ref()
        .is_some_and(|d| d.model.settings().attribute_display() != AttributeDisplay::Normal)
})
.enabled(|app, _id| app.document.is_some())];

impl App {
    /// The next of the three: as the definitions say, all, none; said.
    fn next_attribute_display(&mut self) {
        let Some(doc) = self.document.as_mut() else {
            self.output("Açık çizim yok.");
            return;
        };
        let (next, said) = match doc.model.settings().attribute_display() {
            AttributeDisplay::Normal => (
                AttributeDisplay::On,
                "Öznitelik gösterimi: hepsi. Gizli öznitelikler de görünür.",
            ),
            AttributeDisplay::On => (
                AttributeDisplay::Off,
                "Öznitelik gösterimi: hiçbiri. Değerler durur, çizimde ve çıktıda görünmez.",
            ),
            AttributeDisplay::Off => (
                AttributeDisplay::Normal,
                "Öznitelik gösterimi: normal. Yalnız gizli olmayanlar görünür.",
            ),
        };
        let result = settings_set::execute(
            &mut ExecutionContext::new(&mut doc.model),
            SettingsSet {
                attribute_display: Some(next),
                ..Default::default()
            },
        );
        if self.answered(result).is_some() {
            self.say(Level::Success, said);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_goes_round_the_three_and_the_drawing_keeps_it() {
        let mut app = crate::files_testing::app_with_drawing();
        let now = |app: &App| {
            app.document
                .as_ref()
                .expect("a drawing")
                .model
                .settings()
                .attribute_display
        };
        assert_eq!(app.checked("block.attributeDisplay"), Some(false));
        for expected in [
            Some(AttributeDisplay::On),
            Some(AttributeDisplay::Off),
            None,
        ] {
            let _ = app.run("block.attributeDisplay");
            assert_eq!(now(&app), expected);
            assert_eq!(
                app.checked("block.attributeDisplay"),
                Some(expected.is_some())
            );
        }
    }
}
