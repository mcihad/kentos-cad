//! A command's handler as a row (plan/bakim.md BK-32): the feature that runs a command says so in its own file, and
//! the program's list (command_list.rs at the crate's root) names the features. The shell's runner looks the id up
//! and names no command.
//!
//! Two shapes. A [`CommandRow`] is one command by its id. A [`Family`] answers by looking at the id itself (the tools, a
//! module's own commands, the ready basemaps, a window's command): the families are asked in the list's order, the
//! first that answers runs. A command has its row or its family, never both: the programs' test runs every row's id
//! through every family and holds them apart, so the rows need no order.

use std::collections::HashMap;
use std::sync::LazyLock;

use iced::Task;

use crate::app::{App, Message};

/// One command and what runs it. The id is handed back, for the rows that share a handler.
#[derive(Clone, Copy)]
pub struct CommandRow {
    pub id: &'static str,
    pub run: fn(&mut App, &'static str) -> Task<Message>,
}

impl CommandRow {
    pub const fn new(id: &'static str, run: fn(&mut App, &'static str) -> Task<Message>) -> Self {
        Self { id, run }
    }
}

/// Commands answered by a rule: none when the id is not one of the family's.
pub struct Family {
    pub name: &'static str,
    pub run: fn(&mut App, &'static str) -> Option<Task<Message>>,
}

/// A feature's list of ids as rows of one handler: the feature's own dispatcher takes the id.
pub const fn all<const N: usize>(
    ids: &[&'static str],
    run: fn(&mut App, &'static str) -> Task<Message>,
) -> [CommandRow; N] {
    assert!(ids.len() == N, "one row for each id");
    let mut rows = [CommandRow::new("", run); N];
    let mut i = 0;
    while i < N {
        rows[i] = CommandRow::new(ids[i], run);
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
