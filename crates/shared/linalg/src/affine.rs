//! Affine maps (docs/adr/9406 §2): the plane's six numbers as the drawing writes them, space's twelve row by row, and
//! the rotation Rz·Ry·Rx.
//!
//! The plane's map is an array, `[a, b, c, d, e, f]` with x′ = a·x + c·y + e and y′ = b·x + d·y + f: the contracts,
//! the JSON and the style's SVG carry it so. A raster keeps its six numbers origin first, `[x₀, a, b, y₀, c, d]`
//! with x = x₀ + a·u + b·v and y = y₀ + c·u + d·v; [`from_raster`] and [`to_raster`] are the one place the orders
//! meet.
//! Each operation is written in one order (the copies' it replaces: `geom/affine.rs`, the SVG editor's `multiply`,
//! the point cloud network's rotation), so its answer is the same double on every platform.

use kentos_num::{cos, given_or, sin, sin_cos};

use crate::mat::{Mat3, det3};
use crate::vec::{Vec2, Vec3};

/// The plane's affine map, `[a, b, c, d, e, f]`: x′ = a·x + c·y + e, y′ = b·x + d·y + f.
pub type Affine2 = [f64; 6];

pub const IDENTITY: Affine2 = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

pub fn translation(dx: f64, dy: f64) -> Affine2 {
    [1.0, 0.0, 0.0, 1.0, dx, dy]
}

/// Rotation by `angle` radians (counter-clockwise) around `o`.
pub fn rotation(angle: f64, o: Vec2) -> Affine2 {
    let c = cos(angle);
    let s = sin(angle);
    [
        c,
        s,
        -s,
        c,
        o.x - c * o.x + s * o.y,
        o.y - s * o.x - c * o.y,
    ]
}

/// Uniform scale around `o`.
pub fn scaling(s: f64, o: Vec2) -> Affine2 {
    [s, 0.0, 0.0, s, o.x * (1.0 - s), o.y * (1.0 - s)]
}

/// Reflection across the line through `p` and `q`; when they are one point, the squared length is taken as 1 (the
/// caller asks for an axis with a direction first).
pub fn mirror(p: Vec2, q: Vec2) -> Affine2 {
    let dx = q.x - p.x;
    let dy = q.y - p.y;
    let l2 = given_or(dx * dx + dy * dy, 1.0);
    let a = (dx * dx - dy * dy) / l2;
    let b = (2.0 * dx * dy) / l2;
    [
        a,
        b,
        b,
        -a,
        p.x - a * p.x - b * p.y,
        p.y - b * p.x + a * p.y,
    ]
}

/// m2 ∘ m1: first m1, then m2.
#[inline]
pub fn compose(m2: &Affine2, m1: &Affine2) -> Affine2 {
    let [a1, b1, c1, d1, e1, f1] = *m1;
    let [a2, b2, c2, d2, e2, f2] = *m2;
    [
        a2 * a1 + c2 * b1,
        b2 * a1 + d2 * b1,
        a2 * c1 + c2 * d1,
        b2 * c1 + d2 * d1,
        a2 * e1 + c2 * f1 + e2,
        b2 * e1 + d2 * f1 + f2,
    ]
}

#[inline]
pub fn apply(m: &Affine2, p: Vec2) -> Vec2 {
    Vec2::new(
        m[0] * p.x + m[2] * p.y + m[4],
        m[1] * p.x + m[3] * p.y + m[5],
    )
}

/// Only the linear part (direction vectors).
#[inline]
pub fn apply_linear(m: &Affine2, v: Vec2) -> Vec2 {
    Vec2::new(m[0] * v.x + m[2] * v.y, m[1] * v.x + m[3] * v.y)
}

#[inline]
pub fn determinant(m: &Affine2) -> f64 {
    m[0] * m[3] - m[1] * m[2]
}

/// Length scale factor of a similarity transform.
pub fn length_scale(m: &Affine2) -> f64 {
    determinant(m).abs().sqrt()
}

/// Whether the transform flips orientation (a mirror).
pub fn is_reflection(m: &Affine2) -> bool {
    determinant(m) < 0.0
}

/// A raster's six numbers, origin first, `[x₀, a, b, y₀, c, d]`, as the drawing's map: `[a, c, b, d, x₀, y₀]`.
#[inline]
pub fn from_raster([x0, a, b, y0, c, d]: [f64; 6]) -> Affine2 {
    [a, c, b, d, x0, y0]
}

/// The drawing's map in the raster's order: the inverse of [`from_raster`].
#[inline]
pub fn to_raster(m: &Affine2) -> [f64; 6] {
    let [a, c, b, d, x0, y0] = *m;
    [x0, a, b, y0, c, d]
}

/// The rotation Rz(z)·Ry(y)·Rx(x), angles in radians about the fixed axes (x first): the photogrammetric ω, φ, κ.
/// Each element in one order, products left to right: with (sₓ, cₓ), (s_y, c_y), (s_z, c_z) the angles' sines and
/// cosines, the rows [c_z·c_y, −s_z·cₓ + c_z·s_y·sₓ, s_z·sₓ + c_z·s_y·cₓ], [s_z·c_y, c_z·cₓ + s_z·s_y·sₓ,
/// −c_z·sₓ + s_z·s_y·cₓ], [−s_y, c_y·sₓ, c_y·cₓ].
pub fn rotation_zyx(x: f64, y: f64, z: f64) -> Mat3 {
    let (sa, ca) = sin_cos(x);
    let (sb, cb) = sin_cos(y);
    let (sg, cg) = sin_cos(z);
    Mat3([
        [cg * cb, -sg * ca + cg * sb * sa, sg * sa + cg * sb * ca],
        [sg * cb, cg * ca + sg * sb * sa, -cg * sa + sg * sb * ca],
        [-sb, cb * sa, cb * ca],
    ])
}

/// Space's affine map, twelve numbers row by row: `[r₀₀ r₀₁ r₀₂ t₀ | r₁₀ r₁₁ r₁₂ t₁ | r₂₀ r₂₁ r₂₂ t₂]`, p′ = R·p + t
/// (the bottom row 0 0 0 1 of the 4×4 is not kept).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine3(pub [f64; 12]);

impl Affine3 {
    pub const IDENTITY: Affine3 =
        Affine3([1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);

    /// The map p ↦ R·p + t.
    pub fn new(r: Mat3, t: Vec3) -> Affine3 {
        let r = &r.0;
        Affine3([
            r[0][0], r[0][1], r[0][2], t.x, r[1][0], r[1][1], r[1][2], t.y, r[2][0], r[2][1],
            r[2][2], t.z,
        ])
    }

    pub fn translation(t: Vec3) -> Affine3 {
        Affine3::new(Mat3::IDENTITY, t)
    }

    /// The linear part R.
    pub fn linear(&self) -> Mat3 {
        let m = &self.0;
        Mat3([[m[0], m[1], m[2]], [m[4], m[5], m[6]], [m[8], m[9], m[10]]])
    }

    /// The translation t.
    pub fn shift(&self) -> Vec3 {
        Vec3::new(self.0[3], self.0[7], self.0[11])
    }

    /// A point moved: each coordinate its row's three products and the translation, added in that order.
    #[inline]
    pub fn apply(&self, p: Vec3) -> Vec3 {
        let m = &self.0;
        Vec3::new(
            m[0] * p.x + m[1] * p.y + m[2] * p.z + m[3],
            m[4] * p.x + m[5] * p.y + m[6] * p.z + m[7],
            m[8] * p.x + m[9] * p.y + m[10] * p.z + m[11],
        )
    }

    /// A direction moved: the linear part alone.
    #[inline]
    pub fn apply_linear(&self, v: Vec3) -> Vec3 {
        self.linear().apply(v)
    }

    /// The map `after` applied after this one, `after ∘ self`: R = R_after·R_self (each element's three products in
    /// order), t = R_after·t_self + t_after (the three products in order, then the translation).
    pub fn then(&self, after: &Affine3) -> Affine3 {
        let (a, b) = (&after.0, &self.0);
        Affine3(std::array::from_fn(|k| {
            let (i, j) = (k / 4, k % 4);
            let sum = a[4 * i] * b[j] + a[4 * i + 1] * b[4 + j] + a[4 * i + 2] * b[8 + j];
            if j == 3 { sum + a[4 * i + 3] } else { sum }
        }))
    }

    /// The linear part's determinant ([`det3`]).
    #[inline]
    pub fn determinant(&self) -> f64 {
        det3(&self.linear().0)
    }

    /// The inverse map: the linear part's cofactors over its determinant, row by row; the translation the negated rows
    /// of that inverse times the translation, the three products added in order. `None` when the determinant is zero
    /// or not finite (the map flattens space or is not a number).
    pub fn inverse(&self) -> Option<Affine3> {
        let m = &self.0;
        let d = self.determinant();
        if !(d != 0.0 && d.is_finite()) {
            return None;
        }
        let i = [
            (m[5] * m[10] - m[6] * m[9]) / d,
            (m[2] * m[9] - m[1] * m[10]) / d,
            (m[1] * m[6] - m[2] * m[5]) / d,
            (m[6] * m[8] - m[4] * m[10]) / d,
            (m[0] * m[10] - m[2] * m[8]) / d,
            (m[2] * m[4] - m[0] * m[6]) / d,
            (m[4] * m[9] - m[5] * m[8]) / d,
            (m[1] * m[8] - m[0] * m[9]) / d,
            (m[0] * m[5] - m[1] * m[4]) / d,
        ];
        let t = |r: usize| -(i[3 * r] * m[3] + i[3 * r + 1] * m[7] + i[3 * r + 2] * m[11]);
        Some(Affine3([
            i[0],
            i[1],
            i[2],
            t(0),
            i[3],
            i[4],
            i[5],
            t(1),
            i[6],
            i[7],
            i[8],
            t(2),
        ]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_orders_are_one_map() {
        // A north-up raster: 0.5 m cells, the top left corner at (486 500, 4 420 200).
        let g = [486_500.0, 0.5, 0.0, 4_420_200.0, 0.0, -0.5];
        let m = from_raster(g);
        assert_eq!(to_raster(&m), g);
        // Pixel (u, v) = (10, 4): x = x₀ + a·u + b·v, y = y₀ + c·u + d·v.
        assert_eq!(
            apply(&m, Vec2::new(10.0, 4.0)),
            Vec2::new(486_505.0, 4_420_198.0)
        );
    }

    #[test]
    fn a_map_then_its_inverse_is_the_identity_on_exact_numbers() {
        let a = Affine3([
            0.0, -1.0, 0.0, 10.0, 1.0, 0.0, 0.0, -2.0, 0.0, 0.0, 2.0, 0.5,
        ]);
        let inv = a.inverse().expect("invertible");
        let p = Vec3::new(3.0, 4.0, 5.0);
        assert_eq!(inv.apply(a.apply(p)), p);
        assert_eq!(a.then(&inv).apply(p), p);
        let flat = Affine3([1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(flat.inverse(), None);
        let broken = Affine3([
            f64::NAN,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
            0.0,
        ]);
        assert_eq!(broken.inverse(), None);
    }

    #[test]
    fn a_quarter_turn_about_z_takes_east_to_north() {
        let r = rotation_zyx(0.0, 0.0, std::f64::consts::FRAC_PI_2);
        let east = r.apply(Vec3::new(1.0, 0.0, 0.0));
        assert!(
            east.x.abs() < 1e-16 && east.y == 1.0 && east.z == 0.0,
            "{east:?}"
        );
        assert_eq!(rotation_zyx(0.0, 0.0, 0.0), Mat3::IDENTITY);
    }
}
