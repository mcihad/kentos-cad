//! Katmana göre yap and Katmanı sil (docs/adr/9507 §13), worked out by hand on the drawing of the tools' traces: “Çizim”
//! (active) with two lines and a circle, “Kot noktaları” empty, “Kilitli katman” with a line.

use crate::common;

use common::Bench;
use kentos_commands::{BlockDefinition, Entity};
use kentos_interaction::Level;

const TOOLS: &str = include_str!("../../../../../fixtures/interaction/v1/tools.kcad");
const BLOCK: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e70";

fn bench() -> Bench {
    let mut b = Bench::on(TOOLS);
    b.draft.snap = false;
    b
}

/// A line on `layer` with a colour, a line type and a weight of its own.
fn own_look(b: &mut Bench, layer: &str, at: f64) -> kentos_domain::Slot {
    let slot = b.add_line(layer, [at, 30.0], [at + 4.0, 30.0]);
    let mut e = b.doc.get(slot).expect("the line").clone();
    let base = e.base_mut();
    base.color = Some("aci:1".to_owned());
    base.line_weight = Some(0.5);
    base.look.line_type = Some(kentos_commands::LineType::Dashed);
    b.doc.update_many(vec![(slot, e)], "look");
    slot
}

/// A block whose line is on “Kot noktaları” in its own colour, and an insert of it.
fn block(b: &mut Bench) -> kentos_domain::Slot {
    let definition: BlockDefinition = serde_json::from_value(serde_json::json!({
        "id": BLOCK, "name": "Kapı", "base": {"x": 0, "y": 0},
        "entities": [{"kind": "line", "id": 1, "layerId": "kot", "color": "aci:3", "attrs": {},
                      "a": {"x": 0, "y": 0}, "b": {"x": 1, "y": 0}}],
    }))
    .expect("a definition");
    b.doc.merge_blocks(&[definition]).expect("a block");
    let insert: Entity = serde_json::from_value(serde_json::json!({
        "kind": "insert", "id": 0, "layerId": "cizim", "attrs": {}, "block": BLOCK,
        "p": {"x": 487_010.0, "y": 4_420_030.0}, "scale": 1, "rotation": 0,
    }))
    .expect("an insert");
    b.doc.add(insert).expect("room")
}

fn has_look(b: &Bench, slot: kentos_domain::Slot) -> bool {
    let base = b.doc.get(slot).expect("the object").base();
    base.color.is_some() || base.line_weight.is_some() || base.look.line_type.is_some()
}

#[test]
fn the_selection_follows_its_layer_at_once_as_one_step() {
    let mut b = bench();
    let line = own_look(&mut b, "cizim", 0.0);
    b.selection.set(vec![line]);
    b.start("setByLayer");
    assert!(!b.session.is_running(), "nothing to ask without a block");
    assert!(!has_look(&b, line));
    assert_eq!(
        b.last_text(),
        Some("1 nesne katmanının rengini, çizgi tipini, kalınlığını ve saydamlığını aldı.")
    );
    // The edit let go of what was selected before it.
    b.selection.set(vec![line]);
    b.start("setByLayer");
    assert_eq!(b.last_level(), Some(Level::Info), "already so");
    assert!(b.doc.undo().is_some());
    assert!(has_look(&b, line), "one step gives the look back");
}

#[test]
fn a_block_in_the_selection_is_asked_about() {
    let blocks = |b: &Bench| b.doc.blocks()[0].entities[0].base().color.is_some();
    // Enter is Evet.
    for (answer, block_kept) in [(None, false), (Some("E"), false), (Some("Hayır"), true)] {
        let mut b = bench();
        let insert = block(&mut b);
        let line = own_look(&mut b, "cizim", 0.0);
        b.selection.set(vec![insert, line]);
        b.start("setByLayer");
        assert!(b.session.is_running(), "the question");
        assert_eq!(b.options(), ["E", "H"]);
        match answer {
            None => b.confirm(),
            Some(text) => assert!(b.type_text(text)),
        }
        assert!(!b.session.is_running());
        assert!(!has_look(&b, line));
        assert_eq!(blocks(&b), block_kept, "{answer:?}");
        assert!(b.doc.undo().is_some());
        assert!(has_look(&b, line) && blocks(&b), "one step");
    }
}

#[test]
fn esc_at_the_question_writes_nothing() {
    let mut b = bench();
    let insert = block(&mut b);
    b.selection.set(vec![insert]);
    b.start("setByLayer");
    let before = b.doc.to_snapshot_v2();
    b.run(|s, cx| s.cancel(cx));
    assert_eq!(b.doc.to_snapshot_v2(), before);
}

#[test]
fn a_layer_goes_with_its_objects_and_those_in_blocks_after_evet() {
    let mut b = bench();
    let line = b.add_line("kot", [0.0, 30.0], [4.0, 30.0]);
    block(&mut b);
    let objects = b.doc.len();
    b.start("layerDelete");
    b.click(2.0, 30.0);
    assert!(b.doc.layers().get("kot").is_some(), "only gathered");
    b.confirm();
    assert_eq!(
        b.session.prompt().step,
        "“Kot noktaları” katmanı ve üzerindeki 1 nesne silinsin mi? <Hayır>"
    );
    assert!(b.type_text("evet"));
    assert!(b.doc.layers().get("kot").is_none());
    assert!(b.doc.get(line).is_none());
    assert_eq!(b.doc.len(), objects - 1);
    assert!(b.doc.blocks()[0].entities.is_empty(), "the block's too");
    assert_eq!(
        b.last_text(),
        Some("“Kot noktaları” katmanı ve 1 nesne silindi. Geri al ikisini birlikte getirir.")
    );
    assert!(b.doc.undo().is_some());
    assert!(b.doc.layers().get("kot").is_some() && b.doc.get(line).is_some());
    assert_eq!(b.doc.blocks()[0].entities.len(), 1);
}

#[test]
fn enter_and_esc_at_the_question_delete_nothing() {
    for esc in [false, true] {
        let mut b = bench();
        b.add_line("kot", [0.0, 30.0], [4.0, 30.0]);
        let before = b.doc.to_snapshot_v2();
        b.start("layerDelete");
        b.click(2.0, 30.0);
        b.confirm();
        if esc {
            b.run(|s, cx| s.cancel(cx));
        } else {
            b.confirm();
            assert!(!b.session.is_running());
        }
        assert_eq!(b.doc.to_snapshot_v2(), before);
    }
}

#[test]
fn the_active_and_a_locked_layer_stay_and_are_said() {
    let mut b = bench();
    b.start("layerDelete");
    b.click(-10.0, 10.0);
    b.click(14.0, 4.0);
    b.confirm();
    assert!(b.type_text("E"));
    assert!(b.doc.layers().get("cizim").is_some());
    assert!(b.doc.layers().get("kilitli").is_some());
    assert_eq!(b.last_level(), Some(Level::Warn));
    assert!(!b.undo_step(), "nothing was written");
}
