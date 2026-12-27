//! A panel follows the drawing in front (docs/adr/8057 §133). Its file's `onDocument` names the command that fills it
//! for a drawing: it runs when the user opened the panel by hand, when another drawing comes to the front, and when the
//! drawing is saved as another file, once the panel is in sight. Its code is given the panel's values as they stand,
//! those of the drawing shown before, so that what was typed is not lost with them. A panel its own code filled while it
//! ran on the drawing in front needs nothing.
//!
//! The user did not ask for it, so it is not told: no notice, no window to get Python ready; a panel that cannot be
//! filled now is filled when it can. A button of the ribbon pressed while it runs waits for its end. Nor does its code
//! do anything but read the drawing and fill the panel: it writes nothing, opens no window and asks no agent.

use std::path::PathBuf;

use iced::Task;
use kentos_headless::HeadlessError;
use serde_json::Value;

use super::panels::OpenPanel;
use super::runner::{refused, writes};
use crate::app::{App, Message, Panel};

/// What started the command, where a component's id stands for the others; no id is written so.
const FOLLOWS: &str = "(öne gelen çizim)";

/// Why what it fills the panel with is all its code may do.
const ONLY_FILLS: &str = "Panel öndeki çizim için kendiliğinden dolduruluyor: eklenti yalnız çizimi okur ve panelini doldurur. Bunu kullanıcı bir düğmeye basınca yapın.";

/// A drawing as a panel was filled for it: its opening (`Document::session`) and the file it had then.
pub(crate) type Filled = (u64, Option<PathBuf>);

impl OpenPanel {
    /// Whether `trigger` is the drawing's coming to the front.
    pub(super) fn is_follow(trigger: &str) -> bool {
        trigger == FOLLOWS
    }

    /// Whether it is being filled for the drawing in front.
    pub(super) fn follows_now(&self) -> bool {
        self.running.as_deref().is_some_and(OpenPanel::is_follow)
    }
}

impl App {
    /// The drawing in front, as a panel filled now is filled for it.
    fn drawing_in_front(&self) -> Option<Filled> {
        self.document.as_ref().map(|d| (d.session, d.path.clone()))
    }

    /// The run of `ext` on opening `session` filled the panel at `at`.
    pub(super) fn ext_panel_filled(&mut self, at: usize, session: Option<u64>) {
        let drawing = self
            .drawing_in_front()
            .filter(|(front, _)| Some(*front) == session)
            .or(session.map(|s| (s, None)));
        if let Some(panel) = self.extensions.panels.get_mut(at) {
            panel.drawing = drawing;
        }
    }

    /// After every message: the panel in sight filled for the drawing in front when it shows another's; the ribbon's
    /// button that waited for that, once it is done.
    pub(crate) fn ext_document_tasks(&mut self) -> Task<Message> {
        if self.extensions.panels.is_empty() {
            return Task::none();
        }
        if let Some((ext, kind, local)) = self.extensions.pressed_meanwhile.take() {
            if !self.ext_follows_now(&ext) {
                return self.ext_command(&ext, &kind, &local);
            }
            self.extensions.pressed_meanwhile = Some((ext, kind, local));
            return Task::none();
        }
        let at = self.extensions.active_panel;
        let Some(front) = self.document.as_ref() else {
            return Task::none();
        };
        let Some((ext, command)) = self.extensions.panels.get(at).and_then(|panel| {
            let shown = panel
                .drawing
                .as_ref()
                .is_some_and(|(session, path)| *session == front.session && *path == front.path);
            let command = panel.definition.on_document.as_ref()?;
            (!shown && panel.running.is_none()).then(|| (panel.ext.clone(), command.clone()))
        }) else {
            return Task::none();
        };
        if !self.docks.is_shown(Panel::Extension) || !self.ext_free_to_follow(&ext) {
            return Task::none();
        }
        // Filled for it from here on whatever its code does: one that fails is not started at every message.
        let front = self.drawing_in_front();
        let panel = &mut self.extensions.panels[at];
        panel.drawing = front;
        // What it said was about the drawing before.
        panel.said = None;
        panel.invalid = None;
        self.ext_panel_start(at, FOLLOWS, command, None)
    }

    /// Whether one of `ext`'s panels is being filled for the drawing in front.
    pub(super) fn ext_follows_now(&self, ext: &str) -> bool {
        self.extensions
            .panels
            .iter()
            .any(|p| p.ext == ext && p.follows_now())
    }

    /// Whether `ext`'s code can run now: Python ready for it, nothing of it running or waiting to, and no other code
    /// writing the drawing.
    fn ext_free_to_follow(&self, ext: &str) -> bool {
        let x = &self.extensions;
        x.python_reasons.get(ext).is_none_or(Option::is_none)
            && self.python.running.is_none()
            && self.extension_writing().is_none()
            && x.runners.get(ext).is_none_or(|r| r.run.is_none())
            && !x.panels.iter().any(|p| p.ext == ext && p.running.is_some())
            && !x.panel_calls.iter().any(|call| call.ext == ext)
            && !x.agent_run.as_ref().is_some_and(|run| run.goes(ext))
    }

    /// Whether the launch of `ext`'s `command` is a panel's following of the drawing.
    pub(super) fn ext_follow_waits(&self, ext: &str, command: &str) -> bool {
        self.follow_call(ext, command).is_some()
    }

    fn follow_call(&self, ext: &str, command: &str) -> Option<usize> {
        self.extensions.panel_calls.iter().position(|call| {
            call.ext == ext && call.command == command && OpenPanel::is_follow(&call.origin.button)
        })
    }

    /// Why a request of `ext`'s running code is not answered, when it runs to fill a panel by itself: a change of the
    /// drawing or of the selection, a window, a question to the user's agent, a file opened wait for a press.
    pub(super) fn ext_follow_refuses(
        &self,
        ext: &str,
        method: &str,
        params: &Value,
    ) -> Option<HeadlessError> {
        let run = self.extensions.runners.get(ext)?.run.as_ref()?;
        let follows = OpenPanel::is_follow(&run.origin.as_ref()?.button);
        let more = matches!(method, "dialog" | "file.open" | "select")
            || method.starts_with("ai.")
            || writes(method, params);
        (follows && more).then(|| refused("capability", ONLY_FILLS))
    }

    /// The launch of `ext`'s `command` failed, and it was a panel's following of the drawing: the panel is let go
    /// without a word, its buttons usable. False for a run someone asked for.
    pub(super) fn ext_follow_dropped(&mut self, ext: &str, command: &str) -> bool {
        let Some(at) = self.follow_call(ext, command) else {
            return false;
        };
        let origin = self.extensions.panel_calls.remove(at).origin;
        if let Some(panel) = self.extensions.answered(&origin) {
            panel.running = None;
        }
        true
    }
}
