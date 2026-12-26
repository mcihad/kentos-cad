//! DWG exchange contracts (ADR 0586) and the NCZ import's id (docs/adr/0138). These contain no external codec types.

use serde::{Deserialize, Serialize};

pub const FILE_IMPORT_DWG: &str = "file.import.dwg";
pub const FILE_IMPORT_DWG_VERSION: u32 = 1;
/// An NCZ drawing taken in by the same rules as a DXF (docs/adr/0138): its input and output
/// are the DXF's, the options a DXF has and an NCZ does not (unit, scale reference, blocks, closed polylines)
/// refused.
pub const FILE_IMPORT_NCZ: &str = "file.import.ncz";
pub const FILE_IMPORT_NCZ_VERSION: u32 = 1;
pub const FILE_EXPORT_DWG: &str = "file.export.dwg";
pub const FILE_EXPORT_DWG_VERSION: u32 = 1;

/// The binary format signature, not the release year of the application saving it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum DwgVersion {
    AC1014,
    AC1015,
    AC1018,
    AC1021,
    AC1024,
    AC1027,
    #[default]
    AC1032,
}

impl DwgVersion {
    pub const ALL: [Self; 7] = [
        Self::AC1014,
        Self::AC1015,
        Self::AC1018,
        Self::AC1021,
        Self::AC1024,
        Self::AC1027,
        Self::AC1032,
    ];

    pub fn signature(self) -> &'static str {
        match self {
            Self::AC1014 => "AC1014",
            Self::AC1015 => "AC1015",
            Self::AC1018 => "AC1018",
            Self::AC1021 => "AC1021",
            Self::AC1024 => "AC1024",
            Self::AC1027 => "AC1027",
            Self::AC1032 => "AC1032",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AC1014 => "R14 (AC1014)",
            Self::AC1015 => "2000 (AC1015)",
            Self::AC1018 => "2004 (AC1018)",
            Self::AC1021 => "2007 (AC1021)",
            Self::AC1024 => "2010 (AC1024)",
            Self::AC1027 => "2013 (AC1027)",
            Self::AC1032 => "2018 biçimi (AC1032)",
        }
    }
}

/// Import uses the same unit, layer routing, block and revision policy as DXF.
pub type ImportDwg = crate::ImportDxf;
pub type DwgImported = crate::DxfImported;

/// Export a drawing in a deliberately selected DWG binary format.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ExportDwg {
    /// Permit explicitly reported polyline approximation or loss. False rejects
    /// a conversion that cannot preserve bulges, widths or vertex elevations.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_polyline_loss: bool,
    pub path: String,
    /// Only the named persistent objects; intersected with layers when both are given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<Vec<String>>,
    #[serde(default)]
    pub overwrite: bool,
    /// Write over a CAD drawing KentOS did not write (docs/adr/1061 §5): with `overwrite` too. Without it such a file
    /// (a DWG or a DXF without KentOS's APPID) is refused, `source_overwrite`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub replace_source: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotations: Option<crate::DxfAnnotations>,
    /// A DWG file signature; one signature (AC1032) stands for several release years of the format.
    #[serde(default)]
    pub version: DwgVersion,
}

/// The export's file receipt; source and target versions are also in its report.
pub type DwgExported = crate::DxfExported;

/// A machine-readable CAD format profile exposed by the shared command catalog.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CadFormatCapabilities {
    pub format: String,
    pub provider: String,
    pub local: bool,
    pub remote_upload: bool,
    pub read_versions: Vec<String>,
    pub write_versions: Vec<String>,
    pub encodings: Vec<String>,
    pub mid_decode_cancellation: bool,
    pub features: Vec<CadFeatureSupport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CadFeatureSupport {
    pub feature: String,
    /// native / appearance / reference / reportedLoss / rejected.
    pub read: String,
    pub write: String,
    pub note: String,
}

/// Portable paper-space exchange model; entity coordinates are metres on paper.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct CadLayout {
    pub name: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub width_mm: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub height_mm: f64,
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub tab_order: u32,
    #[serde(default)]
    pub entities: Vec<crate::Entity>,
    #[serde(default)]
    pub viewports: Vec<CadViewport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct CadViewport {
    /// Paper-space clipping boundary in mm, x right/y up. Empty is the rectangular viewport.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature="schema",schemars(extend("x-unit"="paper-mm")))]
    pub paper_clip_mm: Vec<crate::Vec2>,
    #[serde(
        default = "viewport_frame_yes",
        skip_serializing_if = "viewport_frame_is_yes"
    )]
    pub frame_plot: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
    /// Paper-space centre in millimetres, x right, y up.
    #[cfg_attr(feature="schema",schemars(extend("x-unit"="paper-mm")))]
    pub paper_center_mm: crate::Vec2,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub width_mm: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub height_mm: f64,
    /// Model-space centre in metres, WCS.
    pub view_center: crate::Vec2,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub view_height: f64,
    /// How far the drawing is turned on the paper, clockwise (a sheet item's own sense).
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
    pub twist: f64,
    /// The layers this viewport freezes or draws otherwise (docs/adr/9507 §8), each once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<CadViewportLayer>,
}

/// One layer in one viewport of a paper layout (docs/adr/9507 §8); an absent field keeps the layer's own.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct CadViewportLayer {
    /// The layer: by its name in a file that was read, by its id in a drawing to write.
    pub layer: String,
    /// Not drawn in this viewport.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub frozen: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_type: Option<crate::LineType>,
    /// A line type of the file by its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_pattern: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub line_weight: Option<f64>,
    /// 0 opaque; at most 0.9.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub transparency: Option<f64>,
}

fn viewport_frame_yes() -> bool {
    true
}
fn viewport_frame_is_yes(v: &bool) -> bool {
    *v
}
