//! The snap additions (docs/adr/0163) against the independent reference in
//! `fixtures/snap/v1/cases.json` (`scripts/fixtures/snap_cases.py`: exact
//! rationals, the arcs with 50-digit mpmath, no KentOS code): Ağırlık
//! merkezi, Karelaj, Uzantı, Paralel, a layer's own kinds and the object
//! being drawn, through `Store::snap_ex` as the platforms call it; the kind
//! and the object exactly, the point within 1e-9 m; and the acquisitions
//! (`extensions_at`, `direction_at`) within 1e-12.

// Test harness code, not the core: the std float methods are fine here.
#![allow(clippy::disallowed_methods)]

use kentos_geometry_core::Vec2;
use kentos_geometry_core::coords::Coords;
use kentos_geometry_core::entity::Shape;
use kentos_geometry_core::store::Store;
use kentos_geometry_core::store::snap::{Extension, SnapExtras, SnapKind};
use serde_json::Value;

fn fixture() -> Value {
    fixture_named("cases")
}

fn fixture_named(name: &str) -> Value {
    let path = format!(
        "{}/../../../fixtures/snap/v1/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture file"))
        .expect("fixture JSON");
    assert_eq!(file["format"], "kentos.snap");
    assert_eq!(file["version"], 1);
    file
}

fn num(v: &Value) -> f64 {
    v.as_f64().expect("a number")
}

fn pt(v: &Value) -> Vec2 {
    Vec2::new(num(&v[0]), num(&v[1]))
}

fn store(case: &Value) -> Store {
    let mut s = Store::new();
    s.put_json(&case["entities"].to_string()).expect("entities");
    if let Some(layers) = case.get("layers") {
        s.set_layers_json(&layers.to_string()).expect("layers");
    }
    s
}

/// Extensions as the records give them.
fn extensions(records: &[Value]) -> Vec<Extension> {
    let f: Vec<f64> = records.iter().map(num).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < f.len() {
        if f[i] == 0.0 {
            out.push(Extension::Line {
                end: Vec2::new(f[i + 1], f[i + 2]),
                dir: Vec2::new(f[i + 3], f[i + 4]),
            });
            i += 5;
        } else {
            out.push(Extension::Arc {
                c: Vec2::new(f[i + 1], f[i + 2]),
                r: f[i + 3],
                a0: f[i + 4],
                sweep: f[i + 5],
            });
            i += 6;
        }
    }
    out
}

fn extras(v: &Value) -> SnapExtras {
    let draft = v
        .get("draft")
        .map(|d| {
            vec![Shape::Polyline {
                pts: Coords::plane(d["pts"].as_array().unwrap().iter().map(pt).collect()),
                bulges: d
                    .get("bulges")
                    .and_then(Value::as_array)
                    .map(|b| b.iter().map(num).collect()),
                holes: None,
                parts: None,
                closed: false,
                widths: None,
            }]
        })
        .unwrap_or_default();
    SnapExtras {
        grid_frame: None,
        layers: None,
        extensions: v
            .get("extensions")
            .and_then(Value::as_array)
            .map(|e| {
                e.iter()
                    .flat_map(|r| extensions(r.as_array().unwrap()))
                    .collect()
            })
            .unwrap_or_default(),
        parallels: v
            .get("parallels")
            .and_then(Value::as_array)
            .map(|p| p.iter().map(pt).collect())
            .unwrap_or_default(),
        draft,
        grid: v.get("grid").map(|g| [num(&g[0]), num(&g[1])]),
    }
}

#[test]
fn every_snap_is_the_references() {
    snaps_are_the_references(&fixture(), 35);
}

/// The snap kinds' coverage (docs/adr/0269): every object kind with every kind it offers, against
/// `scripts/fixtures/snap_coverage_cases.py`.
#[test]
fn every_kind_covers_the_objects_the_matrix_says() {
    snaps_are_the_references(&fixture_named("coverage"), 40);
}

/// The snap inside blocks (docs/adr/0274): nested, turned, scaled and mirrored inserts, the insert's layer
/// deciding, against `scripts/fixtures/snap_block_cases.py`.
#[test]
fn a_block_s_pieces_snap_as_the_reference_says() {
    snaps_are_the_references(&fixture_named("blocks"), 30);
}

fn snaps_are_the_references(file: &Value, at_least: usize) {
    let names: Vec<&str> = file["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k.as_str().unwrap())
        .collect();
    // The fixture's kinds are the core's, bit for bit.
    assert_eq!(names.len(), SnapKind::ALL.len());
    let cases = file["snap"].as_array().expect("snap");
    assert!(cases.len() >= at_least, "{} cases", cases.len());
    let mut failures = Vec::new();
    for c in cases {
        let name = c["name"].as_str().unwrap();
        let kinds = c["kinds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| {
                1u32 << names
                    .iter()
                    .position(|n| *n == k.as_str().unwrap())
                    .unwrap()
            })
            .fold(0, |m, b| m | b);
        let from = (!c["from"].is_null()).then(|| pt(&c["from"]));
        let mut s = Store::new();
        // The definitions first: the inserts put after them are expanded as they come.
        if let Some(blocks) = file.get("blocks") {
            s.set_blocks_json(&blocks.to_string()).expect("blocks");
        }
        s.put_json(&c["entities"].to_string()).expect("entities");
        if let Some(layers) = c.get("layers") {
            s.set_layers_json(&layers.to_string()).expect("layers");
        }
        let got = s.snap_ex(
            pt(&c["p"]),
            num(&c["tol"]),
            kinds,
            from,
            &extras(&c["extras"]),
        );
        let want = &c["expect"];
        match (got, want.is_null()) {
            (None, true) => {}
            (Some(h), true) => failures.push(format!("{name}: {h:?}, beklenen yok")),
            (None, false) => failures.push(format!("{name}: yok, beklenen {want}")),
            (Some(h), false) => {
                let kind = names[h.kind as usize];
                let w = pt(&want["point"]);
                // A grid node is the decimal node's nearest double, bit for bit.
                let tol = if kind == "grid" { 0.0 } else { 1e-9 };
                if kind != want["kind"].as_str().unwrap()
                    || h.id != num(&want["id"])
                    || (h.point.x - w.x).abs() > tol
                    || (h.point.y - w.y).abs() > tol
                {
                    failures.push(format!(
                        "{name}: {kind} {:?} #{}, beklenen {want}",
                        h.point, h.id
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} cases differ:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

#[test]
fn extensions_and_directions_are_acquired_as_the_reference_says() {
    let file = fixture();
    for c in file["extensionsAt"].as_array().unwrap() {
        let name = c["name"].as_str().unwrap();
        let got = store(c).extensions_at(num(&c["id"]), pt(&c["at"]));
        let want = extensions(c["expect"].as_array().unwrap());
        assert_eq!(got.len(), want.len(), "{name}: {got:?}");
        for (g, w) in got.iter().zip(&want) {
            let close = |a: f64, b: f64| (a - b).abs() <= 1e-12;
            let same = match (g, w) {
                (Extension::Line { end, dir }, Extension::Line { end: e, dir: d }) => {
                    close(end.x, e.x) && close(end.y, e.y) && close(dir.x, d.x) && close(dir.y, d.y)
                }
                (
                    Extension::Arc { c, r, a0, sweep },
                    Extension::Arc {
                        c: c2,
                        r: r2,
                        a0: a2,
                        sweep: s2,
                    },
                ) => {
                    close(c.x, c2.x)
                        && close(c.y, c2.y)
                        && close(*r, *r2)
                        && close(*a0, *a2)
                        && close(*sweep, *s2)
                }
                _ => false,
            };
            assert!(same, "{name}: {g:?} ≠ {w:?}");
        }
    }
    for c in file["directionAt"].as_array().unwrap() {
        let name = c["name"].as_str().unwrap();
        let got = store(c).direction_at(pt(&c["p"]), num(&c["tol"]));
        match (got, c["expect"].is_null()) {
            (None, true) => {}
            (Some(u), false) => {
                let w = pt(&c["expect"]);
                assert!(
                    (u.x - w.x).abs() <= 1e-12 && (u.y - w.y).abs() <= 1e-12,
                    "{name}: {u:?} ≠ {w:?}"
                );
            }
            (got, _) => panic!("{name}: {got:?}, beklenen {}", c["expect"]),
        }
    }
}

#[test]
fn along_an_extension_as_the_reference_says() {
    let file = fixture();
    let one = |v: &Value| extensions(v.as_array().unwrap())[0];
    for c in file["extensionAlong"].as_array().unwrap() {
        let name = c["name"].as_str().unwrap();
        let got = one(&c["ext"]).along(pt(&c["p"]));
        match (got, c["expect"].as_f64()) {
            (None, None) => {}
            (Some(d), Some(w)) => assert!((d - w).abs() <= 1e-9, "{name}: {d} ≠ {w}"),
            (got, _) => panic!("{name}: {got:?}, beklenen {}", c["expect"]),
        }
    }
    for c in file["extensionAt"].as_array().unwrap() {
        let name = c["name"].as_str().unwrap();
        let got = one(&c["ext"]).at(num(&c["d"]));
        match (got, c["expect"].is_null()) {
            (None, true) => {}
            (Some(q), false) => {
                let w = pt(&c["expect"]);
                assert!(
                    (q.x - w.x).abs() <= 1e-9 && (q.y - w.y).abs() <= 1e-9,
                    "{name}: {q:?} ≠ {w:?}"
                );
            }
            (got, _) => panic!("{name}: {got:?}, beklenen {}", c["expect"]),
        }
    }
}

/// The candidates best first (docs/adr/0271), against `snap_coverage_cases.py`'s crowded corners; and on every
/// case of both files the first candidate is the snap.
#[test]
fn candidates_come_best_first_and_the_first_is_the_snap() {
    let file = fixture_named("coverage");
    let names: Vec<&str> = file["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k.as_str().unwrap())
        .collect();
    let mask = |c: &Value| {
        c["kinds"].as_array().unwrap().iter().fold(0u32, |m, k| {
            m | 1
                << names
                    .iter()
                    .position(|n| *n == k.as_str().unwrap())
                    .unwrap()
        })
    };
    let from = |c: &Value| (!c["from"].is_null()).then(|| pt(&c["from"]));
    for c in file["candidates"].as_array().unwrap() {
        let got = store(c).snap_candidates(
            pt(&c["p"]),
            num(&c["tol"]),
            mask(c),
            from(c),
            &extras(&c["extras"]),
        );
        let got: Vec<(String, f64, f64, f64)> = got
            .iter()
            .map(|h| {
                (
                    names[h.kind as usize].to_owned(),
                    h.point.x,
                    h.point.y,
                    h.id,
                )
            })
            .collect();
        let want: Vec<(String, f64, f64, f64)> = c["expect"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| {
                (
                    w["kind"].as_str().unwrap().to_owned(),
                    num(&w["point"][0]),
                    num(&w["point"][1]),
                    num(&w["id"]),
                )
            })
            .collect();
        // The kinds and objects exactly, the points within 1e-9 m (a nearest point is a projection).
        let same = got.len() == want.len()
            && got.iter().zip(&want).all(|(g, w)| {
                g.0 == w.0 && g.3 == w.3 && (g.1 - w.1).abs() <= 1e-9 && (g.2 - w.2).abs() <= 1e-9
            });
        assert!(same, "{}: {got:?}, beklenen {want:?}", c["name"]);
    }
    for other in [fixture(), file.clone()] {
        for c in other["snap"].as_array().unwrap() {
            let (p, tol, kinds, f, x) = (
                pt(&c["p"]),
                num(&c["tol"]),
                mask(c),
                from(c),
                extras(&c["extras"]),
            );
            let s = store(c);
            assert_eq!(
                s.snap_candidates(p, tol, kinds, f, &x).first().copied(),
                s.snap_ex(p, tol, kinds, f, &x),
                "{}",
                c["name"]
            );
        }
    }
}

/// Uzantı and Paralel are acquired on a block's pieces too (docs/adr/0274): at the turned room's corner the two
/// walls' lines beyond it, along the walls the insert turned.
#[test]
fn extensions_and_directions_are_acquired_on_a_block_s_pieces() {
    let file = fixture_named("blocks");
    let case = &file["snap"][0];
    let mut s = Store::new();
    s.set_blocks_json(&file["blocks"].to_string())
        .expect("blocks");
    s.put_json(&case["entities"].to_string()).expect("entities");
    let corner = pt(&case["expect"]["point"]);
    let got = s.extensions_at(1.0, corner);
    let (c, si) = (
        kentos_num::cos(30f64.to_radians()),
        kentos_num::sin(30f64.to_radians()),
    );
    // The room's walls at (6, 4) run west (to (0, 4)) and south (to (6, 0)); beyond the corner: east and north,
    // turned 30°.
    let want = [Vec2::new(c, si), Vec2::new(-si, c)];
    assert_eq!(got.len(), 2, "{got:?}");
    for w in want {
        assert!(
            got.iter().any(|e| matches!(e, Extension::Line { end, dir }
                if (end.x - corner.x).abs() < 1e-9 && (end.y - corner.y).abs() < 1e-9
                    && (dir.x - w.x).abs() < 1e-12 && (dir.y - w.y).abs() < 1e-12)),
            "{w:?} in {got:?}"
        );
    }
    // Paralel: the bottom wall's direction at its middle, its own way (west to east), turned 30°.
    let dir = s
        .direction_at(pt(&file["snap"][1]["expect"]["point"]), 0.1)
        .expect("the bottom wall");
    assert!(
        (dir.x - c).abs() < 1e-12 && (dir.y - si).abs() < 1e-12,
        "{dir:?}"
    );
}

#[test]
fn a_wall_cut_jamb_endpoint_names_its_live_visible_opening_without_changing_point_or_rank() {
    let mut s = Store::new();
    s.put_json(r#"[{"id":1,"layerId":"wall","kind":"wall","pts":[{"x":0,"y":0},{"x":10,"y":0}],"width":0.2,"justify":"center"},{"id":2,"layerId":"window","kind":"opening","at":4,"width":1,"form":"window","place":[{"x":3.5,"y":0.1},{"x":3.5,"y":-0.1},{"x":4.5,"y":0.1},{"x":4.5,"y":-0.1}],"frame":0.06}]"#).unwrap();
    s.set_hosts([(2., Some(1.))]);
    let endpoints = SnapKind::Endpoint.bit();
    for (x, y) in [(3.5, 0.1), (3.5, -0.1), (4.5, 0.1), (4.5, -0.1)] {
        let p = Vec2::new(x, y);
        let hit = s.snap(p, 0.001, endpoints, None).unwrap();
        assert_eq!((hit.id, hit.kind, hit.point), (2., SnapKind::Endpoint, p));
        let all = s.snap_candidates(p, 0.001, endpoints, None, &SnapExtras::default());
        assert_eq!(all, vec![hit]);
    }
    // The true wall end, frame's own corner, and ordinary line keep their ids.
    assert_eq!(
        s.snap(Vec2::new(0., 0.1), 0.001, endpoints, None)
            .unwrap()
            .id,
        1.
    );
    assert_eq!(
        s.snap(Vec2::new(3.56, 0.1), 0.001, endpoints, None)
            .unwrap()
            .id,
        2.
    );
    s.put_json(
        r#"[{"id":3,"layerId":"line","kind":"line","a":{"x":20,"y":0},"b":{"x":21,"y":0}}]"#,
    )
    .unwrap();
    assert_eq!(
        s.snap(Vec2::new(20., 0.), 0.001, endpoints, None)
            .unwrap()
            .id,
        3.
    );
    for flags in [
        r#"[{"id":"window","visible":false,"locked":false,"pickInterior":true}]"#,
        r#"[{"id":"window","visible":true,"locked":false,"pickInterior":true,"snapKinds":0}]"#,
    ] {
        s.set_layers_json(flags).unwrap();
        assert_ne!(
            s.snap(Vec2::new(3.5, 0.1), 0.001, endpoints, None)
                .map(|h| h.id),
            Some(2.)
        );
    }
    s.set_layers_json("[]").unwrap();
    // A coincident opening in a different wall does not own this wall's cut.
    s.set_hosts([(2., Some(99.))]);
    assert_ne!(
        s.snap(Vec2::new(3.5, 0.1), 0.001, endpoints, None)
            .map(|h| h.id),
        Some(1.)
    );
    s.set_hosts([(2., None)]);
    assert!(s.loose_openings().len() == 1);
}

#[test]
fn reference_candidates_preserve_coincident_owners_while_tab_cycle_stays_point_unique() {
    let mut s = Store::new();
    s.put_json(r#"[{"id":1,"layerId":"a","kind":"line","a":{"x":0,"y":0},"b":{"x":2,"y":0}},{"id":2,"layerId":"b","kind":"line","a":{"x":2,"y":0},"b":{"x":2,"y":2}}]"#).unwrap();
    let at = Vec2::new(2., 0.);
    let kinds = SnapKind::Endpoint.bit();
    let ordinary = s.snap_candidates(at, 0.01, kinds, None, &SnapExtras::default());
    assert_eq!(ordinary.len(), 1);
    let sources = s.snap_sources(at, 0.01, kinds, None, &SnapExtras::default());
    assert_eq!(
        sources.iter().map(|s| s.id).collect::<Vec<_>>(),
        vec![1., 2.]
    );
    assert_eq!(sources[0], ordinary[0]);
    assert!(sources.iter().all(|s| s.point == at));
    s.set_layers([(
        "a",
        kentos_geometry_core::store::LayerFlags {
            visible: false,
            locked: false,
            pick_interior: true,
            snap: u32::MAX,
        },
    )]);
    assert_eq!(
        s.snap_sources(at, 0.01, kinds, None, &SnapExtras::default())
            .iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
        vec![2.]
    );
}
