//! The showcase's messages handled (app.rs's Showcase).

use super::*;

impl Showcase {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ModelSpace(event) => self.handle_model_space(event),
            Message::SheetSelected(tab) => self.sheets.select(tab),
            Message::SheetClosed(tab) => self.sheets.close(tab),
            Message::SheetMoved(from, to) => self.sheets.reorder(from, to),
            Message::SheetAdded => self.sheets.add(self.viewport),
            Message::SheetView(event) => self.handle_sheet_view(event),
            Message::SheetGuide(event) => {
                if let Some(sheet) = self.sheets.sheet_mut() {
                    sheet.guides.update(event);
                }
            }
            Message::GuidesCleared => {
                if let Some(sheet) = self.sheets.sheet_mut() {
                    let count = sheet.guides.len();

                    sheet.guides.clear();
                    self.log(format!("{count} kılavuz silindi."));
                }
            }
            Message::RulersToggled => self.rulers = !self.rulers,
            Message::ToolSelected(tool) => self.select_tool(tool),

            Message::ZoomIn => self.zoom(ZOOM_STEP),
            Message::ZoomOut => self.zoom(-ZOOM_STEP),
            Message::FitAll => {
                if let Some(bounds) = feature::visible_bounds(&self.layers) {
                    self.viewport.fit_bounds(bounds, 56.0);
                }
            }
            Message::ResetView => {
                self.viewport.center = INITIAL_CENTER;
                self.viewport.zoom = INITIAL_ZOOM;
            }
            Message::FocusSelection => {
                if let Some(bounds) = bounds_of(&self.layers, self.selection.iter()) {
                    self.viewport.focus(bounds, FOCUS_PADDING, FOCUS_ZOOM);
                }
            }
            Message::FocusFeature(reference) => {
                if let Some(bounds) = bounds_of(&self.layers, [reference]) {
                    self.viewport.focus(bounds, FOCUS_PADDING, FOCUS_ZOOM);
                }
            }

            Message::LayerOpacity(index, opacity) => {
                if let Some(layer) = self.layers.get_mut(index) {
                    layer.opacity = opacity;
                }
            }
            Message::LayerColor(index, color) => {
                if let Some(layer) = self.layers.get_mut(index) {
                    layer.color = color;
                }
            }
            Message::LayerStroke(index, width) => {
                if let Some(layer) = self.layers.get_mut(index) {
                    layer.stroke_width = width;
                }
            }
            Message::LayerActivated(index) => self.activate_layer(index),
            Message::ZoomToLayer(index) => {
                self.activate_layer(index);
                self.zoom_to_node(NodeId::Layer(index));
            }
            Message::ShowAllLayers => self.set_all_layers_visible(true),
            Message::HideAllLayers => self.set_all_layers_visible(false),

            Message::TreeSelected(node) => {
                self.layer_tree.selected = Some(node);
                self.tree_focused = true;

                if let Some(layer) = node.layer() {
                    self.active_layer = layer;
                }
            }
            Message::TreeToggled(node) => self.layer_tree.toggle(node),
            Message::TreeMoved(from, to, place) => self.move_entry(from, to, place),
            Message::LayerLocked(layer) => {
                if let Some(locked) = self.layer_tree.locked.get_mut(layer) {
                    *locked = !*locked;
                    let locked = *locked;
                    let name = self.layer_name(layer);

                    self.log(if locked {
                        format!("{name} kilitlendi: öğeleri eklenmez, silinmez, düzenlenmez.")
                    } else {
                        format!("{name} kilidi açıldı.")
                    });
                }
            }
            Message::LayerSelectable(layer) => {
                if let Some(selectable) = self.layer_tree.selectable.get_mut(layer) {
                    *selectable = !*selectable;
                    let selectable = *selectable;
                    let name = self.layer_name(layer);

                    self.log(if selectable {
                        format!("{name} yeniden seçilebilir.")
                    } else {
                        format!("{name} seçilemez: haritada tıklanınca seçilmez.")
                    });
                }
            }
            Message::RenameStarted(node) => return self.start_rename(node),
            Message::RenameInput(text) => {
                if let Some((_, buffer)) = &mut self.renaming {
                    *buffer = text;
                }
            }
            Message::RenameSubmitted => self.finish_rename(),
            Message::RenameCancelled => self.cancel_rename(),
            Message::F2Pressed => {
                // Son tıklanan ağaçtaki seçili düğüm adlandırılır: galeride
                // örnek ağaç, çalışma alanında katman ağacı.
                let gallery = self.ribbon_tab == RibbonTab::Gallery;

                if self.tree_focused
                    && gallery
                    && self.gallery.page == Page::Data
                    && let Some(row) = self.gallery.outline_selected
                {
                    return self.update(Message::Gallery(Demo::OutlineRename(row)));
                }

                if self.tree_focused
                    && !gallery
                    && let Some(node @ (NodeId::Group(_) | NodeId::Layer(_))) =
                        self.layer_tree.selected
                {
                    return self.start_rename(node);
                }

                self.command_expanded = !self.command_expanded;
            }
            Message::RadialOpened => {
                // Komut yazılırken ve pencere ya da menü açıkken açılmaz.
                let blocked = self.app_menu_open
                    || self.query.is_some()
                    || self.help_open
                    || self.confirm.is_some()
                    || self.import.is_some()
                    || self.properties.is_some();

                if self.ribbon_tab != RibbonTab::Gallery
                    && self.command_input.is_empty()
                    && !blocked
                {
                    self.radial_open = true;
                }
            }
            Message::RadialClosed => self.radial_open = false,
            Message::CompareToggled => {
                self.compare = !self.compare;
                self.log(if self.compare {
                    format!(
                        "Zemin karşılaştırması: solda {}, sağda {}. Perdeyi sürükleyin.",
                        self.backdrop.name(),
                        self.compared_backdrop().name()
                    )
                } else {
                    "Zemin karşılaştırması kapatıldı.".to_owned()
                });
            }
            Message::CompareMoved(split) => self.compare_split = split,
            Message::LibrarySelected(block) => self.library.selected = Some(block),
            Message::LibrarySearch(search) => self.library.search = search,
            Message::LibraryCategory(category) => self.library.category = category,
            Message::LibraryView(view) => self.library.view = view,
            Message::BlockInserted(block) => {
                if let Some((name, _, _)) = library::BLOCKS.get(block) {
                    self.select_tool(Tool::Point);
                    self.library.selected = Some(block);
                    self.pending_block = Some(block);
                    self.log(format!(
                        "{name}: haritada yerini tıklayın; Esc yerleştirmeyi bitirir."
                    ));
                }
            }
            Message::TreeChecked(node, checked) => self.check_node(node, checked),
            Message::TreeExpandAll(group, expanded) => self.layer_tree.expand_all(group, expanded),
            Message::ShowOnly(node) => self.show_only(node),
            Message::SublayersShown(index, visible) => {
                if let Some(layer) = self.layers.get_mut(index) {
                    for sublayer in &mut layer.sublayers {
                        sublayer.visible = visible;
                    }
                }
            }
            Message::ZoomToNode(node) => self.zoom_to_node(node),
            Message::SelectNode(node) => self.select_node(node),
            Message::OpenTable(index) => {
                self.activate_layer(index);
                self.docks.show(DockPanel::Table, DockPanel::Table.side());
            }
            Message::ClearDrawings => {
                if self
                    .layers
                    .get(DRAWING_LAYER)
                    .is_some_and(|layer| !layer.features.is_empty())
                {
                    self.confirm = Some(Confirmation::ClearDrawings);
                }
            }

            Message::SelectFeature(reference, mode) => {
                self.selection.apply(mode, [reference]);

                if mode == SelectionMode::Add {
                    self.selection.focus(reference);
                }

                self.selection_changed(true);
            }
            Message::CenterAt(location) => self.viewport.center = location,
            Message::CopyCoordinates(location) => {
                let text = format::decimal(location);
                self.log(format!("Koordinat panoya kopyalandı: {text}"));
                self.toasts
                    .push(Toast::info("Koordinat kopyalandı").body(text.clone()));

                return iced::clipboard::write(text);
            }
            Message::CopyRow(reference) => {
                if let Some(text) = self.row_text(reference) {
                    self.log("Satır panoya kopyalandı (sekmeyle ayrılmış).");
                    self.toasts.push(
                        Toast::info("Satır kopyalandı")
                            .body("Değerler sekmeyle ayrılmış; tabloya yapıştırılabilir."),
                    );

                    return iced::clipboard::write(text);
                }
            }

            Message::SelectAll => self.select_all(),
            Message::InvertSelection => self.invert_selection(),
            Message::ClearSelection => {
                self.selection.clear();
                self.sync_inspector();
            }
            Message::DeleteSelection => self.delete_selection(),
            Message::ClearMeasurement => self.measurement.clear(),
            Message::SelectionStep(forward) => {
                self.selection.step(forward);
                self.selection_changed(true);
            }
            Message::Inspector(event) => {
                if let Some(action) = self.inspector.update(event) {
                    match action {
                        inspector::Action::Change { id, value } => {
                            if self.editable(self.selection.primary().map(|item| item.layer)) {
                                self.set_attribute(id, value);
                            }
                        }
                        inspector::Action::Pick(field) => self.start_pick(field),
                        inspector::Action::CancelPick => self.cancel_pick(),
                        inspector::Action::Navigate { id, object } => self.navigate(id, object),
                        inspector::Action::Copy(text) => {
                            self.log(format!("Değer panoya kopyalandı: {text}"));

                            return iced::clipboard::write(text);
                        }
                    }
                }
            }

            Message::TableToggled => {
                self.docks.toggle(DockPanel::Table, DockPanel::Table.side());
                self.save_settings();
            }
            Message::TableRowPressed(reference) => {
                self.tree_focused = false;
                self.press_row(reference);
            }
            Message::TableSearch(search) => {
                if let Some(table) = self.tables.get_mut(self.active_layer) {
                    table.search = search;
                }
            }
            Message::TableSelectedOnly => {
                if let Some(table) = self.tables.get_mut(self.active_layer) {
                    table.selected_only = !table.selected_only;
                }
            }
            Message::TableSort(column) => {
                if let Some(table) = self.tables.get_mut(self.active_layer) {
                    table.sort_by(column);
                }
            }
            Message::FilterCleared => {
                if let Some(table) = self.tables.get_mut(self.active_layer) {
                    table.filter = Query::default();
                    self.log(format!(
                        "{} tablosunun filtresi kaldırıldı.",
                        self.active_layer_name()
                    ));
                }
            }

            Message::QueryOpened(purpose) => self.open_query(purpose, self.active_layer),
            Message::QueryOpenedFor(purpose, layer) => self.open_query(purpose, layer),
            Message::QueryLayerSelected(index) => {
                if let Some(dialog) = &mut self.query
                    && dialog.layer != index
                    && let Some(layer) = self.layers.get(index)
                {
                    dialog.layer = index;
                    dialog.query = starter_query(&layer.schema);
                }
            }
            Message::QueryEdited(edit) => {
                if let Some(dialog) = &mut self.query
                    && let Some(layer) = self.layers.get(dialog.layer)
                {
                    dialog.query.apply(edit, &layer.schema);
                }
            }
            Message::QueryModeSelected(mode) => {
                if let Some(dialog) = &mut self.query {
                    dialog.mode = mode;
                }
            }
            Message::QueryApplied => self.apply_query(),
            Message::QueryClosed => self.query = None,

            Message::Toggle(setting) => {
                let enabled = !self.setting(setting);
                self.set_setting(setting, enabled);
                self.log(format!(
                    "{} {}.",
                    setting.label(),
                    if enabled { "açık" } else { "kapalı" }
                ));
            }
            Message::ToggleTheme => self.set_mode(self.mode.toggled()),

            Message::RibbonTabSelected(tab) => {
                self.ribbon_tab = tab;
                self.ribbon_collapsed = false;

                // Galeride model alanı görünmez; imleç bilgisi eskimesin,
                // haritadan seçim de sürmesin.
                if tab == RibbonTab::Gallery {
                    self.cursor = None;
                    self.hover = None;
                    self.cancel_pick();
                }
            }
            Message::RibbonCollapsed => self.ribbon_collapsed = !self.ribbon_collapsed,
            Message::QuickToggled(index) => {
                if let Some(shown) = self.quick.get_mut(index) {
                    *shown = !*shown;
                }
            }
            Message::AppMenuToggled => {
                self.app_menu_open = !self.app_menu_open;
                self.app_menu_hover = None;
            }
            Message::AppMenuHovered(command) => self.app_menu_hover = Some(command),
            Message::AppCommandPressed(command) if command.has_submenu() => {
                self.app_menu_hover = Some(command);
            }
            Message::AppCommandPressed(command) => {
                self.app_menu_open = false;
                self.run_app_command(command);
            }
            Message::ExportPressed(format) => {
                self.app_menu_open = false;

                let features = self
                    .layers
                    .iter()
                    .map(|layer| layer.features.len())
                    .sum::<usize>();
                self.jobs.push(JobKind::Export(format), features as u32);
                self.log(format!(
                    "{} olarak dışa aktarma başladı; ilerleme durum çubuğunda.",
                    format
                ));
            }
            Message::RecentPressed(index) => {
                self.app_menu_open = false;

                if let Some((name, _, _)) = RECENT_DRAWINGS.get(index) {
                    self.log(if index == 0 {
                        format!("{name} zaten açık.")
                    } else {
                        format!("{name} açılamadı: dosya işlemleri bu sürümde henüz yok.")
                    });
                }
            }
            Message::HelpToggled => self.help_open = !self.help_open,
            Message::CommandListRequested => {
                self.command_input.clear();

                return command_line::show_commands(COMMAND_INPUT);
            }

            Message::PythonStudio(event) => return self.python_studio.update(event),
            Message::AiStudio(event) => return self.ai_studio.update(event),
            Message::GalleryPageSelected(page) => {
                self.gallery.page = page;
                // The model is read when its page first opens: the showcase's start does not wait for it.
                if page == Page::Model && self.model_demo.is_none() {
                    self.model_demo = Some(Box::new(crate::model_demo::ModelDemo::open()));
                }
            }
            Message::Gallery(
                Demo::Inspector(inspector::Event::Copy(text))
                | Demo::Building(inspector::Event::Copy(text)),
            ) => {
                self.log(format!("Galeri: değer panoya kopyalandı: {text}"));

                return iced::clipboard::write(text);
            }
            Message::Gallery(Demo::Model(message)) => {
                if let Some(line) = self.model_demo.as_mut().and_then(|d| d.update(message)) {
                    self.log(line);
                }
            }
            Message::Gallery(demo) => {
                if let Demo::Notify(index) = demo {
                    let samples = crate::gallery::sample_toasts();

                    match samples.into_iter().nth(index) {
                        Some((_, toast)) => {
                            self.toasts.push(toast);
                        }
                        None => {
                            for (_, toast) in crate::gallery::sample_toasts() {
                                self.toasts.push(toast);
                            }
                        }
                    }
                } else {
                    let rename = matches!(demo, Demo::OutlineRename(_));

                    if matches!(demo, Demo::OutlineSelected(_)) {
                        self.tree_focused = true;
                    }

                    if let Some(output) = self.gallery.update(demo) {
                        self.log(output);
                    }

                    if rename && self.gallery.outline_renaming.is_some() {
                        return focus_rename();
                    }
                }
            }

            Message::CommandInput(value) => self.command_input = value,
            Message::CommandSubmitted => {
                let input = std::mem::take(&mut self.command_input);

                return self.submit(input.trim());
            }
            Message::CommandRun(name) => {
                self.command_input.clear();

                return self.submit(&name);
            }
            Message::CommandTyped(text) => {
                self.tree_focused = false;

                // Pencere ya da menü açıkken yazılanlar komut kutusuna gitmez.
                if self.app_menu_open
                    || self.query.is_some()
                    || self.help_open
                    || self.confirm.is_some()
                    || self.import.is_some()
                    || self.properties.is_some()
                {
                    return Task::none();
                }

                self.command_input.push_str(&text);

                return Task::batch([
                    iced::widget::operation::focus(COMMAND_INPUT),
                    iced::widget::operation::move_cursor_to_end(COMMAND_INPUT),
                ]);
            }
            Message::CommandHistoryToggled => self.command_expanded = !self.command_expanded,
            Message::Keyword(keyword) => self.keyword(keyword),

            Message::ThemeSelected(mode) => {
                if mode != self.mode {
                    self.set_mode(mode);
                }
            }
            Message::AccentChanged(accent) => {
                self.pending = None;

                if accent != self.accent {
                    self.accent = accent;
                    self.log(format!("Vurgu rengi: {}.", accent.name()));
                    self.save_settings();
                }
            }
            Message::BackdropChanged(backdrop) => {
                self.pending = None;

                if backdrop != self.backdrop {
                    self.backdrop = backdrop;
                    self.log(format!("Harita zemini: {}.", backdrop.name()));
                    self.save_settings();
                }
            }
            Message::TypographyChanged(typography) => self.set_typography(typography),
            Message::TextSize(step) => {
                let size = match step {
                    SizeStep::Larger => self.typography.size + 1.0,
                    SizeStep::Smaller => self.typography.size - 1.0,
                    SizeStep::Default => Typography::DEFAULT.size,
                };

                self.set_typography(Typography {
                    size,
                    ..self.typography
                });
            }

            Message::Window(event) => {
                let closed = event == floating::Event::Closed(Pane::Measure);

                self.windows.update(event);

                // Ölçüm penceresi Ölç aracının kendisidir: kapatmak araçtan
                // çıkar.
                if closed && self.tool == Tool::Measure {
                    self.select_tool(Tool::Select);
                }
            }
            Message::PaneToggled(pane) => self.toggle_pane(pane),
            Message::StyleOpened(index) => {
                self.activate_layer(index);
                self.open_pane(Pane::Style);
            }
            Message::GoToLatitude(text) => self.go_to.latitude = text,
            Message::GoToLongitude(text) => self.go_to.longitude = text,
            Message::GoToCentered => {
                if let Some(location) = self.go_to.location() {
                    self.viewport.center = location;
                    self.log(format!(
                        "Görünüm {} noktasına ortalandı.",
                        format::decimal(location)
                    ));
                }
            }
            Message::GoToPlaced => {
                if let Some(location) = self.go_to.location()
                    && self.tool.takes_points()
                {
                    self.handle_model_space(model_space::Event::PointPicked(location));
                }
            }
            Message::CopyMeasurement => {
                if !self.measurement.is_empty() {
                    self.log("Ölçüm panoya kopyalandı.");
                    self.toasts
                        .push(Toast::info("Ölçüm kopyalandı").body(format!(
                            "{} kenar, toplam {}",
                            self.measurement.segment_count(),
                            format::distance(self.measurement.total_meters())
                        )));

                    return iced::clipboard::write(self.measurement_text());
                }
            }
            Message::ToastClosed(id) => {
                self.toasts.dismiss(id);
            }
            Message::UndoDelete => self.undo_delete(),

            Message::JobTick => self.step_jobs(),
            Message::JobCancelled(id) => {
                if let Some((title, detail)) =
                    self.jobs.cancel(id).map(|job| (job.title(), job.detail()))
                {
                    self.log(format!("{title}: iptal edildi."));
                    self.toasts
                        .push(Toast::info(format!("{title} iptal edildi")).body(detail));
                }
            }
            Message::JobRetried(id) => {
                if self.jobs.retry(id) {
                    self.log("İş yeniden sıraya kondu.");
                }
            }
            Message::JobDismissed(id) => self.jobs.dismiss(id),
            Message::JobsCleared => self.jobs.clear_finished(),
            Message::IndexRequested => {
                self.jobs.push(JobKind::Index, 28);
                self.log("Uzamsal dizin oluşturuluyor.");
            }

            Message::Dock(event) => {
                // Sürüklerken gelen boyut ve konumlar, bırakılınca gelen
                // `Settled` ile saklanır.
                let live = matches!(
                    event,
                    docking::Event::Resized(..)
                        | docking::Event::Shared(..)
                        | docking::Event::Placed(..)
                );

                self.docks.update(event);

                if !live {
                    self.save_settings();
                }
            }
            Message::PanelToggled(panel) => {
                self.docks.toggle(panel, panel.side());
                self.save_settings();
            }
            Message::PanelShown(panel) => {
                self.docks.show(panel, panel.side());
                self.save_settings();
            }

            Message::CoordinateFormatSelected(format) => self.coordinate_format = format,
            Message::ScaleSelected(denominator) => {
                self.viewport.set_scale(denominator);
                self.log(format!(
                    "Ölçek 1:{}.",
                    format::integer(self.viewport.scale_denominator())
                ));
            }

            Message::ModifiersChanged(modifiers) => self.modifiers = modifiers,
            Message::Escape => self.escape(),
            Message::Tick => {
                self.cube_rotation = (self.cube_rotation + CUBE_SPEED) % std::f32::consts::TAU;
            }
            Message::Quit => {
                // Kaydedilmemiş çizim varken çıkış onay ister.
                if self
                    .layers
                    .get(DRAWING_LAYER)
                    .is_some_and(|layer| !layer.features.is_empty())
                {
                    self.app_menu_open = false;
                    self.confirm = Some(Confirmation::Quit);
                } else {
                    return window::latest().and_then(window::close);
                }
            }
            Message::ConfirmAccepted => match self.confirm.take() {
                Some(Confirmation::ClearDrawings) => self.clear_drawings(),
                Some(Confirmation::Quit) => return window::latest().and_then(window::close),
                None => {}
            },
            Message::ConfirmCancelled => self.confirm = None,
            Message::EnterPressed => {
                if self.confirm.is_some() {
                    return self.update(Message::ConfirmAccepted);
                }

                if self.import.is_some() {
                    self.import_next();
                }
            }
            Message::BannerDismissed => self.read_only_notice = false,

            Message::ImportOpened => {
                self.import = Some(ImportWizard::default());
                self.app_menu_open = false;
            }
            Message::ImportSource(source) => {
                if let Some(wizard) = &mut self.import {
                    wizard.select(source);
                }
            }
            Message::ImportX(column) => {
                if let Some(wizard) = &mut self.import {
                    wizard.x = Some(column);
                }
            }
            Message::ImportY(column) => {
                if let Some(wizard) = &mut self.import {
                    wizard.y = Some(column);
                }
            }
            Message::ImportSystem(system) => {
                if let Some(wizard) = &mut self.import {
                    wizard.system = system;
                }
            }
            Message::ImportName(name) => {
                if let Some(wizard) = &mut self.import {
                    wizard.name = name;
                }
            }
            Message::ImportBack => {
                if let Some(wizard) = &mut self.import {
                    wizard.step = wizard.step.saturating_sub(1);
                }
            }
            Message::ImportNext => self.import_next(),
            Message::ImportClosed => self.import = None,

            Message::PropertiesOpened(index) => {
                if let Some(layer) = self.layers.get(index) {
                    let visible = self.layer_tree.visible.get(index).copied().unwrap_or(true);

                    self.properties = Some(LayerProperties::new(
                        index,
                        properties::Draft::of(layer, visible),
                    ));
                }
            }
            Message::PropertiesSection(section) => {
                if let Some(properties) = &mut self.properties {
                    properties.section = section;
                }
            }
            Message::PropertiesEdited(edit) => {
                if let Some(properties) = &mut self.properties {
                    properties.edit(edit);
                }
            }
            Message::PropertiesApplied => {
                self.apply_properties();
            }
            Message::PropertiesAccepted => {
                if self.apply_properties() {
                    self.properties = None;
                }
            }
            Message::PropertiesClosed => self.properties = None,
        }

        Task::none()
    }
}
