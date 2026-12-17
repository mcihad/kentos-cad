//! `cad.zoning.notes.write` v1 (Plan notları, docs/adr/9255 §27): a zoning plan's notes (plan hükümleri), drawn as its
//! notes block: the title “PLAN NOTLARI” and one multi-line text of the notes numbered, wrapped in a box. The notes
//! themselves are the text's attributes (`Not 1`, `Not 2` …), so they are read back as they were written; the block
//! carries the attribute “Plan notları”, and written again the old block is taken away first.

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};
use crate::{NewObject, Vec2};

pub const CAD_ZONING_NOTES_WRITE: &str = "cad.zoning.notes.write";
pub const CAD_ZONING_NOTES_WRITE_VERSION: u32 = 1;
/// The attribute a plan notes block's objects carry: “başlık” the title, “metin” the notes' text.
pub const PLAN_NOTES_ATTR: &str = "Plan notları";
/// The most notes a plan has, and the longest a note is, characters.
pub const MAX_PLAN_NOTES: usize = 60;
pub const MAX_PLAN_NOTE_CHARS: usize = 1000;

/// Input of `cad.zoning.notes.write` v1: the plan's notes, in order (none: the block is taken away). One undo step
/// “Plan notları”.
///
/// The place: `at` (the title's top left), else the old block's, else right of the plan boundary's top right corner
/// (`2H` beyond it). The layer: `layerId`, else the old block's, else the profile's notes layer, else the active one.
/// The layout in the text's height `H` (`height` paper mm at the drawing's scale, absent 2.5): the title `1.2H` high at
/// the place; the notes' text `H` high, its top left `2.4H` below, wrapped in a box `width` paper mm wide (absent 150),
/// each note on its own line as “n. note”.
///
/// Refusals, in this order: `invalid_input` (more than 60 notes, an empty note, a note over 1 000 characters, no place
/// to put a first block), `not_finite` (`at`, the height, the width), `invalid_height` (not above 0 or above 50 mm),
/// `invalid_input` (a width out of 20–1 000 mm), `invalid_revision`, `revision_conflict`, the layer's as every create
/// command's (`layer_not_found`, `not_a_layer`, `layer_locked`), then `layer_locked` for an old block's object on a
/// locked layer. Warnings: `layer_hidden`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningNotesWrite {
    pub notes: Vec<String>,
    /// The title's top left corner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub at: Option<Vec2>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    /// The text's height on paper, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub height: Option<f64>,
    /// The box's width on paper, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub width: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Plan of `cad.zoning.notes.write` v1: the objects execute would draw and the old block's it would take away.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningNotesPlan {
    pub objects: Vec<NewObject>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub removed: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Output of `cad.zoning.notes.write` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningNotesWritten {
    /// How many notes the block has.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub notes: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub created: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub removed: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
