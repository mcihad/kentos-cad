//! The headless host end to end (docs/adr/0130; TODOS.md §14 acceptance):
//! a new project, a closed area, its measures, a layer change, a save and a
//! reading back; a group taken back whole; the commands it runs, refuses
//! and lists.

use std::path::PathBuf;

use kentos_commands::{DrawingFont, Workspace};
use kentos_headless::{NewDrawing, Op, Session, catalog};
use serde_json::{Value, json};

// The tests by topic (plan/bakim.md BK-40).
#[path = "headless/commands.rs"]
mod commands;
#[path = "headless/exchange.rs"]
mod exchange;
#[path = "headless/file_work.rs"]
mod file_work;

#[path = "headless/agent_tools.rs"]
mod agent_tools;
#[path = "headless/block_families.rs"]
mod block_families;
#[path = "headless/coverage.rs"]
mod coverage;
#[path = "headless/dwg.rs"]
mod dwg;
#[path = "headless/pens.rs"]
mod pens;
#[path = "headless/processing_doors.rs"]
mod processing_doors;
#[path = "headless/processing_model.rs"]
mod processing_model;
#[path = "headless/scales.rs"]
mod scales;

#[path = "headless/cad_open.rs"]
mod cad_open;

#[path = "headless/walls_rectangle.rs"]
mod walls_rectangle;
// Tadilat durumu in a DXF (docs/adr/8039 §4).
#[path = "headless/renovation_dxf.rs"]
mod renovation_dxf;

#[path = "headless/design_options.rs"]
mod design_options;
#[path = "headless/dimension_set_exports.rs"]
mod dimension_set_exports;
#[path = "headless/flat_modules.rs"]
mod flat_modules;
#[path = "headless/room_modules.rs"]
mod room_modules;
#[path = "headless/storey_modules.rs"]
mod storey_modules;

#[path = "headless/arc_pockets.rs"]
mod arc_pockets;
#[path = "headless/multi_slide.rs"]
mod multi_slide;
#[path = "headless/special_doors.rs"]
mod special_doors;

#[path = "headless/atlas_cases.rs"]
mod atlas_cases;

#[path = "headless/maplibre.rs"]
mod maplibre;

#[path = "headless/own_file.rs"]
mod own_file;

#[path = "headless/exchange_set.rs"]
mod exchange_set;
#[path = "headless/package_cases.rs"]
mod package_cases;
#[path = "headless/package_exchange.rs"]
mod package_exchange;
#[path = "headless/package_resources.rs"]
mod package_resources;

#[path = "headless/recover_cases.rs"]
mod recover_cases;
#[path = "headless/xref_network.rs"]
mod xref_network;

#[path = "headless/geoparquet.rs"]
mod geoparquet;

#[path = "headless/field_kinds.rs"]
mod field_kinds;

#[path = "headless/datasets.rs"]
mod datasets;

#[path = "headless/style_labels.rs"]
mod style_labels;

#[path = "headless/time_exports.rs"]
mod time_exports;

#[path = "headless/block_library.rs"]
mod block_library;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kentos-headless-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a temporary directory");
    dir
}

fn new_drawing() -> Session {
    drawing_of(Workspace::Gis)
}

/// A drawing layer added to draw on: a new CBS project holds its Açıklama alone (docs/adr/9302), on which no
/// geometry is written.
fn drawing_layer(s: &mut Session) -> String {
    let answer = s
        .call(json!({ "command": "cad.layers.edit", "input": { "operation": "add" } }))
        .expect("adds");
    assert_eq!(answer["status"], "completed", "{answer}");
    answer["output"]["layer"]
        .as_str()
        .expect("its id")
        .to_owned()
}

fn drawing_of(workspace: Workspace) -> Session {
    Session::new(&NewDrawing {
        name: "Ada 101".into(),
        srid: 5256,
        plot_scale: 1000.0,
        workspace,
        drawing_font: DrawingFont::Barlow,
        province: None,
        drawing_unit: None,
        annotation: None,
        cad_work: None,
        heights: None,
    })
    .expect("a new project")
}

fn square(layer: &str) -> Value {
    json!({
        "layerId": layer,
        "pts": [
            {"x": 423500.0, "y": 4512300.0},
            {"x": 423520.0, "y": 4512300.0},
            {"x": 423520.0, "y": 4512312.5},
            {"x": 423500.0, "y": 4512312.5}
        ]
    })
}

fn created(answer: &Value) -> String {
    assert_eq!(answer["status"], "completed", "{answer}");
    answer["output"]["uid"].as_str().expect("its id").to_owned()
}

fn first_layer_other_than(nodes: &Value, not: &str) -> Option<String> {
    for n in nodes.as_array()? {
        if n["type"] == "layer" && n["id"] != not && n["locked"] != true {
            return n["id"].as_str().map(str::to_owned);
        }
        if let Some(found) = first_layer_other_than(&n["children"], not) {
            return Some(found);
        }
    }
    None
}

// ── The protocol (docs/adr/0253) ────────────────────────────────────────

/// Every object of the drawing as the wire carries it, by persistent id, without its slot.
fn objects_by_uid(s: &Session) -> std::collections::BTreeMap<String, Value> {
    let page = s
        .entities(None, None, None, None, Some(10_000))
        .expect("a page");
    let page = serde_json::to_value(&page).expect("JSON");
    let mut out = std::collections::BTreeMap::new();
    for item in page["items"].as_array().expect("items") {
        let mut e = item.clone();
        let uid = e["uid"].as_str().expect("a uid").to_owned();
        if let Some(o) = e.as_object_mut() {
            o.remove("id");
            if let Some(entity) = o.get_mut("entity").and_then(Value::as_object_mut) {
                entity.remove("id");
            }
        }
        out.insert(uid, e);
    }
    out
}

/// A room's architectural objects as `arch_dxf_goes_round` writes them: grids and a column where they cross, four
/// walls, a door, the space they close, a tag on the door, a section mark, a stair, a ramp and a balcony slab with its
/// railing on its free sides (docs/adr/0722 §6).
fn arch_room() -> Session {
    let mut s = Session::new(&NewDrawing {
        name: "Mimari DXF".into(),
        srid: 0,
        plot_scale: 50.0,
        workspace: Workspace::Cad,
        drawing_font: DrawingFont::Barlow,
        province: None,
        drawing_unit: None,
        annotation: None,
        cad_work: None,
        heights: None,
    })
    .expect("a new project");
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    let mut call = |command: &str, input: Value| -> Value {
        let answer = s
            .call(json!({ "command": command, "input": input }))
            .expect("answers");
        assert_eq!(answer["status"], "completed", "{command}: {answer}");
        answer["output"].clone()
    };
    let p = |x: f64, y: f64| json!({ "x": x, "y": y });
    let grids = call(
        "cad.grids.create",
        json!({ "layerId": layer, "grids": [
        { "label": "A", "pts": [p(0.0, -1.5), p(0.0, 5.5)] },
        { "label": "1", "pts": [p(-1.5, 0.0), p(7.5, 0.0)] } ] }),
    );
    let g: Vec<String> = grids["uids"]
        .as_array()
        .expect("ids")
        .iter()
        .map(|u| u.as_str().expect("an id").to_owned())
        .collect();
    call(
        "cad.columns.create",
        json!({ "layerId": layer, "crossings": { "grids": g, "width": 0.3, "depth": 0.3 } }),
    );
    let walls = call(
        "cad.walls.create",
        json!({ "layerId": layer, "walls": [
        { "pts": [p(0.0, 0.0), p(6.0, 0.0), p(6.0, 4.0), p(0.0, 4.0)], "closed": true, "width": 0.2 } ] }),
    );
    let wall = walls["uids"][0].as_str().expect("a wall").to_owned();
    let door = call(
        "cad.openings.create",
        json!({ "layerId": layer, "openings": [
        { "host": wall, "at": 2.0, "type": "Kapı 90", "number": "K1" } ] }),
    );
    let door = door["uids"][0].as_str().expect("a door").to_owned();
    call(
        "cad.spaces.create",
        json!({ "layerId": layer, "spaces": [
        { "seed": p(3.0, 2.0), "number": "Z-01", "name": "Salon" } ] }),
    );
    call(
        "cad.tags.create",
        json!({ "layerId": layer, "tags": [{ "of": door }] }),
    );
    call(
        "cad.viewmarks.create",
        json!({ "layerId": layer, "marks": [
        { "form": "section", "mark": "A", "points": [p(-1.0, 2.0), p(7.0, 2.0)] } ] }),
    );
    call(
        "cad.stairs.create",
        json!({ "layerId": layer, "stairs": [
        { "pts": [p(1.0, 1.0), p(4.0, 1.0)], "width": 1.0, "risers": 10, "riserHeight": 0.17, "tread": 0.28 } ] }),
    );
    call(
        "cad.ramps.create",
        json!({ "layerId": layer, "ramps": [
        { "pts": [p(8.0, 0.0), p(14.0, 0.0)], "width": 1.5, "rise": 0.3, "slope": 5.0 } ] }),
    );
    call(
        "cad.slabs.create",
        json!({ "layerId": layer, "slabs": [
        { "parts": [{ "outer": { "pts": [p(1.0, 4.1), p(5.0, 4.1), p(5.0, 5.6), p(1.0, 5.6)] } }],
          "role": "balcony", "edge": { "kind": "railing" }, "material": "Betonarme" } ] }),
    );
    s
}

fn arch_kind(e: &kentos_commands::Entity) -> bool {
    use kentos_commands::Entity as E;
    matches!(
        e,
        E::Wall(_)
            | E::Opening(_)
            | E::Space(_)
            | E::Slab(_)
            | E::Grid(_)
            | E::Column(_)
            | E::Stair(_)
            | E::Ramp(_)
            | E::Tag(_)
            | E::ViewMark(_)
    )
}

/// The drawing the Shapefile tests write: another GIS program's GeoPackage taken in, a polygon on the point layer (it
/// splits into two/// Shapefiles), a circle on the road layer, two long Turkish attributes that cut to one name, a text (left out).
fn shapefile_drawing() -> Session {
    let src = format!(
        "{}/../../../fixtures/geopackage/v1/qgis.gpkg",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut s = new_drawing();
    let took = s
        .call(json!({ "command": "file.import.gpkg", "input": { "path": src } }))
        .expect("answers");
    assert_eq!(took["status"], "completed", "{took}");
    let layer = |name: &str| -> String {
        took["output"]["layers"]
            .as_array()
            .and_then(|ls| ls.iter().find(|l| l["name"] == name))
            .and_then(|l| l["id"].as_str())
            .unwrap_or_else(|| panic!("{name} katmanı yok: {took}"))
            .to_owned()
    };
    let (nokta, yol, parsel) = (layer("nokta"), layer("yol"), layer("parsel"));
    // The points' table types its layer a point layer (docs/adr/1074): made Karışık first, as an author would, to hold
    // the area the export splits into its own set.
    let mixed = s
        .call(json!({ "command": "cad.layers.edit", "input": { "operation": "geometry", "layer": nokta, "geometry": "mixed" } }))
        .expect("answers");
    assert_eq!(mixed["status"], "completed", "{mixed}");
    let poly = s
        .call(json!({ "command": "cad.polygon.create", "input": { "layerId": nokta,
            "pts": [{ "x": 487400.0, "y": 4420000.0 }, { "x": 487410.0, "y": 4420000.0 }, { "x": 487410.0, "y": 4420010.0 }],
            "attrs": { "ad": "üçgen", "Mülkiyet Durumu": "hisseli", "mülkiyet durumu tarihi": "2026-10-19" } } }))
        .expect("answers");
    assert_eq!(poly["status"], "completed", "{poly}");
    let circle = s
        .call(
            json!({ "command": "cad.circle.create", "input": { "layerId": yol,
            "c": { "x": 487500.0, "y": 4420000.0 }, "r": 25.0 } }),
        )
        .expect("answers");
    assert_eq!(circle["status"], "completed", "{circle}");
    let text = s
        .call(json!({ "command": "cad.entities.create", "input": { "layerId": parsel, "objects": [
            { "geometry": { "kind": "text", "p": { "x": 487005.0, "y": 4420005.0 }, "text": "101/5", "height": 2.0, "rotation": 0 } } ] } }))
        .expect("answers");
    assert_eq!(text["status"], "completed", "{text}");
    s
}

fn gml_fixture(name: &str) -> String {
    format!(
        "{}/../../../fixtures/gml/v1/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn wgs_drawing() -> Session {
    Session::new(&NewDrawing {
        name: "WGS".into(),
        srid: 4326,
        plot_scale: 1000.0,
        workspace: Workspace::Gis,
        drawing_font: DrawingFont::Barlow,
        province: None,
        drawing_unit: None,
        annotation: None,
        cad_work: None,
        heights: None,
    })
    .expect("a project")
}

fn gis_fixture(name: &str) -> String {
    format!(
        "{}/../../../fixtures/gis-import/v1/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

#[path = "headless/sheet_transactions.rs"]
mod sheet_transactions;

// The plot tests' reader of DXF and PDF files, shared by the sheet tests below.
#[path = "../../plot/tests/support/files.rs"]
mod files;

#[path = "headless/sheet_publish.rs"]
mod sheet_publish;

#[path = "headless/sheet_sets.rs"]
mod sheet_sets;

#[path = "headless/sheet_delivery.rs"]
mod sheet_delivery;

#[path = "headless/sheet_update.rs"]
mod sheet_update;

#[path = "headless/sheet_preflight.rs"]
mod sheet_preflight;

#[path = "headless/sheet_snapshot.rs"]
mod sheet_snapshot;

#[path = "headless/flat_timing.rs"]
mod flat_timing;

#[path = "headless/flat_pieces.rs"]
mod flat_pieces;

#[path = "headless/bim_package.rs"]
mod bim_package;
#[path = "headless/package_review.rs"]
mod package_review;

#[path = "headless/regulation_dates.rs"]
mod regulation_dates;

#[path = "headless/ifc_timing.rs"]
mod ifc_timing;

#[path = "headless/save_crash.rs"]
mod save_crash;

#[path = "headless/gpkg_export_crash.rs"]
mod gpkg_export_crash;

#[path = "headless/gpkg_write_into.rs"]
mod gpkg_write_into;

#[path = "headless/kcdb_file.rs"]
mod kcdb_file;
