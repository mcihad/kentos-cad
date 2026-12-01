//! Photos edited the same on every platform (docs/adr/0887): a PNG's or a JPEG's pixels read upright (a JPEG's EXIF
//! orientation applied), the edits made to them in order (turned by quarters, mirrored, cropped, brightness and
//! contrast) and the bytes written back: a PNG as a PNG, a JPEG as a baseline JPEG keeping the photo's EXIF (its
//! orientation then upright, its pixel size the new one, its stale thumbnail left out).
//!
//! No interface and no file system: a program shows the pixels and the editor's handles itself and keeps the bytes
//! where it keeps photos. The PNG codec is the workspace's `png`, JPEG is read by `zune-jpeg` and written by the
//! crate's own encoder (`jpeg.rs`). Every step is integer arithmetic or fixed-order floating point on correctly
//! rounded constants, so the same photo and edits give the same bytes everywhere.

mod edit;
mod exif;
mod jpeg;
mod raster;

use std::fmt;

use serde::{Deserialize, Serialize};

pub use edit::{Axis, Edit, apply, size_after};
pub use raster::Raster;

/// The most pixels a photo may have to be edited: a 100-megapixel photo's pixels are 400 MB in memory.
pub const MOST_PIXELS: u64 = 100_000_000;

/// The JPEG quality a photo is written back at when none is given: near the cameras' own.
pub const QUALITY: u8 = 92;

/// What a photo's bytes are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Png,
    Jpeg,
}

/// A photo read: its pixels upright, what it was, and a JPEG's EXIF (its TIFF bytes) as it came.
#[derive(Clone, Debug, PartialEq)]
pub struct Photo {
    pub raster: Raster,
    pub format: Format,
    pub exif: Option<Vec<u8>>,
    /// The EXIF orientation the pixels were turned by (1: none).
    pub orientation: u16,
}

/// Why a photo could not be read, edited or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageError {
    /// Neither a PNG nor a JPEG.
    NotAPhoto,
    /// Its bytes do not read: the decoder's words.
    Broken(String),
    TooLarge {
        width: u64,
        height: u64,
    },
    /// An edit that cannot be made: the words say which and why.
    BadEdit(String),
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImageError::NotAPhoto => {
                f.write_str("Bu bir fotoğraf değil: yalnız PNG ve JPEG düzenlenir.")
            }
            ImageError::Broken(why) => write!(
                f,
                "Fotoğraf okunamadı ({why}): dosya bozuk ya da yarım kalmış olabilir."
            ),
            ImageError::TooLarge { width, height } => write!(
                f,
                "Fotoğraf çok büyük ({width} × {height} piksel): en çok 100 milyon pikselli fotoğraf düzenlenir."
            ),
            ImageError::BadEdit(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for ImageError {}

/// What `bytes` are, by their first bytes.
pub fn format_of(bytes: &[u8]) -> Option<Format> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some(Format::Png)
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        Some(Format::Jpeg)
    } else {
        None
    }
}

fn too_large(width: u64, height: u64) -> Result<(), ImageError> {
    if width == 0 || height == 0 {
        return Err(ImageError::Broken("boyutu sıfır".into()));
    }
    if width * height > MOST_PIXELS {
        return Err(ImageError::TooLarge { width, height });
    }
    Ok(())
}

/// A PNG's or a JPEG's pixels, upright.
pub fn decode(bytes: &[u8]) -> Result<Photo, ImageError> {
    match format_of(bytes).ok_or(ImageError::NotAPhoto)? {
        Format::Png => Ok(Photo {
            raster: png_pixels(bytes)?,
            format: Format::Png,
            exif: None,
            orientation: 1,
        }),
        Format::Jpeg => {
            let exif = exif::app1(bytes).map(<[u8]>::to_vec);
            let orientation = exif.as_deref().map_or(1, exif::orientation);
            let raster = jpeg_pixels(bytes)?.oriented(orientation);
            Ok(Photo {
                raster,
                format: Format::Jpeg,
                exif,
                orientation,
            })
        }
    }
}

fn png_pixels(bytes: &[u8]) -> Result<Raster, ImageError> {
    let broken = |e: &dyn fmt::Display| ImageError::Broken(e.to_string());
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| broken(&e))?;
    let (w, h) = {
        let info = reader.info();
        (u64::from(info.width), u64::from(info.height))
    };
    too_large(w, h)?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| ImageError::Broken("boyutu okunamadı".into()))?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(|e| broken(&e))?;
    let data = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => data
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|g| [*g, *g, *g, 255]).collect(),
        png::ColorType::Indexed => {
            return Err(ImageError::Broken("paletli renk açılamadı".into()));
        }
    };
    Raster::new(info.width, info.height, rgba)
        .ok_or_else(|| ImageError::Broken("piksel sayısı boyutunu tutmuyor".into()))
}

fn jpeg_pixels(bytes: &[u8]) -> Result<Raster, ImageError> {
    use zune_jpeg::JpegDecoder;
    use zune_jpeg::zune_core::bytestream::ZCursor;
    use zune_jpeg::zune_core::colorspace::ColorSpace;
    use zune_jpeg::zune_core::options::DecoderOptions;
    let broken = |e: &dyn fmt::Display| ImageError::Broken(e.to_string());
    let options = DecoderOptions::default()
        .jpeg_set_out_colorspace(ColorSpace::RGBA)
        .set_max_width(1 << 16)
        .set_max_height(1 << 16);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    decoder.decode_headers().map_err(|e| broken(&e))?;
    let (w, h) = decoder
        .dimensions()
        .ok_or_else(|| ImageError::Broken("boyutu okunamadı".into()))?;
    too_large(w as u64, h as u64)?;
    let size = decoder
        .output_buffer_size()
        .ok_or_else(|| ImageError::Broken("boyutu okunamadı".into()))?;
    let mut rgba = vec![0; size];
    decoder.decode_into(&mut rgba).map_err(|e| broken(&e))?;
    let (width, height) = (
        u32::try_from(w).map_err(|e| broken(&e))?,
        u32::try_from(h).map_err(|e| broken(&e))?,
    );
    Raster::new(width, height, rgba)
        .ok_or_else(|| ImageError::Broken("piksel sayısı boyutunu tutmuyor".into()))
}

/// The pixels written as `format`: a PNG whole; a JPEG at `quality` (1–100), with `exif` (a photo's TIFF bytes)
/// made upright for the new pixels and kept, when it can be made so.
pub fn encode(
    raster: &Raster,
    format: Format,
    exif: Option<&[u8]>,
    quality: u8,
) -> Result<Vec<u8>, ImageError> {
    match format {
        Format::Png => {
            let mut out = Vec::new();
            {
                let mut e = png::Encoder::new(&mut out, raster.width, raster.height);
                e.set_color(png::ColorType::Rgba);
                e.set_depth(png::BitDepth::Eight);
                let mut w = e
                    .write_header()
                    .map_err(|e| ImageError::Broken(e.to_string()))?;
                w.write_image_data(&raster.rgba)
                    .map_err(|e| ImageError::Broken(e.to_string()))?;
            }
            Ok(out)
        }
        Format::Jpeg => {
            let exif = exif.and_then(|t| exif::upright(t, raster.width, raster.height));
            jpeg::encode(raster, quality.clamp(1, 100), exif.as_deref()).ok_or_else(|| {
                ImageError::BadEdit(
                    "JPEG en çok 65 535 piksel genişlik ve yükseklik alır: fotoğrafı kırpın."
                        .into(),
                )
            })
        }
    }
}

/// A photo's bytes edited: read upright, `edits` made in order, written back as it was (a JPEG at `quality`, its
/// EXIF kept). Returns the bytes and their format.
pub fn edit(bytes: &[u8], edits: &[Edit], quality: u8) -> Result<(Vec<u8>, Format), ImageError> {
    let photo = decode(bytes)?;
    let raster = apply(photo.raster, edits)?;
    let out = encode(&raster, photo.format, photo.exif.as_deref(), quality)?;
    Ok((out, photo.format))
}
