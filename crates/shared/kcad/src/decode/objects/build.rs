//! An object built from its read fields: its geometry, and a table's cells and source.

use super::*;

pub(super) fn build(
    r: &mut Reader<'_>,
    kind: Kind,
    index: usize,
    f: &mut Fields,
) -> Result<Entity, KcadError> {
    // The slot a reader gives: 1, 2, 3 … in file order (§6.6). A payload holds far fewer than 2³² objects.
    let slot = u32::try_from(index + 1).unwrap_or(u32::MAX);
    let look = std::mem::take(&mut f.object_look);
    if let Some(problem) = kentos_contracts::look_problem(
        &look,
        f.color.is_some(),
        f.line_weight.is_some(),
        f.uid.is_none(),
    ) {
        return Err(r.fail(Code::BadValue, &problem));
    }
    if look.wipeout.is_some() && !matches!(kind, Kind::Polygon) {
        let name = KINDS
            .iter()
            .find(|(_, k)| *k == kind)
            .map_or("?", |(n, _)| n);
        if let Some(problem) = kentos_contracts::wipeout_problem(&look, name) {
            return Err(r.fail(Code::BadValue, &problem));
        }
    }
    // Only a point with its own symbol has a symbol size and turn (docs/adr/9377), or reads another object's
    // attributes (docs/adr/9378).
    if look.symbol_place.is_some() || look.symbol_of.is_some() {
        let name = KINDS
            .iter()
            .find(|(_, k)| *k == kind)
            .map_or("?", |(n, _)| n);
        if let Some(problem) =
            kentos_contracts::symbol_place_problem(&look, name, f.symbol.is_some()).or_else(|| {
                kentos_contracts::symbol_of_problem(
                    &look,
                    name,
                    f.symbol.is_some(),
                    f.uid.is_none(),
                )
            })
        {
            return Err(r.fail(Code::BadValue, &problem));
        }
    }
    // Only a hatch has a background, `#RRGGBB` in capitals (docs/adr/9382).
    if look.background.is_some() {
        let name = KINDS
            .iter()
            .find(|(_, k)| *k == kind)
            .map_or("?", |(n, _)| n);
        if let Some(problem) = kentos_contracts::background_problem(&look, name) {
            return Err(r.fail(Code::BadValue, &problem));
        }
    }
    // A plan's part is of a kind that can be it.
    if look.plan_part.is_some() {
        let name = KINDS
            .iter()
            .find(|(_, k)| *k == kind)
            .map_or("?", |(n, _)| n);
        if let Some(problem) = kentos_contracts::plan_part_problem(&look, name, f.uid.is_none()) {
            return Err(r.fail(Code::BadValue, &problem));
        }
    }
    let base = EntityBase {
        look,
        id: slot,
        layer_id: required(r, f.layer_id.take(), "layerId")?,
        color: f.color.take(),
        attrs: required(r, f.attrs.take(), "attrs")?,
        label: f.label.take(),
        symbol: f.symbol.take(),
        line_weight: f.line_weight.take(),
        attachments: f.attachments.take().unwrap_or_default(),
    };
    Ok(match kind {
        Kind::Point => Entity::Point(PointEntity {
            base,
            p: required(r, f.p, "p")?,
            z: f.z,
            parts: f.point_parts.take(),
        }),
        Kind::Line => Entity::Line(LineEntity {
            base,
            a: required(r, f.a, "a")?,
            b: required(r, f.b, "b")?,
            za: f.za,
            zb: f.zb,
            ma: f.ma,
            mb: f.mb,
        }),
        Kind::Polyline | Kind::Polygon => {
            let pts = required(r, f.pts.take(), "pts")?;
            let zs = as_long_as(r, f.zs.take(), f.zs_at, pts.len(), "zs", VERTICES)?;
            let ms = measures_as_long_as(r, f.ms.take(), f.ms_at, pts.len())?;
            let path = PathEntity {
                space_separator: f.space_separator.take().map(Box::new),
                base,
                pts,
                bulges: f.bulges.take(),
                holes: f.rings.take(),
                zs,
                ms,
                parts: f.parts.take(),
                closed: f.closed.take().unwrap_or(false),
                widths: f.widths.take(),
            };
            if kind == Kind::Polygon {
                Entity::Polygon(path)
            } else {
                Entity::Polyline(path)
            }
        }
        // A kind in a plane: its plane's Z, `kentos.xyz`'s (docs/adr/9407 decision 18), as every one below.
        Kind::Circle => Entity::Circle(CircleEntity {
            base,
            c: required(r, f.c, "c")?,
            r: required(r, f.r, "r")?,
            z: f.z,
        }),
        Kind::Arc => Entity::Arc(ArcEntity {
            base,
            c: required(r, f.c, "c")?,
            r: required(r, f.r, "r")?,
            a0: required(r, f.a0, "a0")?,
            a1: required(r, f.a1, "a1")?,
            z: f.z,
        }),
        Kind::Ellipse => Entity::Ellipse(EllipseEntity {
            base,
            c: required(r, f.c, "c")?,
            major: required(r, f.major, "major")?,
            ratio: required(r, f.ratio, "ratio")?,
            t0: required(r, f.t0, "t0")?,
            t1: required(r, f.t1, "t1")?,
            z: f.z,
        }),
        Kind::Spline => {
            let pts = required(r, f.pts.take(), "pts")?;
            let zs = as_long_as(r, f.zs.take(), f.zs_at, pts.len(), "zs", POINTS)?;
            Entity::Spline(SplineEntity {
                base,
                pts,
                closed: required(r, f.closed, "closed")?,
                zs,
            })
        }
        Kind::Nurbs => {
            let mut e = kentos_contracts::NurbsEntity {
                base,
                degree: required(r, f.degree, "degree")?,
                ctrl: required(r, f.ctrl.take(), "ctrl")?,
                knots: required(r, f.knots.take(), "knots")?,
                weights: f.weights.take(),
                closed: f.closed.unwrap_or(false),
                periodic: f.periodic,
                fit: f.fit.take(),
                tangents: f.tangents.take(),
                fit_tolerance: f.fit_tolerance,
                zs: None,
                fit_zs: None,
            };
            // Its points' Zs (docs/adr/9407 decision 18): the control points' one each, the fit points' only with them.
            let ctrl = e.ctrl.len();
            e.zs = as_long_as(r, f.zs.take(), f.zs_at, ctrl, "zs", POINTS)?;
            e.fit_zs = match (&e.fit, f.fit_zs.take()) {
                (Some(fit), zs) => as_long_as(r, zs, f.fit_zs_at, fit.len(), "fitZs", POINTS)?,
                (None, Some(_)) => {
                    r.push(Seg::Name("fitZs"));
                    let e = r.fail_at(
                        Code::BadValue,
                        f.fit_zs_at,
                        "fitZs yalnız fit ile yazılır; eğrinin uydurma noktası (fit) yok",
                    );
                    r.pop();
                    return Err(e);
                }
                (None, None) => None,
            };
            if let Some(problem) = e.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Nurbs(e)
        }
        Kind::Wall => {
            let offset = f.offset.unwrap_or(0.0);
            let e = kentos_contracts::WallEntity {
                base,
                wall: Box::new(kentos_contracts::WallFields {
                    pts: required(r, f.pts.take(), "pts")?,
                    bulges: f.bulges.take(),
                    closed: f.closed.unwrap_or(false),
                    width: required(r, f.width, "width")?,
                    justify: required(r, f.wall_justify, "justify")?,
                    offset,
                    style: f.wall_style.take(),
                    components: std::mem::take(&mut f.wall_components),
                    caps: f.wall_caps.unwrap_or_default(),
                    fill: f.wall_fill.take(),
                    height: f.height,
                    arch: f.wall_arch.take().unwrap_or_default(),
                    joins: f.wall_joins.take().unwrap_or_default(),
                    cleanup: f.wall_cleanup.unwrap_or(true),
                    curtain: f.wall_curtain.take(),
                }),
            };
            if f.offset == Some(0.0) {
                return Err(r.fail(Code::BadValue, "duvarın ötelemesi 0 iken yazılmaz"));
            }
            if f.closed == Some(false) {
                return Err(r.fail(
                    Code::BadValue,
                    "closed false yazılmaz; alan yalnız true iken yazılır",
                ));
            }
            if let Some((_, problem)) = e.wall.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Wall(e)
        }
        Kind::Grid => {
            let grid = required(r, f.grid_line.take(), "grid")?;
            if let Some((_, problem)) = grid.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Grid(kentos_contracts::GridEntity {
                base,
                grid: Box::new(grid),
            })
        }
        Kind::Column => {
            let column = required(r, f.column.take(), "column")?;
            if let Some((_, problem)) = column.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Column(kentos_contracts::ColumnEntity {
                base,
                column: Box::new(column),
            })
        }
        Kind::Stair => {
            let stair = required(r, f.stair.take(), "stair")?;
            if let Some((_, problem)) = stair.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Stair(kentos_contracts::StairEntity {
                base,
                stair: Box::new(stair),
            })
        }
        Kind::Ramp => {
            let ramp = required(r, f.ramp.take(), "ramp")?;
            if let Some((_, problem)) = ramp.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Ramp(kentos_contracts::RampEntity {
                base,
                ramp: Box::new(ramp),
            })
        }
        Kind::Tag => {
            let tag = required(r, f.tag.take(), "tag")?;
            if let Some((_, problem)) = tag.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Tag(kentos_contracts::TagEntity { base, tag })
        }
        Kind::ViewMark => {
            let mark = required(r, f.viewmark.take(), "viewmark")?;
            if let Some((_, problem)) = mark.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::ViewMark(kentos_contracts::ViewMarkEntity {
                base,
                mark: Box::new(mark),
            })
        }
        Kind::Slab => {
            let slab = required(r, f.slab.take(), "slab")?;
            if let Some((_, problem)) = slab.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Slab(kentos_contracts::SlabEntity {
                base,
                slab: Box::new(slab),
            })
        }
        Kind::Beam => {
            let beam = required(r, f.beam.take(), "beam")?;
            if let Some((_, problem)) = beam.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Beam(kentos_contracts::BeamEntity {
                base,
                beam: Box::new(beam),
            })
        }
        Kind::Roof => {
            let roof = required(r, f.roof.take(), "roof")?;
            if let Some((_, problem)) = roof.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Roof(kentos_contracts::RoofEntity {
                base,
                roof: Box::new(roof),
            })
        }
        Kind::Mass => {
            let mass = required(r, f.mass.take(), "mass")?;
            if let Some((_, problem)) = mass.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Mass(kentos_contracts::MassEntity {
                base,
                mass: Box::new(mass),
            })
        }
        Kind::Railing => {
            let railing = required(r, f.railing.take(), "railing")?;
            if let Some((_, problem)) = railing.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Railing(kentos_contracts::RailingEntity {
                base,
                railing: Box::new(railing),
            })
        }
        Kind::Space => {
            let rest = required(r, f.space.take(), "space")?;
            let fields = rest.with(required(r, f.space_parts.take(), "parts")?);
            if let Some((_, problem)) = fields.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Space(kentos_contracts::SpaceEntity {
                base,
                space: Box::new(fields),
            })
        }
        Kind::Opening => {
            let rest = required(r, f.opening.take(), "opening")?;
            let fields = rest.with(
                required(r, f.opening_host.take(), "host")?,
                required(r, f.opening_at, "at")?,
                required(r, f.width, "width")?,
                required(r, f.opening_place.take(), "place")?,
            );
            if let Some((_, problem)) = fields.problem() {
                return Err(r.fail(Code::BadValue, &problem));
            }
            Entity::Opening(kentos_contracts::OpeningEntity {
                base,
                opening: Box::new(fields),
            })
        }
        Kind::Xline | Kind::Ray => {
            let line = ConstructionEntity {
                base,
                p: required(r, f.p, "p")?,
                dir: required(r, f.dir, "dir")?,
            };
            if kind == Kind::Xline {
                Entity::Xline(line)
            } else {
                Entity::Ray(line)
            }
        }
        Kind::Text => {
            // A linked text names its object and its scale together (docs/adr/0175 §4); from schema 257 its object
            // alone is a point's name (docs/adr/9314). A scale never comes without its object.
            if f.label_scale.is_some() && f.label_of.is_none()
                || f.label_of.is_some() && f.label_scale.is_none() && !f.name_links
            {
                return Err(r.fail_at(
                    Code::BadValue,
                    f.link_at,
                    "bağlı yazının nesnesi ve ölçeği birlikte verilir",
                ));
            }
            let text = required(r, f.text.take(), "text")?;
            // The runs inside the text, in order, apart and one per format (docs/adr/0182 §1).
            if let Some(words) = f.paragraph.runs_problem(&text) {
                return Err(r.fail_at(Code::BadValue, f.runs_at, &words));
            }
            // Its layout: in its height's range, columns only in a box; one spelling, no empty layout (docs/adr/0324 §1).
            if let Some(l) = &f.paragraph.layout {
                if l.is_plain() {
                    return Err(r.fail_at(
                        Code::BadValue,
                        f.layout_at,
                        "boş yazı düzeni yazılmaz; düzensiz yazıda alan yoktur",
                    ));
                }
                if let Some((_, words)) = l.problem(f.paragraph.box_width.is_some()) {
                    return Err(r.fail_at(Code::BadValue, f.layout_at, &words));
                }
            }
            // Its fields: in its letters, in order, their sources and formats right (docs/adr/0325 §1).
            if let Some(words) = kentos_contracts::text_fields_problem(&f.paragraph.fields, &text) {
                return Err(r.fail_at(Code::BadValue, f.fields_at, &words));
            }
            // Bold, italic and a slant need a typeface (docs/adr/0183 §2).
            if let Some((_, words)) = f.face.problem() {
                return Err(r.fail_at(Code::BadValue, f.face_at, &words));
            }
            // Its curve: a text of one line, not linked (docs/adr/0196 §1).
            if let Some(path) = &f.text_path
                && let Some(words) = kentos_contracts::text_path_problem(
                    path,
                    &text,
                    &f.paragraph,
                    f.label_of.is_some(),
                )
            {
                return Err(r.fail_at(Code::BadValue, f.path_at, &words));
            }
            Entity::Text(TextEntity {
                annotative: f.annotative.take(),
                base,
                p: required(r, f.p, "p")?,
                text,
                height: required(r, f.height, "height")?,
                rotation: required(r, f.rotation, "rotation")?,
                align: f.align,
                width_factor: f.width_factor,
                mask: f.mask.unwrap_or(false),
                label_of: f.label_of,
                label_scale: f.label_scale,
                paragraph: std::mem::take(&mut f.paragraph).into(),
                face: std::mem::take(&mut f.face).into(),
                path: f.text_path.take().map(Box::new),
                z: f.z,
            })
        }
        Kind::Dimension => {
            // What a style needs, and what only a slope has (docs/adr/0147).
            let style = f.style;
            let c = if matches!(
                style,
                Some(DimensionStyle::ArcLength | DimensionStyle::Jogged)
            ) {
                Some(required(r, f.c, "c")?)
            } else {
                f.c
            };
            let (za, zb) = if style == Some(DimensionStyle::Slope) {
                (
                    Some(required(r, f.za, "za")?),
                    Some(required(r, f.zb, "zb")?),
                )
            } else if style == Some(DimensionStyle::Elevation) {
                // A level's one elevation (docs/adr/0322).
                if f.zb.is_some() {
                    return Err(field_fail(
                        r,
                        "zb",
                        f.zb_at,
                        "kot ölçüsünün yalnız bir kotu (za) olur",
                    ));
                }
                (Some(required(r, f.za, "za")?), None)
            } else if f.za.is_some() || f.zb.is_some() {
                let (key, at) = if f.za.is_some() {
                    ("za", f.za_at)
                } else {
                    ("zb", f.zb_at)
                };
                return Err(field_fail(
                    r,
                    key,
                    at,
                    "kot (za, zb) yalnız eğim ve kot ölçüsünde yazılır",
                ));
            } else {
                (None, None)
            };
            if style == Some(DimensionStyle::Ordinate)
                && let Some(a) = f.angle
                && a != 0.0
                && a != 90.0
            {
                return Err(field_fail(
                    r,
                    "angle",
                    f.angle_at,
                    &format!("koordinat ölçüsünün ekseni {a}; 0 (Y) ya da 90 (X) olmalı"),
                ));
            }
            // A level is a Kot's only (docs/adr/0721 §2).
            if let Some((_, at)) = &f.dimension_level
                && style != Some(DimensionStyle::Elevation)
            {
                return Err(r.fail_at(Code::BadValue, *at, "katı yalnız kot ölçüsü anar"));
            }
            Entity::Dimension(Box::new(DimensionEntity {
                annotative: f.annotative.take(),
                text_shift: f.text_shift.take(),
                breaks: std::mem::take(&mut f.breaks),
                base,
                a: required(r, f.a, "a")?,
                b: required(r, f.b, "b")?,
                offset: required(r, f.offset, "offset")?,
                height: required(r, f.height, "height")?,
                text: f.text.take(),
                style,
                angle: f.angle,
                c,
                mask: f.mask.unwrap_or(false),
                za,
                zb,
                refs: f.refs.take().map(Box::new),
                look: std::mem::take(&mut f.look),
                level: f.dimension_level.take().map(|(l, _)| Box::new(l)),
            }))
        }
        Kind::Hatch => Entity::Hatch(HatchEntity {
            base,
            ring: required(r, f.ring.take(), "ring")?,
            holes: f.loops.take(),
            pattern: Box::new(required(r, f.pattern.take(), "pattern")?),
            assoc: f.assoc.take().map(Box::new),
            boundary: f.hatch_boundary.take(),
            annotative: f.annotative.take(),
            z: f.z,
        }),
        Kind::Insert => {
            let scale = required(r, f.scale, "scale")?;
            // One way to write a block: the y factor only when it is not the x one.
            if let Some((y, at)) = f.y_scale
                && y == scale
            {
                return Err(r.fail_at(Code::BadValue, at, "y ölçeği x ölçeğine eşitse yazılmaz"));
            }
            Entity::Insert(InsertEntity {
                clipping: f.clipping.take(),
                arch: f.wall_arch.take().unwrap_or_default().into(),
                parameters: f.parameters.take().unwrap_or_default(),
                attribute_places: f.attribute_places.take().unwrap_or_default(),
                base,
                block: required(r, f.block, "block")?,
                p: required(r, f.p, "p")?,
                scale,
                y_scale: f.y_scale.map(|(y, _)| y),
                rotation: required(r, f.rotation, "rotation")?,
                mirror: f.mirror.unwrap_or(false),
                annotative: f.annotative.take(),
                z: f.z,
            })
        }
        Kind::Leader => {
            let leader = LeaderEntity {
                tip: f.leader_tip.take().map(Box::new),
                leader_style: f.leader_style.take(),
                blocks: std::mem::take(&mut f.leader_blocks),
                arms: std::mem::take(&mut f.leader_arms),
                annotative: f.annotative.take(),
                base,
                pts: required(r, f.pts.take(), "pts")?,
                text: f.text.take(),
                height: required(r, f.height, "height")?,
                rotation: required(r, f.rotation, "rotation")?,
                arrow: f.arrow,
                arrow_size: f.arrow_size,
                mask: f.mask.unwrap_or(false),
                z: f.z,
            };
            if let Some((_, words)) = kentos_contracts::leader_problem(&leader) {
                return Err(r.fail_at(Code::BadValue, f.leader_at, &words));
            }
            Entity::Leader(leader)
        }
        Kind::Table => {
            // Bold, italic and a slant need a typeface (docs/adr/0183 §2).
            if let Some((_, words)) = f.face.problem() {
                return Err(r.fail_at(Code::BadValue, f.face_at, &words));
            }
            let mut source = f.source.take();
            if let Some(link) = f.table_link.take() {
                match &mut source {
                    Some(TableSource::File {
                        path,
                        digest,
                        copy,
                        overrides,
                        key_column,
                        ..
                    }) => {
                        *path = link.path;
                        *digest = link.digest;
                        *copy = link.copy;
                        *overrides = link.overrides;
                        *key_column = link.key_column;
                    }
                    _ => {
                        return Err(r.fail_at(
                            Code::BadValue,
                            f.table_at.source,
                            "bağ yalnız dosyadan gelen tablonun kaynağıyla yazılır",
                        ));
                    }
                }
            }
            let table = TableEntity {
                styles: std::mem::take(&mut f.table_styles),
                formulas: std::mem::take(&mut f.table_formulas),
                fields: std::mem::take(&mut f.table_fields),
                base,
                p: required(r, f.p, "p")?,
                rotation: required(r, f.rotation, "rotation")?,
                height: required(r, f.height, "height")?,
                rows: required(r, f.rows.take(), "rows")?,
                columns: required(r, f.columns.take(), "columns")?,
                cells: required(r, f.cells.take(), "cells")?,
                merges: f.merges.take().unwrap_or_default(),
                aligns: f.aligns.take(),
                header: f.header.unwrap_or(false),
                grid: f.grid,
                frame: f.frame,
                face: std::mem::take(&mut f.face),
                source,
                breaks: f.table_breaks.take(),
                table_style: f.table_style.take(),
                z: f.z,
            };
            // Its rows, columns, cells and ranges hold together (docs/adr/0184 §1).
            if let Some((field, words)) = table.problem() {
                return Err(field_fail(r, field, f.table_at.of(field), &words));
            }
            Entity::Table(Box::new(table))
        }
        Kind::Image => {
            let image = ImageFields {
                p: required(r, f.p, "p")?,
                width: required(r, f.width, "width")?,
                height: required(r, f.height, "height")?,
                rotation: required(r, f.rotation, "rotation")?,
                mirror: f.mirror.unwrap_or(false),
                asset: f.asset.take(),
                file: f.file.take(),
                clip: f.clip.take(),
                opacity: f.opacity,
                z: f.z,
            };
            // Its size, its one source, its clip and opacity hold together (docs/adr/0192 §1).
            if let Some(words) = image.problem() {
                return Err(r.fail(Code::BadValue, &words));
            }
            Entity::Image(ImageEntity { base, image })
        }
        Kind::Record => Entity::Record(RecordEntity { base }),
    })
}

/// A table's merged range (§6.6): its `row`, `col`, `rows` and `cols`.
pub(super) fn cell_range(r: &mut Reader<'_>) -> Result<CellRange, KcadError> {
    let (mut row, mut col, mut rows, mut cols) = (None, None, None, None);
    let limit = u64::from(u32::MAX);
    map(r, |r, key| {
        let n = Some(r.uint(limit)? as u32);
        match key {
            "row" => row = n,
            "col" => col = n,
            "rows" => rows = n,
            "cols" => cols = n,
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    Ok(CellRange {
        row: required(r, row, "row")?,
        col: required(r, col, "col")?,
        rows: required(r, rows, "rows")?,
        cols: required(r, cols, "cols")?,
    })
}

/// Where a table's rows came from (§6.6): its `kind` and the objects' ids,
/// or a file's `name` and `sheet`.
pub(super) fn table_source(r: &mut Reader<'_>) -> Result<TableSource, KcadError> {
    let at = r.position();
    let (mut kind, mut objects, mut name, mut sheet) = (None, None, None, None);
    map(r, |r, key| {
        match key {
            "kind" => {
                kind = Some(named(
                    r,
                    &[
                        ("coordinates", 0u8),
                        ("areas", 1),
                        ("attributes", 2),
                        ("file", 3),
                    ],
                )?)
            }
            "objects" => objects = Some(list(r, |r, _| Ok(EntityId(id16(r)?)))?),
            "name" => name = Some(text(r)?),
            "sheet" => sheet = Some(text(r)?),
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    let kind = required(r, kind, "kind")?;
    if kind == 3 {
        if objects.is_some() {
            return Err(r.fail_at(
                Code::BadValue,
                at,
                "dosyadan gelen tablonun kaynağında nesne yazılmaz",
            ));
        }
        return Ok(TableSource::File {
            path: None,
            overrides: Default::default(),
            key_column: None,
            digest: None,
            copy: None,
            name: required(r, name, "name")?,
            sheet,
        });
    }
    if name.is_some() || sheet.is_some() {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            "nesnelerden gelen tablonun kaynağında dosya adı yazılmaz",
        ));
    }
    let objects = required(r, objects, "objects")?;
    Ok(match kind {
        0 => TableSource::Coordinates { objects },
        1 => TableSource::Areas { objects },
        _ => TableSource::Attributes { objects },
    })
}
