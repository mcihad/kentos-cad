//! Entities ↔ areas for the area tools. Polygons
//! and circles convert exactly (a circle is two half-circle bulges); a full
//! ellipse or a closed spline becomes a fine polygon within 1 mm of the
//! curve, since an area has only straight and circular edges.

use crate::api::Op;
use crate::coords::Coords;
use crate::entity::{Entity, Shape, area_parts, ellipse_geom, entity_vertices, is_multi_part};
use crate::geom::arc::{ArcGeom, arc_end, arc_start};
use crate::geom::arrangement::{Area, Ring, Source};
use crate::geom::bulge::{bulge_at, has_bulges};
use crate::geom::curve_outline::{ellipse_outline, spline_outline};
use crate::geom::ellipse::is_full_ellipse;
use crate::op;
use crate::ops::edges::entity_edges;
use crate::ops::path::edge_ends;
use crate::vec2::Vec2;
use kentos_num::hypot;

/// Polyline ends closer than this count as closed.
const CLOSE_TOL: f64 = kentos_num::tol::TOUCH.metres();

/// A ring of a path's vertices, each with its Z (docs/adr/9407 §3); its bulges only when one is an arc.
fn ring(pts: Coords, bulges: Option<Vec<f64>>) -> Ring {
    Ring {
        pts,
        bulges: bulges.filter(|b| has_bulges(Some(b.as_slice()))),
    }
}

/// The areas an entity encloses: a multi-part area's parts one by one
/// (docs/adr/0143), any other closed entity's one; empty for open or
/// non-area entities.
pub fn areas_of_entity(e: &Shape) -> Vec<Area> {
    area_parts(e).iter().filter_map(area_of_entity).collect()
}

/// The area an entity encloses, or None for open or non-area entities. Hatches are fills, not areas.
/// A multi-part area is more than one: `areas_of_entity` takes it part by part.
pub fn area_of_entity(e: &Shape) -> Option<Area> {
    if is_multi_part(e) {
        return None;
    }
    match e {
        Shape::Polygon {
            pts, bulges, holes, ..
        } => (pts.len() >= 2).then(|| Area {
            outer: ring(pts.clone(), bulges.clone()),
            holes: holes
                .iter()
                .flatten()
                .map(|h| ring(h.pts.clone(), h.bulges.clone()))
                .collect(),
        }),
        // A circle and a full ellipse lie in their plane: their ring at its Z (docs/adr/9407 decision 19). A
        // spline's and a NURBS curve's outline is XY until the Zs along them come (GM-27b's second part).
        Shape::Circle { c, r, z } => Some(Area {
            outer: Ring {
                pts: Coords::level_or_plane(
                    vec![Vec2::new(c.x + r, c.y), Vec2::new(c.x - r, c.y)],
                    *z,
                ),
                bulges: Some(vec![1.0, 1.0]),
            },
            holes: Vec::new(),
        }),
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            z,
        } => {
            let g = ellipse_geom(*c, *major, *ratio, *t0, *t1);
            if !is_full_ellipse(&g) {
                return None;
            }
            Some(Area {
                outer: Ring {
                    pts: Coords::level_or_plane(ellipse_outline(&g), *z),
                    bulges: None,
                },
                holes: Vec::new(),
            })
        }
        Shape::Spline { pts, closed } => (*closed && pts.len() >= 3).then(|| {
            let ring = spline_outline(pts, true);
            Area {
                outer: Ring {
                    pts: Coords::plane(ring),
                    bulges: None,
                },
                holes: Vec::new(),
            }
        }),
        // A closed NURBS curve's ring of chords within 0.1 mm (docs/adr/0259 §2).
        Shape::Nurbs { closed: true, .. } => {
            let mut ring = crate::geom::nurbs::outline(e);
            if ring.len() > 3 {
                ring.pop();
            }
            (ring.len() >= 3).then(|| Area {
                outer: Ring {
                    pts: Coords::plane(ring),
                    bulges: None,
                },
                holes: Vec::new(),
            })
        }
        // A closed polyline's ring, its last bulge the closing edge's (docs/adr/0258 §1).
        Shape::Polyline {
            pts,
            bulges,
            closed: true,
            ..
        } => (pts.len() >= 2).then(|| Area {
            outer: ring(pts.clone(), bulges.clone()),
            holes: Vec::new(),
        }),
        Shape::Polyline { pts, bulges, .. } => {
            let n = pts.len();
            if n < 3 {
                return None;
            }
            let (f, l) = (pts[0], pts[n - 1]);
            if hypot(f.x - l.x, f.y - l.y) > CLOSE_TOL {
                return None;
            }
            // Drop the repeated end; the last segment's bulge becomes the closing one.
            let mut kept = pts.clone();
            kept.truncate(n - 1);
            Some(Area {
                outer: ring(
                    kept,
                    bulges.as_ref().map(|b| b[..b.len().min(n - 1)].to_vec()),
                ),
                holes: Vec::new(),
            })
        }
        _ => None,
    }
}

/// Polygon geometry of an area (holes only when there are some).
pub fn polygon_of_area(a: &Area) -> Entity {
    Entity::new(Shape::Polygon {
        pts: a.outer.pts.clone(),
        bulges: a.outer.bulges.clone(),
        holes: (!a.holes.is_empty()).then(|| a.holes.clone()),
        parts: None,
    })
}

/// A path's rings as closed polylines (first point repeated at the end): outer first, then holes;
/// a multi-part area's part after part.
pub fn polylines_of_polygon(e: &Shape) -> Result<Vec<Entity>, String> {
    if is_multi_part(e) {
        let mut out = Vec::new();
        for part in area_parts(e).iter() {
            out.extend(polylines_of_polygon(part)?);
        }
        return Ok(out);
    }
    let (pts, bulges, holes) = match e {
        Shape::Polyline {
            pts, bulges, holes, ..
        }
        | Shape::Polygon {
            pts, bulges, holes, ..
        } => (pts, bulges, holes),
        _ => return Err("çoklu çizgi ya da kapalı alan bekleniyordu".into()),
    };
    let rings =
        std::iter::once((pts, bulges)).chain(holes.iter().flatten().map(|h| (&h.pts, &h.bulges)));
    rings
        .map(|(pts, bulges)| {
            let Some(&start) = pts.first() else {
                return Err("Boş bir halka çoklu çizgiye çevrilemez.".to_string());
            };
            // The ring closed by its first vertex again, with its Z.
            let mut out = pts.clone();
            out.push(start, pts.z_at(0));
            let bulges = has_bulges(bulges.as_deref()).then(|| {
                let mut b: Vec<f64> = (0..pts.len())
                    .map(|i| bulge_at(bulges.as_deref(), i))
                    .collect();
                b.push(0.0);
                b
            });
            Ok(Entity::new(Shape::Polyline {
                pts: out,
                bulges,
                holes: None,
                parts: None,
                closed: false,
                widths: None,
            }))
        })
        .collect()
}

/// Line work as an overlay source (cut lines, boundaries of "click inside"), with its edges' Zs when an object has
/// them (docs/adr/9407 §3).
pub fn line_source(entities: &[Entity]) -> Source {
    let mut edges = Vec::new();
    let mut rise = Vec::new();
    let mut has_z = false;
    for e in entities {
        let mine = entity_edges(&e.shape);
        match edge_ends(&e.shape, mine.len()) {
            Some(ends) => {
                has_z = true;
                rise.extend(ends);
            }
            None => rise.extend(std::iter::repeat_n([None, None], mine.len())),
        }
        edges.extend(mine);
    }
    let mut points: Vec<Vec2> = Vec::new();
    for e in entities {
        match &e.shape {
            Shape::Line { a, b, .. } => points.extend([*a, *b]),
            // Every part's ring and holes (docs/adr/0143), every polyline's part (docs/adr/0174).
            Shape::Polyline { .. } | Shape::Polygon { .. } => {
                points.extend(entity_vertices(&e.shape))
            }
            Shape::Arc { c, r, a0, a1, .. } => {
                let g = ArcGeom {
                    c: *c,
                    r: *r,
                    a0: *a0,
                    a1: *a1,
                };
                points.extend([arc_start(&g), arc_end(&g)]);
            }
            _ => {}
        }
    }
    Source {
        edges,
        points: Some(points),
        cut: Some(true),
        rise: has_z.then_some(rise),
    }
}

pub(crate) static OPS: &[Op] = &[
    op!("areaOfEntity", |e: Entity| area_of_entity(&e.shape)),
    op!("polygonOfArea", |a: Area| polygon_of_area(&a)),
    op!("polylinesOfPolygon", |e: Entity| polylines_of_polygon(
        &e.shape
    )),
    op!("lineSource", |entities: Vec<Entity>| line_source(&entities)),
];
