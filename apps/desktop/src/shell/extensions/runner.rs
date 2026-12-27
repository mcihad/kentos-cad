//! Bir eklentinin Python'u çalışırken (docs/adr/8057 §6): an extension's commands run in a
//! process of its own, one for each extension version, in the extension's own environment (environment.rs):
//! `<ortam>/python -I -m kentos.ext_host`, started when one of its contributions is first called (PY-RUN-05).
//!
//! - **The broker:** the process asks for the drawing as the console does (docs/adr/0132), and KentOS answers on its
//!   own drawing within what the user granted: reading with `document.read`, writing with `document.write`
//!   (PY-RUN-06…08); never another drawing than the one open when the run began (PY-RUN-16). A run is one undo step,
//!   named after the command, taken back when it raises or is stopped. An extension is a third party's code, not the
//!   user's own: it reads the drawing as an agent does, the values of the fields the drawing hides cut and a call
//!   naming them refused; the console's code is its owner's and reads it whole.
//! - **One writer at a time:** while a run that may write goes, the drawing takes no other edit, as while the
//!   console's code runs (an edit of the user's would join its step, or be taken back with it); looking, panning and
//!   Durdur go on (EKL-04). Nor does the console, an agent or another extension write meanwhile.
//! - **Durdur:** first asked of the code (`ctx.check()`); a process that has not answered in [`KILL_AFTER`] is ended
//!   and what the run wrote is taken back (PY-RUN-12). The next call starts a new process.
//! - **Told plainly:** a failure is written to the extension's log with its traceback and said by a notice naming the
//!   extension; a process that ends by itself is a crash for the watchdog (PY-RUN-13, D6).
//! - **A separate process is not a sandbox** (PY-RUN-19, 20): an extension runs with the user's rights; the broker
//!   only bounds what it asks of KentOS.
//! - **Its package stays as installed:** Python writes the bytecode of what it imports beside the source
//!   (`__pycache__`), and the package's integrity check rightly refuses files added to it (a `.pyc` there runs in the
//!   source's place): the extension stopped at the next start after its first run (measured in the real window, 14
//!   November 2026). The bytecode goes to the environment's own folder (`-X pycache_prefix`, which `-I` keeps), and
//!   is removed with it.

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::Task;
use kentos_extension_host::Record;
use kentos_extensions::manifest::Capability;
use kentos_headless::HeadlessError;
use kentos_ui::widget::Toast;
use serde_json::{Value, json};

use super::{Event, msg};
use crate::app::{App, Message};
use crate::python::host::{Host, Said};
use crate::works::By;

/// How long a stopped run is given before its process is ended.
pub(crate) const KILL_AFTER: Duration = Duration::from_secs(5);

/// What a run keeps of what it printed.
const KEPT_OUTPUT: usize = 64 * 1024;

/// A contribution called, as KentOS runs it.
#[derive(Debug)]
pub(crate) struct ExtRun {
    pub(crate) id: u64,
    /// `command` …, as the process is told.
    pub(crate) kind: &'static str,
    pub(crate) local: String,
    pub(crate) title: String,
    pub(crate) started: Instant,
    /// The drawing it runs on (`Document::session`); none without one.
    pub(crate) session: Option<u64>,
    /// Its undo step, open from its first write.
    pub(crate) group: Option<kentos_domain::Group>,
    pub(crate) label: Option<String>,
    /// A group of its code failed: taken back at its end.
    pub(crate) poisoned: bool,
    /// Durdur pressed.
    pub(crate) stopping: Option<Instant>,
    /// The user was told the drawing waits for it.
    pub(crate) told: bool,
    /// What it printed and wrote to its errors, the newest [`KEPT_OUTPUT`] bytes.
    pub(crate) output: String,
    /// How far it said it is: done, total, words.
    pub(crate) progress: Option<(f64, Option<f64>, Option<String>)>,
    /// What it was granted of the drawing.
    pub(crate) read: bool,
    pub(crate) write: bool,
    /// The notice saying it runs, with its Durdur; none for a run its panel tells of alone ([`App::ext_panel_tells`]).
    pub(crate) notice: Option<kentos_ui::widget::toast::Id>,
    /// It had a file opened (`file.open`, panel_files.rs): one a run.
    pub(crate) opened: bool,
    /// It opened a panel or brought one in front: with no words of its own, that is its answer.
    pub(crate) showed: bool,
    /// The panel whose button started it: its rows go there (panels.rs, docs/adr/8057 §24).
    pub(crate) origin: Option<super::panels::PanelOrigin>,
    /// Who started it: an agent's run does not write the drawing and is answered to the agent (agent_runs.rs).
    pub(crate) by: By,
}

/// An extension version's process.
pub(crate) struct Runner {
    pub(crate) version: String,
    pub(crate) generation: u64,
    host: Host,
    pub(crate) ready: bool,
    pub(crate) run: Option<ExtRun>,
    /// When its last run ended: a process left unused for [`kentos_python_env::process::IDLE`] is closed (D6, Ö·9).
    pub(crate) ended: Option<Instant>,
}

impl Runner {
    /// A message to its process (a reply to a call answered later: a dialog's, dialogs.rs).
    pub(crate) fn send(&self, message: &Value) {
        self.host.send(message);
    }
}

impl std::fmt::Debug for Runner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Runner")
            .field("version", &self.version)
            .field("generation", &self.generation)
            .field("ready", &self.ready)
            .field("run", &self.run)
            .finish_non_exhaustive()
    }
}

/// What a run of a contribution needs, found from the manifest, the grants and the environment, ready to start.
/// A drawing tool drawing: whose, which, its title and what the user draws.
#[derive(Clone, Debug)]
pub(crate) struct Capturing {
    pub ext: String,
    pub local: String,
    pub title: String,
    pub kind: kentos_interaction::capture::Kind,
    /// The only layers its points snap to (the manifest's `snapLayers`; empty: every layer).
    pub snap_layers: Vec<String>,
}

/// The drawn shape as GeoJSON (RFC 7946) in the project's plane, as the extension's code reads it (`ext.Shape`): a
/// rectangle a polygon of its corners, a circle a ring of 64 chords with its centre and radius beside.
pub(crate) fn shape_json(shape: &kentos_interaction::capture::Shape) -> Value {
    use kentos_interaction::capture::Shape;
    let xy = |p: &kentos_interaction::Vec2| json!([p.x, p.y]);
    let ring = |pts: &[kentos_interaction::Vec2]| {
        let mut r: Vec<Value> = pts.iter().map(xy).collect();
        if let Some(first) = pts.first() {
            r.push(xy(first));
        }
        Value::Array(r)
    };
    match shape {
        Shape::Point(p) => json!({ "type": "Point", "coordinates": xy(p) }),
        Shape::Line(pts) => {
            json!({ "type": "LineString", "coordinates": pts.iter().map(xy).collect::<Vec<_>>() })
        }
        Shape::Polygon(pts) => json!({ "type": "Polygon", "coordinates": [ring(pts)] }),
        Shape::Circle { center, radius } => {
            let pts: Vec<kentos_interaction::Vec2> = (0..64)
                .map(|i| {
                    let a = f64::from(i) / 64.0 * std::f64::consts::TAU;
                    kentos_interaction::Vec2::new(
                        center.x + radius * kentos_num::cos(a),
                        center.y + radius * kentos_num::sin(a),
                    )
                })
                .collect();
            json!({
                "type": "Polygon",
                "coordinates": [ring(&pts)],
                "circle": { "center": xy(center), "radius": radius },
            })
        }
    }
}

#[derive(Clone, Debug)]
pub struct Launch {
    kind: &'static str,
    handler: String,
    title: String,
    /// The environment's Python.
    python: PathBuf,
    /// The package's folder, its code's root.
    source: PathBuf,
    /// Where its bytecode goes: its environment's folder, never the package's.
    pycache: PathBuf,
    /// The extension's own data folder (`ctx.data`), made when its code first asks.
    data: Option<PathBuf>,
    /// The content digest of the version it runs, as its files were checked against it.
    digest: String,
    version: String,
    read: bool,
    write: bool,
    /// Who asked for it (agent_runs.rs).
    by: By,
}

/// A run's progress as its notice and panel show it: the share done (none without a total) and its words: "%40 ·
/// 3. yapı numaralanıyor", "%40", the code's words alone, or the steps done.
pub(crate) fn progress_words(
    progress: &(f64, Option<f64>, Option<String>),
) -> (Option<f32>, String) {
    let (done, total, text) = progress;
    let share = total
        .filter(|t| *t > 0.0)
        .map(|t| (done / t).clamp(0.0, 1.0) as f32);
    let text = text.as_deref().map(str::trim).filter(|t| !t.is_empty());
    let words = match (share, text) {
        (Some(s), Some(t)) => format!("%{:.0} · {t}", s * 100.0),
        (Some(s), None) => format!("%{:.0}", s * 100.0),
        (None, Some(t)) => t.to_owned(),
        (None, None) => format!("{done:.0} adım"),
    };
    (share, words)
}

#[cfg(test)]
impl Launch {
    /// A run of a command as the background step would hand it over: reading, and writing when `write`.
    pub(crate) fn for_test(
        python: PathBuf,
        source: PathBuf,
        handler: &str,
        title: &str,
        write: bool,
    ) -> Launch {
        Launch {
            kind: "command",
            handler: handler.to_owned(),
            title: title.to_owned(),
            pycache: source.join("pyc-test"),
            data: Some(source.join("veri-test")),
            digest: "sha256:0".to_owned(),
            python,
            source,
            version: "1.0.0".to_owned(),
            read: true,
            write,
            by: By::You,
        }
    }

    /// The same, asked for by `by` (agent_runs.rs).
    pub(crate) fn asked_by(mut self, by: By) -> Launch {
        self.by = by;
        self
    }
}

/// The interpreter's arguments for an extension's process, the headless hosts' too (`kentos_python_env::process`).
pub(crate) use kentos_python_env::process::interpreter_args;

/// What finding the environment needs, gathered without touching the disk.
struct Plan {
    launch: Launch,
    uv: PathBuf,
    root: PathBuf,
    interpreter: kentos_python_env::python::Interpreter,
    lock_file: String,
    /// Installed from a working folder: its environment is a development one (docs/adr/8057 §97).
    development: bool,
}

pub(super) fn refused(code: &'static str, message: &str) -> HeadlessError {
    HeadlessError::new(code, message)
}

/// Whether a method of the broker writes the drawing: a command's execute (by `run`, or by `call`, whose form is
/// execute when not given) and a replay.
pub(super) fn writes(method: &str, params: &Value) -> bool {
    let op = params.get("op").and_then(Value::as_str);
    match method {
        "run" => op == Some("execute"),
        "call" => op.is_none_or(|o| o == "execute"),
        "replay" => true,
        _ => false,
    }
}

/// Why the broker does not answer a method it does not know ([`answered`]).
pub(super) const NOT_FOR_EXTENSIONS: &str =
    "Eklentiler bunu isteyemez: geri alma, yineleme ve dosya işlemleri kullanıcınındır.";
/// Why an extension without `document.write` is not answered a write.
pub(super) const NO_WRITE: &str = "Eklenti çizime yazma izni (document.write) istemedi; yazamaz.";
/// Why a command an agent runs is not answered a write: an agent's write is planned and shown first, a command has no
/// plan (docs/adr/8057 §131).
pub(super) const NO_AGENT_WRITE: &str = "Komutu bir ajan çalıştırıyor: eklenti böyle çizime yazamaz. Yazan komutu kullanıcı çalıştırır.";
/// Why an extension without `document.read` is not answered a read.
pub(super) const NO_READ: &str = "Eklenti çizimi okuma izni (document.read) istemedi; okuyamaz.";

/// What the broker answers at all; anything else (undo, redo, files) is the user's, never an extension's.
pub(super) fn answered(method: &str) -> bool {
    matches!(
        method,
        "summary"
            | "layers"
            | "blocks"
            | "arrays"
            | "constraints"
            | "entities"
            | "entity"
            | "measure"
            | "measureMany"
            | "picture"
            | "copy"
            | "select"
            | "selection"
            | "run"
            | "call"
            | "replay"
            | "relax"
    )
}

impl App {
    /// The contribution's handler and what finding its environment needs; why not, in a sentence, when it cannot run.
    /// Nothing here reads the disk: the window does not wait.
    fn ext_plan(&self, ext: &str, kind: &str, local: &str) -> Result<Plan, String> {
        let registry = self
            .extensions
            .registry
            .as_ref()
            .ok_or("Eklenti kayıt defteri açık değil.")?;
        let manifest = registry.manifest(ext).ok_or("Eklenti kurulu değil.")?;
        let (handler, title) = match kind {
            "command" => manifest
                .entrypoints
                .commands
                .iter()
                .find(|c| c.id == local)
                .map(|c| (c.handler.clone(), c.title.clone())),
            "drawingTool" => manifest
                .entrypoints
                .drawing_tools
                .iter()
                .find(|t| t.id == local)
                .map(|t| (t.handler.clone(), t.title.clone())),
            _ => None,
        }
        .ok_or_else(|| format!("“{local}” bu eklentinin bir komutu değil."))?;
        let grant = registry.grant(ext).ok_or("Eklenti kurulu değil.")?;
        if !grant.python {
            return Err("Python işlevleri kurulumda seçilmedi.".to_owned());
        }
        let project = manifest
            .python
            .as_ref()
            .ok_or("Eklentinin Python işlevi yok.")?;
        let source = registry.package_dir(ext).ok_or("Eklentinin paketi yok.")?;
        let p = &self.python_setup;
        let (Some(crate::python_setup::OwnPython::Ready(interpreter, _)), Some(root), Some(uv)) =
            (&p.python, &p.root, p.ready_uv())
        else {
            return Err(p.why_not().to_owned());
        };
        Ok(Plan {
            launch: Launch {
                kind: if kind == "drawingTool" {
                    "drawingTool"
                } else {
                    "command"
                },
                handler,
                title,
                python: PathBuf::new(),
                pycache: PathBuf::new(),
                data: registry.data_path(ext),
                digest: registry.digest(ext).unwrap_or_default(),
                source,
                version: manifest.version.to_string(),
                read: grant.capabilities.contains(&Capability::DocumentRead)
                    || grant.capabilities.contains(&Capability::DocumentWrite),
                write: grant.capabilities.contains(&Capability::DocumentWrite),
                by: self.ext_asked_by(ext, local),
            },
            uv,
            root: root.clone(),
            interpreter: interpreter.clone(),
            lock_file: project.lock_file.clone(),
            development: registry.developed(ext),
        })
    }

    /// Runs an extension's contribution: its environment found in the background (and this KentOS's library put in it
    /// when it holds another), then its process started when it has none and the call sent.
    pub(crate) fn ext_run(&mut self, ext: &str, kind: &str, local: &str) -> Task<Message> {
        // An audit rule reads the layers as data in the pool; its findings go to Eklenti denetimi (audits.rs).
        if kind == "audit" {
            return self.ext_audit_run(ext, local);
        }
        let name = self.extension_name(ext);
        // A drawing tool draws first (capture.rs): its run comes with the shape drawn (`ext_capture_tasks`).
        if kind == "drawingTool" && self.extensions.capture_shape.is_none() {
            return self.ext_capture_start(ext, local);
        }
        let going = self.extensions.runners.get(ext);
        if let Some(title) = going.and_then(|r| Some(r.run.as_ref()?.title.clone())) {
            if self.ext_follow_dropped(ext, local) {
                return Task::none();
            }
            let busy = format!("“{title}” sürüyor: bitmesini bekleyin ya da Durdur'a basın.");
            self.toast(
                Toast::info(format!("{name}: “{title}” sürüyor"))
                    .body("Bitmesini bekleyin ya da Durdur'a basın."),
            );
            self.ext_panel_dropped(ext, local, &busy);
            return Task::none();
        }
        let plan = match self.ext_plan(ext, kind, local) {
            Ok(plan) => plan,
            Err(_) if self.ext_follow_dropped(ext, local) => return Task::none(),
            Err(why) => {
                self.ext_panel_dropped(ext, local, &why);
                self.toast(Toast::warning(format!("{name}: çalıştırılamadı")).body(why));
                return Task::none();
            }
        };
        let (owner, kind, local) = (ext.to_owned(), kind.to_owned(), local.to_owned());
        let asked = owner.clone();
        crate::python_setup::in_background(
            move || {
                let lock = kentos_python_env::extension::lock_digest(
                    &plan.launch.source,
                    &plan.lock_file,
                )?;
                let ready = kentos_python_env::extension::find(
                    &plan.root,
                    &asked,
                    &plan.launch.version,
                    &lock,
                    &plan.interpreter.version,
                    plan.development,
                )
                .ok_or_else(|| {
                    "Bu eklentinin Python ortamı hazırlanmadı: Eklentiler › Python ortamı."
                        .to_owned()
                })?;
                let wheel = kentos_python_env::sdk::find(
                    &kentos_python_env::sdk::dirs(),
                    env!("CARGO_PKG_VERSION"),
                )?;
                let ready = kentos_python_env::extension::refresh_library(
                    &plan.uv, &plan.root, &ready, &wheel,
                )?;
                Ok(Launch {
                    pycache: kentos_python_env::extension::place(&plan.root, &ready.key)
                        .join(kentos_python_env::extension::BYTECODE),
                    python: ready.python,
                    ..plan.launch
                })
            },
            Err("hazırlık yarıda kaldı".to_owned()),
            move |launch| {
                msg(Event::Launch(
                    owner.clone(),
                    kind.clone(),
                    local.clone(),
                    launch,
                ))
            },
        )
    }

    /// The environment found: the process started when it has none, the call sent, a notice with Durdur.
    pub(crate) fn ext_launch(
        &mut self,
        ext: &str,
        kind: &str,
        local: &str,
        launch: Result<Launch, String>,
    ) -> Task<Message> {
        let name = self.extension_name(ext);
        let mut call = match launch {
            Ok(call) => call,
            Err(_) if self.ext_follow_dropped(ext, local) => return Task::none(),
            Err(why) => {
                self.ext_panel_dropped(ext, local, &why);
                self.toast(Toast::warning(format!("{name}: çalıştırılamadı")).body(why));
                return Task::none();
            }
        };
        let agents = call.by != By::You;
        // Nor does what nobody asked for write; it keeps the user from nothing either (panel_document.rs).
        call.write &= !agents && !self.ext_follow_waits(ext, local);
        // Asistan's Durdur came while its environment was looked for.
        if agents && !self.ext_agent_waits(ext, local) {
            if let Some(call) = self.ext_panel_take(ext, local) {
                self.ext_panel_stopped(&call.origin, false);
            }
            return Task::none();
        }
        // Another run started while this one's environment was looked for (two panels' buttons, one extension): a
        // panel's call says so, its button pressable again (it stayed pressed, "…", forever).
        if let Some(run) = self
            .extensions
            .runners
            .get(ext)
            .and_then(|r| r.run.as_ref())
        {
            let busy = format!(
                "“{}” sürüyor: bitmesini bekleyin ya da Durdur'a basın.",
                run.title
            );
            self.ext_panel_dropped(ext, local, &busy);
            return Task::none();
        }
        // One code writes the drawing at a time (the console's, an agent's, another extension's).
        if call.write && self.document.is_some() {
            let busy = if self.python.running.is_some() {
                Some("Konsolda kod çalışıyor".to_owned())
            } else {
                self.extension_writing()
                    .map(|writer| format!("{writer} çizime yazıyor"))
            };
            if let Some(busy) = busy {
                self.ext_panel_dropped(ext, local, &format!("{busy}; bitince yeniden basın."));
                self.toast(
                    Toast::info(format!("{name}: “{}” bekletildi", call.title))
                        .body(format!("{busy}; bitince yeniden çalıştırın.")),
                );
                return Task::none();
            }
        }
        let mut task = Task::none();
        // A process of an older version is let go of; one of this version is kept between runs.
        if self
            .extensions
            .runners
            .get(ext)
            .is_some_and(|r| r.version != call.version)
        {
            self.extensions.runners.remove(ext);
        }
        if !self.extensions.runners.contains_key(ext) {
            self.extensions.runner_generation += 1;
            let generation = self.extensions.runner_generation;
            let owner = ext.to_owned();
            let args = interpreter_args(&call.pycache);
            let args: Vec<&OsStr> = args.iter().map(OsString::as_os_str).collect();
            match Host::start_with(&call.python, &args, generation, move |g, said| {
                msg(Event::Runner(owner.clone(), g, said))
            }) {
                Ok((host, heard)) => {
                    host.send(&json!({
                        "type": "hello",
                        "protocol": 1,
                        "extension": ext,
                        "version": call.version,
                        "digest": call.digest,
                        "source": call.source.display().to_string(),
                        "data": call.data.as_ref().map(|d| d.display().to_string()),
                        "paths": ["src"],
                    }));
                    self.extensions.runners.insert(
                        ext.to_owned(),
                        Runner {
                            version: call.version.clone(),
                            generation,
                            host,
                            ready: false,
                            run: None,
                            ended: None,
                        },
                    );
                    task = heard;
                }
                Err(why) => {
                    self.ext_panel_dropped(ext, local, &why);
                    self.extension_failed(
                        ext,
                        &format!("{kind}:{local}"),
                        "runner_not_started",
                        &why,
                        None,
                    );
                    return Task::none();
                }
            }
        }
        self.extensions.run_counter += 1;
        let id = self.extensions.run_counter;
        let given = agents.then(|| self.ext_agent_started(id));
        let session = self.document.as_ref().map(|d| d.session);
        // A drawing tool's run gives its code the shape drawn (`ext.Shape`); a panel's button, the panel's values.
        let panel = (call.kind == "command")
            .then(|| self.ext_panel_take(ext, local))
            .flatten();
        // Asistan's chat says it runs, with its Durdur.
        let told = call.by == By::Assistant
            || panel
                .as_ref()
                .is_some_and(|p| self.ext_panel_tells(&p.origin));
        let notice = (!told).then(|| {
            self.toasts.push(
                Toast::info(format!("{name}: “{}” çalışıyor", call.title))
                    .body(if agents {
                        "Bağlı ajan başlattı; ayrı süreçte çalışıyor."
                    } else {
                        "Ayrı süreçte, kendi Python ortamında."
                    })
                    .action("Durdur", msg(Event::StopRun(ext.to_owned())))
                    .sticky(),
            )
        });
        let Some(runner) = self.extensions.runners.get_mut(ext) else {
            return task;
        };
        // A right-click menu's command: what the menu was opened on (a layer's id, `ctx.params["layer"]`).
        let target = self
            .extensions
            .target_params
            .take_if(|(e, l, _)| e == ext && l == local)
            .map(|(_, _, params)| params);
        let params = match (call.kind, self.extensions.capture_shape.take()) {
            ("drawingTool", Some(shape)) => json!({ "shape": shape }),
            _ => panel
                .as_ref()
                .map(|p| p.params.clone())
                .or(target)
                .unwrap_or_else(|| json!({})),
        };
        let mut invoke = json!({
            "type": "invoke",
            "id": id,
            "kind": call.kind,
            "local": local,
            "handler": call.handler,
            "params": params,
            "settings": {},
            "document": session.is_some() && call.read,
        });
        // Started from a panel: its code may change that panel as it runs (`ctx.panel`, panel_session.rs).
        if let Some(p) = &panel {
            invoke["panel"] = json!(p.origin.panel);
        }
        if let Some(given) = given {
            invoke["given"] = json!(given);
        }
        runner.host.send(&invoke);
        #[cfg(test)]
        {
            self.extensions.test_last_invoke = Some(invoke.clone());
        }
        runner.run = Some(ExtRun {
            id,
            kind: call.kind,
            local: local.to_owned(),
            title: call.title,
            started: Instant::now(),
            session,
            group: None,
            label: None,
            poisoned: false,
            stopping: None,
            told: false,
            output: String::new(),
            progress: None,
            read: call.read,
            write: call.write,
            notice,
            opened: false,
            showed: false,
            origin: panel.map(|p| p.origin),
            by: call.by,
        });
        if let Some(registry) = self.extensions.registry.as_mut() {
            registry.write_log(
                Record::info("run_started", "Çalıştırıldı.")
                    .of(ext, None)
                    .part(format!("{kind}:{local}")),
            );
        }
        task
    }

    /// Durdur: asked of the code; its process ended if it has not answered in [`KILL_AFTER`].
    pub(crate) fn ext_stop(&mut self, ext: &str) -> Task<Message> {
        // Its dialog answered none: the code waiting in it goes on and hears Durdur.
        self.ext_dialog_close_for(ext);
        self.ext_ai_close_for(ext);
        let Some(runner) = self.extensions.runners.get_mut(ext) else {
            return Task::none();
        };
        let Some(run) = runner.run.as_mut() else {
            return Task::none();
        };
        if run.stopping.is_some() {
            return Task::none();
        }
        run.stopping = Some(Instant::now());
        runner.host.send(&json!({"type": "cancel", "id": run.id}));
        let (owner, id) = (ext.to_owned(), run.id);
        Task::perform(
            async move {
                let (sent, got) = iced::futures::channel::oneshot::channel();
                std::thread::spawn(move || {
                    std::thread::sleep(KILL_AFTER);
                    let _ = sent.send(());
                });
                let _ = got.await;
            },
            move |()| msg(Event::RunOverdue(owner.clone(), id)),
        )
    }

    /// A process unused for [`kentos_python_env::process::IDLE`] is closed (Host's Drop ends it); the next call starts
    /// a new one. One that runs, or ran since, is kept.
    pub(crate) fn ext_idle(&mut self, ext: &str, generation: u64) {
        let idle = self.extensions.runners.get(ext).is_some_and(|r| {
            r.generation == generation
                && r.run.is_none()
                && r.ended
                    .is_some_and(|t| t.elapsed() >= kentos_python_env::process::IDLE)
        });
        if idle {
            self.extensions.runners.remove(ext);
            if let Some(registry) = self.extensions.registry.as_mut() {
                registry.write_log(
                    Record::info("runner_idle", "Süreç boşta kaldığı için kapatıldı.")
                        .of(ext, None),
                );
            }
        }
    }

    /// A stopped run that has not answered: its process is ended, what it wrote taken back.
    pub(crate) fn ext_overdue(&mut self, ext: &str, id: u64) {
        let late = self
            .extensions
            .runners
            .get(ext)
            .and_then(|r| r.run.as_ref())
            .is_some_and(|run| run.id == id);
        if !late {
            return;
        }
        let Some(mut runner) = self.extensions.runners.remove(ext) else {
            return;
        };
        let name = self.extension_name(ext);
        if let Some(mut run) = runner.run.take() {
            self.ext_close(&mut run, false);
            self.dismiss_notice(&run);
            self.ext_agent_done(&run, &json!({ "stopped": true }));
            self.extension_worked(
                ext,
                &format!("{}:{}", run.kind, run.local),
                "run_killed",
                &format!(
                    "Durdur'a {} sn içinde yanıt vermedi; süreci sonlandırıldı, yazdıkları geri alındı.",
                    KILL_AFTER.as_secs()
                ),
            );
            self.toast(
                Toast::warning(format!("{name}: “{}” durduruldu", run.title))
                    .body("Kod Durdur'a yanıt vermedi; süreci sonlandırıldı, çizime yazdıkları geri alındı."),
            );
        }
        // Dropped: the process is ended (Host's Drop), its late lines carry an old generation.
        drop(runner);
    }

    /// The run that may write the open drawing now, as the user reads it: `MEBİS: “MEBİS katmanlarını kur”`.
    pub(crate) fn extension_writing(&self) -> Option<String> {
        let session = self.document.as_ref()?.session;
        let (ext, run) = self.extensions.runners.iter().find_map(|(ext, r)| {
            r.run
                .as_ref()
                .filter(|run| run.write && run.session == Some(session))
                .map(|run| (ext, run))
        })?;
        Some(format!("{}: “{}”", self.extension_name(ext), run.title))
    }

    /// While a run that may write goes the drawing takes no other edit; the first refusal is said once.
    pub(crate) fn while_extension_writes(&mut self, message: &Message) -> Option<Task<Message>> {
        let quiet = crate::python::held(message)?;
        // Its dialog takes the keys (Tab round its fields, Esc its İptal): the run waits for the user there, and
        // holding them left the window without Tab and Esc (real window, 15 November 2026; dialogs.rs).
        if self.extensions.dialog.is_some() && matches!(message, Message::Key(_)) {
            return None;
        }
        let writer = self.extension_writing()?;
        let session = self.document.as_ref().map(|d| d.session);
        let run = self
            .extensions
            .runners
            .values_mut()
            .filter_map(|r| r.run.as_mut())
            .find(|run| run.write && run.session == session)?;
        if !quiet && !run.told {
            run.told = true;
            self.output(format!(
                "{writer} çalışıyor: çizim, bitene ya da Durdur'a basılana kadar düzenlenemez."
            ));
        }
        Some(Task::none())
    }

    fn dismiss_notice(&mut self, run: &ExtRun) {
        if let Some(id) = run.notice {
            self.toasts.dismiss(id);
        }
    }

    /// What an extension's process said.
    pub(crate) fn ext_said(&mut self, ext: &str, generation: u64, said: Said) -> Task<Message> {
        if self
            .extensions
            .runners
            .get(ext)
            .is_none_or(|r| r.generation != generation)
        {
            return Task::none();
        }
        match said {
            Said::Message(m) => {
                self.ext_message(ext, &m);
                // What its panel requests left to do (the cursor in a field, a panel closed), and a panel's input
                // changed while it ran: its command again, with the values now (panels.rs).
                let later = std::mem::take(&mut self.extensions.later);
                let rerun = Task::batch(later.into_iter().chain([self.ext_panel_rerun()]));
                // A run ended: the process is closed if nothing runs in it for a while.
                if m.get("type").and_then(Value::as_str) == Some("done")
                    && let Some(runner) = self.extensions.runners.get_mut(ext)
                    && runner.run.is_none()
                {
                    runner.ended = Some(Instant::now());
                    let owner = ext.to_owned();
                    return Task::batch([
                        rerun,
                        Task::perform(
                            async move {
                                let (sent, got) = iced::futures::channel::oneshot::channel();
                                std::thread::spawn(move || {
                                    std::thread::sleep(kentos_python_env::process::IDLE);
                                    let _ = sent.send(());
                                });
                                let _ = got.await;
                            },
                            move |()| msg(Event::RunnerIdle(owner.clone(), generation)),
                        ),
                    ]);
                }
                return rerun;
            }
            Said::Stderr(text) | Said::Garbled(text) => {
                if let Some(run) = self
                    .extensions
                    .runners
                    .get_mut(ext)
                    .and_then(|r| r.run.as_mut())
                {
                    keep(&mut run.output, &text);
                }
            }
            Said::Closed => self.ext_closed(ext),
        }
        Task::none()
    }

    fn ext_message(&mut self, ext: &str, m: &Value) {
        let kind = m.get("type").and_then(Value::as_str).unwrap_or_default();
        match kind {
            "ready" => {
                if let Some(runner) = self.extensions.runners.get_mut(ext) {
                    runner.ready = true;
                }
            }
            "refused" => {
                let said = m
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let message = format!(
                    "Eklentinin ortamındaki KentOS kitaplığı bu KentOS'la konuşmuyor: {said}"
                );
                let mut title = None;
                if let Some(mut runner) = self.extensions.runners.remove(ext)
                    && let Some(run) = runner.run.take()
                {
                    self.dismiss_notice(&run);
                    self.ext_agent_done(&run, &json!({ "message": message }));
                    title = Some(run.title);
                }
                self.extension_failed(ext, "runner", "runner_refused", &message, None);
                if let Some(title) = title {
                    self.failure_notice(ext, &title, message);
                }
            }
            "out" => {
                let text = m.get("text").and_then(Value::as_str).unwrap_or_default();
                if let Some(run) = self
                    .extensions
                    .runners
                    .get_mut(ext)
                    .and_then(|r| r.run.as_mut())
                {
                    keep(&mut run.output, text);
                }
            }
            "progress" => {
                let mut chat = None;
                if let Some(run) = self
                    .extensions
                    .runners
                    .get_mut(ext)
                    .and_then(|r| r.run.as_mut())
                {
                    let progress = (
                        m.get("done").and_then(Value::as_f64).unwrap_or(0.0),
                        m.get("total").and_then(Value::as_f64),
                        m.get("text").and_then(Value::as_str).map(str::to_owned),
                    );
                    // Its notice shows how far it is: kept and never drawn until 14 November 2026, so a command's
                    // ctx.progress (Yapıları numarala's) said nothing.
                    let (share, words) = progress_words(&progress);
                    run.progress = Some(progress);
                    if run.by == By::Assistant {
                        chat = Some((format!("ext.{ext}.{}", run.local), share, words.clone()));
                    }
                    if let Some(id) = run.notice {
                        self.toasts.edit(id, |t| {
                            t.set_body(words);
                            t.set_progress(share);
                        });
                    }
                }
                if let Some((command, share, words)) = chat {
                    self.assistant_run_goes(&command, share, &words);
                }
            }
            "log" => {
                let text = m.get("text").and_then(Value::as_str).unwrap_or_default();
                let level = m.get("level").and_then(Value::as_str).unwrap_or("info");
                let part = self
                    .extensions
                    .runners
                    .get(ext)
                    .and_then(|r| r.run.as_ref())
                    .map(|run| format!("{}:{}", run.kind, run.local))
                    .unwrap_or_default();
                if let Some(registry) = self.extensions.registry.as_mut() {
                    let record = match level {
                        "error" => Record::error("run_log", text),
                        "warning" => Record::warning("run_log", text),
                        _ => Record::info("run_log", text),
                    };
                    registry.write_log(record.of(ext, None).part(&part));
                }
            }
            "call" => self.ext_broker(ext, m),
            "done" => self.ext_done(ext, m),
            _ => {}
        }
    }

    /// A request of the running code, answered on the drawing within its grants.
    fn ext_broker(&mut self, ext: &str, m: &Value) {
        let id = m.get("id").cloned().unwrap_or(Value::Null);
        let method = m
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let params = m.get("params").cloned().unwrap_or(Value::Null);
        if let Some(e) = self.ext_follow_refuses(ext, &method, &params) {
            if let Some(runner) = self.extensions.runners.get(ext) {
                runner.host.send(
                    &json!({"type": "reply", "id": id, "ok": false, "code": e.code, "message": e.message}),
                );
            }
            return;
        }
        // A dialog waits for the user: answered when it is (dialogs.rs), or now when it cannot open.
        if method == "dialog" {
            let Err(e) = self.ext_dialog_open(ext, id.clone(), &params) else {
                return;
            };
            if let Some(runner) = self.extensions.runners.get(ext) {
                runner.host.send(
                    &json!({"type": "reply", "id": id, "ok": false, "code": e.code, "message": e.message}),
                );
            }
            return;
        }
        // The user's AI agent (ai.rs): `ai.next` is answered when the model speaks.
        if method.starts_with("ai.") {
            let reply = match self.ext_ai(ext, &id, &method, &params) {
                Ok(None) => return,
                Ok(Some(result)) => {
                    json!({"type": "reply", "id": id, "ok": true, "result": result})
                }
                Err(e) => {
                    json!({"type": "reply", "id": id, "ok": false, "code": e.code, "message": e.message})
                }
            };
            if let Some(runner) = self.extensions.runners.get(ext) {
                runner.host.send(&reply);
            }
            return;
        }
        // The whole drawing written, or drawn as a picture: on a thread of its own, the window does not wait.
        if matches!(method.as_str(), "copy" | "picture") {
            if let Some(e) = self.ext_answer_later(ext, &id, &method, &params) {
                let reply = json!({"type": "reply", "id": id, "ok": false, "code": e.code, "message": e.message});
                if let Some(runner) = self.extensions.runners.get(ext) {
                    runner.host.send(&reply);
                }
            }
            return;
        }
        // A document it wrote, opened for the user (panel_files.rs).
        if method == "file.open" {
            let reply = match self.ext_open_file(ext, &params) {
                Ok(result) => json!({"type": "reply", "id": id, "ok": true, "result": result}),
                Err(e) => {
                    json!({"type": "reply", "id": id, "ok": false, "code": e.code, "message": e.message})
                }
            };
            if let Some(runner) = self.extensions.runners.get(ext) {
                runner.host.send(&reply);
            }
            return;
        }
        // Its panel changed as it runs (panel_session.rs): not the drawing's, no grant needed. A refused request is
        // the code's mistake (an id its panel has not, a wrong value): written in its log too, where its author looks,
        // for the code may catch the error and go on.
        let answer = if method.starts_with("panel.") {
            let answer = self.ext_panel_session(ext, &method, &params);
            if let Err(e) = &answer
                && let Some(registry) = self.extensions.registry.as_mut()
            {
                let panel = params.get("panel").and_then(Value::as_str).unwrap_or("?");
                registry.write_log(
                    Record::warning("panel_refused", format!("{method}: {}", e.message))
                        .of(ext, None)
                        .part(format!("panel:{panel}")),
                );
            }
            answer
        } else {
            self.ext_answer(ext, &method, &params)
        };
        let reply = match answer {
            Ok(result) => json!({"type": "reply", "id": id, "ok": true, "result": result}),
            Err(e) => {
                json!({"type": "reply", "id": id, "ok": false, "code": e.code, "message": e.message})
            }
        };
        if let Some(runner) = self.extensions.runners.get(ext) {
            runner.host.send(&reply);
        }
    }

    /// A read of the whole drawing answered from a reading copy of it, in the background ([`App::ext_answered`]); why
    /// not, when the run may not read or its drawing is not open.
    fn ext_answer_later(
        &mut self,
        ext: &str,
        call: &Value,
        method: &str,
        params: &Value,
    ) -> Option<HeadlessError> {
        let Some(runner) = self.extensions.runners.get(ext) else {
            return Some(refused("busy", "Eklentinin çalışan bir işlevi yok."));
        };
        let generation = runner.generation;
        let Some(run) = runner.run.as_ref() else {
            return Some(refused("busy", "Eklentinin çalışan bir işlevi yok."));
        };
        if !run.read {
            return Some(refused("capability", NO_READ));
        }
        let Some(doc) = self
            .document
            .as_ref()
            .filter(|d| run.session == Some(d.session))
        else {
            return Some(refused(
                "no_document",
                "Çalıştırıldığı çizim artık açık değil.",
            ));
        };
        let mut copy = doc.model.reading_copy();
        let (owner, call) = (ext.to_owned(), call.clone());
        let (method, params) = (method.to_owned(), params.clone());
        self.extensions
            .later
            .push(crate::python_setup::in_background_deep(
                move || {
                    kentos_headless::rpc::call_for_agent(&mut copy, None, None, &method, &params)
                        .map_err(|e| (e.code.to_owned(), e.message))
                },
                Err(("host".to_owned(), "Yanıt hazırlanamadı.".to_owned())),
                move |answer| {
                    msg(Event::Answered(
                        owner.clone(),
                        generation,
                        call.clone(),
                        answer,
                    ))
                },
            ));
        None
    }

    /// The background's answer sent to the process that asked, if it is still the same one.
    pub(crate) fn ext_answered(
        &mut self,
        ext: &str,
        generation: u64,
        call: &Value,
        answer: Result<Value, (String, String)>,
    ) {
        let Some(runner) = self
            .extensions
            .runners
            .get(ext)
            .filter(|r| r.generation == generation)
        else {
            return;
        };
        runner.host.send(&match answer {
            Ok(result) => json!({"type": "reply", "id": call, "ok": true, "result": result}),
            Err((code, message)) => {
                json!({"type": "reply", "id": call, "ok": false, "code": code, "message": message})
            }
        });
    }

    #[cfg(test)]
    pub(crate) fn ext_answer_for_test(
        &mut self,
        ext: &str,
        method: &str,
        params: &Value,
    ) -> Result<Value, HeadlessError> {
        self.ext_answer(ext, method, params)
    }

    fn ext_answer(
        &mut self,
        ext: &str,
        method: &str,
        params: &Value,
    ) -> Result<Value, HeadlessError> {
        let Some(run) = self
            .extensions
            .runners
            .get_mut(ext)
            .and_then(|r| r.run.as_mut())
        else {
            return Err(refused("busy", "Eklentinin çalışan bir işlevi yok."));
        };
        match method {
            "begin_group" => {
                if run.group.is_none() && run.label.is_none() {
                    run.label = params
                        .get("label")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                }
                return Ok(Value::Null);
            }
            "end_group" => return Ok(json!(true)),
            "cancel_group" => {
                run.poisoned = true;
                return Ok(json!(true));
            }
            _ => {}
        }
        if !answered(method) {
            return Err(refused("not_for_extensions", NOT_FOR_EXTENSIONS));
        }
        let write = writes(method, params);
        if write && !run.write {
            let why = match run.by {
                By::You => NO_WRITE,
                By::Assistant | By::Agent => NO_AGENT_WRITE,
            };
            return Err(refused("capability", why));
        }
        if !write && !run.read {
            return Err(refused("capability", NO_READ));
        }
        let Some(doc) = self.document.as_mut() else {
            return Err(refused("no_document", "Masaüstünde açık çizim yok."));
        };
        // Never another drawing than the one open when it began (PY-RUN-16).
        if run.session != Some(doc.session) {
            return Err(refused(
                "no_document",
                "Çalıştırıldığı çizim artık açık değil; başka bir çizime yazılmaz.",
            ));
        }
        if matches!(method, "select" | "selection") {
            return crate::python::selection_answer(
                &doc.model,
                &mut self.selection,
                method,
                params,
            );
        }
        if write && run.group.is_none() {
            // The undo step is named after the command, unless its code names it.
            run.group = Some(
                doc.model
                    .begin_group(run.label.as_deref().unwrap_or(&run.title)),
            );
        }
        let mut answer = kentos_headless::rpc::call_for_agent(
            &mut doc.model,
            None,
            doc.path.as_deref(),
            method,
            params,
        )?;
        doc.tell_code(method, &mut answer);
        Ok(answer)
    }

    /// Ends a run's step on its own drawing, kept or taken back, whether that drawing is on screen or set aside in its
    /// tab (docs/adr/8057 §125); whether it had written.
    fn ext_close(&mut self, run: &mut ExtRun, keep: bool) -> bool {
        let Some(group) = run.group.take() else {
            return false;
        };
        let Some(session) = run.session else {
            return false;
        };
        let on_screen = self.document.as_mut().filter(|d| d.session == session);
        let Some(doc) = (match on_screen {
            Some(doc) => Some(doc),
            None => self.doc_tabs.find_mut(session),
        }) else {
            return false;
        };
        let wrote = doc.model.group_changes() > 0;
        if keep {
            doc.model.end_group(group);
        } else {
            doc.model.cancel_group(group);
        }
        wrote
    }

    fn ext_done(&mut self, ext: &str, m: &Value) {
        // A dialog its code left open goes with the run; the panels it opened are the user's again.
        self.ext_dialog_close_for(ext);
        self.ext_ai_close_for(ext);
        self.ext_panels_released(ext);
        let id = m.get("id").and_then(Value::as_u64);
        let Some(mut run) = self
            .extensions
            .runners
            .get_mut(ext)
            .and_then(|r| r.run.take_if(|run| Some(run.id) == id))
        else {
            return;
        };
        self.dismiss_notice(&run);
        let name = self.extension_name(ext);
        let part = format!("{}:{}", run.kind, run.local);
        let ok = m.get("ok").and_then(Value::as_bool) == Some(true);
        let keep = ok && !run.poisoned;
        let wrote = self.ext_close(&mut run, keep);
        let seconds = kentos_ui::attribute::number::real(run.started.elapsed().as_secs_f64(), 1);
        // Asistan's chat says how it ended; its log keeps the failure's traceback.
        let chat = run.by == By::Assistant;
        self.ext_agent_done(&run, m);
        // A panel's button: its rows and words go to the panel it started from (panels.rs, docs/adr/8057 §24).
        if let Some(origin) = run.origin.clone() {
            if ok {
                self.ext_panel_answer(&origin, Ok(m.get("result").cloned().unwrap_or(Value::Null)));
            } else if m.get("stopped").and_then(Value::as_bool) == Some(true) {
                self.ext_panel_stopped(&origin, wrote);
            } else {
                let said = m.get("message").and_then(Value::as_str).unwrap_or_default();
                self.ext_panel_answer(&origin, Err(format!("“{}” çalışmadı: {said}", run.title)));
            }
        }
        if ok {
            let result = m.get("result").cloned().unwrap_or(Value::Null);
            let rows = result
                .get("rows")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let words = result.get("message").and_then(Value::as_str);
            // The panel it opened is its answer: a notice that it ended would say nothing more.
            let shown = run.showed && words.is_none() && rows.is_empty();
            let said = words.map(str::to_owned).unwrap_or_else(|| {
                if rows.is_empty() {
                    "Bitti.".to_owned()
                } else {
                    format!("{} satır.", rows.len())
                }
            });
            let title = result
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or(&run.title)
                .to_owned();
            // The rows in the messages, as the console's output: the user reads and copies them there.
            if !rows.is_empty() {
                let columns: Vec<&str> = result
                    .get("columns")
                    .and_then(Value::as_array)
                    .map(|c| c.iter().filter_map(Value::as_str).collect())
                    .unwrap_or_default();
                self.output(format!("{name} · {title}"));
                for row in rows.iter().take(500) {
                    self.output(format!("  {}", row_words(&columns, row)));
                }
                if rows.len() > 500 {
                    self.output(format!("  … {} satır daha", rows.len() - 500));
                }
            }
            let mut body = said.clone();
            if run.poisoned && wrote {
                body.push_str(" Bir grubu başarısız oldu: çizime yazdıkları geri alındı.");
            }
            self.extension_worked(ext, &part, "run_done", &format!("{said} ({seconds} sn)"));
            if run.notice.is_some() && !shown || run.poisoned {
                self.toast(Toast::success(format!("{name}: {title}")).body(body));
            }
            self.extensions.result = Some((ext.to_owned(), title, result));
        } else if m.get("stopped").and_then(Value::as_bool) == Some(true) {
            self.extension_worked(
                ext,
                &part,
                "run_stopped",
                "Durdur'la durdu; yazdıkları geri alındı.",
            );
            if run.notice.is_some() {
                self.toast(
                    Toast::info(format!("{name}: “{}” durduruldu", run.title)).body(if wrote {
                        "Çizime yazdıkları geri alındı."
                    } else {
                        "Çizimde bir şey değişmedi."
                    }),
                );
            }
        } else if m.get("unavailable").and_then(Value::as_bool) == Some(true) {
            // An ability this KentOS lacks, not a fault of the extension's code: said calmly, no traceback.
            let said = m.get("message").and_then(Value::as_str).unwrap_or_default();
            if let Some(registry) = self.extensions.registry.as_mut() {
                registry.write_log(
                    Record::warning("run_unavailable", said)
                        .of(ext, None)
                        .part(&part),
                );
            }
            self.toast(
                Toast::warning(format!("{name}: “{}” bu sürümde çalışmaz", run.title)).body(
                    if wrote {
                        format!("{said} Çizime yazdıkları geri alındı.")
                    } else {
                        said.to_owned()
                    },
                ),
            );
        } else if m.get("refused").and_then(Value::as_bool) == Some(true) {
            let said = m.get("message").and_then(Value::as_str).unwrap_or_default();
            self.extension_failed(ext, &part, "handler_refused", said, None);
            if !chat {
                self.failure_notice(ext, &run.title, said.to_owned());
            }
        } else {
            let exception = m.get("exception").and_then(Value::as_str).unwrap_or("hata");
            let said = m.get("message").and_then(Value::as_str).unwrap_or_default();
            let mut detail = m
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            if !run.output.is_empty() {
                detail.push_str("\n--- çıktı ---\n");
                detail.push_str(&run.output);
            }
            let mut message = format!("“{}” {exception} ile durdu: {said}", run.title);
            if wrote {
                message.push_str(" Çizime yazdıkları geri alındı.");
            }
            self.extension_failed(ext, &part, "run_failed", &message, Some(&detail));
            let mut body = format!("{exception}: {said}");
            if wrote {
                body.push_str(" Çizime yazdıkları geri alındı.");
            }
            if !chat {
                self.failure_notice(ext, &run.title, body);
            }
        }
        // A drawing tool goes on placing after a placement that went in; a failure or Durdur ends it.
        if run.kind == "drawingTool" {
            self.ext_capture_next(ext, ok);
        }
    }

    /// A drawing tool pressed: the shape it asks for is drawn on the drawing (capture.rs); why not, said, when its code cannot
    /// run now (Python, its environment, its grant).
    fn ext_capture_start(&mut self, ext: &str, local: &str) -> Task<Message> {
        use kentos_extensions::manifest::Capture as Asked;
        use kentos_interaction::capture::{Capture, Kind};
        let name = self.extension_name(ext);
        if let Err(why) = self.ext_plan(ext, "drawingTool", local) {
            self.toast(Toast::warning(format!("{name}: çalıştırılamadı")).body(why));
            return Task::none();
        }
        let Some(entry) = self
            .extensions
            .registry
            .as_ref()
            .and_then(|r| r.manifest(ext))
            .and_then(|m| {
                m.entrypoints
                    .drawing_tools
                    .iter()
                    .find(|t| t.id == local)
                    .cloned()
            })
        else {
            return Task::none();
        };
        let kind = match entry.capture {
            Asked::Point => Kind::Point,
            Asked::Line => Kind::Line,
            Asked::Polygon => Kind::Polygon,
            Asked::Rectangle => Kind::Rectangle,
            Asked::OrientedRectangle => {
                Kind::OrientedRectangle(entry.template_width_m.zip(entry.template_length_m))
            }
            Asked::Circle => Kind::Circle,
        };
        self.extensions.capturing = Some(Capturing {
            ext: ext.to_owned(),
            local: local.to_owned(),
            title: entry.title.clone(),
            kind,
            snap_layers: entry.snap_layers.clone(),
        });
        // Its points snap to the layers its manifest names only (they were checked and never used until 15 November
        // 2026: MEBİS's grave tool snapped to every layer).
        self.session.run(Box::new(
            Capture::new(entry.title, kind).snapping_to(entry.snap_layers),
        ));
        Task::none()
    }

    /// The drawing tool drawing again for the next placement, or left (a failure, Durdur, another tool since).
    fn ext_capture_next(&mut self, ext: &str, ok: bool) {
        let Some(c) = self.extensions.capturing.clone().filter(|c| c.ext == ext) else {
            return;
        };
        // Another tool started meanwhile (the user moved on): the drawing tool is not taken up again over it.
        if ok && !self.session.is_running() {
            self.session.run(Box::new(
                kentos_interaction::capture::Capture::new(c.title, c.kind)
                    .snapping_to(c.snap_layers),
            ));
        } else {
            self.extensions.capturing = None;
        }
    }

    /// The shape drawn (after the update): the drawing tool's code run with it; Esc ends the drawing tool.
    pub(crate) fn ext_capture_tasks(&mut self) -> Task<Message> {
        let Some(captured) = self.extensions.captured.take() else {
            return Task::none();
        };
        // A panel's shape picker asked for it (panel_points.rs, docs/adr/8057 §62), not a drawing tool.
        if self.extensions.shape_pick.is_some() {
            return self
                .ext_panel_shape_drawn(captured)
                .unwrap_or_else(Task::none);
        }
        let Some(c) = self.extensions.capturing.clone() else {
            return Task::none();
        };
        match captured {
            Some(shape) => {
                // The launch finds the extension's environment in the background first; the shape waits for it in
                // `capture_shape` and goes with the run's call.
                self.extensions.capture_shape = Some(shape_json(&shape));
                self.ext_run(&c.ext, "drawingTool", &c.local)
            }
            None => {
                self.extensions.capturing = None;
                Task::none()
            }
        }
    }

    /// A run the user started failed: said where its start was said, beside the status bar's standing cell, with the
    /// way to its log and traceback.
    pub(crate) fn failure_notice(&mut self, ext: &str, title: &str, body: String) {
        let name = self.extension_name(ext);
        self.toast(
            Toast::error(format!("{name}: “{title}” hata verdi"))
                .body(body)
                .action("Ayrıntı", msg(Event::Show(ext.to_owned()))),
        );
    }

    /// The process ended: during a run, a crash the watchdog counts; its writes taken back.
    fn ext_closed(&mut self, ext: &str) {
        self.ext_ai_close_for(ext);
        self.ext_panels_released(ext);
        let Some(mut runner) = self.extensions.runners.remove(ext) else {
            return;
        };
        let Some(mut run) = runner.run.take() else {
            return;
        };
        self.dismiss_notice(&run);
        let wrote = self.ext_close(&mut run, false);
        let part = format!("{}:{}", run.kind, run.local);
        let mut detail = run.output.clone();
        if detail.is_empty() {
            detail = "Süreç bir şey söylemeden kapandı.".to_owned();
        }
        let message = format!(
            "“{}” çalışırken eklentinin süreci kapandı{}",
            run.title,
            if wrote {
                "; çizime yazdıkları geri alındı."
            } else {
                "."
            }
        );
        self.ext_agent_done(&run, &json!({ "message": message }));
        if let Some(registry) = self.extensions.registry.as_mut()
            && let Some(lease) = registry.lease(ext).cloned()
        {
            let _ = registry.report_crash(&lease, &message);
        }
        self.extension_failed(ext, &part, "runner_crashed", &message, Some(&detail));
        self.failure_notice(ext, &run.title, message);
        self.extensions_changed();
    }

    /// The processes of the extensions stopped since (turned off, removed, the registry gone) closed. A run ends with
    /// its process, what it wrote taken back: code the user turned off does not go on in the drawing.
    pub(super) fn ext_runs_of_stopped_go(&mut self) {
        let x = &self.extensions;
        let live = |ext: &str| x.registry.as_ref().is_some_and(|r| r.lease(ext).is_some());
        let stopped: Vec<String> = x.runners.keys().filter(|e| !live(e)).cloned().collect();
        for ext in stopped {
            self.ext_dialog_close_for(&ext);
            self.ext_ai_close_for(&ext);
            let runner = self.extensions.runners.remove(&ext);
            let Some(mut run) = runner.and_then(|mut r| r.run.take()) else {
                continue;
            };
            self.dismiss_notice(&run);
            let part = format!("{}:{}", run.kind, run.local);
            let said = if self.ext_close(&mut run, false) {
                "Eklenti kapatılınca durdu; çizime yazdıkları geri alındı."
            } else {
                "Eklenti kapatılınca durdu."
            };
            self.extension_worked(&ext, &part, "run_stopped", said);
        }
    }
}

/// Keeps the newest [`KEPT_OUTPUT`] bytes of what a run printed.
fn keep(output: &mut String, text: &str) {
    output.push_str(text);
    if output.len() > KEPT_OUTPUT {
        let mut cut = output.len() - KEPT_OUTPUT;
        while !output.is_char_boundary(cut) {
            cut += 1;
        }
        output.drain(..cut);
    }
}

/// A row of a report in a line, its columns in the order the extension gave them: `yapı: B12 · mesafe_m: 3.2`;
/// a column it did not name comes after them.
pub(crate) fn row_words(columns: &[&str], row: &Value) -> String {
    let Some(fields) = row.as_object() else {
        return row.to_string();
    };
    let word = |k: &str, v: &Value| match v {
        Value::String(s) => format!("{k}: {s}"),
        other => format!("{k}: {other}"),
    };
    let named = columns
        .iter()
        .filter_map(|k| fields.get(*k).map(|v| word(k, v)));
    let others = fields
        .iter()
        .filter(|(k, _)| !columns.contains(&k.as_str()))
        .map(|(k, v)| word(k, v));
    named.chain(others).collect::<Vec<_>>().join(" · ")
}
