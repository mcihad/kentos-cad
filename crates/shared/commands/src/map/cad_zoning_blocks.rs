//! `cad.zoning.blocks.define` v1 (Ada, docs/adr/9255 §29): a block (ada) of the zoning plan defined by hand: the region
//! the line work closes around a point, as `cad.entities.boundary` finds it, written on the plan's decision layer with
//! its number (`Ada`). There it is a decision area: Kullanım, Yapılaşma koşulu, Parsellere böl and the analysis work on
//! it as on a block the roads leave. The plan's layers are opened in the same step when the drawing lacks them.

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};
use crate::{Entity, TrimBoundaries, Vec2};

pub const CAD_ZONING_BLOCKS_DEFINE: &str = "cad.zoning.blocks.define";
pub const CAD_ZONING_BLOCKS_DEFINE_VERSION: u32 = 1;
/// A block's number, the attribute.
pub const BLOCK_NUMBER_FIELD: &str = "Ada";
/// The longest block number, characters.
pub const MAX_BLOCK_NUMBER: usize = 20;

/// Input of `cad.zoning.blocks.define` v1: the region around `at` becomes a block numbered `number` (absent: one more
/// than the largest number the plan's decision areas have, else 1). `boundaries` and `boundaryLayer` are
/// `cad.entities.boundary`'s: the line work that bounds the region. One undo step “Ada tanımla”.
///
/// Refusals, in this order: `invalid_input` (a number empty or over 20 characters), `not_finite` (`at`),
/// `already_a_block` (`at` inside a decision area), then `cad.entities.boundary`'s (`not_finite`, `no_entities`,
/// `invalid_uid`, `invalid_revision`, `revision_conflict`, `entity_not_found`, `layer_not_found`, `not_enclosed`) and
/// the decision layer's as every create command's (`not_a_layer`, `layer_locked`). Warnings: `layer_hidden`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningBlocksDefine {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub at: Vec2,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boundaries: Option<TrimBoundaries>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boundary_layer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output of `cad.zoning.blocks.define` v1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningBlockDefined {
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub uid: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "id")))]
    pub id: u32,
    pub number: String,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Plan of `cad.zoning.blocks.define` v1: the block as it would be written (`id` 0) and its number; nothing is written.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningBlockDefinePlan {
    pub entity: Entity,
    pub number: String,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

// ── cad.zoning.blocks.number ──────────────────────────────────────────────────────────────────────────────────

pub const CAD_ZONING_BLOCKS_NUMBER: &str = "cad.zoning.blocks.number";
pub const CAD_ZONING_BLOCKS_NUMBER_VERSION: u32 = 1;

/// Input of `cad.zoning.blocks.number` v1 (Adaları numarala, docs/adr/9255 §32): the blocks numbered as AADHY m.21
/// says, from the north-west of the area clockwise, continuing from the neighbourhood's last block number `after`
/// (0: from 1). The order: the blocks' centroids round the area-weighted centroid of them all, clockwise from the
/// block farthest north-west (the largest north minus east), equal directions the nearer first. `uids`: these
/// blocks only; absent: every decision area. One undo step “Adaları numarala”. The numbers are the plan's, not yet the
/// cadastre's (its follow-up sheet gives them, TKGM 2025/4 m.17).
///
/// Refusals, in this order: `no_entities`, `invalid_uid`, `entity_not_found`, `not_a_decision`, `no_plan_areas` (no
/// decision area), `invalid_revision`, `revision_conflict`, `layer_locked` (a block on a locked layer: none is
/// numbered).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningBlocksNumber {
    /// The neighbourhood's last block number; the first block takes the next.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub after: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// A block and the number it takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct BlockNumberRow {
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub uid: String,
    pub number: String,
}

/// Output (and plan) of `cad.zoning.blocks.number` v1: the blocks in their order with their numbers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningBlocksNumbered {
    pub blocks: Vec<BlockNumberRow>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
