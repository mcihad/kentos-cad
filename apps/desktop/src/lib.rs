//! KentOS CAD's desktop (docs/adr/0010, 0017): native Iced with the KentOS UI
//! components, the shared Rust contracts and KentOS's own wgpu drawing area
//! (docs/adr/0019), as a library its programs run (docs/adr/0801):
//!
//! - `kentos-cad [--modul <id>] [dosya]`, every module at once: a drawing's
//!   ribbon follows its type and CAD work; `--modul mimari|harita|cbs` makes it
//!   that module's program. `kentos-cad snapshot çıktı.png [çizim.kcad]` draws
//!   the window into an image without opening it, `kentos-cad kullan <iz>`
//!   plays a usage scenario and pictures it ([`all_in_one`]);
//! - `kentos-mimari`, `kentos-harita`, `kentos-gis [dosya]`: one module's own
//!   program, the same library fixed to it ([`module_program`]).

// The test suites' declarations (docs/adr/8054 §7: lib.rs passed 2 000 lines).
include!("test_suites.rs");

// The three layers (plan/bakim.md BK-34): each folder's mod.rs declares its own modules, and each of them is named
// from the crate's root as before (`crate::blocks` is `crate::cad_layer::blocks`). A new file is declared in its
// layer's mod.rs, not here.
#[path = "cad/mod.rs"]
mod cad_layer;
#[path = "gis/mod.rs"]
mod gis_layer;
#[path = "shell/mod.rs"]
mod shell_layer;
pub use cad_layer::*;
pub use gis_layer::*;
pub use shell_layer::*;

// What runs a command (plan/bakim.md BK-32): the row and the family as the shell knows them, and the program's list.
mod after_list;
mod command_list;
// The shell's own windows as it knows them (plan/bakim.md BK-30), and the program's list of them.
mod dialog_list;

mod launch;
pub use launch::{all_in_one, module_program, program_main};
