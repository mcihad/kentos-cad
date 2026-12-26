//! The move, copy, rotate, scale and mirror tools through the session, over
//! the native document: the behaviour of the web's `SelectionFirstTool` and
//! its tools that the interaction traces fix, one rule per test
//! (docs/adr/0037). The drawing is the traces' `objects.kcad`: lines 1–3,
//! the closed area 4, the point 5, a line on a locked layer (6) and one on a
//! hidden layer (7). Expected values are worked out by hand.

use crate::common;

use common::{Bench, rel};
use kentos_commands::Entity;
use kentos_domain::Slot;
use kentos_interaction::Level;

const OBJECTS: &str = include_str!("../../../../../fixtures/interaction/v1/objects.kcad");

/// The objects drawing with nothing running and snapping off; `selected` selected.
fn bench(selected: &[u32]) -> Bench {
    let mut b = Bench::on(OBJECTS);
    b.draft.snap = false;
    b.selection.set(selected.iter().map(|s| Slot(*s)));
    b
}

fn line(b: &Bench, slot: u32) -> [[f64; 2]; 2] {
    let Some(Entity::Line(l)) = b.doc.get(Slot(slot)) else {
        panic!("line {slot}");
    };
    [rel(l.a), rel(l.b)]
}

fn near(a: [[f64; 2]; 2], b: [[f64; 2]; 2]) -> bool {
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .all(|(x, y)| (x - y).abs() < 1e-9)
}

// ── Picking ─────────────────────────────────────────────────────────────────

#[test]
fn without_a_selection_the_tool_picks_first() {
    let mut b = bench(&[]);
    b.start("move");
    assert_eq!(
        b.session.prompt().text(),
        "Taşı: nesnelere tıklayın ya da pencereyle seçin (0 seçili) [Bitir (Enter)]"
    );
    // A click adds one object; Shift takes it out again.
    b.click(-16.0, -12.0);
    assert_eq!(b.selected(), [1]);
    assert!(
        b.session
            .prompt()
            .text()
            .ends_with("(1 seçili) [Seçimi tamamla (Enter)]")
    );
    b.click(-16.0, -12.0);
    assert_eq!(b.selected(), [1], "again changes nothing");
    b.shift = true;
    b.click(-16.0, -12.0);
    b.shift = false;
    assert!(b.selected().is_empty());
    // Hovering names what a click would pick.
    b.move_to(-16.0, -12.0);
    assert_eq!(b.selection.hover(), Some(Slot(1)));
    // Two clicks add what their window holds (left to right: wholly inside).
    b.click(-16.0, -12.0);
    b.window([-26.0, 2.0], [-10.0, 16.0]);
    assert_eq!(b.selected(), [1, 4]);
    assert!(
        b.session.select_box().is_none(),
        "the box is gone once it took them"
    );
    // Typed text means nothing while picking.
    assert!(!b.type_text("@1,1"));
    // Enter with something selected: on to the base point.
    b.confirm();
    assert_eq!(
        b.session.prompt().text(),
        "Taşı: 2 nesne için temel noktayı belirtin [Yer değiştirme (Y) / Koordinat farkı gir (Enter)]"
    );
    assert_eq!(b.selection.hover(), None);
}

#[test]
fn enter_with_nothing_selected_leaves() {
    let mut b = bench(&[]);
    b.start("rotate");
    b.confirm();
    assert_eq!(b.session.tool_id(), "select");
}

#[test]
fn the_box_shows_while_it_is_drawn() {
    let mut b = bench(&[]);
    b.start("mirror");
    b.click(10.0, 0.0);
    b.move_to(-10.0, -10.0);
    let shown = b.session.select_box().expect("a box");
    assert!(shown.crossing(), "right to left");
}

// ── Taşı, Kopyala ───────────────────────────────────────────────────────────

#[test]
fn locked_objects_have_no_transformed_ghost_and_stay_put_on_apply() {
    for tool in ["move", "copy"] {
        let mut b = bench(&[1, 6]);
        let locked = b.doc.get(Slot(6)).cloned();
        b.start(tool);
        b.click(0., 0.);
        b.move_to(3., 2.);
        let preview = b.session.preview(&Default::default()).unwrap();
        let ghosts: Vec<_> = preview
            .strokes
            .iter()
            .filter(|s| s.dash == Some([4., 3.]))
            .collect();
        assert_eq!(
            ghosts.len(),
            1,
            "{tool}: only the editable line can move or copy"
        );
        let p = ghosts[0].pts[0];
        assert_eq!([p.x - 487000., p.y - 4420000.], [-21., -10.]);
        b.click(3., 2.);
        assert_eq!(b.doc.get(Slot(6)).cloned(), locked);
        assert!(b.doc.undo().is_some());
        assert_eq!(b.doc.get(Slot(6)).cloned(), locked);
    }
}

#[test]
fn source_move_previews_the_associative_hatch_without_writing_and_copy_does_not_move_it() {
    for (tool, select_hatch) in [("move", false), ("move", true), ("copy", false)] {
        let mut b = bench(&[]);
        b.start("hatch");
        b.click(-20., 9.);
        b.session.leave_document();
        let hatch = b
            .doc
            .entities()
            .find_map(|e| matches!(e, Entity::Hatch(_)).then_some(Slot(e.base().id)));
        let hatch = hatch.expect("an associative hatch");
        let before = b.doc.to_snapshot_v2();
        b.selection.set([Slot(4)]);
        if select_hatch {
            b.selection.set([Slot(4), hatch]);
        }
        b.start(tool);
        b.click(-24., 4.);
        b.move_to(-21., 6.);
        let preview = b.session.preview(&Default::default()).unwrap();
        assert_eq!(b.doc.to_snapshot_v2(), before, "preview must not write");
        let linked = preview
            .strokes
            .iter()
            .any(|s| s.tone == kentos_interaction::Tone::Snap);
        assert_eq!(
            linked,
            tool == "move" && !select_hatch,
            "copies leave original followers; an already correctly transformed selected hatch needs no derived edit"
        );
        assert_eq!(!preview.hatch.is_empty(), tool == "move" && !select_hatch);
        if select_hatch {
            assert_eq!(
                preview
                    .strokes
                    .iter()
                    .filter(|s| s.dash == Some([4., 3.]))
                    .count(),
                2,
                "one source and one selected hatch; no extra derived ghost when following changes nothing"
            );
        }
        let was = b.doc.get(hatch).cloned();
        b.click(-21., 6.);
        assert_eq!(b.doc.get(hatch).cloned() != was, tool == "move");
        assert!(b.doc.undo().is_some());
        assert_eq!(b.doc.to_snapshot_v2(), before);
    }
}

#[test]
fn a_selection_moves_by_its_base_and_target_in_one_step() {
    let mut b = bench(&[1]);
    b.start("move");
    assert_eq!(
        b.session.prompt().text(),
        "Taşı: 1 nesne için temel noktayı belirtin [Yer değiştirme (Y) / Koordinat farkı gir (Enter)]"
    );
    b.click(-24.0, -12.0);
    assert_eq!(
        b.session.prompt().text(),
        "Taşı: ikinci noktayı belirtin [İlk noktayı yer değiştirme say (Enter)]"
    );
    // The preview: the line's ghost where it would go, dashed, and the line from the base.
    b.move_to(-20.0, -10.0);
    let preview = b.session.preview(&Default::default()).expect("a preview");
    assert!(preview.strokes.iter().any(|s| s.dash == Some([4.0, 3.0])));
    assert!(
        preview
            .strokes
            .iter()
            .any(|s| s.dash.is_none() && s.pts.len() == 2)
    );
    assert_eq!(
        preview.tag.as_ref().map(|t| t.lines.clone()),
        Some(vec!["4.472 m".to_owned()])
    );
    let before = b.log.len();
    assert!(b.type_text("@12.5,-7.25"));
    assert!(near(line(&b, 1), [[-11.5, -19.25], [4.5, -19.25]]));
    assert_eq!(
        b.said(before),
        [(Level::Success, "1 nesne taşındı: ΔX 12.500  ΔY -7.250")]
    );
    assert_eq!(b.session.tool_id(), "select", "the move leaves");
    assert!(b.selected().is_empty(), "nothing stays selected");
    assert_eq!(b.selection.previous(), [Slot(1)], "it is the previous set");
    assert_eq!(b.doc.undo().as_deref(), Some("Taşı"));
    assert!(near(line(&b, 1), [[-24.0, -12.0], [-8.0, -12.0]]));
}

#[test]
fn copies_are_left_at_every_point_until_enter() {
    let mut b = bench(&[5]);
    b.start("copy");
    b.click(20.0, -8.0);
    assert_eq!(
        b.session.prompt().text(),
        "Kopyala: ikinci noktayı belirtin [Dizi (A) / İlk noktayı yer değiştirme say (Enter)]"
    );
    assert_eq!(b.options(), ["A", "Enter"]);
    assert!(b.type_text("@0,4"));
    assert!(b.type_text("@0,8"));
    assert_eq!(b.doc.len(), 9);
    let Entity::Point(p) = b.newest() else {
        panic!("a point");
    };
    assert_eq!(rel(p.p), [20.0, 0.0], "each copy from the base");
    assert_eq!(
        b.last_text(),
        Some("1 nesne kopyalandı: ΔX 0.000  ΔY 8.000")
    );
    assert_eq!(b.session.tool_id(), "copy", "still copying");
    b.confirm();
    assert_eq!(b.session.tool_id(), "select");
    assert_eq!(b.doc.undo().as_deref(), Some("Kopyala"));
    assert_eq!(b.doc.len(), 8, "one step per copy");
}

// ── Döndür ──────────────────────────────────────────────────────────────────

#[test]
fn rotate_by_a_typed_angle_or_as_a_copy() {
    let mut b = bench(&[1]);
    b.start("rotate");
    assert_eq!(
        b.session.prompt().text(),
        "Döndür: dönme merkezini belirtin"
    );
    b.click(-24.0, -12.0);
    assert_eq!(
        b.session.prompt().text(),
        "Döndür: açıyı yazın (grad, saat yönü tersine) ya da bir nokta gösterin [Referans (R) / Kopya (K): kapalı]"
    );
    assert!(b.type_text("k"), "Kopya turns on");
    assert!(b.session.prompt().text().ends_with("Kopya (K): açık]"));
    // The drawing's angles are grads: 100g is a quarter turn counter-clockwise.
    let before = b.log.len();
    assert!(b.type_text("100"));
    assert_eq!(
        b.said(before),
        [(Level::Success, "1 nesne 100.0000g döndürüldü (kopya).")]
    );
    assert_eq!(b.doc.len(), 8, "a copy");
    let Entity::Line(l) = b.newest() else {
        panic!("a line");
    };
    assert!(near([rel(l.a), rel(l.b)], [[-24.0, -12.0], [-24.0, 4.0]]));
    assert!(
        near(line(&b, 1), [[-24.0, -12.0], [-8.0, -12.0]]),
        "the original stays"
    );
    assert_eq!(b.session.tool_id(), "select");
}

#[test]
fn rotate_by_a_reference_direction() {
    let mut b = bench(&[2]);
    b.start("rotate");
    b.click(0.0, 4.0);
    assert!(b.type_text("R"));
    assert_eq!(
        b.session.prompt().text(),
        "Döndür: referans doğrultunun ilk noktasını gösterin ya da referans açıyı yazın"
    );
    // The line's own direction as the reference, then north: it turns onto north.
    b.click(0.0, 4.0);
    b.click(24.0, 16.0);
    assert_eq!(
        b.session.prompt().text(),
        "Döndür: yeni doğrultuyu gösterin ya da yeni açıyı yazın [Noktalar (N) / Kopya (K): kapalı]"
    );
    // Directions are from east in grads: 100 is north.
    assert!(b.type_text("100"));
    let [a, e] = line(&b, 2);
    assert!((a[0] - 0.0).abs() < 1e-9 && (a[1] - 4.0).abs() < 1e-9);
    assert!(e[0].abs() < 1e-9, "north of the centre: {e:?}");
    assert!((e[1] - 4.0 - (kentos_num::hypot(24.0f64, 12.0))).abs() < 1e-9);
}

// ── Ölçekle ─────────────────────────────────────────────────────────────────

#[test]
fn scale_by_a_factor_and_by_reference() {
    let mut b = bench(&[1]);
    b.start("scale");
    b.click(-24.0, -12.0);
    assert_eq!(
        b.session.prompt().text(),
        "Ölçekle: ölçek faktörünü yazın ya da referans uzunluk için bir nokta gösterin [Referans (R) / Kopya (K): kapalı]"
    );
    let before = b.log.len();
    assert!(b.type_text("0"), "taken, with a warning");
    assert_eq!(
        b.said(before),
        [(Level::Warn, "Ölçek faktörü sıfırdan büyük olmalı.")]
    );
    assert!(b.type_text("2"));
    assert!(near(line(&b, 1), [[-24.0, -12.0], [8.0, -12.0]]));
    assert_eq!(b.last_text(), Some("1 nesne 2.0000 faktörüyle ölçeklendi."));

    // By reference: 32 m (the line as it is now) becomes 8 m.
    b.selection.set([Slot(1)]);
    b.start("scale");
    b.click(-24.0, -12.0);
    assert!(b.type_text("r"));
    b.click(-24.0, -12.0);
    b.click(8.0, -12.0);
    assert_eq!(
        b.session.prompt().text(),
        "Ölçekle: yeni uzunluğu temel noktadan gösterin ya da yazın [Noktalar (N) / Kopya (K): kapalı]"
    );
    b.move_to(-12.0, -12.0);
    let preview = b.session.preview(&Default::default()).expect("a preview");
    assert_eq!(
        preview.tag.map(|t| t.lines),
        Some(vec!["Faktör 0.3750".to_owned()])
    );
    assert!(b.type_text("8"));
    assert!(near(line(&b, 1), [[-24.0, -12.0], [-16.0, -12.0]]));
    assert_eq!(b.last_text(), Some("1 nesne 0.2500 faktörüyle ölçeklendi."));
}

// ── Aynala ──────────────────────────────────────────────────────────────────

#[test]
fn mirror_copies_or_turns_the_source_over() {
    let mut b = bench(&[1]);
    b.start("mirror");
    assert_eq!(
        b.session.prompt().text(),
        "Aynala: simetri ekseninin ilk noktasını belirtin [Yazılar (Y): okunur]"
    );
    b.click(0.0, -20.0);
    b.click(0.0, 0.0);
    // The last question, its default Hayır: nothing is written until it is answered.
    assert_eq!(
        b.session.prompt().text(),
        "Aynala: kaynak nesneler silinsin mi? (Enter: hayır) [Evet (E) / Hayır (H)]"
    );
    assert_eq!(b.doc.len(), 7);
    b.confirm();
    assert!(!b.session.is_running());
    assert_eq!(b.doc.len(), 8, "a mirrored copy");
    let Entity::Line(l) = b.newest() else {
        panic!("a line");
    };
    assert!(near([rel(l.a), rel(l.b)], [[24.0, -12.0], [8.0, -12.0]]));
    assert_eq!(
        b.last_text(),
        Some("1 nesnenin simetriği kopya olarak oluşturuldu.")
    );
    // Evet, by its standard key too: the source itself turns over, in place.
    b.selection.set([Slot(1)]);
    b.start("mirror");
    b.click(0.0, -20.0);
    b.click(0.0, 0.0);
    assert!(b.type_text("y"));
    assert_eq!(b.doc.len(), 8, "no copy");
    assert!(near(line(&b, 1), [[24.0, -12.0], [8.0, -12.0]]));
    assert_eq!(b.doc.undo().as_deref(), Some("Aynala"));
}

// ── Kilitli katman ──────────────────────────────────────────────────────────

#[test]
fn locked_objects_stay_and_alone_are_refused() {
    let mut b = bench(&[1, 6]);
    b.start("copy");
    b.click(0.0, 0.0);
    let before = b.log.len();
    assert!(b.type_text("@0,4"));
    assert_eq!(
        b.said(before),
        [
            (
                Level::Warn,
                "1 nesne kilitli katmanda olduğu için atlandı. Değiştirmek için katmanın kilidini Katmanlar panelinden açın."
            ),
            (Level::Success, "1 nesne kopyalandı: ΔX 0.000  ΔY 4.000"),
        ]
    );
    assert_eq!(b.doc.len(), 8, "only the unlocked one is copied");
    b.confirm();

    let mut b = bench(&[6]);
    b.start("move");
    b.click(0.0, 0.0);
    let before = b.log.len();
    let revision = b.doc.revision();
    assert!(b.type_text("@0,4"));
    assert_eq!(
        b.said(before),
        [(
            Level::Warn,
            "1 nesne kilitli katmanda olduğu için atlandı. Değiştirmek için katmanın kilidini Katmanlar panelinden açın."
        )]
    );
    assert_eq!(b.doc.revision(), revision, "nothing written");
    assert_eq!(
        b.session.tool_id(),
        "select",
        "the move leaves all the same"
    );
}

/// UR-110: the mirror axis's second point on its first: said, the first point kept; another point then mirrors.
#[test]
fn a_mirror_axis_of_one_point_is_said() {
    let mut b = bench(&[1]);
    b.start("mirror");
    b.click(0.0, -20.0);
    b.click(0.0, -20.0);
    assert_eq!(
        b.last_text(),
        Some("Simetri ekseninin iki noktası farklı olmalı; ikinci noktayı yeniden belirtin.")
    );
    assert_eq!(b.doc.len(), 7, "nothing written");
    b.click(0.0, 0.0);
    assert!(b.type_text("H"));
    assert_eq!(b.doc.len(), 8);
}
