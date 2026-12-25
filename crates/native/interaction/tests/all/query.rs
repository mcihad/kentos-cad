//! Sorgu of docs/adr/0141 through the session, over the native document:
//! Mesafe ölç's fixed first point, Alan hesapla's İçine tıkla and Alan olarak
//! çiz, and Dik ayak ölç. The drawing (fixtures/interaction/v1/areas.kcad):
//! parcels 1 and 2 of 10 × 10 m overlapping, a circle, four lines closing a
//! 10 × 10 m square at x −28…−18, y −15…−5, parcel 8 of 10 × 10 m at x 18…28
//! with a 4 × 4 m hole, a square on the locked layer, a line across parcel 1.
//! Expected values are worked out by hand.

use crate::common;

use common::{Bench, E, N};
use kentos_commands::Entity;
use kentos_interaction::{Format, Level, measures};

const AREAS: &str = include_str!("../../../../../fixtures/interaction/v1/areas.kcad");

fn bench(tool: &str) -> Bench {
    let mut b = Bench::on(AREAS);
    b.draft.snap = false;
    b.start(tool);
    b
}

fn clicks(b: &mut Bench, pts: &[[f64; 2]]) {
    for &[de, dn] in pts {
        b.click(de, dn);
    }
}

fn preview(b: &Bench) -> kentos_interaction::Preview {
    b.session.preview(&Format::default()).expect("a tool runs")
}

fn tag(b: &Bench) -> Vec<String> {
    preview(b).tag.expect("a tag").lines
}

/// The messages said since `before` (a log length), without the echoes of taken points.
fn said(b: &Bench, before: usize) -> Vec<String> {
    b.said(before)
        .into_iter()
        .map(|(_, text)| text.to_owned())
        .filter(|text| !text.starts_with("  X "))
        .collect()
}

// ── Mesafe ölç: Sabit ilk nokta ─────────────────────────────────────────────

#[test]
fn a_fixed_first_point_measures_every_point_from_it() {
    let mut b = bench("measure");
    assert_eq!(b.options(), ["S"]);
    assert!(b.type_text("s"), "the switch answers to its letter");
    assert!(b.memory.measure_fixed, "kept in the session's memory");
    assert_eq!(
        b.session.prompt().text(),
        "Mesafe ölç: ilk noktayı belirtin [Sabit ilk nokta (S): açık]"
    );
    b.click(-14.0, 4.0);
    assert_eq!(
        b.session.prompt().text(),
        "Mesafe ölç: sonraki noktayı belirtin [Sabit ilk nokta (S): açık / Geri (G)]"
    );
    let before = b.log.len();
    b.click(-14.0, 10.0);
    // 6 m due north of the first point: 100 grads from east.
    assert_eq!(said(&b, before), ["1: 6.000 m, açı 100.0000 g"]);
    assert_eq!(b.last_level(), Some(Level::Info));
    let before = b.log.len();
    b.click(-8.0, 4.0);
    // Not from the point before (that would be 8.485 m): from the first, 6 m due east.
    assert_eq!(said(&b, before), ["2: 6.000 m, açı 0.0000 g"]);
    let before = b.log.len();
    b.click(-6.0, 12.0);
    // 8 east, 8 north: √128, 50 g.
    assert_eq!(said(&b, before), ["3: 11.314 m, açı 50.0000 g"]);
    assert_eq!(b.points(), 4);
    assert_eq!(b.options(), ["S", "G", "Enter"]);
    // Beside the cursor: the distance and angle from the first point, no total.
    b.move_to(-14.0, 16.0);
    assert_eq!(tag(&b), ["12.000 m", "Açı 90.0000°"]);
    // The preview is rays from the first point, not a chain.
    let p = preview(&b);
    assert!(p.path.is_empty() && p.ring.is_none());
    let first = rel_pt(-14.0, 4.0);
    let rays: Vec<_> = p
        .strokes
        .iter()
        .filter(|s| s.pts.first() == Some(&first))
        .collect();
    assert_eq!(rays.len(), 4, "three rays taken and the cursor's");
    assert_eq!(p.strokes.len(), 4);
    assert_eq!(
        p.labels.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(),
        ["1", "2", "3"],
        "the rays are numbered as the log numbers them"
    );
    // Enter ends: no total is said, nothing is written.
    let before = b.log.len();
    let revision = b.doc.revision();
    b.confirm();
    assert!(said(&b, before).is_empty(), "{:?}", said(&b, before));
    assert_eq!(b.doc.revision(), revision);
    assert!(
        b.session.is_running() && b.points() == 0,
        "the tool waits for the next run"
    );
    // The switch is remembered from run to run.
    assert!(
        b.session
            .prompt()
            .text()
            .ends_with("[Sabit ilk nokta (S): açık]")
    );
}

fn rel_pt(de: f64, dn: f64) -> kentos_interaction::Vec2 {
    kentos_interaction::Vec2::new(E + de, N + dn)
}

#[test]
fn a_fixed_first_point_takes_typed_points_from_the_first_and_has_no_arcs() {
    let mut b = bench("measure");
    b.type_text("S");
    b.click(-14.0, 4.0);
    // Yay and Uzunluk do not apply to rays.
    assert!(!b.type_text("y") && !b.type_text("U"));
    // A relative point is relative to the first point, twice over.
    let before = b.log.len();
    assert!(b.type_text("@3,4"));
    assert!(b.type_text("@3,4"));
    assert_eq!(
        said(&b, before),
        ["1: 5.000 m, açı 59.0334 g", "2: 5.000 m, açı 59.0334 g"]
    );
    // Geri takes the last ray back.
    assert!(b.type_text("g"));
    assert_eq!(b.points(), 2);
    // S turns it off and starts the run over: a chain again.
    assert!(b.type_text("s"));
    assert!(!b.memory.measure_fixed);
    assert_eq!(b.points(), 0);
    assert_eq!(b.options(), ["S"]);
    b.click(-14.0, 4.0);
    assert_eq!(
        b.options(),
        ["Y", "U", "İ", "A", "G"],
        "the chain's own options, none for the switch"
    );
}

#[test]
fn a_chain_is_measured_as_it_always_was_and_the_switch_is_not_offered_mid_run() {
    let mut b = bench("measure");
    clicks(&mut b, &[[-14.0, 4.0], [-14.0, 10.0]]);
    assert_eq!(b.options(), ["Y", "U", "İ", "A", "G", "Enter"]);
    assert!(!b.type_text("s"), "not offered now: it would drop the run");
    b.click(-8.0, 10.0);
    b.confirm();
    assert_eq!(b.last_text(), Some("Toplam uzunluk 12.000 m (2 kenar)"));
}

// ── Alan hesapla: İçine tıkla and Alan olarak çiz ───────────────────────────

#[test]
fn a_click_inside_a_region_measures_it_and_nothing_is_written() {
    let mut b = bench("area");
    assert!(b.type_text("i"));
    assert!(b.memory.area_inside);
    assert_eq!(
        b.session.prompt().text(),
        "Alan hesapla: alanı ölçülecek bölgenin içine tıklayın [İçine tıkla (I): açık]"
    );
    // The four lines close a 10 × 10 m square: area and perimeter, as a ring drawn.
    b.move_to(-23.0, -10.0);
    let p = preview(&b);
    assert_eq!(p.areas.len(), 1, "the region under the cursor is filled");
    assert_eq!(
        p.tag.expect("a tag").lines,
        ["Alan 100.00 m²", "Çevre 40.000 m"]
    );
    let before = b.log.len();
    b.click(-23.0, -10.0);
    assert_eq!(said(&b, before), ["Alan 100.00 m²   Çevre 40.000 m"]);
    assert_eq!(b.last_level(), Some(Level::Success));
    assert!(!b.doc.can_undo(), "a measurement writes nothing");
    assert_eq!(b.points(), 0, "no corner is taken");
    // Where no closed region is, the tool says so.
    let before = b.log.len();
    b.click(-40.0, 0.0);
    assert_eq!(
        said(&b, before),
        ["Tıklanan noktayı çevreleyen kapalı bölge yok."]
    );
    assert_eq!(b.last_level(), Some(Level::Warn));
    // İçine tıkla off again: corners once more, and the chip is gone with it.
    assert!(b.type_text("I"));
    assert!(!b.memory.area_inside);
    b.click(-14.0, 4.0);
    assert_eq!(b.points(), 1);
}

#[test]
fn islands_are_holes_of_the_area_and_count_in_the_perimeter() {
    let mut b = bench("area");
    b.type_text("i");
    // Parcel 8 with its 4 × 4 m hole: 100 − 16 m² net; the perimeter is its outer
    // ring's 40 m and the hole's 16 m, as a polygon's (holes included, as in GIS).
    b.move_to(19.0, -10.0);
    assert_eq!(
        tag(&b),
        ["Alan 84.00 m²", "Çevre 56.000 m", "1 ada"],
        "the label says what the click would measure"
    );
    let before = b.log.len();
    b.click(19.0, -10.0);
    assert_eq!(said(&b, before), ["Alan 84.00 m²   Çevre 56.000 m"]);
    // In the hole itself: its own region.
    let before = b.log.len();
    b.click(23.0, -10.0);
    assert_eq!(said(&b, before), ["Alan 16.00 m²   Çevre 16.000 m"]);
}

#[test]
fn alan_olarak_ciz_writes_the_last_measured_region_in_one_named_step() {
    let mut b = bench("area");
    assert_eq!(b.options(), ["I"], "no chip before a measurement");
    b.type_text("i");
    b.click(19.0, -10.0);
    assert_eq!(
        b.session.prompt().text(),
        "Alan hesapla: alanı ölçülecek bölgenin içine tıklayın [İçine tıkla (I): açık / Alan olarak çiz (A)]"
    );
    b.doc.set_active_layer("cizim");
    let count = b.doc.entities().count();
    let before = b.log.len();
    assert!(b.type_text("a"));
    assert_eq!(said(&b, before), ["Alan olarak çizildi: 84.00 m²."]);
    assert_eq!(b.last_level(), Some(Level::Success));
    assert_eq!(b.doc.entities().count(), count + 1);
    let Entity::Polygon(p) = b.newest().clone() else {
        panic!("a closed area");
    };
    assert_eq!(p.base.layer_id, "cizim", "the active layer");
    assert_eq!(
        p.holes.as_ref().map(Vec::len),
        Some(1),
        "the island stays a hole"
    );
    let (area, length) = measures(b.newest());
    assert!((area.expect("an area") - 84.0).abs() < 1e-9);
    assert!((length.expect("a perimeter") - 56.0).abs() < 1e-9);
    // One undo step, named after the chip.
    assert_eq!(b.doc.undo().as_deref(), Some("Alan olarak çiz"));
    assert_eq!(b.doc.entities().count(), count);
    // The chip stays until the next measurement: the next one replaces the region.
    assert!(b.session.prompt().keys().contains(&"A"));
    b.click(-23.0, -10.0);
    assert!(b.type_text("a"));
    assert_eq!(b.last_text(), Some("Alan olarak çizildi: 100.00 m²."));
}

#[test]
fn alan_olarak_ciz_is_refused_as_the_polygon_command_refuses() {
    let mut b = bench("area");
    b.type_text("i");
    b.click(-23.0, -10.0);
    b.doc.set_active_layer("kilitli");
    let count = b.doc.entities().count();
    let steps = b.doc.can_undo();
    b.type_text("a");
    assert_eq!(b.last_level(), Some(Level::Warn));
    assert_eq!(b.doc.entities().count(), count, "nothing is written");
    assert_eq!(b.doc.can_undo(), steps, "and no step is left behind");
}

#[test]
fn a_ring_drawn_by_its_corners_can_be_drawn_too_until_the_next_starts() {
    let mut b = bench("area");
    clicks(
        &mut b,
        &[
            [-14.0, 4.0],
            [-8.0, 4.0],
            [-8.0, 10.0],
            [-14.0, 10.0],
            [-14.0, 4.0],
        ],
    );
    assert_eq!(b.last_text(), Some("Alan 36.00 m²   Çevre 24.000 m"));
    assert_eq!(b.options(), ["I", "A"]);
    // Shown dashed while it waits.
    assert_eq!(preview(&b).areas.len(), 1);
    // The next ring's first corner ends it.
    b.click(-14.0, 4.0);
    // Line mode's A is Akış (docs/adr/0161 §3): Alan olarak çiz is offered no more.
    assert!(!b.session.prompt().text().contains("Alan olarak çiz"));
    assert!(preview(&b).areas.is_empty());
    b.session.exit();
    // A new run starts without one.
    b.start("area");
    assert_eq!(b.options(), ["I"]);
}

// ── Dik ayak ölç ────────────────────────────────────────────────────────────
