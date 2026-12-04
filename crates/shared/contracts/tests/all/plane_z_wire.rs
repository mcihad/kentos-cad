//! A plane's Z and a curve's points' Zs on the contract's wire (docs/adr/9407 decision 18, plan/geometri.md GM-27):
//! circles, arcs, ellipses, texts, hatches, inserts, leaders, tables and pictures carry their plane's `z`; a spline's
//! points and a NURBS curve's control and fit points are lists of `{x, y, z?}` (decision 16). The old `zs` and `fitZs`
//! beside the places are read and turned, and written beside only where a text must stay as it was (`zs_beside`).
//! The objects are the `.kcad` example's (`fixtures/kcad/v2/xyz.json`), in TM coordinates.

use kentos_contracts::{Entity, EntityGeometry, FIT_ZS_ALONE, zs_beside};
use serde_json::{Map, Value, json};

/// The nine kinds that lie in a plane.
const PLANES: [&str; 9] = [
    "circle", "arc", "ellipse", "text", "hatch", "insert", "leader", "table", "image",
];

const MIXED: &str = "bazı noktalarında z var";
const TWICE: &str = "kotu iki kez verildi";

fn entity(v: Value) -> Result<Entity, String> {
    serde_json::from_value(v).map_err(|e| e.to_string())
}

fn geometry(v: Value) -> Result<EntityGeometry, String> {
    serde_json::from_value(v).map_err(|e| e.to_string())
}

/// Read, written and read again: the same object both times; the writing.
fn written(v: Value) -> Value {
    let e = entity(v).expect("read");
    let w = serde_json::to_value(&e).expect("written");
    assert_eq!(entity(w.clone()).expect("read again"), e);
    w
}

fn written_geometry(v: Value) -> Value {
    let g = geometry(v).expect("read");
    let w = serde_json::to_value(&g).expect("written");
    assert_eq!(geometry(w.clone()).expect("read again"), g);
    w
}

fn refused(e: Result<impl std::fmt::Debug, String>, words: &str) {
    let e = e.expect_err("refused");
    assert!(e.contains(words), "{e}");
}

/// The `.kcad` example's drawing objects, their curves' Zs beside their places as the file holds them.
fn example() -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../fixtures/kcad/v2/xyz.json"
    );
    let text = std::fs::read_to_string(path).expect("the example");
    let doc: Value = serde_json::from_str(&text).expect("JSON");
    doc["entities"].as_array().expect("objects").clone()
}

fn of_kind(kind: &str) -> Value {
    example()
        .into_iter()
        .find(|e| e["kind"] == kind)
        .unwrap_or_else(|| panic!("a {kind}"))
}

/// The points of `list` with the Zs beside them: `{x, y, z}`, a missing Z null.
fn in_points(list: &Value, zs: &Value) -> Value {
    let pts = list.as_array().expect("points");
    let zs = zs.as_array().expect("Zs");
    assert_eq!(pts.len(), zs.len());
    Value::Array(
        pts.iter()
            .zip(zs)
            .map(|(p, z)| {
                let mut p: Map<String, Value> = p.as_object().expect("a point").clone();
                p.insert("z".into(), z.clone());
                Value::Object(p)
            })
            .collect(),
    )
}

#[test]
fn every_plane_kind_reads_and_writes_its_z() {
    let mut seen = Vec::new();
    for v in example() {
        let kind = v["kind"].as_str().expect("a kind").to_owned();
        if !PLANES.contains(&kind.as_str()) {
            continue;
        }
        let e = entity(v.clone()).expect("read");
        assert_eq!(e.plane_z(), v["z"].as_f64(), "{kind}");
        let w = written(v.clone());
        assert_eq!(w.get("z"), v.get("z"), "{kind}");
        if v.get("z").is_some() {
            seen.push(kind);
        }
    }
    seen.sort();
    let mut all = PLANES.map(str::to_owned).to_vec();
    all.sort();
    assert_eq!(seen, all, "every plane kind with a Z");
    // −0 stays −0; an object without one writes none.
    let ellipse = written(of_kind("ellipse"));
    assert!(
        ellipse["z"]
            .as_f64()
            .is_some_and(|z| z == 0.0 && z.is_sign_negative())
    );
    let flat = example()
        .into_iter()
        .find(|e| e["kind"] == "circle" && e.get("z").is_none())
        .expect("a circle in plan");
    assert!(written(flat).get("z").is_none());
}

#[test]
fn a_curves_zs_are_written_in_its_points() {
    let spline = of_kind("spline");
    let w = written(spline.clone());
    assert_eq!(w["pts"], in_points(&spline["pts"], &spline["zs"]));
    assert!(w.get("zs").is_none());
    // The new form is read as it is.
    assert_eq!(written(w.clone()), w);
    let nurbs = of_kind("nurbs");
    let w = written(nurbs.clone());
    assert_eq!(w["ctrl"], in_points(&nurbs["ctrl"], &nurbs["zs"]));
    assert_eq!(w["fit"], in_points(&nurbs["fit"], &nurbs["fitZs"]));
    assert!(w.get("zs").is_none() && w.get("fitZs").is_none());
    assert_eq!(written(w.clone()), w);
}

#[test]
fn beside_a_curves_zs_are_written_as_before() {
    for kind in ["spline", "nurbs"] {
        let old = of_kind(kind);
        let e = entity(old.clone()).expect("read");
        let again = zs_beside(|| serde_json::to_value(&e)).expect("written");
        assert_eq!(entity(again.clone()).expect("read again"), e, "{kind}");
        assert_eq!(again["zs"], old["zs"], "{kind}");
        if kind == "nurbs" {
            assert_eq!(again["fitZs"], old["fitZs"]);
            assert!(
                again["fit"]
                    .as_array()
                    .expect("fit")
                    .iter()
                    .all(|p| p.get("z").is_none())
            );
        }
    }
}

#[test]
fn a_curves_mixed_list_or_a_z_given_twice_is_refused() {
    let mut spline = of_kind("spline");
    spline.as_object_mut().expect("an object").remove("zs");
    spline["pts"][0]["z"] = json!(1010.0);
    refused(entity(spline), MIXED);
    let nurbs = of_kind("nurbs");
    let mut twice = nurbs.clone();
    twice["ctrl"] = in_points(&nurbs["ctrl"], &nurbs["zs"]);
    refused(entity(twice), TWICE);
    let mut twice = nurbs.clone();
    twice["fit"] = in_points(&nurbs["fit"], &nurbs["fitZs"]);
    refused(entity(twice), TWICE);
}

#[test]
fn fit_zs_without_fit_points_are_refused() {
    let mut alone = of_kind("nurbs");
    alone.as_object_mut().expect("an object").remove("fit");
    refused(entity(alone.clone()), FIT_ZS_ALONE);
    let mut g = alone;
    for k in ["id", "layerId", "attrs"] {
        g.as_object_mut().expect("an object").remove(k);
    }
    refused(geometry(g), FIT_ZS_ALONE);
}

#[test]
fn a_geometry_carries_a_planes_z_and_a_curves_zs() {
    let circle =
        json!({"kind": "circle", "c": {"x": 500000.0, "y": 4400000.0}, "r": 2.5, "z": 1043.25});
    let w = written_geometry(circle.clone());
    assert_eq!(w, circle);
    assert_eq!(geometry(w).expect("read").plane_z(), Some(1043.25));
    let flat = json!({"kind": "circle", "c": {"x": 500000.0, "y": 4400000.0}, "r": 2.5});
    assert_eq!(geometry(flat.clone()).expect("read").plane_z(), None);
    assert_eq!(written_geometry(flat.clone()), flat);
    let spline = json!({"kind": "spline", "closed": false, "pts": [
        {"x": 500000.0, "y": 4400050.0, "z": 1010.0}, {"x": 500005.0, "y": 4400055.0, "z": null},
        {"x": 500010.0, "y": 4400050.0, "z": 1011.5}]});
    assert_eq!(written_geometry(spline.clone()), spline);
    let nurbs = of_kind("nurbs");
    let mut g = written(nurbs);
    for k in ["id", "layerId", "attrs"] {
        g.as_object_mut().expect("an object").remove(k);
    }
    assert_eq!(written_geometry(g.clone()), g);
}

#[test]
fn a_curves_zs_are_one_per_point_and_finite() {
    let Entity::Nurbs(mut n) = entity(of_kind("nurbs")).expect("read") else {
        panic!("a NURBS curve");
    };
    assert_eq!(n.problem(), None);
    let zs = n.zs.clone();
    n.zs.as_mut().expect("Zs").pop();
    assert!(
        n.problem()
            .is_some_and(|p| p.contains("denetim noktası için 2 kot"))
    );
    n.zs = zs;
    n.fit_zs = Some(vec![Some(f64::NAN), None]);
    assert!(n.problem().is_some_and(|p| p.contains("sonlu")));
    n.fit_zs = Some(vec![Some(1.0)]);
    assert!(
        n.problem()
            .is_some_and(|p| p.contains("uydurma noktası için 1 kot"))
    );
    // Fit points' Zs without fit points: said as the wire says it.
    n.fit = None;
    n.fit_zs = Some(vec![Some(1.0), None]);
    assert_eq!(n.problem().as_deref(), Some(FIT_ZS_ALONE));
}
