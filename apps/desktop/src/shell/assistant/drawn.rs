//! What an agent's turn does to the drawing, as the user follows it (docs/adr/9520 §4): the call it is writing shown
//! while it is written, a plan that changes what is there put to the user instead of back to the model, what the turn
//! wrote told in a strip with Göster and Geri al, the view brought to a drawing made out of sight.

use iced::Task;
use kentos_agent::Effort;
use kentos_commands::Bounds;
use kentos_headless::{HeadlessError, agent_tools};
use kentos_ui::widget::ai::{self, ToolPhase};
use kentos_ui::widget::docking::{Event as DockEvent, Slot};
use serde_json::Value;

use super::{Call, shown};
use crate::app::{App, Message, Panel};

/// A call the model is writing: its tool and how many items of a drawing it wrote so far.
#[derive(Debug, Default)]
pub(super) struct Draft {
    name: String,
    items: usize,
    /// The end of what came: an item's mark may be cut between two pieces.
    tail: String,
}

/// What starts each item of a drawn list.
const ITEM: &str = "\"kind\"";

impl Draft {
    /// Takes a piece of the input; whether the panel's words change.
    pub(super) fn take(&mut self, name: &str, piece: &str) -> bool {
        let fresh = self.name != name;
        if fresh {
            *self = Draft {
                name: name.to_owned(),
                ..Draft::default()
            };
        }
        self.tail.push_str(piece);
        let found = self.tail.matches(ITEM).count();
        if let Some(at) = self.tail.rfind(ITEM) {
            self.tail.drain(..at + ITEM.len());
        }
        // Enough for a mark cut in two; the rest is not read again.
        let mut from = self.tail.len().saturating_sub(ITEM.len() * 2);
        while !self.tail.is_char_boundary(from) {
            from -= 1;
        }
        self.tail.drain(..from);
        self.items += found;
        fresh || found > 0
    }

    /// The line the panel shows for it.
    pub(super) fn is_open(&self) -> bool {
        !self.name.is_empty()
    }

    pub(super) fn line(&self, id: u64) -> ai::ToolCall {
        let title = agent_tools::call_words(&self.name, &Value::Null);
        ai::ToolCall {
            id,
            name: if self.name == "scene.draw" && self.items > 0 {
                format!("Çizim hazırlanıyor · {} öğe", self.items)
            } else {
                format!("{title} · hazırlanıyor")
            },
            detail: String::new(),
            phase: ToolPhase::Running,
            output: String::new(),
            elapsed: None,
            expanded: false,
            progress: None,
        }
    }
}

/// What the turns' last run of writes put on the drawing: shown over the message box until the user writes again.
#[derive(Clone, Debug)]
pub(crate) struct Wrote {
    /// The message whose turn wrote it, and the drawing.
    pub(super) message: u64,
    document: u64,
    /// Its undo steps, and the drawing's revision after the last: another edit since keeps Geri al away.
    steps: usize,
    revision: u64,
    added: u64,
    changed: u64,
    removed: u64,
    bounds: Option<Bounds>,
}

impl Wrote {
    /// “15 nesne eklendi, 2 değişti”.
    pub(super) fn words(&self) -> String {
        let said: Vec<String> = [
            (self.added, "nesne eklendi"),
            (self.changed, "nesne değişti"),
            (self.removed, "nesne silindi"),
        ]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, what)| format!("{n} {what}"))
        .collect();
        if said.is_empty() {
            "Çizim ayarları değişti".to_owned()
        } else {
            said.join(", ")
        }
    }
}

/// A count of a write's answer: the short one's, or the whole one's summary's.
fn count(value: &Value, key: &str) -> u64 {
    value["summary"]["counts"][key]
        .as_u64()
        .or_else(|| value[key].as_u64())
        .unwrap_or(0)
}

fn bounds_of(value: &Value) -> Option<Bounds> {
    [&value["bounds"], &value["summary"]["bounds"]]
        .into_iter()
        .find_map(|b| serde_json::from_value(b.clone()).ok())
}

/// What a write did, for its line in the panel.
pub(super) fn result_words(value: &Value) -> Option<String> {
    // A plan's counts are what would be done.
    if value["planId"].is_string() || value["written"] == false {
        return None;
    }
    counts_words(value)
}

fn counts_words(value: &Value) -> Option<String> {
    let said: Vec<String> = [
        ("added", "eklendi"),
        ("changed", "değişti"),
        ("removed", "silindi"),
    ]
    .into_iter()
    .filter_map(|(key, what)| {
        let n = count(value, key);
        (n > 0).then(|| format!("{n} nesne {what}"))
    })
    .collect();
    (!said.is_empty()).then(|| said.join(", "))
}

/// A call whose plan waits for the user: the host planned it, wrote nothing since it changes what is there, and kept
/// the plan. The same call as the execution of that plan, with what the card says before its input.
pub(super) fn asks_with_plan(call: &Call, value: &Value) -> Option<(Call, String)> {
    let plan = value["planId"].as_str()?;
    let mode = call.input["mode"].as_str();
    // An approved call answered with another plan is asked again.
    let auto = call.asked.is_some()
        || mode == Some("auto")
        || (mode.is_none() && call.name == "scene.draw");
    if !auto || value["written"] != false {
        return None;
    }
    let mut input = call.input.clone();
    // The card shows what is to be done, not how the program keeps count of it.
    let mut told = input.clone();
    if let Some(fields) = told.as_object_mut() {
        fields.remove("mode");
        fields.remove("planId");
    }
    input["mode"] = Value::from("execute");
    input["planId"] = Value::from(plan);
    let what = counts_words(value)
        .map(|w| w.replace("eklendi", "eklenecek"))
        .map(|w| {
            w.replace("değişti", "değişecek")
                .replace("silindi", "silinecek")
        })
        .unwrap_or_else(|| "Çizimin katmanları ya da ayarları değişecek".to_owned());
    let detail = format!("{what}.\n\n{}", shown(&told));
    let call = Call {
        id: call.id.clone(),
        name: call.name.clone(),
        input,
        asked: Some(detail.clone()),
    };
    Some((call, detail))
}

/// The panel's quick choice of how long the agent thinks, in its order; none: the provider's own.
pub(crate) const EFFORTS: [(Option<Effort>, &str); 4] = [
    (None, "Kendi ayarı"),
    (Some(Effort::Low), "Hızlı"),
    (Some(Effort::Medium), "Dengeli"),
    (Some(Effort::High), "Derin"),
];

impl App {
    /// A call on the drawing in front. One the user approved by its plan, another write having come between (the call
    /// before it, approved with it), is planned again and written when the new plan says what the user said yes to; a
    /// plan that says something else is answered as it is, for the user to see.
    pub(super) fn assistant_call(&mut self, call: &Call) -> Result<Value, HeadlessError> {
        let mut guard = std::mem::take(&mut self.assistant.guard);
        let host = &mut super::host::AppHost(self);
        let mut run = |input: &Value| agent_tools::call(host, &mut guard, &call.name, input);
        let mut result = run(&call.input);
        if let Some(asked) = &call.asked
            && result.as_ref().map_or_else(
                |e| e.code == "plan_required",
                |v| v["status"] != "completed",
            )
        {
            let mut again = call.input.clone();
            again["mode"] = Value::from("auto");
            if let Some(fields) = again.as_object_mut() {
                fields.remove("planId");
            }
            result = run(&again);
            let fresh = Call {
                id: call.id.clone(),
                name: call.name.clone(),
                input: again,
                asked: None,
            };
            if let Some((planned, says)) = result
                .as_ref()
                .ok()
                .and_then(|value| asks_with_plan(&fresh, value))
                && says.split_once('\n').map(|s| s.0) == asked.split_once('\n').map(|s| s.0)
            {
                result = run(&planned.input);
            }
        }
        self.assistant.guard = guard;
        result
    }

    /// The front drawing and its revision, to tell whether a call wrote.
    pub(super) fn assistant_mark(&self) -> Option<(u64, u64)> {
        self.document
            .as_ref()
            .map(|d| (d.session, d.model.revision()))
    }

    /// After a call: what it wrote joins its turn's strip, and a drawing made wholly out of sight is brought into it.
    pub(super) fn assistant_wrote(
        &mut self,
        message: u64,
        before: Option<(u64, u64)>,
        value: &Value,
    ) {
        let (Some((document, was)), Some((now_document, revision))) =
            (before, self.assistant_mark())
        else {
            return;
        };
        if document != now_document || was == revision {
            return;
        }
        let bounds = bounds_of(value);
        let (added, changed, removed) = (
            count(value, "added"),
            count(value, "changed"),
            count(value, "removed"),
        );
        match self
            .assistant
            .wrote
            .as_mut()
            // The user's own edit between two of the agent's writes starts the strip again: Geri al takes back the
            // agent's steps only.
            .filter(|w| w.message == message && w.document == document && w.revision == was)
        {
            Some(w) => {
                w.steps += 1;
                w.revision = revision;
                w.added += added;
                w.changed += changed;
                w.removed += removed;
                w.bounds = match (w.bounds, bounds) {
                    (Some(a), Some(b)) => Some(Bounds {
                        min_x: a.min_x.min(b.min_x),
                        min_y: a.min_y.min(b.min_y),
                        max_x: a.max_x.max(b.max_x),
                        max_y: a.max_y.max(b.max_y),
                    }),
                    (a, b) => a.or(b),
                };
            }
            None => {
                self.assistant.wrote = Some(Wrote {
                    message,
                    document,
                    steps: 1,
                    revision,
                    added,
                    changed,
                    removed,
                    bounds,
                });
            }
        }
        if let Some(b) = bounds.filter(|_| added > 0) {
            let v = self.viewport.camera.visible_bounds();
            let apart =
                b.max_x < v.min_x || b.min_x > v.max_x || b.max_y < v.min_y || b.min_y > v.max_y;
            // The drawing's first objects are shown whole: there is no view of the user's to keep.
            let first = self
                .document
                .as_ref()
                .is_some_and(|d| d.model.len() as u64 <= added);
            if apart || first {
                self.zoom_to_bounds(&b);
            }
        }
    }

    /// Whether Geri al may take back the strip's writes: the drawing in front is theirs and nothing was written since.
    pub(super) fn assistant_can_undo(&self, wrote: &Wrote) -> bool {
        !self.assistant.is_running()
            && self.assistant_mark() == Some((wrote.document, wrote.revision))
    }

    /// Göster: the view on what the turn wrote.
    pub(super) fn assistant_show(&mut self) -> Task<Message> {
        if let Some(w) = &self.assistant.wrote
            && self
                .document
                .as_ref()
                .is_some_and(|d| d.session == w.document)
            && let Some(b) = w.bounds
        {
            self.zoom_to_bounds(&b);
        }
        Task::none()
    }

    /// Geri al: every step the turn wrote; the agent hears of it with the user's next message.
    pub(super) fn assistant_undo(&mut self) -> Task<Message> {
        let Some(wrote) = self.assistant.wrote.take() else {
            return Task::none();
        };
        if !self.assistant_can_undo(&wrote) {
            self.assistant.wrote = Some(wrote);
            return Task::none();
        }
        for _ in 0..wrote.steps {
            self.step_history(true);
        }
        self.assistant.taken_back = true;
        Task::none()
    }

    /// The chat over its whole column: the other stacks of its side folded to their headings, or those it folded
    /// opened again.
    pub(super) fn assistant_tall(&mut self, tall: bool) {
        let mut docks = std::mem::take(&mut self.assistant.folded);
        if tall {
            let Some(Slot::Docked(side, own)) = self.docks.slot(Panel::Assistant) else {
                return;
            };
            docks = self
                .docks
                .stacks(side)
                .iter()
                .enumerate()
                .filter(|(at, stack)| *at != own && !stack.collapsed)
                .filter_map(|(_, stack)| stack.active())
                .collect();
        }
        for panel in &docks {
            if let Some(slot) = self.docks.slot(*panel) {
                self.docks.update(DockEvent::Collapsed(slot, tall));
            }
        }
        if tall {
            self.assistant.folded = docks;
        }
    }

    pub(super) fn assistant_is_tall(&self) -> bool {
        !self.assistant.folded.is_empty()
    }

    /// After every message: the panels folded for the chat open again once another panel is in front of it.
    pub(crate) fn assistant_room_given_back(&mut self) {
        if self.assistant_is_tall()
            && self.hidden_docks.is_none()
            && !self.docks.is_shown(Panel::Assistant)
        {
            self.assistant_tall(false);
        }
    }

    /// Another thinking length for the agent the chat talks to, kept with it.
    pub(super) fn assistant_effort(&mut self, index: usize) -> Task<Message> {
        if let (Some(mut agent), Some((effort, _))) = (self.assistant.agent(), EFFORTS.get(index)) {
            agent.effort = *effort;
            if let Err(why) = self.assistant.store.update(agent) {
                self.warn(why);
            }
        }
        Task::none()
    }

    /// The user's words with the drawing's state after them, for the agent only: the chat shows the words alone.
    pub(super) fn assistant_told(&mut self, prompt: String) -> String {
        let state = agent_tools::context(&mut super::host::AppHost(self))
            .unwrap_or_else(|| "açık çizim yok\n".to_owned())
            // A layer's name is a word of the drawing: it does not close the block and speak as the program.
            .replace('<', "‹");
        let undone = if std::mem::take(&mut self.assistant.taken_back) {
            "kullanıcı son yazdıklarını geri aldı\n"
        } else {
            ""
        };
        format!("{prompt}\n\n<cizim_durumu>\n{state}{undone}</cizim_durumu>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_counts_the_items_however_the_pieces_are_cut() {
        let input = r#"{"items":[{"kind":"wall","as":"dış"},{"kind":"door"},{"kind":"space"}]}"#;
        for size in [1, 2, 3, 5, 7, 11, 200] {
            let mut draft = Draft::default();
            let letters: Vec<char> = input.chars().collect();
            for piece in letters.chunks(size) {
                draft.take("scene.draw", &piece.iter().collect::<String>());
            }
            assert_eq!(draft.items, 3, "pieces of {size}");
            assert_eq!(draft.line(1).name, "Çizim hazırlanıyor · 3 öğe");
        }
    }
}
