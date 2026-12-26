//! Sil, writing through the product command `cad.entities.delete` (docs/adr/0029, 9506):
//!
//! - started with a selection (the Delete key after selecting), it deletes
//!   the selection and leaves;
//! - started without one, it picks objects as every modify tool does
//!   ([`crate::modify`]); Enter, Space or a quick right click deletes them
//!   and leaves.
//!
//! The selection becomes the command's explicit input: the
//! persistent ids of the selected objects. Objects on a locked layer stay,
//! with the command's warning; when every one is locked the command refuses
//! and nothing is deleted. One undo step, “Sil”.

use kentos_commands::EntitiesDelete;
use kentos_domain::Slot;
use kentos_geometry_core::geom::affine::Affine;
use kentos_native_application::{ExecutionContext, delete};

use crate::Vec2;
use crate::log::Level;
use crate::modify::{Modify, Stages};
use crate::points;
use crate::prompt::Prompt;
use crate::tool::{Context, Flow};

/// The erase tool's id: its command is `tool.erase`.
pub const ID: &str = "erase";
pub const LABEL: &str = "Sil";

/// Sil's part after the objects are picked: it deletes them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Erase;

impl Erase {
    pub fn tool() -> Modify<Self> {
        Modify::with(Self)
    }

    /// Deletes these objects through `cad.entities.delete`, saying the
    /// command's refusal or warning, then how many went.
    fn erase(ids: &[Slot], cx: &mut Context<'_>) {
        let kept: Vec<Slot> = ids
            .iter()
            .copied()
            .filter(|s| {
                cx.doc
                    .get(*s)
                    .is_some_and(|e| crate::edge::unlocked(e, cx.doc))
            })
            .collect();
        let clip = crate::clipboard::copy_of(&kept, None, cx);
        let uids = ids
            .iter()
            .filter_map(|slot| cx.doc.uid(*slot))
            .map(|uid| uid.to_string())
            .collect();
        let input = EntitiesDelete {
            uids,
            expected_revision: None,
        };
        let result = delete::execute(&mut ExecutionContext::new(cx.doc), input);
        // What the deletion did to others (a hatch whose boundary went no longer follows it) is said after how many
        // went, so the status bar keeps it rather than the count; the command's other warnings stay before it.
        let (result, later) = match result {
            kentos_native_application::CommandResult::Completed { output, warnings } => {
                let (later, first): (Vec<_>, Vec<_>) = warnings
                    .into_iter()
                    .partition(|w| w.code == kentos_commands::codes::HATCH_ASSOCIATION_LOST);
                (
                    kentos_native_application::CommandResult::Completed {
                        output,
                        warnings: first,
                    },
                    later,
                )
            }
            other => (other, Vec::new()),
        };
        let Some(deleted) = points::written(result, cx) else {
            return;
        };
        if let Some(clip) = clip {
            cx.view_changes
                .push(crate::tool::ViewChange::Erased(Box::new(clip)));
        }
        let doc = &*cx.doc;
        cx.selection.retain(|slot| doc.get(slot).is_some());
        cx.selection.set_hover(None);
        cx.say(
            Level::Success,
            format!("{} nesne silindi.", deleted.removed.len()),
        );
        for w in later {
            cx.say(Level::Warn, w.message);
        }
    }
}

impl Stages for Erase {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    /// Acts on the selection at once, and the tool leaves.
    fn begin(&mut self, cx: &mut Context<'_>) -> Flow {
        let ids = cx.selection.ids().to_vec();
        Self::erase(&ids, cx);
        Flow::Exit
    }

    fn anchor(&self) -> Option<Vec2> {
        None
    }

    fn prompt(&self, _n: usize) -> Prompt {
        Prompt::new(LABEL, "")
    }

    fn point(&mut self, _p: Vec2, _cx: &mut Context<'_>) -> Flow {
        Flow::Stay
    }

    fn typed(&mut self, _text: &str, _cx: &mut Context<'_>) -> Option<Flow> {
        None
    }

    fn preview(&self, _hover: Vec2) -> Option<Affine> {
        None
    }
}
