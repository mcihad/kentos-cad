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
