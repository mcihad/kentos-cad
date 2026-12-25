//! An extension's Python run in its own process (docs/adr/8057 §7, §70): what the desktop and
//! the command line share, so that a rule runs the same way wherever it is asked.
//!
//! - [`plan`]: what running a contribution needs ([`Plan`]); how the extension version's process starts in its prepared
//!   environment ([`start_of`]).
//! - [`run_in_pool`]: one run in the version's process (`kentos_python_env::process::Pool`), its answer or why there is
//!   none; [`Note`]: what a run tells its host (the extension's log, the notice and the watchdog are written from it).
//! - [`examples`]: an audit rule's examples run on drawings of their own and checked against what each expects (§75),
//!   and the package's own tests (§87): the desktop's Örnekleri çalıştır, an agent's trial and `kentos kek test` (§74).
//! - [`synthetic`]: those drawings, made of objects given as data.
//!
//! A separate process is not a sandbox (PY-RUN-19, 20): an extension runs with the user's rights; KentOS bounds only
//! what it gives the code from the drawing.

pub mod examples;
mod note;
pub mod plan;
mod run;
mod shape;
pub mod synthetic;

pub use note::Note;
pub use plan::{Library, Plan, Python, start_of};
pub use run::{answered, run_in_pool};

#[cfg(all(test, unix))]
mod tests;
