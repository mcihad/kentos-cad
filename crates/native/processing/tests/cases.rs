//! The shared processing cases (fixtures/processing/v1, the format in
//! fixtures/processing/README.md): each case runs a built-in tool or model
//! on a drawing through the native runner, and what the run did is compared
//! with what the case says: cases.json, queries.json
//! (docs/adr/0200), whose file values name files beside it, read through the
//! formats core as the dialog reads a chosen file, geometry.json
//! (docs/adr/0201), whose new objects are measured (`addedShapes`), and
//! surface.json (docs/adr/0231), interpolation.json (docs/adr/0232) and
//! raster-ops.json (docs/adr/0233; cases/surface.rs), the raster tools run
//! with files that read the cases' rasters. The geoid models a drawing's
//! heights name are fixtures/geoid/v1's, as a device's grid library gives them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use kentos_commands::{DocumentSnapshotV1, Entity};
use kentos_domain::{Document, Slot};
use kentos_geometry_core::geometry::Bounds;
use kentos_processing::files::Files;
use kentos_processing::model_runner::{model_as_tool, record_model, replay_model, run_model};
use kentos_processing::parameters::default_values;
use kentos_processing::types::ParamKind;
use kentos_processing::{
    Defaults, Feedback, Host, Level, LogLine, Outcome, Prepared, Registry, Runner, Scene, Tool,
    Values,
};
use serde_json::{Map, Value, json};

// The tests by topic (plan/bakim.md BK-40).
#[path = "cases/by_tool.rs"]
mod by_tool;
#[path = "cases/timing.rs"]
mod timing;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/processing/v1")
}

fn fixture(name: &str) -> String {
    std::fs::read_to_string(folder().join(name))
        .unwrap_or_else(|e| panic!("fixtures/processing/v1/{name}: {e}"))
}

/// Reads `fixtures/geoid/v1`'s grids into the core under their SHA-256, once: the geoid models the drawings' heights
/// name (geometry-z-kot.kcad, docs/adr/9407 decision 32).
fn register_grids() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/geoid/v1");
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let Ok(bytes) = std::fs::read(entry.path()) else {
                continue;
            };
            if let Ok(model) = kentos_native_application::crs_models::read(&bytes) {
                kentos_geometry_core::crs::geoid::register(
                    &kentos_native_application::crs_models::sha256(&bytes),
                    model.grid,
                );
            }
        }
    });
}

/// A case's drawing: the v1 form, or the v2 form with its objects' lasting ids (topology.kcad, docs/adr/2200); the
/// grids its heights name read first.
fn load(name: &str) -> Document {
    register_grids();
    let text = fixture(name);
    let version = serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|v| v["version"].as_u64());
    if version == Some(2) {
        let snapshot: kentos_commands::DocumentSnapshotV2 =
            serde_json::from_str(&text).expect("the drawing reads");
        return Document::from_snapshot_v2(snapshot).expect("the drawing opens");
    }
    let snapshot = DocumentSnapshotV1::from_json(&text).expect("the drawing reads");
    Document::from_snapshot(snapshot).expect("the drawing opens")
}

struct TestHost {
    doc: Document,
    selection: Vec<Slot>,
    view: Option<Bounds>,
}

impl Scene for TestHost {
    fn doc(&self) -> &Document {
        &self.doc
    }

    fn selected(&self) -> Vec<Slot> {
        self.selection.clone()
    }

    fn visible_bounds(&self) -> Option<Bounds> {
        self.view
    }
}

impl Host for TestHost {
    fn doc_mut(&mut self) -> &mut Document {
        &mut self.doc
    }

    fn select(&mut self, ids: &[Slot]) {
        self.selection = ids.to_vec();
    }
}

/// An object as the cases write it: every field but the id.
fn plain(e: &Entity) -> Value {
    let mut v = serde_json::to_value(e).expect("an object writes");
    if let Some(o) = v.as_object_mut() {
        o.remove("id");
    }
    v
}

/// An object's geometry as the cases write it: without its kind and what is
/// not geometry (Veri aktar's Geometriyi güncelle, docs/adr/0216 §4).
fn geometry_part(e: &Value) -> Value {
    let mut g = e.clone();
    if let Some(o) = g.as_object_mut() {
        for k in [
            "kind",
            "layerId",
            "attrs",
            "color",
            "label",
            "symbol",
            "lineWeight",
            "labelPins",
        ] {
            o.remove(k);
        }
    }
    g
}

/// The drawing's objects (by id) and layer tree, to compare before and after.
#[derive(Debug, PartialEq)]
struct State {
    objects: BTreeMap<u32, Value>,
    layers: Value,
}

fn state(doc: &Document) -> State {
    State {
        objects: doc
            .entities()
            .map(|e| (e.base().id, equivalence::linked(plain(e), doc)))
            .collect(),
        layers: serde_json::to_value(doc.layers().nodes()).expect("the tree writes"),
    }
}

/// JSON equality with numbers compared as numbers (1000 and 1000.0 are one).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(a, b)| same(a, b))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

/// Whether two values are equal, numbers within `tol`.
fn close(a: &Value, b: &Value, tol: f64) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => match (x.as_f64(), y.as_f64()) {
            (Some(x), Some(y)) => (x - y).abs() <= tol,
            _ => false,
        },
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(a, b)| close(a, b, tol))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|w| close(v, w, tol)))
        }
        _ => a == b,
    }
}

/// Numbers other than coordinates are exact: only geometry fields (and a
/// file's `toleranceFields`, `more`) get the tolerance.
fn same_object(have: &Value, want: &Value, tol: f64, more: &[String]) -> bool {
    const GEOMETRY: [&str; 9] = ["p", "a", "b", "c", "pts", "holes", "r", "major", "ratio"];
    let (Some(h), Some(w)) = (have.as_object(), want.as_object()) else {
        return false;
    };
    let keys = |o: &Map<String, Value>| o.keys().cloned().collect::<BTreeSet<_>>();
    keys(h) == keys(w)
        && w.iter().all(|(k, v)| {
            let got = &h[k];
            if GEOMETRY.contains(&k.as_str()) || more.contains(k) {
                close(got, v, tol)
            } else {
                same(got, v)
            }
        })
}

/// The fields a geometry tool's new object may have: its kind, layer and
/// attributes, and its geometry's.
const SHAPE_FIELDS: [&str; 12] = [
    "kind", "layerId", "attrs", "pts", "bulges", "holes", "parts", "p", "a", "b", "c", "r",
];

/// An object's vertices in order: an area's ring then its holes, a path's, a point's and its points'.
fn vertices_of(e: &Value) -> Value {
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    if e["kind"] == "point" {
        let mut out = vec![e["p"].clone()];
        out.extend(list(&e["parts"]).iter().map(|q| q["p"].clone()));
        return Value::Array(out);
    }
    // A line's two ends (docs/adr/3860: a link from an area's centroid to its nearest line).
    if e["kind"] == "line" {
        return Value::Array(vec![e["a"].clone(), e["b"].clone()]);
    }
    let mut out = list(&e["pts"]);
    for h in list(&e["holes"]) {
        out.extend(list(&h["pts"]));
    }
    Value::Array(out)
}

/// Every point of an object in no order: [`vertices_of`]'s and its parts' (with their holes').
fn corners_of(e: &Value) -> Vec<Value> {
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut out = list(&vertices_of(e));
    if e["kind"] != "point" {
        for q in list(&e["parts"]) {
            out.extend(list(&q["pts"]));
            for h in list(&q["holes"]) {
                out.extend(list(&h["pts"]));
            }
        }
    }
    out
}

/// Whether the object's points are the case's `corners` in some order, each with its Z as the case gives it
/// (docs/adr/9407 §3: an overlay's ring starts where it starts).
fn same_corners(have: &Value, want: &Value, tol: f64) -> bool {
    let mut left = corners_of(have);
    let want = want.as_array().cloned().unwrap_or_default();
    left.len() == want.len()
        && want.iter().all(|w| {
            let at = left.iter().position(|g| close(g, w, tol));
            at.map(|i| left.swap_remove(i)).is_some()
        })
}

/// A geometry tool's new object against the case (`addedShapes`, docs/adr/0201):
/// its kind, layer and attributes exactly, no other fields, and its measures
/// (the core's `measured`: parts, holes, area, length, points), vertices in
/// order and corners in no order (each with its Z) within the tolerances; why
/// not, when it is not.
fn same_shape(have: &Value, want: &Value, tol: f64, measure_tol: f64) -> Option<String> {
    use kentos_geometry_core::api::json::{FromJson, Json};
    use kentos_geometry_core::ops::geoprocess::calls::measured;
    if let Some(extra) = have
        .as_object()
        .and_then(|o| o.keys().find(|k| !SHAPE_FIELDS.contains(&k.as_str())))
    {
        return Some(format!("fazla alan “{extra}”"));
    }
    for key in ["kind", "layerId", "attrs"] {
        if !same(&have[key], &want[key]) {
            return Some(key.to_owned());
        }
    }
    let json = Json::parse(&have.to_string()).ok()?;
    let e = kentos_geometry_core::entity::Entity::from_json(&json).ok()?;
    let m = measured(&e.shape);
    if json!(m.parts) != want["parts"] || json!(m.holes) != want["holes"] {
        return Some(format!("parça {}, delik {}", m.parts, m.holes));
    }
    for (key, got) in [("area", m.area), ("length", m.length)] {
        if let Some(w) = want[key].as_f64()
            && got.is_none_or(|g| (g - w).abs() > measure_tol)
        {
            return Some(format!("{key} {got:?}"));
        }
    }
    if !want["points"].is_null() {
        let points: Vec<Value> = m
            .points
            .unwrap_or_default()
            .iter()
            .map(|p| json!({ "x": p.x, "y": p.y }))
            .collect();
        if !close(&Value::Array(points), &want["points"], tol) {
            return Some("noktalar".to_owned());
        }
    }
    if !want["vertices"].is_null() && !close(&vertices_of(have), &want["vertices"], tol) {
        return Some("köşeler".to_owned());
    }
    if !want["elevations"].is_null() {
        // The Zs its corners take, each once and in order, none for an XY object (docs/adr/9407 decision 51): a
        // tool whose vertices the reference does not give.
        let mut zs: Vec<f64> = corners_of(have)
            .iter()
            .filter_map(|p| p["z"].as_f64())
            .collect();
        zs.sort_by(f64::total_cmp);
        zs.dedup_by(|a, b| (*a - *b).abs() <= tol);
        let all = corners_of(have).iter().all(|p| p["z"].is_number());
        let got = if all || zs.is_empty() {
            json!(zs)
        } else {
            json!("karışık")
        };
        if !close(&got, &want["elevations"], tol) {
            return Some(format!("kotlar {got}"));
        }
    }
    if !want["corners"].is_null() && !same_corners(have, &want["corners"], tol) {
        return Some(format!("köşeler (sırasız) {}", json!(corners_of(have))));
    }
    None
}

struct Seen {
    outcome: Outcome,
    log: Vec<LogLine>,
    host: TestHost,
    before: State,
}

fn slots(v: Option<&Value>) -> Vec<Slot> {
    v.and_then(Value::as_array)
        .map(|ids| {
            ids.iter()
                .filter_map(Value::as_u64)
                .map(|id| Slot(id as u32))
                .collect()
        })
        .unwrap_or_default()
}

fn with_values(tool: &Tool, doc: &Document, over: Option<&Value>, files: &Value) -> Values {
    let mut values = default_values(tool, &Defaults::of(doc));
    if let Some(Value::Object(over)) = over {
        for (k, v) in over {
            values.insert(k.clone(), v.clone());
        }
    }
    // A file parameter's value names a file beside the cases: the dialog's value, its name and first sheet's rows.
    for p in &tool.parameters {
        if let (ParamKind::File { .. }, Some(Value::String(name))) = (&p.kind, values.get(&p.name))
        {
            let path = files[name.as_str()]
                .as_str()
                .unwrap_or_else(|| panic!("dosya yok: {name}"));
            let bytes = std::fs::read(folder().join(path)).expect("the file reads");
            // As the dialog reads a chosen file: İşlemler's limits (docs/adr/0223 §1).
            let read = kentos_formats::table_file::read_with(
                &bytes,
                kentos_formats::table_file::Limits::PROCESSING,
            );
            let rows = read
                .sheets
                .first()
                .map(|s| s.rows.clone())
                .unwrap_or_default();
            let value = json!({ "name": name, "rows": rows });
            values.insert(p.name.clone(), value);
        }
    }
    values
}

/// A tool's messages when it is computed apart from its host (the desktop's background runs), and the host's files.
struct Apart<'a> {
    log: &'a mut Vec<LogLine>,
    files: Option<Arc<dyn Files>>,
}

impl Feedback for Apart<'_> {
    fn files(&self) -> Option<Arc<dyn Files>> {
        self.files.clone()
    }

    fn progress(&mut self, _fraction: f64, _label: &str) {}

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
        false
    }
}

/// Plays a case. `on_copy`: as the desktop runs apart from the drawing on
/// another thread, a tool is prepared on the host, computed on the
/// drawing's reading copy and finished on the host; a model runs on the
/// copy, recorded, and is replayed on the host.
fn play(c: &Value, registry: &Registry, on_copy: bool, files: &Value) -> Seen {
    play_with(c, registry, on_copy, files, None)
}

/// [`play`] with the host's files (the raster tools', docs/adr/0231): given to the run computed apart.
fn play_with(
    c: &Value,
    registry: &Registry,
    on_copy: bool,
    files: &Value,
    host_files: Option<Arc<dyn Files>>,
) -> Seen {
    let doc = load(c["document"].as_str().expect("a document"));
    let view = c.get("view").and_then(Value::as_array).map(|v| {
        let n = |i: usize| v[i].as_f64().expect("a number");
        Bounds {
            min_x: n(0),
            min_y: n(1),
            max_x: n(2),
            max_y: n(3),
        }
    });
    let mut host = TestHost {
        doc,
        selection: slots(c.get("selection")),
        view,
    };
    let before = state(&host.doc);
    let mut runner = Runner::new();
    let mut log = Vec::new();
    let lookup = |id: &str| registry.tool(id);
    let outcome = if let Some(id) = c["run"].get("tool").and_then(Value::as_str) {
        let tool = registry
            .tool(id)
            .unwrap_or_else(|| panic!("araç yok: {id}"));
        let values = with_values(&tool, &host.doc, c.get("values"), files);
        if on_copy {
            match runner.prepare(&host, &tool, &values, false, &mut log) {
                Prepared::Ready(job) => {
                    let copy = host.doc.reading_copy();
                    let result = Runner::compute(
                        &job,
                        &copy,
                        &mut Apart {
                            log: &mut log,
                            files: host_files.clone(),
                        },
                    );
                    runner.finish(&mut host, job, result, false, &mut log)
                }
                Prepared::Done(outcome) => outcome,
            }
        } else {
            runner.run(&mut host, &tool, &values, false, &mut log)
        }
    } else {
        let id = c["run"]["model"].as_str().expect("a tool or a model");
        let model = registry
            .model(id)
            .unwrap_or_else(|| panic!("model yok: {id}"));
        let as_tool = model_as_tool(model, &lookup);
        let values = with_values(&as_tool, &host.doc, c.get("values"), files);
        if on_copy {
            let mut copy = TestHost {
                doc: host.doc.reading_copy(),
                selection: host.selection.clone(),
                view: host.view,
            };
            let mut unheard = Vec::new();
            let steps = record_model(
                model,
                &values,
                &mut copy,
                &lookup,
                &mut Apart {
                    log: &mut unheard,
                    files: None,
                },
                &mut log,
                None,
            );
            assert!(unheard.is_empty(), "the steps' messages are the log's");
            // The copy's messages are the run's; the replay's repeat them.
            let mut replayed = Vec::new();
            replay_model(
                model,
                &values,
                &mut runner,
                &mut host,
                &lookup,
                steps,
                &mut replayed,
            )
        } else {
            run_model(model, &values, &mut runner, &mut host, &lookup, &mut log)
        }
    };
    Seen {
        outcome,
        log,
        host,
        before,
    }
}

/// What a run did, in the cases' terms.
fn observed(s: &Seen) -> Value {
    match &s.outcome {
        Outcome::Invalid { issues } => json!({
            "status": "invalid",
            "issues": issues
                .iter()
                .map(|i| match &i.param {
                    Some(p) => json!({ "param": p, "message": i.message }),
                    None => json!({ "message": i.message }),
                })
                .collect::<Vec<_>>(),
        }),
        Outcome::Stopped {
            status, message, ..
        } => json!({ "status": format!("{status:?}").to_lowercase(), "message": message }),
        Outcome::Ok { result, record, .. } => {
            let doc = &s.host.doc;
            let mut known = BTreeSet::new();
            fn walk(nodes: &Value, known: &mut BTreeSet<String>) {
                for n in nodes.as_array().into_iter().flatten() {
                    if let Some(id) = n["id"].as_str() {
                        known.insert(id.to_owned());
                    }
                    walk(&n["children"], known);
                }
            }
            walk(&s.before.layers, &mut known);
            // The groups a run made, and its new layers with their fields and, in a group it made, that
            // group (docs/adr/0217 §7).
            let mut groups = Vec::new();
            fn walk_now(
                nodes: &[kentos_commands::LayerNode],
                known: &BTreeSet<String>,
                groups: &mut Vec<Value>,
            ) {
                for n in nodes {
                    if n.kind == kentos_commands::LayerNodeType::Group && !known.contains(&n.id) {
                        groups.push(json!({ "id": n.id, "name": n.name }));
                    }
                    walk_now(&n.children, known, groups);
                }
            }
            walk_now(doc.layers().nodes(), &known, &mut groups);
            let made: BTreeSet<&str> = groups.iter().filter_map(|g| g["id"].as_str()).collect();
            let layers: Vec<Value> = doc
                .layers()
                .leaves()
                .into_iter()
                .filter(|l| !known.contains(&l.id))
                .map(|l| {
                    let mut v = json!({ "id": l.id, "name": l.name, "style": l.style });
                    if !l.fields.is_empty() {
                        v["fields"] = json!(l.fields);
                    }
                    if let Some(parent) = doc
                        .layers()
                        .parent(&l.id)
                        .filter(|p| made.contains(p.id.as_str()))
                    {
                        v["parent"] = json!(parent.id);
                    }
                    v
                })
                .collect();
            let mut added = Vec::new();
            let mut updated = Vec::new();
            let now = state(doc);
            for (id, e) in &now.objects {
                match s.before.objects.get(id) {
                    None => added.push(e.clone()),
                    Some(old) if old != e => {
                        let mut u = json!({ "id": id, "attrs": e["attrs"] });
                        if let Some(label) = e.get("label") {
                            u["label"] = label.clone();
                        }
                        // A changed geometry is written too (Veri aktar's Geometriyi güncelle).
                        let now = geometry_part(e);
                        if geometry_part(old) != now {
                            u["geometry"] = now;
                        }
                        // A layer changed too (Özniteliğe göre böl's and Seçilenleri çıkar's Taşı, docs/adr/0217).
                        if old["layerId"] != e["layerId"] {
                            u["layerId"] = e["layerId"].clone();
                        }
                        updated.push(u);
                    }
                    Some(_) => {}
                }
            }
            let removed: Vec<u32> = s
                .before
                .objects
                .keys()
                .filter(|id| !now.objects.contains_key(id))
                .copied()
                .collect();
            let log: Vec<Value> = s
                .log
                .iter()
                .map(|l| {
                    let level = match l.level {
                        Level::Info => "info",
                        Level::Warn => "warn",
                    };
                    json!({ "level": level, "text": l.text })
                })
                .collect();
            json!({
                "status": "ok",
                "summary": record.summary,
                "log": log,
                "layers": layers,
                "groups": groups,
                "added": equivalence::by_place(added, &now, &s.before),
                "updated": updated,
                "removed": removed,
                "selection": s.host.selection.iter().map(|s| s.0).collect::<Vec<_>>(),
                "outputs": result.outputs,
            })
        }
    }
}

fn check(c: &Value, s: Seen, tol: f64) -> Vec<String> {
    check_measured(c, s, tol, tol)
}

fn check_measured(c: &Value, s: Seen, tol: f64, measure_tol: f64) -> Vec<String> {
    check_full(c, s, tol, measure_tol, &[])
}

fn check_full(c: &Value, mut s: Seen, tol: f64, measure_tol: f64, more: &[String]) -> Vec<String> {
    let id = c["id"].as_str().unwrap_or("?");
    let got = observed(&s);
    let want = &c["expect"];
    let mut problems = Vec::new();
    let mut expect = |ok: bool, what: &str, got: &Value, want: &Value| {
        if !ok {
            problems.push(format!(
                "{id}: {what}\n    beklenen: {want}\n    gelen:    {got}"
            ));
        }
    };
    expect(
        got["status"] == want["status"],
        "durum",
        &got["status"],
        &want["status"],
    );
    if got["status"] != want["status"] {
        return problems;
    }
    match want["status"].as_str() {
        Some("invalid") => {
            expect(
                same(&got["issues"], &want["issues"]),
                "sorunlar",
                &got["issues"],
                &want["issues"],
            );
            return problems;
        }
        Some("ok") => {}
        _ => {
            expect(
                got["message"] == want["message"],
                "ileti",
                &got["message"],
                &want["message"],
            );
            return problems;
        }
    }
    let or_empty = |v: &Value| if v.is_null() { json!([]) } else { v.clone() };
    expect(
        got["summary"] == want["summary"],
        "özet",
        &got["summary"],
        &want["summary"],
    );
    expect(
        same(&got["log"], &or_empty(&want["log"])),
        "iletiler",
        &got["log"],
        &want["log"],
    );
    expect(
        same(&got["layers"], &or_empty(&want["layers"])),
        "katmanlar",
        &got["layers"],
        &want["layers"],
    );
    expect(
        same(&got["groups"], &or_empty(&want["groups"])),
        "gruplar",
        &got["groups"],
        &want["groups"],
    );
    let shapes = !want["addedShapes"].is_null();
    let (have, wanted) = (
        or_empty(&got["added"]),
        or_empty(&want[if shapes { "addedShapes" } else { "added" }]),
    );
    let (have, wanted) = (
        have.as_array().cloned().unwrap_or_default(),
        wanted.as_array().cloned().unwrap_or_default(),
    );
    if have.len() != wanted.len() {
        expect(
            false,
            "eklenen sayısı",
            &json!(have.len()),
            &json!(wanted.len()),
        );
    } else {
        for (i, (h, w)) in have.iter().zip(&wanted).enumerate() {
            if shapes {
                let why = same_shape(h, w, tol, measure_tol);
                let what = format!("addedShapes[{i}]: {}", why.as_deref().unwrap_or(""));
                expect(why.is_none(), &what, h, w);
            } else {
                expect(same_object(h, w, tol, more), &format!("added[{i}]"), h, w);
            }
        }
    }
    // A changed geometry is compared when the case writes one for an update (Veri aktar's Geometriyi
    // güncelle); the elevations a run writes are compared below.
    let wanted_updates = or_empty(&want["updated"]);
    let shapes = wanted_updates
        .as_array()
        .is_some_and(|u| u.iter().any(|u| u.get("geometry").is_some()));
    let mut got_updates = got["updated"].clone();
    if !shapes {
        for u in got_updates.as_array_mut().into_iter().flatten() {
            if let Some(o) = u.as_object_mut() {
                o.remove("geometry");
            }
        }
    }
    // A changed geometry's numbers within the tolerance when the file names `geometry` among its fields.
    let alike = match (got_updates.as_array(), wanted_updates.as_array()) {
        (Some(h), Some(w)) => {
            h.len() == w.len() && h.iter().zip(w).all(|(h, w)| same_object(h, w, tol, more))
        }
        _ => same(&got_updates, &wanted_updates),
    };
    expect(alike, "değişen", &got_updates, &want["updated"]);
    // The vertices' elevations of the objects a run changed (Eğrilere kot ver), each path's in `elevation::paths`' order.
    for (key, zs) in want["elevations"].as_object().cloned().unwrap_or_default() {
        let got_zs = key
            .parse::<u32>()
            .ok()
            .and_then(|k| s.host.doc.get(Slot(k)))
            .map(|e| {
                kentos_native_application::elevation::paths(e)
                    .iter()
                    .map(|p| p.zs.clone())
                    .collect::<Vec<_>>()
            });
        let want_zs: Option<Vec<Vec<Option<f64>>>> = serde_json::from_value(zs.clone()).ok();
        expect(
            got_zs.is_some() && got_zs == want_zs,
            &format!("kotlar {key}"),
            &json!(got_zs),
            &zs,
        );
    }
    expect(
        same(&got["removed"], &or_empty(&want["removed"])),
        "silinen",
        &got["removed"],
        &want["removed"],
    );
    if !want["selection"].is_null() {
        expect(
            same(&got["selection"], &want["selection"]),
            "seçim",
            &got["selection"],
            &want["selection"],
        );
    }
    if let Some(outputs) = want["outputs"].as_object() {
        for (k, v) in outputs {
            expect(
                same(&got["outputs"][k], v),
                &format!("outputs.{k}"),
                &got["outputs"][k],
                v,
            );
        }
    }
    // One undo step takes the whole run back, and redo brings it again; a
    // run that edits nothing leaves no step.
    let doc = &mut s.host.doc;
    if want["undo"].is_null() {
        expect(
            !doc.can_undo(),
            "geri alınacak adım olmamalı",
            &json!(doc.can_undo()),
            &json!(false),
        );
        return problems;
    }
    let after = state(doc);
    let undone = doc.undo();
    expect(
        undone.as_deref() == want["undo"].as_str(),
        "geri alma adımı",
        &json!(undone),
        &want["undo"],
    );
    expect(
        state(doc) == s.before,
        "geri alınınca çizim eski hâline dönmeli",
        &json!(null),
        &json!(null),
    );
    expect(
        !doc.can_undo(),
        "tek adım",
        &json!(doc.can_undo()),
        &json!(false),
    );
    doc.redo();
    expect(
        state(doc) == after,
        "yinelenince sonuç geri gelmeli",
        &json!(null),
        &json!(null),
    );
    problems
}

fn case_file(name: &str) -> Value {
    let file: Value = serde_json::from_str(&fixture(name)).expect("the case file reads");
    assert_eq!(
        (file["format"].as_str(), file["version"].as_u64()),
        (Some("kentos.processing-cases"), Some(1)),
        "{name}: a v1 case file"
    );
    file
}

fn cases() -> Value {
    case_file("cases.json")
}

fn table_point_cases(name: &str, at_least: usize) {
    let file = case_file(name);
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let more: Vec<String> = file["toleranceFields"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check_full(
            c,
            play(c, &registry, false, &file["files"]),
            tol,
            tol,
            &more,
        );
        found.extend(check_full(
            c,
            play(c, &registry, true, &file["files"]),
            tol,
            tol,
            &more,
        ));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= at_least, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// An online provider's answer, canned (the reference's real Nominatim
/// answer, fixtures/geocode/v1/answers), and the requests it heard.
struct Canned {
    providers: Vec<kentos_services::geocode::Provider>,
    body: Vec<u8>,
    heard: Mutex<Vec<String>>,
}

impl kentos_processing::address::AddressHost for Canned {
    fn providers(&self) -> Vec<kentos_services::geocode::Provider> {
        self.providers.clone()
    }

    fn ask(
        &self,
        _provider: &kentos_services::geocode::Provider,
        request: &kentos_services::geocode::request::GeoRequest,
        _stop: &dyn Fn() -> bool,
    ) -> Result<Vec<u8>, String> {
        self.heard
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(request.url.clone());
        Ok(self.body.clone())
    }
}

/// A background run's messages with the device's providers.
struct Online<'a> {
    log: &'a mut Vec<LogLine>,
    host: Arc<Canned>,
}

impl Feedback for Online<'_> {
    fn addresses(&self) -> Option<Arc<dyn kentos_processing::address::AddressHost>> {
        Some(self.host.clone())
    }

    fn progress(&mut self, _fraction: f64, _label: &str) {}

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
        false
    }
}

/// The scene of Veri aktar's timing (docs/adr/0216 §7):
/// 10 000 parcels on a layer with
/// typed fields, and a deed list of 10 000 rows, 9 900 of them the parcels'
/// and 100 new ones with their east and north.
pub fn transfer_scene() -> (Document, Values) {
    let (e0, n0) = (487_000.0, 4_420_000.0);
    let mut entities = Vec::with_capacity(10_000);
    for i in 0..10_000usize {
        let (x, y) = (e0 + (i % 100) as f64 * 20.0, n0 + (i / 100) as f64 * 20.0);
        entities.push(format!(
            r#"{{"kind":"polygon","id":{},"layerId":"parsel","attrs":{{"Parsel":"{}","Ada":"101","Mahalle":"Merkez"}},"pts":[{{"x":{x},"y":{y}}},{{"x":{},"y":{y}}},{{"x":{},"y":{}}},{{"x":{x},"y":{}}}]}}"#,
            i + 1,
            i + 1,
            x + 20.0,
            x + 20.0,
            y + 20.0,
            y + 20.0
        ));
    }
    let fields = r#"[{"name":"Parsel","kind":"integer","required":true},{"name":"Ada","kind":"integer","required":true},
        {"name":"Malik","kind":"text","length":40},{"name":"Hisse","kind":"text"},{"name":"Alan","kind":"decimal","scale":2},
        {"name":"Tescil","kind":"date"},{"name":"Durum","kind":"text","default":"Beyanlı"},
        {"name":"Mahalle","kind":"text","required":true,"default":"Merkez"}]"#;
    let json = format!(
        r#"{{"format":"kentos.document","version":1,"name":"Tapu","settings":{{"srid":5256,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000,"workspace":"gis","drawingFont":"barlow"}},
            "origin":{{"x":{e0},"y":{n0}}},"layers":[{{"id":"parsel","name":"Parsel","type":"layer","visible":true,"locked":false,"expanded":true,
            "style":{{"color":"fg","lineType":"continuous","lineWeight":0.25}},"fields":{fields},"children":[]}}],"activeLayer":"parsel","entities":[{}],"styles":{{"items":[],"categories":[]}}}}"#,
        entities.join(",")
    );
    let doc =
        Document::from_snapshot(DocumentSnapshotV1::from_json(&json).expect("the drawing reads"))
            .expect("the drawing opens");
    let mut rows = vec![json!([
        "PARSEL",
        "ADA",
        "MALIK_ADI",
        "HISSE",
        "YUZOLCUM",
        "TESCIL_TARIHI",
        "Y",
        "X"
    ])];
    for i in 1..=10_000usize {
        let key = if i <= 9_900 { i } else { 10_000 + i - 9_900 };
        rows.push(json!([
            key.to_string(),
            "101",
            format!("Malik {i}"),
            "1/2",
            format!("{},25", 400 + i % 100),
            "03.05.2021",
            format!("{}", e0 + 2_100.0 + (i % 10) as f64),
            format!("{}", n0 + (i / 10) as f64)
        ]));
    }
    let values: Values = [
        ("target", json!({ "scope": "layer", "layerId": "parsel" })),
        ("targetKey", json!("Parsel")),
        ("sourceKind", json!("file")),
        ("file", json!({ "name": "tapu.csv", "rows": rows })),
        ("sourceKey", json!("PARSEL")),
        (
            "map",
            json!([
                { "target": "Malik", "source": "MALIK_ADI", "default": "" },
                { "target": "Hisse", "source": "HISSE", "default": "" },
                { "target": "Alan", "source": "YUZOLCUM", "default": "" },
                { "target": "Tescil", "source": "TESCIL_TARIHI", "default": "" },
                { "target": "Ada", "source": "ADA", "default": "" },
            ]),
        ),
        ("existing", json!("overwrite")),
        ("geometry", json!(false)),
        ("append", json!(true)),
        ("east", json!("Y")),
        ("north", json!("X")),
        ("reportOnly", json!(false)),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v))
    .collect();
    (doc, values)
}

/// Katman işlemleri's timing scene (docs/adr/0217 §9): 100 000 parcels on a
/// 20 m grid in two layers of 50 000, Pa and Pb; Mahalle of 50 values, Ada of
/// 1000, Parsel their own; every hundredth parcel a copy of the one before it
/// (values and shape), so 1000 duplicates, and every Mahalle and Ada pair
/// comes twice in a hundred, so every object's shape is weighed.
pub fn layer_scene() -> Document {
    let (e0, n0) = (487_000.0, 4_420_000.0);
    let mut entities = Vec::with_capacity(100_000);
    for i in 0..100_000usize {
        let k = if i % 100 == 99 { i - 1 } else { i };
        let (x, y) = (e0 + (k % 316) as f64 * 20.0, n0 + (k / 316) as f64 * 20.0);
        let size = 10.0 + (k % 7) as f64;
        entities.push(format!(
            r#"{{"kind":"polygon","id":{},"layerId":"{}","attrs":{{"Parsel":"{}","Ada":"{}","Mahalle":"Mahalle {}"}},"pts":[{{"x":{x},"y":{y}}},{{"x":{},"y":{y}}},{{"x":{},"y":{}}},{{"x":{x},"y":{}}}]}}"#,
            i + 1,
            if i < 50_000 { "pa" } else { "pb" },
            k + 1,
            (k / 100) % 1000,
            k % 50 + 1,
            x + size,
            x + size,
            y + size,
            y + size
        ));
    }
    let layer = |id: &str, name: &str| {
        format!(
            r#"{{"id":"{id}","name":"{name}","type":"layer","visible":true,"locked":false,"expanded":true,
            "style":{{"color":"fg","lineType":"continuous","lineWeight":0.25}},"children":[]}}"#
        )
    };
    let json = format!(
        r#"{{"format":"kentos.document","version":1,"name":"Katmanlar","settings":{{"srid":5256,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000,"workspace":"gis","drawingFont":"barlow"}},
            "origin":{{"x":{e0},"y":{n0}}},"layers":[{},{}],"activeLayer":"pa","entities":[{}],"styles":{{"items":[],"categories":[]}}}}"#,
        layer("pa", "Pa"),
        layer("pb", "Pb"),
        entities.join(",")
    );
    Document::from_snapshot(DocumentSnapshotV1::from_json(&json).expect("the drawing reads"))
        .expect("the drawing opens")
}

/// Geometri dönüştürme's points scene (docs/adr/0218 §13): 100 000 points
/// on a grid in one layer, Hat of 1000 values, Sıra counting down within
/// each hat (so ordering moves every point), each with an elevation.
pub fn route_points_scene() -> Document {
    let (e0, n0) = (487_000.0, 4_420_000.0);
    let mut entities = Vec::with_capacity(100_000);
    for i in 0..100_000usize {
        let (x, y) = (e0 + (i % 400) as f64 * 5.0, n0 + (i / 400) as f64 * 5.0);
        entities.push(format!(
            r#"{{"kind":"point","id":{},"layerId":"nokta","attrs":{{"Hat":"H{}","Sıra":"{}"}},"p":{{"x":{x},"y":{y}}},"z":{}}}"#,
            i + 1,
            i % 1000,
            100 - i / 1000,
            (i % 97) as f64 / 4.0
        ));
    }
    let json = format!(
        r#"{{"format":"kentos.document","version":1,"name":"Noktalar","settings":{{"srid":5256,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000,"workspace":"gis","drawingFont":"barlow"}},
            "origin":{{"x":{e0},"y":{n0}}},"layers":[{{"id":"nokta","name":"Nokta","type":"layer","visible":true,"locked":false,"expanded":true,
            "style":{{"color":"fg","lineType":"continuous","lineWeight":0.25}},"children":[]}}],"activeLayer":"nokta","entities":[{}],"styles":{{"items":[],"categories":[]}}}}"#,
        entities.join(",")
    );
    Document::from_snapshot(DocumentSnapshotV1::from_json(&json).expect("the drawing reads"))
        .expect("the drawing opens")
}

/// A table of 100 000 rows of east, north, bearing and length (a decimal
/// comma in every tenth), as a chosen file's value holds it.
pub fn bearing_table() -> Value {
    let mut rows = vec![json!(["Ad", "Doğu", "Kuzey", "Semt", "Uzunluk"])];
    for i in 0..100_000usize {
        let semt = if i % 10 == 0 {
            format!("{},5", i % 400)
        } else {
            format!("{}", (i * 7) % 400)
        };
        rows.push(json!([
            format!("S{i}"),
            format!("{}", 487_000 + (i % 400) * 5),
            format!("{}", 4_420_000 + (i / 400) * 5),
            semt,
            format!("{}", 5 + i % 20)
        ]));
    }
    json!({ "name": "semt.csv", "rows": rows })
}

/// A table of 100 000 surveyed points (name, east, north, elevation, code;
/// a decimal comma in every tenth) in the project's plane, or as longitudes
/// and latitudes in WGS 84 (degrees and fractions, every tenth in degrees,
/// minutes and seconds), as a chosen file's value holds it.
pub fn point_table(geographic: bool) -> Value {
    let mut rows = vec![json!(["Ad", "Doğu", "Kuzey", "Kot", "Kod"])];
    for i in 0..100_000usize {
        let (e, n) = if geographic {
            let (lon, lat) = (
                35.95 + (i % 400) as f64 * 0.0002,
                39.85 + (i / 400) as f64 * 0.0002,
            );
            if i % 10 == 0 {
                let dms = |v: f64| {
                    let d = v.trunc();
                    let m = ((v - d) * 60.0).trunc();
                    format!("{d} {m} {:.3}", ((v - d) * 60.0 - m) * 60.0)
                };
                (dms(lon), dms(lat))
            } else {
                (format!("{lon:.7}"), format!("{lat:.7}"))
            }
        } else {
            let (e, n) = (
                487_000.0 + (i % 400) as f64 * 5.0 + 0.125,
                4_420_000.0 + (i / 400) as f64 * 5.0 + 0.5,
            );
            if i % 10 == 0 {
                (
                    format!("{e}").replace('.', ","),
                    format!("{n}").replace('.', ","),
                )
            } else {
                (format!("{e}"), format!("{n}"))
            }
        };
        let code = ["SN", "YL", "BN"][i % 3];
        rows.push(json!([
            format!("N{i}"),
            e,
            n,
            format!("{}", 800 + i % 97),
            code
        ]));
    }
    json!({ "name": if geographic { "wgs84.csv" } else { "duzlem.csv" }, "rows": rows })
}

/// 100 000 survey points scattered over 2 km by 2 km to the centimetre (a
/// 32-bit congruential sequence).
pub fn scatter_scene() -> Document {
    let (e0, n0) = (487_000.0, 4_420_000.0);
    let mut x = 20_261_011u32;
    let mut next = || {
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(x % 200_000) / 100.0
    };
    let mut entities = Vec::with_capacity(100_000);
    for i in 0..100_000usize {
        let (dx, dy) = (next(), next());
        entities.push(format!(
            r#"{{"kind":"point","id":{},"layerId":"nokta","attrs":{{"No":"P{}"}},"p":{{"x":{},"y":{}}}}}"#,
            i + 1,
            i + 1,
            e0 + dx,
            n0 + dy
        ));
    }
    let json = format!(
        r#"{{"format":"kentos.document","version":1,"name":"Noktalar","settings":{{"srid":5256,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000,"workspace":"gis","drawingFont":"barlow"}},
            "origin":{{"x":{e0},"y":{n0}}},"layers":[{{"id":"nokta","name":"Nokta","type":"layer","visible":true,"locked":false,"expanded":true,
            "style":{{"color":"fg","lineType":"continuous","lineWeight":0.25}},"children":[]}}],"activeLayer":"nokta","entities":[{}],"styles":{{"items":[],"categories":[]}}}}"#,
        entities.join(",")
    );
    Document::from_snapshot(DocumentSnapshotV1::from_json(&json).expect("the drawing reads"))
        .expect("the drawing opens")
}

// Yüzey analizi's cases (docs/adr/0231): the raster tools over the host's files.
#[path = "cases/surface.rs"]
mod surface;

// Nokta bulutu araçları (docs/adr/0207 §7, 0652): the clouds read back from the files the runs write.
#[path = "cases/clouds.rs"]
mod clouds;

// The analysis environment (docs/adr/0643): its grids, its values whichever block layout the raster has.
#[path = "cases/environment.rs"]
mod environment;

// The window's run and cad.processing.run's are one run (docs/adr/0548).
#[path = "cases/equivalence.rs"]
mod equivalence;

/// Ten star-shaped areas of 10 000 vertices each (100 000 in all), for Alt
/// bölümlere ayır's timing (docs/adr/0220 §7).
pub fn stars_scene() -> Document {
    let (e0, n0) = (487_000.0, 4_420_000.0);
    let mut entities = Vec::with_capacity(10);
    for s in 0..10usize {
        let (cx, cy) = (e0 + 1000.0 * s as f64, n0);
        let pts: Vec<String> = (0..10_000usize)
            .map(|i| {
                let t = std::f64::consts::PI * i as f64 / 5000.0;
                let r = if i % 2 == 0 {
                    400.0
                } else {
                    300.0 + (i % 7) as f64 * 10.0
                };
                format!(r#"{{"x":{},"y":{}}}"#, cx + r * t.cos(), cy + r * t.sin())
            })
            .collect();
        entities.push(format!(
            r#"{{"kind":"polygon","id":{},"layerId":"y","attrs":{{"Ad":"Yıldız {}"}},"pts":[{}]}}"#,
            s + 1,
            s + 1,
            pts.join(",")
        ));
    }
    let json = format!(
        r#"{{"format":"kentos.document","version":1,"name":"Yıldızlar","settings":{{"srid":5256,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000,"workspace":"gis","drawingFont":"barlow"}},
            "origin":{{"x":{e0},"y":{n0}}},"layers":[{{"id":"y","name":"Yıldız","type":"layer","visible":true,"locked":false,"expanded":true,
            "style":{{"color":"fg","lineType":"continuous","lineWeight":0.25}},"children":[]}}],"activeLayer":"y","entities":[{}],"styles":{{"items":[],"categories":[]}}}}"#,
        entities.join(",")
    );
    Document::from_snapshot(DocumentSnapshotV1::from_json(&json).expect("the drawing reads"))
        .expect("the drawing opens")
}

/// A polygon of the timings' scenes: its id, attributes JSON and ring.
type Polygon = (usize, String, Vec<(f64, f64)>);

/// A drawing of `polygons` on one layer, for the timings.
fn polygons_scene(name: &str, polygons: Vec<Polygon>) -> Document {
    let (e0, n0) = (487_000.0, 4_420_000.0);
    let entities: Vec<String> = polygons
        .into_iter()
        .map(|(id, attrs, ring)| {
            let pts: Vec<String> = ring
                .iter()
                .map(|(x, y)| format!(r#"{{"x":{},"y":{}}}"#, e0 + x, n0 + y))
                .collect();
            format!(
                r#"{{"kind":"polygon","id":{id},"layerId":"g","attrs":{attrs},"pts":[{}]}}"#,
                pts.join(",")
            )
        })
        .collect();
    let json = format!(
        r#"{{"format":"kentos.document","version":1,"name":"{name}","settings":{{"srid":5256,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000,"workspace":"gis","drawingFont":"barlow"}},
            "origin":{{"x":{e0},"y":{n0}}},"layers":[{{"id":"g","name":"Genelleştirme","type":"layer","visible":true,"locked":false,"expanded":true,
            "style":{{"color":"fg","lineType":"continuous","lineWeight":0.25}},"children":[]}}],"activeLayer":"g","entities":[{}],"styles":{{"items":[],"categories":[]}}}}"#,
        entities.join(",")
    );
    Document::from_snapshot(DocumentSnapshotV1::from_json(&json).expect("the drawing reads"))
        .expect("the drawing opens")
}

/// A wobble of a grid edge's inner vertex `k` (±0.08 m), the same for both parcels that share the edge.
fn wobble(a: usize, b: usize, k: usize) -> f64 {
    (((a * 31 + b * 17 + k * 7) % 9) as f64 - 4.0) * 0.02
}

/// A coverage of `cols` × `rows` parcels of 20 m, each side with three inner
/// vertices that wobble (16 vertices a parcel), neighbours sharing them
/// exactly (docs/adr/0221 §10).
pub fn coverage_scene(cols: usize, rows: usize) -> Document {
    let mut polygons = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        for c in 0..cols {
            let (x0, y0) = (c as f64 * 20.0, r as f64 * 20.0);
            let (x1, y1) = (x0 + 20.0, y0 + 20.0);
            let mut ring = vec![(x0, y0)];
            // Bottom: the horizontal edge (c, r); right: the vertical edge (c + 1, r); top and left reversed.
            for k in 1..4 {
                ring.push((x0 + 5.0 * k as f64, y0 + wobble(c, 2 * r, k)));
            }
            ring.push((x1, y0));
            for k in 1..4 {
                ring.push((x1 + wobble(c + 1, 2 * r + 1, k), y0 + 5.0 * k as f64));
            }
            ring.push((x1, y1));
            for k in (1..4).rev() {
                ring.push((x0 + 5.0 * k as f64, y1 + wobble(c, 2 * (r + 1), k)));
            }
            ring.push((x0, y1));
            for k in (1..4).rev() {
                ring.push((x0 + wobble(c, 2 * r + 1, k), y0 + 5.0 * k as f64));
            }
            let id = r * cols + c + 1;
            polygons.push((id, format!(r#"{{"Parsel":"{id}"}}"#), ring));
        }
    }
    polygons_scene("Kaplama", polygons)
}

/// `blocks` blocks of four buildings 3 m apart, 40 m from the next block:
/// each a 12 × 8 m building with a 0.8 m step on its top side, its corners
/// off by up to 0.15 m and the whole turned up to 1.2° (docs/adr/0221 §10).
pub fn buildings_scene(blocks: usize) -> Document {
    let shape = [
        (0.0, 0.0),
        (12.0, 0.0),
        (12.0, 8.0),
        (6.0, 8.0),
        (6.0, 8.8),
        (0.0, 8.8),
    ];
    let per_row = 50;
    let mut polygons = Vec::with_capacity(blocks * 4);
    let mut id = 0;
    for b in 0..blocks {
        let (bx, by) = ((b % per_row) as f64 * 70.0, (b / per_row) as f64 * 60.0);
        for (ox, oy) in [(0.0, 0.0), (15.0, 0.0), (0.0, 11.8), (15.0, 11.8)] {
            id += 1;
            let turn = ((id % 7) as f64 - 3.0) * 0.4 * std::f64::consts::PI / 180.0;
            let (sin, cos) = turn.sin_cos();
            let ring: Vec<(f64, f64)> = shape
                .iter()
                .enumerate()
                .map(|(i, &(x, y))| {
                    let (nx, ny) = (
                        ((id * 7 + i * 3) % 7) as f64 * 0.05 - 0.15,
                        ((id * 5 + i * 11) % 7) as f64 * 0.05 - 0.15,
                    );
                    let (x, y) = (x - 6.0 + nx, y - 4.4 + ny);
                    (
                        bx + ox + 6.0 + x * cos - y * sin,
                        by + oy + 4.4 + x * sin + y * cos,
                    )
                })
                .collect();
            polygons.push((id, format!(r#"{{"Bina":"{id}","Blok":"{}"}}"#, b + 1), ring));
        }
    }
    polygons_scene("Binalar", polygons)
}

/// Rows of parcels 20 m deep, nineteen 20 m wide then a 2 m sliver (40 m²,
/// 5 % of them), neighbours sharing their sides (docs/adr/0221 §10).
pub fn slivers_scene(cols: usize, rows: usize) -> Document {
    let mut polygons = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        let mut x = 0.0;
        let y0 = r as f64 * 20.0;
        for c in 0..cols {
            let w = if c % 20 == 19 { 2.0 } else { 20.0 };
            let id = r * cols + c + 1;
            polygons.push((
                id,
                format!(r#"{{"Parsel":"{id}"}}"#),
                vec![(x, y0), (x + w, y0), (x + w, y0 + 20.0), (x, y0 + 20.0)],
            ));
            x += w;
        }
    }
    polygons_scene("Şeritler", polygons)
}
