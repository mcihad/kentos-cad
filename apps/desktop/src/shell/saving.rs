//! Saving a drawing on the desktop (TODOS.md FILE-16, FILE-18, docs/adr/0025,
//! 0030): off the UI thread, with its stages shown in a small panel and a way
//! to stop it, and every way it can fail said with what to do.
//!
//! The UI thread only takes a cheap copy of the document (its objects are
//! shared, `Arc`) and the revision; a thread of its own builds the snapshot,
//! encodes it and reads it back (`encode_verified`), writes a new temporary
//! file beside the target in chunks, flushes it to the disk, reads it back,
//! and only then renames it over the target and flushes the directory. A
//! save that fails anywhere, or is stopped before the rename, removes the
//! temporary file and leaves the previous file as it was; the drawing stays
//! unsaved. Only the revision that was written is marked saved.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use iced::futures::channel::mpsc;
use iced::widget::container;
use iced::{Bottom, Element, Fill, Right, Task};
use kentos_commands::DocumentSnapshotV2;
use kentos_kcad::{Code, Step};
use kentos_ui::style;
use kentos_ui::widget::progress::{Task as Job, TaskList};

use crate::app::{App, Message, Written};
use kentos_interaction::Level;

/// Bytes written between two looks at the stop flag and two reports.
const CHUNK: usize = 8 << 20;

/// A stage of a save, as the panel says it.
#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    /// The drawing is written into bytes: objects so far.
    Encoding { done: usize, total: usize },
    /// The bytes are read back and compared with the drawing.
    Verifying,
    /// A project database's tables are written (docs/adr/9408): objects so far.
    Tables { done: usize, total: usize },
    /// The project database is read back and compared with the drawing.
    ReadingTables,
    /// The bytes go to the temporary file.
    Writing { done: u64, total: u64 },
    /// The file is flushed to the disk and read back.
    Checking,
    /// A cloud save's bytes the server has so far (docs/adr/0045).
    Uploading { done: u64, total: u64 },
}

impl Stage {
    /// In words, and how far the whole save is (0–1).
    pub fn describe(&self) -> (String, f32) {
        let part = |done: f64, total: f64| {
            if total > 0.0 {
                (done / total).min(1.0)
            } else {
                1.0
            }
        };
        match self {
            Stage::Encoding { done, total } => (
                format!("Çizim yazılıyor: {done} / {total} nesne"),
                0.3 * part(*done as f64, *total as f64) as f32,
            ),
            Stage::Verifying => ("Yazılan baytlar geri okunuyor".to_owned(), 0.4),
            Stage::Tables { done, total } => (
                format!("Veritabanı tablolarına yazılıyor: {done} / {total} nesne"),
                0.4 + 0.1 * part(*done as f64, *total as f64) as f32,
            ),
            Stage::ReadingTables => ("Veritabanı geri okunuyor".to_owned(), 0.55),
            Stage::Writing { done, total } => (
                format!(
                    "Dosyaya yazılıyor: {} / {} MB",
                    done / 1_000_000,
                    total / 1_000_000
                ),
                0.6 + 0.3 * part(*done as f64, *total as f64) as f32,
            ),
            Stage::Checking => ("Diskteki dosya denetleniyor".to_owned(), 0.95),
            // The web's words (docs/adr/0038): “Yükleniyor %N”.
            Stage::Uploading { done, total } => {
                let p = part(*done as f64, *total as f64);
                (
                    format!("Yükleniyor %{}", (p * 100.0).round()),
                    0.45 + 0.5 * p as f32,
                )
            }
        }
    }
}

/// Why a save did not write the file.
#[derive(Debug, Clone, PartialEq)]
pub enum SaveError {
    /// The user stopped it before the file was replaced.
    Stopped,
    /// It failed; what happened and what to do (Turkish).
    Failed(String),
}

/// Where a test makes the disk fail (FILE-18: a full disk, a permission taken
/// away) without a full disk: the step fails with this error kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Create,
    Write,
    Sync,
    ReadBack,
    Rename,
}

/// The faults a save meets: none in the app, one chosen in tests.
#[derive(Debug, Clone, Copy, Default)]
pub struct Faults {
    pub fail: Option<(Fault, std::io::ErrorKind)>,
    /// The disk gives back other bytes than it was given: what is read back
    /// from the temporary file has one byte changed.
    pub garbled: bool,
}

impl Faults {
    pub const NONE: Faults = Faults {
        fail: None,
        garbled: false,
    };

    /// What the disk gives back when a test garbles it.
    fn read_back(&self, mut back: Vec<u8>) -> Vec<u8> {
        if self.garbled {
            let at = back.len() / 2;
            if let Some(b) = back.get_mut(at) {
                *b ^= 0x40;
            }
        }
        back
    }

    fn check(&self, at: Fault) -> std::io::Result<()> {
        match self.fail {
            Some((fault, kind)) if fault == at => {
                Err(std::io::Error::new(kind, "sınamada bozulan disk"))
            }
            _ => Ok(()),
        }
    }
}

/// What went wrong with the disk, and what to do about it, in Turkish.
pub fn disk_failure(path: &Path, e: &std::io::Error) -> String {
    use std::io::ErrorKind as K;
    let file = path.display();
    let (what, then) = match e.kind() {
        K::StorageFull => (
            "diskte yer kalmadı",
            "yer açıp yeniden kaydedin ya da başka bir diske kaydedin (Farklı kaydet)",
        ),
        K::PermissionDenied => (
            "bu klasöre ya da dosyaya yazma izniniz yok",
            "izni denetleyin ya da başka bir yere kaydedin (Farklı kaydet)",
        ),
        K::ReadOnlyFilesystem => (
            "disk salt okunur",
            "yazılabilir bir diske kaydedin (Farklı kaydet)",
        ),
        K::NotFound => (
            "klasör artık yok (taşınmış ya da silinmiş)",
            "Farklı kaydet ile yeni bir yer seçin",
        ),
        _ => ("", "başka bir yere kaydetmeyi deneyin (Farklı kaydet)"),
    };
    if what.is_empty() {
        format!("{file} yazılamadı: {e}. Önceki dosya olduğu gibi duruyor; {then}.")
    } else {
        format!("{file} yazılamadı: {what} ({e}). Önceki dosya olduğu gibi duruyor; {then}.")
    }
}

/// The drawing as `.kcad` v2 bytes, read back to the same drawing before
/// they are used (`encode_verified`), telling `tell` its stages; `stop` ends it.
pub fn encode_watched(
    snapshot: &DocumentSnapshotV2,
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
) -> Result<Vec<u8>, SaveError> {
    encode_by(stop, tell, |watch| {
        kentos_kcad::encode_verified_watched(snapshot, watch)
    })
}

/// `encode_watched` of the open document's shared objects and its head (`Document::to_snapshot_v2_shared`): the
/// objects are not copied to be written, nor read back into a second drawing (docs/adr/0654).
pub fn encode_shared(
    head: &DocumentSnapshotV2,
    objects: &[Arc<kentos_commands::Entity>],
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
) -> Result<Vec<u8>, SaveError> {
    encode_by(stop, tell, |watch| {
        kentos_kcad::encode_verified_parts_watched(head, objects, watch)
    })
}

fn encode_by(
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
    encode: impl FnOnce(&mut dyn kentos_kcad::Watch) -> Result<Vec<u8>, kentos_kcad::KcadError>,
) -> Result<Vec<u8>, SaveError> {
    let mut watch = |s: Step<'_>| {
        match s {
            Step::Writing { done, total } => tell(Stage::Encoding { done, total }),
            Step::Verifying => tell(Stage::Verifying),
            _ => {}
        }
        !stop.load(Ordering::Relaxed)
    };
    match encode(&mut watch) {
        Ok(bytes) => Ok(bytes),
        Err(e) if e.code == Code::Cancelled => Err(SaveError::Stopped),
        Err(e) => Err(SaveError::Failed(e.message)),
    }
}

/// A project database's bytes (docs/adr/9408), its stages told as a save's: the drawing's `.kcad` written and read
/// back, then the tables written and read back.
fn encode_database(
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
    encode: impl FnOnce(&mut dyn kentos_kcad::Watch) -> Result<Vec<u8>, kentos_kcdb::KcdbError>,
) -> Result<Vec<u8>, SaveError> {
    let mut verified = 0;
    let mut watch = |s: Step<'_>| {
        match s {
            Step::Writing { done, total } if verified == 0 => tell(Stage::Encoding { done, total }),
            Step::Writing { done, total } => tell(Stage::Tables { done, total }),
            Step::Verifying => {
                verified += 1;
                tell(if verified == 1 {
                    Stage::Verifying
                } else {
                    Stage::ReadingTables
                });
            }
            _ => {}
        }
        !stop.load(Ordering::Relaxed)
    };
    match encode(&mut watch) {
        Ok(bytes) => Ok(bytes),
        Err(e) if e.code == kentos_kcdb::Code::Cancelled => Err(SaveError::Stopped),
        Err(e) => Err(SaveError::Failed(e.message)),
    }
}

/// What a save writes at `path` (`kentos_headless::files::save_as`, docs/adr/9408): a project database when the name
/// ends in `.kcdb` or the drawing's own file (`own`) is one, otherwise `.kcad` v2.
fn save_as(path: &Path, own: bool) -> Result<kentos_headless::files::SaveAs, SaveError> {
    kentos_headless::files::save_as(path, own).map_err(|e| SaveError::Failed(e.message))
}

/// Writes a drawing as a new file (see the module comment): a project database when the name ends in `.kcdb`, else
/// `.kcad` v2; telling `tell` its stages; `stop` ends it before the file is replaced. On any failure or stop the
/// previous file is as it was and no temporary file stays.
pub fn write_watched(
    snapshot: &DocumentSnapshotV2,
    path: &Path,
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
    faults: &Faults,
) -> Result<(), SaveError> {
    use kentos_headless::files::SaveAs;
    let bytes = match save_as(path, false)? {
        SaveAs::Kcad => encode_watched(snapshot, stop, tell)?,
        SaveAs::Kcdb { previous } => encode_database(stop, tell, |watch| {
            kentos_kcdb::encode_over(snapshot, previous.as_deref(), watch)
        })?,
    };
    write_bytes(&bytes, path, stop, tell, faults)
}

/// `write_watched` of the open document's shared objects and its head (`encode_shared`, docs/adr/0654); over the
/// drawing's own file when `own`, where a project database keeps its own tables, whatever its name (docs/adr/9408).
pub fn write_shared(
    head: &DocumentSnapshotV2,
    objects: &[Arc<kentos_commands::Entity>],
    path: &Path,
    own: bool,
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
    faults: &Faults,
) -> Result<(), SaveError> {
    use kentos_headless::files::SaveAs;
    let bytes = match save_as(path, own)? {
        SaveAs::Kcad => encode_shared(head, objects, stop, tell)?,
        SaveAs::Kcdb { previous } => encode_database(stop, tell, |watch| {
            kentos_kcdb::encode_parts_over(head, objects, previous.as_deref(), watch)
        })?,
    };
    write_bytes(&bytes, path, stop, tell, faults)
}

/// The save dialog (docs/adr/9408): the project file `.kcad` and the project database `.kcdb` to choose from, the
/// drawing's own first; `suggested` the name without its extension.
pub(crate) fn save_dialog(
    title: &str,
    suggested: &str,
    database_first: bool,
) -> rfd::AsyncFileDialog {
    const KCAD: (&str, &str) = ("KentOS çizimi (.kcad)", "kcad");
    const KCDB: (&str, &str) = ("KentOS proje veritabanı (.kcdb)", "kcdb");
    let (first, second) = if database_first {
        (KCDB, KCAD)
    } else {
        (KCAD, KCDB)
    };
    rfd::AsyncFileDialog::new()
        .set_title(title)
        .set_format_label("Biçim:")
        .add_filter(first.0, &[first.1])
        .add_filter(second.0, &[second.1])
        .set_file_name(format!("{suggested}.{}", first.1))
}

/// The path a save dialog gave: as it is when its name ends in `.kcad` or `.kcdb`, else with the drawing's own
/// extension.
pub(crate) fn with_project_extension(path: PathBuf, database: bool) -> PathBuf {
    let named = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("kcad") || e.eq_ignore_ascii_case("kcdb"));
    if named {
        path
    } else {
        path.with_extension(if database { "kcdb" } else { "kcad" })
    }
}

/// A drawing's name without its file's extension.
pub(crate) fn stem_of(name: &str) -> &str {
    name.trim_end_matches(".kcad").trim_end_matches(".kcdb")
}

/// Writes checked bytes as the file `path` (see the module comment).
fn write_bytes(
    bytes: &[u8],
    path: &Path,
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
    faults: &Faults,
) -> Result<(), SaveError> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .map_or_else(|| "cizim".into(), |n| n.to_string_lossy());
    static SAVES: AtomicU64 = AtomicU64::new(0);
    let temporary = dir.join(format!(
        ".{name}.{}-{}.yaziliyor",
        std::process::id(),
        SAVES.fetch_add(1, Ordering::Relaxed)
    ));
    let stopped = || stop.load(Ordering::Relaxed);
    let result = (|| -> std::io::Result<bool> {
        faults.check(Fault::Create)?;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        let total = bytes.len() as u64;
        let mut done = 0u64;
        for chunk in bytes.chunks(CHUNK) {
            if stopped() {
                return Ok(false);
            }
            faults.check(Fault::Write)?;
            file.write_all(chunk)?;
            done += chunk.len() as u64;
            tell(Stage::Writing { done, total });
        }
        tell(Stage::Checking);
        faults.check(Fault::Sync)?;
        file.sync_all()?;
        drop(file);
        faults.check(Fault::ReadBack)?;
        // Chunk by chunk: the file is not in memory a second time (docs/adr/0654).
        let mut back = std::fs::File::open(&temporary)?;
        let mut chunk = vec![0u8; CHUNK];
        let mut at = 0usize;
        loop {
            let n = std::io::Read::read(&mut back, &mut chunk)?;
            if n == 0 {
                break;
            }
            let read = faults.read_back(chunk[..n].to_vec());
            if bytes.get(at..at + n) != Some(&read[..]) {
                return Err(not_the_same());
            }
            at += n;
        }
        if at != bytes.len() {
            return Err(not_the_same());
        }
        // The last moment a stop is taken: after the rename the file is written.
        if stopped() {
            return Ok(false);
        }
        faults.check(Fault::Rename)?;
        std::fs::rename(&temporary, path)?;
        // The new name itself is on the disk only when the directory is flushed (POSIX).
        #[cfg(unix)]
        if let Ok(d) = std::fs::File::open(dir) {
            let _ = d.sync_all();
        }
        Ok(true)
    })();
    match result {
        Ok(true) => Ok(()),
        Ok(false) => {
            let _ = std::fs::remove_file(&temporary);
            Err(SaveError::Stopped)
        }
        Err(e) => {
            let _ = std::fs::remove_file(&temporary);
            Err(SaveError::Failed(disk_failure(path, &e)))
        }
    }
}

fn not_the_same() -> std::io::Error {
    std::io::Error::other("diskten geri okunan baytlar yazılanlarla aynı değil")
}

// ── The app's save ───────────────────────────────────────────────────────

/// What a save tells the app.
#[derive(Debug, Clone)]
pub enum Event {
    /// The save dialog answered: where to write, or nothing (cancelled).
    Picked(Option<PathBuf>),
    /// The copy's dialog answered (docs/adr/0737 §3): where to write the drawing's copy, or nothing.
    PickedCopy(Option<PathBuf>),
    /// How far the save `id` is.
    Progress { id: u64, stage: Stage },
    /// The save `id` ended.
    Done {
        id: u64,
        result: Result<(), SaveError>,
    },
    /// A cloud save's drawing is written and checked: its bytes go to the server now.
    Encoded {
        id: u64,
        result: Result<crate::cloud::Once<Vec<u8>>, SaveError>,
    },
    /// Durdur in the save's panel.
    Stop,
    /// A project saved into a GeoPackage: its data layers' looks written as their tables' default styles there
    /// (docs/adr/9117 §4), or why not.
    Looks(Result<kentos_native_application::gpkg_looks::Looks, String>),
}

/// Where a save goes.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// A `.kcad` file on this computer.
    File(PathBuf),
    /// A copy of the drawing in a `.kcad` file on this computer (docs/adr/0737 §3): the drawing stays what it is, a cloud
    /// project with its draft, and keeps its own state.
    Copy(PathBuf),
    /// A file project's next revision on the server (cloud/file.rs, docs/adr/0041),
    /// based on the revision the drawing stands on (0 before the first).
    Cloud {
        tenant: kentos_domain::Uuid,
        project: kentos_domain::Uuid,
        based_on: u64,
        name: String,
    },
    /// A project kept in a GeoPackage file or a PostgreSQL schema (docs/adr/9107): written there and read back.
    Source(crate::document::StoredSource),
}

/// A save under way.
pub struct Saving {
    pub id: u64,
    pub target: Target,
    /// Which opened drawing, and the revision being written.
    pub session: u64,
    pub revision: u64,
    pub stage: String,
    pub fraction: f32,
    /// The stage it is at (a cloud save's cell says it: preparing, uploading, the server checking).
    pub step: Option<Stage>,
    started: Instant,
    stop: Arc<AtomicBool>,
    /// A cloud save's request, once its bytes are ready: stopping drops it.
    pub upload: Option<iced::task::Handle>,
    /// A cloud save's bytes, kept for this device's copy should the server not answer (docs/adr/0043).
    pub bytes: Option<Vec<u8>>,
    /// The pending data edits its file leaves out, taken with the drawing it writes: written beside the project once it is
    /// saved (data_journal.rs, docs/adr/9111 §3). None for a copy and a cloud project.
    pub kept: Option<crate::data_journal::Kept>,
}

impl Saving {
    /// What is being saved, as the messages name it.
    pub fn name(&self) -> String {
        match &self.target {
            Target::File(path) | Target::Copy(path) => path.display().to_string(),
            Target::Cloud { name, .. } => format!("“{name}”"),
            Target::Source(at) => format!("“{}” ({})", at.name, at.place()),
        }
    }
}

/// How long a save runs before its panel shows (a quick save does not flash one).
const QUIET: Duration = Duration::from_millis(300);

fn next_id() -> u64 {
    static SAVES: AtomicU64 = AtomicU64::new(0);
    SAVES.fetch_add(1, Ordering::Relaxed) + 1
}

impl App {
    /// Starts writing the drawing to `path` on a thread of its own: a cheap
    /// copy of the document (shared objects) and its revision are taken now,
    /// so the file holds the drawing of this moment and a later edit stays
    /// unsaved. One save at a time.
    pub(crate) fn start_saving(&mut self, path: PathBuf) -> Task<Message> {
        if kentos_native_application::cad_open::Format::of(&path).is_some() {
            self.error("Kaydet yalnız KentOS biçimlerindedir (.kcad ya da proje veritabanı .kcdb). Kaynak CAD dosyası üzerine yazılmaz; .kcad ya da .kcdb uzantılı bir dosya seçin.");
            self.save_then_dropped();
            return Task::none();
        }
        self.start_save(Target::File(path))
    }

    /// Writes a copy of the drawing to `path` (docs/adr/0737 §3) the way a save writes it; the drawing keeps its file,
    /// its cloud project and its unsaved state.
    pub(crate) fn start_copy(&mut self, path: PathBuf) -> Task<Message> {
        if kentos_native_application::cad_open::Format::of(&path).is_some() {
            self.error(
                "Kopya yalnız KentOS biçimlerinde yazılır (.kcad ya da .kcdb); .kcad ya da .kcdb uzantılı bir dosya seçin.",
            );
            return Task::none();
        }
        self.start_save(Target::Copy(path))
    }

    /// Kopyasını dosyaya yaz (docs/adr/0737 §3): asks where the drawing's copy goes, its name's “(taslak)” suggested.
    pub(crate) fn ask_copy(&mut self) -> Task<Message> {
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let suggested = format!("{} (taslak)", stem_of(doc.name()));
        if let crate::app::Picker::File(path) = &self.picker {
            return self.start_copy(path.clone());
        }
        Task::perform(
            async move {
                let file = save_dialog("Kopyasını dosyaya yaz", &suggested, false)
                    .save_file()
                    .await?;
                Some(with_project_extension(file.path().to_path_buf(), false))
            },
            |path| Message::Saving(Event::PickedCopy(path)),
        )
    }

    /// Starts a save to `target`: a file is written as above; a cloud save's
    /// drawing is written into verified bytes here the same way, and they go
    /// to the server from the app (cloud/file.rs).
    pub(crate) fn start_save(&mut self, target: Target) -> Task<Message> {
        if self.saving.is_some() {
            self.warn("Bir kayıt sürüyor; bitince yeniden kaydedin.");
            self.save_then_dropped();
            return Task::none();
        }
        // Over the file of a drawing open in another tab: refused, both files and both tabs kept (UR2-056).
        if let Target::File(path) | Target::Copy(path) = &target
            && let Some((name, file)) = self.open_in_another_tab(path)
        {
            self.warn(format!(
                "“{name}” başka bir sekmede açık ({}); bu çizim onun dosyasının üstüne yazılmadı. Başka bir ad seçin ya da o sekmeye geçip orada kaydedin.",
                file.display()
            ));
            return Task::none();
        }
        // A CBS project's data is its tables (docs/adr/9196 §2, CLAUDE.md §25 rule 5): its project file takes no layer of
        // objects but its annotation, rasters and point clouds. Such a save waits: every such layer is listed in one
        // window, moved into the place chosen there, and the save goes on (docs/adr/9321); a copy is the drawing's as it
        // is (docs/adr/0737 §3).
        if matches!(target, Target::File(_) | Target::Source(_)) {
            let held = self.data_held_in_file();
            if !held.is_empty() {
                self.warn(App::data_held_words(&held));
                self.save_then_dropped();
                self.migrate_then_save(&held, target);
                return Task::none();
            }
        }
        // The symbols of Kitaplığım the drawing uses go into the file with it (docs/adr/9317).
        self.take_along_styles();
        let Some(doc) = &self.document else {
            return Task::none();
        };
        // Over its own file, which changed since it was read or written: refused, the other work kept.
        if let Target::File(path) = &target
            && doc.path.as_deref() == Some(path.as_path())
            && let Some(why) = doc.changed_on_disk()
        {
            self.warn(why);
            return Task::none();
        }
        // A project still called by a new project's name takes its file's (docs/adr/9138): the title, the inspector,
        // the recent projects and the opening's words then say one name.
        if let Target::File(path) = &target
            && doc.name() == kentos_project::new_project::NEW_PROJECT_NAME
            && let Some(stem) = path
                .file_stem()
                .and_then(|s| s.to_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
        {
            let stem = stem.to_owned();
            if let Some(doc) = self.document.as_mut() {
                doc.model.set_name(&stem);
            }
        }
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let model = doc.model.clone();
        // Over the drawing's own file: a project database there keeps its own tables (docs/adr/9408).
        let own = matches!(&target, Target::File(path) if !doc.legacy && doc.path.as_deref() == Some(path.as_path()));
        let (id, session, revision) = (next_id(), doc.session, doc.model.revision());
        let mut kept = match &target {
            Target::File(path) => Some(crate::data_journal::kept_for(
                &model,
                crate::data_journal::file_place(path),
            )),
            Target::Source(at) => Some(crate::data_journal::kept_for(
                &model,
                crate::data_journal::source_place(at),
            )),
            Target::Copy(_) | Target::Cloud { .. } => None,
        };
        // The writes whose answer was lost go with the journal (docs/adr/9126).
        if let Some(k) = kept.as_mut() {
            k.uncertain = crate::data_journal::uncertain_of(&model);
            // When the sources of the layers waiting last answered (docs/adr/9163).
            k.verified = crate::data_journal::verified_of(&self.gis.data_edits, &k.layers);
        }
        // The level and view on screen go with the file, no edit of the drawing (docs/adr/0720 §1).
        let level = (self.active_level.clone(), self.level_view);
        let stop = Arc::new(AtomicBool::new(false));
        let faults = self.save_faults;
        self.saving = Some(Saving {
            id,
            target: target.clone(),
            session,
            revision,
            stage: "Çizim hazırlanıyor".to_owned(),
            fraction: 0.0,
            step: None,
            started: Instant::now(),
            stop: stop.clone(),
            upload: None,
            bytes: None,
            kept,
        });
        iced_runtime::task::blocking(move |mut out: mpsc::Sender<Message>| {
            let mut last = Instant::now();
            let mut tell = |stage: Stage| {
                // Told a few times a second at most, and never waiting for the window.
                if last.elapsed() >= Duration::from_millis(50) {
                    last = Instant::now();
                    let _ = out.try_send(Message::Saving(Event::Progress { id, stage }));
                }
            };
            // The objects are shared with the document, not copied (docs/adr/0654).
            let (mut snapshot, objects) = model.to_snapshot_v2_shared();
            drop(model);
            crate::active_level::with_level_state(&mut snapshot.settings, &level.0, level.1);
            // Bound GeoPackages and external references get their path from the file's folder (docs/adr/0506, 0348).
            if let Target::File(path) | Target::Copy(path) = &target {
                kentos_native_application::source_places::with_relative(
                    &mut snapshot.settings,
                    path,
                );
                // Data layers' GeoPackages too (docs/adr/9107 §3).
                kentos_native_application::source_places::with_relative_layers(
                    &mut snapshot.layers,
                    path,
                );
                kentos_native_application::xrefs::with_relative(&mut snapshot.blocks, path);
            }
            // A project kept in a GeoPackage: its paths from that file (docs/adr/9107 §3).
            if let Target::Source(at) = &target {
                kentos_native_application::project_store::with_relative(&mut snapshot, &at.address);
            }
            let done = match &target {
                Target::File(path) | Target::Copy(path) => Event::Done {
                    id,
                    result: write_shared(&snapshot, &objects, path, own, &stop, &mut tell, &faults),
                },
                Target::Cloud { .. } => Event::Encoded {
                    id,
                    result: encode_shared(&snapshot, &objects, &stop, &mut tell)
                        .map(crate::cloud::Once::new),
                },
                // Written into the source's projects table and read back (docs/adr/9107).
                Target::Source(at) => Event::Done {
                    id,
                    result: encode_shared(&snapshot, &objects, &stop, &mut tell).and_then(
                        |bytes| {
                            if stop.load(Ordering::Relaxed) {
                                return Err(SaveError::Stopped);
                            }
                            tell(Stage::Writing {
                                done: 0,
                                total: bytes.len() as u64,
                            });
                            kentos_native_application::project_store::write(
                                &at.address,
                                at.schema.as_deref(),
                                &at.name,
                                &bytes,
                            )
                            .map_err(SaveError::Failed)
                        },
                    ),
                },
            };
            let _ = iced::futures::executor::block_on(iced::futures::SinkExt::send(
                &mut out,
                Message::Saving(done),
            ));
        })
    }

    /// UR-001: the leaving “Kaydet ve …” waited for does not happen: the save was cancelled, refused or failed. The
    /// drawing stays open with its changes, and the user is told.
    pub(crate) fn save_then_dropped(&mut self) {
        if self.save_then.take().is_some() {
            self.warn("Kaydedilmedi; çizim açık kaldı, değişiklikleriniz duruyor.");
        }
    }

    /// A save's messages.
    pub(crate) fn saving_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Picked(Some(path)) => return self.start_saving(path),
            // UR-001: “Kaydet ve …” whose file dialog was closed: the drawing stays open.
            Event::Picked(None) => self.save_then_dropped(),
            Event::PickedCopy(None) => {}
            Event::PickedCopy(Some(path)) => return self.start_copy(path),
            Event::Progress { id, stage } => {
                if let Some(s) = self.saving.as_mut().filter(|s| s.id == id) {
                    (s.stage, s.fraction) = stage.describe();
                    s.step = Some(stage);
                }
            }
            Event::Stop => {
                let sent = match self.saving.as_mut() {
                    Some(s) => {
                        s.stop.store(true, Ordering::Relaxed);
                        s.stage = "Durduruluyor…".to_owned();
                        s.upload.is_some()
                    }
                    None => false,
                };
                // A cloud save's request, once sent, stops by being dropped.
                if sent && let Some(s) = self.saving.take() {
                    self.warn(format!(
                        "{} buluta kaydı durduruldu; çizim kaydedilmemiş sayılıyor. Sunucuya ulaştıysa sonraki kayıt çakışma olarak görünür; hiçbir şeyin üzerine yazılmaz.",
                        s.name()
                    ));
                }
            }
            Event::Encoded { id, result } => {
                if self.saving.as_ref().is_none_or(|s| s.id != id) {
                    return Task::none();
                }
                return match result {
                    Ok(bytes) => self.upload_revision(id, bytes),
                    Err(e) => {
                        let s = self.saving.take();
                        let name = s.map(|s| s.name()).unwrap_or_default();
                        match e {
                            SaveError::Stopped => self.warn(format!(
                                "{name} kaydı durduruldu; buluta bir şey gönderilmedi, çizim kaydedilmemiş sayılıyor."
                            )),
                            SaveError::Failed(why) => self.say(
                                Level::Error,
                                format!("{why} Çizim kaydedilmemiş sayılıyor."),
                            ),
                        }
                        Task::none()
                    }
                };
            }
            Event::Looks(Ok(looks)) => {
                if !looks.written.is_empty() {
                    self.output(format!(
                        "Görünüşler GeoPackage'ın stil tablosuna varsayılan stil olarak yazıldı: {}. Dosyayı açan başka bir CBS de tabloları böyle çizer; eski stiller tabloda durur.",
                        looks.written.join(", ")
                    ));
                }
                for left in looks.left {
                    self.warn(left);
                }
            }
            Event::Looks(Err(why)) => self.warn(format!(
                "Proje kaydedildi ama katmanların görünüşü GeoPackage'ın stil tablosuna yazılamadı: {why}"
            )),
            Event::Done { id, result } => {
                let Some(s) = self.saving.take_if(|s| s.id == id) else {
                    return Task::none();
                };
                let name = s.name();
                // The journal beside the project before its drawing may close (Kaydet ve kapat); what it kept is said
                // after the save's own sentence.
                let kept = match (&result, s.kept.clone()) {
                    (Ok(()), Some(kept)) => self.journal_saved(s.session, kept),
                    _ => None,
                };
                let task = match result {
                    Ok(()) => match s.target {
                        Target::File(path) => self.update(Message::Saved(Some(Ok(Written {
                            session: s.session,
                            path,
                            revision: s.revision,
                        })))),
                        // The drawing stays what it was (docs/adr/0737 §3): neither its file nor its state changes.
                        Target::Copy(path) => {
                            self.say(
                                Level::Success,
                                format!(
                                    "Kopyası yazıldı: {}. Çizim olduğu gibi kalır; bulut projesindeki değişiklikleriniz gönderilene ya da siz seçene kadar bu cihazda.",
                                    path.display()
                                ),
                            );
                            Task::none()
                        }
                        Target::Cloud { .. } => Task::none(),
                        Target::Source(at) => {
                            let mut then = Task::none();
                            if let Some(doc) = self.document.as_mut().filter(|d| d.session == s.session) {
                                doc.stored(at.clone(), s.revision);
                                let later = if doc.dirty() { " Kayıt sürerken yapılan değişiklikler kaydedilmedi." } else { "" };
                                // The data layers of that GeoPackage give their looks to its style table, off the
                                // interface's thread (docs/adr/9117 §4).
                                let looks = at.file().map(|file| (doc.model.clone(), file));
                                self.output(format!("Kaydedildi: “{}” projesi, {}.{later}", at.name, at.place()));
                                self.recovery_saved();
                                if let Some((model, file)) = looks {
                                    then = crate::db_connections::off_thread(
                                        move || kentos_native_application::gpkg_looks::write(&model, &file),
                                        |looks| Message::Saving(Event::Looks(looks)),
                                    );
                                }
                                // UR-001: “Kaydet ve kapat” of a project kept in a source goes on once it is written
                                // whole, as a file's does (docs/adr/9122 §3).
                                if let Some((session, leave)) = self.save_then
                                    && session == s.session
                                {
                                    self.save_then = None;
                                    if self.document.as_ref().is_some_and(|d| !d.dirty()) {
                                        then = Task::batch([then, self.proceed(leave)]);
                                    } else {
                                        self.warn("Kayıt sürerken yapılan değişiklikler kaydedilmedi; çizim açık kaldı.");
                                    }
                                }
                            }
                            then
                        }
                    },
                    Err(SaveError::Stopped) => {
                        self.warn(format!(
                            "{name} kaydı durduruldu; dosyaya dokunulmadı, çizim kaydedilmemiş sayılıyor."
                        ));
                        self.save_then_dropped();
                        Task::none()
                    }
                    Err(SaveError::Failed(why)) => {
                        self.say(
                            Level::Error,
                            format!("{why} Çizim kaydedilmemiş sayılıyor."),
                        );
                        self.save_then_dropped();
                        Task::none()
                    }
                };
                if let Some((level, words)) = kept {
                    self.say(level, words);
                }
                return task;
            }
        }
        Task::none()
    }

    /// The save's panel at the window's bottom right, once the save takes a moment.
    pub(crate) fn saving_view(&self) -> Option<Element<'_, Message>> {
        let s = self
            .saving
            .as_ref()
            .filter(|s| s.started.elapsed() >= QUIET)?;
        let name = match &s.target {
            Target::File(path) | Target::Copy(path) => path.file_name().map_or_else(
                || path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            ),
            Target::Cloud { name, .. } => name.clone(),
            Target::Source(at) => format!("{} ({})", at.name, at.place()),
        };
        let list = TaskList::new().push(
            Job::new(format!("Kaydediliyor: {name}"))
                .detail(s.stage.clone())
                .running(Some(s.fraction))
                .on_cancel(Message::Saving(Event::Stop)),
        );
        let panel = container(list)
            .width(360)
            .padding(10)
            .style(style::container::popover);
        Some(
            container(panel)
                .width(Fill)
                .height(Fill)
                .padding([72, 16])
                .align_x(Right)
                .align_y(Bottom)
                .into(),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;
    use std::sync::atomic::AtomicBool;

    use super::*;
    use crate::app::Picker;
    use crate::files_testing::{app_with_drawing, drawing, drive, last_said, scratch};

    /// The files in `dir`, sorted: a failed or stopped save leaves no temporary one.
    fn names(dir: &Path) -> Vec<String> {
        let mut n: Vec<String> = std::fs::read_dir(dir)
            .expect("lists")
            .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
            .collect();
        n.sort();
        n
    }

    #[test]
    fn a_failing_disk_leaves_the_previous_file_and_says_what_to_do() {
        let dir = scratch("disk");
        let path = dir.join("pafta.kcad");
        let snapshot = drawing(5).model.to_snapshot_v2();
        crate::document::write(&snapshot, &path).expect("a good file first");
        let good = std::fs::read(&path).expect("written");
        let cases = [
            (
                Fault::Create,
                ErrorKind::ReadOnlyFilesystem,
                "disk salt okunur",
            ),
            (Fault::Write, ErrorKind::StorageFull, "diskte yer kalmadı"),
            (Fault::Sync, ErrorKind::StorageFull, "diskte yer kalmadı"),
            (Fault::ReadBack, ErrorKind::Other, "sınamada bozulan disk"),
            (
                Fault::Rename,
                ErrorKind::PermissionDenied,
                "yazma izniniz yok",
            ),
        ];
        for (fault, kind, says) in cases {
            let faults = Faults {
                fail: Some((fault, kind)),
                ..Faults::NONE
            };
            let e = write_watched(
                &snapshot,
                &path,
                &AtomicBool::new(false),
                &mut |_| {},
                &faults,
            )
            .expect_err("fails");
            let SaveError::Failed(why) = e else {
                panic!("{fault:?}: {e:?}");
            };
            assert!(why.contains(says), "{fault:?}: {why}");
            assert!(why.contains("Önceki dosya olduğu gibi duruyor"), "{why}");
            assert!(
                std::fs::read(&path).expect("still there") == good,
                "{fault:?}"
            );
            assert_eq!(names(&dir), ["pafta.kcad"], "{fault:?}");
        }
        // A disk that gives back other bytes than it was given, without an error: the reading
        // back finds it before the rename.
        let garbled = Faults {
            garbled: true,
            ..Faults::NONE
        };
        let e = write_watched(
            &snapshot,
            &path,
            &AtomicBool::new(false),
            &mut |_| {},
            &garbled,
        )
        .expect_err("fails");
        let SaveError::Failed(why) = e else {
            panic!("garbled: {e:?}");
        };
        assert!(
            why.contains("diskten geri okunan baytlar yazılanlarla aynı değil")
                && why.contains("Önceki dosya olduğu gibi duruyor"),
            "{why}"
        );
        assert!(std::fs::read(&path).expect("still there") == good);
        assert_eq!(names(&dir), ["pafta.kcad"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_save_stopped_at_any_stage_before_the_rename_leaves_the_previous_file() {
        let dir = scratch("stop");
        let path = dir.join("pafta.kcad");
        // Large enough to be written in more than one batch of objects.
        let snapshot = drawing(20_000).model.to_snapshot_v2();
        std::fs::write(&path, b"onceki").expect("a previous file");
        for stage in ["encoding", "verifying", "writing", "checking"] {
            let stop = AtomicBool::new(false);
            let mut tell = |s: Stage| {
                if stage_name(&s) == stage {
                    stop.store(true, Ordering::Relaxed);
                }
            };
            let result = write_watched(&snapshot, &path, &stop, &mut tell, &Faults::NONE);
            assert_eq!(result, Err(SaveError::Stopped), "{stage}");
            assert_eq!(std::fs::read(&path).expect("there"), b"onceki", "{stage}");
            assert_eq!(names(&dir), ["pafta.kcad"], "{stage}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// What a save stage is called in the tests.
    fn stage_name(s: &Stage) -> &'static str {
        match s {
            Stage::Encoding { .. } => "encoding",
            Stage::Verifying => "verifying",
            Stage::Tables { .. } => "tables",
            Stage::ReadingTables => "reading tables",
            Stage::Writing { .. } => "writing",
            Stage::Checking => "checking",
            Stage::Uploading { .. } => "uploading",
        }
    }

    /// A project database (docs/adr/9408) is written in a save's stages: the drawing's `.kcad` and its check, the
    /// tables and their reading back, then the file; a stop at any of them leaves the previous file.
    #[test]
    fn a_project_database_is_saved_in_stages_and_a_stop_leaves_the_previous_file() {
        let dir = scratch("database-stages");
        let path = dir.join("pafta.kcdb");
        let snapshot = drawing(5000).model.to_snapshot_v2();
        let mut seen = Vec::new();
        write_watched(
            &snapshot,
            &path,
            &AtomicBool::new(false),
            &mut |s| seen.push(stage_name(&s)),
            &Faults::NONE,
        )
        .expect("writes");
        seen.dedup();
        let stages = [
            "encoding",
            "verifying",
            "tables",
            "reading tables",
            "writing",
            "checking",
        ];
        assert_eq!(seen, stages);
        let good = std::fs::read(&path).expect("written");
        assert_eq!(kentos_kcdb::sniff(&good), kentos_kcdb::Sniff::Kcdb);
        for stage in stages {
            let stop = AtomicBool::new(false);
            let mut tell = |s: Stage| {
                if stage_name(&s) == stage {
                    stop.store(true, Ordering::Relaxed);
                }
            };
            let result = write_watched(&snapshot, &path, &stop, &mut tell, &Faults::NONE);
            assert_eq!(result, Err(SaveError::Stopped), "{stage}");
            assert!(std::fs::read(&path).expect("there") == good, "{stage}");
            assert_eq!(names(&dir), ["pafta.kcdb"], "{stage}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Kaydet over the drawing's own project database keeps the file's own tables, whatever its name; Farklı kaydet to
    /// a new `.kcad` writes a `.kcad` (docs/adr/9408).
    #[test]
    fn kaydet_keeps_a_project_databases_own_tables_whatever_its_name() {
        let dir = scratch("database-own");
        let database = dir.join("pafta.kcdb");
        crate::document::write(&drawing(10).model.to_snapshot_v2(), &database).expect("writes");
        rusqlite::Connection::open(&database)
            .expect("opens")
            .execute_batch(
                "CREATE TABLE parsel_malik (malik TEXT NOT NULL);
                 INSERT INTO parsel_malik VALUES ('Ayşe Yılmaz');",
            )
            .expect("a table of its own");
        // Renamed by someone: its content says what it is.
        let path = dir.join("pafta.kcad");
        std::fs::rename(&database, &path).expect("renames");

        let mut app = app_with_drawing();
        let task = app.start_opening(path.clone(), crate::opening::Purpose::File);
        drive(&mut app, task);
        assert_eq!(
            app.document.as_ref().expect("a drawing").path.as_deref(),
            Some(path.as_path()),
            "{}",
            last_said(&app)
        );
        let layer = app.document.as_ref().expect("a drawing").layers()[0]
            .id
            .clone();
        let _ = app.update(Message::LayerLocked(layer));
        let task = app.update(Message::Run("file.save"));
        drive(&mut app, task);
        assert!(
            !app.document.as_ref().expect("a drawing").dirty(),
            "{}",
            last_said(&app)
        );
        assert_eq!(
            kentos_kcdb::sniff(&std::fs::read(&path).expect("there")),
            kentos_kcdb::Sniff::Kcdb
        );
        let owner: String = rusqlite::Connection::open(&path)
            .expect("opens")
            .query_row("SELECT malik FROM parsel_malik", [], |r| r.get(0))
            .expect("its own table is kept");
        assert_eq!(owner, "Ayşe Yılmaz");

        let copy = dir.join("kopya.kcad");
        app.picker = Picker::File(copy.clone());
        let task = app.update(Message::Run("file.saveAs"));
        drive(&mut app, task);
        assert_eq!(
            kentos_kcad::sniff(&std::fs::read(&copy).expect("written")),
            kentos_kcad::Sniff::Kcad,
            "{}",
            last_said(&app)
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_saved_name_keeps_a_project_extension_and_otherwise_gets_the_drawings_own() {
        let p = |s: &str| PathBuf::from(s);
        assert_eq!(
            with_project_extension(p("a/pafta.kcdb"), false),
            p("a/pafta.kcdb")
        );
        assert_eq!(
            with_project_extension(p("a/pafta.KCAD"), true),
            p("a/pafta.KCAD")
        );
        assert_eq!(
            with_project_extension(p("a/pafta"), true),
            p("a/pafta.kcdb")
        );
        assert_eq!(
            with_project_extension(p("a/pafta"), false),
            p("a/pafta.kcad")
        );
        assert_eq!(
            with_project_extension(p("a/pafta.dxf"), false),
            p("a/pafta.kcad")
        );
        assert_eq!(stem_of("Ada 101.kcdb"), "Ada 101");
        assert_eq!(stem_of("Ada 101.kcad"), "Ada 101");
        assert_eq!(stem_of("Ada 101"), "Ada 101");
    }

    /// UR-001: the unsaved question's “Kaydet ve kapat” saves the drawing and closes it; a failed save and a closed
    /// file dialog keep it open with its changes.
    #[test]
    fn kaydet_ve_kapat_saves_then_closes_and_keeps_the_drawing_when_it_cannot() {
        use crate::app::{Dialog, Then};
        let dirty = |app: &mut App| {
            let layer = app.document.as_ref().expect("a drawing").layers()[0]
                .id
                .clone();
            let _ = app.update(Message::LayerLocked(layer));
        };
        // A file it has: saved, then closed.
        let dir = scratch("save-and-close");
        let path = dir.join("pafta.kcad");
        let mut app = app_with_drawing();
        app.picker = Picker::File(path.clone());
        dirty(&mut app);
        let _ = app.leave(Then::CloseTab);
        assert_eq!(app.dialog, Some(Dialog::Unsaved(Then::CloseTab)));
        assert_eq!(
            app.unsaved_question(Then::CloseTab).keep,
            Some("Kaydet ve kapat")
        );
        let task = app.update(Message::DialogSave);
        drive(&mut app, task);
        assert!(path.exists(), "saved");
        assert!(app.document.is_none(), "then closed");
        assert!(app.save_then.is_none());
        // The disk fails: the drawing stays open, unsaved, and the user is told.
        let path2 = dir.join("bozuk.kcad");
        let mut app = app_with_drawing();
        app.picker = Picker::File(path2.clone());
        dirty(&mut app);
        app.save_faults = Faults {
            fail: Some((Fault::Write, ErrorKind::StorageFull)),
            ..Faults::NONE
        };
        let _ = app.leave(Then::CloseTab);
        let task = app.update(Message::DialogSave);
        drive(&mut app, task);
        assert!(
            app.document.as_ref().is_some_and(|d| d.dirty()),
            "kept, unsaved"
        );
        assert!(app.save_then.is_none());
        assert!(
            last_said(&app).contains("Kaydedilmedi; çizim açık kaldı"),
            "{}",
            last_said(&app)
        );
        assert!(!path2.exists());
        // The file dialog closed without a place: the drawing stays.
        let mut app = app_with_drawing();
        app.picker = Picker::Dialog;
        dirty(&mut app);
        let _ = app.leave(Then::CloseTab);
        let _ = app.update(Message::DialogSave);
        assert!(app.save_then.is_some(), "waits for the file dialog");
        let _ = app.update(Message::Saving(Event::Picked(None)));
        assert!(app.document.as_ref().is_some_and(|d| d.dirty()), "kept");
        assert!(app.save_then.is_none() && app.dialog.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_app_saves_off_its_thread_and_a_failed_save_keeps_the_drawing_unsaved() {
        let dir = scratch("app-save");
        let path = dir.join("pafta.kcad");
        let mut app = app_with_drawing();
        app.picker = Picker::File(path.clone());
        let layer = app.document.as_ref().expect("a drawing").layers()[0]
            .id
            .clone();
        let _ = app.update(Message::LayerLocked(layer));
        assert!(app.document.as_ref().expect("a drawing").dirty());

        app.save_faults = Faults {
            fail: Some((Fault::Write, std::io::ErrorKind::StorageFull)),
            ..Faults::NONE
        };
        let task = app.update(Message::Run("file.save"));
        drive(&mut app, task);
        assert!(app.saving.is_none());
        assert!(app.document.as_ref().expect("a drawing").dirty());
        let said = last_said(&app);
        assert!(
            said.contains("diskte yer kalmadı") && said.ends_with("Çizim kaydedilmemiş sayılıyor."),
            "{said}"
        );
        assert!(!path.exists());
        assert!(names(&dir).is_empty());

        app.save_faults = Faults::NONE;
        let task = app.update(Message::Run("file.save"));
        drive(&mut app, task);
        let doc = app.document.as_ref().expect("a drawing");
        assert!(!doc.dirty(), "{}", last_said(&app));
        assert_eq!(doc.path.as_deref(), Some(path.as_path()));
        assert!(last_said(&app).starts_with("Kaydedildi:"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_command_save_left_by_the_focused_line_keeps_the_running_preview() {
        use iced::{
            Event, event,
            keyboard::{
                self, Key, Modifiers,
                key::{Code, Physical},
            },
        };
        let dir = scratch("command-line-save");
        for modifiers in [Modifiers::CTRL, Modifiers::LOGO] {
            let path = dir.join(if modifiers.logo() {
                "command.kcad"
            } else {
                "control.kcad"
            });
            let mut app = app_with_drawing();
            app.picker = Picker::File(path.clone());
            let layer = app.document.as_ref().expect("drawing").layers()[0]
                .id
                .clone();
            let _ = app.update(Message::LayerLocked(layer));
            let _ = app.run("tool.line");
            app.with_tool(|s, cx| {
                s.accept_point(kentos_interaction::Vec2::new(3., 5.), cx);
            });
            let before = app
                .document
                .as_ref()
                .expect("drawing")
                .model
                .to_snapshot_v2();
            app.command_input = "42".into();
            let _ = app.update(Message::CommandFocus(true));
            let message = crate::keys::key_event(
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: Key::Character("s".into()),
                    modified_key: Key::Character("s".into()),
                    physical_key: Physical::Code(Code::KeyS),
                    location: keyboard::Location::Standard,
                    modifiers,
                    text: Some("s".into()),
                    repeat: false,
                }),
                event::Status::Ignored,
                iced::window::Id::unique(),
            )
            .expect("host key");
            let task = app.update(message);
            drive(&mut app, task);
            assert_eq!(app.command_input, "42", "save is not a typed value");
            assert_eq!(app.session.tool_id(), "line");
            assert_eq!(
                app.session.point_count(),
                1,
                "save must not commit or cancel the draft"
            );
            let doc = app.document.as_ref().expect("drawing");
            assert!(!doc.dirty(), "{}", last_said(&app));
            assert_eq!(doc.model.to_snapshot_v2(), before);
            assert_eq!(
                crate::document::Document::read(&path)
                    .expect("saved drawing")
                    .model
                    .to_snapshot_v2(),
                before
            );
            assert!(last_said(&app).starts_with("Kaydedildi:"));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_stopped_save_says_so_and_the_drawing_stays_unsaved() {
        let dir = scratch("app-stop");
        let path = dir.join("pafta.kcad");
        let mut app = app_with_drawing();
        let layer = app.document.as_ref().expect("a drawing").layers()[0]
            .id
            .clone();
        let _ = app.update(Message::LayerLocked(layer));
        let task = app.start_saving(path.clone());
        let id = app.saving.as_ref().expect("saving").id;
        // Durdur, then the thread's answer: stopped before the rename.
        let _ = app.update(Message::Saving(Event::Stop));
        let _ = app.update(Message::Saving(Event::Done {
            id,
            result: Err(SaveError::Stopped),
        }));
        assert!(app.document.as_ref().expect("a drawing").dirty());
        assert!(
            last_said(&app).contains("kaydı durduruldu; dosyaya dokunulmadı"),
            "{}",
            last_said(&app)
        );
        // Whatever the thread itself answers later belongs to no save any more.
        drive(&mut app, task);
        assert!(app.document.as_ref().expect("a drawing").dirty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_window_closing_while_a_save_runs_waits_for_it() {
        let dir = scratch("close");
        let mut app = app_with_drawing();
        let task = app.start_saving(dir.join("pafta.kcad"));
        let _ = app.update(Message::CloseRequested(iced::window::Id::unique()));
        assert!(last_said(&app).contains("kayıt bitince pencereyi yeniden kapatın"));
        assert!(app.dialog.is_none());
        drive(&mut app, task);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
#[path = "project_name_tests.rs"]
mod project_name_tests;
