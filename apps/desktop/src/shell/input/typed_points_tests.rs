use kentos_interaction::{SnapKind, Vec2};

use super::*;
use kentos_interaction::Level;

fn typed(app: &mut App, text: &str) {
    let _ = app.update(Message::CommandInput(text.into()));
    let _ = app.update(Message::CommandSubmitted);
}

fn warned(app: &App, words: &str) -> bool {
    app.log
        .last()
        .is_some_and(|l| l.level == Level::Warn && l.text.contains(words))
}

fn line_ends(app: &App) -> [f64; 4] {
    let doc = app.document.as_ref().expect("a drawing");
    let newest = doc.model.entities().max_by_key(|e| e.base().id);
    match newest {
        Some(kentos_commands::Entity::Line(l)) => [l.a.x, l.a.y, l.b.x, l.b.y],
        other => panic!("a line, not {other:?}"),
    }
}

/// Every standard short name asks for its snap, for the next point only.
#[test]
fn a_typed_snap_name_is_the_next_points_snap() {
    let mut app = crate::files_testing::app_with_drawing();
    let _ = app.update(Message::Run("tool.line"));
    for (word, once) in SNAP_WORDS {
        typed(&mut app, &word.to_lowercase());
        assert_eq!(app.snap_once(), Some(once), "{word}");
    }
    typed(&mut app, "_mid");
    assert_eq!(app.snap_once(), Some(OnceSnap::Kind(SnapKind::Midpoint)));
    let draft = app.snap_draft();
    assert_eq!(draft.snap_kinds, SnapKind::Midpoint.bit());
    typed(&mut app, "non");
    assert!(!app.snap_draft().snap);
    typed(&mut app, "10,20");
    assert_eq!(app.session.point_count(), 1);
    assert_eq!(app.snap_once(), None, "the typed point used it");
}

/// Where no point is asked the words are nothing.
#[test]
fn a_snap_name_is_no_word_without_a_point_step() {
    let mut app = crate::files_testing::app_with_drawing();
    let _ = app.update(Message::Run("tool.move"));
    assert!(!app.session.asks_point(), "objects are picked first");
    typed(&mut app, "end");
    assert_eq!(app.snap_once(), None);
}

/// FROM: a base point, then the differences from it.
#[test]
fn from_measures_the_point_from_a_base() {
    let mut app = crate::files_testing::app_with_drawing();
    let _ = app.update(Message::Run("tool.line"));
    for text in ["from", "100,200", "@5,-5", "from", "#0,0", "7,8"] {
        typed(&mut app, text);
    }
    assert_eq!(line_ends(&app), [105.0, 195.0, 7.0, 8.0]);
}

/// M2P gives the middle of two points; TK, the place reached along the axes.
#[test]
fn m2p_and_tk_give_the_command_their_point() {
    let mut app = crate::files_testing::app_with_drawing();
    let _ = app.update(Message::Run("tool.line"));
    typed(&mut app, "m2p");
    for p in [Vec2::new(0.0, 0.0), Vec2::new(10.0, 20.0)] {
        app.with_tool(|s, cx| s.accept_point(p, cx));
    }
    assert_eq!(app.session.point_count(), 1);
    typed(&mut app, "tk");
    for text in ["#100,0", "0,40"] {
        typed(&mut app, text);
    }
    typed(&mut app, "");
    assert_eq!(line_ends(&app), [5.0, 10.0, 100.0, 40.0]);
}

/// `'` runs a command over the running one, which goes on; without it another command's name starts nothing.
#[test]
fn another_commands_name_runs_only_over_the_command() {
    let mut app = crate::files_testing::app_with_drawing();
    let _ = app.update(Message::Run("tool.polyline"));
    typed(&mut app, "0,0");
    typed(&mut app, "CIRCLE");
    assert_eq!(app.session.tool_id(), "polyline");
    assert!(warned(&app, "önce komutu bitirin"));
    typed(&mut app, "'CIRCLE");
    assert_eq!(app.session.tool_id(), "polyline");
    assert!(warned(&app, "üstünde çalışmaz"));
    typed(&mut app, "'PAN");
    assert_eq!(app.session.top_id(), Some("pan"));
    assert_eq!(app.session.tool_id(), "polyline", "it waits under it");
    let _ = app.update(Message::Run("tool.cancel"));
    assert_eq!(app.session.top_id(), Some("polyline"));
    assert_eq!(app.session.point_count(), 1);
    typed(&mut app, "'yok-boyle");
    assert!(warned(&app, "adında bir komut yok"));
}
