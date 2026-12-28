//! Selecting, deleting and snapping over a drawing with objects (docs/adr/0029):
//! the web's `SelectTool`, `EraseTool` and viewport snap rules, one rule per
//! test, on the drawing the selection and snap traces use
//! (`fixtures/interaction/v1/objects.kcad`):
//!
//! | id | what | where (east, north from the view's centre) |
//! |---|---|---|
//! | 1 | line, Çizim | (-24, -12) → (-8, -12) |
//! | 2 | line, Çizim | (0, 4) → (24, 16) |
//! | 3 | line, Çizim | (0, 16) → (16, 4); crosses 2 at (9.6, 8.8) |
//! | 4 | closed area, Parsel | (-24, 4) … (-12, 14) |
//! | 5 | point, Nokta | (20, -8) |
//! | 6 | line, Kilitli katman (locked) | (4, -16) → (16, -16) |
//! | 7 | line, Gizli katman (hidden) | (-4, -4) → (4, -4) |

use crate::common;

use common::{Bench, E, N, rel};
use kentos_commands::Entity;
use kentos_interaction::{Level, PickDrag, SnapKind, Spatial, Vec2};

const OBJECTS: &str = include_str!("../../../../../fixtures/interaction/v1/objects.kcad");

fn objects() -> Bench {
    Bench::on(OBJECTS)
}

#[test]
fn capture_loss_drops_modify_selection_drag_but_preserves_the_selected_sources() {
    for (way, what) in [(PickDrag::Window, "a window"), (PickDrag::Both, "a lasso")] {
        let mut b = objects();
        b.draft.pick_drag = way;
        b.start("move");
        b.click(-16.0, -12.0);
        assert_eq!(b.selected(), [1]);
        let from = Bench::pointer(-26.0, -14.0);
        let to = Bench::pointer(-6.0, 16.0);
        b.run(|s, cx| s.pointer_down(&from, cx));
        b.run(|s, cx| s.pointer_move(&to, cx));
        let drawn = |b: &Bench| {
            b.session.select_box().is_some()
                || b.session
                    .preview(&Default::default())
                    .is_some_and(|p| !p.areas.is_empty())
        };
        assert!(drawn(&b), "{what}");
        let before = b.doc.to_snapshot_v2();
        b.run(|s, cx| s.pointer_cancel(cx));
        assert!(!drawn(&b), "{what}");
        b.run(|s, cx| s.pointer_up(&to, cx));
        assert_eq!(b.selected(), [1]);
        assert_eq!(b.session.tool_id(), "move");
        assert_eq!(b.doc.to_snapshot_v2(), before);
    }
}

#[test]
fn leaving_a_drawing_drops_a_selection_box_and_ignores_its_late_release() {
    let mut b = objects();
    let from = Bench::pointer(-26.0, -14.0);
    let to = Bench::pointer(-6.0, 16.0);
    b.run(|s, cx| s.pointer_down(&from, cx));
    b.run(|s, cx| s.pointer_move(&to, cx));
    assert!(b.session.picking_region(), "a window");
    let revision = b.doc.revision();
    b.session.leave_document();
    assert!(!b.session.picking_region());
    b.run(|s, cx| s.pointer_up(&to, cx));
    assert!(
        b.selection.is_empty(),
        "the old box cannot select the next drawing's objects"
    );
    assert_eq!(b.doc.revision(), revision);
    b.click(-16.0, -12.3);
    assert_eq!(b.selected(), [1], "a fresh click still works");
}

#[test]
fn leaving_a_drawing_drops_a_grip_preview_without_applying_it() {
    let mut b = objects();
    b.selection.set([kentos_domain::Slot(1)]);
    let origin = Vec2::new(E - 24.0, N - 12.0);
    assert!(b.run(|s, cx| s.heat_grip(kentos_domain::Slot(1), 0, origin, cx)));
    b.move_to(-20.0, -10.0);
    assert!(b.session.grip_active());
    assert!(b.session.preview(&Default::default()).is_some());
    let before = b.doc.to_snapshot_v2();
    b.session.leave_document();
    assert!(!b.session.grip_active());
    assert!(b.session.preview(&Default::default()).is_none());
    let late = Bench::pointer(-20.0, -10.0);
    b.run(|s, cx| s.pointer_up(&late, cx));
    b.confirm();
    assert_eq!(
        b.doc.to_snapshot_v2(),
        before,
        "no moved vertex or undo step leaks through"
    );
    assert!(b.doc.undo().is_none());
}

/// The owner, 28 December 2026: with every click adding, and a click on nothing opening a window that follows the
/// pointer, selecting looked as if it never ended.
#[test]
fn a_click_selects_alone_shift_adds_or_takes_away_and_a_click_on_nothing_lets_go() {
    let mut b = objects();
    b.click(-16.0, -12.3);
    assert_eq!(b.selected(), [1], "within the 5 px pick aperture of line 1");
    b.click(4.0, 6.2);
    assert_eq!(b.selected(), [2], "the next one takes its place");
    b.shift = true;
    b.click(12.0, 7.2);
    assert_eq!(b.selected(), [2, 3], "Shift adds");
    b.click(4.0, 6.2);
    assert_eq!(b.selected(), [3], "and takes away what is selected");
    b.click(26.0, 18.0);
    assert_eq!(
        b.selected(),
        [3],
        "a click on nothing with it changes nothing"
    );
    b.shift = false;
    b.click(26.0, 18.0);
    assert!(
        b.selected().is_empty(),
        "without it the selection is let go"
    );
    b.move_to(-6.0, 16.0);
    assert!(
        !b.session.picking_region(),
        "and nothing follows the pointer"
    );
    assert_eq!(b.session.select_box(), None);
    assert!(!b.run(|s, cx| s.cancel(cx)), "Esc has nothing to drop");
}

#[test]
fn with_adding_on_a_click_adds_and_shift_takes_away() {
    let mut b = objects();
    b.draft.pick_add = true;
    b.draft.pick_drag = PickDrag::Both;
    b.click(-16.0, -12.3);
    b.click(4.0, 6.2);
    assert_eq!(b.selected(), [1, 2], "a click adds to the selection");
    b.shift = true;
    b.click(12.0, 7.2);
    assert_eq!(b.selected(), [1, 2], "Shift never adds");
    b.click(4.0, 6.2);
    assert_eq!(b.selected(), [1], "it takes away");
    b.shift = false;
    b.click(26.0, 18.0);
    assert_eq!(b.selected(), [1], "a click on nothing keeps the selection");
    assert!(b.session.picking_region(), "it is a window's first corner");
    assert!(b.run(|s, cx| s.cancel(cx)), "Esc drops the window first");
    assert!(!b.session.picking_region());
    assert_eq!(b.selected(), [1]);
    b.window([13.0, 12.0], [5.0, 8.5]);
    assert_eq!(b.selected(), [1, 2, 3], "a window adds too");
    b.window([5.0, 8.5], [13.0, 12.0]);
    assert_eq!(
        b.selected(),
        [1, 2, 3],
        "with nothing in it nothing changes"
    );
    b.shift = true;
    b.window([13.0, 12.0], [5.0, 8.5]);
    assert_eq!(b.selected(), [1], "with Shift it takes away");
}

/// A step that asks for objects collects them until Enter, however picks without a command behave.
#[test]
fn a_commands_step_collects_whatever_a_click_does_without_a_command() {
    for add in [false, true] {
        let mut b = objects();
        b.draft.pick_add = add;
        b.start("move");
        b.click(-16.0, -12.3);
        b.click(4.0, 6.2);
        assert_eq!(b.selected(), [1, 2], "each click is added");
        b.shift = true;
        b.click(4.0, 6.2);
        assert_eq!(b.selected(), [1], "Shift takes away");
        assert_eq!(b.last_text(), Some("1 bulundu, 1 çıkarıldı, toplam 1."));
        b.click(12.0, 7.2);
        if add {
            assert_eq!(b.selected(), [1], "Shift never adds");
            assert_eq!(b.last_text(), Some("1 bulundu, 0 çıkarıldı, toplam 1."));
        } else {
            assert_eq!(
                b.selected(),
                [1, 3],
                "a hand used to Shift adding loses no pick"
            );
            assert_eq!(b.last_text(), Some("1 bulundu, toplam 2."));
        }
        b.shift = false;
        let had = b.selected();
        b.click(26.0, 18.0);
        assert_eq!(
            b.selected(),
            had,
            "a click on nothing keeps what is collected"
        );
        assert_eq!(
            b.session.prompt().step,
            "karşı köşeyi belirtin",
            "it is a window's first corner"
        );
        b.click(30.0, 14.0);
        assert_eq!(b.selected(), had, "nothing is inside");
        b.window([-26.0, 2.0], [-10.0, 16.0]);
        assert_eq!(b.selected(), [had, vec![4]].concat(), "a window is added");
        assert!(b.undo_step(), "Geri gives the last pick back");
        assert!(!b.selected().contains(&4));
    }
}

#[test]
fn an_unfilled_outline_is_picked_by_its_lines_and_a_window_starts_inside_it() {
    let mut b = objects();
    // Parsel's layer has a fill: its inside is the object.
    b.click(-18.0, 9.0);
    assert_eq!(b.selected(), [4], "the inside of a filled area");
    let square = b.add_path(
        "cizim",
        &[[-3.0, -3.0], [3.0, -3.0], [3.0, 3.0], [-3.0, 3.0]],
        true,
    );
    b.selection.clear();
    b.move_to(1.0, 1.0);
    assert_eq!(b.selection.hover(), None, "nothing is painted inside it");
    b.click(1.0, 1.0);
    assert!(b.selected().is_empty());
    b.drag([1.0, 1.0], [-3.5, -3.5]);
    assert_eq!(b.selected(), [square.0], "a window starts there");
    b.click(1.0, 1.0);
    assert!(b.selected().is_empty());
    b.click(3.0, 1.0);
    assert_eq!(b.selected(), [square.0], "its edge takes it");
}

#[test]
fn a_dragged_window_takes_what_is_inside_and_leftwards_what_it_touches() {
    let mut b = objects();
    b.drag([-26.0, -14.0], [-6.0, 16.0]);
    assert_eq!(
        b.selected(),
        [1, 4],
        "a window: wholly inside, in document order"
    );
    assert!(!b.session.picking_region(), "the release ends it");
    b.drag([13.0, 12.0], [5.0, 8.5]);
    assert_eq!(b.selected(), [2, 3], "a crossing: what it touches, alone");
    b.shift = true;
    b.drag([-26.0, -14.0], [-6.0, 16.0]);
    assert_eq!(b.selected(), [2, 3, 1, 4], "with Shift a window adds");
    b.shift = false;
    b.drag([5.0, 8.5], [13.0, 12.0]);
    assert!(
        b.selected().is_empty(),
        "the crossing's box as a window holds nothing: the selection is let go"
    );
}

#[test]
fn a_window_being_dragged_says_what_it_takes_and_never_stays_open() {
    let mut b = objects();
    b.click(-16.0, -12.3);
    let corner = Bench::pointer(5.0, 8.5);
    b.run(|s, cx| s.pointer_down(&corner, cx));
    b.move_to(13.0, 12.0);
    assert_eq!(b.session.prompt().step, "pencere: içinde kalanlar");
    assert!(b.session.select_box().is_some_and(|s| !s.crossing()));
    b.move_to(1.0, 5.5);
    assert_eq!(b.session.prompt().step, "kesen pencere: dokunduğu nesneler");
    assert!(b.session.select_box().is_some_and(|s| s.crossing()));
    // Brought back to where it began: neither a window nor a click.
    b.move_to(5.0, 8.5);
    b.run(|s, cx| s.pointer_up(&corner, cx));
    assert!(!b.session.picking_region());
    assert_eq!(b.selected(), [1]);
}

/// The path is a triangle with line 1 in it and the closed area 4 crossed by its long side.
#[test]
fn dragging_draws_a_lasso_and_space_turns_its_reach() {
    let lasso = |spaces: usize| {
        let mut b = objects();
        b.draft.pick_drag = PickDrag::Lasso;
        let down = Bench::pointer(-26.0, -14.0);
        b.run(|s, cx| s.pointer_down(&down, cx));
        for at in [[-15.0, -14.0], [-4.0, -14.0], [-15.0, -3.5], [-26.0, 7.0]] {
            b.move_to(at[0], at[1]);
        }
        assert!(b.session.picking_region());
        for _ in 0..spaces {
            b.confirm();
        }
        let up = Bench::pointer(-26.0, 7.0);
        b.run(|s, cx| s.pointer_up(&up, cx));
        assert!(!b.session.picking_region(), "the release ends it");
        b.selected()
    };
    assert_eq!(lasso(0), [1], "rightwards: what is inside");
    assert_eq!(
        lasso(1),
        [4],
        "Space: a fence, the drawn line itself; 1 is inside it, not on it"
    );
    assert_eq!(lasso(2), [1, 4], "Space again: what it touches too");
    assert_eq!(lasso(3), [1], "and round to the window");
}

#[test]
fn the_settings_say_which_gesture_draws_a_region() {
    let with = |way: PickDrag| {
        let mut b = objects();
        b.draft.pick_drag = way;
        b
    };
    let mut b = with(PickDrag::Clicks);
    b.drag([-26.0, -14.0], [-6.0, 16.0]);
    assert!(
        b.session.picking_region(),
        "the drag gave the first corner only"
    );
    b.click(-6.0, 16.0);
    assert_eq!(b.selected(), [1, 4]);
    let mut b = with(PickDrag::Lasso);
    b.click(-16.0, -12.3);
    b.click(26.0, 18.0);
    assert!(!b.session.picking_region(), "no window by clicks");
    assert!(b.selected().is_empty(), "the click lets the selection go");
    // Both: the two gestures draw different things.
    let mut b = with(PickDrag::Both);
    b.window([-26.0, -14.0], [-6.0, 16.0]);
    assert_eq!(b.selected(), [1, 4], "two clicks a window");
    b.drag([-26.0, -14.0], [-6.0, 16.0]);
    assert!(
        b.selected().is_empty(),
        "a drag a lasso: a straight stroke holds nothing"
    );
    assert_eq!(PickDrag::from_key("both"), PickDrag::Both);
    assert_eq!(PickDrag::from_key("yarının yolu"), PickDrag::default());
}

#[test]
fn a_short_drag_is_a_click() {
    let mut b = objects();
    // 0.375 m is 3 px: under the 4 px that start a lasso.
    b.drag([-16.0, -12.0], [-15.625, -12.0]);
    assert_eq!(b.selected(), [1]);
}

#[test]
fn hidden_layers_are_never_picked_locked_ones_are() {
    let mut b = objects();
    b.click(10.0, -16.2);
    assert_eq!(b.selected(), [6], "the locked layer's line");
    b.selection.clear();
    b.click(0.0, -4.0);
    assert!(
        b.selected().is_empty(),
        "the hidden line is not there to click"
    );
    b.drag([-6.0, -6.0], [6.0, -2.0]);
    assert!(b.selected().is_empty(), "nor to box");
}

#[test]
fn the_pointer_hovers_what_a_click_would_pick() {
    let mut b = objects();
    b.move_to(4.0, 6.2);
    assert_eq!(b.selection.hover().map(|s| s.0), Some(2));
    b.move_to(26.0, 18.0);
    assert_eq!(b.selection.hover(), None);
    b.move_to(4.0, 6.2);
    b.start("polygon");
    assert_eq!(b.selection.hover(), None, "a command takes the pointer");
}

#[test]
fn erase_with_a_selection_deletes_it_in_one_step_and_leaves() {
    let mut b = objects();
    b.click(-16.0, -12.3);
    b.shift = true;
    b.click(4.0, 6.2);
    b.shift = false;
    let uids: Vec<_> = [1, 2]
        .map(|s| b.doc.uid(kentos_domain::Slot(s)).expect("an object"))
        .to_vec();
    let before = b.log.len();
    b.start("erase");
    assert!(!b.session.is_running(), "it leaves");
    assert_eq!(b.session.last(), Some("erase"), "Enter repeats it");
    assert_eq!(b.doc.len(), 5);
    assert!(b.selected().is_empty());
    assert_eq!(b.said(before), [(Level::Success, "2 nesne silindi.")]);
    assert_eq!(b.doc.undo().as_deref(), Some("Sil"), "one step");
    let ids: Vec<u32> = b.doc.entities().map(|e| e.base().id).collect();
    assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7], "back in their places");
    let back: Vec<_> = [1, 2]
        .map(|s| b.doc.uid(kentos_domain::Slot(s)).expect("back"))
        .to_vec();
    assert_eq!(back, uids, "with their ids");
}

#[test]
fn erase_keeps_locked_objects_and_says_so() {
    let mut b = objects();
    b.click(10.0, -16.2);
    b.shift = true;
    b.click(12.0, 7.2);
    b.shift = false;
    let before = b.log.len();
    b.start("erase");
    assert_eq!(
        b.said(before),
        [
            (
                Level::Warn,
                "1 nesne kilitli katmanda olduğu için silinmedi. Silmek için katmanın kilidini Katmanlar panelinden açın."
            ),
            (Level::Success, "1 nesne silindi.")
        ]
    );
    assert_eq!(b.doc.len(), 6);
    assert!(b.selected().is_empty(), "nothing stays selected");
    // Alone, the locked line is refused: nothing changes.
    b.click(10.0, -16.2);
    let before = b.log.len();
    b.start("erase");
    assert_eq!(b.doc.len(), 6);
    assert_eq!(b.said(before).len(), 1);
    assert_eq!(b.last_level(), Some(Level::Warn));
    assert!(b.selected().is_empty());
}

#[test]
fn erase_without_a_selection_collects_and_enter_erases_in_one_step() {
    let mut b = objects();
    b.start("erase");
    assert_eq!(b.session.tool_id(), "erase");
    b.move_to(-18.0, 9.0);
    assert_eq!(b.selection.hover().map(|s| s.0), Some(4), "it hovers");
    b.click(-18.0, 9.0);
    b.click(-16.0, -12.3);
    assert_eq!(b.doc.len(), 7, "nothing goes before Enter");
    assert_eq!(b.selected(), [4, 1]);
    assert_eq!(b.last_text(), Some("1 bulundu, toplam 2."));
    b.confirm();
    assert_eq!(b.doc.len(), 5);
    assert_eq!(b.session.tool_id(), "select", "it leaves");
    assert!(b.selected().is_empty());
    assert_eq!(b.doc.undo().as_deref(), Some("Sil"), "one step");
    assert_eq!(b.doc.len(), 7);
}

#[test]
fn leaving_a_command_drops_what_it_picked_and_p_brings_it_back() {
    let mut b = objects();
    b.start("move");
    b.click(-16.0, -12.3);
    b.click(4.0, 6.2);
    b.run(|s, cx| s.leave(cx));
    assert_eq!(b.session.tool_id(), "select");
    assert!(b.selected().is_empty());
    b.start("erase");
    assert!(b.type_text("P"));
    assert_eq!(b.selected(), [1, 2], "the previous set");
    assert_eq!(b.last_text(), Some("2 bulundu, toplam 2."));
}

#[test]
fn a_selection_given_to_a_command_goes_on_to_the_one_that_takes_its_place() {
    let mut b = objects();
    b.click(-16.0, -12.3);
    b.start("move");
    b.start("copy");
    assert_eq!(b.selected(), [1], "given and not used");
    // Picked in the command: it is that command's own.
    b.session.exit();
    b.selection.clear();
    b.start("move");
    b.click(-16.0, -12.3);
    b.start("copy");
    assert!(b.selected().is_empty());
}

#[test]
fn a_selection_question_takes_the_standard_words() {
    let mut b = objects();
    b.start("erase");
    assert!(b.type_text("ALL"));
    assert_eq!(
        b.selected(),
        [1, 2, 3, 4, 5],
        "everything shown and unlocked"
    );
    assert_eq!(b.last_text(), Some("5 bulundu, toplam 5."));
    assert!(b.type_text("R"));
    b.click(20.0, -8.0);
    assert_eq!(b.selected(), [1, 2, 3, 4], "R: the next picks take away");
    assert_eq!(b.last_text(), Some("1 bulundu, 1 çıkarıldı, toplam 4."));
    assert!(b.type_text("U"));
    assert_eq!(b.selected(), [1, 2, 3, 4, 5], "U: the last pick back");
    assert!(b.type_text("A"));
    b.click(20.0, -8.0);
    assert_eq!(
        b.last_text(),
        Some("1 bulundu (1 zaten seçili), toplam 5."),
        "A: picks add again"
    );
    b.session.exit();
    b.selection.clear();
    b.start("erase");
    // A window either way round, typed: leftwards corners still take only what is inside.
    assert!(b.type_text("W"));
    b.click(-6.0, 16.0);
    b.click(-26.0, -14.0);
    assert_eq!(b.selected(), [1, 4]);
    // A crossing rightwards.
    assert!(b.type_text("c"));
    b.click(5.0, 8.5);
    b.click(13.0, 12.0);
    assert_eq!(b.selected(), [1, 4, 2, 3]);
    b.session.exit();
    b.selection.clear();
    b.start("erase");
    // A fence over 2 and 3, ended by Enter.
    assert!(b.type_text("ÇİT"));
    b.click(4.0, 2.0);
    b.click(4.0, 15.0);
    b.confirm();
    assert_eq!(b.selected(), [2, 3]);
    assert_eq!(b.session.tool_id(), "erase", "Enter ended the fence alone");
    // A window polygon round the point 5.
    assert!(b.type_text("WP"));
    for at in [[18.0, -10.0], [22.0, -10.0], [20.0, -5.0]] {
        b.click(at[0], at[1]);
    }
    b.confirm();
    assert_eq!(b.selected(), [2, 3, 5]);
    assert!(b.type_text("G"));
    assert_eq!(b.last_text(), Some("Çizimde nesne grubu yok."));
    b.confirm();
    assert_eq!(b.doc.len(), 4, "Enter ends the set");
}

#[test]
fn a_group_is_picked_by_its_name() {
    let mut b = objects();
    let members = [1, 4].map(|s| {
        b.doc
            .uid(kentos_domain::Slot(s))
            .expect("an id")
            .to_string()
    });
    b.doc.set_groups_in_step(
        vec![kentos_commands::ObjectGroup {
            name: "Salon".into(),
            description: None,
            selectable: Some(false),
            members: members.to_vec(),
        }],
        "Grupla",
    );
    b.start("move");
    assert!(b.type_text("G"));
    assert_eq!(b.session.prompt().text(), "Taşı: grubun adını yazın");
    assert!(b.type_text("Mutfak"));
    assert!(b.selected().is_empty());
    assert!(b.type_text("SALON"));
    assert_eq!(b.selected(), [1, 4]);
    assert_eq!(b.last_text(), Some("2 bulundu, toplam 2."));
}

#[test]
fn last_is_the_newest_object_shown() {
    let mut b = objects();
    let line = b.add_line("cizim", [-20.0, 0.0], [-18.0, 0.0]);
    b.start("move");
    assert!(b.type_text("L"));
    assert_eq!(b.selected(), [line.0]);
}

#[test]
fn a_tool_snaps_to_ends_middles_and_crossings_exactly() {
    let mut b = objects();
    b.start("polygon");
    b.move_to(-23.5, -11.6);
    let p = b.snapped(-23.5, -11.6);
    assert_eq!(p.snap.map(|s| s.kind), Some(SnapKind::Endpoint));
    b.click(-23.5, -11.6);
    b.click(-15.6, -11.5);
    // Read before the click: once clicked, the point is also the path's own
    // corner, an end that comes before the crossing (docs/adr/0163 §3).
    let p = b.snapped(9.2, 8.4);
    assert_eq!(p.snap.map(|s| s.kind), Some(SnapKind::Intersection));
    b.click(9.2, 8.4);
    assert_eq!(
        b.snapped(9.2, 8.4).snap.map(|s| (s.kind, s.id)),
        Some((
            SnapKind::Endpoint,
            kentos_geometry_core::store::snap::NO_OBJECT
        ))
    );
    b.confirm();
    let Entity::Polygon(area) = b.newest() else {
        panic!("a closed area");
    };
    let corners: Vec<[f64; 2]> = area.pts.iter().map(|p| rel(*p)).collect();
    assert_eq!(corners[0], [-24.0, -12.0], "line 1's start, exactly");
    assert_eq!(corners[1], [-16.0, -12.0], "line 1's middle, exactly");
    let [x, y] = corners[2];
    assert!(
        (x - 9.6).abs() < 1e-9 && (y - 8.8).abs() < 1e-9,
        "the crossing of 2 and 3: {x}, {y}"
    );
}

#[test]
fn ortho_does_not_move_a_snapped_point_and_hidden_objects_do_not_snap() {
    let mut b = objects();
    b.draft.ortho = true;
    b.start("line");
    b.click(9.2, 8.4);
    // From the crossing, P's corner (-12, 4) is off the axes: ortho would move a free point.
    b.click(-12.4, 4.3);
    let Entity::Line(line) = b.newest() else {
        panic!("a line");
    };
    assert_eq!(rel(line.b), [-12.0, 4.0]);
    // The hidden line's end is not a snap point; the locked line's is.
    assert_eq!(b.snapped(3.7, -3.8).snap, None);
    assert_eq!(
        b.snapped(3.7, -15.8).snap.map(|s| s.kind),
        Some(SnapKind::Endpoint)
    );
    // Snapping off (F3): the point is the pointer's, and ortho applies.
    b.draft.snap = false;
    b.click(-20.25, 0.25);
    let Entity::Line(line) = b.newest() else {
        panic!("a line");
    };
    assert_eq!(rel(line.b), [-20.25, 4.0]);
}

#[test]
fn the_select_and_erase_tools_do_not_snap() {
    let mut b = objects();
    assert_eq!(b.snapped(-23.5, -11.6).snap, None, "idle: the select tool");
    b.start("erase");
    assert_eq!(b.snapped(-23.5, -11.6).snap, None);
}

/// The store follows the document by its journal, never reading every
/// object again, and holds exactly what a store read afresh holds: the same
/// objects in the same order, the same layer flags.
#[test]
fn the_store_follows_the_document_as_a_fresh_one_would() {
    let mut b = objects();
    let check = |b: &mut Bench, what: &str| {
        b.spatial.sync(&b.doc);
        let fresh = Spatial::of(&b.doc);
        let (have, want) = (b.spatial.store(), fresh.store());
        assert_eq!(have.ids(), want.ids(), "{what}: ids");
        for id in want.ids() {
            assert_eq!(have.item_json(id), want.item_json(id), "{what}: {id}");
            let (h, w) = (have.get(id).expect("held"), want.get(id).expect("held"));
            assert_eq!(have.flags(h), want.flags(w), "{what}: flags of {id}");
        }
        assert_eq!(b.spatial.reloads(), 1, "{what}: no reload");
    };
    check(&mut b, "opened");
    b.start("line");
    b.click(-2.0, -18.0);
    b.click(8.0, -18.0);
    check(&mut b, "a line drawn");
    b.session.exit();
    b.click(-16.0, -12.3);
    b.start("erase");
    check(&mut b, "line 1 deleted");
    b.doc.undo();
    check(&mut b, "undone");
    b.doc.redo();
    check(&mut b, "redone");
    b.doc.undo();
    let moved = {
        let mut e = b.doc.get(kentos_domain::Slot(2)).expect("line 2").clone();
        if let Entity::Line(l) = &mut e {
            l.b.x = E + 30.0;
            l.b.y = N + 20.0;
        }
        e
    };
    assert!(b.doc.update(kentos_domain::Slot(2), moved));
    check(&mut b, "line 2 changed");
    let failed: Result<(), ()> = b.doc.transact("Deneme", |doc| {
        doc.remove(&[kentos_domain::Slot(3)]);
        Err(())
    });
    assert!(failed.is_err());
    check(&mut b, "a failed transaction");
    b.doc.toggle_layer_visible("parsel");
    b.doc.toggle_layer_locked("cizim");
    check(&mut b, "layers changed");
    assert_eq!(
        b.spatial.pick(Vec2::new(E - 18.0, N + 9.0), 0.625),
        None,
        "the hidden layer's area is not picked"
    );
}

#[test]
fn the_pointer_is_a_pick_for_objects_and_a_cross_for_points() {
    use kentos_interaction::Cursor;
    let mut b = objects();
    assert_eq!(
        b.session.cursor(),
        Cursor::Pick,
        "the select tool picks (the web's)"
    );
    for (tool, cursor) in [
        ("line", Cursor::Cross),
        ("erase", Cursor::Pick),
        ("trim", Cursor::Pick),
        ("hatch", Cursor::Pick),
        ("move", Cursor::Pick),
        ("pan", Cursor::Grab),
    ] {
        b.start(tool);
        assert_eq!(b.session.cursor(), cursor, "{tool}");
        b.run(|s, cx| s.cancel(cx));
    }
    // Ötele asks its distance first, by two points too; then it picks.
    b.start("offset");
    assert_eq!(b.session.cursor(), Cursor::Cross, "the distance");
    b.confirm();
    assert_eq!(b.session.cursor(), Cursor::Pick, "the object");
}
