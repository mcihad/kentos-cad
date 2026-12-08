//! The projection's Zs (docs/adr/9407 decision 31), in TM coordinates: every position's of an XYZ object, none of an
//! object or a block that mixes positions with and without one; what PostGIS gets is read back as the data drivers
//! read it.

use super::*;
use kentos_data::geom::read_wkb;
use kentos_geometry_core::coords::along;
use kentos_geometry_core::tessellate::bulge_path;
use serde_json::json;

const E: f64 = 486_500.0;
const N: f64 = 4_420_200.0;

fn entity(json: serde_json::Value) -> Entity {
    serde_json::from_value(json).unwrap()
}

fn none() -> Placing {
    Placing::new(&[])
}

/// What PostGIS gets: the WKB type code (1000 more with Z) and the geometry read back.
fn written(e: &Entity, blocks: &Placing) -> (u32, Geometry) {
    let bytes = projected(e, blocks).expect("a geometry");
    let code = u32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
    (code, read_wkb(&bytes).unwrap())
}

/// A line string's positions, or a polygon's first ring's.
fn positions_of(g: &Geometry) -> &[Coord] {
    match g {
        Geometry::Curve(Curve::Line(q)) => q,
        Geometry::Polygon(rings) => match &rings[0] {
            Curve::Line(q) => q,
            c => panic!("{c:?}"),
        },
        g => panic!("{g:?}"),
    }
}

fn zs_of(g: &Geometry) -> Vec<Option<f64>> {
    positions_of(g).iter().map(|c| c.z).collect()
}

#[test]
fn an_arcs_points_take_their_edges_z_and_a_vertex_keeps_its_own() {
    // A half turn from the first vertex to the second, then straight on to the third.
    let path = |z1: serde_json::Value| {
        entity(
            json!({ "kind": "polyline", "id": 1, "layerId": "p", "attrs": {},
            "pts": [{ "x": E, "y": N, "z": 10.0 }, { "x": E + 10.0, "y": N, "z": z1 },
                    { "x": E + 10.0, "y": N + 15.0, "z": 25.0 }],
            "bulges": [1, 0] }),
        )
    };
    let corners = [
        P::new(E, N),
        P::new(E + 10.0, N),
        P::new(E + 10.0, N + 15.0),
    ];
    let flat = bulge_path(&corners, Some(&[1.0, 0.0]), false, PROJECTION_TOLERANCE);
    let (code, g) = written(&path(json!(20.0)), &none());
    assert_eq!(code, 1002, "LineString Z");
    let q = positions_of(&g);
    // The plan is the XY object's, bit for bit.
    let bits = |x: f64, y: f64| (x.to_bits(), y.to_bits());
    assert_eq!(
        q.iter().map(|c| bits(c.x, c.y)).collect::<Vec<_>>(),
        flat.iter().map(|v| bits(v.x, v.y)).collect::<Vec<_>>()
    );
    let steps = q.len() - 2;
    assert!(steps >= 8, "the arc is chorded: {steps}");
    for (k, c) in q.iter().enumerate() {
        let want = match k {
            0 => 10.0,
            k if k < steps => along(10.0, 20.0, k as f64 / steps as f64),
            k if k == steps => 20.0,
            _ => 25.0,
        };
        assert_eq!(c.z.map(f64::to_bits), Some(want.to_bits()), "position {k}");
    }
    // Old data's vertex without its Z: the line is in plan, no Z made up for the arc.
    let (code, g) = written(&path(json!(null)), &none());
    assert_eq!(code, 2, "LineString");
    assert_eq!(zs_of(&g), vec![None; flat.len()]);
}

#[test]
fn a_plane_objects_positions_are_at_its_planes_z() {
    let circle = entity(
        json!({ "kind": "circle", "id": 1, "layerId": "p", "attrs": {},
        "c": { "x": E, "y": N }, "r": 2.5, "z": 1043.25 }),
    );
    let (code, g) = written(&circle, &none());
    assert_eq!(code, 1003, "Polygon Z");
    let q = positions_of(&g);
    assert!(q.len() > 8 && q.first() == q.last(), "a closed ring: {q:?}");
    assert!(q.iter().all(|c| c.z == Some(1043.25)));
    let text = entity(
        json!({ "kind": "text", "id": 2, "layerId": "p", "attrs": {},
        "p": { "x": E, "y": N }, "text": "A", "height": 2, "rotation": 0, "z": 1043.25 }),
    );
    assert_eq!(
        written(&text, &none()),
        (
            1001,
            Geometry::Point(Some(Coord {
                x: E,
                y: N,
                z: Some(1043.25),
                m: None
            }))
        )
    );
    // Without a plane's Z, in plan as before.
    let flat = entity(
        json!({ "kind": "circle", "id": 1, "layerId": "p", "attrs": {},
        "c": { "x": E, "y": N }, "r": 2.5 }),
    );
    assert_eq!(written(&flat, &none()).0, 3);
}

#[test]
fn a_curves_positions_take_the_curves_z_and_its_ends_their_own() {
    let spline = entity(
        json!({ "kind": "spline", "id": 1, "layerId": "p", "attrs": {}, "closed": false,
        "pts": [{ "x": E, "y": N, "z": 100.0 }, { "x": E + 10.0, "y": N + 5.0, "z": 104.0 },
                { "x": E + 20.0, "y": N, "z": 102.5 }, { "x": E + 30.0, "y": N + 5.0, "z": 101.0 }] }),
    );
    let (code, g) = written(&spline, &none());
    assert_eq!(code, 1002);
    let zs = zs_of(&g);
    assert!(zs.len() > 4 && zs.iter().all(Option::is_some), "{zs:?}");
    assert_eq!((zs[0], zs[zs.len() - 1]), (Some(100.0), Some(101.0)));
    let nurbs = entity(
        json!({ "kind": "nurbs", "id": 2, "layerId": "p", "attrs": {}, "degree": 2,
        "ctrl": [{ "x": E, "y": N, "z": 10.0 }, { "x": E + 10.0, "y": N + 10.0, "z": 20.0 },
                 { "x": E + 20.0, "y": N, "z": 30.0 }],
        "knots": [0, 0, 0, 1, 1, 1], "closed": false, "periodic": false }),
    );
    let (code, g) = written(&nurbs, &none());
    assert_eq!(code, 1002);
    let zs = zs_of(&g);
    assert!(zs.len() > 3 && zs.iter().all(Option::is_some), "{zs:?}");
}

#[test]
fn a_curve_without_zs_has_the_places_of_the_same_curve_at_a_level() {
    // One sampling (docs/adr/9407 decision 53): the core's chords within the tolerance, the desktop's too; a level Z
    // gives the positions a Z, not other places. A curve whose Z changes is refined in space (decision 21).
    let fit = [(0.0, 0.0), (10.0, 5.0), (20.0, 0.0), (30.0, 5.0)];
    let curve = |z: Option<f64>| {
        let pts: Vec<serde_json::Value> = fit
            .iter()
            .map(|&(x, y)| match z {
                Some(z) => json!({ "x": E + x, "y": N + y, "z": z }),
                None => json!({ "x": E + x, "y": N + y }),
            })
            .collect();
        entity(
            json!({ "kind": "spline", "id": 1, "layerId": "p", "attrs": {}, "closed": false, "pts": pts }),
        )
    };
    let plan = |g: &Geometry| -> Vec<(u64, u64)> {
        positions_of(g)
            .iter()
            .map(|c| (c.x.to_bits(), c.y.to_bits()))
            .collect()
    };
    let (flat, level) = (
        written(&curve(None), &none()),
        written(&curve(Some(100.0)), &none()),
    );
    assert_eq!((flat.0, level.0), (2, 1002));
    assert_eq!(plan(&flat.1), plan(&level.1));
    let fit: Vec<P> = fit.iter().map(|&(x, y)| P::new(E + x, N + y)).collect();
    let chords: Vec<(u64, u64)> =
        kentos_geometry_core::ops::derive::spline_chords(&fit, false, PROJECTION_TOLERANCE)
            .iter()
            .map(|p| (p.x.to_bits(), p.y.to_bits()))
            .collect();
    assert_eq!(plan(&flat.1), chords);
}

#[test]
fn a_list_without_zs_puts_its_object_in_plan() {
    // An area whose outline has Zs and whose hole has none (each list its own, decision 16): PostGIS would hold a
    // position without its Z.
    let area = entity(
        json!({ "kind": "polygon", "id": 1, "layerId": "p", "attrs": {},
        "pts": [{ "x": E, "y": N, "z": 5.0 }, { "x": E + 10.0, "y": N, "z": 5.0 }, { "x": E + 10.0, "y": N + 10.0, "z": 6.0 }],
        "holes": [{ "pts": [{ "x": E + 7.0, "y": N + 1.0 }, { "x": E + 9.0, "y": N + 1.0 }, { "x": E + 9.0, "y": N + 3.0 }] }] }),
    );
    let (code, g) = written(&area, &none());
    assert_eq!(code, 3);
    assert!(matches!(&g, Geometry::Polygon(r) if r.len() == 2));
    // A line with one end's Z, likewise; with both, a line in space.
    let line = |zb: serde_json::Value| {
        entity(
            json!({ "kind": "line", "id": 2, "layerId": "p", "attrs": {},
            "a": { "x": E, "y": N, "z": 3.0 }, "b": { "x": E + 4.0, "y": N + 3.0, "z": zb } }),
        )
    };
    assert_eq!(written(&line(json!(null)), &none()).0, 2);
    let (code, g) = written(&line(json!(4.0)), &none());
    assert_eq!((code, zs_of(&g)), (1002, vec![Some(3.0), Some(4.0)]));
    // A multi-part polyline whose parts all have Zs is a MultiLineString Z.
    let road = entity(
        json!({ "kind": "polyline", "id": 3, "layerId": "p", "attrs": {},
        "pts": [{ "x": E, "y": N, "z": 1.0 }, { "x": E + 10.0, "y": N, "z": 2.0 }],
        "parts": [{ "pts": [{ "x": E + 20.0, "y": N, "z": 3.0 }, { "x": E + 30.0, "y": N, "z": 4.0 }] }] }),
    );
    assert_eq!(written(&road, &none()).0, 1005);
}

#[test]
fn a_block_inserts_pieces_keep_their_zs_only_when_all_have_them() {
    let block = |b_z: serde_json::Value| -> kentos_contracts::BlockDefinition {
        serde_json::from_value(json!({
            "id": "018f3a2b-0000-7000-8000-000000000031", "name": "Direk", "base": { "x": 0, "y": 0 },
            "entities": [
                { "kind": "line", "id": 1, "layerId": "", "attrs": {},
                  "a": { "x": 0, "y": 0, "z": 1.0 }, "b": { "x": 2, "y": 0, "z": 1.5 } },
                { "kind": "line", "id": 2, "layerId": "", "attrs": {},
                  "a": { "x": 0, "y": 1, "z": 1.0 }, "b": { "x": 2, "y": 1, "z": b_z } }
            ]
        }))
        .unwrap()
    };
    let insert = entity(
        json!({ "kind": "insert", "id": 9, "layerId": "p", "attrs": {},
        "block": "018f3a2b-0000-7000-8000-000000000031", "p": { "x": E, "y": N }, "scale": 1, "rotation": 0 }),
    );
    let (code, g) = written(&insert, &Placing::new(&[block(json!(2.0))]));
    assert_eq!(code, 1007, "GeometryCollection Z");
    let Geometry::Collection(pieces) = &g else {
        panic!("{g:?}")
    };
    assert_eq!(
        pieces.iter().map(zs_of).collect::<Vec<_>>(),
        vec![vec![Some(1.0), Some(1.5)], vec![Some(1.0), Some(2.0)]]
    );
    // A raised insert's pieces rise by its Z (docs/adr/9407 decisions 19 and 27).
    let raised = entity(
        json!({ "kind": "insert", "id": 9, "layerId": "p", "attrs": {},
        "block": "018f3a2b-0000-7000-8000-000000000031", "p": { "x": E, "y": N }, "scale": 1, "rotation": 0,
        "z": 100.0 }),
    );
    let (code, g) = written(&raised, &Placing::new(&[block(json!(2.0))]));
    assert_eq!(code, 1007, "GeometryCollection Z");
    let Geometry::Collection(pieces) = &g else {
        panic!("{g:?}")
    };
    assert_eq!(
        pieces.iter().map(zs_of).collect::<Vec<_>>(),
        vec![
            vec![Some(101.0), Some(101.5)],
            vec![Some(101.0), Some(102.0)]
        ]
    );
    // A piece in plan puts the whole collection in plan (PostGIS mixes no dimensions in one).
    let (code, g) = written(&insert, &Placing::new(&[block(json!(null))]));
    assert_eq!(code, 7);
    let Geometry::Collection(pieces) = &g else {
        panic!("{g:?}")
    };
    assert!(pieces.iter().flat_map(zs_of).all(|z| z.is_none()));
}
