//! The drawing as the GPU draws it (TODOS.md REN-01, REN-07): GPU-ready
//! arrays built on the CPU from a drawing in the `.kcad` v1 terms (the
//! contracts' `LayerNode` and `Entity`), read through [`Drawing`]: a
//! `DocumentSnapshotV1`, or a host's live document without a copy. Nothing
//! here writes to the drawing; tessellation and triangulation are for
//! display only and come from the shared geometry core.
//!
//! A scene is two parts, uploaded and cached separately:
//! - the fixed part ([`build_fixed`]): points, straight lines and paths,
//!   straight polygons with their fills, hatches. It changes only with the
//!   document (or the palette).
//! - the curves ([`build_curves`]): circles, arcs, ellipses, splines and
//!   bulged paths, tessellated so that no chord strays from the curve by more
//!   than the on-screen tolerance at the current zoom. They are built again
//!   when the zoom leaves their band ([`lod`]), never per frame.
//!
//! - the construction lines ([`build_construction`]): infinite lines and
//!   rays, clipped to a box around the view;
//!   built again when the view leaves the box.
//!
//! The parts list the same layers in the same order: the leaves of the layer
//! tree that are visible with all their ancestors, the top of the list drawn
//! last. Colours are resolved here: the object's own
//! colour, else its layer's; theme tokens through the host's palette.
//! Dimensions are their layout's lines here, their values text over the
//! scene (the host's, as on the web); text objects are the host's too. A
//! dimension the core cannot lay out is counted, not guessed at.

use std::collections::{BTreeMap, HashMap};
use std::f64::consts::TAU;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

use kentos_contracts::{
    DocumentSnapshotV1, DrawingFont, Entity, HatchEntity, HatchPatternType, LayerNode,
    LayerNodeType, PathEntity, PointSymbol, RingGeometry,
};
use kentos_geometry_core::coords::Coords;
use kentos_geometry_core::entity::{
    HatchPattern, Part, PointPart, Shape, dimension_geom, entity_bounds_in,
};
use kentos_geometry_core::geom::arc::sweep;
use kentos_geometry_core::geom::arrangement::Ring;
use kentos_geometry_core::geom::bulge::has_bulges;
use kentos_geometry_core::geom::deep::{
    Deep, arc_in_box, bulge_path_in_box, ellipse_in_box, split_at_box,
};
use kentos_geometry_core::geom::dimension::layout_dimension;
use kentos_geometry_core::geom::hatch::hatch_lines;
use kentos_geometry_core::geom::hatch_pattern::pattern_pieces;
use kentos_geometry_core::geom::leader;
use kentos_geometry_core::store::draw::clip_line;
use kentos_geometry_core::tessellate::{
    arc_points, bulge_path, catmull_rom, circle_ring, ellipse_points,
};
use kentos_geometry_core::text::Font;
use kentos_geometry_core::triangulate::triangulate_into;

use crate::color::{Palette, Rgba8};
use crate::layout::{FillVertex, MarkerInstance, SegmentInstance, join_code, joins, marker_shape};
use crate::precision::{MAX_SEGMENT_LENGTH, MAX_SEGMENT_PIECES, split_offset};
use crate::{Bounds, Vec2};

/// Diameter of a point mark when the layer's style names none, logical pixels.
pub const DEFAULT_MARK_SIZE: f32 = 7.0;
/// The diameter of a layer's dot when it has no point symbol (docs/adr/1540).
pub const DOT_MARK_SIZE: f32 = 4.0;
/// A solid hatch is its colour at this opacity.
const SOLID_HATCH_ALPHA: f64 = 0.45;
/// Tries at coarsening the curve tolerance (×4 each) to stay within the budget.
const BUDGET_ATTEMPTS: usize = 12;

static NEXT_PART: AtomicU64 = AtomicU64::new(1);

/// One drawn layer's share of a part: ranges into the part's arrays.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LayerRanges {
    /// Fill vertices (whole triangles).
    pub fills: Range<u32>,
    pub segments: Range<u32>,
    pub markers: Range<u32>,
}

/// GPU-ready geometry of some of the drawing's objects.
#[derive(Clone, Debug, Default)]
pub struct ScenePart {
    /// Unique per build: the renderer uploads a part it has not seen by this id.
    pub id: u64,
    /// The local origin the GPU offsets are taken from.
    pub origin: Vec2,
    pub fills: Vec<FillVertex>,
    pub segments: Vec<SegmentInstance>,
    pub markers: Vec<MarkerInstance>,
    /// Per drawn layer, bottom first.
    pub layers: Vec<LayerRanges>,
    /// Chord tolerance the curves were tessellated with, world units; 0 in the fixed part.
    pub tolerance: f64,
    /// Objects on drawn layers that are not drawn yet, by kind (fixed part only).
    pub not_drawn: BTreeMap<&'static str, usize>,
}

impl ScenePart {
    /// Bytes the part takes on the GPU.
    pub fn byte_size(&self) -> u64 {
        (std::mem::size_of_val(self.fills.as_slice())
            + std::mem::size_of_val(self.segments.as_slice())
            + std::mem::size_of_val(self.markers.as_slice())) as u64
    }
}

/// What a scene is built from: read-only access to a drawing, whether a
/// `.kcad` snapshot or a host's live document (the desktop's). The scene
/// keeps nothing of it; a host rebuilds when the drawing's revision changes.
pub trait Drawing {
    /// The top of the layer tree.
    fn layer_tree(&self) -> &[LayerNode];
    /// Every object, in document order.
    fn objects(&self) -> impl Iterator<Item = &Entity>;
    /// The local anchor near the data (`DocumentSnapshotV1::origin`).
    fn anchor(&self) -> kentos_contracts::Vec2;
    /// The project's drawing typeface: text boxes count in the extents.
    fn drawing_font(&self) -> Option<DrawingFont>;
}

impl Drawing for DocumentSnapshotV1 {
    fn layer_tree(&self) -> &[LayerNode] {
        &self.layers
    }

    fn objects(&self) -> impl Iterator<Item = &Entity> {
        self.entities.iter()
    }

    fn anchor(&self) -> kentos_contracts::Vec2 {
        self.origin
    }

    fn drawing_font(&self) -> Option<DrawingFont> {
        self.settings.drawing_font
    }
}

/// The local origin a drawing's GPU offsets are taken from: its own anchor
/// (“the GPU works relative to it”, `DocumentSnapshotV1::origin`), or the
/// middle of its objects when the anchor is unusable. The float32 parts keep
/// full precision wherever it lies (`precision`); a near origin only keeps
/// the numbers small.
pub fn scene_origin<D: Drawing + ?Sized>(doc: &D) -> Vec2 {
    let o = doc.anchor();
    if o.x.is_finite() && o.y.is_finite() {
        return Vec2::new(o.x, o.y);
    }
    extents(doc).map_or(Vec2::new(0.0, 0.0), |b| {
        Vec2::new((b.min_x + b.max_x) / 2.0, (b.min_y + b.max_y) / 2.0)
    })
}

/// Points, straight lines and paths, straight polygons and their fills, and hatches.
pub fn build_fixed<D: Drawing + ?Sized>(doc: &D, palette: &Palette, origin: Vec2) -> ScenePart {
    let layers = draw_layers(doc.layer_tree(), palette);
    let groups = by_layer(doc, &layers);
    let mut b = Builder::new(origin);
    let mut not_drawn = BTreeMap::new();
    for (layer, entities) in layers.iter().zip(&groups) {
        let start = b.start();
        for entity in entities {
            let color = entity_color(entity, layer, palette);
            match entity {
                Entity::Point(p) => {
                    b.marker(v(&p.p), color, layer.mark_size, layer.mark_shape);
                    // Every point of a multi-point object (docs/adr/0174).
                    for q in p.parts.iter().flatten() {
                        b.marker(v(&q.p), color, layer.mark_size, layer.mark_shape);
                    }
                }
                Entity::Line(l) => b.segment(v(&l.a), v(&l.b), color),
                Entity::Polyline(p) if !polygon_curved(p) => {
                    b.path(&points(&p.pts), false, color);
                    // Every part of a multi-part polyline (docs/adr/0174).
                    for q in p.parts.iter().flatten() {
                        b.path(&points(&q.pts), false, color);
                    }
                }
                Entity::Polygon(p) if !polygon_curved(p) => {
                    let mut rings = vec![points(&p.pts)];
                    rings.extend(p.holes.iter().flatten().map(|h| points(&h.pts)));
                    b.polygon(&rings, color, layer.fill);
                    // Every part is straight here: an arc anywhere sends the area to the curves.
                    for q in p.parts.iter().flatten() {
                        let mut rings = vec![points(&q.pts)];
                        rings.extend(q.holes.iter().flatten().map(|h| points(&h.pts)));
                        b.polygon(&rings, color, layer.fill);
                    }
                }
                Entity::Hatch(h) => b.hatch(h, color),
                Entity::Dimension(_) => {
                    let drawn = dimension_lines(&mut b, entity, color, Some(color));
                    if !drawn {
                        *not_drawn.entry(entity.kind()).or_insert(0) += 1;
                    }
                }
                // Its arrowhead solid in its colour (docs/adr/0146 §5).
                Entity::Leader(_) => leader_parts(&mut b, entity, color),
                // Its lines; its words over the scene, as text (docs/adr/0184 §2).
                Entity::Table(_) => table_lines(&mut b, entity, color),
                // Text over the scene (the host's); curves and bulged paths in the
                // curves part; construction lines in theirs.
                _ => {}
            }
        }
        b.finish(start);
    }
    b.into_part(0.0, not_drawn)
}

/// A dimension's layout lines (`layout_dimension`: extension lines, the
/// dimension line and its arrows); false when the core cannot lay it out.
fn dimension_lines(b: &mut Builder, entity: &Entity, color: Rgba8, fill: Option<Rgba8>) -> bool {
    let Some(layout) = dimension_geom(&shape(entity)).and_then(|d| layout_dimension(&d)) else {
        return false;
    };
    for [from, to] in layout.lines {
        b.segment(from, to, color);
    }
    // Filled arrowheads and dots (docs/adr/0183 §3): each outlined, filled with `fill` when given.
    for ring in layout.fills.unwrap_or_default() {
        b.polygon(&[ring], color, fill);
    }
    true
}

/// A leader's line on to its landing's end and its arrowhead (docs/adr/0146
/// §5, 0205 §7): its lines, and its areas filled solid in its colour.
fn leader_parts(b: &mut Builder, entity: &Entity, color: Rgba8) {
    let s = shape(entity);
    let (Shape::Leader { pts, .. }, Some(l)) = (&s, leader::layout_of(&s)) else {
        return;
    };
    b.path(&leader::drawn_path(pts, &l), false, color);
    for line in &l.head.lines {
        b.path(&line.pts, line.closed, color);
    }
    for ring in &l.head.fills {
        b.polygon(std::slice::from_ref(ring), color, Some(color));
    }
}

/// A table's lines and its frame's band, filled (docs/adr/0184 §2), as the core lays them out.
fn table_lines(b: &mut Builder, entity: &Entity, color: Rgba8) {
    let s = shape(entity);
    for [from, to] in kentos_geometry_core::geom::table::lines_of(&s) {
        b.segment(from, to, color);
    }
    for strip in kentos_geometry_core::geom::table::band_of(&s) {
        b.polygon(&[strip.to_vec()], color, Some(color));
    }
}

/// A construction line's part inside `clip` (`clip_line`), when it crosses it.
fn construction_line(b: &mut Builder, entity: &Entity, clip: &Bounds, color: Rgba8) {
    let (p, dir, ray) = match entity {
        Entity::Xline(c) => (v(&c.p), v(&c.dir), false),
        Entity::Ray(c) => (v(&c.p), v(&c.dir), true),
        _ => return,
    };
    if let Some([from, to]) = clip_line(p, dir, ray, clip) {
        b.segment(from, to, color);
    }
}

/// The grid's line spacing at `scale` (pixels per world unit), minor and
/// major: the smallest 1-2-5 step that keeps minor lines at least `min_px`
/// apart on screen; a major every five minors, four after a 5, so majors
/// land on round values.
pub fn grid_spacing(scale: f64, min_px: f64) -> (f64, f64) {
    let target = min_px / scale;
    let p = 10f64.powf(target.log10().floor());
    let m = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .find(|k| k * p >= target)
        .unwrap_or(10.0);
    let minor = m * p;
    (minor, minor * if m == 5.0 { 4.0 } else { 5.0 })
}

/// More grid lines than this across a view are no grid at its spacing: the view's box is not finite or the spacing is
/// below its coordinates' precision (a drawing of numbers near the largest float, shown whole). None are drawn; the
/// count stays bounded (an unbounded count looped without end, plan/render.md RM-16).
const MOST_GRID_LINES: f64 = 20_000.0;

/// The whole multiples of `minor` from `from` to `to` (both finite): the first and how many, or none when there would be
/// more than [`MOST_GRID_LINES`] or the step is below the numbers' precision.
fn grid_steps(from: f64, to: f64, minor: f64) -> Option<(f64, u32)> {
    if !(from.is_finite() && to.is_finite() && minor > 0.0 && minor.is_finite()) {
        return None;
    }
    let first = (from / minor).floor() * minor;
    let count = ((to - first) / minor).floor() + 1.0;
    let precise = minor > (first.abs() + to.abs()) * f64::EPSILON * 4.0;
    ((0.0..=MOST_GRID_LINES).contains(&count) && precise).then_some((first, count as u32))
}

/// Grid lines across `area` (absolute world coordinates), on round world
/// values so that they fall on round TM values, relative to `origin` (the
/// web's `buildGrid`): the minor lines one drawn layer, the major lines the
/// next, in `colors` (minor, major). None when the area is not finite or would
/// take more than [`MOST_GRID_LINES`].
pub fn build_grid(
    area: &Bounds,
    spacing: (f64, f64),
    origin: Vec2,
    colors: [Rgba8; 2],
) -> ScenePart {
    let (minor, major) = spacing;
    let mut b = Builder::new(origin);
    let (Some((x0, nx)), Some((y0, ny))) = (
        grid_steps(area.min_x, area.max_x, minor),
        grid_steps(area.min_y, area.max_y, minor),
    ) else {
        return b.into_part(0.0, BTreeMap::new());
    };
    if f64::from(nx) + f64::from(ny) > MOST_GRID_LINES {
        return b.into_part(0.0, BTreeMap::new());
    }
    let is_major = |v: f64| (v / major - (v / major).round()).abs() < 1e-6;
    for (major_layer, color) in [(false, colors[0]), (true, colors[1])] {
        let start = b.start();
        for i in 0..nx {
            let x = x0 + f64::from(i) * minor;
            if x > area.max_x {
                break;
            }
            if is_major(x) == major_layer {
                b.segment(Vec2::new(x, area.min_y), Vec2::new(x, area.max_y), color);
            }
        }
        for i in 0..ny {
            let y = y0 + f64::from(i) * minor;
            if y > area.max_y {
                break;
            }
            if is_major(y) == major_layer {
                b.segment(Vec2::new(area.min_x, y), Vec2::new(area.max_x, y), color);
            }
        }
        b.finish(start);
    }
    b.into_part(0.0, BTreeMap::new())
}

/// Plain lines in groups, each group in its colour, bottom first: an underlay model's plan at a level (docs/adr/8101),
/// its cut lines over the edges seen under the cut. One layer per group; the lines are the caller's, in world units.
/// Lines that follow one another end to start are one path: their corners are drawn once (docs/adr/9242), where a
/// seen-through plan's corners were dark dots.
pub fn build_lines(origin: Vec2, groups: &[(&[[Vec2; 2]], Rgba8)]) -> ScenePart {
    let mut b = Builder::new(origin);
    for (lines, color) in groups {
        let start = b.start();
        let mut chain: Vec<Vec2> = Vec::new();
        for [p, q] in lines.iter() {
            if chain.last() != Some(p) {
                b.path(&chain, false, *color);
                chain.clear();
                chain.push(*p);
            }
            chain.push(*q);
        }
        b.path(&chain, false, *color);
        b.finish(start);
    }
    b.into_part(0.0, BTreeMap::new())
}

/// Grid lines across `area` along a user coordinate system's axes (docs/adr/0261
/// §4): the frame's origin `at` and its x axis's angle from east, radians;
/// lines on whole multiples of the spacing from its origin, each drawn
/// across the part of the frame that covers `area`.
pub fn build_grid_framed(
    area: &Bounds,
    spacing: (f64, f64),
    origin: Vec2,
    colors: [Rgba8; 2],
    at: Vec2,
    angle: f64,
) -> ScenePart {
    if angle == 0.0 && at.x == 0.0 && at.y == 0.0 {
        return build_grid(area, spacing, origin, colors);
    }
    let (minor, major) = spacing;
    let mut b = Builder::new(origin);
    let finite = [
        area.min_x, area.min_y, area.max_x, area.max_y, at.x, at.y, angle,
    ]
    .iter()
    .all(|v| v.is_finite());
    if !(minor > 0.0 && minor.is_finite()) || !finite {
        return b.into_part(0.0, BTreeMap::new());
    }
    let (c, s) = (angle.cos(), angle.sin());
    let to_frame = |x: f64, y: f64| {
        let (dx, dy) = (x - at.x, y - at.y);
        (dx * c + dy * s, -dx * s + dy * c)
    };
    let to_world = |u: f64, v: f64| Vec2::new(at.x + u * c - v * s, at.y + u * s + v * c);
    let corners = [
        to_frame(area.min_x, area.min_y),
        to_frame(area.max_x, area.min_y),
        to_frame(area.max_x, area.max_y),
        to_frame(area.min_x, area.max_y),
    ];
    let (mut u0, mut u1, mut v0, mut v1) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for (u, v) in corners {
        u0 = u0.min(u);
        u1 = u1.max(u);
        v0 = v0.min(v);
        v1 = v1.max(v);
    }
    let is_major = |v: f64| (v / major - (v / major).round()).abs() < 1e-6;
    let (Some((first_u, nu)), Some((first_v, nv))) =
        (grid_steps(u0, u1, minor), grid_steps(v0, v1, minor))
    else {
        return b.into_part(0.0, BTreeMap::new());
    };
    if f64::from(nu) + f64::from(nv) > MOST_GRID_LINES {
        return b.into_part(0.0, BTreeMap::new());
    }
    for (major_layer, color) in [(false, colors[0]), (true, colors[1])] {
        let start = b.start();
        for i in 0..nu {
            let u = first_u + f64::from(i) * minor;
            if u > u1 {
                break;
            }
            if is_major(u) == major_layer {
                b.segment(to_world(u, v0), to_world(u, v1), color);
            }
        }
        for i in 0..nv {
            let v = first_v + f64::from(i) * minor;
            if v > v1 {
                break;
            }
            if is_major(v) == major_layer {
                b.segment(to_world(u0, v), to_world(u1, v), color);
            }
        }
        b.finish(start);
    }
    b.into_part(0.0, BTreeMap::new())
}

/// Infinite lines and rays, clipped to `clip` (the web clips them to the
/// view; a host keeps a box around the view and builds this part again when
/// the view leaves it). Layers as the other parts list them.
pub fn build_construction<D: Drawing + ?Sized>(
    doc: &D,
    palette: &Palette,
    origin: Vec2,
    clip: &Bounds,
) -> ScenePart {
    let layers = draw_layers(doc.layer_tree(), palette);
    let groups = by_layer(doc, &layers);
    let mut b = Builder::new(origin);
    for (layer, entities) in layers.iter().zip(&groups) {
        let start = b.start();
        for entity in entities {
            construction_line(&mut b, entity, clip, entity_color(entity, layer, palette));
        }
        b.finish(start);
    }
    b.into_part(0.0, BTreeMap::new())
}

/// Circles, arcs, ellipses, splines and bulged paths, tessellated with the
/// geometry core so that chords stray from the curve by at most `tolerance`
/// world units. When that would give more than `budget` chords (and fill
/// triangles), the tolerance is coarsened fourfold until it does not; the
/// part's `tolerance` says what was used.
pub fn build_curves<D: Drawing + ?Sized>(
    doc: &D,
    palette: &Palette,
    origin: Vec2,
    tolerance: f64,
    budget: usize,
) -> ScenePart {
    let layers = draw_layers(doc.layer_tree(), palette);
    let groups = by_layer(doc, &layers);
    let mut tol = if tolerance.is_finite() && tolerance > 0.0 {
        tolerance
    } else {
        1.0
    };
    for _ in 0..BUDGET_ATTEMPTS {
        if let Some(part) = curves(&layers, &groups, palette, origin, tol, budget) {
            return part;
        }
        tol *= 4.0;
    }
    // Each curve keeps its fewest chords (the core's minimum per turn) past the last try.
    curves(&layers, &groups, palette, origin, tol, usize::MAX).unwrap_or_default()
}

fn curves(
    layers: &[DrawLayer<'_>],
    groups: &[Vec<&Entity>],
    palette: &Palette,
    origin: Vec2,
    tol: f64,
    budget: usize,
) -> Option<ScenePart> {
    let mut b = Builder::new(origin);
    for (layer, entities) in layers.iter().zip(groups) {
        let start = b.start();
        for entity in entities {
            let color = entity_color(entity, layer, palette);
            match entity {
                Entity::Polyline(p) if polygon_curved(p) => {
                    b.path(
                        &bulge_path(&points(&p.pts), p.bulges.as_deref(), false, tol),
                        false,
                        color,
                    );
                    // Every part, an arc anywhere sending them all here (docs/adr/0174).
                    for q in p.parts.iter().flatten() {
                        b.path(
                            &bulge_path(&points(&q.pts), q.bulges.as_deref(), false, tol),
                            false,
                            color,
                        );
                    }
                }
                Entity::Polygon(p) if polygon_curved(p) => {
                    let mut rings =
                        vec![bulge_path(&points(&p.pts), p.bulges.as_deref(), true, tol)];
                    rings.extend(
                        p.holes
                            .iter()
                            .flatten()
                            .map(|h| bulge_path(&points(&h.pts), h.bulges.as_deref(), true, tol)),
                    );
                    b.polygon(&rings, color, layer.fill);
                    for rings in other_parts(p, tol) {
                        b.polygon(&rings, color, layer.fill);
                    }
                }
                Entity::Circle(c) if valid_radius(c.r) => {
                    b.path(&circle_ring(v(&c.c), c.r, tol), true, color);
                }
                Entity::Arc(a) if valid_radius(a.r) => {
                    b.path(
                        &arc_points(v(&a.c), a.r, a.a0, sweep(a.a0, a.a1), tol),
                        false,
                        color,
                    );
                }
                Entity::Ellipse(e) => {
                    let (pts, closed) =
                        ellipse_points(v(&e.c), v(&e.major), e.ratio, e.t0, e.t1, tol);
                    b.path(&pts, closed, color);
                }
                Entity::Spline(s) => {
                    b.path(
                        &catmull_rom(&points(&s.pts), s.closed, tol),
                        s.closed,
                        color,
                    );
                }
                Entity::Nurbs(n) => {
                    let (pts, closed) = nurbs_points(n, tol);
                    b.path(&pts, closed, color);
                }
                _ => {}
            }
            if b.segments.len() + b.fills.len() / 3 > budget {
                return None;
            }
        }
        b.finish(start);
    }
    Some(b.into_part(tol, BTreeMap::new()))
}

/// How a highlight draws its objects: the web's overrides for the selection
/// and the hovered object (`uploadHighlight` in ViewportController:
/// `overrideColor`, `overrideFill`, `pointStyle`). Every stroke and mark in
/// one colour; closed areas and hatches outlined and, with `fill`, filled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Highlight {
    pub color: Rgba8,
    /// The fill of closed areas and hatches; none draws outlines only.
    pub fill: Option<Rgba8>,
    /// Point marks' diameter in logical pixels, and their shape (`marker_shape`).
    pub mark_size: f32,
    pub mark_shape: u32,
}

/// Objects drawn over the scene as a highlight (docs/adr/0029): the
/// selection, or the hovered object. Straight and curved geometry in one
/// part, curves tessellated within `tolerance` world units as the curves
/// part is. Its one layer comes after `below` empty ones, so every pass
/// draws it after the scene's layers (the scene has `below`). A dimension is
/// highlighted by its layout's lines, a construction line inside `clip`
/// (the construction part's box); text is the host's.
///
/// In a deep view (`deep`, plan/render.md RM-24) every segment and fill ring
/// is split where it crosses the view's box and its curves are round in it
/// (`geom::deep`): the pieces in the view have their ends near it, so they lie
/// where the deep view's scene draws its objects however deep the view.
pub fn build_highlight<'a>(
    objects: impl IntoIterator<Item = &'a Entity>,
    style: &Highlight,
    origin: Vec2,
    tolerance: f64,
    below: usize,
    clip: &Bounds,
    deep: Option<&Deep>,
) -> ScenePart {
    let tol = highlight_tolerance(tolerance);
    let mut b = Builder::new(origin).deep(deep);
    for _ in 0..below {
        let start = b.start();
        b.finish(start);
    }
    let start = b.start();
    for entity in objects {
        highlight_one(&mut b, entity, style, tol, clip, deep);
    }
    b.finish(start);
    b.into_part(tol, BTreeMap::new())
}

/// [`build_highlight`] for many objects (a large selection): built in runs
/// on up to `threads` cores side by side, then joined in their order, so
/// the part is the one [`build_highlight`] makes of the same list.
#[allow(clippy::too_many_arguments)]
pub fn build_highlight_parallel(
    objects: &[&Entity],
    style: &Highlight,
    origin: Vec2,
    tolerance: f64,
    below: usize,
    clip: &Bounds,
    deep: Option<&Deep>,
    threads: usize,
) -> ScenePart {
    let threads = threads.clamp(1, objects.len().max(1));
    if threads == 1 {
        return build_highlight(
            objects.iter().copied(),
            style,
            origin,
            tolerance,
            below,
            clip,
            deep,
        );
    }
    let tol = highlight_tolerance(tolerance);
    let run = objects.len().div_ceil(threads);
    let runs: Vec<Builder> = std::thread::scope(|s| {
        let handles: Vec<_> = objects
            .chunks(run)
            .map(|list| {
                s.spawn(move || {
                    let mut b = Builder::new(origin).deep(deep);
                    for entity in list {
                        highlight_one(&mut b, entity, style, tol, clip, deep);
                    }
                    b
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });
    let mut b = Builder::new(origin);
    for _ in 0..below {
        let start = b.start();
        b.finish(start);
    }
    let start = b.start();
    for part in runs {
        b.fills.extend(part.fills);
        b.segments.extend(part.segments);
        b.markers.extend(part.markers);
    }
    b.finish(start);
    b.into_part(tol, BTreeMap::new())
}

/// An ellipse's points in a deep view (`geom::deep::ellipse_in_box`), and
/// whether it is whole: then a ring, its first point not repeated
/// (`ellipse_points`' form).
fn deep_ellipse(e: &kentos_contracts::EllipseEntity, d: &Deep) -> (Vec<Vec2>, bool) {
    let major = v(&e.major);
    let minor = Vec2::new(-major.y * e.ratio, major.x * e.ratio);
    let whole = e.t0 == e.t1;
    let span = if whole { TAU } else { sweep(e.t0, e.t1) };
    let mut pts = ellipse_in_box(v(&e.c), major, minor, e.t0, span, &d.bounds, d.tolerance);
    if whole {
        pts.pop();
    }
    (pts, whole)
}

/// The chord tolerance a highlight's curves take: the curves part's, else a metre.
fn highlight_tolerance(tolerance: f64) -> f64 {
    if tolerance.is_finite() && tolerance > 0.0 {
        tolerance
    } else {
        1.0
    }
}

/// One object's highlight in `b`: its curves within `tol`, or in a deep view
/// round in its box (`geom::deep`).
fn highlight_one(
    b: &mut Builder,
    entity: &Entity,
    style: &Highlight,
    tol: f64,
    clip: &Bounds,
    deep: Option<&Deep>,
) {
    let color = style.color;
    let bent = |pts: &[Vec2], bulges: Option<&[f64]>, closed: bool| match deep {
        Some(d) => bulge_path_in_box(pts, bulges, closed, &d.bounds, d.tolerance),
        None => bulge_path(pts, bulges, closed, tol),
    };
    match entity {
        Entity::Point(p) => {
            b.marker(v(&p.p), color, style.mark_size, style.mark_shape);
            // Every point of a multi-point object (docs/adr/0174).
            for q in p.parts.iter().flatten() {
                b.marker(v(&q.p), color, style.mark_size, style.mark_shape);
            }
        }
        Entity::Line(l) => b.segment(v(&l.a), v(&l.b), color),
        Entity::Polyline(p) => {
            b.path(
                &bent(&points(&p.pts), p.bulges.as_deref(), false),
                false,
                color,
            );
            // Every part of a multi-part polyline (docs/adr/0174).
            for q in p.parts.iter().flatten() {
                b.path(
                    &bent(&points(&q.pts), q.bulges.as_deref(), false),
                    false,
                    color,
                );
            }
        }
        Entity::Polygon(p) => {
            let mut rings = vec![bent(&points(&p.pts), p.bulges.as_deref(), true)];
            rings.extend(
                p.holes
                    .iter()
                    .flatten()
                    .map(|h| bent(&points(&h.pts), h.bulges.as_deref(), true)),
            );
            b.polygon(&rings, color, style.fill);
            for q in p.parts.iter().flatten() {
                let mut rings = vec![bent(&points(&q.pts), q.bulges.as_deref(), true)];
                rings.extend(
                    q.holes
                        .iter()
                        .flatten()
                        .map(|h| bent(&points(&h.pts), h.bulges.as_deref(), true)),
                );
                b.polygon(&rings, color, style.fill);
            }
        }
        Entity::Hatch(h) => {
            let mut rings = vec![points(&h.ring)];
            rings.extend(h.holes.iter().flatten().map(|r| points(r)));
            b.polygon(&rings, color, style.fill);
        }
        Entity::Circle(c) if valid_radius(c.r) => {
            let ring = match deep {
                Some(d) => {
                    let mut ring = arc_in_box(v(&c.c), c.r, 0.0, TAU, &d.bounds, d.tolerance);
                    ring.pop();
                    ring
                }
                None => circle_ring(v(&c.c), c.r, tol),
            };
            b.path(&ring, true, color);
        }
        Entity::Arc(a) if valid_radius(a.r) => {
            let (c, sweep) = (v(&a.c), sweep(a.a0, a.a1));
            let pts = match deep {
                Some(d) => arc_in_box(c, a.r, a.a0, sweep, &d.bounds, d.tolerance),
                None => arc_points(c, a.r, a.a0, sweep, tol),
            };
            b.path(&pts, false, color);
        }
        Entity::Ellipse(e) => {
            let (pts, closed) = match deep {
                Some(d) => deep_ellipse(e, d),
                None => ellipse_points(v(&e.c), v(&e.major), e.ratio, e.t0, e.t1, tol),
            };
            b.path(&pts, closed, color);
        }
        Entity::Spline(s) => {
            b.path(
                &catmull_rom(&points(&s.pts), s.closed, tol),
                s.closed,
                color,
            );
        }
        Entity::Nurbs(n) => {
            let (pts, closed) = nurbs_points(n, tol);
            b.path(&pts, closed, color);
        }
        Entity::Dimension(_) => {
            dimension_lines(b, entity, color, style.fill);
        }
        Entity::Leader(_) => leader_parts(b, entity, color),
        Entity::Table(_) => table_lines(b, entity, color),
        Entity::Xline(_) | Entity::Ray(_) => construction_line(b, entity, clip, color),
        _ => {}
    }
}

/// The box around every object, as zoom to extents takes it on the web: the
/// union of each object's box from the geometry core (`entity_bounds_in`, the
/// store's `extent`), hidden layers included, text measured in the project's
/// typeface. `None` for a drawing without a measurable object.
pub fn extents<D: Drawing + ?Sized>(doc: &D) -> Option<Bounds> {
    extents_of(doc, doc.objects())
}

/// The box around some of the drawing's objects (the ones an import added),
/// measured as [`extents`] measures them.
pub fn extents_of<'a, D: Drawing + ?Sized>(
    doc: &D,
    objects: impl IntoIterator<Item = &'a Entity>,
) -> Option<Bounds> {
    let font = Font::from_id(font_id(doc.drawing_font()));
    let mut out: Option<Bounds> = None;
    for entity in objects {
        let b = entity_bounds_in(&shape(entity), font);
        let usable = [b.min_x, b.min_y, b.max_x, b.max_y]
            .iter()
            .all(|c| c.is_finite())
            && b.min_x <= b.max_x
            && b.min_y <= b.max_y;
        if !usable {
            continue;
        }
        out = Some(match out {
            None => b,
            Some(o) => Bounds {
                min_x: o.min_x.min(b.min_x),
                min_y: o.min_y.min(b.min_y),
                max_x: o.max_x.max(b.max_x),
                max_y: o.max_y.max(b.max_y),
            },
        });
    }
    out
}

/// Curve level of detail, a first step towards REN-10. Curves are
/// tessellated for a zoom band: a band is the chord tolerance in world units
/// rounded down to a power of two. They are built one band finer than the
/// view needs, so zooming in by up to 4× keeps every chord within the
/// on-screen tolerance; past that, or after zooming out by more than 8×, they
/// are built again. Never per frame.
pub mod lod {
    /// The band a view at `scale` logical pixels per unit needs for chords within `tolerance_px`.
    pub fn band(scale: f64, tolerance_px: f64) -> i32 {
        let t = tolerance_px / scale;
        if t.is_finite() && t > 0.0 {
            t.log2().floor().clamp(-80.0, 80.0) as i32
        } else {
            0
        }
    }

    /// The band to build curves in for a view at `scale`: one finer than it needs.
    pub fn build_band(scale: f64, tolerance_px: f64) -> i32 {
        band(scale, tolerance_px) - 1
    }

    /// The world tolerance of a band.
    pub fn tolerance(band: i32) -> f64 {
        2f64.powi(band)
    }

    /// Whether curves built in band `built` must be built again for a view needing band `now`.
    pub fn stale(built: i32, now: i32) -> bool {
        now < built || now > built + 4
    }
}

/// A leaf layer that draws, and what its style gives its objects.
struct DrawLayer<'a> {
    node: &'a LayerNode,
    color: Rgba8,
    fill: Option<Rgba8>,
    mark_size: f32,
    mark_shape: u32,
}

/// The layers that draw, bottom first: leaves visible with every ancestor, in
/// tree order reversed (the web's `leaves()` filtered by `isVisible`,
/// reversed: the top of the list is drawn last).
fn draw_layers<'a>(nodes: &'a [LayerNode], palette: &Palette) -> Vec<DrawLayer<'a>> {
    fn walk<'a>(nodes: &'a [LayerNode], visible: bool, out: &mut Vec<&'a LayerNode>) {
        for node in nodes {
            match node.kind {
                LayerNodeType::Layer => {
                    if visible && node.visible {
                        out.push(node);
                    }
                }
                LayerNodeType::Group => walk(&node.children, visible && node.visible, out),
            }
        }
    }
    let mut leaves = Vec::new();
    walk(nodes, true, &mut leaves);
    leaves.reverse();
    leaves
        .into_iter()
        .map(|node| {
            let style = &node.style;
            let point = style.point.as_ref();
            DrawLayer {
                node,
                color: palette.resolve(&style.color).unwrap_or(palette.fg),
                fill: style.fill.as_deref().and_then(|f| palette.resolve(f)),
                mark_size: match point {
                    Some(p) => {
                        if p.size.is_finite() && p.size > 0.0 {
                            p.size.clamp(1.0, 256.0) as f32
                        } else {
                            DEFAULT_MARK_SIZE
                        }
                    }
                    None => DOT_MARK_SIZE,
                },
                mark_shape: match point.map(|p| p.symbol) {
                    Some(PointSymbol::Cross) => marker_shape::CROSS,
                    Some(PointSymbol::Triangle) => marker_shape::TRIANGLE,
                    Some(PointSymbol::Ring) => marker_shape::RING,
                    None => marker_shape::DOT,
                },
            }
        })
        .collect()
}

/// The objects of each drawn layer, in document order; objects of hidden or unknown layers are left out.
fn by_layer<'a, D: Drawing + ?Sized>(doc: &'a D, layers: &[DrawLayer<'_>]) -> Vec<Vec<&'a Entity>> {
    let index: HashMap<&str, usize> = layers
        .iter()
        .enumerate()
        .map(|(i, l)| (l.node.id.as_str(), i))
        .collect();
    let mut out = vec![Vec::new(); layers.len()];
    for entity in doc.objects() {
        if let Some(group) = index
            .get(entity.base().layer_id.as_str())
            .and_then(|&i| out.get_mut(i))
        {
            group.push(entity);
        }
    }
    out
}

/// The object's own colour, else its layer's (“katmana göre”).
fn entity_color(entity: &Entity, layer: &DrawLayer<'_>, palette: &Palette) -> Rgba8 {
    entity
        .base()
        .color
        .as_deref()
        .and_then(|c| palette.resolve(c))
        .unwrap_or(layer.color)
}

/// Whether a path has an arc edge anywhere: its own, a hole, another part's (docs/adr/0143, 0174).
fn polygon_curved(p: &PathEntity) -> bool {
    let curved = |bulges: &Option<Vec<f64>>, holes: &Option<Vec<RingGeometry>>| {
        has_bulges(bulges.as_deref())
            || holes
                .iter()
                .flatten()
                .any(|h| has_bulges(h.bulges.as_deref()))
    };
    curved(&p.bulges, &p.holes)
        || p.parts
            .iter()
            .flatten()
            .any(|q| curved(&q.bulges, &q.holes))
}

fn valid_radius(r: f64) -> bool {
    r.is_finite() && r > 0.0
}

fn v(p: &kentos_contracts::Vec2) -> Vec2 {
    Vec2::new(p.x, p.y)
}

fn points(pts: &[kentos_contracts::Vec2]) -> Vec<Vec2> {
    pts.iter().map(v).collect()
}

fn finite(p: Vec2) -> bool {
    p.x.is_finite() && p.y.is_finite()
}

/// The join code of two pieces of one straight segment (`layout::join_code` of no turn): each draws its side of
/// their joint, which is square to the line.
const STRAIGHT_ON: u32 = 1024;

/// Appends a part's arrays, layer by layer.
struct Builder {
    origin: Vec2,
    /// A deep view's box (plan/render.md RM-24): segments and fill rings are split where they cross its edge.
    deep: Option<Bounds>,
    fills: Vec<FillVertex>,
    segments: Vec<SegmentInstance>,
    markers: Vec<MarkerInstance>,
    layers: Vec<LayerRanges>,
    // Scratch for triangulation.
    ring_pts: Vec<Vec2>,
    ring_ranges: Vec<Range<usize>>,
    indices: Vec<u32>,
}

impl Builder {
    fn new(origin: Vec2) -> Self {
        Self {
            origin,
            deep: None,
            fills: Vec::new(),
            segments: Vec::new(),
            markers: Vec::new(),
            layers: Vec::new(),
            ring_pts: Vec::new(),
            ring_ranges: Vec::new(),
            indices: Vec::new(),
        }
    }

    fn start(&self) -> [u32; 3] {
        [
            self.fills.len() as u32,
            self.segments.len() as u32,
            self.markers.len() as u32,
        ]
    }

    fn finish(&mut self, [fills, segments, markers]: [u32; 3]) {
        self.layers.push(LayerRanges {
            fills: fills..self.fills.len() as u32,
            segments: segments..self.segments.len() as u32,
            markers: markers..self.markers.len() as u32,
        });
    }

    /// Splits what it builds at a deep view's box (`geom::deep::split_at_box`).
    fn deep(mut self, deep: Option<&Deep>) -> Self {
        self.deep = deep.map(|d| d.bounds);
        self
    }

    fn into_part(self, tolerance: f64, not_drawn: BTreeMap<&'static str, usize>) -> ScenePart {
        ScenePart {
            id: NEXT_PART.fetch_add(1, Ordering::Relaxed),
            origin: self.origin,
            fills: self.fills,
            segments: self.segments,
            markers: self.markers,
            layers: self.layers,
            tolerance,
            not_drawn,
        }
    }

    /// A straight segment, its ends round, split where it crosses a deep view's box: the piece in it has its ends near
    /// the view (`geom::deep`).
    fn segment(&mut self, a: Vec2, b: Vec2, color: Rgba8) {
        self.joined(a, b, color, [0, 0]);
    }

    /// [`Builder::segment`] whose start and end meet the path's segments before and after it at these join codes
    /// (`layout::join_code`; 0 a round end). The pieces it is split and cut into meet straight on (docs/adr/9242):
    /// each draws its side of their joint, so a seen-through line is not drawn twice where they meet.
    fn joined(&mut self, a: Vec2, b: Vec2, color: Rgba8, [start, end]: [u32; 2]) {
        if !(finite(a) && finite(b)) || a == b {
            return;
        }
        match self.deep.and_then(|d| split_at_box(&[a, b], false, &d)) {
            Some(points) => {
                let last = points.len().saturating_sub(2);
                for (k, w) in points.windows(2).enumerate() {
                    let codes = [
                        if k == 0 { start } else { STRAIGHT_ON },
                        if k == last { end } else { STRAIGHT_ON },
                    ];
                    self.cut(w[0], w[1], color, codes);
                }
            }
            None => self.cut(a, b, color, [start, end]),
        }
    }

    /// A straight segment, cut into pieces no longer than `MAX_SEGMENT_LENGTH` that meet straight on.
    fn cut(&mut self, a: Vec2, b: Vec2, color: Rgba8, [start, end]: [u32; 2]) {
        if a == b {
            return;
        }
        let length = (b.x - a.x).hypot(b.y - a.y);
        let pieces = if length > MAX_SEGMENT_LENGTH {
            ((length / MAX_SEGMENT_LENGTH).ceil() as usize).clamp(1, MAX_SEGMENT_PIECES)
        } else {
            1
        };
        let mut from = a;
        for i in 1..=pieces {
            let to = if i == pieces {
                b
            } else {
                let t = i as f64 / pieces as f64;
                Vec2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
            };
            let codes = joins(
                if i == 1 { start } else { STRAIGHT_ON },
                if i == pieces { end } else { STRAIGHT_ON },
            );
            self.piece(from, to, color, codes);
            from = to;
        }
    }

    fn piece(&mut self, a: Vec2, b: Vec2, color: Rgba8, joins: u32) {
        let (a_hi, a_lo) = split_offset(a, self.origin);
        let (b_hi, b_lo) = split_offset(b, self.origin);
        let parts = [a_hi, a_lo, b_hi, b_lo];
        if parts.iter().flatten().all(|c| c.is_finite()) {
            self.segments.push(SegmentInstance {
                a_hi,
                a_lo,
                b_hi,
                b_lo,
                color: color.0,
                joins,
            });
        }
    }

    /// A dot: a segment of no length, round, as wide as the lines (a hatch pattern's dots).
    fn dot(&mut self, p: Vec2, color: Rgba8) {
        if finite(p) {
            self.piece(p, p, color, 0);
        }
    }

    /// A path through `pts`; `closed` joins the last point back to the first. Where one segment ends where the next
    /// begins they meet at a join (docs/adr/9242), drawn once; a path whose last point is its first meets there too.
    fn path(&mut self, pts: &[Vec2], closed: bool, color: Rgba8) {
        let mut drawn: Vec<(Vec2, Vec2)> = pts.windows(2).map(|w| (w[0], w[1])).collect();
        if closed
            && pts.len() > 2
            && let (Some(&last), Some(&first)) = (pts.last(), pts.first())
        {
            drawn.push((last, first));
        }
        // The segments `segment` draws: finite, of some length.
        drawn.retain(|&(a, b)| finite(a) && finite(b) && a != b);
        let n = drawn.len();
        let way = |(a, b): (Vec2, Vec2)| [b.x - a.x, b.y - a.y];
        for k in 0..n {
            let (a, b) = drawn[k];
            let before = match k {
                0 if n > 1 => Some(drawn[n - 1]),
                0 => None,
                _ => Some(drawn[k - 1]),
            };
            let after = if k + 1 < n {
                Some(drawn[k + 1])
            } else if n > 1 {
                Some(drawn[0])
            } else {
                None
            };
            let start = before
                .filter(|s| s.1 == a)
                .map_or(0, |s| join_code(way(s), way((a, b))));
            let end = after
                .filter(|s| s.0 == b)
                .map_or(0, |s| join_code(way((a, b)), way(s)));
            self.joined(a, b, color, [start, end]);
        }
    }

    /// A polygon: its rings (outer first) as outlines, and filled when the layer has a fill.
    fn polygon(&mut self, rings: &[Vec<Vec2>], color: Rgba8, fill: Option<Rgba8>) {
        for ring in rings {
            self.path(ring, true, color);
        }
        if let Some(fill) = fill {
            self.fill(rings, fill);
        }
    }

    /// Triangles over the outer ring minus the holes (the geometry core's ear clipping).
    fn fill(&mut self, rings: &[Vec<Vec2>], color: Rgba8) {
        self.ring_pts.clear();
        self.ring_ranges.clear();
        self.indices.clear();
        for (i, ring) in rings.iter().enumerate() {
            let usable = ring.len() >= 3 && ring.iter().all(|p| finite(*p));
            if !usable {
                if i == 0 {
                    return;
                }
                continue;
            }
            let start = self.ring_pts.len();
            // In a deep view the ring's edges are split at its box, as its outline's are.
            match self.deep.and_then(|d| split_at_box(ring, true, &d)) {
                Some(split) => self.ring_pts.extend_from_slice(&split),
                None => self.ring_pts.extend_from_slice(ring),
            }
            self.ring_ranges.push(start..self.ring_pts.len());
        }
        triangulate_into(&self.ring_pts, &self.ring_ranges, &mut self.indices);
        let whole = self.indices.len() - self.indices.len() % 3;
        for &i in &self.indices[..whole] {
            if let Some(&p) = self.ring_pts.get(i as usize) {
                let (hi, lo) = split_offset(p, self.origin);
                self.fills.push(FillVertex {
                    hi,
                    lo,
                    color: color.0,
                });
            }
        }
    }

    fn marker(&mut self, p: Vec2, color: Rgba8, size: f32, shape: u32) {
        if !finite(p) {
            return;
        }
        let (hi, lo) = split_offset(p, self.origin);
        self.markers.push(MarkerInstance {
            hi,
            lo,
            color: color.0,
            size,
            shape,
        });
    }

    /// A hatch as the web draws it: a solid one filled at 45 %, lines and
    /// crosses as the geometry core's clipped hatch lines.
    fn hatch(&mut self, h: &HatchEntity, color: Rgba8) {
        let ring = points(&h.ring);
        let holes: Vec<Vec<Vec2>> = h.holes.iter().flatten().map(|r| points(r)).collect();
        // Its background under the pattern (docs/adr/9382).
        if let Some(bg) = h
            .base
            .look
            .background
            .as_deref()
            .and_then(background_colour)
        {
            let mut rings = Vec::with_capacity(holes.len() + 1);
            rings.push(ring.clone());
            rings.extend(holes.iter().cloned());
            self.fill(&rings, bg);
        }
        match h.pattern.kind {
            HatchPatternType::Solid => {
                let mut rings = Vec::with_capacity(holes.len() + 1);
                rings.push(ring);
                rings.extend(holes);
                self.fill(&rings, color.with_alpha(SOLID_HATCH_ALPHA));
            }
            // The styled drawing draws a gradient; here its first colour (docs/adr/0186 §3).
            HatchPatternType::Gradient => {
                let mut rings = Vec::with_capacity(holes.len() + 1);
                rings.push(ring);
                rings.extend(holes);
                self.fill(&rings, color);
            }
            // A pattern's lines and dashes, its dots as the shortest of lines.
            HatchPatternType::Pattern => {
                let cut = pattern_pieces(&ring, &holes, &core_pattern(&h.pattern), PATTERN_PIECES);
                for [p, q] in cut.segments {
                    self.segment(p, q, color);
                }
                for p in cut.dots {
                    self.dot(p, color);
                }
            }
            HatchPatternType::Lines | HatchPatternType::Cross => {
                let angles = [h.pattern.angle, h.pattern.angle + 90.0];
                let count = if h.pattern.kind == HatchPatternType::Cross {
                    2
                } else {
                    1
                };
                for &angle in &angles[..count] {
                    for [p, q] in hatch_lines(&ring, angle, h.pattern.spacing, &holes).segments {
                        self.segment(p, q, color);
                    }
                }
            }
        }
    }
}

/// A hatch's background, `#RRGGBB`, opaque.
fn background_colour(text: &str) -> Option<Rgba8> {
    let hex = text.strip_prefix('#').filter(|h| h.len() == 6)?;
    let v = u32::from_str_radix(hex, 16).ok()?;
    Some(Rgba8([(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]))
}

/// The most lines and dots a pattern's hatch draws here.
const PATTERN_PIECES: usize = 200_000;

/// A hatch's pattern as the core holds it, its families too (docs/adr/0186);
/// a gradient is drawn here as its first colour.
fn core_pattern(p: &kentos_contracts::HatchPattern) -> HatchPattern {
    use kentos_geometry_core::geom::hatch_pattern::PatternLine;
    let kind = match p.kind {
        HatchPatternType::Solid => "solid",
        HatchPatternType::Lines => "lines",
        HatchPatternType::Cross => "cross",
        HatchPatternType::Pattern => "pattern",
        HatchPatternType::Gradient => "gradient",
    };
    HatchPattern {
        name: p.name.clone(),
        scale: p.scale,
        lines: p.lines.as_ref().map(|ls| {
            ls.iter()
                .map(|l| PatternLine {
                    angle: l.angle,
                    origin: l.origin,
                    offset: l.offset,
                    dashes: (!l.dashes.is_empty()).then(|| l.dashes.clone()),
                })
                .collect()
        }),
        ..HatchPattern::user(kind, p.angle, p.spacing)
    }
}

/// The core's id of the drawing's typeface (none: Barlow); a folder family's name (docs/adr/9313).
fn font_id(font: Option<DrawingFont>) -> &'static str {
    DrawingFont::id_of(font)
}

fn ring(r: &RingGeometry) -> Ring {
    Ring {
        pts: Coords::read_or_plane(points(&r.pts), r.zs.as_deref()),
        bulges: r.bulges.clone(),
    }
}

/// A multi-part area's parts past its first, each its ring and holes with
/// their arcs tessellated (docs/adr/0143); none for a one-part area.
fn other_parts(p: &PathEntity, tol: f64) -> Vec<Vec<Vec<Vec2>>> {
    p.parts
        .iter()
        .flatten()
        .map(|q| {
            let mut rings = vec![bulge_path(&points(&q.pts), q.bulges.as_deref(), true, tol)];
            rings.extend(
                q.holes
                    .iter()
                    .flatten()
                    .map(|h| bulge_path(&points(&h.pts), h.bulges.as_deref(), true, tol)),
            );
            rings
        })
        .collect()
}

/// A text's face as the core takes it (docs/adr/0183 §2): the scene draws no
/// text, but its box (extents) is measured in its own typeface and slant.
fn text_face(f: &kentos_contracts::TextFace) -> kentos_geometry_core::text::face::Face {
    kentos_geometry_core::text::face::Face {
        style: f.text_style.clone(),
        font: f.font.map(|d| Font::from_id(d.id())),
        bold: f.bold,
        italic: f.italic,
        oblique: f.oblique,
    }
}

/// A dimension's look as the core lays it out (docs/adr/0183 §3): its
/// arrowheads, sizes and value's place; the value's writing is the host's.
fn dimension_look(
    l: &kentos_contracts::DimensionLook,
) -> kentos_geometry_core::geom::dimension::Look {
    use kentos_geometry_core::geom::dimension::{Arrow, Look, LookLines};
    Look {
        arrow: l.arrow.and_then(|a| Arrow::from_name(a.name())),
        arrow_size: l.arrow_size,
        ext_offset: l.ext_offset,
        ext_beyond: l.ext_beyond,
        text_gap: l.text_gap,
        centre: l.text_place.is_some(),
        font: l.font.map(|d| Font::from_id(d.id())),
        lines: LookLines {
            dim_line_color: l.dim_line_color.clone(),
            dim_line_weight: l.dim_line_weight,
            dim_line_type: l.dim_line_type.map(|t| t.name().to_owned()),
            ext_color: l.ext_color.clone(),
            ext_weight: l.ext_weight,
            ext_line_type: l.ext_line_type.map(|t| t.name().to_owned()),
            text_color: l.text_color.clone(),
        }
        .boxed(),
        ..Look::default()
    }
}

/// A multi-line text's runs as the core takes them (docs/adr/0182); none for none.
fn text_runs(
    runs: &[kentos_contracts::TextRun],
) -> Option<Vec<kentos_geometry_core::text::paragraph::Run>> {
    use kentos_geometry_core::text::paragraph::{Run, Script};
    (!runs.is_empty()).then(|| {
        runs.iter()
            .map(|r| Run {
                start: r.start,
                end: r.end,
                bold: r.bold,
                italic: r.italic,
                underline: r.underline,
                script: r.script.map(|s| match s {
                    kentos_contracts::TextScript::Super => Script::Super,
                    kentos_contracts::TextScript::Sub => Script::Sub,
                    kentos_contracts::TextScript::Stack => Script::Stack,
                }),
                color: r.color.clone(),
            })
            .collect()
    })
}

/// A multi-line text's indents, tabs and columns as the core takes them (docs/adr/0324 §1); none for none.
fn text_flow(
    l: Option<&kentos_contracts::ParagraphLayout>,
) -> Option<Box<kentos_geometry_core::text::paragraph::Flow>> {
    use kentos_geometry_core::text::paragraph::{Columns, Flow};
    l.map(|l| {
        Box::new(Flow {
            engine: l.engine.map(|e| match e {
                kentos_contracts::TextLayoutEngine::UnicodeV1 => {
                    kentos_geometry_core::text::paragraph::Engine::UnicodeV1
                }
            }),
            first: l.indent.unwrap_or(0.0),
            left: l.left_indent.unwrap_or(0.0),
            tabs: l.tabs.clone(),
            columns: l.columns.map(|c| Columns {
                count: c.count,
                gap: c.gap,
                height: c.height,
            }),
        })
    })
}

/// A NURBS curve's chords within `tol` (docs/adr/0259 §5); a closed one as a ring, its returning end left out.
fn nurbs_points(n: &kentos_contracts::NurbsEntity, tol: f64) -> (Vec<Vec2>, bool) {
    let ctrl = points(&n.ctrl);
    let c = kentos_geometry_core::geom::nurbs::Nurbs {
        degree: n.degree as usize,
        ctrl: &ctrl,
        knots: &n.knots,
        weights: n.weights.as_deref(),
    };
    if !c.valid() {
        return (Vec::new(), false);
    }
    let mut pts = c.tessellate(tol);
    if n.closed && pts.len() >= 4 {
        pts.pop();
        return (pts, true);
    }
    (pts, false)
}

/// An object's geometry as the geometry core takes it (its own `Shape`).
fn shape(entity: &Entity) -> Shape {
    match entity {
        Entity::Point(p) => Shape::Point {
            p: v(&p.p),
            z: p.z,
            // Every point of a multi-point object (docs/adr/0174).
            parts: p.parts.as_ref().map(|ps| {
                ps.iter()
                    .map(|q| PointPart { p: v(&q.p), z: q.z })
                    .collect()
            }),
        },
        Entity::Line(l) => Shape::Line {
            a: v(&l.a),
            b: v(&l.b),
            za: l.za,
            zb: l.zb,
        },
        Entity::Polyline(p) => Shape::Polyline {
            pts: Coords::read_or_plane(points(&p.pts), p.zs.as_deref()),
            bulges: p.bulges.clone(),
            holes: p.holes.as_ref().map(|hs| hs.iter().map(ring).collect()),
            // Every part of a multi-part polyline (docs/adr/0174).
            parts: p.parts.as_ref().map(|ps| {
                ps.iter()
                    .map(|q| Part {
                        pts: Coords::read_or_plane(points(&q.pts), q.zs.as_deref()),
                        bulges: q.bulges.clone(),
                        holes: None,
                    })
                    .collect()
            }),
            closed: false,
            widths: None,
        },
        Entity::Polygon(p) => Shape::Polygon {
            pts: Coords::read_or_plane(points(&p.pts), p.zs.as_deref()),
            bulges: p.bulges.clone(),
            holes: p.holes.as_ref().map(|hs| hs.iter().map(ring).collect()),
            // Every part of a multi-part area (docs/adr/0143).
            parts: p.parts.as_ref().map(|ps| {
                ps.iter()
                    .map(|q| Part {
                        pts: Coords::read_or_plane(points(&q.pts), q.zs.as_deref()),
                        bulges: q.bulges.clone(),
                        holes: q.holes.as_ref().map(|hs| hs.iter().map(ring).collect()),
                    })
                    .collect()
            }),
        },
        Entity::Circle(c) => Shape::Circle {
            c: v(&c.c),
            r: c.r,
            z: c.z,
        },
        // Its lines are what the scene draws (docs/adr/0184 §2); its words are labels.
        // A picture (docs/adr/0192): its frame, its source, clip and opacity.
        Entity::Image(i) => Shape::Image {
            p: v(&i.image.p),
            width: i.image.width,
            height: i.image.height,
            rotation: i.image.rotation,
            mirror: i.image.mirror.then_some(true),
            asset: i.image.asset.clone(),
            file: i.image.file.clone(),
            clip: i.image.clip.as_deref().map(points),
            opacity: i.image.opacity,
            z: i.image.z,
        },
        // A raster of an older file (docs/adr/0204): its frame is drawn, its pixels are not.
        Entity::Raster(r) => {
            Shape::Raster {
                affine: r.raster.affine,
                width: f64::from(r.raster.width),
                height: f64::from(r.raster.height),
                bands: f64::from(r.raster.bands),
                sample: r.raster.sample.name().to_owned(),
                asset: r.raster.asset.clone(),
                file: r.raster.file.clone(),
                url: r.raster.url.clone(),
                srid: f64::from(r.raster.srid),
                style: Box::new(
                    kentos_geometry_core::api::json::Json::parse(&r.raster.style.to_json_text())
                        .unwrap_or(kentos_geometry_core::api::json::Json::Null),
                ),
                opacity: r.raster.opacity,
                dataset: r
                    .raster
                    .dataset
                    .as_ref()
                    .and_then(|d| {
                        kentos_geometry_core::api::json::Json::parse(&d.to_json_text()).ok()
                    })
                    .map(Box::new),
                // A GeoPackage tile table it shows (docs/adr/0627 §3): its table, zoom and window's first pixel.
                tiles: r
                    .raster
                    .tiles
                    .as_ref()
                    .map(|t| {
                        use kentos_geometry_core::api::json::Json;
                        Json::Obj(vec![
                            ("table".to_owned(), Json::Str(t.table.clone())),
                            ("zoom".to_owned(), Json::Num(f64::from(t.zoom))),
                            ("x".to_owned(), Json::Num(t.x as f64)),
                            ("y".to_owned(), Json::Num(t.y as f64)),
                        ])
                    })
                    .map(Box::new),
            }
        }
        // A record is not drawn (docs/adr/0410).
        Entity::Record(_) => Shape::Record {},
        // A wall (docs/adr/0339): as the application turns one.
        Entity::Wall(_) => kentos_native_style::entity_shape(entity),
        // An opening (docs/adr/0341): its symbol, likewise.
        Entity::Opening(_) => kentos_native_style::entity_shape(entity),
        // A space (docs/adr/0342): its rings and label, likewise.
        Entity::Space(_) => kentos_native_style::entity_shape(entity),
        // A slab (docs/adr/0722): its rings and its edge, likewise.
        Entity::Slab(_) | Entity::Mass(_) => kentos_native_style::entity_shape(entity),
        Entity::Grid(_)
        | Entity::Column(_)
        | Entity::Stair(_)
        | Entity::Ramp(_)
        | Entity::Beam(_)
        | Entity::Roof(_)
        | Entity::Railing(_)
        | Entity::Tag(_)
        | Entity::ViewMark(_) => kentos_native_style::entity_shape(entity),
        // A point cloud of an older file (docs/adr/0207): its plan is drawn, its points are not.
        Entity::PointCloud(c) => Shape::PointCloud {
            bounds: c.cloud.bounds,
            count: c.cloud.count as f64,
            sources: kentos_geometry_core::api::json::Json::parse(
                &kentos_contracts::sources_json_text(&c.cloud.sources),
            )
            .unwrap_or(kentos_geometry_core::api::json::Json::Null),
            srid: f64::from(c.cloud.srid),
            style: kentos_geometry_core::api::json::Json::parse(&c.cloud.style.to_json_text())
                .unwrap_or(kentos_geometry_core::api::json::Json::Null),
            opacity: c.cloud.opacity,
        },
        Entity::Table(t) => Shape::Table {
            styles: None,
            p: v(&t.p),
            rotation: t.rotation,
            height: t.height,
            rows: t.rows.clone(),
            columns: t.columns.clone(),
            cells: t.cells.clone(),
            merges: (!t.merges.is_empty()).then(|| {
                t.merges
                    .iter()
                    .map(|m| kentos_geometry_core::entity::CellRange {
                        row: m.row as usize,
                        col: m.col as usize,
                        rows: m.rows as usize,
                        cols: m.cols as usize,
                    })
                    .collect()
            }),
            aligns: t
                .aligns
                .as_ref()
                .map(|a| a.iter().map(|x| x.name().to_owned()).collect()),
            header: t.header.then_some(true),
            grid: t.grid.map(|g| g.name().to_owned()),
            frame: t.frame,
            source: None,
            // Its parts (docs/adr/1030 §7): the lines are drawn part by part.
            breaks: t
                .breaks
                .map(|b| kentos_geometry_core::entity::TableBreaks {
                    height: b.height,
                    gap: Some(b.gap),
                    once: b.once.then_some(true),
                })
                .map(Box::new),
            face: Box::new(text_face(&t.face)),
            z: t.z,
        },
        Entity::Leader(l) => Shape::Leader {
            // Its content blocks are drawn as the inserts they are; only whether it has some counts here.
            blocks: (!l.blocks.is_empty()).then(|| vec![String::new(); l.blocks.len()]),
            arms: (!l.arms.is_empty()).then(|| {
                l.arms
                    .iter()
                    .map(|a| kentos_geometry_core::geom::leader::Arm {
                        pts: points(&a.pts),
                    })
                    .collect()
            }),
            pts: points(&l.pts),
            text: l.text.clone(),
            height: l.height,
            rotation: l.rotation,
            arrow: l.arrow.map(|a| a.name().to_owned()),
            arrow_size: l.arrow_size,
            mask: l.mask.then_some(true),
            z: l.z,
        },
        Entity::Arc(a) => Shape::Arc {
            c: v(&a.c),
            r: a.r,
            a0: a.a0,
            a1: a.a1,
            z: a.z,
        },
        Entity::Ellipse(e) => Shape::Ellipse {
            c: v(&e.c),
            major: v(&e.major),
            ratio: e.ratio,
            t0: e.t0,
            t1: e.t1,
            z: e.z,
        },
        Entity::Spline(s) => Shape::Spline {
            pts: Coords::read_or_plane(points(&s.pts), s.zs.as_deref()),
            closed: s.closed,
        },
        Entity::Nurbs(n) => Shape::Nurbs {
            degree: n.degree as usize,
            ctrl: Coords::read_or_plane(points(&n.ctrl), n.zs.as_deref()),
            knots: n.knots.clone(),
            weights: n.weights.clone(),
            closed: n.closed,
            periodic: n.periodic,
            fit: n
                .fit
                .as_deref()
                .map(|f| Coords::read_or_plane(points(f), n.fit_zs.as_deref())),
            fit_tolerance: n.fit_tolerance,
            tangents: n
                .tangents
                .map(|[a, b]| [a.as_ref().map(v), b.as_ref().map(v)]),
        },
        Entity::Xline(c) => Shape::Xline {
            p: v(&c.p),
            dir: v(&c.dir),
        },
        Entity::Ray(c) => Shape::Ray {
            p: v(&c.p),
            dir: v(&c.dir),
        },
        Entity::Text(t) => Shape::Text {
            flow: text_flow(t.paragraph.layout.as_deref()),
            p: v(&t.p),
            text: t.text.clone(),
            height: t.height,
            rotation: t.rotation,
            align: t
                .align
                .and_then(|a| kentos_geometry_core::text::TextAlign::from_name(a.name())),
            width_factor: t.width_factor,
            mask: t.mask.then_some(true),
            box_width: t.paragraph.box_width,
            line_spacing: t.paragraph.line_spacing,
            runs: text_runs(&t.paragraph.runs),
            face: text_face(&t.face),
            // Along a curve, in its frame (docs/adr/0196).
            path: t
                .path
                .as_ref()
                .map(|c| kentos_geometry_core::text::along::Curve {
                    pts: c.pts.iter().map(v).collect(),
                    bulges: c.bulges.clone(),
                }),
            z: t.z,
        },
        Entity::Dimension(d) => Shape::Dimension {
            a: v(&d.a),
            b: v(&d.b),
            offset: d.offset,
            height: d.height,
            text: d.text.clone(),
            style: d.style.map(|s| s.name().to_owned()),
            angle: d.angle,
            c: d.c.as_ref().map(v),
            mask: d.mask.then_some(true),
            za: d.za,
            zb: d.zb,
            look: Box::new(dimension_look(&d.look)),
        },
        Entity::Hatch(h) => Shape::Hatch {
            ring: points(&h.ring),
            holes: h
                .holes
                .as_ref()
                .map(|hs| hs.iter().map(|r| points(r)).collect()),
            pattern: Box::new(core_pattern(&h.pattern)),
            assoc: None,
            // The scene draws the ring the boundary drew (docs/adr/0328 §1).
            boundary: None,
            z: h.z,
        },
        // The scene draws no text: an attribute's value does not matter here.
        Entity::Insert(i) => Shape::Insert {
            // Its parameter values: the variant it draws (docs/adr/0318 §3).
            params: (!i.parameters.is_empty()).then(|| {
                use kentos_contracts::ParamValue as V;
                use kentos_geometry_core::entity::ParamValue as C;
                kentos_geometry_core::entity::Params(
                    i.parameters
                        .iter()
                        .map(|(k, x)| {
                            let value = match x {
                                V::Flag(b) => C::Flag(*b),
                                V::Number(n) => C::Number(*n),
                                V::Text(t) => C::Text(t.clone()),
                                V::Point(q) => C::Point(v(q)),
                            };
                            (k.clone(), value)
                        })
                        .collect(),
                )
            }),
            block: i.block.to_text(),
            p: v(&i.p),
            scale: i.scale,
            y_scale: i.y_scale,
            rotation: i.rotation,
            mirror: i.mirror.then_some(true),
            attrs: None,
            // Nor where it moved them: the texts are drawn above the scene.
            places: None,
            // Its clipping (docs/adr/0351 §1): what of it the scene draws.
            clip: i.clipping.as_ref().map(|c| {
                std::sync::Arc::new(kentos_geometry_core::entity::Clipping {
                    ring: c.boundary.iter().map(v).collect(),
                    inverted: c.inverted,
                    plot_frame: c.frame == kentos_contracts::ClipFrame::Plot,
                })
            }),
            z: i.z,
        },
    }
}
