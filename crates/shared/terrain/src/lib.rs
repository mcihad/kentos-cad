//! The terrain core: what a site's ground is computed with, apart from the windows that show it.
//!
//! - [`surface`]: the terrain surface, a constrained Delaunay TIN of spot points and breaklines, clipped by a
//!   boundary and voids, the height of a place on it and its section along a line (docs/adr/0900).
//! - [`sources`]: a surface's input gathered from the drawing by its definition, and the digest that says whether
//!   it is out of date.
//! - [`volume`]: the volumes between two surfaces (the triangulations laid over each other, split where the
//!   difference changes sign) (docs/adr/0906), and [`volume_materials`] inside closed boundaries.

mod paste;
pub mod sources;
pub mod surface;
pub mod volume;
pub mod volume_materials;
