//! İmar sembolü through the session (usage review G30-41, docs/adr/9378): a click inside a decision area places the
//! chosen kind's sign bound to it, saying its values; Toplu gives every area one; a click outside every area says so.

use crate::common::{Bench, E, N};
use kentos_commands::Entity;
use kentos_domain::Slot;

fn bench() -> Bench {
    let drawing = serde_json::json!({"format":"kentos.document","version":1,"name":"İmar sembolü","settings":{"srid":5256,
        "lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000},
        "origin":{"x":E,"y":N},"layers":[
        {"id":"imar","name":"İmar planı","type":"group","visible":true,"locked":false,"expanded":true,
         "style":{"color":"fg","lineType":"continuous","lineWeight":0.25},"children":[
            {"id":"karar","name":"Karar alanları","type":"layer","visible":true,"locked":false,"expanded":true,
             "style":{"color":"fg","lineType":"continuous","lineWeight":0.25},"children":[]}]},
        {"id":"isaret","name":"İmar sembolleri","type":"layer","visible":true,"locked":false,"expanded":true,
         "style":{"color":"fg","lineType":"continuous","lineWeight":0.25},"children":[]}],
        "activeLayer":"isaret","entities":[
        {"kind":"polygon","id":1,"layerId":"karar","attrs":{"Kullanim":"konut","Nizam":"A","KatAdedi":"3","TAKS":"0.30","KAKS":"0.90"},
         "pts":[{"x":E,"y":N},{"x":E+100.0,"y":N},{"x":E+100.0,"y":N+100.0},{"x":E,"y":N+100.0}]},
        {"kind":"polygon","id":2,"layerId":"karar","attrs":{"Kullanim":"ticaret","TAKS":"0.40"},
         "pts":[{"x":E+100.0,"y":N},{"x":E+200.0,"y":N},{"x":E+200.0,"y":N+100.0},{"x":E+100.0,"y":N+100.0}]}],
        "styles":{"items":[],"categories":[]}});
    let mut b = Bench::on(&drawing.to_string());
    b.draft.snap = false;
    b.start("zoningSign");
    b
}

fn signs(b: &Bench) -> Vec<Entity> {
    b.doc
        .entities()
        .filter(|e| e.base().look.symbol_of.is_some())
        .cloned()
        .collect()
}

#[test]
fn a_click_in_a_decision_area_places_a_sign_bound_to_it() {
    let mut b = bench();
    let area = b.doc.uid(Slot(1)).expect("the area");
    b.click(30.0, 40.0);
    let placed = signs(&b);
    assert_eq!(placed.len(), 1);
    let base = placed[0].base();
    assert_eq!(
        base.symbol.as_deref(),
        Some("mpyy.uip.yapi-duzeni.kat-adedi")
    );
    assert_eq!(base.look.symbol_of.map(|i| i.0), Some(area.into_bytes()));
    assert_eq!(base.attrs.get("KatAdedi").map(String::as_str), Some("3"));
    // TAKS next, then Toplu: the second area gets its TAKS sign, the first is counted.
    b.type_text("T");
    b.click(60.0, 40.0);
    b.type_text("O");
    let taks: Vec<_> = signs(&b)
        .into_iter()
        .filter(|e| {
            e.base().symbol.as_deref() == Some("mpyy.uip.yapi-duzeni.taban-alani-kat-sayisi-taks")
        })
        .collect();
    assert_eq!(taks.len(), 2);
    // Outside every area nothing is placed.
    let before = signs(&b).len();
    b.click(500.0, 40.0);
    assert_eq!(signs(&b).len(), before);
}
