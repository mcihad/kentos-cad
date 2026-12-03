//! The project settings' command of the product command catalog
//! (docs/adr/0248 §5): `cad.settings.set` changes a few of the project's own
//! settings by their keys: its name and type, its coordinate systems
//! (assigned, never a transformation of the coordinates), a local project's
//! unit, the shown decimals and units, the plot scale and the drawing's
//! typeface. A user's and a device's settings are not the drawing's and
//! have no key here.

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::REVISION_TEXT;
use crate::document::{
    AngleUnit, AreaUnit, CadWork, DrawingFont, DrawingUnit, LengthStyle, Workspace,
};

/// Changes project settings by key.
pub const CAD_SETTINGS_SET: &str = "cad.settings.set";
pub const CAD_SETTINGS_SET_VERSION: u32 = 1;

/// The most decimals a length or an area is shown with.
pub const MAX_SHOWN_DECIMALS: u32 = 4;
/// The largest plot scale denominator (1:1 000 000).
pub const MAX_PLOT_SCALE: f64 = 1_000_000.0;

/// Input of `cad.settings.set` v1: the keys given change, the others stay.
/// Unknown keys are refused by the schema (a user's or a device's setting,
/// a theme, a key of another command): they are not the project's.
///
/// - `name`: the drawing's name, trimmed;
/// - `projectType`: `cad` or `gis` (`plan3d` and `disaster` cannot be chosen
///   yet); a project without a type chooses once; an existing type cannot change (ADR 0622);
/// - `cadWork`: what a CAD project is drawn for (docs/adr/0801), `architecture`, `map` or `detail`: its KentOS
///   program and its ribbon. Only a CAD project has one (with `projectType: cad` a project without a type takes
///   both); a CAD project without a work chooses once, an existing work cannot change;
/// - `srid`: the project's coordinate system, an EPSG code of the registry,
///   or 0 for a local project without one; it is assigned, the coordinates
///   stay as they are (CLAUDE.md §5). It takes the place of a defined system
///   (docs/adr/0168 §1); a system makes the drawing unit metres;
/// - `secondSrid`: the second system (docs/adr/0167 §1), an EPSG code of the
///   registry other than the project's own, or 0 for none; it takes the
///   place of a defined second system;
/// - `drawingUnit`: a local project's unit (docs/adr/0165 §2), mm, cm, m,
///   in or ft (docs/adr/0262 §1);
/// - `lengthStyle`: `decimal`, or in an inch or foot drawing
///   `architectural`, `engineering`, `fractional` (docs/adr/0262 §2); a
///   metric unit takes the style back to decimal;
/// - `lengthDecimals`, `areaDecimals`: 0 to 4;
/// - `areaUnit`, `angleUnit`;
/// - `plotScale`: a whole denominator from 1 to 1 000 000; the texts,
///   leaders, dimensions and tables at the old general height take the new
///   one, the scale and they in one undo step “Çizim ölçeği” (one undo gives
///   both back; docs/adr/0205 §3); none following, the scale is a setting;
/// - `drawingFont`: the drawing's typeface;
/// - `arch`: the project's levels and the detail its walls are drawn at
///   (docs/adr/0339 §3), whole: the given settings take the place of the
///   old ones, an empty object takes them away; with them `activeLevel` (a level's id, null for Katsız) and
///   `levelView` (`active`, `below`; `all` is no setting), the level and view the drawing opens with
///   (docs/adr/0720 §1); `cutHeight` (metres above each level's floor, 0.3–3; absent 1.10) the height its plans
///   are cut at (docs/adr/8012); `lineGroups` (`byScale`: TS 88-23's line group of the plan's scale; `own` or
///   absent: every object its own pen) how its lines are weighted (docs/adr/8013); `planNotes` the parcel's plan notes
///   the regulation's rules read over the municipality's and the national one (docs/adr/8084: `key`
///   `groundStoreyHeight` or `storeyHeight`, `value` metres over 0 and at most 20; docs/adr/8098: `buildingHeight`
///   metres over 0 and at most 1000, `storeys` a whole number from 1 to 200; docs/adr/8158: `plinthMost`,
///   `plinthLeast` the subasman's metres over ±0.00, −10 to 10, the least not above the most; docs/adr/8160:
///   `ridgeMost` metres over 0 and at most 20, `roofSlopeMost` per cent over 0 and at most 200, `eavesMost` metres 0 to
///   5; docs/adr/8162: `projectionMost` metres 0 to 5, `basementsMost` a whole number 0 to 20; `source` where the note
///   stands, one note a key); `zone` the parcel's area's use in the plan the storey heights are read by (docs/adr/8085:
///   `residential`, `residentialShops`, `mixed`, `commercial`, `other`); `structure` the building's structural system
///   (docs/adr/8094: `system` `reinforcedConcrete`, `steel`, `masonry`, `cutStoneMasonry`, `timber`, `composite`;
///   `traditional` only with `cutStoneMasonry`);
/// - `heights`: what the drawing's elevations are (docs/adr/0519 §1), whole: `ellipsoidal`, or `orthometric` with
///   the vertical system (`verticalSrid`, one KentOS knows) and the geoid model (`geoid`: name, SHA-256 of its
///   file); `{"kind": "unknown"}` takes them away. Assigned: no elevation changes;
/// - `coordinateEpoch`: the coordinates' epoch, a decimal year from 1900 to 2100; 0 takes it away.
/// - `refraction`: the refraction coefficient k of trigonometric heights, within [−1, 1] (docs/adr/4900).
/// - `toolLayers`: the layer each annotation tool (dimension, text, hatch) draws on, whole; an empty list takes them
///   away and the tools draw on the active layer (usage review UR-003).
/// - `pens`: the project's named pens (Kalem kalınlıkları, docs/adr/9369), whole, at most 64: a name (unique whatever
///   the case, 1 to 64 characters, no white space around) and a weight on paper (0 to 100 mm, no other pen's); an
///   empty list takes them away. A pen kept by its name with another weight takes the drawing with it: the objects
///   holding its old weight as their own and the layers drawn at it take the new one, in one undo step “Kalem
///   kalınlıkları” (the weights before the change decide, so two pens may swap); an object on a locked layer keeps
///   its weight and is counted.
/// - `workingElevation`: the project's working elevation (Çalışma kotu, docs/adr/9407 §4), in the drawing's unit, any
///   finite number: the Z a vertex without one takes when a command joins it with vertices that have one and is told
///   to (`mixedDimensions: work`). 0 is the default and takes it away. No object changes.
/// - `standardDocs`: the entire ordered list of versioned drawing-standard
///   documents retained by the project; an empty list removes all bindings.
///   An ordered, byte-identical subset may remove unsupported existing
///   documents for recovery; new or changed documents are validated.
///   This changes the association only and does not apply the standards.
///
/// Settings are an edit of the project, no undo step (docs/adr/0049).
///
/// Refusals (`CommandError.code`), checked in this order: `nothing_to_set`
/// (no key), `empty_name`, `invalid_project_type`, `invalid_decimals`
/// (`lengthDecimals`, then `areaDecimals`), `invalid_scale`, `unknown_srid`
/// (`srid`, then `secondSrid`: not 0 and not in the registry), `invalid_arch`
/// (two levels of one id or name, a level's elevation or height, an `activeLevel` the levels lack, an active level or
/// view without levels), `invalid_heights`, `invalid_epoch`, `invalid_refraction`, `invalid_tool_layers` (a tool twice,
/// a layer the drawing has not or a group), `invalid_pens` (`pens_problem`), `not_finite` (`workingElevation`); then
/// `invalid_revision`, `revision_conflict` (status `conflict`);
/// `project_type_locked` (an existing project type changed),
/// `cad_work_needs_cad` (a work for a project that is not a CAD project), `cad_work_locked` (an existing work
/// changed),
/// `second_needs_system` (a second system for a project without one),
/// `second_is_own` (the second system the project's own), `unit_needs_local`
/// (a unit other than metres for a project with a system),
/// `style_needs_imperial` (a feet-and-inches style for a metric unit),
/// `level_in_use` (a level taken away that a wall, room, room separator, column, grid, stair or ramp names, or a
/// sheet's map shows: said by its name with how many of each, the objects' `uids` given; docs/adr/0720 §3),
/// `heights_need_system` (ellipsoidal heights or an epoch for a project without a system).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SettingsSet {
    /// Replace the project's ordered drawing-standard documents. Missing keeps
    /// the current list; an empty list removes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standard_docs: Option<Vec<crate::ProjectStandardDocument>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_type: Option<Workspace>,
    /// What a CAD project is drawn for (docs/adr/0801): its KentOS program and its ribbon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cad_work: Option<CadWork>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "epsg")))]
    pub srid: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "epsg")))]
    pub second_srid: Option<u32>,
    /// The map's system (docs/adr/0583 §3); 0 takes it away (the project's own). No coordinate changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "epsg")))]
    pub map_srid: Option<u32>,
    /// Otomatik seçim (docs/adr/0622 §5): true, a click and a box select any shown layer's objects; false, only
    /// the active layer's. No object changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_select: Option<bool>,
    /// How the data layers' edit sessions go together (docs/adr/9104 §2): each layer alone, a source's layers
    /// together, or every editable layer together. No object changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit_grouping: Option<crate::EditGrouping>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drawing_unit: Option<DrawingUnit>,
    /// How lengths are written (docs/adr/0262 §2): decimal, or architectural,
    /// engineering and fractional feet and inches in an inch or foot drawing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_style: Option<LengthStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub length_decimals: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub area_decimals: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area_unit: Option<AreaUnit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angle_unit: Option<AngleUnit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "scale")))]
    pub plot_scale: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drawing_font: Option<DrawingFont>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Whole architectural project preferences, including optional room name/usage lists and level prefixes, and the
    /// level and view the drawing opens with (`activeLevel`, `levelView`, docs/adr/0720).
    /// Copy existing levels/detail/phase when changing suggestions; this is not a nested patch.
    /// These suggestions do not rename or renumber existing rooms. Settings retain the existing history policy.
    pub arch: Option<crate::ArchSettings>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heights: Option<crate::HeightReference>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "year")))]
    pub coordinate_epoch: Option<f64>,
    /// The refraction coefficient k of trigonometric heights (docs/adr/0169 §3, 4900), within [−1, 1]: a measured one
    /// written to the project (Poligon hesabı's Projeye yaz). Not an undo step, as every setting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub refraction: Option<f64>,
    /// The layer each annotation tool draws on (usage review UR-003), whole; empty: the active layer for all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_layers: Option<Vec<crate::ToolLayer>>,
    /// The project's named pens (docs/adr/9369), whole; empty: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pens: Option<Vec<crate::Pen>>,
    /// The project's working elevation (docs/adr/9407 §4), in the drawing's unit; 0 takes it away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
    pub working_elevation: Option<f64>,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output of `cad.settings.set` v1, and what plan says it would do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SettingsChanged {
    /// The keys whose value changed, in the input's documented order
    /// (`drawingUnit` too when a system made the unit metres, `lengthStyle`
    /// when a metric unit took it back to decimal).
    pub changed: Vec<String>,
    /// The annotations that took the new plot scale's height (one undo step).
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub followed: u32,
    /// The annotations a locked layer kept at the old height.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub locked: u32,
    /// The objects that took a pen's new weight (docs/adr/9369, the undo step “Kalem kalınlıkları”); absent: none.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub pen_objects: u32,
    /// The layers that took a pen's new weight; absent: none.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub pen_layers: u32,
    /// The objects at a pen's old weight a locked layer kept; absent: none.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub pen_locked: u32,
    /// The document's revision afterwards (plan: the one it was made
    /// against), as decimal text.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}
