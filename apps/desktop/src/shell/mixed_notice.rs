//! Vertices with Zs and vertices without in one object (docs/adr/9407 §4, decision 12). A command that would join them
//! asks (`mixed_dimensions`, status `needs_input`) and writes nothing; the card over the drawing says so and gives the
//! answers. “Çalışma kotunu ver (… m)” runs the refused call again with `mixedDimensions: work`, “Z'siz yaz” with
//! `drop`: one undo step either way. Kapat leaves the drawing as it is. A write after the question, or another
//! drawing, takes the card away: the call was asked of the drawing as it was. Back on a drawing, what it was asked
//! before does not come again.
//!
//! The card follows the drawing's refused calls, whatever made them (a tool, a panel, the command line); the answer
//! is the same call through the registry, as Python and MCP make it. What asked goes on as after its own write
//! (docs/adr/9407 decision 17): the tool that asked starts over or ends as its write would have it (`Tool::answered`),
//! the window that asked closes. Kapat leaves them as they were, the tool's draft there to be put right.

use iced::widget::{Column, Row, button, container, opaque, row};
use iced::{Center, Element, Fill, Task};
use kentos_commands::{CallOp, MixedDimensions, codes};
use kentos_domain::RefusedAs;
use kentos_interaction::Level;
use kentos_native_application::ExecutionContext;
use kentos_ui::icon::{Icon, Tone, icon};
use kentos_ui::{label, style};

use crate::app::{App, Message};

/// The refused call the card asks about.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Asked {
    pub(crate) command: String,
    pub(crate) input: serde_json::Value,
    /// The drawing's revision when the call was refused: a write since takes the card away.
    revision: u64,
    /// What made the call: what the answer finishes.
    asker: Asker,
}

/// What made a refused call.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Asker {
    /// A tool's event, in this run of the session (`Session::runs`).
    Tool(u64),
    /// The window open over the drawing.
    Window(crate::app::Dialog),
    /// A panel, the command line: nothing to finish.
    Other,
}

/// What the card follows: the drawing's session with the last refused call looked at, and the call asked about.
#[derive(Debug, Default)]
pub(crate) struct MixedNotice {
    seen: Option<(u64, u64)>,
    pub(crate) asked: Option<Asked>,
    /// The last question a tool's event asked: its refused call's number and the tool's run.
    by_tool: Option<(u64, u64)>,
}

/// The number of the drawing's last refused call, 0 when none: noted before a tool's event.
pub(crate) fn last_refused(model: &kentos_domain::Document) -> u64 {
    model.refused_calls().map(|r| r.seq).max().unwrap_or(0)
}

fn asks(r: &kentos_domain::RefusedCall) -> bool {
    r.refused == RefusedAs::NeedsInput
        && r.error
            .as_ref()
            .is_some_and(|e| e.code == codes::MIXED_DIMENSIONS)
}

impl MixedNotice {
    /// After a tool's event in the run `run`: a question its writes asked since the refused call `before` is the
    /// tool's.
    pub(crate) fn note_tool(&mut self, model: &kentos_domain::Document, before: u64, run: u64) {
        if let Some(seq) = model
            .refused_calls()
            .filter(|r| r.seq > before && asks(r))
            .map(|r| r.seq)
            .max()
        {
            self.by_tool = Some((seq, run));
        }
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    /// The refused call again, with the answer.
    Answer(MixedDimensions),
    Close,
}

fn msg(e: Event) -> Message {
    Message::MixedNotice(e)
}

/// The call's input with the answer in it.
pub(crate) fn answered(input: &serde_json::Value, how: MixedDimensions) -> serde_json::Value {
    let mut input = input.clone();
    if let (Some(fields), Ok(how)) = (input.as_object_mut(), serde_json::to_value(how)) {
        fields.insert("mixedDimensions".into(), how);
    }
    input
}

impl App {
    /// After every message: a new refused call that asks about mixed vertices opens the card; a write since the
    /// question, or another drawing, takes it away.
    pub(crate) fn follow_mixed(&mut self) {
        let Some(doc) = &self.document else {
            self.mixed.asked = None;
            return;
        };
        let session = doc.session;
        let seen = match self.mixed.seen {
            Some((s, n)) if s == session => n,
            _ => {
                // Another drawing: what it was asked before, answered or not, is not asked again; only its new calls
                // open the card.
                self.mixed.asked = None;
                let last = doc.model.refused_calls().map(|r| r.seq).max().unwrap_or(0);
                self.mixed.seen = Some((session, last));
                return;
            }
        };
        let revision = doc.model.revision();
        let mut last = seen;
        let mut asked = None;
        for r in doc.model.refused_calls().filter(|r| r.seq > seen) {
            last = r.seq;
            if asks(r) {
                let asker = match self.mixed.by_tool {
                    Some((seq, run)) if seq == r.seq => Asker::Tool(run),
                    _ => self.dialog.map_or(Asker::Other, Asker::Window),
                };
                asked = Some(Asked {
                    command: r.command.clone(),
                    input: r.input.clone(),
                    revision,
                    asker,
                });
            }
        }
        self.mixed.seen = Some((session, last));
        if asked.is_some() {
            self.mixed.asked = asked;
        } else if self
            .mixed
            .asked
            .as_ref()
            .is_some_and(|a| a.revision != revision)
        {
            self.mixed.asked = None;
        }
    }

    pub(crate) fn mixed_notice_event(&mut self, event: Event) -> Task<Message> {
        let Event::Answer(how) = event else {
            self.mixed.asked = None;
            return Task::none();
        };
        let (Some(asked), Some(doc)) = (self.mixed.asked.take(), self.document.as_mut()) else {
            return Task::none();
        };
        let answer = kentos_native_application::registry::run(
            &mut ExecutionContext::new(&mut doc.model),
            &asked.command,
            CallOp::Execute,
            answered(&asked.input, how),
        );
        match answer {
            Ok(v) if v["status"] == "completed" => {
                for warning in v["warnings"].as_array().into_iter().flatten() {
                    if let Some(text) = warning["message"].as_str() {
                        self.say(Level::Warn, text.to_owned());
                    }
                }
                // `drop`'s warning says what it did; `work` has none.
                if how == MixedDimensions::Work {
                    let words = self.mixed_work_done();
                    self.say(Level::Success, words);
                }
                self.finish_asker(asked.asker);
            }
            Ok(v) => self.say(
                Level::Warn,
                v["error"]["message"].as_str().unwrap_or("").to_owned(),
            ),
            Err(unrun) => self.say(Level::Warn, unrun.message),
        }
        Task::none()
    }

    /// What `work` wrote, said after it: the undo step's name and the elevation given.
    fn mixed_work_done(&self) -> String {
        let Some(doc) = self.document.as_ref() else {
            return String::new();
        };
        let level = self
            .format()
            .length(doc.model.settings().working_elevation());
        match doc.model.undo_labels().into_iter().next() {
            Some(step) => format!("{step}: Z'siz köşeler çalışma kotunu ({level}) aldı."),
            None => format!("Z'siz köşeler çalışma kotunu ({level}) aldı."),
        }
    }

    /// The answer wrote what was asked: what asked goes on as after its own write. The tool (still the same run: not
    /// one started since) starts over or ends, the window (still open) closes.
    fn finish_asker(&mut self, asker: Asker) {
        match asker {
            Asker::Tool(run) if self.session.is_running() && self.session.runs() == run => {
                self.with_tool(|s, cx| s.answered(cx));
                if !self.session.is_running() {
                    self.field = None;
                    self.snap = None;
                }
            }
            Asker::Window(dialog) if self.dialog == Some(dialog) => self.dialog = None,
            _ => {}
        }
    }

    /// The words of the card's button that gives the working elevation, the elevation with its unit (feet and inches
    /// carry their own marks): what a trace presses it by (traces/player.rs).
    pub(crate) fn mixed_work_words(&self) -> Option<String> {
        let doc = self.document.as_ref()?;
        let level = doc.model.settings().working_elevation();
        Some(format!(
            "Çalışma kotunu ver ({})",
            self.format().length(level)
        ))
    }

    /// The card over the drawing while a call asks about mixed vertices; over the window open on it, when one is,
    /// in [`App::mixed_notice_over_window`].
    pub(crate) fn mixed_notice_view(&self) -> Option<Element<'_, Message>> {
        if self.dialog.is_some() {
            return None;
        }
        Some(
            container(self.mixed_notice_card()?)
                .padding(12)
                .center_x(Fill)
                .into(),
        )
    }

    /// The card over the window open on the drawing (a window's write asks, or a window opens while the card is
    /// there): under the window's dimmed back a press on the card would close the window, so it is over the window,
    /// at the top, and a press on it stays on it.
    pub(crate) fn mixed_notice_over_window(&self) -> Option<Element<'_, Message>> {
        self.dialog?;
        Some(
            container(opaque(self.mixed_notice_card()?))
                .padding(12)
                .center_x(Fill)
                .into(),
        )
    }

    fn mixed_notice_card(&self) -> Option<Element<'_, Message>> {
        self.mixed.asked.as_ref()?;
        let work = self.mixed_work_words()?;
        let words = Column::new()
            .spacing(2)
            .push(label::strong("Z'li ve Z'siz köşeler bir nesnede birleşiyor"))
            .push(label::caption(
                "Hiçbir şey yazılmadı. Z'siz köşeler projenin çalışma kotunu alsın ya da nesne Z'siz yazılsın. \
                 Çalışma kotu Proje ayarları › Genel'dedir.",
            ));
        let actions = Row::new()
            .spacing(6)
            .push(
                button(label::body(work))
                    .on_press(msg(Event::Answer(MixedDimensions::Work)))
                    .padding(kentos_ui::theme::metrics::action())
                    .style(style::button::primary),
            )
            .push(
                button(label::body("Z'siz yaz"))
                    .on_press(msg(Event::Answer(MixedDimensions::Drop)))
                    .padding(kentos_ui::theme::metrics::action())
                    .style(style::button::secondary),
            )
            .push(
                button(icon(Icon::Close).size(14.0))
                    .on_press(msg(Event::Close))
                    .padding(kentos_ui::theme::metrics::icon_small(14.0))
                    .style(style::button::ghost),
            );
        let card = container(
            row![
                icon(Icon::Warning).size(18.0).tone(Tone::Warning),
                container(words).width(Fill),
                actions
            ]
            .spacing(12)
            .align_y(Center),
        )
        .padding([10, 14])
        .max_width(820.0)
        .style(style::container::popover);
        Some(card.into())
    }
}
