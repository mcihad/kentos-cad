//! `cad.site.set` v1 (“Parsel”, docs/adr/8032): a closed line or an area of the drawing made the site plan's parcel,
//! each of its edges given its kind, and what the site plan draws with it in one undo step: the setback line (yapı
//! yaklaşma sınırı, kept where it still stands) and, with `marks`, the site plan's marks (docs/adr/8032 §2: a distance
//! dimension for each edge the footprint stands apart from, ±0.00 in the footprint, its elevation under it) and the
//! projections' outlines (çıkma izdüşümü, PAİY 57/3, docs/adr/8155).

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};
use crate::{SiteEdge, SiteEdgeKind};

/// The command's name.
pub const CAD_SITE_SET: &str = "cad.site.set";
/// Its version.
pub const CAD_SITE_SET_VERSION: u32 = 1;
/// The attribute the site plan's marks carry (its value what the mark is): what a new drawing takes away.
pub const SITE_MARK_ATTR: &str = "Vaziyet";

/// Input of `cad.site.set` v1 (“Parsel”, docs/adr/8032): `parcel` (a closed line's or an area's persistent id) made the
/// site plan's parcel and `edges` its edges' kinds and own setbacks in the boundary's order (past the list a side
/// garden), the rest of the site plan (±0.00's elevation, the grounds) kept. One undo step “Parsel”; the project's
/// settings are no undo step (a project setting never is), the drawn objects are.
///
/// - **Setbacks (PAİY 23):** an edge's own, else its kind's: 5 m on a road or a public area, 3 m at the side and the
///   back with 0.50 m for each storey past four (none against a public area), none against a party wall. The storeys
///   (23/1-d): the heights of the storeys at and over ±0.00 summed and divided by three, a remainder over 2.50 m one
///   more.
/// - **The footprint:** the ground storey's rooms counted in the coverage, together; an edge's distance is its nearest
///   point (0 where it crosses).
/// - **The setback line:** the parcel less the points nearer to an edge than its setback, a dashed red (#d32f2f)
///   closed line labelled “Yapı yaklaşma sınırı” on `layerId`; one the site plan keeps where it still stands is kept.
/// - **Trees (23/6):** one for each whole 30 m² of the parcel outside the footprint.
/// - **Marks** (with `marks`, the default): the old marks (attribute “Vaziyet”) taken away; an aligned dimension from
///   the footprint's nearest point to each edge it stands apart from; ±0.00 as an elevation mark in the footprint's
///   upper middle, and with ±0.00's elevation “±0.00 = +1285.40” under it; each projection's outline, dashed.
/// - A project without a zoning takes the parcel's drawn area as its own.
///
/// Refusals, in this order: `invalid_uid` (`parcel`), `entity_not_found`, `not_a_parcel` (not a closed line or an
/// area), `not_finite` (a setback), `invalid_input` (a setback below 0, more edges than 1000), `invalid_revision`,
/// `revision_conflict` (status `conflict`), the layer's as every create command's, `layer_locked` for an old mark on a
/// locked layer, `no_envelope` (the setbacks leave the parcel no room). Warnings: `layer_hidden`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SiteSet {
    /// The parcel: a closed line's or an area's persistent id.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub parcel: String,
    /// Its edges' kinds and own setbacks, in the boundary's order; past the list a side garden.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<SiteEdge>,
    /// Whether the site plan's marks and the projections are drawn too; absent: they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marks: Option<bool>,
    /// The layer the setback line and the marks go on, a layer's id.
    pub layer_id: String,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// One parcel edge as the site plan reads it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SiteEdgeMeasure {
    #[serde(default)]
    pub kind: SiteEdgeKind,
    /// The garden distance it asks, m.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub required: f64,
    /// The nearest the footprint comes, m; absent: no footprint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub distance: Option<f64>,
    /// The footprint comes nearer than its distance.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub short: bool,
}

/// What `cad.site.set` v1 reads of the parcel: the plan's and the output's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SiteSetPlan {
    /// The parcel's drawn area, m².
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub area: f64,
    /// The storeys 23/1-d counts.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub floors: u32,
    /// The footprint's area, m².
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub footprint: f64,
    /// The trees 23/6 asks.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub trees: u32,
    pub edges: Vec<SiteEdgeMeasure>,
    /// The setback line's area, m².
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub envelope_area: f64,
    /// The old marks execute would take away, by their persistent ids.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
    pub revision: String,
}

/// Output of `cad.site.set` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SiteSetDone {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub area: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub floors: u32,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub footprint: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub trees: u32,
    pub edges: Vec<SiteEdgeMeasure>,
    /// The setback line, its persistent id.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub envelope: String,
    /// The objects drawn (the setback line when new, the marks), by their persistent ids.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub created: Vec<String>,
    /// The old marks taken away.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
    pub revision: String,
}
