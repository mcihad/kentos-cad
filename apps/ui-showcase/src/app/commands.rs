//! The showcase's view, settings and command line (app.rs's Showcase).

use super::*;

impl Showcase {
    pub(super) fn zoom(&mut self, delta: f64) {
        let anchor = self.viewport.center_point();
        self.viewport.zoom_by(delta, anchor);
    }

    pub(super) fn set_all_layers_visible(&mut self, visible: bool) {
        self.layer_tree.visible.fill(visible);

        if visible {
            for group in &mut self.layer_tree.groups {
                group.visible = true;
            }
        }

        self.sync_visibility();
        self.log(if visible {
            "Tüm katmanlar gösterildi."
        } else {
            "Tüm katmanlar gizlendi."
        });
    }

    /// Esc: önce açık menüyü, pencereyi ya da haritadan seçimi kapatır;
    /// sonra yarım çizimi bitirir; en son ölçümü ve seçimi temizler.
    pub(super) fn escape(&mut self) {
        if self.renaming.is_some() || self.gallery.outline_renaming.is_some() {
            self.cancel_rename();
            return;
        }

        if self.confirm.take().is_some()
            || self.import.take().is_some()
            || self.properties.take().is_some()
        {
            return;
        }

        if let Some(pending) = self.pending.take() {
            let name = match pending {
                Pending::Typeface => command::name(Command::Typeface),
                Pending::TextSize => command::name(Command::TextSize),
                Pending::Accent => command::name(Command::Accent),
                Pending::Backdrop => command::name(Command::Backdrop),
            };

            self.log(format!("{name} iptal edildi."));
        } else if self.app_menu_open {
            self.app_menu_open = false;
        } else if self.query.is_some() {
            self.query = None;
        } else if self.help_open {
            self.help_open = false;
        } else if self.picking.is_some() {
            self.cancel_pick();
            self.log("Haritadan seçim iptal edildi.");
        } else if !self.draft.is_empty() {
            self.finish_draft();
        } else if self.tool == Tool::Measure && !self.measurement.is_empty() {
            self.measurement.clear();
        } else if self.tool != Tool::Select {
            // CAD'deki gibi: Esc etkin komuttan çıkar, seçime dönülür.
            self.select_tool(Tool::Select);
        } else {
            self.selection.clear();
            self.sync_inspector();
        }
    }

    pub(crate) fn setting(&self, setting: Setting) -> bool {
        match setting {
            Setting::Grid => self.options.grid,
            Setting::Snap => self.options.snap,
            Setting::FullCrosshair => self.options.full_crosshair,
            Setting::Labels => self.options.labels,
            Setting::ViewCube => self.view_cube,
        }
    }

    pub(super) fn set_setting(&mut self, setting: Setting, enabled: bool) {
        match setting {
            Setting::Grid => self.options.grid = enabled,
            Setting::Snap => self.options.snap = enabled,
            Setting::FullCrosshair => self.options.full_crosshair = enabled,
            Setting::Labels => self.options.labels = enabled,
            Setting::ViewCube => self.view_cube = enabled,
        }
    }

    pub(super) fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.log(format!("Tema: {}.", mode.label()));
        self.save_settings();
    }

    /// Yazı ayarını değiştirir; bekleyen yazı komutu biter.
    pub(super) fn set_typography(&mut self, typography: Typography) {
        typography::set(typography);

        let previous = self.typography;
        self.typography = typography::current();
        self.pending = None;

        if self.typography != previous {
            self.log(format!(
                "Yazı: {}, {} piksel; eş aralıklı {}.",
                self.typography.family.name(),
                self.typography.size,
                self.typography.mono.name(),
            ));
            self.save_settings();
        }
    }

    /// Tema ve yazı ayarını dosyaya yazar.
    pub(super) fn save_settings(&mut self) {
        let Some(path) = &self.settings_path else {
            return;
        };

        let settings = Settings {
            mode: self.mode,
            accent: self.accent,
            backdrop: self.backdrop,
            typography: self.typography,
            docks: self.docks.clone(),
        };

        if let Err(error) = settings.save(path) {
            let file = path.display().to_string();

            self.error(format!("Ayarlar {file} dosyasına yazılamadı: {error}"));
            self.toasts
                .push(Toast::error("Ayarlar kaydedilemedi").body(format!(
                    "{file}: {error}. Değişiklikler bu oturumda geçerli."
                )));
        }
    }

    pub(super) fn run_app_command(&mut self, command: AppCommand) {
        if command == AppCommand::New {
            self.viewport.center = INITIAL_CENTER;
            self.viewport.zoom = INITIAL_ZOOM;
            self.selection.clear();
            self.sync_inspector();
            self.cancel_pick();
            self.measurement.clear();
            self.draft.clear();
            self.log("Yeni: görünüm, seçim ve ölçüm sıfırlandı.");
        } else {
            self.log(format!(
                "{}: dosya işlemleri bu sürümde henüz yok.",
                command.label()
            ));
        }
    }

    /// Komut kutusuna yazılanı çalıştırır: önce etkin istemin seçenekleri,
    /// sonra "enlem, boylam", sonra komutlar. Boş Enter yarım kalan çizimi
    /// bitirir; etkin komut yokken son komutu yineler (CAD'de alışılan davranış).
    pub(super) fn submit(&mut self, input: &str) -> Task<Message> {
        if input.is_empty() {
            if !self.draft.is_empty() {
                self.finish_draft();
            } else if self.prompt().is_none()
                && let Some(command) = self.last_command()
            {
                self.push(Entry::Input(command::name(command).to_owned()));
                return self.run_command(command);
            }

            return Task::none();
        }

        self.push(Entry::Input(input.to_owned()));

        if let Some(keyword) = self.prompt().and_then(|prompt| prompt.find(input).cloned()) {
            return self.update(keyword);
        }

        // VURGU beklerken seçeneklerin dışında #RRGGBB de yazılabilir.
        if self.pending == Some(Pending::Accent) {
            return match Accent::parse(input) {
                Some(accent) => self.update(Message::AccentChanged(accent)),
                None => {
                    self.error(format!(
                        "{input}: renk #RRGGBB biçiminde yazılır (ör. #e8618c) ya da hazır renklerden biri seçilir."
                    ));
                    Task::none()
                }
            };
        }

        if let Some(location) = command::coordinates(input) {
            self.enter_point(location);
            return Task::none();
        }

        match command::parse(input) {
            Some(command) => self.run_command(command),
            None => {
                self.error(format!(
                    "Bilinmeyen komut: {}. Bütün komutlar için giriş boşken ↓ tuşuna basın.",
                    command::normalize(input)
                ));
                Task::none()
            }
        }
    }

    /// Geçmişteki son geçerli komut.
    pub(super) fn last_command(&self) -> Option<Command> {
        self.history.iter().rev().find_map(|entry| match entry {
            Entry::Input(input) => command::parse(input),
            _ => None,
        })
    }

    /// Yazılan koordinat: haritadan seçim ya da çizim sürüyorsa nokta
    /// girişidir, yoksa görünüm oraya ortalanır.
    pub(super) fn enter_point(&mut self, location: LonLat) {
        if self.picking.is_some() {
            self.complete_pick(self.viewport.project(location));
        } else if self.tool.takes_points() {
            self.handle_model_space(model_space::Event::PointPicked(location));
        } else {
            self.viewport.center = location;
            self.log(format!(
                "Görünüm {} noktasına ortalandı.",
                format::decimal(location)
            ));
        }
    }

    /// İstemdeki seçenek.
    pub(super) fn keyword(&mut self, keyword: Keyword) {
        match keyword {
            Keyword::Undo => {
                let removed = if self.tool == Tool::Measure {
                    self.measurement.undo()
                } else {
                    self.draft.undo()
                };

                if removed {
                    self.log("Son nokta geri alındı.");
                }
            }
            Keyword::Finish | Keyword::Close => self.finish_draft(),
            Keyword::Clear => {
                self.measurement.clear();
                self.log("Ölçüm temizlendi.");
            }
            Keyword::Cancel => {
                if self.picking.is_some() {
                    self.cancel_pick();
                    self.log("Haritadan seçim iptal edildi.");
                } else {
                    self.draft.clear();
                    self.log("Çizim iptal edildi.");
                }
            }
        }
    }

    /// Komut satırından gelen komutu çalıştırır. Kendi başına iz bırakmayan
    /// komutlar için sonucu geçmişe yazar.
    pub(super) fn run_command(&mut self, command: Command) -> Task<Message> {
        match command {
            Command::Tool(tool) => self.select_tool(tool),
            Command::ZoomIn | Command::ZoomOut => {
                self.zoom(if command == Command::ZoomIn {
                    ZOOM_STEP
                } else {
                    -ZOOM_STEP
                });
                self.log(format!("Yakınlaştırma: {:.2}", self.viewport.zoom));
            }
            Command::FitAll => {
                let _ = self.update(Message::FitAll);
                self.log("Görünüm tüm katmanlara sığdırıldı.");
            }
            Command::ResetView => {
                let _ = self.update(Message::ResetView);
                self.log("Görünüm sıfırlandı.");
            }
            Command::FocusSelection => {
                if self.selection.is_empty() {
                    self.log("Odaklanacak seçili öğe yok.");
                } else {
                    let _ = self.update(Message::FocusSelection);
                    self.log(format!(
                        "Seçili {} öğeye odaklanıldı.",
                        self.selection.len()
                    ));
                }
            }
            Command::Toggle(setting) => return self.update(Message::Toggle(setting)),
            Command::Theme(mode) => self.set_mode(mode.unwrap_or(self.mode.toggled())),
            Command::ShowAllLayers => self.set_all_layers_visible(true),
            Command::HideAllLayers => self.set_all_layers_visible(false),
            Command::ListLayers => {
                let names: Vec<&str> = self
                    .layers
                    .iter()
                    .filter(|layer| layer.visible)
                    .map(|layer| layer.name.as_str())
                    .collect();

                self.log(format!("Görünür katmanlar: {}", names.join(", ")));
            }
            Command::ActiveLayer => {
                self.log(format!("Aktif katman: {}", self.active_layer_name()));
            }
            Command::SelectAll => self.select_all(),
            Command::InvertSelection => self.invert_selection(),
            Command::AttributeTable => {
                let open = self.docks.toggle(DockPanel::Table, DockPanel::Table.side());
                self.save_settings();
                self.log(if open {
                    "Öznitelik tablosu açıldı."
                } else {
                    "Öznitelik tablosu kapatıldı."
                });
            }
            Command::SelectByAttributes => self.open_query(QueryPurpose::Select, self.active_layer),
            Command::Filter => self.open_query(QueryPurpose::Filter, self.active_layer),
            Command::Delete => self.delete_selection(),
            Command::Clear => {
                self.draft.clear();
                self.measurement.clear();
                self.selection.clear();
                self.sync_inspector();
                self.log("Seçim ve ölçüm temizlendi.");
            }
            Command::New => self.run_app_command(AppCommand::New),
            Command::Pane(pane) => self.open_pane(pane),
            Command::Import => return self.update(Message::ImportOpened),
            Command::Accent => self.pending = Some(Pending::Accent),
            Command::Backdrop => self.pending = Some(Pending::Backdrop),
            Command::Typeface => self.pending = Some(Pending::Typeface),
            Command::TextSize => self.pending = Some(Pending::TextSize),
            Command::Help => {
                self.help_open = true;
                self.log("Kısayollar açıldı.");
            }
            Command::Quit => return self.update(Message::Quit),
        }

        Task::none()
    }

    pub(crate) fn active_layer_name(&self) -> &str {
        self.layers
            .get(self.active_layer)
            .map_or("—", |layer| layer.name.as_str())
    }

    pub(super) fn log(&mut self, output: impl Into<String>) {
        self.push(Entry::Output(output.into()));
    }

    pub(super) fn error(&mut self, error: impl Into<String>) {
        self.push(Entry::Error(error.into()));
    }

    pub(super) fn push(&mut self, entry: Entry) {
        self.history.push(entry);

        if self.history.len() > HISTORY_LIMIT {
            self.history.drain(..HISTORY_LIMIT / 2);
        }
    }
}
