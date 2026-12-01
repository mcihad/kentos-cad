//! The ribbon's grid in every module (usage review G30-44 … G30-49, docs/adr/9390): at 1024, 1372 and 1920 px every
//! tab of CBS, Mimari, Harita and Yol fits, no group shows a single button, and the module's own tab comes right after
//! Giriş. `screens` draws every tab of every module at the three widths into
//! `.run/gui-evidence/kullanim-9390/<KENTOS_SHOT_STAGE or sonra>/`.

use iced::Size;
use kentos_commands::{CadWork, Workspace};
use kentos_ui::theme::typography::{self, Typography};
use kentos_ui::widget::ribbon::{self, Group};

use crate::app::{App, Message};
use crate::files_testing::app_with_drawing;

/// The three widths the review measured at.
pub(crate) const WIDTHS: [f32; 3] = [1024.0, 1372.0, 1920.0];

/// The modules: their picture name, workspace and CAD work.
pub(crate) const MODULES: [(&str, Workspace, Option<CadWork>); 4] = [
    ("cbs", Workspace::Gis, None),
    ("mimari", Workspace::Cad, Some(CadWork::Architecture)),
    ("harita", Workspace::Cad, Some(CadWork::Map)),
    ("yol", Workspace::Cad, Some(CadWork::Road)),
];

/// A drawing of the module, in the light theme.
pub(crate) fn module_app(workspace: Workspace, work: Option<CadWork>) -> App {
    let mut app = app_with_drawing();
    let _ = app.settings.choose(&[("appearance.theme", serde_json::Value::from("light"))]);
    app.apply_settings();
    let doc = app.document.as_mut().expect("a drawing");
    let mut settings = doc.settings().clone();
    settings.workspace = Some(workspace);
    settings.cad_work = work;
    doc.model.set_settings(settings);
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

/// Every module's every tab fits 1024 px without scrolling (G30-48), and fits wider windows better or as well.
#[test]
fn every_module_s_tabs_fit_the_three_widths() {
    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    typography::load();
    for (name, workspace, work) in MODULES {
        let app = module_app(workspace, work);
        let tabs: Vec<&'static str> = app.ribbon_tabs().map(|t| t.id).collect();
        for tab in tabs {
            let groups = groups(&app, tab);
            let widths: Vec<[f32; 4]> = groups.iter().map(|(_, g)| g.widths()).collect();
            let keep: Vec<bool> = groups.iter().map(|(_, g)| g.keeps()).collect();
            let mut folded = usize::MAX;
            for width in WIDTHS {
                let (levels, overflow) = ribbon::fit(&widths, &keep, width);
                assert!(!overflow, "{name} {tab}: does not fit {width} px ({levels:?})");
                let now = levels.iter().filter(|l| **l == 3).count();
                assert!(now <= folded, "{name} {tab}: {width} px folds more than a narrower window");
                folded = now;
            }
        }
    }
}

/// Pictures of every module's every tab at 1024, 1372 and 1920 px (G30-44 … G30-49):
///
/// ```text
/// cargo test -p kentos-desktop --lib ribbon_grid_tests::screens -- --ignored --nocapture
/// ```
///
/// `KENTOS_SHOT_MODULE` (`mimari`) and `KENTOS_SHOT_TAB` (`arch`) draw only those.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib ribbon_grid_tests::screens -- --ignored --nocapture"]
fn screens() {
    use kentos_ui::snapshot::Snapshot;

    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    typography::load();
    let stage = std::env::var("KENTOS_SHOT_STAGE").unwrap_or_else(|_| "sonra".to_owned());
    let only_module = std::env::var("KENTOS_SHOT_MODULE").ok();
    let only_tab = std::env::var("KENTOS_SHOT_TAB").ok();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/kullanim-9390")
        .join(stage);
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (name, workspace, work) in MODULES {
        if only_module.as_deref().is_some_and(|m| m != name) {
            continue;
        }
        let mut app = module_app(workspace, work);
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
                let file = out.join(format!("{name}-{at:02}-{tab}-{width}.png"));
                snapshot.render(app.view(), &app.theme()).save(&file).expect("writes the picture");
                println!("{}", file.display());
            }
        }
    }
    typography::set(Typography::DEFAULT);
}

/// Each module's tabs: every group's widths and the levels the ribbon fits at the widths the review measured, printed
/// (`cargo test -p kentos-desktop --lib ribbon_grid_tests::widths -- --ignored --nocapture`).
#[test]
#[ignore = "a table for the docs: cargo test -p kentos-desktop --lib ribbon_grid_tests::widths -- --ignored --nocapture"]
fn widths() {
    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    typography::set(Typography::DEFAULT);
    typography::load();
    for (name, workspace, work) in MODULES {
        let app = module_app(workspace, work);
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
            println!("{name:7} {tab:10} {full:6.0} px  {}", levels.join("  "));
            for ((label, _), w) in groups.iter().zip(&widths) {
                println!("            {label:24} {:5.0} {:5.0} {:5.0}", w[0], w[1], w[3]);
            }
        }
    }
}
