//! What the atlas draws its images from, as the host hands them over: an
//! SVG drawing as a small vector scene (paths with fills and strokes, groups
//! with opacity and luminance masks), a raster image as pixels, and a text
//! as glyph outlines. The host reads files and fonts (the desktop: SVG with
//! the SVG core's path and colour readers, glyphs from its text system); this
//! crate only rasterizes (`raster.rs`), so it knows no fonts. The vector scene's
//! types are the style library's (docs/adr/9377).

use std::sync::Arc;

use crate::batches::AtlasImage;
pub use kentos_style_library::picture::{
    Fill, IDENTITY, LineCap, LineJoin, Matrix, Node, Picture, Segment, Stroke, TextOutline,
};

/// A picture object's pixels (docs/adr/0192 §3): sRGB with straight alpha, row by row.
#[derive(Clone, Debug, PartialEq)]
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Where the atlas gets pictures and glyphs from (the host keeps them by key).
pub trait ImageSource {
    /// The picture of an SVG or raster image; None when it cannot be read
    /// (the atlas then draws the missing-image box).
    fn picture(&self, image: &AtlasImage) -> Option<Arc<Picture>>;

    /// A text's glyph outlines in a face of the web's font stack `font`
    /// (None: the interface's), `weight` and `italic`.
    fn text(
        &self,
        text: &str,
        font: Option<&str>,
        weight: f64,
        italic: bool,
    ) -> Option<Arc<TextOutline>>;

    /// A picture object's pixels by its key (`asset:<id>`, `file:<path>`;
    /// docs/adr/0192 §3); none while the host has none (light grey stands in).
    fn bitmap(&self, _key: &str) -> Option<Arc<Bitmap>> {
        None
    }
}

/// No pictures and no glyphs: shapes, strokes and fills still draw (tests, previews without fonts).
pub struct NoImages;

impl ImageSource for NoImages {
    fn picture(&self, _: &AtlasImage) -> Option<Arc<Picture>> {
        None
    }

    fn text(&self, _: &str, _: Option<&str>, _: f64, _: bool) -> Option<Arc<TextOutline>> {
        None
    }
}
