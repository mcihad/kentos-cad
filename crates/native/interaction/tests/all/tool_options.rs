//! The options of Ölçülendirme, Nokta, Çizgi, the polyline's grip menu and Kuzey oku a building's drawing has: no
//! bearing's dimension, no point names, no recorded measurements; Kuzey oku's Coğrafi kuzey only in a drawing with a
//! coordinate system. Expected values are worked out by hand.

use crate::common;

use common::{Bench, E, N, rel};
use kentos_commands::Entity;
use kentos_domain::Slot;
use kentos_interaction::grip_menu::{self, GripAction};
use kentos_interaction::{DimensionMode, Vec2};

/// The empty drawing (TUREF / TM36), snapping off.
fn bench() -> Bench {
    let mut b = Bench::on(common::EMPTY);
    b.draft.snap = false;
    b
}

/// Ölçülendirme has Eğim but no Semt: T is no option.
#[test]
fn the_dimension_offers_no_bearing() {
    let mut b = bench();
    b.start("dimension");
    assert!(!b.options().contains(&"T"), "{:?}", b.options());
    assert!(b.options().contains(&"E"), "{:?}", b.options());
    assert!(!b.type_text("T"));
    assert_eq!(b.memory.dimension_mode, DimensionMode::Aligned);
    assert!(b.type_text("E"));
    assert_eq!(b.memory.dimension_mode, DimensionMode::Slope);
}

/// Nokta offers Kot alone; it writes no name and asks nothing where a point already is.
#[test]
fn the_point_offers_kot_alone() {
    let mut b = bench();
    b.start("point");
    assert_eq!(
        b.session.prompt().text(),
        "Nokta: nokta konumunu belirtin [Kot (Z): yok]"
    );
    assert!(!b.type_text("A"));
    assert!(!b.type_text("K"));
    b.click(1.0, 1.0);
    b.click(1.0, 1.0);
    let mut written = 0;
    for e in b.doc.entities() {
        let Entity::Point(p) = e else { continue };
        written += 1;
        assert_eq!(rel(p.p), [1.0, 1.0]);
        assert_eq!(p.base.label, None);
        assert!(p.base.attrs.is_empty());
    }
    assert_eq!(written, 2);
}

/// A polar point typed records nothing on the line.
#[test]
fn the_line_records_no_typed_measurement() {
    let mut b = bench();
    b.start("line");
    assert!(b.type_text(&format!("{E},{N}")));
    assert!(b.type_text("10<45"));
    assert!(matches!(b.newest(), Entity::Line(_)));
    assert!(b.newest().base().attrs.is_empty());
}

/// The menu of a polyline's edge has Kenar genişliği….
#[test]
fn a_polyline_s_edge_offers_its_width() {
    use kentos_interaction::View;
    let mut b = bench();
    b.start("polyline");
    assert!(b.options().contains(&"E"), "{:?}", b.options());
    b.click(0.0, 0.0);
    b.click(10.0, 0.0);
    b.click(10.0, 10.0);
    b.confirm();
    let slot = Slot(b.newest().base().id);
    b.selection.set([slot]);
    let middle = common::Camera.to_screen(Vec2::new(E + 5.0, N));
    let edge = b
        .run(|_, cx| grip_menu::at(middle, cx))
        .expect("the first edge's middle");
    assert_eq!(edge.header(), "Kenar 1");
    assert!(edge.actions().contains(&GripAction::EdgeWidth));
    assert!(edge.actions().contains(&GripAction::ArcBy));
    assert!(
        b.run(|_, cx| grip_menu::segment_tool(edge, GripAction::EdgeWidth, cx))
            .is_some()
    );
}

/// Kuzey oku offers Coğrafi kuzey in a drawing with a coordinate system alone: without one Yön
/// steps between Plan kuzeyi and Açı, and Coğrafi kuzey chosen is refused and said.
#[test]
fn the_north_arrow_offers_true_north_with_a_coordinate_system_alone() {
    let ways = |b: &Bench| -> Vec<String> {
        b.session
            .option_choices("Y")
            .into_iter()
            .map(|c| c.typed)
            .collect()
    };
    let mut b = bench();
    b.start("northArrow");
    assert_eq!(ways(&b), ["plan", "coğrafi", "açı"]);
    assert!(b.type_text("Y"));
    assert!(
        b.session.prompt().text().contains("Yön (Y): Coğrafi kuzey"),
        "{}",
        b.session.prompt().text()
    );

    let mut b = bench();
    let mut s = b.doc.settings().clone();
    s.srid = 0;
    b.doc.set_settings(s);
    b.start("northArrow");
    assert_eq!(ways(&b), ["plan", "açı"]);
    let setting = b
        .session
        .settings(&Default::default())
        .into_iter()
        .find(|s| s.key == "Y")
        .expect("Yön");
    assert_eq!(setting.choices.len(), 2);
    assert!(b.type_text("Y"));
    assert!(
        b.session.prompt().text().contains("Yön (Y): 0°"),
        "Plan kuzeyi to Açı: {}",
        b.session.prompt().text()
    );
    assert!(b.type_text("Y"));
    assert!(b.session.prompt().text().contains("Yön (Y): Plan kuzeyi"));
    let before = b.doc.revision();
    assert!(!b.run(|s, cx| s.configure("Y", "coğrafi", cx)));
    assert!(
        b.last_text()
            .is_some_and(|t| t.contains("coğrafi kuzey bulunamaz")),
        "{:?}",
        b.last_text()
    );
    assert!(b.session.prompt().text().contains("Yön (Y): Plan kuzeyi"));
    b.click(5.0, 5.0);
    assert_ne!(b.doc.revision(), before, "the plan's north is placed");
}
