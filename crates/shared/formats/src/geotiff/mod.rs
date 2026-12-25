//! A GeoTIFF read as a grid of nodes: what the coordinate systems' geoid models and velocity grids come in
//! (docs/adr/0631 §3). Classic and BigTIFF, tiles or strips, uncompressed, LZW, Deflate, PackBits or ZSTD
//! (docs/adr/0204 §1); any other compression is refused with the way to convert the file. A file never panics the
//! reader: every fault is a [`RasterError`] that says what is wrong.

mod codec;
pub mod layout;
mod place;
mod samples;
mod tiff;
mod zstd;

pub use samples::Samples;
pub use tiff::sniff;

/// Why a file is not read, in the window's words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RasterError(pub String);

impl RasterError {
    pub fn new(message: impl Into<String>) -> RasterError {
        RasterError(message.into())
    }
}

impl std::fmt::Display for RasterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The whole grid: its size, its place and its values, pixel by pixel from the upper left, bands interleaved.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub width: u32,
    pub height: u32,
    pub bands: u32,
    /// `[x₀, a, b, y₀, c, d]` (pixel corners), when the file gives one.
    pub affine: Option<[f64; 6]>,
    /// Whether its system is geographic (degrees).
    pub geographic: bool,
    pub nodata: Option<f64>,
    pub samples: Samples,
}

impl Grid {
    /// Band `band`'s value at column `i`, row `j`.
    pub fn at(&self, i: u32, j: u32, band: u32) -> f64 {
        let at = (j as usize * self.width as usize + i as usize) * self.bands as usize;
        self.samples.get(at + band as usize)
    }
}

/// A GeoTIFF's main image, whole. `most` bounds the bytes its values take.
pub fn read(bytes: &[u8], most: usize) -> Result<Grid, RasterError> {
    if !sniff(bytes) {
        return Err(RasterError::new("Dosya GeoTIFF ya da TIFF değil."));
    }
    let tiff = tiff::parse(bytes)?;
    // The main image: the first directory that is neither reduced (bit 0) nor a mask (bit 2).
    let ifd = tiff
        .ifds
        .iter()
        .find(|d| d.subfile & 0b101 == 0)
        .ok_or_else(|| {
            RasterError::new("TIFF'te ana görüntü yok (yalnız önizleme ya da maske).")
        })?;
    let l = layout::layout(ifd, tiff.little)?;
    let (width, height, bands) = (l.width as usize, l.height as usize, l.bands as usize);
    let count = width
        .checked_mul(height)
        .and_then(|n| n.checked_mul(bands))
        .filter(|n| {
            n.checked_mul(l.sample.bytes())
                .is_some_and(|all| all <= most)
        })
        .ok_or_else(|| {
            RasterError::new(format!("TIFF çok büyük: {width} × {height}, {bands} bant."))
        })?;
    let mut samples = Samples::filled(l.sample, count, 0.0);
    for band in 0..if l.planar { l.bands } else { 1 } {
        for by in 0..l.down {
            for bx in 0..l.across {
                let index = l.index(bx, by, band);
                let at = |list: &[u64]| {
                    list.get(index as usize)
                        .and_then(|&v| usize::try_from(v).ok())
                };
                let block = at(&l.offsets)
                    .zip(at(&l.counts))
                    .and_then(|(from, len)| bytes.get(from..from.checked_add(len)?))
                    .ok_or_else(|| RasterError::new("TIFF bloklarından biri dosyanın dışında."))?;
                let block = layout::decode_block(&l, index, block)?;
                put_block(&mut samples, &block, &l, [bx, by], band as usize);
            }
        }
    }
    let place = place::read(ifd);
    Ok(Grid {
        width: l.width,
        height: l.height,
        bands: l.bands,
        affine: place.affine,
        geographic: place.geographic,
        nodata: place.nodata,
        samples,
    })
}

/// A block's part inside the image put where it lies; a planar block is one `band`.
fn put_block(
    out: &mut Samples,
    block: &Samples,
    l: &layout::Layout,
    [bx, by]: [u32; 2],
    band: usize,
) {
    let (x0, y0) = ((bx * l.block_w) as usize, (by * l.block_h) as usize);
    let (width, bands) = (l.width as usize, l.bands as usize);
    let (cols, rows) = (
        (l.block_w as usize).min(width - x0),
        (l.block_h as usize).min(l.height as usize - y0),
    );
    let per = l.per_block as usize;
    for r in 0..rows {
        let from = r * l.block_w as usize * per;
        let to = ((y0 + r) * width + x0) * bands;
        if l.planar {
            for k in 0..cols {
                out.set(to + k * bands + band, block.get(from + k));
            }
        } else {
            out.copy_run(to, block, from, cols * per);
        }
    }
}
