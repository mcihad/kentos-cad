//! The split view's headers and the cards over the drawing (usage review G30-31, G30-32, docs/adr/9370).
//!
//! G30-31: every view's header the same rows in the same order (what it shows and its scale, its theme, what the views
//! follow), each named by what it chooses with a tip; a theme with nothing to choose said, not a list of one.
//! G30-32: Genel bakış and Büyüteç dragged by their title rows and kept where they were left; the magnifier moves away
//! when the pointer comes onto it; the overview fades while the pointer works on the drawing near it.

use iced::{Point, Rectangle, Size};
use kentos_ui::snapshot::{Input, Snapshot};

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, find_texts, make_cad};
use crate::navigation_cards::{Event as NavEvent, Which};
use crate::viewport::Event as ViewEvent;

fn sized(app: &mut App, size: Size) {
    let _ = app.update(Message::WindowResized(size));
    let _ = app.update(Message::Viewport(ViewEvent::Resized(Rectangle::new(
        Point::ORIGIN,
        Size::new(size.width - 320.0, size.height - 240.0),
    ))));
}

fn nav(app: &mut App, e: NavEvent) {
    let _ = app.update(Message::Navigation(e));
}

#[test]
fn every_view_has_the_same_header_with_named_choices() {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    let size = Size::new(1440.0, 900.0);
    sized(&mut app, size);
    let _ = app.update(Message::Run("view.split"));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    let mut update = |app: &mut App, m| {
        let _ = app.update(m);
    };
    snapshot.settle(&mut app, App::view, &mut update);
    // Both views: what they show, their theme said by name, what the views follow.
    assert_eq!(find_texts(&mut snapshot, &app, "Açık çizim").len(), 2);
    assert_eq!(find_texts(&mut snapshot, &app, "Tema: Çizimdeki gibi").len(), 2);
    assert_eq!(find_texts(&mut snapshot, &app, "Bağ: yok").len(), 2);
    assert!(find_texts(&mut snapshot, &app, "Çizimdeki gibi").is_empty());
}

#[test]
fn the_cards_are_dragged_kept_and_keep_out_of_the_way() {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    sized(&mut app, Size::new(1440.0, 900.0));
    let _ = app.update(Message::Run("view.overview"));
    let _ = app.update(Message::Run("view.magnifier"));
    // The overview dragged 40 px right and 30 down: kept in the layout.
    nav(&mut app, NavEvent::Grab(Which::Overview));
    nav(&mut app, NavEvent::Moved(Point::new(100.0, 20.0)));
    nav(&mut app, NavEvent::Moved(Point::new(140.0, 50.0)));
    nav(&mut app, NavEvent::Drop);
    assert_eq!(
        (app.layout.number("overviewX"), app.layout.number("overviewY")),
        (40.0, 30.0)
    );
    // Dragged far off the area, it stays whole inside it.
    nav(&mut app, NavEvent::Grab(Which::Overview));
    nav(&mut app, NavEvent::Moved(Point::new(0.0, 0.0)));
    nav(&mut app, NavEvent::Moved(Point::new(-5000.0, -5000.0)));
    nav(&mut app, NavEvent::Drop);
    assert_eq!(
        (app.layout.number("overviewX"), app.layout.number("overviewY")),
        (-8.0, -8.0)
    );
    // The pointer coming onto the magnifier sends it to its other side, and back.
    let side = |app: &App| format!("{:?}", app.magnifier_state().map(|s| s.1));
    let before = side(&app);
    nav(&mut app, NavEvent::LensEntered);
    assert_ne!(side(&app), before);
    nav(&mut app, NavEvent::LensEntered);
    assert_eq!(side(&app), before);
}

/// The pictures of G30-31 and G30-32, into `.run/gui-evidence/kullanim-9370/`: the split view's two headers, the
/// overview faded under a pointer working near it, and both cards dragged where the user left them.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib view_cards_tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::drawing_fonts::load();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/kullanim-9370");
    std::fs::create_dir_all(&out).expect("a folder");
    let mut update = |app: &mut App, m| {
        let _ = app.update(m);
    };
    for (theme, size) in [("light", Size::new(1440.0, 900.0)), ("dark", Size::new(1280.0, 800.0))] {
        let save = |snapshot: &mut Snapshot, app: &App, name: &str| {
            let file = out.join(format!("{name}-{theme}.png"));
            snapshot.render(app.view(), &app.theme()).save(&file).expect("writes");
            println!("{}", file.display());
        };
        let mut app = app_with_drawing();
        make_cad(&mut app);
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let _ = app.update(Message::Run("view.split"));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        // The theme's tip over the second view.
        if let Some(theme_chip) = find_texts(&mut snapshot, &app, "Tema: Çizimdeki gibi").get(1).copied() {
            snapshot.input(&mut app, App::view, &mut update, Input::Move(theme_chip.center()));
        }
        save(&mut snapshot, &app, "01-bolunmus-gorunum-basliklari");
        let mut app = app_with_drawing();
        make_cad(&mut app);
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let _ = app.update(Message::Run("view.overview"));
        let _ = app.update(Message::Run("view.magnifier"));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        // Both dragged by their title rows: the overview over the parcel, the magnifier down and left.
        for (name, by) in [("Genel bakış", (330.0, 330.0)), ("Büyüteç", (-120.0, 330.0))] {
            if let Some(title) = find_texts(&mut snapshot, &app, name).first().copied() {
                let from = title.center();
                snapshot.input(
                    &mut app,
                    App::view,
                    &mut update,
                    Input::Drag(from, Point::new(from.x + by.0, from.y + by.1)),
                );
            }
        }
        snapshot.input(&mut app, App::view, &mut update, Input::Move(Point::new(860.0, 250.0)));
        save(&mut snapshot, &app, "02-tasinan-kartlar");
        // The pointer on the drawing just right of the overview: it fades, the parcel under it shows.
        if let Some(title) = find_texts(&mut snapshot, &app, "Genel bakış").first().copied() {
            let near = Point::new(title.x + 240.0, title.y + 100.0);
            snapshot.input(&mut app, App::view, &mut update, Input::Move(near));
        }
        save(&mut snapshot, &app, "03-genel-bakis-soluk");
    }
}
