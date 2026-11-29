//! The showcase's attribute tables, picks, queries and layer tree (app.rs's Showcase).

use super::*;

impl Showcase {
    /// Nesne inceleyicideki değişikliği birincil öğeye uygular.
    pub(super) fn set_attribute(&mut self, field: usize, value: Value) {
        if let Some(subject) = self.selection.primary() {
            self.set_value(subject, field, value);
        }
    }

    /// Öğenin alanını değiştirir. Alan salt okunursa ya da değer alanın
    /// kısıtlarına uymuyorsa değiştirmez ve nedenini komut satırına yazar.
    pub(super) fn set_value(&mut self, subject: FeatureRef, field: usize, value: Value) -> bool {
        let Some(definition) = self
            .layers
            .get(subject.layer)
            .and_then(|layer| layer.schema.get(field))
        else {
            return false;
        };

        let check = if definition.editable {
            definition.validate(&value)
        } else {
            Err("Bu alan salt okunur.".to_owned())
        };

        if let Err(error) = check {
            let name = definition.name.clone();
            self.log(format!("{name}: {error}"));
            return false;
        }

        self.layers
            .get_mut(subject.layer)
            .and_then(|layer| layer.feature_mut(subject.id))
            .and_then(|feature| feature.values.get_mut(field))
            .map(|slot| *slot = value)
            .is_some()
    }

    /// Başvuru alanının değerini haritadan seçmeye başlar (varlık seçici).
    pub(super) fn start_pick(&mut self, field: usize) {
        let pick = self.selection.primary().and_then(|subject| {
            let (layer, _) = subject.resolve(&self.layers)?;
            let definition = layer.schema.get(field)?;
            let FieldKind::Object { target } = &definition.kind else {
                return None;
            };
            let index = self.layers.iter().position(|layer| &layer.name == target)?;

            Some((subject, index, definition.name.clone(), target.clone()))
        });

        let Some((subject, target, name, target_name)) = pick else {
            self.inspector.stop_picking();
            return;
        };

        // Tıklamalar yalnızca Seç ve Kaydır araçlarında seçimdir.
        if self.tool.takes_points() {
            self.tool = Tool::Select;
            self.draft.clear();
            self.measurement.clear();
        }

        if self.layers.get(target).is_some_and(|layer| !layer.visible) {
            self.layer_tree.reveal(target);
            self.sync_visibility();
            self.log(format!("{target_name} katmanı gösterildi."));
        }

        self.picking = Some(Pick {
            subject,
            field,
            target,
            prompt: format!("{target_name} katmanından bir öğe seçin"),
        });
        self.hover = None;
        self.log(format!(
            "{name}: haritada {target_name} katmanından bir öğe seçin. İptal için Esc."
        ));
    }

    /// Haritadan seçimi tıklanan öğeyle tamamlar; hedef katmanda öğe yoksa
    /// seçim sürer.
    pub(super) fn complete_pick(&mut self, point: Point) {
        let Some(pick) = self.picking.clone() else {
            return;
        };

        let Some(hit) = query::hit_test_in(&self.layers, pick.target, &self.viewport, point) else {
            let target = self
                .layers
                .get(pick.target)
                .map_or("", |layer| layer.name.as_str());
            self.log(format!("Tıklanan yerde {target} öğesi yok."));
            return;
        };

        self.cancel_pick();

        if self.set_value(pick.subject, pick.field, Value::Object(hit.id)) {
            let field = pick
                .subject
                .resolve(&self.layers)
                .and_then(|(layer, _)| layer.schema.get(pick.field))
                .map_or_else(String::new, |field| field.name.clone());
            let chosen = hit
                .resolve(&self.layers)
                .map_or_else(String::new, |(layer, feature)| layer.label(feature));

            self.log(format!("{field}: {chosen} seçildi."));
        }
    }

    /// Birincil öğenin başvuru alanının gösterdiği nesneyi seçer ve ona
    /// odaklanır.
    pub(super) fn navigate(&mut self, field: usize, object: ObjectId) {
        let target = self
            .selection
            .primary()
            .and_then(|subject| subject.resolve(&self.layers))
            .and_then(|(layer, _)| match &layer.schema.get(field)?.kind {
                FieldKind::Object { target } => Some(target.clone()),
                _ => None,
            })
            .and_then(|target| self.layers.iter().position(|layer| layer.name == target));

        let Some(reference) = target.map(|layer| FeatureRef::new(layer, object)) else {
            return;
        };

        if reference.resolve(&self.layers).is_none() {
            self.log(format!("#{object} bulunamadı."));
            return;
        }

        self.selection.select(reference);
        self.selection_changed(true);

        if let Some(bounds) = bounds_of(&self.layers, [reference]) {
            self.viewport.focus(bounds, FOCUS_PADDING, FOCUS_ZOOM);
        }
    }

    pub(super) fn cancel_pick(&mut self) {
        self.picking = None;
        self.inspector.stop_picking();
    }

    /// Aktif katmanın tablo ayarları.
    pub(crate) fn active_table(&self) -> Option<&TableView> {
        self.tables.get(self.active_layer)
    }

    /// Tabloda görünen satırlar, görünen sırayla.
    pub(crate) fn table_rows(&self) -> Vec<FeatureRef> {
        self.active_table().map_or_else(Vec::new, |table| {
            table.rows(&self.layers, self.active_layer, &self.selection)
        })
    }

    /// Filtreye ve aramaya uyan satırlar, seçimden bağımsız.
    pub(super) fn matching_rows(&self) -> Vec<FeatureRef> {
        self.active_table().map_or_else(Vec::new, |table| {
            table.matching(&self.layers, self.active_layer)
        })
    }

    /// Sorgu penceresini açar. Filtrede mevcut filtreyle, seçimde tek boş
    /// koşulla başlar.
    pub(super) fn open_query(&mut self, purpose: QueryPurpose, layer: usize) {
        let Some(schema) = self.layers.get(layer).map(|layer| &layer.schema) else {
            return;
        };

        let current = match purpose {
            QueryPurpose::Filter => self
                .tables
                .get(layer)
                .map(|table| table.filter.clone())
                .filter(|filter| !filter.is_empty()),
            QueryPurpose::Select => None,
        };

        self.query = Some(QueryDialog {
            purpose,
            layer,
            query: current.unwrap_or_else(|| starter_query(schema)),
            mode: SelectionMode::New,
        });
        self.app_menu_open = false;
        self.help_open = false;
    }

    /// Sorgu penceresini uygular: eşleşen öğeleri seçer ya da tabloyu
    /// filtreler.
    pub(super) fn apply_query(&mut self) {
        let Some(dialog) = self.query.take() else {
            return;
        };

        let Some(layer) = self.layers.get(dialog.layer) else {
            return;
        };

        if !dialog.query.errors(&layer.schema).is_empty() {
            self.query = Some(dialog);
            return;
        }

        let name = layer.name.clone();
        let description = match dialog.query.describe(&layer.schema) {
            description if description.is_empty() => "bütün kayıtlar".to_owned(),
            description => description,
        };

        match dialog.purpose {
            QueryPurpose::Select => {
                let found: Vec<FeatureRef> = layer
                    .features
                    .iter()
                    .filter(|feature| dialog.query.matches(&layer.schema, &feature.values))
                    .map(|feature| FeatureRef::new(dialog.layer, feature.id))
                    .collect();
                let count = found.len();

                self.selection.apply(dialog.mode, found);
                self.activate_layer(dialog.layer);
                self.sync_inspector();
                self.log(format!(
                    "Öznitelikle seç, {name}: {description}. {count} öğe eşleşti; {} öğe seçili.",
                    self.selection.len()
                ));
            }
            QueryPurpose::Filter => {
                let cleared = dialog.query.is_empty();

                if let Some(table) = self.tables.get_mut(dialog.layer) {
                    table.filter = dialog.query;
                }

                self.activate_layer(dialog.layer);
                self.docks.show(DockPanel::Table, DockPanel::Table.side());
                self.log(if cleared {
                    format!("{name} tablosunun filtresi kaldırıldı.")
                } else {
                    format!("{name} tablosu filtrelendi: {description}.")
                });
            }
        }
    }

    /// Katmanı aktif yapar; ağaçta da o katman seçilir.
    pub(super) fn activate_layer(&mut self, index: usize) {
        if index < self.layers.len() {
            self.active_layer = index;
            self.layer_tree.selected = Some(NodeId::Layer(index));
        }
    }

    /// Katmanların çizilip çizilmeyeceğini ağaçtaki işaretlerden hesaplar:
    /// katman, kendisi ve bütün üst grupları görünürse çizilir.
    pub(super) fn sync_visibility(&mut self) {
        for (layer, visible) in self.layers.iter_mut().zip(self.layer_tree.effective()) {
            layer.visible = visible;
        }
    }

    /// Ağaçtaki onay kutusu. Bazı alt katmanları gizli olan görünür
    /// katmanın kutusu karışıktır; ona tıklamak bütün alt katmanları gösterir.
    pub(super) fn check_node(&mut self, node: NodeId, checked: bool) {
        match node {
            NodeId::Group(group) => {
                if let Some(group) = self.layer_tree.groups.get_mut(group) {
                    group.visible = checked;
                }
            }
            NodeId::Layer(index) => {
                let own = self.layer_tree.visible.get(index).copied().unwrap_or(false);

                if checked && own {
                    if let Some(layer) = self.layers.get_mut(index) {
                        for sublayer in &mut layer.sublayers {
                            sublayer.visible = true;
                        }
                    }
                } else if let Some(visible) = self.layer_tree.visible.get_mut(index) {
                    *visible = checked;
                }
            }
            NodeId::Sublayer(layer, sublayer) => {
                if let Some(sublayer) = self
                    .layers
                    .get_mut(layer)
                    .and_then(|layer| layer.sublayers.get_mut(sublayer))
                {
                    sublayer.visible = checked;
                }
            }
        }

        self.sync_visibility();
    }

    /// Yalnızca düğümü gösterir: katman ya da grubun katmanları görünür,
    /// diğerleri gizlenir; alt katmanda katmanın diğer alt katmanları gizlenir.
    pub(super) fn show_only(&mut self, node: NodeId) {
        match node {
            NodeId::Group(group) => {
                let layers = self.layer_tree.layers_in(group);
                self.layer_tree.show_only(&layers);
                self.layer_tree.groups[group].visible = true;
            }
            NodeId::Layer(layer) => self.layer_tree.show_only(&[layer]),
            NodeId::Sublayer(index, only) => {
                self.layer_tree.reveal(index);

                if let Some(layer) = self.layers.get_mut(index) {
                    for (sublayer, entry) in layer.sublayers.iter_mut().enumerate() {
                        entry.visible = sublayer == only;
                    }
                }
            }
        }

        self.sync_visibility();
        self.log(format!("Yalnızca {} gösteriliyor.", self.node_name(node)));
    }

    /// Düğümün öğeleri: katmanın, alt katmanın ya da grubun bütün katmanlarının.
    pub(crate) fn node_features(&self, node: NodeId) -> Vec<FeatureRef> {
        let layer_features = |index: usize| {
            self.layers
                .get(index)
                .into_iter()
                .flat_map(move |layer| layer.features.iter())
                .map(move |feature| FeatureRef::new(index, feature.id))
        };

        match node {
            NodeId::Group(group) => self
                .layer_tree
                .layers_in(group)
                .into_iter()
                .flat_map(layer_features)
                .collect(),
            NodeId::Layer(index) => layer_features(index).collect(),
            NodeId::Sublayer(index, sublayer) => self
                .layers
                .get(index)
                .into_iter()
                .flat_map(|layer| layer.sublayer_features(sublayer))
                .map(|feature| FeatureRef::new(index, feature.id))
                .collect(),
        }
    }

    pub(super) fn zoom_to_node(&mut self, node: NodeId) {
        if let Some(bounds) = bounds_of(&self.layers, self.node_features(node)) {
            self.viewport.focus(bounds, 48.0, 9.0);
        }
    }

    pub(super) fn select_node(&mut self, node: NodeId) {
        let found = self.node_features(node);
        let count = found.len();

        self.selection.apply(SelectionMode::New, found);
        self.selection_changed(true);
        self.log(format!("{}: {count} öğe seçildi.", self.node_name(node)));
    }

    /// Düğümün ağaçta gösterilen adı.
    pub(crate) fn node_name(&self, node: NodeId) -> String {
        match node {
            NodeId::Group(group) => self
                .layer_tree
                .groups
                .get(group)
                .map_or_else(String::new, |group| group.name.clone()),
            NodeId::Layer(layer) => self
                .layers
                .get(layer)
                .map_or_else(String::new, |layer| layer.name.clone()),
            NodeId::Sublayer(layer, sublayer) => self
                .layers
                .get(layer)
                .and_then(|layer| layer.sublayers.get(sublayer))
                .map_or_else(String::new, |sublayer| sublayer.name.clone()),
        }
    }

    /// Çizimler katmanındaki bütün öğeleri siler.
    pub(super) fn clear_drawings(&mut self) {
        let removed = self
            .layers
            .get_mut(DRAWING_LAYER)
            .map(|layer| std::mem::take(&mut layer.features))
            .unwrap_or_default();

        self.selection.retain(|item| item.layer != DRAWING_LAYER);
        self.hover = None;
        self.sync_inspector();
        self.log(format!("{} çizim silindi.", removed.len()));
        self.forget(removed);
    }

    /// Satırın değerleri, sekmeyle ayrılmış: OBJECTID ve şemadaki alanlar.
    pub(super) fn row_text(&self, reference: FeatureRef) -> Option<String> {
        let (layer, feature) = reference.resolve(&self.layers)?;

        let values = (0..layer.schema.len())
            .map(|field| table::cell_text(&self.layers, layer, feature, field));

        Some(
            std::iter::once(feature.id.to_string())
                .chain(values)
                .collect::<Vec<_>>()
                .join("\t"),
        )
    }
}
