//! The MCP server's tests as one program (docs/adr/9400 §5): each file of this folder is a module of it, so the
//! host is linked once. A new test file is declared here.
//!
//! Two tests stay programs of their own beside this folder (`package_grids.rs`, `package_grids_found.rs`): each sets
//! `KENTOS_GRID_DIR` for its whole process.

use kentos_mcp::{MODERN, Server};
use serde_json::{Value, json};

/// What every test's request says of its client: the protocol version, a test client, no capabilities.
pub(crate) fn meta() -> Value {
    json!({"io.modelcontextprotocol/protocolVersion":MODERN,
        "io.modelcontextprotocol/clientInfo":{"name":"kentos-mcp-test","version":"1"},
        "io.modelcontextprotocol/clientCapabilities":{}})
}

#[path = "../../../headless/tests/support/drawing_file.rs"]
pub(crate) mod drawing_file;

pub(crate) use drawing_file::with_files;

/// A tool called as a test client calls it: the JSON-RPC result as it comes.
pub(crate) fn call(server: &mut Server, name: &str, args: Value) -> Value {
    let args = with_files(args);
    server
        .handle(
            &json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{
            "name":name,"arguments":args,"_meta":meta()}}),
        )
        .unwrap()["result"]
        .clone()
}

/// A list of points' Zs as the contract writes them (docs/adr/9407 decision 16): each point's `z`, null for one
/// without; null when no point of the list has a `z`.
pub(crate) fn zs_of(points: &Value) -> Value {
    match points.as_array() {
        Some(pts) if pts.iter().any(|p| p.get("z").is_some()) => Value::Array(
            pts.iter()
                .map(|p| p.get("z").cloned().unwrap_or(Value::Null))
                .collect(),
        ),
        _ => Value::Null,
    }
}

/// A drawing layer added to `drawing` to draw on.
pub(crate) fn drawing_layer(server: &mut Server, drawing: &str) -> String {
    let added = call(
        server,
        "cad.layers.edit",
        json!({ "drawing": drawing, "operation": "add" }),
    );
    assert_eq!(added["isError"], false, "{added}");
    added["structuredContent"]["output"]["layer"]
        .as_str()
        .expect("its id")
        .to_owned()
}

/// [`call`] whose result must be complete (not a task the server keeps).
pub(crate) fn called(server: &mut Server, name: &str, args: Value) -> Value {
    let result = call(server, name, args);
    assert_eq!(result["resultType"], "complete", "{result}");
    result
}

mod acceptance;
mod acceptance_detail;
mod acceptance_flat;
mod active_level;
mod agent_veil;
mod arch_audit_exceptions;
mod bim_package;
mod cad_save;
mod crs_area_polygons_measured_k;
mod crs_point_notes;
mod dimension_levels;
mod dimension_sets;
mod drawing_inspect;
mod dxf_defined_attribute_names;
mod dxf_extra_attributes;
mod exchange_parts;
mod grade_peak;
mod map_bond;
mod mcp;
mod new_zs;
mod office_standard;
mod opening_array;
mod opening_placement;
mod package_exchange;
mod permit_set;
mod raise_by_reference;
mod room_choices;
mod space_levels;
mod space_number_check;
mod spaces_discover;
mod spaces_number;
mod symbols;
mod tag_net_area;
mod tag_refresh;
mod vertex_join_arcs;
mod wall_contours;
