//! Layer filters, times and ghosts (spatial.rs's Spatial).

use super::*;

impl Spatial {
    /// The filters that call an extension's function, worked out again whole (its answers came): forgotten, then
    /// filtered as a filter just changed; the filtered layers drawn again (`filters_version`).
    pub(super) fn refilter_external(&mut self, doc: &Document) {
        let calling: Vec<String> = self
            .filters
            .iter()
            .filter(|(_, f)| {
                f.filter
                    .expression
                    .as_deref()
                    .is_some_and(|e| e.contains("ext."))
            })
            .map(|(id, _)| id.clone())
            .collect();
        if calling.is_empty() {
            return;
        }
        for id in &calling {
            self.filters.remove(id);
        }
        self.sync_filters(doc, &[], true);
        self.filters_version = self.filters_version.wrapping_add(1);
    }

    /// How many times a filter calling an extension's function was worked out again with new answers.
    pub fn filters_version(&self) -> u64 {
        self.filters_version
    }

    /// The layers' filters' marks (docs/adr/0211 §3): a layer whose filter
    /// changed (or that has one since the store was emptied) whole, then the
    /// objects just put that are on a filtered layer; an object put off one
    /// is let in again. The layers' counts follow when anything moved
    /// (`removed`: objects went).
    pub(super) fn sync_filters(&mut self, doc: &Document, put: &[&Entity], removed: bool) {
        let next: std::collections::HashMap<String, LayerFilter> = doc
            .layers()
            .leaves()
            .into_iter()
            .filter(|l| l.service.is_none())
            .filter_map(|l| l.filter.clone().map(|f| (l.id.clone(), f)))
            .collect();
        let gone: Vec<String> = self
            .filters
            .keys()
            .filter(|id| !next.contains_key(*id))
            .cloned()
            .collect();
        for id in gone {
            self.filters.remove(&id);
            let ids: Vec<f64> = doc.layer_slots(&id).map(|(_, s)| f64::from(s.0)).collect();
            self.store
                .set_filtered(ids.into_iter().map(|id| (id, false)));
        }
        // Another drawing unit compares the conditions' lengths and areas in it (docs/adr/0165 §2).
        let unit = reading_unit(doc.settings());
        let whole: Vec<String> = next
            .iter()
            .filter(|(id, f)| {
                self.filters.get(*id).map(|x| (&x.filter, x.unit)) != Some((*f, unit))
            })
            .map(|(id, _)| id.clone())
            .collect();
        for id in &whole {
            let filter = next[id].clone();
            let compiled = compile_filter(&filter, unit);
            // A list: only its objects can pass. It is turned into slots once (the document's index
            // of persistent ids), and the layer's other objects are left out unread (docs/adr/0211 §6).
            let listed: Option<HashSet<Slot, BuildHasherDefault<SlotHasher>>> = compiled
                .as_ref()
                .ok()
                .and_then(CompiledFilter::listed)
                .map(|ids| {
                    ids.iter()
                        .filter_map(|u| doc.slot_of(Uuid::from_bytes(u.0)))
                        .collect()
                });
            // Without a condition the list alone decides: nothing is read. With one, it is asked
            // only of the listed objects.
            let condition = compiled.as_ref().is_ok_and(CompiledFilter::has_condition);
            let fails = compiled.is_err();
            self.filters.insert(
                id.clone(),
                Filtered {
                    filter,
                    unit,
                    compiled,
                    passed: 0,
                    total: doc.count(id),
                },
            );
            let mut marks: Vec<(f64, bool)> = Vec::with_capacity(doc.count(id));
            let mut asked: Vec<&Entity> = Vec::new();
            for (_, slot) in doc.layer_slots(id) {
                let at = f64::from(slot.0);
                // A condition that does not compile lets nothing through (docs/adr/0211 §3).
                if fails || listed.as_ref().is_some_and(|l| !l.contains(&slot)) {
                    marks.push((at, true));
                } else if !condition {
                    marks.push((at, false));
                } else if let Some(e) = doc.get(slot) {
                    asked.push(e);
                }
            }
            let listed_in = marks.iter().filter(|(_, left)| !left).count();
            self.store.set_filtered(marks);
            // The whole layer asked: its count is what passed, no second pass over it.
            let passed = listed_in + self.filter_objects(doc, &asked, id);
            if let Some(f) = self.filters.get_mut(id) {
                f.passed = passed;
            }
        }
        let mut off = Vec::new();
        if !put.is_empty() {
            let mut by_layer: std::collections::HashMap<&str, Vec<&Entity>> =
                std::collections::HashMap::new();
            let mut left = Vec::new();
            for e in put {
                let layer = e.base().layer_id.as_str();
                if whole.iter().any(|w| w == layer) {
                    continue;
                }
                let Some(f) = self.filters.get(layer) else {
                    off.push(f64::from(e.base().id));
                    continue;
                };
                // The list first, by the object's persistent id; the condition then.
                let listed = match &f.compiled {
                    Err(_) => false,
                    Ok(c) => c.listed().is_none_or(|ids| {
                        doc.uid(Slot(e.base().id))
                            .is_some_and(|u| ids.contains(&EntityId(*u.as_bytes())))
                    }),
                };
                if listed {
                    by_layer.entry(layer).or_default().push(e);
                } else {
                    left.push((f64::from(e.base().id), true));
                }
            }
            self.store.set_filtered(left);
            for (layer, list) in by_layer {
                let layer = layer.to_owned();
                self.filter_objects(doc, &list, &layer);
            }
            self.store.set_filtered(off.iter().map(|&id| (id, false)));
        }
        if !put.is_empty() || removed {
            self.recount(doc);
        }
    }

    /// The marks of `list`, listed objects of filtered layer `layer`, into the store by the layer's
    /// condition; how many of them pass.
    pub(super) fn filter_objects(
        &mut self,
        doc: &Document,
        list: &[&Entity],
        layer: &str,
    ) -> usize {
        let Some(f) = self.filters.get(layer) else {
            return 0;
        };
        let out: Vec<(f64, bool)> = match &f.compiled {
            // A condition that does not compile lets nothing through (docs/adr/0211 §3).
            Err(_) => list
                .iter()
                .map(|e| (f64::from(e.base().id), true))
                .collect(),
            Ok(c) => {
                let names = |id: &str| {
                    doc.layers()
                        .get(id)
                        .map_or_else(|| id.to_owned(), |n| n.name.clone())
                };
                let store = &self.store;
                let met = c.condition(list, &names, |i| {
                    store.get(f64::from(list[i].base().id)).map(|it| &it.shape)
                });
                list.iter()
                    .zip(met)
                    .map(|(e, p)| (f64::from(e.base().id), !p))
                    .collect()
            }
        };
        let passed = out.iter().filter(|(_, left)| !left).count();
        self.store.set_filtered(out);
        passed
    }

    /// Each filtered layer's objects that pass, and all of them (Katmanlar's counts).
    pub(super) fn recount(&mut self, doc: &Document) {
        let store = &self.store;
        for (id, f) in self.filters.iter_mut() {
            let mut passed = 0;
            let mut total = 0;
            for (_, s) in doc.layer_slots(id) {
                total += 1;
                passed += usize::from(store.filter_shown(f64::from(s.0)));
            }
            (f.passed, f.total) = (passed, total);
        }
    }

    /// Whether the object passes its layer's filter (always without one).
    pub fn filter_shown(&self, slot: Slot) -> bool {
        self.store.filter_shown(f64::from(slot.0))
    }

    /// Whether the view shows the object: it passes its layer's filter and shows at the slider's window.
    pub fn view_shown(&self, slot: Slot) -> bool {
        self.store.view_shown(f64::from(slot.0))
    }

    /// A filtered layer's objects that pass its filter, and all of them; none without a filter.
    pub fn filter_counts(&self, layer: &str) -> Option<(usize, usize)> {
        self.filters.get(layer).map(|f| (f.passed, f.total))
    }

    /// Why a layer's filter lets nothing through: its condition does not compile.
    pub fn filter_error(&self, layer: &str) -> Option<&str> {
        self.filters
            .get(layer)
            .and_then(|f| f.compiled.as_ref().err())
            .map(String::as_str)
    }

    /// The temporal layers' objects' times (docs/adr/0210 §6): a layer whose
    /// time setting changed (or that has one since the store was emptied)
    /// whole, then the objects just put that are on a temporal layer, each
    /// from its start and end attributes; an object put off a temporal layer
    /// loses its time.
    pub(super) fn sync_times(&mut self, doc: &Document, put: &[&Entity]) {
        let next: std::collections::HashMap<String, LayerTime> = doc
            .layers()
            .leaves()
            .into_iter()
            .filter(|l| l.service.is_none())
            .filter_map(|l| l.time.clone().map(|t| (l.id.clone(), t)))
            .collect();
        let gone: Vec<String> = self
            .rules
            .keys()
            .filter(|id| !next.contains_key(*id))
            .cloned()
            .collect();
        for id in gone {
            let ids: Vec<f64> = doc.by_layer(&id).map(|e| f64::from(e.base().id)).collect();
            self.store.set_recorded([], ids.iter().copied());
            self.store.set_times(ids.into_iter().map(|id| (id, None)));
        }
        let whole: Vec<String> = next
            .iter()
            .filter(|(id, t)| self.rules.get(*id) != Some(*t))
            .map(|(id, _)| id.clone())
            .collect();
        self.rules = next;
        for id in &whole {
            let list: Vec<&Entity> = doc.by_layer(id).collect();
            self.time(&list, id);
        }
        if put.is_empty() {
            return;
        }
        let mut by_layer: std::collections::HashMap<&str, Vec<&Entity>> =
            std::collections::HashMap::new();
        let mut off = Vec::new();
        for e in put {
            let layer = e.base().layer_id.as_str();
            if whole.iter().any(|w| w == layer) {
                continue;
            }
            if self.rules.contains_key(layer) {
                by_layer.entry(layer).or_default().push(e);
            } else if self.timed {
                off.push(f64::from(e.base().id));
            }
        }
        for (layer, list) in by_layer {
            let layer = layer.to_owned();
            self.time(&list, &layer);
        }
        self.store.set_recorded([], off.iter().copied());
        self.store.set_times(off.into_iter().map(|id| (id, None)));
    }

    /// The times of `list`, objects of temporal layer `layer`, into the store.
    pub(super) fn time(&mut self, list: &[&Entity], layer: &str) {
        let Some(rule) = self.rules.get(layer) else {
            return;
        };
        if list.is_empty() {
            return;
        }
        let ranged = rule.end.is_some();
        let core = kentos_geometry_core::time::Rule {
            ranged,
            cumulative: rule.cumulative,
        };
        let (times, _) = kentos_geometry_core::time::layer_times(
            core,
            list.iter().map(|e| {
                let attrs = &e.base().attrs;
                (
                    attrs.get(&rule.start).map(String::as_str),
                    rule.end
                        .as_ref()
                        .and_then(|k| attrs.get(k))
                        .map(String::as_str),
                )
            }),
        );
        let ids: Vec<f64> = list.iter().map(|e| f64::from(e.base().id)).collect();
        // The versions' system time (docs/adr/0537): a layer recording them gives each its interval.
        match &rule.recorded_start {
            Some(start) => {
                let read = |e: &Entity, key: Option<&String>| {
                    key.and_then(|k| e.base().attrs.get(k))
                        .map_or(kentos_geometry_core::time::Read::Empty, |v| {
                            kentos_geometry_core::time::read(v)
                        })
                };
                let recorded = list.iter().map(|e| {
                    kentos_geometry_core::time::recorded_interval(
                        read(e, Some(start)),
                        read(e, rule.recorded_end.as_ref()),
                    )
                });
                self.store
                    .set_recorded(ids.iter().copied().zip(recorded), []);
            }
            None => self.store.set_recorded([], ids.iter().copied()),
        }
        self.store.set_times(ids.into_iter().zip(times));
        self.timed = true;
    }

    /// The day the drawing is shown as known (docs/adr/0537): the versions not known then are left out; none ends it.
    pub fn set_known_at(&mut self, at: Option<f64>) {
        self.store.set_known_at(at);
    }

    /// The time slider's window (docs/adr/0210 §5): queries leave out the
    /// temporal layers' objects it does not show; none ends the filter.
    pub fn set_time_window(&mut self, window: Option<kentos_geometry_core::time::Window>) {
        self.store.set_time_window(window);
    }

    /// Whether the object shows at the slider's window (always without one, or for an object without a time).
    pub fn time_shown(&self, slot: Slot) -> bool {
        self.store.time_shown(f64::from(slot.0))
    }

    /// How many objects on shown layers have a time, and their extent (the slider's range).
    pub fn time_summary(&self) -> (usize, Option<(f64, f64)>) {
        self.store.time_summary()
    }

    /// Sends the objects whose label a text writes when they differ from
    /// those sent last: they show no label of their own (docs/adr/0175 §4).
    pub(super) fn sync_text_labelled(&mut self, doc: &Document) {
        let now = doc.text_labelled();
        if now != self.text_labelled {
            let ids: Vec<f64> = now.iter().map(|slot| f64::from(slot.0)).collect();
            self.store.set_text_labelled(&ids);
            self.text_labelled = now;
        }
    }

    /// The active view's theme (docs/adr/0523 §2): what is picked and snapped to follows its layer state;
    /// none, the drawing's tree. Sent at once.
    pub fn set_theme(&mut self, doc: &Document, theme: Option<kentos_commands::LayerState>) {
        if self.theme != theme {
            self.theme = theme;
            self.sync_layers_of(doc);
        }
    }

    /// The rows round a bound layer's part that only hold room for the labels near its edge (docs/adr/0578 §1); none
    /// takes them away. The labels are placed again against them.
    pub fn set_ghosts(
        &mut self,
        layer: &str,
        ghosts: Vec<(Shape, Option<kentos_geometry_core::time::Time>)>,
    ) {
        self.store.set_ghosts_timed(layer, ghosts);
        *self.prior.borrow_mut() = Default::default();
    }

    /// A layer's obstacle-only neighbours with their times (a copy of the drawing at another scale takes them,
    /// docs/adr/0636 §2).
    pub fn ghosts_of(&self, layer: &str) -> Vec<(Shape, Option<kentos_geometry_core::time::Time>)> {
        self.store.ghosts_of(layer)
    }

    /// Takes every layer's obstacle-only neighbours away (another drawing).
    pub fn clear_all_ghosts(&mut self) {
        self.store.clear_ghosts();
        *self.prior.borrow_mut() = Default::default();
    }

    /// How many obstacle-only neighbours the store holds, of every layer.
    pub fn ghost_total(&self) -> usize {
        self.store.ghost_count(None)
    }

    /// How many obstacle-only neighbours the layer has in the store.
    pub fn ghost_count(&self, layer: &str) -> usize {
        self.store.ghost_count(Some(layer))
    }
}
