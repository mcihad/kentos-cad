//! Görünüm başına zaman, bağ ve revizyon (docs/adr/0576) in the split area: each view's own time and what the
//! active one's is for picking, the link's three modes against the screen scale's rule, and the other view as a
//! read-only revision (history, file, a downloaded file) with what changed marked.

use iced::{Point, Rectangle, Size};
use kentos_geometry_core::tools::view_link::Link;
use kentos_native_application::{ExecutionContext, registry};

use crate::app::{App, Message};
use crate::document::Document;
use crate::split_view::{Event, Source};
use crate::viewport::Event as ViewEvent;

fn sized(app: &mut App) {
    let _ = app.update(Message::Viewport(ViewEvent::Resized(Rectangle::new(
        Point::ORIGIN,
        Size::new(500.0, 800.0),
    ))));
}

fn split_app() -> App {
    let mut app = crate::files_testing::app_with_drawing();
    sized(&mut app);
    let _ = app.update(Message::Run("view.split"));
    let _ = app.update(Message::OtherViewport(
        0,
        ViewEvent::Resized(Rectangle::new(
            Point::new(502.0, 0.0),
            Size::new(500.0, 800.0),
        )),
    ));
    app
}

/// Bağla's three modes (docs/adr/0576 §2): the centre alone, the centre with the scale and the twist, nothing; and
/// the scale a view shows is the camera's own 96 dpi scale.
#[test]
fn the_link_follows_the_centre_or_the_centre_and_the_scale() {
    let mut app = split_app();
    // The other view at three times the scale.
    let _ = app.update(Message::OtherViewport(
        0,
        ViewEvent::Zoomed {
            factor: 3.0,
            at: Point::new(250.0, 400.0),
        },
    ));
    let own_scale = app.cad.split.as_ref().expect("split").others[0]
        .viewport
        .camera
        .scale;
    let _ = app.update(Message::Cad(crate::cad::Event::Split(Event::Link(Link::Centre))));
    app.viewport.camera.zoom_at(2.0, 100.0, 100.0);
    let _ = app.update(Message::DialogClosed);
    let (a, b) = (
        app.viewport.camera,
        app.cad.split.as_ref().expect("split").others[0].viewport.camera,
    );
    assert_eq!(b.center, a.center, "the centre followed");
    assert_eq!(b.scale, own_scale, "the scale stayed its own");
    assert_ne!(b.scale, a.scale);
    let _ = app.update(Message::Cad(crate::cad::Event::Split(Event::Link(Link::CentreScale))));
    let (a, b) = (
        app.viewport.camera,
        app.cad.split.as_ref().expect("split").others[0].viewport.camera,
    );
    assert_eq!((b.center, b.scale, b.twist), (a.center, a.scale, a.twist));
    // Nothing: the other view stays where it is.
    let _ = app.update(Message::Cad(crate::cad::Event::Split(Event::Link(Link::Off))));
    let before = app.cad.split.as_ref().expect("split").others[0].viewport.camera;
    app.viewport.camera.zoom_at(1.5, 50.0, 50.0);
    let _ = app.update(Message::DialogClosed);
    assert_eq!(
        app.cad.split.as_ref().expect("split").others[0].viewport.camera,
        before
    );
    // The scale each view says is the camera's.
    for c in [app.viewport.camera, before] {
        assert_eq!(kentos_geometry_core::scale::denominator(c.scale), c.screen_scale());
    }
}

fn model_of(app: &App) -> &kentos_domain::Document {
    &app.document.as_ref().expect("open").model
}

fn run(app: &mut App, command: &str, input: serde_json::Value) {
    let doc = app.document.as_mut().expect("open");
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc.model),
        command,
        kentos_commands::CallOp::Execute,
        input,
    )
    .expect("runs");
    assert_eq!(answer["status"], "completed", "{answer}");
}

/// The open drawing some undo steps back in the other view (docs/adr/0576 §3): a copy that changes nothing of the
/// drawing or its history, what the drawing changed since marked, and never the edit target.
#[test]
fn the_other_view_shows_the_history_read_only_with_what_changed_marked() {
    use crate::tools_scenes::{Objects, open as open_drawing};
    let mut app = crate::files_testing::app_with_drawing();
    sized(&mut app);
    let mut o = Objects::new();
    o.path(
        "parsel",
        &[[0.0, 0.0], [20.0, 0.0], [20.0, 16.0], [0.0, 16.0]],
        true,
    );
    o.line("yol", [-8.0, -6.0], [48.0, -6.0]);
    open_drawing(&mut app, o);
    let uid = |app: &App, slot: u32| {
        model_of(app)
            .uid(kentos_domain::Slot(slot))
            .expect("an object")
            .to_string()
    };
    let (first, second) = (uid(&app, 1), uid(&app, 2));
    run(
        &mut app,
        "cad.entities.transform",
        serde_json::json!({ "uids": [second], "transform": { "kind": "move", "dx": 5.0, "dy": 0.0 } }),
    );
    run(
        &mut app,
        "cad.entities.delete",
        serde_json::json!({ "uids": [first] }),
    );
    let (revision, labels) = (model_of(&app).revision(), model_of(&app).undo_labels());
    assert_eq!(labels, ["Sil", "Taşı"]);
    // Two steps back: the parcel is there, the line not yet moved: the parcel is removed since, the line changed.
    let _ = app.update(Message::Cad(crate::cad::Event::Split(Event::Source(0, Source::History(2)))));
    let revision_view = app
        .cad.split
        .as_ref()
        .and_then(|s| s.others[0].revision.as_ref())
        .expect("a revision");
    assert_eq!(revision_view.name, "2 adım geri, “Taşı” öncesi");
    let c = revision_view.counts;
    assert_eq!((c.changed, c.added, c.removed, c.same), (1, 0, 1, 0));
    assert_eq!(
        revision_view.spatial.len(),
        2,
        "the revision's store holds its objects"
    );
    assert_eq!(
        revision_view.marked.ids().len(),
        2,
        "the changed and the removed"
    );
    // The drawing and its history are as they were.
    assert_eq!(model_of(&app).revision(), revision);
    assert_eq!(model_of(&app).undo_labels(), labels);
    // One step back: the parcel is there, the line already moved: only the parcel differs.
    let _ = app.update(Message::Cad(crate::cad::Event::Split(Event::Source(0, Source::History(1)))));
    let c = app
        .cad.split
        .as_ref()
        .and_then(|s| s.others[0].revision.as_ref())
        .expect("a revision")
        .counts;
    assert_eq!((c.changed, c.removed, c.same), (0, 1, 1));
    // Read only: a press on the revision does not make it the active view.
    let left = app.cad.split.as_ref().expect("split").active_at == 1;
    let at = Point::new(300.0, 300.0);
    let _ = app.update(Message::OtherViewport(0, ViewEvent::Pressed(at)));
    let _ = app.update(Message::Viewport(ViewEvent::Released(at)));
    assert_eq!(app.cad.split.as_ref().expect("split").active_at == 1, left);
    assert!(app.viewport.other.is_none());
    // More steps than the history holds: said, the revision shown stays.
    let _ = app.update(Message::Cad(crate::cad::Event::Split(Event::Source(0, Source::History(9)))));
    assert!(
        app.cad.split
            .as_ref()
            .is_some_and(|s| s.others[0].revision.is_some())
    );
    // The open drawing again.
    let _ = app.update(Message::Cad(crate::cad::Event::Split(Event::Source(0, Source::Drawing))));
    assert!(
        app.cad.split
            .as_ref()
            .is_some_and(|s| s.others[0].revision.is_none())
    );
}

fn revisions(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/compare/v1/revisions")
        .join(name)
}

#[test]
fn revision_follows_block_definition_edits_without_insert_slot_changes() {
    let snapshot: kentos_commands::DocumentSnapshotV2 = serde_json::from_str(include_str!(
        "../../../../fixtures/kcad/v2/dynamic-blocks.json"
    ))
    .expect("block fixture");
    let mut now = Document::from_v2(snapshot, None).expect("drawing");
    let baseline = Document::of_model(now.model.clone());
    let mut revision =
        crate::split_revision::Revision::new("baseline".to_owned(), baseline, Source::Drawing);
    revision.mark(&now);
    assert_eq!(revision.counts.same, 3);
    let mark = now.model.change_mark();
    let mut block = now.model.blocks()[0].as_ref().clone();
    if let kentos_commands::Entity::Line(line) = &mut block.entities[0] {
        line.b.y += 0.3;
    } else {
        panic!("expected a line in the block");
    }
    assert!(now.model.update_block(block).expect("valid definition"));
    assert!(
        matches!(now.model.changes_since(mark), kentos_domain::Changes::Slots(slots) if slots.is_empty())
    );
    revision.mark(&now);
    assert_eq!(
        revision.counts.changed, 3,
        "all placed inserts inherit the visible edit"
    );
    assert_eq!(revision.marked.ids().len(), 3);
    assert_eq!(revision.counts, revision.whole(&now).0);
}

#[test]
fn revision_follows_layer_style_edits_without_entity_slot_changes() {
    let snapshot: kentos_commands::DocumentSnapshotV2 = serde_json::from_str(include_str!(
        "../../../../fixtures/kcad/v2/dynamic-blocks.json"
    ))
    .expect("block fixture");
    let mut now = Document::from_v2(snapshot, None).expect("drawing");
    let baseline = Document::of_model(now.model.clone());
    let mut revision =
        crate::split_revision::Revision::new("baseline".to_owned(), baseline, Source::Drawing);
    revision.mark(&now);
    let mark = now.model.change_mark();
    let mut style = now
        .model
        .layers()
        .get("kapilar")
        .expect("layer")
        .style
        .clone();
    style.color = "#6495ED".to_owned();
    assert!(now.model.set_layer_style("kapilar", style, "Renk"));
    assert!(
        matches!(now.model.changes_since(mark), kentos_domain::Changes::Slots(slots) if slots.is_empty())
    );
    revision.mark(&now);
    assert_eq!(revision.counts.changed, 3);
    assert_eq!(revision.marked.ids().len(), 3);
    assert_eq!(revision.counts, revision.whole(&now).0);
}

#[test]
fn revision_follows_sheet_changes_without_marking_model_geometry() {
    let snapshot: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_str(include_str!("../../../../fixtures/kcad/v2/sheets.json"))
            .expect("sheet fixture");
    let mut now = Document::from_v2(snapshot, None).expect("drawing");
    let baseline = Document::of_model(now.model.clone());
    let original = now.model.sheets().cloned();
    let mut revision =
        crate::split_revision::Revision::new("baseline".into(), baseline, Source::Drawing);
    revision.mark(&now);
    assert!(revision.project_changes.is_empty());
    let mut sheets = original.clone().expect("book");
    sheets.book["sheets"][0]["items"][0]["kind"]["view"]["scale"] = serde_json::json!(200);
    now.model.set_sheets(Some(sheets)).expect("valid book");
    revision.mark(&now);
    assert_eq!(revision.project_changes.len(), 1);
    assert_eq!(revision.project_changes[0].kind, "viewport");
    assert_eq!(revision.counts.changed, 0);
    assert!(revision.marked.ids().is_empty());
    let unchanged = revision.project_changes.clone();
    revision.mark(&now);
    assert_eq!(revision.project_changes, unchanged);
    now.model.set_sheets(original).expect("restored book");
    revision.mark(&now);
    assert!(revision.project_changes.is_empty());
}

/// A drawing file in the other view (docs/adr/0576 §3): the same counts the shared cases of `cad.drawing.compare` give.
#[test]
fn a_file_revision_is_shown_and_compared() {
    let mut app = crate::files_testing::app_with_drawing();
    sized(&mut app);
    let open = crate::files_testing::fixture(revisions("ayni.kcad"));
    let _ = app.update(Message::Opened(Some(Ok(Box::new(open)))));
    app.revision_from_file(0, &crate::files_testing::drawing_file(revisions("tasindi.kcad")));
    let r = app
        .cad.split
        .as_ref()
        .and_then(|s| s.others[0].revision.as_ref())
        .expect("a revision");
    assert_eq!(r.name, "tasindi.dxf");
    // A parcel moved, a parcel the file lacks, a line the drawing lacks: 1 changed, 1 added, 1 removed, 5 equal.
    let c = r.counts;
    assert_eq!((c.changed, c.added, c.removed, c.same), (1, 1, 1, 5));
    assert_eq!(r.marked.ids().len(), 2);
    assert_eq!(
        r.spatial.len(),
        7,
        "a file's store holds all its objects (reloaded, not synced)"
    );
    // Another file in its place.
    app.revision_from_file(0, &crate::files_testing::drawing_file(revisions("oznitelik.kcad")));
    let r = app
        .cad.split
        .as_ref()
        .and_then(|s| s.others[0].revision.as_ref())
        .expect("a revision");
    assert_eq!(r.counts.changed, 3);
    // The drawing's edit marks follow the drawing: an edit that moves a parcel changes the counts.
    let before = r.counts;
    let uid = model_of(&app)
        .uid(kentos_domain::Slot(3))
        .expect("a parcel")
        .to_string();
    run(
        &mut app,
        "cad.entities.transform",
        serde_json::json!({ "uids": [uid], "transform": { "kind": "move", "dx": 1.0, "dy": 0.0 } }),
    );
    let _ = app.update(Message::DialogClosed);
    let after = app
        .cad.split
        .as_ref()
        .and_then(|s| s.others[0].revision.as_ref())
        .expect("a revision")
        .counts;
    assert_eq!(
        after.changed, before.changed,
        "that parcel was changed already (its layer)"
    );
    let _ = app.update(Message::Cad(crate::cad::Event::Split(Event::Source(0, Source::Drawing))));
}

