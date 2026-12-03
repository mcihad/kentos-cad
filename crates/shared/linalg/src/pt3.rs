//! Space's operations over a point kept as an array, `[f64; 3]`, for the crates whose data is arrays (a scene's
//! vertices, a point cloud, a model's faces): each is [`Vec3`]'s operation of the same name, so the answer is the same
//! double (docs/adr/9406 §2). The crates import these instead of keeping their own copies.

use crate::vec::Vec3;

/// `a + b`.
#[inline]
pub fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    (Vec3::from(a) + Vec3::from(b)).into()
}

/// `a − b`.
#[inline]
pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    (Vec3::from(a) - Vec3::from(b)).into()
}

/// `k·a`.
#[inline]
pub fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    Vec3::from(a).scale(k).into()
}

/// The dot product, summed x, y, z in that order.
#[inline]
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    Vec3::from(a).dot(Vec3::from(b))
}

/// The cross product, right-handed.
#[inline]
pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    Vec3::from(a).cross(Vec3::from(b)).into()
}

/// The length, correctly rounded.
#[inline]
pub fn len(a: [f64; 3]) -> f64 {
    Vec3::from(a).len()
}

/// The distance between two points, correctly rounded.
#[inline]
pub fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    Vec3::from(a).dist(Vec3::from(b))
}
