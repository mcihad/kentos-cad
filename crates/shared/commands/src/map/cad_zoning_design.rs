//! `cad.zoning.design.set` v1 (Planın ayarları, docs/adr/9255 §25): how the project's zoning plan is worked out from its
//! roads, changed as one undo step: its corner rule (a ready one or the rule given), the floor area a person is given
//! and the district's projected population. A new corner rule works the blocks out again in the same step.

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::REVISION_TEXT;
use crate::{PlanCornerPreset, PlanCorners, PlanDesign};

pub const CAD_ZONING_DESIGN_SET: &str = "cad.zoning.design.set";
pub const CAD_ZONING_DESIGN_SET_VERSION: u32 = 1;

/// Input of `cad.zoning.design.set` v1: each value absent is kept. `preset` or `corners` gives the corner rule (not
/// both); `districtPopulation` 0 takes the district's population away (the plan's own then chooses EK-2's column).
///
/// Refusals, in this order: `invalid_input` (no value given; a preset and a rule both), `not_finite` (the person's
/// area), `invalid_plan_design` (a rule's step or measure or the person's area out of its range, the plan's own words),
/// `no_zoning_plan` (the project has no plan drawn from its roads), `invalid_revision`, `revision_conflict`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningDesignSet {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<PlanCornerPreset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corners: Option<PlanCorners>,
    /// The floor area a person is given, m², 5 to 500.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m2")))]
    pub person_area: Option<f64>,
    /// The district's projected population; 0 takes it away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub district_population: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output (and plan) of `cad.zoning.design.set` v1: the plan's settings after it, its blocks and how many of them a new
/// corner rule changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningDesignDone {
    pub design: PlanDesign,
    /// The ready corner rule the plan's is, if it is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<PlanCornerPreset>,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub blocks: u32,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub changed_blocks: u32,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
