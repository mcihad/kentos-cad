//! The Formlar window's events (step.rs sorts them): actions and other content, lookups and related lists, the items' order and the windows beside the designer.

use super::step::{Stepped, edited};
use super::*;

impl App {
    /// A divider, an action, attachments, a location, and an item copied or mirrored.
    pub(super) fn forms_actions_step(
        &mut self,
        mut w: Window,
        event: Event,
        fields: Vec<LayerField>,
        chosen_item: Option<String>,
    ) -> Stepped {
        match event {
            Event::AddDivider => {
                let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                let id = kentos_forms::item_id_of("bolucu", &taken);
                let item = FormItem::Divider {
                    id: id.clone(),
                    label: None,
                    visible_when: None,
                };
                edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                w.item = Some(id);
            }
            Event::AddAction => {
                let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                let id = kentos_forms::item_id_of("eylem", &taken);
                let item = FormItem::Action {
                    id: id.clone(),
                    label: "Öznitelik hesapla".into(),
                    kind: kentos_commands::ActionKind::Tool,
                    tool: Some("attributes.calculate".into()),
                    step: None,
                    runs: kentos_commands::ActionRuns::Auto,
                    pin: None,
                    visible_when: None,
                };
                edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                w.item = Some(id);
            }
            // An extension's tool is pinned to the extension installed now (docs/adr/8057 §12); choosing it
            // again pins it again.
            Event::PinnedTool(tool) => {
                if let Some(id) = chosen_item.clone() {
                    let pinned = self.tool_pin_of(&tool);
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Action { tool: t, pin, .. }) =
                            find_mut(&mut b.items, &id)
                        {
                            *t = Some(tool.clone());
                            *pin = pinned.clone();
                        }
                    });
                }
            }
            // An action's kind: its target follows it (docs/adr/0442 §5).
            Event::ActionKind(kind) => {
                if let Some(id) = chosen_item.clone() {
                    let first_step = w
                        .body
                        .as_ref()
                        .and_then(|b| b.workflow.as_ref())
                        .and_then(|f| f.steps.first())
                        .map(|s| s.label.clone());
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Action {
                            kind: k,
                            tool,
                            step,
                            runs,
                            pin,
                            ..
                        }) = find_mut(&mut b.items, &id)
                        {
                            *k = kind;
                            *tool = (kind == kentos_commands::ActionKind::Tool).then(|| {
                                tool.clone()
                                    .unwrap_or_else(|| "attributes.calculate".into())
                            });
                            *step = (kind == kentos_commands::ActionKind::Step)
                                .then(|| step.clone().or_else(|| first_step.clone()))
                                .flatten();
                            if kind != kentos_commands::ActionKind::Tool {
                                *runs = kentos_commands::ActionRuns::Auto;
                                *pin = None;
                            }
                        }
                    });
                }
            }
            Event::ActionStep(label) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Action { step, .. }) = find_mut(&mut b.items, &id) {
                            *step = Some(label.clone());
                        }
                    });
                }
            }
            Event::ActionRuns(where_) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Action { runs, .. }) = find_mut(&mut b.items, &id) {
                            *runs = where_;
                        }
                    });
                }
            }
            Event::AddAttachments => {
                let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                let id = kentos_forms::item_id_of("ekler", &taken);
                let item = FormItem::Attachments {
                    id: id.clone(),
                    label: Some("Ekler".into()),
                    accept: kentos_commands::AttachmentAccept::Any,
                    min: None,
                    max: None,
                    visible_when: None,
                };
                edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                w.item = Some(id);
            }
            Event::AddLocation => {
                let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                let id = kentos_forms::item_id_of("konum", &taken);
                let item = FormItem::Location {
                    id: id.clone(),
                    label: Some("Konum".into()),
                    visible_when: None,
                };
                edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                w.item = Some(id);
            }
            Event::Accept(to) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Attachments { accept, .. }) =
                            find_mut(&mut b.items, &id)
                        {
                            *accept = to;
                        }
                    });
                }
            }
            Event::CopyItem => {
                if let Some(item) = chosen_item
                    .as_deref()
                    .and_then(|id| w.body.as_ref().and_then(|b| find(&b.items, id)))
                {
                    self.form_clipboard = Some((item.clone(), fields.clone()));
                    self.say(
                        Level::Info,
                        "Öğe kopyalandı; bu ya da başka bir formda Yapıştır'a basın.",
                    );
                }
            }
            Event::PasteItem => {
                if let Some((item, from)) = self.form_clipboard.clone()
                    && let Some(body) = w.body.as_ref()
                {
                    match pasted(body, item, &from, &fields) {
                        Ok(item) => {
                            let id = item.id().to_owned();
                            let tab = matches!(item, FormItem::Tab { .. });
                            edited(&mut w, &|b| {
                                if tab {
                                    b.items.push(item.clone());
                                } else {
                                    place(b, chosen_item.as_deref(), item.clone());
                                }
                            });
                            w.item = Some(id);
                        }
                        Err(why) => self.warn(why),
                    }
                }
            }
            Event::AddMirror => {
                if let Some(id) = chosen_item.clone() {
                    let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                    let source = w.body.as_ref().and_then(|b| match find(&b.items, &id) {
                        Some(FormItem::Field(f)) if !f.mirror => Some(f.clone()),
                        _ => None,
                    });
                    if let Some(f) = source {
                        let mirror_id =
                            kentos_forms::item_id_of(&format!("{}-yansima", f.id), &taken);
                        let mut m =
                            kentos_commands::FormField::new(mirror_id.clone(), f.field.clone());
                        m.label = f.label.clone();
                        m.mirror = true;
                        let item = FormItem::Field(m);
                        edited(&mut w, &|b| place(b, Some(id.as_str()), item.clone()));
                        w.item = Some(mirror_id);
                    }
                }
            }
            _ => return Stepped::Other(w),
        }
        Stepped::Kept(w)
    }

    /// A lookup's source, its matches and a related list's columns.
    pub(super) fn forms_lookup_step(
        &mut self,
        mut w: Window,
        event: Event,
        _fields: Vec<LayerField>,
        chosen_item: Option<String>,
    ) -> Stepped {
        match event {
            Event::Suggest(on) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id) {
                            f.suggest = on;
                        }
                    });
                }
            }
            Event::LookupLayer(layer) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id) {
                            f.lookup = layer.clone().map(|layer| kentos_commands::FormLookup {
                                layer,
                                key: kentos_commands::LOOKUP_UID.into(),
                                ..kentos_commands::FormLookup::default()
                            });
                        }
                    });
                }
            }
            Event::LookupKey(key) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id)
                            && let Some(l) = f.lookup.as_mut()
                        {
                            l.key = key.clone();
                        }
                    });
                }
            }
            Event::LookupLabel(label) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id)
                            && let Some(l) = f.lookup.as_mut()
                        {
                            l.label = label.clone();
                        }
                    });
                }
            }
            Event::Lookup(edit) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id)
                            && let Some(l) = f.lookup.as_mut()
                        {
                            edit.apply(l);
                        }
                    });
                }
            }
            Event::MinSearch(text) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id) {
                            f.min_search = text.trim().parse::<u32>().ok().filter(|n| *n > 0);
                        }
                    });
                }
            }
            Event::AddMatch => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id)
                            && let Some(l) = f.lookup.as_mut()
                        {
                            l.matches.push(kentos_commands::LookupMatch {
                                field: String::new(),
                                record: String::new(),
                                fold: false,
                            });
                        }
                    });
                }
            }
            Event::MatchField(i, key) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id)
                            && let Some(m) = f.lookup.as_mut().and_then(|l| l.matches.get_mut(i))
                        {
                            m.field = key.clone();
                        }
                    });
                }
            }
            Event::MatchRecord(i, key) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id)
                            && let Some(m) = f.lookup.as_mut().and_then(|l| l.matches.get_mut(i))
                        {
                            m.record = key.clone();
                        }
                    });
                }
            }
            Event::RemoveMatch(i) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id)
                            && let Some(l) = f.lookup.as_mut()
                            && i < l.matches.len()
                        {
                            l.matches.remove(i);
                        }
                    });
                }
            }
            Event::RelatedLayer(layer) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Related {
                            layer: l, field, ..
                        }) = find_mut(&mut b.items, &id)
                        {
                            *l = layer.clone();
                            field.clear();
                        }
                        if let Some(FormItem::Related { columns, .. }) = find_mut(&mut b.items, &id)
                        {
                            columns.clear();
                        }
                    });
                }
            }
            Event::ShowInKind(code) => {
                if let (Some(id), Some(sorter)) = (chosen_item.clone(), self.forms_sorter()) {
                    let rule = Rule::Visible(id);
                    let now = w.body.as_ref().and_then(|b| rule_text(b, &rule));
                    if let Some(mut kinds) = kinds_of_rule(now.as_deref(), &sorter.0) {
                        if let Some(i) = kinds.iter().position(|k| *k == code) {
                            kinds.remove(i);
                        } else {
                            kinds.push(code);
                            kinds.sort_by_key(|k| sorter.1.iter().position(|c| c == k));
                        }
                        let text = rule_of_kinds(&kinds, &sorter.0);
                        edited(&mut w, &|b| set_rule(b, &rule, &text));
                    }
                }
            }
            Event::RelatedView(view) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Related { view: v, .. }) = find_mut(&mut b.items, &id)
                        {
                            *v = view;
                        }
                    });
                }
            }
            Event::RelatedAction(action) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Related { actions, .. }) = find_mut(&mut b.items, &id)
                        {
                            let mut now: Vec<_> =
                                kentos_commands::related_offers(actions.as_deref()).to_vec();
                            if let Some(i) = now.iter().position(|a| *a == action) {
                                now.remove(i);
                            } else {
                                now.push(action);
                            }
                            now.sort();
                            // Back to the default ones, nothing is written.
                            *actions =
                                (now != kentos_commands::RelatedAction::DEFAULT).then_some(now);
                        }
                    });
                }
            }
            Event::RelatedColumn(key) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Related { columns, .. }) = find_mut(&mut b.items, &id)
                        {
                            if let Some(i) = columns.iter().position(|c| *c == key) {
                                columns.remove(i);
                            } else if columns.len() < kentos_commands::MOST_RELATED_COLUMNS {
                                columns.push(key.clone());
                            }
                        }
                    });
                }
            }
            Event::RelatedField(key) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Related { field, .. }) = find_mut(&mut b.items, &id) {
                            *field = key.clone();
                        }
                    });
                }
            }
            _ => return Stepped::Other(w),
        }
        Stepped::Kept(w)
    }

    /// An item moved, dropped or folded, and the windows the designer opens beside itself.
    pub(super) fn forms_order_step(
        &mut self,
        mut w: Window,
        event: Event,
        _fields: Vec<LayerField>,
        chosen_item: Option<String>,
    ) -> Stepped {
        match event {
            Event::Move(by) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| shift(b, &id, by));
                }
            }
            Event::Drop(from, to, place) => {
                let ids = w.body.as_ref().map(|b| (id_at(b, from), id_at(b, to)));
                if let Some((Some(source), Some(target))) = ids
                    && let Some(body) = w.body.as_mut()
                {
                    let mut moved = body.clone();
                    match move_item(&mut moved, &source, &target, place) {
                        Ok(()) => {
                            *body = moved;
                            w.dirty = true;
                            w.item = Some(source);
                        }
                        Err(why) => self.say(Level::Warn, why),
                    }
                }
            }
            Event::Fold(id) => {
                if !w.folded.remove(&id) {
                    w.folded.insert(id);
                }
            }
            Event::Undo
            | Event::Redo
            | Event::Export
            | Event::Exported(_)
            | Event::Import
            | Event::Imported(_)
            | Event::DraftKept(_) => {}
            Event::Audit => {
                let form = w.chosen.clone();
                if w.dirty {
                    self.say(
                        Level::Warn,
                        "Kayıtlar formun kaydedilmiş hâliyle denetlenir: önce Taslağı kaydet’e basın.",
                    );
                    self.gis.forms_window = Some(w);
                    return Stepped::Left(Task::none());
                }
                self.gis.forms_window = None;
                self.gis.form_preview = None;
                self.dialog = None;
                return Stepped::Left(self.open_form_audit(form));
            }
            Event::Recompute => {
                if w.dirty {
                    self.say(
                        Level::Warn,
                        "Hesaplar formun kaydedilmiş hâliyle yenilenir: önce Taslağı kaydet’e basın.",
                    );
                } else if let Some(form) = self.chosen_form().cloned() {
                    self.gis.forms_window = Some(w);
                    self.recompute_form(&form);
                    return Stepped::Left(Task::none());
                }
            }
            Event::Changes => {
                w.changes = true;
                w.flow = false;
                w.previewing = false;
                self.gis.form_preview = None;
            }
            Event::Flow => {
                w.flow = true;
                w.changes = false;
                w.previewing = false;
                self.gis.form_preview = None;
            }
            _ => return Stepped::Other(w),
        }
        Stepped::Kept(w)
    }
}
