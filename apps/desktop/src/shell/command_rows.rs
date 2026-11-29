//! A command's handler as a row (plan/bakim.md BK-32): the feature that runs a command says so in its own file, and
//! the program's list (command_list.rs at the crate's root) names the features. The shell's runner looks the id up
//! and names no command.
//!
//! Two shapes. A [`CommandRow`] is one command by its id. A [`Family`] answers by looking at the id itself (the tools, a
//! module's own commands, the ready basemaps, a window's command): the families are asked in the list's order, the
//! first that answers runs. A command has its row or its family, never both: the programs' test runs every row's id
//! through every family and holds them apart, so the rows need no order.
//!
//! A row and a family say the command's state too, beside what runs it: whether it can run now (`enabled`), whether
//! it shows as on (`checked`), and why it is off when it has words for it (`why`).

use std::collections::HashMap;
use std::sync::LazyLock;

use iced::Task;

use crate::app::{App, Message};

/// A yes or no a row may say of its command.
#[derive(Clone, Copy)]
pub enum Says {
    /// It has nothing to say: a command that is not a toggle, one that can always run.
    Nothing,
    /// The row's own command.
    Is(fn(&App, &str) -> bool),
    /// A handler shared by a feature's list: none for the ids it has nothing to say of.
    Asks(fn(&App, &str) -> Option<bool>),
}

impl Says {
    pub fn of(self, app: &App, id: &str) -> Option<bool> {
        match self {
            Self::Nothing => None,
            Self::Is(is) => Some(is(app, id)),
            Self::Asks(asks) => asks(app, id),
        }
    }
}

/// One command and what runs it. The id is handed back, for the rows that share a handler.
#[derive(Clone, Copy)]
pub struct CommandRow {
    pub id: &'static str,
    pub run: fn(&mut App, &'static str) -> Task<Message>,
    /// Whether it can run now; nothing said: it can, but for the rules of every command.
    pub enabled: Says,
    /// Whether it shows as on; nothing said: it is not a toggle.
    pub checked: Says,
    /// Why it is off, when it has words for it.
    pub why: Option<fn(&App, &str) -> Option<String>>,
}

impl CommandRow {
    pub const fn new(id: &'static str, run: fn(&mut App, &'static str) -> Task<Message>) -> Self {
        Self {
            id,
            run,
            enabled: Says::Nothing,
            checked: Says::Nothing,
            why: None,
        }
    }

    pub const fn enabled(mut self, is: fn(&App, &str) -> bool) -> Self {
        self.enabled = Says::Is(is);
        self
    }

    pub const fn checked(mut self, is: fn(&App, &str) -> bool) -> Self {
        self.checked = Says::Is(is);
        self
    }

    pub const fn why(mut self, why: fn(&App, &str) -> Option<String>) -> Self {
        self.why = Some(why);
        self
    }
}

/// Commands answered by a rule: none when the id is not one of the family's. Its state is asked the same way.
pub struct Family {
    pub name: &'static str,
    pub run: fn(&mut App, &'static str) -> Option<Task<Message>>,
    pub enabled: Option<fn(&App, &str) -> Option<bool>>,
    pub checked: Option<fn(&App, &str) -> Option<bool>>,
    pub why: Option<fn(&App, &str) -> Option<String>>,
}

impl Family {
    pub const fn new(
        name: &'static str,
        run: fn(&mut App, &'static str) -> Option<Task<Message>>,
    ) -> Self {
        Self {
            name,
            run,
            enabled: None,
            checked: None,
            why: None,
        }
    }

    pub const fn enabled(mut self, asks: fn(&App, &str) -> Option<bool>) -> Self {
        self.enabled = Some(asks);
        self
    }

    pub const fn checked(mut self, asks: fn(&App, &str) -> Option<bool>) -> Self {
        self.checked = Some(asks);
        self
    }

    pub const fn why(mut self, why: fn(&App, &str) -> Option<String>) -> Self {
        self.why = Some(why);
        self
    }
}

/// What a feature's list says of its commands' state, one handler for the list.
#[derive(Clone, Copy)]
pub struct ListSays {
    pub enabled: Says,
    pub checked: Says,
    pub why: Option<fn(&App, &str) -> Option<String>>,
}

impl ListSays {
    pub const NOTHING: Self = Self {
        enabled: Says::Nothing,
        checked: Says::Nothing,
        why: None,
    };
}

/// A feature's list of ids as rows of one handler: the feature's own dispatcher takes the id.
pub const fn all<const N: usize>(
    ids: &[&'static str],
    run: fn(&mut App, &'static str) -> Task<Message>,
) -> [CommandRow; N] {
    all_saying(ids, run, ListSays::NOTHING)
}

/// [`all`], with what the list says of its commands' state.
pub const fn all_saying<const N: usize>(
    ids: &[&'static str],
    run: fn(&mut App, &'static str) -> Task<Message>,
    says: ListSays,
) -> [CommandRow; N] {
    assert!(ids.len() == N, "one row for each id");
    let mut rows = [CommandRow::new("", run); N];
    let mut i = 0;
    while i < N {
        rows[i] = CommandRow {
            id: ids[i],
            run,
            enabled: says.enabled,
            checked: says.checked,
            why: says.why,
        };
        i += 1;
    }
    rows
}

/// A row written out: `command_row!("id", |app, id| …)`; the id may be a constant's name. What the handler comes to
/// is a task or nothing more.
macro_rules! command_row {
    ($id:expr, |$app:ident, $command:pat_param| $body:expr) => {
        $crate::command_rows::CommandRow::new(
            $id,
            |$app: &mut $crate::app::App,
             $command: &'static str|
             -> ::iced::Task<$crate::app::Message> {
                $crate::after::Followed::into_task($body)
            },
        )
    };
}
pub(crate) use command_row;

static INDEX: LazyLock<HashMap<&'static str, &'static CommandRow>> = LazyLock::new(|| {
    crate::command_list::ROWS
        .iter()
        .flat_map(|rows| rows.iter())
        .map(|row| (row.id, row))
        .collect()
});

/// The row of a command; none when a family answers it, or nothing does.
pub fn row(id: &str) -> Option<&'static CommandRow> {
    INDEX.get(id).copied()
}

/// Every row of the program, feature after feature.
pub fn listed() -> impl Iterator<Item = &'static CommandRow> {
    crate::command_list::ROWS
        .iter()
        .flat_map(|rows| rows.iter())
}

/// The families, in the order they are asked.
pub fn families() -> &'static [Family] {
    crate::command_list::FAMILIES
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A command has one row, and it is a command of the catalog.
    #[test]
    fn every_row_is_one_command_of_the_catalog() {
        let mut seen = std::collections::BTreeSet::new();
        for row in listed() {
            assert!(seen.insert(row.id), "{} has two rows", row.id);
            assert!(
                crate::catalog::catalog().get(row.id).is_some(),
                "{} is not a command of the catalog",
                row.id
            );
        }
        assert_eq!(INDEX.len(), seen.len());
    }

    /// A family's name is its own.
    #[test]
    fn every_family_is_named_once() {
        let mut seen = std::collections::BTreeSet::new();
        for family in families() {
            assert!(
                seen.insert(family.name),
                "{} is twice in the list",
                family.name
            );
        }
    }
}
