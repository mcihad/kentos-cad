//! Saving a drawing on the desktop (docs/adr/0025,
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
use kentos_domain::file_base::FileBase;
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
    /// A DWG or DXF is made of the drawing and read back: thousandths.
    Drawing { done: u64, total: u64 },
    /// The bytes go to the temporary file.
    Writing { done: u64, total: u64 },
    /// The file is flushed to the disk and read back.
    Checking,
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
            Stage::Drawing { done, total } => (
                "CAD dosyası hazırlanıyor ve geri okunuyor".to_owned(),
                0.4 + 0.2 * part(*done as f64, *total as f64) as f32,
            ),
            Stage::Writing { done, total } => (
                format!(
                    "Dosyaya yazılıyor: {} / {} MB",
                    done / 1_000_000,
                    total / 1_000_000
                ),
                0.6 + 0.3 * part(*done as f64, *total as f64) as f32,
            ),
            Stage::Checking => ("Diskteki dosya denetleniyor".to_owned(), 0.95),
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

/// The KentOS document the file keeps, read back to the same drawing before
/// it is used (`encode_verified`), telling `tell` its stages; `stop` ends it.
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

/// Writes a drawing of its own (a selection) as the DWG or DXF `path` names, as [`write_cad`] writes the open one.
pub fn write_watched(
    snapshot: &DocumentSnapshotV2,
    path: &Path,
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
    faults: &Faults,
) -> Result<(), SaveError> {
    let model =
        kentos_domain::Document::from_snapshot_v2(snapshot.clone()).map_err(SaveError::Failed)?;
    write_kept(
        &model,
        &mut |tell| encode_watched(snapshot, stop, tell),
        path,
        stop,
        tell,
        faults,
    )
    .map(|_| ())
}

/// What a save wrote.
#[derive(Debug, Clone)]
pub struct Saved {
    /// What other programs do not see of the drawing, by kind.
    pub unseen: Vec<String>,
    /// What is said in whole sentences: the files that went beside the drawing (its pictures, its shape files), and
    /// that the file was written anew.
    pub beside: Vec<String>,
    /// The file the drawing stands on now (docs/adr/9510).
    pub base: Option<Arc<FileBase>>,
}

/// Writes the drawing as a DWG or DXF that keeps its KentOS document (docs/adr/9501), read back before it is a file;
/// the file it replaces stays beside it as `.bak`. Another program's drawing is replaced only by the drawing opened
/// from it: what KentOS does not read of any other would be lost.
pub fn write_cad(
    model: &kentos_domain::Document,
    head: &DocumentSnapshotV2,
    objects: &[Arc<kentos_commands::Entity>],
    path: &Path,
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
    faults: &Faults,
) -> Result<Saved, SaveError> {
    write_kept(
        model,
        &mut |tell| encode_shared(head, objects, stop, tell),
        path,
        stop,
        tell,
        faults,
    )
}

/// Makes the KentOS document's bytes, telling its stages.
type Encode<'a> = &'a mut dyn FnMut(&mut dyn FnMut(Stage)) -> Result<Vec<u8>, SaveError>;

/// [`write_cad`] of the document `encode` makes.
fn write_kept(
    model: &kentos_domain::Document,
    encode: Encode<'_>,
    path: &Path,
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
    faults: &Faults,
) -> Result<Saved, SaveError> {
    let Some(file) = kentos_headless::cad_save::CadFile::for_drawing(model, path) else {
        return Err(SaveError::Failed(
            kentos_headless::cad_save::NOT_SAVED.to_owned(),
        ));
    };
    if let Some(why) = kentos_headless::cad_save::not_replaced(model, path) {
        return Err(SaveError::Failed(why));
    }
    let kept = encode(tell)?;
    let mut watch = kentos_formats::watch::Steps(|done, total| {
        tell(Stage::Drawing { done, total });
        !stop.load(Ordering::Relaxed)
    });
    let made = kentos_headless::cad_save::make_in(model, kept, file, path.parent(), &mut watch)
        .map_err(|e| {
            if stop.load(Ordering::Relaxed) {
                SaveError::Stopped
            } else {
                SaveError::Failed(e.message)
            }
        })?;
    kentos_headless::cad_save::keep_backup(path).map_err(|e| {
        SaveError::Failed(format!(
            "{} kopyası (.bak) alınamadı: {}",
            path.display(),
            disk_failure(path, &e)
        ))
    })?;
    // A stop inside the write is told apart from a failure: the shape files' writer knows only words.
    let mut ended = Ok(());
    let left = kentos_headless::cad_save::with_shapes(model, path, || {
        ended = write_bytes(&made.bytes, path, stop, tell, faults);
        match &ended {
            Ok(()) => Ok(()),
            Err(SaveError::Stopped) => Err(String::new()),
            Err(SaveError::Failed(why)) => Err(why.clone()),
        }
    })
    .map_err(|why| match ended {
        Err(e) => e,
        Ok(()) => SaveError::Failed(why),
    })?;
    let mut unseen: Vec<String> = Vec::new();
    let report = &made.report;
    let written = report.notes.iter().chain(&report.skipped).cloned();
    let (beside, left): (Vec<_>, Vec<_>) = written.chain(left).partition(|i| {
        i.severity == Some(kentos_commands::ReportSeverity::Info)
            || i.what == kentos_headless::cad_save::REWRITTEN
    });
    for item in &left {
        if !unseen.contains(&item.what) {
            unseen.push(item.what.clone());
        }
    }
    Ok(Saved {
        unseen,
        beside: beside
            .iter()
            .map(|i| format!("{} ({}). {}", i.what, i.count, i.reason))
            .collect(),
        base: made.base,
    })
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
    /// How far the save `id` is.
    Progress { id: u64, stage: Stage },
    /// The save `id` ended.
    Done {
        id: u64,
        result: Result<Saved, SaveError>,
    },
    /// Durdur in the save's panel.
    Stop,
}

/// Where a save goes.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// A DWG or DXF on this computer.
    File(PathBuf),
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
    started: Instant,
    stop: Arc<AtomicBool>,
    /// The folders the drawing's linked pictures were moved between for this save; a save that does not happen moves
    /// them back.
    moved: Option<(PathBuf, PathBuf)>,
}

impl Saving {
    /// What is being saved, as the messages name it.
    pub fn name(&self) -> String {
        match &self.target {
            Target::File(path) => path.display().to_string(),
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
        if kentos_headless::cad_save::CadFile::of(&path).is_none() {
            self.error(kentos_headless::cad_save::NOT_SAVED);
            self.save_then_dropped();
            return Task::none();
        }
        self.start_save(Target::File(path))
    }

    /// Starts a save to `target`.
    pub(crate) fn start_save(&mut self, target: Target) -> Task<Message> {
        if self.saving.is_some() {
            self.warn("Bir kayıt sürüyor; bitince yeniden kaydedin.");
            self.save_then_dropped();
            return Task::none();
        }
        // Over the file of a drawing open in another tab: refused, both files and both tabs kept (UR2-056).
        let Target::File(path) = &target;
        if let Some((name, file)) = self.open_in_another_tab(path) {
            self.warn(format!(
                "“{name}” başka bir sekmede açık ({}); bu çizim onun dosyasının üstüne yazılmadı. Başka bir ad seçin ya da o sekmeye geçip orada kaydedin.",
                file.display()
            ));
            self.save_then_dropped();
            return Task::none();
        }
        // Over the CAD file it was opened from without being its own: what was not taken from it would go.
        let source = self.document.as_ref().and_then(|d| d.source.as_deref());
        if let Some(why) = source.and_then(|s| kentos_headless::cad_save::over_source(path, s)) {
            self.warn(why);
            self.save_then_dropped();
            return Task::none();
        }
        // The symbols of Kitaplığım the drawing uses go into the file with it (docs/adr/9317).
        self.take_along_styles();
        let Some(doc) = &self.document else {
            return Task::none();
        };
        // Over its own file, which changed since it was read or written: refused, the other work kept.
        if doc.path.as_deref() == Some(path.as_path())
            && let Some(why) = doc.changed_on_disk()
        {
            self.warn(why);
            self.save_then_dropped();
            return Task::none();
        }
        // A project still called by a new project's name takes its file's (docs/adr/9138): the title, the inspector,
        // the recent projects and the opening's words then say one name.
        if doc.name() == kentos_project::new_project::NEW_PROJECT_NAME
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
        // Farklı kaydet into another folder: the linked pictures stay found (docs/adr/9510).
        let moved = self.document.as_ref().and_then(|d| {
            let own = d.path.as_deref().or(d.source.as_deref())?.parent()?;
            Some((own.to_path_buf(), path.parent()?.to_path_buf()))
        });
        let moved = moved.filter(|(from, to)| {
            let model = self.document.as_mut().map(|d| &mut d.model);
            model.is_some_and(|m| kentos_native_application::links::follow(m, from, to) > 0)
        });
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let model = doc.model.clone();
        let (id, session, revision) = (next_id(), doc.session, doc.model.revision());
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
            started: Instant::now(),
            stop: stop.clone(),
            moved,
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
            crate::active_level::with_level_state(&mut snapshot.settings, &level.0, level.1);
            // External references get their path from the file's folder (docs/adr/0348).
            let Target::File(path) = &target;
            kentos_native_application::xrefs::with_relative(&mut snapshot.blocks, path);
            let result = write_cad(&model, &snapshot, &objects, path, &stop, &mut tell, &faults);
            let done = Event::Done { id, result };
            let _ = iced::futures::executor::block_on(iced::futures::SinkExt::send(
                &mut out,
                Message::Saving(done),
            ));
        })
    }

    /// The drawing a save was of, wherever its tab is now.
    fn saved_doc(&mut self, session: u64) -> Option<&mut crate::document::Document> {
        match &mut self.document {
            Some(doc) if doc.session == session => Some(doc),
            _ => self.doc_tabs.find_mut(session),
        }
    }

    /// Says what other CAD programs do not see of a drawing saved as DWG or DXF and which files went beside it: once for
    /// a file, and again when that changes, so an ordinary save stays one line.
    fn say_unseen(&mut self, session: u64, path: &Path, unseen: Vec<String>, beside: Vec<String>) {
        let Some(doc) = self.saved_doc(session) else {
            return;
        };
        let said: Vec<String> = unseen.iter().chain(&beside).cloned().collect();
        if doc.unseen == said && doc.path.as_deref() == Some(path) {
            return;
        }
        doc.unseen = said;
        for line in beside {
            self.output(line);
        }
        if !unseen.is_empty() {
            self.output(format!(
                "Öbür CAD programları bu dosyada şunları eksik ya da farklı görür: {}. KentOS dosyayı bütün verisiyle açar.",
                unseen.join(", ")
            ));
        }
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
            Event::Progress { id, stage } => {
                if let Some(s) = self.saving.as_mut().filter(|s| s.id == id) {
                    (s.stage, s.fraction) = stage.describe();
                }
            }
            Event::Stop => {
                if let Some(s) = self.saving.as_mut() {
                    s.stop.store(true, Ordering::Relaxed);
                    s.stage = "Durduruluyor…".to_owned();
                }
            }
            Event::Done { id, result } => {
                let Some(s) = self.saving.take_if(|s| s.id == id) else {
                    return Task::none();
                };
                let name = s.name();
                if let (Err(_), Some((from, to))) = (&result, &s.moved)
                    && let Some(doc) = self.saved_doc(s.session)
                {
                    kentos_native_application::links::follow(&mut doc.model, to, from);
                }
                let task = match result {
                    Ok(saved) => match s.target {
                        Target::File(path) => {
                            if let Some(doc) = self.saved_doc(s.session) {
                                doc.model.set_file_base(saved.base);
                            }
                            self.say_unseen(s.session, &path, saved.unseen, saved.beside);
                            self.update(Message::Saved(Some(Ok(Written {
                                session: s.session,
                                path,
                                revision: s.revision,
                            }))))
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
            Target::File(path) => path.file_name().map_or_else(
                || path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            ),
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
        let path = dir.join("pafta.dxf");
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
            // The copy kept before the write (.bak) is the same good file.
            assert_eq!(names(&dir), ["pafta.dxf", "pafta.dxf.bak"], "{fault:?}");
            assert!(std::fs::read(dir.join("pafta.dxf.bak")).expect("the copy") == good);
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
        assert_eq!(names(&dir), ["pafta.dxf", "pafta.dxf.bak"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_save_stopped_at_any_stage_before_the_rename_leaves_the_previous_file() {
        let dir = scratch("stop");
        let path = dir.join("pafta.dxf");
        // Large enough to be written in more than one batch of objects.
        let snapshot = drawing(20_000).model.to_snapshot_v2();
        crate::document::write(&drawing(0).model.to_snapshot_v2(), &path).expect("a previous file");
        let before = std::fs::read(&path).expect("written");
        for stage in ["encoding", "verifying", "drawing", "writing", "checking"] {
            let stop = AtomicBool::new(false);
            let mut tell = |s: Stage| {
                let now = match s {
                    Stage::Encoding { .. } => "encoding",
                    Stage::Verifying => "verifying",
                    Stage::Drawing { .. } => "drawing",
                    Stage::Writing { .. } => "writing",
                    Stage::Checking => "checking",
                };
                if now == stage {
                    stop.store(true, Ordering::Relaxed);
                }
            };
            let result = write_watched(&snapshot, &path, &stop, &mut tell, &Faults::NONE);
            assert_eq!(result, Err(SaveError::Stopped), "{stage}");
            assert!(std::fs::read(&path).expect("there") == before, "{stage}");
            // Stopped before its bytes were made: not even a copy of the previous file is taken.
            let left: &[&str] = match stage {
                "writing" | "checking" => &["pafta.dxf", "pafta.dxf.bak"],
                _ => &["pafta.dxf"],
            };
            assert_eq!(names(&dir), left, "{stage}");
        }
        let _ = std::fs::remove_dir_all(&dir);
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
        let path = dir.join("pafta.dxf");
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
        let path2 = dir.join("bozuk.dxf");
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
        let path = dir.join("pafta.dxf");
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
                "command.dxf"
            } else {
                "control.dxf"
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
        let path = dir.join("pafta.dxf");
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
        let task = app.start_saving(dir.join("pafta.dxf"));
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
