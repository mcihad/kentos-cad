//! The plane's affine maps (docs/adr/9406 §2), as the drawing writes them.
//!
//! A map is an array, `[a, b, c, d, e, f]` with x′ = a·x + c·y + e and y′ = b·x + d·y + f: the contracts, the JSON and
//! the symbols' SVG carry it so. Each operation is written in one order (the copies' it replaces: `geom/affine.rs`, the
//! SVG reader's `multiply`), so its answer is the same double on every platform.

use kentos_num::{cos, given_or, sin};

use crate::vec::Vec2;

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
