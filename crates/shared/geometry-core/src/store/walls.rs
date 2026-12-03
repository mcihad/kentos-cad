//! Walls in the store (docs/adr/0339 §1, §3): a wall is drawn, picked and snapped by its pieces at the store's wall
//! view, its path's vertices are snap points, and a change of the view expands every wall again. Worked by hand on a
//! 4 m wall 0.2 m wide, centred on the x axis.

use super::Store;
use super::snap::SnapKind;
use crate::entity::Shape;
use crate::geom::wall::{Detail, View};
use crate::vec2::Vec2;

fn store() -> Store {
    let mut s = Store::new();
    s.put_json(
        r##"[{"id":1,"layerId":"a","kind":"wall","pts":[{"x":0,"y":0},{"x":4,"y":0}],"width":0.2,"justify":"center",
              "components":[{"thickness":0.02,"detail":"detailed"},{"detail":"standard","hatch":{"pattern":"ANSI31","scale":1,"angle":0}},
                            {"thickness":0.02,"detail":"detailed"}],"fill":"#5A5A5A"}]"##,
    )
    .unwrap();
    s
}

#[test]
fn a_wall_is_its_faces_box_and_is_picked_by_them_and_inside() {
    let s = store();
    let e = s.extent(Some(&[1.0])).unwrap();
    assert_eq!((e.min_x, e.min_y, e.max_x, e.max_y), (0.0, -0.1, 4.0, 0.1));
    // On its top face, and inside its hatched brick.
    assert_eq!(s.hit(Vec2::new(2.0, 0.105), 0.01), Some(1.0));
    assert_eq!(s.hit(Vec2::new(2.0, 0.0), 0.01), Some(1.0));
    // Edge tools do not act on it.
    assert!(s.hit_edge(Vec2::new(2.0, 0.1), 0.05).is_empty());
}

#[test]
fn a_wall_snaps_to_its_corners_and_its_path() {
    let s = store();
    let all = SnapKind::ALL.iter().fold(0, |k, s| k | s.bit());
    let at = |x: f64, y: f64| s.snap(Vec2::new(x, y), 0.03, all, None);
    assert_eq!(
        at(4.01, 0.11).map(|h| (h.point, h.kind)),
        Some((Vec2::new(4.0, 0.1), SnapKind::Endpoint))
    );
    assert_eq!(
        at(4.01, 0.0).map(|h| (h.point, h.kind)),
        Some((Vec2::new(4.0, 0.0), SnapKind::Endpoint))
    );
}

#[test]
fn the_view_decides_its_pieces() {
    let mut s = store();
    let count = |s: &Store| s.get(1.0).unwrap().shapes().count();
    // Standard: the brick's hatch, two faces, two caps.
    assert_eq!(count(&s), 5);
    s.set_wall_view(View::new(Detail::Detailed, 20.0));
    // The two lines between brick and plaster too.
    assert_eq!(count(&s), 7);
    s.set_wall_view(View::new(Detail::Schematic, 100.0));
    let it = s.get(1.0).unwrap();
    assert_eq!(it.shapes().count(), 5);
    assert!(
        matches!(it.shapes().next(), Some(Shape::Hatch { .. })),
        "its fill first"
    );
}

/// Two walls of an L, 4 m and 3 m, 0.2 m wide, put one by one, then the second removed.
#[test]
fn walls_that_meet_are_joined_and_part_when_one_goes() {
    let mut s = Store::new();
    let wall = |id: u32, a: (f64, f64), b: (f64, f64)| {
        format!(
            r#"[{{"id":{id},"layerId":"a","kind":"wall","pts":[{{"x":{},"y":{}}},{{"x":{},"y":{}}}],"width":0.2,"justify":"center"}}]"#,
            a.0, a.1, b.0, b.1
        )
    };
    s.put_json(&wall(1, (0.0, 0.0), (4.0, 0.0))).unwrap();
    // On its own: two faces and two caps.
    assert_eq!(s.get(1.0).unwrap().shapes().count(), 4);
    s.put_json(&wall(2, (4.0, 0.0), (4.0, 3.0))).unwrap();
    // Joined: the corner's caps go, the outer face reaches the corner.
    assert_eq!(s.get(1.0).unwrap().shapes().count(), 3);
    assert_eq!(s.get(2.0).unwrap().shapes().count(), 3);
    let e = s.extent(Some(&[1.0])).unwrap();
    assert!((e.max_x - 4.1).abs() < 1e-12);
    assert!(s.wall_issues().is_empty());
    s.remove(&[2.0]);
    assert_eq!(s.get(1.0).unwrap().shapes().count(), 4);
}

#[test]
fn walls_meeting_the_same_way_are_said() {
    let mut s = Store::new();
    s.put_json(
        r#"[{"id":1,"layerId":"a","kind":"wall","pts":[{"x":0,"y":0},{"x":4,"y":0}],"width":0.2,"justify":"center"},
            {"id":2,"layerId":"a","kind":"wall","pts":[{"x":4,"y":0},{"x":1,"y":0.01}],"width":0.2,"justify":"center"}]"#,
    )
    .unwrap();
    let issues = s.wall_issues();
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].code, crate::geom::wall_join::IssueCode::Overlap);
}

#[test]
fn changing_a_wall_level_rebuilds_both_sides_of_the_previous_join() {
    let mut s = Store::new();
    s.put_json(r#"[{"id":1,"layerId":"a","kind":"wall","pts":[{"x":0,"y":0},{"x":4,"y":0}],"width":0.2,"justify":"center","arch":{"level":"zemin"}}]"#).unwrap();
    let second = |level: &str| {
        format!(
            r#"[{{"id":2,"layerId":"a","kind":"wall","pts":[{{"x":4,"y":0}},{{"x":4,"y":3}}],"width":0.2,"justify":"center","arch":{{"level":"{level}"}}}}]"#
        )
    };
    for (level, count, max_x) in [("zemin", 3, 4.1), ("kat-1", 4, 4.0), ("zemin", 3, 4.1)] {
        s.put_json(&second(level)).unwrap();
        assert_eq!(
            s.get(1.0).unwrap().shapes().count(),
            count,
            "{level}: old neighbour refreshed"
        );
        assert_eq!(
            s.get(2.0).unwrap().shapes().count(),
            count,
            "{level}: changed wall refreshed"
        );
        assert!((s.extent(Some(&[1.0])).unwrap().max_x - max_x).abs() < 1e-12);
        assert!(s.wall_issues().is_empty());
    }
}

/// Another view's pieces (docs/adr/0696's 29 October addendum): what a store set to that view holds, pieced from the
/// same joined drawing, while the store keeps its own view and pieces. An L of two three-layer walls with a door in
/// the first, a space and a line, at every detail and two scales.
#[test]
fn another_views_pieces_are_those_of_a_store_at_that_view() {
    let json = r##"[
        {"id":1,"layerId":"a","kind":"wall","pts":[{"x":0,"y":0},{"x":4,"y":0}],"width":0.2,"justify":"center",
         "components":[{"thickness":0.02,"detail":"detailed"},{"detail":"standard","hatch":{"pattern":"ANSI31","scale":1,"angle":0}},
                       {"thickness":0.02,"detail":"detailed"}],"fill":"#5A5A5A"},
        {"id":2,"layerId":"a","kind":"wall","pts":[{"x":4,"y":0},{"x":4,"y":3}],"width":0.2,"justify":"center",
         "components":[{"thickness":0.02,"detail":"detailed"},{"detail":"standard","hatch":{"pattern":"ANSI31","scale":1,"angle":0}},
                       {"thickness":0.02,"detail":"detailed"}],"fill":"#5A5A5A"},
        {"id":3,"layerId":"a","kind":"opening","at":2,"width":0.9,"form":"door",
         "place":[{"x":1.55,"y":0.1},{"x":1.55,"y":-0.1},{"x":2.45,"y":0.1},{"x":2.45,"y":-0.1}],"frame":0.05},
        {"id":4,"layerId":"a","kind":"line","a":{"x":0,"y":-2},"b":{"x":4,"y":-2}}
    ]"##;
    let mut a = Store::new();
    a.put_json(json).unwrap();
    a.set_hosts([(3.0, Some(1.0))]);
    let own = a.wall_view();
    let before: Vec<_> = (1..=4)
        .map(|id| a.get(f64::from(id)).unwrap().expanded.clone())
        .collect();
    for detail in [Detail::Schematic, Detail::Standard, Detail::Detailed] {
        for scale in [50.0, 200.0] {
            let view = View::new(detail, scale);
            let mut b = Store::new();
            b.put_json(json).unwrap();
            b.set_hosts([(3.0, Some(1.0))]);
            b.set_wall_view(view);
            for id in 1..=4 {
                let id = f64::from(id);
                assert_eq!(
                    a.expanded_at(id, view).as_deref(),
                    b.get(id).unwrap().expanded.as_deref(),
                    "{id} at {detail:?} 1:{scale}"
                );
            }
        }
    }
    // Detailed draws more of the wall than the store's own view, and the store itself was not touched.
    let detailed = View::new(Detail::Detailed, 50.0);
    assert!(
        a.expanded_at(1.0, detailed).unwrap().shapes.len()
            > before[0].as_ref().unwrap().shapes.len()
    );
    assert_eq!(a.wall_view(), own);
    let after: Vec<_> = (1..=4)
        .map(|id| a.get(f64::from(id)).unwrap().expanded.clone())
        .collect();
    assert_eq!(after, before);
    assert_eq!(a.expanded_at(4.0, detailed), None, "a line has no pieces");
    assert_eq!(a.expanded_at(9.0, detailed), None, "no such object");
}

/// A door and a window follow the store's view as its walls do (docs/adr/8010): the screen's zoom and a sheet's scale
/// redraw them. At 1:200 schematic the door is its leaf and the window its glass; at 1:100 the swing and the window's
/// faces too; at 1:50 the frame's sides as well. Another view's pieces (`expanded_at`) are the same as the store's at it.
#[test]
fn a_door_and_a_window_follow_the_stores_view() {
    let json = r##"[
        {"id":1,"layerId":"a","kind":"wall","pts":[{"x":0,"y":0},{"x":6,"y":0}],"width":0.25,"justify":"center"},
        {"id":2,"layerId":"a","kind":"opening","at":1.5,"width":0.9,"form":"door",
         "place":[{"x":1.05,"y":0.125},{"x":1.05,"y":-0.125},{"x":1.95,"y":0.125},{"x":1.95,"y":-0.125}],"frame":0.05},
        {"id":3,"layerId":"a","kind":"opening","at":4,"width":1.2,"form":"window",
         "place":[{"x":3.4,"y":0.125},{"x":3.4,"y":-0.125},{"x":4.6,"y":0.125},{"x":4.6,"y":-0.125}],"frame":0.06}
    ]"##;
    let mut s = Store::new();
    s.put_json(json).unwrap();
    s.set_hosts([(2.0, Some(1.0)), (3.0, Some(1.0))]);
    let count = |s: &Store, id: f64| {
        s.get(id)
            .unwrap()
            .expanded
            .as_ref()
            .map_or(0, |x| x.shapes.len())
    };
    let standard = View::new(Detail::Standard, 50.0);
    for (view, door, window) in [
        (View::new(Detail::Schematic, 200.0), 1, 1),
        (View::new(Detail::Schematic, 100.0), 2, 3),
        (standard, 4, 5),
    ] {
        s.set_wall_view(view);
        assert_eq!((count(&s, 2.0), count(&s, 3.0)), (door, window), "{view:?}");
    }
    // The store at 1:50 gives another view its own pieces: the schematic window without its frame's sides.
    let schematic = View::new(Detail::Schematic, 100.0);
    assert_eq!(s.wall_view(), standard);
    assert_eq!(s.expanded_at(3.0, schematic).unwrap().shapes.len(), 3);
    assert_eq!(count(&s, 3.0), 5, "its own pieces untouched");
}

/// The plan's cut height is the view's (docs/adr/8012): a window with its sill at 1.6 m leaves its wall whole and is
/// drawn dashed while the plan is cut at 1.10 or 1.20; cut at 1.70 it takes its hole out of its wall, every wall
/// joined again, and is drawn solid.
#[test]
fn a_higher_cut_cuts_a_high_window() {
    let json = r##"[
        {"id":1,"layerId":"a","kind":"wall","pts":[{"x":0,"y":0},{"x":6,"y":0}],"width":0.25,"justify":"center"},
        {"id":2,"layerId":"a","kind":"opening","at":3,"width":1.0,"form":"window","sill":1.6,"head":2.2,
         "place":[{"x":2.5,"y":0.125},{"x":2.5,"y":-0.125},{"x":3.5,"y":0.125},{"x":3.5,"y":-0.125}],"frame":0.06}
    ]"##;
    let mut s = Store::new();
    s.put_json(json).unwrap();
    s.set_hosts([(2.0, Some(1.0))]);
    let faces = |s: &Store| {
        s.get(1.0)
            .unwrap()
            .expanded
            .as_ref()
            .map_or(0, |x| x.shapes.len())
    };
    let dashed = |s: &Store| {
        let x = s.get(2.0).unwrap().expanded.clone().expect("its pieces");
        x.strokes
            .iter()
            .filter(|k| k.line_type.as_deref() == Some("dashed"))
            .count()
            == x.shapes.len()
    };
    let at = |cut: f64| View {
        cut,
        ..View::new(Detail::Standard, 50.0)
    };
    s.set_wall_view(at(1.2));
    let whole = faces(&s);
    assert!(dashed(&s), "over the cut: dashed");
    s.set_wall_view(at(1.7));
    assert!(
        faces(&s) > whole,
        "cut at 1.70 its hole splits its wall: {} > {whole}",
        faces(&s)
    );
    assert!(!dashed(&s), "cut: solid");
    s.set_wall_view(at(1.1));
    assert_eq!(faces(&s), whole, "back over the cut");
}

/// docs/adr/8013: at a line group's share (0.5: a 1:200 plan) a wall's and an opening's pieces take it on their own
/// share of their pen, a window's glass half of half; a line keeps its own. At a share of 1 nothing is written.
#[test]
fn a_line_group_weighs_the_models_lines_only() {
    let json = r##"[
        {"id":1,"layerId":"a","kind":"wall","pts":[{"x":0,"y":0},{"x":6,"y":0}],"width":0.25,"justify":"center"},
        {"id":2,"layerId":"a","kind":"opening","at":3,"width":1.0,"form":"window",
         "place":[{"x":2.5,"y":0.125},{"x":2.5,"y":-0.125},{"x":3.5,"y":0.125},{"x":3.5,"y":-0.125}],"frame":0.06},
        {"id":3,"layerId":"a","kind":"line","a":{"x":0,"y":5},"b":{"x":6,"y":5}}
    ]"##;
    let mut s = Store::new();
    s.put_json(json).unwrap();
    s.set_hosts([(2.0, Some(1.0))]);
    let shares = |s: &Store, id: f64| -> Vec<Option<f64>> {
        s.get(id)
            .and_then(|it| it.expanded.clone())
            .map(|x| x.strokes.iter().map(|k| k.weight_scale).collect())
            .unwrap_or_default()
    };
    let standard = View::new(Detail::Standard, 50.0);
    s.set_wall_view(standard);
    let (wall, window) = (shares(&s, 1.0), shares(&s, 2.0));
    assert!(!wall.is_empty() && !window.is_empty());
    s.set_wall_view(View {
        pens: 0.5,
        ..standard
    });
    let halved = |own: &[Option<f64>]| -> Vec<Option<f64>> {
        own.iter().map(|w| Some(w.unwrap_or(1.0) * 0.5)).collect()
    };
    assert_eq!(shares(&s, 1.0), halved(&wall), "the wall's pieces");
    assert_eq!(
        shares(&s, 2.0),
        halved(&window),
        "the window's pieces, its glass a quarter"
    );
    assert!(
        shares(&s, 2.0).contains(&Some(0.25)),
        "{:?}",
        shares(&s, 2.0)
    );
    assert!(
        s.get(3.0).unwrap().expanded.is_none(),
        "a line has no pieces to weigh"
    );
    // Back to each object's own pen.
    s.set_wall_view(standard);
    assert_eq!((shares(&s, 1.0), shares(&s, 2.0)), (wall, window));
}

/// A beam (docs/adr/8041 §1) is drawn by its pieces at the view, as a column is: dashed and narrow at every scale, its
/// number at 1:100, its number and size from 1:50, none at 1:200; its band's corners are snapped to and the line group
/// weighs it. A beam the store left undrawn was seen in the real window: it was written but showed nothing.
#[test]
fn a_beam_is_drawn_dashed_by_the_view_and_snapped_to() {
    let mut s = Store::new();
    s.put_json(
        r#"[{"id":1,"layerId":"a","kind":"beam","pts":[{"x":0,"y":0},{"x":4,"y":0}],"width":0.25,"height":0.5,"tag":"K101"}]"#,
    )
    .unwrap();
    let words = |s: &Store| -> Vec<String> {
        s.get(1.0)
            .unwrap()
            .shapes()
            .filter_map(|p| match p {
                Shape::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    };
    let dashed = |s: &Store| -> Vec<Option<String>> {
        let x = s.get(1.0).unwrap().expanded.clone().expect("its pieces");
        x.strokes
            .iter()
            .zip(&x.shapes)
            .filter(|(_, p)| !matches!(p, Shape::Text { .. }))
            .map(|(k, _)| k.line_type.clone())
            .collect()
    };
    for (view, said) in [
        (View::new(Detail::Schematic, 200.0), vec![]),
        (View::new(Detail::Schematic, 100.0), vec!["K101".to_owned()]),
        (
            View::new(Detail::Standard, 50.0),
            vec!["K101 25/50".to_owned()],
        ),
    ] {
        s.set_wall_view(view);
        assert_eq!(dashed(&s), [Some("dashed".to_owned())], "{view:?}");
        assert_eq!(words(&s), said, "{view:?}");
    }
    // Its band's corner, 0.125 off its axis.
    let all = SnapKind::ALL.iter().fold(0, |k, s| k | s.bit());
    assert_eq!(
        s.snap(Vec2::new(4.01, 0.13), 0.03, all, None)
            .map(|h| (h.point, h.kind)),
        Some((Vec2::new(4.0, 0.125), SnapKind::Endpoint))
    );
    // Picked on its edge.
    assert_eq!(s.hit(Vec2::new(2.0, 0.125), 0.01), Some(1.0));
    // A 1:100 plan's line group halves its pen too: the narrow line's half, a quarter.
    s.set_wall_view(View {
        pens: 0.5,
        ..View::new(Detail::Schematic, 100.0)
    });
    let x = s.get(1.0).unwrap().expanded.clone().unwrap();
    assert_eq!(x.strokes[0].weight_scale, Some(0.25));
}

/// Perde + kolon + tuğla (docs/adr/8041 §2; ADV-18's acceptance): a 40 × 40 column at (4, 0) where a 25 cm concrete
/// shear wall comes from the west and a 20 cm brick wall from the north. The column takes the shear wall's look, one
/// section with it: at 1:50 its grey (SOLID #A6A6A6), at 1:100 its dark fill; its side across the shear wall's end is
/// not drawn, 1.6 − 0.25 = 1.35 m of its outline is. The brick wall stops at the column's top face (y 0.2), the column's
/// line there between them. Neither wall draws inside the column. Moved away, the column leaves both walls whole.
#[test]
fn a_shear_wall_a_column_and_a_brick_wall_meet_as_one_section() {
    let mut s = Store::new();
    s.set_wall_view(View::new(Detail::Standard, 50.0));
    let column = |x: f64, y: f64| {
        format!(
            r#"[{{"id":3,"layerId":"a","kind":"column","at":{{"x":{x},"y":{y}}},"width":0.4,"depth":0.4}}]"#
        )
    };
    s.put_json(
        r##"[{"id":1,"layerId":"a","kind":"wall","pts":[{"x":0,"y":0},{"x":4,"y":0}],"width":0.25,"justify":"center",
              "components":[{"material":"Betonarme","detail":"standard","hatch":{"pattern":"SOLID","scale":1,"angle":0,"color":"#A6A6A6"}}],
              "fill":"#3C3C3C"},
             {"id":2,"layerId":"a","kind":"wall","pts":[{"x":4,"y":4},{"x":4,"y":0}],"width":0.2,"justify":"center",
              "components":[{"material":"Tuğla","detail":"standard","hatch":{"pattern":"ANSI31","scale":1,"angle":0}}],
              "fill":"#5A5A5A"}]"##,
    )
    .unwrap();
    s.put_json(&column(4.0, 0.0)).unwrap();
    let length = |pts: &[Vec2]| -> f64 {
        pts.windows(2)
            .map(|w| kentos_num::hypot(w[1].x - w[0].x, w[1].y - w[0].y))
            .sum()
    };
    let look = |s: &Store| {
        let x = s.get(3.0).unwrap().expanded.clone().unwrap();
        let fills: Vec<Option<String>> = x
            .shapes
            .iter()
            .zip(&x.colors)
            .filter(|(sh, _)| matches!(sh, Shape::Hatch { .. }))
            .map(|(_, c)| c.clone())
            .collect();
        let drawn: f64 = x
            .shapes
            .iter()
            .map(|sh| match sh {
                Shape::Polyline { pts, closed, .. } => {
                    let mut p = pts.to_vec();
                    if *closed {
                        p.push(pts[0]);
                    }
                    length(&p)
                }
                Shape::Polygon { pts, .. } => {
                    let mut p = pts.to_vec();
                    p.push(pts[0]);
                    length(&p)
                }
                _ => 0.0,
            })
            .sum();
        (fills, drawn)
    };
    let (fills, drawn) = look(&s);
    assert_eq!(fills, [Some("#A6A6A6".to_owned())], "the shear wall's grey");
    assert!((drawn - 1.35).abs() < 1e-9, "{drawn}");
    let strictly_in =
        |p: &Vec2| p.x > 3.8 + 1e-9 && p.x < 4.2 - 1e-9 && p.y > -0.2 + 1e-9 && p.y < 0.2 - 1e-9;
    for id in [1.0, 2.0] {
        let x = s.get(id).unwrap().expanded.clone().unwrap();
        for sh in &x.shapes {
            let pts: Vec<Vec2> = match sh {
                Shape::Polyline { pts, .. } | Shape::Polygon { pts, .. } => pts.to_vec(),
                Shape::Line { a, b, .. } => vec![*a, *b],
                Shape::Hatch { ring, .. } => ring.clone(),
                _ => Vec::new(),
            };
            assert!(
                !pts.iter().any(strictly_in),
                "wall {id} draws inside the column: {sh:?}"
            );
        }
    }
    // The brick wall's two faces stop at the column's top face.
    let brick = s.get(2.0).unwrap().expanded.clone().unwrap();
    let low: Vec<f64> = brick
        .shapes
        .iter()
        .filter_map(|sh| match sh {
            Shape::Polyline { pts, .. } => pts.iter().map(|p| p.y).reduce(kentos_num::minimum),
            _ => None,
        })
        .collect();
    assert_eq!(low.len(), 2, "{low:?}");
    assert!(low.iter().all(|y| (y - 0.2).abs() < 1e-9), "{low:?}");
    // At 1:100 the shear wall's dark fill.
    s.set_wall_view(View::new(Detail::Schematic, 100.0));
    assert_eq!(look(&s).0, [Some("#3C3C3C".to_owned())]);
    // A steel column: no look of the wall's, its whole outline; the walls still stop at it.
    s.set_wall_view(View::new(Detail::Standard, 50.0));
    s.put_json(
        r#"[{"id":3,"layerId":"a","kind":"column","at":{"x":4,"y":0},"width":0.4,"depth":0.4,"material":"Çelik"}]"#,
    )
    .unwrap();
    let (fills, drawn) = look(&s);
    assert!(fills.is_empty(), "{fills:?}");
    assert!((drawn - 1.6).abs() < 1e-9, "{drawn}");
    // Moved away: the shear wall reaches its end again.
    s.put_json(&column(10.0, 10.0)).unwrap();
    let shear = s.get(1.0).unwrap().expanded.clone().unwrap();
    let far = shear
        .shapes
        .iter()
        .filter_map(|sh| match sh {
            Shape::Polyline { pts, .. } => pts.iter().map(|p| p.x).reduce(kentos_num::maximum),
            _ => None,
        })
        .fold(0.0, kentos_num::maximum);
    assert!(far > 4.0, "{far}");
}

/// A wall the store draws anew on its own, its source the same (docs/adr/0340 §3, 0341 §2), is named in the list of the
/// objects drawn anew (`redrawn_since`), so a host keeping what it drew of it draws it again: cut by a window put on
/// it, closed when the window is taken off, joined to a new wall at its end. A mark the list does not reach gives none.
#[test]
fn a_wall_its_openings_or_another_wall_change_is_named_as_drawn_anew() {
    let mut s = Store::new();
    s.put_json(r##"[{"id":1,"layerId":"duvar","kind":"wall","pts":[{"x":0,"y":0},{"x":6,"y":0}],"width":0.25,"justify":"center"}]"##)
        .unwrap();
    let whole = s.get(1.0).unwrap().expanded.clone();
    // A window on another layer: the wall's source stays, its drawing is cut.
    let mark = s.redraw_mark();
    s.put_json(
        r##"[{"id":2,"layerId":"pencere","kind":"opening","at":3,"width":1.2,"form":"window",
              "place":[{"x":2.4,"y":0.125},{"x":2.4,"y":-0.125},{"x":3.6,"y":0.125},{"x":3.6,"y":-0.125}],"frame":0.06}]"##,
    )
    .unwrap();
    s.set_hosts([(2.0, Some(1.0))]);
    assert_ne!(s.get(1.0).unwrap().expanded, whole, "the wall is cut");
    assert!(
        s.redrawn_since(mark)
            .expect("the list reaches back")
            .contains(&1.0)
    );
    // Taken off: the wall closes, named again.
    let mark = s.redraw_mark();
    s.remove(&[2.0]);
    assert_eq!(s.get(1.0).unwrap().expanded, whole, "the wall whole again");
    assert!(
        s.redrawn_since(mark)
            .expect("the list reaches back")
            .contains(&1.0)
    );
    // A wall joined at its end: the first wall's corner changes, and it is named.
    let mark = s.redraw_mark();
    s.put_json(r##"[{"id":3,"layerId":"duvar","kind":"wall","pts":[{"x":6,"y":0},{"x":6,"y":4}],"width":0.25,"justify":"center"}]"##)
        .unwrap();
    assert_ne!(s.get(1.0).unwrap().expanded, whole, "joined at its end");
    assert!(
        s.redrawn_since(mark)
            .expect("the list reaches back")
            .contains(&1.0)
    );
    // Nothing since now; a mark from another store's future: none.
    assert_eq!(s.redrawn_since(s.redraw_mark()), Some(&[][..]));
    assert_eq!(s.redrawn_since(s.redraw_mark() + 5), None);
    // Another drawing typeface: a text measured again with it is named too.
    s.put_json(r##"[{"id":4,"layerId":"yazi","kind":"text","p":{"x":1,"y":2},"text":"Salon","height":0.3}]"##)
        .unwrap();
    let mark = s.redraw_mark();
    s.set_font(crate::text::Font::from_id("arimo"));
    assert!(
        s.redrawn_since(mark)
            .expect("the list reaches back")
            .contains(&4.0)
    );
}

/// docs/adr/9224: another detail of the walls (a zoom across 1:30 or 1:75, docs/adr/0339 §4) draws a door and a
/// window otherwise too, not only their wall. Each object drawn for the view is named as drawn anew, whatever its
/// layer: on a layer of its own a window kept its jambs at the old detail while its wall took the new one.
#[test]
fn another_detail_names_every_object_drawn_for_it_as_drawn_anew() {
    let mut s = Store::new();
    s.set_wall_view(View::new(Detail::Schematic, 100.0));
    s.put_json(r##"[{"id":1,"layerId":"duvar","kind":"wall","pts":[{"x":0,"y":0},{"x":6,"y":0}],"width":0.25,"justify":"center"},
                    {"id":2,"layerId":"pencere","kind":"opening","at":3,"width":1.2,"form":"window",
                     "place":[{"x":2.4,"y":0.125},{"x":2.4,"y":-0.125},{"x":3.6,"y":0.125},{"x":3.6,"y":-0.125}],"frame":0.06},
                    {"id":3,"layerId":"cizim","kind":"line","a":{"x":0,"y":2},"b":{"x":6,"y":2}}]"##)
        .unwrap();
    s.set_hosts([(2.0, Some(1.0))]);
    let window = s.get(2.0).unwrap().expanded.clone();
    let mark = s.redraw_mark();
    s.set_wall_view(View::new(Detail::Detailed, 20.0));
    assert_ne!(
        s.get(2.0).unwrap().expanded,
        window,
        "the window is drawn otherwise in detail"
    );
    let named = s.redrawn_since(mark).expect("the list reaches back");
    assert!(
        named.contains(&1.0) && named.contains(&2.0),
        "the wall and its window: {named:?}"
    );
    assert!(
        !named.contains(&3.0),
        "a line does not follow the walls' view"
    );
    assert_eq!(s.following_view().collect::<Vec<_>>(), vec![1.0, 2.0]);
    // The same view again: nothing.
    let mark = s.redraw_mark();
    s.set_wall_view(View::new(Detail::Detailed, 20.0));
    assert_eq!(s.redrawn_since(mark), Some(&[][..]));
}

/// Openings on one wall that start at the same place come in their ids' order, whatever the order the store's
/// tables walk them in: each one's hole is cut in the same order on every run and with any hash.
#[test]
fn holes_starting_at_one_place_come_in_their_openings_order() {
    let door = |id: u32, width: f64| {
        let (a, b) = (2.0, 2.0 + width);
        format!(
            r#"{{"id":{id},"layerId":"a","kind":"opening","at":2,"anchor":"start","width":{width},"form":"door",
                 "place":[{{"x":{a},"y":0.125}},{{"x":{a},"y":-0.125}},{{"x":{b},"y":0.125}},{{"x":{b},"y":-0.125}}]}}"#
        )
    };
    let json = format!(
        r#"[{{"id":1,"layerId":"a","kind":"wall","pts":[{{"x":0,"y":0}},{{"x":6,"y":0}}],"width":0.25,"justify":"center"}},
            {},{},{},{}]"#,
        door(7, 0.7),
        door(3, 0.8),
        door(5, 0.9),
        door(9, 1.0)
    );
    let mut s = Store::new();
    s.put_json(&json).unwrap();
    s.set_hosts([7.0, 3.0, 5.0, 9.0].map(|o| (o, Some(1.0))));
    let holes = s.intervals(&[1.0f64.to_bits()]);
    let ends: Vec<(f64, f64)> = holes[0].iter().map(|h| (h.s0, h.s1)).collect();
    // Ids 3, 5, 7, 9: widths 0.8, 0.9, 0.7, 1.0 from 2.
    assert_eq!(ends, [(2.0, 2.8), (2.0, 2.9), (2.0, 2.7), (2.0, 3.0)]);
}
