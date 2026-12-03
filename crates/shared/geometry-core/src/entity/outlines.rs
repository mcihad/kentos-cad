//! An object's vertices, outline, area parts and the point-in-polygon test (entity.rs re-exports it).

use super::*;

/// Characteristic vertices: grips, snapping and coordinate tables.
pub fn entity_vertices(e: &Shape) -> Vec<Vec2> {
    match e {
        // Part after part, an area's each its ring's then its holes' (docs/adr/0143, 0174).
        _ if is_multi_part(e) => area_parts(e).iter().flat_map(entity_vertices).collect(),
        Shape::Point { p, .. } | Shape::Text { p, .. } | Shape::Insert { p, .. } => vec![*p],
        Shape::Line { a, b, .. } => vec![*a, *b],
        // A wall's are its path's (docs/adr/0339 §1): its faces' corners are its pieces'.
        Shape::Polyline { pts, .. } => pts.to_vec(),
        Shape::Leader { pts, .. } | Shape::Wall { pts, .. } => pts.clone(),
        // Its jambs' four points (docs/adr/0341 §2).
        Shape::Opening { place, .. } => place.clone(),
        // Its rings' (docs/adr/0342 §2).
        Shape::Space { parts, .. } => entity_vertices(&crate::geom::space::as_polygon(parts)),
        // A grid's path's, a column's outline's, a stair's or ramp's band's (docs/adr/0343 §2).
        Shape::Grid { .. }
        | Shape::Column { .. }
        | Shape::Stair { .. }
        | Shape::Ramp { .. }
        | Shape::Beam { .. }
        | Shape::Roof { .. }
        | Shape::Railing { .. }
        | Shape::Tag { .. }
        | Shape::ViewMark { .. } => crate::geom::arch::outline(e)
            .map(|o| entity_vertices(&o))
            .unwrap_or_default(),
        Shape::Polygon { pts, holes, .. } => match holes {
            Some(h) if !h.is_empty() => pts
                .iter()
                .copied()
                .chain(h.iter().flat_map(|r| r.pts.iter().copied()))
                .collect(),
            _ => pts.to_vec(),
        },
        Shape::Circle { c, r, .. } => {
            vec![
                *c,
                Vec2::new(c.x + r, c.y),
                Vec2::new(c.x, c.y + r),
                Vec2::new(c.x - r, c.y),
                Vec2::new(c.x, c.y - r),
            ]
        }
        Shape::Arc { c, r, a0, a1, .. } => {
            let g = ArcGeom {
                c: *c,
                r: *r,
                a0: *a0,
                a1: *a1,
            };
            vec![arc_start(&g), arc_mid(&g), arc_end(&g)]
        }
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            ..
        } => {
            let g = ellipse_geom(*c, *major, *ratio, *t0, *t1);
            let mut out = vec![*c];
            if !is_full_ellipse(&g) {
                out.push(ellipse_point(&g, *t0));
                out.push(ellipse_point(&g, *t1));
            }
            out.extend(
                quadrant_params(&g)
                    .into_iter()
                    .map(|t| ellipse_point(&g, t)),
            );
            out
        }
        Shape::Xline { p, .. } | Shape::Ray { p, .. } => vec![*p],
        Shape::Spline { pts, .. } => pts.to_vec(),
        // Its control points: the grips and the coordinate table (docs/adr/0259 §2).
        Shape::Nurbs { ctrl, .. } => ctrl.to_vec(),
        // The corners of the part shown (docs/adr/0192 §4).
        Shape::Image { .. } => crate::geom::image::shown(e),
        // Its frame's corners (docs/adr/0204 §7).
        Shape::Raster { .. } => crate::geom::raster::corners(e)
            .map(|c| c.to_vec())
            .unwrap_or_default(),
        // Its plan's rectangle (docs/adr/0207 §3).
        Shape::PointCloud { .. } => crate::geom::pointcloud::corners(e)
            .map(|c| c.to_vec())
            .unwrap_or_default(),
        // A record has none (docs/adr/0410).
        Shape::Record {} => Vec::new(),
        // Its corners, its top left first (docs/adr/0184 §2).
        Shape::Table { .. } => crate::geom::table::table_geom(e)
            .map(|t| t.outline().to_vec())
            .unwrap_or_default(),
        Shape::Dimension { a, b, c, .. } => match c {
            Some(c) => vec![*a, *b, *c],
            None => vec![*a, *b],
        },
        Shape::Hatch { ring, holes, .. } => match holes {
            Some(h) if !h.is_empty() => ring
                .iter()
                .copied()
                .chain(h.iter().flatten().copied())
                .collect(),
            _ => ring.clone(),
        },
    }
}

/// Outline as a point list (curves tessellated): previews, bounds and hit tests.
pub fn entity_outline(e: &Shape, segments: f64) -> Vec<Vec2> {
    match e {
        // Its jambs' ring (docs/adr/0341 §2).
        Shape::Opening { place, .. } if place.len() == 4 => {
            vec![place[0], place[2], place[3], place[1]]
        }
        // Its largest part's outer ring (docs/adr/0342 §2).
        Shape::Space { parts, .. } => {
            entity_outline(&crate::geom::space::as_polygon(parts), segments)
        }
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
            .map(|o| entity_outline(&o, segments))
            .unwrap_or_default(),
        // Its body's outer ring (docs/adr/0339 §1); one that cannot be drawn its path.
        Shape::Wall { pts, bulges, wall } => crate::geom::wall::body(pts, bulges.as_deref(), wall)
            .map(|(ring, _)| ring)
            .unwrap_or_else(|_| pts.clone()),
        Shape::Circle { c, r, .. } => tessellate_circle(*c, *r, segments),
        Shape::Arc { c, r, a0, a1, .. } => tessellate_arc(
            &ArcGeom {
                c: *c,
                r: *r,
                a0: *a0,
                a1: *a1,
            },
            DEFAULT_STEP,
        ),
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            ..
        } => tessellate_ellipse(
            &ellipse_geom(*c, *major, *ratio, *t0, *t1),
            maximum(64.0, segments * 2.0),
        ),
        Shape::Xline { p, dir } | Shape::Ray { p, dir } => {
            // Long enough for any preview; the renderer clips to the view.
            let r = CONSTRUCTION_REACH;
            let start = if matches!(e, Shape::Ray { .. }) {
                *p
            } else {
                Vec2::new(p.x - dir.x * r, p.y - dir.y * r)
            };
            vec![start, Vec2::new(p.x + dir.x * r, p.y + dir.y * r)]
        }
        Shape::Spline { pts, closed } => catmull_rom(pts, *closed, 16.0),
        Shape::Nurbs { .. } => crate::geom::nurbs::outline(e),
        // A closed polyline's runs back to its first point (docs/adr/0258 §1).
        Shape::Polyline {
            pts,
            bulges,
            closed,
            ..
        } => {
            let mut out = bulge_path_outline(pts, bulges.as_deref(), *closed, TAU / segments);
            if *closed && let Some(&first) = out.first() {
                out.push(first);
            }
            out
        }
        Shape::Polygon { pts, bulges, .. } => {
            bulge_path_outline(pts, bulges.as_deref(), true, TAU / segments)
        }
        Shape::Dimension { a, b, style, .. } => match layout_of(e) {
            None => vec![*a, *b],
            Some(l) => match style.as_deref().unwrap_or("aligned") {
                "aligned" | "linear" => vec![*a, l.d1, l.d2, *b],
                // What is drawn: a jogged radius's true centre is not, and it
                // may lie hundreds of metres off (docs/adr/0147 §4).
                "jogged" => l.lines.iter().flatten().copied().collect(),
                _ => {
                    let mut out = vec![*a];
                    out.extend(l.lines.iter().flatten().copied());
                    out.push(*b);
                    out
                }
            },
        },
        // Its line on to its landing's end (docs/adr/0146 §4).
        Shape::Leader { pts, .. } => match leader::layout_of(e) {
            Some(l) => leader::drawn_path(pts, &l),
            None => pts.clone(),
        },
        // Its outline, closed (docs/adr/0184 §2); a picture's, the part shown (docs/adr/0192 §4); a raster's frame.
        Shape::Table { .. }
        | Shape::Image { .. }
        | Shape::Raster { .. }
        | Shape::PointCloud { .. } => {
            let mut ring = entity_vertices(e);
            if let Some(&first) = ring.first() {
                ring.push(first);
            }
            ring
        }
        _ => entity_vertices(e),
    }
}

/// Closed ring of a polygon, arcs tessellated: fills, hit tests and hatching.
pub fn polygon_ring(pts: &[Vec2], bulges: Option<&[f64]>) -> Vec<Vec2> {
    if has_bulges(bulges) {
        bulge_path_outline(pts, bulges, true, DEFAULT_STEP)
    } else {
        pts.to_vec()
    }
}

/// Hole rings of a polygon, of every part (arcs tessellated), or a hatch; empty for anything else.
pub fn polygon_holes(e: &Shape) -> Vec<Vec<Vec2>> {
    if is_multi_part(e) {
        return area_parts(e).iter().flat_map(polygon_holes).collect();
    }
    match e {
        Shape::Polygon { holes: Some(h), .. } => h
            .iter()
            .map(|r| polygon_ring(&r.pts, r.bulges.as_deref()))
            .collect(),
        Shape::Hatch { holes: Some(h), .. } => h.clone(),
        _ => Vec::new(),
    }
}

/// An object's parts, each a one-part object of its kind (the first its own
/// fields): an area's (docs/adr/0143), a polyline's and a multi-point
/// object's (docs/adr/0174); any other shape, a one-part object among them,
/// as itself. What holds for one polygon, polyline or point holds part by
/// part: measure, draw, pick and snap so.
pub fn area_parts(e: &Shape) -> Cow<'_, [Shape]> {
    match e {
        Shape::Polygon {
            pts,
            bulges,
            holes,
            parts: Some(parts),
        } if !parts.is_empty() => {
            let mut out = Vec::with_capacity(parts.len() + 1);
            out.push(Shape::Polygon {
                pts: pts.clone(),
                bulges: bulges.clone(),
                holes: holes.clone(),
                parts: None,
            });
            out.extend(parts.iter().map(Part::shape));
            Cow::Owned(out)
        }
        Shape::Polyline {
            pts,
            bulges,
            parts: Some(parts),
            ..
        } if !parts.is_empty() => {
            let mut out = Vec::with_capacity(parts.len() + 1);
            out.push(Shape::Polyline {
                pts: pts.clone(),
                bulges: bulges.clone(),
                holes: None,
                parts: None,
                closed: false,
                widths: None,
            });
            out.extend(parts.iter().map(|q| Shape::Polyline {
                pts: q.pts.clone(),
                bulges: q.bulges.clone(),
                holes: None,
                parts: None,
                closed: false,
                widths: None,
            }));
            Cow::Owned(out)
        }
        Shape::Point {
            p,
            z,
            parts: Some(parts),
        } if !parts.is_empty() => {
            let mut out = Vec::with_capacity(parts.len() + 1);
            out.push(Shape::Point {
                p: *p,
                z: *z,
                parts: None,
            });
            out.extend(parts.iter().map(|q| Shape::Point {
                p: q.p,
                z: q.z,
                parts: None,
            }));
            Cow::Owned(out)
        }
        _ => Cow::Borrowed(std::slice::from_ref(e)),
    }
}

/// What an edit that runs along one ring or path (Kır, Buda, Parçala) says of
/// a multi-part object: it would not know which part, and must not lose the
/// others (docs/adr/0143, 0174).
pub const MULTI_PART_REFUSED: &str =
    "Bu işlem çok parçalı nesnede çalışmaz; önce Parçalara ayır ile parçalarına ayırın.";

/// What an edit that grows or joins at an end (Uzat, Uzat-kısalt, Birleştir, Sürdür) says of
/// a closed polyline (docs/adr/0258 §1).
pub const CLOSED_HAS_NO_END: &str = "Kapalı çoklu çizginin ucu yok; önce Öznitelikler'de Kapalı'yı kapatın ya da bir yerinden Kır ile açın.";

/// What an edge edit (Buda, Uzat, Kır, Ötele) says of a leader: its
/// arrowhead, line, landing and note are one object (docs/adr/0146 §4).
/// `verb`: “budanamaz”, “uzatılamaz” …
pub fn leader_refused(verb: &str) -> String {
    format!("Kılavuz {verb}; önce Patlat (X) ile çizgisine, ok başına ve notuna ayırın.")
}

/// Whether a path runs back to its first vertex: an area's ring, or a closed polyline
/// (docs/adr/0258 §1). A closed polyline is still a line: it has no inside of its own.
pub fn is_closed_path(e: &Shape) -> bool {
    matches!(
        e,
        Shape::Polygon { .. } | Shape::Polyline { closed: true, .. }
    )
}

/// The area a closed path encloses: an area's (its holes out), a closed polyline's ring;
/// none for anything else. What is shown for a closed polyline (docs/adr/0258 §1); its
/// `entity_area` stays none, as a line's (`$alan`, the processing tools).
pub fn enclosed_area(e: &Shape) -> Option<f64> {
    match e {
        Shape::Polyline {
            pts,
            bulges,
            closed: true,
            ..
        } => Some(bulge_ring_area(pts, bulges.as_deref()).abs()),
        // A closed NURBS curve encloses what Green's theorem gives (docs/adr/0259 §2).
        Shape::Nurbs { closed: true, .. } => {
            crate::geom::nurbs::of(e).map(|n| n.signed_area().abs())
        }
        _ => entity_area(e),
    }
}

/// Whether an area, a polyline or a point has parts past its first.
pub fn is_multi_part(e: &Shape) -> bool {
    match e {
        Shape::Polygon { parts: Some(p), .. } | Shape::Polyline { parts: Some(p), .. } => {
            !p.is_empty()
        }
        Shape::Point { parts: Some(p), .. } => !p.is_empty(),
        _ => false,
    }
}

/// One object of `shapes` in order, their parts flattened: the first part's
/// fields its own, the others its parts. All areas give an area
/// (docs/adr/0143), all polylines a polyline, all points a multi-point
/// object (docs/adr/0174); none for nothing, mixed kinds or another kind.
pub fn join_parts(shapes: &[Shape]) -> Option<Shape> {
    let all: Vec<Shape> = shapes
        .iter()
        .flat_map(|s| area_parts(s).into_owned())
        .collect();
    let (first, rest) = all.split_first()?;
    match first {
        Shape::Polygon { .. } => {
            let mut parts = Vec::with_capacity(all.len());
            for s in &all {
                let Shape::Polygon {
                    pts, bulges, holes, ..
                } = s
                else {
                    return None;
                };
                parts.push(Part {
                    pts: pts.clone(),
                    bulges: bulges.clone(),
                    holes: holes.clone(),
                });
            }
            let mut it = parts.into_iter();
            let first = it.next()?;
            let rest: Vec<Part> = it.collect();
            Some(Shape::Polygon {
                pts: first.pts,
                bulges: first.bulges,
                holes: first.holes,
                parts: (!rest.is_empty()).then_some(rest),
            })
        }
        Shape::Polyline {
            pts,
            bulges,
            closed,
            ..
        } => {
            let mut parts = Vec::with_capacity(rest.len());
            for s in rest {
                // A closed line is one part only (docs/adr/0258 §1).
                let Shape::Polyline {
                    pts,
                    bulges,
                    closed: false,
                    ..
                } = s
                else {
                    return None;
                };
                parts.push(Part {
                    pts: pts.clone(),
                    bulges: bulges.clone(),
                    holes: None,
                });
            }
            if *closed && !parts.is_empty() {
                return None;
            }
            Some(Shape::Polyline {
                pts: pts.clone(),
                bulges: bulges.clone(),
                holes: None,
                parts: (!parts.is_empty()).then_some(parts),
                closed: *closed,
                widths: None,
            })
        }
        Shape::Point { p, z, .. } => {
            let mut parts = Vec::with_capacity(rest.len());
            for s in rest {
                let Shape::Point { p, z, .. } = s else {
                    return None;
                };
                parts.push(PointPart { p: *p, z: *z });
            }
            Some(Shape::Point {
                p: *p,
                z: *z,
                parts: (!parts.is_empty()).then_some(parts),
            })
        }
        _ => None,
    }
}

/// Where `index` falls among an area's parts when each part counts
/// `count(part)` indices (its vertices, its edges, its grips): the part and
/// the index within it; none past the last part.
pub fn locate_part(
    parts: &[Shape],
    index: usize,
    count: impl Fn(&Shape) -> usize,
) -> Option<(usize, usize)> {
    let mut i = index;
    for (k, part) in parts.iter().enumerate() {
        let n = count(part);
        if i < n {
            return Some((k, i));
        }
        i -= n;
    }
    None
}

/// A path's outer vertices: a polyline's, or an area part's ring; 0 for
/// anything else. Outer vertex indices count an area's parts so, part after
/// part (docs/adr/0143).
pub fn outer_count(e: &Shape) -> usize {
    match e {
        Shape::Polyline { pts, .. } | Shape::Polygon { pts, .. } => pts.len(),
        _ => 0,
    }
}

/// The object with part `k` (0: the object's own fields) replaced by `part`,
/// a one-part object of its kind; none when `k` is past its parts or `part`
/// is of another kind.
pub fn replace_part(e: &Shape, k: usize, part: Shape) -> Option<Shape> {
    let mut parts = area_parts(e).into_owned();
    *parts.get_mut(k)? = part;
    join_parts(&parts)
}

/// Whether p is inside a path's outer ring and outside its holes, in any of
/// an area's parts (tessellated test).
pub fn inside_polygon(e: &Shape, p: Vec2) -> bool {
    if is_multi_part(e) {
        return area_parts(e).iter().any(|part| inside_polygon(part, p));
    }
    let (pts, bulges, holes) = match e {
        Shape::Polyline {
            pts, bulges, holes, ..
        }
        | Shape::Polygon {
            pts, bulges, holes, ..
        } => (pts, bulges, holes),
        _ => return false,
    };
    point_in_polygon(p, &polygon_ring(pts, bulges.as_deref()))
        && !holes
            .iter()
            .flatten()
            .any(|h| point_in_polygon(p, &polygon_ring(&h.pts, h.bulges.as_deref())))
}

/// Rotated box of a text at the left of its baseline: its letters' advances in the drawing's
/// typeface (`text`), one line tall and a little over for descenders and accents.
pub fn text_box(p: Vec2, text: &str, height: f64, rotation: f64, font: Font) -> Vec<Vec2> {
    TextPlace::line(p, text, height, rotation, None, None).outline(font)
}
