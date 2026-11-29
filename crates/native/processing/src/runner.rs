//! Runs processing tools (the web's `processing/runner.ts`): validate →
//! resolve what depends on the host (objects to ids, layers to a target) →
//! run the tool over the document as it is → apply its change set as one
//! undo step → record history.

use std::collections::{BTreeMap, HashSet};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use kentos_commands::Entity;
use kentos_domain::{Document, NewLayer, Slot, default_style};
use kentos_expression::world::{World, WorldLayer};
use kentos_expression::{Schema, Unit, Variable, compile_with};
use serde_json::{Value, json};

use crate::expression::{EntityObjects, Evaluation, preview_expression};
use crate::features::{
    Host, InputSummary, Scene, resolve_features, resolve_layers, summarize_features,
    summarize_file, summarize_layers,
};
use crate::geometry::RunGeometry;
use crate::parameters::{Issue, file_table, is_visible, stored_value, validate_with};
use crate::text::{fold_turkish, trim_white};
use crate::types::{
    ChangeSet, Defaults, FeatureSet, Feedback, LayerSet, NewLayerStyle, ParamKind, Resolved,
    RunContext, RunFn, RunResult, Target, TargetLayer, Tool, ToolLayer, Values,
};
use crate::values::{FeaturesValue, LayerValue, Scope};

/// Runs kept in history, newest first.
pub const HISTORY_LIMIT: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
}

/// A message from a tool (`feedback.info`, `warn`) or about skipped changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    pub level: Level,
    pub text: String,
}

impl LogLine {
    pub fn warn(text: String) -> Self {
        Self {
            level: Level::Warn,
            text,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ok,
    Error,
    Canceled,
}

/// A run in history (the web's `RunRecord`).
#[derive(Clone, Debug, PartialEq)]
pub struct RunRecord {
    pub seq: u64,
    pub tool_id: String,
    pub label: String,
    /// The values as entered, for "run again".
    pub values: Values,
    /// When it started, ms since the Unix epoch.
    pub started: u64,
    pub ms: u64,
    pub status: Status,
    pub summary: String,
    /// Objects the run created.
    pub added: Vec<Slot>,
    /// Objects it changed or selected ("Sonuçları seç" when nothing was added).
    pub touched: Vec<Slot>,
    /// Where it ran; none when it did not start.
    pub target: Option<Target>,
    /// What flowed through it, counted when it ended (docs/adr/0529 §2): the objects its features inputs
    /// resolved to, and the distinct objects it made, changed or chose. A model's `records_in` adds its steps'.
    pub records_in: u64,
    pub records_out: u64,
    /// A model's steps as they ran, in order (docs/adr/0529 §2); empty for a tool.
    pub steps: Vec<StepRecord>,
    /// The run in words as it was prepared (docs/adr/9179): each features input as it resolved (the selection named
    /// by its layer), each number with its unit, each choice as its option says it and each layer it wrote, new or
    /// there already. Empty when it never got that far.
    pub words: Vec<String>,
}

/// One step of a model as it ran: the tool, what flowed through it and how long it took.
#[derive(Clone, Debug, PartialEq)]
pub struct StepRecord {
    pub id: String,
    pub tool_id: String,
    pub label: String,
    pub records_in: u64,
    pub records_out: u64,
    pub ms: u64,
    pub summary: String,
}

/// How a run ended. A run ends once and `Ok` is its usual end: boxing the
/// result would only add an allocation.
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum Outcome {
    /// It ran; `edited`: the drawing changed (there is something to undo).
    Ok {
        result: RunResult,
        added: Vec<Slot>,
        /// The objects it changed and those it chose, without repeats.
        touched: Vec<Slot>,
        /// The objects it changed (not those it only chose).
        updated: Vec<Slot>,
        edited: bool,
        record: RunRecord,
    },
    /// It did not start: the values have problems.
    Invalid { issues: Vec<Issue> },
    /// It started and failed, or was stopped (`status`), and the drawing is as it was.
    Stopped {
        status: Status,
        message: String,
        record: RunRecord,
    },
}

/// Input size (objects) from which a job goes to the background (the web's `WORKER_THRESHOLD`).
pub const WORKER_THRESHOLD: usize = 2000;

/// A run resolved against the host and ready to compute (the web's
/// `RunJob`): the tool, its values, each features input as the ids it
/// resolved to, the layers it writes to and the selection, all owned, so
/// the computation can go to another thread ([`Runner::compute`]).
#[derive(Clone)]
pub struct Job {
    pub tool: Tool,
    /// Where it runs: here (as prepared), or in the background; the history records it.
    pub target: Target,
    values: Values,
    silent: bool,
    started: (u64, Instant),
    inputs: BTreeMap<String, Input>,
    /// The `layers` parameters' layers (docs/adr/0217 §7): each layer's id, name and objects, in the tree's order.
    layer_inputs: BTreeMap<String, Vec<(String, String, Vec<Slot>)>>,
    layers: BTreeMap<String, TargetLayer>,
    /// Layers the run writes to that do not exist yet: their names, looks and
    /// the layer each goes right above (none: last).
    new_layers: BTreeMap<String, NewLayerPlan>,
    selection: Vec<Slot>,
    /// The `@` values its expressions read (docs/adr/0214 §2.3), taken when it was prepared.
    variables: Vec<Variable>,
    /// The raster tools' analysis environment (docs/adr/0643 §1), taken when it was prepared.
    environment: Option<kentos_raster::env::Environment>,
    run: RunFn,
}

/// A features input as prepared: its objects, its description and, when its scope is a layer, that layer
/// (`FeatureSet::layer_id`: a run adds to it, docs/adr/0216 §3).
#[derive(Clone, Debug)]
struct Input {
    ids: Vec<Slot>,
    description: String,
    layer: Option<String>,
    /// How many of its objects each parameter that acts on only some of them acts on ([`crate::types::ActsOn`]).
    acting: BTreeMap<String, usize>,
}

/// The parameters that act on only some of `input`'s objects, with their rule (docs/adr/9333).
fn acting_on<'t>(tool: &'t Tool, input: &str) -> Vec<crate::features::Acting<'t>> {
    tool.parameters
        .iter()
        .filter_map(|q| {
            let a = q.acts_on.as_ref().filter(|a| a.input == input)?;
            Some((q.name.as_str(), a.object))
        })
        .collect()
}

/// A layer the run creates on apply: its name, its look and the layer it goes right above or below.
#[derive(Clone, Debug)]
struct NewLayerPlan {
    name: String,
    style: NewLayerStyle,
    above: Option<String>,
    below: Option<String>,
}

impl Job {
    /// The run in words as it was prepared ([`RunRecord::words`]).
    fn words(&self) -> Vec<String> {
        let mut out = Vec::new();
        for p in &self.tool.parameters {
            let given = self
                .values
                .get(&p.name)
                .cloned()
                .or_else(|| match &p.default {
                    Some(crate::types::DefaultValue::Value(v)) => Some(v.clone()),
                    _ => None,
                });
            // A parameter that acts on only some of its input's objects (docs/adr/9333): not used when the input held
            // none of them; when it held others too, a choice other than theirs says how many it reached.
            let acted = p.acts_on.as_ref().and_then(|a| {
                let input = self.inputs.get(&a.input).filter(|i| !i.ids.is_empty())?;
                Some((
                    a,
                    input.acting.get(&p.name).copied().unwrap_or(0),
                    input.ids.len(),
                ))
            });
            if let Some((a, 0, _)) = acted {
                out.push(format!(
                    "{}: kullanılmadı ({}; nesneler {})",
                    p.label, a.none, a.others
                ));
                continue;
            }
            match &p.kind {
                ParamKind::Features { .. } => {
                    if let Some(i) = self.inputs.get(&p.name) {
                        out.push(format!("{}: {}", p.label, i.description));
                    }
                }
                ParamKind::Number { unit, .. } => {
                    if let Some(n) = given.as_ref().and_then(serde_json::Value::as_f64) {
                        let unit = if unit.is_empty() {
                            String::new()
                        } else {
                            format!(" {unit}")
                        };
                        out.push(format!("{}: {}{unit}", p.label, crate::text::js_number(n)));
                    }
                }
                ParamKind::Choice { options, .. } => {
                    if let Some(o) = given
                        .as_ref()
                        .and_then(serde_json::Value::as_str)
                        .and_then(|v| options.iter().find(|o| o.value == v))
                    {
                        let reach = acted
                            .filter(|(a, n, all)| {
                                n < all && a.otherwise.as_deref() != Some(o.value.as_str())
                            })
                            .map(|(a, n, all)| {
                                format!(
                                    " ({}; öbür {} nesne {})",
                                    a.some.replace("{n}", &n.to_string()),
                                    all - n,
                                    a.others
                                )
                            })
                            .unwrap_or_default();
                        out.push(format!("{}: {}{reach}", p.label, o.label));
                    }
                }
                ParamKind::Layer { .. } => {
                    if let Some(t) = self.layers.get(&p.name).filter(|t| !t.name.is_empty()) {
                        let how = if t.is_new {
                            "yeni katman"
                        } else {
                            "var olan katmana yazıldı"
                        };
                        out.push(format!("{}: “{}” ({how})", p.label, t.name));
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// Objects the features inputs resolved to: the web's input size, from
    /// which [`WORKER_THRESHOLD`] sends a job to the background.
    pub fn size(&self) -> usize {
        self.inputs.values().map(|i| i.ids.len()).sum::<usize>()
            + self
                .layer_inputs
                .values()
                .flatten()
                .map(|(_, _, ids)| ids.len())
                .sum::<usize>()
    }
}

/// What preparing a run gave.
pub enum Prepared {
    /// Ready to compute.
    Ready(Job),
    /// It cannot start: invalid values, nothing to run on, nowhere to run here.
    Done(Outcome),
}

/// Where a scope looked, as the refusal of an input whose objects are all on locked layers says it.
fn locked_where(scope: &Scope) -> &'static str {
    match scope {
        Scope::Selection => "seçili nesnelerin",
        Scope::Visible => "görünen alandaki nesnelerin",
        Scope::All => "görünen katmanlardaki nesnelerin",
        Scope::Layer(_) | Scope::Ids(_) => "bu katmandaki nesnelerin",
    }
}

fn empty_input_message(label: &str, scope: &Scope) -> String {
    match scope {
        Scope::Selection => format!(
            "“{label}”: seçili nesneler arasında uygun nesne yok. Önce nesneleri seçin ya da kapsamı değiştirin."
        ),
        Scope::Visible => format!(
            "“{label}”: görünen alanda uygun nesne yok. Görünümü kaydırın ya da kapsamı değiştirin."
        ),
        Scope::Layer(_) => {
            format!("“{label}”: bu katmanda uygun nesne yok. Başka bir katman seçin.")
        }
        Scope::All | Scope::Ids(_) => format!("“{label}”: uygun nesne yok."),
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Ids once each, in the order first given.
fn distinct(ids: impl IntoIterator<Item = Slot>) -> Vec<Slot> {
    let mut seen = HashSet::new();
    ids.into_iter().filter(|id| seen.insert(*id)).collect()
}

/// Messages and progress of one run.
struct Collect<'a> {
    log: &'a mut Vec<LogLine>,
    canceled: bool,
    /// Where its progress goes, per thousand; none: dropped.
    progress: Option<kentos_native_application::processing_host::ProgressSink>,
    /// The host's stop, asked while the tool runs (docs/adr/0551 §4).
    stop: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    files: Option<std::sync::Arc<dyn crate::files::Files>>,
}

impl Feedback for Collect<'_> {
    fn progress(&mut self, fraction: f64, _label: &str) {
        if let Some(sink) = &self.progress
            && fraction.is_finite()
        {
            sink((fraction.clamp(0.0, 1.0) * 1000.0).round() as u64, 1000);
        }
    }

    fn info(&mut self, message: String) {
        self.log.push(LogLine {
            level: Level::Info,
            text: message,
        });
    }

    fn warn(&mut self, message: String) {
        self.log.push(LogLine::warn(message));
    }

    fn canceled(&self) -> bool {
        self.canceled
            || self
                .stop
                .as_ref()
                .is_some_and(|s| s.load(std::sync::atomic::Ordering::Relaxed))
    }

    fn files(&self) -> Option<std::sync::Arc<dyn crate::files::Files>> {
        self.files.clone()
    }
}

/// A `layers` value's ids; none when it is not a list of texts.
fn layer_ids(v: &Value) -> Option<Vec<String>> {
    v.as_array()?
        .iter()
        .map(|id| id.as_str().map(str::to_owned))
        .collect()
}

/// A new layer's id from its name (`islem-merkez`): the folded name's
/// letters and digits, “-” for every other run; “-2”, then “-2-3” …
/// appended while `taken` says it is taken (as the web does).
/// The values a history record keeps: a file's name and path, not its rows
/// (as the last values keep them, `stored_value`; Yeniden aç reads the file
/// again), so that a run of a big table does not copy it into the history.
fn kept_values(tool: &Tool, values: &Values) -> Values {
    values
        .iter()
        .map(|(k, v)| {
            let kept = match tool.parameters.iter().find(|p| &p.name == k) {
                Some(def) => stored_value(def, v),
                None => v.clone(),
            };
            (k.clone(), kept)
        })
        .collect()
}

pub fn new_layer_id(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut slug = String::new();
    let mut gap = false;
    for c in fold_turkish(name).to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            slug.push(c);
            gap = false;
        } else if !gap {
            slug.push('-');
            gap = true;
        }
    }
    let mut id = format!("islem-{slug}");
    let mut k = 2;
    while taken(&id) {
        id = format!("{id}-{k}");
        k += 1;
    }
    id
}

/// A name for a node among these: the name, or with “ (2)”, “ (3)” … when a
/// node there has it (folded, the web's `freeName`).
pub fn free_name<'a>(name: &str, siblings: impl Iterator<Item = &'a str> + Clone) -> String {
    let mut out = name.to_owned();
    let mut k = 2;
    while siblings
        .clone()
        .any(|s| fold_turkish(s) == fold_turkish(&out) && !fold_turkish(&out).is_empty())
    {
        out = format!("{name} ({k})");
        k += 1;
    }
    out
}

/// A new-layer value reuses a layer that already has that name (running a
/// tool twice keeps writing to the same "Köşe noktaları"); otherwise it
/// gets an id now and is created on apply.
pub fn resolve_layer(doc: &Document, v: &LayerValue) -> TargetLayer {
    let layers = doc.layers();
    match v {
        LayerValue::Existing(id) => TargetLayer {
            id: id.clone(),
            name: layers
                .get(id)
                .map_or_else(|| id.clone(), |l| l.name.clone()),
            is_new: false,
        },
        LayerValue::New(name) => {
            let name = trim_white(name).to_owned();
            let folded = fold_turkish(&name);
            if let Some(same) = layers
                .leaves()
                .into_iter()
                .find(|l| fold_turkish(&l.name) == folded)
            {
                return TargetLayer {
                    id: same.id.clone(),
                    name: same.name.clone(),
                    is_new: false,
                };
            }
            TargetLayer {
                id: new_layer_id(&name, |id| layers.get(id).is_some()),
                name,
                is_new: true,
            }
        }
    }
}

/// The processing runner: history, and the run itself.
#[derive(Default)]
pub struct Runner {
    history: Vec<RunRecord>,
    seq: u64,
    canceled: bool,
    /// The host's stop (a job's Durdur), read by the running tool as it goes (docs/adr/0551 §4).
    stop: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// Where the running tool's own progress goes (a job's counters, docs/adr/8057 §27): none, it is dropped.
    progress: Option<kentos_native_application::processing_host::ProgressSink>,
    /// The host's files for the runs that read and write them (the headless server's, docs/adr/0515).
    files: Option<std::sync::Arc<dyn crate::files::Files>>,
    /// The raster tools' analysis environment its runs take (docs/adr/0643 §1); a model's steps too.
    pub environment: Option<kentos_raster::env::Environment>,
}

impl std::fmt::Debug for Runner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Runner")
            .field("history", &self.history)
            .field("seq", &self.seq)
            .field("canceled", &self.canceled)
            .field("stop", &self.stop.is_some())
            .field("progress", &self.progress.is_some())
            .field("files", &self.files.is_some())
            .finish()
    }
}

impl Runner {
    pub fn new() -> Self {
        Self::default()
    }

    /// A runner whose runs read and write through `files`.
    pub fn with_files(files: std::sync::Arc<dyn crate::files::Files>) -> Self {
        Runner {
            files: Some(files),
            ..Self::default()
        }
    }

    /// The runs of this runner end when `stop` is set: a tool that polls its feedback stops at its next question,
    /// the drawing is as it was and the run is recorded as canceled (a model stops between steps and inside one).
    pub fn with_stop(mut self, stop: std::sync::Arc<std::sync::atomic::AtomicBool>) -> Self {
        self.stop = Some(stop);
        self
    }

    /// The running tool's own progress goes to `sink` (per thousand): a job's counters, so an agent asking `job` sees
    /// how far an extension's Python tool is (docs/adr/8057 §27).
    pub fn with_progress(
        mut self,
        sink: kentos_native_application::processing_host::ProgressSink,
    ) -> Self {
        self.progress = Some(sink);
        self
    }

    /// Whether the host's stop was set.
    pub fn stop_asked(&self) -> bool {
        self.stop
            .as_ref()
            .is_some_and(|s| s.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// Runs so far, newest first.
    pub fn history(&self) -> &[RunRecord] {
        &self.history
    }

    pub fn validate(&self, tool: &Tool, values: &Values, doc: &Document) -> Vec<Issue> {
        let mut issues = validate_with(tool, values, doc.layers(), &doc.settings().networks);
        issues.extend(metres_in_degrees(tool, values, doc));
        issues
    }

    /// What each features parameter resolves to now ("12 kapalı alan; seçili
    /// nesneler"), and each chosen file's table (its columns as the fields a
    /// field parameter offers, docs/adr/0200 §6).
    pub fn describe_inputs(
        &self,
        tool: &Tool,
        values: &Values,
        scene: &dyn Scene,
    ) -> BTreeMap<String, InputSummary> {
        let mut out = BTreeMap::new();
        for p in &tool.parameters {
            match &p.kind {
                ParamKind::Features { kinds, .. } => {
                    if let Some(fv) = values.get(&p.name).and_then(FeaturesValue::read) {
                        out.insert(
                            p.name.clone(),
                            summarize_features(
                                &fv,
                                kinds.as_deref(),
                                scene,
                                &acting_on(tool, &p.name),
                            ),
                        );
                    }
                }
                ParamKind::File { .. } => {
                    if let Some((header, rows)) = values.get(&p.name).and_then(file_table) {
                        out.insert(p.name.clone(), summarize_file(&header, &rows));
                    }
                }
                ParamKind::Layers { .. } => {
                    if let Some(ids) = values.get(&p.name).and_then(layer_ids) {
                        out.insert(p.name.clone(), summarize_layers(&ids, scene));
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// How an expression parameter works out on the objects it reads, for
    /// the dialog; none when it is empty or does not compile (the field says why).
    pub fn preview_expression(
        &self,
        tool: &Tool,
        values: &Values,
        name: &str,
        scene: &dyn Scene,
    ) -> Option<String> {
        let def = tool.parameters.iter().find(|p| p.name == name)?;
        let ParamKind::Expression { returns, of, .. } = &def.kind else {
            return None;
        };
        let src = trim_white(values.get(name)?.as_str()?);
        // İşlemler measures in metres, as its own numbers do (docs/adr/0165 §2).
        let schema = Schema {
            fields: Vec::new(),
            variables: scene.variables(),
            world: true,
            relations: false,
            unit: Unit::METRE,
            externals: crate::external::expressions(),
        };
        let expr = compile_with(src, &schema).ok()?;
        let input = tool
            .parameters
            .iter()
            .find(|p| Some(&p.name) == of.as_ref())?;
        let ParamKind::Features { kinds, .. } = &input.kind else {
            return None;
        };
        let fv = values.get(&input.name).and_then(FeaturesValue::read)?;
        let set = resolve_features(&fv, kinds.as_deref(), scene);
        // A raster's expression runs cell by cell in the raster core (docs/adr/0233 §3): no object to preview it on.
        if only_rasters(&set.entities) {
            return None;
        }
        let doc = scene.doc();
        let layer_name = |id: &str| {
            doc.layers()
                .get(id)
                .map_or_else(|| id.to_owned(), |l| l.name.clone())
        };
        // The layers it looks at (docs/adr/0214 §3), read through the scene's store when it has one.
        let looked_at = world_layers([&expr], &set.entities, doc);
        let own_store = scene.store().is_none().then(|| {
            RunGeometry::of(
                set.entities
                    .iter()
                    .copied()
                    .chain(looked_at.iter().flat_map(|(_, l)| l.iter().copied())),
            )
        });
        let store = scene.store().or(own_store.as_ref().map(RunGeometry::store));
        let layer_objects: Vec<(String, EntityObjects)> = looked_at
            .iter()
            .map(|(name, list)| (name.clone(), EntityObjects::new(list, &layer_name, store)))
            .collect();
        let world = World {
            layers: layer_objects
                .iter()
                .map(|(name, o)| WorldLayer {
                    name: name.clone(),
                    ids: o.ids(),
                    objects: o,
                })
                .collect(),
            store,
        };
        let how = Evaluation {
            layer_name: &layer_name,
            store,
            world: (!looked_at.is_empty()).then_some(&world),
            // The window's preview asks no extension's process.
            externals: None,
        };
        (!src.is_empty()).then(|| preview_expression(&expr, &set.entities, *returns, &how))
    }

    /// Objects the features inputs resolve to now.
    pub fn input_size(&self, tool: &Tool, values: &Values, scene: &dyn Scene) -> usize {
        self.describe_inputs(tool, values, scene)
            .values()
            .map(|s| s.count)
            .sum()
    }

    /// Asks the running tool to stop (models stop between steps).
    pub fn cancel(&mut self) {
        self.canceled = true;
    }

    pub fn canceling(&self) -> bool {
        self.canceled
    }

    /// Adds a history record (runs record themselves; a model adds one for all its steps).
    pub fn add_record(&mut self, mut r: RunRecord) -> RunRecord {
        self.seq += 1;
        r.seq = self.seq;
        self.history.insert(0, r.clone());
        self.history.truncate(HISTORY_LIMIT);
        r
    }

    #[allow(clippy::too_many_arguments)]
    fn record(
        &mut self,
        silent: bool,
        tool: &Tool,
        values: &Values,
        started: (u64, Instant),
        status: Status,
        summary: String,
        added: Vec<Slot>,
        touched: Vec<Slot>,
        target: Option<Target>,
        records_in: u64,
        words: Vec<String>,
    ) -> RunRecord {
        let records_out = distinct(added.iter().chain(touched.iter()).copied()).len() as u64;
        let r = RunRecord {
            seq: 0,
            tool_id: tool.id.clone(),
            label: tool.label.clone(),
            values: kept_values(tool, values),
            started: started.0,
            ms: started.1.elapsed().as_millis() as u64,
            status,
            summary,
            added,
            touched,
            target,
            records_in,
            records_out,
            steps: Vec::new(),
            words,
        };
        if silent { r } else { self.add_record(r) }
    }

    /// Runs `tool` with `values` on the host's drawing. `silent`: no history
    /// record (a model records itself once, not each step). Messages go to
    /// `log`. The three steps at once: [`Runner::prepare`], [`Runner::compute`]
    /// on the host's drawing, [`Runner::finish`].
    pub fn run(
        &mut self,
        host: &mut dyn Host,
        tool: &Tool,
        values: &Values,
        silent: bool,
        log: &mut Vec<LogLine>,
    ) -> Outcome {
        match self.prepare(host, tool, values, silent, log) {
            Prepared::Ready(job) => self.complete(host, job, log),
            Prepared::Done(outcome) => outcome,
        }
    }

    /// Computes a prepared job on the host's drawing and finishes it, here
    /// and now: [`Runner::compute`], then [`Runner::finish`].
    pub fn complete(&mut self, host: &mut dyn Host, job: Job, log: &mut Vec<LogLine>) -> Outcome {
        let (result, canceled) = {
            let mut feedback = Collect {
                log: &mut *log,
                canceled: self.canceled,
                progress: self.progress.clone(),
                stop: self.stop.clone(),
                files: self.files.clone(),
            };
            // A stop asked before the tool starts ends the run without it.
            let result = if feedback.canceled() {
                RunResult::default()
            } else {
                Self::compute(&job, host.doc(), &mut feedback)
            };
            (result, feedback.canceled())
        };
        self.finish(host, job, result, canceled, log)
    }

    /// Validates the values and resolves what depends on the host (the
    /// objects of each features input, the layers written to, the
    /// selection) into a job; or how the run ended when it cannot start.
    /// Notes on what resolving left out go to `log`.
    pub fn prepare(
        &mut self,
        host: &dyn Scene,
        tool: &Tool,
        values: &Values,
        silent: bool,
        log: &mut Vec<LogLine>,
    ) -> Prepared {
        let issues = self.validate(tool, values, host.doc());
        if !issues.is_empty() {
            return Prepared::Done(Outcome::Invalid { issues });
        }
        let started = (now_ms(), Instant::now());
        // Resolve what depends on the host: objects to ids, layers to a
        // target (new layers are made only on apply).
        let mut inputs: BTreeMap<String, Input> = BTreeMap::new();
        let mut layer_inputs: BTreeMap<String, Vec<(String, String, Vec<Slot>)>> = BTreeMap::new();
        let mut layers: BTreeMap<String, TargetLayer> = BTreeMap::new();
        let mut new_layers: BTreeMap<String, NewLayerPlan> = BTreeMap::new();
        // What resolving the inputs left out, said once the run starts.
        let mut notes: Vec<String> = Vec::new();
        // Every input that cannot run is said in one go (GIS-014): the user mends them all at once.
        let mut stopped: Vec<Issue> = Vec::new();
        {
            let scene: &dyn Scene = host;
            let doc = scene.doc();
            for p in &tool.parameters {
                let v = values.get(&p.name).unwrap_or(&Value::Null);
                if !is_visible(p, values) || v.is_null() {
                    continue;
                }
                match &p.kind {
                    ParamKind::Features { kinds, writes, .. } => {
                        let Some(fv) = FeaturesValue::read(v) else {
                            continue;
                        };
                        let set = resolve_features(&fv, kinds.as_deref(), scene);
                        let mut entities = set.entities;
                        let is_locked = |e: &Entity| doc.layers().is_locked(&e.base().layer_id);
                        let is_ids = matches!(fv.scope, Scope::Ids(_));
                        // A tool that changes its input does not get objects it may not change.
                        let locked = if *writes {
                            entities.iter().filter(|e| is_locked(e)).count()
                        } else {
                            0
                        };
                        if locked > 0 {
                            entities.retain(|e| !is_locked(e));
                            if entities.is_empty() && !p.optional && !is_ids {
                                stopped.push(Issue {
                                        param: Some(p.name.clone()),
                                        message: format!(
                                            "“{}”: {} hepsi kilitli katmanda. Kilidi Katmanlar panelinden açın.",
                                            p.label,
                                            locked_where(&fv.scope)
                                        ),
                                    });
                                continue;
                            }
                            notes.push(format!(
                                "“{}”: {locked} nesne kilitli katmanda olduğu için işleme alınmadı.",
                                p.label
                            ));
                        }
                        // Running on nothing is a mistake worth stopping (usually: nothing selected); an
                        // empty output passed along a model is not, nor an input that may be empty (a
                        // layer a run may only add to, docs/adr/0216 §3).
                        if entities.is_empty() && !p.optional && !p.allow_empty && !is_ids {
                            stopped.push(Issue {
                                param: Some(p.name.clone()),
                                message: empty_input_message(&p.label, &fv.scope),
                            });
                            continue;
                        }
                        let acting = acting_on(tool, &p.name)
                            .into_iter()
                            .map(|(name, acts)| {
                                (name.to_owned(), entities.iter().filter(|e| acts(e)).count())
                            })
                            .collect();
                        inputs.insert(
                            p.name.clone(),
                            Input {
                                ids: entities.iter().map(|e| Slot(e.base().id)).collect(),
                                description: set.description,
                                layer: set.layer_id,
                                acting,
                            },
                        );
                    }
                    // A list of layers (docs/adr/0217 §7): read in the tree's order; a locked layer's objects are not taken.
                    ParamKind::Layers { .. } => {
                        let Some(ids) = layer_ids(v) else {
                            continue;
                        };
                        let sets = resolve_layers(&ids, scene);
                        let (taken, locked): (Vec<_>, Vec<_>) = sets
                            .into_iter()
                            .partition(|l| !doc.layers().is_locked(&l.id));
                        let left: usize = locked.iter().map(|l| l.entities.len()).sum();
                        if left > 0 {
                            notes.push(format!(
                                "“{}”: {left} nesne kilitli katmanda olduğu için işleme alınmadı.",
                                p.label
                            ));
                        }
                        let count: usize = taken.iter().map(|l| l.entities.len()).sum();
                        if count == 0 && !p.optional {
                            stopped.push(Issue {
                                param: Some(p.name.clone()),
                                message: format!(
                                    "“{}”: seçilen katmanlarda uygun nesne yok.",
                                    p.label
                                ),
                            });
                            continue;
                        }
                        layer_inputs.insert(
                            p.name.clone(),
                            taken
                                .into_iter()
                                .map(|l| {
                                    let ids =
                                        l.entities.iter().map(|e| Slot(e.base().id)).collect();
                                    (l.id, l.name, ids)
                                })
                                .collect(),
                        );
                    }
                    ParamKind::Layer {
                        new_layer_style,
                        above,
                        below,
                    } => {
                        let Some(lv) = LayerValue::read(v) else {
                            continue;
                        };
                        let t = resolve_layer(doc, &lv);
                        if t.is_new {
                            new_layers.insert(
                                t.id.clone(),
                                NewLayerPlan {
                                    name: t.name.clone(),
                                    style: new_layer_style.clone(),
                                    // The features parameter's name for now; its first object's layer below.
                                    above: above.clone(),
                                    below: below.clone(),
                                },
                            );
                        }
                        layers.insert(p.name.clone(), t);
                    }
                    _ => {}
                }
            }
        }
        if !stopped.is_empty() {
            return Prepared::Done(Outcome::Invalid { issues: stopped });
        }
        // This program runs a tool here or on its own thread (the web's worker);
        // the server and PostGIS are elsewhere.
        let Some(run) = tool.run.filter(|_| {
            tool.targets
                .iter()
                .any(|t| matches!(t, Target::Client | Target::Worker))
        }) else {
            let wanted: Vec<&str> = tool.targets.iter().map(|t| t.id()).collect();
            let message = format!(
                "“{}” bu ortamda çalıştırılamıyor ({} gerekli).",
                tool.label,
                wanted.join(", ")
            );
            let record = self.record(
                silent,
                tool,
                values,
                started,
                Status::Error,
                message.clone(),
                Vec::new(),
                Vec::new(),
                None,
                0,
                Vec::new(),
            );
            return Prepared::Done(Outcome::Stopped {
                status: Status::Error,
                message,
                record,
            });
        };
        // A new layer named to go above or below a features input: the layer of that input's first object.
        let layer_of = |param: String| {
            let first = *inputs.get(&param)?.ids.first()?;
            Some(host.doc().get(first)?.base().layer_id.clone())
        };
        for plan in new_layers.values_mut() {
            plan.above = plan.above.take().and_then(layer_of);
            plan.below = plan.below.take().and_then(layer_of);
        }
        self.canceled = false;
        for note in notes {
            log.push(LogLine::warn(note));
        }
        Prepared::Ready(Job {
            tool: tool.clone(),
            target: Target::Client,
            values: values.clone(),
            silent,
            started,
            inputs,
            layer_inputs,
            layers,
            new_layers,
            selection: host.selected(),
            variables: host.variables(),
            environment: self.environment.clone(),
            run,
        })
    }

    /// The tool's work (the web's executors run this part): what it would
    /// change, computed on `doc`, the drawing the job was prepared on or a
    /// copy of it, on any thread. It reads and never writes; the runner
    /// applies the result on the host ([`Runner::finish`]).
    pub fn compute(job: &Job, doc: &Document, feedback: &mut dyn Feedback) -> RunResult {
        let units = Defaults::of(doc);
        // İşlemler measures in metres, as its own numbers do (docs/adr/0165 §2).
        let schema = Schema {
            fields: Vec::new(),
            variables: job.variables.clone(),
            world: true,
            relations: false,
            unit: Unit::METRE,
            externals: crate::external::expressions(),
        };
        let mut resolved = Resolved::borrowed(&job.values);
        let mut objects: Vec<&Entity> = Vec::new();
        let mut seen = HashSet::new();
        for p in &job.tool.parameters {
            match &p.kind {
                ParamKind::Features { .. } => {
                    if let Some(input) = job.inputs.get(&p.name) {
                        let entities: Vec<&Entity> =
                            input.ids.iter().filter_map(|id| doc.get(*id)).collect();
                        objects.extend(entities.iter().filter(|e| seen.insert(e.base().id)));
                        resolved.features.insert(
                            p.name.clone(),
                            FeatureSet {
                                entities,
                                description: input.description.clone(),
                                layer_id: input.layer.clone(),
                            },
                        );
                    }
                }
                ParamKind::Expression { .. } => {
                    let src = trim_white(
                        job.values
                            .get(&p.name)
                            .and_then(Value::as_str)
                            .unwrap_or(""),
                    );
                    if let Ok(expr) = compile_with(src, &schema)
                        && !src.is_empty()
                    {
                        resolved.exprs.insert(p.name.clone(), expr);
                    }
                }
                ParamKind::Field { .. } => {
                    if let Some(s) = job.values.get(&p.name).and_then(Value::as_str)
                        && trim_white(s) != s
                    {
                        resolved
                            .values
                            .to_mut()
                            .insert(p.name.clone(), json!(trim_white(s)));
                    }
                }
                _ => {}
            }
        }
        // The `layers` parameters' layers, their objects read again from this drawing.
        for (name, list) in &job.layer_inputs {
            let sets: Vec<LayerSet<'_>> = list
                .iter()
                .map(|(id, layer, ids)| LayerSet {
                    id: id.clone(),
                    name: layer.clone(),
                    entities: ids.iter().filter_map(|id| doc.get(*id)).collect(),
                })
                .collect();
            for set in &sets {
                objects.extend(set.entities.iter().filter(|e| seen.insert(e.base().id)));
            }
            resolved.layer_sets.insert(name.clone(), sets);
        }
        resolved.layers = job.layers.clone();
        let layer_names: BTreeMap<String, String> = doc
            .layers()
            .leaves()
            .into_iter()
            .map(|l| (l.id.clone(), l.name.clone()))
            .collect();
        // The layers the expressions look at (docs/adr/0214 §3): their objects go into the run's store too.
        let looked_at = world_layers(resolved.exprs.values(), &objects, doc);
        let geometry = RunGeometry::of(
            objects
                .iter()
                .copied()
                .chain(looked_at.iter().flat_map(|(_, list)| list.iter().copied()))
                .filter({
                    let mut seen = HashSet::new();
                    move |e| seen.insert(e.base().id)
                }),
        );
        let name_of = |id: &str| {
            layer_names
                .get(id)
                .cloned()
                .unwrap_or_else(|| id.to_owned())
        };
        let layer_objects: Vec<(String, EntityObjects)> = looked_at
            .iter()
            .map(|(name, list)| {
                (
                    name.clone(),
                    EntityObjects::new(list, &name_of, Some(geometry.store())),
                )
            })
            .collect();
        let world = World {
            layers: layer_objects
                .iter()
                .map(|(name, o)| WorldLayer {
                    name: name.clone(),
                    ids: o.ids(),
                    objects: o,
                })
                .collect(),
            store: Some(geometry.store()),
        };
        let ctx = RunContext {
            tool: &job.tool.id,
            externals: crate::external::expression_calls(),
            doc,
            units: &units,
            selection: &job.selection,
            geometry: &geometry,
            layer_names: layer_names.clone(),
            world: (!looked_at.is_empty()).then_some(&world),
            environment: job.environment.as_ref(),
        };
        // The raster drivers note the grids they read and wrote (grid_record.rs); the tool's own come first.
        crate::grid_record::begin();
        let mut result = (job.run)(&resolved, &ctx, feedback);
        let seen = crate::grid_record::take();
        if result.grids.is_empty() {
            result.grids = seen;
        }
        result
    }

    /// Ends a job that was stopped (Durdur), or whose drawing is gone:
    /// nothing changes; the run is recorded as canceled.
    pub fn stop(&mut self, job: Job) -> Outcome {
        let message = "İşlem iptal edildi; çizim değişmedi.".to_owned();
        self.end(job, Status::Canceled, message)
    }

    /// Ends a job whose computation broke off (`why`): nothing changes, the
    /// run is recorded as an error in the web's words.
    pub fn failed(&mut self, job: Job, why: &str) -> Outcome {
        let message = format!("“{}” çalışırken hata: {why}", job.tool.label);
        self.end(job, Status::Error, message)
    }

    /// A job ended without changing anything.
    fn end(&mut self, job: Job, status: Status, message: String) -> Outcome {
        let words = job.words();
        let record = self.record(
            job.silent,
            &job.tool,
            &job.values,
            job.started,
            status,
            message.clone(),
            Vec::new(),
            Vec::new(),
            Some(job.target),
            job.size() as u64,
            words,
        );
        Outcome::Stopped {
            status,
            message,
            record,
        }
    }

    /// Ends a job with what [`Runner::compute`] gave: a stopped run changes
    /// nothing; otherwise the change set is applied to the host's drawing in
    /// one undo step (objects gone or on locked layers are left out and
    /// counted, as on the web), the selection set, the run recorded.
    pub fn finish(
        &mut self,
        host: &mut dyn Host,
        job: Job,
        mut result: RunResult,
        canceled: bool,
        log: &mut Vec<LogLine>,
    ) -> Outcome {
        if canceled {
            return self.stop(job);
        }
        let records_in = job.size() as u64;
        let words = job.words();
        let Job {
            tool,
            target,
            values: owned,
            silent,
            started,
            new_layers,
            inputs,
            layer_inputs,
            ..
        } = job;
        let (tool, values) = (&tool, &owned);
        let target = Some(target);
        // The change set is spent here: its new objects move into the
        // drawing, not copied (a run may add hundreds of thousands).
        let mut changes = result.changes.take().unwrap_or_default();
        // A tool that refuses, or a value a layer's field does not take, ends the run with nothing changed.
        let refused = result
            .refused
            .clone()
            .or_else(|| crate::writes::check(host.doc(), &mut changes).err());
        if let Some(message) = refused {
            let record = self.record(
                silent,
                tool,
                values,
                started,
                Status::Error,
                message.clone(),
                Vec::new(),
                Vec::new(),
                target,
                records_in,
                words.clone(),
            );
            return Outcome::Stopped {
                status: Status::Error,
                message,
                record,
            };
        }
        let updated: Vec<Slot> = changes.update.iter().map(|u| u.id).collect();
        let removed = !changes.remove.is_empty();
        let made = !result.layers.is_empty();
        // A layer the run makes says what it was made from (docs/adr/0633 §2): the inputs' digests are taken now,
        // before the run writes.
        let makes_layer = result.layers.iter().any(|t| !t.group)
            || changes.add.iter().any(|e| {
                let id = &e.base().layer_id;
                new_layers.contains_key(id) && host.doc().layers().get(id).is_none()
            });
        let layers_read: Vec<String> = layer_inputs
            .values()
            .flatten()
            .map(|(id, ..)| id.clone())
            .collect();
        let derivation = makes_layer
            .then(|| derivation_of(host.doc(), tool, values, &inputs, &layers_read, started.0));
        let sources = sources_of(host.doc(), &inputs);
        let added = match apply(
            host.doc_mut(),
            tool,
            changes,
            Placing {
                new_layers: &new_layers,
                above: result.above.as_deref(),
                made: &result.layers,
                like: result.like.as_deref(),
                sources: &sources,
                declared: &result.fields,
                derivation: derivation.as_ref(),
            },
            log,
        ) {
            Ok(added) => added,
            Err(why) => {
                let message = format!("“{}” çalışırken hata: {why}", tool.label);
                let record = self.record(
                    silent,
                    tool,
                    values,
                    started,
                    Status::Error,
                    message.clone(),
                    Vec::new(),
                    Vec::new(),
                    target,
                    records_in,
                    words.clone(),
                );
                return Outcome::Stopped {
                    status: Status::Error,
                    message,
                    record,
                };
            }
        };
        let selected = result.select.as_ref().map(|ids| {
            let doc = host.doc();
            distinct(ids.iter().copied())
                .into_iter()
                .filter(|id| doc.get(*id).is_some())
                .collect::<Vec<_>>()
        });
        if let Some(ids) = &selected {
            host.select(ids);
        }
        let touched: Vec<Slot> = {
            let doc = host.doc();
            distinct(
                updated
                    .iter()
                    .copied()
                    .chain(selected.iter().flatten().copied()),
            )
            .into_iter()
            .filter(|id| doc.get(*id).is_some())
            .collect()
        };
        let summary = result.summary.clone().unwrap_or_else(|| match &selected {
            Some(ids) => format!("{} nesne seçildi.", ids.len()),
            None => format!("{} nesne eklendi.", added.len()),
        });
        let edited = !added.is_empty() || !updated.is_empty() || removed || made;
        let record = self.record(
            silent,
            tool,
            values,
            started,
            Status::Ok,
            summary,
            added.clone(),
            touched.clone(),
            target,
            records_in,
            words,
        );
        release(owned);
        let updated = {
            let doc = host.doc();
            distinct(updated)
                .into_iter()
                .filter(|id| doc.get(*id).is_some())
                .collect()
        };
        Outcome::Ok {
            result,
            added,
            touched,
            updated,
            edited,
            record,
        }
    }
}

/// A job's values let go of off this thread when they hold a chosen file's
/// many rows: freeing a table of 100 000 rows takes longer than a run's own
/// work (docs/adr/0218 §13), and the host's thread is the drawing's.
fn release(values: Values) {
    let big = values.values().any(|v| {
        v.get("rows")
            .and_then(Value::as_array)
            .is_some_and(|rows| rows.len() > 10_000)
    });
    if big {
        std::thread::spawn(move || drop(values));
    }
}

/// Where a run's new layers go: the layer parameters' plans, the layer a new
/// one goes right above (the tool's word), the layers the run makes itself
/// and the layer whose look and fields a new one takes (docs/adr/0217 §7).
struct Placing<'a> {
    new_layers: &'a BTreeMap<String, NewLayerPlan>,
    above: Option<&'a str>,
    made: &'a [ToolLayer],
    like: Option<&'a str>,
    /// The layers of the features inputs' objects, in their order: a new GIS layer takes their fields (docs/adr/1070).
    sources: &'a [String],
    /// The fields of the values the tool writes itself (`RunResult::fields`).
    declared: &'a [kentos_commands::fields::LayerField],
    /// What every layer the run makes was derived from (docs/adr/0633 §2).
    derivation: Option<&'a kentos_commands::LayerDerivation>,
}

/// A run's derivation record (docs/adr/0633 §2): the tool, its values but its features and layers inputs, the layers
/// it read with their content digests now (before it writes), the drawing's revision, the engine and when it began.
fn derivation_of(
    doc: &Document,
    tool: &Tool,
    values: &Values,
    inputs: &BTreeMap<String, Input>,
    layers_read: &[String],
    began: u64,
) -> kentos_commands::LayerDerivation {
    let mut read: Vec<String> = Vec::new();
    let mut add = |id: &str| {
        if !read.iter().any(|r| r == id) {
            read.push(id.to_owned());
        }
    };
    for input in inputs.values() {
        match &input.layer {
            Some(id) => add(id),
            None => {
                for slot in &input.ids {
                    if let Some(e) = doc.get(*slot) {
                        add(&e.base().layer_id);
                    }
                }
            }
        }
    }
    for id in layers_read {
        add(id);
    }
    let read_layers: Vec<kentos_commands::DerivationInput> = read
        .iter()
        .filter_map(|id| {
            let node = doc.layers().get(id)?;
            Some(kentos_commands::DerivationInput {
                layer: id.clone(),
                name: node.name.clone(),
                digest: kentos_native_application::sources::layer_digest(doc, id),
                source: doc
                    .settings()
                    .sources
                    .iter()
                    .find(|s| s.layer == *id)
                    .map(|s| format!("{} › {}", s.path, s.table)),
            })
        })
        .take(kentos_commands::MAX_DERIVATION_INPUTS)
        .collect();
    let given: BTreeMap<String, Value> = values
        .iter()
        .filter(|(name, v)| {
            !v.is_null()
                && !tool.parameters.iter().any(|p| {
                    p.name == **name
                        && matches!(
                            p.kind,
                            ParamKind::Features { .. } | ParamKind::Layers { .. }
                        )
                })
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    kentos_commands::LayerDerivation {
        tool: tool.id.clone(),
        label: tool.label.clone(),
        tool_version: crate::command::tool_version(&tool.id),
        parameters: given,
        inputs: read_layers,
        document_revision: doc.revision().to_string(),
        engine: crate::command::engine(),
        at: crate::command::utc_at(began),
        // An extension's tool: which extension's code made it and where it ran (docs/adr/8057 §15).
        extension: crate::external::pin_of(&tool.id),
        environment: crate::external::find(&tool.id)
            .map(|t| t.environment)
            .filter(|e| !e.is_empty()),
    }
}

/// Writes `derivation` on the layer the run just made, in its undo step.
fn stamp(
    doc: &mut Document,
    id: &str,
    derivation: Option<&kentos_commands::LayerDerivation>,
    label: &str,
) {
    let Some(d) = derivation else {
        return;
    };
    if let Some(mut info) = doc.layers().info_of(id) {
        info.derivation = Some(d.clone());
        // A record that does not hold (an empty engine) is left out rather than failing the run.
        let _ = doc.set_layer_info(id, info, label);
    }
}

/// A layer's look and fields for a new one (`like`); none when it is not a layer.
fn look_of(
    doc: &Document,
    id: Option<&str>,
) -> Option<(
    kentos_commands::LayerStyle,
    Vec<kentos_commands::fields::LayerField>,
)> {
    let node = doc.layers().get(id?)?;
    (node.kind == kentos_commands::LayerNodeType::Layer)
        .then(|| (node.style.clone(), node.fields.clone()))
}

/// The layers of the features inputs' objects, each once, in the inputs' order.
fn sources_of(doc: &Document, inputs: &BTreeMap<String, Input>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for input in inputs.values() {
        for &slot in &input.ids {
            if let Some(e) = doc.get(slot)
                && !out.iter().any(|l| *l == e.base().layer_id)
            {
                out.push(e.base().layer_id.clone());
            }
        }
    }
    out
}

/// A new layer of a GIS project typed by what the run writes to it (`key`: its id in the change set) and, when no
/// layer gave it fields, given the source layers' fields of the values written (docs/adr/1070).
fn type_layer(
    doc: &Document,
    node: &mut NewLayer,
    key: &str,
    added: &[Entity],
    sources: &[String],
    declared: &[kentos_commands::fields::LayerField],
) {
    node.geometry = crate::output_layer::geometry_of(key, added);
    if node.fields.is_empty() {
        node.fields = crate::output_layer::fields_of(doc, key, added, sources, declared);
    }
}

/// Applies the change set in one undo step named after the tool; locked
/// layers are left alone and counted. Returns the objects added.
fn apply(
    doc: &mut Document,
    tool: &Tool,
    mut ch: ChangeSet,
    placing: Placing<'_>,
    log: &mut Vec<LogLine>,
) -> Result<Vec<Slot>, String> {
    let Placing {
        new_layers,
        above,
        made,
        like,
        sources,
        declared,
        derivation,
    } = placing;
    let gis = crate::output_layer::is_gis(doc);
    // An existing typed layer is checked before anything is written (docs/adr/1070): the run is refused whole.
    if let Some(why) = crate::output_layer::misfit(doc, &ch.add) {
        return Err(why);
    }
    let mut skipped = 0usize;
    // Removals, then updates, then additions, each as one change.
    let added = doc.transact(&tool.label, |doc| {
        // Layers and groups the run makes itself (docs/adr/0217 §7), in its order: a key becomes an id from the
        // name, a name taken where it goes gets “ (2)”; a group's layers go into it, first on top.
        let mut keys: BTreeMap<&str, String> = BTreeMap::new();
        for t in made {
            let parent = t.parent.as_deref().and_then(|k| keys.get(k)).cloned();
            let anchor = t
                .above
                .as_deref()
                .filter(|a| parent.is_none() && doc.layers().get(a).is_some());
            let (group, index) = match (&parent, anchor) {
                (Some(g), _) => (Some(g.clone()), None),
                (None, Some(a)) => match doc.layers().place_of(a) {
                    Some((g, i)) => (g, Some(i)),
                    None => (None, None),
                },
                (None, None) => (None, None),
            };
            let siblings: Vec<String> = match &group {
                Some(g) => doc
                    .layers()
                    .get(g)
                    .map(|n| n.children.iter().map(|c| c.name.clone()).collect())
                    .unwrap_or_default(),
                None => doc
                    .layers()
                    .nodes()
                    .iter()
                    .map(|n| n.name.clone())
                    .collect(),
            };
            let name = free_name(&t.name, siblings.iter().map(String::as_str));
            let id = new_layer_id(&name, |x| doc.layers().get(x).is_some());
            let mut node = if t.group {
                NewLayer::group(name)
            } else {
                NewLayer::layer(name)
            };
            node.id = Some(id.clone());
            if let Some((style, fields)) = look_of(doc, t.like.as_deref()).filter(|_| !t.group) {
                node.style = style;
                node.fields = fields;
            }
            if gis && !t.group {
                type_layer(doc, &mut node, &t.key, &ch.add, sources, declared);
            }
            doc.add_layer_at(node, group.as_deref(), index, None, false)
                .map_err(|r| r.0)?;
            if !t.group {
                stamp(doc, &id, derivation, &tool.label);
            }
            keys.insert(t.key.as_str(), id);
        }
        for e in &mut ch.add {
            if let Some(id) = keys.get(e.base().layer_id.as_str()) {
                e.base_mut().layer_id = id.clone();
            }
        }
        for u in &mut ch.update {
            if let Some(id) = u.layer.as_deref().and_then(|k| keys.get(k)) {
                u.layer = Some(id.clone());
            }
        }
        // Layers the run writes to but that do not exist yet: in the tool's step, so undo takes them too.
        // Each run of one layer is asked once: a run adds hundreds of thousands of objects to a few layers.
        let mut asked: Option<&str> = None;
        // New layers below one layer keep the run's order: each below the one before (Kriging's
        // prediction right under its points, its error under that).
        let mut under_count: BTreeMap<&str, usize> = BTreeMap::new();
        for e in &ch.add {
            let id = &e.base().layer_id;
            if asked == Some(id.as_str()) {
                continue;
            }
            asked = Some(id.as_str());
            let Some(plan) = new_layers.get(id) else {
                continue;
            };
            if doc.layers().get(id).is_some() {
                continue;
            }
            let mut layer = NewLayer::layer(plan.name.clone());
            layer.id = Some(id.clone());
            // A layer the tool names gives its look and fields (docs/adr/0217 §7).
            match look_of(doc, like) {
                Some((style, fields)) => {
                    layer.style = style;
                    layer.fields = fields;
                }
                None => layer.style = plan.style.over(default_style()),
            }
            if gis {
                type_layer(doc, &mut layer, id, &ch.add, sources, declared);
            }
            // Right above or below the layer its plan names (its group, its place), else last;
            // the tool may name it.
            let at = match (&plan.above, &plan.below) {
                (Some(over), _) => doc.layers().place_of(above.unwrap_or(over)),
                (None, Some(under)) => {
                    let n = under_count.entry(under.as_str()).or_insert(0);
                    *n += 1;
                    doc.layers()
                        .place_of(under)
                        .map(|(group, index)| (group, index + *n))
                }
                (None, None) => None,
            };
            match at {
                Some((group, index)) => doc
                    .add_layer_at(layer, group.as_deref(), Some(index), None, false)
                    .map_err(|r| r.0)?,
                None => doc.add_layer(layer, None, false).map_err(|r| r.0)?,
            };
            stamp(doc, id, derivation, &tool.label);
        }
        let locked = |doc: &Document, layer: &str| doc.layers().is_locked(layer);
        let mut gone = Vec::new();
        for id in &ch.remove {
            let Some(e) = doc.get(*id) else {
                continue;
            };
            if locked(doc, &e.base().layer_id) {
                skipped += 1;
            } else {
                gone.push(*id);
            }
        }
        doc.remove(&gone);
        let mut patches = Vec::with_capacity(ch.update.len());
        // Each patch's parts are moved into the object, not copied: a run updates tens of thousands.
        for u in ch.update {
            let Some(e) = doc.get(u.id) else {
                continue;
            };
            if locked(doc, &e.base().layer_id) {
                skipped += 1;
                continue;
            }
            let mut next = match u.geometry {
                // Its shape, of its own kind: the fields every object has stay its own.
                Some(shape) if shape.kind() == e.kind() => {
                    let mut shaped = *shape;
                    *shaped.base_mut() = e.base().clone();
                    shaped
                }
                _ => e.clone(),
            };
            if let Some(attrs) = u.attrs {
                next.base_mut().attrs = attrs;
            }
            if let Some(label) = u.label {
                next.base_mut().label = label;
            }
            if let Some(layer) = u.layer {
                next.base_mut().layer_id = layer;
            }
            if let Some(zs) = &u.zs {
                kentos_native_application::elevation::assign(&mut next, zs);
            }
            patches.push((u.id, next));
        }
        doc.update_many(patches, &tool.label);
        // Texts that write new points' names (docs/adr/9314): every new object takes its persistent id now, so each
        // text names its point's before either is written.
        if !ch.name_links.is_empty() {
            return add_named(doc, tool, ch.add, &ch.name_links, &mut skipped).map_err(|e| e.0);
        }
        // Filtered in place: nothing moves unless something is left out (an object is large).
        let mut fresh = ch.add;
        let mut verdict: Option<(String, bool)> = None;
        fresh.retain(|n| {
            let layer = &n.base().layer_id;
            let takes = match &verdict {
                Some((id, takes)) if id == layer => *takes,
                _ => {
                    let takes = doc.layers().get(layer).is_some() && !locked(doc, layer);
                    verdict = Some((layer.clone(), takes));
                    takes
                }
            };
            if !takes {
                skipped += 1;
            }
            takes
        });
        doc.add_many(fresh, &tool.label).map_err(|e| e.to_string())
    })?;
    if skipped > 0 {
        log.push(LogLine::warn(format!(
            "{skipped} değişiklik kilitli ya da olmayan katmanda olduğu için atlandı."
        )));
    }
    Ok(added)
}

/// Adds a run's new objects with their persistent ids given here, each text of `links` (text, point) linked to its
/// point without a scale (a point's name, docs/adr/9314), as one change. An object on a locked or missing layer is
/// left out (counted in `skipped`), and a text whose point is left out keeps no link.
fn add_named(
    doc: &mut Document,
    tool: &Tool,
    add: Vec<Entity>,
    links: &[(usize, usize)],
    skipped: &mut usize,
) -> Result<Vec<Slot>, kentos_domain::Refusal> {
    let uids: Vec<kentos_domain::Uuid> = add.iter().map(|_| kentos_domain::new_uid()).collect();
    let takes: Vec<bool> = add
        .iter()
        .map(|n| {
            let layer = &n.base().layer_id;
            doc.layers().get(layer).is_some() && !doc.layers().is_locked(layer)
        })
        .collect();
    let mut pairs = Vec::with_capacity(add.len());
    for (i, mut entity) in add.into_iter().enumerate() {
        if !takes[i] {
            *skipped += 1;
            continue;
        }
        if let Entity::Text(text) = &mut entity
            && let Some(&(_, point)) = links.iter().find(|(t, _)| *t == i)
            && takes.get(point).copied().unwrap_or(false)
        {
            text.label_of = Some(kentos_commands::EntityId(*uids[point].as_bytes()));
            text.label_scale = None;
        }
        pairs.push((uids[i], entity));
    }
    doc.add_many_with_uids(pairs, &tool.label)
}

/// Rasters only: an expression on them names their bands (docs/adr/0233 §3), not attributes.
pub fn only_rasters(list: &[&Entity]) -> bool {
    !list.is_empty() && list.iter().all(|e| matches!(e, Entity::Raster(_)))
}

/// The layers a run's expressions look at (docs/adr/0214 §3), each with its
/// objects in the document's order: the inputs' own layers for an aggregate,
/// and the layers they name (the first leaf of that name in the tree, Turkish
/// letters and case aside). A layer's filter leaves its objects out here as it
/// does of the inputs (docs/adr/0211 §1).
pub fn world_layers<'d, 'e>(
    exprs: impl IntoIterator<Item = &'e kentos_expression::Expr>,
    inputs: &[&'d Entity],
    doc: &'d Document,
) -> Vec<(String, Vec<&'d Entity>)> {
    let (mut own, mut named) = (false, Vec::new());
    for e in exprs {
        let w = e.world_needs();
        own |= w.own;
        named.extend(w.layers);
    }
    let leaves = doc.layers().leaves();
    let mut ids: Vec<&str> = Vec::new();
    if own {
        for e in inputs {
            let id = e.base().layer_id.as_str();
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    for name in &named {
        let key = kentos_expression::world::layer_key(name);
        if let Some(l) = leaves
            .iter()
            .find(|l| kentos_expression::world::layer_key(&l.name) == key)
            && !ids.contains(&l.id.as_str())
        {
            ids.push(&l.id);
        }
    }
    if ids.is_empty() {
        return Vec::new();
    }
    let out = kentos_native_application::layer_filter::left_out(doc);
    let mut lists: Vec<Vec<&'d Entity>> = vec![Vec::new(); ids.len()];
    for e in doc.entities() {
        if let Some(k) = ids.iter().position(|id| *id == e.base().layer_id)
            && !out.contains(&kentos_domain::Slot(e.base().id))
        {
            lists[k].push(e);
        }
    }
    ids.iter()
        .zip(lists)
        .map(|(id, list)| {
            let name = leaves
                .iter()
                .find(|l| l.id == *id)
                .map_or_else(|| (*id).to_owned(), |l| l.name.clone());
            (name, list)
        })
        .collect()
}

/// A distance in metres asked in a geographic project (gis-usage-report GIS-064–066, docs/adr/1135): the drawing's
/// coordinates are degrees, and the tools measure in the drawing's unit, so a 10 m buffer would reach a thousand
/// kilometres and a 10 m search would take what is kilometres away. Refused before the run, with the reason and the
/// way out, never computed in degrees. Each metre parameter given a value other than 0 is one issue.
fn metres_in_degrees(tool: &Tool, values: &Values, doc: &Document) -> Vec<Issue> {
    let geographic = kentos_project::systems::own(doc.settings()).is_some_and(|n| n.geographic());
    if !geographic {
        return Vec::new();
    }
    tool.parameters
        .iter()
        .filter(|p| matches!(&p.kind, ParamKind::Number { unit, .. } if unit == "m"))
        .filter(|p| {
            let fixed = match &p.default {
                Some(crate::types::DefaultValue::Value(v)) => Some(v.clone()),
                _ => None,
            };
            let v = values.get(&p.name).cloned().or(fixed);
            // A proximity tool measures and orders by distance whatever its limit (0: none): refused too.
            tool.id.starts_with("proximity.") || v.as_ref().and_then(serde_json::Value::as_f64).is_some_and(|n| n != 0.0)
        })
        .map(|p| Issue {
            param: Some(p.name.clone()),
            message: format!(
                "Projenin sistemi coğrafi (enlem ve boylam, derece): “{}” metre ister ama bu araç uzaklığı çizimin biriminde, derecede ölçer; sonuç yanlış yere düşerdi. Veriyi Koordinat dönüştür ile metre birimli bir sisteme (TUREF/TM ya da UTM dilimi) taşıyıp orada çalıştırın.",
                p.label
            ),
        })
        .collect()
}
