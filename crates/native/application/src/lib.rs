//! KentOS native application: the desktop's product commands (docs/adr/0013,
//! 0022; TODOS.md CMD-04..07, §2.1 `native/application`), and later the
//! server's local ones.
//!
//! A product command is a typed, versioned operation from the catalog
//! (`kentos_commands::catalog`). This crate runs the ones marked `desktop`
//! over the native document ([`kentos_domain::Document`]). Its contract is
//! shared data:
//!
//! - the contract types (input, output, plan, [`CommandResult`]);
//! - the cases in `fixtures/commands/v1`, which this crate's tests run
//!   (`tests/all/fixtures/`).
//!
//! Every command has the same flow (CMD-04): `validate` and `plan` write
//! nothing (not the document, its revision, dirty flag or history); `execute`
//! checks again, refuses with `conflict` when the input's expected revision is
//! not the document's, and writes one undo step through the document's own
//! edits. The answer is always a [`CommandResult`] (CMD-05). Whatever the
//! interface knows implicitly (the active layer, the current colour) is in the
//! input (CMD-07); a command never reads interface state.
//!
//! Every `execute` runs through [`call::recorded`] (docs/adr/0253): one step
//! of the document, all or nothing (the parts outside the undo history too),
//! its integrity kept and a journal row left. [`call::call`] is the protocol
//! the headless host, Python, MCP and agents call by (expectations, request
//! ids, plans, summaries); [`registry`] finds a command by name; [`jobs`]
//! runs one on a reading copy.
//!
//! Pure Rust, native only: no UI, GPU, database, runtime or network
//! (scripts/arch/deps.mjs).
#![forbid(unsafe_code)]
// User input must never crash a command.
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

// The two folders: each one's mod.rs declares its own modules, and each of them is named from
// the crate's root as before (`crate::registry` is `crate::core_layer::registry`). A new file is declared in its
// folder's mod.rs, not here.
#[path = "arch/mod.rs"]
mod arch_layer;
#[path = "core/mod.rs"]
mod core_layer;
pub use arch_layer::*;
pub use core_layer::*;

// The read-only viewer core's modules, under their old paths (docs/adr/8054 §8).
pub use kentos_scene_query::{blocks, geometry, geometry_store, shx_text, viewport_scope};

pub use audit_cmd::drawing_audit;
pub use break_join::{entities_break, entities_join};
pub use cleanup_cmd::entities_cleanup;
pub use clipboard_cmd::{entities_copy, entities_paste};
pub use curves_edit_cmd::curves_edit;
pub use dimension_create::dimensions_create;
pub use dimension_interior::dimensions_interior;
pub use dimension_sets::{
    create as dimension_sets_create, edit as dimension_sets_edit, query as dimension_sets_query,
};
pub use edge_commands::{entities_chamfer, entities_extend, entities_fillet, entities_trim};
pub use explode::entities_explode;
pub use extract::{run as extract_run, table as extract_table};
pub use lengthen::entities_lengthen;
pub use match_props::entities_match;
pub use region::{entities_boundary, entities_hatch};
pub use reverse::entities_reverse;
/// `cad.rectangle.create` as the registry runs it ([`shapes`]).
pub mod rectangle_create {
    pub use crate::shapes::{
        execute_rectangle as execute, plan_rectangle as plan, validate_rectangle as validate,
    };
}
/// `cad.polygon.regular` as the registry runs it ([`shapes`]).
pub mod polygon_regular {
    pub use crate::shapes::{
        execute_regular as execute, plan_regular as plan, validate_regular as validate,
    };
}
/// `cad.sector.create` as the registry runs it ([`shapes`]).
pub mod sector_create {
    pub use crate::shapes::{
        execute_sector as execute, plan_sector as plan, validate_sector as validate,
    };
}
/// `cad.revcloud.create` as the registry runs it ([`shapes`]).
pub mod revcloud_create {
    pub use crate::shapes::{
        execute_revcloud as execute, plan_revcloud as plan, validate_revcloud as validate,
    };
}
pub use door_audit::fixture_front;
pub use kentos_scene_query::ceiling_plan;
// The project's system as an IFC file says it.
pub mod ifc_system;
pub use arch_elements::{
    beams_create, columns_create, grids_create, masses_create, railings_create, ramps_create,
    roofs_create, stairs_create,
};
pub use casework_edit::query as casework_query;
pub use column_distances::distances as columns_distances;
pub use opening_distances::distances as openings_distances;
pub use schedules::{create as schedules_create, edit as schedules_edit, query as schedules_query};
pub use tags::{check_tags as tags_check, create as tags_create, edit as tags_edit};
pub use viewmarks::{
    create as viewmarks_create, edit as viewmarks_edit, references as viewmarks_references,
};
pub use wall_distances::distances as walls_distances;
pub use xrefs::{edit as xrefs_edit, list as xrefs_list};

pub use context::ExecutionContext;
pub use kentos_commands::{CommandError, CommandResult, CommandWarning};

/// What a command's answer says: its refusal, or its warnings.
pub fn said_of<T>(result: CommandResult<T>) -> Vec<String> {
    match result {
        CommandResult::Completed { warnings, .. } => {
            warnings.into_iter().map(|w| w.message).collect()
        }
        CommandResult::Failed { error }
        | CommandResult::Conflict { error }
        | CommandResult::NeedsInput { error } => vec![error.message],
        CommandResult::Queued { .. } | CommandResult::Cancelled => Vec::new(),
    }
}

pub use kentos_commands::DESKTOP_COMMANDS;
