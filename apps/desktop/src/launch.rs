//! Command-line entry points and window startup.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use crate::{
    app, blocks_library, dialog_sizes, layout, program, python, python_setup, recent, recovery,
    settings, sheets, snapshot, style, usage, windows,
};

use kentos_ui::theme::typography;

/// The exit code of a command line the program could not read.
const BAD_ARGUMENTS: u8 = 2;

/// The program's entry: its own words first (`snapshot`, `kullan`), then `[--eklentisiz] [dosya]` (kentos-launch's
/// command line). A command line it cannot read is said on stderr, with exit code 2.
pub fn program_main(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    // The fonts folders' faces, and the operating system's own Arial and Times New Roman, before the first text is
    // laid out (docs/adr/9311, 9313).
    crate::drawing_fonts::load_font_folders();
    let args: Vec<OsString> = args.into_iter().skip(1).collect();
    let words = || {
        args.iter()
            .skip(1)
            .map(|a| a.to_string_lossy().into_owned())
    };
    match args.first().and_then(|a| a.to_str()) {
        // `kentos-cad snapshot çıktı.png [çizim.dwg]`: the window without a window.
        Some("snapshot") => return said(snapshot::run(words())),
        // `kentos-cad kullan <iz>`: a usage scenario played and pictured step by step.
        Some("kullan") => return said(usage::run(words())),
        _ => {}
    }
    match kentos_launch::args::parse(args) {
        // By its full path wherever the program was started: a drawing is known by it (the recent files, what an
        // extension keeps of it).
        Ok(launch) => run(launch.path.map(|p| std::path::absolute(&p).unwrap_or(p))),
        Err(why) => refused(&why),
    }
}

/// A word's run, its error on stderr.
fn said(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn refused(why: &str) -> ExitCode {
    eprintln!("{why}");
    ExitCode::from(BAD_ARGUMENTS)
}

/// The window; `path` the drawing it opens at once.
fn run(path: Option<PathBuf>) -> ExitCode {
    // An extension package double-clicked (PY-KEK-15, docs/adr/8057 §3) is not a drawing: its review opens over
    // Eklentiler, nothing is installed until the user says Kur.
    let (path, package) = match path {
        Some(p) if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("kek")) => (None, Some(p)),
        other => (other, None),
    };
    // Embedded faces: nothing has to be installed on the machine.
    typography::load();
    // EK-9's form answered by the standards package where a command writes it again (Ruhsat takımı).
    kentos_headless::quality_form::register();

    // One daemon whose windows the app opens (windows/, docs/adr/8060): the main window at once, with the settings it
    // always had, and a window of its own for a dialog taken out of it. A daemon does not end with its last window:
    // the main window's close ends the program (leaving.rs).
    let result = iced::daemon(
        // The user's settings file (docs/adr/0023); in memory where no configuration folder is known.
        move || {
            let settings = settings::Settings::config_dir()
                .map_or_else(settings::Settings::memory, |dir| {
                    settings::Settings::open(&dir, std::time::SystemTime::now())
                });
            // Recovery copies of unsaved work (docs/adr/0030): none when the data folder cannot be used.
            let recovery =
                match recovery::default_root().map(|root| recovery::Recovery::open(&root)) {
                    Some(Ok(recovery)) => recovery,
                    Some(Err(error)) => recovery::Recovery::unavailable(error),
                    None => recovery::Recovery::off(),
                };
            let (mut app, task) = app::App::start_with(path.clone(), settings, recovery);
            // The sheets' books, by the project's key, beside them (docs/sheet/design.md §10).
            app.sheet_store = sheets::default_store();
            // The user's AI agents, in a file of their own beside the settings, readable by the user alone
            // (docs/adr/8056 §4).
            let own = settings::Settings::config_dir();
            app.assistant.store = kentos_agent::ProfileStore::kept_in(own.as_deref());
            app.assistant.ledger = kentos_agent::UsageLedger::kept_in(own.as_deref());
            app.assistant.policy = kentos_extension_host::places::load_policy(
                &kentos_extension_host::places::policy_path(),
            );
            app.assistant.refresh();
            if let Some(kept) = app.assistant.store.take_set_aside() {
                app.output(format!(
                    "Yapay zekâ ajanlarının dosyası okunamadı; {} olarak bir kenara alındı. Ajanları Uygulama ayarları › Yapay zekâ'dan yeniden tanımlayın.",
                    kept.display()
                ));
            }
            // Python ve eklentiler: the user's choice; uv looked for in the background only
            // while it is on (python_detect below).
            app.python_setup = python_setup::PythonSetup::device();
            // Eklentiler (docs/adr/8057 §3): the user's registry and IT's policy; the enabled extensions started,
            // none on a start without extensions.
            let (extensions, notes) = crate::extensions::Extensions::device();
            app.extensions = extensions;
            // An extension that did not start is an error with its name (docs/adr/8057 §4), not a passing note.
            for (level, note) in notes {
                app.say(level, note);
            }
            app.extensions_changed();
            // Sorunlu eklentiyi bul going on: its question again, over the manager.
            if app.extensions.bisect.is_some() {
                app.open_extensions();
            }
            if let Some(package) = &package {
                app.review_kek_file(package);
            }
            if let Some(folder) = app.extensions.startup_catalog() {
                app.open_extension_catalog(&folder, false);
            }
            // The recent files, kept beside the program's other history.
            if let Some(folder) = recent::RecentFiles::default_folder() {
                app.recent = recent::RecentFiles::open(&folder);
                // The view each project was left on, beside them.
                app.last_views = crate::last_views::LastViews::open(&folder);
                // Bloklar's libraries, beside them (docs/adr/0726 §1).
                app.cad.blocks_panel.library = blocks_library::Library::open(&folder);
                // The personal hatch patterns, in the user's folder (docs/adr/9389).
                app.cad.personal_patterns = kentos_launch::install::user_patterns();
                // What the package keeps beside them: Malzemeler's library folders (docs/adr/0791).
                if let Some(parts) = crate::module_parts::parts() {
                    parts.device(&mut app, &folder);
                }
                // The Python tab's unsaved script, kept beside them (docs/adr/0136).
                app.python.script = python::script::Script::load(&folder);
            }
            // Kitaplığım, the user's own symbols (kitaplik.kstil, docs/adr/0092).
            if let Some(folder) = style::user_library::default_folder()
                && let Some(problem) = app.cad.styles.open_user_library(&folder)
            {
                app.warn(problem);
            }
            // The layout kept last time (yerlesim.json beside the settings, docs/adr/0115).
            if let Some(dir) = settings::Settings::config_dir() {
                if let Some(problem) = app.cad.template_work.templates_panel.open_personal(&dir) {
                    app.warn(problem);
                }
                // The user's tool palette (arac-paleti.json, docs/adr/1016).
                if let Some(problem) = app.open_personal_tools(&dir) {
                    app.warn(problem);
                }
                // Each window's size (pencereler.json, docs/adr/0746).
                app.dialog_sizes = dialog_sizes::Keeper::open(&dir);
                // Which dialogs open in a window of their own, and its size (ayri-pencereler.json, docs/adr/8060).
                app.windows.memory = windows::Memory::open(&dir);
                app.layout = layout::Keeper::open(&dir);
                app.apply_layout();
            }
            // Without a drawing named, the start screen (when the preference wants it).
            if path.is_none() {
                app.start_at_launch();
            }
            // The main window, opened first: the app's first tasks run once it is there, as with one window.
            let (main, opened) = iced::window::open(main_window());
            app.windows.set_main(main);
            // The main window's device pixels per logical pixel: the brand's pictures are chosen by it.
            let scale = iced::window::scale_factor(main).map(app::Message::DeviceScale);
            let python = app.python_detect();
            let first = iced::Task::batch([task, scale, python]);
            #[cfg(target_os = "macos")]
            let first = iced::Task::batch([first, app.accessibility.start()]);
            (app, opened.discard().chain(first))
        },
        app::App::update,
        app::App::window_view,
    )
    .settings(iced::Settings {
        vsync: WAITS_FOR_THE_SCREEN,
        ..iced::Settings::default()
    })
    .title(app::App::window_title)
    .theme(app::App::window_theme)
    .default_font(typography::ui())
    .subscription(app::App::subscription)
    .antialiasing(true)
    .run();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Whether a frame waits for the screen's refresh in the surface's queue. Not on Windows: over a drawing the pointer asks
/// for more frames than the screen shows, the queue fills, and the crosshair, which the program draws, trails the pointer
/// by three or four frames (56–63 ms at 60 Hz; 16 ms without the wait). The system's compositor still shows whole
/// frames. `ICED_PRESENT_MODE=vsync` brings the wait back.
const WAITS_FOR_THE_SCREEN: bool = !cfg!(windows);

/// The main window: the program's icon, 1440 × 900, its class to the desktop; a close asks first.
fn main_window() -> iced::window::Settings {
    iced::window::Settings {
        icon: kentos_ui::widget::brand::window_icon(),
        size: iced::Size::new(1440.0, 900.0),
        // The smallest window the layouts are checked at: the ribbon fits (docs/adr/0051),
        // the windows keep their buttons in view.
        min_size: Some(iced::Size::new(1100.0, 650.0)),
        // A drawing with unsaved changes asks before the window closes.
        exit_on_close_request: false,
        // Its window's class and Wayland application id is the program's name, as its .desktop file is named (apps/desktop/packaging).
        #[cfg(target_os = "linux")]
        platform_specific: iced::window::settings::PlatformSpecific {
            application_id: program::PROGRAM.to_owned(),
            ..Default::default()
        },
        ..iced::window::Settings::default()
    }
}
