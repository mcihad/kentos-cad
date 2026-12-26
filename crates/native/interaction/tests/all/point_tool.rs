//! Nokta (docs/adr/0152 §2) through the session, over the native document: Kot kept for as long as the app lives,
//! Ctrl+Z, and `#ad` giving a named point's place to the running tool. Values worked out by hand from the ADR's
//! rules.

use crate::common;

use common::{Bench, E, N, rel};
use kentos_commands::{Entity, EntityBase, PointEntity, TextEntity};
use kentos_domain::Slot;
use kentos_interaction::Level;

fn bench() -> Bench {
    let mut b = Bench::on(include_str!(
        "../../../../../fixtures/interaction/v1/empty.kcad"
    ));
    b.draft.snap = false;
    b
}

fn points(b: &Bench) -> Vec<PointEntity> {
    b.doc
        .entities()
        .filter_map(|e| match e {
            Entity::Point(p) => Some(p.clone()),
            _ => None,
        })
        .collect()
}

fn add_point(b: &mut Bench, at: [f64; 2], label: Option<&str>) -> Slot {
    let point = PointEntity {
        base: EntityBase {
            label: label.map(str::to_owned),
            ..common::base("cizim")
        },
        p: kentos_commands::Vec2 {
            x: E + at[0],
            y: N + at[1],
        },
        z: None,
        parts: None,
    };
    b.doc.add(Entity::Point(point)).expect("a slot")
}

/// The points' places and elevations.
fn seen(b: &Bench) -> Vec<([f64; 2], Option<f64>)> {
    points(b).iter().map(|p| (rel(p.p), p.z)).collect()
}

fn typed_at(de: f64, dn: f64) -> String {
    format!("#{},{}", E + de, N + dn)
}

fn prompt(z: &str) -> String {
    format!("Nokta: nokta konumunu belirtin [Kot (Z): {z}]")
}

#[test]
fn writes_plain_points_each_its_own_undo_step() {
    let mut b = bench();
    b.start("point");
    assert_eq!(b.session.prompt().text(), prompt("yok"));
    b.click(10.0, 5.0);
    let p = &points(&b)[0];
    assert_eq!((rel(p.p), p.z), ([10.0, 5.0], None));
    assert!(p.base.attrs.is_empty());
    assert_eq!(p.base.layer_id, "cizim");
    assert_eq!(b.doc.undo().as_deref(), Some("Ekle"));
    // A confirm leaves: it holds no point.
    b.confirm();
    assert_eq!(b.session.tool_id(), "select");
}

/// Kot is asked while a click waits, given to the points after it, kept for the tool's next run and cleared by an
/// empty Enter; Esc and Ctrl+Z leave the question with the old value.
#[test]
fn kot_is_given_to_the_points_after_it() {
    let mut b = bench();
    b.start("point");
    assert!(b.type_text("Z"));
    assert_eq!(
        b.session.prompt().text(),
        "Nokta: noktaların kotunu yazın, metre (boş Enter: kotsuz)"
    );
    b.click(1.0, 1.0);
    assert!(points(&b).is_empty(), "the click waits");
    assert!(b.type_text("12.5"));
    assert_eq!(b.session.prompt().text(), prompt("12.500 m"));
    b.click(2.0, 2.0);
    b.confirm();
    b.start("point");
    b.click(3.0, 3.0);
    assert!(b.type_text("Z"));
    b.undo_step();
    assert_eq!(b.session.prompt().text(), prompt("12.500 m"));
    assert!(b.type_text("Z"));
    b.confirm();
    assert_eq!(b.session.prompt().text(), prompt("yok"));
    b.click(4.0, 4.0);
    assert_eq!(
        seen(&b),
        [
            ([2.0, 2.0], Some(12.5)),
            ([3.0, 3.0], Some(12.5)),
            ([4.0, 4.0], None)
        ]
    );
    // Ctrl+Z takes the newest point back.
    b.undo_step();
    assert_eq!(seen(&b).len(), 2);
}

#[test]
fn named_point_gives_the_running_tool_its_place_as_if_clicked() {
    let mut b = bench();
    add_point(&mut b, [3.0, 4.0], Some(" 101 "));
    add_point(&mut b, [9.0, 9.0], Some("102"));
    add_point(&mut b, [8.0, 8.0], Some("102"));
    b.doc
        .add(Entity::Text(TextEntity {
            annotative: None,
            base: common::base("cizim"),
            p: kentos_commands::Vec2 {
                x: E + 1.0,
                y: N + 1.0,
            },
            text: "103".into(),
            height: 1.0,
            rotation: 0.0,
            align: None,
            width_factor: None,
            mask: false,
            label_of: None,
            label_scale: None,
            paragraph: Default::default(),
            face: Default::default(),
            path: None,
            z: None,
        }))
        .expect("a slot");
    b.start("line");
    assert!(b.type_text("#101"));
    assert!(b.type_text("  # 102 "));
    assert_eq!(
        b.last_text(),
        Some("#102: bu adda 2 nokta var; koordinatı yazın.")
    );
    // A text is no point.
    assert!(b.type_text("#103"));
    assert_eq!(b.last_text(), Some("#103: bu adda nokta yok."));
    assert_eq!(b.last_level(), Some(Level::Warn));
    // “#” alone is no name: the tool's (and not understood).
    assert!(!b.type_text("#"));
    assert!(b.type_text(&typed_at(7.0, 7.0)));
    let line = b
        .doc
        .entities()
        .find_map(|e| match e {
            Entity::Line(l) => Some(l.clone()),
            _ => None,
        })
        .expect("a line");
    assert_eq!((rel(line.a), rel(line.b)), ([3.0, 4.0], [7.0, 7.0]));
}

#[test]
fn named_point_says_so_where_no_point_is_asked() {
    let mut b = bench();
    add_point(&mut b, [3.0, 4.0], Some("101"));
    b.start("move");
    assert!(b.type_text("#101"));
    assert_eq!(b.last_text(), Some("#101: bu adımda nokta istenmiyor."));
}
