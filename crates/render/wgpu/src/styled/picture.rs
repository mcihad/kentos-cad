//! The host's pictures and glyphs: the pure CPU image source (CAD-SHEET-06), which the GPU's atlas asks too.
pub use kentos_native_style::picture::{
    Bitmap, Fill, IDENTITY, LineCap, LineJoin, Matrix, NoImages, Node, Picture, Segment, Stroke,
    TextOutline,
};

/// The CPU painter's pictures and glyphs, given to the GPU's atlas.
pub trait ImageSource: kentos_native_style::picture::ImageSource {}

impl ImageSource for NoImages {}
