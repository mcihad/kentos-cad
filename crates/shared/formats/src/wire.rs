//! The objects' JSON as the writers take it (DXF, GeoJSON, KML, GPX): the contract's objects and block
//! definitions, read by one hand-written serde visitor per object instead of the contract's derived code. The
//! derive reads a tagged enum of flattened structs by buffering every object; this reads the same JSON field by
//! field, straight into the objects (no tree in between, so a large export is not held twice). The points' Zs are
//! the contract's (docs/adr/9407 §5): each list of points one, the old fields beside the places read, by the
//! contract's own rules (`kentos_contracts::coord`). Its own module, not the DXF writer's, so the other writers build
//! without the DXF codec (docs/adr/8054 §11); the DXF writer's tests (`dxf::writer::input`) check it against the
//! contract's own deserializer.

use std::collections::BTreeMap;
use std::fmt;

use kentos_contracts::coord::{Coord, ends_with_old, path_in, points_in};
use kentos_contracts::{
    ArcEntity, AreaPart, AttributeDefinition, BlockDefinition, BlockId, CellRange, CircleEntity,
    ConstructionEntity, DimensionArrow, DimensionEntity, DimensionLook, DimensionStyle,
    DimensionTextPlace, DrawingFont, DrawingUnit, EllipseEntity, Entity, EntityBase, HatchAssoc,
    HatchEntity, HatchPattern, InsertEntity, LeaderArrow, LeaderEntity, LineEntity, NurbsEntity,
    Paragraph, PathEntity, PointEntity, PointPart, RingGeometry, SplineEntity, TableAlign,
    TableEntity, TableGrid, TableSource, TextAlign, TextEntity, TextFace, TextRun, Vec2,
};
use serde::de::value::{MapAccessDeserializer, SeqAccessDeserializer};
use serde::de::{self, Deserialize, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

/// One object of the list.
struct Wire(Entity);

/// A polygon's hole (a ring with bulges) or a hatch's island (points): `holes` holds either.
enum Hole {
    Ring(RingGeometry),
    Points(Vec<Vec2>),
}

impl<'de> Deserialize<'de> for Hole {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Hole, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Hole;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a ring or a list of points")
            }
            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Hole, A::Error> {
                RingGeometry::deserialize(MapAccessDeserializer::new(map)).map(Hole::Ring)
            }
            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Hole, A::Error> {
                Vec::<Vec2>::deserialize(SeqAccessDeserializer::new(seq)).map(Hole::Points)
            }
        }
        d.deserialize_any(V)
    }
}

/// A part of a multi-part object, every field either kind of part may have:
/// an area's or a polyline's (`pts` …), a multi-point object's (`p`, the old
/// `z`; docs/adr/0174). The object's kind says which it is.
#[derive(serde::Deserialize)]
struct Part {
    pts: Option<Vec<Coord>>,
    bulges: Option<Vec<f64>>,
    holes: Option<Vec<RingGeometry>>,
    zs: Option<Vec<Option<f64>>>,
    p: Option<Coord>,
    z: Option<f64>,
}

/// Every field an object of any kind may have.
#[derive(Default)]
struct Fields {
    kind: Option<String>,
    id: Option<u32>,
    layer_id: Option<String>,
    color: Option<String>,
    attrs: Option<BTreeMap<String, String>>,
    label: Option<String>,
    symbol: Option<String>,
    line_weight: Option<f64>,
    look: kentos_contracts::look::ObjectLook,
    widths: Option<Vec<[f64; 2]>>,
    ms: Option<Vec<Option<f64>>>,
    /// Points with their Zs as the contract writes them; a kind without Zs takes their places.
    p: Option<Coord>,
    z: Option<f64>,
    a: Option<Coord>,
    b: Option<Coord>,
    za: Option<f64>,
    zb: Option<f64>,
    c: Option<Vec2>,
    pts: Option<Vec<Coord>>,
    zs: Option<Vec<Option<f64>>>,
    bulges: Option<Vec<f64>>,
    holes: Option<Vec<Hole>>,
    parts: Option<Vec<Part>>,
    r: Option<f64>,
    a0: Option<f64>,
    a1: Option<f64>,
    major: Option<Vec2>,
    ratio: Option<f64>,
    t0: Option<f64>,
    t1: Option<f64>,
    dir: Option<Vec2>,
    closed: Option<bool>,
    text: Option<String>,
    height: Option<f64>,
    rotation: Option<f64>,
    align: Option<TextAlign>,
    width_factor: Option<f64>,
    mask: Option<bool>,
    box_width: Option<f64>,
    line_spacing: Option<f64>,
    runs: Option<Vec<TextRun>>,
    /// A multi-line text's indents, tabs and columns (docs/adr/0324).
    layout: Option<Box<kentos_contracts::ParagraphLayout>>,
    /// A text's fields (docs/adr/0325).
    fields: Option<Vec<kentos_contracts::TextField>>,
    /// A text's curve (docs/adr/0196).
    path: Option<kentos_contracts::TextPath>,
    /// A leader's or a dimension's arrowhead by its name (the kind says which).
    arrow: Option<String>,
    /// A text's face and a dimension's look (docs/adr/0183).
    text_style: Option<String>,
    dim_style: Option<String>,
    font: Option<DrawingFont>,
    bold: Option<bool>,
    italic: Option<bool>,
    oblique: Option<f64>,
    arrow_size: Option<f64>,
    ext_offset: Option<f64>,
    ext_beyond: Option<f64>,
    text_gap: Option<f64>,
    text_place: Option<DimensionTextPlace>,
    decimals: Option<u32>,
    unit: Option<DrawingUnit>,
    prefix: Option<String>,
    suffix: Option<String>,
    /// A dimension's lines (docs/adr/0205 §6).
    dim_line_color: Option<String>,
    dim_line_weight: Option<f64>,
    dim_line_type: Option<kentos_contracts::LineType>,
    ext_color: Option<String>,
    ext_weight: Option<f64>,
    ext_line_type: Option<kentos_contracts::LineType>,
    text_color: Option<String>,
    offset: Option<f64>,
    style: Option<DimensionStyle>,
    angle: Option<f64>,
    ring: Option<Vec<Vec2>>,
    pattern: Option<HatchPattern>,
    assoc: Option<HatchAssoc>,
    /// A hatch's exact boundary (docs/adr/0328 §1).
    boundary: Option<Vec<kentos_contracts::HatchLoop>>,
    block: Option<BlockId>,
    scale: Option<f64>,
    y_scale: Option<f64>,
    mirror: Option<bool>,
    /// A table's own fields (docs/adr/0184).
    rows: Option<Vec<f64>>,
    columns: Option<Vec<f64>>,
    cells: Option<Vec<Vec<String>>>,
    merges: Option<Vec<CellRange>>,
    aligns: Option<Vec<TableAlign>>,
    header: Option<bool>,
    grid: Option<TableGrid>,
    frame: Option<f64>,
    source: Option<TableSource>,
    /// A table's parts (docs/adr/1030 §7).
    breaks: Option<kentos_contracts::TableBreaks>,
    /// The table style a table follows (docs/adr/1128 §3).
    table_style: Option<String>,
    /// A NURBS curve's own fields (docs/adr/0259).
    degree: Option<u32>,
    /// Its control points and fit points with their Zs (docs/adr/9407 decision 18), and the old field of the fit
    /// points' Zs beside them.
    ctrl: Option<Vec<Coord>>,
    knots: Option<Vec<f64>>,
    weights: Option<Vec<f64>>,
    periodic: Option<bool>,
    fit: Option<Vec<Coord>>,
    fit_zs: Option<Vec<Option<f64>>>,
    tangents: Option<[Option<Vec2>; 2]>,
    fit_tolerance: Option<f64>,
}

fn need<T, E: de::Error>(v: Option<T>, name: &'static str) -> Result<T, E> {
    v.ok_or_else(|| E::missing_field(name))
}

/// A point's place, for a kind whose points have no Z.
fn place(p: Option<Coord>) -> Option<Vec2> {
    p.map(|c| c.place())
}

fn places(pts: Option<Vec<Coord>>) -> Option<Vec<Vec2>> {
    pts.map(|ps| ps.iter().map(Coord::place).collect())
}

impl Fields {
    fn entity<E: de::Error>(self) -> Result<Entity, E> {
        let kind = need(self.kind, "kind")?;
        let base = EntityBase {
            look: self.look,
            id: need(self.id, "id")?,
            layer_id: need(self.layer_id, "layerId")?,
            color: self.color,
            attrs: need(self.attrs, "attrs")?,
            label: self.label,
            symbol: self.symbol,
            line_weight: self.line_weight,
            label_pins: Vec::new(),
            attachments: Vec::new(),
        };
        let rings = |holes: Option<Vec<Hole>>| -> Result<Option<Vec<RingGeometry>>, E> {
            holes
                .map(|h| {
                    h.into_iter()
                        .map(|x| match x {
                            Hole::Ring(r) => Ok(r),
                            Hole::Points(_) => {
                                Err(E::custom("a polygon's hole is a ring (pts, bulges)"))
                            }
                        })
                        .collect()
                })
                .transpose()
        };
        let islands = |holes: Option<Vec<Hole>>| -> Result<Option<Vec<Vec<Vec2>>>, E> {
            holes
                .map(|h| {
                    h.into_iter()
                        .map(|x| match x {
                            Hole::Points(p) => Ok(p),
                            Hole::Ring(_) => Err(E::custom("a hatch's island is a list of points")),
                        })
                        .collect()
                })
                .transpose()
        };
        // A path's parts (an area's, a polyline's) or a point's, as its kind takes them.
        let (zs, parts) = (self.zs, self.parts);
        let path_parts = |parts: Option<Vec<Part>>| -> Result<Option<Vec<AreaPart>>, E> {
            parts
                .map(|ps| {
                    ps.into_iter()
                        .map(|q| {
                            let (pts, zs) =
                                path_in(&need(q.pts, "pts")?, q.zs).map_err(E::custom)?;
                            Ok(AreaPart {
                                ms: None,
                                pts,
                                bulges: q.bulges,
                                holes: q.holes,
                                zs,
                            })
                        })
                        .collect()
                })
                .transpose()
        };
        // A point's place and a multi-point's other points, one list.
        let point = |base: EntityBase,
                     p: Option<Coord>,
                     z: Option<f64>,
                     parts: Option<Vec<Part>>|
         -> Result<PointEntity, E> {
            let p = need(p, "p")?;
            let others = parts
                .map(|ps| {
                    ps.into_iter()
                        .map(|q| Ok((need(q.p, "p")?, q.z)))
                        .collect::<Result<Vec<_>, E>>()
                })
                .transpose()?;
            let mut coords = vec![p];
            let mut old = vec![z];
            for (c, z) in others.iter().flatten() {
                coords.push(*c);
                old.push(*z);
            }
            let zs = points_in(&coords, &old).map_err(E::custom)?;
            Ok(PointEntity {
                base,
                p: p.place(),
                z: zs[0],
                parts: others.map(|o| {
                    o.iter()
                        .zip(&zs[1..])
                        .map(|((c, _), z)| PointPart {
                            p: c.place(),
                            z: *z,
                        })
                        .collect()
                }),
            })
        };
        let path = |base: EntityBase,
                    pts: Option<Vec<Coord>>,
                    bulges,
                    holes,
                    parts,
                    zs|
         -> Result<PathEntity, E> {
            let (pts, zs) = path_in(&need(pts, "pts")?, zs).map_err(E::custom)?;
            Ok(PathEntity {
                space_separator: None,
                ms: self.ms.clone(),
                base,
                pts,
                bulges,
                holes: rings(holes)?,
                zs,
                parts,
                closed: self.closed.unwrap_or(false),
                widths: self.widths.clone(),
            })
        };
        // Two points, one list: a line's ends, a dimension's points.
        let ends = |a: Option<Coord>,
                    b: Option<Coord>|
         -> Result<(Vec2, Vec2, Option<f64>, Option<f64>), E> {
            let (a, b) = (need(a, "a")?, need(b, "b")?);
            let (za, zb) = ends_with_old(&a, &b, self.za, self.zb).map_err(E::custom)?;
            Ok((a.place(), b.place(), za, zb))
        };
        let construction = |base: EntityBase,
                            p: Option<Vec2>,
                            dir: Option<Vec2>|
         -> Result<ConstructionEntity, E> {
            Ok(ConstructionEntity {
                base,
                p: need(p, "p")?,
                dir: need(dir, "dir")?,
            })
        };
        Ok(match kind.as_str() {
            "point" => Entity::Point(point(base, self.p, self.z, parts)?),
            "line" => {
                let (a, b, za, zb) = ends(self.a, self.b)?;
                Entity::Line(LineEntity {
                    ma: None,
                    mb: None,
                    base,
                    a,
                    b,
                    za,
                    zb,
                })
            }
            "polyline" => Entity::Polyline(path(
                base,
                self.pts,
                self.bulges,
                self.holes,
                path_parts(parts)?,
                zs,
            )?),
            "polygon" => Entity::Polygon(path(
                base,
                self.pts,
                self.bulges,
                self.holes,
                path_parts(parts)?,
                zs,
            )?),
            // A kind in a plane: its plane's Z (docs/adr/9407 decision 18), as every one below.
            "circle" => Entity::Circle(CircleEntity {
                base,
                c: need(self.c, "c")?,
                r: need(self.r, "r")?,
                z: self.z,
            }),
            "arc" => Entity::Arc(ArcEntity {
                base,
                c: need(self.c, "c")?,
                r: need(self.r, "r")?,
                a0: need(self.a0, "a0")?,
                a1: need(self.a1, "a1")?,
                z: self.z,
            }),
            "ellipse" => Entity::Ellipse(EllipseEntity {
                base,
                c: need(self.c, "c")?,
                major: need(self.major, "major")?,
                ratio: need(self.ratio, "ratio")?,
                t0: need(self.t0, "t0")?,
                t1: need(self.t1, "t1")?,
                z: self.z,
            }),
            // A spline's points and a NURBS curve's control and fit points, each list with its Zs as a path's.
            "spline" => {
                let (pts, zs) = path_in(&need(self.pts, "pts")?, zs).map_err(E::custom)?;
                Entity::Spline(SplineEntity {
                    base,
                    pts,
                    closed: need(self.closed, "closed")?,
                    zs,
                })
            }
            "nurbs" => {
                let (ctrl, zs) = path_in(&need(self.ctrl, "ctrl")?, zs).map_err(E::custom)?;
                let (fit, fit_zs) = match (self.fit, self.fit_zs) {
                    (Some(fit), old) => {
                        let (fit, zs) = path_in(&fit, old).map_err(E::custom)?;
                        (Some(fit), zs)
                    }
                    (None, Some(_)) => return Err(E::custom(kentos_contracts::FIT_ZS_ALONE)),
                    (None, None) => (None, None),
                };
                Entity::Nurbs(NurbsEntity {
                    base,
                    degree: need(self.degree, "degree")?,
                    ctrl,
                    knots: need(self.knots, "knots")?,
                    weights: self.weights,
                    closed: self.closed.unwrap_or(false),
                    periodic: self.periodic.unwrap_or(false),
                    fit,
                    tangents: self.tangents,
                    fit_tolerance: self.fit_tolerance,
                    zs,
                    fit_zs,
                })
            }
            "xline" => Entity::Xline(construction(base, place(self.p), self.dir)?),
            "ray" => Entity::Ray(construction(base, place(self.p), self.dir)?),
            "text" => Entity::Text(TextEntity {
                annotative: None,
                base,
                p: need(place(self.p), "p")?,
                text: need(self.text, "text")?,
                height: need(self.height, "height")?,
                rotation: need(self.rotation, "rotation")?,
                align: self.align,
                width_factor: self.width_factor,
                mask: self.mask.unwrap_or(false),
                // The written file keeps no link: a DXF text is a text (docs/adr/0175 §4).
                label_of: None,
                label_scale: None,
                paragraph: Paragraph {
                    fields: self.fields.unwrap_or_default(),
                    layout: self.layout,
                    box_width: self.box_width,
                    line_spacing: self.line_spacing,
                    runs: self.runs.unwrap_or_default(),
                }
                .into(),
                face: TextFace {
                    overrides: Vec::new(),
                    text_style: self.text_style,
                    font: self.font,
                    bold: self.bold.unwrap_or(false),
                    italic: self.italic.unwrap_or(false),
                    oblique: self.oblique,
                }
                .into(),
                path: self.path.map(Box::new),
                z: self.z,
            }),
            "dimension" => {
                let (a, b, za, zb) = ends(self.a, self.b)?;
                Entity::Dimension(Box::new(DimensionEntity {
                    annotative: None,
                    text_shift: None,
                    breaks: Vec::new(),
                    base,
                    a,
                    b,
                    offset: need(self.offset, "offset")?,
                    height: need(self.height, "height")?,
                    text: self.text,
                    style: self.style,
                    angle: self.angle,
                    c: self.c,
                    mask: self.mask.unwrap_or(false),
                    za,
                    zb,
                    refs: None,
                    look: DimensionLook {
                        overrides: Vec::new(),
                        options: None,
                        dim_style: self.dim_style,
                        arrow: match self.arrow.as_deref() {
                            Some(name) => {
                                Some(DimensionArrow::from_name(name).ok_or_else(|| {
                                    E::unknown_variant(name, &["closed", "open", "dot", "none"])
                                })?)
                            }
                            None => None,
                        },
                        arrow_size: self.arrow_size,
                        ext_offset: self.ext_offset,
                        ext_beyond: self.ext_beyond,
                        text_gap: self.text_gap,
                        text_place: self.text_place,
                        decimals: self.decimals,
                        unit: self.unit,
                        prefix: self.prefix,
                        suffix: self.suffix,
                        font: self.font,
                        dim_line_color: self.dim_line_color,
                        dim_line_weight: self.dim_line_weight,
                        dim_line_type: self.dim_line_type,
                        ext_color: self.ext_color,
                        ext_weight: self.ext_weight,
                        ext_line_type: self.ext_line_type,
                        text_color: self.text_color,
                    },
                    level: None,
                }))
            }
            "hatch" => Entity::Hatch(HatchEntity {
                base,
                ring: need(self.ring, "ring")?,
                holes: islands(self.holes)?,
                pattern: Box::new(need(self.pattern, "pattern")?),
                // Written without it (docs/adr/0186 §6), and said.
                assoc: self.assoc.map(Box::new),
                boundary: self.boundary,
                annotative: None,
                z: self.z,
            }),
            "insert" => Entity::Insert(InsertEntity {
                arch: Default::default(),
                clipping: None,
                parameters: Default::default(),
                attribute_places: Default::default(),
                base,
                block: need(self.block, "block")?,
                p: need(place(self.p), "p")?,
                scale: need(self.scale, "scale")?,
                y_scale: self.y_scale,
                rotation: need(self.rotation, "rotation")?,
                mirror: self.mirror.unwrap_or(false),
                annotative: None,
                z: self.z,
            }),
            "leader" => Entity::Leader(LeaderEntity {
                tip: None,
                leader_style: None,
                blocks: Vec::new(),
                arms: Vec::new(),
                annotative: None,
                base,
                pts: need(places(self.pts), "pts")?,
                text: self.text,
                height: need(self.height, "height")?,
                rotation: need(self.rotation, "rotation")?,
                arrow: match self.arrow.as_deref() {
                    Some(name) => Some(
                        LeaderArrow::ALL
                            .into_iter()
                            .find(|a| a.name() == name)
                            .ok_or_else(|| E::unknown_variant(name, &["open", "dot", "none"]))?,
                    ),
                    None => None,
                },
                arrow_size: self.arrow_size,
                mask: self.mask.unwrap_or(false),
                z: self.z,
            }),
            "table" => Entity::Table(Box::new(TableEntity {
                styles: Vec::new(),
                formulas: Vec::new(),
                fields: Vec::new(),
                base,
                p: need(place(self.p), "p")?,
                rotation: need(self.rotation, "rotation")?,
                height: need(self.height, "height")?,
                rows: need(self.rows, "rows")?,
                columns: need(self.columns, "columns")?,
                cells: need(self.cells, "cells")?,
                merges: self.merges.unwrap_or_default(),
                aligns: self.aligns,
                header: self.header.unwrap_or(false),
                grid: self.grid,
                frame: self.frame,
                face: TextFace {
                    overrides: Vec::new(),
                    text_style: self.text_style,
                    font: self.font,
                    bold: self.bold.unwrap_or(false),
                    italic: self.italic.unwrap_or(false),
                    oblique: self.oblique,
                },
                source: self.source,
                breaks: self.breaks,
                table_style: self.table_style,
                z: self.z,
            })),
            other => {
                return Err(E::unknown_variant(
                    other,
                    &[
                        "point",
                        "line",
                        "polyline",
                        "polygon",
                        "circle",
                        "arc",
                        "ellipse",
                        "spline",
                        "nurbs",
                        "xline",
                        "ray",
                        "text",
                        "dimension",
                        "hatch",
                        "insert",
                        "leader",
                        "table",
                    ],
                ));
            }
        })
    }
}

impl<'de> Deserialize<'de> for Wire {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Wire, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Wire;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a drawing object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Wire, A::Error> {
                let mut f = Fields::default();
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "kind" => f.kind = Some(map.next_value()?),
                        "id" => f.id = Some(map.next_value()?),
                        "layerId" => f.layer_id = Some(map.next_value()?),
                        "color" => f.color = map.next_value()?,
                        "attrs" => f.attrs = Some(map.next_value()?),
                        "label" => f.label = map.next_value()?,
                        "symbol" => f.symbol = map.next_value()?,
                        "lineWeight" => f.line_weight = map.next_value()?,
                        "lineType" => f.look.line_type = map.next_value()?,
                        "linePattern" => f.look.line_pattern = map.next_value()?,
                        "lineTypeScale" => f.look.line_type_scale = map.next_value()?,
                        "transparency" => f.look.transparency = map.next_value()?,
                        "order" => f.look.order = map.next_value()?,
                        "byLayer" => f.look.by_layer = map.next_value()?,
                        "wipeout" => f.look.wipeout = map.next_value()?,
                        "widths" => f.widths = map.next_value()?,
                        "ms" => f.ms = map.next_value()?,
                        "p" => f.p = Some(map.next_value()?),
                        "z" => f.z = map.next_value()?,
                        "a" => f.a = Some(map.next_value()?),
                        "b" => f.b = Some(map.next_value()?),
                        "za" => f.za = map.next_value()?,
                        "zb" => f.zb = map.next_value()?,
                        "c" => f.c = map.next_value()?,
                        "pts" => f.pts = Some(map.next_value()?),
                        "zs" => f.zs = map.next_value()?,
                        "bulges" => f.bulges = map.next_value()?,
                        "holes" => f.holes = map.next_value()?,
                        "parts" => f.parts = map.next_value()?,
                        "r" => f.r = Some(map.next_value()?),
                        "a0" => f.a0 = Some(map.next_value()?),
                        "a1" => f.a1 = Some(map.next_value()?),
                        "major" => f.major = Some(map.next_value()?),
                        "ratio" => f.ratio = Some(map.next_value()?),
                        "t0" => f.t0 = Some(map.next_value()?),
                        "t1" => f.t1 = Some(map.next_value()?),
                        "dir" => f.dir = Some(map.next_value()?),
                        "closed" => f.closed = Some(map.next_value()?),
                        "text" => f.text = map.next_value()?,
                        "height" => f.height = Some(map.next_value()?),
                        "rotation" => f.rotation = Some(map.next_value()?),
                        "align" => f.align = map.next_value()?,
                        "widthFactor" => f.width_factor = map.next_value()?,
                        "mask" => f.mask = map.next_value()?,
                        "boxWidth" => f.box_width = map.next_value()?,
                        "lineSpacing" => f.line_spacing = map.next_value()?,
                        "runs" => f.runs = map.next_value()?,
                        "layout" => f.layout = map.next_value()?,
                        "fields" => f.fields = map.next_value()?,
                        "path" => f.path = map.next_value()?,
                        "arrow" => f.arrow = map.next_value()?,
                        "textStyle" => f.text_style = map.next_value()?,
                        "dimStyle" => f.dim_style = map.next_value()?,
                        "font" => f.font = map.next_value()?,
                        "bold" => f.bold = map.next_value()?,
                        "italic" => f.italic = map.next_value()?,
                        "oblique" => f.oblique = map.next_value()?,
                        "arrowSize" => f.arrow_size = map.next_value()?,
                        "extOffset" => f.ext_offset = map.next_value()?,
                        "extBeyond" => f.ext_beyond = map.next_value()?,
                        "textGap" => f.text_gap = map.next_value()?,
                        "textPlace" => f.text_place = map.next_value()?,
                        "decimals" => f.decimals = map.next_value()?,
                        "unit" => f.unit = map.next_value()?,
                        "prefix" => f.prefix = map.next_value()?,
                        "suffix" => f.suffix = map.next_value()?,
                        "dimLineColor" => f.dim_line_color = map.next_value()?,
                        "dimLineWeight" => f.dim_line_weight = map.next_value()?,
                        "dimLineType" => f.dim_line_type = map.next_value()?,
                        "extColor" => f.ext_color = map.next_value()?,
                        "extWeight" => f.ext_weight = map.next_value()?,
                        "extLineType" => f.ext_line_type = map.next_value()?,
                        "textColor" => f.text_color = map.next_value()?,
                        "offset" => f.offset = Some(map.next_value()?),
                        "style" => f.style = map.next_value()?,
                        "angle" => f.angle = map.next_value()?,
                        "ring" => f.ring = Some(map.next_value()?),
                        "pattern" => f.pattern = Some(map.next_value()?),
                        "assoc" => f.assoc = map.next_value()?,
                        "boundary" => f.boundary = map.next_value()?,
                        "block" => f.block = Some(map.next_value()?),
                        "scale" => f.scale = Some(map.next_value()?),
                        "yScale" => f.y_scale = map.next_value()?,
                        "mirror" => f.mirror = map.next_value()?,
                        "rows" => f.rows = Some(map.next_value()?),
                        "columns" => f.columns = Some(map.next_value()?),
                        "cells" => f.cells = Some(map.next_value()?),
                        "merges" => f.merges = map.next_value()?,
                        "aligns" => f.aligns = map.next_value()?,
                        "header" => f.header = map.next_value()?,
                        "grid" => f.grid = map.next_value()?,
                        "frame" => f.frame = map.next_value()?,
                        "source" => f.source = map.next_value()?,
                        "breaks" => f.breaks = map.next_value()?,
                        "tableStyle" => f.table_style = map.next_value()?,
                        "degree" => f.degree = Some(map.next_value()?),
                        "ctrl" => f.ctrl = Some(map.next_value()?),
                        "knots" => f.knots = Some(map.next_value()?),
                        "weights" => f.weights = map.next_value()?,
                        "periodic" => f.periodic = map.next_value()?,
                        "fit" => f.fit = map.next_value()?,
                        "fitZs" => f.fit_zs = map.next_value()?,
                        "tangents" => f.tangents = map.next_value()?,
                        "fitTolerance" => f.fit_tolerance = map.next_value()?,
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                f.entity().map(Wire)
            }
        }
        d.deserialize_map(V)
    }
}

/// The objects of a writer's input, each read by `Wire`.
pub(crate) struct Objects(pub(crate) Vec<Entity>);

impl<'de> Deserialize<'de> for Objects {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Objects, D::Error> {
        let wires = Vec::<Wire>::deserialize(d)?;
        Ok(Objects(wires.into_iter().map(|w| w.0).collect()))
    }
}

/// A block definition, its objects read by `Wire` (docs/adr/0144 §5).
#[derive(serde::Deserialize)]
struct Definition {
    #[serde(default)]
    xref: Option<kentos_contracts::XrefSource>,
    #[serde(default)]
    dynamic: Option<kentos_contracts::DynamicBlock>,
    #[serde(default)]
    card: Option<kentos_contracts::BlockCard>,
    #[serde(default)]
    units: Option<kentos_contracts::BlockUnits>,
    id: BlockId,
    name: String,
    base: Vec2,
    entities: Objects,
    #[serde(default)]
    attributes: Vec<AttributeDefinition>,
    #[serde(default)]
    description: Option<String>,
}

/// The block definitions of a writer's input, their objects read by `Wire`.
#[derive(Default)]
pub(crate) struct Definitions(pub(crate) Vec<BlockDefinition>);

impl<'de> Deserialize<'de> for Definitions {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Definitions, D::Error> {
        let list = Vec::<Definition>::deserialize(d)?;
        Ok(Definitions(
            list.into_iter()
                .map(|d| BlockDefinition {
                    dynamic: d.dynamic,
                    xref: d.xref,
                    card: d.card,
                    id: d.id,
                    name: d.name,
                    base: d.base,
                    entities: d.entities.0,
                    units: d.units,
                    attributes: d.attributes,
                    description: d.description,
                })
                .collect(),
        ))
    }
}
