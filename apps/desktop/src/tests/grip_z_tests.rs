//! Z through the grips (docs/adr/9407 §3 and decision 8, docs/adr/0160 §4) in a CAD project, with the real mouse on
//! the drawing area and a typed point: a path with a Z on each vertex, selected. A grip moves in plan; a vertex keeps
//! its Z. The vertex an edge's middle grip adds is where it is let go: on the edge at the edge's Z there; off it it
//! has none of its own, as a drawn point, and the path's others have theirs, so the command asks (docs/adr/9407
//! decision 12) and the card's answer writes it.
//!
//! Test code only.

use kentos_domain::Slot;

use crate::app::{App, Message};
use crate::files_testing::make_cad;
use crate::tools_scenes::{E, N, Objects, at, open, typed};
use crate::viewport::Event;

/// The path (1): (0, 0) at 10 m, (10, 0) at 20 m, (10, 10) at 30 m.
fn ground() -> Objects {
    let mut o = Objects::new();
    o.path_z(
        "parsel",
        &[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
        false,
        &[Some(10.0), Some(20.0), Some(30.0)],
        &[],
    );
    o
}

/// A drawing area of its own size, the camera on the path, the path selected: the cursor's place on the screen is a
/// place on the drawing.
fn app() -> App {
    let mut app = App::boot(None).0;
    let size = iced::Size::new(1440.0, 900.0);
    let _ = app.update(Message::WindowResized(size));
    open(&mut app, ground());
    make_cad(&mut app);
    app.tab = "home";
    app.command_expanded = false;
    app.draft.snap = false;
    let mut screen = crate::files_testing::offscreen(size);
    let mut update = |app: &mut App, m: Message| {
        let _ = app.update(m);
    };
    screen.settle(&mut app, App::view, &mut update);
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds {
            min_x: E - 5.0,
            min_y: N - 5.0,
            max_x: E + 15.0,
            max_y: N + 15.0,
        },
        24.0,
    );
    app.selection.set([Slot(1)]);
    app
}

/// The grip at `from` pressed, dragged to `to` and let go: written in one step.
fn drag(app: &mut App, from: [f64; 2], to: [f64; 2]) {
    let (from, to) = (at(app, from), at(app, to));
    let _ = app.update(Message::Viewport(Event::Moved(from)));
    let _ = app.update(Message::Viewport(Event::Pressed(from)));
    let _ = app.update(Message::Viewport(Event::Moved(to)));
    let _ = app.update(Message::Viewport(Event::Released(to)));
}

/// The path's vertices (east and north from the drawing's origin) and Zs.
fn path(app: &App) -> (Vec<[f64; 2]>, Option<Vec<Option<f64>>>) {
    let doc = &app.document.as_ref().expect("a drawing").model;
    match doc.get(Slot(1)) {
        Some(kentos_commands::Entity::Polyline(p)) => (
            p.pts.iter().map(|q| [q.x - E, q.y - N]).collect(),
            p.zs.clone(),
        ),
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_edge_s_middle_grip_let_go_off_the_edge_asks_about_the_new_vertex_s_z() {
    let mut app = app();
    // The second edge's middle (10, 5) dragged 2 m east: a vertex there, off the edge, has no Z of its own while the
    // others have theirs. The command asks and writes nothing (docs/adr/9407 decision 12).
    drag(&mut app, [10.0, 5.0], [12.0, 5.0]);
    assert_eq!(path(&app).0.len(), 3, "nothing written");
    assert!(app.mixed.asked.is_some(), "the card asks");
    // Çalışma kotunu ver: the new vertex takes the project's working elevation (0); the others keep theirs.
    let _ = app.update(Message::MixedNotice(crate::mixed_notice::Event::Answer(
        kentos_commands::MixedDimensions::Work,
    )));
    let (pts, zs) = path(&app);
    assert_eq!(pts.len(), 4, "{pts:?}");
    assert!(
        (pts[2][0] - 12.0).abs() < 0.05 && (pts[2][1] - 5.0).abs() < 0.05,
        "{pts:?}"
    );
    assert_eq!(
        zs,
        Some(vec![Some(10.0), Some(20.0), Some(0.0), Some(30.0)]),
        "{pts:?}"
    );
    // One undo step takes it back with its Zs.
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!(path(&app).1, Some(vec![Some(10.0), Some(20.0), Some(30.0)]));
}

#[test]
fn an_edge_s_middle_grip_put_on_the_edge_adds_a_vertex_at_the_edge_s_z_there() {
    let mut app = app();
    // The second edge's middle (10, 5) clicked, then put 1 m south by a typed point: (10, 4), on the edge, 40 % of
    // the way from 20 m to 30 m: at 24 m.
    let middle = at(&app, [10.0, 5.0]);
    let _ = app.update(Message::Viewport(Event::Moved(middle)));
    let _ = app.update(Message::Viewport(Event::Pressed(middle)));
    let _ = app.update(Message::Viewport(Event::Released(middle)));
    typed(&mut app, "@0,-1");
    let (pts, zs) = path(&app);
    assert_eq!(pts.len(), 4, "{pts:?}");
    assert!(
        (pts[2][0] - 10.0).abs() < 1e-9 && (pts[2][1] - 4.0).abs() < 1e-9,
        "{pts:?}"
    );
    let zs = zs.expect("Zs");
    assert_eq!((zs[0], zs[1], zs[3]), (Some(10.0), Some(20.0), Some(30.0)));
    assert!(zs[2].is_some_and(|z| (z - 24.0).abs() < 1e-9), "{zs:?}");
}

#[test]
fn a_vertex_grip_moves_it_in_plan_with_its_z() {
    let mut app = app();
    drag(&mut app, [10.0, 0.0], [12.0, 1.0]);
    let (pts, zs) = path(&app);
    assert_eq!(pts.len(), 3, "{pts:?}");
    assert!(
        (pts[1][0] - 12.0).abs() < 0.05 && (pts[1][1] - 1.0).abs() < 0.05,
        "{pts:?}"
    );
    assert_eq!(zs, Some(vec![Some(10.0), Some(20.0), Some(30.0)]));
}
