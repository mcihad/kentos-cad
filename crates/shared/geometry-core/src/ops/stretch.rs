//! Stretch, "Esnet": vertices inside the
//! crossing window move by (dx, dy), the rest stay; None when none of the
//! entity's vertices lies in the window (an arc's are its ends: one moving
//! keeps its chord height, docs/adr/0297 §1). A vertex moves in plan and keeps its Z (docs/adr/9407 §3).

use crate::api::Op;
use crate::coords::Coords;
use crate::entity::{Entity, Part, Shape, entity_geometry};
use crate::geom::arc::{ArcGeom, arc_end, arc_mid, arc_start, arc_through};
use crate::geom::arrangement::Ring;
use crate::geometry::Bounds;
use crate::op;
use crate::vec2::Vec2;
use kentos_num::hypot;

fn inside(p: Vec2, r: &Bounds) -> bool {
    p.x >= r.min_x && p.x <= r.max_x && p.y >= r.min_y && p.y <= r.max_y
}

/// `pts` with `mv` moving their places, every vertex's Z kept.
fn moved(pts: &Coords, mv: impl Fn(Vec2) -> Vec2) -> Coords {
    let mut out = pts.clone();
    out.map_xy(mv);
    out
}

/// The middle of the arc from `s2` to `f2` whose chord height and side are those of the arc from `s` through `m` to
/// `f`; none when the new chord has no length.
fn with_height(s: Vec2, m: Vec2, f: Vec2, s2: Vec2, f2: Vec2) -> Option<Vec2> {
    let (cx, cy) = ((s.x + f.x) / 2.0, (s.y + f.y) / 2.0);
    let height = hypot(m.x - cx, m.y - cy);
    // Which side of the chord from s to f the middle is on: +1 its left.
    let side = if (f.x - s.x) * (m.y - s.y) - (f.y - s.y) * (m.x - s.x) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let (ux, uy) = (f2.x - s2.x, f2.y - s2.y);
    let length = hypot(ux, uy);
    if length == 0.0 {
        return None;
    }
    let k = side * height / length;
    Some(Vec2::new(
        (s2.x + f2.x) / 2.0 - uy * k,
        (s2.y + f2.y) / 2.0 + ux * k,
    ))
}

pub fn stretch_entity(e: &Entity, r: &Bounds, dx: f64, dy: f64) -> Option<Entity> {
    let mv = |p: Vec2| {
        if inside(p, r) {
            Vec2::new(p.x + dx, p.y + dy)
        } else {
            p
        }
    };
    let any = |pts: &[Vec2]| pts.iter().any(|&p| inside(p, r));
    let geom = entity_geometry(e);
    let shape = match &geom.shape {
        // A multi-point object's points in the window move (docs/adr/0174).
        Shape::Point { p, z, parts } => {
            let in_parts = parts.iter().flatten().any(|q| inside(q.p, r));
            (inside(*p, r) || in_parts).then(|| Shape::Point {
                p: mv(*p),
                z: *z,
                parts: parts.as_ref().map(|ps| {
                    ps.iter()
                        .map(|q| crate::entity::PointPart { p: mv(q.p), z: q.z })
                        .collect()
                }),
            })?
        }
        Shape::Text { p, .. } => inside(*p, r).then(|| {
            let mut moved = geom.shape.clone();
            if let Shape::Text { p: at, .. } = &mut moved {
                *at = mv(*p);
            }
            moved
        })?,
        // A raster moves whole when its first pixel's corner is in the window (docs/adr/0204 §7).
        Shape::Raster { affine, .. } => {
            let o = Vec2::new(affine[0], affine[3]);
            inside(o, r).then(|| {
                let to = mv(o);
                crate::ops::transform::transform_shape(
                    &geom.shape,
                    &crate::geom::affine::translation(to.x - o.x, to.y - o.y),
                )
            })?
        }
        // A cloud's place is its files' (docs/adr/0207 §3): it stays.
        Shape::PointCloud { .. } | Shape::Record {} => return None,
        // A slab's vertices in the window move as an area's (docs/adr/0722 §1); its edge's runs are the document's.
        Shape::Space { parts, space } if space.slab.is_some() => {
            let moved = stretch_entity(
                &Entity::new(crate::geom::space::as_polygon(parts)),
                r,
                dx,
                dy,
            )?;
            let parts = crate::ops::areas::areas_of_entity(&moved.shape);
            (!parts.is_empty()).then(|| Shape::Space {
                parts,
                space: space.clone(),
            })?
        }
        // It moves whole when its label is in the window (docs/adr/0342 §3).
        Shape::Space { parts, .. } => {
            let c = crate::geom::space::label_at(parts)?;
            inside(c, r).then(|| {
                crate::ops::transform::translate_entity(&Entity::new(geom.shape.clone()), dx, dy)
                    .shape
            })?
        }
        // It moves whole when its middle is in the window; the document puts it back on its wall (docs/adr/0341 §3).
        Shape::Opening { place, .. } => {
            let c = crate::geom::opening::centre(place)?;
            inside(c, r).then(|| {
                crate::ops::transform::translate_entity(&Entity::new(geom.shape.clone()), dx, dy)
                    .shape
            })?
        }
        // A grid's, stair's or ramp's points in the window move; a column moves whole when its reference point is
        // (docs/adr/0343 §2, 0725 §2).
        Shape::Grid { pts, .. }
        | Shape::Stair { pts, .. }
        | Shape::Ramp { pts, .. }
        | Shape::Beam { pts, .. }
        | Shape::Roof { pts, .. }
        | Shape::Railing { pts, .. } => any(pts).then(|| {
            crate::geom::arch::with_pts(&geom.shape, pts.iter().map(|&p| mv(p)).collect())
        })??,
        Shape::Column { at, column } => inside(*at, r).then(|| Shape::Column {
            at: mv(*at),
            column: column.clone(),
        })?,
        // A tag moves whole when its middle is (docs/adr/0344 §1).
        Shape::Tag { at, tag } => inside(*at, r).then(|| Shape::Tag {
            at: mv(*at),
            tag: tag.clone(),
        })?,
        // A view mark's points inside the window move; a detail's bubble with its middle (docs/adr/0345 §1).
        Shape::ViewMark { points, mark } => {
            if !points.iter().any(|p| inside(*p, r)) {
                return None;
            }
            let mut mark = mark.clone();
            if let (Some(a), Some(c)) = (mark.at, points.first())
                && inside(*c, r)
            {
                mark.at = Some(mv(a));
            }
            Shape::ViewMark {
                points: points
                    .iter()
                    .map(|p| if inside(*p, r) { mv(*p) } else { *p })
                    .collect(),
                mark,
            }
        }
        // Its path's vertices in the window move, as a polyline's; the wall follows its path (docs/adr/0339 §1).
        Shape::Wall { .. } => {
            let path = crate::geom::wall::path_of(&geom.shape)?;
            let moved = stretch_entity(&Entity::new(path), r, dx, dy)?;
            crate::geom::wall::with_path(&geom.shape, moved.shape)?
        }
        // A table moves whole when its top left corner is in the window (docs/adr/0184 §2).
        Shape::Table { p, .. } | Shape::Image { p, .. } => inside(*p, r).then(|| {
            let mut moved = geom.shape.clone();
            if let Shape::Table { p: at, .. } | Shape::Image { p: at, .. } = &mut moved {
                *at = mv(*p);
            }
            moved
        })?,
        Shape::Line { a, b, za, zb } => any(&[*a, *b]).then(|| Shape::Line {
            a: mv(*a),
            b: mv(*b),
            za: *za,
            zb: *zb,
        })?,
        // A block moves whole when its insertion point is in the window (docs/adr/0144).
        Shape::Insert {
            params,
            block,
            p,
            scale,
            y_scale,
            rotation,
            mirror,
            z,
            attrs,
            places,
            clip,
        } => inside(*p, r).then(|| Shape::Insert {
            params: params.clone(),
            block: block.clone(),
            p: mv(*p),
            scale: *scale,
            y_scale: *y_scale,
            rotation: *rotation,
            mirror: *mirror,
            // Esnet moves in plan: a plane's Z stays (docs/adr/9407 §3).
            z: *z,
            attrs: attrs.clone(),
            places: places.clone(),
            clip: clip.clone(),
        })?,
        // Arc segments keep their bulge, so they bend with their moved ends;
        // every part of a multi-part polyline so (docs/adr/0174).
        Shape::Polyline {
            pts,
            bulges,
            holes,
            parts,
            closed,
            widths,
        } => {
            (any(pts) || parts.iter().flatten().any(|q| any(&q.pts))).then(|| Shape::Polyline {
                pts: moved(pts, mv),
                bulges: bulges.clone(),
                holes: holes.clone(),
                parts: parts.as_ref().map(|ps| {
                    ps.iter()
                        .map(|q| Part {
                            pts: moved(&q.pts, mv),
                            bulges: q.bulges.clone(),
                            holes: None,
                        })
                        .collect()
                }),
                closed: *closed,
                widths: widths.clone(),
            })?
        }
        Shape::Spline { pts, closed } => any(pts).then(|| Shape::Spline {
            pts: moved(pts, mv),
            closed: *closed,
        })?,
        // Its control points in the window move (docs/adr/0259 §2).
        Shape::Nurbs {
            degree,
            ctrl,
            knots,
            weights,
            closed,
            periodic,
            fit,
            fit_tolerance,
            tangents,
        } => any(ctrl).then(|| {
            // All of it in the window: a move, so its fit points move with it; else they are dropped.
            let all = ctrl.iter().all(|&p| inside(p, r));
            Shape::Nurbs {
                degree: *degree,
                ctrl: moved(ctrl, mv),
                knots: knots.clone(),
                weights: weights.clone(),
                closed: *closed,
                periodic: *periodic,
                fit: if all {
                    fit.as_ref().map(|f| moved(f, mv))
                } else {
                    None
                },
                fit_tolerance: if all { *fit_tolerance } else { None },
                tangents: if all { *tangents } else { None },
            }
        })?,
        // Its vertices in the window move; the landing and the note follow the last (docs/adr/0146 §4).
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
        } => (any(pts) || arms.iter().flatten().any(|a| any(&a.pts))).then(|| Shape::Leader {
            arms: arms.as_ref().map(|list| {
                list.iter()
                    .map(|a| crate::geom::leader::Arm {
                        pts: a.pts.iter().map(|&p| mv(p)).collect(),
                    })
                    .collect()
            }),
            blocks: blocks.clone(),
            pts: pts.iter().map(|&p| mv(p)).collect(),
            text: text.clone(),
            height: *height,
            rotation: *rotation,
            arrow: arrow.clone(),
            arrow_size: *arrow_size,
            mask: *mask,
            z: *z,
        })?,
        Shape::Polygon {
            pts,
            bulges,
            holes,
            parts,
        } => {
            let touched = |pts: &[Vec2], holes: &Option<Vec<Ring>>| {
                any(pts) || holes.iter().flatten().any(|h| any(&h.pts))
            };
            // Every part of a multi-part area moves the vertices it has in the window (docs/adr/0143).
            if !touched(pts, holes) && !parts.iter().flatten().any(|p| touched(&p.pts, &p.holes)) {
                return None;
            }
            let moved_holes = |holes: &Option<Vec<Ring>>| {
                holes.as_ref().map(|hs| {
                    hs.iter()
                        .map(|h| Ring {
                            pts: moved(&h.pts, mv),
                            bulges: h.bulges.clone(),
                        })
                        .collect()
                })
            };
            Shape::Polygon {
                pts: moved(pts, mv),
                bulges: bulges.clone(),
                holes: moved_holes(holes),
                parts: parts.as_ref().map(|ps| {
                    ps.iter()
                        .map(|p| Part {
                            pts: moved(&p.pts, mv),
                            bulges: p.bulges.clone(),
                            holes: moved_holes(&p.holes),
                        })
                        .collect()
                }),
            }
        }
        Shape::Hatch {
            ring,
            holes,
            pattern,
            assoc,
            boundary,
            z,
        } => {
            if !any(ring) && !holes.iter().flatten().any(|h| any(h)) {
                return None;
            }
            // The exact boundary moves its points in the window too (docs/adr/0328 §1); a curve whose ends part drops it.
            let inside_r = |p: Vec2| inside(p, r);
            let boundary = boundary.as_ref().and_then(|b| {
                crate::geom::hatch_boundary::stretched(b, &inside_r, Vec2::new(dx, dy))
            });
            Shape::Hatch {
                boundary,
                ring: ring.iter().map(|&p| mv(p)).collect(),
                holes: holes.as_ref().map(|hs| {
                    hs.iter()
                        .map(|h| h.iter().map(|&p| mv(p)).collect())
                        .collect()
                }),
                pattern: pattern.clone(),
                assoc: assoc.clone(),
                z: *z,
            }
        }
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
            let touched = match c {
                Some(c) => any(&[*a, *b, *c]),
                None => any(&[*a, *b]),
            };
            touched.then(|| Shape::Dimension {
                a: mv(*a),
                b: mv(*b),
                offset: *offset,
                height: *height,
                text: text.clone(),
                style: style.clone(),
                angle: *angle,
                c: c.map(&mv),
                mask: *mask,
                za: *za,
                zb: *zb,
                look: look.clone(),
            })?
        }
        Shape::Circle { c, r: radius, z } => inside(*c, r).then(|| Shape::Circle {
            c: mv(*c),
            r: *radius,
            z: *z,
        })?,
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            z,
        } => inside(*c, r).then(|| Shape::Ellipse {
            c: mv(*c),
            major: *major,
            ratio: *ratio,
            t0: *t0,
            t1: *t1,
            z: *z,
        })?,
        Shape::Xline { p, dir } => inside(*p, r).then(|| Shape::Xline {
            p: mv(*p),
            dir: *dir,
        })?,
        Shape::Ray { p, dir } => inside(*p, r).then(|| Shape::Ray {
            p: mv(*p),
            dir: *dir,
        })?,
        Shape::Arc {
            c,
            r: radius,
            a0,
            a1,
            z,
        } => {
            let g = ArcGeom {
                c: *c,
                r: *radius,
                a0: *a0,
                a1: *a1,
            };
            let s = arc_start(&g);
            let m = arc_mid(&g);
            let f = arc_end(&g);
            let in_s = inside(s, r);
            let in_f = inside(f, r);
            // Only the ends are the arc's vertices (docs/adr/0297 §1): a window over its middle alone leaves it.
            if !in_s && !in_f {
                return None;
            }
            // Both ends: the arc moves. One end: the chord height (sagitta) stays, on the same side of the
            // chord.
            let mid = if in_s && in_f {
                mv(m)
            } else {
                with_height(s, m, f, mv(s), mv(f))?
            };
            let g2 = arc_through(mv(s), mid, mv(f))?;
            // A new arc object.
            return Some(Entity::new(Shape::Arc {
                c: g2.c,
                r: g2.r,
                a0: g2.a0,
                a1: g2.a1,
                z: *z,
            }));
        }
    };
    Some(geom.with(shape))
}

pub(crate) static OPS: &[Op] =
    &[op!("stretchEntity", |e: Entity,
                            r: Bounds,
                            dx: f64,
                            dy: f64| {
        stretch_entity(&e, &r, dx, dy)
    })];
