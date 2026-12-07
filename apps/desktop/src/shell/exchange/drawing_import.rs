//! DXF ve NCZ içe aktar.
//!
//! The shared reader reads the whole file once on a thread of its own and
//! says how far it is (the window's bar), and Vazgeç stops it: a DXF with its
//! blocks kept as definitions its inserts place, or opened into their objects
//! when Blokları patlat is chosen (docs/adr/0144 §5; changing it reads the
//! file again), and object coordinate systems applied; an NCZ with its
//! version 8 smart objects drawn as their symbols and its declared coordinate
//! system (docs/adr/0138). The window shows the source's layers with their
//! object counts and where each goes (a project layer with the same name, or
//! a new layer in a group named after the file), the report, and the
//! coordinate system question.
//!
//! A DXF's unit is decided by one rule and can be chosen (docs/adr/0257 §1,
//! §4): the window says what the file declares and how its numbers are
//! taken, “Dosyanın birimi” reads it again in another unit.
//!
//! Everything chosen goes in as one undo step, the block definitions with
//! it, each under a name the drawing does not have yet (“Kapı (2)”). A DXF
//! goes in by `file.import.dxf` with the file the window read
//! (`file_import::execute_read`), so the journal names the command as a
//! script's would. A small file goes in at once;
//! a large one a slice of time at a time, one slice per frame
//! (`apply::Progressive`): the window closes, the drawing fills in as the
//! objects arrive, a panel counts them and Durdur takes everything back.
//! Meanwhile the drawing takes no edit (`while_importing`); the view moves.
//!
//! Objects with Zs moved into the project's system go by the heights' rule
//! (docs/adr/9407 decision 32): when the move asks, the window says the
//! question and offers what the Zs are (Nesnelerin kotları) and the answer
//! (Z'ler: Çevrilsin, Bırakılsın); İçe aktar then moves them so.

#[path = "drawing_import_loss.rs"]
mod loss;
#[path = "drawing_import_scale.rs"]
mod scale;

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use iced::futures::channel::mpsc;
use iced::widget::{Column, column, container, row};
use iced::{Bottom, Center, Element, Fill, Length, Right, Task};
use kentos_commands::blocks::import_names;
use kentos_commands::{
    ClosedPolylines, CommandResult, CommandWarning, DrawingUnit, FileUnit, HeightReference,
    ImportDxf, ImportLayer, ImportResult, LayerStyle, NczReadOptions, ReportItem, UnitDecision,
    UnitSource, ZMove,
};
use kentos_domain::Slot;
use kentos_formats::import;
use kentos_formats::watch::{STOPPED, Steps};
use kentos_interaction::{Format, Level};
use kentos_native_application::file_import::{self, CadFormat, ReadDxf};
use kentos_native_application::{ExecutionContext, zoning_signs, zoning_signs_bind};
use kentos_ui::label;
use kentos_ui::widget::progress::{self, Task as Job, TaskList};
use kentos_ui::widget::select::{Choice, Select};
use kentos_ui::widget::table::{Column as TableColumn, Row as TableRow, Table};
use kentos_ui::widget::tree_view::{Check, check_box};
use kentos_ui::widget::{Dialog, overlay, swatch};

use super::apply::{self, ImportPlan, LayerTarget, Progressive, Styles, layer_named};
use super::words::{self, Kind as Line};
use super::zs;
use super::{Event as Exchange, Kind, Picked, Window, message};
use crate::app::{App, Message};
use crate::crs::{CrsQuestion, Statement, grouped};
use crate::view::hex_color;

/// Reads told apart: a late answer to an older read is dropped.
static READS: AtomicU64 = AtomicU64::new(0);

/// Objects that go in at once; a larger import goes in a frame at a time.
pub(crate) const AT_ONCE: usize = 20_000;
/// Time a frame gives the import on the UI thread: a third of what the
/// frame took apart from it (drawing what came in so far is the most of it,
/// and grows as the drawing fills), between these two. A cheap frame keeps
/// the window at its rate; an expensive one writes more, so fewer frames
/// draw the growing drawing again.
const SLICE_LEAST: Duration = Duration::from_millis(10);
const SLICE_MOST: Duration = Duration::from_millis(50);
/// Least time between two progress messages of a read.
const PROGRESS_EVERY: Duration = Duration::from_millis(50);

/// Blokları patlat: the choice that opens the inserts into their objects.
const EXPLODE: &str = "Blokları patlat";
const EXPLODE_HINT: &str = "Kapalıyken bloklar çizime blok tanımı olarak girer, yerleştirmeleri blok kalır; açıkken yerlerine içlerindeki nesneler alınır. Değiştirince dosya yeniden okunur.";
/// Renamed blocks named in a line, at most.
const RENAMES_SHOWN: usize = 5;
/// Dosyanın birimi (docs/adr/0257 §4).
const FILE_UNIT: &str = "Dosyanın birimi";
/// What the file's closed polylines become (docs/adr/0258 §1).
const CLOSED: &str = "Kapalı çoklu çizgiler";
const CLOSED_HINT: &str = "Alan: kapalı çoklu çizgi kapalı alan olur (parsel, yapı). Kapalı çizgi: çizgi olarak kalır, genişliğiyle. KentOS'un kapalı çizgi diye yazdığı her zaman çizgidir. Değiştirince dosya yeniden okunur.";

/// A choice of the closed polylines as the list says it.
fn closed_label(c: ClosedPolylines) -> &'static str {
    match c {
        ClosedPolylines::Area => "Alan",
        ClosedPolylines::Line => "Kapalı çizgi",
    }
}

/// A file unit as the list says it.
fn unit_label(u: FileUnit) -> &'static str {
    match u {
        FileUnit::Mm => "Milimetre (mm)",
        FileUnit::Cm => "Santimetre (cm)",
        FileUnit::Dm => "Desimetre (dm)",
        FileUnit::M => "Metre (m)",
        FileUnit::Km => "Kilometre (km)",
        FileUnit::In => "İnç (in)",
        FileUnit::Ft => "Fit (ft)",
        FileUnit::Yd => "Yarda (yd)",
        FileUnit::Mi => "Mil (mi)",
        FileUnit::UsFt => "ABD ölçme fiti (ft)",
    }
}

/// A factor as the window writes it: at most seven decimals, a comma.
fn factor_text(f: f64) -> String {
    kentos_num::text::comma_trimmed(f, 7)
}

/// What the window says of the unit the values were read in (docs/adr/0257
/// §4): what the file declares, and how its numbers go into the drawing's
/// unit (`drawing`; metres with a coordinate system).
pub(crate) fn unit_said(d: &UnitDecision, drawing: DrawingUnit) -> String {
    let declared = d.declared.map(|code| {
        kentos_commands::units::insunits(code).map_or_else(
            || format!("tanınmayan bir birim kodu ({code})"),
            |(_, name)| format!("{name} ($INSUNITS {code})"),
        )
    });
    let first = match (d.source, &declared) {
        (UnitSource::Chosen, Some(declared)) => {
            format!(
                "Dosya {declared} bildiriyor; değerler seçilen birimde, {} okunur.",
                d.name
            )
        }
        (UnitSource::Chosen, None) => {
            format!(
                "Dosya birim bildirmiyor; değerler seçilen birimde, {} okunur.",
                d.name
            )
        }
        (UnitSource::Declared, Some(declared)) => format!("Dosya {declared} bildiriyor."),
        // docs/adr/9210: the numbers lie in the national survey grid.
        (UnitSource::Grid, Some(declared)) => format!(
            "Dosya {declared} bildiriyor ama koordinatları ülkenin ölçme ızgarasında; değerler metre okundu. Birimi biliyorsanız seçin."
        ),
        (UnitSource::Grid, None) => {
            "Dosya birim bildirmiyor; koordinatları ülkenin ölçme ızgarasında olduğu için değerler metre okundu. Birimi biliyorsanız seçin."
                .to_owned()
        }
        // docs/adr/9213: the letters are a plan's as metres.
        (UnitSource::TextHeight, Some(declared)) => format!(
            "Dosya {declared} bildiriyor ama yazıları o birimde milimetreden küçük; değerler metre okundu. Birimi biliyorsanız seçin."
        ),
        (UnitSource::TextHeight, None) => {
            "Dosya birim bildirmiyor; yazıları metre okununca bir planın yazısı boyunda olduğu için değerler metre okundu. Birimi biliyorsanız seçin."
                .to_owned()
        }
        (UnitSource::Metres, Some(declared)) if d.assumed => format!(
            "Dosya {declared} bildiriyor; değerler ölçeklenmeden metre sayıldı. Birimi biliyorsanız seçin."
        ),
        (UnitSource::Metres, Some(declared)) if d.declared != Some(6) => format!(
            "Dosya {declared} bildiriyor; koordinat sistemli proje dosyayı metre okur, değerler ölçeklenmedi. Ölçeklemek için dosyanın birimini seçin."
        ),
        (UnitSource::Metres, Some(declared)) => format!("Dosya {declared} bildiriyor."),
        (UnitSource::Metres, None) => {
            "Dosya birim bildirmiyor; değerler metre sayıldı. Birimi biliyorsanız seçin.".to_owned()
        }
        (_, Some(declared)) => format!(
            "Dosya {declared} bildiriyor; değerler ölçeklenmeden çizimin biriminde ({}) sayıldı. Birimi biliyorsanız seçin.",
            drawing.mark()
        ),
        (_, None) => format!(
            "Dosya birim bildirmiyor; değerler ölçeklenmeden çizimin biriminde ({}) sayıldı. Birimi biliyorsanız seçin.",
            drawing.mark()
        ),
    };
    let to_drawing = d.factor * drawing.per_metre();
    let second = if (to_drawing - 1.0).abs() <= 1e-12 {
        "Sayılar aynen alınır.".to_owned()
    } else {
        format!(
            "Sayılar ×{} ile çizimin birimine ({}) çevrilir.",
            factor_text(to_drawing),
            drawing.mark()
        )
    };
    format!("{first} {second}")
}

/// The file's format: what it is read with and what the window says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Dxf,
    Dwg,
    Ncz,
}

impl Source {
    fn cad(self) -> Option<CadFormat> {
        match self {
            Self::Dxf => Some(CadFormat::Dxf),
            Self::Dwg => Some(CadFormat::Dwg),
            Self::Ncz => None,
        }
    }
    fn title(self) -> &'static str {
        match self {
            Source::Dxf => "DXF içe aktar",
            Source::Dwg => "DWG içe aktar",
            Source::Ncz => "NCZ içe aktar",
        }
    }

    fn column(self) -> &'static str {
        match self {
            Source::Dxf => "DXF katmanı",
            Source::Dwg => "DWG katmanı",
            Source::Ncz => "NCZ katmanı",
        }
    }

    /// The undo step's first word (“DXF: plan.dxf”).
    fn prefix(self) -> &'static str {
        match self {
            Source::Dxf => "DXF",
            Source::Dwg => "DWG",
            Source::Ncz => "NCZ",
        }
    }

    fn kind(self) -> Kind {
        match self {
            Source::Dxf => Kind::Dxf,
            Source::Dwg => Kind::Dwg,
            Source::Ncz => Kind::Ncz,
        }
    }
}

#[derive(Debug, Clone)]
pub struct State {
    source: Source,
    file: Picked,
    read: u64,
    /// The read under way: how far (0..1), and the flag that stops it.
    reading: Option<(f32, Arc<AtomicBool>)>,
    pub(super) result: Option<Arc<ImportResult>>,
    failed: Option<String>,
    /// The first object with a number that is not finite: nothing is imported.
    unusable: Option<String>,
    /// Source layer names left out by the user.
    excluded: BTreeSet<String>,
    /// Blokları patlat (a DXF's): its inserts opened into their objects.
    explode: bool,
    /// The unit chosen for a DXF's values (docs/adr/0257 §4); none: the rule's.
    file_unit: Option<FileUnit>,
    scale_reference: Option<kentos_commands::CadImportScale>,
    reference_source: String,
    reference_real: String,
    reference_pending: bool,
    /// What a DXF's closed polylines become (docs/adr/0258 §1); none: the project type's.
    closed: Option<ClosedPolylines>,
    crs: CrsQuestion,
    /// What the objects' Zs are and the answer for them, once the move asks (docs/adr/9407 decision 32).
    zs: zs::Answers,
    /// The move's question of the Zs, as the window says it: Nesnelerin kotları and Z'ler are offered with it.
    pub(super) asked: Option<String>,
    /// What the footer says, and whether it is an error.
    status: Option<(bool, String)>,
}

impl State {
    /// A refusal of the command as the window says it: the Zs' question with the choices that answer it, another
    /// refusal in the footer.
    fn refused(&mut self, code: &str, message: &str) {
        if zs::asks(code) {
            self.asked = Some(zs::words(message));
            self.status = None;
        } else {
            self.status = Some((true, zs::words(message)));
        }
    }

    /// The Zs' answers for the move into the project's system, `moves` when it is made.
    fn z_answers(&self, moves: bool) -> (Option<HeightReference>, Option<ZMove>) {
        if moves {
            (self.zs.heights.clone(), self.zs.z)
        } else {
            (None, None)
        }
    }

    /// What the file read to, once read.
    #[cfg(test)]
    pub(crate) fn read_result(&self) -> Option<&ImportResult> {
        self.result.as_deref()
    }

    /// Asks the read under way to stop (the window closes, or another file is picked).
    pub(super) fn stop_reading(&self) {
        if let Some((_, stop)) = &self.reading {
            stop.store(true, Ordering::Relaxed);
        }
    }
}

#[derive(Debug, Clone)]
pub enum Event {
    /// How far the read is.
    Progress {
        read: u64,
        share: f32,
    },
    Read {
        read: u64,
        result: Result<Arc<ImportResult>, String>,
        unusable: Option<String>,
    },
    Toggle(String),
    ToggleAll,
    /// Blokları patlat on or off: the file is read again.
    Explode,
    /// Dosyanın birimi chosen (none: the rule's): the file is read again.
    FileUnit(Option<FileUnit>),
    ReferenceSource(String),
    ReferenceReal(String),
    ReferenceApply,
    /// Kapalı çoklu çizgiler chosen (none: the project type's): the file is read again.
    Closed(Option<ClosedPolylines>),
    /// The n-th of Nesnelerin kotları's choices.
    Heights(usize),
    /// Z'ler's answer.
    Z(ZMove),
    Crs(u32),
    /// “Projenin sistemine çevir” ticked or not (GIS-052): the command moves the coordinates.
    Convert(bool),
    Another,
    /// İçe aktar: what the read takes only approximately is not accepted by it (docs/adr/0588).
    Run,
    /// Kabul et ve içe aktar: the import with the report's approximations accepted (docs/adr/9405).
    AcceptAndRun,
    /// Vazgeç: a read under way stops, and the window closes.
    Cancel,
    /// A frame: the next objects go in.
    Frame,
    /// Durdur while the objects go in: everything the import made is taken back.
    Stop,
}

fn event(e: Event) -> Message {
    message(Exchange::DrawingImport(e))
}

/// What an import made besides its objects: the new layers, the block
/// definitions and the names changed on the way (as the file says, as it went in).
struct Made<'a> {
    layers: &'a [String],
    blocks: usize,
    renamed: &'a [(String, String)],
    /// The text and dimension styles added to the project (docs/adr/0183 §7).
    styles: (usize, usize),
}

/// “; 2 yazı stili ve 1 ölçü stili projeye eklendi” (docs/adr/0183 §7), nothing for none.
fn styles_added((text, dimension): (usize, usize)) -> String {
    let parts: Vec<String> = [(text, "yazı stili"), (dimension, "ölçü stili")]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, what)| format!("{n} {what}"))
        .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!("; {} projeye eklendi", parts.join(" ve "))
    }
}

/// ““KAPI” → “KAPI (2)”, “Rögar” → “Rögar (2)” ve 3 tane daha”.
fn renames(list: &[(String, String)]) -> String {
    let shown: Vec<String> = list
        .iter()
        .take(RENAMES_SHOWN)
        .map(|(was, now)| format!("“{was}” → “{now}”"))
        .collect();
    let more = list.len().saturating_sub(RENAMES_SHOWN);
    if more > 0 {
        format!("{} ve {more} tane daha", shown.join(", "))
    } else {
        shown.join(", ")
    }
}

/// An import going into the drawing a frame at a time (`App::importing`).
#[derive(Debug)]
pub struct Importing {
    name: String,
    layers: usize,
    work: Progressive,
    skipped: Vec<ReportItem>,
    /// A DXF's command, what it said and the revision before it: the
    /// journal's row once every object is in (docs/adr/0257 §4).
    command: Option<(ImportDxf, Vec<CommandWarning>, u64, CadFormat)>,
    /// When the last slice ended: the frame's own time is what passed since.
    last: Option<Instant>,
}

/// Where a source layer's objects go: the project layer of the same name
/// (and whether it is locked), or a new one.
struct Target {
    existing: Option<String>,
    locked: bool,
}

impl App {
    fn target(&self, layer: &ImportLayer) -> Target {
        let Some(doc) = &self.document else {
            return Target {
                existing: None,
                locked: false,
            };
        };
        match layer_named(&doc.model, &layer.name) {
            Some(node) => Target {
                locked: doc.model.layers().is_locked(&node.id),
                existing: Some(node.id.clone()),
            },
            None => Target {
                existing: None,
                locked: false,
            },
        }
    }

    /// The layers that will be imported: chosen, and not onto a locked layer.
    fn drawing_included<'a>(&self, state: &'a State) -> Vec<&'a ImportLayer> {
        state
            .result
            .as_ref()
            .map(|r| {
                r.layers
                    .iter()
                    .filter(|l| !state.excluded.contains(&l.name) && !self.target(l).locked)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The drawing's typeface, by its id (what an NCZ's symbol texts are centred in).
    fn drawing_font_id(&self) -> String {
        self.document
            .as_ref()
            .and_then(|d| d.settings().drawing_font)
            .and_then(|f| serde_json::to_value(f).ok())
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default()
    }

    /// The unit the drawing's numbers are read in (docs/adr/0165 §2): a local
    /// project's own, metres with a coordinate system.
    fn drawing_unit(&self) -> DrawingUnit {
        self.document
            .as_ref()
            .map(|d| d.settings())
            .filter(|s| !s.has_system())
            .map_or(DrawingUnit::M, kentos_commands::ProjectSettings::unit)
    }

    /// Opens the window on `file` and reads it on a thread of its own.
    pub(super) fn drawing_import_picked(&mut self, source: Source, file: Picked) -> Task<Message> {
        let srid = self.project_srid();
        // “Başka dosya…” keeps the chosen coordinate system of a file that says nothing, and Blokları patlat.
        let (crs, explode, closed) = match &self.exchange {
            Some(Window::DrawingImport(s)) if s.source == source && source.cad().is_some() => {
                (s.crs.clone(), s.explode, s.closed)
            }
            // A drawing's coordinates can be moved into the project's system (GIS-052), on asking.
            _ => (CrsQuestion::convertible(srid), false, None),
        };
        if let Some(Window::DrawingImport(s)) = &self.exchange {
            s.stop_reading();
        }
        self.open_window(Window::DrawingImport(State {
            source,
            file,
            read: 0,
            reading: None,
            result: None,
            failed: None,
            unusable: None,
            excluded: BTreeSet::new(),
            explode,
            file_unit: None,
            scale_reference: None,
            reference_source: String::new(),
            reference_real: String::new(),
            reference_pending: false,
            closed,
            crs,
            zs: zs::Answers::default(),
            asked: None,
            status: None,
        }));
        self.read_drawing()
    }

    /// Reads the window's file with its options on a thread of its own; a
    /// read under way stops, and its late answer is dropped.
    fn read_drawing(&mut self) -> Task<Message> {
        let font = self.drawing_font_id();
        // The command's options (docs/adr/0257 §3): the project's unit, the chosen one, its scale and typeface.
        let mut options = match (&self.document, &self.exchange) {
            (Some(d), Some(Window::DrawingImport(s))) => {
                file_import::read_options(&d.model, s.file_unit, s.explode, s.closed)
            }
            _ => kentos_commands::DxfReadOptions::default(),
        };
        let Some(Window::DrawingImport(s)) = &mut self.exchange else {
            return Task::none();
        };
        // Other read options cannot apply an unfinished physical reference implicitly.
        if s.reference_pending {
            return Task::none();
        }
        // The read takes everything and reports what it approximates; only the import's own press accepts it.
        options.allow_polyline_loss = true;
        options.scale_reference = s.scale_reference;
        s.stop_reading();
        let read = READS.fetch_add(1, Ordering::Relaxed) + 1;
        let stop = Arc::new(AtomicBool::new(false));
        s.read = read;
        s.reading = Some((0.0, stop.clone()));
        s.result = None;
        s.failed = None;
        s.unusable = None;
        s.status = None;
        let (source, bytes) = (s.source, s.file.bytes.clone());
        let (out, replies) = mpsc::unbounded::<Event>();
        let spawned = std::thread::Builder::new()
            .name("kentos-ice-aktar".into())
            .spawn(move || {
                let told = out.clone();
                let mut last: Option<Instant> = None;
                let mut watch = Steps(|done: u64, total: u64| {
                    if stop.load(Ordering::Relaxed) {
                        return false;
                    }
                    let now = Instant::now();
                    if last.is_none_or(|t| now.duration_since(t) >= PROGRESS_EVERY) {
                        last = Some(now);
                        let share = done as f32 / total.max(1) as f32;
                        let _ = told.unbounded_send(Event::Progress { read, share });
                    }
                    true
                });
                let result = match source {
                    Source::Dxf => kentos_formats::dxf::read_watched(&bytes, &options, &mut watch),
                    Source::Dwg => kentos_dwg::read_watched(&bytes, &options, &mut watch)
                        .map_err(|e| e.to_string()),
                    Source::Ncz => kentos_ncz::read(
                        &bytes,
                        &NczReadOptions {
                            max_entities: 0,
                            drawing_font: font,
                        },
                        &mut watch,
                    ),
                };
                let unusable = result.as_ref().ok().and_then(|r| {
                    apply::unusable(&r.entities)
                        .map(|(place, kind)| apply::unusable_text(place, kind))
                        .or_else(|| apply::unusable_block(&r.blocks))
                });
                let _ = out.unbounded_send(Event::Read {
                    read,
                    result: result.map(|mut result| {
                        if source.cad().is_some() {
                            result.report.notes.extend(
                                kentos_native_application::cad_layouts::diagnostics(
                                    &result.layouts,
                                ),
                            );
                        }
                        Arc::new(result)
                    }),
                    unusable,
                });
            });
        match spawned {
            Ok(_) => Task::run(replies, event),
            Err(e) => Task::done(event(Event::Read {
                read,
                result: Err(format!(
                    "Dosya okunamadı: iş parçacığı başlatılamadı ({e})."
                )),
                unusable: None,
            })),
        }
    }

    pub(super) fn drawing_import_event(&mut self, e: Event) -> Task<Message> {
        match e {
            Event::Another => {
                let kind = match &self.exchange {
                    Some(Window::DrawingImport(s)) => s.source.kind(),
                    _ => Kind::Dxf,
                };
                return self.pick(kind);
            }
            Event::Run => return self.run_drawing_import(false),
            Event::AcceptAndRun => return self.run_drawing_import(true),
            Event::Explode => {
                if let Some(Window::DrawingImport(s)) = &mut self.exchange {
                    s.explode = !s.explode;
                }
                return self.read_drawing();
            }
            Event::ReferenceSource(_) | Event::ReferenceReal(_) | Event::ReferenceApply => {
                return self.drawing_reference_event(e);
            }
            Event::FileUnit(unit) => {
                if let Some(Window::DrawingImport(s)) = &mut self.exchange {
                    s.file_unit = unit;
                    s.scale_reference = None;
                    s.reference_pending = false;
                }
                return self.read_drawing();
            }
            Event::Closed(closed) => {
                if let Some(Window::DrawingImport(s)) = &mut self.exchange {
                    s.closed = closed;
                }
                return self.read_drawing();
            }
            Event::Cancel => {
                self.close_exchange();
                return Task::none();
            }
            Event::Frame => return self.importing_frame(),
            Event::Stop => {
                self.stop_importing();
                return Task::none();
            }
            _ => {}
        }
        let project = self.project_srid();
        let heights = self.project_heights();
        let Some(Window::DrawingImport(s)) = &mut self.exchange else {
            return Task::none();
        };
        match e {
            Event::Progress { read, share } => {
                if read == s.read
                    && let Some((at, _)) = &mut s.reading
                {
                    *at = share;
                }
            }
            Event::Read {
                read,
                result,
                unusable,
            } => {
                if read != s.read {
                    return Task::none();
                }
                s.reading = None;
                match result {
                    Ok(r) => {
                        // An NCZ says what its coordinates are in (its MPROJ); a DXF says nothing, the choice stays
                        // and its extent tells where a move goes (Projenin sistemine çevir).
                        if s.source == Source::Ncz {
                            let statement = r
                                .declared_crs
                                .as_ref()
                                .map(|d| Statement::of(Some(d), false));
                            s.crs.declare(project, statement, r.bounds);
                        } else {
                            s.crs.extent(r.bounds);
                        }
                        s.result = Some(r);
                    }
                    // A read stopped by “Başka dosya…” says nothing.
                    Err(e) if e == STOPPED => {}
                    Err(e) => s.failed = Some(e),
                }
                s.unusable = unusable;
            }
            Event::Toggle(name) => {
                if !s.excluded.remove(&name) {
                    s.excluded.insert(name);
                }
            }
            Event::ToggleAll => {
                if s.excluded.is_empty() {
                    if let Some(r) = &s.result {
                        s.excluded = r.layers.iter().map(|l| l.name.clone()).collect();
                    }
                } else {
                    s.excluded.clear();
                }
            }
            Event::Crs(srid) => s.crs.pick(srid),
            Event::Convert(on) => s.crs.convert = on,
            Event::Heights(i) => {
                s.zs.pick_heights(heights.as_ref(), i);
            }
            Event::Z(z) => s.zs.z = Some(z),
            Event::Another
            | Event::Run
            | Event::AcceptAndRun
            | Event::Explode
            | Event::FileUnit(_)
            | Event::ReferenceSource(_)
            | Event::ReferenceReal(_)
            | Event::ReferenceApply
            | Event::Closed(_)
            | Event::Cancel
            | Event::Frame
            | Event::Stop => {}
        }
        Task::none()
    }

    /// Whether the window's import can go: nothing holds it (`loss::Hold`). What the read takes only approximately does
    /// not hold it; the primary button then accepts it (docs/adr/9405).
    fn drawing_can_import(&self, s: &State) -> bool {
        self.drawing_hold(s).is_none()
    }

    /// Whether the window's import moves the coordinates into the project's system (GIS-052): asked, and a way there.
    fn drawing_moves(&self, s: &State) -> bool {
        let own = self.project_system();
        s.crs.convert && !s.crs.matches(&own) && s.crs.move_between(&own).is_some()
    }

    /// The import, `accept` when its press is Kabul et ve içe aktar: what the read takes only approximately goes in
    /// only so (docs/adr/0588, 9405).
    fn run_drawing_import(&mut self, accept: bool) -> Task<Message> {
        let Some(Window::DrawingImport(s)) = &self.exchange else {
            return Task::none();
        };
        if !self.drawing_can_import(s) {
            return Task::none();
        }
        let Some(result) = s.result.clone() else {
            return Task::none();
        };
        let approximated = loss::approximated(&result.report).is_some();
        if approximated && !accept {
            return Task::none();
        }
        if s.source.cad().is_some() {
            return self.run_dxf_import(result, approximated);
        }
        // An NCZ is written by the window: its coordinates moved here first when asked (GIS-052), their Zs by the
        // heights' rule (docs/adr/9407 decision 32).
        let mut said = Vec::new();
        let result = if self.drawing_moves(s) {
            let mut moved = (*result).clone();
            let Some(doc) = &self.document else {
                return Task::none();
            };
            let asked = file_import::MoveAsked {
                srid: s.crs.srid,
                from_heights: s.zs.heights.as_ref(),
                z: s.zs.z,
            };
            match file_import::moved_into_project(&doc.model, asked, &mut moved) {
                Ok(z) => said = file_import::warnings_of_move(z.as_ref()),
                Err(error) => {
                    if let Some(Window::DrawingImport(s)) = &mut self.exchange {
                        s.refused(&error.code, &error.message);
                    }
                    return Task::none();
                }
            }
            Arc::new(moved)
        } else {
            result
        };
        let Some(Window::DrawingImport(s)) = &self.exchange else {
            return Task::none();
        };
        let (name, source) = (s.file.name.clone(), s.source);
        let layers: Vec<(String, LayerTarget)> = self
            .drawing_included(s)
            .into_iter()
            .map(|l| {
                let target = match self.target(l).existing {
                    Some(id) => LayerTarget::Existing(id),
                    None => LayerTarget::New {
                        plot: l.plot,
                        frozen: l.frozen,
                        name: l.name.clone(),
                        style: Box::new(LayerStyle {
                            color: l.color.clone(),
                            line_type: l.line_type,
                            line_pattern: l.line_pattern.clone(),
                            // No line weight, or 0, is the default one.
                            line_weight: l
                                .line_weight
                                .filter(|w| *w != 0.0)
                                .unwrap_or(kentos_domain::default_style().line_weight),
                            ..kentos_domain::default_style()
                        }),
                        visible: l.visible,
                        locked: l.locked,
                        fields: l.fields.clone(),
                    },
                };
                (l.name.clone(), target)
            })
            .collect();
        let plan = ImportPlan {
            source_srid: None,
            label: format!("{}: {name}", source.prefix()),
            layers,
            group: Some(name.clone()),
        };
        let task = self.write_import(&name, result, plan, None, None);
        // Written (the window closed): the Zs dropped are said as the command says them.
        if self.exchange.is_none() {
            for w in said {
                self.warn(format!("“{name}”: {}", zs::words(&w.message)));
            }
        }
        task
    }

    /// A DXF in by `file.import.dxf` (docs/adr/0257 §3, §4): the input says
    /// what the window chose, the file is the one it read. A small file goes
    /// in at once by the command; a large one a frame at a time by the
    /// command's plan, its journal row the command's.
    fn run_dxf_import(&mut self, result: Arc<ImportResult>, allow_loss: bool) -> Task<Message> {
        let Some(Window::DrawingImport(s)) = &self.exchange else {
            return Task::none();
        };
        let Some(format) = s.source.cad() else {
            return Task::none();
        };
        let included: BTreeSet<&str> = self
            .drawing_included(s)
            .into_iter()
            .map(|l| l.name.as_str())
            .collect();
        let (from_heights, z) = s.z_answers(self.drawing_moves(s));
        let input = ImportDxf {
            allow_polyline_loss: allow_loss,
            path: s
                .file
                .path
                .as_ref()
                .map_or_else(|| s.file.name.clone(), |p| p.display().to_string()),
            file_unit: s.file_unit,
            scale_reference: s.scale_reference,
            explode_blocks: s.explode,
            closed_polylines: s.closed,
            skip_layers: result
                .layers
                .iter()
                .filter(|l| !included.contains(l.name.as_str()))
                .map(|l| l.name.clone())
                .collect(),
            layers: std::collections::BTreeMap::new(),
            group: None,
            expected_revision: None,
            srid: self.drawing_moves(s).then_some(s.crs.srid).flatten(),
            reproject: self.drawing_moves(s),
            from_heights,
            z,
        };
        let (name, bytes) = (s.file.name.clone(), s.file.bytes.clone());
        let chosen = included.len();
        let Some(doc) = &mut self.document else {
            return Task::none();
        };
        // A large import is written a frame at a time from the result: moved here first when asked (GIS-052), its
        // Zs by the heights' rule; their drop is said after the read's warnings, as the command says it.
        let mut moved_said = Vec::new();
        let result = if input.reproject && result.entities.len() > AT_ONCE {
            let mut moved = (*result).clone();
            let asked = file_import::MoveAsked::of(&input);
            match file_import::moved_into_project(&doc.model, asked, &mut moved) {
                Ok(z) => moved_said = file_import::warnings_of_move(z.as_ref()),
                Err(error) => {
                    if let Some(Window::DrawingImport(s)) = &mut self.exchange {
                        s.refused(&error.code, &error.message);
                    }
                    return Task::none();
                }
            }
            Arc::new(moved)
        } else {
            result
        };
        if result.entities.len() > AT_ONCE {
            let plan = match file_import::import_plan_format(
                &doc.model,
                &input,
                &result.layers,
                &name,
                format,
            ) {
                Ok(plan) => plan,
                Err(error) => {
                    if let Some(Window::DrawingImport(s)) = &mut self.exchange {
                        s.status = Some((true, error.message));
                    } else {
                        // The window that asked is gone: a failure is never silent (docs/adr/9401 §5).
                        self.error(error.message);
                    }
                    return Task::none();
                }
            };
            let mut said = file_import::warnings_of_read(&result);
            said.extend(moved_said);
            let base = doc.model.revision();
            return self.write_import(
                &name,
                result,
                plan,
                Some((input, said, base, format)),
                Some(kentos_native_application::cad_layouts::Source {
                    file: name.clone(),
                    sha256: Some(kentos_commands::encoding::sha256_hex(&bytes)),
                }),
            );
        }
        let first = doc.model.next_slot();
        let read = ReadDxf::of(&name, &bytes, (*result).clone());
        let answer = file_import::execute_read_format(
            &mut ExecutionContext::new(&mut doc.model),
            input,
            read,
            format,
        );
        let output = match answer {
            CommandResult::Completed { output, .. } => output,
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => {
                if let Some(Window::DrawingImport(s)) = &mut self.exchange {
                    s.refused(&error.code, &error.message);
                }
                return Task::none();
            }
            other => {
                if let Some(Window::DrawingImport(s)) = &mut self.exchange {
                    s.status = Some((true, format!("İçe aktarılamadı: {other:?}")));
                }
                return Task::none();
            }
        };
        let last = doc.model.next_slot();
        let slots: Vec<Slot> = (first..last)
            .filter_map(|n| u32::try_from(n).ok())
            .map(Slot)
            .filter(|s| doc.model.get(*s).is_some())
            .collect();
        let created: Vec<String> = output.layers.iter().map(|l| l.name.clone()).collect();
        let renamed: Vec<(String, String)> = output
            .renamed
            .iter()
            .map(|r| (r.from.clone(), r.to.clone()))
            .collect();
        let skipped = result.report.skipped.clone();
        self.close_exchange();
        let made = Made {
            layers: &created,
            blocks: output.blocks as usize,
            renamed: &renamed,
            styles: (
                output.text_styles as usize,
                output.dimension_styles as usize,
            ),
        };
        self.import_done(&name, chosen, &slots, &made, &skipped)
    }

    /// Writes `result` by `plan`: at once when small, else a frame at a time
    /// (`apply::Progressive`); a DXF's `command` is its journal row then.
    fn write_import(
        &mut self,
        name: &str,
        result: Arc<ImportResult>,
        plan: ImportPlan,
        command: Option<(ImportDxf, Vec<CommandWarning>, u64, CadFormat)>,
        cad_source: Option<kentos_native_application::cad_layouts::Source>,
    ) -> Task<Message> {
        let name = name.to_owned();
        let chosen = plan.layers.len();
        let skipped = result.report.skipped.clone();
        // The file's text and dimension styles (docs/adr/0183 §7).
        let styles = Styles {
            cad_source,
            layouts: result.layouts.clone(),
            text: result.text_styles.clone(),
            dimension: result.dimension_styles.clone(),
            line_types: result.line_types.clone(),
            line_type_scale: result.line_type_scale,
            table: result.table_styles.clone(),
        };
        let Some(doc) = &mut self.document else {
            return Task::none();
        };

        if result.entities.len() <= AT_ONCE {
            match apply::apply_styled_import(
                &mut doc.model,
                result.entities.clone(),
                result.blocks.clone(),
                styles,
                &plan,
            ) {
                Err(error) => {
                    if let Some(Window::DrawingImport(s)) = &mut self.exchange {
                        s.status = Some((true, error));
                    } else {
                        // The window that asked is gone: a failure is never silent (docs/adr/9401 §5).
                        self.error(error);
                    }
                }
                Ok(applied) => {
                    self.close_exchange();
                    let made = Made {
                        layers: &applied.created,
                        blocks: applied.blocks,
                        renamed: &applied.renamed,
                        styles: applied.styles,
                    };
                    return self.import_done(&name, chosen, &applied.slots, &made, &skipped);
                }
            }
            return Task::none();
        }

        // A large file: the layers and blocks now, the objects a frame at a time, one undo step.
        match Progressive::start(&mut doc.model, result.blocks.clone(), styles, &plan) {
            Err(error) => {
                if let Some(Window::DrawingImport(s)) = &mut self.exchange {
                    s.status = Some((true, error));
                } else {
                    // The window that asked is gone: a failure is never silent (docs/adr/9401 §5).
                    self.error(error);
                }
                Task::none()
            }
            Ok(mut work) => {
                // The objects leave the window's result, its last holder by now.
                if let Some(Window::DrawingImport(s)) = &mut self.exchange {
                    s.result = None;
                }
                // The view goes where the file is first, so the drawing fills in before the
                // user's eyes and its first drawing is spread over the frames, not the last one.
                let chosen_layers: BTreeSet<&str> =
                    plan.layers.iter().map(|(s, _)| s.as_str()).collect();
                let view = import::view_of(
                    result.view.as_ref(),
                    result
                        .layers
                        .iter()
                        .filter(|l| chosen_layers.contains(l.name.as_str()))
                        .filter_map(|l| l.bounds.as_ref()),
                );
                if let Some(b) = view {
                    self.zoom_to_bounds(&b);
                }
                let entities = Arc::try_unwrap(result)
                    .map_or_else(|shared| shared.entities.clone(), |r| r.entities);
                work.feed(entities);
                self.close_exchange();
                self.importing = Some(Importing {
                    name,
                    layers: chosen,
                    work,
                    skipped,
                    command,
                    last: None,
                });
                Task::none()
            }
        }
    }

    /// One frame's slice of a large import.
    fn importing_frame(&mut self) -> Task<Message> {
        let (Some(doc), Some(job)) = (&mut self.document, &mut self.importing) else {
            return Task::none();
        };
        let budget = job.last.map_or(SLICE_LEAST, |t| {
            (t.elapsed() / 3).clamp(SLICE_LEAST, SLICE_MOST)
        });
        let stepped = job.work.step(&mut doc.model, budget);
        job.last = Some(Instant::now());
        match stepped {
            Ok(false) => {}
            Ok(true) => {
                if let Some(job) = self.importing.take() {
                    // A DXF's write is the command's: its row in the journal (docs/adr/0257 §4).
                    if let Some((input, said, base, format)) = &job.command {
                        file_import::record_progressive_format(
                            &mut doc.model,
                            input,
                            &job.name,
                            &job.work.slots,
                            said,
                            *base,
                            *format,
                        );
                    }
                    // The view went there when the writing began (and the user may have moved it since).
                    let made = Made {
                        layers: &job.work.created,
                        blocks: job.work.blocks,
                        renamed: &job.work.renamed,
                        styles: job.work.added_styles,
                    };
                    self.import_said(
                        &job.name,
                        job.layers,
                        job.work.slots.len(),
                        &made,
                        &job.skipped,
                    );
                    return self.bind_imported_signs(&job.name, &job.work.slots);
                }
            }
            Err(error) => {
                self.importing = None;
                self.error(error);
            }
        }
        Task::none()
    }

    /// Durdur: what the import made goes, and nothing is recorded.
    pub(crate) fn stop_importing(&mut self) {
        let (Some(doc), Some(job)) = (&mut self.document, self.importing.take()) else {
            return;
        };
        job.work.stop(&mut doc.model);
        self.say(
            Level::Warn,
            format!(
                "“{}” içe aktarılması durduruldu; çizim olduğu gibi kaldı.",
                job.name
            ),
        );
    }

    fn import_done(
        &mut self,
        name: &str,
        chosen: usize,
        slots: &[Slot],
        made: &Made<'_>,
        skipped: &[ReportItem],
    ) -> Task<Message> {
        self.zoom_to(slots);
        self.import_said(name, chosen, slots.len(), made, skipped);
        self.bind_imported_signs(name, slots)
    }

    /// An imported plan's zoning signs bound to the decision areas they stand in (docs/adr/9379), where the open
    /// module offers Sembolleri bağla: through its command, an undo step of its own after the import's. Without the
    /// zoning profile's decision layer the signs keep their own values, and the log says how to bind them later.
    fn bind_imported_signs(&mut self, name: &str, slots: &[Slot]) -> Task<Message> {
        const BIND: &str = "zoning.bindSymbols";
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let signs = slots
            .iter()
            .filter(|s| {
                doc.model
                    .get(**s)
                    .is_some_and(zoning_signs_bind::is_zoning_sign)
            })
            .count();
        if signs == 0 || !self.offers(BIND) {
            return Task::none();
        }
        if zoning_signs::decision_layer_of(&doc.model).is_none() {
            self.say(
                Level::Info,
                format!(
                    "“{name}” içindeki {signs} imar işareti kendi değerlerini okuyor; imar planı profili uygulanınca Plan › İmar planı › Bağla fonksiyon alanlarından karar alanı kurar ve işaretleri onlara bağlar."
                ),
            );
            return Task::none();
        }
        self.run(BIND)
    }

    /// What went in, said in the message log.
    fn import_said(
        &mut self,
        name: &str,
        chosen: usize,
        count: usize,
        made: &Made<'_>,
        skipped: &[ReportItem],
    ) {
        let into = if made.layers.is_empty() {
            String::new()
        } else {
            format!("; {} yeni katman “{name}” grubunda", made.layers.len())
        };
        let blocks = if made.blocks == 0 {
            String::new()
        } else {
            format!("; {} blok tanımı eklendi", made.blocks)
        };
        let styles = styles_added(made.styles);
        self.say(
            Level::Success,
            format!(
                "“{name}”: {} nesne {chosen} katmana alındı{into}{blocks}{styles}. Tek adımda geri alınabilir.",
                grouped(count as f64)
            ),
        );
        if !made.renamed.is_empty() {
            self.say(
                Level::Info,
                format!(
                    "“{name}” içindeki {} bloğun adı çizimde vardı; yeni adla alındı: {}.",
                    made.renamed.len(),
                    renames(made.renamed)
                ),
            );
        }
        if !skipped.is_empty() {
            let skipped: Vec<String> = skipped.iter().map(words::report_text).collect();
            self.warn(format!(
                "“{name}” içinde alınmayanlar: {}",
                skipped.join(" ")
            ));
        }
    }

    /// While an import goes in, the drawing takes no edit, command, key or
    /// click: they would join its undo step. Nor while a table is bound on its
    /// thread: the job's write would be refused (exchange/binding.rs). The view
    /// moves; Esc stops it.
    pub(crate) fn while_importing(&mut self, message: &Message) -> Option<Task<Message>> {
        if self.importing.is_none() && self.binding.is_none() {
            return None;
        }
        use crate::viewport::Event as V;
        match message {
            Message::Exchange(e) => match &**e {
                Exchange::DrawingImport(Event::Frame | Event::Stop) | Exchange::Binding(_) => None,
                _ => Some(Task::none()),
            },
            Message::Key(press) => {
                if press.named() == Some(iced::keyboard::key::Named::Escape) {
                    self.stop_importing();
                    self.stop_binding();
                }
                Some(Task::none())
            }
            Message::CloseRequested(_) => {
                self.stop_importing();
                self.stop_binding();
                None
            }
            Message::Viewport(V::Pressed(_) | V::RightClick(_)) => Some(Task::none()),
            Message::Viewport(_)
            | Message::WindowResized(_)
            | Message::LogFrame
            | Message::LogScrolled(_)
            | Message::LayoutSave
            | Message::Modifiers(_)
            | Message::HoverCard(_)
            | Message::TrackDwell(_)
            | Message::Dock(_)
            | Message::BottomTab(_)
            | Message::BottomResized(_)
            | Message::BottomReset
            | Message::RibbonTab(_)
            | Message::LayerExpanded(_)
            | Message::Opened(_)
            | Message::Saved(_)
            | Message::Opening(_)
            | Message::Saving(_)
            | Message::Recovery(_)
            | Message::Cloud(_)
            | Message::ServerChecked(_)
            | Message::Swallowed => None,
            _ => Some(Task::none()),
        }
    }

    /// The panel of an import going in: the file, the objects so far, Durdur.
    pub(crate) fn importing_view(&self) -> Option<Element<'_, Message>> {
        let job = self.importing.as_ref()?;
        let (done, total) = job.work.counts();
        let list = TaskList::new().push(
            Job::new(format!("İçe aktarılıyor: {}", job.name))
                .detail(format!(
                    "{} / {} nesne çizime yazıldı",
                    grouped(done as f64),
                    grouped(total as f64)
                ))
                .running(Some(job.work.share()))
                .on_cancel(event(Event::Stop)),
        );
        let panel = container(list)
            .width(380)
            .padding(10)
            .style(kentos_ui::style::container::popover);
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

    pub(super) fn drawing_import_view<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        let project = self.project_system();
        let r = s.result.as_deref();
        let meta = match (r, &s.failed) {
            (None, _) if s.reference_pending => "ölçü doğrulaması bekleniyor".to_owned(),
            (Some(r), _) => words::facts(
                &r.report
                    .source
                    .iter()
                    .filter(|f| !matches!(f.label.as_str(), "Kodek" | "Aktarma biçimi"))
                    .cloned()
                    .collect::<Vec<_>>(),
            ),
            (None, Some(_)) => "okunamadı".to_owned(),
            (None, None) => "okunuyor…".to_owned(),
        };
        let mut body = Column::new()
            .spacing(12)
            .push(words::file_line(&s.file.name, meta));
        if s.source.cad().is_some() {
            body = body
                .push(
                    row![
                        container(self.unit_field(s)).width(Length::FillPortion(3)),
                        container(self.closed_field(s)).width(Length::FillPortion(2)),
                        container(words::field(
                            "Bloklar",
                            words::check(s.explode, EXPLODE, Some(event(Event::Explode))),
                            Some(EXPLODE_HINT.to_owned()),
                        ))
                        .width(Length::FillPortion(2)),
                    ]
                    .spacing(24),
                )
                .push(scale::view(s));
        }
        body = body
            .push(self.drawing_layers(s))
            .push(self.drawing_summary(s))
            .push(s.crs.view(&project, &self.number_format(), |srid| {
                event(Event::Crs(srid))
            }));
        if let Some(convert) = s.crs.convert_view(&project, |on| event(Event::Convert(on))) {
            body = body.push(convert);
            if s.crs.convert {
                body = body.push(words::text_line(
                    Line::Warn,
                    "Çevirmede noktalar ve düz kenarlı çizgi ve alanlar tam taşınır; yay, daire, yazı, blok ve pafta çerçevesi gibi nesneler yaklaşık taşınmaz, dışarıda kalır ve raporda sayılır.",
                ));
                // The Zs' question, once the move asked it (docs/adr/9407 decision 32).
                if let Some(asked) = &s.asked {
                    body =
                        body.push(words::text_line(Line::Warn, asked.clone()))
                            .push(zs::choices(
                                self.project_heights().as_ref(),
                                &s.zs,
                                |i| event(Event::Heights(i)),
                                |z| event(Event::Z(z)),
                            ));
                }
            }
        }
        if let Some((error, words)) = &s.status {
            body = body.push(words::text_line(
                if *error { Line::Error } else { Line::Info },
                words.clone(),
            ));
        }
        let can = self.drawing_can_import(s);
        // A report with approximations makes the primary button their acceptance (docs/adr/9405).
        let (run, press) = if r.and_then(|r| loss::approximated(&r.report)).is_some() {
            (loss::ACCEPT, Event::AcceptAndRun)
        } else {
            (loss::RUN, Event::Run)
        };
        let mut dialog = Dialog::new(s.source.title())
            // As tall as its content; a long body (a file with many layers) scrolls, the buttons stay in view.
            .scroll(body)
            .action(words::ghost("Başka dosya…", Some(event(Event::Another))));
        if can
            && let Some(work) = self.dxf_server_work(s)
            && let Some(button) = self.server_work_button(work)
        {
            dialog = dialog.action(button);
        }
        if let Some((kind, words)) = self.drawing_footer(s) {
            dialog = dialog.status(words::text_line(kind, words));
        }
        overlay::blocking(
            dialog
                .action(words::secondary("Vazgeç", Some(event(Event::Cancel))))
                .action(words::primary(run, can.then(|| event(press))))
                .width(900.0)
                .max_height(820.0)
                .on_close(Some(event(Event::Cancel))),
        )
    }

    /// What “Sunucuya içe aktar” asks of the server for a DXF as the window stands (docs/adr/0561 §4): the command's
    /// input without its path, the bytes the window read, the layers left out; none for an NCZ drawing or while the
    /// file is not read.
    pub(super) fn dxf_server_work(&self, s: &State) -> Option<super::server_work::Work> {
        if s.source != Source::Dxf {
            return None;
        }
        let result = s.result.as_ref()?;
        let included: BTreeSet<&str> = self
            .drawing_included(s)
            .into_iter()
            .map(|l| l.name.as_str())
            .collect();
        let skipped: Vec<String> = result
            .layers
            .iter()
            .filter(|l| !included.contains(l.name.as_str()))
            .map(|l| l.name.clone())
            .collect();
        let mut lines = vec![format!("{} katman alınır.", included.len())];
        if !skipped.is_empty() {
            lines.push(format!("Dışarıda kalan katmanlar: {}.", skipped.join(", ")));
        }
        if s.explode {
            lines.push("Bloklar patlatılır: yerleştirmeler nesnelerine açılır.".to_owned());
        }
        // The server window says the approximations before its Gönder, the press that accepts them there.
        let approximated = loss::approximated(&result.report);
        if let Some(by) = &approximated {
            lines.push(loss::approximated_text(by));
        }
        let (from_heights, z) = s.z_answers(self.drawing_moves(s));
        let input = ImportDxf {
            allow_polyline_loss: approximated.is_some(),
            path: String::new(),
            file_unit: s.file_unit,
            scale_reference: s.scale_reference,
            explode_blocks: s.explode,
            closed_polylines: s.closed,
            skip_layers: skipped,
            layers: std::collections::BTreeMap::new(),
            group: None,
            expected_revision: None,
            srid: self.drawing_moves(s).then_some(s.crs.srid).flatten(),
            reproject: self.drawing_moves(s),
            from_heights,
            z,
        };
        Some(super::server_work::Work::import(
            kentos_commands::ImportFormat::Dxf,
            s.file.name.clone(),
            super::server_work::Source::Bytes(s.file.bytes.clone()),
            serde_json::to_value(input).unwrap_or_default(),
            lines,
        ))
    }

    /// Kapalı çoklu çizgiler (docs/adr/0258 §1): the project type's choice, or one chosen.
    fn closed_field<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        let by_type = self.document.as_ref().map_or(ClosedPolylines::Area, |d| {
            file_import::closed_by_type(&d.model)
        });
        let choices = [
            Choice::new(format!("Projeye göre ({})", closed_label(by_type))),
            Choice::new(closed_label(ClosedPolylines::Area)),
            Choice::new(closed_label(ClosedPolylines::Line)),
        ];
        let current = match s.closed {
            None => 0,
            Some(ClosedPolylines::Area) => 1,
            Some(ClosedPolylines::Line) => 2,
        };
        let select = Select::new(choices, Some(current), |i| {
            event(Event::Closed(match i {
                1 => Some(ClosedPolylines::Area),
                2 => Some(ClosedPolylines::Line),
                _ => None,
            }))
        })
        .searchable(false);
        words::field(CLOSED, select, Some(CLOSED_HINT.to_owned()))
    }

    /// Dosyanın birimi (docs/adr/0257 §4): the file's own (the rule's) or a
    /// unit chosen, and under it what the file declares and how its numbers
    /// go into the drawing.
    fn unit_field<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        let decided = s.result.as_ref().and_then(|r| r.unit.as_ref());
        let automatic = decided
            .and_then(|d| d.declared)
            .and_then(kentos_commands::units::insunits)
            .map_or_else(
                || "Dosyaya göre".to_owned(),
                |(_, name)| format!("Dosyaya göre ({name})"),
            );
        let choices = std::iter::once(Choice::new(automatic))
            .chain(FileUnit::ALL.iter().map(|u| Choice::new(unit_label(*u))))
            .chain(
                s.scale_reference
                    .is_some()
                    .then(|| Choice::new("Bilinen ölçüye göre")),
            );
        let current = if s.scale_reference.is_some() {
            FileUnit::ALL.len() + 1
        } else {
            s.file_unit
                .and_then(|u| FileUnit::ALL.iter().position(|x| *x == u))
                .map_or(0, |i| i + 1)
        };
        let select = Select::new(choices, Some(current), |i| {
            if i == FileUnit::ALL.len() + 1 {
                return event(Event::ReferenceApply);
            }
            event(Event::FileUnit(
                i.checked_sub(1).and_then(|k| FileUnit::ALL.get(k).copied()),
            ))
        })
        .searchable(false);
        let said = decided.map(|d| {
            let mut text=if let Some(reference)=d.scale_reference {format!("Dosyadaki {} birim = {} m. 1 dosya birimi = {} m.",reference.source_length,reference.real_length,d.factor)}else{unit_said(d,self.drawing_unit())};
            text.push_str(&format!(" Proje birimi: {} (değişmez). Bu seçim kaynak dosyanın sayılarını yorumlar; pafta ölçeği değildir.", self.drawing_unit().mark()));
            if let Some(b)=s.result.as_ref().and_then(|r|r.bounds.as_ref()) {text.push_str(&format!(" Bu seçimle yaklaşık model boyutu: {:.3} × {:.3} m.",b.max_x-b.min_x,b.max_y-b.min_y));}
            text
        });
        words::field(FILE_UNIT, select, said)
    }

    fn drawing_layers<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        if s.reference_pending {
            return words::empty("Ölçüyü uygulayınca katmanlar yeniden gösterilir.");
        }
        let Some(r) = &s.result else {
            if s.failed.is_some() {
                return words::empty("Katman yok.");
            }
            // The read's bar: a large file takes a moment.
            let share = s.reading.as_ref().map_or(0.0, |(at, _)| *at);
            return column![
                label::body(format!("Dosya okunuyor… %{:.0}", share * 100.0)),
                progress::bar(Some(share)),
            ]
            .spacing(8)
            .width(Fill)
            .into();
        };
        if r.layers.is_empty() {
            return words::empty("Dosyada alınacak nesne yok.");
        }
        let all = match s.excluded.len() {
            0 => Check::Checked,
            n if n == r.layers.len() => Check::Unchecked,
            _ => Check::Mixed,
        };
        let head = row![
            check_box(all, Some(event(Event::ToggleAll))),
            label::caption(format!("Bütün katmanlar ({})", r.layers.len())),
        ]
        .spacing(8)
        .align_y(Center);
        let rows = r.layers.iter().map(|l| {
            let t = self.target(l);
            let checked = !s.excluded.contains(&l.name) && !t.locked;
            let toggle = (!t.locked).then(|| event(Event::Toggle(l.name.clone())));
            let where_to = match (&t.existing, t.locked) {
                (Some(id), true) => format!(
                    "“{}” katmanı kilitli; alınmaz. Kilidini Katmanlar panelinden açın.",
                    self.layer_name(id)
                ),
                (Some(id), false) => format!("“{}” katmanına eklenir", self.layer_path(id)),
                (None, _) => format!(
                    "yeni katman{}{}",
                    if l.visible { "" } else { ", gizli" },
                    if l.locked { ", kilitli" } else { "" }
                ),
            };
            TableRow::new([
                check_box(
                    if checked {
                        Check::Checked
                    } else {
                        Check::Unchecked
                    },
                    toggle,
                ),
                row![swatch(hex_color(&l.color)), label::body(l.name.clone())]
                    .spacing(6)
                    .align_y(Center)
                    .into(),
                label::body(grouped(f64::from(l.count))).into(),
                if t.locked {
                    label::caption(where_to)
                        .style(kentos_ui::style::text::danger)
                        .into()
                } else {
                    label::caption(where_to).into()
                },
            ])
        });
        let table = words::fitted(
            Table::new([
                TableColumn::new("").width(22),
                TableColumn::new(s.source.column()).width(Length::FillPortion(2)),
                TableColumn::new("Nesne").width(60).align_right(),
                TableColumn::new("Nereye").width(Length::FillPortion(3)),
            ])
            .extend(rows),
            r.layers.len(),
        );
        column![head, table].spacing(6).width(Fill).into()
    }

    fn drawing_summary<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        if s.reference_pending {
            return words::summary(vec![words::text_line(
                Line::Info,
                "Yeni ölçüler henüz uygulanmadı. Ölçüyü uygula seçin veya dosya birimi seçerek normal okumaya dönün.",
            )]);
        }
        let Some(r) = &s.result else {
            return words::summary(vec![match &s.failed {
                Some(e) => words::text_line(Line::Error, e.clone()),
                None => words::text_line(
                    Line::Info,
                    "Dosya okunuyor; büyük dosyalar biraz sürebilir. Vazgeç okumayı durdurur.",
                ),
            }]);
        };
        let included = self.drawing_included(s);
        // Counted from the layers, not the objects: this is drawn every frame.
        let mut counts: Vec<(&str, u32)> = Vec::new();
        for (kind, n) in included.iter().flat_map(|l| &l.kinds) {
            match counts.iter_mut().find(|(k, _)| k == kind) {
                Some((_, m)) => *m += n,
                None => counts.push((kind.as_str(), *n)),
            }
        }
        let total: u32 = counts.iter().map(|(_, n)| n).sum();
        let created = included
            .iter()
            .filter(|l| self.target(l).existing.is_none())
            .count();
        let mut lines = vec![if total > 0 {
            let group = if created > 0 {
                format!(
                    " {created} yeni katman “{}” grubunda kurulacak.",
                    s.file.name
                )
            } else {
                String::new()
            };
            words::text_line(
                Line::Ok,
                format!(
                    "{} nesne alınacak: {}.{group}",
                    grouped(f64::from(total)),
                    words::kind_counts(&counts)
                ),
            )
        } else {
            words::text_line(Line::Warn, "Alınacak nesne yok; en az bir katman seçin.")
        }];
        if let Some(blocks) = self.blocks_line(r) {
            lines.push(words::text_line(Line::Info, blocks));
        }
        if total as usize > AT_ONCE {
            lines.push(words::text_line(
                Line::Info,
                "Nesneler çizime parça parça yazılır: pencere kapanır, çizim doldukça görünür, sağ alttaki panel sayar ve Durdur hepsini geri alır.",
            ));
        }
        if let Some(unusable) = &s.unusable {
            lines.push(words::text_line(Line::Error, unusable.clone()));
        }
        // The reader's decisions by topic, then the notes they do not already say (docs/adr/1010).
        lines.extend(words::decision_lines(&r.report.decisions, 12));
        let notes = words::notes_beside(&r.report.notes, &r.report.decisions);
        lines.extend(words::report_lines(&notes, Line::Info, 12));
        lines.extend(words::report_lines(&r.report.skipped, Line::Warn, 12));
        if let (Some(b), Some(doc)) = (&r.bounds, &self.document) {
            lines.push(words::text_line(
                Line::Info,
                words::extent_text(&Format::of(doc.settings()), b),
            ));
        }
        words::summary(lines)
    }

    /// The block definitions that go in with the objects, and the names the
    /// drawing already has that they will not take.
    fn blocks_line(&self, r: &ImportResult) -> Option<String> {
        if r.blocks.is_empty() {
            return None;
        }
        let taken = self
            .document
            .as_ref()
            .map(|d| {
                d.model
                    .blocks()
                    .iter()
                    .map(|b| b.name.as_str())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let names = import_names(taken, r.blocks.iter().map(|b| b.name.as_str()));
        let renamed: Vec<(String, String)> = r
            .blocks
            .iter()
            .zip(names)
            .filter(|(b, n)| b.name != *n)
            .map(|(b, n)| (b.name.clone(), n))
            .collect();
        let n = r.blocks.len();
        let mut line = format!("{n} blok tanımı da alınacak; yerleştirmeleri blok olarak kalır.");
        if !renamed.is_empty() {
            line.push_str(&format!(
                " Adı çizimde olan {} blok yeni adla alınacak: {}.",
                renamed.len(),
                renames(&renamed)
            ));
        }
        Some(line)
    }

    /// The open drawing's coordinate system.
    pub(super) fn project_srid(&self) -> u32 {
        self.document.as_ref().map_or(5256, |d| d.settings().srid)
    }

    /// The project's system as the coordinate system question sees it.
    pub(super) fn project_system(&self) -> crate::crs::Project {
        self.document
            .as_ref()
            .map_or_else(|| 5256.into(), |d| crate::crs::Project::of(d.settings()))
    }

    pub(crate) fn layer_name(&self, id: &str) -> String {
        self.document
            .as_ref()
            .and_then(|d| d.model.layers().get(id))
            .map_or_else(|| id.to_owned(), |n| n.name.clone())
    }

    /// The layer's place in the tree: “Grup / Katman”.
    pub(crate) fn layer_path(&self, id: &str) -> String {
        let Some(doc) = &self.document else {
            return id.to_owned();
        };
        let layers = doc.model.layers();
        let mut names = Vec::new();
        let mut at = layers.get(id);
        let mut current = id.to_owned();
        while let Some(node) = at {
            names.push(node.name.clone());
            let parent = layers.parent(&current).map(|p| p.id.clone());
            at = parent.as_deref().and_then(|p| layers.get(p));
            current = parent.unwrap_or_default();
        }
        names.reverse();
        names.join(" / ")
    }
}

impl State {
    pub(crate) fn trace_title(&self) -> String {
        self.source.title().into()
    }
    /// The window's control a trace names; `own` the project's system (whether the window offers Projenin sistemine
    /// çevir) and `heights` its heights (what Nesnelerin kotları offers).
    pub(crate) fn trace_control(
        &self,
        control: crate::traces::Control<'_>,
        own: &crate::crs::Project,
        heights: Option<&HeightReference>,
    ) -> Result<Option<Message>, String> {
        use crate::traces::Control;
        let approximated = self
            .result
            .as_deref()
            .and_then(|r| loss::approximated(&r.report))
            .is_some();
        match control {
            Control::Press("Vazgeç") => Ok(Some(event(Event::Cancel))),
            // The primary button is one of the two, as the window shows it.
            Control::Press(loss::RUN) if !approximated => Ok(Some(event(Event::Run))),
            Control::Press(loss::ACCEPT) if approximated => Ok(Some(event(Event::AcceptAndRun))),
            Control::Check(EXPLODE, checked) => {
                Ok((self.explode != checked).then(|| event(Event::Explode)))
            }
            Control::Check(crate::crs::CONVERT, on) if self.crs.offers_convert(own) => {
                Ok((self.crs.convert != on).then(|| event(Event::Convert(on))))
            }
            Control::Pick(FILE_UNIT, value) => {
                let unit = if value.starts_with("Dosyaya göre") {
                    None
                } else {
                    Some(
                        FileUnit::ALL
                            .iter()
                            .copied()
                            .find(|u| unit_label(*u) == value)
                            .ok_or_else(|| format!("Dosyanın birimi: “{value}” seçeneği yok"))?,
                    )
                };
                Ok((self.file_unit != unit).then(|| event(Event::FileUnit(unit))))
            }
            Control::Pick(zs::HEIGHTS, item) if self.asked.is_some() => {
                Ok(Some(event(Event::Heights(zs::heights_at(heights, item)?))))
            }
            Control::Pick(zs::ZS, zs::TURN) if self.asked.is_some() => {
                Ok(Some(event(Event::Z(ZMove::Geoid))))
            }
            Control::Pick(zs::ZS, zs::DROP) if self.asked.is_some() => {
                Ok(Some(event(Event::Z(ZMove::Drop))))
            }
            _ => Err(format!("{}: {control} denetimi yok", self.trace_title())),
        }
    }
}
