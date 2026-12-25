//! File exchange: DXF and DWG in and out, NCZ in (docs/adr/0138), PDF in (docs/adr/0352), the project packaged and its
//! sheets published. Files are read and written off the UI thread. The source coordinate system is always asked, never
//! guessed (§5); an import is one undo step; what a reader or writer converted or left out is said.
//!
//! One window at a time ([`Window`]), shown as `Dialog::Own(crate::dialogs::Shown(&EXCHANGE))`; its
//! messages are [`Event`]s. A late answer to an older read, or to a window
//! closed since, carries a generation and is dropped.

pub mod apply;
#[cfg(test)]
mod dimension_tests;
pub(crate) mod drawing_import;
pub(crate) mod dxf_export;
pub(crate) mod package;
#[cfg(test)]
mod package_tests;
pub(crate) mod pdf_import;
pub(crate) mod permit_bim;
pub(crate) mod permit_gate;
pub(crate) mod permit_scope;
pub mod permit_set;
pub mod sheet_publish;
#[cfg(test)]
mod tests;
pub mod words;
pub mod zs;

pub(crate) use dxf_export::dimension_text;

use std::path::PathBuf;
use std::sync::Arc;

use iced::futures::channel::mpsc;
use iced::{Element, Task};
use kentos_domain::Slot;
use kentos_interaction::Format;
use kentos_render_wgpu::Bounds;

use crate::app::{App, Message, Picker};

/// The window as the shell knows it (dialogs.rs).
pub static EXCHANGE: crate::dialogs::Plain =
    crate::dialogs::Plain::shown("exchange", "Exchange", App::exchange_view)
        .titled(|app| app.exchange_trace_title())
        .answered(App::exchange_trace_control)
        .closing(|app| {
            app.exchange = None;
        });

/// The file an import reads: its name and bytes, and where it was when
/// known (what a command's journal row names, docs/adr/0257 §4).
#[derive(Debug, Clone)]
pub struct Picked {
    pub name: String,
    pub bytes: Arc<[u8]>,
    pub path: Option<PathBuf>,
}

/// What an import picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Dxf,
    Dwg,
    /// An NCZ drawing (docs/adr/0138).
    Ncz,
}

/// The open exchange window.
#[derive(Debug)]
#[allow(
    clippy::large_enum_variant,
    reason = "one window is open at a time and the app keeps it in place: its size is paid once"
)]
pub enum Window {
    /// DXF, DWG or NCZ in (drawing_import.rs).
    DrawingImport(drawing_import::State),
    DxfExport(dxf_export::State),
    /// Paketle.
    Package(package::State),
    SheetPublish(Box<sheet_publish::State>),
    /// Ruhsat takımı (docs/adr/8037): the particulars asked once, then the set and its publication.
    PermitSet(Box<permit_set::State>),
    /// PDF içe aktar (docs/adr/0352); boxed: the plan it holds.
    PdfImport(Box<pdf_import::State>),
}

#[derive(Debug, Clone)]
pub enum Event {
    /// A file picked for an import; `None` when the dialog was cancelled or
    /// the file could not be read (`Err`: why).
    Picked(Kind, Option<Result<Picked, String>>),
    DrawingImport(drawing_import::Event),
    DxfExport(dxf_export::Event),
    PdfImport(pdf_import::Event),
    Package(package::Event),
    SheetPublish(sheet_publish::Event),
    PermitSet(permit_set::Event),
    /// An export written: the file's name, or why not; `None` when the save
    /// dialog was cancelled.
    Written(Option<Result<String, String>>),
    Close,
}

/// The command ids this module runs.
pub const COMMANDS: [&str; 9] = [
    "file.publish.sheets",
    "file.preflight.sheets",
    "file.import.dxf",
    "file.import.dwg",
    "file.import.ncz",
    "file.export.dxf",
    "file.export.dwg",
    "file.import.pdf",
    "file.package",
];
/// Their rows: this file's dispatcher takes each (command_rows.rs).
pub(crate) static ROWS: [crate::command_rows::CommandRow; COMMANDS.len()] =
    crate::command_rows::all(&COMMANDS, |app, id| app.exchange_command(id));

fn message(event: Event) -> Message {
    Message::Exchange(Box::new(event))
}

/// Which exchange window is the open one (docs/adr/9401 §5). A window's worker answers later, when the window may be
/// closed or another opened: its answer carries the window's number (`App::exchange_scoped`) and is that window's only
/// while the number is still the open one's (`App::exchange_reply`).
#[derive(Debug, Default, Clone, Copy)]
pub struct Runs {
    now: u64,
    given: u64,
}

impl Runs {
    /// The open window's number.
    pub fn now(&self) -> u64 {
        self.now
    }

    /// A number no window has had: a window opened, or closed with its work still out.
    pub fn fresh(&mut self) {
        self.given += 1;
        self.now = self.given;
    }

    /// Back to a window that was set aside.
    fn back(&mut self, now: u64) {
        self.now = now;
    }
}

/// Runs `work` on a thread of its own and brings its answer back as a message.
fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(T) -> Event + Send + 'static,
) -> Task<Message> {
    iced_runtime::task::blocking(move |mut out: mpsc::Sender<Message>| {
        let answer = message(done(work()));
        let _ = iced::futures::executor::block_on(iced::futures::SinkExt::send(&mut out, answer));
    })
}

impl App {
    pub(crate) fn exchange_command(&mut self, id: &'static str) -> Task<Message> {
        if self.document.is_none() {
            self.output("Açık çizim yok. Önce bir çizim açın (Ctrl+O).");
            return Task::none();
        }
        match id {
            "file.import.dxf" => self.pick(Kind::Dxf),
            "file.import.dwg" => self.pick(Kind::Dwg),
            "file.import.ncz" => self.pick(Kind::Ncz),
            "file.import.pdf" => self.pdf_pick(),
            "file.package" => self.package_open(),
            "file.publish.sheets" => self.sheet_publish_open(),
            "file.preflight.sheets" => self.sheet_preflight_open(),
            "file.export.dwg" => {
                let state = dxf_export::State::dwg(self);
                self.open_window(Window::DxfExport(state));
                Task::none()
            }
            "file.export.dxf" => {
                let state = dxf_export::State::new(self);
                self.open_window(Window::DxfExport(state));
                Task::none()
            }
            _ => {
                self.no_handler(id);
                Task::none()
            }
        }
    }

    fn open_window(&mut self, window: Window) {
        self.exchange_runs.fresh();
        self.exchange = Some(window);
        self.show(&EXCHANGE);
    }

    /// What a window's event started comes back as that window's (docs/adr/9401 §5): every message the task yields
    /// carries the number of the window open now.
    pub(crate) fn exchange_scoped(&self, task: Task<Message>) -> Task<Message> {
        let run = self.exchange_runs.now();
        task.map(move |reply| Message::ExchangeReply {
            run,
            reply: Box::new(reply),
        })
    }

    /// An answer for the exchange window numbered `run`. While that window is the open one the answer is handled as
    /// it comes. A worker (a file written off the interface thread) may answer after its window was closed or another
    /// was opened: then the windows of now are set aside while it is handled, so it closes and marks none of them;
    /// what it says goes to the message log.
    pub(crate) fn exchange_reply(&mut self, run: u64, reply: Message) -> Task<Message> {
        if run == self.exchange_runs.now() {
            return self.update(reply);
        }
        let aside = (
            self.exchange.take(),
            self.dialog.take(),
            self.exchange_runs.now(),
        );
        // A number of its own: what the late answer starts is not the open window's either.
        self.exchange_runs.fresh();
        let task = self.update(reply);
        self.exchange = aside.0;
        self.dialog = aside.1;
        self.exchange_runs.back(aside.2);
        task
    }

    /// Asks for the file to import, straight from the command, and reads it.
    fn pick(&mut self, kind: Kind) -> Task<Message> {
        if let Picker::File(path) = &self.picker {
            let path = path.clone();
            return Task::perform(async move { Some(read_file(&path, kind)) }, move |file| {
                message(Event::Picked(kind, file))
            });
        }
        let (title, filter, extensions): (&str, &str, &[&str]) = match kind {
            Kind::Dxf => ("DXF içe aktar", "DXF çizimi", &["dxf"]),
            Kind::Dwg => ("DWG içe aktar", "DWG çizimi", &["dwg"]),
            Kind::Ncz => ("NCZ içe aktar", "NCZ çizimi", &["ncz"]),
        };
        Task::perform(
            async move {
                let file = rfd::AsyncFileDialog::new()
                    .set_title(title)
                    .add_filter(filter, extensions)
                    .pick_file()
                    .await?;
                if matches!(kind, Kind::Dxf | Kind::Dwg) {
                    return Some(read_file(&file.path().to_path_buf(), kind));
                }
                let name = file.file_name();
                let path = Some(file.path().to_path_buf());
                let bytes = file.read().await;
                Some(Ok(Picked {
                    name,
                    bytes: bytes.into(),
                    path,
                }))
            },
            move |file| message(Event::Picked(kind, file)),
        )
    }

    pub(crate) fn exchange_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Picked(_, None) => Task::none(),
            Event::Picked(_, Some(Err(e))) => {
                self.error(e);
                Task::none()
            }
            Event::Picked(Kind::Dxf, Some(Ok(file))) => {
                self.drawing_import_picked(drawing_import::Source::Dxf, file)
            }
            Event::Picked(Kind::Dwg, Some(Ok(file))) => {
                self.drawing_import_picked(drawing_import::Source::Dwg, file)
            }
            Event::Picked(Kind::Ncz, Some(Ok(file))) => {
                self.drawing_import_picked(drawing_import::Source::Ncz, file)
            }
            Event::DrawingImport(e) => self.drawing_import_event(e),
            Event::DxfExport(e) => self.dxf_export_event(e),
            Event::PdfImport(e) => self.pdf_event(e),
            Event::Package(e) => self.package_event(e),
            Event::SheetPublish(e) => self.sheet_publish_event(e),
            Event::PermitSet(e) => self.permit_set_event(e),
            Event::Written(outcome) => self.export_written(outcome),
            Event::Close => {
                self.close_exchange();
                Task::none()
            }
        }
    }

    /// Closes the window; a read still running is asked to stop, and dropped when it answers.
    pub(crate) fn close_exchange(&mut self) {
        if self.sheet_publish_stop_for_close() {
            return;
        }
        // Work the window still waits for is no longer the open window's.
        self.exchange_runs.fresh();
        if let Some(Window::DrawingImport(s)) = &self.exchange {
            s.stop_reading();
        }
        self.exchange = None;
        if self.shows(&EXCHANGE) {
            self.dialog = None;
        }
    }

    pub(crate) fn exchange_view(&self) -> Element<'_, Message> {
        match &self.exchange {
            Some(Window::DrawingImport(s)) => self.drawing_import_view(s),
            Some(Window::DxfExport(s)) => self.dxf_export_view(s),
            Some(Window::Package(s)) => self.package_view(s),
            Some(Window::SheetPublish(s)) => self.sheet_publish_view(s),
            Some(Window::PermitSet(s)) => self.permit_set_view(s),
            Some(Window::PdfImport(s)) => self.pdf_import_view(s),
            None => iced::widget::text("").into(),
        }
    }

    /// Shows what an import added: its extent without far strays
    /// (`kentos_formats::import::view_bounds`), a lone point shown
    /// in project-unit context without shrinking small but measurable CAD drawings.
    pub(crate) fn zoom_to(&mut self, slots: &[Slot]) {
        let Some(doc) = &self.document else { return };
        let boxes = kentos_formats::import::placed_boxes(
            slots.iter().filter_map(|s| doc.model.get(*s)),
            doc.model.blocks().iter().map(|b| b.as_ref()),
        );
        if let Some(b) = kentos_formats::import::view_bounds(&boxes) {
            self.zoom_to_bounds(&b);
        }
    }

    /// Fit measurable geometry at its own size; only a lone point needs surrounding context.
    pub fn zoom_to_bounds(&mut self, b: &kentos_commands::Bounds) {
        // A real extent determines its own zoom; a single point uses the project unit for context.
        let span = (b.max_x - b.min_x).max(b.max_y - b.min_y);
        let minimum = if span > 0. {
            span * 1e-6
        } else {
            self.document.as_ref().map_or(20., |d| {
                20. * kentos_commands::units::Scale::from_unit(d.model.settings().unit()).factor()
            })
        };
        let grow = |lo: f64, hi: f64| {
            let pad = ((minimum - (hi - lo)) / 2.0).max(0.0);
            (lo - pad, hi + pad)
        };
        let (min_x, max_x) = grow(b.min_x, b.max_x);
        let (min_y, max_y) = grow(b.min_y, b.max_y);
        self.viewport.show(&Bounds {
            min_x,
            min_y,
            max_x,
            max_y,
        });
    }

    /// Asks where to write an export and writes it. The
    /// drawing is not affected: an export is not a save.
    fn save_export(
        &mut self,
        bytes: Vec<u8>,
        suggested: String,
        filter: (&'static str, &'static str),
    ) -> Task<Message> {
        let cad_model = (filter.1 == "dxf")
            .then(|| self.document.as_ref().map(|d| d.model.clone()))
            .flatten();
        if let Picker::File(path) = &self.picker {
            let path = path.clone();
            return Task::perform(
                async move { Some(write_file(&path, &bytes, cad_model.as_ref())) },
                |outcome| message(Event::Written(outcome)),
            );
        }
        let (description, extension) = filter;
        Task::perform(
            async move {
                let file = rfd::AsyncFileDialog::new()
                    .set_title("Dışa aktar")
                    .add_filter(description, &[extension])
                    .set_file_name(suggested)
                    .save_file()
                    .await?;
                let mut path = file.path().to_path_buf();
                if path.extension().is_none() {
                    path.set_extension(extension);
                }
                Some(write_file(&path, &bytes, cad_model.as_ref()))
            },
            |outcome| message(Event::Written(outcome)),
        )
    }

    fn export_written(&mut self, outcome: Option<Result<String, String>>) -> Task<Message> {
        match self.exchange {
            Some(Window::DxfExport(_)) => self.dxf_export_written(outcome),
            _ => Task::none(),
        }
    }

    /// How the open drawing writes numbers (its units and decimals).
    fn number_format(&self) -> Format {
        self.document
            .as_ref()
            .map_or_else(Format::default, |d| Format::of(d.settings()))
    }

    /// The file name an export suggests: the drawing's name without `.kcad`
    /// and the format's extension.
    fn export_name(&self, extension: &str) -> String {
        let name = self
            .document
            .as_ref()
            .map_or("", |d| d.name())
            .trim_end_matches(".kcad")
            .trim_end_matches(".KCAD");
        format!(
            "{}{extension}",
            if name.is_empty() { "cizim" } else { name }
        )
    }
}

fn read_file(path: &PathBuf, kind: Kind) -> Result<Picked, String> {
    let bytes = if matches!(kind, Kind::Dxf | Kind::Dwg) {
        kentos_native_application::file_import::read_cad_bytes(path).map_err(|e| e.message)?
    } else {
        std::fs::read(path).map_err(|e| {
            format!(
                "“{}” okunamadı: {e}. Dosyanın izinlerini denetleyin.",
                path.display()
            )
        })?
    };
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    Ok(Picked {
        name,
        bytes: bytes.into(),
        path: Some(path.clone()),
    })
}

/// Writes an export whole or not at all (docs/adr/0253 §10): a temporary file
/// beside the target, made durable, read back, renamed over it. A failed write
/// leaves the file that was there as it was.
fn write_file(
    path: &std::path::Path,
    bytes: &[u8],
    cad_model: Option<&kentos_domain::Document>,
) -> Result<String, String> {
    if let Some(doc) = cad_model {
        kentos_headless::file_commands::write_cad_bytes(doc, path, bytes, true)
            .map_err(|e| e.message)?;
    } else {
        kentos_headless::files::write_bytes(bytes, path)
            .map_err(|e| format!("{} Başka bir yere kaydetmeyi deneyin.", e.message))?;
    }
    Ok(path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    ))
}

impl App {
    pub(crate) fn exchange_trace_title(&self) -> String {
        match &self.exchange {
            Some(Window::DrawingImport(s)) => s.trace_title(),
            Some(Window::DxfExport(s)) => s.trace_title(),
            _ => "Dosya aktarımı".into(),
        }
    }
    pub(crate) fn exchange_trace_control(
        &self,
        control: crate::traces::Control<'_>,
    ) -> Result<Option<Message>, String> {
        match &self.exchange {
            Some(Window::DrawingImport(s)) => s.trace_control(
                control,
                &self.project_system(),
                self.project_heights().as_ref(),
            ),
            Some(Window::DxfExport(s)) => s.trace_control(control),
            _ => Err("Bu dosya penceresi izden yanıtlanamıyor".into()),
        }
    }
}
