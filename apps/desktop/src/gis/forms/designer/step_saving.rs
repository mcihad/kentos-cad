//! The Formlar window's events (step.rs sorts them): saving, enforcing, withdrawing and removing a form, and closing the window.

use super::step::Stepped;
use super::*;

impl App {
    /// The form saved, enforced, withdrawn, removed, and the window closed.
    pub(super) fn forms_saving_step(
        &mut self,
        mut w: Window,
        event: Event,
        _fields: Vec<LayerField>,
        _chosen_item: Option<String>,
    ) -> Stepped {
        match event {
            Event::Save => {
                self.gis.forms_window = Some(w);
                let name = self
                    .gis
                    .forms_window
                    .as_ref()
                    .map(|w| w.name.trim().to_owned());
                // Taslağı kaydet keeps the designer, as Formu yayınla does: the next step is in the same window
                // (docs/adr/9325); Vazgeç or the window's close leaves it.
                if self.save_form() {
                    self.say(
                        Level::Success,
                        format!(
                            "“{}” formunun taslağı kaydedildi; veri girişi onu Formu yayınla'dan sonra kullanır.",
                            name.unwrap_or_default()
                        ),
                    );
                }
                return Stepped::Left(Task::none());
            }
            // Yine de yayınla skips the question of the records a release breaks (docs/adr/0442 §2).
            ev @ (Event::Publish | Event::PublishAnyway) => {
                let anyway = matches!(ev, Event::PublishAnyway);
                // A field the data layer's table does not have keeps it back however it was asked (docs/adr/9318).
                let missing = w
                    .chosen
                    .as_deref()
                    .and_then(|id| self.project_forms().iter().find(|f| f.id == id))
                    .map(|f| f.layer.clone())
                    .zip(w.body.as_ref())
                    .map(|(layer, body)| self.source_issues(&layer, body))
                    .unwrap_or_default();
                if let Some(first) = missing.first() {
                    self.warn(first.message.clone());
                    self.gis.forms_window = Some(w);
                    return Stepped::Left(Task::none());
                }
                w.breaking = None;
                self.gis.forms_window = Some(w);
                // A role that designs but does not publish (docs/adr/9174): nothing is written, said why.
                if let Some(why) = self.forms_publish_locked() {
                    self.warn(why);
                    return Stepped::Left(Task::none());
                }
                if !self.save_form() {
                    return Stepped::Left(Task::none());
                }
                let id = self
                    .gis
                    .forms_window
                    .as_ref()
                    .and_then(|w| w.chosen.clone())
                    .unwrap_or_default();
                // The records the release would break are asked about first (docs/adr/0442 §2); a failing
                // scenario stops it here, said by its refusal.
                if !anyway && let Some(doc) = self.document.as_mut() {
                    let planned = forms_edit::plan(
                        &ExecutionContext::new(&mut doc.model),
                        &FormsEdit {
                            edit: FormsOp::Publish {
                                id: id.clone(),
                                note: None,
                            },
                            expected_revision: None,
                        },
                    );
                    match planned {
                        kentos_commands::CommandResult::Completed { output, .. } => {
                            if let Some(b) = output.breaking {
                                if let Some(w) = self.gis.forms_window.as_mut() {
                                    w.breaking = Some(b);
                                }
                                return Stepped::Left(Task::none());
                            }
                        }
                        other => {
                            let _ = self.answered(other);
                            return Stepped::Left(Task::none());
                        }
                    }
                }
                if let Some(done) = self.edit_forms(FormsOp::Publish {
                    id: id.clone(),
                    note: None,
                }) && let Some(f) = done.form
                {
                    let version = f.releases.last().map_or(0, |r| r.version);
                    let said = if done.changed {
                        format!("“{}” formu yayınlandı: {version}. sürüm.", f.name)
                    } else {
                        format!(
                            "“{}” formunun taslağı son yayınla aynı ({version}. sürüm).",
                            f.name
                        )
                    };
                    self.say(Level::Success, said);
                }
                return Stepped::Left(Task::none());
            }
            Event::Enforce(on) => {
                if let Some(id) = w.chosen.clone()
                    && self.edit_forms(FormsOp::Enforce { id, on }).is_some()
                {
                    let said = if on {
                        "Formun son yayını katmanın öznitelik yazmalarında uygulanacak."
                    } else {
                        "Formun kuralları artık yalnız formla yazarken uygulanır."
                    };
                    self.say(Level::Success, said);
                }
            }
            Event::Withdraw(on) => {
                if let Some(id) = w.chosen.clone()
                    && self.edit_forms(FormsOp::Withdraw { id, on }).is_some()
                {
                    let said = if on {
                        "Form yayından kaldırıldı: kayıt bu formla yazılmaz; açık pencereler yazdıklarını korur."
                    } else {
                        "Form yeniden yayında: kayıtlar son yayınıyla yazılır."
                    };
                    self.say(Level::Success, said);
                }
            }
            Event::RemoveForm => {
                if let Some(id) = w.chosen.clone() {
                    let name = w.name.clone();
                    if self.edit_forms(FormsOp::Remove { id }).is_some() {
                        self.say(Level::Success, format!("“{name}” formu silindi."));
                        w = Window::default();
                        if let Some(first) = self.project_forms().first().map(|f| f.id.clone()) {
                            self.choose_into(&mut w, &first);
                        }
                    }
                }
            }
            Event::Cancel => {
                // Vazgeç lets the window's changes go, the draft kept on this device with them.
                if let Some(form) = w.chosen.as_deref() {
                    self.drop_form_draft(form);
                }
                self.gis.forms_window = None;
                self.gis.form_preview = None;
                self.dialog = None;
                return Stepped::Left(Task::none());
            }
            _ => return Stepped::Other(w),
        }
        Stepped::Kept(w)
    }
}
