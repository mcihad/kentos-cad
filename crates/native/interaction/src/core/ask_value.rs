//! A setting typed by its name (`LTSCALE`, docs/adr/9508 §6): the prompt shows the value it has, a number typed is
//! given to the host ([`ViewChange::Answered`]), Enter alone or Esc leaves it as it is.

use crate::format::Format;
use crate::log::Level;
use crate::points::plain_value;
use crate::prompt::Prompt;
use crate::tool::{Context, Flow, Pointer, Preview, Tool, ViewChange};

pub const ID: &str = "askValue";

/// Waits for the setting's number.
#[derive(Clone, Debug)]
pub struct AskValue {
    name: &'static str,
    /// What the setting is, in the user's words.
    words: &'static str,
    /// The value it has, as the prompt shows it.
    current: String,
    done: bool,
}

impl AskValue {
    pub fn new(name: &'static str, words: &'static str, current: String) -> Self {
        Self {
            name,
            words,
            current,
            done: false,
        }
    }
}

impl Tool for AskValue {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        self.name
    }

    fn prompt(&self) -> Prompt {
        Prompt::new(
            self.name,
            format!("{}: yeni değeri yazın <{}>", self.words, self.current),
        )
    }

    fn point_count(&self) -> usize {
        0
    }

    fn snaps(&self) -> bool {
        false
    }

    fn pointer_move(&mut self, _p: &Pointer, _cx: &mut Context<'_>) {}

    fn pointer_down(&mut self, _p: &Pointer, _cx: &mut Context<'_>) {}

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        let Some((number, metres)) = plain_value(text, cx) else {
            cx.say(
                Level::Warn,
                format!("“{text}” sayı değil; {} için bir sayı yazın.", self.name),
            );
            return true;
        };
        cx.view_changes.push(ViewChange::Answered {
            name: self.name,
            number,
            metres,
        });
        self.done = true;
        true
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }

    fn preview(&self, _format: &Format) -> Preview {
        Preview::default()
    }

    fn finished(&self) -> bool {
        self.done
    }
}
