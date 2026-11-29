//! A point or vector in world units (x = east, y = north; CLAUDE.md §5).

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

crate::json_struct!(Vec2 { x, y });

impl Vec2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

// The plane's arithmetic, once (plan/bakim.md BK-51): modules name these instead of writing their own copy.

/// `a − b`.
pub fn sub(a: Vec2, b: Vec2) -> Vec2 {
    Vec2::new(a.x - b.x, a.y - b.y)
}

/// `a + b`.
pub fn add(a: Vec2, b: Vec2) -> Vec2 {
    Vec2::new(a.x + b.x, a.y + b.y)
}

/// The dot product.
pub fn dot(a: Vec2, b: Vec2) -> f64 {
    a.x * b.x + a.y * b.y
}

/// The cross product's z: positive when `b` turns left of `a`.
pub fn cross(a: Vec2, b: Vec2) -> f64 {
    a.x * b.y - a.y * b.x
}

/// The distance between two points, correctly rounded (`kentos_num::hypot`; its answer does not depend on the order).
pub fn dist(a: Vec2, b: Vec2) -> f64 {
    kentos_num::hypot(b.x - a.x, b.y - a.y)
}

/// [`dist`] for any point type that gives its `[x, y]` (the contracts' `Vec2` too, docs/adr/9401 §9): the crates that
/// carry the contracts' points measure with this instead of keeping a copy.
pub fn dist_xy(a: impl Into<[f64; 2]>, b: impl Into<[f64; 2]>) -> f64 {
    let ([ax, ay], [bx, by]) = (a.into(), b.into());
    kentos_num::hypot(bx - ax, by - ay)
}

/// A point's `[x, y]`: what the tests written for any point type ask of it (geometry.rs `point_in_ring`).
impl From<Vec2> for [f64; 2] {
    fn from(p: Vec2) -> [f64; 2] {
        [p.x, p.y]
    }
}
