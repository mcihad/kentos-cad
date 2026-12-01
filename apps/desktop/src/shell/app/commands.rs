//! Running commands: a web command id's desktop handler, undo and redo, a command's on or off state and
//! whether it can run, a name typed in the command line.

use super::*;
use crate::command_rows::{CommandRow, command_row};

/// The shell's own commands: the file on screen, the history's steps, the ribbon, the command line, Esc.
pub(crate) static ROWS: &[CommandRow] = &[
    // The drawing on screen is left first: its unsent cloud work to its draft, or the question.
    // The file chosen first; the drawing on screen asked about only once there is one to open in its place
    // (the second round's T10, docs/adr/9347).
    command_row!("file.open", |app, _id| {
        // A file chosen for an earlier Aç whose leaving was not answered is not opened by this one.
        app.open_after_leave = None;
        app.open()
    }),
    // A cloud project saves to the server (cloud/file.rs); Farklı kaydet writes a local file.
    command_row!("file.save", |app, _id| {
        let cloud = app
            .document
            .as_ref()
            .is_some_and(|d| d.cloud_source().is_some());
        if cloud {
            app.save_cloud()
        } else {
            app.save(false)
        }
    }),
    command_row!("file.saveAs", |app, _id| app.save(true)),
    command_row!("view.ribbonCollapse", |app, _id| {
        app.ribbon_collapsed = !app.ribbon_collapsed;
        app.ribbon_peek = false;
    }),
    command_row!("commandline.focus", |_app, _id| operation::focus(
        COMMAND_INPUT
    )),
    command_row!("edit.undo", |app, _id| app.undo()).enabled(|app, _id| {
        let doc = app.document.as_ref().map(|doc| &doc.model);
        doc.is_some_and(kentos_domain::Document::can_undo)
            || (app.session.is_running() && app.session.point_count() > 0)
    }),
    command_row!("edit.redo", |app, _id| app.step_history(false)).enabled(|app, _id| {
        let doc = app.document.as_ref().map(|doc| &doc.model);
        doc.is_some_and(kentos_domain::Document::can_redo)
    }),
    // Esc with nothing to cancel leaves full screen (view_commands.rs).
    command_row!("tool.cancel", |app, _id| {
        if app.fullscreen && !app.cancellable() {
            return app.toggle_fullscreen();
        }
        app.cancel()
    }),
];

impl App {
    /// The commands the tools asked for, run after the update.
    pub(crate) fn command_tasks(&mut self) -> Task<Message> {
        let ids = self.asked.take(|ask| match ask {
            crate::asked::Ask::Command(id) => Ok(id),
            other => Err(other),
        });
        Task::batch(ids.into_iter().map(|id| self.run(id)).collect::<Vec<_>>())
    }

    /// Runs a command of the catalog: its row, or the first family that answers it (command_rows.rs; the program's
    /// list is command_list.rs). A command neither has is the program's fault, said aloud.
    pub fn run(&mut self, id: &'static str) -> Task<Message> {
        // Whatever runs a command closes the application menu.
        self.app_menu = None;
        let Some(command) = catalog().get(id) else {
            self.error(format!("Komut bulunamadı: {id}"));
            return Task::none();
        };
        // A module's program runs only its own commands, whatever asks (docs/adr/0802): a menu, a panel or a cell
        // left from another program's layout finds the same refusal as a typed name.
        if let Some(why) = self.not_offered(id, command.title) {
            self.error(why);
            return Task::none();
        }
        match command.standing {
            Standing::Runs => {}
            Standing::Pending => {
                let why = command.pending_note.unwrap_or("Geliştirme aşamasında");
                self.output(format!("“{}”: {why}.", command.title));
                return Task::none();
            }
        }

        // While Blok düzenleyici is open the drawing set aside waits: its file, cloud and sheet commands are refused
        // (block_editor.rs, docs/adr/0316 §1).
        if self.cad.block_editor.is_some()
            && ["file.", "cloud.", "sheet.", "project."]
                .iter()
                .any(|p| id.starts_with(p))
        {
            self.warn(crate::block_editor::OPEN);
            return Task::none();
        }
        if let Some(row) = crate::command_rows::row(id) {
            return (row.run)(self, id);
        }
        for family in crate::command_rows::families() {
            if let Some(task) = (family.run)(self, id) {
                return task;
            }
        }
        self.no_handler(id);
        Task::none()
    }

    /// A command run from the ribbon, a menu or a key: first among the recent ones (usage review G30-45), twelve kept.
    pub(crate) fn note_recent(&mut self, id: &'static str) {
        self.recent_runs.retain(|r| *r != id);
        self.recent_runs.insert(0, id);
        self.recent_runs.truncate(12);
    }

    /// The commands of `ids` last run, the latest first, five at most: a long menu's first rows.
    pub(crate) fn recent_of(&self, ids: &[&'static str]) -> Vec<&'static str> {
        self.recent_runs
            .iter()
            .filter(|r| ids.contains(r))
            .take(5)
            .copied()
            .collect()
    }

    /// A command the catalog says runs (catalog/v1/desktop.json) reached a dispatcher that has no arm for it: the
    /// program's fault, said aloud. A feature's dispatcher ends with this, so a command listed without its arm does
    /// not pass as done (the programs' test runs every command and looks for these words).
    pub(crate) fn no_handler(&mut self, id: &str) {
        self.error(format!("{id}: masaüstü işleyicisi eksik"));
    }

    /// Undoes or redoes the drawing's last step, saying which (the web's
    /// “Geri alındı: Ekle”); with nothing to undo or redo, says that.
    pub(crate) fn step_history(&mut self, undo: bool) {
        if let Some(problem) = self
            .document
            .as_ref()
            .and_then(|d| d.model.sheet_history_problem(!undo))
        {
            self.warn(problem);
            return;
        }
        let Some(doc) = &mut self.document else {
            self.output("Açık çizim yok.");
            return;
        };
        // A step already written to a bound layer's source: the undo is the drawing's until the next write
        // (docs/adr/0598 §4).
        let written = if undo && !doc.model.settings().sources.is_empty() {
            doc.model
                .undo_report()
                .map(|r| kentos_native_application::sources::undoing_written(&doc.model, &r))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let step = if undo {
            doc.model.undo()
        } else {
            doc.model.redo()
        };
        if step.is_some() {
            self.echo_history(undo);
        }
        self.output(match (step, undo) {
            (Some(label), true) if !written.is_empty() => format!(
                "Geri alındı: {label}. Bu adım {} kaynağına yazılmıştı; kaynakta hâlâ duruyor. Kaynağa yaz geri almayı \
                 kaynağa da yazar; o arada kaynakta değişen satır varsa yazma reddedilir.",
                written.iter().map(|n| format!("“{n}”")).collect::<Vec<_>>().join(", ")
            ),
            (Some(label), true) => format!("Geri alındı: {label}"),
            (Some(label), false) => format!("Yinelendi: {label}"),
            (None, true) => "Geri alınacak değişiklik yok.".to_owned(),
            (None, false) => "Yinelenecek değişiklik yok.".to_owned(),
        });
    }

    /// Whether a command shows as on; none for one that is not a toggle. Its row says (command_rows.rs), or the family
    /// that answers it.
    pub fn checked(&self, id: &str) -> Option<bool> {
        match crate::command_rows::row(id) {
            Some(row) => row.checked.of(self, id),
            None => crate::command_rows::families()
                .iter()
                .find_map(|family| family.checked.and_then(|asks| asks(self, id))),
        }
    }

    /// Whether a command can run now. Its row or its family says; a command neither says anything of can, but for
    /// the rules of every command.
    pub fn available(&self, id: &str) -> bool {
        // A command a module's program does not offer is off wherever it shows (docs/adr/0802).
        if !self.offers(id) {
            return false;
        }
        let said = match crate::command_rows::row(id) {
            Some(row) => row.enabled.of(self, id),
            None => crate::command_rows::families()
                .iter()
                .find_map(|family| family.enabled.and_then(|asks| asks(self, id))),
        };
        // A drawing tool that writes another kind than the typed active layer holds (docs/adr/0622 §5); a selection
        // tool that takes none of the selected kinds (UR-007).
        said.unwrap_or_else(|| {
            self.layer_misfit(id).is_none() && self.selection_misfit(id).is_none()
        })
    }

    /// Why a command is off, when it says: its tip shows it.
    pub fn why_disabled(&self, id: &str) -> Option<String> {
        // Another module's command says which program has it (docs/adr/0802).
        let title = catalog().get(id).map_or(id, |c| c.title);
        if let Some(why) = self.not_offered(id, title) {
            return Some(why);
        }
        let said = match crate::command_rows::row(id) {
            Some(row) => row.why.and_then(|why| why(self, id)),
            None => crate::command_rows::families()
                .iter()
                .find_map(|family| family.why.and_then(|why| why(self, id))),
        };
        said.or_else(|| self.layer_misfit(id))
            .or_else(|| self.selection_misfit(id))
    }

    /// A name typed in the command line: an alias, the command's name or its
    /// title. A tool started from there gets the keyboard for the drawing.
    pub(crate) fn run_typed(&mut self, text: &str) -> Task<Message> {
        if text.is_empty() {
            return Task::none();
        }
        // The program's own names first (module_names.rs, docs/adr/8002): in KentOS Mimari, PENCERE is the window.
        if let Some(task) = self.run_module_name(text) {
            return task;
        }
        // Klasik CAD komut adları, when the preference is on (alias_profile.rs, docs/adr/0282):
        // the profile holds no name of KentOS's, which keep their meaning.
        if let Some(task) = self.run_profile_name(text) {
            return task;
        }
        // A tool's method by its own name (DOR: Ölçülendirme as Koordinat; docs/adr/0147 §7),
        // as the ribbon's menu starts it: the tool, then its option.
        if let Some(method) = catalog().method_by_alias(text)
            && let Some(option) = method.option
        {
            // A module's program runs only its own commands and methods (docs/adr/0802).
            if let Some(why) = self.method_not_offered(method.id, option, method.label) {
                self.error(why);
                return Task::none();
            }
            self.remember(text);
            let task = self.run_method(method.id, option, method.label);
            if self.session.is_running() {
                self.line_focused = false;
                return Task::batch([task, release_keyboard()]);
            }
            return task;
        }
        let folded = fold(text);
        // A full name first: an alias, a title (docs/adr/0281).
        let named = crate::typed_names::named(text, self.sheet_tab);
        let found = match &named {
            crate::typed_names::Named::One(command, false) => Some(*command),
            _ => None,
        };
        // A model of the user's, by its name (“Parsel ölçüleri”, “Parsel ölçüleri…”).
        let model = found.is_none().then(|| {
            self.user_models()
                .find(|m| {
                    fold(&m.label) == folded
                        || fold(&format!("{}…", m.label)) == folded
                        || text == format!("processing.model.{}", m.id)
                })
                .map(|m| m.id.clone())
        });
        if let Some(Some(id)) = model {
            self.remember(text);
            return self.processing_command(&format!("processing.model.{id}"));
        }
        // The start of one command's name runs it, said; a name or start several share is said with them.
        let found = match named {
            crate::typed_names::Named::One(command, true) => {
                self.output(format!("“{text}”: {}.", command.title));
                Some(command)
            }
            crate::typed_names::Named::Several(commands) => {
                self.error(format!(
                    "“{text}” birden çok komutu anlatıyor: {}. Komutun adını tam yazın.",
                    crate::typed_names::candidates(&commands)
                ));
                return Task::none();
            }
            _ => found,
        };
        match found {
            Some(command) => {
                // A module's program runs only its own commands (docs/adr/0802).
                if let Some(why) = self.not_offered(command.id, command.title) {
                    self.error(why);
                    return Task::none();
                }
                // As on the web (`CommandLine.run`): the line's ↑ brings it back; the
                // typed name is not said, a tool says its own as it starts.
                self.remember(text);
                let task = self.run(command.id);
                if command.id.starts_with("tool.") && self.session.is_running() {
                    self.line_focused = false;
                    return Task::batch([task, release_keyboard()]);
                }
                task
            }
            None => {
                self.error(format!(
                    "“{text}” adında bir komut yok. Tüm komutlar ve kısayollar için F1’e basın."
                ));
                Task::none()
            }
        }
    }
}
