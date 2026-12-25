//! A layer through the style engine in one call (formerly the TypeScript
//! `render/styledLayer.ts`, which now builds the program; docs/STYLE.md
//! §6): each object gets its own symbol, else its layer's symbols, else
//! the layer's simple look; the symbols are compiled and packed into
//! batches. A symbol missing from the library (or none for the object's
//! kind of geometry) falls back to the simple look, so an object never
//! silently disappears; an area without a fill symbol draws its edges with
//! the line symbol. Dimensions keep their hairlines. The geometry comes from the geometry store (curves
//! tessellated, rings oriented).

use std::collections::HashMap;

use kentos_geometry_core::Vec2;
use kentos_geometry_core::api::json::Json;
use kentos_geometry_core::entity::{Shape, is_closed_outline};
use kentos_geometry_core::geometry::Bounds;
use kentos_geometry_core::store::Store;
use kentos_geometry_core::store::draw::{
    FILL, FILLS, LINE, MARKER, MARKERS, MIXED, REVERSED, SOURCE, drawn,
};
use kentos_num::maximum;

use super::batch::{BatchSink, Batches};
use super::changed::{with_color, with_size};
use super::compile::{Env, Geom, compile_symbol};
use super::model::{self, Symbol, SymbolRef, SymbolSet, SymbolType, Symbols, Unit};
use super::prim::{FillPaint, PrimUnit, PrimitiveList, Sink, StrokeStyle};

/// A border look (its weight's bits, its colour) and its rings, each with whether it is closed.
type BorderLook = ((Option<u64>, Option<String>), Vec<(Vec<Vec2>, bool)>);

mod deep;
mod instances;

/// Symbol levels across classes: every fill before any line, every line before any marker.
const LEVEL_FILL: f64 = 0.0;
const LEVEL_LINE: f64 = 1000.0;
const LEVEL_MARKER: f64 = 2000.0;

fn level_base(kind: SymbolType) -> f64 {
    match kind {
        SymbolType::Fill => LEVEL_FILL,
        SymbolType::Line => LEVEL_LINE,
        SymbolType::Marker => LEVEL_MARKER,
    }
}

/// The class of a geometry, as a symbol type.
fn class_of(g: &Geom) -> SymbolType {
    match g {
        Geom::Marker(_) => SymbolType::Marker,
        Geom::Line(_) => SymbolType::Line,
        Geom::Fill(_) | Geom::Fills(_) => SymbolType::Fill,
    }
}

fn slot(set: &SymbolSet, kind: SymbolType) -> Option<&SymbolRef> {
    match kind {
        SymbolType::Marker => set.marker.as_ref(),
        SymbolType::Line => set.line.as_ref(),
        SymbolType::Fill => set.fill.as_ref(),
    }
}

fn slot_mut(set: &mut SymbolSet, kind: SymbolType) -> &mut Option<SymbolRef> {
    match kind {
        SymbolType::Marker => &mut set.marker,
        SymbolType::Line => &mut set.line,
        SymbolType::Fill => &mut set.fill,
    }
}

// ── Geometry ───────────────────────────────────────────────────────────

/// The object's own points of path or ring `k`, which a record refers to instead of copying them.
fn own_points(s: &Shape, k: usize) -> Vec<Vec2> {
    match s {
        Shape::Line { a, b, .. } => vec![*a, *b],
        Shape::Polyline { pts, .. } => pts.to_vec(),
        Shape::Polygon { pts, holes, .. } => {
            if k == 0 {
                pts.to_vec()
            } else {
                holes
                    .as_ref()
                    .and_then(|h| h.get(k - 1))
                    .map_or_else(Vec::new, |h| h.pts.to_vec())
            }
        }
        Shape::Hatch { ring, holes, .. } => {
            if k == 0 {
                ring.clone()
            } else {
                holes
                    .as_ref()
                    .and_then(|h| h.get(k - 1))
                    .cloned()
                    .unwrap_or_default()
            }
        }
        _ => Vec::new(),
    }
}

struct Record<'a> {
    b: &'a [f64],
    at: usize,
    shape: &'a Shape,
}

impl Record<'_> {
    fn next(&mut self) -> f64 {
        let x = self.b.get(self.at).copied().unwrap_or(0.0);
        self.at += 1;
        x
    }

    fn points(&mut self, k: usize) -> Vec<Vec2> {
        let n = self.next();
        if n == SOURCE {
            return own_points(self.shape, k);
        }
        if n == REVERSED {
            let mut p = own_points(self.shape, k);
            p.reverse();
            return p;
        }
        let n = n as usize;
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            let x = self.next();
            let y = self.next();
            out.push(Vec2::new(x, y));
        }
        out
    }

    /// A `LINE` record's paths, each with whether it is closed.
    fn paths(&mut self) -> Vec<(Vec<Vec2>, bool)> {
        let count = self.next() as usize;
        let mut paths = Vec::with_capacity(count.min(1 << 16));
        for k in 0..count {
            let closed = self.next() == 1.0;
            paths.push((self.points(k), closed));
        }
        paths
    }

    /// A `FILL` record's rings: the outer ring first, its holes after.
    fn rings(&mut self) -> Vec<Vec<Vec2>> {
        let count = self.next() as usize;
        (0..count).map(|k| self.points(k)).collect()
    }
}

/// What an object draws for the style engine (`drawn`, oriented): None for
/// text, and for a construction line outside `clip`; a leader's lines (its
/// arrowhead's area is `styled_parts`').
pub fn styled_geometry(s: &Shape, clip: Option<&Bounds>, buf: &mut Vec<f64>) -> Option<Geom> {
    styled_parts(s, clip, buf).into_iter().next()
}

/// `styled_geometry`, every part: one geometry for most objects; a
/// leader's lines, then its filled arrowhead's or dot's area when it has
/// one (`MIXED`, docs/adr/0146 §5), each through its own kind of symbol; a
/// multi-point object's every point (`MARKERS`, docs/adr/0174).
pub fn styled_parts(s: &Shape, clip: Option<&Bounds>, buf: &mut Vec<f64>) -> Vec<Geom> {
    styled_parts_precision(s, clip, buf, None).unwrap_or_default()
}
fn styled_parts_precision(
    s: &Shape,
    clip: Option<&Bounds>,
    buf: &mut Vec<f64>,
    tolerance: Option<f64>,
) -> Result<Vec<Geom>, String> {
    buf.clear();
    if let Some(tol) = tolerance {
        kentos_geometry_core::store::draw::drawn_for_plot(s, true, clip, tol, buf)?;
    } else {
        drawn(s, true, clip, buf);
    }
    Ok(parts_of_record(s, buf))
}
fn parts_of_record(s: &Shape, buf: &[f64]) -> Vec<Geom> {
    let mut r = Record {
        b: buf,
        at: 0,
        shape: s,
    };
    let kind = r.next();
    if kind == MIXED {
        let lines = Geom::Line(r.paths());
        let rings = r.rings();
        // A leader's one area; a dimension's arrowheads and dots, each an area of its own (docs/adr/0183 §3).
        return match rings.len() {
            0 => vec![lines],
            1 => vec![lines, Geom::Fill(rings)],
            _ => vec![
                lines,
                Geom::Fills(rings.into_iter().map(|r| vec![r]).collect()),
            ],
        };
    }
    if kind == MARKERS {
        // A multi-point object's points, each through the point symbol (docs/adr/0174).
        let n = (r.next() as usize).min(r.b.len() / 2);
        return (0..n)
            .map(|_| {
                let x = r.next();
                let y = r.next();
                Geom::Marker(Vec2::new(x, y))
            })
            .collect();
    }
    let one = if kind == MARKER {
        let x = r.next();
        let y = r.next();
        Some(Geom::Marker(Vec2::new(x, y)))
    } else if kind == LINE {
        Some(Geom::Line(r.paths()))
    } else if kind == FILL {
        Some(Geom::Fill(r.rings()))
    } else if kind == FILLS {
        // A multi-part area's parts, each its rings, their points always given (docs/adr/0143).
        let parts = r.next() as usize;
        let mut out = Vec::with_capacity(parts.min(1 << 16));
        for _ in 0..parts {
            let count = r.next() as usize;
            out.push((0..count).map(|_| r.points(0)).collect());
        }
        Some(Geom::Fills(out))
    } else {
        None
    };
    one.into_iter().collect()
}

// ── The program: a layer's symbols ─────────────────────

/// How the page says each object is drawn (the first of its four numbers).
pub const MODE_SKIP: i32 = 0;
/// A dimension: its layout lines as hairlines.
pub const MODE_DIMENSION: i32 = 1;
/// A set of the program (a hatch's own pattern, the layer's simple look).
pub const MODE_SET: i32 = 2;
/// The object's own library symbol (by its index in `refs`).
pub const MODE_OWN: i32 = 3;
/// The layer's symbols (`renderer`).
pub const MODE_RENDERER: i32 = 4;
/// A picture: its own bytes over its frame and its frame as a hairline
/// (docs/adr/0192 §3); never a symbol.
pub const MODE_IMAGE: i32 = 5;
/// An object KentOS keeps but does not draw (a raster, a point cloud of an older file): its frame as a hairline;
/// never a symbol.
pub const MODE_FRAME: i32 = 6;

/// Everything one layer build draws with: the layer's symbols, the symbol
/// sets (the layer's simple look for each colour, hatches' own patterns)
/// and the library symbols they and the objects refer to.
pub struct Program {
    symbols: Symbols,
    /// The symbols the layer draws every object with; none: its simple look.
    renderer: Option<SymbolSet>,
    sets: Vec<SymbolSet>,
    refs: Vec<SymbolRef>,
    colors: Vec<String>,
    aspects: HashMap<String, f64>,
    /// Line weights hidden (Kalınlık off): every line one pixel, a
    /// dimension's own weights too (docs/adr/0205 §6).
    hairlines: bool,
    /// A data layer's line widths on the model screen, in px (docs/adr/9115).
    screen_widths: bool,
}

/// Image assets' proportions (height over width) from their sizes, `{id: [width, height]}`.
fn aspects_of(v: &Json) -> HashMap<String, f64> {
    let mut out = HashMap::new();
    if let Json::Obj(fields) = v {
        for (id, size) in fields {
            if let Json::Arr(wh) = size
                && let [Json::Num(w), Json::Num(h)] = wh.as_slice()
            {
                out.insert(id.clone(), h / w);
            }
        }
    }
    out
}

impl Program {
    /// `{ symbols: {id: Symbol}, renderer?, sets: [SymbolSet], refs: [id], colors: [Color], assets: {asset: [width, height]} }`.
    pub fn read(text: &str) -> Result<Program, String> {
        let v = Json::parse(text)?;
        let mut symbols = Symbols::default();
        symbols.read_library(v.get("symbols"));
        let renderer = symbols.read_renderer(v.get("renderer"));
        let sets = match v.get("sets") {
            Json::Arr(items) => items.iter().map(|s| symbols.read_set(s)).collect(),
            _ => Vec::new(),
        };
        let refs = match v.get("refs") {
            Json::Arr(items) => items
                .iter()
                .map(|id| match id {
                    Json::Str(id) => symbols.library_ref(id),
                    _ => SymbolRef::Library(None),
                })
                .collect(),
            _ => Vec::new(),
        };
        let colors = match v.get("colors") {
            Json::Arr(items) => items
                .iter()
                .map(|c| match c {
                    Json::Str(c) => c.clone(),
                    _ => String::new(),
                })
                .collect(),
            _ => Vec::new(),
        };
        let aspects = aspects_of(v.get("assets"));
        let hairlines = matches!(v.get("hairlines"), Json::Bool(true));
        // A data layer's line widths on the model screen (docs/adr/9115).
        let screen_widths = matches!(v.get("screenWidths"), Json::Bool(true));
        Ok(Program {
            symbols,
            renderer,
            sets,
            refs,
            colors,
            aspects,
            hairlines,
            screen_widths,
        })
    }

    fn symbol(&self, r: Option<&SymbolRef>) -> Option<&Symbol> {
        self.symbols.get(r?)
    }
}

/// The page's part of a layer build: the objects, four numbers each: how
/// it is drawn, the set or symbol, the simple look's set, the colour.
pub struct LayerObjects<'a> {
    pub ids: &'a [f64],
    pub objects: &'a [i32],
    /// A block's inserts (docs/adr/0144): for every insert among `ids`, in
    /// their order, one set per piece of its block (`Store::block_pieces_json`):
    /// the set its simple look draws that piece with (its own colour and line
    /// weight, else the insert's, else the layer's; a hatch piece its
    /// pattern). An insert is drawn piece by piece, each with the object's
    /// symbols; the simple look (and the fallback) by its piece's set.
    pub pieces: &'a [i32],
    /// Each object's draw order band (docs/adr/0260 §3), as `ids`; empty when
    /// none has its own order. Bands draw in turn, each fills under strokes.
    pub bands: &'a [i32],
}

/// What Görünüm kipleri leave out of a layer (docs/adr/0195 §1): the fills
/// and hatches of closed objects (pictures stay), the edges of areas;
/// and the walls' view it is drawn at, none: the store's.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// Optional residual vertex stream; false for legacy backends. This never changes model geometry.
    pub position_low: bool,
    /// Explicit physical CAD output precision; screen/unit choices keep their existing geometry.
    pub plot_precision: bool,
    pub fills: bool,
    pub area_edges: bool,
    /// A view of a split drawing area that draws the walls at a detail of its own (docs/adr/0696's 29 October
    /// addendum): the walls' and the architectural objects' pieces at it; none, the store's.
    pub walls: Option<kentos_geometry_core::geom::wall::View>,
    /// The drawing area's own (docs/adr/1063 §2): a block's inserts drawn by their placement from their definition
    /// drawn once, where that draws the same (`instances`); false for paper and every other host.
    pub instancing: bool,
    /// The drawing area's own (docs/adr/1063 §3): curves' strokes with coarser detail levels for far views.
    pub curve_lod: bool,
    /// The drawing area's own (docs/adr/1064 §2): a long stroke's far levels, simplified within the curves' tolerance.
    pub line_lod: bool,
    /// The drawing area's own (docs/adr/1065 §2): an instanced definition's strokes drawn as the box round them where
    /// the largest insert shows them at most `batch::BLOCK_PROXY_PX`.
    pub block_proxy: bool,
    /// The drawing's own looks (`MODE_SET`) dash a CAD line type along the source
    /// curve itself (docs/adr/1122); off, the renderer measures the drawn chords.
    pub cad_phase: bool,
    /// Deep zoom (plan/render.md RM-24): a box round the view and the curves' tolerance in it. Every path's and
    /// ring's segments are split where they cross the box's edge (`geom::deep`), so the pieces in the view have their
    /// ends near it; circles, arcs, ellipses and bulged edges are round to the tolerance in and near the box; inserts
    /// are drawn out and the far levels left off. None: the drawing as it is.
    pub deep: Option<Deep>,
    /// The screen's curves round to this world tolerance at every point (plan/render.md RM-09): circles, arcs, ellipses
    /// and bulged edges drawn with as many chords as keep them within it, where a deep view does not draw them (its own
    /// box and tolerance). The drawing area gives the quarter pixel at the deep view's threshold, so they stay round
    /// at every zoom short of it. Not in a plot or a block's definition. None: 72 chords a turn.
    pub curve_tolerance: Option<f64>,
}

pub use kentos_geometry_core::geom::deep::Deep;

impl PartialEq for View {
    fn eq(&self, o: &Self) -> bool {
        self.position_low == o.position_low
            && self.plot_precision == o.plot_precision
            && self.fills == o.fills
            && self.cad_phase == o.cad_phase
            && self.area_edges == o.area_edges
            && self.walls == o.walls
            && self.instancing == o.instancing
            && self.curve_lod == o.curve_lod
            && self.line_lod == o.line_lod
            && self.block_proxy == o.block_proxy
            && self.deep == o.deep
            && self.curve_tolerance == o.curve_tolerance
    }
}

impl Eq for View {}

impl Default for View {
    fn default() -> Self {
        View {
            position_low: false,
            plot_precision: false,
            fills: true,
            area_edges: true,
            walls: None,
            instancing: false,
            curve_lod: false,
            line_lod: false,
            block_proxy: false,
            cad_phase: false,
            deep: None,
            curve_tolerance: None,
        }
    }
}

impl View {
    /// Object `id`'s pieces as the view draws them: the store's, or at the view's own walls.
    pub fn expanded(
        self,
        store: &Store,
        id: f64,
    ) -> Option<std::sync::Arc<kentos_geometry_core::store::Expanded>> {
        match self.walls {
            Some(walls) => store.expanded_at(id, walls),
            None => store.get(id).and_then(|item| item.expanded.clone()),
        }
    }

    /// What of `shape` is left out: its fills (a closed object's: an area, a
    /// circle, a hatch, a closed curve), its strokes (an area's edges).
    fn hides(self, shape: &Shape) -> (bool, bool) {
        (
            !self.fills && is_closed_outline(shape),
            !self.area_edges && matches!(shape, Shape::Polygon { .. }),
        )
    }
}

/// Draws the objects of one layer: the batches in draw order.
pub fn build_layer(
    store: &Store,
    program: &Program,
    o: &LayerObjects,
    clip: Option<&Bounds>,
    origin: Vec2,
    plot_scale: f64,
    screen: bool,
) -> Result<Batches, String> {
    build_layer_with(
        store,
        program,
        o,
        clip,
        origin,
        plot_scale,
        screen,
        View::default(),
    )
}

/// A build's own state.
struct Cx {
    /// Curves' strokes come with their coarser detail levels (docs/adr/1063 §3).
    curve_lod: bool,
    /// The deep view (`View::deep`): every path and ring split at its box's edge, circles and arcs round in it.
    deep: Option<Deep>,
    /// The screen's curves round to this world tolerance outside a deep view (`View::curve_tolerance`); none while a
    /// block's definition is recorded (its units are not the drawing's).
    curve_tolerance: Option<f64>,
    plot_precision: bool,
    precision_error: Option<String>,
}

/// [`build_layer`] as Görünüm kipleri show it (docs/adr/0195).
#[allow(clippy::too_many_arguments)]
pub fn build_layer_with(
    store: &Store,
    program: &Program,
    o: &LayerObjects,
    clip: Option<&Bounds>,
    origin: Vec2,
    plot_scale: f64,
    screen: bool,
    view: View,
) -> Result<Batches, String> {
    let n = o.ids.len();
    if o.objects.len() != 4 * n {
        return Err(format!(
            "Katman kurulumu: {n} nesne için {} sayı geldi.",
            o.objects.len()
        ));
    }
    let env = Env {
        plot_scale,
        aspects: &program.aspects,
        screen,
        screen_widths: program.screen_widths,
        cad_phase: view.cad_phase,
    };
    let mut sink = BatchSink::new(origin);
    sink.set_position_low(view.position_low);
    sink.set_line_lod(view.line_lod && !view.plot_precision && view.deep.is_none());
    let mut buf = Vec::new();
    let mut piece_at = 0usize;
    let mut cx = Cx {
        curve_lod: view.curve_lod && !view.plot_precision && view.deep.is_none(),
        deep: view.deep,
        curve_tolerance: view
            .curve_tolerance
            .filter(|t| *t > 0.0 && view.deep.is_none() && !view.plot_precision),
        plot_precision: view.plot_precision,
        precision_error: None,
    };
    let mut instancer =
        (view.instancing && view.walls.is_none() && !view.plot_precision && view.deep.is_none())
            .then(|| instances::Instancer::new(store, o));
    for (i, &id) in o.ids.iter().enumerate() {
        let [mode, a, simple, color] = [
            o.objects[4 * i],
            o.objects[4 * i + 1],
            o.objects[4 * i + 2],
            o.objects[4 * i + 3],
        ];
        let Some(item) = store.get(id) else {
            continue;
        };
        // An insert: its pieces, each with its own simple look (docs/adr/0144); a wall's at the view's walls.
        let at_view;
        let expanded = match view.walls {
            Some(_) => {
                at_view = view.expanded(store, id);
                at_view.as_ref()
            }
            None => item.expanded.as_ref(),
        };
        let pieces = expanded.map(|x| {
            let sets = o.pieces.get(piece_at..piece_at + x.shapes.len());
            piece_at += x.shapes.len();
            (x, sets)
        });
        if mode == MODE_SKIP {
            continue;
        }
        sink.set_band(o.bands.get(i).copied().unwrap_or(0));
        // A block's insert by its placement from its definition drawn once (docs/adr/1063 §2).
        if let (Some(inst), Some((x, sets))) = (instancer.as_mut(), pieces)
            && inst.draw(
                store,
                item,
                x,
                sets,
                [mode, simple, color, o.bands.get(i).copied().unwrap_or(0)],
                program,
                &env,
                view,
                &mut buf,
                &mut sink,
                &mut cx,
            )
        {
            continue;
        }
        let mut one = |shape: &Shape, a: i32, simple: i32, sink: &mut BatchSink| {
            let (fills, strokes) = view.hides(shape);
            sink.hide(fills, strokes);
            draw_object(
                shape,
                [mode, a, simple, color],
                program,
                &env,
                clip,
                &mut buf,
                sink,
                &mut cx,
            );
        };
        match pieces {
            Some((x, sets)) => {
                for (k, shape) in x.shapes.iter().enumerate() {
                    // A piece on a hidden layer of its own does not show (docs/adr/0315 §2).
                    if !item.piece_shown(k) {
                        continue;
                    }
                    let set = sets.and_then(|s| s.get(k)).copied().unwrap_or(simple);
                    one(
                        shape,
                        if mode == MODE_SET { set } else { a },
                        set,
                        &mut sink,
                    );
                }
            }
            None => one(&item.shape, a, simple, &mut sink),
        }
    }
    if let Some(error) = cx.precision_error {
        return Err(error);
    }
    Ok(sink.finish())
}

fn output_parts(
    s: &Shape,
    clip: Option<&Bounds>,
    buf: &mut Vec<f64>,
    env: &Env<'_>,
    cx: &mut Cx,
) -> Vec<Geom> {
    // A deep view's curves round in its box; the screen's round everywhere to its tolerance (plan/render.md RM-09).
    let round = cx.deep.or(cx.curve_tolerance.map(deep::everywhere));
    if let Some(d) = round
        && let Some(parts) = deep::curve(s, &d)
    {
        return parts;
    }
    // Bulged edges as points the same way; a CAD line type's dash is still measured on `s` itself.
    let refined = round.and_then(|d| deep::refined(s, &d));
    let s = refined.as_ref().unwrap_or(s);
    let tolerance = (cx.plot_precision).then_some(maximum(env.plot_scale, 1e-6) * 0.005 / 1000.);
    match styled_parts_precision(s, clip, buf, tolerance) {
        Ok(parts) => match cx.deep {
            Some(d) => parts
                .into_iter()
                .map(|g| deep::split(g, &d.bounds))
                .collect(),
            None => parts,
        },
        Err(error) => {
            cx.precision_error.get_or_insert(error);
            vec![]
        }
    }
}

/// One object's geometry (or one piece of an insert's) through its symbols:
/// `[mode, a, simple, color]` as the page gave them for the object.
#[allow(clippy::too_many_arguments)]
fn draw_object(
    shape: &Shape,
    [mode, a, simple, color]: [i32; 4],
    program: &Program,
    env: &Env<'_>,
    clip: Option<&Bounds>,
    buf: &mut Vec<f64>,
    sink: &mut BatchSink,
    cx: &mut Cx,
) {
    if mode == MODE_SET
        && let Some(set) = usize::try_from(a).ok().and_then(|k| program.sets.get(k))
        && let Some(symbol) = program.symbol(set.line.as_ref())
        && super::cad_band::compile(shape, symbol, env, sink, LEVEL_LINE)
    {
        return;
    }
    let parts = output_parts(shape, clip, buf, env, cx);
    if mode == MODE_SET
        && let Some(set) = usize::try_from(a).ok().and_then(|k| program.sets.get(k))
        && let Some(symbol) = program.symbol(set.line.as_ref())
        && super::cad_marks::compile_curved(shape, &parts, symbol, env, sink, LEVEL_LINE)
    {
        return;
    }

    if mode == MODE_IMAGE {
        draw_image(shape, &parts, color, program, sink);
        return;
    }
    if mode == MODE_FRAME {
        for part in &parts {
            if let Geom::Line(paths) = part {
                frame_line(paths, color, program, sink);
            }
        }
        return;
    }
    if mode == MODE_DIMENSION {
        // Dimensions keep their own look: their layout lines, hairlines in the dimension's
        // colour unless its look names the dimension line's or the extension lines' colour,
        // weight and type (docs/adr/0205 §6).
        let ink = usize::try_from(color)
            .ok()
            .and_then(|c| program.colors.get(c))
            .cloned()
            .unwrap_or_default();
        let lines = match shape {
            Shape::Dimension { look, .. } => look.lines.as_deref(),
            _ => None,
        };
        let line = dimension_stroke(
            lines.map(|l| (&l.dim_line_color, l.dim_line_weight, &l.dim_line_type)),
            &ink,
            program.hairlines,
            env,
        );
        let ext = dimension_stroke(
            lines.map(|l| (&l.ext_color, l.ext_weight, &l.ext_line_type)),
            &ink,
            program.hairlines,
            env,
        );
        if let Some(Geom::Line(paths)) = parts.first() {
            // Which of its lines are extension lines: the layout's.
            let exts = kentos_geometry_core::entity::dimension_geom(shape)
                .and_then(|g| kentos_geometry_core::geom::dimension::layout_dimension(&g))
                .map(|l| l.ext)
                .unwrap_or_default();
            for (i, (pts, _)) in paths.iter().enumerate() {
                sink.stroke(if exts.contains(&i) { &ext } else { &line }, pts, false);
            }
        }
        // Filled arrowheads and dots, solid in the dimension line's colour (docs/adr/0183 §3).
        let solid = FillPaint::Solid {
            color: line.color.clone(),
            opacity: 1.0,
            level: LEVEL_LINE + 500.0,
        };
        for part in parts.iter().skip(1) {
            match part {
                Geom::Fill(rings) => sink.fill(&solid, rings),
                Geom::Fills(areas) => {
                    for rings in areas {
                        sink.fill(&solid, rings);
                    }
                }
                _ => {}
            }
        }
        return;
    }
    // A leader's lines through the line symbol, its arrowhead through the fill symbol (docs/adr/0146 §5).
    match instances::level_radius(shape).filter(|_| cx.curve_lod && parts.len() == 1) {
        // A curve's fine chords as before, then its coarser levels' strokes (docs/adr/1063 §3).
        Some(r) => {
            sink.set_lod(Some(0));
            for geom in &parts {
                draw_part(geom, [mode, a, simple], program, env, sink);
            }
            for (l, geom) in instances::levels(shape, r).iter().enumerate() {
                sink.set_lod(Some(l + 1));
                draw_part(geom, [mode, a, simple], program, env, sink);
            }
            sink.set_lod(None);
        }
        None => {
            for geom in &parts {
                draw_part(geom, [mode, a, simple], program, env, sink);
            }
        }
    }
    // A table's borders in their cell style's weight and colour (docs/adr/1127 §1).
    if matches!(shape, Shape::Table { .. }) {
        table_borders(shape, [mode, a, simple], program, env, sink);
    }
}

/// A table's borders (docs/adr/1127 §1): the lines its cell styles give a border look, through the line symbol its
/// other lines take, in the border's colour and at its weight on the paper (mm; under `hairlines` the symbol's own),
/// each look's lines one stroke run. The table's record holds its other lines only (`plain_lines_of`).
fn table_borders(
    shape: &Shape,
    [mode, a, simple]: [i32; 3],
    program: &Program,
    env: &Env<'_>,
    sink: &mut BatchSink,
) {
    let borders = kentos_geometry_core::geom::table::borders_of(shape);
    if borders.is_empty() {
        return;
    }
    let set_line = |k: i32| {
        usize::try_from(k)
            .ok()
            .and_then(|k| program.sets.get(k))
            .and_then(|s| program.symbol(s.line.as_ref()))
    };
    let symbol = match mode {
        MODE_SET => set_line(a),
        MODE_OWN => usize::try_from(a)
            .ok()
            .and_then(|k| program.refs.get(k))
            .and_then(|r| program.symbol(Some(r))),
        _ => None,
    }
    .or_else(|| set_line(simple));
    let Some(symbol) = symbol else { return };
    let mut looks: Vec<BorderLook> = Vec::new();
    for b in borders {
        let look = (b.weight.map(f64::to_bits), b.color);
        let path = (b.line.to_vec(), false);
        match looks.iter_mut().find(|(l, _)| *l == look) {
            Some((_, paths)) => paths.push(path),
            None => looks.push((look, vec![path])),
        }
    }
    for ((weight, color), paths) in looks {
        let mut drawn = symbol.clone();
        if let Some(c) = &color {
            drawn = with_color(&drawn, c);
        }
        if let Some(w) = weight.map(f64::from_bits).filter(|_| !program.hairlines) {
            drawn = with_size(&drawn, w, Unit::Mm);
        }
        compile_symbol(&drawn, &Geom::Line(paths), env, sink, LEVEL_LINE);
    }
}

/// A line type's dashes on paper, mm (the layers' simple lines'); none: continuous.
pub fn line_type_dash(name: &str) -> Option<&'static [f64]> {
    match name {
        "dashed" => Some(&[3.0, 1.5]),
        "dashdot" => Some(&[5.0, 1.2, 0.6, 1.2]),
        "dotted" => Some(&[0.6, 1.2]),
        _ => None,
    }
}

/// A dimension's line's stroke (docs/adr/0205 §6): its colour (`#RRGGBB`,
/// else the dimension's `ink`), its weight on paper (mm, else a hairline)
/// and its type's dashes, drawn as the layers' lines are (paper mm at the
/// plot scale, or on the screen); `hairlines`: every weight one pixel.
fn dimension_stroke(
    part: Option<(&Option<String>, Option<f64>, &Option<String>)>,
    ink: &str,
    hairlines: bool,
    env: &Env<'_>,
) -> StrokeStyle {
    use super::compile::{to_drawn, to_px};
    use super::model::Unit;
    let (color, weight, kind) = part.unwrap_or((&None, None, &None));
    let weight = weight.filter(|w| *w > 0.0 && !hairlines);
    let (width, unit) = match weight {
        Some(w) => to_drawn(w, Unit::Mm, env),
        None => (0.0, PrimUnit::Px),
    };
    let dash = kind.as_deref().and_then(line_type_dash).map(|d| {
        d.iter()
            .map(|mm| match unit {
                PrimUnit::Px => to_px(*mm, Unit::Mm),
                PrimUnit::World => to_drawn(*mm, Unit::Mm, env).0,
            })
            .collect()
    });
    StrokeStyle {
        color: color.clone().unwrap_or_else(|| ink.to_owned()),
        opacity: 1.0,
        width,
        unit,
        dash,
        dash_offset: 0.0,
        line_type_loss: None,
        cap: "butt".into(),
        join: "miter".into(),
        blur: 0.0,
        level: LEVEL_LINE + 500.0,
        ground: false,
    }
}

/// A picture (docs/adr/0192 §3): its bytes painted over the part shown, in
/// the order of the drawing, and its frame as a hairline in the object's
/// colour. The picture's key is its asset's or its file's.
fn draw_image(shape: &Shape, parts: &[Geom], color: i32, program: &Program, sink: &mut BatchSink) {
    let Shape::Image {
        p,
        width,
        height,
        rotation,
        mirror,
        asset,
        file,
        opacity,
        ..
    } = shape
    else {
        return;
    };
    let image = match (asset, file) {
        (Some(a), _) => format!("asset:{a}"),
        (None, Some(f)) => format!("file:{f}"),
        (None, None) => return,
    };
    for part in parts {
        match part {
            Geom::Fill(rings) => sink.fill(
                &FillPaint::Image {
                    image: image.clone(),
                    corner: [p.x, p.y],
                    size: [*width, *height],
                    angle: *rotation,
                    mirror: *mirror == Some(true),
                    opacity: opacity.unwrap_or(1.0),
                    level: LEVEL_FILL,
                },
                rings,
            ),
            Geom::Line(paths) => frame_line(paths, color, program, sink),
            _ => {}
        }
    }
}

/// A frame's lines as hairlines in the object's colour.
fn frame_line(paths: &[(Vec<Vec2>, bool)], color: i32, program: &Program, sink: &mut BatchSink) {
    let ink = usize::try_from(color)
        .ok()
        .and_then(|c| program.colors.get(c))
        .cloned()
        .unwrap_or_default();
    let hair = StrokeStyle {
        color: ink,
        opacity: 1.0,
        width: 0.0,
        unit: PrimUnit::Px,
        dash: None,
        dash_offset: 0.0,
        line_type_loss: None,
        cap: "butt".into(),
        join: "miter".into(),
        blur: 0.0,
        level: LEVEL_LINE,
        ground: false,
    };
    for (pts, closed) in paths {
        sink.stroke(&hair, pts, *closed);
    }
}

/// One geometry of an object through its symbols, by its kind of geometry.
fn draw_part(
    geom: &Geom,
    [mode, a, simple]: [i32; 3],
    program: &Program,
    env: &Env<'_>,
    sink: &mut BatchSink,
) {
    let cls = class_of(geom);
    let set_at = |k: i32| usize::try_from(k).ok().and_then(|k| program.sets.get(k));
    let own;
    let set = match mode {
        MODE_SET => set_at(a),
        MODE_OWN => {
            let r = usize::try_from(a)
                .ok()
                .and_then(|k| program.refs.get(k))
                .cloned();
            let mut one = SymbolSet::default();
            *slot_mut(&mut one, cls) = r;
            own = one;
            Some(&own)
        }
        // A layer without symbols of its own: its simple look.
        MODE_RENDERER => program.renderer.as_ref().or_else(|| set_at(simple)),
        _ => None,
    };
    let Some(set) = set else { return };
    if let Some(symbol) = program.symbol(slot(set, cls)) {
        compile_symbol(symbol, geom, env, sink, level_base(symbol.kind));
    } else if cls == SymbolType::Fill
        && let Some(edge) = program.symbol(set.line.as_ref())
    {
        // An area without a fill symbol takes the line symbol on its edges.
        compile_symbol(edge, geom, env, sink, LEVEL_LINE);
    } else if let Some(fallback) = set_at(simple).and_then(|s| program.symbol(slot(s, cls))) {
        // Nothing for this kind of geometry (or the symbol is gone): the simple look, never nothing.
        compile_symbol(fallback, geom, env, sink, level_base(cls));
    }
}

// ── One symbol on one object (previews, legends, tests) ────────────────

/// `styleCompile`: one symbol on one object, as primitives (JSON). Input:
/// `{ symbol, entity, plotScale, assets }`.
pub fn compile_one(v: &Json) -> Result<String, String> {
    use kentos_geometry_core::api::json::FromJson;
    use kentos_geometry_core::entity::Entity;
    let Some(symbol) = model::symbol(v.get("symbol")) else {
        return Err("Sembol okunamadı.".into());
    };
    let entity = Entity::from_json(v.get("entity"))?;
    let mut buf = Vec::new();
    let geom = match entity.shape {
        // Text and dimensions are drawn elsewhere (a layer gives dimensions their hairlines).
        Shape::Text { .. } | Shape::Dimension { .. } => None,
        _ => styled_geometry(&entity.shape, None, &mut buf),
    };
    let mut out = PrimitiveList::default();
    let Some(geom) = geom else {
        return Ok(out.json());
    };
    let aspects = aspects_of(v.get("assets"));
    // A single symbol (previews, legend) is drawn at its paper size.
    let env = Env {
        plot_scale: match v.get("plotScale") {
            Json::Num(x) => *x,
            _ => 1000.0,
        },
        aspects: &aspects,
        screen: false,
        screen_widths: false,
        // A preview may ask for the drawing's CAD dash (`"cadPhase": true`, docs/adr/1122).
        cad_phase: matches!(v.get("cadPhase"), Json::Bool(true)),
    };
    let sink: &mut dyn Sink = &mut out;
    if !super::cad_band::compile(&entity.shape, &symbol, &env, sink, 0.)
        && !super::cad_marks::compile_curved(
            &entity.shape,
            std::slice::from_ref(&geom),
            &symbol,
            &env,
            sink,
            0.,
        )
    {
        compile_symbol(&symbol, &geom, &env, sink, 0.0);
    }
    Ok(out.json())
}
