//! Pattern categories and the personal library (usage review G30-35, docs/adr/9389): a pattern designed in a category
//! goes under Proje › its category in Desen's menu; put in the personal library it is in the user's file, from which
//! another project copies it; taken out, it is gone from the file. `screens` draws the personal library and the menu into
//! `.run/gui-evidence/kullanim-9389/`.

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, make_cad};
use crate::hatch_pattern_editor::Edit;
use crate::hatch_patterns_personal::Personal;
use crate::hatch_patterns_window::{Event as PatternsEvent, Lower};

fn send(app: &mut App, e: PatternsEvent) {
    let _ = app.update(crate::hatch_patterns_window::msg(e));
}

/// A drawing whose personal library is `file`, the patterns window open.
fn opened(file: &std::path::Path) -> App {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    app.cad.personal_patterns = Some(file.to_path_buf());
    let _ = app.update(Message::Run("hatchPatterns.manage"));
    app
}

/// SAZLIK in Arazi/Sulak alan and DUZ with no category, designed and saved.
fn designed(app: &mut App) {
    for (name, category, angle) in [("SAZLIK", "Arazi / Sulak alan", "0"), ("DUZ", "", "45")] {
        send(app, PatternsEvent::NewPattern);
        for e in [
            Edit::Name(name.into()),
            Edit::Category(category.into()),
            Edit::Angle(0, angle.into()),
        ] {
            send(app, PatternsEvent::Editor(e));
        }
        send(app, PatternsEvent::SaveEditor);
    }
}

fn file(name: &str) -> std::path::PathBuf {
    crate::files_testing::scratch(name).join("desenler").join("kisisel.kdesen")
}

#[test]
fn a_category_groups_desen_and_the_personal_library_carries_a_pattern_to_another_project() {
    let path = file("kisisel-desenler");
    let _ = std::fs::remove_file(&path);
    let mut app = opened(&path);
    designed(&mut app);
    let defs = app.document.as_ref().expect("a drawing").settings().hatch_patterns.clone();
    assert_eq!(defs[0].category.as_deref(), Some("Arazi/Sulak alan"), "its parts trimmed");
    assert_eq!(defs[1].category, None);
    // Desen's menu: Proje first, then Proje › Arazi › Sulak alan.
    send(&mut app, PatternsEvent::Close);
    let _ = app.update(Message::Run("tool.hatch"));
    let labels: Vec<String> = app.session.option_choices("D").iter().map(|c| c.label.clone()).collect();
    let at = |l: &str| labels.iter().position(|x| x == l).unwrap_or_else(|| panic!("{l} in {labels:?}"));
    assert!(at("Proje") < at("DUZ (proje)"));
    assert!(at("DUZ (proje)") < at("Proje › Arazi › Sulak alan"));
    assert!(at("Proje › Arazi › Sulak alan") < at("SAZLIK (proje)"));
    let _ = app.update(Message::Run("tool.cancel"));

    // Kişisel kitaplığa kaydet: the user's file holds it.
    let _ = app.update(Message::Run("hatchPatterns.manage"));
    send(&mut app, PatternsEvent::Lower(Lower::Personal));
    send(&mut app, PatternsEvent::Choose("SAZLIK".into()));
    send(&mut app, PatternsEvent::Personal(Personal::Save));
    let kept = crate::hatch_patterns_personal::read(&path).expect("the file reads");
    assert_eq!(kept.len(), 1);
    assert_eq!((kept[0].name.as_str(), kept[0].category.as_deref()), ("SAZLIK", Some("Arazi/Sulak alan")));

    // Another project copies it from there.
    let mut other = opened(&path);
    send(&mut other, PatternsEvent::Lower(Lower::Personal));
    let listed = other.cad.hatch_patterns_window.as_ref().and_then(|w| w.personal.clone().ok()).expect("listed");
    assert_eq!(listed.len(), 1);
    send(&mut other, PatternsEvent::Personal(Personal::Choose("SAZLIK".into())));
    send(&mut other, PatternsEvent::Personal(Personal::Copy));
    let copied = other.document.as_ref().expect("a drawing").settings().hatch_patterns.clone();
    assert_eq!(copied, vec![kept[0].clone()], "the same pattern, its category too");

    // Kişisel kitaplıktan sil.
    send(&mut other, PatternsEvent::Personal(Personal::Remove));
    assert!(crate::hatch_patterns_personal::read(&path).expect("reads").is_empty());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_personal_file_that_does_not_read_is_said_and_left() {
    let path = file("kisisel-bozuk");
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("made");
    std::fs::write(&path, "{ bozuk").expect("written");
    let mut app = opened(&path);
    designed(&mut app);
    send(&mut app, PatternsEvent::Lower(Lower::Personal));
    let why = app.cad.hatch_patterns_window.as_ref().and_then(|w| w.personal.clone().err()).expect("said");
    assert!(why.contains("okunamadı"), "{why}");
    send(&mut app, PatternsEvent::Choose("DUZ".into()));
    send(&mut app, PatternsEvent::Personal(Personal::Save));
    assert_eq!(std::fs::read_to_string(&path).expect("still there"), "{ bozuk", "not written over");
    // No user folder: said, nothing written.
    let mut lost = app_with_drawing();
    make_cad(&mut lost);
    let _ = lost.update(Message::Run("hatchPatterns.manage"));
    let why = lost.cad.hatch_patterns_window.as_ref().and_then(|w| w.personal.clone().err()).expect("said");
    assert!(why.contains("kullanıcı klasörü"), "{why}");
    let _ = std::fs::remove_file(&path);
}

/// The pictures: the personal library with a kept pattern, and Desen's menu grouped by category.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib hatch_pattern_personal_tests::screens -- --ignored --nocapture"]
fn screens() {
    let path = file("kisisel-resim");
    let _ = std::fs::remove_file(&path);
    crate::files_testing::usage_shots("9389", "01-kisisel-kitaplik", || {
        let mut app = opened(&path);
        designed(&mut app);
        send(&mut app, PatternsEvent::Lower(Lower::Personal));
        send(&mut app, PatternsEvent::Choose("SAZLIK".into()));
        send(&mut app, PatternsEvent::Personal(Personal::Save));
        send(&mut app, PatternsEvent::Personal(Personal::Choose("SAZLIK".into())));
        app
    });
    let _ = std::fs::remove_file(&path);
}
