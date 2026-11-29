//! Kübaj (volume_window.rs, plan/road.md Y8): the window computes the volume as it is typed, writes through
//! `road.volumes.edit` (one undo step) and writes the sheet as a file; and its pictures.

use crate::app::{App, Message};
use crate::road;
use crate::road::RoadState;
use crate::road_ext::*;
use crate::volume_window::Event as W;

// The tests by topic (plan/bakim.md BK-40).
#[path = "volume_window_tests/screens.rs"]
mod screens;
#[path = "volume_window_tests/window.rs"]
mod window;

/// A road project with `road.volumes.query`'s drawing: two corridors and two earthwork volumes.
fn app() -> App {
    let (mut app, _) = App::boot(None);
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/commands/v1/road.volumes.query.json"
    ))
    .expect("cases");
    let snapshot: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_value(cases["setup"].clone()).expect("the drawing reads");
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

fn send(app: &mut App, e: W) {
    let _ = app.update(Message::from(road::Event::Volumes(e)));
}

fn model(app: &mut App) -> &mut kentos_domain::Document {
    &mut app.document.as_mut().expect("a drawing").model
}

/// The main corridor sampled more densely: the approved volume's sources change.
fn densify(app: &mut App) {
    let input = kentos_commands::CorridorsEdit {
        operation: kentos_commands::RoadEditOperation::Set,
        corridor: Some("c-1".into()),
        name: None,
        alignment: None,
        profile: None,
        surface: None,
        superelevation: None,
        left: None,
        right: None,
        tangent: Some(20.0),
        curve: None,
        sag: None,
        vertical_sag: None,
        refine: None,
        profile_points: None,
        critical: None,
        stations: None,
        regions: None,
        expected_revision: None,
    };
    let mut cx = kentos_native_application::ExecutionContext::new(model(app));
    assert!(matches!(
        kentos_native_application::road_corridors_edit::execute(&mut cx, input),
        kentos_commands::CommandResult::Completed { .. }
    ));
}

/// The corridors' templates given a pavement through `road.templates.edit` (docs/adr/0975 §2).
fn paved(app: &mut App) {
    use kentos_commands::{
        PavementDef, PavementEdge, PavementLayerDef, RoadEditOperation, TemplatesEdit,
    };
    let layer = |name: &str, thickness: f64| PavementLayerDef {
        name: name.into(),
        thickness,
        material: None,
    };
    for (id, pavement) in [
        (
            "tk-1",
            PavementDef {
                layers: vec![
                    layer("Aşınma", 0.05),
                    layer("Binder", 0.08),
                    layer("Plentmiks temel", 0.2),
                    layer("Alttemel", 0.25),
                ],
                edge: PavementEdge::Slope { h: 1.5 },
            },
        ),
        (
            "tk-2",
            PavementDef {
                layers: vec![layer("Beton", 0.25), layer("Alttemel", 0.3)],
                edge: PavementEdge::Vertical,
            },
        ),
    ] {
        let edit = TemplatesEdit {
            operation: RoadEditOperation::Set,
            template: Some(id.into()),
            name: None,
            left: None,
            right: None,
            mirror: false,
            pavement: Some(pavement),
            remove_pavement: false,
            expected_revision: None,
        };
        let r = kentos_native_application::road_templates_edit::execute(
            &mut kentos_native_application::ExecutionContext::new(model(app)),
            edit,
        );
        assert!(
            matches!(r, kentos_commands::CommandResult::Completed { .. }),
            "{r:?}"
        );
    }
}

/// `road.volumes.progress`'s drawing: the volumes' and three surveys of the site (docs/adr/0942).
fn surveyed() -> App {
    let (mut app, _) = App::boot(None);
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/commands/v1/road.volumes.progress.json"
    ))
    .expect("cases");
    let snapshot: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_value(cases["setup"].clone()).expect("the drawing reads");
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

/// `road.volumes.compare`'s drawing: the volumes' and two alternatives of the main road (docs/adr/0943).
fn alternatives() -> App {
    let (mut app, _) = App::boot(None);
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/commands/v1/road.volumes.compare.json"
    ))
    .expect("cases");
    let snapshot: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_value(cases["setup"].clone()).expect("the drawing reads");
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

/// The states' shared cases' drawing for case `name` (its own setup, else the file's).
fn states_app(name: &str) -> App {
    let (mut app, _) = App::boot(None);
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/commands/v1/road.volumes.states.json"
    ))
    .expect("cases");
    let case = cases["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .find(|c| c["name"] == name)
        .expect("the case")
        .clone();
    let setup = case
        .get("setup")
        .cloned()
        .unwrap_or_else(|| cases["setup"].clone());
    let snapshot: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_value(setup).expect("the drawing reads");
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

/// `road.volumes.progress`'s drawing as a case of it sets it (docs/adr/1029: the September survey a cloud's ground).
fn surveyed_as(case: &str) -> (App, serde_json::Value) {
    let (mut app, _) = App::boot(None);
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/commands/v1/road.volumes.progress.json"
    ))
    .expect("cases");
    let case = cases["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == case)
        .expect("the case")
        .clone();
    let snapshot: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_value(case["setup"].clone()).expect("the drawing reads");
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    (app, case)
}
