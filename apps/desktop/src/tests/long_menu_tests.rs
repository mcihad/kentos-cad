//! Long menus (usage review G30-45, docs/adr/9391): the commands last run come first in a list of more than twelve,
//! every row is found by its typed names too, and the kit lays such a list out in columns under its search row.
//! `screens` draws Mimari › Proje's corner panel whole and narrowed by typing, and CBS's Veri ekle ▾, into
//! `.run/gui-evidence/kullanim-9391/`.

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
    // The longest lists at 1372 × 760: Seçim süzgeci's 33 kinds and Ölçülendirme's family, in columns on the screen.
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
}
