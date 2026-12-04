//! The edit command of the product command catalog (docs/adr/0047): objects
//! named by their persistent ids given a new geometry, replaced by pieces,
//! followed by new objects made from them, or deleted, as one undo step
//! named after the modify tool. Ötele, Buda, Uzat, Köşe yuvarla, Pah, Kır,
//! Birleştir, Patlat, Uzat-kısalt, Köşe ekle/sil and Esnet write through
//! `cad.entities.edit` on the web and on the
//! desktop (`crates/native/application`); so do Öznitelikler's geometry rows
//! and the in-place text editor (operation `properties`) and the area tools
//! (Alan birleştir, kesiştir, çıkar, böl, Alana çevir, Çizgiye çevir; docs/adr/0065).
//! Both pass the shared cases in `fixtures/commands/v1`.
//!
//! The geometry is given, not computed here: the tools compute it with the
//! shared geometry core, from what they picked and what the view shows (the
//! visible edges a trim cuts against, the corner under the cursor), and the
//! command writes what the preview showed. What every tool had to do alike
//! is the command's: which object keeps its place and persistent id, what a
//! piece inherits, the locked layer, one undo step.

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};
#[cfg(feature = "schema")]
use crate::entity::Coord;
use crate::entity::{
    AreaPart, DimensionStyle, Entity, LeaderArrow, PointPart, RingGeometry, TextAlign, Vec2,
};
use crate::hatch::HatchPattern;
use crate::identity::BlockId;

/// Reshapes, splits, joins and explodes objects in one undo step.
pub const CAD_ENTITIES_EDIT: &str = "cad.entities.edit";
pub const CAD_ENTITIES_EDIT_VERSION: u32 = 1;

/// The modify tool an edit comes from; it names the undo step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum EditOperation {
    /// Ötele: a parallel copy.
    Offset,
    /// Buda: the part between two boundaries goes.
    Trim,
    /// Uzat: an end grows to a boundary.
    Extend,
    /// Köşe yuvarla: a corner rounded by an arc.
    Fillet,
    /// Pah: a corner cut by a line.
    Chamfer,
    /// Kır: the part between two points goes, or the object splits at one.
    Break,
    /// Birleştir: chains of objects meeting end to end become one each.
    Join,
    /// Patlat: an object comes apart into simple ones.
    Explode,
    /// Uzat-kısalt: a new total length, changed at one end.
    Lengthen,
    /// Eğriyi düzenle (docs/adr/0303): a polyline or a NURBS curve edited in place by `cad.curves.edit`.
    CurveEdit,
    /// Özellik kopyala's kind properties (docs/adr/0304): a text's face, a dimension's look, a hatch's pattern.
    MatchProperties,
    /// Köşe ekle: a vertex added on an edge.
    VertexAdd,
    /// Köşe sil: a vertex removed.
    VertexRemove,
    /// Esnet: the vertices in a window move, the rest stay.
    Stretch,
    /// Öznitelikler: a value typed into a geometry row (a point's Y and X; a
    /// text's content, height and angle; a dimension's offset, text height
    /// and text; a hatch's pattern, angle and spacing), or a text or a
    /// dimension's text edited in place. The step is “Değiştir”.
    Properties,
    /// Alan birleştir: the areas go, their union comes from the first.
    AreaUnion,
    /// Alan kesiştir: the areas' overlap, a new area (the areas go with it when erased).
    AreaIntersect,
    /// Alan çıkar: areas with others cut out of them; the pieces left come from each.
    AreaSubtract,
    /// Alan böl: areas split along a line; the first piece is the area itself.
    AreaSplit,
    /// Alana çevir: closed objects become areas in their places; the regions line work closes are new areas.
    ToArea,
    /// Çizgiye çevir: an area's outer ring becomes a closed polyline in its place; its holes are new polylines.
    ToPolyline,
    /// Tutamaçla düzenle: a selected object's grip moved (a vertex, an end,
    /// a centre, a radius, an edge's middle), the object updated in its place.
    Grip,
    /// Düz kenar yap: an arc edge of a polyline or an area made straight
    /// (its bulge 0), from the grip menu of the edge's middle.
    StraightEdge,
    /// Yaya dönüştür: a straight edge of a polyline or an area made an arc,
    /// from the grip menu of the edge's middle.
    ArcEdge,
    /// Parçala (docs/adr/0140): objects cut into separate pieces where they
    /// cross, into equal parts or by length; the first piece keeps the
    /// object's place and id, every piece its data.
    Split,
    /// Yönü çevir: an object drawn the other way round, its outline the same.
    Reverse,
    /// Sadeleştir: a path's vertices within a tolerance of its outline dropped.
    Simplify,
    /// Çizimi temizle: objects repeated on their layer and empty ones
    /// deleted, vertices repeated in a row dropped.
    Cleanup,
    /// Kot ver (docs/adr/0142): objects' vertices given elevations as the
    /// geometry's `zs` says: the same value, the old ones raised, or none.
    Elevation,
    /// Parçaları birleştir (docs/adr/0143): areas become one multi-part area
    /// in the first one's place, overlapping ones merged into one part.
    PartsJoin,
    /// Parçalara ayır (docs/adr/0143): a multi-part area becomes an area a
    /// part; the first part keeps its place, the others are new, with its data.
    PartsSplit,
    /// Okunur yap (docs/adr/0145): texts that read upside down turned half
    /// round, each box where it was.
    Readable,
    /// Bul ve değiştir (docs/adr/0145 §6): texts given new words, the step
    /// named after the window; otherwise as `Properties`.
    ReplaceText,
    /// Topolojik temizlik (docs/adr/0148): line work and area outlines put
    /// right within a tolerance, objects updated in place, each geometry with
    /// its elevations as the cleanup carried them.
    Topology,
    /// Kenar eşle (docs/adr/0159): the line ends of two sheets put together
    /// across their common edge, objects updated in place (Parça ekle makes
    /// a line a polyline), each geometry with its elevations as the core's
    /// `ops::edgematch` gave them.
    Edgematch,
    /// Biçim değiştir (docs/adr/0173 §2–§3): an area cut or grown, or a
    /// path's stretch redrawn, by a sketched line; the object updated in
    /// place (a line becomes a polyline).
    Reshape,
    /// Sürdür (docs/adr/0173 §4): a line or a polyline continued from one
    /// of its ends, updated in place.
    Continue,
    /// Delik ekle (docs/adr/0173 §5): a hole added to an area.
    HoleAdd,
    /// Deliği sil: a hole of an area removed.
    HoleRemove,
    /// Deliği doldur: a new area filling a hole, made from the area.
    HoleFill,
    /// Yazı stilleri's Kaydet (docs/adr/0183 §1): the texts of the styles
    /// changed take their new faces, widths and heights, those of a style
    /// deleted lose their link; objects updated in place.
    TextStyle,
    /// Ölçü stilleri's Kaydet, as `TextStyle` for dimensions.
    DimensionStyle,
    /// Tabloyu düzenle's Kaydet (docs/adr/0184 §4): a table's cells, rows,
    /// columns, merges and look written in place.
    Table,
    /// Tabloyu güncelle (docs/adr/0184 §5): tables written again from their source.
    TableUpdate,
    /// Paralel kaydır (docs/adr/0191): an area's or a polyline's straight
    /// edge moved parallel to itself, its neighbours lengthened or shortened;
    /// the object updated in place, each vertex keeping its elevation.
    EdgeShift,
    /// Resmi kırp (docs/adr/0192 §5): a picture's clip boundary set or
    /// taken away, the picture updated in place.
    ImageClip,
    /// Eğriye oturt (docs/adr/0196 §4): texts made to stand on a curve, each
    /// updated in place with its new point, turn and curve.
    TextPath,
    /// Doğrultuya döndür (docs/adr/0196 §4): straight texts turned to an
    /// edge's direction, each about its own point.
    TextTurn,
    /// Düzleştir (docs/adr/0196 §4): texts along a curve made straight.
    TextStraighten,
    /// Kavşak temizle (docs/adr/0198 §3): road areas joined kind by kind, their inner corners rounded.
    RoadJunctions,
    /// Refüj kapat (docs/adr/0198 §4): two lines closed into a median, an area.
    MedianClose,
    /// Topoloji düzelt (docs/adr/0202 §4): a topology finding fixed, its objects updated in place or deleted.
    TopologyFix,
    /// Yatay ağ dengelemesi (docs/adr/0203 §8): points moved to their adjusted places, vertices on them with them.
    NetworkAdjust,
    /// Kot ağı dengelemesi (docs/adr/0203 §8): points given their adjusted heights, vertices on them too.
    LevelAdjust,
    /// Raster stili (docs/adr/0204 §4): rasters' looks and opacities written in place.
    RasterStyle,
    /// Raster oturt (docs/adr/0204 §6): a raster's affine set from control points, or the raster
    /// put in place of its resampled file, updated in place.
    RasterGeoref,
    /// Nokta bulutu stili (docs/adr/0207 §5): clouds' looks and opacities written in place.
    PointCloudStyle,
    /// Bulutu konumla (docs/adr/5100): a cloud's files given a place in the drawing (or theirs taken away) without
    /// writing them again, the cloud updated in place.
    PointCloudPlace,
    /// Yazı yüksekliklerini uydur (docs/adr/0205 §3): after the plot scale or
    /// an annotation height changed, the texts, leaders, dimensions and
    /// tables still at the old height given the new one
    /// (`follow_annotation_scale`).
    AnnotationScale,
    /// Kenar genişliği (docs/adr/0288): a polyline edge's start and end widths
    /// set, from `cad.entities.vertex`'s `width`.
    EdgeWidth,
}

/// A drawing object's geometry alone: its kind and the fields that place and
/// shape it, without the fields every object has (layer, colour, attributes,
/// label, symbol). Coordinates are x east (Y), y north (X), in the project's
/// units (m), float64; angles in radians unless said otherwise.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "lowercase")]
// The variants whose points carry their Zs on the wire (point, line, polyline, polygon, dimension, spline, NURBS) are
// written and read by `entity::wire` and `entity::curve_wire`. Their fields give the schema alone, the input's: a Z field is out of it by `skip_deserializing`
// (`skip` and `skip_serializing_if` are refused beside a variant's own writer), an optional one is optional by its
// type, and a flag or a list by `default`, its value kept out of the schema (`no_default`) as the field's own
// `skip_serializing_if` kept it: a typed client given a default writes it on every call.
pub enum EntityGeometry {
    /// A point; its elevation and a multi-point's other points' are in the points, one list (docs/adr/9407 §5).
    #[serde(
        serialize_with = "crate::entity::wire::point_out",
        deserialize_with = "crate::entity::wire::point_in"
    )]
    Point {
        #[cfg_attr(
            feature = "schema",
            schemars(with = "Coord", extend("x-unit" = "length"))
        )]
        p: Vec2,
        /// Its elevation; on the wire `p`'s `z`.
        #[cfg_attr(feature = "schema", schemars(skip_deserializing))]
        z: Option<f64>,
        /// A multi-point object's points past its first, each with its
        /// elevation (docs/adr/0174). The geometry is the whole object:
        /// absent, it has one point, so an edit of a multi-point object
        /// writes every point.
        parts: Option<Vec<PointPart>>,
    },
    /// A line. Its ends' elevations (Z) are in its two points, one list (docs/adr/9407 §5): a `z` on both, `null` for
    /// one without, both `null` none; no `z`: the line is in plan, but an edit that moves an object's own ends keeps
    /// each one's (docs/adr/9407 decision 11).
    #[serde(
        serialize_with = "crate::entity::wire::line_out",
        deserialize_with = "crate::entity::wire::line_in"
    )]
    Line {
        #[cfg_attr(
            feature = "schema",
            schemars(with = "Coord", extend("x-unit" = "length"))
        )]
        a: Vec2,
        #[cfg_attr(
            feature = "schema",
            schemars(with = "Coord", extend("x-unit" = "length"))
        )]
        b: Vec2,
        /// The ends' elevations as written (docs/adr/0142); on the wire `a`'s and `b`'s `z`.
        #[cfg_attr(feature = "schema", schemars(skip_deserializing))]
        zs: Option<Vec<Option<f64>>>,
        /// The ends' measures (M) as written (docs/adr/0224 §2), as `zs`;
        /// absent: each takes one from the objects the edit names.
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "measure")))]
        ms: Option<Vec<Option<f64>>>,
    },
    /// A path: vertices and DXF bulges (tan(θ/4), CCW positive), the one at
    /// vertex i bending the edge to vertex i + 1; open unless `closed`.
    #[serde(
        serialize_with = "crate::entity::wire::polyline_out",
        deserialize_with = "crate::entity::wire::polyline_in"
    )]
    Polyline {
        /// The vertices with their elevations (Z) as written (docs/adr/0142, 9407 §5): a `z` on each, `null` for one
        /// without, all `null` none; a part's come with it. No `z` anywhere: the path is in plan, but an edit that
        /// moves an object's own vertices keeps each one's (docs/adr/9407 decision 11).
        #[cfg_attr(
            feature = "schema",
            schemars(with = "Vec<Coord>", extend("x-unit" = "length"))
        )]
        pts: Vec<Vec2>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        bulges: Option<Vec<f64>>,
        /// The vertices' elevations as written; on the wire each point's `z`.
        #[cfg_attr(feature = "schema", schemars(skip_deserializing))]
        zs: Option<Vec<Option<f64>>>,
        /// The vertices' measures (M) as written (docs/adr/0224 §2), as
        /// `zs`; a part's come with it (`AreaPart.ms`). Absent: each vertex
        /// takes one from the objects the edit names.
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "measure")))]
        ms: Option<Vec<Option<f64>>>,
        /// A multi-part polyline's parts past its first, each its vertices,
        /// arcs and elevations, without holes (docs/adr/0174). The geometry
        /// is the whole polyline: absent, it has one part, so an edit of a
        /// multi-part polyline writes every part.
        parts: Option<Vec<AreaPart>>,
        /// A closed line, not an area (docs/adr/0258 §1): its last vertex
        /// joins its first by the edge the last of `bulges` bends. Absent:
        /// open. One part only.
        #[cfg_attr(feature = "schema", schemars(default, transform = no_default))]
        closed: bool,
        /// The edges' widths as written (docs/adr/0258 §2): a start and an
        /// end for each vertex's edge, in the drawing's length (the last
        /// `[0, 0]` on an open line); all 0: none. Absent: each edge takes
        /// its widths from the objects the edit names, where it runs along
        /// one of their edges, as measures do. One part only.
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        widths: Option<Vec<[f64; 2]>>,
    },
    /// A closed area: its ring and, when it has any, its holes.
    #[serde(
        serialize_with = "crate::entity::wire::polygon_out",
        deserialize_with = "crate::entity::wire::polygon_in"
    )]
    Polygon {
        /// The vertices with their elevations (Z) as written (docs/adr/0142, 9407 §5): a `z` on each, `null` for one
        /// without, all `null` none; the holes' and parts' come with them, each its own list. No `z` anywhere: the
        /// area is in plan, but an edit that moves an object's own vertices keeps each one's (docs/adr/9407 decision
        /// 11).
        #[cfg_attr(
            feature = "schema",
            schemars(with = "Vec<Coord>", extend("x-unit" = "length"))
        )]
        pts: Vec<Vec2>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        bulges: Option<Vec<f64>>,
        holes: Option<Vec<RingGeometry>>,
        /// The vertices' elevations as written; on the wire each point's `z`.
        #[cfg_attr(feature = "schema", schemars(skip_deserializing))]
        zs: Option<Vec<Option<f64>>>,
        /// A multi-part area's parts past its first, each its ring, arcs,
        /// holes and elevations (docs/adr/0143). The geometry is the whole
        /// area: absent, it has one part, so an edit of a multi-part area
        /// writes every part.
        parts: Option<Vec<AreaPart>>,
    },
    Circle {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        c: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        r: f64,
        /// Its plane's Z (docs/adr/9407 decision 18). Absent: in plan, but an edit that moves the object's own points
        /// keeps its Z (decision 11).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
        z: Option<f64>,
    },
    /// Counter-clockwise from `a0` to `a1`.
    Arc {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        c: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        r: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
        a0: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
        a1: f64,
        /// Its plane's Z (docs/adr/9407 decision 18). Absent: in plan, but an edit that moves the object's own points
        /// keeps its Z (decision 11).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
        z: Option<f64>,
    },
    /// Centre, major axis vector, minor/major ratio, parameters `t0` → `t1`.
    Ellipse {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        c: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        major: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        ratio: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
        t0: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
        t1: f64,
        /// Its plane's Z (docs/adr/9407 decision 18). Absent: in plan, but an edit that moves the object's own points
        /// keeps its Z (decision 11).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
        z: Option<f64>,
    },
    /// A spline through its points; their elevations are in its points, one list (docs/adr/9407 decision 18): a `z` on
    /// each, `null` for one without. No `z`: the spline is in plan, but an edit that moves the object's own points
    /// keeps each one's (decision 11).
    #[serde(
        serialize_with = "crate::entity::curve_wire::spline_out",
        deserialize_with = "crate::entity::curve_wire::spline_in"
    )]
    Spline {
        #[cfg_attr(
            feature = "schema",
            schemars(with = "Vec<Coord>", extend("x-unit" = "length"))
        )]
        pts: Vec<Vec2>,
        closed: bool,
        /// The points' elevations as written; on the wire each point's `z`.
        #[cfg_attr(feature = "schema", schemars(skip_deserializing))]
        zs: Option<Vec<Option<f64>>>,
    },
    /// A general NURBS curve (docs/adr/0259): its source numbers as `NurbsEntity` holds them. Its control points' and
    /// fit points' elevations are in its points, each list its own (docs/adr/9407 decision 18); no `z`: in plan, but
    /// an edit that moves the object's own points keeps each one's (decision 11).
    #[serde(
        rename_all = "camelCase",
        serialize_with = "crate::entity::curve_wire::nurbs_out",
        deserialize_with = "crate::entity::curve_wire::nurbs_in"
    )]
    Nurbs {
        #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 11)))]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
        degree: u32,
        #[cfg_attr(
            feature = "schema",
            schemars(with = "Vec<Coord>", extend("x-unit" = "length"))
        )]
        ctrl: Vec<Vec2>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        knots: Vec<f64>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        weights: Option<Vec<f64>>,
        #[cfg_attr(feature = "schema", schemars(default, transform = no_default))]
        closed: bool,
        #[cfg_attr(feature = "schema", schemars(default, transform = no_default))]
        periodic: bool,
        #[cfg_attr(
            feature = "schema",
            schemars(with = "Option<Vec<Coord>>", extend("x-unit" = "length"))
        )]
        fit: Option<Vec<Vec2>>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        tangents: Option<[Option<Vec2>; 2]>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        fit_tolerance: Option<f64>,
        /// The control points' elevations as written; on the wire each control point's `z`.
        #[cfg_attr(feature = "schema", schemars(skip_deserializing))]
        zs: Option<Vec<Option<f64>>>,
        /// The fit points' elevations as written; on the wire each fit point's `z`.
        #[cfg_attr(feature = "schema", schemars(skip_deserializing))]
        fit_zs: Option<Vec<Option<f64>>>,
    },
    /// A construction line through `p` along the unit direction `dir`.
    Xline {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        p: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        dir: Vec2,
    },
    /// A ray from `p` along the unit direction `dir`.
    Ray {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        p: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        dir: Vec2,
    },
    /// Text at `p`; `height` in metres, `rotation` in degrees counter-clockwise from east.
    Text {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        p: Vec2,
        text: String,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        height: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
        rotation: f64,
        /// Where `p` is on the text; absent: the left of its baseline (docs/adr/0145).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        align: Option<TextAlign>,
        /// The letters' width times this, the height kept; absent: 1. Over 0, at most 100.
        #[serde(
            default,
            rename = "widthFactor",
            skip_serializing_if = "Option::is_none"
        )]
        #[cfg_attr(feature = "schema", schemars(range(min = 0.0, max = 100.0)))]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        width_factor: Option<f64>,
        /// Its box filled with the drawing area's colour before it is drawn.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        mask: bool,
        /// A multi-line text's box width, metres (docs/adr/0182 §1); absent: no box.
        #[serde(default, rename = "boxWidth", skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        box_width: Option<f64>,
        /// Its line spacing, times 5/3 of the height; absent: 1. From 0.25 to 4.
        #[serde(
            default,
            rename = "lineSpacing",
            skip_serializing_if = "Option::is_none"
        )]
        #[cfg_attr(feature = "schema", schemars(range(min = 0.25, max = 4.0)))]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        line_spacing: Option<f64>,
        /// Its letters' formats (`TextRun`), in order, not overlapping; absent: none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        runs: Vec<crate::TextRun>,
        /// The style it follows and the face it is drawn in (docs/adr/0183 §2).
        #[serde(flatten)]
        face: crate::TextFace,
        /// The curve its letters stand on, in its own frame (docs/adr/0196 §1); absent: straight.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        path: Option<crate::TextPath>,
        /// Its plane's Z (docs/adr/9407 decision 18). Absent: in plan, but an edit that moves the object's own points
        /// keeps its Z (decision 11).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
        z: Option<f64>,
        /// Its indents, tab stops and columns (docs/adr/0324 §1); absent: an object updated keeps its own, a new one
        /// has none; an empty layout (`{}`) takes it away.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<Box<crate::ParagraphLayout>>,
        /// Its scales (docs/adr/0323 §4); absent: an object updated keeps its own (only
        /// `cad.annotations.scales` takes them away), a new one has none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        annotative: Option<Box<crate::Annotative>>,
    },
    /// A dimension from `a` to `b` (an angular one's vertex is `c`), its line
    /// `offset` metres away, its text `height` metres high; `text` replaces
    /// the measured value, `angle` is a linear one's measured direction in
    /// degrees counter-clockwise from east (0 = ΔY, 90 = ΔX). What the fields
    /// mean for the styles of docs/adr/0147 (an ordinate's `angle`, an arc
    /// length's and a jogged one's `c`, a slope's elevations) is that ADR's
    /// table. Its two points' elevations are in its points, one list (docs/adr/9407 §5).
    #[serde(
        serialize_with = "crate::entity::wire::dimension_out",
        deserialize_with = "crate::entity::wire::dimension_in"
    )]
    Dimension {
        #[cfg_attr(
            feature = "schema",
            schemars(with = "Coord", extend("x-unit" = "length"))
        )]
        a: Vec2,
        #[cfg_attr(
            feature = "schema",
            schemars(with = "Coord", extend("x-unit" = "length"))
        )]
        b: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        offset: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        height: f64,
        text: Option<String>,
        style: Option<DimensionStyle>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
        angle: Option<f64>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        c: Option<Vec2>,
        /// The value over the drawing's background (docs/adr/0147).
        #[cfg_attr(feature = "schema", schemars(default, transform = no_default))]
        mask: bool,
        /// A slope's two elevations, metres (docs/adr/0147); on the wire `a`'s and `b`'s `z`.
        #[cfg_attr(feature = "schema", schemars(skip_deserializing))]
        za: Option<f64>,
        #[cfg_attr(feature = "schema", schemars(skip_deserializing))]
        zb: Option<f64>,
        /// The objects its points follow (docs/adr/0249): an associative dimension; none, free points.
        refs: Option<Box<crate::DimensionRefs>>,
        /// Its value moved from its place (docs/adr/0321 §1).
        #[cfg_attr(feature = "schema", schemars(rename = "textShift"))]
        text_shift: Option<crate::TextShift>,
        /// The gaps in its lines (docs/adr/0321 §1).
        #[cfg_attr(feature = "schema", schemars(default, transform = no_default))]
        breaks: Vec<crate::DimensionBreak>,
        /// The style it follows, its arrowheads, sizes and value's writing (docs/adr/0183 §3).
        #[cfg_attr(feature = "schema", schemars(flatten))]
        look: crate::DimensionLook,
        /// Its scales (docs/adr/0323 §4); absent: an object updated keeps its own (only
        /// `cad.annotations.scales` takes them away), a new one has none.
        annotative: Option<Box<crate::Annotative>>,
        /// A Kot's level (docs/adr/0721 §2); absent: an elevation mark updated keeps its own, a new one has none.
        level: Option<Box<crate::DimensionLevel>>,
    },
    /// A hatched area: its ring, its holes when it has any, and its pattern.
    Hatch {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        ring: Vec<Vec2>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        holes: Option<Vec<Vec<Vec2>>>,
        pattern: HatchPattern,
        /// The objects its region follows (docs/adr/0186 §6).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        assoc: Option<crate::HatchAssoc>,
        /// Its boundary exact (docs/adr/0328 §1): the outer loop, then the holes'; `ring` and `holes` are then
        /// drawn from it and may be left empty.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        boundary: Option<Vec<crate::HatchLoop>>,
        /// Its plane's Z (docs/adr/9407 decision 18). Absent: in plan, but an edit that moves the object's own points
        /// keeps its Z (decision 11).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
        z: Option<f64>,
        /// Its scales (docs/adr/0331 §3): an annotative hatch's pattern as large on paper at each.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        annotative: Option<Box<crate::Annotative>>,
    },
    /// A block placed (docs/adr/0144): the definition's base point goes to
    /// `p`, its objects are mirrored in the definition's x axis when
    /// `mirror`, scaled by `scale` (above 0) and turned by `rotation`
    /// (radians, counter-clockwise) about `p`. The block is the drawing's. `yScale` is its own y factor when it is
    /// not `scale` (docs/adr/0315 §3).
    Insert {
        block: BlockId,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        p: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        scale: f64,
        #[serde(default, rename = "yScale", skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        y_scale: Option<f64>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
        rotation: f64,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        mirror: bool,
        /// Its plane's Z (docs/adr/9407 decision 18). Absent: in plan, but an edit that moves the object's own points
        /// keeps its Z (decision 11).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
        z: Option<f64>,
        /// Its scales (Ölçekli, docs/adr/9385); absent: one size at every scale.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        annotative: Option<Box<crate::Annotative>>,
    },
    /// A leader (docs/adr/0146): an arrowhead at `pts[0]`, a line through
    /// `pts` and, with a note, a landing from the last vertex and the note
    /// past it; `height` (metres, over 0) measures the note, the arrowhead
    /// and the landing, `rotation` (degrees counter-clockwise from east)
    /// turns the note and the landing.
    Leader {
        /// At least two: the arrow's tip first.
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        pts: Vec<Vec2>,
        /// The note, one line; absent: the arrow alone. Never empty.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        height: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
        rotation: f64,
        /// The arrowhead; absent: a filled arrow.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        arrow: Option<LeaderArrow>,
        /// The arrowhead's length, times the note's height (docs/adr/0205
        /// §7); absent: 1. From `MIN_LEADER_ARROW` to `MAX_LEADER_ARROW`.
        #[serde(default, rename = "arrowSize", skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        arrow_size: Option<f64>,
        /// The note's box filled with the drawing area's colour before it is drawn.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        mask: bool,
        /// Its scales (docs/adr/0323 §4); absent: an object updated keeps its own (only
        /// `cad.annotations.scales` takes them away), a new one has none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        annotative: Option<Box<crate::Annotative>>,
        /// Its other arms' points, each its tip first (docs/adr/0326 §1); absent: an object updated keeps its own, a new
        /// one has none; an arm kept keeps what its tip follows.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        arms: Option<Vec<Vec<Vec2>>>,
        /// Its plane's Z (docs/adr/9407 decision 18). Absent: in plan, but an edit that moves the object's own points
        /// keeps its Z (decision 11).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
        z: Option<f64>,
    },
    /// A table (docs/adr/0184 §1): rows and columns of one-line cells
    /// hanging from `p`, its top left corner, turned by `rotation` (degrees
    /// counter-clockwise from east); `height` (metres, over 0) its cells'
    /// text height; `rows` and `columns` its rows' heights and columns'
    /// widths (metres, over 0); `cells` the words, row by row.
    Table {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        p: Vec2,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
        rotation: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        height: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        rows: Vec<f64>,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        columns: Vec<f64>,
        cells: Vec<Vec<String>>,
        /// Merged ranges, their words in their top left cells.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        merges: Vec<crate::CellRange>,
        /// Each column's alignment; absent: all left.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        aligns: Option<Vec<crate::TableAlign>>,
        /// The first row is its heading.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        header: bool,
        /// Which lines are drawn; absent: all.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        grid: Option<crate::TableGrid>,
        /// Its frame's width, metres (Kalın çerçeve); absent: a line.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        frame: Option<f64>,
        /// Its cells' style and face (docs/adr/0183 §2).
        #[serde(flatten)]
        face: crate::TextFace,
        /// Where its rows came from; absent: written by hand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<crate::TableSource>,
        /// Its cells' styles, formulas and fields (docs/adr/0327); absent in an edit: the table's kept.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        styles: Option<Vec<crate::CellStyle>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        formulas: Option<Vec<crate::CellFormula>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fields: Option<Vec<crate::CellField>>,
        /// The table style it follows, by its id among the project's (`ProjectSettings.table_styles`, docs/adr/1127
        /// §3); null: none. Absent in an edit: the table's kept.
        #[serde(
            default,
            rename = "tableStyle",
            with = "crate::cad_properties::nullable",
            skip_serializing_if = "Option::is_none"
        )]
        #[cfg_attr(feature = "schema", schemars(with = "Option<String>"))]
        table_style: Option<Option<String>>,
        /// Its plane's Z (docs/adr/9407 decision 18). Absent: in plan, but an edit that moves the object's own points
        /// keeps its Z (decision 11).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
        z: Option<f64>,
    },
    /// A picture (docs/adr/0192 §1): its lower left corner `p`, its width
    /// and height (metres, over 0), turned by `rotation` (radians,
    /// counter-clockwise) about `p` and mirrored in its own x axis when
    /// `mirror`; its bytes the project library's asset `asset` or the file
    /// `file`, exactly one; clipped to `clip` in its own fractions; drawn at
    /// `opacity`.
    Image(crate::ImageFields),
    /// A raster (docs/adr/0204 §2): its pixels placed by `affine`, its size,
    /// bands and samples, its file (`asset` embedded, `file` linked or `url`
    /// read by ranges, exactly one), the file's system, its look and opacity.
    Raster(crate::RasterFields),
    /// A point cloud (docs/adr/0207 §3): its files (each embedded, linked or
    /// an address), their points and bounds, the system, its look and opacity.
    PointCloud(crate::PointCloudFields),
    /// A wall (docs/adr/0339 §1): its path (the base line, bulges one per vertex), width, justification, base line
    /// offset, components from its left face, ends, schematic fill, height and architectural information.
    Wall(crate::WallFields),
}

/// A flag's or a list's schema without the default `schemars(default)` writes in it: the field stays optional, and a
/// typed client leaves it out unless it is set (`EntityGeometry`'s note).
#[cfg(feature = "schema")]
fn no_default(schema: &mut schemars::Schema) {
    schema.remove("default");
}

impl EntityGeometry {
    /// Whether an object of this geometry is drawn with lines, so it takes
    /// the current line weight: not a point, a text, a dimension, a hatch or
    /// an insert (docs/adr/0139; `Entity::draws_lines`).
    pub fn draws_lines(&self) -> bool {
        !matches!(
            self,
            EntityGeometry::Point { .. }
                | EntityGeometry::Text { .. }
                | EntityGeometry::Dimension { .. }
                | EntityGeometry::Hatch { .. }
                | EntityGeometry::Insert { .. }
                | EntityGeometry::Image(_)
                | EntityGeometry::Raster(_)
                | EntityGeometry::PointCloud(_)
        )
    }
}

/// One change of an edit. The objects are named by their persistent ids
/// (docs/adr/0014).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EntityEdit {
    /// A full ellipse's named source axis grip: +major, +minor, -major, -minor (0..3).
    /// Only operation=grip. The shared core computes the new geometry; constraints hold this
    /// actual axis point, leaving the other radius free. This is not a persistent axis reference.
    EllipseAxis {
        #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
        uid: String,
        #[cfg_attr(feature = "schema", schemars(range(min = 0, max = 3), extend("x-unit" = "index")))]
        index: u8,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
        at: Vec2,
    },
    /// The object takes a new geometry and keeps everything else: its slot,
    /// persistent id, layer, colour, attributes, label and symbol (an end
    /// extended, a corner rounded, a vertex added).
    Update {
        #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
        uid: String,
        geometry: EntityGeometry,
    },
    /// The object becomes another in its place: the new geometry in its slot,
    /// with its persistent id, layer and colour; its attributes, label and
    /// attachments only with `keepData`; not its symbol (the part a trim
    /// leaves, the first part of a break, a chain joined into its first
    /// object).
    Replace {
        #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
        uid: String,
        geometry: EntityGeometry,
        /// True: the attributes, the label and the attachments carry over (docs/adr/0225 §1).
        #[serde(rename = "keepData", default, skip_serializing_if = "Option::is_none")]
        keep_data: Option<bool>,
    },
    /// A new object made from `from`: its layer, colour and line weight; its
    /// attributes, label and attachments only with `keepData` (an offset
    /// copy, a piece of a break or an explode, a fillet's arc). A field given here is the new
    /// object's own instead: a block's object exploded keeps its layer,
    /// colour, line weight, attributes and label (docs/adr/0144).
    Add {
        #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
        from: String,
        geometry: EntityGeometry,
        /// True: the attributes, the label and the attachments carry over (docs/adr/0225 §1).
        #[serde(rename = "keepData", default, skip_serializing_if = "Option::is_none")]
        keep_data: Option<bool>,
        /// The layer it goes on: a layer's id (`LayerNode.id`), not a group's.
        #[serde(rename = "layerId", default, skip_serializing_if = "Option::is_none")]
        layer_id: Option<String>,
        /// Its own colour (`EntityBase.color`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<String>,
        /// Its own line weight, paper mm, 0 to 100 (`EntityBase.line_weight`).
        #[serde(
            rename = "lineWeight",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        #[cfg_attr(feature = "schema", schemars(range(min = 0.0, max = 100.0)))]
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
        line_weight: Option<f64>,
        /// Its attributes, whatever `keepData` says.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attrs: Option<std::collections::BTreeMap<String, String>>,
        /// Its label, whatever `keepData` says.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        label: Option<String>,
    },
    /// The object is deleted.
    Remove {
        #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
        uid: String,
    },
}

impl EntityEdit {
    /// A new object made from `from` with nothing of its own but its
    /// geometry: what the modify tools write (a block's objects exploded give
    /// their own layer, colour and data, docs/adr/0144).
    pub fn add(from: String, geometry: EntityGeometry, keep_data: Option<bool>) -> EntityEdit {
        EntityEdit::Add {
            from,
            geometry,
            keep_data,
            layer_id: None,
            color: None,
            line_weight: None,
            attrs: None,
            label: None,
        }
    }
}

/// Input of `cad.entities.edit` v1: changes to objects named by their
/// persistent ids, written as one undo step named after `operation`. The
/// modify tools give the objects they picked and the geometry the shared
/// core computed (TODOS.md CMD-07); the command reads no selection, layer or
/// view.
///
/// The changes are made in their order, against the document as it was
/// before them: an `add` may come from an object the same edit replaces or
/// deletes. An object is changed (`update`, `replace`, `remove`) by one
/// change at most.
///
/// An object on a locked layer (by itself or a group above it) is not
/// changed, and nothing is made from it: when one is named, nothing is
/// written and the answer is `layer_locked`. The pieces of a split object
/// belong together, so an edit is written whole or not at all.
///
/// Refusals (`CommandError.code`), checked in this order: `no_changes`,
/// `invalid_uid` (each change's id in order), then each change in order: its
/// geometry's `too_few_points` (a polyline), `too_few_corners` (a closed
/// area's ring or hole with fewer than 3 corners, or 2 whose two edges are
/// both straight, a bulge absent or 0; a hatch's ring or hole with fewer
/// than 3), `empty_text` (a text whose text is empty or only white space,
/// Unicode's `White_Space`), `invalid_elevations`, `not_finite`,
/// `invalid_radius`, `invalid_scale` (an insert's), and an `add`'s own
/// `invalid_line_weight`;
/// then `invalid_revision`, `revision_conflict` (status `conflict`),
/// `entity_not_found` (each id in order), `repeated_entity` (an object
/// changed twice), `layer_locked`; an `add`'s own layer: `layer_not_found`,
/// `not_a_layer`, `layer_locked`; `unknown_block` (each insert's block, in
/// order); `mixed_dimensions` (status `needs_input`, at `mixedDimensions`, last: an object written would have
/// vertices with Zs and vertices without, what it is made of had not, and `mixedDimensions` does not say what to do;
/// the ids of the objects they come from in `uids`); on the desktop also `slots_exhausted`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntitiesEdit {
    /// The modify tool the edit comes from; it names the undo step: Ötele,
    /// Buda, Uzat, Köşe yuvarla, Pah, Kır, Birleştir, Patlat, Uzat-kısalt,
    /// Köşe ekle, Köşe sil, Esnet; Değiştir for Öznitelikler; Alan birleştir,
    /// Alan kesiştir, Alan çıkar, Alan böl, Alana çevir, Çizgiye çevir,
    /// Parçaları birleştir, Parçalara ayır; Tutamaçla düzenle, Düz kenar
    /// yap, Yaya dönüştür for the grips.
    pub operation: EditOperation,
    /// What changes, at least one.
    pub changes: Vec<EntityEdit>,
    /// What to do when an object written would have vertices with Zs and vertices without (docs/adr/9407 §4): its
    /// vertices without one take the project's working elevation, or it is written without Zs. Absent: such a write
    /// is refused (`mixed_dimensions`) and nothing is written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mixed_dimensions: Option<MixedDimensions>,
    /// The document revision the input was prepared against, as decimal text
    /// (from a plan, or the document). When given and the document is no
    /// longer at it, nothing is written and the answer is `conflict`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// What a command does with an object it would write of vertices with Zs and vertices without (docs/adr/9407 §4,
/// decision 12): an object is XY or XYZ. Such an object comes of joining XY objects with XYZ ones (Birleştir, the
/// area operations, Parçaları birleştir, Toplu alan, Refüj kapat) or of points drawn into an XYZ path (Sürdür, Biçim
/// değiştir, a grip let go off its edge). An object made of one that already mixed them (old data's missing Zs,
/// docs/adr/9407 §6: the object it comes from, or one the edit takes away into it) is not asked about, nor a block's
/// exploded pieces (its definition's objects as they are).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum MixedDimensions {
    /// Every vertex without a Z takes the project's working elevation (`workingElevation`; absent: 0).
    Work,
    /// The object is written without Zs (XY), with an `elevation_lost` warning counting it.
    Drop,
}

/// Output of `cad.entities.edit` v1: what changed, what was made and what went.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntitiesEdited {
    /// The objects updated or replaced in place, in the input's order.
    pub changed: Vec<String>,
    /// The new objects' persistent ids, in the order of their `add`s.
    pub created: Vec<String>,
    /// The objects deleted, in the input's order.
    pub removed: Vec<String>,
    /// The document's revision after the write, as decimal text. Inside an
    /// open transaction or group the write joins it, and the revision
    /// changes when that ends.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// What `cad.entities.edit` would write (plan mode); nothing is written.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntitiesEditPlan {
    /// The objects updated or replaced, each as execute would write it, with
    /// its own slot (`id`), in the input's order.
    pub changed: Vec<Entity>,
    /// The new objects as execute would write them, `id` 0 (their slots are
    /// given when they are written), in the order of their `add`s.
    pub created: Vec<Entity>,
    /// The ids of the objects execute would delete, in the input's order.
    pub removed: Vec<String>,
    /// The document revision the plan was made against. Give it as
    /// `expectedRevision` to write exactly this plan, or nothing.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
