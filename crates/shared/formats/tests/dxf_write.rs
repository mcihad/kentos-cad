//! The DXF writer through this crate's own reader: every kind written and
//! read back is the same object (TM coordinates bit for bit, labels,
//! attributes, symbols, colours, holes, exact arc angles and hatch
//! patterns), layers keep their colour, line type, weight, visibility and
//! lock, and the file has what a DXF reader needs of a 2000+ drawing (unique
//! handles below the seed, owners, the tables, blocks and objects).
#![cfg(feature = "dxf")]

use std::collections::{BTreeMap, HashSet};

use kentos_contracts::{
    ArcEntity, BlockDefinition, BlockId, CircleEntity, ConstructionEntity, DimensionEntity,
    DimensionStyle, DrawingUnit, DxfReadOptions, DxfWriteInput, DxfWriteLayer, EllipseEntity,
    Entity, EntityBase, ExportReport, HatchEntity, HatchPattern, HatchPatternType, ImportResult,
    InsertEntity, LineEntity, LineType, NurbsEntity, PathEntity, PointEntity, RingGeometry,
    SplineEntity, TextEntity, Vec2,
};
use kentos_formats::dxf;
use kentos_formats::math::{atan2, cos, sin};

// The tests by topic.
#[path = "dxf_write/annotations.rs"]
mod annotations;
#[path = "dxf_write/blocks.rs"]
mod blocks;
#[path = "dxf_write/elevations.rs"]
mod elevations;
#[path = "dxf_write/looks.rs"]
mod looks;
#[path = "dxf_write/native.rs"]
mod native;
#[path = "dxf_write/objects.rs"]
mod objects;
#[path = "dxf_write/planes.rs"]
mod planes;

const Y0: f64 = 452_345.123;
const X0: f64 = 4_412_345.678;

/// The report's notes but the one each table, dimension and leader gets of how it was written (docs/adr/0327 §6).
fn other_notes(r: &ExportReport) -> Vec<&kentos_contracts::ReportItem> {
    r.notes
        .iter()
        .filter(|n| !n.reason.contains(" yazıldı, KentOS verisi"))
        .collect()
}

fn v(x: f64, y: f64) -> Vec2 {
    Vec2 { x, y }
}

/// A point at TM coordinates, `dy` metres east and `dx` north of the sheet corner.
fn tm(dy: f64, dx: f64) -> Vec2 {
    v(Y0 + dy, X0 + dx)
}

fn base(layer: &str) -> EntityBase {
    EntityBase {
        look: Default::default(),
        id: 0,
        layer_id: layer.into(),
        color: None,
        attrs: BTreeMap::new(),
        label: None,
        symbol: None,
        line_weight: None,
        label_pins: Vec::new(),
        attachments: Vec::new(),
    }
}

fn with(layer: &str, f: impl FnOnce(&mut EntityBase)) -> EntityBase {
    let mut b = base(layer);
    f(&mut b);
    b
}

fn layer(
    id: &str,
    name: &str,
    path: &[&str],
    color: &str,
    line_type: LineType,
    weight: f64,
) -> DxfWriteLayer {
    DxfWriteLayer {
        line_pattern: None,
        frozen: None,
        plot: None,
        id: id.into(),
        name: name.into(),
        path: path.iter().map(|s| s.to_string()).collect(),
        color: color.into(),
        visible: true,
        locked: false,
        line_type,
        line_weight: weight,
    }
}

fn layers() -> Vec<DxfWriteLayer> {
    vec![
        layer(
            "parsel",
            "Parsel sınırı",
            &["Kadastro"],
            "fg-dim",
            LineType::Continuous,
            0.18,
        ),
        layer(
            "yapi",
            "Yapı",
            &["Kadastro"],
            "#7FB2E5",
            LineType::Continuous,
            0.25,
        ),
        layer(
            "yol",
            "Yol ekseni",
            &["Ulaşım"],
            "#e06c75",
            LineType::Dashdot,
            0.13,
        ),
        DxfWriteLayer {
            visible: false,
            locked: true,
            ..layer(
                "kot",
                "Kot noktaları",
                &["Topografya"],
                "ink",
                LineType::Dotted,
                0.35,
            )
        },
        layer("yazi", "Yazılar", &["Pafta"], "fg", LineType::Dashed, 0.5),
    ]
}

/// One or more objects of every kind (the dimension apart), at TM coordinates with awkward values.
fn objects() -> Vec<Entity> {
    let third = 1.0 / 3.0;
    let dir = (cos(0.3), sin(0.3));
    vec![
        Entity::Point(PointEntity {
            base: with("kot", |b| {
                b.label = Some("P1".into());
                b.attrs.insert("Ad".into(), "P1".into());
                b.attrs.insert("Kod".into(), "KS ^ çınar".into());
            }),
            p: tm(0.1 + 0.2, third),
            z: Some(0.0),
            parts: None,
        }),
        Entity::Point(PointEntity {
            base: base("kot"),
            p: tm(10.0, 20.0),
            z: Some(105.2),
            parts: None,
        }),
        Entity::Point(PointEntity {
            base: base("kot"),
            p: tm(-1e-7, 2.5),
            z: None,
            parts: None,
        }),
        Entity::Line(LineEntity {
            ma: None,
            mb: None,
            base: with("parsel", |b| b.color = Some("#FF0000".into())),
            a: tm(0.0, 0.0),
            b: tm(12.345678, -0.001),
            za: None,
            zb: None,
        }),
        Entity::Polyline(PathEntity {
            space_separator: None,
            ms: None,
            base: with("yol", |b| b.color = Some("fg".into())),
            pts: vec![tm(0.0, 0.0), tm(10.0, 0.0), tm(10.0, 10.0), tm(0.0, 0.0)],
            bulges: Some(vec![0.0, 0.4142135623730951, 0.0]),
            holes: None,
            zs: None,
            parts: None,
            closed: false,
            widths: None,
        }),
        Entity::Polyline(PathEntity {
            space_separator: None,
            ms: None,
            base: base("yol"),
            pts: vec![tm(0.0, 5.0), tm(3.0, 7.0)],
            bulges: None,
            holes: None,
            zs: None,
            parts: None,
            closed: false,
            widths: None,
        }),
        Entity::Polygon(PathEntity {
            space_separator: None,
            ms: None,
            base: with("parsel", |b| {
                b.label = Some("123".into());
                b.attrs.insert("Ada".into(), "45".into());
                b.attrs.insert("Parsel".into(), "123".into());
                b.attrs.insert("Tapu alanı".into(), "1234.56".into());
                b.symbol = Some("mpyy.konut".into());
            }),
            pts: vec![tm(0.0, 0.0), tm(40.0, 0.0), tm(40.0, 30.0), tm(0.0, 30.0)],
            bulges: Some(vec![0.0, -0.25, 0.0, 0.0]),
            holes: Some(vec![
                RingGeometry {
                    pts: vec![tm(5.0, 5.0), tm(10.0, 5.0), tm(10.0, 10.0), tm(5.0, 10.0)],
                    bulges: None,
                    zs: None,
                },
                RingGeometry {
                    pts: vec![tm(20.0, 20.0), tm(25.0, 20.0)],
                    bulges: Some(vec![1.0, 1.0]),
                    zs: None,
                },
            ]),
            zs: None,
            parts: None,
            closed: false,
            widths: None,
        }),
        Entity::Polygon(PathEntity {
            space_separator: None,
            ms: None,
            base: with("yapi", |b| b.color = Some("#7fb2e5".into())),
            pts: vec![tm(50.0, 0.0), tm(60.0, 0.0), tm(55.0, 8.0)],
            bulges: None,
            holes: None,
            zs: None,
            parts: None,
            closed: false,
            widths: None,
        }),
        Entity::Circle(CircleEntity {
            base: base("parsel"),
            c: tm(100.0, 100.0),
            r: 2.5 + third,
            z: None,
        }),
        Entity::Arc(ArcEntity {
            base: base("parsel"),
            c: tm(-20.0, 15.0),
            r: 7.25,
            a0: atan2(3.0, 4.0),
            a1: 2.5,
            z: None,
        }),
        Entity::Arc(ArcEntity {
            base: base("parsel"),
            c: tm(-20.0, -15.0),
            r: 1.0,
            a0: 30.0 * std::f64::consts::PI / 180.0,
            a1: 0.0,
            z: None,
        }),
        Entity::Ellipse(EllipseEntity {
            base: base("yapi"),
            c: tm(70.0, 70.0),
            major: v(30.5, -12.25),
            ratio: 0.4,
            t0: 0.5,
            t1: 4.0,
            z: None,
        }),
        Entity::Ellipse(EllipseEntity {
            base: base("yapi"),
            c: tm(90.0, 70.0),
            major: v(0.0, 3.0),
            ratio: third,
            t0: 0.0,
            t1: 0.0,
            z: None,
        }),
        Entity::Spline(SplineEntity {
            base: with("yol", |b| {
                b.attrs
                    .insert("Ad".into(), "dere".into())
                    .map_or((), |_| ())
            }),
            pts: vec![
                tm(0.0, 0.0),
                tm(10.0, 2.0),
                tm(12.0, 15.0),
                tm(40.0, 16.0),
                tm(41.0, 0.1 + 0.2),
            ],
            closed: false,
            zs: None,
        }),
        Entity::Spline(SplineEntity {
            base: base("yol"),
            pts: vec![
                tm(0.0, 50.0),
                tm(10.0, 52.0),
                tm(12.0, 65.0),
                tm(-3.0, 60.0),
            ],
            closed: true,
            zs: None,
        }),
        // NURBS curves as they are (docs/adr/0259 §4): a rational quarter circle with its fit points,
        // end tangents and tolerance, and a closed periodic cubic.
        Entity::Nurbs(NurbsEntity {
            base: base("yol"),
            degree: 2,
            ctrl: vec![tm(20.0, 0.0), tm(20.0, 10.0), tm(10.0, 10.0)],
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            weights: Some(vec![1.0, std::f64::consts::FRAC_1_SQRT_2, 1.0]),
            closed: false,
            periodic: false,
            fit: Some(vec![tm(20.0, 0.0), tm(10.0, 10.0)]),
            tangents: Some([Some(v(0.0, 1.0)), None]),
            fit_tolerance: Some(1e-10),
            zs: None,
            fit_zs: None,
        }),
        Entity::Nurbs(NurbsEntity {
            base: base("yol"),
            degree: 3,
            ctrl: vec![
                tm(30.0, 0.0),
                tm(40.0, 0.0),
                tm(40.0, 10.0),
                tm(30.0, 10.0),
                tm(30.0, 0.0),
                tm(40.0, 0.0),
                tm(40.0, 10.0),
            ],
            knots: (0..11).map(f64::from).collect(),
            weights: None,
            closed: true,
            periodic: true,
            fit: None,
            tangents: None,
            fit_tolerance: None,
            zs: None,
            fit_zs: None,
        }),
        Entity::Xline(ConstructionEntity {
            base: base("yol"),
            p: tm(1.0, 2.0),
            dir: v(dir.0, dir.1),
        }),
        Entity::Ray(ConstructionEntity {
            base: base("yol"),
            p: tm(3.0, 4.0),
            dir: v(0.0, -1.0),
        }),
        Entity::Text(TextEntity {
            annotative: None,
            base: with("yazi", |b| b.color = Some("ink".into())),
            p: tm(5.0, 5.0),
            text: "Ada 12 / Parsel 3 çğıöşüİ ^ %%d 100%".into(),
            height: 2.5,
            rotation: 33.3,
            align: None,
            width_factor: None,
            mask: false,
            label_of: None,
            label_scale: None,
            paragraph: Default::default(),
            face: Default::default(),
            path: None,
            z: None,
        }),
        Entity::Text(TextEntity {
            annotative: None,
            base: base("yazi"),
            p: tm(6.0, 6.0),
            text: " boşluklu ".into(),
            height: third,
            rotation: 0.0,
            align: None,
            width_factor: None,
            mask: false,
            label_of: None,
            label_scale: None,
            paragraph: Default::default(),
            face: Default::default(),
            path: None,
            z: None,
        }),
        Entity::Hatch(HatchEntity {
            boundary: None,
            base: base("yapi"),
            ring: vec![tm(0.0, 0.0), tm(40.0, 0.0), tm(40.0, 30.0), tm(0.0, 30.0)],
            holes: Some(vec![
                vec![tm(20.0, 20.0), tm(25.0, 20.0), tm(25.0, 25.0)],
                vec![tm(5.0, 5.0), tm(10.0, 5.0), tm(10.0, 10.0), tm(5.0, 10.0)],
            ]),
            pattern: Box::new(HatchPattern::user(HatchPatternType::Cross, 30.0, 2.0)),
            assoc: None,
            annotative: None,
            z: None,
        }),
        Entity::Hatch(HatchEntity {
            boundary: None,
            base: base("yapi"),
            ring: vec![tm(50.0, 0.0), tm(60.0, 0.0), tm(55.0, 8.0)],
            holes: None,
            pattern: Box::new(HatchPattern::user(HatchPatternType::Lines, 37.5, 0.75)),
            assoc: None,
            annotative: None,
            z: None,
        }),
        Entity::Hatch(HatchEntity {
            boundary: None,
            base: base("yapi"),
            ring: vec![tm(70.0, 0.0), tm(80.0, 0.0), tm(75.0, 8.0)],
            holes: None,
            pattern: Box::new(HatchPattern::user(HatchPatternType::Solid, 12.0, 3.0)),
            assoc: None,
            annotative: None,
            z: None,
        }),
        Entity::Hatch(HatchEntity {
            boundary: None,
            base: base("yapi"),
            ring: vec![tm(90.0, 0.0), tm(100.0, 0.0), tm(95.0, 8.0)],
            holes: None,
            pattern: Box::new(HatchPattern::user(HatchPatternType::Lines, 0.0, 1.0)),
            assoc: None,
            annotative: None,
            z: None,
        }),
    ]
    .into_iter()
    .chain(dimensions())
    .collect()
}

/// A dimension of every style at TM coordinates (one without a style, two linear, with and without an angle).
fn dimensions() -> Vec<Entity> {
    let dim = |id: u32, style, a, b, offset, angle, c, text: Option<&str>| {
        Entity::Dimension(Box::new(DimensionEntity {
            annotative: None,
            text_shift: None,
            breaks: Vec::new(),
            base: with("yazi", |b| {
                b.id = id;
                if id == 101 {
                    b.label = Some("Ö1".into());
                    b.attrs.insert("Not".into(), "yol ölçüsü".into());
                    b.color = Some("#7fb2e5".into());
                }
            }),
            a,
            b,
            offset,
            height: 0.75,
            text: text.map(str::to_string),
            style,
            angle,
            c,
            mask: false,
            za: None,
            zb: None,
            refs: None,
            look: Default::default(),
            level: None,
        }))
    };
    vec![
        dim(
            100,
            None,
            tm(0.0, 0.0),
            tm(10.0, 0.0),
            2.0,
            None,
            None,
            None,
        ),
        dim(
            101,
            Some(DimensionStyle::Aligned),
            tm(0.3, 20.1),
            tm(12.7, 27.9),
            -1.5,
            None,
            None,
            Some("yol {kenar} \\ 45%%d ^"),
        ),
        dim(
            102,
            Some(DimensionStyle::Linear),
            tm(20.0, 0.0),
            tm(31.25, 7.5),
            3.0,
            Some(90.0),
            None,
            None,
        ),
        dim(
            103,
            Some(DimensionStyle::Linear),
            tm(20.0, 10.0),
            tm(31.25, 17.5),
            2.5,
            None,
            None,
            None,
        ),
        dim(
            104,
            Some(DimensionStyle::Angular),
            tm(45.0, 0.0),
            tm(40.0, 6.0),
            4.5,
            None,
            Some(tm(40.0, 0.0)),
            None,
        ),
        dim(
            105,
            Some(DimensionStyle::Radius),
            tm(60.0, 0.0),
            tm(62.5, 1.75),
            1.0,
            None,
            None,
            None,
        ),
        dim(
            106,
            Some(DimensionStyle::Diameter),
            tm(70.0, 0.0),
            tm(71.2, 3.3),
            0.0,
            None,
            None,
            Some("Ø 7,00"),
        ),
    ]
}

/// The value every dimension without a text of its own shows (the app formats it).
fn shown(id: u32) -> String {
    format!("{}.500", id - 90)
}

fn input(entities: Vec<Entity>) -> DxfWriteInput {
    let dimension_values = entities
        .iter()
        .filter_map(|e| match e {
            Entity::Dimension(d) if d.text.is_none() => Some((d.base.id, shown(d.base.id))),
            _ => None,
        })
        .collect();
    DxfWriteInput {
        allow_polyline_loss: false,
        layouts: Vec::new(),
        wall_detail: None,
        cut_height: None,
        uids: Default::default(),
        annotations: Default::default(),
        notes: Vec::new(),
        line_type_scale: None,
        pictures: Default::default(),
        views: Vec::new(),
        line_types: Vec::new(),
        entities,
        layers: layers(),
        scale: 1000.0,
        length_decimals: 3,
        grads: true,
        dimension_values,
        blocks: Vec::new(),
        unit: None,
        text_styles: Vec::new(),
        dimension_styles: Vec::new(),
        table_styles: Vec::new(),
    }
}

fn write(input: &DxfWriteInput) -> (String, ExportReport) {
    let (bytes, report) = dxf::write(input);
    (String::from_utf8(bytes).expect("UTF-8"), report)
}

fn read(text: &str) -> ImportResult {
    dxf::read(text.as_bytes(), &DxfReadOptions::default()).unwrap_or_else(|e| panic!("{e}"))
}

/// What the reader should give back for `e`: the same object, on the DXF layer (by name).
fn expected(e: &Entity, layer_of: &dyn Fn(&str) -> String) -> Entity {
    let mut e = e.clone();
    let b = e.base_mut();
    b.layer_id = layer_of(&b.layer_id);
    // The reader numbers nothing: the app gives imported objects their ids.
    b.id = 0;
    e
}

fn layer_name(id: &str) -> String {
    layers()
        .into_iter()
        .find(|l| l.id == id)
        .map(|l| l.name)
        .unwrap_or_default()
}

/// The group pairs of a file (code, value).
fn pairs(text: &str) -> Vec<(i32, &str)> {
    let lines: Vec<&str> = text.split("\r\n").collect();
    lines
        .chunks(2)
        .filter(|c| c.len() == 2)
        .map(|c| (c[0].trim().parse::<i32>().expect("group code"), c[1]))
        .collect()
}

/// The groups of each entity of a kind, in the order the file has them.
fn entities_of<'a>(p: &[(i32, &'a str)], kind: &str) -> Vec<Vec<(i32, &'a str)>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < p.len() {
        if p[i] == (0, kind) {
            let end = p[i + 1..]
                .iter()
                .position(|x| x.0 == 0)
                .map_or(p.len(), |k| i + 1 + k);
            out.push(p[i..end].to_vec());
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

fn group<'a>(e: &[(i32, &'a str)], code: i32) -> Option<&'a str> {
    e.iter().find(|x| x.0 == code).map(|x| x.1)
}

#[path = "support/frozen.rs"]
mod frozen;

/// Objects with elevations: lines, paths with a vertex without one, areas with holes, and paths with arcs.
fn elevated() -> Vec<Entity> {
    let third = 1.0 / 3.0;
    let square = || vec![tm(0.0, 0.0), tm(40.0, 0.0), tm(40.0, 30.0), tm(0.0, 30.0)];
    vec![
        // 0-2: a line with both ends, one with an end without, and one at 0 on purpose.
        Entity::Line(LineEntity {
            ma: None,
            mb: None,
            base: base("parsel"),
            a: tm(0.0, 0.0),
            b: tm(12.5, 3.25),
            za: Some(105.5 + third),
            zb: Some(-107.25),
        }),
        Entity::Line(LineEntity {
            ma: None,
            mb: None,
            base: base("parsel"),
            a: tm(1.0, 1.0),
            b: tm(2.0, 2.0),
            za: None,
            zb: Some(12.0),
        }),
        Entity::Line(LineEntity {
            ma: None,
            mb: None,
            base: base("parsel"),
            a: tm(3.0, 3.0),
            b: tm(4.0, 4.0),
            za: Some(0.0),
            zb: Some(0.0),
        }),
        // 3-4: a path whose second vertex has none, with the label and attributes DXF cannot hold; one at 0 on purpose.
        Entity::Polyline(PathEntity {
            space_separator: None,
            ms: None,
            base: with("yol", |b| {
                b.label = Some("Y1".into());
                b.attrs.insert("Ad".into(), "Cadde".into());
            }),
            pts: vec![tm(0.0, 0.0), tm(10.0, 0.0), tm(10.0, 10.0), tm(0.0, 10.0)],
            bulges: None,
            holes: None,
            zs: Some(vec![Some(10.0), None, Some(12.5 + third), Some(-3.0)]),
            parts: None,
            closed: false,
            widths: None,
        }),
        Entity::Polyline(PathEntity {
            space_separator: None,
            ms: None,
            base: base("yol"),
            pts: vec![tm(0.0, 5.0), tm(3.0, 7.0), tm(9.0, 9.0)],
            bulges: None,
            holes: None,
            zs: Some(vec![Some(0.0), Some(0.0), Some(0.0)]),
            parts: None,
            closed: false,
            widths: None,
        }),
        // 5: an area whose outline has a vertex without a height, with a hole that has them and one that has none.
        Entity::Polygon(PathEntity {
            space_separator: None,
            ms: None,
            base: with("parsel", |b| b.label = Some("123".into())),
            pts: square(),
            bulges: None,
            holes: Some(vec![
                RingGeometry {
                    pts: vec![tm(5.0, 5.0), tm(10.0, 5.0), tm(10.0, 10.0), tm(5.0, 10.0)],
                    bulges: None,
                    zs: Some(vec![Some(100.5), Some(100.5), Some(101.5), Some(101.5)]),
                },
                RingGeometry {
                    pts: vec![tm(20.0, 20.0), tm(25.0, 20.0), tm(25.0, 25.0)],
                    bulges: None,
                    zs: None,
                },
            ]),
            zs: Some(vec![Some(100.0), Some(101.0), None, Some(103.0)]),
            parts: None,
            closed: false,
            widths: None,
        }),
        // 6-7: arcs at one height (a LWPOLYLINE holds one), at 0 on purpose.
        Entity::Polyline(PathEntity {
            space_separator: None,
            ms: None,
            base: base("yol"),
            pts: vec![tm(0.0, 20.0), tm(10.0, 20.0), tm(10.0, 30.0)],
            bulges: Some(vec![0.5, 0.0]),
            holes: None,
            zs: Some(vec![Some(250.5); 3]),
            parts: None,
            closed: false,
            widths: None,
        }),
        Entity::Polygon(PathEntity {
            space_separator: None,
            ms: None,
            base: base("yapi"),
            pts: vec![tm(50.0, 0.0), tm(60.0, 0.0), tm(55.0, 8.0)],
            bulges: Some(vec![0.0, -0.25, 0.0]),
            holes: None,
            zs: Some(vec![Some(0.0); 3]),
            parts: None,
            closed: false,
            widths: None,
        }),
        // 8: arcs at several heights: DXF has no 3D polyline with arcs.
        Entity::Polyline(PathEntity {
            space_separator: None,
            ms: None,
            base: base("yol"),
            pts: vec![tm(0.0, 40.0), tm(10.0, 40.0), tm(10.0, 50.0)],
            bulges: Some(vec![1.0, 0.0]),
            holes: None,
            zs: Some(vec![Some(1.0), Some(2.0), Some(3.0)]),
            parts: None,
            closed: false,
            widths: None,
        }),
    ]
}

// ── Blocks (docs/adr/0144 §5) ───────────────────────────────────────────

fn block_id(n: u8) -> BlockId {
    let mut b = [0u8; 16];
    b[0] = 0x01;
    b[15] = n;
    BlockId(b)
}

fn insert(layer: &str, block: u8, p: Vec2, scale: f64, rotation: f64, mirror: bool) -> Entity {
    Entity::Insert(InsertEntity {
        arch: Default::default(),
        clipping: None,
        parameters: Default::default(),
        attribute_places: Default::default(),
        base: base(layer),
        block: block_id(block),
        p,
        scale,
        y_scale: None,
        rotation,
        mirror,
        annotative: None,
        z: None,
    })
}

fn definition(n: u8, name: &str, base_point: Vec2, entities: Vec<Entity>) -> BlockDefinition {
    BlockDefinition {
        dynamic: None,
        xref: None,
        card: None,
        id: block_id(n),
        name: name.into(),
        base: base_point,
        entities: entities
            .into_iter()
            .zip(1..)
            .map(|(mut e, k)| {
                e.base_mut().id = k;
                e
            })
            .collect(),
        units: None,
        attributes: Vec::new(),
        description: None,
    }
}

/// A street light: “Direk” holds a pole, a hatched base with a hole and a
/// “Lamba”, which holds a coloured bulb and a line on the Yapı layer; an
/// unused block; the drawing's two inserts of Direk (one turned by a turn
/// degrees cannot hold exactly, mirrored, scaled, coloured, with an
/// attribute) and one of a block the export does not have.
fn lights() -> DxfWriteInput {
    let bulb = Entity::Circle(CircleEntity {
        base: with("", |b| b.color = Some("#F5D90A".into())),
        c: v(0.0, 0.0),
        r: 0.4,
        z: None,
    });
    let arm = Entity::Line(LineEntity {
        ma: None,
        mb: None,
        base: base("yapi"),
        a: v(-0.5, 0.0),
        b: v(0.5, 0.0),
        za: None,
        zb: None,
    });
    let pole = Entity::Line(LineEntity {
        ma: None,
        mb: None,
        base: base(""),
        a: v(1.0, 2.0),
        b: v(1.0, 8.0),
        za: None,
        zb: None,
    });
    let foot = Entity::Polygon(PathEntity {
        space_separator: None,
        ms: None,
        base: base(""),
        pts: vec![v(0.0, 1.0), v(2.0, 1.0), v(2.0, 3.0), v(0.0, 3.0)],
        bulges: None,
        holes: Some(vec![RingGeometry {
            pts: vec![v(0.5, 1.5), v(1.5, 1.5), v(1.5, 2.5)],
            bulges: None,
            zs: None,
        }]),
        zs: None,
        parts: None,
        closed: false,
        widths: None,
    });
    let mut first = insert("yapi", 1, tm(10.0, 20.0), 2.5, 0.1, true);
    first.base_mut().color = Some("#E5484D".into());
    first.base_mut().attrs.insert("No".into(), "7".into());
    DxfWriteInput {
        allow_polyline_loss: false,
        layouts: Vec::new(),
        blocks: vec![
            definition(
                1,
                "Direk",
                v(1.0, 2.0),
                vec![
                    pole,
                    foot,
                    insert("", 2, v(1.0, 8.0), 1.0, std::f64::consts::FRAC_PI_2, false),
                ],
            ),
            definition(2, "Lamba", v(0.0, 0.0), vec![bulb, arm]),
            definition(3, "Kullanılmayan", v(0.0, 0.0), vec![pole_like()]),
        ],
        ..input(vec![
            first,
            insert("parsel", 1, tm(30.0, 20.0), 1.0, 0.0, false),
            insert("parsel", 9, tm(40.0, 20.0), 1.0, 0.0, false),
        ])
    }
}

fn pole_like() -> Entity {
    Entity::Point(PointEntity {
        base: base(""),
        p: v(0.0, 0.0),
        z: None,
        parts: None,
    })
}

/// A BLOCK of the file: its name, its record's handle, the groups of its objects.
type Block<'a> = (&'a str, &'a str, Vec<Vec<(i32, &'a str)>>);

/// Each BLOCK of the file, in its order.
fn blocks_of<'a>(p: &[(i32, &'a str)]) -> Vec<Block<'a>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < p.len() {
        if p[i] == (0, "BLOCK") {
            let head_end = p[i + 1..]
                .iter()
                .position(|x| x.0 == 0)
                .map_or(p.len(), |k| i + 1 + k);
            let head = &p[i..head_end];
            let (name, owner) = (group(head, 2).unwrap_or(""), group(head, 330).unwrap_or(""));
            let end = p[i..]
                .iter()
                .position(|x| *x == (0, "ENDBLK"))
                .map_or(p.len(), |k| i + k);
            let mut objects = Vec::new();
            let mut k = head_end;
            while k < end {
                let next = p[k + 1..end]
                    .iter()
                    .position(|x| x.0 == 0)
                    .map_or(end, |j| k + 1 + j);
                objects.push(p[k..next].to_vec());
                k = next;
            }
            out.push((name, owner, objects));
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

/// A writer fixture's input (`fixtures/formats/v1/dxf-write/<name>.input.json`).
fn fixture_input(name: &str) -> DxfWriteInput {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/formats/v1/dxf-write");
    let json = std::fs::read_to_string(dir.join(format!("{name}.input.json"))).expect("the input");
    dxf::input_from_json(&json).expect("the writer reads it")
}

/// The blocks' fixture's input (`fixtures/formats/v1/dxf-write/blocks.input.json`).
fn blocks_input() -> DxfWriteInput {
    fixture_input("blocks")
}

/// A writer fixture written: its bytes are the committed `<name>.dxf`
/// (`KENTOS_WRITE_DXF=1` rewrites it; read the difference first); its report.
fn written_as_committed(name: &str) -> ExportReport {
    let (bytes, report) = dxf::write(&fixture_input(name));
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/formats/v1/dxf-write")
        .join(format!("{name}.dxf"));
    if std::env::var_os("KENTOS_WRITE_DXF").is_some() {
        std::fs::write(&path, &bytes).expect("written");
    }
    assert!(
        String::from_utf8(bytes).expect("UTF-8")
            == std::fs::read_to_string(&path).expect("the committed file"),
        "the writer's bytes differ from {name}.dxf (KENTOS_WRITE_DXF=1 rewrites it; read the difference first)"
    );
    report
}

/// Whether two objects are the same, each number within a few float64 steps
/// of the other: a value ×1000 and ÷1000 again may land a step away.
fn same_within(a: &Entity, b: &Entity) -> bool {
    fn near(a: &serde_json::Value, b: &serde_json::Value) -> bool {
        use serde_json::Value;
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => {
                let (x, y) = (
                    x.as_f64().unwrap_or(f64::NAN),
                    y.as_f64().unwrap_or(f64::NAN),
                );
                (x - y).abs() <= 4.0 * f64::EPSILON * x.abs().max(y.abs())
            }
            (Value::Array(x), Value::Array(y)) => {
                x.len() == y.len() && x.iter().zip(y).all(|(x, y)| near(x, y))
            }
            (Value::Object(x), Value::Object(y)) => {
                x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| near(v, w)))
            }
            _ => a == b,
        }
    }
    near(
        &serde_json::to_value(a).expect("JSON"),
        &serde_json::to_value(b).expect("JSON"),
    )
}

/// The attributes of the inserts of the block named `name`, in the file's order.
fn insert_values<'a>(r: &'a ImportResult, name: &str) -> Vec<Vec<(&'a str, &'a str)>> {
    let id = r
        .blocks
        .iter()
        .find(|b| b.name == name)
        .map(|b| b.id)
        .expect("the block");
    r.entities
        .iter()
        .filter_map(|e| match e {
            Entity::Insert(i) if i.block == id => Some(
                i.base
                    .attrs
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect(),
            ),
            _ => None,
        })
        .collect()
}

/// Two JSON values the same, each number to a billionth (of 1 at least).
fn close_json(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    use serde_json::Value;
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (
                x.as_f64().unwrap_or(f64::NAN),
                y.as_f64().unwrap_or(f64::NAN),
            );
            (x - y).abs() <= 1e-9 * x.abs().max(y.abs()).max(1.0)
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(x, y)| close_json(x, y))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|w| close_json(v, w)))
        }
        _ => a == b,
    }
}
