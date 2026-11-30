//! The page's half of a styled layer (the web's `render/styledBatches.ts`,
//! docs/STYLE.md §6): the style core merges equal styles, packs the geometry
//! origin-relative into float32 and orders the batches by symbol level; here
//! each batch gets its colours from the theme palette, its images atlas keys
//! (SVG and raster markers, text, pattern tiles), and how far it reaches past
//! its geometry, so a frame can skip it when it is out of view. The renderer
//! draws what this gives it; `fixtures/style/v1/batches.json` holds both
//! platforms to the same batches.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;

use kentos_style_core::js::number;
use kentos_style_core::style::batch::{Batches, TEXT_BOX};
use serde_json::{Value, json};

use crate::color::{
    StylePalette, ViewColors, parse_hex, resolve, rgba, view_alpha, view_hex, view_rgba,
};
use crate::library::StyleLibrary;

/// Sizes in metres ("world", from paper mm at the plot scale) or screen pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    World,
    Px,
}

impl Unit {
    fn read(v: Option<&Value>) -> Unit {
        match v.and_then(Value::as_str) {
            Some("px") => Unit::Px,
            _ => Unit::World,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Unit::World => "world",
            Unit::Px => "px",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    Butt,
    Round,
    Square,
}

impl Cap {
    fn read(v: Option<&Value>) -> Cap {
        match v.and_then(Value::as_str) {
            Some("round") => Cap::Round,
            Some("square") => Cap::Square,
            _ => Cap::Butt,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Cap::Butt => "butt",
            Cap::Round => "round",
            Cap::Square => "square",
        }
    }
}

/// The shapes drawn from distance fields, in the shader's order (`SHAPE_IDS`,
/// `styled.layout.json` → `values.shape`).
pub const SHAPE_IDS: [&str; 20] = [
    "circle",
    "ring",
    "square",
    "rectangle",
    "diamond",
    "triangle",
    "pentagon",
    "hexagon",
    "octagon",
    "star",
    "cross",
    "x",
    "line",
    "arrow",
    "arrowhead",
    "chevron",
    "semicircle",
    "quartercircle",
    "gear",
    "arc",
];

/// A shape's index for the shader; an unknown one draws as a circle (`shapeId`).
pub fn shape_index(shape: &str) -> u32 {
    SHAPE_IDS
        .iter()
        .position(|s| *s == shape)
        .map_or(0, |i| i as u32)
}

/// Shapes a pattern inks with lines only (the tint's `OPEN_SHAPES`).
const OPEN_SHAPES: [&str; 5] = ["cross", "x", "line", "arrow", "chevron"];

/// Share of its box a shape covers when filled (the far-zoom tint of patterns).
fn filled_share(shape: &str) -> f64 {
    match shape {
        "circle" | "ring" => 0.785,
        "square" | "rectangle" => 1.0,
        "diamond" => 0.5,
        "triangle" => 0.43,
        "pentagon" => 0.6,
        "hexagon" => 0.65,
        "octagon" => 0.8,
        "star" => 0.35,
        "semicircle" => 0.39,
        "quartercircle" => 0.2,
        "arrowhead" => 0.4,
        "gear" => 0.7,
        _ => 0.6,
    }
}

/// Where the point sits in a marker's box: (0,0) centre, (0,0.5) top edge …
pub(crate) fn anchor_of(anchor: &str) -> [f64; 2] {
    match anchor {
        "top" => [0.0, 0.5],
        "bottom" => [0.0, -0.5],
        "left" => [-0.5, 0.0],
        "right" => [0.5, 0.0],
        "top-left" => [-0.5, 0.5],
        "top-right" => [0.5, 0.5],
        "bottom-left" => [-0.5, -0.5],
        "bottom-right" => [0.5, -0.5],
        _ => [0.0, 0.0],
    }
}

/// Text marker faces as the web names them (`FONT_FAMILY`); the regulation's
/// legends use Arial, Arial Black and Times (metric twins on Linux).
pub fn font_family(font: &str) -> Option<&'static str> {
    match font {
        "ui" => Some("Barlow, \"Segoe UI\", sans-serif"),
        "sans" => Some("Arial, \"Liberation Sans\", Arimo, Helvetica, sans-serif"),
        "black" => Some("\"Arial Black\", \"Arial\", \"Liberation Sans\", Arimo, sans-serif"),
        "narrow" => Some("\"Arial Narrow\", \"Liberation Sans Narrow\", Arial, sans-serif"),
        "serif" => Some("\"Times New Roman\", \"Liberation Serif\", Tinos, Times, serif"),
        "mono" => Some("\"IBM Plex Mono\", monospace"),
        _ => None,
    }
}

/// Metres of paper per CSS pixel at 96 dpi, in mm (`MM_PER_PX`).
const MM_PER_PX: f64 = 25.4 / 96.0;

/// Drawn where a symbol's SVG asset is missing from the library: a crossed box.
pub const MISSING_SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" width=\"24\" height=\"24\"><rect x=\"2\" y=\"2\" width=\"20\" height=\"20\" fill=\"none\" stroke=\"#E0457B\" stroke-width=\"2\"/><path d=\"M4 4L20 20M20 4L4 20\" stroke=\"#E0457B\" stroke-width=\"2\"/></svg>";

/// What the atlas draws for an image, keyed by `key` (equal keys share one entry).
#[derive(Clone, Debug, PartialEq)]
pub enum AtlasImage {
    Svg {
        key: String,
        svg: String,
        width: f64,
        height: f64,
    },
    Raster {
        key: String,
        url: String,
        width: f64,
        height: f64,
    },
    Text {
        key: String,
        text: String,
        /// The web's CSS font stack; the desktop maps it to its faces.
        font: Option<String>,
        weight: f64,
        italic: bool,
        color: String,
        /// Halo colour and width as a share of the letter height.
        halo: Option<(String, f64)>,
    },
    /// Pattern tile: marker looks laid out on a grid cell of aspect w:h.
    Tile {
        key: String,
        aspect: f64,
        stagger: bool,
        draw: Vec<TileMark>,
    },
}

impl AtlasImage {
    pub fn key(&self) -> &str {
        match self {
            AtlasImage::Svg { key, .. }
            | AtlasImage::Raster { key, .. }
            | AtlasImage::Text { key, .. }
            | AtlasImage::Tile { key, .. } => key,
        }
    }
}

/// A marker inside a pattern tile, in tile fractions and tile-width units.
#[derive(Clone, Debug, PartialEq)]
pub struct TileMark {
    pub look: MarkerLook,
    /// Size as a fraction of the tile width.
    pub w: f64,
    pub h: f64,
    pub offset: [f64; 2],
    pub rotation: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MarkerLook {
    Shape {
        shape: String,
        fill: Option<[f64; 4]>,
        stroke: Option<[f64; 4]>,
        stroke_width: f64,
        params: [f64; 4],
    },
    /// An atlas image; `fit_height`: its size gives the height (text), else the width.
    Image { image: AtlasImage, fit_height: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub enum FillPaintBatch {
    Solid {
        color: [f64; 4],
    },
    Hatch {
        color: [f64; 4],
        angle: f64,
        spacing: f64,
        width: f64,
        offset: f64,
        dash: Option<Vec<f64>>,
        dash_offset: f64,
        /// A line's start along it past the one before (docs/adr/0186 §3).
        stagger: f64,
        unit: Unit,
    },
    /// A gradient (docs/adr/0186 §3): `shape` 0 linear, 1 cylinder, 2
    /// spherical; along `dir` (radians) from `from` to `to`, or from
    /// `centre` out to `radius` (metres from the batch's tile once folded).
    Gradient {
        color: [f64; 4],
        color2: [f64; 4],
        shape: u32,
        inverted: bool,
        dir: f64,
        from: f64,
        to: f64,
        centre: [f64; 2],
        radius: f64,
    },
    /// One shape on a grid computed per pixel; `tint` is the share of a cell
    /// the shape inks, used when cells are too small to draw.
    Pattern {
        shape: String,
        fill: Option<[f64; 4]>,
        stroke: Option<[f64; 4]>,
        stroke_width: f64,
        half: [f64; 2],
        mark_offset: [f64; 2],
        mark_rotation: f64,
        params: [f64; 4],
        size: [f64; 2],
        stagger: bool,
        angle: f64,
        offset: [f64; 2],
        jitter: f64,
        coverage: f64,
        seed: f64,
        tint: f64,
        opacity: f64,
        unit: Unit,
    },
    /// A tile from the atlas repeated over the area; `size` in `unit`.
    Tile {
        image: AtlasImage,
        size: [f64; 2],
        angle: f64,
        offset: [f64; 2],
        opacity: f64,
        unit: Unit,
    },
    /// A picture over its frame (docs/adr/0192 §3): `image` names its
    /// pixels (`asset:<id>`, `file:<path>`); its frame's lower left corner
    /// (metres from the batch's tile once folded), width and height, turn
    /// (radians) and whether the picture is upside down in it.
    Image {
        image: String,
        corner: [f64; 2],
        size: [f64; 2],
        angle: f64,
        mirror: bool,
        opacity: f64,
        /// On a map of another system (docs/adr/0630 §2): the batch's numbers are the picture's small triangles
        /// on the map, x, y, u, v, drawn as a raster's tiles are; the frame above is the project's.
        warped: bool,
    },
    /// A raster over its frame (docs/adr/0204 §5): `raster` names its file
    /// (`asset:<id>`, `file:<path>`), `look` its style's JSON; its affine
    /// (x₀ and y₀ from the batch's tile once folded), its size in pixels,
    /// nearest or bilinear. The raster pass draws its tiles.
    Raster {
        raster: String,
        look: String,
        affine: [f64; 6],
        size: [f64; 2],
        nearest: bool,
        opacity: f64,
    },
    /// A point cloud's picture over its plan (docs/adr/0207 §6): `cloud`
    /// names its files (`cloud:<hash>`), `look` its style's JSON, `color` the
    /// object's colour. The points pass draws its nodes in view.
    PointCloud {
        cloud: String,
        look: String,
        color: String,
        opacity: f64,
    },
    /// A layer drawn from a map service (docs/adr/0208 §3, §9): `service`
    /// names it (the host's key), `opacity` its donukluk. The service pass
    /// draws its tiles in view: pictures through the raster atlas, vector
    /// tiles as styled layers of their own.
    Service {
        service: String,
        opacity: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum BatchKind {
    /// Thick, capped, dashed lines as instanced segments (6 floats each).
    Stroke {
        color: [f64; 4],
        width: f64,
        unit: Unit,
        dash: Option<Vec<f64>>,
        dash_offset: f64,
        cap: Cap,
        blur: f64,
    },
    /// Triangulated areas (2 floats a vertex) with a paint computed per pixel.
    Fill { paint: FillPaintBatch },
    /// Instanced markers (5 floats each: x, y, angle, width, height) sharing one look.
    Marker {
        unit: Unit,
        look: MarkerLook,
        offset: [f64; 2],
        anchor: [f64; 2],
        opacity: f64,
        /// Largest width and height among the instances, in `unit`.
        extent: [f64; 2],
        /// Its symbol is also drawn by its vectors (docs/adr/9208): this bitmap only while the symbol is at most
        /// [`crate::svg_marks::VECTORS_FROM_PX`] device pixels wide, the vectors past it.
        vectors: bool,
    },
}

/// One GPU batch: its numbers in the layer's data, its look, and where it draws.
#[derive(Clone, Debug, PartialEq)]
pub struct StyledBatch {
    pub range: Range<usize>,
    pub kind: BatchKind,
    /// The symbol level it draws at, lowest first (the core's order).
    pub level: f64,
    /// What gathers objects into it in the core (`BatchSink::entry`): its
    /// kind, its style without what varies per object (a mark's size, height
    /// and turn) and its scale range. Two builds of parts of one layer give
    /// a batch the same key when the layer built whole draws them as one.
    pub key: u64,
    /// Origin-relative box of the geometry: min x, min y, max x, max y.
    pub bounds: [f64; 4],
    /// The origin of the tile its numbers are relative to, from the layers'
    /// origin (docs/adr/0157): [0, 0] around the anchor, a whole multiple of
    /// `TILE` far from it, exact in float32.
    pub origin: [f64; 2],
    /// How far drawing reaches past the geometry, in `reach_unit`.
    pub reach: f64,
    pub reach_unit: Unit,
    pub min_scale: Option<f64>,
    pub max_scale: Option<f64>,
    /// Its effect group (from 1; 0 none) and the group's effects (docs/adr/0226 §2):
    /// a group's batches are drawn into a picture of their own, then composed.
    pub group: u32,
    pub effect: Option<std::sync::Arc<Effect>>,
    /// Logical px per world unit a paper width (a stroke's or a hatch's, paper mm drawn at the plot scale) is held to
    /// on the model screen (docs/adr/0793 §1): zoomed in past the drawing scale the line keeps its paper width instead
    /// of swelling with the world. 0 holds nothing (a sheet, a width on the ground or in px).
    pub weight_cap: f64,
    /// Source diagnostic attached to an actually emitted stroke.
    pub line_type_loss: Option<String>,
    /// A curve's coarser chords for far views (docs/adr/1063 §3); none: its numbers draw at every scale.
    pub lod: Option<Lod>,
    /// Drawn instanced (docs/adr/1063 §2): its numbers are a block definition's (with its levels), then the
    /// instances, each placing all of them; none: drawn as its numbers are.
    pub instances: Option<Instances>,
}

/// A batch's detail levels (docs/adr/1063 §3), counts of numbers from the start of its range (of its definition's,
/// for an instanced batch): `main` drawn with the levels before `alone`, then level 0 (the fine chords of its curves)
/// and the coarser levels; level `k + 1` drawn where the view's logical px per metre times [`Lod::scale`] is at most
/// `ceilings[k]`, level 0 above the first ceiling. From `alone` on a level draws without the main part, when it holds
/// the main part's strokes itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Lod {
    pub main: usize,
    pub levels: Vec<usize>,
    pub ceilings: Vec<f64>,
    /// The first level drawn without the main part; `levels.len()` when every level draws with it.
    pub alone: usize,
}

impl Lod {
    /// The level a view at `px_per_m` logical px a metre draws (an instanced batch's largest scale `scale` times).
    pub fn level(&self, px_per_m: f64, scale: f64) -> usize {
        let s = px_per_m * scale;
        let mut level = 0;
        for (k, c) in self.ceilings.iter().enumerate() {
            if s <= *c && k + 1 < self.levels.len() {
                level = k + 1;
            }
        }
        level
    }

    /// The numbers drawn at `level`, from the start of the batch's (or its definition's) numbers: the main part's and
    /// the level's.
    pub fn ranges(&self, level: usize) -> [std::ops::Range<usize>; 2] {
        let start: usize = self.main + self.levels.iter().take(level).sum::<usize>();
        let len = self.levels.get(level).copied().unwrap_or(0);
        let main = if level < self.alone { self.main } else { 0 };
        [0..main, start..start + len]
    }

    /// All its numbers.
    pub fn total(&self) -> usize {
        self.main + self.levels.iter().sum::<usize>()
    }
}

/// An instanced batch's instances (docs/adr/1063 §2): its first `mesh` numbers are its definition's (strokes or
/// triangles, from the insert's base point; its levels as [`StyledBatch::lod`] says), then `count` instances of
/// `kentos_style_core::style::batch::INSTANCE_FLOATS` numbers each; `scale` the largest instance's.
#[derive(Clone, Debug, PartialEq)]
pub struct Instances {
    pub mesh: usize,
    pub count: u32,
    pub scale: f64,
    /// The definition's far proxy (docs/adr/1065 §2): its last `len` numbers of the `mesh` (after the levels), drawn
    /// instead of the rest where `extent` (definition units) times the view's logical px a metre times `scale` is at
    /// most [`BLOCK_PROXY_PX`]; none without one.
    pub proxy: Option<Proxy>,
    /// A symbol's vectors in its marker batch's place (docs/adr/9208); none for a block's definition.
    pub mark: Option<Mark>,
}

/// What a symbol drawn by its vectors keeps of its marker batch (docs/adr/9208): it draws among the marks, where its
/// markers drew, and gives their boxes to a mask (docs/adr/0226 §3) as the marker shader placed them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    /// The marker box's anchor, as the marker batch had it.
    pub anchor: [f64; 2],
    /// The box's height over its width: the symbol's own.
    pub aspect: f64,
    /// The symbol's first colour gives the boxes; its other colours, drawn over it, have the same.
    pub boxes: bool,
}

/// An instanced batch's far proxy (docs/adr/1065 §2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Proxy {
    pub len: usize,
    pub extent: f64,
}

/// The most logical pixels a definition's strokes span for its proxy to be drawn (the core's, docs/adr/1065 §2).
pub use kentos_style_core::style::batch::BLOCK_PROXY_PX;
/// A picture a build made (a heat map's, docs/adr/0213 §2.6): what `StyledLayer::pictures` holds.
pub use kentos_style_core::style::batch::Picture;

impl Instances {
    /// Whether a view at `px_per_m` logical px a metre draws the proxy instead of the definition.
    pub fn proxied(&self, px_per_m: f64) -> bool {
        self.proxy
            .is_some_and(|p| p.extent * self.scale * px_per_m <= BLOCK_PROXY_PX)
    }

    /// The definition's own numbers, the proxy's left out.
    pub fn definition(&self) -> usize {
        self.mesh - self.proxy.map_or(0, |p| p.len)
    }
}

/// Numbers per instance of an instanced batch (the core's, docs/adr/1063 §2).
pub const INSTANCE_FLOATS: usize = kentos_style_core::style::batch::INSTANCE_FLOATS;
/// The curves' coarser levels' ceilings, logical px a metre (the core's, docs/adr/1063 §3).
pub use kentos_style_core::style::batch::CURVE_LEVELS;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
mod decoding;
mod reading;
pub use decoding::*;
pub use reading::*;

/// A batch's detail levels as the core described them (`"lod"`), if it has them.
fn lod_of(d: &Value) -> Option<Lod> {
    let list = d.get("lod")?.as_array()?;
    let mut lens = list
        .iter()
        .map(|v| v.as_f64().unwrap_or(0.0).max(0.0) as usize);
    let main = lens.next()?;
    let levels: Vec<usize> = lens.collect();
    Some(Lod {
        main,
        alone: levels.len(),
        levels,
        ceilings: kentos_style_core::style::batch::CURVE_LEVELS.to_vec(),
    })
}

/// An instanced batch's instances as the core described them (`"inst"`), if it is one.
fn instances_of(d: &Value) -> Option<Instances> {
    let inst = d.get("inst")?;
    let count = inst.get("count")?.as_f64()?.max(0.0) as u32;
    let len = n(d, "len") as usize;
    let mesh =
        len.checked_sub(count as usize * kentos_style_core::style::batch::INSTANCE_FLOATS)?;
    let proxy = inst.get("proxy").and_then(Value::as_array).and_then(|p| {
        let len = p.first()?.as_f64()?.max(0.0) as usize;
        let extent = p.get(1)?.as_f64()?;
        (len > 0 && len <= mesh && extent.is_finite()).then_some(Proxy { len, extent })
    });
    Some(Instances {
        mesh,
        count,
        scale: inst.get("k").and_then(Value::as_f64).unwrap_or(1.0),
        proxy,
        mark: None,
    })
}

/// A shadow as the page draws it (docs/adr/0226 §2): its offset (x right,
/// y up) and blur in the effect's unit, its colour with its opacity.
#[derive(Clone, Debug, PartialEq)]
pub struct ShadowFx {
    pub dx: f64,
    pub dy: f64,
    pub blur: f64,
    pub color: [f64; 4],
}

/// A glow as the page draws it: its spread and blur in the effect's unit, its colour with its opacity.
#[derive(Clone, Debug, PartialEq)]
pub struct GlowFx {
    pub spread: f64,
    pub blur: f64,
    pub color: [f64; 4],
}

/// A symbol layer's draw effects as the page draws them (docs/adr/0226 §2):
/// lengths in `unit` (metres, or CSS px), colours as the view shows them.
#[derive(Clone, Debug, PartialEq)]
pub struct Effect {
    pub unit: Unit,
    pub shadow: Option<ShadowFx>,
    pub glow: Option<GlowFx>,
    pub inner_shadow: Option<ShadowFx>,
    pub inner_glow: Option<GlowFx>,
    pub blur: f64,
}

/// A layer's batches in draw order and their numbers, one after another.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StyledLayer {
    pub data: Vec<f32>,
    /// Float32 residual companion stream, indexed exactly like data; absent means zero.
    pub low: Vec<f32>,
    pub batches: Vec<StyledBatch>,
    /// Pictures the build made (a heat map's, docs/adr/0213 §2.6): RGBA,
    /// straight alpha, rows from the top, drawn by the batches naming them.
    pub pictures: Vec<kentos_style_core::style::batch::Picture>,
    /// Dots of Nokta yoğunluğu left out over the layer's limit (docs/adr/0213 §2.4).
    pub dropped: u64,
    /// Markers and waves left out over a path's limit (`MAX_MARKERS_PER_PATH`, `MAX_WAVES_PER_PATH`; plan/render.md
    /// RM-11).
    pub markers_left: u64,
    pub waves_left: u64,
    /// Each batch's items by cell, a large one's (`cells`, plan/render.md RM-08): a view draws the cells it meets.
    /// Empty, or by batch.
    pub cells: Vec<Option<std::sync::Arc<crate::cells::Cells>>>,
}

/// What the colours and images come from.
pub struct DecodeOptions<'a> {
    pub palette: &'a StylePalette,
    /// The scale symbols were compiled at: relates px and paper mm inside pattern tiles.
    pub plot_scale: f64,
    pub library: &'a StyleLibrary,
    /// Görünüm kipleri's colours (docs/adr/0195 §2).
    pub view: ViewColors,
    /// The model screen: paper widths held to their size at the drawing scale (docs/adr/0793 §1); a sheet's map and
    /// a picture leave them in the world.
    pub hold_weights: bool,
    /// Ekranda sabit (docs/adr/9367): a held paper width kept at every zoom, not thinned zoomed out.
    pub fixed_weights: bool,
    /// Ekrandaki kalınlık çarpanı (docs/adr/9369): a held width drawn this many times as wide; 1 as it is.
    pub weight_scale: f64,
    /// The host's faces, for text markers drawn as vectors on the model screen (`svg_marks`, docs/adr/9245): none
    /// keeps every text marker a bitmap.
    pub text_outlines: Option<&'a dyn crate::picture::ImageSource>,
}

// ── The tile key: `JSON.stringify(draw)` ───────────────────────────────

fn write_rgba(out: &mut String, c: Option<&[f64; 4]>) {
    match c {
        Some(c) => js_nums(out, c),
        None => out.push_str("null"),
    }
}

fn write_image(out: &mut String, image: &AtlasImage) {
    match image {
        AtlasImage::Svg {
            key,
            svg,
            width,
            height,
        } => {
            out.push_str("{\"key\":");
            js_str(out, key);
            out.push_str(",\"kind\":\"svg\",\"svg\":");
            js_str(out, svg);
            out.push_str(",\"width\":");
            js_num(out, *width);
            out.push_str(",\"height\":");
            js_num(out, *height);
            out.push('}');
        }
        AtlasImage::Raster {
            key,
            url,
            width,
            height,
        } => {
            out.push_str("{\"key\":");
            js_str(out, key);
            out.push_str(",\"kind\":\"raster\",\"url\":");
            js_str(out, url);
            out.push_str(",\"width\":");
            js_num(out, *width);
            out.push_str(",\"height\":");
            js_num(out, *height);
            out.push('}');
        }
        AtlasImage::Text {
            key,
            text,
            font,
            weight,
            italic,
            color,
            halo,
        } => {
            out.push_str("{\"key\":");
            js_str(out, key);
            out.push_str(",\"kind\":\"text\",\"text\":");
            js_str(out, text);
            // An unknown face is `undefined` there, which JSON leaves out.
            if let Some(font) = font {
                out.push_str(",\"font\":");
                js_str(out, font);
            }
            out.push_str(",\"weight\":");
            js_num(out, *weight);
            out.push_str(if *italic {
                ",\"italic\":true"
            } else {
                ",\"italic\":false"
            });
            out.push_str(",\"color\":");
            js_str(out, color);
            out.push_str(",\"halo\":");
            match halo {
                Some((c, w)) => {
                    out.push_str("{\"color\":");
                    js_str(out, c);
                    out.push_str(",\"width\":");
                    js_num(out, *w);
                    out.push('}');
                }
                None => out.push_str("null"),
            }
            out.push('}');
        }
        AtlasImage::Tile {
            key,
            aspect,
            stagger,
            draw,
        } => {
            out.push_str("{\"key\":");
            js_str(out, key);
            out.push_str(",\"kind\":\"tile\",\"aspect\":");
            js_num(out, *aspect);
            out.push_str(if *stagger {
                ",\"stagger\":true"
            } else {
                ",\"stagger\":false"
            });
            out.push_str(",\"draw\":[");
            for (i, m) in draw.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_tile_mark(out, m);
            }
            out.push_str("]}");
        }
    }
}

fn write_look(out: &mut String, look: &MarkerLook) {
    match look {
        MarkerLook::Shape {
            shape,
            fill,
            stroke,
            stroke_width,
            params,
        } => {
            out.push_str("{\"kind\":\"shape\",\"shape\":");
            js_str(out, shape);
            out.push_str(",\"fill\":");
            write_rgba(out, fill.as_ref());
            out.push_str(",\"stroke\":");
            write_rgba(out, stroke.as_ref());
            out.push_str(",\"strokeWidth\":");
            js_num(out, *stroke_width);
            out.push_str(",\"params\":");
            js_nums(out, params);
            out.push('}');
        }
        MarkerLook::Image { image, fit_height } => {
            out.push_str("{\"kind\":\"image\",\"image\":");
            write_image(out, image);
            out.push_str(if *fit_height {
                ",\"fit\":\"height\"}"
            } else {
                ",\"fit\":\"width\"}"
            });
        }
    }
}

fn write_tile_mark(out: &mut String, m: &TileMark) {
    out.push_str("{\"look\":");
    write_look(out, &m.look);
    out.push_str(",\"w\":");
    js_num(out, m.w);
    out.push_str(",\"h\":");
    js_num(out, m.h);
    out.push_str(",\"offset\":");
    js_nums(out, &m.offset);
    out.push_str(",\"rotation\":");
    js_num(out, m.rotation);
    out.push('}');
}

#[cfg(test)]
mod fold_tests {
    //! Folding a paint's phase into its tile (docs/adr/0157 §3), checked on
    //! the shader's own formulas in float64: from a far tile the hatch line,
    //! the tile's cell and the pattern's cell fall where they fall from the
    //! anchor. The platforms' agreement is `fixtures/style/v1/batches.json`'s;
    //! this is the rule itself.
    use super::*;
    use kentos_num::{cos, sin};

    /// The far tile of `fixtures/interaction/v1/vector-fit.kcad`'s local survey.
    const O: [f64; 2] = [-458_752.0, -4_390_912.0];
    /// Points from that tile's origin, to its corners.
    const POINTS: [[f64; 2]; 5] = [
        [-27_285.0, -27_285.0],
        [12.25, -40.5],
        [30_000.5, 1.0],
        [-5.0, 31_000.125],
        [32_767.0, -32_767.0],
    ];

    /// Whether two phases (in periods) are one modulo a whole period.
    fn same_phase(a: f64, b: f64) -> bool {
        let d = (a - b).rem_euclid(1.0);
        d < 1e-9 || 1.0 - d < 1e-9
    }

    fn from_anchor(p: [f64; 2]) -> [f64; 2] {
        [p[0] + O[0], p[1] + O[1]]
    }

    #[test]
    fn a_hatch_and_its_dashes_continue_from_their_tile() {
        let (angle, spacing, offset, dash_offset) = (0.6, 1.5, 0.25, 0.75);
        let dash = vec![2.0, 1.0, 0.5];
        let paint = FillPaintBatch::Hatch {
            color: [0.0; 4],
            angle,
            spacing,
            width: 0.1,
            offset,
            dash: Some(dash.clone()),
            dash_offset,
            stagger: 0.0,
            unit: Unit::World,
        };
        let FillPaintBatch::Hatch {
            offset: folded,
            dash_offset: dash_folded,
            ..
        } = fold(paint, O)
        else {
            panic!("a hatch stays a hatch");
        };
        let (c, s) = (cos(angle), sin(angle));
        // An odd pattern repeats twice: 7 m.
        let total = dash_period(&dash);
        assert_eq!(total, 7.0);
        for p in POINTS {
            let w = from_anchor(p);
            // Across the lines (`hatchFs`: dot(p, n) − offset over the spacing).
            assert!(same_phase(
                (-s * w[0] + c * w[1] - offset) / spacing,
                (-s * p[0] + c * p[1] - folded) / spacing
            ));
            // Along them (`dashCover`: dot(p, dir) + dash offset over the pattern).
            assert!(same_phase(
                (c * w[0] + s * w[1] + dash_offset) / total,
                (c * p[0] + s * p[1] + dash_folded) / total
            ));
        }
    }

    /// A staggered family (docs/adr/0186 §3): each line's dashes `stagger`
    /// further along than the line's before; the tile's line numbers start
    /// where its first line is, so its dash phase takes the lines before.
    #[test]
    fn a_staggered_hatch_continues_from_its_tile() {
        let (angle, spacing, offset, dash_offset, stagger) = (0.6, 1.5, 0.25, 0.75, 0.4);
        let dash = vec![2.0, 1.0, 0.5, 1.5];
        let paint = FillPaintBatch::Hatch {
            color: [0.0; 4],
            angle,
            spacing,
            width: 0.1,
            offset,
            dash: Some(dash.clone()),
            dash_offset,
            stagger,
            unit: Unit::World,
        };
        let FillPaintBatch::Hatch {
            offset: folded,
            dash_offset: dash_folded,
            ..
        } = fold(paint, O)
        else {
            panic!("a hatch stays a hatch");
        };
        let (c, s) = (cos(angle), sin(angle));
        let total = dash_period(&dash);
        // The shader's row: the nearest line, from the offset.
        let row = |q: [f64; 2], off: f64| ((-s * q[0] + c * q[1] - off) / spacing + 0.5).floor();
        for p in POINTS {
            let w = from_anchor(p);
            assert!(same_phase(
                (c * w[0] + s * w[1] - row(w, offset) * stagger + dash_offset) / total,
                (c * p[0] + s * p[1] - row(p, folded) * stagger + dash_folded) / total
            ));
        }
    }

    #[test]
    fn a_long_recipe_folds_against_its_full_float64_period_at_a_far_origin() {
        let dash = vec![2., 3., 4., 5., 6., 7., 8., 9., 23.];
        // Independent sum and odd-list repetition: 67 × 2, not the first 8.
        let total = 134.;
        let (angle, offset, phase, spacing, stagger) = (0.6, 0.25, 0.75, 1.5, 0.4);
        let paint = FillPaintBatch::Hatch {
            color: [0.; 4],
            angle,
            offset,
            spacing,
            stagger,
            width: 0.1,
            dash: Some(dash),
            dash_offset: phase,
            unit: Unit::World,
        };
        let FillPaintBatch::Hatch {
            offset: folded,
            dash_offset: shifted,
            ..
        } = fold(paint, O)
        else {
            unreachable!()
        };
        let (c, s) = (cos(angle), sin(angle));
        let row = |q: [f64; 2], off: f64| ((-s * q[0] + c * q[1] - off) / spacing + 0.5).floor();
        for p in POINTS {
            let w = from_anchor(p);
            assert!(same_phase(
                (c * w[0] + s * w[1] - row(w, offset) * stagger + phase) / total,
                (c * p[0] + s * p[1] - row(p, folded) * stagger + shifted) / total
            ));
        }
    }

    /// A gradient's frame moves with the tile: the same point, the same share.
    #[test]
    fn a_gradient_continues_from_its_tile() {
        let paint = FillPaintBatch::Gradient {
            color: [0.0; 4],
            color2: [1.0; 4],
            shape: 0,
            inverted: false,
            dir: 0.6,
            from: -4_390_000.0,
            to: -4_380_000.0,
            centre: [-458_000.0, -4_390_000.0],
            radius: 300.0,
        };
        let FillPaintBatch::Gradient {
            from, to, centre, ..
        } = fold(paint.clone(), O)
        else {
            panic!("a gradient stays a gradient");
        };
        let FillPaintBatch::Gradient {
            from: f0,
            to: t0,
            centre: c0,
            ..
        } = paint
        else {
            unreachable!()
        };
        let (c, s) = (cos(0.6), sin(0.6));
        for p in POINTS {
            let w = from_anchor(p);
            let t_far = (c * w[0] + s * w[1] - f0) / (t0 - f0);
            let t_near = (c * p[0] + s * p[1] - from) / (to - from);
            assert!((t_far - t_near).abs() < 1e-9);
            let d_far = ((w[0] - c0[0]).powi(2) + (w[1] - c0[1]).powi(2)).sqrt();
            let d_near = ((p[0] - centre[0]).powi(2) + (p[1] - centre[1]).powi(2)).sqrt();
            assert!((d_far - d_near).abs() < 1e-6);
        }
    }

    #[test]
    fn a_tile_and_a_staggered_pattern_continue_from_their_tile() {
        let (angle, size, offset) = (0.3, [5.0, 3.5], [0.4, -0.2]);
        let turned = |p: [f64; 2]| {
            let (c, s) = (cos(angle), sin(angle));
            [c * p[0] + s * p[1], -s * p[0] + c * p[1]]
        };
        let tile = FillPaintBatch::Tile {
            image: AtlasImage::Raster {
                key: "t".into(),
                url: String::new(),
                width: 1.0,
                height: 1.0,
            },
            size,
            angle,
            offset,
            opacity: 1.0,
            unit: Unit::World,
        };
        let FillPaintBatch::Tile { offset: folded, .. } = fold(tile, O) else {
            panic!("a tile stays a tile");
        };
        for p in POINTS {
            let (a, t) = (turned(from_anchor(p)), turned(p));
            for k in 0..2 {
                assert!(same_phase(
                    (a[k] - offset[k]) / size[k],
                    (t[k] - folded[k]) / size[k]
                ));
            }
        }
        let pattern = FillPaintBatch::Pattern {
            shape: "circle".into(),
            fill: None,
            stroke: None,
            stroke_width: 0.0,
            half: [0.5, 0.5],
            mark_offset: [0.0, 0.0],
            mark_rotation: 0.0,
            params: [0.0; 4],
            size,
            stagger: true,
            angle,
            offset,
            jitter: 0.0,
            coverage: 1.0,
            seed: 0.0,
            tint: 0.0,
            opacity: 1.0,
            unit: Unit::World,
        };
        let FillPaintBatch::Pattern { offset: folded, .. } = fold(pattern, O) else {
            panic!("a pattern stays a pattern");
        };
        // Staggered rows: two rows make the period, so a row keeps its kind.
        let period = [size[0], 2.0 * size[1]];
        for p in POINTS {
            let (a, t) = (turned(from_anchor(p)), turned(p));
            for k in 0..2 {
                assert!(same_phase(
                    (a[k] - offset[k]) / period[k],
                    (t[k] - folded[k]) / period[k]
                ));
            }
        }
    }

    #[test]
    fn screen_paints_and_the_anchor_s_tile_are_left_as_they_are() {
        let hatch = |unit| FillPaintBatch::Hatch {
            color: [0.0; 4],
            angle: 0.6,
            spacing: 1.5,
            width: 0.1,
            offset: 0.25,
            dash: None,
            dash_offset: 0.0,
            stagger: 0.0,
            unit,
        };
        assert_eq!(fold(hatch(Unit::Px), O), hatch(Unit::Px));
        assert_eq!(fold(hatch(Unit::World), [0.0, 0.0]), hatch(Unit::World));
        let solid = FillPaintBatch::Solid { color: [1.0; 4] };
        assert_eq!(fold(solid.clone(), O), solid);
    }
}
