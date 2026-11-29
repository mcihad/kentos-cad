//! docking.rs's `interaction` (kept in their own file; plan/bakim.md BK-40).

use iced::keyboard::key::Named;
use iced::widget::text;
use iced::{Element, Point, Size};

use super::{DockSpace, Docks, Event, Pane, Side, Slot};
use crate::snapshot::{Input, Snapshot};
use crate::theme::typography;
use crate::widget::tabs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum P {
    A,
    B,
    C,
    D,
    E,
}

const SIZE: Size = Size::new(1000.0, 700.0);

fn view(docks: &Docks<P>) -> Element<'_, Event<P>> {
    DockSpace::new(
        text("orta"),
        docks,
        |event| event,
        |panel| {
            Pane::new(format!("{panel:?}"), move || {
                text(format!("{panel:?} gövdesi")).into()
            })
        },
    )
    .into()
}

/// A stack of five long titles, the front one with actions on a press.
fn crowded(docks: &Docks<P>) -> Element<'_, Event<P>> {
    DockSpace::new(
        text("orta"),
        docks,
        |event| event,
        |panel| {
            let pane = Pane::new(format!("Uzun başlıklı panel {panel:?}"), move || {
                text(format!("{panel:?} gövdesi")).into()
            });
            if panel == P::A {
                pane.actions(
                    iced::widget::button(text("Ekle"))
                        .on_press(Event::Collapsed(Slot::Docked(Side::Left, 0), true)),
                )
            } else if panel == P::B {
                pane.meta(text("uzun bir bilgi yazısı burada duruyor"))
            } else {
                pane
            }
        },
    )
    .into()
}

#[test]
fn crowded_tabs_keep_their_width_scroll_and_leave_the_actions_a_row_of_their_own() {
    let mut snapshot = Snapshot::new(SIZE).expect("çizici kurulamadı");
    let mut docks = Docks::new();
    for panel in [P::A, P::B, P::C, P::D, P::E] {
        docks.dock(panel, Side::Left);
    }
    docks.update(Event::Selected(P::A));
    let mut update = |docks: &mut Docks<P>, event| docks.update(event);

    snapshot.settle(&mut docks, crowded, &mut update);
    let header = tabs::height();
    let width = typography::scaled(docks.size(Side::Left));
    let y = header / 2.0;
    let button = typography::scaled(super::BUTTON);
    let arrow = tabs::arrow_width();
    // From the right: the menu, the fold, and the two arrows left of them.
    let next = Point::new(width - 2.0 - 2.0 * button - arrow / 2.0, y);
    let prev = Point::new(next.x - arrow, y);

    // The first tab is whole under the pointer: a press on its title keeps it in front.
    snapshot.input(
        &mut docks,
        crowded,
        &mut update,
        Input::Click(Point::new(20.0, y)),
    );
    assert_eq!(docks.stacks(Side::Left)[0].active(), Some(P::A));

    // The arrows bring the other tabs under the same place, one by one; nothing is selected by them.
    for (steps, expected) in [(1, P::B), (2, P::C), (3, P::D)] {
        // Selecting the first tab shows it: the strip is back at its start.
        docks.update(Event::Selected(P::A));
        snapshot.settle(&mut docks, crowded, &mut update);
        for _ in 0..steps {
            snapshot.input(&mut docks, crowded, &mut update, Input::Click(next));
        }
        assert_eq!(docks.stacks(Side::Left)[0].active(), Some(P::A));
        snapshot.input(
            &mut docks,
            crowded,
            &mut update,
            Input::Click(Point::new(20.0, y)),
        );
        assert_eq!(docks.stacks(Side::Left)[0].active(), Some(expected));
    }

    // The wheel over the strip goes to the last tab; it keeps its whole width at the strip's end.
    docks.update(Event::Selected(P::A));
    snapshot.settle(&mut docks, crowded, &mut update);
    for _ in 0..30 {
        snapshot.input(
            &mut docks,
            crowded,
            &mut update,
            Input::Scroll(Point::new(40.0, y), -1.0),
        );
    }
    // The strip's right end: a press just before the arrows is on the last tab, not on the arrows.
    snapshot.input(
        &mut docks,
        crowded,
        &mut update,
        Input::Click(Point::new(prev.x - arrow / 2.0 - 60.0, y)),
    );
    assert_eq!(docks.stacks(Side::Left)[0].active(), Some(P::E));

    // A's action on its own row under the tabs: it does what it does, the tabs are not under it.
    docks.update(Event::Selected(P::A));
    snapshot.settle(&mut docks, crowded, &mut update);
    snapshot.input(
        &mut docks,
        crowded,
        &mut update,
        Input::Click(Point::new(16.0, header + header / 2.0)),
    );
    assert!(
        docks.stacks(Side::Left)[0].collapsed,
        "the action's own message"
    );
}

#[test]
fn tabs_are_dragged_between_stacks_and_out_to_float() {
    let mut snapshot = Snapshot::new(SIZE).expect("çizici kurulamadı");
    let mut docks = Docks::new();
    docks.dock(P::A, Side::Left);
    docks.dock(P::B, Side::Left);
    docks.dock(P::C, Side::Right);
    docks.split(P::D, Side::Right);
    docks.dock(P::E, Side::Bottom);

    let mut update = |docks: &mut Docks<P>, event| docks.update(event);
    let mut input = |docks: &mut Docks<P>, input| {
        snapshot.input(docks, view, &mut update, input);
    };

    // Kısa başlıklı sekmeler en dar genişliktedir.
    let tab = typography::scaled(tabs::MIN_WIDTH);
    let header = tabs::height();
    let y = header / 2.0;
    let right = |docks: &Docks<P>| SIZE.width - typography::scaled(docks.size(Side::Right));

    // Soldaki A, sağdaki C'nin ardına.
    let x = right(&docks) + 1.0 + tab - 4.0;
    input(
        &mut docks,
        Input::Drag(Point::new(tab / 2.0, y), Point::new(x, y)),
    );
    assert_eq!(docks.stacks(Side::Right)[0].tabs, [P::C, P::A]);
    assert_eq!(docks.stacks(Side::Left)[0].tabs, [P::B]);

    // Tek kalan B ortaya: yüzen pencere olur, sol alan kapanır.
    input(
        &mut docks,
        Input::Drag(Point::new(tab / 2.0, y), Point::new(500.0, 300.0)),
    );
    assert_eq!(docks.slot(P::B), Some(Slot::Floating(0)));
    assert!(docks.stacks(Side::Left).is_empty());

    // Esc sürüklemeyi bırakır; basılan sekme yine de öne gelmiştir.
    let c = Point::new(right(&docks) + 1.0 + tab / 2.0, y);
    input(&mut docks, Input::Press(c));
    assert_eq!(docks.stacks(Side::Right)[0].active(), Some(P::C));

    let before = docks.clone();
    input(&mut docks, Input::Move(Point::new(400.0, 200.0)));
    input(&mut docks, Input::Key(Named::Escape));
    input(&mut docks, Input::Release(Point::new(400.0, 200.0)));
    assert_eq!(docks, before);

    // Alt yığının daraltma düğmesi.
    let d = (SIZE.height - 1.0) / 2.0;
    let chevron = SIZE.width - 2.0 - 1.5 * typography::scaled(super::BUTTON);
    input(
        &mut docks,
        Input::Click(Point::new(chevron, d.floor() + 1.0 + y)),
    );
    assert!(docks.stacks(Side::Right)[1].collapsed);

    // Sağ alanın kenarı sola sürüklenince alan genişler.
    let width = typography::scaled(docks.size(Side::Right));
    let edge = right(&docks);
    input(
        &mut docks,
        Input::Drag(Point::new(edge, 200.0), Point::new(edge - 50.0, 200.0)),
    );
    assert_eq!(
        typography::scaled(docks.size(Side::Right)),
        width + 50.0,
        "{}",
        docks.size(Side::Right)
    );

    // A'nın kapatma düğmesi (üzerine gelince görünür).
    let close = Point::new(right(&docks) + 1.0 + 2.0 * tab - 14.0, y);
    input(&mut docks, Input::Move(close));
    input(&mut docks, Input::Click(close));
    assert!(!docks.contains(P::A));
    assert_eq!(docks.stacks(Side::Right)[0].tabs, [P::C]);
}
