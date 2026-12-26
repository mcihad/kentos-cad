//! The transverse Mercator projection and a drawing's place against PROJ (`fixtures/geodesy/v1/tm-forward.json` and
//! `tm-place.json`, written by `scripts/fixtures/tm_cases.py` from PROJ's `tmerc` and its factors; docs/adr/0165 §3,
//! 0721 §3): grid points within a micrometre, latitudes and longitudes within 1e-11 degrees.

use kentos_geometry_core::Vec2;
use kentos_geometry_core::crs::{Plane, System};
use kentos_geometry_core::geodesy::{Tm, tm_forward, tm_inverse};
use kentos_num::maximum;
use serde_json::Value;

const CASES: &str = include_str!("../../../../../fixtures/geodesy/v1/tm-forward.json");

fn tm(v: &Value) -> Tm {
    let f = |k: &str| v[k].as_f64().unwrap_or(f64::NAN);
    Tm {
        central_meridian: f("centralMeridian"),
        scale_factor: f("scaleFactor"),
        false_easting: f("falseEasting"),
        false_northing: f("falseNorthing"),
        semi_major: f("semiMajor"),
        inverse_flattening: f("inverseFlattening"),
    }
}

#[test]
fn every_case_lands_where_proj_puts_it() {
    let file: Value = serde_json::from_str(CASES).expect("the cases are JSON");
    assert_eq!(file["format"], "kentos.tm-forward-cases");
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() >= 80);
    let mut off = Vec::new();
    for c in cases {
        let (lat, lon) = (
            c["lat"].as_f64().unwrap_or(0.0),
            c["lon"].as_f64().unwrap_or(0.0),
        );
        let want = (
            c["east"].as_f64().unwrap_or(0.0),
            c["north"].as_f64().unwrap_or(0.0),
        );
        let got = tm_forward(&tm(&c["tm"]), lat, lon).expect("a point");
        let far = maximum((got.x - want.0).abs(), (got.y - want.1).abs());
        if far > 1e-6 {
            off.push(format!("{} {lat},{lon}: {far:e} m", c["grid"]));
        }
        // And back, within the point's own last digits.
        let back = tm_inverse(&tm(&c["tm"]), want.0, want.1).expect("back");
        let far = maximum((back.0 - lat).abs(), (back.1 - lon).abs());
        if far > 1e-11 {
            off.push(format!("{} {lat},{lon} back: {far:e}°", c["grid"]));
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// Latitude, longitude and true north of a drawing's points, on the registry's zones, a grid of another origin and local
/// planes laid on a grid. True north is read from the meridian's points 1e-4° away, so within 1e-8 radians.
#[test]
fn a_drawing_s_place_and_true_north_are_proj_s() {
    let file: Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/geodesy/v1/tm-place.json"
    ))
    .expect("the cases are JSON");
    assert_eq!(file["format"], "kentos.tm-place-cases");
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() >= 30);
    for c in cases {
        let f = |v: &Value, k: &str| v[k].as_f64().expect("a number");
        let l = &c["plane"];
        let plane = match l["kind"].as_str() {
            None => None,
            Some("similarity") => Some(Plane::Similarity {
                east: f(l, "east"),
                north: f(l, "north"),
                rotation: f(l, "rotation"),
                scale: f(l, "scale"),
            }),
            Some(_) => Some(Plane::Affine {
                a: f(l, "a"),
                b: f(l, "b"),
                c: f(l, "c"),
                d: f(l, "d"),
                e: f(l, "e"),
                f: f(l, "f"),
            }),
        };
        let system = System {
            tm: tm(&c["tm"]),
            latitude_of_origin: f(c, "latitudeOfOrigin"),
            plane,
        };
        let at = Vec2::new(f(c, "x"), f(c, "y"));
        let (lat, lon) = system.geographic_of(at).expect("a place");
        let far = maximum((lat - f(c, "lat")).abs(), (lon - f(c, "lon")).abs());
        assert!(far < 1e-11, "{}: {at:?} {far:e}°", c["name"]);
        let north = system.true_north(at).expect("true north");
        assert!(
            (north - f(c, "trueNorth")).abs() < 1e-8,
            "{}: {at:?} {north} {}",
            c["name"],
            c["trueNorth"]
        );
    }
}
