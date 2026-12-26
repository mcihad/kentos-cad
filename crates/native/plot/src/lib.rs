//! A drawing on paper (docs/adr/0252): what a sheet PDF takes from the
//! drawing, shared by the desktop's sheet mode and the headless command host
//! (Python, MCP), so a script, an agent and the window print the same.
//!
//! - [`layers`]: a layer through the style engine whole, at a viewport's scale on
//!   the paper's palette.
//! - [`vectors`]: the engine's batches as the PDF's paths.
//! - [`viewports`]: a viewport's content: the shown layers' paths, the texts the
//!   host laid out.
//! - [`inputs`]: what a sheet reads of the drawing (its system, the layer
//!   tables' rows, the coordinate lists, the legends).
//! - [`fonts`]: the drawing's typefaces as the PDF embeds them.
//! - [`model_plot`]: the drawing itself on one page, without a sheet of the project.
//! - [`book`]: the project's book as a PDF without a window (the headless
//!   host's).
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod book;
pub mod fonts;
mod images;
pub mod inputs;
pub mod labels;
pub mod layers;
pub mod model_plot;
mod plot_ink;
pub mod preflight;
pub mod preview;
pub mod provenance;
mod raster;
mod source_images;
mod svg_source;
pub mod viewports;
pub use raster::{
    ViewportImage, render_image as render_viewport_image,
    render_image_profile as render_viewport_image_profile,
};
pub mod vectors;

/// Strict portability check for embedded SVG source, including nested image references.
pub fn validate_svg_source(data: &[u8]) -> Result<(), String> {
    svg_source::validate(data)
}

/// Embedded SVG data shared with the delivery graph; no file/network access.
pub fn decode_svg_source_url(url: &str) -> Option<Vec<u8>> {
    kentos_native_style::bitmap::data_url(url)
        .and_then(|(mime, b)| (mime == "image/svg+xml").then_some(b))
}
