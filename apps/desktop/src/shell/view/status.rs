//! The command line with the running command's step and options, and the status bar: its narrow-window
//! steps, drafting aids, the Çakışma menu, the cursor's coordinates and the engine's tip.

use iced::widget::space;
use kentos_ui::icon::icon;

use super::*;

/// The space in front, as the status bar and the sheets' say it.
const MODEL: &str = "MODEL";
/// The status bar's ☰.
const CUSTOMIZE: &str = "<path d=\"M4 6h12M4 10h12M4 14h12\"/>";
/// The aids with a list of their own under a ▾.
const LISTED_AIDS: [&str; 3] = ["edit.selectFilter", "draft.snap", "draft.polar"];
/// The angles polar tracking holds to, as the settings offer them.
const POLAR_STEPS: [u16; 4] = [90, 45, 30, 15];

impl App {
    /// The command line: one row, the history is the
    /// bottom panel's (bottom.rs); its Geçmiş button opens and closes the panel.
    /// Built at its own width: options it has no room for go into its “Diğer”
    /// chip.
    pub(crate) fn command_line(&self) -> Element<'_, Message> {
        let line = container(iced::widget::responsive(move |size| {
            self.command_line_at(size.width)
        }))
        .height(kentos_ui::widget::command_line::height(0, false));
        #[cfg(target_os = "macos")]
        let line = line.id(crate::accessibility::COMMAND_LINE);
        line.into()
    }

    pub(super) fn command_line_at(&self, width: f32) -> Element<'_, Message> {
        let line = CommandLine::new(&self.typed, &self.command_input).id(COMMAND_INPUT);
        // A running command's step already says what to type; a hint (the
        // widget's own “Komut yazın” too) would repeat it and, in a narrow
        // window, be cut at the field's edge.
        let line = line.placeholder(if self.session.takes_text() {
            ""
        } else {
            "Komut ya da koordinat yazın; Enter ya da Boşluk onaylar"
        });
        // Every command; none is suggested while one runs: what is typed is
        // the running command's (line_commands).
        // The catalog's commands, then the user's models (borrowed from the library).
        let commands: Vec<LineCommand<'_>> = all_line_commands()
            .map(|(id, line)| crate::module_names::names().line(id, line))
            .collect::<Vec<_>>();
        let line = line
            .commands(commands)
            .suggest_commands(!self.session.takes_text());
        let open = self.command_expanded;
        let line = line
            .prompt(self.line_prompt().map(|prompt| prompt.fit(width)))
            .on_input(Message::CommandInput)
            .on_submit(Message::CommandSubmitted)
            .on_run(Message::CommandRun);
        // As in the classic CAD programs, Space is a second Enter, except where the step asks for words (a
        // style's name, docs/adr/0183 §4); Esc clears what is typed, then on an empty line ends
        // the command (ADR 0018).
        let line = if self.session.takes_words() {
            line
        } else {
            line.space_submits()
        };
        line.exact(self.typed_exactly())
            .escape_clears()
            .on_cancel(Message::CommandCancelled)
            .on_focus(Message::CommandFocus)
            // Geçmiş opens the panel on Komut geçmişi, or closes it (UR2-006: it opened Noktalar when left there).
            .expanded(open, |_| Message::CommandHistoryShown)
            .lines(0)
            .into()
    }

    /// The running command's step and options, as buttons (the web's
    /// CommandLine.setPrompt); the command line suggests the options too.
    pub(crate) fn line_prompt(&self) -> Option<LinePrompt<'_, Message>> {
        // A running command's step, or a grip's while one moves (docs/adr/0068).
        self.session
            .takes_text()
            .then(|| {
                let p = self.prompt();
                // The notes after the step in brackets, as the web's command line reads them;
                // the axes as the project's type names them (docs/adr/0165 §4).
                // A region drawn without a command has no name to show.
                let step = LinePrompt::new(self.step_words(&p.step_with_notes()));
                p.options.iter().fold(
                    match p.title() {
                        Some(title) => step.command(title),
                        None => step,
                    },
                    |prompt, o| {
                        // An option's value reads after its name: `Döndür: 30°` (docs/adr/0032).
                        let name = match &o.value {
                            Some(value) => format!("{}: {value}", o.label),
                            None => o.label.to_owned(),
                        };
                        let prompt = prompt.option(name, Message::PromptOption(o.key)).key(o.key);
                        // An option that offers values (Yazı's Hiza) opens them from its chip,
                        // the chosen one's picture before its name (docs/adr/0145 §6).
                        match self.choice_menu(o.key) {
                            Some(menu) => {
                                let chosen = self
                                    .session
                                    .option_choices(o.key)
                                    .into_iter()
                                    .find(|c| c.checked)
                                    .and_then(|c| c.icon)
                                    .map(|name| crate::icons::from_web(Some(name)));
                                prompt.choices(chosen, menu)
                            }
                            None => prompt,
                        }
                    },
                )
            })
            // Nokta hesabı while the command waits for a point and the strip is off.
            .map(|prompt| {
                if !self.command_bar && self.session.can_calc_point() {
                    prompt
                        .menu(
                            crate::point_calc::CHIP,
                            Some(crate::icons::from_web(Some("calc"))),
                            crate::point_calc::calc_menu(),
                        )
                        .menu_tip(crate::point_calc::CHIP_TIP)
                } else {
                    prompt
                }
            })
            // The one-shot snap waits for the next click; its × drops it.
            .map(|prompt| match self.snap_once() {
                Some(once) => prompt
                    .option(
                        format!("Sonraki tık: {}", crate::drawing_menus::once_label(once)),
                        Message::Cad(crate::cad::Event::DrawingMenu(
                            crate::drawing_menus::Event::SnapOnce(None),
                        )),
                    )
                    .key("×")
                    .pinned(),
                None => prompt,
            })
            // The locks holding the next point; the × lets them go (docs/adr/0166 §6).
            .map(|prompt| {
                if self.locks.any() && self.session.lock_reference().is_some() {
                    let words = self.locks.words(&self.format());
                    prompt
                        .option(
                            format!("Kilit: {}", words.join(" · ")),
                            Message::Run("draft.lock.clear"),
                        )
                        .key("×")
                        .pinned()
                } else {
                    prompt
                }
            })
    }

    /// The status bar (DESIGN.md §7.7, docs/adr/9509): the cursor's coordinates, the newest message for its few
    /// seconds, then at the right the selection, MODEL, the drafting aids, the drawing's scale, the level, the zoning,
    /// the coordinate system, isolation, full screen and ☰, which shows and leaves out each. In a narrow window the
    /// least needed cell gives way first until the message has room for a short line (10 × the type size): the engine's
    /// icon, the coordinate system (also in the tab row), the words of the others, the drafting aids' padding, then the
    /// aids go into one menu. Every cell keeps its tip.
    pub(crate) fn status_bar(&self) -> Element<'_, Message> {
        // A sheet in front: its cells (sheets.rs).
        if self.sheets.is_active() {
            let bar = self
                .sheets
                .status_cells()
                .into_iter()
                .fold(StatusBar::new(), |bar, cell| {
                    bar.push(cell.map(Message::Sheet))
                });
            // Çalışan işler (works/, docs/adr/8057 §102) goes on with a sheet in front: Asistan or an agent may be at
            // work meanwhile.
            let bar = match self.works_cell(true) {
                Some(cell) => bar.separator().push(cell),
                None => bar,
            };
            return container(bar)
                .height(kentos_ui::widget::status_bar::height())
                .into();
        }
        container(iced::widget::responsive(move |size| {
            self.status_bar_at(self.status_fit(size.width))
        }))
        .height(kentos_ui::widget::status_bar::height())
        .into()
    }

    /// The narrow-window steps the status bar takes at `width` (`status_bar`).
    pub fn status_fit(&self, width: f32) -> u8 {
        // A short message: ten letters' room and more (what the bar left it before its
        // estimate counted the drafting aids' lamps right, docs/adr/0167 §2).
        let least = 10.0 * kentos_ui::theme::typography::body();
        // The widths are estimates: room for a few letters more keeps the bar's end in view.
        let need = least + 4.0 * kentos_ui::theme::typography::body();
        (0..=STATUS_STEPS)
            .find(|&level| self.status_width(level) + need <= width)
            .unwrap_or(STATUS_STEPS)
    }

    /// The status bar with `fit` of its narrow-window steps taken.
    pub(super) fn status_bar_at(&self, fit: u8) -> Element<'_, Message> {
        // Where the tools take the cursor to be (a snap, Karelaj's node), as
        // the web shows it; the plain world point when the cursor moved since.
        let cursor = self.viewport.cursor.map(|raw| match self.cursor_point {
            Some((at, point)) if at == raw => point,
            _ => raw,
        });
        let coordinates = match (&self.document, cursor) {
            (Some(doc), Some(p)) => {
                // Display only (CLAUDE.md §5): the project's length decimals, the east (X) first.
                let f = Format::of(doc.settings());
                // In the drawing's UCS when it is not the world's (docs/adr/0261 §4), said so.
                let q = f.in_ucs(p);
                format!(
                    "{}{} {}   {} {}{}",
                    if f.ucs.is_some() { "UCS  " } else { "" },
                    f.east_label(),
                    f.coord(q.x),
                    f.north_label(),
                    f.coord(q.y),
                    self.coordinate_unit()
                )
            }
            (Some(doc), None) => {
                let f = Format::of(doc.settings());
                format!("{} —   {} —", f.east_label(), f.north_label())
            }
            _ => "X —   Y —".to_owned(),
        };
        let f = self.format();
        let shown = |id: &str| self.layout.status_shown(id);
        let mut bar = StatusBar::new();
        if shown("coordinates") {
            bar = bar.push(
                Readout::new(label::mono(coordinates))
                .icon(Icon::Crosshair)
                .tip(if f.ucs.is_some() {
                    format!(
                        "İmleç koordinatı kullanıcı koordinat sisteminde (UCS): {} UCS'in x ekseni boyunca, {} y ekseni boyunca; Koordinat oku dünyayı da verir",
                        f.east_label(),
                        f.north_label()
                    )
                } else {
                    format!(
                        "İmleç koordinatı: {} sağa (doğu), {} yukarı (kuzey)",
                        f.east_label(),
                        f.north_label()
                    )
                }),
            )
            .separator();
        }
        bar = bar.push(self.flash_cell());
        if !self.selection.is_empty() {
            // The web's status cell: how many are selected, in the accent (DESIGN.md, durum çubuğu).
            let n = self.selection.len();
            bar = bar.separator().push(
                Readout::new(
                    label::body(format!("{n} seçili")).style(|theme: &iced::Theme| text::Style {
                        color: Some(Tokens::of(theme).accent),
                    }),
                )
                .tip("Seçili nesne sayısı; Esc seçimi kaldırır"),
            );
        }
        // MODEL: the drawing is in front; a click goes to the sheets, as KÂĞIT on a sheet comes back (docs/adr/9509).
        if shown("space") {
            bar = bar.separator().push(
                Readout::new(label::strong(MODEL))
                    .on_press(Message::Run("sheet.open"))
                    .tip(Tip::new("Model uzayı").body(
                        "Çizim önde. Tıklayınca pafta öne gelir; paftadaki KÂĞIT düğmesi ve Model sekmesi buraya döner.",
                    )),
            );
        }
        // The drafting aids: a lamp each, lit while on.
        bar = bar.separator();
        if fit >= 8 {
            bar = bar.push(
                Readout::new(
                    label::body("Yardımcılar")
                        .shaping(iced::widget::text::Shaping::Advanced)
                        .wrapping(iced::widget::text::Wrapping::None),
                )
                .width(
                    (typography::measured_width("Yardımcılar", typography::body(), false) + 2.)
                        * 12.
                        / typography::body(),
                )
                .icon(Icon::More)
                .menu(move || self.compact_aids_menu()),
            );
        } else {
            for (id, name) in self.shown_aids() {
                bar = bar.push(self.status_aid(id, name, fit >= 7));
            }
        }
        if let Some(doc) = &self.document {
            let settings = doc.settings();
            // The drawing scale (docs/adr/0626 §3): the one its texts and dimensions are drawn at, chosen from its
            // unit's scales or typed.
            let scale = settings.plot_scale;
            let unit = settings.unit();
            if shown("scale") {
                bar = bar.separator().push(
                    Readout::new(label::strong(kentos_project::scales::scale_text(scale)))
                    .icon(crate::icons::from_web(Some("plotScale")))
                    .tip(Tip::new("Çizim ölçeği").body(
                        "Yazılar ve ölçüler kâğıtta bu ölçekte okunacak boyda çizilir; çizimin kendisi gerçek boyundadır. Değiştirmek için tıklayın.",
                    ))
                    .menu(move || crate::annotation_scale::plot_scale_menu(scale, unit)),
                );
            }
            // Kat (docs/adr/0713): while the project has levels, the one new architectural objects go on; its
            // words stay longer than the mode's: what new objects get is worth the room.
            if let Some(cell) = shown("level").then(|| self.level_cell(fit < 7)).flatten() {
                bar = bar.separator().push(cell);
            }
            // Emsal ve TAKS (docs/adr/8030): while the project has a zoning; the limits while there is room, the
            // ratios alone until the lamps go compact, then its icon (and “!” past a limit) as Kat's.
            if let Some(cell) = shown("zoning")
                .then(|| crate::zoning_badge::cell(self, (fit < 7).then_some(fit < 2)))
                .flatten()
            {
                bar = bar.separator().push(cell);
            }
            // Eski kesit (docs/adr/8042 §5): while a section is no longer what the model would draw.
            if let Some(cell) = crate::section_badge::cell(self) {
                bar = bar.separator().push(cell);
            }
            if fit < 2 && shown("crs") {
                // Clicked, Proje ayarları on its coordinate system page.
                let cell = Readout::new(label::muted(crate::crs::project_name(settings)))
                    .icon(crate::icons::from_web(Some("crs")))
                    .on_press(Message::Run("crs.set"))
                    .tip(Tip::new("Koordinat sistemi").body(format!(
                        "{}. {} sağa, {} yukarı değerdir. Değiştirmek için tıklayın.",
                        crate::crs::project_title(settings),
                        f.east_label(),
                        f.north_label()
                    )));
                bar = bar.separator().push(cell);
            }
        }
        // Çalışan işler (works/, docs/adr/8057 §102): while something runs in the background, whoever started it.
        if let Some(cell) = self.works_cell(fit >= 4) {
            bar = bar.separator().push(cell);
        }
        // Eklenti hatası (docs/adr/8057 §4): while an extension is in trouble, drawing or none.
        if let Some(cell) = self.extension_trouble_cell() {
            bar = bar.separator().push(cell);
        }
        // Room is made before the aids give up their names: Tam ekran (it is on the tab row too), then Yalıt while nothing
        // is isolated.
        if self.isolation_shown(fit) {
            bar = bar.separator().push(self.isolation_cell());
        }
        // What the drawing engine did, while there is room.
        if fit < 1 {
            bar = bar.push(
                Readout::new(space::horizontal().width(0))
                    .icon(Icon::Cube)
                    .tip(self.engine_tip()),
            );
        }
        if fit < 3 && shown("fullscreen") {
            bar = bar.push(
                Readout::new(space::horizontal().width(0))
                    .icon(crate::icons::from_web(Some("fullscreen")))
                    .on_press(Message::Run("view.fullscreen"))
                    .tip(if self.fullscreen {
                        Tip::new("Tam ekrandan çık")
                    } else {
                        Tip::new("Tam ekran")
                    }),
            );
        }
        bar.push(
            Readout::new(icon(Icon::Svg(CUSTOMIZE)).size(13.0))
                .menu(move || self.status_menu())
                .tip("Durum çubuğunda gösterilenler"),
        )
        .into()
    }

    /// The aids the status bar shows (its ☰).
    fn shown_aids(&self) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
        STATUS_AIDS
            .into_iter()
            .filter(|(id, _)| self.layout.status_shown(id))
    }

    /// Whether Yalıt has a cell with `fit` of the narrow-window steps taken: always while objects are isolated.
    fn isolation_shown(&self, fit: u8) -> bool {
        self.layout.status_shown("isolation")
            && self
                .document
                .as_ref()
                .is_some_and(|doc| fit < 5 || doc.model.objects_isolated())
    }

    /// Objects isolated or not, with what can be done about it.
    fn isolation_cell(&self) -> Element<'_, Message> {
        let isolated = self
            .document
            .as_ref()
            .is_some_and(|doc| doc.model.objects_isolated());
        let words: Element<'_, Message> = if isolated {
            label::body("Yalıtılmış")
                .style(|theme: &iced::Theme| text::Style {
                    color: Some(Tokens::of(theme).accent),
                })
                .into()
        } else {
            space::horizontal().width(0).into()
        };
        Readout::new(words)
            .icon(crate::icons::from_web(Some("layerIsolate")))
            .menu(move || {
                let menu = self.command_item(Menu::new(), "view.isolateObjects");
                let menu = self
                    .command_item(menu, "view.endObjectIsolation")
                    .separator();
                let menu = self.command_item(menu, "tool.layerIsolate");
                self.command_item(menu, "layer.unisolate")
            })
            .into()
    }

    /// ☰: every cell of the bar, ticked while it shows; the menu stays as they are ticked, the choice is kept.
    pub fn status_menu(&self) -> Menu<Message> {
        let row = |menu: Menu<Message>, (id, name): (&'static str, &'static str)| {
            menu.check(name, self.layout.status_shown(id), Message::StatusCell(id))
                .stay()
        };
        let menu = STATUS_CELLS[..2]
            .iter()
            .copied()
            .fold(Menu::new().header("Durum çubuğu"), row)
            .separator();
        let menu = STATUS_AIDS.into_iter().fold(menu, row).separator();
        STATUS_CELLS[2..].iter().copied().fold(menu, row)
    }

    /// Kutupsal ▾: the angle the pointer is held to; a choice turns it on.
    fn polar_menu(&self) -> Menu<Message> {
        let step = self.settings.number("drafting.polarIncrement");
        POLAR_STEPS
            .into_iter()
            .fold(Menu::new().header("Kutupsal açı"), |menu, v| {
                menu.radio(format!("{v}°"), step == f64::from(v), Message::PolarStep(v))
            })
            .separator()
            .item(
                "Çizim yardımcıları ayarları…",
                Message::Cad(crate::cad::Event::Snap(crate::snap_menu::Event::Settings)),
            )
            .icon(crate::icons::from_web(Some("settings")))
    }

    /// A choice of Kutupsal ▾: the angle, and polar tracking on.
    pub(crate) fn choose_polar_step(&mut self, step: u16) {
        let _ = self.settings.choose(&[
            ("drafting.polarIncrement", serde_json::Value::from(step)),
            ("drafting.polar", serde_json::Value::Bool(true)),
        ]);
        self.apply_settings();
        self.output(format!("Kutupsal izleme açık: {step}°"));
    }

    /// A drafting aid's toggle: its lamp lit while on; one the desktop does
    /// not run yet is off, dimmed, and its tip says so.
    pub(super) fn status_aid(
        &self,
        id: &'static str,
        name: &'static str,
        compact: bool,
    ) -> Element<'_, Message> {
        let command = catalog().get(id);
        let runs = command.is_some_and(|c| c.standing == Standing::Runs);
        // Orto shows what rules the pointer now, Shift turning it over (docs/adr/0268 §2).
        let on = if id == "draft.ortho" {
            self.ortho_shown()
        } else {
            self.checked(id).unwrap_or(false)
        };
        let mut toggle =
            kentos_ui::widget::status_bar::Toggle::new(name, runs && on).compact(compact);
        if let Some(command) = command {
            if let Some(keys) = crate::keymap::first_key(command) {
                toggle = toggle.shortcut(keys);
            }
            let note = match id {
                "draft.snap" => self.snap_note(),
                "draft.ortho" => self.ortho_note(),
                "draft.polar" => self.polar_note(),
                _ => None,
            };
            // Orto's note says Shift's turn, not that it is out of use.
            let idle = note.is_some() && id != "draft.ortho";
            toggle = toggle
                .description(match note {
                    Some(first) => format!("{first} {}", command.note()),
                    None => command.note(),
                })
                .idle(idle);
        }
        if runs {
            toggle = toggle.on_press(Message::Run(id));
        }
        // The kinds and the angle under the name's ▾, and under a right click.
        toggle = match id {
            "edit.selectFilter" => toggle.menu(move || self.select_filter_menu()),
            "draft.snap" => toggle.menu(move || self.snap_cell_menu()),
            "draft.polar" => toggle.menu(move || self.polar_menu()),
            _ => toggle,
        };
        if id == "draft.polar" {
            return ContextMenu::new(toggle, move |_| self.polar_menu()).into();
        }
        // Seçim süzgeci's kinds on the cell's right-click menu (docs/adr/0187 §5).
        if id == "edit.selectFilter" {
            return ContextMenu::new(toggle, move |_| self.select_filter_menu()).into();
        }
        // The snap kinds one by one, Çizilmekte olan nesneye and Karelaj aralığı on the
        // cell's right-click menu; out of the scale range it is idle (snap_menu.rs, docs/adr/0163 §5–§6).
        if id == "draft.snap" {
            return ContextMenu::new(toggle, move |_| self.snap_cell_menu()).into();
        }
        toggle.into()
    }

    /// The drawing's unit after the cursor's coordinates (docs/adr/0626 §3): `  mm`.
    pub(super) fn coordinate_unit(&self) -> &'static str {
        match &self.document {
            Some(doc) => match doc.settings().unit() {
                kentos_commands::DrawingUnit::Mm => "  mm",
                kentos_commands::DrawingUnit::Cm => "  cm",
                kentos_commands::DrawingUnit::M => "  m",
                kentos_commands::DrawingUnit::In => "  in",
                kentos_commands::DrawingUnit::Ft => "  ft",
            },
            _ => "",
        }
    }

    /// About how wide the status bar's cells are with `fit` of its steps
    /// taken, the message left out: from their texts at the interface's
    /// type size (the cells hold text, an icon and their padding), as the
    /// tab row estimates its own.
    pub(crate) fn status_width(&self, fit: u8) -> f32 {
        let size = kentos_ui::theme::typography::body();
        // The interface's face averages about half its size a letter; the
        // coordinates' figures, 0.6 (measured on the pictures).
        let text = |s: &str| s.chars().count() as f32 * size * 0.52;
        let cell = |s: &str, icon: bool| text(s) + 16.0 + if icon { 19.0 } else { 0.0 };
        const SEPARATOR: f32 = 9.0;
        let shown = |id: &str| self.layout.status_shown(id);
        // An icon alone, and one with its menu's ▴.
        const GLYPH: f32 = 37.0;
        const MENU: f32 = 16.0;
        // The bar's padding, the coordinates and the message's separator, ☰.
        let mut width = 12.0 + GLYPH + MENU;
        if shown("coordinates") {
            width += 28.0 * size * 0.6 + 35.0 + SEPARATOR;
        }
        if shown("space") {
            width += SEPARATOR + cell(MODEL, false) + 8.0;
        }
        if fit < 3 && shown("fullscreen") {
            width += GLYPH;
        }
        if self.isolation_shown(fit) {
            width += SEPARATOR + GLYPH + MENU;
        }
        if !self.selection.is_empty() {
            width += SEPARATOR + cell(&format!("{} seçili", self.selection.len()), false);
        }
        width += if fit >= 8 {
            SEPARATOR + cell("Yardımcılar", true) + 16.0
        } else {
            SEPARATOR + self.status_aids_width(fit >= 7)
        };
        if let Some(doc) = &self.document {
            // The drawing scale (docs/adr/0626 §3), its icon, and the unit beside the coordinates.
            width += text(self.coordinate_unit());
            let scale = kentos_project::scales::scale_text(doc.settings().plot_scale);
            if shown("scale") {
                width += SEPARATOR + cell(&scale, true);
            }
            // Kat (docs/adr/0713), as Senaryo, its words kept until the lamps fold.
            if let Some(words) = shown("level").then(|| self.level_words()).flatten() {
                width += SEPARATOR + if fit < 7 { cell(&words, true) } else { 35.0 };
            }
            // Emsal ve TAKS (docs/adr/8030), its limits while there is room, its icon and a “!” once tight.
            if let Some((words, _)) = shown("zoning")
                .then(|| crate::zoning_badge::words(doc, fit < 2))
                .flatten()
            {
                width += SEPARATOR
                    + if fit < 7 {
                        cell(&words, true)
                    } else {
                        35.0 + text("!")
                    };
            }
            if fit < 2 && shown("crs") {
                width += SEPARATOR + cell(&crate::crs::project_name(doc.settings()), true);
            }
        }
        // Çalışan işler: its icon and its words, the count alone from the step the cloud cells lose theirs.
        if let Some(words) = self.works_words(fit >= 4) {
            width += SEPARATOR + cell(&words, true);
        }
        // The engine's icon.
        width + if fit < 1 { GLYPH } else { 0.0 }
    }

    /// How wide the drafting aids' lamps are, `compact` once the bar is tight: each its name as the interface's
    /// face sets it (measured, two pixels more for its rounding, as Yardımcılar's), its lamp, the gap, its padding
    /// and the row's spacing (kentos-ui's `Toggle`: 9 px a side and a 6 px gap, 6 and 4 compact). Guessed from their letters the names came out some 40 px too wide at 13 px,
    /// and the bar folded its lamps into Yardımcılar at 1440 px where they fit.
    pub fn status_aids_width(&self, compact: bool) -> f32 {
        let size = kentos_ui::theme::typography::body();
        let (pad, gap) = if compact { (6.0, 4.0) } else { (9.0, 6.0) };
        self.shown_aids()
            .map(|(id, name)| {
                let arrow = if LISTED_AIDS.contains(&id) {
                    kentos_ui::widget::status_bar::ARROW_WIDTH
                } else {
                    0.0
                };
                typography::measured_width(name, size, false)
                    + 2.0
                    + 2.0 * pad
                    + 6.0
                    + gap
                    + 2.0
                    + arrow
            })
            .sum()
    }

    /// What the drawing engine did in the last frame, or why it could not draw.
    pub(super) fn engine_tip(&self) -> Tip {
        let tip = Tip::new("Çizim motoru: KentOS'un wgpu hattı");
        let status = self.viewport.status();
        if let Some(error) = status.error {
            return tip.body(format!("Çizilemedi: {error}"));
        }
        if self.document.is_none() {
            return tip.body("Açık çizim yok.");
        }
        let s = status.stats;
        let mut body = format!(
            "Son kare: {} çizgi parçası, {} dolgu üçgeni, {} nokta işareti; {} çizim çağrısı. GPU'da {} KB.",
            s.segments,
            s.triangles,
            s.markers,
            s.draw_calls,
            s.resident_bytes.div_ceil(1024)
        );
        let not_drawn = self.viewport.not_drawn();
        if !not_drawn.is_empty() {
            let list: Vec<String> = not_drawn
                .iter()
                .map(|(kind, count)| format!("{count} {}", kind_name(kind)))
                .collect();
            body.push_str(&format!(
                "\n\nÇizim alanında henüz gösterilmeyen: {}.",
                list.join(", ")
            ));
        }
        tip.body(body)
    }

    /// The narrow status bar's Yardımcılar: the aids the wide one shows as lamps, in
    /// its menu.
    pub fn compact_aids_menu(&self) -> Menu<Message> {
        let mut menu = Menu::new().header("Çizim yardımcıları");
        for (id, name) in crate::view::STATUS_AIDS {
            let Some(command) = catalog().get(id) else {
                continue;
            };
            let on = if id == "draft.ortho" {
                self.ortho_shown()
            } else {
                self.checked(id).unwrap_or(false)
            };
            menu = menu
                .check(
                    name,
                    on,
                    (command.standing == Standing::Runs).then_some(Message::RunKept(id)),
                )
                .icon(command.icon)
                .stay();
            if let Some(keys) = crate::keymap::first_key(command) {
                menu = menu.shortcut(keys);
            }
        }
        menu = menu
            .separator()
            .submenu("Kenet seçenekleri", self.snap_cell_menu());
        menu = menu.submenu("Seçim süzgeci türleri", self.select_filter_menu());
        menu
    }
}
