//! Sembolleri bağla (docs/adr/9378): the zoning signs that hold their values themselves (an NCZ plan's, read so) bound
//! to the decision areas they stand in, through `cad.zoning.symbols.bind`; what was bound and what was not said in the
//! command history.

use kentos_commands::CommandResult;
use kentos_interaction::Level;
use kentos_native_application::{ExecutionContext, zoning_signs_bind};

use crate::app::App;

/// What the window says first.
const TITLE: &str = "Sembolleri bağla";

pub(crate) trait BindSigns {
    /// Binds every unbound zoning sign of the drawing.
    fn bind_zoning_signs(&mut self);
}

impl BindSigns for App {
    fn bind_zoning_signs(&mut self) {
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        // A function name in no decision area makes one of the closed area it names (docs/adr/9384).
        let input = kentos_commands::ZoningSymbolsBind {
            uids: None,
            replace: false,
            build: true,
            expected_revision: None,
        };
        match zoning_signs_bind::execute(&mut ExecutionContext::new(&mut doc.model), input) {
            CommandResult::Completed { output, warnings } => {
                let mut said = format!(
                    "{TITLE}: {} imar sembolünden {} tanesi karar alanına bağlandı",
                    output.taken, output.bound
                );
                if output.built > 0 {
                    said.push_str(&format!(
                        ", {} fonksiyon alanından karar alanı kuruldu",
                        output.built
                    ));
                }
                if output.filled > 0 {
                    said.push_str(&format!(", alanlara {} değer yazıldı", output.filled));
                }
                if !output.unbound.is_empty() {
                    said.push_str(&format!(
                        "; {} sembol hiçbir karar alanının içinde değil, bağsız kaldı",
                        output.unbound.len()
                    ));
                }
                said.push('.');
                let kept = warnings
                    .iter()
                    .filter(|w| w.code == kentos_commands::codes::SIGN_VALUE_KEPT)
                    .count();
                if kept > 0 {
                    said.push_str(&format!(" {kept} değerde alanın kendi değeri korundu."));
                }
                self.say(Level::Success, said);
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => {
                self.warn(format!("{TITLE}: {}", error.message));
            }
            _ => {}
        }
    }
}
