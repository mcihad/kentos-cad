//! The context menu's tests (context_menu.rs).
use super::*;

fn sample() -> Menu<u8> {
    Menu::new()
        .separator()
        .header("Görünüm")
        .item("Yakınlaştır", 1_u8)
        .shortcut("Z")
        .item("Devre dışı", None)
        .separator()
        .separator()
        .submenu("Opaklık", Menu::new().check("%100", true, 2_u8))
        .item("Sil", 3_u8)
        .danger()
        .separator()
}

#[test]
fn a_swatch_reserves_its_column_for_the_whole_menu() {
    let plain = Menu::new()
        .item("Katmana göre", 1_u8)
        .radio("Kırmızı", true, 2_u8);
    assert!(!plain.has_swatches());
    let colours = plain.swatch(Color::from_rgb8(0xe5, 0x48, 0x4d));
    assert!(colours.has_swatches());
    let Some(Item::Command(red)) = colours.items.last() else {
        panic!("the last command");
    };
    assert!(red.checked == Some(true) && red.swatch.is_some());
}

#[test]
fn radios_with_icons_give_the_icons_a_column_and_a_wider_menu() {
    // Long enough a label that neither menu is at its least width.
    const LONG: &str = "Taban çizgisinin sağında, yazının sonunda";
    let bare = Menu::new()
        .radio("Sol üst", false, 1_u8)
        .radio(LONG, true, 2_u8);
    assert!(!bare.has_radio_icons());
    let pictured = Menu::new()
        .radio("Sol üst", false, 1_u8)
        .radio(LONG, true, 2_u8)
        .icon(Icon::Check);
    assert!(pictured.has_radio_icons());
    assert!(bare.width() > typography::scaled(MIN_WIDTH));
    assert!(pictured.width() > bare.width());
    // A check with an icon too: its ✓ beside the icon, not over it (the snap kinds).
    let ticks = Menu::new().check(LONG, true, 1_u8).icon(Icon::Check);
    assert!(ticks.has_radio_icons());
    assert!(
        !Menu::new()
            .item(LONG, 1_u8)
            .icon(Icon::Check)
            .has_radio_icons()
    );
}

#[test]
fn a_wide_sample_takes_its_column_and_a_taller_row() {
    // Long enough a label that neither menu is at its least width.
    const LONG: &str = "ANSI31 (demir, tuğla, taş duvar)";
    let pictured = Menu::new()
        .radio(LONG, true, 1_u8)
        .icon(Icon::Check)
        .radio("Dolu", false, 2_u8);
    let wide = Menu::new()
        .radio(LONG, true, 1_u8)
        .icon(Icon::Check)
        .preview(Icon::Grid)
        .radio("Dolu", false, 2_u8);
    assert!(wide.has_previews() && !pictured.has_previews());
    assert!(wide.width() > pictured.width());
    // A pattern's longest description is read whole beside its sample.
    let longest = Menu::new()
        .radio("ANSI37 (kurşun, çinko, magnezyum, yalıtım)", false, 1_u8)
        .preview(Icon::Grid);
    assert!(longest.width() < typography::scaled(PREVIEW_MAX_WIDTH));
    // The sampled row is taller; the next is found below it.
    assert_eq!(wide.items[0].height(), typography::scaled(PREVIEW_ROW));
    assert_eq!(wide.items[1].height(), item_height());
    let below = PADDING + typography::scaled(PREVIEW_ROW) + 1.0;
    assert_eq!(wide.item_at(below), Some(1));
    assert_eq!(pictured.item_at(below), Some(1));
    assert_eq!(wide.item_at(PADDING + item_height() + 1.0), Some(0));
}

#[test]
fn separators_are_not_doubled_or_leading() {
    let menu = sample().trimmed();

    assert!(!matches!(menu.items.first(), Some(Item::Separator)));
    assert!(!matches!(menu.items.last(), Some(Item::Separator)));
    assert_eq!(
        menu.items
            .iter()
            .filter(|item| matches!(item, Item::Separator))
            .count(),
        1
    );
}

#[test]
fn rows_are_found_by_height() {
    let menu = sample().trimmed();

    // Başlık, iki komut, bölücü, alt menü, komut.
    assert_eq!(menu.item_at(PADDING + 1.0), Some(0));
    assert_eq!(menu.item_at(PADDING + header_height() + 1.0), Some(1));
    assert_eq!(
        menu.item_at(PADDING + header_height() + item_height() * 2.0 + 1.0),
        Some(3)
    );
    assert_eq!(
        menu.offset(4),
        PADDING + header_height() + item_height() * 2.0 + SEPARATOR_HEIGHT
    );
    assert_eq!(menu.item_at(-1.0), None);
}

#[test]
fn keyboard_skips_headers_separators_and_disabled_commands() {
    let menu = sample().trimmed();

    assert_eq!(menu.step(None, true), Some(1));
    assert_eq!(menu.step(Some(1), true), Some(4));
    assert_eq!(menu.step(Some(5), true), Some(1));
    assert_eq!(menu.step(Some(1), false), Some(5));
    assert!(menu.submenu_of(4).is_some());
    assert!(menu.submenu_of(1).is_none());
}

#[test]
fn control_click_is_a_secondary_click_on_macos_only() {
    let left = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
    let control = keyboard::Modifiers::CTRL;

    assert!(control_click(&left, control, true));
    // Diğer sistemlerde Control + tık seçime ekler; menü açmaz.
    assert!(!control_click(&left, control, false));
    assert!(!control_click(&left, keyboard::Modifiers::empty(), true));
    // Komut (⌘) + tık macOS'ta seçime ekler.
    assert!(!control_click(&left, keyboard::Modifiers::LOGO, true));
    // Sağ tık zaten sağ tıktır; çevrilmez.
    assert!(!control_click(&right, control, true));
}

#[cfg(feature = "snapshot")]
/// A menu taller than the window (the expression field's İşlevler):
/// the release of the click that opened it picks nothing though the
/// menu covers the button, a click begun in it picks the row under
/// it, and the wheel brings later rows up.
#[test]
fn a_long_menu_scrolls_and_the_opening_click_picks_nothing() {
    use crate::snapshot::Snapshot;

    let mut snapshot = Snapshot::new(Size::new(400.0, 300.0)).expect("a renderer");
    let mut picked: Vec<u8> = Vec::new();
    fn view(_: &Vec<u8>) -> Element<'_, u8> {
        container(MenuButton::new(label::body("İşlevler"), || {
            (0..60_u8).fold(Menu::new(), |m, i| m.item(format!("işlev{i}()"), i))
        }))
        .padding(iced::Padding {
            top: 120.0,
            left: 20.0,
            ..iced::Padding::default()
        })
        .into()
    }
    let mut update = |p: &mut Vec<u8>, m: u8| p.push(m);
    let moved = |x: f32, y: f32| {
        Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(x, y),
        })
    };
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let click = |x, y| [moved(x, y), press.clone(), release.clone()];

    // Opened on the button: the menu covers it, and its release picks nothing.
    snapshot.step(&mut picked, view, &mut update, &click(40.0, 128.0));
    assert!(picked.is_empty(), "{picked:?}");
    // A click begun in the menu picks the row under it.
    snapshot.step(&mut picked, view, &mut update, &click(60.0, 40.0));
    assert_eq!(picked.len(), 1, "{picked:?}");
    let first = picked[0];
    // Opened again and scrolled: the same place is a later row.
    snapshot.step(&mut picked, view, &mut update, &click(40.0, 128.0));
    snapshot.step(
        &mut picked,
        view,
        &mut update,
        &[
            moved(60.0, 40.0),
            Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Lines { x: 0.0, y: -5.0 },
            }),
        ],
    );
    snapshot.step(&mut picked, view, &mut update, &click(60.0, 40.0));
    assert_eq!(picked.len(), 2, "{picked:?}");
    assert!(picked[1] > first, "{picked:?}");
}

#[test]
fn a_command_that_stays_leaves_the_menu_open_with_its_new_tick() {
    use crate::snapshot::{Input, Snapshot};
    use iced::keyboard::key::Named;
    use std::sync::{Arc, Mutex};

    // Two kinds, ticked or not, and every message sent.
    type State = (u8, Vec<u8>);
    fn view(s: &State) -> Element<'_, u8> {
        let ticks = s.0;
        container(MenuButton::new(label::body("Türler"), move || {
            Menu::new()
                .check("Nokta", ticks & 1 != 0, 0_u8)
                .stay()
                .check("Çizgi", ticks & 2 != 0, 1_u8)
                .stay()
                .item("Kapat", 9_u8)
        }))
        .padding(iced::Padding {
            top: 20.0,
            left: 20.0,
            ..iced::Padding::default()
        })
        .into()
    }
    /// Where a text of the open menu is drawn (`operate` reaches its rows).
    fn row(snapshot: &mut Snapshot, state: &State, caption: &str) -> Option<Point> {
        struct Find(String, Arc<Mutex<Option<Rectangle>>>);
        impl widget::Operation for Find {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn widget::Operation)) {
                operate(self);
            }
            fn text(&mut self, _id: Option<&widget::Id>, bounds: Rectangle, text: &str) {
                if text == self.0
                    && let Ok(mut found) = self.1.lock()
                {
                    *found = Some(bounds);
                }
            }
        }
        let found = Arc::new(Mutex::new(None));
        snapshot.operate(
            view(state),
            Box::new(Find(caption.to_owned(), found.clone())),
        );
        let at = found.lock().ok().and_then(|f| *f);
        at.map(|r| r.center())
    }
    let mut update = |s: &mut State, m: u8| {
        if m < 8 {
            s.0 ^= 1 << m;
        }
        s.1.push(m);
    };
    let mut snapshot = Snapshot::new(Size::new(400.0, 300.0)).expect("a renderer");
    let mut state: State = (0b11, Vec::new());

    snapshot.input(
        &mut state,
        view,
        &mut update,
        Input::Click(Point::new(30.0, 28.0)),
    );
    // By the mouse: both kinds unticked from one opening of the menu.
    for caption in ["Nokta", "Çizgi"] {
        let at = row(&mut snapshot, &state, caption).expect("the menu is open");
        snapshot.input(&mut state, view, &mut update, Input::Click(at));
    }
    assert_eq!(state, (0, vec![0, 1]));

    // By the keys: Çizgi is lit, Yukarı lights Nokta, Enter ticks it again.
    for key in [Named::ArrowUp, Named::Enter] {
        snapshot.input(&mut state, view, &mut update, Input::Key(key));
    }
    assert_eq!(state, (0b01, vec![0, 1, 0]));

    // A plain command still closes it: its rows are gone, the keys after it reach nothing.
    for key in [Named::ArrowDown, Named::ArrowDown, Named::Enter] {
        snapshot.input(&mut state, view, &mut update, Input::Key(key));
    }
    assert_eq!(state, (0b01, vec![0, 1, 0, 9]));
    assert_eq!(row(&mut snapshot, &state, "Nokta"), None);
    for key in [Named::ArrowDown, Named::Enter] {
        snapshot.input(&mut state, view, &mut update, Input::Key(key));
    }
    assert_eq!(state.1, vec![0, 1, 0, 9]);
}

#[test]
fn a_submenu_of_a_submenu_opens_by_the_mouse_and_the_keys() {
    use crate::snapshot::{Input, Snapshot};
    use iced::keyboard::key::Named;
    use std::sync::{Arc, Mutex};

    fn view(_: &Vec<u8>) -> Element<'_, u8> {
        container(MenuButton::new(label::body("Katman"), || {
            Menu::new().item("Gizle", 9_u8).submenu(
                "Görünüş",
                Menu::new()
                    .submenu("Renk", Menu::new().item("Kırmızı", 1_u8).item("Mavi", 2_u8))
                    .submenu(
                        "Kalınlık",
                        Menu::new().submenu("İnce", Menu::new().item("0,13", 3_u8)),
                    ),
            )
        }))
        .padding(iced::Padding {
            top: 20.0,
            left: 20.0,
            ..iced::Padding::default()
        })
        .into()
    }
    fn row(snapshot: &mut Snapshot, picked: &Vec<u8>, caption: &str) -> Option<Point> {
        struct Find(String, Arc<Mutex<Option<Rectangle>>>);
        impl widget::Operation for Find {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn widget::Operation)) {
                operate(self);
            }
            fn text(&mut self, _id: Option<&widget::Id>, bounds: Rectangle, text: &str) {
                if text == self.0
                    && let Ok(mut found) = self.1.lock()
                {
                    *found = Some(bounds);
                }
            }
        }
        let found = Arc::new(Mutex::new(None));
        snapshot.operate(
            view(picked),
            Box::new(Find(caption.to_owned(), found.clone())),
        );
        let at = found.lock().ok().and_then(|f| *f);
        at.map(|r| r.center())
    }
    let mut update = |p: &mut Vec<u8>, m: u8| p.push(m);
    let mut snapshot = Snapshot::new(Size::new(600.0, 300.0)).expect("a renderer");
    let mut picked: Vec<u8> = Vec::new();
    let open = Input::Click(Point::new(30.0, 28.0));

    // By the mouse: Görünüş, then Renk, then Mavi in the third panel.
    snapshot.input(&mut picked, view, &mut update, open.clone());
    for caption in ["Görünüş", "Renk"] {
        let at = row(&mut snapshot, &picked, caption).expect(caption);
        snapshot.input(&mut picked, view, &mut update, Input::Move(at));
    }
    let mavi = row(&mut snapshot, &picked, "Mavi").expect("the third level is open");
    snapshot.input(&mut picked, view, &mut update, Input::Move(mavi));
    snapshot.input(&mut picked, view, &mut update, Input::Click(mavi));
    assert_eq!(picked, vec![2]);

    // A fourth panel too: Görünüş › Kalınlık › İnce › 0,13.
    snapshot.input(&mut picked, view, &mut update, open.clone());
    for caption in ["Görünüş", "Kalınlık", "İnce"] {
        let at = row(&mut snapshot, &picked, caption).expect(caption);
        snapshot.input(&mut picked, view, &mut update, Input::Move(at));
    }
    let thin = row(&mut snapshot, &picked, "0,13").expect("the fourth panel is open");
    snapshot.input(&mut picked, view, &mut update, Input::Move(thin));
    snapshot.input(&mut picked, view, &mut update, Input::Click(thin));
    assert_eq!(picked, vec![2, 3]);

    // By the keys: down to Görünüş (right on Gizle runs nothing), right twice, Escape back a level, right again,
    // down to Mavi, Enter.
    snapshot.input(&mut picked, view, &mut update, open);
    for key in [
        Named::ArrowDown,
        Named::ArrowRight,
        Named::ArrowDown,
        Named::ArrowRight,
        Named::ArrowRight,
        Named::Escape,
        Named::ArrowRight,
        Named::ArrowDown,
        Named::Enter,
    ] {
        snapshot.input(&mut picked, view, &mut update, Input::Key(key));
    }
    assert_eq!(picked, vec![2, 3, 2]);
}

#[test]
fn empty_menus_are_detected() {
    assert!(Menu::<u8>::new().separator().is_empty());
    assert!(!Menu::<u8>::new().header("Başlık").is_empty());
    assert!(
        (typography::scaled(MIN_WIDTH)..=typography::scaled(MAX_WIDTH))
            .contains(&Menu::new().item("Uzun bir komut adı", 1_u8).width())
    );
}

#[cfg(feature = "snapshot")]
/// A long menu is one column (docs/adr/9391) with one laid-out row per item, so the row under the pointer is the row
/// drawn there, under its search row too.
#[test]
fn a_long_menus_rows_line_up_with_its_items() {
    use crate::snapshot::Snapshot;
    use iced::advanced::layout::{Layout, Limits};
    use iced::advanced::widget::Tree;

    let section = |menu: Menu<u8>, title: &str, from: u8, count: u8| {
        (from..from + count).fold(menu.separator().header(title), |m, i| {
            m.item(format!("Komut {i}"), i)
        })
    };
    let menu = section(Menu::new(), "Proje", 1, 6);
    let menu = section(menu, "Program", 7, 4);
    let menu = section(menu, "Modüller", 11, 3);
    let menu = section(menu, "Görünüm", 14, 1).trimmed();
    assert!(menu.is_long());

    let snapshot = Snapshot::new(Size::new(800.0, 900.0)).expect("a renderer");
    let mut element = panel(
        &menu,
        None,
        style::container::popover_flat,
        Some(Query::default()),
    );
    let mut tree = Tree::new(&element);
    let node = element.as_widget_mut().layout(
        &mut tree,
        snapshot.renderer(),
        &Limits::new(Size::ZERO, Size::new(800.0, 2000.0)),
    );
    let layout = Layout::new(&node);
    let laid: Vec<Rectangle> = rows(layout).map(|row| row.bounds()).collect();
    assert_eq!(laid.len(), menu.items.len());
    assert_eq!(node.size().width, menu.width(), "one column");
    for (index, (row, item)) in laid.iter().zip(&menu.items).enumerate() {
        assert!(
            (row.x - laid[0].x).abs() < 0.5,
            "row {index} in the one column"
        );
        if matches!(item, Item::Command(_)) {
            assert_eq!(row.height, item_height(), "row {index} is a command's");
            assert_eq!(row_at(layout, row.center()), Some(index));
        }
    }
}

/// Only a long list opened from a button has a search row; a right-click menu never, however long (docs/adr/9391).
#[test]
fn only_a_long_list_opened_from_a_button_searches() {
    let long = (1..=20_u8)
        .fold(Menu::new().header("Araç"), |m, i| {
            m.item(format!("Komut {i}"), i)
        })
        .trimmed();
    let short = Menu::new().item("Çizgi", 1_u8);
    assert!(searchable(Trigger::Primary, &long));
    assert!(!searchable(Trigger::Secondary, &long));
    assert!(!searchable(Trigger::Primary, &short));
}

/// A row's marks are found by where they stand, each sends its own; the label's side of the row is the command's.
#[test]
fn a_rows_marks_are_buttons_of_their_own() {
    let menu = Menu::new()
        .item("Duvar", 1_u8)
        .mark(Icon::Eye, true, 2_u8)
        .mark(Icon::Lock, false, None)
        .item("Kapı", 3_u8);
    assert_eq!(menu.marks(), 2);
    let at = |place: f32| menu.mark_at(0, MARKS_LEFT + MARK_WIDTH * place);
    assert_eq!(at(0.5), Some(Some(2)));
    assert_eq!(at(1.5), Some(None), "shown, but not to be pressed");
    assert_eq!(at(2.5), None, "the label");
    assert_eq!(menu.mark_at(0, 4.0), None, "the check's column");
    assert_eq!(
        menu.mark_at(1, MARKS_LEFT + 1.0),
        None,
        "no marks of its own"
    );
    let plain = Menu::new().item("Duvar ile kapının arasındaki boşluk", 1_u8);
    let marked = plain.clone().mark(Icon::Eye, true, 2_u8);
    assert!(marked.width() > plain.width());
}

/// With real clicks: a mark's click sends its message and leaves the menu open, the label's runs the command.
#[cfg(feature = "snapshot")]
#[test]
fn a_marks_click_leaves_the_menu_open() {
    use crate::snapshot::{Input, Snapshot};
    fn view(_: &Vec<u8>) -> Element<'_, u8> {
        MenuButton::new(
            container(label::body("Katman")).height(20).width(60),
            || {
                (0..8_u8).fold(Menu::new(), |menu, i| {
                    menu.item("Duvar", i).mark(Icon::Eye, true, i + 100)
                })
            },
        )
        .into()
    }
    let mut snapshot = Snapshot::new(Size::new(400.0, 300.0)).expect("a renderer");
    let mut sent: Vec<u8> = Vec::new();
    let mut update = |sent: &mut Vec<u8>, message| sent.push(message);
    snapshot.input(
        &mut sent,
        view,
        &mut update,
        Input::Click(Point::new(20.0, 10.0)),
    );
    // Within the eye's column whether the menu starts at the button's left or at the window's margin.
    let eye = Point::new(
        PADDING + MARKS_LEFT + MARK_WIDTH / 2.0 + MARGIN / 2.0,
        120.0,
    );
    snapshot.input(&mut sent, view, &mut update, Input::Click(eye));
    snapshot.input(&mut sent, view, &mut update, Input::Click(eye));
    assert_eq!(sent.len(), 2, "open after the first: {sent:?}");
    assert!(sent[0] >= 100 && sent[0] == sent[1], "{sent:?}");
    let name = Point::new(120.0, 120.0);
    snapshot.input(&mut sent, view, &mut update, Input::Click(name));
    snapshot.input(&mut sent, view, &mut update, Input::Click(name));
    assert_eq!(sent.len(), 3, "closed by the command: {sent:?}");
    assert_eq!(sent[2] + 100, sent[0], "the same row's command");
}
