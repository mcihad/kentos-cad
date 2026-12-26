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
    command_row!("file.save", |app, _id| app.save(false)),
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
    /// Runs a command of the catalog: its row, or the first family that answers it (command_rows.rs; the program's
    /// list is command_list.rs). A command neither has is the program's fault, said aloud.
    pub fn run(&mut self, id: &'static str) -> Task<Message> {
        // Whatever runs a command closes the application menu.
        self.app_menu = None;
        let Some(command) = catalog().get(id) else {
            self.error(format!("Komut bulunamadı: {id}"));
            return Task::none();
        };
        match command.standing {
            Standing::Runs => {}
            Standing::Pending => {
                let why = command.pending_note.unwrap_or("Geliştirme aşamasında");
                self.output(format!("“{}”: {why}.", command.title));
                return Task::none();
            }
        }

        // While Blok düzenleyici is open the drawing set aside waits: its file and sheet commands are refused
        // (block_editor.rs, docs/adr/0316 §1).
        if self.cad.block_editor.is_some()
            && ["file.", "sheet.", "project."]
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

    /// A text typed to the running command, first among the ones typed again; ten kept.
    pub(crate) fn note_typed(&mut self, text: &str) {
        if text.is_empty() || !self.session.is_running() {
            return;
        }
        self.recent_typed.retain(|t| t != text);
        self.recent_typed.insert(0, text.to_owned());
        self.recent_typed.truncate(10);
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
        let step = if undo {
            doc.model.undo()
        } else {
            doc.model.redo()
        };
        if step.is_some() {
            self.echo_history(undo);
        }
        self.output(match (step, undo) {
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
        if !self.offers(id) {
            return false;
        }
        let said = match crate::command_rows::row(id) {
            Some(row) => row.enabled.of(self, id),
            None => crate::command_rows::families()
                .iter()
                .find_map(|family| family.enabled.and_then(|asks| asks(self, id))),
        };
        // A selection tool that takes none of the selected kinds (UR-007).
        said.unwrap_or_else(|| self.selection_misfit(id).is_none())
    }

    /// Why a command is off, when it says: its tip shows it.
    pub fn why_disabled(&self, id: &str) -> Option<String> {
        let said = match crate::command_rows::row(id) {
            Some(row) => row.why.and_then(|why| why(self, id)),
            None => crate::command_rows::families()
                .iter()
                .find_map(|family| family.why.and_then(|why| why(self, id))),
        };
        said.or_else(|| self.selection_misfit(id))
    }

    /// Whether the line holds a whole name [`run_typed`](Self::run_typed) knows: Enter runs what it names, not the
    /// list's first row, which cannot say a tool's method. What is typed while a command runs is that command's.
    pub(crate) fn typed_exactly(&self) -> bool {
        let text = self.command_input.trim();
        !text.is_empty()
            && !self.session.takes_text()
            && (crate::typed_variables::read(text).is_some()
                || crate::keymap::active().command_named(text).is_some()
                || crate::alias_profile::classic().find(text).is_some()
                || crate::alias_profile::classic().answer(text).is_some()
                || crate::module_names::names().find(text).is_some()
                || catalog().method_by_alias(text).is_some()
                || matches!(
                    crate::typed_names::named(text, self.sheet_tab),
                    crate::typed_names::Named::One(_, false)
                ))
    }

    /// A name typed in the command line: an alias, the command's name or its
    /// title. A tool started from there gets the keyboard for the drawing.
    pub(crate) fn run_typed(&mut self, text: &str) -> Task<Message> {
        if text.is_empty() {
            return Task::none();
        }
        // A setting's name, with its value or without (typed_variables.rs, docs/adr/9508).
        if let Some(task) = self.run_variable(text) {
            return task;
        }
        // The user's own names, then the standard command names (alias_profile.rs, docs/adr/9504).
        if let Some(task) = self.run_profile_name(text) {
            return task;
        }
        // The program's own names (module_names.rs, docs/adr/8002): PENCERE is the window.
        if let Some(task) = self.run_module_name(text) {
            return task;
        }
        // A tool's method by its own name (DOR: Ölçülendirme as Koordinat; docs/adr/0147 §7),
        // as the ribbon's menu starts it: the tool, then its option.
        if let Some(method) = catalog().method_by_alias(text)
            && let Some(option) = method.option
        {
            self.remember(text);
            let task = self.run_method(method.id, option, method.label);
            if self.session.is_running() {
                self.line_focused = false;
                return Task::batch([task, release_keyboard()]);
            }
            return task;
        }
        // A full name first: an alias, a title (docs/adr/0281).
        let named = crate::typed_names::named(text, self.sheet_tab);
        let found = match &named {
            crate::typed_names::Named::One(command, false) => Some(*command),
            _ => None,
        };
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
