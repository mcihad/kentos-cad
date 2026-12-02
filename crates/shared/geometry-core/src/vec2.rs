//! A point or vector in world units (x = east, y = north; CLAUDE.md §5). The type and the plane's arithmetic are the
//! linear algebra base's (`kentos-linalg`, docs/adr/9406), named here as before so the modules' imports stay; the JSON
//! binding is this crate's (`ToJson`/`FromJson` are its own traits).

pub use kentos_linalg::vec::{Vec2, add, cross, cross_at, dist, dist_xy, dot, sub};

crate::json_struct!(Vec2 { x, y });
