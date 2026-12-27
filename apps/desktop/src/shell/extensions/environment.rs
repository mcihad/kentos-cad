//! Bir eklentinin Python ortamı (docs/adr/8057 §5): in the extension's details,
//! for an extension whose Python contributions were chosen at install. What preparing it would install is read from
//! its lock first; its optional features are ticked; it is made on the user's press with a bar and Durdur (the owner's
//! request of 13 November 2026, for whatever is installed), each outcome a notice; ready, it runs offline; it is
//! removed from the same place, and with the extension. Each extension version has its own environment
//! (kentos-python-env's `extension`): two asking for different versions of a package never share one.

use std::collections::{BTreeMap, BTreeSet};
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use iced::Task;
use iced::widget::row;
use kentos_extensions::manifest::OptionalFeature;
use kentos_python_env::extension::{self, Listed, Ready};
use kentos_python_env::python::{InstallError, Interpreter, Progress};
use kentos_python_env::sdk;
use kentos_ui::label;
use kentos_ui::widget::{Banner, Form, Toast, progress};

use super::{Event, msg};
use crate::app::{App, Message};
use crate::exchange::words;
use crate::python_setup::{OwnPython, in_background, progress_words};

/// The program's version: the KentOS library's wheel must be of it.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// An extension's environment, as looking for it found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EnvStatus {
    Looking,
    Missing,
    Ready(Box<Ready>),
    /// It could not be read.
    Unknown(String),
}

/// What it is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EnvBusy {
    Previewing,
    Preparing,
    Removing,
}

/// One extension's environment as the program holds it.
#[derive(Debug, Default)]
pub(crate) struct EnvState {
    pub(crate) status: Option<EnvStatus>,
    /// The optional features ticked (their extras).
    pub(crate) extras: BTreeSet<String>,
    /// What preparing would install, once previewed.
    pub(crate) preview: Option<Vec<Listed>>,
    pub(crate) busy: Option<EnvBusy>,
    pub(crate) progress: Option<Progress>,
    /// While preparing: set, it stops.
    pub(crate) stop: Option<Arc<AtomicBool>>,
    /// What went wrong last.
    pub(crate) note: Option<String>,
    /// Made again after an update by itself: done, it says nothing.
    pub(crate) following: bool,
}

/// What the section's controls ask, each for an extension (its id).
#[derive(Debug, Clone)]
pub enum EnvEvent {
    Found(String, Result<Option<Box<Ready>>, String>),
    /// An optional feature (its extra) ticked or not.
    Extra(String, String, bool),
    Preview(String),
    Previewed(String, Result<Vec<Listed>, String>),
    Dismiss(String),
    Prepare(String),
    Progressed(String, Progress),
    Prepared(String, Result<Box<Ready>, InstallError>),
    Stop(String),
    Remove(String),
    Removed(String, Result<(), String>),
}

fn env_msg(event: EnvEvent) -> Message {
    msg(Event::Env(event))
}

/// What working on an extension's environment needs.
struct Context {
    uv: PathBuf,
    root: PathBuf,
    python: Interpreter,
    package: PathBuf,
    project_file: String,
    lock_file: String,
    version: String,
    /// Installed from a working folder: a development environment, with its project's development group (docs/adr/8057
    /// §97).
    development: bool,
    /// The organisation's wheel folder, when its policy names one: the packages come from there alone, offline
    /// (docs/adr/8057 §123).
    wheels: Option<PathBuf>,
    /// This computer as the lock reads it: its system, machine and KentOS's Python.
    target: Option<kentos_extensions::python_builds::Target>,
}

impl Context {
    /// The locked packages this computer must not build from source (docs/adr/8057 §98): all but those the install
    /// review listed as built here, read from the installed package's project with KentOS's Python here.
    fn not_to_build(&self) -> Vec<String> {
        let mut files = BTreeMap::new();
        for path in [&self.project_file, &self.lock_file] {
            if let Ok(bytes) = std::fs::read(self.package.join(path)) {
                files.insert(path.clone(), bytes);
            }
        }
        let project = kentos_extensions::manifest::PythonProject {
            project_file: self.project_file.clone(),
            lock_file: self.lock_file.clone(),
            optional_features: BTreeMap::new(),
        };
        let mut parts = self
            .python
            .version
            .split('.')
            .map(|p| p.parse::<u64>().ok());
        let python = parts.next().flatten().zip(parts.next().flatten());
        kentos_extensions::python_builds::Target::here(python)
            .map(|here| kentos_extensions::python_builds::wheeled_on(&project, &files, here))
            .unwrap_or_default()
    }
}

/// What preparing it would install, in a line: what the lock gives on this computer.
pub(crate) fn listed_words(listed: &[Listed]) -> String {
    if listed.is_empty() {
        return "Kurulacak paket yok: eklentinin kilidi bu bilgisayar için bir şey istemiyor."
            .to_owned();
    }
    format!(
        "Kurulacak paketler ({}): {}.",
        listed.len(),
        listed
            .iter()
            .map(|l| format!("{} {}", l.name, l.version))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

impl App {
    /// Whether an extension asks for an environment: Python contributions in its manifest, chosen at install.
    fn wants_env(&self, id: &str) -> bool {
        let Some(registry) = self.extensions.registry.as_ref() else {
            return false;
        };
        registry.manifest(id).is_some_and(|m| m.python.is_some())
            && registry.grant(id).is_some_and(|g| g.python)
    }

    /// uv, the Python folder, KentOS's Python and the extension's package, while all are there; else why not.
    fn env_context(&self, id: &str) -> Result<Context, &'static str> {
        let p = &self.python_setup;
        let python = match &p.python {
            Some(OwnPython::Ready(python, _)) => python.clone(),
            _ => {
                return Err(
                    "Önce Uygulama ayarları › Python ve eklentiler'den KentOS'un Python'unu kurun.",
                );
            }
        };
        let (Some(uv), Some(root)) = (p.ready_uv(), p.root.clone()) else {
            return Err(
                "uv hazır değil: Uygulama ayarları › Python ve eklentiler nedenini söylüyor.",
            );
        };
        let registry = self
            .extensions
            .registry
            .as_ref()
            .ok_or("Eklenti kayıt defteri açık değil.")?;
        let manifest = registry.manifest(id).ok_or("Eklenti kurulu değil.")?;
        let project = manifest
            .python
            .as_ref()
            .ok_or("Eklentinin Python işlevi yok.")?;
        let package = registry.package_dir(id).ok_or("Eklentinin paketi yok.")?;
        Ok(Context {
            uv,
            root,
            python,
            package,
            project_file: project.project_file.clone(),
            lock_file: project.lock_file.clone(),
            version: manifest.version.to_string(),
            development: registry.developed(id),
            wheels: super::wheel_folder::of_policy(registry.policy()),
            target: kentos_extensions::python_builds::Target::here(self.python_here()),
        })
    }

    /// An extension's environment is ready now: files only, for the ribbon's words.
    pub(crate) fn env_ready_now(&self, id: &str) -> bool {
        let Ok(c) = self.env_context(id) else {
            return false;
        };
        extension::lock_digest(&c.package, &c.lock_file)
            .ok()
            .and_then(|lock| {
                extension::find(
                    &c.root,
                    id,
                    &c.version,
                    &lock,
                    &c.python.version,
                    c.development,
                )
            })
            .is_some()
    }

    /// Why an extension's Python button does not run now, for that extension: Python off, uv or KentOS's Python not
    /// ready, its own environment not prepared; none when it runs (its environment is ready: runner.rs).
    pub(crate) fn python_reason(&self, id: &str) -> Option<String> {
        // Python itself first: off, looking, being installed or removed.
        let p = &self.python_setup;
        if !matches!(p.python, Some(OwnPython::Ready(..))) || p.installing.is_some() || p.removing {
            return Some(p.why_not().to_owned());
        }
        (!self.env_ready_now(id)).then(|| {
            let name = self.extension_name(id);
            // The last try's words (a wheel this computer has none of, the internet out of reach): its button
            // says why, not only that it is not ready (docs/adr/8057 §122).
            match self.extensions.envs.get(id).and_then(|s| s.note.as_deref()) {
                Some(why) => format!(
                    "Bu eklentinin Python ortamı hazırlanamadı: {why} Eklentiler › {name} › Python ortamı."
                ),
                None => format!(
                    "Bu eklentinin Python ortamı hazırlanmadı: Eklentiler › {name} › Python ortamı."
                ),
            }
        })
    }

    /// Looks for an extension's environment in the background.
    pub(crate) fn env_look(&mut self, id: &str) -> Task<Message> {
        if !self.wants_env(id) {
            return Task::none();
        }
        let Ok(c) = self.env_context(id) else {
            self.extensions.envs.remove(id);
            return Task::none();
        };
        let state = self.extensions.envs.entry(id.to_owned()).or_default();
        if state.busy.is_some() {
            return Task::none();
        }
        state.status = Some(EnvStatus::Looking);
        let id = id.to_owned();
        let asked = id.clone();
        in_background(
            move || {
                let lock = extension::lock_digest(&c.package, &c.lock_file)?;
                Ok(extension::find(
                    &c.root,
                    &asked,
                    &c.version,
                    &lock,
                    &c.python.version,
                    c.development,
                )
                .map(Box::new))
            },
            Err("arama yarıda kaldı".to_owned()),
            move |found| env_msg(EnvEvent::Found(id.clone(), found)),
        )
    }

    /// The environments an update left behind, made again in the background: a version whose lock is the one before's
    /// installs nothing the user did not agree to (docs/adr/8057 §130). A lock that changed waits for the user.
    pub(crate) fn env_follow(&mut self) -> Task<Message> {
        let ids: Vec<String> = self
            .extensions
            .registry
            .as_ref()
            .map(|r| r.extensions().into_iter().map(|e| e.id).collect())
            .unwrap_or_default();
        let mut tasks = Vec::new();
        for id in ids {
            if !self.wants_env(&id) || self.env_ready_now(&id) {
                continue;
            }
            let before = self
                .env_context(&id)
                .ok()
                .filter(|c| !c.development)
                .and_then(|c| {
                    let lock = extension::lock_digest(&c.package, &c.lock_file).ok()?;
                    extension::features_before(&c.root, &id, &lock, &c.python.version)
                });
            if let Some(extras) = before {
                let state = self.extensions.envs.entry(id.clone()).or_default();
                state.extras = extras.into_iter().collect();
                state.following = true;
                tasks.push(self.env_prepare(&id));
            }
        }
        Task::batch(tasks)
    }

    /// Prepares an extension's environment on a thread of its own, saying how far it is as it goes.
    fn env_prepare(&mut self, id: &str) -> Task<Message> {
        let Ok(c) = self.env_context(id) else {
            return Task::none();
        };
        let state = self.extensions.envs.entry(id.to_owned()).or_default();
        if state.busy.is_some() {
            return Task::none();
        }
        let extras: Vec<String> = state.extras.iter().cloned().collect();
        let stop = Arc::new(AtomicBool::new(false));
        state.stop = Some(stop.clone());
        state.busy = Some(EnvBusy::Preparing);
        state.progress = Some(Progress::Starting);
        state.note = None;
        let (out, replies) = iced::futures::channel::mpsc::unbounded();
        let ext = id.to_owned();
        let spawned = std::thread::Builder::new()
            .name("kentos-eklenti-ortami".into())
            .spawn(move || {
                let told = out.clone();
                let told_id = ext.clone();
                let ended = std::panic::catch_unwind(AssertUnwindSafe(|| {
                    let key = extension::key_for(
                        &c.package,
                        &c.lock_file,
                        &ext,
                        &c.version,
                        &c.python,
                        &extras,
                    )
                    .map_err(|why| InstallError::NotReady(format!("{why}.")))?
                    .for_development(c.development);
                    let wheel = sdk::find(&sdk::dirs(), VERSION).map_err(InstallError::NotReady)?;
                    let mut said = |at| {
                        let _ = told.unbounded_send(EnvEvent::Progressed(told_id.clone(), at));
                    };
                    let made = match &c.wheels {
                        // The organisation's wheel folder: checked first, each package said; then wheels only,
                        // offline, each against its hash (docs/adr/8057 §123).
                        Some(folder) => {
                            super::wheel_folder::check(
                                folder,
                                &c.package,
                                (&c.project_file, &c.lock_file),
                                c.target,
                                &extras,
                            )
                            .map_err(|words| InstallError::Failed {
                                cause: kentos_python_env::python::Cause::Other,
                                said: words,
                            })?;
                            let from = extension::Wheels {
                                folder: Some(folder.clone()),
                                index: None,
                                computer: true,
                            };
                            extension::prepare_wheels(
                                &c.uv,
                                &c.root,
                                &c.python,
                                &wheel,
                                &c.package,
                                (&c.project_file, &c.lock_file),
                                &key,
                                &from,
                                &stop,
                                &mut said,
                            )?
                        }
                        None => extension::prepare(
                            &c.uv,
                            &c.root,
                            &c.python,
                            &wheel,
                            &c.package,
                            (&c.project_file, &c.lock_file),
                            &key,
                            &c.not_to_build(),
                            &stop,
                            &mut said,
                        )?,
                    };
                    // Another set of features made before: this one takes its place.
                    extension::clean_for(&c.root, &ext, Some(&key));
                    Ok(Box::new(made))
                }))
                .unwrap_or_else(|_| {
                    Err(InstallError::NotRun(
                        "hazırlama beklenmedik biçimde durdu".to_owned(),
                    ))
                });
                let _ = out.unbounded_send(EnvEvent::Prepared(ext, ended));
            });
        match spawned {
            Ok(_) => Task::run(replies, env_msg),
            Err(e) => Task::done(env_msg(EnvEvent::Prepared(
                id.to_owned(),
                Err(InstallError::NotRun(e.to_string())),
            ))),
        }
    }

    /// What the environments' controls and work say; an extension being got ready goes on from it (setup.rs).
    pub(crate) fn env_event(&mut self, event: EnvEvent) -> Task<Message> {
        let failed = match &event {
            EnvEvent::Prepared(id, Err(error))
                if self.extensions.setup.as_ref().is_some_and(|s| s.ext == *id) =>
            {
                Some(extension::prepare_words(error))
            }
            _ => None,
        };
        let task = self.env_apply(event);
        Task::batch([task, self.ext_setup_after(failed)])
    }

    pub(super) fn env_apply(&mut self, event: EnvEvent) -> Task<Message> {
        match event {
            EnvEvent::Found(id, found) => {
                let state = self.extensions.envs.entry(id).or_default();
                state.status = Some(match found {
                    Ok(Some(ready)) => {
                        // The features it was made with are the user's choice.
                        state.extras = ready.key.extras.iter().cloned().collect();
                        EnvStatus::Ready(ready)
                    }
                    Ok(None) => EnvStatus::Missing,
                    Err(why) => EnvStatus::Unknown(why),
                });
            }
            EnvEvent::Extra(id, extra, on) => {
                let state = self.extensions.envs.entry(id).or_default();
                if on {
                    state.extras.insert(extra);
                } else {
                    state.extras.remove(&extra);
                }
                // What it would install changes with them.
                state.preview = None;
            }
            EnvEvent::Preview(id) => {
                let Ok(c) = self.env_context(&id) else {
                    return Task::none();
                };
                let state = self.extensions.envs.entry(id.clone()).or_default();
                if state.busy.is_some() {
                    return Task::none();
                }
                state.busy = Some(EnvBusy::Previewing);
                state.note = None;
                let extras: Vec<String> = state.extras.iter().cloned().collect();
                let asked = id.clone();
                return in_background(
                    move || {
                        // From the organisation's wheel folder: what the lock installs here, each wheel looked for and
                        // checked; uv is not asked and no index reached (docs/adr/8057 §123).
                        if let Some(folder) = &c.wheels {
                            return super::wheel_folder::check(
                                folder,
                                &c.package,
                                (&c.project_file, &c.lock_file),
                                c.target,
                                &extras,
                            );
                        }
                        let key = extension::key_for(
                            &c.package,
                            &c.lock_file,
                            &asked,
                            &c.version,
                            &c.python,
                            &extras,
                        )?
                        .for_development(c.development);
                        extension::preview(
                            &c.uv,
                            &c.root,
                            &c.python,
                            &c.package,
                            (&c.project_file, &c.lock_file),
                            &key,
                            &c.not_to_build(),
                        )
                    },
                    Err("önizleme yarıda kaldı".to_owned()),
                    move |seen| env_msg(EnvEvent::Previewed(id.clone(), seen)),
                );
            }
            EnvEvent::Previewed(id, seen) => {
                let state = self.extensions.envs.entry(id).or_default();
                state.busy = None;
                match seen {
                    Ok(listed) => state.preview = Some(listed),
                    Err(why) => state.note = Some(why),
                }
            }
            EnvEvent::Dismiss(id) => {
                if let Some(state) = self.extensions.envs.get_mut(&id) {
                    state.preview = None;
                }
            }
            EnvEvent::Prepare(id) => return self.env_prepare(&id),
            EnvEvent::Progressed(id, at) => {
                if let Some(state) = self.extensions.envs.get_mut(&id)
                    && state.busy == Some(EnvBusy::Preparing)
                {
                    state.progress = Some(at);
                }
            }
            EnvEvent::Prepared(id, ended) => {
                let name = self.extension_name(&id);
                // The one-press window says how it went itself.
                let shown = self.ext_setup_shown();
                let state = self.extensions.envs.entry(id.clone()).or_default();
                state.busy = None;
                state.stop = None;
                state.progress = None;
                state.preview = None;
                let quiet = std::mem::take(&mut state.following) || shown;
                match ended {
                    Ok(ready) => {
                        let count = ready.packages.len();
                        state.status = Some(EnvStatus::Ready(ready));
                        if !quiet {
                            self.toast(
                                Toast::success(format!("{name}: Python ortamı hazır"))
                                    .body(format!("{count} paket; internetsiz çalışır.")),
                            );
                        }
                    }
                    Err(error) if shown => state.note = Some(extension::prepare_words(&error)),
                    Err(InstallError::Cancelled) => {
                        self.toast(
                            Toast::info(format!("{name}: ortam hazırlama durduruldu"))
                                .body("Yarım kalan ortam silindi."),
                        );
                    }
                    Err(error) => {
                        let words = extension::prepare_words(&error);
                        state.note = Some(words.clone());
                        self.toast(
                            Toast::error(format!("{name}: Python ortamı hazırlanamadı"))
                                .body(words),
                        );
                    }
                }
                self.extensions_changed();
                return self.env_look(&id);
            }
            EnvEvent::Stop(id) => {
                if let Some(stop) = self.extensions.envs.get(&id).and_then(|s| s.stop.as_ref()) {
                    stop.store(true, Ordering::Relaxed);
                }
            }
            EnvEvent::Remove(id) => {
                let Some(root) = self.python_setup.root.clone() else {
                    return Task::none();
                };
                let state = self.extensions.envs.entry(id.clone()).or_default();
                if state.busy.is_some() {
                    return Task::none();
                }
                state.busy = Some(EnvBusy::Removing);
                let asked = id.clone();
                return in_background(
                    move || {
                        extension::clean_for(&root, &asked, None);
                        Ok(())
                    },
                    Err("kaldırma yarıda kaldı".to_owned()),
                    move |ended| env_msg(EnvEvent::Removed(id.clone(), ended)),
                );
            }
            EnvEvent::Removed(id, ended) => {
                let name = self.extension_name(&id);
                if let Some(state) = self.extensions.envs.get_mut(&id) {
                    state.busy = None;
                }
                match ended {
                    Ok(()) => self.toast(
                        Toast::success(format!("{name}: Python ortamı kaldırıldı"))
                            .body("Gerektiğinde yeniden hazırlanır."),
                    ),
                    Err(why) => {
                        self.toast(Toast::error(format!("{name}: ortam kaldırılamadı")).body(why))
                    }
                }
                self.extensions_changed();
                return self.env_look(&id);
            }
        }
        Task::none()
    }

    /// The details' Python ortamı section, for an extension with Python contributions.
    pub(crate) fn env_section<'a>(
        &'a self,
        mut form: Form<'a, Message>,
        id: &str,
    ) -> Form<'a, Message> {
        let Some(registry) = self.extensions.registry.as_ref() else {
            return form;
        };
        let Some(project) = registry.manifest(id).and_then(|m| m.python.as_ref()) else {
            return form;
        };
        form = form.section("Python ortamı");
        // Its Python packages' list for the organisation's IT (docs/adr/8057 §91), whether or not it is prepared: the
        // lock says what would be installed. In this section, not among the actions: their row stays one line.
        form = form.wide(
            row![
                words::secondary(
                    "SBOM'u kaydet…",
                    Some(super::msg(super::Event::SaveBom(id.to_owned())))
                ),
                label::caption("Python bağımlılıklarının listesi: sürümler, kaynaklar ve dosya özetleri (CycloneDX)."),
            ]
            .spacing(10)
            .align_y(iced::Center),
        );
        if !registry.grant(id).is_some_and(|g| g.python) {
            return form.wide(label::caption(
                "Python işlevleri kurulumda seçilmedi; bu eklenti için ortam hazırlanmaz.",
            ));
        }
        // Where the packages come from, when the organisation says (docs/adr/8057 §123).
        if let Some(folder) = super::wheel_folder::of_policy(registry.policy()) {
            form = form.wide(label::caption(format!(
                "Kurum ilkesi: paketler internetten değil kurumun tekerlek klasöründen ({}) kurulur; her dosya kilidin \
                 özetiyle denetlenir, kaynak paketi derlenmez.",
                folder.display()
            )));
        }
        // Being developed (docs/adr/8057 §97): its own kind of environment, said once.
        if registry.developed(id) {
            form = form.wide(label::caption(
                "Geliştirme ortamı: eklenti çalışma klasöründen kurulu; projenin geliştirme bağımlılıkları da kurulur \
                 ([dependency-groups] dev). Yayımlanan sürümün ortamı onları almaz.",
            ));
        }
        if self.env_context(id).is_err() {
            return form.wide(
                Banner::warning(
                    "Eklentinin komutları için bir kerelik hazırlık gerekiyor: KentOS'un Python'u ve eklentinin \
                     kitaplıkları kurulur.",
                )
                .action(
                    "Hazırla…",
                    super::msg(super::Event::Setup(super::setup::SetupEvent::Open(
                        id.to_owned(),
                        None,
                    ))),
                ),
            );
        }
        let state = self.extensions.envs.get(id);
        let busy = state.and_then(|s| s.busy);
        let idle = busy.is_none();
        let ask = |e: EnvEvent| Some(env_msg(e));
        let features: &BTreeMap<String, OptionalFeature> = &project.optional_features;
        let ticked = |extra: &str| state.is_some_and(|s| s.extras.contains(extra));
        let status = state.and_then(|s| s.status.as_ref());
        if busy == Some(EnvBusy::Preparing) {
            let at = state.and_then(|s| s.progress).unwrap_or(Progress::Starting);
            return form
                .wide(Banner::info(
                    "Ortam hazırlanıyor: eklentinin kilidindeki paketler kuruluyor.",
                ))
                .wide(label::caption(progress_words(at)))
                .wide(progress::bar(at.share()).height(6.0))
                .wide(words::secondary(
                    "Durdur",
                    ask(EnvEvent::Stop(id.to_owned())),
                ));
        }
        match status {
            None | Some(EnvStatus::Looking) => {
                form = form.wide(label::caption("Ortam aranıyor…"));
            }
            Some(EnvStatus::Unknown(why)) => {
                form = form.wide(Banner::error(format!("Ortam okunamadı: {why}")));
            }
            Some(EnvStatus::Ready(ready)) => {
                form = form.wide(Banner::info(format!(
                    "Ortam hazır · Python {} · {} paket · internetsiz çalışır.",
                    ready.key.python,
                    ready.packages.len()
                )));
                if !ready.packages.is_empty() {
                    form = form.wide(label::caption(
                        ready
                            .packages
                            .iter()
                            .map(|p| format!("{} {}", p.name, p.version))
                            .collect::<Vec<_>>()
                            .join(", "),
                    ));
                }
                form = form.field(
                    "Klasör",
                    label::caption(
                        ready
                            .python
                            .parent()
                            .and_then(|bin| bin.parent())
                            .map(|venv| venv.display().to_string())
                            .unwrap_or_default(),
                    ),
                );
            }
            Some(EnvStatus::Missing) => {
                form = form.wide(Banner::warning(
                    "Ortam hazır değil: eklentinin Python işlevleri hazırlanınca çalışır. Hazırlamadan önce neyin \
                     kurulacağını görürsünüz.",
                ));
            }
        }
        // Its optional features: part of what the environment holds.
        for feature in features.values() {
            let extra = feature.extra.clone();
            let on = ticked(&extra);
            form = form.wide(words::check(
                on,
                format!("{} (isteğe bağlı)", feature.label),
                idle.then(|| env_msg(EnvEvent::Extra(id.to_owned(), extra.clone(), !on))),
            ));
        }
        let made_with = match status {
            Some(EnvStatus::Ready(ready)) => Some(ready.key.extras.clone()),
            _ => None,
        };
        let chosen: Vec<String> = state
            .map(|s| s.extras.iter().cloned().collect())
            .unwrap_or_default();
        let current = made_with.as_ref() == Some(&chosen);
        if let Some(listed) = state.and_then(|s| s.preview.as_ref()) {
            form = form.wide(Banner::info(listed_words(listed))).wide(
                row![
                    words::primary(
                        "Hazırla",
                        idle.then(|| env_msg(EnvEvent::Prepare(id.to_owned())))
                    ),
                    words::secondary("Vazgeç", ask(EnvEvent::Dismiss(id.to_owned()))),
                ]
                .spacing(8),
            );
        } else if !current {
            let caption = if made_with.is_some() {
                "Seçilen özelliklerle yeniden hazırla"
            } else {
                "Ortamı hazırla"
            };
            form = form.wide(
                row![
                    words::primary(
                        if busy == Some(EnvBusy::Previewing) {
                            "Önizleniyor…"
                        } else {
                            caption
                        },
                        idle.then(|| env_msg(EnvEvent::Preview(id.to_owned()))),
                    ),
                    label::caption(
                        "Önce kurulacak paketler gösterilir; onaylamadan bir şey indirilmez."
                    ),
                ]
                .spacing(10)
                .align_y(iced::Center),
            );
        }
        if made_with.is_some() {
            form = form.wide(words::secondary(
                if busy == Some(EnvBusy::Removing) {
                    "Kaldırılıyor…"
                } else {
                    "Ortamı kaldır"
                },
                idle.then(|| env_msg(EnvEvent::Remove(id.to_owned()))),
            ));
        }
        if let Some(note) = state.and_then(|s| s.note.as_ref()) {
            form = form.wide(Banner::error(note.clone()));
        }
        form
    }
}
