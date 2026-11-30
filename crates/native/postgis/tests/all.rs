// A bound layer on PostGIS (docs/adr/0505), end to end through the product commands. Runs against the throwaway
// database `scripts/fixtures/postgis_cases.py` starts (docker, never the developer's 5432), which loads a sample
// GeoPackage into the schema `kadastro` with ogr2ogr; without KENTOS_PG_URL it is skipped. What it saw goes to
// KENTOS_PG_OUT as JSON, and the script checks it, and the database after the writes, with psycopg2.

use kentos_contracts::CallOp;
use kentos_domain::Document;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
#[path = "all/layers_and_runs.rs"]
mod layers_and_runs;
use layers_and_runs::*;
#[path = "all/driver_values.rs"]
mod driver_values;
#[path = "all/tables.rs"]
mod tables;
use kentos_native_application::{ExecutionContext, registry};
use serde_json::{Value, json};

/// Adds a test's part (an object's keys) to the JSON object in KENTOS_PG_OUT, which the script reads; the tests run one
/// at a time (docs/adr/0754), so no part overwrites another's.
fn record(part: Value) {
    let Ok(out) = std::env::var("KENTOS_PG_OUT") else {
        return;
    };
    let mut all = std::fs::read_to_string(&out)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Map<String, Value>>(&t).ok())
        .unwrap_or_default();
    if let Value::Object(part) = part {
        all.extend(part);
    }
    std::fs::write(
        out,
        serde_json::to_string_pretty(&Value::Object(all)).expect("json"),
    )
    .expect("written");
}

fn run(doc: &mut Document, command: &str, op: CallOp, input: Value) -> Value {
    registry::run(&mut ExecutionContext::new(doc), command, op, input).expect("runs")
}

fn ok(answer: &Value) -> &Value {
    assert_eq!(answer["status"], "completed", "{answer}");
    &answer["output"]
}

fn doc() -> Document {
    let setup = json!({
        "format": "kentos.document", "version": 1, "name": "PostGIS",
        "settings": { "srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                      "plotScale": 1000, "workspace": "cad" },
        "origin": { "x": 0.0, "y": 0.0 },
        "layers": [{ "id": "cizim", "name": "Çizim", "type": "layer", "visible": true, "locked": false, "expanded": true,
                     "style": { "color": "fg", "lineType": "continuous", "lineWeight": 0.25 }, "children": [] }],
        "activeLayer": "cizim", "entities": [], "styles": { "items": [], "categories": [] }
    });
    let snapshot =
        kentos_contracts::DocumentSnapshotV1::from_json(&setup.to_string()).expect("setup");
    Document::from_snapshot(snapshot).expect("setup")
}

fn state(doc: &mut Document) -> Value {
    ok(&run(
        doc,
        "cad.sources.describe",
        CallOp::Execute,
        json!({}),
    ))["links"][0]
        .clone()
}

#[test]
fn without_a_provider_or_with_a_password_nothing_is_reached() {
    let mut d = doc();
    let refused = run(
        &mut d,
        "cad.sources.describe",
        CallOp::Execute,
        json!({ "path": "postgresql://cbs:gizli@db/kent" }),
    );
    assert_eq!(refused["error"]["code"], "invalid_address");
}

#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn a_postgis_table_is_bound_written_and_read_again() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    kentos_postgis::register();
    let mut d = doc();
    let mut seen = serde_json::Map::new();
    let tables = ok(&run(
        &mut d,
        "cad.sources.describe",
        CallOp::Execute,
        json!({ "path": url }),
    ))
    .clone();
    seen.insert("tables".into(), tables["tables"].clone());
    let linked = ok(&run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "kadastro.parsel" } }),
    ))
    .clone();
    seen.insert("linked".into(), linked.clone());
    let layer = linked["link"]["layer"].as_str().expect("layer").to_owned();
    let objects: Vec<Value> = d
        .by_layer_with_uids(&layer)
        .map(|(u, e)| json!({ "uid": u.to_string(), "kind": serde_json::to_value(e).expect("json")["kind"], "attrs": e.base().attrs }))
        .collect();
    seen.insert("objects".into(), json!(objects));
    let first = state(&mut d);
    assert_eq!(
        (
            first["edited"].clone(),
            first["added"].clone(),
            first["modified"].clone(),
            first["removed"].clone()
        ),
        (json!(false), json!(0), json!(0), json!(0)),
        "a bound table matches its layer: {first}"
    );
    // Edit: a parcel renamed, one deleted, a triangle drawn, a field the table lacks.
    let uids: Vec<String> = objects
        .iter()
        .map(|o| o["uid"].as_str().expect("uid").to_owned())
        .collect();
    ok(&run(
        &mut d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uids[0]], "attrs": { "ada": "Yeni Mahalle", "durum": "onaylı" }, "operation": "attributes" }),
    ));
    ok(&run(
        &mut d,
        "cad.entities.delete",
        CallOp::Execute,
        json!({ "uids": [uids[1]] }),
    ));
    let drawn = ok(&run(
        &mut d,
        "cad.polygon.create",
        CallOp::Execute,
        json!({ "layerId": layer, "pts": [{ "x": 487500.0, "y": 4420000.0 }, { "x": 487510.0, "y": 4420000.0 },
                                         { "x": 487510.0, "y": 4420010.0 }] }),
    ))["uid"]
        .as_str()
        .expect("uid")
        .to_owned();
    let mut fields = d.layers().get(&layer).expect("layer").fields.clone();
    fields.push(serde_json::from_value(json!({ "name": "durum", "kind": "text" })).expect("field"));
    d.set_layer_fields(&layer, fields, &[]).expect("fields");
    let written = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    ))
    .clone();
    assert_eq!(
        (
            written["added"].clone(),
            written["modified"].clone(),
            written["removed"].clone(),
            written["columns"].clone()
        ),
        (json!(1), json!(1), json!(1), json!(["durum"])),
        "{written}"
    );
    seen.insert("written".into(), written);
    seen.insert("drawn".into(), json!(drawn));
    let after = state(&mut d);
    assert_eq!(
        (
            after["changed"].clone(),
            after["edited"].clone(),
            after["modified"].clone()
        ),
        (json!(false), json!(false), json!(0)),
        "{after}"
    );
    // A fresh drawing binds the table again: the triangle comes back with its id (kentos_uids).
    let mut fresh = doc();
    ok(&run(
        &mut fresh,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "kadastro.parsel" } }),
    ));
    let fresh_layer = fresh.settings().sources[0].layer.clone();
    assert!(
        fresh
            .by_layer_with_uids(&fresh_layer)
            .any(|(u, _)| u.to_string() == drawn)
    );
    // Another writer deletes a parcel the old binding then changes: refused, with that object's id (docs/adr/0582 §2).
    ok(&run(
        &mut fresh,
        "cad.entities.delete",
        CallOp::Execute,
        json!({ "uids": [uids[0]] }),
    ));
    ok(&run(
        &mut fresh,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": fresh_layer, "direction": "write" }),
    ));
    let changed = state(&mut d);
    assert_eq!(changed["changed"], true, "{changed}");
    ok(&run(
        &mut d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uids[0]], "attrs": { "ada": "çakışma" }, "operation": "attributes" }),
    ));
    let refused = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    );
    assert_eq!(refused["error"]["code"], "source_changed", "{refused}");
    assert_eq!(refused["error"]["uids"], json!([uids[0]]), "{refused}");
    let read = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "read", "discard": true }),
    ))
    .clone();
    assert_eq!(read["removed"], json!(1), "{read}");
    // Two writers on different rows: both go through; the second is told of the first's row and reads it.
    ok(&run(
        &mut fresh,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [drawn], "attrs": { "ada": "taze" }, "operation": "attributes" }),
    ));
    ok(&run(
        &mut fresh,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": fresh_layer, "direction": "write" }),
    ));
    ok(&run(
        &mut d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uids[2]], "attrs": { "ada": "eski" }, "operation": "attributes" }),
    ));
    let both = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    );
    let written = ok(&both).clone();
    assert_eq!(written["modified"], json!(1), "{both}");
    assert_eq!(both["warnings"][0]["code"], "source_others", "{both}");
    assert_eq!(state(&mut d)["changed"], true);
    let read = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "read" }),
    ))
    .clone();
    assert_eq!(read["modified"], json!(1), "{read}");
    // The same row by both: the second is refused with it.
    ok(&run(
        &mut fresh,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": fresh_layer, "direction": "read", "discard": true }),
    ));
    ok(&run(
        &mut fresh,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uids[2]], "attrs": { "ada": "taze" }, "operation": "attributes" }),
    ));
    ok(&run(
        &mut fresh,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": fresh_layer, "direction": "write" }),
    ));
    ok(&run(
        &mut d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uids[2]], "attrs": { "ada": "benim" }, "operation": "attributes" }),
    ));
    let refused = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    );
    assert_eq!(refused["error"]["code"], "source_changed", "{refused}");
    assert_eq!(refused["error"]["uids"], json!([uids[2]]), "{refused}");
    ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "read", "discard": true }),
    ));
    // A table in another system: the WGS 84 point bound with reproject.
    let refused = run(
        &mut d,
        "cad.sources.edit",
        CallOp::Plan,
        json!({ "edit": { "kind": "link", "path": url, "table": "kadastro.yer" } }),
    );
    assert_eq!(refused["error"]["code"], "crs_mismatch", "{refused}");
    ok(&run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "kadastro.yer", "reproject": true } }),
    ));
    let yer = state_of_layer(&mut d, "import-yer");
    assert_eq!(
        (yer["edited"].clone(), yer["modified"].clone()),
        (json!(false), json!(0)),
        "{yer}"
    );
    record(Value::Object(seen));
}

fn state_of_layer(doc: &mut Document, layer: &str) -> Value {
    let links = ok(&run(
        doc,
        "cad.sources.describe",
        CallOp::Execute,
        json!({}),
    ))["links"]
        .clone();
    links
        .as_array()
        .expect("links")
        .iter()
        .find(|l| l["link"]["layer"] == layer)
        .cloned()
        .unwrap_or(Value::Null)
}

/// The same questions of `fixtures/sources/v1/sorgu.gpkg` and of its tables loaded into the schema `sorgu` by
/// ogr2ogr (fids kept; `nokta`'s one text in a number column, which PostgreSQL cannot hold, made NULL): the same rows,
/// keys, values, pages, counts and statistics (docs/adr/0581 §2). The questions leave that one value out of their
/// answers.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn the_queries_answer_alike_from_postgis() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        eprintln!("KENTOS_PG_URL yok: atlandı");
        return;
    };
    kentos_postgis::register();
    let file = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/sources/v1/sorgu.gpkg")
        .display()
        .to_string();
    let questions = [
        json!({ "table": "nokta", "fields": ["ad", "tur", "no"], "limit": 100 }),
        json!({ "table": "nokta", "fields": ["ad", "no"], "limit": 100, "cursor": "k:100" }),
        json!({ "table": "nokta", "filter": "tur = 'rögar'", "count": true, "fields": ["ad"] }),
        json!({ "table": "nokta", "filter": "no = 50", "fields": ["ad", "no"] }),
        json!({ "table": "nokta", "filter": "kot arasında 110 ve 112", "fields": ["kot"], "count": true }),
        json!({ "table": "nokta", "filter": "kot < '101'", "fields": ["kot"] }),
        json!({ "table": "nokta", "filter": "tur boş", "fields": ["ad"], "count": true, "limit": 5 }),
        json!({ "table": "nokta", "filter": "tur içinde ('direk', 'ağaç') and no > 40", "fields": ["tur", "no"],
                "count": true, "limit": 7 }),
        json!({ "table": "nokta", "filter": "tur = 'direk' veya no <= 3", "fields": ["ad"], "statistics": ["no"] }),
        json!({ "table": "nokta", "bbox": [487090.0, 4420030.0, 487150.0, 4420070.0], "fields": ["ad"],
                "geometry": true }),
        json!({ "table": "nokta", "near": { "at": [487100.0, 4420100.0], "tolerance": 25.0 }, "fields": ["ad"] }),
        json!({ "table": "bina", "bbox": [487055.0, 4420595.0, 487125.0, 4420640.0] }),
        json!({ "table": "bina", "filter": "($alan > 150)", "count": true, "fields": ["ad"] }),
        json!({ "table": "kayit", "statistics": ["tutar"], "limit": 0 }),
        json!({ "table": "kayit", "filter": "tutar > 100", "statistics": ["tutar"], "limit": 3, "fields": ["ad"] }),
    ];
    let mut d = doc();
    for (k, q) in questions.iter().enumerate() {
        let table = q["table"].as_str().expect("a table");
        let mut on_file = q.clone();
        on_file["path"] = json!(file);
        let mut on_db = q.clone();
        on_db["path"] = json!(url);
        on_db["table"] = json!(format!("sorgu.{table}"));
        let a = run(&mut d, "cad.sources.query", CallOp::Execute, on_file);
        let b = run(&mut d, "cad.sources.query", CallOp::Execute, on_db);
        let (a, b) = (ok(&a), ok(&b));
        let rows = |v: &Value| -> Vec<Value> {
            v["rows"]
                .as_array()
                .expect("rows")
                .iter()
                .map(|r| json!([r["key"], r["attrs"], r["wkt"]]))
                .collect()
        };
        assert_eq!(rows(a), rows(b), "{k}: {q}");
        for part in ["total", "next", "statistics"] {
            assert_eq!(a[part], b[part], "{k}: {q}: {part}");
        }
        assert_eq!(b["source"]["kind"], "postgis");
        eprintln!("{k}: {} satır; PostGIS planı {}", rows(b).len(), b["plan"]);
    }
}

/// The same ordered questions of `fixtures/sources/v1/sira.gpkg` and of its table loaded into the schema `sira` by
/// ogr2ogr (docs/adr/0591): every page of each the same rows and keys in the same order, the same `next` (the raw
/// value: a number, a date's text, 0 or 1), the same totals. The file's orders are the shared cases'
/// (`source_order_cases.py`); PostgreSQL orders the real, the integer, the date and the boolean itself.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn orders_answer_alike_from_postgis() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        eprintln!("KENTOS_PG_URL yok: atlandı");
        return;
    };
    kentos_postgis::register();
    let file = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/sources/v1/sira.gpkg")
        .display()
        .to_string();
    let questions = [
        json!({ "order": { "field": "puan" } }),
        json!({ "order": { "field": "puan", "descending": true }, "fields": ["ad", "puan"] }),
        json!({ "order": { "field": "sayi" }, "filter": "puan > 100", "count": true }),
        json!({ "order": { "field": "tarih", "descending": true }, "fields": ["tarih"] }),
        json!({ "order": { "field": "acik" }, "fields": ["acik", "sayi"] }),
        json!({ "order": { "field": "ad" }, "fields": ["ad"] }),
        json!({ "order": { "field": "ad", "descending": true }, "filter": "sayi < 0", "count": true }),
        json!({ "order": { "field": "puan" }, "filter": "ad gibi '% 7'", "fields": ["ad", "puan"] }),
    ];
    let mut d = doc();
    for (k, q) in questions.iter().enumerate() {
        let mut on_file = q.clone();
        on_file["path"] = json!(file);
        on_file["table"] = json!("olay");
        on_file["limit"] = json!(173);
        let mut on_db = on_file.clone();
        on_db["path"] = json!(url);
        on_db["table"] = json!("sira.olay");
        let mut read = 0;
        loop {
            let a = run(
                &mut d,
                "cad.sources.query",
                CallOp::Execute,
                on_file.clone(),
            );
            let b = run(&mut d, "cad.sources.query", CallOp::Execute, on_db.clone());
            let (a, b) = (ok(&a), ok(&b));
            let rows = |v: &Value| -> Vec<Value> {
                v["rows"]
                    .as_array()
                    .expect("rows")
                    .iter()
                    .map(|r| json!([r["key"], r["attrs"]]))
                    .collect()
            };
            assert_eq!(rows(a), rows(b), "{k}: {q} ({read} okundu)");
            for part in ["total", "next"] {
                assert_eq!(a[part], b[part], "{k}: {q}: {part}");
            }
            assert_eq!(a["plan"]["order"], b["plan"]["order"], "{k}: {q}");
            read += rows(a).len();
            match a["next"].as_str() {
                Some(next) => {
                    on_file["cursor"] = json!(next);
                    on_db["cursor"] = json!(next);
                    on_file.as_object_mut().expect("an object").remove("count");
                    on_db.as_object_mut().expect("an object").remove("count");
                }
                None => break,
            }
        }
        eprintln!("{k}: {read} satır sırayla aynı");
    }
}

/// A question's time from PostGIS (docs/adr/0595): the same records as from the GeoPackage, the dates as texts as written
/// or as date and timestamptz columns (but the one text a date column cannot hold), the condition sent as a regular
/// expression on the column's text.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn times_answer_alike_from_postgis() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        eprintln!("KENTOS_PG_URL yok: atlandı");
        return;
    };
    kentos_postgis::register();
    let file = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/sources/v1/zaman.gpkg")
        .display()
        .to_string();
    let versions =
        json!({ "start": "bas", "end": "bit", "recordedStart": "kayit", "recordedEnd": "silindi" });
    let events = json!({ "start": "zaman" });
    let questions = [
        ("surum", json!({ "at": "2021-06-01" }), versions.clone()),
        ("surum", json!({ "at": "2022-06-01" }), versions.clone()),
        (
            "surum",
            json!({ "from": "2022-01-01", "to": "2023-01-01" }),
            versions.clone(),
        ),
        ("surum", json!({ "at": "2024-03-01" }), versions.clone()),
        (
            "surum",
            json!({ "at": "2022-06-01", "knownAt": "2022-06-02" }),
            versions.clone(),
        ),
        (
            "surum",
            json!({ "at": "2022-01-01", "knownAt": "2025-03-01" }),
            versions.clone(),
        ),
        (
            "surum",
            json!({ "knownAt": "2022-06-03T10:00:00Z" }),
            versions.clone(),
        ),
        (
            "olay",
            json!({ "at": "2024-06-01T10:00:00Z" }),
            events.clone(),
        ),
        (
            "olay",
            json!({ "from": "2024-06-01", "to": "2024-06-02" }),
            events.clone(),
        ),
    ];
    let names = |v: &Value| -> Vec<String> {
        ok(v)["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .map(|r| r["attrs"]["ad"].as_str().unwrap_or("").to_owned())
            .collect()
    };
    let mut d = doc();
    for (table, at, fields) in &questions {
        let mut time = at.clone();
        time["fields"] = fields.clone();
        let asked = |path: &str, table: &str, filter: Option<&str>| {
            let mut q =
                json!({ "path": path, "table": table, "time": time.clone(), "limit": 1000 });
            if let Some(f) = filter {
                q["filter"] = json!(f);
            }
            q
        };
        let a = run(
            &mut d,
            "cad.sources.query",
            CallOp::Execute,
            asked(&file, table, None),
        );
        let b = run(
            &mut d,
            "cad.sources.query",
            CallOp::Execute,
            asked(&url, &format!("zaman.{table}"), None),
        );
        assert_eq!(names(&a), names(&b), "{table} {at}");
        let pushed = ok(&b)["plan"]["pushed"].as_str().unwrap_or("").to_owned();
        assert!(
            pushed.contains("!~") && pushed.contains("left(CAST("),
            "{pushed}"
        );
        assert_eq!(ok(&b)["plan"]["local"], json!(["time"]));
        // The typed columns: the same records, but P4 whose start no date column holds.
        if *table == "surum" {
            let a = run(
                &mut d,
                "cad.sources.query",
                CallOp::Execute,
                asked(&file, table, Some("ad != 'P4'")),
            );
            let c = run(
                &mut d,
                "cad.sources.query",
                CallOp::Execute,
                asked(&url, "zaman.surum_tipli", Some("ad != 'P4'")),
            );
            assert_eq!(names(&a), names(&c), "{table} {at}: tipli");
        }
        eprintln!("{table} {at}: {:?}", names(&a));
    }
}

/// Views, queries and areas (docs/adr/0582): a view and a query bound read-only, keyed by `fid`; a view without a key
/// refused; a query that would be two statements refused; a table bound by an area holds only the area's rows, and its
/// area moves.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn views_queries_and_areas() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    kentos_postgis::register();
    let mut d = doc();
    let tables = ok(&run(
        &mut d,
        "cad.sources.describe",
        CallOp::Execute,
        json!({ "path": url }),
    ))
    .clone();
    let view = tables["tables"]
        .as_array()
        .expect("tables")
        .iter()
        .find(|t| t["name"] == "sorgu.nokta_v")
        .cloned()
        .expect("the view is listed");
    assert_eq!(view["capabilities"]["update"], false, "{view}");
    assert!(
        !tables["tables"]
            .as_array()
            .expect("tables")
            .iter()
            .any(|t| t["name"] == "sorgu.anahtarsiz"),
        "a view without a key is not listed"
    );
    // The view: bound read-only.
    let linked = ok(&run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "sorgu.nokta_v" } }),
    ))
    .clone();
    assert_eq!(linked["objects"], json!(50), "{linked}");
    assert_eq!(linked["link"]["writable"], false, "{linked}");
    let layer = linked["link"]["layer"].as_str().expect("layer").to_owned();
    let first = d
        .by_layer_with_uids(&layer)
        .next()
        .map(|(u, _)| u.to_string())
        .expect("a point");
    ok(&run(
        &mut d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [first], "attrs": { "ad": "yeni" }, "operation": "attributes" }),
    ));
    let refused = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    );
    assert_eq!(refused["error"]["code"], "source_readonly", "{refused}");
    // A view without a key, and a query of two statements, refused.
    let refused = run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "sorgu.anahtarsiz" } }),
    );
    assert_eq!(refused["error"]["code"], "no_row_key", "{refused}");
    let refused = run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "SELECT fid, geom FROM sorgu.nokta; DROP TABLE sorgu.nokta" } }),
    );
    assert_eq!(refused["error"]["code"], "import_unreadable", "{refused}");
    let refused = run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "SELECT 1 AS fid UNION ALL SELECT 1" } }),
    );
    assert_eq!(refused["error"]["code"], "row_key_not_unique", "{refused}");
    // A query: its rows, the same ids twice.
    let query = "SELECT fid, ad, tur, geom FROM sorgu.nokta WHERE tur = 'direk'";
    let linked = ok(&run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": query } }),
    ))
    .clone();
    assert_eq!(linked["objects"], json!(50), "{linked}");
    let asked = ok(&run(
        &mut d,
        "cad.sources.query",
        CallOp::Execute,
        json!({ "path": url, "table": query, "filter": "ad içinde ('N1', 'N6', 'N7', 'N11')", "count": true,
                "fields": ["ad"] }),
    ))
    .clone();
    // N7 is not a pole: three of the four.
    assert_eq!(asked["total"], json!(3), "{asked}");
    // A table by an area: the area's rows only, then the area moved.
    let mut part = doc();
    let linked = ok(&run(
        &mut part,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "sorgu.nokta",
                          "extent": [486995.0, 4419995.0, 487105.0, 4420025.0] } }),
    ))
    .clone();
    assert_eq!(linked["objects"], json!(12), "{linked}");
    let id = linked["link"]["id"].as_str().expect("id").to_owned();
    let moved = ok(&run(
        &mut part,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "extent", "id": id, "extent": [486995.0, 4419995.0, 487105.0, 4420065.0] } }),
    ))
    .clone();
    assert_eq!(moved["link"]["extent"][3], json!(4420065.0), "{moved}");
    let layer = part.settings().sources[0].layer.clone();
    assert_eq!(part.by_layer_with_uids(&layer).count(), 24);
}

/// The measurement of docs/adr/0582 §5 on `zaman.parsel`, a million parcels `postgis_cases.py --timing` makes with
/// `generate_series` (a 1000 × 1000 grid of 20 m squares, a GiST index): the first map by the view's area, the area's
/// state, a row written with its check, a question's first page and the whole table's statistics. Run in release:
/// `KENTOS_PG_TIMING=1`.
/// Binds `table` and returns its layer and its first object's lasting id.
fn bind(d: &mut Document, url: &str, table: &str) -> (String, String) {
    let linked = ok(&run(
        d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": table } }),
    ))
    .clone();
    let layer = linked["link"]["layer"].as_str().expect("layer").to_owned();
    let uid = d
        .by_layer_with_uids(&layer)
        .map(|(u, _)| u.to_string())
        .next()
        .expect("a row");
    (layer, uid)
}

fn rename(d: &mut Document, uid: &str, ad: &str) {
    ok(&run(
        d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uid], "attrs": { "ad": ad }, "operation": "attributes" }),
    ));
}

/// The value of `ad` in `table`'s first row as a fresh drawing reads it.
fn ad_in(url: &str, table: &str) -> String {
    let mut d = doc();
    let (layer, _) = bind(&mut d, url, table);
    d.by_layer_with_uids(&layer)
        .next()
        .and_then(|(_, e)| e.base().attrs.get("ad").cloned())
        .unwrap_or_default()
}

#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn a_connection_is_tried_and_its_tables_listed_from_the_catalogue() {
    use kentos_postgis::probe::{self, Problem};
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    let c = window_connection(&url);
    // Bağlantıyı dene: the server and its PostGIS.
    let facts = probe::probe(&c, None).expect("reached");
    assert!(facts.version.starts_with("PostgreSQL "), "{facts:?}");
    assert!(facts.postgis.is_some(), "{facts:?}");
    assert_eq!(facts.database, c.database);
    assert!(facts.line().contains("PostGIS"), "{}", facts.line());
    // The catalogue: the parcels with their geometry, system and key, without counting their rows.
    let catalog = probe::browse(&c, None).expect("listed");
    let parsel = catalog
        .relations
        .iter()
        .find(|r| r.schema == "kadastro" && r.name == "parsel")
        .expect("kadastro.parsel listed");
    assert!(
        parsel
            .geometry
            .as_deref()
            .is_some_and(|g| g.contains("POLYGON")),
        "{parsel:?}"
    );
    assert!(parsel.srid.is_some());
    assert_eq!(parsel.key.as_deref(), Some("fid"));
    assert!(parsel.why_not().is_none());
    assert!(parsel.readable && parsel.writable);
    assert_eq!(catalog.facts.tables, catalog.relations.len());
    // What the catalogue says can be bound, the provider binds; what it says cannot, the provider refuses.
    let bindable = catalog
        .relations
        .iter()
        .filter(|r| r.why_not().is_none())
        .take(6);
    let not = catalog
        .relations
        .iter()
        .filter(|r| r.why_not().is_some())
        .take(3);
    for r in bindable.chain(not) {
        let mut doc = doc();
        let answer = run(
            &mut doc,
            "cad.sources.edit",
            CallOp::Execute,
            json!({ "edit": { "kind": "link", "path": c.address(), "table": r.table(), "reproject": true } }),
        );
        assert_eq!(
            answer["status"] == "completed",
            r.why_not().is_none(),
            "{}: {answer}",
            r.table()
        );
    }
    // Failures said for people, with what to do.
    let wrong = probe::probe(&c, Some("yanlış-parola")).unwrap_err();
    assert_eq!(wrong.problem, Problem::Password, "{wrong:?}");
    let none = kentos_postgis::connections::DbConnection {
        database: "boyle_bir_veritabani_yok".into(),
        ..c.clone()
    };
    assert_eq!(
        probe::probe(&none, None).unwrap_err().problem,
        Problem::Database
    );
    let closed = kentos_postgis::connections::DbConnection {
        port: 1,
        ..c.clone()
    };
    assert_eq!(
        probe::probe(&closed, None).unwrap_err().problem,
        Problem::Refused
    );
    let nowhere = kentos_postgis::connections::DbConnection {
        host: "boyle-bir-sunucu-yok.invalid".into(),
        ..c.clone()
    };
    assert_eq!(
        probe::probe(&nowhere, None).unwrap_err().problem,
        Problem::Host
    );
    // The throwaway server offers no TLS: Zorunlu says so.
    let tls = kentos_postgis::connections::DbConnection {
        ssl: kentos_postgis::connections::SslMode::Require,
        ..c.clone()
    };
    if let Err(d) = probe::probe(&tls, None) {
        assert_eq!(d.problem, Problem::Tls, "{d:?}");
    }
}

#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn a_password_typed_for_the_session_reaches_the_bound_layer() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    let Ok(password) = std::env::var("PGPASSWORD") else {
        return;
    };
    let mut c = window_connection(&url);
    // Another user of the database, its password nowhere but the session (PGPASSWORD is the owner's).
    c.user = "kentos_oturum".into();
    let owner = window_connection(&url);
    let admin = kentos_postgis::probe::browse(&owner, Some(&password));
    assert!(admin.is_ok(), "{admin:?}");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    runtime.block_on(async {
        use sqlx::{Connection, Executor};
        use std::str::FromStr;
        let options = sqlx::postgres::PgConnectOptions::from_str(&url)
            .expect("url")
            .password(&password);
        let mut conn = sqlx::postgres::PgConnection::connect_with(&options)
            .await
            .expect("owner");
        for sql in [
            "DROP OWNED BY kentos_oturum",
            "DROP ROLE IF EXISTS kentos_oturum",
        ] {
            let _ = conn.execute(sql).await;
        }
        for sql in [
            "CREATE ROLE kentos_oturum LOGIN PASSWORD 'oturum-sifresi'",
            "GRANT USAGE ON SCHEMA kadastro TO kentos_oturum",
            "GRANT SELECT ON kadastro.parsel TO kentos_oturum",
        ] {
            conn.execute(sql).await.expect(sql);
        }
    });
    assert_eq!(
        kentos_postgis::probe::probe(&c, None).unwrap_err().problem,
        kentos_postgis::probe::Problem::Password,
        "PGPASSWORD is the owner's"
    );
    kentos_postgis::connections::remember(&c, "oturum-sifresi".into());
    let facts = kentos_postgis::probe::probe(&c, None).expect("the session's password");
    assert_eq!(facts.user, "kentos_oturum");
    // The bound layer's command reaches the database with it too: the drawing keeps no password.
    let mut doc = doc();
    let bound = run(
        &mut doc,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": c.address(), "table": "kadastro.parsel", "reproject": true } }),
    );
    assert_eq!(bound["status"], "completed", "{bound}");
    assert!(
        !serde_json::to_string(&doc.to_snapshot_v2())
            .unwrap()
            .contains("oturum-sifresi")
    );
    kentos_postgis::connections::forget(&c);
}

/// The kinds of docs/adr/0629 §4 from their PostgreSQL types: `turler.olcum` (postgis_cases.py) has a `bigint` past
/// 2⁵³, a `timestamptz`, a `uuid`, a `jsonb`, a `bytea` and a `numeric(40, 10)`. Bound, each column is its field kind
/// and every value its canonical text; right after binding nothing differs; a changed time stamp, written back, is the
/// same moment in the database.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn wide_kinds_come_from_postgis() {
    use kentos_contracts::LayerFieldKind;
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    kentos_postgis::register();
    let mut d = doc();
    let linked = run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "turler.olcum" } }),
    );
    assert_eq!(ok(&linked)["objects"], 2, "{linked}");
    assert_eq!(linked["warnings"], json!([]), "{linked}");
    let layer = linked["output"]["link"]["layer"]
        .as_str()
        .expect("layer")
        .to_owned();
    let kind = |d: &Document, name: &str| {
        d.layers()
            .get(&layer)
            .and_then(|n| n.fields.iter().find(|f| f.name == name).map(|f| f.kind))
    };
    assert_eq!(kind(&d, "kimlik"), Some(LayerFieldKind::BigInt));
    assert_eq!(kind(&d, "an"), Some(LayerFieldKind::Instant));
    assert_eq!(kind(&d, "cihaz"), Some(LayerFieldKind::Uuid));
    assert_eq!(kind(&d, "ek"), Some(LayerFieldKind::Json));
    assert_eq!(kind(&d, "imza"), Some(LayerFieldKind::Binary));
    assert_eq!(kind(&d, "tutar"), Some(LayerFieldKind::Decimal));
    let first = d
        .by_layer_with_uids(&layer)
        .find(|(_, e)| e.base().attrs.get("kimlik").map(String::as_str) == Some("9007199254740993"))
        .map(|(u, e)| (u.to_string(), e.base().attrs.clone()))
        .expect("the first row");
    let (uid, attrs) = first;
    // PostgreSQL's text of a timestamptz is in the session's zone; the moment is the one written.
    let an = attrs.get("an").expect("a time stamp");
    assert_eq!(
        kentos_contracts::instant_utc(an).as_deref(),
        Some("2024-03-01T07:20:30.5Z"),
        "{attrs:?}"
    );
    assert_eq!(attrs["cihaz"], "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0001");
    assert_eq!(
        attrs["ek"],
        r#"{"kot":[1.25,12345678901234567890],"not":"ç"}"#
    );
    assert_eq!(attrs["imza"], "QUJD");
    assert_eq!(attrs["tutar"], "12345678901234567890.1234567890");
    let fresh = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Plan,
        json!({ "layer": layer, "direction": "write" }),
    );
    assert_eq!(ok(&fresh)["modified"], 0, "{fresh}");
    ok(&run(
        &mut d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uid], "attrs": { "an": "2024-03-01T12:00:00+03:00" }, "operation": "attributes" }),
    ));
    let written = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    );
    assert_eq!(ok(&written)["modified"], 1, "{written}");
    let mut again = doc();
    let back = run(
        &mut again,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "turler.olcum" } }),
    );
    let layer = back["output"]["link"]["layer"].as_str().expect("layer");
    let an = again
        .by_layer_with_uids(layer)
        .find(|(_, e)| e.base().attrs.get("kimlik").map(String::as_str) == Some("9007199254740993"))
        .and_then(|(_, e)| e.base().attrs.get("an").cloned())
        .expect("the time stamp");
    assert_eq!(
        kentos_contracts::instant_utc(&an).as_deref(),
        Some("2024-03-01T09:00:00Z")
    );
}

fn psql(url: &str, sql: &str) -> String {
    let out = std::process::Command::new("psql")
        .arg(url)
        .args(["-At", "-v", "ON_ERROR_STOP=1", "-c", sql])
        .output()
        .expect("psql");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// docs/adr/0634 §3: the drawing's derived dataset as new tables of a schema (each table's record its comment, its
/// rows' lasting ids in the schema's kentos_uids), checked against the drawing; a row a GIS edited in the database
/// taken back to its source; the links broken, the records notes. `postgis_cases.py` reads the schema with psycopg2.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn a_drawing_goes_to_postgis_as_a_derived_dataset() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        eprintln!("KENTOS_PG_URL yok: atlandı");
        return;
    };
    kentos_postgis::register();
    let drawing = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/gis-derivation/v1/drawing.json");
    let mut s = kentos_headless::Session::from_bytes(&std::fs::read(drawing).expect("the drawing"))
        .expect("a drawing");
    let mut call = |command: &str, input: Value| {
        s.call(json!({ "command": command, "input": input }))
            .expect("answers")
    };
    let export = json!({ "path": url, "format": "postgis", "schema": "turev" });
    let made = call("file.export.gis", export.clone());
    assert_eq!(made["status"], "completed", "{made}");
    let names: Vec<&str> = made["output"]["tables"]
        .as_array()
        .expect("tables")
        .iter()
        .map(|t| t["table"].as_str().expect("name"))
        .collect();
    assert!(names.contains(&"turev.Parsel"), "{names:?}");
    let again = call("file.export.gis", export);
    assert_eq!(again["error"]["code"], "table_exists", "{again}");
    let checked = call("cad.gis.derivation", json!({ "path": url }));
    assert_eq!(checked["output"]["current"], 17, "{checked}");
    assert_eq!(checked["output"]["file"], json!(url));
    // A GIS renames a road in the database; it is taken back to its source.
    let uid = psql(
        &url,
        "SELECT kentos_uid FROM turev.\"Yol\" WHERE ad = 'D-200'",
    );
    psql(
        &url,
        "UPDATE turev.\"Yol\" SET ad = 'E-200' WHERE ad = 'D-200'",
    );
    let edited = call("cad.gis.derivation", json!({ "path": url }));
    assert_eq!(edited["output"]["edited"], 1, "{edited}");
    let taken = call(
        "cad.gis.takeback",
        json!({ "path": url, "rows": [{ "table": "turev.Yol", "uid": uid }] }),
    );
    assert_eq!(taken["status"], "completed", "{taken}");
    assert_eq!(taken["output"]["changed"], 1, "{taken}");
    let road = s
        .document()
        .entities()
        .find(|e| e.base().attrs.get("ad").map(String::as_str) == Some("E-200"));
    assert!(road.is_some(), "the source renamed");
    // The links broken: every record a note, the ids gone; the dataset no longer derived.
    let mut call = |command: &str, input: Value| {
        s.call(json!({ "command": command, "input": input }))
            .expect("answers")
    };
    let detached = call(
        "cad.gis.detach",
        json!({ "path": url, "tables": ["turev.Parsel"], "reason": "GIS'te sürecek" }),
    );
    assert_eq!(detached["output"]["linked"], 5, "{detached}");
    assert_eq!(
        psql(
            &url,
            "SELECT count(*) FROM turev.kentos_uids WHERE table_name = 'turev.Parsel'"
        ),
        "0"
    );
    let note = psql(
        &url,
        "SELECT obj_description('turev.\"Parsel\"'::regclass, 'pg_class')",
    );
    let note: Value = serde_json::from_str(&note).expect("the note");
    assert_eq!(note["format"], "kentos.derivation-detached", "{note}");
    assert_eq!(note["reason"], "GIS'te sürecek");
    let rest = call("cad.gis.detach", json!({ "path": url }));
    assert_eq!(
        rest["output"]["tables"].as_array().map(Vec::len),
        Some(5),
        "{rest}"
    );
    let gone = call("cad.gis.derivation", json!({ "path": url }));
    assert_eq!(gone["error"]["code"], "not_a_derivation", "{gone}");
}

/// docs/adr/0635 §1: a column renamed in the database (`ALTER TABLE … RENAME COLUMN`) keeps its place and type; the
/// bound layer's field and its filter follow on the next read.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn a_column_renamed_in_postgis_is_followed() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        eprintln!("KENTOS_PG_URL yok: atlandı");
        return;
    };
    kentos_postgis::register();
    psql(
        &url,
        "CREATE SCHEMA adlar; CREATE TABLE adlar.parsel (fid bigint PRIMARY KEY, ada text, parsel_no bigint, \
         geom geometry(Polygon, 5256)); INSERT INTO adlar.parsel VALUES \
         (1, '101', 7, ST_GeomFromText('POLYGON((487000 4420000,487040 4420000,487040 4420030,487000 4420000))', 5256)), \
         (2, '102', 8, ST_GeomFromText('POLYGON((487050 4420000,487090 4420000,487090 4420030,487050 4420000))', 5256))",
    );
    let mut d = doc();
    let (layer, _) = bind(&mut d, &url, "adlar.parsel");
    ok(&run(
        &mut d,
        "cad.layers.filter",
        CallOp::Execute,
        json!({ "layer": layer, "filter": { "expression": "ada = '101'" } }),
    ));
    psql(&url, "ALTER TABLE adlar.parsel RENAME COLUMN ada TO ada_no");
    let read = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "read" }),
    );
    let out = ok(&read);
    assert_eq!(
        out["renamed"],
        json!([{ "from": "ada", "to": "ada_no" }]),
        "{read}"
    );
    let node = d.layers().get(&layer).expect("the layer");
    assert!(node.fields.iter().any(|f| f.name == "ada_no"));
    assert!(node.fields.iter().all(|f| f.name != "ada"));
    assert_eq!(
        node.filter
            .as_ref()
            .and_then(|f| f.expression.clone())
            .as_deref(),
        Some("ada_no = '101'")
    );
    assert!(
        d.by_layer(&layer)
            .all(|e| e.base().attrs.contains_key("ada_no") && !e.base().attrs.contains_key("ada"))
    );
}

#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn a_postgis_layer_reads_what_a_file_layer_reads() {
    // The same table bound from its GeoPackage and from PostGIS gives the same objects (docs/adr/0635 §11), so a look
    // classes them and draws its legend alike (crates/native/style/tests/all/bound_legend.rs shows that for a bound
    // layer and its copy). `kot` is left out: its one text value is NULL in the database (postgis_cases.py).
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        eprintln!("KENTOS_PG_URL yok: atlandı");
        return;
    };
    kentos_postgis::register();
    let file = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/sources/v1/sorgu.gpkg")
        .display()
        .to_string();
    let read = |path: &str, table: &str| {
        let mut d = doc();
        let (layer, _) = bind(&mut d, path, table);
        let mut rows: Vec<String> = d
            .by_layer(&layer)
            .map(|e| {
                let a = &e.base().attrs;
                let pick = |k: &str| a.get(k).cloned().unwrap_or_default();
                let mut g = serde_json::to_value(e).expect("json");
                let shape = g
                    .as_object_mut()
                    .map(|o| {
                        o.retain(|k, _| !matches!(k.as_str(), "id" | "uid" | "layerId" | "attrs"));
                        Value::Object(o.clone())
                    })
                    .unwrap_or_default();
                format!("{}|{}|{}|{shape}", pick("ad"), pick("tur"), pick("no"))
            })
            .collect();
        rows.sort();
        rows
    };
    let from_file = read(&file, "nokta");
    let from_db = read(&url, "sorgu.nokta");
    assert!(from_file.len() > 50, "{}", from_file.len());
    assert_eq!(from_file, from_db);
}

#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn a_postgis_part_has_its_band() {
    // docs/adr/0636 §1, §3: the rows round a part bound from PostGIS hold room for its labels as a file's do, read as
    // the table holds them now; the layer's filter leaves out what it would not show.
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        eprintln!("KENTOS_PG_URL yok: atlandı");
        return;
    };
    kentos_postgis::register();
    // Nine 10 m parcels in three rows, named K0 … K8 from the south-west.
    let mut rows = Vec::new();
    for i in 0..9 {
        let (x, y) = (487_000 + (i % 3) * 10, 4_420_000 + (i / 3) * 10);
        rows.push(format!(
            "({id}, 'K{i}', ST_GeomFromText('POLYGON(({x} {y},{x2} {y},{x2} {y2},{x} {y2},{x} {y}))', 5256))",
            id = i + 1,
            x2 = x + 10,
            y2 = y + 10
        ));
    }
    psql(
        &url,
        &format!(
            "CREATE SCHEMA bant; CREATE TABLE bant.parsel (fid bigint PRIMARY KEY, ad text, \
             geom geometry(Polygon, 5256)); INSERT INTO bant.parsel VALUES {};",
            rows.join(", ")
        ),
    );
    let mut d = doc();
    let linked = ok(&run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "bant.parsel",
                          "extent": [487_011.0, 4_420_011.0, 487_019.0, 4_420_019.0] } }),
    ))
    .clone();
    let layer = linked["link"]["layer"].as_str().expect("layer").to_owned();
    assert_eq!(
        d.by_layer(&layer).count(),
        1,
        "the part holds the middle parcel"
    );
    let report = |d: &mut Document| {
        ok(&run(
            d,
            "cad.labels.report",
            CallOp::Execute,
            json!({ "paperScale": 1000, "layers": [layer] }),
        ))["layers"][0]
            .clone()
    };
    let r = report(&mut d);
    assert_eq!(r["neighbours"], 8, "{r}");
    assert_eq!(r["band"].as_array().map(Vec::len), Some(4), "{r}");
    // The layer's filter shows no K1: that neighbour holds no room either.
    ok(&run(
        &mut d,
        "cad.layers.filter",
        CallOp::Execute,
        json!({ "layer": layer, "filter": { "expression": "ad <> 'K1'" } }),
    ));
    assert_eq!(report(&mut d)["neighbours"], 7);
}

/// The GIS acceptance project in a database (plan/gis.md CBS-44, docs/adr/0655 §5): the shared scenario
/// (fixtures/acceptance/v1/parcels.json) replayed up to its exports, the drawing written to PostGIS (`file.export.gis`,
/// schema `kabul`), and its parcels and buildings read back with `cad.sources.query`: every row by its key with the
/// values and the area the scenario's GeoPackage has.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn the_parcels_scenario_goes_to_postgis_and_comes_back() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        eprintln!("KENTOS_PG_URL yok: atlandı");
        return;
    };
    kentos_postgis::register();
    let scenario: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/acceptance/v1/parcels.json"
    ))
    .expect("the scenario");
    let choices = kentos_headless::new_drawing(&scenario["project"]).expect("the choices");
    let mut s = kentos_headless::Session::new(&choices).expect("a new project");
    let mut names: std::collections::HashMap<String, String> = Default::default();
    fn bind(v: &Value, names: &std::collections::HashMap<String, String>) -> Value {
        match v {
            Value::String(t) if t.starts_with('$') && !t.starts_with("$out:") => {
                json!(names[&t[1..]])
            }
            Value::Object(m) => {
                Value::Object(m.iter().map(|(k, v)| (k.clone(), bind(v, names))).collect())
            }
            Value::Array(a) => Value::Array(a.iter().map(|v| bind(v, names)).collect()),
            other => other.clone(),
        }
    }
    for step in scenario["steps"].as_array().expect("steps") {
        let Some(command) = step["command"].as_str() else {
            if step["undo"].is_string() {
                s.undo();
            }
            continue;
        };
        if command.starts_with("file.") {
            break;
        }
        let answer = s
            .call(json!({ "command": command, "input": bind(&step["input"], &names) }))
            .expect("answers");
        assert_eq!(answer["status"], "completed", "{}: {answer}", step["name"]);
        if let Some(key) = step["as"].as_str() {
            names.insert(
                key.into(),
                answer["output"]["uid"].as_str().expect("uid").into(),
            );
        }
        for (key, field) in step["bind"].as_object().into_iter().flatten() {
            let value = answer["output"][field.as_str().expect("a field")]
                .as_str()
                .expect("bound");
            names.insert(key.clone(), value.into());
        }
    }
    let made = s
        .call(json!({ "command": "file.export.gis",
                      "input": { "path": url, "format": "postgis", "schema": "kabul" } }))
        .expect("answers");
    assert_eq!(made["status"], "completed", "{made}");
    let mut d = doc();
    for (layer, spec) in scenario["files"]["gpkg"]["layers"]
        .as_object()
        .expect("layers")
    {
        let key = spec["key"].as_str().expect("a key");
        let want = spec["rows"].as_object().expect("rows");
        let answer = run(
            &mut d,
            "cad.sources.query",
            CallOp::Execute,
            json!({ "path": url, "table": format!("kabul.{layer}"), "limit": 100, "geometry": true }),
        );
        let rows = ok(&answer)["rows"].as_array().expect("rows").clone();
        assert_eq!(rows.len(), want.len(), "{layer}");
        for r in &rows {
            let k = r["attrs"][key].as_str().unwrap_or_default().to_owned();
            let w = &want[&k];
            for (field, value) in w["attrs"].as_object().expect("attrs") {
                let have = r["attrs"][field.as_str()].as_str().unwrap_or_default();
                let same = have == value.as_str().unwrap_or_default()
                    || have
                        .parse::<f64>()
                        .ok()
                        .zip(value.as_str().and_then(|v| v.parse::<f64>().ok()))
                        .is_some_and(|(a, b)| a == b);
                assert!(same, "{layer}/{k}.{field}: {have:?}, beklenen {value}");
            }
            let ring: Vec<(f64, f64)> = w["ring"]
                .as_array()
                .expect("ring")
                .iter()
                .map(|p| (p[0].as_f64().expect("x"), p[1].as_f64().expect("y")))
                .collect();
            let wkt = r["wkt"].as_str().expect("wkt");
            let numbers: Vec<f64> = wkt
                .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
                .filter_map(|t| t.parse().ok())
                .collect();
            for (x, y) in &ring {
                let found = numbers
                    .windows(2)
                    .any(|p| (p[0] - x).abs() < 1e-6 && (p[1] - y).abs() < 1e-6);
                assert!(found, "{layer}/{k}: {wkt} köşe {x} {y}");
            }
        }
        eprintln!("{layer}: {} satır PostGIS'ten geri okundu", rows.len());
    }
}
