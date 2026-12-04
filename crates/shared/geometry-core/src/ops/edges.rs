//! An entity as primitive edges: a new kind takes
//! part in intersection, trimming, extending and snapping by giving its edges.

use crate::api::Op;
use crate::coords::Coords;
use crate::entity::{
    CONSTRUCTION_REACH, Entity, Shape, area_parts, dimension_geom, ellipse_geom, entity_outline,
    is_multi_part,
};
use crate::geom::arc::sweep;
use crate::geom::bulge::bulge_path_edges;
use crate::geom::curve_outline::{
    CURVE_TOL, ellipse_edges_in, ellipse_outline, spline_edges_in, spline_outline_z,
};
use crate::geom::dimension::layout_dimension;
use crate::geom::ellipse::is_full_ellipse;
use crate::geom::intersect::{Edge, closest_on_edge, full_circle};
use crate::geometry::Bounds;
use crate::op;
use crate::vec2::Vec2;
use kentos_num::hypot;

/// The edges of `e` that can come into `area`: a fit-point curve's and an
/// ellipse's only from the pieces that can reach it (docs/adr/0149 §5.3),
/// every other kind's all, as [`entity_edges`] gives them. For queries
/// about one place: a snap, a trim's boundaries near its target.
pub fn entity_edges_in(e: &Shape, area: &Bounds) -> Vec<Edge> {
    match e {
        Shape::Spline { pts, closed } => spline_edges_in(pts, *closed, area),
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            ..
        } => ellipse_edges_in(&ellipse_geom(*c, *major, *ratio, *t0, *t1), area),
        _ => entity_edges(e),
    }
}

/// Decomposes an entity into primitive edges (points and text have none).
pub fn entity_edges(e: &Shape) -> Vec<Edge> {
    match e {
        Shape::Line { a, b, .. } => vec![Edge::Seg { a: *a, b: *b }],
        // Part after part, each its own path (docs/adr/0174).
        Shape::Polyline { .. } if is_multi_part(e) => {
            area_parts(e).iter().flat_map(entity_edges).collect()
        }
        // A closed polyline's closing edge last (docs/adr/0258 §1).
        Shape::Polyline {
            pts,
            bulges,
            closed,
            ..
        } => bulge_path_edges(pts, bulges.as_deref(), *closed),
        // Its line from the arrow's tip on to its landing's end (docs/adr/0146 §4).
        // Its line and its other arms' (docs/adr/0326 §1).
        Shape::Leader { .. } => {
            let mut out = path_edges(&entity_outline(e, 72.0), false);
            for (path, _) in crate::geom::leader::arm_layouts(e) {
                out.extend(path_edges(&path, false));
            }
            out
        }
        // The part shown's sides (docs/adr/0192 §4).
        Shape::Image { .. } => path_edges(&crate::geom::image::shown(e), true),
        // Its frame's sides: a raster is picked by its edge (docs/adr/0204 §7).
        Shape::Raster { .. } => path_edges(&crate::entity::entity_vertices(e), true),
        // Its plan's sides: a cloud is picked by its edge (docs/adr/0207 §3).
        Shape::PointCloud { .. } => path_edges(&crate::entity::entity_vertices(e), true),
        Shape::Record {} => Vec::new(),
        // Its faces and caps (docs/adr/0339 §1).
        Shape::Wall { .. } => crate::geom::wall::outline_edges(e),
        // Its rings' (docs/adr/0342 §2).
        Shape::Space { parts, .. } => entity_edges(&crate::geom::space::as_polygon(parts)),
        // A grid's path, a column's outline, a stair's or ramp's band (docs/adr/0343 §2).
        Shape::Grid { .. }
        | Shape::Column { .. }
        | Shape::Stair { .. }
        | Shape::Ramp { .. }
        | Shape::Beam { .. }
        | Shape::Roof { .. }
        | Shape::Railing { .. }
        | Shape::Tag { .. }
        | Shape::ViewMark { .. } => crate::geom::arch::outline(e)
            .map(|o| entity_edges(&o))
            .unwrap_or_default(),
        // Its symbol's pieces' (docs/adr/0341 §2).
        Shape::Opening { place, opening, .. } => crate::geom::opening::symbol(place, opening)
            .iter()
            .flat_map(entity_edges)
            .collect(),
        // The lines it draws (docs/adr/0184 §2).
        Shape::Table { .. } => crate::geom::table::lines_of(e)
            .into_iter()
            .map(|[a, b]| Edge::Seg { a, b })
            .collect(),
        // Part after part, each its ring's then its holes' (docs/adr/0143).
        Shape::Polygon { .. } if is_multi_part(e) => {
            area_parts(e).iter().flat_map(entity_edges).collect()
        }
        Shape::Polygon {
            pts, bulges, holes, ..
        } => {
            let mut out = bulge_path_edges(pts, bulges.as_deref(), true);
            for h in holes.iter().flatten() {
                out.extend(bulge_path_edges(&h.pts, h.bulges.as_deref(), true));
            }
            out
        }
        // A spline's and a NURBS curve's chords ([`curve_chords`]); what is cut on a NURBS curve's is cut on
        // the curve itself (`ops::trim`, `ops::breaking`).
        Shape::Spline { .. } | Shape::Nurbs { .. } => curve_chords(e)
            .map(|(out, ring)| path_edges(&out, ring))
            .unwrap_or_default(),
        Shape::Hatch { ring, holes, .. } => {
            let mut out = path_edges(ring, true);
            for h in holes.iter().flatten() {
                out.extend(path_edges(h, true));
            }
            out
        }
        Shape::Dimension { .. } => dimension_geom(e)
            .and_then(|d| layout_dimension(&d))
            .map(|l| l.pick)
            .unwrap_or_default(),
        Shape::Circle { c, r, .. } => vec![full_circle(*c, *r)],
        Shape::Arc { c, r, a0, a1, .. } => vec![Edge::Arc {
            c: *c,
            r: *r,
            a0: *a0,
            sweep: sweep(*a0, *a1),
        }],
        // Fine chords for boundaries and nearest points; crossings are refined onto the curve.
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            ..
        } => {
            let g = ellipse_geom(*c, *major, *ratio, *t0, *t1);
            path_edges(&ellipse_outline(&g), is_full_ellipse(&g))
        }
        Shape::Xline { p, dir } | Shape::Ray { p, dir } => {
            let r = CONSTRUCTION_REACH;
            let a = if matches!(e, Shape::Ray { .. }) {
                *p
            } else {
                Vec2::new(p.x - dir.x * r, p.y - dir.y * r)
            };
            vec![Edge::Seg {
                a,
                b: Vec2::new(p.x + dir.x * r, p.y + dir.y * r),
            }]
        }
        // An insert's edges are its definition's, which the store expands (docs/adr/0144).
        Shape::Point { .. } | Shape::Text { .. } | Shape::Insert { .. } => Vec::new(),
    }
}

/// A spline's or a NURBS curve's chords as a computation takes them, each vertex at the curve's Z there (docs/adr/9407
/// decision 21), and whether they are a ring. A spline's are within 0.1 mm of it (docs/adr/0149 §5.3), fewer than three
/// points drawn straight, closed or not; a NURBS curve's within the drawing's tolerance (docs/adr/0259 §2). A closed
/// curve's ring does not repeat its first vertex. None for any other kind.
pub fn curve_chords(e: &Shape) -> Option<(Coords, bool)> {
    match e {
        Shape::Spline { pts, closed } => {
            let out = spline_outline_z(pts, *closed, CURVE_TOL);
            let ring = *closed && out.len() > 2;
            Some((out, ring))
        }
        Shape::Nurbs { closed, .. } => {
            // A closed curve's chords come back to its start: the ring leaves that end out.
            let mut out = crate::geom::nurbs::outline_z(e);
            let ring = *closed && out.len() > 3;
            if ring {
                out.truncate(out.len() - 1);
            }
            Some((out, ring))
        }
        _ => None,
    }
}

/// The edge of `e` nearest to `p`: the clicked segment of a polyline, a
/// circle itself (the tangent circle tools' pick, `CircleTool`; docs/adr/0032).
/// The first of equally near edges; None for a point or a text.
pub fn nearest_edge(e: &Shape, p: Vec2) -> Option<Edge> {
    let mut best: Option<(Edge, f64)> = None;
    for edge in entity_edges(e) {
        let d = closest_on_edge(&edge, p).d;
        // `d < best.d`, as in TypeScript: a NaN distance never wins.
        if best.as_ref().is_none_or(|(_, bd)| d < *bd) {
            best = Some((edge, d));
        }
    }
    best.map(|(edge, _)| edge)
}

pub fn edge_length(e: &Edge) -> f64 {
    match *e {
        Edge::Seg { a, b } => hypot(b.x - a.x, b.y - a.y),
        Edge::Arc { r, sweep, .. } => r * sweep.abs(),
    }
}

pub fn path_edges(pts: &[Vec2], closed: bool) -> Vec<Edge> {
    let n = pts.len();
    let count = if closed { n } else { n.saturating_sub(1) };
    (0..count)
        .map(|i| Edge::Seg {
            a: pts[i],
            b: pts[(i + 1) % n],
        })
        .collect()
}

pub(crate) static OPS: &[Op] = &[
    op!("entityEdges", |e: Entity| entity_edges(&e.shape)),
    op!("edgeLength", |e: Edge| edge_length(&e)),
    op!("nearestEdge", |e: Entity, p: Vec2| nearest_edge(
        &e.shape, p
    )),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coords::Coords;

    #[test]
    fn the_nearest_edge_is_the_clicked_segment_or_the_circle() {
        let path = Shape::Polyline {
            pts: Coords::plane(vec![
                Vec2::new(0.0, 0.0),
                Vec2::new(10.0, 0.0),
                Vec2::new(10.0, 10.0),
            ]),
            bulges: None,
            holes: None,
            parts: None,
            closed: false,
            widths: None,
        };
        assert_eq!(
            nearest_edge(&path, Vec2::new(9.0, 6.0)),
            Some(Edge::Seg {
                a: Vec2::new(10.0, 0.0),
                b: Vec2::new(10.0, 10.0)
            })
        );
        // Equally near both: the first.
        assert_eq!(
            nearest_edge(&path, Vec2::new(11.0, -1.0)),
            Some(Edge::Seg {
                a: Vec2::new(0.0, 0.0),
                b: Vec2::new(10.0, 0.0)
            })
        );
        let circle = Shape::Circle {
            c: Vec2::new(5.0, 5.0),
            r: 2.0,
            z: None,
        };
        assert!(matches!(
            nearest_edge(&circle, Vec2::new(0.0, 0.0)),
            Some(Edge::Arc { r, .. }) if r == 2.0
        ));
        assert_eq!(
            nearest_edge(
                &Shape::Point {
                    p: Vec2::new(1.0, 1.0),
                    z: None,
                    parts: None,
                },
                Vec2::new(0.0, 0.0)
            ),
            None
        );
    }
}
