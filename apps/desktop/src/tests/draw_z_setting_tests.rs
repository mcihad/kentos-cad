//! Z ile çiz kept between runs (docs/adr/9407 decision 49, plan/geometri.md GM-41): the tool's Z option turns the
//! `drafting.drawZ` setting over, the settings file keeps it, and a program opened on that file starts with the
//! choice as it was left.
//!
//! Test code only.

use std::time::SystemTime;

use kentos_commands::{CadWork, Workspace};
use serde_json::json;

use crate::app::App;
use crate::settings::Settings;
use crate::tools_scenes::{Objects, open_edited, run, typed};

/// A program on the settings in `dir`, a Harita drawing open and Çizgi running.
fn drawing(dir: &std::path::Path) -> App {
    let mut app = App::boot(None).0;
    app.settings = Settings::open(dir, SystemTime::UNIX_EPOCH);
    app.apply_settings();
    open_edited(&mut app, Objects::new(), |d| {
        let s = &mut d["settings"];
        s["workspace"] = json!(Workspace::Cad.id());
        s["cadWork"] = json!(CadWork::Map.id());
    });
    run(&mut app, "tool.line");
    app
}

fn prompt(app: &App) -> String {
    app.session.prompt().text()
}

#[test]
fn draw_z_is_kept_in_the_settings_and_comes_back_with_the_next_run() {
    let dir = crate::files_testing::scratch("draw-z-setting");
    let mut app = drawing(&dir);
    let off = prompt(&app);
    assert!(off.contains("Z ile çiz (Z)") && !off.contains("açık"), "{off}");
    typed(&mut app, "Z");
    assert!(app.settings.bool("drafting.drawZ"), "the option turned the setting on");
    assert!(Settings::open(&dir, SystemTime::UNIX_EPOCH).bool("drafting.drawZ"), "and the file keeps it");
    // The next run on the same file: the tool starts with the choice on.
    let mut again = drawing(&dir);
    assert!(prompt(&again).contains("Z ile çiz (Z): açık"), "{}", prompt(&again));
    typed(&mut again, "Z");
    assert!(!Settings::open(&dir, SystemTime::UNIX_EPOCH).bool("drafting.drawZ"), "turned off, kept off");
    // Uygulama ayarları' row sets it as well: the tools take it at once.
    let refused = again.settings.choose(&[("drafting.drawZ", json!(true))]);
    assert!(refused.is_empty(), "{refused:?}");
    again.apply_settings();
    run(&mut again, "tool.polyline");
    assert!(prompt(&again).contains("Z ile çiz (Z): açık"), "{}", prompt(&again));
    let _ = std::fs::remove_dir_all(dir);
}
