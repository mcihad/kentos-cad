//! Roofs, rain water, stairs, fixtures and ramps cut by a section (sections.rs re-exports it).

use super::*;

/// A roof's look in a section (docs/adr/8044 §5): its cut hatched as wood (TS 5319 SN23, a pitched roof's structure
/// under its covering), on its covering's layer (EK-2 Çatı, CATI: MM-CATI-KIREMIT), outlined heavy.
pub(super) fn roof_look(r: &kentos_commands::RoofFields) -> Look {
    let material = r.material_name();
    Look {
        key: format!("CATI:{}", fold(material)),
        layer: kentos_commands::ek4_layer("CATI", material),
        heavy: true,
        fill: Some(Fill {
            pattern: "SN23".into(),
            scale: 1.0,
            angle: 0.0,
            color: None,
        }),
    }
}

/// A roof layer's look in a section (docs/adr/8071 §8): on its EK-2 element (Çatı Kaplama, Su Yalıtımı, Çatı Kaplama
/// Tahtası, Isı Yalıtımı, Çatı Taşıyıcı) by its material (the covering's the roof's, else Genel); the insulation TS 5319
/// SN55 as a slab's (its zigzag fitted between its sides), the rafters, the roof's structure, hatched as the one
/// build-up was (SN23 "ağaç malzeme") and outlined heavy; the others outlined (a tile covering's SN53 "seramik" is not in
/// the library).
pub(super) fn roof_layer_look(
    l: &kentos_commands::RoofLayer,
    r: &kentos_commands::RoofFields,
) -> Look {
    use kentos_commands::RoofLayerKind as K;
    let detail = match (&l.material, l.kind) {
        (Some(m), _) if !m.trim().is_empty() => m.trim().to_owned(),
        (_, K::Covering) => r.material_name().to_owned(),
        _ => "Genel".to_owned(),
    };
    let fill = |pattern: &str| {
        Some(Fill {
            pattern: pattern.into(),
            scale: 1.0,
            angle: 0.0,
            color: None,
        })
    };
    let element = l.kind.element();
    Look {
        key: format!("{element}:{}", fold(&detail)),
        layer: kentos_commands::ek4_layer(element, &detail),
        heavy: l.kind == K::Rafters,
        fill: match l.kind {
            K::Insulation => fill("SN55"),
            K::Rafters => fill("SN23"),
            _ => None,
        },
    }
}

/// A chimney's or a vent's look in a section (docs/adr/8044 §6): masonry, hatched as the plan's brick (ANSI31), on EK-2's
/// own element (Baca: MM-BACA-GENEL), outlined heavy.
pub(super) fn chimney_look() -> Look {
    Look {
        key: "BACA:genel".into(),
        layer: kentos_commands::ek4_layer("BACA", "Genel"),
        heavy: true,
        fill: Some(Fill {
            pattern: "ANSI31".into(),
            scale: 1.0,
            angle: 0.0,
            color: None,
        }),
    }
}

/// A roof (docs/adr/8044 §5): each face a sloped slab, its top the roof's plane over it (the eaves at its storey's
/// top and its offset), the roof's thickness under it; a flat roof a slab of its thickness under its eaves. Its eaves'
/// and ridge's levels are kept for the drawing.
pub(super) fn roof(
    doc: &Document,
    r: &kentos_commands::RoofEntity,
    owner: Option<String>,
    m: &mut Model,
) {
    use kentos_geometry_core::entity::Shape;
    use kentos_geometry_core::geom::roof as core;
    let Shape::Roof { pts, roof: spec } = crate::geometry::roof_shape(r, doc.settings()) else {
        return;
    };
    let Ok(faces) = core::face_planes(&pts, &spec) else {
        return;
    };
    let thickness = r.roof.thickness_m();
    let look = roof_look(&r.roof);
    let finish = Some(r.roof.material_name().to_owned());
    let k = m.roofs.len();
    let mut at = RoofAt {
        eaves: spec.base,
        ridge: spec.base + core::ridge_rise(&pts, &spec).unwrap_or(0.0),
        seat: spec.base - r.roof.offset,
        solids: Vec::new(),
        tops: Vec::new(),
    };
    let solid = |rings: Vec<Vec<P>>, height: Height| Solid {
        rings,
        height,
        voids: Vec::new(),
        marks: Vec::new(),
        finish: finish.clone(),
    };
    // Its chimneys and vents (docs/adr/8044 §6): from the top of the storey it stands on up to their tops, through it:
    // where the line cuts one, the roof's band stops at its sides.
    let stacks: Vec<(usize, &core::Part, Vec<P>, f64)> = spec
        .parts
        .iter()
        .enumerate()
        .filter_map(|(k, part)| {
            let ring = core::part_ring(&pts, &spec, part)?;
            let top = core::part_top(&pts, &spec, part)?;
            (top > at.seat + 1e-6).then_some((k, part, ring, top))
        })
        .collect();
    let holes: Vec<sec::Void> = stacks
        .iter()
        .map(|(_, _, ring, top)| sec::Void {
            ring: ring.clone(),
            bottom: at.seat,
            top: *top,
        })
        .collect();
    // Its layers top down (docs/adr/8071 §8), each a plate under the one over it: how far down from its top and how
    // thick, across its face (upright on a face sloping g: × √(1 + g²)), its look and its finish; none: one build-up of
    // its thickness, upright (docs/adr/8044 §1).
    #[allow(clippy::type_complexity)]
    let (layered, plates): (bool, Vec<(f64, f64, Look, Option<String>)>) =
        if r.roof.layers.is_empty() {
            (false, vec![(0.0, thickness, look.clone(), finish.clone())])
        } else {
            let mut down = 0.0;
            let plates = r
                .roof
                .layers
                .iter()
                .enumerate()
                .map(|(n, l)| {
                    let plate = (
                        down,
                        l.thickness,
                        roof_layer_look(l, &r.roof),
                        if n == 0 { finish.clone() } else { None },
                    );
                    down += l.thickness;
                    plate
                })
                .collect();
            (true, plates)
        };
    if faces.is_empty() {
        for (down, t, look, finish) in &plates {
            at.solids.push(m.solids.len());
            let mut slab = solid(
                vec![pts.clone()],
                Height::Prism {
                    bottom: spec.base - down - t,
                    top: spec.base - down,
                },
            );
            slab.voids = holes.clone();
            slab.finish = finish.clone();
            push(m, slab, look.clone(), owner.clone());
        }
    } else {
        // Its snow guard's line on each sloping face (docs/adr/8044 §8; Sivas İmar Yönetmeliği 42/5).
        let guards = spec
            .snow_guard
            .filter(|d| *d > 1e-9)
            .map_or_else(Vec::new, |d| core::along_eaves(&pts, &spec, -d));
        for (f, (c, dx, dy)) in faces {
            // Its windows' outlines on its top (docs/adr/8044 §6): seen where it is, never cut.
            let plane = |q: P| c + dx * q.x + dy * q.y;
            let mut marks: Vec<[(P, f64); 2]> = spec
                .parts
                .iter()
                .filter(|part| core::part_face(&pts, &spec, part) == Some(f.edge))
                .filter_map(|part| core::part_ring(&pts, &spec, part))
                .flat_map(|ring| {
                    let n = ring.len();
                    (0..n)
                        .map(|i| {
                            let (a, b) = (ring[i], ring[(i + 1) % n]);
                            [(a, plane(a)), (b, plane(b))]
                        })
                        .collect::<Vec<_>>()
                })
                .collect();
            marks.extend(
                guards
                    .iter()
                    .filter(|(i, _)| *i == f.edge)
                    .map(|(_, [a, b])| [(*a, plane(*a)), (*b, plane(*b))]),
            );
            // A layer's thickness across the face, upright on it.
            let upright = if layered {
                (1.0 + dx * dx + dy * dy).sqrt()
            } else {
                1.0
            };
            for (n, (down, t, look, finish)) in plates.iter().enumerate() {
                at.solids.push(m.solids.len());
                let sloped = sec::Sloped {
                    top: c - down * upright,
                    dx,
                    dy,
                    thickness: t * upright,
                    eaves: pts.clone(),
                    roof: k,
                };
                let mut face = solid(vec![f.ring.clone()], Height::Sloped(sloped));
                // Its windows and snow guard on its top layer.
                if n == 0 {
                    face.marks = marks.clone();
                }
                face.voids = holes.clone();
                face.finish = finish.clone();
                push(m, face, look.clone(), owner.clone());
            }
        }
    }
    for (k, part, ring, top) in stacks {
        at.solids.push(m.solids.len());
        at.tops.push((
            top,
            m.solids.len(),
            match part.kind {
                core::PartKind::Vent => "Hava bacası",
                _ => "Baca",
            },
        ));
        let height = Height::Prism {
            bottom: at.seat,
            top,
        };
        // Masonry, not the roof's covering: an elevation does not name its faces "Kiremit".
        let mut stack = solid(vec![ring], height);
        stack.finish = None;
        push_part(m, stack, chimney_look(), owner.clone(), Some(Part::Roof(k)));
    }
    if spec.gutter.is_some() {
        m.rain.push(Rain {
            roof: k,
            pts,
            spec,
            owner,
        });
    }
    m.roofs.push(at);
}

/// A gutter's or a downpipe's look in a section (docs/adr/8044 §8): sheet metal or PVC, unhatched, outlined light, on
/// EK-2's own element (Oluk: MM-OLUK-GENEL; Yağmur İniş Borusu: MM-YIBO-GENEL).
pub(super) fn rain_look(element: &str) -> Look {
    Look {
        key: format!("{element}:genel"),
        layer: kentos_commands::ek4_layer(element, "Genel"),
        heavy: false,
        fill: None,
    }
}

/// A roof's gutter and downpipes (docs/adr/8044 §8; Mimarlık Hizmetleri Şartnamesi, görünüşler 14.3.5 e "Yağmur
/// olukları inişleri … gösterilir" and, uygulama projesinde, h "Yağmur inişleri ve olukları … gösterilir"): the gutter
/// a half-round band hanging from the eaves, its top at their level; a downpipe from under it back to the wall in a 45°
/// swan neck, then down the wall to the graded ground (±0.00); without a wall square in from it within
/// [`PIPE_REACH`] (a roof drawn by its corners, a pipe set past the building's corner) straight down. The wall is the
/// face the drawing has, its finish included, half a metre under the storey's top the roof stands on. Neither is the
/// roof's: no level is written for them, no face of theirs is named.
pub(super) fn rain_water(rain: &Rain, m: &mut Model) {
    use kentos_geometry_core::geom::roof as core;
    use kentos_num::hypot;
    let Rain {
        roof: k,
        pts,
        spec,
        owner,
    } = rain;
    let Some(g) = spec.gutter.filter(|g| *g > 1e-9) else {
        return;
    };
    let bottom = spec.base - g * core::GUTTER_DEPTH;
    let probe = m.roofs.get(*k).map_or(spec.base, |r| r.seat) - 0.5;
    let plain = |rings: Vec<Vec<P>>, height: Height| Solid {
        rings,
        height,
        voids: Vec::new(),
        marks: Vec::new(),
        finish: None,
    };
    let mut made: Vec<(Solid, Look)> = Vec::new();
    for (_, band) in core::gutter_bands(pts, spec) {
        let height = Height::Prism {
            bottom,
            top: spec.base,
        };
        made.push((plain(vec![band], height), rain_look("OLUK")));
    }
    for part in spec
        .parts
        .iter()
        .filter(|p| p.kind == core::PartKind::Downpipe)
    {
        let wall = |from: P, inward: P| face_ahead(m, from, inward, probe, PIPE_REACH);
        let Some(way) = core::downpipe_way(pts, spec, part, wall) else {
            continue;
        };
        let half = part.width / 2.0;
        let (along, across) = (way.along, P::new(-way.along.y, way.along.x));
        let at = |c: P, s: f64, t: f64| {
            P::new(
                c.x + (along.x * s + across.x * t) * half,
                c.y + (along.y * s + across.y * t) * half,
            )
        };
        let back = hypot(way.down.x - way.outlet.x, way.down.y - way.outlet.y);
        let mut top = bottom;
        if back > 1e-6 {
            // The swan neck: its top at the gutter's bottom over the outlet, falling 1:1 to the wall; upright it is
            // its diameter × √2 thick.
            let v = P::new(
                (way.down.x - way.outlet.x) / back,
                (way.down.y - way.outlet.y) / back,
            );
            let thickness = part.width * std::f64::consts::SQRT_2;
            let mut ring = vec![
                at(way.outlet, -1.0, 0.0),
                at(way.down, -1.0, 0.0),
                at(way.down, 1.0, 0.0),
                at(way.outlet, 1.0, 0.0),
            ];
            if area(&ring) < 0.0 {
                ring.reverse();
            }
            let sloped = sec::Sloped {
                top: bottom + v.x * way.outlet.x + v.y * way.outlet.y,
                dx: -v.x,
                dy: -v.y,
                thickness,
                eaves: ring.clone(),
                roof: *k,
            };
            made.push((plain(vec![ring], Height::Sloped(sloped)), rain_look("YIBO")));
            top = bottom - back - thickness / 2.0;
        }
        if top > 1e-6 {
            let ring = vec![
                at(way.down, -1.0, -1.0),
                at(way.down, 1.0, -1.0),
                at(way.down, 1.0, 1.0),
                at(way.down, -1.0, 1.0),
            ];
            let height = Height::Prism { bottom: 0.0, top };
            made.push((plain(vec![ring], height), rain_look("YIBO")));
        }
    }
    for (solid, look) in made {
        push(m, solid, look, owner.clone());
    }
}

/// How far a downpipe looks in for the wall it runs down, metres: PAİY 42's widest eaves (1.00 m), the widest gutter
/// (0.50 m) and as much again.
pub(super) const PIPE_REACH: f64 = 2.0;

/// How far from `from` along `dir` (a unit vector) the nearest solid standing at height `z` begins, within `reach`: a
/// wall's or a column's face, its finish included; none when nothing stands there.
pub(super) fn face_ahead(m: &Model, from: P, dir: P, z: f64, reach: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    for s in &m.solids {
        let Height::Prism { bottom, top } = s.height else {
            continue;
        };
        if z < bottom || z > top {
            continue;
        }
        for ring in &s.rings {
            let n = ring.len();
            for i in 0..n {
                let (a, b) = (ring[i], ring[(i + 1) % n]);
                let e = P::new(b.x - a.x, b.y - a.y);
                let den = dir.x * e.y - dir.y * e.x;
                if den.abs() < 1e-12 {
                    continue;
                }
                let w = P::new(a.x - from.x, a.y - from.y);
                let t = (w.x * e.y - w.y * e.x) / den;
                let u = (w.x * dir.y - w.y * dir.x) / den;
                if t > 1e-9
                    && t <= reach
                    && (-1e-9..=1.0 + 1e-9).contains(&u)
                    && best.is_none_or(|b| t < b)
                {
                    best = Some(t);
                }
            }
        }
    }
    best
}

/// A ring's signed area, counter-clockwise positive.
pub(super) fn area(ring: &[P]) -> f64 {
    kentos_geometry_core::geometry::ring_area(ring)
}

/// A stair (docs/adr/8042 §3): its body as the geometry core builds it (`stair_body`: each straight leg a flight, a
/// balanced stair's winders and a curved stair's treads one by one, each landing a slab), as thick as the slab it
/// arrives at (`Document::stair_waist`, docs/adr/8080); without one, solid down to its floor. A curved stair's arcs are
/// true (`Model::exact`); the section draws their chords.
pub(super) fn stair(
    doc: &Document,
    s: &kentos_commands::StairFields,
    owner: Option<String>,
    m: &mut Model,
) {
    use kentos_geometry_core::entity::{Shape, polygon_ring};
    use kentos_geometry_core::geom::stair_body::{StairPart, stair_body};
    let Shape::Stair { pts, stair: spec } = kentos_formats::arch_elements::core_stair(s) else {
        return;
    };
    if pts.len() < 2 {
        m.left.insert((Left::Curved, owner));
        return;
    }
    let (base, _) = floor_of(&m.levels, s.arch.level.as_deref());
    let waist = doc.stair_waist(s);
    if waist.is_none() {
        m.left.insert((Left::StairWaist, owner.clone()));
    }
    if spec.bulge != 0.0 {
        m.left.insert((Left::Curved, owner.clone()));
    }
    let look = concrete_look();
    for part in stair_body(&pts, &spec, base, waist) {
        match part {
            StairPart::Flight { ring, flight } => push(
                m,
                Solid {
                    rings: vec![ring],
                    height: Height::Flight(flight),
                    voids: Vec::new(),
                    marks: Vec::new(),
                    finish: None,
                },
                look.clone(),
                owner.clone(),
            ),
            StairPart::Prism {
                ring,
                bulges: Some(bulges),
                bottom,
                top,
            } => {
                let solid = Solid {
                    rings: vec![polygon_ring(&ring, Some(&bulges))],
                    height: Height::Prism { bottom, top },
                    voids: Vec::new(),
                    marks: Vec::new(),
                    finish: None,
                };
                push_exact(m, solid, look.clone(), owner.clone(), vec![(ring, bulges)]);
            }
            StairPart::Prism {
                ring,
                bulges: None,
                bottom,
                top,
            } => push(
                m,
                Solid {
                    rings: vec![ring],
                    height: Height::Prism { bottom, top },
                    voids: Vec::new(),
                    marks: Vec::new(),
                    finish: None,
                },
                look.clone(),
                owner.clone(),
            ),
        }
    }
    // Its railings over it (docs/adr/8128): a straight stair's; a curved stair's and a balanced stair's winders' none.
    let step = kentos_commands::RAILING_GAP + BALUSTER_WIDTH;
    let runs = kentos_geometry_core::geom::stair_rails::stair_rails(&pts, &spec, base, step);
    push_rails(m, runs, owner);
}

/// A stair's or a ramp's railings (docs/adr/8128) drawn as a balustered railing is (ADR 8045 §3), on its layer: each
/// piece's top rail a solid `TOP_RAIL_DEPTH` deep across and down, its top [`kentos_commands::RAILING_HEIGHT`] over the
/// piece's walking plane (sloped with it over a flight or a ramp's run); its balusters lines of a solid without a
/// footprint, each from its foot to the top rail's underside. Parts of their side's railing, not the stair's or the
/// ramp's body.
pub(super) fn push_rails(
    m: &mut Model,
    runs: Vec<kentos_geometry_core::geom::stair_rails::RailRun>,
    owner: Option<String>,
) {
    use kentos_commands::RailingInfill;
    let (h, d) = (kentos_commands::RAILING_HEIGHT, TOP_RAIL_DEPTH);
    let look = Look {
        key: format!("KORK:{}", RailingInfill::Balusters.name()),
        layer: kentos_commands::ek4_layer("KORK", RailingInfill::Balusters.layer_word()),
        heavy: false,
        fill: None,
    };
    for run in runs {
        let part = Some(Part::Rail(usize::from(!run.left)));
        let (ex, ey) = (run.b.x - run.a.x, run.b.y - run.a.y);
        let l = kentos_num::hypot(ex, ey);
        if l <= 1e-9 {
            continue;
        }
        // Across it, half the rail's depth either side of its line.
        let (nx, ny) = (-ey / l * d / 2.0, ex / l * d / 2.0);
        let band = vec![
            P::new(run.a.x - nx, run.a.y - ny),
            P::new(run.b.x - nx, run.b.y - ny),
            P::new(run.b.x + nx, run.b.y + ny),
            P::new(run.a.x + nx, run.a.y + ny),
        ];
        let height = if run.plane.is_flat() {
            Height::Prism {
                bottom: run.plane.top + h - d,
                top: run.plane.top + h,
            }
        } else {
            Height::Sloped(sec::Sloped {
                top: run.plane.top + h,
                dx: run.plane.dx,
                dy: run.plane.dy,
                thickness: d,
                // Every edge of it has its face; no roof's hip or ridge is taken from it.
                eaves: band.clone(),
                roof: RAMP_FACES + m.solids.len(),
            })
        };
        let rail = Solid {
            rings: vec![band],
            height,
            voids: Vec::new(),
            marks: Vec::new(),
            finish: None,
        };
        push_part(m, rail, look.clone(), owner.clone(), part);
        if run.balusters.is_empty() {
            continue;
        }
        let head = |q: P| run.plane.z(q) + h - d;
        let marks: Vec<[(P, f64); 2]> = run
            .balusters
            .iter()
            .map(|&(q, foot)| [(q, foot), (q, head(q))])
            .collect();
        let bottom = run
            .balusters
            .iter()
            .map(|b| b.1)
            .fold(f64::INFINITY, f64::min);
        let top = run
            .balusters
            .iter()
            .map(|b| head(b.0))
            .fold(f64::NEG_INFINITY, f64::max);
        let lines = Solid {
            rings: Vec::new(),
            height: Height::Prism { bottom, top },
            voids: Vec::new(),
            marks,
            finish: None,
        };
        push_part(m, lines, look.clone(), owner.clone(), part);
    }
}

/// A placed block's outline in plan (docs/adr/8070 §5): the box of what its block draws with the insert's values,
/// placed as the insert is (moved, turned, scaled, mirrored); none for a block that draws nothing.
pub fn fixture_outline(doc: &Document, i: &kentos_commands::InsertEntity) -> Option<Vec<P>> {
    let [x0, y0, x1, y1] = crate::blocks::fixture_housing_bounds(doc.block(i.block)?)
        .or_else(|| crate::blocks::definition_box(doc, i.block, Some(&i.parameters)))?;
    let m = kentos_geometry_core::block::placement_xy(
        P::new(i.p.x, i.p.y),
        i.scale,
        i.y_scale.unwrap_or(i.scale),
        i.rotation,
        i.mirror,
    );
    Some(
        [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            .iter()
            .map(|(x, y)| P::new(m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]))
            .collect(),
    )
}

/// A block that is a building element with a body (docs/adr/8070 §5): a box over its outline from its underside over its
/// storey's floor up its height, outlined light on its class's EK-2 element (Tefriş's Mobilya and Vitrifiye, Asansör);
/// cut where the line crosses it, seen past it. A block that is no building element, or has no height, is not in the
/// model.
pub(super) fn fixture(
    doc: &Document,
    i: &kentos_commands::InsertEntity,
    owner: Option<String>,
    m: &mut Model,
) {
    use kentos_commands::BlockElementClass as C;
    let Some(el) = doc
        .block(i.block)
        .and_then(|d| d.card.as_ref())
        .and_then(|c| c.element.as_ref())
    else {
        return;
    };
    let Some(height) = el.height else { return };
    let Some(ring) = fixture_outline(doc, i) else {
        return;
    };
    let (floor, _) = floor_of(&m.levels, i.arch.level.as_deref());
    let bottom = floor + el.elevation.unwrap_or(0.0);
    let (element, word) = match el.class {
        C::Furniture => ("TEFR", "Mobilya"),
        C::SanitaryTerminal => ("TEFR", "Vitrifiye"),
        C::ElectricAppliance => ("TEFR", "Elektrikli cihaz"),
        C::TransportElement => ("ASAN", "Genel"),
    };
    push(
        m,
        Solid {
            rings: vec![ring],
            height: Height::Prism {
                bottom,
                top: bottom + height,
            },
            voids: Vec::new(),
            marks: Vec::new(),
            finish: None,
        },
        Look {
            key: format!("{element}:{}", fold(word)),
            layer: kentos_commands::ek4_layer(element, word),
            heavy: false,
            fill: None,
        },
        owner,
    );
}

/// The index a ramp's run takes as its sloped slab's roof (docs/adr/8070 §1): far past any roof's, so a section never
/// takes an edge of it for a roof's hip or ridge drawn once.
pub(super) const RAMP_FACES: usize = usize::MAX / 4;

/// A ramp's body (docs/adr/8070 §1): each sloped run a sloped slab whose plane rises from the height at the run's start
/// to the one at its end (the rise shared out over the runs by their lengths, as the plan's arrow and levels read it),
/// and each landing a flat slab at the height it stands at. Both are as thick as the slab the ramp arrives at, else
/// the one it starts from (a stair's waist), else a slab's own thickness: under a ramp on the ground lies its fill,
/// which is ground, and the model holds no ground (EK-4 4.30).
pub(super) fn ramp(
    r: &kentos_commands::RampFields,
    slabs: &[SlabAt],
    owner: Option<String>,
    m: &mut Model,
) {
    use kentos_geometry_core::entity::Shape;
    use kentos_geometry_core::geom::arch::{Walk, band, ramp_landings};
    use kentos_geometry_core::geom::stair_rails::{Plane, Stretch, rail_runs};
    let Shape::Ramp { pts, ramp: spec } = kentos_formats::arch_elements::core_ramp(r) else {
        return;
    };
    if pts.len() < 2 || spec.width.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return;
    }
    let walk = Walk::of(&pts);
    let landings = ramp_landings(&walk, &spec);
    // Its sloped length before walking distance s: the distance less the landings' parts before it.
    let run_before = |s: f64| -> f64 {
        s - landings
            .iter()
            .map(|(a, b)| (s.min(*b) - a).max(0.0))
            .sum::<f64>()
    };
    let total = run_before(walk.length());
    let base = r.base.unwrap_or(0.0);
    let height = |s: f64| -> f64 {
        if total > 1e-12 {
            base + r.rise * run_before(s) / total
        } else {
            base
        }
    };
    let (start, end) = (pts[0], pts[pts.len() - 1]);
    let arrive = base + r.rise;
    let waist = slabs
        .iter()
        .find(|sl| sl.holds(end) && (sl.top - arrive).abs() <= 0.5)
        .or_else(|| {
            slabs
                .iter()
                .find(|sl| sl.holds(start) && (sl.top - base).abs() <= 0.5)
        })
        .map_or(kentos_commands::SLAB_THICKNESS, |sl| sl.thickness);
    let look = concrete_look();
    let half = spec.width / 2.0;
    // Its stretches for its railings (docs/adr/8128): each run's surface, each landing's floor.
    let mut stretches: Vec<Stretch> = Vec::new();
    for k in 0..pts.len() - 1 {
        let (a, b) = (pts[k], pts[k + 1]);
        let (sa, sb) = (walk.at[k], walk.at[k + 1]);
        let len = sb - sa;
        if len <= 1e-9 {
            continue;
        }
        let dir = P::new((b.x - a.x) / len, (b.y - a.y) / len);
        let across = P::new(-dir.y, dir.x);
        // Its run: from the end of a landing that holds its start (else its start) to the start of one that holds its
        // end (else its end); landings stand only at the line's corners.
        let lo = landings
            .iter()
            .find(|(x, y)| *x <= sa + 1e-9 && *y > sa + 1e-9)
            .map_or(sa, |(_, y)| *y);
        let hi = landings
            .iter()
            .find(|(x, y)| *x < sb - 1e-9 && *y >= sb - 1e-9)
            .map_or(sb, |(x, _)| *x);
        if hi - lo <= 1e-9 {
            continue;
        }
        let at = |s: f64| P::new(a.x + dir.x * (s - sa), a.y + dir.y * (s - sa));
        let (fa, fb) = (at(lo), at(hi));
        let ring = vec![
            P::new(fa.x - across.x * half, fa.y - across.y * half),
            P::new(fb.x - across.x * half, fb.y - across.y * half),
            P::new(fb.x + across.x * half, fb.y + across.y * half),
            P::new(fa.x + across.x * half, fa.y + across.y * half),
        ];
        let (z0, z1) = (height(lo), height(hi));
        let grade = (z1 - z0) / (hi - lo);
        let (dx, dy) = (grade * dir.x, grade * dir.y);
        let sloped = sec::Sloped {
            top: z0 - dx * fa.x - dy * fa.y,
            dx,
            dy,
            // Its slab's thickness across it, measured upright as a sloped slab's is.
            thickness: waist * (1.0 + grade * grade).sqrt(),
            // Every edge of a run has its face: its sides, and its ends where it meets a landing or a floor.
            eaves: ring.clone(),
            roof: RAMP_FACES + m.solids.len(),
        };
        stretches.push(Stretch {
            from: lo,
            to: hi,
            segment: Some(k),
            plane: Plane {
                top: sloped.top,
                dx,
                dy,
            },
            steps: Vec::new(),
        });
        push(
            m,
            Solid {
                rings: vec![ring],
                height: Height::Sloped(sloped),
                voids: Vec::new(),
                marks: Vec::new(),
                finish: None,
            },
            look.clone(),
            owner.clone(),
        );
    }
    let outline = band(&pts, half);
    for (x, y) in &landings {
        let top = height(*x);
        stretches.push(Stretch {
            from: *x,
            to: *y,
            segment: None,
            plane: Plane::flat(top),
            steps: Vec::new(),
        });
        let Some(ring) = kentos_geometry_core::geom::stair_body::band_cut(&walk, &outline, *x, *y)
        else {
            continue;
        };
        push(
            m,
            Solid {
                rings: vec![ring],
                height: Height::Prism {
                    bottom: top - waist,
                    top,
                },
                voids: Vec::new(),
                marks: Vec::new(),
                finish: None,
            },
            look.clone(),
            owner.clone(),
        );
    }
    // Its railings over it (docs/adr/8128): over each run its surface, over each landing its floor.
    let step = kentos_commands::RAILING_GAP + BALUSTER_WIDTH;
    push_rails(
        m,
        rail_runs(&walk, spec.railings, half, &stretches, step),
        owner,
    );
}

/// The block a section mark's section is drawn into: its id from the mark's (a section is its mark's), the same in
/// every file.
pub fn block_id(mark: Uuid) -> kentos_commands::BlockId {
    let digest = Sha256::digest(format!("kentos.section/{mark}").as_bytes());
    let mut b = [0u8; 16];
    b.copy_from_slice(&digest[..16]);
    // A UUID of version 8 (custom), its variant RFC 9562's.
    b[6] = (b[6] & 0x0f) | 0x80;
    b[8] = (b[8] & 0x3f) | 0x80;
    kentos_commands::BlockId(b)
}

/// How a section is called from its mark's words: "A-A" for a mark "A"; "Kesit" for none.
pub fn label(mark: &str) -> String {
    let m = mark.trim();
    if m.is_empty() {
        "Kesit".into()
    } else {
        format!("{m}-{m}")
    }
}

/// Its title as Türkiye writes one under a section: "A-A KESİTİ".
pub fn title(mark: &str) -> String {
    let m = mark.trim();
    if m.is_empty() {
        "KESİT".into()
    } else {
        format!("{}-{} KESİTİ", upper(m), upper(m))
    }
}

/// Turkish upper case: i → İ, ı → I.
pub(super) fn upper(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            'i' => vec!['İ'],
            'ı' => vec!['I'],
            c => c.to_uppercase().collect(),
        })
        .collect()
}

/// The block's name by the digital project regulation's EK-4 Tablo 4.4: MM-XXXX-KESIT and its mark ("MM-XXXX-KESITA").
pub fn block_name(mark: &str) -> String {
    let word = kentos_commands::ek4_word(mark, 10);
    kentos_commands::ek4_layer(kentos_commands::EK4_GENERAL, &format!("KESIT{word}"))
}

/// A level's words as a section writes them (EK-4 Şekil 4.3): "+3.00", "±0.00", "-2.75".
pub fn level_words(z: f64) -> String {
    let t = kentos_geometry_core::geom::arch::level_text(z);
    if t == "+0.00" { "±0.00".into() } else { t }
}

/// What a section draws: its objects in the block's coordinates (its left end at ±0.00 the base point), the layers
/// they are on (EK-4 names), what it left out, and its box.
#[derive(Clone, Debug)]
pub struct Drawn {
    pub entities: Vec<Entity>,
    pub layers: BTreeSet<String>,
    pub left: Vec<(Left, Option<String>)>,
    pub lo: P,
    pub hi: P,
}

/// Writes one object into the drawing on `layer` (a layer's EK-4 name; the command gives it its id).
pub(super) struct Out {
    pub(super) entities: Vec<Value>,
    pub(super) layers: BTreeSet<String>,
}
