//! The product commands by name (docs/adr/0013, 0253 §4): each command's
//! input read as its own type, run by its handler, its `CommandResult`
//! written back as the catalog's JSON. The protocol (`call.rs`), the change
//! set (`changeset.rs`), the headless host, Python and MCP reach a command
//! through here, so they all run the same handler the tools run.

use crate::{DESKTOP_COMMANDS, ExecutionContext};
use kentos_commands::{CallOp, codes};
use serde_json::Value;

/// Why a command was not run: not a refusal of the command (that is its
/// `CommandResult`), but a command this host does not run or input that is
/// not its type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unrun {
    /// `unknown_command`, `invalid_input`.
    pub code: &'static str,
    pub message: String,
}

/// The version of `command` this host runs; none for a command it does not run.
pub fn version_of(command: &str) -> Option<u32> {
    DESKTOP_COMMANDS
        .iter()
        .find(|(name, _)| *name == command)
        .map(|(_, v)| *v)
}

fn unknown(command: &str) -> Unrun {
    Unrun {
        code: codes::UNKNOWN_COMMAND,
        message: format!("“{command}” bu çizimde çalışan bir komut değil."),
    }
}

fn unreadable(command: &str, e: &serde_json::Error) -> Unrun {
    Unrun {
        code: codes::INVALID_INPUT,
        message: format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın."),
    }
}

// Drawing style records stay permissive for legacy KCAD files. A direct
// standards command must enforce the package's stricter resource contract
// before serde drops unrecognized fields during typed deserialization.
fn check_standard_resource_input(command: &str, input: &Value) -> Result<(), Unrun> {
    if command == kentos_commands::CAD_STANDARDS_CHECK
        && let Some(resources) = input.get("resources").filter(|value| !value.is_null())
    {
        kentos_commands::check_resource_fields(resources).map_err(|message| Unrun {
            code: codes::INVALID_INPUT,
            message: format!("{command} girdisi okunamadı: {message}"),
        })?;
    }
    Ok(())
}

fn unwritable(command: &str, e: &serde_json::Error) -> Unrun {
    Unrun {
        code: codes::INVALID_INPUT,
        message: format!("{command} sonucu JSON'a yazılamadı: {e}"),
    }
}

/// The part of the product a command belongs to (docs/adr/8054 §9, §11): the core, or the architecture's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Discipline {
    Core,
    Arch,
}

/// The discipline whose part of the registry answers `command`, whether this build runs it or not; none for a
/// command the registry does not know. The program offers both to an
/// agent (docs/adr/8056 §1).
pub fn discipline_of(command: &str) -> Option<Discipline> {
    // An arm answers `Ok(true)`, or that this build leaves it out; `Ok(false)` is no arm of that part.
    macro_rules! held {
        ($module:ident, $input:ty) => {
            Ok::<bool, Unrun>(true)
        };
    }
    let has = |answer: Result<bool, Unrun>| !matches!(answer, Ok(false));
    if has(crate::arch_commands!(command, held, Ok(false))) {
        Some(Discipline::Arch)
    } else if has(crate::core_commands!(command, held, Ok(false))) {
        Some(Discipline::Core)
    } else {
        None
    }
}

/// `input` read as `command`'s input and written back: its defaults filled
/// in, its fields in the type's form (what the journal keeps and a
/// request's fingerprint is made of).
pub fn normalize(command: &str, input: Value) -> Result<Value, Unrun> {
    check_standard_resource_input(command, &input)?;
    macro_rules! normal {
        ($module:ident, $input:ty) => {{
            let typed: $input =
                serde_json::from_value(input).map_err(|e| unreadable(command, &e))?;
            serde_json::to_value(&typed).map_err(|e| unwritable(command, &e))
        }};
    }
    crate::by_command!(command, normal, Err(unknown(command)))
}

/// Runs `op` of `command` with `input` in `cx`: the command's whole answer
/// as the catalog writes it (`status`-tagged).
pub fn run(
    cx: &mut ExecutionContext<'_>,
    command: &str,
    op: CallOp,
    input: Value,
) -> Result<Value, Unrun> {
    check_standard_resource_input(command, &input)?;
    macro_rules! go {
        ($module:ident, $input:ty) => {{
            let typed: $input =
                serde_json::from_value(input).map_err(|e| unreadable(command, &e))?;
            match op {
                CallOp::Validate => serde_json::to_value($module::validate(cx, &typed)),
                CallOp::Plan => serde_json::to_value($module::plan(cx, &typed)),
                CallOp::Execute => serde_json::to_value($module::execute(cx, typed)),
            }
            .map_err(|e| unwritable(command, &e))
        }};
    }
    crate::by_command!(command, go, Err(unknown(command)))
}
