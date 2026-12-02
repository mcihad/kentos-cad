//! Small matrices (docs/adr/9406 §2): 2×2 and 3×3 row by row, 4×4 column by column as WGSL's `mat4x4` reads it.
//!
//! Each product and determinant is written in one order, left to right, so its answer is the same double on every
//! platform and an independent reference (`fixtures/linalg/v1/mat.json`) takes the same steps. The orders are the ones
//! the copies this replaces used (`tangent_circle.rs` `det3`, the point cloud's determinant, the 3D camera's `M4`), so
//! their results do not change.

use std::ops::Index;

use crate::vec::{Vec2, Vec3};

/// `| a b ; c d |`: `a·d − b·c`.
#[inline]
pub fn det2(a: f64, b: f64, c: f64, d: f64) -> f64 {
    a * d - b * c
}

/// The determinant of three rows, expanded along the first: `m₀₀(m₁₁m₂₂ − m₁₂m₂₁) − m₀₁(m₁₀m₂₂ − m₁₂m₂₀) +
/// m₀₂(m₁₀m₂₁ − m₁₁m₂₀)`.
#[inline]
pub fn det3(m: &[[f64; 3]; 3]) -> f64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

/// A 2×2 matrix, row by row: `m.0[r][c]`, or `m[r][c]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat2(pub [[f64; 2]; 2]);

/// A 3×3 matrix, row by row: `m.0[r][c]`, or `m[r][c]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3(pub [[f64; 3]; 3]);

/// A 4×4 matrix, column by column: element (row r, column c) at `c * 4 + r`, as WGSL's `mat4x4<f32>` reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4(pub [f64; 16]);

impl Mat2 {
    pub const IDENTITY: Mat2 = Mat2([[1.0, 0.0], [0.0, 1.0]]);

    #[inline]
    pub fn det(&self) -> f64 {
        let m = &self.0;
        det2(m[0][0], m[0][1], m[1][0], m[1][1])
    }

    /// `self · v`, each row's two products added in order.
    #[inline]
    pub fn apply(&self, v: Vec2) -> Vec2 {
        let m = &self.0;
        Vec2::new(m[0][0] * v.x + m[0][1] * v.y, m[1][0] * v.x + m[1][1] * v.y)
    }

    /// `self · o`: element (r, c) is `Σₖ self(r, k)·o(k, c)`, k in order.
    #[inline]
    pub fn mul(&self, o: &Mat2) -> Mat2 {
        let (a, b) = (&self.0, &o.0);
        Mat2(std::array::from_fn(|r| {
            std::array::from_fn(|c| a[r][0] * b[0][c] + a[r][1] * b[1][c])
        }))
    }

    #[inline]
    pub fn transpose(&self) -> Mat2 {
        let m = &self.0;
        Mat2([[m[0][0], m[1][0]], [m[0][1], m[1][1]]])
    }
}

impl Mat3 {
    pub const IDENTITY: Mat3 = Mat3([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

    /// [`det3`] of the rows.
    #[inline]
    pub fn det(&self) -> f64 {
        det3(&self.0)
    }

    /// `self · v`, each row's three products added in order.
    #[inline]
    pub fn apply(&self, v: Vec3) -> Vec3 {
        let row = |r: [f64; 3]| r[0] * v.x + r[1] * v.y + r[2] * v.z;
        Vec3::new(row(self.0[0]), row(self.0[1]), row(self.0[2]))
    }

    /// `self · o`: element (r, c) is `Σₖ self(r, k)·o(k, c)`, k in order.
    #[inline]
    pub fn mul(&self, o: &Mat3) -> Mat3 {
        let (a, b) = (&self.0, &o.0);
        Mat3(std::array::from_fn(|r| {
            std::array::from_fn(|c| a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c])
        }))
    }

    #[inline]
    pub fn transpose(&self) -> Mat3 {
        let m = &self.0;
        Mat3(std::array::from_fn(|r| std::array::from_fn(|c| m[c][r])))
    }
}

impl Index<usize> for Mat2 {
    type Output = [f64; 2];
    #[inline]
    fn index(&self, r: usize) -> &[f64; 2] {
        &self.0[r]
    }
}

impl Index<usize> for Mat3 {
    type Output = [f64; 3];
    #[inline]
    fn index(&self, r: usize) -> &[f64; 3] {
        &self.0[r]
    }
}

impl Mat4 {
    pub const IDENTITY: Mat4 = Mat4([
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]);

    /// The matrix of rows.
    pub fn from_rows(r: [[f64; 4]; 4]) -> Mat4 {
        Mat4(std::array::from_fn(|i| r[i % 4][i / 4]))
    }

    /// Element (row r, column c).
    #[inline]
    pub fn at(&self, r: usize, c: usize) -> f64 {
        self.0[c * 4 + r]
    }

    /// `self · o`: element (r, c) is `Σₖ self(r, k)·o(k, c)`, k in order.
    pub fn mul(&self, o: &Mat4) -> Mat4 {
        Mat4(std::array::from_fn(|i| {
            let (r, c) = (i % 4, i / 4);
            self.at(r, 0) * o.at(0, c)
                + self.at(r, 1) * o.at(1, c)
                + self.at(r, 2) * o.at(2, c)
                + self.at(r, 3) * o.at(3, c)
        }))
    }

    /// `self · (v, 1)`, each row's products and its last column added in order.
    #[inline]
    pub fn apply(&self, v: Vec3) -> [f64; 4] {
        std::array::from_fn(|r| {
            self.at(r, 0) * v.x + self.at(r, 1) * v.y + self.at(r, 2) * v.z + self.at(r, 3)
        })
    }

    /// The matrix as the GPU takes it.
    pub fn to_f32(&self) -> [f32; 16] {
        self.0.map(|v| v as f32)
    }
}
