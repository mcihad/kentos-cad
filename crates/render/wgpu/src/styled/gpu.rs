//! The styled layers on the GPU (the web's `webgpu/styledRenderer.ts`):
//! the six pipelines of the shared styled WGSL per sample count, the atlas
//! texture, and each layer's buffers: its batches' numbers in one vertex
//! high/low buffer pair and their style blocks in one uniform buffer read at a dynamic
//! offset, so a batch costs a bind and a draw, never a buffer of its own.
//!
//! A frame first decides what shows (scale range, view box, legibility) and
//! places its images in the atlas, writing moved rectangles into the style
//! blocks; then it only issues draw calls, switching pipelines when they change.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use kentos_native_style::batches::{
    BatchKind, FillPaintBatch, Picture, StyledBatch, StyledLayer, Unit,
};
use wgpu::util::DeviceExt;

use super::atlas::{Atlas, PAGE};
use super::picture::ImageSource;
use super::shader;

// The type's methods by topic (plan/bakim.md BK-40).
mod drawing;
mod preparing;
use super::uniform::{STYLE_BYTES, StyleBlock, StyledFrameUniform, style_block};

/// A styled layer to draw, with the id the renderer keeps its buffers by.
///
/// Its numbers (`StyledLayer::data`, `low`) are held apart from its batches (plan/render.md RM-19): a part made
/// [`on_gpu`](Self::on_gpu) lets them go once the GPU has them, so a large drawing's styled layers are not held twice,
/// on the CPU and on the GPU (the 453 534 objects of a city plan's NCZ held 644 MB of them on the CPU besides the GPU's
/// copy). A part a mask reads its markers' boxes from (docs/adr/0226 §3) is made [`new`](Self::new) and keeps them.
#[derive(Debug)]
pub struct StyledLayerPart {
    /// Unique per build: a layer the view has not drawn under this id is uploaded.
    pub id: u64,
    /// Its batches, pictures and counts; its numbers are in `numbers`.
    layer: StyledLayer,
    numbers: Mutex<Option<Numbers>>,
    /// Whether the GPU lets its numbers go once it has them.
    let_go: bool,
}

/// A styled layer's numbers: its batches' float32 values and their residuals (`StyledLayer::data`, `low`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Numbers {
    pub data: Vec<f32>,
    /// Indexed exactly like `data`; empty means zero.
    pub low: Vec<f32>,
}

impl StyledLayerPart {
    /// A part whose numbers stay on the CPU for as long as it lives.
    pub fn new(id: u64, layer: StyledLayer) -> Self {
        Self::made(id, layer, false)
    }

    /// A part whose numbers live on the GPU once a view uploaded them: the CPU lets them go then. A view keeps the
    /// buffers of such a part for as long as anyone else holds the part; one that has not got them says so
    /// (`FrameStats::parts_lost`) and the part is built again.
    ///
    /// Only a mask reads a part's numbers on the CPU while drawing (its source's markers' boxes, docs/adr/0226 §3): the
    /// app makes a mask's source [`new`](Self::new). Until 25 November every part with a marker kept them, a million
    /// markers 40 MB besides the GPU's copy (plan/render.md RM-19); a view meeting a mask's source without them (the
    /// mask set after the part was built) says so as above.
    pub fn on_gpu(id: u64, layer: StyledLayer) -> Self {
        Self::made(id, layer, true)
    }

    fn made(id: u64, mut layer: StyledLayer, let_go: bool) -> Self {
        let numbers = Numbers {
            data: std::mem::take(&mut layer.data),
            low: std::mem::take(&mut layer.low),
        };
        Self {
            id,
            layer,
            numbers: Mutex::new(Some(numbers)),
            let_go,
        }
    }

    pub fn batches(&self) -> &[StyledBatch] {
        &self.layer.batches
    }

    /// The pictures its build made (a heat map's, docs/adr/0213 §2.6).
    pub fn pictures(&self) -> &[Picture] {
        &self.layer.pictures
    }

    /// Dots of Nokta yoğunluğu left out over the layer's limit (docs/adr/0213 §2.4).
    pub fn dropped(&self) -> u64 {
        self.layer.dropped
    }

    /// Markers and waves left out over a path's limit (plan/render.md RM-11).
    pub fn markers_left(&self) -> u64 {
        self.layer.markers_left
    }

    pub fn waves_left(&self) -> u64 {
        self.layer.waves_left
    }

    /// Its numbers, while the CPU has them.
    pub fn numbers(&self) -> MutexGuard<'_, Option<Numbers>> {
        self.numbers.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the GPU lets its numbers go once a view has them (made [`on_gpu`](Self::on_gpu)).
    pub fn lets_numbers_go(&self) -> bool {
        self.let_go
    }

    /// Whether its numbers are on the GPU only: a view without its buffers cannot draw it.
    pub fn on_gpu_only(&self) -> bool {
        self.let_go && self.numbers().is_none()
    }

    /// The whole layer, with its numbers while the CPU has them (a test's, a measurement's).
    pub fn to_layer(&self) -> StyledLayer {
        let numbers = self.numbers().clone().unwrap_or_default();
        StyledLayer {
            data: numbers.data,
            low: numbers.low,
            ..self.layer.clone()
        }
    }

    /// After a view uploaded it: a part made `on_gpu` lets its numbers go.
    fn uploaded(&self) {
        if self.let_go {
            *self.numbers() = None;
        }
    }
}

/// The styled layers of a view, bottom first, and how many of the view's
/// plain parts are drawn beneath them (the grid; the highlights come after).
#[derive(Clone, Debug, Default)]
pub struct StyledScene {
    pub layers: Vec<Arc<StyledLayerPart>>,
    pub under: usize,
    /// The draw order as `(layer, batch)` pairs, when a large layer comes in
    /// parts whose batches interleave (the desktop's parts, drawn in the
    /// order of the layer built whole: `batches::merged_order`); none draws
    /// every layer's batches in turn.
    pub order: Option<Arc<Vec<(u32, u32)>>>,
    /// The document layers drawn into a picture of their own and composed
    /// (docs/adr/0226 §3, §4): each one's scene layers, in order, and how it
    /// meets the drawing. Layers not listed draw straight into it.
    pub compose: Vec<(Range<u32>, Arc<crate::compose::LayerComposeDraw>)>,
}

/// What a frame of styled layers needs.
#[derive(Clone, Copy, Debug)]
pub struct StyledFrame {
    /// Camera centre relative to the layers' origin, metres.
    pub center: [f64; 2],
    /// The layers' origin in the world (a cloud's nodes are placed in the world; docs/adr/0207 §6).
    pub origin: [f64; 2],
    /// Logical pixels per metre.
    pub scale: f64,
    /// Device pixels per logical pixel of the target drawn into.
    pub dpr: f64,
    /// The target's size in device pixels.
    pub size_px: [f32; 2],
    /// The screen scale 1:N at 96 dpi (the rules' scale ranges).
    pub scale_denominator: f64,
    /// The view's twist, radians (docs/adr/0285 §2); 0 with the north up.
    pub twist: f64,
    /// The map's system the layers were built in (docs/adr/0583 §3), the layers' origin its point: rasters and
    /// point clouds, which stay the project's, are moved onto it as they are drawn (docs/adr/0630).
    pub map: Option<&'static kentos_geometry_core::crs::map::MapProjection>,
}

/// The world box round a view of half size `hw` × `hh` (world units along the screen's axes)
/// about `center`, turned by `twist`: what may show in it.
fn view_box(center: [f64; 2], hw: f64, hh: f64, twist: f64) -> [f64; 4] {
    let (ex, ey) = if twist == 0.0 {
        (hw, hh)
    } else {
        let (s, c) = twist.sin_cos();
        let (s, c) = (s.abs(), c.abs());
        (hw * c + hh * s, hw * s + hh * c)
    };
    [
        center[0] - ex,
        center[1] - ey,
        center[0] + ex,
        center[1] + ey,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pipe {
    Stroke,
    Solid,
    Hatch,
    Pattern,
    Tile,
    Marker,
    Gradient,
    Image,
    Raster,
    Cloud,
    /// A block definition's strokes and solid areas drawn per insert (docs/adr/1063 §2).
    StrokeInstanced,
    SolidInstanced,
    /// A pattern tile's SVG marks from their triangles where its bitmap would be magnified (plan/render.md RM-11).
    TileVector,
}

struct Pipelines {
    stroke: wgpu::RenderPipeline,
    solid: wgpu::RenderPipeline,
    hatch: wgpu::RenderPipeline,
    pattern: wgpu::RenderPipeline,
    tile: wgpu::RenderPipeline,
    marker: wgpu::RenderPipeline,
    gradient: wgpu::RenderPipeline,
    image: wgpu::RenderPipeline,
    raster: wgpu::RenderPipeline,
    cloud: wgpu::RenderPipeline,
    stroke_instanced: wgpu::RenderPipeline,
    solid_instanced: wgpu::RenderPipeline,
    tile_vector: wgpu::RenderPipeline,
}

impl Pipelines {
    fn get(&self, p: Pipe) -> &wgpu::RenderPipeline {
        match p {
            Pipe::Stroke => &self.stroke,
            Pipe::Solid => &self.solid,
            Pipe::Hatch => &self.hatch,
            Pipe::Pattern => &self.pattern,
            Pipe::Tile => &self.tile,
            Pipe::Marker => &self.marker,
            Pipe::Gradient => &self.gradient,
            Pipe::Image => &self.image,
            Pipe::Raster => &self.raster,
            Pipe::Cloud => &self.cloud,
            Pipe::StrokeInstanced => &self.stroke_instanced,
            Pipe::SolidInstanced => &self.solid_instanced,
            Pipe::TileVector => &self.tile_vector,
        }
    }
}

/// A pattern tile drawn from its SVG marks' triangles (`vector_tiles.wgsl`, plan/render.md RM-11): the tile's area as
/// `tileFs` draws it, native only.
const TILE_VECTOR: StyledPipelineSpec = StyledPipelineSpec {
    name: "tile-vector",
    vertex: "areaVs",
    fragment: "tileVectorFs",
    vertex_count: None,
    blend: PREMULTIPLIED,
    buffer: AREA_BUFFER,
};

const STRAIGHT: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::SrcAlpha,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
};

const PREMULTIPLIED: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
};

const STROKE_ATTRIBUTES: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x2];
const AREA_ATTRIBUTES: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x2];
const MARKER_ATTRIBUTES: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32];
const RASTER_ATTRIBUTES: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x4];

/// `KENTOS_DIAG_ITEMS` (a measurement's, plan/render.md RM-10): whether a frame's drawn items are printed by kind.
fn diag_items_asked() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| std::env::var_os("KENTOS_DIAG_ITEMS").is_some())
}

/// A drawn batch's share by its kind, levels, instancing and size. An instanced batch's work is its definition's drawn
/// items times its instances (each insert draws them all), which `items` does not count.
fn parts_add(
    parts: &mut std::collections::BTreeMap<String, (u64, u32)>,
    g: &GpuBatch,
    b: &kentos_native_style::batches::StyledBatch,
    drawn: u64,
    floats: usize,
) {
    use kentos_native_style::batches::CURVE_LEVELS;
    let (work, how) = match &g.own {
        Some(p) => {
            let per = u64::from(p.per_item.max(1));
            let definition = if g.proxied {
                p.proxy.as_ref().map_or(0, |r| u64::from(r.end - r.start)) / per
            } else if let Some(lod) = &b.lod {
                lod.ranges(g.level)
                    .iter()
                    .map(|r| r.len() as u64)
                    .sum::<u64>()
                    / floats as u64
            } else {
                u64::from(p.vertices) / per
            };
            // The placements the view draws (docs/adr/9244), or all.
            let placed = g.placed_shown.as_ref().map_or(u64::from(p.count), |r| {
                r.iter().map(|r| u64::from(r.len() as u32)).sum()
            });
            (
                definition * placed,
                if g.proxied {
                    "örnekli vekil"
                } else {
                    "örnekli"
                },
            )
        }
        None => (drawn, ""),
    };
    let kind = match &b.kind {
        BatchKind::Stroke { dash: Some(_), .. } => "çizgi kesikli",
        BatchKind::Stroke { .. } => "çizgi",
        BatchKind::Fill {
            paint: FillPaintBatch::Solid { .. },
        } => "dolgu",
        BatchKind::Fill {
            paint: FillPaintBatch::Hatch { .. },
        } => "tarama",
        BatchKind::Fill { .. } => "dolgu (desen/resim)",
        BatchKind::Marker { .. } => "işaret",
    };
    let levels = match &b.lod {
        None => "düzeysiz".to_owned(),
        Some(l) => {
            let name = if l.ceilings[..] == CURVE_LEVELS[..] {
                "eğri"
            } else {
                "başka"
            };
            format!("{name} d{}", g.level)
        }
    };
    let size = if b.range.len() / floats < 1024 {
        "<1024"
    } else {
        "≥1024"
    };
    let e = parts
        .entry(format!("{kind} {how} | {levels} | {size}"))
        .or_insert((0, 0));
    e.0 += work;
    e.1 += 1;
}

/// Prints a frame's parts once for each total, the largest first.
fn print_items(parts: &std::collections::BTreeMap<String, (u64, u32)>, total: u64) {
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);
    if LAST.swap(total, std::sync::atomic::Ordering::Relaxed) == total {
        return;
    }
    let mut rows: Vec<_> = parts.iter().collect();
    rows.sort_by_key(|r| std::cmp::Reverse(r.1.0));
    let work: u64 = rows.iter().map(|r| r.1.0).sum();
    eprintln!("ÖĞELER sayılan {total}, iş (örnekliler tanım × örnek) {work}");
    for (key, (items, batches)) in rows.iter().take(24) {
        eprintln!("  {items:>9} {batches:>5} toplu  {key}");
    }
}

fn forced_level() -> Option<usize> {
    static LEVEL: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *LEVEL.get_or_init(|| {
        std::env::var("KENTOS_DIAG_LEVEL")
            .ok()
            .and_then(|v| v.parse().ok())
    })
}

/// Instances (strokes, marks, a block's placements) the draws were given since this was last read: a measurement's
/// count of what reached the GPU (plan/render.md F3).
pub static DRAWN_INSTANCES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Floats per stroke segment, fill vertex and marker (the contract's strides).
pub const STROKE_FLOATS: usize = 6;
pub const AREA_FLOATS: usize = 2;
pub const MARKER_FLOATS: usize = 5;
/// Floats per raster quad vertex: x, y from the batch's tile, u, v (docs/adr/0204 §5).
pub const RASTER_FLOATS: usize = 4;
/// Floats per instance of an instanced batch on the GPU (docs/adr/1063 §2): the linear part by columns, the
/// translation's high and low parts, the uniform scale and a zero.
const INSTANCE_GPU_FLOATS: usize = 10;

const INSTANCE_ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![2 => Float32x4, 3 => Float32x4, 4 => Float32x2];
const INSTANCE_BUFFER: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: (INSTANCE_GPU_FLOATS * 4) as u64,
    step_mode: wgpu::VertexStepMode::Instance,
    attributes: &INSTANCE_ATTRIBUTES,
};
/// An instanced definition's stroke segments, each repeated for its six corners.
const STROKE_MESH_BUFFER: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: (STROKE_FLOATS * 4) as u64,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &STROKE_ATTRIBUTES,
};

const STROKE_BUFFER: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: (STROKE_FLOATS * 4) as u64,
    step_mode: wgpu::VertexStepMode::Instance,
    attributes: &STROKE_ATTRIBUTES,
};
const AREA_BUFFER: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: (AREA_FLOATS * 4) as u64,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &AREA_ATTRIBUTES,
};
const MARKER_BUFFER: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: (MARKER_FLOATS * 4) as u64,
    step_mode: wgpu::VertexStepMode::Instance,
    attributes: &MARKER_ATTRIBUTES,
};
const RASTER_BUFFER: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: (RASTER_FLOATS * 4) as u64,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &RASTER_ATTRIBUTES,
};

/// A styled pipeline as the contract describes it (`styled.layout.json` → `pipelines`).
#[derive(Clone, Debug)]
pub struct StyledPipelineSpec {
    pub name: &'static str,
    pub vertex: &'static str,
    pub fragment: &'static str,
    /// Vertices per instance of an instanced pipeline.
    pub vertex_count: Option<u32>,
    pub blend: wgpu::BlendState,
    pub buffer: wgpu::VertexBufferLayout<'static>,
}

impl StyledPipelineSpec {
    /// Optional version-10 low-part stream. Legacy entry points remain usable by other backends.
    pub fn precision(&self) -> Option<(&'static str, wgpu::VertexBufferLayout<'static>)> {
        const STROKE: [wgpu::VertexAttribute; 1] = [wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x4,
            offset: 0,
            shader_location: 2,
        }];
        const MARKER: [wgpu::VertexAttribute; 1] = [wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x2,
            offset: 0,
            shader_location: 2,
        }];
        const AREA: [wgpu::VertexAttribute; 1] = [wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x2,
            offset: 0,
            shader_location: 1,
        }];
        let (vertex, attributes) = match self.vertex {
            "strokeVs" => ("strokeVsPrecise", &STROKE[..]),
            "markerVs" => ("markerVsPrecise", &MARKER[..]),
            "areaVs" => ("areaVsPrecise", &AREA[..]),
            _ => return None,
        };
        Some((
            vertex,
            wgpu::VertexBufferLayout {
                attributes,
                ..self.buffer.clone()
            },
        ))
    }
}

/// The contract's pipelines, in its order: stroke, solid, hatch, pattern, tile, marker, gradient, image, raster, cloud.
pub const STYLED_PIPELINES: [StyledPipelineSpec; 10] = [
    StyledPipelineSpec {
        name: "stroke",
        vertex: "strokeVs",
        fragment: "strokeFs",
        vertex_count: Some(6),
        blend: STRAIGHT,
        buffer: STROKE_BUFFER,
    },
    StyledPipelineSpec {
        name: "solid",
        vertex: "areaVs",
        fragment: "solidFs",
        vertex_count: None,
        blend: STRAIGHT,
        buffer: AREA_BUFFER,
    },
    StyledPipelineSpec {
        name: "hatch",
        vertex: "areaVs",
        fragment: "hatchFs",
        vertex_count: None,
        blend: STRAIGHT,
        buffer: AREA_BUFFER,
    },
    StyledPipelineSpec {
        name: "pattern",
        vertex: "areaVs",
        fragment: "patternFs",
        vertex_count: None,
        blend: PREMULTIPLIED,
        buffer: AREA_BUFFER,
    },
    StyledPipelineSpec {
        name: "tile",
        vertex: "areaVs",
        fragment: "tileFs",
        vertex_count: None,
        blend: PREMULTIPLIED,
        buffer: AREA_BUFFER,
    },
    StyledPipelineSpec {
        name: "marker",
        vertex: "markerVs",
        fragment: "markerFs",
        vertex_count: Some(6),
        blend: PREMULTIPLIED,
        buffer: MARKER_BUFFER,
    },
    StyledPipelineSpec {
        name: "gradient",
        vertex: "areaVs",
        fragment: "gradientFs",
        vertex_count: None,
        blend: STRAIGHT,
        buffer: AREA_BUFFER,
    },
    StyledPipelineSpec {
        name: "image",
        vertex: "areaVs",
        fragment: "imageFs",
        vertex_count: None,
        blend: PREMULTIPLIED,
        buffer: AREA_BUFFER,
    },
    StyledPipelineSpec {
        name: "raster",
        vertex: "rasterVs",
        fragment: "rasterFs",
        vertex_count: None,
        blend: PREMULTIPLIED,
        buffer: RASTER_BUFFER,
    },
    StyledPipelineSpec {
        name: "cloud",
        vertex: "areaVs",
        fragment: "cloudFs",
        vertex_count: None,
        blend: PREMULTIPLIED,
        buffer: AREA_BUFFER,
    },
];

/// The styled pipelines, layouts and atlas of one device.
pub struct StyledGpu {
    format: wgpu::TextureFormat,
    module: wgpu::ShaderModule,
    pub(crate) frame_layout: wgpu::BindGroupLayout,
    style_layout: wgpu::BindGroupLayout,
    layout: wgpu::PipelineLayout,
    pipelines: HashMap<u32, Pipelines>,
    texture: wgpu::Texture,
    atlas_view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    pub(crate) atlas: Atlas,
    /// The drawing's pictures (docs/adr/0192 §3).
    pictures: super::pictures::PictureTextures,
    /// The rasters' tiles (docs/adr/0204 §5).
    rasters: super::raster_tiles::RasterAtlas,
    /// The point clouds' nodes and pictures (docs/adr/0207 §6).
    points: super::points::PointsGpu,
    /// Map services' tile meshes (docs/adr/0208 §3).
    meshes: super::service_tiles::Meshes,
    /// The device's alignment of dynamic uniform offsets.
    align: u64,
    /// Colours are sRGB-encoded as written; an sRGB target would encode them twice.
    srgb_target: bool,
}

impl std::fmt::Debug for StyledGpu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StyledGpu")
            .field("format", &self.format)
            .field("samples", &self.pipelines.keys().collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

impl StyledGpu {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> StyledGpu {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kentos.styled"),
            source: wgpu::ShaderSource::Wgsl(shader::source().into()),
        });
        let uniform = |size: u64, dynamic: bool| wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: dynamic,
                min_binding_size: wgpu::BufferSize::new(size),
            },
            count: None,
        };
        // Group 0: the frame and the atlas, as the contract's version 2 binds them
        // (Iced's device takes two groups). Group 1: the batch's style.
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kentos.styled.frame"),
            entries: &[
                uniform(std::mem::size_of::<StyledFrameUniform>() as u64, false),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let style_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kentos.styled.style"),
            entries: &[
                uniform(STYLE_BYTES as u64, true),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(4),
                    },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kentos.styled"),
            bind_group_layouts: &[&frame_layout, &style_layout],
            push_constant_ranges: &[],
        });
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kentos.styled.atlas"),
            size: wgpu::Extent3d {
                width: PAGE,
                height: PAGE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("kentos.styled.atlas"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..wgpu::SamplerDescriptor::default()
        });
        let atlas_view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        // Blocks sit at multiples of the device's dynamic offset alignment.
        let min_align = u64::from(device.limits().min_uniform_buffer_offset_alignment).max(16);
        let align = (STYLE_BYTES as u64).next_multiple_of(min_align);
        StyledGpu {
            pictures: super::pictures::PictureTextures::new(device),
            rasters: super::raster_tiles::RasterAtlas::new(device),
            points: super::points::PointsGpu::new(device, format.is_srgb()),
            meshes: super::service_tiles::Meshes::default(),
            format,
            module,
            frame_layout,
            style_layout,
            layout,
            pipelines: HashMap::new(),
            texture,
            atlas_view,
            sampler,
            atlas: Atlas::new(),
            align,
            srgb_target: format.is_srgb(),
        }
    }

    /// The pipelines for `samples` per pixel, made the first time that count draws.
    fn pipelines(&mut self, device: &wgpu::Device, samples: u32) -> &Pipelines {
        let (module, layout) = (&self.module, &self.layout);
        // The one-sample float picture's set (docs/adr/9246), or the target's at its samples.
        let (count, format) = match samples {
            FLOAT_PICTURE => (1, FLOAT_PICTURE_FORMAT),
            n => (n, self.format),
        };
        self.pipelines.entry(samples).or_insert_with(|| {
            // A view of one sample a pixel draws a stroke's quad a twentieth of a pixel past its smoothing (docs/adr/9250):
            // nothing of it is drawn on samples, so no other quad has to match it. The picture's samples and the
            // stretches laid over them keep three quarters (docs/adr/9247).
            let margin: &[(&str, f64)] = if samples == 1 {
                &[("strokeMargin", super::shader::ONE_SAMPLE_VIEW_MARGIN)]
            } else {
                &[]
            };
            // A pipeline of a spec; a stroke's quad drawn as a strip of four corners (docs/adr/9247).
            // The strip's stage reads the low halves, as the stroke's precise stage does (the stroke's spec always has
            // one, so `corners` holds); a spec without them keeps its own list.
            let pipe_as = |spec: &StyledPipelineSpec, strip: Option<&'static str>| {
                let mut buffers = vec![spec.buffer.clone()];
                let (vertex, strip) = if let Some((vertex, low)) = spec.precision() {
                    buffers.push(low);
                    (strip.unwrap_or(vertex), strip)
                } else {
                    (spec.vertex, None)
                };
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(spec.name),
                    layout: Some(layout),
                    vertex: wgpu::VertexState {
                        module,
                        entry_point: Some(vertex),
                        compilation_options: wgpu::PipelineCompilationOptions {
                            constants: if strip.is_some() { margin } else { &[] },
                            ..wgpu::PipelineCompilationOptions::default()
                        },
                        buffers: &buffers,
                    },
                    primitive: wgpu::PrimitiveState {
                        topology: if strip.is_some() {
                            wgpu::PrimitiveTopology::TriangleStrip
                        } else {
                            wgpu::PrimitiveTopology::TriangleList
                        },
                        cull_mode: None,
                        ..wgpu::PrimitiveState::default()
                    },
                    depth_stencil: None,
                    multisample: wgpu::MultisampleState {
                        count,
                        ..wgpu::MultisampleState::default()
                    },
                    fragment: Some(wgpu::FragmentState {
                        module,
                        entry_point: Some(spec.fragment),
                        compilation_options: wgpu::PipelineCompilationOptions::default(),
                        targets: &[Some(wgpu::ColorTargetState {
                            format,
                            blend: Some(spec.blend),
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                    }),
                    multiview: None,
                    cache: None,
                })
            };
            let pipe = |spec: &StyledPipelineSpec| pipe_as(spec, None);
            let [
                stroke,
                solid,
                hatch,
                pattern,
                tile,
                marker,
                gradient,
                image,
                raster,
                cloud,
            ] = &STYLED_PIPELINES;
            let instanced = |name: &'static str,
                             vertex: &'static str,
                             fragment: &'static str,
                             mesh: wgpu::VertexBufferLayout<'static>| {
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(name),
                    layout: Some(layout),
                    vertex: wgpu::VertexState {
                        module,
                        entry_point: Some(vertex),
                        compilation_options: wgpu::PipelineCompilationOptions {
                            constants: if vertex == "strokeVsInstanced" {
                                margin
                            } else {
                                &[]
                            },
                            ..wgpu::PipelineCompilationOptions::default()
                        },
                        buffers: &[mesh, INSTANCE_BUFFER],
                    },
                    primitive: wgpu::PrimitiveState {
                        topology: wgpu::PrimitiveTopology::TriangleList,
                        cull_mode: None,
                        ..wgpu::PrimitiveState::default()
                    },
                    depth_stencil: None,
                    multisample: wgpu::MultisampleState {
                        count,
                        ..wgpu::MultisampleState::default()
                    },
                    fragment: Some(wgpu::FragmentState {
                        module,
                        entry_point: Some(fragment),
                        compilation_options: wgpu::PipelineCompilationOptions::default(),
                        targets: &[Some(wgpu::ColorTargetState {
                            format,
                            blend: Some(STRAIGHT),
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                    }),
                    multiview: None,
                    cache: None,
                })
            };
            Pipelines {
                stroke_instanced: instanced(
                    "stroke-instanced",
                    "strokeVsInstanced",
                    "strokeFs",
                    STROKE_MESH_BUFFER,
                ),
                solid_instanced: instanced(
                    "solid-instanced",
                    "areaVsInstanced",
                    "solidFs",
                    AREA_BUFFER,
                ),
                tile_vector: pipe(&TILE_VECTOR),
                stroke: pipe_as(stroke, Some(STROKE_STRIP)),
                solid: pipe(solid),
                hatch: pipe(hatch),
                pattern: pipe(pattern),
                tile: pipe(tile),
                marker: pipe(marker),
                gradient: pipe(gradient),
                image: pipe(image),
                raster: pipe(raster),
                cloud: pipe(cloud),
            }
        })
    }

    /// Makes the pipelines of a sample count ahead of drawing (a pass cannot make them).
    pub fn ensure(&mut self, device: &wgpu::Device, samples: u32) {
        let _ = self.pipelines(device, samples);
    }

    /// A style block as the target takes its colours.
    fn block(&self, b: &kentos_native_style::StyledBatch) -> StyleBlock {
        let mut block = style_block(b);
        if self.srgb_target {
            // Only on a gamma-correct surface (Iced picks a plain one, as the web's canvas is).
            for c in [0usize, 4] {
                for v in &mut block.f[c..c + 3] {
                    *v = srgb_to_linear(*v);
                }
            }
        }
        block
    }
}

/// Vector tiles kept on the GPU at most before those not drawn lately go.
const VECTOR_LAYERS: usize = 384;

/// A frame's uniform: the camera centre in two float32 parts (docs/adr/0157
/// §2), so the shader takes it from each batch's tile without losing digits.
pub(crate) fn frame_uniform(frame: &StyledFrame) -> StyledFrameUniform {
    let hi = [frame.center[0] as f32, frame.center[1] as f32];
    StyledFrameUniform {
        offset: hi,
        offset_lo: [
            (frame.center[0] - f64::from(hi[0])) as f32,
            (frame.center[1] - f64::from(hi[1])) as f32,
        ],
        scale: [
            (2.0 * frame.scale / f64::from(frame.size_px[0].max(1.0)) * frame.dpr) as f32,
            (2.0 * frame.scale / f64::from(frame.size_px[1].max(1.0)) * frame.dpr) as f32,
        ],
        px_per_m: (frame.scale * frame.dpr) as f32,
        dpr: frame.dpr as f32,
        viewport: frame.size_px,
        twist: if frame.twist == 0.0 {
            [0.0, 0.0]
        } else {
            let (s, c) = frame.twist.sin_cos();
            [(c - 1.0) as f32, s as f32]
        },
    }
}

/// A frame uniform's buffer and its bind group, the atlas beside it.
fn frame_binding(
    device: &wgpu::Device,
    gpu: &StyledGpu,
    label: &'static str,
) -> (wgpu::Buffer, wgpu::BindGroup) {
    let frame = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: std::mem::size_of::<StyledFrameUniform>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout: &gpu.frame_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: frame.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&gpu.atlas_view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&gpu.sampler),
            },
        ],
    });
    (frame, bind)
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// An instanced batch's own buffers (docs/adr/1063 §2).
struct Placed {
    mesh: wgpu::Buffer,
    instances: wgpu::Buffer,
    /// Its definition's vertices (six a stroke segment, one an area's corner), and vertices per item of the core's.
    vertices: u32,
    per_item: u32,
    /// Its definition's far proxy's vertices, after the definition's own (docs/adr/1065 §2).
    proxy: Option<Range<u32>>,
    count: u32,
    bytes: u64,
}

struct GpuBatch {
    /// An instanced batch's buffers (docs/adr/1063 §2); none for one drawn from the layer's buffer.
    own: Option<Placed>,
    /// Its curves' detail level this frame (docs/adr/1063 §3).
    level: usize,
    /// An instanced batch whose definition this frame draws as its far proxy (docs/adr/1065 §2).
    proxied: bool,
    /// A raster's paint (docs/adr/0204 §5): its tiles in view are drawn instead of its frame.
    raster: Option<super::raster_tiles::RasterPaint>,
    /// A map service's paint (docs/adr/0208 §3, §9): its picture tiles are
    /// drawn as the raster's quads, its vector tiles' layers in `vector`.
    service: Option<super::service_tiles::ServicePaint>,
    /// The vector tiles this frame draws for the service, by their layers' ids.
    vector: Vec<u64>,
    /// A cloud's paint (docs/adr/0207 §6): its picture is shown over its plan.
    cloud: Option<super::points::CloudPaint>,
    /// The vertices of the view's raster quads this frame's tiles take.
    quads: Range<u32>,
    /// A picture's key (docs/adr/0192 §3): its texture is bound in group 0 for it.
    picture: Option<String>,
    pipe: Pipe,
    /// Bytes of the layer's vertex buffer this batch draws.
    bytes: Range<u64>,
    /// Vertices (fills) or instances (strokes, markers).
    count: u32,
    instanced: bool,
    block: StyleBlock,
    pattern_page: usize,
    /// A pattern tile with its SVG marks' program in its page (plan/render.md RM-11): the scale past which it draws
    /// from the program, not its bitmap (`vector_tiles::switch`).
    vectors: Option<f64>,
    /// The numbers this frame's view draws (from the batch's first), when the batch has cells (plan/render.md RM-08):
    /// its level's ranges cut to the cells the view meets. None: its level's ranges whole.
    shown: Option<Vec<Range<usize>>>,
    /// An instanced batch's placements this frame's view draws, when they have cells (docs/adr/9244): runs in their
    /// order. None: all of them.
    placed_shown: Option<Vec<Range<u32>>>,
    /// Its block's offset in the layer's uniform buffer.
    offset: u32,
    visible: bool,
    /// The atlas generation and rectangle last written into its block.
    placed: Option<(u64, [f32; 4])>,
}

/// The pipeline set (`samples` 0) that draws into the one-sample float picture (docs/adr/9246): a stretch of strokes
/// and marks gathered there in half floats and laid over, so a stroke alone over the drawing gives the pixel it gives on
/// the picture's samples (an 8-bit picture between rounded its premultiplied colour and its alpha apart).
pub const FLOAT_PICTURE: u32 = 0;
/// The one-sample float picture's format.
pub const FLOAT_PICTURE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// The stroke's vertex stage drawn as a strip of four corners (`strip.wgsl`, docs/adr/9247).
const STROKE_STRIP: &str = "strokeVsStrip";

/// Vertices an instance of a pipe draws: a stroke's quad as a strip of four (docs/adr/9247), a marker's as a list of
/// six.
fn corners(pipe: Pipe) -> u32 {
    if matches!(pipe, Pipe::Stroke) { 4 } else { 6 }
}

/// Items a stretch of strokes and marks draws at least to be drawn one sample a pixel and laid over (docs/adr/9246): a
/// lay-over costs about a millisecond on an integrated GPU (a pass broken, a picture cleared and laid over), a million
/// strokes some thirty less than on four samples.
pub const SINGLE_FROM: u64 = 100_000;

/// `KENTOS_DIAG_NO_SINGLE` (a measurement's, docs/adr/9246): every stretch drawn on the picture's samples.
fn no_single_asked() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| std::env::var_os("KENTOS_DIAG_NO_SINGLE").is_some())
}

/// Whether a batch gives every sample of a pixel it draws the same colour (docs/adr/9246): a line, a marker or a block's
/// lines, whose edges their shaders smooth and whose quads reach a pixel past them (each sample of a pixel they draw
/// inside the quad), and no effect of its own. Drawn one sample a pixel and laid over, it is the same picture; a fill's
/// edge is smoothed by the samples themselves.
fn whole_pixels(g: &GpuBatch, b: &StyledBatch) -> bool {
    matches!(g.pipe, Pipe::Stroke | Pipe::Marker | Pipe::StrokeInstanced)
        && (b.group == 0 || b.effect.is_none())
}

/// The items a drawn batch's draws take: its shown or level ranges' items, an instanced batch's definition times its
/// placements drawn.
fn work(g: &GpuBatch, b: &StyledBatch) -> u64 {
    if let Some(p) = &g.own {
        let placements: u64 = g.placed_shown.as_ref().map_or(u64::from(p.count), |r| {
            r.iter().map(|r| u64::from(r.end - r.start)).sum()
        });
        return u64::from(p.vertices / p.per_item.max(1)) * placements;
    }
    let floats = match b.kind {
        BatchKind::Stroke { .. } => STROKE_FLOATS,
        BatchKind::Marker { .. } => MARKER_FLOATS,
        _ => AREA_FLOATS,
    };
    match (&g.shown, &b.lod) {
        (Some(shown), _) => shown.iter().map(|r| (r.len() / floats) as u64).sum(),
        (None, Some(lod)) => lod
            .ranges(g.level)
            .iter()
            .map(|r| (r.len() / floats) as u64)
            .sum(),
        _ => u64::from(g.count),
    }
}

/// The numbers a view (`view` from the layers' origin, `px_per_m` device px a metre) draws of a batch with cells
/// (cells.rs, plan/render.md RM-08), from the batch's first: its level's ranges, each cut to the cells the view meets.
/// None for a batch without cells: its level's ranges whole.
fn culled(
    b: &StyledBatch,
    cells: Option<&kentos_native_style::cells::Cells>,
    level: usize,
    view: [f64; 4],
    px_per_m: f64,
    dpr: f64,
) -> Option<Vec<Range<usize>>> {
    let cells = cells?;
    // An instanced batch's cells are its placements' (`placed_in`); its definition is drawn whole for each.
    if b.instances.is_some() {
        return None;
    }
    let reach = cell_reach(b, px_per_m, dpr);
    let ranges: Vec<Range<usize>> = match &b.lod {
        Some(lod) => lod
            .ranges(level)
            .into_iter()
            .filter(|r| !r.is_empty())
            .collect(),
        None => std::iter::once(0..b.range.len()).collect(),
    };
    let mut out = Vec::new();
    for r in ranges {
        match cells.parts.iter().find(|p| p.range == r) {
            Some(p) => out.extend(p.ranges_in(view, reach).into_iter().map(|q| {
                r.start + q.start as usize * p.floats..r.start + q.end as usize * p.floats
            })),
            None => out.push(r),
        }
    }
    Some(out)
}

/// How far past its cells' boxes a batch's items draw, metres: the batch's reach, and what a line's quad spreads past
/// its width (stroke.wgsl: half its blur, a pixel's smoothing, its thinnest half pixel). Every frame meets cells at the
/// view's edge, so a cell just outside the view whose items' edges reach into it is drawn. Far out, the batch's own
/// reach (its width and a unit) is under a pixel.
fn cell_reach(b: &StyledBatch, px_per_m: f64, dpr: f64) -> f64 {
    let to_m = |v: f64, unit: Unit| match unit {
        Unit::World => v,
        Unit::Px => v * dpr / px_per_m,
    };
    let blur = match &b.kind {
        BatchKind::Stroke { blur, unit, .. } => 0.5 * to_m(*blur, *unit),
        _ => 0.0,
    };
    to_m(b.reach, b.reach_unit) + blur + 2.0 / px_per_m.max(1e-12)
}

/// The placements a view (`view` from the layers' origin) draws of an instanced batch whose placements have cells
/// (cells.rs, docs/adr/9244): runs in their order. None: all of them.
fn placed_in(
    b: &StyledBatch,
    cells: Option<&kentos_native_style::cells::Cells>,
    view: [f64; 4],
    px_per_m: f64,
    dpr: f64,
) -> Option<Vec<Range<u32>>> {
    let inst = b.instances.as_ref()?;
    let part = cells?.parts.iter().find(|p| p.range.start == inst.mesh)?;
    Some(part.ranges_in(view, cell_reach(b, px_per_m, dpr)))
}

impl GpuBatch {
    /// Whether this pattern tile draws from its marks' program at `px_per_m` device pixels a metre: past the scale where
    /// its bitmap would be magnified (`vector_tiles::switch`), as a symbol's vectors take over (`svg_marks`).
    fn vector_tile(&self, px_per_m: f64) -> bool {
        self.vectors
            .is_some_and(|s| s * px_per_m > kentos_native_style::svg_marks::VECTORS_FROM_PX)
    }
}

/// A styled layer on the GPU.
pub struct GpuLayer {
    id: u64,
    source: Arc<StyledLayerPart>,
    vertex: Option<wgpu::Buffer>,
    low: Option<wgpu::Buffer>,
    styles: wgpu::Buffer,
    bind: Vec<wgpu::BindGroup>,
    batches: Vec<GpuBatch>,
    bytes: u64,
    /// Met without its numbers (they were on the GPU only, in buffers this view no longer had): drawn as nothing.
    lost: bool,
}

/// A view's styled state: its frame uniform and its layers on the GPU.
pub struct ViewStyled {
    frame: wgpu::Buffer,
    frame_bind: wgpu::BindGroup,
    /// What `frame` holds.
    uniform: StyledFrameUniform,
    /// The view's twist, radians, as the last prepared frame has it (docs/adr/0285 §2).
    twist: f64,
    pub(crate) layers: Vec<GpuLayer>,
    /// Layers whose numbers are on the GPU only, not in the last frame's scene but still held by the app (a hidden
    /// layer, the drawing under the deep view): their buffers are their only numbers, kept until the app lets go.
    parked: HashMap<u64, GpuLayer>,
    /// The last frame met a part whose numbers were on the GPU only, in buffers this view no longer had: the app
    /// builds it again (`FrameStats::parts_lost`).
    pub(crate) lost: bool,
    /// How many of the view's plain parts draw beneath the styled layers.
    pub under: usize,
    /// The scene's draw order, when it has one (`StyledScene::order`).
    order: Option<Arc<Vec<(u32, u32)>>>,
    /// The draw order as `(layer, batch)` pairs, made each frame.
    pub(crate) seq: Vec<(u32, u32)>,
    /// The scene's compositions (`StyledScene::compose`).
    pub(crate) compose: Vec<(Range<u32>, Arc<crate::compose::LayerComposeDraw>)>,
    /// Büyüteç's frame uniform and what it sees: its box, device pixels per
    /// metre and pixel ratio (docs/adr/0181 §5).
    lens: Option<(wgpu::Buffer, wgpu::BindGroup)>,
    lens_view: Option<([f64; 4], f64, f64)>,
    /// Each drawn picture bound with the frame uniform, and with the lens's.
    pictures: HashMap<String, (Arc<wgpu::TextureView>, wgpu::BindGroup)>,
    /// Counts the pictures' textures made again (a linked picture read again, docs/adr/0350 §3): in the key, so a kept
    /// picture is drawn again with them.
    pictures_rev: u64,
    lens_pictures: HashMap<String, (Arc<wgpu::TextureView>, wgpu::BindGroup)>,
    /// The rasters' quads this frame and their buffer; the raster atlas bound
    /// with the frame uniform and with the lens's (docs/adr/0204 §5).
    quads: super::raster_tiles::RasterQuads,
    quad_buffer: Option<wgpu::Buffer>,
    raster_binds: Option<super::raster_tiles::RasterBinds>,
    lens_raster_binds: Option<super::raster_tiles::RasterBinds>,
    /// The clouds' pictures by their paint's key, each bound with the frame
    /// uniform; a count of their drawing, for the kept picture (docs/adr/0207 §6).
    cloud_targets: HashMap<String, super::points::CloudTarget>,
    cloud_binds: HashMap<String, (Arc<wgpu::TextureView>, wgpu::BindGroup)>,
    cloud_rev: u64,
    /// The services' vector tiles on the GPU by their layers' ids, each with
    /// the frame it was last drawn in (docs/adr/0208 §9).
    vector_layers: HashMap<u64, (GpuLayer, u64)>,
    vector_frame: u64,
}

impl ViewStyled {
    pub fn new(device: &wgpu::Device, gpu: &StyledGpu) -> ViewStyled {
        let (frame, frame_bind) = frame_binding(device, gpu, "kentos.styled.frame");
        ViewStyled {
            frame,
            frame_bind,
            uniform: StyledFrameUniform::default(),
            twist: 0.0,
            layers: Vec::new(),
            parked: HashMap::new(),
            lost: false,
            under: 0,
            order: None,
            seq: Vec::new(),
            compose: Vec::new(),
            lens: None,
            lens_view: None,
            pictures: HashMap::new(),
            pictures_rev: 0,
            lens_pictures: HashMap::new(),
            quads: Default::default(),
            quad_buffer: None,
            raster_binds: None,
            lens_raster_binds: None,
            cloud_targets: HashMap::new(),
            cloud_binds: HashMap::new(),
            cloud_rev: 0,
            vector_layers: HashMap::new(),
            vector_frame: 0,
        }
    }

    /// What the last prepared frame of these layers draws: the layers, the
    /// batches shown and their images' places, the frame. The same key, the
    /// same pixels (a kept picture, renderer.rs).
    pub(crate) fn key(&self, hasher: &mut impl Hasher) {
        self.under.hash(hasher);
        self.order.as_deref().hash(hasher);
        self.pictures_rev.hash(hasher);
        // The compositions and their masks' labels (docs/adr/0226 §3, §4).
        for (range, c) in &self.compose {
            range.hash(hasher);
            c.hash_into(hasher);
        }
        bytemuck::bytes_of(&self.uniform).hash(hasher);
        // The rasters' tiles drawn and where they sit in the atlas (docs/adr/0204 §5).
        for f in &self.quads.data {
            f.to_bits().hash(hasher);
        }
        // A cloud's picture is drawn again each frame it shows (docs/adr/0207 §6).
        if !self.cloud_targets.is_empty() {
            self.cloud_rev.hash(hasher);
        }
        for layer in &self.layers {
            layer.id.hash(hasher);
            for b in &layer.batches {
                b.visible.hash(hasher);
                if let Some((generation, uv)) = b.placed {
                    generation.hash(hasher);
                    uv.map(f32::to_bits).hash(hasher);
                }
                // A service's vector tiles drawn, and what of each shows (docs/adr/0208 §9).
                for id in &b.vector {
                    id.hash(hasher);
                    if let Some((tile, _)) = self.vector_layers.get(id) {
                        for g in &tile.batches {
                            g.visible.hash(hasher);
                            if let Some((generation, uv)) = g.placed {
                                generation.hash(hasher);
                                uv.map(f32::to_bits).hash(hasher);
                            }
                        }
                    }
                }
            }
        }
    }

    /// What the view shows but for the camera's place (docs/adr/1067 §2), into `hasher`: its key without the camera's
    /// centre or which batches the view's box meets; false (nothing hashed of note) when a moved picture of it would
    /// not be its picture at another place: a raster's or a service's tiles (they are fetched for the view), a cloud
    /// (drawn for the camera), effect groups (composed), or a pattern or hatch laid on the screen.
    pub(crate) fn shift_key(&self, hasher: &mut impl Hasher) -> bool {
        self.content_key(hasher, true)
    }

    /// Whether a picture of these layers may be zoomed while the wheel turns (docs/adr/1068), and the frame's part of
    /// its key: [`Self::shift_key`]'s refusals, without what is built again for a new scale (the scale, the layers'
    /// builds, the labels' places); the host's drawing key says the rest.
    pub(crate) fn zoom_key(&self, hasher: &mut impl Hasher) -> bool {
        self.content_key(hasher, false)
    }

    fn content_key(&self, hasher: &mut impl Hasher, scale: bool) -> bool {
        if !self.cloud_targets.is_empty() || !self.compose.is_empty() || !self.quads.data.is_empty()
        {
            return false;
        }
        self.under.hash(hasher);
        let u = &self.uniform;
        if scale {
            self.order.as_deref().hash(hasher);
            self.pictures_rev.hash(hasher);
            u.px_per_m.to_bits().hash(hasher);
        }
        (
            u.dpr.to_bits(),
            u.viewport.map(f32::to_bits),
            u.twist.map(f32::to_bits),
        )
            .hash(hasher);
        for layer in &self.layers {
            if scale {
                layer.id.hash(hasher);
            }
            for b in &layer.batches {
                let on_screen =
                    matches!(b.pipe, Pipe::Hatch | Pipe::Pattern | Pipe::Tile) && b.block.u[0] == 1;
                if !b.vector.is_empty()
                    || b.raster.is_some()
                    || b.service.is_some()
                    || b.cloud.is_some()
                    || on_screen
                {
                    return false;
                }
                if let Some((generation, uv)) = b.placed.filter(|_| scale) {
                    generation.hash(hasher);
                    uv.map(f32::to_bits).hash(hasher);
                }
            }
        }
        true
    }

    /// What the composer needs of a batch of the draw order (docs/adr/0226 §2): whether
    /// it draws this frame, its symbol level, and its effect group's effects (none: no group).
    pub(crate) fn batch_facts(
        &self,
        l: u32,
        b: u32,
    ) -> Option<(
        bool,
        f64,
        Option<&Arc<kentos_native_style::batches::Effect>>,
    )> {
        let layer = self.layers.get(l as usize)?;
        let g = layer.batches.get(b as usize)?;
        let source = layer.source.layer.batches.get(b as usize)?;
        let drawn = g.visible && (g.count > 0 || !g.quads.is_empty() || !g.vector.is_empty());
        let effect = if source.group > 0 {
            source.effect.as_ref()
        } else {
            None
        };
        Some((drawn, source.level, effect))
    }

    /// The boxes of the markers the scene layers `layers` draw this frame, as the
    /// marker shader places them (`markerVs`), grown by `grow` device pixels: a mask's
    /// shapes (docs/adr/0226 §3). Each box: its middle and half size in the target's
    /// pixels from its top left, the cosine and sine of its turn as the screen turns
    /// and its growth.
    pub(crate) fn marker_boxes(&self, layers: Range<u32>, grow: f32, out: &mut Vec<[f32; 7]>) {
        use kentos_native_style::batches::{BatchKind, MarkerLook, Unit};
        let u = &self.uniform;
        let (px_per_m, dpr) = (f64::from(u.px_per_m), f64::from(u.dpr));
        let centre = [
            f64::from(u.offset[0]) + f64::from(u.offset_lo[0]),
            f64::from(u.offset[1]) + f64::from(u.offset_lo[1]),
        ];
        let (vw, vh) = (f64::from(u.viewport[0]), f64::from(u.viewport[1]));
        let twist = self.twist;
        let (ts, tc) = twist.sin_cos();
        for layer in self
            .layers
            .get(layers.start as usize..layers.end as usize)
            .unwrap_or(&[])
        {
            // A part with markers keeps its numbers on the CPU (`StyledLayerPart::on_gpu`).
            let held = layer.source.numbers();
            let Some(numbers) = held.as_ref() else {
                continue;
            };
            let (data, lows) = (&numbers.data, &numbers.low);
            for (g, b) in layer.batches.iter().zip(&layer.source.layer.batches) {
                // A symbol drawn by its vectors gives the boxes its markers had (docs/adr/9208).
                if b.instances.as_ref().is_some_and(|i| i.mark.is_some()) {
                    if !g.visible || g.count == 0 {
                        continue;
                    }
                    let tile = [centre[0] - b.origin[0], centre[1] - b.origin[1]];
                    for (middle, size, turn) in kentos_native_style::svg_marks::boxes(data, lows, b)
                    {
                        let (w, h) = (size[0] * px_per_m, size[1] * px_per_m);
                        let (dx, dy) = (
                            (middle[0] - tile[0]) * px_per_m,
                            (middle[1] - tile[1]) * px_per_m,
                        );
                        let (u, v) = (dx * tc + dy * ts, dy * tc - dx * ts);
                        let (x, y) = (vw / 2.0 + u, vh / 2.0 - v);
                        let reach = w.max(h) + f64::from(grow) + 2.0;
                        if x < -reach || y < -reach || x > vw + reach || y > vh + reach {
                            continue;
                        }
                        let (sa, ca) = (turn - twist).sin_cos();
                        out.push([
                            x as f32,
                            y as f32,
                            (w / 2.0) as f32,
                            (h / 2.0) as f32,
                            ca as f32,
                            -sa as f32,
                            grow,
                        ]);
                    }
                    continue;
                }
                let BatchKind::Marker {
                    unit,
                    look,
                    offset,
                    anchor,
                    ..
                } = &b.kind
                else {
                    continue;
                };
                if !g.visible || g.count == 0 {
                    continue;
                }
                let k = if *unit == Unit::World { px_per_m } else { dpr };
                // An image's proportions come from the atlas (`set_aspect`); a text gives its height.
                let (fit, aspect) = match look {
                    MarkerLook::Image { fit_height, .. } => (
                        if *fit_height { 2 } else { 1 },
                        f64::from(g.block.f[24]).max(1e-6),
                    ),
                    MarkerLook::Shape { .. } => (0, 1.0),
                };
                let tile = [centre[0] - b.origin[0], centre[1] - b.origin[1]];
                for (at, m) in data
                    .get(b.range.clone())
                    .unwrap_or(&[])
                    .as_chunks::<5>()
                    .0
                    .iter()
                    .enumerate()
                {
                    let mut w = f64::from(m[3]) * k;
                    let mut h = f64::from(m[4]) * k;
                    match fit {
                        1 => h = w * aspect,
                        2 => w = h / aspect,
                        _ if h <= 0.0 => h = w,
                        _ => {}
                    }
                    let q = [
                        -anchor[0] * w + offset[0] * k,
                        -anchor[1] * h + offset[1] * k,
                    ];
                    let (sa, ca) = (f64::from(m[2]) - twist).sin_cos();
                    let turned = [ca * q[0] - sa * q[1], sa * q[0] + ca * q[1]];
                    let (dx, dy) = (
                        (f64::from(m[0])
                            + f64::from(lows.get(b.range.start + at * 5).copied().unwrap_or(0.0))
                            - tile[0])
                            * px_per_m,
                        (f64::from(m[1])
                            + f64::from(
                                lows.get(b.range.start + at * 5 + 1).copied().unwrap_or(0.0),
                            )
                            - tile[1])
                            * px_per_m,
                    );
                    let (u, v) = (dx * tc + dy * ts, dy * tc - dx * ts);
                    let x = vw / 2.0 + u + turned[0];
                    let y = vh / 2.0 - v - turned[1];
                    let reach = w.max(h) + f64::from(grow) + 2.0;
                    if x < -reach || y < -reach || x > vw + reach || y > vh + reach {
                        continue;
                    }
                    out.push([
                        x as f32,
                        y as f32,
                        (w / 2.0) as f32,
                        (h / 2.0) as f32,
                        ca as f32,
                        -sa as f32,
                        grow,
                    ]);
                }
            }
        }
    }

    /// The camera centre from the layers' origin, device pixels per metre, the pixel
    /// ratio, the target's size and the view's twist, as the last prepared frame has them.
    pub(crate) fn frame_facts(&self) -> ([f64; 2], f64, f64, [f32; 2], f64) {
        let u = &self.uniform;
        (
            [
                f64::from(u.offset[0]) + f64::from(u.offset_lo[0]),
                f64::from(u.offset[1]) + f64::from(u.offset_lo[1]),
            ],
            f64::from(u.px_per_m),
            f64::from(u.dpr),
            u.viewport,
            self.twist,
        )
    }

    /// The stretches of the draw order (`seq`, by index) of drawn strokes and marks between batches of other kinds,
    /// each drawing at least [`SINGLE_FROM`] items (docs/adr/9246): those a frame drawn whole draws one sample a pixel
    /// and lays over the picture. A batch not drawn leaves a stretch whole. `KENTOS_DIAG_NO_SINGLE` (a measurement's)
    /// gives none.
    pub(crate) fn single_runs(&self) -> Vec<Range<usize>> {
        if no_single_asked() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let (mut start, mut items) = (None::<usize>, 0u64);
        let mut close = |end: usize, start: &mut Option<usize>, items: &mut u64| {
            if let Some(s) = start.take()
                && *items >= SINGLE_FROM
            {
                out.push(s..end);
            }
            *items = 0;
        };
        for (k, &(l, b)) in self.seq.iter().enumerate() {
            let pair = self.layers.get(l as usize).and_then(|layer| {
                Some((
                    layer.batches.get(b as usize)?,
                    layer.source.layer.batches.get(b as usize)?,
                ))
            });
            let Some((g, source)) = pair else {
                close(k, &mut start, &mut items);
                continue;
            };
            if !(g.visible && (g.count > 0 || !g.quads.is_empty() || !g.vector.is_empty())) {
                continue;
            }
            if whole_pixels(g, source) {
                start.get_or_insert(k);
                items += work(g, source);
            } else {
                close(k, &mut start, &mut items);
            }
        }
        close(self.seq.len(), &mut start, &mut items);
        out
    }

    /// The vertices (fills) and instances (strokes, marks) of the batches drawn in the last frame: the styled layers'
    /// share of a frame's work (plan/render.md F3).
    pub fn items(&self) -> u64 {
        let mut n = 0u64;
        let diag = diag_items_asked();
        let mut parts: std::collections::BTreeMap<String, (u64, u32)> =
            std::collections::BTreeMap::new();
        for layer in &self.layers {
            for (g, b) in layer.batches.iter().zip(&layer.source.layer.batches) {
                if !g.visible {
                    continue;
                }
                let floats = match b.kind {
                    BatchKind::Stroke { .. } => STROKE_FLOATS,
                    BatchKind::Marker { .. } => MARKER_FLOATS,
                    _ => AREA_FLOATS,
                };
                // A batch with levels draws one of them (docs/adr/1063 §3, 9207); one with cells those in view (RM-08).
                let k = match (&g.shown, &b.lod, &b.instances) {
                    (Some(shown), ..) => shown.iter().map(|r| (r.len() / floats) as u64).sum(),
                    (None, Some(lod), None) => lod
                        .ranges(g.level)
                        .iter()
                        .map(|r| (r.len() / floats) as u64)
                        .sum(),
                    _ => u64::from(g.count),
                };
                n += k;
                if diag {
                    parts_add(&mut parts, g, b, k, floats);
                }
            }
        }
        if diag {
            print_items(&parts, n);
        }
        n
    }

    /// Batches drawn in the last frame, and the bytes the layers hold on the GPU.
    pub fn counts(&self) -> (u32, u64) {
        let drawn = self
            .layers
            .iter()
            .flat_map(|l| l.batches.iter())
            .filter(|b| b.visible && b.count > 0)
            .count() as u32;
        let held = self
            .layers
            .iter()
            .chain(self.parked.values())
            .map(|l| l.bytes)
            .sum();
        (drawn, held)
    }

    /// The bytes of its parked layers (`FrameStats::parked_bytes`).
    pub fn parked_bytes(&self) -> u64 {
        self.parked.values().map(|l| l.bytes).sum()
    }

    /// Whether it holds the only copy of numbers a part the app still holds has (`StyledLayerPart::on_gpu`): a view
    /// left undrawn keeps its buffers then (the drawing area under a sheet), for the app has nothing to upload them
    /// from again.
    /// Whether a mask's source layer has markers whose boxes it cannot read: its numbers were let go.
    fn masks_lack_numbers(&self) -> bool {
        let reads = |b: &StyledBatch| {
            matches!(b.kind, BatchKind::Marker { .. })
                || b.instances
                    .as_ref()
                    .and_then(|i| i.mark)
                    .is_some_and(|m| m.boxes)
        };
        self.compose
            .iter()
            .flat_map(|(_, draw)| draw.masks.iter().filter_map(|m| m.markers.clone()))
            .any(|r| {
                self.layers
                    .get(r.start as usize..(r.end as usize).min(self.layers.len()))
                    .unwrap_or(&[])
                    .iter()
                    .any(|l| l.source.numbers().is_none() && l.source.batches().iter().any(reads))
            })
    }

    pub fn holds_only_copies(&self) -> bool {
        self.layers
            .iter()
            .chain(self.parked.values())
            .any(|l| !l.lost && l.source.on_gpu_only() && Arc::strong_count(&l.source) > 1)
    }
}
