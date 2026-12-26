//! Metni düzenle and Benzerini ekle (docs/adr/9508): one object clicked, or the one selected, given to the host, which
//! opens its words or starts its drawing tool with its layer and look ([`ViewChange::EditWords`],
//! [`ViewChange::AddLike`]).

use kentos_commands::Entity;
use kentos_domain::Slot;

use crate::format::Format;
use crate::log::Level;
use crate::prompt::Prompt;
use crate::tool::{Context, Cursor, Flow, Pointer, Preview, Tool, ViewChange};

/// Metni düzenle's id: its command is `tool.textEdit`.
pub const TEXT_EDIT_ID: &str = "textEdit";
/// Benzerini ekle's id: its command is `tool.addSelected`.
pub const ADD_SELECTED_ID: &str = "addSelected";

/// Waits for the object.
#[derive(Clone, Copy, Debug)]
pub struct PickForHost {
    words: bool,
}

impl PickForHost {
    pub fn words() -> Self {
        Self { words: true }
    }

    pub fn like() -> Self {
        Self { words: false }
    }

    /// Gives `slot` to the host; false, said, when it has nothing to edit.
    fn give(&self, slot: Slot, cx: &mut Context<'_>) -> bool {
        let has_words = matches!(
            cx.doc.get(slot),
            Some(Entity::Text(_) | Entity::Dimension(_) | Entity::Leader(_) | Entity::Table(_))
        );
        if self.words && !has_words {
            cx.say(
                Level::Warn,
                "Bu nesnenin düzenlenecek yazısı yok; yazı, ölçü, kılavuz ya da tablo seçin.",
            );
            return false;
        }
        cx.selection.set_hover(None);
        cx.view_changes.push(if self.words {
            ViewChange::EditWords(slot)
        } else {
            ViewChange::AddLike(slot)
        });
        true
    }
}

impl Tool for PickForHost {
    fn cursor(&self) -> Cursor {
        Cursor::Pick
    }

    fn id(&self) -> &'static str {
        if self.words {
            TEXT_EDIT_ID
        } else {
            ADD_SELECTED_ID
        }
    }

    fn label(&self) -> &'static str {
        if self.words {
            "Metni düzenle"
        } else {
            "Benzerini ekle"
        }
    }

    fn prompt(&self) -> Prompt {
        Prompt::new(
            self.label(),
            if self.words {
                "düzenlenecek yazıya tıklayın"
            } else {
                "benzeri çizilecek nesneye tıklayın"
            },
        )
    }

    fn point_count(&self) -> usize {
        0
    }

    /// With one object selected: that one.
    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        if let [slot] = *cx.selection.ids()
            && self.give(slot, cx)
        {
            return Flow::Exit;
        }
        Flow::Stay
    }

    fn snaps(&self) -> bool {
        false
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        let hit = cx.spatial.pick(p.raw, cx.pick_tolerance());
        cx.selection.set_hover(hit);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if let Some(hit) = cx.spatial.pick(p.raw, cx.pick_tolerance()) {
            self.give(hit, cx);
        }
    }

    fn input(&mut self, _text: &str, _cx: &mut Context<'_>) -> bool {
        false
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
}
