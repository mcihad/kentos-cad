//! The building in 3D: its bodies, picking, editing, the sun, masses, rooms and the axonometric view (scene3d_building_tests.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

#[test]
fn the_section_building_shows_the_bodies_its_ifc_file_holds() {
    let mut app = open(building());
    let _ = app.update(Message::Run("scene3d.view"));
    // Beside the plan, in a window of its own (scene3d_view.rs): nothing over the drawing.
    assert!(app.dialog.is_none() && app.surface_wanted(crate::windows::Surface::Scene3d));
    let w = app.scene3d_window.as_ref().expect("the window");
    let b = w.building.as_ref().expect("a building");
    let (bodies, rooms, zones, storeys) = (
        b.bodies(),
        b.with_body_of("IfcSpace"),
        b.with_body_of("IfcSpatialZone"),
        b.storeys_count(),
    );
    let (all, room_bodies) = shown_bodies(&app);
    assert_eq!(w.scene_sources(), all, "every body and room in the scene");
    assert!(
        w.scene_parts().contains(&WALL) && w.scene_parts().contains(&ROOM),
        "{:?}",
        w.scene_parts()
    );
    assert_eq!(
        bodies + rooms + zones,
        bodies_in_the_file(&mut app),
        "as many objects with a body as the IFC file holds"
    );
    // 16 walls, 5 doors, 9 windows, 3 slabs, 16 columns, 8 beams, a stair, 10 rooms and the 4 far zones (each storey's
    // included and excluded area, docs/adr/8069): the 72 bodies an independent reader shows of the file. The zones are
    // see-through volumes like the rooms.
    assert_eq!(
        (bodies, rooms, zones),
        (58, 10, 4),
        "the section building's elements, rooms and zones"
    );
    assert_eq!(storeys, 2);
    // The viewer's panes: the tree and the details beside the scene, the model's schema in the status bar.
    let b = app
        .scene3d_window
        .as_ref()
        .and_then(|w| w.building.as_ref())
        .expect("a building");
    assert!(!b.viewer.rows().is_empty(), "the tree");
    assert!(
        b.viewer
            .facts
            .iter()
            .any(|(words, _)| words.starts_with("IFC4")),
        "{:?}",
        b.viewer.facts
    );
    // A storey hidden takes its bodies away; the rooms hidden take the pale volumes away; both come back.
    send(&mut app, W::Storey(storeys - 1));
    let w = app.scene3d_window.as_ref().expect("the window");
    assert!(w.scene_sources() < all);
    send(&mut app, W::Storey(storeys - 1));
    send(&mut app, W::Viewer(kentos_model_view_ui::Message::Spaces));
    let w = app.scene3d_window.as_ref().expect("the window");
    assert_eq!(w.scene_sources(), all - room_bodies);
    assert!(!w.scene_parts().contains(&ROOM));
    send(&mut app, W::Viewer(kentos_model_view_ui::Message::Spaces));
    assert_eq!(
        app.scene3d_window
            .as_ref()
            .expect("the window")
            .scene_sources(),
        all
    );
    // The building is seen as it is: no vertical exaggeration.
    assert_eq!(
        app.scene3d_window
            .as_ref()
            .expect("the window")
            .exaggeration()
            .factor,
        1.0
    );
}

#[test]
fn a_click_on_a_wall_selects_it_in_the_plan_and_the_plan_s_selection_shows_in_3d() {
    let mut app = open(building());
    let _ = app.update(Message::Run("scene3d.view"));
    let wall = click_on(&mut app, WALL).expect("a wall seen and clicked");
    let doc = &app.document.as_ref().expect("the building").model;
    let slot = doc
        .slot_of(kentos_domain::Uuid::parse_str(&wall).expect("an id"))
        .expect("the wall's object");
    assert!(
        matches!(doc.get(slot), Some(Entity::Wall(_))),
        "a wall in the plan"
    );
    assert_eq!(
        app.selection.ids().to_vec(),
        vec![slot],
        "the wall selected in the plan"
    );
    let w = app.scene3d_window.as_ref().expect("the window");
    assert_eq!(w.parts_of(&wall), vec![SELECTED], "the wall drawn selected");
    let v = w
        .building
        .as_ref()
        .and_then(|b| b.viewer.view())
        .expect("the model shown");
    let chosen = v.selected().expect("chosen in the viewer");
    assert_eq!(v.input().objects[chosen].class, "IfcWall");
    assert!(
        w.building
            .as_ref()
            .and_then(|b| b.viewer.details())
            .is_some(),
        "its details read from the model"
    );
    // The sky empties the selection, as a click on nothing in the plan does.
    send(&mut app, W::Pick(2.0, 2.0, 1240.0, 560.0));
    assert!(app.selection.ids().is_empty());
    assert!(
        !app.scene3d_window
            .as_ref()
            .expect("the window")
            .scene_parts()
            .contains(&SELECTED)
    );
    // Selected in the plan, shown selected when the window opens.
    send(&mut app, W::Close);
    app.selection.set(vec![slot]);
    let _ = app.update(Message::Run("scene3d.view"));
    assert_eq!(
        app.scene3d_window
            .as_ref()
            .expect("the window")
            .parts_of(&wall),
        vec![SELECTED]
    );
    // The plan's selection changes while the window is open beside it: the next message paints it.
    app.selection.set(Vec::new());
    send(&mut app, W::Legend);
    assert_eq!(
        app.scene3d_window
            .as_ref()
            .expect("the window")
            .parts_of(&wall),
        vec![WALL]
    );
    app.selection.set(vec![slot]);
    send(&mut app, W::Legend);
    assert_eq!(
        app.scene3d_window
            .as_ref()
            .expect("the window")
            .parts_of(&wall),
        vec![SELECTED]
    );
    // The model changes (the wall deleted, as an undo would while the window is open): the scene is made again.
    let before = app
        .scene3d_window
        .as_ref()
        .expect("the window")
        .building
        .as_ref()
        .expect("a building")
        .bodies();
    let doc = &mut app.document.as_mut().expect("the building").model;
    let answer = kentos_native_application::registry::run(
        &mut kentos_native_application::ExecutionContext::new(doc),
        "cad.entities.delete",
        kentos_commands::CallOp::Execute,
        serde_json::json!({"uids": [wall]}),
    )
    .expect("deletes the wall");
    assert_eq!(answer["status"], "completed", "{answer}");
    send(&mut app, W::Fit);
    let w = app.scene3d_window.as_ref().expect("the window");
    assert_eq!(
        w.building.as_ref().expect("a building").bodies(),
        before - 1
    );
    assert!(w.parts_of(&wall).is_empty(), "the wall is gone from 3D");
}

#[test]
fn an_edit_makes_the_model_again_and_the_view_stays() {
    let mut app = open(building());
    let _ = app.update(Message::Run("scene3d.view"));
    // The view as the user left it: turned, the ground storey hidden, a search typed, a level cut.
    send(&mut app, W::View(2));
    send(&mut app, W::Storey(0));
    send(
        &mut app,
        W::Viewer(kentos_model_view_ui::Message::Search("kolon".into())),
    );
    send(
        &mut app,
        W::Viewer(kentos_model_view_ui::Message::Cut(
            kentos_model_view::Cut::Level,
        )),
    );
    let before = {
        let b = app
            .scene3d_window
            .as_ref()
            .and_then(|w| w.building.as_ref())
            .expect("a building");
        (
            b.viewer.orbit,
            b.viewer.query.clone(),
            b.viewer.section,
            b.viewer.found().len(),
            b.bodies(),
        )
    };
    // A column deleted, as an undo would while the window is open.
    let column = {
        let snap = app
            .document
            .as_ref()
            .expect("the building")
            .model
            .to_snapshot_v2();
        snap.entities
            .iter()
            .zip(&snap.uids)
            .find(|(e, _)| matches!(e, Entity::Column(_)))
            .map(|(_, u)| u.to_string())
            .expect("a column")
    };
    let doc = &mut app.document.as_mut().expect("the building").model;
    let answer = kentos_native_application::registry::run(
        &mut kentos_native_application::ExecutionContext::new(doc),
        "cad.entities.delete",
        kentos_commands::CallOp::Execute,
        serde_json::json!({"uids": [column]}),
    )
    .expect("deletes the column");
    assert_eq!(answer["status"], "completed", "{answer}");
    send(&mut app, W::Legend);
    let b = app
        .scene3d_window
        .as_ref()
        .and_then(|w| w.building.as_ref())
        .expect("a building");
    assert_eq!(b.bodies(), before.4 - 1, "made again from the drawing");
    assert_eq!(b.viewer.orbit, before.0, "the camera stays");
    assert_eq!(b.viewer.query, before.1, "the search stays");
    assert_eq!(b.viewer.section, before.2, "the section stays");
    assert_eq!(
        b.viewer.found().len(),
        before.3 - 1,
        "the search finds one column fewer"
    );
    assert_eq!(b.storeys_count(), 2);
    let w = app.scene3d_window.as_ref().expect("the window");
    assert!(w.parts_of(&column).is_empty(), "the column is gone from 3D");
    // The ground storey still hidden, by its key.
    let hidden = b.viewer.view().map(|v| {
        v.input()
            .objects
            .iter()
            .enumerate()
            .filter(|(i, o)| o.category == Category::Storey && v.is_hidden(*i))
            .count()
    });
    assert_eq!(hidden, Some(1), "the storey hidden stays hidden");
}

/// Güneş (scene3d_sun.rs, docs/adr/8177 §4): without a place it says where to give one and stays off; with the Gölge
/// tool's latitude and longitude it lights the building by its day's noon sun (21 Aralık in Sivas: from the south, 26°
/// up), steps an hour, takes another day, never steps to an hour the sun is down, and goes off.
#[test]
fn the_sun_lights_the_building_by_the_shadow_tool_s_place_and_steps_its_hours() {
    use crate::scene3d_sun::SunChange;
    use kentos_interaction::Level;
    let mut app = open(building());
    let _ = app.update(Message::Run("scene3d.view"));
    let sun = |app: &App| {
        let b = app
            .scene3d_window
            .as_ref()
            .and_then(|w| w.building.as_ref())
            .expect("a building");
        (b.sun, b.viewer.sun)
    };
    send(&mut app, W::Sun(SunChange::Toggle));
    assert_eq!(sun(&app), (None, None), "no place: off");
    assert!(
        app.log.said(
            Level::Warn,
            "Gölge (GL) aracında enlem (E) ve boylamla (B) verin"
        ),
        "{:?}",
        app.log.last()
    );
    app.memory.sun_shadow.lat = Some(39.75);
    app.memory.sun_shadow.lon = Some(37.02);
    send(&mut app, W::Sun(SunChange::Toggle));
    let (at, towards) = sun(&app);
    let at = at.expect("on");
    assert_eq!((at.day, at.hour), (0, 12.0), "the tool's day and hour");
    let up = towards.expect("lit by the sun")[2];
    assert!(
        (up - kentos_num::sin(26.5f64.to_radians())).abs() < 0.01,
        "21 Aralık 12:00, 26,5° up: {up}"
    );
    assert!(
        app.log
            .said(Level::Info, "Güneş: 21 Aralık 12:00, yüksekliği 26,5°"),
        "{:?}",
        app.log.last()
    );
    send(&mut app, W::Sun(SunChange::Hour(1)));
    assert_eq!(sun(&app).0.map(|a| a.hour), Some(13.0));
    send(&mut app, W::Sun(SunChange::Day(2)));
    let (at, towards) = sun(&app);
    assert_eq!(
        at.map(|a| (a.day, a.hour)),
        Some((2, 13.0)),
        "21 Haziran at 13:00"
    );
    assert!(
        towards.expect("lit")[2] > 0.9,
        "the summer sun high: {towards:?}"
    );
    // Back to December and back an hour at a time: the hour never goes where the sun is down, and says so.
    send(&mut app, W::Sun(SunChange::Day(0)));
    for _ in 0..8 {
        send(&mut app, W::Sun(SunChange::Hour(-1)));
    }
    let hour = sun(&app).0.expect("on").hour;
    assert!(
        (7.0..=9.0).contains(&hour) && hour >= 7.5,
        "the earliest hour the sun is up: {hour}"
    );
    assert!(
        app.log.said(Level::Warn, "güneş ufkun altında"),
        "{:?}",
        app.log.last()
    );
    assert!(sun(&app).1.expect("still lit")[2] > 0.0);
    send(&mut app, W::Sun(SunChange::Toggle));
    assert_eq!(sun(&app), (None, None), "off");
}

/// Kütle (docs/adr/8178): a massing study alone opens in 3D, each mass a body of its own under its name, from its
/// bottom to its top, a round one's arcs in points; beside a building the masses join its bodies while the IFC file
/// holds none of them.
#[test]
fn masses_open_in_3d_each_a_body_and_join_a_building_s_bodies_outside_its_ifc_file() {
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    let block = serde_json::json!({"kind": "mass", "name": "Blok A", "height": 12.0, "offset": -1.5, "arch": {"level": "k1"},
        "parts": [{"outer": {"pts": [p(0.0, 0.0), p(20.0, 0.0), p(20.0, 16.0), p(0.0, 16.0)]},
                   "holes": [{"pts": [p(6.0, 5.0), p(14.0, 5.0), p(14.0, 11.0), p(6.0, 11.0)]}]}]});
    let tower = serde_json::json!({"kind": "mass", "height": 30.0,
        "parts": [{"outer": {"pts": [p(33.0, 8.0), p(27.0, 8.0)], "bulges": [1.0, 1.0]}}]});
    let mut app = open(with_masses(vec![block.clone(), tower]));
    let _ = app.update(Message::Run("scene3d.view"));
    let b = app
        .scene3d_window
        .as_ref()
        .and_then(|w| w.building.as_ref())
        .expect("masses alone are a model to look at");
    let input = b.viewer.view().expect("shown").input();
    let masses: Vec<_> = input
        .bodies
        .iter()
        .filter(|x| input.objects[x.object].category == Category::Mass)
        .collect();
    assert_eq!(masses.len(), 2, "a body each");
    // The drawing's own, not an underlay's: their own part and colour, opaque, casting shadows.
    assert!(
        masses.iter().all(|x| !input.is_apart(x.object)),
        "not apart"
    );
    assert!(
        app.scene3d_window
            .as_ref()
            .expect("the window")
            .scene_parts()
            .contains(&parts::MASS)
    );
    let names: Vec<&str> = masses
        .iter()
        .map(|x| input.objects[x.object].label.as_str())
        .collect();
    assert_eq!(names, ["Blok A", "Kütle"], "by its name, else Kütle");
    let heights = |x: &kentos_model_view::BodyIn| {
        let zs: Vec<f64> = x.positions.iter().map(|q| q[2]).collect();
        (
            zs.iter().copied().fold(f64::MAX, f64::min),
            zs.iter().copied().fold(f64::MIN, f64::max),
        )
    };
    assert_eq!(
        heights(masses[0]),
        (1.5, 13.5),
        "1. kat's floor at 3 m, 1.5 m under it, 12 m high"
    );
    assert_eq!(
        masses[0].positions.len(),
        16,
        "its 4 corners and its courtyard's 4, below and above"
    );
    let round = masses[1];
    assert!(
        round.positions.len() > 32,
        "the circle in points: {}",
        round.positions.len()
    );
    assert!(
        round
            .positions
            .iter()
            .all(|q| (kentos_num::hypot(q[0] - 30.0, q[1] - 8.0) - 3.0).abs() < 1e-6),
        "on its circle"
    );
    // Beside the section building: one body more in the view, none more in the file.
    let mut alone = open(building());
    let _ = alone.update(Message::Run("scene3d.view"));
    let (bodies, in_file) = (shown_bodies(&alone).0, bodies_in_the_file(&mut alone));
    let mut snap = building();
    let id = snap.entities.iter().map(|e| e.base().id).max().unwrap_or(0) + 1;
    let mut mass = block;
    mass["id"] = serde_json::json!(id);
    mass["layerId"] = serde_json::json!("0");
    mass["attrs"] = serde_json::json!({});
    snap.entities
        .push(serde_json::from_value(mass).expect("a mass"));
    let mut uid = [0x33u8; 16];
    uid[15] = 0x01;
    snap.uids.push(kentos_commands::EntityId(uid));
    let mut app = open(snap);
    let _ = app.update(Message::Run("scene3d.view"));
    assert_eq!(
        shown_bodies(&app).0,
        bodies + 1,
        "the building's bodies and the mass"
    );
    // In the drawing's frame as the building is: the walls' bodies stand where the walls are drawn.
    let b = app
        .scene3d_window
        .as_ref()
        .and_then(|w| w.building.as_ref())
        .expect("a building");
    let input = b.viewer.view().expect("shown").input();
    let bounds = |of: Category| {
        input
            .bodies
            .iter()
            .filter(|x| input.objects[x.object].category == of)
            .flat_map(|x| x.positions.iter())
            .fold(
                [f64::MAX, f64::MAX, f64::MIN, f64::MIN],
                |[a, b, c, d], q| [a.min(q[0]), b.min(q[1]), c.max(q[0]), d.max(q[1])],
            )
    };
    assert_eq!(
        bounds(Category::Mass),
        [0.0, 0.0, 20.0, 16.0],
        "the mass where it is drawn"
    );
    let drawn = snap_walls(&building());
    let shown = bounds(Category::Wall);
    assert!(
        drawn.iter().zip(shown).all(|(d, s)| (d - s).abs() < 0.5),
        "walls drawn {drawn:?}, shown {shown:?}"
    );
    assert_eq!(
        bodies_in_the_file(&mut app),
        in_file,
        "the IFC file as without it"
    );
}

#[test]
fn two_rooms_of_one_storey_that_share_ground_are_found_and_red_in_3d() {
    // As drawn, the building's rooms do not overlap.
    let mut app = open(building());
    let _ = app.update(Message::Run("arch.audit"));
    app.arch_audit_standards_settle();
    let found = |app: &App| {
        app.modules
            .arch()
            .arch_audit
            .audited
            .as_ref()
            .expect("checked")
            .findings
            .iter()
            .filter(|f| f.code == "digital_quality_room_overlap")
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(found(&app).is_empty(), "{:?}", found(&app));
    let (snapshot, first, square) = with_an_overlapping_room();
    let mut app = open(snapshot);
    let _ = app.update(Message::Run("arch.audit"));
    app.arch_audit_standards_settle();
    let f = found(&app);
    assert_eq!(f.len(), 1, "{f:?}");
    let mut uids = f[0].uids.clone();
    uids.sort();
    let mut want = vec![first.clone(), square.clone()];
    want.sort();
    assert_eq!(uids, want);
    assert!(
        f[0].message.contains("1.00 m² örtüşüyor"),
        "{}",
        f[0].message
    );
    // The finding's row chosen in Denetim: 3B görünüm paints its two rooms, nothing else.
    choose_the_overlap(&mut app);
    let _ = app.update(Message::Run("scene3d.view"));
    let w = app.scene3d_window.as_ref().expect("the window");
    assert_eq!(w.parts_of(&first), vec![FOUND_ROOM]);
    assert_eq!(w.parts_of(&square), vec![FOUND_ROOM]);
    let b = w.building.as_ref().expect("a building");
    assert!(b.legend().iter().any(|(name, _)| *name == "Bulgulu mahal"));
    assert!(
        !w.scene_parts().contains(&FOUND),
        "only the rooms found: {:?}",
        w.scene_parts()
    );
    assert_eq!(b.found_shown(), 2, "the status bar's findings");
    assert!(
        b.viewer
            .facts
            .iter()
            .any(|(words, _)| words == "2 nesnede bulgu"),
        "{:?}",
        b.viewer.facts
    );
}

/// 3B görünüm paftada (docs/adr/8175): Aksonometri turns the window's camera orthographic; Paftaya koy with no sheet in
/// front places nothing and says what to do.
#[test]
fn aksonometri_turns_the_camera_and_paftaya_koy_asks_for_a_sheet_in_front() {
    let mut app = open(building());
    let _ = app.update(Message::Run("scene3d.view"));
    send(
        &mut app,
        W::Viewer(kentos_model_view_ui::Message::Axonometric),
    );
    let b = app
        .scene3d_window
        .as_ref()
        .and_then(|w| w.building.as_ref())
        .expect("a building");
    assert!(matches!(
        b.viewer.camera().projection,
        kentos_scene3d::Projection::Orthographic { .. }
    ));
    assert!(!app.sheets.is_active());
    send(&mut app, W::ToSheet);
    let said = app.log.last().expect("said");
    assert_eq!(said.level, kentos_interaction::Level::Warn);
    assert_eq!(
        said.text,
        "Önde pafta yok: önce 3B görünümün konacağı paftayı açın."
    );
}
