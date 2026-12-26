//! `mode: "auto"` (docs/adr/9520 §1): a write in one call. The host plans the command, reads its own plan and, when it
//! only adds, writes exactly that plan at once; a plan that changes or takes away anything is shown and kept, to be
//! executed with its id as `mode: "plan"`'s is. The owner's guard stays: nothing is written that was not planned on the
//! drawing as it stands (`expected.plan`, `expected.revision`), and what is there is never touched without a second word.

use serde_json::{Map, Value, json};

use super::{DESTRUCTIVE, Guard, Host};
use crate::HeadlessError;

/// The most ids of changed and removed objects an answer lists; their count is always whole.
const MOST_IDS: usize = 20;

/// Whether a command, by what it is, takes nothing away: not one of [`DESTRUCTIVE`], a layer added, or a set of such.
/// The plan has the last word ([`plan_adds_only`]).
fn may_only_add(command: &str, input: &Value) -> bool {
    match command {
        "cad.changeset.apply" => input["steps"].as_array().is_some_and(|steps| {
            steps
                .iter()
                .all(|s| may_only_add(s["command"].as_str().unwrap_or_default(), &s["input"]))
        }),
        "cad.layers.edit" => input["operation"] == "add",
        other => !DESTRUCTIVE.contains(&other),
    }
}

/// Whether a plan's summary only adds: no object, layer, block, array or dimension row changed or removed, and no part
/// of the project touched that undo would not take back.
fn plan_adds_only(summary: &Value) -> bool {
    let counts = &summary["counts"];
    let none = |v: &Value| v.as_array().is_none_or(Vec::is_empty);
    counts["changed"] == 0
        && counts["removed"] == 0
        && ["layers", "blocks", "arrays", "dimensionSets"]
            .iter()
            .all(|k| none(&summary[*k]["changed"]) && none(&summary[*k]["removed"]))
        && none(&summary["undo"]["outside"])
}

/// An answer as short as it is useful: what was added, changed and removed, where, the warnings, and a single
/// command's output. The stamps and the algorithm stay out: the model pays for every word.
pub(super) fn brief(command: &str, raw: &Value, written: bool) -> Value {
    let mut out = Map::new();
    out.insert("status".into(), raw["status"].clone());
    if raw["status"] != "completed" {
        out.insert("written".into(), json!(false));
        for key in ["error", "jobId"] {
            if !raw[key].is_null() {
                out.insert(key.into(), raw[key].clone());
            }
        }
        return Value::Object(out);
    }
    out.insert("written".into(), json!(written));
    let summary = &raw["summary"];
    for key in ["added", "changed", "removed"] {
        let n = summary["counts"][key].as_u64().unwrap_or(0);
        if n > 0 || key == "added" {
            out.insert(key.into(), json!(n));
        }
        if key != "added"
            && let Some(ids) = summary[key].as_array().filter(|a| !a.is_empty())
        {
            let shown: Vec<&Value> = ids.iter().take(MOST_IDS).collect();
            out.insert(format!("{key}Uids"), json!(shown));
        }
    }
    for (from, to) in [("layers", "layersAdded"), ("blocks", "blocksAdded")] {
        if let Some(ids) = summary[from]["added"].as_array().filter(|a| !a.is_empty()) {
            out.insert(to.into(), json!(ids));
        }
    }
    if !summary["bounds"].is_null() {
        out.insert("bounds".into(), summary["bounds"].clone());
    }
    let warnings: Vec<&Value> = raw["warnings"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|w| &w["message"])
        .filter(|m| m.is_string())
        .collect();
    if !warnings.is_empty() {
        out.insert("warnings".into(), json!(warnings));
    }
    if command != "cad.changeset.apply" {
        let mut output = raw["output"].clone();
        if let Some(fields) = output.as_object_mut() {
            // The slots mean nothing outside the open document; the revision is the summary's.
            fields.remove("ids");
            fields.remove("id");
            fields.remove("revision");
        }
        out.insert("output".into(), output);
    }
    Value::Object(out)
}

/// Plans `command` and writes the plan when it only adds. The host's whole answer and the short one for the model.
pub(super) fn auto(
    host: &mut dyn Host,
    guard: &mut Guard,
    command: &str,
    input: &Value,
) -> Result<(Value, Value), HeadlessError> {
    let revision = host.request("summary", &json!({}))?["revision"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let request = |op: &str| json!({ "command": command, "op": op, "input": input });
    let planned = host.request("call", &request("plan"))?;
    let plan = planned["planId"].as_str().map(str::to_owned);
    let Some(plan) = plan.filter(|_| planned["status"] == "completed") else {
        let answer = brief(command, &planned, false);
        return Ok((planned, answer));
    };
    if may_only_add(command, input) && plan_adds_only(&planned["summary"]) {
        let mut execute = request("execute");
        execute["expected"] = json!({ "plan": plan, "revision": revision });
        let raw = host.request("call", &execute)?;
        let answer = brief(command, &raw, raw["status"] == "completed");
        return Ok((raw, answer));
    }
    guard.remember(&plan, command, input, &revision);
    let mut answer = brief(command, &planned, false);
    answer["planId"] = json!(plan);
    answer["next"] = json!(
        "Bu yazma var olanı değiştiriyor ya da siliyor, henüz yazılmadı: uygunsa aynı araç ve girdiyle mode: \
         \"execute\" ve bu planId ile çağırın."
    );
    Ok((planned, answer))
}
