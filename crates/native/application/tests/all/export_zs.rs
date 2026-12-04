//! A drawing layer's Zs written to PostGIS (docs/adr/9407 decision 28; for a GeoPackage, a Shapefile, GeoJSON and CSV
//! the shared cases of `cad.layers.export` and `cad.layers.migrate` say the same): points all with Zs are exported and
//! moved as rows with their Zs; points some with Zs, some without are asked about (`mixed_elevations`), written with
//! `z: true` the one without at 0 and with `z: false` without Zs, and not moved (`unwritable_objects`), nothing written.
//! Texts are moved into their table at their planes' Zs; some with a Z and some without are not (docs/adr/9114 §8).
//! Rows added to a table there (`append`) take its column's Z: what does not fit it is asked about (`unfit_elevations`)
//! and not moved.
//! Runs when `KENTOS_DATA_PG` names a database (`postgresql://user@host:port/db`, its password in `PGPASSWORD`).

use kentos_commands::{CommandResult, LayersExport, LayersMigrate};
use kentos_data::{Cancel, Coord, Driver, Geometry, Presence, Request};
use kentos_domain::Document;
use kentos_native_application::ExecutionContext;
use serde_json::{Value, json};

const X0: f64 = 500_000.0;
const Y0: f64 = 4_400_000.0;

/// A CBS project in EPSG:5256: Kotlu, two points with Zs; Karma, one point with a Z and one without.
fn project() -> Document {
    let point = |id: u32, layer: &str, dx: f64, z: Option<f64>| {
        let mut e = json!({ "kind": "point", "id": id, "layerId": layer, "attrs": { "ad": format!("D{id}") },
                            "p": { "x": X0 + dx, "y": Y0 } });
        if let Some(z) = z {
            e["z"] = json!(z);
        }
        e
    };
    let layer = |id: &str, name: &str| {
        json!({ "id": id, "name": name, "type": "layer", "visible": true, "locked": false, "expanded": true,
                "geometry": "point", "style": { "color": "fg", "lineType": "continuous", "lineWeight": 0.25 },
                "children": [] })
    };
    let setup = json!({
        "format": "kentos.document", "version": 1, "name": "Kotlar",
        "settings": { "srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                      "plotScale": 1000, "workspace": "gis" },
        "origin": { "x": 0.0, "y": 0.0 },
        "layers": [layer("kotlu", "Kotlu"), layer("karma", "Karma")],
        "activeLayer": "kotlu",
        "entities": [point(1, "kotlu", 0.0, Some(1043.25)), point(2, "kotlu", 10.0, Some(1043.5)),
                     point(3, "karma", 20.0, Some(1044.0)), point(4, "karma", 30.0, None)],
        "styles": { "items": [], "categories": [] }
    });
    let snapshot =
        kentos_commands::DocumentSnapshotV1::from_json(&setup.to_string()).expect("setup");
    Document::from_snapshot(snapshot).expect("setup")
}

/// The table's points as (east, Z), in its keys' order.
fn rows(source: &dyn kentos_data::Source, table: &str) -> Vec<(f64, Option<f64>)> {
    let mut out = Vec::new();
    source
        .features(table, &Request::all(), &Cancel::new(), &mut |fs| {
            out.extend(fs.into_iter().filter_map(|f| match f.shape() {
                Some(Geometry::Point(Some(Coord { x, z, .. }))) => Some((x - X0, *z)),
                _ => None,
            }));
            true
        })
        .expect("read");
    out
}

/// The table's column's Z, or none when there is no such table.
fn column_z(source: &dyn kentos_data::Source, table: &str) -> Option<Presence> {
    source
        .schema(table)
        .ok()
        .and_then(|s| s.geometry)
        .map(|g| g.z)
}

fn export(doc: &mut Document, input: Value) -> CommandResult<kentos_commands::LayersExported> {
    let input: LayersExport = serde_json::from_value(input).expect("an input");
    kentos_native_application::layer_export::execute(&mut ExecutionContext::new(doc), input)
}

fn migrate(doc: &mut Document, input: Value) -> CommandResult<kentos_commands::LayersMigrated> {
    let input: LayersMigrate = serde_json::from_value(input).expect("an input");
    kentos_native_application::layers_migrate::execute(&mut ExecutionContext::new(doc), input)
}

/// The geometry the export says it wrote.
fn written<T: std::fmt::Debug>(
    answer: CommandResult<T>,
    geometry: impl Fn(&T) -> Option<String>,
) -> Option<String> {
    match answer {
        CommandResult::Completed { output, .. } => geometry(&output),
        other => panic!("not written: {other:?}"),
    }
}

#[test]
fn a_drawing_layers_zs_go_to_postgis_and_some_with_zs_are_asked_about() {
    let Some(address) = std::env::var("KENTOS_DATA_PG")
        .ok()
        .filter(|a| !a.is_empty())
    else {
        eprintln!("KENTOS_DATA_PG yok: PostGIS'e dışa aktarımın Z'leri atlandı");
        return;
    };
    kentos_data_postgis::register();
    let source = kentos_data_postgis::PostGis.open(&address).expect("open");
    let id = std::process::id();
    // Its own names: the other PostGIS tests of this binary run beside it under the same process id.
    let name = |what: &str| format!("kentos_disa_{what}_{id}");
    let table = |what: &str| format!("public.{}", name(what));
    let mut doc = project();
    let to = |layer: &str, what: &str| {
        json!({ "layer": layer, "format": "postgis", "address": address, "schema": "public",
                "name": name(what) })
    };
    let geometry = |o: &kentos_commands::LayersExported| o.geometry.clone();

    // Every point with a Z: the column takes Z, the rows keep theirs.
    assert_eq!(
        written(export(&mut doc, to("kotlu", "kotlu")), geometry).as_deref(),
        Some("POINT Z")
    );
    assert_eq!(
        column_z(source.as_ref(), &table("kotlu")),
        Some(Presence::Mandatory)
    );
    assert_eq!(
        rows(source.as_ref(), &table("kotlu")),
        [(0.0, Some(1043.25)), (10.0, Some(1043.5))]
    );

    // Some with Zs: asked about, nothing written.
    match export(&mut doc, to("karma", "karma")) {
        CommandResult::NeedsInput { error } => {
            assert_eq!(error.code, "mixed_elevations");
            assert_eq!(error.path.as_deref(), Some("z"));
            assert!(
                error
                    .message
                    .starts_with("Katmanın 1 nesnesi Z'li, 1 nesnesi Z'siz; PostGIS tablosu"),
                "{}",
                error.message
            );
        }
        other => panic!("not asked: {other:?}"),
    }
    assert_eq!(
        column_z(source.as_ref(), &table("karma")),
        None,
        "no table made"
    );
    // Yaz: the one without at 0. Yazma: none.
    let mut with = to("karma", "karma_z");
    with["z"] = json!(true);
    assert_eq!(
        written(export(&mut doc, with), geometry).as_deref(),
        Some("POINT Z")
    );
    assert_eq!(
        rows(source.as_ref(), &table("karma_z")),
        [(20.0, Some(1044.0)), (30.0, Some(0.0))]
    );
    let mut without = to("karma", "karma_xy");
    without["z"] = json!(false);
    assert_eq!(
        written(export(&mut doc, without), geometry).as_deref(),
        Some("POINT")
    );
    assert_eq!(
        column_z(source.as_ref(), &table("karma_xy")),
        Some(Presence::Prohibited)
    );
    assert_eq!(
        rows(source.as_ref(), &table("karma_xy")),
        [(20.0, None), (30.0, None)]
    );

    // Moved: all with Zs keep them; some with Zs are refused, nothing written, the layer kept.
    let moved = json!({ "layer": "kotlu", "target": "postgis", "address": address, "schema": "public",
                        "table": name("kotlu_tasi") });
    let output = |o: &kentos_commands::LayersMigrated| o.geometry.clone();
    // The output names the type alone (OGC's name); the column says the Z.
    assert_eq!(
        written(migrate(&mut doc, moved), output).as_deref(),
        Some("POINT")
    );
    assert_eq!(
        column_z(source.as_ref(), &table("kotlu_tasi")),
        Some(Presence::Mandatory)
    );
    assert_eq!(
        rows(source.as_ref(), &table("kotlu_tasi")),
        [(0.0, Some(1043.25)), (10.0, Some(1043.5))]
    );
    let read = doc
        .layers()
        .get("kotlu")
        .and_then(|l| l.data.as_ref())
        .and_then(|d| d.geometry.as_ref());
    assert!(
        read.is_some_and(|g| g.z),
        "the layer reads its table's Zs: {read:?}"
    );
    let refused = json!({ "layer": "karma", "target": "postgis", "address": address, "schema": "public",
                          "table": name("karma_tasi") });
    match migrate(&mut doc, refused) {
        CommandResult::Failed { error } => {
            assert_eq!(error.code, "unwritable_objects");
            assert!(
                error.message.contains("Kot ver › Sabit"),
                "{}",
                error.message
            );
        }
        other => panic!("not refused: {other:?}"),
    }
    assert_eq!(
        column_z(source.as_ref(), &table("karma_tasi")),
        None,
        "no table made"
    );
    assert_eq!(
        doc.entities()
            .filter(|e| e.base().layer_id == "karma")
            .count(),
        2,
        "the layer's objects kept"
    );

    let mut tx = source.begin().expect("begin");
    for what in ["kotlu", "karma_z", "karma_xy", "kotlu_tasi"] {
        tx.drop_table(&table(what)).expect("drop");
    }
    tx.commit().expect("commit");
}

/// A CBS project in EPSG:5256: Kotlu yazılar, two texts at planes' Zs; Karma yazılar, one at a Z and one without.
fn texts_project() -> Document {
    let text = |id: u32, layer: &str, dx: f64, z: Option<f64>| {
        let mut e = json!({ "kind": "text", "id": id, "layerId": layer, "attrs": {},
                            "p": { "x": X0 + dx, "y": Y0 }, "text": format!("Ada {id}"), "height": 2.5,
                            "rotation": 0 });
        if let Some(z) = z {
            e["z"] = json!(z);
        }
        e
    };
    let layer = |id: &str, name: &str| {
        json!({ "id": id, "name": name, "type": "layer", "visible": true, "locked": false, "expanded": true,
                "style": { "color": "fg", "lineType": "continuous", "lineWeight": 0.25 }, "children": [] })
    };
    let setup = json!({
        "format": "kentos.document", "version": 1, "name": "Yazılar",
        "settings": { "srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                      "plotScale": 1000, "workspace": "gis" },
        "origin": { "x": 0.0, "y": 0.0 },
        "layers": [layer("kotlu_yazilar", "Kotlu yazılar"), layer("karma_yazilar", "Karma yazılar")],
        "activeLayer": "kotlu_yazilar",
        "entities": [text(1, "kotlu_yazilar", 5.0, Some(1043.25)), text(2, "kotlu_yazilar", 15.0, Some(1043.5)),
                     text(3, "karma_yazilar", 5.0, Some(1044.0)), text(4, "karma_yazilar", 15.0, None)],
        "styles": { "items": [], "categories": [] }
    });
    let snapshot =
        kentos_commands::DocumentSnapshotV1::from_json(&setup.to_string()).expect("setup");
    Document::from_snapshot(snapshot).expect("setup")
}

/// The database of `KENTOS_DATA_PG`, its driver registered; none without it (`what` said skipped).
fn database(what: &str) -> Option<String> {
    let address = std::env::var("KENTOS_DATA_PG")
        .ok()
        .filter(|a| !a.is_empty());
    if address.is_none() {
        eprintln!("KENTOS_DATA_PG yok: {what} atlandı");
    }
    kentos_data_postgis::register();
    address
}

/// A move of a layer of texts into the database's `public` schema, its table `table`.
fn texts_moved(address: &str, layer: &str, table: &str) -> Value {
    json!({ "layer": layer, "target": "postgis", "address": address, "schema": "public", "table": table })
}

/// Texts every one at a plane's Z moved to PostGIS (docs/adr/9407 decision 28): a table with Z, the rows at theirs,
/// the layer reading it with Z.
#[test]
fn texts_at_planes_zs_move_to_postgis_with_them() {
    let Some(address) = database("PostGIS'e taşınan Z'li yazılar") else {
        return;
    };
    let source = kentos_data_postgis::PostGis.open(&address).expect("open");
    // Its own name: the other PostGIS tests of this binary run beside it under the same process id.
    let name = format!("kentos_yazi_kotlu_{}", std::process::id());
    let table = format!("public.{name}");
    let mut doc = texts_project();
    let output = |o: &kentos_commands::LayersMigrated| o.geometry.clone();
    assert_eq!(
        written(
            migrate(&mut doc, texts_moved(&address, "kotlu_yazilar", &name)),
            output
        )
        .as_deref(),
        Some("POINT")
    );
    assert_eq!(column_z(source.as_ref(), &table), Some(Presence::Mandatory));
    assert_eq!(
        rows(source.as_ref(), &table),
        [(5.0, Some(1043.25)), (15.0, Some(1043.5))]
    );
    let read = doc
        .layers()
        .get("kotlu_yazilar")
        .and_then(|l| l.data.as_ref())
        .and_then(|d| d.geometry.as_ref());
    assert!(
        read.is_some_and(|g| g.z),
        "the layer reads its table's Zs: {read:?}"
    );
    let mut tx = source.begin().expect("begin");
    tx.drop_table(&table).expect("drop");
    tx.commit().expect("commit");
}

/// Texts some at a Z and some without are not moved to PostGIS, whose table holds one kind (docs/adr/9407 decision
/// 28): refused, nothing written, the texts kept.
#[test]
fn texts_some_with_zs_are_not_moved_to_postgis() {
    let Some(address) = database("PostGIS'e taşınamayan karışık yazılar") else {
        return;
    };
    let source = kentos_data_postgis::PostGis.open(&address).expect("open");
    let name = format!("kentos_yazi_karma_{}", std::process::id());
    let mut doc = texts_project();
    match migrate(&mut doc, texts_moved(&address, "karma_yazilar", &name)) {
        CommandResult::Failed { error } => {
            assert_eq!(error.code, "unwritable_objects");
            assert!(
                error
                    .message
                    .starts_with("Katmanın 1 yazısı Z'li, 1 yazısı Z'siz; PostGIS tablosu"),
                "{}",
                error.message
            );
        }
        other => panic!("not refused: {other:?}"),
    }
    assert_eq!(
        column_z(source.as_ref(), &format!("public.{name}")),
        None,
        "no table made"
    );
    assert_eq!(
        doc.entities()
            .filter(|e| e.base().layer_id == "karma_yazilar")
            .count(),
        2,
        "the layer's texts kept"
    );
}

/// Rows added to a PostGIS table there (`existing: append`) take its column's Z (docs/adr/9407 decision 28): points
/// with Zs into a table without Z, and points some without Zs into a table with Z, are asked about, nothing written;
/// `z: false` adds them without Zs, `z: true` gives the one without 0.
#[test]
fn rows_appended_to_a_postgis_table_take_its_columns_z() {
    let Some(address) = database("PostGIS tablosuna eklenen Z'ler") else {
        return;
    };
    let source = kentos_data_postgis::PostGis.open(&address).expect("open");
    let id = std::process::id();
    let name = |what: &str| format!("kentos_ekle_{what}_{id}");
    let table = |what: &str| format!("public.{}", name(what));
    let mut doc = project();
    let to = |layer: &str, what: &str, more: Value| {
        let mut input = json!({ "layer": layer, "format": "postgis", "address": address, "schema": "public",
                                "name": name(what) });
        for (k, v) in more.as_object().into_iter().flatten() {
            input[k] = v.clone();
        }
        input
    };
    let appended = |layer: &str, what: &str, z: Option<bool>| {
        let mut more = json!({ "existing": "append" });
        if let Some(z) = z {
            more["z"] = json!(z);
        }
        to(layer, what, more)
    };
    let geometry = |o: &kentos_commands::LayersExported| o.geometry.clone();
    let asked = |answer: CommandResult<kentos_commands::LayersExported>, start: &str| match answer {
        CommandResult::NeedsInput { error } => {
            assert_eq!(error.code, "unfit_elevations");
            assert_eq!(error.path.as_deref(), Some("z"));
            assert!(error.message.starts_with(start), "{}", error.message);
        }
        other => panic!("not asked: {other:?}"),
    };

    // A table without Z: points with Zs asked about; `z: false` adds them without.
    assert_eq!(
        written(
            export(&mut doc, to("kotlu", "xy", json!({ "z": false }))),
            geometry
        )
        .as_deref(),
        Some("POINT")
    );
    asked(
        export(&mut doc, appended("kotlu", "xy", None)),
        &format!(
            "Katmanın 2 nesnesi Z'li; “{}” tablosunun geometri sütunu Z almaz.",
            table("xy")
        ),
    );
    assert_eq!(
        rows(source.as_ref(), &table("xy")).len(),
        2,
        "nothing added"
    );
    assert_eq!(
        written(
            export(&mut doc, appended("kotlu", "xy", Some(false))),
            geometry
        )
        .as_deref(),
        Some("POINT")
    );
    assert_eq!(
        rows(source.as_ref(), &table("xy")),
        [(0.0, None), (10.0, None), (0.0, None), (10.0, None)]
    );

    // A table with Z: a point without asked about; `z: true` gives it 0.
    assert_eq!(
        written(export(&mut doc, to("kotlu", "z", json!({}))), geometry).as_deref(),
        Some("POINT Z")
    );
    asked(
        export(&mut doc, appended("karma", "z", None)),
        &format!(
            "Katmanın 1 nesnesi Z'li, 1 nesnesi Z'siz; “{}” tablosunun geometri sütunu her satırda Z ister.",
            table("z")
        ),
    );
    assert_eq!(rows(source.as_ref(), &table("z")).len(), 2, "nothing added");
    assert_eq!(
        written(
            export(&mut doc, appended("karma", "z", Some(true))),
            geometry
        )
        .as_deref(),
        Some("POINT Z")
    );
    assert_eq!(
        rows(source.as_ref(), &table("z")),
        [
            (0.0, Some(1043.25)),
            (10.0, Some(1043.5)),
            (20.0, Some(1044.0)),
            (30.0, Some(0.0))
        ]
    );

    let mut tx = source.begin().expect("begin");
    for what in ["xy", "z"] {
        tx.drop_table(&table(what)).expect("drop");
    }
    tx.commit().expect("commit");
}

/// Points with Zs are not moved into a PostGIS table there without Z (docs/adr/9407 decision 28): their Zs would be
/// lost; refused, nothing written, the layer's objects kept.
#[test]
fn points_with_zs_are_not_moved_into_a_postgis_table_without_z() {
    let Some(address) = database("PostGIS'teki Z'siz tabloya taşınamayan Z'li noktalar") else {
        return;
    };
    let source = kentos_data_postgis::PostGis.open(&address).expect("open");
    let name = format!("kentos_ekle_tasi_{}", std::process::id());
    let table = format!("public.{name}");
    let mut doc = project();
    let made = json!({ "layer": "karma", "format": "postgis", "address": address, "schema": "public",
                       "name": name, "z": false });
    let geometry = |o: &kentos_commands::LayersExported| o.geometry.clone();
    assert_eq!(
        written(export(&mut doc, made), geometry).as_deref(),
        Some("POINT")
    );
    let moved = json!({ "layer": "kotlu", "target": "postgis", "address": address, "schema": "public",
                        "table": name, "existing": "append" });
    match migrate(&mut doc, moved) {
        CommandResult::Failed { error } => {
            assert_eq!(error.code, "unwritable_objects");
            assert!(
                error.message.starts_with(&format!(
                    "Katmanın 2 nesnesi Z'li; “{table}” tablosunun geometri sütunu Z almaz, taşınırsa kotları kaybolurdu"
                )),
                "{}",
                error.message
            );
        }
        other => panic!("not refused: {other:?}"),
    }
    assert_eq!(rows(source.as_ref(), &table).len(), 2, "nothing added");
    assert_eq!(
        doc.entities()
            .filter(|e| e.base().layer_id == "kotlu")
            .count(),
        2,
        "the layer's objects kept"
    );
    let mut tx = source.begin().expect("begin");
    tx.drop_table(&table).expect("drop");
    tx.commit().expect("commit");
}
