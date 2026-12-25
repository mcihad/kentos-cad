//! What an extension's audit rule answers (docs/adr/8057 §42): one reading of the `done` of `kentos.ext_host`
//! ([`findings_of`]): a known severity, the words to 2000 characters, a fix's title to 120, at most [`MOST_FINDINGS`].

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The most findings a report keeps; the rest are counted (`dropped`).
pub const MOST_FINDINGS: usize = 10_000;

/// How much a finding matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    /// As a rule and an agent write it: `error`, `warning`, `info`.
    pub fn code(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }

    /// As the user reads it: Hata, Uyarı, Bilgi.
    pub fn word(self) -> &'static str {
        match self {
            Severity::Error => "Hata",
            Severity::Warning => "Uyarı",
            Severity::Info => "Bilgi",
        }
    }
}

/// A finding's fix: a KentOS command and its input, for the user to apply.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fix {
    pub title: String,
    pub command: String,
    pub args: Value,
}

/// One finding of a rule.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub severity: Severity,
    pub message: String,
    /// The object it is about, by its persistent id.
    pub feature_id: Option<String>,
    pub fix: Option<Fix>,
}

/// The rule's answer (`kentos.ext_host`'s `done`) read: its findings and how many were past [`MOST_FINDINGS`], or why
/// it gave none and its traceback, as the desktop's Eklenti denetimi reads it.
pub fn findings_of(done: &Value) -> Result<(Vec<Finding>, u64), (String, Option<String>)> {
    if done["ok"] != true {
        let message = done["message"].as_str().unwrap_or("Kural cevap vermedi.");
        let words = match done["exception"].as_str() {
            Some(kind) => format!("{kind}: {message}"),
            None if done["stopped"] == true => "Durduruldu.".to_owned(),
            None => message.to_owned(),
        };
        return Err((words, done["error"].as_str().map(str::to_owned)));
    }
    let result = &done["result"];
    if result["kind"] != "findings" {
        return Err(("Kural bulgu listesi döndürmedi.".to_owned(), None));
    }
    let list = result["findings"].as_array().cloned().unwrap_or_default();
    let dropped = list.len().saturating_sub(MOST_FINDINGS) as u64;
    let findings = list
        .iter()
        .take(MOST_FINDINGS)
        .filter_map(|f| {
            let severity = match f["severity"].as_str()? {
                "error" => Severity::Error,
                "warning" => Severity::Warning,
                "info" => Severity::Info,
                _ => return None,
            };
            let fix = f.get("fix").and_then(|x| {
                Some(Fix {
                    title: x["title"].as_str()?.chars().take(120).collect(),
                    command: x["command"].as_str()?.to_owned(),
                    args: x
                        .get("args")
                        .cloned()
                        .unwrap_or_else(|| Value::Object(Default::default())),
                })
            });
            Some(Finding {
                severity,
                message: f["message"].as_str()?.chars().take(2000).collect(),
                feature_id: f["featureId"].as_str().map(str::to_owned),
                fix,
            })
        })
        .collect();
    Ok((findings, dropped))
}

/// The findings by their severities in a sentence, as the desktop's tab says them: “2 hata, 1 uyarı”, or “Bulgu yok”.
pub fn counts(severities: impl IntoIterator<Item = Severity>) -> String {
    let all: Vec<Severity> = severities.into_iter().collect();
    let n = |s: Severity| all.iter().filter(|k| **k == s).count();
    let parts: Vec<String> = [
        (n(Severity::Error), "hata"),
        (n(Severity::Warning), "uyarı"),
        (n(Severity::Info), "bilgi"),
    ]
    .into_iter()
    .filter(|(k, _)| *k > 0)
    .map(|(k, w)| format!("{k} {w}"))
    .collect();
    if parts.is_empty() {
        "Bulgu yok".to_owned()
    } else {
        parts.join(", ")
    }
}

/// `sha256:` and the SHA-256 of `value`'s canonical JSON: what a rule was given, the same text in every host.
pub fn digest_of(value: &Value) -> String {
    format!(
        "sha256:{}",
        crate::encoding::sha256_hex(crate::canonical::canonical_json(value).as_bytes())
    )
}

#[cfg(test)]
#[path = "audit_job_tests.rs"]
mod tests;
