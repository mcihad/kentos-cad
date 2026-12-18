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

/// Sınır drawn directly (docs/adr/9255 §28): on a plan without blocks Kullanım says what a block is and leaves;
/// Plandaki yeri's clicks where no line is are the boundary's corners, Backspace takes one back, Enter closes it in
/// one step; a road across it then leaves two blocks.
#[test]
fn the_boundary_is_drawn_by_its_corners_and_a_block_tool_says_how_blocks_come() {
    let mut b = bench("planUse");
    assert!(
        b.last_text()
            .is_some_and(|t| t.starts_with("Planda henüz ada yok.")),
        "{:?}",
        b.last_text()
    );
    b.start("planPart");
    for [x, y] in [[20.0, 20.0], [180.0, 20.0], [180.0, 80.0], [150.0, 90.0]] {
        b.click(x, y);
    }
    assert!(b.undo_step(), "Backspace takes the last corner back");
    b.click(20.0, 80.0);
    b.move_to(60.0, 60.0);
    let preview = b.run(|s, cx| s.preview(&cx.format())).expect("a preview");
    assert_eq!(
        preview.ring.map(|r| r.len()),
        Some(5),
        "four corners and the cursor"
    );
    b.confirm();
    let boundary = parts(&b, PlanPart::Boundary);
    assert_eq!(boundary.len(), 1);
    match &boundary[0] {
        Entity::Polygon(p) => assert_eq!(p.pts.len(), 4),
        other => panic!("a polygon: {other:?}"),
    }
    assert!(
        b.last_text()
            .is_some_and(|t| t.starts_with("Plan sınırı çizildi: 4 köşe.")),
        "{:?}",
        b.last_text()
    );
    assert_eq!(b.doc.undo().as_deref(), Some("Plan sınırı"));
    assert!(
        parts(&b, PlanPart::Boundary).is_empty(),
        "one undo takes it back"
    );
    assert!(b.doc.redo().is_some());
    b.start("planRoadAxis");
    b.click(100.0, 20.0);
    b.click(100.0, 80.0);
    b.confirm();
    assert_eq!(parts(&b, PlanPart::Block).len(), 2);
}

/// Ada (docs/adr/9255 §29): on a drawing of plain lines, a click inside the region they close makes it block 1 on the
/// plan's decision layer (the layers opened in the same step), the next click block 2, a click on a block already
/// says which; Kullanım then paints it.
#[test]
fn ada_defines_a_block_by_a_click_inside_the_lines_and_kullanim_paints_it() {
    let mut b = bench("planBlock");
    // Two squares south of the plan's rectangle, inside the bench's view (x within ±50, y within ±37.5).
    b.add_path(
        "0",
        &[[-40.0, -35.0], [40.0, -35.0], [40.0, -5.0], [-40.0, -5.0]],
        true,
    );
    b.add_line("0", [0.0, -35.0], [0.0, -5.0]);
    b.move_to(-20.0, -20.0);
    let preview = b.run(|s, cx| s.preview(&cx.format())).expect("a preview");
    assert_eq!(preview.areas.len(), 1, "the region under the cursor");
    assert_eq!(
        preview.tag.map(|t| t.lines[0].clone()).as_deref(),
        Some("Ada 1")
    );
    b.click(-20.0, -20.0);
    assert!(
        b.last_text()
            .is_some_and(|t| t.starts_with("Ada 1 tanımlandı.")),
        "{:?}",
        b.last_text()
    );
    assert!(b.run(|s, cx| s.configure("N", "105", cx)));
    b.click(20.0, -20.0);
    let numbers = |b: &Bench| {
        let mut n: Vec<String> = b
            .doc
            .entities()
            .filter(|e| kentos_native_application::zoning_uses::is_decision(&b.doc, e))
            .filter_map(|e| e.base().attrs.get("Ada").cloned())
            .collect();
        n.sort();
        n
    };
    assert_eq!(numbers(&b), ["1", "105"]);
    b.click(20.0, -20.0);
    assert_eq!(
        b.last_text(),
        Some("Burası zaten bir ada (Ada 105). Kullanımını Kullanım, koşullarını Yapılaşma verir.")
    );
    assert_eq!(b.doc.undo().as_deref(), Some("Ada tanımla"));
    assert_eq!(numbers(&b), ["1"]);
    // Son ada no 120: both blocks numbered afresh from the north-west, 121 and 122.
    b.click(20.0, -20.0);
    assert!(b.run(|s, cx| s.configure("S", "120", cx)));
    assert_eq!(numbers(&b), ["121", "122"]);
    assert_eq!(
        b.last_text(),
        Some("2 ada kuzeybatıdan saat yönünde numaralandı: 121–122.")
    );
    assert_eq!(b.doc.undo().as_deref(), Some("Adaları numarala"));
    assert!(b.doc.undo().is_some());
    // Kullanım works on the block defined.
    b.start("planUse");
    assert!(b.type_text("ilk"));
    b.click(-20.0, -20.0);
    assert_eq!(b.last_text(), Some("1 ada: İlkokul alanı."));
}

/// Parsellere böl by a parcel's area (docs/adr/9255 §33): 2 000 m² a parcel on the 95 × 100 m block, the remainder
/// spread: four parcels of 2 375 m², one undo step.
#[test]
fn parsellere_bol_by_area_cuts_parcels_of_equal_area() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    b.start("planParcels");
    assert!(b.run(|s, cx| s.configure("L", "2000", cx)));
    assert!(b.run(|s, cx| s.configure("S", "1", cx)));
    b.click(50.0, 50.0);
    let areas: Vec<f64> = b
        .doc
        .entities()
        .filter(|e| e.base().layer_id == "parsel")
        .map(|e| {
            kentos_domain::plan_sources::areas_of(e)
                .iter()
                .map(kentos_geometry_core::geom::region::net_area)
                .sum()
        })
        .collect();
    assert_eq!(areas.len(), 4, "{areas:?}");
    assert!(areas.iter().all(|a| (a - 2375.0).abs() < 1e-6), "{areas:?}");
    assert_eq!(b.doc.undo().as_deref(), Some("Parsellere böl"));
}

/// A road that takes a decided block away says so (docs/adr/9255 §39): the left block given İlkokul, a road 95 m wide
/// over it; the message names the block and its use.
#[test]
fn a_road_taking_a_decided_block_away_says_which() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    b.start("planUse");
    assert!(b.type_text("ilk"));
    b.click(50.0, 50.0);
    b.start("planRoadAxis");
    assert!(b.run(|s, cx| s.configure("G", "95", cx)));
    b.click(47.5, 0.0);
    b.click(47.5, 100.0);
    b.confirm();
    assert!(
        b.said(0)
            .iter()
            .any(|(_, t)| t.contains("Kararıyla kalkan ada: İlkokul alanı.")),
        "{:?}",
        b.said(0)
    );
}

/// Değince bitir (docs/adr/9255 §41): off (the default), a point on a road is a corner and the road waits for Enter;
/// on, the second road's point within the first road's width ends it; a point meeting nothing stays a corner.
#[test]
fn a_road_ends_where_it_meets_a_road_when_asked() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    let written = |said: Vec<(kentos_interaction::Level, &str)>| {
        said.iter().filter(|(_, t)| t.contains("eklendi")).count()
    };
    assert_eq!(written(b.said(0)), 1);
    b.click(0.0, 50.0);
    b.click(100.0, 50.0);
    assert_eq!(written(b.said(0)), 1, "kapalıyken yola değen nokta köşedir");
    assert_eq!(b.points(), 2);
    b.confirm();
    assert_eq!(written(b.said(0)), 2);
    assert!(b.run(|s, cx| s.configure("B", "yes", cx)));
    b.click(0.0, 80.0);
    b.click(98.0, 80.0);
    assert_eq!(written(b.said(0)), 3, "{:?}", b.said(0));
    assert_eq!(b.points(), 0);
    b.click(150.0, 20.0);
    b.click(150.0, 30.0);
    assert_eq!(written(b.said(0)), 3, "boşa tık köşe ekler");
    assert_eq!(b.points(), 2);
}

/// Yay (docs/adr/9255 §44): a straight part up from (20, 0) to (20, 40), then A and a click at (60, 80): a quarter
/// circle about (60, 40) turning right, tangent to the part before — its bulge −tan(22.5°) = −(√2 − 1); the road keeps
/// it, the last point's bulge 0.
#[test]
fn yay_draws_an_arc_tangent_to_the_part_before() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(20.0, 0.0);
    b.click(20.0, 40.0);
    assert!(b.type_text("A"));
    // The preview draws the arc: many points along it, the middle one on the circle about (60, 40) of radius 40.
    b.move_to(60.0, 80.0);
    let preview = b.run(|s, cx| s.preview(&cx.format())).expect("a preview");
    let arc = &preview.strokes[0].pts;
    assert!(arc.len() > 4, "{arc:?}");
    let mid = arc[arc.len() / 2 + 1];
    let r = kentos_num::hypot(mid.x - E - 60.0, mid.y - N - 40.0);
    assert!((r - 40.0).abs() < 1e-6, "{mid:?}");
    b.click(60.0, 80.0);
    b.confirm();
    let road = b
        .doc
        .entities()
        .find(|e| e.base().look.plan_part == Some(PlanPart::Road))
        .cloned()
        .expect("the road");
    let Entity::Polyline(p) = road else {
        panic!("a polyline: {road:?}")
    };
    let pts: Vec<[f64; 2]> = p.pts.iter().map(|q| [q.x - E, q.y - N]).collect();
    assert_eq!(pts, vec![[20.0, 0.0], [20.0, 40.0], [60.0, 80.0]]);
    let bulges = p.bulges.expect("bulges");
    let quarter = 2.0_f64.sqrt() - 1.0;
    assert_eq!(bulges.len(), 3);
    assert!(
        bulges[0].abs() < 1e-12 && bulges[2].abs() < 1e-12,
        "{bulges:?}"
    );
    assert!((bulges[1] + quarter).abs() < 1e-12, "{bulges:?}");
}

/// Paralel yol by a broken road (docs/adr/9255 §42): a road bent at (100, 50) from (80, 0) up to (100, 100) — a
/// slanted segment, then a vertical one; the parallel road on its left keeps the bend, its corner mitred, every vertex
/// `40 + (10 + 10) / 2 = 50` from the segments it follows, and runs from the boundary's south edge to its north edge.
#[test]
fn paralel_yol_follows_a_broken_road_with_its_bend() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    assert!(b.run(|s, cx| s.configure("G", "10", cx)));
    b.click(80.0, 0.0);
    b.click(100.0, 50.0);
    b.click(100.0, 100.0);
    b.confirm();
    b.start("planRoadParallel");
    assert!(b.run(|s, cx| s.configure("A", "40", cx)));
    b.click(98.0, 70.0);
    let roads: Vec<Vec<[f64; 2]>> = b
        .doc
        .entities()
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Road))
        .map(|e| match e {
            Entity::Polyline(p) => p.pts.iter().map(|q| [q.x - E, q.y - N]).collect(),
            _ => Vec::new(),
        })
        .collect();
    assert_eq!(roads.len(), 2, "{:?}", b.said(0));
    let new = &roads[1];
    assert_eq!(new.len(), 3, "{new:?}");
    // Each segment offset left by d = 50 moves by d·(−dy, dx)/len: the slanted one by 50·(−50, 20)/√2900 (x grows 20
    // m for every 50 m of y along it), the vertical one to x = 100 − 50 = 50.
    let len = kentos_num::hypot(20.0, 50.0);
    let (nx, ny) = (-50.0 / len * 50.0, 20.0 / len * 50.0);
    let lower = |y: f64| 80.0 + nx + (y - ny) * 20.0 / 50.0;
    assert!(
        (new[0][1] - 0.0).abs() < 1e-9 && (new[0][0] - lower(0.0)).abs() < 1e-9,
        "{new:?}"
    );
    assert!(
        (new[2][1] - 100.0).abs() < 1e-9 && (new[2][0] - 50.0).abs() < 1e-9,
        "{new:?}"
    );
    // The mitre: on both offset lines.
    let corner = new[1];
    assert!((corner[0] - lower(corner[1])).abs() < 1e-9, "{new:?}");
    assert!((corner[0] - 50.0).abs() < 1e-9, "{new:?}");
}

/// Paralel yol by a curved road (docs/adr/9255 §45): a straight part from (100, 0) up to (100, 20), then a quarter
/// circle about (140, 20) turning right to (140, 60), then east to the boundary at (200, 60). On the curve's inside the
/// parallel road 40 + 10 = 50 away would pass the centre (radius 40 − 50): refused. On its outside it keeps the curve:
/// x = 50 up to (50, 20), then the arc about (140, 20) of radius 90 until the boundary's north edge, y = 100.
#[test]
fn paralel_yol_follows_a_curved_road_with_an_arc_about_the_same_centre() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(100.0, 0.0);
    b.click(100.0, 20.0);
    assert!(b.type_text("A"));
    b.click(140.0, 60.0);
    assert!(b.type_text("A"));
    b.click(200.0, 60.0);
    b.confirm();
    b.start("planRoadParallel");
    assert!(b.run(|s, cx| s.configure("A", "40", cx)));
    // Inside the curve: no room.
    b.click(102.0, 10.0);
    assert!(
        b.last_text().is_some_and(|t| t.contains("çok dar")),
        "{:?}",
        b.said(0)
    );
    // Outside: up x = 50, then the arc of radius 90 about (140, 20) to y = 100.
    b.click(98.0, 10.0);
    let road = b
        .doc
        .entities()
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Road))
        .nth(1)
        .cloned()
        .unwrap_or_else(|| panic!("no parallel road: {:?}", b.said(0)));
    let Entity::Polyline(p) = road else {
        panic!("a polyline: {road:?}")
    };
    let pts: Vec<[f64; 2]> = p.pts.iter().map(|q| [q.x - E, q.y - N]).collect();
    assert_eq!(pts.len(), 3, "{pts:?}");
    // y = 100 on the circle: x = 140 − √(90² − 80²).
    let h = (90.0_f64 * 90.0 - 80.0 * 80.0).sqrt();
    assert!(
        (pts[0][0] - 50.0).abs() < 1e-9 && pts[0][1].abs() < 1e-9,
        "{pts:?}"
    );
    assert!(
        (pts[1][0] - 50.0).abs() < 1e-9 && (pts[1][1] - 20.0).abs() < 1e-9,
        "{pts:?}"
    );
    assert!(
        (pts[2][0] - (140.0 - h)).abs() < 1e-6 && (pts[2][1] - 100.0).abs() < 1e-6,
        "{pts:?}"
    );
    // The arc's bulge: the turn from (50, 20) to there about (140, 20), clockwise: tan(turn / 4).
    let a0 = kentos_num::atan2(0.0, -90.0);
    let a1 = kentos_num::atan2(80.0, -h);
    let bulges = p.bulges.expect("an arc");
    assert!(bulges[0].abs() < 1e-12, "{bulges:?}");
    assert!(
        (bulges[1] - kentos_num::tan((a1 - a0) / 4.0)).abs() < 1e-9,
        "{bulges:?}"
    );
}

/// Yol düzenle's cross-section (docs/adr/9255 §46): Kaldırım 3 m and Refüj 2 m given, a click on the road writes them
/// as its attributes with its width; Kaldırım 0 then takes the sidewalk away, the median kept (Refüj left “—”).
#[test]
fn yol_duzenle_writes_the_sidewalk_and_the_median() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    b.start("planRoadEdit");
    assert!(b.run(|s, cx| s.configure("S", "3", cx)));
    assert!(b.run(|s, cx| s.configure("R", "2 m", cx)));
    assert!(
        !b.run(|s, cx| s.configure("B", "on", cx)),
        "a lane must be a length"
    );
    b.click(101.0, 50.0);
    let attr = |b: &Bench, k: &str| {
        b.doc
            .entities()
            .find(|e| e.base().look.plan_part == Some(PlanPart::Road))
            .and_then(|e| e.base().attrs.get(k).cloned())
    };
    assert_eq!(
        attr(&b, "Kaldirim").as_deref(),
        Some("3"),
        "{:?}",
        b.said(0)
    );
    assert_eq!(attr(&b, "Refuj").as_deref(), Some("2"));
    assert!(b.run(|s, cx| s.configure("S", "0", cx)));
    assert!(b.run(|s, cx| s.configure("R", "", cx)));
    b.click(101.0, 50.0);
    assert_eq!(attr(&b, "Kaldirim"), None);
    assert_eq!(attr(&b, "Refuj").as_deref(), Some("2"));
}

/// Parsellere böl's box method (docs/adr/9255 §51): the left block 95 × 100 m beside the road, Yöntem Kutu and
/// 1500 m²: halved across its longer side to 95 × 50, then (a cut across 95 m would leave a half off the road) along
/// it to 95 × 25: four parcels of 2375 m², each on the road; one undo step.
#[test]
fn parsellere_bol_by_the_box_method_keeps_every_parcel_on_the_road() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    b.start("planParcels");
    assert!(b.run(|s, cx| s.configure("Y", "box", cx)));
    assert!(b.run(|s, cx| s.configure("L", "1500", cx)));
    assert!(b.run(|s, cx| s.configure("C", "6", cx)));
    b.click(50.0, 50.0);
    let areas: Vec<f64> = b
        .doc
        .entities()
        .filter(|e| e.base().layer_id == "parsel")
        .map(|e| {
            kentos_domain::plan_sources::areas_of(e)
                .iter()
                .map(kentos_geometry_core::geom::region::net_area)
                .sum()
        })
        .collect();
    assert_eq!(areas.len(), 4, "{areas:?} {:?}", b.said(0));
    assert!(areas.iter().all(|a| (a - 2375.0).abs() < 1e-6), "{areas:?}");
    assert_eq!(b.doc.undo().as_deref(), Some("Parsellere böl"));
}

/// Yay üç nokta (docs/adr/9255 §52): A twice, then from (20, 0) a click at (40, 10) the arc passes through and one at
/// (60, 0) its end: the arc's sagitta is 10 over a half chord of 20, bowing left of travel, bulge −10/20 = −0.5; Esc
/// after a through point takes the point back, not the road's last point.
#[test]
fn yay_through_a_point_draws_the_arc_by_three_points() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(20.0, 0.0);
    assert!(b.type_text("A"));
    assert!(b.type_text("A"));
    b.click(30.0, 30.0);
    assert!(
        b.run(|s, cx| s.cancel(cx)),
        "Esc takes the through point back"
    );
    assert_eq!(b.points(), 1);
    b.click(40.0, 10.0);
    assert_eq!(b.points(), 1, "a through point is no vertex");
    b.click(60.0, 0.0);
    b.confirm();
    let road = b
        .doc
        .entities()
        .find(|e| e.base().look.plan_part == Some(PlanPart::Road))
        .cloned()
        .expect("the road");
    let Entity::Polyline(p) = road else {
        panic!("a polyline: {road:?}")
    };
    let pts: Vec<[f64; 2]> = p.pts.iter().map(|q| [q.x - E, q.y - N]).collect();
    assert_eq!(pts, vec![[20.0, 0.0], [60.0, 0.0]]);
    let bulges = p.bulges.expect("bulges");
    assert!(
        (bulges[0] + 0.5).abs() < 1e-12 && bulges[1] == 0.0,
        "{bulges:?}"
    );
}

/// Kullanım's tag weighs the block under the cursor (docs/adr/9255 §53): the east block dwellings at KAKS 1 (people
/// for EK-2), İlkokul chosen, the cursor over the west block: the tag says İlkokul's row goes from short to over,
/// worked out by the plan's analysis with that block's use read as İlkokul.
#[test]
fn kullanim_says_what_the_use_does_to_the_plan_before_the_click() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.click(100.0, 0.0);
    b.click(100.0, 100.0);
    b.confirm();
    let east = b
        .doc
        .entities()
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Block))
        .find(|e| match e {
            Entity::Polygon(p) => p.pts.iter().all(|q| q.x - E > 100.0),
            _ => false,
        })
        .map(|e| b.doc.uid(Slot(e.base().id)).expect("a uid").to_string())
        .expect("the east block");
    let result = kentos_native_application::zoning_uses::execute(
        &mut kentos_native_application::ExecutionContext::new(&mut b.doc),
        kentos_commands::ZoningAreasAssign {
            uids: vec![east],
            usage: Some(Some("konut".into())),
            order: None,
            floors: None,
            height: None,
            taks: None,
            kaks: Some(Some(1.0)),
            front: None,
            side: None,
            rear: None,
            sign_layer_id: None,
            expected_revision: None,
        },
    );
    assert!(
        matches!(result, kentos_commands::CommandResult::Completed { .. }),
        "{result:?}"
    );
    b.start("planUse");
    assert!(b.type_text("ilk"));
    b.move_to(50.0, 50.0);
    let lines = b
        .run(|s, cx| s.preview(&cx.format()))
        .and_then(|p| p.tag)
        .map(|t| t.lines)
        .unwrap_or_default();
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("İlkokul: ") && l.contains("eksik → ") && l.ends_with("fazla")),
        "{lines:?}"
    );
}

/// Parsellere böl's skeleton method (docs/adr/9255 §54): roads 10 m wide at x = 20 and 100 and y = 20 and 80 leave a
/// block 70 × 50 m in the middle, its corners cut 5 m by the plan's rule. The corners go to the longer south and north
/// edges, whose strips are 25 m deep and, at 15 m a parcel, cut every 17.5 m: eight parcels, every one on a road, the
/// four at the corners on two and short of the cut corner's 12.5 m². The settings the method does not read are not
/// shown.
#[test]
fn parsellere_bol_by_the_skeleton_gives_every_parcel_a_road_and_the_corners_to_the_longer_edge() {
    let mut b = bench("planPart");
    b.click(100.0, 0.0);
    b.start("planRoadAxis");
    b.type_text("G");
    b.type_text("10");
    for (a, c) in [
        ((20.0, 0.0), (20.0, 100.0)),
        ((100.0, 0.0), (100.0, 100.0)),
        ((0.0, 20.0), (200.0, 20.0)),
        ((0.0, 80.0), (200.0, 80.0)),
    ] {
        b.click(a.0, a.1);
        b.click(c.0, c.1);
        b.confirm();
    }
    b.start("planParcels");
    assert!(b.run(|s, cx| s.configure("Y", "skeleton", cx)));
    assert!(b.run(|s, cx| s.configure("C", "15", cx)));
    let keys: Vec<String> = b.run(|s, cx| {
        s.settings(&cx.format())
            .into_iter()
            .map(|g| g.key.to_string())
            .collect()
    });
    assert!(
        !keys.iter().any(|k| k == "L" || k == "S" || k == "K"),
        "{keys:?}"
    );
    b.move_to(60.0, 50.0);
    let preview = b.run(|s, cx| s.preview(&cx.format())).expect("a preview");
    assert_eq!(preview.areas.len(), 8, "{:?}", b.said(0));
    b.click(60.0, 50.0);
    let mut areas: Vec<f64> = b
        .doc
        .entities()
        .filter(|e| e.base().layer_id == "parsel")
        .map(|e| {
            kentos_domain::plan_sources::areas_of(e)
                .iter()
                .map(kentos_geometry_core::geom::region::net_area)
                .sum()
        })
        .collect();
    areas.sort_by(f64::total_cmp);
    assert_eq!(areas.len(), 8, "{areas:?} {:?}", b.said(0));
    assert!(
        areas[..4].iter().all(|a| (a - 425.0).abs() < 1e-6)
            && areas[4..].iter().all(|a| (a - 437.5).abs() < 1e-6),
        "{areas:?}"
    );
    assert_eq!(b.doc.undo().as_deref(), Some("Parsellere böl"));
}
