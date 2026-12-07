//! The Zs of İzle, Akış, Sürdür and Biçim değiştir (docs/adr/9407 decision 48, plan/geometri.md GM-44). A traced or
//! streamed vertex on the visible line work takes the line work's Z there; Sürdür's and Biçim değiştir's new vertices
//! follow Z ile çiz where the edited object has Zs (the snap's, a typed one, else the working elevation; off, the
//! command asks as before), and take none where it has none. The drawing: an open polyline (0, 0), (20, 0), (20, 10) with Zs 2, 6 and 10, an XY line (40, 0)–(50, 0) and a
//! point with a Z of 12.5 at (20, 20); a working elevation of 3.25 m; snapping off unless said. Expected values are
//! worked out by hand: along (0, 0)–(20, 0) the Z goes from 2 to 6, 0.2 a metre; along (20, 0)–(20, 10) from 6 to 10,
//! 0.4 a metre.

use crate::common;
use crate::draw_z::{LEVEL, at};

use common::{Bench, rel};
use kentos_commands::{Entity, PathEntity};
use kentos_domain::Slot;
use kentos_interaction::Level;

/// The drawing above, the Z'li polyline's slot and the XY line's.
fn bench() -> (Bench, Slot, Slot) {
    let mut b = Bench::on(common::EMPTY);
    b.draft.snap = false;
    let mut settings = b.doc.settings().clone();
    settings.working_elevation = Some(LEVEL);
    b.doc.set_settings(settings);
    let path = PathEntity {
        space_separator: None,
        ms: None,
        base: common::base("cizim"),
        pts: [[0.0, 0.0], [20.0, 0.0], [20.0, 10.0]]
            .iter()
            .map(|p| common::wire(*p))
            .collect(),
        bulges: None,
        holes: None,
        zs: Some(vec![Some(2.0), Some(6.0), Some(10.0)]),
        parts: None,
        closed: false,
        widths: None,
    };
    let rising = b.doc.add(Entity::Polyline(path)).expect("a slot");
    let flat = b.add_line("cizim", [40.0, 0.0], [50.0, 0.0]);
    b.add_point_z("cizim", [20.0, 20.0], 12.5);
    (b, rising, flat)
}

/// A path's vertices and Zs: the object at `slot`, or the newest.
fn path(b: &Bench, slot: Option<Slot>) -> (Vec<[f64; 2]>, Option<Vec<Option<f64>>>) {
    let e = match slot {
        Some(s) => b.doc.get(s).expect("the object"),
        None => b.newest(),
    };
    match e {
        Entity::Polyline(p) | Entity::Polygon(p) => {
            (p.pts.iter().map(|q| rel(*q)).collect(), p.zs.clone())
        }
        other => panic!("a path, not {other:?}"),
    }
}

fn zs(of: &[f64]) -> Option<Vec<Option<f64>>> {
    Some(of.iter().copied().map(Some).collect())
}

/// İzle with Z ile çiz on: a click near the line goes onto it at the line's Z there (5 m along: 3), the way's corner
/// keeps the vertex's (6), the end on the next edge its Z there (5 m up: 8). Off, no Zs.
#[test]
fn izle_s_corners_take_the_traced_line_s_z() {
    let (mut b, _, _) = bench();
    b.memory.trace = true;
    b.memory.draw_z = true;
    b.start("polyline");
    b.click(5.0, -0.5);
    b.click(20.5, 5.0);
    b.confirm();
    assert_eq!(
        path(&b, None),
        (
            vec![[5.0, 0.0], [20.0, 0.0], [20.0, 5.0]],
            zs(&[3.0, 6.0, 8.0])
        )
    );
    // A free corner after them: the working elevation.
    b.start("polyline");
    b.click(5.0, -0.5);
    b.click(5.0, -10.0);
    b.confirm();
    assert_eq!(path(&b, None).1, zs(&[3.0, LEVEL]));
    b.memory.draw_z = false;
    b.start("polyline");
    b.click(5.0, -0.5);
    b.click(20.5, 5.0);
    b.confirm();
    assert_eq!(path(&b, None).1, None);
}

/// Akış with Z ile çiz on: each vertex the pointer leaves on the line takes its Z there; one off it the working
/// elevation.
#[test]
fn akis_vertices_take_the_line_s_z_where_they_lie_on_it() {
    let (mut b, _, _) = bench();
    b.memory.draw_z = true;
    b.memory.stream = true;
    b.memory.stream_step = 5.0;
    b.start("polyline");
    b.click(0.0, 0.0);
    b.move_to(5.0, 0.0);
    b.move_to(10.0, 0.0);
    b.move_to(10.0, 5.0);
    b.confirm();
    assert_eq!(
        path(&b, None),
        (
            vec![[0.0, 0.0], [5.0, 0.0], [10.0, 0.0], [10.0, 5.0]],
            zs(&[2.0, 3.0, 4.0, LEVEL])
        )
    );
}

/// Sürdür on the Z'li polyline from its last end with Z ile çiz on: a free point the working elevation, a snap on the
/// point its Z, a typed Y,X,Z that Z. The prompt offers the choice once the object is picked.
#[test]
fn surdur_s_new_vertices_take_zs_on_an_object_with_zs() {
    let (mut b, rising, _) = bench();
    b.memory.draw_z = true;
    b.start("continue");
    assert!(!b.options().contains(&"Z"), "{:?}", b.options());
    b.click(20.0, 9.5);
    assert!(
        b.session.prompt().text().contains("Z ile çiz (Z): açık"),
        "{}",
        b.session.prompt().text()
    );
    b.click(25.0, 15.0);
    b.draft.snap = true;
    b.click(20.0, 20.0);
    b.draft.snap = false;
    assert!(b.type_text(&at(15.0, 20.0, "9")));
    b.confirm();
    assert_eq!(
        path(&b, Some(rising)),
        (
            vec![
                [0.0, 0.0],
                [20.0, 0.0],
                [20.0, 10.0],
                [25.0, 15.0],
                [20.0, 20.0],
                [15.0, 20.0]
            ],
            zs(&[2.0, 6.0, 10.0, LEVEL, 12.5, 9.0])
        )
    );
}

/// Sürdür on the Z'li polyline with Z ile çiz off: the new vertex has no Z, so the command asks and nothing is
/// written, as before.
#[test]
fn surdur_off_asks_as_before() {
    let (mut b, rising, _) = bench();
    b.start("continue");
    b.click(20.0, 9.5);
    b.click(25.0, 15.0);
    b.confirm();
    assert_eq!(path(&b, Some(rising)).0.len(), 3);
    assert!(
        b.last_text()
            .is_some_and(|t| t.contains("Z'li ve Z'siz köşeler birleşiyor")),
        "{:?}",
        b.last_text()
    );
}

/// Sürdür on the XY line stays XY with Z ile çiz on, and offers no choice; a typed Z is refused with the reason.
#[test]
fn surdur_keeps_an_xy_object_xy() {
    let (mut b, _, flat) = bench();
    b.memory.draw_z = true;
    b.start("continue");
    b.click(49.5, 0.0);
    assert!(!b.options().contains(&"Z"), "{:?}", b.options());
    assert!(b.type_text(&at(55.0, 5.0, "9")));
    assert_eq!(b.last_level(), Some(Level::Warn));
    b.click(55.0, 5.0);
    b.confirm();
    assert_eq!(
        path(&b, Some(flat)),
        (vec![[40.0, 0.0], [50.0, 0.0], [55.0, 5.0]], None)
    );
}

/// Biçim değiştir on the Z'li polyline with Z ile çiz on: the sketch's corners take the working elevation, its
/// meetings with the line the line's Z there (5 m: 3, 15 m: 5); the vertices kept keep theirs.
#[test]
fn bicim_degistir_s_new_vertices_take_zs_on_an_object_with_zs() {
    let (mut b, rising, _) = bench();
    b.memory.draw_z = true;
    b.start("reshape");
    b.click(10.0, 0.0);
    for p in [[5.0, 2.0], [5.0, -3.0], [15.0, -3.0], [15.0, 2.0]] {
        b.click(p[0], p[1]);
    }
    b.confirm();
    assert_eq!(
        path(&b, Some(rising)),
        (
            vec![
                [0.0, 0.0],
                [5.0, 0.0],
                [5.0, -3.0],
                [15.0, -3.0],
                [15.0, 0.0],
                [20.0, 0.0],
                [20.0, 10.0]
            ],
            zs(&[2.0, 3.0, LEVEL, LEVEL, 5.0, 6.0, 10.0])
        )
    );
}
