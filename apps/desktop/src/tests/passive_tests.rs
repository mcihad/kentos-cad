//! Passive buttons (usage review G30-47, docs/adr/9393): in an empty project no tab shows more than half of its buttons
//! off, every button that is off says why and how to turn it on, and a group whose every button is off stands narrow.

use kentos_commands::{CadWork, Workspace};

use crate::app::{App, Message};
use crate::catalog::Item;

/// A module's empty project (no object drawn, nothing selected, the clipboard empty).
pub(crate) fn empty(workspace: Workspace, work: Option<CadWork>) -> App {
    let (mut app, _) = App::boot(None);
    let _ = app.update(Message::Opened(Some(Ok(Box::new(crate::files_testing::empty_drawing())))));
    let doc = app.document.as_mut().expect("a drawing");
    let mut settings = doc.settings().clone();
    settings.workspace = Some(workspace);
    settings.cad_work = work;
    doc.model.set_settings(settings);
    app
}

/// A button's commands: its own, a family's, a drop-down's.
fn ids(item: &Item) -> Vec<&'static str> {
    match item {
        Item::Command { id, .. } => vec![*id],
        Item::Split { entries, .. } => entries.iter().map(|e| e.id).collect(),
        Item::Menu { ids, .. } => ids.clone(),
        Item::Builtin(_) => Vec::new(),
    }
}

/// Each tab's buttons and those off: (tab, off, all, the commands off that say no why).
fn passive(app: &App) -> Vec<(&'static str, usize, usize, Vec<&'static str>)> {
    app.ribbon_tabs()
        .map(|tab| {
            let (mut off, mut all, mut silent) = (0, 0, Vec::new());
            for panel in &tab.panels {
                for item in &panel.items {
                    let ids = ids(item);
                    if ids.is_empty() {
                        continue;
                    }
                    all += 1;
                    if ids.iter().all(|id| !app.available(id)) {
                        off += 1;
                        silent.extend(ids.iter().copied().filter(|id| app.why_disabled(id).is_none()));
                    }
                }
            }
            (tab.label, off, all, silent)
        })
        .collect()
}

/// The table for the docs: each module's tabs and their buttons off in an empty project.
#[test]
#[ignore = "a table: cargo test -p kentos-desktop --lib passive_tests::report -- --ignored --nocapture"]
fn report() {
    for (name, workspace, work) in crate::ribbon_grid_tests::MODULES {
        let app = empty(workspace, work);
        for (tab, off, all, silent) in passive(&app) {
            println!("{name:7} {tab:16} {off:2}/{all:2}  {silent:?}");
        }
    }
}

/// In an empty project of every module no tab shows more than half of its buttons off (G30-47's acceptance).
#[test]
fn no_tab_of_an_empty_project_has_more_than_half_its_buttons_off() {
    for (name, workspace, work) in crate::ribbon_grid_tests::MODULES {
        let app = empty(workspace, work);
        for (tab, off, all, _) in passive(&app) {
            assert!(off * 2 <= all, "{name} › {tab}: {off} of {all} buttons off");
        }
    }
}

/// Every button off in an empty project says why and how it comes on (its tip).
#[test]
fn every_button_off_in_an_empty_project_says_why() {
    for (name, workspace, work) in crate::ribbon_grid_tests::MODULES {
        let app = empty(workspace, work);
        for (tab, _, _, silent) in passive(&app) {
            assert!(silent.is_empty(), "{name} › {tab}: {silent:?} say no why");
        }
    }
    let app = empty(Workspace::Cad, Some(CadWork::Architecture));
    assert_eq!(
        app.why_disabled("edit.paste").as_deref(),
        Some("Pano boş: önce Kes ya da Panoya kopyala ile nesne alın.")
    );
    assert!(app.why_disabled("edit.copy").is_some_and(|w| w.contains("önce çizimde nesneleri seçin")));
}

/// The picture: Değiştir › Pano in an empty project, in its place with its buttons dimmed (their tips say why: the
/// tests above).
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib passive_tests::screens -- --ignored --nocapture"]
fn screens() {
    use kentos_ui::snapshot::Snapshot;
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/kullanim-9393");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let size = iced::Size::new(1372.0, 300.0);
    let mut app = empty(Workspace::Cad, Some(CadWork::Architecture));
    app.tab = "modify";
    let _ = app.update(Message::WindowResized(size));
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    let mut update = |app: &mut App, message: Message| {
        let _ = app.update(message);
    };
    snapshot.settle(&mut app, App::view, &mut update);
    let file = out.join("01-pano-pasif.png");
    snapshot.render(app.view(), &app.theme()).save(&file).expect("writes the picture");
    println!("{}", file.display());
}
