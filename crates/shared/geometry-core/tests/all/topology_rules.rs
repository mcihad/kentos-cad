//! The audit's topology rules (`ops::topology_rules`) against the independent reference in
//! `fixtures/topology-rules/v1/cases.json` (`scripts/fixtures/topology_rules_cases.py`, no KentOS code): the findings
//! (problem, objects, place, area) of its cases whose rules are the audit's.

use kentos_geometry_core::api::json::{FromJson, Json};
use kentos_geometry_core::coords::Coords;
use kentos_geometry_core::entity::{Entity, Shape};
use kentos_geometry_core::ops::topology_rules::{Kind, Objects, Rule, check};
use kentos_geometry_core::vec2::Vec2;
use serde_json::Value;

fn cases() -> Value {
    let path = format!(
        "{}/../../../fixtures/topology-rules/v1/cases.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture file"))
        .expect("fixture JSON");
    assert_eq!(file["format"], "kentos.topology-rule-cases");
    file
}

fn close(got: f64, want: f64, rel: f64) -> bool {
    (got - want).abs() <= rel * if want.abs() > 1.0 { want.abs() } else { 1.0 }
}

/// A case's rules; none when one of them is not the audit's.
fn rules(c: &Value) -> Option<Vec<Rule>> {
    c["rules"]
        .as_array()
        .expect("rules")
        .iter()
        .map(|r| {
            let kind = match r["kind"].as_str().expect("a kind") {
                "mustBeValid" => Kind::MustBeValid,
                "mustNotOverlap" => Kind::MustNotOverlap,
                "mustNotHaveGaps" => Kind::MustNotHaveGaps,
                _ => return None,
            };
            let layer = r["layer"].as_str().expect("a layer").to_owned();
            Some(Rule { kind, layer })
        })
        .collect()
}

fn shape(v: &Value) -> Shape {
    let json = Json::parse(&v.to_string()).expect("JSON");
    Entity::from_json(&json).expect("an entity").shape
}

#[test]
fn the_rules_find_what_the_reference_finds() {
    let file = cases();
    let mut asked = 0;
    for c in file["cases"].as_array().expect("cases") {
        let Some(rules) = rules(c) else { continue };
        asked += 1;
        let id = c["id"].as_str().expect("id");
        let list = c["objects"].as_array().expect("objects");
        let shapes: Vec<Shape> = list.iter().map(|o| shape(&o["shape"])).collect();
        let layers: Vec<String> = list
            .iter()
            .map(|o| o["layer"].as_str().expect("a layer").to_owned())
            .collect();
        let objects = Objects {
            shapes: &shapes,
            layers: &layers,
        };
        let tolerance = c["tolerance"].as_f64().expect("a tolerance");
        let found = check(&objects, &rules, tolerance, &|| false).expect("not stopped");
        let want = c["findings"].as_array().expect("findings");
        assert_eq!(found.len(), want.len(), "{id}: {found:?}");
        for (k, (g, w)) in found.iter().zip(want).enumerate() {
            let name = format!("{id} #{k}");
            assert_eq!(c["rules"][g.rule]["id"], w["rule"], "{name}: the rule");
            assert_eq!(g.problem, w["problem"], "{name}: the problem");
            let objects: Vec<usize> = serde_json::from_value(w["objects"].clone()).expect("places");
            assert_eq!(g.objects, objects, "{name}: the objects");
            for (got, axis) in [(g.at.x, "x"), (g.at.y, "y")] {
                let want = w["at"][axis].as_f64().expect("a place");
                assert!(
                    (got - want).abs() <= 1e-6,
                    "{name}: {:?} ≠ {}",
                    g.at,
                    w["at"]
                );
            }
            match w["measure"].as_f64() {
                Some(m) => {
                    assert_eq!(w["measureKind"], "area", "{name}");
                    let got = g.area.unwrap_or(f64::NAN);
                    assert!(close(got, m, 1e-6), "{name}: {got}, the reference's {m}");
                }
                None => assert_eq!(g.area, None, "{name}"),
            }
        }
    }
    assert_eq!(asked, 7);
}

#[test]
fn a_stopped_check_answers_nothing() {
    let objects = Objects {
        shapes: &[],
        layers: &[],
    };
    assert_eq!(check(&objects, &[], 0.001, &|| true), None);
}

/// How long the rules take over a 100 × 100 block of parcels (10 000 areas, a
/// few overlapping, one missing, one with an extra vertex), release build:
/// `cargo test --release -p kentos-geometry-core --test all topology_rules::timing -- --ignored --nocapture`.
#[test]
#[ignore]
fn timing() {
    let (e0, n0) = (487_000.0, 4_420_000.0);
    // The block's side; `KENTOS_PERF_GRID=316` for about 100 000 parcels.
    let n: i32 = std::env::var("KENTOS_PERF_GRID")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100);
    let mut shapes = Vec::new();
    for i in 0..n {
        for j in 0..n {
            if (i, j) == (50, 50) {
                continue;
            }
            let (x, y) = (e0 + f64::from(i) * 20.0, n0 + f64::from(j) * 20.0);
            let grow = if (i + j) % 997 == 0 { 0.3 } else { 0.0 };
            let mut pts = vec![
                Vec2::new(x, y),
                Vec2::new(x + 20.0 + grow, y),
                Vec2::new(x + 20.0 + grow, y + 20.0),
                Vec2::new(x, y + 20.0),
            ];
            if (i, j) == (10, 10) {
                pts.insert(2, Vec2::new(x + 20.0, y + 7.0));
            }
            shapes.push(Shape::Polygon {
                pts: Coords::plane(pts),
                bulges: None,
                holes: None,
                parts: None,
            });
        }
    }
    let layers = vec!["parsel".to_owned(); shapes.len()];
    let objects = Objects {
        shapes: &shapes,
        layers: &layers,
    };
    for kind in [
        Kind::MustNotOverlap,
        Kind::MustNotHaveGaps,
        Kind::MustBeValid,
    ] {
        let rules = [Rule {
            kind,
            layer: "parsel".into(),
        }];
        let t0 = std::time::Instant::now();
        let found = check(&objects, &rules, 0.001, &|| false).expect("not stopped");
        println!(
            "{:<18} {:>6} bulgu  {:.3} s",
            format!("{kind:?}"),
            found.len(),
            t0.elapsed().as_secs_f64()
        );
    }
}
