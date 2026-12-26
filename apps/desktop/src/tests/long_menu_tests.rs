//! Long menus (usage review G30-45, docs/adr/9391): the commands last run come first in a list of more than twelve,
//! every row is found by its typed names too, and the kit lays such a list out in one column under its search row.
//! `screens` draws Giriş › Değiştir's corner panel whole, narrowed by typing and with the pointer in its second column,
//! and the drawing's right-click menu, into `.run/gui-evidence/kullanim-9391/`.

use iced::Size;
use kentos_ui::snapshot::{Input, Snapshot};

use crate::app::{App, Message};
use crate::files_testing::app_with_drawing;

/// The commands run from the ribbon, a menu or a key are kept, the latest first, each once.
#[test]
fn the_commands_last_run_are_kept_latest_first() {
    let mut app = app_with_drawing();
    for id in ["view.zoomExtents", "view.previous", "view.zoomExtents", "tool.cancel"] {
        let _ = app.update(Message::Run(id));
    }
    assert_eq!(app.recent_runs[..3], ["tool.cancel", "view.zoomExtents", "view.previous"]);
    assert_eq!(app.recent_of(&["view.previous", "view.zoomExtents", "file.save"]), ["view.zoomExtents", "view.previous"]);
}

/// A long list starts with its commands last run under Son kullanılanlar; a short one does not. Its rows carry their
/// commands' typed names for the search.
#[test]
fn a_long_list_starts_with_its_commands_last_run() {
    let long: Vec<&'static str> = crate::catalog::catalog()
        .commands()
        .iter()
        .filter(|c| c.id.starts_with("view."))
        .map(|c| c.id)
        .take(14)
        .collect();
    assert_eq!(long.len(), 14);
    let recent = [long[9], long[2]];
    let menu = format!("{:?}", crate::view::headed_menu_of(&long, &[], &[], &[], None, &recent));
    let header = menu.find("Header(\"Son kullanılanlar\")").expect("Son kullanılanlar first");
    let tenth = crate::catalog::catalog().get(long[9]).expect("a command").title;
    let first_row = menu.find(&format!("label: {tenth:?}")).expect("its row");
    assert!(header < first_row, "{menu}");
    // Short: no such section.
    let short = format!("{:?}", crate::view::headed_menu_of(&long[..5], &[], &[], &[], None, &recent));
    assert!(!short.contains("Son kullanılanlar"), "{short}");
    // Çizgi's typed names ride on its row.
    let line = format!("{:?}", crate::view::menu_of(&["tool.line"], &[], &[], None));
    assert!(line.contains("keywords: [") && line.contains("\"L\""), "{line}");
}

/// Giriş with its Değiştir group's corner panel open (twenty commands the ribbon has no room for: a search row).
fn corner_open(snapshot: &mut Snapshot, app: &mut App) {
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    snapshot.settle(app, App::view, &mut update);
    crate::tools_screens::open_more(snapshot, app, "Değiştir");
    snapshot.settle(app, App::view, &mut update);
}

fn home() -> App {
    let mut app = mimari();
    app.tab = "home";
    app
}

fn mimari() -> App {
    let mut app = crate::ribbon_grid_tests::light_app();
    app.tab = "arch";
    app
}

/// “Diğer ▾” holds what the ribbon has no room for and says nothing twice (docs/adr/9513): Kopyala stands on the ribbon
/// alone, Kır in the corner alone. The group folded into one button holds both.
#[test]
fn the_corner_repeats_nothing_the_ribbon_shows() {
    let size = Size::new(1372.0, 820.0);
    let mut app = home();
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    let count = |s: &mut Snapshot, app: &App, text: &str| crate::files_testing::find_texts(s, app, text).len();
    snapshot.settle(&mut app, App::view, &mut |app: &mut App, message| {
        let _ = app.update(message);
    });
    assert_eq!((count(&mut snapshot, &app, "Kopyala"), count(&mut snapshot, &app, "Kır")), (1, 0));
    corner_open(&mut snapshot, &mut app);
    assert_eq!((count(&mut snapshot, &app, "Kopyala"), count(&mut snapshot, &app, "Kır")), (1, 1));

    // Blok stands folded at this width: its own tools are in its panel, for none is on the ribbon.
    let panel = crate::catalog::catalog()
        .tabs()
        .find(|t| t.id == "home")
        .and_then(|t| t.panels.iter().find(|p| p.label == "Blok"))
        .expect("the group");
    let own = panel.commands();
    let mut app = home();
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    snapshot.settle(&mut app, App::view, &mut |app: &mut App, message| {
        let _ = app.update(message);
    });
    crate::tools_screens::open_folded(&mut snapshot, &mut app, "Blok");
    let first = crate::catalog::catalog().get(own[0]).expect("a command");
    assert!(
        count(&mut snapshot, &app, first.title) + count(&mut snapshot, &app, first.short) > 0,
        "{} is in the folded panel",
        first.title
    );
}

/// Typing into Değiştir's corner panel narrows it to the rows that say the letters, Turkish letters folded; Esc clears
/// what is typed before it closes the panel.
#[test]
fn typing_into_a_long_panel_narrows_it() {
    let size = Size::new(1372.0, 820.0);
    let mut app = home();
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    corner_open(&mut snapshot, &mut app);
    let find = |s: &mut Snapshot, app: &App, text: &str| crate::files_testing::find_text(s, app, text).is_some();
    assert!(find(&mut snapshot, &app, "Bu listede aramak için yazın"), "the search row");
    assert!(find(&mut snapshot, &app, "Uzat-kısalt") && find(&mut snapshot, &app, "Yönü çevir"));
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    snapshot.input(&mut app, App::view, &mut update, Input::Type("YONU".into()));
    snapshot.settle(&mut app, App::view, &mut update);
    assert!(find(&mut snapshot, &app, "Yönü çevir"), "the row that says it");
    assert!(!find(&mut snapshot, &app, "Uzat-kısalt"), "a row that does not goes");
    snapshot.input(&mut app, App::view, &mut update, Input::Key(iced::keyboard::key::Named::Escape));
    snapshot.settle(&mut app, App::view, &mut update);
    assert!(find(&mut snapshot, &app, "Uzat-kısalt"), "Esc clears what is typed, the panel stays");
}

/// The pictures: Değiştir's corner panel whole and narrowed, the longest lists.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib long_menu_tests::screens -- --ignored --nocapture"]
fn screens() {
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/kullanim-9391");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let size = Size::new(1372.0, 560.0);
    let save = |snapshot: &mut Snapshot, app: &App, name: &str| {
        let file = out.join(format!("{name}.png"));
        snapshot.render(app.view(), &app.theme()).save(&file).expect("writes the picture");
        println!("{}", file.display());
    };
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    let mut app = home();
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    corner_open(&mut snapshot, &mut app);
    save(&mut snapshot, &app, "01-degistir-kosesi");
    snapshot.input(&mut app, App::view, &mut update, Input::Type("yonu".into()));
    snapshot.settle(&mut app, App::view, &mut update);
    save(&mut snapshot, &app, "02-degistir-aranan");
    // The longest lists at 1372 × 760: Seçim süzgeci's 33 kinds and Ölçülendirme's family, one column each (a list
    // taller than the window scrolls).
    let size = Size::new(1372.0, 760.0);
    for (tab, name, open) in [
        ("modify", "04-secim-suzgeci", "Seçim süzgeci"),
        ("annotate", "05-olculendirme", "dimension"),
    ] {
        let mut app = mimari();
        app.tab = tab;
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        if open == "dimension" {
            crate::tools_screens::open_split(&mut snapshot, &mut app, open);
        } else {
            crate::tools_screens::open_ribbon_menu(&mut snapshot, &mut app, open);
        }
        snapshot.settle(&mut app, App::view, &mut update);
        save(&mut snapshot, &app, name);
    }
    // The pointer in the second column lights the row under it (Yönü çevir), and the drawing's right-click menu.
    let size = Size::new(1372.0, 820.0);
    let mut app = home();
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    corner_open(&mut snapshot, &mut app);
    if let Some(at) = crate::files_testing::find_texts(&mut snapshot, &app, "Yönü çevir")
        .into_iter()
        .find(|at| at.y > 150.0)
    {
        let point = iced::Point::new(at.x + 4.0, at.y + at.height / 2.0);
        snapshot.input(&mut app, App::view, &mut update, Input::Move(point));
    }
    save(&mut snapshot, &app, "06-ikinci-sutunda-imlec");
    let mut app = mimari();
    app.tab = "home";
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    snapshot.settle(&mut app, App::view, &mut update);
    let area = app.viewport.bounds;
    let at = iced::Point::new(area.x + area.width * 0.3, area.y + area.height * 0.2);
    snapshot.input(&mut app, App::view, &mut update, Input::RightClick(at));
    save(&mut snapshot, &app, "07-sag-tik");
    // With everything selected the menu is long: two columns, the pointer on a row of the second.
    let _ = app.update(Message::Run("edit.selectAll"));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    snapshot.settle(&mut app, App::view, &mut update);
    snapshot.input(&mut app, App::view, &mut update, Input::RightClick(at));
    if let Some(row) = crate::files_testing::find_texts(&mut snapshot, &app, "Seçime sığdır")
        .into_iter()
        .find(|row| row.y > 150.0)
    {
        let point = iced::Point::new(row.x + 4.0, row.y + row.height / 2.0);
        snapshot.input(&mut app, App::view, &mut update, Input::Move(point));
    }
    save(&mut snapshot, &app, "08-sag-tik-secili");
    // The owner's picture again: İmar sembolü's right-click menu, Tür's list open beside its row.
    let (mut snapshot, mut app) = casework_menu();
    if let Some(kind) = crate::files_testing::find_texts(&mut snapshot, &app, "Biçim: Düz")
        .into_iter()
        .filter(|at| at.y > 150.0)
        .min_by(|a, b| a.y.total_cmp(&b.y))
    {
        let point = iced::Point::new(kind.x + 4.0, kind.center_y());
        snapshot.input(&mut app, App::view, &mut update, Input::Move(point));
        snapshot.settle(&mut app, App::view, &mut update);
    }
    save(&mut snapshot, &app, "10-mutfak-tezgahi-sag-tik");
}

/// The row under the pointer lights and no other: in Değiştir's corner panel and in the drawing's right-click menu with a
/// selection. In two columns the second once lit the row above the pointer; every menu is one column now
/// (docs/adr/9391).
#[test]
fn the_row_under_the_pointer_lights() {
    let size = Size::new(1372.0, 820.0);
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    let mut app = home();
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    corner_open(&mut snapshot, &mut app);
    each_lights(
        &mut snapshot,
        &mut app,
        &["Diziyi düzenle", "Hizala", "Birleştir", "Yönü çevir", "Grubu çöz"],
    );
    let mut app = mimari();
    app.tab = "home";
    let _ = app.update(Message::WindowResized(size));
    let _ = app.update(Message::Run("edit.selectAll"));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    snapshot.settle(&mut app, App::view, &mut update);
    let area = app.viewport.bounds;
    let at = iced::Point::new(area.x + area.width * 0.3, area.y + area.height * 0.2);
    snapshot.input(&mut app, App::view, &mut update, Input::RightClick(at));
    each_lights(&mut snapshot, &mut app, &["Taşı", "Seçime sığdır", "Bul ve değiştir", "Koordinat listesi"]);
    // A click runs the row under it, not the one above (Benzerini seç would keep the selection).
    assert!(!app.selection.is_empty());
    let row = crate::files_testing::find_texts(&mut snapshot, &app, "Seçimi kaldır")
        .into_iter()
        .find(|row| row.y > 150.0)
        .expect("Seçimi kaldır in the menu");
    snapshot.input(&mut app, App::view, &mut update, Input::Click(iced::Point::new(row.x + 4.0, row.center_y())));
    assert!(app.selection.is_empty(), "Seçimi kaldır ran");
}

/// With the pointer on each of `labels` in the open menu, the row under it lights and the row above does not.
fn each_lights(snapshot: &mut Snapshot, app: &mut App, labels: &[&str]) {
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    // The pointer away from the menu: nothing lit.
    snapshot.input(app, App::view, &mut update, Input::Move(iced::Point::new(5.0, 700.0)));
    let still = snapshot.render(app.view(), &app.theme());
    let width = still.width;
    let pixel = |image: &kentos_ui::snapshot::Image, x: f32, y: f32| {
        let at = ((y as u32 * width + x as u32) * 4) as usize;
        image.rgba[at..at + 4].to_vec()
    };
    for label in labels {
        // The menu's row, not the ribbon's button of the same name.
        let at = crate::files_testing::find_texts(snapshot, app, label)
            .into_iter()
            .find(|at| at.y > 150.0)
            .unwrap_or_else(|| panic!("{label} in the menu"));
        let y = at.y + at.height / 2.0;
        snapshot.input(app, App::view, &mut update, Input::Move(iced::Point::new(at.x + 4.0, y)));
        let lit = snapshot.render(app.view(), &app.theme());
        // Inside its row, past its name (the label's box spans the row): its ground changes, the row above keeps its
        // own.
        let x = at.x + at.width - 20.0;
        assert_ne!(pixel(&lit, x, y), pixel(&still, x, y), "{label}: its row lights");
        assert_eq!(pixel(&lit, x, y - 28.0), pixel(&still, x, y - 28.0), "{label}: the row above stays");
    }
}

/// A right-click menu is one column without a search row however long: the drawing's menu while a counter is
/// drawn, its tool's commands over the drawing aids. Biçim's list opens beside its row: in the owner's picture of 1
/// December it opened past a second column, the pointer crossing the aids' rows on its way (docs/adr/9391).
#[test]
fn a_right_click_menu_is_one_column_and_a_submenu_opens_beside_its_row() {
    let (mut snapshot, mut app) = casework_menu();
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    // The menu's row: the topmost (the command line's chips say the same words at the bottom).
    let in_menu = |snapshot: &mut Snapshot, app: &App, label: &str| {
        crate::files_testing::find_texts(snapshot, app, label)
            .into_iter()
            .filter(|at| at.y < 800.0)
            .min_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap_or_else(|| panic!("{label} in the menu"))
    };
    assert!(
        crate::files_testing::find_text(&mut snapshot, &app, "Bu listede aramak için yazın").is_none(),
        "no search row"
    );
    let cancel = in_menu(&mut snapshot, &app, "İptal");
    let aids = in_menu(&mut snapshot, &app, "Kenetleme");
    assert!((cancel.x - aids.x).abs() < 1.0 && aids.y > cancel.y, "one column: {cancel:?} {aids:?}");
    let kind = in_menu(&mut snapshot, &app, "Biçim: Düz");
    snapshot.input(&mut app, App::view, &mut update, Input::Move(iced::Point::new(kind.x + 4.0, kind.center_y())));
    snapshot.settle(&mut app, App::view, &mut update);
    let taks = in_menu(&mut snapshot, &app, "Düz");
    // Right of its row, its first row level with Biçim.
    assert!(taks.x > kind.x + kind.width - 40.0 && taks.x < kind.x + kind.width + 80.0, "{kind:?} {taks:?}");
}

/// Mimari's tab at 1372 × 900 with a counter being drawn and the drawing's right-click menu open.
fn casework_menu() -> (Snapshot, App) {
    let size = Size::new(1372.0, 900.0);
    let mut app = mimari();
    app.tab = "arch";
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    snapshot.settle(&mut app, App::view, &mut update);
    let _ = app.update(Message::Run("tool.casework"));
    snapshot.settle(&mut app, App::view, &mut update);
    let area = app.viewport.bounds;
    let at = iced::Point::new(area.x + area.width * 0.35, area.y + area.height * 0.2);
    snapshot.input(&mut app, App::view, &mut update, Input::RightClick(at));
    snapshot.settle(&mut app, App::view, &mut update);
    (snapshot, app)
}
