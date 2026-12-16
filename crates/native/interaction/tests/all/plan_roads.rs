//! Yol and Plandaki yeri through the session (docs/adr/9255): a road's axis clicked at the width typed is written with
//! its values, the blocks it leaves follow in the same undo step and the first road opens the plan's layers; while the
//! axis is drawn the preview fills the blocks it would leave; Plandaki yeri gives a closed line the boundary's part by a
//! click on its edge.

use crate::common::{Bench, E, N};
use kentos_commands::{Entity, PlanPart};
use kentos_domain::Slot;

/// A 200 × 100 m closed line on layer 0, its part none yet.
fn bench(tool: &str) -> Bench {
    let drawing = serde_json::json!({"format":"kentos.document","version":1,"name":"İmar planı","settings":{"srid":5254,
        "lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000},
        "origin":{"x":E,"y":N},"layers":[
        {"id":"0","name":"0","type":"layer","visible":true,"locked":false,"expanded":true,
         "style":{"color":"fg","lineType":"continuous","lineWeight":0.25},"children":[]}],
        "activeLayer":"0","entities":[
        {"kind":"polyline","id":1,"layerId":"0","attrs":{},"closed":true,
         "pts":[{"x":E,"y":N},{"x":E+200.0,"y":N},{"x":E+200.0,"y":N+100.0},{"x":E,"y":N+100.0}]}],
        "styles":{"items":[],"categories":[]}});
    let mut b = Bench::on(&drawing.to_string());
    b.draft.snap = false;
    b.start(tool);
    b
}

fn parts(b: &Bench, part: PlanPart) -> Vec<Entity> {
    b.doc
        .entities()
        .filter(|e| e.base().look.plan_part == Some(part))
        .cloned()
        .collect()
}

#[test]
fn plandaki_yeri_makes_a_closed_line_the_boundary_and_yol_leaves_two_blocks_in_one_step() {
    let mut b = bench("planPart");
    // No boundary yet: the tool starts at Sınır; a click on the line's edge gives it the part.
    b.click(100.0, 0.0);
    assert_eq!(
        b.doc.get(Slot(1)).and_then(|e| e.base().look.plan_part),
        Some(PlanPart::Boundary)
    );
    // The plan's first part opened the profile's layers and the plan's settings.
    assert!(
        b.doc
            .zoning_plan()
            .and_then(|z| z.design.as_ref())
            .is_some()
    );
    b.start("planRoadAxis");
    b.type_text("G");
    b.type_text("12");
    b.click(100.0, 0.0);
    // While the axis is drawn the preview fills the blocks it would leave: one, round the road's end.
    b.move_to(100.0, 60.0);
    let preview = b.run(|s, cx| s.preview(&cx.format())).expect("a preview");
    assert_eq!(preview.areas.len(), 1, "one block, round the road's end");
    b.click(100.0, 100.0);
    b.confirm();
    let roads = parts(&b, PlanPart::Road);
    assert_eq!(roads.len(), 1);
    let attrs = &roads[0].base().attrs;
    assert_eq!(attrs.get("Genislik").map(String::as_str), Some("12"));
    assert_eq!(attrs.get("Tur").map(String::as_str), Some("tasit"));
    assert_eq!(
        parts(&b, PlanPart::Block).len(),
        2,
        "two blocks, either side"
    );
    // One undo takes the road and its blocks back.
    assert!(b.doc.undo().is_some());
    assert!(parts(&b, PlanPart::Road).is_empty());
    assert!(parts(&b, PlanPart::Block).is_empty());
}

#[test]
fn a_narrow_road_is_drawn_with_a_warning_and_a_width_out_of_range_is_refused() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.type_text("G");
    b.type_text("8");
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    assert_eq!(parts(&b, PlanPart::Road).len(), 1);
    assert!(
        b.said(0)
            .iter()
            .any(|(_, t)| t.contains("en az 10 m ister")),
        "the regulation's least said"
    );
    // 250 m: refused as typed, the width stays.
    b.type_text("G");
    b.type_text("250");
    b.click(50.0, 0.0);
    b.click(50.0, 100.0);
    b.confirm();
    let widths: Vec<String> = parts(&b, PlanPart::Road)
        .iter()
        .filter_map(|e| e.base().attrs.get("Genislik").cloned())
        .collect();
    assert_eq!(widths, vec!["8".to_owned(), "8".to_owned()]);
}
