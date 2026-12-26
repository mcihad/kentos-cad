//! The order and the defaults of the questions of the most used commands (docs/adr/9505 §5): what Enter keeps, and the
//! option keys of the standard beside the Turkish ones. Values worked out by hand.

use crate::common;

use common::{Bench, E, N, rel};
use kentos_commands::Entity;
use kentos_domain::Slot;
use kentos_interaction::ViewChange;

fn line(b: &Bench, slot: Slot) -> [[f64; 2]; 2] {
    let Some(Entity::Line(l)) = b.doc.get(slot) else {
        panic!("a line at {slot:?}: {:?}", b.doc.get(slot));
    };
    [rel(l.a), rel(l.b)]
}

fn near(a: &[[f64; 2]], b: &[[f64; 2]]) -> bool {
    a.len() == b.len()
        && a.iter()
            .flatten()
            .zip(b.iter().flatten())
            .all(|(x, y)| (x - y).abs() < 1e-9)
}

/// Enter at Çizgi's first point goes on from the last point of the command before; a new drawing has none.
#[test]
fn a_line_goes_on_from_the_last_point() {
    let mut b = Bench::new("line");
    b.confirm();
    assert!(!b.session.is_running(), "no last point: it leaves");
    b.start("circle");
    b.click(4.0, 3.0);
    b.click(6.0, 3.0);
    b.start("line");
    assert_eq!(b.options(), ["Enter"]);
    b.confirm();
    assert_eq!(b.points(), 1);
    assert!(b.type_text("1,2"));
    let Entity::Line(l) = b.newest() else {
        panic!("a line");
    };
    assert_eq!([rel(l.a), rel(l.b)], [[6.0, 3.0], [7.0, 5.0]]);
}

/// Daire's last radius waits for Enter, for the diameter as twice it.
#[test]
fn enter_draws_a_circle_of_the_last_radius() {
    let mut b = Bench::new("circle");
    b.click(0.0, 0.0);
    assert!(b.type_text("2.5"));
    b.click(10.0, 0.0);
    assert!(
        b.session
            .prompt()
            .text()
            .contains("yarıçapı gösterin ya da yazın (Enter: 2.500 m)")
    );
    assert!(b.type_text("d"), "the standard key of Çap");
    assert!(b.session.prompt().text().contains("(Enter: 5.000 m)"));
    b.confirm();
    let Entity::Circle(c) = b.newest() else {
        panic!("a circle");
    };
    assert_eq!((rel(c.c), c.r), ([10.0, 0.0], 2.5));
}

/// Taşı and Kopyala: Enter for the second point takes the first as the displacement.
#[test]
fn the_first_point_is_the_displacement_at_enter() {
    let mut b = Bench::new("line");
    let slot = b.add_line("cizim", [0.0, 0.0], [10.0, 0.0]);
    b.selection.set([slot]);
    b.start("move");
    assert!(b.type_text("3,-4"));
    b.confirm();
    assert!(!b.session.is_running());
    assert!(near(&line(&b, slot), &[[3.0, -4.0], [13.0, -4.0]]));

    // The edit let go of what was selected before it.
    b.selection.set([slot]);
    b.start("copy");
    assert!(b.type_text("0,5"));
    b.confirm();
    assert!(!b.session.is_running(), "one copy, and it ends");
    let Entity::Line(l) = b.newest() else {
        panic!("a line");
    };
    assert_eq!([rel(l.a), rel(l.b)], [[3.0, 1.0], [13.0, 1.0]]);
}

/// Kopyala goes on after a copy: Geri takes the newest back, Enter ends without another.
#[test]
fn a_copy_is_taken_back_and_enter_ends() {
    let mut b = Bench::new("line");
    let slot = b.add_line("cizim", [0.0, 0.0], [10.0, 0.0]);
    b.selection.set([slot]);
    b.start("copy");
    b.click(0.0, 0.0);
    assert_eq!(b.options(), ["A", "Enter"]);
    b.click(0.0, 5.0);
    b.click(0.0, 10.0);
    assert_eq!(b.doc.len(), 3);
    assert!(b.type_text("u"), "the standard key of Geri");
    assert_eq!(b.doc.len(), 2);
    b.confirm();
    assert!(!b.session.is_running());
    assert_eq!(b.doc.len(), 2);
}

/// Ötele: the distance shown by two points, then Çoklu offsets each copy on, and Geri takes the last back.
#[test]
fn offset_shows_its_distance_and_goes_on_from_its_copies() {
    let mut b = Bench::new("line");
    let slot = b.add_line("cizim", [0.0, 0.0], [10.0, 0.0]);
    b.start("offset");
    b.click(20.0, 0.0);
    b.click(20.0, 2.0);
    assert_eq!(b.memory.offset_distance, 2.0);
    b.click(5.0, 0.0);
    assert!(b.type_text("m"), "the standard key of Çoklu");
    b.click(5.0, 9.0);
    b.click(5.0, 9.0);
    let copies: Vec<_> = (0..64)
        .map(Slot)
        .filter(|s| *s != slot && b.doc.get(*s).is_some())
        .map(|s| line(&b, s))
        .collect();
    assert_eq!(copies.len(), 2);
    assert!(near(&copies[0], &[[0.0, 2.0], [10.0, 2.0]]));
    assert!(
        near(&copies[1], &[[0.0, 4.0], [10.0, 4.0]]),
        "from the copy"
    );
    b.confirm();
    assert!(b.session.is_running(), "back to picking");
    assert!(b.type_text("u"));
    assert_eq!(b.doc.len(), 2);
    b.confirm();
    assert!(!b.session.is_running());
}

/// Katman: the copy goes on the active layer instead of the object's.
#[test]
fn offset_puts_the_copy_on_the_active_layer_when_asked() {
    let mut b = Bench::on(include_str!(
        "../../../../../fixtures/interaction/v1/objects.kcad"
    ));
    b.draft.snap = false;
    let layers = b.doc.layers();
    let other = layers
        .leaves()
        .into_iter()
        .map(|l| l.id.clone())
        .find(|id| id != "cizim" && !layers.is_locked(id))
        .expect("a second open layer");
    b.add_line("cizim", [60.0, 0.0], [70.0, 0.0]);
    assert!(b.doc.set_active_layer(&other));
    b.start("offset");
    assert!(b.type_text("L"), "the standard key of Katman");
    b.confirm();
    b.click(65.0, 0.0);
    b.click(65.0, 9.0);
    assert_eq!(b.newest().base().layer_id, other);
}

/// Köşe yuvarla as the standard asks it: R, the radius, two picks; Shift at the second makes a sharp corner and keeps
/// the radius.
#[test]
fn a_fillet_takes_its_radius_first() {
    let mut b = Bench::new("line");
    let a = b.add_line("cizim", [0.0, 0.0], [10.0, 0.0]);
    let c = b.add_line("cizim", [0.0, 2.0], [0.0, 10.0]);
    b.start("fillet");
    assert!(b.type_text("r"));
    assert!(b.type_text("3"));
    b.click(8.0, 0.0);
    b.click(0.0, 8.0);
    assert_eq!(b.last_text(), Some("Köşe 3.000 m yarıçapla yuvarlandı."));
    assert!(near(&line(&b, a), &[[3.0, 0.0], [10.0, 0.0]]));
    assert!(near(&line(&b, c), &[[0.0, 3.0], [0.0, 10.0]]));
    // Geri: the corner is as it was.
    assert!(b.type_text("u"));
    assert_eq!(b.doc.len(), 2);
    b.click(8.0, 0.0);
    b.shift = true;
    b.click(0.0, 8.0);
    b.shift = false;
    assert_eq!(b.doc.len(), 2, "no arc");
    assert!(near(&line(&b, a), &[[0.0, 0.0], [10.0, 0.0]]));
    assert!(near(&line(&b, c), &[[0.0, 0.0], [0.0, 10.0]]));
    assert_eq!(b.memory.fillet_radius, Some(3.0));
}

/// Pah by its standard key: the two distances, then the two lines in their order.
#[test]
fn a_chamfer_takes_its_distances_first() {
    let mut b = Bench::new("line");
    let a = b.add_line("cizim", [0.0, 0.0], [10.0, 0.0]);
    let c = b.add_line("cizim", [0.0, 0.0], [0.0, 10.0]);
    b.start("chamfer");
    assert!(b.type_text("d"));
    assert!(b.type_text("1,2"));
    b.click(8.0, 0.0);
    b.click(0.0, 8.0);
    assert!(near(&line(&b, a), &[[1.0, 0.0], [10.0, 0.0]]));
    assert!(near(&line(&b, c), &[[0.0, 2.0], [0.0, 10.0]]));
}

/// Düzgün çokgen: sides, centre, the circle kept by Enter, the radius.
#[test]
fn a_polygon_is_asked_in_the_standard_order() {
    let mut b = Bench::new("regularPolygon");
    assert!(b.type_text("6"));
    b.click(0.0, 0.0);
    assert_eq!(b.options(), ["İ", "D"]);
    b.confirm();
    assert_eq!(b.points(), 1, "Enter keeps the circle, not leaves");
    assert!(b.type_text("4"));
    // Circumscribed about the circle: a square's middles 4 from the centre, its corners 4√2.
    b.start("regularPolygon");
    assert!(b.type_text("4"));
    b.click(50.0, 0.0);
    assert!(b.type_text("c"), "the standard key of Dıştan");
    assert!(b.type_text("4"));
    let Entity::Polygon(p) = b.newest() else {
        panic!("a polygon");
    };
    let mut xs: Vec<f64> = p.pts.iter().map(|q| q.x - E - 50.0).collect();
    xs.sort_by(f64::total_cmp);
    assert!(
        (xs[0] + 4.0).abs() < 1e-9 && (xs[3] - 4.0).abs() < 1e-9,
        "{xs:?}"
    );
    // By an edge, with the standard key.
    b.start("regularPolygon");
    b.confirm();
    assert!(b.type_text("e"));
    b.click(-20.0, 0.0);
    b.click(-18.0, 0.0);
    let Entity::Polygon(p) = b.newest() else {
        panic!("a polygon");
    };
    assert_eq!(p.pts.len(), 4);
}

/// Esnet: Enter after the window ends the selection; Enter again asks the displacement, and at the second point the
/// first is the displacement.
#[test]
fn a_stretch_takes_the_standard_enters() {
    let mut b = Bench::new("line");
    let slot = b.add_line("cizim", [0.0, 0.0], [10.0, 0.0]);
    b.start("stretch");
    b.click(12.0, 2.0);
    b.click(8.0, -2.0);
    b.confirm();
    assert!(b.session.is_running());
    b.confirm();
    assert!(b.type_text("1,2"));
    assert!(near(&line(&b, slot), &[[0.0, 0.0], [11.0, 2.0]]));
    b.start("stretch");
    b.click(12.0, 4.0);
    b.click(8.0, 1.0);
    b.confirm();
    let base = format!("{},{}", -1, -2);
    assert!(b.type_text(&base));
    b.confirm();
    assert!(!b.session.is_running());
    assert!(near(&line(&b, slot), &[[0.0, 0.0], [10.0, 0.0]]));
}

/// Yazı: a typed height and an angle before the field; the next text of the run opens its field at once.
#[test]
fn a_text_asks_its_height_and_angle_once() {
    let mut b = Bench::new("text");
    b.click(0.0, 0.0);
    assert!(b.type_text("5"));
    assert!(b.type_text("90"));
    let Some(ViewChange::Text(field)) = b.views.last().cloned() else {
        panic!("a field: {:?}", b.views);
    };
    assert_eq!((field.height, field.rotation), (5.0, 90.0));
    assert_eq!(b.memory.text_angle, 90.0);
    b.run(|s, cx| s.text_typed(Some("Bir"), cx));
    b.views.clear();
    b.click(10.0, 0.0);
    assert_eq!(b.views.len(), 1, "no question again");
}

/// Pencere yakınlaştır's typed answers: a scale, the view commands by their standard keys, and a new middle.
#[test]
fn the_zoom_takes_a_scale_or_an_option() {
    for (typed, want) in [
        ("2x", ViewChange::Scale(2.0)),
        ("0.5X", ViewChange::Scale(0.5)),
        (".5x", ViewChange::Scale(0.5)),
        ("e", ViewChange::Command("view.zoomExtents")),
        ("a", ViewChange::Command("view.zoomExtents")),
        ("p", ViewChange::Command("view.previous")),
        ("o", ViewChange::Command("view.zoomSelection")),
    ] {
        let mut b = Bench::new("zoomWindow");
        assert!(b.type_text(typed), "{typed}");
        assert_eq!(b.views, [want], "{typed}");
        assert!(!b.session.is_running(), "{typed}");
    }
    let mut b = Bench::new("zoomWindow");
    assert!(b.type_text("c"));
    b.click(5.0, 6.0);
    assert_eq!(
        b.views,
        [ViewChange::Center(kentos_interaction::Vec2::new(
            E + 5.0,
            N + 6.0
        ))]
    );
    assert!(b.session.confirms());
    b.confirm();
    assert!(!b.session.is_running());
    // A bare number says how a scale is written, and nothing moves.
    let mut b = Bench::new("zoomWindow");
    assert!(b.type_text("2"));
    assert!(b.views.is_empty() && b.session.is_running());
}

/// No option's standard key is another option's own key in the same prompt: typed, it would do the other thing.
#[test]
fn no_standard_key_is_another_options_own_key() {
    for id in [
        "line",
        "polyline",
        "polygon",
        "circle",
        "arc",
        "rectangle",
        "regularPolygon",
        "offset",
        "fillet",
        "chamfer",
        "trim",
        "extend",
        "move",
        "copy",
        "rotate",
        "scale",
        "mirror",
        "stretch",
        "text",
        "zoomWindow",
        "ellipse",
    ] {
        let mut b = Bench::new("line");
        let slot = b.add_line("cizim", [0.0, 0.0], [10.0, 0.0]);
        if ["move", "copy", "rotate", "scale", "mirror"].contains(&id) {
            b.selection.set([slot]);
        }
        b.start(id);
        for step in 0..4 {
            let prompt = b.session.prompt();
            for option in &prompt.options {
                let Some(key) = option.standard_key() else {
                    continue;
                };
                let found = prompt.option_for_standard(&key).map(|found| found.key);
                let own = prompt.options.iter().find(|o| o.key == key);
                assert!(
                    own.is_none_or(|o| o.key == option.key),
                    "{id} step {step}: {key} of {} is {}'s own",
                    option.key,
                    own.map_or("", |o| o.key)
                );
                if own.is_none() {
                    assert_eq!(found, Some(option.key), "{id} step {step}: {key}");
                }
            }
            if !b.session.is_running() {
                break;
            }
            let at = f64::from(step) * 7.0;
            b.click(20.0 + at, 20.0 + at * at);
        }
    }
}

/// Döndür's last angle waits for Enter; before the first there is none, and Enter leaves.
#[test]
fn a_rotation_repeats_the_last_angle_at_enter() {
    let mut b = Bench::new("line");
    let slot = b.add_line("cizim", [0.0, 0.0], [10.0, 0.0]);
    b.selection.set([slot]);
    b.start("rotate");
    b.click(0.0, 0.0);
    assert!(!b.session.prompt().text().contains("Enter"));
    assert!(b.type_text("100"), "a quarter turn in grads");
    assert!(near(&line(&b, slot), &[[0.0, 0.0], [0.0, 10.0]]));
    // The edit let go of what was selected before it.
    b.selection.set([slot]);
    b.start("rotate");
    b.click(0.0, 0.0);
    assert!(b.session.prompt().text().contains("(Enter: 100.0000g)"));
    b.confirm();
    assert!(!b.session.is_running());
    assert!(near(&line(&b, slot), &[[0.0, 0.0], [-10.0, 0.0]]));
}

/// Buda: Geri comes with the first cut and takes the newest back.
#[test]
fn a_trim_is_taken_back() {
    let mut b = Bench::new("line");
    let slot = b.add_line("cizim", [0.0, 0.0], [10.0, 0.0]);
    b.add_line("cizim", [4.0, -5.0], [4.0, 5.0]);
    b.start("trim");
    assert!(!b.options().contains(&"G"));
    b.click(8.0, 0.0);
    assert!(near(&line(&b, slot), &[[0.0, 0.0], [4.0, 0.0]]));
    assert!(b.type_text("u"), "the standard key of Geri");
    assert!(near(&line(&b, slot), &[[0.0, 0.0], [10.0, 0.0]]));
    assert!(!b.options().contains(&"G"));
}
