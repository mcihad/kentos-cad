//! f64 vectors (`[f64; 3]`) and the column-major 4×4 matrix: the few operations the camera and the tiles need. The
//! vectors' arithmetic (`kentos_linalg::pt3`) and the matrix are the linear algebra base's (docs/adr/9406); every
//! platform computes them alike.

pub type V3 = [f64; 3];

pub use kentos_linalg::pt3::{add, cross, dot, scale, sub};

pub fn length(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// `a` of length one; the zero vector stays zero.
pub fn normalize(a: V3) -> V3 {
    let l = length(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { a }
}

/// A column-major 4×4 matrix (`kentos_linalg::mat::Mat4`, docs/adr/9406): element (row r, column c) at `c * 4 + r`,
/// as WGSL's `mat4x4<f32>` reads it.
pub use kentos_linalg::mat::Mat4;
