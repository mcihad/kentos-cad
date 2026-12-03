//! A similarity transform (move, rotate, uniform scale, mirror) applied to
//! any entity, in plan: each vertex keeps its Z, and a scale scales none
//! (docs/adr/9407 §7). The result keeps the id and every other field. Under a reflection a text's way is the policy's
//! (docs/adr/0292, the DXF's MIRRTEXT): readable (the default, MIRRTEXT = 0)
//! takes the text to its mirrored place reading upright, its alignment
//! turned so that it fills that place; mirrored turns it with the drawing.
//! A text's words and a block's attribute values never change.

use crate::api::Op;
use crate::coords::Coords;
use crate::entity::{Entity, HatchAssoc, Part, PointPart, Shape, ellipse_geom};
use crate::geom::affine::{Affine, apply, apply_linear, is_reflection, length_scale, translation};
use crate::geom::arc::{ArcGeom, arc_end, arc_start, norm_angle};
use crate::geom::arrangement::Ring;
use crate::geom::ellipse::is_full_ellipse;
use crate::geom::hatch_pattern::carried;
use crate::op;
use crate::text::{Font, TextAlign};
use crate::vec2::Vec2;
use kentos_num::{PI, atan2, cos, given_or, hypot, sin};

/// How a reflection treats texts (docs/adr/0292): the DXF's MIRRTEXT.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextPolicy {
    /// MIRRTEXT = 0: in its mirrored place, reading upright; never upside down.
    #[default]
    Readable,
    /// MIRRTEXT = 1 as far as a text without reversed letters goes: it turns with the drawing, its baseline's
    /// image read backwards, upside down when that points west.
    Mirrored,
    /// The frozen rule of the shared record (docs/adr/0292): half a turn more, the alignment kept. Only its call
    /// table (`transformEntity`) uses it.
    Web,
}

/// A direction in degrees from 0 up to 360 (`a % 360`, plus a turn below 0).
fn turn_of(a: f64) -> f64 {
    let t = a % 360.0;
    if t < 0.0 { t + 360.0 } else { t }
}

/// Whether a direction (degrees, 0 up to 360) reads upside down: over 90° and at most 270° (ADR 0145 §3).
fn upside_down(d: f64) -> bool {
    d > 90.0 && d <= 270.0
}

/// Left and right swapped: the text's box reflected across its own vertical through its point.
pub fn align_swapped_across(align: Option<TextAlign>) -> Option<TextAlign> {
    crate::text::along::swapped(align, false)
}

/// Top and bottom swapped (the baseline and the bottom become the top, the top the baseline, the middle stays):
/// the text's box reflected across its own baseline.
pub fn align_swapped_up(align: Option<TextAlign>) -> Option<TextAlign> {
    use TextAlign::*;
    match align {
        None | Some(BottomLeft) => Some(TopLeft),
        Some(BaselineCenter) | Some(BottomCenter) => Some(TopCenter),
        Some(BaselineRight) | Some(BottomRight) => Some(TopRight),
        Some(TopLeft) => None,
        Some(TopCenter) => Some(BaselineCenter),
        Some(TopRight) => Some(BaselineRight),
        middle => middle,
    }
}

/// A text's turn (degrees) and alignment under `m` (docs/adr/0292). Without a reflection, its baseline's
/// direction mapped. Under one, the text's frame comes out left-handed: one of its axes is turned back. Readable
/// turns back the one that leaves it upright: its baseline when the baseline's image reads upside down (a half
/// turn more, left and right swapped), else its up (the baseline's image, top and bottom swapped). Mirrored
/// always turns back the baseline.
pub fn text_frame(
    rotation: f64,
    align: Option<TextAlign>,
    m: &Affine,
    policy: TextPolicy,
) -> (f64, Option<TextAlign>, bool) {
    let rad = (rotation * PI) / 180.0;
    let dir = apply_linear(m, Vec2::new(cos(rad), sin(rad)));
    let raw = (atan2(dir.y, dir.x) * 180.0) / PI;
    if !is_reflection(m) {
        return (((raw % 360.0) + 360.0) % 360.0, align, false);
    }
    if policy == TextPolicy::Web {
        let rot = raw + 180.0;
        return (((rot % 360.0) + 360.0) % 360.0, align, false);
    }
    let r = turn_of(raw);
    if policy == TextPolicy::Readable && !upside_down(r) {
        (r, align_swapped_up(align), true)
    } else {
        (turn_of(r + 180.0), align_swapped_across(align), false)
    }
}

fn angle_of(c: Vec2, p: Vec2) -> f64 {
    norm_angle(atan2(p.y - c.y, p.x - c.x))
}

/// Vertices moved in plan by `m`, each keeping its Z (docs/adr/9407 §7: Taşı, döndür, aynala; Ölçekle scales no Z).
fn moved(pts: &Coords, m: &Affine) -> Coords {
    let mut out = pts.clone();
    out.map_xy(|p| apply(m, p));
    out
}

/// A ring's vertices transformed, each keeping its Z; a reflection turns every arc segment the other way.
fn transform_ring(
    pts: &Coords,
    bulges: &Option<Vec<f64>>,
    m: &Affine,
) -> (Coords, Option<Vec<f64>>) {
    let pts = moved(pts, m);
    let bulges = bulges.as_ref().map(|b| {
        if is_reflection(m) {
            b.iter().map(|&x| -x).collect()
        } else {
            b.clone()
        }
    });
    (pts, bulges)
}

/// A polygon's or a part's holes under `m`.
fn transform_holes(holes: &Option<Vec<Ring>>, m: &Affine) -> Option<Vec<Ring>> {
    holes.as_ref().map(|hs| {
        hs.iter()
            .map(|h| {
                let (pts, bulges) = transform_ring(&h.pts, &h.bulges, m);
                Ring { pts, bulges }
            })
            .collect()
    })
}

/// The geometry `s` under `m`. The store transforms its own copies of the
/// objects with it (move, copy, arrays and paste answer packed, without the
/// objects crossing as JSON; `Store::transform_packed`).
pub fn transform_shape(shape: &Shape, m: &Affine) -> Shape {
    transform_shape_with(shape, m, TextPolicy::Readable)
}

/// [`transform_shape`] with a reflection's text policy (docs/adr/0292).
pub fn transform_shape_with(shape: &Shape, m: &Affine, policy: TextPolicy) -> Shape {
    transform_shape_in(shape, m, policy, Font::DEFAULT)
}

/// A drawing's actual font must be supplied when a Unicode text inherits it.
/// Legacy transforms and the frozen web policy retain their existing rules.
pub fn transform_shape_in(shape: &Shape, m: &Affine, policy: TextPolicy, font: Font) -> Shape {
    let s = length_scale(m);
    let mut transformed = match shape {
        Shape::Point { p, z, parts } => Shape::Point {
            p: apply(m, *p),
            z: *z,
            // Every point of a multi-point object (docs/adr/0174).
            parts: parts.as_ref().map(|ps| {
                ps.iter()
                    .map(|q| PointPart {
                        p: apply(m, q.p),
                        z: q.z,
                    })
                    .collect()
            }),
        },
        Shape::Line { a, b, za, zb } => Shape::Line {
            a: apply(m, *a),
            b: apply(m, *b),
            za: *za,
            zb: *zb,
        },
        Shape::Polyline {
            pts,
            bulges,
            holes,
            parts,
            closed,
            widths,
        } => {
            let (pts, bulges) = transform_ring(pts, bulges, m);
            // Only a polygon's holes are transformed (a polyline has none to speak of).
            // Every part of a multi-part polyline, as the first (docs/adr/0174).
            let parts = parts.as_ref().map(|ps| {
                ps.iter()
                    .map(|p| {
                        let (pts, bulges) = transform_ring(&p.pts, &p.bulges, m);
                        Part {
                            pts,
                            bulges,
                            holes: None,
                        }
                    })
                    .collect()
            });
            Shape::Polyline {
                pts,
                bulges,
                holes: holes.clone(),
                parts,
                closed: *closed,
                // Widths are lengths: they scale with the drawing (docs/adr/0258 §2).
                widths: widths.as_ref().map(|ws| {
                    let k = length_scale(m);
                    ws.iter().map(|[a, b]| [a * k, b * k]).collect()
                }),
            }
        }
        Shape::Polygon {
            pts,
            bulges,
            holes,
            parts,
        } => {
            let (pts, bulges) = transform_ring(pts, bulges, m);
            let holes = transform_holes(holes, m);
            // Every part of a multi-part area, as the first (docs/adr/0143).
            let parts = parts.as_ref().map(|ps| {
                ps.iter()
                    .map(|p| {
                        let (pts, bulges) = transform_ring(&p.pts, &p.bulges, m);
                        Part {
                            pts,
                            bulges,
                            holes: transform_holes(&p.holes, m),
                        }
                    })
                    .collect()
            });
            Shape::Polygon {
                pts,
                bulges,
                holes,
                parts,
            }
        }
        // A plane's Z stays: the affine is in plan, and a scale does not scale Z (docs/adr/9407 §7, decision 3).
        Shape::Circle { c, r, z } => Shape::Circle {
            c: apply(m, *c),
            r: r * s,
            z: *z,
        },
        Shape::Arc { c, r, a0, a1, z } => {
            let g = ArcGeom {
                c: *c,
                r: *r,
                a0: *a0,
                a1: *a1,
            };
            let c = apply(m, *c);
            let start = apply(m, arc_start(&g));
            let end = apply(m, arc_end(&g));
            // A reflection reverses orientation; swap so the arc stays CCW.
            if is_reflection(m) {
                Shape::Arc {
                    c,
                    r: r * s,
                    a0: angle_of(c, end),
                    a1: angle_of(c, start),
                    z: *z,
                }
            } else {
                Shape::Arc {
                    c,
                    r: r * s,
                    a0: angle_of(c, start),
                    a1: angle_of(c, end),
                    z: *z,
                }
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
            let new_major = apply_linear(m, *major);
            // A reflection runs the parameter the other way: t → −t keeps the arc counter-clockwise.
            if !is_reflection(m) || is_full_ellipse(&ellipse_geom(*c, *major, *ratio, *t0, *t1)) {
                Shape::Ellipse {
                    c: apply(m, *c),
                    major: new_major,
                    ratio: *ratio,
                    t0: *t0,
                    t1: *t1,
                    z: *z,
                }
            } else {
                Shape::Ellipse {
                    c: apply(m, *c),
                    major: new_major,
                    ratio: *ratio,
                    t0: norm_angle(-t1),
                    t1: norm_angle(-t0),
                    z: *z,
                }
            }
        }
        Shape::Xline { p, dir } | Shape::Ray { p, dir } => {
            let d = apply_linear(m, *dir);
            let l = given_or(hypot(d.x, d.y), 1.0);
            let (p, dir) = (apply(m, *p), Vec2::new(d.x / l, d.y / l));
            if matches!(shape, Shape::Ray { .. }) {
                Shape::Ray { p, dir }
            } else {
                Shape::Xline { p, dir }
            }
        }
        Shape::Spline { pts, closed } => Shape::Spline {
            pts: moved(pts, m),
            closed: *closed,
        },
        // A NURBS curve is affine-invariant: its control points, fit points and tangents mapped,
        // its knots and weights kept, are the transformed curve exactly (docs/adr/0259 §2).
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
        } => Shape::Nurbs {
            degree: *degree,
            ctrl: moved(ctrl, m),
            knots: knots.clone(),
            weights: weights.clone(),
            closed: *closed,
            periodic: *periodic,
            fit: fit.as_ref().map(|f| moved(f, m)),
            fit_tolerance: fit_tolerance.map(|t| t * s),
            tangents: tangents.map(|ts| {
                ts.map(|t| {
                    t.map(|t| {
                        let d = crate::geom::affine::apply_linear(m, t);
                        let l = kentos_num::hypot(d.x, d.y);
                        if l > 0.0 {
                            Vec2::new(d.x / l, d.y / l)
                        } else {
                            d
                        }
                    })
                })
            }),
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
            let st = style.as_deref().unwrap_or("aligned");
            let (mask, za, zb) = (*mask, *za, *zb);
            let flip = is_reflection(m);
            let na = apply(m, *a);
            let nb = apply(m, *b);
            let height = height * s;
            let c = c.map(|c| apply(m, c));
            let (text, style) = (text.clone(), style.clone());
            if st == "angular" || st == "arcLength" {
                // An angle (an arc) stays counter-clockwise from a to b: a reflection swaps the arms (ends).
                let (a, b) = if flip { (nb, na) } else { (na, nb) };
                Shape::Dimension {
                    a,
                    b,
                    offset: offset * s,
                    height,
                    text,
                    style,
                    angle: *angle,
                    c,
                    mask,
                    za,
                    zb,
                    look: look.clone(),
                }
            } else if matches!(st, "radius" | "diameter" | "jogged" | "ordinate") {
                // Along the radius (the jog's from the centre shown): no side to swap. An
                // ordinate's axis is the world's and stays (docs/adr/0147 §4).
                Shape::Dimension {
                    a: na,
                    b: nb,
                    offset: offset * s,
                    height,
                    text,
                    style,
                    angle: *angle,
                    c,
                    mask,
                    za,
                    zb,
                    look: look.clone(),
                }
            } else {
                // Aligned and linear: a reflection swaps left and right, so the offset changes sign.
                let offset = offset * s * if flip { -1.0 } else { 1.0 };
                let angle = if st == "linear" {
                    let rad = (angle.unwrap_or(0.0) * PI) / 180.0;
                    let dir = apply_linear(m, Vec2::new(cos(rad), sin(rad)));
                    Some((atan2(dir.y, dir.x) * 180.0) / PI)
                } else {
                    *angle
                };
                Shape::Dimension {
                    a: na,
                    b: nb,
                    offset,
                    height,
                    text,
                    style,
                    angle,
                    c,
                    mask,
                    za,
                    zb,
                    look: look.clone(),
                }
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
            let pattern = match pattern.kind.as_str() {
                // A pattern or a gradient turns with `m`, grows with its length scale and
                // is reflected with it (docs/adr/0186 §8).
                "pattern" | "gradient" => {
                    let x = apply_linear(m, Vec2::new(1.0, 0.0));
                    let turn = (atan2(x.y, x.x) * 180.0) / PI;
                    carried(pattern, turn, s, is_reflection(m))
                }
                // A solid fill has no lines: its angle and spacing are unread and stay (docs/adr/0291).
                "solid" => (**pattern).clone(),
                _ => {
                    let rad = (pattern.angle * PI) / 180.0;
                    let dir = apply_linear(m, Vec2::new(cos(rad), sin(rad)));
                    let angle = ((((atan2(dir.y, dir.x) * 180.0) / PI) % 180.0) + 180.0) % 180.0;
                    let mut pattern = (**pattern).clone();
                    pattern.angle = angle;
                    pattern.spacing *= s;
                    pattern
                }
            };
            // Its own origin goes with it (docs/adr/0331 §2); one at the world's stays there.
            let mut pattern = pattern;
            pattern.origin = pattern.origin.map(|o| apply(m, o));
            Shape::Hatch {
                // The exact boundary goes along (docs/adr/0328 §1): arcs, ellipses and curves by `m`.
                boundary: boundary.as_ref().and_then(|b| {
                    crate::geom::hatch_boundary::mapped(
                        b,
                        &|p| Some(apply(m, p)),
                        [m[0], m[1], m[2], m[3]],
                    )
                }),
                ring: ring.iter().map(|&p| apply(m, p)).collect(),
                holes: holes.as_ref().map(|hs| {
                    hs.iter()
                        .map(|h| h.iter().map(|&p| apply(m, p)).collect())
                        .collect()
                }),
                pattern: Box::new(pattern),
                // The point clicked inside moves with it (docs/adr/0186 §6).
                assoc: assoc.as_ref().map(|a| {
                    Box::new(HatchAssoc {
                        seed: apply(m, a.seed),
                        ..(**a).clone()
                    })
                }),
                z: *z,
            }
        }
        // A block's similarity composed with `m` (docs/adr/0144 §3): the
        // insertion point moves, the scale takes the length scale, the turn
        // adds `m`'s; a reflection flips `mirror` and runs the turn backwards
        // (R(θ)·M·R(ρ) = R(θ − ρ)·M).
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
        } => {
            let theta = atan2(m[1], m[0]);
            let flip = is_reflection(m);
            let mirrored = mirror.unwrap_or(false) != flip;
            Shape::Insert {
                params: params.clone(),
                block: block.clone(),
                p: apply(m, *p),
                scale: scale * s,
                // Its own y factor scales as its x (docs/adr/0315 §3): R·D commutes with the mirror's diagonal.
                y_scale: y_scale.map(|y| y * s),
                rotation: norm_angle(if flip {
                    theta - rotation
                } else {
                    theta + rotation
                }),
                mirror: mirrored.then_some(true),
                z: *z,
                attrs: attrs.clone(),
                places: places.clone(),
                clip: clip.clone(),
            }
        }
        // Its point moves; its alignment, width factor and mask stay (docs/adr/0145); a multi-line
        // text's box scales with its height, its spacing and formats stay (docs/adr/0182).
        Shape::Text {
            p,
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
            path: None,
            z,
        } => {
            let (rotation, align, _) = text_frame(*rotation, *align, m, policy);
            Shape::Text {
                p: apply(m, *p),
                text: text.clone(),
                height: height * s,
                rotation,
                align,
                width_factor: *width_factor,
                mask: *mask,
                box_width: box_width.map(|w| w * s),
                line_spacing: *line_spacing,
                runs: runs.clone(),
                flow: flow.as_ref().map(|f| Box::new(f.scaled(s))),
                face: face.clone(),
                path: None,
                z: *z,
            }
        }
        // Along a curve: its frame moves and turns, its curve scales; mirrored,
        // the curve is turned the other way so that it still reads (docs/adr/0196 §3).
        Shape::Text {
            p,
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
            path: Some(curve),
            z,
        } => {
            let placed = crate::text::along::transformed(
                *p,
                *rotation,
                curve,
                *align,
                m,
                policy != TextPolicy::Mirrored,
            );
            Shape::Text {
                p: placed.p,
                text: text.clone(),
                height: height * s,
                rotation: placed.rotation,
                align: placed.align,
                width_factor: *width_factor,
                mask: *mask,
                box_width: box_width.map(|w| w * s),
                line_spacing: *line_spacing,
                runs: runs.clone(),
                flow: flow.as_ref().map(|f| Box::new(f.scaled(s))),
                face: face.clone(),
                path: Some(placed.curve),
                z: *z,
            }
        }
        // Its vertices move; its note turns as a text does (docs/adr/0146 §4).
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
        } => Shape::Leader {
            arms: arms.as_ref().map(|list| {
                list.iter()
                    .map(|a| crate::geom::leader::Arm {
                        pts: a.pts.iter().map(|&p| apply(m, p)).collect(),
                    })
                    .collect()
            }),
            blocks: blocks.clone(),
            pts: pts.iter().map(|&p| apply(m, p)).collect(),
            text: text.clone(),
            height: height * s,
            rotation: text_frame(*rotation, None, m, policy).0,
            arrow: arrow.clone(),
            arrow_size: *arrow_size,
            mask: *mask,
            z: *z,
        },
        // Its corner moves and its sizes scale; it turns as a text does: mirrored, its
        // top right corner's image is its new top left, its rows still read left to right
        // (docs/adr/0184 §2).
        Shape::Table {
            p,
            rotation,
            height,
            rows,
            columns,
            cells,
            merges,
            aligns,
            header,
            grid,
            frame,
            source,
            styles,
            breaks,
            face,
            z,
        } => {
            // Mirrored, the table's new top left is the image of its top right when its baseline turns back,
            // of its bottom left when its up does (docs/adr/0292): its rows still read left to right, top down.
            let (turn, _, up_back) = text_frame(*rotation, None, m, policy);
            let r = (rotation * PI) / 180.0;
            let corner = if !is_reflection(m) {
                *p
            } else if up_back {
                let height: f64 = rows.iter().sum();
                Vec2::new(p.x + sin(r) * height, p.y - cos(r) * height)
            } else {
                let width: f64 = columns.iter().sum();
                Vec2::new(p.x + cos(r) * width, p.y + sin(r) * width)
            };
            Shape::Table {
                p: apply(m, corner),
                rotation: turn,
                height: height * s,
                rows: rows.iter().map(|h| h * s).collect(),
                columns: columns.iter().map(|w| w * s).collect(),
                cells: cells.clone(),
                merges: merges.clone(),
                aligns: aligns.clone(),
                header: *header,
                grid: grid.clone(),
                frame: frame.map(|f| f * s),
                source: source.clone(),
                styles: styles.clone(),
                breaks: breaks.as_deref().map(|b| {
                    Box::new(crate::entity::TableBreaks {
                        height: b.height * s,
                        gap: b.gap.map(|g| g * s),
                        once: b.once,
                    })
                }),
                face: face.clone(),
                z: *z,
            }
        }
        // A cloud's place is its files': the commands refuse to move it (docs/adr/0207 §3).
        Shape::PointCloud { .. } | Shape::Record {} => shape.clone(),
        // Its path maps and its lengths scale; mirrored, the path runs back, so its body stays on the side of its
        // path it was on, its components in their order (docs/adr/0339 §1).
        Shape::Wall { pts, bulges, wall } => {
            let path = crate::geom::wall::path_shape(pts, bulges.as_deref(), wall.closed);
            let mapped = transform_shape_in(&path, m, policy, font);
            let Shape::Polyline { pts, bulges, .. } = mapped else {
                return shape.clone();
            };
            let (pts, bulges) = if is_reflection(m) {
                let r =
                    crate::geom::bulge::reverse_bulge_path(&pts, bulges.as_deref(), wall.closed);
                (r.pts, r.bulges)
            } else {
                // A wall's base line is in plan (docs/adr/9407 §2).
                (pts.into_parts().0, bulges)
            };
            Shape::Wall {
                pts,
                bulges: bulges.filter(|b| crate::geom::bulge::has_bulges(Some(b))),
                wall: Box::new(crate::geom::wall::scaled(wall, s)),
            }
        }
        // Its rings and its seed map (docs/adr/0342 §3); a mirror turns its rings over, the document orients them.
        Shape::Space { parts, space } => {
            let ring = |r: &crate::geom::arrangement::Ring| crate::geom::arrangement::Ring {
                pts: Coords::plane(r.pts.iter().map(|q| apply(m, *q)).collect()),
                bulges: r.bulges.as_ref().map(|b| {
                    if is_reflection(m) {
                        b.iter().map(|x| -x).collect()
                    } else {
                        b.clone()
                    }
                }),
            };
            let mut spec = space.clone();
            spec.seed = space.seed.map(|q| apply(m, q));
            // A slab's edge goes with it: its runs map, its width scales and a mirror turns each run round so the
            // edge stays on the slab's side (docs/adr/0722 §1); the document writes the runs again after the step.
            if let Some(edge) = spec.slab.as_mut().and_then(|l| l.edge.as_mut()) {
                edge.width *= s;
                for run in &mut edge.runs {
                    let pts: Vec<Vec2> = run.pts.iter().map(|q| apply(m, *q)).collect();
                    if is_reflection(m) {
                        let r = crate::geom::bulge::reverse_bulge_path(
                            &pts,
                            run.bulges.as_deref(),
                            false,
                        );
                        let edges = r.pts.len().saturating_sub(1);
                        run.bulges = r
                            .bulges
                            .map(|b| b.into_iter().take(edges).collect::<Vec<f64>>())
                            .filter(|b| b.iter().any(|x| *x != 0.0));
                        run.pts = r.pts;
                    } else {
                        run.pts = pts;
                    }
                }
            }
            Shape::Space {
                parts: parts
                    .iter()
                    .map(|a| crate::geom::arrangement::Area {
                        outer: ring(&a.outer),
                        holes: a.holes.iter().map(ring).collect(),
                    })
                    .collect(),
                space: spec,
            }
        }
        // Their paths map, their sizes scale; a mirror turns a grid's arc over (docs/adr/0343 §2).
        Shape::Grid { pts, bulges, grid } => Shape::Grid {
            pts: pts.iter().map(|q| apply(m, *q)).collect(),
            bulges: bulges.as_ref().map(|b| {
                if is_reflection(m) {
                    b.iter().map(|x| -x).collect()
                } else {
                    b.clone()
                }
            }),
            grid: grid.clone(),
        },
        // A mirror flips its box over its depth: a rectangle or a circle onto itself, its anchor to the other side;
        // an L's legs come round to a quarter turn less, its width and depth and its legs swapping, as do its anchor's
        // halves (docs/adr/0725 §2, §3).
        Shape::Column { at, column } => {
            let theta = atan2(m[1], m[0]);
            let mut spec = column.clone();
            spec.width *= s;
            spec.depth = column.depth.map(|d| d * s);
            spec.legs = column.legs.map(|[a, b]| [a * s, b * s]);
            spec.rotation = norm_angle(if is_reflection(m) {
                theta - column.rotation
            } else {
                theta + column.rotation
            });
            if is_reflection(m) {
                let (ux, uy) = column.anchor;
                match spec.legs {
                    Some([a, b]) => {
                        let depth = spec.depth.unwrap_or(spec.width);
                        spec.depth = Some(spec.width);
                        spec.width = depth;
                        spec.legs = Some([b, a]);
                        spec.rotation = norm_angle(spec.rotation - kentos_num::PI / 2.0);
                        spec.anchor = (uy, ux);
                    }
                    None => spec.anchor = (ux, -uy),
                }
            }
            Shape::Column {
                at: apply(m, *at),
                column: spec,
            }
        }
        Shape::Stair { pts, stair } => {
            let mut spec = stair.clone();
            spec.width *= s;
            spec.tread *= s;
            spec.riser_height *= s;
            spec.landing = stair.landing.map(|l| l * s);
            // A mirror turns a curved stair's arc over (docs/adr/0709).
            if is_reflection(m) {
                spec.bulge = -stair.bulge;
            }
            Shape::Stair {
                pts: pts.iter().map(|q| apply(m, *q)).collect(),
                stair: spec,
            }
        }
        // Its middle maps; its words are sized on paper and the document writes the point it ties to (docs/adr/0344 §1).
        Shape::Tag { at, tag } => Shape::Tag {
            at: apply(m, *at),
            tag: tag.clone(),
        },
        // Its points and bubble map; a detail's radius and an elevation's direction with them (docs/adr/0345 §1).
        Shape::ViewMark { points, mark } => {
            let mut mark = mark.clone();
            mark.at = mark.at.map(|a| apply(m, a));
            // The linear part: [a, b, c, d] maps (x, y) to (a x + c y, b x + d y).
            let (ma, mb, mc, md) = (m[0], m[1], m[2], m[3]);
            let scale = kentos_num::hypot(ma, mb);
            if let Some(r) = &mut mark.radius {
                *r *= scale;
            }
            if let Some(a) = &mut mark.angle {
                let rad = *a * kentos_num::PI / 180.0;
                let (dx, dy) = (kentos_num::cos(rad), kentos_num::sin(rad));
                *a = kentos_num::atan2(mb * dx + md * dy, ma * dx + mc * dy) * 180.0
                    / kentos_num::PI;
            }
            // A mirror turns which side a section looks to.
            if ma * md - mb * mc < 0.0 {
                mark.flip = !mark.flip;
            }
            Shape::ViewMark {
                points: points.iter().map(|p| apply(m, *p)).collect(),
                mark,
            }
        }
        Shape::Ramp { pts, ramp } => {
            let mut spec = ramp.clone();
            spec.width *= s;
            spec.rise *= s;
            spec.landing = ramp.landing.map(|l| l * s);
            Shape::Ramp {
                pts: pts.iter().map(|q| apply(m, *q)).collect(),
                ramp: spec,
            }
        }
        // Its axis maps, its sizes scale; a mirror puts its body on the axis's other side (docs/adr/8041 §1).
        Shape::Beam { pts, beam } => {
            let mut spec = beam.clone();
            spec.width *= s;
            spec.height *= s;
            spec.middle *= if is_reflection(m) { -s } else { s };
            Shape::Beam {
                pts: pts.iter().map(|q| apply(m, *q)).collect(),
                beam: spec,
            }
        }
        // Its line maps, its top rail's width scales (docs/adr/8045 §3); a mirror keeps it on its line.
        Shape::Railing { pts, railing } => Shape::Railing {
            pts: pts.iter().map(|q| apply(m, *q)).collect(),
            railing: crate::geom::railing::RailingSpec {
                width: railing.width * s,
                closed: railing.closed,
            },
        },
        // Its eaves map; its slopes are ratios and its heights stay (docs/adr/8044 §1).
        Shape::Roof { pts, roof } => Shape::Roof {
            pts: pts.iter().map(|q| apply(m, *q)).collect(),
            roof: roof.clone(),
        },
        // Its jambs map (the document reads its place along its wall from them, docs/adr/0341 §3); its lengths scale.
        Shape::Opening {
            at,
            width,
            place,
            opening,
        } => {
            let mut spec = opening.clone();
            spec.frame *= s;
            Shape::Opening {
                at: *at * s,
                width: *width * s,
                place: place.iter().map(|q| apply(m, *q)).collect(),
                opening: spec,
            }
        }
        // Its affine composed: every pixel's corner goes where the drawing goes (docs/adr/0204 §7).
        Shape::Raster { affine, .. } => {
            let mut out = shape.clone();
            if let Shape::Raster { affine: a, .. } = &mut out {
                *a = crate::geom::raster::transformed(*affine, m);
            }
            out
        }
        // Its frame's corners map; mirrored, the picture turns over in its new frame
        // (docs/adr/0192 §4). A shear keeps the frame square: its width along the bottom's
        // image, its height the left side's length.
        Shape::Image { .. } => {
            let Some(f) = crate::geom::image::Frame::of(shape) else {
                return shape.clone();
            };
            let c = f.corners().map(|q| apply(m, q));
            let frame = if is_reflection(m) {
                crate::geom::image::reflected(&f, c)
            } else {
                crate::geom::image::Frame {
                    p: c[0],
                    u: Vec2::new(c[1].x - c[0].x, c[1].y - c[0].y),
                    v: Vec2::new(c[3].x - c[0].x, c[3].y - c[0].y),
                    mirror: f.mirror,
                }
            };
            crate::geom::image::with_frame(shape, &frame)
        }
    };
    keep_unicode_mirror_center(shape, &mut transformed, m, policy, font);
    transformed
}

/// Readable glyphs cannot themselves be reflected. Preserve their measured
/// frame's reflected center, including real fallback overhang and paragraph
/// alignment, instead of estimating it from a nominal cap height.
pub(crate) fn keep_unicode_mirror_center(
    before: &Shape,
    after: &mut Shape,
    m: &Affine,
    policy: TextPolicy,
    font: Font,
) {
    if policy == TextPolicy::Web || !is_reflection(m) {
        return;
    }
    let center = |shape: &Shape| {
        let t = crate::entity::TextPlace::of(shape)?;
        if !t.is_unicode() || t.path.is_some() {
            return None;
        }
        let [a, b, c, d] = t.unicode_plan(font).ok()?.frame?;
        let angle = t.rotation * PI / 180.;
        let (u, v) = (cos(angle), sin(angle));
        Some(Vec2::new(
            t.p.x + u * (a + c) * 0.5 - v * (b + d) * 0.5,
            t.p.y + v * (a + c) * 0.5 + u * (b + d) * 0.5,
        ))
    };
    if let (Some(old), Some(new)) = (center(before), center(after)) {
        let target = apply(m, old);
        if let Shape::Text { p, .. } = after {
            p.x += target.x - new.x;
            p.y += target.y - new.y;
        }
    }
}

pub fn transform_entity(e: &Entity, m: &Affine) -> Entity {
    e.with(transform_shape(&e.shape, m))
}

pub fn translate_entity(e: &Entity, dx: f64, dy: f64) -> Entity {
    transform_entity(e, &translation(dx, dy))
}

/// Every entity by every affine, affine after affine (S3): move, copy and
/// array a whole selection in one call instead of one call per object.
pub fn transform_entities(list: &[Entity], ms: &[Affine]) -> Vec<Entity> {
    let mut out = Vec::with_capacity(list.len() * ms.len());
    for m in ms {
        out.extend(list.iter().map(|e| transform_entity(e, m)));
    }
    out
}

pub(crate) static OPS: &[Op] = &[
    // The web's frozen rule for a mirror's texts (docs/adr/0292).
    op!("transformEntity", |e: Entity, m: Affine| e
        .with(transform_shape_with(&e.shape, &m, TextPolicy::Web))),
    op!("translateEntity", |e: Entity, dx: f64, dy: f64| {
        translate_entity(&e, dx, dy)
    }),
    op!("transformEntities", |list: Vec<Entity>, ms: Vec<Affine>| {
        transform_entities(&list, &ms)
    }),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::json::{FromJson, Json};
    use crate::geom::affine::rotation;

    fn entity(text: &str) -> Entity {
        Entity::from_json(&Json::parse(text).unwrap()).unwrap()
    }

    #[test]
    fn many_entities_by_many_affines_come_affine_after_affine() {
        let list = [
            entity(
                r#"{"id":1,"layerId":"a","attrs":{"Ada":"1"},"kind":"line","a":{"x":0,"y":0},"b":{"x":10,"y":0}}"#,
            ),
            entity(
                r#"{"id":2,"layerId":"b","attrs":{},"kind":"arc","c":{"x":5,"y":5},"r":2,"a0":0,"a1":1}"#,
            ),
        ];
        let ms = [translation(3.0, 4.0), rotation(0.5, Vec2::new(1.0, 2.0))];
        let out = transform_entities(&list, &ms);
        assert_eq!(out.len(), 4);
        for (k, m) in ms.iter().enumerate() {
            for (i, e) in list.iter().enumerate() {
                assert_eq!(out[k * list.len() + i], transform_entity(e, m));
            }
        }
        assert!(transform_entities(&list, &[]).is_empty());
    }

    /// A block's similarity composed by hand (docs/adr/0144 §3): the
    /// insertion point moves with the transform, the scale takes its length
    /// scale, the turn adds its own; a reflection flips `mirror` and turns
    /// the other way (R(θ)·M·R(ρ) = R(θ − ρ)·M).
    #[test]
    fn an_insert_composes_its_similarity() {
        use crate::geom::affine::{mirror, scaling};
        use std::f64::consts::{FRAC_PI_2, PI, TAU};
        let block = entity(
            r#"{"id":1,"layerId":"a","attrs":{},"kind":"insert","block":"0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0001","p":{"x":3,"y":4},"scale":2,"rotation":0.25}"#,
        );
        let parts = |e: &Entity| match &e.shape {
            Shape::Insert {
                block,
                p,
                scale,
                rotation,
                mirror,
                ..
            } => (block.clone(), *p, *scale, *rotation, *mirror),
            other => panic!("{other:?}"),
        };
        let near = |a: f64, b: f64| (a - b).abs() < 1e-12;
        let moved = parts(&transform_entity(&block, &translation(10.0, -5.0)));
        assert_eq!(moved.1, Vec2::new(13.0, -1.0));
        assert_eq!((moved.2, moved.3, moved.4), (2.0, 0.25, None));
        assert_eq!(moved.0, "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0001");
        let turned = parts(&transform_entity(
            &block,
            &rotation(FRAC_PI_2, Vec2::new(0.0, 0.0)),
        ));
        assert!(
            near(turned.1.x, -4.0) && near(turned.1.y, 3.0),
            "{:?}",
            turned.1
        );
        assert!(near(turned.3, 0.25 + FRAC_PI_2) && turned.2 == 2.0 && turned.4.is_none());
        let scaled = parts(&transform_entity(
            &block,
            &scaling(2.0, Vec2::new(0.0, 0.0)),
        ));
        assert_eq!(
            (scaled.1, scaled.2, scaled.3),
            (Vec2::new(6.0, 8.0), 4.0, 0.25)
        );
        // Mirrored in the x axis: the turn runs backwards, into [0, 2π).
        let x_axis = mirror(Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0));
        let once = transform_entity(&block, &x_axis);
        let flipped = parts(&once);
        assert_eq!((flipped.1, flipped.4), (Vec2::new(3.0, -4.0), Some(true)));
        assert!(near(flipped.3, TAU - 0.25), "{}", flipped.3);
        // Twice is the block as it was, not mirrored.
        let back = parts(&transform_entity(&once, &x_axis));
        assert_eq!((back.1, back.4), (Vec2::new(3.0, 4.0), None));
        assert!(near(back.3, 0.25), "{}", back.3);
        // In the y axis: a half turn after the x axis's mirror.
        let y_axis = mirror(Vec2::new(0.0, 0.0), Vec2::new(0.0, 1.0));
        let other = parts(&transform_entity(&block, &y_axis));
        assert_eq!((other.1, other.4), (Vec2::new(-3.0, 4.0), Some(true)));
        assert!(near(other.3, PI - 0.25), "{}", other.3);
        // The JSON keeps `mirror` only when true.
        let json = |e: &Entity| {
            let mut out = String::new();
            crate::api::json::ToJson::write_json(e, &mut out);
            out
        };
        assert!(json(&once).contains(r#""mirror":true"#), "{}", json(&once));
        assert!(!json(&block).contains("mirror"), "{}", json(&block));
    }
}
