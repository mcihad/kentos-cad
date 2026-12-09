//! `kentos._native`: the headless command host (`kentos-headless`,
//! docs/adr/0130) as a CPython extension under the Python SDK `kentos.cad`
//! (docs/adr/0131).
//!
//! Deliberately thin. JSON text crosses in both directions, in the catalog's
//! wire form; the typed Python layer (`python/kentos/cad`, generated from the
//! catalog) writes and reads it. A failure of the host is
//! `HostError(code, message)`; a command's own refusal is its answer.
//!
//! The GIL is released while Rust works (a file read or written, a command
//! run), so other Python threads go on. A second call on the same drawing in
//! the meantime is refused by PyO3's borrow check, not queued.
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

mod address;
mod network;
mod remote;
mod services;
mod temporal;

use std::path::PathBuf;
use std::sync::Mutex;

use kentos_commands::Bounds;
use kentos_headless::{HeadlessError, Op, Session, new_drawing};
use pyo3::create_exception;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use serde_json::Value;

create_exception!(
    _native,
    HostError,
    PyException,
    "The host could not do what it was asked; args: (code, message)."
);

fn host(e: HeadlessError) -> PyErr {
    HostError::new_err((e.code, e.message))
}

/// The user's installed extensions' İşlemler tools that declare `headless-python` (docs/adr/8057 §70) and the
/// expression functions of those that run headless (§80): offered at a drawing's opening (`command` none) and read
/// again when the registry changed: before a processing command always, before any other at most every two seconds
/// (a label, a style's rule or a form's calculation may call a function). So `cad.processing.tools` lists the tools,
/// `.run` runs them in their own processes, and an expression's call is answered. What a run notes goes to the
/// extension's log and is said through Python's logging when the call returns ([`say_notes`], §73). Not in an
/// extension's own process (`kentos.ext_host` says it is one).
fn extension_tools(command: Option<&str>) {
    match command {
        None => {
            let _ =
                kentos_extension_tools::headless::offer_installed(std::sync::Arc::new(keep_note));
        }
        Some(c) if c.starts_with("cad.processing.") => kentos_extension_tools::headless::refresh(),
        Some(_) => kentos_extension_tools::headless::refresh_now_and_then(),
    }
}

/// What the extensions' tools' runs noted since Python last looked: kept while the run holds no interpreter lock (it
/// runs on another thread), said when a call returns. The newest [`MOST_NOTES`].
static NOTES: Mutex<Vec<kentos_extension_tools::Note>> = Mutex::new(Vec::new());

/// The most notes kept between two calls (a job's runs, a long batch).
const MOST_NOTES: usize = 200;

fn keep_note(note: kentos_extension_tools::Note) {
    if let Ok(mut notes) = NOTES.lock() {
        if notes.len() >= MOST_NOTES {
            notes.remove(0);
        }
        notes.push(note);
    }
}

/// The notes kept, said through Python's logging, logger `kentos.ext` (docs/adr/8057 §73): a failure as a warning with
/// its traceback and what the code printed, which Python shows on standard error when the script configured nothing;
/// a start and an ending as information. Not a window: the script asked and holds the answer; its own logging decides
/// the rest.
fn say_notes(py: Python<'_>) {
    let notes: Vec<kentos_extension_tools::Note> = NOTES
        .lock()
        .map(|mut n| std::mem::take(&mut *n))
        .unwrap_or_default();
    if notes.is_empty() {
        return;
    }
    let Ok(logger) = py
        .import("logging")
        .and_then(|logging| logging.call_method1("getLogger", ("kentos.ext",)))
    else {
        return;
    };
    for note in notes {
        let level = if note.failed() { "warning" } else { "info" };
        let _ = logger.call_method1(level, (note.said(),));
    }
}

fn text<T: serde::Serialize + ?Sized>(value: &T) -> PyResult<String> {
    serde_json::to_string(value).map_err(|e| {
        host(HeadlessError::new(
            "unwritable_result",
            format!("sonuç JSON'a yazılamadı: {e}"),
        ))
    })
}

/// A drawing open in this process (`kentos.cad.Document` wraps it).
#[pyclass(module = "kentos._native", name = "Session")]
struct PySession {
    inner: Session,
}

#[pymethods]
impl PySession {
    /// A new project as the Yeni proje wizard makes it (docs/adr/0245):
    /// `choices` is JSON text with `name`, `workspace`, `coords`, `srid`,
    /// `province`, `drawingUnit`, `plotScale`, `drawingFont`; refusals are
    /// the wizard's words.
    #[staticmethod]
    fn new_project(py: Python<'_>, choices: &str) -> PyResult<Self> {
        let input: Value = serde_json::from_str(choices).map_err(|e| {
            host(HeadlessError::new(
                "invalid_input",
                format!("yeni çizimin seçenekleri JSON değil: {e}"),
            ))
        })?;
        let choices = new_drawing(&input).map_err(host)?;
        py.detach(|| {
            extension_tools(None);
            Session::new(&choices)
        })
        .map(|inner| Self { inner })
        .map_err(host)
    }

    /// A `.kcad` file (v2, or v1 JSON).
    #[staticmethod]
    #[pyo3(signature = (path, file_unit=None))]
    fn open(py: Python<'_>, path: PathBuf, file_unit: Option<String>) -> PyResult<Self> {
        let unit = file_unit
            .map(|u| {
                serde_json::from_value::<kentos_commands::FileUnit>(serde_json::Value::String(u))
            })
            .transpose()
            .map_err(|e| host(HeadlessError::new("invalid_input", e.to_string())))?;
        py.detach(|| {
            extension_tools(None);
            Session::open_in(&path, unit)
        })
        .map(|inner| Self { inner })
        .map_err(host)
    }

    /// A project kept in a GeoPackage or a PostgreSQL schema (docs/adr/9107), opened.
    #[staticmethod]
    #[pyo3(signature = (address, name, schema = None))]
    fn open_from_source(
        py: Python<'_>,
        address: &str,
        name: &str,
        schema: Option<String>,
    ) -> PyResult<Self> {
        let (address, name) = (address.to_owned(), name.to_owned());
        py.detach(|| {
            extension_tools(None);
            Session::open_from_source(&address, schema.as_deref(), &name)
        })
        .map(|inner| Self { inner })
        .map_err(host)
    }

    /// Saves as a project kept in a GeoPackage or a PostgreSQL schema (docs/adr/9107); the answer (`address`,
    /// `schema`, `name`, `bytes`, `revision`) as JSON text.
    #[pyo3(signature = (address, name, schema = None))]
    fn save_to_source(
        &mut self,
        py: Python<'_>,
        address: &str,
        name: &str,
        schema: Option<String>,
    ) -> PyResult<String> {
        let inner = &mut self.inner;
        let saved = py
            .detach(|| inner.save_to_source(address, schema.as_deref(), name))
            .map_err(host)?;
        text(&saved)
    }

    /// A drawing from a `.kcad` file's bytes (copied once: Python's buffer
    /// is not read while the GIL is released).
    #[staticmethod]
    fn from_bytes(py: Python<'_>, data: &[u8]) -> PyResult<Self> {
        let data = data.to_vec();
        py.detach(|| {
            extension_tools(None);
            Session::from_bytes(&data)
        })
        .map(|inner| Self { inner })
        .map_err(host)
    }

    /// Runs a catalog command: `op` is `validate`, `plan` or `execute`;
    /// `input` and the answer (`CommandResult`) are JSON text.
    #[pyo3(signature = (command, op, input, version = None))]
    fn run(
        &mut self,
        py: Python<'_>,
        command: &str,
        op: &str,
        input: &str,
        version: Option<u32>,
    ) -> PyResult<String> {
        let op = Op::parse(op).map_err(host)?;
        let input: Value = serde_json::from_str(input).map_err(|e| {
            host(HeadlessError::new(
                "invalid_input",
                format!("{command} girdisi JSON değil: {e}"),
            ))
        })?;
        let inner = &mut self.inner;
        let answer = py.detach(|| {
            extension_tools(Some(command));
            inner.run(command, version, op, input)
        });
        say_notes(py);
        text(&answer.map_err(host)?)
    }

    /// Saves as `.kcad` v2 to `path`, or where it was read from (a project
    /// database, `.kcdb`, when the name or its own file says so: docs/adr/9408);
    /// the answer (`path`, `bytes`, `revision`) as JSON text.
    #[pyo3(signature = (path = None))]
    fn save(&mut self, py: Python<'_>, path: Option<PathBuf>) -> PyResult<String> {
        let inner = &mut self.inner;
        let saved = py.detach(|| inner.save(path.as_deref())).map_err(host)?;
        text(&saved)
    }

    /// The whole drawing as a DXF file at `path` (docs/adr/0252); the answer
    /// (`path`, `bytes`, `objects`, `layers`, `report`) as JSON text.
    fn export_dxf(&mut self, py: Python<'_>, path: PathBuf) -> PyResult<String> {
        let inner = &mut self.inner;
        let written = py.detach(|| inner.export_dxf(&path)).map_err(host)?;
        text(&written)
    }

    /// The project's sheet book as a PDF at `path` (docs/adr/0252), the
    /// sheets named or all; the answer (`path`, `bytes`, `sheets`,
    /// `findings`, `notes`) as JSON text.
    #[pyo3(signature = (path, sheets = None))]
    fn export_pdf(
        &mut self,
        py: Python<'_>,
        path: PathBuf,
        sheets: Option<Vec<String>>,
    ) -> PyResult<String> {
        let inner = &mut self.inner;
        let sheets = sheets.unwrap_or_default();
        let written = py
            .detach(|| inner.export_pdf(&path, &sheets))
            .map_err(host)?;
        text(&written)
    }

    /// A command by the protocol (docs/adr/0253 §4): the envelope's JSON
    /// text in, the `CallAnswer`'s out (the summary and the plan's id with it).
    fn call(&mut self, py: Python<'_>, envelope: &str) -> PyResult<String> {
        let envelope: serde_json::Value = serde_json::from_str(envelope).map_err(|e| {
            host(kentos_headless::HeadlessError::new(
                "invalid_input",
                format!("çağrı JSON olarak okunamadı: {e}"),
            ))
        })?;
        let inner = &mut self.inner;
        let answer = py.detach(|| {
            extension_tools(envelope["command"].as_str());
            inner.call(envelope)
        });
        say_notes(py);
        text(&answer.map_err(host)?)
    }

    /// Starts a command as a job (docs/adr/0253 §9); its status as JSON text.
    fn start(&mut self, envelope: &str) -> PyResult<String> {
        let envelope: serde_json::Value = serde_json::from_str(envelope).map_err(|e| {
            host(kentos_headless::HeadlessError::new(
                "invalid_input",
                format!("çağrı JSON olarak okunamadı: {e}"),
            ))
        })?;
        extension_tools(envelope["command"].as_str());
        text(&self.inner.start(envelope).map_err(host)?)
    }

    /// A job's status as JSON text; once computed, its write is in the drawing.
    fn job(&mut self, py: Python<'_>, id: &str) -> PyResult<String> {
        let status = self.inner.job(id);
        say_notes(py);
        text(&status.map_err(host)?)
    }

    /// Waits for a job (the interpreter's lock let go meanwhile); its status.
    fn wait(&mut self, py: Python<'_>, id: &str) -> PyResult<String> {
        let inner = &mut self.inner;
        let status = py.detach(|| inner.wait(id));
        say_notes(py);
        text(&status.map_err(host)?)
    }

    /// Asks a job to stop; refused once written (`already_committed`).
    fn cancel(&mut self, id: &str) -> PyResult<String> {
        text(&self.inner.cancel(id).map_err(host)?)
    }

    /// The drawing's journal (`kentos.replay/1`) as JSON text.
    fn journal(&self) -> PyResult<String> {
        text(&self.inner.journal())
    }

    /// Runs a journal's commands again on this drawing; the report as JSON text.
    fn replay(&mut self, py: Python<'_>, journal: &str) -> PyResult<String> {
        let journal: serde_json::Value = serde_json::from_str(journal).map_err(|e| {
            host(kentos_headless::HeadlessError::new(
                "invalid_input",
                format!("kayıt JSON olarak okunamadı: {e}"),
            ))
        })?;
        let inner = &mut self.inner;
        let report = py.detach(|| inner.replay(journal));
        say_notes(py);
        text(&report.map_err(host)?)
    }

    /// The `.kcad` v2 bytes of the drawing as it is now, verified.
    fn to_bytes<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let inner = &self.inner;
        let bytes = py.detach(|| inner.to_bytes()).map_err(host)?;
        Ok(PyBytes::new(py, &bytes))
    }

    fn summary(&self) -> PyResult<String> {
        text(&self.inner.summary())
    }

    fn layers(&self) -> PyResult<String> {
        text(self.inner.layers())
    }

    /// The block definitions in the drawing's order (docs/adr/0144).
    fn blocks(&self) -> PyResult<String> {
        text(&self.inner.blocks())
    }

    /// The associative arrays in the order they were made (docs/adr/0300).
    fn arrays(&self) -> PyResult<String> {
        text(&self.inner.arrays())
    }

    /// The constraints and the parameter table (docs/adr/0334).
    fn constraints(&self) -> PyResult<String> {
        text(self.inner.constraints())
    }

    /// A page of objects: `bbox` is `(min_x, min_y, max_x, max_y)`, `after`
    /// the cursor a page gave.
    #[pyo3(signature = (layer = None, kinds = None, bbox = None, after = None, limit = None))]
    fn entities(
        &self,
        layer: Option<String>,
        kinds: Option<Vec<String>>,
        bbox: Option<(f64, f64, f64, f64)>,
        after: Option<String>,
        limit: Option<usize>,
    ) -> PyResult<String> {
        let bbox = bbox.map(|(min_x, min_y, max_x, max_y)| Bounds {
            min_x,
            min_y,
            max_x,
            max_y,
        });
        let page = self
            .inner
            .entities(layer, kinds, bbox, after, limit)
            .map_err(host)?;
        text(&page)
    }

    fn selection(&self) -> PyResult<String> {
        text(&self.inner.selection())
    }

    fn select(&mut self, uids: &str) -> PyResult<usize> {
        let given: Value = serde_json::from_str(uids).map_err(|e| {
            host(HeadlessError::new(
                "invalid_input",
                format!("uids bir kimlik listesi olmalı: {e}"),
            ))
        })?;
        self.inner.select(&given).map_err(host)
    }

    fn entity(&self, uid: &str) -> PyResult<String> {
        text(&self.inner.entity(uid).map_err(host)?)
    }

    /// An object's measures taken by `method` (`plane`, `ellipsoid`, `ground`; docs/adr/0256 §4).
    #[pyo3(signature = (uid, method = None))]
    fn measure(&self, uid: &str, method: Option<&str>) -> PyResult<String> {
        let method = kentos_headless::Method::named(method).map_err(|e| host(e.into()))?;
        text(&self.inner.measure_by(uid, method).map_err(host)?)
    }

    /// Many objects' measures, `uids` a JSON list of ids.
    #[pyo3(signature = (uids, method = None))]
    fn measure_many(&self, uids: &str, method: Option<&str>) -> PyResult<String> {
        let method = kentos_headless::Method::named(method).map_err(|e| host(e.into()))?;
        let uids: Vec<String> = serde_json::from_str(uids).map_err(|e| {
            host(HeadlessError::new(
                "invalid_input",
                format!("uids bir kimlik listesi olmalı: {e}"),
            ))
        })?;
        text(&self.inner.measure_many(&uids, method).map_err(host)?)
    }

    /// Undoes the last step; its name, or None.
    fn undo(&mut self) -> PyResult<Option<String>> {
        self.inner.try_undo().map_err(host)
    }

    /// Redoes the last undone step; its name, or None.
    fn redo(&mut self) -> PyResult<Option<String>> {
        self.inner.try_redo().map_err(host)
    }

    /// Whether the writes relax the constraints (docs/adr/0337 §1).
    fn relax(&mut self, on: bool) {
        self.inner.relax(on);
    }

    fn begin_group(&mut self, label: &str) -> PyResult<()> {
        self.inner.begin_group(label).map_err(host)
    }

    fn end_group(&mut self) -> bool {
        self.inner.end_group()
    }

    fn cancel_group(&mut self) -> bool {
        self.inner.cancel_group()
    }

    fn __repr__(&self) -> String {
        let s = self.inner.summary();
        format!(
            "<kentos._native.Session {:?}, {} nesne, revizyon {}>",
            s["name"].as_str().unwrap_or(""),
            s["objects"],
            s["revision"].as_str().unwrap_or("")
        )
    }
}

/// The command catalog as JSON text (every command, its schemas and examples).
#[pyfunction]
fn catalog() -> PyResult<String> {
    text(&kentos_headless::catalog())
}

/// The commands this host runs, as `(id, version)` pairs.
#[pyfunction]
fn local_commands() -> Vec<(&'static str, u32)> {
    kentos_headless::commands()
}

/// The projects kept in a GeoPackage or a PostgreSQL schema (docs/adr/9107), as JSON text.
#[pyfunction]
#[pyo3(signature = (address, schema = None))]
fn projects_in(py: Python<'_>, address: &str, schema: Option<String>) -> PyResult<String> {
    let list = py
        .detach(|| kentos_headless::Session::projects_in(address, schema.as_deref()))
        .map_err(host)?;
    text(&list)
}

#[pymodule(name = "_native")]
mod native {
    #[pymodule_export]
    use super::{PySession, catalog, local_commands, projects_in};
    // kentos.address (docs/adr/0229 §14).
    #[pymodule_export]
    use super::address::{PyLocator, address_parse};
    // kentos.network (docs/adr/0209 §11).
    #[pymodule_export]
    use super::network::PyNetwork;
    // Addressed files read with Python's own HTTP (docs/adr/0645 §5).
    #[pymodule_export]
    use super::remote::set_remote;
    // kentos.services (docs/adr/0208 §15).
    #[pymodule_export]
    use super::services::{
        PyFeedReading, PyFeedTaking, PyServiceReading, services_auth_apply, services_auth_missing,
        services_box_in, services_infer_fields, services_layer_colors, services_new_objects,
        services_preset_layer, services_presets, services_read_token, services_same_system,
        services_taken_words, services_to_project, services_token_request,
    };
    // kentos.temporal (docs/adr/0210 §11).
    #[pymodule_export]
    use super::temporal::{
        temporal_layer, temporal_layers, temporal_shown, time_auto_step, time_floor, time_of,
        time_position, time_positions, time_read, time_show, time_shows, time_values, time_write,
    };
    use pyo3::prelude::*;

    #[pymodule_init]
    fn init(m: &Bound<'_, PyModule>) -> PyResult<()> {
        // The PostGIS provider for bound layers (docs/adr/0505), once per process.
        kentos_postgis::register();
        // The fonts folders' faces before the first text is laid out (docs/adr/9313), as every program reads them.
        kentos_headless::load_fonts();
        // The data drivers a data layer's rows are read and written through (docs/adr/9100, 9103 §3).
        kentos_data_gpkg::register();
        kentos_data_postgis::register();
        // The device's saved passwords for the data drivers too, as the desktop finds them.
        kentos_postgis::connections::register_secrets();
        // EK-9's form answered by the standards package where a command writes it again (Ruhsat takımı).
        kentos_headless::quality_form::register();
        m.add("HostError", m.py().get_type::<super::HostError>())?;
        m.add("__version__", env!("CARGO_PKG_VERSION"))?;
        Ok(())
    }
}
