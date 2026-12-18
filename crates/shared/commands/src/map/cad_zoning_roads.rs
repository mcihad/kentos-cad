//! A zoning plan drawn from its roads (docs/adr/9255): `cad.zoning.roads.create` (Yol) draws roads as their centre
//! lines and widths, and `cad.zoning.parts.set` (Plandaki yeri) gives objects already drawn their part in the plan: its
//! boundary, a road, a dividing line, an area drawn by hand. The blocks the roads leave are worked out in the same undo
//! step and follow them (the domain's plan_follow.rs); neither command writes a block.
//!
//! A plan's first road or part opens what the plan needs and the drawing lacks: the profile `imar-plani`'s layers and
//! fields, and the plan's settings (`settings.zoningPlan.design`) with the blocks on its decision layer. Nothing is
//! found by a layer's name: a road on any layer is a road.

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};
use crate::{Entity, PlanPart, Vec2};

/// The commands' names and versions.
pub const CAD_ZONING_ROADS_CREATE: &str = "cad.zoning.roads.create";
pub const CAD_ZONING_ROADS_CREATE_VERSION: u32 = 1;
pub const CAD_ZONING_PARTS_SET: &str = "cad.zoning.parts.set";
pub const CAD_ZONING_PARTS_SET_VERSION: u32 = 1;
pub const CAD_ZONING_ROADS_GRID: &str = "cad.zoning.roads.grid";
pub const CAD_ZONING_ROADS_GRID_VERSION: u32 = 1;
/// The longest a grid's block may be along or across, m: a larger one is taken for a mistake.
pub const MAX_GRID_BLOCK: f64 = 2000.0;
pub const CAD_ZONING_PARCELS_LAYOUT: &str = "cad.zoning.parcels.layout";
pub const CAD_ZONING_PARCELS_LAYOUT_VERSION: u32 = 1;
/// The most parcels a block is laid out in at once.
pub const MAX_LAYOUT_PARCELS: usize = 500;
pub const CAD_ZONING_ROADS_EDIT: &str = "cad.zoning.roads.edit";
pub const CAD_ZONING_ROADS_EDIT_VERSION: u32 = 1;
/// The least area of a parcel outside the plan's blocks, m², that counts it as cut by a road (a parcel drawn on its
/// block's edge leaves none).
pub const PARCEL_CUT_AREA: f64 = 0.01;
pub const CAD_ZONING_SETBACKS_DRAW: &str = "cad.zoning.setbacks.draw";
pub const CAD_ZONING_SETBACKS_DRAW_VERSION: u32 = 1;
/// The layer the setback lines go on, by its id.
pub const SETBACK_LAYER: &str = "yapi-yaklasma";
pub const CAD_ZONING_AREAS_ASSIGN: &str = "cad.zoning.areas.assign";
pub const CAD_ZONING_AREAS_ASSIGN_VERSION: u32 = 1;

/// The field a decision area's use is written in (the profile's `Kullanim`), and its list (`plan-kullanim`).
pub const ZONING_USE_FIELD: &str = "Kullanim";
pub const ZONING_USE_DOMAIN: &str = "plan-kullanim";

/// The most roads one call draws.
pub const MAX_ZONING_ROADS: usize = 1000;

/// A road's kind (the profile's `Tur`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ZoningRoadKind {
    /// Taşıt yolu.
    #[default]
    Tasit,
    /// Servis yolu.
    Servis,
    /// Yaya yolu: vehicles do not turn from it, the blocks' corners at it are not cut.
    Yaya,
    /// Bisiklet yolu: as a footpath.
    Bisiklet,
}

impl ZoningRoadKind {
    /// Every kind, in the contract's order.
    pub const ALL: [ZoningRoadKind; 4] = [
        ZoningRoadKind::Tasit,
        ZoningRoadKind::Servis,
        ZoningRoadKind::Yaya,
        ZoningRoadKind::Bisiklet,
    ];

    /// Its code, as the profile writes it in `Tur`.
    pub fn code(self) -> &'static str {
        match self {
            ZoningRoadKind::Tasit => "tasit",
            ZoningRoadKind::Servis => "servis",
            ZoningRoadKind::Yaya => "yaya",
            ZoningRoadKind::Bisiklet => "bisiklet",
        }
    }

    /// Its name in the interface.
    pub fn label(self) -> &'static str {
        match self {
            ZoningRoadKind::Tasit => "Taşıt yolu",
            ZoningRoadKind::Servis => "Servis yolu",
            ZoningRoadKind::Yaya => "Yaya yolu",
            ZoningRoadKind::Bisiklet => "Bisiklet yolu",
        }
    }

    /// The kind of a code; none for another word.
    pub fn of_code(code: &str) -> Option<ZoningRoadKind> {
        Self::ALL.into_iter().find(|k| k.code() == code)
    }

    /// The narrowest the spatial plans regulation lets it be in a development area, m (m.26/6-c: a traffic road 10 m,
    /// a footpath 3 m); none where it gives none.
    pub fn least_width(self) -> Option<f64> {
        match self {
            ZoningRoadKind::Tasit | ZoningRoadKind::Servis => Some(10.0),
            ZoningRoadKind::Yaya => Some(3.0),
            ZoningRoadKind::Bisiklet => None,
        }
    }
}

/// A road of the plan: its centre line and its values.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningRoad {
    /// Its centre line's vertices, at least two.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub pts: Vec<Vec2>,
    /// The bulge of the edge from each vertex (a polyline's); absent: straight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub bulges: Option<Vec<f64>>,
    /// A ring road: its last vertex joins its first.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub closed: bool,
    /// Its whole width between the blocks' edges, m.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub width: f64,
    #[serde(default)]
    pub kind: ZoningRoadKind,
    /// The radius of the turning circle at an end that meets nothing, m (a dead end's, MPYY m.26/6-ç); absent: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub turn: Option<f64>,
}

/// Input of `cad.zoning.roads.create` v1: roads of the zoning plan drawn as their centre lines, one undo step “Yol”;
/// the blocks they leave are worked out in the same step.
///
/// Refusals, in order: `invalid_input` (no road, too many, a road with fewer than two vertices or bulges not one per
/// vertex), `not_finite`, `plan_road_width` (a width not above 0 and at most 200 m, a turning circle's radius out of
/// that range), `invalid_revision`, `revision_conflict`, the layer's (`layer_not_found`, `not_a_layer`,
/// `layer_locked`), `slots_exhausted`. Warnings: `layer_hidden`; `plan_road_narrow` (a road narrower than the spatial
/// plans regulation's least in a development area: drawn all the same).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningRoadsCreate {
    /// The layer the roads go on. Absent: the plan's road layer, the profile `imar-plani`'s İmar planı › Yollar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    pub roads: Vec<ZoningRoad>,
    /// The layer each road's width sign goes on (İmar sembolü's Yol genişliği, bound to the road, at its middle along
    /// it), in the same step; absent: no signs (docs/adr/9255 §20).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sign_layer_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output of `cad.zoning.roads.create` v1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningRoadsCreated {
    /// The roads written, by persistent id, in the input's order.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "id")))]
    pub ids: Vec<u32>,
    /// The blocks the plan has with them.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub blocks: u32,
    /// The width signs placed, by persistent id, one a road.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub signs: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Plan of `cad.zoning.roads.create` v1: the roads execute would write (`id` 0) and the plan's blocks and edges with
/// them, as polygons; nothing is written (a tool's preview).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningRoadsCreatePlan {
    pub entities: Vec<Entity>,
    pub blocks: Vec<Entity>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<Entity>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Input of `cad.zoning.parts.set` v1: objects drawn given their part in the zoning plan (or none), one undo step
/// “Plandaki yeri”; the blocks are worked out again in the same step.
///
/// Refusals, in order: `no_entities`, `invalid_uid`, `entity_not_found`, `plan_part_derived` (a block or a road's edge:
/// the program works them out), `not_a_plan_part` (an object of a kind that cannot be the part), `not_finite`,
/// `plan_road_width` (a road without a width it can be drawn with), `invalid_revision`, `revision_conflict`,
/// `layer_locked` (every object on a locked layer; some: they are left out, said as a warning). Warnings:
/// `layer_locked`, `plan_road_narrow`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningPartsSet {
    /// The objects, by persistent id.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    /// Their part; absent: none, they are no part of the plan any more.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<PlanPart>,
    /// A road's width, m: written on every road given; a road that has none needs it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub width: Option<f64>,
    /// A road's kind; absent: a road keeps its own, one without takes `tasit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ZoningRoadKind>,
    /// A road's turning circle at its free ends, m; 0 takes it away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub turn: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output of `cad.zoning.parts.set` v1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningPartsSetDone {
    /// The objects changed, by persistent id, in the input's order.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    /// The blocks the plan has after it.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub blocks: u32,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Input of `cad.zoning.roads.grid` v1 (Yol ızgarası, docs/adr/9255 §17): a grid of the plan's roads over a rectangle,
/// written as `cad.zoning.roads.create` writes roads, one undo step “Yol ızgarası”; the blocks follow in the same step.
/// The rectangle's first side runs from `corner` to `along`, its other side `depth` metres to the left of it (negative:
/// to the right). The roads along the first side are `blockDepth + width` apart, the roads across it `blockLength +
/// crossWidth` apart, so every whole block is `blockLength` × `blockDepth` between the roads' edges. Without `edges`
/// the first road stands a block in from the rectangle's side (the plan's boundary is the outer blocks' edge) and a road
/// is drawn only where it lies wholly inside; with `edges` a road runs on every side of the rectangle too. Each road
/// runs the rectangle's whole length.
///
/// Refusals, in order: `not_finite`, `invalid_input` (the first side shorter than 1 m, a depth under 1 m, a block not
/// above 0 or longer than 2000 m, no road fitting, more than 1000 roads), `plan_road_width`, and then
/// `cad.zoning.roads.create`'s. Warnings: theirs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningRoadsGrid {
    /// The layer the roads go on. Absent: the plan's road layer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    /// The rectangle's first corner.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub corner: Vec2,
    /// The end of its first side: the grid's direction and length.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub along: Vec2,
    /// Its extent across the first side, m: positive to the left, negative to the right.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub depth: f64,
    /// Ada boyu: a block's length along the first side, between the roads' edges, m.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub block_length: f64,
    /// Ada derinliği: a block's depth across it, m.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub block_depth: f64,
    /// The width of the roads along the first side, m.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub width: f64,
    /// The width of the roads across it, m; absent: `width`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub cross_width: Option<f64>,
    #[serde(default)]
    pub kind: ZoningRoadKind,
    /// A road on each side of the rectangle too.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub edges: bool,
    /// The layer the roads' width signs go on, as `cad.zoning.roads.create`'s; absent: no signs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sign_layer_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// What a block's frontage left over when it is not a whole number of parcels becomes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ParcelRemainder {
    /// Shared out: every parcel as wide as the others, at least the frontage.
    #[default]
    Spread,
    /// The last parcel takes it.
    Last,
    /// A parcel of its own.
    Separate,
}

/// How a block is laid out (docs/adr/9255 §18, §51, §54).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ParcelMethod {
    /// Strips square to the front.
    #[default]
    Strips,
    /// The box method: the block halved across its rotated box of least area again and again until a piece is under
    /// twice `area`, each half keeping a road frontage of at least `frontage` (the cut turns a quarter when it would
    /// not; the piece stays whole when neither does). For large or irregular blocks.
    Box,
    /// The skeleton method (docs/adr/9255 §54): each edge facing a road gets its strip of the block's straight
    /// skeleton, a corner goes to the wider road and is squared, each strip is cut square to its front every
    /// `frontage`; every parcel faces a road. No `area`, `rows` or `front`.
    Skeleton,
}

/// Input of `cad.zoning.parcels.layout` v1 (Parsellere böl, docs/adr/9255 §18): a block of the zoning plan laid out in
/// parcels by strips square to its front, one undo step “Parsellere böl”. The front is an edge of the block's outer
/// ring (absent: its longest); the strips are `frontage` wide along it, cut square to it across the whole block; with
/// two rows the block is cut along the middle of its depth too, the back row facing the other side. The parcels go on
/// the parcel layer (opened in the step when the drawing lacks it) with the parcel's attributes, numbered from 1 from
/// the block's north-west, clockwise (AADHY m.21); the block's parcels of before are taken away in the same step.
///
/// Refusals, in order: `invalid_uid`, `entity_not_found`, `not_a_decision` (no block, area or decision polygon),
/// `not_finite`, `invalid_input` (a front edge the ring has not, a frontage not above 0 or longer than the front, an
/// area not above 0 or larger than a row of the block, rows other than 1 or 2, more than 500 parcels; the skeleton
/// method: an area, a block with holes, facing no road, or whose edge facing a road runs on in line with one that does
/// not), `invalid_revision`, `revision_conflict`, `layer_locked` (the parcel layer). Warning: `parcel_below_least` (parcels narrower or shallower than Planlı Alanlar İmar Yönetmeliği m.6's
/// least for the block's use, order and storeys; laid out all the same).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningParcelsLayout {
    /// The block, by persistent id.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub block: String,
    /// The front: the outer ring's edge from this vertex; absent: the longest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub front: Option<u32>,
    /// A parcel's width along the front (cephe), m; not read when `area` is given.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub frontage: f64,
    /// A parcel's area, m² (docs/adr/9255 §33): the strips are cut where the block's area before them reaches the
    /// parcels' areas (rows × area a strip), the remainder by `remainder`; absent: by `frontage`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m2")))]
    pub area: Option<f64>,
    /// One row, or two back to back.
    #[serde(default = "one_row")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub rows: u8,
    #[serde(default)]
    pub remainder: ParcelRemainder,
    /// The strips at an end of the block that faces a road are made wider by the front garden less the side garden
    /// (Planlı Alanlar İmar Yönetmeliği m.6/2: a corner parcel takes the front garden on its road side; docs/adr/9255
    /// §34); by the frontage only.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub corner_wider: bool,
    /// Strips (absent) or the box method (`box`: `area` the target, `frontage` the least road frontage, `front`,
    /// `rows`, `remainder` and `cornerWider` not read; docs/adr/9255 §51).
    #[serde(default, skip_serializing_if = "is_strips")]
    pub method: ParcelMethod,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

fn is_strips(m: &ParcelMethod) -> bool {
    *m == ParcelMethod::Strips
}

fn one_row() -> u8 {
    1
}

/// Output of `cad.zoning.parcels.layout` v1, and its plan (the parcels it would write, by number).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningParcelsLaidOut {
    /// The parcels written, by persistent id, in their numbers' order (none in a plan).
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    /// Their numbers.
    pub numbers: Vec<String>,
    /// Their areas, m².
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub areas: Vec<f64>,
    /// The numbers of those below the regulation's least.
    pub short: Vec<String>,
    /// The parcels of before taken away.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub removed: u32,
    /// The parcels as they would be written (a plan's; empty after execute).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<Entity>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Input of `cad.zoning.setbacks.draw` v1 (Yapı yaklaşma sınırı, docs/adr/9255 §19): each parcel's setback line drawn
/// inside it, one undo step “Yapı yaklaşma sınırı”. A parcel is an area of the parcel layer; a block given stands for its
/// parcels. An edge of the parcel facing a road (its middle half the road's width from the axis) is a front, an edge
/// facing away from the first front a rear, the others sides; the distances are the block's (`OnCekme`, `YanCekme`,
/// `ArkaCekme`), else Planlı Alanlar İmar Yönetmeliği m.23's (front 5 m; side and rear 3 m and 0,50 a storey above
/// 4); a bitişik block's sides are 0. The line is the parcel less those strips; it goes on the layer `yapi-yaklasma`
/// (opened in the step when the drawing lacks it), the parcel's lines of before taken away.
///
/// Refusals, in order: `no_entities`, `invalid_uid`, `entity_not_found`, `not_a_parcel` (neither a parcel nor a block),
/// `invalid_revision`, `revision_conflict`, `layer_locked` (the setback layer). Warnings: `setback_empty` (a parcel
/// too small for its setbacks: nothing drawn for it), `no_road_front` (a parcel facing no road: its longest edge taken
/// as its front).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningSetbacksDraw {
    /// Parcels or blocks, by persistent id.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// A parcel's setback: its building area against TAKS (PAİY 20/3: the smaller governs).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SetbackRow {
    /// The parcel, by persistent id, and its number.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub parcel: String,
    pub number: String,
    /// The area within the setback line, m².
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub buildable: f64,
    /// TAKS × the parcel's area, m²; none without TAKS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub taks_area: Option<f64>,
    /// Whether TAKS is the smaller.
    pub taks_governs: bool,
}

/// Output of `cad.zoning.setbacks.draw` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningSetbacksDrawn {
    /// The lines written, by persistent id, one a parcel with a building area, in the parcels' order.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    pub parcels: Vec<SetbackRow>,
    /// The lines of before taken away.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub removed: u32,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Input of `cad.zoning.areas.assign` v1 (Kullanım and Yapılaşma koşulu, docs/adr/9255 §12): blocks and areas of the
/// zoning plan given a use and building conditions, one undo step. Each value is written in the object's field of the
/// profile `imar-plani` (`Kullanim`, `Nizam`, `KatAdedi`, `Hmax`, `TAKS`, `KAKS`, `OnCekme`, `YanCekme`, `ArkaCekme`):
/// absent leaves the field as it is,
/// `null` takes it away. A use given also gives the object its MPYY area symbol at the plan's level (the project's kept
/// choice for the level and use first, then KentOS's table `catalog/v1/profiles/imar-plani-semboller.json`; none: no
/// symbol, said as a warning), so its fill is the regulation's; a use taken away takes the symbol too. A project whose
/// use list lacks the use takes the profile's uses it lacks in the same step.
///
/// Refusals, in order: `no_entities`, `invalid_uid`, `entity_not_found`, `nothing_to_set` (no value given),
/// `unknown_use` (a use not in the profile's list), `invalid_input` (a building order not in the profile's list, a
/// storey count that is not a whole number from 1 to 200, a TAKS not above 0 and at most 1, a KAKS not above 0 and at
/// most 50, a height not above 0 and at most 1000 m, a setback below 0 or above 100 m), `not_finite`, `invalid_revision`, `revision_conflict`, `layer_not_found` and
/// `layer_locked` (the signs' layer), `layer_locked` (every object on a locked layer; some: they are left out, said as a
/// warning), `not_a_decision` (an object that is not a block, an area drawn by hand or a polygon of the profile's
/// decision layer).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningAreasAssign {
    /// The blocks and areas, by persistent id.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    /// The use: a code of the profile's list (`gelisme-konut`, `park`, `ilkokul` …).
    #[serde(
        default,
        rename = "use",
        with = "crate::cad_properties::nullable",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<String>"))]
    pub usage: Option<Option<String>>,
    /// Yapı nizamı: a code of the profile's list (`A` ayrık, `I` ikiz, `B` bitişik, `BL` blok).
    #[serde(
        default,
        with = "crate::cad_properties::nullable",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<String>"))]
    pub order: Option<Option<String>>,
    /// Kat adedi.
    #[serde(
        default,
        with = "crate::cad_properties::nullable",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<u32>"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub floors: Option<Option<u32>>,
    /// Bina yüksekliği (Hmax, yençok), metres.
    #[serde(
        default,
        with = "crate::cad_properties::nullable",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<f64>"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub height: Option<Option<f64>>,
    /// TAKS: the base area over the parcel's.
    #[serde(
        default,
        with = "crate::cad_properties::nullable",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<f64>"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub taks: Option<Option<f64>>,
    /// KAKS (emsal): the floor area over the parcel's.
    #[serde(
        default,
        with = "crate::cad_properties::nullable",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<f64>"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub kaks: Option<Option<f64>>,
    /// Ön çekme (the front garden), metres; 0 allowed.
    #[serde(
        default,
        with = "crate::cad_properties::nullable",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<f64>"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub front: Option<Option<f64>>,
    /// Yan çekme, metres; 0 allowed (bitişik nizam).
    #[serde(
        default,
        with = "crate::cad_properties::nullable",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<f64>"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub side: Option<Option<f64>>,
    /// Arka çekme, metres; 0 allowed.
    #[serde(
        default,
        with = "crate::cad_properties::nullable",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<f64>"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub rear: Option<Option<f64>>,
    /// The layer the signs of the conditions given go on (Yerleşim for the order, storeys or front and side setbacks,
    /// TAKS/KAKS for either, Yençok for the height), bound to the object, one of each kind an object has none of yet, at
    /// its inner point; absent: no signs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sign_layer_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output of `cad.zoning.areas.assign` v1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningAreasAssigned {
    /// The objects changed, by persistent id, in the input's order; one whose values were already these is left out.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    /// The symbol each has after it, in the same order.
    pub symbols: Vec<Option<String>>,
    /// The signs placed, by persistent id.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub signs: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

// ── cad.zoning.roads.edit ─────────────────────────────────────────────────────────────────────────────────────

/// Input of `cad.zoning.roads.edit` v1 (Yol düzenle, docs/adr/9255 §22): the roads `uids` take a new width, kind or
/// turning circle (each absent: as it is; a turning circle of 0 takes it away), one undo step “Yol düzenle”. The
/// blocks follow at the step's end, as for a drawn road; the bound width signs take the new values. The parcels are
/// not laid out again: those the new width cuts into (more than [`PARCEL_CUT_AREA`] of theirs outside the plan's
/// blocks, where before there was not) are named with `parcels_cut`, and with `trimParcels` trimmed to the new blocks
/// (a parcel the road takes whole is left as it is, named).
///
/// Refusals, in this order: `no_entities`, `invalid_input` (no value given), `invalid_uid`, `entity_not_found`,
/// `not_a_plan_road`, `not_finite` and `plan_road_width` (the width, then the turning circle), `invalid_revision`,
/// `revision_conflict`, `layer_locked` (a road on a locked layer, or a parcel to trim on one: none is changed).
/// Warnings: `plan_road_narrow`, `parcels_cut`, `sidewalk_narrow` (a sidewalk under 2.25 m), `cycle_narrow` (a bicycle
/// lane under 1.30 m). The sidewalk, median and bicycle lane (docs/adr/9255 §46) are the road's attributes: two
/// sidewalks, the median and two lanes must leave a carriageway (else `plan_road_width`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningRoadsEdit {
    /// The roads, by persistent id.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    /// The width between the two block edges, m, above 0 and at most 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub width: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ZoningRoadKind>,
    /// The turning circle's radius at a free end, m; 0 takes it away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub turn: Option<f64>,
    /// The sidewalk on each side, m (`Kaldirim`); 0 takes it away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub sidewalk: Option<f64>,
    /// The median down the middle, m (`Refuj`); 0 takes it away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub median: Option<f64>,
    /// The bicycle lane on each side, m (`BisikletSeridi`); 0 takes it away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub cycle: Option<f64>,
    /// The parcels the new width cuts into are trimmed to the new blocks in the same step (the largest piece of each
    /// kept); absent or false: they are named only.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trim_parcels: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output of `cad.zoning.roads.edit` v1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningRoadsEdited {
    /// The roads changed, by persistent id, in the input's order.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    /// The blocks the plan has with them.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub blocks: u32,
    /// Of those, the ones whose outline changed.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub changed_blocks: u32,
    /// The parcels the new width cuts into, by persistent id, in the drawing's order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub parcels: Vec<String>,
    /// The parcels trimmed to the new blocks (`trimParcels`), by persistent id.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub trimmed: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Plan of `cad.zoning.roads.edit` v1: the roads as they would be, the plan's blocks with them (polygons), how many of
/// those change and the parcels cut; nothing is written (Yol düzenle's preview).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningRoadsEditPlan {
    pub entities: Vec<Entity>,
    pub blocks: Vec<Entity>,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub changed_blocks: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub parcels: Vec<String>,
    /// The parcels trimmed to the new blocks (`trimParcels`), by persistent id.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub trimmed: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
