//! The standard command names (docs/adr/9504): each starts a command that runs, and means what a CAD user means by it.

use super::*;
use crate::catalog::Standing;
use std::collections::BTreeSet;

#[test]
fn every_name_starts_a_command_the_catalog_has() {
    let profile = classic();
    let mut seen = BTreeSet::new();
    for n in &profile.names {
        let command = catalog()
            .get(n.command)
            .unwrap_or_else(|| panic!("{}: no command {}", n.name, n.command));
        assert_eq!(
            command.standing,
            Standing::Runs,
            "{}: {} does not run",
            n.name,
            n.command
        );
        if let Some(option) = n.option {
            assert!(
                method(n.command, option).is_some(),
                "{}: {} has no method {option}",
                n.name,
                n.command
            );
        }
        assert!(
            !n.classic.is_empty(),
            "{}: the command it stands for",
            n.name
        );
        assert!(seen.insert(fold(n.name)), "{} is there twice", n.name);
    }
}

/// A standard name with no command is answered in words and starts nothing: neither a KentOS command whose name begins
/// with its letters nor one a program name or a method gives it.
#[test]
fn a_name_with_no_command_is_answered_and_starts_nothing() {
    let profile = classic();
    let mut seen: BTreeSet<String> = profile.names.iter().map(|n| fold(n.name)).collect();
    for a in &profile.answers {
        assert!(seen.insert(fold(a.name)), "{} is there twice", a.name);
        assert!(a.why.ends_with('.'), "{}: a whole sentence", a.name);
        assert_eq!(kentos_own(a.name), None, "{} is a KentOS name", a.name);
        assert!(
            crate::module_names::names().find(a.name).is_none(),
            "{} is a program name",
            a.name
        );
    }
    let mut app = crate::files_testing::app_with_drawing();
    let idle = app.session.tool_id();
    for a in &profile.answers {
        assert_eq!(typed(&mut app, a.name), idle, "{} starts nothing", a.name);
        let said = crate::files_testing::last_said(&app);
        assert!(said.contains(a.why), "{}: {said}", a.name);
        assert!(app.dialog.is_none(), "{} opens nothing", a.name);
    }
}

fn typed(app: &mut App, text: &str) -> &'static str {
    let _ = app.run("tool.cancel");
    // As the keyboard does: the text, then Enter on the line.
    let _ = app.update(Message::CommandInput(text.to_owned()));
    assert!(app.typed_exactly(), "{text} is a whole name");
    let _ = app.update(Message::CommandSubmitted);
    app.session.tool_id()
}

/// The short names a CAD user types without thinking, each as its own command.
#[test]
fn the_short_names_mean_what_a_cad_user_means() {
    let mut app = crate::files_testing::app_with_drawing();
    for (text, tool) in [
        ("L", "line"),
        ("PL", "polyline"),
        ("C", "circle"),
        ("A", "arc"),
        ("REC", "rectangle"),
        ("rectang", "rectangle"),
        ("POL", "regularPolygon"),
        ("POLYGON", "regularPolygon"),
        ("SPL", "spline"),
        ("H", "hatch"),
        ("T", "mtext"),
        ("DT", "text"),
        ("M", "move"),
        ("CO", "copy"),
        ("CP", "copy"),
        ("RO", "rotate"),
        ("SC", "scale"),
        ("MI", "mirror"),
        ("O", "offset"),
        ("TR", "trim"),
        ("EX", "extend"),
        ("F", "fillet"),
        ("CHA", "chamfer"),
        ("S", "stretch"),
        ("BR", "break"),
        ("X", "explode"),
        ("DLI", "dimension"),
        ("DAL", "dimension"),
        ("P", "pan"),
        // KentOS's own names still work.
        ("DİKDÖRTGEN", "rectangle"),
        ("DU", "wall"),
        ("SLM", "moulding"),
        ("CTI", "roof"),
    ] {
        assert_eq!(typed(&mut app, text), tool, "{text}");
    }
    // The line's ↑ brings back what was typed.
    assert!(
        app.typed
            .iter()
            .any(|e| matches!(e, kentos_ui::widget::command_line::Entry::Input(t) if t == "DLI"))
    );
}

/// A method's name starts the tool as that method: Enter used to run the list's first row, plain Ölçülendirme.
#[test]
fn a_dimension_name_starts_its_own_method() {
    let mut app = crate::files_testing::app_with_drawing();
    let mut prompts = BTreeSet::new();
    for text in ["DAL", "DAN", "DRA", "DOR"] {
        assert_eq!(typed(&mut app, text), "dimension");
        prompts.insert(format!("{:?}", app.session.prompt().text()));
    }
    assert!(
        prompts.len() > 1,
        "the methods ask different things: {prompts:?}"
    );
}

#[test]
fn a_name_taken_from_a_command_is_not_listed_for_it() {
    let text = catalog().get("tool.text").expect("Yazı");
    assert!(!line_names(text).contains(&"T"));
    let mtext = catalog().get("tool.mtext").expect("Paragraf yazısı");
    assert!(line_names(mtext).contains(&"T"));
    let dimension = catalog().get("tool.dimension").expect("Ölçülendirme");
    assert!(
        !line_names(dimension).contains(&"JOG"),
        "a method has its own row"
    );
    let jog = method_lines();
    let (_, jog) = jog
        .iter()
        .find(|(_, l)| l.name == "JOG")
        .expect("JOG's row");
    assert_eq!(jog.title, "Ölçülendirme › Kırıklı yarıçap");
}
