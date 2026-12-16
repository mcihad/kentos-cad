//! Kullanım and Yapılaşma koşulu through the session (docs/adr/9255 §12): a press dragged over two blocks gives both
//! the use in one undo step, with the use's MPYY symbol; the use is typed by the start of its name; Shift and a click
//! takes a block's use into the brush; the conditions typed in the panel are written to the block clicked with their
//! signs, an empty value left as the block has it and `-` taking one away.

use crate::common::{Bench, E, N};
use kentos_commands::{Entity, PlanPart};

/// A 200 × 100 m plan with one road 10 m wide down its middle: two blocks.
fn bench() -> Bench {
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
    b.start("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    assert_eq!(blocks(&b).len(), 2, "the road leaves two blocks");
    b
}

fn blocks(b: &Bench) -> Vec<Entity> {
    b.doc
        .entities()
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Block))
        .cloned()
        .collect()
}

/// The block holding the point (east, north of the plan's corner): its field.
fn field_at(b: &Bench, de: f64, field: &str) -> Option<String> {
    blocks(b)
        .into_iter()
        .find(|e| match e {
            Entity::Polygon(p) => {
                let xs: Vec<f64> = p.pts.iter().map(|q| q.x - E).collect();
                xs.iter().cloned().fold(f64::INFINITY, f64::min) <= de
                    && de <= xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
            }
            _ => false,
        })
        .and_then(|e| e.base().attrs.get(field).cloned())
}

#[test]
fn a_press_dragged_over_two_blocks_gives_both_the_use_in_one_step() {
    let mut b = bench();
    b.start("planUse");
    // The start of a name chooses the use when only one starts so.
    assert!(b.type_text("ilk"));
    b.drag([50.0, 50.0], [150.0, 50.0]);
    assert_eq!(field_at(&b, 50.0, "Kullanim").as_deref(), Some("ilkokul"));
    assert_eq!(field_at(&b, 150.0, "Kullanim").as_deref(), Some("ilkokul"));
    assert!(
        blocks(&b)
            .iter()
            .all(|e| e.base().symbol.as_deref() == Some("mpyy.uip.egitim.ilkokul-alani")),
        "each block takes the use's MPYY symbol"
    );
    assert_eq!(b.last_text(), Some("2 ada: İlkokul alanı."));
    // One undo takes both back.
    assert!(b.doc.undo().is_some());
    assert!(
        blocks(&b)
            .iter()
            .all(|e| !e.base().attrs.contains_key("Kullanim"))
    );
}

#[test]
fn shift_and_a_click_takes_a_block_s_use_into_the_brush() {
    let mut b = bench();
    b.start("planUse");
    assert!(b.type_text("park"));
    b.click(50.0, 50.0);
    assert!(b.type_text("cami"));
    b.shift = true;
    b.click(50.0, 50.0);
    b.shift = false;
    assert_eq!(b.last_text(), Some("Fırça: Park."));
    b.click(150.0, 50.0);
    assert_eq!(field_at(&b, 150.0, "Kullanim").as_deref(), Some("park"));
    // A click outside every block says so and writes nothing.
    let before = b.doc.revision();
    b.click(100.0, 50.0);
    assert_eq!(b.doc.revision(), before);
    assert!(b.last_text().is_some_and(|t| t.contains("ada yok")));
}

#[test]
fn the_conditions_typed_are_written_with_their_signs_and_a_dash_takes_one_away() {
    let mut b = bench();
    b.start("planConditions");
    for (key, value) in [("N", "A"), ("K", "4"), ("T", "0,30"), ("E", "1,20")] {
        assert!(
            b.run(|s, cx| s.configure(key, value, cx)),
            "{key} takes {value}"
        );
    }
    let signs = |b: &Bench| {
        b.doc
            .entities()
            // The block's signs: the road's width sign Yol placed is no condition's.
            .filter(|e| {
                e.base().look.symbol_of.is_some()
                    && e.base().symbol.as_deref() != Some("genel.nokta.imar.yol-genisligi")
            })
            .count()
    };
    b.click(50.0, 50.0);
    assert_eq!(field_at(&b, 50.0, "Nizam").as_deref(), Some("A"));
    assert_eq!(field_at(&b, 50.0, "KatAdedi").as_deref(), Some("4"));
    assert_eq!(field_at(&b, 50.0, "TAKS").as_deref(), Some("0.3"));
    assert_eq!(field_at(&b, 50.0, "KAKS").as_deref(), Some("1.2"));
    assert_eq!(signs(&b), 2, "Yerleşim and TAKS/KAKS, bound to the block");
    // An empty value is left as the block has it; `-` takes TAKS away. No second sign of a kind.
    for (key, value) in [("N", "bos"), ("K", ""), ("E", ""), ("T", "-")] {
        assert!(b.run(|s, cx| s.configure(key, value, cx)));
    }
    b.click(50.0, 50.0);
    assert_eq!(field_at(&b, 50.0, "TAKS"), None);
    assert_eq!(field_at(&b, 50.0, "KAKS").as_deref(), Some("1.2"));
    assert_eq!(field_at(&b, 50.0, "Nizam").as_deref(), Some("A"));
    assert_eq!(signs(&b), 2);
    // A value that is no number is refused and said.
    assert!(!b.run(|s, cx| s.configure("T", "otuz", cx)));
}

/// İmar planı lejandı (docs/adr/9255 §21): without a use the tool says so and leaves; with two blocks painted, a click
/// places the legend of their use, one undo step; placed again it takes the old one's place.
#[test]
fn the_legend_writes_only_the_uses_the_plan_has_and_takes_the_old_one_s_place() {
    let mut b = bench();
    b.start("planLegend");
    assert!(
        b.last_text()
            .is_some_and(|t| t.contains("kullanımı yazılı karar alanı yok")),
        "{:?}",
        b.last_text()
    );
    b.start("planUse");
    assert!(b.type_text("ilk"));
    b.drag([50.0, 50.0], [150.0, 50.0]);
    let legend = |b: &Bench| -> Vec<Entity> {
        b.doc
            .entities()
            .filter(|e| {
                e.base()
                    .attrs
                    .contains_key(kentos_commands::ZONING_LEGEND_ATTR)
            })
            .cloned()
            .collect()
    };
    b.start("planLegend");
    b.click(250.0, 100.0);
    let first = legend(&b);
    // The title, the group's name, the swatch and the use's name.
    assert_eq!(first.len(), 4, "{first:?}");
    assert!(first.iter().any(|e| matches!(e, Entity::Polygon(_))
        && e.base().symbol.as_deref() == Some("mpyy.uip.egitim.ilkokul-alani")));
    assert_eq!(
        b.last_text(),
        Some("İmar planı lejandı yerleşti: 1 kullanım.")
    );
    b.start("planLegend");
    b.click(250.0, 50.0);
    assert_eq!(legend(&b).len(), 4, "the old legend went");
    assert_eq!(
        b.last_text(),
        Some("İmar planı lejandı yerleşti: 1 kullanım; eskisinin yerini aldı.")
    );
    assert_eq!(b.doc.undo().as_deref(), Some("İmar planı lejandı"));
    assert_eq!(legend(&b).len(), 4, "undo brings the first back");
}
