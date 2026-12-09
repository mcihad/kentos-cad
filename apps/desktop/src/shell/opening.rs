//! Opening a drawing on the desktop in stages, off the UI thread (TODOS.md
//! FILE-20, docs/adr/0030; CLAUDE.md §21.2).
//!
//! A thread of its own reads the file in chunks, checks its integrity,
//! learns the project (name, layers, objects) before its objects, reads the
//! objects and builds the document; each stage goes to a window over the
//! drawing, with Vazgeç. Nothing is drawn or edited meanwhile: the window is
//! modal and the app takes no command, key or click on the drawing until the
//! open ends (only Esc and Vazgeç; the view may still be moved). The drawing
//! on screen is replaced in one step, and only by a
//! document read and checked whole, only by the latest open, and only if the
//! drawing on screen did not change meanwhile. A stopped open returns
//! nothing; the file's bytes go as soon as they are read, so a large file is
//! not held twice.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use iced::futures::channel::mpsc;
use iced::widget::{button, column};
use iced::{Element, Task};
use kentos_commands::DocumentSnapshotV1;
use kentos_commands::{FileUnit, UnitDecision, UnitSource};
use kentos_kcad::{Code, Sniff, Step};
use kentos_ui::widget::select::{Choice, Select};
use kentos_ui::widget::{Dialog, progress};
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::document::Document;
use crate::viewport;
use kentos_interaction::Level;

/// A stage of an open.
#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    /// The file's bytes so far.
    File {
        done: u64,
        total: u64,
    },
    /// The integrity check (SHA-256): bytes so far.
    Checking {
        done: u64,
        total: u64,
    },
    /// The project, known before its objects.
    Project {
        name: String,
        layers: usize,
        objects: usize,
    },
    /// Objects read so far.
    Reading {
        done: usize,
        total: usize,
    },
    /// A project database's drawing is compared with the one the file names (docs/adr/9408): objects so far.
    Matching {
        done: u64,
        total: u64,
    },
    /// The document is being built and checked.
    Building,
    /// External CAD source: units and conversion/loss report, shown after opening; the report's rows kept for
    /// Açılış raporu (UR-014).
    Source(Vec<String>, Box<crate::open_report_window::OpenReport>),
    SourceUnit(UnitDecision, Option<[f64; 4]>),
}

/// The largest file an open reads (a KCAD v2 payload is at most 2³⁰ bytes):
/// a larger one is refused before memory is taken for it.
const LARGEST: u64 = (1 << 30) + (1 << 20);
/// Bytes read between two looks at the stop flag.
const CHUNK: u64 = 8 << 20;

fn read_bytes(
    path: &Path,
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
) -> Result<Option<Vec<u8>>, String> {
    let failed = |e: std::io::Error| format!("{} okunamadı: {e}.", path.display());
    let file = std::fs::File::open(path).map_err(failed)?;
    let total = file.metadata().map_err(failed)?.len();
    if total > LARGEST {
        return Err(format!(
            "{}: dosya {} MB; KentOS en çok {} MB'lık bir çizim dosyası açar. Dosya bozuk olabilir ya da başka bir türdendir.",
            path.display(),
            total / 1_000_000,
            LARGEST / 1_000_000
        ));
    }
    let mut data = Vec::with_capacity(total as usize);
    let mut file = file;
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let n = file
            .by_ref()
            .take(CHUNK)
            .read_to_end(&mut data)
            .map_err(failed)?;
        if n == 0 {
            break;
        }
        if data.len() as u64 > LARGEST {
            return Err(format!(
                "{}: dosya okunurken büyüdü; açılmadı.",
                path.display()
            ));
        }
        tell(Stage::File {
            done: data.len() as u64,
            total: total.max(data.len() as u64),
        });
    }
    Ok(Some(data))
}

/// Reads a `.kcad` file, v2 or v1, or a project database (`.kcdb`, docs/adr/9408), whatever its name says, in stages
/// told to `tell`; `stop` ends it (`Ok(None)`). Anything else is refused with the reason.
pub fn read(
    path: &Path,
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
) -> Result<Option<Document>, String> {
    read_source(path, stop, tell, None)
}

fn read_source(
    path: &Path,
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
    file_unit: Option<FileUnit>,
) -> Result<Option<Document>, String> {
    let at = |e: String| format!("{}: {e}", path.display());
    let Some(data) = read_bytes(path, stop, tell)? else {
        return Ok(None);
    };
    // A project database gives the `.kcad` bytes of its drawing, read below as a `.kcad`'s; another SQLite database
    // (a GeoPackage, another program's) is refused with what it is.
    let (data, from_database) = if matches!(
        kentos_kcdb::sniff(&data),
        kentos_kcdb::Sniff::Kcdb | kentos_kcdb::Sniff::GeoPackage | kentos_kcdb::Sniff::Sqlite
    ) {
        let kcad = match database_drawing(&data, stop, tell) {
            Ok(kcad) => kcad,
            Err(None) => return Ok(None),
            Err(Some(e)) => return Err(at(e)),
        };
        // The database's bytes go before the drawing is decoded: a large file is not held twice.
        drop(data);
        (kcad, true)
    } else {
        (data, false)
    };
    match kentos_kcad::sniff(&data) {
        Sniff::Kcad | Sniff::KcadDamaged => {
            let mut watch = |s: Step<'_>| {
                // A project database's drawing was read and checked from its tables: its `.kcad` bytes are only
                // decoded now, the stages already told.
                if from_database {
                    return !stop.load(Ordering::Relaxed);
                }
                match s {
                    Step::Checking { done, total } => tell(Stage::Checking { done, total }),
                    Step::Project {
                        name,
                        layers,
                        objects,
                    } => tell(Stage::Project {
                        name: name.to_owned(),
                        layers,
                        objects,
                    }),
                    Step::Reading { done, total } => tell(Stage::Reading { done, total }),
                    Step::Writing { .. } | Step::Verifying => {}
                }
                !stop.load(Ordering::Relaxed)
            };
            let snapshot = match kentos_kcad::decode_watched(&data, &mut watch) {
                Ok(snapshot) => snapshot,
                Err(e) if e.code == Code::Cancelled => return Ok(None),
                Err(e) => return Err(at(e.message)),
            };
            // The file's bytes go before the document is built: a large file is not held twice.
            drop(data);
            tell(Stage::Building);
            if stop.load(Ordering::Relaxed) {
                return Ok(None);
            }
            Document::from_v2(snapshot, Some(path.to_path_buf()))
                .map(Some)
                .map_err(at)
        }
        Sniff::Json => {
            tell(Stage::Building);
            let text = std::str::from_utf8(&data).map_err(|_| {
                at("metin UTF-8 değil; eski (v1) bir KentOS çizimi okunamadı.".to_owned())
            })?;
            let snapshot = DocumentSnapshotV1::from_json(text).map_err(at)?;
            drop(data);
            if stop.load(Ordering::Relaxed) {
                return Ok(None);
            }
            Document::new(snapshot, Some(path.to_path_buf()))
                .map(Some)
                .map_err(at)
        }
        Sniff::Empty => Err(at("dosya boş; içinde çizim yok.".to_owned())),
        Sniff::Foreign => {
            let Some(format) = kentos_native_application::cad_open::Format::of(path) else {
                return Err(at("Bu dosya açılabilir bir KCAD, DWG, DXF veya NCZ çizimi değil. Diğer veri türleri için İçe aktar kullanın.".into()));
            };
            let mut watch = kentos_formats::watch::Steps(|done, total| {
                tell(Stage::Reading {
                    done: done as usize,
                    total: total as usize,
                });
                !stop.load(Ordering::Relaxed)
            });
            let opened = match kentos_native_application::cad_open::read_in(
                path, &data, format, file_unit, &mut watch,
            ) {
                Ok(opened) => opened,
                Err(_) if stop.load(Ordering::Relaxed) => return Ok(None),
                Err(e) => return Err(at(e.message)),
            };
            if stop.load(Ordering::Relaxed) {
                return Ok(None);
            }
            let mut notes = vec![format!(
                "{} ayrı bir CAD çizimi olarak açıldı. Kaydet, KentOS (.kcad) dosyası oluşturur; kaynak dosya korunur.",
                path.display()
            )];
            if let Some(unit) = &opened.unit {
                let bounds = asks_unit(unit)
                    .then(|| {
                        kentos_native_application::sheets_fit::extent_of(
                            &opened.document,
                            opened.document.entities(),
                        )
                    })
                    .flatten();
                tell(Stage::SourceUnit(unit.clone(), bounds));
                notes.push(crate::exchange::drawing_import::unit_said(
                    unit,
                    opened.document.settings().unit(),
                ));
            }
            notes.extend(
                opened
                    .report
                    .notes
                    .iter()
                    .chain(&opened.report.skipped)
                    .map(|n| format!("{}: {}", n.what, n.reason)),
            );
            let file = path.file_name().map_or_else(
                || path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            );
            let report = crate::open_report_window::OpenReport::of(file, &opened.report);
            tell(Stage::Source(notes, Box::new(report)));
            Ok(Some(Document::of_model(opened.document)))
        }
    }
}

/// The `.kcad` bytes of a project database's drawing (docs/adr/9408): the project, then its objects read from the
/// tables, then compared with the drawing the file names (`Matching`). `Err(None)` when stopped, `Err(Some(why))` when
/// refused.
fn database_drawing(
    data: &[u8],
    stop: &AtomicBool,
    tell: &mut dyn FnMut(Stage),
) -> Result<Vec<u8>, Option<String>> {
    let mut watch = |s: Step<'_>| {
        match s {
            Step::Project {
                name,
                layers,
                objects,
            } => tell(Stage::Project {
                name: name.to_owned(),
                layers,
                objects,
            }),
            Step::Reading { done, total } => tell(Stage::Reading { done, total }),
            Step::Checking { done, total } => tell(Stage::Matching { done, total }),
            Step::Writing { .. } | Step::Verifying => {}
        }
        !stop.load(Ordering::Relaxed)
    };
    kentos_kcdb::to_kcad_watched(data, &mut watch)
        .map_err(|e| (e.code != kentos_kcdb::Code::Cancelled).then_some(e.message))
}

// ── The app's open ───────────────────────────────────────────────────────

/// What an open tells the app.
#[derive(Debug, Clone)]
pub enum Event {
    /// The open dialog answered: which file, or nothing (cancelled).
    Picked(Option<PathBuf>),
    /// Yeni sekmede aç's dialog answered (doc_tabs.rs).
    PickedTab(Option<PathBuf>),
    /// How far the open `id` is.
    Progress {
        id: u64,
        stage: Stage,
    },
    /// The open `id` ended: the drawing, the reason it could not be read, or
    /// nothing (it was stopped).
    Done {
        id: u64,
        result: Option<Result<Box<Document>, String>>,
    },
    /// Vazgeç, Esc, or a click beside the window.
    Cancel,
    SourceUnit(Option<FileUnit>),
    ConfirmUnit,
}

/// What an open puts on screen once it has read the file.
#[derive(Debug, Clone, PartialEq)]
pub enum Purpose {
    /// The file itself, as Aç opens it.
    File,
    /// A recovery copy of unsaved work (recovery.rs): unsaved, without a file.
    Recovery { id: String, name: String },
    /// The file in a tab of its own, the drawing on screen set aside in its tab (doc_tabs.rs, docs/adr/0351 §3).
    Tab,
}

/// A drawing an open has read whole, before it goes on screen: a module's
/// program may hold it for a question, or hand its file over (docs/adr/0801).
pub(crate) struct Opened {
    pub doc: Box<Document>,
    pub purpose: Purpose,
    /// What the open says of a DWG, DXF or NCZ source.
    pub notes: Vec<String>,
    /// Its rows for Açılış raporu (UR-014).
    pub report: Option<crate::open_report_window::OpenReport>,
    /// The file read.
    pub source: PathBuf,
    /// A DWG, DXF or NCZ opened as a CAD drawing of its own (ADR 0624), not a KentOS project.
    pub external: bool,
    /// A module's program asked its question before placing it: nothing is asked again.
    pub asked: bool,
}

impl std::fmt::Debug for Opened {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Opened")
            .field("name", &self.doc.name())
            .field("purpose", &self.purpose)
            .field("source", &self.source)
            .field("external", &self.external)
            .finish_non_exhaustive()
    }
}

/// An open under way.
pub struct Opening {
    pub id: u64,
    /// What is being opened, for the window and the messages.
    pub name: String,
    pub project: Option<String>,
    pub stage: String,
    pub fraction: f32,
    pub purpose: Purpose,
    started: Instant,
    /// The drawing on screen when the open began: which one, and its revision.
    was: Option<(u64, u64)>,
    stop: Arc<AtomicBool>,
    notes: Vec<String>,
    /// Açılış raporu's rows of a DWG, DXF or NCZ (UR-014).
    report: Option<crate::open_report_window::OpenReport>,
    source_path: PathBuf,
    unit: Option<UnitDecision>,
    unit_bounds: Option<[f64; 4]>,
    selected_unit: Option<FileUnit>,
    ready: Option<Box<Document>>,
    /// Why the file did not open, on screen until it is closed: said only in Geçmiş, a refused DWG left the user before
    /// an empty window wondering what had happened (12 November 2026).
    failed: Option<String>,
}

/// How long an open runs before its window shows (a quick open does not flash one).
const QUIET: Duration = Duration::from_millis(250);

fn next_id() -> u64 {
    static OPENS: AtomicU64 = AtomicU64::new(0);
    OPENS.fetch_add(1, Ordering::Relaxed) + 1
}

/// A stage in words, and how far the whole open is (0–1).
fn describe(stage: &Stage) -> (String, f32) {
    let part = |done: f64, total: f64| {
        if total > 0.0 {
            (done / total).min(1.0) as f32
        } else {
            1.0
        }
    };
    match stage {
        Stage::File { done, total } => (
            format!(
                "Dosya okunuyor: {} / {} MB",
                done / 1_000_000,
                total / 1_000_000
            ),
            0.15 * part(*done as f64, *total as f64),
        ),
        Stage::Checking { done, total } => (
            format!(
                "Dosya denetleniyor (bütünlük özeti): %{:.0}",
                100.0 * part(*done as f64, *total as f64)
            ),
            0.15 + 0.15 * part(*done as f64, *total as f64),
        ),
        Stage::Project { .. } => ("Nesneler okunuyor".to_owned(), 0.3),
        Stage::Reading { done, total } => (
            format!("Nesneler okunuyor: {done} / {total}"),
            0.3 + 0.55 * part(*done as f64, *total as f64),
        ),
        Stage::Matching { done, total } => (
            format!(
                "Çizim, dosyanın bütünlük özetiyle karşılaştırılıyor: %{:.0}",
                100.0 * part(*done as f64, *total as f64)
            ),
            0.85 + 0.05 * part(*done as f64, *total as f64),
        ),
        Stage::Building => ("Çizim kuruluyor ve denetleniyor".to_owned(), 0.9),
        Stage::Source(..) | Stage::SourceUnit(..) => ("CAD çizimi hazır".into(), 1.0),
    }
}

impl App {
    /// Starts opening `path` on a thread of its own; the window shows if it
    /// takes a moment. An open still running gives way to this one.
    pub fn start_opening(&mut self, path: PathBuf, purpose: Purpose) -> Task<Message> {
        self.start_opening_unit(path, purpose, None)
    }

    fn start_opening_unit(
        &mut self,
        path: PathBuf,
        purpose: Purpose,
        file_unit: Option<FileUnit>,
    ) -> Task<Message> {
        if let Some(earlier) = self.opening.take() {
            earlier.stop.store(true, Ordering::Relaxed);
        }
        // A GeoPackage opens as a project (docs/adr/9116): the one it keeps, or a new one of its tables.
        if file_unit.is_none() && kentos_native_application::project_store::is_geopackage(&path) {
            let purpose = match purpose {
                Purpose::Recovery { .. } => Purpose::File,
                other => other,
            };
            return self.open_geopackage(path, purpose, None);
        }
        let id = next_id();
        let stop = Arc::new(AtomicBool::new(false));
        let name = match &purpose {
            Purpose::File | Purpose::Tab => path.file_name().map_or_else(
                || path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            ),
            Purpose::Recovery { name, .. } => format!("“{name}” kurtarma kopyası"),
        };
        self.opening = Some(Opening {
            id,
            name,
            project: None,
            stage: "Dosya okunuyor".to_owned(),
            fraction: 0.0,
            purpose,
            started: Instant::now(),
            was: self
                .document
                .as_ref()
                .map(|d| (d.session, d.model.revision())),
            stop: stop.clone(),
            notes: Vec::new(),
            report: None,
            source_path: path.clone(),
            unit: None,
            unit_bounds: None,
            selected_unit: None,
            ready: None,
            failed: None,
        });
        iced_runtime::task::blocking(move |mut out: mpsc::Sender<Message>| {
            let mut last = Instant::now();
            let mut tell = |stage: Stage| {
                let project = matches!(
                    stage,
                    Stage::Project { .. } | Stage::Source(..) | Stage::SourceUnit(..)
                );
                let message = Message::Opening(Event::Progress { id, stage });
                if project {
                    // The project is told once: it waits for its turn.
                    let _ = iced::futures::executor::block_on(iced::futures::SinkExt::send(
                        &mut out, message,
                    ));
                } else if last.elapsed() >= Duration::from_millis(50) {
                    // Progress a few times a second at most, never waiting for the window.
                    last = Instant::now();
                    let _ = out.try_send(message);
                }
            };
            let result = match read_source(&path, &stop, &mut tell, file_unit) {
                Ok(Some(doc)) => Some(Ok(Box::new(doc))),
                Ok(None) => None,
                Err(e) => Some(Err(e)),
            };
            // What the reading freed (the file's objects before they were the document's) given back to the system
            // before the app takes the drawing (plan/render.md RM-19): this thread's arena kept it, and the first
            // frame's build came on top of it (a city plan's NCZ, opened by the test app: 2 772 MB at the peak before,
            // 1 996 MB after).
            crate::give_back::now();
            let _ = iced::futures::executor::block_on(iced::futures::SinkExt::send(
                &mut out,
                Message::Opening(Event::Done { id, result }),
            ));
        })
    }

    /// An open's messages.
    pub(crate) fn opening_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::SourceUnit(unit) => {
                if let Some(o) = self.opening.as_mut().filter(|o| o.ready.is_some()) {
                    o.selected_unit = unit;
                }
            }
            Event::ConfirmUnit => {
                let Some(o) = self
                    .opening
                    .as_ref()
                    .filter(|o| o.ready.is_some() && o.selected_unit.is_some())
                else {
                    return Task::none();
                };
                if self
                    .document
                    .as_ref()
                    .map(|d| (d.session, d.model.revision()))
                    != o.was
                {
                    self.opening = None;
                    self.warn("Birim seçimi sırasında açık çizim değişti; dosyayı yeniden açın.");
                    return Task::none();
                }
                // The unit the drawing was read in, confirmed: the one the file declares, or metres read from where its
                // numbers lie or from its letters' height (docs/adr/9210, 9213). It opens as it is, not read again.
                let as_read = o.unit.as_ref().and_then(|u| match u.source {
                    UnitSource::Declared => u.declared,
                    UnitSource::Grid | UnitSource::TextHeight => Some(FileUnit::M.code()),
                    _ => None,
                });
                let (path, purpose, selected) =
                    (o.source_path.clone(), o.purpose.clone(), o.selected_unit);
                if as_read.is_some()
                    && as_read == selected.map(FileUnit::code)
                    && let Some(mut o) = self.opening.take()
                    && let Some(doc) = o.ready.take()
                {
                    let opened = Opened {
                        doc,
                        purpose: o.purpose,
                        external: !o.notes.is_empty(),
                        notes: o.notes,
                        report: o.report,
                        source: o.source_path,
                        asked: false,
                    };
                    return self.opened_in_program(opened);
                }
                return self.start_opening_unit(path, purpose, selected);
            }
            // A file already open (on screen or in a tab) is shown, not opened twice: two copies saved over each other
            // lost the first one's work without a word.
            Event::Picked(Some(path)) | Event::PickedTab(Some(path))
                if self.show_open_file(&path) => {}
            // Aç replaces the drawing on screen: asked about now that a file was chosen (docs/adr/9347); Vazgeç leaves
            // it as it was.
            Event::Picked(Some(path)) => {
                self.open_after_leave = Some(path);
                return self.leave(crate::app::Then::Open);
            }
            Event::PickedTab(Some(path)) => return self.start_opening(path, Purpose::Tab),
            Event::Picked(None) | Event::PickedTab(None) => {}
            Event::Progress { id, stage } => {
                if let Some(o) = self.opening.as_mut().filter(|o| o.id == id) {
                    if let Stage::SourceUnit(unit, bounds) = &stage {
                        o.unit_bounds = *bounds;
                        o.unit = Some(unit.clone());
                    }
                    if let Stage::Source(notes, report) = &stage {
                        o.notes = notes.clone();
                        o.report = Some((**report).clone());
                    }
                    if let Stage::Project {
                        name,
                        layers,
                        objects,
                    } = &stage
                    {
                        o.project = Some(format!("“{name}”: {objects} nesne, {layers} üst katman"));
                    }
                    (o.stage, o.fraction) = describe(&stage);
                }
            }
            Event::Cancel => {
                if let Some(o) = self.opening.take() {
                    if o.failed.is_some() {
                        return Task::none();
                    }
                    o.stop.store(true, Ordering::Relaxed);
                    self.output(format!(
                        "{} açılışı durduruldu; ekrandaki çizim olduğu gibi duruyor.",
                        quoted(&o.name)
                    ));
                }
            }
            Event::Done { id, result } => {
                // A stopped or overtaken open: whatever it read is dropped here.
                let Some(mut o) = self.opening.take_if(|o| o.id == id) else {
                    return Task::none();
                };
                match result {
                    None => {}
                    Some(Err(error)) => {
                        self.say(Level::Error, error.clone());
                        o.failed = Some(error);
                        self.opening = Some(o);
                    }
                    Some(Ok(doc)) => {
                        let now = self
                            .document
                            .as_ref()
                            .map(|d| (d.session, d.model.revision()));
                        if now != o.was {
                            self.warn(format!(
                                "{} açılmadı: açılış sürerken ekrandaki çizim değişti ya da başka bir çizim açıldı; o çizim olduğu gibi duruyor. Dosyayı yeniden açın.",
                                quoted(&o.name)
                            ));
                            return Task::none();
                        }
                        if o.unit.as_ref().is_some_and(asks_unit) {
                            // An imperial unit the file declares is offered as the choice (ADR 8053); numbers in the
                            // survey grid, its metres (docs/adr/9210).
                            o.selected_unit = o.unit.as_ref().and_then(|u| match u.source {
                                UnitSource::Grid | UnitSource::TextHeight => Some(FileUnit::M),
                                _ if !u.assumed => u.declared.and_then(FileUnit::of_code),
                                _ => None,
                            });
                            o.ready = Some(doc);
                            self.opening = Some(o);
                            return Task::none();
                        }
                        let opened = Opened {
                            doc,
                            purpose: o.purpose,
                            external: !o.notes.is_empty(),
                            notes: o.notes,
                            report: o.report,
                            source: o.source_path,
                            asked: false,
                        };
                        // A module's program places what is its own and hands over the rest (docs/adr/0801).
                        return self.opened_in_program(opened);
                    }
                }
            }
        }
        Task::none()
    }

    /// A drawing read whole goes on screen: in its own tab for Yeni sekmede aç, as
    /// unsaved work for a recovery copy; a file goes first in the recent files,
    /// and a project not asked its type or its CAD work is asked it
    /// (docs/adr/0165 §1, 0801).
    pub(crate) fn place_opened(&mut self, opened: Opened) -> Task<Message> {
        let Opened {
            mut doc,
            purpose,
            notes,
            report,
            source,
            external,
            asked,
        } = opened;
        if purpose == Purpose::Tab && !self.park_active() {
            return Task::none();
        }
        if let Purpose::Recovery { id, name } = &purpose {
            // Unsaved work, not a file: Save asks where; no file is written over by itself.
            doc.path = None;
            doc.legacy = false;
            doc.model.mark_unsaved();
            let task = self.update(Message::Opened(Some(Ok(doc))));
            self.recovered(id, name);
            if !asked {
                self.ask_project_type();
                self.ask_cad_work();
            }
            return task;
        }
        let task = self.update(Message::Opened(Some(Ok(doc))));
        if external {
            let module = self.document_module();
            self.recent.add_in(
                &source,
                "CAD çizimi — kaynak korunur, KCAD olarak kaydedilir".into(),
                module,
            );
        }
        for note in notes {
            self.output(note);
        }
        // Açılış raporu (UR-014): kept with the drawing; up by itself when something was left out or changed.
        if let (Some(report), Some(session)) = (report, self.document.as_ref().map(|d| d.session)) {
            let lossy = report.lossy();
            self.open_reports.insert(session, report);
            if lossy && self.dialog.is_none() {
                self.show(&crate::open_report_window::WINDOW);
            }
        }
        // A project without a type is asked it (docs/adr/0165 §1), a CAD drawing without a work its work (docs/adr/0801);
        // a DWG, DXF or NCZ is not asked, being no KentOS project.
        if !asked {
            self.ask_project_type();
            if !external {
                self.ask_cad_work();
            }
        }
        task
    }

    /// While an open runs the app takes no command: Esc stops the open, the
    /// window's own buttons work; everything else waits (the drawing is about
    /// to be replaced). None: the message goes on as usual.
    pub(crate) fn while_opening(&mut self, message: &Message) -> Option<Task<Message>> {
        // A cloud project being opened holds the app the same way (cloud/opening.rs).
        if self.opening.is_none() && self.cloud.opening.is_none() {
            return None;
        }
        match message {
            Message::Key(press) => {
                if press.named() == Some(iced::keyboard::key::Named::Escape) {
                    return Some(if self.opening.is_some() {
                        self.opening_event(Event::Cancel)
                    } else {
                        self.cloud_event(crate::cloud::Event::OpenCancel)
                    });
                }
                Some(Task::none())
            }
            // A secondary window's key waits too; Esc there does not stop the open (windows/routing.rs).
            Message::Windows(crate::windows::Event::Key(..)) => Some(Task::none()),
            // A click on the drawing is a tool's point; moving the view is not an edit.
            Message::Run(_)
            | Message::RunKept(_)
            | Message::CommandSubmitted
            | Message::CommandRun(_)
            | Message::PromptOption(_)
            | Message::LayerVisible(_)
            | Message::LayerLocked(_)
            | Message::LayerPlot(_)
            | Message::LayerFrozen(_)
            | Message::Settings(_)
            | Message::Viewport(viewport::Event::Pressed(_) | viewport::Event::RightClick(_)) => {
                Some(Task::none())
            }
            _ => None,
        }
    }

    /// The open's window, once the open takes a moment.
    pub(crate) fn opening_view(&self) -> Option<Element<'_, Message>> {
        let o = self.opening.as_ref()?;
        if let Some(failed) = &o.failed {
            let close = button(label::body("Tamam"))
                .on_press(Message::Opening(Event::Cancel))
                .padding(kentos_ui::theme::metrics::action())
                .style(style::button::primary);
            return Some(
                Dialog::new("Çizim açılamadı")
                    .push(
                        column![
                            label::body(o.name.clone()),
                            // The reason, without the file's path the message begins with: the name is above.
                            label::body(
                                failed
                                    .strip_prefix(&format!("{}: ", o.source_path.display()))
                                    .unwrap_or(failed)
                                    .to_owned()
                            ),
                            label::muted(
                                "Açık çizim olduğu gibi duruyor. Bu ileti Geçmiş'te de kalır."
                            ),
                        ]
                        .spacing(12),
                    )
                    .action(close)
                    .width(540.0)
                    .modal(Message::Opening(Event::Cancel)),
            );
        }
        if let Some(doc) = &o.ready {
            let choices = std::iter::once(Choice::new("Dosyanın birimini seçin"))
                .chain(FileUnit::ALL.iter().map(|u| Choice::new(u.mark())));
            let selected = o
                .selected_unit
                .and_then(|u| FileUnit::ALL.iter().position(|x| *x == u))
                .map_or(0, |i| i + 1);
            let select = Select::new(choices, Some(selected), |i| {
                Message::Opening(Event::SourceUnit(
                    i.checked_sub(1).and_then(|k| FileUnit::ALL.get(k).copied()),
                ))
            })
            .searchable(false);
            let factor = o
                .selected_unit
                .and_then(|u| kentos_commands::units::insunits(u.code()))
                .map(|(s, _)| s.factor());
            let preview = match (factor, o.unit_bounds, o.unit.as_ref()) {
                (Some(f), Some(b), Some(unit)) => format!(
                    "Bu seçimle yaklaşık model boyutu: {:.4} × {:.4} m. 1 dosya birimi = {:.8} m. {} nesne, {} blok.",
                    (b[2] - b[0]) * f / unit.factor,
                    (b[3] - b[1]) * f / unit.factor,
                    f,
                    doc.model.len(),
                    doc.model.blocks().len()
                ),
                _ => "Model boyutunu görmek için kaynak dosyanın birimini seçin.".into(),
            };
            let mut confirm = button(label::body("Bu birimle aç"))
                .padding(kentos_ui::theme::metrics::action())
                .style(style::button::primary);
            if factor.is_some() {
                confirm = confirm.on_press(Message::Opening(Event::ConfirmUnit));
            }
            // An imperial unit the file declares is said with its name; numbers in the survey grid, why metres are
            // offered (docs/adr/9210); a file that declares none, so.
            let said = match o.unit.as_ref() {
                Some(u) if u.source == UnitSource::Grid => {
                    let declared = u
                        .declared
                        .and_then(kentos_commands::units::insunits)
                        .map_or_else(|| "bildirmiyor".to_owned(), |(_, name)| format!("{name} olarak bildiriyor"));
                    format!(
                        "Dosya uzunluk birimini {declared} ama koordinatları ülkenin ölçme ızgarasında: değerler büyük olasılıkla metre. Metre önerildi; çizimin gerçek birimini seçin."
                    )
                }
                // Letters under a millimetre in the unit declared or assumed, a plan's as metres (docs/adr/9213).
                Some(u) if u.source == UnitSource::TextHeight => {
                    let declared = u
                        .declared
                        .and_then(kentos_commands::units::insunits)
                        .map_or_else(|| "bildirmiyor".to_owned(), |(_, name)| format!("{name} olarak bildiriyor"));
                    format!(
                        "Dosya uzunluk birimini {declared} ama yazıları o birimde milimetreden küçük, metre okununca bir planın yazısı boyunda: değerler büyük olasılıkla metre. Metre önerildi; çizimin gerçek birimini seçin."
                    )
                }
                Some(u) if !u.assumed => format!(
                    "Dosya uzunluk birimini {} olarak bildiriyor. Türkiye'deki projelerde inç ve ft çoğunlukla bir şablondan kalır; çizimin gerçek birimini seçin.",
                    u.name
                ),
                _ => "Dosya güvenilir bir uzunluk birimi bildirmiyor. Gerçek ölçüyü bilmeden birim tahmini yapılmaz.".to_owned(),
            };
            return Some(Dialog::new("Çizimin birimini doğrula")
                .push(column![label::body(o.name.clone()), label::body(said), select,
                    label::body(preview), label::muted("Seçim kaynak sayılarını yorumlar; pafta ölçeği ve yakınlaştırma değildir. Açık çizim ve kaynak dosya değişmez. Birimi bilmiyorsanız Vazgeç ile çıkıp bilinen bir ölçüyle İçe aktar kullanın.")].spacing(12))
                .action(button(label::body("Vazgeç")).on_press(Message::Opening(Event::Cancel)).padding(kentos_ui::theme::metrics::action()).style(style::button::secondary))
                .action(confirm).width(540.0).modal(Message::Opening(Event::Cancel)));
        }
        if o.started.elapsed() < QUIET {
            return None;
        }
        let stop = button(label::body("Vazgeç"))
            .on_press(Message::Opening(Event::Cancel))
            .padding(kentos_ui::theme::metrics::action())
            .style(style::button::secondary);
        let body = column![
            label::body(o.name.clone()),
            label::muted(o.project.clone().unwrap_or_default()),
            progress::bar(Some(o.fraction)),
            label::caption(o.stage.clone()),
            label::muted(
                "Açık çizim, yenisi bütünüyle okunup denetlenene kadar olduğu gibi kalır; Vazgeç ona dokunmaz."
            ),
        ]
        .spacing(10);
        Some(
            Dialog::new("Çizim açılıyor")
                .push(body)
                .action(stop)
                .width(460.0)
                .modal(Message::Opening(Event::Cancel)),
        )
    }
}

/// Whether an open asks the file's unit: one the file does not declare (the numbers kept, docs/adr/0726 §2), or an
/// imperial one it declares, read from it, not chosen: in Türkiye's projects mostly a template's left over (a real
/// project read as inches, 12 November 2026; the owner's choice, ADR 8053).
fn asks_unit(u: &UnitDecision) -> bool {
    // Metres read from where the numbers lie, whatever the file said (docs/adr/9210): asked, metres offered.
    u.assumed
        || matches!(u.source, UnitSource::Grid | UnitSource::TextHeight)
        || (u.source == UnitSource::Declared
            && u.declared.and_then(FileUnit::of_code).is_some_and(|f| {
                matches!(
                    f,
                    FileUnit::In | FileUnit::Ft | FileUnit::Yd | FileUnit::Mi | FileUnit::UsFt
                )
            }))
}

/// A name in quotes, unless it is quoted already.
fn quoted(name: &str) -> String {
    if name.starts_with('“') {
        name.to_owned()
    } else {
        format!("“{name}”")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files_testing::{app_with_drawing, drive, last_said, saved, scratch};

    /// A file that declares an imperial unit is asked its unit, with that unit offered (ADR 8053): confirmed, the
    /// drawing read in it opens as it is; another chosen, the file is read again in that one.
    #[test]
    fn an_imperial_unit_the_file_declares_is_asked_with_its_own_offered() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/formats/v1/dxf-units/inches.dxf");
        let mut app = app_with_drawing();
        let task = app.start_opening(path.clone(), Purpose::File);
        drive(&mut app, task);
        let open = app.opening.as_ref().expect("held for its unit");
        assert!(open.ready.is_some());
        assert_eq!(
            open.selected_unit,
            Some(FileUnit::In),
            "the file's own offered"
        );
        assert!(app.opening_view().is_some(), "Çizimin birimini doğrula");
        let task = app.opening_event(Event::ConfirmUnit);
        drive(&mut app, task);
        assert!(app.opening.is_none(), "opened as it was read");
        assert_eq!(
            app.document.as_ref().unwrap().settings().unit(),
            kentos_commands::DrawingUnit::In
        );
        let task = app.start_opening(path, Purpose::File);
        drive(&mut app, task);
        let task = app.opening_event(Event::SourceUnit(Some(FileUnit::Cm)));
        drive(&mut app, task);
        let task = app.opening_event(Event::ConfirmUnit);
        drive(&mut app, task);
        assert!(
            app.opening.is_none(),
            "read again in centimetres, not asked again"
        );
        assert_eq!(
            app.document.as_ref().unwrap().settings().unit(),
            kentos_commands::DrawingUnit::Cm
        );
    }

    /// A survey drawing that declares millimetres (a template's) is asked with metres offered and opens in them as it
    /// was read once they are confirmed (docs/adr/9210; the Suşehri DXF opened 12 m wide).
    #[test]
    fn a_survey_grid_drawing_is_asked_with_metres_offered() {
        let dxf = "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n\
                   0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n10\n422000\n20\n4449000\n11\n422010\n21\n4449000\n\
                   0\nENDSEC\n0\nEOF\n";
        let path = std::env::temp_dir().join(format!("kentos-izgara-{}.dxf", std::process::id()));
        std::fs::write(&path, dxf).expect("writes");
        let mut app = app_with_drawing();
        let task = app.start_opening(path.clone(), Purpose::File);
        drive(&mut app, task);
        let open = app.opening.as_ref().expect("held for its unit");
        assert_eq!(
            open.selected_unit,
            Some(FileUnit::M),
            "the grid's metres offered"
        );
        assert!(app.opening_view().is_some(), "Çizimin birimini doğrula");
        let task = app.opening_event(Event::ConfirmUnit);
        drive(&mut app, task);
        assert!(app.opening.is_none(), "opened as it was read");
        let doc = app.document.as_ref().expect("opened");
        assert_eq!(doc.settings().unit(), kentos_commands::DrawingUnit::M);
        let line = doc
            .model
            .entities()
            .find_map(|e| {
                if let kentos_commands::Entity::Line(l) = e {
                    Some(l.clone())
                } else {
                    None
                }
            })
            .expect("the line");
        assert!(
            (line.a.x - 422_000.0).abs() < 1e-6 && (line.b.x - line.a.x - 10.0).abs() < 1e-9,
            "{line:?}"
        );
        let _ = std::fs::remove_file(&path);
    }

    /// A plan drawn in metres in a template that declares millimetres (docs/adr/9213): its letters 0.1 mm high as
    /// declared. Asked with metres offered; confirmed, it opens as read, 12.5 m long, not 12.5 mm.
    #[test]
    fn a_plan_whose_letters_are_under_a_millimetre_is_asked_with_metres_offered() {
        let texts: String = (0..4)
            .map(|i| {
                format!(
                    "0\nTEXT\n8\n0\n10\n{}\n20\n1\n40\n0.1\n1\nOda {i}\n",
                    f64::from(i) * 3.0
                )
            })
            .collect();
        let dxf = format!(
            "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\n\
             ENTITIES\n0\nLINE\n8\n0\n10\n0\n20\n0\n11\n12.5\n21\n0\n{texts}0\nENDSEC\n0\nEOF\n"
        );
        let path =
            std::env::temp_dir().join(format!("kentos-yazi-boyu-{}.dxf", std::process::id()));
        std::fs::write(&path, dxf).expect("writes");
        let mut app = app_with_drawing();
        let task = app.start_opening(path.clone(), Purpose::File);
        drive(&mut app, task);
        let open = app.opening.as_ref().expect("held for its unit");
        assert_eq!(
            open.selected_unit,
            Some(FileUnit::M),
            "the letters' metres offered"
        );
        assert!(app.opening_view().is_some(), "Çizimin birimini doğrula");
        let task = app.opening_event(Event::ConfirmUnit);
        drive(&mut app, task);
        assert!(app.opening.is_none(), "opened as it was read");
        let doc = app.document.as_ref().expect("opened");
        assert_eq!(doc.settings().unit(), kentos_commands::DrawingUnit::M);
        let line = doc
            .model
            .entities()
            .find_map(|e| {
                if let kentos_commands::Entity::Line(l) = e {
                    Some(l.clone())
                } else {
                    None
                }
            })
            .expect("the line");
        assert!((line.b.x - line.a.x - 12.5).abs() < 1e-9, "{line:?}");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_unitless_source_waits_for_an_explicit_unit_and_cancel_keeps_the_open_drawing() {
        let mut app = app_with_drawing();
        let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/formats/v1/dxf-units/unitless.dxf");
        let task = app.start_opening(path.clone(), Purpose::File);
        drive(&mut app, task);
        let open = app.opening.as_ref().expect("held for source unit");
        assert!(open.ready.is_some());
        assert!(open.selected_unit.is_none());
        assert!(
            app.opening_view().is_some(),
            "decision and dimensions preview are visible"
        );
        let task = app.opening_event(Event::ConfirmUnit);
        drive(&mut app, task);
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
        let task = app.opening_event(Event::Cancel);
        drive(&mut app, task);
        assert!(app.opening.is_none());
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
        let task = app.start_opening(path, Purpose::File);
        drive(&mut app, task);
        let task = app.opening_event(Event::SourceUnit(Some(FileUnit::Cm)));
        drive(&mut app, task);
        let task = app.opening_event(Event::ConfirmUnit);
        drive(&mut app, task);
        assert!(app.opening.is_none());
        let doc = app.document.as_ref().unwrap();
        assert_eq!(doc.settings().unit(), kentos_commands::DrawingUnit::Cm);
        assert!(
            doc.model
                .entities()
                .any(|e| matches!(e, kentos_commands::Entity::Line(l) if l.b.x-l.a.x == 40.))
        );
        assert!(doc.path.is_none());
    }

    #[test]
    fn external_cad_opens_from_the_open_command_without_a_project() {
        // A block that inserts a dynamic block's anonymous one, BYBLOCK and own colours in it, saves too (docs/adr/8053
        // §12: Kaydet refused it).
        for file in [
            "dxf-units/mm.dxf",
            "dwg/mm.dwg",
            "ncz/01-her-tur.ncz",
            "dxf-import/nested-anonymous-looks.dxf",
        ] {
            let dir = scratch("external-cad");
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/formats/v1")
                .join(file);
            let original = std::fs::read(&path).expect("source");
            let mut app = app_with_drawing();
            app.document = None;
            app.picker = crate::app::Picker::File(path.clone());
            let task = app.run("file.open");
            drive(&mut app, task);
            let doc = app.document.as_ref().expect("opened without New project");
            assert_eq!(
                doc.settings().workspace,
                Some(kentos_commands::Workspace::Cad)
            );
            assert!(doc.path.is_none());
            assert!(doc.model.is_dirty());
            assert!(doc.entity_count() > 0);
            app.picker = crate::app::Picker::File(dir.join("kayit.kcad"));
            let task = app.run("file.save");
            drive(&mut app, task);
            let back = Document::read(&dir.join("kayit.kcad")).expect("native reopen");
            assert_eq!(
                back.model.to_snapshot_v2(),
                app.document.as_ref().expect("open").model.to_snapshot_v2()
            );
            assert_eq!(std::fs::read(&path).expect("original"), original);
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    #[ignore = "local user CAD files; run explicitly with KENTOS_CAD_OPEN_SAMPLES"]
    fn local_cad_files_open_save_and_reopen_without_changing_the_sources() {
        let folder = std::env::var("KENTOS_CAD_OPEN_SAMPLES").expect("sample folder");
        let dir = scratch("real-cad-open");
        for path in std::fs::read_dir(folder)
            .expect("folder")
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| kentos_native_application::cad_open::Format::of(p).is_some())
        {
            let before = std::fs::read(&path).expect("source");
            let doc = Document::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let unit = doc.settings().unit();
            let objects = doc.entity_count();
            let saved = dir
                .join(path.file_name().expect("name"))
                .with_extension("kcad");
            kentos_headless::files::write(&doc.model, &saved).expect("native save");
            let back = Document::read(&saved).expect("reopen");
            assert_eq!(back.model.to_snapshot_v2(), doc.model.to_snapshot_v2());
            assert_eq!(std::fs::read(&path).expect("source unchanged"), before);
            println!(
                "{}: {objects} nesne, birim {} — aç/kaydet/yeniden aç geçti",
                path.display(),
                unit.mark()
            );
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    /// What a stage is called in the tests.
    fn kind(s: &Stage) -> &'static str {
        match s {
            Stage::File { .. } => "file",
            Stage::Checking { .. } => "checking",
            Stage::Project { .. } => "project",
            Stage::Reading { .. } => "reading",
            Stage::Matching { .. } => "matching",
            Stage::Building => "building",
            Stage::Source(..) | Stage::SourceUnit(..) => "source",
        }
    }

    #[test]
    fn a_file_is_read_in_stages_the_project_before_its_objects() {
        let dir = scratch("stages");
        let path = saved(&dir, "büyük.kcad", 5000);
        let mut seen: Vec<Stage> = Vec::new();
        let doc = read(&path, &AtomicBool::new(false), &mut |s| seen.push(s))
            .expect("reads")
            .expect("not stopped");
        assert_eq!(doc.entity_count(), 5013);
        let mut kinds: Vec<&str> = seen.iter().map(kind).collect();
        kinds.dedup();
        assert_eq!(
            kinds,
            ["file", "checking", "project", "reading", "building"]
        );
        assert!(seen.contains(&Stage::Project {
            name: "Örnek pafta.kcad".into(),
            layers: 2,
            objects: 5013
        }));
        let reads = seen.iter().filter(|s| kind(s) == "reading").count();
        assert!(reads >= 3, "{reads} reports while reading 5013 objects");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_read_stopped_at_any_stage_gives_nothing() {
        let dir = scratch("stopped");
        let path = saved(&dir, "büyük.kcad", 5000);
        for at in ["file", "checking", "project", "reading", "building"] {
            let stop = AtomicBool::new(false);
            let got = read(&path, &stop, &mut |s| {
                if kind(&s) == at {
                    stop.store(true, Ordering::Relaxed);
                }
            });
            assert!(
                matches!(got, Ok(None)),
                "{at}: {:?}",
                got.map(|d| d.map(|d| d.entity_count()))
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A project database (docs/adr/9408) is read in stages of its own: the project and its objects from its tables, its
    /// drawing matched with the one the file names, then built; the drawing its `.kcad` would give.
    #[test]
    fn a_project_database_is_read_from_its_tables_and_matched_before_it_is_built() {
        let dir = scratch("database-stages");
        let path = saved(&dir, "büyük.kcdb", 5000);
        assert_eq!(
            kentos_kcdb::sniff(&std::fs::read(&path).expect("written")),
            kentos_kcdb::Sniff::Kcdb
        );
        let mut seen: Vec<Stage> = Vec::new();
        let doc = read(&path, &AtomicBool::new(false), &mut |s| seen.push(s))
            .expect("reads")
            .expect("not stopped");
        assert_eq!(doc.entity_count(), 5013);
        let mut kinds: Vec<&str> = seen.iter().map(kind).collect();
        kinds.dedup();
        assert_eq!(
            kinds,
            ["file", "project", "reading", "matching", "building"]
        );
        assert!(seen.contains(&Stage::Project {
            name: "Örnek pafta.kcad".into(),
            layers: 2,
            objects: 5013
        }));
        let matched = seen.iter().filter(|s| kind(s) == "matching").count();
        assert!(
            matched >= 3,
            "{matched} reports while matching 5013 objects"
        );
        let kcad = saved(&dir, "büyük.kcad", 5000);
        let same = read(&kcad, &AtomicBool::new(false), &mut |_| {})
            .expect("reads")
            .expect("not stopped");
        assert_eq!(
            serde_json::to_value(doc.model.to_snapshot_v2()).expect("json"),
            serde_json::to_value(same.model.to_snapshot_v2()).expect("json")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_project_database_read_stopped_at_any_stage_gives_nothing() {
        let dir = scratch("database-stopped");
        let path = saved(&dir, "büyük.kcdb", 5000);
        for at in ["file", "project", "reading", "matching", "building"] {
            let stop = AtomicBool::new(false);
            let got = read(&path, &stop, &mut |s| {
                if kind(&s) == at {
                    stop.store(true, Ordering::Relaxed);
                }
            });
            assert!(
                matches!(got, Ok(None)),
                "{at}: {:?}",
                got.map(|d| d.map(|d| d.entity_count()))
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Another program's SQLite database is refused with what it is, not read as a damaged `.kcad`.
    #[test]
    fn another_programs_database_is_refused_with_what_it_is() {
        let dir = scratch("database-foreign");
        let path = dir.join("notlar.kcdb");
        rusqlite::Connection::open(&path)
            .expect("opens")
            .execute_batch("CREATE TABLE notlar (metin TEXT);")
            .expect("a database");
        let Err(why) = read(&path, &AtomicBool::new(false), &mut |_| {}) else {
            panic!("another program's database is refused");
        };
        assert!(why.contains("KentOS proje veritabanı değil"), "{why}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_open_replaces_the_drawing_once_off_the_ui_thread() {
        let dir = scratch("open");
        let path = saved(&dir, "pafta.kcad", 3000);
        let mut app = app_with_drawing();
        let before = app.document.as_ref().expect("a drawing").session;
        let _ = app.update(Message::Run("tool.polygon"));
        let task = app.start_opening(path.clone(), Purpose::File);
        assert!(app.opening.is_some());
        // Commands and clicks on the drawing wait while it runs; the drawing on screen is still the old one.
        let _ = app.update(Message::Run("layer.showAll"));
        let _ = app.update(Message::Viewport(viewport::Event::Pressed(
            iced::Point::new(10.0, 10.0),
        )));
        assert_eq!(app.session.point_count(), 0);
        assert_eq!(app.document.as_ref().expect("a drawing").session, before);
        drive(&mut app, task);
        let doc = app.document.as_ref().expect("a drawing");
        assert_ne!(doc.session, before);
        assert_eq!(doc.entity_count(), 3013);
        assert_eq!(doc.path.as_deref(), Some(path.as_path()));
        assert!(!doc.dirty());
        assert!(app.opening.is_none());
        assert!(
            last_said(&app).contains("açıldı: 3013 nesne"),
            "{}",
            last_said(&app)
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn vazgec_or_esc_stops_it_and_the_drawing_stays() {
        let dir = scratch("cancel");
        let path = saved(&dir, "pafta.kcad", 3000);
        for how in ["button", "esc"] {
            let mut app = app_with_drawing();
            let before = app.document.as_ref().expect("a drawing").session;
            let task = app.start_opening(path.clone(), Purpose::File);
            let _ = if how == "esc" {
                app.update(Message::Key(crate::keys::KeyPress {
                    key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                    physical: iced::keyboard::key::Physical::Code(
                        iced::keyboard::key::Code::Escape,
                    ),
                    modifiers: iced::keyboard::Modifiers::empty(),
                    text: None,
                    repeat: false,
                }))
            } else {
                app.update(Message::Opening(Event::Cancel))
            };
            assert!(app.opening.is_none(), "{how}");
            assert!(
                last_said(&app).contains("açılışı durduruldu; ekrandaki çizim olduğu gibi duruyor"),
                "{how}"
            );
            // The thread's answer comes to no open: whatever it read is dropped.
            drive(&mut app, task);
            assert_eq!(
                app.document.as_ref().expect("a drawing").session,
                before,
                "{how}"
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_later_open_overtakes_an_earlier_one() {
        let dir = scratch("overtaken");
        let first = saved(&dir, "birinci.kcad", 10);
        let second = saved(&dir, "ikinci.kcad", 20);
        let mut app = app_with_drawing();
        let early = app.start_opening(first.clone(), Purpose::File);
        let late = app.start_opening(second.clone(), Purpose::File);
        // The later one ends first; the earlier one's answer, coming after, is dropped.
        drive(&mut app, late);
        drive(&mut app, early);
        let doc = app.document.as_ref().expect("a drawing");
        assert_eq!(doc.path.as_deref(), Some(second.as_path()));
        assert_eq!(doc.entity_count(), 33);

        // The earlier one's answer comes first, while the later one still runs: it is dropped
        // and the later one goes on to open.
        let mut app = app_with_drawing();
        let early = app.start_opening(first, Purpose::File);
        let late = app.start_opening(second.clone(), Purpose::File);
        drive(&mut app, early);
        assert!(app.opening.is_some(), "the later open still runs");
        drive(&mut app, late);
        let doc = app.document.as_ref().expect("a drawing");
        assert_eq!(doc.path.as_deref(), Some(second.as_path()));
        assert_eq!(doc.entity_count(), 33);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_open_gives_way_when_the_drawing_on_screen_changed_meanwhile() {
        let dir = scratch("changed");
        let path = saved(&dir, "pafta.kcad", 10);
        let mut app = app_with_drawing();
        let task = app.start_opening(path, Purpose::File);
        // Changed by something that is not a command (a layer toggle straight on the document).
        let layer = app.document.as_ref().expect("a drawing").layers()[0]
            .id
            .clone();
        app.document
            .as_mut()
            .expect("a drawing")
            .model
            .toggle_layer_locked(&layer);
        let before = app.document.as_ref().expect("a drawing").session;
        drive(&mut app, task);
        assert_eq!(app.document.as_ref().expect("a drawing").session, before);
        assert!(
            last_said(&app).contains("açılış sürerken ekrandaki çizim değişti"),
            "{}",
            last_said(&app)
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_broken_file_never_becomes_the_drawing() {
        let dir = scratch("broken");
        let path = saved(&dir, "pafta.kcad", 10);
        let mut bytes = std::fs::read(&path).expect("written");
        let at = bytes.len() / 2;
        bytes[at] ^= 0x40;
        std::fs::write(&path, &bytes).expect("damaged");
        let mut app = app_with_drawing();
        let before = app.document.as_ref().expect("a drawing").session;
        let task = app.start_opening(path, Purpose::File);
        drive(&mut app, task);
        assert_eq!(app.document.as_ref().expect("a drawing").session, before);
        assert!(last_said(&app).contains("SHA-256"), "{}", last_said(&app));
        // Said in Geçmiş and on screen until it is closed: a refused DWG used to leave nothing to see.
        let failed = app
            .opening
            .as_ref()
            .and_then(|o| o.failed.clone())
            .expect("on screen");
        assert!(failed.contains("SHA-256"), "{failed}");
        assert!(app.opening_view().is_some(), "Çizim açılamadı");
        let said = last_said(&app);
        let _ = app.opening_event(Event::Cancel);
        assert!(app.opening.is_none(), "Tamam closes it");
        assert_eq!(last_said(&app), said, "nothing was stopped");
        assert_eq!(app.document.as_ref().expect("a drawing").session, before);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
