//! What a command puts down lies at its source's Z there (docs/adr/9407 decision 19): Köşe yuvarla's arc lies in the
//! plane of two level lines and, between graded ones, is in plan and says so; Patlat's pieces of a block lie in its
//! insert's plane, a dimension with Zs raised by it and not said lost; Tara's hatch lies in its region's plane when the boundary has one; Böl's points on a curve with Zs
//! lie at the curve's Z there (decision 21). Kır's pieces of a NURBS curve keep its Zs, and a bounded Ötele's copy of
//! an ellipse lies in its plane (decision 23). TM coordinates, Z 1043.25.

use kentos_commands::{CallOp, DocumentSnapshotV1, Entity};
use kentos_domain::Document;
use kentos_native_application::{ExecutionContext, registry};
use serde_json::{Value, json};

const Z: f64 = 1043.25;
const X: f64 = 486_512.0;
const Y: f64 = 4_412_334.0;
const POST: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5501";

fn at(dx: f64, dy: f64) -> Value {
    json!({"x": X + dx, "y": Y + dy})
}

fn at_z(dx: f64, dy: f64, z: f64) -> Value {
    json!({"x": X + dx, "y": Y + dy, "z": z})
}

fn line(id: u32, a: Value, b: Value) -> Value {
    json!({"kind":"line","id":id,"layerId":"cizim","attrs":{},"a":a,"b":b})
}

fn area(id: u32, pts: Vec<Value>) -> Value {
    json!({"kind":"polygon","id":id,"layerId":"cizim","attrs":{},"pts":pts})
}

/// A spline with Zs; two level lines and two graded ones, each pair meeting at a corner; a block's insert at Z; an area
/// in one plane and an area whose corners are at two Zs; a NURBS curve with Zs; an ellipse at Z.
fn drawing() -> Document {
    let entities = vec![
        json!({"kind":"spline","id":1,"layerId":"cizim","attrs":{},"closed":false,
            "pts":[at_z(0.0, 0.0, Z), at_z(5.0, 5.0, Z + 0.5), at_z(10.0, 0.0, Z + 1.0)]}),
        line(2, at_z(20.0, 0.0, Z), at_z(30.0, 0.0, Z)),
        line(3, at_z(30.0, 0.0, Z), at_z(30.0, 10.0, Z)),
        line(4, at_z(40.0, 0.0, Z), at_z(50.0, 0.0, Z + 1.0)),
        line(5, at_z(50.0, 0.0, Z + 1.0), at_z(50.0, 10.0, Z + 3.0)),
        json!({"kind":"insert","id":6,"layerId":"cizim","attrs":{},"block":POST,"p":at(60.0, 0.0),
            "scale":2,"rotation":0,"z":Z}),
        area(
            7,
            vec![
                at_z(70.0, 0.0, Z),
                at_z(80.0, 0.0, Z),
                at_z(80.0, 10.0, Z),
                at_z(70.0, 10.0, Z),
            ],
        ),
        area(
            8,
            vec![
                at_z(90.0, 0.0, Z),
                at_z(100.0, 0.0, Z + 1.0),
                at_z(100.0, 10.0, Z + 1.0),
                at_z(90.0, 10.0, Z),
            ],
        ),
        // At its inner knot the curve is halfway from its second control point to its third: (117.5, 5) at Z + 1.5.
        json!({"kind":"nurbs","id":9,"layerId":"cizim","attrs":{},"degree":2,
            "ctrl":[at_z(110.0, 0.0, Z), at_z(115.0, 10.0, Z + 2.0), at_z(120.0, 0.0, Z + 1.0),
                at_z(125.0, -10.0, Z + 3.0)],
            "knots":[0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0]}),
        json!({"kind":"ellipse","id":10,"layerId":"cizim","attrs":{},"c":at(140.0, 0.0),
            "major":{"x":6.0,"y":0.0},"ratio":0.5,"t0":0.0,"t1":std::f64::consts::TAU,"z":Z}),
    ];
    // A post: its circle in the definition's plane, its pole rising 3 m from the base point.
    let blocks = json!([{"id":POST,"name":"Direk","base":{"x":0,"y":0},"entities":[
        {"kind":"circle","id":1,"layerId":"","attrs":{},"c":{"x":0,"y":0},"r":0.3},
        {"kind":"line","id":2,"layerId":"","attrs":{},"a":{"x":0,"y":0,"z":0},"b":{"x":0,"y":0.5,"z":3}}
    ]}]);
    let s = json!({"format":"kentos.document","version":1,"name":"Koyulan",
        "settings":{"srid":5254,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"deg","plotScale":1000},
        "origin":{"x":0,"y":0},
        "layers":[{"id":"cizim","name":"cizim","type":"layer","visible":true,"locked":false,"expanded":true,
            "style":{"color":"fg","lineType":"continuous","lineWeight":0.18},"children":[]}],
        "activeLayer":"cizim","entities":entities,"styles":{"items":[],"categories":[]},"blocks":blocks});
    Document::from_snapshot(DocumentSnapshotV1::from_json(&s.to_string()).expect("reads"))
        .expect("opens")
}

fn run(doc: &mut Document, command: &str, input: Value) -> Value {
    registry::run(
        &mut ExecutionContext::new(doc),
        command,
        CallOp::Execute,
        input,
    )
    .unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

/// The warnings' codes of a completed answer.
fn completed(answer: &Value) -> Vec<String> {
    assert_eq!(answer["status"], "completed", "{answer}");
    answer["warnings"]
        .as_array()
        .map(|w| {
            w.iter()
                .filter_map(|x| x["code"].as_str())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn uid(doc: &Document, id: u32) -> String {
    doc.uid(kentos_domain::Slot(id)).expect("an id").to_string()
}

/// The objects the drawing did not start with, in their order.
fn made(doc: &Document) -> Vec<&Entity> {
    doc.entities().filter(|e| e.base().id > 10).collect()
}

#[test]
fn a_fillets_arc_lies_in_the_plane_of_level_lines_and_between_graded_ones_says_it_lost_it() {
    let mut doc = drawing();
    let corner = |doc: &Document, first: u32, second: u32, x: f64| {
        json!({"corner": {"kind": "lines",
            "first": {"uid": uid(doc, first), "at": at(x - 5.0, 0.0)},
            "second": {"uid": uid(doc, second), "at": at(x, 5.0)}}, "radius": 2})
    };
    let input = corner(&doc, 2, 3, 30.0);
    let answer = run(&mut doc, "cad.entities.fillet", input);
    assert_eq!(completed(&answer), Vec::<String>::new());
    let arcs: Vec<_> = made(&doc)
        .into_iter()
        .filter(|e| matches!(e, Entity::Arc(_)))
        .collect();
    assert_eq!(arcs.len(), 1);
    assert_eq!(arcs[0].plane_z(), Some(Z));
    // Graded lines: the arc's ends are at 1044.05 m and 1044.65 m along them, and no level plane holds it.
    let input = corner(&doc, 4, 5, 50.0);
    let answer = run(&mut doc, "cad.entities.fillet", input);
    assert_eq!(completed(&answer), vec!["elevation_lost".to_owned()]);
    let arcs: Vec<_> = made(&doc)
        .into_iter()
        .filter(|e| matches!(e, Entity::Arc(_)))
        .collect();
    assert_eq!(arcs.len(), 2);
    assert_eq!(arcs[1].plane_z(), None);
}

#[test]
fn patlat_puts_a_blocks_pieces_in_its_inserts_plane() {
    let mut doc = drawing();
    let insert = uid(&doc, 6);
    let answer = run(&mut doc, "cad.entities.explode", json!({"uids": [insert]}));
    assert_eq!(completed(&answer), Vec::<String>::new());
    let pieces = made(&doc);
    assert_eq!(pieces.len(), 2, "{pieces:?}");
    // The circle in the insert's plane; the pole's Zs from the base point, raised by it (a scale leaves Z alone).
    assert!(
        matches!(pieces[0], Entity::Circle(c) if c.z == Some(Z)),
        "{:?}",
        pieces[0]
    );
    assert!(
        matches!(pieces[1], Entity::Line(l) if l.za == Some(Z) && l.zb == Some(Z + 3.0)),
        "{:?}",
        pieces[1]
    );
}

/// A block of two dimensions placed at Z: a slope with Zs from its base point and an aligned one without.
fn measured_block() -> Document {
    const MEASURED: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5502";
    let s = json!({"format":"kentos.document","version":1,"name":"Ölçülü",
    "settings":{"srid":5254,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"deg","plotScale":1000},
    "origin":{"x":0,"y":0},
    "layers":[{"id":"cizim","name":"cizim","type":"layer","visible":true,"locked":false,"expanded":true,
        "style":{"color":"fg","lineType":"continuous","lineWeight":0.18},"children":[]}],
    "activeLayer":"cizim",
    "entities":[{"kind":"insert","id":1,"layerId":"cizim","attrs":{},"block":MEASURED,"p":at(0.0, 0.0),
        "scale":1,"rotation":0,"z":Z}],
    "styles":{"items":[],"categories":[]},
    "blocks":[{"id":MEASURED,"name":"Ölçülü","base":{"x":0,"y":0},"entities":[
        {"kind":"dimension","id":1,"layerId":"","attrs":{},"style":"slope","offset":1,"height":1,
            "a":{"x":0,"y":0,"z":1},"b":{"x":40,"y":0,"z":2}},
        {"kind":"dimension","id":2,"layerId":"","attrs":{},"offset":3,"height":1,
            "a":{"x":0,"y":10},"b":{"x":10,"y":10}}
    ]}]});
    Document::from_snapshot(DocumentSnapshotV1::from_json(&s.to_string()).expect("reads"))
        .expect("opens")
}

/// A block's dimension stays a dimension (one level opens): one with Zs rises by the insert's plane and keeps them, one
/// without cannot take a plane and is said lost, it alone (decision 19).
#[test]
fn patlat_raises_a_blocks_dimension_with_zs_and_says_only_the_one_without() {
    let mut doc = measured_block();
    let insert = uid(&doc, 1);
    let answer = run(&mut doc, "cad.entities.explode", json!({"uids": [insert]}));
    assert_eq!(completed(&answer), vec!["elevation_lost".to_owned()]);
    assert_eq!(
        answer["warnings"][0]["message"], "1 nesnenin kotu bu işlemde korunmadı.",
        "{answer}"
    );
    let pieces: Vec<&Entity> = doc.entities().collect();
    assert_eq!(pieces.len(), 2, "{pieces:?}");
    assert!(
        matches!(pieces[0], Entity::Dimension(d) if d.za == Some(Z + 1.0) && d.zb == Some(Z + 2.0)),
        "{:?}",
        pieces[0]
    );
    assert!(
        matches!(pieces[1], Entity::Dimension(d) if d.za.is_none() && d.zb.is_none()),
        "{:?}",
        pieces[1]
    );
}

#[test]
fn taras_hatch_lies_in_its_regions_plane_when_the_boundary_has_one() {
    let mut doc = drawing();
    let (level, two) = (uid(&doc, 7), uid(&doc, 8));
    for (area, want) in [(level, Some(Z)), (two, None)] {
        let answer = run(
            &mut doc,
            "cad.entities.hatch",
            json!({"region": {"kind": "objects", "uids": [area]}, "pattern": {"name": "Dolu"},
                "layerId": "cizim"}),
        );
        assert_eq!(completed(&answer), Vec::<String>::new());
        let hatch = made(&doc)
            .into_iter()
            .rev()
            .find(|e| matches!(e, Entity::Hatch(_)))
            .expect("a hatch");
        assert_eq!(hatch.plane_z(), want, "{area}");
    }
}

/// The spline's plan is symmetric about its middle point and its Z rises evenly through its three points: the middle
/// place is the middle point at its own Z, the other two at Zs as far below and above it.
#[test]
fn bol_on_a_curve_with_zs_puts_its_points_at_the_curve_s_z_there() {
    let mut doc = drawing();
    let curve = uid(&doc, 1);
    let answer = run(
        &mut doc,
        "cad.entities.divide",
        json!({"uid": curve, "division": {"kind": "parts", "count": 4}, "layerId": "cizim"}),
    );
    assert_eq!(completed(&answer), Vec::<String>::new());
    let zs: Vec<f64> = made(&doc)
        .iter()
        .map(|e| match e {
            Entity::Point(p) => p.z.expect("a Z"),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(zs.len(), 3);
    assert!((zs[1] - (Z + 0.5)).abs() < 1e-6, "{zs:?}");
    assert!(zs[0] > Z && zs[0] < Z + 0.5, "{zs:?}");
    assert!((zs[0] + zs[2] - (2.0 * Z + 1.0)).abs() < 1e-6, "{zs:?}");
}

/// Kır at the curve's inner knot: both pieces have every control point's Z, and they meet at the curve's Z there. No Z
/// is lost, so nothing is said.
#[test]
fn kir_on_a_nurbs_curve_with_zs_keeps_them_in_its_pieces() {
    let mut doc = drawing();
    let curve = uid(&doc, 9);
    let answer = run(
        &mut doc,
        "cad.entities.break",
        json!({"uid": curve, "first": at(117.5, 5.0)}),
    );
    assert_eq!(completed(&answer), Vec::<String>::new());
    let pieces: Vec<_> = doc
        .entities()
        .filter_map(|e| match e {
            Entity::Nurbs(n) => Some(n),
            _ => None,
        })
        .collect();
    assert_eq!(pieces.len(), 2);
    let zs = |n: &kentos_commands::NurbsEntity| -> Vec<f64> {
        let zs = n.zs.as_ref().expect("Zs");
        zs.iter().map(|z| z.expect("a Z each")).collect()
    };
    let (first, second) = (zs(pieces[0]), zs(pieces[1]));
    assert_eq!((first[0], second[second.len() - 1]), (Z, Z + 3.0));
    assert!(
        (first[first.len() - 1] - (Z + 1.5)).abs() < 1e-9,
        "{first:?}"
    );
    assert!((second[0] - (Z + 1.5)).abs() < 1e-9, "{second:?}");
}

/// Ötele's bounded copy of an ellipse at Z: an area at the ellipse's Z, said to be approximate and nothing else.
#[test]
fn a_bounded_copy_of_an_ellipse_lies_in_its_plane() {
    let mut doc = drawing();
    let ellipse = uid(&doc, 10);
    let answer = run(
        &mut doc,
        "cad.entities.offset",
        json!({"uids": [ellipse], "by": {"kind": "distance", "distance": 0.5, "side": at(150.0, 10.0)},
            "approximation": {"tolerance": 0.001}}),
    );
    assert_eq!(completed(&answer), vec!["approximate_offset".to_owned()]);
    let copies = made(&doc);
    assert_eq!(copies.len(), 1);
    let Entity::Polygon(area) = copies[0] else {
        panic!("{:?}", copies[0]);
    };
    let zs = area.zs.as_ref().expect("Zs");
    assert!(
        zs.len() == area.pts.len() && zs.iter().all(|z| *z == Some(Z)),
        "{zs:?}"
    );
}
