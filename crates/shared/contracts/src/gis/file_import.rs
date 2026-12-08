//! The commands that read files into the drawing (docs/adr/0257 §3): a DXF
//! taken in as the desktop's DXF içe aktar takes it, its unit decided by one
//! rule (§1), its layers going to the drawing's layers of the same name or to
//! new ones, its blocks and styles with them, as one undo step named after
//! the file. The desktop's window, the headless host, Python and MCP run the
//! same handler (`kentos_native_application::file_import`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::formats::{FileUnit, UnitDecision};

/// A DXF file into the drawing.
pub const FILE_IMPORT_DXF: &str = "file.import.dxf";
pub const FILE_IMPORT_DXF_VERSION: u32 = 1;

/// Input of `file.import.dxf` v1. Refusals (`CommandError.code`), in order:
/// `invalid_scale` (invalid or conflicting reference), `invalid_file_path`
/// (empty, relative, a directory), `invalid_revision`,
/// `revision_conflict`, `file_not_found`, `import_unreadable` (not a DXF, or
/// broken), `layer_not_found` and `not_a_layer` (a target of `layers`, at
/// `layers.<name>`), `layer_locked` (a target the objects cannot go onto),
/// `nothing_to_import` (no object left to take). Warnings: `unit_assumed`,
/// `block_units_differ`, `import_losses`.
/// A move's Zs (docs/adr/9407 decision 32): `vertical_datum` (at `z`) asks when it would change their vertical datum;
/// `heights_unknown`, `geoid_required`, `geoid_missing`, `vertical_unsupported` and `invalid_heights` refuse an answer
/// that cannot be followed; `z_dropped` warns of Zs dropped.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ImportDxf {
    /// Calibrate a raw source distance to a real length in metres. Mutually exclusive with fileUnit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale_reference: Option<crate::CadImportScale>,
    /// Permit explicitly reported polyline approximation or loss. False rejects
    /// a conversion that cannot preserve bulges, widths or vertex elevations.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_polyline_loss: bool,
    /// The file to read, an absolute path.
    pub path: String,
    /// The unit the file's values are in, whatever it declares (docs/adr/0257
    /// §1). Absent: honour the source unit in every project; an undeclared source
    /// uses the project unit (metres with a coordinate system).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_unit: Option<FileUnit>,
    /// Blokları patlat: every insert opened into its objects, no block
    /// definitions taken (docs/adr/0144 §5).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub explode_blocks: bool,
    /// What the file's closed LWPOLYLINEs and POLYLINEs become, those KentOS
    /// marked closed lines aside (docs/adr/0258 §1). Absent: closed lines in
    /// a CAD project, areas in any other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_polylines: Option<crate::ClosedPolylines>,
    /// The file's layers (by their names in the file) whose objects are left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skip_layers: Vec<String>,
    /// A file's layer (its name in the file) → the drawing's layer (its id)
    /// its objects go onto. A layer not named here goes onto the drawing's
    /// layer of the same name (case and Turkish marks aside), else onto a new
    /// layer with the file's look.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub layers: BTreeMap<String, String>,
    /// The group at the top of the tree the new layers go into, found by its
    /// name or made. Absent: one named after the file; empty: the top of the tree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// The drawing's revision the input was prepared against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_revision: Option<String>,
    /// The file's coordinate system (EPSG) when `reproject` moves it (gis-usage-report GIS-052, docs/adr/1109); absent:
    /// the one the file declares. An NCZ's also without `reproject`: what the file is in, whatever it names, so the
    /// project's takes its coordinates as they are (plan/bakim.md BK-101).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "epsg")))]
    pub srid: Option<u32>,
    /// Move the coordinates from `srid` into the project's system, as Koordinat dönüştür moves a point (the
    /// projections, the datum shift, the project's datum choices). Only points and straight-edged paths move exactly;
    /// arcs, circles, texts, blocks and the like are left out and said. Refused `crs_mismatch` in a local project or for
    /// a system the transforms do not read.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reproject: bool,
    /// What the objects' Zs are (docs/adr/9407 decision 32), as a project's heights are said: their kind, vertical
    /// system and geoid model; absent or `unknown`: not known. The project's are its settings'. Read when `reproject`
    /// moves the coordinates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_heights: Option<crate::HeightReference>,
    /// The answer when the move would change the Zs' vertical datum, or their datum is not known and the datum shifts
    /// (`vertical_datum`): turned (`geoid`) or dropped (`drop`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub z: Option<crate::ZMove>,
}

/// A layer an import made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ImportedLayer {
    pub id: String,
    pub name: String,
}

/// A block whose name the drawing had: as the file names it, as it went in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct RenamedBlock {
    pub from: String,
    pub to: String,
}

/// What `file.import.dxf` took in, or with `plan` would take.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DxfImported {
    /// The file's name, its bytes and their SHA-256 (64 hex digits): what
    /// was read, so a replay can tell the same file.
    pub file: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "bytes")))]
    pub bytes: u64,
    pub sha256: String,
    /// The unit the file's lengths were read in and why (docs/adr/0257 §1).
    pub unit: UnitDecision,
    /// What the file's closed polylines became (docs/adr/0258 §1).
    pub closed_polylines: crate::ClosedPolylines,
    /// The objects taken.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub objects: u32,
    /// The file's layer (its name in the file) → the drawing's layer its
    /// objects went onto; the layers left out are not here.
    pub targets: BTreeMap<String, String>,
    /// The layers made, in the tree's order, and the group they went into.
    pub layers: Vec<ImportedLayer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// The block definitions taken, and the names changed on the way: as
    /// the file says, as the drawing has it (“Kapı” → “Kapı (2)”).
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub blocks: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub renamed: Vec<RenamedBlock>,
    /// The text and dimension styles added to the project (docs/adr/0183 §7).
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub text_styles: u32,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub dimension_styles: u32,
    /// The reader's report: the file's facts, what was skipped and why.
    pub report: serde_json::Value,
    /// The drawing's revision after the step (plan: before it).
    pub revision: String,
    /// What became of the Zs when `reproject` moved the coordinates (docs/adr/9407 decision 32); absent when they were
    /// not moved or no object moved has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub z: Option<crate::ZsMoved>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The input reads with only its path; what it leaves out is the default.
    #[test]
    fn the_least_input_is_the_path() {
        let input: ImportDxf =
            serde_json::from_value(json!({ "path": "/plan/oda.dxf" })).expect("reads");
        assert_eq!(
            (
                input.file_unit,
                input.explode_blocks,
                input.skip_layers.len(),
                input.layers.len(),
                input.group.clone(),
            ),
            (None, false, 0, 0, None)
        );
        assert_eq!(
            serde_json::to_value(&input).expect("writes"),
            json!({ "path": "/plan/oda.dxf" })
        );
        let unit: ImportDxf =
            serde_json::from_value(json!({ "path": "/a.dxf", "fileUnit": "usFt", "group": "" }))
                .expect("reads");
        assert_eq!(
            (unit.file_unit, unit.group.as_deref()),
            (Some(FileUnit::UsFt), Some(""))
        );
    }
}
