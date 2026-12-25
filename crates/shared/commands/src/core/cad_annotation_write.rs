//! Written annotations as one product command (docs/adr/0622 §9): Eğri boyunca yazı and Hızlı ölçü. The caller gives
//! the objects by persistent id and the options the user sets; the command lays the texts and dimensions out with the
//! shared core and writes them as `cad.entities.create` writes, one undo step named after the tool. The tools write
//! through it; Python and an agent ask the same.

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::REVISION_TEXT;
use crate::entity::Vec2;

/// Writes annotations.
pub const CAD_ANNOTATIONS_WRITE: &str = "cad.annotations.write";
pub const CAD_ANNOTATIONS_WRITE_VERSION: u32 = 1;

/// What is written.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AnnotationWork {
    /// Eğri boyunca yazı (docs/adr/0196 §4): `text` on the curve `id` (a line, an arc, a circle, a polyline's part, an
    /// area's ring or hole, an ellipse, a spline: the path nearest `at`), on the piece its letters take, `at` being
    /// what `align`'s share along says of it (its start, middle or end) and its share up where the letters stand
    /// (over, on or under the curve; bottom centre when none); the piece turned so that the text reads.
    Along {
        id: String,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        at: Vec2,
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        align: Option<crate::TextAlign>,
    },
    /// Hızlı ölçü (docs/adr/0147 §7): the straight edges of the lines, polylines and areas `ids` measured at once,
    /// an aligned dimension each, an arc length each arc; out of an area, into a hole, on `at`'s side of an open path,
    /// as far from the edges as `at` is (or `distance`); an edge two objects share once. The dimension style `style`
    /// by name (Standart when none) gives the look and, without `height`, the value's height; `mask` its background.
    Dimensions {
        ids: Vec<String>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        at: Vec2,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        distance: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        style: Option<String>,
        #[serde(default)]
        mask: bool,
    },
}

/// `cad.annotations.write`'s input: the work, the layer and the texts' look.
///
/// Refusals, in this order: `not_finite`, `invalid_uid`, `entity_not_found`, then the work's own (`invalid_input`,
/// `not_a_path`, `invalid_distance`, `nothing_derived` …), then `cad.entities.create`'s.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AnnotationsWrite {
    /// The layer written to; a standard layer the drawing lacks (`yazi` …) is opened in the same step.
    pub layer_id: String,
    pub work: AnnotationWork,
    /// The texts' paper height, mm (the project's for the kind when none); in the drawing it is this times the scale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub height: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<crate::TextFace>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub width_factor: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// What `cad.annotations.write` wrote.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AnnotationsWritten {
    /// The new objects' slots and persistent ids, in order.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "id")))]
    pub ids: Vec<u32>,
    pub uids: Vec<String>,
    /// The texts or the dimensions written.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub count: u32,
    /// The edges given that took no dimension.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub skipped: u32,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
