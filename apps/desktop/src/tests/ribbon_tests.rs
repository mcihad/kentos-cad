//! The ribbon fits the window (DESIGN.md §7.3.1): at 1100 px every tab's
//! panels fit, stepping down levels, and nothing is cut or scrolled; the
//! Görünüm tab carries the interface's own groups (appearance.rs). Also the
//! pictures of the ribbon for the owner.

use iced::Size;
use kentos_ui::theme::typography::{self, Typography};
use kentos_ui::widget::ribbon::{self, Group};

use crate::app::{App, Message};
use crate::catalog::catalog;
use crate::files_testing::app_with_drawing;

/// The groups a tab shows in the drawing's mode, as the ribbon gets them.
fn groups(app: &App, tab: &'static str) -> Vec<Group<'static, Message>> {
    let Some(spec) = app.ribbon_tabs().find(|t| t.id == tab) else {
        return Vec::new();
    };
    spec.panels
        .iter()
        .filter_map(|panel| app.ribbon_group(tab, panel))
        .collect()
}

fn fitted(app: &App, tab: &'static str, width: f32) -> (Vec<u8>, bool) {
    let groups = groups(app, tab);
    let widths: Vec<[f32; 4]> = groups.iter().map(Group::widths).collect();
    let keep: Vec<bool> = groups.iter().map(Group::keeps).collect();
    ribbon::fit(&widths, &keep, width)
}

#[test]
fn every_tab_fits_1100_pixels_without_scrolling() {
    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    // The interface's own typefaces, as the app has them (main.rs): alone, without them, the
    // words are measured in a fallback face some 8 % narrower than in the whole run.
    typography::load();
    // In every project type: each has its own ribbon (modes.rs), and keeps it (docs/adr/0622 §1).
    for mode in ["workspace.cad", "workspace.gis"] {
        let mut app = app_with_drawing();
        let _ = app.update(Message::Run(mode));
        let tabs: Vec<&'static str> = app
            .ribbon_tabs()
            .chain(app.contextual_tabs())
            .map(|t| t.id)
            .collect();
        for tab in tabs {
            let (levels, overflow) = fitted(&app, tab, 1100.0);
            assert!(!overflow, "{mode} {tab}: does not fit 1100 px ({levels:?})");
            // At 1440 every button keeps its name: no panel down to icons (docs/adr/0622 §3); the tab's main tools are
            // large, and at most one less important panel folds into its named button (docs/adr/9300: CBS's Düzenle
            // folds Şablonlar, its last).
            let (levels, _) = fitted(&app, tab, 1440.0);
            let keep: Vec<bool> = groups(&app, tab).iter().map(Group::keeps).collect();
            assert!(
                levels.iter().all(|&l| l != 2),
                "{mode} {tab}: icons only at 1440 px ({levels:?})"
            );
            assert!(
                levels.iter().zip(&keep).all(|(&l, &kept)| !kept || l == 0),
                "{mode} {tab}: main tools small at 1440 px ({levels:?})"
            );
            assert!(
                levels.iter().filter(|&&l| l == 3).count() <= 1,
                "{mode} {tab}: panels folded at 1440 px ({levels:?})"
            );
            // Wide windows show every panel as designed. CBS's Veri, with Alt türler and Değer
            // bileşimleri (docs/adr/0422, 0423), is 3474 px in the interface's typefaces; its
            // Harita, twelve panels with Adres (docs/adr/0229 §13), 3292 px; Veri with the bound layers'
            // three buttons in Dosya alışverişi (docs/adr/0503 §5) 3647 px; with CSV, STAC, Toplu çevir's and
            // Standart's additions (docs/adr/0522, 0528, 0541) 4524 px; with the bound layers' later buttons 4618 px.
            let (wide, _) = fitted(&app, tab, 4700.0);
            let full: f32 = groups(&app, tab).iter().map(|g| g.widths()[0]).sum();
            assert!(
                wide.iter().all(|&l| l == 0),
                "{mode} {tab}: {wide:?} ({full} px)"
            );
        }
    }
}

/// No ribbon button is an icon alone (DESIGN.md §7.3.1, the owner's rule of 7 November 2026: “Sadece ikon olmasın
/// ribon üzerinde, muhakkak başlık da gözüksün”): every panel of every tab, in every project type, is as wide at the
/// icon-only level as with its labels, so the fit skips that level and folds a panel that does not fit into its named
/// button instead.
#[test]
fn no_ribbon_button_is_an_icon_alone() {
    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    typography::load();
    for mode in ["workspace.cad", "workspace.gis"] {
        let mut app = app_with_drawing();
        let _ = app.update(Message::Run(mode));
        let tabs: Vec<&'static str> = app.ribbon_tabs().chain(app.contextual_tabs()).map(|t| t.id).collect();
        for tab in tabs {
            for group in groups(&app, tab) {
                let w = group.widths();
                assert!((w[2] - w[1]).abs() < 0.01, "{mode} {tab}: a panel steps down to icons ({w:?})");
            }
        }
    }
}

#[test]
fn panels_step_down_from_the_right_and_giris_keeps_its_drawing_tools() {
    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    let mut app = app_with_drawing();
    // CAD's Giriş (docs/adr/0622 §3): Çizim and Değiştir kept.
    crate::files_testing::make_cad(&mut app);
    let groups = groups(&app, "home");
    assert!(groups.len() > 2);
    let widths: Vec<[f32; 4]> = groups.iter().map(Group::widths).collect();
    let keep: Vec<bool> = groups.iter().map(Group::keeps).collect();
    assert!(keep.iter().any(|&k| k), "Giriş keeps Çizim and Değiştir");
    let total: f32 = widths.iter().map(|w| w[0]).sum();
    // A little narrower than the full layout: only the rightmost panel steps down.
    let (levels, _) = ribbon::fit(&widths, &keep, total - 10.0);
    let last = levels.len() - 1;
    assert!(levels[last] > 0, "{levels:?}");
    assert!(levels[..last].iter().all(|&l| l == 0), "{levels:?}");
    // Narrow: the kept panels are the last to lose their large buttons (the owner's rule of 24 November 2026: the most
    // important tools are large): every other panel is folded into its named button first (no icon-only step,
    // DESIGN.md §7.3.1).
    let (levels, _) = ribbon::fit(&widths, &keep, 1100.0);
    for (i, &kept) in keep.iter().enumerate() {
        if kept && levels[i] > 0 {
            // A panel whose fold saves nothing stays as it is: `fit` takes no step that saves less than half a pixel.
            let folded = |j: usize| levels[j] == 3 || widths[j][3] > widths[j][usize::from(levels[j])] - 0.5;
            assert!(
                (0..levels.len()).all(|j| keep[j] || folded(j)),
                "a kept panel shrank before the others folded: {levels:?}"
            );
        }
    }
    // At 1440 px, as at 1100, Çizim's main tools are large (the fit made them small at 1440 px and large at 1100 px).
    for width in [1100.0, 1440.0] {
        let (levels, _) = ribbon::fit(&widths, &keep, width);
        assert_eq!(levels[0], 0, "Çizim at {width} px: {levels:?}");
    }
}

/// CBS's Düzenle draws a layer's four kinds of object with four large tools, Nokta, Çizgi, Çoklu çizgi and Kapalı alan
/// (the owner's word of 24 November 2026), large at 1440 px: Oluştur is one of the tab's kept panels. The changes are
/// Değiştir's tab since the usage review (G30-48), so at 1100 px the session's Düzenlemeyi başlat and the four stay
/// large too (docs/adr/9301): nothing is drawn on a closed layer.
#[test]
fn cbs_draws_a_layers_four_kinds_with_large_tools() {
    use crate::catalog::{Item, Size};
    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    typography::load();
    let mut app = app_with_drawing();
    let _ = app.update(Message::Run("workspace.gis"));
    let tab = app.ribbon_tabs().find(|t| t.id == "edit").expect("Düzenle");
    let shown: Vec<_> = tab.panels.iter().filter(|p| app.ribbon_group("edit", p).is_some()).collect();
    let at = shown.iter().position(|p| p.label == "Oluştur").expect("Oluştur");
    // Each kind its family's large button (usage review G30-44): Nokta ▾, Çizgi ▾ and Kapalı alan ▾ hold their kind's
    // other ways to draw.
    let large: Vec<&str> = shown[at]
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Command { id, size: Size::Large } => Some(*id),
            Item::Split { entries, size: Size::Large, .. } => Some(entries[0].id),
            _ => None,
        })
        .collect();
    assert_eq!(large, ["tool.point", "tool.line", "tool.polyline", "tool.polygon"]);
    // Both kept panels stay large at 1440 and 1100 px; Katmanlar folds first.
    let session = shown.iter().position(|p| p.label == "Düzenleme").expect("Düzenleme");
    for width in [1440.0, 1100.0] {
        let (levels, overflow) = fitted(&app, "edit", width);
        assert!(!overflow, "{width}: {levels:?}");
        assert_eq!((levels[session], levels[at]), (0, 0), "Düzenleme and Oluştur at {width} px: {levels:?}");
    }
}

#[test]
fn the_view_tab_leaves_the_look_to_the_settings_and_drops_the_webs_engine() {
    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    let app = app_with_drawing();
    let tab = catalog().tabs().find(|t| t.id == "view").expect("Görünüm");
    // Its own panels only: the theme's tiles, the typefaces and the ground are Uygulama ayarları'
    // (docs/adr/0622 §3); the theme is the settings' and the window corner's, no list of two (G30-46).
    let shown = tab
        .panels
        .iter()
        .filter_map(|p| app.ribbon_group("view", p))
        .count();
    assert_eq!(groups(&app, "view").len(), shown);
    let menus: Vec<&str> = tab
        .panels
        .iter()
        .flat_map(|p| p.items.iter())
        .filter_map(|i| match i {
            crate::catalog::Item::Menu { label, .. } => Some(*label),
            _ => None,
        })
        .collect();
    assert!(!menus.contains(&"Tema"), "{menus:?}");
    assert!(!menus.contains(&"Çizim motoru"), "the web's engine: {menus:?}");
    assert!(!menus.contains(&"Proje türü"), "a project keeps its type: {menus:?}");
}

/// The interface in the web's other typefaces for the owner (TODOS.md
/// UX-13): the Giriş tab in each at both sizes, the Görünüm tab's tiles
/// and a light window once; `.run/shots/yazi-tipi-*`.
/// `cargo test -p kentos-desktop ribbon_tests::typeface_screens -- --ignored --nocapture`
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn typeface_screens() {
    use kentos_ui::snapshot::Snapshot;

    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let mut cases = Vec::new();
    for face in ["source", "noto", "roboto", "system"] {
        for size in [(1440.0, 900.0), (1100.0, 650.0)] {
            cases.push((face, "home", size, "dark"));
        }
    }
    cases.push(("source", "view", (1440.0, 900.0), "dark"));
    cases.push(("noto", "home", (1100.0, 650.0), "light"));
    for (face, tab, (width, height), mode) in cases {
        let mut app = app_with_drawing();
        let _ = app.settings.choose(&[
            ("appearance.uiFont", serde_json::json!(face)),
            ("appearance.theme", serde_json::json!(mode)),
        ]);
        app.apply_settings();
        app.tab = tab;
        let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let suffix = if mode == "light" { "-acik" } else { "" };
        let file = out.join(format!("yazi-tipi-{face}-{tab}-{width}{suffix}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    }
    typography::set(Typography::DEFAULT);
}

/// Pictures of the ribbon for the owner, in `.run/shots`:
///
/// ```text
/// cargo test -p kentos-desktop ribbon_tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use kentos_ui::snapshot::Snapshot;

    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let sized = |app: &mut App, name: &str, width: f32, height: f32| {
        let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        snapshot.settle(app, App::view, &mut update);
        let file = out.join(format!("{name}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    };
    let picture = |app: &mut App, name: &str, width: f32| sized(app, name, width, 900.0);
    // Every tab of each project type's ribbon (docs/adr/0165 §6).
    for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
        for (kind, command) in [("cad", "workspace.cad"), ("cbs", "workspace.gis")] {
            let mut app = app_with_drawing();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
            app.apply_settings();
            let _ = app.update(Message::Run(command));
            let tabs: Vec<&'static str> = app.ribbon_tabs().map(|t| t.id).collect();
            for tab in tabs {
                app.tab = tab;
                for width in [1440.0, 1100.0] {
                    picture(
                        &mut app,
                        &format!("serit-{kind}-{tab}-{width}{suffix}"),
                        width,
                    );
                }
            }
        }
    }
    // The other themes and a larger text, on the Görünüm tab.
    for (key, value, name) in [
        ("appearance.theme", serde_json::json!("night"), "gece"),
        (
            "appearance.theme",
            serde_json::json!("highContrast"),
            "karsitlik",
        ),
    ] {
        let mut app = app_with_drawing();
        let _ = app.settings.choose(&[(key, value)]);
        app.apply_settings();
        app.tab = "view";
        picture(&mut app, &format!("serit-view-1440-{name}"), 1440.0);
    }
    let mut app = app_with_drawing();
    let _ = app.settings.choose(&[
        ("appearance.textSize", serde_json::json!(15)),
        ("appearance.accent", serde_json::json!("orange")),
        ("appearance.uiFont", serde_json::json!("jakarta")),
    ]);
    app.apply_settings();
    app.tab = "home";
    picture(&mut app, "serit-home-1440-buyuk-yazi", 1440.0);
    app.tab = "view";
    picture(&mut app, "serit-view-1440-buyuk-yazi", 1440.0);
    typography::set(Typography::DEFAULT);
    // Every other window at a low window size: nothing cut off (the owner's rule).
    for (id, name) in [
        ("file.start", "baslangic"),
        ("help.shortcuts", "kisayollar"),
        ("help.about", "hakkinda"),
        ("cloud.signIn", "bulut-giris"),
        ("cloud.open", "bulut-projeleri"),
    ] {
        let mut app = app_with_drawing();
        let _ = app.update(Message::Run(id));
        sized(&mut app, &format!("pencere-{name}-1100x650"), 1100.0, 650.0);
    }
    let mut app = app_with_drawing();
    let _ = app.update(Message::AppMenu(crate::app_menu::Event::Toggle));
    sized(&mut app, "pencere-uygulama-menusu-1100x650", 1100.0, 650.0);
    // The long windows keep their buttons in view: the body scrolls (a low window too).
    for (id, name) in [
        ("tools.options", "ayarlar"),
        ("file.settings", "proje-ayarlari"),
        ("file.new", "yeni-proje"),
    ] {
        for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
            let mut app = app_with_drawing();
            let _ = app.update(Message::Run(id));
            sized(
                &mut app,
                &format!("pencere-{name}-{width}x{height}"),
                width,
                height,
            );
        }
    }
}

/// The ribbon at 1100 px with every button's name (DESIGN.md §7.3.1, 7 November 2026), in
/// `.run/gui-evidence/serit-basliklar/`:
///
/// ```text
/// cargo test -p kentos-desktop ribbon_tests::label_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn label_screens() {
    use kentos_ui::snapshot::Snapshot;

    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    typography::load();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/serit-basliklar");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (mode, tabs) in [("workspace.cad", &["home", "survey", "terrain", "annotate"][..]), ("workspace.gis", &["analysis", "data"][..])] {
        let mut app = app_with_drawing();
        let _ = app.settings.choose(&[("appearance.theme", serde_json::Value::from("dark"))]);
        app.apply_settings();
        let _ = app.update(Message::Run(mode));
        for tab in tabs {
            if app.ribbon_tabs().all(|t| t.id != *tab) {
                continue;
            }
            app.tab = tab;
            for width in [1100.0, 1280.0, 1440.0] {
                let mut snapshot = Snapshot::new(Size::new(width, 260.0)).expect("a renderer");
                let mut update = |app: &mut App, message| {
                    let _ = app.update(message);
                };
                snapshot.settle(&mut app, App::view, &mut update);
                let file = out.join(format!("{}-{tab}-{width}.png", if mode == "workspace.cad" { "cad" } else { "cbs" }));
                snapshot.render(app.view(), &app.theme()).save(&file).expect("writes the picture");
                println!("{}", file.display());
            }
        }
    }
}

/// The tip over a ribbon button, and the button's menu without it
/// (DESIGN.md §7.8: a tip opens after 450 ms and closes on a click), in
/// `.run/shots/serit-ipucu-*`:
///
/// ```text
/// cargo test -p kentos-desktop ribbon_tests::tip_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn tip_screens() {
    use iced::Point;
    use kentos_ui::snapshot::{Input, Snapshot};

    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let mut app = app_with_drawing();
    crate::files_testing::make_cad(&mut app);
    app.tab = "modify";
    let mut snapshot = Snapshot::new(Size::new(1440.0, 900.0)).expect("a renderer");
    let mut update = |app: &mut App, message| {
        let _ = app.update(message);
    };
    let save = |snapshot: &mut Snapshot, app: &App, name: &str| {
        let file = out.join(format!("serit-ipucu-{name}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    };
    snapshot.settle(&mut app, App::view, &mut update);
    // Dizi, the split button of the Dönüştür panel.
    snapshot.input(
        &mut app,
        App::view,
        &mut update,
        Input::Move(Point::new(361.0, 62.0)),
    );
    save(&mut snapshot, &app, "1-hemen");
    std::thread::sleep(std::time::Duration::from_millis(500));
    snapshot.settle(&mut app, App::view, &mut update);
    save(&mut snapshot, &app, "2-bekleyince");
    snapshot.input(
        &mut app,
        App::view,
        &mut update,
        Input::Click(Point::new(361.0, 100.0)),
    );
    std::thread::sleep(std::time::Duration::from_millis(500));
    snapshot.settle(&mut app, App::view, &mut update);
    save(&mut snapshot, &app, "3-menu");
}

/// A drop-down's rows do not say its name again (docs/adr/8039 §0): under Tadilat ▾ “Mevcut durum”, not “Tadilat:
/// Mevcut durum”; the same under Kat görünümü ▾. The words that are left are never empty, and a title that only
/// starts with the name's letters keeps them.
#[test]
fn a_menu_s_rows_do_not_repeat_its_name() {
    use crate::view::row_title;
    assert_eq!(
        row_title("Tadilat: Mevcut durum", Some("Tadilat")),
        "Mevcut durum"
    );
    assert_eq!(
        row_title("Kat görünümü: Bütün katlar", Some("Kat görünümü")),
        "Bütün katlar"
    );
    assert_eq!(
        row_title("Tadilat: Mevcut durum", None),
        "Tadilat: Mevcut durum"
    );
    assert_eq!(row_title("Tadilatlar", Some("Tadilat")), "Tadilatlar");
    assert_eq!(row_title("Tadilat: ", Some("Tadilat")), "Tadilat: ");
    // Every menu of the ribbon: no row repeats its menu's name.
    let mut seen = 0;
    for tab in catalog().every_tab() {
        for item in tab.panels.iter().flat_map(|p| p.items.iter()) {
            let crate::catalog::Item::Menu { label, ids, .. } = item else {
                continue;
            };
            for id in ids {
                let Some(command) = catalog().get(id) else {
                    continue;
                };
                let row = row_title(command.title, Some(label));
                assert!(!row.starts_with(&format!("{label}: ")), "{label} ▾: {row}");
                if row != command.title {
                    seen += 1;
                }
            }
        }
    }
    // Tadilat's four and Kat görünümü's three.
    assert!(seen >= 7, "{seen}");
}

/// Each module's ribbon for the owner (the owner's rule of 24 November 2026: the main tools large, no room between
/// buttons): CBS, Mimari, Harita and Yol, three of their tabs each at 1100, 1440 and 1600 px, light, into
/// `.run/gui-evidence/kullanim-9300/<KENTOS_SHOT_STAGE or sonra>/`:
///
/// ```text
/// cargo test -p kentos-desktop --lib ribbon_tests::module_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn module_screens() {
    use kentos_commands::{CadWork, Workspace};
    use kentos_ui::snapshot::Snapshot;

    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    typography::load();
    let stage = std::env::var("KENTOS_SHOT_STAGE").unwrap_or_else(|_| "sonra".to_owned());
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/kullanim-9300")
        .join(stage);
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let modules: [(&str, Workspace, Option<CadWork>, &[&str]); 4] = [
        ("cbs", Workspace::Gis, None, &["map", "edit", "data"]),
        ("mimari", Workspace::Cad, Some(CadWork::Architecture), &["home", "modify", "arch"]),
        ("harita", Workspace::Cad, Some(CadWork::Map), &["home", "plan", "survey"]),
        ("yol", Workspace::Cad, Some(CadWork::Road), &["home", "terrain", "alignment"]),
    ];
    for (name, workspace, work, tabs) in modules {
        let mut app = app_with_drawing();
        let _ = app.settings.choose(&[("appearance.theme", serde_json::Value::from("light"))]);
        app.apply_settings();
        {
            let doc = app.document.as_mut().expect("a drawing");
            let mut settings = doc.settings().clone();
            settings.workspace = Some(workspace);
            settings.cad_work = work;
            doc.model.set_settings(settings);
        }
        for tab in tabs {
            if app.ribbon_tabs().all(|t| t.id != *tab) {
                println!("{name}: no {tab} tab");
                continue;
            }
            app.tab = tab;
            for width in [1100.0, 1440.0, 1600.0] {
                let size = Size::new(width, 240.0);
                let _ = app.update(Message::WindowResized(size));
                let mut snapshot = Snapshot::new(size).expect("a renderer");
                let mut update = |app: &mut App, message| {
                    let _ = app.update(message);
                };
                snapshot.settle(&mut app, App::view, &mut update);
                let file = out.join(format!("{name}-{tab}-{width}.png"));
                snapshot.render(app.view(), &app.theme()).save(&file).expect("writes the picture");
                println!("{}", file.display());
            }
        }
    }
}
