//! The spatial index brought up to the drawing (spatial.rs's Spatial).

use super::*;

impl Spatial {
    /// Reads every object of `doc` again: a drawing was opened, or the
    /// document's journal no longer reaches back to the store's mark.
    pub fn reload(&mut self, doc: &Document) {
        self.reloads += 1;
        *self.unicode_memo.get_mut() = UnicodeMemo::default();
        self.store.clear();
        if let Err(e) = self.store.set_label_defaults_json(&label_defaults_json()) {
            debug_assert!(false, "the kinds' label styles: {e}");
        }
        self.store
            .set_font(drawing_font(doc.settings().drawing_font));
        self.store.set_wall_view(self.wall_view_of(doc));
        self.blocks = doc.blocks().to_vec();
        self.store.set_blocks(core_blocks_in(
            &self.blocks,
            drawing_font(doc.settings().drawing_font),
        ));
        // Before the objects: a tagged space is drawn without its label at once.
        self.tagged_spaces.clear();
        self.sync_spaces(doc);
        let scale = self.sheet_view.as_ref().map(|v| v.annotation_scale);
        // The objects' records and their pieces on the machine's cores (docs/adr/1066 §4), put in their order.
        let threads = std::thread::available_parallelism()
            .map_or(1, |n| n.get())
            .clamp(1, 8);
        let all: Vec<&Entity> = doc.entities().collect();
        let settings = doc.settings();
        let records: Vec<_> = if all.len() >= 4096 && threads > 1 {
            let chunk = all.len().div_ceil(threads);
            std::thread::scope(|scope| {
                let handles: Vec<_> = all
                    .chunks(chunk)
                    .map(|part| {
                        scope.spawn(move || {
                            part.iter()
                                .filter_map(|e| {
                                    crate::viewport_scope::record_at(e, scale, settings)
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .flat_map(|h| h.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
                    .collect()
            })
        } else {
            all.iter()
                .filter_map(|e| crate::viewport_scope::record_at(e, scale, settings))
                .collect()
        };
        self.store.put_many_parallel(records, threads);
        self.store
            .set_hosts(crate::geometry_store::opening_hosts(doc, doc.entities()));
        // The masks are picked by their boundary only (docs/adr/0310 §4).
        self.store.set_masks(
            doc.entities()
                .filter(|e| e.base().look.wipeout.is_some())
                .map(|e| (f64::from(e.base().id), true)),
        );
        self.text_labelled.clear();
        self.sync_text_labelled(doc);
        self.mark = doc.change_mark();
        self.revision = Some(doc.revision());
        self.layers.clear();
        self.sync_layers_of(doc);
        self.rules.clear();
        self.timed = false;
        self.sync_times(doc, &[]);
        self.filters.clear();
        self.sync_filters(doc, &[], false);
        self.label_layers.clear();
        self.label_keys.clear();
        // Another drawing's labels were somewhere else.
        *self.prior.borrow_mut() = Default::default();
        let all: Vec<&Entity> = doc.entities().collect();
        self.sync_labels(doc, &all, true);
        self.sync_phases(doc);
        self.sync_sheet_boundary();
    }

    /// The objects the project's phase view hides (docs/adr/0346 §2): every object again while a view other than
    /// Tümü is set (an object's phase may come from its wall or its tag's object), none to do otherwise.
    /// Kat görünümü (docs/adr/0715) joins it: the levels it hides are hidden as well, the level it draws faint is
    /// snapped to only. A sheet's map edited in place shows its own level instead (docs/adr/0716).
    pub(super) fn sync_phases(&mut self, doc: &Document) {
        self.isolation_version = doc.isolation_version();
        // The design options not shown (docs/adr/0788 §4): hidden, their walls joining nothing, their openings cutting
        // nothing.
        let options: Vec<f64> = doc
            .option_hidden_slots(&self.option_view)
            .into_iter()
            .map(|s| f64::from(s.0))
            .collect();
        // The objects the phase view hides (docs/adr/0346 §2), its walls and openings left out of the joins and cuts
        // too (docs/adr/8039 §2): a new door in an existing wall leaves the existing plan's wall whole.
        let phase_view = doc
            .settings()
            .arch
            .as_ref()
            .and_then(|a| a.phase_view)
            .unwrap_or_default();
        let phased: Vec<(f64, bool)> = if phase_view == kentos_commands::PhaseView::All {
            Vec::new()
        } else {
            let by_uid = |u: &str| {
                Uuid::parse_str(u)
                    .ok()
                    .and_then(|u| doc.slot_of(u))
                    .and_then(|s| doc.get(s))
            };
            doc.entities()
                .filter(|e| e.look_in(phase_view, by_uid) == kentos_commands::PhaseLook::Hidden)
                .map(|e| {
                    let joins = matches!(
                        e,
                        kentos_commands::Entity::Wall(_) | kentos_commands::Entity::Opening(_)
                    );
                    (f64::from(e.base().id), joins)
                })
                .collect()
        };
        // Tadilat projesi (docs/adr/8039 §5): Mimarlar Odası's three techniques; a closed opening fills its wall, so it
        // cuts nothing either.
        let renovation = (phase_view == kentos_commands::PhaseView::Renovation).then(|| {
            use kentos_commands::{Entity, RenovationMark as M};
            let by_uid = |u: &str| {
                Uuid::parse_str(u)
                    .ok()
                    .and_then(|u| doc.slot_of(u))
                    .and_then(|s| doc.get(s))
            };
            let (mut added, mut infill, mut cut_in) = (Vec::new(), Vec::new(), Vec::new());
            for e in doc.entities() {
                let id = f64::from(e.base().id);
                match (e, e.renovation_mark(by_uid)) {
                    (Entity::Wall(_), M::Added) => added.push(id),
                    (Entity::Opening(_), M::Infill) => infill.push(id),
                    (Entity::Opening(_), M::CutIn) => cut_in.push(id),
                    _ => {}
                }
            }
            (added, infill, cut_in)
        });
        let out: Vec<f64> = options
            .iter()
            .copied()
            .chain(phased.iter().filter(|p| p.1).map(|p| p.0))
            .chain(renovation.iter().flat_map(|r| r.1.iter().copied()))
            .collect();
        if !(out.is_empty() && self.store.no_option_out()) {
            self.store.set_option_out(out);
        }
        self.store
            .set_renovation(renovation.map(|(added, infill, cut_in)| {
                kentos_geometry_core::store::Renovation::new(added, infill, cut_in)
            }));
        // A sheet's map edited in place shows its own level (docs/adr/0716), not the session's.
        let (view, active) = match &self.sheet_view {
            Some(v) => match &v.level {
                Some(l) => (
                    if l.below {
                        crate::level_view::LevelView::Below
                    } else {
                        crate::level_view::LevelView::Active
                    },
                    Some(l.id.clone()),
                ),
                None => (crate::level_view::LevelView::All, None),
            },
            None => (self.level_view, self.active_level.clone()),
        };
        // A sheet's roof plan (docs/adr/8044 §7): every roof whole, the levels' other objects out.
        let roof_plan = self
            .sheet_view
            .as_ref()
            .and_then(|v| v.level.as_ref())
            .is_some_and(|l| l.roof);
        let mut looks = if roof_plan {
            crate::level_view::roof_plan(doc)
        } else {
            crate::level_view::looks(doc, view, active.as_deref())
        };
        let ceiling = match &self.sheet_view {
            Some(v) => v
                .ceiling
                .map(|r| (v.level.as_ref().map(|l| l.id.as_str()), r)),
            None => self.ceiling.as_ref().map(|(id, r)| (id.as_deref(), *r)),
        };
        if let Some((level, range)) = ceiling {
            looks = crate::level_view::LevelLooks {
                hidden: crate::ceiling_plan::hidden(doc, level, range),
                ..Default::default()
            };
        }
        if !self.isolation_ignored && doc.objects_isolated() {
            looks.hidden.extend(
                doc.entities()
                    .filter(|e| !doc.isolation_shown(Slot(e.base().id)))
                    .map(|e| e.base().id),
            );
            looks.hidden.sort_unstable();
            looks.hidden.dedup();
        }
        // A roof over its own plan's cut is drawn dashed as a slab of the level above is (docs/adr/8044 §3).
        let dashed: Vec<u32> = looks.overhead.iter().chain(&looks.roofs).copied().collect();
        self.sync_upper(doc, &looks.upper, &dashed);
        // What is faint and what is seen from above or below is snapped to, never picked.
        let unpicked = |l: &crate::level_view::LevelLooks| {
            l.faded
                .iter()
                .chain(&l.upper)
                .chain(&l.overhead)
                .map(|&id| f64::from(id))
                .collect::<Vec<_>>()
        };
        if self.sheet_view.is_some() {
            self.elsewhere.clear();
            let shown = crate::level_view::LevelLooks {
                hidden: looks.hidden,
                faded: looks.faded,
                upper: looks.upper,
                overhead: looks.overhead,
                roofs: looks.roofs,
                elsewhere: Vec::new(),
            };
            let mut hidden = crate::viewport_scope::hidden_entities(doc);
            hidden.extend(shown.hidden.iter().map(|&id| f64::from(id)));
            hidden.extend(options.iter().copied());
            self.store.set_phase_hidden(hidden);
            self.store.set_unpicked(unpicked(&shown));
            if *self.level_looks != shown {
                self.level_looks = Arc::new(shown);
                self.level_version += 1;
            }
            return;
        }
        self.elsewhere = looks.elsewhere.iter().copied().collect();
        let shown = crate::level_view::LevelLooks {
            hidden: looks.hidden,
            faded: looks.faded,
            upper: looks.upper,
            overhead: looks.overhead,
            roofs: looks.roofs,
            elsewhere: Vec::new(),
        };
        if *self.level_looks != shown {
            self.level_looks = Arc::new(shown);
            self.level_version += 1;
        }
        if self.level_looks.faded.is_empty()
            && self.level_looks.upper.is_empty()
            && self.level_looks.overhead.is_empty()
        {
            if !self.store.no_unpicked() {
                self.store.set_unpicked(std::iter::empty());
            }
        } else {
            self.store.set_unpicked(unpicked(&self.level_looks));
        }
        let levels = self
            .level_looks
            .hidden
            .iter()
            .map(|&id| f64::from(id))
            .chain(options.iter().copied());
        if phase_view == kentos_commands::PhaseView::All {
            if self.level_looks.hidden.is_empty() && options.is_empty() {
                if !self.store.no_phase_hidden() {
                    self.store.set_phase_hidden(std::iter::empty());
                }
            } else {
                self.store.set_phase_hidden(levels);
            }
            return;
        }
        let hidden: Vec<f64> = phased.iter().map(|p| p.0).chain(levels).collect();
        self.store.set_phase_hidden(hidden);
    }

    /// Puts the stairs of `upper` as the plan of the level above theirs shows them (docs/adr/0724 §4), the slabs and
    /// roofs of `overhead` dashed as a plan under them shows them (docs/adr/8012 step 3, 8044 §3), and those that left either
    /// as their own level's plan does; one put again by a sync came back as its own plan's and is put once more. Their
    /// labels' texts come again with them.
    pub(super) fn sync_upper(&mut self, doc: &Document, upper: &[u32], overhead: &[u32]) {
        let now: HashSet<u32> = upper.iter().copied().collect();
        let over: HashSet<u32> = overhead.iter().copied().collect();
        let seen_across = |store: &Store, id: u32| {
            store.get(f64::from(id)).is_some_and(|it| match &it.shape {
                Shape::Stair { stair, .. } => stair.upper,
                Shape::Space { space, .. } => space.slab.as_ref().is_some_and(|l| l.overhead),
                Shape::Roof { roof, .. } => roof.overhead,
                _ => false,
            })
        };
        let mut again: Vec<u32> = now
            .iter()
            .chain(&over)
            .copied()
            .filter(|&id| !seen_across(&self.store, id))
            .collect();
        again.extend(self.upper.iter().copied().filter(|id| !now.contains(id)));
        again.extend(
            self.overhead
                .iter()
                .copied()
                .filter(|id| !over.contains(id)),
        );
        self.upper = now;
        self.overhead = over;
        if again.is_empty() {
            return;
        }
        again.sort_unstable();
        again.dedup();
        let scale = self.sheet_view.as_ref().map(|v| v.annotation_scale);
        let entities: Vec<&Entity> = again.iter().filter_map(|&id| doc.get(Slot(id))).collect();
        let (upper, overhead) = (&self.upper, &self.overhead);
        let records: Vec<_> = entities
            .iter()
            .filter_map(|e| {
                let (id, layer, label, mut shape) =
                    crate::viewport_scope::record_at(e, scale, doc.settings())?;
                match &mut shape {
                    Shape::Stair { stair, .. } => stair.upper = upper.contains(&e.base().id),
                    Shape::Space { space, .. } => {
                        if let Some(look) = space.slab.as_mut() {
                            look.overhead = overhead.contains(&e.base().id);
                        }
                    }
                    Shape::Roof { roof, .. } => roof.overhead = overhead.contains(&e.base().id),
                    _ => {}
                }
                Some((id, layer, label, shape))
            })
            .collect();
        self.store.put_many(records);
        self.sync_labels(doc, &entities, false);
    }

    /// Brings the store up to date with `doc`: the block definitions and the
    /// objects touched since the last sync, and the layer table, when they
    /// changed. No object is read while the document's revision and journal
    /// are where they were.
    pub fn sync(&mut self, doc: &Document) {
        // The definitions first, whatever else moved: another editor's change of
        // them moves neither the journal nor the revision (docs/adr/0144 §5).
        self.store
            .set_font(drawing_font(doc.settings().drawing_font));
        let blocks = doc.blocks();
        if blocks.len() != self.blocks.len()
            || blocks
                .iter()
                .zip(&self.blocks)
                .any(|(a, b)| !Arc::ptr_eq(a, b))
        {
            self.blocks = blocks.to_vec();
            self.store.set_blocks(core_blocks_in(
                &self.blocks,
                drawing_font(doc.settings().drawing_font),
            ));
        }
        let mark = doc.change_mark();
        if mark == self.mark && self.revision == Some(doc.revision()) {
            if self.isolation_version != doc.isolation_version() {
                self.sync_phases(doc);
            }
            // An extension's answers came for labels and filters that call its function: those layers' texts and
            // filters are worked out again.
            let answers = crate::label_texts::answers_generation();
            if answers != self.answers_seen {
                self.answers_seen = answers;
                self.sync_labels(doc, &[], false);
                self.refilter_external(doc);
            }
            return;
        }
        self.store
            .set_font(drawing_font(doc.settings().drawing_font));
        // Walls at the detail the settings say now (docs/adr/0339 §4); the same view expands none again.
        self.store.set_wall_view(self.wall_view_of(doc));
        match doc.changes_since(self.mark) {
            Changes::All => self.reload(doc),
            Changes::Slots(slots) => {
                // Each slot once, in slot order: new objects go in in the
                // order they were made (slots are given in turn).
                let mut slots = slots.to_vec();
                slots.sort_unstable();
                slots.dedup();
                let mut gone = Vec::new();
                let mut changed = Vec::with_capacity(slots.len());
                for slot in slots {
                    match doc.get(slot) {
                        Some(entity) => changed.push(entity),
                        None => gone.push(f64::from(slot.0)),
                    }
                }
                // Objects new to the store on a filtered layer, when the change is this editor's (one from
                // outside moves the journal, not the revision): those the filter leaves out are said.
                let local = self.revision != Some(doc.revision());
                let fresh: Vec<&Entity> = if local {
                    changed
                        .iter()
                        .copied()
                        .filter(|e| {
                            doc.layers()
                                .get(&e.base().layer_id)
                                .is_some_and(|n| n.filter.is_some())
                                && self.store.get(f64::from(e.base().id)).is_none()
                        })
                        .collect()
                } else {
                    Vec::new()
                };
                self.store.remove(&gone);
                // A changed object's labels are placed afresh: the last places are kept only for a view that moved
                // (an undone label move would otherwise stay where the move put it).
                {
                    let mut prior = self.prior.borrow_mut();
                    for e in &changed {
                        prior.forget(f64::from(e.base().id));
                    }
                    for id in &gone {
                        prior.forget(*id);
                    }
                }
                let scale = self.sheet_view.as_ref().map(|v| v.annotation_scale);
                for entity in &changed {
                    match crate::viewport_scope::record_at(entity, scale, doc.settings()) {
                        Some(record) => {
                            self.store.put_many(std::iter::once(record));
                        }
                        None => self.store.remove(&[f64::from(entity.base().id)]),
                    }
                }
                // The openings put, in their walls (docs/adr/0341 §2).
                self.store.set_hosts(crate::geometry_store::opening_hosts(
                    doc,
                    changed.iter().copied(),
                ));
                self.store.set_masks(
                    changed
                        .iter()
                        .map(|e| (f64::from(e.base().id), e.base().look.wipeout.is_some())),
                );
                self.sync_text_labelled(doc);
                self.sync_spaces(doc);
                self.mark = mark;
                self.revision = Some(doc.revision());
                self.sync_layers_of(doc);
                self.sync_times(doc, &changed);
                self.sync_filters(doc, &changed, !gone.is_empty());
                self.sync_labels(doc, &changed, false);
                self.sync_phases(doc);
                self.sync_sheet_boundary();
                for e in fresh {
                    if self.store.filter_shown(f64::from(e.base().id)) {
                        continue;
                    }
                    let layer = &e.base().layer_id;
                    match self.hidden_new.iter_mut().find(|(l, _)| l == layer) {
                        Some((_, n)) => *n += 1,
                        None => self.hidden_new.push((layer.clone(), 1)),
                    }
                }
            }
        }
    }
}
