//! Commands of the web's Görünüm and Araçlar menus that arrange the window
//! (app/commands.ts): the side panels (F4), full screen and the command
//! search (Alt+Q). Koordinat sistemi… is
//! Proje ayarları on its page (project/).

use iced::Task;
use iced::window;
use kentos_ui::widget::docking::Side;

use crate::app::{App, Message, Panel};

/// The web command ids this module runs.
pub const COMMANDS: [&str; 7] = [
    "view.rightPanel",
    "view.assistant",
    "view.properties",
    "view.layers",
    "view.fullscreen",
    "view.commandSearch",
    "view.regen",
];
/// Their rows: this file's dispatcher takes each (command_rows.rs).
pub(crate) static ROWS: [crate::command_rows::CommandRow; COMMANDS.len()] =
    crate::command_rows::all_saying(
        &COMMANDS,
        |app, id| app.view_command(id),
        crate::command_rows::ListSays {
            enabled: crate::command_rows::Says::Nothing,
            checked: crate::command_rows::Says::Asks(|app, id| match id {
                "view.rightPanel" => Some(app.right_panel_shown()),
                "view.fullscreen" => Some(app.fullscreen),
                _ => None,
            }),
            why: None,
        },
    );

/// The side panels F4 hides and shows together.
const SIDE_PANELS: [Panel; Panel::ALL.len()] = Panel::ALL;

impl App {
    pub(crate) fn view_command(&mut self, id: &'static str) -> Task<Message> {
        match id {
            "view.rightPanel" => self.toggle_right_panel(),
            // Asistan (docs/adr/8056 §4): its tab in front, the side panels shown; the composer takes the keyboard.
            "view.assistant" => return self.show_assistant(),
            "view.properties" => self.docks.show(Panel::Properties, Side::Right),
            "view.layers" => self.docks.show(Panel::Layers, Side::Right),
            "view.fullscreen" => return self.toggle_fullscreen(),
            // Komut ara in the tab row takes the keyboard (ribbon_search.rs).
            "view.commandSearch" => return self.search_focus(),
            // The drawing area is drawn anew after every change: the name a CAD user types by habit says so.
            "view.regen" => self
                .output("Çizim her değişiklikte kendiliğinden yeniden çizilir; ekran günceldir."),
            _ => self.no_handler(id),
        }
        Task::none()
    }

    /// `view.rightPanel` (F4): the layers and properties panels go away
    /// together and come back as they were: their sides, tabs, sizes and
    /// floating windows.
    pub fn toggle_right_panel(&mut self) {
        // Katman paneli (UR-019): open with another tab in front (Bloklar, İşlemler…), it brings the layer list forward
        // where it is docked rather than closing; with the list in front it closes as before.
        if self.right_panel_shown() && self.layers_hidden_by_another() {
            if !self.docks.contains(Panel::Layers) {
                self.docks.show(Panel::Layers, Side::Right);
            }
            self.docks
                .update(kentos_ui::widget::docking::Event::Selected(Panel::Layers));
            return;
        }
        if self.right_panel_shown() {
            self.hidden_docks = Some(self.docks.clone());
            for panel in SIDE_PANELS {
                self.docks.close(panel);
            }
        } else {
            match self.hidden_docks.take() {
                // As it was, the layer list in front (UR-019).
                Some(docks) => {
                    self.docks = docks;
                    if self.layers_hidden_by_another() {
                        self.docks
                            .update(kentos_ui::widget::docking::Event::Selected(Panel::Layers));
                    }
                }
                // Folded to their titles: opened where they are; Katmanlar in front of its slot, as at start.
                None => {
                    for panel in SIDE_PANELS {
                        self.docks.show(panel, Side::Right);
                    }
                    self.docks
                        .update(kentos_ui::widget::docking::Event::Selected(Panel::Layers));
                }
            }
        }
    }

    /// Whether the layer list's stack has another panel than the pair (Katmanlar, Öznitelikler) in front: Bloklar,
    /// İşlemler… (UR-019).
    fn layers_hidden_by_another(&self) -> bool {
        use kentos_ui::widget::docking::Slot;
        match self.docks.slot(Panel::Layers) {
            Some(Slot::Docked(side, i)) => self
                .docks
                .stacks(side)
                .get(i)
                .and_then(|s| s.active())
                .is_some_and(|front| !matches!(front, Panel::Layers | Panel::Properties)),
            _ => false,
        }
    }

    /// Whether either side panel is on screen (the command's check mark).
    pub fn right_panel_shown(&self) -> bool {
        SIDE_PANELS.iter().any(|p| self.docks.is_shown(*p))
    }

    /// `view.fullscreen`: the window over the whole screen, or back.
    pub(crate) fn toggle_fullscreen(&mut self) -> Task<Message> {
        self.fullscreen = !self.fullscreen;
        let mode = if self.fullscreen {
            window::Mode::Fullscreen
        } else {
            window::Mode::Windowed
        };
        // The main window's, not the latest window's: a tool in a window of its own opens after it (docs/adr/8060).
        match self.windows.main() {
            Some(main) => window::set_mode(main, mode),
            None => window::latest().and_then(move |id| window::set_mode(id, mode)),
        }
    }
}

#[cfg(test)]
mod tests {
    use kentos_ui::widget::docking::Side;

    use crate::app::{App, Dialog, Message, Panel};
    use crate::files_testing::app_with_drawing;

    fn run(app: &mut App, id: &'static str) {
        let _ = app.update(Message::Run(id));
    }

    /// The ribbon's ? is the web's Yardım menu, from the inventory (docs/adr/0064).
    #[test]
    fn the_ribbons_help_menu_is_the_webs() {
        assert_eq!(
            crate::catalog::catalog().menu("help"),
            [
                vec!["view.commandSearch", "help.shortcuts"],
                vec!["help.about"]
            ]
        );
    }

    /// UR-019: Katman paneli with Bloklar in front of the layers' stack brings the layer list forward instead of
    /// closing; with the list in front it closes, and opened again the list is in front.
    #[test]
    fn the_layer_panel_button_brings_the_layer_list_forward() {
        let mut app = app_with_drawing();
        if !app.docks.contains(Panel::Blocks) {
            app.docks.show(Panel::Blocks, Side::Right);
        }
        app.docks
            .update(kentos_ui::widget::docking::Event::Selected(Panel::Blocks));
        assert!(app.docks.is_shown(Panel::Blocks) && !app.docks.is_shown(Panel::Layers));
        run(&mut app, "view.rightPanel");
        assert!(app.docks.is_shown(Panel::Layers), "the list in front");
        assert!(app.right_panel_shown(), "not closed");
        run(&mut app, "view.rightPanel");
        assert!(!app.right_panel_shown(), "with the list in front it closes");
        run(&mut app, "view.rightPanel");
        assert!(
            app.docks.is_shown(Panel::Layers),
            "opened again with the list in front"
        );
    }

    /// UR-019's pictures (`.run/gui-evidence/kullanim-UR-019/`): Bloklar in front, then Katman paneli pressed.
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn layer_panel_screens() {
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../.run/gui-evidence/kullanim-UR-019");
        std::fs::create_dir_all(&out).expect("a folder");
        for (theme, name) in [("light", "acik"), ("dark", "koyu")] {
            let mut app = app_with_drawing();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            if !app.docks.contains(Panel::Blocks) {
                app.docks.show(Panel::Blocks, Side::Right);
            }
            app.docks
                .update(kentos_ui::widget::docking::Event::Selected(Panel::Blocks));
            let mut snapshot = kentos_ui::snapshot::Snapshot::new(iced::Size::new(1440.0, 900.0))
                .expect("a renderer");
            let mut update = |app: &mut App, m: Message| {
                let _ = app.update(m);
            };
            for step in ["once", "sonra"] {
                if step == "sonra" {
                    run(&mut app, "view.rightPanel");
                }
                snapshot.settle(&mut app, App::view, &mut update);
                let file = out.join(format!("katman-paneli-{step}-{name}.png"));
                snapshot
                    .render(app.view(), &app.theme())
                    .save(&file)
                    .expect("writes");
                println!("{}", file.display());
            }
        }
    }

    #[test]
    fn f4_closes_and_opens_both_side_panels() {
        let mut app = app_with_drawing();
        assert!(app.right_panel_shown());
        run(&mut app, "view.rightPanel");
        assert!(!app.docks.is_shown(Panel::Layers) && !app.docks.is_shown(Panel::Properties));
        assert_eq!(app.checked("view.rightPanel"), Some(false));
        run(&mut app, "view.rightPanel");
        assert!(app.docks.is_shown(Panel::Layers) && app.docks.is_shown(Panel::Properties));
        assert_eq!(app.checked("view.rightPanel"), Some(true));
    }

    #[test]
    fn full_screen_is_a_toggle_and_esc_leaves_it_when_nothing_else_takes_it() {
        let mut app = app_with_drawing();
        run(&mut app, "view.fullscreen");
        assert!(app.fullscreen);
        assert_eq!(app.checked("view.fullscreen"), Some(true));
        // Esc with nothing running and nothing selected leaves full screen.
        run(&mut app, "tool.cancel");
        assert!(!app.fullscreen);
        // With a selection, Esc clears it first.
        run(&mut app, "view.fullscreen");
        run(&mut app, "edit.selectAll");
        run(&mut app, "tool.cancel");
        assert!(app.fullscreen && app.selection.is_empty());
    }

    #[test]
    fn f4_brings_the_panels_back_as_they_were() {
        use kentos_ui::widget::docking::{Event, Target};
        let mut app = app_with_drawing();
        // Properties as a tab beside Layers, the area wider.
        let slot = app.docks.slot(Panel::Layers).expect("docked");
        let _ = app.update(Message::Dock(Event::Moved(
            Panel::Properties,
            Target::Tab(slot, 1),
        )));
        let _ = app.update(Message::Dock(Event::Resized(Side::Right, 400.0)));
        let before = app.docks.clone();
        run(&mut app, "view.rightPanel");
        run(&mut app, "view.rightPanel");
        assert_eq!(app.docks, before);
    }

    #[test]
    fn koordinat_sistemi_opens_the_project_settings() {
        let mut app = app_with_drawing();
        run(&mut app, "crs.set");
        assert_eq!(
            app.dialog,
            Some(Dialog::Own(crate::dialogs::Shown(&crate::project::PROJECT)))
        );
    }
}

#[cfg(test)]
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use iced::futures::StreamExt as _;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
        for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
            for name in [
                "odak",
                "komut-ara",
                "koordinat-sistemi",
                "yardim",
                "hakkinda",
            ] {
                let mut app = crate::files_testing::app_with_drawing();
                let _ = app
                    .settings
                    .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
                app.apply_settings();
                let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
                let mut update = |app: &mut App, message| {
                    let _ = app.update(message);
                };
                snapshot.settle(&mut app, App::view, &mut update);
                let task = match name {
                    // F4 and full screen: the drawing alone under the ribbon.
                    "odak" => {
                        app.tab = "view";
                        let _ = app.update(Message::Run("view.rightPanel"));
                        app.fullscreen = true;
                        Task::none()
                    }
                    "komut-ara" => app.update(Message::Run("view.commandSearch")),
                    "koordinat-sistemi" => app.update(Message::Run("crs.set")),
                    "hakkinda" => app.update(Message::Run("help.about")),
                    // An unsaved change (the accent dot before the name), and Yardım open.
                    "yardim" => {
                        let _ = app.update(Message::Cad(crate::cad::Event::Properties(
                            crate::properties::Event::Color(
                                vec![kentos_domain::Slot(1)],
                                Some("#E5484D".into()),
                            ),
                        )));
                        snapshot.settle(&mut app, App::view, &mut update);
                        snapshot.input(
                            &mut app,
                            App::view,
                            &mut update,
                            kentos_ui::snapshot::Input::Click(iced::Point::new(
                                width - HELP_X,
                                19.0,
                            )),
                        );
                        Task::none()
                    }
                    _ => Task::none(),
                };
                // The command list opens by a widget operation, as the runtime runs it.
                if let Some(mut stream) = iced_runtime::task::into_stream(task) {
                    while let Some(action) = iced::futures::executor::block_on(stream.next()) {
                        if let iced_runtime::Action::Widget(operation) = action {
                            snapshot.operate(app.view(), operation);
                        }
                    }
                }
                snapshot.settle(&mut app, App::view, &mut update);
                let file = out.join(format!("gorunum-{name}-{width}x{height}{suffix}.png"));
                snapshot
                    .render(app.view(), &app.theme())
                    .save(&file)
                    .expect("writes the picture");
                println!("{}", file.display());
            }
        }
    }
}

/// The ribbon's ? from the window's right edge (read off the pictures).
#[cfg(test)]
const HELP_X: f32 = 45.0;
