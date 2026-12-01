//! What a product command runs against (TODOS.md CMD-06).

use kentos_domain::Document;
use kentos_geometry_core::store::Store;

use crate::call::CallState;
use crate::jobs::Progress;

/// A local command's world: the open document, and nothing else. There is no
/// tenant, project or actor, and nothing to authorize: the document is the
/// user's own. A cloud host will add the actor and the rights it takes from a
/// verified session, never from the input; the server's `CommandEnvelope`
/// stays its wire form (docs/adr/0022).
pub struct ExecutionContext<'a> {
    /// The only way a command changes anything; validate and plan only read it.
    pub doc: &'a mut Document,
    /// The host's geometry store of the document, kept in step with it (the
    /// desktop's), when it has one: the commands that ask which objects
    /// are shown where (Buda's and Uzat's boundaries, docs/adr/0250) read it
    /// instead of building their own. It changes no answer, only its cost.
    pub store: Option<&'a Store>,
    /// What the protocol asks of the write, when the command came through it
    /// (`call::call`, docs/adr/0253): the request, the plan it must equal;
    /// the write's summary comes back here.
    pub(crate) call: Option<CallState>,
    /// A job's progress and stop, when the command runs as one (jobs.rs,
    /// docs/adr/0253 §9).
    pub(crate) job: Option<&'a Progress>,
    /// The host's style library (its system, user and project items), when it gives it (`with_library`): a command
    /// that draws a library symbol as objects (`cad.symbols.place`, docs/adr/9377) finds a user's symbol in it. Without
    /// it the project's library and KentOS's are read.
    pub(crate) library: Option<&'a kentos_style_library::library::StyleLibrary>,
}

impl<'a> ExecutionContext<'a> {
    pub fn new(doc: &'a mut Document) -> Self {
        Self {
            doc,
            store: None,
            call: None,
            library: None,
            job: None,
        }
    }

    /// The context with the host's store of `doc`, which must hold the document as it is now.
    pub fn with_store(doc: &'a mut Document, store: &'a Store) -> Self {
        Self {
            doc,
            store: Some(store),
            call: None,
            library: None,
            job: None,
        }
    }

    /// The context running as a job (docs/adr/0253 §9, 4860): a host that runs a command on its own thread gives the
    /// job's progress and stop; a long reckoning tells it how far it has come and hears its stop.
    pub fn in_job(mut self, job: &'a Progress) -> Self {
        self.job = Some(job);
        self
    }

    /// The context with the host's store, when it has one.
    pub fn with_optional_store(doc: &'a mut Document, store: Option<&'a Store>) -> Self {
        Self {
            doc,
            store,
            call: None,
            library: None,
            job: None,
        }
    }

    /// The context with the host's style library (docs/adr/9377): what `cad.symbols.place` finds a symbol in first.
    pub fn with_library(
        mut self,
        library: &'a kentos_style_library::library::StyleLibrary,
    ) -> Self {
        self.library = Some(library);
        self
    }

    /// The host's style library, when it gave one.
    pub fn library(&self) -> Option<&'a kentos_style_library::library::StyleLibrary> {
        self.library
    }

    /// Whether the job this command runs as was asked to stop (docs/adr/0253
    /// §9): a long loop asks between its parts and answers `cancelled`.
    pub fn stopped(&self) -> bool {
        self.job.is_some_and(Progress::stopped)
    }

    /// Whether the command runs only to say what it would do: the protocol's plan executes it on a reading copy to find
    /// its summary and its plan's id (docs/adr/0253 §5), so a command that writes a file the document does not hold
    /// (a bound layer's table, a mapping, a sink) leaves the file alone then (docs/adr/0532 §4).
    pub fn dry(&self) -> bool {
        self.call.as_ref().is_some_and(|s| s.dry)
    }

    /// Says how far the job this command runs as has come: `done` of `total`.
    pub fn progress(&self, done: u64, total: u64) {
        if let Some(job) = self.job {
            job.set(done, total);
        }
    }

    /// A long reckoning's tick as a write runs it (docs/adr/3640, 4040): the job's progress told `done` of `total`,
    /// its stop heard; true stops the reckoning there.
    pub(crate) fn told(&self) -> impl Fn(u64, u64) -> bool + '_ {
        move |done, total| {
            self.progress(done, total);
            self.stopped()
        }
    }

    /// A long reckoning's tick as a check runs it (validate and plan): only the job's stop is heard, the progress is
    /// the write's.
    pub(crate) fn stop_only(&self) -> impl Fn(u64, u64) -> bool + '_ {
        move |_, _| self.stopped()
    }
}
