//! The desktop's half of the style engine (docs/STYLE.md). The shared style
//! core (`kentos-style-core`) compiles symbols on the geometry store's shapes
//! and packs GPU batches; this crate gives it the drawing's symbols and reads
//! its answer:
//!
//! - [`library`]: symbols and assets from three sources (the system library
//!   that ships with KentOS, the user's, the project's), read-only for the
//!   system one; [`system`] holds the shipped library.
//! - [`simple`]: a layer's simple look (colour, line type, weight, fill,
//!   point symbol) and a hatch object's own pattern as symbols, so every layer
//!   goes through the same drawing path; [`renderer`]: a layer's own symbols.
//! - [`program`]: one layer's build: how each object is drawn and the program
//!   the core reads.
//! - [`batches`]: the core's batches with their colours from the theme, their
//!   atlas images and how far they reach: what the renderer draws.
//! - [`file`]: the .kstil style file (read, checked, cleaned, exported, taken in).
//! - [`legend`]: the drawing's legend, layer by layer.
//! - [`preview`]: a symbol on a sample object, built as a styled layer for its picture.
//!
//! It is held to `fixtures/style/v1/batches.json` (a layer's way to the GPU);
//! the core to `cases.json`.
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub use kentos_style_library::{file, library, object_template, shapes, svg, system};

pub mod batches;
pub mod bitmap;
pub mod cells;
pub mod color;
pub mod cpu;
pub mod legend;
pub mod line_types;
pub mod phases;
pub mod picture;
pub mod preview;
pub mod program;
pub mod raster;
pub mod renderer;
#[cfg(test)]
mod shapes_tests;
pub mod simple;
// SVG symbols as vectors on the model screen (plan/render.md RM-11).
pub mod svg_marks;
pub mod template_form;
pub mod uniform;
pub mod vector_tiles;

pub use batches::{
    AtlasImage, Cap, FillPaintBatch, MarkerLook, StyledBatch, StyledLayer, TileMark, Unit,
};
pub use color::StylePalette;
/// An object's geometry as the core takes it (the application's typed turn, docs/adr/0339 §1).
pub use kentos_scene_query::geometry::shape as entity_shape;
/// What Görünüm kipleri leave out of a layer build (docs/adr/0195).
pub use kentos_style_core::style::build::{Deep, View};
/// The limits over which a layer build counts what it left out, to be said (plan/render.md RM-11).
pub use kentos_style_core::style::place::{MAX_MARKERS_PER_PATH, MAX_WAVES_PER_PATH};
pub use library::{Item, ItemKind, Source, StyleLibrary};
pub use program::{BuildOptions, LayerCall, symbol_scale_of};
