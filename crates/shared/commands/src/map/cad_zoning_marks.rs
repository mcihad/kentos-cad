//! `cad.zoning.marks.write` v1 (Analizi çizime işaretle, docs/adr/9255 §43): the dwellings' areas the plan's
//! analysis leaves outside, marked in the drawing to stay: each one's outline and, inside it, what it lacks — every
//! walking distance it is beyond (“İlkokul 500 m dışında”) and a missing KAKS (“KAKS yok”). The analysis is
//! `cad.zoning.analysis`'s own: this command works nothing out again. Each object carries the attribute “Plan analizi”;
//! marked again, the old marks are taken away first.

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};
use crate::{NewObject, WalkingMeasure};

pub const CAD_ZONING_MARKS_WRITE: &str = "cad.zoning.marks.write";
pub const CAD_ZONING_MARKS_WRITE_VERSION: u32 = 1;
/// The attribute the marks carry: what new marks take away.
pub const ZONING_MARK_ATTR: &str = "Plan analizi";

/// Input of `cad.zoning.marks.write` v1: the marks on `layerId`, their text `height` paper millimetres high (absent:
/// 2.5) at the drawing's scale, the walking distances measured as `walking` says (absent: as the crow flies). One undo
/// step “Plan analizi işareti”.
///
/// Every dwellings' area `cad.zoning.analysis` names (a walking rule's `unserved`, `population.withoutFar`), in the
/// plan's order of decision areas, takes a closed line along each outer ring of its area, half the text's height inside
/// it (the ring itself when the area is too narrow), and its lines of text: one a walking rule it is beyond, in the
/// rules' order (“<label> <distance> m dışında”), then “KAKS yok” when it has none. The lines stand `1.5H` apart,
/// centred on the area's centroid (on its farthest point from its edges when the centroid is outside), the middle of
/// the lines there. A plan that leaves no area outside takes no mark, the old marks taken away all the same.
///
/// Refusals, in this order: `not_finite` (the height), `invalid_height` (not above 0 or above 50 mm), `invalid_revision`,
/// `revision_conflict` (status `conflict`), the analysis's (`no_plan_areas`), the layer's as every create command's
/// (`layer_not_found`, `not_a_layer`, `layer_locked`), then `layer_locked` again for an old mark on a locked layer
/// (nothing is taken away nor drawn). Warnings: `layer_hidden`, the analysis's `walking_no_roads`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningAnalysisMark {
    /// The layer the marks go on, a layer's id.
    pub layer_id: String,
    /// Their text's height on paper, millimetres, above 0 and at most 50; absent: 2.5.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub height: Option<f64>,
    /// How the walking distances are measured: as the crow flies (absent) or along the plan's roads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub walking: Option<WalkingMeasure>,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// One area marked: its persistent id and its lines of text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningMarkRow {
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub uid: String,
    pub lines: Vec<String>,
}

/// Plan of `cad.zoning.marks.write` v1: the areas, the objects execute would draw and the old marks it would take
/// away.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningAnalysisMarkPlan {
    pub marks: Vec<ZoningMarkRow>,
    pub objects: Vec<NewObject>,
    /// The old marks, by their persistent ids.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub removed: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Output of `cad.zoning.marks.write` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningAnalysisMarked {
    pub marks: Vec<ZoningMarkRow>,
    /// The objects drawn, by persistent id.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub created: Vec<String>,
    /// The old marks taken away.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub removed: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
