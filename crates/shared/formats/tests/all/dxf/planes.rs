//! Another program's objects in a plane come in at their plane's Z, a curve at its points' Zs (docs/adr/9407 decision
//! 27): by the zero rule (the file's 0 is no elevation), in the world (a mirrored plane's Z runs the other way), none in
//! a tilted plane, a leader's only when its vertices share one. A block's insert keeps its Z; one scaled in Z whose
//! block carries heights, a circle's among them, is opened. Expected values are worked out by hand from the groups.

use super::*;

/// A circle's groups: its centre in its own plane (10, 20, 30), radius 1, the plane's normal when given.
fn circle(x: &str, y: &str, z: &str, normal: Option<[&str; 3]>) -> Vec<(i32, String)> {
    let mut g = groups(&[
        (0, "CIRCLE"),
        (8, "0"),
        (10, x),
        (20, y),
        (30, z),
        (40, "1"),
    ]);
    if let Some([nx, ny, nz]) = normal {
        g.extend(groups(&[(210, nx), (220, ny), (230, nz)]));
    }
    g
}

/// A leader's groups through two vertices at the Zs given.
fn leader_at(z0: &str, z1: &str) -> Vec<(i32, String)> {
    groups(&[
        (0, "LEADER"),
        (8, "0"),
        (40, "1"),
        (76, "2"),
        (10, "0"),
        (20, "0"),
        (30, z0),
        (10, "5"),
        (20, "5"),
        (30, z1),
    ])
}

/// An insert's groups: the block, where (its Z), its scale in X, Y and Z.
fn insert_of(name: &str, at: [&str; 3], scale: &str, z_scale: &str) -> Vec<(i32, String)> {
    groups(&[
        (0, "INSERT"),
        (8, "0"),
        (2, name),
        (10, at[0]),
        (20, at[1]),
        (30, at[2]),
        (41, scale),
        (42, scale),
        (43, z_scale),
    ])
}

#[test]
fn a_files_planes_and_curves_come_in_at_their_zs() {
    let mut e = Vec::new();
    e.extend(circle("1", "2", "12.5", None));
    // The file's 0: no elevation.
    e.extend(circle("1", "2", "0", None));
    // A mirrored plane (normal −Z): its X and its Z run the other way.
    e.extend(circle("3", "4", "5", Some(["0", "0", "-1"])));
    // A tilted one (normal +X): its plan view, no Z.
    e.extend(circle("0", "0", "7", Some(["1", "0", "0"])));
    e.extend(groups(&[
        (0, "ARC"),
        (8, "0"),
        (10, "0"),
        (20, "0"),
        (30, "-3.25"),
        (40, "2"),
        (50, "0"),
        (51, "90"),
    ]));
    e.extend(groups(&[
        (0, "ELLIPSE"),
        (8, "0"),
        (10, "0"),
        (20, "0"),
        (30, "4"),
        (11, "2"),
        (21, "0"),
        (31, "0"),
        (40, "0.5"),
        (41, "0"),
        (42, "6.283185307179586"),
    ]));
    e.extend(groups(&[
        (0, "TEXT"),
        (8, "0"),
        (10, "1"),
        (20, "1"),
        (30, "7"),
        (40, "0.5"),
        (1, "Kot"),
    ]));
    e.extend(groups(&[
        (0, "MTEXT"),
        (8, "0"),
        (10, "1"),
        (20, "3"),
        (30, "8"),
        (40, "0.5"),
        (1, "Not"),
    ]));
    e.extend(leader_at("2.5", "2.5"));
    e.extend(leader_at("1", "2"));
    // A curve's control points at their Zs, as another program writes them: a NURBS curve.
    e.extend(groups(&[
        (0, "SPLINE"),
        (8, "0"),
        (70, "8"),
        (71, "2"),
        (72, "6"),
        (73, "3"),
        (74, "0"),
        (40, "0"),
        (40, "0"),
        (40, "0"),
        (40, "1"),
        (40, "1"),
        (40, "1"),
        (10, "0"),
        (20, "0"),
        (30, "1"),
        (10, "1"),
        (20, "1"),
        (30, "2"),
        (10, "2"),
        (20, "0"),
        (30, "0"),
    ]));
    let r = dxf::read(&dxf_of(&[("ENTITIES", e)]), &DxfReadOptions::default()).expect("read");
    let planes: Vec<(&str, Option<f64>)> =
        r.entities.iter().map(|e| (e.kind(), e.plane_z())).collect();
    assert_eq!(
        planes[..10],
        [
            ("circle", Some(12.5)),
            ("circle", None),
            ("circle", Some(-5.0)),
            ("line", None),
            ("arc", Some(-3.25)),
            ("ellipse", Some(4.0)),
            ("text", Some(7.0)),
            ("text", Some(8.0)),
            ("leader", Some(2.5)),
            ("leader", None),
        ],
        "{:?}",
        r.entities
    );
    let Entity::Circle(mirrored) = &r.entities[2] else {
        panic!()
    };
    assert_eq!(mirrored.c, v(-3.0, 4.0));
    // The tilted circle's plan: a segment without Zs.
    assert_eq!(ends(&r.entities[3]), (None, None));
    // The leader's vertices at two Zs: no plane, said.
    assert!(
        noted(&r, "Kılavuz (LEADER)").is_some_and(|s| s.contains("köşeleri farklı kotlarda")),
        "{:?}",
        r.report.notes
    );
    // The curve's control points' Zs, its last at the file's 0 a height among others.
    let Entity::Nurbs(n) = &r.entities[10] else {
        panic!("{:?}", r.entities[10])
    };
    assert_eq!(n.zs, Some(vec![Some(1.0), Some(2.0), Some(0.0)]));
    assert_eq!(n.fit_zs, None);
    // Every object but the 0 and the tilted circle and the leader at two Zs counts as one with elevations.
    let facts: Vec<(&str, &str)> = r
        .report
        .source
        .iter()
        .map(|f| (f.label.as_str(), f.value.as_str()))
        .collect();
    assert!(facts.contains(&("Kotlu nesne", "8")), "{facts:?}");
}

#[test]
fn an_insert_keeps_its_z_and_one_scaled_in_z_over_heights_is_opened() {
    // KOTLU holds a circle at Z 5 (a height); DUZ a circle at the file's 0 (none).
    let mut blocks = groups(&[(0, "BLOCK"), (2, "KOTLU"), (70, "0"), (10, "0"), (20, "0")]);
    blocks.extend(circle("0", "0", "5", None));
    blocks.extend(groups(&[(0, "ENDBLK")]));
    blocks.extend(groups(&[
        (0, "BLOCK"),
        (2, "DUZ"),
        (70, "0"),
        (10, "0"),
        (20, "0"),
    ]));
    blocks.extend(circle("0", "0", "0", None));
    blocks.extend(groups(&[(0, "ENDBLK")]));
    let mut e = insert_of("KOTLU", ["10", "10", "10"], "2", "2");
    e.extend(insert_of("KOTLU", ["30", "30", "10"], "2", "1"));
    e.extend(insert_of("DUZ", ["50", "50", "100"], "2", "2"));
    let r = dxf::read(
        &dxf_of(&[("BLOCKS", blocks), ("ENTITIES", e)]),
        &DxfReadOptions::default(),
    )
    .expect("read");
    // Scaled ×2 in Z over a circle at 5: opened, the circle at 10 + 2 × 5 as the file puts it.
    let Entity::Circle(c) = &r.entities[0] else {
        panic!("{:?}", r.entities)
    };
    assert_eq!((c.c, c.r, c.z), (v(10.0, 10.0), 2.0, Some(20.0)));
    assert!(
        r.report.notes.iter().any(|n| n.what == "Blok (INSERT)"
            && n.reason == "kotlu bloğun Z'de ölçeklenmiş yerleştirmesi patlatılarak alındı; kotlar dosyadaki yerinde"),
        "{:?}",
        r.report.notes
    );
    // Not scaled in Z: kept at its Z, its circle at 5 in its definition. A flat block's insert keeps its Z whatever
    // its Z scale: nothing of its block moves with it.
    let kept: Vec<(Vec2, Option<f64>)> = r.entities[1..]
        .iter()
        .map(|e| match e {
            Entity::Insert(i) => (i.p, i.z),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        kept,
        [(v(30.0, 30.0), Some(10.0)), (v(50.0, 50.0), Some(100.0))]
    );
    let Some(Entity::Circle(inside)) = r.blocks[0].entities.first() else {
        panic!("{:?}", r.blocks)
    };
    assert_eq!(inside.z, Some(5.0));
    assert_eq!(r.report.notes.len(), 1, "{:?}", r.report.notes);
}

#[test]
fn an_insert_turned_over_in_z_over_heights_is_opened() {
    // KOTLU holds a circle at Z 5; its insert at Z 10 turns Z over (43 = −1): the circle stands at 10 − 5 = 5, where a
    // kept insert would raise it to 15.
    let mut blocks = groups(&[(0, "BLOCK"), (2, "KOTLU"), (70, "0"), (10, "0"), (20, "0")]);
    blocks.extend(circle("0", "0", "5", None));
    blocks.extend(groups(&[(0, "ENDBLK")]));
    let e = insert_of("KOTLU", ["10", "10", "10"], "1", "-1");
    let r = dxf::read(
        &dxf_of(&[("BLOCKS", blocks), ("ENTITIES", e)]),
        &DxfReadOptions::default(),
    )
    .expect("read");
    let [Entity::Circle(c)] = r.entities.as_slice() else {
        panic!("{:?}", r.entities)
    };
    assert_eq!((c.c, c.z), (v(10.0, 10.0), Some(5.0)));
}
