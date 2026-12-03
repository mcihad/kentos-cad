//! Grip points and what moving one means. The
//! order is stable: `move_grip` reads the index the way `entity_grips` lists it.
//! A grip moves in plan: its vertex keeps its Z. The vertex a straight edge's middle makes is where the grip is let
//! go: on the edge it takes the edge's Z there, off it none (docs/adr/0160 §4, 9407 §3 and decision 8).

use crate::api::Op;
use crate::coords::{Coords, z_put_on_segment};
use crate::entity::{
    Entity, Shape, area_parts, dimension_geom, ellipse_geom, is_multi_part, locate_part,
    replace_part,
};
use crate::geom::affine::translation;
use crate::geom::arc::{ArcGeom, arc_end, arc_mid, arc_start, arc_through};
use crate::geom::arrangement::Ring;
use crate::geom::bulge::{bulge_at, bulge_through, is_arc_bulge, segment_mid};
use crate::geom::dimension::{dimension_offset_at, is_new_kind, layout_dimension};
use crate::geom::ellipse::{closest_param, ellipse_from_center, ellipse_point, is_full_ellipse};
use crate::op;
use crate::ops::transform::transform_entity;
use crate::vec2::Vec2;
use kentos_num::{PI, hypot};

/// Construction lines show their direction grip this far (m) from the base point.
const DIRECTION_GRIP: f64 = 10.0;

/// Canonical axis of a full ellipse after the explicitly named source axis grip.
/// Source/target axes are +major, +minor, -major, -minor (0..3).
pub fn ellipse_axis_after_grip(shape: &Shape, index: u8, at: Vec2) -> Option<u8> {
    let Shape::Ellipse {
        c,
        major,
        ratio,
        t0,
        t1,
        ..
    } = shape
    else {
        return None;
    };
    if index > 3 || !is_full_ellipse(&ellipse_geom(*c, *major, *ratio, *t0, *t1)) {
        return None;
    }
    let (end, other) = if index == 0 || index == 2 {
        (
            if index == 0 {
                at
            } else {
                Vec2::new(2. * c.x - at.x, 2. * c.y - at.y)
            },
            hypot(major.x, major.y) * ratio,
        )
    } else {
        (
            Vec2::new(c.x + major.x, c.y + major.y),
            hypot(at.x - c.x, at.y - c.y),
        )
    };
    ellipse_from_center(*c, end, other)?;
    Some(if other.abs() > hypot(end.x - c.x, end.y - c.y) {
        [3, 0, 1, 2][index as usize]
    } else {
        index
    })
}

/// Actual stored axis point, without quarter-turn trigonometric round-off.
pub fn ellipse_axis_point(shape: &Shape, index: u8) -> Option<Vec2> {
    let Shape::Ellipse {
        c,
        major,
        ratio,
        t0,
        t1,
        ..
    } = shape
    else {
        return None;
    };
    if index > 3 || !is_full_ellipse(&ellipse_geom(*c, *major, *ratio, *t0, *t1)) {
        return None;
    }
    let (x, y) = match index {
        0 => (major.x, major.y),
        1 => (-major.y * ratio, major.x * ratio),
        2 => (-major.x, -major.y),
        _ => (major.y * ratio, -major.x * ratio),
    };
    Some(Vec2::new(c.x + x, c.y + y))
}

pub fn entity_grips(e: &Shape) -> Vec<Vec2> {
    // A multi-part object's grips are its parts', part after part (docs/adr/0143, 0174).
    if is_multi_part(e) {
        return area_parts(e).iter().flat_map(entity_grips).collect();
    }
    match e {
        // An insert's one grip is its insertion point (docs/adr/0144 §3).
        Shape::Point { p, .. } | Shape::Text { p, .. } | Shape::Insert { p, .. } => vec![*p],
        // Its top left corner, then each column's right end on its top line (docs/adr/0184 §2).
        Shape::Table { .. } => crate::geom::table::table_geom(e)
            .map(|t| t.grips())
            .unwrap_or_default(),
        // Its frame's corners, the lower left first (docs/adr/0192 §4).
        Shape::Image { .. } => crate::geom::image::Frame::of(e)
            .map(|f| f.corners().to_vec())
            .unwrap_or_default(),
        // None: its place is the file's georeference, not to be pulled by chance (docs/adr/0204 §7).
        Shape::Raster { .. } => Vec::new(),
        // None: a cloud's place is its files' (docs/adr/0207 §3).
        Shape::PointCloud { .. } | Shape::Record {} => Vec::new(),
        // Its path's, as a polyline's: vertices then edges' middles (docs/adr/0339 §1).
        Shape::Wall { .. } => crate::geom::wall::path_of(e)
            .map(|p| entity_grips(&p))
            .unwrap_or_default(),
        // Its middle: dragged, it slides along its wall (docs/adr/0341 §3).
        Shape::Opening { place, .. } => crate::geom::opening::centre(place).into_iter().collect(),
        // A slab's are its rings' as an area's: vertices, edges' middles, holes' vertices (docs/adr/0722 §1).
        Shape::Space { parts, space } if space.slab.is_some() => {
            entity_grips(&crate::geom::space::as_polygon(parts))
        }
        // Its label's place: dragged, the whole space moves (docs/adr/0342 §3).
        Shape::Space { parts, .. } => crate::geom::space::label_at(parts).into_iter().collect(),
        // A grid's ends, a stair's or ramp's walking line's points, a column's centre (docs/adr/0343 §2).
        Shape::Grid { pts, .. }
        | Shape::Stair { pts, .. }
        | Shape::Ramp { pts, .. }
        | Shape::Beam { pts, .. }
        | Shape::Roof { pts, .. }
        | Shape::Railing { pts, .. } => pts.clone(),
        Shape::Column { at, .. } | Shape::Tag { at, .. } => vec![*at],
        Shape::ViewMark { points, .. } => points.clone(),
        Shape::Line { a, b, .. } => vec![*a, *b],
        Shape::Polyline { pts, bulges, .. } | Shape::Polygon { pts, bulges, .. } => {
            // A closed polyline's closing edge has its middle too (docs/adr/0258 §1).
            let ring = crate::entity::is_closed_path(e);
            let n = pts.len();
            let count = if ring { n } else { n.saturating_sub(1) };
            let mut out = pts.to_vec();
            for i in 0..count {
                out.push(segment_mid(
                    pts[i],
                    pts[(i + 1) % n],
                    bulge_at(bulges.as_deref(), i),
                ));
            }
            if let Shape::Polygon {
                holes: Some(hs), ..
            } = e
            {
                out.extend(hs.iter().flat_map(|h| h.pts.iter().copied()));
            }
            out
        }
        Shape::Circle { c, r, .. } => vec![
            *c,
            Vec2::new(c.x + r, c.y),
            Vec2::new(c.x, c.y + r),
            Vec2::new(c.x - r, c.y),
            Vec2::new(c.x, c.y - r),
        ],
        Shape::Arc { c, r, a0, a1, .. } => {
            let g = ArcGeom {
                c: *c,
                r: *r,
                a0: *a0,
                a1: *a1,
            };
            vec![arc_start(&g), arc_mid(&g), arc_end(&g), *c]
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
            if !is_full_ellipse(&g) {
                return vec![*c, ellipse_point(&g, *t0), ellipse_point(&g, *t1)];
            }
            let mut out = vec![*c];
            out.extend((0..4).map(|k| ellipse_point(&g, (k as f64 * PI) / 2.0)));
            out
        }
        Shape::Xline { p, dir } | Shape::Ray { p, dir } => vec![
            *p,
            Vec2::new(p.x + dir.x * DIRECTION_GRIP, p.y + dir.y * DIRECTION_GRIP),
        ],
        Shape::Spline { pts, .. } => pts.to_vec(),
        // Its control points (docs/adr/0259 §2): control vertex grips.
        Shape::Nurbs { ctrl, .. } => ctrl.to_vec(),
        // Its vertices, then the middle of each segment, as a polyline's (docs/adr/0146 §4).
        // Then its other arms' vertices (docs/adr/0326 §1).
        Shape::Leader { pts, arms, .. } => {
            let mut out = pts.clone();
            out.extend(pts.windows(2).map(|s| segment_mid(s[0], s[1], 0.0)));
            out.extend(arms.iter().flatten().flat_map(|a| a.pts.iter().copied()));
            out
        }
        // An exact boundary's outer corners, not its arcs' and curves' chords (docs/adr/0328 §1).
        Shape::Hatch {
            boundary: Some(b), ..
        } if !b.is_empty() && b[0].pts.len() > 1 => b[0].pts.clone(),
        Shape::Hatch { ring, .. } => ring.clone(),
        Shape::Dimension { .. } => dimension_grips(e).into_iter().map(|(p, _)| p).collect(),
    }
}

/// What a dimension's grip moves.
#[derive(Clone, Copy, Debug, PartialEq)]
enum DimensionGrip {
    A,
    B,
    /// The vertex, the arc's centre or the centre shown.
    C,
    /// The dimension line, arc or arrow (`offset`).
    Line,
}

/// A dimension's grips in order: a, b, the line's handle and c; the kinds
/// of docs/adr/0147 §4 their own: an ordinate its line's end (the point
/// stays), an arc length the arc's ends and the dimension arc, a jogged
/// radius the point on the arc, the jog and the centre shown.
fn dimension_grips(e: &Shape) -> Vec<(Vec2, DimensionGrip)> {
    use DimensionGrip::*;
    let Shape::Dimension { a, b, c, style, .. } = e else {
        return Vec::new();
    };
    let Some(l) = dimension_geom(e).and_then(|d| layout_dimension(&d)) else {
        return vec![(*a, A), (*b, B)];
    };
    match style.as_deref() {
        Some("ordinate") => vec![(*b, B)],
        // docs/adr/0322: a centre mark's and an axis's points follow their objects; their grip is how far they reach.
        Some("centerMark" | "centerLine") => vec![(l.handle, Line)],
        Some("elevation") => vec![(*a, A), (*b, B)],
        Some("arcLength") => vec![(*a, A), (*b, B), (l.handle, Line)],
        Some("jogged") => {
            let mut out = vec![(*b, B), (l.handle, Line)];
            out.extend(c.map(|c| (c, C)));
            out
        }
        _ => {
            let mut out = vec![(*a, A), (*b, B), (l.handle, Line)];
            out.extend(c.map(|c| (c, C)));
            out
        }
    }
}

fn segment_count(e: &Shape) -> Option<usize> {
    match e {
        Shape::Polygon { pts, .. }
        | Shape::Polyline {
            pts, closed: true, ..
        } => Some(pts.len()),
        Shape::Polyline { pts, .. } => Some(pts.len().saturating_sub(1)),
        Shape::Leader { pts, .. } => Some(pts.len().saturating_sub(1)),
        _ => None,
    }
}

/// Segment index of a path's mid grip (grip indices after the vertices), else None.
/// A multi-part area's grip counts in its own part (`grip_part` says which).
pub fn mid_grip_segment(e: &Shape, index: usize) -> Option<usize> {
    if is_multi_part(e) {
        let (k, local) = grip_part(e, index)?;
        return mid_grip_segment(&area_parts(e)[k], local);
    }
    let n = match e {
        Shape::Polyline { pts, .. } | Shape::Polygon { pts, .. } => pts.len(),
        Shape::Leader { pts, .. } => pts.len(),
        _ => return None,
    };
    let count = segment_count(e)?;
    (index >= n && index < n + count).then(|| index - n)
}

/// Hole and vertex of a polygon's hole grip (after the outer vertices and mid grips).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoleGrip {
    pub hole: usize,
    pub vertex: usize,
}

crate::json_struct!(HoleGrip { hole, vertex });

/// A multi-part area's grip counts in its own part (`grip_part` says which).
pub fn hole_grip(e: &Shape, index: usize) -> Option<HoleGrip> {
    if is_multi_part(e) {
        let (k, local) = grip_part(e, index)?;
        return hole_grip(&area_parts(e)[k], local);
    }
    let Shape::Polygon {
        pts,
        holes: Some(holes),
        ..
    } = e
    else {
        return None;
    };
    let mut i = index.checked_sub(2 * pts.len())?;
    for (hole, h) in holes.iter().enumerate() {
        if i < h.pts.len() {
            return Some(HoleGrip { hole, vertex: i });
        }
        i -= h.pts.len();
    }
    None
}

fn replace_at(pts: &[Vec2], index: usize, p: Vec2) -> Vec<Vec2> {
    pts.iter()
        .enumerate()
        .map(|(i, &q)| if i == index { p } else { q })
        .collect()
}

/// `pts` with vertex `index` moved in plan to `p`, its Z kept (docs/adr/9407 §3: a plane grip); an index past the end
/// moves none.
fn moved_vertex(pts: &Coords, index: usize, p: Vec2) -> Coords {
    let mut out = pts.clone();
    if index < out.len() {
        out.set(index, p);
    }
    out
}

/// The part of a multi-part area that grip `index` belongs to, and the
/// grip's index within that part as `entity_grips` lists it there; `(0,
/// index)` for any other shape (docs/adr/0143).
pub fn grip_part(e: &Shape, index: usize) -> Option<(usize, usize)> {
    if !is_multi_part(e) {
        return Some((0, index));
    }
    locate_part(&area_parts(e), index, |part| entity_grips(part).len())
}

/// Entity with grip `index` moved to `p` (same id), or None when the result would be degenerate.
pub fn move_grip(e: &Entity, index: usize, p: Vec2) -> Option<Entity> {
    // A multi-part object: the grip's part moves it, the others stay (docs/adr/0143, 0174).
    if is_multi_part(&e.shape) {
        let (k, local) = grip_part(&e.shape, index)?;
        let part = area_parts(&e.shape)[k].clone();
        let moved = move_grip(&Entity::new(part), local, p)?;
        return Some(e.with(replace_part(&e.shape, k, moved.shape)?));
    }
    // A wall's grips are its path's: the path moves as a polyline's and the wall follows it (docs/adr/0339 §1).
    if let Some(path) = crate::geom::wall::path_of(&e.shape) {
        let moved = move_grip(&Entity::new(path), index, p)?;
        return Some(e.with(crate::geom::wall::with_path(&e.shape, moved.shape)?));
    }
    // A slab's grips are its rings' as an area's: they move as a polygon's and the slab keeps the rings
    // (docs/adr/0722 §1); its edge's runs are the document's.
    if let Shape::Space { parts, space } = &e.shape
        && space.slab.is_some()
    {
        let moved = move_grip(
            &Entity::new(crate::geom::space::as_polygon(parts)),
            index,
            p,
        )?;
        let parts = crate::ops::areas::areas_of_entity(&moved.shape);
        if parts.is_empty() {
            return None;
        }
        return Some(e.with(Shape::Space {
            parts,
            space: space.clone(),
        }));
    }
    let shape = match &e.shape {
        Shape::Point { z, .. } => Shape::Point {
            p,
            z: *z,
            parts: None,
        },
        Shape::Insert {
            block,
            scale,
            y_scale,
            rotation,
            mirror,
            attrs,
            places,
            params,
            clip,
            z,
            ..
        } => Shape::Insert {
            params: params.clone(),
            block: block.clone(),
            p,
            scale: *scale,
            y_scale: *y_scale,
            rotation: *rotation,
            mirror: *mirror,
            // A grip moves in plan: the object keeps its plane's Z (docs/adr/9407 §3).
            z: *z,
            attrs: attrs.clone(),
            places: places.clone(),
            clip: clip.clone(),
        },
        Shape::Text {
            text,
            height,
            rotation,
            align,
            width_factor,
            mask,
            box_width,
            line_spacing,
            runs,
            flow,
            face,
            path,
            z,
            ..
        } => Shape::Text {
            p,
            text: text.clone(),
            height: *height,
            rotation: *rotation,
            align: *align,
            width_factor: *width_factor,
            mask: *mask,
            box_width: *box_width,
            line_spacing: *line_spacing,
            runs: runs.clone(),
            flow: flow.clone(),
            face: face.clone(),
            // Its curve is in its frame: it goes with its point (docs/adr/0196 §1).
            path: path.clone(),
            z: *z,
        },
        // Its corner moves it; a column's end on its top line sets the column's width (docs/adr/0184 §2).
        Shape::Table { .. } => crate::geom::table::table_geom(&e.shape)?.moved_grip(index, p)?,
        // No grips (docs/adr/0204 §7, 0207 §3).
        Shape::Raster { .. } | Shape::PointCloud { .. } | Shape::Record {} => return None,
        // Moved above by its path.
        Shape::Wall { .. } => return None,
        // A path's point moves; a column moves whole (docs/adr/0343 §2).
        Shape::Grid { pts, .. }
        | Shape::Stair { pts, .. }
        | Shape::Ramp { pts, .. }
        | Shape::Beam { pts, .. }
        | Shape::Roof { pts, .. }
        | Shape::Railing { pts, .. } => {
            let mut pts = pts.clone();
            *pts.get_mut(index)? = p;
            crate::geom::arch::with_pts(&e.shape, pts)?
        }
        Shape::Column { column, .. } => Shape::Column {
            at: p,
            column: column.clone(),
        },
        Shape::Tag { tag, .. } => Shape::Tag {
            at: p,
            tag: tag.clone(),
        },
        Shape::ViewMark { points, mark } => {
            let mut points = points.clone();
            *points.get_mut(index)? = p;
            Shape::ViewMark {
                points,
                mark: mark.clone(),
            }
        }
        // It moves whole with its label (docs/adr/0342 §3).
        Shape::Space { parts, .. } => {
            let c = crate::geom::space::label_at(parts)?;
            return Some(crate::ops::transform::translate_entity(
                e,
                p.x - c.x,
                p.y - c.y,
            ));
        }
        // Its jambs move with its middle; the document puts them back on its wall (docs/adr/0341 §3).
        Shape::Opening {
            place,
            at,
            width,
            opening,
        } => {
            let c = crate::geom::opening::centre(place)?;
            let (dx, dy) = (p.x - c.x, p.y - c.y);
            Shape::Opening {
                at: *at,
                width: *width,
                place: place
                    .iter()
                    .map(|q| Vec2::new(q.x + dx, q.y + dy))
                    .collect(),
                opening: opening.clone(),
            }
        }
        // The lower left corner moves it; another corner scales it about the lower left, its
        // shape kept (docs/adr/0192 §4).
        Shape::Image { .. } => {
            let f = crate::geom::image::Frame::of(&e.shape)?;
            let corners = f.corners();
            let mut frame = f;
            if index == 0 {
                frame.p = p;
            } else {
                let c = corners.get(index)?;
                let was = kentos_num::hypot(c.x - f.p.x, c.y - f.p.y);
                let now = kentos_num::hypot(p.x - f.p.x, p.y - f.p.y);
                let k = now / was;
                if !(k > 0.0 && k.is_finite()) {
                    return None;
                }
                frame.u = Vec2::new(f.u.x * k, f.u.y * k);
                frame.v = Vec2::new(f.v.x * k, f.v.y * k);
            }
            crate::geom::image::with_frame(&e.shape, &frame)
        }
        // A vertex moves; a segment's middle becomes a new vertex there (docs/adr/0146 §4).
        Shape::Leader {
            arms,
            blocks,
            pts,
            text,
            height,
            rotation,
            arrow,
            arrow_size,
            mask,
            z,
        } => {
            // An arm's vertex (after the first arm's vertices and mid grips).
            let first = pts.len() + pts.len().saturating_sub(1);
            if index >= first {
                let mut arms = arms.clone().unwrap_or_default();
                let mut k = index - first;
                let arm = arms.iter_mut().find(|a| {
                    if k < a.pts.len() {
                        true
                    } else {
                        k -= a.pts.len();
                        false
                    }
                })?;
                arm.pts[k] = p;
                return Some(Entity {
                    shape: Shape::Leader {
                        arms: Some(arms),
                        blocks: blocks.clone(),
                        pts: pts.clone(),
                        text: text.clone(),
                        height: *height,
                        rotation: *rotation,
                        arrow: arrow.clone(),
                        arrow_size: *arrow_size,
                        mask: *mask,
                        z: *z,
                    },
                    rest: e.rest.clone(),
                });
            }
            let pts = match mid_grip_segment(&e.shape, index) {
                Some(seg) => {
                    let mut out = pts[..seg + 1].to_vec();
                    out.push(p);
                    out.extend_from_slice(&pts[seg + 1..]);
                    out
                }
                None if index < pts.len() => replace_at(pts, index, p),
                None => return None,
            };
            Shape::Leader {
                arms: arms.clone(),
                blocks: blocks.clone(),
                pts,
                text: text.clone(),
                height: *height,
                rotation: *rotation,
                arrow: arrow.clone(),
                arrow_size: *arrow_size,
                mask: *mask,
                z: *z,
            }
        }
        // The end moves in plan; both ends keep their Zs.
        Shape::Line { a, b, za, zb } => {
            if index == 0 {
                Shape::Line {
                    a: p,
                    b: *b,
                    za: *za,
                    zb: *zb,
                }
            } else {
                Shape::Line {
                    a: *a,
                    b: p,
                    za: *za,
                    zb: *zb,
                }
            }
        }
        Shape::Polyline {
            pts, bulges, holes, ..
        }
        | Shape::Polygon {
            pts, bulges, holes, ..
        } => {
            let rebuild =
                |pts: Coords, bulges: Option<Vec<f64>>, holes: Option<Vec<Ring>>| match e.shape {
                    Shape::Polygon { .. } => Shape::Polygon {
                        pts,
                        bulges,
                        holes,
                        parts: None,
                    },
                    _ => Shape::Polyline {
                        pts,
                        bulges,
                        holes,
                        parts: None,
                        closed: matches!(e.shape, Shape::Polyline { closed: true, .. }),
                        widths: None,
                    },
                };
            if let Some(hole) = hole_grip(&e.shape, index) {
                let hs = holes
                    .iter()
                    .flatten()
                    .enumerate()
                    .map(|(k, h)| {
                        if k == hole.hole {
                            Ring {
                                pts: moved_vertex(&h.pts, hole.vertex, p),
                                bulges: h.bulges.clone(),
                            }
                        } else {
                            h.clone()
                        }
                    })
                    .collect();
                rebuild(pts.clone(), bulges.clone(), Some(hs))
            } else if let Some(seg) = mid_grip_segment(&e.shape, index) {
                let n = pts.len();
                let a = pts[seg];
                let b = pts[(seg + 1) % n];
                // Arc segment: the arc now passes through p. Straight: p becomes a new vertex.
                if is_arc_bulge(bulge_at(bulges.as_deref(), seg)) {
                    let bulge = bulge_through(a, p, b);
                    let bs = (0..n)
                        .map(|i| {
                            if i == seg {
                                bulge
                            } else {
                                bulge_at(bulges.as_deref(), i)
                            }
                        })
                        .collect();
                    rebuild(pts.clone(), Some(bs), holes.clone())
                } else {
                    // The new vertex is where the grip is let go: on the edge at the edge's Z there, off it without
                    // one (docs/adr/0160 §4, 9407 decision 8).
                    let mut new_pts = pts.clone();
                    let z = z_put_on_segment(a, b, pts.z_at(seg), pts.z_at((seg + 1) % n), p);
                    new_pts.insert(seg + 1, p, z);
                    let new_bulges = bulges.as_ref().map(|b| {
                        let cut = (seg + 1).min(b.len());
                        let mut out = b[..cut].to_vec();
                        out.push(0.0);
                        out.extend_from_slice(&b[cut..]);
                        out
                    });
                    rebuild(new_pts, new_bulges, holes.clone())
                }
            } else {
                rebuild(moved_vertex(pts, index, p), bulges.clone(), holes.clone())
            }
        }
        Shape::Circle { c, r, z } => {
            if index == 0 {
                Shape::Circle { c: p, r: *r, z: *z }
            } else {
                let r = hypot(p.x - c.x, p.y - c.y);
                if !(r > 1e-9) {
                    return None;
                }
                Shape::Circle { c: *c, r, z: *z }
            }
        }
        Shape::Arc { c, r, a0, a1, z } => {
            if index == 3 {
                return Some(transform_entity(e, &translation(p.x - c.x, p.y - c.y)));
            }
            // The arc keeps passing through its other two defining points.
            let g = ArcGeom {
                c: *c,
                r: *r,
                a0: *a0,
                a1: *a1,
            };
            let mut pts = [arc_start(&g), arc_mid(&g), arc_end(&g)];
            if index < 3 {
                pts[index] = p;
            }
            let g = arc_through(pts[0], pts[1], pts[2])?;
            Shape::Arc {
                c: g.c,
                r: g.r,
                a0: g.a0,
                a1: g.a1,
                z: *z,
            }
        }
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            z,
        } => {
            if index == 0 {
                return Some(transform_entity(e, &translation(p.x - c.x, p.y - c.y)));
            }
            let g = ellipse_geom(*c, *major, *ratio, *t0, *t1);
            if !is_full_ellipse(&g) {
                // Arc ends slide along the ellipse.
                let t = closest_param(&ellipse_geom(*c, *major, *ratio, 0.0, 0.0), p);
                return Some(e.with(if index == 1 {
                    Shape::Ellipse {
                        c: *c,
                        major: *major,
                        ratio: *ratio,
                        t0: t,
                        t1: *t1,
                        z: *z,
                    }
                } else {
                    Shape::Ellipse {
                        c: *c,
                        major: *major,
                        ratio: *ratio,
                        t0: *t0,
                        t1: t,
                        z: *z,
                    }
                }));
            }
            let a = hypot(major.x, major.y);
            let b = a * ratio;
            let d = hypot(p.x - c.x, p.y - c.y);
            // Axis ends: 1/3 re-aim and resize the major axis, 2/4 resize the minor one.
            let (axis_end, other_half) = if index == 1 || index == 3 {
                (
                    if index == 1 {
                        p
                    } else {
                        Vec2::new(2.0 * c.x - p.x, 2.0 * c.y - p.y)
                    },
                    b,
                )
            } else {
                (Vec2::new(c.x + major.x, c.y + major.y), d)
            };
            let g = ellipse_from_center(*c, axis_end, other_half)?;
            // The constructor canonicalises the longer radius onto the major axis.
            // Its +90° basis change needs a -90° parameter change, otherwise an
            // existing Start/End bond jumps to a different point on this closed curve.
            let shift = if other_half.abs() > hypot(axis_end.x - c.x, axis_end.y - c.y) {
                PI / 2.0
            } else {
                0.0
            };
            Shape::Ellipse {
                c: g.c,
                major: g.major,
                ratio: g.ratio,
                t0: t0 - shift,
                t1: t1 - shift,
                z: *z,
            }
        }
        Shape::Xline { p: base, dir } | Shape::Ray { p: base, dir } => {
            let ray = matches!(e.shape, Shape::Ray { .. });
            let (np, nd) = if index == 0 {
                (p, *dir)
            } else {
                let l = hypot(p.x - base.x, p.y - base.y);
                if !(l > 1e-9) {
                    return None;
                }
                (*base, Vec2::new((p.x - base.x) / l, (p.y - base.y) / l))
            };
            if ray {
                Shape::Ray { p: np, dir: nd }
            } else {
                Shape::Xline { p: np, dir: nd }
            }
        }
        Shape::Spline { pts, closed } => Shape::Spline {
            pts: moved_vertex(pts, index, p),
            closed: *closed,
        },
        // A control point moved: the curve follows it; its fit points no longer describe it (docs/adr/0259 §2).
        Shape::Nurbs {
            degree,
            ctrl,
            knots,
            weights,
            closed,
            periodic,
            ..
        } => Shape::Nurbs {
            degree: *degree,
            ctrl: moved_vertex(ctrl, index, p),
            knots: knots.clone(),
            weights: weights.clone(),
            closed: *closed,
            periodic: *periodic,
            fit: None,
            fit_tolerance: None,
            tangents: None,
        },
        // A grip on an exact boundary moves its corner (docs/adr/0328 §1); the document draws the ring again.
        Shape::Hatch {
            pattern,
            assoc,
            boundary: Some(b),
            z,
            ..
        } if !b.is_empty() && b[0].pts.len() > 1 => {
            let moved = crate::geom::hatch_boundary::moved_point(b, index, p)?;
            // The ring drawn from it at once: the preview shows the edit.
            let (ring, drawn_holes) = crate::geom::hatch_boundary::rings(&moved);
            Shape::Hatch {
                ring,
                holes: (!drawn_holes.is_empty()).then_some(drawn_holes),
                pattern: pattern.clone(),
                assoc: assoc.clone(),
                boundary: Some(moved),
                z: *z,
            }
        }
        // A grip moves a drawn ring's vertex: the exact boundary no longer holds.
        Shape::Hatch {
            ring,
            holes,
            pattern,
            assoc,
            z,
            ..
        } => Shape::Hatch {
            boundary: None,
            ring: replace_at(ring, index, p),
            holes: holes.clone(),
            pattern: pattern.clone(),
            assoc: assoc.clone(),
            z: *z,
        },
        Shape::Dimension {
            a,
            b,
            offset,
            height,
            text,
            style,
            angle,
            c,
            mask,
            za,
            zb,
            look,
        } => {
            let d = |a: Vec2, b: Vec2, offset: f64, c: Option<Vec2>| Shape::Dimension {
                a,
                b,
                offset,
                height: *height,
                text: text.clone(),
                style: style.clone(),
                angle: *angle,
                c,
                mask: *mask,
                za: *za,
                zb: *zb,
                look: look.clone(),
            };
            let grip = dimension_grips(&e.shape).get(index)?.1;
            // An arc length's ends stay on its arc, a jogged radius's point on its circle (docs/adr/0147 §4).
            let onto = |centre: Vec2, r: f64| {
                let l = hypot(p.x - centre.x, p.y - centre.y);
                (l > 1e-9).then(|| {
                    Vec2::new(
                        centre.x + ((p.x - centre.x) / l) * r,
                        centre.y + ((p.y - centre.y) / l) * r,
                    )
                })
            };
            let moved = match (style.as_deref(), grip) {
                (Some("arcLength"), DimensionGrip::A | DimensionGrip::B) => {
                    let centre = (*c)?;
                    let q = onto(centre, hypot(a.x - centre.x, a.y - centre.y))?;
                    if grip == DimensionGrip::A {
                        d(q, *b, *offset, *c)
                    } else {
                        d(*a, q, *offset, *c)
                    }
                }
                (Some("jogged"), DimensionGrip::B) => {
                    d(*a, onto(*a, hypot(b.x - a.x, b.y - a.y))?, *offset, *c)
                }
                (_, DimensionGrip::A) => {
                    if !(hypot(b.x - p.x, b.y - p.y) > 1e-9) {
                        return None;
                    }
                    d(p, *b, *offset, *c)
                }
                (_, DimensionGrip::B) => {
                    if !(hypot(p.x - a.x, p.y - a.y) > 1e-9) {
                        return None;
                    }
                    d(*a, p, *offset, *c)
                }
                (_, DimensionGrip::C) => d(*a, *b, *offset, Some(p)),
                (_, DimensionGrip::Line) => d(
                    *a,
                    *b,
                    dimension_offset_at(&dimension_geom(&e.shape)?, p),
                    *c,
                ),
            };
            // A new kind's grip may not take it where it cannot be drawn.
            if is_new_kind(style.as_deref())
                && dimension_geom(&moved)
                    .and_then(|g| layout_dimension(&g))
                    .is_none()
            {
                return None;
            }
            moved
        }
    };
    Some(e.with(shape))
}

pub(crate) static OPS: &[Op] = &[
    op!("entityGrips", |e: Entity| entity_grips(&e.shape)),
    op!("moveGrip", |e: Entity, index: usize, p: Vec2| move_grip(
        &e, index, p
    )),
    op!(
        "midGripSegment",
        |e: Entity, index: usize| mid_grip_segment(&e.shape, index)
    ),
    op!("holeGrip", |e: Entity, index: usize| hole_grip(
        &e.shape, index
    )),
];
