//! The Zs the drawing tools give through the core (docs/adr/9407 decision 48, plan/geometri.md GM-44): İzle's graph
//! keeps the line work's Zs, and Biçim değiştir's sketch and Sürdür's drawn path carry theirs. Expected values are
//! worked out by hand.

use kentos_geometry_core::Vec2;
use kentos_geometry_core::coords::Coords;
use kentos_geometry_core::entity::{Entity, Shape};
use kentos_geometry_core::ops::continuation::continue_path;
use kentos_geometry_core::ops::reshape_by::reshape;
use kentos_geometry_core::ops::trace::TraceGraph;

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

fn coords(pts: &[(f64, f64, f64)]) -> Coords {
    Coords::each(
        pts.iter().map(|p| v(p.0, p.1)).collect(),
        pts.iter().map(|p| p.2).collect(),
    )
    .expect("finite Zs")
}

fn polyline(pts: Coords) -> Shape {
    Shape::Polyline {
        pts,
        bulges: None,
        holes: None,
        parts: None,
        closed: false,
        widths: None,
    }
}

/// The Z of the vertex at `p`, by place.
fn z_of(s: &Shape, p: Vec2) -> Option<f64> {
    let (Shape::Polyline { pts, .. } | Shape::Polygon { pts, .. }) = s else {
        panic!("a path: {s:?}");
    };
    let i = pts
        .iter()
        .position(|q| *q == p)
        .unwrap_or_else(|| panic!("no vertex at {p:?}: {:?}", pts.xy()));
    pts.z_at(i)
}

/// A polyline (0, 0) z 2, (20, 0) z 6, (20, 10) z 10, crossed by an XY line x = 10 and ended at by an XY line from
/// (20, 10) to (30, 10): a vertex's own Z, a piece's Z by length (0.2 a metre, then 0.4), the crossing the polyline's
/// there (the XY line gives none), the XY line's own end none, off the line work none.
#[test]
fn the_trace_graph_keeps_the_line_work_s_zs() {
    let rising = polyline(coords(&[
        (0.0, 0.0, 2.0),
        (20.0, 0.0, 6.0),
        (20.0, 10.0, 10.0),
    ]));
    let across = Shape::Line {
        a: v(10.0, -5.0),
        b: v(10.0, 5.0),
        za: None,
        zb: None,
    };
    let on = Shape::Line {
        a: v(20.0, 10.0),
        b: v(30.0, 10.0),
        za: None,
        zb: None,
    };
    let g = TraceGraph::of_entities(&[Entity::new(rising), Entity::new(across), Entity::new(on)]);
    assert_eq!(g.z_at(v(20.0, 0.0)), Some(6.0));
    assert_eq!(g.z_at(v(5.0, 0.0)), Some(3.0));
    assert_eq!(g.z_at(v(20.0, 5.0)), Some(8.0));
    assert_eq!(g.z_at(v(10.0, 0.0)), Some(4.0));
    assert_eq!(g.z_at(v(20.0, 10.0)), Some(10.0));
    assert_eq!(g.z_at(v(10.0, 4.0)), None);
    assert_eq!(g.z_at(v(30.0, 10.0)), None);
    assert_eq!(g.z_at(v(5.0, 5.0)), None);
    // The way along it: its corners are where the Zs are read.
    let way = g.path(v(5.0, 0.0), v(20.0, 5.0)).expect("a way");
    let along: Vec<Option<f64>> = way.pts.iter().map(|p| g.z_at(*p)).collect();
    assert_eq!(along, [Some(3.0), Some(6.0), Some(8.0)]);
}

/// Biçim değiştir on a square at Z 10 by a sketch going out at Zs 3 and 4: the pocket's outer corners take the
/// sketch's Zs, its corners on the square's edge the square's (it is the first source), the others keep theirs.
#[test]
fn an_area_reshaped_takes_the_sketch_s_zs() {
    let square = Shape::Polygon {
        pts: coords(&[
            (0.0, 0.0, 10.0),
            (10.0, 0.0, 10.0),
            (10.0, 10.0, 10.0),
            (0.0, 10.0, 10.0),
        ]),
        bulges: None,
        holes: None,
        parts: None,
    };
    let sketch = coords(&[
        (10.0, 2.0, 3.0),
        (14.0, 2.0, 3.0),
        (14.0, 8.0, 4.0),
        (10.0, 8.0, 4.0),
    ]);
    let after = reshape(&square, &sketch).expect("a pocket added");
    for (p, z) in [
        (v(14.0, 2.0), 3.0),
        (v(14.0, 8.0), 4.0),
        (v(10.0, 2.0), 10.0),
        (v(10.0, 8.0), 10.0),
        (v(0.0, 0.0), 10.0),
        (v(10.0, 10.0), 10.0),
    ] {
        assert_eq!(z_of(&after, p), Some(z), "at {p:?}");
    }
}

/// A path reshaped by a sketch without Zs gives its new vertices none, as before (the tool gives them Zs).
#[test]
fn a_sketch_without_zs_gives_none() {
    let rising = polyline(coords(&[(0.0, 0.0, 2.0), (20.0, 0.0, 6.0)]));
    let sketch = Coords::plane(vec![v(5.0, 2.0), v(5.0, -3.0), v(15.0, -3.0), v(15.0, 2.0)]);
    let after = reshape(&rising, &sketch).expect("reshaped");
    assert_eq!(z_of(&after, v(5.0, 0.0)), Some(3.0));
    assert_eq!(z_of(&after, v(5.0, -3.0)), None);
    assert_eq!(z_of(&after, v(15.0, 0.0)), Some(5.0));
}

/// Sürdür from the first end: the drawn path's points go before the object's, turned, each with its Z; the end's own
/// Z stays the object's.
#[test]
fn a_path_continued_from_its_start_takes_the_drawn_zs() {
    let rising = polyline(coords(&[(0.0, 0.0, 2.0), (20.0, 0.0, 6.0)]));
    let like = coords(&[(0.0, 0.0, 0.0)]);
    let mut drawn = Coords::begin(like.z(), 3);
    drawn.push(v(0.0, 0.0), None);
    drawn.push(v(-5.0, 0.0), Some(1.0));
    drawn.push(v(-5.0, 5.0), Some(0.5));
    let after = continue_path(&rising, true, &drawn, &[0.0, 0.0]).expect("continued");
    let Shape::Polyline { pts, .. } = &after else {
        panic!("a polyline: {after:?}");
    };
    assert_eq!(
        pts.with_z().collect::<Vec<_>>(),
        [
            (v(-5.0, 5.0), Some(0.5)),
            (v(-5.0, 0.0), Some(1.0)),
            (v(0.0, 0.0), Some(2.0)),
            (v(20.0, 0.0), Some(6.0))
        ]
    );
}
