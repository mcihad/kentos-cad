//! Objects as the shared geometry core takes them, and back
//! (docs/adr/0029, 0037): the contract's [`Entity`] to the core's [`Shape`],
//! and a shape the core computed for an object back into that object. The
//! desktop's geometry store (`kentos_interaction::spatial`) and the
//! transform command read objects through here. Nothing is computed: each
//! field is carried over as it is, float64 bit for bit.

use kentos_commands::{
    ArcEntity, AreaPart, BlockId, CircleEntity, ConstructionEntity, DimensionEntity,
    DimensionStyle, DrawingFont, EllipseEntity, Entity, EntityBase, EntityGeometry, EntityId,
    GradientShape, HatchAssoc, HatchEntity, HatchGradient, HatchPattern as ContractPattern,
    HatchPatternType, ImageEntity, ImageFields, InsertEntity, LeaderArrow, LeaderEntity,
    LineEntity, NurbsEntity, PathEntity, PatternLine, PointEntity, RasterEntity, RasterFields,
    RasterSample, RingGeometry, SplineEntity, TableAlign, TableEntity, TableGrid, TableSource,
    TextEntity, Vec2 as Point,
};
use kentos_geometry_core::Vec2;
use kentos_geometry_core::api::json::Json;
use kentos_geometry_core::coords::Coords;
use kentos_geometry_core::entity::{
    Attrs, HatchAssoc as CoreAssoc, HatchPattern, Part, PointPart as CorePoint, Shape,
};
use kentos_geometry_core::geom::arrangement::Ring;
use kentos_geometry_core::geom::dimension::look::LookMore;
use kentos_geometry_core::geom::dimension::{Arrow, Look, LookLines};
use kentos_geometry_core::geom::hatch_pattern::{
    Gradient as CoreGradient, PatternLine as CoreLine,
};
use kentos_geometry_core::ops::lrs::{Route, RoutePart};
use kentos_geometry_core::text::face::Face;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
#[path = "geometry/shapes_in.rs"]
mod shapes_in;
pub use shapes_in::*;
#[path = "geometry/entities.rs"]
mod entities;
pub use entities::*;
use kentos_geometry_core::text::paragraph::{Run, Script};
use kentos_geometry_core::text::{Font, TextAlign};

/// A multi-line text's runs as the core takes them (docs/adr/0182); none for none.
pub fn core_runs(runs: &[kentos_commands::TextRun]) -> Option<Vec<Run>> {
    (!runs.is_empty()).then(|| {
        runs.iter()
            .map(|r| Run {
                start: r.start,
                end: r.end,
                bold: r.bold,
                italic: r.italic,
                underline: r.underline,
                script: r.script.map(|s| match s {
                    kentos_commands::TextScript::Super => Script::Super,
                    kentos_commands::TextScript::Sub => Script::Sub,
                    kentos_commands::TextScript::Stack => Script::Stack,
                }),
                color: r.color.clone(),
            })
            .collect()
    })
}

/// The core's runs as the contract writes them.
pub fn contract_runs(runs: Option<Vec<Run>>) -> Vec<kentos_commands::TextRun> {
    runs.unwrap_or_default()
        .into_iter()
        .map(|r| kentos_commands::TextRun {
            start: r.start,
            end: r.end,
            bold: r.bold,
            italic: r.italic,
            underline: r.underline,
            script: r.script.map(|s| match s {
                Script::Super => kentos_commands::TextScript::Super,
                Script::Sub => kentos_commands::TextScript::Sub,
                Script::Stack => kentos_commands::TextScript::Stack,
            }),
            color: r.color,
        })
        .collect()
}

/// A multi-line text's indents, tabs and columns as the core takes them (docs/adr/0324 §1); none for none.
pub fn core_layout(
    l: Option<&kentos_commands::ParagraphLayout>,
) -> Option<Box<kentos_geometry_core::text::paragraph::Flow>> {
    l.map(|l| {
        Box::new(kentos_geometry_core::text::paragraph::Flow {
            engine: l.engine.map(|e| match e {
                kentos_commands::TextLayoutEngine::UnicodeV1 => {
                    kentos_geometry_core::text::paragraph::Engine::UnicodeV1
                }
            }),
            first: l.indent.unwrap_or(0.0),
            left: l.left_indent.unwrap_or(0.0),
            tabs: l.tabs.clone(),
            columns: l
                .columns
                .map(|c| kentos_geometry_core::text::paragraph::Columns {
                    count: c.count,
                    gap: c.gap,
                    height: c.height,
                }),
        })
    })
}

/// The core's layout as the contract writes it: an indent of 0 is left out.
pub fn contract_layout(
    f: Option<&kentos_geometry_core::text::paragraph::Flow>,
) -> Option<Box<kentos_commands::ParagraphLayout>> {
    f.map(|f| {
        Box::new(kentos_commands::ParagraphLayout {
            engine: f.engine.map(|e| match e {
                kentos_geometry_core::text::paragraph::Engine::UnicodeV1 => {
                    kentos_commands::TextLayoutEngine::UnicodeV1
                }
            }),
            indent: (f.first != 0.0).then_some(f.first),
            left_indent: (f.left != 0.0).then_some(f.left),
            tabs: f.tabs.clone(),
            columns: f.columns.map(|c| kentos_commands::TextColumns {
                count: c.count,
                gap: c.gap,
                height: c.height,
            }),
        })
    })
}

/// A table's source as the core carries it, unread (docs/adr/0184 §5, docs/adr/0327 §4–§5): the contract's JSON
/// (`kind`, then `objects`, a file's `name`, `sheet` and link, or a block schedule's `names` and `by`).
pub fn core_source(source: Option<&TableSource>) -> Option<Json> {
    Json::parse(&serde_json::to_string(source?).ok()?).ok()
}

/// The source the core carried, as the contract writes it; none for one it cannot read.
pub fn contract_source(source: Option<Json>) -> Option<TableSource> {
    serde_json::from_str(&kentos_geometry_core::api::json::to_string(&source?)).ok()
}

/// A table's cell styles as the core takes them (docs/adr/0327 §1).
pub fn core_looks(
    styles: &[kentos_commands::CellStyle],
) -> Option<Vec<kentos_geometry_core::entity::CellLook>> {
    (!styles.is_empty()).then(|| {
        styles
            .iter()
            .map(|s| kentos_geometry_core::entity::CellLook {
                row: s.range.row as usize,
                col: s.range.col as usize,
                rows: s.range.rows as usize,
                cols: s.range.cols as usize,
                align: s.align.map(|a| a.name().to_owned()),
                bold: s.bold,
                color: s.color.clone(),
                fill: s.fill.clone(),
                decimals: s.decimals.map(|d| d as usize),
                height: None,
                margin: None,
                vmargin: None,
                border_weight: None,
                border_color: None,
            })
            .collect()
    })
}

/// A table as the core takes it (docs/adr/0184 §1).
pub fn core_table(t: &TableEntity) -> Shape {
    Shape::Table {
        styles: core_looks(&t.styles),
        p: v(&t.p),
        rotation: t.rotation,
        height: t.height,
        rows: t.rows.clone(),
        columns: t.columns.clone(),
        cells: t.cells.clone(),
        merges: (!t.merges.is_empty()).then(|| t.merges.iter().map(core_range).collect()),
        aligns: t
            .aligns
            .as_ref()
            .map(|a| a.iter().map(|x| x.name().to_owned()).collect()),
        header: t.header.then_some(true),
        grid: t.grid.map(|g| g.name().to_owned()),
        frame: t.frame,
        source: core_source(t.source.as_ref()).map(Box::new),
        breaks: t
            .breaks
            .map(|b| kentos_geometry_core::entity::TableBreaks {
                height: b.height,
                gap: Some(b.gap),
                once: b.once.then_some(true),
            })
            .map(Box::new),
        face: Box::new(core_face(&t.face)),
        z: t.z,
    }
}

/// A table as its table style draws it (docs/adr/1126 §3, 1127 §1): [`kentos_commands::styled`]'s table, then, under
/// every cell style of its own, each kind of row (title, heading, data; `table_style_rows`) given its cell style's
/// words' height and horizontal and vertical margins, from the paper's millimetres to metres at the project's plot
/// scale, and its borders' weight (paper mm) and colour. A table without a style the project has is [`core_table`]'s.
pub fn styled_table(t: &TableEntity, settings: &kentos_commands::ProjectSettings) -> Shape {
    let mut shape = core_table(&kentos_commands::styled(t, settings));
    let Some(style) = t
        .table_style
        .as_deref()
        .and_then(|id| settings.table_styles.iter().find(|s| s.id == id))
    else {
        return shape;
    };
    // Paper millimetres on the ground at 1:plot scale.
    let ground = |mm: Option<f64>| mm.map(|v| v * settings.plot_scale / 1000.0);
    let cols = t.columns.len();
    let mut kinds = Vec::new();
    for ((first, count), cell) in kentos_commands::table_style_rows(t).into_iter().zip([
        &style.title,
        &style.header,
        &style.data,
    ]) {
        let Some(cell) = cell else { continue };
        let drawn = cell.height.is_some()
            || cell.horizontal_margin.is_some()
            || cell.vertical_margin.is_some()
            || cell.border_weight.is_some()
            || cell.border_color.is_some();
        if count == 0 || cols == 0 || !drawn {
            continue;
        }
        kinds.push(kentos_geometry_core::entity::CellLook {
            row: first,
            col: 0,
            rows: count,
            cols,
            align: None,
            bold: None,
            color: None,
            fill: None,
            decimals: None,
            height: ground(cell.height),
            margin: ground(cell.horizontal_margin),
            vmargin: ground(cell.vertical_margin),
            border_weight: cell.border_weight,
            border_color: cell.border_color.clone(),
        });
    }
    if let (Shape::Table { styles, .. }, false) = (&mut shape, kinds.is_empty()) {
        kinds.extend(styles.take().unwrap_or_default());
        *styles = Some(kinds);
    }
    shape
}

fn core_range(m: &kentos_commands::CellRange) -> kentos_geometry_core::entity::CellRange {
    kentos_geometry_core::entity::CellRange {
        row: m.row as usize,
        col: m.col as usize,
        rows: m.rows as usize,
        cols: m.cols as usize,
    }
}

fn contract_range(m: kentos_geometry_core::entity::CellRange) -> kentos_commands::CellRange {
    let n = |x: usize| u32::try_from(x).unwrap_or(u32::MAX);
    kentos_commands::CellRange {
        row: n(m.row),
        col: n(m.col),
        rows: n(m.rows),
        cols: n(m.cols),
    }
}

/// A table's alignments and grid as the contract names them: none for a name it does not know.
fn contract_aligns(aligns: Option<Vec<String>>) -> Option<Vec<TableAlign>> {
    aligns.map(|a| {
        a.iter()
            .map(|n| TableAlign::from_name(n).unwrap_or_default())
            .collect()
    })
}

/// A text's face as the core takes it (docs/adr/0183 §2).
pub fn core_face(f: &kentos_commands::TextFace) -> Face {
    Face {
        style: f.text_style.clone(),
        font: f.font.map(|d| Font::from_id(d.id())),
        bold: f.bold,
        italic: f.italic,
        oblique: f.oblique,
    }
}

/// The core's face as the contract writes it.
pub fn contract_face(f: Face) -> kentos_commands::TextFace {
    kentos_commands::TextFace {
        overrides: Vec::new(),
        text_style: f.style,
        font: f.font.and_then(|c| DrawingFont::from_name(c.id())),
        bold: f.bold,
        italic: f.italic,
        oblique: f.oblique,
    }
}

/// A dimension's look as the core takes it (docs/adr/0183 §3).
pub fn core_look(l: &kentos_commands::DimensionLook) -> Look {
    Look {
        style: l.dim_style.clone(),
        arrow: l.arrow.and_then(|a| Arrow::from_name(a.name())),
        arrow_size: l.arrow_size,
        ext_offset: l.ext_offset,
        ext_beyond: l.ext_beyond,
        text_gap: l.text_gap,
        centre: l.text_place == Some(kentos_commands::DimensionTextPlace::Centre),
        decimals: l.decimals,
        unit: l.unit.map(|u| u.mark().to_owned()),
        prefix: l.prefix.clone(),
        suffix: l.suffix.clone(),
        font: l.font.map(|d| Font::from_id(d.id())),
        lines: LookLines {
            dim_line_color: l.dim_line_color.clone(),
            dim_line_weight: l.dim_line_weight,
            dim_line_type: l.dim_line_type.map(|t| t.name().to_owned()),
            ext_color: l.ext_color.clone(),
            ext_weight: l.ext_weight,
            ext_line_type: l.ext_line_type.map(|t| t.name().to_owned()),
            text_color: l.text_color.clone(),
        }
        .boxed(),
        more: LookMore {
            options: l.options.as_deref().and_then(|o| {
                let text = serde_json::to_string(o).ok()?;
                kentos_geometry_core::api::json::Json::parse(&text).ok()
            }),
            shift: None,
            breaks: Vec::new(),
        }
        .boxed(),
    }
}

/// A dimension's look as the core reads it, with its own moved value and breaks (docs/adr/0321 §1).
pub fn core_dimension_look(d: &kentos_commands::DimensionEntity) -> Look {
    let mut look = core_look(&d.look);
    with_place(&mut look, d.text_shift, &d.breaks);
    look
}

/// `look` with a moved value and breaks.
pub fn with_place(
    look: &mut Look,
    shift: Option<kentos_commands::TextShift>,
    breaks: &[kentos_commands::DimensionBreak],
) {
    let mut more = look.more.take().map(|m| *m).unwrap_or_default();
    more.shift = shift.map(|s| (s.along, s.across));
    more.breaks = breaks
        .iter()
        .map(|b| {
            let line = match b.line {
                kentos_commands::BreakLine::Dimension => 0,
                kentos_commands::BreakLine::First => 1,
                kentos_commands::BreakLine::Second => 2,
            };
            (line, b.t)
        })
        .collect();
    look.more = more.boxed();
}

/// The moved value and the breaks a core look carries (docs/adr/0321 §1).
pub fn place_of(
    look: &Look,
) -> (
    Option<kentos_commands::TextShift>,
    Vec<kentos_commands::DimensionBreak>,
) {
    let Some(m) = look.more.as_deref() else {
        return (None, Vec::new());
    };
    let shift = m
        .shift
        .map(|(along, across)| kentos_commands::TextShift { along, across });
    let breaks = m
        .breaks
        .iter()
        .map(|&(line, t)| kentos_commands::DimensionBreak {
            line: match line {
                0 => kentos_commands::BreakLine::Dimension,
                1 => kentos_commands::BreakLine::First,
                _ => kentos_commands::BreakLine::Second,
            },
            t,
        })
        .collect();
    (shift, breaks)
}

/// The core's look as the contract writes it.
pub fn contract_look(l: Look) -> kentos_commands::DimensionLook {
    use kentos_commands::DrawingUnit;
    let lines = l.lines.map(|b| *b).unwrap_or_default();
    let options = l
        .more
        .as_deref()
        .and_then(|m| m.options.as_ref())
        .and_then(|o| serde_json::from_str(&kentos_geometry_core::api::json::to_string(o)).ok())
        .map(Box::new);
    kentos_commands::DimensionLook {
        overrides: Vec::new(),
        dim_style: l.style,
        arrow: l
            .arrow
            .and_then(|a| kentos_commands::DimensionArrow::from_name(a.name())),
        arrow_size: l.arrow_size,
        ext_offset: l.ext_offset,
        ext_beyond: l.ext_beyond,
        text_gap: l.text_gap,
        text_place: l
            .centre
            .then_some(kentos_commands::DimensionTextPlace::Centre),
        decimals: l.decimals,
        unit: l.unit.as_deref().and_then(|u| match u {
            "mm" => Some(DrawingUnit::Mm),
            "cm" => Some(DrawingUnit::Cm),
            "m" => Some(DrawingUnit::M),
            "in" => Some(DrawingUnit::In),
            "ft" => Some(DrawingUnit::Ft),
            _ => None,
        }),
        prefix: l.prefix,
        suffix: l.suffix,
        font: l.font.and_then(|c| DrawingFont::from_name(c.id())),
        dim_line_color: lines.dim_line_color,
        dim_line_weight: lines.dim_line_weight,
        dim_line_type: lines
            .dim_line_type
            .as_deref()
            .and_then(kentos_commands::LineType::from_name),
        ext_color: lines.ext_color,
        ext_weight: lines.ext_weight,
        ext_line_type: lines
            .ext_line_type
            .as_deref()
            .and_then(kentos_commands::LineType::from_name),
        text_color: lines.text_color,
        options,
    }
}

fn v(p: &Point) -> Vec2 {
    Vec2::new(p.x, p.y)
}

fn points(pts: &[Point]) -> Vec<Vec2> {
    pts.iter().map(v).collect()
}

fn ring(r: &RingGeometry) -> Ring {
    Ring {
        pts: Coords::read_or_plane(points(&r.pts), r.zs.as_deref()),
        bulges: r.bulges.clone(),
    }
}

/// A multi-point object's points past its first as the core takes them (docs/adr/0174).
fn core_points(parts: &Option<Vec<kentos_commands::PointPart>>) -> Option<Vec<CorePoint>> {
    parts.as_ref().map(|ps| {
        ps.iter()
            .map(|q| CorePoint { p: v(&q.p), z: q.z })
            .collect()
    })
}

/// The core's points of a multi-point object back (docs/adr/0174).
fn points_back(parts: Option<Vec<CorePoint>>) -> Option<Vec<kentos_commands::PointPart>> {
    parts.map(|ps| {
        ps.into_iter()
            .map(|q| kentos_commands::PointPart { p: p(q.p), z: q.z })
            .collect()
    })
}

/// A part of a multi-part area or polyline as the core takes it (docs/adr/0143, 0174).
fn part(p: &AreaPart) -> Part {
    Part {
        pts: Coords::read_or_plane(points(&p.pts), p.zs.as_deref()),
        bulges: p.bulges.clone(),
        holes: p.holes.as_ref().map(|hs| hs.iter().map(ring).collect()),
    }
}

/// A dimension style as the core names it (as files write it).
fn style_name(style: DimensionStyle) -> &'static str {
    style.name()
}

fn pattern_name(kind: HatchPatternType) -> &'static str {
    match kind {
        HatchPatternType::Solid => "solid",
        HatchPatternType::Lines => "lines",
        HatchPatternType::Cross => "cross",
        HatchPatternType::Pattern => "pattern",
        HatchPatternType::Gradient => "gradient",
    }
}

fn gradient_name(shape: GradientShape) -> &'static str {
    match shape {
        GradientShape::Linear => "linear",
        GradientShape::Cylinder => "cylinder",
        GradientShape::Spherical => "spherical",
    }
}

fn gradient_of(name: &str) -> Option<GradientShape> {
    Some(match name {
        "linear" => GradientShape::Linear,
        "cylinder" => GradientShape::Cylinder,
        "spherical" => GradientShape::Spherical,
        _ => return None,
    })
}

/// A hatch's pattern as the geometry core holds it (docs/adr/0186 §1).
pub fn core_pattern(p: &ContractPattern) -> HatchPattern {
    HatchPattern {
        kind: pattern_name(p.kind).to_owned(),
        angle: p.angle,
        spacing: p.spacing,
        name: p.name.clone(),
        scale: p.scale,
        lines: p.lines.as_ref().map(|ls| {
            ls.iter()
                .map(|l| CoreLine {
                    angle: l.angle,
                    origin: l.origin,
                    offset: l.offset,
                    dashes: (!l.dashes.is_empty()).then(|| l.dashes.clone()),
                })
                .collect()
        }),
        gradient: p.gradient.as_ref().map(|g| CoreGradient {
            shape: gradient_name(g.shape).to_owned(),
            inverted: g.inverted.then_some(true),
            color2: g.color2.clone(),
        }),
        origin: p.origin.as_ref().map(v),
        tile: p
            .tile
            .as_ref()
            .map(|t| kentos_geometry_core::entity::PatternTile {
                kind: match t.kind {
                    kentos_commands::PatternTileKind::Svg => "svg",
                    kentos_commands::PatternTileKind::Raster => "raster",
                }
                .to_owned(),
                asset: t.asset.clone(),
                size: t.size,
                spacing: t.spacing,
                stagger: t.stagger.then_some(true),
            }),
    }
}

/// The core's pattern in the contract; none for a kind or a gradient's shape it does not know.
pub fn contract_pattern(p: HatchPattern) -> Option<ContractPattern> {
    Some(ContractPattern {
        kind: pattern_of(&p.kind)?,
        angle: p.angle,
        spacing: p.spacing,
        name: p.name,
        scale: p.scale,
        lines: p.lines.map(|ls| {
            ls.into_iter()
                .map(|l| PatternLine {
                    angle: l.angle,
                    origin: l.origin,
                    offset: l.offset,
                    dashes: l.dashes.unwrap_or_default(),
                })
                .collect()
        }),
        gradient: match p.gradient {
            Some(g) => Some(HatchGradient {
                shape: gradient_of(&g.shape)?,
                inverted: g.inverted == Some(true),
                color2: g.color2,
            }),
            None => None,
        },
        origin: p.origin.map(|o| Point { x: o.x, y: o.y }),
        tile: match p.tile {
            Some(t) => Some(Box::new(kentos_commands::PatternTile {
                kind: match t.kind.as_str() {
                    "svg" => kentos_commands::PatternTileKind::Svg,
                    "raster" => kentos_commands::PatternTileKind::Raster,
                    _ => return None,
                },
                asset: t.asset,
                size: t.size,
                spacing: t.spacing,
                stagger: t.stagger == Some(true),
            })),
            None => None,
        },
    })
}

/// A hatch's tie to its objects as the core holds it: their ids as text (docs/adr/0186 §6).
pub fn core_assoc(a: &HatchAssoc) -> CoreAssoc {
    let ids = |list: &[EntityId]| {
        (!list.is_empty()).then(|| list.iter().map(EntityId::to_text).collect())
    };
    CoreAssoc {
        gap: a.gap,
        outer: a.outer.map(|o| o.to_text()),
        bounds: ids(&a.bounds),
        islands: ids(&a.islands),
        cutouts: ids(&a.cutouts),
        seed: v(&a.seed),
    }
}

/// The core's tie in the contract; none when an id is not one.
pub fn contract_assoc(a: CoreAssoc) -> Option<HatchAssoc> {
    let ids = |list: Option<Vec<String>>| -> Option<Vec<EntityId>> {
        list.unwrap_or_default()
            .iter()
            .map(|t| EntityId::parse(t))
            .collect()
    };
    Some(HatchAssoc {
        gap: a.gap,
        outer: match &a.outer {
            Some(o) => Some(EntityId::parse(o)?),
            None => None,
        },
        bounds: ids(a.bounds)?,
        islands: ids(a.islands)?,
        cutouts: ids(a.cutouts)?,
        seed: Point {
            x: a.seed.x,
            y: a.seed.y,
        },
    })
}

/// A dimension style by the name the core carries; None for a name the contract does not know.
fn style_of(name: &str) -> Option<DimensionStyle> {
    DimensionStyle::from_name(name)
}

/// A hatch pattern's type by the name the core carries; None for a name the contract does not know.
fn pattern_of(name: &str) -> Option<HatchPatternType> {
    Some(match name {
        "solid" => HatchPatternType::Solid,
        "lines" => HatchPatternType::Lines,
        "cross" => HatchPatternType::Cross,
        "pattern" => HatchPatternType::Pattern,
        "gradient" => HatchPatternType::Gradient,
        _ => return None,
    })
}

/// The drawing's typeface as the geometry core measures text in it (the
/// project's `drawingFont`; Barlow without one): what text boxes, the
/// geometry store and a polar array's middle are measured in.
pub fn drawing_font(font: Option<DrawingFont>) -> Font {
    Font::from_id(DrawingFont::id_of(font))
}

/// A picture's fields as the geometry core takes them (docs/adr/0192).
pub fn core_image(i: &ImageFields) -> Shape {
    Shape::Image {
        p: v(&i.p),
        width: i.width,
        height: i.height,
        rotation: i.rotation,
        mirror: i.mirror.then_some(true),
        asset: i.asset.clone(),
        file: i.file.clone(),
        clip: i.clip.as_deref().map(points),
        opacity: i.opacity,
        z: i.z,
    }
}

/// A picture the core computed as the contract holds it; none for another shape.
pub fn contract_image(shape: Shape) -> Option<ImageFields> {
    match shape {
        Shape::Image {
            p: at,
            width,
            height,
            rotation,
            mirror,
            asset,
            file,
            clip,
            opacity,
            z,
        } => Some(ImageFields {
            p: p(at),
            width,
            height,
            rotation,
            mirror: mirror == Some(true),
            asset,
            file,
            clip: clip.map(back),
            opacity,
            z,
        }),
        _ => None,
    }
}

/// A raster's fields as the geometry core takes them (docs/adr/0204 §2): its
/// look as the contract's JSON, which the core carries.
pub fn core_raster(r: &RasterFields) -> Shape {
    Shape::Raster {
        affine: r.affine,
        width: f64::from(r.width),
        height: f64::from(r.height),
        bands: f64::from(r.bands),
        sample: r.sample.name().to_owned(),
        asset: r.asset.clone(),
        file: r.file.clone(),
        url: r.url.clone(),
        srid: f64::from(r.srid),
        style: Box::new(Json::parse(&r.style.to_json_text()).unwrap_or(Json::Null)),
        opacity: r.opacity,
        dataset: r
            .dataset
            .as_ref()
            .and_then(|d| Json::parse(&d.to_json_text()).ok())
            .map(Box::new),
        tiles: r
            .tiles
            .as_ref()
            .and_then(|t| Json::parse(&serde_json::to_string(t).ok()?).ok())
            .map(Box::new),
    }
}

/// A raster the core computed as the contract holds it; none for another
/// shape, or numbers and a look the contract cannot hold.
pub fn contract_raster(shape: Shape) -> Option<RasterFields> {
    let Shape::Raster {
        affine,
        width,
        height,
        bands,
        sample,
        asset,
        file,
        url,
        srid,
        style,
        opacity,
        dataset,
        tiles,
    } = shape
    else {
        return None;
    };
    let tiles = match tiles {
        Some(t) => Some(
            serde_json::from_str::<kentos_commands::RasterTiles>(
                &kentos_geometry_core::api::json::to_string(&t),
            )
            .ok()?,
        ),
        None => None,
    };
    let dataset = match dataset {
        Some(d) => Some(kentos_commands::RasterDataset::from_json_text(
            &kentos_geometry_core::api::json::to_string(&d),
        )?),
        None => None,
    };
    let whole =
        |v: f64| (v >= 0.0 && v.fract() == 0.0 && v <= f64::from(u32::MAX)).then_some(v as u32);
    Some(RasterFields {
        affine,
        width: whole(width)?,
        height: whole(height)?,
        bands: whole(bands)?,
        sample: RasterSample::from_name(&sample)?,
        asset,
        file,
        url,
        srid: whole(srid)?,
        style: kentos_commands::RasterStyle::from_json_text(
            &kentos_geometry_core::api::json::to_string(&style),
        )?,
        opacity,
        dataset,
        // A raster the core moved or reshaped is no longer where its record put it (docs/adr/0518 §3).
        georef: None,
        // Its tiles are the table's wherever it is drawn (docs/adr/0627 §3).
        tiles,
    })
}

/// A point cloud's fields as the geometry core takes them (docs/adr/0207 §3):
/// its files and look as the contract's JSON, which the core carries.
pub fn core_cloud(c: &kentos_commands::PointCloudFields) -> Shape {
    Shape::PointCloud {
        bounds: c.bounds,
        count: c.count as f64,
        sources: Json::parse(&kentos_commands::sources_json_text(&c.sources)).unwrap_or(Json::Null),
        srid: f64::from(c.srid),
        style: Json::parse(&c.style.to_json_text()).unwrap_or(Json::Null),
        opacity: c.opacity,
    }
}

/// A point cloud the core carried as the contract holds it; none for another
/// shape, or numbers, files and a look the contract cannot hold.
pub fn contract_cloud(shape: Shape) -> Option<kentos_commands::PointCloudFields> {
    let Shape::PointCloud {
        bounds,
        count,
        sources,
        srid,
        style,
        opacity,
    } = shape
    else {
        return None;
    };
    let whole = |v: f64| (v >= 0.0 && v.fract() == 0.0 && v.is_finite()).then_some(v as u64);
    Some(kentos_commands::PointCloudFields {
        sources: kentos_commands::sources_from_json_text(
            &kentos_geometry_core::api::json::to_string(&sources),
        )?,
        bounds,
        count: whole(count)?,
        srid: u32::try_from(whole(srid)?).ok()?,
        style: kentos_commands::PointCloudStyle::from_json_text(
            &kentos_geometry_core::api::json::to_string(&style),
        )?,
        opacity,
    })
}

/// A storey's top (docs/adr/8044 §1): its floor and its height, else the next storey's floor; none for a storey the
/// project does not have.
pub fn storey_top(settings: &kentos_commands::ProjectSettings, level: Option<&str>) -> Option<f64> {
    let levels = settings
        .arch
        .as_ref()
        .map(|a| a.levels.as_slice())
        .unwrap_or(&[]);
    let l = levels.iter().find(|l| Some(l.id.as_str()) == level)?;
    Some(match l.height {
        Some(h) => l.elevation + h,
        None => levels
            .iter()
            .map(|o| o.elevation)
            .filter(|e| *e > l.elevation)
            .fold(None, |m: Option<f64>, e| Some(m.map_or(e, |m| m.min(e))))
            .unwrap_or(l.elevation),
    })
}

/// A roof as the store draws it (docs/adr/8044 §1): its eaves at its storey's top and its offset, so its ridge's height
/// is written over ±0.00.
pub fn roof_shape(
    r: &kentos_commands::RoofEntity,
    settings: &kentos_commands::ProjectSettings,
) -> Shape {
    let mut shape = kentos_formats::arch_elements::core_roof(&r.roof);
    if let Shape::Roof { roof, .. } = &mut shape {
        roof.base =
            storey_top(settings, r.roof.arch.level.as_deref()).unwrap_or(0.0) + r.roof.offset;
    }
    shape
}

/// An object's geometry as the geometry core takes it.
pub fn shape(entity: &Entity) -> Shape {
    match entity {
        Entity::Point(p) => Shape::Point {
            p: v(&p.p),
            z: p.z,
            // Every point of a multi-point object (docs/adr/0174).
            parts: core_points(&p.parts),
        },
        Entity::Line(l) => Shape::Line {
            a: v(&l.a),
            b: v(&l.b),
            za: l.za,
            zb: l.zb,
        },
        Entity::Polyline(p) => Shape::Polyline {
            pts: Coords::read_or_plane(points(&p.pts), p.zs.as_deref()),
            bulges: p.bulges.clone(),
            holes: p.holes.as_ref().map(|hs| hs.iter().map(ring).collect()),
            // Every part of a multi-part polyline (docs/adr/0174).
            parts: p.parts.as_ref().map(|ps| ps.iter().map(part).collect()),
            // A closed and a wide polyline as they are (docs/adr/0258).
            closed: p.closed,
            widths: p.widths.clone(),
        },
        Entity::Polygon(p) => Shape::Polygon {
            pts: Coords::read_or_plane(points(&p.pts), p.zs.as_deref()),
            bulges: p.bulges.clone(),
            holes: p.holes.as_ref().map(|hs| hs.iter().map(ring).collect()),
            parts: p.parts.as_ref().map(|ps| ps.iter().map(part).collect()),
        },
        Entity::Circle(c) => Shape::Circle {
            c: v(&c.c),
            r: c.r,
            z: c.z,
        },
        Entity::Leader(l) => Shape::Leader {
            blocks: (!l.blocks.is_empty()).then(|| {
                l.blocks
                    .iter()
                    .map(|b| kentos_domain::Uuid::from_bytes(b.0).to_string())
                    .collect()
            }),
            arms: (!l.arms.is_empty()).then(|| {
                l.arms
                    .iter()
                    .map(|a| kentos_geometry_core::geom::leader::Arm {
                        pts: points(&a.pts),
                    })
                    .collect()
            }),
            pts: points(&l.pts),
            text: l.text.clone(),
            height: l.height,
            rotation: l.rotation,
            arrow: l.arrow.map(|a| a.name().to_owned()),
            arrow_size: l.arrow_size,
            mask: l.mask.then_some(true),
            z: l.z,
        },
        Entity::Table(t) => core_table(t),
        Entity::Image(i) => core_image(&i.image),
        Entity::Raster(r) => core_raster(&r.raster),
        Entity::PointCloud(c) => core_cloud(&c.cloud),
        Entity::Record(_) => Shape::Record {},
        Entity::Wall(w) => kentos_formats::walls::core_wall(&w.wall),
        Entity::Opening(o) => kentos_formats::openings::core_opening(&o.opening),
        Entity::Space(s) => kentos_formats::spaces::core_space(&s.space),
        Entity::Slab(s) => kentos_formats::spaces::core_slab(&s.slab),
        Entity::Mass(m) => kentos_formats::spaces::core_mass(&m.mass),
        Entity::Grid(g) => kentos_formats::arch_elements::core_grid(&g.grid),
        Entity::Column(c) => kentos_formats::arch_elements::core_column(&c.column),
        Entity::Stair(st) => kentos_formats::arch_elements::core_stair(&st.stair),
        Entity::Ramp(r) => kentos_formats::arch_elements::core_ramp(&r.ramp),
        Entity::Beam(b) => kentos_formats::arch_elements::core_beam(&b.beam),
        // Its eaves at its offset here; the store stands it on its storey ([`roof_shape`]).
        Entity::Roof(r) => kentos_formats::arch_elements::core_roof(&r.roof),
        Entity::Railing(r) => kentos_formats::arch_elements::core_railing(&r.railing),
        Entity::Tag(t) => kentos_formats::arch_elements::core_tag(&t.tag),
        Entity::ViewMark(m) => kentos_formats::arch_elements::core_viewmark(&m.mark),
        Entity::Arc(a) => Shape::Arc {
            c: v(&a.c),
            r: a.r,
            a0: a.a0,
            a1: a.a1,
            z: a.z,
        },
        Entity::Ellipse(e) => Shape::Ellipse {
            c: v(&e.c),
            major: v(&e.major),
            ratio: e.ratio,
            t0: e.t0,
            t1: e.t1,
            z: e.z,
        },
        Entity::Spline(s) => Shape::Spline {
            pts: Coords::read_or_plane(points(&s.pts), s.zs.as_deref()),
            closed: s.closed,
        },
        Entity::Nurbs(n) => Shape::Nurbs {
            degree: n.degree as usize,
            ctrl: Coords::read_or_plane(points(&n.ctrl), n.zs.as_deref()),
            knots: n.knots.clone(),
            weights: n.weights.clone(),
            closed: n.closed,
            periodic: n.periodic,
            fit: n
                .fit
                .as_deref()
                .map(|f| Coords::read_or_plane(points(f), n.fit_zs.as_deref())),
            fit_tolerance: n.fit_tolerance,
            tangents: n
                .tangents
                .map(|[a, b]| [a.as_ref().map(v), b.as_ref().map(v)]),
        },
        Entity::Xline(c) => Shape::Xline {
            p: v(&c.p),
            dir: v(&c.dir),
        },
        Entity::Ray(c) => Shape::Ray {
            p: v(&c.p),
            dir: v(&c.dir),
        },
        Entity::Text(t) => Shape::Text {
            p: v(&t.p),
            text: t.text.clone(),
            height: t.height,
            rotation: t.rotation,
            align: t.align.and_then(|a| TextAlign::from_name(a.name())),
            width_factor: t.width_factor,
            mask: t.mask.then_some(true),
            box_width: t.paragraph.box_width,
            line_spacing: t.paragraph.line_spacing,
            runs: core_runs(&t.paragraph.runs),
            flow: core_layout(t.paragraph.layout.as_deref()),
            face: core_face(&t.face),
            path: t.path.as_deref().map(core_curve),
            z: t.z,
        },
        Entity::Dimension(d) => Shape::Dimension {
            a: v(&d.a),
            b: v(&d.b),
            offset: d.offset,
            height: d.height,
            text: d.text.clone(),
            style: d.style.map(|s| style_name(s).to_owned()),
            angle: d.angle,
            c: d.c.as_ref().map(v),
            mask: d.mask.then_some(true),
            za: d.za,
            zb: d.zb,
            look: Box::new(core_dimension_look(d)),
        },
        Entity::Hatch(h) => Shape::Hatch {
            ring: points(&h.ring),
            holes: h
                .holes
                .as_ref()
                .map(|hs| hs.iter().map(|r| points(r)).collect()),
            pattern: Box::new(core_pattern(&h.pattern)),
            assoc: h.assoc.as_deref().map(core_assoc).map(Box::new),
            boundary: h
                .boundary
                .as_deref()
                .and_then(kentos_formats::blocks::core_boundary),
            z: h.z,
        },
        // Its attributes too: what its block's attribute texts show (docs/adr/0144 §7).
        Entity::Insert(i) => Shape::Insert {
            params: kentos_formats::blocks::core_params(&i.parameters),
            clip: kentos_formats::blocks::core_clip(i.clipping.as_ref()),
            block: i.block.to_text(),
            p: v(&i.p),
            scale: i.scale,
            y_scale: i.y_scale,
            rotation: i.rotation,
            mirror: i.mirror.then_some(true),
            attrs: Some(Attrs(
                i.base
                    .attrs
                    .iter()
                    .map(|(k, v)| (k.clone(), Json::Str(v.clone())))
                    .collect(),
            )),
            // And where it moved them (docs/adr/0317 §1).
            places: (!i.attribute_places.is_empty()).then(|| {
                kentos_geometry_core::entity::Places(
                    i.attribute_places
                        .iter()
                        .map(|(k, p)| (k.clone(), v(p)))
                        .collect(),
                )
            }),
            z: i.z,
        },
    }
}

/// An object as a route (docs/adr/0224): a line's two ends and their
/// measures, a polyline's own part and its parts, a vertex without a
/// measure none; none of another kind. Km yaz and the Doğrusal referans
/// tools read routes through here.
pub fn route(entity: &Entity) -> Option<Route> {
    // Each part with its vertices' Zs, read as the object's shape reads them (docs/adr/9407 §2).
    let part = |pts: &[Point],
                zs: &Option<Vec<Option<f64>>>,
                bulges: &Option<Vec<f64>>,
                ms: &Option<Vec<Option<f64>>>| RoutePart {
        pts: Coords::read_or_plane(points(pts), zs.as_deref()),
        bulges: bulges.clone(),
        ms: ms.clone().unwrap_or_else(|| vec![None; pts.len()]),
    };
    match entity {
        Entity::Line(l) => Some(Route {
            parts: vec![RoutePart {
                pts: Coords::ends(v(&l.a), v(&l.b), l.za, l.zb),
                bulges: None,
                ms: vec![l.ma, l.mb],
            }],
        }),
        Entity::Polyline(p) => Some(Route {
            parts: std::iter::once(part(&p.pts, &p.zs, &p.bulges, &p.ms))
                .chain(
                    p.parts
                        .iter()
                        .flatten()
                        .map(|r| part(&r.pts, &r.zs, &r.bulges, &r.ms)),
                )
                .collect(),
        }),
        _ => None,
    }
}

/// A text's curve for the core (docs/adr/0196).
pub fn core_curve(c: &kentos_commands::TextPath) -> kentos_geometry_core::text::along::Curve {
    kentos_geometry_core::text::along::Curve {
        pts: points(&c.pts),
        bulges: c.bulges.clone(),
    }
}

/// A core curve as the contract's.
pub fn contract_curve(c: kentos_geometry_core::text::along::Curve) -> kentos_commands::TextPath {
    kentos_commands::TextPath {
        pts: back(c.pts),
        bulges: c.bulges,
    }
}

fn p(v: Vec2) -> Point {
    Point { x: v.x, y: v.y }
}

fn back(pts: Vec<Vec2>) -> Vec<Point> {
    pts.into_iter().map(p).collect()
}

/// A path's places and the Zs its operation gave its vertices (docs/adr/9407 §3), as the contract writes them; none for
/// an XY one.
fn written(pts: kentos_geometry_core::coords::Coords) -> (Vec<Point>, Option<Vec<Option<f64>>>) {
    let (xy, zs) = pts.into_written();
    (back(xy), zs)
}

/// A path written back onto an object: its vertices with the Zs the operation gave them (docs/adr/9407 §3), else,
/// a path in plan, the object's own while they are as many (an operation that does not carry them: its vertices are
/// the object's, moved in plan, docs/adr/0142).
fn zs_back(
    pts: kentos_geometry_core::coords::Coords,
    own: Option<&[Option<f64>]>,
) -> (Vec<Point>, Option<Vec<Option<f64>>>) {
    let (pts, zs) = written(pts);
    let zs = zs.or_else(|| own.filter(|z| z.len() == pts.len()).map(<[_]>::to_vec));
    (pts, zs)
}

/// A ring back with the Zs its operation gave its vertices.
fn ring_back(r: Ring) -> RingGeometry {
    let (pts, zs) = written(r.pts);
    RingGeometry {
        zs,
        pts,
        bulges: r.bulges,
    }
}

/// The core's holes back, each with its Zs as `zs_back` writes them: the operation's, else the hole's own while its
/// vertex count is the same (a transform moves each vertex and keeps it; docs/adr/0142).
fn holes_back(
    holes: Option<Vec<Ring>>,
    before: Option<&[RingGeometry]>,
) -> Option<Vec<RingGeometry>> {
    holes.map(|hs| {
        hs.into_iter()
            .enumerate()
            .map(|(i, h)| {
                let own = before.and_then(|b| b.get(i)).and_then(|b| b.zs.as_deref());
                let (pts, zs) = zs_back(h.pts, own);
                RingGeometry {
                    zs,
                    pts,
                    bulges: h.bulges,
                }
            })
            .collect()
    })
}

/// The core's parts back, each with its Zs as `zs_back` writes them, its own measures (docs/adr/0224) while its
/// vertex count is the same, and its holes' as `holes_back` does (docs/adr/0143).
fn parts_back(parts: Option<Vec<Part>>, before: Option<&[AreaPart]>) -> Option<Vec<AreaPart>> {
    parts.map(|ps| {
        ps.into_iter()
            .enumerate()
            .map(|(i, p)| {
                let was = before.and_then(|b| b.get(i));
                let (pts, zs) = zs_back(p.pts, was.and_then(|w| w.zs.as_deref()));
                let same = was.filter(|w| w.pts.len() == pts.len());
                AreaPart {
                    zs,
                    ms: same.and_then(|w| w.ms.clone()),
                    holes: holes_back(p.holes, was.and_then(|w| w.holes.as_deref())),
                    pts,
                    bulges: p.bulges,
                }
            })
            .collect()
    })
}

/// An operation's parts back (docs/adr/0143), each with the Zs the operation gave its vertices and its holes'
/// (docs/adr/9407 §3). A route's measures (docs/adr/0224) are not the core's: the edit carries them.
fn parts_with_z(parts: Option<Vec<Part>>) -> Option<Vec<AreaPart>> {
    parts.map(|ps| {
        ps.into_iter()
            .map(|p| {
                let (pts, zs) = written(p.pts);
                AreaPart {
                    zs,
                    ms: None,
                    holes: p.holes.map(|hs| hs.into_iter().map(ring_back).collect()),
                    pts,
                    bulges: p.bulges,
                }
            })
            .collect()
    })
}

/// An object copied into a new one (Kopyala, Dizi, a block's definition,
/// Yapıştır): a linked text's copy writes no object's label, it is a text of
/// its own (docs/adr/0175 §4); an associative hatch's copy follows no
/// objects (docs/adr/0186 §6), an associative dimension's copy has free points
/// (docs/adr/0249 §3); every other object as it is.
pub fn unlinked(mut entity: Entity) -> Entity {
    match &mut entity {
        Entity::Text(text) => {
            text.label_of = None;
            text.label_scale = None;
        }
        Entity::Hatch(hatch) => hatch.assoc = None,
        // A copy's points are its own (docs/adr/0249 §3).
        Entity::Dimension(d) => d.refs = None,
        _ => {}
    }
    entity
}

/// A separator's line/arc pieces retain their explicit role and architectural
/// information. An unsupported representation is refused, never silently
/// turned into ordinary linework by a geometry edit or a warp fallback.
pub fn carry_space_separator(from: &Entity, entity: Entity) -> Result<Entity, String> {
    let Some(role) =
        kentos_domain::space_follow::separator_path(from).and_then(|p| p.space_separator.clone())
    else {
        return Ok(entity);
    };
    let path = |base, pts, bulges, closed| PathEntity {
        space_separator: None,
        base,
        pts,
        bulges,
        closed,
        holes: None,
        parts: None,
        zs: None,
        ms: None,
        widths: None,
    };
    let circle = |base, c: Point, r: f64| {
        path(
            base,
            vec![Point { x: c.x - r, y: c.y }, Point { x: c.x + r, y: c.y }],
            Some(vec![1., 1.]),
            true,
        )
    };
    let mut p=match entity {
        Entity::Polyline(p)=>p,
        Entity::Line(l)=> {
            let mut p=path(l.base,vec![l.a,l.b],None,false);
            if l.za.is_some() || l.zb.is_some(){p.zs=Some(vec![l.za,l.zb]);}
            if l.ma.is_some() || l.mb.is_some(){p.ms=Some(vec![l.ma,l.mb]);}p
        }
        Entity::Arc(a)=> {
            let sweep=kentos_geometry_core::geom::arc::sweep(a.a0,a.a1);
            if sweep==kentos_num::TAU {circle(a.base,a.c,a.r)} else {
                let c=kentos_geometry_core::Vec2::new(a.c.x,a.c.y);
                let start=kentos_geometry_core::geom::arc::point_on_circle(c,a.r,a.a0);
                let end=kentos_geometry_core::geom::arc::point_on_circle(c,a.r,a.a1);
                path(a.base,vec![Point{x:start.x,y:start.y},Point{x:end.x,y:end.y}],Some(vec![kentos_num::tan(sweep/4.),0.]),false)
            }
        }
        Entity::Circle(c)=>circle(c.base,c.c,c.r),
        _=>return Err("Bu işlem mahal ayırıcının analitik çoklu çizgi rolünü koruyamıyor. Önce Mahal ayırıcı rolünü açıkça kaldırın; hiçbir nesne değiştirilmedi.".into()),
    };
    p.space_separator = Some(role);
    if let Some(why) = p.extras_problem(false) {
        return Err(why);
    }
    Ok(Entity::Polyline(p))
}

/// A shape the core computed as `cad.entities.edit` takes it: its kind and
/// geometry fields, float64 bit for bit; a polyline's holes are left out.
/// None for a dimension style, a hatch pattern or a block id the contract
/// does not know (the core carries them as names).
/// `geometry` of `entity` with the object's scales (docs/adr/0323 §4): a core shape has none.
pub fn edit_geometry_of(entity: &Entity, shape: Shape) -> Option<EntityGeometry> {
    let mut g = edit_geometry(shape)?;
    if let (
        Some(scales),
        EntityGeometry::Text { annotative, .. }
        | EntityGeometry::Dimension { annotative, .. }
        | EntityGeometry::Leader { annotative, .. }
        | EntityGeometry::Hatch { annotative, .. }
        | EntityGeometry::Insert { annotative, .. },
    ) = (kentos_commands::annotative_of(entity), &mut g)
    {
        *annotative = Some(Box::new(scales.clone()));
    }
    // A table's style goes with it (docs/adr/1127 §3): the core's shape does not carry it.
    if let (Entity::Table(t), EntityGeometry::Table { table_style, .. }) = (entity, &mut g) {
        *table_style = Some(t.table_style.clone());
    }
    Some(g)
}

pub fn edit_geometry(shape: Shape) -> Option<EntityGeometry> {
    Some(match shape {
        Shape::Point { p: at, z, parts } => EntityGeometry::Point {
            p: p(at),
            z,
            parts: points_back(parts),
        },
        // Its ends' Zs, the ones the operation gave them (docs/adr/9407 §3); none when neither has one.
        Shape::Line { a, b, za, zb } => EntityGeometry::Line {
            a: p(a),
            b: p(b),
            zs: (za.is_some() || zb.is_some()).then(|| vec![za, zb]),
            ms: None,
        },
        // The core's widths when it kept them; none: the edit carries them (docs/adr/0258 §2). Its vertices' Zs as the
        // operation gave them, as a line's.
        Shape::Polyline {
            pts,
            bulges,
            parts,
            closed,
            widths,
            ..
        } => {
            let (pts, zs) = written(pts);
            EntityGeometry::Polyline {
                zs,
                pts,
                bulges,
                ms: None,
                parts: parts_with_z(parts).map(|ps| {
                    ps.into_iter()
                        .map(|mut q| {
                            q.holes = None;
                            q
                        })
                        .collect()
                }),
                closed,
                widths,
            }
        }
        Shape::Polygon {
            pts,
            bulges,
            holes,
            parts,
        } => {
            let (pts, zs) = written(pts);
            EntityGeometry::Polygon {
                zs,
                pts,
                bulges,
                holes: holes.map(|hs| hs.into_iter().map(ring_back).collect()),
                parts: parts_with_z(parts),
            }
        }
        // A plane's Z and a curve's points' Zs, the ones the operation gave them (docs/adr/9407 decision 18).
        Shape::Circle { c, r, z } => EntityGeometry::Circle { c: p(c), r, z },
        Shape::Arc { c, r, a0, a1, z } => EntityGeometry::Arc {
            c: p(c),
            r,
            a0,
            a1,
            z,
        },
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            z,
        } => EntityGeometry::Ellipse {
            c: p(c),
            major: p(major),
            ratio,
            t0,
            t1,
            z,
        },
        Shape::Spline { pts, closed } => {
            let (pts, zs) = written(pts);
            EntityGeometry::Spline { pts, closed, zs }
        }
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
        } => {
            let (ctrl, zs) = written(ctrl);
            let (fit, fit_zs) = match fit.map(written) {
                Some((fit, zs)) => (Some(fit), zs),
                None => (None, None),
            };
            EntityGeometry::Nurbs {
                degree: degree as u32,
                ctrl,
                knots,
                weights,
                closed,
                periodic,
                fit,
                tangents: tangents.map(|[a, b]| [a.map(p), b.map(p)]),
                fit_tolerance,
                zs,
                fit_zs,
            }
        }
        Shape::Xline { p: at, dir } => EntityGeometry::Xline {
            p: p(at),
            dir: p(dir),
        },
        Shape::Ray { p: at, dir } => EntityGeometry::Ray {
            p: p(at),
            dir: p(dir),
        },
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
            face,
            path,
            z,
        } => EntityGeometry::Text {
            annotative: None,
            layout: contract_layout(flow.as_deref()),
            p: p(at),
            text,
            height,
            rotation,
            align: align.and_then(|a| kentos_commands::TextAlign::from_name(a.name())),
            width_factor,
            mask: mask == Some(true),
            box_width,
            line_spacing,
            runs: contract_runs(runs),
            face: contract_face(face),
            path: path.map(contract_curve),
            z,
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
            let (text_shift, breaks) = place_of(&look);
            EntityGeometry::Dimension {
                annotative: None,
                text_shift,
                breaks,
                a: p(a),
                b: p(b),
                offset,
                height,
                text,
                style: match style {
                    Some(name) => Some(style_of(&name)?),
                    None => None,
                },
                angle,
                c: c.map(p),
                mask: mask == Some(true),
                za,
                zb,
                // A tool's computed dimension follows nothing until the tool says what (docs/adr/0249 §3).
                refs: None,
                look: contract_look(*look),
                level: None,
            }
        }
        Shape::Hatch {
            ring,
            holes,
            pattern,
            assoc,
            boundary,
            z,
        } => EntityGeometry::Hatch {
            boundary: boundary
                .as_deref()
                .and_then(kentos_formats::blocks::contract_boundary),
            ring: back(ring),
            holes: holes.map(|hs| hs.into_iter().map(back).collect()),
            pattern: contract_pattern(*pattern)?,
            assoc: match assoc {
                Some(a) => Some(contract_assoc(*a)?),
                None => None,
            },
            annotative: None,
            z,
        },
        // An arrowhead the contract does not name is none of a leader's (docs/adr/0146 §1).
        Shape::Leader {
            arms,
            blocks: _,
            pts,
            text,
            height,
            rotation,
            arrow,
            arrow_size,
            mask,
            z,
        } => EntityGeometry::Leader {
            arms: arms.map(|list| list.into_iter().map(|a| back(a.pts)).collect()),
            annotative: None,
            pts: back(pts),
            text,
            height,
            rotation,
            arrow: match arrow {
                Some(name) => Some(LeaderArrow::from_name(&name)?),
                None => None,
            },
            arrow_size,
            mask: mask == Some(true),
            z,
        },
        // A block's id the contract does not read is none of the drawing's.
        Shape::Insert {
            block,
            p: at,
            scale,
            y_scale,
            rotation,
            mirror,
            z,
            ..
        } => EntityGeometry::Insert {
            block: BlockId::parse(&block)?,
            p: p(at),
            scale,
            y_scale: y_scale.filter(|y| *y != scale),
            rotation,
            mirror: mirror == Some(true),
            annotative: None,
            z,
        },
        // A table's alignment or lines the contract does not name are none of its (docs/adr/0184 §1).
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
            source,
            breaks: _,
            face,
            z,
        } => EntityGeometry::Table {
            styles: None,
            formulas: None,
            fields: None,
            p: p(at),
            rotation,
            height,
            rows,
            columns,
            cells,
            merges: merges
                .unwrap_or_default()
                .into_iter()
                .map(contract_range)
                .collect(),
            aligns: match aligns {
                Some(a) => Some(
                    a.iter()
                        .map(|n| TableAlign::from_name(n))
                        .collect::<Option<Vec<_>>>()?,
                ),
                None => None,
            },
            header: header == Some(true),
            grid: match grid {
                Some(g) => Some(TableGrid::from_name(&g)?),
                None => None,
            },
            frame,
            face: contract_face(*face),
            source: contract_source(source.map(|s| *s)),
            table_style: None,
            z,
        },
        s @ Shape::Image { .. } => EntityGeometry::Image(contract_image(s)?),
        s @ Shape::Raster { .. } => EntityGeometry::Raster(contract_raster(s)?),
        s @ Shape::PointCloud { .. } => EntityGeometry::PointCloud(contract_cloud(s)?),
        s @ Shape::Wall { .. } => EntityGeometry::Wall(kentos_formats::walls::contract_wall(&s)?),
        // A record has no geometry to edit (docs/adr/0410); an opening is edited by its own command (docs/adr/0341).
        // A grid, column, stair or ramp by its own commands too (docs/adr/0343 §4).
        Shape::Record {}
        | Shape::Opening { .. }
        | Shape::Space { .. }
        | Shape::Grid { .. }
        | Shape::Column { .. }
        | Shape::Stair { .. }
        | Shape::Ramp { .. }
        | Shape::Beam { .. }
        | Shape::Roof { .. }
        | Shape::Railing { .. }
        | Shape::Tag { .. }
        | Shape::ViewMark { .. } => return None,
    })
}

/// A text's laid out lines (docs/adr/0182 §2), each one's first letter and the one past its last: what Satırlara
/// ayır reads its paragraphs' lines from (docs/adr/0325 §3).
pub fn text_lines(
    doc: &kentos_domain::Document,
    t: &kentos_commands::TextEntity,
) -> Vec<(usize, usize)> {
    text_layout(doc, t)
        .lines
        .iter()
        .map(|l| (l.start, l.end))
        .collect()
}

/// Physical baseline offsets and depth, including tab pieces of the same row.
pub fn text_layout(
    doc: &kentos_domain::Document,
    t: &kentos_commands::TextEntity,
) -> kentos_geometry_core::text::paragraph::Layout {
    let s = shape(&Entity::Text(t.clone()));
    let font = drawing_font(doc.settings().drawing_font);
    kentos_geometry_core::entity::TextPlace::of(&s)
        .map(|p| p.layout(font))
        .unwrap_or(kentos_geometry_core::text::paragraph::Layout {
            lines: Vec::new(),
            width: 0.,
            pitch: 0.,
            depth: 0,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entity(json: &str) -> Entity {
        serde_json::from_str(json).expect("an object")
    }

    /// Every kind to the core's shape and back is the same object, bit for
    /// bit; a shape of another kind is refused.
    #[test]
    fn every_kind_goes_to_the_core_and_back_unchanged() {
        let objects = [
            r#"{"kind":"point","id":1,"layerId":"a","attrs":{"Ad":"P1"},"label":"P1","p":{"x":486512.34,"y":-0.0},"z":850.5}"#,
            r##"{"kind":"line","id":2,"layerId":"a","attrs":{},"color":"#E5484D","a":{"x":1,"y":2},"b":{"x":3,"y":4}}"##,
            r#"{"kind":"polyline","id":3,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0},{"x":4,"y":0}],"bulges":[0.5]}"#,
            r#"{"kind":"polygon","id":4,"layerId":"a","attrs":{"Ada":"104"},"symbol":"s","pts":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":4}],"holes":[{"pts":[{"x":1,"y":1},{"x":2,"y":1},{"x":2,"y":2}],"bulges":[0,0,-0.1]}]}"#,
            r#"{"kind":"circle","id":5,"layerId":"a","attrs":{},"c":{"x":1,"y":2},"r":3}"#,
            r#"{"kind":"arc","id":6,"layerId":"a","attrs":{},"c":{"x":1,"y":2},"r":3,"a0":0.5,"a1":2}"#,
            r#"{"kind":"ellipse","id":7,"layerId":"a","attrs":{},"c":{"x":1,"y":2},"major":{"x":10,"y":-3},"ratio":0.4,"t0":1,"t1":2}"#,
            r#"{"kind":"spline","id":8,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0},{"x":1,"y":1},{"x":2,"y":0}],"closed":true}"#,
            r#"{"kind":"xline","id":9,"layerId":"a","attrs":{},"p":{"x":1,"y":2},"dir":{"x":0.6,"y":0.8}}"#,
            r#"{"kind":"ray","id":10,"layerId":"a","attrs":{},"p":{"x":1,"y":2},"dir":{"x":-1,"y":0}}"#,
            r#"{"kind":"text","id":11,"layerId":"a","attrs":{},"p":{"x":1,"y":2},"text":"Ada 104","height":2,"rotation":-30}"#,
            r#"{"kind":"dimension","id":12,"layerId":"a","attrs":{},"a":{"x":0,"y":0},"b":{"x":3,"y":4},"offset":-2,"height":0.5,"text":"12,5 m","style":"linear","angle":90}"#,
            r#"{"kind":"hatch","id":13,"layerId":"a","attrs":{},"ring":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":4}],"holes":[[{"x":1,"y":1},{"x":2,"y":1},{"x":2,"y":2}]],"pattern":{"type":"cross","angle":30,"spacing":0.5}}"#,
            r#"{"kind":"hatch","id":16,"layerId":"a","attrs":{},"ring":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":4}],"pattern":{"type":"pattern","angle":15,"spacing":1,"name":"ANSI33","scale":0.5,"lines":[{"angle":45,"origin":[0,0],"offset":[0,6.35]},{"angle":45,"origin":[4.490128,0],"offset":[0,6.35],"dashes":[3.175,-1.5875]}]},"assoc":{"outer":"0192a3b4-c5d6-7e8f-9012-3456789abcde","islands":["0192a3b4-c5d6-7e8f-9012-3456789abcdf"],"seed":{"x":1,"y":0.5}}}"#,
            r##"{"kind":"hatch","id":17,"layerId":"a","attrs":{},"ring":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":4}],"pattern":{"type":"gradient","angle":90,"spacing":1,"gradient":{"shape":"spherical","inverted":true,"color2":"#FFFFFF"}}}"##,
        ];
        for text in objects {
            let e = entity(text);
            let again = with_shape(&e, shape(&e)).expect("the same kind");
            assert_eq!(
                serde_json::to_string(&again).unwrap(),
                serde_json::to_string(&e).unwrap(),
                "{text}"
            );
        }
        let point = entity(objects[0]);
        assert_eq!(
            with_shape(&point, shape(&entity(objects[1]))),
            None,
            "a line is not a point"
        );
        // −0 is carried over as −0.
        let Some(Entity::Point(p)) = with_shape(&point, shape(&point)) else {
            panic!("a point");
        };
        assert!(p.p.y == 0.0 && p.p.y.is_sign_negative());
    }

    /// A plane's Z and a curve's points' Zs (docs/adr/9407 decision 18) to the core and back, −0 as −0. A shape the
    /// operation left in plan leaves the object's own (a curve's while its points are as many, the line's rule); a
    /// plane's Z the shape gives is written.
    #[test]
    fn a_planes_z_and_a_curves_zs_go_to_the_core_and_back() {
        let objects = [
            r#"{"kind":"circle","id":1,"layerId":"a","attrs":{},"c":{"x":486512.34,"y":4412334.5},"r":2.5,"z":1043.25}"#,
            r#"{"kind":"arc","id":2,"layerId":"a","attrs":{},"c":{"x":1,"y":2},"r":3,"a0":0.5,"a1":2,"z":-0.0}"#,
            r#"{"kind":"ellipse","id":3,"layerId":"a","attrs":{},"c":{"x":1,"y":2},"major":{"x":3,"y":0},"ratio":0.5,"t0":0,"t1":1,"z":1043.25}"#,
            r#"{"kind":"text","id":4,"layerId":"a","attrs":{},"p":{"x":1,"y":2},"text":"Kot","height":2,"rotation":0,"z":1043.25}"#,
            r#"{"kind":"hatch","id":5,"layerId":"a","attrs":{},"ring":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":4}],"pattern":{"type":"cross","angle":30,"spacing":0.5},"z":1043.25}"#,
            r#"{"kind":"leader","id":6,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0},{"x":4,"y":3}],"height":2.5,"rotation":0,"z":1043.25}"#,
            r#"{"kind":"spline","id":7,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0,"z":1043.25},{"x":1,"y":1,"z":null},{"x":2,"y":0,"z":1044}],"closed":false}"#,
            r#"{"kind":"nurbs","id":8,"layerId":"a","attrs":{},"degree":2,"ctrl":[{"x":0,"y":0,"z":1},{"x":1,"y":2,"z":2},{"x":3,"y":0,"z":3}],"knots":[0,0,0,1,1,1],"closed":false,"periodic":false,"fit":[{"x":0,"y":0,"z":1},{"x":3,"y":0,"z":null}]}"#,
        ];
        let json = |e: &Entity| serde_json::to_string(e).unwrap();
        for text in objects {
            let e = entity(text);
            let again = with_shape(&e, shape(&e)).expect("the same kind");
            assert_eq!(json(&again), json(&e), "{text}");
            let mut plan = e.clone();
            match &mut plan {
                Entity::Spline(s) => s.zs = None,
                Entity::Nurbs(n) => (n.zs, n.fit_zs) = (None, None),
                other => *other.plane_z_mut().expect("a plane") = None,
            }
            let kept = with_shape(&e, shape(&plan)).expect("the same kind");
            assert_eq!(json(&kept), json(&e), "{text}: in plan");
            if let Some(z) = plan.plane_z_mut() {
                *z = Some(7.5);
                let other = with_shape(&e, shape(&plan)).expect("the same kind");
                assert_eq!(other.plane_z(), Some(7.5), "{text}: another");
            }
        }
    }

    /// Every kind's geometry as the edit command takes it, written back
    /// onto its object, is that object (Esnet writes dimensions and
    /// hatches too); a name the contract does not know is no geometry.
    #[test]
    fn every_kind_is_written_as_the_core_gives_it() {
        let objects = [
            r#"{"kind":"point","id":1,"layerId":"a","attrs":{},"p":{"x":486512.34,"y":-0.0},"z":850.5}"#,
            r#"{"kind":"polyline","id":3,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0},{"x":4,"y":0}],"bulges":[0.5]}"#,
            r#"{"kind":"polygon","id":4,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":4}],"holes":[{"pts":[{"x":1,"y":1},{"x":2,"y":1},{"x":2,"y":2}],"bulges":[0,0,-0.1]}]}"#,
            r#"{"kind":"arc","id":6,"layerId":"a","attrs":{},"c":{"x":1,"y":2},"r":3,"a0":0.5,"a1":2}"#,
            r#"{"kind":"text","id":11,"layerId":"a","attrs":{},"p":{"x":1,"y":2},"text":"Ada 104","height":2,"rotation":-30}"#,
            r#"{"kind":"dimension","id":12,"layerId":"a","attrs":{},"a":{"x":0,"y":0},"b":{"x":3,"y":4},"offset":-2,"height":0.5,"text":"12,5 m","style":"linear","angle":90}"#,
            r#"{"kind":"dimension","id":14,"layerId":"a","attrs":{},"a":{"x":0,"y":0},"b":{"x":3,"y":4},"offset":2,"height":0.5,"style":"angular","c":{"x":1,"y":1}}"#,
            r#"{"kind":"hatch","id":13,"layerId":"a","attrs":{},"ring":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":4}],"holes":[[{"x":1,"y":1},{"x":2,"y":1},{"x":2,"y":2}]],"pattern":{"type":"cross","angle":30,"spacing":0.5}}"#,
            r#"{"kind":"leader","id":15,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0},{"x":4,"y":3},{"x":9,"y":3}],"text":"Ø150 PVC","height":2,"rotation":-15,"arrow":"open","mask":true}"#,
            r#"{"kind":"leader","id":16,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0},{"x":4,"y":3}],"height":2.5,"rotation":0}"#,
            // A plane's Z and a curve's points' Zs (docs/adr/9407 decision 18), −0 as −0.
            r#"{"kind":"circle","id":17,"layerId":"a","attrs":{},"c":{"x":486512.34,"y":4412334.5},"r":2.5,"z":1043.25}"#,
            r#"{"kind":"arc","id":18,"layerId":"a","attrs":{},"c":{"x":1,"y":2},"r":3,"a0":0.5,"a1":2,"z":-0.0}"#,
            r#"{"kind":"ellipse","id":19,"layerId":"a","attrs":{},"c":{"x":1,"y":2},"major":{"x":3,"y":0},"ratio":0.5,"t0":0,"t1":1,"z":1043.25}"#,
            r#"{"kind":"text","id":20,"layerId":"a","attrs":{},"p":{"x":1,"y":2},"text":"Kot","height":2,"rotation":0,"z":1043.25}"#,
            r#"{"kind":"hatch","id":21,"layerId":"a","attrs":{},"ring":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":4}],"pattern":{"type":"cross","angle":30,"spacing":0.5},"z":1043.25}"#,
            r#"{"kind":"leader","id":22,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0},{"x":4,"y":3}],"height":2.5,"rotation":0,"z":1043.25}"#,
            r#"{"kind":"spline","id":23,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0,"z":1043.25},{"x":1,"y":1,"z":null},{"x":2,"y":0,"z":1044}],"closed":false}"#,
            r#"{"kind":"nurbs","id":24,"layerId":"a","attrs":{},"degree":2,"ctrl":[{"x":0,"y":0,"z":1},{"x":1,"y":2,"z":2},{"x":3,"y":0,"z":3}],"knots":[0,0,0,1,1,1],"closed":false,"periodic":false,"fit":[{"x":0,"y":0,"z":1},{"x":3,"y":0,"z":null}]}"#,
        ];
        for text in objects {
            let e = entity(text);
            let g = edit_geometry(shape(&e)).expect("a geometry");
            assert_eq!(
                serde_json::to_string(&entity_of(&g, e.base().clone())).unwrap(),
                serde_json::to_string(&e).unwrap(),
                "{text}"
            );
        }
        let odd = Shape::Hatch {
            ring: vec![Vec2::new(0.0, 0.0); 3],
            holes: None,
            pattern: Box::new(HatchPattern::user("dots", 0.0, 1.0)),
            assoc: None,
            boundary: None,
            z: None,
        };
        assert_eq!(edit_geometry(odd), None);
    }

    /// A multi-part area (docs/adr/0143) to the core and back, and through
    /// the edit command's geometry, is itself: every part, its arcs and
    /// holes; a move keeps each vertex's elevation, a part's and its holes'.
    #[test]
    fn a_multi_part_area_goes_to_the_core_and_back_with_its_elevations() {
        let text = r#"{"kind":"polygon","id":4,"layerId":"a","attrs":{"Ada":"104"},"pts":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":4}],"zs":[1,null,3],"parts":[{"pts":[{"x":10,"y":0},{"x":14,"y":0},{"x":14,"y":4},{"x":10,"y":4}],"bulges":[0,0.5,0,0],"holes":[{"pts":[{"x":11,"y":1},{"x":12,"y":1},{"x":12,"y":2}],"zs":[7,8,null]}],"zs":[4,5,6,-0.0]}]}"#;
        let e = entity(text);
        let again = with_shape(&e, shape(&e)).expect("the same kind");
        assert_eq!(
            serde_json::to_string(&again).unwrap(),
            serde_json::to_string(&e).unwrap()
        );
        // Moved 100 m east: every elevation stays with its vertex.
        let moved = kentos_geometry_core::ops::transform::transform_shape(
            &shape(&e),
            &kentos_geometry_core::geom::affine::translation(100.0, 0.0),
        );
        let Some(Entity::Polygon(p)) = with_shape(&e, moved) else {
            panic!("an area");
        };
        let part = &p.parts.as_ref().expect("parts")[0];
        assert_eq!(part.pts[0].x, 110.0);
        assert_eq!(
            part.zs,
            Some(vec![Some(4.0), Some(5.0), Some(6.0), Some(-0.0)])
        );
        assert_eq!(
            part.holes.as_ref().expect("a hole")[0].zs,
            Some(vec![Some(7.0), Some(8.0), None])
        );
        assert_eq!(p.zs, Some(vec![Some(1.0), None, Some(3.0)]));
        // Through the edit command's geometry: the parts come along, their elevations as the geometry says.
        let g = edit_geometry(shape(&e)).expect("a geometry");
        let EntityGeometry::Polygon {
            parts: Some(parts), ..
        } = &g
        else {
            panic!("{g:?}");
        };
        assert_eq!(parts.len(), 1);
        let written = entity_of(&g, e.base().clone());
        let Entity::Polygon(w) = written else {
            panic!()
        };
        assert_eq!(w.parts.as_ref().map(Vec::len), Some(1));
        assert_eq!(
            w.parts.as_ref().unwrap()[0].pts,
            p.parts.as_ref().unwrap()[0]
                .pts
                .iter()
                .map(|q| Point {
                    x: q.x - 100.0,
                    y: q.y
                })
                .collect::<Vec<_>>()
        );
    }
}
