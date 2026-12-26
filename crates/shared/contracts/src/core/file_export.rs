//! The commands that write files (docs/adr/0253 §10): the drawing as DXF
//! and the sheet book as PDF. They write no document, so they are no undo
//! step, and undo does not take a file back. A file is written whole or not
//! at all: under a temporary name, made durable, read back and compared,
//! then put in place in one rename; an old file goes only once the new one
//! is whole. The headless host runs them (`kentos_headless`): they need the
//! file formats and the sheet core, which the document's commands do not.

use serde::{Deserialize, Serialize};

/// The drawing as a DXF file of the 2007 format (AC1021).
pub const FILE_EXPORT_DXF: &str = "file.export.dxf";
pub const FILE_EXPORT_DXF_VERSION: u32 = 1;
/// The project's sheet book as a PDF.
pub const FILE_EXPORT_PDF: &str = "file.export.pdf";
pub const FILE_EXPORT_PDF_VERSION: u32 = 1;

/// A block, or objects, as a drawing file of its own (docs/adr/0316 §3).
pub const FILE_EXPORT_BLOCK: &str = "file.export.block";
pub const FILE_EXPORT_TABLE: &str = "file.export.table";
pub const FILE_EXPORT_TABLE_VERSION: u32 = 1;
pub const FILE_EXPORT_BLOCK_VERSION: u32 = 1;

/// Input of `file.export.block` v1 (docs/adr/0316 §3): a block's objects, or the objects named by their
/// persistent ids, as a new DWG or DXF drawing with the layers, blocks, styles, library items and settings they use;
/// `base` (a block's own base point by default) goes to the drawing's origin. Refusals, in order:
/// `invalid_file_path`, `file_exists`, `no_block` (neither `block` nor `uids`), `unknown_block`, `invalid_uid`,
/// `entity_not_found`, `nothing_to_export` (a block without objects), `not_finite` (`base`), `file_unwritable`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ExportBlock {
    /// The file to write, an absolute path (`.dwg` or `.dxf`).
    pub path: String,
    /// The block, by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<crate::identity::BlockId>,
    /// Or the objects, by persistent id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uids: Option<Vec<String>>,
    /// The point that goes to the drawing's origin; a block's base point by default, none for objects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub base: Option<crate::entity::Vec2>,
    /// Write over a file that is there.
    #[serde(default)]
    pub overwrite: bool,
}

/// What `file.export.block` wrote, or with `plan` would write.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct BlockFileExported {
    pub path: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "bytes")))]
    pub bytes: u64,
    /// SHA-256 of the bytes, 64 hex digits.
    pub sha256: String,
    /// The drawing's objects, and the blocks it carries.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub objects: u32,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub blocks: u32,
    /// Whether a file was there (and is written over).
    pub replaced: bool,
}

/// Input of `file.export.dxf` v1. Refusals (`CommandError.code`), in order:
/// `invalid_file_path` (empty, relative, a directory, no directory to go
/// into), `file_exists` (there is a file and `overwrite` is not set),
/// `layer_not_found` (a layer named the drawing does not have, at
/// `layers[i]`), `source_overwrite` (the file there is a CAD drawing KentOS did not write and `replaceSource` is not
/// set, docs/adr/1061 §5), `nothing_to_export` (no object to write), `file_unwritable`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ExportDxf {
    /// Permit explicitly reported polyline approximation or loss. False rejects
    /// a conversion that cannot preserve bulges, widths or vertex elevations.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_polyline_loss: bool,
    /// The file to write, an absolute path.
    pub path: String,
    /// The layers whose objects to write (ids); every object when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<Vec<String>>,
    /// Write over a file that is there.
    #[serde(default)]
    pub overwrite: bool,
    /// Write over a CAD drawing KentOS did not write (docs/adr/1061 §5): with `overwrite` too. Without it such a file
    /// (a DXF or a DWG without KentOS's APPID) is refused, `source_overwrite`: an export never replaces the drawing
    /// it was opened from unasked.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub replace_source: bool,
    /// How tables, dimensions and leaders are written (docs/adr/0327 §6); absent: native entities with KentOS's data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotations: Option<crate::DxfAnnotations>,
}

/// What `file.export.dxf` wrote, or with `plan` would write.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DxfExported {
    pub path: String,
    /// The file's bytes: written, or the size the plan would write.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "bytes")))]
    pub bytes: u64,
    /// SHA-256 of the bytes, 64 hex digits.
    pub sha256: String,
    /// The objects written and the layers they are on.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub objects: u32,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub layers: u32,
    /// Whether a file was there (and is written over).
    pub replaced: bool,
    /// The writer's report: what each kind became, what changed on the way.
    pub report: serde_json::Value,
}

/// Input of `file.export.pdf` v1. Refusals: `invalid_file_path`,
/// `file_exists`, `no_sheets` (the project has no sheet), `unknown_sheet`
/// (at `sheets[i]`), `book_unreadable`, `pdf_unwritable`, `file_unwritable`; with `model`, `ambiguous_source` (sheets
/// too), `nothing_to_export`, `invalid_extent`, `unknown_paper`, `out_of_range` and `invalid_scale`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ExportPdf {
    /// The file to write, an absolute path.
    pub path: String,
    /// The source drawing's absolute path for resolving linked image files. Hosts supply the open file when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drawing: Option<String>,
    /// The sheets to print, by id, a page each; every sheet in the book's order when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheets: Option<Vec<String>>,
    /// The drawing itself on one page instead of sheets (Yazdır from the model, docs/adr/9508); not with `sheets`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelPlot>,
    /// Write over a file that is there.
    #[serde(default)]
    pub overwrite: bool,
}

/// The drawing printed on one page without a sheet: what of it, on which paper, at which scale. The part shown stands
/// in the middle of the page's printable area.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ModelPlot {
    /// The part printed; nothing outside it is drawn. Absent: every object of the shown, printed layers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<PlotWindow>,
    /// The paper by its name in the paper table (`a4`, `a3`, `b1` …); A4 when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paper: Option<String>,
    /// The paper on its side. Absent: the way the part comes out larger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landscape: Option<bool>,
    /// The scale's denominator (100 is 1/100). Absent: as large as fits the paper.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "scale")))]
    pub scale: Option<f64>,
    /// The margin on every side; 10 mm when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub margin: Option<f64>,
    /// Every colour printed black.
    #[serde(default)]
    pub monochrome: bool,
}

/// A rectangle of the drawing by two opposite corners, in either order.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlotWindow {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub a: crate::Vec2,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub b: crate::Vec2,
}

/// How a drawing printed without a sheet came out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ModelPlotted {
    pub paper: String,
    pub landscape: bool,
    /// The scale's denominator used.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "scale")))]
    pub scale: f64,
    /// Whether the whole part is on the paper at this scale.
    pub fits: bool,
}

/// What `file.export.pdf` wrote, or with `plan` would write.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct PdfExported {
    pub path: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "bytes")))]
    pub bytes: u64,
    pub sha256: String,
    /// The sheets printed, by id, in page order; empty for the drawing printed without one.
    pub sheets: Vec<String>,
    /// The page of a drawing printed without a sheet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelPlotted>,
    pub replaced: bool,
    /// The sheet core's findings (preflight).
    pub findings: serde_json::Value,
    /// Rasterization choices and resolution limits, said in words.
    pub notes: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_inputs_read_with_their_defaults() {
        let dxf: ExportDxf =
            serde_json::from_value(json!({ "path": "/tmp/a.dxf" })).expect("reads");
        assert!(!dxf.overwrite);
        assert!(dxf.layers.is_none());
        let pdf: ExportPdf = serde_json::from_value(
            json!({ "path": "/tmp/a.pdf", "sheets": ["s1"], "overwrite": true }),
        )
        .expect("reads");
        assert!(pdf.overwrite);
        assert_eq!(pdf.sheets.as_deref(), Some(&["s1".to_owned()][..]));
    }
}

/// How `file.export.table` writes a schedule's worked-out numbers (docs/adr/0733 §7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum TableNumbers {
    /// As the table shows them, with the project's decimals.
    #[default]
    Shown,
    /// Read again from the drawing and rounded to 15 significant digits (what a spreadsheet keeps).
    Exact,
}

/// Input of `file.export.table` v1 (docs/adr/0733 §7): a table's cells (a schedule's, a block schedule's, a file's or
/// one written by hand) as CSV, XLSX or ODS. Refusals, in order: `invalid_file_path`, `file_exists`, `invalid_uid`,
/// `entity_not_found`, `not_a_table`, `file_unwritable`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExportTable {
    /// An absolute path ending `.csv`, `.xlsx` or `.ods`; its ending gives the format.
    pub path: String,
    /// The table, by its persistent id.
    pub uid: String,
    /// A schedule's headings, subtotals and total too (its data rows always); absent: true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<bool>,
    #[serde(default)]
    pub numbers: TableNumbers,
    /// Write over the file when it is there.
    #[serde(default)]
    pub overwrite: bool,
}

/// What `file.export.table` wrote (or with `plan` would write).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct TableExported {
    pub path: String,
    /// Rows written after the first (the columns' names).
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub rows: u32,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub columns: u32,
    pub numbers: TableNumbers,
    /// What the writer says of the numbers (written as text past 15 significant digits, rounded as shown …).
    pub notes: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "bytes")))]
    pub bytes: u64,
}
