//! The showcase's drawing edits: hits, selection, renames, tools, panes, imports, layers, deletions and undo (app.rs's Showcase).

use super::*;

impl Showcase {
    /// Düzendeki harita çerçevesi yalnızca gezinir: seçim ve çizim model
    /// alanındadır. İmlecin koordinatı durum çubuğunda yine görünür.
    pub(super) fn handle_sheet_view(&mut self, event: model_space::Event) {
        let Some(sheet) = self.sheets.sheet_mut() else {
            return;
        };

        match event {
            model_space::Event::Resized(size) => {
                sheet.viewport.size = size;

                // Yeni paftanın çerçevesi görünür katmanlara sığdırılır.
                if !sheet.fitted {
                    sheet.fitted = true;

                    if let Some(bounds) = feature::visible_bounds(&self.layers) {
                        sheet.viewport.fit_bounds(bounds, 12.0);
                    }
                }
            }
            model_space::Event::Panned { delta, cursor } => {
                sheet.viewport.pan_by(delta);
                self.cursor = Some(cursor);
                self.last_cursor = Some(cursor);
            }
            model_space::Event::Zoomed { delta, anchor } => sheet.viewport.zoom_by(delta, anchor),
            model_space::Event::CursorMoved(location) => {
                self.cursor = Some(location);
                self.last_cursor = Some(location);
            }
            model_space::Event::CursorLeft => self.cursor = None,
            model_space::Event::Clicked { .. }
            | model_space::Event::BoxSelected { .. }
            | model_space::Event::PointPicked(_)
            | model_space::Event::Finished => {}
        }
    }

    pub(super) fn handle_model_space(&mut self, event: model_space::Event) {
        match event {
            model_space::Event::Resized(size) => self.viewport.size = size,
            model_space::Event::CursorMoved(location) => {
                self.cursor = Some(location);
                self.last_cursor = Some(location);
                self.hover = self.hit(self.viewport.project(location));
            }
            model_space::Event::CursorLeft => {
                self.cursor = None;
                self.hover = None;
            }
            model_space::Event::Panned { delta, cursor } => {
                self.viewport.pan_by(delta);
                self.cursor = Some(cursor);
                self.last_cursor = Some(cursor);
            }
            model_space::Event::Zoomed { delta, anchor } => self.viewport.zoom_by(delta, anchor),
            model_space::Event::Clicked {
                location,
                modifiers,
            } => {
                let point = self.viewport.project(location);

                if self.picking.is_some() {
                    self.complete_pick(point);
                } else {
                    self.click_select(point, modifiers);
                }
            }
            model_space::Event::BoxSelected {
                bounds,
                crossing,
                modifiers,
            } => {
                if self.picking.is_none() {
                    self.box_select(bounds, crossing, modifiers);
                }
            }
            model_space::Event::PointPicked(location) => {
                if self.tool == Tool::Measure {
                    self.measurement.push(location);
                } else if let Some(geometry) = self.draft.push(self.tool, location, &self.viewport)
                {
                    self.commit_drawing(geometry);
                }
            }
            model_space::Event::Finished => {
                if self.tool == Tool::Measure {
                    self.measurement.clear();
                } else {
                    self.finish_draft();
                }
            }
        }
    }

    /// İmlecin altındaki öğe; haritadan seçim sürerken yalnızca hedef
    /// katmanda aranır. Seçilemeyen katmanların öğeleri sayılmaz.
    pub(super) fn hit(&self, point: Point) -> Option<FeatureRef> {
        match &self.picking {
            Some(pick) => query::hit_test_in(&self.layers, pick.target, &self.viewport, point),
            None => query::hit_test(&self.layers, &self.viewport, point)
                .filter(|hit| self.is_selectable(hit.layer)),
        }
    }

    pub(super) fn is_selectable(&self, layer: usize) -> bool {
        self.layer_tree
            .selectable
            .get(layer)
            .copied()
            .unwrap_or(true)
    }

    /// Seçimde seçilemeyen katmanlar gizliymiş gibi aranır: altlarındaki
    /// seçilebilir öğe bulunur.
    pub(super) fn with_selectable<R>(&mut self, search: impl FnOnce(&[Layer]) -> R) -> R {
        let hidden: Vec<usize> = (0..self.layers.len())
            .filter(|layer| self.layers[*layer].visible && !self.is_selectable(*layer))
            .collect();

        for layer in &hidden {
            self.layers[*layer].visible = false;
        }

        let result = search(&self.layers);

        for layer in hidden {
            self.layers[layer].visible = true;
        }

        result
    }

    /// Katmanın öğeleri değiştirilebilir mi; kilitliyse nedenini yazar.
    pub(super) fn editable(&mut self, layer: Option<usize>) -> bool {
        let Some(layer) = layer else {
            return true;
        };

        if self.layer_tree.locked.get(layer).copied().unwrap_or(false) {
            let name = self.layer_name(layer);
            self.log(format!("{name} kilitli; değişiklik yapılmadı."));
            return false;
        }

        true
    }

    /// Katmanın adı.
    pub(super) fn layer_name(&self, layer: usize) -> String {
        self.layers
            .get(layer)
            .map_or_else(String::new, |layer| layer.name.clone())
    }

    /// Ağaçta sürüklenip bırakılan girdiyi taşır.
    pub(super) fn move_entry(&mut self, from: usize, to: usize, place: Place) {
        let (entry, target) = (
            layer_tree::Entry::from_key(from),
            layer_tree::Entry::from_key(to),
        );
        let name = |tree: &Self, entry: layer_tree::Entry| match entry {
            layer_tree::Entry::Group(group) => tree.layer_tree.groups[group].name.clone(),
            layer_tree::Entry::Layer(layer) => tree.layer_name(layer),
        };

        if self.layer_tree.move_entry(entry, target, place) {
            self.sync_visibility();

            let (moved, onto) = (name(self, entry), name(self, target));
            self.log(match place {
                Place::Into => format!("{moved}, {onto} grubuna taşındı."),
                Place::Before => format!("{moved}, {onto} önüne taşındı."),
                Place::After => format!("{moved}, {onto} ardına taşındı."),
            });
        }
    }

    /// Grubu ya da katmanı yerinde yeniden adlandırmaya başlar; kutu
    /// odaklanır.
    pub(super) fn start_rename(&mut self, node: NodeId) -> Task<Message> {
        let name = match node {
            NodeId::Group(group) => self
                .layer_tree
                .groups
                .get(group)
                .map(|group| group.name.clone()),
            NodeId::Layer(layer) => self.layers.get(layer).map(|layer| layer.name.clone()),
            NodeId::Sublayer(..) => None,
        };

        let Some(name) = name else {
            return Task::none();
        };

        self.layer_tree.selected = Some(node);
        self.renaming = Some((node, name));

        focus_rename()
    }

    /// Mini araç çubuğunun yeri: seçimin model alanındaki kutusu. Seç
    /// aracında, çizim ya da haritadan seçim sürmüyorken vardır.
    pub(crate) fn selection_anchor(&self) -> Option<iced::Rectangle> {
        if self.tool != Tool::Select || !self.draft.is_empty() || self.picking.is_some() {
            return None;
        }

        let bounds = bounds_of(&self.layers, self.selection.iter())?;
        let south_west = self.viewport.project(bounds.south_west);
        let north_east = self.viewport.project(bounds.north_east);

        Some(iced::Rectangle::new(
            Point::new(
                south_west.x.min(north_east.x),
                south_west.y.min(north_east.y),
            ),
            Size::new(
                (north_east.x - south_west.x).abs(),
                (north_east.y - south_west.y).abs(),
            ),
        ))
    }

    /// Karşılaştırmada perdenin sağındaki zemin: kâğıt, zemin zaten
    /// kâğıtsa arduvaz.
    pub(crate) fn compared_backdrop(&self) -> Backdrop {
        if self.backdrop == Backdrop::Paper {
            Backdrop::Slate
        } else {
            Backdrop::Paper
        }
    }

    /// Seçimdeki çizimler silinebilir mi: Çizimler katmanında ve katman
    /// kilitli değil.
    pub(crate) fn can_delete_selection(&self) -> bool {
        self.selection
            .iter()
            .any(|item| item.layer == DRAWING_LAYER)
            && !self
                .layer_tree
                .locked
                .get(DRAWING_LAYER)
                .copied()
                .unwrap_or(false)
    }

    /// Yeniden adlandırmadan vazgeçer; ad değişmez.
    pub(super) fn cancel_rename(&mut self) {
        self.gallery.outline_renaming = None;

        if self.renaming.take().is_some() {
            self.log("Yeniden adlandırma iptal edildi.");
        }
    }

    /// Yazılan adı uygular; boş ad eski adı bırakır.
    pub(super) fn finish_rename(&mut self) {
        let Some((node, name)) = self.renaming.take() else {
            return;
        };
        let name = name.trim().to_owned();

        if name.is_empty() {
            self.log("Ad boş olamaz; eski ad kaldı.");
            return;
        }

        let previous = match node {
            NodeId::Group(group) => self
                .layer_tree
                .groups
                .get_mut(group)
                .map(|group| std::mem::replace(&mut group.name, name.clone())),
            NodeId::Layer(layer) => self
                .layers
                .get_mut(layer)
                .map(|layer| std::mem::replace(&mut layer.name, name.clone())),
            NodeId::Sublayer(..) => None,
        };

        if let Some(previous) = previous
            && previous != name
        {
            self.log(format!("{previous} yeniden adlandırıldı: {name}."));
        }
    }

    pub(super) fn select_tool(&mut self, tool: Tool) {
        self.tool = tool;
        self.draft.clear();
        // Başka araca geçmek kitaplıktan yerleştirmeyi bitirir.
        self.pending_block = None;
        // Çizim araçlarında tıklama nokta girişidir; haritadan seçim sürmez.
        self.cancel_pick();

        // Ölçüm penceresi Ölç aracıyla açılır, başka araca geçince kapanır.
        if tool == Tool::Measure {
            self.windows.open(Pane::Measure, Pane::Measure.placement());
        } else {
            self.measurement.clear();
            self.windows.close(Pane::Measure);
        }

        self.log(format!("{}: {}", tool.label(), tool.description()));
    }

    /// Açık uçlu çizimi (çoklu çizgi, alan) tamamlar; yarım kalan diğer
    /// çizimleri atar.
    pub(super) fn finish_draft(&mut self) {
        if let Some(geometry) = self.draft.finish(self.tool) {
            self.commit_drawing(geometry);
        }
    }

    /// Tamamlanan geometriyi çizim katmanına ekler ve seçer; katman
    /// kilitliyse eklemez.
    pub(super) fn commit_drawing(&mut self, geometry: Geometry) {
        if !self.editable(Some(DRAWING_LAYER)) {
            return;
        }

        let Some(layer) = self.layers.get_mut(DRAWING_LAYER) else {
            return;
        };

        self.drawn_count += 1;
        // Kitaplıktan seçilen blok, noktaya adını verir.
        let name = match self
            .pending_block
            .and_then(|block| library::BLOCKS.get(block))
        {
            Some((block, _, _)) if self.tool == Tool::Point => {
                format!("{block} {}", self.drawn_count)
            }
            _ => format!("{} {}", self.tool.label(), self.drawn_count),
        };

        let id = layer.insert(Feature::new(geometry).with_values([
            Value::from(name.as_str()),
            Value::from(self.tool.label()),
            Value::from("Taslak"),
            Value::DateTime(DateTime::now(TIME_ZONE)),
            Value::Null,
        ]));

        // Çizim görünsün diye katman ve üst grupları açılır.
        self.layer_tree.reveal(DRAWING_LAYER);
        self.sync_visibility();

        self.selection.select(FeatureRef::new(DRAWING_LAYER, id));
        self.selection_changed(true);
        self.log(format!("{name} çizildi."));
    }

    /// Pencereyi açar ya da kapatır. Ölçüm penceresi Ölç aracıyla birlikte
    /// açılır ve kapanır.
    pub(super) fn toggle_pane(&mut self, pane: Pane) {
        if self.windows.is_open(pane) {
            if pane == Pane::Measure {
                self.select_tool(Tool::Select);
            } else {
                self.windows.close(pane);
            }
        } else {
            self.open_pane(pane);
        }
    }

    /// Pencereyi açar ya da öne getirir. Koordinata git boşsa görünümün
    /// merkeziyle dolar.
    pub(super) fn open_pane(&mut self, pane: Pane) {
        match pane {
            Pane::Measure => {
                if self.tool == Tool::Measure {
                    self.windows.raise(pane);
                } else {
                    self.select_tool(Tool::Measure);
                }
            }
            Pane::GoTo => {
                if self.go_to == GoTo::default() {
                    let center = self.viewport.center;

                    self.go_to = GoTo {
                        latitude: format!("{:.5}", center.lat),
                        longitude: format!("{:.5}", center.lon),
                    };
                }

                self.windows.open(pane, pane.placement());
            }
            Pane::Style | Pane::Legend => self.windows.open(pane, pane.placement()),
        }
    }

    /// Ölçümün kenarları ve toplamı, satır satır.
    pub(super) fn measurement_text(&self) -> String {
        self.measurement
            .segments()
            .enumerate()
            .map(|(index, meters)| format!("Kenar {}: {}", index + 1, format::distance(meters)))
            .chain(std::iter::once(format!(
                "Toplam: {}",
                format::distance(self.measurement.total_meters())
            )))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Sihirbazda sonraki adım; son adımda içe aktarmayı başlatır. Adım
    /// tamamlanmadıysa bir şey olmaz.
    pub(super) fn import_next(&mut self) {
        let Some(wizard) = &mut self.import else {
            return;
        };

        if !wizard.is_ready(&self.layers) {
            return;
        }

        if wizard.step + 1 < import::STEPS.len() {
            wizard.step += 1;
            return;
        }

        let Some(wizard) = self.import.take() else {
            return;
        };
        let Some(source) = wizard.source else {
            return;
        };

        let name = wizard.name.trim().to_owned();

        self.jobs.push(
            JobKind::Import {
                source,
                name: name.clone(),
                x: wizard.x.unwrap_or(3),
                y: wizard.y.unwrap_or(2),
            },
            source.count() as u32,
        );
        self.log(format!(
            "{} içe aktarılıyor; {name} katmanı bitince eklenecek.",
            source.file()
        ));
    }

    /// İçe aktarılan katmanı ağacın en üstüne, çizimlerin altına ekler.
    pub(super) fn add_layer(&mut self, layer: kentos_ui::spatial::Layer, source: &str) -> usize {
        let index = self.layers.len();

        self.layers.push(layer);
        self.tables.push(TableView::default());
        self.sources.push(format!("{source}; içe aktarıldı"));
        self.layer_tree.visible.push(true);
        self.layer_tree.expanded.push(false);
        self.layer_tree.locked.push(false);
        self.layer_tree.selectable.push(true);

        let position = self.layer_tree.roots.len().min(1);
        self.layer_tree
            .roots
            .insert(position, crate::layer_tree::Entry::Layer(index));

        self.sync_visibility();
        index
    }

    /// Taslağı katmana yazar; ad geçersizse yazmaz.
    pub(super) fn apply_properties(&mut self) -> bool {
        let Some(properties) = &mut self.properties else {
            return false;
        };

        let index = properties.layer;

        if properties.draft.problem(&self.layers, index).is_some() {
            return false;
        }

        let Some(layer) = self.layers.get_mut(index) else {
            return false;
        };

        properties.draft.apply(layer);
        properties.original = properties.draft.clone();

        if let Some(visible) = self.layer_tree.visible.get_mut(index) {
            *visible = properties.draft.visible;
        }

        let name = layer.name.clone();
        self.sync_visibility();
        self.log(format!("{name}: katman özellikleri uygulandı."));
        true
    }

    /// İşleri bir adım ilerletir; biten ya da başarısız olan işi bildirir.
    pub(super) fn step_jobs(&mut self) {
        match self.jobs.tick() {
            Some(Outcome::Done(job)) => {
                self.log(format!("{}: {}", job.title(), job.detail()));

                let toast = match &job.kind {
                    JobKind::Export(_) => Toast::success("Dışa aktarıldı").body(job.detail()),
                    JobKind::Index => Toast::success("Uzamsal dizin hazır").body(job.detail()),
                    JobKind::Import { source, name, x, y } => {
                        let index =
                            self.add_layer(import::layer(*source, name, *x, *y), source.file());

                        Toast::success(format!("{name} eklendi"))
                            .body(format!("{} öğe, EPSG:4326 WGS 84.", source.count()))
                            .action("Katmana git", Message::ZoomToLayer(index))
                    }
                };

                self.toasts.push(toast);
            }
            Some(Outcome::Failed(job)) => {
                self.error(format!("{}: {}", job.title(), job.detail()));
                self.toasts.push(
                    Toast::error(format!("{} başarısız", job.title()))
                        .body(job.detail())
                        .action("Yeniden dene", Message::JobRetried(job.id)),
                );
            }
            None => {}
        }
    }

    /// Seç aracında tıklama: Shift seçime ekler, Ctrl seçimden çıkarır;
    /// değiştirici yoksa boş yere tıklamak seçimi kaldırır.
    pub(super) fn click_select(&mut self, point: Point, modifiers: Modifiers) {
        self.tree_focused = false;

        let viewport = self.viewport;
        let hit = self.with_selectable(|layers| query::hit_test(layers, &viewport, point));
        let mode = selection_mode(modifiers);

        match hit {
            Some(hit) => {
                self.selection.apply(mode, [hit]);

                if mode == SelectionMode::Add {
                    self.selection.focus(hit);
                }
            }
            None if mode == SelectionMode::New => self.selection.clear(),
            None => return,
        }

        self.selection_changed(true);
    }

    /// Seçim penceresi: soldan sağa pencere, sağdan sola kesişen seçim.
    pub(super) fn box_select(&mut self, bounds: Bounds, crossing: bool, modifiers: Modifiers) {
        let viewport = self.viewport;
        let found =
            self.with_selectable(|layers| query::in_bounds(layers, &viewport, bounds, crossing));
        let count = found.len();
        let mode = selection_mode(modifiers);

        self.selection.apply(mode, found);
        self.selection_changed(true);

        let kind = if crossing {
            "Kesişen seçim"
        } else {
            "Pencere seçimi"
        };

        self.log(match mode {
            SelectionMode::New => format!("{kind}: {count} öğe seçildi."),
            _ => format!(
                "{kind} ({}): {count} öğe; toplam {} seçili.",
                text::to_lowercase(&mode.to_string()),
                self.selection.len()
            ),
        });
    }

    /// Tablo satırına tıklama: Shift birincil satırdan tıklanan satıra kadar
    /// aralığı seçer, Ctrl satırı seçime ekler ya da çıkarır.
    pub(super) fn press_row(&mut self, reference: FeatureRef) {
        if self.modifiers.shift()
            && let Some(anchor) = self.selection.primary()
        {
            let rows = self.table_rows();
            let position = |target: FeatureRef| rows.iter().position(|row| *row == target);

            if let (Some(start), Some(end)) = (position(anchor), position(reference)) {
                let range = rows[start.min(end)..=start.max(end)].to_vec();

                self.selection.apply(SelectionMode::New, range);
                self.selection.focus(anchor);
                self.sync_inspector();
                return;
            }
        }

        if self.modifiers.command() {
            self.selection.toggle(reference);
        } else {
            self.selection.select(reference);
        }

        self.sync_inspector();
    }

    /// Aktif katmanda filtreye ve aramaya uyan bütün kayıtları seçer; diğer
    /// katmanlardaki seçim korunur.
    pub(super) fn select_all(&mut self) {
        let rows = self.matching_rows();
        let count = rows.len();

        self.replace_in_active_layer(rows);
        self.log(format!(
            "{}: {count} öğe seçildi.",
            self.active_layer_name()
        ));
    }

    /// Aktif katmanda filtreye ve aramaya uyan kayıtlar arasında seçimi
    /// tersine çevirir.
    pub(super) fn invert_selection(&mut self) {
        let inverted: Vec<FeatureRef> = self
            .matching_rows()
            .into_iter()
            .filter(|row| !self.selection.contains(row))
            .collect();
        let count = inverted.len();

        self.replace_in_active_layer(inverted);
        self.log(format!(
            "{}: seçim tersine çevrildi, {count} öğe seçili.",
            self.active_layer_name()
        ));
    }

    /// Aktif katmandaki seçimi verilen öğelerle değiştirir; ilki birincil
    /// olur.
    pub(super) fn replace_in_active_layer(&mut self, references: Vec<FeatureRef>) {
        let layer = self.active_layer;

        self.selection.retain(|item| item.layer != layer);
        self.selection
            .apply(SelectionMode::Add, references.iter().copied());

        if let Some(first) = references.first() {
            self.selection.focus(*first);
        }

        self.sync_inspector();
    }

    /// Seçim değişti: nesne inceleyiciyi birincil öğeye eşitler. `follow`
    /// ise aktif katman da birincil öğenin katmanı olur; öznitelik tablosu
    /// seçimi izler.
    pub(super) fn selection_changed(&mut self, follow: bool) {
        if follow && let Some(primary) = self.selection.primary() {
            self.activate_layer(primary.layer);
        }

        self.sync_inspector();
    }

    /// Nesne inceleyici birincil öğeyi gösterir; öğe değişince yazılmakta
    /// olan metinler ve haritadan seçim bırakılır.
    pub(super) fn sync_inspector(&mut self) {
        let primary = self.selection.primary();
        self.inspector.inspect(primary.map(inspector_key));

        if self
            .picking
            .as_ref()
            .is_some_and(|pick| Some(pick.subject) != primary)
        {
            self.picking = None;
        }
    }

    /// Seçili çizimleri siler. Örnek veri katmanlarının öğeleri silinmez.
    pub(super) fn delete_selection(&mut self) {
        if self.selection.is_empty() {
            self.log("Silinecek seçili öğe yok.");
            return;
        }

        let (drawings, others): (Vec<FeatureRef>, Vec<FeatureRef>) = self
            .selection
            .iter()
            .partition(|item| item.layer == DRAWING_LAYER);

        if !drawings.is_empty() && !self.editable(Some(DRAWING_LAYER)) {
            return;
        }

        if drawings.is_empty() {
            // Süren bir durum: bildirim değil, haritanın üstünde şerit.
            self.log("Yalnızca Çizimler katmanındaki öğeler silinebilir.");
            self.read_only_notice = true;
            return;
        }

        let removed: Vec<Feature> = self
            .layers
            .get_mut(DRAWING_LAYER)
            .map(|layer| {
                drawings
                    .iter()
                    .filter_map(|drawing| layer.remove(drawing.id))
                    .collect()
            })
            .unwrap_or_default();

        self.selection.retain(|item| item.layer != DRAWING_LAYER);
        self.hover = None;
        self.sync_inspector();

        let mut output = format!("{} çizim silindi.", removed.len());

        if !others.is_empty() {
            output.push_str(&format!(
                " Diğer katmanlardaki {} öğe silinmedi: yalnızca çizimler silinebilir.",
                others.len()
            ));
        }

        self.log(output);
        self.forget(removed);
    }

    /// Silinen çizimleri "Geri al" için saklar ve bildirir.
    pub(super) fn forget(&mut self, removed: Vec<Feature>) {
        if removed.is_empty() {
            return;
        }

        let toast = Toast::success(match removed.len() {
            1 => "Çizim silindi".to_owned(),
            count => format!("{count} çizim silindi"),
        })
        .action("Geri al", Message::UndoDelete);

        self.deleted = removed;
        self.toasts.push(toast);
    }

    /// Son silinen çizimleri numaralarıyla geri koyar ve seçer.
    /// Geri alınabilecek silme var mı.
    pub(crate) fn can_undo(&self) -> bool {
        !self.deleted.is_empty()
    }

    pub(super) fn undo_delete(&mut self) {
        let deleted = std::mem::take(&mut self.deleted);
        let Some(layer) = self.layers.get_mut(DRAWING_LAYER) else {
            return;
        };

        let restored: Vec<FeatureRef> = deleted
            .into_iter()
            .filter_map(|feature| {
                let id = feature.id;
                layer
                    .restore(feature)
                    .then(|| FeatureRef::new(DRAWING_LAYER, id))
            })
            .collect();

        if restored.is_empty() {
            return;
        }

        self.layer_tree.reveal(DRAWING_LAYER);
        self.sync_visibility();
        self.selection
            .apply(SelectionMode::New, restored.iter().copied());
        self.selection_changed(true);
        self.log(format!("{} çizim geri alındı.", restored.len()));
    }
}
