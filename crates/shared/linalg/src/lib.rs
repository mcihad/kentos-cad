//! The one linear algebra base (docs/adr/9406): the plane's and space's vectors, and in time matrices, transforms and
//! solvers, written once for every computing crate. A length is `kentos_num::hypot` / `hypot3` (the nearest double, the
//! same on every platform), a tolerance one of `kentos_num::tol`'s named ones, and a rule that decides (a singular
//! pivot, a zero length) is a parameter with a name, never a bare constant inside.
//!
//! Nothing here calls the platform's library (`clippy.toml`, `make guard`) or panics: a vector without a direction
//! is `None`, not a zero vector or NaN.
#![forbid(unsafe_code)]
// A number never crashes the program: outside tests every failure is a value.
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod affine;
pub mod mat;
pub mod vec;

pub use affine::{Affine2, Affine3};
pub use mat::{Mat2, Mat3, Mat4};
pub use vec::{Vec2, Vec3};
