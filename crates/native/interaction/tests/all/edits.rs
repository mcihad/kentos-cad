//! The edge, corner and object modify tools through the session, over the
//! native document: the behaviour of the web's `EdgePickTool` family and of
//! `JoinTool` and `ExplodeTool` that the interaction traces fix, one rule per
//! test (docs/adr/0047). The drawing is the traces' `edits.kcad`: the lines
//! 1 and 2 crossing at (−20, 12), the boundary 3 at x = −4, the L-shaped
//! polyline 4 with its corner at (0, 4), the lines 5 and 6 meeting at
//! (14, 4), the line 7 to break, the lines 8 and 9 meeting at (8, −4), the
//! closed area 10, the 10 m line 11, the line 12 and the line 13 on a locked
//! layer. Expected values are worked out by hand.

use crate::common;

use common::{Bench, rel};
use kentos_commands::Entity;
use kentos_domain::Slot;
use kentos_interaction::{Level, MarkerShape, Tone};

const EDITS: &str = include_str!("../../../../../fixtures/interaction/v1/edits.kcad");

/// The drawing with nothing running and snapping off; `selected` selected.
fn bench(selected: &[u32]) -> Bench {
    let mut b = Bench::on(EDITS);
    b.draft.snap = false;
    b.selection.set(selected.iter().map(|s| Slot(*s)));
    b
}

#[test]
fn corner_refusals_keep_the_specific_locked_layer_or_curve_reason_without_writing() {
    let mut b = bench(&[]);
    b.start("fillet");
    let before = b.doc.to_snapshot_v2();
    b.click(8., -15.);
    let message = b.last_text().unwrap();
    assert!(
        message.contains("kilitli") && message.contains("Katmanlar"),
        "{message}"
    );
    assert_eq!(b.doc.to_snapshot_v2(), before);
    let mut b = Bench::on(include_str!(
        "../../../../../fixtures/interaction/v1/tools.kcad"
    ));
    b.draft.snap = false;
    b.start("fillet");
    // Circles now participate in fillets; a legacy fit spline still refuses
    // explicitly instead of turning into a sampled polyline.
    let slot=b.doc.add(serde_json::from_value(serde_json::json!({"kind":"spline","id":0,"layerId":"cizim","attrs":{},"pts":[{"x":487030.,"y":4420020.},{"x":487035.,"y":4420020.},{"x":487040.,"y":4420020.}],"closed":false})).unwrap()).unwrap();
    b.spatial.sync(&b.doc);
    let before = b.doc.to_snapshot_v2();
    b.click(35., 20.);
    assert!(b.last_text().unwrap().contains("henüz desteklenmiyor"));
    assert!(b.doc.get(slot).is_some());
    assert_eq!(b.doc.to_snapshot_v2(), before);
}

fn line(b: &Bench, slot: u32) -> [[f64; 2]; 2] {
    let Some(Entity::Line(l)) = b.doc.get(Slot(slot)) else {
        panic!("line {slot}: {:?}", b.doc.get(Slot(slot)));
    };
    [rel(l.a), rel(l.b)]
}

fn path(b: &Bench, slot: u32) -> Vec<[f64; 2]> {
    let Some(Entity::Polyline(p) | Entity::Polygon(p)) = b.doc.get(Slot(slot)) else {
        panic!("path {slot}: {:?}", b.doc.get(Slot(slot)));
    };
    p.pts.iter().map(|q| rel(*q)).collect()
}

fn near(a: &[[f64; 2]], b: &[[f64; 2]]) -> bool {
    a.len() == b.len()
        && a.iter()
            .flatten()
            .zip(b.iter().flatten())
            .all(|(x, y)| (x - y).abs() < 1e-9)
}

// ── Ötele ───────────────────────────────────────────────────────────────────

#[test]
fn offset_copies_at_the_distance_or_through_a_point() {
    let mut b = bench(&[]);
    b.start("offset");
    assert_eq!(
        b.session.prompt().text(),
        "Ötele: öteleme mesafesini yazın ya da iki noktayla gösterin (Enter: 1.000 m) [Noktadan geç (N) / İki yana (I) / Kaynağı sil (S) / Katman (K): kaynağın / Yaklaşım (Y)]"
    );
    assert_eq!(b.options(), ["N", "I", "S", "K", "Y"]);
    // The distance comes first.
    assert!(b.type_text("2"));
    assert_eq!(
        b.session.prompt().text(),
        "Ötele: ötelenecek nesneye tıklayın [Bitir (Enter)]"
    );
    assert_eq!(b.memory.offset_distance, 2.0);
    // Hovering names the object by its edge; a click picks it.
    b.move_to(-20.0, 10.0);
    assert_eq!(b.selection.hover(), Some(Slot(2)));
    // The distance a copy would go is by the cursor while an object is hovered.
    let hovered = b.session.preview(&Default::default()).expect("a preview");
    assert_eq!(hovered.tag.expect("a tag").lines, ["Mesafe 2.000 m"]);
    b.click(-20.0, 10.0);
    assert_eq!(
        b.session.prompt().text(),
        "Ötele: kopyanın gideceği tarafa tıklayın [Çoklu (Ç)]"
    );
    b.move_to(-23.0, 10.0);
    let preview = b.session.preview(&Default::default()).expect("a preview");
    assert_eq!(preview.tag.expect("a tag").lines, ["Mesafe 2.000 m"]);
    assert!(preview.strokes.iter().any(|s| s.dash == Some([4.0, 3.0])));
    b.click(-23.0, 10.0);
    assert_eq!(b.last_text(), Some("2.000 m ötelenmiş kopya eklendi."));
    assert!(near(&line(&b, 14), &[[-22.0, 6.0], [-22.0, 18.0]]));
    assert_eq!(b.doc.len(), 14);
    // Noktadan geç: the copy passes through the point, its distance remembered.
    assert!(b.type_text("n"));
    assert!(b.memory.offset_through);
    b.click(-20.0, 10.0);
    assert_eq!(
        b.session.prompt().text(),
        "Ötele: kopyanın geçeceği noktaya tıklayın [Çoklu (Ç) / Geri (G)]"
    );
    b.click(-17.0, 9.0);
    assert!(near(&line(&b, 15), &[[-17.0, 6.0], [-17.0, 18.0]]));
    assert_eq!(b.memory.offset_distance, 3.0);
    // Esc drops the picked object and the tool stays; with none, Esc leaves.
    b.click(-20.0, 10.0);
    assert!(b.run(|s, cx| s.cancel(cx)));
    assert_eq!(b.session.tool_id(), "offset");
    assert!(!b.run(|s, cx| s.cancel(cx)));
    assert_eq!(b.session.tool_id(), "select");
    // One undo step each, the tool's name.
    assert_eq!(b.doc.undo().as_deref(), Some("Ötele"));
    assert_eq!(b.doc.undo().as_deref(), Some("Ötele"));
    assert_eq!(b.doc.len(), 13);
}

// ── Buda, Uzat ──────────────────────────────────────────────────────────────

/// The Ötele tool asks `cad.entities.offset` (docs/adr/0246): what it writes
/// for a click is exactly what the command writes for the same request, as
/// Python and MCP send it, bit for bit, on the same drawing.
#[test]
fn the_offset_tool_writes_what_the_semantic_command_writes() {
    use kentos_commands::{CommandResult, EntitiesOffset, OffsetBy, Vec2};
    use kentos_native_application::{ExecutionContext, offset};

    /// The object, where its edge is clicked, the side, İki yana, Kaynağı sil.
    type Ask = (u32, [f64; 2], [f64; 2], bool, bool);
    let asks: [Ask; 3] = [
        (2, [-20.0, 10.0], [-23.0, 10.0], false, false),
        (4, [5.0, 4.0], [5.0, 5.0], true, false),
        (10, [19.0, -6.0], [19.0, -5.0], false, true),
    ];
    for (slot, edge_at, side, both, erase) in asks {
        let mut by_tool = bench(&[]);
        by_tool.start("offset");
        assert!(by_tool.type_text("0.2"));
        if both {
            assert!(by_tool.type_text("I"));
        }
        if erase {
            assert!(by_tool.type_text("S"));
        }
        by_tool.click(edge_at[0], edge_at[1]);
        by_tool.click(side[0], side[1]);
        assert_eq!(by_tool.last_level(), Some(Level::Success), "{slot}");

        let mut by_command = bench(&[]);
        let uid = by_command
            .doc
            .uid(Slot(slot))
            .expect("an object")
            .to_string();
        let input = EntitiesOffset {
            uids: vec![uid],
            by: OffsetBy::Distance {
                distance: 0.2,
                side: Vec2 {
                    x: 487_000.0 + side[0],
                    y: 4_420_000.0 + side[1],
                },
            },
            approximation: None,
            both_sides: both,
            delete_source: erase,
            layer_id: None,
            expected_revision: None,
        };
        let result = offset::execute(&mut ExecutionContext::new(&mut by_command.doc), input);
        let CommandResult::Completed { output, .. } = result else {
            panic!("{slot}: {result:?}");
        };
        assert_eq!(output.created.len(), if both { 2 } else { 1 }, "{slot}");
        assert_eq!(output.distances, [0.2]);
        let all = |b: &Bench| -> Vec<Entity> { b.doc.entities().cloned().collect() };
        assert_eq!(all(&by_tool), all(&by_command), "{slot}");
        if slot == 2 {
            // What Python and MCP get for the same request (python/tests/test_offset.py, crates/native/mcp/tests/mcp.rs).
            let Entity::Line(copy) = by_tool.newest() else {
                panic!("a line");
            };
            assert_eq!((copy.a.x, copy.a.y), (486_979.8, 4_420_006.0));
            assert_eq!((copy.b.x, copy.b.y), (486_979.8, 4_420_018.0));
        }
        assert_eq!(by_tool.doc.undo().as_deref(), Some("Ötele"));
        assert_eq!(by_command.doc.undo().as_deref(), Some("Ötele"));
    }
}

#[test]
fn trim_cuts_between_the_visible_edges_and_shift_extends() {
    let mut b = bench(&[]);
    b.start("trim");
    assert_eq!(
        b.session.prompt().text(),
        "Buda: silinecek parçaya tıklayın [sınır: görünen tüm kenarlar; Sınır seç (S) / Kesişen (K) / Uzantılar (E) / Sil (R); Shift+tık: uzat]"
    );
    assert_eq!(b.options(), ["S", "K", "E", "R"]);
    // The preview: the whole line dashed red, the part that stays solid over it.
    b.move_to(-26.0, 12.0);
    let preview = b.session.preview(&Default::default()).expect("a preview");
    assert!(preview.strokes.iter().any(|s| s.tone == Tone::Danger));
    b.click(-26.0, 12.0);
    assert_eq!(b.last_text(), Some("Budandı: 1 parça kaldı."));
    assert!(near(&line(&b, 1), &[[-20.0, 12.0], [-8.0, 12.0]]));
    // Shift: the other one, extend to the next edge.
    b.shift = true;
    b.click(-9.0, 12.0);
    b.shift = false;
    assert_eq!(b.last_text(), Some("Uzatıldı."));
    assert!(near(&line(&b, 1), &[[-20.0, 12.0], [-4.0, 12.0]]));
    assert_eq!(b.doc.undo().as_deref(), Some("Uzat"));
    assert_eq!(b.doc.undo().as_deref(), Some("Buda"));
    assert!(near(&line(&b, 1), &[[-28.0, 12.0], [-8.0, 12.0]]));
    // A locked object is not an edge to edit.
    let before = b.doc.revision();
    b.click(8.0, -15.0);
    assert_eq!(b.last_level(), Some(Level::Warn));
    assert_eq!(
        b.last_text(),
        Some("Buda için düzenlenebilir bir kenara tıklayın.")
    );
    assert_eq!(b.doc.revision(), before);
}

/// Buda and Uzat write through `cad.entities.trim` and `.extend` with the
/// desktop's store and the view's rectangle (docs/adr/0250): a host without
/// a store (the headless server, Python, MCP) asking every shown object gets
/// the same drawing, the store it builds being the desktop's.
#[test]
fn the_trim_and_extend_tools_write_what_the_commands_write_without_a_store() {
    use kentos_commands::{CommandResult, EntitiesTrim, TrimBoundaries, TrimPick, Vec2};
    use kentos_native_application::{ExecutionContext, entities_extend, entities_trim};

    for (extend, at) in [(false, [-26.0, 12.0]), (true, [-9.0, 12.0])] {
        let mut by_tool = bench(&[]);
        by_tool.start(if extend { "extend" } else { "trim" });
        by_tool.click(at[0], at[1]);
        assert_eq!(by_tool.last_level(), Some(Level::Success), "{at:?}");

        let mut by_command = bench(&[]);
        let uid = by_command.doc.uid(Slot(1)).expect("line 1").to_string();
        let input = EntitiesTrim {
            picks: vec![TrimPick {
                uid,
                at: Vec2 {
                    x: 487_000.0 + at[0],
                    y: 4_420_000.0 + at[1],
                },
            }],
            boundaries: Some(TrimBoundaries::All),
            ..EntitiesTrim::default()
        };
        let mut cx = ExecutionContext::new(&mut by_command.doc);
        let done = if extend {
            matches!(
                entities_extend::execute(&mut cx, input),
                CommandResult::Completed { .. }
            )
        } else {
            matches!(
                entities_trim::execute(&mut cx, input),
                CommandResult::Completed { .. }
            )
        };
        assert!(done, "{at:?}");
        let all = |b: &Bench| -> Vec<Entity> { b.doc.entities().cloned().collect() };
        assert_eq!(all(&by_tool), all(&by_command), "{at:?}");
    }
}

#[test]
fn extend_grows_to_the_chosen_boundaries() {
    let mut b = bench(&[]);
    b.start("extend");
    // Sınır seç: clicks pick the boundaries, a confirm takes them.
    assert!(b.type_text("S"));
    assert_eq!(
        b.session.prompt().text(),
        "Uzat: sınır olacak nesnelere tıklayın (0 seçili) [Tüm kenarlar (A) / Görünen tüm kenarları kullan (Enter)]"
    );
    // Showing Enter must not make the existing abbreviation for Tüm kenarlar ambiguous.
    assert!(b.type_text("tüm"));
    assert!(b.session.prompt().text().contains("görünen tüm kenarlar"));
    assert!(b.type_text("S"));
    b.click(-4.0, 10.0);
    assert_eq!(b.selected(), [3]);
    b.confirm();
    assert_eq!(b.session.tool_id(), "extend");
    assert_eq!(
        b.session.prompt().text(),
        "Uzat: uzatılacak ucun yakınına tıklayın [sınır: seçilen 1 nesne; Tüm kenarlar (A) / Sınır seç (S) / Kesişen (K) / Uzantılar (E); Shift+tık: buda]"
    );
    assert_eq!(b.options(), ["A", "S", "K", "E"]);
    b.click(-9.0, 12.0);
    assert!(near(&line(&b, 1), &[[-28.0, 12.0], [-4.0, 12.0]]));
    // Tüm kenarlar: every visible edge again; the selection goes.
    assert!(b.type_text("A"));
    assert!(b.selected().is_empty());
    assert!(b.session.prompt().text().contains("görünen tüm kenarlar"));
    // Esc while picking goes back to the boundaries taken before.
    assert!(b.type_text("S"));
    b.click(-20.0, 10.0);
    assert!(b.run(|s, cx| s.cancel(cx)));
    assert!(b.selected().is_empty());
    assert_eq!(b.session.tool_id(), "extend");
}

// ── Köşe yuvarla, Pah ───────────────────────────────────────────────────────

#[test]
fn fillet_explains_invalid_radius_and_distinguishes_click_preview_from_enter() {
    let mut b = bench(&[]);
    b.start("fillet");
    b.click(0.2, 4.2);
    b.memory.fillet_radius = Some(1.0);
    let before = b.doc.to_snapshot_v2();
    for invalid in ["-1", "NaN", "yanlış"] {
        assert!(b.type_text(invalid));
        assert_eq!(b.last_level(), Some(Level::Warn));
        assert!(b.last_text().unwrap().contains("yarıçap"));
        assert_eq!(b.doc.to_snapshot_v2(), before);
    }
    b.move_to(0.0, 7.0);
    let tag = b.session.preview(&Default::default()).unwrap().tag.unwrap();
    assert!(tag.lines.iter().any(|s| s.contains("3.000")));
    assert!(
        tag.lines
            .iter()
            .any(|s| s.contains("Enter") && s.contains("1.000"))
    );
    b.click(0.0, 7.0);
    assert!(near(
        &path(&b, 4),
        &[[0.0, 14.0], [0.0, 7.0], [3.0, 4.0], [10.0, 4.0]]
    ));
    assert_eq!(b.doc.undo().as_deref(), Some("Köşe yuvarla"));
    // Enter uses the explicit saved default; a mouse click uses its tagged preview.
    b.memory.fillet_radius = None;
    b.click(0.2, 4.2);
    b.memory.fillet_radius = Some(1.0);
    b.move_to(0.0, 7.0);
    b.confirm();
    assert!(near(
        &path(&b, 4),
        &[[0.0, 14.0], [0.0, 5.0], [1.0, 4.0], [10.0, 4.0]]
    ));
    assert_eq!(b.doc.undo().as_deref(), Some("Köşe yuvarla"));
    assert!(b.type_text("R"));
    assert!(b.type_text("25cm"));
    assert_eq!(b.memory.fillet_radius, Some(0.25));
}

#[test]
fn a_fillet_rounds_a_polyline_corner_by_a_typed_radius() {
    let mut b = bench(&[]);
    b.start("fillet");
    assert_eq!(
        b.session.prompt().text(),
        "Köşe yuvarla: köşeyi ya da sırayla iki çizgi, yay veya daire seçin [Yarıçap (R) / Kırp (K): evet]"
    );
    // The corner under the cursor is ringed.
    b.move_to(0.2, 4.2);
    let preview = b.session.preview(&Default::default()).expect("a preview");
    assert!(matches!(
        preview.markers.first().map(|m| m.shape),
        Some(MarkerShape::Ring(r)) if r == 7.0
    ));
    b.click(0.2, 4.2);
    assert_eq!(
        b.session.prompt().text(),
        "Köşe yuvarla: fareyi kenar boyunca kaydırıp tıklayın ya da yarıçap yazın [Kırp (K): evet]"
    );
    assert!(b.type_text("2"));
    assert_eq!(b.last_text(), Some("Köşe 2.000 m yarıçapla yuvarlandı."));
    assert!(near(
        &path(&b, 4),
        &[[0.0, 14.0], [0.0, 6.0], [2.0, 4.0], [10.0, 4.0]]
    ));
    let Some(Entity::Polyline(p)) = b.doc.get(Slot(4)) else {
        panic!("the polyline");
    };
    let arcs: Vec<f64> = p
        .bulges
        .iter()
        .flatten()
        .copied()
        .filter(|b| *b != 0.0)
        .collect();
    assert_eq!(arcs.len(), 1);
    assert!((arcs[0] - kentos_num::tan(std::f64::consts::PI / 8.0)).abs() < 1e-12);
    assert_eq!(
        p.base.attrs.get("Ad").map(String::as_str),
        Some("Yol"),
        "the object keeps its data"
    );
    assert_eq!(b.memory.fillet_radius, Some(2.0));
    // The last radius is known now: the next corner's click applies it.
    assert_eq!(b.options(), ["R", "K", "G"]);
    b.click(14.2, 4.2);
    assert_eq!(b.last_text(), Some("Köşe 2.000 m yarıçapla yuvarlandı."));
    assert_eq!(b.doc.len(), 14, "the arc is a new object");
    assert_eq!(b.doc.undo().as_deref(), Some("Köşe yuvarla"));
    assert_eq!(b.doc.undo().as_deref(), Some("Köşe yuvarla"));
}

#[test]
fn asymmetric_chamfer_distances_follow_the_numbered_picked_edges_and_undo_together() {
    for reverse in [false, true] {
        let mut b = bench(&[]);
        let before = b.doc.to_snapshot_v2();
        b.start("chamfer");
        let (a, c) = if reverse {
            ((14., 10.), (20., 4.))
        } else {
            ((20., 4.), (14., 10.))
        };
        b.click(a.0, a.1);
        b.click(c.0, c.1);
        let preview = b.session.preview(&Default::default()).unwrap();
        assert_eq!(
            preview
                .labels
                .iter()
                .map(|l| l.text.as_str())
                .collect::<Vec<_>>(),
            ["1. kenar", "2. kenar"]
        );
        assert!(b.type_text("10cm;20cm"));
        let (dx, dy) = if reverse { (0.2, 0.1) } else { (0.1, 0.2) };
        assert!(near(&line(&b, 5), &[[14. + dx, 4.], [26., 4.]]));
        assert!(near(&line(&b, 6), &[[14., 16.], [14., 4. + dy]]));
        assert!(near(
            &line(&b, 14),
            &if reverse {
                [[14., 4. + dy], [14. + dx, 4.]]
            } else {
                [[14. + dx, 4.], [14., 4. + dy]]
            }
        ));
        assert_eq!(b.memory.chamfer, Some((0.1, 0.2)));
        assert_eq!(b.doc.undo().as_deref(), Some("Pah"));
        assert_eq!(b.doc.to_snapshot_v2(), before);
    }
}

#[test]
fn a_chamfer_cuts_where_two_lines_meet() {
    let mut b = bench(&[]);
    b.start("chamfer");
    b.click(14.2, 4.2);
    assert_eq!(
        b.session.prompt().text(),
        "Pah: ilk ve ikinci kenar mesafesini yazın (10cm;20cm) veya fareyle eşit pah belirleyin [Kırp (K): evet]"
    );
    assert!(b.type_text("2"));
    assert_eq!(b.last_text(), Some("Pah kırıldı: 2.000 m."));
    // Each line keeps the side away from the corner, cut back 2 m, and its direction (docs/adr/0252 §6);
    // the cut is new.
    assert!(near(&line(&b, 5), &[[16.0, 4.0], [26.0, 4.0]]));
    assert!(near(&line(&b, 6), &[[14.0, 16.0], [14.0, 6.0]]));
    assert!(near(&line(&b, 14), &[[16.0, 4.0], [14.0, 6.0]]));
    assert_eq!(b.memory.chamfer, Some((2.0, 2.0)));
    assert_eq!(b.doc.undo().as_deref(), Some("Pah"));
    // Kırp: hayır adds only the cut; two distances, d1,d2.
    assert!(b.type_text("K"));
    assert!(!b.memory.corner_trim);
    assert!(b.type_text("M"));
    assert!(b.type_text("1,2"));
    b.click(14.2, 4.2);
    assert_eq!(
        b.last_text(),
        Some("Pah kırıldı: 1.000 ile 2.000 m. Kenarlar kırpılmadı.")
    );
    assert!(near(&line(&b, 5), &[[14.0, 4.0], [26.0, 4.0]]));
    // Slots are not given twice: the undone cut had 14.
    assert!(near(&line(&b, 15), &[[15.0, 4.0], [14.0, 6.0]]));
    assert!(b.type_text("K"));
    // Two sides picked one after the other: a line and a polyline's last edge in line with it make no corner.
    b.click(20.0, 4.0);
    assert_eq!(
        b.session.prompt().text(),
        "Pah: ikinci çizgiyi ya da aynı çoklu çizginin komşu kenarını seçin (Shift: keskin köşe) [Mesafe (M): 1.000 ile 2.000 m]"
    );
    b.click(5.0, 4.0);
    assert_eq!(
        b.last_text(),
        Some("Çizgiler paralel ya da seçilen tarafta çizgi yok.")
    );
    // Esc steps back to finding a corner.
    assert!(b.run(|s, cx| s.cancel(cx)));
    assert!(
        b.session
            .prompt()
            .text()
            .starts_with("Pah: kesilecek köşeye tıklayın")
    );
}

/// A line and an open polyline's end edge make a corner (docs/adr/0295): the polyline's free end moves to the cut.
#[test]
fn a_chamfer_joins_a_line_and_a_polyline_end() {
    let mut b = bench(&[]);
    b.start("chamfer");
    assert!(b.type_text("K"));
    assert!(b.type_text("K"));
    b.click(14.0, 10.0);
    b.click(5.0, 4.0);
    assert!(b.type_text("2"));
    assert_eq!(b.last_text(), Some("Pah kırıldı: 2.000 m."));
    assert!(near(&line(&b, 6), &[[14.0, 16.0], [14.0, 6.0]]));
    assert!(near(&path(&b, 4), &[[0.0, 14.0], [0.0, 4.0], [12.0, 4.0]]));
    assert_eq!(b.doc.undo().as_deref(), Some("Pah"));
}

// ── Kır ─────────────────────────────────────────────────────────────────────

#[test]
fn break_removes_between_two_points_or_splits_at_one() {
    let mut b = bench(&[]);
    b.start("break");
    assert_eq!(
        b.session.prompt().text(),
        "Kır: nesneyi ilk kırılma noktasından seçin (kesişim ve uç kenetleri çalışır)"
    );
    b.click(-24.0, -4.0);
    assert_eq!(
        b.session.prompt().text(),
        "Kır: ikinci kırılma noktasını belirtin [Aynı noktadan böl (Enter)]"
    );
    b.move_to(-16.0, -4.0);
    let preview = b.session.preview(&Default::default()).expect("a preview");
    assert!(preview.strokes.iter().any(|s| s.tone == Tone::Danger));
    b.click(-16.0, -4.0);
    assert_eq!(b.last_text(), Some("Aradaki kısım silindi."));
    assert!(near(&line(&b, 7), &[[-28.0, -4.0], [-24.0, -4.0]]));
    assert!(near(&line(&b, 14), &[[-16.0, -4.0], [-8.0, -4.0]]));
    // Enter: split at the first point.
    b.click(-12.0, -4.0);
    b.confirm();
    assert_eq!(b.last_text(), Some("Nesne bölündü: 2 parça."));
    assert!(near(&line(&b, 14), &[[-16.0, -4.0], [-12.0, -4.0]]));
    assert!(near(&line(&b, 15), &[[-12.0, -4.0], [-8.0, -4.0]]));
    assert_eq!(b.session.tool_id(), "break");
    assert_eq!(b.doc.undo().as_deref(), Some("Kır"));
    assert_eq!(b.doc.undo().as_deref(), Some("Kır"));
    assert!(near(&line(&b, 7), &[[-28.0, -4.0], [-8.0, -4.0]]));
}

// ── Birleştir, Patlat ───────────────────────────────────────────────────────

#[test]
fn join_with_a_selection_acts_at_once_and_leaves_the_locked_out() {
    let mut b = bench(&[8, 9, 13]);
    let before = b.log.len();
    b.start("join");
    assert_eq!(b.session.tool_id(), "select", "it acted and left");
    assert_eq!(
        b.said(before),
        [
            (Level::Warn, "1 nesne kilitli katmanda olduğu için atlandı."),
            (Level::Success, "2 nesne birleştirildi: çoklu çizgi.")
        ]
    );
    assert!(near(
        &path(&b, 8),
        &[[0.0, -4.0], [8.0, -4.0], [8.0, -12.0]]
    ));
    assert!(b.doc.get(Slot(9)).is_none());
    assert_eq!(b.selected(), [8]);
    assert_eq!(b.doc.undo().as_deref(), Some("Birleştir"));
    assert!(near(&line(&b, 9), &[[8.0, -4.0], [8.0, -12.0]]));
}

#[test]
fn join_without_a_selection_picks_first_and_takes_a_typed_tolerance() {
    let mut b = bench(&[]);
    b.start("join");
    assert_eq!(
        b.session.prompt().text(),
        "Birleştir: nesnelere tıklayın ya da pencereyle seçin (0 seçili) [Bitir (Enter) / uç boşluğu toleransı 0.001 m; değiştirmek için sayı yazın; Zincir (Z)]"
    );
    assert!(b.type_text("0.5"));
    assert_eq!(b.memory.join_tolerance, 0.5);
    assert!(b.session.prompt().text().contains("toleransı 0.500 m"));
    b.click(4.0, -4.0);
    b.click(8.0, -8.0);
    b.confirm();
    assert_eq!(b.session.tool_id(), "select");
    assert_eq!(b.last_text(), Some("2 nesne birleştirildi: çoklu çizgi."));
}

#[test]
fn explode_takes_a_closed_area_apart_into_lines() {
    let mut b = bench(&[10]);
    b.start("explode");
    assert_eq!(b.last_text(), Some("1 nesne patlatıldı: 4 parça."));
    assert!(b.doc.get(Slot(10)).is_none());
    assert_eq!(b.selected(), [14, 15, 16, 17]);
    let Some(Entity::Line(l)) = b.doc.get(Slot(14)) else {
        panic!("a line");
    };
    assert_eq!(l.base.layer_id, "parsel", "the pieces keep the layer");
    assert!(l.base.attrs.is_empty(), "and not the parcel's data");
    assert_eq!(b.doc.undo().as_deref(), Some("Patlat"));
    assert_eq!(b.doc.len(), 13);
}

// ── Uzat-kısalt ─────────────────────────────────────────────────────────────

/// UR-075: Dinamik's end previewed at the pointer, then Onayla / bitir: the end goes where the preview showed it,
/// and the tool waits for the next end; a second confirm leaves.
#[test]
fn lengthen_confirm_takes_the_dynamic_preview() {
    let mut b = bench(&[]);
    b.start("lengthen");
    b.click(-19.0, -12.0);
    b.move_to(-15.0, -12.0);
    let preview = b.session.preview(&Default::default()).expect("a preview");
    assert_eq!(preview.tag.expect("a tag").lines, ["10.000 m → 13.000 m"]);
    b.confirm();
    assert_eq!(b.last_text(), Some("Uzunluk 10.000 m → 13.000 m."));
    assert!(near(&line(&b, 11), &[[-28.0, -12.0], [-15.0, -12.0]]));
    assert!(b.session.is_running(), "the next end is asked");
    b.confirm();
    assert!(!b.session.is_running());
}

#[test]
fn lengthen_follows_the_mouse_or_takes_a_typed_total() {
    let mut b = bench(&[]);
    b.start("lengthen");
    assert_eq!(
        b.session.prompt().text(),
        "Uzat-kısalt: değiştirilecek ucun yakınına tıklayın [kip: dinamik; Dinamik (D) / Fark (F): 1.000 m / Yüzde (Y): 100 / Toplam (T): 10.000 m]"
    );
    assert_eq!(b.options(), ["D", "F", "Y", "T"]);
    // Dinamik: the end follows the mouse, a typed number is the total length.
    b.click(-19.0, -12.0);
    b.move_to(-15.0, -12.0);
    let preview = b.session.preview(&Default::default()).expect("a preview");
    assert_eq!(preview.tag.expect("a tag").lines, ["10.000 m → 13.000 m"]);
    assert!(b.type_text("12"));
    assert_eq!(b.last_text(), Some("Uzunluk 10.000 m → 12.000 m."));
    assert!(near(&line(&b, 11), &[[-28.0, -12.0], [-16.0, -12.0]]));
    // Toplam: the value asked for, then every end clicked takes it.
    assert!(b.type_text("T"));
    assert_eq!(
        b.session.prompt().text(),
        "Uzat-kısalt: yeni toplam uzunluğu yazın (yayda <açı)"
    );
    assert!(b.type_text("15"));
    assert!(b.session.prompt().text().contains("kip: toplam"));
    b.click(-27.0, -12.0);
    assert!(near(&line(&b, 11), &[[-31.0, -12.0], [-16.0, -12.0]]));
    // A value asked for must be above zero, except a difference.
    assert!(b.type_text("Y"));
    assert!(b.type_text("0"));
    assert_eq!(b.last_text(), Some("Değer sıfırdan büyük olmalı."));
    assert_eq!(b.doc.undo().as_deref(), Some("Uzat-kısalt"));
}

#[test]
fn lengthen_takes_an_arcs_angle_in_fark_and_toplam() {
    let mut b = bench(&[]);
    let arc = b.add_arc(
        "cizim",
        [-20.0, -30.0],
        5.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    b.start("lengthen");
    // Toplam <200 (the drawing's angles are grads): the arc becomes a half circle, its end moved.
    assert!(b.type_text("T"));
    assert!(b.type_text("<200"));
    assert!(
        b.session
            .prompt()
            .text()
            .contains("Toplam (T): <200.0000 g"),
        "{}",
        b.session.prompt().text()
    );
    b.click(-20.0, -25.0);
    let Some(Entity::Arc(a)) = b.doc.get(arc) else {
        panic!("an arc");
    };
    assert!(
        (a.a0 - 0.0).abs() < 1e-12 && (a.a1 - std::f64::consts::PI).abs() < 1e-9,
        "{a:?}"
    );
    assert_eq!(b.last_text(), Some("Uzunluk 7.854 m → 15.708 m."));
    // Fark with an angle on a line: the command's refusal, nothing written.
    assert!(b.type_text("F"));
    assert!(b.type_text("<10"));
    b.click(-19.0, -12.0);
    assert_eq!(
        b.last_text(),
        Some(
            "Açıyla yalnız yay uzatılır ya da kısaltılır. Çizgiye, elips yayına ve çoklu çizgiye uzunluk verin."
        )
    );
    // A plain number drops the angle.
    assert!(b.type_text("F"));
    assert!(b.type_text("2"));
    assert!(b.session.prompt().text().contains("Fark (F): 2.000 m"));
    assert_eq!(b.doc.undo().as_deref(), Some("Uzat-kısalt"));
}

// ── Köşe ekle/sil ───────────────────────────────────────────────────────────

#[test]
fn a_vertex_is_added_on_an_edge_and_removed_at_a_vertex() {
    let mut b = bench(&[]);
    b.start("vertex");
    b.move_to(-18.0, -18.0);
    let preview = b.session.preview(&Default::default()).expect("a preview");
    assert!(matches!(preview.markers[0].shape, MarkerShape::Plus(_)));
    b.click(-18.0, -18.0);
    assert_eq!(b.last_text(), Some("Köşe eklendi."));
    assert!(near(
        &path(&b, 12),
        &[[-28.0, -18.0], [-18.0, -18.0], [-8.0, -18.0]]
    ));
    b.move_to(-18.0, -18.0);
    let preview = b.session.preview(&Default::default()).expect("a preview");
    assert!(matches!(preview.markers[0].shape, MarkerShape::Cross(_)));
    assert_eq!(preview.tag_tone, Tone::Danger);
    b.click(-18.0, -18.0);
    assert_eq!(b.last_text(), Some("Köşe silindi."));
    // The polyline stays one, of two points (the core's `remove_vertex`).
    assert!(near(&path(&b, 12), &[[-28.0, -18.0], [-8.0, -18.0]]));
    assert_eq!(b.doc.undo().as_deref(), Some("Köşe sil"));
    assert_eq!(b.doc.undo().as_deref(), Some("Köşe ekle"));
    // Enter: the tool stays.
    b.confirm();
    assert_eq!(b.session.tool_id(), "vertex");
}

/// The closed area 10 with a second part, a 6 m counter-clockwise square
/// from (30, −14) (docs/adr/0143); its first part's points.
fn with_second_part(b: &mut Bench) -> Vec<[f64; 2]> {
    use kentos_commands::{AreaPart, Vec2 as Wire};
    let Some(Entity::Polygon(mut area)) = b.doc.get(Slot(10)).cloned() else {
        panic!("the area");
    };
    let at = |x: f64, y: f64| Wire {
        x: common::E + x,
        y: common::N + y,
    };
    area.parts = Some(vec![AreaPart {
        pts: vec![
            at(30.0, -14.0),
            at(36.0, -14.0),
            at(36.0, -8.0),
            at(30.0, -8.0),
        ],
        bulges: None,
        holes: None,
        zs: None,
    }]);
    let first = path(b, 10);
    assert!(b.doc.update(Slot(10), Entity::Polygon(area)));
    first
}

/// The second part's points and bulges, the first part checked unchanged.
fn second_part(b: &Bench, first: &[[f64; 2]]) -> (Vec<[f64; 2]>, Option<Vec<f64>>) {
    assert_eq!(path(b, 10), first, "the first part stays");
    let Some(Entity::Polygon(p)) = b.doc.get(Slot(10)) else {
        panic!("the area");
    };
    let part = &p.parts.as_ref().expect("the second part")[0];
    (
        part.pts.iter().map(|q| rel(*q)).collect(),
        part.bulges.clone(),
    )
}

/// Köşe yuvarla on a multi-part area: the second part's corner is found
/// and rounded there, the first part as it was (docs/adr/0143).
#[test]
fn a_fillet_rounds_a_corner_of_another_part() {
    let mut b = bench(&[]);
    let first = with_second_part(&mut b);
    b.start("fillet");
    b.click(36.2, -8.2);
    assert!(b.type_text("1"));
    assert_eq!(b.last_text(), Some("Köşe 1.000 m yarıçapla yuvarlandı."));
    let (pts, bulges) = second_part(&b, &first);
    assert!(near(
        &pts,
        &[
            [30.0, -14.0],
            [36.0, -14.0],
            [36.0, -9.0],
            [35.0, -8.0],
            [30.0, -8.0]
        ]
    ));
    let arcs: Vec<f64> = bulges.into_iter().flatten().filter(|b| *b != 0.0).collect();
    assert_eq!(arcs.len(), 1);
    assert!((arcs[0].abs() - kentos_num::tan(std::f64::consts::PI / 8.0)).abs() < 1e-12);
    assert_eq!(b.doc.undo().as_deref(), Some("Köşe yuvarla"));
}

/// Köşe ekle/sil on a multi-part area (docs/adr/0143): a vertex of the
/// second part is removed and one added on its edge, the first part as it was.
#[test]
fn a_vertex_of_another_part_is_added_and_removed_there() {
    let mut b = bench(&[]);
    let first = with_second_part(&mut b);
    let part = |b: &Bench| second_part(b, &first).0;
    b.start("vertex");
    b.click(36.0, -8.0);
    assert_eq!(b.last_text(), Some("Köşe silindi."));
    assert!(near(
        &part(&b),
        &[[30.0, -14.0], [36.0, -14.0], [30.0, -8.0]]
    ));
    assert_eq!(b.doc.undo().as_deref(), Some("Köşe sil"));
    b.click(33.0, -14.0);
    assert_eq!(b.last_text(), Some("Köşe eklendi."));
    assert!(near(
        &part(&b),
        &[
            [30.0, -14.0],
            [33.0, -14.0],
            [36.0, -14.0],
            [36.0, -8.0],
            [30.0, -8.0]
        ]
    ));
}

// ── Diziyi düzenle ──────────────────────────────────────────────────────────

/// A circle made a 2 × 2 associative array through the array command (docs/adr/0300).
fn arrayed(b: &mut Bench) {
    use kentos_commands::{ArrayLayout, EntitiesArray};
    use kentos_native_application::{ExecutionContext, array};
    let c = b.add_circle("cizim", [-40.0, 20.0], 1.0);
    let input = EntitiesArray {
        uids: vec![b.doc.uid(c).expect("an id").to_string()],
        layout: ArrayLayout::Grid {
            rows: 2,
            cols: 2,
            dx: 5.0,
            dy: 4.0,
        },
        associative: true,
        expected_revision: None,
    };
    let result = array::execute(&mut ExecutionContext::new(&mut b.doc), input);
    assert!(
        matches!(result, kentos_commands::CommandResult::Completed { .. }),
        "{result:?}"
    );
}

fn rows_and_items(b: &Bench) -> (u32, usize) {
    let a = &b.doc.arrays()[0];
    match a.layout {
        kentos_commands::ArrayLayout::Grid { rows, .. } => {
            (rows, a.items.iter().filter(|i| i.uid.is_some()).count())
        }
        _ => panic!("a grid"),
    }
}

#[test]
fn an_associative_array_is_edited_through_one_of_its_items() {
    let mut b = bench(&[]);
    arrayed(&mut b);
    b.start("arrayEdit");
    assert_eq!(
        b.session.prompt().text(),
        "Diziyi düzenle: düzenlenecek ilişkili dizinin bir öğesine tıklayın"
    );
    // The second item's circle, east of the first.
    b.click(-34.0, 20.0);
    assert!(
        b.session.prompt().text().contains("ızgara 2 × 2; öğe 1"),
        "{}",
        b.session.prompt().text()
    );
    assert_eq!(b.options(), ["S", "T", "A", "R", "B", "G", "L", "F"]);
    // Satır 3: two more items, one step.
    assert!(b.type_text("S"));
    assert_eq!(
        b.session.prompt().text(),
        "Diziyi düzenle: satır sayısını yazın"
    );
    assert!(b.type_text("3"));
    assert_eq!(b.last_text(), Some("Dizi düzenlendi: 2 öğe eklendi."));
    assert_eq!(rows_and_items(&b), (3, 6));
    // Sil takes the clicked item away, Sıfırla brings it back.
    assert!(b.type_text("L"));
    assert_eq!(b.last_text(), Some("Dizi düzenlendi: 1 öğe silindi."));
    assert_eq!(rows_and_items(&b), (3, 5));
    assert!(
        !b.options().contains(&"L"),
        "the removed item cannot be removed again"
    );
    assert!(b.type_text("F"));
    assert_eq!(b.last_text(), Some("Dizi düzenlendi: 1 öğe eklendi."));
    assert_eq!(rows_and_items(&b), (3, 6));
    // A count that is not whole is said, nothing written.
    assert!(b.type_text("T"));
    assert!(b.type_text("2.5"));
    assert_eq!(
        b.last_text(),
        Some("1 ile 10 000 arasında bir tam sayı yazın.")
    );
    assert_eq!(b.doc.undo().as_deref(), Some("Diziyi düzenle"));
    assert_eq!(rows_and_items(&b), (3, 5));
}

#[test]
fn line_array_spacing_is_visible_unit_aware_and_preserves_direction_ids_fit_and_one_undo() {
    use kentos_commands::{ArrayLayout, CommandResult, EntitiesArray, Entity};
    use kentos_native_application::{ExecutionContext, array};
    for fit in [false, true] {
        let mut b = bench(&[]);
        let source = b.add_circle("cizim", [-40., 20.], 1.);
        let source_uid = b.doc.uid(source).unwrap().to_string();
        let result = array::execute(
            &mut ExecutionContext::new(&mut b.doc),
            EntitiesArray {
                uids: vec![source_uid],
                layout: ArrayLayout::Line {
                    count: 4,
                    dx: 4.,
                    dy: 3.,
                    fit,
                },
                associative: true,
                expected_revision: None,
            },
        );
        assert!(
            matches!(result, CommandResult::Completed { .. }),
            "{result:?}"
        );
        let before = b.doc.to_snapshot_v2();
        let ids = b.doc.arrays()[0].items.clone();
        b.start("arrayEdit");
        b.click(-39., 20.);
        assert!(b.options().contains(&"A"), "{}", b.session.prompt().text());
        assert!(b.type_text("A"));
        assert_eq!(
            b.session.prompt().text(),
            "Diziyi düzenle: öğeler arasındaki aralığı yazın"
        );
        assert!(b.type_text("3000 mm"));
        let a = &b.doc.arrays()[0];
        assert_eq!(a.items, ids);
        let ArrayLayout::Line {
            count,
            dx,
            dy,
            fit: actual_fit,
        } = a.layout
        else {
            panic!("line")
        };
        assert_eq!((count, actual_fit), (4, fit));
        let factor = if fit { 3. } else { 1. };
        assert!((dx - 2.4 * factor).abs() < 1e-12 && (dy - 1.8 * factor).abs() < 1e-12);
        // Bench coordinates are around E=487000, N=4420000 metres. Compare
        // absolute poses within four Float64 rounding units at that origin.
        let pose_tolerance = 4. * f64::EPSILON * a.p.x.abs().max(a.p.y.abs()).max(1.);
        for (k, item) in a.items.iter().enumerate() {
            let uid = kentos_domain::Uuid::from_bytes(item.uid.unwrap().0);
            let Entity::Insert(i) = b.doc.get(b.doc.slot_of(uid).unwrap()).unwrap() else {
                panic!("insert")
            };
            assert!(
                (i.p.x - a.p.x - k as f64 * 2.4).abs() < pose_tolerance,
                "fit={fit}, item={k}, x={}",
                i.p.x
            );
            assert!(
                (i.p.y - a.p.y - k as f64 * 1.8).abs() < pose_tolerance,
                "fit={fit}, item={k}, y={}",
                i.p.y
            );
        }
        let after = b.doc.to_snapshot_v2();
        assert!(b.type_text("A"));
        assert!(b.type_text("0"));
        assert_eq!(
            b.doc.to_snapshot_v2(),
            after,
            "zero spacing is refused without writing"
        );
        assert_eq!(b.doc.undo().as_deref(), Some("Diziyi düzenle"));
        assert_eq!(b.doc.to_snapshot_v2(), before);
        b.doc.redo();
        assert_eq!(b.doc.to_snapshot_v2(), after);
    }
}

#[test]
fn circular_fillet_uses_two_picks_readonly_preview_and_one_undo_and_keeps_chamfer_straight_only() {
    use serde_json::json;
    let mut raw: serde_json::Value = serde_json::from_str(EDITS).unwrap();
    raw["entities"] = json!([
        {"kind":"line","id":1,"layerId":"cizim","attrs":{},"a":{"x":486995.,"y":4420000.},"b":{"x":487010.,"y":4420000.}},
        {"kind":"arc","id":2,"layerId":"cizim","attrs":{"QA":"arc"},"c":{"x":487004.,"y":4420003.},"r":2.,"a0":std::f64::consts::PI,"a1":0.}
    ]);
    let mut b = Bench::on(&raw.to_string());
    b.draft.snap = false;
    b.start("fillet");
    let before = b.doc.to_snapshot_v2();
    b.click(0., 0.);
    b.click(2., 3.);
    assert!(b.session.prompt().text().contains("birimli yarıçap"));
    b.move_to(2., 2.);
    assert!(b.session.preview(&Default::default()).is_some());
    assert_eq!(b.doc.to_snapshot_v2(), before, "hover must never mutate");
    assert!(b.type_text("100cm"));
    assert!(
        b.last_text().unwrap().contains("yuvarlandı"),
        "{:?}",
        b.last_text()
    );
    assert_eq!(b.doc.len(), 3);
    let Some(Entity::Arc(join)) = b.doc.entities().find(|e| e.base().id > 2) else {
        panic!("fillet");
    };
    assert!((join.c.x - (487004. - 5_f64.sqrt())).abs() < 1e-8);
    assert!((join.c.y - 4420001.).abs() < 1e-8);
    assert_eq!(
        b.doc.journal().last().unwrap().command.as_deref(),
        Some("cad.entities.fillet")
    );
    assert_eq!(b.doc.undo().as_deref(), Some("Köşe yuvarla"));
    assert_eq!(b.doc.to_snapshot_v2(), before);
    b.start("chamfer");
    b.click(2., 3.);
    assert!(b.last_text().unwrap().contains("iki düz kenar"));
    assert_eq!(b.doc.to_snapshot_v2(), before);
}

#[test]
fn ellipse_extension_hover_click_and_shift_share_the_analytic_command() {
    use kentos_commands::{CommandResult, EntitiesTrim, TrimBoundaries, TrimPick, Vec2};
    use kentos_native_application::{ExecutionContext, entities_extend};
    use serde_json::json;
    let (e, n) = (common::E, common::N);
    let mut raw: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/interaction/v1/objects.kcad"
    ))
    .unwrap();
    raw["entities"] = json!([
        {"kind":"ellipse","id":1,"layerId":"cizim","attrs":{"QA":"ellipse"},"c":{"x":e,"y":n},"major":{"x":40,"y":0},"ratio":0.5,"t0":0,"t1":std::f64::consts::FRAC_PI_2},
        {"kind":"line","id":2,"layerId":"cizim","attrs":{},"a":{"x":e-20.,"y":n},"b":{"x":e-20.,"y":n+30.}}
    ]);
    for shift in [false, true] {
        let mut b = Bench::on(&raw.to_string());
        b.draft.snap = false;
        b.start(if shift { "trim" } else { "extend" });
        b.shift = shift;
        let before = b.doc.to_snapshot_v2();
        let input = EntitiesTrim {
            picks: vec![TrimPick {
                uid: b.doc.uid(Slot(1)).unwrap().to_string(),
                at: Vec2 { x: e, y: n + 20. },
            }],
            boundaries: Some(TrimBoundaries::All),
            ..Default::default()
        };
        let CommandResult::Completed { output: plan, .. } =
            entities_extend::plan(&ExecutionContext::new(&mut b.doc), &input)
        else {
            panic!("analytic plan")
        };
        b.move_to(0., 20.);
        assert_eq!(b.doc.to_snapshot_v2(), before);
        let preview = b.run(|s, cx| s.preview(&cx.format())).unwrap();
        assert!(!preview.strokes.is_empty());
        b.click(0., 20.);
        assert_eq!(b.last_level(), Some(Level::Success), "{:?}", b.log);
        assert_eq!(b.doc.get(Slot(1)), Some(&plan.changed[0]));
        assert_eq!(b.doc.undo().as_deref(), Some("Uzat"));
        assert_eq!(b.doc.to_snapshot_v2(), before);
    }
}

#[test]
fn nurbs_break_uses_the_semantic_target_filter_and_keeps_exact_curve_pieces() {
    use serde_json::json;
    let (e, n) = (common::E, common::N);
    let mut raw: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/interaction/v1/objects.kcad"
    ))
    .unwrap();
    raw["entities"] = json!([{"kind":"nurbs","id":1,"layerId":"cizim","attrs":{"QA":"weighted"},"degree":2,
        "ctrl":[{"x":e+20.,"y":n},{"x":e+20.,"y":n+20.},{"x":e,"y":n+20.}],"knots":[2,2,2,6,6,6],"weights":[1,std::f64::consts::FRAC_1_SQRT_2,1]}]);
    let mut b = Bench::on(&raw.to_string());
    b.draft.snap = false;
    b.start("break");
    let before = b.doc.to_snapshot_v2();
    let s = 20. * std::f64::consts::FRAC_1_SQRT_2;
    b.click(s, s);
    assert!(
        b.session.prompt().text().contains("ikinci kırılma"),
        "{:?}",
        b.log
    );
    b.confirm();
    assert_eq!(b.last_level(), Some(Level::Success), "{:?}", b.log);
    let pieces: Vec<_> = b
        .doc
        .entities()
        .filter(|e| matches!(e, Entity::Nurbs(_)))
        .collect();
    assert_eq!(pieces.len(), 2);
    let length: f64 = pieces
        .iter()
        .map(|e| {
            assert_eq!(
                e.base().attrs.get("QA").map(String::as_str),
                Some("weighted")
            );
            let shape = kentos_native_application::geometry::shape(e);
            kentos_geometry_core::geom::nurbs::of(&shape)
                .unwrap()
                .length()
        })
        .sum();
    assert!((length - 10. * std::f64::consts::PI).abs() < 1e-8);
    assert_eq!(b.doc.undo().as_deref(), Some("Kır"));
    assert_eq!(b.doc.to_snapshot_v2(), before);
}

#[test]
fn lattice_axis_input_is_explicit_degrees_and_every_edit_is_one_undo() {
    use kentos_commands::{ArrayLayout, CommandResult, EntitiesArray};
    use kentos_native_application::{ExecutionContext, array};
    let mut b = bench(&[]);
    let source = b.add_circle("cizim", [-40., 20.], 1.);
    let source_uid = b.doc.uid(source).unwrap().to_string();
    assert!(matches!(
        array::execute(
            &mut ExecutionContext::new(&mut b.doc),
            EntitiesArray {
                uids: vec![source_uid],
                layout: ArrayLayout::Lattice {
                    rows: 2,
                    cols: 3,
                    dx: 5.,
                    dy: 6.,
                    column_angle: 20.,
                    row_angle: 90.
                },
                associative: true,
                expected_revision: None
            }
        ),
        CommandResult::Completed { .. }
    ));
    b.start("arrayEdit");
    b.click(-39., 20.);
    assert!(b.options().contains(&"Y") && b.options().contains(&"N"));
    assert!(b.type_text("Y"));
    let before = b.doc.to_snapshot_v2();
    assert!(b.type_text("30mm"));
    assert_eq!(b.doc.to_snapshot_v2(), before);
    assert!(b.type_text("30°"));
    let after = b.doc.to_snapshot_v2();
    assert!(matches!(
        b.doc.arrays()[0].layout,
        ArrayLayout::Lattice {
            column_angle: 30.,
            row_angle: 90.,
            ..
        }
    ));
    assert_eq!(b.doc.arrays()[0].items, before.arrays[0].items);
    b.doc.undo();
    assert_eq!(b.doc.to_snapshot_v2(), before);
    b.doc.redo();
    assert_eq!(b.doc.to_snapshot_v2(), after);
}

/// UR-111, UR-112: a distance of 0 is said and the one before kept; with Noktadan geç and an object picked, a typed
/// X,Y is the point the copy goes through (not 400.25 m of distance).
#[test]
fn offset_says_a_zero_distance_and_takes_a_typed_through_point() {
    let mut b = bench(&[]);
    b.start("offset");
    assert!(b.type_text("2"));
    assert!(b.run(|s, cx| s.configure("distance", "0", cx)));
    assert_eq!(b.memory.offset_distance, 2.0);
    assert_eq!(
        b.last_text(),
        Some("Mesafe sıfırdan büyük olmalı; mesafe 2.000 m kaldı.")
    );
    assert!(b.type_text("n"));
    b.click(-20.0, 10.0);
    let through = format!("{},{}", common::E - 17.0, common::N + 9.0);
    assert!(b.type_text(&through));
    assert!(b.memory.offset_through, "Noktadan geç stays on");
    assert!(
        near(&line(&b, 14), &[[-17.0, 6.0], [-17.0, 18.0]]),
        "the copy through the typed point"
    );
}

/// UR-114: an arc of radius 10 offset 12 to both sides with Kaynağı sil: the inner side cannot be made, so the source
/// stays (said) and only the outer copy is added.
#[test]
fn a_failed_side_keeps_the_source() {
    let mut b = bench(&[]);
    let arc = b.add_arc("cizim", [100.0, 100.0], 10.0, 0.0, 2.0);
    let uid = b.doc.uid(arc).expect("a uid").to_string();
    let before = b.doc.len();
    let input: kentos_commands::EntitiesOffset = serde_json::from_value(serde_json::json!({
        "uids": [uid],
        "by": {"kind": "distance", "distance": 12.0, "side": {"x": common::E + 200.0, "y": common::N + 100.0}},
        "bothSides": true,
        "deleteSource": true
    }))
    .expect("an offset");
    let result = kentos_native_application::offset::execute(
        &mut kentos_native_application::ExecutionContext::new(&mut b.doc),
        input,
    );
    let kentos_commands::CommandResult::Completed { warnings, .. } = result else {
        panic!("{result:?}")
    };
    assert!(b.doc.get(arc).is_some(), "the source stays");
    assert_eq!(b.doc.len(), before + 1, "the outer copy only");
    assert!(
        warnings.iter().any(|w| w
            .message
            .starts_with("Kaynağı sil açıktı, ama bir yanın kopyası yapılamadığı")),
        "{warnings:?}"
    );
}

/// UR-103: Kır on a circle says which way round is cut (counter-clockwise from the first point to the second), and
/// does so: top then right leaves the quarter between them.
#[test]
fn breaking_a_circle_says_which_part_goes() {
    let mut b = bench(&[]);
    let circle = b.add_circle("cizim", [120.0, 5.0], 3.0);
    b.spatial.sync(&b.doc);
    b.start("break");
    b.click(120.0, 8.0);
    assert!(
        b.session
            .prompt()
            .text()
            .contains("saat yönünün tersine ikinciye kadar olan kısım silinir"),
        "{}",
        b.session.prompt().text()
    );
    b.click(123.0, 5.0);
    let Entity::Arc(a) = b
        .doc
        .get(circle)
        .or_else(|| Some(b.newest()))
        .expect("the arc")
    else {
        panic!("an arc: {:?}", b.newest())
    };
    let sweep = (a.a1 - a.a0).rem_euclid(std::f64::consts::TAU);
    assert!(
        (sweep - std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{sweep}"
    );
}
