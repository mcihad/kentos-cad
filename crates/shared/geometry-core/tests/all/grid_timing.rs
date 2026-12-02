//! The neighbour searches' cell grids timed (plan/geometri.md GM-08), in a release build:
//!
//! ```text
//! cargo test --release -p kentos-geometry-core --test all grid_timing -- --ignored --nocapture --test-threads=1
//! ```
//!
//! A large layer's vertex points, a street network's build and a dense map's label placing and audit, each the
//! fastest of a few rounds on data made here. The plan keeps the numbers before and after the shared grid.

use std::time::Instant;

use kentos_geometry_core::Vec2;
use kentos_geometry_core::api::json::Json;
use kentos_geometry_core::geom::intersect::Edge;
use kentos_geometry_core::geometry::Bounds;
use kentos_geometry_core::ops::elevation::Elevated;
use kentos_geometry_core::ops::network::{EdgeIn, Graph, Rules};
use kentos_geometry_core::ops::vertex_points::vertex_points;
use kentos_geometry_core::store::label_audit::audit;
use kentos_num::minimum;

use crate::label_stability::{SCALE, dense_map, options};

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

/// A street grid: `n` × `n` blocks of 80 m, each block side a street of its own from crossing to crossing, the ends a
/// few millimetres off so that the tolerance joins them.
fn streets(n: usize) -> Vec<EdgeIn> {
    let at = |i: usize, j: usize| {
        let w = wobble(i, j);
        Vec2::new(
            X0 + i as f64 * 80.0 + w * 0.004,
            Y0 + j as f64 * 80.0 - w * 0.004,
        )
    };
    let mut out = Vec::new();
    let mut id = 0.0;
    let mut street = |a: Vec2, b: Vec2| {
        id += 1.0;
        EdgeIn::new(id, 0, vec![Edge::Seg { a, b }], None, Vec::new(), false)
    };
    for i in 0..=n {
        for j in 0..=n {
            if i < n {
                out.push(street(at(i, j), at(i + 1, j)));
            }
            if j < n {
                out.push(street(at(i, j), at(i, j + 1)));
            }
        }
    }
    out
}

fn rules() -> Rules {
    let def = r#"{"connect":"ends","tolerance":0.01,"direction":{"kind":"both"}}"#;
    Rules::from_json(&Json::parse(def).expect("JSON")).expect("rules")
}

#[test]
#[ignore = "a timing, run on purpose in release"]
fn a_street_network_builds() {
    let edges = streets(200);
    let (t, (g, _)) = best(5, || Graph::build(rules(), &edges, &[]));
    println!(
        "ağ kurma: {} kenar, {} düğüm, {:.1} ms",
        edges.len(),
        g.nodes.len(),
        t * 1e3
    );
    assert_eq!(g.nodes.len(), 201 * 201);
}

#[test]
#[ignore = "a timing, run on purpose in release"]
fn the_dense_map_s_labels_are_placed_and_audited() {
    let map = dense_map();
    // The whole map in sight.
    let view = Bounds {
        min_x: 486_990.0,
        min_y: 4_419_990.0,
        max_x: 488_010.0,
        max_y: 4_420_710.0,
    };
    let (place, (shown, _)) = best(5, || {
        map.store
            .place_labels_after(&view, SCALE, &[], options(), None)
    });
    let ids = |id: f64| u32::from(id < 5_000.0);
    let (check, labels) = best(20, || audit(&shown, SCALE, &ids));
    println!(
        "etiket: {} etiket, yerleştirme {:.1} ms, çakışma denetimi {:.2} ms",
        labels.len(),
        place * 1e3,
        check * 1e3
    );
}
