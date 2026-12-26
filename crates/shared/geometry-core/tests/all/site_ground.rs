//! The site ground's surface and earthwork against the shared cases (fixtures/arch/v1/site-ground.json): written in
//! exact fractions by scripts/fixtures/site_ground_cases.py, no KentOS code.

use kentos_geometry_core::geom::site_surface::Surface;
use kentos_geometry_core::geom::site_volume::{Triangle, Zone, earthwork};
use serde_json::Value;

fn cases() -> Value {
    serde_json::from_str(include_str!(
        "../../../../../fixtures/arch/v1/site-ground.json"
    ))
    .expect("JSON")
}

fn list(v: &Value) -> &[Value] {
    v.as_array().expect("a list")
}

fn n(v: &Value) -> f64 {
    v.as_f64().expect("a number")
}

fn place(v: &Value) -> [f64; 2] {
    [n(&v[0]), n(&v[1])]
}

fn near(a: f64, b: f64, what: &str) {
    assert!(
        (a - b).abs() <= 1e-9 * (1.0 + b.abs()),
        "{what}: {a}, not {b}"
    );
}

#[test]
fn a_ground_s_triangles_heights_and_sections_are_the_reference_s() {
    for c in list(&cases()["surfaces"]) {
        let name = c["name"].as_str().expect("a name");
        let points: Vec<[f64; 3]> = list(&c["points"])
            .iter()
            .map(|p| [n(&p[0]), n(&p[1]), n(&p[2])])
            .collect();
        let made = Surface::of(&points);
        if c["none"] == true {
            assert!(made.is_none(), "{name}");
            continue;
        }
        let s = made.unwrap_or_else(|| panic!("{name}: no surface"));
        let f = s.figures();
        assert_eq!(f.triangles as f64, n(&c["triangles"]), "{name}");
        near(f.area, n(&c["area"]), name);
        for h in list(&c["heights"]) {
            let at = place(&h["at"]);
            match (s.height(at[0], at[1]), h["z"].as_f64()) {
                (Some(z), Some(want)) => near(z, want, &format!("{name} at {at:?}")),
                (got, want) => assert_eq!(got, want, "{name} at {at:?}"),
            }
        }
        for line in list(&c["sections"]) {
            let got = s.section(place(&line["from"]), place(&line["to"]));
            let want = list(&line["places"]);
            assert_eq!(got.len(), want.len(), "{name}: the section's places");
            for (i, (g, w)) in got.iter().zip(want).enumerate() {
                let what = format!("{name}, place {i}");
                near(g.station, n(&w[0]), &what);
                assert_eq!(g.z.is_some(), !w[1].is_null(), "{what}");
                if let (Some(z), Some(want)) = (g.z, w[1].as_f64()) {
                    near(z, want, &what);
                }
                // A hull is convex: the line is off the surface only before its first height and after its last.
                let off = i > 0 && (w[1].is_null() || want[i - 1][1].is_null());
                assert_eq!(g.gap, off, "{what}");
            }
        }
    }
}

/// A fraction written as "p/q" or "p".
fn frac(v: &Value) -> f64 {
    let s = v.as_str().expect("a fraction");
    match s.split_once('/') {
        Some((p, q)) => p.parse::<f64>().expect("p") / q.parse::<f64>().expect("q"),
        None => s.parse().expect("an integer"),
    }
}

fn ring(v: &Value) -> Vec<[f64; 2]> {
    list(v).iter().map(|p| [frac(&p[0]), frac(&p[1])]).collect()
}

fn triangles(v: &Value) -> Vec<Triangle> {
    list(v)
        .iter()
        .map(|t| [0, 1, 2].map(|i| [0, 1, 2].map(|k| frac(&t[i][k]))))
        .collect()
}

#[test]
fn a_garden_s_earthwork_is_the_reference_s() {
    for c in list(&cases()["volumes"]) {
        let name = c["name"].as_str().expect("a name");
        let zone = Zone {
            outer: ring(&c["outer"]),
            holes: list(&c["holes"]).iter().map(ring).collect(),
        };
        // Whichever way its rings turn.
        let turned = Zone {
            outer: zone.outer.iter().rev().copied().collect(),
            holes: zone.holes.clone(),
        };
        for zone in [zone, turned] {
            let got = earthwork(
                &triangles(&c["graded"]),
                &triangles(&c["natural"]),
                &zone,
            );
            near(got.cut, n(&c["cut"]), &format!("{name}: cut"));
            near(got.fill, n(&c["fill"]), &format!("{name}: fill"));
            near(got.covered, n(&c["covered"]), &format!("{name}: covered"));
        }
    }
}

/// At a projected plan's coordinates the numbers keep their digits.
#[test]
fn the_earthwork_keeps_its_digits_far_from_the_origin() {
    let (x0, y0) = (487_000.0, 4_430_000.0);
    let square = |z: &dyn Fn(f64) -> f64| -> Vec<Triangle> {
        let c = |x: f64, y: f64| [x0 + x, y0 + y, z(x)];
        let (a, b, d, e) = (c(0.0, 0.0), c(10.0, 0.0), c(10.0, 10.0), c(0.0, 10.0));
        vec![[a, b, d], [a, d, e]]
    };
    // d = x − 5; the zone x 3…9, y 2…6: cut over 3…5 (2 · 4 = 8 m³), fill over 5…9 (8 · 4 = 32 m³).
    let zone = Zone {
        outer: [[3.0, 2.0], [9.0, 2.0], [9.0, 6.0], [3.0, 6.0]]
            .map(|p| [x0 + p[0], y0 + p[1]])
            .to_vec(),
        holes: Vec::new(),
    };
    let v = earthwork(&square(&|x| 95.0 + x), &square(&|_| 100.0), &zone);
    near(v.cut, 8.0, "cut");
    near(v.fill, 32.0, "fill");
    near(v.covered, 24.0, "covered");
}
