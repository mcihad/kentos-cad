//! The XYZ work's baseline (docs/adr/9407 Doğrulama, plan/geometri.md GM-20): time and memory before the core
//! carries Z, measured again with the same data after GM-21 and GM-23:
//!
//! - **a GIS layer of a million vertices:** 10 000 areas of 100 vertices with Z, a GeoJSON taken in
//!   (`file.import.geojson`: read, the Zs split off as `zs`, written);
//! - **100 000 vertices of contours:** `road.terrains.contours` on a terrain of 150 × 150 points (built, crossed,
//!   written as 3D polylines whose vertices all hold their level);
//! - **a large edit:** Ötele's copy of a 3D polyline of 10 000 vertices written (`cad.entities.edit`) without its
//!   Zs: each vertex takes the Z of the one in its place in the order (`elevation::keep`, docs/adr/9407 decision 11:
//!   O(V)). Until GM-23 each was first looked for by place on every source vertex (the carry by place: O(V·S)).
//!
//! Each is timed as the best and median of its runs; the process's resident memory (`/proc/self/status`, Linux) is
//! read after each, its peak reset before (`/proc/self/clear_refs`).
//!
//! ```text
//! cargo test --release -p kentos-native-application --test all xyz_timing -- --ignored --nocapture --test-threads=1
//! ```

use std::time::Instant;

use kentos_commands::{CallOp, DocumentSnapshotV1, DocumentSnapshotV2};
use kentos_domain::{Document, Slot};
use kentos_native_application::{ExecutionContext, registry};
use serde_json::{Value, json};

const CONTOURS: &str =
    include_str!("../../../../../fixtures/commands/v1/road.terrains.contours.json");

/// Runs `command` on `doc`, its time in milliseconds and its output; anything but completed stops the run.
fn run(doc: &mut Document, command: &str, input: &Value) -> (f64, Value) {
    let t = Instant::now();
    let answer = registry::run(
        &mut ExecutionContext::new(doc),
        command,
        CallOp::Execute,
        input.clone(),
    )
    .unwrap_or_else(|e| panic!("{command}: {e:?}"));
    let took = ms(t);
    assert_eq!(answer["status"], "completed", "{command}: {answer}");
    (took, answer["output"].clone())
}

fn resident_mb() -> (f64, f64) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |name: &str| {
        status
            .lines()
            .find(|l| l.starts_with(name))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|kb| kb.parse::<f64>().ok())
            .map_or(0.0, |kb| kb / 1024.0)
    };
    (field("VmRSS:"), field("VmHWM:"))
}

/// The peak resident memory starts again from now (Linux: 5 to `clear_refs`).
fn reset_peak() {
    let _ = std::fs::write("/proc/self/clear_refs", "5");
}

fn times(mut f: impl FnMut() -> f64, runs: usize) -> (f64, f64) {
    let mut t: Vec<f64> = (0..runs).map(|_| f()).collect();
    t.sort_by(f64::total_cmp);
    (t[0], t[runs / 2])
}

fn report(what: &str, (best, median): (f64, f64), count: usize) {
    let (rss, peak) = resident_mb();
    println!(
        "{what:<34} {count:>9} köşe  en iyi {best:>9.1} ms  ortanca {median:>9.1} ms  RSS {rss:>6.0} MB  tepe {peak:>6.0} MB"
    );
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}

fn snapshot(name: &str, settings: Value, layers: Value, entities: Vec<Value>) -> Document {
    let s = json!({"format":"kentos.document","version":1,"name":name,"settings":settings,
        "origin":{"x":0,"y":0},"layers":layers,"activeLayer":"cizim","entities":entities,
        "styles":{"items":[],"categories":[]}});
    Document::from_snapshot(DocumentSnapshotV1::from_json(&s.to_string()).expect("reads"))
        .expect("opens")
}

fn layer(id: &str) -> Value {
    json!({"id":id,"name":id,"type":"layer","visible":true,"locked":false,"expanded":true,
        "style":{"color":"fg","lineType":"continuous","lineWeight":0.18},"children":[]})
}

/// 10 000 areas of 100 vertices with Z, TUREF / TM30 metres, as one GeoJSON file.
fn layer_file(dir: &std::path::Path) -> (std::path::PathBuf, usize) {
    let mut out = String::from(
        r#"{"type":"FeatureCollection","crs":{"type":"name","properties":{"name":"urn:ogc:def:crs:EPSG::5254"}},"features":["#,
    );
    let mut vertices = 0;
    for i in 0..10_000u32 {
        let (cx, cy) = (
            487_000.0 + f64::from(i % 100) * 40.0,
            4_420_000.0 + f64::from(i / 100) * 40.0,
        );
        let mut ring = String::new();
        for k in 0..=100u32 {
            let a = f64::from(k % 100) * std::f64::consts::TAU / 100.0;
            let (x, y) = (
                cx + 15.0 * kentos_num::cos(a),
                cy + 15.0 * kentos_num::sin(a),
            );
            let z = 1040.0 + 0.01 * f64::from(i % 997) + 0.25 * kentos_num::sin(3.0 * a);
            if k > 0 {
                ring.push(',');
            }
            ring.push_str(&format!("[{x},{y},{z}]"));
        }
        vertices += 100;
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            r#"{{"type":"Feature","properties":{{"no":{i}}},"geometry":{{"type":"Polygon","coordinates":[[{ring}]]}}}}"#
        ));
    }
    out.push_str("]}");
    let path = dir.join("katman.geojson");
    std::fs::write(&path, out).expect("written");
    (path, vertices)
}

fn gis_layer(dir: &std::path::Path) {
    let (path, vertices) = layer_file(dir);
    let empty = snapshot(
        "CBS",
        json!({"srid":5254,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"deg","plotScale":1000}),
        json!([layer("cizim")]),
        Vec::new(),
    );
    let input = json!({"path": path.display().to_string()});
    reset_peak();
    let mut kept = None;
    let t = times(
        || {
            let mut doc = empty.clone();
            let (took, _) = run(&mut doc, "file.import.geojson", &input);
            kept = Some(doc);
            took
        },
        3,
    );
    report("CBS katmanı (GeoJSON alımı)", t, vertices);
    drop(kept);
}

/// A hill over 150 × 150 points 5 m apart, on the contour cases' road project (its layers and settings), its one
/// surface made of them.
fn terrain() -> Document {
    let file: Value = serde_json::from_str(CONTOURS).expect("the contour cases");
    let mut setup = file["setup"].clone();
    let (mut entities, mut uids) = (Vec::new(), Vec::new());
    let mut id = 0u64;
    for j in 0..150u32 {
        for i in 0..150u32 {
            id += 1;
            let (x, y) = (f64::from(i) * 5.0, f64::from(j) * 5.0);
            let z =
                100.0 + 20.0 * kentos_num::sin(x / 50.0) * kentos_num::cos(y / 70.0) + 0.002 * x;
            entities.push(json!({"kind":"point","id":id,"layerId":"zemin","attrs":{},"p":{"x":x,"y":y},"z":z}));
            uids.push(json!(format!("0192f5a0-7c3e-7d4a-9b1e-{id:012x}")));
        }
    }
    setup["entities"] = Value::Array(entities);
    setup["uids"] = Value::Array(uids);
    setup["settings"]["road"]["surfaces"] =
        json!([{"id": "t-1", "name": "Zemin", "points": {"layers": ["zemin"]}}]);
    let snapshot: DocumentSnapshotV2 = serde_json::from_value(setup).expect("a road project");
    Document::from_snapshot_v2(snapshot).expect("opens")
}

fn contours() {
    let base = terrain();
    let input = json!({"surface": "t-1", "interval": 0.25, "layerId": "esyukselti"});
    reset_peak();
    let mut vertices = 0;
    let t = times(
        || {
            let mut doc = base.clone();
            let (took, output) = run(&mut doc, "road.terrains.contours", &input);
            vertices = output["lines"]
                .as_array()
                .expect("lines")
                .iter()
                .map(|l| l["points"].as_array().map_or(0, Vec::len))
                .sum();
            took
        },
        3,
    );
    report("eşyükselti (road.terrains.contours)", t, vertices);
}

/// A 3D polyline of `n` vertices zigzagging east, its Ötele copy 1 m north.
fn edit_large(n: u32) {
    let pts: Vec<Value> = (0..n)
        .map(|i| json!({"x": 487_000.0 + f64::from(i) * 2.0, "y": 4_420_000.0 + f64::from(i % 2) * 1.5}))
        .collect();
    let zs: Vec<Value> = (0..n)
        .map(|i| json!(1040.0 + 0.001 * f64::from(i)))
        .collect();
    let doc = snapshot(
        "Düzenleme",
        json!({"srid":5254,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"deg","plotScale":1000}),
        json!([layer("cizim")]),
        vec![json!({"kind":"polyline","id":1,"layerId":"cizim","attrs":{},"pts":pts,"zs":zs})],
    );
    let uid = doc.uid(Slot(1)).expect("the polyline's id").to_string();
    let copy: Vec<Value> = (0..n)
        .map(|i| json!({"x": 487_000.0 + f64::from(i) * 2.0, "y": 4_420_001.0 + f64::from(i % 2) * 1.5}))
        .collect();
    let input = json!({"operation":"offset","changes":[
        {"kind":"add","from":uid,"geometry":{"kind":"polyline","pts":copy}}]});
    reset_peak();
    let t = times(
        || {
            let mut doc = doc.clone();
            run(&mut doc, "cad.entities.edit", &input).0
        },
        3,
    );
    report("büyük düzenleme (Ötele, yerinde kot)", t, n as usize);
}

#[test]
#[ignore = "a timing, run on purpose in release"]
fn xyz_timing() {
    let dir = std::env::temp_dir().join(format!("kentos-xyz-timing-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let (rss, _) = resident_mb();
    println!("başlangıç: RSS {rss:.0} MB");
    gis_layer(&dir);
    contours();
    edit_large(10_000);
    let _ = std::fs::remove_dir_all(&dir);
}
