//! The Zs a corner of two sides gives (docs/adr/9407 §3): a moved end takes its side's Z along it, past the side's
//! end by its grade; the cut's ends take their sides' the same way; a kept end keeps its own Z, the same number; an XY
//! side gives none. Two lines, one path's two ends, Tüm köşeler and the piece without Kırp. A fillet's arc lies in a
//! plane only where its two ends' Zs are one (decision 19).
use super::*;
use kentos_commands::DocumentSnapshotV1;
use serde_json::{Value, json};

fn drawing(entities: Value) -> Document {
    let mut raw: Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/interaction/v1/objects.kcad"
    ))
    .unwrap();
    raw["entities"] = entities;
    Document::from_snapshot(DocumentSnapshotV1::from_json(&raw.to_string()).unwrap()).unwrap()
}

/// A line from `a` to `b`, with its ends' Zs or none.
fn line(id: u32, a: [f64; 2], b: [f64; 2], z: Option<[f64; 2]>) -> Value {
    let mut l = json!({"kind":"line","id":id,"layerId":"cizim","attrs":{},"a":{"x":a[0],"y":a[1]},"b":{"x":b[0],"y":b[1]}});
    if let Some([za, zb]) = z {
        l["za"] = json!(za);
        l["zb"] = json!(zb);
    }
    l
}

/// A vertex as expected: its place, its Z and whether the corner kept it (then its Z is the same number).
struct V(f64, f64, Option<f64>, bool);

fn kept(x: f64, y: f64, z: Option<f64>) -> V {
    V(x, y, z, true)
}

fn made(x: f64, y: f64, z: Option<f64>) -> V {
    V(x, y, z, false)
}

/// Each vertex where expected within 10⁻⁹ m; a kept one's Z the same number, a made one's within 10⁻⁹ m.
fn check(s: &Shape, want: &[V]) {
    let got: Vec<(Vec2, Option<f64>)> = match s {
        Shape::Line { a, b, za, zb } => vec![(*a, *za), (*b, *zb)],
        Shape::Polyline { pts, .. } | Shape::Polygon { pts, .. } => pts.with_z().collect(),
        other => panic!("not a straight piece: {other:?}"),
    };
    assert_eq!(got.len(), want.len(), "{s:?}");
    for (i, ((p, z), w)) in got.iter().zip(want).enumerate() {
        assert!(
            hypot(p.x - w.0, p.y - w.1) <= 1e-9,
            "vertex {i} at {p:?}: {s:?}"
        );
        let same = match (z, w.2) {
            (Some(z), Some(want)) if w.3 => z.to_bits() == want.to_bits(),
            (Some(z), Some(want)) => (z - want).abs() <= 1e-9,
            (None, None) => true,
            _ => false,
        };
        assert!(same, "vertex {i}: Z {z:?}, expected {:?}: {s:?}", w.2);
    }
}

/// The two lines' corner at (10, 0): the first rises 1 m per metre east, the second 1 m per metre north from 20 m.
fn two_lines() -> Document {
    drawing(json!([
        line(1, [0., 0.], [10., 0.], Some([0., 10.])),
        line(2, [10., 0.], [10., 10.], Some([20., 30.]))
    ]))
}

fn corner_of(doc: &Document, a: [f64; 2], b: [f64; 2]) -> Corner {
    lines_corner(
        doc,
        (Slot(1), Vec2::new(a[0], a[1])),
        (Slot(2), Vec2::new(b[0], b[1])),
    )
    .expect("a corner")
}

#[test]
fn a_chamfer_of_two_lines_gives_the_moved_ends_and_the_cut_their_lines_zs() {
    let doc = two_lines();
    let c = corner_of(&doc, [2., 0.], [10., 8.]);
    let done = done(&c, Size::Cut(2., 3.), &doc).expect("cut");
    let [(first, one), (second, two)] = &done.updates[..] else {
        panic!("two lines change");
    };
    assert_eq!((*first, *second), (Slot(1), Slot(2)));
    check(one, &[kept(0., 0., Some(0.)), made(8., 0., Some(8.))]);
    // The second keeps its direction: the corner was at its start.
    check(two, &[made(10., 3., Some(23.)), kept(10., 10., Some(30.))]);
    let (from, cut) = done.add.as_ref().expect("the cut");
    assert_eq!(*from, Slot(1));
    check(cut, &[made(8., 0., Some(8.)), made(10., 3., Some(23.))]);
}

#[test]
fn a_fillet_of_two_lines_gives_the_tangent_ends_their_lines_zs() {
    let doc = two_lines();
    let c = corner_of(&doc, [2., 0.], [10., 8.]);
    let done = done(&c, Size::Radius(2.), &doc).expect("rounded");
    check(
        &done.updates[0].1,
        &[kept(0., 0., Some(0.)), made(8., 0., Some(8.))],
    );
    check(
        &done.updates[1].1,
        &[made(10., 2., Some(22.)), kept(10., 10., Some(30.))],
    );
    assert!(matches!(done.add, Some((_, Shape::Arc { .. }))), "the arc");
}

#[test]
fn sides_that_stop_short_of_the_corner_carry_their_grade_on_to_it() {
    // The first ends 4 m before the corner, the second starts 5 m after it: both move past their ends.
    let doc = drawing(json!([
        line(1, [0., 0.], [6., 0.], Some([0., 6.])),
        line(2, [10., 5.], [10., 10.], Some([25., 30.]))
    ]));
    let c = corner_of(&doc, [2., 0.], [10., 8.]);
    let done = done(&c, Size::Cut(2., 3.), &doc).expect("cut");
    check(
        &done.updates[0].1,
        &[kept(0., 0., Some(0.)), made(8., 0., Some(8.))],
    );
    check(
        &done.updates[1].1,
        &[made(10., 3., Some(23.)), kept(10., 10., Some(30.))],
    );
    check(
        &done.add.expect("the cut").1,
        &[made(8., 0., Some(8.)), made(10., 3., Some(23.))],
    );
}

#[test]
fn an_xy_side_gives_none_and_the_other_side_its_own() {
    let doc = drawing(json!([
        line(1, [0., 0.], [10., 0.], None),
        line(2, [10., 0.], [10., 10.], Some([20., 30.]))
    ]));
    let c = corner_of(&doc, [2., 0.], [10., 8.]);
    let done = done(&c, Size::Cut(2., 3.), &doc).expect("cut");
    check(
        &done.updates[0].1,
        &[kept(0., 0., None), made(8., 0., None)],
    );
    check(
        &done.add.expect("the cut").1,
        &[made(8., 0., None), made(10., 3., Some(23.))],
    );
}

#[test]
fn one_paths_two_ends_close_it_each_free_end_taking_its_edges_z() {
    // The first edge rises 1 m per metre east; the last 1 m per metre south, from 30 m at (0, 10).
    let doc = drawing(
        json!([{"kind":"polyline","id":1,"layerId":"cizim","attrs":{},
        "pts":[{"x":0.,"y":0.},{"x":10.,"y":0.},{"x":10.,"y":10.},{"x":0.,"y":10.},{"x":0.,"y":2.}],
        "zs":[0.,10.,20.,30.,38.],"closed":false}]),
    );
    let c = lines_corner(
        &doc,
        (Slot(1), Vec2::new(5., 0.)),
        (Slot(1), Vec2::new(0., 5.)),
    )
    .expect("a corner");
    let done = done(&c, Size::Cut(2., 3.), &doc).expect("closed");
    assert!(done.add.is_none(), "the cut is the closing edge");
    let [(_, path)] = &done.updates[..] else {
        panic!("one path");
    };
    assert!(matches!(path, Shape::Polyline { closed: true, .. }));
    check(
        path,
        &[
            made(2., 0., Some(2.)),
            kept(10., 0., Some(10.)),
            kept(10., 10., Some(20.)),
            kept(0., 10., Some(30.)),
            made(0., 3., Some(37.)),
        ],
    );
}

#[test]
fn every_corner_of_lines_gives_each_moved_end_and_cut_its_lines_zs() {
    // A U: the third line is XY, so its end and the cut's end there have none.
    let doc = drawing(json!([
        line(1, [0., 0.], [10., 0.], Some([0., 10.])),
        line(2, [10., 0.], [10., 10.], Some([50., 60.])),
        line(3, [10., 10.], [0., 10.], None)
    ]));
    let all = line_corners(&doc, &[Slot(1), Slot(2), Slot(3)], Size::Cut(2., 3.));
    assert_eq!((all.done, all.skipped), (2, 0));
    let update = |s: Slot| &all.updates.iter().find(|u| u.0 == s).expect("changed").1;
    check(
        update(Slot(1)),
        &[kept(0., 0., Some(0.)), made(8., 0., Some(8.))],
    );
    check(
        update(Slot(2)),
        &[made(10., 3., Some(53.)), made(10., 8., Some(58.))],
    );
    check(update(Slot(3)), &[made(7., 10., None), kept(0., 10., None)]);
    let [(_, one), (_, two)] = &all.pieces[..] else {
        panic!("two cuts");
    };
    check(one, &[made(8., 0., Some(8.)), made(10., 3., Some(53.))]);
    check(two, &[made(10., 8., Some(58.)), made(7., 10., None)]);
}

#[test]
fn the_cut_without_kirp_takes_its_sides_zs_at_a_vertex_and_between_two_lines() {
    // An area's first vertex: the side before it is its last edge, from (0, 10) at 4 m.
    let doc = drawing(
        json!([{"kind":"polygon","id":1,"layerId":"cizim","attrs":{},
        "pts":[{"x":0.,"y":0.},{"x":10.,"y":0.},{"x":10.,"y":10.},{"x":0.,"y":10.}],
        "zs":[1.,2.,3.,4.]}]),
    );
    let c = path_corner(Slot(1), doc.get(Slot(1)).unwrap(), 0).expect("a corner");
    check(
        &piece(&c, Size::Cut(2., 3.), &doc).expect("the cut"),
        &[made(0., 2., Some(1.6)), made(3., 0., Some(1.3))],
    );
    let doc = two_lines();
    let c = corner_of(&doc, [2., 0.], [10., 8.]);
    check(
        &piece(&c, Size::Cut(2., 3.), &doc).expect("the cut"),
        &[made(8., 0., Some(8.)), made(10., 3., Some(23.))],
    );
}

/// The plane of the arc a corner gives.
fn arc_z(s: Option<&Shape>) -> Option<f64> {
    match s {
        Some(Shape::Arc { z, .. }) => *z,
        other => panic!("an arc, not {other:?}"),
    }
}

#[test]
fn a_fillets_arc_lies_in_a_plane_only_where_its_ends_zs_are_one() {
    // Level lines at one Z: the arc in their plane.
    let level = drawing(json!([
        line(1, [0., 0.], [10., 0.], Some([5., 5.])),
        line(2, [10., 0.], [10., 10.], Some([5., 5.]))
    ]));
    let rounded = done(
        &corner_of(&level, [2., 0.], [10., 8.]),
        Size::Radius(2.),
        &level,
    )
    .expect("rounded");
    assert_eq!(arc_z(rounded.add.as_ref().map(|a| &a.1)), Some(5.));
    // Graded lines whose Zs meet at the arc's ends (8 m at (8, 0) and at (10, 2)): in that plane too.
    let meeting = drawing(json!([
        line(1, [0., 0.], [10., 0.], Some([0., 10.])),
        line(2, [10., 0.], [10., 10.], Some([10., 0.]))
    ]));
    let rounded = done(
        &corner_of(&meeting, [2., 0.], [10., 8.]),
        Size::Radius(2.),
        &meeting,
    )
    .expect("rounded");
    let z = arc_z(rounded.add.as_ref().map(|a| &a.1)).expect("in a plane");
    assert!((z - 8.).abs() <= 1e-9, "{z}");
    // 8 m and 22 m: no plane holds the arc, it is in plan.
    let doc = two_lines();
    let rounded = done(
        &corner_of(&doc, [2., 0.], [10., 8.]),
        Size::Radius(2.),
        &doc,
    )
    .expect("rounded");
    assert_eq!(arc_z(rounded.add.as_ref().map(|a| &a.1)), None);
}

#[test]
fn every_corners_arcs_and_the_arc_without_kirp_lie_in_their_sides_plane() {
    // A U of level lines: both arcs at its Z.
    let doc = drawing(json!([
        line(1, [0., 0.], [10., 0.], Some([7.5, 7.5])),
        line(2, [10., 0.], [10., 10.], Some([7.5, 7.5])),
        line(3, [10., 10.], [0., 10.], Some([7.5, 7.5]))
    ]));
    let all = line_corners(&doc, &[Slot(1), Slot(2), Slot(3)], Size::Radius(2.));
    assert_eq!(all.pieces.len(), 2);
    for (_, piece) in &all.pieces {
        assert_eq!(arc_z(Some(piece)), Some(7.5));
    }
    // The third line in plan: the arc at its corner is too.
    let doc = drawing(json!([
        line(1, [0., 0.], [10., 0.], Some([7.5, 7.5])),
        line(2, [10., 0.], [10., 10.], Some([7.5, 7.5])),
        line(3, [10., 10.], [0., 10.], None)
    ]));
    let all = line_corners(&doc, &[Slot(1), Slot(2), Slot(3)], Size::Radius(2.));
    let zs: Vec<Option<f64>> = all.pieces.iter().map(|(_, p)| arc_z(Some(p))).collect();
    assert_eq!(zs, vec![Some(7.5), None]);
    // Without Kırp, an area's corner: a level ring gives its plane, a graded one none.
    for (zs, want) in [([4., 4., 4., 4.], Some(4.)), ([1., 2., 3., 4.], None)] {
        let doc = drawing(
            json!([{"kind":"polygon","id":1,"layerId":"cizim","attrs":{},
            "pts":[{"x":0.,"y":0.},{"x":10.,"y":0.},{"x":10.,"y":10.},{"x":0.,"y":10.}],
            "zs":zs}]),
        );
        let c = path_corner(Slot(1), doc.get(Slot(1)).unwrap(), 0).expect("a corner");
        assert_eq!(
            arc_z(piece(&c, Size::Radius(2.), &doc).as_ref()),
            want,
            "{zs:?}"
        );
    }
}
