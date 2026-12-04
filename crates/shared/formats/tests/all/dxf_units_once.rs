//! The unit applied once (plan/map-cad.md MAP-02, docs/adr/2100): DXF files in millimetres, centimetres, inches, feet
//! and metres read into a metre project put every point, height, radius and text size where an independent reader's
//! block decomposition puts it, times the unit's length (`scripts/fixtures/dxf_units_once_cases.py`, no KentOS code). A
//! unit taken twice — a block's points, a nested insert's offset, a height or a text's size scaled again — would put a
//! value off by the unit's factor. Read flat (blocks exploded) every object is compared with its heights, a circle's,
//! an arc's and a text's plane among them (docs/adr/9407 decision 27). Read with its blocks, a block whose objects
//! carry heights inserted scaled in Z is opened, its heights where the file puts them; a flat symbol raised to a
//! point's height stays a block, its insert at that height.
use kentos_contracts::{BlockDefinition, DrawingUnit, DxfReadOptions, Entity, ImportResult, Vec2};
use kentos_formats::dxf;
use serde_json::Value;

const NEAR: f64 = 1e-9;

fn cases() -> (std::path::PathBuf, Value) {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/formats/v1/units-once");
    let all: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("cases.json")).unwrap()).unwrap();
    (dir, all)
}

fn read(dir: &std::path::Path, file: &str, explode: bool) -> ImportResult {
    let bytes = std::fs::read(dir.join(file)).unwrap();
    let options = DxfReadOptions {
        unit: Some(DrawingUnit::M),
        explode_blocks: explode,
        ..Default::default()
    };
    dxf::read_checked(&bytes, &options).unwrap()
}

/// An object as the fixture writes it: kind, layer, points (x, y, z: none where KentOS keeps no height), size.
#[derive(Debug, Clone, PartialEq)]
struct Got {
    kind: &'static str,
    layer: String,
    points: Vec<[Option<f64>; 3]>,
    size: Option<f64>,
}

fn got(e: &Entity) -> Option<Got> {
    let at = |p: Vec2, z: Option<f64>| [Some(p.x), Some(p.y), z];
    let layer = e.base().layer_id.clone();
    Some(match e {
        Entity::Line(l) => Got {
            kind: "line",
            layer,
            points: vec![at(l.a, l.za), at(l.b, l.zb)],
            size: None,
        },
        Entity::Point(p) => Got {
            kind: "point",
            layer,
            points: vec![at(p.p, p.z)],
            size: None,
        },
        Entity::Polyline(p) => Got {
            kind: "polyline",
            layer,
            points: p
                .pts
                .iter()
                .enumerate()
                .map(|(i, q)| at(*q, p.zs.as_ref().and_then(|z| z[i])))
                .collect(),
            size: None,
        },
        // A circle's, an arc's and a text's Z is their plane's (docs/adr/9407 decision 18).
        Entity::Circle(c) => Got {
            kind: "circle",
            layer,
            points: vec![at(c.c, c.z)],
            size: Some(c.r),
        },
        Entity::Arc(a) => Got {
            kind: "arc",
            layer,
            points: vec![at(a.c, a.z)],
            size: Some(a.r),
        },
        Entity::Text(t) => Got {
            kind: "text",
            layer,
            points: vec![at(t.p, t.z)],
            size: Some(t.height),
        },
        _ => return None,
    })
}

/// Whether `g` is the fixture's object `w`: same kind (an MTEXT is a text), layer, plane points and size within a
/// nanometre, and every height within a nanometre too: a point without one is at the file's 0 (the file's 0 is no
/// elevation, docs/adr/9407 decision 27).
fn same(g: &Got, w: &Value) -> bool {
    let kind = match w["kind"].as_str().unwrap() {
        "mtext" => "text",
        k => k,
    };
    if g.kind != kind || g.layer != w["layer"].as_str().unwrap() {
        return false;
    }
    let want = w["points"].as_array().unwrap();
    if want.len() != g.points.len() {
        return false;
    }
    let close = |a: f64, b: &Value| (a - b.as_f64().unwrap()).abs() < NEAR;
    let points = g.points.iter().zip(want).all(|(p, q)| {
        close(p[0].unwrap(), &q[0])
            && close(p[1].unwrap(), &q[1])
            && p[2].map_or(q[2].as_f64() == Some(0.0), |z| close(z, &q[2]))
    });
    let size = match (g.size, w.get("radius").or(w.get("height"))) {
        (Some(s), Some(v)) => close(s, v),
        (None, None) => true,
        _ => false,
    };
    points && size
}

#[test]
fn read_flat_every_point_height_and_size_is_the_references_times_the_unit() {
    let (dir, all) = cases();
    for case in all["cases"].as_array().unwrap() {
        let file = case["file"].as_str().unwrap();
        let read = read(&dir, file, true);
        let got: Vec<Got> = read.entities.iter().filter_map(got).collect();
        let want = case["objects"].as_array().unwrap();
        assert_eq!(got.len(), want.len(), "{file}: {got:#?}");
        for w in want {
            assert!(
                got.iter().any(|g| same(g, w)),
                "{file}: nothing like {w} in {got:#?}"
            );
        }
        // Every height is there, none dropped (none scaled twice: compared above). Four lines, the point, the
        // polyline, two circles (the symbol's raised with it), the arc and two texts (INNER's raised twice); only the
        // multi-line text stands at the file's 0, no elevation.
        let (with, without): (Vec<&Got>, Vec<&Got>) = got
            .iter()
            .partition(|g| g.points.iter().all(|p| p[2].is_some()));
        assert_eq!(with.len(), 11, "{file}: {got:#?}");
        let at_zero: Vec<(&str, &str)> =
            without.iter().map(|g| (g.kind, g.layer.as_str())).collect();
        assert_eq!(at_zero, [("text", "YAZI")], "{file}");
    }
}

/// An insert's objects placed, its nested inserts too: base off, scaled, turned, moved; raised by the insert's Z (a
/// kept insert is not scaled in Z), an object without a Z in the insert's plane.
fn placed(e: &Entity, blocks: &[BlockDefinition]) -> Vec<Got> {
    match e {
        Entity::Insert(i) => {
            let b = blocks.iter().find(|b| b.id == i.block).unwrap();
            let (s, c) = (
                kentos_formats::math::sin(i.rotation),
                kentos_formats::math::cos(i.rotation),
            ); // radians, as the contract keeps it
            let sy = i.y_scale.unwrap_or(i.scale);
            let place = |p: Vec2| {
                let (x, y) = ((p.x - b.base.x) * i.scale, (p.y - b.base.y) * sy);
                Vec2 {
                    x: i.p.x + x * c - y * s,
                    y: i.p.y + x * s + y * c,
                }
            };
            b.entities
                .iter()
                .flat_map(|e| placed(e, blocks))
                .map(|mut g| {
                    for p in &mut g.points {
                        let q = place(Vec2 {
                            x: p[0].unwrap(),
                            y: p[1].unwrap(),
                        });
                        let z = match (p[2], i.z) {
                            (Some(z), h) => Some(z + h.unwrap_or(0.0)),
                            (None, h) => h,
                        };
                        *p = [Some(q.x), Some(q.y), z];
                    }
                    g.size = g.size.map(|v| v * i.scale.abs());
                    g
                })
                .collect()
        }
        e => got(e).into_iter().collect(),
    }
}

#[test]
fn read_with_its_blocks_the_inserts_place_the_blocks_once() {
    let (dir, all) = cases();
    for case in all["cases"].as_array().unwrap() {
        let file = case["file"].as_str().unwrap();
        let read = read(&dir, file, false);
        let got: Vec<Got> = read
            .entities
            .iter()
            .flat_map(|e| placed(e, &read.blocks))
            .collect();
        let want = case["objects"].as_array().unwrap();
        assert_eq!(got.len(), want.len(), "{file}: {got:#?}");
        for w in want {
            assert!(
                got.iter().any(|g| same(g, w)),
                "{file}: nothing like {w} in {got:#?}"
            );
        }
        // OUTER (raised, scaled) carries heights, its own and INNER's: opened, its lines with their heights. The flat
        // symbol stays the one insert.
        let inserts: Vec<&str> = read
            .entities
            .iter()
            .filter_map(|e| match e {
                Entity::Insert(i) => read
                    .blocks
                    .iter()
                    .find(|b| b.id == i.block)
                    .map(|b| b.name.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(inserts, ["SEMBOL"], "{file}");
        let blok: Vec<&Got> = got
            .iter()
            .filter(|g| g.layer == "BLOK" && g.kind == "line")
            .collect();
        assert_eq!(blok.len(), 2, "{file}");
        assert!(
            blok.iter().all(|g| g.points.iter().all(|p| p[2].is_some())),
            "{file}: {blok:?}"
        );
        let notes: Vec<&str> = read
            .report
            .notes
            .iter()
            .filter(|n| n.what == "Blok (INSERT)")
            .map(|n| n.reason.as_str())
            .collect();
        // OUTER's, and INNER's inside it; the symbol's insert at the point's height, in metres, says nothing
        // (docs/adr/9407 decision 27).
        assert_eq!(
            notes,
            [
                "kotlu bloğun Z'de ölçeklenmiş yerleştirmesi patlatılarak alındı; kotlar dosyadaki yerinde",
                "açılan bir bloğun içinde; onunla birlikte patlatılarak alındı"
            ],
            "{file}"
        );
        let metres = case["metres"].as_f64().unwrap();
        let symbol = read.entities.iter().find_map(|e| match e {
            Entity::Insert(i) => i.z,
            _ => None,
        });
        assert!(
            symbol.is_some_and(|z| (z - 1234.0 * metres).abs() < NEAR),
            "{file}: {symbol:?}"
        );
    }
}
