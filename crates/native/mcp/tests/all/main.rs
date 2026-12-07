//! The MCP server's tests as one program (docs/adr/9400 §5): each file of this folder is a module of it, so the
//! host is linked once. A new test file is declared here.
//!
//! Three tests stay programs of their own beside this folder (`package_grids.rs`, `package_grids_found.rs`,
//! `gnss_sessions.rs`): each sets `KENTOS_GRID_DIR` for its whole process.

use kentos_mcp::{MODERN, Server};
use serde_json::{Value, json};

/// What every test's request says of its client: the protocol version, a test client, no capabilities.
pub(crate) fn meta() -> Value {
    json!({"io.modelcontextprotocol/protocolVersion":MODERN,
        "io.modelcontextprotocol/clientInfo":{"name":"kentos-mcp-test","version":"1"},
        "io.modelcontextprotocol/clientCapabilities":{}})
}

/// A tool called as a test client calls it: the JSON-RPC result as it comes.
pub(crate) fn call(server: &mut Server, name: &str, args: Value) -> Value {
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

/// A drawing layer added to `drawing` to draw on: a new CBS project holds its Açıklama alone (docs/adr/9302), on
/// which no geometry is written.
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
mod approx_arc;
mod arc_chord_mismatch;
mod arch_audit_exceptions;
mod asbuilt_monitoring;
mod asbuilt_nearest;
mod asbuilt_package;
mod asbuilt_package_design;
mod asbuilt_package_surface;
mod asbuilt_review;
mod asbuilt_series;
mod asbuilt_trend;
mod atlas_look;
mod atlas_page_sources;
mod atlas_update;
mod atlas_update_pdf;
mod auxiliary_contour_pattern;
mod axis_sections;
mod bim_package;
mod catalog_carry;
mod cloud_place;
mod cloud_transform;
mod cloud_transform_axis;
mod cloud_transform_history;
mod cloud_transform_undo;
mod compare_material_zones;
mod compare_sections;
mod crs_area_polygons_measured_k;
mod crs_factors_heights;
mod crs_point_notes;
mod cutfill_depths;
mod cutfill_labels;
mod dimension_levels;
mod dimension_sets;
mod drape_from_surface;
mod drape_relative_range;
mod drawing_inspect;
mod drawing_provenance;
mod dxf_defined_attribute_names;
mod dxf_extra_attributes;
mod exchange_parts;
mod gnss_robust;
mod gpkg_open;
mod grade_peak;
mod impact_links;
mod impact_near;
mod independent_baselines;
mod jobs;
mod known_place_tolerance;
mod known_places;
mod known_velocity;
mod large_gnss_network;
mod layer_reproject_preview;
mod leapfrog_operation_area;
mod map_bond;
mod map_survey_scope;
mod map_work_approved_shape;
mod map_work_changes;
mod map_work_limit_suggest;
mod map_work_profile_shift;
mod map_work_restore;
mod map_work_stamps;
mod mcp;
mod network_confidence_region;
mod network_ellipses;
mod network_height_bars;
mod network_label_places;
mod new_zs;
mod office_standard;
mod opening_array;
mod opening_placement;
mod orthophoto_network;
mod orthophoto_seam;
mod orthophoto_seam_polygons;
mod orthophoto_seamlines;
mod package_exchange;
mod parcel_arc_corners;
mod parcel_drafts;
mod parcel_register;
mod parcels_table;
mod permit_set;
mod pipe_clearance;
mod pipe_profile_live;
mod pipe_profile_walls;
mod pipe_rules;
mod pipe_walls;
mod pointcloud_network;
mod profile_crossings;
mod profiles_compare;
mod profiles_names;
mod project_graph;
mod raise_by_reference;
mod readjustment_scope;
mod reapply_recorded_decisions;
mod rebuild_equivalence;
mod recipe_layer_fields;
mod recipe_layer_groups;
mod recipe_layer_look;
mod recipe_layer_rules;
mod recipe_layers;
mod recipe_produce;
mod reconcile_arcs;
mod reconcile_areas;
mod reconcile_field_rules;
mod reconcile_review_notes;
mod regional_rebuild;
mod register_rejections;
mod register_weights;
mod road_alignments;
mod road_profiles;
mod road_routes;
mod road_sections;
mod road_structures;
mod road_terrains;
mod room_choices;
mod scenario_infrastructure;
mod scenario_links;
mod scenario_network_record;
mod scenario_reach;
mod scenario_slope;
mod scenario_slope_classes_aspect;
mod section_check;
mod separation_labels;
mod separation_number_clear;
mod separation_number_fit;
mod separation_number_leader;
mod separation_sheet;
mod separation_sheets;
mod shared_edge_junction;
mod sheet_contour_drawing;
mod sheet_spot_heights;
mod sheet_survey_quality;
mod source_relations;
mod space_levels;
mod space_number_check;
mod spaces_discover;
mod spaces_number;
mod stockpile_triangulated;
mod stockpile_volume;
mod subdivision_splits_neighbour;
mod surface_paste;
mod survey_epoch;
mod survey_similarity;
mod symbols;
mod tag_net_area;
mod tag_refresh;
mod topology_errors;
mod topology_inner;
mod topology_object_findings;
mod traverse_heights;
mod traverse_reciprocal;
mod vertex_delete_inner;
mod vertex_join_arcs;
mod wall_contours;
mod zoning_draft;
mod zoning_errors;
mod zoning_regions;
mod zoning_road_parcel;
mod zoning_road_width;
mod zoning_symbol_geopackage;
mod zoning_symbols;
