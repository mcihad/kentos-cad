//! The numeric base (docs/adr/9403): functions on doubles whose answer is the double nearest to the exact value. Such
//! an answer is the same on every platform by its definition, and an independent reference that follows the same
//! definition gives the same bits, so a result is compared to it without a tolerance.
//!
//! Family by family this takes the place of the JavaScript number behaviour the geometry core was ported with. It sits
//! under every other crate. A length ([`hypot`], [`hypot3`]) and the difference of two products
//! ([`diff_of_products`]) are its own code: IEEE 754's arithmetic (`+`, `-`, `*`, `/`, `sqrt`, each correctly rounded
//! on every processor) and integers. The elementary functions are a library's, held bit for
//! bit to an independent reference (`elementary`). Nothing here calls the platform's library (`clippy.toml`).
#![forbid(unsafe_code)]
// A number never crashes the program: outside tests every failure is a value.
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

mod elementary;
mod given;
mod hypot;
mod hypot3;
mod order;
mod port;
mod products;
mod rounding;
pub mod text;
pub mod tol;
mod wide;

pub use elementary::{
    acos, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, erfc, exp, exp2, lgamma, ln, log2,
    log10, pow, powi, sin, sin_cos, sinh, tan, tanh,
};
pub use given::{given, given_or};
pub use hypot::hypot;
pub use hypot3::hypot3;
pub use order::{maximum, maximum_of, minimum, minimum_of, sign};
pub use port::hypot_n;
pub use products::diff_of_products;
pub use rounding::{round_half_away, round_half_up};

/// π and 2π: the doubles nearest to them.
pub use std::f64::consts::{PI, TAU};
