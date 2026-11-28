//! What the catalog takes from the table of commands (`crate::command_table`, plan/bakim.md BK-21): a descriptor's
//! id, version, hosts and three schemas ([`of`]), and the readers the catalog's tests read every example with (an
//! example's input must parse as its command's input type and its output as its output type, docs/adr/0013). The
//! same pairing was written by hand in each descriptor and twice more in the tests.

use super::{CommandDescriptor, schema};

/// A command's descriptor with what its row says: its id, its version, its hosts and the schemas of its types. The
/// rest (title, summary, effect, examples…) is the descriptor's own to say.
macro_rules! descriptors {
    ($($id:ident($version:expr) $runner:ident: $input:ty => $output:ty $(, $plan:ty)?;)*) => {
        pub(super) fn of(id: &str) -> CommandDescriptor {
            let (version, input, output, plan) = match id {
                $(crate::$id => (
                    $version,
                    schema::<$input>(),
                    schema::<$output>(),
                    descriptors!(@plan $($plan)?),
                ),)*
                other => panic!("{other}: add its row to catalog/types.rs"),
            };
            CommandDescriptor {
                id: id.into(),
                version,
                title: String::new(),
                summary: String::new(),
                aliases: Vec::new(),
                effect: super::CommandEffect::Query,
                hosts: crate::command_table::hosts(id),
                headless: false,
                requires: Vec::new(),
                permissions: Vec::new(),
                undo: super::CommandUndo::None,
                cost: super::CommandCost::Instant,
                input,
                output,
                plan,
                capabilities: None,
                examples: Vec::new(),
            }
        }
    };
    (@plan $plan:ty) => { Some(schema::<$plan>()) };
    (@plan) => { None };
}

crate::command_table::command_table!(descriptors);

/// The two readers the rows make for the tests.
#[cfg(test)]
macro_rules! readers {
    ($($id:ident($version:expr) $runner:ident: $input:ty => $output:ty $(, $plan:ty)?;)*) => {
        /// Whether the example `input` of the command `id` parses as the command's input type; none for a command
        /// without a row.
        pub(super) fn input_parses(id: &str, input: &serde_json::Value) -> Option<serde_json::Result<()>> {
            match id {
                $(crate::$id => Some(serde_json::from_value::<$input>(input.clone()).map(|_| ())),)*
                _ => None,
            }
        }

        /// Whether the example `output` of the command `id` parses as the command's output type.
        pub(super) fn output_parses(id: &str, output: &serde_json::Value) -> Option<serde_json::Result<()>> {
            match id {
                $(crate::$id => Some(serde_json::from_value::<$output>(output.clone()).map(|_| ())),)*
                _ => None,
            }
        }
    };
}

#[cfg(test)]
crate::command_table::command_table!(readers);
