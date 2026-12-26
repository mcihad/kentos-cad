//! The selection as one explicit query (docs/adr/0275): a window, a crossing box, a
//! fence, a polygon, a circle, the closed shapes around a point, a click's candidates, every object, objects given
//! (Önceki seçim is the list the caller kept), their inverse, the objects like given ones; with the selection
//! filter's kinds and a list of layers. Every selection tool asks it, and Python and an agent ask the same. It reads
//! no selection, view or setting and writes nothing: the answer is the objects' persistent ids.
//!
//! Points, distances and radii are metres on the wire, x east (Y), y north (X), whatever unit the project shows
//! (docs/adr/0165 §2).

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};
use crate::entity::Vec2;
use crate::subref::SubPlace;

/// Selects objects by a region, a list or a likeness.
pub const CAD_ENTITIES_SELECT: &str = "cad.entities.select";
pub const CAD_ENTITIES_SELECT_VERSION: u32 = 1;

/// The most points a fence or a polygon takes, and the most objects a list.
pub const MAX_SELECT_ITEMS: usize = 100_000;

/// How a polygon selects (Çokgenle seç, docs/adr/0187 §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum PolygonSelectMode {
    /// İçindekiler: wholly inside.
    Inside,
    /// Kesişenler: inside or touching.
    Crossing,
    /// Dışındakiler: every object it does not touch.
    Outside,
}

/// What Benzerini seç compares (docs/adr/0187 §4): an object is like an example when it equals it in every
/// criterion that is on; none on: every object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SimilarCriteria {
    /// Tür: the kind, an insert's block too.
    pub kind: bool,
    /// Katman.
    pub layer: bool,
    /// Renk: the object's own colour (“by layer” is a value of its own).
    pub color: bool,
    /// Sembol: the object's own symbol.
    pub symbol: bool,
}

impl Default for SimilarCriteria {
    fn default() -> Self {
        Self {
            kind: true,
            layer: true,
            color: true,
            symbol: true,
        }
    }
}

/// Where the objects are, or which they are.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SelectRegion {
    /// Refine a geometric/list scope with CAD properties.
    /// Targets are drawing objects (inserts, not their definition members). Filters cannot be nested.
    Properties {
        source: Box<SelectRegion>,
        query: SelectProperties,
    },
    /// Pencere: wholly inside the box from `a` to `b` (an infinite line never is).
    Window {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        a: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        b: Vec2,
    },
    /// Kesişen: inside the box or touching it (an edge across it, a point of it inside, the box's middle in its
    /// area).
    Crossing {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        a: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        b: Vec2,
    },
    /// Çitle seç: what the open path crosses; a point, `tolerance` metres from it.
    Fence {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        points: Vec<Vec2>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        tolerance: f64,
    },
    /// Çokgenle seç: a simple ring's inside, crossing or outside.
    Polygon {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        points: Vec<Vec2>,
        mode: PolygonSelectMode,
    },
    /// Daireyle seç: wholly inside the circle, and with `crossing` touching it too.
    Circle {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        center: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        radius: f64,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        crossing: bool,
    },
    /// İçeren alanı seç: the closed shapes around the point, the smallest first.
    Containing {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        at: Vec2,
    },
    /// A click: what a click at `at` selects within `tolerance` metres, the most specific first (Sıradakini seç's
    /// candidates, docs/adr/0187 §1).
    Point {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        at: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        tolerance: f64,
    },
    /// Tümünü seç: every object shown.
    All,
    /// The objects given, those shown (Önceki seçim: the list the caller kept).
    Objects {
        #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
        uids: Vec<String>,
    },
    /// Seçimi ters çevir: every object shown but those given.
    Invert {
        #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
        uids: Vec<String>,
    },
    /// Benzerini seç: every object shown like one of those given.
    Similar {
        #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
        uids: Vec<String>,
        /// Absent: every criterion on.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        criteria: Option<SimilarCriteria>,
    },
}

/// All present criteria must match. Heights are real model metres. No drawing or selection is written.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SelectProperties {
    /// Optional picked block-piece path (zero-based definition indexes, as cad.entities.pick returns).
    /// Colour criteria inspect that piece through each placement; the result is the owning insert UID.
    /// Never edits a definition. Height criteria cannot be combined with this path.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub block_path: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub text_height_min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub text_height_max: Option<f64>,
    /// Own CAD colour (hex or palette token), or "byLayer" for no explicit colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assigned_color: Option<String>,
    /// CAD paint after layer inheritance, before theme palette conversion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub displayed_color: Option<String>,
    /// One property against a value (Hızlı seç, docs/adr/9508); an object without the property never passes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test: Option<PropertyTest>,
}

/// One property of an object against a value.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PropertyTest {
    pub property: TestedProperty,
    pub operator: TestOperator,
    /// A number's value as decimal text (metres, square metres, degrees, mm on paper for a line weight), a layer's
    /// id, a colour as `assignedColor`, a line type's name, a block's name, or the words; `byLayer` for a line type
    /// or weight of the layer's.
    pub value: String,
}

/// What of an object is tested.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum TestedProperty {
    Layer,
    Color,
    LineType,
    LineTypeScale,
    LineWeight,
    /// A path's length, an area's and a circle's perimeter.
    Length,
    /// A closed shape's area.
    Area,
    /// A circle's or an arc's radius.
    Radius,
    /// A text's words, a dimension's own ones, a leader's note.
    Text,
    /// A text's, a dimension's or a leader's height.
    Height,
    /// A text's or an insert's turn.
    Rotation,
    /// An insert's block, by name.
    Block,
}

impl TestedProperty {
    pub const ALL: [TestedProperty; 12] = [
        TestedProperty::Color,
        TestedProperty::Layer,
        TestedProperty::LineType,
        TestedProperty::LineTypeScale,
        TestedProperty::LineWeight,
        TestedProperty::Length,
        TestedProperty::Area,
        TestedProperty::Radius,
        TestedProperty::Text,
        TestedProperty::Height,
        TestedProperty::Rotation,
        TestedProperty::Block,
    ];

    /// Whether its value is a number, so that it can be over or under another.
    pub fn is_number(self) -> bool {
        matches!(
            self,
            TestedProperty::LineTypeScale
                | TestedProperty::LineWeight
                | TestedProperty::Length
                | TestedProperty::Area
                | TestedProperty::Radius
                | TestedProperty::Height
                | TestedProperty::Rotation
        )
    }
}

/// How the value is compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum TestOperator {
    /// The same; a number within a billionth of the value.
    Equal,
    NotEqual,
    /// Over it; numbers only.
    Greater,
    /// Under it; numbers only.
    Less,
    /// Words that hold the value, whatever the letters' case; words only.
    Contains,
}

/// A kind the selection filter holds (docs/adr/0187 §5): a NURBS curve is an Eğri (`spline`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum SelectKind {
    Point,
    Line,
    Polyline,
    Polygon,
    Circle,
    Arc,
    Ellipse,
    Spline,
    Xline,
    Ray,
    Text,
    Dimension,
    Hatch,
    Insert,
    Leader,
    Table,
    Image,
    /// Duvar (docs/adr/0339 §6).
    Wall,
    /// Açıklık: a door, a window or a bare opening (docs/adr/0341 §5).
    Opening,
    /// Mahal (docs/adr/0342 §5).
    Space,
    /// Aks, Kolon, Merdiven, Rampa (docs/adr/0343 §5).
    Grid,
    Column,
    Stair,
    Ramp,
    /// Etiket (docs/adr/0344 §5).
    Tag,
    /// Görünüm işareti (docs/adr/0345 §5).
    ViewMark,
    /// Döşeme, balkon, teras, şaft (docs/adr/0722); last, so a saved filter keeps its bits.
    Slab,
    /// Kiriş (docs/adr/8041 §1); after it for the same reason.
    Beam,
    /// Çatı (docs/adr/8044 §1); after it for the same reason.
    Roof,
    /// Korkuluk (docs/adr/8045 §3); after it for the same reason.
    Railing,
}

impl SelectKind {
    /// Every kind, in the filter's menu's order.
    pub const ALL: [SelectKind; 30] = [
        SelectKind::Point,
        SelectKind::Line,
        SelectKind::Polyline,
        SelectKind::Polygon,
        SelectKind::Circle,
        SelectKind::Arc,
        SelectKind::Ellipse,
        SelectKind::Spline,
        SelectKind::Xline,
        SelectKind::Ray,
        SelectKind::Text,
        SelectKind::Dimension,
        SelectKind::Hatch,
        SelectKind::Insert,
        SelectKind::Leader,
        SelectKind::Table,
        SelectKind::Image,
        SelectKind::Wall,
        SelectKind::Opening,
        SelectKind::Space,
        SelectKind::Grid,
        SelectKind::Column,
        SelectKind::Stair,
        SelectKind::Ramp,
        SelectKind::Tag,
        SelectKind::ViewMark,
        SelectKind::Slab,
        SelectKind::Beam,
        SelectKind::Roof,
        SelectKind::Railing,
    ];

    /// Its name on the wire, the entity kind's.
    pub fn name(self) -> &'static str {
        match self {
            SelectKind::Point => "point",
            SelectKind::Line => "line",
            SelectKind::Polyline => "polyline",
            SelectKind::Polygon => "polygon",
            SelectKind::Circle => "circle",
            SelectKind::Arc => "arc",
            SelectKind::Ellipse => "ellipse",
            SelectKind::Spline => "spline",
            SelectKind::Xline => "xline",
            SelectKind::Ray => "ray",
            SelectKind::Text => "text",
            SelectKind::Dimension => "dimension",
            SelectKind::Hatch => "hatch",
            SelectKind::Insert => "insert",
            SelectKind::Leader => "leader",
            SelectKind::Table => "table",
            SelectKind::Image => "image",
            SelectKind::Wall => "wall",
            SelectKind::Opening => "opening",
            SelectKind::Space => "space",
            SelectKind::Grid => "grid",
            SelectKind::Column => "column",
            SelectKind::Stair => "stair",
            SelectKind::Ramp => "ramp",
            SelectKind::Tag => "tag",
            SelectKind::ViewMark => "viewmark",
            SelectKind::Slab => "slab",
            SelectKind::Beam => "beam",
            SelectKind::Roof => "roof",
            SelectKind::Railing => "railing",
        }
    }
}

/// Input of `cad.entities.select` v1: the objects the region gives that pass the kinds and the layers, in the
/// region's order (the drawing's, the smallest first for `containing`, the most specific first for `point`).
/// Only objects shown count: a hidden layer's, and what a layer's filter or the time window leaves out, never;
/// a locked layer's do (a lock forbids editing, not selecting).
///
/// Refusals (`CommandError.code`), the region's in its fields' order, then the layers': `not_finite` (a point, a
/// tolerance, a radius), `too_many_points` (more than 100 000 points or objects), `too_few_points` (a fence of
/// fewer than two points), `too_few_corners` (a polygon of fewer than three), `invalid_ring` (a polygon crossing
/// itself or without area), `invalid_radius` (a circle's not above zero), `invalid_distance` (a tolerance below
/// zero), `invalid_uid`, `entity_not_found` (an object given), `no_objects` (Benzerini seç without an example),
/// `layer_not_found`, `not_a_layer` (a group in `layers`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntitiesSelect {
    /// Explicit paper viewport context; world coordinates and returned ids remain those of the one model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_scope: Option<crate::SheetModelScope>,
    pub region: SelectRegion,
    /// Seçim süzgeci: only these kinds; absent: every kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kinds: Option<Vec<SelectKind>>,
    /// Only on these layers (their ids); absent: every layer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<Vec<String>>,
}

/// What the kinds and the layers left out of the region's objects, and the objects given that are not shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SelectLeftOut {
    /// By the kinds (the selection filter).
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub kinds: u32,
    /// By the layers.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub layers: u32,
    /// Objects given (`objects`) that are not shown.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub hidden: u32,
}

/// Output of `cad.entities.select` v1, and its plan: the objects' persistent ids in the region's order, what was
/// left out, and the revision they were read at.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntitiesSelected {
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    pub left_out: SelectLeftOut,
    /// The document's revision the objects were read at, as decimal text.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// The objects a click falls on, each with its sub-object.
pub const CAD_ENTITIES_PICK: &str = "cad.entities.pick";
pub const CAD_ENTITIES_PICK_VERSION: u32 = 1;

/// Input of `cad.entities.pick` v1 (docs/adr/0276): what a click at `at` within `tolerance` metres can mean, the
/// most specific first (Sıradakini seç's candidates: points and edges by their distance, then the areas around it by
/// their size), each with the sub-object it falls on. Only objects shown count; `kinds` is the selection filter.
///
/// Refusals (`CommandError.code`), in this order: `not_finite` (`at`, the tolerance), `invalid_distance` (a
/// tolerance below zero).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntitiesPick {
    /// Explicit paper viewport; results keep original model identities.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_scope: Option<crate::SheetModelScope>,
    /// Where the click is.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub at: Vec2,
    /// How far from `at` an object may be, metres (a tool's is its pixels at the view's scale).
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub tolerance: f64,
    /// Seçim süzgeci: only these kinds; absent: every kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kinds: Option<Vec<SelectKind>>,
}

/// An object a click falls on and its sub-object.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct PickedEntity {
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub uid: String,
    /// The sub-object (docs/adr/0249, 0263): the object's nearest point within the tolerance (an end, a vertex, a
    /// point, an insertion point), else the nearest point of an edge or a curve (`along`); absent when the click is
    /// in the object's area or on a text's body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<SubPlace>,
    /// When the object is an insert, the piece inside it the place is on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub path: Vec<u32>,
}

/// Output of `cad.entities.pick` v1, and its plan: the objects the most specific first, what the kinds left out, the
/// revision.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntitiesPicked {
    pub picks: Vec<PickedEntity>,
    pub left_out: SelectLeftOut,
    /// The document's revision the objects were read at, as decimal text.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Session-only object visibility; never changes layers, saved files or geometry Undo.
pub const CAD_ENTITIES_ISOLATE: &str = "cad.entities.isolate";
pub const CAD_ENTITIES_ISOLATE_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EntitiesIsolate {
    pub action: IsolationAction,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum IsolationAction {
    /// Replace isolation with these drawing object UIDs. New objects remain visible.
    Isolate { uids: Vec<String> },
    /// Hide these drawing objects too; what is hidden already stays hidden, new objects remain visible.
    Hide { uids: Vec<String> },
    /// End isolation; existing layer filters, locks and visibility stay unchanged.
    End,
    /// Read the current session state.
    Query,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntitiesIsolated {
    pub active: bool,
    /// Live objects hidden by isolation alone.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub hidden: usize,
    /// Live objects passing isolation alone; layers and other visibility rules can still hide them.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub retained: usize,
}
