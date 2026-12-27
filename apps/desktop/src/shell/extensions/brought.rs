//! The extensions KentOS brings, in the program (docs/adr/8057 §129): the registry puts them in at a start
//! (kentos_extension_host's bundled); here the start says what came, and the manager lists the ones the user does not
//! have, to be put back through the same review as any other package.

use std::path::PathBuf;

use kentos_extension_host::Registry;
use kentos_extension_host::bundled::{self, Taken};
use kentos_extensions::catalog::CatalogEntry;
use kentos_interaction::Level;

use super::Extensions;
use crate::app::App;

/// The installation's extensions, as the window needs them.
#[derive(Default)]
pub(crate) struct Brought {
    /// The installation's folder of them; none in a test, or an installation without one.
    pub(crate) folder: Option<PathBuf>,
    /// Those the user does not have, as a catalog lists its own; read when the manager is on the screen.
    pub(crate) entries: Vec<CatalogEntry>,
}

/// What a start put in, for the message log: what came and where it is, an update by its versions. The same version with
/// other content says nothing: the registry's log has it.
pub(super) fn notes(registry: &Registry, taken: &[Taken]) -> Vec<(Level, String)> {
    taken
        .iter()
        .filter_map(|t| {
            let name = &t.name;
            if let Some(problem) = &t.problem {
                return Some((
                    Level::Warn,
                    format!(
                        "KentOS ile gelen {name} eklentisi kurulamadı: {} Bir sonraki açılışta yeniden denenir.",
                        problem.message
                    ),
                ));
            }
            match &t.previous {
                None => {
                    let tab = registry
                        .manifest(&t.id)
                        .and_then(|m| m.contributions.ribbon_tabs.first())
                        .map(|tab| format!(" Şeritte “{}” sekmesindedir.", tab.label))
                        .unwrap_or_default();
                    Some((
                        Level::Info,
                        format!(
                            "{name} eklentisi KentOS ile geldi.{tab} Eklentiler penceresinden kapatılır ya da kaldırılır."
                        ),
                    ))
                }
                Some(old) if *old != t.version => Some((
                    Level::Info,
                    format!("{name} eklentisi güncellendi: {old} yerine {}.", t.version),
                )),
                Some(_) => None,
            }
        })
        .collect()
}

impl Extensions {
    /// Reads again which of the installation's extensions the user does not have. Their packages are made to be listed,
    /// so only when the manager shows them.
    pub(super) fn look_at_brought(&mut self) {
        self.brought.entries = match (&self.brought.folder, &self.registry) {
            (Some(folder), Some(registry)) => {
                bundled::entries(folder, |id| registry.state(id).is_some())
            }
            _ => Vec::new(),
        };
    }

    /// The installation's extensions the user does not have and no opened catalog lists.
    pub(super) fn brought_missing(&self) -> impl Iterator<Item = &CatalogEntry> {
        self.brought.entries.iter().filter(|entry| {
            self.catalog
                .as_ref()
                .is_none_or(|c| c.catalog.packages.iter().all(|e| e.id != entry.id))
        })
    }
}

impl App {
    /// The review of the installation's extension listed as `file`; false when it is none of them.
    pub(super) fn review_brought(&mut self, file: &str) -> bool {
        let brought = &self.extensions.brought;
        if !brought.entries.iter().any(|e| e.file == file) {
            return false;
        }
        let found = brought
            .folder
            .as_deref()
            .map(bundled::list)
            .unwrap_or_default()
            .into_iter()
            .find(|b| b.name() == file);
        match found.map(|b| (b.source(), b.package())) {
            Some((source, Ok(bytes))) => self.review_package(file.to_owned(), bytes, source),
            Some((_, Err(problems))) => {
                let why = problems
                    .first()
                    .map(|p| p.message.clone())
                    .unwrap_or_default();
                self.extensions_say(true, why);
            }
            None => self.extensions_say(
                true,
                format!("“{file}” eklentisi KentOS'un kurulum klasöründe yok."),
            ),
        }
        true
    }
}
