//! The neighbour searches' cell grids timed (plan/geometri.md GM-08), in a release build:
//!
//! ```text
//! cargo test --release -p kentos-geometry-core --test all grid_timing -- --ignored --nocapture --test-threads=1
//! ```
//!
//! A large layer's vertex points, the fastest of a few rounds on data made here. The plan keeps the numbers before and after the shared grid.

use std::time::Instant;

use kentos_geometry_core::Vec2;
use kentos_geometry_core::ops::elevation::Elevated;
use kentos_geometry_core::ops::vertex_points::vertex_points;
use kentos_num::minimum;

/// The fastest of `rounds` runs, seconds, and the last answer.
fn best<T>(rounds: usize, mut f: impl FnMut() -> T) -> (f64, T) {
    let mut fastest = f64::INFINITY;
    let mut last = None;
    for _ in 0..rounds {
        let t = Instant::now();
        let out = f();
        fastest = minimum(fastest, t.elapsed().as_secs_f64());
        last = Some(out);
    }
    (fastest, last.expect("a round"))
}

/// A projected grid's origin, metres.
const X0: f64 = 486_512.34;
const Y0: f64 = 4_420_187.52;

/// A fixed wobble of a lattice corner, 0 to 1: the same for the same corner everywhere.
fn wobble(i: usize, j: usize) -> f64 {
    ((i * 7_919 + j * 104_729) % 997) as f64 / 997.0
}

/// A large layer: `n` × `n` parcels of 20 m, each a closed ring of four corners shared with its neighbours, every
/// corner moved a few millimetres so that the places are not a lattice's.
fn parcels(n: usize) -> Vec<Vec<Elevated>> {
    let corner = |i: usize, j: usize| {
        let w = wobble(i, j);
        Vec2::new(
            X0 + i as f64 * 20.0 + w * 0.004,
            Y0 + j as f64 * 20.0 - w * 0.003,
        )
    };
    let mut out = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            let pts = vec![
                corner(i, j),
                corner(i + 1, j),
                corner(i + 1, j + 1),
                corner(i, j + 1),
            ];
            out.push(vec![Elevated {
                zs: vec![None; pts.len()],
                pts,
                bulges: None,
                closed: true,
            }]);
        }
    }
    out
}

#[test]
#[ignore = "a timing, run on purpose in release"]
fn vertex_points_of_a_large_layer() {
    let objects = parcels(300);
    let (t, out) = best(5, || vertex_points(&objects, &[], None));
    println!(
        "köşe noktaları: {} parsel, {} nokta, {:.1} ms",
        objects.len(),
        out.points.len(),
        t * 1e3
    );
    assert_eq!(out.points.len(), 301 * 301);
}
