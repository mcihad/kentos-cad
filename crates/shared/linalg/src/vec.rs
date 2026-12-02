//! The plane's and space's vectors (docs/adr/9406 §2): a point or a direction in world units, x = east, y = north,
//! z = up (CLAUDE.md §5). Height is the domain's word (kot); the engine's third axis is z, nothing more (docs/adr/9407).
//!
//! Every operation is IEEE 754 arithmetic in the order written here, so its answer is the same double on every
//! platform: the shared cases (`fixtures/linalg/v1/vec.json`, scripts/fixtures/linalg_cases.py) follow the same steps
//! in exact fractions. A length is the nearest double to the exact one (`kentos_num::hypot`, `hypot3`); a direction is
//! taken only from a length above a named tolerance ([`Vec2::try_unit`]).

use std::ops::{Add, Mul, Neg, Sub};

use kentos_num::tol::{Measure, Tolerance};

/// A point or a vector of the plane.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

/// A point or a vector of space.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// The length below which a vector has no direction, as the tolerance's own value: a vector in world units takes a
/// length's tolerance, one of unit quantities (a cross product of unit vectors) a ratio's.
fn floor(tol: Tolerance) -> f64 {
    match tol.measure() {
        Measure::Length => tol.metres(),
        Measure::Ratio => tol.ratio_value(),
        Measure::Angle => tol.radians(),
    }
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2::new(0.0, 0.0);

    #[inline]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// `k·self`.
    #[inline]
    pub fn scale(self, k: f64) -> Vec2 {
        Vec2::new(self.x * k, self.y * k)
    }

    /// The dot product.
    #[inline]
    pub fn dot(self, o: Vec2) -> f64 {
        self.x * o.x + self.y * o.y
    }

    /// The cross product's z: positive when `o` turns left of `self`.
    #[inline]
    pub fn cross(self, o: Vec2) -> f64 {
        self.x * o.y - self.y * o.x
    }

    /// The vector turned a right angle to the left (counter-clockwise): `(−y, x)`.
    #[inline]
    pub fn perp(self) -> Vec2 {
        Vec2::new(-self.y, self.x)
    }

    /// The vector turned `angle` radians counter-clockwise: `(x·c − y·s, x·s + y·c)`, with `c` and `s` the angle's
    /// cosine and sine (`kentos_num`, correctly rounded); each product is rounded, then the sum.
    #[inline]
    pub fn rotate(self, angle: f64) -> Vec2 {
        let (c, s) = (kentos_num::cos(angle), kentos_num::sin(angle));
        Vec2::new(self.x * c - self.y * s, self.x * s + self.y * c)
    }

    /// The point a fraction `t` of the way to `o`: `self + (o − self)·t`, component by component. `t = 0` gives
    /// `self` exactly; `t = 1` gives `self + (o − self)`, which may differ from `o` in the last place, so a caller that
    /// needs the end exactly takes `o` there.
    #[inline]
    pub fn lerp(self, o: Vec2, t: f64) -> Vec2 {
        Vec2::new(self.x + (o.x - self.x) * t, self.y + (o.y - self.y) * t)
    }

    /// The midpoint with `o`: `(self + o) / 2`, component by component, the sum rounded first. It is symmetric; a sum
    /// past the largest double overflows to infinity.
    #[inline]
    pub fn mid(self, o: Vec2) -> Vec2 {
        Vec2::new((self.x + o.x) / 2.0, (self.y + o.y) / 2.0)
    }

    /// The length, correctly rounded (`kentos_num::hypot`).
    #[inline]
    pub fn len(self) -> f64 {
        kentos_num::hypot(self.x, self.y)
    }

    /// The squared length, `x² + y²` (for comparisons; not a length).
    #[inline]
    pub fn len2(self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    /// The distance to `o`: the length of the rounded difference, correctly rounded.
    #[inline]
    pub fn dist(self, o: Vec2) -> f64 {
        kentos_num::hypot(o.x - self.x, o.y - self.y)
    }

    /// The squared distance to `o` (for comparisons; not a length).
    #[inline]
    pub fn dist2(self, o: Vec2) -> f64 {
        let (dx, dy) = (o.x - self.x, o.y - self.y);
        dx * dx + dy * dy
    }

    /// The unit vector of the same direction, each component divided by the length; `None` when the length is not
    /// above `tol` (a zero vector has no direction) or not finite (an infinite or NaN component).
    #[inline]
    pub fn try_unit(self, tol: Tolerance) -> Option<Vec2> {
        let l = self.len();
        (l > floor(tol) && l.is_finite()).then(|| Vec2::new(self.x / l, self.y / l))
    }

    /// The point of space above this one at `z`.
    #[inline]
    pub const fn with_z(self, z: f64) -> Vec3 {
        Vec3::new(self.x, self.y, z)
    }
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);

    #[inline]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// The plane's point under this one.
    #[inline]
    pub const fn xy(self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }

    /// `k·self`.
    #[inline]
    pub fn scale(self, k: f64) -> Vec3 {
        Vec3::new(self.x * k, self.y * k, self.z * k)
    }

    /// The dot product, summed x, y, z in that order.
    #[inline]
    pub fn dot(self, o: Vec3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    /// The cross product, right-handed.
    #[inline]
    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    /// The point a fraction `t` of the way to `o`, as [`Vec2::lerp`].
    #[inline]
    pub fn lerp(self, o: Vec3, t: f64) -> Vec3 {
        Vec3::new(
            self.x + (o.x - self.x) * t,
            self.y + (o.y - self.y) * t,
            self.z + (o.z - self.z) * t,
        )
    }

    /// The length, correctly rounded (`kentos_num::hypot3`).
    #[inline]
    pub fn len(self) -> f64 {
        kentos_num::hypot3(self.x, self.y, self.z)
    }

    /// The squared length, `x² + y² + z²` (for comparisons; not a length).
    #[inline]
    pub fn len2(self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    /// The distance to `o`: the length of the rounded difference, correctly rounded.
    #[inline]
    pub fn dist(self, o: Vec3) -> f64 {
        kentos_num::hypot3(o.x - self.x, o.y - self.y, o.z - self.z)
    }

    /// The squared distance to `o` (for comparisons; not a length).
    #[inline]
    pub fn dist2(self, o: Vec3) -> f64 {
        let (dx, dy, dz) = (o.x - self.x, o.y - self.y, o.z - self.z);
        dx * dx + dy * dy + dz * dz
    }

    /// The unit vector of the same direction, as [`Vec2::try_unit`].
    #[inline]
    pub fn try_unit(self, tol: Tolerance) -> Option<Vec3> {
        let l = self.len();
        (l > floor(tol) && l.is_finite()).then(|| Vec3::new(self.x / l, self.y / l, self.z / l))
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    #[inline]
    fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    #[inline]
    fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }
}

impl Neg for Vec2 {
    type Output = Vec2;
    #[inline]
    fn neg(self) -> Vec2 {
        Vec2::new(-self.x, -self.y)
    }
}

impl Mul<f64> for Vec2 {
    type Output = Vec2;
    #[inline]
    fn mul(self, k: f64) -> Vec2 {
        self.scale(k)
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    #[inline]
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    #[inline]
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Neg for Vec3 {
    type Output = Vec3;
    #[inline]
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Vec3;
    #[inline]
    fn mul(self, k: f64) -> Vec3 {
        self.scale(k)
    }
}

/// A point's `[x, y]`: what the tests written for any point type ask of it, and what [`dist_xy`] reads.
impl From<Vec2> for [f64; 2] {
    #[inline]
    fn from(p: Vec2) -> [f64; 2] {
        [p.x, p.y]
    }
}

impl From<[f64; 2]> for Vec2 {
    #[inline]
    fn from([x, y]: [f64; 2]) -> Vec2 {
        Vec2::new(x, y)
    }
}

impl From<Vec3> for [f64; 3] {
    #[inline]
    fn from(p: Vec3) -> [f64; 3] {
        [p.x, p.y, p.z]
    }
}

impl From<[f64; 3]> for Vec3 {
    #[inline]
    fn from([x, y, z]: [f64; 3]) -> Vec3 {
        Vec3::new(x, y, z)
    }
}

// The plane's free functions (plan/bakim.md BK-51): the spelling the geometry core's modules import
// (`use crate::vec2::{sub, dot}`). Each is the operator or method of the same name.

/// `a − b`.
#[inline]
pub fn sub(a: Vec2, b: Vec2) -> Vec2 {
    a - b
}

/// `a + b`.
#[inline]
pub fn add(a: Vec2, b: Vec2) -> Vec2 {
    a + b
}

/// The dot product.
#[inline]
pub fn dot(a: Vec2, b: Vec2) -> f64 {
    a.dot(b)
}

/// The cross product's z: positive when `b` turns left of `a`.
#[inline]
pub fn cross(a: Vec2, b: Vec2) -> f64 {
    a.cross(b)
}

/// The distance between two points, correctly rounded (`kentos_num::hypot`; its answer does not depend on the order).
#[inline]
pub fn dist(a: Vec2, b: Vec2) -> f64 {
    a.dist(b)
}

/// The cross product of `a − o` and `b − o`: twice the signed area of the triangle `o, a, b`, positive when it turns
/// left (counter-clockwise). A rounded value: near nought its sign is the rounding's, so a decision that must hold
/// there takes an exact predicate instead.
#[inline]
pub fn cross_at(o: Vec2, a: Vec2, b: Vec2) -> f64 {
    (a - o).cross(b - o)
}

/// [`dist`] for any point type that gives its `[x, y]` (the contracts' `Vec2` too, docs/adr/9401 §9): the crates that
/// carry the contracts' points measure with this instead of keeping a copy.
#[inline]
pub fn dist_xy(a: impl Into<[f64; 2]>, b: impl Into<[f64; 2]>) -> f64 {
    let ([ax, ay], [bx, by]) = (a.into(), b.into());
    kentos_num::hypot(bx - ax, by - ay)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kentos_num::tol::{NO_LENGTH, PARALLEL, SAME_PLACE};

    #[test]
    fn a_zero_or_tiny_vector_has_no_direction() {
        assert_eq!(Vec2::ZERO.try_unit(NO_LENGTH), None);
        assert_eq!(Vec2::new(-0.0, 0.0).try_unit(NO_LENGTH), None);
        assert_eq!(Vec2::new(1e-13, 0.0).try_unit(NO_LENGTH), None);
        // Half a nanometre: a direction to the length's floor, none to the same place's.
        assert_eq!(Vec3::new(0.0, 4e-10, 3e-10).try_unit(SAME_PLACE), None);
        assert!(Vec3::new(0.0, 4e-10, 3e-10).try_unit(NO_LENGTH).is_some());
        assert_eq!(Vec3::new(0.0, 0.0, 1e-12).try_unit(PARALLEL), None);
        assert_eq!(
            Vec3::new(0.0, 0.0, -2.0).try_unit(PARALLEL),
            Some(Vec3::new(0.0, 0.0, -1.0))
        );
    }

    #[test]
    fn a_vector_that_is_not_finite_has_no_direction() {
        for v in [
            Vec2::new(f64::INFINITY, 0.0),
            Vec2::new(f64::NAN, 1.0),
            Vec2::new(f64::MAX, f64::MAX),
        ] {
            assert_eq!(v.try_unit(NO_LENGTH), None, "{v:?}");
        }
        for v in [
            Vec3::new(1.0, f64::NEG_INFINITY, 0.0),
            Vec3::new(0.0, 0.0, f64::NAN),
        ] {
            assert_eq!(v.try_unit(NO_LENGTH), None, "{v:?}");
        }
    }

    #[test]
    fn the_plane_and_space_agree_on_a_level_vector() {
        let (a, b) = (Vec2::new(3.25, -7.5), Vec2::new(-1.0, 0.125));
        let (a3, b3) = (a.with_z(0.0), b.with_z(0.0));
        assert_eq!(a.dist(b), a3.dist(b3));
        assert_eq!(a.dot(b), a3.dot(b3));
        assert_eq!(a.cross(b), a3.cross(b3).z);
        assert_eq!(a.lerp(b, 0.3), a3.lerp(b3, 0.3).xy());
        assert_eq!(
            a.try_unit(NO_LENGTH).map(|u| u.with_z(0.0)),
            a3.try_unit(NO_LENGTH)
        );
    }

    #[test]
    fn the_rise_counts_in_the_length() {
        // (0, 0, 10) to (10, 0, 20): √200, the plane's diagonal of a 10 m square (plan/geometri.md GM-33).
        let d = Vec3::new(0.0, 0.0, 10.0).dist(Vec3::new(10.0, 0.0, 20.0));
        assert_eq!(d, kentos_num::hypot(10.0, 10.0));
        assert_eq!(Vec3::new(2.0, 3.0, 6.0).len(), 7.0);
        assert_eq!(Vec3::new(-2.0, 3.0, -6.0).dist(Vec3::ZERO), 7.0);
    }
}
