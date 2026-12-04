//! A plane's Z and a curve's points' Zs through the commands that edit them (docs/adr/9407 decision 18): an edit that
//! moves the object's own points in place keeps them (a grip, a transform), Eğriyi düzenle keeps a NURBS curve's
//! control points' Zs while it moves one of them and its fit points' while it draws it again through them (decision
//! 25), an edit that cannot say which Z is whose writes the object in plan and says so (`elevation_lost`), and fit
//! points' Zs without fit points are refused. TM coordinates, Z 1043.25.

use kentos_commands::{CallOp, DocumentSnapshotV1, Entity};
use kentos_domain::{Document, Slot};
use kentos_native_application::{ExecutionContext, registry};
use serde_json::{Value, json};

const Z: f64 = 1043.25;
const X: f64 = 486_512.0;
const Y: f64 = 4_412_334.0;

fn at(dx: f64, dy: f64) -> Value {
    json!({"x": X + dx, "y": Y + dy})
}

fn at_z(dx: f64, dy: f64, z: f64) -> Value {
    json!({"x": X + dx, "y": Y + dy, "z": z})
}

/// A CAD drawing: a circle, a text and a spline in a plane or with Zs, and a NURBS curve through fit points.
fn drawing() -> Document {
    let entities = vec![
        json!({"kind":"circle","id":1,"layerId":"cizim","attrs":{},"c":at(0.0, 0.0),"r":2.5,"z":Z}),
        json!({"kind":"text","id":2,"layerId":"cizim","attrs":{},"p":at(10.0, 0.0),"text":"Kot","height":2,
            "rotation":0,"z":Z}),
        json!({"kind":"spline","id":3,"layerId":"cizim","attrs":{},"closed":false,
            "pts":[at_z(0.0, 20.0, Z), at_z(5.0, 25.0, Z + 0.5), at_z(10.0, 20.0, Z + 1.0)]}),
        json!({"kind":"nurbs","id":4,"layerId":"cizim","attrs":{},"degree":2,"closed":false,"periodic":false,
            "ctrl":[at_z(20.0, 20.0, Z), at_z(25.0, 25.0, Z + 1.0), at_z(30.0, 20.0, Z + 2.0)],
            "knots":[0, 0, 0, 1, 1, 1]}),
        json!({"kind":"nurbs","id":5,"layerId":"cizim","attrs":{},"degree":3,"closed":false,"periodic":false,
            "ctrl":[at_z(40.0, 20.0, Z), at_z(42.0, 24.0, Z), at_z(46.0, 24.0, Z), at_z(50.0, 20.0, Z)],
            "knots":[0, 0, 0, 0, 1, 1, 1, 1],
            "fit":[at_z(40.0, 20.0, Z), at_z(45.0, 23.0, Z + 0.5), at_z(50.0, 20.0, Z + 1.0)]}),
    ];
    let s = json!({"format":"kentos.document","version":1,"name":"Düzlem",
        "settings":{"srid":5254,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"deg","plotScale":1000},
        "origin":{"x":0,"y":0},
        "layers":[{"id":"cizim","name":"cizim","type":"layer","visible":true,"locked":false,"expanded":true,
            "style":{"color":"fg","lineType":"continuous","lineWeight":0.18},"children":[]}],
        "activeLayer":"cizim","entities":entities,"styles":{"items":[],"categories":[]}});
    Document::from_snapshot(DocumentSnapshotV1::from_json(&s.to_string()).expect("reads"))
        .expect("opens")
}

fn run(doc: &mut Document, command: &str, input: Value) -> Value {
    registry::run(
        &mut ExecutionContext::new(doc),
        command,
        CallOp::Execute,
        input,
    )
    .unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

fn completed(answer: &Value) -> Vec<String> {
    assert_eq!(answer["status"], "completed", "{answer}");
    answer["warnings"]
        .as_array()
        .map(|w| {
            w.iter()
                .filter_map(|x| x["code"].as_str())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn uid(doc: &Document, id: u32) -> String {
    doc.uid(Slot(id)).expect("an id").to_string()
}

/// A list of points' Zs, as the contract holds it.
type Zs = Option<Vec<Option<f64>>>;

/// A spline's points' Zs, or a NURBS curve's control points' and fit points'.
fn zs_of(doc: &Document, id: u32) -> (Zs, Zs) {
    match doc.get(Slot(id)) {
        Some(Entity::Spline(s)) => (s.zs.clone(), None),
        Some(Entity::Nurbs(n)) => (n.zs.clone(), n.fit_zs.clone()),
        other => panic!("a curve, not {other:?}"),
    }
}

#[test]
fn a_grip_keeps_a_planes_z_and_a_curves_zs() {
    let mut doc = drawing();
    let (circle, spline) = (uid(&doc, 1), uid(&doc, 3));
    // The geometry in plan: a grip moves the object's own points, so each keeps its Z (decision 11).
    let answer = run(
        &mut doc,
        "cad.entities.edit",
        json!({"operation": "grip", "changes": [
            {"kind": "update", "uid": circle, "geometry": {"kind": "circle", "c": at(1.0, 0.0), "r": 2.5}},
            {"kind": "update", "uid": spline, "geometry": {"kind": "spline", "closed": false,
                "pts": [at(0.0, 20.0), at(5.0, 27.0), at(10.0, 20.0)]}},
        ]}),
    );
    assert_eq!(completed(&answer), Vec::<String>::new());
    assert_eq!(doc.get(Slot(1)).and_then(Entity::plane_z), Some(Z));
    assert_eq!(
        zs_of(&doc, 3).0,
        Some(vec![Some(Z), Some(Z + 0.5), Some(Z + 1.0)])
    );
}

#[test]
fn a_z_written_with_the_geometry_is_written_as_it_is() {
    let mut doc = drawing();
    let circle = uid(&doc, 1);
    let answer = run(
        &mut doc,
        "cad.entities.edit",
        json!({"operation": "properties", "changes": [
            {"kind": "update", "uid": circle,
             "geometry": {"kind": "circle", "c": at(0.0, 0.0), "r": 2.5, "z": 1000.5}},
        ]}),
    );
    assert_eq!(completed(&answer), Vec::<String>::new());
    assert_eq!(doc.get(Slot(1)).and_then(Entity::plane_z), Some(1000.5));
}

#[test]
fn an_edit_that_cannot_keep_them_writes_in_plan_and_says_so() {
    let mut doc = drawing();
    let spline = uid(&doc, 3);
    // A point more: the grip cannot say which Z is whose (decision 18).
    let answer = run(
        &mut doc,
        "cad.entities.edit",
        json!({"operation": "grip", "changes": [
            {"kind": "update", "uid": spline, "geometry": {"kind": "spline", "closed": false,
                "pts": [at(0.0, 20.0), at(3.0, 24.0), at(5.0, 25.0), at(10.0, 20.0)]}},
        ]}),
    );
    assert_eq!(completed(&answer), vec!["elevation_lost".to_owned()]);
    assert_eq!(zs_of(&doc, 3).0, None);
}

#[test]
fn a_transform_keeps_a_planes_z_and_a_curves_zs() {
    let mut doc = drawing();
    let ids: Vec<String> = (1..=5).map(|i| uid(&doc, i)).collect();
    let before: Vec<_> = [3, 4, 5].map(|i| zs_of(&doc, i)).to_vec();
    let answer = run(
        &mut doc,
        "cad.entities.transform",
        json!({"uids": ids, "transform": {"kind": "move", "dx": 100.0, "dy": -50.0}}),
    );
    assert_eq!(completed(&answer), Vec::<String>::new());
    for id in [1, 2] {
        assert_eq!(doc.get(Slot(id)).and_then(Entity::plane_z), Some(Z), "{id}");
    }
    let after: Vec<_> = [3, 4, 5].map(|i| zs_of(&doc, i)).to_vec();
    assert_eq!(after, before);
}

#[test]
fn moving_a_control_point_or_a_fit_point_keeps_the_zs() {
    let mut doc = drawing();
    let (by_control, by_fit) = (uid(&doc, 4), uid(&doc, 5));
    let answer = run(
        &mut doc,
        "cad.curves.edit",
        json!({"uid": by_control, "edit": {"kind": "moveControl", "index": 1, "at": at(25.0, 27.0)}}),
    );
    assert_eq!(completed(&answer), Vec::<String>::new());
    assert_eq!(
        zs_of(&doc, 4).0,
        Some(vec![Some(Z), Some(Z + 1.0), Some(Z + 2.0)])
    );
    // A fit point moved: the curve drawn again through the fit points, each at its Z, the moved one at its own
    // (decision 25). The ends are the end fit points.
    let answer = run(
        &mut doc,
        "cad.curves.edit",
        json!({"uid": by_fit, "edit": {"kind": "moveFit", "index": 1, "at": at(45.0, 25.0)}}),
    );
    assert_eq!(completed(&answer), Vec::<String>::new());
    let (ctrl, fit) = zs_of(&doc, 5);
    assert_eq!(fit, Some(vec![Some(Z), Some(Z + 0.5), Some(Z + 1.0)]));
    let ctrl = ctrl.expect("the control points' Zs");
    assert_eq!((ctrl[0], ctrl[ctrl.len() - 1]), (Some(Z), Some(Z + 1.0)));
}

#[test]
fn fit_points_zs_without_fit_points_are_refused() {
    let mut doc = drawing();
    let curve = uid(&doc, 4);
    let before = doc.revision();
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.entities.edit",
        CallOp::Execute,
        json!({"operation": "properties", "changes": [
            {"kind": "update", "uid": curve, "geometry": {"kind": "nurbs", "degree": 2,
                "ctrl": [at(20.0, 20.0), at(25.0, 25.0), at(30.0, 20.0)], "knots": [0, 0, 0, 1, 1, 1],
                "fitZs": [Z, Z]}},
        ]}),
    );
    let text = match answer {
        Ok(v) => v.to_string(),
        Err(e) => format!("{e:?}"),
    };
    assert!(text.contains(kentos_commands::FIT_ZS_ALONE), "{text}");
    assert_eq!(doc.revision(), before);
}
