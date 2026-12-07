//! The Zs an operation gives the vertices it keeps and makes (docs/adr/9407 §3) against the independent reference in
//! `fixtures/geometry/v1/xyz/operations.json` (`scripts/fixtures/xyz_cases.py`: exact fractions, no KentOS code):
//! Yönü çevir, Taşı, aynala, Ölçekle, köşe ekle and sil, Sadeleştir, Patlat, Kır, Buda, Parçala, Pah and köşe
//! yuvarla, the area operations, Uzat, Uzat-kısalt, Ötele, Birleştir, tutamaç and Esnet, köşe ortaklığı, Bitişik
//! alan, Sürdür, Biçim değiştir and Kenarı kaydır, Toplu alan, Çizginin parçası and Rotayı kalibre et, an object with
//! a missing Z, an XY one, a level one, and the same far out on TM coordinates.
//!
//! A vertex the operation keeps has its own Z, the same number. A vertex it makes lies on its edge in space: its Z is
//! the reference's within 10⁻⁹ m (`SAME_PLACE`) and the edge's slope times how far the vertex is from the reference's
//! place in plan (an intersection found within a few units in the last place moves along the edge).

use kentos_geometry_core::Vec2;
use kentos_geometry_core::api::json::{FromJson, Json};
use kentos_geometry_core::coords::Coords;
use kentos_geometry_core::entity::{Entity, Shape};
use kentos_geometry_core::geom::intersect::Edge;
use kentos_geometry_core::geom::region::{
    intersect_areas, split_area, subtract_areas, union_areas,
};
use kentos_geometry_core::geometry::Bounds;
use kentos_geometry_core::ops::adjoin::junctions;
use kentos_geometry_core::ops::areas::{
    area_of_entity, areas_of_entity, line_source, polygon_of_area,
};
use kentos_geometry_core::ops::breaking::break_entity;
use kentos_geometry_core::ops::continuation::continue_path;
use kentos_geometry_core::ops::convert::paths::substring;
use kentos_geometry_core::ops::curve_cuts::{Cut, Geometry};
use kentos_geometry_core::ops::edge_shift::shifted;
use kentos_geometry_core::ops::explode::explode_entity;
use kentos_geometry_core::ops::fillet::{CornerOp, corner_in_path};
use kentos_geometry_core::ops::fillet_curves::fillet;
use kentos_geometry_core::ops::grips::move_grip;
use kentos_geometry_core::ops::join::{join_entities, simplest};
use kentos_geometry_core::ops::lengthen::{Change, lengthen};
use kentos_geometry_core::ops::lrs::{CalibrateRules, Mark, Route, RoutePart, calibrate};
use kentos_geometry_core::ops::offset::offset_entity;
use kentos_geometry_core::ops::polygonize::polygonize;
use kentos_geometry_core::ops::reshape::{reverse, simplify};
use kentos_geometry_core::ops::reshape_by::reshape;
use kentos_geometry_core::ops::split::{split_by_length, split_equal};
use kentos_geometry_core::ops::stretch::stretch_entity;
use kentos_geometry_core::ops::topology_edit::{self, Neighbour};
use kentos_geometry_core::ops::transform::transform_shape;
use kentos_geometry_core::ops::trim::{extend_entity, trim_entity};
use kentos_geometry_core::ops::vertex::{insert_vertex, remove_vertex};
use kentos_geometry_core::text::Font;
use kentos_num::hypot;
use kentos_num::tol::{SAME_PLACE, TOUCH};
use serde_json::Value;

fn pt(v: &Value) -> Vec2 {
    Vec2::new(v[0].as_f64().expect("east"), v[1].as_f64().expect("north"))
}

fn number(v: &Value, name: &str) -> f64 {
    v[name].as_f64().unwrap_or_else(|| panic!("{name}"))
}

/// The case's object: a line with its ends' Zs, a polyline or an area with its vertices' (one level, held once).
fn shape_of(v: &Value) -> Shape {
    if v["kind"] == "line" {
        return Shape::Line {
            a: pt(&v["a"]),
            b: pt(&v["b"]),
            za: v["za"].as_f64(),
            zb: v["zb"].as_f64(),
        };
    }
    let xy: Vec<Vec2> = v["pts"].as_array().expect("pts").iter().map(pt).collect();
    let pts = match v["level"].as_f64() {
        Some(z) => Coords::level(xy, z).expect("a level"),
        None => {
            let zs = v["zs"]
                .as_array()
                .map(|zs| zs.iter().map(Value::as_f64).collect());
            Coords::read(xy, zs).expect("one Z per vertex")
        }
    };
    let bulges = v["bulges"]
        .as_array()
        .map(|b| b.iter().map(|b| b.as_f64().expect("a bulge")).collect());
    if v["kind"] == "polygon" {
        Shape::Polygon {
            pts,
            bulges,
            holes: None,
            parts: None,
        }
    } else {
        Shape::Polyline {
            pts,
            bulges,
            holes: None,
            parts: None,
            closed: v["closed"].as_bool().unwrap_or(false),
            widths: None,
        }
    }
}

fn pieces(cut: Cut) -> Result<Vec<Shape>, String> {
    match cut {
        Cut::Pieces(p) => Ok(p.into_iter().map(|e| e.shape).collect()),
        Cut::Error(why) => Err(why),
    }
}

fn one(g: Geometry) -> Result<Vec<Shape>, String> {
    match g {
        Geometry::Ok(e) => Ok(vec![e.shape]),
        Geometry::Error(why) => Err(why),
    }
}

/// The case's operation on its object: the pieces it gives.
fn run(op: &Value, shape: Shape) -> Result<Vec<Shape>, String> {
    let e = Entity::new(shape.clone());
    let at = |name: &str| pt(&op[name]);
    let index = |name: &str| op[name].as_u64().expect("an index") as usize;
    let areas = |list: Vec<kentos_geometry_core::geom::arrangement::Area>| {
        list.iter().map(|a| polygon_of_area(a).shape).collect()
    };
    match op["kind"].as_str().expect("an operation") {
        // The first area is the subject: a crossing takes its edge's Z.
        kind @ ("union" | "subtract" | "intersect") => {
            let (a, b) = (
                areas_of_entity(&shape),
                areas_of_entity(&shape_of(&op["with"])),
            );
            Ok(areas(match kind {
                "union" => union_areas(&[a, b].concat()),
                "intersect" => intersect_areas(&[a, b].concat()),
                _ => subtract_areas(&a, &b),
            }))
        }
        "split-area" => {
            let a = area_of_entity(&shape).ok_or("not an area")?;
            let cut = line_source(&[Entity::new(shape_of(&op["line"]))]);
            Ok(areas(split_area(&a, &cut)))
        }
        "reverse" => Ok(vec![reverse(&e).ok_or("no direction")?.shape]),
        // Birleştir as the command does it: the chains, each in its simplest kind.
        "join" => {
            let others = op["others"]
                .as_array()
                .expect("others")
                .iter()
                .map(shape_of);
            let members: Vec<Shape> = std::iter::once(shape.clone()).chain(others).collect();
            let list: Vec<Entity> = members
                .iter()
                .enumerate()
                .map(|(k, m)| Entity {
                    shape: m.clone(),
                    rest: vec![("id".to_owned(), Json::Num(k as f64))],
                })
                .collect();
            let tolerance = number(op, "tolerance");
            let joined = join_entities(&list, tolerance)?;
            Ok(joined
                .groups
                .iter()
                .map(|g| simplest(&g.geometry.shape, &members, tolerance))
                .collect())
        }
        "offset" => one(offset_entity(&shape, number(op, "distance"), at("through"))),
        "transform" => {
            let m: Vec<f64> = op["m"]
                .as_array()
                .expect("an affine")
                .iter()
                .map(|k| k.as_f64().expect("a number"))
                .collect();
            let m: [f64; 6] = m.try_into().expect("six numbers");
            Ok(vec![transform_shape(&shape, &m)])
        }
        "insert" => one(insert_vertex(&shape, index("edge"), at("at"))?),
        "remove" => one(remove_vertex(&shape, index("index"))),
        "simplify" => Ok(vec![
            simplify(&e, number(op, "tolerance"))
                .ok_or("not simplified")?
                .entity
                .shape,
        ]),
        "explode" => pieces(explode_entity(&shape, "", Font::DEFAULT)),
        "break" => pieces(break_entity(&e, at("p1"), at("p2"))),
        "trim" | "extend" => {
            let b = &op["boundary"];
            let edge = Edge::Seg {
                a: pt(&b[0]),
                b: pt(&b[1]),
            };
            if op["kind"] == "extend" {
                return one(extend_entity(&e, at("pick"), &[edge]));
            }
            pieces(trim_entity(&e, at("pick"), &[edge]))
        }
        "lengthen" => {
            let change = match op["total"].as_f64() {
                Some(total) => Change::Total(total),
                None => Change::Delta(number(op, "delta")),
            };
            let at_end = op["atEnd"].as_bool().expect("which end");
            match lengthen(&e, at_end, change) {
                Ok(done) => Ok(vec![done.entity.shape]),
                Err(why) => Err(why.message().into()),
            }
        }
        "split" => {
            let got = match op["parts"].as_f64() {
                Some(n) => split_equal(&e, n),
                None => split_by_length(&e, number(op, "length"), false),
            };
            Ok(got
                .ok_or("not split")?
                .into_iter()
                .map(|e| e.shape)
                .collect())
        }
        "chamfer" => one(corner_in_path(
            &shape,
            index("index"),
            &CornerOp::Chamfer(number(op, "d1"), number(op, "d2")),
        )?),
        "fillet" => one(corner_in_path(
            &shape,
            index("index"),
            &CornerOp::Radius(number(op, "radius")),
        )?),
        "fillet-lines" => {
            let done = fillet(
                &shape,
                at("pick1"),
                &shape_of(&op["second"]),
                at("pick2"),
                number(op, "radius"),
            )?;
            Ok([Some(done.first), Some(done.second), done.arc]
                .into_iter()
                .flatten()
                .collect())
        }
        // A plane grip: the vertices, then the edges' middles.
        "grip" => Ok(vec![
            move_grip(&e, index("index"), at("to"))
                .ok_or("no such grip")?
                .shape,
        ]),
        "stretch" => {
            let (lo, hi) = (pt(&op["window"][0]), pt(&op["window"][1]));
            let window = Bounds {
                min_x: lo.x,
                min_y: lo.y,
                max_x: hi.x,
                max_y: hi.y,
            };
            let by = at("by");
            Ok(vec![
                stretch_entity(&e, &window, by.x, by.y)
                    .ok_or("nothing in the window")?
                    .shape,
            ])
        }
        // Köşe ortaklığı: the object a neighbour of an edited one, put right with the edit's changes.
        "topology" => {
            let changes: Vec<topology_edit::Change> =
                FromJson::from_json(&Json::parse(&op["changes"].to_string())?)?;
            let neighbour = Neighbour {
                shape,
                locked: false,
            };
            Ok(topology_edit::apply(&[neighbour], &changes, false)
                .edited
                .into_iter()
                .map(|(_, s)| s)
                .collect())
        }
        // Bitişik alan with Topoloji: the object the new area's neighbour; the neighbour given the new area's
        // corners on its edges, then the new area's parts given the neighbour's on theirs.
        "adjoin" => {
            let areas = areas_of_entity(&shape_of(&op["area"]));
            let neighbour = Neighbour {
                shape,
                locked: false,
            };
            let joined = junctions(&areas, &[neighbour], false);
            let mut out: Vec<Shape> = joined.edited.into_iter().map(|(_, s)| s).collect();
            out.extend(joined.areas.iter().map(|a| polygon_of_area(a).shape));
            Ok(out)
        }
        // Sürdür: the object continued from an end by a drawn path, its first point the end.
        "continue" => {
            let drawn: Vec<Vec2> = op["drawn"]
                .as_array()
                .expect("drawn")
                .iter()
                .map(pt)
                .collect();
            let from_first = op["fromFirst"].as_bool().expect("which end");
            Ok(vec![
                continue_path(&shape, from_first, &Coords::plane(drawn), &[])
                    .ok_or("not continued")?,
            ])
        }
        // Biçim değiştir: the object reshaped by a sketched line, drawn in plan.
        "reshape" => {
            let sketch: Vec<Vec2> = op["sketch"]
                .as_array()
                .expect("a sketch")
                .iter()
                .map(pt)
                .collect();
            Ok(vec![
                reshape(&shape, &Coords::plane(sketch)).map_err(|why| format!("{why:?}"))?,
            ])
        }
        // Kenarı kaydır: an edge of a ring moved along its normal, away from the inside.
        "edge-shift" => Ok(vec![shifted(
            &shape,
            index("ring"),
            index("edge"),
            number(op, "distance"),
        )?]),
        // Toplu alan: the object and the others the line work, each region an area.
        "polygonize" => {
            let others = op["others"]
                .as_array()
                .expect("others")
                .iter()
                .map(shape_of);
            let lines: Vec<Entity> = std::iter::once(shape.clone())
                .chain(others)
                .map(Entity::new)
                .collect();
            Ok(polygonize(&lines, &[], false)
                .regions
                .iter()
                .map(|r| polygon_of_area(&r.area).shape)
                .collect())
        }
        // Çizginin parçası: the object from `from` to `to` along it.
        "substring" => Ok(vec![
            substring(&shape, None, number(op, "from"), number(op, "to"))
                .ok_or("no piece")?
                .shape,
        ]),
        // Rotayı kalibre et: the object one part of a route without measures, vertices put where the marks fall.
        "calibrate" => {
            let Shape::Polyline { pts, .. } = &shape else {
                return Err("not a path".into());
            };
            let route = Route {
                parts: vec![RoutePart {
                    pts: pts.clone(),
                    bulges: None,
                    ms: vec![None; pts.len()],
                }],
            };
            let marks: Vec<Mark> = op["marks"]
                .as_array()
                .expect("marks")
                .iter()
                .map(|m| Mark {
                    p: pt(m),
                    m: m[2].as_f64().expect("a measure"),
                })
                .collect();
            let rules = CalibrateRules {
                radius: 1.0,
                before: Some(true),
                after: Some(true),
                ignore_gaps: Some(true),
                split: Some(true),
            };
            let done = calibrate(&route, &marks, &rules).map_err(|(why, _)| format!("{why:?}"))?;
            Ok(done
                .parts
                .into_iter()
                .map(|q| Shape::Polyline {
                    pts: q.pts,
                    bulges: q.bulges,
                    holes: None,
                    parts: None,
                    closed: false,
                    widths: None,
                })
                .collect())
        }
        other => panic!("an operation the harness does not know: {other}"),
    }
}

/// A piece's kind and its vertices with their Zs (an arc has none).
fn vertices(s: &Shape) -> (&'static str, Vec<(Vec2, Option<f64>)>) {
    match s {
        Shape::Line { a, b, za, zb } => ("line", vec![(*a, *za), (*b, *zb)]),
        Shape::Polyline { pts, .. } => ("polyline", pts.with_z().collect()),
        Shape::Polygon { pts, .. } => ("polygon", pts.with_z().collect()),
        Shape::Arc { .. } => ("arc", Vec::new()),
        _ => ("another kind", Vec::new()),
    }
}

/// What is wrong with a vertex against the reference's `[x, y, z, slope]`, if anything.
fn wrong(got: (Vec2, Option<f64>), want: &Value) -> Option<String> {
    let place = pt(want);
    let off = hypot(got.0.x - place.x, got.0.y - place.y);
    if off.is_nan() || off > TOUCH.metres() {
        return Some(format!(
            "({}, {}) is {off} m from ({}, {})",
            got.0.x, got.0.y, place.x, place.y
        ));
    }
    let z = want[2].as_f64();
    match (got.1, z, want[3].as_f64()) {
        // Kept: its own Z, the same number; none stays none.
        (got, z, None) if got.map(f64::to_bits) == z.map(f64::to_bits) => None,
        (Some(got), Some(z), Some(slope))
            if (got - z).abs() <= SAME_PLACE.metres() + slope * off =>
        {
            None
        }
        (got, z, _) => Some(format!("Z {got:?}, the reference's {z:?}")),
    }
}

#[test]
fn every_operation_gives_its_vertices_the_reference_s_zs() {
    let path = format!(
        "{}/../../../fixtures/geometry/v1/xyz/operations.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("the cases")).expect("JSON");
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() >= 20, "{} cases", cases.len());
    let mut bad = Vec::new();
    for c in cases {
        let id = c["id"].as_str().expect("an id");
        let got = match run(&c["op"], shape_of(&c["shape"])) {
            Ok(got) => got,
            Err(why) => {
                bad.push(format!("{id}: refused: {why}"));
                continue;
            }
        };
        let want = c["pieces"].as_array().expect("pieces");
        if got.len() != want.len() {
            bad.push(format!(
                "{id}: {} pieces, the reference's {}",
                got.len(),
                want.len()
            ));
            continue;
        }
        for (k, (g, w)) in got.iter().zip(want).enumerate() {
            let (kind, mut vs) = vertices(g);
            let wv = w["vertices"].as_array().expect("vertices");
            // An area operation's ring starts where its tracing did: read from the vertex at the reference's first.
            if w["cyclic"] == true
                && let Some(first) = wv.first()
            {
                let at = pt(first);
                let off = |v: &(Vec2, Option<f64>)| hypot(v.0.x - at.x, v.0.y - at.y);
                if let Some(start) =
                    (0..vs.len()).min_by(|&i, &j| off(&vs[i]).total_cmp(&off(&vs[j])))
                {
                    vs.rotate_left(start);
                }
            }
            if kind != w["kind"] || vs.len() != wv.len() {
                bad.push(format!(
                    "{id} piece {k}: {kind} of {} vertices, the reference's {} of {}",
                    vs.len(),
                    w["kind"],
                    wv.len()
                ));
                continue;
            }
            for (i, (v, want)) in vs.into_iter().zip(wv).enumerate() {
                if let Some(why) = wrong(v, want) {
                    bad.push(format!("{id} piece {k} vertex {i}: {why}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Dönüştür's and genelleştirme's shapes carry the Zs they report (docs/adr/9407 §2): a path densified, an area's
/// rings as lines, a line closed into an area, a path's tracks written back.
#[test]
fn converted_shapes_carry_the_zs_they_report() {
    use kentos_geometry_core::ops::convert::Elevations;
    use kentos_geometry_core::ops::convert::paths::{Density, densify, line_area, rings_as_lines};
    use kentos_geometry_core::ops::generalize::{tracks_of, with_tracks};
    let v = Vec2::new;
    let polyline = |pts: Vec<Vec2>, zs: Vec<f64>, closed: bool| Shape::Polyline {
        pts: Coords::each(pts, zs).expect("a Z each"),
        bulges: None,
        holes: None,
        parts: None,
        closed,
        widths: None,
    };
    let carried = |what: &str, r: &Elevations| {
        let own = match &r.shape {
            Shape::Polyline { pts, .. } | Shape::Polygon { pts, .. } => pts.zs(),
            other => panic!("{what}: {other:?}"),
        };
        assert!(own.is_some(), "{what}: no Zs");
        assert_eq!(
            own.as_ref(),
            r.zs.as_ref().and_then(|z| z.first()),
            "{what}"
        );
    };
    let path = polyline(
        vec![v(0.0, 0.0), v(10.0, 0.0), v(10.0, 10.0)],
        vec![10.0, 20.0, 30.0],
        false,
    );
    let zs = vec![vec![Some(10.0), Some(20.0), Some(30.0)]];
    let (dense, added) = densify(&path, Some(&zs), Density::Count(2));
    // Two new vertices on each of its two edges.
    assert_eq!(added, 4);
    carried("densify", &dense);
    let tracks = tracks_of(&path, Some(&zs));
    carried("tracks", &with_tracks(&path, &tracks));
    let square = vec![v(0.0, 0.0), v(10.0, 0.0), v(10.0, 10.0), v(0.0, 10.0)];
    let four = vec![vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)]];
    let closed = polyline(square.clone(), vec![1.0, 2.0, 3.0, 4.0], true);
    carried(
        "line_area",
        &line_area(&closed, Some(&four), true).expect("an area"),
    );
    let area = Shape::Polygon {
        pts: Coords::each(square, vec![1.0, 2.0, 3.0, 4.0]).expect("a Z each"),
        bulges: None,
        holes: None,
        parts: None,
    };
    let rings = rings_as_lines(&area, Some(&four));
    assert_eq!(rings.len(), 1);
    carried("rings_as_lines", &rings[0].line);
}
