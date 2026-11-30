//! What the forms judged of a commit, for its audit row (docs/adr/0769): each form with the release that judged the
//! records it wrote and how many, and each workflow step taken (the record, the form's release, the step, its states).
//! No value of a record goes in: the row says by which form a write went, the events hold what it wrote.

use std::collections::BTreeMap;

use kentos_contracts::{ProjectForm, ProjectSettings};
use serde_json::{Value, json};

/// The forms and steps of one commit.
#[derive(Debug, Default)]
pub(super) struct FormsUsed {
    /// By form id and release: the records written through it.
    forms: BTreeMap<(String, u32), usize>,
    steps: Vec<Value>,
}

impl FormsUsed {
    /// The record written to `layer` by a Veri girişi (`through_forms`) or anyone else, counted for the forms that judge
    /// it: the one a Veri girişi's writes go through (the enforcing one first), and every one that enforces its rules.
    pub(super) fn count(&mut self, settings: &ProjectSettings, layer: &str, through_forms: bool) {
        let published: Vec<&ProjectForm> = settings
            .forms
            .iter()
            .filter(|f| f.layer == layer && !f.releases.is_empty())
            .collect();
        let mut judging: Vec<&ProjectForm> =
            published.iter().filter(|f| f.enforce).copied().collect();
        if through_forms
            && let Some(f) = published.iter().find(|f| f.enforce).or(published.first())
            && !judging.iter().any(|j| j.id == f.id)
        {
            judging.push(f);
        }
        for f in judging {
            let release = f.releases.last().map_or(0, |r| r.version);
            *self.forms.entry((f.id.clone(), release)).or_default() += 1;
        }
    }

    /// The step `label` taken on record `id` from `from` to `to`, through `form`'s release `release`.
    pub(super) fn step(
        &mut self,
        id: &str,
        form: &str,
        release: u32,
        label: &str,
        from: &str,
        to: &str,
    ) {
        self.steps.push(json!({
            "record": id, "form": form, "release": release, "step": label, "from": from, "to": to
        }));
    }

    /// Its part of the audit row's detail: `forms` and `steps`, each only when there is any.
    pub(super) fn write_into(&self, detail: &mut Value) {
        if !self.forms.is_empty() {
            detail["forms"] = Value::Array(
                self.forms
                    .iter()
                    .map(|((form, release), records)| {
                        json!({ "form": form, "release": release, "records": records })
                    })
                    .collect(),
            );
        }
        if !self.steps.is_empty() {
            detail["steps"] = Value::Array(self.steps.clone());
        }
    }
}
