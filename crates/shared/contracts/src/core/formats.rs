//! File exchange (CLAUDE.md §9.7, §14): what the format readers and writers of `crates/shared/formats` take and give.
//! Coordinates are
//! float64 exactly as the file wrote them, converted to metres only by the explicit unit/reference policy; no display
//! rounding or implicit reprojection (§5, §23).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::annotation::{DimensionStyleDef, TextStyleDef};
use crate::document::{Bounds, DrawingFont, DrawingUnit};
use crate::entity::{BlockDefinition, Entity};
use crate::identity::EntityId;
use crate::layer::LineType;

// ── Every import ────────────────────────────────────────────────────────

/// A layer as the source file defines it. Objects name it in `layerId`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ImportLayer {
    pub name: String,
    /// Hex colour or a theme token (DXF colour 7 → "ink").
    pub color: String,
    pub visible: bool,
    pub locked: bool,
    pub line_type: LineType,
    /// The file's line type with a pattern the layer draws with, by its name (docs/adr/0313 §6), one of the result's
    /// `line_types`; `line_type` its nearest built-in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_pattern: Option<String>,
    /// Plot line weight in mm, when the file gives one; absent: the drawing's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_weight: Option<f64>,
    /// Yazdır (docs/adr/0260 §4): `false` when the file's layer is not printed (DXF's 290).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot: Option<bool>,
    /// Dondur (docs/adr/0311 §1): `true` when the file's layer is frozen (DXF's 70 bit 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frozen: Option<bool>,
    /// Frozen in new viewports (DXF's 70 bit 2; docs/adr/9507 §7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewport_frozen: Option<bool>,
    /// The layer's transparency, above 0 to 0.9 (docs/adr/9507 §7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transparency: Option<f64>,
    /// The layer's description (docs/adr/9507 §7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Objects read onto this layer.
    pub count: u32,
    /// Those objects by kind (`point`, `line`, …): what a choice of layers
    /// brings, counted without walking the objects (docs/adr/0138).
    #[serde(default)]
    pub kinds: BTreeMap<String, u32>,
    /// The box those objects' defining points span (a text's is its
    /// insertion point): where a choice of layers is, without walking them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<Bounds>,
    /// The fields the file gives the layer's attributes; a new layer
    /// takes them. Empty: none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<crate::fields::LayerField>,
}

/// CAD diagnostic severity; independent of whether a supported entity was kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ReportSeverity {
    Info,
    Warning,
    Error,
}

/// A bounded source sample for an aggregated CAD loss report.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ReportDetail {
    pub entity_type: String,
    pub property: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub source_line: Option<u32>,
}

/// One line of an import or export report: what, how many, and what happened to it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ReportItem {
    /// Absent for legacy reports. CAD reports distinguish information, changed content and rejected content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<ReportSeverity>,
    /// Source samples, bounded like `lines`; count may be greater than this sample list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub details: Vec<ReportDetail>,
    /// The source's name for it ("IMAGE", "Genişlikli çoklu çizgi").
    pub what: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub count: u32,
    /// What happened and, where it helps, what to do (Turkish, for the user).
    pub reason: String,
    /// The first source lines where it occurs.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub lines: Vec<u32>,
}

/// A fact about the source file, shown before the import ("Sürüm": "DXF R2000").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct SourceFact {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ImportReport {
    /// Objects read, by kind (`point`, `line`, …).
    pub counts: BTreeMap<String, u32>,
    /// Not imported, with the reason.
    pub skipped: Vec<ReportItem>,
    /// Imported with a change the user should know about (a conversion, an approximation).
    pub notes: Vec<ReportItem>,
    pub source: Vec<SourceFact>,
    /// The reader's decisions on the drawing as a whole (docs/adr/1010): its unit, tilted planes, blocks, layers
    /// and paper, each with a stable code. The same words are in `notes` too, for a reader that lists only those.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decisions: Vec<ImportDecision>,
}

/// What a decision of the reader is about (docs/adr/1010).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ImportDecisionTopic {
    /// The length unit the values were read in, and why.
    Unit,
    /// An object in a tilted plane (its extrusion, 210): how it came into the plan.
    Ocs,
    /// Block definitions and inserts: their unit, scale, depth and unequal factors.
    Block,
    /// Layers: which came, which the table lacked, which had nothing on them.
    Layer,
    /// Paper space: layouts, their size and viewports.
    Paper,
    /// Styles: the table styles (TABLESTYLE) and what of them KentOS cannot keep (docs/adr/1128 §4).
    Style,
}

/// One decision the reader took, counted where it took it (docs/adr/1010).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ImportDecision {
    pub topic: ImportDecisionTopic,
    /// Stable: `unit_converted`, `layer_unused_left_out` …
    pub code: String,
    /// What it is about ("Birim", a block's name, "LAYOUT").
    pub subject: String,
    /// What was decided and, where it helps, what to check (Turkish, for the user).
    pub decision: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub count: u32,
    /// The first source lines where it was taken; none for the file as a whole.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub lines: Vec<u32>,
}

/// Where a file's statement of its coordinate system comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum CrsSource {
    /// An NCZ drawing's MPROJ block (datum, projection, zone) and the
    /// SRS its TILED_XML block names (docs/adr/0138).
    Ncz,
}

/// The coordinate system a file declares: what the file says, never a
/// guess (CLAUDE.md §5). The import window shows it as the answer to its
/// question, and the user confirms or changes it; nothing is transformed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DeclaredCrs {
    /// The EPSG code the statement names, when it names one the reader recognises.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "epsg")))]
    pub srid: Option<u32>,
    /// The statement as the window shows it ("urn:ogc:def:crs:EPSG::5256", "TUREF_TM36").
    pub text: String,
    pub source: CrsSource,
    /// The heights' system of a compound statement (docs/adr/0631 §4): said, the heights taken as they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical: Option<DeclaredVertical>,
}

/// A vertical system a file names: its EPSG code when the statement gives one, its name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DeclaredVertical {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "epsg")))]
    pub srid: Option<u32>,
    pub name: String,
}

/// What a reader produced. Objects have id 0 (the app numbers them when it
/// adds them) and `layerId` holds the name of their layer in `layers`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    /// Source handles aligned with model entities; meaningful only inside this CAD source.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_handles: Vec<Option<String>>,
    /// Real paper-space layouts, separate from model-space entities.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layouts: Vec<crate::CadLayout>,
    pub entities: Vec<Entity>,
    pub layers: Vec<ImportLayer>,
    /// The layer the file draws new objects on ($CLAYER), by its name in `layers`; none when the file names none of
    /// them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_layer: Option<String>,
    pub report: ImportReport,
    /// Extent of the objects' defining points (shown before the import).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<Bounds>,
    /// The coordinate system the file declares (NCZ).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_crs: Option<DeclaredCrs>,
    /// Where the view shows the objects once they are in: their extent without
    /// the far strays a file can hold (a slip drawn at 0, 0 beside a city,
    /// `kentos_formats::import::view_bounds`; docs/adr/0138).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<Bounds>,
    /// The block definitions the objects' inserts place (a DXF's BLOCKs,
    /// docs/adr/0144 §5), in the file's order: ids the reader numbered (the
    /// app gives them new ones and a name the drawing does not have yet),
    /// their objects on layer "0". None when blocks were exploded.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<BlockDefinition>,
    /// The text and dimension styles the objects follow (a DXF's STYLE and
    /// DIMSTYLE records, docs/adr/0183 §7), in the file's order: ids the
    /// reader numbered, their sizes in paper mm at the scale the options
    /// gave. The app takes a style of a name the project has as that one,
    /// and gives the others new ids and names the project does not have yet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub text_styles: Vec<TextStyleDef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dimension_styles: Vec<DimensionStyleDef>,
    /// The table styles (a DXF's TABLESTYLE objects, docs/adr/1128 §4): KentOS's own exactly from its data, another
    /// program's that a table follows from their groups, sizes in paper mm at the scale the options gave. The app
    /// takes a style of a name the project has as that one; another keeps its id when the project has none such.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub table_styles: Vec<crate::TableStyleDef>,
    /// The unit the file's lengths were read in and why (a DXF's,
    /// docs/adr/0257 §1); none for a format without units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<UnitDecision>,
    /// The file's line types with patterns (a DXF's LTYPE table, docs/adr/0313 §6), lengths in the file's unit as read.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub line_types: Vec<crate::LineTypeDef>,
    /// The file's line type scale ($LTSCALE), when other than 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_type_scale: Option<f64>,
    /// Which attributes the file's drawing shows ($ATTMODE, docs/adr/9510), when not as their definitions say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute_display: Option<crate::AttributeDisplay>,
    /// The file's groups of model objects (its GROUP objects, docs/adr/9508 §5), their members the stand-in ids of the
    /// objects' places in `entities` ([`crate::import_placeholder`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<crate::ObjectGroup>,
}

// ── DXF ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DxfReadOptions {
    /// A known source distance and its real length; overrides the source unit, never the project's display unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale_reference: Option<CadImportScale>,
    /// Permit explicitly reported polyline approximation or loss. False rejects
    /// a conversion that cannot preserve bulges, widths or vertex elevations.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_polyline_loss: bool,
    /// Stop after this many objects (0: one million); the rest is counted and reported.
    pub max_entities: u32,
    /// Blokları patlat: every insert opened into its objects, no definitions
    /// kept (docs/adr/0144 §5). Off, a block is a definition and an insert
    /// places it; the inserts a block cannot hold are opened all the same.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub explode_blocks: bool,
    /// A local project's drawing unit (docs/adr/0165 §2): the file's values
    /// are taken in the unit its $INSUNITS names and turned into metres, a
    /// file that names none is in this unit. Native imports supply this for
    /// every project. None explicitly requests raw metre coordinates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<DrawingUnit>,
    /// The unit the file's values are in, chosen by the user or the caller
    /// (docs/adr/0257 §1): whatever the file declares, its values are taken
    /// in it and turned into metres. None: the rule of `unit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_unit: Option<FileUnit>,
    /// The project's plot scale denominator (docs/adr/0183 §7): a style's
    /// heights and sizes, in drawing units in the file, are paper mm at it;
    /// none: 1000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f64>,
    /// The project's typeface: a style whose typeface KentOS does not have
    /// takes it (said); none: Barlow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drawing_font: Option<DrawingFont>,
    /// What a closed LWPOLYLINE or POLYLINE becomes unless KentOS marked it a
    /// closed line (docs/adr/0258 §1): an area (the default) or a closed
    /// line. One with too few vertices for an area is a closed line either way.
    #[serde(default, skip_serializing_if = "ClosedPolylines::is_area")]
    pub closed_polylines: ClosedPolylines,
    /// The layers no object is on come too (a drawing opened as it is; docs/adr/9507 §1). Off, they are left out and
    /// said: an import brings what it draws.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub empty_layers: bool,
}

/// What a file's closed polyline becomes (docs/adr/0258 §1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ClosedPolylines {
    /// An area.
    #[default]
    Area,
    /// A closed line: a CAD drawing's polyline stays a line.
    Line,
}

impl ClosedPolylines {
    pub fn is_area(&self) -> bool {
        *self == ClosedPolylines::Area
    }
}

/// An explicit physical calibration; source_length is the raw CAD number, real_length is metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CadImportScale {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub source_length: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub real_length: f64,
}
impl CadImportScale {
    pub fn factor(self) -> Option<f64> {
        let factor = self.real_length / self.source_length;
        (self.source_length.is_finite()
            && self.source_length > 0.
            && self.real_length.is_finite()
            && self.real_length > 0.
            && factor.is_finite()
            && factor > 0.)
            .then_some(factor)
    }
}

/// A unit a file's lengths may be read in, whatever the file says
/// (docs/adr/0257 §1): DXF's `$INSUNITS` most used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum FileUnit {
    Mm,
    Cm,
    Dm,
    M,
    Km,
    /// The international inch (25.4 mm).
    In,
    /// The international foot (0.3048 m).
    Ft,
    Yd,
    Mi,
    /// The US survey foot (1200/3937 m).
    UsFt,
}

impl FileUnit {
    pub const ALL: [FileUnit; 10] = [
        FileUnit::Mm,
        FileUnit::Cm,
        FileUnit::Dm,
        FileUnit::M,
        FileUnit::Km,
        FileUnit::In,
        FileUnit::Ft,
        FileUnit::Yd,
        FileUnit::Mi,
        FileUnit::UsFt,
    ];

    /// Its `$INSUNITS` code.
    pub fn code(self) -> i64 {
        match self {
            FileUnit::In => 1,
            FileUnit::Ft => 2,
            FileUnit::Mi => 3,
            FileUnit::Mm => 4,
            FileUnit::Cm => 5,
            FileUnit::M => 6,
            FileUnit::Km => 7,
            FileUnit::Yd => 10,
            FileUnit::Dm => 14,
            FileUnit::UsFt => 21,
        }
    }

    /// The unit of a `$INSUNITS` code; none for another.
    pub fn of_code(code: i64) -> Option<FileUnit> {
        Self::ALL.into_iter().find(|u| u.code() == code)
    }

    /// A local project's drawing unit as a file unit.
    pub fn of_drawing(u: DrawingUnit) -> FileUnit {
        match u {
            DrawingUnit::Mm => FileUnit::Mm,
            DrawingUnit::Cm => FileUnit::Cm,
            DrawingUnit::M => FileUnit::M,
            DrawingUnit::In => FileUnit::In,
            DrawingUnit::Ft => FileUnit::Ft,
        }
    }

    /// Its mark: `mm`, `in`, `ft (ABD)`.
    pub fn mark(self) -> &'static str {
        match self {
            FileUnit::Mm => "mm",
            FileUnit::Cm => "cm",
            FileUnit::Dm => "dm",
            FileUnit::M => "m",
            FileUnit::Km => "km",
            FileUnit::In => "in",
            FileUnit::Ft => "ft",
            FileUnit::Yd => "yd",
            FileUnit::Mi => "mi",
            FileUnit::UsFt => "ft (ABD)",
        }
    }
}

/// Why a file's lengths were read in the unit they were (docs/adr/0257 §1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum UnitSource {
    /// The user or the caller chose it (`fileUnit`).
    Chosen,
    /// The file declares it, and a local project takes it.
    Declared,
    /// A project with a coordinate system reads metres.
    Metres,
    /// The file declares none, or a code no one defines: a local project's
    /// own unit, the numbers kept.
    Project,
    /// The file's numbers lie in a national survey grid: read as metres,
    /// whatever it declares (an `acadiso` template writes millimetres on
    /// survey drawings too) or not (docs/adr/9210). Asked as an assumed
    /// unit is.
    Grid,
    /// The file's letters, in the unit it declares (or the one assumed for
    /// it), are under a millimetre high, and as metres a plan's: read as
    /// metres (a template's millimetres on a drawing made in metres,
    /// docs/adr/9213). Asked as an assumed unit is.
    TextHeight,
}

/// A block whose record names another unit than the file's (DXF
/// BLOCK_RECORD's group 70): its inserts' scale holds the ratio
/// (docs/adr/0257 §2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct BlockUnit {
    pub name: String,
    /// Its `$INSUNITS` code.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "insunits")))]
    pub code: i64,
}

/// How a file's lengths were read (docs/adr/0257 §1): what the file
/// declares, the unit the values were taken in and why, and the blocks
/// whose unit is another.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct UnitDecision {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale_reference: Option<CadImportScale>,
    /// The `$INSUNITS` code the file declares; none for 0 or no header.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "insunits")))]
    pub declared: Option<i64>,
    /// The `$INSUNITS` code of the unit the values were read in.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "insunits")))]
    pub used: i64,
    /// Its name: “milimetre”, “inç”.
    pub name: String,
    pub source: UnitSource,
    /// Metres in one of `used`: the values were multiplied by it.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub factor: f64,
    /// Neither declared nor chosen: the project's unit (metres with a
    /// coordinate system) taken, the numbers kept.
    pub assumed: bool,
    /// The blocks whose unit is another than the file's, in the file's order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<BlockUnit>,
}

impl UnitDecision {
    /// What a command says of the decision (docs/adr/0257 §1, §2), as
    /// `(code, message)`: `unit_assumed`, `unit_ignored`,
    /// `block_units_differ`.
    pub fn warnings(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        let named = |code: i64| crate::units::insunits(code).map(|(_, name)| name);
        if self.assumed {
            let why = match self.declared {
                None => "Dosya birim bildirmiyor".to_owned(),
                Some(code) => format!("Dosyanın bildirdiği birim kodu ({code}) tanınmıyor"),
            };
            out.push((
                crate::codes::UNIT_ASSUMED,
                format!(
                    "{why}; değerler ölçeklenmeden {} sayıldı. Dosyanın birimi başkaysa onu seçin (fileUnit).",
                    if self.source == UnitSource::Metres {
                        "metre".to_owned()
                    } else {
                        format!("çizimin biriminde ({})", self.name)
                    }
                ),
            ));
        }
        if self.source == UnitSource::Metres
            && let Some(code) = self.declared
            && code != 6
            && let Some(name) = named(code)
        {
            out.push((
                crate::codes::UNIT_IGNORED,
                format!(
                    "Dosya birimini {name} olarak bildiriyor; koordinat sistemi olan proje dosyayı metre okur, değerler ölçeklenmedi. Ölçeklemek için dosyanın birimini seçin (fileUnit)."
                ),
            ));
        }
        if !self.blocks.is_empty() {
            let listed: Vec<String> = self
                .blocks
                .iter()
                .map(|b| {
                    format!(
                        "{} ({})",
                        b.name,
                        named(b.code).unwrap_or("bilinmeyen birim")
                    )
                })
                .collect();
            out.push((
                crate::codes::BLOCK_UNITS_DIFFER,
                format!(
                    "Bazı blokların birimi dosyanınkinden başka: {}. Bloklar kendi birimleriyle metreye çevrildi; mevcut yerleştirmelerin boyu korundu.",
                    listed.join(", ")
                ),
            ));
        }
        out
    }
}

/// A layer as the DXF writer receives it. DXF layers are flat and their
/// names ignore case: the writer makes each name valid and unique (the
/// group path tells layers of the same name apart) and reports what it changed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DxfWriteLayer {
    /// What the objects' `layerId` holds.
    pub id: String,
    pub name: String,
    /// Names of the groups above the layer, outermost first.
    pub path: Vec<String>,
    /// Hex colour or a theme token ("ink" is DXF colour 7).
    pub color: String,
    /// As the drawing shows it (inherited from the groups): a hidden layer is written off.
    pub visible: bool,
    pub locked: bool,
    pub line_type: LineType,
    /// The project line type it draws with (docs/adr/0313 §6), one of the input's `line_types`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_pattern: Option<String>,
    /// Plot line weight in mm (written as the nearest DXF weight).
    pub line_weight: f64,
    /// The weight is the drawing's default (written −3; docs/adr/9507 §5).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub line_weight_default: bool,
    /// The layer's transparency (docs/adr/9507 §7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transparency: Option<f64>,
    /// The layer's description (docs/adr/9507 §7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Frozen in new viewports (70 bit 2; docs/adr/9507 §7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewport_frozen: Option<bool>,
    /// Yazdır (docs/adr/0260 §4): absent, printed; `false`, written with
    /// DXF's plot switch off (290).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot: Option<bool>,
    /// Dondur (docs/adr/0311 §1): `true`, written frozen (DXF's 70 bit 1);
    /// `visible` is then its eye alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frozen: Option<bool>,
}

/// What `file.export.dxf` writes (a DXF of the 2007 version).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DxfWriteInput {
    /// Permit explicitly reported polyline approximation or loss. False rejects
    /// a conversion that cannot preserve bulges, widths or vertex elevations.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_polyline_loss: bool,
    /// Real paper-space layouts, separate from model-space entities.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layouts: Vec<crate::CadLayout>,
    pub entities: Vec<Entity>,
    pub layers: Vec<DxfWriteLayer>,
    /// The drawing's active layer, by its `id` in `layers` ($CLAYER; docs/adr/9507 §2); absent, layer `0`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_layer: Option<String>,
    /// Plot scale denominator (1000 for 1:1000): line type patterns and point marks are sized for paper at it.
    pub scale: f64,
    /// Decimals the project shows lengths with ($LUPREC).
    pub length_decimals: u32,
    /// Angles are shown in grads, else in degrees ($AUNITS).
    pub grads: bool,
    /// What each dimension without a text of its own shows, by object id:
    /// the measured value as the app formats it (project units). The
    /// dimension's block draws it; the DXF dimension keeps no text, so a
    /// program that redraws it measures again.
    #[serde(default)]
    pub dimension_values: BTreeMap<u32, String>,
    /// The drawing's block definitions (docs/adr/0144 §5): those the
    /// objects' inserts place, and those nested in them, are written as
    /// BLOCKs, inner ones first; the others are left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<BlockDefinition>,
    /// A local project's drawing unit (docs/adr/0165 §2): coordinates and
    /// lengths are written in it and $INSUNITS names it. None: metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<DrawingUnit>,
    /// The project's text and dimension styles (docs/adr/0183 §7): each is a
    /// STYLE or DIMSTYLE record, the objects that follow one name it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub text_styles: Vec<TextStyleDef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dimension_styles: Vec<DimensionStyleDef>,
    /// The project's table styles (docs/adr/1128 §3): each a TABLESTYLE object in the ACAD_TABLESTYLE dictionary,
    /// carrying itself in its KENTOS data; a table's INSERT names its style's object.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub table_styles: Vec<crate::TableStyleDef>,
    /// The project's line types (docs/adr/0313 §6): each an LTYPE record, the layers and objects that draw with one
    /// name it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub line_types: Vec<crate::LineTypeDef>,
    /// The project's line type scale ($LTSCALE); absent: 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_type_scale: Option<f64>,
    /// Which attributes show ($ATTMODE, docs/adr/9510); absent: as their definitions say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute_display: Option<crate::AttributeDisplay>,
    /// How tables, dimensions and leaders are written (docs/adr/0327 §6); absent: native entities with KentOS's data.
    #[serde(default, skip_serializing_if = "DxfAnnotations::is_default")]
    pub annotations: DxfAnnotations,
    /// What the caller made of the drawing for DXF, said in the report beside the writer's own notes: a dynamic
    /// block's inserts written as the plain blocks they draw (docs/adr/0319 §5).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<ReportItem>,
    /// The objects' persistent ids by object id (docs/adr/0333 §3): an associative hatch is written with its boundary
    /// objects' handles (71 1, 97 and 330s) and they with its reactor, when they are written too. Absent: hatches
    /// are written follows nothing (71 0).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub uids: BTreeMap<u32, EntityId>,
    /// The detail walls are drawn at (docs/adr/0339 §4): the project's own; absent: by the scale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wall_detail: Option<crate::WallDetail>,
    /// The plan's cut height, metres (docs/adr/8012): the project's own; absent: [`crate::PLAN_CUT_HEIGHT`]. What it
    /// cuts takes its hole out of its wall; a window over it is written dashed, its wall whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cut_height: Option<f64>,
    /// The pictures' files by their source (`asset:` and the asset's id, `file:` and the linked path; docs/adr/9503):
    /// an IMAGE names its file and has its size in pixels, which the drawing does not hold. A picture without its size
    /// here is written as its frame.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pictures: BTreeMap<String, DxfPicture>,
    /// The project's named views (docs/adr/9503): each a VIEW record.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub views: Vec<crate::NamedView>,
    /// The drawing's object groups (docs/adr/9508 §5): each a GROUP object, its members by their ids in `uids`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<crate::ObjectGroup>,
}

/// A picture's file as DXF names it (docs/adr/9503).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DxfPicture {
    /// Its path as the file names it: absolute, or relative to the written drawing's folder.
    pub path: String,
    /// Its width and height in pixels.
    pub width: u32,
    pub height: u32,
}

impl DxfPicture {
    /// The key `DxfWriteInput::pictures` keeps a picture's file under; none for a picture without a source.
    pub fn key(image: &crate::ImageFields) -> Option<String> {
        match (&image.asset, &image.file) {
            (Some(id), _) => Some(format!("asset:{id}")),
            (None, Some(path)) => Some(format!("file:{path}")),
            (None, None) => None,
        }
    }
}

/// What a dimension or a leader becomes in DXF (docs/adr/0327 §6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum DxfForm {
    /// Its own DXF entity (DIMENSION; LEADER and MTEXT): another program edits it as one.
    #[default]
    Native,
    /// Its look as an anonymous block's lines, arrowheads and texts, placed by an INSERT: every program shows it as
    /// KentOS draws it, none edits it as a dimension or a leader.
    Block,
}

/// How tables, dimensions and leaders are written in DXF (docs/adr/0327 §6). A table is always its look as a block
/// (DXF's ACAD_TABLE is not written); KentOS's data, when written, gives each back to KentOS whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DxfAnnotations {
    #[serde(default)]
    pub dimensions: DxfForm,
    #[serde(default)]
    pub leaders: DxfForm,
    /// KentOS's data on them (the table's cells and styles, the dimension's and the leader's own fields).
    #[serde(default = "yes")]
    pub metadata: bool,
}

fn yes() -> bool {
    true
}

impl Default for DxfAnnotations {
    fn default() -> Self {
        DxfAnnotations {
            dimensions: DxfForm::Native,
            leaders: DxfForm::Native,
            metadata: true,
        }
    }
}

impl DxfAnnotations {
    pub fn is_default(&self) -> bool {
        *self == DxfAnnotations::default()
    }
}

/// What a writer did besides writing: counts, and anything it could not write as it was.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ExportReport {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub counts: BTreeMap<String, u32>,
    pub notes: Vec<ReportItem>,
    pub skipped: Vec<ReportItem>,
}

// ── NCZ (docs/adr/0138) ──────────────────────────────────────────

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct NczReadOptions {
    /// Stop after this many objects (0: one million); the rest is counted and reported.
    pub max_entities: u32,
    /// The drawing's typeface (`ProjectSettings.drawingFont`; empty: the
    /// default). A smart object's centred text is placed by its width in the
    /// face the drawing shows it in: the app's texts sit on their lower left.
    #[serde(default)]
    pub drawing_font: String,
}
