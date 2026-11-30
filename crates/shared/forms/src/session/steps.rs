//! A write judged as a workflow step where the step is not run (docs/adr/0767): the server's guard sees a record's
//! state field change in a commit and asks whether it is one of the form's steps, whether the writer may take it, and
//! whether the record holds what the step asks. The step itself is written by `cad.forms.transition` (the state, the
//! log's line, the notes); here it is only judged.

use super::Prepared;
use crate::record::{Attrs, Object};
use kentos_contracts::{FormSeverity, WorkflowStep};

/// A state change seen in a write: the step it is and the state it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct StepSeen {
    pub step: WorkflowStep,
    pub from: String,
}

impl Prepared {
    /// The attribute names the workflow's steps write: the state field, the log, the notes.
    fn step_fields(&self) -> Vec<String> {
        let Some((w, at)) = &self.workflow else {
            return Vec::new();
        };
        let mut out = vec![self.fields[*at].name.clone()];
        for key in [&w.log, &w.notes].into_iter().flatten() {
            if let Some(f) = self.fields.iter().find(|f| f.key() == key) {
                out.push(f.name.clone());
            }
        }
        out
    }

    /// The step `before` → `after` takes when the record's state changed: the first of the form's steps from the
    /// state it was in to the one it is in. Why not, when the state changed by no step; none when it did not change
    /// (or the form has no workflow).
    pub fn step_seen(&self, before: &Attrs, after: &Attrs) -> Result<Option<StepSeen>, String> {
        let (Some(w), Some(from), Some(to)) =
            (self.workflow(), self.state_of(before), self.state_of(after))
        else {
            return Ok(None);
        };
        if from == to {
            return Ok(None);
        }
        let words = |code: &str| self.state_words(code);
        w.steps_from(&from)
            .find(|s| s.to == to)
            .map(|s| {
                Some(StepSeen {
                    step: s.clone(),
                    from: from.clone(),
                })
            })
            .ok_or_else(|| {
                format!(
                    "Kaydın durumu “{}” iken “{}” olamaz: iş akışında bu iki durum arasında adım yok. Durumu formun iş akışı adımlarıyla değiştirin.",
                    words(&from),
                    words(&to)
                )
            })
    }

    /// `after` with what `seen` wrote taken back from `before` (the state, the log, the notes, its reason): what the
    /// rest of the form judges, the step judged apart ([`Prepared::step_refusal`]).
    pub fn without_step(&self, seen: &StepSeen, before: &Attrs, after: &Attrs) -> Attrs {
        let mut out = after.clone();
        let mut names = self.step_fields();
        names.extend(self.reason_of(&seen.step));
        for name in names {
            match before.get(&name) {
                Some(v) => {
                    out.insert(name, v.clone());
                }
                None => {
                    out.remove(&name);
                }
            }
        }
        out
    }

    /// Why `seen`, taken from `before` to `after`, is not right (docs/adr/0767 §2); none when it is. A Veri girişi
    /// (`through_forms`) takes only the steps from the first state or a draft state: field staff send, the centre
    /// decides. A locked record changes nothing but the step's reason; a step that asks a valid record refuses one
    /// with the form's errors; one that names a reason refuses it empty.
    pub fn step_refusal(
        &self,
        seen: &StepSeen,
        before: &Attrs,
        after: &Attrs,
        object: &Object,
        through_forms: bool,
    ) -> Option<String> {
        let w = self.workflow()?;
        let step = &seen.step;
        if through_forms && seen.from != w.initial && !w.drafts_in(&seen.from) {
            return Some(format!(
                "Veri girişi “{}” adımını atamaz: kayıt “{}” durumunda, gönderilmiş. Bu adımı merkezdeki düzenleyici ya da yönetici atar.",
                step.label,
                self.state_words(&seen.from)
            ));
        }
        let reason = self.reason_of(step);
        if self.locked_by_state(before) {
            let mut allowed = self.step_fields();
            allowed.extend(reason.clone());
            let changed = before
                .keys()
                .chain(after.keys())
                .find(|k| !allowed.contains(k) && before.get(*k) != after.get(*k));
            if let Some(k) = changed {
                return Some(format!(
                    "“{}” durumundaki kayıt değiştirilemez; “{}” adımıyla yalnız gerekçe yazılır (“{k}” değişmiş).",
                    self.state_words(&seen.from),
                    step.label
                ));
            }
        }
        if step.valid {
            let (completed, mut issues) = self.complete(after, object, false);
            issues.extend(self.validate_at(&completed, object, crate::Moment::Submit));
            if let Some(i) = issues.iter().find(|i| i.severity == FormSeverity::Error) {
                return Some(format!(
                    "“{}” adımı geçerli bir kayıt ister: {} Kaydı düzeltip yeniden deneyin.",
                    step.label, i.message
                ));
            }
        }
        if let Some(name) = reason
            && after.get(&name).is_none_or(|v| v.trim().is_empty())
        {
            return Some(format!(
                "“{}” adımının gerekçesi (“{name}”) yazılmalı.",
                step.label
            ));
        }
        None
    }

    /// The attribute name of `step`'s reason field, when it names one the layer has.
    fn reason_of(&self, step: &WorkflowStep) -> Option<String> {
        step.reason
            .as_ref()
            .and_then(|k| self.fields.iter().find(|f| f.key() == k))
            .map(|f| f.name.clone())
    }

    /// A state's label in its field's value list, else its code.
    fn state_words(&self, code: &str) -> String {
        self.workflow
            .as_ref()
            .and_then(|(_, at)| {
                self.fields[*at]
                    .values
                    .iter()
                    .flatten()
                    .find(|c| c.code == code)
                    .map(|c| c.label.clone())
            })
            .unwrap_or_else(|| code.to_owned())
    }
}
