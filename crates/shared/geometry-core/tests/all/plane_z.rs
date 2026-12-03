//! The level plane of a circle, an arc, an ellipse, a text, a hatch, a block's placing, a leader, a table and an image
//! (docs/adr/9407 decision 18, plan/geometri.md GM-27): the core's JSON reads and writes its `z`; Taşı, Döndür,
//! Aynala and Ölçekle keep it (a scale does not scale Z, decision 3); the pieces Kır, Buda, Ötele and Patlat cut from
//! such an object lie in its plane; Birleştir makes one circle only of arcs in one plane; and Çizimi temizle finds no
//! repeat across two planes.

use kentos_geometry_core::Vec2;
use kentos_geometry_core::api::json::{FromJson, Json, to_string};
use kentos_geometry_core::entity::{Entity, Shape};
use kentos_geometry_core::geom::affine::{mirror, rotation, scaling, translation};
use kentos_geometry_core::geom::intersect::Edge;
use kentos_geometry_core::ops::breaking::break_entity;
use kentos_geometry_core::ops::curve_cuts::{Cut, Geometry};
use kentos_geometry_core::ops::explode::explode_entity;
use kentos_geometry_core::ops::join::{join_entities, simplest};
use kentos_geometry_core::ops::offset::offset_entity;
use kentos_geometry_core::ops::split::cleanup_findings;
use kentos_geometry_core::ops::transform::transform_shape;
use kentos_geometry_core::ops::trim::trim_entity;
use kentos_geometry_core::text::Font;

/// A Z far from 0 with a fraction, on TM coordinates: a value no default could give.
const Z: f64 = 1043.25;

/// Each kind in its plane at [`Z`], as the core writes it.
const KINDS: [&str; 9] = [
    r#"{"kind":"circle","c":{"x":486520,"y":4420200},"r":12.5,"z":1043.25}"#,
    r#"{"kind":"arc","c":{"x":486520,"y":4420200},"r":12.5,"a0":0.3,"a1":6.1,"z":1043.25}"#,
    r#"{"kind":"ellipse","c":{"x":486520,"y":4420200},"major":{"x":10,"y":-3},"ratio":0.4,"t0":1,"t1":4,"z":1043.25}"#,
    r#"{"kind":"text","p":{"x":486520,"y":4420200},"text":"A","height":1,"rotation":0,"z":1043.25}"#,
    r#"{"kind":"hatch","ring":[{"x":486520,"y":4420200},{"x":486530,"y":4420200},{"x":486525,"y":4420210}],"pattern":{"type":"solid","angle":0,"spacing":1},"z":1043.25}"#,
    r#"{"kind":"insert","block":"p","p":{"x":486520,"y":4420200},"scale":1,"rotation":0,"z":1043.25}"#,
    r#"{"kind":"leader","pts":[{"x":486520,"y":4420200},{"x":486528,"y":4420206}],"text":"A","height":2,"rotation":30,"z":1043.25}"#,
    r#"{"kind":"table","p":{"x":486520,"y":4420200},"rotation":0,"height":1,"rows":[2],"columns":[6],"cells":[["Ad"]],"z":1043.25}"#,
    r#"{"kind":"image","p":{"x":486520,"y":4420200},"width":40,"height":30,"rotation":0.5,"asset":"resim-0011223344556677","z":1043.25}"#,
];

fn read(text: &str) -> Entity {
    Entity::from_json(&Json::parse(text).expect("JSON")).expect("an entity")
}

fn pieces(cut: Cut) -> Vec<Entity> {
    match cut {
        Cut::Pieces(p) => p,
        Cut::Error(e) => panic!("{e}"),
    }
}

fn one(g: Geometry) -> Entity {
    match g {
        Geometry::Ok(e) => e,
        Geometry::Error(e) => panic!("{e}"),
    }
}

/// Whether every point of `s` lies at `z`: a kind in a plane by its own, a line by its ends, a path by its vertices.
fn lies_at(s: &Shape, z: f64) -> bool {
    let all = |c: &kentos_geometry_core::coords::Coords| (0..c.len()).all(|i| c.z_at(i) == Some(z));
    match s {
        Shape::Line { za, zb, .. } => *za == Some(z) && *zb == Some(z),
        Shape::Point { z: own, .. } => *own == Some(z),
        Shape::Polyline { pts, holes, .. } | Shape::Polygon { pts, holes, .. } => {
            all(pts) && holes.iter().flatten().all(|h| all(&h.pts))
        }
        Shape::Spline { pts, .. } => all(pts),
        other => other.plane_z() == Some(z),
    }
}

#[test]
fn the_json_reads_and_writes_each_kinds_plane() {
    for text in KINDS {
        let e = read(text);
        assert_eq!(e.shape.plane_z(), Some(Z), "{text}");
        // Read into the shape, not carried among the other fields.
        assert!(e.rest.iter().all(|(k, _)| k != "z"), "{text}: {:?}", e.rest);
        let written = to_string(&e);
        assert!(written.contains(r#""z":1043.25"#), "{written}");
        assert_eq!(read(&written), e, "{written}");
        // An XY one has none and writes none.
        let plain = read(&text.replace(r#","z":1043.25"#, ""));
        assert_eq!(plain.shape.plane_z(), None, "{text}");
        assert!(!to_string(&plain).contains(r#""z""#), "{text}");
    }
}

#[test]
fn a_move_a_turn_a_mirror_and_a_scale_keep_the_plane() {
    let o = Vec2::new(486520.0, 4420200.0);
    let maps = [
        translation(3.0, -4.0),
        rotation(0.7, o),
        mirror(o, Vec2::new(486530.0, 4420205.0)),
        scaling(2.5, o),
    ];
    for text in KINDS {
        let e = read(text);
        for m in &maps {
            let moved = transform_shape(&e.shape, m);
            assert_eq!(moved.plane_z(), Some(Z), "{text} under {m:?}: {moved:?}");
        }
    }
}

#[test]
fn the_pieces_cut_from_an_object_in_a_plane_lie_in_it() {
    let circle = read(r#"{"kind":"circle","c":{"x":0,"y":0},"r":10,"z":7.5}"#);
    let ellipse = read(
        r#"{"kind":"ellipse","c":{"x":0,"y":0},"major":{"x":10,"y":0},"ratio":0.5,"t0":0,"t1":6.283185307179586,"z":7.5}"#,
    );
    let across = Edge::Seg {
        a: Vec2::new(0.0, -20.0),
        b: Vec2::new(0.0, 20.0),
    };
    let mut cut: Vec<(&str, Vec<Entity>)> = vec![
        (
            "Kır a circle",
            pieces(break_entity(
                &circle,
                Vec2::new(10.0, 0.0),
                Vec2::new(0.0, 10.0),
            )),
        ),
        (
            "Kır an ellipse",
            pieces(break_entity(
                &ellipse,
                Vec2::new(10.0, 0.0),
                Vec2::new(0.0, 5.0),
            )),
        ),
        (
            "Buda an ellipse",
            pieces(trim_entity(&ellipse, Vec2::new(10.0, 0.0), &[across])),
        ),
        (
            "Ötele a circle",
            vec![one(offset_entity(&circle.shape, 2.0, Vec2::new(20.0, 0.0)))],
        ),
        (
            "Ötele an ellipse",
            vec![one(offset_entity(
                &ellipse.shape,
                1.0,
                Vec2::new(20.0, 0.0),
            ))],
        ),
    ];
    let leader = read(
        r#"{"kind":"leader","pts":[{"x":0,"y":0},{"x":4,"y":3},{"x":9,"y":3}],"text":"A","height":0.5,"rotation":0,"z":7.5}"#,
    );
    cut.push((
        "Patlat a leader",
        pieces(explode_entity(&leader.shape, "", Font::DEFAULT)),
    ));
    for (what, list) in cut {
        assert!(!list.is_empty(), "{what}: no pieces");
        for p in list {
            assert!(lies_at(&p.shape, 7.5), "{what}: {:?}", p.shape);
        }
    }
}

#[test]
fn arcs_of_one_circle_are_one_circle_only_in_one_plane() {
    let pi = std::f64::consts::PI;
    let half = |id: u32, a0: f64, a1: f64, z: Option<f64>| {
        let z = z.map(|z| format!(r#","z":{z}"#)).unwrap_or_default();
        read(&format!(
            r#"{{"id":{id},"kind":"arc","c":{{"x":0,"y":0}},"r":10,"a0":{a0},"a1":{a1}{z}}}"#
        ))
    };
    let joined = |z1: Option<f64>, z2: Option<f64>| {
        let members = [half(1, 0.0, pi, z1), half(2, pi, 2.0 * pi, z2)];
        let joined = join_entities(&members, 1e-9).expect("joined");
        let shapes: Vec<Shape> = members.iter().map(|m| m.shape.clone()).collect();
        simplest(&joined.groups[0].geometry.shape, &shapes, 1e-9)
    };
    assert_eq!(
        joined(Some(4.5), Some(4.5)),
        Shape::Circle {
            c: Vec2::new(0.0, 0.0),
            r: 10.0,
            z: Some(4.5)
        }
    );
    // At two Zs (its edges up kept), or an arc with a Z and one without: a path that keeps the Z, never one circle in
    // the first arc's plane.
    for (z1, z2) in [(Some(4.5), Some(6.0)), (None, Some(6.0))] {
        let Shape::Polygon { pts, .. } = joined(z1, z2) else {
            panic!("a closed path for {z1:?} and {z2:?}")
        };
        let zs: Vec<Option<f64>> = pts.with_z().map(|(_, z)| z).collect();
        assert!(zs.contains(&Some(6.0)), "{zs:?}");
        assert!(z1.is_none() || zs.contains(&z1), "{zs:?}");
    }
}

#[test]
fn an_object_at_another_z_is_no_repeat() {
    let circle = |id: u32, z: &str| {
        read(&format!(
            r#"{{"id":{id},"kind":"circle","layerId":"a","c":{{"x":0,"y":0}},"r":10{z}}}"#
        ))
    };
    let text = |id: u32, z: &str| {
        read(&format!(
            r#"{{"id":{id},"kind":"text","layerId":"a","p":{{"x":0,"y":0}},"text":"A","height":1,"rotation":0{z}}}"#
        ))
    };
    for of in [circle, text] {
        let at = |id, z| of(id, z);
        assert_eq!(
            cleanup_findings(&[at(1, r#","z":1"#), at(2, r#","z":1"#)]).repeats,
            vec![Json::Num(2.0)]
        );
        assert!(
            cleanup_findings(&[at(1, r#","z":1"#), at(2, r#","z":2"#)])
                .repeats
                .is_empty()
        );
        assert!(
            cleanup_findings(&[at(1, r#","z":1"#), at(2, "")])
                .repeats
                .is_empty()
        );
    }
}
