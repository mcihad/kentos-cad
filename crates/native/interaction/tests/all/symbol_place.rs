//! Sembol yerleştir through the session (usage review G30-38, docs/adr/9377): a library symbol placed at each click
//! with its own size and turn, each placement on its own; as a drawing its objects editable one by one; the size and
//! the turn shown by two points. The bench's drawing is at 1:1000; points are east and north differences from (E, N).

use crate::common::{Bench, rel};
use kentos_commands::{Entity, SymbolPlace, SymbolSizeUnit};

const TREE: &str = "genel.nokta.doga.agac";

fn bench() -> Bench {
    let mut b = Bench::new("symbolPlace");
    assert_eq!(b.doc.settings().plot_scale, 1000.0);
    b.type_text("S");
    b.type_text(TREE);
    b
}

fn place_of(e: &Entity) -> (Option<&str>, Option<SymbolPlace>) {
    (e.base().symbol.as_deref(), e.base().look.symbol_place)
}

#[test]
fn a_tree_goes_3_mm_on_paper_turned_30_and_a_second_6_mm_leaves_it() {
    let mut b = bench();
    b.type_text("B");
    b.type_text("3");
    b.type_text("Ç");
    b.type_text("30");
    b.click(10.0, 10.0);
    let first = b.newest().clone();
    let Entity::Point(p) = &first else {
        panic!("a point: {first:?}");
    };
    assert_eq!(rel(p.p), [10.0, 10.0]);
    let three = SymbolPlace {
        size: 3.0,
        unit: SymbolSizeUnit::Paper,
        angle: 30.0,
    };
    assert_eq!(place_of(&first), (Some(TREE), Some(three)));
    b.type_text("B");
    b.type_text("6");
    b.click(20.0, 10.0);
    assert_eq!(
        place_of(b.newest()),
        (Some(TREE), Some(SymbolPlace { size: 6.0, ..three }))
    );
    // The first keeps its own.
    let firsts: Vec<_> = b
        .doc
        .entities()
        .filter(|e| e.base().look.symbol_place == Some(three))
        .collect();
    assert_eq!(firsts.len(), 1);
    // Each placement is its own undo step.
    assert!(b.undo_step());
    assert_eq!(
        b.doc
            .entities()
            .filter(|e| e.base().symbol.is_some())
            .count(),
        1
    );
}

#[test]
fn as_a_drawing_the_symbol_is_objects_of_its_own() {
    let mut b = bench();
    b.type_text("F");
    let before = b.doc.entities().count();
    b.click(0.0, 0.0);
    let written: Vec<&Entity> = b.doc.entities().skip(before).collect();
    // Ağaç's picture: its crown (an ellipse) and its trunk, two filled areas in its green.
    assert_eq!(written.len(), 2, "{written:?}");
    assert!(
        written
            .iter()
            .all(|e| matches!(e, Entity::Hatch(_)) && e.base().symbol.is_none())
    );
    assert!(
        written
            .iter()
            .all(|e| e.base().color.as_deref() == Some("#3e8e41"))
    );
    // 3 mm on paper at 1:1000 is 3 m: the trunk's foot is near the place's south.
    let Entity::Hatch(trunk) = written[1] else {
        unreachable!()
    };
    let lowest = trunk
        .ring
        .iter()
        .map(|q| rel(*q)[1])
        .fold(f64::INFINITY, f64::min);
    // The trunk runs to y 92 of the 100 high picture: 0.42 of 3 m below the middle.
    assert!((lowest + 1.26).abs() < 1e-9, "{lowest}");
}

#[test]
fn the_size_and_the_turn_are_shown_by_two_points() {
    let mut b = bench();
    b.type_text("B");
    b.click(0.0, 0.0);
    b.click(3.0, 4.0);
    // 5 m at 1:1000 is 5 mm on paper.
    assert_eq!(b.memory.symbol_place.size, 5.0);
    b.type_text("Ç");
    b.click(0.0, 0.0);
    b.click(0.0, 2.0);
    assert!((b.memory.symbol_place.angle - 90.0).abs() < 1e-12);
    b.type_text("R");
    assert!(b.memory.symbol_place.world);
    b.click(5.0, 5.0);
    assert_eq!(
        b.newest().base().look.symbol_place,
        Some(SymbolPlace {
            size: 5.0,
            unit: SymbolSizeUnit::World,
            angle: 90.0
        })
    );
}

#[test]
fn a_word_of_its_name_finds_the_symbol() {
    let mut b = Bench::new("symbolPlace");
    // No symbol yet: the click asks for one.
    let before = b.doc.entities().count();
    b.click(0.0, 0.0);
    assert_eq!(b.doc.entities().count(), before);
    b.type_text("trafo");
    assert_eq!(
        b.memory.symbol_place.symbol.as_str(),
        "genel.nokta.altyapi.trafo"
    );
    b.click(0.0, 0.0);
    assert_eq!(
        b.newest().base().symbol.as_deref(),
        Some("genel.nokta.altyapi.trafo")
    );
}
