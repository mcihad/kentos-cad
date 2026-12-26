//! The window as a person who knows the standard CAD layout reads it (docs/adr/9509): the ribbon's tabs, the
//! Özellikler palette, the drawing and sheet tabs, the status bar and the right-click menus, at 1440×900. Not a test
//! of correctness and not run by default; the pictures go to `.run/gui-evidence/yerlesim/<KENTOS_SHOTS_SET>`:
//!
//! ```text
//! KENTOS_SHOTS_SET=sonra cargo test -p kentos-desktop layout_scenes -- --ignored --nocapture
//! ```

use iced::{Point, Size, mouse};
use kentos_domain::Slot;
use kentos_ui::snapshot::Snapshot;

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, drawing, find_texts, themed};

struct Scene {
    name: &'static str,
    prepare: fn(&mut App),
    /// Pressed once the window stands: a text's name, the button and which of the places found (from the end: true).
    press: Option<(&'static str, mouse::Button, bool)>,
}

const fn scene(name: &'static str, prepare: fn(&mut App)) -> Scene {
    Scene {
        name,
        prepare,
        press: None,
    }
}

fn nothing(_: &mut App) {}

/// The first object of `kind` selected.
fn first_of(app: &mut App, kinds: &[&str]) {
    let doc = app.document.as_ref().expect("a drawing");
    let ids: Vec<Slot> = kinds
        .iter()
        .filter_map(|kind| {
            doc.model
                .entities()
                .find(|e| e.kind() == *kind)
                .map(|e| Slot(e.base().id))
        })
        .collect();
    app.selection.set(ids);
}

fn sheet(app: &mut App) {
    let _ = app.update(Message::Sheet(kentos_sheet_ui::Message::NewSheet));
    if app.sheets.questions().is_some() {
        let _ = app.update(Message::Sheet(kentos_sheet_ui::Message::Questions(
            kentos_sheet_ui::questions::QuestionsMessage::Make,
        )));
    }
}

fn two_drawings(app: &mut App) {
    assert!(app.park_active());
    let _ = app.update(Message::Opened(Some(Ok(Box::new(drawing(3))))));
}

const SCENES: &[Scene] = &[
    scene("01-giris", nothing),
    scene("02-ekle", |app| app.tab = "insert"),
    scene("03-aciklama", |app| app.tab = "annotate"),
    scene("04-parametrik", |app| app.tab = "parametric"),
    scene("05-gorunum", |app| app.tab = "view"),
    scene("06-yonet", |app| app.tab = "manage"),
    scene("07-cikti", |app| app.tab = "output"),
    scene("08-ek-araclar", |app| app.tab = "extras"),
    scene("10-secim-cizgi", |app| first_of(app, &["polyline"])),
    scene("11-secim-yazi", |app| first_of(app, &["text"])),
    scene("12-secim-karisik", |app| {
        first_of(app, &["polyline", "text", "point", "circle", "line"])
    }),
    scene("13-iki-cizim", two_drawings),
    scene("14-pafta", sheet),
    Scene {
        name: "15-uygulama-menusu",
        prepare: nothing,
        press: None,
    },
    Scene {
        name: "16-pafta-sekmesi-menu",
        prepare: |app| {
            sheet(app);
        },
        press: Some(("Mimari pafta", mouse::Button::Right, true)),
    },
    scene("17-tarama-sekmesi", |app| {
        let _ = app.update(Message::Run("tool.hatch"));
    }),
    Scene {
        name: "18-cizim-menu",
        prepare: |app| first_of(app, &["polyline"]),
        press: None,
    },
];

/// A press at `at`, as a mouse makes it.
fn press(snapshot: &mut Snapshot, app: &mut App, at: Point, button: mouse::Button) {
    let mut update = |app: &mut App, message| {
        let _ = app.update(message);
    };
    snapshot.step(
        app,
        App::view,
        &mut update,
        &[
            iced::Event::Mouse(mouse::Event::CursorMoved { position: at }),
            iced::Event::Mouse(mouse::Event::ButtonPressed(button)),
            iced::Event::Mouse(mouse::Event::ButtonReleased(button)),
        ],
    );
    snapshot.settle(app, App::view, &mut update);
}

#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    let only = std::env::var("KENTOS_SHOTS_ONLY").ok();
    let set = std::env::var("KENTOS_SHOTS_SET").unwrap_or_else(|_| "sonra".to_owned());
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yerlesim")
        .join(set);
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    crate::drawing_fonts::load();
    kentos_ui::theme::motion::set_reduced(true);
    let size = Size::new(1440.0, 900.0);
    for mode in ["dark", "light"] {
        for scene in SCENES {
            if only
                .as_ref()
                .is_some_and(|o| !o.split(',').any(|s| scene.name.contains(s)))
            {
                continue;
            }
            let mut app = app_with_drawing();
            themed(&mut app, mode);
            let _ = app.update(Message::WindowResized(size));
            (scene.prepare)(&mut app);
            let mut snapshot = Snapshot::new(size).expect("a renderer");
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let _ = app.update(Message::Run("view.zoomExtents"));
            snapshot.settle(&mut app, App::view, &mut update);
            // Running a command closes the menu: opened after the view is set.
            if scene.name.contains("uygulama-menusu") {
                let _ = app.update(Message::AppMenu(crate::app_menu::Event::Toggle));
                snapshot.settle(&mut app, App::view, &mut update);
            }
            if scene.name.contains("cizim-menu") {
                let at = Point::new(420.0, 90.0);
                let _ = app.update(Message::Viewport(crate::viewport::Event::RightPressed(at)));
                let _ = app.update(Message::Viewport(crate::viewport::Event::RightClick(at)));
                snapshot.settle(&mut app, App::view, &mut update);
            }
            if let Some((text, button, last)) = scene.press {
                let mut found = find_texts(&mut snapshot, &app, text);
                found.sort_by(|a, b| a.y.total_cmp(&b.y));
                let at = if last { found.last() } else { found.first() };
                match at {
                    Some(at) => press(&mut snapshot, &mut app, at.center(), button),
                    None => println!("{}: “{text}” is not shown", scene.name),
                }
            }
            for _ in 0..3 {
                let _ = snapshot.render(app.view(), &app.theme());
            }
            let file = out.join(format!("{}-{mode}.png", scene.name));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        }
    }
}
