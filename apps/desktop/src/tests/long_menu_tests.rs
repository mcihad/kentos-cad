//! Long menus (usage review G30-45, docs/adr/9391): the commands last run come first in a list of more than twelve,
//! every row is found by its typed names too, and the kit lays such a list out in one column under its search row.
//! `screens` draws Mimari › Proje's corner panel whole, narrowed by typing and with the pointer in its second column,
//! CBS's Veri ekle ▾ and the drawing's right-click menu, into `.run/gui-evidence/kullanim-9391/`.

use iced::Size;
use kentos_ui::snapshot::{Input, Snapshot};

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, make_cad};

/// The commands run from the ribbon, a menu or a key are kept, the latest first, each once.
#[test]
fn the_commands_last_run_are_kept_latest_first() {
    let mut app = app_with_drawing();
    make_cad(&mut app);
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

/// Mimari's tab with its Proje group's corner panel open (fourteen commands: columns and a search row).
fn proje_open(snapshot: &mut Snapshot, app: &mut App) {
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    snapshot.settle(app, App::view, &mut update);
    crate::tools_screens::open_more(snapshot, app, "Proje");
    snapshot.settle(app, App::view, &mut update);
}

fn mimari() -> App {
    let mut app = crate::ribbon_grid_tests::module_app(
        kentos_commands::Workspace::Cad,
        Some(kentos_commands::CadWork::Architecture),
    );
    app.tab = "arch";
    app
}

/// Typing into Proje's corner panel narrows it to the rows that say the letters, Turkish letters folded; Esc clears
/// what is typed before it closes the panel.
#[test]
fn typing_into_a_long_panel_narrows_it() {
    let size = Size::new(1372.0, 820.0);
    let mut app = mimari();
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    proje_open(&mut snapshot, &mut app);
    let find = |s: &mut Snapshot, app: &App, text: &str| crate::files_testing::find_text(s, app, text).is_some();
    assert!(find(&mut snapshot, &app, "Bu listede aramak için yazın"), "the search row");
    assert!(find(&mut snapshot, &app, "Program ve tipler") && find(&mut snapshot, &app, "Oda modülleri"));
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    snapshot.input(&mut app, App::view, &mut update, Input::Type("MALZ".into()));
    snapshot.settle(&mut app, App::view, &mut update);
    assert!(find(&mut snapshot, &app, "Malzemeler"), "the row that says it");
    assert!(!find(&mut snapshot, &app, "Oda modülleri"), "a row that does not goes");
    snapshot.input(&mut app, App::view, &mut update, Input::Key(iced::keyboard::key::Named::Escape));
    snapshot.settle(&mut app, App::view, &mut update);
    assert!(find(&mut snapshot, &app, "Oda modülleri"), "Esc clears what is typed, the panel stays");
}

/// The pictures: Proje's corner panel whole and narrowed, CBS's Veri ekle ▾.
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
    let mut app = mimari();
    // Malzemeler last run (the materials' window is KentOS Mimari's package's).
    app.note_recent("arch.materials");
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    proje_open(&mut snapshot, &mut app);
    save(&mut snapshot, &app, "01-proje-koseyi");
    snapshot.input(&mut app, App::view, &mut update, Input::Type("tip".into()));
    snapshot.settle(&mut app, App::view, &mut update);
    save(&mut snapshot, &app, "02-proje-aranan");
    let mut gis = crate::ribbon_grid_tests::module_app(kentos_commands::Workspace::Gis, None);
    gis.tab = "map";
    let _ = gis.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    snapshot.settle(&mut gis, App::view, &mut update);
    crate::tools_screens::open_ribbon_menu(&mut snapshot, &mut gis, "Veri ekle");
    snapshot.settle(&mut gis, App::view, &mut update);
    save(&mut snapshot, &gis, "03-veri-ekle");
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
    // The pointer in the second column lights the row under it (Oda modülleri), and the drawing's right-click menu.
    let size = Size::new(1372.0, 820.0);
    let mut app = mimari();
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    proje_open(&mut snapshot, &mut app);
    if let Some(at) = crate::files_testing::find_texts(&mut snapshot, &app, "Oda modülleri")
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
    let (mut snapshot, mut app) = zoning_menu();
    if let Some(kind) = crate::files_testing::find_texts(&mut snapshot, &app, "Tür: Yerleşim")
        .into_iter()
        .filter(|at| at.y > 150.0)
        .min_by(|a, b| a.y.total_cmp(&b.y))
    {
        let point = iced::Point::new(kind.x + 4.0, kind.center_y());
        snapshot.input(&mut app, App::view, &mut update, Input::Move(point));
        snapshot.settle(&mut app, App::view, &mut update);
    }
    save(&mut snapshot, &app, "10-imar-sembolu-sag-tik");
    // Proje's corner panel: Kat's list opens beside its row.
    let size = Size::new(1372.0, 820.0);
    let mut app = mimari();
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    proje_open(&mut snapshot, &mut app);
    if let Some(kat) = crate::files_testing::find_texts(&mut snapshot, &app, "Kat")
        .into_iter()
        .filter(|at| at.y > 150.0)
        .min_by(|a, b| a.y.total_cmp(&b.y))
    {
        let point = iced::Point::new(kat.x + 4.0, kat.center_y());
        snapshot.input(&mut app, App::view, &mut update, Input::Move(point));
        snapshot.settle(&mut app, App::view, &mut update);
    }
    save(&mut snapshot, &app, "11-proje-kat-alt-menu");
}

/// The row under the pointer lights and no other: in Proje's corner panel and in the drawing's right-click menu with a
/// selection. In two columns the second once lit the row above the pointer; every menu is one column now
/// (docs/adr/9391).
#[test]
fn the_row_under_the_pointer_lights() {
    let size = Size::new(1372.0, 820.0);
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    let mut app = mimari();
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    proje_open(&mut snapshot, &mut app);
    each_lights(
        &mut snapshot,
        &mut app,
        &["Tadilat", "Duvar stilleri", "Bina programı", "Malzemeler", "Oda modülleri", "Kırpma çerçevesi"],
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
    each_lights(&mut snapshot, &mut app, &["Taşı", "Öne getir", "Seçime sığdır", "Koordinat listesi"]);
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

/// A right-click menu is one column without a search row however long: the drawing's menu while İmar sembolü runs in
/// Harita, its tool's commands over the drawing aids. Tür's list opens beside its row: in the owner's picture of 1
/// December it opened past a second column, the pointer crossing the aids' rows on its way (docs/adr/9391).
#[test]
fn a_right_click_menu_is_one_column_and_a_submenu_opens_beside_its_row() {
    let (mut snapshot, mut app) = zoning_menu();
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    // The menu's row: the topmost below the ribbon (the command line's chips say the same words at the bottom).
    let in_menu = |snapshot: &mut Snapshot, app: &App, label: &str| {
        crate::files_testing::find_texts(snapshot, app, label)
            .into_iter()
            .filter(|at| at.y > 150.0)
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
    let kind = in_menu(&mut snapshot, &app, "Tür: Yerleşim");
    snapshot.input(&mut app, App::view, &mut update, Input::Move(iced::Point::new(kind.x + 4.0, kind.center_y())));
    snapshot.settle(&mut app, App::view, &mut update);
    let taks = in_menu(&mut snapshot, &app, "TAKS/KAKS");
    // Right of its row, its first row level with Tür.
    assert!(taks.x > kind.x + kind.width - 40.0 && taks.x < kind.x + kind.width + 80.0, "{kind:?} {taks:?}");
}

/// Harita's Plan tab at 1372 × 900 with İmar sembolü running and the drawing's right-click menu open.
fn zoning_menu() -> (Snapshot, App) {
    let size = Size::new(1372.0, 900.0);
    let mut app = crate::ribbon_grid_tests::module_app(
        kentos_commands::Workspace::Cad,
        Some(kentos_commands::CadWork::Map),
    );
    app.tab = "plan";
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    snapshot.settle(&mut app, App::view, &mut update);
    let _ = app.update(Message::Run("tool.zoningSign"));
    snapshot.settle(&mut app, App::view, &mut update);
    let area = app.viewport.bounds;
    let at = iced::Point::new(area.x + area.width * 0.35, area.y + area.height * 0.2);
    snapshot.input(&mut app, App::view, &mut update, Input::RightClick(at));
    snapshot.settle(&mut app, App::view, &mut update);
    (snapshot, app)
}
