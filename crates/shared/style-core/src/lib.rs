//! The style engine's core: symbols drawn on objects, a layer at a time (docs/adr/0008).
#![forbid(unsafe_code)]
// User data must never crash the core (a panic stops the program).
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod style;
