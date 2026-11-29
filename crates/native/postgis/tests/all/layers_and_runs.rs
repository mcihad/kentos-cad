//! Layers of one database, neighbours, timing, references, processing results and split parcels.

use super::*;

#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn layers_of_one_database_go_in_together() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    kentos_postgis::register();
    let mut d = doc();
    let (duz, duz_uid) = bind(&mut d, &url, "boyut.duz");
    let (cizgi, cizgi_uid) = bind(&mut d, &url, "boyut.cizgi");
    // Both changed, written in one transaction (docs/adr/0584 §1).
    rename(&mut d, &duz_uid, "birlikte");
    rename(&mut d, &cizgi_uid, "birlikte");
    let written = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": duz, "direction": "write", "with": [cizgi] }),
    ))
    .clone();
    assert_eq!(written["modified"], json!(2), "{written}");
    assert_eq!(
        written["layers"].as_array().map(Vec::len),
        Some(2),
        "{written}"
    );
    assert_eq!(ad_in(&url, "boyut.duz"), "birlikte");
    assert_eq!(ad_in(&url, "boyut.cizgi"), "birlikte");
    // Someone else changes the line's row; the next write of both is refused whole.
    let mut other = doc();
    let (other_cizgi, other_uid) = bind(&mut other, &url, "boyut.cizgi");
    rename(&mut other, &other_uid, "baskasi");
    ok(&run(
        &mut other,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": other_cizgi, "direction": "write" }),
    ));
    rename(&mut d, &duz_uid, "ikinci");
    rename(&mut d, &cizgi_uid, "ikinci");
    let refused = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": duz, "direction": "write", "with": [cizgi] }),
    );
    assert_eq!(refused["status"], "conflict", "{refused}");
    assert_eq!(refused["error"]["code"], "source_changed", "{refused}");
    assert_eq!(refused["error"]["path"], "with", "{refused}");
    assert_eq!(refused["error"]["uids"], json!([cizgi_uid]), "{refused}");
    assert_eq!(
        ad_in(&url, "boyut.duz"),
        "birlikte",
        "the plane's table is not written either"
    );
    assert_eq!(ad_in(&url, "boyut.cizgi"), "baskasi");
    // A file and a database: no transaction spans two sources.
    let file = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/geopackage/v1/boyut.gpkg");
    let copy = std::env::temp_dir().join(format!("kentos-birlikte-{}.gpkg", std::process::id()));
    std::fs::copy(&file, &copy).expect("a copy");
    let (kotlu_file, _) = bind(&mut d, copy.to_str().expect("path"), "kotlu");
    let split = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": duz, "direction": "write", "with": [kotlu_file] }),
    );
    let _ = std::fs::remove_file(&copy);
    assert_eq!(split["error"]["code"], "transaction_split", "{split}");
    // A Z column takes no object without elevations (docs/adr/0584 §2).
    let (kotlu, kotlu_uid) = bind(&mut d, &url, "boyut.kotlu");
    let flat = json!({ "kind": "polygon", "pts": [
        { "x": 487000.0, "y": 4420000.0 }, { "x": 487010.0, "y": 4420000.0 },
        { "x": 487010.0, "y": 4420010.0 }, { "x": 487000.0, "y": 4420010.0 }],
        "zs": [null, null, null, null] });
    ok(&run(
        &mut d,
        "cad.entities.edit",
        CallOp::Execute,
        json!({ "operation": "elevation", "changes": [{ "kind": "update", "uid": kotlu_uid, "geometry": flat }] }),
    ));
    let z = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": kotlu, "direction": "write" }),
    );
    assert_eq!(z["error"]["code"], "geometry_mismatch", "{z}");
}

/// docs/adr/0648 §3: layers of one database are reconciled together, field by field, in one transaction: here the
/// plane moved and the table renamed, the line renamed in the table; nothing is a conflict and both tables take both.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn layers_of_one_database_are_reconciled_together() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    kentos_postgis::register();
    // Tables of its own: the other tests write boyut's at the same time.
    psql(
        &url,
        "CREATE SCHEMA uzlas; \
         CREATE TABLE uzlas.alan (fid bigint PRIMARY KEY, ad text, geom geometry(Polygon, 5256)); \
         CREATE TABLE uzlas.yol (fid bigint PRIMARY KEY, ad text, geom geometry(LineString, 5256)); \
         INSERT INTO uzlas.alan VALUES (1, 'ilk', ST_GeomFromText('POLYGON((487000 4420000,487010 4420000,487010 4420010,487000 4420010,487000 4420000))', 5256)); \
         INSERT INTO uzlas.yol VALUES (1, 'ilk', ST_GeomFromText('LINESTRING(487000 4420020,487010 4420020)', 5256));",
    );
    let mut d = doc();
    let (duz, duz_uid) = bind(&mut d, &url, "uzlas.alan");
    let (cizgi, _) = bind(&mut d, &url, "uzlas.yol");
    let (_, wkt_before) = row_in(&url, "uzlas.alan", "ilk");
    // Someone else renames both rows in the database.
    let mut other = doc();
    let (o_duz, o_duz_uid) = bind(&mut other, &url, "uzlas.alan");
    let (o_cizgi, o_cizgi_uid) = bind(&mut other, &url, "uzlas.yol");
    rename(&mut other, &o_duz_uid, "uzlas");
    rename(&mut other, &o_cizgi_uid, "uzlas");
    ok(&run(
        &mut other,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": o_duz, "direction": "write", "with": [o_cizgi] }),
    ));
    // Here the plane moves.
    ok(&run(
        &mut d,
        "cad.entities.transform",
        CallOp::Execute,
        json!({ "uids": [duz_uid], "transform": { "kind": "move", "dx": 0.5, "dy": 0.25 } }),
    ));
    let planned = ok(&run(
        &mut d,
        "cad.sources.reconcile",
        CallOp::Plan,
        json!({ "layer": duz, "with": [cizgi] }),
    ))
    .clone();
    assert_eq!(planned["unresolved"], json!(0), "{planned}");
    assert!(planned.get("conflicts").is_none(), "{planned}");
    let done = ok(&run(
        &mut d,
        "cad.sources.reconcile",
        CallOp::Execute,
        json!({ "layer": duz, "with": [cizgi] }),
    ))
    .clone();
    assert_eq!(done["merged"].as_array().map(Vec::len), Some(1), "{done}");
    assert_eq!(ad_in(&url, "uzlas.alan"), "uzlas");
    assert_eq!(ad_in(&url, "uzlas.yol"), "uzlas");
    let (_, wkt_after) = row_in(&url, "uzlas.alan", "uzlas");
    assert_ne!(wkt_after, wkt_before, "the plane's move is in the table");
    // Both layers are at their tables now: a second reconcile finds nothing.
    let again = ok(&run(
        &mut d,
        "cad.sources.reconcile",
        CallOp::Plan,
        json!({ "layer": duz, "with": [cizgi] }),
    ))
    .clone();
    assert!(again.get("conflicts").is_none(), "{again}");
    assert!(again.get("merged").is_none(), "{again}");
}

/// The row of `table` whose `ad` is `ad`: its lasting id and its WKT, as a question to the database reads them.
pub(super) fn row_in(url: &str, table: &str, ad: &str) -> (String, String) {
    let mut d = doc();
    let asked = ok(&run(
        &mut d,
        "cad.sources.query",
        CallOp::Execute,
        json!({ "path": url, "table": table, "filter": format!("ad = '{ad}'"), "fields": ["ad"], "geometry": true }),
    ))
    .clone();
    let row = &asked["rows"][0];
    (
        row["uid"].as_str().expect("uid").to_owned(),
        row["wkt"].as_str().expect("wkt").to_owned(),
    )
}

/// The part's layer of `table` (only A in its area) with A's corner at (dx, dy) from the origin moved by `by`.
pub(super) fn part_moved(
    url: &str,
    table: &str,
    corner: (f64, f64),
    by: (f64, f64),
) -> (Document, String) {
    let mut d = doc();
    let linked = ok(&run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": table,
                          "extent": [486990.0, 4419990.0, 487005.0, 4420030.0] } }),
    ))
    .clone();
    assert_eq!(linked["objects"], json!(1), "{linked}");
    let layer = linked["link"]["layer"].as_str().expect("layer").to_owned();
    let a = d
        .by_layer_with_uids(&layer)
        .map(|(u, _)| u.to_string())
        .next()
        .expect("A");
    let (x, y) = (487000.0 + corner.0, 4420000.0 + corner.1);
    ok(&run(
        &mut d,
        "cad.entities.stretch",
        CallOp::Execute,
        json!({ "window": { "min": { "x": x - 0.5, "y": y - 0.5 }, "max": { "x": x + 0.5, "y": y + 0.5 } },
                "dx": by.0, "dy": by.1, "uids": [a] }),
    ));
    (d, layer)
}

// docs/adr/0585: a part of a PostGIS table written with its neighbours outside the area (komsu-gecerlilik.gpkg in the
// schema komsu): B follows A's moved corner in the same transaction; a neighbour someone changes between the read and
// the lock refuses the write; a neighbour the account sees but may not change (row security) refuses it too.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn neighbours_outside_the_area_follow_in_the_database() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    kentos_postgis::register();
    // B follows A's corner (10, 4) moved one metre east.
    let (mut d, layer) = part_moved(&url, "komsu.parsel", (10.0, 4.0), (1.0, 0.0));
    let input = json!({ "layer": layer, "direction": "write", "topology": "strict" });
    let plan = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Plan,
        input.clone(),
    ))
    .clone();
    assert_eq!(plan["followed"], json!(1), "{plan}");
    let (_, b_before) = row_in(&url, "komsu.parsel", "B");
    assert!(
        b_before.contains("487010 4420004"),
        "a plan writes nothing: {b_before}"
    );
    let written = ok(&run(&mut d, "cad.sources.sync", CallOp::Execute, input)).clone();
    assert_eq!(
        (written["modified"].clone(), written["followed"].clone()),
        (json!(1), json!(1)),
        "{written}"
    );
    let (_, b) = row_in(&url, "komsu.parsel", "B");
    assert!(
        b.contains("487011 4420004") && !b.contains("487010 4420004"),
        "{b}"
    );
    // A corner B would cross itself over: strict writes nothing.
    let (mut d, layer) = part_moved(&url, "komsu.parsel", (11.0, 4.0), (14.0, -2.0));
    let refused = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write", "topology": "strict" }),
    );
    assert_eq!(
        refused["error"]["code"], "outside_neighbour_invalid",
        "{refused}"
    );
    assert_eq!(row_in(&url, "komsu.parsel", "B").1, b);
    // C changed by someone else after the write read it, before the lock: the write waits for the lock, finds C
    // changed and writes nothing; written again, it follows C as it is now.
    let (c_uid, _) = row_in(&url, "komsu.parsel", "C");
    let (mut d, layer) = part_moved(&url, "komsu.parsel", (10.0, 6.0), (0.0, 1.0));
    let other = std::thread::spawn({
        let url = url.clone();
        move || {
            std::process::Command::new("psql")
                .args([
                    url.as_str(),
                    "-q",
                    "-v",
                    "ON_ERROR_STOP=1",
                    "-c",
                    "BEGIN; UPDATE komsu.parsel SET ad = 'C2' WHERE ad = 'C'; SELECT pg_sleep(3); COMMIT;",
                ])
                .output()
                .expect("psql runs")
        }
    });
    std::thread::sleep(std::time::Duration::from_millis(1200));
    let input = json!({ "layer": layer, "direction": "write", "topology": "strict" });
    let raced = run(&mut d, "cad.sources.sync", CallOp::Execute, input.clone());
    let psql = other.join().expect("the other editor");
    assert!(
        psql.status.success(),
        "{}",
        String::from_utf8_lossy(&psql.stderr)
    );
    assert_eq!(raced["status"], "conflict", "{raced}");
    assert_eq!(raced["error"]["code"], "source_changed", "{raced}");
    assert_eq!(raced["error"]["path"], "topology", "{raced}");
    assert_eq!(raced["error"]["uids"], json!([c_uid]), "{raced}");
    let again = ok(&run(&mut d, "cad.sources.sync", CallOp::Execute, input)).clone();
    assert_eq!(again["followed"], json!(1), "{again}");
    let (_, c) = row_in(&url, "komsu.parsel", "C2");
    assert!(c.contains("487010 4420007"), "{c}");
    // Row security: the account may change every row but B. With the neighbours, nothing is written; without them,
    // A alone is.
    let narrow = url.replacen("postgres@", "kisitli@", 1);
    let (b_uid, b_kept) = row_in(&narrow, "komsu.kisitli", "B");
    let (mut d, layer) = part_moved(&narrow, "komsu.kisitli", (10.0, 4.0), (1.0, 0.0));
    let denied = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write", "topology": "strict" }),
    );
    assert_eq!(denied["error"]["code"], "rows_denied", "{denied}");
    assert_eq!(denied["error"]["path"], "topology", "{denied}");
    assert_eq!(denied["error"]["uids"], json!([b_uid]), "{denied}");
    assert_eq!(row_in(&narrow, "komsu.kisitli", "B").1, b_kept);
    assert!(
        row_in(&narrow, "komsu.kisitli", "A")
            .1
            .contains("487010 4420004")
    );
    let alone = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    ))
    .clone();
    assert_eq!(alone["modified"], json!(1), "{alone}");
    assert!(
        row_in(&narrow, "komsu.kisitli", "A")
            .1
            .contains("487011 4420004")
    );
}

#[test]
#[ignore = "a measurement on the throwaway PostGIS of scripts/fixtures/postgis_cases.py --timing"]
pub(super) fn postgis_timing() {
    let (Ok(url), Ok(_)) = (
        std::env::var("KENTOS_PG_URL"),
        std::env::var("KENTOS_PG_TIMING"),
    ) else {
        return;
    };
    kentos_postgis::register();
    let report = |what: &str, t: std::time::Instant| {
        println!("{what:<56} {:>10.1} ms", t.elapsed().as_secs_f64() * 1000.0);
    };
    let mut d = doc();
    // A view of 400 × 300 m in the middle of the city.
    let (mx, my) = (510_000.0, 4_410_000.0);
    let t = std::time::Instant::now();
    let linked = ok(&run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "zaman.parsel",
                          "extent": [mx, my, mx + 400.0, my + 300.0] } }),
    ))
    .clone();
    report(
        &format!("alanla bağlama, ilk harita ({} nesne)", linked["objects"]),
        t,
    );
    let layer = linked["link"]["layer"].as_str().expect("layer").to_owned();
    let t = std::time::Instant::now();
    let st = state(&mut d);
    report(&format!("alanın durumu (changed {})", st["changed"]), t);
    let first = d
        .by_layer_with_uids(&layer)
        .next()
        .map(|(u, _)| u.to_string())
        .expect("a parcel");
    ok(&run(
        &mut d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [first], "attrs": { "ad": "ölçüldü" }, "operation": "attributes" }),
    ));
    let t = std::time::Instant::now();
    let written = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    ))
    .clone();
    report(
        &format!(
            "bir satırın yazılması, satır denetimiyle ({})",
            written["modified"]
        ),
        t,
    );
    let t = std::time::Instant::now();
    let page = ok(&run(
        &mut d,
        "cad.sources.query",
        CallOp::Execute,
        json!({ "path": url, "table": "zaman.parsel", "bbox": [mx, my, mx + 400.0, my + 300.0],
                "filter": "parsel > 500", "fields": ["ad"], "limit": 100 }),
    ))
    .clone();
    report(
        &format!("sorgu: kutu ve süzgeç, ilk sayfa ({} okundu)", page["read"]),
        t,
    );
    let t = std::time::Instant::now();
    let all = ok(&run(
        &mut d,
        "cad.sources.query",
        CallOp::Execute,
        json!({ "path": url, "table": "zaman.parsel", "filter": "ada > 500", "statistics": ["parsel"],
                "count": true, "limit": 0 }),
    ))
    .clone();
    report(
        &format!(
            "sorgu: bütün tablo, süzgeçli istatistik ({} okundu)",
            all["read"]
        ),
        t,
    );
}

pub(super) const OWNER_1: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3001";
pub(super) const OWNER_2: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3002";
pub(super) const OWNER_3: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3003";
pub(super) const PARCEL_1: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2001";
pub(super) const PARCEL_2: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2002";
pub(super) const PARCEL_3: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2003";

/// The owners and parcels of `schema` bound, the parcels' `malikler` a many-to-many reference to the owners.
pub(super) fn owners_and_parcels(url: &str, schema: &str) -> (Document, String, String) {
    let mut d = doc();
    let (owners, _) = bind(&mut d, url, &format!("{schema}.malik"));
    let (parcels, _) = bind(&mut d, url, &format!("{schema}.parsel"));
    ok(&run(
        &mut d,
        "cad.layers.edit",
        CallOp::Execute,
        json!({ "operation": "fields", "layer": parcels, "fields": [
            { "name": "ada", "kind": "text" }, { "name": "parsel_no", "kind": "text" },
            { "name": "malikler", "kind": "text", "multiple": true } ] }),
    ));
    ok(&run(
        &mut d,
        "cad.relations.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "create", "relation": { "id": "parsel-malik", "name": "Parselin malikleri",
            "parent": owners, "child": parcels, "field": "malikler" } } }),
    ));
    (d, owners, parcels)
}

pub(super) fn relate(d: &mut Document, op: CallOp, action: &str) -> Value {
    run(
        d,
        "cad.sources.relate",
        op,
        json!({ "relation": "parsel-malik", "action": action }),
    )
}

pub(super) fn references(d: &mut Document, uid: &str, value: &str) {
    ok(&run(
        d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uid], "attrs": { "malikler": value }, "operation": "attributes" }),
    ));
}

pub(super) fn write_layer(d: &mut Document, layer: &str) -> Value {
    run(
        d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    )
}

pub(super) fn junction(url: &str) -> Vec<(i64, i64)> {
    kentos_native_application::provider::postgis()
        .expect("registered")
        .mapping_rows(url, "iliski.parsel_malik")
        .expect("rows")
}

/// docs/adr/0590: KentOS's junction table in the database, made from the parcels' references, rewritten in the tables'
/// transaction (a new parcel by the key the same transaction gives it), read back in the references' order, refused
/// over a reference to a deleted owner; someone else's junction table reported, never written over.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn many_to_many_references_keep_a_junction_table() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    kentos_postgis::register();
    let (mut d, owners, parcels) = owners_and_parcels(&url, "iliski");
    let state = |a: &Value| ok(a)["state"].as_str().unwrap_or_default().to_owned();
    assert_eq!(state(&relate(&mut d, CallOp::Execute, "check")), "text");
    // The plan says what the table would hold and writes nothing.
    let planned = relate(&mut d, CallOp::Plan, "map");
    assert_eq!(ok(&planned)["rows"], json!(4), "{planned}");
    assert_eq!(
        ok(&planned)["mapping"],
        json!("iliski.parsel_malik"),
        "{planned}"
    );
    assert_eq!(state(&relate(&mut d, CallOp::Execute, "check")), "text");
    let mapped = relate(&mut d, CallOp::Execute, "map");
    assert_eq!(state(&mapped), "mapped", "{mapped}");
    assert_eq!(junction(&url), vec![(1, 1), (1, 2), (2, 2), (2, 3)]);
    let again = relate(&mut d, CallOp::Execute, "map");
    assert_eq!(again["error"]["code"], "relation_mapped", "{again}");
    // A reference added and one taken off: the rows follow in the parcels' write.
    references(&mut d, PARCEL_3, OWNER_3);
    let written = ok(&write_layer(&mut d, &parcels)).clone();
    assert_eq!(
        written["relations"],
        json!([{ "relation": "parsel-malik", "added": 1, "removed": 0 }]),
        "{written}"
    );
    references(&mut d, PARCEL_1, OWNER_2);
    let written = ok(&write_layer(&mut d, &parcels)).clone();
    assert_eq!(written["relations"][0]["removed"], json!(1), "{written}");
    // The parent order of a child is kept.
    references(&mut d, PARCEL_2, &format!("{OWNER_3}; {OWNER_2}"));
    ok(&write_layer(&mut d, &parcels));
    assert_eq!(junction(&url), vec![(1, 2), (2, 3), (2, 2), (3, 3)]);
    // A new parcel's row goes in by the key its insert gets.
    let made = ok(&run(
        &mut d,
        "cad.polygon.create",
        CallOp::Execute,
        json!({ "layerId": parcels, "pts": [
            { "x": 487100.0, "y": 4420100.0 }, { "x": 487110.0, "y": 4420100.0 },
            { "x": 487110.0, "y": 4420110.0 }, { "x": 487100.0, "y": 4420110.0 } ] }),
    ))
    .clone();
    let new_uid = made["uid"].as_str().expect("uid").to_owned();
    references(&mut d, &new_uid, OWNER_1);
    let written = ok(&write_layer(&mut d, &parcels)).clone();
    assert_eq!(written["added"], json!(1), "{written}");
    let rows = junction(&url);
    assert_eq!(rows.len(), 5, "{rows:?}");
    let new_fid = rows.last().map(|r| r.0).expect("a row");
    assert!(
        new_fid > 3 && rows.last() == Some(&(new_fid, 1)),
        "{rows:?}"
    );
    // Read back by a fresh drawing: the references from the junction, in their order.
    let (mut fresh, _, fresh_parcels) = owners_and_parcels(&url, "iliski");
    ok(&run(
        &mut fresh,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": fresh_parcels, "direction": "read" }),
    ));
    let value = |d: &Document, uid: &str| {
        let slot = d.slot_of(uid.parse().expect("uuid")).expect("held");
        d.get(slot)
            .and_then(|e| e.base().attrs.get("malikler").cloned())
            .unwrap_or_default()
    };
    assert_eq!(value(&fresh, PARCEL_1), OWNER_2);
    assert_eq!(value(&fresh, PARCEL_2), format!("{OWNER_3}; {OWNER_2}"));
    assert_eq!(value(&fresh, PARCEL_3), OWNER_3);
    assert_eq!(value(&fresh, &new_uid), OWNER_1);
    // A parcel naming an owner the database does not hold yet: refused alone, written with the owners in one
    // transaction, the row by the owner's new key.
    let owner = ok(&run(
        &mut d,
        "cad.records.create",
        CallOp::Execute,
        json!({ "layerId": owners, "rows": [{ "attrs": { "ad": "Yeni Malik" } }] }),
    ))
    .clone();
    let owner_uid = owner["uids"][0].as_str().expect("uid").to_owned();
    references(&mut d, PARCEL_3, &owner_uid);
    let refused = write_layer(&mut d, &parcels);
    assert_eq!(refused["error"]["code"], "relation_dangling", "{refused}");
    assert_eq!(junction(&url).len(), 5);
    let together = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": parcels, "direction": "write", "with": [owners] }),
    ))
    .clone();
    assert_eq!(together["added"], json!(1), "{together}");
    let rows = junction(&url);
    let third: Vec<&(i64, i64)> = rows.iter().filter(|r| r.0 == 3).collect();
    assert!(third.len() == 1 && third[0].1 > 3, "{rows:?}");
    // Someone else's junction table: reported, not written over, the reference written as text with a warning.
    let (mut other, _, other_parcels) = owners_and_parcels(&url, "iliski2");
    let foreign = relate(&mut other, CallOp::Execute, "check");
    assert_eq!(state(&foreign), "foreign", "{foreign}");
    assert!(
        ok(&foreign)["why"]
            .as_str()
            .unwrap_or_default()
            .contains("iliski2.sahiplik"),
        "{foreign}"
    );
    let unsupported = relate(&mut other, CallOp::Execute, "map");
    assert_eq!(
        unsupported["error"]["code"], "relation_unsupported",
        "{unsupported}"
    );
    references(&mut other, PARCEL_3, OWNER_1);
    let text = write_layer(&mut other, &other_parcels);
    assert!(
        text["warnings"]
            .as_array()
            .is_some_and(|w| w.iter().any(|w| w["code"] == "relation_unmapped")),
        "{text}"
    );
    // Taken away and made again: the junction holds the parcels' references as they now are.
    let unmapped = relate(&mut d, CallOp::Execute, "unmap");
    assert_eq!(state(&unmapped), "text", "{unmapped}");
    assert_eq!(state(&relate(&mut d, CallOp::Execute, "check")), "text");
    let remapped = relate(&mut d, CallOp::Execute, "map");
    assert_eq!(ok(&remapped)["rows"], json!(5), "{remapped}");
}

/// İşlemler's result written to the database (docs/adr/0592 §2): Nesneden nokta on sorgu.gpkg's whole `bina` table to
/// a new table of a new schema, in one transaction; again refused (the table is there) and with `replaceTables` made
/// again; a plan writes nothing; then the new table read back as a source input (§1). The script checks the table,
/// its points, its lasting ids and its comment with psycopg2.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn processing_results_go_to_postgis() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        eprintln!("KENTOS_PG_URL yok: atlandı");
        return;
    };
    kentos_postgis::register();
    kentos_processing::command::register();
    let file = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/sources/v1/sorgu.gpkg")
        .display()
        .to_string();
    let points = |sink: Value| {
        json!({ "tool": "convert.toPoints", "parameters": {
            "input": { "scope": "source", "path": file, "table": "bina" } }, "sink": sink })
    };
    let mut d = doc();
    let made = run(
        &mut d,
        "cad.processing.run",
        CallOp::Execute,
        points(json!({ "path": url, "schema": "sonuc" })),
    );
    let out = ok(&made);
    assert_eq!(out["sink"]["path"], json!(url));
    assert_eq!(
        out["sink"]["tables"][0]["table"], "sonuc.Merkezler",
        "{out}"
    );
    assert_eq!(out["sink"]["tables"][0]["rows"], 12);
    assert_eq!(out["sinkReport"]["ids"], "kentos_uids");
    assert_eq!(out["sinkReport"]["tables"][0]["replaced"], Value::Null);
    assert!(!d.can_undo(), "the drawing does not change");
    // There now: refused, the table as it was.
    let again = run(
        &mut d,
        "cad.processing.run",
        CallOp::Execute,
        points(json!({ "path": url, "schema": "sonuc" })),
    );
    assert_eq!(again["error"]["code"], "table_exists", "{again}");
    let planned = run(
        &mut d,
        "cad.processing.run",
        CallOp::Plan,
        points(json!({ "path": url, "schema": "sonuc" })),
    );
    assert_eq!(
        planned["error"]["code"], "table_exists",
        "a plan asks the database too: {planned}"
    );
    let planned = run(
        &mut d,
        "cad.processing.run",
        CallOp::Plan,
        points(json!({ "path": url, "schema": "sonuc", "mode": "replaceTables" })),
    );
    assert_eq!(ok(&planned)["sinkReport"]["tables"][0]["replaced"], true);
    let replaced = run(
        &mut d,
        "cad.processing.run",
        CallOp::Execute,
        points(json!({ "path": url, "schema": "sonuc", "mode": "replaceTables" })),
    );
    assert_eq!(
        ok(&replaced)["sinkReport"]["tables"][0]["replaced"],
        true,
        "{replaced}"
    );
    // The table read back as a source input, its result to a file.
    let dir = std::env::temp_dir().join(format!("kentos-pg-run-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let back = run(
        &mut d,
        "cad.processing.run",
        CallOp::Execute,
        json!({ "tool": "convert.toPoints", "parameters": {
            "input": { "scope": "source", "path": url, "table": "sonuc.Merkezler", "filter": "kat >= 3" } },
            "sink": { "path": dir.join("geri.gpkg").display().to_string() } }),
    );
    let input = &ok(&back)["inputs"][0];
    assert_eq!(input["rows"], 6, "{back}");
    assert!(
        input["revision"].is_null(),
        "a database's table has no file to hash"
    );
    assert!(
        input["table"]
            .as_str()
            .is_some_and(|t| t.starts_with("PostGIS: ") && t.ends_with(" › sonuc.Merkezler"))
    );
    // A batch reading that table, a row for each filter, to a schema of its own (docs/adr/0593 §1): a table for
    // each row's layer in one transaction; the record keeps the schema and no file, the journal no file either.
    let rows = |filter: &str, name: &str| {
        json!({ "parameters": {
            "input": { "scope": "source", "path": url, "table": "sonuc.Merkezler", "filter": filter },
            "layer": { "newName": name } } })
    };
    let batch = run(
        &mut d,
        "cad.processing.batch",
        CallOp::Execute,
        json!({ "tool": "convert.toPoints", "rows": [rows("kat >= 3", "Yüksek"), rows("kat < 3", "Alçak")],
                "sink": { "path": url, "schema": "toplu" } }),
    );
    let out = ok(&batch);
    let tables: Vec<(&str, u64)> = out["sink"]["tables"]
        .as_array()
        .expect("tables")
        .iter()
        .map(|t| {
            (
                t["table"].as_str().unwrap_or(""),
                t["rows"].as_u64().unwrap_or(0),
            )
        })
        .collect();
    assert_eq!(tables, [("toplu.Yüksek", 6), ("toplu.Alçak", 6)], "{out}");
    let record: kentos_commands::ProcessingRecord =
        serde_json::from_value(out["record"].clone()).expect("a record");
    let sink = record.sink.as_ref().expect("where it went");
    assert_eq!(
        (sink.schema.as_deref(), sink.bytes, sink.sha256.as_deref()),
        (Some("toplu"), None, None)
    );
    assert_eq!(sink.tables[1].row.as_deref(), Some("rows[1]"));
    assert!(d.journal().last().is_some_and(|r| r.effects.is_empty()));
    assert!(matches!(
        kentos_processing::record::rerun_kind(&record, &d),
        kentos_processing::record::Rerun::UnknownSource(_)
    ));
    assert!(!d.can_undo(), "the drawing does not change");
    let _ = std::fs::remove_dir_all(&dir);
}

/// docs/adr/0596 §2: Paketle copies the database's tables into the package, each a GeoPackage of the rows its link reads
/// (a part's area only), and the package opens with the database out of reach; a table changed since its layer last
/// matched it is refused. The package goes to KENTOS_PG_PACKAGE for `postgis_cases.py`, which reads the copies with OGR
/// against the database.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn a_database_table_goes_into_the_package() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    kentos_postgis::register();
    let mut d = doc();
    let part = ok(&run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": "paket.olay",
                          "extent": [486995.0, 4419995.0, 487595.0, 4420015.0] } }),
    ))
    .clone();
    let olay = part["link"]["layer"].as_str().expect("layer").to_owned();
    let held = d.by_layer_with_uids(&olay).count();
    assert!(held > 0 && held < 2400, "{held}");
    let (parsel, _) = bind(&mut d, &url, "paket.parsel");
    let parcels = d.by_layer_with_uids(&parsel).count();
    let dir = std::env::var("KENTOS_PG_PACKAGE").map_or_else(
        |_| std::env::temp_dir().join(format!("kentos-pg-paket-{}", std::process::id())),
        std::path::PathBuf::from,
    );
    let _ = std::fs::remove_dir_all(&dir);
    let input = kentos_contracts::PackageProject {
        path: dir.display().to_string(),
        name: Some("saha".into()),
        databases: Some(kentos_contracts::PackageWay::Copy),
        ..Default::default()
    };
    let planned = kentos_headless::package::plan(&d, &input).expect("planned");
    let copies: Vec<(String, Option<String>, Option<u64>, String)> = planned
        .output
        .files
        .iter()
        .map(|f| (f.path.clone(), f.table.clone(), f.rows, f.from.clone()))
        .collect();
    assert_eq!(
        copies,
        vec![
            (
                "veri/paket-olay.gpkg".to_owned(),
                Some("paket.olay".to_owned()),
                Some(held as u64),
                url.clone()
            ),
            (
                "veri/paket-parsel.gpkg".to_owned(),
                Some("paket.parsel".to_owned()),
                Some(parcels as u64),
                url.clone()
            ),
        ]
    );
    assert!(planned.output.left.is_empty(), "{:?}", planned.output.left);
    kentos_headless::package::write(&planned).expect("packed");
    // The package opens with no database: its layers hold the same objects, bound to the copies, which match them.
    let mut s = kentos_headless::Session::open(&dir.join("saha.kcad")).expect("opens");
    let links: Vec<(String, String, Option<String>)> = s
        .document()
        .settings()
        .sources
        .iter()
        .map(|l| {
            (
                serde_json::to_value(l.kind)
                    .expect("kind")
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                l.table.clone(),
                l.relative.clone(),
            )
        })
        .collect();
    assert_eq!(
        links,
        vec![
            (
                "geopackage".to_owned(),
                "olay".to_owned(),
                Some("veri/paket-olay.gpkg".to_owned())
            ),
            (
                "geopackage".to_owned(),
                "parsel".to_owned(),
                Some("veri/paket-parsel.gpkg".to_owned())
            ),
        ]
    );
    assert_eq!(s.document().by_layer_with_uids(&olay).count(), held);
    assert_eq!(s.document().by_layer_with_uids(&parsel).count(), parcels);
    let described = s
        .call(json!({ "command": "cad.sources.describe", "input": {} }))
        .expect("answers");
    for state in described["output"]["links"].as_array().expect("links") {
        assert_eq!(
            (
                state["found"].clone(),
                state["changed"].clone(),
                state["edited"].clone()
            ),
            (json!(true), json!(false), json!(false)),
            "{state}"
        );
    }
    // A table changed since its layer last matched it is not packed.
    let mut other = doc();
    let (theirs, uid) = bind(&mut other, &url, "paket.parsel");
    ok(&run(
        &mut other,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uid], "attrs": { "not": "değişti" }, "operation": "attributes" }),
    ));
    ok(&write_layer(&mut other, &theirs));
    let again = kentos_contracts::PackageProject {
        path: dir.with_extension("ikinci").display().to_string(),
        ..input
    };
    let refused = kentos_headless::package::plan(&d, &again)
        .err()
        .expect("refused");
    assert_eq!(
        (refused.code.as_str(), refused.path.as_deref()),
        ("source_changed", Some("databases"))
    );
}

/// Two halves of `uid`'s bounding box in `layer`, as polygons.
pub(super) fn halves(d: &Document, layer: &str, uid: &str) -> (Value, Value) {
    let (_, e) = d
        .by_layer_with_uids(layer)
        .find(|(u, _)| u.to_string() == uid)
        .expect("object");
    let v = serde_json::to_value(e).expect("json");
    let pts = v["pts"].as_array().expect("pts");
    let xs: Vec<f64> = pts.iter().map(|p| p["x"].as_f64().expect("x")).collect();
    let ys: Vec<f64> = pts.iter().map(|p| p["y"].as_f64().expect("y")).collect();
    let (x0, x1) = (
        xs.iter().copied().fold(f64::MAX, f64::min),
        xs.iter().copied().fold(f64::MIN, f64::max),
    );
    let (y0, y1) = (
        ys.iter().copied().fold(f64::MAX, f64::min),
        ys.iter().copied().fold(f64::MIN, f64::max),
    );
    let xm = (x0 + x1) / 2.0;
    let rect = |a: f64, b: f64| json!({ "kind": "polygon", "pts": [{ "x": a, "y": y0 }, { "x": b, "y": y0 }, { "x": b, "y": y1 }, { "x": a, "y": y1 }] });
    (rect(x0, xm), rect(xm, x1))
}

/// The schema soy's lineage rows, (child, parent, operation) in that order.
pub(super) fn lineage_in(url: &str) -> Vec<(String, String, String)> {
    let out = std::process::Command::new("psql")
        .arg(url)
        .args(["-At", "-F", "|", "-c"])
        .arg("SELECT child, parent, operation FROM soy.kentos_lineage ORDER BY 1, 2, 3")
        .output()
        .expect("psql");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| {
            let mut p = l.split('|');
            Some((
                p.next()?.to_owned(),
                p.next()?.to_owned(),
                p.next()?.to_owned(),
            ))
        })
        .collect()
}

// docs/adr/0598 §3, §4: a parcel split in a bound PostGIS table writes its piece, the piece's lasting id and its parent
// in the one transaction; undo is the drawing's and the next write takes the piece and its parent out, as a write
// checked against the rows it changes: someone else's change of the kept parcel in between refuses it whole.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn a_split_parcel_writes_its_parent_in_the_database() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    kentos_postgis::register();
    let mut d = doc();
    let (layer, first) = bind(&mut d, &url, "soy.parsel");
    let (a, b) = halves(&d, &layer, &first);
    let split = ok(&run(
        &mut d,
        "cad.entities.edit",
        CallOp::Execute,
        json!({ "operation": "areaSplit", "changes": [
            { "kind": "replace", "uid": first, "geometry": a, "keepData": true },
            { "kind": "add", "from": first, "geometry": b, "keepData": true } ] }),
    ))
    .clone();
    let piece = split["created"][0].as_str().expect("piece").to_owned();
    let write = json!({ "layer": layer, "direction": "write" });
    ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        write.clone(),
    ));
    let one = vec![(piece.clone(), first.clone(), "split".to_owned())];
    assert_eq!(lineage_in(&url), one);
    // Undone and written: the piece and its parent leave; done again and written: they come back.
    assert_eq!(d.undo().as_deref(), Some("Alan böl"));
    ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        write.clone(),
    ));
    assert!(lineage_in(&url).is_empty());
    assert_eq!(d.redo().as_deref(), Some("Alan böl"));
    ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        write.clone(),
    ));
    assert_eq!(lineage_in(&url), one);
    // Someone else renames the kept parcel; the undone split's write keeps their name and takes the piece out.
    let mut other = doc();
    let (other_layer, _) = bind(&mut other, &url, "soy.parsel");
    ok(&run(
        &mut other,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [first], "attrs": { "ada": "baskasi" }, "operation": "attributes" }),
    ));
    ok(&run(
        &mut other,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": other_layer, "direction": "write" }),
    ));
    // The undone split's write changes that row too: refused whole, the piece, its parent and their name stay.
    assert_eq!(d.undo().as_deref(), Some("Alan böl"));
    let refused = run(&mut d, "cad.sources.sync", CallOp::Execute, write);
    assert_eq!(refused["status"], "conflict", "{refused}");
    assert_eq!(refused["error"]["code"], "source_changed", "{refused}");
    assert_eq!(refused["error"]["uids"], json!([first]), "{refused}");
    assert_eq!(lineage_in(&url), one);
    let mut seen = doc();
    let (seen_layer, _) = bind(&mut seen, &url, "soy.parsel");
    let ada = seen
        .by_layer_with_uids(&seen_layer)
        .find(|(u, _)| u.to_string() == first)
        .and_then(|(_, e)| e.base().attrs.get("ada").cloned());
    assert_eq!(ada.as_deref(), Some("baskasi"), "their name stays");
    assert!(
        seen.by_layer_with_uids(&seen_layer)
            .any(|(u, _)| u.to_string() == piece)
    );
}

/// The throwaway database's connection as the window would hold it (docs/adr/0623): KENTOS_PG_URL's fields, no
/// password in it (PGPASSWORD), the device's connections in memory.
pub(super) fn window_connection(url: &str) -> kentos_postgis::connections::DbConnection {
    kentos_postgis::connections::keep_in_memory();
    kentos_postgis::register();
    let mut parsed = kentos_postgis::connections::parse(url).expect("KENTOS_PG_URL reads");
    parsed.connection.name = "Geçici".into();
    parsed.connection
}
