//! The style engine (docs/STYLE.md): symbols compiled on objects' geometry
//! into drawing primitives and packed into GPU batches, a whole layer in
//! one call next to the geometry store (docs/adr/0008 “Stil derleyicisi”).
//! The page keeps what needs it: colours from the theme, images in the
//! atlas, the upload to the GPU.

pub mod batch;
pub mod build;
mod cad_band;
mod cad_dash;
pub mod cad_marks;
pub mod charts;
pub mod compile;
pub mod dots;
pub mod externals;
pub mod generate;
pub mod groups;
pub mod heat;
pub mod inverted;
mod line_lod;
pub mod model;
pub mod place;
pub mod placed;
pub mod prim;
pub mod resolve;
pub mod rules;
pub mod seen_through;
pub mod thematic;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod thematic_tests;
