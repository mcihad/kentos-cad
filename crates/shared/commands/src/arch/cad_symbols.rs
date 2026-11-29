//! Mimari işaretler (docs/adr/0721): `cad.north.create` (Kuzey oku), KentOS's library north arrow placed turned to the
//! plan's, the true or a given north; `cad.revisions.mark` (Revizyon işaretle), a revision cloud and its delta with
//! the revision's number in one step; `cad.legends.materials` (Malzeme lejandı), a legend of the materials the walls
//! are drawn with, each one's hatch beside its name, made again in its place when the walls change;
//! `cad.legends.colors` (Renk planı lejandı, docs/adr/8176 §3.3), the colour plan's legend of a storey's rooms;
//! `cad.arch.escapes` (Kaçış yolları, docs/adr/8035 §2), the escape walks the fire rules measure, drawn;
//! `cad.arch.shadows` (Gölge, docs/adr/8177 §3), the building's shadow on the ground at hours of a day.

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};
use crate::{BlockDefinition, BlockId, Entity, NewObject, Vec2};

/// The command's name.
pub const CAD_NORTH_CREATE: &str = "cad.north.create";
/// Its version.
pub const CAD_NORTH_CREATE_VERSION: u32 = 1;
/// The command's name.
pub const CAD_REVISIONS_MARK: &str = "cad.revisions.mark";
/// Its version.
pub const CAD_REVISIONS_MARK_VERSION: u32 = 1;
/// The command's name.
pub const CAD_LEGENDS_MATERIALS: &str = "cad.legends.materials";
/// Its version.
pub const CAD_LEGENDS_MATERIALS_VERSION: u32 = 1;
/// The command's name.
pub const CAD_LEGENDS_COLORS: &str = "cad.legends.colors";
/// Its version.
pub const CAD_LEGENDS_COLORS_VERSION: u32 = 1;
/// The command's name.
pub const CAD_ARCH_ESCAPES: &str = "cad.arch.escapes";
/// Its version.
pub const CAD_ARCH_ESCAPES_VERSION: u32 = 1;
/// The command's name.
pub const CAD_ARCH_SHADOWS: &str = "cad.arch.shadows";
/// Its version.
pub const CAD_ARCH_SHADOWS_VERSION: u32 = 1;
/// The attribute a shadow's objects carry (its value the time, `12:00`): what a new drawing takes away.
pub const SHADOW_MARK_ATTR: &str = "Gölge";
/// The attribute the escape walks' marks carry (its value the walk's measure words): what a new drawing takes away.
pub const ESCAPE_MARK_ATTR: &str = "Kaçış";
/// The attribute a colour plan legend's objects carry (its value the part: `başlık`, a row's words, `toplam`): what a
/// new legend takes away.
pub const COLOR_LEGEND_ATTR: &str = "Renk planı";

/// The block a north arrow is: the drawing's own of this name, else KentOS's library's (docs/adr/0721 §3).
pub const NORTH_BLOCK: &str = "Kuzey oku";
/// The block a material legend is made as (docs/adr/0721 §5).
pub const LEGEND_BLOCK: &str = "Malzeme lejandı";
/// The block a revision's delta is (docs/adr/0721 §4), its number the attribute [`REVISION_TAG`].
pub const REVISION_BLOCK: &str = "Revizyon";
/// The delta's attribute that shows the revision's number.
pub const REVISION_TAG: &str = "REV";
/// The delta's data its date and description are written as, the Revizyon listesi's further columns.
pub const REVISION_DATE: &str = "Tarih";
pub const REVISION_DESCRIPTION: &str = "Açıklama";
pub const REVISION_DATA: [&str; 2] = [REVISION_DATE, REVISION_DESCRIPTION];
/// A delta's size across on paper when none is given, millimetres.
pub const REVISION_SIZE: f64 = 6.0;
/// The most characters a revision's number, date and description may have.
pub const MAX_REVISION_NUMBER: usize = 16;
pub const MAX_REVISION_DATE: usize = 32;
pub const MAX_REVISION_DESCRIPTION: usize = 240;
/// A north arrow's size across on paper when none is given, millimetres.
pub const NORTH_SIZE: f64 = 15.0;
/// The most a north arrow may be across on paper, millimetres.
pub const MAX_NORTH_SIZE: f64 = 200.0;

/// Where a north arrow points (docs/adr/0721 §3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum NorthDirection {
    /// The plan's north: the drawing's up (+Y), grid north in a projected system (the project's north).
    #[default]
    Plan,
    /// True north at the arrow: the meridian through it, from the project's coordinate system (a transverse
    /// Mercator's meridian convergence; a local system on one, turned by its plane).
    True,
    /// A north turned off the drawing's up by `angle`, counter-clockwise (a project drawn square to its site).
    Angle {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
        angle: f64,
    },
}

impl NorthDirection {
    /// Whether it is the plan's (written as no field).
    pub fn is_plan(&self) -> bool {
        *self == NorthDirection::Plan
    }
}

/// Input of `cad.north.create` v1 (“Kuzey oku”, docs/adr/0721 §3): the north arrow placed at `at` on `layerId`,
/// turned to `north`, `size` paper millimetres across (east to west, unturned) at the drawing's scale. It is the
/// drawing's own block “Kuzey oku” when it has one; else KentOS's library's, added in the same step. One undo step
/// “Kuzey oku”.
///
/// Refusals, in this order: `not_finite` (`at`, then the angle, then the size), `invalid_scale` (a size not above 0
/// or above 200 mm), `invalid_revision`, `revision_conflict` (status `conflict`), `no_true_north` (true north asked
/// in a project whose system has no meridian: a local project, or one the point is outside), then the layer's as
/// every create command's (`layer_not_found`, `not_a_layer`, `layer_locked`). Warnings: `layer_hidden`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NorthCreate {
    /// Where the arrow's base point goes: its circle's centre.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub at: Vec2,
    /// The layer it goes on, a layer's id.
    pub layer_id: String,
    /// Where it points; absent: the plan's north.
    #[serde(default, skip_serializing_if = "NorthDirection::is_plan")]
    pub north: NorthDirection,
    /// Its size across on paper, millimetres, above 0 and at most 200; absent: 15.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub size: Option<f64>,
    /// Its own colour (absent: its layer's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output of `cad.north.create` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct NorthCreated {
    /// The insert's persistent id.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub uid: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "id")))]
    pub id: u32,
    /// The block placed.
    pub block: BlockId,
    /// The library's block was added in this step (the drawing had none of the name).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub added: bool,
    /// The arrow's turn, counter-clockwise from the drawing's up.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
    pub rotation: f64,
    /// True north's angle from the plan's north at `at`, counter-clockwise (the meridian convergence); `true` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
    pub convergence: Option<f64>,
    pub revision: String,
}

/// Plan of `cad.north.create` v1: what execute would write.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct NorthPlan {
    /// The insert, `id` 0.
    pub insert: Entity,
    /// The library's definition execute would add (absent: the drawing's own is placed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<BlockDefinition>,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
    pub rotation: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
    pub convergence: Option<f64>,
    pub revision: String,
}

/// Input of `cad.revisions.mark` v1 (“Revizyon işaretle”, docs/adr/0721 §4): a revision cloud round `frame` (as
/// `cad.revcloud.create` draws it, its arcs `arc` long) and its delta, KentOS's library block “Revizyon” (the
/// drawing's own when it has one), `size` paper millimetres across at the drawing's scale, at `at` (absent: off the
/// cloud's top right corner, out by half an arc and half the delta). The revision's `number` is the delta's `REV`
/// and the cloud's attribute `Revizyon`; `date` and `description`, when given, both objects' `Tarih` and
/// `Açıklama` (a Blok çizelgesi of “Revizyon” by `REV` lists the revisions). One undo step “Revizyon”.
///
/// Refusals, in this order: `invalid_mark` (the number blank, edged with spaces, with control characters or longer
/// than 16; a date longer than 32; a description longer than 240), `not_finite` (`at`, then the size), `invalid_scale`
/// (a size not above 0 or above 100 mm), then `cad.revcloud.create`'s for the frame and the arcs, the expected
/// revision and the layer. Warnings: `layer_hidden`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RevisionsMark {
    pub layer_id: String,
    pub frame: crate::RevcloudFrame,
    /// The arcs' chord, in the drawing's length (m), above zero.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub arc: f64,
    /// The revision's number or letter: 1, A, B2.
    pub number: String,
    /// Its date, as written (absent: none).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// What changed (absent: none).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Where the delta's centre goes; absent: off the cloud's top right corner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub at: Option<Vec2>,
    /// The delta's size across on paper, millimetres, above 0 and at most 100; absent: 6.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub size: Option<f64>,
    /// Both objects' own colour (absent: their layer's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The cloud's own line weight, paper millimetres (absent: its layer's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(range(min = 0.0, max = 100.0)))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub line_weight: Option<f64>,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output of `cad.revisions.mark` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct RevisionMarked {
    /// The cloud's persistent id and slot.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub cloud: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "id")))]
    pub cloud_id: u32,
    /// The delta's persistent id and slot.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub tag: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "id")))]
    pub tag_id: u32,
    /// The delta's block.
    pub block: BlockId,
    /// The library's block was added in this step.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub added: bool,
    pub revision: String,
}

/// Plan of `cad.revisions.mark` v1: what execute would write.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct RevisionPlan {
    /// The cloud, `id` 0.
    pub cloud: Entity,
    /// The delta, `id` 0.
    pub tag: Entity,
    /// The library's definition execute would add (absent: the drawing's own is placed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<BlockDefinition>,
    pub revision: String,
}

/// Input of `cad.legends.materials` v1 (“Malzeme lejandı”, docs/adr/0721 §5): a legend of the materials the walls are
/// drawn with: a row for each component of theirs (in the drawing's order, left face first) that differs from the
/// rows before in its name or its hatch, its swatch hatched as the component and its name (its material, else its
/// own name) beside. Made as the block “Malzeme lejandı”, `height` paper millimetres its text, at the drawing's
/// scale: a legend the drawing has is made again in its place (every insert of it follows); `at` places one more.
/// One undo step “Malzeme lejandı”.
///
/// Refusals, in this order: `not_finite` (`at`, then the height), `invalid_height` (not above 0 or above 50 mm),
/// `invalid_revision`, `revision_conflict` (status `conflict`), `no_materials` (no wall with a component), `no_legend`
/// (no `at` and no legend to make again), then, with `at`, the layer's as every create command's
/// (`layer_not_found`, `not_a_layer`, `layer_locked`). Warnings: `layer_hidden`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LegendsMaterials {
    /// Where a new insert's top left corner goes; absent: the legend is only made again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub at: Option<Vec2>,
    /// The layer a new insert goes on, a layer's id (read with `at`).
    pub layer_id: String,
    /// Its text's height on paper, millimetres, above 0 and at most 50; absent: 2.5.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub height: Option<f64>,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// One row of a material legend.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LegendMaterial {
    /// Its name: the component's material, else its own name.
    pub name: String,
    /// Its hatch pattern's name (absent: none, an empty swatch).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// The project material it is (docs/adr/0785), by its id; absent: a text material.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
    /// How many walls have it.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub walls: u32,
}

/// Plan of `cad.legends.materials` v1: the rows, the block as execute would write it and the new insert (`id` 0).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LegendPlan {
    pub materials: Vec<LegendMaterial>,
    pub block: BlockDefinition,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub remade: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub insert: Option<Entity>,
    pub revision: String,
}

/// Output of `cad.legends.materials` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LegendMade {
    /// The rows, top down.
    pub materials: Vec<LegendMaterial>,
    /// The legend's block.
    pub block: BlockId,
    /// The block was made again (the drawing had it); false: added.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub remade: bool,
    /// The new insert's persistent id, with `at`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub uid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "id")))]
    pub id: Option<u32>,
    pub revision: String,
}

/// Input of `cad.legends.colors` v1 (“Renk planı lejandı”, docs/adr/8176 §3.3): the colour plan's legend of the rooms
/// on `level` (absent: every room), its top left at `at`, on `layerId`, as plain objects that carry the attribute
/// “Renk planı”. The legend the drawing has is taken away first: one legend in the drawing, as the plan shows one
/// storey at a time. One undo step “Renk planı lejandı”.
///
/// The layout in the text's height `H` (`height` paper millimetres at the drawing's scale): the title `1.2H` high
/// (“Mahal renk planı: <scheme>”, the storey's name in brackets); row `i`'s swatch `4H` wide and `2H` high, its top
/// `2.4H + 3H·i` below `at`, filled in the row's colour (a row without one, its outline only); its words (“Oturma —
/// 2 mahal, 36,40 m²”, the area by the display rule) `5H` right of `at`, level with the swatch's middle; then the
/// total's words a row below the last.
///
/// Refusals, in this order: `not_finite` (`at`, then the height), `invalid_height` (not above 0 or above 50 mm),
/// `invalid_revision`, `revision_conflict` (status `conflict`), `no_color_plan` (the project has no colour plan),
/// `level_not_found`, `no_spaces` (no room on the storey), the layer's as every create command's (`layer_not_found`,
/// `not_a_layer`, `layer_locked`), then `layer_locked` again for an old legend's object on a locked layer (nothing is
/// taken away nor drawn). Warnings: `layer_hidden`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LegendsColors {
    /// The legend's top left corner.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub at: Vec2,
    /// The layer it goes on, a layer's id.
    pub layer_id: String,
    /// The storey whose rooms it counts, a level's id; absent: every room.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    /// Its text's height on paper, millimetres, above 0 and at most 50; absent: 2.5.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub height: Option<f64>,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// One row of a colour plan legend, top down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ColorLegendRow {
    /// Its words: the group, the use as written, the unit (“D1 — Daire”), the common or outdoor areas.
    pub label: String,
    /// Its fill, `#RRGGBB`; absent: its rooms are not filled (a room in no unit).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// How many rooms it has.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub rooms: u32,
    /// Their area, m², as drawn.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub area: f64,
}

/// Plan of `cad.legends.colors` v1: the rows, the objects execute would draw and the old legend's objects it would
/// take away.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ColorLegendPlan {
    pub rows: Vec<ColorLegendRow>,
    pub objects: Vec<NewObject>,
    /// The old legend's objects, by their persistent ids.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
    pub revision: String,
}

/// Output of `cad.legends.colors` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ColorLegendMade {
    pub rows: Vec<ColorLegendRow>,
    /// The legend's objects, by their persistent ids, in the order they were drawn.
    pub created: Vec<String>,
    /// The old legend's objects taken away.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
    pub revision: String,
}

/// Input of `cad.arch.escapes` v1 (“Kaçış yolları”, docs/adr/8035 §2): the escape walks Mimari denetim's fire rules
/// measure (`fire_audit`: BYKHY 32/4, 32/6, 4/i, 48/2, 48/4) on `level` (absent: every storey's), drawn on `layerId`
/// as plain marks that carry the attribute “Kaçış”. The marks the drawing has, every storey's, are taken away first:
/// the plan shows one storey's walks at a time. One undo step “Kaçış yolları”.
///
/// Each walk, in the text's height `H` (2.5 mm on paper at the drawing's scale): its path from the room's farthest
/// point (40 cm in from its walls) to its exit, an arrowhead at the exit (two strokes `1.4H` long, 25° off the last
/// leg) and over its start, `0.5H` up, what it measured against its limit (“tek yön 28,07 m > 15,00 m”; a walk the
/// regulation does not ask, its length alone), its bottom right when the walk leaves to the west, else its bottom
/// left; red (`#d32f2f`) when it breaks its limit, green (`#2e7d32`) when it keeps it, grey (`#757575`) when none is
/// asked. A storey without a walk draws nothing (its old marks still go).
///
/// Refusals, in this order: `invalid_revision`, `revision_conflict` (status `conflict`), `level_not_found`, the
/// layer's as every create command's (`layer_not_found`, `not_a_layer`, `layer_locked`), then `layer_locked` for an
/// old mark on a locked layer (nothing taken away nor drawn). Warnings: `layer_hidden`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArchEscapes {
    /// The layer the marks go on, a layer's id.
    pub layer_id: String,
    /// The storey whose walks are drawn, a level's id; absent: every storey's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// One escape walk as drawn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EscapeWalk {
    /// The storey it is on, a level's id; absent: a drawing without storeys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    /// What it measures: “tek yön”, “tek yönlü kısım”, “iki yön”, “çıkmaz koridor”, “daire içi”.
    pub kind: String,
    /// Its words on the plan.
    pub text: String,
    /// Its length, m.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub length: f64,
    /// What is held against its limit, m (the one-way part, or the whole).
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub measure: f64,
    /// Its limit, m; absent: the regulation does not ask it (BYKHY 48/1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub limit: Option<f64>,
    /// It breaks its limit.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub over: bool,
}

/// Plan of `cad.arch.escapes` v1: the walks, the marks execute would draw and the old marks it would take away.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EscapesPlan {
    pub walks: Vec<EscapeWalk>,
    pub objects: Vec<NewObject>,
    /// The old marks, by their persistent ids.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
    pub revision: String,
}

/// Output of `cad.arch.escapes` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EscapesDrawn {
    pub walks: Vec<EscapeWalk>,
    /// The marks, by their persistent ids, in the order they were drawn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub created: Vec<String>,
    /// The old marks taken away.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
    pub revision: String,
}

/// Input of `cad.arch.shadows` v1 (“Gölge”, docs/adr/8177 §3): the building's shadow on the ground at ±0.00 on `day`
/// `month` at each of `hours` (clock times of the time zone UTC+`zone`), drawn on `layerId` as plain objects that
/// carry the attribute “Gölge”. The sun is reckoned by NOAA's general solar position formulas at the building's place:
/// the project's coordinate system's latitude and longitude at the middle of its walls, else `latitude` and
/// `longitude`; true north the model's (the system's, else the drawing's north arrows), else the plan's. The day is
/// counted in a year whose February has 29 days. Every solid of the section model above the ground is swept along the
/// sun's rays down to it; their union, less the ground the building stands on, is an hour's shadow. An hour whose sun
/// is no more than 0.5° over the horizon has none. The old shadows go first. One undo step “Gölge”.
///
/// Drawn: one hour, each area filled with a light hatch (lines 45° apart by 3 mm on paper) under its outline; several,
/// each area's outline; and each hour's time at its tip, the point farthest down the sun's rays.
///
/// Refusals, in this order: `not_finite` (`hours[i]`, `zone`, `latitude`, `longitude`), `invalid_input` (a day the
/// month has not, a month outside 1–12, no hour or more than 24, an hour outside 0–24, a zone outside −12–+14, a
/// latitude outside ±90°, a longitude outside ±180°, one of the two without the other), `invalid_revision`,
/// `revision_conflict` (status `conflict`), `no_building` (no wall), `location_missing` (status `needs_input`: no
/// coordinate system places the building and no latitude and longitude given), the layer's as every create command's,
/// `layer_locked` for an old shadow on a locked layer, `no_shadow` (no hour's sun up or no shadow). Warnings:
/// `layer_hidden`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArchShadows {
    /// The layer the shadows go on, a layer's id.
    pub layer_id: String,
    /// The day of the month, 1–31.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub day: u32,
    /// The month, 1–12.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub month: u32,
    /// The clock times, hours (9.5 is 09:30), 0–24; one to twenty-four of them.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "h")))]
    pub hours: Vec<f64>,
    /// The time zone, hours east of UTC; absent: 3 (Türkiye).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "h")))]
    pub zone: Option<f64>,
    /// The building's latitude, degrees north, when the project's coordinate system does not place it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub latitude: Option<f64>,
    /// Its longitude, degrees east.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub longitude: Option<f64>,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// One hour of a shadow drawing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ShadowHour {
    /// Its time as drawn: `09:00`.
    pub time: String,
    /// The sun's azimuth, degrees clockwise from true north.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "azimuth-deg")))]
    pub azimuth: f64,
    /// The sun's elevation over the horizon, degrees.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub elevation: f64,
    /// The shadow's area on the ground, m²; 0 for an hour not drawn.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub area: f64,
    /// Drawn: the sun over 0.5° and a shadow cast.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drawn: bool,
}

/// Plan of `cad.arch.shadows` v1: the hours, the objects execute would draw, the old shadows it would take away and
/// what the place took for want of better.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ShadowsPlan {
    pub hours: Vec<ShadowHour>,
    pub objects: Vec<NewObject>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
    /// Where the place came from, in words (`konum projenin koordinat sisteminden`, `kuzey oku yok, …`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    pub revision: String,
}

/// Output of `cad.arch.shadows` v1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ShadowsDrawn {
    pub hours: Vec<ShadowHour>,
    /// The shadows' objects, by their persistent ids, in the order they were drawn.
    pub created: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    pub revision: String,
}
