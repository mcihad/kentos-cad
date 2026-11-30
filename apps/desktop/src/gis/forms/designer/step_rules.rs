//! The Formlar window's events (step.rs sorts them): the workflow, and what an item is (its text, widget, rules, scenarios, checks and languages).

use super::step::{Stepped, edited};
use super::*;

impl App {
    /// The form's workflow: its field, states and steps.
    pub(super) fn forms_workflow_step(
        &mut self,
        mut w: Window,
        event: Event,
        _fields: Vec<LayerField>,
        _chosen_item: Option<String>,
    ) -> Stepped {
        match event {
            Event::WorkflowAdd => {
                let layer = self
                    .chosen_form()
                    .map(|f| f.layer.clone())
                    .unwrap_or_default();
                let fields = self.layer_fields_of(&layer);
                let listed = fields
                    .iter()
                    .find(|f| f.values.as_ref().is_some_and(|v| v.len() >= 2) && !f.holds_many());
                match listed {
                    None => self.say(
                        Level::Warn,
                        "İş akışı için katmanda iki ya da daha çok değerli, tek değerli bir liste alanı gerekir (Taslak, Gönderildi, Onaylandı gibi).",
                    ),
                    Some(f) => {
                        let codes: Vec<String> =
                            f.values.iter().flatten().map(|c| c.code.clone()).collect();
                        let workflow = kentos_commands::FormWorkflow {
                            field: f.key().to_owned(),
                            initial: codes[0].clone(),
                            locked: Vec::new(),
                            steps: vec![kentos_commands::WorkflowStep {
                                label: "Gönder".into(),
                                from: vec![codes[0].clone()],
                                to: codes[1].clone(),
                                valid: true,
                                reason: None,
                            }],
                            log: None,
                            drafts: Vec::new(),
                            notes: None,
                        };
                        edited(&mut w, &|b| b.workflow = Some(workflow.clone()));
                    }
                }
            }
            Event::WorkflowRemove => edited(&mut w, &|b| b.workflow = None),
            Event::WorkflowField(key) => {
                let layer = self
                    .chosen_form()
                    .map(|f| f.layer.clone())
                    .unwrap_or_default();
                let first = self
                    .layer_fields_of(&layer)
                    .iter()
                    .find(|f| f.key() == key)
                    .and_then(|f| f.values.as_ref()?.first().map(|c| c.code.clone()))
                    .unwrap_or_default();
                edited(&mut w, &|b| {
                    if let Some(wf) = b.workflow.as_mut() {
                        wf.field = key.clone();
                        wf.initial = first.clone();
                        wf.locked.clear();
                        for s in &mut wf.steps {
                            s.from.clear();
                            s.to = first.clone();
                        }
                    }
                });
            }
            Event::WorkflowInitial(code) => edited(&mut w, &|b| {
                if let Some(wf) = b.workflow.as_mut() {
                    wf.initial = code.clone();
                }
            }),
            Event::WorkflowLocked(code) => edited(&mut w, &|b| {
                if let Some(wf) = b.workflow.as_mut() {
                    toggle(&mut wf.locked, &code);
                }
            }),
            Event::WorkflowDraft(code) => edited(&mut w, &|b| {
                if let Some(wf) = b.workflow.as_mut() {
                    toggle(&mut wf.drafts, &code);
                }
            }),
            Event::WorkflowLog(key) => edited(&mut w, &|b| {
                if let Some(wf) = b.workflow.as_mut() {
                    wf.log = key.clone();
                }
            }),
            Event::StepAdd => edited(&mut w, &|b| {
                if let Some(wf) = b.workflow.as_mut() {
                    let n = wf.steps.len() + 1;
                    wf.steps.push(kentos_commands::WorkflowStep {
                        label: format!("Adım {n}"),
                        from: Vec::new(),
                        to: wf.initial.clone(),
                        valid: false,
                        reason: None,
                    });
                }
            }),
            Event::StepRemove(i) => edited(&mut w, &|b| {
                if let Some(wf) = b.workflow.as_mut()
                    && i < wf.steps.len()
                {
                    wf.steps.remove(i);
                }
            }),
            Event::StepLabel(i, text) => edited(&mut w, &|b| {
                if let Some(s) = b.workflow.as_mut().and_then(|wf| wf.steps.get_mut(i)) {
                    s.label = text.clone();
                }
            }),
            Event::StepFrom(i, code) => edited(&mut w, &|b| {
                if let Some(s) = b.workflow.as_mut().and_then(|wf| wf.steps.get_mut(i)) {
                    toggle(&mut s.from, &code);
                }
            }),
            Event::StepTo(i, code) => edited(&mut w, &|b| {
                if let Some(s) = b.workflow.as_mut().and_then(|wf| wf.steps.get_mut(i)) {
                    s.to = code.clone();
                }
            }),
            Event::StepValid(i, on) => edited(&mut w, &|b| {
                if let Some(s) = b.workflow.as_mut().and_then(|wf| wf.steps.get_mut(i)) {
                    s.valid = on;
                }
            }),
            Event::StepReason(i, key) => edited(&mut w, &|b| {
                if let Some(s) = b.workflow.as_mut().and_then(|wf| wf.steps.get_mut(i)) {
                    s.reason = key.clone();
                }
            }),
            _ => return Stepped::Other(w),
        }
        Stepped::Kept(w)
    }

    /// What an item is: its text, widget, rules, scenarios, checks and languages.
    pub(super) fn forms_values_step(
        &mut self,
        mut w: Window,
        event: Event,
        _fields: Vec<LayerField>,
        chosen_item: Option<String>,
    ) -> Stepped {
        match event {
            Event::PreviewRole(role) => w.preview_role = role,
            Event::PreviewFrom(from) => w.preview_empty = from == super::PreviewFrom::Empty,
            // Kayıt seç… (docs/adr/9363): the layer's table at hand; the row chosen in it is the record shown.
            Event::PickRecord => {
                w.preview_empty = false;
                let layer = w.chosen.as_ref().and_then(|id| {
                    self.project_forms()
                        .iter()
                        .find(|f| &f.id == id)
                        .map(|f| f.layer.clone())
                });
                if let Some(layer) = layer {
                    self.open_feature_table();
                    let _ = self.features_event(crate::features::Event::Layer(layer));
                    self.say(
                        Level::Info,
                        "Tabloda bir satır seçin: önizleme o kaydın değerleriyle açılır.",
                    );
                }
            }
            Event::Preview(on) => {
                w.changes = false;
                w.flow = false;
                w.previewing = on;
                if !on {
                    self.gis.form_preview = None;
                }
            }
            Event::RemoveItem => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| remove(b, &id));
                    w.item = None;
                }
            }
            Event::Text(which, text) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| set_text(b, &id, &which, &text));
                }
            }
            Event::Widget(widget) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id) {
                            f.widget = widget;
                        }
                    });
                }
            }
            Event::Required(on) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id) {
                            f.required = on;
                        }
                    });
                }
            }
            Event::ReadOnly(on) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id) {
                            f.read_only = on;
                        }
                    });
                }
            }
            Event::Unique(on) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id) {
                            f.unique = on;
                        }
                    });
                }
            }
            Event::ScenarioName(text) => w.scenario_name = text,
            Event::RemoveScenario(i) => {
                edited(&mut w, &|b| {
                    if i < b.tests.len() {
                        b.tests.remove(i);
                    }
                });
            }
            Event::SaveScenario => {
                let typed = self.gis.form_preview.as_ref().map(|e| e.typed());
                let form = self.chosen_form().cloned();
                if let (Some((values, new)), Some(form), Some(body), Some(doc)) =
                    (typed, form, w.body.clone(), self.document.as_ref())
                {
                    let name = match w.scenario_name.trim() {
                        "" => format!("Senaryo {}", body.tests.len() + 1),
                        n => n.to_owned(),
                    };
                    match kentos_native_application::forms_test::prepared_for(
                        &doc.model, &form, &body,
                    ) {
                        Ok(prepared) if !body.tests.iter().any(|t| t.name == name) => {
                            let test =
                                kentos_forms::scenario::capture(&prepared, &name, values, new);
                            edited(&mut w, &|b| b.tests.push(test.clone()));
                            w.scenario_name.clear();
                            // A scenario taken from the preview is a try (docs/adr/9363).
                            w.tried = true;
                        }
                        Ok(_) => self.say(
                            Level::Warn,
                            format!("“{name}” adlı bir senaryo var; başka bir ad verin."),
                        ),
                        Err(why) => self.say(Level::Warn, why),
                    }
                }
            }
            Event::Overridable(on) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id) {
                            f.overridable = on;
                        }
                    });
                }
            }
            Event::ReuseLast(on) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id) {
                            f.reuse_last = on;
                        }
                    });
                }
            }
            Event::Redact(on) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id) {
                            f.redact = on;
                        }
                    });
                }
            }
            Event::CheckWarning(i, on) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id)
                            && let Some(c) = f.checks.get_mut(i)
                        {
                            c.warning = on;
                        }
                    });
                }
            }
            Event::CheckMoment(i, on) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id)
                            && let Some(c) = f.checks.get_mut(i)
                        {
                            c.on = on;
                        }
                    });
                }
            }
            Event::Collapsed(on) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Group { collapsed, .. }) = find_mut(&mut b.items, &id)
                        {
                            *collapsed = on;
                        }
                    });
                }
            }
            Event::ClearHidden(on) => {
                edited(&mut w, &|b| b.clear_hidden = on);
            }
            Event::Steps(on) => {
                edited(&mut w, &|b| b.steps = on);
            }
            Event::Scope(text) => {
                edited(&mut w, &|b| {
                    b.scope = (!text.is_empty()).then(|| text.clone());
                });
            }
            Event::LanguageText(text) => w.new_language = text,
            Event::LanguageAdd => {
                let tag = w.new_language.trim().to_owned();
                if kentos_commands::language_tag_ok(&tag) {
                    edited(&mut w, &|b| {
                        b.translations.entry(tag.clone()).or_default();
                    });
                    w.language = Some(tag);
                    w.new_language.clear();
                }
            }
            Event::LanguagePick(tag) => w.language = Some(tag),
            Event::LanguageRemove(tag) => {
                edited(&mut w, &|b| {
                    b.translations.remove(&tag);
                });
                if w.language.as_deref() == Some(tag.as_str()) {
                    w.language = None;
                }
            }
            Event::Translate(item, said, text) => {
                if let Some(tag) = w.language.clone() {
                    edited(&mut w, &|b| {
                        let words = b.translations.entry(tag.clone()).or_default();
                        let value = (!text.trim().is_empty()).then(|| text.clone());
                        match &item {
                            None => words.name = value.map(|v| v.trim().to_owned()),
                            Some(id) => {
                                let w = words.items.entry(id.clone()).or_default();
                                match &said {
                                    Said::Label => w.label = value,
                                    Said::Help => w.help = value,
                                    Said::Placeholder => w.placeholder = value,
                                    Said::Choice(code) => match value {
                                        Some(v) => {
                                            w.choices.insert(code.clone(), v);
                                        }
                                        None => {
                                            w.choices.remove(code);
                                        }
                                    },
                                }
                                if w.label.is_none()
                                    && w.help.is_none()
                                    && w.placeholder.is_none()
                                    && w.choices.is_empty()
                                {
                                    words.items.remove(id);
                                }
                            }
                        }
                    });
                }
            }
            Event::Across(on) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Group { across, .. }) = find_mut(&mut b.items, &id) {
                            *across = on;
                        }
                    });
                }
            }
            Event::Columns(n) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Group { columns, .. }) = find_mut(&mut b.items, &id) {
                            *columns = (n == 2).then_some(2);
                        }
                    });
                }
            }
            Event::RuleText(rule, text) => {
                edited(&mut w, &|b| set_rule(b, &rule, &text));
            }
            Event::Builder(rule) => {
                let value = w
                    .body
                    .as_ref()
                    .and_then(|b| rule_text(b, &rule))
                    .unwrap_or_default();
                let layer = self.chosen_form().map(|f| f.layer.clone());
                self.gis.forms_window = Some(w);
                return Stepped::Left(match layer {
                    Some(layer) => self.open_builder_for_form(rule, &layer, &value),
                    None => Task::none(),
                });
            }
            Event::AddCheck => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id) {
                            f.checks.push(FormCheck {
                                rule: String::new(),
                                message: String::new(),
                                warning: false,
                                on: None,
                            });
                        }
                    });
                }
            }
            Event::RemoveCheck(i) => {
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id)
                            && i < f.checks.len()
                        {
                            f.checks.remove(i);
                        }
                    });
                }
            }
            Event::Name(text) => {
                w.name = text;
            }
            _ => return Stepped::Other(w),
        }
        Stepped::Kept(w)
    }
}
