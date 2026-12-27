//! One press that gets an extension's Python ready (docs/adr/8057 §130): asked once, its steps after each other, what was
//! pressed run at the end; closed, stopped and failed.

use super::setup::{Pressed, SetupEvent, Step, WINDOW};
use super::*;
use crate::dialogs::DialogWindow;
use crate::python_setup::{OwnPython, PythonEdit};
use kentos_python_env::extension::{self, Ready};
use kentos_python_env::python::{Cause, InstallError, Interpreter};
use kentos_python_env::uv::UvStatus;

const IMAR: &str = "tr.ornek.imar-denetim";

struct Trial {
    app: App,
    root: PathBuf,
    python: PathBuf,
}

impl Trial {
    fn new(name: &str) -> Trial {
        let root = temp(&format!("hazirla-{name}"));
        let python = temp(&format!("hazirla-python-{name}"));
        let mut app = crate::files_testing::app_with_drawing();
        app.extensions = Extensions::open(&root, false).0;
        app.extensions_changed();
        app.python_setup.root = Some(python.clone());
        install(&mut app, "imar.kek", package("ornek-imar", |_| {}));
        app.dialog = None;
        Trial { app, root, python }
    }

    fn button(&self) -> Action {
        self.app
            .extension_tabs()
            .find(|t| t.extension == IMAR)
            .expect("its tab")
            .panels[0]
            .items[0]
            .action
            .clone()
    }

    /// The ribbon's button pressed.
    fn press(&mut self) {
        let tab = self.app.extension_tabs().next().unwrap();
        let item = tab.panels[0].items[0].clone();
        let Some(Message::Extensions(event)) = self.app.item_on(&item) else {
            panic!("{:?} is not pressable", item.action);
        };
        let _ = self.app.extensions_event(event);
    }

    fn setup(&mut self, event: SetupEvent) {
        let _ = self.app.extensions_event(Event::Setup(event));
        let _ = WINDOW.view(&self.app);
    }

    fn uv_found(&mut self) {
        let _ = self.app.python_edit(PythonEdit::Detected(UvStatus::Found {
            path: "/k/tools/uv".into(),
            version: "0.11.26".into(),
            bundled: true,
        }));
    }

    fn interpreter(&self) -> Interpreter {
        Interpreter {
            version: "3.12.13".into(),
            path: self.python.join("yorumlayici/cpython-3.12/bin/python3.12"),
        }
    }

    /// Its environment's record on disk, and what preparing it answers.
    fn made(&self, version: &str) -> Ready {
        let package = self
            .app
            .extensions
            .registry
            .as_ref()
            .and_then(|r| r.package_dir(IMAR))
            .unwrap();
        let key = extension::key_for(&package, "uv.lock", IMAR, version, &self.interpreter(), &[])
            .unwrap();
        let dir = extension::place(&self.python, &key);
        std::fs::create_dir_all(&dir).unwrap();
        let ready = Ready {
            format: "kentos.extension-env".into(),
            key,
            python: std::env::current_exe().unwrap(),
            packages: Vec::new(),
            sdk: String::new(),
            made_at: 1,
        };
        std::fs::write(
            dir.join(extension::RECORD),
            serde_json::to_string(&ready).unwrap(),
        )
        .unwrap();
        ready
    }

    fn step(&self) -> Step {
        self.app.ext_setup_step(IMAR)
    }

    fn going(&self) -> bool {
        self.app.extensions.setup.as_ref().is_some_and(|s| s.going)
    }

    fn ended(&self) -> Option<String> {
        self.app
            .extensions
            .setup
            .as_ref()
            .and_then(|s| s.ended.clone())
    }

    fn toasts(&self) -> Vec<String> {
        self.app
            .toasts
            .iter()
            .map(|(_, toast, _)| toast.title().to_owned())
            .collect()
    }
}

impl Drop for Trial {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
        let _ = std::fs::remove_dir_all(&self.python);
    }
}

#[test]
fn one_press_turns_python_on_installs_it_and_the_packages_then_runs_what_was_pressed() {
    let mut t = Trial::new("bastan-sona");
    assert!(matches!(t.button(), Action::Prepare(..)));
    // Pressed: only a window; nothing is looked for or turned on before the user says so.
    t.press();
    assert!(t.app.shows(&WINDOW));
    assert!(!t.app.python_setup.settings.enabled && !t.app.python_setup.looking);
    let setup = t.app.extensions.setup.as_ref().unwrap();
    assert_eq!(
        setup.pressed,
        Some(Pressed {
            kind: "command".into(),
            local: "check-setbacks".into(),
            on: None
        })
    );
    let _ = WINDOW.view(&t.app);

    // Hazırla: Python on, uv looked for; the rest follows from each answer.
    t.setup(SetupEvent::Start);
    assert!(t.app.python_setup.settings.enabled && t.app.python_setup.looking);
    assert_eq!(t.step(), Step::Wait);
    t.uv_found();
    assert_eq!(t.app.python_setup.python, Some(OwnPython::Looking));
    let _ = t.app.python_edit(PythonEdit::Found(Ok((None, 0))));
    assert!(
        t.app.python_setup.installing.is_some(),
        "installing by itself"
    );
    let _ = WINDOW.view(&t.app);
    let toasts = t.toasts().len();
    let _ = t.app.python_edit(PythonEdit::Installed(Ok(())));
    assert_eq!(
        t.toasts().len(),
        toasts,
        "the window says it, not a notice too"
    );
    let python = t.interpreter();
    let _ = t
        .app
        .python_edit(PythonEdit::Found(Ok((Some(python), 97_885_768))));
    assert_eq!(
        t.app.extensions.envs[IMAR].busy,
        Some(super::environment::EnvBusy::Preparing),
        "its packages"
    );
    assert!(t.going() && t.app.shows(&WINDOW));
    // Ready: the window goes and the command starts.
    let ready = t.made("1.1.0");
    let _ = t
        .app
        .extensions_event(Event::Env(super::environment::EnvEvent::Prepared(
            IMAR.into(),
            Ok(Box::new(ready)),
        )));
    assert!(!t.app.shows(&WINDOW) && t.app.extensions.setup.is_none());
    assert!(matches!(t.button(), Action::Python(..)));
    assert_eq!(t.toasts().len(), toasts);
    // Pressed again it runs at once, without the window.
    t.press();
    assert!(!t.app.shows(&WINDOW));
}

#[test]
fn what_is_there_already_is_not_made_again() {
    let mut t = Trial::new("yarisi-hazir");
    let _ = t.app.python_edit(PythonEdit::Enable(true));
    t.uv_found();
    let python = t.interpreter();
    let _ = t.app.python_edit(PythonEdit::Found(Ok((Some(python), 1))));
    assert_eq!(t.step(), Step::Packages);
    t.press();
    t.setup(SetupEvent::Start);
    assert!(t.app.python_setup.installing.is_none());
    assert_eq!(
        t.app.extensions.envs[IMAR].busy,
        Some(super::environment::EnvBusy::Preparing)
    );
    // Closed meanwhile: the work goes on, what was pressed does not run out of the blue; the notice says it is ready.
    t.setup(SetupEvent::Close);
    assert!(!t.app.shows(&WINDOW) && t.going());
    assert_eq!(t.app.extensions.setup.as_ref().unwrap().pressed, None);
    let ready = t.made("1.1.0");
    let _ = t
        .app
        .extensions_event(Event::Env(super::environment::EnvEvent::Prepared(
            IMAR.into(),
            Ok(Box::new(ready)),
        )));
    assert!(t.app.extensions.setup.is_none());
    assert!(
        t.toasts().iter().any(|n| n.contains("Python ortamı hazır")),
        "{:?}",
        t.toasts()
    );
}

#[test]
fn a_failure_and_durdur_end_it_until_the_user_tries_again() {
    let mut t = Trial::new("durdur");
    t.press();
    t.setup(SetupEvent::Start);
    // uv is not on this computer: said, with its own ways in; looked for again when asked.
    let _ = t.app.python_edit(PythonEdit::Detected(UvStatus::NotFound {
        looked: Vec::new(),
        own: false,
    }));
    assert!(!t.going() && t.ended().is_some());
    let _ = t.app.uv_ways().expect("the commands to run");
    let _ = WINDOW.view(&t.app);
    t.setup(SetupEvent::Start);
    assert!(t.app.python_setup.looking);
    t.uv_found();
    let _ = t.app.python_edit(PythonEdit::Found(Ok((None, 0))));
    // The download fails: not tried again by itself.
    let _ = t
        .app
        .python_edit(PythonEdit::Installed(Err(InstallError::Failed {
            cause: Cause::Network,
            said: "dns error".into(),
        })));
    assert!(t.ended().unwrap().contains("internete ulaşılamadı"));
    let _ = t.app.python_edit(PythonEdit::Found(Ok((None, 0))));
    assert!(
        t.app.python_setup.installing.is_none(),
        "waits for the user"
    );
    // Tried again, then stopped.
    t.setup(SetupEvent::Start);
    let stop = t.app.python_setup.installing.clone().expect("installing");
    t.setup(SetupEvent::Stop);
    assert!(stop.load(std::sync::atomic::Ordering::Relaxed));
    assert!(!t.going());
    let _ = t
        .app
        .python_edit(PythonEdit::Installed(Err(InstallError::Cancelled)));
    let _ = t.app.python_edit(PythonEdit::Found(Ok((None, 0))));
    assert!(t.app.python_setup.installing.is_none());
    // Vazgeç: nothing is left of it.
    t.setup(SetupEvent::Close);
    assert!(t.app.extensions.setup.is_none() && !t.app.shows(&WINDOW));
}

#[test]
fn an_update_with_the_same_lock_gets_its_environment_again_by_itself() {
    let mut t = Trial::new("guncelleme");
    let _ = t.app.python_edit(PythonEdit::Enable(true));
    t.uv_found();
    // The version before had one.
    t.made("1.0.0");
    let python = t.interpreter();
    let _ = t.app.python_edit(PythonEdit::Found(Ok((Some(python), 1))));
    let state = &t.app.extensions.envs[IMAR];
    assert_eq!(state.busy, Some(super::environment::EnvBusy::Preparing));
    let toasts = t.toasts().len();
    let ready = t.made("1.1.0");
    let _ = t
        .app
        .extensions_event(Event::Env(super::environment::EnvEvent::Prepared(
            IMAR.into(),
            Ok(Box::new(ready)),
        )));
    assert!(matches!(t.button(), Action::Python(..)));
    assert_eq!(t.toasts().len(), toasts, "nothing to say");
}
