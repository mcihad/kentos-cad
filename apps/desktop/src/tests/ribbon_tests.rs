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
    {
        let app = app_with_drawing();
        let tabs: Vec<&'static str> = app
            .ribbon_tabs()
            .chain(app.contextual_tabs())
            .map(|t| t.id)
            .collect();
        for tab in tabs {
            let (levels, overflow) = fitted(&app, tab, 1100.0);
            assert!(!overflow, "{tab}: does not fit 1100 px ({levels:?})");
            // At 1440 every button keeps its name: no panel down to icons (docs/adr/0622 §3); the tab's main tools are
            // large, and at most one less important panel folds into its named button. Giriş holds eight panels
            // (docs/adr/9504): its drawing, changing and layer tools stay, the others wait in their named buttons;
            // Görünüm's seven leave Paletler and Arayüz.
            let (levels, _) = fitted(&app, tab, 1440.0);
            let keep: Vec<bool> = groups(&app, tab).iter().map(Group::keeps).collect();
            assert!(
                levels.iter().all(|&l| l != 2),
                "{tab}: icons only at 1440 px ({levels:?})"
            );
            assert!(
                levels.iter().zip(&keep).all(|(&l, &kept)| !kept || l == 0),
                "{tab}: main tools small at 1440 px ({levels:?})"
            );
            let folded = levels.iter().filter(|&&l| l == 3).count();
            assert!(
                folded
                    <= match tab {
                        "home" => 5,
                        "view" => 2,
                        _ => 1,
                    },
                "{tab}: panels folded at 1440 px ({levels:?})"
            );
            // Wide windows show every panel as designed.
            let (wide, _) = fitted(&app, tab, 4700.0);
            let full: f32 = groups(&app, tab).iter().map(|g| g.widths()[0]).sum();
            assert!(
                wide.iter().all(|&l| l == 0),
                "{tab}: {wide:?} ({full} px)"
            );
        }
    }
}

/// No ribbon button is an icon alone (DESIGN.md §7.3.1, the owner's rule of 7 November 2026: “Sadece ikon olmasın
/// ribon üzerinde, muhakkak başlık da gözüksün”): every panel of every tab is as wide at the
/// icon-only level as with its labels, so the fit skips that level and folds a panel that does not fit into its named
/// button instead.
#[test]
fn no_ribbon_button_is_an_icon_alone() {
    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    typography::load();
    {
        let app = app_with_drawing();
        let tabs: Vec<&'static str> = app.ribbon_tabs().chain(app.contextual_tabs()).map(|t| t.id).collect();
        for tab in tabs {
            for group in groups(&app, tab) {
                let w = group.widths();
                assert!((w[2] - w[1]).abs() < 0.01, "{tab}: a panel steps down to icons ({w:?})");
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
    // A little narrower than the full layout: one panel steps down, the rightmost that has a step.
    let (levels, _) = ribbon::fit(&widths, &keep, total - 10.0);
    let stepped: Vec<usize> = (0..levels.len()).filter(|&i| levels[i] > 0).collect();
    assert!(stepped.len() == 1 && !keep[stepped[0]], "{levels:?}");
    // Narrow: the kept panels are the last to lose their large buttons (the owner's rule of 24 November 2026: the most
    // important tools are large): every other panel is folded into its named button first (no icon-only step,
    // DESIGN.md §7.3.1).
    let (levels, _) = ribbon::fit(&widths, &keep, 1100.0);
    for (i, &kept) in keep.iter().enumerate() {
        if kept && levels[i] > 0 {
            // A panel whose fold saves nothing stays as it is: `fit` takes no step that saves less than half a pixel.
            // One opened again took only what was left: folding it would not have let the kept one back.
            let used: f32 = levels.iter().zip(&widths).map(|(&l, w)| w[usize::from(l)]).sum();
            let back = widths[i][..usize::from(levels[i])].iter().copied().fold(f32::MAX, f32::min);
            let folded = |j: usize| {
                let now = widths[j][usize::from(levels[j])];
                levels[j] == 3
                    || widths[j][3] > now - 0.5
                    || used - now + widths[j][3] - widths[i][usize::from(levels[i])] + back > 1100.0
            };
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

/// The interface in the web's other typefaces for the owner: the Giriş tab in each at both sizes, the Görünüm tab's tiles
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
    // Every tab.
    for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
        {
            let mut app = app_with_drawing();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
            app.apply_settings();
            let tabs: Vec<&'static str> = app.ribbon_tabs().map(|t| t.id).collect();
            for tab in tabs {
                app.tab = tab;
                for width in [1440.0, 1100.0] {
                    picture(
                        &mut app,
                        &format!("serit-{tab}-{width}{suffix}"),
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
    app.tab = "extras";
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
    for tab in catalog().tabs() {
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

/// The whole ribbon for the owner (the owner's rule of 24 November 2026: the main tools large, no room between
/// buttons): every tab at 1100, 1440 and 1600 px, light, into `.run/gui-evidence/kullanim-9300/<KENTOS_SHOT_STAGE or
/// sonra>/`:
///
/// ```text
/// cargo test -p kentos-desktop --lib ribbon_tests::tab_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn tab_screens() {
    use kentos_ui::snapshot::Snapshot;

    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    typography::load();
    let stage = std::env::var("KENTOS_SHOT_STAGE").unwrap_or_else(|_| "sonra".to_owned());
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/kullanim-9300")
        .join(stage);
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    {
        let mut app = app_with_drawing();
        let _ = app.settings.choose(&[("appearance.theme", serde_json::Value::from("light"))]);
        app.apply_settings();
        let tabs: Vec<&'static str> = app.ribbon_tabs().map(|t| t.id).collect();
        for tab in tabs {
            app.tab = tab;
            for width in [1100.0, 1440.0, 1600.0] {
                let size = Size::new(width, 240.0);
                let _ = app.update(Message::WindowResized(size));
                let mut snapshot = Snapshot::new(size).expect("a renderer");
                let mut update = |app: &mut App, message| {
                    let _ = app.update(message);
                };
                snapshot.settle(&mut app, App::view, &mut update);
                let file = out.join(format!("{tab}-{width}.png"));
                snapshot.render(app.view(), &app.theme()).save(&file).expect("writes the picture");
                println!("{}", file.display());
            }
        }
    }
}
