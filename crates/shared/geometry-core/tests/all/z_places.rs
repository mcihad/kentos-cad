//! Zs by place (docs/adr/9407 decision 51): a result's vertex takes the input vertex's Z there, else the input
//! straight edge's, else the inputs' level; a result one of whose vertices finds none is written XY.

use kentos_geometry_core::coords::Coords;
use kentos_geometry_core::entity::Shape;
use kentos_geometry_core::ops::z_places::{Lifted, ZPlaces};
use kentos_geometry_core::vec2::Vec2;

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

fn area(pts: &[(f64, f64)], zs: Option<&[f64]>) -> Shape {
    let xy: Vec<Vec2> = pts.iter().map(|&(x, y)| v(x, y)).collect();
    Shape::Polygon {
        pts: match zs {
            Some(zs) => Coords::each(xy, zs.to_vec()).expect("one Z a vertex"),
            None => Coords::plane(xy),
        },
        bulges: None,
        holes: None,
        parts: None,
    }
}

fn point(x: f64, y: f64) -> Shape {
    Shape::Point {
        p: v(x, y),
        z: None,
        parts: None,
    }
}

fn z_of(l: Lifted) -> Option<f64> {
    match l {
        Lifted::Carried(Shape::Point { z, .. }) => z,
        _ => None,
    }
}

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];

#[test]
fn a_vertex_an_edge_and_the_level_give_the_z() {
    let sloped = ZPlaces::of([&area(&SQUARE, Some(&[10.0, 20.0, 20.0, 10.0]))]);
    assert_eq!(sloped.z_at(v(10.0, 0.0)), Some(20.0), "a vertex's own");
    assert_eq!(
        sloped.z_at(v(2.5, 0.0)),
        Some(12.5),
        "along the edge by length"
    );
    assert_eq!(
        sloped.z_at(v(5.0, 5.0)),
        None,
        "inside a sloping area: none"
    );
    assert_eq!(sloped.level(), None);
    let level = ZPlaces::of([&area(&SQUARE, Some(&[7.0; 4]))]);
    assert_eq!(
        level.z_at(v(5.0, 5.0)),
        Some(7.0),
        "inside a level area: its level"
    );
    assert_eq!(z_of(level.lift(point(5.0, 5.0))), Some(7.0));
}

#[test]
fn where_inputs_meet_the_first_gives_the_z() {
    let a = area(&SQUARE, Some(&[1.0; 4]));
    let b = area(
        &[(10.0, 0.0), (20.0, 0.0), (20.0, 10.0), (10.0, 10.0)],
        Some(&[2.0; 4]),
    );
    assert_eq!(ZPlaces::of([&a, &b]).z_at(v(10.0, 0.0)), Some(1.0));
    assert_eq!(ZPlaces::of([&b, &a]).z_at(v(10.0, 0.0)), Some(2.0));
}

#[test]
fn a_result_with_a_vertex_without_a_z_is_written_xy() {
    let places = ZPlaces::of([&area(&SQUARE, Some(&[10.0, 20.0, 20.0, 10.0]))]);
    // Every vertex on the input: carried.
    let half = area(&[(0.0, 0.0), (5.0, 0.0), (5.0, 10.0), (0.0, 10.0)], None);
    let Lifted::Carried(Shape::Polygon { pts, .. }) = places.lift(half) else {
        panic!("carried")
    };
    assert_eq!(
        pts.zs(),
        Some(vec![Some(10.0), Some(15.0), Some(15.0), Some(10.0)])
    );
    // A vertex off it: XY, a Z the operation gave the others goes too.
    let off = area(
        &[(0.0, 0.0), (5.0, 0.0), (5.0, 5.0)],
        Some(&[10.0, 15.0, 3.0]),
    );
    let Lifted::Missing(Shape::Polygon { pts, .. }) = places.lift(off) else {
        panic!("missing")
    };
    assert!(!pts.has_z());
    // Inputs without Zs leave the result as made.
    let plain = ZPlaces::of([&area(&SQUARE, None)]);
    assert!(!plain.any());
    assert!(matches!(plain.lift(point(1.0, 1.0)), Lifted::Plane(_)));
}

#[test]
fn a_circle_takes_the_level_alone() {
    let circle = Shape::Circle {
        c: v(5.0, 5.0),
        r: 1.0,
        z: None,
    };
    let level = ZPlaces::of([&area(&SQUARE, Some(&[4.0; 4]))]);
    assert!(matches!(
        level.lift(circle.clone()),
        Lifted::Carried(Shape::Circle { z: Some(4.0), .. })
    ));
    let sloped = ZPlaces::of([&area(&SQUARE, Some(&[1.0, 2.0, 3.0, 4.0]))]);
    assert!(matches!(
        sloped.lift(circle),
        Lifted::Missing(Shape::Circle { z: None, .. })
    ));
}
