//! GeoPackage tile pyramids as rasters (docs/adr/0556, 0627; plan/gis.md `CBS-03`'s raster profile).
//!
//! [`read`] is `cad.rasters.gpkgread`: a tile table's window at one zoom level read as one raster. The window's
//! rounding is GDAL's GeoPackage driver's (first pixel `floor((min − origin) / pixel + ½)`, size `floor((max − min) /
//! pixel + ½)`), cut to the level's grid. The tiles are read through the formats core's reader (`raster::gpkg`):
//! pictures (8-bit PNG, JPEG, WebP; any of them in one table) as four bands of bytes, a gridded coverage's values
//! (OGC 17-066r1: 16-bit PNG integers, 32-bit float TIFFs) as one band. The raster is written strip by strip as a
//! north-up GeoTIFF beside its name (`.kentos-yaziliyor`, read back, then renamed) and, with `layer`, added to the
//! drawing linked to it as one undo step. With `link` nothing is written: the raster added shows the table itself
//! (`RasterFields::tiles`), its window's first pixel moved up and left to the coarsest zoom it draws from.
//!
//! [`write`] is `cad.rasters.gpkgwrite`: a raster of the drawing written as a tile table, built strip by strip. The
//! pyramid's finest zoom is the raster's own pixel with its grid's origin at the raster's top-left corner; each coarser
//! zoom is a 2 × 2 mean of the finer one's padded canvas. Pictures: `(a + b + c + d + 2) / 4` per sample, samples past
//! the canvas 0 (a tile that covers more than the raster is transparent there), PNG or lossless WebP. A coverage: the
//! mean of the children inside the finer level's image and not null (an integer one rounded half up), null (0 without
//! one) where none is; 16-bit PNG integers for a raster of 16-bit integers (a signed one offset by −32768, without
//! nodata), 32-bit float TIFFs for the rest.
//!
//! [`TileSource`] reads a table's tiles for the formats core's reader: the desktop's view, the headless server's
//! analyses and these commands read a linked table the same way.
//!
//! The shared cases are `fixtures/commands/v1/cad.rasters.gpkgread.json` and `cad.rasters.gpkgwrite.json`
//! (`scripts/fixtures/gpkg_tiles_cases.py`, from GDAL's own GeoPackage driver).

use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use kentos_commands::{
    CommandResult, CommandWarning, Entity, EntityBase, GPKG_STRIP_MOST_BYTES, GPKG_TILE_SIDE,
    GPKG_TILES_MOST_PIXELS, GpkgCoverage, GpkgTileFormat, GpkgTileSet, GpkgTileZoom, GpkgTilesMode,
    RasterEntity, RasterFields, RasterSample, RasterTiles, RastersGpkgRead, RastersGpkgReadDone,
    RastersGpkgWrite, RastersGpkgWritten, codes,
};
use kentos_domain::{Document, Uuid};
use kentos_formats::raster::gpkg::{
    self as tile_core, Content, Coverage, TileLevel, TileScales, Zoom,
};
use kentos_formats::raster::source::{BlockNeed, Put, Reader};
use kentos_formats::raster::write::{Geo, Image, Writer};
use kentos_formats::raster::{Samples, TILE, png, webp};
use kentos_geopackage::tiles::{NewCoverage, NewTile, NewTileSet, TileMatrix, TileSet, TileStats};
use kentos_geopackage::{GeoPackage, Srs};

use crate::ExecutionContext;
use crate::checks::{self, Stop};
use crate::links::find;
use crate::raster_files::{self, Bytes, READER_BUDGET, jpeg_pixels, jpeg_size};

/// Deflate's level for the GeoTIFF's tiles and the PNG tiles (1 fast … 9 small).
const LEVEL: u8 = 6;

/// The tiles of a window looked at before it is read: their formats and sizes.
const SAMPLE_TILES: u32 = 64;

fn refuse(code: &str, message: String, path: &str) -> Stop {
    Stop::failed(checks::error(code, message, Some(path.into())))
}

fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned())
}

/// A path the input gives (absolute, or relative to the drawing's folder): where it is.
fn given_path(text: &str, drawing: Option<&str>, at: &str) -> Result<PathBuf, Stop> {
    let t = text.trim();
    if t.is_empty() {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            "Dosya yolu boş; bir dosyanın yolunu verin.".into(),
            at,
        ));
    }
    let p = Path::new(t);
    if p.is_absolute() {
        return Ok(p.to_path_buf());
    }
    match drawing.and_then(|d| Path::new(d).parent()) {
        Some(folder) => Ok(crate::source_places::resolve(folder, &t.replace('\\', "/"))),
        None => Err(refuse(
            codes::INVALID_FILE_PATH,
            format!(
                "“{t}” göreli bir yol, ama çizimin dosyası yok; mutlak yolu verin ya da çizimi önce kaydedin."
            ),
            at,
        )),
    }
}

fn has_extension(path: &Path, ext: &str) -> bool {
    path.extension()
        .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case(ext))
}

/// A file's neighbour the work is written to before it replaces the file.
fn beside(path: &Path) -> PathBuf {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".kentos-yaziliyor");
    PathBuf::from(tmp)
}

/// Whether an EPSG code names a geographic system (the GeoTIFF's model type).
fn is_geographic(srid: u32) -> bool {
    kentos_project::crs::system(srid).map_or(matches!(srid, 4326 | 4258 | 4269 | 4617), |s| {
        s.kind == "geographic"
    })
}

// ── The pyramid's arithmetic ───────────────────────────────────────────────────────────────────────────────────

/// The window of a level read: the first pixel, the size and where it lies. The rounding is GDAL's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Window {
    pub x: i64,
    pub y: i64,
    pub width: u32,
    pub height: u32,
    /// The window's top-left corner.
    pub origin: [f64; 2],
}

/// `rect` (`[min x, min y, max x, max y]`) as whole pixels of a matrix, cut to its grid; none when nothing of it lies
/// on the grid. `set` is the tile matrix set's box (its top-left corner is the grid's origin).
pub(crate) fn window(m: &TileMatrix, set: [f64; 4], rect: [f64; 4]) -> Option<Window> {
    let (x0, y1) = (set[0], set[3]);
    let (px, py) = (m.pixel_x_size, m.pixel_y_size);
    let first_x = ((rect[0] - x0) / px + 0.5).floor();
    let first_y = ((y1 - rect[3]) / py + 0.5).floor();
    let wide = ((rect[2] - rect[0]) / px + 0.5).floor();
    let high = ((rect[3] - rect[1]) / py + 0.5).floor();
    let grid_w = (m.matrix_width * m.tile_width) as f64;
    let grid_h = (m.matrix_height * m.tile_height) as f64;
    let (xa, xb) = (first_x.max(0.0), (first_x + wide).min(grid_w));
    let (ya, yb) = (first_y.max(0.0), (first_y + high).min(grid_h));
    if !(xb > xa && yb > ya) {
        return None;
    }
    Some(Window {
        x: xa as i64,
        y: ya as i64,
        width: (xb - xa) as u32,
        height: (yb - ya) as u32,
        origin: [x0 + xa * px, y1 - ya * py],
    })
}

/// The levels of a pyramid over a `width` × `height` raster, finest first. Each has its own canvas: a grid of the
/// tiles that hold some of its image; the matrix a level is declared with is wider: a level's matrix is the whole
/// extent of the set (what GDAL's validator holds a pyramid to), `2^(coarsest − level)` tiles a side, and the tiles
/// that hold none of the image are not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Level {
    /// Pixels of the level's image.
    pub width: u32,
    pub height: u32,
    /// Tiles across and down that hold some of it.
    pub tiles_x: u32,
    pub tiles_y: u32,
    /// Tiles a side of the level's matrix.
    pub matrix: u32,
}

pub(crate) fn levels(width: u32, height: u32) -> Vec<Level> {
    let side = GPKG_TILE_SIDE;
    let (mut w, mut h) = (width.max(1), height.max(1));
    let mut out = Vec::new();
    loop {
        out.push(Level {
            width: w,
            height: h,
            tiles_x: w.div_ceil(side),
            tiles_y: h.div_ceil(side),
            matrix: 0,
        });
        if w <= side && h <= side {
            break;
        }
        w = w.div_ceil(2);
        h = h.div_ceil(2);
    }
    let top = out.len() as u32 - 1;
    for (j, l) in out.iter_mut().enumerate() {
        l.matrix = 1 << (top - j as u32);
    }
    out
}

/// A canvas's 2 × 2 means: the next coarser level's canvas of `to` × `to` pixels, `bands` interleaved; samples past
/// the finer canvas count 0.
#[cfg(test)]
fn halve(canvas: &[u8], from: (usize, usize), to: (usize, usize), bands: usize) -> Vec<u8> {
    let mut out = vec![0u8; to.0 * to.1 * bands];
    for v in 0..to.1 {
        for u in 0..to.0 {
            for b in 0..bands {
                let at = |x: usize, y: usize| {
                    if x < from.0 && y < from.1 {
                        u32::from(canvas[(y * from.0 + x) * bands + b])
                    } else {
                        0
                    }
                };
                let sum = at(2 * u, 2 * v)
                    + at(2 * u + 1, 2 * v)
                    + at(2 * u, 2 * v + 1)
                    + at(2 * u + 1, 2 * v + 1);
                out[(v * to.0 + u) * bands + b] = ((sum + 2) / 4) as u8;
            }
        }
    }
    out
}

// ── Tile sets ──────────────────────────────────────────────────────────────────────────────────────────────────

/// The EPSG code of a table's system, when it names one.
fn srid_of(gp: &GeoPackage, srs_id: i32) -> Result<Option<u32>, String> {
    if srs_id <= 0 {
        return Ok(None);
    }
    let s = gp.srs(srs_id).map_err(|e| e.0)?;
    Ok(s.filter(|s| s.organization.eq_ignore_ascii_case("EPSG"))
        .and_then(|s| u32::try_from(s.organization_id).ok()))
}

fn zoom_info(m: &TileMatrix, tiles: u64, formats: Vec<&'static str>) -> GpkgTileZoom {
    GpkgTileZoom {
        zoom: u32::try_from(m.zoom).unwrap_or(0),
        matrix_width: u32::try_from(m.matrix_width).unwrap_or(0),
        matrix_height: u32::try_from(m.matrix_height).unwrap_or(0),
        tile_width: u32::try_from(m.tile_width).unwrap_or(0),
        tile_height: u32::try_from(m.tile_height).unwrap_or(0),
        pixel: [m.pixel_x_size, m.pixel_y_size],
        tiles,
        formats: formats.into_iter().map(str::to_owned).collect(),
    }
}

/// What the file says of a tile table.
fn describe_set(gp: &GeoPackage, set: &TileSet) -> Result<GpkgTileSet, String> {
    let mut zooms = Vec::with_capacity(set.matrices.len());
    for m in &set.matrices {
        let (tiles, formats) = gp.tile_census(&set.name, m.zoom).map_err(|e| e.0)?;
        zooms.push(zoom_info(m, tiles, formats));
    }
    let extensions = gp
        .extensions()
        .map_err(|e| e.0)?
        .into_iter()
        .filter(|e| e.table.as_deref() == Some(set.name.as_str()))
        .map(|e| e.name)
        .collect();
    Ok(GpkgTileSet {
        table: set.name.clone(),
        identifier: set.identifier.clone(),
        srs_id: set.srs_id,
        srid: srid_of(gp, set.srs_id)?,
        bounds: set.bounds,
        data_bounds: set.data_bounds,
        zooms,
        coverage: set.coverage.as_ref().map(|c| GpkgCoverage {
            datatype: if c.integer() { "integer" } else { "float" }.to_owned(),
            scale: c.scale,
            offset: c.offset,
            data_null: c.data_null,
            uom: c.uom.clone(),
        }),
        extensions,
    })
}

/// The tile tables of a GeoPackage as `cad.rasters.gpkgread` describes them, for a window that lists them before
/// anything is read.
pub fn tile_tables(path: &Path) -> Result<Vec<GpkgTileSet>, String> {
    let gp = GeoPackage::open(path, false).map_err(|e| e.0)?;
    let sets = gp.tile_sets().map_err(|e| e.0)?;
    sets.iter().map(|s| describe_set(&gp, s)).collect()
}

/// What a table holds, as the reader reads it: pictures, or a gridded coverage as GDAL reads it (its band's type from
/// its row and its tiles' scales and offsets, docs/adr/0627 §2).
pub fn content_of(gp: &GeoPackage, set: &TileSet) -> Result<Content, String> {
    match &set.coverage {
        None => Ok(Content::Image),
        Some(c) => {
            let (plain, plain_or_one) = gp.coverage_tile_scales(&set.name).map_err(|e| e.0)?;
            Ok(Content::Coverage(Coverage::new(
                c.integer(),
                c.scale,
                c.offset,
                c.data_null,
                c.precision,
                TileScales {
                    plain,
                    plain_or_one,
                },
            )))
        }
    }
}

/// A table's zooms that hold tiles, as a linked raster's levels are planned by them: a zoom the matrix lists but no
/// tile fills (GDAL's file written without overviews) is no level, a level of its size is worked out instead (GDAL
/// shows no overview for it either; docs/adr/0627 §3).
pub fn held_zooms(gp: &GeoPackage, set: &TileSet) -> Result<Vec<Zoom>, String> {
    let held = gp.zooms_with_tiles(&set.name).map_err(|e| e.0)?;
    Ok(zooms_of(set)
        .into_iter()
        .filter(|z| held.contains(&z.zoom))
        .collect())
}

/// A table's zooms as the reader plans by them.
pub fn zooms_of(set: &TileSet) -> Vec<Zoom> {
    set.matrices
        .iter()
        .map(|m| Zoom {
            zoom: m.zoom,
            matrix_width: m.matrix_width,
            matrix_height: m.matrix_height,
            tile_width: u32::try_from(m.tile_width).unwrap_or(0),
            tile_height: u32::try_from(m.tile_height).unwrap_or(0),
            pixel: [m.pixel_x_size, m.pixel_y_size],
        })
        .collect()
}

// ── A table's tiles for the reader ─────────────────────────────────────────────────────────────────────────────

/// A GeoPackage tile table read for the formats core's reader (docs/adr/0627 §3): its tile blocks' bytes framed with
/// their scale and offset (`raster::gpkg::frame`), a tile the table does not hold as an empty frame.
pub struct TileSource {
    gp: GeoPackage,
    table: String,
    coverage: bool,
}

impl std::fmt::Debug for TileSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TileSource")
            .field("table", &self.table)
            .finish()
    }
}

impl TileSource {
    /// The block's framed bytes: the tile at the block's zoom, column and row.
    pub fn framed(&self, reader: &Reader, need: &BlockNeed) -> Result<Vec<u8>, String> {
        let (zoom, column, row, _, _) = reader
            .tile_at(need)
            .ok_or("Rasterin bu karosu okunamadı.")?;
        self.framed_at(zoom, column, row)
    }

    /// The framed bytes of the tile at a zoom, column and row.
    pub fn framed_at(&self, zoom: i64, column: i64, row: i64) -> Result<Vec<u8>, String> {
        Ok(
            match self
                .gp
                .tile(&self.table, zoom, column, row, self.coverage)
                .map_err(|e| format!("{zoom}/{column}/{row} karosu okunamadı: {}", e.0))?
            {
                Some(b) => tile_core::frame(b.scale, b.offset, &b.data),
                None => tile_core::frame(1.0, 0.0, &[]),
            },
        )
    }

    /// Every tile a region of `level` wants, read, decoded and kept; why not (the tile's place in the words).
    pub fn fill(
        &self,
        reader: &mut Reader,
        level: usize,
        x: i64,
        y: i64,
        w: u32,
        h: u32,
    ) -> Result<(), TileFault> {
        let content = reader.tile_content().ok_or_else(|| TileFault {
            unsupported: false,
            why: "Raster bir karo tablosu değil.".into(),
        })?;
        for need in reader.needs(level, x, y, w, h) {
            let at = reader.tile_at(&need);
            let bytes = self.framed(reader, &need).map_err(|why| TileFault {
                unsupported: false,
                why,
            })?;
            let place = at.map_or_else(String::new, |(z, c, r, _, _)| {
                format!("{z}/{c}/{r} karosu ")
            });
            // A tile of a format its table does not hold is said as such, before it is decoded.
            if let Ok((_, _, data)) = tile_core::unframe(&bytes)
                && !data.is_empty()
                && let Err(p) = tile_core::header(&content, data)
            {
                return Err(TileFault {
                    unsupported: p.unsupported,
                    why: format!("{place}okunmaz: {}", p.why),
                });
            }
            let fault = |why: String| TileFault {
                unsupported: false,
                why,
            };
            if let Put::Jpeg(stream) = reader.put_block(&need, &bytes).map_err(|e| fault(e.0))? {
                let (pixels, comps) =
                    jpeg_pixels(&stream).map_err(|e| fault(format!("{place}okunamadı: {e}")))?;
                reader
                    .put_pixels(&need, pixels, comps)
                    .map_err(|e| fault(format!("{place}okunamadı: {}", e.0)))?;
            }
        }
        Ok(())
    }
}

/// Why a tile was not read: its words (its place in them), and whether its format is one its table does not hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileFault {
    pub unsupported: bool,
    pub why: String,
}

/// What a raster linked to a tile table is opened by (docs/adr/0627 §3; the scene's key holds it, the desktop's
/// tiles open it): the table, its zoom and window's first pixel, and the raster's size, bands and sample.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct TableOpen {
    pub table: String,
    pub zoom: u32,
    pub x: i64,
    pub y: i64,
    pub width: u32,
    pub height: u32,
    pub bands: u32,
    pub sample: RasterSample,
}

impl TableOpen {
    /// A raster's own; none when it shows no tile table.
    pub fn of(f: &RasterFields) -> Option<TableOpen> {
        let t = f.tiles.as_ref()?;
        Some(TableOpen {
            table: t.table.clone(),
            zoom: t.zoom,
            x: t.x,
            y: t.y,
            width: f.width,
            height: f.height,
            bands: f.bands,
            sample: f.sample,
        })
    }
}

/// A raster linked to a GeoPackage tile table (`RasterFields::tiles`, docs/adr/0627 §3) opened from its file at
/// `path`: its reader (the raster's own size and place) and its tiles' source.
pub fn open_linked(
    path: &Path,
    f: &RasterFields,
    budget: usize,
) -> Result<(Reader, TileSource), String> {
    let open = TableOpen::of(f).ok_or("Raster bir karo tablosunu göstermiyor.")?;
    open_table(path, &open, Some(f.affine), f.srid, budget)
}

/// A tile table opened as `open` says: its reader (placed at `affine`, else at the window's own place on the table's
/// grid; `srid` the system when the table's is none) and its tiles' source; why not (the table gone, its content
/// changed, its zoom without tiles).
pub fn open_table(
    path: &Path,
    open: &TableOpen,
    affine: Option<[f64; 6]>,
    srid: u32,
    budget: usize,
) -> Result<(Reader, TileSource), String> {
    let gp = GeoPackage::open(path, false)
        .map_err(|e| format!("{} GeoPackage olarak açılamadı: {}", path.display(), e.0))?;
    let set = gp
        .tile_sets()
        .map_err(|e| e.0)?
        .into_iter()
        .find(|s| s.name == open.table)
        .ok_or_else(|| {
            format!(
                "“{}” karo tablosu {} dosyasında yok.",
                open.table,
                path.display()
            )
        })?;
    let content = content_of(&gp, &set)?;
    if content.bands() != open.bands || content.sample() != open.sample {
        return Err(format!(
            "“{}” karo tablosunun içeriği değişmiş ({} bant, {}); rasteri yeniden bağlayın.",
            open.table,
            content.bands(),
            content.sample().name()
        ));
    }
    let zooms = held_zooms(&gp, &set)?;
    let zoom = i64::from(open.zoom);
    let plan = tile_core::levels(&zooms, zoom, open.x, open.y, open.width, open.height);
    let (Some(Some(_)), Some(m)) = (plan.first(), set.matrix(zoom)) else {
        return Err(format!(
            "“{}” karo tablosunun {}. zoom düzeyi yok ya da karosu kalmamış.",
            open.table, open.zoom
        ));
    };
    let affine = affine.unwrap_or([
        set.bounds[0] + open.x as f64 * m.pixel_x_size,
        m.pixel_x_size,
        0.0,
        set.bounds[3] - open.y as f64 * m.pixel_y_size,
        0.0,
        -m.pixel_y_size,
    ]);
    let epsg = srid_of(&gp, set.srs_id)?.or((srid != 0).then_some(srid));
    let reader = Reader::tiles(
        content,
        open.width,
        open.height,
        &plan,
        affine,
        epsg,
        epsg.is_some_and(is_geographic),
        budget,
    )
    .map_err(|e| e.0)?;
    Ok((
        reader,
        TileSource {
            gp,
            table: set.name.clone(),
            coverage: set.coverage.is_some(),
        },
    ))
}

/// A tile's problem before its pixels are read: its format against the table's kind, its size against the matrix's.
fn tile_problem(content: &Content, data: &[u8], m: &TileMatrix) -> Option<(bool, String)> {
    let head = match tile_core::header(content, data) {
        Ok(h) => h,
        Err(p) => return Some((p.unsupported, p.why)),
    };
    let size = match head.size {
        Some(s) => s,
        None => match jpeg_size(data) {
            Ok(s) => s,
            Err(_) => return Some((false, "JPEG'in başlığı okunmuyor".into())),
        },
    };
    let want = (
        u32::try_from(m.tile_width).unwrap_or(0),
        u32::try_from(m.tile_height).unwrap_or(0),
    );
    (size != want).then(|| {
        (
            false,
            format!(
                "{} × {} piksel, matrisin karo boyu {} × {}",
                size.0, size.1, want.0, want.1
            ),
        )
    })
}

// ── The raster read from tiles ─────────────────────────────────────────────────────────────────────────────────

#[path = "gpkg_tiles/read.rs"]
pub mod read;

// ── A raster written as tiles ──────────────────────────────────────────────────────────────────────────────────

#[path = "gpkg_tiles/write.rs"]
pub mod write;

#[cfg(test)]
#[path = "gpkg_tiles/tests.rs"]
mod tests;
