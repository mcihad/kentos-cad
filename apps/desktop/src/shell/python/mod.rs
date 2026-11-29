//! The Python console (docs/adr/0132): the bottom panel's Python tab.
//!
//! Code runs in a Python of its own (`python -m kentos.host`, the `kentos`
//! package of docs/adr/0131), started when code first runs and stopped with
//! Durdur; the desktop never links a Python. The script's `kentos.cad`
//! requests come here and are answered on the open drawing by the headless
//! host's `rpc`, with the desktop's own command handlers, as its tools
//! write:
//!
//! - a run is one undo step (“Python”, or the name the script's first
//!   `doc.group` gives), opened at its first write;
//! - a run that raises, is stopped, or whose Python ends takes back what it
//!   wrote; so does one in which a `doc.group` failed, even when the script
//!   went on;
//! - while code runs the drawing takes no other edit (as while a drawing
//!   opens, opening.rs): commands, clicks, the panels' edits wait for it.

mod agents;
mod assist;
pub(crate) mod echo;
pub(crate) mod host;
pub(crate) mod link;
pub(crate) mod script;
mod selection;
mod view;

#[cfg(test)]
mod check_tests;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::Task;
use kentos_headless::HeadlessError;
use kentos_ui::widget::python::{
    CompletionEvent, EditorState, EntryKind, ReplEvent, ReplState, Request, RunResult,
};
use serde_json::{Value, json};

use crate::app::{App, Message};
use crate::viewport;

pub use host::Said;

/// The undo step of a run that names none.
pub const STEP: &str = "Python";

/// What a line of the console is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// What the code printed.
    Out,
    /// What it wrote to its errors (warnings, a C library).
    Err,
    /// A traceback, or why the console could not run.
    Error,
    /// The console's own word (stopped, taken back).
    Note,
}

/// The code box a completion was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Console,
    Script,
}

/// Code running now.
pub struct Run {
    pub id: u64,
    /// The drawing it runs on (`Document::session`), 0 without one.
    session: u64,
    /// Its undo step, open from its first write.
    group: Option<kentos_domain::Group>,
    /// The step's name, from the script's first `doc.group`.
    label: Option<String>,
    depth: usize,
    /// A `doc.group` failed: the run is taken back at its end.
    poisoned: bool,
    /// The drawing's refusal said once while it runs.
    told: bool,
    /// For the command history and Çalışan işler: the file, or the first line typed.
    pub(crate) title: String,
    /// When it was sent: the console shows how long it ran.
    pub(crate) started: Instant,
}

/// The Python tab's two sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    /// Code typed and run line by line.
    #[default]
    Console,
    /// A script written, kept in a file, run whole or in part (script.rs).
    Script,
}

/// The console's state.
pub struct Console {
    pub mode: Mode,
    /// The Betik side's script (script.rs).
    pub script: script::Script,
    /// The console (KentOS UI's REPL): what ran and what it printed, the
    /// code box, the runs to go back through with ↑ and ↓, the completion list.
    pub repl: ReplState,
    host: Option<host::Host>,
    /// The process messages belong to: a stopped one's late ones are dropped.
    generation: u64,
    /// “Python 3.14.4 · kentos 0.1.0” once the process said it is ready.
    pub ready: Option<String>,
    pub running: Option<Run>,
    python: PathBuf,
    /// Where the chosen Python comes from (docs/adr/9336); none before the tab first looked.
    pub source: Option<kentos_standards::PythonSource>,
    /// The chosen Python looked at when the tab was shown: its versions, or why it does not hold the kentos package.
    pub check: Option<Result<String, String>>,
    /// Why the last start did not open KentOS's session; none while it did or none was tried.
    pub failed: Option<String>,
    /// The call the console's cursor is in.
    pub signature: Option<assist::Signature>,
    /// The last questions asked of the process: older answers are dropped.
    /// A completion is a box's list's request (its generation).
    asked_completion: Option<(Target, u64)>,
    asked_signature: u64,
    /// The agents' link, while the user keeps it open (link.rs, agents.rs).
    pub link: Option<link::Link>,
    /// The folder the link opens in: none, the user's runtime folder (`link::folder`); tests give one of their own.
    pub link_folder: Option<PathBuf>,
    /// The programs connected through it, by connection.
    agents: std::collections::BTreeMap<u64, link::Answerer>,
    /// The commands the agents run as jobs (docs/adr/0253 §9): computed on
    /// a copy of the drawing, written when an agent asks how they are.
    pub(crate) jobs: kentos_headless::rpc::Jobs,
    /// The jobs started as an execution, by id, until they end: a job's status does not say its call's op, and only
    /// an execution's chosen objects are chosen on the screen (agents.rs).
    pub(crate) executing: std::collections::BTreeSet<String>,
    /// The jobs the agents and Asistan started, by id, while they go: who, on which drawing, since when (Çalışan
    /// işler, works/); the table's status says neither.
    pub(crate) job_starts: std::collections::BTreeMap<String, crate::works::JobStart>,
    /// What the operations' echo has passed (echo.rs, docs/adr/0622 §7).
    pub(crate) echo: echo::Echo,
}

impl Default for Console {
    fn default() -> Self {
        Self {
            mode: Mode::Console,
            script: script::Script::default(),
            repl: ReplState::default(),
            host: None,
            generation: 0,
            ready: None,
            running: None,
            python: PathBuf::new(),
            source: None,
            check: None,
            failed: None,
            signature: None,
            asked_completion: None,
            asked_signature: 0,
            link: None,
            link_folder: None,
            agents: std::collections::BTreeMap::new(),
            jobs: kentos_headless::rpc::Jobs::default(),
            executing: std::collections::BTreeSet::new(),
            job_starts: std::collections::BTreeMap::new(),
            echo: echo::Echo::default(),
        }
    }
}

impl Console {
    /// A line of the console: the running code's output joins its run;
    /// anything else is the console's own word.
    fn push(&mut self, kind: Kind, text: impl Into<String>) {
        let entry = match kind {
            Kind::Out => EntryKind::Output,
            Kind::Err | Kind::Error => EntryKind::Error,
            Kind::Note => EntryKind::Note,
        };
        let run = self
            .running
            .as_ref()
            .map(|r| r.id)
            .filter(|id| self.repl.pending().is_some_and(|p| p.id == *id));
        match run {
            Some(id) => self.repl.append(id, entry, text),
            None => self.repl.message(entry, text),
        }
    }

    /// The code box a completion is for.
    fn editor(&mut self, target: Target) -> &mut EditorState {
        match target {
            Target::Console => &mut self.repl.input,
            Target::Script => &mut self.script.editor,
        }
    }

    /// Whether the process is running (not whether code is).
    pub fn started(&self) -> bool {
        self.host.is_some()
    }

    /// The console's head (docs/adr/9336): which Python, where it comes from, how it stands; true when the way to set
    /// one up is to be shown. KentOS's managed environment and the user's own Python are said apart.
    pub fn head(&self) -> Option<(String, bool)> {
        use kentos_standards::PythonSource as S;
        let source = self.source?;
        let path = self.python.display();
        let words = match source {
            S::Personal => "KentOS'un yönettiği kişisel ortam",
            S::Env => "KENTOS_PYTHON'un gösterdiği Python",
            S::Checkout => "Geliştirme ortamı (.run/py)",
            S::System => "Sistemdeki python3 (kendi Python'unuz)",
        };
        let missing = |why: &str| match source {
            S::Personal => format!(
                "{words} ({path}) KentOS paketini yükleyemedi: {why}. Ortamı Python ve eklentiler'den yeniden kurun."
            ),
            S::Env => format!("{words} ({path}) KentOS paketini yükleyemedi: {why}."),
            S::Checkout => format!(
                "{words} ({path}) KentOS paketini yükleyemedi: {why}. Ortamı scripts/python/test.sh ile kurun."
            ),
            S::System => format!(
                "{words} kullanılıyor ({path}); KentOS paketi bu Python'da yok: {why}. KentOS'un yönettiği ortamı \
                 kurun ya da kentos paketini bu Python'a kurun."
            ),
        };
        // What Python said when looked at is the closer reason; a start that failed after a good look is said as such.
        Some(match (&self.ready, &self.failed, &self.check) {
            (Some(ready), _, _) => (format!("{words} · {ready}"), false),
            (None, _, Some(Err(why))) => (missing(why), true),
            (None, Some(why), _) => (missing(why), true),
            (None, None, Some(Ok(seen))) => {
                (format!("{words} · {seen} · ilk ifadede başlar"), false)
            }
            (None, None, None) => (format!("{words} ({path}) denetleniyor…"), false),
        })
    }

    /// The console's first line (gis-usage-report GIS-018, docs/adr/1083): ready only once the chosen Python opened
    /// KentOS's session; being checked while it starts; else what the first expression will start.
    pub fn greeting(&self) -> String {
        match (&self.ready, &self.host) {
            (Some(ready), _) => format!("Python oturumunuz hazır ({ready})."),
            (None, Some(_)) => "Python denetleniyor…".to_owned(),
            (None, None) => format!(
                "Python henüz başlatılmadı: ilk ifade {} ile KentOS oturumunu açar.",
                self.python.display()
            ),
        }
    }
}

/// What the Python tab asked for, or what its process said.
#[derive(Debug, Clone)]
pub enum Event {
    /// The console (KentOS UI's REPL): typing, Enter, ↑ and ↓, the
    /// completion list, Temizle, Durdur.
    Repl(ReplEvent),
    /// Durdur from elsewhere (the Betik side's bar).
    Stop,
    Restart,
    /// Betik aç…; the file picked, or none when the dialog was cancelled.
    Open,
    Picked(Option<PathBuf>),
    /// Konsol or Betik.
    Mode(Mode),
    /// The Betik side (script.rs).
    Script(script::Event),
    /// The agents' link opened or closed (link.rs).
    Link,
    /// A program on the link (agents.rs).
    Agent(link::Heard),
    /// A message of the process of this generation.
    Host(u64, Said),
    /// The chosen Python looked at (docs/adr/9336): its path, and its versions or why it holds no kentos package.
    Checked(PathBuf, Result<String, String>),
    /// Python ortamını yapılandır: Uygulama ayarları › Python ve eklentiler.
    Configure,
}

/// Whether `python` opens and holds the kentos package (docs/adr/9336): its version and kentos's, or why not (the last
/// line Python wrote, “ModuleNotFoundError: No module named 'kentos'”).
fn look_at(python: &std::path::Path) -> Result<String, String> {
    let mut command = std::process::Command::new(python);
    command
        .args([
            "-c",
            "import platform, kentos; print(platform.python_version(), kentos.__version__)",
        ])
        .env("PYTHONIOENCODING", "utf-8");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let out = command.output().map_err(|e| format!("açılamadı ({e})"))?;
    if out.status.success() {
        let text = String::from_utf8_lossy(&out.stdout);
        let mut words = text.split_whitespace();
        let (python, kentos) = (words.next().unwrap_or("?"), words.next().unwrap_or("?"));
        return Ok(format!("Python {python} · kentos {kentos}"));
    }
    let said = String::from_utf8_lossy(&out.stderr);
    Err(said
        .lines()
        .rev()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("Python bir hata verdi")
        .to_owned())
}

/// A run that could not start or reach the process: its error, at once.
fn failed(error: impl Into<String>) -> RunResult {
    RunResult {
        stdout: String::new(),
        stderr: error.into(),
        success: false,
        incomplete: false,
        elapsed: Duration::ZERO,
    }
}

/// The selection's two requests (`select`, `selection`) as the console answers them: an extension's process asks them
/// too (extensions/runner.rs).
pub(crate) fn selection_answer(
    doc: &kentos_domain::Document,
    selected: &mut kentos_interaction::Selection,
    method: &str,
    params: &Value,
) -> Result<Value, HeadlessError> {
    selection::answer(doc, selected, method, params)
}

/// Whether a message edits the drawing, and so waits while code writes it (the console's, an extension's): `Some(true)`
/// for one that waits silently (a shortcut: the console's own keys are its editor's), `Some(false)` for one the user is
/// told about once, `None` for one that goes through (looking, panning, Durdur).
pub(crate) fn held(message: &Message) -> Option<bool> {
    match message {
        Message::Key(_) => Some(true),
        Message::Run(_)
        | Message::RunKept(_)
        | Message::RunMethod { .. }
        | Message::SplitChosen { .. }
        | Message::CommandSubmitted
        | Message::CommandRun(_)
        | Message::PromptOption(_)
        | Message::PointCalc(_)
        | Message::LayerVisible(_)
        | Message::LayerLocked(_)
        | Message::Settings(_)
        | Message::Viewport(viewport::Event::Pressed(_) | viewport::Event::RightClick(_)) => {
            Some(false)
        }
        // The CAD layer says which of its messages edit the drawing.
        Message::Cad(event) if event.edits_drawing() => Some(false),
        _ => None,
    }
}

fn no_document() -> HeadlessError {
    HeadlessError::new(
        "no_document",
        "Masaüstünde açık çizim yok: önce bir çizim açın ya da yeni bir proje başlatın.",
    )
}

impl App {
    pub(crate) fn python_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Repl(event) => self.python_repl(event),
            Event::Mode(mode) => {
                self.python.mode = mode;
                if mode == Mode::Console {
                    return iced::widget::operation::focus(view::INPUT);
                }
                Task::none()
            }
            Event::Script(event) => self.script_event(event),
            Event::Link => self.agents_toggle(),
            Event::Agent(heard) => {
                self.agents_heard(heard);
                // An extension audit or trial an agent started: its run goes to the runtime (extensions/audit_agents.rs).
                Task::batch([self.take_agent_runs(), view::follow()])
            }
            Event::Stop => {
                self.python_stop();
                view::follow()
            }
            Event::Restart => {
                self.python_stop();
                self.python.push(
                    Kind::Note,
                    "Yeni oturum: tanımlanan adlar silindi; sonraki çalıştırma yeni bir Python'da.",
                );
                // The Python chosen now looked at again: one set up meanwhile is taken (docs/adr/9336).
                self.python.check = None;
                self.python.failed = None;
                Task::batch([self.python_check(), view::follow()])
            }
            Event::Open => Task::perform(
                async {
                    let file = rfd::AsyncFileDialog::new()
                        .set_title("Python betiği aç")
                        .add_filter("Python betiği (.py)", &["py"])
                        .pick_file()
                        .await?;
                    Some(file.path().to_path_buf())
                },
                |path| Message::Python(Event::Picked(path)),
            ),
            Event::Picked(None) => Task::none(),
            Event::Picked(Some(path)) => match std::fs::read_to_string(&path) {
                Ok(code) => self.python_run_titled(code, path.display().to_string()),
                Err(e) => {
                    self.python
                        .push(Kind::Error, format!("{} okunamadı: {e}", path.display()));
                    view::follow()
                }
            },
            Event::Host(generation, said) => {
                if generation != self.python.generation {
                    return Task::none();
                }
                self.python_said(said)
            }
            // An answer for the Python chosen now; one for another is stale.
            Event::Checked(python, seen) => {
                if python == self.python.python {
                    self.python.check = Some(seen);
                }
                Task::none()
            }
            Event::Configure => {
                self.open_settings_at(crate::settings_sections::Section::Python);
                Task::none()
            }
        }
    }

    /// The Python tab shown (docs/adr/9336): the chosen Python looked at once, on a thread of its own, whether it holds
    /// the kentos package; nothing stays running. Again after Yeniden başlat.
    pub(crate) fn python_check(&mut self) -> Task<Message> {
        if self.python.check.is_some()
            || self.python.host.is_some()
            || self.python.running.is_some()
        {
            return Task::none();
        }
        let (python, source) = kentos_standards::interpreter_choice();
        self.python.python = python.clone();
        self.python.source = Some(source);
        iced_runtime::task::blocking(
            move |mut out: iced::futures::channel::mpsc::Sender<Message>| {
                let seen = look_at(&python);
                let answer = Message::Python(Event::Checked(python, seen));
                let _ = iced::futures::executor::block_on(iced::futures::SinkExt::send(
                    &mut out, answer,
                ));
            },
        )
    }

    /// The console's own events: Enter sends the code to the process, Durdur
    /// stops it; the rest is the REPL's (its box, history and list), after
    /// which the process is asked for the list's names and the call's signature.
    fn python_repl(&mut self, event: ReplEvent) -> Task<Message> {
        match event {
            ReplEvent::Interrupt => {
                self.python_stop();
                view::follow()
            }
            ReplEvent::Submit => {
                if self.python.running.is_some() {
                    return Task::none();
                }
                let Some(request) = self.python.repl.update(ReplEvent::Submit) else {
                    return Task::none();
                };
                self.python.signature = None;
                self.python_exec(request, None)
            }
            other => {
                let moved = matches!(
                    other,
                    ReplEvent::Edit(_) | ReplEvent::History(_) | ReplEvent::Undo | ReplEvent::Redo
                );
                let explicit = matches!(other, ReplEvent::Complete(CompletionEvent::Request));
                let _ = self.python.repl.update(other);
                let asked = self.python_ask_completion(Target::Console, explicit);
                if moved {
                    return Task::batch([asked, self.python_ask_signature()]);
                }
                asked
            }
        }
    }

    /// Runs a file's code (Betik aç…, the Betik side) in the console's
    /// Python: the console shows it by its name (`file` names it in the
    /// tracebacks too), and it stays out of the console's history.
    pub(crate) fn python_run_titled(&mut self, code: String, file: String) -> Task<Message> {
        let code = code.trim_end().to_owned();
        if code.trim().is_empty() || self.python.running.is_some() {
            return Task::none();
        }
        let Some(request) = self.python.repl.submit_titled(code, &file) else {
            return Task::none();
        };
        self.python.signature = None;
        self.python_exec(request, Some(file))
    }

    /// Sends the REPL's request to the process (started when there is none);
    /// the run is one undo step from its first write.
    fn python_exec(&mut self, request: Request, file: Option<String>) -> Task<Message> {
        // One code writes the drawing at a time: an extension's run is one undo step too (extensions/runner.rs).
        if let Some(writer) = self.extension_writing() {
            self.python.repl.finish(
                request.id,
                failed(format!(
                    "{writer} çizime yazıyor: bitince ya da Durdur'a basılınca yeniden çalıştırın."
                )),
            );
            return view::follow();
        }
        let mut started = Task::none();
        if self.python.host.is_none() {
            match self.python_start() {
                Ok(task) => started = task,
                Err(e) => {
                    self.python.repl.finish(request.id, failed(e));
                    return view::follow();
                }
            }
        }
        let mut exec = json!({"type": "exec", "id": request.id, "code": request.source});
        if let Some(name) = &file {
            exec["name"] = json!(name);
        }
        let sent = self.python.host.as_ref().is_some_and(|h| h.send(&exec));
        if !sent {
            self.python.host = None;
            self.python.repl.finish(
                request.id,
                failed("Python'a ulaşılamadı: yeniden başlatıldı, kodu yeniden çalıştırın."),
            );
            return Task::batch([started, view::follow()]);
        }
        let title = file.unwrap_or_else(|| {
            request
                .source
                .lines()
                .next()
                .unwrap_or_default()
                .trim()
                .to_owned()
        });
        self.python.running = Some(Run {
            id: request.id,
            session: self.document.as_ref().map_or(0, |d| d.session),
            group: None,
            label: None,
            depth: 0,
            poisoned: false,
            told: false,
            title,
            started: Instant::now(),
        });
        Task::batch([started, view::follow()])
    }

    fn python_start(&mut self) -> Result<Task<Message>, String> {
        self.python.generation += 1;
        let (python, source) = kentos_standards::interpreter_choice();
        self.python.python = python.clone();
        self.python.source = Some(source);
        let (process, task) = host::Host::start(&python, self.python.generation, |g, said| {
            Message::Python(Event::Host(g, said))
        })
        .inspect_err(|why| self.python.failed = Some(why.clone()))?;
        self.python.host = Some(process);
        self.python.ready = None;
        self.python.failed = None;
        Ok(task)
    }

    fn python_said(&mut self, said: Said) -> Task<Message> {
        match said {
            Said::Message(m) => match m.get("type").and_then(Value::as_str) {
                Some("ready") => {
                    let python = m.get("python").and_then(Value::as_str).unwrap_or("?");
                    let kentos = m.get("kentos").and_then(Value::as_str).unwrap_or("?");
                    self.python.ready = Some(format!("Python {python} · kentos {kentos}"));
                    self.python.failed = None;
                    Task::none()
                }
                Some("out") => {
                    let kind = match m.get("stream").and_then(Value::as_str) {
                        Some("err") => Kind::Err,
                        _ => Kind::Out,
                    };
                    let text = m.get("text").and_then(Value::as_str).unwrap_or_default();
                    self.python.push(kind, text.replace("\r\n", "\n"));
                    view::follow()
                }
                Some("call") => {
                    self.python_call(&m);
                    Task::none()
                }
                Some("done") => {
                    self.python_done(&m);
                    view::follow()
                }
                Some("completions") => {
                    let id = m.get("id").and_then(Value::as_u64);
                    if let Some((target, generation)) = self.python.asked_completion
                        && id == Some(generation)
                    {
                        self.python.asked_completion = None;
                        let items = assist::items(&m);
                        self.python
                            .editor(target)
                            .completion
                            .receive(generation, items);
                    }
                    Task::none()
                }
                Some("signature") => {
                    if m.get("id").and_then(Value::as_u64) == Some(self.python.asked_signature) {
                        self.python.signature = assist::Signature::of(&m);
                    }
                    Task::none()
                }
                _ => Task::none(),
            },
            Said::Garbled(line) => {
                self.python.push(Kind::Err, line);
                view::follow()
            }
            Said::Stderr(text) => {
                self.python.push(Kind::Err, text);
                view::follow()
            }
            Said::Closed => {
                self.python_closed();
                view::follow()
            }
        }
    }

    /// A request of the running code, answered on the drawing.
    fn python_call(&mut self, m: &Value) {
        let id = m.get("id").cloned().unwrap_or(Value::Null);
        let method = m.get("method").and_then(Value::as_str).unwrap_or_default();
        let params = m.get("params").cloned().unwrap_or(Value::Null);
        let reply = match self.python_answer(method, &params) {
            Ok(result) => json!({"type": "reply", "id": id, "ok": true, "result": result}),
            Err(e) => {
                json!({"type": "reply", "id": id, "ok": false, "code": e.code, "message": e.message})
            }
        };
        if let Some(h) = &self.python.host {
            h.send(&reply);
        }
    }

    fn python_answer(&mut self, method: &str, params: &Value) -> Result<Value, HeadlessError> {
        let Some(run) = self.python.running.as_mut() else {
            return Err(HeadlessError::new("busy", "Konsolda çalışan bir kod yok."));
        };
        // A run is one step already: a group names it, a failed one takes it back.
        match method {
            "begin_group" => {
                if run.group.is_none() && run.label.is_none() {
                    run.label = params
                        .get("label")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                }
                run.depth += 1;
                return Ok(Value::Null);
            }
            "end_group" => {
                run.depth = run.depth.saturating_sub(1);
                return Ok(json!(true));
            }
            "cancel_group" => {
                run.depth = run.depth.saturating_sub(1);
                run.poisoned = true;
                return Ok(json!(true));
            }
            _ => {}
        }
        let Some(doc) = self.document.as_mut() else {
            return Err(no_document());
        };
        if run.session != doc.session {
            return Err(no_document());
        }
        if matches!(method, "select" | "selection") {
            return selection::answer(&doc.model, &mut self.selection, method, params);
        }
        if method == "view" {
            return Ok(agents::view_answer(
                &self.viewport.camera,
                doc.model.settings().plot_scale,
            ));
        }
        // A command's execute (by `run`, or by the protocol's `call`, whose form is execute when not
        // given) and a replay write: the run's step opens with the first.
        let op = params.get("op").and_then(Value::as_str);
        let writes = match method {
            "run" => op == Some("execute"),
            "call" => op.is_none_or(|o| o == "execute"),
            "replay" => true,
            _ => false,
        };
        if writes && run.group.is_none() {
            run.group = Some(doc.model.begin_group(run.label.as_deref().unwrap_or(STEP)));
        }
        let mut answer = kentos_headless::rpc::call_from(
            &mut doc.model,
            None,
            doc.path.as_deref(),
            method,
            params,
        )?;
        if method == "summary"
            && let Some(fields) = answer.as_object_mut()
        {
            if let Some(path) = &doc.path {
                fields.insert("path".into(), json!(path.display().to_string()));
            }
            fields.insert("legacy".into(), json!(doc.legacy));
        }
        Ok(answer)
    }

    /// The code ended: its step is kept, or taken back when it raised or a group failed.
    fn python_done(&mut self, m: &Value) {
        let id = m.get("id").and_then(Value::as_u64);
        let Some(run) = self.python.running.take_if(|r| Some(r.id) == id) else {
            return;
        };
        let ok = m.get("ok").and_then(Value::as_bool) == Some(true);
        let error = m.get("error").and_then(Value::as_str).unwrap_or_default();
        // The run's end in the console: its traceback, and how long it ran.
        self.python.repl.finish(
            run.id,
            RunResult {
                stdout: String::new(),
                stderr: if ok { String::new() } else { error.to_owned() },
                success: ok,
                incomplete: false,
                elapsed: run.started.elapsed(),
            },
        );
        // The script run whole: the cursor goes to the line it stopped on.
        if !ok
            && run.title == self.python.script.run_name()
            && let Some(line) = script::failed_line(error, &run.title)
        {
            self.python.script.show_line(line);
        }
        let poisoned = run.poisoned;
        let title = run.title.clone();
        let exception = m
            .get("exception")
            .and_then(Value::as_str)
            .unwrap_or("hata")
            .to_owned();
        let wrote = self.python_close(run, ok && !poisoned);
        match (ok, poisoned, wrote) {
            (true, false, true) => self.output(format!("Python: {title}")),
            (true, true, true) => {
                self.python.push(
                    Kind::Note,
                    "Betikte bir grup başarısız oldu: bu çalıştırmanın çizime yazdıkları geri alındı.",
                );
            }
            (false, _, true) => {
                self.python.push(
                    Kind::Note,
                    "Bu çalıştırmanın çizime yazdıkları geri alındı.",
                );
                self.warn(format!(
                    "Python: {exception}; çalıştırmanın çizime yazdıkları geri alındı."
                ));
            }
            _ => {}
        }
    }

    /// Ends a run's step, kept or taken back; whether it had written.
    fn python_close(&mut self, run: Run, keep: bool) -> bool {
        let Some(group) = run.group else {
            return false;
        };
        let Some(doc) = self.document.as_mut().filter(|d| d.session == run.session) else {
            return false;
        };
        // Inside the group nothing is an edit yet: what it gathered says whether it wrote.
        let wrote = doc.model.group_changes() > 0;
        if keep {
            doc.model.end_group(group);
        } else {
            doc.model.cancel_group(group);
        }
        wrote
    }

    /// Durdur: the process goes (a new one for the next run) and what the
    /// running code wrote is taken back. The console says it stopped.
    pub(crate) fn python_stop(&mut self) {
        let run = self.python.running.take();
        self.python.host = None;
        self.python.generation += 1;
        self.python.ready = None;
        if let Some(run) = run {
            let _ = self.python.repl.update(ReplEvent::Interrupt);
            if self.python_close(run, false) {
                self.python.push(
                    Kind::Note,
                    "Bu çalıştırmanın çizime yazdıkları geri alındı.",
                );
            }
        }
    }

    /// The process ended by itself.
    fn python_closed(&mut self) {
        let was_ready = self.python.ready.is_some();
        self.python.host = None;
        self.python.ready = None;
        // A Python that never opened KentOS's session did not close unexpectedly: it did not start (GIS-018). One
        // message says which Python, where to choose another and how to try again.
        let start = format!(
            "Python başlatılamadı ({}): KentOS oturumu açılmadı; kentos paketi bu Python'da kurulu olmayabilir. Ayarlar › Python ve eklentiler'den başka bir Python seçin ya da kurun, sonra Yeniden başlat'a basın.",
            self.python.python.display()
        );
        // The console's head says it with the way to set Python up (docs/adr/9336).
        if !was_ready {
            self.python.failed = Some("KentOS oturumu açılmadı".to_owned());
        }
        if let Some(run) = self.python.running.take() {
            let id = run.id;
            let wrote = self.python_close(run, false);
            self.python.repl.finish(
                id,
                failed(match (was_ready, wrote) {
                    (false, _) => start.as_str(),
                    (true, true) => {
                        "Python beklenmedik biçimde kapandı; bu çalıştırmanın çizime yazdıkları geri alındı."
                    }
                    (true, false) => "Python beklenmedik biçimde kapandı.",
                }),
            );
        } else if !was_ready {
            self.python.push(Kind::Error, start);
        }
    }

    /// Asks the process for the names that can end the word at a box's
    /// cursor, when its list waits for them (the REPL and the script editor
    /// open the list as code is typed, or with Ctrl+Space). Ctrl+Space
    /// (`explicit`) starts the process when there is none yet; typing alone
    /// does not, nor is a running one asked while code runs: the list keeps
    /// the names in the code.
    pub(crate) fn python_ask_completion(
        &mut self,
        target: Target,
        explicit: bool,
    ) -> Task<Message> {
        let completion = &self.python.editor(target).completion;
        let Some(request) = completion
            .request
            .clone()
            .filter(|_| completion.open && completion.loading)
        else {
            return Task::none();
        };
        if self.python.asked_completion == Some((target, request.generation)) {
            return Task::none();
        }
        if self.python.running.is_some() || (self.python.host.is_none() && !explicit) {
            let completion = &mut self.python.editor(target).completion;
            let local = completion.items.clone();
            completion.receive(request.generation, local);
            return Task::none();
        }
        let mut started = Task::none();
        if self.python.host.is_none() {
            match self.python_start() {
                Ok(task) => started = task,
                Err(e) => {
                    self.python.push(Kind::Error, e);
                    return view::follow();
                }
            }
        }
        let cursor = assist::offset(&request.source, request.line, request.column);
        self.python.asked_completion = Some((target, request.generation));
        let ask = json!({"type": "complete", "id": request.generation, "code": request.source, "cursor": cursor});
        if let Some(h) = &self.python.host {
            h.send(&ask);
        }
        started
    }

    /// Asks for the call the console's cursor is in, when it is in one and the process runs idle.
    fn python_ask_signature(&mut self) -> Task<Message> {
        let (code, cursor) = assist::caret(&self.python.repl.input.content);
        let before: String = code.chars().take(cursor).collect();
        if !before.contains('(') || self.python.running.is_some() {
            self.python.signature = None;
            return Task::none();
        }
        let Some(h) = &self.python.host else {
            return Task::none();
        };
        self.python.asked_signature += 1;
        h.send(&json!({"type": "signature", "id": self.python.asked_signature, "code": code, "cursor": cursor}));
        Task::none()
    }

    /// While code runs the drawing takes no other edit; the first refusal is
    /// said once (the web's words for a busy document).
    pub(crate) fn while_scripting(&mut self, message: &Message) -> Option<Task<Message>> {
        let run = self.python.running.as_mut()?;
        let quiet = held(message)?;
        if !quiet && !run.told {
            run.told = true;
            self.output(
                "Python kodu çalışıyor: çizim, çalıştırma bitene ya da Durdur'a basılana kadar düzenlenemez.",
            );
        }
        Some(Task::none())
    }
}
