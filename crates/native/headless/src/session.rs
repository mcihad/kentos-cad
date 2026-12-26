//! A drawing open without a window.

use std::path::{Path, PathBuf};

use kentos_commands::{Bounds, CallEnvelope, CommandResult, DocumentSnapshotV1, LayerNode};
use kentos_domain::{Document, Group};
use serde_json::{Value, json};

use crate::HeadlessError;
use crate::dispatch::{self, Op};
use crate::files;
use crate::query::{self, Filter, Measure, Page};

/// What a new drawing starts as: the new project's choices
/// (`kentos_project::new_project`).
pub use kentos_project::new_project::NewProject as NewDrawing;

/// A new drawing's choices asked by name (docs/adr/0245): `name`, `srid`, `drawingUnit`, `plotScale`, `drawingFont`
/// (`kentos_project::new_request`). The project is an architectural drawing, local or on a coordinate system.
pub fn new_drawing(input: &Value) -> Result<NewDrawing, HeadlessError> {
    kentos_project::new_request::NewRequest::read(input)
        .and_then(|request| request.project())
        .map_err(|r| HeadlessError::new(r.code, r.message))
}

/// A drawing, where it was read from, the script's open group and the
/// commands it runs as jobs.
pub struct Session {
    doc: Document,
    path: Option<PathBuf>,
    /// Read from a v1 JSON file: saved only to a new path, never over it.
    legacy: bool,
    selection: Vec<kentos_domain::Uuid>,
    opened_cad: Option<Value>,
    group: Option<Group>,
    jobs: crate::rpc::Jobs,
    /// The grids the project names and where opening found them (docs/adr/3580): a package's `izgaralar/` read in.
    grids: Vec<kentos_native_application::project_grids::GridFound>,
}

impl Session {
    /// A new project: the standard layer tree, the zone's work area, the
    /// default units (as Yeni proje makes it).
    pub fn new(choices: &NewDrawing) -> Result<Self, HeadlessError> {
        let snapshot: DocumentSnapshotV1 = kentos_project::new_project::new_project(choices)
            .map_err(|e| HeadlessError::new("unknown_system", e))?;
        let doc = Document::from_snapshot(snapshot)
            .map_err(|e| HeadlessError::new("invalid_input", e))?;
        Ok(Self::of(doc, None, false))
    }

    /// A `.kcad` file (v2/v1), a DWG or DXF KentOS saved, or another program's DWG, DXF or NCZ as a new drawing.
    pub fn open(path: &Path) -> Result<Self, HeadlessError> {
        Self::open_in(path, None)
    }

    /// Open with an explicit source unit. Unitless external sources require a decision,
    /// as in the desktop's opening preview; native KCAD already has physical model lengths.
    pub fn open_in(
        path: &Path,
        file_unit: Option<kentos_commands::FileUnit>,
    ) -> Result<Self, HeadlessError> {
        let native_content = (|| {
            use std::io::Read;
            let mut prefix = [0u8; 64];
            let count = std::fs::File::open(path).ok()?.read(&mut prefix).ok()?;
            Some(matches!(
                kentos_kcad::sniff(&prefix[..count]),
                kentos_kcad::Sniff::Kcad
                    | kentos_kcad::Sniff::KcadDamaged
                    | kentos_kcad::Sniff::Json
            ))
        })()
        .unwrap_or(false);
        if let Some(format) =
            kentos_native_application::cad_open::Format::of(path).filter(|_| !native_content)
        {
            let bytes = kentos_native_application::file_import::read_cad_bytes(path)
                .map_err(|e| HeadlessError::new("file_unreadable", e.message))?;
            let opened = kentos_native_application::cad_open::open_in(
                path,
                &bytes,
                format,
                file_unit,
                &mut kentos_formats::watch::Quiet,
            )
            .map_err(|e| HeadlessError::new(e.code, e.message))?;
            // A DWG or DXF KentOS saved: its own drawing, and a save writes the file again (docs/adr/9501).
            if opened.kept == kentos_native_application::cad_own::Kept::Whole {
                let grids = kentos_native_application::project_grids::find(&opened.document, path);
                let mut session = Self::of(opened.document, Some(path.to_path_buf()), false);
                session.grids = grids;
                return Ok(session);
            }
            if opened.unit.as_ref().is_some_and(|u| u.assumed) {
                return Err(HeadlessError::new(
                    "source_unit_required",
                    "Dosya güvenilir bir birim bildirmiyor. file_unit ile kaynak birimini açıkça seçin veya bilinen bir ölçüyle içe aktarın.",
                ));
            }
            let source = json!({"path":path.display().to_string(), "unit":opened.unit, "report":opened.report});
            let mut session = Self::of(opened.document, None, false);
            session.opened_cad = Some(source);
            return Ok(session);
        }
        if file_unit.is_some() {
            return Err(HeadlessError::new(
                "invalid_input",
                "KCAD dosyasının kaynak birimi değiştirilemez; kayıtlı model uzunlukları metredir. cad.units.change kullanın.",
            ));
        }
        let (doc, legacy) = files::read(path)?;
        // The grids it names found beside it too: a delivery package's izgaralar/ (docs/adr/3580).
        let grids = kentos_native_application::project_grids::find(&doc, path);
        let mut session = Self::of(doc, Some(path.to_path_buf()), legacy);
        session.grids = grids;
        Ok(session)
    }

    /// A drawing from a file's bytes (no path: a save names one).
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, HeadlessError> {
        let (doc, legacy) = files::from_bytes(bytes)?;
        Ok(Self::of(doc, None, legacy))
    }

    fn of(doc: Document, path: Option<PathBuf>, legacy: bool) -> Self {
        Self {
            doc,
            path,
            legacy,
            selection: Vec::new(),
            opened_cad: None,
            group: None,
            jobs: crate::rpc::Jobs::default(),
            grids: Vec::new(),
        }
    }

    /// Explicit session selection; unknown or malformed ids leave the previous selection intact.
    pub fn select(&mut self, given: &Value) -> Result<usize, HeadlessError> {
        let slots = crate::selection::resolve(&self.doc, given)?;
        self.selection = slots.iter().filter_map(|s| self.doc.uid(*s)).collect();
        Ok(self.selection.len())
    }

    /// The session's persistent ids, omitting objects removed since they were selected.
    pub fn selection(&self) -> Vec<String> {
        self.selection
            .iter()
            .filter(|u| self.doc.slot_of(**u).is_some())
            .map(|u| u.to_string())
            .collect()
    }

    /// The document itself, for Rust hosts.
    pub fn document(&self) -> &Document {
        &self.doc
    }

    /// Saves to `path`, or where it was read from, as the kind its name says: a DWG or a DXF that keeps the whole
    /// KentOS document in itself (docs/adr/9501), a `.kcad` v2 otherwise. A v1 file and another program's CAD
    /// drawing are not written over: the drawing goes to a new path. The drawing is clean afterwards; the answer
    /// says where and how much, and for a CAD file what other programs do not see (`report`).
    pub fn save(&mut self, path: Option<&Path>) -> Result<Value, HeadlessError> {
        if self.group.is_some() {
            return Err(HeadlessError::new(
                "busy",
                "Açık bir işlem grubu varken kaydedilmez: önce grubu bitirin ya da iptal edin.",
            ));
        }
        if path.is_some_and(|p| {
            kentos_native_application::cad_open::Format::of(p)
                == Some(kentos_native_application::cad_open::Format::Ncz)
        }) {
            return Err(HeadlessError::new(
                "invalid_file_path",
                "NCZ yalnız okunur. Çizimi .dwg, .dxf ya da .kcad uzantılı bir yola kaydedin.",
            ));
        }
        let target = match (path, &self.path) {
            (Some(p), _) => p.to_path_buf(),
            (None, Some(p)) if !self.legacy => p.clone(),
            (None, Some(p)) => {
                return Err(HeadlessError::new(
                    "legacy_file",
                    format!(
                        "{} eski (v1 JSON) bir dosya; üzerine yazılmaz. KCAD v2 için yeni bir yol verin.",
                        p.display()
                    ),
                ));
            }
            (None, None) => {
                return Err(HeadlessError::new(
                    "no_path",
                    "Çizimin dosyası henüz seçilmedi; .dwg, .dxf ya da .kcad uzantılı bir yol verin.",
                ));
            }
        };
        let source = self
            .opened_cad
            .as_ref()
            .and_then(|o| o["path"].as_str())
            .map(PathBuf::from);
        if let Some(why) = source.and_then(|s| crate::cad_save::over_source(&target, &s)) {
            return Err(HeadlessError::new("source_overwrite", why));
        }
        let revision = self.doc.revision();
        let cad = crate::cad_save::CadFile::of(&target);
        let (bytes, report) = match cad {
            None => (files::write(&self.doc, &target)?, None),
            Some(file) => {
                // Another program's drawing holds what KentOS does not read: it is not replaced by a plain save.
                if crate::file_commands::foreign_cad(&target) {
                    return Err(HeadlessError::new(
                        "source_overwrite",
                        format!(
                            "{} KentOS'un kaydetmediği bir çizim; KentOS'un okumadığı nesneleri kaybolurdu, üzerine yazılmadı. Başka bir ad verin.",
                            target.display()
                        ),
                    ));
                }
                let (bytes, report) = crate::cad_save::write(&self.doc, &target, file)?;
                (bytes, Some(report))
            }
        };
        self.doc.mark_saved(revision);
        self.path = Some(target.clone());
        self.legacy = false;
        let mut answer = json!({
            "path": target.display().to_string(),
            "bytes": bytes,
            "revision": revision.to_string(),
        });
        if let Some(report) = report {
            answer["report"] = serde_json::to_value(report).unwrap_or(Value::Null);
        }
        Ok(answer)
    }

    /// The whole drawing as a DXF R2007 (AC1021) file at `path` (docs/adr/0252),
    /// the desktop's DXF dışa aktar with Tümü: `file.export.dxf` (docs/adr/0253
    /// §10), over a file that is there. An export is not a save: the drawing
    /// stays as dirty as it was. The answer is the command's output.
    pub fn export_dxf(&mut self, path: &Path) -> Result<Value, HeadlessError> {
        self.file_command(
            kentos_commands::FILE_EXPORT_DXF,
            json!({ "path": path.display().to_string(), "overwrite": true }),
        )
    }

    /// The project's sheet book as a PDF at `path` (docs/adr/0252 §3):
    /// `file.export.pdf` (docs/adr/0253 §10) of the sheets named (none: every
    /// sheet, in the book's order), over a file that is there. Rasterization
    /// choices are said in `notes`, the core's findings in `findings`.
    /// An export is not a save.
    pub fn export_pdf(&mut self, path: &Path, sheets: &[String]) -> Result<Value, HeadlessError> {
        let mut input = json!({ "path": path.display().to_string(), "overwrite": true });
        if !sheets.is_empty() {
            input["sheets"] = json!(sheets);
        }
        self.file_command(kentos_commands::FILE_EXPORT_PDF, input)
    }

    /// A file command's execute: its output, or its refusal as the host's error.
    fn file_command(&mut self, command: &str, mut input: Value) -> Result<Value, HeadlessError> {
        dispatch::with_own_file(command, &mut input, self.path.as_deref());
        let answer = crate::file_commands::call(
            &mut self.doc,
            CallEnvelope {
                relax_constraints: false,
                command: command.to_owned(),
                version: None,
                op: kentos_commands::CallOp::Execute,
                input,
                request_id: None,
                expected: None,
            },
        );
        match answer.result {
            CommandResult::Completed { output, .. } => Ok(output),
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => {
                Err(HeadlessError::new(static_code(&error.code), error.message))
            }
            CommandResult::Queued { .. } | CommandResult::Cancelled => {
                Err(HeadlessError::new("file_unwritable", "Dosya yazılmadı."))
            }
        }
    }

    /// A command by the protocol (docs/adr/0253 §4): `envelope` is a
    /// `CallEnvelope`'s JSON, the answer a `CallAnswer`'s.
    pub fn call(&mut self, envelope: Value) -> Result<Value, HeadlessError> {
        let mut envelope = crate::rpc::envelope(&envelope)?;
        dispatch::with_own_file(&envelope.command, &mut envelope.input, self.path.as_deref());
        to_json(&crate::dispatch::call_envelope(
            &mut self.doc,
            None,
            envelope,
        ))
    }

    /// [`Session::call`] for an agent: refused when it names a field the drawing hides from
    /// agents; a file it writes holds none of those fields.
    pub fn call_for_agent(&mut self, envelope: Value) -> Result<Value, HeadlessError> {
        let mut envelope = crate::rpc::envelope(&envelope)?;
        dispatch::with_own_file(&envelope.command, &mut envelope.input, self.path.as_deref());
        to_json(&crate::dispatch::call_envelope_for_agent(
            &mut self.doc,
            None,
            envelope,
        ))
    }

    /// [`Session::start`] for an agent: as [`Session::call_for_agent`] rules.
    pub fn start_for_agent(&mut self, envelope: Value) -> Result<Value, HeadlessError> {
        let mut envelope = crate::rpc::envelope(&envelope)?;
        dispatch::with_own_file(&envelope.command, &mut envelope.input, self.path.as_deref());
        to_json(&self.jobs.start_for_agent(&self.doc, envelope)?)
    }

    /// Starts a command as a job (docs/adr/0253 §9): computed on a copy of
    /// the drawing on another thread; its `JobStatus`.
    pub fn start(&mut self, envelope: Value) -> Result<Value, HeadlessError> {
        let mut envelope = crate::rpc::envelope(&envelope)?;
        dispatch::with_own_file(&envelope.command, &mut envelope.input, self.path.as_deref());
        to_json(&self.jobs.start(&self.doc, envelope))
    }

    /// A job as it is now; once computed, its write is in the drawing.
    pub fn job(&mut self, id: &str) -> Result<Value, HeadlessError> {
        to_json(&self.jobs.status(&mut self.doc, id)?)
    }

    /// Waits for a job; its write is in the drawing then.
    pub fn wait(&mut self, id: &str) -> Result<Value, HeadlessError> {
        to_json(&self.jobs.wait(&mut self.doc, id)?)
    }

    /// Asks a job to stop; refused once written (`already_committed`).
    pub fn cancel(&mut self, id: &str) -> Result<Value, HeadlessError> {
        to_json(&self.jobs.cancel(&mut self.doc, id)?)
    }

    /// The drawing's journal (`kentos.replay/1`, docs/adr/0253 §3).
    pub fn journal(&self) -> Value {
        serde_json::to_value(kentos_native_application::replay::journal_of(&self.doc))
            .unwrap_or(Value::Null)
    }

    /// Runs a journal's commands again on this drawing; the report. A row
    /// that wrote a file is planned again and compared, not written.
    pub fn replay(&mut self, journal: Value) -> Result<Value, HeadlessError> {
        let journal: kentos_commands::ReplayJournal =
            serde_json::from_value(journal).map_err(|e| {
                HeadlessError::new(
                    "invalid_input",
                    format!("kayıt bir kentos.replay/1 kaydı olarak okunamadı: {e}"),
                )
            })?;
        to_json(&kentos_native_application::replay::replay_with(
            &mut self.doc,
            None,
            &journal,
            &mut crate::file_commands::replay_row,
        ))
    }

    /// The `.kcad` v2 bytes of the drawing as it is now, verified.
    pub fn to_bytes(&self) -> Result<Vec<u8>, HeadlessError> {
        kentos_kcad::encode_verified(&self.doc.to_snapshot_v2()).map_err(|e| {
            HeadlessError::new(
                "file_unwritable",
                format!("çizim KCAD v2'ye yazılamadı: {e}"),
            )
        })
    }

    /// Runs a catalog command (see [`crate::dispatch::run`]).
    pub fn run(
        &mut self,
        command: &str,
        version: Option<u32>,
        op: Op,
        mut input: Value,
    ) -> Result<Value, HeadlessError> {
        dispatch::with_own_file(command, &mut input, self.path.as_deref());
        dispatch::run(&mut self.doc, command, version, op, input)
    }

    /// The drawing's name, revision, dirty flag, settings and active layer
    /// ([`crate::rpc::summary`]), with the file it came from.
    pub fn summary(&self) -> Value {
        let mut summary = crate::rpc::summary(&self.doc);
        if let Some(fields) = summary.as_object_mut() {
            if let Some(path) = &self.path {
                fields.insert("path".into(), json!(path.display().to_string()));
            }
            fields.insert("legacy".into(), json!(self.legacy));
            if let Some(source) = &self.opened_cad {
                fields.insert("openedCad".into(), source.clone());
            }
            // Docs/adr/3580: the grids the project names and where opening found them.
            if !self.grids.is_empty() {
                let grids: Vec<Value> = self
                    .grids
                    .iter()
                    .map(|g| json!({"name": g.name, "sha256": g.sha256, "kind": g.kind.name(), "setting": g.setting, "place": g.place.name()}))
                    .collect();
                fields.insert("grids".into(), Value::Array(grids));
            }
        }
        summary
    }

    /// The layer tree (groups and layers, their styles and flags).
    pub fn layers(&self) -> &[LayerNode] {
        self.doc.layers().nodes()
    }

    /// The block definitions in the drawing's order (docs/adr/0144).
    pub fn blocks(&self) -> Vec<&kentos_commands::BlockDefinition> {
        self.doc.blocks().iter().map(|b| &**b).collect()
    }

    /// The associative arrays in the order they were made (docs/adr/0300).
    pub fn arrays(&self) -> Vec<&kentos_commands::AssocArray> {
        self.doc.arrays().iter().map(|a| &**a).collect()
    }

    /// The constraints and the parameter table (docs/adr/0334).
    pub fn constraints(&self) -> &kentos_commands::ConstraintSet {
        self.doc.constraints()
    }

    /// A page of objects.
    pub fn entities(
        &self,
        layer: Option<String>,
        kinds: Option<Vec<String>>,
        bbox: Option<Bounds>,
        after: Option<String>,
        limit: Option<usize>,
    ) -> Result<Page<'_>, HeadlessError> {
        Ok(query::page(
            &self.doc,
            &Filter {
                layer,
                kinds,
                bbox,
                after,
                limit,
            },
        )?)
    }

    /// One object by its persistent id, as the wire carries it.
    pub fn entity(&self, uid: &str) -> Result<Value, HeadlessError> {
        let slot = query::slot_of(&self.doc, uid)?;
        let e = self.doc.get(slot).ok_or_else(|| {
            HeadlessError::new(
                "unknown_object",
                format!("{uid} kimlikli nesne bu çizimde yok."),
            )
        })?;
        Ok(json!({ "uid": uid, "stamp": self.doc.stamp(slot), "entity": e }))
    }

    /// An object's area, length and box.
    pub fn measure(&self, uid: &str) -> Result<Measure, HeadlessError> {
        Ok(query::measure(&self.doc, uid)?)
    }

    /// An object's measures taken by `method` (docs/adr/0256 §4).
    pub fn measure_by(&self, uid: &str, method: query::Method) -> Result<Measure, HeadlessError> {
        Ok(query::measure_by(&self.doc, uid, method)?)
    }

    /// Many objects' measures taken by `method`, at most [`query::MEASURE_MAX`].
    pub fn measure_many(
        &self,
        uids: &[String],
        method: query::Method,
    ) -> Result<query::Measures, HeadlessError> {
        Ok(query::measure_many(&self.doc, uids, method)?)
    }

    /// Undoes the last step; its name, or none when there is nothing to undo.
    pub fn undo(&mut self) -> Option<String> {
        self.doc.undo()
    }

    /// Redoes the last undone step; its name, or none.
    pub fn redo(&mut self) -> Option<String> {
        self.doc.redo()
    }

    /// Undo with an explicit conflict instead of overwriting a later paper edit.
    pub fn try_undo(&mut self) -> Result<Option<String>, HeadlessError> {
        if let Some(problem) = self.doc.sheet_history_problem(false) {
            return Err(HeadlessError::new("sheet_history_conflict", problem));
        }
        Ok(self.undo())
    }

    /// Redo with the same paper ownership check.
    pub fn try_redo(&mut self) -> Result<Option<String>, HeadlessError> {
        if let Some(problem) = self.doc.sheet_history_problem(true) {
            return Err(HeadlessError::new("sheet_history_conflict", problem));
        }
        Ok(self.redo())
    }

    /// Whether the writes relax the constraints (docs/adr/0337 §1): on until set off.
    pub fn relax(&mut self, on: bool) {
        self.doc.set_relax(if on {
            kentos_domain::Relax::On
        } else {
            kentos_domain::Relax::Off
        });
    }

    /// Opens a group: every command until [`end_group`](Self::end_group) is
    /// one undo step named `label`; [`cancel_group`](Self::cancel_group)
    /// takes all of it back.
    pub fn begin_group(&mut self, label: &str) -> Result<(), HeadlessError> {
        if self.group.is_some() {
            return Err(HeadlessError::new(
                "busy",
                "Zaten açık bir işlem grubu var; iç içe grup yok.",
            ));
        }
        self.group = Some(self.doc.begin_group(label));
        Ok(())
    }

    /// Closes the open group as one undo step; false when none was open.
    pub fn end_group(&mut self) -> bool {
        match self.group.take() {
            Some(g) => {
                self.doc.end_group(g);
                true
            }
            None => false,
        }
    }

    /// Takes back everything the open group wrote; false when none was open.
    pub fn cancel_group(&mut self) -> bool {
        match self.group.take() {
            Some(g) => {
                self.doc.cancel_group(g);
                true
            }
            None => false,
        }
    }
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<Value, HeadlessError> {
    serde_json::to_value(value).map_err(|e| {
        HeadlessError::new("unwritable_result", format!("yanıt JSON'a yazılamadı: {e}"))
    })
}

/// A command's code as the host's error code (the host's codes are static).
fn static_code(code: &str) -> &'static str {
    kentos_commands::codes::info(code).map_or("file_unwritable", |c| c.code)
}

/// A headless drawing as the agents' tools' host (docs/adr/8056 §2): the drawing's requests as an agent may see
/// them, the session's own selection.
impl crate::agent_tools::Host for Session {
    fn request(&mut self, method: &str, params: &Value) -> Result<Value, HeadlessError> {
        if method == "selection" {
            return Ok(serde_json::json!({ "uids": self.selection() }));
        }
        crate::rpc::call_for_agent(
            &mut self.doc,
            Some(&mut self.jobs),
            self.path.as_deref(),
            method,
            params,
        )
    }
}
