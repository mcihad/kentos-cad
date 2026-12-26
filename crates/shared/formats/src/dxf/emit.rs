//! DXF entities to the app's objects. Each entity is mapped through the
//! transform it lives under (its object coordinate system, then every block
//! insertion above it) and becomes the most faithful kind the model has:
//! a circle stays a circle under rotation and uniform scale and becomes an
//! ellipse under a non-uniform one; bulges stay bulges unless the map
//! stretches them (then the arcs are sampled, and that is reported).
//! Identity maps copy coordinates bit for bit.

use std::collections::{BTreeMap, HashMap, HashSet};

use kentos_contracts::blocks::{nesting, turn_of};
use kentos_contracts::{
    ArcEntity, AttributeDefinition, BlockDefinition, BlockId, Bounds, CircleEntity,
    ConstructionEntity, EllipseEntity, Entity, EntityBase, HatchEntity, HatchPattern,
    HatchPatternType, InsertEntity, LineEntity, MAX_LINE_SPACING, MAX_LINE_WEIGHT,
    MAX_WIDTH_FACTOR, MIN_LINE_SPACING, NurbsEntity, Paragraph, PathEntity, PointEntity,
    RingGeometry, SplineEntity, TableEntity, TextAlign, TextEntity, Vec2, width_factor_ok,
};

use super::aci;
use super::dimension;
use kentos_contracts::line_weights::DEFAULT_LINE_WEIGHT;

use super::entity::{Color, Kind, P3, Parsed, Vertex, Weight};
use super::hatch::{Edge, Hatch, Path};
use super::justify;
use super::leaders::DimStyle;
use super::strings::{mtext_content, text_codes};
use super::xdata::{Meta, caret_decode};
use crate::geom::{
    Similarity, Tf, arc_points, arc_steps, bulge_path_points, bulge_path_zs, dist, ellipse_from,
    finite, has_arcs, ocs_tf, ring_area, ring_contains, to_core, v,
};
use crate::math::{TAU, atan2, cos, deg, hypot, norm_angle, rad, sin, sin_cos_deg};
use crate::nurbs;
use crate::report::Report;
use kentos_contracts::ImportDecisionTopic as Topic;
use kentos_contracts::LookPart;
use kentos_geometry_core::Vec2 as CoreVec2;
use kentos_geometry_core::entity::{HatchCurve as CoreCurve, HatchLoop as CoreLoop};
use kentos_geometry_core::geom::hatch_boundary;

mod notes;
mod paths;
mod pattern;

use super::spatial::Map3;
#[cfg(test)]
use paths::arc_edge;

// The type's methods by topic.
mod clips;
mod curves;
mod inserts;
mod kinds;
mod pictures;
mod texts;
use paths::{Boundary, path_loop, path_points, stitch};

/// Blocks nest at most this deep (a block that inserts itself is caught earlier).
const MAX_DEPTH: usize = 24;
/// A dimension's text height when its style gives none (DIMTXT's metric default, drawing units).
const DIMENSION_HEIGHT: f64 = 2.5;
/// Columns and rows of a MINSERT array opened at most.
const MAX_ARRAY: i64 = 10_000;
/// Curves sampled into points stay within this of the true curve (1 mm).
const SAMPLE_TOLERANCE: f64 = 1e-3;
/// Width of a DXF text in ems: measured in Arimo, the app's face with Arial's widths, the metrics of
/// DXF's Standard style (the file does not say which face drew it).
fn text_em(text: &str) -> f64 {
    kentos_geometry_core::text::width_em(text, kentos_geometry_core::text::Font::from_id("arimo"))
}

#[derive(Clone, Debug)]
pub struct Block {
    /// The name as the file spells it (the library's key is upper case).
    pub name: String,
    /// What the block is (group 4), when the file says.
    pub description: String,
    pub base: P3,
    pub entities: Vec<Parsed>,
    pub xref: bool,
    pub xref_path: String,
    pub overlay: bool,
}

/// What the tables and blocks sections defined (read-only while entities are converted).
#[derive(Default)]
pub struct Library {
    pub blocks: HashMap<String, Block>,
    /// The blocks' upper-case names in the file's order.
    pub order: Vec<String>,
    /// Upper-case layer name → the layer's colour for BYBLOCK children of inserts on it.
    pub layer_colors: HashMap<String, String>,
    /// Upper-case layer name → the layer's line weight (mm), for BYBLOCK children of inserts on it.
    pub layer_weights: HashMap<String, f64>,
    /// Upper-case layer name → the layer's line type, for a definition's BYLAYER children (docs/adr/0312 §4).
    pub layer_line_types: HashMap<String, kentos_contracts::LineType>,
    /// Upper-case line type name → the type KentOS draws it as (an object's 6, docs/adr/0260 §2).
    pub ltypes: HashMap<String, kentos_contracts::LineType>,
    /// The LTYPE table's types with a pattern, in its order (docs/adr/0313 §6): lengths in the file's unit, a
    /// complex element's style its STYLE record's handle (`#2A`) until the table is read.
    pub patterns: Vec<kentos_contracts::LineTypeDef>,
    /// The LTYPE patterns longer than a drawing keeps (docs/adr/1001 §2): their names and their element counts,
    /// cut to [`kentos_contracts::MAX_STORED_PATTERN_ELEMENTS`] and said in the report, never silently.
    pub cut_patterns: Vec<(String, usize)>,
    /// Upper-case layer name → the pattern its layer draws with, by name.
    pub layer_patterns: HashMap<String, String>,
    /// Upper-case layer name → the name as the LAYER table spells it (DXF layer names ignore case).
    pub layer_names: HashMap<String, String>,
    /// Upper-case text style name → fixed height (0: none).
    pub style_heights: HashMap<String, f64>,
    /// Upper-case dimension style name → what it says of a leader (docs/adr/0146 §8).
    pub dim_styles: HashMap<String, DimStyle>,
    /// A block record's handle → its block's name (a leader's arrowhead block).
    pub block_records: HashMap<u64, String>,
    /// The block records' insertion units other than none, by the blocks'
    /// names, in the table's order (BLOCK_RECORD's group 70, docs/adr/0257 §2).
    pub block_units: Vec<(String, i64)>,
    /// Upper-case text style name → its STYLE record (docs/adr/0183 §7).
    pub text_records: HashMap<String, super::styles::StyleRecord>,
    /// A STYLE record's handle → its upper-case name (a DIMSTYLE's DIMTXSTY).
    pub style_handles: HashMap<u64, String>,
    /// Shape STYLE records may all have an empty name. Resolve them by
    /// handle, independently of the text-style name table.
    pub shape_files: HashMap<u64, String>,
    /// Upper-case dimension style name → its name as written and its variables.
    pub dim_records: HashMap<String, (String, super::styles::DimVars)>,
    /// An LTYPE record's handle → its line type (a DIMSTYLE's DIMLTYPE, docs/adr/0205 §6).
    pub ltype_handles: HashMap<u64, kentos_contracts::LineType>,
}

/// Where an entity lives: full XYZ placement and its XY image at local Z=0;
/// layer-0 and BYBLOCK children inherit the enclosing insert's appearance.
#[derive(Clone)]
pub struct Ctx {
    pub tf: Tf,
    /// Exact source semantics, before floating point composition: anisotropy or tilted OCS.
    pub deformed: bool,
    full: Map3,
    pub layer: Option<String>,
    /// The insert's colour, for its BYBLOCK children; none in a definition when it is the definition's insert's (its
    /// BYBLOCK, or its layer's on the definition's layer 0; docs/adr/8053 §13).
    pub byblock: Option<String>,
    /// The insert's line weight, for its BYBLOCK children (none: their layer's).
    pub byblock_weight: Option<f64>,
    /// The rest of the insert's look, for its BYBLOCK children (docs/adr/8053 §13): its own line type, pattern,
    /// pattern scale and transparency, and in a definition which parts are its layer's.
    pub byblock_look: kentos_contracts::ObjectLook,
    /// Upper-case names of the blocks being inserted (cycle guard).
    pub chain: Vec<String>,
    /// Inside a dimension's block: its definition points are not drawing content.
    pub in_dimension: bool,
    /// Reading a block kept as a definition (docs/adr/0144 §5): its objects
    /// go on layer 0, their own layer's colour and weight written on them.
    pub definition: bool,
}

impl Ctx {
    pub fn model() -> Ctx {
        Ctx {
            tf: Tf::IDENTITY,
            deformed: false,
            full: Map3::IDENTITY,
            layer: None,
            byblock: Some("ink".to_string()),
            byblock_weight: None,
            byblock_look: kentos_contracts::ObjectLook::default(),
            chain: Vec::new(),
            in_dimension: false,
            definition: false,
        }
    }

    /// Where a kept block's own objects are read: its own frame, nothing
    /// above it; `name` (upper case) catches an insert of itself.
    pub fn definition(name: &str) -> Ctx {
        Ctx {
            chain: vec![name.to_string()],
            definition: true,
            ..Ctx::model()
        }
    }
}

pub struct Out {
    pub entities: Vec<Entity>,
    pub report: Report,
    pub per_layer: HashMap<String, u32>,
    pub bounds: Option<Bounds>,
    pub limit: usize,
    pub truncated: u32,
    /// Entities and array cells walked so far, and how many may be.
    pub visits: u64,
    pub visit_limit: u64,
    /// The walk stopped at `visit_limit`.
    pub exhausted: bool,
    /// Model space objects by their DXF handle (index into `entities`), and
    /// the polygons KentOS data names as holes of another (index, owner handle).
    pub handles: HashMap<u64, usize>,
    pub holes: Vec<(usize, u64)>,
    /// The associative hatches of model space and their boundary objects by handle (docs/adr/0333 §2), tied once
    /// every object is read ([`Emitter::tie_hatches`]).
    pub ties: Vec<Tie>,
    /// The persistent ids the architectural objects read from KentOS's data had in the writing drawing, in their order
    /// among the objects (docs/adr/0347 §2): the references between them are tied once every object is read
    /// ([`Emitter::tie_arch`]).
    pub arch_uids: Vec<Option<String>>,
    /// The attribute definitions of the block being read (docs/adr/0144 §7).
    pub attributes: Vec<AttributeDefinition>,
    /// Which record of the file each object came from, when it was asked for (`trace.rs`).
    pub trace: Option<Box<super::trace::Marks>>,
}

/// An associative HATCH taken as one hatch (docs/adr/0333 §2): its index among the objects, each path's flags (1
/// external) and source handles, and its seed points in the drawing.
#[derive(Debug)]
pub struct Tie {
    pub hatch: usize,
    pub flags: Vec<i64>,
    pub sources: Vec<Vec<u64>>,
    pub seeds: Vec<Vec2>,
    pub line: u32,
}

impl Out {
    pub fn new(limit: usize, visit_limit: u64) -> Out {
        Out {
            entities: Vec::new(),
            report: Report::default(),
            per_layer: HashMap::new(),
            bounds: None,
            limit,
            truncated: 0,
            visits: 0,
            visit_limit,
            exhausted: false,
            handles: HashMap::new(),
            holes: Vec::new(),
            ties: Vec::new(),
            arch_uids: Vec::new(),
            attributes: Vec::new(),
            trace: None,
        }
    }

    /// Counts one step of the walk; false once the walk may go no further.
    fn visit(&mut self) -> bool {
        if self.visits >= self.visit_limit {
            self.exhausted = true;
            return false;
        }
        self.visits += 1;
        true
    }

    fn extend_bounds(&mut self, p: Vec2) {
        if !finite(p) {
            return;
        }
        let b = self.bounds.get_or_insert(Bounds {
            min_x: p.x,
            min_y: p.y,
            max_x: p.x,
            max_y: p.y,
        });
        b.min_x = b.min_x.min(p.x);
        b.min_y = b.min_y.min(p.y);
        b.max_x = b.max_x.max(p.x);
        b.max_y = b.max_y.max(p.y);
    }
}

fn base(layer: &str, color: Option<String>, line_weight: Option<f64>) -> EntityBase {
    EntityBase {
        look: Default::default(),
        id: 0,
        layer_id: layer.to_string(),
        color,
        attrs: BTreeMap::new(),
        label: None,
        symbol: None,
        line_weight,
        attachments: Vec::new(),
    }
}

fn xy(p: P3) -> Vec2 {
    v(p[0], p[1])
}

/// A TEXT's, an ATTRIB's or an ATTDEF's groups that place it.
struct Text<'a> {
    ext: P3,
    p: P3,
    p2: Option<P3>,
    height: f64,
    rotation: f64,
    text: &'a str,
    halign: i64,
    valign: i64,
    width: f64,
    style: &'a str,
}

/// A text at `anchor` whose baseline runs at `rotation` degrees (object
/// coordinates) as `m` places it: its anchor, turn (degrees, from 0 up to
/// 360), height and what its width factor is multiplied by (a non-uniform
/// scale widens or narrows it: its baseline scales by one factor, its height
/// by another); none when `m` flattens it.
fn mapped_text(m: Tf, anchor: Vec2, rotation: f64, height: f64) -> Option<(Vec2, f64, f64, f64)> {
    let (s, c) = sin_cos_deg(rotation);
    let d = m.linear(v(c, s));
    let u = m.linear(v(-s, c));
    let ld = hypot(d.x, d.y);
    if !(ld > 0.0) {
        return None;
    }
    // The file's own angle when nothing turns it (bit for bit), else the mapped baseline's.
    let mut rot = if m.is_identity() {
        rotation
    } else {
        deg(atan2(d.y, d.x))
    };
    // Mirrored text stays readable, as the app's own mirror does (MIRRTEXT 0).
    if m.det() < 0.0 {
        rot += 180.0;
    }
    let rot = if (0.0..360.0).contains(&rot) {
        rot
    } else {
        rot.rem_euclid(360.0)
    };
    let area = (d.x * u.y - d.y * u.x).abs();
    if !(area > 0.0) {
        return None;
    }
    let (h, widen) = if m.is_identity() {
        (height, 1.0)
    } else {
        (height * area / ld, ld * ld / area)
    };
    Some((
        m.apply(anchor),
        if rot >= 360.0 { 0.0 } else { rot },
        h,
        widen,
    ))
}

/// A width factor as a text holds it: none for 1 (to a billionth, what a
/// turn or a uniform scale leaves of it), at most `MAX_WIDTH_FACTOR`.
fn width_factor_of(f: f64) -> Option<f64> {
    ((f - 1.0).abs() > 1e-9).then_some(f.min(MAX_WIDTH_FACTOR))
}

/// Where a text stands (docs/adr/0145 §7), in object coordinates `m` places.
struct Frame {
    m: Tf,
    /// The point of the text `align` names.
    anchor: Vec2,
    rotation: f64,
    height: f64,
    align: Option<TextAlign>,
    /// 1: neither narrowed nor widened.
    width_factor: f64,
    /// Its plane's Z ([`Emitter::plane_z`]).
    z: Option<f64>,
}

/// The skip's words for an extrusion (210) that names no direction.
const BAD_EXTRUSION: &str = "doğrultusu (210) geçersiz";

/// The world transform of an entity in object coordinates at `elevation`.
fn ocs(ctx: &Ctx, extrusion: P3, elevation: f64) -> Option<Tf> {
    Some(Map3::ocs(extrusion)?.then(ctx.full).plane(elevation))
}

/// Whether two angles (radians) name the same direction, to a billionth of a radian.
fn same_angle(a: f64, b: f64) -> bool {
    let d = (a - b).rem_euclid(TAU);
    d < 1e-9 || TAU - d < 1e-9
}

/// What KentOS's extended data adds to the objects an entity became: the
/// label, attributes and symbol, and the app's own name of a colour DXF
/// holds as a number (only while the number is still what it names: a
/// colour changed in another program wins), a text's mask. An insert's
/// ATTRIB values are its attributes already and win over KentOS's data
/// under the same tag.
fn apply_meta(meta: &Meta, e: &mut Entity) {
    let b = e.base_mut();
    if meta.label.is_some() {
        b.label.clone_from(&meta.label);
    }
    for (k, v) in &meta.attrs {
        b.attrs.entry(k.clone()).or_insert_with(|| v.clone());
    }
    if meta.symbol.is_some() {
        b.symbol.clone_from(&meta.symbol);
    }
    // A point's own symbol size and turn (docs/adr/9377); only a point with its own symbol keeps it (below).
    b.look.symbol_place = meta
        .symbol_place
        .as_deref()
        .and_then(|t| serde_json::from_str::<kentos_contracts::SymbolPlace>(t).ok())
        .or(b.look.symbol_place);
    if let (Some(app), Some(read)) = (&meta.color, &b.color)
        && aci::from_app(app).0.read_back() == *read
    {
        b.color = Some(app.clone());
    }
    // The exact weight, while the entity's 370 still is the DXF weight it rounds to (an edit elsewhere wins).
    if let (Some(app), Some(read)) = (meta.line_weight, b.line_weight)
        && (0.0..=MAX_LINE_WEIGHT).contains(&app)
        && crate::dxf::writer::rounded_weight(app) == read
    {
        b.line_weight = Some(app);
    }
    if !meta.no_z.is_empty() {
        no_elevations(e, &meta.no_z);
    }
    // A mask is KentOS's alone: DXF's TEXT has none (docs/adr/0145 §7).
    if meta.mask
        && let Entity::Text(t) = e
    {
        t.mask = true;
    }
    // A symbol's own size and turn stays only on a point with its own symbol (docs/adr/9377).
    let kind = e.kind();
    let b = e.base_mut();
    if kentos_contracts::symbol_place_problem(&b.look, kind, b.symbol.is_some()).is_some() {
        b.look.symbol_place = None;
    }
    // A text in KentOS's own face its 41 widened for Arial (docs/adr/8046 §2): its own width factor back.
    if let (Some(f), Entity::Text(t)) = (meta.fit, &mut *e)
        && f > 0.0
        && f.is_finite()
    {
        let w = (t.width_factor.unwrap_or(1.0) / f * 1e9).round() / 1e9;
        t.width_factor = ((w - 1.0).abs() > 1e-9 && width_factor_ok(w)).then_some(w);
    }
    // A multi-line text's exact turn, while its MTEXT's direction still gives it (docs/adr/0182 §5).
    if let (Some(turn), Entity::Text(t)) = (meta.note_turn, e) {
        let d = (turn - t.rotation).rem_euclid(360.0);
        if d < 1e-9 || 360.0 - d < 1e-9 {
            t.rotation = turn;
        }
    }
}

/// The vertices KentOS's data says have no elevation lose the 0 DXF wrote for
/// them, while it still is 0 (a height edited in another program wins). A
/// curve's are its points in the order written: a NURBS curve's control points
/// and then its fit points, KentOS's own curve's fit points (docs/adr/9407
/// decision 27).
fn no_elevations(e: &mut Entity, vertices: &[usize]) {
    // The listed ones of `zs`, `at` the place of the list's first in the order written.
    let forget = |zs: &mut Option<Vec<Option<f64>>>, at: usize| {
        let Some(list) = zs.as_mut() else { return };
        for &i in vertices {
            if let Some(z) = i.checked_sub(at).and_then(|k| list.get_mut(k))
                && *z == Some(0.0)
            {
                *z = None;
            }
        }
        if list.iter().all(Option::is_none) {
            *zs = None;
        }
    };
    match e {
        Entity::Line(l) => {
            if vertices.contains(&0) && l.za == Some(0.0) {
                l.za = None;
            }
            if vertices.contains(&1) && l.zb == Some(0.0) {
                l.zb = None;
            }
        }
        Entity::Polyline(p) | Entity::Polygon(p) => forget(&mut p.zs, 0),
        Entity::Spline(s) => forget(&mut s.zs, 0),
        // Its control points come first, its fit points after them.
        Entity::Nurbs(n) => {
            let ctrl = n.ctrl.len();
            forget(&mut n.zs, 0);
            forget(&mut n.fit_zs, ctrl);
        }
        _ => {}
    }
}

/// The id the reader gives the `n`th block it keeps (1, 2, …): the app gives
/// each a new one when it takes them in.
fn block_id(n: usize) -> BlockId {
    BlockId((n as u128).to_be_bytes())
}

/// Leaves out every insert inside a definition that places a block holding
/// that definition (a cycle through other blocks; one holding itself is
/// caught as it is read), each said.
fn break_cycles(defs: &mut [BlockDefinition], report: &mut Report) {
    let index: HashMap<BlockId, usize> = defs.iter().enumerate().map(|(i, d)| (d.id, i)).collect();
    loop {
        let mut cut = None;
        'find: for (a, d) in defs.iter().enumerate() {
            for (k, e) in d.entities.iter().enumerate() {
                if let Entity::Insert(i) = e
                    && let Some(&b) = index.get(&i.block)
                    && reaches(defs, &index, b, a)
                {
                    cut = Some((a, k));
                    break 'find;
                }
            }
        }
        let Some((a, k)) = cut else {
            return;
        };
        defs[a].entities.remove(k);
        report.skip(
            "Blok (INSERT)",
            &format!(
                "“{}” bloğu başka bloklar yoluyla kendini içeriyor; o yerleştirme alınmadı",
                defs[a].name
            ),
            0,
        );
    }
}

/// Whether the definition at `from` places the one at `to`, directly or
/// through others.
fn reaches(
    defs: &[BlockDefinition],
    index: &HashMap<BlockId, usize>,
    from: usize,
    to: usize,
) -> bool {
    let mut seen = vec![false; defs.len()];
    let mut stack = vec![from];
    while let Some(d) = stack.pop() {
        if d == to {
            return true;
        }
        if std::mem::replace(&mut seen[d], true) {
            continue;
        }
        for e in &defs[d].entities {
            if let Entity::Insert(i) = e
                && let Some(&b) = index.get(&i.block)
            {
                stack.push(b);
            }
        }
    }
    false
}

/// Points that tell where an object lies (for the extent shown before the import).
fn anchor_points(e: &Entity) -> Vec<Vec2> {
    match e {
        Entity::Point(p) => vec![p.p],
        Entity::Line(l) => vec![l.a, l.b],
        Entity::Polyline(p) | Entity::Polygon(p) => p.pts.clone(),
        Entity::Circle(c) => vec![v(c.c.x - c.r, c.c.y - c.r), v(c.c.x + c.r, c.c.y + c.r)],
        Entity::Arc(a) => vec![v(a.c.x - a.r, a.c.y - a.r), v(a.c.x + a.r, a.c.y + a.r)],
        Entity::Ellipse(e) => {
            let r = hypot(e.major.x, e.major.y);
            vec![v(e.c.x - r, e.c.y - r), v(e.c.x + r, e.c.y + r)]
        }
        Entity::Spline(s) => s.pts.clone(),
        Entity::Nurbs(n) => n.ctrl.clone(),
        Entity::Xline(x) | Entity::Ray(x) => vec![x.p],
        Entity::Text(t) => vec![t.p],
        Entity::Dimension(d) => vec![d.a, d.b],
        Entity::Leader(l) => l.pts.clone(),
        Entity::Hatch(h) => h.ring.clone(),
        Entity::Insert(i) => vec![i.p],
        Entity::Table(t) => crate::blocks::table_corners(t),
        Entity::Image(i) => crate::blocks::image_corners(i),
        Entity::Mass(_) => Vec::new(), // No DXF holds a mass: its rings go as lines (ADR 8178).
        Entity::Wall(w) => w.wall.pts.clone(),
        Entity::Opening(o) => o.opening.place.clone(),
        Entity::Space(s) => s.as_polygon().pts,
        Entity::Slab(s) => s.as_polygon().pts,
        Entity::Grid(_)
        | Entity::Column(_)
        | Entity::Stair(_)
        | Entity::Ramp(_)
        | Entity::Beam(_)
        | Entity::Roof(_)
        | Entity::Railing(_)
        | Entity::Tag(_)
        | Entity::ViewMark(_) => crate::arch_elements::outline_points(e).unwrap_or_default(),
    }
}

/// Where an INSERT puts its block: the point, the scales, the turn in
/// degrees and, for a MINSERT, its columns, rows and their spacing.
pub struct Placed {
    pub p: P3,
    pub scale: P3,
    pub rotation: f64,
    pub array: (i64, i64, f64, f64),
}

/// An attribute of a definition an insert has a value of, as its ATTRIBs are compared with it.
#[derive(Clone)]
struct Defined {
    /// Its tag in the file, upper case.
    file: String,
    tag: String,
    p: Vec2,
    movable: bool,
    text: kentos_contracts::AttributeText,
}

/// Where and how an insert shows its attributes away from their definitions.
#[derive(Default)]
struct Shown {
    places: BTreeMap<String, Vec2>,
    looks: BTreeMap<String, kentos_contracts::AttributeLook>,
}

pub struct Emitter<'l> {
    pub lib: &'l Library,
    pub out: Out,
    /// Blocks kept as definitions (all but Blokları patlat's; docs/adr/0144
    /// §5): upper-case name → the id the reader gave it.
    pub kept: HashMap<String, BlockId>,
    /// Blokları patlat: every insert is opened, none kept.
    explode: bool,
    /// A definition's objects are being read: they are not the drawing's.
    defining: bool,
    /// The attributes of the definitions read, by the block's name, with its base point.
    attribute_points: HashMap<String, (Vec2, Vec<Defined>)>,
    /// Leaders and notes waiting for each other (docs/adr/0146 §8).
    pending: notes::Pending,
    /// The project's typeface: a style's KentOS has no family for (docs/adr/0183 §7).
    pub project_font: kentos_contracts::DrawingFont,
    /// The text and dimension styles the objects follow, by upper-case name,
    /// in the order met: each one's place is its reader id's number.
    pub text_used: Vec<String>,
    pub dim_used: Vec<String>,
    /// What the format's own blocks (“_…”) said while read: the drawing's only
    /// if an insert places them (`keep_used`), a leader's arrow block not.
    aside: HashMap<BlockId, Report>,
    /// A closed LWPOLYLINE or POLYLINE KentOS did not mark is a closed line,
    /// not an area (the reader's `closedPolylines`; docs/adr/0258 §1).
    pub closed_lines: bool,
    /// Whether a block's objects carry heights (docs/adr/2100 §2), by upper-case name, worked out once.
    heights: HashMap<String, bool>,
    /// The block read as a definition: its attribute definitions' names KentOS kept for their tags (docs/adr/4800),
    /// upper-case tag → name.
    named: HashMap<String, String>,
    /// The line type table's patterns by upper-case name → the first one's own spelling, worked out once. Looked up for
    /// every object: a search of the table for each one took 45 µs a line in a drawing of 7 346 line types, 22 of a
    /// 32 MB DWG's 25 s (12 November 2026).
    pattern_names: HashMap<String, String>,
    /// The objects of the object being emitted that took their looks as they were read, up to this place: an
    /// exploded insert's (docs/adr/8053 §13).
    looked_upto: usize,
    /// The insert chain's length whose objects take their handles (holes, ties): 0 in model space, an opened
    /// insert's children's while it is opened (docs/adr/9227).
    scope: usize,
    /// Whether the drawing's wipeouts show their frames (WIPEOUTVARIABLES, docs/adr/9227).
    pub wipeout_frames: bool,
    /// Each IMAGEDEF's file by its handle (docs/adr/9227).
    pub images: HashMap<u64, String>,
    /// The clipped inserts' filters by their extension dictionaries, and how their frames show (docs/adr/9503).
    pub filters: HashMap<u64, super::clips::Filter>,
    pub clip_frame: kentos_contracts::ClipFrame,
    /// The other parts of masks and the second halves of clippings read, still to come in the file.
    mask_rest: Vec<super::raster::Raster>,
    clip_rest: Vec<(String, Vec<Vec2>)>,
}

impl<'l> Emitter<'l> {
    pub fn new(lib: &'l Library, out: Out, explode: bool) -> Emitter<'l> {
        Emitter {
            lib,
            out,
            kept: HashMap::new(),
            explode,
            defining: false,
            attribute_points: HashMap::new(),
            looked_upto: 0,
            scope: 0,
            wipeout_frames: true,
            images: HashMap::new(),
            filters: HashMap::new(),
            clip_frame: kentos_contracts::ClipFrame::Hide,
            mask_rest: Vec::new(),
            clip_rest: Vec::new(),
            pending: notes::Pending::default(),
            project_font: kentos_contracts::DrawingFont::Barlow,
            text_used: Vec::new(),
            dim_used: Vec::new(),
            aside: HashMap::new(),
            closed_lines: false,
            heights: HashMap::new(),
            named: HashMap::new(),
            pattern_names: {
                let mut names = HashMap::with_capacity(lib.patterns.len());
                for p in &lib.patterns {
                    names
                        .entry(p.name.to_uppercase())
                        .or_insert_with(|| p.name.clone());
                }
                names
            },
        }
    }

    /// The names KentOS kept for a block's attribute tags DXF's tags could not hold (docs/adr/4800): each ATTDEF's own
    /// KentOS data holds its name under the tag it was written with. The file wins: the name is taken only while the
    /// ATTDEF's tag is still that one, case-blind as DXF's tags are (DXF writers write them in capitals), and no other
    /// ATTDEF of the block has the name as its tag (KentOS's data edited by hand); a name taken by an earlier tag is
    /// not given twice. Upper-case tag → name; and the tags whose record no longer fits (tag, the record's tag, its
    /// name), to be said.
    #[allow(clippy::type_complexity)]
    fn defined_names(
        &self,
        block: &str,
    ) -> (HashMap<String, String>, Vec<(String, String, String)>) {
        let mut names = HashMap::new();
        let mut stale = Vec::new();
        let Some(block) = self.lib.blocks.get(&block.to_uppercase()) else {
            return (names, stale);
        };
        let defs: Vec<(&str, Option<&crate::dxf::xdata::Meta>)> = block
            .entities
            .iter()
            .filter_map(|x| match &x.kind {
                Kind::Text {
                    prompt: Some(_),
                    tag,
                    ..
                } if !tag.trim().is_empty() => Some((tag.trim(), x.meta.as_ref())),
                _ => None,
            })
            .collect();
        for (tag, meta) in &defs {
            let Some(m) = meta else { continue };
            for (written, name) in &m.tag_names {
                if written.to_uppercase() != tag.to_uppercase() {
                    stale.push(((*tag).to_owned(), written.clone(), name.clone()));
                    continue;
                }
                let taken = defs.iter().any(|(other, _)| *other == name.as_str())
                    || names.values().any(|n| n == name);
                if !taken {
                    names.insert(tag.to_uppercase(), name.clone());
                }
            }
        }
        (names, stale)
    }

    /// Whether the block `key`'s own objects carry heights KentOS keeps (a line's ends, a point, a polyline's
    /// elevation or vertices, a face's corners, a spline's points; the plane of a circle, an arc, an ellipse, a text, a
    /// hatch, a leader or an insert, docs/adr/9407 decision 27; a frame's corners), or those of a block it inserts
    /// (docs/adr/2100 §2). A block that includes itself is cut where it comes round again.
    fn carries_heights(&mut self, key: &str) -> bool {
        fn of(
            lib: &Library,
            key: &str,
            seen: &mut Vec<String>,
            cache: &HashMap<String, bool>,
        ) -> bool {
            if let Some(known) = cache.get(key) {
                return *known;
            }
            if seen.iter().any(|k| k == key) {
                return false;
            }
            let Some(block) = lib.blocks.get(key) else {
                return false;
            };
            seen.push(key.to_owned());
            let raised = |p: &P3| p[2] != 0.0;
            let found = block.entities.iter().any(|e| match &e.kind {
                Kind::Line { a, b } => raised(a) || raised(b),
                Kind::Point { p } => raised(p),
                Kind::LwPolyline { elevation, .. } => *elevation != 0.0,
                Kind::Polyline {
                    verts, elevation, ..
                } => *elevation != 0.0 || verts.iter().any(|v| raised(&v.p)),
                Kind::Face { pts, .. } => pts.iter().any(raised),
                Kind::Spline { ctrl, fit, .. } => ctrl.iter().chain(fit).any(raised),
                Kind::Circle { c, .. } | Kind::Arc { c, .. } | Kind::Ellipse { c, .. } => raised(c),
                Kind::Text { p, .. } | Kind::MText { p, .. } => raised(p),
                Kind::Hatch(h) => h.elevation != 0.0,
                Kind::Leader { pts, .. } => pts.iter().any(raised),
                Kind::MLeader(m) => m.lines.iter().flatten().any(raised) || raised(&m.text_at),
                Kind::Wipeout { ring, .. } | Kind::Image { ring, .. } => ring.iter().any(raised),
                Kind::OleFrame { a, b, .. } => raised(a) || raised(b),
                Kind::Insert { name, p, .. } => {
                    raised(p) || of(lib, &name.to_uppercase(), seen, cache)
                }
                _ => false,
            });
            seen.pop();
            found
        }
        if let Some(known) = self.heights.get(key) {
            return *known;
        }
        let found = of(self.lib, key, &mut Vec::new(), &self.heights);
        self.heights.insert(key.to_owned(), found);
        found
    }

    /// The reader's id of the text style `key` (upper case), numbered as met.
    pub fn text_style_id(&mut self, key: &str) -> String {
        let at = match self.text_used.iter().position(|k| k == key) {
            Some(i) => i,
            None => {
                self.text_used.push(key.to_owned());
                self.text_used.len() - 1
            }
        };
        format!("dxf-text-{}", at + 1)
    }

    /// The reader's id of the dimension style `key` (upper case), numbered as met.
    pub fn dim_style_id(&mut self, key: &str) -> String {
        let at = match self.dim_used.iter().position(|k| k == key) {
            Some(i) => i,
            None => {
                self.dim_used.push(key.to_owned());
                self.dim_used.len() - 1
            }
        };
        format!("dxf-dim-{}", at + 1)
    }

    /// A text's face from its STYLE (7) and its own slant (51), or as KentOS
    /// wrote it (its KENTOS data), its style the reader's (docs/adr/0183 §7).
    /// Standard is Standart: no style, the project's typeface; a record
    /// KentOS wrote for a styleless face gives its face and no style; one the
    /// file does not have gives nothing.
    fn face_of(
        &mut self,
        style: &str,
        own_oblique: Option<f64>,
        meta: Option<&Meta>,
    ) -> kentos_contracts::TextFace {
        let key = style.to_uppercase();
        let record = self
            .lib
            .text_records
            .get(&key)
            .filter(|r| !super::styles::is_standard(&r.name))
            .cloned();
        let id = record
            .as_ref()
            .filter(|r| r.is_style())
            .map(|_| self.text_style_id(&key));
        if let Some(mut f) = meta
            .and_then(|m| m.face.as_deref())
            .and_then(|j| serde_json::from_str::<kentos_contracts::TextFace>(j).ok())
        {
            f.text_style = id;
            return f;
        }
        let Some(r) = record else {
            return Default::default();
        };
        let (font, bold, italic, oblique) = match &r.kentos {
            Some(k) => (k.font, k.bold, k.italic, k.oblique),
            None => {
                let (s, _) =
                    super::styles::text_style(&r, String::new(), self.project_font, &|x| x, 1000.0);
                (s.font, s.bold, s.italic, s.oblique)
            }
        };
        let oblique = match own_oblique {
            Some(0.0) => None,
            Some(o) => kentos_contracts::oblique_holds(o).then_some(o),
            None => oblique,
        };
        kentos_contracts::TextFace {
            overrides: Vec::new(),
            text_style: id,
            font: Some(font),
            bold,
            italic,
            oblique,
        }
    }

    /// The dimension style `style` names, as its DIMSTYLE's record: its
    /// reader id (none for Standard: Standart, its look the dimension's own)
    /// and variables; none for one the file does not have.
    fn dim_record(&mut self, style: &str) -> Option<(Option<String>, super::styles::DimVars)> {
        let key = style.to_uppercase();
        let (name, vars) = self.lib.dim_records.get(&key)?.clone();
        let id = (!super::styles::is_standard(&name)).then(|| self.dim_style_id(&key));
        Some((id, vars))
    }

    /// A KentOS dimension's look (its KENTOS data), its style the reader's.
    fn kentos_look(&mut self, style: &str, meta: Option<&Meta>) -> kentos_contracts::DimensionLook {
        let mut look: kentos_contracts::DimensionLook = meta
            .and_then(|m| m.look.as_deref())
            .and_then(|j| serde_json::from_str(j).ok())
            .unwrap_or_default();
        look.dim_style = self
            .lib
            .dim_records
            .get(&style.to_uppercase())
            .filter(|(_, v)| v.kentos.is_some())
            .map(|_| style.to_uppercase())
            .map(|key| self.dim_style_id(&key));
        look
    }

    /// Another program's dimension's look: its DIMSTYLE's variables under
    /// its own changes (DSTYLE), as KentOS's style would give it.
    fn look_of_vars(
        &mut self,
        style: &str,
        overrides: super::styles::DimVars,
    ) -> kentos_contracts::DimensionLook {
        let Some((id, vars)) = self.dim_record(style) else {
            return Default::default();
        };
        let vars = overrides.over(&vars);
        let font = vars
            .dimtxsty
            .and_then(|h| self.lib.style_handles.get(&h))
            .and_then(|name| self.lib.text_records.get(name))
            .filter(|r| !super::styles::is_standard(&r.name))
            .and_then(|r| {
                r.kentos.as_ref().map(|k| k.font).or_else(|| {
                    super::styles::family_of(r.family.as_deref().unwrap_or(&r.file))
                        .or_else(|| super::styles::family_of(&r.file))
                })
            });
        let share =
            super::styles::dim_share(&vars, &self.lib.style_handles, &self.lib.text_records);
        let (def, _) = super::styles::dimension_style(
            &vars,
            id.clone().unwrap_or_default(),
            style,
            &self.lib.block_records,
            &self.lib.ltype_handles,
            font,
            &|x| x,
            1000.0,
            share,
        );
        kentos_contracts::DimensionLook {
            dim_style: id,
            ..def.look()
        }
    }

    /// The texts pushed since `start` given their face (docs/adr/0183 §7).
    fn give_faces(
        &mut self,
        start: usize,
        style: &str,
        own_oblique: Option<f64>,
        meta: Option<&Meta>,
    ) {
        if self.out.entities.len() <= start {
            return;
        }
        let face = self.face_of(style, own_oblique, meta);
        if face == Default::default() {
            return;
        }
        for e in &mut self.out.entities[start..] {
            if let Entity::Text(t) = e {
                t.face = face.clone().into();
            }
        }
    }

    /// Reads every block the file names (not an anonymous one, not an
    /// external reference) as a definition, in the file's order: its objects
    /// in its own frame, on layer 0 (docs/adr/0144 §5), ids 1, 2, … as the
    /// reader numbers them. An insert inside one that would make a block hold
    /// itself is left out, and said. the format's own blocks (a name starting
    /// with “_”: dimension arrows) are left out unless an insert places them.
    /// None, and the file's inserts opened, when blocks nest deeper than a
    /// drawing allows (the caller reads again with Blokları patlat).
    pub fn define_blocks(&mut self) -> Option<Vec<BlockDefinition>> {
        let lib = self.lib;
        let names: Vec<&String> = lib.order.iter().filter(|n| !n.starts_with('*')).collect();
        for (i, n) in names.iter().enumerate() {
            self.kept.insert((*n).clone(), block_id(i + 1));
        }
        let mut defs = Vec::with_capacity(names.len());
        for n in names {
            let block = &lib.blocks[n];
            let drawing = std::mem::take(&mut self.out.entities);
            let handles = std::mem::take(&mut self.out.handles);
            let holes = std::mem::take(&mut self.out.holes);
            let pending = std::mem::take(&mut self.pending);
            // What the format's own block says is set aside until an insert is known to place it.
            let own = n.starts_with('_');
            let outer = own.then(|| std::mem::take(&mut self.out.report));
            self.defining = true;
            // Docs/adr/4800: its attribute definitions' names KentOS kept for their tags; a record whose tag the file
            // changed since is said and not taken.
            let (named, stale) = self.defined_names(n);
            self.named = named;
            for (tag, written, name) in stale {
                let why = format!(
                    "“{}” bloğunun “{tag}” etiketi KentOS'un yazdığı “{written}” değil (başka bir programda değişmiş); KentOS verisindeki “{name}” adı alınmadı, etiket ad oldu",
                    block.name
                );
                self.note("Öznitelik etiketi", &why, 0);
            }
            let ctx = Ctx::definition(n);
            if !block.xref {
                for x in &block.entities {
                    self.emit(x, &ctx);
                }
            }
            self.named.clear();
            self.notes_done();
            // The rings KentOS wrote as polylines of their own go back into their polygons, as in the drawing.
            self.merge_holes();
            self.defining = false;
            if let Some(outer) = outer {
                let said = std::mem::replace(&mut self.out.report, outer);
                self.aside.insert(self.kept[n], said);
            }
            let entities = std::mem::replace(&mut self.out.entities, drawing);
            self.out.handles = handles;
            self.out.holes = holes;
            self.pending = pending;
            let (named, _) = self.defined_names(n);
            let points = self
                .out
                .attributes
                .iter()
                .filter(|a| !a.options.constant)
                .map(|a| {
                    let file = named
                        .iter()
                        .find(|(_, name)| **name == a.tag)
                        .map_or_else(|| a.tag.to_uppercase(), |(file, _)| file.clone());
                    Defined {
                        file,
                        tag: a.tag.clone(),
                        p: a.p,
                        movable: a.options.movable,
                        text: kentos_contracts::AttributeText::of(a),
                    }
                })
                .collect::<Vec<_>>();
            if !points.is_empty() {
                let base = v(block.base[0], block.base[1]);
                self.attribute_points.insert(n.clone(), (base, points));
            }
            defs.push(BlockDefinition {
                dynamic: None,
                xref: block.xref.then(|| kentos_contracts::XrefSource {
                    path: block.xref_path.clone(),
                    relative: (!block.xref_path.starts_with('/') && !block.xref_path.contains(':'))
                        .then(|| block.xref_path.clone()),
                    kind: if block.overlay {
                        kentos_contracts::XrefKind::Overlay
                    } else {
                        kentos_contracts::XrefKind::Attach
                    },
                    // Unloaded source: no file has been read. Zero is an unknown digest sentinel.
                    digest: "0".repeat(64),
                    unloaded: true,
                    group: None,
                    parent: None,
                    objects: Vec::new(),
                    page: None,
                    underlay: None,
                }),
                card: None,
                id: self.kept[n],
                name: block.name.clone(),
                base: v(block.base[0], block.base[1]),
                entities,
                units: None,
                attributes: {
                    if let Some(t) = &mut self.out.trace {
                        t.attributes(&block.name);
                    }
                    std::mem::take(&mut self.out.attributes)
                },
                description: (!block.description.trim().is_empty())
                    .then(|| block.description.clone()),
            });
        }
        break_cycles(&mut defs, &mut self.out.report);
        // Deeper than a drawing's blocks may nest (the rule of `blocks::nesting`).
        let index: HashMap<BlockId, usize> =
            defs.iter().enumerate().map(|(i, d)| (d.id, i)).collect();
        nesting(&defs, &index).ok()?;
        for d in &mut defs {
            if let Some(t) = &mut self.out.trace {
                t.block(&d.name, &d.entities);
            }
            for (k, e) in d.entities.iter_mut().enumerate() {
                e.base_mut().id = k as u32 + 1;
            }
        }
        Some(defs)
    }

    /// Leaves out the format's own blocks (“_…”) that no insert places, in the
    /// drawing or in a definition kept; says how many blocks came and how many
    /// of them nothing places.
    pub fn keep_used(&mut self, defs: Vec<BlockDefinition>) -> Vec<BlockDefinition> {
        let placed = |id: BlockId, entities: &[Entity]| {
            entities
                .iter()
                .any(|e| matches!(e, Entity::Insert(i) if i.block == id))
        };
        let used: Vec<bool> = defs
            .iter()
            .map(|d| {
                placed(d.id, &self.out.entities) || defs.iter().any(|o| placed(d.id, &o.entities))
            })
            .collect();
        let kept: Vec<(BlockDefinition, bool)> = defs
            .into_iter()
            .zip(used)
            .filter(|(d, used)| *used || !d.name.starts_with('_'))
            .collect();
        // What the format's own blocks kept said; the others' goes with them.
        for (d, _) in &kept {
            if let Some(said) = self.aside.remove(&d.id) {
                self.out.report.absorb(said);
            }
        }
        self.aside.clear();
        let unused = kept.iter().filter(|(_, used)| !used).count();
        // A definition's object on a layer of its own shows as DXF readers show it: with that layer's look, while that
        // layer shows (docs/adr/0315 §2); nothing to say.
        if !kept.is_empty() {
            let mut fact = format!("{} tanım", kept.len());
            if unused > 0 {
                fact.push_str(&format!(" ({unused} tanesi yerleştirilmemiş)"));
            }
            self.out.report.fact("Blok", fact);
        }
        kept.into_iter().map(|(d, _)| d).collect()
    }

    fn push(&mut self, e: Entity) {
        // A definition's objects are counted and placed by its inserts, not here.
        if self.defining {
            self.out.entities.push(e);
            return;
        }
        if self.out.entities.len() >= self.out.limit {
            self.out.truncated += 1;
            return;
        }
        let layer = &e.base().layer_id;
        *self.out.per_layer.entry(layer.clone()).or_insert(0) += 1;
        self.out.report.count(e.kind());
        for p in anchor_points(&e) {
            self.out.extend_bounds(p);
        }
        self.out.entities.push(e);
    }

    fn skip(&mut self, what: &str, reason: &str, line: u32) {
        self.out.report.skip(what, reason, line);
        if reason == BAD_EXTRUSION {
            self.out.report.decide_quiet(
                Topic::Ocs,
                "ocs_invalid_extrusion",
                what,
                "doğrultusu (210) geçersiz; nesne alınmadı",
                line,
            );
        }
    }

    fn polyline_loss(&mut self, code: &str, what: &str, reason: &str, line: u32) {
        self.out.report.polyline_loss(code, what, reason, line);
        // The losses that are decisions on the drawing's planes and blocks (docs/adr/1010).
        match code {
            "block_ocs" => {
                self.out
                    .report
                    .decide_quiet(Topic::Ocs, "ocs_block_tilted", what, reason, line)
            }
            "nonuniform_bulge" => self.out.report.decide_quiet(
                Topic::Block,
                "block_nonuniform_arcs_sampled",
                what,
                reason,
                line,
            ),
            _ => {}
        }
    }

    /// How an object in its own plane (its extrusion, 210) came into the plan (docs/adr/1010): one whose plane is
    /// the plan's turned over is mirrored exactly; one in a tilted plane is projected straight down.
    fn plane_decision(&mut self, e: &Parsed) {
        if !matches!(
            e.kind,
            Kind::Circle { .. }
                | Kind::Arc { .. }
                | Kind::LwPolyline { .. }
                | Kind::Text { .. }
                | Kind::Insert { .. }
                | Kind::Hatch(_)
        ) {
            return;
        }
        let [x, y, z] = e.common.extrusion;
        if x == 0.0 && y == 0.0 && z > 0.0 {
            return;
        }
        let (code, words) = if x == 0.0 && y == 0.0 && z < 0.0 {
            (
                "ocs_flipped_mirrored",
                "düzlemi ters (210: 0, 0, −1); plana aynalanarak kesin alındı",
            )
        } else {
            (
                "ocs_tilted_projected",
                "eğik düzlemde; plana dik izdüşümüyle alındı, kendi düzlemi saklanmadı",
            )
        };
        self.out
            .report
            .decide_quiet(Topic::Ocs, code, &e.name, words, e.line);
    }

    fn note(&mut self, what: &str, reason: &str, line: u32) {
        self.out.report.note(what, reason, line);
    }

    /// The layer an object goes on: children on layer 0 take the insert's layer.
    /// Spelled as the LAYER table spells it: "parsel" on an entity is the table's "PARSEL".
    /// A definition's object on 0 has none of its own (`""`, the block's): its
    /// insert's layer draws it and Patlat puts it there (docs/adr/0144 §3); one
    /// on another layer names it, for Patlat (the import maps it to the
    /// drawing's layer), while its insert's layer draws it.
    fn layer_of(&self, e: &Parsed, ctx: &Ctx) -> String {
        let layer = match (&ctx.layer, e.common.layer.as_str()) {
            (Some(l), "0") => l.clone(),
            (_, name) => self
                .lib
                .layer_names
                .get(&name.to_uppercase())
                .cloned()
                .unwrap_or_else(|| name.to_string()),
        };
        if ctx.definition && layer == "0" {
            String::new()
        } else {
            layer
        }
    }

    /// Its own line weight (docs/adr/0139): none for BYLAYER (in a definition
    /// `byLayer`) and the drawing's default, the insert's for BYBLOCK, else the
    /// group's millimetres; BYBLOCK at a definition's top none (the insert's,
    /// when it is drawn), and where the insert's is its layer's on its layer.
    fn weight_of(&self, e: &Parsed, ctx: &Ctx) -> Option<f64> {
        match e.common.weight {
            // In a definition BYLAYER stays its layer's (`byLayer`, docs/adr/0315 §2).
            Weight::ByLayer => None,
            Weight::Default => Some(DEFAULT_LINE_WEIGHT),
            Weight::ByBlock if ctx.definition && ctx.layer.is_none() => None,
            Weight::ByBlock if Self::handed_by_layer(e, ctx, LookPart::LineWeight) => None,
            Weight::ByBlock => ctx.byblock_weight,
            Weight::Mm(w) => Some(w),
        }
    }

    /// What an insert hands its BYBLOCK children: its own weight, or its layer's.
    fn insert_weight(&self, e: &Parsed, ctx: &Ctx, layer: &str) -> Option<f64> {
        match e.common.weight {
            Weight::ByLayer => self.lib.layer_weights.get(&layer.to_uppercase()).copied(),
            Weight::ByBlock => ctx.byblock_weight,
            Weight::Default => Some(DEFAULT_LINE_WEIGHT),
            Weight::Mm(w) => Some(w),
        }
    }

    /// The elevations of an object's vertices from the Z the file gives them
    /// (`locals`, in the object's own frame) under the inserts above it
    /// (docs/adr/0142): none, unless some vertex is above or below 0, or
    /// something says the zeros are heights: `own` (an elevation the object
    /// itself has, a LWPOLYLINE's 38), an insert set at a height, or KentOS's
    /// data. A file's 0 is no elevation: the Z of a 2D drawing is 0. Once one
    /// vertex has an elevation every vertex has its own, 0 too; a Z the maps
    /// make infinite is none.
    fn heights(
        placement: Map3,
        e: &Parsed,
        locals: impl Iterator<Item = P3> + Clone,
        own: bool,
    ) -> Option<Vec<Option<f64>>> {
        let world = |p: P3| Some(placement.point(p)[2]).filter(|z| z.is_finite());
        let says = own || placement.height_origin() != 0.0 || e.meta.as_ref().is_some_and(|m| m.z);
        // Most drawings have none: look before making a list.
        let some = locals.clone().filter_map(world);
        if !(some.clone().any(|z| z != 0.0) || (says && some.clone().next().is_some())) {
            return None;
        }
        Some(locals.map(world).collect())
    }

    /// The Z of the level plane an object lies in (docs/adr/9407 decision 27), from `local`, a point of the plane in
    /// the object's own frame, under `placement`: by the zero rule of [`Self::heights`], its own elevation counting
    /// when `local`'s Z is not 0. None in a plane the placement tilts: the object comes in as its plan, said
    /// (`plane_decision`, `block_ocs`).
    fn plane_z(placement: Map3, e: &Parsed, local: P3) -> Option<f64> {
        if !placement.keeps_level() {
            return None;
        }
        Self::heights(placement, e, std::iter::once(local), local[2] != 0.0)?
            .first()
            .copied()
            .flatten()
    }

    /// [`Self::plane_z`] of an object in its own plane (its extrusion, 210) at `local` (object coordinates).
    fn ocs_plane_z(ctx: &Ctx, ext: P3, e: &Parsed, local: P3) -> Option<f64> {
        Self::plane_z(Map3::ocs(ext)?.then(ctx.full), e, local)
    }

    /// An object's own look from its 6, 48 and 440 (docs/adr/0260 §2, §3): a
    /// named line type as KentOS draws it (BYBLOCK none; BYLAYER, or no 6, none
    /// in the drawing and in a definition on a layer other than 0 that layer's,
    /// as its colour and weight, docs/adr/0312 §4), a pattern scale other than
    /// 1, a transparency from its alpha in whole percents (BYLAYER and BYBLOCK
    /// none), at most 90 %. Inside an exploded insert a BYBLOCK part is the
    /// insert's, and a pattern scale it has none of its own (docs/adr/8053 §13).
    fn look_of(&self, e: &Parsed, ctx: &Ctx) -> kentos_contracts::ObjectLook {
        let c = &e.common;
        let up = c
            .line_type
            .as_deref()
            .map(str::to_uppercase)
            .unwrap_or_default();
        let handed = ctx.layer.as_ref().map(|_| &ctx.byblock_look);
        // A pattern of the table by its name; in a definition BYLAYER on another layer than 0 its layer's
        // (docs/adr/0313 §6). BYBLOCK: the insert's own; its layer's, as that layer's when the object is on a layer of
        // its own (an object on 0 is on the insert's layer, `handed_by_layer`).
        let (line_type, line_pattern) = match (up.as_str(), handed) {
            ("BYBLOCK", Some(h)) if h.line_type.is_some() => (h.line_type, h.line_pattern.clone()),
            ("BYBLOCK", Some(h)) if h.by_layer.contains(&LookPart::LineType) && c.layer != "0" => {
                let layer = ctx.layer.as_deref().unwrap_or_default().to_uppercase();
                (
                    self.lib.layer_line_types.get(&layer).copied(),
                    self.lib.layer_patterns.get(&layer).cloned(),
                )
            }
            ("BYBLOCK" | "" | "BYLAYER", _) => (None, None),
            _ => (
                Some(self.lib.ltypes.get(&up).copied().unwrap_or_else(|| {
                    super::classify_name(c.line_type.as_deref().unwrap_or_default())
                })),
                self.pattern_names.get(&up).cloned(),
            ),
        };
        let line_type_scale = c
            .ltscale
            .filter(|s| s.is_finite() && *s > 0.0 && *s != 1.0)
            .map(|s| s.min(kentos_contracts::MAX_LINE_TYPE_SCALE))
            .or_else(|| handed.and_then(|h| h.line_type_scale));
        let by_block_transparency = c
            .transparency
            .is_some_and(|v| v & 0x0300_0000 == 0x0100_0000);
        let transparency = c
            .transparency
            .filter(|v| v & 0x0200_0000 != 0)
            .map(|v| {
                let alpha = (v & 0xFF) as f64;
                let percent = ((255.0 - alpha) / 255.0 * 100.0).round();
                (percent / 100.0).min(kentos_contracts::MAX_TRANSPARENCY)
            })
            .filter(|t| *t > 0.0)
            .or_else(|| {
                handed
                    .filter(|_| by_block_transparency)
                    .and_then(|h| h.transparency)
            });
        // A definition's object keeps BYLAYER as such (docs/adr/0315 §2): its layer's, the insert's layer's on 0;
        // BYBLOCK and anything else unset is the insert's.
        let by_layer = if ctx.definition {
            let handed_layers = |part| Self::handed_by_layer(e, ctx, part);
            let color = match c.color {
                Color::ByLayer => true,
                Color::ByBlock => handed_layers(LookPart::Color),
                _ => false,
            };
            let line_type = match up.as_str() {
                "" | "BYLAYER" => true,
                "BYBLOCK" => handed_layers(LookPart::LineType),
                _ => false,
            };
            let weight = match c.weight {
                Weight::ByLayer => true,
                Weight::ByBlock => handed_layers(LookPart::LineWeight),
                _ => false,
            };
            let transparency = c.transparency.is_none_or(|v| v & 0x0300_0000 == 0)
                || (by_block_transparency && handed_layers(LookPart::Transparency));
            [
                (LookPart::Color, color),
                (LookPart::LineType, line_type),
                (LookPart::LineWeight, weight),
                (LookPart::Transparency, transparency),
            ]
            .into_iter()
            .filter(|(_, yes)| *yes)
            .map(|(p, _)| p)
            .collect()
        } else {
            Vec::new()
        };
        kentos_contracts::ObjectLook {
            line_type,
            line_pattern,
            line_type_scale,
            transparency,
            by_layer,
            line_weight_default: c.weight == Weight::Default,
            ..Default::default()
        }
    }

    /// Whether an object's BYBLOCK `part` is its layer's (docs/adr/8053 §13): in a definition, inside an exploded
    /// insert whose part is its layer's, an object on 0 is on that layer.
    fn handed_by_layer(e: &Parsed, ctx: &Ctx, part: LookPart) -> bool {
        ctx.definition
            && ctx.layer.is_some()
            && e.common.layer == "0"
            && ctx.byblock_look.by_layer.contains(&part)
    }

    /// The colour an insert hands its BYBLOCK children (docs/adr/8053 §13): its own; its layer's; in a definition none
    /// when it is the definition's insert's (BYBLOCK at the definition's top, or BYLAYER on its layer 0).
    fn handed_color(&self, e: &Parsed, ctx: &Ctx, layer: &str) -> Option<String> {
        match e.common.color {
            Color::ByLayer if ctx.definition && layer.is_empty() => None,
            Color::ByLayer => Some(
                self.lib
                    .layer_colors
                    .get(&layer.to_uppercase())
                    .cloned()
                    .unwrap_or_else(|| "ink".to_string()),
            ),
            Color::ByBlock if ctx.definition && ctx.layer.is_none() => None,
            Color::ByBlock if Self::handed_by_layer(e, ctx, LookPart::Color) => None,
            Color::ByBlock => ctx.byblock.clone(),
            Color::Aci(n) => Some(aci::color(n)),
            Color::True(rgb) => Some(aci::true_color(rgb)),
        }
    }

    /// The colour override: none for BYLAYER (in a definition `byLayer`), the
    /// insert's colour for BYBLOCK; none for BYBLOCK at a definition's top (the
    /// insert's colour, when it is drawn) and where the insert's is its layer's
    /// on its layer (`byLayer`, docs/adr/8053 §13).
    fn color_of(&self, e: &Parsed, ctx: &Ctx) -> Option<String> {
        match e.common.color {
            // In a definition BYLAYER stays its layer's (`byLayer`, docs/adr/0315 §2).
            Color::ByLayer => None,
            Color::ByBlock if ctx.definition && ctx.layer.is_none() => None,
            // The insert's colour is its layer's and the object on 0 is on it (`byLayer`, docs/adr/8053 §13).
            Color::ByBlock if Self::handed_by_layer(e, ctx, LookPart::Color) => None,
            // The drawing's own object, in no block: it stays BYBLOCK (docs/adr/9507 §6).
            Color::ByBlock if !ctx.definition => Some(
                ctx.byblock
                    .clone()
                    .unwrap_or_else(|| kentos_contracts::colour::BY_BLOCK.to_owned()),
            ),
            Color::ByBlock => ctx.byblock.clone(),
            Color::Aci(n) => Some(aci::color(n)),
            Color::True(rgb) => Some(aci::true_color(rgb)),
        }
    }

    pub fn emit(&mut self, e: &Parsed, ctx: &Ctx) {
        let start = self.out.entities.len();
        if let Some(t) = &mut self.out.trace {
            t.begin(e.handle);
        }
        let outer = std::mem::replace(&mut self.looked_upto, start);
        self.emit_kind(e, ctx);
        let end = self.out.entities.len();
        // An exploded insert's objects took its look part by part as they were read (`looked_upto`, docs/adr/8053
        // §13); before, its whole look was written over theirs and a dashed line in a nested block came in continuous.
        let from = std::mem::replace(&mut self.looked_upto, outer).max(start);
        // Its own line type, pattern scale and transparency (docs/adr/0260): BYLAYER and BYBLOCK are its source's.
        let look = self.look_of(e, ctx);
        if !look.is_empty() {
            for x in &mut self.out.entities[from..end] {
                // A part the object has a value of its own is not its layer's (docs/adr/8053 §12): an exploded
                // insert's attribute keeps its own colour and weight, and an own value is drawn before `byLayer`.
                let mut own = look.clone();
                let base = x.base();
                own.by_layer.retain(|part| match part {
                    LookPart::Color => base.color.is_none(),
                    LookPart::LineWeight => base.line_weight.is_none(),
                    _ => true,
                });
                // What makes it a mask is the object's kind, not its look's.
                own.wipeout = own.wipeout.or(base.look.wipeout);
                x.base_mut().look = own;
            }
        }
        if let Some(meta) = &e.meta {
            for x in &mut self.out.entities[start..end] {
                apply_meta(meta, x);
            }
        }
        if let Some(link) = &e.link {
            for x in &mut self.out.entities[from..end] {
                let list = &mut x.base_mut().attachments;
                if list.is_empty() {
                    list.push(link.attachment());
                }
            }
        }
        if let Some(t) = &mut self.out.trace {
            t.end(&mut self.out.entities[start..], self.out.attributes.len());
        }
        // Holes and the polygons they belong to are linked by handle, in model space or in a
        // kept block's own objects (as KentOS writes them).
        // An opened insert's own objects too (docs/adr/9227): their holes go back into their polygons in each placing.
        let own = ctx.chain.len() == self.scope || (ctx.definition && ctx.chain.len() == 1);
        if own && end == start + 1 {
            if let Some(h) = e.handle {
                self.out.handles.insert(h, start);
            }
            if let Some(owner) = e.meta.as_ref().and_then(|m| m.hole_of) {
                self.out.holes.push((start, owner));
            }
        }
    }

    /// Moves the polygons KentOS data names as holes into their polygons
    /// ("adalı alan") once every object is read. A hole whose polygon is
    /// missing (not in the file, or not a polygon) stays a polygon of its own.
    pub fn merge_holes(&mut self) {
        self.merge_holes_from(0);
    }

    /// [`Emitter::merge_holes`] among the objects from `from` on: an opened insert's own (docs/adr/9227), its holes
    /// and their polygons both in that placing. The objects before it stay where they are.
    fn merge_holes_from(&mut self, from: usize) {
        if self.out.holes.is_empty() {
            return;
        }
        // A definition's objects are not counted (its inserts are).
        let counted = !self.defining;
        let out = &mut self.out;
        let mut gone = vec![false; out.entities.len().saturating_sub(from)];
        for (hole, owner) in std::mem::take(&mut out.holes) {
            let Some(&o) = out.handles.get(&owner) else {
                continue;
            };
            if o == hole || o < from || hole < from || gone[o - from] || gone[hole - from] {
                continue;
            }
            let ring = match &out.entities[hole] {
                Entity::Polygon(h) => RingGeometry {
                    pts: h.pts.clone(),
                    bulges: h.bulges.clone(),
                    zs: h.zs.clone(),
                },
                _ => continue,
            };
            if let Entity::Polygon(p) = &mut out.entities[o] {
                p.holes.get_or_insert_with(Vec::new).push(ring);
                gone[hole - from] = true;
                if let Some(t) = &mut out.trace {
                    t.join(out.entities[hole].base().id, out.entities[o].base().id);
                }
            }
        }
        if !gone.contains(&true) {
            return;
        }
        // The objects after it move up: the handles and the ties follow them (docs/adr/0333 §2).
        let mut moved = Vec::with_capacity(gone.len());
        let mut kept = from;
        for &g in &gone {
            moved.push((!g).then_some(kept));
            kept += usize::from(!g);
        }
        let place = |at: usize| {
            if at < from {
                Some(at)
            } else {
                moved[at - from]
            }
        };
        out.handles.retain(|_, at| match place(*at) {
            Some(n) => {
                *at = n;
                true
            }
            None => false,
        });
        out.ties.retain_mut(|t| match place(t.hatch) {
            Some(n) => {
                t.hatch = n;
                true
            }
            None => false,
        });
        let (per_layer, report) = (&mut out.per_layer, &mut out.report);
        let tail: Vec<Entity> = out.entities.drain(from..).collect();
        for (e, g) in tail.into_iter().zip(gone) {
            if !g {
                out.entities.push(e);
            } else if counted && let Entity::Polygon(p) = &e {
                if let Some(n) = per_layer.get_mut(&p.base.layer_id) {
                    *n -= 1;
                }
                report.uncount("polygon");
            }
        }
    }

    /// Ties each associative hatch of model space to its objects (docs/adr/0333 §2), once every object is read and
    /// the holes merged: the outer path's one closed object is its closed object, else its objects close its face;
    /// the other paths' objects are its islands. The ids are stand-ins for the objects' places among the objects
    /// ([`kentos_contracts::import_placeholder`]); the import puts the objects' ids in their place. A hatch whose
    /// objects are not all read, or whose seed is not in it, follows nothing and is said.
    pub fn tie_hatches(&mut self) {
        let out = &mut self.out;
        for t in std::mem::take(&mut out.ties) {
            let at = |h: &u64| out.handles.get(h).copied();
            let resolved: Option<Vec<Vec<usize>>> = t
                .sources
                .iter()
                .map(|s| s.iter().map(at).collect())
                .collect();
            let Some(resolved) = resolved else {
                out.report.note(
                    "Tarama (HATCH)",
                    "ilişkili taramanın sınır nesnelerinden biri alınmadı; tarama ilişkisiz alındı",
                    t.line,
                );
                continue;
            };
            let Some(Entity::Hatch(h)) = out.entities.get(t.hatch) else {
                continue;
            };
            // The outer path: the external one, else the first.
            let outer_path = t.flags.iter().position(|f| f & 1 != 0).unwrap_or(0);
            let id = |i: usize| kentos_contracts::import_placeholder(i as u32);
            let mine = resolved.get(outer_path).cloned().unwrap_or_default();
            let closed = |i: usize| match out.entities.get(i) {
                Some(Entity::Polygon(_) | Entity::Circle(_)) => true,
                Some(Entity::Polyline(p)) => p.closed,
                Some(Entity::Ellipse(e)) => (e.t1 - e.t0).abs() >= std::f64::consts::TAU - 1e-9,
                Some(Entity::Nurbs(n)) => n.closed,
                _ => false,
            };
            let (outer, bounds) = match mine.as_slice() {
                [one] if closed(*one) => (Some(id(*one)), Vec::new()),
                many => (None, many.iter().map(|&i| id(i)).collect()),
            };
            let mut islands: Vec<kentos_contracts::EntityId> = Vec::new();
            for (k, list) in resolved.iter().enumerate() {
                if k == outer_path {
                    continue;
                }
                for &i in list {
                    let x = id(i);
                    if Some(x) != outer && !bounds.contains(&x) && !islands.contains(&x) {
                        islands.push(x);
                    }
                }
            }
            if outer.is_none() && bounds.is_empty() {
                continue;
            }
            // The seed: the file's that is in the hatch, else its outer ring's middle when that is.
            let inside = |p: Vec2| {
                let ring = to_core(&h.ring);
                ring_contains(&ring, p)
                    && !h
                        .holes
                        .iter()
                        .flatten()
                        .any(|hole| ring_contains(&to_core(hole), p))
            };
            let middle = {
                let n = h.ring.len() as f64;
                v(
                    h.ring.iter().map(|p| p.x).sum::<f64>() / n,
                    h.ring.iter().map(|p| p.y).sum::<f64>() / n,
                )
            };
            let Some(seed) = t
                .seeds
                .iter()
                .copied()
                .chain(std::iter::once(middle))
                .find(|p| inside(*p))
            else {
                out.report.note(
                    "Tarama (HATCH)",
                    "ilişkili taramanın tohum noktası bölgesinde değil; tarama ilişkisiz alındı",
                    t.line,
                );
                continue;
            };
            let assoc = kentos_contracts::HatchAssoc {
                outer,
                gap: None,
                bounds,
                islands,
                cutouts: Vec::new(),
                seed,
            };
            if let Some(Entity::Hatch(h)) = out.entities.get_mut(t.hatch) {
                h.assoc = Some(Box::new(assoc));
            }
        }
    }
}

/// A text's fields from its KENTOS data (docs/adr/0325 §1), when they hold for its letters; none else (the letters
/// stay, the bindings go).
fn kept_fields(e: &Parsed, text: &str) -> Vec<kentos_contracts::TextField> {
    e.meta
        .as_ref()
        .and_then(|m| m.fields.as_deref())
        .and_then(|json| serde_json::from_str::<Vec<kentos_contracts::TextField>>(json).ok())
        .filter(|f| kentos_contracts::text_fields_problem(f, text).is_none())
        .unwrap_or_default()
}

/// A KentOS architectural object (docs/adr/0339–0345), which DXF holds only through KentOS's data.
fn is_arch(e: &Entity) -> bool {
    matches!(
        e,
        Entity::Wall(_)
            | Entity::Opening(_)
            | Entity::Space(_)
            | Entity::Slab(_)
            | Entity::Grid(_)
            | Entity::Column(_)
            | Entity::Stair(_)
            | Entity::Ramp(_)
            | Entity::Beam(_)
            | Entity::Roof(_)
            | Entity::Railing(_)
            | Entity::Tag(_)
            | Entity::ViewMark(_)
    ) || matches!(e, Entity::Polyline(p) if p.space_separator.is_some())
}

/// [`kentos_geometry_core::geom::affine_path::exact_widths`] under the reader's map (docs/adr/1061 §3).
fn exact_widths(m: Tf, pts: &[Vec2], widths: &[[f64; 2]], closed: bool) -> Option<Vec<[f64; 2]>> {
    let pts: Vec<CoreVec2> = pts.iter().map(|p| CoreVec2::new(p.x, p.y)).collect();
    kentos_geometry_core::geom::affine_path::exact_widths(&core_affine(m), &pts, widths, closed)
}

/// [`kentos_geometry_core::geom::affine_path::arcs_as_nurbs`] under the reader's map (docs/adr/1061 §3).
fn arcs_as_nurbs(m: Tf, pts: &[Vec2], bulges: &[f64]) -> Option<(Vec<Vec2>, Vec<f64>, Vec<f64>)> {
    let pts: Vec<CoreVec2> = pts.iter().map(|p| CoreVec2::new(p.x, p.y)).collect();
    let (ctrl, w, knots) =
        kentos_geometry_core::geom::affine_path::arcs_as_nurbs(&core_affine(m), &pts, bulges)?;
    Some((ctrl.into_iter().map(|c| v(c.x, c.y)).collect(), w, knots))
}

fn core_affine(m: Tf) -> kentos_geometry_core::geom::affine::Affine {
    [m.a, m.b, m.c, m.d, m.e, m.f]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A rational quadratic Bézier piece at t.
    fn bezier(c: &[Vec2], w: &[f64], t: f64) -> Vec2 {
        let b = [(1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t];
        let s: f64 = (0..3).map(|i| b[i] * w[i]).sum();
        v(
            (0..3).map(|i| b[i] * w[i] * c[i].x).sum::<f64>() / s,
            (0..3).map(|i| b[i] * w[i] * c[i].y).sum::<f64>() / s,
        )
    }

    #[test]
    fn arcs_under_a_nonuniform_map_are_exact_rational_pieces() {
        // A half circle of radius 1 from (1, 0) to (−1, 0) counter-clockwise (bulge 1, through (0, 1); split in two
        // quarters), then a line
        // to (−1, −2), under x×3, y×0.5: every point of the first piece is on the ellipse (x/3)² + (y/0.5)² = 1 with
        // y ≥ 0 (analytically, not by KentOS's NURBS code); the second piece is the straight line x = −3.
        let m = Tf::scale(3.0, 0.5);
        let (ctrl, w, knots) =
            arcs_as_nurbs(m, &[v(1.0, 0.0), v(-1.0, 0.0), v(-1.0, -2.0)], &[1.0, 0.0])
                .expect("exact");
        assert_eq!(
            knots,
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 3.0]
        );
        assert_eq!(ctrl.len(), 7);
        for piece in 0..2 {
            for k in 0..=64 {
                let p = bezier(
                    &ctrl[piece * 2..piece * 2 + 3],
                    &w[piece * 2..piece * 2 + 3],
                    f64::from(k) / 64.0,
                );
                let r = (p.x / 3.0) * (p.x / 3.0) + (p.y / 0.5) * (p.y / 0.5);
                assert!((r - 1.0).abs() < 1e-12 && p.y >= -1e-15, "{p:?} {r}");
            }
        }
        // The half circle is split in its middle, (0, 1), mapped exactly to (0, 0.5): two quarter pieces and the line.
        let mid = ctrl[2];
        assert!(
            mid.x.abs() < 1e-12 && (mid.y - 0.5).abs() < 1e-12,
            "{mid:?}"
        );
        for k in 0..=8 {
            let p = bezier(&ctrl[4..7], &w[4..7], f64::from(k) / 8.0);
            assert!((p.x + 3.0).abs() < 1e-12, "{p:?}");
        }
        // A clockwise quarter (bulge −tan(22.5°)) from (0, 0) to (1, 1) about (1, 0): on (x − 3)²/9 + (y/0.5)² = 1.
        let b = -(hypot(1.0, 1.0) - 1.0); // tan(22.5°) = √2 − 1
        let (c2, w2, _) = arcs_as_nurbs(m, &[v(0.0, 0.0), v(1.0, 1.0)], &[b]).expect("exact");
        for k in 0..=32 {
            let p = bezier(&c2, &w2, f64::from(k) / 32.0);
            let r = ((p.x - 3.0) / 3.0) * ((p.x - 3.0) / 3.0) + (p.y / 0.5) * (p.y / 0.5);
            assert!((r - 1.0).abs() < 1e-12, "{p:?} {r}");
        }
        assert!(arcs_as_nurbs(m, &[v(0.0, 0.0), v(0.0, 0.0)], &[0.5]).is_none());
    }

    #[test]
    fn a_wide_straight_edge_keeps_its_strip_under_a_nonuniform_map() {
        // A 2 wide edge along x under x×3, y×0.5: the strip's half widths ±1 in y go to ±0.5, the edge stays along
        // x; along y under the same map, ±1 in x goes to ±3 across it. A 45° edge: |det| = 1.5, |M·t| = √(9+0.25)/√2.
        let m = Tf::scale(3.0, 0.5);
        let pts = [v(0.0, 0.0), v(4.0, 0.0), v(4.0, 4.0), v(8.0, 8.0)];
        let w = exact_widths(
            m,
            &pts,
            &[[2.0, 2.0], [2.0, 1.0], [2.0, 2.0], [0.0, 0.0]],
            false,
        )
        .expect("widths");
        assert_eq!(w[0], [1.0, 1.0]);
        assert_eq!(w[1], [6.0, 3.0]);
        let k = 1.5 * hypot(1.0, 1.0) / hypot(3.0, 0.5);
        assert!((w[2][0] - 2.0 * k).abs() < 1e-12, "{w:?}");
        assert_eq!(w[3], [0.0, 0.0]);
        assert!(
            exact_widths(
                m,
                &[v(0.0, 0.0), v(0.0, 0.0)],
                &[[1.0, 1.0], [0.0, 0.0]],
                false
            )
            .is_none()
        );
        assert!(exact_widths(Tf::scale(1.0, 0.0), &pts, &[[1.0, 1.0]; 4], false).is_none());
    }

    #[test]
    fn a_clockwise_arc_edge_is_read_mirrored() {
        // A clockwise quarter from 90° to 0° is stored as 270° → 360°.
        let mut out = Vec::new();
        arc_edge(v(0.0, 0.0), 1.0, 270.0, 360.0, false, None, &mut out);
        assert!(
            dist(out[0], v(0.0, 1.0)) < 1e-12
                && dist(*out.last().expect("end"), v(1.0, 0.0)) < 1e-12,
            "{out:?}"
        );
        // Counter-clockwise: as stored.
        let mut out = Vec::new();
        arc_edge(v(0.0, 0.0), 2.0, 0.0, 90.0, true, None, &mut out);
        assert!(
            dist(out[0], v(2.0, 0.0)) < 1e-12
                && dist(*out.last().expect("end"), v(0.0, 2.0)) < 1e-12
        );
        assert_eq!(out.len(), 19);
    }

    #[test]
    fn boundary_paths_say_when_they_were_sampled_or_stood_in_for() {
        // A polyline path: bulges sampled as the app samples its own rings; straight ones are not curved.
        let b = path_points(&Path::Poly {
            pts: vec![[0.0, 0.0], [2.0, 0.0]],
            bulges: vec![1.0, 1.0],
        });
        assert_eq!((b.pts.len(), b.curved, b.rough), (72, true, false));
        let b = path_points(&Path::Poly {
            pts: vec![[0.0, 0.0], [2.0, 0.0], [2.0, 2.0]],
            bulges: vec![0.0; 3],
        });
        assert_eq!((b.pts.len(), b.curved, b.rough), (3, false, false));
        // A spline edge whose knots do not fit its control points: the control points stand in, and that is said.
        let spline = Edge::Spline {
            degree: 3,
            knots: vec![0.0, 1.0],
            ctrl: vec![[0.0, 0.0], [1.0, 1.0], [2.0, 0.0], [3.0, 1.0]],
            weights: Vec::new(),
        };
        let b = path_points(&Path::Edges(vec![
            Edge::Line {
                a: [3.0, 1.0],
                b: [0.0, 0.0],
            },
            spline,
        ]));
        assert_eq!((b.pts.len(), b.curved, b.rough), (6, true, true));
    }
}
