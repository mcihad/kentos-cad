//! One press that gets an extension's Python ready (docs/adr/8057 §130). Running an extension's first button used to take
//! four steps in two windows: Python turned on, KentOS's Python installed, the packages previewed, the environment
//! prepared.
//!
//! - **Asked once:** a button whose Python is not ready opens this window: what is installed, from where, how much it
//!   downloads, where it goes and what it leaves alone. Hazırla is the consent for all of it (P03); before it nothing is
//!   looked for and nothing is downloaded.
//! - **The same steps, one after the other:** each is the settings' or the manager's own (python_setup.rs,
//!   environment.rs), started by the same event; which is next is read from where things stand, so what is there already
//!   is not made again.
//! - **Then what was pressed runs**, while the window is still there. Closed meanwhile, the work goes on (İşler lists it
//!   with its Durdur) and a notice says the extension is ready; the button is then the user's to press.
//! - **A failure and Durdur end it:** nothing is tried again by itself; the window says why, and Hazırla tries again.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;

use iced::widget::{column, container, row, space};
use iced::{Element, Fill, Task};
use kentos_extensions::manifest::PythonProject;
use kentos_extensions::python_builds::{Target, locked_wheels};
use kentos_python_env::compat;
use kentos_python_env::python::Progress;
use kentos_ui::icon::{Icon, Tone, icon};
use kentos_ui::label;
use kentos_ui::widget::{Banner, Dialog as Frame, progress};
use serde_json::Value;

use super::environment::{EnvBusy, EnvEvent};
use super::{Event, msg};
use crate::app::{App, Message};
use crate::exchange::words;
use crate::python_setup::{OwnPython, PythonEdit, progress_words, size_words};

/// The window as the shell knows it (dialogs.rs): closed by the shell (Esc, another window over it), its work goes on.
pub static WINDOW: crate::dialogs::Plain =
    crate::dialogs::Plain::shown("extension-setup", "Eklenti hazırlığı", App::ext_setup_view)
        .closing(App::ext_setup_left);

/// A pressed item, run once its extension is ready: its kind, its id, and what a menu was opened on.
#[derive(Clone, Debug, PartialEq)]
pub struct Pressed {
    pub(crate) kind: String,
    pub(crate) local: String,
    pub(crate) on: Option<Value>,
}

/// What the window's controls and the buttons that open it ask.
#[derive(Clone, Debug)]
pub enum SetupEvent {
    /// The window on an extension, for what was pressed; none: only to be prepared.
    Open(String, Option<Pressed>),
    /// Hazırla.
    Start,
    /// Durdur.
    Stop,
    Close,
}

/// An extension being got ready.
pub(crate) struct Setup {
    pub(crate) ext: String,
    pub(crate) pressed: Option<Pressed>,
    /// The packages its lock installs on this computer, and the bytes they download.
    packages: Vec<String>,
    download: u64,
    /// Hazırla was pressed and it has not ended.
    pub(crate) going: bool,
    /// Why it ended before the extension was ready.
    pub(crate) ended: Option<String>,
    /// The manager was under it: closed, it comes back.
    manager: bool,
}

/// What is next for an extension, as things stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// Python is off.
    TurnOn,
    /// uv is not ready, or KentOS's Python could not be looked at: the user's to mend, then looked at again.
    Look,
    /// KentOS's Python is to be installed.
    Python,
    /// The extension's packages are to be installed.
    Packages,
    /// Something is being looked for, installed or removed.
    Wait,
    Ready,
}

/// How a line of the window's list stands.
enum Line {
    Done(String),
    /// To be done: what it costs.
    Next(String),
    Now(Option<Progress>),
}

impl App {
    /// What is next before `ext`'s code runs.
    pub(crate) fn ext_setup_step(&self, ext: &str) -> Step {
        let p = &self.python_setup;
        if !p.settings.enabled {
            return Step::TurnOn;
        }
        if p.looking || p.installing.is_some() || p.removing {
            return Step::Wait;
        }
        if p.ready_uv().is_none() {
            return Step::Look;
        }
        match &p.python {
            Some(OwnPython::Looking) => Step::Wait,
            None | Some(OwnPython::Unknown(_)) => Step::Look,
            Some(OwnPython::Missing) => Step::Python,
            Some(OwnPython::Ready(..)) => {
                let busy = self.extensions.envs.get(ext).and_then(|s| s.busy);
                if busy.is_some() {
                    Step::Wait
                } else if self.env_ready_now(ext) {
                    Step::Ready
                } else {
                    Step::Packages
                }
            }
        }
    }

    pub(crate) fn ext_setup_event(&mut self, event: SetupEvent) -> Task<Message> {
        match event {
            SetupEvent::Open(ext, pressed) => self.ext_setup_open(&ext, pressed),
            SetupEvent::Start => {
                let Some(setup) = self.extensions.setup.as_mut() else {
                    return Task::none();
                };
                setup.going = true;
                setup.ended = None;
                let ext = setup.ext.clone();
                // What could not be used before is looked for again: the user may have put uv there meanwhile.
                if self.ext_setup_step(&ext) == Step::Look {
                    return self.python_apply(PythonEdit::Detect);
                }
                self.ext_setup_go()
            }
            SetupEvent::Stop => {
                if let Some(stop) = &self.python_setup.installing {
                    stop.store(true, Ordering::Relaxed);
                }
                let ext = self.extensions.setup.as_ref().map(|s| s.ext.clone());
                if let Some(stop) = ext
                    .and_then(|ext| self.extensions.envs.get(&ext))
                    .and_then(|s| s.stop.as_ref())
                {
                    stop.store(true, Ordering::Relaxed);
                }
                self.ext_setup_end("Durduruldu; yarım kalan silindi.".to_owned());
                Task::none()
            }
            SetupEvent::Close => {
                let manager = self.extensions.setup.as_ref().is_some_and(|s| s.manager);
                self.ext_setup_left();
                self.dialog = None;
                if manager {
                    self.open_extensions();
                }
                Task::none()
            }
        }
    }

    /// The window on `ext`; ready already, what was pressed runs without it.
    fn ext_setup_open(&mut self, ext: &str, pressed: Option<Pressed>) -> Task<Message> {
        if self.ext_setup_step(ext) == Step::Ready {
            return self.ext_setup_run(ext, pressed);
        }
        let manager = self.shows(&super::EXTENSIONS);
        match self.extensions.setup.as_mut().filter(|s| s.ext == ext) {
            // Going on since it was closed: the window comes back on it.
            Some(setup) => {
                setup.pressed = pressed;
                setup.manager = manager;
            }
            None => {
                let (packages, download) = self.ext_setup_packages(ext);
                self.extensions.setup = Some(Setup {
                    ext: ext.to_owned(),
                    pressed,
                    packages,
                    download,
                    going: false,
                    ended: None,
                    manager,
                });
            }
        }
        self.show(&WINDOW);
        Task::none()
    }

    /// The packages `ext`'s lock installs on this computer, by name, and the bytes they download; with the Python KentOS
    /// would install when it has none yet.
    fn ext_setup_packages(&self, ext: &str) -> (Vec<String>, u64) {
        let read = || {
            let registry = self.extensions.registry.as_ref()?;
            let python = registry.manifest(ext)?.python.as_ref()?;
            let package = registry.package_dir(ext)?;
            let mut files = BTreeMap::new();
            for path in [&python.project_file, &python.lock_file] {
                files.insert(path.clone(), std::fs::read(package.join(path)).ok()?);
            }
            let project = PythonProject {
                project_file: python.project_file.clone(),
                lock_file: python.lock_file.clone(),
                optional_features: BTreeMap::new(),
            };
            let version = self.python_here().or_else(|| {
                let mut parts = compat::compat().python.install.split('.');
                let mut next = || parts.next()?.parse::<u64>().ok();
                Some((next()?, next()?))
            });
            let chosen: Vec<String> = self
                .extensions
                .envs
                .get(ext)
                .map(|s| s.extras.iter().cloned().collect())
                .unwrap_or_default();
            locked_wheels(&project, &files, &Target::here(version)?, &chosen)
        };
        let wheels = read().unwrap_or_default();
        let names: BTreeSet<String> = wheels.iter().map(|w| w.name.clone()).collect();
        (
            names.into_iter().collect(),
            wheels.iter().map(|w| w.download).sum(),
        )
    }

    /// Goes on from where things stand while Hazırla's work is under way: the next step started; ready, what was pressed
    /// run.
    fn ext_setup_go(&mut self) -> Task<Message> {
        let Some(ext) = self
            .extensions
            .setup
            .as_ref()
            .filter(|s| s.going)
            .map(|s| s.ext.clone())
        else {
            return Task::none();
        };
        let step = self.ext_setup_step(&ext);
        let task = match step {
            Step::Wait => return Task::none(),
            Step::Ready => return self.ext_setup_done(),
            Step::Look => {
                let why = match &self.python_setup.python {
                    Some(OwnPython::Unknown(why)) if self.python_setup.ready_uv().is_some() => {
                        format!("KentOS'un Python'u okunamadı: {why}.")
                    }
                    _ => self
                        .python_setup
                        .uv
                        .as_ref()
                        .map(kentos_python_env::uv::UvStatus::words)
                        .unwrap_or_default(),
                };
                self.ext_setup_end(why);
                return Task::none();
            }
            Step::TurnOn => self.python_apply(PythonEdit::Enable(true)),
            Step::Python => self.python_apply(PythonEdit::Install),
            Step::Packages => self.env_apply(EnvEvent::Prepare(ext.clone())),
        };
        // A step that could not even start is not asked for again and again.
        if self.ext_setup_step(&ext) == step {
            self.ext_setup_end(
                "Hazırlık başlatılamadı: KentOS'un kullanıcı klasörüne yazılabildiğini denetleyin."
                    .to_owned(),
            );
        }
        task
    }

    /// After an event of the Python set-up or of an environment: `failed` ends the work, else it goes on.
    pub(crate) fn ext_setup_after(&mut self, failed: Option<String>) -> Task<Message> {
        match failed {
            Some(why) => {
                self.ext_setup_end(why);
                Task::none()
            }
            None => self.ext_setup_go(),
        }
    }

    /// The work ends before the extension is ready: the window says why; closed already, nothing is left of it (the
    /// step's own notice said it).
    fn ext_setup_end(&mut self, why: String) {
        let shown = self.shows(&WINDOW);
        if let Some(setup) = self.extensions.setup.as_mut().filter(|s| s.going) {
            setup.going = false;
            setup.ended = Some(why);
            if !shown {
                self.extensions.setup = None;
            }
        }
    }

    /// The extension is ready: the window goes and what was pressed runs.
    fn ext_setup_done(&mut self) -> Task<Message> {
        let shown = self.shows(&WINDOW);
        let Some(setup) = self.extensions.setup.take() else {
            return Task::none();
        };
        if !shown {
            return Task::none();
        }
        self.dialog = None;
        if setup.manager {
            self.open_extensions();
        }
        self.ext_setup_run(&setup.ext, setup.pressed)
    }

    /// Runs what was pressed, as its button would.
    fn ext_setup_run(&mut self, ext: &str, pressed: Option<Pressed>) -> Task<Message> {
        let Some(Pressed { kind, local, on }) = pressed else {
            return Task::none();
        };
        let Some(on) = on else {
            return self.ext_command(ext, &kind, &local);
        };
        self.extensions.target_params = Some((ext.to_owned(), local.clone(), on));
        self.ext_run(ext, &kind, &local)
    }

    /// The window is no longer on the screen: going, the work goes on without what was pressed; else it is let go.
    fn ext_setup_left(&mut self) {
        match self.extensions.setup.as_mut() {
            Some(setup) if setup.going => {
                setup.pressed = None;
                setup.manager = false;
            }
            _ => self.extensions.setup = None,
        }
    }

    /// Whether the window shows the work under way: its steps' own notices would say it twice.
    pub(crate) fn ext_setup_shown(&self) -> bool {
        self.shows(&WINDOW) && self.extensions.setup.is_some()
    }

    fn ext_setup_view(&self) -> Element<'_, Message> {
        let ask = |e: SetupEvent| Some(msg(Event::Setup(e)));
        let close = msg(Event::Setup(SetupEvent::Close));
        let Some(setup) = &self.extensions.setup else {
            return Frame::new("Eklenti hazırlığı").modal(close);
        };
        let p = &self.python_setup;
        let c = compat::compat();
        let step = self.ext_setup_step(&setup.ext);
        // KentOS's Python: there, under way or to come.
        let python = match &p.python {
            Some(OwnPython::Ready(python, _)) if p.installing.is_none() => {
                Line::Done(format!("Python {} hazır", python.version))
            }
            _ if p.installing.is_some() => Line::Now(p.progress),
            _ if setup.going => Line::Now(None),
            _ => Line::Next(c.python.size.clone()),
        };
        let env = self.extensions.envs.get(&setup.ext);
        let packages = if step == Step::Ready {
            Line::Done("Hazır".to_owned())
        } else if env.is_some_and(|s| s.busy == Some(EnvBusy::Preparing)) {
            Line::Now(env.and_then(|s| s.progress))
        } else {
            Line::Next(match setup.download {
                0 => String::new(),
                bytes => format!("yaklaşık {}", size_words(bytes)),
            })
        };
        let wheels = self
            .extensions
            .registry
            .as_ref()
            .and_then(|r| super::wheel_folder::of_policy(r.policy()));
        let from = match &wheels {
            Some(folder) => format!("kurumun klasöründen ({})", folder.display()),
            None => "Python paket dizininden (PyPI), eklentinin denenmiş sürümleriyle".to_owned(),
        };
        let names = if setup.packages.is_empty() {
            "Eklentinin istedikleri".to_owned()
        } else {
            setup.packages.join(", ")
        };
        let mut frame = Frame::new(self.extension_name(&setup.ext))
            .hint("Bir kerelik hazırlık")
            .key("eklenti-hazirlik")
            .push(label::body(
                "Bu eklentinin komutları Python'la çalışır. Aşağıdakiler bir kez kurulur; sonra internetsiz çalışır.",
            ))
            .push(list_line(
                "Python",
                "KentOS'un kendi klasörüne kurulur (Astral'ın python-build-standalone derlemesi, GitHub). \
                 Bilgisayarınızdaki Python'a ve ayarlarına dokunulmaz."
                    .to_owned(),
                python,
            ))
            .push(list_line("Eklentinin kitaplıkları", format!("{names}: {from}."), packages));
        if let Some(root) = &p.root {
            frame = frame.push(label::caption(format!(
                "Yeri: {}. İnternet gerekir; vekil sunucu ve sertifikalar bilgisayarın ayarlarından alınır. İstediğinizde \
                 Uygulama ayarları › Python ve eklentiler'den kaldırırsınız.",
                root.display()
            )));
        }
        if let Some(why) = &setup.ended {
            frame = frame.push(Banner::warning(why.clone()));
            if step == Step::Look
                && let Some(ways) = self.uv_ways()
            {
                frame = frame.push(ways);
            }
        }
        frame = if setup.going {
            frame
                .aside(words::ghost("Durdur", ask(SetupEvent::Stop)))
                .action(words::secondary(
                    "Arka planda sürdür",
                    ask(SetupEvent::Close),
                ))
        } else {
            frame
                .action(words::secondary("Vazgeç", ask(SetupEvent::Close)))
                .action(words::primary(
                    if setup.ended.is_some() {
                        "Yeniden dene"
                    } else {
                        "Hazırla"
                    },
                    ask(SetupEvent::Start),
                ))
        };
        frame.width(560.0).modal(close)
    }
}

/// A line of what is installed: its mark, its name and what it costs or how far it is, and what it is.
fn list_line<'a>(title: &'a str, detail: String, line: Line) -> Element<'a, Message> {
    let (mark, tone) = match &line {
        Line::Done(_) => (Icon::Success, Tone::Success),
        Line::Next(_) => (Icon::Info, Tone::Muted),
        Line::Now(_) => (Icon::Info, Tone::Accent),
    };
    let mark: Element<'a, Message> = match &line {
        Line::Now(_) => progress::spinner().into(),
        _ => icon(mark).size(14.0).tone(tone).into(),
    };
    let state = match &line {
        Line::Done(words) | Line::Next(words) => words.clone(),
        Line::Now(at) => progress_words(at.unwrap_or(Progress::Starting)),
    };
    let mut text = column![
        row![
            label::strong(title),
            space::horizontal(),
            label::caption(state)
        ]
        .spacing(10)
        .align_y(iced::Center),
        label::caption(detail),
    ]
    .spacing(4)
    .width(Fill);
    if let Line::Now(at) = &line {
        text = text.push(
            progress::bar(at.and_then(|at| at.share()))
                .width(Fill)
                .height(6.0),
        );
    }
    container(
        row![container(mark).padding([2, 0]), text]
            .spacing(10)
            .width(Fill),
    )
    .padding([10, 12])
    .width(Fill)
    .style(kentos_ui::style::container::bordered)
    .into()
}
