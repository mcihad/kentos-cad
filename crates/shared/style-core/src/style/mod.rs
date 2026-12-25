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
pub mod changed;
pub mod compile;
pub mod fixed;
pub mod generate;
mod line_lod;
pub mod model;
pub mod place;
pub mod placed;
pub mod prim;
pub mod rules;
pub mod seen_through;

#[cfg(test)]
mod tests;
