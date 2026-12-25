//! KentOS CAD's desktop (docs/adr/0010, 0017): native Iced with the KentOS UI
//! components, the shared Rust contracts and KentOS's own wgpu drawing area
//! (docs/adr/0019), as a library its program runs (docs/adr/9500).
//!
//! `kentos-cad [dosya]` opens the program; `kentos-cad snapshot çıktı.png [çizim.kcad]` draws the window into an image
//! without opening it, `kentos-cad kullan <iz>` plays a usage scenario and pictures it.

// The test suites' declarations (docs/adr/8054 §7: lib.rs passed 2 000 lines).
include!("test_suites.rs");

// The two layers (plan/bakim.md BK-34): each folder's mod.rs declares its own modules, and each of them is named
// from the crate's root as before (`crate::blocks` is `crate::cad_layer::blocks`). A new file is declared in its
// layer's mod.rs, not here.
#[path = "cad/mod.rs"]
mod cad_layer;
#[path = "shell/mod.rs"]
mod shell_layer;
pub use cad_layer::*;
pub use shell_layer::*;

// What runs a command (plan/bakim.md BK-32): the row and the family as the shell knows them, and the program's list.
mod after_list;
mod command_list;
// The shell's own windows as it knows them (plan/bakim.md BK-30), and the program's list of them.
mod dialog_list;

mod launch;
pub use launch::program_main;
