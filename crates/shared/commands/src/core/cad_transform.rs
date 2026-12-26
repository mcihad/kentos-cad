//! The modify commands of the product command catalog (docs/adr/0037,
//! 0047): objects named by their persistent ids moved, rotated, scaled,
//! mirrored or aligned, in place or as copies. The move, copy, rotate,
//! scale, mirror and align tools write through `cad.entities.transform`
//! (`crates/native/application`), which passes the shared cases in
//! `fixtures/commands/v1`.
//!
//! The transform is typed by what the tools ask for (a displacement, a
//! centre and an angle, a centre and a factor, the two points of an axis,
//! source and target points), not a matrix: the shared geometry core builds
//! the matrix from it on both platforms and moves every kind of object with
//! it (arcs stay counter-clockwise, mirrored text stays readable).

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};
use crate::entity::{Entity, Vec2};

/// Moves, rotates, scales or mirrors objects, in place or as copies.
pub const CAD_ENTITIES_TRANSFORM: &str = "cad.entities.transform";
pub const CAD_ENTITIES_TRANSFORM_VERSION: u32 = 1;

/// What a mirror does to the texts (docs/adr/0292): texts, multi-line texts, texts along a
/// curve, leaders' notes and tables.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum MirrorText {
    /// Okunur (MIRRTEXT = 0): in its mirrored place, reading upright; its alignment turned so that it fills that
    /// place.
    #[default]
    Readable,
    /// Aynalı (MIRRTEXT = 1 without reversed letters): it turns with the drawing, its baseline's image read
    /// backwards; upside down when that points west.
    Mirrored,
}

/// One transform of the plane: a similarity as the modify tools ask for it
/// (docs/adr/0037, 0047).
/// Coordinates are x east (Y), y north (X), in the
/// project's units (m), float64.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Transform {
    /// Move (taşı) by a displacement: `dx` east, `dy` north, and `dz` up (docs/adr/9407 §7, decision 34): every Z an
    /// object holds rises by it (a vertex's, a point's, a line's ends', a curve's points', a dimension's points', a
    /// kind in a plane its plane's); a missing Z stays missing. An object without any Z moves in plan and stays
    /// without; the answer counts them (`z_not_moved`). Absent or 0: the Zs stay.
    Move {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        dx: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        dy: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        dz: Option<f64>,
    },
    /// Rotate (döndür) about `center` by `angle` radians, counter-clockwise.
    Rotate {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        center: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
        angle: f64,
    },
    /// Scale (ölçekle) about `center` by `factor`, above zero.
    Scale {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        center: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        factor: f64,
    },
    /// Mirror (aynala) across the line through `a` and `b`, two different points. `text` is what becomes of the
    /// texts (docs/adr/0292): readable (the default) or mirrored. A text's words and a block's
    /// attribute values never change; a block's own texts and attributes always read upright.
    Mirror {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        a: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        b: Vec2,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<MirrorText>,
    },
    /// Align (hizala): `source` goes onto `target`. With a
    /// second pair (`source2` and `target2`, given together) the objects
    /// also turn about `source` so that the direction from `source` to
    /// `source2` lies along the one from `target` to `target2`, and with
    /// `scale` they are scaled about it so that the one length becomes the
    /// other. The second pair's points must lie apart from the first's;
    /// `scale` means nothing without a second pair.
    Align {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        source: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        target: Vec2,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        source2: Option<Vec2>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        target2: Option<Vec2>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        scale: Option<bool>,
    },
    /// Hizala ve dağıt (docs/adr/0194): each object moves on its own along
    /// one axis. The six alignments put its box's west side (`left`),
    /// middle (`center`) or east side (`right`) on the easting `at`, its
    /// north side (`top`), middle (`middle`) or south side (`bottom`) on
    /// the northing `at`; the two spreads (`horizontal`, `vertical`) keep
    /// the first and the last box by their middles and space the others
    /// at equal gaps between them, `at` not given. A box is the object's
    /// extent as the drawing measures it (an insert with its block's
    /// pieces, a text in the drawing's typeface).
    Arrange {
        mode: ArrangeMode,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        at: Option<f64>,
    },
}

/// What Hizala ve dağıt does (docs/adr/0194): six alignments and two spreads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ArrangeMode {
    Left,
    Center,
    Right,
    Top,
    Middle,
    Bottom,
    Horizontal,
    Vertical,
}

/// Input of `cad.entities.transform` v1: objects named by their persistent
/// ids (docs/adr/0014) moved by one transform as one undo step, in place or
/// as copies. The modify tools make the selection explicit here: they give the selected objects' ids; the command reads no
/// selection, layer or view.
///
/// In place, each object keeps its slot, its persistent id and every other
/// field; only its geometry changes. As copies, each new object takes every
/// field of its original (layer, colour, attributes, label, symbol) and a new
/// persistent id; the originals stay. The undo step is the tool's name:
/// “Taşı” (a move), “Kopyala” (a move as copies), “Döndür”, “Ölçekle”,
/// “Aynala”, “Hizala”; of an arrangement the mode's name (“Sola hizala”,
/// “Ortala”, “Sağa hizala”, “Üste hizala”, “Ortaya hizala”, “Alta hizala”,
/// “Yatay dağıt”, “Dikey dağıt”).
///
/// Objects on a locked layer (by itself or a group above it) stay where they
/// are and are not copied: with others to transform they are named in the
/// output's `locked` with a `layer_locked` warning; when every one is locked
/// nothing is written and the answer is `layer_locked`. A repeated id counts
/// once.
///
/// Refusals (`CommandError.code`), checked in this order: `no_entities`,
/// `invalid_uid` (each id in order), `not_finite` (the transform's numbers,
/// in their order), `invalid_factor` (a scale not above zero),
/// `invalid_axis` (a mirror axis without a direction), `invalid_align` (an
/// alignment's second pair given by half, or its source or target points
/// within a nanometre of the first's), `invalid_transform` (an arrangement's
/// `at` missing for an alignment or given for a spread), `invalid_revision`, `revision_conflict` (status `conflict`),
/// `entity_not_found` (each id in order), `layer_locked`, `too_few_objects`
/// (a spread with fewer than three objects off locked layers), then
/// `not_finite` again (path `transform`) when the transform would carry a
/// coordinate past the largest float64; on the desktop also
/// `slots_exhausted` for copies.
///
/// A move's `dz` raises every Z the objects hold; the objects without any are
/// counted in a `z_not_moved` warning (they move in plan only). A Z carried
/// past the largest float64 is the `not_finite` above.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntitiesTransform {
    /// The objects' persistent ids (lowercase UUID text with hyphens), at least one.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    /// What happens to them.
    pub transform: Transform,
    /// True: copies are made and the originals stay (Kopyala, Kopya (K),
    /// Aynala keeping its source). Absent or false: the objects themselves change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<bool>,
    /// Katmana kopyala (docs/adr/0177 §2): the copies go on this layer, not their sources'. Only with `copy`; the
    /// step is then “Katmana kopyala”.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    /// The document revision the input was prepared against, as decimal text
    /// (from a plan, or the document). When given and the document is no
    /// longer at it, nothing is written and the answer is `conflict`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output of `cad.entities.transform` v1: what changed, what was made and
/// what stayed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntitiesTransformed {
    /// In place: the ids of the objects transformed, in the input's order (a
    /// repeated one once). Empty for copies.
    pub changed: Vec<String>,
    /// As copies: the new objects' persistent ids, in the order of their
    /// originals in the input. Empty in place.
    pub created: Vec<String>,
    /// The ids left alone because their layer is locked, in the input's order.
    pub locked: Vec<String>,
    /// The document's revision after the write, as decimal text. Inside an
    /// open transaction or group the write joins it, and the revision
    /// changes when that ends.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// What `cad.entities.transform` would write (plan mode); nothing is written.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntitiesTransformPlan {
    /// The ids of the objects execute would transform or copy, in the input's order.
    pub sources: Vec<String>,
    /// Each of them as execute would write it, in the same order: in place
    /// with its own slot (`id`); a copy with `id` 0, as its slot is given
    /// when it is written.
    pub entities: Vec<Entity>,
    /// The ids it would leave alone because their layer is locked.
    pub locked: Vec<String>,
    /// The document revision the plan was made against. Give it as
    /// `expectedRevision` to write exactly this plan, or nothing.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
