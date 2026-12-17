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

#[test]
fn yol_izgarasi_draws_a_grid_in_three_clicks_and_one_undo_takes_it_back() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadGrid");
    assert!(b.run(|s, cx| s.configure("B", "95", cx)));
    assert!(b.run(|s, cx| s.configure("R", "45", cx)));
    b.click(0.0, 0.0);
    b.click(200.0, 0.0);
    // The depth's point: the roads and the blocks they would leave are shown before the click.
    b.move_to(100.0, 100.0);
    let preview = b.run(|s, cx| s.preview(&cx.format())).expect("a preview");
    assert_eq!(preview.areas.len(), 4, "four blocks round the junction");
    b.click(100.0, 100.0);
    assert_eq!(parts(&b, PlanPart::Road).len(), 2);
    assert_eq!(parts(&b, PlanPart::Block).len(), 4);
    assert!(
        b.last_text()
            .is_some_and(|t| t.starts_with("Yol ızgarası çizildi: 2 yol"))
    );
    assert_eq!(b.doc.undo().as_deref(), Some("Yol ızgarası"));
    assert!(parts(&b, PlanPart::Road).is_empty());
    assert!(parts(&b, PlanPart::Block).is_empty());
}

#[test]
fn a_road_s_axis_moved_by_its_grip_takes_its_blocks_with_it_in_one_step() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    b.run(|s, cx| s.cancel(cx));
    let road = parts(&b, PlanPart::Road)[0].base().id;
    let widest = |b: &Bench| {
        parts(b, PlanPart::Block)
            .iter()
            .filter_map(|e| match e {
                Entity::Polygon(p) => p.pts.iter().map(|q| q.x - E).reduce(f64::max),
                _ => None,
            })
            .fold(f64::INFINITY, f64::min)
    };
    let before = widest(&b);
    b.selection.set([Slot(road)]);
    b.click(100.0, 100.0);
    b.move_to(140.0, 100.0);
    b.click(140.0, 100.0);
    assert_eq!(parts(&b, PlanPart::Block).len(), 2, "still two blocks");
    assert!(
        widest(&b) > before + 30.0,
        "the left block reaches the road's moved end"
    );
    // The road's width sign keeps its place along the road and turns with it (docs/adr/9255 §20).
    let sign = |b: &Bench| {
        b.doc
            .entities()
            .find_map(|e| match e {
                Entity::Point(p) if e.base().look.symbol_of.is_some() => Some((
                    p.p.x - E,
                    p.p.y - N,
                    e.base().look.symbol_place.map_or(0.0, |s| s.angle),
                )),
                _ => None,
            })
            .expect("the road's width sign")
    };
    let (x, y, deg) = sign(&b);
    // The axis from (100, 0) to (140, 100): the middle (120, 50), along it atan2(100, 40).
    assert!(
        (x - 120.0).abs() < 1e-9 && (y - 50.0).abs() < 1e-9,
        "({x}, {y})"
    );
    let along = kentos_num::atan2(100.0, 40.0).to_degrees();
    assert!((deg - along).abs() < 1e-9, "{deg} against {along}");
    assert_eq!(b.doc.undo().as_deref(), Some("Tutamaçla düzenle"));
    assert!((widest(&b) - before).abs() < 1e-6);
    let (x, y, deg) = sign(&b);
    assert_eq!(
        (x, y, deg),
        (100.0, 50.0, 90.0),
        "undo takes the sign back too"
    );
}

#[test]
fn parsellere_bol_shows_the_parcels_over_a_block_and_a_click_writes_them_numbered() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    b.start("planParcels");
    assert!(b.run(|s, cx| s.configure("C", "12", cx)));
    assert!(b.run(|s, cx| s.configure("S", "2", cx)));
    b.move_to(50.0, 50.0);
    let preview = b.run(|s, cx| s.preview(&cx.format())).expect("a preview");
    assert_eq!(preview.areas.len(), 16, "eight a row, two rows");
    b.click(50.0, 50.0);
    let parcels: Vec<Entity> = b
        .doc
        .entities()
        .filter(|e| e.base().layer_id == "parsel")
        .cloned()
        .collect();
    assert_eq!(parcels.len(), 16);
    let mut numbers: Vec<u32> = parcels
        .iter()
        .filter_map(|e| e.base().attrs.get("Parsel")?.parse().ok())
        .collect();
    numbers.sort_unstable();
    assert_eq!(numbers, (1..=16).collect::<Vec<_>>());
    // Again over the same block, one row: the sixteen go, eight come.
    assert!(b.run(|s, cx| s.configure("S", "1", cx)));
    b.click(50.0, 50.0);
    assert_eq!(
        b.doc
            .entities()
            .filter(|e| e.base().layer_id == "parsel")
            .count(),
        8
    );
    assert_eq!(b.doc.undo().as_deref(), Some("Parsellere böl"));
    assert_eq!(
        b.doc
            .entities()
            .filter(|e| e.base().layer_id == "parsel")
            .count(),
        16
    );
}

#[test]
fn yapi_yaklasma_draws_every_parcel_s_line_of_a_block_in_one_step() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    b.start("planParcels");
    assert!(b.run(|s, cx| s.configure("C", "20", cx)));
    assert!(b.run(|s, cx| s.configure("S", "2", cx)));
    b.click(50.0, 50.0);
    b.start("planSetbacks");
    // Shift and a click: every parcel of the block.
    b.shift = true;
    b.click(50.0, 50.0);
    b.shift = false;
    let lines = b
        .doc
        .entities()
        .filter(|e| e.base().layer_id == kentos_commands::SETBACK_LAYER)
        .count();
    let parcels = b
        .doc
        .entities()
        .filter(|e| e.base().layer_id == "parsel")
        .count();
    assert_eq!(lines, parcels, "a line for each parcel");
    assert_eq!(b.doc.undo().as_deref(), Some("Yapı yaklaşma sınırı"));
    assert_eq!(
        b.doc
            .entities()
            .filter(|e| e.base().layer_id == kentos_commands::SETBACK_LAYER)
            .count(),
        0
    );
}

/// Yol düzenle (docs/adr/9255 §22): over a road the tag says the width it goes to and how many blocks change; a click
/// writes the width, the blocks follow, one undo step.
#[test]
fn yol_duzenle_says_what_a_width_changes_and_a_click_writes_it() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    b.start("planRoadEdit");
    assert!(b.run(|s, cx| s.configure("G", "16", cx)));
    b.move_to(101.0, 50.0);
    let preview = b.run(|s, cx| s.preview(&cx.format())).expect("a preview");
    let tag = preview.tag.expect("a tag").lines;
    assert_eq!(
        tag,
        vec![
            "Taşıt yolu 10 → 16 m".to_owned(),
            "2 ada değişir".to_owned()
        ]
    );
    assert_eq!(preview.areas.len(), 2, "the two blocks it would leave");
    b.click(101.0, 50.0);
    let width = |b: &Bench| {
        b.doc
            .entities()
            .find(|e| e.base().look.plan_part == Some(PlanPart::Road))
            .and_then(|e| e.base().attrs.get("Genislik").cloned())
    };
    assert_eq!(width(&b).as_deref(), Some("16"));
    assert_eq!(b.last_text(), Some("Taşıt yolu 16 m: 2 ada değişti."));
    assert_eq!(b.doc.undo().as_deref(), Some("Yol düzenle"));
    assert_eq!(width(&b).as_deref(), Some("10"));
}

/// Paralel yol (docs/adr/9255 §23): a click left of a road draws one parallel to it a block's depth away, from the
/// plan's boundary to its boundary; the block between them is that deep from edge to edge.
#[test]
fn paralel_yol_draws_a_road_a_block_s_depth_away_between_the_boundaries() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    assert!(b.run(|s, cx| s.configure("G", "10", cx)));
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    b.start("planRoadParallel");
    assert!(b.run(|s, cx| s.configure("A", "40", cx)));
    assert!(b.run(|s, cx| s.configure("G", "12", cx)));
    b.move_to(97.0, 30.0);
    let preview = b.run(|s, cx| s.preview(&cx.format())).expect("a preview");
    assert_eq!(preview.areas.len(), 3, "the plan's three blocks with it");
    b.click(97.0, 30.0);
    let roads: Vec<Vec<[f64; 2]>> = b
        .doc
        .entities()
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Road))
        .map(|e| match e {
            Entity::Polyline(p) => p.pts.iter().map(|q| [q.x - E, q.y - N]).collect(),
            _ => Vec::new(),
        })
        .collect();
    assert_eq!(roads.len(), 2);
    // 100 − (40 + (10 + 12) / 2) = 49, from the boundary's south edge to its north edge.
    let new = &roads[1];
    assert!(new.iter().all(|p| (p[0] - 49.0).abs() < 1e-9), "{new:?}");
    let ys: Vec<f64> = new.iter().map(|p| p[1]).collect();
    assert!(
        (ys[0] - 0.0).abs() < 1e-9 && (ys[1] - 100.0).abs() < 1e-9,
        "{ys:?}"
    );
    assert_eq!(b.doc.undo().as_deref(), Some("Yol"));
}

/// Çizgiden yol (docs/adr/9255 §24): two lines selected, Plandaki yeri on Yol and Enter make both roads in one step;
/// the plan has three blocks; one undo takes both back.
#[test]
fn enter_gives_every_selected_line_the_part_in_one_step() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    let first = b.add_line("0", [60.0, 0.0], [60.0, 100.0]);
    let second = b.add_line("0", [140.0, 0.0], [140.0, 100.0]);
    b.run(|_, cx| cx.selection.set([first, second]));
    b.start("planPart");
    assert!(b.run(|s, cx| s.configure("Y", "yol", cx)));
    b.confirm();
    assert_eq!(parts(&b, PlanPart::Road).len(), 2);
    assert_eq!(parts(&b, PlanPart::Block).len(), 3);
    assert_eq!(
        b.last_text(),
        Some("2 nesne planın yol oldu. Planda 3 ada.")
    );
    assert!(b.selected().is_empty(), "the selection is spent");
    assert_eq!(b.doc.undo().as_deref(), Some("Plandaki yeri"));
    assert!(parts(&b, PlanPart::Road).is_empty());
}
