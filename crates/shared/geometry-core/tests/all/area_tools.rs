//! The area tools (`ops::area_tools`) against the independent reference in `fixtures/area-tools/v1/cases.json`
//! (`scripts/fixtures/area_tool_cases.py`, no KentOS code): buffers (closed-form areas, places inside and outside), what
//! is left of an object inside cutting areas, and an object's problems and where they first show; by name. A result's
//! vertices carry their Zs as the reference gives them (docs/adr/9407 §3): `corners` in no order.

use kentos_geometry_core::api::json::{self, FromJson, Json};
use kentos_geometry_core::coords::Coords;
use kentos_geometry_core::entity::{Entity, Shape};
use kentos_geometry_core::geom::arrangement::{Area, edge_len};
use kentos_geometry_core::geom::region::{inside_area, net_area};
use kentos_geometry_core::ops::area_tools::buffer::{Side, buffer};
use kentos_geometry_core::ops::area_tools::clip::within;
use kentos_geometry_core::ops::area_tools::validity::{Kind, problems};
use kentos_geometry_core::ops::area_tools::{Class, class_of, shape_of, union_all};
use kentos_geometry_core::ops::areas::areas_of_entity;
use kentos_geometry_core::vec2::Vec2;
use serde_json::{Value, json};

fn cases() -> Value {
    let path = format!(
        "{}/../../../fixtures/area-tools/v1/cases.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture file"))
        .expect("fixture JSON");
    assert_eq!(file["format"], "kentos.area-tool-cases");
    file
}

fn tol(f: &Value, what: &str) -> f64 {
    f["tolerance"][what].as_f64().expect("a tolerance")
}

fn pt(v: &Value) -> Vec2 {
    Vec2::new(v["x"].as_f64().expect("x"), v["y"].as_f64().expect("y"))
}

fn shape(v: &Value) -> Shape {
    Entity::from_json(&Json::parse(&v.to_string()).expect("JSON"))
        .expect("an entity")
        .shape
}

/// A shape as its JSON writes it, its points with their Zs.
fn written(s: &Shape) -> Value {
    serde_json::from_str(&json::to_string(&Entity::new(s.clone()))).expect("JSON")
}

/// Whether two points' Zs agree: neither has one, both are null (a vertex without one beside vertices with), or both
/// are within `tolerance`.
fn same_z(a: &Value, b: &Value, tolerance: f64) -> bool {
    match (a.get("z"), b.get("z")) {
        (None, None) => true,
        (Some(Value::Null), Some(Value::Null)) => true,
        (Some(x), Some(y)) => match (x.as_f64(), y.as_f64()) {
            (Some(x), Some(y)) => (x - y).abs() <= tolerance,
            _ => false,
        },
        _ => false,
    }
}

/// Whether two points are one: the place within `tolerance`, the Z as [`same_z`] says.
fn same_point(a: &Value, b: &Value, tolerance: f64) -> bool {
    let (p, q) = (pt(a), pt(b));
    (p.x - q.x).abs() <= tolerance && (p.y - q.y).abs() <= tolerance && same_z(a, b, tolerance)
}

/// Every point of an object as its JSON writes it: an area's or a path's vertices, its holes', its parts' (and their
/// holes'); a line's two; a point's and its other points'.
fn corners_of(shape: &Value) -> Vec<Value> {
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    match shape["kind"].as_str() {
        Some("point") => {
            let mut out = vec![shape["p"].clone()];
            out.extend(list(&shape["parts"]).iter().map(|q| q["p"].clone()));
            out
        }
        Some("line") => vec![shape["a"].clone(), shape["b"].clone()],
        _ => {
            let mut out = list(&shape["pts"]);
            for h in list(&shape["holes"]) {
                out.extend(list(&h["pts"]));
            }
            for q in list(&shape["parts"]) {
                out.extend(list(&q["pts"]));
                for h in list(&q["holes"]) {
                    out.extend(list(&h["pts"]));
                }
            }
            out
        }
    }
}

/// An object's points against the reference's, in no order: each wanted one matched by its own got one.
fn same_corners(name: &str, got: &Value, want: &Value, tolerance: f64) {
    let mut left = corners_of(got);
    let want = want.as_array().expect("corners");
    assert_eq!(left.len(), want.len(), "{name}: köşe sayısı {left:?}");
    for w in want {
        let at = left.iter().position(|g| same_point(g, w, tolerance));
        let Some(at) = at else {
            panic!("{name}: {w} yok; kalanlar {left:?}");
        };
        left.swap_remove(at);
    }
}

/// An object's kind, parts, holes and area, length or points against the reference's, and its corners with their Zs.
fn same_measures(name: &str, f: &Value, got: &Shape, want: &Value) {
    let out = written(got);
    assert_eq!(out["kind"], want["kind"], "{name}: tür");
    let (parts, holes, measure) = match class_of(got) {
        Class::Areas(a) => (
            a.len(),
            a.iter().map(|x| x.holes.len()).sum(),
            Some(("area", a.iter().map(net_area).sum::<f64>())),
        ),
        Class::Paths(p) => (
            p.len(),
            0,
            Some((
                "length",
                p.iter().flat_map(|r| &r.edges).map(edge_len).sum::<f64>(),
            )),
        ),
        Class::Points(p) => (p.len(), 0, None),
        Class::None => (0, 0, None),
    };
    assert_eq!(json!(parts), want["parts"], "{name}: parça");
    assert_eq!(json!(holes), want["holes"], "{name}: delik");
    if let Some((key, g)) = measure {
        let w = want[key].as_f64().expect("a measure");
        assert!(
            (g - w).abs() <= tol(f, key),
            "{name}: {key} {g}, beklenen {w}"
        );
    }
    if let Some(w) = want["points"].as_array() {
        let g = corners_of(&out);
        assert_eq!(g.len(), w.len(), "{name}: nokta sayısı");
        for (a, b) in g.iter().zip(w) {
            let (a, b) = (pt(a), pt(b));
            assert!(
                (a.x - b.x).abs() <= tol(f, "point") && (a.y - b.y).abs() <= tol(f, "point"),
                "{name}: {a:?}, beklenen {b:?}"
            );
        }
    }
    if !want["corners"].is_null() {
        same_corners(name, &out, &want["corners"], tol(f, "point"));
    }
}

#[test]
fn buffers_are_the_closed_forms() {
    let f = cases();
    let list = f["buffer"].as_array().expect("buffer");
    assert!(list.len() >= 14, "{} durum", list.len());
    for c in list {
        let name = format!("tampon {}", c["id"]);
        let side = match c["side"].as_str() {
            Some("both") => Side::Both,
            Some("left") => Side::Left,
            Some("right") => Side::Right,
            other => panic!("{name}: yan {other:?}"),
        };
        let distance = c["distance"].as_f64().expect("a distance");
        let areas = buffer(&class_of(&shape(&c["shape"])), distance, side);
        let mut want = c["expect"].clone();
        want["kind"] = json!("polygon");
        let got = shape_of(&Class::Areas(areas.clone())).expect("a buffer");
        same_measures(&name, &f, &got, &want);
        let inside = |q: Vec2| areas.iter().any(|a| inside_area(a, q));
        for q in want["inside"].as_array().expect("inside") {
            assert!(inside(pt(q)), "{name}: {q} içeride olmalı");
        }
        for q in want["outside"].as_array().expect("outside") {
            assert!(!inside(pt(q)), "{name}: {q} dışarıda olmalı");
        }
    }
}

#[test]
fn clipping_keeps_what_is_inside() {
    let f = cases();
    for c in f["clip"].as_array().expect("clip") {
        let name = format!("kes {}", c["id"]);
        let cut: Vec<Area> = c["cut"]
            .as_array()
            .expect("cut")
            .iter()
            .flat_map(|v| areas_of_entity(&shape(v)))
            .collect();
        let joined = union_all(&cut);
        let shapes = c["shapes"].as_array().expect("shapes");
        let want = c["expect"].as_array().expect("list");
        assert_eq!(shapes.len(), want.len(), "{name}");
        for (s, w) in shapes.iter().zip(want) {
            let got = shape_of(&within(&class_of(&shape(s)), &joined, true));
            match got {
                Some(g) => same_measures(&name, &f, &g, w),
                None => assert!(w.is_null(), "{name}: bir şey kalmalı"),
            }
        }
    }
}

#[test]
fn problems_are_found_where_they_first_show() {
    let f = cases();
    for c in f["validity"].as_array().expect("validity") {
        let name = format!("geçerlilik {}", c["id"]);
        let got = problems(&shape(&c["shape"]));
        let want = c["expect"].as_array().expect("list");
        assert_eq!(got.len(), want.len(), "{name}: {got:?}");
        for (g, w) in got.iter().zip(want) {
            assert_eq!(json!(Kind::key(g.kind)), w["problem"], "{name}");
            let (a, b) = (g.at, pt(&w["at"]));
            assert!(
                (a.x - b.x).abs() <= 1e-6 && (a.y - b.y).abs() <= 1e-6,
                "{name}: yer {a:?}, beklenen {b:?}"
            );
        }
    }
}

/// A block's rings out and back in by `d` (a closing): its area and its parts (the
/// reference's rule: none below 10⁻⁶ m²).
fn closing_of(rings: &[Vec<Vec2>], d: f64) -> (f64, usize) {
    let areas: Vec<_> = rings
        .iter()
        .flat_map(|pts| {
            areas_of_entity(&Shape::Polygon {
                pts: Coords::plane(pts.clone()),
                bulges: None,
                holes: None,
                parts: None,
            })
        })
        .collect();
    let out = buffer(&Class::Areas(areas), d, Side::Both);
    let closing = buffer(&Class::Areas(out), -d, Side::Both);
    let parts: Vec<f64> = closing.iter().map(net_area).filter(|a| *a > 1e-6).collect();
    (parts.iter().sum(), parts.len())
}

/// The closings of near blocks: four turned buildings out and back in by the same distance,
/// against the exact closing of `scripts/fixtures/closing_cases.py`, among them the blocks whose faces the overlay
/// once lost where circles met within 10⁻⁶ m.
#[test]
fn closings_of_near_blocks_are_exact() {
    let path = format!(
        "{}/../../../fixtures/area-tools/v1/closings.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture file"))
        .expect("fixture JSON");
    assert_eq!(file["format"], "kentos.closing-cases");
    let tol = file["tolerance"]["area"].as_f64().expect("a tolerance");
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() >= 45, "{} durum", cases.len());
    for c in cases {
        let name = c["name"].as_str().expect("a name");
        let rings: Vec<Vec<Vec2>> = c["rings"]
            .as_array()
            .expect("rings")
            .iter()
            .map(|r| {
                r.as_array()
                    .expect("a ring")
                    .iter()
                    .map(|p| Vec2::new(p[0].as_f64().expect("x"), p[1].as_f64().expect("y")))
                    .collect()
            })
            .collect();
        let (area, parts) = closing_of(&rings, c["distance"].as_f64().expect("a distance"));
        assert_eq!(Some(parts as u64), c["parts"].as_u64(), "{name}: parça");
        let want = c["area"].as_f64().expect("an area");
        assert!(
            (area - want).abs() <= tol,
            "{name}: alan {area}, beklenen {want}"
        );
    }
}

/// Random blocks' closings for `closing_cases.py --stress FILE` (`--ignored`; KENTOS_CLOSINGS_OUT=FILE, and
/// KENTOS_BLOCKS, KENTOS_SEED, KENTOS_DISTANCE): four stepped buildings a block, gaps of 2 to 4.5 m, each turned up to
/// 3° either way and its corners moved up to 0.2 m.
#[test]
#[ignore = "zorlama: KENTOS_CLOSINGS_OUT=… cargo test -p kentos-geometry-core --test all closings_of_random_blocks -- --ignored"]
fn closings_of_random_blocks() {
    use kentos_num::{cos, sin};
    let var = |k: &str, d: f64| {
        std::env::var(k)
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(d)
    };
    let (n, distance) = (
        var("KENTOS_BLOCKS", 300.0) as usize,
        var("KENTOS_DISTANCE", 2.5),
    );
    let mut seed = var("KENTOS_SEED", 221.0) as u64 | 1;
    let mut rnd = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let shape = [
        (0.0, 0.0),
        (12.0, 0.0),
        (12.0, 8.0),
        (6.0, 8.0),
        (6.0, 8.8),
        (0.0, 8.8),
    ];
    let mut out = Vec::new();
    for b in 0..n {
        let (bx, by) = (
            487_000.0 + (b % 20) as f64 * 70.0 + rnd(),
            4_420_000.0 + (b / 20) as f64 * 60.0 + rnd(),
        );
        let (gx, gy) = (2.0 + 2.5 * rnd(), 2.0 + 2.5 * rnd());
        let mut rings = Vec::new();
        for (ox, oy) in [
            (0.0, 0.0),
            (12.0 + gx, 0.0),
            (0.0, 8.8 + gy),
            (12.0 + gx, 8.8 + gy),
        ] {
            let turn = (rnd() - 0.5) * 6.0 * std::f64::consts::PI / 180.0;
            let (s, c) = (sin(turn), cos(turn));
            let ring: Vec<Vec2> = shape
                .iter()
                .map(|&(x, y)| {
                    let (x, y) = (x - 6.0 + (rnd() - 0.5) * 0.4, y - 4.4 + (rnd() - 0.5) * 0.4);
                    Vec2::new(bx + ox + 6.0 + x * c - y * s, by + oy + 4.4 + x * s + y * c)
                })
                .collect();
            rings.push(ring);
        }
        let (area, count) = closing_of(&rings, distance);
        out.push(json!({
            "rings": rings.iter().map(|r| r.iter().map(|p| [p.x, p.y]).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "distance": distance,
            "area": area,
            "count": count,
        }));
    }
    let path = std::env::var("KENTOS_CLOSINGS_OUT").expect("KENTOS_CLOSINGS_OUT");
    std::fs::write(path, serde_json::to_string(&out).expect("JSON")).expect("written");
}
