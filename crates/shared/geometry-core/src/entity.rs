//! Drawing objects and their geometry: the 13
//! kinds, and the helpers every tool and view uses (vertices, outlines,
//! bounds, anchors, lengths, areas). An entity keeps the fields the core
//! does not interpret (id, layer, colour, attributes, label, symbol) as they
//! came, so an operation that gives back a changed geometry gives them back
//! unchanged (docs/adr/0008).

use std::borrow::Cow;

use crate::api::json::{FromJson, Json, ToJson, write_str};
use crate::api::{Op, json};
use crate::coords::Coords;
use crate::geom::arc::{
    ArcGeom, DEFAULT_STEP, arc_end, arc_length, arc_mid, arc_start, tessellate_arc,
};
use crate::geom::arrangement::Ring;
use crate::geom::bulge::{bulge_path_length, bulge_path_outline, bulge_ring_area, has_bulges};
use crate::geom::dimension::{DimensionGeom, DimensionLayout, is_new_kind, layout_dimension};
use crate::geom::ellipse::{
    EllipseGeom, ellipse_area, ellipse_length, ellipse_point, is_full_ellipse, quadrant_params,
    tessellate_ellipse,
};
use crate::geom::leader;
use crate::geom::spline::{catmull_rom, spline_length};
use crate::geometry::{
    Bounds, centroid, empty_bounds, extend_bounds, path_length, point_in_polygon, signed_area,
};
use crate::op;
use crate::text::{Font, TextAlign};
use crate::vec2::Vec2;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
#[path = "entity/outlines.rs"]
mod outlines;
pub use outlines::*;
#[path = "entity/text_place.rs"]
mod text_place;
pub use text_place::*;
#[path = "entity/text_json.rs"]
mod text_json;
#[path = "entity/z_json.rs"]
mod z_json;
use kentos_num::{PI, TAU, cos, maximum, sin};
pub use text_json::*;

/// Half-length (1000 km) an infinite line gets when it meets finite geometry
/// on the CPU (`CONSTRUCTION_REACH`).
pub const CONSTRUCTION_REACH: f64 = 1e6;

/// An insert's attributes as the object holds them (`attrs`, docs/adr/0144
/// §7): its block's attribute texts show the value under their tag.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Attrs(pub Vec<(String, Json)>);

impl Attrs {
    /// The value under `tag` an attribute text shows: a text that is not empty.
    pub fn shown(&self, tag: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(k, _)| k == tag)
            .and_then(|(_, v)| match v {
                Json::Str(s) if !s.is_empty() => Some(s.as_str()),
                _ => None,
            })
    }
}

/// Where an insert shows its block's movable attributes (`attributePlaces`, docs/adr/0317 §1): each tag's point in the
/// definition's coordinates.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Places(pub Vec<(String, Vec2)>);

/// A dynamic block's insert's parameter values (`parameters`, docs/adr/0318 §3), sorted by name: those that differ
/// from the definition's defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct Params(pub Vec<(String, ParamValue)>);

/// An insert's clipping (`clipping`, docs/adr/0351 §1): its boundary in the definition's coordinates, whether the
/// outside is kept, and whether its frame is drawn and plotted with the content.
#[derive(Clone, Debug, PartialEq)]
pub struct Clipping {
    pub ring: Vec<Vec2>,
    pub inverted: bool,
    pub plot_frame: bool,
}

impl Clipping {
    /// The insert's `clipping` field, when it reads as one (three corners at least, all finite).
    fn of(v: &Json) -> Option<Clipping> {
        let Json::Arr(list) = v.get("boundary") else {
            return None;
        };
        let ring: Vec<Vec2> = list
            .iter()
            .filter_map(|p| Vec2::from_json(p).ok())
            .collect();
        if ring.len() < 3
            || ring.len() != list.len()
            || ring.iter().any(|p| !(p.x.is_finite() && p.y.is_finite()))
        {
            return None;
        }
        Some(Clipping {
            ring,
            inverted: matches!(v.get("inverted"), Json::Bool(true)),
            plot_frame: matches!(v.get("frame"), Json::Str(f) if f == "plot"),
        })
    }
}

/// A parameter's value: a flip, a number (a length, an angle in radians), a name or a point of the definition.
#[derive(Clone, Debug, PartialEq)]
pub enum ParamValue {
    Flag(bool),
    Number(f64),
    Text(String),
    Point(Vec2),
}

impl Params {
    pub fn of(&self, name: &str) -> Option<&ParamValue> {
        self.0.iter().find(|(k, _)| k == name).map(|(_, v)| v)
    }

    /// These values with `name` set to `value`, in the names' order (the contract's map keeps them sorted).
    pub fn with(&self, name: &str, value: ParamValue) -> Params {
        let mut list: Vec<(String, ParamValue)> =
            self.0.iter().filter(|(k, _)| k != name).cloned().collect();
        list.push((name.to_owned(), value));
        list.sort_by(|a, b| a.0.cmp(&b.0));
        Params(list)
    }

    /// The values as one text, a variant's key: the same values give the same text.
    pub fn key(&self) -> String {
        let mut out = String::new();
        for (k, v) in &self.0 {
            out.push_str(k);
            out.push('=');
            match v {
                ParamValue::Flag(b) => out.push_str(if *b { "1" } else { "0" }),
                ParamValue::Number(x) => out.push_str(&format!("{:x}", x.to_bits())),
                ParamValue::Text(t) => {
                    out.push('"');
                    out.push_str(t);
                    out.push('"');
                }
                ParamValue::Point(q) => {
                    out.push_str(&format!("{:x},{:x}", q.x.to_bits(), q.y.to_bits()))
                }
            }
            out.push(';');
        }
        out
    }
}

impl Places {
    /// The point `tag`'s text stands at, when the insert moved it.
    pub fn of(&self, tag: &str) -> Option<Vec2> {
        self.0.iter().find(|(k, _)| k == tag).map(|(_, p)| *p)
    }
}

/// A hatch's pattern (docs/adr/0186 §1): `solid`, `lines`, `cross`,
/// `pattern` (its line families, named and scaled) or `gradient`.
#[derive(Clone, Debug, PartialEq)]
pub struct HatchPattern {
    pub kind: String,
    /// Degrees: the lines', the pattern's turn or the gradient's direction.
    pub angle: f64,
    /// Metres between user-defined lines.
    pub spacing: f64,
    pub name: Option<String>,
    /// A pattern's metres per unit of its definition.
    pub scale: Option<f64>,
    pub lines: Option<Vec<crate::geom::hatch_pattern::PatternLine>>,
    pub gradient: Option<crate::geom::hatch_pattern::Gradient>,
    /// Where its lines are anchored in the world (docs/adr/0331 §2); none: the world's origin.
    pub origin: Option<crate::Vec2>,
    /// A tile pattern's drawing (docs/adr/9388), carried through as it is: a move, turn or scale changes the pattern's
    /// angle and scale, never the tile's own numbers.
    pub tile: Option<PatternTile>,
}

crate::json_struct!(HatchPattern { kind => "type", angle, spacing, name, scale, lines, gradient, origin, tile });

/// A tile pattern's drawing (docs/adr/9388): `svg` or `raster`, the style library's asset, its size and an SVG's spacing
/// and stagger, in the pattern's unit.
#[derive(Clone, Debug, PartialEq)]
pub struct PatternTile {
    pub kind: String,
    pub asset: String,
    pub size: f64,
    pub spacing: Option<[f64; 2]>,
    pub stagger: Option<bool>,
}

crate::json_struct!(PatternTile {
    kind,
    asset,
    size,
    spacing,
    stagger
});

impl HatchPattern {
    /// A user-defined pattern: solid, lines or crossed lines.
    pub fn user(kind: &str, angle: f64, spacing: f64) -> Self {
        Self {
            kind: kind.to_owned(),
            angle,
            spacing,
            name: None,
            scale: None,
            lines: None,
            gradient: None,
            origin: None,
            tile: None,
        }
    }
}

/// The objects a hatch's region follows (docs/adr/0186 §6, 0328 §3), by
/// their persistent ids: the closed object (`outer`) or the objects whose
/// line work closes its face (`bounds`), its islands, the texts and inserts
/// left open, and the point clicked inside.
#[derive(Clone, Debug, PartialEq)]
pub struct HatchAssoc {
    /// The gap a face's line work was closed across (docs/adr/0329 §3).
    pub gap: Option<f64>,
    pub outer: Option<String>,
    pub bounds: Option<Vec<String>>,
    pub islands: Option<Vec<String>>,
    pub cutouts: Option<Vec<String>>,
    pub seed: Vec2,
}

crate::json_struct!(HatchAssoc {
    gap,
    outer,
    bounds,
    islands,
    cutouts,
    seed
});

/// A boundary edge that is no line or circular arc (docs/adr/0328 §1): an
/// ellipse's arc from `t0` to `t1` (counter-clockwise when `t1` is past
/// `t0`), or a NURBS curve run whole.
#[derive(Clone, Debug, PartialEq)]
pub enum HatchCurve {
    Ellipse {
        c: Vec2,
        major: Vec2,
        ratio: f64,
        t0: f64,
        t1: f64,
    },
    Nurbs {
        degree: usize,
        ctrl: Vec<Vec2>,
        knots: Vec<f64>,
        weights: Option<Vec<f64>>,
    },
}

crate::json_tagged!(HatchCurve, "kind",
    Ellipse => "ellipse" { c, major, ratio, t0, t1 },
    Nurbs => "nurbs" { degree, ctrl, knots, weights },
);

/// A closed loop of a hatch's boundary (docs/adr/0328 §1): edge `i` from
/// `pts[i]` to the next, straight, an arc of `bulges[i]` or `curves[i]`.
#[derive(Clone, Debug, PartialEq)]
pub struct HatchLoop {
    pub pts: Vec<Vec2>,
    pub bulges: Option<Vec<f64>>,
    pub curves: Option<Vec<Option<HatchCurve>>>,
}

crate::json_struct!(HatchLoop {
    pts,
    bulges,
    curves
});

/// A part of a multi-part area past its first (docs/adr/0143): its ring in
/// vertex + bulge form and its holes, as the area's own fields hold the
/// first part's. Its vertices' elevations stay with the host, as a hole's do.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub pts: Coords,
    pub bulges: Option<Vec<f64>>,
    pub holes: Option<Vec<Ring>>,
}

/// A point of a multi-point object past its first (docs/adr/0174): its
/// place and elevation, as the point's own fields hold the first's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointPart {
    pub p: Vec2,
    pub z: Option<f64>,
}

/// A table's merged range: `rows` × `cols` cells from row `row`, column `col` (docs/adr/0184 §1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellRange {
    pub row: usize,
    pub col: usize,
    pub rows: usize,
    pub cols: usize,
}

crate::json_struct!(CellRange {
    row,
    col,
    rows,
    cols
});

/// A table broken into parts (docs/adr/1030 §7): each part at most `height` metres deep, the next `gap` metres along
/// its rows from the one before, the heading row drawn again at the top of each unless `once`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableBreaks {
    pub height: f64,
    pub gap: Option<f64>,
    pub once: Option<bool>,
}

crate::json_struct!(TableBreaks { height, gap, once });

/// A style over a table's range of cells (docs/adr/0327 §1): what it sets, a later over an earlier.
#[derive(Clone, Debug, PartialEq)]
pub struct CellLook {
    pub row: usize,
    pub col: usize,
    pub rows: usize,
    pub cols: usize,
    pub align: Option<String>,
    pub bold: Option<bool>,
    pub color: Option<String>,
    pub fill: Option<String>,
    pub decimals: Option<usize>,
    /// A table style's cell style (docs/adr/1127 §1): its words' height and its horizontal and vertical margins,
    /// metres; its borders' weight on the paper (mm) and colour. None draws the table's own.
    pub height: Option<f64>,
    pub margin: Option<f64>,
    pub vmargin: Option<f64>,
    pub border_weight: Option<f64>,
    pub border_color: Option<String>,
}

crate::json_struct!(CellLook {
    row,
    col,
    rows,
    cols,
    align,
    bold,
    color,
    fill,
    decimals,
    height,
    margin,
    vmargin,
    border_weight => "borderWeight",
    border_color => "borderColor"
});

impl CellLook {
    /// Whether the cell at `row`, `col` is in its range.
    pub fn holds(&self, row: usize, col: usize) -> bool {
        row >= self.row
            && row < self.row + self.rows
            && col >= self.col
            && col < self.col + self.cols
    }
}

impl CellRange {
    /// Whether the cell at `row`, `col` is in it.
    pub fn holds(&self, row: usize, col: usize) -> bool {
        row >= self.row
            && row < self.row + self.rows
            && col >= self.col
            && col < self.col + self.cols
    }
}

impl Part {
    /// The part as a one-part area.
    pub fn shape(&self) -> Shape {
        Shape::Polygon {
            pts: self.pts.clone(),
            bulges: self.bulges.clone(),
            holes: self.holes.clone(),
            parts: None,
        }
    }
}

/// The geometry of an entity, tagged by `kind` in its JSON.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Point {
        p: Vec2,
        z: Option<f64>,
        /// A multi-point object's points past its first, whose own are the
        /// fields above (docs/adr/0174); `point_parts` takes it point by point.
        parts: Option<Vec<PointPart>>,
    },
    Line {
        a: Vec2,
        b: Vec2,
        /// Its ends' Zs: none for an XY line (docs/adr/9407 §2; two numbers, not a path's column, for the most
        /// numerous objects). The JSON writes them in its two points (§5).
        za: Option<f64>,
        zb: Option<f64>,
    },
    Polyline {
        pts: Coords,
        bulges: Option<Vec<f64>>,
        holes: Option<Vec<Ring>>,
        /// A multi-part polyline's parts past its first, whose own are the
        /// fields above, open and without holes (docs/adr/0174); `path_parts`
        /// takes it part by part.
        parts: Option<Vec<Part>>,
        /// A closed line, not an area: its last vertex joins its first by the
        /// edge `bulges`' last gives (docs/adr/0258 §1). One part only.
        closed: bool,
        /// Each edge's start and end width, in the drawing's length, one per
        /// vertex (the last is the closing edge's); drawn as a band, not as a
        /// line weight (docs/adr/0258 §2). The edits compute without them:
        /// the application carries them to what an edit writes. One part only.
        widths: Option<Vec<[f64; 2]>>,
    },
    Polygon {
        pts: Coords,
        bulges: Option<Vec<f64>>,
        holes: Option<Vec<Ring>>,
        /// A multi-part area's parts past its first, whose own are the
        /// fields above (docs/adr/0143); `area_parts` takes it part by part.
        parts: Option<Vec<Part>>,
    },
    /// A circle, an arc and an ellipse lie in a level plane: `z` is its Z, none for an XY one (docs/adr/9407 §2,
    /// decision 18). So do a text, a hatch, a block's placing, a leader, a table and an image.
    Circle {
        c: Vec2,
        r: f64,
        z: Option<f64>,
    },
    Arc {
        c: Vec2,
        r: f64,
        a0: f64,
        a1: f64,
        z: Option<f64>,
    },
    Ellipse {
        c: Vec2,
        major: Vec2,
        ratio: f64,
        t0: f64,
        t1: f64,
        z: Option<f64>,
    },
    Xline {
        p: Vec2,
        dir: Vec2,
    },
    Ray {
        p: Vec2,
        dir: Vec2,
    },
    Spline {
        pts: Coords,
        closed: bool,
    },
    /// A general NURBS curve (docs/adr/0259): its source numbers, never
    /// rounded; `geom::nurbs` evaluates it. The fit points, their tangents and
    /// tolerance are kept beside them and transformed with them; an edit that
    /// changes the curve's shape drops them.
    Nurbs {
        degree: usize,
        ctrl: Coords,
        knots: Vec<f64>,
        weights: Option<Vec<f64>>,
        closed: bool,
        periodic: bool,
        fit: Option<Coords>,
        fit_tolerance: Option<f64>,
        tangents: Option<[Option<Vec2>; 2]>,
    },
    Text {
        p: Vec2,
        text: String,
        height: f64,
        rotation: f64,
        /// Which point of the text `p` is; none: the left of its baseline (docs/adr/0145).
        align: Option<TextAlign>,
        /// The letters' width times this; none: 1.
        width_factor: Option<f64>,
        /// `Some(true)`: its box is filled with the drawing area's colour first; never `Some(false)`.
        mask: Option<bool>,
        /// A multi-line text's box width, metres, line spacing and letter
        /// formats (docs/adr/0182, `text::paragraph`); none: as a text always was.
        box_width: Option<f64>,
        line_spacing: Option<f64>,
        runs: Option<Vec<crate::text::paragraph::Run>>,
        /// Its indents, tabs and columns (docs/adr/0324 §1); none: none.
        flow: Option<Box<crate::text::paragraph::Flow>>,
        /// Its style, typeface, bold, italic and slant (docs/adr/0183 §2).
        face: crate::text::face::Face,
        /// The curve its letters stand on, in its frame (docs/adr/0196); none: straight.
        path: Option<crate::text::along::Curve>,
        /// Its plane's Z (decision 18 of docs/adr/9407); none: XY.
        z: Option<f64>,
    },
    Dimension {
        a: Vec2,
        b: Vec2,
        offset: f64,
        height: f64,
        text: Option<String>,
        style: Option<String>,
        angle: Option<f64>,
        c: Option<Vec2>,
        /// The value over the drawing's background; a slope's elevations (docs/adr/0147).
        mask: Option<bool>,
        za: Option<f64>,
        zb: Option<f64>,
        /// Its style, arrowheads, sizes, value's place and writing (docs/adr/0183 §3).
        look: Box<crate::geom::dimension::Look>,
    },
    Hatch {
        ring: Vec<Vec2>,
        holes: Option<Vec<Vec<Vec2>>>,
        pattern: Box<HatchPattern>,
        /// The objects its region follows (docs/adr/0186 §6).
        assoc: Option<Box<HatchAssoc>>,
        /// Its boundary exact, the ring and holes drawn from it (docs/adr/0328 §1).
        boundary: Option<Vec<HatchLoop>>,
        /// Its plane's Z (decision 18 of docs/adr/9407); none: XY.
        z: Option<f64>,
    },
    /// A block placed in the drawing (docs/adr/0144): the definition `block`
    /// (its id) moved from its base point to `p`, mirrored in its x axis when
    /// `mirror`, scaled by `scale` and turned by `rotation` (radians) about
    /// `p`. Its own geometry is the insertion point until the store expands
    /// the definition; the transforms compose its similarity exactly.
    Insert {
        block: String,
        p: Vec2,
        scale: f64,
        /// Its own y factor (docs/adr/0315 §3), positive and finite; none: `scale` (uniform). Its pieces are
        /// placed by an affine then: a circle becomes the exact ellipse of its image.
        y_scale: Option<f64>,
        rotation: f64,
        /// `Some(true)` when mirrored; never `Some(false)` (a file writes no false).
        mirror: Option<bool>,
        /// The Z of the plane its block's base point is placed in (decision 18 of docs/adr/9407); none: XY.
        z: Option<f64>,
        /// Its attributes: what its block's attribute texts show (§7). Not
        /// the geometry's JSON: an entity's `attrs` stay among its other
        /// fields, where they were, and are read into it as well.
        attrs: Option<Attrs>,
        /// Where it shows its block's movable attributes (docs/adr/0317 §1): a tag's text at this point of the
        /// definition's coordinates. Read from the entity's `attributePlaces`, which stay among its other fields.
        places: Option<Places>,
        /// Its dynamic block's parameter values that differ from their defaults (docs/adr/0318 §3). Read from the
        /// entity's `parameters`, which stay among its other fields.
        params: Option<Params>,
        /// Its clipping (docs/adr/0351 §1). Read from the entity's `clipping`, which stays among its other fields.
        clip: Option<std::sync::Arc<Clipping>>,
    },
    /// A leader (docs/adr/0146): an arrowhead at `pts[0]`, a line through
    /// `pts` and, with a note, a landing from the last vertex along the
    /// note's direction (`rotation`, degrees) and the note past it. The
    /// arrowhead and the landing are measured by the note's `height`.
    Leader {
        pts: Vec<Vec2>,
        /// The note; none: the arrow alone. Never empty.
        text: Option<String>,
        height: f64,
        rotation: f64,
        /// The arrowhead's name (`open`, `dot`, `none` and the DXF's others,
        /// `geom::arrowhead`); none: a filled triangle.
        arrow: Option<String>,
        /// The arrowhead's length, times the note's height; none: 1 (docs/adr/0205 §7).
        arrow_size: Option<f64>,
        /// `Some(true)`: the note's box is filled with the drawing area's colour first.
        mask: Option<bool>,
        /// Its other arms, each from its tip to the last vertex (docs/adr/0326 §1).
        arms: Option<Vec<crate::geom::leader::Arm>>,
        /// Its content blocks' ids (docs/adr/0326 §2): with some, it has a landing and no note.
        blocks: Option<Vec<String>>,
        /// Its plane's Z (decision 18 of docs/adr/9407); none: XY.
        z: Option<f64>,
    },
    /// A table (docs/adr/0184): rows and columns of one-line cells hanging
    /// from `p`, its top left corner, turned `rotation` degrees; its rows'
    /// heights and columns' widths, its cells' words row by row, its merged
    /// ranges, its columns' alignments (`left`, `center`, `right`), its
    /// heading row, which lines it draws (`outer`, `rows`, `none`; none: all)
    /// and its cells' face; its source (docs/adr/0184 §5) as it is written,
    /// which the core carries through and does not read.
    Table {
        p: Vec2,
        rotation: f64,
        height: f64,
        rows: Vec<f64>,
        columns: Vec<f64>,
        cells: Vec<Vec<String>>,
        merges: Option<Vec<CellRange>>,
        aligns: Option<Vec<String>>,
        header: Option<bool>,
        grid: Option<String>,
        /// Its frame's width, metres: the outline drawn as a band (docs/adr/0184 §2).
        frame: Option<f64>,
        source: Option<Box<crate::api::json::Json>>,
        /// Its cells' styles (docs/adr/0327 §1).
        styles: Option<Vec<CellLook>>,
        /// Its parts (docs/adr/1030 §7); none: one part.
        breaks: Option<Box<TableBreaks>>,
        face: Box<crate::text::face::Face>,
        /// Its plane's Z (decision 18 of docs/adr/9407); none: XY.
        z: Option<f64>,
    },
    /// A picture (docs/adr/0192): its frame from `p`, its lower left corner,
    /// `width` along and `height` up, turned `rotation` radians about `p`,
    /// the picture upside down in it when `mirror`; its source (`asset` or
    /// `file`), its clip in its own fractions and its opacity, which the
    /// style engine draws with (`geom::image`).
    Image {
        p: Vec2,
        width: f64,
        height: f64,
        rotation: f64,
        mirror: Option<bool>,
        asset: Option<String>,
        file: Option<String>,
        clip: Option<Vec<Vec2>>,
        opacity: Option<f64>,
        /// Its plane's Z (decision 18 of docs/adr/9407); none: XY.
        z: Option<f64>,
    },
    /// A raster (docs/adr/0204 §2): its pixels placed by `affine`
    /// (`[x₀, a, b, y₀, c, d]`, GDAL's order: pixel corner (i, j) at
    /// x₀ + a·i + b·j, y₀ + c·i + d·j), `width` × `height` pixels; its bands,
    /// samples, source, system, look (the contract's JSON) and opacity, which
    /// the core carries through and the raster pass draws with (`geom::raster`).
    Raster {
        affine: [f64; 6],
        width: f64,
        height: f64,
        bands: f64,
        sample: String,
        asset: Option<String>,
        file: Option<String>,
        /// An address read by ranges (docs/adr/0207 §1).
        url: Option<String>,
        srid: f64,
        style: Box<crate::api::json::Json>,
        opacity: Option<f64>,
        /// A NetCDF variable and its slice (the contract's JSON; docs/adr/0243 §6).
        dataset: Option<Box<crate::api::json::Json>>,
        /// A GeoPackage tile table it shows from `file` (the contract's JSON; docs/adr/0627 §3).
        tiles: Option<Box<crate::api::json::Json>>,
    },
    /// A point cloud (docs/adr/0207 §3): its files' bounds together
    /// (`[x₁, y₁, z₁, x₂, y₂, z₂]`), its points, its files (the contract's
    /// JSON), system, look and opacity, which the core carries through and the
    /// points pass draws with; the core sees its plan's rectangle (`geom::pointcloud`).
    PointCloud {
        bounds: [f64; 6],
        count: f64,
        sources: crate::api::json::Json,
        srid: f64,
        style: crate::api::json::Json,
        opacity: Option<f64>,
    },
    /// A record without a geometry (docs/adr/0410): a table's row. It has no vertices, edges or
    /// bounds; the store keeps it undrawn, unpicked and unsnapped.
    Record {},
    /// A wall (docs/adr/0339): its path (the base line, bulges one per vertex) and the rest of its source; the store
    /// draws, picks and snaps it by its pieces (`geom::wall::pieces`), its grips, stretch and transforms act on its path.
    Wall {
        pts: Vec<Vec2>,
        bulges: Option<Vec<f64>>,
        wall: Box<crate::geom::wall::Spec>,
    },
    /// A door, window or bare opening in a wall (docs/adr/0341): its place along its wall, its width and its jambs'
    /// four points (its own geometry); the store draws, picks and snaps it by its symbol (`geom::opening::symbol`) and
    /// cuts its wall's lines where its jambs are (its wall's id the host's, `Store::set_hosts`).
    Opening {
        at: f64,
        width: f64,
        place: Vec<Vec2>,
        opening: Box<crate::geom::opening::Spec>,
    },
    /// A space (docs/adr/0342): its boundary's parts, each an outer ring and holes, and what its label and its
    /// following need; the store draws it by its rings and label (`geom::space::pieces`).
    Space {
        parts: Vec<crate::geom::arrangement::Area>,
        space: crate::geom::space::Spec,
    },
    /// A grid (docs/adr/0343): its start and end (a bulge an arc), its label and bubbles; drawn by `geom::arch`.
    Grid {
        pts: Vec<Vec2>,
        bulges: Option<Vec<f64>>,
        grid: crate::geom::arch::GridSpec,
    },
    /// A column (docs/adr/0343): its centre and outline.
    Column {
        at: Vec2,
        column: crate::geom::arch::ColumnSpec,
    },
    /// A beam (docs/adr/8041 §1): its axis and its band, drawn dashed over the plan's cut.
    Beam {
        pts: Vec<Vec2>,
        beam: crate::geom::beam::BeamSpec,
    },
    /// A roof (docs/adr/8044 §1): its eaves line and each edge's slope; its plan its faces' lines, arrows and heights.
    Roof {
        pts: Vec<Vec2>,
        roof: crate::geom::roof::RoofSpec,
    },
    /// A railing (docs/adr/8045 §3): its line, the middle of its top rail; its plan its top rail's two faces.
    Railing {
        pts: Vec<Vec2>,
        railing: crate::geom::railing::RailingSpec,
    },
    /// A stair (docs/adr/0343): its walking line and its flights.
    Stair {
        pts: Vec<Vec2>,
        stair: crate::geom::arch::StairSpec,
    },
    /// A ramp (docs/adr/0343): its centre line, width and rise.
    Ramp {
        pts: Vec<Vec2>,
        ramp: crate::geom::arch::RampSpec,
    },
    /// A tag (docs/adr/0344): its middle, words, frame and the point it ties to; drawn by `geom::tag`.
    Tag {
        at: Vec2,
        tag: crate::geom::tag::Spec,
    },
    /// A view mark (docs/adr/0345): its points, form and bubble words; drawn by `geom::viewmark`.
    ViewMark {
        points: Vec<Vec2>,
        mark: crate::geom::viewmark::Spec,
    },
}

crate::json_tagged!(Shape, "kind",
    Circle => "circle" { c, r, z },
    Arc => "arc" { c, r, a0, a1, z },
    Ellipse => "ellipse" { c, major, ratio, t0, t1, z },
    Xline => "xline" { p, dir },
    Ray => "ray" { p, dir },
    Spline => "spline" { pts, closed },
    // A NURBS curve's tangents are the typed hosts' (docs/adr/0259): the JSON API reads it without them.
    Nurbs => "nurbs" { degree, ctrl, knots, weights, closed, periodic, fit, fit_tolerance => "fitTolerance"; tangents },
    Text => "text" { p, text, height, rotation, align, width_factor => "widthFactor", mask, box_width => "boxWidth", line_spacing => "lineSpacing", runs, flow => "layout", path, z & face: crate::text::face::Face },
    Hatch => "hatch" { ring, holes, pattern, assoc, boundary, z },
    Insert => "insert" { block, p, scale, y_scale => "yScale", rotation, mirror, z; attrs, places, params, clip },
    Leader => "leader" { pts, text, height, rotation, arrow, arrow_size => "arrowSize", mask, arms, blocks, z },
    Table => "table" { p, rotation, height, rows, columns, cells, merges, aligns, header, grid, frame, source, styles, breaks, z & face: Box<crate::text::face::Face> },
    Image => "image" { p, width, height, rotation, mirror, asset, file, clip, opacity, z },
    Raster => "raster" { affine, width, height, bands, sample, asset, file, url, srid, style, opacity, dataset, tiles },
    PointCloud => "pointcloud" { bounds, count, sources, srid, style, opacity },
    Record => "record" {},
    Wall => "wall" { pts, bulges & wall: Box<crate::geom::wall::Spec> },
    Opening => "opening" { at, width, place & opening: Box<crate::geom::opening::Spec> },
    Space => "space" { parts & space: crate::geom::space::Spec },
    Grid => "grid" { pts, bulges & grid: crate::geom::arch::GridSpec },
    Column => "column" { at & column: crate::geom::arch::ColumnSpec },
    Stair => "stair" { pts & stair: crate::geom::arch::StairSpec },
    Ramp => "ramp" { pts & ramp: crate::geom::arch::RampSpec },
    Beam => "beam" { pts & beam: crate::geom::beam::BeamSpec },
    Roof => "roof" { pts & roof: crate::geom::roof::RoofSpec },
    Railing => "railing" { pts & railing: crate::geom::railing::RailingSpec },
    Tag => "tag" { at & tag: crate::geom::tag::Spec },
    ViewMark => "viewmark" { points & mark: crate::geom::viewmark::Spec };
    // Their points carry their Zs (docs/adr/9407 §5). A closed polyline and its widths (docs/adr/0258) are the typed
    // hosts': the JSON API reads it open and without them.
    by z_json {
        Point => "point",
        Line => "line",
        Polyline => "polyline",
        Polygon => "polygon",
        Dimension => "dimension",
    }
);

impl Shape {
    /// The Z of the level plane the shape lies in: a circle's, an arc's, an ellipse's, a text's, a hatch's, a block's
    /// placing's, a leader's, a table's and an image's (docs/adr/9407 decision 18). None for an XY one and for the
    /// other kinds, whose Zs are their points'.
    pub fn plane_z(&self) -> Option<f64> {
        match self {
            Shape::Circle { z, .. }
            | Shape::Arc { z, .. }
            | Shape::Ellipse { z, .. }
            | Shape::Text { z, .. }
            | Shape::Hatch { z, .. }
            | Shape::Insert { z, .. }
            | Shape::Leader { z, .. }
            | Shape::Table { z, .. }
            | Shape::Image { z, .. } => *z,
            _ => None,
        }
    }

    /// Its plane's Z to write: the kinds of [`Shape::plane_z`]; none for the other kinds.
    pub fn plane_z_mut(&mut self) -> Option<&mut Option<f64>> {
        match self {
            Shape::Circle { z, .. }
            | Shape::Arc { z, .. }
            | Shape::Ellipse { z, .. }
            | Shape::Text { z, .. }
            | Shape::Hatch { z, .. }
            | Shape::Insert { z, .. }
            | Shape::Leader { z, .. }
            | Shape::Table { z, .. }
            | Shape::Image { z, .. } => Some(z),
            _ => None,
        }
    }

    /// Whether the shape holds a Z anywhere: its plane's, a point's (a multi-point's other points' too), a line end's,
    /// a path's vertex's (its holes' and its parts' too), a curve's point's or a dimension's point's.
    pub fn has_z(&self) -> bool {
        let ring = |h: &Ring| h.pts.has_z();
        match self {
            Shape::Point { z, parts, .. } => {
                z.is_some() || parts.iter().flatten().any(|q| q.z.is_some())
            }
            Shape::Line { za, zb, .. } | Shape::Dimension { za, zb, .. } => {
                za.is_some() || zb.is_some()
            }
            Shape::Polyline {
                pts, holes, parts, ..
            }
            | Shape::Polygon {
                pts, holes, parts, ..
            } => {
                pts.has_z()
                    || holes.iter().flatten().any(ring)
                    || parts
                        .iter()
                        .flatten()
                        .any(|q| q.pts.has_z() || q.holes.iter().flatten().any(ring))
            }
            Shape::Spline { pts, .. } => pts.has_z(),
            Shape::Nurbs { ctrl, fit, .. } => {
                ctrl.has_z() || fit.as_ref().is_some_and(Coords::has_z)
            }
            _ => self.plane_z().is_some(),
        }
    }

    /// Every Z the shape holds ([`Shape::has_z`]'s) raised by `by`: a block's piece lifted by its insert's plane, whose
    /// Zs are its definition's from the base point (docs/adr/9407 decision 19). A missing Z stays missing; a shape
    /// without any stays without.
    pub fn raise_z(&mut self, by: f64) {
        let up = |z: &mut Option<f64>| {
            if let Some(z) = z {
                *z += by;
            }
        };
        let ring = |h: &mut Ring| h.pts.raise(by);
        match self {
            Shape::Point { z, parts, .. } => {
                up(z);
                parts.iter_mut().flatten().for_each(|q| up(&mut q.z));
            }
            Shape::Line { za, zb, .. } | Shape::Dimension { za, zb, .. } => {
                up(za);
                up(zb);
            }
            Shape::Polyline {
                pts, holes, parts, ..
            }
            | Shape::Polygon {
                pts, holes, parts, ..
            } => {
                pts.raise(by);
                holes.iter_mut().flatten().for_each(ring);
                for q in parts.iter_mut().flatten() {
                    q.pts.raise(by);
                    q.holes.iter_mut().flatten().for_each(ring);
                }
            }
            Shape::Spline { pts, .. } => pts.raise(by),
            Shape::Nurbs { ctrl, fit, .. } => {
                ctrl.raise(by);
                if let Some(fit) = fit {
                    fit.raise(by);
                }
            }
            other => {
                if let Some(z) = other.plane_z_mut() {
                    up(z);
                }
            }
        }
    }

    /// Whether every Z the shape holds ([`Shape::has_z`]'s) is finite: [`Shape::raise_z`] may carry one past the
    /// largest double (Taşı's `dz`, docs/adr/9407 decision 34).
    pub fn z_finite(&self) -> bool {
        let finite = |z: &Option<f64>| z.is_none_or(f64::is_finite);
        let ring = |h: &Ring| h.pts.z_finite();
        match self {
            Shape::Point { z, parts, .. } => {
                finite(z) && parts.iter().flatten().all(|q| finite(&q.z))
            }
            Shape::Line { za, zb, .. } | Shape::Dimension { za, zb, .. } => {
                finite(za) && finite(zb)
            }
            Shape::Polyline {
                pts, holes, parts, ..
            }
            | Shape::Polygon {
                pts, holes, parts, ..
            } => {
                pts.z_finite()
                    && holes.iter().flatten().all(ring)
                    && parts
                        .iter()
                        .flatten()
                        .all(|q| q.pts.z_finite() && q.holes.iter().flatten().all(ring))
            }
            Shape::Spline { pts, .. } => pts.z_finite(),
            Shape::Nurbs { ctrl, fit, .. } => {
                ctrl.z_finite() && fit.as_ref().is_none_or(Coords::z_finite)
            }
            other => finite(&other.plane_z()),
        }
    }

    /// The shape put in the level plane at `z`, as a piece of an object in that plane is (a circle's arc, an
    /// ellipse's parallel, an exploded text's line, a block's piece): a kind that lies in a plane takes it as its own;
    /// a line, a point (a multi-point's every point), a spline, a NURBS curve (its fit points too) and a path (its
    /// holes and parts too) without Zs take it at every vertex. Any other shape (a dimension, a construction line, an
    /// architectural element), and one that has Zs, stays as it is.
    pub fn put_in_plane(&mut self, z: Option<f64>) {
        let Some(z) = z.filter(|z| z.is_finite()) else {
            return;
        };
        if let Some(own) = self.plane_z_mut() {
            *own = Some(z);
            return;
        }
        if self.has_z() {
            return;
        }
        let level = |c: &mut Coords| *c = Coords::level_or_plane(c.xy().to_vec(), Some(z));
        match self {
            Shape::Line { za, zb, .. } => (*za, *zb) = (Some(z), Some(z)),
            Shape::Point { z: own, parts, .. } => {
                *own = Some(z);
                parts.iter_mut().flatten().for_each(|q| q.z = Some(z));
            }
            Shape::Spline { pts, .. } => level(pts),
            Shape::Nurbs { ctrl, fit, .. } => {
                level(ctrl);
                fit.iter_mut().for_each(level);
            }
            Shape::Polyline {
                pts, holes, parts, ..
            }
            | Shape::Polygon {
                pts, holes, parts, ..
            } => {
                level(pts);
                holes.iter_mut().flatten().for_each(|h| level(&mut h.pts));
                for q in parts.iter_mut().flatten() {
                    level(&mut q.pts);
                    q.holes.iter_mut().flatten().for_each(|h| level(&mut h.pts));
                }
            }
            _ => {}
        }
    }
}

/// An entity: its geometry and every other field, untouched and in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Entity {
    pub shape: Shape,
    pub rest: Vec<(String, Json)>,
}

impl Entity {
    /// Canonical native document geometry, including a polyline's typed-host fields.
    /// The legacy `FromJson`/Shape boundary keeps its existing defaults (ADR 0870).
    pub fn from_document_json(v: &Json) -> Result<Entity, String> {
        let mut entity = Self::from_json(v)?;
        if let Shape::Polyline { closed, widths, .. } = &mut entity.shape {
            *closed = match v.get("closed") {
                Json::Null => false,
                value => bool::from_json(value)?,
            };
            *widths = json::read_field(v, "widths")?;
            if widths
                .as_ref()
                .is_some_and(|ws| ws.iter().flatten().any(|w| !w.is_finite() || *w < 0.0))
            {
                return Err(
                    "widths: sonlu, negatif olmayan kenar genişlikleri bekleniyordu".into(),
                );
            }
        }
        Ok(entity)
    }

    pub fn new(shape: Shape) -> Entity {
        Entity {
            shape,
            rest: Vec::new(),
        }
    }

    /// The same entity with another geometry (`{ ...e, …geometry }`).
    pub fn with(&self, shape: Shape) -> Entity {
        Entity {
            shape,
            rest: self.rest.clone(),
        }
    }
}

impl FromJson for Entity {
    fn from_json(v: &Json) -> Result<Entity, String> {
        let Json::Obj(fields) = v else {
            return Err("nesne bekleniyordu".into());
        };
        // Native contracts omit false NURBS flags. Read that canonical
        // spelling too, including curves nested in blocks. An explicitly
        // supplied null/wrong type still fails the ordinary field reader.
        let normalized;
        let shape_value = if matches!(v.get("kind"), Json::Str(k) if k == "nurbs") {
            let mut f = fields.clone();
            for name in ["closed", "periodic"] {
                if !f.iter().any(|(key, _)| key == name) {
                    f.push((name.into(), Json::Bool(false)));
                }
            }
            normalized = Json::Obj(f);
            &normalized
        } else {
            v
        };
        let mut shape = Shape::from_json(shape_value)?;
        if let Shape::Insert { attrs, .. } = &mut shape
            && let Json::Obj(fields) = v.get("attrs")
        {
            *attrs = Some(Attrs(fields.clone()));
        }
        // Its moved attributes (docs/adr/0317 §1): points by tag, those that read.
        if let Shape::Insert { places, .. } = &mut shape
            && let Json::Obj(fields) = v.get("attributePlaces")
        {
            let read: Vec<(String, Vec2)> = fields
                .iter()
                .filter_map(|(k, p)| Vec2::from_json(p).ok().map(|p| (k.clone(), p)))
                .collect();
            if !read.is_empty() {
                *places = Some(Places(read));
            }
        }
        // Its parameter values (docs/adr/0318 §3): by name, those that read.
        if let Shape::Insert { params, .. } = &mut shape
            && let Json::Obj(fields) = v.get("parameters")
        {
            let mut read: Vec<(String, ParamValue)> = fields
                .iter()
                .filter_map(|(k, x)| {
                    let value = match x {
                        Json::Bool(b) => ParamValue::Flag(*b),
                        Json::Num(n) => ParamValue::Number(*n),
                        Json::Str(t) => ParamValue::Text(t.clone()),
                        Json::Obj(_) => ParamValue::Point(Vec2::from_json(x).ok()?),
                        _ => return None,
                    };
                    Some((k.clone(), value))
                })
                .collect();
            read.sort_by(|a, b| a.0.cmp(&b.0));
            if !read.is_empty() {
                *params = Some(Params(read));
            }
        }
        // Its clipping (docs/adr/0351 §1).
        if let Shape::Insert { clip, .. } = &mut shape
            && let Json::Obj(_) = v.get("clipping")
        {
            *clip = Clipping::of(v.get("clipping")).map(std::sync::Arc::new);
        }
        let kind = match v.get("kind") {
            Json::Str(k) => k.as_str(),
            _ => "",
        };
        let rest = fields
            .iter()
            .filter(|(k, _)| k != "kind" && !Shape::owns_field(kind, k))
            .cloned()
            .collect();
        Ok(Entity { shape, rest })
    }
}

impl ToJson for Entity {
    fn write_json(&self, out: &mut String) {
        out.push('{');
        let mut first = true;
        for (k, v) in &self.rest {
            if !first {
                out.push(',');
            }
            first = false;
            write_str(out, k);
            out.push(':');
            v.write_json(out);
        }
        self.shape.write_fields(out, &mut first);
        out.push('}');
    }
}

/// A dimension shape as the layout reads it.
pub fn dimension_geom(s: &Shape) -> Option<DimensionGeom> {
    match s {
        Shape::Dimension {
            a,
            b,
            offset,
            height,
            style,
            angle,
            c,
            za,
            zb,
            look,
            ..
        } => Some(DimensionGeom {
            a: *a,
            b: *b,
            offset: *offset,
            height: *height,
            style: style.clone(),
            angle: *angle,
            c: *c,
            za: *za,
            zb: *zb,
            look: *look.clone(),
        }),
        _ => None,
    }
}

pub fn ellipse_geom(c: Vec2, major: Vec2, ratio: f64, t0: f64, t1: f64) -> EllipseGeom {
    EllipseGeom {
        c,
        major,
        ratio,
        t0,
        t1,
    }
}

fn layout_of(s: &Shape) -> Option<DimensionLayout> {
    dimension_geom(s).and_then(|d| layout_dimension(&d))
}

pub fn tessellate_circle(c: Vec2, r: f64, segments: f64) -> Vec<Vec2> {
    let mut pts = Vec::new();
    let mut i = 0.0;
    while i < segments {
        let t = (i / segments) * PI * 2.0;
        pts.push(Vec2::new(c.x + cos(t) * r, c.y + sin(t) * r));
        i += 1.0;
    }
    pts
}

pub fn entity_bounds_in(e: &Shape, font: Font) -> Bounds {
    let mut b = empty_bounds();
    if is_multi_part(e) {
        // Every part's box (docs/adr/0143).
        for part in area_parts(e).iter() {
            let pb = entity_bounds_in(part, font);
            for q in [Vec2::new(pb.min_x, pb.min_y), Vec2::new(pb.max_x, pb.max_y)] {
                extend_bounds(&mut b, q, 0.0);
            }
        }
        return b;
    }
    match e {
        Shape::Circle { c, r, .. } => {
            extend_bounds(&mut b, *c, *r);
            return b;
        }
        // A wide polyline's band reaches past its line (docs/adr/0258 §2).
        Shape::Polyline {
            pts,
            bulges,
            closed,
            widths: Some(widths),
            ..
        } => {
            let band = crate::geom::band::band(pts, bulges.as_deref(), *closed, widths);
            for q in band.thin.iter().chain(&band.rings).flatten() {
                extend_bounds(&mut b, *q, 0.0);
            }
            if !band.thin.is_empty() || !band.rings.is_empty() {
                return b;
            }
        }
        Shape::Text { .. } => {
            for q in TextPlace::of(e)
                .map(|t| t.outline(font))
                .unwrap_or_default()
            {
                extend_bounds(&mut b, q, 0.0);
            }
            return b;
        }
        // Its body's outline (docs/adr/0339 §1); one that cannot be drawn its path's.
        Shape::Wall { pts, bulges, wall } => {
            if let Ok((ring, _)) = crate::geom::wall::body(pts, bulges.as_deref(), wall) {
                for q in ring {
                    extend_bounds(&mut b, q, 0.0);
                }
                return b;
            }
        }
        // Construction lines count by their base point only (zoom extents ignores their reach).
        Shape::Xline { p, .. } | Shape::Ray { p, .. } => {
            extend_bounds(&mut b, *p, 0.0);
            return b;
        }
        // Its vertices, its arrowhead, its landing and its note's box (docs/adr/0146 §4); its other arms and their
        // arrowheads (docs/adr/0326 §1).
        Shape::Leader { pts, .. } => {
            let laid = leader::layout_of(e);
            for (path, head) in leader::arm_layouts(e) {
                for q in path.into_iter().chain(head.reach()) {
                    extend_bounds(&mut b, q, 0.0);
                }
            }
            let reach = laid.iter().flat_map(leader::head_reach);
            let landing = laid.iter().filter_map(|l| l.landing.map(|[_, end]| end));
            let note = leader::note_place(e).map(|t| t.outline(font));
            for q in pts
                .iter()
                .copied()
                .chain(reach)
                .chain(landing)
                .chain(note.into_iter().flatten())
            {
                extend_bounds(&mut b, q, 0.0);
            }
            return b;
        }
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            ..
        } => {
            for q in tessellate_ellipse(&ellipse_geom(*c, *major, *ratio, *t0, *t1), 256.0) {
                extend_bounds(&mut b, q, 0.0);
            }
            return b;
        }
        _ => {}
    }
    let curved = match e {
        Shape::Arc { .. } | Shape::Spline { .. } | Shape::Dimension { .. } => true,
        Shape::Polyline { bulges, .. } | Shape::Polygon { bulges, .. } => {
            has_bulges(bulges.as_deref())
        }
        _ => false,
    };
    if curved {
        for q in entity_outline(e, 72.0) {
            extend_bounds(&mut b, q, 0.0);
        }
        if let Shape::Dimension {
            a,
            b: bb,
            height,
            style,
            ..
        } = e
        {
            // The new kinds' values stand away from their points (docs/adr/0147).
            let at = is_new_kind(style.as_deref())
                .then(|| layout_of(e).map(|l| l.text_at))
                .flatten()
                .unwrap_or(Vec2::new((a.x + bb.x) / 2.0, (a.y + bb.y) / 2.0));
            extend_bounds(&mut b, at, height * 2.0);
        }
        return b;
    }
    for q in entity_vertices(e) {
        extend_bounds(&mut b, q, 0.0);
    }
    b
}

/// The part a multi-part object's label goes on: an area's largest
/// (docs/adr/0143), a polyline's longest (docs/adr/0174), the first of
/// equals; any other object (a multi-point object too) is its own.
pub fn label_part(e: &Shape) -> Cow<'_, Shape> {
    let measure: fn(&Shape) -> Option<f64> = match e {
        Shape::Polygon { .. } if is_multi_part(e) => entity_area,
        Shape::Polyline { .. } if is_multi_part(e) => entity_length,
        _ => return Cow::Borrowed(e),
    };
    let mut parts = area_parts(e).into_owned();
    let mut best: Option<(f64, usize)> = None;
    for (i, part) in parts.iter().enumerate() {
        let m = measure(part).unwrap_or(0.0);
        if best.is_none_or(|(most, _)| m > most) {
            best = Some((m, i));
        }
    }
    match best {
        Some((_, i)) => Cow::Owned(parts.swap_remove(i)),
        None => Cow::Borrowed(e),
    }
}

/// Where a label sits; None for a path without vertices.
pub fn entity_anchor(e: &Shape) -> Option<Vec2> {
    Some(match e {
        // A multi-part area's or polyline's label goes on its `label_part`.
        Shape::Polygon { .. } | Shape::Polyline { .. } if is_multi_part(e) => {
            let part = label_part(e);
            return if is_multi_part(&part) {
                None
            } else {
                entity_anchor(&part)
            };
        }
        Shape::Polygon { pts, bulges, .. } => centroid(&polygon_ring(pts, bulges.as_deref())),
        Shape::Circle { c, .. } | Shape::Ellipse { c, .. } => *c,
        Shape::Arc { c, r, a0, a1, .. } => arc_mid(&ArcGeom {
            c: *c,
            r: *r,
            a0: *a0,
            a1: *a1,
        }),
        Shape::Line { a, b, .. } => Vec2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0),
        Shape::Polyline { pts, .. } | Shape::Spline { pts, .. } => {
            return pts.get(pts.len() / 2).copied();
        }
        Shape::Leader { pts, .. } | Shape::Wall { pts, .. } => {
            return pts.get(pts.len() / 2).copied();
        }
        // The middle between its jambs (docs/adr/0341 §2).
        Shape::Opening { place, .. } => return crate::geom::opening::centre(place),
        // Its label's place (docs/adr/0342 §2).
        Shape::Space { parts, .. } => return crate::geom::space::label_at(parts),
        // A grid's middle, a column's box's middle, a stair's or ramp's middle point (docs/adr/0343 §2, 0725 §2).
        Shape::Grid { pts, .. }
        | Shape::Stair { pts, .. }
        | Shape::Ramp { pts, .. }
        | Shape::Beam { pts, .. } => {
            return pts.get(pts.len() / 2).copied();
        }
        // A railing's middle point along its line (docs/adr/8045 §3).
        Shape::Railing { pts, .. } => return pts.get(pts.len() / 2).copied(),
        // A roof's eaves' middle (docs/adr/8044 §1).
        Shape::Roof { pts, .. } => {
            let n = pts.len() as f64;
            if n == 0.0 {
                return None;
            }
            Vec2::new(
                pts.iter().map(|q| q.x).sum::<f64>() / n,
                pts.iter().map(|q| q.y).sum::<f64>() / n,
            )
        }
        Shape::Column { at, column } => crate::geom::arch::column_center(*at, column),
        Shape::Tag { at, .. } => *at,
        Shape::ViewMark { points, .. } => *points.first()?,
        // The point halfway along the curve (docs/adr/0259 §2).
        Shape::Nurbs { ctrl, .. } => match crate::geom::nurbs::of(e) {
            Some(n) => n.point(n.param_at_length(n.length() / 2.0)),
            None => return ctrl.get(ctrl.len() / 2).copied(),
        },
        Shape::Dimension { a, .. } => layout_of(e).map_or(*a, |l| l.text_at),
        Shape::Hatch { ring, .. } => centroid(ring),
        Shape::Point { p, .. }
        | Shape::Text { p, .. }
        | Shape::Xline { p, .. }
        | Shape::Ray { p, .. }
        | Shape::Insert { p, .. }
        | Shape::Table { p, .. } => *p,
        // The middle of the part shown (docs/adr/0192).
        Shape::Image { .. } => centroid(&crate::geom::image::shown(e)),
        // The middle of its frame (docs/adr/0204, 0207).
        Shape::Raster { .. } | Shape::PointCloud { .. } => centroid(&entity_vertices(e)),
        // A record is nowhere (docs/adr/0410).
        Shape::Record {} => return None,
    })
}

pub fn entity_length(e: &Shape) -> Option<f64> {
    match e {
        // A grid's along its path, a stair's or ramp's along its walking line (docs/adr/0343 §2).
        Shape::Grid { pts, bulges, .. } => Some(crate::geom::bulge::bulge_path_length(
            pts,
            bulges.as_deref(),
            false,
        )),
        Shape::Stair { pts, .. } | Shape::Ramp { pts, .. } | Shape::Beam { pts, .. } => {
            Some(path_length(pts, false))
        }
        // Round its eaves (docs/adr/8044 §1).
        Shape::Roof { pts, .. } => Some(path_length(pts, true)),
        // Along its line, round to its first point when closed (docs/adr/8045 §3).
        Shape::Railing { pts, railing } => Some(path_length(pts, railing.closed)),
        // Along its path, its base line (docs/adr/0339 §1).
        Shape::Wall { pts, bulges, wall } => Some(crate::geom::bulge::bulge_path_length(
            pts,
            bulges.as_deref(),
            wall.closed,
        )),
        Shape::Line { a, b, .. } => Some(path_length(&[*a, *b], false)),
        // A multi-part area's perimeter and a multi-part polyline's length
        // are their parts' (docs/adr/0143, 0174).
        Shape::Polygon { .. } | Shape::Polyline { .. } if is_multi_part(e) => {
            Some(area_parts(e).iter().filter_map(entity_length).sum())
        }
        Shape::Polyline {
            pts, bulges, holes, ..
        }
        | Shape::Polygon {
            pts, bulges, holes, ..
        } => {
            // A polygon's perimeter includes its holes (as in GIS); a closed polyline's
            // length its closing edge (docs/adr/0258 §1).
            let closed = is_closed_path(e);
            let holes = holes.iter().flatten().fold(0.0, |s, h| {
                s + bulge_path_length(&h.pts, h.bulges.as_deref(), true)
            });
            Some(bulge_path_length(pts, bulges.as_deref(), closed) + holes)
        }
        Shape::Circle { r, .. } => Some(2.0 * PI * r),
        Shape::Arc { c, r, a0, a1, .. } => Some(arc_length(&ArcGeom {
            c: *c,
            r: *r,
            a0: *a0,
            a1: *a1,
        })),
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            ..
        } => Some(ellipse_length(&ellipse_geom(*c, *major, *ratio, *t0, *t1))),
        // The curve itself, not the outline it is drawn with (docs/adr/0149 §3).
        Shape::Spline { pts, closed } => Some(spline_length(pts, *closed)),
        Shape::Nurbs { .. } => crate::geom::nurbs::of(e).map(|n| n.length()),
        // Its vertices' length; the landing does not count (docs/adr/0146 §2).
        // Its arms' too (docs/adr/0326 §1).
        Shape::Leader { pts, arms, .. } => Some(
            path_length(pts, false)
                + arms
                    .iter()
                    .flatten()
                    .map(|a| {
                        let mut all = a.pts.clone();
                        all.extend(pts.last());
                        path_length(&all, false)
                    })
                    .sum::<f64>(),
        ),
        // The measured value when it is a length (an angle has none).
        Shape::Dimension { .. } => layout_of(e).filter(|l| l.unit == "length").map(|l| l.value),
        _ => None,
    }
}

pub fn entity_area(e: &Shape) -> Option<f64> {
    match e {
        // A column's, a stair's or ramp's band's (docs/adr/0343 §2).
        Shape::Column { .. }
        | Shape::Stair { .. }
        | Shape::Ramp { .. }
        | Shape::Beam { .. }
        | Shape::Roof { .. }
        | Shape::Railing { .. } => crate::geom::arch::outline(e).and_then(|o| entity_area(&o)),
        // Its body's, net of a closed wall's inside (docs/adr/0339 §1).
        Shape::Wall { pts, bulges, wall } => crate::geom::wall::area(pts, bulges.as_deref(), wall),
        // A multi-part area's area is its parts' (docs/adr/0143).
        Shape::Polygon { .. } if is_multi_part(e) => {
            Some(area_parts(e).iter().filter_map(entity_area).sum())
        }
        Shape::Polygon {
            pts, bulges, holes, ..
        } => {
            let holes = holes.iter().flatten().fold(0.0, |s, h| {
                s + bulge_ring_area(&h.pts, h.bulges.as_deref()).abs()
            });
            Some(bulge_ring_area(pts, bulges.as_deref()).abs() - holes)
        }
        Shape::Circle { r, .. } => Some(PI * r * r),
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            ..
        } => {
            let g = ellipse_geom(*c, *major, *ratio, *t0, *t1);
            is_full_ellipse(&g).then(|| ellipse_area(&g))
        }
        Shape::Hatch {
            ring,
            holes,
            boundary,
            ..
        } => {
            // The display ring is tessellated. Measurement follows the stored analytic boundary.
            if let Some(loops) = boundary.as_deref().filter(|loops| !loops.is_empty()) {
                let loop_area = |l: &HatchLoop| {
                    if let Some(area) = crate::geom::hatch_boundary::whole_curve(l)
                        .as_ref()
                        .and_then(entity_area)
                    {
                        return area.abs();
                    }
                    let (pts, bulges, _) = crate::geom::hatch_boundary::chorded(l);
                    bulge_ring_area(&pts, Some(&bulges)).abs()
                };
                return Some(loop_area(&loops[0]) - loops[1..].iter().map(loop_area).sum::<f64>());
            }
            Some(
                signed_area(ring).abs()
                    - holes
                        .iter()
                        .flatten()
                        .map(|h| signed_area(h).abs())
                        .sum::<f64>(),
            )
        }
        _ => None,
    }
}

/// Geometry-only view of an entity: drops id, layer, colour, attributes and label.
pub fn entity_geometry(e: &Entity) -> Entity {
    const DROP: [&str; 5] = ["id", "layerId", "attrs", "color", "label"];
    Entity {
        shape: e.shape.clone(),
        rest: e
            .rest
            .iter()
            .filter(|(k, _)| !DROP.contains(&k.as_str()))
            .cloned()
            .collect(),
    }
}

pub(crate) static OPS: &[Op] = &[
    op!(
        "tessellateCircle",
        |c: Vec2, r: f64, segments: Option<f64>| tessellate_circle(c, r, segments.unwrap_or(72.0))
    ),
    op!("entityVertices", |e: Entity| entity_vertices(&e.shape)),
    op!("entityOutline", |e: Entity, segments: Option<f64>| {
        entity_outline(&e.shape, segments.unwrap_or(72.0))
    }),
    op!("polygonRing", |r: Ring| polygon_ring(
        &r.pts,
        r.bulges.as_deref()
    )),
    op!("polygonHoles", |e: Entity| polygon_holes(&e.shape)),
    op!("insidePolygon", |e: Entity, p: Vec2| inside_polygon(
        &e.shape, p
    )),
    op!("textBox", |e: Json| text_box_json(&e)),
    // Where a text's point is on it (docs/adr/0145): [along its width, up of its height]; none: [0, 0].
    op!("textAlignShares", |a: Option<TextAlign>| a
        .map_or([0.0, 0.0], |a| [a.along(), a.up()])),
    // Artır (docs/adr/0145 §3): the text with the number it ends with one more; none without one.
    op!("textIncrement", |t: String| crate::text::edit::increment(
        &t
    )),
    // Bul ve değiştir: each text as it becomes, none where nothing matched ({wildcard, caseless, wholeWord}).
    op!(
        "textReplace",
        |texts: Vec<String>, find: String, with: String, how: crate::text::edit::Find| texts
            .iter()
            .map(|t| crate::text::edit::replace(t, &find, &with, how))
            .collect::<Vec<_>>()
    ),
    // Okunur yap: a text's new point and turn, none when it reads (`text_readable_json`).
    op!("textReadable", |t: Json| text_readable_json(&t)),
    // Hizayı değiştir: a text's point with the alignment `to` (null: the left of the baseline), where it stays.
    op!("textRealign", |t: Json, to: Option<TextAlign>| {
        text_realign_json(&t, to)
    }),
    // A multi-line text's label records as the store gives them (docs/adr/0182 §3), for a text to come
    // (its mask's box with `mask`, then its lines): what the tools' previews draw.
    op!("textLines", |t: Json| text_lines_json(&t)),
    // A format toggled over the letters start..end of a text of `len` letters (the editor's buttons).
    op!(
        "textRunsToggle",
        |runs: Vec<crate::text::paragraph::Run>,
         len: usize,
         start: usize,
         end: usize,
         toggle: crate::text::paragraph::Toggle| crate::text::paragraph::toggle(
            &runs, len, start, end, &toggle
        )
    ),
    // The runs after the editor's text `before` became `after`.
    op!("textRunsRetext", |runs: Vec<
        crate::text::paragraph::Run,
    >,
                           before: String,
                           after: String| {
        crate::text::paragraph::retext(&runs, &before, &after)
    }),
    // A text's lines and box (docs/adr/0182 §2): the shared cases' layout (fixtures/text/v1/paragraph.json).
    op!("textLayout", |t: Json| text_layout_json(&t)),
    // Çok satırlı yazı's box from two corners for a text turned `rotation` degrees (docs/adr/0182 §4):
    // its top left corner and its width along the turn (null: no box).
    op!("textCornerBox", |a: Vec2, b: Vec2, rotation: f64| {
        let (corner, width) = crate::text::paragraph::corner_box(a, b, rotation);
        CornerBox { corner, width }
    }),
    op!("isClosedOutline", |e: Entity| is_closed_outline(&e.shape)),
    op!("entityBounds", |e: Entity| entity_bounds(&e.shape)),
    op!("entityAnchor", |e: Entity| entity_anchor(&e.shape)),
    op!("entityLength", |e: Entity| entity_length(&e.shape)),
    op!("entityArea", |e: Entity| entity_area(&e.shape)),
    op!("entityGeometry", |e: Entity| entity_geometry(&e)),
];

/// A text turned to read (`TextPlace::readable`): its new point and turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turned {
    pub p: Vec2,
    pub rotation: f64,
}

crate::json_struct!(out Turned { p, rotation });
