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

/// The second coordinate system (docs/adr/0167 §1): written only when there
/// is one, read back as written; a local project and the project's own
/// system have none.
#[test]
fn a_second_system_is_another_system() {
    use kentos_contracts::ProjectSettings;
    let read = |json: &str| -> ProjectSettings { serde_json::from_str(json).expect("settings") };
    let base = r#""lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000"#;
    let tm30 = read(&format!(r#"{{"srid":5254,{base},"secondSrid":2320}}"#));
    assert_eq!((tm30.second_srid, tm30.second()), (Some(2320), Some(2320)));
    assert!(
        serde_json::to_string(&tm30)
            .expect("json")
            .contains(r#""secondSrid":2320"#)
    );
    let none = read(&format!(r#"{{"srid":5254,{base}}}"#));
    assert_eq!((none.second_srid, none.second()), (None, None));
    assert!(
        !serde_json::to_string(&none)
            .expect("json")
            .contains("secondSrid")
    );
    let own = ProjectSettings {
        second_srid: Some(5254),
        ..tm30.clone()
    };
    assert_eq!(own.second(), None);
    let local = ProjectSettings { srid: 0, ..tm30 };
    assert_eq!(local.second(), None);
}

/// A project's own definitions and datum choices (docs/adr/0168): read from
/// and written as JSON; kept only where they may be (`sanitized`), each by
/// its rules, a pair of datums chosen for at most once.
#[test]
fn a_projects_own_systems_keep_their_rules() {
    use kentos_contracts::ProjectSettings;
    let read = |json: &str| -> ProjectSettings { serde_json::from_str(json).expect("settings") };
    let base = r#""lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000"#;
    let site = r#"{"name":"Şantiye","system":{"kind":"local","base":{"srid":5255},"plane":{"kind":"similarity","east":1.0,"north":2.0,"rotation":12.5,"scale":1.0}}}"#;
    let choice = r#"{"from":"ED50","to":"TUREF","name":"Bölge 7","helmert":{"translation":[1.0,2.0,3.0],"rotation":[0.0,0.0,0.5],"scale":1.0,"convention":"coordinateFrame"}}"#;
    let own = read(&format!(
        r#"{{"srid":0,{base},"customCrs":{site},"secondSrid":5255,"datumTransforms":[{choice}]}}"#
    ));
    assert!(own.has_system());
    assert_eq!(own.second(), Some(5255));
    assert_eq!(own.clone().sanitized(), own);
    let json = serde_json::to_string(&own).expect("json");
    assert!(json.contains(r#""customCrs":{"name":"Şantiye""#), "{json}");
    assert_eq!(read(&json), own);
    // A definition with an EPSG code goes; so does a second definition beside a second EPSG code.
    let coded = ProjectSettings {
        srid: 5254,
        ..own.clone()
    }
    .sanitized();
    assert_eq!(coded.custom_crs, None);
    let both = ProjectSettings {
        second_custom_crs: own.custom_crs.clone(),
        ..own.clone()
    }
    .sanitized();
    assert_eq!(
        (both.second_srid, both.second_custom_crs),
        (Some(5255), None)
    );
    // A plane that folds, or a pair chosen twice, is not kept.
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
    let reversed = choice.replace(
        r#""from":"ED50","to":"TUREF""#,
        r#""from":"TUREF","to":"ED50""#,
    );
    let twice = read(&format!(
        r#"{{"srid":5254,{base},"datumTransforms":[{choice},{reversed}]}}"#
    ));
    assert!(kentos_contracts::crs::choices_problem(&twice.datum_transforms).is_some());
    assert!(twice.sanitized().datum_transforms.is_empty());
}

#[test]
fn a_ground_height_and_the_reduction_to_the_grid_keep_their_rules() {
    use kentos_contracts::{GROUND_HEIGHTS, ProjectSettings, SurveySettings};
    // docs/adr/0171 §2, §4: a mean ellipsoidal height within [−500, 9000] m;
    // the reduction to the grid only with one.
    assert_eq!(GROUND_HEIGHTS, (-500.0, 9000.0));
    let with = |h: Option<f64>, r: Option<bool>| SurveySettings {
        ground_height: h,
        reduce_to_grid: r,
        ..SurveySettings::default()
    };
    assert_eq!(with(Some(850.0), None).problem(), None);
    assert_eq!(with(Some(-500.0), Some(true)).problem(), None);
    assert_eq!(
        with(Some(9000.5), None).problem().as_deref(),
        Some("ortalama elipsoit yüksekliği 9000.5 m; −500 ile 9000 arasında olmalı")
    );
    assert_eq!(
        with(None, Some(true)).problem().as_deref(),
        Some("uzunlukları projeksiyona indirmek ortalama elipsoit yüksekliği ister")
    );
    assert_eq!(with(None, Some(false)).problem(), None);
    assert!(with(Some(1.0), None).has_ground());
    assert!(with(None, Some(false)).has_ground());
    assert!(!SurveySettings::default().has_ground());
    // As a project keeps them: a height that holds, the reduction only when
    // asked for and with one; nothing left, none.
    assert_eq!(with(Some(f64::NAN), Some(true)).sanitized(), None);
    assert_eq!(with(None, Some(true)).sanitized(), None);
    assert_eq!(
        with(Some(120.0), Some(false)).sanitized(),
        Some(with(Some(120.0), None))
    );
    assert_eq!(
        with(Some(120.0), Some(true)).sanitized(),
        Some(with(Some(120.0), Some(true)))
    );
    let mut settings: ProjectSettings = serde_json::from_str(
        r#"{"srid":5254,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000}"#,
    )
    .expect("settings");
    assert_eq!(settings.ground_height(), None);
    assert!(!settings.reduces_to_grid());
    settings.survey = Some(with(Some(850.0), Some(true)));
    assert_eq!(settings.ground_height(), Some(850.0));
    assert!(settings.reduces_to_grid());
    // In JSON: `groundHeight` and `reduceToGrid` in the survey settings.
    let json = serde_json::to_string(&settings).expect("json");
    assert!(
        json.contains(r#""survey":{"groundHeight":850.0,"reduceToGrid":true}"#),
        "{json}"
    );
    settings.survey = Some(with(Some(850.0), None));
    assert!(!settings.reduces_to_grid());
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
fn a_networks_a_priori_sigmas_keep_their_rules_and_defaults() {
    use kentos_contracts::{ProjectSettings, SIGMA_DEFAULTS, SurveySettings};
    // docs/adr/0203 §1: the defaults are the independent reference's.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../fixtures/network-adjust/v1/cases.json"
    );
    let file: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("JSON");
    let d = &file["defaults"];
    for (key, ours) in [
        ("direction", SIGMA_DEFAULTS.direction),
        ("distance", SIGMA_DEFAULTS.distance),
        ("ppm", SIGMA_DEFAULTS.ppm),
        ("centering", SIGMA_DEFAULTS.centering),
        ("zenith", SIGMA_DEFAULTS.zenith),
        ("levelling", SIGMA_DEFAULTS.levelling),
    ] {
        assert_eq!(d[key].as_f64(), Some(ours), "{key}");
    }
    let some = SurveySettings {
        sigma_direction: Some(1e-5),
        sigma_ppm: Some(0.0),
        ..SurveySettings::default()
    };
    assert!(some.has_sigmas() && some.problem().is_none());
    let s = some.sigmas();
    assert_eq!((s.direction, s.ppm, s.distance), (1e-5, 0.0, 0.002));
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
    let plain: ProjectSettings = serde_json::from_str(
        r#"{"srid":5254,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000}"#,
    )
    .expect("settings");
    assert_eq!(plain.sigmas(), SIGMA_DEFAULTS);
}
