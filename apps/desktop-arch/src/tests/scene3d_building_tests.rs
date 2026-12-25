//! 3B görünüm of a building (scene3d_building.rs, docs/adr/8067, 8119; plan/bim-plan.md BIM-06): on the section
//! building (fixtures/arch/v1/section-building.kcad, written without KentOS code) the window's viewer shows the bodies
//! the IFC file holds, as many as it holds; a click on a wall selects it in the plan and the plan's selection shows in
//! 3D; the storeys and the rooms hide; an edit makes the model again and the view stays; two rooms of one storey that
//! share ground are the Mimari audit's finding and red in 3D.

use crate::arch::ArchState;
use crate::arch_ext::*;
use kentos_commands::Entity;
use kentos_model_view::{Category, parts};
use kentos_scene3d::Viewport;

use crate::app::{App, Message};
use crate::scene3d_window::Event as W;

// The tests by topic (plan/bakim.md BK-40).
#[path = "scene3d_building_tests/behaviour.rs"]
mod behaviour;
#[path = "scene3d_building_tests/screens.rs"]
mod screens;
#[path = "scene3d_building_tests/window.rs"]
mod window;

/// The viewer's parts (kentos_model_view::parts): a wall, a room, the selected, a found body, a room found something
/// about.
const WALL: u32 = 0;
const ROOM: u32 = parts::SPACE;
const SELECTED: u32 = parts::SELECTED;
const FOUND: u32 = parts::FOUND;
const FOUND_ROOM: u32 = parts::FOUND_SPACE;

pub(crate) fn open(snapshot: kentos_commands::DocumentSnapshotV2) -> App {
    let (mut app, _) = App::boot(None);
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

pub(crate) fn building() -> kentos_commands::DocumentSnapshotV2 {
    kentos_kcad::decode(include_bytes!(
        "../../../../fixtures/arch/v1/section-building.kcad"
    ))
    .expect("decodes")
}

fn send(app: &mut App, e: W) {
    let _ = app.update(Message::Scene3d(e));
}

/// The STEP record's arguments at the top level (strings with their quotes, lists with their parentheses).
pub(crate) fn arguments(record: &str) -> Vec<String> {
    let inner = record.split_once('(').map_or("", |(_, r)| r);
    let inner = inner.trim_end().trim_end_matches(';').trim_end_matches(')');
    let (mut out, mut cur, mut depth, mut quoted) = (Vec::new(), String::new(), 0, false);
    for ch in inner.chars() {
        match ch {
            '\'' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => {
                out.push(std::mem::take(&mut cur));
                continue;
            }
            _ => {}
        }
        cur.push(ch);
    }
    out.push(cur);
    out
}

/// How many building elements, spaces and spatial zones the IFC file `cad.arch.ifc` writes has with a body (an
/// `IfcProduct`'s seventh argument, its representation, given), read from the file's text: the bodies another reader
/// shows (an opening is a cut, not a body).
fn bodies_in_the_file(app: &mut App) -> usize {
    const CLASSES: [&str; 18] = [
        "IFCWALL",
        "IFCSLAB",
        "IFCCOLUMN",
        "IFCBEAM",
        "IFCROOF",
        "IFCRAILING",
        "IFCSTAIR",
        "IFCCOVERING",
        "IFCDOOR",
        "IFCWINDOW",
        "IFCTRANSPORTELEMENT",
        "IFCFURNITURE",
        "IFCSANITARYTERMINAL",
        "IFCMEMBER",
        "IFCCHIMNEY",
        "IFCRAMP",
        "IFCSPACE",
        "IFCSPATIALZONE",
    ];
    let dir = kentos_desktop::files_testing::scratch("bina-3b");
    let path = dir.join("bina.ifc");
    let doc = &mut app.document.as_mut().expect("the building").model;
    let answer = kentos_native_application::registry::run(
        &mut kentos_native_application::ExecutionContext::new(doc),
        "cad.arch.ifc",
        kentos_commands::CallOp::Execute,
        serde_json::json!({"path": path.to_string_lossy(), "overwrite": true}),
    )
    .expect("writes the file");
    assert_eq!(answer["status"], "completed", "{answer}");
    let text = std::fs::read_to_string(&path).expect("reads the file");
    let _ = std::fs::remove_dir_all(&dir);
    text.lines()
        .filter_map(|l| l.split_once('=').map(|(_, r)| r.trim()))
        .filter(|r| CLASSES.iter().any(|c| r.starts_with(&format!("{c}("))))
        .filter(|r| arguments(r).get(6).is_some_and(|a| a.trim() != "$"))
        .count()
}

/// A click on the `k`th mesh of `part` seen from the viewer's camera: the first of its triangles' middles the click
/// meets it at; the object's persistent id.
fn click_on(app: &mut App, part: u32) -> Option<String> {
    let vp = Viewport {
        width: 1240.0,
        height: 560.0,
    };
    for k in 0..40 {
        for n in 0..24 {
            let w = app.scene3d_window.as_ref().expect("the window");
            let (cam, ex) = w.drawn_camera();
            let Some((p, owner)) = w.owner_on(part, k, n) else {
                break;
            };
            let Some((x, y, _)) = cam.project(ex.shown(p), &vp) else {
                continue;
            };
            send(app, W::Pick(x as f32, y as f32, 1240.0, 560.0));
            if app
                .scene3d_window
                .as_ref()
                .expect("the window")
                .picked_owner()
                .as_deref()
                == Some(owner.as_str())
            {
                return Some(owner);
            }
        }
    }
    None
}

/// The viewer's bodies (the openings' volumes are holes, not bodies) and its rooms' and zones' bodies.
fn shown_bodies(app: &App) -> (usize, usize) {
    let b = app
        .scene3d_window
        .as_ref()
        .map(|w| &w.building)
        .expect("a building");
    let v = b.viewer.view().expect("the model shown");
    let input = v.input();
    let rooms = input
        .bodies
        .iter()
        .filter(|b| input.objects[b.object].category == Category::Space)
        .count();
    (v.counts().1, rooms)
}

/// The section building with a 1 m square room drawn about the centre of its first rectangular room, on that room's
/// storey.
/// A drawing of `masses` on Zemin kat and 1. kat (3 m each) and nothing else.
fn with_masses(masses: Vec<serde_json::Value>) -> kentos_commands::DocumentSnapshotV2 {
    let mut snapshot = serde_json::json!({
        "format": "kentos.document", "version": 2, "name": "Kütle", "origin": {"x": 0.0, "y": 0.0},
        "settings": {"srid": 0, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
            "plotScale": 100.0, "workspace": "cad", "cadWork": "architecture",
            "arch": {"levels": [{"id": "zemin", "name": "Zemin kat", "elevation": 0.0, "height": 3.0},
                {"id": "k1", "name": "1. kat", "elevation": 3.0, "height": 3.0}]}},
        "layers": [{"id": "0", "name": "0", "type": "layer", "visible": true, "locked": false, "expanded": true,
            "style": {"color": "fg", "lineType": "continuous", "lineWeight": 0.25}, "children": []}],
        "activeLayer": "0", "styles": {"items": [], "categories": []}, "uids": [], "entities": []
    });
    for (i, mut e) in masses.into_iter().enumerate() {
        e["id"] = serde_json::json!(i + 1);
        e["layerId"] = serde_json::json!("0");
        e["attrs"] = serde_json::json!({});
        snapshot["entities"].as_array_mut().unwrap().push(e);
        snapshot["uids"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!(format!(
                "0192f5a1-7242-7000-8000-{:012x}",
                i + 1
            )));
    }
    serde_json::from_value(snapshot).expect("a drawing")
}

/// The drawn walls' extent: their points, half a width out.
fn snap_walls(snap: &kentos_commands::DocumentSnapshotV2) -> [f64; 4] {
    snap.entities
        .iter()
        .fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |acc, e| {
            let Entity::Wall(w) = e else { return acc };
            let half = w.wall.width / 2.0;
            w.wall.pts.iter().fold(acc, |[a, b, c, d], p| {
                [
                    a.min(p.x - half),
                    b.min(p.y - half),
                    c.max(p.x + half),
                    d.max(p.y + half),
                ]
            })
        })
}

fn with_an_overlapping_room() -> (kentos_commands::DocumentSnapshotV2, String, String) {
    let mut snapshot = building();
    let at = snapshot
        .entities
        .iter()
        .position(|e| matches!(e, Entity::Space(s) if s.space.parts.first().is_some_and(|p| p.outer.pts.len() == 4)))
        .expect("a room");
    let first = kentos_domain::Uuid::from_bytes(snapshot.uids[at].0).to_string();
    let Entity::Space(room) = snapshot.entities[at].clone() else {
        unreachable!()
    };
    let pts = &room.space.parts[0].outer.pts;
    let (x, y) = (
        pts.iter().map(|p| p.x).sum::<f64>() / pts.len() as f64,
        pts.iter().map(|p| p.y).sum::<f64>() / pts.len() as f64,
    );
    let mut square = room.clone();
    square.base.id = snapshot
        .entities
        .iter()
        .map(|e| e.base().id)
        .max()
        .unwrap_or(0)
        + 1;
    // Drawn, not found round from the walls: its boundary is the square.
    square.space.sources = None;
    square.space.seed = None;
    square.space.number = None;
    square.space.name = Some("Örtüşen".into());
    square.space.parts = vec![kentos_commands::SpacePart {
        outer: kentos_commands::SpaceRing {
            pts: vec![
                kentos_commands::Vec2 {
                    x: x - 0.5,
                    y: y - 0.5,
                },
                kentos_commands::Vec2 {
                    x: x + 0.5,
                    y: y - 0.5,
                },
                kentos_commands::Vec2 {
                    x: x + 0.5,
                    y: y + 0.5,
                },
                kentos_commands::Vec2 {
                    x: x - 0.5,
                    y: y + 0.5,
                },
            ],
            bulges: None,
        },
        holes: Vec::new(),
    }];
    let id = kentos_domain::Uuid::from_u128(0x8067_0000_0000_0000_0000_0000_0000_0001);
    snapshot.entities.push(Entity::Space(square));
    snapshot
        .uids
        .push(kentos_commands::EntityId(id.into_bytes()));
    (snapshot, first, id.to_string())
}

/// The overlap's row chosen in Denetim, as a click on it chooses it.
fn choose_the_overlap(app: &mut App) {
    let at = app
        .modules
        .arch()
        .arch_audit
        .audited
        .as_ref()
        .expect("checked")
        .findings
        .iter()
        .position(|f| f.code == "digital_quality_room_overlap")
        .expect("the overlap");
    app.modules.arch_mut().arch_audit.chosen.clear();
    app.modules.arch_mut().arch_audit.selected = Some(at);
}

/// The section building with B9's elements (docs/adr/8070): a hip roof over its 1. kat with a chimney over the flues
/// of the hall's west wall on both storeys, an L ramp rising along its east side to ±0.00, and KentOS's library lift,
/// basin and table on the ground floor. Its snapshot after the commands that draw them.
pub(crate) fn with_the_missing_elements() -> kentos_commands::DocumentSnapshotV2 {
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = kentos_domain::Document::from_snapshot_v2(building()).expect("opens");
    let run = |doc: &mut kentos_domain::Document,
               name: &str,
               input: serde_json::Value|
     -> serde_json::Value {
        let answer = registry::run(
            &mut ExecutionContext::new(doc),
            name,
            kentos_commands::CallOp::Execute,
            input,
        )
        .expect("runs");
        assert_eq!(answer["status"], "completed", "{name}: {answer}");
        answer
    };
    let eaves = kentos_native_application::roofs::eaves_from_walls(
        &doc,
        kentos_commands::Vec2 { x: 6.0, y: 4.5 },
        Some("k1"),
        0.5,
    )
    .expect("the walls enclose the point");
    let slopes = vec![33.0; eaves.len()];
    run(
        &mut doc,
        "cad.roofs.create",
        serde_json::json!({"layerId": "0", "roofs": [{"pts": eaves, "slopes": slopes, "overhang": 0.5,
            "arch": {"level": "k1"},
            "parts": [{"kind": "chimney", "at": {"x": 4.5, "y": 8.0}, "width": 0.4, "depth": 0.4}]}]}),
    );
    let halls: Vec<String> = doc
        .entities_with_uids()
        .filter_map(|(u, e)| match e {
            Entity::Wall(w)
                if w.wall.pts.len() == 2 && w.wall.pts.iter().all(|q| (q.x - 4.5).abs() < 1e-9) =>
            {
                Some(u.to_string())
            }
            _ => None,
        })
        .collect();
    for wall in &halls {
        run(
            &mut doc,
            "cad.openings.create",
            serde_json::json!({"layerId": "0", "openings": [
                {"host": wall, "at": 8.0, "width": 0.2, "form": "flue", "operation": "fixed", "depth": 0.07}]}),
        );
    }
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    run(
        &mut doc,
        "cad.ramps.create",
        serde_json::json!({"layerId": "0", "ramps": [{"pts": [p(13.8, 7.0), p(13.8, 1.5), p(16.0, 1.5)],
            "width": 1.2, "rise": 0.45, "base": -0.45, "arch": {"level": "zemin"}}]}),
    );
    let library = include_str!("../../../../catalog/v1/blocks/kentos-temel.kblok");
    run(
        &mut doc,
        "cad.blocks.edit",
        serde_json::json!({"operation": "import", "library": library}),
    );
    for (name, x, y, extra) in [
        (
            "Asansör",
            5.0,
            6.5,
            serde_json::json!({"attributes": {"KISI": "8", "YUK": "630"}}),
        ),
        ("Lavabo", 9.0, 0.2, serde_json::json!({})),
        ("Masa", 2.2, 6.6, serde_json::json!({})),
    ] {
        let mut input = serde_json::json!({"name": name, "at": p(x, y), "layerId": "0", "arch": {"level": "zemin"}});
        for (k, v) in extra.as_object().into_iter().flatten() {
            input[k] = v.clone();
        }
        run(&mut doc, "cad.blocks.insert", input);
    }
    doc.to_snapshot_v2()
}

/// The facade building (fixtures/arch/v1/facade-building.kcad) with a curtain wall 1.5 m east of its east facade
/// (docs/adr/8070 §7): 9 m long, 6 m high from the ground floor, at most 1.50 m between mullions and transoms (6 bays,
/// 4 rows), and its east elevation (mark 3, looking west) drawn at (20, 0).
fn with_a_curtain_wall() -> kentos_commands::DocumentSnapshotV2 {
    use kentos_native_application::{ExecutionContext, registry, sections_edit};
    let snap = kentos_kcad::decode(include_bytes!(
        "../../../../fixtures/arch/v1/facade-building.kcad"
    ))
    .expect("decodes");
    let mut doc = kentos_domain::Document::from_snapshot_v2(snap).expect("opens");
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.walls.create",
        kentos_commands::CallOp::Execute,
        serde_json::json!({"layerId": "0", "walls": [{
            "pts": [{"x": 13.5, "y": 0.0}, {"x": 13.5, "y": 9.0}], "width": 0.15, "height": 6.0,
            "arch": {"level": "zemin"},
            "curtain": {"spacing": 1.5, "rows": 1.5, "panel": "Cam", "frames": "Alüminyum"}
        }]}),
    )
    .expect("runs");
    assert_eq!(answer["status"], "completed", "{answer}");
    let east = doc
        .entities_with_uids()
        .find_map(|(u, e)| match e {
            Entity::ViewMark(v)
                if v.mark.form == kentos_commands::ViewMarkForm::Elevation
                    && v.mark.mark == "3" =>
            {
                Some(u)
            }
            _ => None,
        })
        .expect("mark 3");
    let derived = sections_edit::execute(
        &mut ExecutionContext::new(&mut doc),
        kentos_commands::BuildingSectionsEdit {
            operation: kentos_commands::BuildingSectionsOperation::Derive {
                mark: east.to_string(),
                at: Some(kentos_commands::Vec2 { x: 20.0, y: 0.0 }),
            },
            expected_revision: None,
        },
    );
    assert!(
        matches!(derived, kentos_commands::CommandResult::Completed { .. }),
        "{derived:?}"
    );
    doc.to_snapshot_v2()
}

/// The facade building with the curtain wall of `with_a_curtain_wall` (east of it, 9 m along y, 6 m high, 1.50 m bays
/// and rows), a door in its third bay (its head 2.10 rounded up to the transom at 3.00) and a window over its fifth
/// and sixth bays on the third row (docs/adr/8129); then the east elevation derived 20 m east.
fn with_curtain_openings() -> kentos_commands::DocumentSnapshotV2 {
    use kentos_native_application::{ExecutionContext, registry, sections_edit};
    let snap = kentos_kcad::decode(include_bytes!(
        "../../../../fixtures/arch/v1/facade-building.kcad"
    ))
    .expect("decodes");
    let mut doc = kentos_domain::Document::from_snapshot_v2(snap).expect("opens");
    let run = |doc: &mut kentos_domain::Document, name: &str, input: serde_json::Value| {
        let answer = registry::run(
            &mut ExecutionContext::new(doc),
            name,
            kentos_commands::CallOp::Execute,
            input,
        )
        .expect("runs");
        assert_eq!(answer["status"], "completed", "{name}: {answer}");
        answer
    };
    let answer = run(
        &mut doc,
        "cad.walls.create",
        serde_json::json!({"layerId": "0", "walls": [{
            "pts": [{"x": 13.5, "y": 0.0}, {"x": 13.5, "y": 9.0}], "width": 0.15, "height": 6.0,
            "arch": {"level": "zemin"},
            "curtain": {"spacing": 1.5, "rows": 1.5, "panel": "Cam", "frames": "Alüminyum"}
        }]}),
    );
    let wall = answer["output"]["uids"][0]
        .as_str()
        .expect("its id")
        .to_owned();
    run(
        &mut doc,
        "cad.openings.create",
        serde_json::json!({"layerId": "0", "openings": [
            {"host": wall, "at": 3.75, "width": 1.0, "side": "right"},
            {"host": wall, "form": "window", "at": 7.5, "width": 3.0, "sill": 3.2, "head": 4.4}
        ]}),
    );
    let east = doc
        .entities_with_uids()
        .find_map(|(u, e)| match e {
            Entity::ViewMark(v)
                if v.mark.form == kentos_commands::ViewMarkForm::Elevation
                    && v.mark.mark == "3" =>
            {
                Some(u)
            }
            _ => None,
        })
        .expect("mark 3");
    let derived = sections_edit::execute(
        &mut ExecutionContext::new(&mut doc),
        kentos_commands::BuildingSectionsEdit {
            operation: kentos_commands::BuildingSectionsOperation::Derive {
                mark: east.to_string(),
                at: Some(kentos_commands::Vec2 { x: 20.0, y: 0.0 }),
            },
            expected_revision: None,
        },
    );
    assert!(
        matches!(derived, kentos_commands::CommandResult::Completed { .. }),
        "{derived:?}"
    );
    doc.to_snapshot_v2()
}

/// The facade building with a pergola east of it (docs/adr/8070 §8): four 10/10 Çelik posts 2.60 m tall (their own
/// height) at x 12.6 and 14.6, y 1 and 4; two 5/10 rails on them (y 1 and 4, their undersides at 2.50) and four 4/8
/// rafters across (RAFTER, over the rails at 2.60); then the east elevation derived 20 m east.
fn with_a_pergola() -> kentos_commands::DocumentSnapshotV2 {
    use kentos_native_application::{ExecutionContext, registry, sections_edit};
    let snap = kentos_kcad::decode(include_bytes!(
        "../../../../fixtures/arch/v1/facade-building.kcad"
    ))
    .expect("decodes");
    let mut doc = kentos_domain::Document::from_snapshot_v2(snap).expect("opens");
    let mut run = |name: &str, input: serde_json::Value| {
        let answer = registry::run(
            &mut ExecutionContext::new(&mut doc),
            name,
            kentos_commands::CallOp::Execute,
            input,
        )
        .expect("runs");
        assert_eq!(answer["status"], "completed", "{answer}");
    };
    let post = |x: f64, y: f64| {
        serde_json::json!({"at": {"x": x, "y": y}, "width": 0.1, "depth": 0.1, "height": 2.6, "material": "Çelik",
                           "member": {"predefined": "POST"}, "arch": {"level": "zemin"}})
    };
    run(
        "cad.columns.create",
        serde_json::json!({"layerId": "0", "columns": [
            post(12.6, 1.0), post(14.6, 1.0), post(12.6, 4.0), post(14.6, 4.0)
        ]}),
    );
    let rail = |y: f64| {
        serde_json::json!({"pts": [{"x": 12.5, "y": y}, {"x": 14.7, "y": y}], "width": 0.05, "height": 0.1,
                           "baseOffset": 2.5, "material": "Çelik",
                           "member": {"predefined": "USERDEFINED", "name": "Kayıt"}, "arch": {"level": "zemin"}})
    };
    let rafter = |x: f64| {
        serde_json::json!({"pts": [{"x": x, "y": 0.7}, {"x": x, "y": 4.3}], "width": 0.04, "height": 0.08,
                           "baseOffset": 2.6, "material": "Ahşap", "member": {"predefined": "RAFTER"},
                           "arch": {"level": "zemin"}})
    };
    run(
        "cad.beams.create",
        serde_json::json!({"layerId": "0", "beams": [
            rail(1.0), rail(4.0), rafter(12.9), rafter(13.4), rafter(13.9), rafter(14.4)
        ]}),
    );
    let east = doc
        .entities_with_uids()
        .find_map(|(u, e)| match e {
            Entity::ViewMark(v)
                if v.mark.form == kentos_commands::ViewMarkForm::Elevation
                    && v.mark.mark == "3" =>
            {
                Some(u)
            }
            _ => None,
        })
        .expect("mark 3");
    let derived = sections_edit::execute(
        &mut ExecutionContext::new(&mut doc),
        kentos_commands::BuildingSectionsEdit {
            operation: kentos_commands::BuildingSectionsOperation::Derive {
                mark: east.to_string(),
                at: Some(kentos_commands::Vec2 { x: 20.0, y: 0.0 }),
            },
            expected_revision: None,
        },
    );
    assert!(
        matches!(derived, kentos_commands::CommandResult::Completed { .. }),
        "{derived:?}"
    );
    doc.to_snapshot_v2()
}

/// The facade building with a lean-to pergola east of it (docs/adr/8130): a ledger along its east wall at 3.00–3.10, two
/// posts 2.60 m tall at x 14.6 with a rail on them, five Ahşap rafters from the ledger down to the rail and past it
/// (each from x 12.2 at 3.10 to x 14.9, 0.5625 lower: 2.60 over the rail), and two braces from the posts up to the rail;
/// then the east elevation and section A derived 20 and 40 m east.
fn with_a_sloped_pergola() -> kentos_commands::DocumentSnapshotV2 {
    use kentos_native_application::{ExecutionContext, registry, sections_edit};
    let snap = kentos_kcad::decode(include_bytes!(
        "../../../../fixtures/arch/v1/facade-building.kcad"
    ))
    .expect("decodes");
    let mut doc = kentos_domain::Document::from_snapshot_v2(snap).expect("opens");
    let mut run = |name: &str, input: serde_json::Value| {
        let answer = registry::run(
            &mut ExecutionContext::new(&mut doc),
            name,
            kentos_commands::CallOp::Execute,
            input,
        )
        .expect("runs");
        assert_eq!(answer["status"], "completed", "{answer}");
    };
    let post = |y: f64| {
        serde_json::json!({"at": {"x": 14.6, "y": y}, "width": 0.1, "depth": 0.1, "height": 2.6, "material": "Çelik",
                           "member": {"predefined": "POST"}, "arch": {"level": "zemin"}})
    };
    run(
        "cad.columns.create",
        serde_json::json!({"layerId": "0", "columns": [post(1.0), post(4.0)]}),
    );
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    let member = |pts: serde_json::Value,
                  w: f64,
                  h: f64,
                  base: f64,
                  predefined: &str,
                  material: &str,
                  rise: Option<f64>| {
        let mut m = serde_json::json!({"pts": pts, "width": w, "height": h, "baseOffset": base, "material": material,
                                       "member": {"predefined": predefined}, "arch": {"level": "zemin"}});
        if let Some(r) = rise {
            m["rise"] = serde_json::json!(r);
        }
        m
    };
    let mut beams = vec![
        member(
            serde_json::json!([p(12.15, 0.7), p(12.15, 4.3)]),
            0.05,
            0.1,
            3.0,
            "PURLIN",
            "Ahşap",
            None,
        ),
        member(
            serde_json::json!([p(14.6, 0.7), p(14.6, 4.3)]),
            0.05,
            0.1,
            2.5,
            "PURLIN",
            "Ahşap",
            None,
        ),
        member(
            serde_json::json!([p(14.6, 1.05), p(14.6, 1.5)]),
            0.05,
            0.05,
            2.0,
            "BRACE",
            "Çelik",
            Some(0.45),
        ),
        member(
            serde_json::json!([p(14.6, 3.95), p(14.6, 3.5)]),
            0.05,
            0.05,
            2.0,
            "BRACE",
            "Çelik",
            Some(0.45),
        ),
    ];
    for y in [1.0, 1.75, 2.5, 3.25, 4.0] {
        beams.push(member(
            serde_json::json!([p(12.2, y), p(14.9, y)]),
            0.04,
            0.08,
            3.1,
            "RAFTER",
            "Ahşap",
            Some(-0.5625),
        ));
    }
    run(
        "cad.beams.create",
        serde_json::json!({"layerId": "0", "beams": beams}),
    );
    for (form, letter, x) in [
        (kentos_commands::ViewMarkForm::Elevation, "3", 20.0),
        (kentos_commands::ViewMarkForm::Section, "A", 40.0),
    ] {
        let Some(mark) = doc.entities_with_uids().find_map(|(u, e)| match e {
            Entity::ViewMark(v) if v.mark.form == form && v.mark.mark == letter => Some(u),
            _ => None,
        }) else {
            continue;
        };
        let derived = sections_edit::execute(
            &mut ExecutionContext::new(&mut doc),
            kentos_commands::BuildingSectionsEdit {
                operation: kentos_commands::BuildingSectionsOperation::Derive {
                    mark: mark.to_string(),
                    at: Some(kentos_commands::Vec2 { x, y: 0.0 }),
                },
                expected_revision: None,
            },
        );
        assert!(
            matches!(derived, kentos_commands::CommandResult::Completed { .. }),
            "{derived:?}"
        );
    }
    doc.to_snapshot_v2()
}

/// The facade building with an asma tavan in every ground storey room (docs/adr/8070 §10): each a 12.5 mm Alçıpan
/// covering bound to its room, its underside 2.60 over the storey's floor; then section A derived 20 m east.
fn with_ceilings() -> kentos_commands::DocumentSnapshotV2 {
    use kentos_native_application::{ExecutionContext, registry, sections_edit};
    let snap = kentos_kcad::decode(include_bytes!(
        "../../../../fixtures/arch/v1/facade-building.kcad"
    ))
    .expect("decodes");
    let mut doc = kentos_domain::Document::from_snapshot_v2(snap).expect("opens");
    let rooms: Vec<String> = doc
        .entities_with_uids()
        .filter_map(|(u, e)| match e {
            Entity::Space(s) if !s.space.void && s.space.arch.level.as_deref() == Some("zemin") => {
                Some(u.to_string())
            }
            _ => None,
        })
        .collect();
    let slabs: Vec<serde_json::Value> = rooms
        .iter()
        .map(|r| {
            serde_json::json!({"space": r, "thickness": 0.0125, "offset": 2.6125, "material": "Alçıpan",
                               "arch": {"level": "zemin"}, "covering": {"predefined": "CEILING", "name": "Asma tavan"}})
        })
        .collect();
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.slabs.create",
        kentos_commands::CallOp::Execute,
        serde_json::json!({"layerId": "0", "slabs": slabs}),
    )
    .expect("runs");
    assert_eq!(answer["status"], "completed", "{answer}");
    let section = doc
        .entities_with_uids()
        .find_map(|(u, e)| match e {
            Entity::ViewMark(v)
                if v.mark.form == kentos_commands::ViewMarkForm::Section && v.mark.mark == "A" =>
            {
                Some(u)
            }
            _ => None,
        })
        .expect("section A");
    let derived = sections_edit::execute(
        &mut ExecutionContext::new(&mut doc),
        kentos_commands::BuildingSectionsEdit {
            operation: kentos_commands::BuildingSectionsOperation::Derive {
                mark: section.to_string(),
                at: Some(kentos_commands::Vec2 { x: 20.0, y: 0.0 }),
            },
            expected_revision: None,
        },
    );
    assert!(
        matches!(derived, kentos_commands::CommandResult::Completed { .. }),
        "{derived:?}"
    );
    doc.to_snapshot_v2()
}

/// The section building with railings both sides of its stair and of a ramp east of it (B9's ramp, rising 0.45 m to the
/// ground storey), then sections A and B derived 20 and 45 m east (docs/adr/8128).
fn with_railings() -> kentos_commands::DocumentSnapshotV2 {
    use kentos_native_application::{ExecutionContext, registry, sections_edit};
    let mut doc = kentos_domain::Document::from_snapshot_v2(building()).expect("opens");
    let run = |doc: &mut kentos_domain::Document, name: &str, input: serde_json::Value| {
        let answer = registry::run(
            &mut ExecutionContext::new(doc),
            name,
            kentos_commands::CallOp::Execute,
            input,
        )
        .expect("runs");
        assert_eq!(answer["status"], "completed", "{name}: {answer}");
    };
    let stair = doc
        .entities_with_uids()
        .find_map(|(u, e)| matches!(e, Entity::Stair(_)).then(|| u.to_string()))
        .expect("its stair");
    run(
        &mut doc,
        "cad.arch.edit",
        serde_json::json!({"uids": [stair], "operation": {"kind": "set", "railings": "both"}}),
    );
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    run(
        &mut doc,
        "cad.ramps.create",
        serde_json::json!({"layerId": "0", "ramps": [{"pts": [p(13.8, 7.0), p(13.8, 1.5), p(16.0, 1.5)],
            "width": 1.2, "rise": 0.45, "base": -0.45, "railings": "both", "arch": {"level": "zemin"}}]}),
    );
    for (letter, x) in [("A", 20.0), ("B", 45.0)] {
        let mark = doc
            .entities_with_uids()
            .find_map(|(u, e)| match e {
                Entity::ViewMark(v)
                    if v.mark.form == kentos_commands::ViewMarkForm::Section
                        && v.mark.mark == letter =>
                {
                    Some(u)
                }
                _ => None,
            })
            .expect("the section");
        let derived = sections_edit::execute(
            &mut ExecutionContext::new(&mut doc),
            kentos_commands::BuildingSectionsEdit {
                operation: kentos_commands::BuildingSectionsOperation::Derive {
                    mark: mark.to_string(),
                    at: Some(kentos_commands::Vec2 { x, y: 0.0 }),
                },
                expected_revision: None,
            },
        );
        assert!(
            matches!(derived, kentos_commands::CommandResult::Completed { .. }),
            "{derived:?}"
        );
    }
    doc.to_snapshot_v2()
}

/// The section building with a hip roof over its 1. kat at 33 % (its eaves 50 cm out of the walls) in five layers top
/// down — kiremit 3 cm, lata 3 cm, çam kaplama tahtası 2.5 cm, ısı yalıtımı 5 cm, çam mertek 12.5 cm (docs/adr/8071 §8)
/// — and section B derived 20 m east.
fn with_a_layered_roof() -> kentos_commands::DocumentSnapshotV2 {
    use kentos_native_application::{ExecutionContext, registry, roofs, sections_edit};
    let mut doc = kentos_domain::Document::from_snapshot_v2(building()).expect("opens");
    let eaves = roofs::eaves_from_walls(
        &doc,
        kentos_commands::Vec2 { x: 6.0, y: 4.5 },
        Some("k1"),
        0.5,
    )
    .expect("the walls enclose the point");
    let slopes = vec![33.0; eaves.len()];
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.roofs.create",
        kentos_commands::CallOp::Execute,
        serde_json::json!({"layerId": "0", "roofs": [{"pts": eaves, "slopes": slopes, "overhang": 0.5,
            "arch": {"level": "k1"}, "layers": [
                {"kind": "covering", "thickness": 0.03, "material": "Kiremit"},
                {"kind": "battens", "thickness": 0.03},
                {"kind": "boarding", "thickness": 0.025, "material": "Çam"},
                {"kind": "insulation", "thickness": 0.05},
                {"kind": "rafters", "thickness": 0.125, "material": "Çam"}
            ]}]}),
    )
    .expect("runs");
    assert_eq!(answer["status"], "completed", "{answer}");
    let section = doc
        .entities_with_uids()
        .find_map(|(u, e)| match e {
            Entity::ViewMark(v)
                if v.mark.form == kentos_commands::ViewMarkForm::Section && v.mark.mark == "B" =>
            {
                Some(u)
            }
            _ => None,
        })
        .expect("section B");
    let derived = sections_edit::execute(
        &mut ExecutionContext::new(&mut doc),
        kentos_commands::BuildingSectionsEdit {
            operation: kentos_commands::BuildingSectionsOperation::Derive {
                mark: section.to_string(),
                at: Some(kentos_commands::Vec2 { x: 20.0, y: 0.0 }),
            },
            expected_revision: None,
        },
    );
    assert!(
        matches!(derived, kentos_commands::CommandResult::Completed { .. }),
        "{derived:?}"
    );
    doc.to_snapshot_v2()
}

/// The section building with an L roof over its 1. kat (docs/adr/8071 §10): 33 % on every edge, its eaves 50 cm out of
/// the walls on the south and west and turning in at (6.0, 4.0).
fn with_an_l_roof() -> kentos_commands::DocumentSnapshotV2 {
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = kentos_domain::Document::from_snapshot_v2(building()).expect("opens");
    let l = [
        (-0.625, -0.625),
        (12.625, -0.625),
        (12.625, 4.0),
        (6.0, 4.0),
        (6.0, 9.625),
        (-0.625, 9.625),
    ];
    let pts: Vec<serde_json::Value> = l
        .iter()
        .map(|(x, y)| serde_json::json!({"x": x, "y": y}))
        .collect();
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.roofs.create",
        kentos_commands::CallOp::Execute,
        serde_json::json!({"layerId": "0", "roofs": [{"pts": pts, "slopes": vec![33.0; 6], "arch": {"level": "k1"}}]}),
    )
    .expect("runs");
    assert_eq!(answer["status"], "completed", "{answer}");
    doc.to_snapshot_v2()
}
