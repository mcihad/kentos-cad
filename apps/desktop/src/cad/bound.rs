//! Bağlı katmanlar (docs/adr/0503, plan/gis.md CBS-01, CBS-02): a layer kept as the working copy of a GeoPackage table.
//! Katmanlar shows the binding as a badge and its menu's Kaynak ▸ (Kaynağa yaz, Kaynaktan oku, Kaynak durumu, Bağı
//! çöz); the same commands run from the ribbon on the layer selected in the tree, else the active one. Each writes
//! through `cad.sources.sync` and `cad.sources.edit`, so a script does the same. A reload over the layer's own edits
//! asks first (the command's `pending_changes`), and goes on with `discard`; a write over a file another program
//! changed is refused and said (`source_changed`).

use iced::{Element, Task};
use kentos_commands::{
    CommandResult, SourceLink, SourcesEdit, SourcesEditOp, SourcesSync, SyncDirection, SyncTopology,
};
use kentos_interaction::Level;
use kentos_native_application::ExecutionContext;
use kentos_native_application::sources::{edit, sync};

use crate::app::{App, Message, Picker};
use crate::command_rows::{CommandRow, command_row};

/// The window as the shell knows it (dialogs.rs).
pub static SOURCE_DISCARD: crate::dialogs::Plain = crate::dialogs::Plain::shown(
    "source_discard",
    "SourceDiscard",
    App::bound_discard_question,
)
.confirming(App::bound_discard);

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    // Bağlı katmanlar (bound.rs, docs/adr/0503): the layer selected in the tree, else the active one.
    command_row!("source.write", |app, _id| app
        .bound_event(crate::bound::Event::Write(None))),
    command_row!("source.writeTogether", |app, _id| app
        .bound_event(crate::bound::Event::WriteTogether(None))),
    command_row!("source.read", |app, _id| app
        .bound_event(crate::bound::Event::Read(None))),
    command_row!("source.reconcile", |app, _id| app
        .bound_event(crate::bound::Event::Reconcile(None))),
    command_row!("source.status", |app, _id| app
        .bound_event(crate::bound::Event::Status)),
    command_row!("source.unlink", |app, _id| app
        .bound_event(crate::bound::Event::Unlink(None))),
    command_row!("source.relink", |app, _id| app
        .bound_event(crate::bound::Event::Relink(None))),
];

#[derive(Debug, Clone)]
pub enum Event {
    /// Kaynağa yaz on a layer (none: the one at hand). A part of a table (its area) writes its neighbours outside
    /// the area with it while Topoloji is on (docs/adr/0531, strict).
    Write(Option<String>),
    /// Kaynağa birlikte yaz (docs/adr/0532 §1): the layer and the bound layers of its file that the project's relations
    /// tie to it, in one transaction.
    WriteTogether(Option<String>),
    /// Kaynağa yaz, komşular gevşek: a part's neighbours outside the area follow, the ones that would be left invalid
    /// stay as they are (docs/adr/0531, loose).
    WriteLoose(Option<String>),
    /// Kaynaktan oku.
    Read(Option<String>),
    /// Kaynakla uzlaştır… (docs/adr/0538): both sides changed since they last matched.
    Reconcile(Option<String>),
    /// Kaynak durumu: the window with every binding's state (source_status.rs, docs/adr/0543).
    Status,
    /// Bağı çöz.
    Unlink(Option<String>),
    /// Anahtar alanı ▸ (docs/adr/0533 §1, 0636 §7): the layer's field that names a row (none: no key); an undo step.
    Key(String, Option<String>),
    /// Yeniden bağla… (docs/adr/0506): a moved file shown again; the file picked, then relinked.
    Relink(Option<String>),
    /// The file picked for a link (its id), none when the dialog was cancelled.
    Relinked(String, Option<std::path::PathBuf>),
}

const NO_BOUND: &str = "Seçili ya da etkin katman bir kaynağa bağlı değil. GeoPackage'ı “Bağlı katman olarak aç” ile alın.";

impl App {
    /// The binding of a layer, if it is bound.
    pub(crate) fn bound_link(&self, layer: &str) -> Option<SourceLink> {
        self.document
            .as_ref()?
            .model
            .settings()
            .sources
            .iter()
            .find(|s| s.layer == layer)
            .cloned()
    }

    /// The bound layer a command acts on: the one named, else the one selected in the tree, else the active one.
    fn bound_at_hand(&self, layer: Option<String>) -> Option<SourceLink> {
        let doc = self.document.as_ref()?;
        let id = layer
            .or_else(|| self.selected_layer.clone())
            .unwrap_or_else(|| doc.model.layers().active().to_owned());
        self.bound_link(&id)
    }

    pub(crate) fn bound_name(&self, id: &str) -> String {
        self.document
            .as_ref()
            .and_then(|d| d.model.layers().get(id))
            .map_or_else(|| id.to_owned(), |n| n.name.clone())
    }

    pub(crate) fn bound_event(&mut self, e: Event) -> Task<Message> {
        match e {
            Event::Relink(layer) => {
                let Some(link) = self.bound_at_hand(layer) else {
                    self.warn(NO_BOUND);
                    return Task::none();
                };
                if link.kind != kentos_commands::SourceKind::Geopackage {
                    self.warn(
                        "Veritabanına bağlı katmanın adresi PostGIS'e bağlan ile değiştirilir.",
                    );
                    return Task::none();
                }
                if let Picker::File(path) = &self.picker {
                    return Task::done(Message::Cad(crate::cad::Event::Bound(Event::Relinked(
                        link.id,
                        Some(path.clone()),
                    ))));
                }
                let id = link.id.clone();
                return Task::perform(
                    async move {
                        let file = rfd::AsyncFileDialog::new()
                            .set_title("Kaynağı yeniden bağla")
                            .add_filter("GeoPackage", &["gpkg"])
                            .pick_file()
                            .await?;
                        Some(file.path().to_path_buf())
                    },
                    move |p| Message::Cad(crate::cad::Event::Bound(Event::Relinked(id.clone(), p))),
                );
            }
            Event::Relinked(id, Some(path)) => {
                let layers = self.bound_relink(&id, &path);
                self.refresh_source_status();
                // What the moved file did not give is asked again (docs/adr/0740 §2).
                let again: Vec<Task<Message>> =
                    layers.iter().map(|l| self.source_back(l)).collect();
                return Task::batch(again);
            }
            Event::Relinked(_, None) => {}
            Event::Write(layer) => match self.bound_at_hand(layer) {
                Some(link) => {
                    // A whole table has no neighbours outside it; a part's follow the drawing's Topoloji.
                    let topology = (link.extent.is_some()
                        && self.settings.bool("drafting.topology"))
                    .then_some(SyncTopology::Strict);
                    self.bound_sync(&link, SyncDirection::Write, false, topology)
                }
                None => self.warn(NO_BOUND),
            },
            Event::WriteLoose(layer) => match self.bound_at_hand(layer) {
                Some(link) => self.bound_sync(
                    &link,
                    SyncDirection::Write,
                    false,
                    Some(SyncTopology::Loose),
                ),
                None => self.warn(NO_BOUND),
            },
            Event::WriteTogether(layer) => match self.bound_at_hand(layer) {
                Some(link) => self.bound_write_together(&link),
                None => self.warn(NO_BOUND),
            },
            Event::Read(layer) => match self.bound_at_hand(layer) {
                Some(link) => self.bound_sync(&link, SyncDirection::Read, false, None),
                None => self.warn(NO_BOUND),
            },
            Event::Reconcile(layer) => match self.bound_at_hand(layer) {
                Some(link) => self.open_reconcile(&link.layer, false),
                None => self.warn(NO_BOUND),
            },
            Event::Key(layer, key) => match self.bound_link(&layer) {
                Some(link) => self.bound_key(&link, key),
                None => self.warn(NO_BOUND),
            },
            Event::Unlink(layer) => match self.bound_at_hand(layer) {
                Some(link) => self.bound_unlink(&link),
                None => self.warn(NO_BOUND),
            },
            Event::Status => return self.open_source_status(),
        }
        Task::none()
    }

    /// Relinks a bound layer to the file picked: the same file in its new place (`cad.sources.edit`'s `relink`). The
    /// other layers bound to the same file follow it there, each relinked by the same command, as QGIS's and ArcGIS
    /// Pro's repair of a data source mends every layer of the moved file (docs/adr/0740 §2). The layers relinked.
    fn bound_relink(&mut self, id: &str, path: &std::path::Path) -> Vec<String> {
        let Some(doc) = self.document.as_ref() else {
            return Vec::new();
        };
        let links = &doc.model.settings().sources;
        let Some(link) = links.iter().find(|s| s.id == id).cloned() else {
            return Vec::new();
        };
        let others: Vec<SourceLink> = links
            .iter()
            .filter(|s| s.id != id && s.kind == link.kind && s.path == link.path)
            .cloned()
            .collect();
        let file = file_name(&path.display().to_string());
        let mut relinked = Vec::new();
        for (k, l) in std::iter::once(link).chain(others).enumerate() {
            let Some(doc) = self.document.as_mut() else {
                break;
            };
            let input = SourcesEdit {
                edit: SourcesEditOp::Relink {
                    id: l.id.clone(),
                    path: path.display().to_string(),
                },
            };
            match edit::execute(&mut ExecutionContext::new(&mut doc.model), input) {
                CommandResult::Completed { .. } => relinked.push(l.layer),
                CommandResult::Failed { error }
                | CommandResult::Conflict { error }
                | CommandResult::NeedsInput { error } => {
                    // The layer asked for is said as an error and nothing else is tried; another of the file only
                    // stays as it was, said.
                    if k == 0 {
                        self.announce(Level::Error, error.message);
                        return relinked;
                    }
                    let name = self.bound_name(&l.layer);
                    self.announce(
                        Level::Warn,
                        format!("“{name}” katmanı yeniden bağlanmadı: {}", error.message),
                    );
                }
                _ => {}
            }
        }
        if let Some(first) = relinked.first() {
            let name = self.bound_name(first);
            let words = match relinked.len() {
                1 => format!("“{name}” katmanı {file} dosyasına yeniden bağlandı."),
                n => format!(
                    "“{name}” katmanı ve aynı dosyaya bağlı {} katman daha {file} dosyasına yeniden bağlandı.",
                    n - 1
                ),
            };
            self.announce(Level::Success, words);
        }
        relinked
    }

    /// The bound layers of `link`'s file that the project's relations tie to its layer (as parent or child), once each.
    pub(crate) fn bound_related(&self, link: &SourceLink) -> Vec<SourceLink> {
        let Some(doc) = self.document.as_ref() else {
            return Vec::new();
        };
        let settings = doc.model.settings();
        let mut out: Vec<SourceLink> = Vec::new();
        for r in &settings.relations {
            let other = if r.child == link.layer {
                &r.parent
            } else if r.parent == link.layer {
                &r.child
            } else {
                continue;
            };
            if let Some(l) = settings.sources.iter().find(|s| {
                s.layer == *other
                    && s.kind == link.kind
                    && s.path == link.path
                    && s.layer != link.layer
            }) && !out.iter().any(|o| o.id == l.id)
            {
                out.push(l.clone());
            }
        }
        // The other layers of the same source with changes not yet written go in with it too (docs/adr/0584 §1).
        for l in &settings.sources {
            if l.kind == link.kind
                && l.path == link.path
                && l.layer != link.layer
                && !out.iter().any(|o| o.id == l.id)
                && kentos_native_application::sources::layer_digest(&doc.model, &l.layer)
                    != l.digest
            {
                out.push(l.clone());
            }
        }
        out
    }

    /// Kaynağa birlikte yaz: the layer and the bound layers its relations tie to it, one SQLite transaction
    /// (`cad.sources.sync` with `with`): all of them go in or none.
    fn bound_write_together(&mut self, link: &SourceLink) {
        let related = self.bound_related(link);
        let name = self.bound_name(&link.layer);
        if related.is_empty() {
            self.warn(format!(
                "“{name}” katmanıyla aynı kaynakta ilişkiyle bağlı ya da yazılmamış değişikliği olan başka katman yok; Kaynağa yaz tek katmanı yazar."
            ));
            return;
        }
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let input = SourcesSync {
            layer: link.layer.clone(),
            direction: SyncDirection::Write,
            with: related.iter().map(|l| l.layer.clone()).collect(),
            discard: false,
            topology: None,
        };
        match sync::execute(&mut ExecutionContext::new(&mut doc.model), input) {
            CommandResult::Completed { output, warnings } => {
                let said = self.together_words(&output, &link.path);
                self.announce(
                    if warnings.is_empty() {
                        Level::Success
                    } else {
                        Level::Warn
                    },
                    said,
                );
                for w in warnings {
                    self.say(Level::Warn, w.message);
                }
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => {
                self.announce(
                    Level::Error,
                    format!("{} Hiçbir katman yazılmadı.", error.message),
                );
            }
            _ => {}
        }
    }

    /// What a write of several layers did, said layer by layer, then the mapped relations' rows.
    pub(crate) fn together_words(
        &self,
        output: &kentos_commands::SourcesSynced,
        path: &str,
    ) -> String {
        let count = |a: u32, m: u32, r: u32| -> String {
            let parts: Vec<String> = [(a, "eklendi"), (m, "değişti"), (r, "silindi")]
                .into_iter()
                .filter(|(n, _)| *n > 0)
                .map(|(n, w)| format!("{n} {w}"))
                .collect();
            if parts.is_empty() {
                "değişiklik yok".to_owned()
            } else {
                parts.join(", ")
            }
        };
        let mut layers: Vec<String> = output
            .layers
            .iter()
            .map(|l| {
                format!(
                    "“{}”: {}",
                    self.bound_name(&l.layer),
                    count(l.added, l.modified, l.removed)
                )
            })
            .collect();
        if layers.is_empty() {
            layers.push(count(output.added, output.modified, output.removed));
        }
        // A database by its address (a file by its name): docs/adr/0584 §1.
        let place = if kentos_native_application::provider::is_database(path) {
            format!("{path} veritabanına")
        } else {
            format!("{} dosyasına", file_name(path))
        };
        let mut said = format!("{place} tek işlemde yazıldı: {}", layers.join("; "));
        for r in output.relations.iter().filter(|r| r.added + r.removed > 0) {
            said.push_str(&format!(
                "; ilişki satırları (“{}”): +{} −{}",
                r.relation, r.added, r.removed
            ));
        }
        said.push('.');
        said
    }

    fn bound_sync(
        &mut self,
        link: &SourceLink,
        direction: SyncDirection,
        discard: bool,
        topology: Option<SyncTopology>,
    ) {
        let name = self.bound_name(&link.layer);
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let input = SourcesSync {
            layer: link.layer.clone(),
            direction,
            with: Vec::new(),
            discard,
            topology,
        };
        match sync::execute(&mut ExecutionContext::new(&mut doc.model), input) {
            CommandResult::Completed { output, warnings } => {
                let what = |n: u32, word: &str| (n > 0).then(|| format!("{n} {word}"));
                let parts: Vec<String> = [
                    what(output.added, "eklendi"),
                    what(output.modified, "değişti"),
                    what(output.removed, "silindi"),
                    what(output.followed, "alanın dışındaki komşu izledi"),
                ]
                .into_iter()
                .flatten()
                .collect();
                let file = file_name(&link.path);
                let said = match (direction, parts.is_empty()) {
                    (SyncDirection::Write, true) => {
                        format!(
                            "“{name}” zaten {file} › {} ile aynı; yazılacak bir şey yok.",
                            link.table
                        )
                    }
                    (SyncDirection::Write, false) => format!(
                        "“{name}” {file} › {} tablosuna yazıldı: {}{}.",
                        link.table,
                        parts.join(", "),
                        if output.columns.is_empty() {
                            String::new()
                        } else {
                            format!("; yeni sütunlar: {}", output.columns.join(", "))
                        }
                    ),
                    (SyncDirection::Read, true) => {
                        format!(
                            "“{name}” {file} › {} ile aynı; okunacak bir değişiklik yok.",
                            link.table
                        )
                    }
                    (SyncDirection::Read, false) => format!(
                        "“{name}” {file} › {} tablosundan okundu: {}. Ctrl+Z geri alır.",
                        link.table,
                        parts.join(", ")
                    ),
                };
                self.announce(
                    if warnings.is_empty() {
                        Level::Success
                    } else {
                        Level::Warn
                    },
                    said,
                );
                for w in warnings {
                    self.say(Level::Warn, w.message);
                }
            }
            // The file changed since: the two sides are put together, not written over (docs/adr/0538).
            // The window says why; without a base the reconcile's refusal is said. A neighbour outside the area
            // changed between the read and the lock (docs/adr/0585) is not the layer's: writing again reads it anew.
            CommandResult::Conflict { error }
                if error.code == "source_changed"
                    && direction == SyncDirection::Write
                    && error.path.as_deref() != Some("topology") =>
            {
                self.open_reconcile(&link.layer, true);
            }
            CommandResult::Conflict { error } if error.code == "pending_changes" => {
                self.bound_pending = Some(link.layer.clone());
                self.show(&SOURCE_DISCARD);
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => {
                self.announce(Level::Error, error.message);
            }
            _ => {}
        }
    }

    /// Kaynaktan oku over the layer's own edits, asked: “Değişiklikleri at” reads with `discard`.
    pub(crate) fn bound_discard(&mut self) {
        if let Some(layer) = self.bound_pending.take()
            && let Some(link) = self.bound_link(&layer)
        {
            self.bound_sync(&link, SyncDirection::Read, true, None);
        }
    }

    pub(crate) fn bound_discard_question(&self) -> Element<'_, Message> {
        let layer = self.bound_pending.clone().unwrap_or_default();
        let name = self.bound_name(&layer);
        let table = self
            .bound_link(&layer)
            .map(|l| format!("{} › {}", file_name(&l.path), l.table))
            .unwrap_or_default();
        kentos_ui::widget::overlay::modal(
            kentos_ui::widget::Confirm::new(
                "Kaynaktan oku",
                Message::DialogConfirmed,
                Message::DialogClosed,
            )
            .message(format!(
                "“{name}” katmanı {table} ile son eşleştiğinden beri değişti. Okumak katmanı tablonun hâline getirir ve bu \
                 değişiklikleri götürür (Ctrl+Z geri alır). Önce Kaynağa yaz ile yazabilirsiniz."
            ))
            .confirm("Değişiklikleri at ve oku")
            .destructive(),
            Message::DialogClosed,
        )
    }

    /// Anahtar alanı: the binding's key set (or taken away) as an undo step; why not, when a row has no value or two
    /// share one.
    fn bound_key(&mut self, link: &SourceLink, key: Option<String>) {
        let name = self.bound_name(&link.layer);
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let input = SourcesEdit {
            edit: SourcesEditOp::Key {
                id: link.id.clone(),
                key: key.clone(),
            },
        };
        match edit::execute(&mut ExecutionContext::new(&mut doc.model), input) {
            CommandResult::Completed { .. } => self.announce(
                Level::Success,
                match key {
                    Some(k) => format!(
                        "“{name}” katmanının anahtarı “{k}”: tablo yeniden yazılınca etiket iğneleri satırı bu alanın değeriyle bulur. Ctrl+Z geri alır."
                    ),
                    None => format!(
                        "“{name}” katmanının anahtarı kalktı: etiket iğneleri satırın kimliğiyle ve geometrisiyle izlenir. Ctrl+Z geri alır."
                    ),
                },
            ),
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => self.announce(Level::Error, error.message),
            _ => {}
        }
    }

    fn bound_unlink(&mut self, link: &SourceLink) {
        let name = self.bound_name(&link.layer);
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let input = SourcesEdit {
            edit: SourcesEditOp::Unlink {
                id: link.id.clone(),
            },
        };
        match edit::execute(&mut ExecutionContext::new(&mut doc.model), input) {
            CommandResult::Completed { .. } => self.announce(
                Level::Success,
                format!(
                    "“{name}” katmanının {} › {} bağı çözüldü; nesneleri çizimde kaldı.",
                    file_name(&link.path),
                    link.table
                ),
            ),
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => self.announce(Level::Error, error.message),
            _ => {}
        }
    }
}

impl App {
    /// Says what opening found of the bound files (docs/adr/0506): moved with the project, missing, or another
    /// content at the relative path (left for Kaynak ▸ Yeniden bağla).
    pub(crate) fn say_located(
        &mut self,
        found: &kentos_native_application::source_places::Located,
    ) {
        for (_, layer, from, to) in &found.moved {
            let name = self.bound_name(layer);
            self.say(
                Level::Info,
                format!("“{name}” katmanının kaynağı yerinde değildi; projenin yanında bulundu: {} ({from} yerine).", file_name(to)),
            );
        }
        for (_, layer, path) in &found.missing {
            let name = self.bound_name(layer);
            self.say(
                Level::Warn,
                format!("“{name}” katmanının kaynağı bulunamadı ({path}). Nesneler çizimde; dosyayı Kaynak ▸ Yeniden bağla ile gösterin."),
            );
        }
        for (_, layer, path) in &found.differs {
            let name = self.bound_name(layer);
            self.say(
                Level::Warn,
                format!("“{name}” katmanının projenin yanındaki kaynağı ({}) son eşleştiği dosya değil; bağlanmadı.", file_name(path)),
            );
        }
        // A data layer's GeoPackage (docs/adr/9107 §3).
        for (_, layer, from, to) in &found.layers_moved {
            self.say(
                Level::Info,
                format!("“{layer}” veri katmanının dosyası yerinde değildi; projenin yanında bulundu: {} ({from} yerine).", file_name(to)),
            );
        }
        for (_, layer, path) in &found.layers_missing {
            self.say(
                Level::Warn,
                format!("“{layer}” veri katmanının dosyası bulunamadı ({path}). Katman boş çizilir; dosyayı projenin yanına koyup yeniden açın."),
            );
        }
        // A map work item's file (docs/adr/1201 §1).
        for (_, item, from, to) in &found.work_moved {
            self.say(
                Level::Info,
                format!("Harita işi “{item}” öğesinin dosyası yerinde değildi; projenin yanında bulundu: {} ({from} yerine).", file_name(to)),
            );
        }
        for (_, item, path) in &found.work_missing {
            self.say(
                Level::Warn,
                format!("Harita işi “{item}” öğesinin dosyası bulunamadı ({path}). Harita işi panelinde Yeniden bağla ile gösterin."),
            );
        }
        for (_, item, path) in &found.work_differs {
            self.say(
                Level::Warn,
                format!("Harita işi “{item}” öğesinin projenin yanındaki dosyası ({}) kabul edilen içerik değil; bağlanmadı. Yeniden bağla ile seçin.", file_name(path)),
            );
        }
    }
}

fn file_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned())
}
