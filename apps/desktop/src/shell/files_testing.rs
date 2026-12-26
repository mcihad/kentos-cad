//! What the tests of opening, saving and recovery share (opening.rs,
//! saving.rs, recovery.rs): the app's own tasks driven to their end without a
//! window, scratch folders under the system's temporary one (never the user's
//! files), and drawings to save and open. Test code only.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use iced::Task;
use iced::futures::StreamExt as _;
use kentos_commands::{DocumentSnapshotV1, Entity, EntityBase, EntityId, PointEntity, Vec2};

use crate::app::{App, Message};
use crate::document::Document;

/// Runs a task of the app to its end: its messages go back to the app, whose tasks run too.
pub fn drive(app: &mut App, task: Task<Message>) {
    let Some(mut stream) = iced_runtime::task::into_stream(task) else {
        return;
    };
    while let Some(action) = iced::futures::executor::block_on(stream.next()) {
        if let iced_runtime::Action::Output(message) = action {
            let next = app.update(message);
            drive(app, next);
        }
    }
}

/// A fresh folder under the system's temporary one.
pub fn scratch(name: &str) -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "kentos-desktop-{name}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temporary directory");
    dir
}

/// Makes `path` a file nothing may write and gives the permissions it had, to put back once the test is through. The
/// standard library's own switch, the same on every system: the write bits on macOS and Linux, the file's read-only
/// mark on Windows.
pub fn make_read_only(path: &std::path::Path) -> std::fs::Permissions {
    let before = std::fs::metadata(path).expect("the file").permissions();
    let mut read_only = before.clone();
    read_only.set_readonly(true);
    std::fs::set_permissions(path, read_only).expect("read only");
    before
}

/// Python 3 as this system starts it, for a test that runs one of the repository's scripts: `python3`, on Windows its
/// launcher (`python3` there only opens the store), writing UTF-8 whatever the console's code page is.
pub fn python() -> std::process::Command {
    if !cfg!(windows) {
        return std::process::Command::new("python3");
    }
    let mut launcher = std::process::Command::new("py");
    launcher.args(["-3", "-X", "utf8"]);
    launcher
}

const DEMO: &str = include_str!("../../../../fixtures/document/v1/sample.json");

/// The sample drawing (13 objects) with `extra` points more, as a new drawing.
pub fn drawing(extra: usize) -> Document {
    let mut snapshot = DocumentSnapshotV1::from_json(DEMO).expect("reads");
    snapshot.name = "Örnek pafta".into();
    let layer = "cizim".to_owned();
    let first = snapshot
        .entities
        .iter()
        .map(|e| e.base().id)
        .max()
        .unwrap_or(0);
    for i in 0..extra {
        snapshot.entities.push(Entity::Point(PointEntity {
            base: EntityBase {
                look: Default::default(),
                id: first + i as u32 + 1,
                layer_id: layer.clone(),
                color: None,
                attrs: [("Ad".to_owned(), format!("N{i}"))].into(),
                label: None,
                symbol: None,
                line_weight: None,
                label_pins: Vec::new(),
                attachments: Vec::new(),
            },
            p: Vec2 {
                x: 486_500.0 + i as f64,
                y: 4_420_200.0,
            },
            z: None,
            parts: None,
        }));
    }
    let mut doc = Document::new(snapshot, None).expect("opens");
    // As a drawing saved before: persistent ids of its own, no v1 source.
    let mut v2 = doc.model.to_snapshot_v2();
    v2.migrated_from = None;
    for (i, uid) in v2.uids.iter_mut().enumerate() {
        let mut id = [0x42u8; 16];
        id[8..].copy_from_slice(&(i as u64 + 1).to_be_bytes());
        *uid = EntityId(id);
    }
    doc = Document::from_v2(v2, None).expect("opens");
    doc
}

/// The sample drawing saved in `dir` as the DXF or DWG `name` says.
pub fn saved(dir: &std::path::Path, name: &str, extra: usize) -> PathBuf {
    let path = dir.join(name);
    crate::document::write(&drawing(extra).model.to_snapshot_v2(), &path).expect("writes");
    path
}

/// The sample drawing's project with nothing drawn: its layers, styles and settings, no object (an empty project, the
/// usage review's G30-47).
pub fn empty_drawing() -> Document {
    let mut snapshot = DocumentSnapshotV1::from_json(DEMO).expect("reads");
    snapshot.entities.clear();
    Document::new(snapshot, None).expect("opens")
}

/// The app with the sample drawing on screen (no file), in memory.
pub fn app_with_drawing() -> App {
    let (mut app, _) = App::boot(None);
    let _ = app.update(Message::Opened(Some(Ok(Box::new(drawing(0))))));
    app
}

/// Makes the open drawing a CAD project (its ribbon, axes and ground) as the
/// wizard makes one, without a word on the command line.
pub fn make_cad(app: &mut App) {
    let doc = app.document.as_mut().expect("a drawing");
    let mut settings = doc.settings().clone();
    settings.workspace = Some(kentos_commands::Workspace::Cad);
    doc.model.set_settings(settings);
}

/// What the command line said last.
pub fn last_said(app: &App) -> String {
    app.log.last().map(|l| l.text.clone()).unwrap_or_default()
}

/// An offscreen window for a test that runs beside the others: the software
/// renderer. Many tests open one at once, and wgpu instances opened together
/// crash the Vulkan loader (SIGSEGV in `vkEnumerateInstanceExtensionProperties`,
/// 2026-10-02), as GPU drivers crashed under KentOS UI's own tests
/// (docs/baseline/2026-09-25.md). The pictures for the owner, run by hand,
/// keep `Snapshot::new` (the GPU's renderer, the drawing area too).
pub fn offscreen(size: iced::Size) -> kentos_ui::snapshot::Snapshot {
    kentos_ui::snapshot::Snapshot::software(size).expect("a software renderer")
}

/// A snapshot for a test that may take an `evidence` picture: the GPU's renderer (the drawing area drawn) when
/// `KENTOS_SHOTS` is set, else [`offscreen`]'s software one.
pub fn pictured(size: iced::Size) -> kentos_ui::snapshot::Snapshot {
    if std::env::var_os("KENTOS_SHOTS").is_some() {
        kentos_ui::snapshot::Snapshot::new(size).expect("a renderer")
    } else {
        offscreen(size)
    }
}

/// A usage review finding's picture (`usage-reporting.md`): the window as it stands, light at 1440×900 then dark at
/// 1100×760 (`prepare` sets each fresh app up), into `.run/gui-evidence/kullanim-<ur>/<name>-<theme>.png`. For the
/// owner, run by hand; the folder is not committed.
pub fn usage_shots(ur: &str, name: &str, prepare: impl Fn() -> App) {
    usage_shots_in(ur, name, |_| prepare());
}

/// As [`usage_shots`], the window's scrollables snapped to their end first (a form's last section in view).
pub fn usage_shots_down(ur: &str, name: &str, prepare: impl Fn() -> App) {
    use iced::Size;
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../.run/gui-evidence/kullanim-{ur}"));
    std::fs::create_dir_all(&out).expect("a folder");
    for (theme, size) in [("light", Size::new(1440.0, 900.0)), ("dark", Size::new(1100.0, 760.0))] {
        let mut app = prepare();
        themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = kentos_ui::snapshot::Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        snapshot.operate(app.view(), Box::new(SnapDown));
        snapshot.settle(&mut app, App::view, &mut update);
        let _ = snapshot.render(app.view(), &app.theme());
        let file = out.join(format!("{name}-{theme}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes");
        println!("{}", file.display());
    }
}

/// The app's theme set: `light` or `dark`.
pub fn themed(app: &mut App, theme: &str) {
    let _ = app.settings.choose(&[("appearance.theme", serde_json::Value::from(theme))]);
    app.apply_settings();
}

/// As [`usage_shots`], `prepare` told the theme the picture is taken in: what it draws in its colours (Genel bakış's
/// picture, drawn once) it draws after [`themed`].
pub fn usage_shots_in(ur: &str, name: &str, prepare: impl Fn(&str) -> App) {
    use iced::Size;
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../.run/gui-evidence/kullanim-{ur}"));
    std::fs::create_dir_all(&out).expect("a folder");
    for (theme, size) in [("light", Size::new(1440.0, 900.0)), ("dark", Size::new(1100.0, 760.0))] {
        let mut app = prepare(theme);
        themed(&mut app, theme);
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = kentos_ui::snapshot::Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join(format!("{name}-{theme}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes");
        println!("{}", file.display());
    }
}

/// A picture of the window as a test leaves it, for the owner: written only when `KENTOS_SHOTS` is set, into
/// `.run/gui-evidence/<folder>/<name>.png` (not committed). `KENTOS_SHOTS=1 cargo test … <test>` takes them.
pub fn evidence(snapshot: &mut kentos_ui::snapshot::Snapshot, app: &App, folder: &str, name: &str) {
    if std::env::var_os("KENTOS_SHOTS").is_none() {
        return;
    }
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../.run/gui-evidence/{folder}"));
    std::fs::create_dir_all(&out).expect("a folder");
    let file = out.join(format!("{name}.png"));
    snapshot.render(app.view(), &app.theme()).save(&file).expect("writes");
    println!("{}", file.display());
}

/// Where a text is drawn: the first widget showing exactly `caption`.
pub fn find_text(
    snapshot: &mut kentos_ui::snapshot::Snapshot,
    app: &App,
    caption: &str,
) -> Option<iced::Rectangle> {
    find_texts(snapshot, app, caption).into_iter().next()
}

/// Where a text is drawn: every widget showing exactly `caption`, in the
/// order the view lists them (a shortened one reports its whole text).
pub fn find_texts(
    snapshot: &mut kentos_ui::snapshot::Snapshot,
    app: &App,
    caption: &str,
) -> Vec<iced::Rectangle> {
    use std::sync::{Arc, Mutex};

    use iced::advanced::widget::{Id, Operation};

    struct Find {
        caption: String,
        found: Arc<Mutex<Vec<iced::Rectangle>>>,
    }
    impl Operation for Find {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text(&mut self, _id: Option<&Id>, bounds: iced::Rectangle, text: &str) {
            if text == self.caption
                && let Ok(mut found) = self.found.lock()
            {
                found.push(bounds);
            }
        }
    }
    let found = Arc::new(Mutex::new(Vec::new()));
    snapshot.operate(
        app.view(),
        Box::new(Find {
            caption: caption.to_owned(),
            found: found.clone(),
        }),
    );
    found.lock().map(|f| f.clone()).unwrap_or_default()
}

/// Snaps every scrollable to its end, for a picture of a window's foot (a
/// dialog's body has no id).
pub struct SnapAll;

impl iced::advanced::widget::Operation for SnapAll {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&iced::widget::Id>,
        _bounds: iced::Rectangle,
        _content_bounds: iced::Rectangle,
        _translation: iced::Vector,
        state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        state.snap_to(iced::widget::scrollable::RelativeOffset::END.into());
    }
}

/// Every scrollable to its end downwards and to its start across (a form's
/// table under it, its first column in sight).
pub struct SnapDown;

impl iced::advanced::widget::Operation for SnapDown {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&iced::widget::Id>,
        _bounds: iced::Rectangle,
        _content_bounds: iced::Rectangle,
        _translation: iced::Vector,
        state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        state.snap_to(iced::widget::scrollable::RelativeOffset {
            x: Some(0.0),
            y: Some(1.0),
        });
    }
}

/// Runs the product command `name` with `input` on the drawing on screen, as a script would; its answer must be
/// `completed`.
pub fn command(app: &mut App, name: &str, input: serde_json::Value) -> serde_json::Value {
    let answer = call(app, name, input);
    assert_eq!(answer["status"], "completed", "{name}: {answer}");
    answer
}

/// [`command`] whatever it answers: a refusal, a question.
pub fn call(app: &mut App, name: &str, input: serde_json::Value) -> serde_json::Value {
    let doc = app.document.as_mut().expect("a drawing");
    kentos_native_application::registry::run(
        &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
        name,
        kentos_commands::CallOp::Execute,
        input,
    )
    .expect("runs")
}

/// Imports the drawing at `path` through `command` (`file.import.ncz` …) as the user does: the window opens on the file
/// and its İçe aktar runs, every task driven to its end.
pub fn import_drawing(app: &mut App, command: &'static str, path: PathBuf) {
    app.picker = crate::app::Picker::File(path);
    let task = app.run(command);
    drive(app, task);
    let run = crate::exchange::Event::DrawingImport(crate::exchange::drawing_import::Event::Run);
    let task = app.update(Message::Exchange(Box::new(run)));
    drive(app, task);
}

/// The sample at `path` (`fixtures/**/*.kcad`, a project's JSON) on no file: read as the test data it is, not opened as
/// a file.
pub fn fixture(path: impl AsRef<std::path::Path>) -> Document {
    crate::traces::sample(path.as_ref()).expect("the sample reads")
}

/// The sample at `path` as a file the program opens: a temporary DXF, removed when the test's thread ends.
pub fn drawing_file(path: impl AsRef<std::path::Path>) -> PathBuf {
    struct Made(Vec<PathBuf>);
    impl Drop for Made {
        fn drop(&mut self) {
            for folder in self.0.iter().filter_map(|f| f.parent()) {
                let _ = std::fs::remove_dir_all(folder);
            }
        }
    }
    thread_local! {
        static MADE: std::cell::RefCell<Made> = const { std::cell::RefCell::new(Made(Vec::new())) };
    }
    let file = crate::traces::sample_file(path.as_ref()).expect("the sample is written");
    MADE.with_borrow_mut(|made| made.0.push(file.clone()));
    file
}

/// An app with the shared parcels drawing open (fixtures/document/v1/parcels.kcad).
pub fn app_with_parcels() -> App {
    let (mut app, _) = App::boot(None);
    let snapshot = kentos_commands::DocumentSnapshotV1::from_json(include_str!(
        "../../../../fixtures/document/v1/parcels.kcad"
    ))
    .expect("the parcels read");
    let doc = Document::new(snapshot, None).expect("the parcels open");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}
