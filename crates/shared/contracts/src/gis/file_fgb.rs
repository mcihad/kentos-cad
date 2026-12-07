//! FlatGeobuf in and out (docs/adr/0544, plan/gis.md CBS-05): one layer's features in one file with the packed Hilbert
//! R-tree of their boxes, as the format's own libraries write and read it. Arcs go as circular strings
//! and compound curves, exact; the system as its EPSG code.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The drawing's layers as one FlatGeobuf.
pub const FILE_EXPORT_FGB: &str = "file.export.fgb";
pub const FILE_EXPORT_FGB_VERSION: u32 = 1;
/// A FlatGeobuf's features taken into the drawing.
pub const FILE_IMPORT_FGB: &str = "file.import.fgb";
pub const FILE_IMPORT_FGB_VERSION: u32 = 1;

/// Input of `file.export.fgb` v1: the layers' objects as one FlatGeobuf at `path`, the layers' fields as its columns
/// (with more than one layer a `katman` column names each feature's), the project's system as its EPSG code, the
/// spatial index written unless a record (an object without a position) is among them. Written whole or not at all.
/// Refusals, in order: `invalid_file_path`, `file_exists`, `layer_not_found`, `nothing_to_export`, `file_unwritable`.
/// Warnings: `export_losses`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ExportFgb {
    /// An absolute path ending `.fgb`.
    pub path: String,
    /// The layers, by id (a group gives its layers); empty: every layer with objects.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<String>,
    /// Write over the file when it is there.
    #[serde(default)]
    pub overwrite: bool,
    /// Only the objects of a valid time and a day known (docs/adr/0646 §2), by `cad.time.query`'s rules: of each
    /// written layer with time settings (of every one when `fields` names them); a layer without them whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<crate::temporal::QueryTime>,
}

/// What `file.export.fgb` wrote (or with `plan` would write).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct FgbExported {
    pub path: String,
    /// The layer's name in the file (the file's name without `.fgb`).
    pub name: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub features: u32,
    /// The columns, in order, and their types by their simple-features names.
    pub columns: Vec<String>,
    pub types: Vec<String>,
    /// The layer's geometry type by its simple-features name (`Unknown` for mixed types).
    pub geometry: String,
    /// Whether the spatial index is written.
    pub indexed: bool,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "bytes")))]
    pub bytes: u64,
    pub sha256: String,
    /// Objects not written, by kind (a text, a dimension …).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub left: BTreeMap<String, u32>,
    /// What the file could not hold, a sentence each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lost: Vec<String>,
}

/// Input of `file.import.fgb` v1: the FlatGeobuf at `path` taken into the drawing as one undo step “FlatGeobuf:
/// ad.fgb”, each feature an object (or a record without a geometry), its properties its attributes. The features go
/// onto `layer` when given, else onto the drawing's layer named as the file's layer, else onto a new layer with the
/// columns as its fields. A date-time column whose values are all days is taken as a date field. Refusals as
/// `file.import.gpkg`'s: `invalid_file_path`, `file_not_found`, `import_unreadable`, `layer_not_found`, `not_a_layer`,
/// `locked_layer`, `crs_mismatch`, `entity_exists`, `nothing_to_import`. Warnings: `crs_undeclared`, `import_losses`.
/// A move's Zs (docs/adr/9407 decision 32): `vertical_datum` (at `z`) asks when it would change their vertical datum;
/// `heights_unknown`, `geoid_required`, `geoid_missing`, `vertical_unsupported` and `invalid_heights` refuse an answer
/// that cannot be followed; `z_dropped` warns of Zs dropped.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ImportFgb {
    /// An absolute path to a `.fgb`.
    pub path: String,
    /// The layer the features go onto, by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<String>,
    /// The system the coordinates are in when the file names none (EPSG).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "epsg")))]
    pub srid: Option<u32>,
    /// Move coordinates in another system into the project's.
    #[serde(default)]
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
    /// Rows meeting the objects already on the layer they go onto: updated, added or refused by a key (docs/adr/0628
    /// §5); none: every row is added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merge: Option<crate::ImportMerge>,
    /// Where the rows refused go, a CSV with their reasons (docs/adr/0628 §6; `execute` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rejects: Option<String>,
}
