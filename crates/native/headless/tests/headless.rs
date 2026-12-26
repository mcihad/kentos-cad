//! The headless host end to end (docs/adr/0130):
//! a new project, a closed area, its measures, a layer change, a save and a
//! reading back; a group taken back whole; the commands it runs, refuses
//! and lists.

use std::path::PathBuf;

use kentos_commands::DrawingFont;
use kentos_headless::{NewDrawing, Op, Session, catalog};
use serde_json::{Value, json};

#[path = "support/drawing_file.rs"]
mod drawing_file;

/// The drawing at `path` opened, a shared sample as the DXF it is written to (support/drawing_file.rs).
fn open(path: &std::path::Path) -> Result<Session, kentos_headless::HeadlessError> {
    Session::open(&drawing_file::drawing_file(path))
}

// The tests by topic.
#[path = "headless/commands.rs"]
mod commands;
#[path = "headless/exchange.rs"]
mod exchange;
#[path = "headless/file_work.rs"]
mod file_work;

#[path = "headless/agent_draw.rs"]
mod agent_draw;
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
#[path = "headless/scales.rs"]
mod scales;

#[path = "headless/cad_keep.rs"]
mod cad_keep;
#[path = "headless/cad_keep_dynamic.rs"]
mod cad_keep_dynamic;
#[path = "headless/cad_keep_groups.rs"]
mod cad_keep_groups;
#[path = "headless/cad_open.rs"]
mod cad_open;
#[path = "headless/cad_save.rs"]
mod cad_save;
// The layer table in the file itself (docs/adr/9507).
#[path = "headless/layer_table.rs"]
mod layer_table;
#[path = "headless/viewport_layers.rs"]
mod viewport_layers;
// Native pictures, masks and clippings (docs/adr/9503).
#[path = "headless/cad_native.rs"]
mod cad_native;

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

#[path = "headless/own_file.rs"]
mod own_file;

#[path = "headless/exchange_set.rs"]
mod exchange_set;
#[path = "headless/package_exchange.rs"]
mod package_exchange;
#[path = "headless/package_leave.rs"]
mod package_leave;
#[path = "headless/package_resources.rs"]
mod package_resources;

#[path = "headless/xref_network.rs"]
mod xref_network;

#[path = "headless/block_library.rs"]
mod block_library;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kentos-headless-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a temporary directory");
    dir
}

/// A layer added to draw on.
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

fn new_drawing() -> Session {
    Session::new(&NewDrawing {
        name: "Ada 101".into(),
        srid: 5256,
        plot_scale: 1000.0,
        drawing_font: DrawingFont::Barlow,
        drawing_unit: None,
        building: false,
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

/// A room's architectural objects as `arch_dxf_goes_round` writes them: grids and a column where they cross, four
/// walls, a door, the space they close, a tag on the door, a section mark, a stair, a ramp and a balcony slab with its
/// railing on its free sides (docs/adr/0722 §6).
fn arch_room() -> Session {
    let mut s = Session::new(&NewDrawing {
        name: "Mimari DXF".into(),
        srid: 0,
        plot_scale: 50.0,
        drawing_font: DrawingFont::Barlow,
        drawing_unit: None,
        building: false,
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
