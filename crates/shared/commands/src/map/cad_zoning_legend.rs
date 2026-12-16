//! `cad.zoning.legend` v1 (İmar planı lejandı, docs/adr/9255 §21): the legend of the uses the plan has, drawn with its
//! top left at a place: a title, then under each MPYY legend group's name the uses of that group the decision areas
//! carry, each a swatch drawn in the use's own area symbol (as the plan draws it) and its name. Only what the plan has:
//! a use no area carries is not written. Each object carries the attribute “İmar lejandı”; drawn again, the old legend
//! is taken away first.

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};
use crate::{NewObject, Vec2};

pub const CAD_ZONING_LEGEND: &str = "cad.zoning.legend";
pub const CAD_ZONING_LEGEND_VERSION: u32 = 1;
/// The attribute a zoning legend's objects carry: what a new legend takes away.
pub const ZONING_LEGEND_ATTR: &str = "İmar lejandı";

/// Input of `cad.zoning.legend` v1: the legend's top left at `at`, on `layerId`, its text `height` paper millimetres
/// high (absent: 2.5) at the drawing's scale. One undo step “İmar planı lejandı”.
///
/// The layout in the text's height `H`: the title (“LEJANT”) `1.2H` high at `at`; then, top down from `2.4H` below
/// `at`, a group's name on a line `3H` high (the text `H` high at `at`'s left, level with the line's middle `H` below
/// its top) and each use on a line `9H` high: its swatch `8H` wide and `7H` high from the line's top, drawn in the
/// use's area symbol at the plan's level (an MPYY symbol's mark fits inside; outline only for a use without one), and
/// its name `9H` right of `at`, level with the swatch's middle. The groups and their uses come in the legend's order (the symbol library's); the uses without a symbol
/// after them, in the profile's order, under “Diğer”; a code the profile does not know last, written as it is.
///
/// Refusals, in this order: `not_finite` (`at`, then the height), `invalid_height` (not above 0 or above 50 mm),
/// `invalid_revision`, `revision_conflict` (status `conflict`), `no_plan_areas` (no decision area carries a use), the
/// layer's as every create command's (`layer_not_found`, `not_a_layer`, `layer_locked`), then `layer_locked` again for
/// an old legend's object on a locked layer (nothing is taken away nor drawn). Warnings: `layer_hidden`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningLegend {
    /// The legend's top left corner.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub at: Vec2,
    /// The layer it goes on, a layer's id.
    pub layer_id: String,
    /// Its text's height on paper, millimetres, above 0 and at most 50; absent: 2.5.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub height: Option<f64>,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// One use of a zoning legend, top down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningLegendRow {
    /// The use's code (`Kullanim`).
    pub code: String,
    /// Its name as the legend writes it.
    pub label: String,
    /// The MPYY legend group it stands under.
    pub group: String,
    /// Its area symbol at the plan's level; absent: none, the swatch is its outline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// How many decision areas carry it.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub areas: u32,
    /// Their area, m², as drawn.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub area: f64,
}

/// Plan of `cad.zoning.legend` v1: the rows, the objects execute would draw and the old legend's objects it would take
/// away.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningLegendPlan {
    pub rows: Vec<ZoningLegendRow>,
    pub objects: Vec<NewObject>,
    /// The old legend's objects, by their persistent ids.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub removed: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Output of `cad.zoning.legend` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningLegendMade {
    pub rows: Vec<ZoningLegendRow>,
    /// The objects drawn, by persistent id.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub created: Vec<String>,
    /// The old legend's objects taken away.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub removed: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
