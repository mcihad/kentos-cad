//! Another program's dimensions as KentOS's own (docs/adr/9517): the drawings and the expectations of
//! `scripts/fixtures/dimension_foreign_cases.py`, written by another library from its own numbers.
use kentos_contracts::{
    DimensionEntity, DimensionStyle, DrawingUnit, DxfReadOptions, Entity, ImportResult, Vec2,
};
use kentos_formats::dimension_text::{Units, dimension_value};
use kentos_formats::dxf;
use kentos_geometry_core::geom::dimension::{DimensionGeom, layout_dimension};
use kentos_geometry_core::tools::imperial::Style;
use serde_json::Value;

const DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../fixtures/formats/v1/dxf-dimension/"
);

fn opened(bytes: &[u8], project: DrawingUnit) -> ImportResult {
    let options = DxfReadOptions {
        unit: Some(project),
        ..DxfReadOptions::default()
    };
    dxf::read(bytes, &options).expect("reads")
}

fn file(name: &str) -> Vec<u8> {
    std::fs::read(format!("{DIR}{name}")).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn core(p: Vec2) -> kentos_geometry_core::Vec2 {
    kentos_geometry_core::Vec2::new(p.x, p.y)
}

/// What the dimension writes in a drawing of unit `unit`, without its spaces, and what it measures.
fn written(d: &DimensionEntity, unit: DrawingUnit) -> (String, f64) {
    let l = layout_dimension(&DimensionGeom {
        a: core(d.a),
        b: core(d.b),
        offset: d.offset,
        height: d.height,
        style: d.style.map(|s| s.name().to_owned()),
        angle: d.angle,
        c: d.c.map(core),
        za: d.za,
        zb: d.zb,
        look: Default::default(),
    })
    .expect("a layout");
    let units = Units {
        unit,
        style: Style::Decimal,
        length_decimals: 3,
        grads: false,
    };
    let text = dimension_value(
        &units,
        l.prefix,
        l.unit,
        l.value,
        &d.look,
        d.text.as_deref(),
    );
    (
        text.chars().filter(|c| !c.is_whitespace()).collect(),
        l.value,
    )
}

fn near(got: f64, want: f64, what: &str) {
    // The file's coordinates go through the file's unit once.
    let within = 1e-9 * want.abs().max(1.0);
    assert!((got - want).abs() <= within, "{what}: {got}, not {want}");
}

/// Every dimension is a dimension with the points, the line and the value the file has, in a drawing of the file's
/// unit and of another; the ones KentOS does not write or draw the same way are their blocks' lines, and it is said.
#[test]
fn another_program_s_dimensions_are_dimensions() {
    let cases: Value = serde_json::from_slice(&file("cases.json")).expect("cases.json");
    let mut seen = [0, 0];
    for (name, list) in cases["files"].as_object().expect("files") {
        let bytes = file(name);
        for project in [DrawingUnit::Cm, DrawingUnit::Mm, DrawingUnit::M] {
            let r = opened(&bytes, project);
            for case in list.as_array().expect("cases") {
                let what = format!("{name}, {}, {project:?}", case["name"]);
                let layer = r
                    .layers
                    .iter()
                    .find(|l| Some(l.name.as_str()) == case["layer"].as_str())
                    .unwrap_or_else(|| panic!("{what}: its layer"));
                let on: Vec<&Entity> = r
                    .entities
                    .iter()
                    .filter(|e| e.base().layer_id == layer.name)
                    .collect();
                if !case["block"].is_null() {
                    assert!(
                        on.len() > 3 && on.iter().all(|e| !matches!(e, Entity::Dimension(_))),
                        "{what}: {on:?}"
                    );
                    seen[1] += 1;
                    continue;
                }
                let [Entity::Dimension(d)] = on.as_slice() else {
                    panic!("{what}: {on:?}\n{:?}", r.report.notes)
                };
                let (text, value) = written(d, project);
                assert_eq!(Some(text.as_str()), case["text"].as_str(), "{what}");
                near(value, case["value"].as_f64().expect("value"), &what);
                assert_eq!(
                    d.style.map(DimensionStyle::name),
                    case["kind"].as_str(),
                    "{what}"
                );
                for (point, key) in [(Some(d.a), "a"), (Some(d.b), "b"), (d.c, "c")] {
                    if let (Some(p), Some(want)) = (point, case[key].as_array()) {
                        near(
                            p.x,
                            want[0].as_f64().expect("x"),
                            &format!("{what} {key}.x"),
                        );
                        near(
                            p.y,
                            want[1].as_f64().expect("y"),
                            &format!("{what} {key}.y"),
                        );
                    }
                }
                if let Some(offset) = case["offset"].as_f64() {
                    near(d.offset, offset, &format!("{what} offset"));
                }
                seen[0] += 1;
            }
            let said: u32 = r
                .report
                .notes
                .iter()
                .filter(|n| n.what == "Ölçü (DIMENSION)")
                .map(|n| n.count)
                .sum();
            let blocks = list
                .as_array()
                .expect("cases")
                .iter()
                .filter(|c| !c["block"].is_null())
                .count();
            assert_eq!(said as usize, blocks, "{name}: {:?}", r.report.notes);
        }
    }
    assert_eq!(seen, [26 * 3, 9 * 3]);
}

/// A dimension whose block the file does not have is drawn from its own points; before, it was left out.
#[test]
fn a_dimension_without_a_block_is_kept() {
    let text = String::from_utf8(file("cm.dxf")).expect("text");
    // The first dimension names a block that is not there.
    let at = text
        .find("AcDbDimension\r\n")
        .or(text.find("AcDbDimension\n"));
    let at = at.expect("a dimension");
    let name = text[at..].find("*D").expect("its block") + at;
    let end = name + text[name..].find(['\r', '\n']).expect("a line");
    let changed = format!("{}*D9999{}", &text[..name], &text[end..]);
    let r = opened(changed.as_bytes(), DrawingUnit::Cm);
    let d = r
        .entities
        .iter()
        .find_map(|e| match e {
            Entity::Dimension(d) if d.base.layer_id == "D01" => Some(d),
            _ => None,
        })
        .expect("a dimension");
    assert_eq!(written(d, DrawingUnit::Cm).0, "345,5");
}
