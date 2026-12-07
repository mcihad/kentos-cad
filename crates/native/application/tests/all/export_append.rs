//! Rows added to a table there (`append`, plan/geometri.md GM-38) are made as its geometry column holds them. A table in
//! another system takes them moved into it, their Zs as they are: the same points added as were written into it with
//! that system asked come back the same, in a GeoPackage and in PostGIS. In PostGIS too: a line is no row of a point
//! column, M is neither made up nor dropped, and the layer added reads the table's column's name. (The shared cases of
//! `cad.layers.export` say the rest for a GeoPackage.)
//! PostGIS runs when `KENTOS_DATA_PG` names a database (`postgresql://user@host:port/db`, its password in `PGPASSWORD`).

use kentos_commands::{CommandResult, LayersExport};
use kentos_data::{Cancel, Coord, Driver, Geometry, Request};
use kentos_domain::Document;
use kentos_native_application::ExecutionContext;
use serde_json::{Value, json};

const X0: f64 = 500_000.0;
const Y0: f64 = 4_400_000.0;

/// A CBS project in EPSG:5256: Noktalar, two points with Zs; Rotalar, a calibrated line; Ölçüsüz, a line without M.
fn project() -> Document {
    let layer = |id: &str, name: &str, geometry: &str| {
        json!({ "id": id, "name": name, "type": "layer", "visible": true, "locked": false, "expanded": true,
                "geometry": geometry, "style": { "color": "fg", "lineType": "continuous", "lineWeight": 0.25 },
                "children": [] })
    };
    let at = |dx: f64, dy: f64| json!({ "x": X0 + dx, "y": Y0 + dy });
    let setup = json!({
        "format": "kentos.document", "version": 1, "name": "Ekle",
        "settings": { "srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                      "plotScale": 1000, "workspace": "gis" },
        "origin": { "x": 0.0, "y": 0.0 },
        "layers": [layer("noktalar", "Noktalar", "point"), layer("rotalar", "Rotalar", "line"),
                   layer("olcusuz", "Ölçüsüz", "line")],
        "activeLayer": "noktalar",
        "entities": [
            { "kind": "point", "id": 1, "layerId": "noktalar", "attrs": {}, "p": at(0.0, 0.0), "z": 1043.25 },
            { "kind": "point", "id": 2, "layerId": "noktalar", "attrs": {}, "p": at(1234.5, 678.25), "z": 1050.5 },
            { "kind": "polyline", "id": 3, "layerId": "rotalar", "attrs": {}, "pts": [at(0.0, 10.0), at(30.0, 10.0)],
              "ms": [0.0, 30.0] },
            { "kind": "polyline", "id": 4, "layerId": "olcusuz", "attrs": {}, "pts": [at(0.0, 20.0), at(30.0, 20.0)] }
        ],
        "styles": { "items": [], "categories": [] }
    });
    let snapshot =
        kentos_commands::DocumentSnapshotV1::from_json(&setup.to_string()).expect("setup");
    Document::from_snapshot(snapshot).expect("setup")
}

fn export(doc: &mut Document, input: Value) -> CommandResult<kentos_commands::LayersExported> {
    let input: LayersExport = serde_json::from_value(input).expect("an input");
    kentos_native_application::layer_export::execute(&mut ExecutionContext::new(doc), input)
}

/// The export's output; it panics when nothing was written.
fn done(answer: CommandResult<kentos_commands::LayersExported>) -> kentos_commands::LayersExported {
    match answer {
        CommandResult::Completed { output, .. } => output,
        other => panic!("not written: {other:?}"),
    }
}

/// The table's points, in its keys' order.
fn points(source: &dyn kentos_data::Source, table: &str) -> Vec<Coord> {
    let mut out = Vec::new();
    source
        .features(table, &Request::all(), &Cancel::new(), &mut |fs| {
            out.extend(fs.into_iter().filter_map(|f| match f.shape() {
                Some(Geometry::Point(Some(c))) => Some(*c),
                _ => None,
            }));
            true
        })
        .expect("read");
    out
}

/// The points written into WGS 84 and the same added to the table without a system: the same twice over, in degrees,
/// their Zs as the project has them. `address` is the source's, opened once the table is there.
fn added_in_its_system(doc: &mut Document, address: &str, to: &Value, table: &str) {
    let first = done(export(
        doc,
        json!({ "layer": "noktalar", "srid": 4326 }).merged(to),
    ));
    assert_eq!(first.srid, Some(4326));
    let added = done(export(
        doc,
        json!({ "layer": "noktalar", "existing": "append" }).merged(to),
    ));
    assert_eq!(
        added.srid,
        Some(4326),
        "the table's system, not the project's"
    );
    let source = kentos_data::registry().source(address).expect("open");
    let rows = points(source.as_ref(), table);
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[..2], rows[2..], "added as written into its system");
    assert!(
        rows.iter().all(|c| c.x.abs() <= 180.0 && c.y.abs() <= 90.0),
        "{rows:?}"
    );
    assert_eq!(
        rows.iter().map(|c| c.z).collect::<Vec<_>>(),
        [Some(1043.25), Some(1050.5), Some(1043.25), Some(1050.5)]
    );
}

trait Merged {
    fn merged(self, more: &Value) -> Value;
}

impl Merged for Value {
    fn merged(mut self, more: &Value) -> Value {
        if let (Some(a), Some(b)) = (self.as_object_mut(), more.as_object()) {
            a.extend(b.iter().map(|(k, v)| (k.clone(), v.clone())));
        }
        self
    }
}

#[test]
fn rows_added_to_a_geopackage_table_in_another_system_are_moved_into_it() {
    kentos_data_gpkg::register();
    let folder = std::env::temp_dir().join(format!("kentos-ekle-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("folder");
    let path = folder.join("ekle.gpkg");
    let _ = std::fs::remove_file(&path);
    let mut doc = project();
    let address = path.display().to_string();
    let to = json!({ "format": "gpkg", "path": address, "name": "ekle" });
    added_in_its_system(&mut doc, &address, &to, "ekle");
    kentos_data::registry().forget(&path.display().to_string());
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn rows_added_to_a_postgis_table_fit_its_column() {
    let Some(address) = std::env::var("KENTOS_DATA_PG")
        .ok()
        .filter(|a| !a.is_empty())
    else {
        eprintln!("KENTOS_DATA_PG yok: PostGIS tablosuna eklemenin sütuna uyması atlandı");
        return;
    };
    kentos_data_postgis::register();
    let source = kentos_data_postgis::PostGis.open(&address).expect("open");
    let id = std::process::id();
    // Its own names: the other PostGIS tests of this binary run beside it under the same process id.
    let name = |what: &str| format!("kentos_ekle_{what}_{id}");
    let table = |what: &str| format!("public.{}", name(what));
    let to = |what: &str| json!({ "format": "postgis", "address": address, "schema": "public", "name": name(what) });
    let mut doc = project();

    // Another system: moved into it.
    added_in_its_system(&mut doc, &address, &to("sistem"), &table("sistem"));

    // A line is no row of a point column: left out, nothing to write.
    match export(
        &mut doc,
        json!({ "layer": "rotalar", "existing": "append", "m": false, "z": true })
            .merged(&to("sistem")),
    ) {
        CommandResult::Failed { error } => {
            assert_eq!(error.code, "nothing_to_export");
            assert!(
                error
                    .message
                    .contains("LINESTRING geometrisi nokta tutan bir sütuna yazılmaz"),
                "{}",
                error.message
            );
        }
        other => panic!("written: {other:?}"),
    }

    // M neither made up nor dropped: a line without M is not added to a measured table, nor a measured one to a table
    // without M.
    let measured = done(export(
        &mut doc,
        json!({ "layer": "rotalar" }).merged(&to("rota")),
    ));
    assert_eq!(measured.geometry.as_deref(), Some("LINESTRING M"));
    let plain = done(export(
        &mut doc,
        json!({ "layer": "olcusuz" }).merged(&to("duz")),
    ));
    assert_eq!(plain.geometry.as_deref(), Some("LINESTRING"));
    for (layer, what, why) in [
        ("olcusuz", "rota", "nesnenin ölçüsü (M) yok"),
        ("rotalar", "duz", "nesnenin ölçüleri (M) var"),
    ] {
        match export(
            &mut doc,
            json!({ "layer": layer, "existing": "append" }).merged(&to(what)),
        ) {
            CommandResult::Failed { error } => {
                assert_eq!(error.code, "nothing_to_export");
                assert!(error.message.contains(why), "{}", error.message);
            }
            other => panic!("{layer} written into {what}: {other:?}"),
        }
    }

    // The layer added reads the table's column's name.
    let sekil = json!({ "options": { "geometryColumn": "sekil" } });
    done(export(
        &mut doc,
        json!({ "layer": "olcusuz" })
            .merged(&to("sekil"))
            .merged(&sekil),
    ));
    let added = done(export(
        &mut doc,
        json!({ "layer": "olcusuz", "existing": "append", "addToMap": true }).merged(&to("sekil")),
    ));
    let id = added.layer.expect("the layer added");
    let column = doc
        .layers()
        .get(&id)
        .and_then(|n| n.data.as_ref())
        .and_then(|d| d.geometry.as_ref())
        .map(|g| g.column.clone());
    assert_eq!(column.as_deref(), Some("sekil"));

    let mut tx = source.begin().expect("begin");
    for what in ["sistem", "rota", "duz", "sekil"] {
        tx.drop_table(&table(what)).expect("drop");
    }
    tx.commit().expect("commit");
}
