//! Desen's menu and the patterns window (usage review G30-36, G30-37, docs/adr/9372): the choices by their groups with
//! Kullanıcı tanımlı and Desenleri yönet… at the end; the window counting the library as Desen does, listing its
//! patterns and copying one into the project. `screens` draws them into `.run/gui-evidence/kullanim-9372/`.

use iced::Size;
use kentos_ui::snapshot::{Input, Snapshot};

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, make_cad};
use crate::hatch_patterns_window::Event as PatternsEvent;

fn hatching() -> App {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    let _ = app.update(Message::Run("tool.hatch"));
    app
}

#[test]
fn desen_offers_its_groups_user_lines_and_the_window() {
    let app = hatching();
    let menu = app.session.option_choices("D");
    let headers: Vec<&str> = menu
        .iter()
        .filter(|c| c.typed.is_empty() && c.command.is_none())
        .map(|c| c.label.as_str())
        .collect();
    // The spatial plan legends before Degrade (docs/adr/9382).
    assert_eq!(
        headers,
        [
            "Genel",
            "ANSI",
            "ISO",
            "TS 5319",
            "Mekânsal plan · UİP",
            "Mekânsal plan · NİP",
            "Mekânsal plan · ÇDP",
            "Mekânsal plan · MSP",
            "Degrade"
        ]
    );
    assert!(menu.iter().any(|c| c.label == "Kullanıcı tanımlı çift (aralık çizimde)"));
    let last = menu.last().expect("an entry");
    assert_eq!((last.label.as_str(), last.command), ("Desenleri yönet…", Some("hatchPatterns.manage")));
}

#[test]
fn the_window_counts_the_library_and_copies_a_pattern_into_the_project() {
    let mut app = hatching();
    let _ = app.update(Message::Run("hatchPatterns.manage"));
    assert!(app.cad.hatch_patterns_window.is_some());
    let send = |app: &mut App, e| {
        let _ = app.update(crate::hatch_patterns_window::msg(e));
    };
    send(&mut app, PatternsEvent::ChooseLibrary("ANSI32".into()));
    send(&mut app, PatternsEvent::CopyLibrary);
    let defs = &app.document.as_ref().expect("a drawing").settings().hatch_patterns;
    assert_eq!(defs.len(), 1);
    assert_eq!((defs[0].name.as_str(), defs[0].lines.len()), ("ANSI32", 2));
    // Desen offers it under Proje (the tool reads the project's patterns as it starts).
    let _ = app.update(Message::Run("tool.hatch"));
    let menu = app.session.option_choices("D");
    assert!(menu.iter().any(|c| c.label == "Proje"));
    assert!(menu.iter().any(|c| c.label == "ANSI32 (proje)"));
}

/// G30-35 (docs/adr/9373): a pattern designed without PAT text, saved, offered by Desen, changed and renamed; a
/// library pattern's copy edited into a project pattern.
#[test]
fn a_pattern_is_designed_saved_and_changed_without_pat_text() {
    use crate::hatch_pattern_editor::Edit;
    let mut app = hatching();
    let _ = app.update(Message::Run("hatchPatterns.manage"));
    let send = |app: &mut App, e| {
        let _ = app.update(crate::hatch_patterns_window::msg(e));
    };
    let edit = |app: &mut App, e| send(app, PatternsEvent::Editor(e));
    send(&mut app, PatternsEvent::NewPattern);
    edit(&mut app, Edit::Name("SAZLIK".into()));
    edit(&mut app, Edit::Description("Sazlık, bataklık".into()));
    edit(&mut app, Edit::Dashes(0, "2 -1".into()));
    edit(&mut app, Edit::Add);
    edit(&mut app, Edit::Angle(1, "0".into()));
    edit(&mut app, Edit::Offset(1, 1, "6".into()));
    send(&mut app, PatternsEvent::SaveEditor);
    let defs = || app.document.as_ref().expect("a drawing").settings().hatch_patterns.clone();
    let saved = defs();
    assert_eq!(saved.len(), 1);
    assert_eq!((saved[0].name.as_str(), saved[0].lines.len()), ("SAZLIK", 2));
    assert_eq!(saved[0].lines[0].dashes, vec![2.0, -1.0]);
    assert!(app.cad.hatch_patterns_window.as_ref().is_some_and(|w| w.editor.is_none()));
    // Changed and renamed: the old name goes.
    send(&mut app, PatternsEvent::EditPattern);
    edit(&mut app, Edit::Name("BATAKLIK".into()));
    edit(&mut app, Edit::Remove(1));
    send(&mut app, PatternsEvent::SaveEditor);
    let saved = app.document.as_ref().expect("a drawing").settings().hatch_patterns.clone();
    assert_eq!(saved.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["BATAKLIK"]);
    assert_eq!(saved[0].lines.len(), 1);
    // A library pattern copied and changed.
    send(&mut app, PatternsEvent::ChooseLibrary("ANSI31".into()));
    send(&mut app, PatternsEvent::CopyEdit);
    edit(&mut app, Edit::Name("ANSI31-GENIS".into()));
    edit(&mut app, Edit::Offset(0, 1, "6.35".into()));
    send(&mut app, PatternsEvent::SaveEditor);
    let saved = app.document.as_ref().expect("a drawing").settings().hatch_patterns.clone();
    assert!(saved.iter().any(|d| d.name == "ANSI31-GENIS" && d.lines[0].offset[1] == 6.35));
    let _ = app.update(Message::Run("tool.hatch"));
    assert!(app.session.option_choices("D").iter().any(|c| c.label == "BATAKLIK (proje)"));
}

/// The pictures: Desen's menu open with its groups, and the window with the library's patterns.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib hatch_patterns_list_tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::drawing_fonts::load();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/kullanim-9372");
    std::fs::create_dir_all(&out).expect("a folder");
    let mut update = |app: &mut App, m| {
        let _ = app.update(m);
    };
    for (theme, size) in [("light", Size::new(1440.0, 900.0)), ("dark", Size::new(1280.0, 800.0))] {
        let save = |snapshot: &mut Snapshot, app: &App, name: &str| {
            let file = out.join(format!("{name}-{theme}.png"));
            snapshot.render(app.view(), &app.theme()).save(&file).expect("writes");
            println!("{}", file.display());
        };
        let mut app = hatching();
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        // Desen's chip, the command bar's first, at the bottom left of the window.
        let chip = iced::Point::new(330.0, size.height - 47.0);
        snapshot.input(&mut app, App::view, &mut update, Input::Click(chip));
        save(&mut snapshot, &app, "01-desen-menusu");
        let mut app = hatching();
        crate::files_testing::themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let _ = app.update(Message::Run("hatchPatterns.manage"));
        let _ = app.update(crate::hatch_patterns_window::msg(PatternsEvent::ChooseLibrary("ANSI37".into())));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        save(&mut snapshot, &app, "02-desen-penceresi");
        // The designer: a library pattern's copy with a second family of dots.
        use crate::hatch_pattern_editor::Edit;
        let _ = app.update(crate::hatch_patterns_window::msg(PatternsEvent::CopyEdit));
        let edit = |app: &mut App, e| {
            let _ = app.update(crate::hatch_patterns_window::msg(PatternsEvent::Editor(e)));
        };
        edit(&mut app, Edit::Name("ANSI37-NOKTALI".into()));
        edit(&mut app, Edit::Add);
        edit(&mut app, Edit::Angle(2, "0".into()));
        edit(&mut app, Edit::Offset(2, 1, "4".into()));
        edit(&mut app, Edit::Dashes(2, "0 -2".into()));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        snapshot.settle(&mut app, App::view, &mut update);
        save(&mut snapshot, &app, "03-desen-tasarlayici");
    }
}
