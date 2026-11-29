//! Each module's program in its own words (plan/bakim.md BK-35): the start page reads what the program makes and
//! opens from the module's profile; the shell names no module for them.

use iced::Size;
use kentos_launch::Module;

use crate::app::{App, Message};
use crate::files_testing::{find_text, offscreen};

/// `module`'s program with its start page open.
fn started(module: Module, size: Size) -> App {
    let (mut app, _) = App::boot(None);
    app.program = Some(module);
    let _ = app.update(Message::WindowResized(size));
    let _ = app.update(Message::Run("file.start"));
    app
}

#[test]
fn a_module_s_start_page_says_its_own_words() {
    let size = Size::new(1280.0, 800.0);
    let mut all = std::collections::BTreeSet::new();
    for module in Module::ALL {
        let words = crate::module_profile::profile(module).program();
        let app = started(module, size);
        let mut snapshot = offscreen(size);
        for said in [words.makes, words.opens] {
            assert!(
                find_text(&mut snapshot, &app, said).is_some(),
                "{}: “{said}” is on its start page",
                module.id()
            );
        }
        all.insert(words.makes);
    }
    // Each module's own, not the words of every module at once.
    assert_eq!(all.len(), Module::ALL.len());
}

/// The four start pages, for a person to look at:
///
/// ```text
/// cargo test -p kentos-cad start_words_tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/modul-baslangic");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let size = Size::new(1100.0, 650.0);
    for module in Module::ALL {
        let app = started(module, size);
        let mut snapshot = kentos_ui::snapshot::Snapshot::new(size).expect("a renderer");
        let file = out.join(format!("baslangic-{}.png", module.id()));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    }
}
