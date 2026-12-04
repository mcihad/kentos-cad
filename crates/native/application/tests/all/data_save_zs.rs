//! A data layer's save on PostGIS keeps its rows' Zs as their column takes them (docs/adr/9407 decision 28; on a
//! GeoPackage the shared cases of `cad.layers.session` say the same): a row of a column with Z taken, moved and saved is
//! read again with its Zs; an area without Zs drawn on that layer is refused and waits, and is written once Kot ver gives
//! it Zs; an area with Zs drawn on a layer whose column takes none is refused. Runs when `KENTOS_DATA_PG` names a
//! database (`postgresql://user@host:port/db`, its password in `PGPASSWORD`).

use kentos_commands::{
    CommandResult, LayerDataOperation, LayersData, LayersSession, LayersSessionDone, SessionAction,
    Workspace,
};
use kentos_data::{
    Cancel, Coord, Curve, Driver, Field, FieldKind, Geometry, GeometryField, NewFeature, NewTable,
    Presence, Request,
};
use kentos_domain::Document;
use kentos_native_application::{ExecutionContext, data_describe};
use serde_json::{Value, json};

const ZS: [f64; 4] = [1043.25, 1043.5, 1044.0, 1043.75];
const X0: f64 = 500_000.0;
const Y0: f64 = 4_400_000.0;

/// A 20 m square `dx` east of the first, closed, with `zs` at its corners.
fn square(dx: f64, zs: Option<[f64; 4]>) -> Geometry {
    let at = |i: usize, x: f64, y: f64| Coord {
        z: zs.map(|zs| zs[i % 4]),
        ..Coord::xy(X0 + dx + x, Y0 + y)
    };
    Geometry::Polygon(vec![Curve::Line(vec![
        at(0, 0.0, 0.0),
        at(1, 20.0, 0.0),
        at(2, 20.0, 20.0),
        at(3, 0.0, 20.0),
        at(4, 0.0, 0.0),
    ])])
}

/// The square's corners as an object's points, with their Zs.
fn corners(dx: f64, zs: Option<[f64; 4]>) -> Value {
    let p = |i: usize, x: f64, y: f64| match zs {
        Some(zs) => json!({ "x": X0 + dx + x, "y": Y0 + y, "z": zs[i] }),
        None => json!({ "x": X0 + dx + x, "y": Y0 + y }),
    };
    json!([
        p(0, 0.0, 0.0),
        p(1, 20.0, 0.0),
        p(2, 20.0, 20.0),
        p(3, 0.0, 20.0)
    ])
}

/// A table of areas with an `ad` field and these rows, its column's Z `z` (one there before is replaced).
fn table(source: &dyn kentos_data::Source, name: &str, z: Presence, rows: &[Geometry]) {
    let mut tx = source.begin().expect("begin");
    tx.create_table(
        &NewTable {
            name: name.into(),
            title: None,
            description: None,
            key: "fid".into(),
            fields: vec![Field::new("ad", FieldKind::Text { max: None })],
            geometry: Some(GeometryField {
                name: "geom".into(),
                type_name: "POLYGON".into(),
                z,
                m: false,
                srid: Some(5256),
            }),
            spatial_index: true,
            system: None,
        },
        true,
    )
    .expect("table");
    let rows: Vec<NewFeature> = rows
        .iter()
        .map(|g| NewFeature {
            fid: None,
            geometry: Some(g.clone()),
            values: Vec::new(),
        })
        .collect();
    if !rows.is_empty() {
        tx.insert(name, &rows).expect("rows");
    }
    tx.commit().expect("commit");
}

/// A project in the table's system with the table as a data layer being edited; the layer's id.
fn editing(address: &str, table: &str) -> (Document, String) {
    let snapshot =
        kentos_project::new_project::new_project(&kentos_project::new_project::NewProject {
            name: "Kotlar".into(),
            srid: 5256,
            plot_scale: 1000.0,
            workspace: Workspace::Gis,
            drawing_font: kentos_commands::DrawingFont::Barlow,
            province: None,
            drawing_unit: None,
            annotation: None,
            cad_work: None,
            heights: None,
        })
        .expect("a project");
    let mut doc = Document::from_snapshot(snapshot).expect("a document");
    let d = data_describe::describe(address, table).expect("described");
    let input = LayersData {
        operation: LayerDataOperation::Add,
        layer: None,
        name: Some("Kotlar".into()),
        parent: None,
        index: None,
        data: Some(d.data.clone()),
        fields: Some(d.fields.clone()),
        expected_revision: None,
    };
    let layer = match kentos_native_application::layers_data::execute(
        &mut ExecutionContext::new(&mut doc),
        input,
    ) {
        CommandResult::Completed { output, .. } => output.layer,
        other => panic!("not added: {other:?}"),
    };
    session(&mut doc, SessionAction::Start, &layer, None).expect("started");
    (doc, layer)
}

/// `cad.layers.session` on the layer, as Python and MCP call it: its output, or the refusal's code and words.
fn session(
    doc: &mut Document,
    action: SessionAction,
    layer: &str,
    keys: Option<Vec<i64>>,
) -> Result<LayersSessionDone, (String, String)> {
    match kentos_native_application::layers_session::execute(
        &mut ExecutionContext::new(doc),
        LayersSession {
            action,
            layers: Some(vec![layer.to_owned()]),
            keys,
            force: None,
            choices: None,
        },
    ) {
        CommandResult::Completed { output, .. } => Ok(output),
        CommandResult::Failed { error } => Err((error.code, error.message)),
        other => panic!("{other:?}"),
    }
}

/// The objects' points in the drawing, in its order.
fn points(doc: &Document) -> Vec<Value> {
    doc.entities()
        .map(|e| serde_json::to_value(e).expect("an object")["pts"].clone())
        .collect()
}

/// The persistent id of the drawing's first object.
fn first_uid(doc: &Document) -> String {
    let e = doc.entities().next().expect("an object");
    doc.uid(kentos_domain::Slot(e.base().id))
        .expect("its id")
        .to_string()
}

/// The table's areas, in its keys' order.
fn rows(source: &dyn kentos_data::Source, table: &str) -> Vec<Geometry> {
    let mut out = Vec::new();
    source
        .features(table, &Request::all(), &Cancel::new(), &mut |fs| {
            out.extend(fs.into_iter().filter_map(|f| f.shape().cloned()));
            true
        })
        .expect("read");
    out
}

fn completed<T: std::fmt::Debug>(answer: CommandResult<T>) {
    assert!(
        matches!(answer, CommandResult::Completed { .. }),
        "{answer:?}"
    );
}

#[test]
fn a_postgis_layers_zs_go_back_as_its_column_takes_them() {
    let Some(address) = std::env::var("KENTOS_DATA_PG")
        .ok()
        .filter(|a| !a.is_empty())
    else {
        eprintln!("KENTOS_DATA_PG yok: PostGIS'te kaydın Z'leri atlandı");
        return;
    };
    kentos_data_postgis::register();
    let source = kentos_data_postgis::PostGis.open(&address).expect("open");
    let id = std::process::id();
    let (kotlu, duz) = (
        format!("public.kentos_kotlu_{id}"),
        format!("public.kentos_duz_{id}"),
    );
    table(
        source.as_ref(),
        &kotlu,
        Presence::Mandatory,
        &[square(0.0, Some(ZS))],
    );
    table(source.as_ref(), &duz, Presence::Prohibited, &[]);

    // A row taken with its Zs, moved, saved and taken again: its Zs as they were.
    let (mut doc, layer) = editing(&address, &kotlu);
    session(&mut doc, SessionAction::Take, &layer, Some(vec![1])).expect("taken");
    assert_eq!(points(&doc), vec![corners(0.0, Some(ZS))]);
    let input = serde_json::from_value(json!({
        "uids": [first_uid(&doc)], "transform": { "kind": "move", "dx": 5.0, "dy": 0.0 }
    }))
    .expect("an input");
    completed(kentos_native_application::transform::execute(
        &mut ExecutionContext::new(&mut doc),
        input,
    ));
    session(&mut doc, SessionAction::Save, &layer, None).expect("saved");
    assert_eq!(rows(source.as_ref(), &kotlu), vec![square(5.0, Some(ZS))]);
    session(&mut doc, SessionAction::Take, &layer, Some(vec![1])).expect("taken again");
    assert_eq!(points(&doc), vec![corners(5.0, Some(ZS))]);
    session(&mut doc, SessionAction::Rollback, &layer, None).expect("let go");

    // An area without Zs: refused, it waits; with Kot ver's Zs it is written.
    let input = serde_json::from_value(json!({
        "layerId": layer,
        "objects": [{ "geometry": { "kind": "polygon", "pts": corners(40.0, None) }, "attrs": { "ad": "Yeni" } }]
    }))
    .expect("an input");
    completed(kentos_native_application::create::execute(
        &mut ExecutionContext::new(&mut doc),
        input,
    ));
    let (code, words) = session(&mut doc, SessionAction::Save, &layer, None).expect_err("refused");
    assert_eq!(code, "data_save_failed");
    assert!(words.contains("nesnenin kotu yok"), "{words}");
    assert_eq!(points(&doc), vec![corners(40.0, None)]);
    let input = serde_json::from_value(json!({
        "operation": "elevation",
        "changes": [{ "kind": "update", "uid": first_uid(&doc),
                      "geometry": { "kind": "polygon", "pts": corners(40.0, Some(ZS)) } }]
    }))
    .expect("an input");
    completed(kentos_native_application::edit::execute(
        &mut ExecutionContext::new(&mut doc),
        input,
    ));
    session(&mut doc, SessionAction::Save, &layer, None).expect("saved");
    assert_eq!(
        rows(source.as_ref(), &kotlu),
        vec![square(5.0, Some(ZS)), square(40.0, Some(ZS))]
    );

    // An area with Zs on a layer whose column takes none: refused, nothing written.
    let (mut doc, layer) = editing(&address, &duz);
    let input = serde_json::from_value(json!({
        "layerId": layer,
        "objects": [{ "geometry": { "kind": "polygon", "pts": corners(0.0, Some(ZS)) }, "attrs": {} }]
    }))
    .expect("an input");
    completed(kentos_native_application::create::execute(
        &mut ExecutionContext::new(&mut doc),
        input,
    ));
    let (code, words) = session(&mut doc, SessionAction::Save, &layer, None).expect_err("refused");
    assert_eq!(code, "data_save_failed");
    assert!(words.contains("nesnenin kotları var"), "{words}");
    assert!(rows(source.as_ref(), &duz).is_empty());

    let mut tx = source.begin().expect("begin");
    tx.drop_table(&kotlu).expect("drop");
    tx.drop_table(&duz).expect("drop");
    tx.commit().expect("commit");
}
