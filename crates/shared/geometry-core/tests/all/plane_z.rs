//! The level plane of a circle, an arc, an ellipse, a text, a hatch, a block's placing, a leader, a table and an image
//! (docs/adr/9407 decision 18, plan/geometri.md GM-27): the core's JSON reads and writes its `z`; Taşı, Döndür,
//! Aynala and Ölçekle keep it (a scale does not scale Z, decision 3); the pieces Kır, Buda, Ötele and Patlat cut from
//! such an object lie in its plane; Birleştir makes one circle only of arcs in one plane; and Çizimi temizle finds no
//! repeat across two planes. What an operation puts down lies at its source's Z there (decision 19): Böl's places, a
//! circle's and a full ellipse's area, and Patlat's pieces of a block in its insert's plane, where the insert draws
//! them and a block path's object lies too (decision 27). Patlat's pieces of a
//! dimension lie in the plane its points share, a level mark's at its one Z; a dimension whose points share none
//! explodes in plan (decision 26).

use kentos_geometry_core::Vec2;
use kentos_geometry_core::api::json::{FromJson, Json, to_string};
use kentos_geometry_core::block::Blocks;
use kentos_geometry_core::coords::Z as ZColumn;
use kentos_geometry_core::entity::{Entity, Shape};
use kentos_geometry_core::geom::affine::{mirror, rotation, scaling, translation};
use kentos_geometry_core::geom::intersect::Edge;
use kentos_geometry_core::ops::areas::area_of_entity;
use kentos_geometry_core::ops::breaking::break_entity;
use kentos_geometry_core::ops::curve_cuts::{Cut, Geometry};
use kentos_geometry_core::ops::explode::explode_entity;
use kentos_geometry_core::ops::join::{join_entities, simplest};
use kentos_geometry_core::ops::offset::offset_entity;
use kentos_geometry_core::ops::path::{Division, DivisionEnds, division_places};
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

// ── What an operation puts down lies at its source's Z there (docs/adr/9407 decision 19) ──

/// Böl's places' Zs: `parts` equal parts of `e`, from its start.
fn division_zs(e: &Entity, parts: f64) -> Vec<Option<f64>> {
    division_places(
        &e.shape,
        &Division::Parts(parts),
        false,
        None,
        DivisionEnds::None,
    )
    .iter()
    .map(|p| p.z)
    .collect()
}

#[test]
fn bol_places_take_the_objects_z_there() {
    // A line climbing 4 m over its 10 m, on TM coordinates.
    let line = read(
        r#"{"kind":"line","a":{"x":486500,"y":4412300,"z":1043.25},"b":{"x":486510,"y":4412300,"z":1047.25}}"#,
    );
    assert_eq!(
        division_zs(&line, 4.0),
        [1044.25, 1045.25, 1046.25].map(Some).to_vec()
    );
    // An area's ring: a place at a vertex takes the vertex's own Z; the closing edge runs from the last vertex to the
    // first.
    let square = read(
        r#"{"kind":"polygon","pts":[{"x":486520,"y":4412300,"z":1043.25},{"x":486524,"y":4412300,"z":1044.25},{"x":486524,"y":4412304,"z":1045.25},{"x":486520,"y":4412304,"z":1044.25}]}"#,
    );
    assert_eq!(
        division_zs(&square, 8.0),
        [
            1043.25, 1043.75, 1044.25, 1044.75, 1045.25, 1044.75, 1044.25, 1043.75
        ]
        .map(Some)
        .to_vec()
    );
    // A circle, an arc and an ellipse lie in their plane: every place at its Z; in plan, none.
    for text in &KINDS[..3] {
        let zs = division_zs(&read(text), 4.0);
        assert!(
            !zs.is_empty() && zs.iter().all(|z| *z == Some(Z)),
            "{text}: {zs:?}"
        );
        let plain = read(&text.replace(r#","z":1043.25"#, ""));
        assert!(
            division_zs(&plain, 4.0).iter().all(Option::is_none),
            "{text}"
        );
    }
    // An edge one of whose ends has no Z gives none between them: no Z is made up (§6).
    let half = read(
        r#"{"kind":"line","a":{"x":486500,"y":4412330,"z":1043.25},"b":{"x":486508,"y":4412330,"z":null}}"#,
    );
    assert_eq!(division_zs(&half, 4.0), vec![None; 3]);
}

#[test]
fn a_circles_and_a_full_ellipses_area_lie_in_their_plane() {
    let full = r#"{"kind":"ellipse","c":{"x":486520,"y":4420200},"major":{"x":10,"y":-3},"ratio":0.4,"t0":0,"t1":6.283185307179586,"z":1043.25}"#;
    for text in [KINDS[0], full] {
        let area = area_of_entity(&read(text).shape).expect("an area");
        assert_eq!(area.outer.pts.z(), &ZColumn::Level(Z), "{text}");
        let plain =
            area_of_entity(&read(&text.replace(r#","z":1043.25"#, "")).shape).expect("an area");
        assert!(!plain.outer.pts.has_z(), "{text}");
    }
}

/// A definition of each kind of piece: a line, a circle and a NURBS curve in plan, a path with Zs from the base
/// point, a multi-point, an insert of another block without a Z and one with, and an attribute.
fn lifting_blocks() -> Blocks {
    let post = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5401";
    Blocks::from_json(
        &Json::parse(&format!(
            r#"[{{"id":"{post}","name":"Direk","base":{{"x":0,"y":0}},
              "entities":[{{"kind":"circle","id":1,"layerId":"","attrs":{{}},"c":{{"x":0,"y":0}},"r":0.3}}]}},
            {{"id":"0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5402","name":"Kapı","base":{{"x":0,"y":0}},
              "entities":[
                {{"kind":"line","id":1,"layerId":"","attrs":{{}},"a":{{"x":0,"y":0}},"b":{{"x":1,"y":0}}}},
                {{"kind":"circle","id":2,"layerId":"","attrs":{{}},"c":{{"x":0,"y":0}},"r":0.3}},
                {{"kind":"nurbs","id":3,"layerId":"","attrs":{{}},"degree":1,"ctrl":[{{"x":0,"y":0}},{{"x":2,"y":1}}],
                  "knots":[0,0,1,1],"closed":false,"periodic":false}},
                {{"kind":"polyline","id":4,"layerId":"","attrs":{{}},"pts":[{{"x":0,"y":0,"z":0}},{{"x":2,"y":0,"z":0.5}}]}},
                {{"kind":"point","id":5,"layerId":"","attrs":{{}},"p":{{"x":0,"y":2}},"parts":[{{"p":{{"x":1,"y":2}}}}]}},
                {{"kind":"insert","id":6,"layerId":"","attrs":{{}},"block":"{post}","p":{{"x":3,"y":0}},"scale":1,"rotation":0}},
                {{"kind":"insert","id":7,"layerId":"","attrs":{{}},"block":"{post}","p":{{"x":4,"y":0}},"scale":1,"rotation":0,"z":2}}
              ],
              "attributes":[{{"tag":"NO","value":"K-1","p":{{"x":0,"y":-1}},"height":0.2,"rotation":0}}]}}]"#
        ))
        .expect("JSON"),
    )
    .expect("the definitions")
}

/// Every Z of a piece, in its order: a line's ends, a path's vertices, a NURBS curve's control points, a point's and
/// its other points', a kind in a plane its plane's.
fn zs_of(s: &Shape) -> Vec<Option<f64>> {
    match s {
        Shape::Line { za, zb, .. } => vec![*za, *zb],
        Shape::Polyline { pts, .. } => pts.with_z().map(|(_, z)| z).collect(),
        Shape::Nurbs { ctrl, .. } => ctrl.with_z().map(|(_, z)| z).collect(),
        Shape::Point { z, parts, .. } => std::iter::once(*z)
            .chain(parts.iter().flatten().map(|q| q.z))
            .collect(),
        other => vec![other.plane_z()],
    }
}

#[test]
fn patlat_puts_a_blocks_pieces_in_its_inserts_plane() {
    let insert = |z: &str| {
        read(&format!(
            r#"{{"kind":"insert","block":"0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5402","p":{{"x":486500,"y":4412300}},"scale":2,"rotation":0.5{z}}}"#
        ))
    };
    let zs = |e: &Entity| match lifting_blocks().explode(e) {
        Cut::Pieces(p) => p.iter().map(|p| zs_of(&p.shape)).collect::<Vec<_>>(),
        Cut::Error(e) => panic!("{e}"),
    };
    let s = Some(Z);
    // A piece in plan lies in the insert's plane; a piece's own Zs rise by it (its scale leaves Z alone, decision 3);
    // a nested insert's own Z too; the attribute's text in the plane.
    assert_eq!(
        zs(&insert(r#","z":1043.25"#)),
        vec![
            vec![s, s],
            vec![s],
            vec![s, s],
            vec![s, Some(Z + 0.5)],
            vec![s, s],
            vec![s],
            vec![Some(Z + 2.0)],
            vec![s],
        ]
    );
    // An insert in plan leaves its pieces' Zs as they are.
    assert_eq!(
        zs(&insert("")),
        vec![
            vec![None, None],
            vec![None],
            vec![None, None],
            vec![Some(0.0), Some(0.5)],
            vec![None, None],
            vec![None],
            vec![Some(2.0)],
            vec![None],
        ]
    );
}

/// The pieces an insert draws, a text of its block marked as an annotation and the object a block path names in it
/// lie where Patlat puts them (decision 19): the drawing and every export of an insert as its objects read them so
/// (decision 27).
#[test]
fn an_inserts_pieces_and_a_block_paths_object_lie_in_its_plane() {
    let insert = |z: &str| {
        read(&format!(
            r#"{{"kind":"insert","block":"0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5402","p":{{"x":486500,"y":4412300}},"scale":2,"rotation":0.5{z}}}"#
        ))
        .shape
    };
    let blocks = lifting_blocks();
    let zs = |s: &Shape| {
        blocks
            .expand(s)
            .iter()
            .map(|p| zs_of(&p.shape))
            .collect::<Vec<_>>()
    };
    let s = Some(Z);
    let raised = insert(r#","z":1043.25"#);
    // The nested inserts' pieces are Direk's circles: the one without a Z in the insert's plane, the other 2 above it.
    assert_eq!(
        zs(&raised),
        vec![
            vec![s, s],
            vec![s],
            vec![s, s],
            vec![s, Some(Z + 0.5)],
            vec![s, s],
            vec![s],
            vec![Some(Z + 2.0)],
            vec![s],
        ]
    );
    assert_eq!(
        zs(&insert("")),
        vec![
            vec![None, None],
            vec![None],
            vec![None, None],
            vec![Some(0.0), Some(0.5)],
            vec![None, None],
            vec![None],
            vec![Some(2.0)],
            vec![None],
        ]
    );
    let path = |insert: &Shape, path: &[u32]| blocks.piece(insert, path).map(|p| zs_of(&p));
    assert_eq!(path(&raised, &[0]), Some(vec![s, s]));
    assert_eq!(path(&raised, &[3]), Some(vec![s, Some(Z + 0.5)]));
    assert_eq!(path(&raised, &[5, 0]), Some(vec![s]));
    assert_eq!(path(&raised, &[6, 0]), Some(vec![Some(Z + 2.0)]));
    assert_eq!(path(&insert(""), &[6, 0]), Some(vec![Some(2.0)]));

    let noted = Blocks::from_json(
        &Json::parse(
            r#"[{"id":"0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5403","name":"Not","base":{"x":0,"y":0},
              "entities":[{"kind":"text","id":1,"layerId":"","attrs":{},"p":{"x":0,"y":0},"text":"A","height":1,
                "rotation":0,"_annotationIndex":0}]}]"#,
        )
        .expect("JSON"),
    )
    .expect("the definition");
    let mut seen = Vec::new();
    let visited = noted.try_visit_annotations::<()>(
        &read(
            r#"{"kind":"insert","block":"0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5403","p":{"x":486500,"y":4412300},"scale":1,"rotation":0,"z":1043.25}"#,
        )
        .shape,
        |piece| {
            seen.extend(piece.map(|p| zs_of(&p.shape)));
            Ok(true)
        },
    );
    assert_eq!((visited, seen), (Ok(true), vec![vec![s]]));
}

#[test]
fn a_piece_in_plan_takes_the_plane_at_every_point_and_part() {
    let mut points =
        read(r#"{"kind":"point","p":{"x":0,"y":0},"parts":[{"p":{"x":1,"y":1}}]}"#).shape;
    points.put_in_plane(Some(Z));
    assert_eq!(zs_of(&points), vec![Some(Z), Some(Z)]);
    let mut path = read(
        r#"{"kind":"polyline","pts":[{"x":0,"y":0},{"x":1,"y":0}],"parts":[{"pts":[{"x":5,"y":0},{"x":6,"y":0}]}]}"#,
    )
    .shape;
    path.put_in_plane(Some(Z));
    let Shape::Polyline { pts, parts, .. } = &path else {
        panic!("{path:?}");
    };
    assert_eq!(pts.z(), &ZColumn::Level(Z));
    assert!(
        parts
            .iter()
            .flatten()
            .all(|q| q.pts.z() == &ZColumn::Level(Z)),
        "{parts:?}"
    );
    let mut curve = read(
        r#"{"kind":"nurbs","degree":1,"ctrl":[{"x":0,"y":0},{"x":4,"y":0}],"knots":[0,0,1,1],"closed":false,"periodic":false,"fit":[{"x":0,"y":0},{"x":4,"y":0}]}"#,
    )
    .shape;
    curve.put_in_plane(Some(Z));
    let Shape::Nurbs { ctrl, fit, .. } = &curve else {
        panic!("{curve:?}");
    };
    assert_eq!(ctrl.z(), &ZColumn::Level(Z));
    assert_eq!(fit.as_ref().map(|f| f.z()), Some(&ZColumn::Level(Z)));
    // One with a Z anywhere keeps its own.
    let mut half =
        read(r#"{"kind":"point","p":{"x":0,"y":0,"z":null},"parts":[{"p":{"x":1,"y":1,"z":4}}]}"#)
            .shape;
    half.put_in_plane(Some(Z));
    assert_eq!(zs_of(&half), vec![None, Some(4.0)]);
}

/// A dimension's JSON at TM coordinates (`a`, `b`, `c` from (486500, 4412300)), its other fields as given. Its two
/// points are one list (docs/adr/9407 decision 16): beside a point with a Z the other's none is written `null`.
fn dimension(a: (f64, f64, Option<f64>), b: (f64, f64, Option<f64>), more: &str) -> Entity {
    let listed = a.2.is_some() || b.2.is_some();
    let point = |(x, y, z): (f64, f64, Option<f64>)| {
        let z = match z {
            Some(z) => format!(r#","z":{z}"#),
            None if listed => r#","z":null"#.to_owned(),
            None => String::new(),
        };
        format!(r#"{{"x":{},"y":{}{z}}}"#, 486_500.0 + x, 4_412_300.0 + y)
    };
    read(&format!(
        r#"{{"kind":"dimension","a":{},"b":{},{more}}}"#,
        point(a),
        point(b)
    ))
}

#[test]
fn patlat_puts_a_dimensions_pieces_in_the_plane_its_points_share() {
    let explode = |e: &Entity| pieces(explode_entity(&e.shape, "1.000", Font::DEFAULT));
    let z = Some(Z);
    let aligned = r#""offset":3,"height":1,"arrow":"closed""#;
    let angular =
        r#""c":{"x":486500,"y":4412300},"offset":8,"height":1,"style":"angular","arrow":"closed""#;
    let slope = r#""offset":1,"height":1,"style":"slope""#;
    let level = r#""offset":0,"height":0.5,"style":"elevation""#;
    // Each piece in the plane: a line's two ends, an arc's, an arrowhead's (a solid hatch) and the value's.
    for (what, e, at) in [
        (
            "hizalı",
            dimension((0.0, 0.0, z), (10.0, 0.0, z), aligned),
            Z,
        ),
        ("açı", dimension((5.0, 0.0, z), (0.0, 5.0, z), angular), Z),
        (
            "düz eğim",
            dimension((0.0, 0.0, z), (40.0, 0.0, z), slope),
            Z,
        ),
        // A level mark's other point is its own drawing's: its one Z is its plane.
        (
            "kot işareti",
            dimension((0.0, 0.0, z), (3.0, 1.0, None), level),
            Z,
        ),
        // 0 is a Z, not none.
        (
            "sıfırda",
            dimension((0.0, 0.0, Some(0.0)), (10.0, 0.0, Some(0.0)), aligned),
            0.0,
        ),
    ] {
        let out = explode(&e);
        assert!(out.len() > 1, "{what}: {out:?}");
        for p in &out {
            assert!(lies_at(&p.shape, at), "{what}: {:?}", p.shape);
        }
        let has = |kind: fn(&Shape) -> bool| out.iter().any(|p| kind(&p.shape));
        assert!(has(|s| matches!(s, Shape::Text { .. })), "{what}");
        if what == "açı" {
            assert!(has(|s| matches!(s, Shape::Arc { .. })), "{what}");
        }
        if what == "hizalı" {
            assert!(has(|s| matches!(s, Shape::Hatch { .. })), "{what}");
        }
    }
    // Points not at one Z: the Zs are the dimension's values (a slope's elevations), its pieces in plan.
    for (what, e) in [
        (
            "eğim",
            dimension((0.0, 0.0, z), (40.0, 0.0, Some(Z + 1.5)), slope),
        ),
        (
            "bir ucu kotlu",
            dimension((0.0, 0.0, z), (10.0, 0.0, None), aligned),
        ),
        (
            "öbür ucu kotlu",
            dimension((0.0, 0.0, None), (10.0, 0.0, z), aligned),
        ),
        (
            "açının kolları ayrı kotta",
            dimension((5.0, 0.0, z), (0.0, 5.0, Some(Z + 0.5)), angular),
        ),
        (
            "kotsuz",
            dimension((0.0, 0.0, None), (10.0, 0.0, None), aligned),
        ),
    ] {
        let out = explode(&e);
        assert!(out.len() > 1, "{what}: {out:?}");
        assert!(out.iter().all(|p| !p.shape.has_z()), "{what}: {out:?}");
    }
}
