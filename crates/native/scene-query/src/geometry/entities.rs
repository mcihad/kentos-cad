//! An entity made from the core's object (geometry.rs re-exports it).

use super::*;

/// An object of `geometry` with the fields every object has from `base`:
/// what `cad.entities.edit` writes (docs/adr/0047). A polyline has no holes.
pub fn entity_of(geometry: &EntityGeometry, base: EntityBase) -> Entity {
    match geometry.clone() {
        EntityGeometry::Point { p, z, parts } => Entity::Point(PointEntity { base, p, z, parts }),
        EntityGeometry::Line { a, b, zs, ms } => {
            let at = |list: &Option<Vec<Option<f64>>>, k: usize| {
                list.as_ref().and_then(|l| l.get(k).copied().flatten())
            };
            Entity::Line(LineEntity {
                base,
                a,
                b,
                za: at(&zs, 0),
                zb: at(&zs, 1),
                ma: at(&ms, 0),
                mb: at(&ms, 1),
            })
        }
        EntityGeometry::Polyline {
            pts,
            bulges,
            zs,
            ms,
            parts,
            closed,
            widths,
        } => Entity::Polyline(PathEntity {
            space_separator: None,
            base,
            pts,
            bulges,
            holes: None,
            zs: held(zs),
            ms: held(ms),
            // Every part as written, its elevations and measures held as the polyline's (docs/adr/0174, 0224).
            parts: parts.map(|ps| {
                ps.into_iter()
                    .map(|mut p| {
                        p.zs = held(p.zs);
                        p.ms = held(p.ms);
                        p.holes = None;
                        p
                    })
                    .collect()
            }),
            closed,
            // All 0 is none (docs/adr/0258 §2).
            widths: widths.filter(|w| w.iter().any(|[a, b]| *a != 0.0 || *b != 0.0)),
        }),
        EntityGeometry::Polygon {
            pts,
            bulges,
            holes,
            zs,
            parts,
        } => {
            let holes_held = |hs: Option<Vec<RingGeometry>>| {
                hs.map(|hs| {
                    hs.into_iter()
                        .map(|mut h| {
                            h.zs = held(h.zs);
                            h
                        })
                        .collect::<Vec<_>>()
                })
            };
            Entity::Polygon(PathEntity {
                space_separator: None,
                ms: None,
                base,
                pts,
                bulges,
                holes: holes_held(holes),
                zs: held(zs),
                // Every part as written, its elevations and its holes' held as the area's (docs/adr/0143).
                parts: parts.map(|ps| {
                    ps.into_iter()
                        .map(|mut p| {
                            p.zs = held(p.zs);
                            p.holes = holes_held(p.holes);
                            p
                        })
                        .collect()
                }),
                closed: false,
                widths: None,
            })
        }
        // A plane's Z as written (docs/adr/9407 decision 18).
        EntityGeometry::Circle { c, r, z } => Entity::Circle(CircleEntity { base, c, r, z }),
        EntityGeometry::Arc { c, r, a0, a1, z } => Entity::Arc(ArcEntity {
            base,
            c,
            r,
            a0,
            a1,
            z,
        }),
        EntityGeometry::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            z,
        } => Entity::Ellipse(EllipseEntity {
            base,
            c,
            major,
            ratio,
            t0,
            t1,
            z,
        }),
        // A curve's points' Zs held as a path's: all `null` is none.
        EntityGeometry::Spline { pts, closed, zs } => Entity::Spline(SplineEntity {
            base,
            pts,
            closed,
            zs: held(zs),
        }),
        EntityGeometry::Nurbs {
            degree,
            ctrl,
            knots,
            weights,
            closed,
            periodic,
            fit,
            tangents,
            fit_tolerance,
            zs,
            fit_zs,
        } => Entity::Nurbs(NurbsEntity {
            base,
            degree,
            ctrl,
            knots,
            weights,
            closed,
            periodic,
            fit,
            tangents,
            fit_tolerance,
            zs: held(zs),
            fit_zs: held(fit_zs),
        }),
        EntityGeometry::Xline { p, dir } => Entity::Xline(ConstructionEntity { base, p, dir }),
        EntityGeometry::Ray { p, dir } => Entity::Ray(ConstructionEntity { base, p, dir }),
        // A width factor of 1 is no width factor (docs/adr/0145): one spelling.
        EntityGeometry::Text {
            annotative,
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
            layout,
            face,
            path,
            z,
        } => Entity::Text(TextEntity {
            annotative,
            base,
            p,
            text,
            height,
            rotation,
            path: path.map(Box::new),
            align,
            width_factor: width_factor.filter(|w| *w != 1.0),
            mask,
            // A geometry is no link: a text written or moved by a command follows no object (docs/adr/0175 §4).
            label_of: None,
            label_scale: None,
            // A spacing of 1 is no spacing (docs/adr/0182): one spelling.
            // An empty layout is no layout: one spelling.
            paragraph: kentos_commands::Paragraph {
                fields: Vec::new(),
                layout: layout.filter(|l| !l.is_plain()),
                box_width,
                line_spacing: line_spacing.filter(|s| *s != 1.0),
                runs,
            }
            .into(),
            face: face.into(),
            z,
        }),
        EntityGeometry::Dimension {
            annotative,
            text_shift,
            breaks,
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
            refs,
            look,
            level,
        } => Entity::Dimension(Box::new(DimensionEntity {
            annotative,
            text_shift,
            breaks,
            base,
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
            refs,
            look,
            level,
        })),
        EntityGeometry::Hatch {
            ring,
            holes,
            pattern,
            assoc,
            boundary,
            annotative,
            z,
        } => {
            // A boundary draws the ring (docs/adr/0328 §1).
            let (ring, holes) = match boundary
                .as_deref()
                .and_then(kentos_domain::hatch_boundaries::drawn)
            {
                Some(drawn) => drawn,
                None => (ring, holes),
            };
            Entity::Hatch(HatchEntity {
                base,
                ring,
                holes,
                pattern: Box::new(pattern),
                assoc: assoc.map(Box::new),
                boundary,
                annotative,
                z,
            })
        }
        EntityGeometry::Insert {
            block,
            p,
            scale,
            y_scale,
            rotation,
            mirror,
            annotative,
            z,
        } => Entity::Insert(InsertEntity {
            arch: Default::default(),
            clipping: None,
            parameters: Default::default(),
            attribute_places: Default::default(),
            base,
            block,
            p,
            scale,
            // One way to write it: the y factor only when it is not the x one (docs/adr/0315 §3).
            y_scale: y_scale.filter(|y| *y != scale),
            rotation,
            mirror,
            annotative,
            z,
        }),
        EntityGeometry::Leader {
            arms,
            annotative,
            pts,
            text,
            height,
            rotation,
            arrow,
            arrow_size,
            mask,
            z,
        } => Entity::Leader(LeaderEntity {
            tip: None,
            leader_style: None,
            blocks: Vec::new(),
            arms: arms
                .unwrap_or_default()
                .into_iter()
                .map(|pts| kentos_commands::LeaderArm { pts, tip: None })
                .collect(),
            annotative,
            base,
            pts,
            text,
            height,
            rotation,
            arrow,
            arrow_size,
            mask,
            z,
        }),
        EntityGeometry::Table {
            styles,
            formulas,
            fields,
            table_style,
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
            face,
            source,
            z,
        } => Entity::Table(Box::new(TableEntity {
            styles: styles.unwrap_or_default(),
            formulas: formulas.unwrap_or_default(),
            fields: fields.unwrap_or_default(),
            base,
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
            face,
            source,
            breaks: None,
            // Absent: none here; an edit keeps the table's (edit.rs, docs/adr/1127 §3).
            table_style: table_style.flatten(),
            z,
        })),
        EntityGeometry::Image(image) => Entity::Image(ImageEntity { base, image }),
        EntityGeometry::Raster(raster) => Entity::Raster(RasterEntity {
            base,
            raster: Box::new(raster),
        }),
        EntityGeometry::PointCloud(cloud) => {
            Entity::PointCloud(kentos_commands::PointCloudEntity {
                base,
                cloud: Box::new(cloud),
            })
        }
        EntityGeometry::Wall(wall) => Entity::Wall(kentos_commands::WallEntity {
            base,
            wall: Box::new(wall),
        }),
    }
}
