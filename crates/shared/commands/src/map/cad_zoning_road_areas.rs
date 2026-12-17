//! `cad.zoning.roads.areas` v1 (Yol alanları, docs/adr/9255 §47): the closed areas of the plan's roads e-Plan asks for,
//! drawn from the roads' cross-section (`Kaldirim`, `Refuj`): every block's sidewalk round it and every road's median.
//! Each object carries the attribute “Yol alanı”; drawn again, the old areas are taken away first.

use serde::{Deserialize, Serialize};

use crate::NewObject;
#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};

pub const CAD_ZONING_ROADS_AREAS: &str = "cad.zoning.roads.areas";
pub const CAD_ZONING_ROADS_AREAS_VERSION: u32 = 1;
/// The attribute the road areas carry (`kaldırım`, `refüj`): what new areas take away.
pub const ZONING_ROAD_AREA_ATTR: &str = "Yol alanı";

/// Input of `cad.zoning.roads.areas` v1: the areas on `layerId`. One undo step “Yol alanları”.
///
/// - A block's sidewalk: each edge of the block that faces a road (half the road's width from its axis, to a
///   millimetre) moves out by that road's `Kaldirim`; an edge that faces none but lies within a road's band and its
///   sidewalk (a corner cut between two roads) by the widest such sidewalk; the others stay. Consecutive moved edges
///   meet where their lines cross (an arc stays an arc about its centre). The sidewalk is that ring less the block:
///   its pieces, each a closed area.
/// - A road's median: the band `Refuj` wide about its axis, less every other road's band (its width, its ends run on
///   by half the widest road): the median opens where a road meets or crosses it.
///
/// Rings run counter-clockwise from their lowest vertex (by x, then y), the sidewalks in the plan's order of blocks,
/// then the medians in the plan's order of roads. A plan whose roads have neither draws none, the old areas taken away
/// all the same.
///
/// Refusals, in this order: `invalid_revision`, `revision_conflict` (status `conflict`), `no_zoning_plan` (no road),
/// the layer's as every create command's (`layer_not_found`, `not_a_layer`, `layer_locked`), then `layer_locked` again
/// for an old area on a locked layer (nothing is taken away nor drawn). Warnings: `layer_hidden`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningRoadAreas {
    /// The layer the areas go on, a layer's id.
    pub layer_id: String,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Plan of `cad.zoning.roads.areas` v1: how many sidewalk and median areas, the objects execute would draw and the
/// old areas it would take away.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningRoadAreasPlan {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub sidewalks: u32,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub medians: u32,
    pub objects: Vec<NewObject>,
    /// The old areas, by their persistent ids.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub removed: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Output of `cad.zoning.roads.areas` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningRoadAreasMade {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub sidewalks: u32,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub medians: u32,
    /// The objects drawn, by persistent id.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub created: Vec<String>,
    /// The old areas taken away.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub removed: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
