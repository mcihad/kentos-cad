//! The commands that act at once on whole objects (docs/adr/9508): Grupla and Grubu çöz. With objects selected they act
//! and leave; without, the objects are picked first (click, window) and Enter acts. Each writes through its product
//! command, whose words are the tool's.

use kentos_commands::{GroupsAction, GroupsEdit, groups::unnamed_group};
use kentos_native_application::{ExecutionContext, groups_edit};

use crate::Vec2;
use crate::log::Level;
use crate::modify::{Modify, Stages};
use crate::points;
use crate::prompt::Prompt;
use crate::tool::{Context, Flow};

/// Grupla's id: its command is `tool.group`.
pub const GROUP_ID: &str = "group";
/// Grubu çöz's id: its command is `tool.ungroup`.
pub const UNGROUP_ID: &str = "ungroup";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Group,
    Ungroup,
}

/// One of the commands.
#[derive(Clone, Debug)]
pub struct SelectionCommand {
    act: Act,
}

impl SelectionCommand {
    pub fn group() -> Modify<Self> {
        Modify::with(Self { act: Act::Group })
    }

    pub fn ungroup() -> Modify<Self> {
        Modify::with(Self { act: Act::Ungroup })
    }

    fn uids(cx: &Context<'_>) -> Vec<String> {
        cx.selection
            .ids()
            .iter()
            .filter_map(|slot| cx.doc.uid(*slot))
            .map(|uid| uid.to_string())
            .collect()
    }

    fn groups(action: GroupsAction, cx: &mut Context<'_>) -> Option<Vec<String>> {
        let input = GroupsEdit {
            action,
            expected_revision: None,
        };
        let result = groups_edit::execute(&mut ExecutionContext::new(cx.doc), input);
        points::written(result, cx).map(|done| done.changed)
    }
}

impl Stages for SelectionCommand {
    fn id(&self) -> &'static str {
        match self.act {
            Act::Group => GROUP_ID,
            Act::Ungroup => UNGROUP_ID,
        }
    }

    fn label(&self) -> &'static str {
        match self.act {
            Act::Group => "Grupla",
            Act::Ungroup => "Grubu çöz",
        }
    }

    fn begin(&mut self, cx: &mut Context<'_>) -> Flow {
        let uids = Self::uids(cx);
        let n = uids.len();
        match self.act {
            Act::Group => {
                let action = GroupsAction::Create {
                    uids,
                    name: None,
                    description: None,
                };
                if Self::groups(action, cx).is_some() {
                    cx.say(
                        Level::Success,
                        format!("{n} nesne gruplandı: birine tıklanınca hepsi seçilir."),
                    );
                }
            }
            Act::Ungroup => {
                let action = GroupsAction::Dissolve {
                    groups: Vec::new(),
                    uids,
                };
                if let Some(gone) = Self::groups(action, cx) {
                    let named: Vec<&str> = gone
                        .iter()
                        .filter(|g| !unnamed_group(g))
                        .map(String::as_str)
                        .collect();
                    let names = if named.is_empty() {
                        String::new()
                    } else {
                        format!(" ({})", named.join(", "))
                    };
                    cx.say(
                        Level::Success,
                        format!("{} grup çözüldü{names}; nesneleri yerinde.", gone.len()),
                    );
                }
            }
        }
        Flow::Exit
    }

    fn anchor(&self) -> Option<Vec2> {
        None
    }

    fn prompt(&self, _n: usize) -> Prompt {
        Prompt::new(self.label(), "")
    }

    fn point(&mut self, _p: Vec2, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn typed(&mut self, _text: &str, _cx: &mut Context<'_>) -> Option<Flow> {
        None
    }

    fn preview(&self, _hover: Vec2) -> Option<kentos_geometry_core::geom::affine::Affine> {
        None
    }
}
