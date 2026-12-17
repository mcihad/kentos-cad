//! `cad.zoning.analysis` v1 (Plan analizi, docs/adr/9255 §15): what a zoning plan gives, read from its decision areas
//! and written nowhere: the area of each use and group, the population and its densities, EK-2's standards against what
//! the plan sets aside, the green area a person has and its public share, the walking distances of MPYY m.12, the roads'
//! share and an estimate of the readjustment share. The rules are KentOS's table
//! `catalog/v1/profiles/imar-plani-analiz.json`; every number says what it is computed from.

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};

pub const CAD_ZONING_ANALYSIS: &str = "cad.zoning.analysis";
pub const CAD_ZONING_ANALYSIS_VERSION: u32 = 1;

// ── The rules ─────────────────────────────────────────────────────────────────────────────────────────────────

/// KentOS's rules of the analysis (`catalog/v1/profiles/imar-plani-analiz.json`), each from its source (the file's
/// `basis`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoningAnalysisRules {
    pub format: String,
    pub version: u32,
    pub profile: String,
    pub basis: String,
    /// The area table's groups, in the plan reports' order, each with its uses.
    pub groups: Vec<AnalysisGroupRule>,
    /// The uses that are roads: their areas join the roads the blocks leave.
    pub roads: Vec<String>,
    /// The uses dwellings are in, each with the share of its floor area that is dwellings.
    pub residential: Vec<ResidentialShare>,
    /// EK-2's population columns, in order.
    pub columns: Vec<StandardColumn>,
    /// EK-2's rows: m² a person by column, and the uses that count.
    pub standards: Vec<StandardRule>,
    pub green: GreenRule,
    pub walking: Vec<WalkingRule>,
    pub dop: DopRule,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnalysisGroupRule {
    pub id: String,
    pub label: String,
    pub uses: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResidentialShare {
    #[serde(rename = "use")]
    pub usage: String,
    pub share: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StandardColumn {
    pub id: String,
    pub label: String,
    pub from: u32,
    #[serde(default)]
    pub to: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StandardRule {
    pub id: String,
    pub label: String,
    pub per_person: Vec<f64>,
    pub uses: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GreenRule {
    /// The standard of the district's green areas, and of the province's added ones.
    pub standard: String,
    pub province: String,
    /// The uses that are public and in the readjustment share (EK-2 note 9).
    pub public: Vec<String>,
    /// Their least share of the district's green.
    pub least: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WalkingRule {
    pub id: String,
    pub label: String,
    pub distance: f64,
    pub uses: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DopRule {
    pub most: f64,
    pub uses: Vec<String>,
}

/// KentOS's rules, as they ship.
pub fn builtin_zoning_analysis_rules() -> Option<ZoningAnalysisRules> {
    serde_json::from_str(include_str!(
        "../../../../../catalog/v1/profiles/imar-plani-analiz.json"
    ))
    .ok()
}

// ── The command ───────────────────────────────────────────────────────────────────────────────────────────────

/// Input of `cad.zoning.analysis` v1. Without ids the whole plan: the decision areas within its boundary (a boundary
/// part, else the profile's boundary layer's areas, else every decision area); with ids those areas, the roads and the
/// readjustment share left out.
///
/// Refusals: `invalid_uid`, `entity_not_found`, `not_a_decision` (an id of an object that is no decision area),
/// `not_finite` and `invalid_input` (a person's floor area not above 0 or above 1000 m², a district population of 0),
/// `no_plan_areas` (the drawing has no decision area).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningAnalysis {
    /// The blocks and areas analysed, by persistent id; absent: the whole plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Option<Vec<String>>,
    /// The floor area a person is given, m²; absent: the plan's (`settings.zoningPlan.design.personArea`, else 35).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub person_area: Option<f64>,
    /// The district's projected population, which chooses EK-2's column; absent: the plan's
    /// (`design.districtPopulation`), else the plan's own population, said as a warning.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub district_population: Option<u32>,
    /// How the walking distances are measured: as the crow flies (absent) or along the plan's roads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub walking: Option<WalkingMeasure>,
}

/// How a walking distance is measured (docs/adr/9255 §30).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum WalkingMeasure {
    /// From a dwellings' area's centroid straight to the facility's area.
    #[default]
    Straight,
    /// Into the plan's roads at their nearest point, along them, out to the facility's area from a road it fronts.
    Network,
}

impl WalkingMeasure {
    pub fn is_straight(&self) -> bool {
        *self == WalkingMeasure::Straight
    }
}

/// What is analysed: the whole plan or the areas given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum AnalysisScope {
    Plan,
    Selection,
}

/// A use's area.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AnalysisUseArea {
    /// The profile's code (`yol` for the roads).
    pub code: String,
    pub label: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub area: f64,
    /// Over the plan's area.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub share: f64,
    /// The decision areas it is in (the roads the blocks leave are none).
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub areas: u32,
}

/// A group of the area table, its uses in the profile's order (a use of no area left out).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AnalysisGroupArea {
    pub id: String,
    pub label: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub area: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub share: f64,
    pub uses: Vec<AnalysisUseArea>,
}

/// The population (MPYY gives no formula; the plan reports' way): Σ area × KAKS × the use's share of dwellings, over the
/// floor area a person is given. KAKS absent: TAKS × storeys (PAİY 5/6), else the area is not counted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AnalysisPopulation {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub people: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub person_area: f64,
    /// Σ area × KAKS × share: the dwellings' floor area.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub floor_area: f64,
    /// Σ area × share: the ground the dwellings have.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub residential_area: f64,
    /// People a hectare of that ground; none without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "density")))]
    pub net_density: Option<f64>,
    /// People a hectare of the plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "density")))]
    pub gross_density: Option<f64>,
    /// The dwellings' areas without KAKS (nor TAKS and storeys), by persistent id: not counted.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub without_far: Vec<String>,
}

/// Where EK-2's column came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum PopulationBasis {
    /// The district's projected population (EK-2 note 1).
    District,
    /// The plan's own: no district population was given.
    Plan,
}

/// A row of EK-2: required = people × m² a person; provided = the areas of its uses.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AnalysisStandardRow {
    pub id: String,
    pub label: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area-per-person")))]
    pub per_person: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub required: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub provided: f64,
    /// Provided − required: below 0 the plan is short.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub difference: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AnalysisStandards {
    /// EK-2's column, as the table writes it.
    pub column: String,
    /// The population that chose it.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub population: f64,
    pub basis: PopulationBasis,
    pub rows: Vec<AnalysisStandardRow>,
}

/// The district's green areas (EK-2 note 9): a person's share, and the public ones' share (at least 75 %).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AnalysisGreen {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub area: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area-per-person")))]
    pub per_person: Option<f64>,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub public_area: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub public_share: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_ok: Option<bool>,
    /// The province's added green (EK-2 note 10).
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub province_area: f64,
}

/// A facility's walking distance (MPYY m.12): the share of the dwellings' areas whose centroid lies within it of an area
/// of the facility, as the crow flies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AnalysisWalk {
    pub id: String,
    pub label: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub distance: f64,
    /// The facility's areas in the plan.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub facilities: u32,
    /// Over the dwellings' areas; none without dwellings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub served: Option<f64>,
    /// The dwellings' areas beyond it, by persistent id.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub unserved: Vec<String>,
}

/// An estimate of the readjustment share (AADHY m.14/2's uses and the roads over the plan's area; at most 45 %, 3194
/// m.18): the share itself is worked out from the parcels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AnalysisDop {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub area: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub share: f64,
    pub over: bool,
}

/// Output of `cad.zoning.analysis` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningAnalyzed {
    pub scope: AnalysisScope,
    /// The plan's level (`uip`, `nip` …).
    pub level: String,
    /// The plan's area (its boundary's), or the areas given.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub plan_area: f64,
    /// The decision areas counted.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub areas: u32,
    pub groups: Vec<AnalysisGroupArea>,
    /// The areas without a use.
    pub unassigned: AnalysisUseArea,
    /// The roads: the plan's area the decision areas leave, and the areas of a road's use; none for a selection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub road_share: Option<f64>,
    pub population: AnalysisPopulation,
    pub standards: AnalysisStandards,
    pub green: AnalysisGreen,
    pub walking: Vec<AnalysisWalk>,
    /// How the walking distances were measured; absent: as the crow flies.
    #[serde(default, skip_serializing_if = "WalkingMeasure::is_straight")]
    pub walking_measure: WalkingMeasure,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dop: Option<AnalysisDop>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rules parse; every use they name is the profile's, each use is in one group, every row has a value for each
    /// column (docs/adr/9255 §15).
    #[test]
    fn the_rules_name_the_profile_s_uses_each_in_one_group() {
        let rules = builtin_zoning_analysis_rules().expect("the rules read");
        let profile = crate::builtin_profile(crate::ZONING_PROFILE).expect("the profile");
        let codes: Vec<String> = profile
            .domains
            .iter()
            .find(|d| d.id == crate::ZONING_USE_DOMAIN)
            .and_then(|d| d.values.clone())
            .unwrap_or_default()
            .into_iter()
            .map(|v| v.code)
            .collect();
        let named = rules
            .groups
            .iter()
            .flat_map(|g| g.uses.iter())
            .chain(rules.roads.iter())
            .chain(rules.residential.iter().map(|r| &r.usage))
            .chain(rules.standards.iter().flat_map(|s| s.uses.iter()))
            .chain(rules.green.public.iter())
            .chain(rules.walking.iter().flat_map(|w| w.uses.iter()))
            .chain(rules.dop.uses.iter());
        for code in named {
            assert!(codes.contains(code), "{code} is no use of the profile");
        }
        for code in &codes {
            let groups = rules
                .groups
                .iter()
                .filter(|g| g.uses.contains(code))
                .count();
            assert_eq!(groups, 1, "{code} is in {groups} groups");
        }
        for s in &rules.standards {
            assert_eq!(s.per_person.len(), rules.columns.len(), "{}", s.id);
        }
        assert!(rules.standards.iter().any(|s| s.id == rules.green.standard));
        assert!(rules.standards.iter().any(|s| s.id == rules.green.province));
    }
}
