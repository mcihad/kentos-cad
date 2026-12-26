//! The ribbon's kinds of button (usage review G30-46, docs/adr/9392): a split shows a thin line between its face and
//! its arrow and keeps its family's name whatever is chosen, the chosen way quiet under a large one's name; a menu-only
//! button has its arrow beside its name and no line; every list marks its choice with ✓. `screens` draws them into
//! `.run/gui-evidence/kullanim-9392/`.

use iced::Size;
use kentos_ui::snapshot::Snapshot;

use crate::app::{App, Message};

/// A group's seldom tools are announced by a word in its caption row, “Diğer ▾” (docs/adr/9395): on Giriş at 1372 px
/// each of Çizim and Değiştir says it (the others are folded), and no other text does.
#[test]
fn a_groups_corner_says_diger() {
    let size = Size::new(1372.0, 420.0);
    let mut app = crate::ribbon_grid_tests::module_app(
        kentos_commands::Workspace::Cad,
        Some(kentos_commands::CadWork::Architecture),
    );
    app.tab = "home";
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    snapshot.settle(&mut app, App::view, &mut update);
    let corners = crate::files_testing::find_texts(&mut snapshot, &app, "Diğer");
    assert_eq!(corners.len(), 2, "{corners:?}");
    // In the caption row, at each group's right end: below the buttons.
    assert!(corners.iter().all(|at| at.y > 100.0), "{corners:?}");
}

/// The pictures: Giriş with Daire's 3 nokta and Dikdörtgen's Düzgün çokgen chosen, Daire's list, Belge ve teslim's
/// splits beside Denetimler ▾, Görünüm's menus beside its switches, and Saydamlık turned off (its dot a ring).
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib button_kind_tests::screens -- --ignored --nocapture"]
fn screens() {
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/kullanim-9392");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let size = Size::new(1372.0, 420.0);
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    let save = |snapshot: &mut Snapshot, app: &App, name: &str| {
        let file = out.join(format!("{name}.png"));
        snapshot.render(app.view(), &app.theme()).save(&file).expect("writes the picture");
        println!("{}", file.display());
    };
    let mimari = || {
        crate::ribbon_grid_tests::module_app(
            kentos_commands::Workspace::Cad,
            Some(kentos_commands::CadWork::Architecture),
        )
    };
    let mut app = mimari();
    app.tab = "home";
    let _ = app.update(Message::WindowResized(size));
    let _ = app.split_chosen("circle", "tool.circle", Some("3N"), "3 nokta");
    app.session.exit();
    let _ = app.split_chosen("rectangle", "tool.regularPolygon", None, "Düzgün çokgen");
    app.session.exit();
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    snapshot.settle(&mut app, App::view, &mut update);
    save(&mut snapshot, &app, "01-giris-secilen-yollar");
    crate::tools_screens::open_split(&mut snapshot, &mut app, "circle");
    snapshot.settle(&mut app, App::view, &mut update);
    save(&mut snapshot, &app, "02-daire-listesi");
    for (tab, name) in [("archDocs", "03-belge-ve-teslim"), ("view", "04-gorunum")] {
        let mut app = mimari();
        app.tab = tab;
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        save(&mut snapshot, &app, name);
    }
    // A switch off (G30-49): Saydamlık's dot an empty ring beside Dolgular's and Alan sınırları's filled ones.
    let mut app = mimari();
    app.tab = "view";
    let _ = app.update(Message::WindowResized(size));
    let _ = app.update(Message::Run("view.transparency"));
    assert!(!app.settings.bool("graphics.transparency"), "Saydamlık turned off");
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    snapshot.settle(&mut app, App::view, &mut update);
    save(&mut snapshot, &app, "05-saydamlik-kapali");
}
