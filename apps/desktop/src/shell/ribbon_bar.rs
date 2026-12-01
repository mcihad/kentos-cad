//! The ribbon's quick access bar, right-click menus and split buttons'
//! choices on the desktop (docs/adr/0117, docs/specs/ribbon.md §2–§4): the
//! bar is the fixed three and what the user added, kept in the layout
//! (`ribbonQuickAccess`); a split button shows the entry last chosen from
//! its list (`ribbonSplits`). The rules are ribbon_plan.rs's and
//! layout_plan.rs's; here is what they do in the app and how their rows
//! become menus.

use std::time::Instant;

use iced::Task;
use kentos_ui::widget::Menu;

use crate::app::{App, Message};
use crate::catalog::{Entry, catalog};
use crate::layout_plan::{quick_access_of, split_choice_key, split_current};
use crate::ribbon_plan::{self as plan, Row, SplitEntry};

impl App {
    /// The quick access bar: the fixed three, then what the user added
    /// that this app has, in the order added. The layout is every program's
    /// (yerlesim.json): a command another module's program put there is not
    /// on this one's bar (docs/adr/0802), and comes back where it is offered.
    pub(crate) fn quick_bar(&self) -> Vec<String> {
        quick_access_of(&self.layout.quick_access(), |id| {
            catalog().get(id).is_some() && self.offers(id)
        })
    }

    /// A command put on the bar (at its end) or taken off; the fixed three
    /// stay, and a module's program
    /// puts on it only its own commands (docs/adr/0802).
    pub(crate) fn quick_access_changed(&mut self, id: &str, on: bool) {
        if catalog().quick().contains(&id) || (on && !self.offers(id)) {
            return;
        }
        let kept = plan::with_quick_access(&self.layout.quick_access(), id, on);
        self.layout.keep_quick_access(&kept, Instant::now());
    }

    /// A split shows its running tool, then returns to the saved choice when it exits.
    pub(crate) fn split_on_top<'e>(&self, key: &str, entries: &'e [Entry]) -> Option<&'e Entry> {
        let pairs: Vec<(&str, Option<&str>)> = entries.iter().map(|e| (e.id, e.option)).collect();
        let kept = entries.get(split_current(&pairs, self.layout.split_choice(key)))?;
        // A family member running shows itself on top, however it started (R from the keyboard while Düzgün çokgen was
        // last chosen, UR2-002): the face, the light and the tool at work agree. The kept choice comes back after.
        if self.session.is_running() {
            let active =
                |entry: &Entry| entry.id.strip_prefix("tool.") == Some(self.session.tool_id());
            if !active(kept)
                && let Some(entry) = entries.iter().find(|entry| active(entry))
            {
                return Some(entry);
            }
        }
        Some(kept)
    }

    /// An entry chosen from a split button's list: it goes on top (kept by
    /// the button's key) and runs, its method's option given as if typed.
    pub(crate) fn split_chosen(
        &mut self,
        key: &'static str,
        id: &'static str,
        option: Option<&'static str>,
        label: &'static str,
    ) -> Task<Message> {
        self.layout
            .keep_split_choice(key, split_choice_key(id, option), Instant::now());
        match option {
            Some(option) => self.run_method(id, option, label),
            None => self.run(id),
        }
    }
}

/// The plan's rows as a menu: a command's own row, or a quick access row
/// that puts its command on the bar or takes it off. `folded`: whether the
/// ribbon is folded (the fold's check).
pub(crate) fn rows_menu(rows: &[Row], folded: bool) -> Menu<Message> {
    rows.iter().fold(Menu::new(), |menu, row| match row {
        Row::Header(label) => menu.header(*label),
        Row::Separator => menu.separator(),
        Row::Command(id) => match catalog().get(id) {
            Some(command) => {
                let menu = menu.check(command.title, folded, Message::Run(command.id));
                match crate::keymap::first_key(command) {
                    Some(keys) => menu.shortcut(keys),
                    None => menu,
                }
            }
            None => menu,
        },
        Row::Quick(q) => {
            let title = catalog()
                .get(&q.command)
                .map_or(q.command.as_str(), |c| c.title);
            let label = q.label.unwrap_or(title);
            let run = (!q.disabled)
                .then_some(q.set)
                .flatten()
                .map(|on| Message::QuickAccess(q.command.clone(), on));
            let menu = match q.checked {
                Some(checked) => menu.check(label, checked, run),
                None => menu.item(label, run),
            };
            let menu = match q.icon {
                Some(icon) if q.checked.is_none() => menu.icon(crate::icons::from_web(Some(icon))),
                _ => menu,
            };
            match q.hint {
                Some(hint) => menu.hint(hint),
                None => menu,
            }
        }
    })
}

/// A catalog entry as the plan reads it.
pub(crate) fn split_entry(e: &Entry) -> SplitEntry<'static> {
    SplitEntry {
        command: e.id,
        option: e.option,
        title: e.title,
        label: e.label,
        description: e.description,
        icon: e.icon,
    }
}

/// A split button's list: a tool's methods under
/// its name, a family without a title; each row the entry's icon, words,
/// what it does and the command's shortcut. Choosing one keeps it on top
/// and runs it; a command not on the desktop is off.
/// A split button's list: its entries, each off as its command is (`off`, [`crate::app::App::rows_off`]), the reason
/// under the first that gives it.
pub(crate) fn split_list(
    key: &'static str,
    entries: &[Entry],
    off: &[Option<String>],
    current: Option<usize>,
) -> Menu<Message> {
    let plan_entries: Vec<SplitEntry> = entries.iter().map(split_entry).collect();
    let (header, rows) = plan::split_menu(&plan_entries);
    let menu = match header {
        Some(title) => Menu::new().header(title),
        None => Menu::new(),
    };
    let mut said = Vec::new();
    let mut group = None;
    entries
        .iter()
        .zip(rows)
        .enumerate()
        .fold(menu, |menu, (k, (entry, row))| {
            let Some(command) = catalog().get(entry.id) else {
                return menu;
            };
            // A section's title over its first row (a family's tool with its methods, G30-45).
            let menu = match entry.group.filter(|g| group != Some(*g)) {
                Some(title) => menu.separator().header(title),
                None => menu,
            };
            group = entry.group;
            let is_off = matches!(off.get(k), Some(Some(_)));
            let run = (command.standing == crate::catalog::Standing::Runs && !is_off).then_some(
                Message::SplitChosen {
                    key,
                    id: entry.id,
                    option: entry.option,
                    label: entry.label,
                },
            );
            // A method with its own drawing shows it (Ölçülendirme's kinds); else the command's.
            let icon = row
                .icon
                .map_or(command.icon, |name| crate::icons::from_web(Some(name)));
            let menu = match current {
                Some(index) => menu.radio(row.label, k == index, run),
                None => menu.item(row.label, run),
            }
            .icon(icon);
            let menu = match row.hint {
                Some(hint) => menu.hint(hint),
                None => menu,
            };
            // A long family's search finds a row by its own typed names and its command's (usage review G30-45).
            let menu = menu.keywords(entry.aliases.iter().chain(command.aliases).copied());
            // A shortcut starts its command as it is, so only the command's own row shows it: a method row is the command
            // with an option given (UR2-003: Shift+L beside Merkez and Eliptik yay started neither).
            let menu = match crate::keymap::first_key(command).filter(|_| entry.option.is_none()) {
                Some(keys) => menu.shortcut(keys),
                None => menu,
            };
            crate::view::row_off(menu, off.get(k), &mut said).0
        })
}

#[cfg(test)]
mod tests {
    use crate::app::Message;
    use crate::catalog::{Entry, Item, catalog};
    use crate::files_testing::{app_with_drawing, last_said};

    /// Daire's split button: its key and its methods, as the ribbon lists them.
    fn circle() -> (&'static str, Vec<Entry>) {
        catalog()
            .tabs()
            .flat_map(|t| t.panels.iter())
            .flat_map(|p| p.items.iter())
            .find_map(|item| match item {
                Item::Split { key, entries, .. }
                    if entries.first().is_some_and(|e| e.id == "tool.circle") =>
                {
                    Some((*key, entries.clone()))
                }
                _ => None,
            })
            .expect("Daire's split button")
    }

    /// UR-062: on a point layer the Daire family's list is off as its button is, row by row, the reason under the
    /// first row; back on a free layer the rows run again.
    #[test]
    fn a_familys_list_is_off_where_the_active_layer_does_not_hold_it() {
        let mut app = app_with_drawing();
        let (key, entries) = circle();
        let ids: Vec<&'static str> = entries.iter().map(|e| e.id).collect();
        assert!(app.rows_off(&ids).iter().all(Option::is_none));
        let doc = &mut app.document.as_mut().expect("a drawing").model;
        let active = doc.layers().active().to_owned();
        // The drawing's active layer holds points only (its objects fit or the type is refused).
        if doc
            .set_layer_geometry(
                &active,
                Some(kentos_commands::LayerGeometry::Point),
                "Katman türü",
            )
            .is_err()
        {
            app.new_typed_layer(kentos_commands::LayerGeometry::Point);
        }
        assert!(!app.available("tool.circle"));
        let off = app.rows_off(&ids);
        assert!(off.iter().all(Option::is_some), "{off:?}");
        let why = off[0].clone().unwrap_or_default();
        assert!(why.contains("nokta katmanı"), "{why}");
        let menu = format!("{:?}", super::split_list(key, &entries, &off, None));
        assert!(!menu.contains("SplitChosen"), "no row runs: {menu}");
        assert_eq!(
            menu.matches(why.as_str()).count(),
            1,
            "the reason once: {menu}"
        );
        // Düzgün çokgen, on Çizim's own list, is off too.
        assert!(!app.available("tool.regularPolygon"));
    }

    #[test]
    fn a_command_is_put_on_the_bar_and_taken_off_and_the_fixed_ones_stay() {
        // The fixed three the rules name are the web's, as the inventory writes them.
        assert_eq!(catalog().quick(), crate::layout_plan::QUICK_ACCESS);
        let mut app = app_with_drawing();
        assert_eq!(app.quick_bar(), ["file.save", "edit.undo", "edit.redo"]);
        let _ = app.update(Message::QuickAccess("view.zoomExtents".into(), true));
        let _ = app.update(Message::QuickAccess("tool.line".into(), true));
        assert_eq!(
            app.quick_bar(),
            [
                "file.save",
                "edit.undo",
                "edit.redo",
                "view.zoomExtents",
                "tool.line"
            ]
        );
        assert_eq!(
            app.layout.quick_access(),
            ["view.zoomExtents", "tool.line"],
            "kept in the layout"
        );
        assert!(app.layout.due().is_some(), "written a moment later");
        let _ = app.update(Message::QuickAccess("view.zoomExtents".into(), false));
        assert_eq!(app.layout.quick_access(), ["tool.line"]);
        // The fixed three are neither taken off nor added again.
        let _ = app.update(Message::QuickAccess("file.save".into(), false));
        let _ = app.update(Message::QuickAccess("edit.undo".into(), true));
        assert_eq!(
            app.quick_bar(),
            ["file.save", "edit.undo", "edit.redo", "tool.line"]
        );
    }

    #[test]
    fn a_split_choice_goes_on_top_is_kept_and_runs_with_its_option() {
        let mut app = app_with_drawing();
        let (key, entries) = circle();
        assert_eq!(key, "circle", "the web's key: the tool with methods");
        assert_eq!(
            app.split_on_top(key, &entries).map(|e| e.label),
            Some("Merkez, yarıçap")
        );
        let _ = app.update(Message::SplitChosen {
            key,
            id: "tool.circle",
            option: Some("3N"),
            label: "3 nokta",
        });
        assert_eq!(app.layout.split_choice(key), Some("tool.circle|3N"));
        assert_eq!(
            app.split_on_top(key, &entries).map(|e| e.label),
            Some("3 nokta")
        );
        assert!(app.session.is_running(), "the tool runs");
        assert_eq!(app.session.tool_id(), "circle");
        let prompt = app.session.prompt().text();
        assert!(
            prompt.starts_with("Daire: ilk noktayı belirtin"),
            "{prompt}"
        );
    }

    #[test]
    fn architecture_split_follows_the_tool_started_from_the_command_line() {
        let mut app = app_with_drawing();
        crate::files_testing::make_cad(&mut app);
        app.program = Some(kentos_launch::Module::Architecture);
        let entries = catalog()
            .tabs_in(kentos_commands::Workspace::Cad)
            .flat_map(|tab| &tab.panels)
            .flat_map(|panel| &panel.items)
            .find_map(|item| match item {
                Item::Split {
                    key: "archStairs",
                    entries,
                    ..
                } => Some(entries),
                _ => None,
            })
            .unwrap();
        let _ = app.split_chosen("archStairs", "tool.stairCurved", None, "Döner merdiven");
        let _ = app.run("tool.ramp");
        assert_eq!(
            app.split_on_top("archStairs", entries).unwrap().id,
            "tool.ramp"
        );
        app.session.exit();
        assert_eq!(
            app.split_on_top("archStairs", entries).unwrap().id,
            "tool.stairCurved"
        );
    }

    /// UR2-002: Düzgün çokgen last chosen from the list, then R from the keyboard: the face shows Dikdörtgen while it
    /// runs, as the prompt and the drawing do; Düzgün çokgen comes back after.
    #[test]
    fn a_split_follows_its_tool_started_from_the_keyboard() {
        let mut app = app_with_drawing();
        crate::files_testing::make_cad(&mut app);
        let (tab, key, entries) = catalog()
            .tabs_in(kentos_commands::Workspace::Cad)
            .flat_map(|tab| tab.panels.iter().map(move |panel| (tab, panel)))
            .flat_map(|(tab, panel)| panel.items.iter().map(move |item| (tab, item)))
            .find_map(|(tab, item)| match item {
                Item::Split { key, entries, .. }
                    if entries.iter().any(|e| e.id == "tool.regularPolygon") =>
                {
                    Some((tab.id, *key, entries))
                }
                _ => None,
            })
            .expect("the shapes' split");
        let _ = app.update(Message::RibbonTab(tab));
        let _ = app.split_chosen(
            key,
            "tool.regularPolygon",
            Some("İÇ"),
            "Düzgün çokgen, çember içinde",
        );
        app.session.exit();
        assert_eq!(
            app.split_on_top(key, entries).unwrap().id,
            "tool.regularPolygon"
        );
        let _ = app.run("tool.rectangle");
        assert_eq!(app.session.tool_id(), "rectangle");
        assert_eq!(app.split_on_top(key, entries).unwrap().id, "tool.rectangle");
        if std::env::var_os("KENTOS_SHOTS").is_some() {
            let mut snapshot = kentos_ui::snapshot::Snapshot::new(iced::Size::new(1440.0, 900.0))
                .expect("a renderer");
            let mut update = |app: &mut crate::app::App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(&mut app, crate::app::App::view, &mut update);
            crate::files_testing::evidence(&mut snapshot, &app, "ur2-002", "r-dikdortgen");
        }
        app.session.exit();
        assert_eq!(
            app.split_on_top(key, entries).unwrap().id,
            "tool.regularPolygon"
        );
    }

    /// UR2-003: a shortcut is shown once in a family's list, beside the command it starts as it is; a method row
    /// (the command with an option given) shows none.
    #[test]
    fn a_shortcut_is_shown_only_beside_the_command_it_starts() {
        let (mut checked, mut seen) = (0, 0);
        for tab in catalog().tabs() {
            for item in tab.panels.iter().flat_map(|p| p.items.iter()) {
                let Item::Split { key, entries, .. } = item else {
                    continue;
                };
                let off = vec![None; entries.len()];
                let menu = format!("{:?}", super::split_list(key, entries, &off, None));
                for entry in entries.iter() {
                    let Some(keys) = catalog().get(entry.id).and_then(|c| c.shortcuts.first())
                    else {
                        continue;
                    };
                    let plain = entries
                        .iter()
                        .filter(|e| e.id == entry.id && e.option.is_none())
                        .count();
                    // The row's shortcut field (its typed names for the search carry the same letters).
                    let shown = menu.matches(&format!("shortcut: Some({keys:?})")).count();
                    assert!(
                        shown <= plain,
                        "{key}: {keys} shown {shown} times for {plain} plain rows: {menu}"
                    );
                    checked += 1;
                    seen += usize::from(shown > 0);
                }
            }
        }
        assert!(
            checked > 10 && seen > 3,
            "the families with shortcuts were looked at ({checked}, {seen} shown)"
        );
        if std::env::var_os("KENTOS_SHOTS").is_none() {
            return;
        }
        // The two lists of the report, open on Giriş.
        use kentos_ui::snapshot::{Input, Snapshot};
        for (face, name) in [("Elips", "elips"), ("Dikdörtgen", "dikdortgen")] {
            let mut app = app_with_drawing();
            crate::files_testing::make_cad(&mut app);
            let _ = app.update(Message::RibbonTab("home"));
            let mut snapshot = Snapshot::new(iced::Size::new(1440.0, 900.0)).expect("a renderer");
            let mut update = |app: &mut crate::app::App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(&mut app, crate::app::App::view, &mut update);
            let at = crate::files_testing::find_text(&mut snapshot, &app, face)
                .expect("the split's face");
            let arrow = iced::Point::new(at.x + at.width + 16.0, at.center_y());
            snapshot.input(
                &mut app,
                crate::app::App::view,
                &mut update,
                Input::Click(arrow),
            );
            crate::files_testing::evidence(&mut snapshot, &app, "ur2-003", name);
        }
    }

    /// UR2-004 and the usage review's G30-46: at one window width, Düzgün çokgen chosen from Dikdörtgen's list leaves
    /// the face saying Dikdörtgen (the member is its tip's and its icon's), so no button moves: neither Çizim's large
    /// tools nor the family's own face.
    #[test]
    fn choosing_a_method_leaves_the_main_tools_in_place() {
        use kentos_ui::snapshot::Snapshot;
        use kentos_ui::theme::typography::{self, Typography};

        // The words measured in the interface's own typefaces at the default size, as other tests change it.
        let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
        typography::set(Typography::DEFAULT);
        typography::load();
        let places = |choose: bool| {
            let mut app = app_with_drawing();
            crate::files_testing::make_cad(&mut app);
            let _ = app.update(Message::RibbonTab("home"));
            let size = iced::Size::new(1440.0, 860.0);
            let _ = app.update(Message::WindowResized(size));
            if choose {
                let key = catalog()
                    .tabs()
                    .flat_map(|t| t.panels.iter())
                    .flat_map(|p| p.items.iter())
                    .find_map(|item| match item {
                        Item::Split { key, entries, .. }
                            if entries.iter().any(|e| e.id == "tool.regularPolygon") =>
                        {
                            Some(*key)
                        }
                        _ => None,
                    })
                    .expect("the shapes' split");
                let _ = app.split_chosen(
                    key,
                    "tool.regularPolygon",
                    Some("İÇ"),
                    "Düzgün çokgen, çember içinde",
                );
                app.session.exit();
            }
            let mut snapshot: Snapshot = crate::files_testing::offscreen(size);
            let mut update = |app: &mut crate::app::App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(&mut app, crate::app::App::view, &mut update);
            if choose {
                crate::files_testing::evidence(&mut snapshot, &app, "ur2-004", "cokgen-secili");
            } else {
                crate::files_testing::evidence(&mut snapshot, &app, "ur2-004", "acilis");
            }
            let member =
                crate::files_testing::find_text(&mut snapshot, &app, "Düzgün çokgen").is_some();
            let places = ["Çizgi", "Çoklu çizgi", "Nokta", "Dikdörtgen", "Elips"].map(|caption| {
                crate::files_testing::find_text(&mut snapshot, &app, caption)
                    .map(|r| (r.x, r.y, r.width))
            });
            (member, places)
        };
        let ((member_before, before), (member_after, after)) = (places(false), places(true));
        assert!(before.iter().all(Option::is_some), "{before:?}");
        // The face keeps the family's name (usage review G30-46): the member chosen is its tip's and its icon's.
        assert!(!member_before && !member_after, "the face says Dikdörtgen");
        assert_eq!(
            before, after,
            "Çizim's tools and the family's own face stay where they were"
        );
    }

    #[test]
    fn a_method_the_tool_does_not_take_is_said_in_the_log() {
        let mut app = app_with_drawing();
        let _ = app.update(Message::SplitChosen {
            key: "circle",
            id: "tool.circle",
            option: Some("KTT"),
            label: "Kayıp teğet",
        });
        assert_eq!(last_said(&app), "“Daire: Kayıp teğet” şu an başlatılamadı.");
        assert_eq!(app.layout.split_choice("circle"), Some("tool.circle|KTT"));
    }
}

/// The ribbon's bar, menus and split lists, in `.run/shots/serit-*`:
///
/// ```text
/// cargo test -p kentos-desktop ribbon_bar::screens -- --ignored --nocapture
/// ```
#[cfg(test)]
mod screens {
    use iced::{Point, Size, mouse};
    use kentos_ui::snapshot::Snapshot;

    use crate::app::{App, Message};
    use crate::files_testing::{app_with_drawing, find_text};

    fn press(snapshot: &mut Snapshot, app: &mut App, at: Point, button: mouse::Button) {
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        snapshot.step(
            app,
            App::view,
            &mut update,
            &[
                iced::Event::Mouse(mouse::Event::CursorMoved { position: at }),
                iced::Event::Mouse(mouse::Event::ButtonPressed(button)),
                iced::Event::Mouse(mouse::Event::ButtonReleased(button)),
            ],
        );
        snapshot.settle(app, App::view, &mut update);
    }

    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn screens() {
        let only = std::env::var("KENTOS_SHOTS_ONLY").ok();
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
        std::fs::create_dir_all(&out).expect("a folder for the pictures");
        let scenes = [
            "cubuk-menusu",
            "sag-ekle",
            "sag-kaldir",
            "sag-sabit",
            "sag-baska",
            "yontemler",
            "aile",
        ];
        for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
            for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
                for scene in scenes {
                    if only
                        .as_ref()
                        .is_some_and(|o| !o.split(',').any(|s| s == scene))
                    {
                        continue;
                    }
                    let mut app = app_with_drawing();
                    let _ = app
                        .settings
                        .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
                    app.apply_settings();
                    let _ = app.update(Message::WindowResized(Size::new(width, height)));
                    // As on the web's pictures: Tümünü göster and Çizgi on the bar.
                    let _ = app.update(Message::QuickAccess("view.zoomExtents".into(), true));
                    let _ = app.update(Message::QuickAccess("tool.line".into(), true));
                    let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
                    let mut update = |app: &mut App, message| {
                        let _ = app.update(message);
                    };
                    snapshot.settle(&mut app, App::view, &mut update);
                    let first_tab = find_text(&mut snapshot, &app, "Dosya").expect("the tabs");
                    let row = first_tab.center_y();
                    // Where the bar's buttons are, from the ribbon's own spacing: the
                    // first tab's padding (14), the bar's (8), its divider and gap (1 + 6),
                    // the ▾ (17 wide) and the buttons (24 wide, 1 apart).
                    let tab_left = first_tab.x - 14.0;
                    let more_left = tab_left - 8.0 - 1.0 - 6.0 - 17.0;
                    match scene {
                        "cubuk-menusu" => press(
                            &mut snapshot,
                            &mut app,
                            Point::new(more_left + 8.5, row),
                            mouse::Button::Left,
                        ),
                        // Kaydet, the first of five on the bar: fixed.
                        "sag-sabit" => press(
                            &mut snapshot,
                            &mut app,
                            Point::new(more_left - 5.0 * 25.0 + 12.0, row),
                            mouse::Button::Right,
                        ),
                        "sag-baska" => {
                            let tab = find_text(&mut snapshot, &app, "Çizim").expect("Çizim");
                            press(&mut snapshot, &mut app, tab.center(), mouse::Button::Right);
                        }
                        _ => {
                            let caption = match scene {
                                "sag-ekle" => "Kapalı alan",
                                "sag-kaldir" => "Çizgi",
                                "yontemler" => "Daire",
                                _ => "Dikdörtgen",
                            };
                            let at = find_text(&mut snapshot, &app, caption).expect(caption);
                            match scene {
                                "sag-ekle" | "sag-kaldir" => {
                                    press(
                                        &mut snapshot,
                                        &mut app,
                                        at.center(),
                                        mouse::Button::Right,
                                    );
                                }
                                // A large split's label opens its list.
                                "yontemler" => {
                                    press(
                                        &mut snapshot,
                                        &mut app,
                                        at.center(),
                                        mouse::Button::Left,
                                    );
                                }
                                // A small split's arrow is right of its label.
                                _ => {
                                    let arrow = Point::new(at.x + at.width + 10.0, at.center_y());
                                    press(&mut snapshot, &mut app, arrow, mouse::Button::Left);
                                }
                            }
                        }
                    }
                    let file = out.join(format!("serit-{scene}-{width}x{height}{suffix}.png"));
                    snapshot
                        .render(app.view(), &app.theme())
                        .save(&file)
                        .expect("writes the picture");
                    println!("{}", file.display());
                }
            }
        }
    }

    /// UR-062's pictures: the Daire list opened on a point layer, its rows off and the reason under the first,
    /// `.run/gui-evidence/kullanim-062/`.
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn point_layer_screens() {
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../.run/gui-evidence/kullanim-062");
        std::fs::create_dir_all(&out).expect("a folder");
        for (mode, width, height) in [("light", 1440.0, 900.0), ("dark", 1100.0, 760.0)] {
            let mut app = app_with_drawing();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
            app.apply_settings();
            let _ = app.update(Message::WindowResized(Size::new(width, height)));
            app.new_typed_layer(kentos_commands::LayerGeometry::Point);
            // The tab that holds Daire in this drawing's mode.
            let tab = app
                .ribbon_tabs()
                .find(|t| {
                    t.panels.iter().flat_map(|p| p.items.iter()).any(|i| {
                        matches!(i, crate::catalog::Item::Split { entries, .. } if entries.first().is_some_and(|e| e.id == "tool.circle"))
                    })
                })
                .map(|t| t.id)
                .expect("a tab with Daire");
            let _ = app.update(Message::RibbonTab(tab));
            let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let at = find_text(&mut snapshot, &app, "Daire").expect("Daire");
            press(&mut snapshot, &mut app, at.center(), mouse::Button::Left);
            let file = out.join(format!("daire-listesi-nokta-katmani-{mode}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        }
    }
}
