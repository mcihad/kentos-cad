//! A point typed with a third number, `X,Y,Z`, in the drawing tools (docs/adr/9407 decisions 46, 48): a new object's
//! vertices have no Z of their own, so the point is not given and the reason is said; Sürdür and Biçim değiştir keep
//! the edited object's dimension, and a new vertex without a Z on an object with Zs has the command ask. The drawing:
//! an open polyline (0, 0), (20, 0), (20, 10) with Zs 2, 6 and 10, an XY line (40, 0)–(50, 0) and a point with a Z of
//! 12.5 at (20, 20). Expected values are worked out by hand.

use crate::common;

use common::{Bench, rel};
use kentos_commands::{Entity, PathEntity};
use kentos_domain::Slot;
use kentos_interaction::Level;

const NEW: &str =
    "Burada yeni nesnelerin Z'si yazılmaz (Z'yi katın kotu verir): noktayı X,Y olarak yazın.";
const FLAT: &str = "Düzenlenen nesne Z'siz: yazılan Z alınmaz. Noktayı X,Y olarak yazın.";
const RELATIVE: &str = "Göreli girişte Z yazılmaz: noktayı @dX,dY olarak yazın.";

/// The drawing above, snapping off: the polyline's slot with Zs and the XY line's.
fn bench() -> (Bench, Slot, Slot) {
    let mut b = Bench::on(common::EMPTY);
    b.draft.snap = false;
    let path = PathEntity {
        space_separator: None,
        ms: None,
        base: common::base("cizim"),
        pts: [[0.0, 0.0], [20.0, 0.0], [20.0, 10.0]]
            .iter()
            .map(|p| common::wire(*p))
            .collect(),
        bulges: None,
        holes: None,
        zs: Some(vec![Some(2.0), Some(6.0), Some(10.0)]),
        parts: None,
        closed: false,
        widths: None,
    };
    let rising = b.doc.add(Entity::Polyline(path)).expect("a slot");
    let flat = b.add_line("cizim", [40.0, 0.0], [50.0, 0.0]);
    b.add_point_z("cizim", [20.0, 20.0], 12.5);
    (b, rising, flat)
}

/// A point typed at (`x`, `y`) of the drawing, its third number as written.
fn at(x: f64, y: f64, z: &str) -> String {
    format!("{},{},{z}", common::E + x, common::N + y)
}

/// The vertices and Zs of the path at `slot`.
fn path(b: &Bench, slot: Slot) -> (Vec<[f64; 2]>, Option<Vec<Option<f64>>>) {
    match b.doc.get(slot).expect("the object") {
        Entity::Polyline(p) | Entity::Polygon(p) => {
            (p.pts.iter().map(|q| rel(*q)).collect(), p.zs.clone())
        }
        other => panic!("a path, not {other:?}"),
    }
}

/// `text` typed gives no point and says why.
fn refused(b: &mut Bench, text: &str) -> String {
    let before = b.points();
    assert!(b.type_text(text), "{text}");
    assert_eq!(b.points(), before, "{text}: no point given");
    assert_eq!(b.last_level(), Some(Level::Warn), "{text}");
    b.last_text().expect("a reason").to_owned()
}

#[test]
fn a_typed_z_is_refused_with_its_reason() {
    for tool in ["line", "polyline", "polygon", "point"] {
        let (mut b, ..) = bench();
        b.start(tool);
        assert_eq!(refused(&mut b, &at(0.0, 0.0, "8.5")), NEW, "{tool}");
        // The point without it is taken as any typed one.
        let before = (b.points(), b.doc.revision());
        assert!(b.type_text(&format!("{},{}", common::E, common::N)));
        assert_ne!((b.points(), b.doc.revision()), before, "{tool}");
        assert_eq!(refused(&mut b, "@1,2,3"), RELATIVE, "{tool}");
    }
}

/// The drawing tools offer no Z of their own and write none, whatever the pointer snaps to.
#[test]
fn a_new_object_has_no_zs() {
    let (mut b, ..) = bench();
    b.draft.snap = true;
    for tool in ["line", "polyline", "polygon", "rectangle", "circle", "arc"] {
        b.start(tool);
        assert!(!b.options().contains(&"Z"), "{tool}: {:?}", b.options());
    }
    b.start("line");
    b.click(20.0, 20.0);
    b.click(20.0, 10.0);
    let Entity::Line(line) = b.newest() else {
        panic!("a line");
    };
    assert_eq!((rel(line.a), rel(line.b)), ([20.0, 20.0], [20.0, 10.0]));
    assert_eq!((line.za, line.zb), (None, None));
}

/// Sürdür on the polyline with Zs: the new vertex has none, so the command asks and nothing is written.
#[test]
fn surdur_on_an_object_with_zs_asks() {
    let (mut b, rising, _) = bench();
    b.start("continue");
    b.click(20.0, 9.5);
    b.click(25.0, 15.0);
    b.confirm();
    assert_eq!(path(&b, rising).0.len(), 3);
    assert!(
        b.last_text()
            .is_some_and(|t| t.contains("Z'li ve Z'siz köşeler birleşiyor")),
        "{:?}",
        b.last_text()
    );
}

/// Sürdür on the XY line stays XY; a typed Z is refused with the reason.
#[test]
fn surdur_keeps_an_xy_object_xy() {
    let (mut b, _, flat) = bench();
    b.start("continue");
    b.click(49.5, 0.0);
    assert_eq!(refused(&mut b, &at(55.0, 5.0, "9")), FLAT);
    b.click(55.0, 5.0);
    b.confirm();
    assert_eq!(
        path(&b, flat),
        (vec![[40.0, 0.0], [50.0, 0.0], [55.0, 5.0]], None)
    );
}
