//! Vertices with Zs and vertices without in one object (docs/adr/9407 §4, decision 12). A command that would join them
//! asks (`mixed_dimensions`, status `needs_input`) and writes nothing; the card over the drawing says so and gives the
//! answers. “Çalışma kotunu ver (… m)” runs the refused call again with `mixedDimensions: work`, “Z'siz yaz” with
//! `drop`: one undo step either way. Kapat leaves the drawing as it is. A write after the question, or another
//! drawing, takes the card away: the call was asked of the drawing as it was. Back on a drawing, what it was asked
//! before does not come again.
//!
//! The card follows the drawing's refused calls, whatever made them (a tool, a panel, the command line); the answer
//! is the same call through the registry, as Python and MCP make it.

use iced::widget::{Column, Row, button, container, row};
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
}

/// What the card follows: the drawing's session with the last refused call looked at, and the call asked about.
#[derive(Debug, Default)]
pub(crate) struct MixedNotice {
    seen: Option<(u64, u64)>,
    pub(crate) asked: Option<Asked>,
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
            if r.refused == RefusedAs::NeedsInput
                && r.error
                    .as_ref()
                    .is_some_and(|e| e.code == codes::MIXED_DIMENSIONS)
            {
                asked = Some(Asked {
                    command: r.command.clone(),
                    input: r.input.clone(),
                    revision,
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
            }
            Ok(v) => self.say(
                Level::Warn,
                v["error"]["message"].as_str().unwrap_or("").to_owned(),
            ),
            Err(unrun) => self.say(Level::Warn, unrun.message),
        }
        Task::none()
    }

    /// The card over the drawing while a call asks about mixed vertices.
    pub(crate) fn mixed_notice_view(&self) -> Option<Element<'_, Message>> {
        self.mixed.asked.as_ref()?;
        let doc = self.document.as_ref()?;
        let f = self.format();
        let level = doc.model.settings().working_elevation();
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
                // With its unit; feet and inches carry their own marks.
                button(label::body(format!(
                    "Çalışma kotunu ver ({})",
                    f.length(level)
                )))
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
        Some(container(card).padding(12).center_x(Fill).into())
    }
}
