//! An object's shape written back into its contract form (geometry.rs re-exports it).

use super::*;

/// `entity` with `shape` as its geometry: the core's answer for it (a moved,
/// rotated, scaled or mirrored copy of its own shape). Every other field is
/// kept; the geometry fields are the shape's, float64 bit for bit. None when
/// the shape is of another kind: the core's transforms never change a kind.
pub fn with_shape(entity: &Entity, shape: Shape) -> Option<Entity> {
    let mut out = entity.clone();
    match (&mut out, shape) {
        (Entity::Point(e), Shape::Point { p: at, z, parts }) => {
            e.p = p(at);
            e.z = z;
            // Every point too, with its elevation (docs/adr/0174).
            e.parts = points_back(parts);
        }
        (Entity::Line(e), Shape::Line { a, b, za, zb }) => {
            e.a = p(a);
            e.b = p(b);
            // The ends' Zs as the operation gave them; a line in plan keeps its own (`zs_back`'s rule).
            if za.is_some() || zb.is_some() {
                (e.za, e.zb) = (za, zb);
            }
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
            (e.pts, e.zs) = zs_back(pts, e.zs.as_deref());
            e.bulges = bulges;
            // The transforms keep a closed line closed and scale its widths with it (docs/adr/0258).
            e.closed = closed;
            e.widths = widths;
            let before = e.holes.take();
            e.holes = holes_back(holes, before.as_deref());
            // Every part too, with its elevations and measures (docs/adr/0174, 0224).
            let was = e.parts.take();
            e.parts = parts_back(parts, was.as_deref());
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
            // A transform moves each vertex and keeps it: the elevations stay
            // with their vertices, the holes' too (docs/adr/0142).
            (e.pts, e.zs) = zs_back(pts, e.zs.as_deref());
            e.bulges = bulges;
            let before = e.holes.take();
            e.holes = holes_back(holes, before.as_deref());
            e.parts = None;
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
            (e.pts, e.zs) = zs_back(pts, e.zs.as_deref());
            e.bulges = bulges;
            let before = e.holes.take();
            e.holes = holes_back(holes, before.as_deref());
            // Every part too, with its elevations and its holes' (docs/adr/0143).
            let was = e.parts.take();
            e.parts = parts_back(Some(parts), was.as_deref());
        }
        // A plane's Z as the operation gave it; an object the operation left in plan keeps its own (the line's rule,
        // docs/adr/9407 decision 18).
        (Entity::Circle(e), Shape::Circle { c, r, z }) => {
            e.c = p(c);
            e.r = r;
            e.z = z.or(e.z);
        }
        // A transform keeps the block and composes the rest (docs/adr/0144 §3).
        (
            Entity::Insert(e),
            Shape::Insert {
                p: at,
                scale,
                rotation,
                mirror,
                z,
                ..
            },
        ) => {
            e.p = p(at);
            e.scale = scale;
            e.rotation = rotation;
            e.mirror = mirror.unwrap_or(false);
            e.z = z.or(e.z);
        }
        (Entity::Arc(e), Shape::Arc { c, r, a0, a1, z }) => {
            e.c = p(c);
            e.r = r;
            e.a0 = a0;
            e.a1 = a1;
            e.z = z.or(e.z);
        }
        (
            Entity::Ellipse(e),
            Shape::Ellipse {
                c,
                major,
                ratio,
                t0,
                t1,
                z,
            },
        ) => {
            e.c = p(c);
            e.major = p(major);
            e.ratio = ratio;
            e.t0 = t0;
            e.t1 = t1;
            e.z = z.or(e.z);
        }
        // A curve's points with the Zs the operation gave them, else its own while they are as many (`zs_back`).
        (Entity::Spline(e), Shape::Spline { pts, closed }) => {
            (e.pts, e.zs) = zs_back(pts, e.zs.as_deref());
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
            (e.ctrl, e.zs) = zs_back(ctrl, e.zs.as_deref());
            e.knots = knots;
            e.weights = weights;
            e.closed = closed;
            e.periodic = periodic;
            (e.fit, e.fit_zs) = match fit {
                Some(f) => {
                    let (f, zs) = zs_back(f, e.fit_zs.as_deref());
                    (Some(f), zs)
                }
                None => (None, None),
            };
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
                z,
            },
        ) => {
            // The face is the object's own (docs/adr/0183): the core carries it through unchanged.
            e.p = p(at);
            e.z = z.or(e.z);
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
                z,
            },
        ) => {
            // The core carries the pattern's type through; it turns, scales and reflects
            // its definition, and moves the point it follows from (docs/adr/0186 §8).
            e.ring = back(ring);
            e.z = z.or(e.z);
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
                z,
            },
        ) => {
            e.z = z.or(e.z);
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
                z,
            },
        ) => {
            e.z = z.or(e.z);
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
        (Entity::Image(e), s @ Shape::Image { .. }) => {
            let own = e.image.z;
            e.image = contract_image(s)?;
            e.image.z = e.image.z.or(own);
        }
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

#[cfg(test)]
mod z_tests {
    use super::*;
    use kentos_geometry_core::entity::Entity as CoreEntity;
    use kentos_geometry_core::ops::grips::move_grip;

    fn entity(json: &str) -> Entity {
        serde_json::from_str(json).expect("an object")
    }

    /// A straight edge's middle let go on the edge (a plane grip, docs/adr/0160 §4, 9407 decision 8) adds a vertex at
    /// the edge's Z there, and let go off it one without a Z: the object takes the Zs the core gives, one more than it
    /// had, its other vertices keeping theirs; a line its ends'.
    #[test]
    fn the_object_takes_the_zs_the_core_gives() {
        let path = entity(
            r#"{"kind":"polyline","id":3,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0},{"x":10,"y":0},{"x":10,"y":10}],"zs":[10,20,30]}"#,
        );
        // Its grips: the three vertices, then the two edges' middles; the second edge's is grip 4.
        let grip = |to: Vec2| {
            let moved = move_grip(&CoreEntity::new(shape(&path)), 4, to).expect("a grip");
            let Some(Entity::Polyline(after)) = with_shape(&path, moved.shape) else {
                panic!("a polyline")
            };
            assert_eq!(after.pts.len(), 4);
            after.zs
        };
        // (10, 4) is on the edge, 40 % of the way from 20 m to 30 m; (12, 5) is off it.
        assert_eq!(
            grip(Vec2::new(10.0, 4.0)),
            Some(vec![Some(10.0), Some(20.0), Some(24.0), Some(30.0)])
        );
        assert_eq!(
            grip(Vec2::new(12.0, 5.0)),
            Some(vec![Some(10.0), Some(20.0), None, Some(30.0)])
        );
        let line = entity(
            r#"{"kind":"line","id":2,"layerId":"a","attrs":{},"a":{"x":0,"y":0},"b":{"x":3,"y":4},"za":1,"zb":2}"#,
        );
        let moved =
            move_grip(&CoreEntity::new(shape(&line)), 1, Vec2::new(6.0, 8.0)).expect("a grip");
        let Some(Entity::Line(after)) = with_shape(&line, moved.shape) else {
            panic!("a line")
        };
        assert_eq!((after.za, after.zb), (Some(1.0), Some(2.0)));
    }

    /// A path in plan, from an operation that does not carry Zs, leaves the object's while its vertices are as many,
    /// and none when they are not (docs/adr/0142).
    #[test]
    fn a_path_in_plan_keeps_the_object_s_zs_while_its_vertices_are_as_many() {
        let path = entity(
            r#"{"kind":"polyline","id":3,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0},{"x":10,"y":0}],"zs":[10,20]}"#,
        );
        let plane = |pts: Vec<Vec2>| Shape::Polyline {
            pts: Coords::plane(pts),
            bulges: None,
            holes: None,
            parts: None,
            closed: false,
            widths: None,
        };
        let moved = plane(vec![Vec2::new(1.0, 1.0), Vec2::new(11.0, 1.0)]);
        let Some(Entity::Polyline(after)) = with_shape(&path, moved) else {
            panic!("a polyline")
        };
        assert_eq!(after.zs, Some(vec![Some(10.0), Some(20.0)]));
        let more = plane(vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(5.0, 0.0),
            Vec2::new(10.0, 0.0),
        ]);
        let Some(Entity::Polyline(after)) = with_shape(&path, more) else {
            panic!("a polyline")
        };
        assert_eq!(after.zs, None);
    }
}
