//! The interaction crate's integration tests as one binary: every module is a test
//! file of its own, the ones run alone (by `--test`) beside this folder.
//! One binary links once where each file was linked on its own.

mod adjoin;
mod aids;
mod annotative;
mod architecture_settings;
mod area;
mod area_cut;
mod arrange;
mod array_path;
mod audit;
mod beam_tool;
mod block_library;
mod blocks;
mod cad_axes_names;
mod clipboard;
mod color_legend;
mod colour;
mod common;
mod constraint_marks;
mod constructing;
mod coordinate_z;
mod corner_preview;
mod covering_tool;
mod curtain_wall_tool;
mod curve_methods;
mod data_search;
mod dimension;
mod dimension_chains;
mod dimension_marks;
mod dimension_values;
mod draw_z;
mod draw_z_shapes;
mod drawing;
mod drawing_unit;
mod edits;
mod elevating;
mod elevation_grips;
mod explode_density;
mod feature_export;
mod fencing;
mod find_replace;
mod footing_tools;
mod gnss;
mod grip_modes;
mod grips;
mod ground_tool;
mod hatch;
mod join_chain;
mod junctions;
mod labels_to_text;
mod leaders;
mod level_view;
mod line;
mod line_weight;
mod locks;
mod mass_tool;
mod measure;
mod member_tools;
mod methods;
mod mirror_texts;
mod modify;
mod multipart;
mod navigate;
mod nurbs;
mod offset_bounded;
mod opening_distance;
mod opening_placement;
mod overhead_slab;
mod overlap;
mod param_grips;
mod phase_cuts;
mod photos;
mod pick_objects;
mod polygon;
mod polygonize;
mod polyline;
mod profile_tools;
mod program_options;
mod query;
mod quick_dimension;
mod railing_tool;
mod records;
mod reshaping;
mod roof_part_tool;
mod roof_tool;
mod segments;
mod select;
mod select_query;
mod shapes;
mod snap_extras;
mod snap_reference;
mod sources;
mod splitting;
mod sun_shadow;
mod survey_points;
mod symbol_place;
mod symbols;
mod tag_grips;
mod tag_settings;
mod templates;
mod temporary_refs;
mod text;
mod text_file;
mod time_version;
mod tool_layers;
mod topology;
mod topology_edit;
mod trace_draw;
mod trace_z;
mod transform_rules;
mod transparent;
mod typed_options;
mod typed_units;
mod vertex_points;
mod view_twist;
mod wall_chain_escape;
mod wall_dimensions;
mod wall_display;
mod wall_rectangle;
mod wall_restyle;
mod wipeouts;
mod zoning_sign;

mod opening_array;

mod plan_recognize;
mod plan_roads;
mod plan_uses;

mod space_columns;
mod space_discover;
mod space_levels;
mod space_separators;
mod space_sources;
mod wall_contours;

mod active_level;
mod casework;
mod column_distance;
mod grid_system;
mod interior_dims;
mod opening_after_place;
mod opening_numbers;
mod opening_special;
mod partition_arc;
mod partition_side;
mod prompt_settings;
mod recesses;
mod setting_choices;
mod space_number;
mod space_void;
mod spiral_stair;
mod stair_above;
mod stair_design;
mod tagged_spaces;
mod wall_distance;

#[test]
fn every_builtin_tool_can_leave_its_initial_stage_without_writing_a_draft() {
    for &id in kentos_interaction::Session::tools() {
        let mut b = common::Bench::new(id);
        let before = b.doc.to_snapshot_v2();
        if b.session.is_running() {
            assert!(
                !b.session.prompt().step.is_empty(),
                "{id}: a visible instruction"
            );
        }
        for _ in 0..8 {
            if !b.session.is_running() {
                break;
            }
            if !b.run(|s, cx| s.cancel(cx)) {
                b.session.exit();
            }
        }
        assert!(!b.session.is_running(), "{id}: Esc must have a way out");
        assert_eq!(
            b.doc.to_snapshot_v2(),
            before,
            "{id}: cancellation must not write"
        );
    }
}

mod ellipse_constraints;

mod insert_constraints;
mod nurbs_constraints;

mod arc_edge_constraints;

mod station_measure_tail;
mod wall_shift_arc;
