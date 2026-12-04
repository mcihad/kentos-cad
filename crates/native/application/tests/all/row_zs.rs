//! An object as a table's row (a GeoPackage's, a data layer's, a CSV's WKT: docs/adr/0522) keeps its Zs (docs/adr/9407
//! decision 28): a circle's, an arc's and an ellipse's positions lie in its plane, a spline's and a NURBS curve's at the
//! curve's Z there. An object without Z gives positions without one, as before.

use kentos_commands::Entity;
use kentos_data::geom::{Curve, Geometry};
use kentos_native_application::geopackage::geometry_of;
use serde_json::{Value, json};

fn object(kind: &str, mut fields: Value) -> Entity {
    fields["kind"] = json!(kind);
    fields["id"] = json!(1);
    fields["layerId"] = json!("0");
    fields["attrs"] = json!({});
    serde_json::from_value(fields).expect("an object")
}

/// Every position's Z, in order.
fn zs(g: &Geometry) -> Vec<Option<f64>> {
    fn curve(c: &Curve, out: &mut Vec<Option<f64>>) {
        match c {
            Curve::Line(p) | Curve::Arc(p) => out.extend(p.iter().map(|c| c.z)),
            Curve::Compound(parts) => parts.iter().for_each(|c| curve(c, out)),
        }
    }
    let mut out = Vec::new();
    match g {
        Geometry::Point(p) => out.extend(p.iter().map(|c| c.z)),
        Geometry::MultiPoint(ps) => out.extend(ps.iter().map(|c| c.z)),
        Geometry::Curve(c) => curve(c, &mut out),
        Geometry::Polygon(r) | Geometry::MultiCurve(r) => r.iter().for_each(|c| curve(c, &mut out)),
        Geometry::MultiPolygon(ps) => ps.iter().flatten().for_each(|c| curve(c, &mut out)),
        Geometry::Collection(gs) => gs.iter().for_each(|g| out.extend(zs(g))),
    }
    out
}

fn row(e: &Entity) -> Geometry {
    geometry_of(e).expect("a row").expect("a geometry").0
}

#[test]
fn a_circles_an_arcs_and_an_ellipses_positions_lie_in_its_plane() {
    let c = json!({ "x": 500_000.0, "y": 4_400_000.0 });
    let planes = [
        object("circle", json!({ "c": c, "r": 5.0, "z": 1043.25 })),
        object(
            "arc",
            json!({ "c": c, "r": 5.0, "a0": 0.25, "a1": 2.0, "z": 1043.25 }),
        ),
        object(
            "ellipse",
            json!({ "c": c, "major": { "x": 8.0, "y": 0.0 }, "ratio": 0.5, "t0": 0.0, "t1": std::f64::consts::TAU, "z": 1043.25 }),
        ),
        object(
            "ellipse",
            json!({ "c": c, "major": { "x": 8.0, "y": 0.0 }, "ratio": 0.5, "t0": 0.5, "t1": 2.5, "z": 1043.25 }),
        ),
    ];
    for e in &planes {
        let at = zs(&row(e));
        assert!(at.len() >= 3, "{e:?}: {at:?}");
        assert!(at.iter().all(|z| *z == Some(1043.25)), "{e:?}: {at:?}");
        // The same object without its plane: no Z, as before.
        let mut flat = e.clone();
        *flat.plane_z_mut().expect("a plane") = None;
        assert!(zs(&row(&flat)).iter().all(Option::is_none), "{flat:?}");
    }
}

#[test]
fn a_splines_and_a_nurbs_curves_positions_are_at_the_curves_z_there() {
    let p = |x: f64, y: f64, z: f64| json!({ "x": 500_000.0 + x, "y": 4_400_000.0 + y, "z": z });
    let ring = object(
        "spline",
        json!({ "pts": [p(0.0, 0.0, 10.0), p(20.0, 0.0, 11.0), p(20.0, 20.0, 12.0), p(0.0, 20.0, 13.0)], "closed": true }),
    );
    let open = object(
        "spline",
        json!({ "pts": [p(0.0, 0.0, 10.0), p(20.0, 5.0, 11.0), p(40.0, 0.0, 12.0)], "closed": false }),
    );
    let nurbs = object(
        "nurbs",
        json!({
            "degree": 2,
            "ctrl": [p(0.0, 0.0, 10.0), p(10.0, 10.0, 14.0), p(20.0, 0.0, 12.0)],
            "knots": [0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            "closed": false,
            "periodic": false,
        }),
    );
    for (e, first) in [(&ring, 10.0), (&open, 10.0), (&nurbs, 10.0)] {
        let at = zs(&row(e));
        assert!(at.len() >= 3, "{e:?}: {at:?}");
        // Every position has the curve's Z, the first the first point's (a fit point's own, a clamped curve's end).
        assert!(at.iter().all(Option::is_some), "{e:?}: {at:?}");
        assert_eq!(at[0], Some(first), "{e:?}");
    }
    // The open spline passes its middle fit point at its Z.
    let Geometry::Curve(Curve::Line(line)) = row(&open) else {
        panic!("a line")
    };
    let middle = line
        .iter()
        .find(|c| c.x == 500_020.0 && c.y == 4_400_005.0)
        .expect("the middle fit point");
    assert_eq!(middle.z, Some(11.0));
}
