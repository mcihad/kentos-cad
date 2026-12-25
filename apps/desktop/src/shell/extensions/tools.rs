//! The extension versions' processes (plan/eklenti.md ADIM 19; docs/adr/8057 §7): the audit rules', the trials' and the
//! examples' code run off the window's thread in the extension version's own process
//! (`kentos_python_env::process::Pool`), kept between runs and closed when idle. The start and the run are
//! `kentos_extension_tools`', which the command line shares (docs/adr/8057 §70). A separate process is not a sandbox
//! (PY-RUN-19, 20).

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use kentos_extension_tools::{Library, Plan, Python};
use kentos_python_env::process::{Answer, Heard, Pool, refuse_calls};
use serde_json::{Value, json};

use crate::app::App;

/// The extension versions' processes and the Python they run with.
#[derive(Default)]
pub(crate) struct ExtTools {
    pub(crate) pool: Arc<Pool>,
    /// KentOS's own Python, once it is ready.
    python: Option<Python>,
}

impl std::fmt::Debug for ExtTools {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExtTools").finish_non_exhaustive()
    }
}

/// What running one of an extension's contributions in its version's process needs (an audit rule's, audits.rs):
/// ready to go to the pool from another thread, nothing read from the disk at the run.
pub(crate) struct PoolJob {
    pool: Arc<Pool>,
    plan: Plan,
    python: Python,
}

/// What the key of a trial's process ends with (`<eklenti>@<sürüm>#deneme`, [`PoolJob::run_step`]).
pub(crate) const TRIAL_KEY: &str = "#deneme";

impl PoolJob {
    /// Runs `invoke` (its `kind` and data; `local` and `handler` are filled in) in the extension version's process,
    /// `stopped` asked while it runs: the process's answer (`done`), or why there is none, in a sentence.
    pub(crate) fn run(
        &self,
        invoke: Value,
        timeout: Duration,
        stopped: &dyn Fn() -> bool,
    ) -> Result<Value, String> {
        let key = self.plan.key();
        let flow = Flow {
            timeout,
            stopped,
            heard: &mut |_| {},
            answer: &mut refuse_calls,
        };
        self.run_in(&key, invoke, false, flow)
    }

    /// A trial's command or map tool (trial/steps.rs, docs/adr/8057 §52), the drawing given when `document`: run in a
    /// process of the version's own kept for trials, not the pool's (its audit rules' runs), what its code asks answered by `answer` and what it says `heard`.
    pub(crate) fn run_step(
        &self,
        invoke: Value,
        document: bool,
        flow: Flow<'_>,
    ) -> Result<Value, String> {
        let key = format!("{}@{}{TRIAL_KEY}", self.plan.ext, self.plan.version);
        self.run_in(&key, invoke, document, flow)
    }

    fn run_in(
        &self,
        key: &str,
        mut invoke: Value,
        document: bool,
        flow: Flow<'_>,
    ) -> Result<Value, String> {
        invoke["type"] = json!("invoke");
        invoke["local"] = json!(self.plan.local);
        invoke["handler"] = json!(self.plan.handler);
        invoke["document"] = json!(document);
        kentos_extension_tools::answered(self.pool.run_answering(
            key,
            &|| kentos_extension_tools::start_of(&self.plan, &self.python, Library::Required),
            invoke,
            flow.timeout,
            flow.stopped,
            flow.heard,
            flow.answer,
        ))
    }
}

/// How a run in the pool goes: how long it may take, whether it was stopped, what it says and what answers its calls.
pub(crate) struct Flow<'a> {
    pub(crate) timeout: Duration,
    pub(crate) stopped: &'a dyn Fn() -> bool,
    pub(crate) heard: &'a mut dyn FnMut(Heard),
    pub(crate) answer: &'a mut Answer<'a>,
}

impl App {
    /// KentOS's Python as the extensions' code runs with it, once it is ready.
    pub(crate) fn ext_python(&self) -> Option<Python> {
        self.extensions.tools.python.clone()
    }

    /// A pool job for an extension's contribution, its handler given (an audit rule's): why not, in a sentence, when
    /// its Python cannot run now.
    pub(crate) fn pool_job(
        &self,
        ext: &str,
        local: &str,
        handler: &str,
    ) -> Result<PoolJob, String> {
        let python = self
            .ext_python()
            .ok_or_else(|| self.python_setup.why_not().to_owned())?;
        let registry = self
            .extensions
            .registry
            .as_ref()
            .ok_or("Eklenti kayıt defteri açık değil.")?;
        let manifest = registry.manifest(ext).ok_or("Eklenti kurulu değil.")?;
        if manifest.python.is_none() {
            return Err("Eklentinin Python işlevi yok.".to_owned());
        }
        let plan =
            Plan::of(registry, ext, local, handler).ok_or("Eklentinin paketi bulunamadı.")?;
        Ok(PoolJob {
            pool: Arc::clone(&self.extensions.tools.pool),
            plan,
            python,
        })
    }
}

impl App {
    /// The processes follow the registry and Python: those of versions no longer in use closed.
    pub(crate) fn ext_tools_changed(&mut self) {
        let p = &self.python_setup;
        self.extensions.tools.python = match (&p.python, &p.root, p.ready_uv()) {
            (Some(crate::python_setup::OwnPython::Ready(interpreter, _)), Some(root), Some(uv)) => {
                Some(Python {
                    interpreter: interpreter.clone(),
                    root: root.clone(),
                    uv,
                })
            }
            _ => None,
        };
        // A version removed, turned off or replaced: its process closed (one that runs ends with its run), its trial's
        // too.
        let keys: BTreeSet<String> = self
            .extensions
            .registry
            .as_ref()
            .map(|r| {
                r.contributions()
                    .iter()
                    .filter_map(|c| {
                        let m = r.manifest(&c.lease.extension)?;
                        Some(format!("{}@{}", c.lease.extension, m.version))
                    })
                    .collect()
            })
            .unwrap_or_default();
        for running in self.extensions.tools.pool.running() {
            let version = running.key.strip_suffix(TRIAL_KEY).unwrap_or(&running.key);
            if !keys.contains(version) {
                self.extensions.tools.pool.close(&running.key);
            }
        }
    }
}
