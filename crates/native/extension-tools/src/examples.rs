//! An extension's audit rules' examples run (docs/adr/8057 §75), each on a synthetic drawing of its own objects (the
//! trial's, §37), never the user's (`audits/<id>.examples.json`, `kentos_extensions::audit_examples`): the drawing's
//! facts measured as for any drawing, the architecture the example gives put in them, the rule run in its version's
//! process as the host runs it, and its findings checked: how many, and the ones it must have. The package's own tests
//! (§87) run after them.
//!
//! The desktop's Eklentiler (Örnekleri çalıştır), an agent's trial (`extension.workshop.trial` with `examples`) and the
//! command line's `kentos kek test` (§74) run the same code.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use serde_json::{Value, json};

/// What an extension gives examples of: its audit rules, each with how its host runs it.
#[derive(Default)]
pub struct Examples {
    pub rules: Vec<Rule>,
    /// The package's own tests (§87), when it has `tests/test_*.py`: run after the examples.
    pub tests: Option<PackageTests>,
}

/// Where a package's own tests are and the Python of its environment.
#[derive(Clone, Debug)]
pub struct PackageTests {
    pub folder: std::path::PathBuf,
    pub python: std::path::PathBuf,
}

impl PackageTests {
    /// The package folder's tests with `python`, when it has `tests/test_*.py`.
    pub fn of(folder: &std::path::Path, python: std::path::PathBuf) -> Option<PackageTests> {
        let any = std::fs::read_dir(folder.join("tests"))
            .ok()?
            .flatten()
            .any(|e| {
                let name = e.file_name();
                let name = name.to_string_lossy();
                name.starts_with("test_") && name.ends_with(".py")
            });
        any.then(|| PackageTests {
            folder: folder.to_path_buf(),
            python,
        })
    }
}

impl Examples {
    /// How many examples there are.
    pub fn count(&self) -> usize {
        self.rules.iter().map(|r| r.examples.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.count() == 0 && self.tests.is_none()
    }
}

/// Each rule's examples in turn: the report (`head` and `status`, `summary`, `passed`, `failed`, `examples`: one row
/// each); Durdur between examples.
pub fn run(examples: &Examples, head: Value, stop: &AtomicBool) -> Value {
    let mut out = Vec::new();
    for rule in &examples.rules {
        for example in &rule.examples {
            if stop.load(Ordering::Relaxed) {
                return json!({ "status": "stopped" });
            }
            let began = Instant::now();
            let mut row = rules::one_rule(rule, example);
            row["ms"] = json!(began.elapsed().as_millis() as u64);
            out.push(row);
        }
    }
    let passed = out.iter().filter(|e| e["status"] == "passed").count();
    let mut report = head;
    report["status"] = json!("done");
    let mut summary = if out.is_empty() {
        String::new()
    } else {
        said(out.len(), passed)
    };
    // The package's own tests (§87), after its examples.
    if let Some(t) = &examples.tests
        && !stop.load(Ordering::Relaxed)
        && let Some(tests) = package_tests::run(&t.folder, &t.python)
    {
        let words = tests["summary"].as_str().unwrap_or_default();
        summary = if summary.is_empty() {
            format!("Sınamalar: {words}")
        } else {
            format!("{summary} Sınamalar: {words}")
        };
        report["tests"] = tests;
    }
    report["summary"] = json!(summary);
    report["passed"] = json!(passed);
    report["failed"] = json!(out.len() - passed);
    report["examples"] = json!(out);
    report
}

/// Whether a run's own tests failed (§87).
pub fn tests_failed(report: &Value) -> bool {
    report.get("tests").is_some_and(|t| t["status"] != "passed")
}

/// How many passed, in words that need no suffix after a number ("2'si", "3'ü" change with the number).
pub fn said(all: usize, passed: usize) -> String {
    match (all, passed) {
        (1, 1) => "Örnek geçti.".to_owned(),
        (1, _) => "Örnek kaldı.".to_owned(),
        (n, p) if n == p => format!("{n} örneğin hepsi geçti."),
        (n, 0) => format!("{n} örneğin hiçbiri geçmedi."),
        (n, p) => format!("{n} örnekten {p} tanesi geçti, {} tanesi kaldı.", n - p),
    }
}

pub mod package_tests;
mod rules;

pub use rules::{Rule, RunRule, rule_examples};

#[cfg(test)]
mod tests;
