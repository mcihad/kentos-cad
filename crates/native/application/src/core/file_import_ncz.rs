//! `file.import.ncz` v1 (docs/adr/0138; plan/bakim.md BK-101): an NCZ drawing taken in by the same unit, routing,
//! undo and journal rules as a DXF ([`file_import`]); the options an NCZ does not have are refused there.
use crate::{
    ExecutionContext,
    file_import::{self, CadFormat},
};
use kentos_commands::{CommandResult, DxfImported, ImportDxf};

pub fn validate(cx: &ExecutionContext<'_>, input: &ImportDxf) -> CommandResult<()> {
    file_import::validate_format(cx, input, CadFormat::Ncz)
}
pub fn plan(cx: &ExecutionContext<'_>, input: &ImportDxf) -> CommandResult<DxfImported> {
    file_import::plan_format(cx, input, CadFormat::Ncz)
}
pub fn execute(cx: &mut ExecutionContext<'_>, input: ImportDxf) -> CommandResult<DxfImported> {
    file_import::execute_format(cx, input, CadFormat::Ncz)
}
