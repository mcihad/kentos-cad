//! Raster işlemleri's runs (docs/adr/0233): Raster hesaplayıcı, Yeniden
//! sınıflandır, Maskeyle kırp, Mozaik, Yeniden örnekle, Bölgesel istatistik,
//! Histogram, Komşuluk istatistiği and Hücre istatistiği over one or more
//! input rasters (and areas for the mask and the zones); the vectorizing,
//! hydrology, distance (docs/adr/0234–0236), suitability (docs/adr/0237)
//! and remote sensing tools (docs/adr/0242) on the same steps.
//!
//! The host opens each input (the formats core's reader) and, until the
//! run is done, gives the blocks [`OpsJob::needs`] names (each with its
//! input), then appends what [`OpsJob::step`] gives; [`OpsJob::finish`]
//! gives the GeoTIFF's directories and header, or the zones' figures, or
//! the histogram. A step is a block of the result: a 256-row strip's columns,
//! at most 4096 of them (fewer when the inputs are many or turned, so that
//! what a step reads stays within bounds); its rows are worked out on the
//! job's threads and every target gives the same bytes.

use std::collections::BTreeMap;

use kentos_contracts::{RasterRender, RasterResampling, RasterSample, RasterStretch, RasterStyle};
use kentos_formats::raster::TILE;
use kentos_formats::raster::samples::{Samples, stored};
use kentos_formats::raster::source::{BlockNeed, Layout, Put, decode_block};
use kentos_formats::raster::style::default_style;
use kentos_formats::raster::write::Geo;
use kentos_geometry_core::entity::Shape;
use serde::Deserialize;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::areas::{Areas, Span, union};
use crate::calc::{Calc, Empty};
use crate::distance::network::Neighbours;
use crate::distance::{DistanceNotes, DistanceTool, DistanceWork, Threshold};
use crate::focal::{Focal, Region, Window};
use crate::grid::Grid;
use crate::hydro::accum::Method as FlowMethod;
use crate::hydro::{BasinMode, Coding, HydroNotes, HydroTool, HydroWork, Unit};
use crate::inputs::{
    Input, Mapping, Raw, Sampling, View, empty_of, mapping, place_in, point_of, region_for,
    sample_row,
};
use crate::out::{Out, OutSpec, Rows};
use crate::par;
use crate::reclass::{self, Bounds, Rule};
use crate::remote::RemoteNotes;
use crate::remote::classify::Method as ClassifyMethod;
use crate::remote::spectral::{Index, IndexBands, IndexKind};
use crate::remote::work::{ChangeMethod, FuseMethod, RemoteTool, RemoteWork, Weights};
use crate::resample::{self, Method};
use crate::stats::{Moments, Stat, order_stat};
use crate::suitability::pairwise::{Pairwise, pairwise};
use crate::suitability::roc::{Roc, RocWork};
use crate::suitability::{FuzzyOp, Membership, Overlay, Scaled, common_grid, sum_weights};
use crate::vector::Features;
use crate::vector::capture::Colour;

// The type's methods by topic (plan/bakim.md BK-40).
mod running;
mod setup;
use crate::vector::work::{PointMode, Select, VectorTool, VectorWork};

/// The widest block of columns a step works out.
pub const BLOCK_COLUMNS: u32 = 4096;
/// The most cells a step reads from its inputs (their value bands counted).
const MOST_READ: u64 = 1 << 24;
/// The most input rasters a run takes.
pub const MOST_INPUTS: usize = 64;

/// What the host asks for.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OpsSpec {
    pub tool: OpsTool,
    /// The inputs as the host opened them, in the run's order (§2: the
    /// layers from the top of the panel down; on a layer the later first).
    pub inputs: Vec<InputSpec>,
    /// The result's EPSG code.
    #[serde(default)]
    pub epsg: Option<u32>,
    /// The project's coordinates are degrees.
    #[serde(default)]
    pub geographic: bool,
    /// The run's analysis environment (docs/adr/0643 §1): area, cell size, snap raster, NoData.
    #[serde(default)]
    pub environment: crate::env::Environment,
}

impl OpsSpec {
    /// The inputs the run reads, each once (§3): Raster hesaplayıcı's those
    /// its expression names, in the order it names them (the result takes
    /// the first's grid, file name and place); every other tool's all, in
    /// the run's order. Known before a raster is opened, so a host opens
    /// only these (a raster the expression does not name is neither opened
    /// nor counted); a name that is no raster's is refused here, with every
    /// input's name.
    pub fn reads(&self) -> Result<Vec<usize>, String> {
        match &self.tool {
            OpsTool::Calculator { expression, .. } => {
                let names: Vec<&str> = self.inputs.iter().map(|i| i.name.as_str()).collect();
                crate::calc::named(expression, &names)
            }
            _ => Ok((0..self.inputs.len()).collect()),
        }
    }

    /// Whether the run holds a whole raster or reads it more than once (docs/adr/0643 §3): the vectorizing, scanned
    /// map, hydrology and distance tools, and the classifications' two passes. A host copies a raster read through
    /// an address to a local file for these first.
    pub fn whole(&self) -> bool {
        matches!(
            self.tool,
            OpsTool::ToPolygons { .. }
                | OpsTool::ToLines { .. }
                | OpsTool::ToPoints { .. }
                | OpsTool::CaptureLine { .. }
                | OpsTool::CloseArea { .. }
                | OpsTool::Fill { .. }
                | OpsTool::FlowDirection { .. }
                | OpsTool::FlowAccumulation { .. }
                | OpsTool::Wetness { .. }
                | OpsTool::PourPoint { .. }
                | OpsTool::Watershed { .. }
                | OpsTool::Basins { .. }
                | OpsTool::Streams { .. }
                | OpsTool::Distance { .. }
                | OpsTool::CostDistance { .. }
                | OpsTool::CostPath { .. }
                | OpsTool::CostCorridor { .. }
                | OpsTool::Supervised { .. }
                | OpsTool::Unsupervised { .. }
        )
    }

    /// The settings over only the inputs `keep` (`reads`), in that order.
    pub fn reading(&self, keep: &[usize]) -> OpsSpec {
        OpsSpec {
            tool: self.tool.clone(),
            inputs: keep.iter().map(|&k| self.inputs[k].clone()).collect(),
            epsg: self.epsg,
            geographic: self.geographic,
            environment: self.environment.clone(),
        }
    }
}

/// An input raster's place, look and name.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InputSpec {
    /// The raster object's affine.
    pub affine: [f64; 6],
    /// The look's nodata (it stands for the file's); none: the file's.
    #[serde(default)]
    pub nodata: Option<f64>,
    /// Raster hesaplayıcı's name for it (§3).
    #[serde(default)]
    pub name: String,
    /// Its look (Maskeyle kırp, Mozaik and Yeniden örnekle keep it).
    #[serde(default)]
    pub style: Option<RasterStyle>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum EmptyName {
    Propagate,
    Expression,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FloatSample {
    F32,
    F64,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ClassSample {
    F32,
    I32,
    U8,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum BoundsName {
    UpperClosed,
    LowerClosed,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Unmatched {
    Keep,
    Empty,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Overlap {
    Top,
    Bottom,
    Mean,
    Min,
    Max,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum MethodName {
    Nearest,
    Bilinear,
    Cubic,
    Mean,
    Mode,
    Min,
    Max,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ShapeName {
    Rect,
    Circle,
    Ring,
}

/// The tools of Raster işlemleri and Raster istatistiği (§1).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum OpsTool {
    Calculator {
        expression: String,
        empty: EmptyName,
        sample: FloatSample,
    },
    Reclassify {
        band: u32,
        table: String,
        bounds: BoundsName,
        unmatched: Unmatched,
        sample: ClassSample,
    },
    ClipByMask {
        crop: bool,
    },
    Mosaic {
        overlap: Overlap,
        sampling: Sampling,
    },
    Resample {
        cell: f64,
        method: MethodName,
    },
    /// COG olarak kaydet (docs/adr/0515): the raster on its own grid, every band and value as it is.
    Copy {},
    ZonalStatistics {
        band: u32,
        stat: Stat,
    },
    Histogram {
        band: u32,
        bins: u32,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    FocalStatistics {
        band: u32,
        shape: ShapeName,
        #[serde(default)]
        width: u32,
        #[serde(default)]
        height: u32,
        #[serde(default)]
        radius: u32,
        #[serde(default)]
        inner: u32,
        stat: Stat,
        ignore: bool,
    },
    CellStatistics {
        band: u32,
        stat: Stat,
        ignore: bool,
    },
    /// Rasterden alan (docs/adr/0234 §4).
    ToPolygons {
        band: u32,
        connect: Connect,
    },
    /// Rasterden çizgi (§5): the line cells, the short pieces dropped, the simplification.
    ToLines {
        band: u32,
        select: LineSelect,
        #[serde(default)]
        min: f64,
        #[serde(default)]
        max: f64,
        /// #RRGGBB.
        #[serde(default)]
        color: String,
        #[serde(default)]
        tolerance: f64,
        spur: u32,
        simplify: f64,
    },
    /// Rasterden nokta (§6).
    ToPoints {
        band: u32,
        mode: PointsMode,
        #[serde(default)]
        step: u32,
        #[serde(default)]
        radius: u32,
    },
    /// Çizgi yakala (§7): the point picked (drawing coordinates).
    CaptureLine {
        x: f64,
        y: f64,
        tolerance: f64,
        spur: u32,
        simplify: f64,
    },
    /// Alan kapat (§8).
    CloseArea {
        x: f64,
        y: f64,
        tolerance: f64,
        holes: HolesName,
        simplify: f64,
    },
    /// Çukur doldur (docs/adr/0235 §3): the least slope (percent), the result.
    Fill {
        band: u32,
        slope: f64,
        result: FillResult,
    },
    /// Akış yönü (§4).
    FlowDirection {
        band: u32,
        fill: bool,
        coding: CodingName,
    },
    /// Akış birikimi (§5): Çoklu yön's exponent (0: adaptive).
    FlowAccumulation {
        band: u32,
        fill: bool,
        method: FlowMethodName,
        exponent: f64,
        unit: UnitName,
    },
    /// Topografik nemlilik indisi (§6): the least slope (percent).
    Wetness {
        band: u32,
        fill: bool,
        method: FlowMethodName,
        exponent: f64,
        slope: f64,
    },
    /// Döküm noktası (§7): the snapping distance (m); the points are the run's objects.
    PourPoint {
        band: u32,
        fill: bool,
        snap: f64,
    },
    /// Noktadan havza (§8).
    Watershed {
        band: u32,
        fill: bool,
        snap: f64,
    },
    /// Havzalar (§9): the stream threshold (m², 0 the largest / 100) and the least area (m²).
    Basins {
        band: u32,
        fill: bool,
        mode: BasinModeName,
        threshold: f64,
        least: f64,
    },
    /// Dere ağı (§10).
    Streams {
        band: u32,
        fill: bool,
        threshold: f64,
        simplify: f64,
    },
    /// Uzaklık yüzeyi from a raster's cells with values (docs/adr/0236 §3):
    /// the largest distance (m, 0: none).
    Distance {
        band: u32,
        max: f64,
        result: DistanceResult,
    },
    /// Birikimli maliyet (docs/adr/0236 §4); a second input is the surface.
    /// The grade limit in per cent (0: none), the largest sum (0: none).
    CostDistance {
        band: u32,
        neighbours: NeighboursName,
        surface_length: bool,
        slope: f64,
        max: f64,
        result: CostResult,
        sample: FloatSample,
    },
    /// En düşük maliyetli yol (docs/adr/0236 §5): the objects before
    /// `first` are the sources, the rest the destinations.
    CostPath {
        band: u32,
        neighbours: NeighboursName,
        surface_length: bool,
        slope: f64,
        simplify: f64,
        first: u32,
    },
    /// Maliyet koridoru (docs/adr/0236 §6): the objects before `first` are
    /// the first ends, the rest the second.
    CostCorridor {
        band: u32,
        neighbours: NeighboursName,
        surface_length: bool,
        slope: f64,
        first: u32,
        threshold: ThresholdName,
        value: f64,
        sample: FloatSample,
    },
    /// Bulanık üyelik (docs/adr/0237 §3): the function and its settings.
    FuzzyMembership {
        band: u32,
        function: String,
        #[serde(default)]
        low: f64,
        #[serde(default)]
        high: f64,
        #[serde(default)]
        exponent: f64,
        #[serde(default)]
        midpoint: f64,
        #[serde(default)]
        spread: f64,
        #[serde(default)]
        steep: f64,
        sample: FloatSample,
    },
    /// Bulanık çakıştırma (§4).
    FuzzyOverlay {
        band: u32,
        op: String,
        #[serde(default)]
        gamma: f64,
        sample: FloatSample,
    },
    /// Ağırlıklı toplam (§5): the weights by the rasters' names (none: 1).
    WeightedSum {
        band: u32,
        #[serde(default)]
        weights: BTreeMap<String, Option<f64>>,
        sample: FloatSample,
    },
    /// Ağırlıklı çakıştırma (§6): the scale's ends, the influences (per
    /// cent) and the class tables by the rasters' names.
    WeightedOverlay {
        band: u32,
        low: f64,
        high: f64,
        #[serde(default)]
        influence: BTreeMap<String, Option<f64>>,
        #[serde(default)]
        classes: BTreeMap<String, Option<String>>,
        bounds: BoundsName,
    },
    /// İkili karşılaştırma (§7): the comparisons by the rasters' names;
    /// `write` the weighted sum's raster.
    Pairwise {
        band: u32,
        #[serde(default)]
        pairs: Vec<(String, String, f64)>,
        write: bool,
        sample: FloatSample,
    },
    /// ROC ile doğrulama (§8): the objects before `first` are the presence,
    /// the rest the absence (the background when `absence`, else every cell).
    Roc {
        band: u32,
        first: u32,
        absence: bool,
        higher: bool,
    },
    /// Bant birleştir (docs/adr/0242 §3).
    Composite {
        sampling: Sampling,
    },
    /// Bantlara ayır (§4): one band a run.
    Band {
        band: u32,
    },
    /// Spektral indis (§5): the bands by their names, the reflectance's scale and offset, the constants.
    Index {
        index: IndexKind,
        bands: IndexBands,
        scale: f64,
        offset: f64,
        savi_l: f64,
        g: f64,
        c1: f64,
        c2: f64,
        evi_l: f64,
    },
    /// Denetimli sınıflandırma (§6): each object's class text.
    Supervised {
        method: ClassifyMethod,
        texts: Vec<Option<String>>,
    },
    /// Denetimsiz sınıflandırma (§7).
    Unsupervised {
        clusters: u32,
        iterations: u32,
    },
    /// Doğruluk analizi (§8): each object's reference text.
    Accuracy {
        band: u32,
        reference: Vec<Option<String>>,
    },
    /// Değişim tespiti (§9): the first input before, the second after.
    Change {
        band: u32,
        method: ChangeMethod,
    },
    /// Görüntü birleştirme (§10): the first input multispectral, the second
    /// panchromatic; Brovey's weights (none or an empty text: equal).
    Pansharpen {
        method: FuseMethod,
        #[serde(default)]
        weights: Option<Weights>,
        sampling: Sampling,
    },
    /// Kalite maskesi uygula (docs/adr/0644 §2): the first input's cells the second (a QA raster) hides by `rule`
    /// emptied.
    QaMask {
        rule: String,
    },
}

/// A remote sensing tool's settings (docs/adr/0242); none for another tool.
fn remote_tool(tool: &OpsTool) -> Result<Option<RemoteTool<'_>>, String> {
    Ok(Some(match tool {
        OpsTool::Composite { sampling } => RemoteTool::Composite {
            sampling: *sampling,
        },
        OpsTool::Band { band } => RemoteTool::Band { band: *band },
        OpsTool::Index {
            index,
            bands,
            scale,
            offset,
            savi_l,
            g,
            c1,
            c2,
            evi_l,
        } => RemoteTool::Index {
            index: Index {
                kind: *index,
                scale: *scale,
                offset: *offset,
                savi_l: *savi_l,
                g: *g,
                c1: *c1,
                c2: *c2,
                evi_l: *evi_l,
            },
            bands: *bands,
        },
        OpsTool::Supervised { method, texts } => RemoteTool::Supervised {
            method: *method,
            texts,
        },
        OpsTool::Unsupervised {
            clusters,
            iterations,
        } => RemoteTool::Unsupervised {
            clusters: *clusters,
            iterations: *iterations,
        },
        OpsTool::Accuracy { band, reference } => RemoteTool::Accuracy {
            band: *band,
            reference,
        },
        OpsTool::Change { band, method } => RemoteTool::Change {
            band: *band,
            method: *method,
        },
        OpsTool::Pansharpen {
            method,
            weights,
            sampling,
        } => RemoteTool::Pansharpen {
            method: *method,
            weights: match weights {
                Some(w) => w.read()?,
                None => None,
            },
            sampling: *sampling,
        },
        _ => return Ok(None),
    }))
}

/// Uzaklık yüzeyi's result (docs/adr/0236 §3).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DistanceResult {
    Distance,
    Allocation,
}

/// Birikimli maliyet's result (docs/adr/0236 §4).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CostResult {
    Cost,
    Allocation,
}

/// The cost network's neighbours (docs/adr/0236 §2).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum NeighboursName {
    #[serde(rename = "8")]
    Eight,
    #[serde(rename = "16")]
    Sixteen,
}

/// Maliyet koridoru's threshold (docs/adr/0236 §6).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ThresholdName {
    None,
    Percent,
    Value,
}

/// Çukur doldur's result.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FillResult {
    Filled,
    Depth,
}

/// Akış yönü's coding.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CodingName {
    Esri,
    Taudem,
}

/// How flow is shared.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FlowMethodName {
    D8,
    Mfd,
    Dinf,
}

/// Akış birikimi's unit.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum UnitName {
    Cells,
    Area,
    Sca,
}

/// Havzalar' kind.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum BasinModeName {
    Main,
    Sub,
    Route,
}

/// Rasterden alan's neighbours.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Connect {
    Four,
    Eight,
}

/// Rasterden çizgi's line cells.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum LineSelect {
    NonZero,
    Range,
    Color,
}

/// Rasterden nokta's cells.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PointsMode {
    Step,
    All,
    Extrema,
}

/// Alan kapat's holes.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum HolesName {
    Fill,
    Keep,
}

/// A colour written #RRGGBB.
pub fn colour_of(text: &str) -> Result<Colour, String> {
    let t = text.trim();
    let hex = t.strip_prefix('#').unwrap_or(t);
    let byte = |k: usize| {
        hex.get(k..k + 2)
            .and_then(|h| u8::from_str_radix(h, 16).ok())
    };
    match (hex.len(), byte(0), byte(2), byte(4)) {
        (6, Some(r), Some(g), Some(b)) => Ok([f64::from(r), f64::from(g), f64::from(b)]),
        _ => Err(format!("Renk #RRGGBB biçiminde olmalı; “{t}” okunamadı.")),
    }
}

/// A count or a size the tools take: a number ≥ `least` and ≤ `most`.
fn within(v: f64, least: f64, most: f64, what: &str) -> Result<f64, String> {
    if !(v >= least && v <= most) {
        return Err(format!("{what} {least} ile {most} arasında olmalı."));
    }
    Ok(v)
}

/// A hydrology tool's settings, checked (docs/adr/0235).
fn hydro_tool(tool: &OpsTool) -> Result<Option<(HydroTool, u32)>, String> {
    let method = |m: FlowMethodName, p: f64| -> Result<FlowMethod, String> {
        Ok(match m {
            FlowMethodName::D8 => FlowMethod::D8,
            FlowMethodName::Dinf => FlowMethod::Dinf,
            FlowMethodName::Mfd => {
                if !(p == 0.0 || (0.1..=100.0).contains(&p)) {
                    return Err(
                        "Çoklu yönün üssü 0 (uyarlanan) ya da 0,1 ile 100 arasında olmalı.".into(),
                    );
                }
                FlowMethod::Mfd(p)
            }
        })
    };
    let threshold = |t: f64| -> Result<f64, String> {
        if !(t >= 0.0 && t.is_finite()) {
            return Err("Eşik alanı 0 (kendiliğinden) ya da artı bir alan olmalı.".into());
        }
        Ok(t)
    };
    Ok(Some(match *tool {
        OpsTool::Fill {
            band,
            slope,
            result,
        } => (
            HydroTool::Fill {
                slope: within(slope, 0.0, 100.0, "En küçük eğim (yüzde)")?,
                depth: result == FillResult::Depth,
            },
            band,
        ),
        OpsTool::FlowDirection { band, fill, coding } => (
            HydroTool::Direction {
                fill,
                coding: match coding {
                    CodingName::Esri => Coding::Esri,
                    CodingName::Taudem => Coding::Taudem,
                },
            },
            band,
        ),
        OpsTool::FlowAccumulation {
            band,
            fill,
            method: m,
            exponent,
            unit,
        } => (
            HydroTool::Accumulation {
                fill,
                method: method(m, exponent)?,
                unit: match unit {
                    UnitName::Cells => Unit::Cells,
                    UnitName::Area => Unit::Area,
                    UnitName::Sca => Unit::Sca,
                },
            },
            band,
        ),
        OpsTool::Wetness {
            band,
            fill,
            method: m,
            exponent,
            slope,
        } => {
            if !(slope > 0.0 && slope <= 100.0) {
                return Err("En küçük eğim (yüzde) 0'dan büyük ve en çok 100 olmalı.".into());
            }
            (
                HydroTool::Wetness {
                    fill,
                    method: method(m, exponent)?,
                    slope,
                },
                band,
            )
        }
        OpsTool::PourPoint { band, fill, snap } => (
            HydroTool::PourPoints {
                fill,
                snap: within(snap, 0.0, 1e6, "Yaklaştırma uzaklığı")?,
            },
            band,
        ),
        OpsTool::Watershed { band, fill, snap } => (
            HydroTool::Watershed {
                fill,
                snap: within(snap, 0.0, 1e6, "Yaklaştırma uzaklığı")?,
            },
            band,
        ),
        OpsTool::Basins {
            band,
            fill,
            mode,
            threshold: t,
            least,
        } => (
            HydroTool::Basins {
                fill,
                mode: match mode {
                    BasinModeName::Main => BasinMode::Main,
                    BasinModeName::Sub => BasinMode::Sub,
                    BasinModeName::Route => BasinMode::Route,
                },
                threshold: threshold(t)?,
                least: within(least, 0.0, f64::MAX, "En küçük alan")?,
            },
            band,
        ),
        OpsTool::Streams {
            band,
            fill,
            threshold: t,
            simplify,
        } => (
            HydroTool::Streams {
                fill,
                threshold: threshold(t)?,
                simplify: within(simplify, 0.0, 1e6, "Sadeleştirme")?,
            },
            band,
        ),
        _ => return Ok(None),
    }))
}

/// A hydrology result's look (§3–§6).
fn hydro_style(tool: &HydroTool, source: Option<&RasterStyle>, kind: &Kind) -> RasterStyle {
    let ramp = |name: &str, stretch: RasterStretch| RasterStyle {
        stretch,
        ..ramp_style(name)
    };
    match tool {
        HydroTool::Fill { depth: false, .. } => kept_style(source, kind),
        HydroTool::Fill { depth: true, .. } => ramp("Viridis", RasterStretch::MinMax),
        HydroTool::Direction { coding, .. } => RasterStyle {
            stretch: RasterStretch::Manual,
            min: Some(1.0),
            max: Some(if *coding == Coding::Esri { 128.0 } else { 8.0 }),
            resampling: kentos_contracts::RasterResampling::Nearest,
            ..ramp_style("Spektral")
        },
        HydroTool::Wetness { .. } => RasterStyle {
            invert: true,
            ..ramp("Mavi-kırmızı", RasterStretch::Percent)
        },
        _ => ramp("Viridis", RasterStretch::Percent),
    }
}

/// Uzaklık ve maliyet's tool (docs/adr/0236): its settings, band and the result's samples; none for another tool.
fn distance_tool(tool: &OpsTool) -> Option<(DistanceTool, u32, RasterSample)> {
    let neighbours = |n: NeighboursName| match n {
        NeighboursName::Eight => Neighbours::Eight,
        NeighboursName::Sixteen => Neighbours::Sixteen,
    };
    let float = |s: FloatSample| match s {
        FloatSample::F32 => RasterSample::F32,
        FloatSample::F64 => RasterSample::F64,
    };
    Some(match *tool {
        OpsTool::Distance { band, max, result } => (
            DistanceTool::Euclid {
                max,
                allocation: result == DistanceResult::Allocation,
            },
            band,
            RasterSample::F32,
        ),
        OpsTool::CostDistance {
            band,
            neighbours: n,
            surface_length,
            slope,
            max,
            result,
            sample,
        } => {
            let allocation = result == CostResult::Allocation;
            (
                DistanceTool::Cost {
                    neighbours: neighbours(n),
                    surface_length,
                    slope,
                    max,
                    allocation,
                },
                band,
                if allocation {
                    RasterSample::F32
                } else {
                    float(sample)
                },
            )
        }
        OpsTool::CostPath {
            band,
            neighbours: n,
            surface_length,
            slope,
            simplify,
            first,
        } => (
            DistanceTool::Path {
                neighbours: neighbours(n),
                surface_length,
                slope,
                simplify,
                first: first as usize,
            },
            band,
            RasterSample::F32,
        ),
        OpsTool::CostCorridor {
            band,
            neighbours: n,
            surface_length,
            slope,
            first,
            threshold,
            value,
            sample,
        } => (
            DistanceTool::Corridor {
                neighbours: neighbours(n),
                surface_length,
                slope,
                first: first as usize,
                threshold: match threshold {
                    ThresholdName::None => Threshold::None,
                    ThresholdName::Percent => Threshold::Percent(value),
                    ThresholdName::Value => Threshold::Value(value),
                },
            },
            band,
            float(sample),
        ),
        _ => return None,
    })
}

/// A distance or cost result's look (docs/adr/0236 §3, §4, §6): the
/// distances and sums Viridis, the sources' numbers spectral, cell by cell.
fn distance_style(tool: &DistanceTool) -> RasterStyle {
    let allocation = matches!(
        tool,
        DistanceTool::Euclid {
            allocation: true,
            ..
        } | DistanceTool::Cost {
            allocation: true,
            ..
        }
    );
    if allocation {
        return RasterStyle {
            resampling: kentos_contracts::RasterResampling::Nearest,
            ..ramp_style("Spektral")
        };
    }
    match tool {
        DistanceTool::Cost { .. } => RasterStyle {
            stretch: RasterStretch::Percent,
            ..ramp_style("Viridis")
        },
        _ => ramp_style("Viridis"),
    }
}

/// A zone's figures (Bölgesel istatistik): its sums and the chosen statistic.
#[derive(Clone, Debug, PartialEq)]
pub struct ZoneFigures {
    pub moments: Moments,
    /// The chosen statistic; none when the zone has no cell with a value.
    pub value: Option<f64>,
}

/// A histogram (§11).
#[derive(Clone, Debug, PartialEq)]
pub struct Histogram {
    pub lo: f64,
    pub hi: f64,
    pub counts: Vec<u64>,
    /// Values below the least and above the largest given.
    pub below: u64,
    pub above: u64,
    /// Cells with a value and without one.
    pub valid: u64,
    pub empty: u64,
}

/// How a run ends.
#[derive(Debug)]
pub enum OpsFinished {
    /// The GeoTIFF's directories to append and the header to write over its start.
    Raster {
        tail: Vec<u8>,
        header: Vec<u8>,
    },
    /// Each zone's figures, in the zones' order.
    Zones(Vec<ZoneFigures>),
    Histogram(Histogram),
    /// Areas, polylines or points (docs/adr/0234).
    Features(Features),
    /// ROC ile doğrulama's figures (docs/adr/0237 §8).
    Roc(Roc),
    /// İkili karşılaştırma without its raster: the weights are in the notes.
    Weights,
    /// Doğruluk analizi (docs/adr/0242 §8): its table and figures are in the notes.
    Report,
}

/// What a run met, for the host's summary and warnings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notes {
    /// Maskeyle kırp: cells inside the mask; Yeniden sınıflandır: cells no rule held.
    pub cells: u64,
    /// Cells of the result without a value.
    pub empty_cells: u64,
    /// A hydrology run's (docs/adr/0235).
    pub hydro: HydroNotes,
    /// A distance or cost run's (docs/adr/0236).
    pub distance: DistanceNotes,
    /// A suitability run's (docs/adr/0237).
    pub suit: SuitNotes,
    /// A remote sensing run's table, summary and warnings (docs/adr/0242).
    pub remote: RemoteNotes,
}

/// What a suitability run met (docs/adr/0237).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SuitNotes {
    /// Ağırlıklı çakıştırma: cells left empty because a table had no rule
    /// for a value, or a value was off the scale (each by its first input
    /// in the run's order), and the restricted cells.
    pub unmatched: u64,
    pub outside: u64,
    pub restricted: u64,
    /// Bulanık çakıştırma: cells with a membership outside 0–1.
    pub invalid: u64,
    /// İkili karşılaştırma's weights.
    pub pairwise: Option<Pairwise>,
    /// Ağırlıklı toplam and Ağırlıklı çakıştırma (docs/adr/0643 §4): how far a cell's value can move when each
    /// weight moves by a tenth of itself, every weight on its own (the bound, not a sampling).
    pub sensitivity: Option<Sensitivity>,
}

/// A weighted result's sensitivity to its weights (docs/adr/0643 §4): over the cells with a value, the largest and
/// the mean of how far a cell can move when each weight is a tenth more or less (Ağırlıklı çakıştırma: in classes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sensitivity {
    pub largest: f64,
    pub mean: f64,
    pub cells: u64,
}

/// The tenth a weight may move by in the sensitivity bound.
pub const WEIGHT_TENTH: f64 = 0.1;

struct Hist {
    band: usize,
    bins: u32,
    lo: f64,
    hi: f64,
    /// The first pass works out the band's least and largest.
    bounds_pass: bool,
    /// The bounds were not given: two passes in all.
    two_pass: bool,
    out: Histogram,
}

enum Work {
    /// COG olarak kaydet (docs/adr/0515): the file's samples as they are, every band and alpha, on its own grid.
    Copy,
    Calc {
        calc: Box<Calc>,
        maps: Vec<Mapping>,
    },
    Reclass {
        band: usize,
        rules: Vec<Rule>,
        bounds: Bounds,
        keep: bool,
    },
    Clip {
        areas: Areas,
        /// The source cell of the result's cell (0, 0).
        off: (u32, u32),
    },
    Mosaic {
        overlap: Overlap,
        sampling: Sampling,
        maps: Vec<Mapping>,
    },
    Resample {
        method: Method,
        ru: f64,
        rv: f64,
    },
    Zonal {
        areas: Areas,
        band: usize,
        stat: Stat,
        zones: Vec<Moments>,
        values: Option<Vec<Vec<f64>>>,
        cell_area: f64,
    },
    Histogram(Box<Hist>),
    Focal {
        focal: Focal,
        band: usize,
    },
    Cells {
        band: usize,
        stat: Stat,
        ignore: bool,
        maps: Vec<Mapping>,
    },
    Vector(Box<VectorWork>),
    Hydro(Box<HydroWork>),
    Distance(Box<DistanceWork>),
    /// A suitability tool's cells (docs/adr/0237 §3–§7).
    Suit {
        cell: SuitCell,
        band: usize,
        maps: Vec<Mapping>,
    },
    Roc(Box<RocWork>),
    /// İkili karşılaştırma without its raster: nothing to read.
    Weights,
    /// A remote sensing tool's passes (docs/adr/0242).
    Remote(Box<RemoteWork>),
    /// Kalite maskesi uygula (docs/adr/0644 §2): the data's cells and the QA raster's, the cells with a value and the
    /// hidden ones so far.
    QaMask {
        rule: crate::remote::mask::Rule,
        maps: Vec<Mapping>,
        valued: u64,
        hidden: u64,
    },
}

/// A suitability cell's rule.
enum SuitCell {
    Membership(Membership),
    Fuzzy(FuzzyOp),
    Sum(Vec<f64>),
    Overlay(Box<Overlay>),
}

/// The result raster's samples: type, bands (alpha included), nodata.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Kind {
    sample: RasterSample,
    /// Value bands.
    values: u32,
    alpha: bool,
    nodata: Option<f64>,
}

impl Kind {
    fn bands(&self) -> u32 {
        self.values + u32::from(self.alpha)
    }

    /// A value band's sample where there is no value.
    fn fill(&self) -> f64 {
        match self.nodata {
            Some(d) => d,
            None if self.sample.float() => f64::NAN,
            None => 0.0,
        }
    }
}

/// The run's state.
pub struct OpsJob {
    inputs: Vec<Input>,
    /// The grid the run steps over: the result's, or the source's for a table.
    grid: Grid,
    work: Work,
    out: Option<Out>,
    kind: Option<Kind>,
    /// The result's look (a raster result).
    style: Option<RasterStyle>,
    /// The next strip's first row and the next block.
    next: u32,
    block: usize,
    /// The column blocks every strip is cut into.
    blocks: Vec<(u32, u32)>,
    /// The strip being put together (a raster result).
    strip: Option<Samples>,
    threads: usize,
    notes: Notes,
    /// Where the grid's first cell lies on the first input's, for the tools that read its cells as they are
    /// (komşuluk, kopya, hidroloji, uzaklık): the analysis area's corner (docs/adr/0643 §1); (0, 0) otherwise.
    offset: (i64, i64),
}

impl std::fmt::Debug for OpsJob {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpsJob")
            .field("next", &self.next)
            .field("block", &self.block)
            .finish()
    }
}

fn band_index(input: &Input, band: u32) -> Result<usize, String> {
    if band == 0 || band > input.values() {
        return Err(format!(
            "Rasterin {} bandı var; {band}. bant yok.",
            input.values()
        ));
    }
    Ok(band as usize - 1)
}

/// The environment's NoData as a result of `sample` can hold it: a whole number within the type's range for an
/// integer result.
fn nodata_for(sample: RasterSample, v: f64) -> Result<f64, String> {
    let range = match sample {
        RasterSample::U8 => Some((0.0, 255.0)),
        RasterSample::I8 => Some((-128.0, 127.0)),
        RasterSample::U16 => Some((0.0, 65_535.0)),
        RasterSample::I16 => Some((-32_768.0, 32_767.0)),
        RasterSample::U32 => Some((0.0, 4_294_967_295.0)),
        RasterSample::I32 => Some((-2_147_483_648.0, 2_147_483_647.0)),
        RasterSample::F32 | RasterSample::F64 => None,
    };
    match range {
        Some((lo, hi)) if !(v.fract() == 0.0 && v >= lo && v <= hi) => Err(format!(
            "Ortamın NoData değeri {v} sonucun türüne sığmıyor: {lo} ile {hi} arasında bir tam sayı olmalı."
        )),
        _ if !v.is_finite() && !v.is_nan() => Err("Ortamın NoData değeri bir sayı olmalı.".into()),
        _ => Ok(v),
    }
}

/// The finest input's lattice grown to hold every input (§7).
fn union_grid(inputs: &[Input]) -> Result<Grid, String> {
    let area = |k: usize| {
        let [_, a, b, _, c, d] = inputs[k].affine;
        (a * d - b * c).abs()
    };
    let mut base = 0;
    for k in 1..inputs.len() {
        if area(k) < area(base) {
            base = k;
        }
    }
    let g = inputs[base].grid();
    let (mut umin, mut umax, mut vmin, mut vmax) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for input in inputs {
        let (w, h) = (f64::from(input.width), f64::from(input.height));
        for (i, j) in [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)] {
            let (x, y) = point_of(&input.affine, i, j);
            let (u, v) = place_in(&g.affine, x, y);
            umin = umin.min(u);
            umax = umax.max(u);
            vmin = vmin.min(v);
            vmax = vmax.max(v);
        }
    }
    let (i0, i1) = ((umin + 1e-9).floor(), (umax - 1e-9).ceil());
    let (j0, j1) = ((vmin + 1e-9).floor(), (vmax - 1e-9).ceil());
    if !(i1 > i0 && j1 > j0) || i1 - i0 > f64::from(u32::MAX) || j1 - j0 > f64::from(u32::MAX) {
        return Err("Girdilerin ortak ızgarası kurulamadı.".into());
    }
    let (x0, y0) = point_of(&g.affine, i0, j0);
    let [_, a, b, _, c, d] = g.affine;
    Grid::of([x0, a, b, y0, c, d], (i1 - i0) as u32, (j1 - j0) as u32)
}

/// A ramp's look over a single band (min–max).
fn ramp_style(ramp: &str) -> RasterStyle {
    RasterStyle {
        render: RasterRender::Ramp,
        bands: vec![1],
        stretch: RasterStretch::MinMax,
        ramp: Some(ramp.to_owned()),
        invert: false,
        ..default_style(1, RasterSample::F32, false)
    }
}

/// A source's look kept for its cells (its alpha band drawn when one is added).
fn kept_style(source: Option<&RasterStyle>, kind: &Kind) -> RasterStyle {
    let mut s = source
        .cloned()
        .unwrap_or_else(|| default_style(kind.bands(), kind.sample, false));
    if kind.alpha && s.render == RasterRender::Rgb && s.bands.len() == 3 {
        s.bands.push(kind.bands());
    }
    s
}

/// A vectorizing tool's settings, checked.
fn vector_tool(tool: &OpsTool, first: &Input) -> Result<VectorTool, String> {
    let eps = |v: f64| within(v, 0.0, 1e6, "Sadeleştirme");
    let tol = |v: f64| within(v, 0.0, 1e9, "Renk toleransı");
    let place = |x: f64, y: f64| {
        if x.is_finite() && y.is_finite() {
            Ok((x, y))
        } else {
            Err("Çizimde bir nokta seçin.".to_owned())
        }
    };
    Ok(match tool {
        OpsTool::ToPolygons { band, connect } => VectorTool::Polygons {
            band: band_index(first, *band)?,
            eight: *connect == Connect::Eight,
        },
        OpsTool::ToLines {
            band,
            select,
            min,
            max,
            color,
            tolerance,
            spur,
            simplify,
        } => VectorTool::Lines {
            band: band_index(first, *band)?,
            select: match select {
                LineSelect::NonZero => Select::NonZero,
                LineSelect::Range => {
                    if !(min.is_finite() && max.is_finite()) {
                        return Err("En küçük ve en büyük değer sayı olmalı.".into());
                    }
                    if min > max {
                        return Err("En küçük değer en büyükten büyük olamaz.".into());
                    }
                    Select::Range {
                        min: *min,
                        max: *max,
                    }
                }
                LineSelect::Color => Select::Colour {
                    colour: colour_of(color)?,
                    tol: tol(*tolerance)?,
                },
            },
            spur: *spur,
            eps: eps(*simplify)?,
        },
        OpsTool::ToPoints {
            band,
            mode,
            step,
            radius,
        } => VectorTool::Points {
            band: band_index(first, *band)?,
            mode: match mode {
                PointsMode::All => PointMode::All,
                PointsMode::Step => {
                    PointMode::Step(within(f64::from(*step), 1.0, 100_000.0, "Adım")? as u32)
                }
                PointsMode::Extrema => {
                    PointMode::Extrema(
                        within(f64::from(*radius), 1.0, 50.0, "Pencere yarıçapı")? as u32
                    )
                }
            },
        },
        OpsTool::CaptureLine {
            x,
            y,
            tolerance,
            spur,
            simplify,
        } => VectorTool::CaptureLine {
            at: place(*x, *y)?,
            tol: tol(*tolerance)?,
            spur: *spur,
            eps: eps(*simplify)?,
        },
        OpsTool::CloseArea {
            x,
            y,
            tolerance,
            holes,
            simplify,
        } => VectorTool::CloseArea {
            at: place(*x, *y)?,
            tol: tol(*tolerance)?,
            keep_holes: *holes == HolesName::Keep,
            eps: eps(*simplify)?,
        },
        _ => return Err("Bu araç vektörleştirme değil.".into()),
    })
}

impl OpsJob {
    /// The column blocks: at most 4096 wide, narrower while a block would
    /// read more than its share from the inputs (many inputs, a turned one).
    fn plan(&self) -> Vec<(u32, u32)> {
        let w = self.grid.width;
        let mut bw = BLOCK_COLUMNS;
        while bw > TILE {
            let rect = (0, bw.min(w), 0, TILE.min(self.grid.height));
            let read: u64 = self
                .regions_in(rect, true)
                .iter()
                .map(|(k, r)| u64::from(r.2) * u64::from(r.3) * u64::from(self.inputs[*k].values()))
                .sum();
            if read <= MOST_READ {
                break;
            }
            bw /= 2;
        }
        (0..w.div_ceil(bw))
            .map(|k| (k * bw, ((k + 1) * bw).min(w)))
            .collect()
    }

    /// The inputs a block of the grid (columns `c0..c1`, rows `y0..y1`) reads, and their regions.
    fn regions(&self, rect: (u32, u32, u32, u32)) -> Vec<(usize, (i64, i64, u32, u32))> {
        self.regions_in(rect, false)
    }

    /// [`OpsJob::regions`]; `planning`: what the widest pass reads (the column blocks' plan).
    fn regions_in(
        &self,
        (c0, c1, y0, y1): (u32, u32, u32, u32),
        planning: bool,
    ) -> Vec<(usize, (i64, i64, u32, u32))> {
        let mut out = Vec::new();
        let mut add = |k: usize, margin: i64| {
            if let Some(r) = region_for(&self.inputs[k], &self.grid, (c0, c1, y0, y1), margin) {
                out.push((k, r));
            }
        };
        match &self.work {
            Work::Calc { calc, .. } => calc.reads().into_iter().for_each(|k| add(k, 0)),
            Work::Reclass { .. } | Work::Clip { .. } | Work::Zonal { .. } | Work::Histogram(_) => {
                add(0, 0)
            }
            Work::Mosaic { sampling, .. } => {
                (0..self.inputs.len()).for_each(|k| add(k, sampling.margin()))
            }
            Work::Cells { .. } | Work::Suit { .. } | Work::QaMask { .. } => {
                (0..self.inputs.len()).for_each(|k| add(k, 0))
            }
            Work::Roc(_) | Work::Copy => add(0, 0),
            Work::Weights => {}
            Work::Remote(r) => {
                for (k, margin) in r.reads((c0, c1, y0, y1), planning) {
                    add(k, margin);
                }
            }
            Work::Vector(v) => add(0, v.margin()),
            Work::Hydro(h) => {
                if h.reading() {
                    add(0, 0)
                }
            }
            Work::Distance(d) => {
                if d.reading() {
                    add(0, 0);
                    if d.reads_surface() {
                        add(1, Sampling::Bilinear.margin());
                    }
                }
            }
            Work::Resample { method, ru, rv } => match method {
                Method::Point(s) => add(0, s.margin()),
                _ => {
                    let input = &self.inputs[0];
                    let (xa, xb) = resample::reach(c0, c1, *ru);
                    let (ya, yb) = resample::reach(y0, y1, *rv);
                    let (xa, ya) = (xa.max(0), ya.max(0));
                    let (xb, yb) = (
                        xb.min(i64::from(input.width)),
                        yb.min(i64::from(input.height)),
                    );
                    if xa < xb && ya < yb {
                        out.push((0, (xa, ya, (xb - xa) as u32, (yb - ya) as u32)));
                    }
                }
            },
            Work::Focal { focal, .. } => {
                let (hx, hy) = focal.window.halo();
                let input = &self.inputs[0];
                // The input's cells under the block: an analysis area's corner off its first cell (docs/adr/0643 §2).
                let (dx, dy) = self.offset;
                let xa = (i64::from(c0) + dx - i64::from(hx)).max(0);
                let ya = (i64::from(y0) + dy - i64::from(hy)).max(0);
                let xb = (i64::from(c1) + dx + i64::from(hx)).min(i64::from(input.width));
                let yb = (i64::from(y1) + dy + i64::from(hy)).min(i64::from(input.height));
                if xa < xb && ya < yb {
                    out.push((0, (xa, ya, (xb - xa) as u32, (yb - ya) as u32)));
                }
            }
        }
        out
    }

    /// The current block: columns, first row, rows.
    fn rect(&self) -> (u32, u32, u32, u32) {
        let (c0, c1) = self.blocks[self.block];
        let n = TILE.min(self.grid.height - self.next.min(self.grid.height));
        (c0, c1, self.next, self.next + n)
    }

    /// The blocks the next step reads that the readers do not hold, each with its input.
    pub fn needs(&mut self) -> Vec<(u32, BlockNeed)> {
        if self.done() {
            return Vec::new();
        }
        let regions = self.regions(self.rect());
        let mut out = Vec::new();
        for (k, r) in regions {
            out.extend(self.inputs[k].needs(r).into_iter().map(|n| (k as u32, n)));
        }
        out
    }

    /// The blocks [`OpsJob::needs`] named, with their bytes: decoded on the
    /// job's threads and kept; each JPEG block's stream comes back for the
    /// host's pixels ([`OpsJob::put_pixels`]).
    pub fn put_all(
        &mut self,
        blocks: Vec<(u32, BlockNeed, Vec<u8>)>,
    ) -> Result<Vec<(u32, BlockNeed, Vec<u8>)>, String> {
        let items: Vec<(u32, BlockNeed, Vec<u8>, Option<Layout>)> = blocks
            .into_iter()
            .map(|(k, need, bytes)| {
                let layout = self
                    .inputs
                    .get(k as usize)
                    .and_then(|i| i.reader.layout_for(&need));
                (k, need, bytes, layout)
            })
            .collect();
        let decoded = par::map(
            self.threads,
            &items,
            &|(_, need, bytes, layout)| match layout {
                Some(l) => decode_block(l, need.index, bytes).map_err(|e| e.0),
                None => Err("Bu rasterin böyle bir bloğu yok.".to_owned()),
            },
        );
        let mut jpeg = Vec::new();
        for ((k, need, _, _), d) in items.iter().zip(decoded) {
            let input = self
                .inputs
                .get_mut(*k as usize)
                .ok_or("Böyle bir girdi raster yok.")?;
            if let Put::Jpeg(stream) = input.reader.keep(need, d?) {
                jpeg.push((*k, *need, stream));
            }
        }
        Ok(jpeg)
    }

    /// A JPEG block's pixels (`components` a pixel), decoded by the host.
    pub fn put_pixels(
        &mut self,
        input: u32,
        need: &BlockNeed,
        pixels: Vec<u8>,
        components: u32,
    ) -> Result<(), String> {
        self.inputs
            .get_mut(input as usize)
            .ok_or("Böyle bir girdi raster yok.")?
            .reader
            .put_pixels(need, pixels, components)
            .map_err(|e| e.0)
    }

    /// Whether every block of every strip (and pass) is done.
    pub fn done(&self) -> bool {
        if let Work::Hydro(h) = &self.work {
            return h.done();
        }
        if let Work::Distance(d) = &self.work {
            return d.done();
        }
        match &self.work {
            Work::Weights => return true,
            Work::Roc(r) => return r.done,
            _ => {}
        }
        let bounds = matches!(&self.work, Work::Histogram(h) if h.bounds_pass);
        !bounds && self.next >= self.grid.height
    }

    /// The share done, 0..1 (the histogram's first pass counts as a third).
    pub fn share(&self) -> f64 {
        let h = f64::from(self.grid.height.max(1));
        let blocks = self.blocks.len().max(1) as f64;
        let f = (f64::from(self.next.min(self.grid.height))
            + TILE as f64 * self.block as f64 / blocks)
            / h;
        let f = f.min(1.0);
        match &self.work {
            Work::Vector(v) => v.share(f),
            Work::Hydro(h) => h.share(f),
            Work::Distance(d) => d.share(f),
            Work::Roc(r) => r.share(f),
            Work::Remote(r) => r.share(f),
            Work::Weights => 1.0,
            Work::Histogram(h) if h.bounds_pass => f / 3.0,
            Work::Histogram(h) if h.two_pass => 1.0 / 3.0 + 2.0 * f / 3.0,
            _ => f,
        }
    }

    /// The result raster's bands and samples; none for a table.
    pub fn result(&self) -> Option<(u32, RasterSample)> {
        self.kind.map(|k| (k.bands(), k.sample))
    }

    /// The result's grid (its affine, width and height).
    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// The result raster's look; none for a table. A remote sensing run's
    /// may change when its values are known: read it again when the run is done.
    pub fn style(&self) -> Option<RasterStyle> {
        self.style.clone()
    }

    pub fn notes(&self) -> &Notes {
        &self.notes
    }
}

/// A suitability result's look (docs/adr/0237): Spektral, stretched over
/// `manual`'s range (else the band's least to its most); read by the
/// nearest cell for classes.
fn suit_style(manual: Option<(f64, f64)>, nearest: bool) -> RasterStyle {
    let mut s = ramp_style("Spektral");
    if let Some((lo, hi)) = manual {
        s.stretch = RasterStretch::Manual;
        s.min = Some(lo);
        s.max = Some(hi);
    }
    if nearest {
        s.resampling = RasterResampling::Nearest;
    }
    s
}

/// Several inputs on their common grid (docs/adr/0237 §2): the grid, the band (every input has it), the mappings.
fn suit_inputs(
    inputs: &[Input],
    band: u32,
    env: &crate::env::Environment,
) -> Result<(Grid, usize, Vec<Mapping>), String> {
    let b = band_index(&inputs[0], band)?;
    for i in inputs {
        band_index(i, band)?;
    }
    let grid = env.grid(&common_grid(inputs)?)?;
    let maps = inputs.iter().map(|i| mapping(&grid, &i.affine)).collect();
    Ok((grid, b, maps))
}

/// A suitability cell from its inputs' values (`bufs[k][i]`); `met` counts
/// what it met: [unmatched, off the scale, restricted, outside 0–1].
#[inline]
fn suit_cell(
    cell: &SuitCell,
    bufs: &[Vec<f64>],
    i: usize,
    mu: &mut Vec<f64>,
    met: &mut [u64; 4],
    sens: &mut (f64, f64, u64),
) -> f64 {
    match cell {
        SuitCell::Membership(m) => {
            let x = bufs[0][i];
            if x.is_nan() { f64::NAN } else { m.of(x) }
        }
        SuitCell::Fuzzy(op) => {
            mu.clear();
            let (mut empty, mut invalid) = (false, false);
            for buf in bufs {
                let v = buf[i];
                if v.is_nan() {
                    empty = true;
                } else if !(0.0..=1.0).contains(&v) {
                    invalid = true;
                } else {
                    mu.push(v);
                }
            }
            if invalid {
                met[3] += 1;
            }
            if empty || invalid {
                f64::NAN
            } else {
                op.combine(mu)
            }
        }
        SuitCell::Sum(w) => {
            let (mut v, mut swing) = (0.0, 0.0);
            for (buf, wk) in bufs.iter().zip(w) {
                let x = buf[i];
                if x.is_nan() {
                    return f64::NAN;
                }
                v += wk * x;
                swing += (wk * x).abs();
            }
            let d = WEIGHT_TENTH * swing;
            *sens = (sens.0.max(d), sens.1 + d, sens.2 + 1);
            v
        }
        SuitCell::Overlay(o) => {
            let (mut sum, mut swing, mut restricted) = (0i64, 0i64, false);
            for (k, buf) in bufs.iter().enumerate() {
                match o.scaled(k, buf[i]) {
                    Scaled::Value(s) => {
                        sum += s * o.weights[k];
                        swing += (s * o.weights[k]).abs();
                    }
                    Scaled::Restricted => restricted = true,
                    Scaled::Empty => return f64::NAN,
                    Scaled::Unmatched => {
                        met[0] += 1;
                        return f64::NAN;
                    }
                    Scaled::Outside => {
                        met[1] += 1;
                        return f64::NAN;
                    }
                }
            }
            if restricted {
                met[2] += 1;
                (o.lo - 1) as f64
            } else {
                // The classes the sum can reach with each influence a tenth more or less (a tenth of the swing,
                // rounded out: whole influences).
                let reach = (swing + 9) / 10;
                let class = o.class_of(sum);
                let d =
                    (o.class_of(sum + reach) - class).max(class - o.class_of(sum - reach)) as f64;
                *sens = (sens.0.max(d), sens.1 + d, sens.2 + 1);
                class as f64
            }
        }
    }
}

/// The overlapping inputs' values of a cell, in the inputs' order, combined (§7).
fn combine(overlap: Overlap, values: impl Iterator<Item = f64>) -> f64 {
    let mut out = f64::NAN;
    let (mut sum, mut n) = (0.0, 0u32);
    for v in values {
        if v.is_nan() {
            continue;
        }
        match overlap {
            Overlap::Top => return v,
            Overlap::Bottom => out = v,
            Overlap::Mean => {
                sum += v;
                n += 1;
            }
            Overlap::Min => {
                if out.is_nan() || v < out {
                    out = v;
                }
            }
            Overlap::Max => {
                if out.is_nan() || v > out {
                    out = v;
                }
            }
        }
    }
    if overlap == Overlap::Mean {
        return if n > 0 { sum / f64::from(n) } else { f64::NAN };
    }
    out
}

/// A cell's statistic over the inputs' values (§9), each from what it needs.
fn cell_stat(stat: Stat, values: &mut [f64]) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    match stat {
        Stat::Count => values.len() as f64,
        Stat::Sum | Stat::Mean => {
            let s = values
                .iter()
                .fold(crate::dd::Dd::ZERO, |s, &v| s.add_f64(v));
            if stat == Stat::Sum {
                s.value() + 0.0
            } else {
                s.div_f64(values.len() as f64).value() + 0.0
            }
        }
        Stat::Min | Stat::Max | Stat::Range => {
            let (mut lo, mut hi) = (values[0], values[0]);
            for &v in &values[1..] {
                if v < lo {
                    lo = v;
                }
                if v > hi {
                    hi = v;
                }
            }
            match stat {
                Stat::Min => lo + 0.0,
                Stat::Max => hi + 0.0,
                _ => hi - lo,
            }
        }
        s if s.orders() => order_stat(values, s).unwrap_or(f64::NAN),
        s => {
            let mut m = Moments::default();
            for &v in values.iter() {
                m.push(v);
            }
            m.stat(s).unwrap_or(f64::NAN)
        }
    }
}

/// A value's interval: ⌊(x − lo) / (hi − lo) · n⌋ held to 0..n − 1 (§11).
#[inline]
pub fn bin_of(v: f64, lo: f64, hi: f64, bins: u32) -> usize {
    if hi <= lo {
        return 0;
    }
    let k = ((v - lo) / (hi - lo) * f64::from(bins)).floor();
    (k.max(0.0) as usize).min(bins as usize - 1)
}

/// A block's values into the strip: columns `c0..c0 + bw` of every row,
/// each value as the result's type holds it, an empty one as its nodata
/// (an alpha band's as 0); rows on the threads. The cells left empty.
fn put_block(
    strip: &mut Samples,
    vals: &[f64],
    (c0, bw, w, b): (usize, usize, usize, usize),
    kind: &Kind,
    threads: usize,
) -> u64 {
    let fill = kind.fill();
    let alpha = kind.alpha.then_some(kind.values as usize);
    let empty = AtomicU64::new(0);
    macro_rules! write {
        ($dst:expr, $conv:expr) => {{
            let conv = $conv;
            let (fill_t, zero_t) = (conv(fill), conv(0.0));
            par::rows(threads, $dst, w * b, &|first, chunk| {
                let mut lacking = 0u64;
                for (k, row) in chunk.chunks_mut(w * b).enumerate() {
                    let src = &vals[(first + k) * bw * b..(first + k + 1) * bw * b];
                    let dst = &mut row[c0 * b..(c0 + bw) * b];
                    for (s, d) in src.chunks(b).zip(dst.chunks_mut(b)) {
                        let mut any = false;
                        for q in 0..b {
                            let v = s[q];
                            let is_alpha = alpha == Some(q);
                            d[q] = if v.is_nan() {
                                if is_alpha { zero_t } else { fill_t }
                            } else {
                                any |= !is_alpha;
                                conv(v)
                            };
                        }
                        lacking += u64::from(!any);
                    }
                }
                empty.fetch_add(lacking, Ordering::Relaxed);
            });
        }};
    }
    let k = kind.sample;
    match strip {
        Samples::U8(v) => write!(v.as_mut_slice(), |x: f64| stored(k, x) as u8),
        Samples::I8(v) => write!(v.as_mut_slice(), |x: f64| stored(k, x) as i8),
        Samples::U16(v) => write!(v.as_mut_slice(), |x: f64| stored(k, x) as u16),
        Samples::I16(v) => write!(v.as_mut_slice(), |x: f64| stored(k, x) as i16),
        Samples::U32(v) => write!(v.as_mut_slice(), |x: f64| stored(k, x) as u32),
        Samples::I32(v) => write!(v.as_mut_slice(), |x: f64| stored(k, x) as i32),
        Samples::F32(v) => write!(v.as_mut_slice(), |x: f64| x as f32),
        Samples::F64(v) => write!(v.as_mut_slice(), |x: f64| x),
    }
    empty.into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bins_and_combinations() {
        assert_eq!(bin_of(0.0, 0.0, 10.0, 5), 0);
        assert_eq!(bin_of(2.0, 0.0, 10.0, 5), 1);
        assert_eq!(bin_of(10.0, 0.0, 10.0, 5), 4);
        assert_eq!(bin_of(3.0, 3.0, 3.0, 5), 0);
        let v = [f64::NAN, 4.0, 2.0, 8.0];
        assert_eq!(combine(Overlap::Top, v.into_iter()), 4.0);
        assert_eq!(combine(Overlap::Bottom, v.into_iter()), 8.0);
        assert_eq!(combine(Overlap::Mean, v.into_iter()), 14.0 / 3.0);
        assert_eq!(combine(Overlap::Min, v.into_iter()), 2.0);
        assert_eq!(combine(Overlap::Max, v.into_iter()), 8.0);
        assert!(combine(Overlap::Top, [f64::NAN].into_iter()).is_nan());
    }
}
