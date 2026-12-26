//! The drawing snapshot of `fixtures/document/v1/sample.json` (a recorded v1 drawing) reads into the Rust contracts and
//! writes back to the same JSON, every float64 kept, but its point's elevation, written in its place now (docs/adr/9407
//! §5); unknown formats and versions are refused.

use kentos_contracts::{DocumentSnapshotV1, Entity};
use serde_json::Value;

const FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../fixtures/document/v1/sample.json"
);

#[test]
fn the_typescript_snapshot_round_trips_through_the_contracts() {
    let text = std::fs::read_to_string(FILE).expect("fixture");
    let snap = DocumentSnapshotV1::from_json(&text).expect("readable snapshot");
    assert_eq!(snap.entities.len(), 13);
    // Every kind the app has is present and typed.
    let kinds: Vec<&str> = snap
        .entities
        .iter()
        .map(|e| match e {
            Entity::Point(_) => "point",
            Entity::Line(_) => "line",
            Entity::Polyline(_) => "polyline",
            Entity::Polygon(_) => "polygon",
            Entity::Circle(_) => "circle",
            Entity::Arc(_) => "arc",
            Entity::Ellipse(_) => "ellipse",
            Entity::Spline(_) => "spline",
            Entity::Xline(_) => "xline",
            Entity::Ray(_) => "ray",
            Entity::Text(_) => "text",
            Entity::Dimension(_) => "dimension",
            Entity::Hatch(_) => "hatch",
            Entity::Insert(_) => "insert",
            Entity::Leader(_) => "leader",
            Entity::Table(_) => "table",
            Entity::Image(_) => "image",
            Entity::Raster(_) => "raster",
            Entity::PointCloud(_) => "pointcloud",
            Entity::Nurbs(_) => "nurbs",
            Entity::Record(_) => "record",
            Entity::Wall(_) => "wall",
            Entity::Opening(_) => "opening",
            Entity::Space(_) => "space",
            Entity::Slab(_) => "slab",
            Entity::Mass(_) => "mass",
            Entity::Grid(_) => "grid",
            Entity::Column(_) => "column",
            Entity::Stair(_) => "stair",
            Entity::Ramp(_) => "ramp",
            Entity::Beam(_) => "beam",
            Entity::Roof(_) => "roof",
            Entity::Railing(_) => "railing",
            Entity::Tag(_) => "tag",
            Entity::ViewMark(_) => "viewmark",
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "point",
            "line",
            "polyline",
            "polygon",
            "circle",
            "arc",
            "ellipse",
            "spline",
            "xline",
            "ray",
            "text",
            "dimension",
            "hatch"
        ]
    );
    // Written back, the JSON is the same value: every float64 exact, optional fields kept or left out
    // as they were, the point's elevation in its place. JSON writes 0 and 0.0 alike, so numbers are
    // compared as float64.
    let mut original: Value = serde_json::from_str(&text).unwrap();
    let point = &mut original["entities"][0];
    let z = point
        .as_object_mut()
        .and_then(|p| p.remove("z"))
        .expect("the point's elevation beside its place");
    point["p"]["z"] = z;
    let again = serde_json::to_value(&snap).unwrap();
    assert_eq!(as_f64(again), as_f64(original));
}

fn as_f64(v: Value) -> Value {
    match v {
        Value::Number(n) => Value::from(n.as_f64().expect("finite number")),
        Value::Array(a) => Value::Array(a.into_iter().map(as_f64).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, as_f64(v))).collect()),
        other => other,
    }
}

#[test]
fn other_formats_and_versions_are_refused() {
    let text = std::fs::read_to_string(FILE).expect("fixture");
    let mut v: Value = serde_json::from_str(&text).unwrap();
    v["version"] = Value::from(2);
    let err = DocumentSnapshotV1::from_json(&v.to_string()).unwrap_err();
    assert!(err.contains("sürümü 2"), "{err}");
    v["version"] = Value::from(1);
    v["format"] = Value::from("kentos-style");
    assert!(
        DocumentSnapshotV1::from_json(&v.to_string())
            .unwrap_err()
            .contains("KentOS çizim dosyası değil")
    );
    assert!(
        DocumentSnapshotV1::from_json("{")
            .unwrap_err()
            .contains("JSON değil")
    );
}

/// A local project's drawing unit (docs/adr/0165 §2): written only when it
/// is not metres, read back as written; only a project without a coordinate
/// system (SRID 0) is in it.
#[test]
fn a_drawing_unit_is_a_local_projects() {
    use kentos_contracts::{DrawingUnit, ProjectSettings};
    let read = |json: &str| -> ProjectSettings { serde_json::from_str(json).expect("settings") };
    let base =
        r#""lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":100"#;
    let local = read(&format!(r#"{{"srid":0,{base},"drawingUnit":"mm"}}"#));
    assert_eq!(
        (local.drawing_unit, local.unit()),
        (Some(DrawingUnit::Mm), DrawingUnit::Mm)
    );
    assert!(
        serde_json::to_string(&local)
            .expect("json")
            .contains(r#""drawingUnit":"mm""#)
    );
    let metres = read(&format!(r#"{{"srid":0,{base}}}"#));
    assert_eq!((metres.drawing_unit, metres.unit()), (None, DrawingUnit::M));
    assert!(
        !serde_json::to_string(&metres)
            .expect("json")
            .contains("drawingUnit")
    );
    let placed = ProjectSettings {
        srid: 5254,
        ..local
    };
    assert_eq!(placed.unit(), DrawingUnit::M);
    assert!(
        serde_json::from_str::<ProjectSettings>(&format!(
            r#"{{"srid":0,{base},"drawingUnit":"inch"}}"#
        ))
        .is_err()
    );
    assert_eq!(
        (DrawingUnit::Mm.per_metre(), DrawingUnit::Cm.mark()),
        (1000.0, "cm")
    );
}

/// A project's own definition (docs/adr/0168): read from and written as JSON; kept only where it may be
/// (`sanitized`), by its rules.
#[test]
fn a_project_s_own_system_keeps_its_rules() {
    use kentos_contracts::ProjectSettings;
    let read = |json: &str| -> ProjectSettings { serde_json::from_str(json).expect("settings") };
    let base = r#""lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000"#;
    let site = r#"{"name":"Şantiye","system":{"kind":"local","base":{"srid":5255},"plane":{"kind":"similarity","east":1.0,"north":2.0,"rotation":12.5,"scale":1.0}}}"#;
    let own = read(&format!(r#"{{"srid":0,{base},"customCrs":{site}}}"#));
    assert!(own.has_system());
    assert_eq!(own.clone().sanitized(), own);
    let json = serde_json::to_string(&own).expect("json");
    assert!(json.contains(r#""customCrs":{"name":"Şantiye""#), "{json}");
    assert_eq!(read(&json), own);
    // A definition with an EPSG code goes.
    let coded = ProjectSettings {
        srid: 5254,
        ..own.clone()
    }
    .sanitized();
    assert_eq!(coded.custom_crs, None);
    // A plane that folds is not kept.
    let folding = site
        .replace(
            r#"{"kind":"similarity","east":1.0,"north":2.0,"rotation":12.5,"scale":1.0}"#,
            r#"{"kind":"affine","a":1.0,"b":2.0,"c":0.0,"d":2.0,"e":4.0,"f":0.0}"#,
        )
        .replace("Şantiye", "Katlanan");
    let folded = read(&format!(r#"{{"srid":0,{base},"customCrs":{folding}}}"#));
    assert!(
        folded
            .custom_crs
            .as_ref()
            .and_then(|d| d.problem())
            .is_some()
    );
    assert_eq!(folded.sanitized().custom_crs, None);
}

#[test]
fn layer_states_are_kept_as_a_project_keeps_them() {
    use kentos_contracts::{LayerState, ProjectSettings, layer_states_problem};

    let mut settings: ProjectSettings = serde_json::from_str(
        r##"{"srid":5254,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000,
            "layerStates":[
              {"id":"a","name":"Kadastro","nodes":[{"node":"parsel","visible":true},{"node":"parsel","visible":false},{"node":"","visible":true}]},
              {"id":"a","name":"İkinci","nodes":[]},
              {"id":"b","name":" Kadastro ","nodes":[]},
              {"id":"c","name":"  ","nodes":[]},
              {"id":"d","name":"Baskı","nodes":[{"node":"bina","visible":true,"locked":true,
                "style":{"color":"#E5484D","lineType":"dashed","lineWeight":0.5}}]}
            ]}"##,
    )
    .expect("settings");
    assert!(layer_states_problem(&settings.layer_states).is_some());
    settings = settings.sanitized();
    // Of those with the same id or name the first, none with an empty one; in
    // each, of the same node the first, none with an empty id.
    let names: Vec<&str> = settings
        .layer_states
        .iter()
        .map(|s: &LayerState| s.name.as_str())
        .collect();
    assert_eq!(names, ["Kadastro", "Baskı"]);
    assert_eq!(settings.layer_states[0].nodes.len(), 1);
    assert!(settings.layer_states[0].nodes[0].visible);
    assert_eq!(layer_states_problem(&settings.layer_states), None);
    // In JSON: absent when there is none, the lock and style only where kept.
    let json = serde_json::to_string(&settings).expect("json");
    assert!(
        json.contains(r#""layerStates":[{"id":"a","name":"Kadastro","nodes":[{"node":"parsel","visible":true}]}"#),
        "{json}"
    );
    settings.layer_states.clear();
    let json = serde_json::to_string(&settings).expect("json");
    assert!(!json.contains("layerStates"), "{json}");
}

#[test]
fn a_networks_a_priori_sigmas_keep_their_rules() {
    use kentos_contracts::SurveySettings;
    let some = SurveySettings {
        sigma_direction: Some(1e-5),
        sigma_ppm: Some(0.0),
        ..SurveySettings::default()
    };
    assert!(some.has_sigmas() && some.problem().is_none());
    let zero = SurveySettings {
        sigma_levelling: Some(0.0),
        ..SurveySettings::default()
    };
    assert_eq!(
        zero.problem().as_deref(),
        Some("nivelmanın önsel doğruluğu 0; sıfırdan büyük olmalı")
    );
    let negative = SurveySettings {
        sigma_centering: Some(-0.001),
        ..SurveySettings::default()
    };
    assert_eq!(
        negative.problem().as_deref(),
        Some("merkezleme doğruluğu -0.001; sıfırdan küçük olamaz")
    );
    // As a project keeps them: the ones that hold; nothing left, none.
    assert_eq!(zero.sanitized(), None);
    assert_eq!(some.clone().sanitized(), Some(some));
}
