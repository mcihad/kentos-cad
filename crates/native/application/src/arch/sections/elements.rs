//! Walls, openings, curtain walls, slabs and railings cut by a section (sections.rs re-exports it).

use super::*;
use kentos_geometry_core::coords::Coords;

/// The walls, joined as the plan joins them and cut by the columns on their storeys, with their openings.
pub(super) fn walls(doc: &Document, entities: &[(Uuid, &Entity)], m: &mut Model) {
    use kentos_geometry_core::entity::Shape;
    use kentos_geometry_core::geom::column_join::{Foot, cut};
    use kentos_geometry_core::geom::wall_join::{WallIn, level, solve_with};
    let walls: Vec<(Uuid, &kentos_commands::WallFields, Shape)> = entities
        .iter()
        .filter_map(|(u, e)| match e {
            Entity::Wall(w) => Some((*u, &*w.wall, kentos_formats::walls::core_wall(&w.wall))),
            _ => None,
        })
        .collect();
    let ins: Vec<WallIn<'_>> = walls
        .iter()
        .filter_map(|(_, _, s)| match s {
            Shape::Wall { pts, bulges, wall } => Some(WallIn {
                pts,
                bulges: bulges.as_deref(),
                spec: wall,
            }),
            _ => None,
        })
        .collect();
    if ins.len() != walls.len() {
        return;
    }
    let solved = solve_with(&ins, &[], None);
    // The circles the walls' arcs run on (docs/adr/8071 §1).
    let circles = wall_circles(&walls);
    let feet: Vec<Foot> = entities
        .iter()
        .filter_map(|(_, e)| match e {
            Entity::Column(c) => match kentos_formats::arch_elements::core_column(&c.column) {
                Shape::Column { at, column } => Foot::of(at, &column),
                _ => None,
            },
            _ => None,
        })
        .collect();
    // Each wall's openings, by its persistent id, with their own.
    let mut openings: BTreeMap<String, Vec<(Uuid, &kentos_commands::OpeningFields)>> =
        BTreeMap::new();
    for (u, e) in entities {
        if let Entity::Opening(o) = e {
            openings
                .entry(o.opening.host.clone())
                .or_default()
                .push((*u, &o.opening));
        }
    }
    for (((uid, w, shape), win), drawn) in walls.iter().zip(&ins).zip(&solved.drawn) {
        let Some(drawn) = drawn else { continue };
        let owner = Some(uid.to_string());
        if w.bulges
            .as_ref()
            .is_some_and(|b| b.iter().any(|x| *x != 0.0))
        {
            m.left.insert((Left::Curved, owner.clone()));
        }
        let lv = level(win.spec).map(str::to_owned);
        let mine: Vec<&Foot> = feet.iter().filter(|f| f.level == lv).collect();
        let d = cut(drawn, &mine).unwrap_or_else(|| drawn.clone());
        let Some(height) = doc.wall_height(w) else {
            m.left.insert((Left::NoHeight, owner));
            continue;
        };
        let foot = doc.wall_foot(w);
        let top = foot + height;
        let (floor, _) = floor_of(&m.levels, w.arch.level.as_deref());
        let Shape::Wall { wall: spec, .. } = shape else {
            continue;
        };
        if let Some(grid) = &w.curtain {
            let mine = openings.get(&uid.to_string()).map_or(&[][..], |v| &v[..]);
            curtain(w, grid, (foot, top), floor, mine, owner, m);
            continue;
        }
        // Its core: the layer of the smallest rank (docs/adr/8008), whose material names the wall.
        let core = spec
            .components
            .iter()
            .min_by_key(|c| c.rank())
            .and_then(|c| c.material.clone().or_else(|| c.name.clone()));
        let base = material_look("DUVA", core.as_deref(), None);
        let mut voids = Vec::new();
        let mut opening_solids: Vec<(Solid, Look, Option<String>)> = Vec::new();
        let own = circles_of(shape);
        for (opening, o) in openings.get(&uid.to_string()).into_iter().flatten() {
            let Ok([l0, r0, l1, r1]) = <[Vec2; 4]>::try_from(o.place.clone()) else {
                continue;
            };
            // A niche or a flue (docs/adr/8070 §3): a box taken out of its wall across part of its thickness, from its
            // sill (the floor) to its head (the wall's top); cut where the line crosses it, never seen.
            if matches!(o.form, OpeningForm::Niche | OpeningForm::Flue) {
                if let Some(ring) = recess_ring(o, [l0, r0, l1, r1]) {
                    voids.push(Void {
                        ring,
                        bottom: floor + o.sill.unwrap_or(0.0),
                        top: o.head.map_or(top, |h| floor + h),
                    });
                }
                continue;
            }
            let sill = floor + o.sill.unwrap_or(0.0);
            let head = match o.head {
                Some(h) => floor + h,
                None => {
                    m.left.insert((Left::HeadUnknown, owner.clone()));
                    top
                }
            };
            if head <= sill {
                continue;
            }
            let ring = vec![p(l0), p(l1), p(r1), p(r0)];
            voids.push(Void {
                ring: ring.clone(),
                bottom: sill,
                top: head,
            });
            // Its lines on both faces of the wall, a solid of their own on its door's or window's layer (docs/adr/8043
            // §2): its outline, its frame inset by its width when its type gives one, and on a hinged one Türkiye's
            // opening lines (the joinery list's, docs/adr/8038: from the hinge side's corners to the middle of the
            // handle side; a pair from both jambs to their meeting line). Where nothing nearer hides them the section
            // and the elevation draw them; the face behind the wall is hidden as the wall is.
            let lines = opening_lines(o, [(p(l0), p(l1)), (p(r0), p(r1))], (sill, head));
            opening_solids.push((
                Solid {
                    rings: Vec::new(),
                    height: Height::Prism {
                        bottom: sill,
                        top: head,
                    },
                    voids: Vec::new(),
                    marks: lines,
                    finish: None,
                },
                opening_look(o.form),
                Some(opening.to_string()),
            ));
            let mid = |x: Vec2, y: Vec2| P::new((x.x + y.x) / 2.0, (x.y + y.y) / 2.0);
            // Through a curved wall its edges along the faces are the faces' arcs (docs/adr/8071 §1).
            let bulges = kentos_geometry_core::geom::arc_recover::along(&ring, &own);
            m.gaps.push(Gap {
                bulges: if bulges.iter().any(|b| *b != 0.0) {
                    bulges
                } else {
                    Vec::new()
                },
                ring,
                sill,
                head,
                form: o.form,
                frame: (mid(l0, r0), mid(l1, r1)),
                depth: o.build.as_ref().and_then(|b| b.frame_depth),
                owner: Some(opening.to_string()),
            });
        }
        let shown = |c: &kentos_geometry_core::geom::wall::Component| {
            c.detail <= kentos_geometry_core::geom::wall::Detail::Standard
        };
        let comps = &spec.components;
        let bands: Vec<(
            Option<&kentos_geometry_core::geom::wall::Component>,
            &Vec<kentos_geometry_core::geom::wall::Body>,
        )> = if d.bands.len() == comps.len() && !comps.is_empty() {
            comps.iter().map(Some).zip(&d.bands).collect()
        } else {
            vec![(None, &d.fill)]
        };
        for (comp, bodies) in bands {
            let fill = comp
                .filter(|c| shown(c))
                .and_then(|c| c.hatch.as_ref())
                .map(|h| Fill {
                    pattern: h.pattern.clone(),
                    scale: h.scale,
                    angle: h.angle,
                    color: h.color.clone(),
                });
            let look = Look {
                fill,
                ..base.clone()
            };
            // Its faces' finish (docs/adr/8043 §7): the layer's project material, else its material's name; a wall
            // without layers has none and meets what is flush with it without a line.
            let finish = comp.and_then(|c| {
                c.material_id
                    .clone()
                    .or_else(|| c.material.clone())
                    .filter(|f| !f.trim().is_empty())
            });
            for (ring, holes) in bodies {
                let mut rings = vec![ring.clone()];
                rings.extend(holes.iter().flatten().cloned());
                // Its arcs taken back from its flattened rings (docs/adr/8071 §1).
                let exact: Vec<ExactRing> = rings
                    .iter()
                    .map(|r| kentos_geometry_core::geom::arc_recover::recover(r, &circles))
                    .collect();
                let arcs = exact.iter().any(|(_, b)| b.iter().any(|x| *x != 0.0));
                let solid = Solid {
                    rings,
                    height: Height::Prism { bottom: foot, top },
                    voids: voids.clone(),
                    marks: Vec::new(),
                    finish: finish.clone(),
                };
                if arcs {
                    push_exact(m, solid, look.clone(), owner.clone(), exact);
                } else {
                    push(m, solid, look.clone(), owner.clone());
                }
            }
        }
        for (solid, look, owner) in opening_solids.drain(..) {
            push(m, solid, look, owner);
        }
    }
}

/// A door's or a window's lines on its wall's faces (docs/adr/8043 §2), each face `(a, b)` its jambs' points on it,
/// from `sill` to `head`: its outline, its frame inset by its width when its type gives one, and on a hinged one
/// Türkiye's opening lines (the joinery list's, docs/adr/8038: from the hinge side's corners to the middle of the
/// handle side; a pair from both jambs to their meeting line).
pub(super) fn opening_lines(
    o: &kentos_commands::OpeningFields,
    faces: [(P, P); 2],
    (sill, head): (f64, f64),
) -> Vec<[(P, f64); 2]> {
    let mut lines: Vec<[(P, f64); 2]> = Vec::new();
    for (a, b) in faces {
        outline(&mut lines, a, b, sill, head);
        let (mut a2, mut b2, mut low, mut high) = (a, b, sill, head);
        if let Some(f) = o.frame.filter(|f| *f > 0.0) {
            let len = kentos_num::hypot(b.x - a.x, b.y - a.y);
            if len > 2.0 * f && head - sill > 2.0 * f {
                let t = f / len;
                a2 = P::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                b2 = P::new(b.x - (b.x - a.x) * t, b.y - (b.y - a.y) * t);
                low = if o.form == OpeningForm::Door {
                    sill
                } else {
                    sill + f
                };
                high = head - f;
                outline(&mut lines, a2, b2, low, high);
            }
        }
        if o.operation == kentos_commands::OpeningOperation::Swing {
            swing_lines(&mut lines, (a2, b2), (low, high), o.leaves, o.hand);
        }
    }
    lines
}

/// A door's or a window's lines' look: on its form's layer, light.
pub(super) fn opening_look(form: OpeningForm) -> Look {
    let (layer, key) = match form {
        OpeningForm::Door => ("MM-KAPI-GENEL", "kapi"),
        _ => ("MM-PENC-GENEL", "pencere"),
    };
    Look {
        key: key.into(),
        layer: layer.into(),
        heavy: false,
        fill: None,
    }
}

/// A curtain wall's panel's thickness, metres: KentOS's own common size (docs/adr/8070 §7), an insulating glass unit's.
pub const PANEL: f64 = 0.024;

/// A curtain wall in the model (docs/adr/8070 §7): on each straight stretch of its line, its mullions (a frame's face
/// along it, its whole depth across, from its foot to its top) on the grid's vertical lines, its transoms between them
/// on the horizontal ones (its foot and top among them), and a panel in each cell, [`PANEL`] thick down the middle of
/// its depth. Both on EK-2's Giydirme Cephe (GIYC), unhatched: its frames (ÇERÇEVE) and its glass (CAM). A door, a
/// window or a bare opening fills its cells in place of their panels (docs/adr/8129): the transoms across it and the
/// mullions' part inside it are not there, its lines are drawn on the faces as a wall's door's and its gap is the
/// model's door or window.
pub(super) fn curtain(
    w: &kentos_commands::WallFields,
    grid: &kentos_commands::CurtainGrid,
    (foot, top): (f64, f64),
    floor: f64,
    openings: &[(Uuid, &kentos_commands::OpeningFields)],
    owner: Option<String>,
    m: &mut Model,
) {
    use kentos_geometry_core::geom::curtain::{cell_span, divisions, frame_span};
    let left = w.justify.left_face(w.width) + w.offset;
    let right = left - w.width;
    let middle = (left + right) / 2.0;
    let face = grid.frame();
    let height = top - foot;
    if height <= 2.0 * face {
        m.left.insert((Left::NoHeight, owner));
        return;
    }
    let rows = divisions(height, grid.rows);
    let frames = Look {
        key: "GIYC:cerceve".into(),
        layer: kentos_commands::ek4_layer("GIYC", "Çerçeve"),
        heavy: false,
        fill: None,
    };
    let glass = Look {
        key: "GIYC:cam".into(),
        layer: kentos_commands::ek4_layer("GIYC", "Cam"),
        heavy: false,
        fill: None,
    };
    let block = |ring: Vec<P>, bottom: f64, top: f64| Solid {
        rings: vec![ring],
        height: Height::Prism { bottom, top },
        voids: Vec::new(),
        marks: Vec::new(),
        finish: None,
    };
    // Its doors, windows and bare openings in place of panels (docs/adr/8129): each along its base line and between
    // its sill and head (over the storey's floor), its jambs on the faces.
    #[allow(clippy::type_complexity)]
    let filled: Vec<(
        &Uuid,
        &kentos_commands::OpeningFields,
        (f64, f64),
        (f64, f64),
        [Vec2; 4],
    )> = openings
        .iter()
        .filter(|(_, o)| {
            matches!(
                o.form,
                OpeningForm::Door | OpeningForm::Window | OpeningForm::Opening
            )
        })
        .filter(|(_, o)| o.broken.is_none())
        .filter_map(|(u, o)| {
            let place = <[Vec2; 4]>::try_from(o.place.clone()).ok()?;
            let (z0, z1) = (
                floor + o.sill.unwrap_or(0.0),
                o.head.map_or(top, |h| floor + h),
            );
            (z1 > z0).then_some((
                u,
                *o,
                kentos_domain::opening_follow::span(o),
                (z0, z1),
                place,
            ))
        })
        .collect();
    let within = |s: f64, z: f64| {
        filled.iter().any(|(_, _, (s0, s1), (z0, z1), _)| {
            s > s0 + 1e-9 && s < s1 - 1e-9 && z > z0 + 1e-9 && z < z1 - 1e-9
        })
    };
    let n = w.pts.len();
    let stretches = if w.closed { n } else { n.saturating_sub(1) };
    let (mut mullions, mut transoms) = (0usize, 0usize);
    let mut start = 0.0;
    for i in 0..stretches {
        let (a, b) = (p(w.pts[i]), p(w.pts[(i + 1) % n]));
        let length = kentos_num::hypot(b.x - a.x, b.y - a.y);
        if length <= 2.0 * face {
            start += length;
            continue;
        }
        let u = P::new((b.x - a.x) / length, (b.y - a.y) / length);
        let normal = P::new(-u.y, u.x);
        let at = |s: f64, off: f64| {
            P::new(
                a.x + u.x * s + normal.x * off,
                a.y + u.y * s + normal.y * off,
            )
        };
        let band = |s0: f64, s1: f64, near: f64, far: f64| {
            vec![at(s0, near), at(s1, near), at(s1, far), at(s0, far)]
        };
        let bays = divisions(length, grid.spacing);
        // A stretch's first mullion stands at a corner the stretch before already has, but for the line's start.
        for k in 0..bays.len() {
            if k == 0 && i > 0 {
                continue;
            }
            if k == bays.len() - 1 && w.closed && i == stretches - 1 {
                continue;
            }
            let (s0, s1) = frame_span(&bays, k, face);
            // A mullion inside a door or a window stands only under and over it.
            let mut pieces = vec![(foot, top)];
            for (_, _, (o0, o1), (z0, z1), _) in &filled {
                let line = start + bays[k];
                if line > o0 + 1e-9 && line < o1 - 1e-9 {
                    pieces = pieces
                        .into_iter()
                        .flat_map(|(lo, hi)| [(lo, hi.min(*z0)), (lo.max(*z1), hi)])
                        .filter(|(lo, hi)| hi - lo > 1e-9)
                        .collect();
                }
            }
            for (lo, hi) in pieces {
                push_part(
                    m,
                    block(band(s0, s1, left, right), lo, hi),
                    frames.clone(),
                    owner.clone(),
                    Some(Part::Mullion(mullions)),
                );
                mullions += 1;
            }
        }
        for k in 0..bays.len() - 1 {
            let (s0, s1) = cell_span(&bays, k, face);
            if s1 - s0 <= 1e-9 {
                continue;
            }
            let across = start + (s0 + s1) / 2.0;
            for r in 0..rows.len() {
                let (z0, z1) = frame_span(&rows, r, face);
                // A transom across a door or a window is not there (a door's foot one neither: it stands on the floor).
                if within(across, foot + (z0 + z1) / 2.0) {
                    continue;
                }
                push_part(
                    m,
                    block(band(s0, s1, left, right), foot + z0, foot + z1),
                    frames.clone(),
                    owner.clone(),
                    Some(Part::Transom(transoms)),
                );
                transoms += 1;
            }
            for r in 0..rows.len() - 1 {
                let (z0, z1) = cell_span(&rows, r, face);
                if z1 - z0 <= 1e-9 || within(across, foot + (z0 + z1) / 2.0) {
                    continue;
                }
                let t = PANEL.min(w.width / 2.0);
                push_part(
                    m,
                    block(
                        band(s0, s1, middle + t / 2.0, middle - t / 2.0),
                        foot + z0,
                        foot + z1,
                    ),
                    glass.clone(),
                    owner.clone(),
                    Some(Part::Panel),
                );
            }
        }
        start += length;
    }
    // The doors' and windows' lines on its faces and their gaps (the model's doors and windows), as a wall's.
    for (opening, o, _, (z0, z1), [l0, r0, l1, r1]) in filled {
        if o.form != OpeningForm::Opening {
            let lines = opening_lines(o, [(p(l0), p(l1)), (p(r0), p(r1))], (z0, z1));
            let solid = Solid {
                rings: Vec::new(),
                height: Height::Prism {
                    bottom: z0,
                    top: z1,
                },
                voids: Vec::new(),
                marks: lines,
                finish: None,
            };
            push(m, solid, opening_look(o.form), Some(opening.to_string()));
        }
        let mid = |x: Vec2, y: Vec2| P::new((x.x + y.x) / 2.0, (x.y + y.y) / 2.0);
        m.gaps.push(Gap {
            ring: vec![p(l0), p(l1), p(r1), p(r0)],
            bulges: Vec::new(),
            sill: z0,
            head: z1,
            form: o.form,
            frame: (mid(l0, r0), mid(l1, r1)),
            depth: o.build.as_ref().and_then(|b| b.frame_depth),
            owner: Some(opening.to_string()),
        });
    }
}

/// A niche's or a flue's outline in plan (docs/adr/0719, 8070 §3): the band of its wall between its jambs (`place`: the
/// start jamb's points on the wall's left and right face, then the end jamb's) across the part of the wall's thickness
/// it takes: a niche `depth` from its face (`side`), a flue `depth` across from `inset` off its face (absent: centred).
/// None without its depth.
pub fn recess_ring(o: &kentos_commands::OpeningFields, place: [Vec2; 4]) -> Option<Vec<P>> {
    use kentos_geometry_core::geom::opening::Recess;
    Recess::of(
        o.form == OpeningForm::Niche,
        o.side == kentos_commands::OpeningSide::Right,
        o.inset,
        o.depth,
    )?
    .band(place.map(p))
}

/// A hinged opening's lines on a face from `a` to `b` (its frame's inner edge, or its jambs) between `low` and `high`
/// (docs/adr/8043 §2; Türkiye's convention, the joinery list's, docs/adr/8038): one leaf from the corners at its hinge's
/// end to the middle of the other jamb; two leaves each from its own jamb to the middle of their meeting line, which
/// is drawn.
pub(super) fn swing_lines(
    lines: &mut Vec<[(P, f64); 2]>,
    (a, b): (P, P),
    (low, high): (f64, f64),
    leaves: u8,
    hand: kentos_commands::OpeningHand,
) {
    let mid = (low + high) / 2.0;
    let at = |t: f64| P::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
    if leaves >= 2 {
        let m = at(0.5);
        for jamb in [a, b] {
            lines.push([(jamb, low), (m, mid)]);
            lines.push([(jamb, high), (m, mid)]);
        }
        lines.push([(m, low), (m, high)]);
        return;
    }
    let (hinge, other) = match hand {
        kentos_commands::OpeningHand::End => (b, a),
        _ => (a, b),
    };
    lines.push([(hinge, low), (other, mid)]);
    lines.push([(hinge, high), (other, mid)]);
}

/// A rectangle on a wall's face from `a` to `b` between two heights, as marks.
pub(super) fn outline(marks: &mut Vec<[(P, f64); 2]>, a: P, b: P, low: f64, high: f64) {
    let c = [(a, low), (b, low), (b, high), (a, high)];
    for k in 0..4 {
        marks.push([c[k], c[(k + 1) % 4]]);
    }
}

/// A slab's layers from its top down (docs/adr/8040 §2).
pub(super) fn slab(
    s: &kentos_commands::SlabFields,
    levels: &[(String, String, f64, Option<f64>)],
    owner: Option<String>,
    voids: &[(String, &kentos_commands::SpaceFields)],
    m: &mut Model,
) {
    use kentos_geometry_core::geom::arrangement::{Area, Ring};
    use kentos_geometry_core::geom::region::{intersect_area_sets, subtract_areas};
    let (floor, _) = floor_of(levels, s.arch.level.as_deref());
    // Its rings with their arcs, the source's (docs/adr/8071 §1); the section's flattened from them at the core's step
    // (an arc's edge was a single chord before: its vertices alone).
    let ring = |r: &kentos_commands::SpaceRing| -> ExactRing {
        let pts: Vec<P> = r.pts.iter().map(|q| p(*q)).collect();
        let n = pts.len();
        let b: Vec<f64> = (0..n)
            .map(|i| {
                r.bulges
                    .as_ref()
                    .and_then(|b| b.get(i))
                    .copied()
                    .unwrap_or(0.0)
            })
            .collect();
        (pts, b)
    };
    let area = |part: &kentos_commands::SpacePart| -> Area {
        let r = |x: &kentos_commands::SpaceRing| {
            let (pts, b) = ring(x);
            Ring {
                bulges: b.iter().any(|v| *v != 0.0).then_some(b),
                pts: Coords::plane(pts),
            }
        };
        Area {
            outer: r(&part.outer),
            holes: part.holes.iter().map(r).collect(),
        }
    };
    let mut exact: Vec<ExactRing> = s
        .parts
        .iter()
        .flat_map(|part| std::iter::once(&part.outer).chain(&part.holes))
        .map(ring)
        .collect();
    // The voids it reads take their outlines out of it (docs/adr/8071 §5; docs/adr/0708 "no floor in it"), as the
    // quantities read them (docs/adr/0722 §5): those of its storey, every one when it has none. A covering is no floor;
    // a sloped slab has no hole. Each void's part over it is kept for the IFC's opening.
    let reads =
        |v: &kentos_commands::SpaceFields| s.arch.level.is_none() || v.arch.level == s.arch.level;
    let on: Vec<&(String, &kentos_commands::SpaceFields)> = voids
        .iter()
        .filter(|(_, v)| s.covering.is_none() && s.slope.is_none() && reads(v))
        .collect();
    if !on.is_empty() {
        let own: Vec<Area> = s.parts.iter().map(area).collect();
        let mut cut_any = false;
        for (uid, v) in &on {
            let shaft: Vec<Area> = v.parts.iter().map(area).collect();
            for a in intersect_area_sets(&[shaft, own.clone()]) {
                cut_any = true;
                let pts = a.outer.pts.clone();
                let n = pts.len();
                m.slab_cuts.push(SlabCut {
                    owner: owner.clone(),
                    source: uid.clone(),
                    ring: pts.into_parts().0,
                    bulges: a.outer.bulges.clone().unwrap_or_else(|| vec![0.0; n]),
                });
            }
        }
        if cut_any {
            let shafts: Vec<Area> = on
                .iter()
                .flat_map(|(_, v)| v.parts.iter().map(area))
                .collect();
            exact = subtract_areas(&own, &shafts)
                .iter()
                .flat_map(|a| std::iter::once(&a.outer).chain(&a.holes))
                .map(|r| {
                    let n = r.pts.len();
                    (
                        r.pts.to_vec(),
                        r.bulges.clone().unwrap_or_else(|| vec![0.0; n]),
                    )
                })
                .collect();
        }
    }
    let arcs = exact.iter().any(|(_, b)| b.iter().any(|x| *x != 0.0));
    if arcs {
        m.left.insert((Left::Curved, owner.clone()));
    }
    let rings: Vec<Vec<P>> = exact
        .iter()
        .map(|(pts, b)| kentos_geometry_core::entity::polygon_ring(pts, Some(b)))
        .collect();
    let exact = arcs.then_some(exact);
    // A sloped slab (docs/adr/8071 §6): each layer a sloped plate under the plane its arrow gives, its thicknesses
    // (square to it) standing √(1 + grade²) upright; its sides upright on its outline, every edge one.
    let k = s.upright();
    let plane = s.slope.map(|sl| {
        let (dx, dy) = (sl.to.x - sl.from.x, sl.to.y - sl.from.y);
        let l2 = dx * dx + dy * dy;
        let (a, b) = (sl.rise * dx / l2, sl.rise * dy / l2);
        (a, b, -(a * sl.from.x + b * sl.from.y))
    });
    let mut z = floor + s.offset;
    let solid = |bottom: f64, top: f64| Solid {
        rings: rings.clone(),
        height: match plane {
            Some((a, b, c)) => Height::Sloped(sec::Sloped {
                top: top + c,
                dx: a,
                dy: b,
                thickness: top - bottom,
                eaves: rings.first().cloned().unwrap_or_default(),
                roof: 0,
            }),
            None => Height::Prism { bottom, top },
        },
        voids: Vec::new(),
        marks: Vec::new(),
        finish: None,
    };
    // Each of its solids with its arcs (docs/adr/8071 §1); a sloped plate's faces drawn as its own.
    let put = |m: &mut Model, mut solid: Solid, look: Look| {
        if let Height::Sloped(sl) = &mut solid.height {
            sl.roof = SLAB_FACES + m.solids.len();
        }
        match &exact {
            Some(e) => push_exact(m, solid, look, owner.clone(), e.clone()),
            None => push(m, solid, look, owner.clone()),
        }
    };
    for l in &s.layers.over {
        put(
            m,
            solid(z - l.thickness * k, z),
            slab_layer_look(l.kind, l.material.as_deref()),
        );
        z -= l.thickness * k;
    }
    // A covering's plate on its type's EK-2 element (docs/adr/8070 §10).
    let look = match &s.covering {
        Some(c) => covering_look(c, s.material.as_deref()),
        None => material_look("DOSM", s.material.as_deref(), None),
    };
    put(m, solid(z - s.thickness * k, z), look);
    if s.covering.is_none() {
        m.structure.push(m.solids.len() - 1);
    }
    z -= s.thickness * k;
    for l in &s.layers.under {
        put(
            m,
            solid(z - l.thickness * k, z),
            slab_layer_look(l.kind, l.material.as_deref()),
        );
        z -= l.thickness * k;
    }
}

/// The face group of a sloped slab's plate (docs/adr/8071 §6): its own, apart from the roofs' and the ramps'.
pub(super) const SLAB_FACES: usize = usize::MAX / 8;

/// A railing's look in a section (docs/adr/8045 §3): on its infill's layer (EK-2 Korkuluk: MM-KORK-CUBUK), outlined
/// light and unhatched: a balustered or glass railing is no mass to hatch, and its cut is a top rail's width.
pub(super) fn railing_look(r: &kentos_commands::RailingFields) -> Look {
    Look {
        key: format!("KORK:{}", r.infill.name()),
        layer: kentos_commands::ek4_layer("KORK", r.infill.layer_word()),
        heavy: false,
        fill: None,
    }
}

/// How deep a railing's top rail is drawn in a section's or an elevation's view, metres.
pub const TOP_RAIL_DEPTH: f64 = 0.05;
pub use kentos_commands::BALUSTER_WIDTH;

/// A railing (docs/adr/8045 §3), from its floor (its storey's, moved by its offset) to its height. A solid panel is a
/// wall-like band, its top rail's underside marked on both faces. A balustered or glass railing hides nothing behind it:
/// its top rail alone is a solid (5 cm deep, cut where the line crosses it), its balusters (a bar every gap and 2 cm along
/// its line) or its glass's ends are lines of a solid without a footprint, seen where nothing nearer hides them, as a
/// door's lines on its wall (docs/adr/8043).
pub(super) fn railing(r: &kentos_commands::RailingFields, owner: Option<String>, m: &mut Model) {
    use kentos_commands::RailingInfill;
    use kentos_geometry_core::entity::Shape;
    let (floor, _) = floor_of(&m.levels, r.arch.level.as_deref());
    let (bottom, top) = (floor + r.offset, floor + r.offset + r.height);
    let Shape::Railing { pts, railing: spec } = kentos_formats::arch_elements::core_railing(r)
    else {
        return;
    };
    let Some((left, right)) = kentos_geometry_core::geom::railing::faces(&pts, &spec) else {
        return;
    };
    let rings = if spec.closed {
        vec![left.clone(), right.clone()]
    } else {
        let mut band = left.clone();
        band.extend(right.iter().rev().copied());
        vec![band]
    };
    let rail = (top - TOP_RAIL_DEPTH).max(bottom);
    let closed_line = |line: &[P]| {
        let mut out = line.to_vec();
        if spec.closed
            && let Some(&first) = line.first()
        {
            out.push(first);
        }
        out
    };
    let look = railing_look(r);
    if r.infill == RailingInfill::Solid {
        let mut marks: Vec<[(P, f64); 2]> = Vec::new();
        for face in [&left, &right] {
            for w in closed_line(face).windows(2) {
                marks.push([(w[0], rail), (w[1], rail)]);
            }
        }
        let solid = Solid {
            rings,
            height: Height::Prism { bottom, top },
            voids: Vec::new(),
            marks,
            finish: None,
        };
        push(m, solid, look, owner);
        return;
    }
    let top_rail = Solid {
        rings,
        height: Height::Prism { bottom: rail, top },
        voids: Vec::new(),
        marks: Vec::new(),
        finish: None,
    };
    push(m, top_rail, look.clone(), owner.clone());
    let line = closed_line(&pts);
    let mut marks: Vec<[(P, f64); 2]> = Vec::new();
    match r.baluster_gap() {
        // A baluster every step along its line, the first half a step in.
        Some(gap) => {
            let step = gap + BALUSTER_WIDTH;
            let mut at = step / 2.0;
            let mut walked = 0.0;
            for w in line.windows(2) {
                let l = kentos_num::hypot(w[1].x - w[0].x, w[1].y - w[0].y);
                while at <= walked + l && l > 0.0 {
                    let t = (at - walked) / l;
                    let q = P::new(
                        w[0].x + (w[1].x - w[0].x) * t,
                        w[0].y + (w[1].y - w[0].y) * t,
                    );
                    marks.push([(q, bottom), (q, rail)]);
                    at += step;
                }
                walked += l;
            }
        }
        // A glass panel: its foot along its line and, open, its ends.
        None => {
            for w in line.windows(2) {
                marks.push([(w[0], bottom), (w[1], bottom)]);
            }
            if !spec.closed
                && let (Some(&a), Some(&b)) = (line.first(), line.last())
            {
                marks.push([(a, bottom), (a, rail)]);
                marks.push([(b, bottom), (b, rail)]);
            }
        }
    }
    let lines = Solid {
        rings: Vec::new(),
        height: Height::Prism { bottom, top: rail },
        voids: Vec::new(),
        marks,
        finish: None,
    };
    push(m, lines, look, owner);
}
