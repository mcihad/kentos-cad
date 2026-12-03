//! The contract's points with their Zs (docs/adr/9407 §5 and decision 16, plan/geometri.md GM-26): an object's
//! elevations are in its points, `{x, y, z}`, each list of points one (a path's vertices, a hole's, a part's, a line's
//! or a dimension's two points, a point's place with a multi-point's other points). The old fields beside the places
//! (`zs`, `za`, `zb`, a point's `z`) are read and turned, never written.

use kentos_contracts::{DocumentSnapshotV1, Entity, EntityGeometry, canonical_v1, zs_beside};
use serde_json::{Map, Value, json};

/// A drawing object of `kind` with the fields every object has.
fn object(kind: &str, fields: Value) -> Value {
    let mut o = Map::new();
    o.insert("kind".into(), kind.into());
    o.insert("id".into(), 1.into());
    o.insert("layerId".into(), "cizim".into());
    o.insert("attrs".into(), json!({}));
    o.extend(fields.as_object().expect("fields").clone());
    Value::Object(o)
}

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

const MIXED: &str = "bazı noktalarında z var";
const TWICE: &str = "kotu iki kez verildi";

fn refused(e: Result<impl std::fmt::Debug, String>, words: &str) {
    let e = e.expect_err("refused");
    assert!(e.contains(words), "{e}");
}

#[test]
fn the_old_fields_are_read_and_written_in_the_points() {
    let point = object(
        "point",
        json!({"p": {"x": 1.0, "y": 2.0}, "z": 3.5, "parts": [{"p": {"x": 4.0, "y": 5.0}}]}),
    );
    assert_eq!(
        written(point),
        object(
            "point",
            json!({"p": {"x": 1.0, "y": 2.0, "z": 3.5}, "parts": [{"p": {"x": 4.0, "y": 5.0, "z": null}}]})
        )
    );
    let line = object(
        "line",
        json!({"a": {"x": 0.0, "y": 0.0}, "b": {"x": 3.0, "y": 4.0}, "za": 5.0}),
    );
    assert_eq!(
        written(line),
        object(
            "line",
            json!({"a": {"x": 0.0, "y": 0.0, "z": 5.0}, "b": {"x": 3.0, "y": 4.0, "z": null}})
        )
    );
    let path = object(
        "polyline",
        json!({
            "pts": [{"x": 0.0, "y": 0.0}, {"x": 1.0, "y": 0.0}, {"x": 2.0, "y": 0.0}],
            "zs": [100.0, null, 102.5],
            "parts": [{"pts": [{"x": 5.0, "y": 5.0}, {"x": 6.0, "y": 5.0}], "zs": [1.0, 2.0]}]
        }),
    );
    assert_eq!(
        written(path),
        object(
            "polyline",
            json!({
                "pts": [{"x": 0.0, "y": 0.0, "z": 100.0}, {"x": 1.0, "y": 0.0, "z": null},
                        {"x": 2.0, "y": 0.0, "z": 102.5}],
                "parts": [{"pts": [{"x": 5.0, "y": 5.0, "z": 1.0}, {"x": 6.0, "y": 5.0, "z": 2.0}]}]
            })
        )
    );
    // Each ring its own list: the outer ring without Zs, its hole with.
    let ring = [
        json!({"x": 0.0, "y": 0.0}),
        json!({"x": 9.0, "y": 0.0}),
        json!({"x": 0.0, "y": 9.0}),
    ];
    let hole = [
        json!({"x": 1.0, "y": 1.0}),
        json!({"x": 2.0, "y": 1.0}),
        json!({"x": 1.0, "y": 2.0}),
    ];
    let area = object(
        "polygon",
        json!({"pts": ring, "holes": [{"pts": hole, "zs": [7.0, 8.0, 9.0]}]}),
    );
    assert_eq!(
        written(area),
        object(
            "polygon",
            json!({"pts": ring, "holes": [{"pts": [
                {"x": 1.0, "y": 1.0, "z": 7.0}, {"x": 2.0, "y": 1.0, "z": 8.0}, {"x": 1.0, "y": 2.0, "z": 9.0}
            ]}]})
        )
    );
    // A dimension's third point is no point of its list.
    let dimension = object(
        "dimension",
        json!({"a": {"x": 0.0, "y": 0.0}, "b": {"x": 4.0, "y": 3.0}, "offset": 1.0, "height": 2.5,
               "c": {"x": 1.0, "y": 1.0}, "zb": 2.0}),
    );
    assert_eq!(
        written(dimension),
        object(
            "dimension",
            json!({"a": {"x": 0.0, "y": 0.0, "z": null}, "b": {"x": 4.0, "y": 3.0, "z": 2.0},
                   "offset": 1.0, "height": 2.5, "c": {"x": 1.0, "y": 1.0}})
        )
    );
}

#[test]
fn the_new_form_is_written_as_it_was_read() {
    let cases = [
        object(
            "point",
            json!({"p": {"x": 1.0, "y": 2.0, "z": null}, "parts": [{"p": {"x": 4.0, "y": 5.0, "z": 6.0}}]}),
        ),
        object("point", json!({"p": {"x": 1.0, "y": 2.0, "z": -12.25}})),
        object(
            "line",
            json!({"a": {"x": 0.0, "y": 0.0, "z": null}, "b": {"x": 3.0, "y": 4.0, "z": 0.0}, "ma": 10.0}),
        ),
        object(
            "polyline",
            json!({"pts": [{"x": 0.0, "y": 0.0, "z": 1.0}, {"x": 1.0, "y": 1.0, "z": null}],
                   "bulges": [0.5, 0.0], "ms": [0.0, null], "closed": true}),
        ),
        object(
            "dimension",
            json!({"a": {"x": 0.0, "y": 0.0, "z": 1.0}, "b": {"x": 4.0, "y": 3.0, "z": 2.0},
                   "offset": 1.0, "height": 2.5, "mask": true, "textShift": {"along": 1.0, "across": 0.0}}),
        ),
    ];
    for case in cases {
        assert_eq!(written(case.clone()), case);
    }
}

#[test]
fn an_object_without_zs_writes_none() {
    let cases = [
        object("point", json!({"p": {"x": 1.0, "y": 2.0}})),
        object(
            "line",
            json!({"a": {"x": 0.0, "y": 0.0}, "b": {"x": 3.0, "y": 4.0}}),
        ),
        object(
            "polygon",
            json!({"pts": [{"x": 0.0, "y": 0.0}, {"x": 9.0, "y": 0.0}, {"x": 0.0, "y": 9.0}],
                   "parts": [{"pts": [{"x": 20.0, "y": 0.0}, {"x": 29.0, "y": 0.0}, {"x": 20.0, "y": 9.0}]}]}),
        ),
    ];
    for case in cases {
        assert_eq!(written(case.clone()), case);
    }
}

#[test]
fn a_list_some_of_whose_points_have_a_z_is_refused() {
    let two = |a: Value, b: Value| json!([a, b]);
    let z = json!({"x": 0.0, "y": 0.0, "z": 1.0});
    let nil = json!({"x": 1.0, "y": 0.0, "z": null});
    let plain = json!({"x": 1.0, "y": 0.0});
    refused(
        entity(object(
            "polyline",
            json!({"pts": two(z.clone(), plain.clone())}),
        )),
        MIXED,
    );
    refused(
        entity(object(
            "polyline",
            json!({"pts": two(plain.clone(), nil.clone())}),
        )),
        MIXED,
    );
    refused(
        entity(object("line", json!({"a": z.clone(), "b": plain.clone()}))),
        MIXED,
    );
    refused(
        entity(object(
            "point",
            json!({"p": z.clone(), "parts": [{"p": plain.clone()}]}),
        )),
        MIXED,
    );
    let hole = json!([z.clone(), plain.clone(), nil.clone()]);
    refused(
        entity(object(
            "polygon",
            json!({"pts": [plain, plain, plain], "holes": [{"pts": hole}]}),
        )),
        MIXED,
    );
    refused(
        geometry(
            json!({"kind": "dimension", "a": z, "b": {"x": 1.0, "y": 0.0}, "offset": 1.0, "height": 1.0}),
        ),
        MIXED,
    );
    // Each list is its own: Zs on the outer ring, none on the hole.
    let ring = json!([{"x": 0.0, "y": 0.0, "z": 1.0}, {"x": 9.0, "y": 0.0, "z": 1.0}, {"x": 0.0, "y": 9.0, "z": 1.0}]);
    let bare = json!([{"x": 1.0, "y": 1.0}, {"x": 2.0, "y": 1.0}, {"x": 1.0, "y": 2.0}]);
    entity(object(
        "polygon",
        json!({"pts": ring, "holes": [{"pts": bare}]}),
    ))
    .expect("two lists");
}

#[test]
fn a_z_given_twice_is_refused() {
    let z = json!({"x": 0.0, "y": 0.0, "z": 1.0});
    let nil = json!({"x": 1.0, "y": 0.0, "z": null});
    refused(
        entity(object(
            "polyline",
            json!({"pts": [z.clone(), nil.clone()], "zs": [1.0, null]}),
        )),
        TWICE,
    );
    refused(
        entity(object(
            "line",
            json!({"a": z.clone(), "b": nil.clone(), "zb": 4.0}),
        )),
        TWICE,
    );
    refused(
        entity(object("point", json!({"p": z.clone(), "z": 1.0}))),
        TWICE,
    );
    refused(
        entity(object(
            "point",
            json!({"p": z.clone(), "parts": [{"p": nil.clone(), "z": 2.0}]}),
        )),
        TWICE,
    );
    refused(
        geometry(json!({"kind": "line", "a": z.clone(), "b": nil.clone(), "zs": [1.0, null]})),
        TWICE,
    );
    refused(
        geometry(
            json!({"kind": "polygon", "pts": [z.clone(), nil.clone(), z], "zs": [1.0, null, 1.0]}),
        ),
        TWICE,
    );
}

/// Zs that are not one per vertex are no path's (docs/adr/9407 decision 6): read as they were written, written
/// without, never as a list some of whose points have a `z`.
#[test]
fn zs_not_one_per_vertex_are_written_without() {
    let short = object(
        "polyline",
        json!({"pts": [{"x": 0.0, "y": 0.0}, {"x": 1.0, "y": 0.0}], "zs": [5.0]}),
    );
    let Entity::Polyline(path) = entity(short).expect("read") else {
        panic!("a polyline")
    };
    assert_eq!(path.zs, Some(vec![Some(5.0)]));
    assert_eq!(
        serde_json::to_value(&path).expect("written")["pts"],
        json!([{"x": 0.0, "y": 0.0}, {"x": 1.0, "y": 0.0}])
    );
}

/// An edit's geometry tells "none" (every point's `z` null) from "keep" (no `z`, docs/adr/9407 decision 11).
#[test]
fn a_geometry_tells_none_from_keep() {
    let pts = |z: Option<Value>| -> Value {
        let mut a = json!({"x": 0.0, "y": 0.0});
        let mut b = json!({"x": 1.0, "y": 1.0});
        if let Some(z) = z {
            a["z"] = z.clone();
            b["z"] = z;
        }
        json!([a, b])
    };
    let none = json!({"kind": "polyline", "pts": pts(Some(Value::Null))});
    let keep = json!({"kind": "polyline", "pts": pts(None)});
    let EntityGeometry::Polyline { zs, .. } = geometry(none.clone()).expect("read") else {
        panic!("a polyline")
    };
    assert_eq!(zs, Some(vec![None, None]));
    let EntityGeometry::Polyline { zs, .. } = geometry(keep.clone()).expect("read") else {
        panic!("a polyline")
    };
    assert_eq!(zs, None);
    assert_eq!(written_geometry(none.clone()), none);
    assert_eq!(written_geometry(keep.clone()), keep);
    // The old form says the same.
    let old = json!({"kind": "polyline", "pts": pts(None), "zs": [null, null]});
    assert_eq!(written_geometry(old), none);
    let line = json!({"kind": "line", "a": {"x": 0.0, "y": 0.0}, "b": {"x": 1.0, "y": 0.0}, "zs": [null, 4.0]});
    assert_eq!(
        written_geometry(line),
        json!({"kind": "line", "a": {"x": 0.0, "y": 0.0, "z": null}, "b": {"x": 1.0, "y": 0.0, "z": 4.0}})
    );
}

#[test]
fn every_geometry_with_points_writes_their_zs_in_them() {
    let point = json!({"kind": "point", "p": {"x": 1.0, "y": 2.0}, "z": 3.0,
                       "parts": [{"p": {"x": 4.0, "y": 5.0}, "z": 6.0}]});
    assert_eq!(
        written_geometry(point),
        json!({"kind": "point", "p": {"x": 1.0, "y": 2.0, "z": 3.0},
               "parts": [{"p": {"x": 4.0, "y": 5.0, "z": 6.0}}]})
    );
    let area = json!({"kind": "polygon",
                      "pts": [{"x": 0.0, "y": 0.0}, {"x": 9.0, "y": 0.0}, {"x": 0.0, "y": 9.0}],
                      "zs": [1.0, 2.0, null],
                      "holes": [{"pts": [{"x": 1.0, "y": 1.0}, {"x": 2.0, "y": 1.0}, {"x": 1.0, "y": 2.0}]}]});
    assert_eq!(
        written_geometry(area),
        json!({"kind": "polygon",
               "pts": [{"x": 0.0, "y": 0.0, "z": 1.0}, {"x": 9.0, "y": 0.0, "z": 2.0}, {"x": 0.0, "y": 9.0, "z": null}],
               "holes": [{"pts": [{"x": 1.0, "y": 1.0}, {"x": 2.0, "y": 1.0}, {"x": 1.0, "y": 2.0}]}]})
    );
    let dimension = json!({"kind": "dimension", "a": {"x": 0.0, "y": 0.0}, "b": {"x": 4.0, "y": 3.0},
                           "offset": 1.0, "height": 2.5, "za": 10.0, "zb": 12.0, "breaks": []});
    assert_eq!(
        written_geometry(dimension),
        json!({"kind": "dimension", "a": {"x": 0.0, "y": 0.0, "z": 10.0}, "b": {"x": 4.0, "y": 3.0, "z": 12.0},
               "offset": 1.0, "height": 2.5})
    );
}

/// The input's schema says the points with their Zs and none of the old fields.
#[cfg(feature = "schema")]
#[test]
fn the_schema_gives_the_points_with_their_zs() {
    let schema = schemars::schema_for!(EntityGeometry).to_value();
    let variant = |kind: &str| -> Value {
        schema["oneOf"]
            .as_array()
            .expect("variants")
            .iter()
            .find(|v| v["properties"]["kind"]["const"] == kind)
            .unwrap_or_else(|| panic!("{kind}"))
            .clone()
    };
    for (kind, places, old) in [
        ("point", "p", &["z"][..]),
        ("line", "a", &["zs"][..]),
        ("polyline", "pts", &["zs"][..]),
        ("polygon", "pts", &["zs"][..]),
        ("dimension", "b", &["za", "zb"][..]),
    ] {
        let v = variant(kind);
        let place = &v["properties"][places];
        let reference = place["$ref"]
            .as_str()
            .or(place["items"]["$ref"].as_str())
            .unwrap_or_else(|| panic!("{kind}.{places}: {place}"));
        assert!(reference.ends_with("/Coord"), "{kind}: {reference}");
        for field in old {
            assert!(v["properties"].get(field).is_none(), "{kind}.{field}");
        }
    }
    let coord = &schema["$defs"]["Coord"];
    assert_eq!(coord["properties"]["z"]["type"], json!(["number", "null"]));
    assert_eq!(coord["required"], json!(["x", "y"]));
}

/// The old form of every list of points: a point's and a multi-point's, a line's, a polyline's with a part, an area's
/// with a hole, a dimension's.
fn old_objects() -> Vec<Value> {
    vec![
        object(
            "point",
            json!({"p": {"x": 1.0, "y": 2.0}, "z": 3.5, "parts": [{"p": {"x": 4.0, "y": 5.0}}, {"p": {"x": 6.0, "y": 7.0}, "z": 8.0}]}),
        ),
        object(
            "line",
            json!({"a": {"x": 0.0, "y": 0.0}, "b": {"x": 3.0, "y": 4.0}, "za": 5.0}),
        ),
        object(
            "polyline",
            json!({
                "pts": [{"x": 0.0, "y": 0.0}, {"x": 1.0, "y": 0.0}, {"x": 2.0, "y": 0.0}],
                "zs": [100.0, null, 102.5],
                "parts": [{"pts": [{"x": 5.0, "y": 5.0}, {"x": 6.0, "y": 5.0}], "zs": [1.0, 2.0]}]
            }),
        ),
        object(
            "polygon",
            json!({
                "pts": [{"x": 0.0, "y": 0.0}, {"x": 9.0, "y": 0.0}, {"x": 0.0, "y": 9.0}],
                "holes": [{"pts": [{"x": 1.0, "y": 1.0}, {"x": 2.0, "y": 1.0}, {"x": 1.0, "y": 2.0}], "zs": [7.0, 8.0, 9.0]}]
            }),
        ),
        object(
            "dimension",
            json!({"a": {"x": 0.0, "y": 0.0}, "b": {"x": 4.0, "y": 3.0}, "offset": 1.0, "height": 2.5,
                   "c": {"x": 1.0, "y": 1.0}, "zb": 2.0}),
        ),
        // Zs not one per vertex (docs/adr/9407 decision 6) are kept, and written beside as they were.
        object(
            "polyline",
            json!({"pts": [{"x": 0.0, "y": 0.0}, {"x": 1.0, "y": 0.0}], "zs": [5.0]}),
        ),
    ]
}

/// A text that must stay as it was (a v1 drawing's canonical text, a digest a project keeps) is written with the Zs
/// beside their places, in the old fields' places: as the contract wrote it before the Zs were in the points.
#[test]
fn beside_the_zs_are_written_as_before() {
    for (i, old) in old_objects().into_iter().enumerate() {
        let e = entity(old.clone()).expect("read");
        let text = zs_beside(|| serde_json::to_string(&e)).expect("written");
        assert_eq!(
            serde_json::from_str::<Value>(&text).expect("JSON"),
            old,
            "{text}"
        );
        // And outside it, the points carry them again; Zs not one per vertex are written by none (decision 6).
        let now = serde_json::to_string(&e).expect("written");
        assert_eq!(now.contains(r#""z":"#), i < 5, "{now}");
        assert!(
            !now.contains(r#""zs":"#) && !now.contains(r#""za":"#) && !now.contains(r#""zb":"#)
        );
    }
    // The old fields in their places, as the old contract declared them.
    let text = |i: usize| {
        let e = entity(old_objects()[i].clone()).expect("read");
        zs_beside(|| serde_json::to_string(&e)).expect("written")
    };
    for (i, words) in [
        (
            0,
            r#""p":{"x":1.0,"y":2.0},"z":3.5,"parts":[{"p":{"x":4.0,"y":5.0}},{"p":{"x":6.0,"y":7.0},"z":8.0}]"#,
        ),
        (1, r#""b":{"x":3.0,"y":4.0},"za":5.0"#),
        (
            2,
            r#"{"x":2.0,"y":0.0}],"zs":[100.0,null,102.5],"parts":[{"pts":[{"x":5.0,"y":5.0},{"x":6.0,"y":5.0}],"zs":[1.0,2.0]}]"#,
        ),
        (
            3,
            r#""holes":[{"pts":[{"x":1.0,"y":1.0},{"x":2.0,"y":1.0},{"x":1.0,"y":2.0}],"zs":[7.0,8.0,9.0]}]"#,
        ),
        (4, r#""c":{"x":1.0,"y":1.0},"zb":2.0"#),
        (
            5,
            r#""pts":[{"x":0.0,"y":0.0},{"x":1.0,"y":0.0}],"zs":[5.0]"#,
        ),
    ] {
        assert!(text(i).contains(words), "{}", text(i));
    }
    // A geometry's line: its two Zs.
    let g = geometry(json!({"kind": "line", "a": {"x": 0.0, "y": 0.0, "z": 5.0}, "b": {"x": 3.0, "y": 4.0, "z": null}}))
        .expect("read");
    assert_eq!(
        zs_beside(|| serde_json::to_value(&g)).expect("written"),
        json!({"kind": "line", "a": {"x": 0.0, "y": 0.0}, "b": {"x": 3.0, "y": 4.0}, "zs": [5.0, null]})
    );
    // A writer that stops halfway leaves the wire as it is.
    let e = entity(old_objects()[1].clone()).expect("read");
    assert!(std::panic::catch_unwind(|| zs_beside(|| panic!("halfway"))).is_err());
    assert!(
        serde_json::to_string(&e)
            .expect("written")
            .contains(r#""z":5.0"#)
    );
}

/// A v1 drawing's canonical text, which its ids come from (docs/adr/0014), is the same whichever form its Zs are given
/// in: the old one, as v1 wrote it.
#[test]
fn a_v1_drawings_text_is_the_same_in_either_form() {
    let drawing = |entities: Vec<Value>| -> Vec<u8> {
        let doc = json!({
            "format": "kentos.document", "version": 1, "name": "Kotlar",
            "settings": {"srid": 5254, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                         "plotScale": 500},
            "origin": {"x": 0.0, "y": 0.0},
            "layers": [{"id": "cizim", "name": "Çizim", "type": "layer", "visible": true, "locked": false,
                        "expanded": false, "style": {"color": "#000000", "lineType": "continuous", "lineWeight": 0.25},
                        "children": []}],
            "activeLayer": "cizim",
            "entities": entities,
            "styles": {"items": [], "categories": []}
        });
        let snapshot = DocumentSnapshotV1::from_json(&doc.to_string()).expect("a v1 drawing");
        canonical_v1(&snapshot).expect("written")
    };
    // Zs not one per vertex are no path's (docs/adr/9407 decision 6): the new form writes none, so the last is left out.
    let old: Vec<Value> = old_objects()
        .into_iter()
        .take(5)
        .enumerate()
        .map(|(i, mut o)| {
            o["id"] = json!(i + 1);
            o
        })
        .collect();
    let new: Vec<Value> = old.iter().map(|o| written(o.clone())).collect();
    assert_ne!(old, new);
    let text = drawing(old);
    assert_eq!(text, drawing(new));
    let text = String::from_utf8(text).expect("UTF-8");
    assert!(text.contains(r#""y":2.0},"z":3.5,"parts""#), "{text}");
    assert!(!text.contains(r#""z":null"#), "{text}");
}
