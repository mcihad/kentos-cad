//! An object's shape written back into its contract form (geometry.rs re-exports it).

use super::*;

/// `entity` with `shape` as its geometry: the core's answer for it (a moved,
/// rotated, scaled or mirrored copy of its own shape). Every other field is
/// kept, as the web's `withGeometry` keeps them; the geometry fields are the
/// shape's, float64 bit for bit. None when the shape is of another kind: the
/// core's transforms never change a kind.
pub fn with_shape(entity: &Entity, shape: Shape) -> Option<Entity> {
    let mut out = entity.clone();
    match (&mut out, shape) {
        (Entity::Point(e), Shape::Point { p: at, z, parts }) => {
            e.p = p(at);
            e.z = z;
            // Every point too, with its elevation (docs/adr/0174).
            e.parts = points_back(parts);
        }
        (Entity::Line(e), Shape::Line { a, b, .. }) => {
            e.a = p(a);
            e.b = p(b);
        }
        (
            Entity::Polyline(e),
            Shape::Polyline {
                pts,
                bulges,
                holes,
                parts,
                closed,
                widths,
            },
        ) => {
            e.pts = back(pts.into_xy());
            e.bulges = bulges;
            // The transforms keep a closed line closed and scale its widths with it (docs/adr/0258).
            e.closed = closed;
            e.widths = widths;
            let before = e.holes.take();
            e.holes = holes_back(holes, before.as_deref());
            // Every part too, with its elevations and measures (docs/adr/0174, 0224).
            let was = e.parts.take();
            e.parts = parts_back(parts, was.as_deref());
            if e.zs.as_ref().is_some_and(|zs| zs.len() != e.pts.len()) {
                e.zs = None;
            }
            if e.ms.as_ref().is_some_and(|ms| ms.len() != e.pts.len()) {
                e.ms = None;
            }
        }
        (
            Entity::Polygon(e),
            Shape::Polygon {
                pts,
                bulges,
                holes,
                parts: None,
            },
        ) => {
            e.pts = back(pts.into_xy());
            e.bulges = bulges;
            // A transform moves each vertex and keeps it: the elevations stay
            // with their vertices, the holes' too (docs/adr/0142).
            let before = e.holes.take();
            e.holes = holes_back(holes, before.as_deref());
            e.parts = None;
            if e.zs.as_ref().is_some_and(|zs| zs.len() != e.pts.len()) {
                e.zs = None;
            }
        }
        (
            Entity::Polygon(e),
            Shape::Polygon {
                pts,
                bulges,
                holes,
                parts: Some(parts),
            },
        ) => {
            e.pts = back(pts.into_xy());
            e.bulges = bulges;
            let before = e.holes.take();
            e.holes = holes_back(holes, before.as_deref());
            // Every part too, with its elevations and its holes' (docs/adr/0143).
            let was = e.parts.take();
            e.parts = parts_back(Some(parts), was.as_deref());
            if e.zs.as_ref().is_some_and(|zs| zs.len() != e.pts.len()) {
                e.zs = None;
            }
        }
        (Entity::Circle(e), Shape::Circle { c, r }) => {
            e.c = p(c);
            e.r = r;
        }
        // A transform keeps the block and composes the rest (docs/adr/0144 §3).
        (
            Entity::Insert(e),
            Shape::Insert {
                p: at,
                scale,
                rotation,
                mirror,
                ..
            },
        ) => {
            e.p = p(at);
            e.scale = scale;
            e.rotation = rotation;
            e.mirror = mirror.unwrap_or(false);
        }
        (Entity::Arc(e), Shape::Arc { c, r, a0, a1 }) => {
            e.c = p(c);
            e.r = r;
            e.a0 = a0;
            e.a1 = a1;
        }
        (
            Entity::Ellipse(e),
            Shape::Ellipse {
                c,
                major,
                ratio,
                t0,
                t1,
            },
        ) => {
            e.c = p(c);
            e.major = p(major);
            e.ratio = ratio;
            e.t0 = t0;
            e.t1 = t1;
        }
        (Entity::Spline(e), Shape::Spline { pts, closed }) => {
            e.pts = back(pts.into_xy());
            e.closed = closed;
        }
        (
            Entity::Nurbs(e),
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
            },
        ) => {
            e.degree = degree as u32;
            e.ctrl = back(ctrl.into_xy());
            e.knots = knots;
            e.weights = weights;
            e.closed = closed;
            e.periodic = periodic;
            e.fit = fit.map(|f| back(f.into_xy()));
            e.fit_tolerance = fit_tolerance;
            e.tangents = tangents.map(|[a, b]| [a.map(p), b.map(p)]);
        }
        (Entity::Xline(e), Shape::Xline { p: at, dir })
        | (Entity::Ray(e), Shape::Ray { p: at, dir }) => {
            e.p = p(at);
            e.dir = p(dir);
        }
        (
            Entity::Text(e),
            Shape::Text {
                p: at,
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
                face: _,
                path,
            },
        ) => {
            // The face is the object's own (docs/adr/0183): the core carries it through unchanged.
            e.p = p(at);
            e.text = text;
            e.height = height;
            e.rotation = rotation;
            e.align = align.and_then(|a| kentos_commands::TextAlign::from_name(a.name()));
            e.width_factor = width_factor;
            e.mask = mask == Some(true);
            e.paragraph = kentos_commands::Paragraph {
                // Its fields stay; the document shifts them with its letters (docs/adr/0325 §2).
                fields: std::mem::take(&mut e.paragraph.fields),
                layout: contract_layout(flow.as_deref()),
                box_width,
                line_spacing,
                runs: contract_runs(runs),
            }
            .into();
            e.path = path.map(contract_curve).map(Box::new);
        }
        (
            Entity::Dimension(e),
            Shape::Dimension {
                a,
                b,
                offset,
                height,
                text,
                style: _,
                angle,
                c,
                mask,
                za,
                zb,
                look: _,
            },
        ) => {
            // The style and the look are the object's own: the core carries them through unchanged.
            e.a = p(a);
            e.b = p(b);
            e.offset = offset;
            e.height = height;
            e.text = text;
            e.angle = angle;
            e.c = c.map(p);
            e.mask = mask == Some(true);
            e.za = za;
            e.zb = zb;
        }
        (
            Entity::Hatch(e),
            Shape::Hatch {
                ring,
                holes,
                pattern,
                assoc,
                boundary,
            },
        ) => {
            // The core carries the pattern's type through; it turns, scales and reflects
            // its definition, and moves the point it follows from (docs/adr/0186 §8).
            e.ring = back(ring);
            e.holes = holes.map(|hs| hs.into_iter().map(back).collect());
            if let Some(p) = contract_pattern(*pattern) {
                *e.pattern = p;
            }
            e.assoc = assoc.and_then(|a| contract_assoc(*a)).map(Box::new);
            // The exact boundary the core carried (docs/adr/0328 §1); none when it dropped it.
            e.boundary = boundary
                .as_deref()
                .and_then(kentos_formats::blocks::contract_boundary);
        }
        (
            Entity::Leader(e),
            Shape::Leader {
                arms,
                blocks: _,
                pts,
                text,
                height,
                rotation,
                arrow: _,
                arrow_size: _,
                mask,
            },
        ) => {
            // The arrowhead is the object's own: the core carries its name and size through unchanged.
            // Its arms' points; each arm keeps what its tip follows (docs/adr/0326 §1).
            let tips: Vec<Option<kentos_commands::SubRef>> =
                e.arms.iter().map(|a| a.tip.clone()).collect();
            e.arms = arms
                .unwrap_or_default()
                .into_iter()
                .enumerate()
                .map(|(i, a)| kentos_commands::LeaderArm {
                    pts: back(a.pts),
                    tip: tips.get(i).cloned().flatten(),
                })
                .collect();
            e.pts = back(pts);
            e.text = text;
            e.height = height;
            e.rotation = rotation;
            e.mask = mask == Some(true);
        }
        (
            Entity::Table(e),
            Shape::Table {
                styles: _,
                p: at,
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
                source: _,
                breaks,
                face: _,
            },
        ) => {
            // Its face and source are the object's own: the core carries them through unchanged; its parts' sizes
            // as the core scaled them (docs/adr/1030 §7).
            e.breaks = breaks.map(|b| kentos_commands::TableBreaks {
                height: b.height,
                gap: b.gap.unwrap_or(0.0),
                once: b.once == Some(true),
            });
            e.p = p(at);
            e.rotation = rotation;
            e.height = height;
            e.rows = rows;
            e.columns = columns;
            e.cells = cells;
            e.merges = merges
                .unwrap_or_default()
                .into_iter()
                .map(contract_range)
                .collect();
            e.aligns = contract_aligns(aligns);
            e.header = header == Some(true);
            e.grid = grid.as_deref().and_then(TableGrid::from_name);
            e.frame = frame;
        }
        (Entity::Image(e), s @ Shape::Image { .. }) => e.image = contract_image(s)?,
        (Entity::Raster(e), s @ Shape::Raster { .. }) => *e.raster = contract_raster(s)?,
        (Entity::PointCloud(e), s @ Shape::PointCloud { .. }) => *e.cloud = contract_cloud(s)?,
        (Entity::Wall(e), s @ Shape::Wall { .. }) => {
            *e.wall = kentos_formats::walls::contract_wall(&s)?
        }
        // An opening's place along its wall, its width and its jambs (docs/adr/0341 §1); the rest is its own.
        // A space's rings and seed (docs/adr/0342 §3); the rest is its own.
        (Entity::Space(e), Shape::Space { parts, space }) => {
            e.space.parts = parts.iter().map(kentos_formats::spaces::part).collect();
            e.space.seed = space.seed.map(|q| Point { x: q.x, y: q.y });
        }
        // A slab's rings and its edge's runs as a transform carried them (docs/adr/0722 §1): the document writes the
        // runs again after the step; the rest is its own.
        (Entity::Slab(e), Shape::Space { parts, space }) => {
            e.slab.parts = parts.iter().map(kentos_formats::spaces::part).collect();
            // A bound slab's seed goes with its rings, as a space's does (docs/adr/8050 §2): left behind, the outline
            // found again round it was the old room's, or none.
            if let (Some(b), Some(q)) = (&mut e.slab.bound, space.seed) {
                b.seed = Some(Point { x: q.x, y: q.y });
            }
            if let (Some(edge), Some(look)) = (
                &mut e.slab.edge,
                space.slab.as_ref().and_then(|l| l.edge.as_ref()),
            ) {
                edge.width = look.width;
                edge.runs = kentos_formats::spaces::runs(&look.runs);
            }
        }
        // A mass's footprint as a transform carried it (docs/adr/8178); its height and bottom are its own.
        (Entity::Mass(e), Shape::Space { parts, .. }) => {
            e.mass.parts = parts.iter().map(kentos_formats::spaces::part).collect();
        }
        // A grid's, column's, stair's or ramp's path or centre and the sizes a transform scales (docs/adr/0343 §2).
        (Entity::Grid(e), Shape::Grid { pts, bulges, .. }) => {
            e.grid.pts = pts.iter().map(|q| Point { x: q.x, y: q.y }).collect();
            e.grid.bulges = bulges;
        }
        // A mirror swaps an L's width and depth and its legs and moves its anchor (docs/adr/0725 §2, §3).
        (Entity::Column(e), Shape::Column { at, column }) => {
            e.column.at = Point { x: at.x, y: at.y };
            e.column.width = column.width;
            e.column.depth = column.depth;
            e.column.legs = column.legs;
            e.column.rotation = column.rotation;
            e.column.anchor = kentos_commands::ColumnAnchor::of_unit(column.anchor);
        }
        (Entity::Stair(e), Shape::Stair { pts, stair }) => {
            e.stair.pts = pts.iter().map(|q| Point { x: q.x, y: q.y }).collect();
            e.stair.width = stair.width;
            e.stair.tread = stair.tread;
            e.stair.riser_height = stair.riser_height;
            e.stair.landing = stair.landing;
            // A mirror turns a curved stair's arc over (docs/adr/0709).
            e.stair.bulges = (stair.bulge != 0.0).then(|| vec![stair.bulge, 0.0]);
        }
        // A tag's middle (docs/adr/0344 §1): its words are sized on paper.
        (Entity::Tag(e), Shape::Tag { at, .. }) => {
            e.tag.at = Point { x: at.x, y: at.y };
        }
        // A view mark's points, bubble, radius, direction and side (docs/adr/0345 §1): its words are the document's.
        (Entity::ViewMark(e), Shape::ViewMark { points, mark }) => {
            e.mark.points = points.iter().map(|p| Point { x: p.x, y: p.y }).collect();
            e.mark.at = mark.at.map(|a| Point { x: a.x, y: a.y });
            e.mark.radius = mark.radius;
            e.mark.angle = mark.angle;
            e.mark.flip = mark.flip;
        }
        (Entity::Ramp(e), Shape::Ramp { pts, ramp }) => {
            e.ramp.pts = pts.iter().map(|q| Point { x: q.x, y: q.y }).collect();
            e.ramp.width = ramp.width;
            e.ramp.rise = ramp.rise;
            e.ramp.landing = ramp.landing;
        }
        // Its axis, its sizes; which side its body lies by where its middle went (a mirror turns it over).
        (Entity::Beam(e), Shape::Beam { pts, beam }) => {
            e.beam.pts = pts.iter().map(|q| Point { x: q.x, y: q.y }).collect();
            e.beam.width = beam.width;
            e.beam.height = beam.height;
            e.beam.justify = if beam.middle.abs() <= beam.width * 1e-9 {
                kentos_commands::WallJustify::Center
            } else if beam.middle < 0.0 {
                kentos_commands::WallJustify::Left
            } else {
                kentos_commands::WallJustify::Right
            };
        }
        // Its eaves; its slopes stay with their edges (docs/adr/8044 §1).
        (Entity::Roof(e), Shape::Roof { pts, .. }) => {
            e.roof.pts = pts.iter().map(|q| Point { x: q.x, y: q.y }).collect();
        }
        // Its line and its top rail's width (docs/adr/8045 §3); its height, infill and gap stay.
        (Entity::Railing(e), Shape::Railing { pts, railing }) => {
            e.railing.pts = pts.iter().map(|q| Point { x: q.x, y: q.y }).collect();
            e.railing.width = railing.width;
        }
        (
            Entity::Opening(e),
            Shape::Opening {
                at, width, place, ..
            },
        ) => {
            e.opening.at = at;
            e.opening.width = width;
            e.opening.place = place.iter().map(|q| Point { x: q.x, y: q.y }).collect();
        }
        _ => return None,
    }
    Some(out)
}

/// Written elevations as an object holds them (docs/adr/0142): a list with
/// none in it is no list.
pub(super) fn held(zs: Option<Vec<Option<f64>>>) -> Option<Vec<Option<f64>>> {
    zs.filter(|z| z.iter().any(Option::is_some))
}
