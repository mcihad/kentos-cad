//! A drawing object's PostGIS geometry (CLAUDE.md §15, docs/adr/0006): its linear projection within
//! [`PROJECTION_TOLERANCE`], made by `geometry-core`, written as ISO WKB by the data drivers' codec
//! (`kentos_data::geom`, the one WKB codec: docs/adr/9407 decision 31). The bytes carry no SRID; the row's is
//! SQL's (`ST_GeomFromWKB(…, srid)`).
//!
//! - An XYZ object's geometry has a Z at every position (`geometry(…Z)`): a vertex its own, a point inside an arc
//!   its edge's by angle, a fit-point or NURBS curve's point the curve's Z there, a plane object's (a circle, a
//!   text, a hatch …) its plane's.
//! - One some of whose positions would have none is written in plan: old data's missing Zs, a dimension's vertex, a
//!   multi-part object or a block whose pieces are not all XYZ. PostGIS holds no position without its Z and none is
//!   made up (docs/adr/9407 §6); the definition keeps every Z.
//! - Architecture's elements, a raster and a point cloud are in plan: their Zs are derived or their files' (§2).

use std::f64::consts::TAU;

use kentos_contracts::{Entity, RingGeometry, Vec2 as V};
use kentos_data::geom::{Coord, Curve, Geometry, write_wkb};
use kentos_formats::blocks::Placing;
use kentos_geometry_core::Vec2 as P;
use kentos_geometry_core::coords::{Coords, Z};
use kentos_geometry_core::geom::curve_outline::spline_outline_z;
use kentos_geometry_core::geom::nurbs::Nurbs;
use kentos_geometry_core::tessellate::{
    arc_points, bulge_path_z, catmull_rom, circle_ring, ellipse_points,
};

/// Version of the projection rules below, stored with each feature. 2: an XYZ object's geometry has its Zs
/// (docs/adr/9407 decision 31); `kentosd migrate` makes the older rows' anew (`crate::projections`).
pub const PROJECTION_VERSION: i32 = 2;
/// Largest chord deviation of a projected curve, metres.
pub const PROJECTION_TOLERANCE: f64 = 0.001;

/// An object's geometry as ISO WKB, for `ST_GeomFromWKB(…, srid)`; none: nothing finite to draw. A block insert's
/// as the project's `blocks` place it now.
pub fn projected(e: &Entity, blocks: &Placing) -> Option<Vec<u8>> {
    projection(e, blocks).map(|g| write_wkb(&g))
}

fn p(v: V) -> P {
    P::new(v.x, v.y)
}

fn pts(list: &[V]) -> Vec<P> {
    list.iter().copied().map(p).collect()
}

/// A position with its Z.
fn at(q: P, z: Option<f64>) -> Coord {
    Coord {
        x: q.x,
        y: q.y,
        z,
        m: None,
    }
}

/// A path's positions with their Zs.
fn positions(c: &Coords) -> Vec<Coord> {
    c.with_z().map(|(q, z)| at(q, z)).collect()
}

/// Points in the plane at `z`; none: in plan.
fn level(points: Vec<P>, z: Option<f64>) -> Vec<Coord> {
    points.into_iter().map(|q| at(q, z)).collect()
}

fn line(points: Vec<Coord>) -> Geometry {
    Geometry::Curve(Curve::Line(points))
}

/// A ring as WKB holds one: closed, its first position again at its end (unless it is there already).
fn ring(mut points: Vec<Coord>) -> Curve {
    if let (Some(&first), Some(last)) = (points.first(), points.last())
        && first != *last
    {
        points.push(first);
    }
    Curve::Line(points)
}

/// A bulged path's positions with their Zs, the contract's Zs read once at the edge (docs/adr/9407 decision 6);
/// `closed`: a ring, its first position not repeated.
fn bulged(
    points: &[V],
    zs: &Option<Vec<Option<f64>>>,
    bulges: &Option<Vec<f64>>,
    closed: bool,
) -> Vec<Coord> {
    let path = Coords::read_or_plane(pts(points), zs.as_deref());
    positions(&bulge_path_z(
        &path,
        bulges.as_deref(),
        closed,
        PROJECTION_TOLERANCE,
    ))
}

/// An area's (or a part's) rings: its outline, then its holes, each list with its own Zs (docs/adr/9407 decision 16).
fn rings(
    points: &[V],
    zs: &Option<Vec<Option<f64>>>,
    bulges: &Option<Vec<f64>>,
    holes: &Option<Vec<RingGeometry>>,
) -> Vec<Curve> {
    let mut out = vec![ring(bulged(points, zs, bulges, true))];
    out.extend(
        holes
            .iter()
            .flatten()
            .map(|h| ring(bulged(&h.pts, &h.zs, &h.bulges, true))),
    );
    out
}

/// The geometry in plan.
fn plan(g: Geometry) -> Geometry {
    g.map_coords(&|c| Coord { z: None, ..*c })
}

/// The geometry with Zs only when every position has one (docs/adr/9407 §6): one mixing them is written in plan.
fn settled(g: Geometry) -> Geometry {
    match g.dims_of_all()[0] {
        (true, false) => plan(g),
        _ => g,
    }
}

/// A picture as the geometry core takes it (its frame and clip).
fn core_image(x: &kentos_contracts::ImageEntity) -> kentos_geometry_core::entity::Shape {
    let i = &x.image;
    kentos_geometry_core::entity::Shape::Image {
        p: p(i.p),
        width: i.width,
        height: i.height,
        rotation: i.rotation,
        mirror: i.mirror.then_some(true),
        asset: i.asset.clone(),
        file: i.file.clone(),
        clip: i.clip.as_deref().map(pts),
        opacity: i.opacity,
        z: i.z,
    }
}

/// The linear PostGIS geometry of an object (`None`: nothing finite to draw); a block insert's from the project's
/// blocks. An area whose ring the arcs leave with fewer than three points (a two-corner ring whose arc is flatter
/// than the tolerance) is no polygon PostGIS holds: none (docs/adr/0563 §4).
fn projection(e: &Entity, blocks: &Placing) -> Option<Geometry> {
    let g = projection_of(e, blocks)?;
    // A closed ring repeats its first position: fewer than four make no area.
    let thin = |rings: &[Curve]| {
        rings
            .iter()
            .any(|r| matches!(r, Curve::Line(q) if q.len() < 4))
    };
    match &g {
        Geometry::Polygon(rings) if thin(rings) => None,
        Geometry::MultiPolygon(polygons) if polygons.iter().any(|rings| thin(rings)) => None,
        _ => Some(settled(g)),
    }
}

fn projection_of(e: &Entity, blocks: &Placing) -> Option<Geometry> {
    let tol = PROJECTION_TOLERANCE;
    Some(match e {
        // A multi-point object is a MultiPoint (docs/adr/0174), its points one list (docs/adr/9407 decision 16).
        Entity::Point(x) => match x.parts.as_deref() {
            Some(parts) if !parts.is_empty() => Geometry::MultiPoint(
                std::iter::once(at(p(x.p), x.z))
                    .chain(parts.iter().map(|q| at(p(q.p), q.z)))
                    .collect(),
            ),
            _ => Geometry::Point(Some(at(p(x.p), x.z))),
        },
        Entity::Line(x) => line(vec![at(p(x.a), x.za), at(p(x.b), x.zb)]),
        Entity::Polyline(x) => {
            // A closed polyline's line returns to its start (docs/adr/0258 §1); its parts are open.
            let mut own = bulged(&x.pts, &x.zs, &x.bulges, x.closed);
            if x.closed
                && let Some(&first) = own.first()
            {
                own.push(first);
            }
            match x.parts.as_deref() {
                // A multi-part polyline is a MultiLineString, its own path the first member (docs/adr/0174).
                Some(parts) if !parts.is_empty() => Geometry::MultiCurve(
                    std::iter::once(own)
                        .chain(
                            parts
                                .iter()
                                .map(|q| bulged(&q.pts, &q.zs, &q.bulges, false)),
                        )
                        .map(Curve::Line)
                        .collect(),
                ),
                _ => line(own),
            }
        }
        Entity::Polygon(x) => {
            let own = rings(&x.pts, &x.zs, &x.bulges, &x.holes);
            match x.parts.as_deref() {
                // A multi-part area is a MultiPolygon, its own rings the first member (docs/adr/0143).
                Some(parts) if !parts.is_empty() => Geometry::MultiPolygon(
                    std::iter::once(own)
                        .chain(
                            parts
                                .iter()
                                .map(|q| rings(&q.pts, &q.zs, &q.bulges, &q.holes)),
                        )
                        .collect(),
                ),
                _ => Geometry::Polygon(own),
            }
        }
        // A plane object's positions are in its plane (docs/adr/9407 decision 18).
        Entity::Circle(x) => {
            Geometry::Polygon(vec![ring(level(circle_ring(p(x.c), x.r, tol), x.z))])
        }
        Entity::Arc(x) => {
            let sweep = (x.a1 - x.a0).rem_euclid(TAU);
            let sweep = if sweep == 0.0 { TAU } else { sweep };
            line(level(arc_points(p(x.c), x.r, x.a0, sweep, tol), x.z))
        }
        Entity::Ellipse(x) => match ellipse_points(p(x.c), p(x.major), x.ratio, x.t0, x.t1, tol) {
            (points, true) => Geometry::Polygon(vec![ring(level(points, x.z))]),
            (points, false) => line(level(points, x.z)),
        },
        // A fit-point curve's Z is the curve's there, its chords within the tolerance in space (docs/adr/9407
        // decision 21).
        Entity::Spline(x) => {
            let path = Coords::read_or_plane(pts(&x.pts), x.zs.as_deref());
            let points = match path.z() {
                Z::None => level(catmull_rom(path.xy(), x.closed, tol), None),
                _ => positions(&spline_outline_z(&path, x.closed, tol)),
            };
            if x.closed && x.pts.len() >= 3 {
                Geometry::Polygon(vec![ring(points)])
            } else {
                line(points)
            }
        }
        // A NURBS curve's chords within the tolerance (docs/adr/0259 §5), its Z the curve's (docs/adr/9407 decision
        // 21); a closed one an area's ring, as a closed spline.
        Entity::Nurbs(x) => {
            let ctrl = pts(&x.ctrl);
            let c = Nurbs {
                degree: x.degree as usize,
                ctrl: &ctrl,
                knots: &x.knots,
                weights: x.weights.as_deref(),
            };
            if !c.valid() {
                return None;
            }
            let mut points = match x.zs.as_deref() {
                Some(zs) if zs.len() == ctrl.len() => c
                    .tessellate_z(zs, tol)
                    .into_iter()
                    .map(|(q, z)| at(q, z))
                    .collect(),
                _ => level(c.tessellate(tol), None),
            };
            if x.closed && points.len() >= 4 {
                // A ring leaves out the end that returns to its start.
                points.pop();
                Geometry::Polygon(vec![ring(points)])
            } else {
                line(points)
            }
        }
        Entity::Xline(_) | Entity::Ray(_) => return None,
        Entity::Text(x) => Geometry::Point(Some(at(p(x.p), x.z))),
        // A dimension's defining points (the measured ones and, for an angle, its vertex): the measured ones' Zs are
        // theirs (docs/adr/9407 §2), the vertex has none (decision 16).
        Entity::Dimension(x) => line(match x.c {
            Some(c) => vec![at(p(x.a), x.za), at(p(c), None), at(p(x.b), x.zb)],
            None => vec![at(p(x.a), x.za), at(p(x.b), x.zb)],
        }),
        Entity::Hatch(x) => {
            let mut rings = vec![ring(level(pts(&x.ring), x.z))];
            rings.extend(x.holes.iter().flatten().map(|h| ring(level(pts(h), x.z))));
            Geometry::Polygon(rings)
        }
        // Its line; the arrowhead, the landing and the note are not projected (docs/adr/0146 §3).
        Entity::Leader(x) => line(level(pts(&x.pts), x.z)),
        // The rectangle it covers; its lines and words are its own (docs/adr/0184 §8).
        Entity::Table(x) => Geometry::Polygon(vec![ring(level(
            pts(&kentos_formats::blocks::table_corners(x)),
            x.z,
        ))]),
        // The part of its frame it shows (docs/adr/0192): its pixels are the project's asset or its file.
        Entity::Image(x) => Geometry::Polygon(vec![ring(level(
            kentos_geometry_core::geom::image::shown(&core_image(x)),
            x.image.z,
        ))]),
        // Its frame (docs/adr/0204 §10): its pixels are the project's asset or its file.
        Entity::Raster(x) => Geometry::Polygon(vec![ring(
            x.raster
                .corners()
                .into_iter()
                .map(|(x, y)| at(P::new(x, y), None))
                .collect(),
        )]),
        // A record has none (docs/adr/0410 §5): its row's geometry is null.
        Entity::Record(_) => return None,
        // Its body (docs/adr/0339 §4): the area its faces close, a closed wall's inside its hole; its source is its
        // definition.
        Entity::Wall(x) => {
            let (outer, holes) = kentos_geometry_core::geom::wall::body(
                &pts(&x.wall.pts),
                x.wall.bulges.as_deref(),
                &kentos_formats::walls::spec(&x.wall),
            )
            .ok()?;
            let mut rings = vec![ring(level(outer, None))];
            rings.extend(holes.into_iter().flatten().map(|r| ring(level(r, None))));
            Geometry::Polygon(rings)
        }
        // Its area, as an area object's (docs/adr/0342 §1, 0722 §1); its source is its definition, its Zs its
        // storey's (docs/adr/9407 §2).
        Entity::Space(x) => return projection(&Entity::Polygon(x.as_polygon()), blocks).map(plan),
        Entity::Slab(x) => return projection(&Entity::Polygon(x.as_polygon()), blocks).map(plan),
        Entity::Mass(x) => return projection(&Entity::Polygon(x.as_polygon()), blocks).map(plan),
        // A grid's path, a column's, stair's or ramp's outline (docs/adr/0343 §5); its source is its definition, its Zs
        // its storey's.
        Entity::Grid(_)
        | Entity::Column(_)
        | Entity::Stair(_)
        | Entity::Ramp(_)
        | Entity::Beam(_)
        | Entity::Roof(_)
        | Entity::Railing(_)
        | Entity::Tag(_)
        | Entity::ViewMark(_) => {
            return projection(&kentos_formats::arch_elements::simple(e)?, blocks).map(plan);
        }
        // Its jambs' footprint (docs/adr/0341 §1); its source is its definition.
        Entity::Opening(x) => {
            let q = &x.opening.place;
            if q.len() != 4 {
                return None;
            }
            Geometry::Polygon(vec![ring(level(pts(&[q[0], q[2], q[3], q[1]]), None))])
        }
        // Its plan's rectangle (docs/adr/0207 §11): its points are its files'.
        Entity::PointCloud(x) => {
            let [x1, y1, x2, y2] = x.cloud.rect();
            let corners = [(x1, y1), (x2, y1), (x2, y2), (x1, y2)];
            Geometry::Polygon(vec![ring(
                corners
                    .iter()
                    .map(|&(x, y)| at(P::new(x, y), None))
                    .collect(),
            )])
        }
        // Its block's objects placed (the core's expansion, nested blocks opened, each raised by its plane's Z:
        // docs/adr/9407 decision 19), each as it is projected; in plan unless every one is XYZ.
        Entity::Insert(i) => Geometry::Collection(
            blocks
                .placed(i)
                .iter()
                .filter_map(|piece| projection(piece, blocks))
                .collect(),
        ),
    })
}

#[cfg(test)]
#[path = "projection_tests.rs"]
mod tests;
