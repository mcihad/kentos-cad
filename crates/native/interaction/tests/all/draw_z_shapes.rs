//! Z ile çiz in the shapes and in Nokta (docs/adr/9407 decision 47, plan/geometri.md GM-40). Dikdörtgen, Düzgün
//! çokgen, Daire and Yay offer the choice before their first point; the shape lies on the level of the first of its
//! points that snapped to a Z, else on the working elevation. Nokta follows the choice: the snap's Z, else Kot, else
//! the working elevation; off, Kot as before. The drawing is `draw_z`'s: a working elevation of 3.25 m, a point with a
//! Z of 12.5 at (10, 0), an open polyline at (0, 20), (10, 20), (20, 20) with Zs 1.5, none and 7. Expected values are
//! worked out by hand.

use crate::common;
use crate::draw_z::{LEVEL, at, bench, bench_on, data_layer, newest_path};

use common::{Bench, rel};
use kentos_commands::Entity;
use kentos_interaction::{Level, ToolOption};

/// KentOS Mimari's options left out.
const MIMARI: [ToolOption; 4] = [
    ToolOption::Bearing,
    ToolOption::PointNames,
    ToolOption::Recorded,
    ToolOption::DrawZ,
];

/// The newest object's Z: a circle's, an arc's or a point's.
fn newest_z(b: &Bench) -> Option<f64> {
    match b.newest() {
        Entity::Circle(c) => c.z,
        Entity::Arc(a) => a.z,
        Entity::Point(p) => p.z,
        other => panic!("a circle, an arc or a point, not {other:?}"),
    }
}

/// Every shape lists the choice before its first point, and Z there turns it over; after the first point the key is
/// the shape's or none, and turns nothing.
#[test]
fn the_shapes_offer_the_choice_before_their_first_point() {
    for tool in ["circle", "arc", "rectangle", "regularPolygon"] {
        let mut b = bench(&[]);
        b.start(tool);
        assert!(b.options().contains(&"Z"), "{tool}: {:?}", b.options());
        assert!(b.type_text("Z"), "{tool}");
        assert!(b.memory.draw_z, "{tool}");
        assert_eq!(b.last_level(), Some(Level::Info), "{tool}");
        assert!(
            b.session.prompt().text().contains("Z ile çiz (Z): açık"),
            "{tool}: {}",
            b.session.prompt().text()
        );
        b.click(40.0, 40.0);
        assert!(!b.options().contains(&"Z"), "{tool}: {:?}", b.options());
        b.type_text("Z");
        assert!(
            b.memory.draw_z,
            "{tool}: not turned over after the first point"
        );
    }
}

/// Daire: on the centre's snap (the polyline's last vertex, 7); a free centre and a free point on it, the working
/// elevation; off, no Z even on a snap.
#[test]
fn a_circle_lies_on_its_first_snap_s_level() {
    let mut b = bench(&[]);
    b.memory.draw_z = true;
    b.start("circle");
    b.click(20.0, 20.0);
    b.click(25.0, 20.0);
    assert_eq!(newest_z(&b), Some(7.0));
    b.click(40.0, 40.0);
    b.click(45.0, 40.0);
    assert_eq!(newest_z(&b), Some(LEVEL));
    // 2 nokta: the first end free, the second on the point (12.5).
    assert!(b.type_text("2N"));
    b.click(0.0, 0.0);
    b.click(10.0, 0.0);
    assert_eq!(newest_z(&b), Some(12.5));
    b.memory.draw_z = false;
    b.start("circle");
    b.click(20.0, 20.0);
    b.click(25.0, 20.0);
    assert_eq!(newest_z(&b), None);
}

/// Yay: three points, the start on the polyline's first vertex (1.5); Devam from a line ending at 7 takes 7, though
/// its end is free.
#[test]
fn an_arc_lies_on_its_first_snap_s_level() {
    let mut b = bench(&[]);
    b.memory.draw_z = true;
    b.start("arc");
    b.click(0.0, 20.0);
    b.click(-5.0, 25.0);
    b.click(-10.0, 20.0);
    assert_eq!(newest_z(&b), Some(1.5));
    b.start("line");
    b.click(30.0, 30.0);
    b.click(20.0, 20.0);
    b.confirm();
    b.start("arc");
    assert!(b.type_text("D"));
    b.click(15.0, 30.0);
    assert_eq!(newest_z(&b), Some(7.0));
}

/// Dikdörtgen and Düzgün çokgen: every corner on one level, the first snap's, whichever point snapped.
#[test]
fn a_rectangle_and_a_regular_polygon_lie_on_their_first_snap_s_level() {
    let mut b = bench(&[]);
    b.memory.draw_z = true;
    b.start("rectangle");
    b.click(30.0, 30.0);
    b.click(20.0, 20.0);
    let (pts, zs) = newest_path(&b);
    assert_eq!(pts.len(), 4);
    assert_eq!(zs, Some(vec![Some(7.0); 4]));
    b.start("regularPolygon");
    assert!(b.type_text("4"));
    b.click(10.0, 0.0);
    b.click(15.0, 0.0);
    assert_eq!(newest_path(&b).1, Some(vec![Some(12.5); 4]));
    b.click(40.0, 40.0);
    b.click(45.0, 40.0);
    assert_eq!(newest_path(&b).1, Some(vec![Some(LEVEL); 4]));
    b.memory.draw_z = false;
    b.start("rectangle");
    b.click(30.0, 30.0);
    b.click(20.0, 20.0);
    assert_eq!(newest_path(&b).1, None);
}

/// KentOS Mimari does not offer it: no Z in the prompt, and a choice kept on draws no Z. A data layer whose column
/// has Z gives the shape the working elevation.
#[test]
fn the_shapes_follow_the_program_and_the_data_layer() {
    let mut b = bench(&MIMARI);
    b.memory.draw_z = true;
    for tool in ["circle", "rectangle", "regularPolygon", "arc"] {
        b.start(tool);
        assert!(!b.options().contains(&"Z"), "{tool}: {:?}", b.options());
    }
    b.start("circle");
    b.click(20.0, 20.0);
    b.click(25.0, 20.0);
    assert_eq!(newest_z(&b), None);
    let mut b = bench_on(&data_layer(true), &[]);
    b.doc.start_editing("yollar").expect("editable");
    b.start("circle");
    assert!(!b.options().contains(&"Z"), "{:?}", b.options());
    b.click(40.0, 40.0);
    b.click(45.0, 40.0);
    assert_eq!(newest_z(&b), Some(LEVEL));
}

/// Nokta follows the choice: on, the snap's Z (7), else Kot (4), else the working elevation; off, Kot or none. The
/// prompt says when it follows it, and Z stays Kot's key.
#[test]
fn a_point_takes_its_snap_s_z_where_z_ile_ciz_is_on() {
    let mut b = bench(&[]);
    b.memory.draw_z = true;
    b.start("point");
    assert!(
        b.session
            .prompt()
            .text()
            .contains("Z ile çiz açık: nokta kenetin Z'sini alır"),
        "{}",
        b.session.prompt().text()
    );
    b.click(20.0, 20.0);
    assert_eq!(newest_z(&b), Some(7.0));
    b.click(40.0, 40.0);
    assert_eq!(newest_z(&b), Some(LEVEL));
    assert!(b.type_text("Z"));
    assert!(b.type_text("4"));
    assert!(b.memory.draw_z, "Z is Kot's here");
    b.click(50.0, 50.0);
    assert_eq!(newest_z(&b), Some(4.0));
    b.click(0.0, 20.0);
    assert_eq!(newest_z(&b), Some(1.5));
    // Off, in a drawing without those points: the vertex's 7 is not taken.
    let mut b = bench(&[]);
    b.memory.point_z = Some(4.0);
    b.start("point");
    b.click(20.0, 20.0);
    assert_eq!(newest_z(&b), Some(4.0), "Kot, as before");
    b.memory.point_z = None;
    b.click(0.0, 20.0);
    assert_eq!(newest_z(&b), None);
}

/// Nokta takes a typed `Y,X,Z` wherever Kot could be given, Z ile çiz on or off; a relative one and KentOS Mimari's
/// are refused with the reason.
#[test]
fn a_point_typed_with_a_z_takes_it() {
    let mut b = bench(&[]);
    b.start("point");
    assert!(b.type_text(&at(60.0, 60.0, "9.75")));
    let Entity::Point(p) = b.newest() else {
        panic!("a point");
    };
    assert_eq!((rel(p.p), p.z), ([60.0, 60.0], Some(9.75)));
    let before = b.doc.entities().count();
    assert!(b.type_text("@1,2,3"));
    assert_eq!(b.doc.entities().count(), before);
    assert_eq!(b.last_level(), Some(Level::Warn));
    let mut b = bench(&MIMARI);
    b.start("point");
    let before = b.doc.entities().count();
    assert!(b.type_text(&at(60.0, 60.0, "9.75")));
    assert_eq!(b.doc.entities().count(), before);
    assert_eq!(b.last_level(), Some(Level::Warn));
}
