//! The ribbon's grid (usage review G30-44 … G30-49, docs/adr/9390): at 1024, 1372 and 1920 px every
//! tab of KentOS Mimari fits. `screens` draws every tab at the three widths into
//! `.run/gui-evidence/kullanim-9390/<KENTOS_SHOT_STAGE or sonra>/`.

use iced::Size;
use kentos_ui::theme::typography::{self, Typography};
use kentos_ui::widget::ribbon::{self, Group};

use crate::app::{App, Message};
use crate::files_testing::app_with_drawing;

/// The three widths the review measured at.
pub(crate) const WIDTHS: [f32; 3] = [1024.0, 1372.0, 1920.0];

/// The sample drawing, in the light theme.
pub(crate) fn light_app() -> App {
    let mut app = app_with_drawing();
    let _ = app
        .settings
        .choose(&[("appearance.theme", serde_json::Value::from("light"))]);
    app.apply_settings();
    app
}

/// The groups a tab shows, as the ribbon gets them, with their panels' labels.
fn groups(app: &App, tab: &'static str) -> Vec<(&'static str, Group<'static, Message>)> {
    let Some(spec) = app.ribbon_tabs().find(|t| t.id == tab) else {
        return Vec::new();
    };
    spec.panels
        .iter()
        .filter_map(|panel| app.ribbon_group(tab, panel).map(|g| (panel.label, g)))
        .collect()
}

/// Every tab fits 1024 px without scrolling (G30-48), and fits wider windows better or as well.
#[test]
fn every_tab_fits_the_three_widths() {
    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    typography::load();
    let app = light_app();
    let tabs: Vec<&'static str> = app.ribbon_tabs().map(|t| t.id).collect();
    for tab in tabs {
        let groups = groups(&app, tab);
        let widths: Vec<[f32; 4]> = groups.iter().map(|(_, g)| g.widths()).collect();
        let keep: Vec<bool> = groups.iter().map(|(_, g)| g.keeps()).collect();
        let mut folded = usize::MAX;
        for width in WIDTHS {
            let (levels, overflow) = ribbon::fit(&widths, &keep, width);
            assert!(
                !overflow,
                "{tab}: does not fit {width} px ({levels:?})"
            );
            let now = levels.iter().filter(|l| **l == 3).count();
            assert!(
                now <= folded,
                "{tab}: {width} px folds more than a narrower window"
            );
            folded = now;
        }
    }
}

/// Pictures of every tab at 1024, 1372 and 1920 px (G30-44 … G30-49):
///
/// ```text
/// cargo test -p kentos-desktop --lib ribbon_grid_tests::screens -- --ignored --nocapture
/// ```
///
/// `KENTOS_SHOT_TAB` (`arch`) draws only that one.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib ribbon_grid_tests::screens -- --ignored --nocapture"]
fn screens() {
    use kentos_ui::snapshot::Snapshot;

    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    typography::load();
    let stage = std::env::var("KENTOS_SHOT_STAGE").unwrap_or_else(|_| "sonra".to_owned());
    let only_tab = std::env::var("KENTOS_SHOT_TAB").ok();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/kullanim-9390")
        .join(stage);
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let mut app = light_app();
    let tabs: Vec<&'static str> = app.ribbon_tabs().map(|t| t.id).collect();
    for (at, tab) in tabs.iter().enumerate() {
        if only_tab.as_deref().is_some_and(|t| t != *tab) {
            continue;
        }
        app.tab = tab;
        for width in WIDTHS {
            let size = Size::new(width, 200.0);
            let _ = app.update(Message::WindowResized(size));
            let mut snapshot = Snapshot::new(size).expect("a renderer");
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("{at:02}-{tab}-{width}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        }
    }
    typography::set(Typography::DEFAULT);
}

/// The tabs: every group's widths and the levels the ribbon fits at the widths the review measured, printed
/// (`cargo test -p kentos-desktop --lib ribbon_grid_tests::widths -- --ignored --nocapture`).
#[test]
#[ignore = "a table for the docs: cargo test -p kentos-desktop --lib ribbon_grid_tests::widths -- --ignored --nocapture"]
fn widths() {
    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    typography::load();
    let app = light_app();
    let tabs: Vec<&'static str> = app.ribbon_tabs().map(|t| t.id).collect();
    for tab in tabs {
        let groups = groups(&app, tab);
        let widths: Vec<[f32; 4]> = groups.iter().map(|(_, g)| g.widths()).collect();
        let keep: Vec<bool> = groups.iter().map(|(_, g)| g.keeps()).collect();
        let full: f32 = widths.iter().map(|w| w[0]).sum();
        let levels: Vec<String> = [1024.0, 1372.0, 1440.0, 1920.0]
            .iter()
            .map(|w| format!("{:?}", ribbon::fit(&widths, &keep, *w).0))
            .collect();
        println!("{tab:10} {full:6.0} px  {}", levels.join("  "));
        for ((label, _), w) in groups.iter().zip(&widths) {
            println!(
                "            {label:24} {:5.0} {:5.0} {:5.0}",
                w[0], w[1], w[3]
            );
        }
    }
}
