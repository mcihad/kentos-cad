//! The plane's operations over a point kept as an array, `[f64; 2]`, for the crates whose data is arrays (a path's
//! points, a road's samples): each is [`Vec2`]'s operation of the same name, so the answer is the same double
//! (docs/adr/9406 §2). The crates import these instead of keeping their own copies.

use kentos_num::tol::Tolerance;

use crate::vec::{self, Vec2};

/// `a + b`.
#[inline]
pub fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    (Vec2::from(a) + Vec2::from(b)).into()
}

/// `a − b`.
#[inline]
pub fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    (Vec2::from(a) - Vec2::from(b)).into()
}

/// `k·a`.
#[inline]
pub fn scale(a: [f64; 2], k: f64) -> [f64; 2] {
    Vec2::from(a).scale(k).into()
}

/// The dot product.
#[inline]
pub fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    Vec2::from(a).dot(Vec2::from(b))
}

/// The cross product's z: positive when `b` turns left of `a`.
#[inline]
pub fn cross(a: [f64; 2], b: [f64; 2]) -> f64 {
    Vec2::from(a).cross(Vec2::from(b))
}

/// The cross product of `a − o` and `b − o` ([`vec::cross_at`]).
#[inline]
pub fn cross_at(o: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    vec::cross_at(o.into(), a.into(), b.into())
}

/// The point a fraction `t` of the way to `b` ([`Vec2::lerp`]).
#[inline]
pub fn lerp(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
    Vec2::from(a).lerp(Vec2::from(b), t).into()
}

/// The length, correctly rounded.
#[inline]
pub fn len(a: [f64; 2]) -> f64 {
    Vec2::from(a).len()
}

/// The distance between two points, correctly rounded.
#[inline]
pub fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    Vec2::from(a).dist(Vec2::from(b))
}

/// The unit vector of the same direction ([`Vec2::try_unit`]): `None` when the length is not above `tol` or not
/// finite.
#[inline]
pub fn try_unit(a: [f64; 2], tol: Tolerance) -> Option<[f64; 2]> {
    Vec2::from(a).try_unit(tol).map(Into::into)
}
