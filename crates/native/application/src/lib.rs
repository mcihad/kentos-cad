//! KentOS native application: the desktop's product commands (docs/adr/0013,
//! 0022; TODOS.md CMD-04..07, §2.1 `native/application`), and later the
//! server's local ones.
//!
//! A product command is a typed, versioned operation from the catalog
//! (`kentos_commands::catalog`). This crate runs the ones marked `desktop`
//! over the native document ([`kentos_domain::Document`]); the web runs its
//! own TypeScript handlers over `CadDocument` (apps/web/src/product). Neither
//! calls the other. What holds them together is shared data:
//!
//! - the contract types (input, output, plan, [`CommandResult`]);
//! - the cases in `fixtures/commands/v1`, which both run
//!   (`tests/fixtures.rs`, `apps/web/src/product/fixtures.test.ts`).
//!
//! Every command has the same flow (CMD-04): `validate` and `plan` write
//! nothing (not the document, its revision, dirty flag or history); `execute`
//! checks again, refuses with `conflict` when the input's expected revision is
//! not the document's, and writes one undo step through the document's own
//! edits. The answer is always a [`CommandResult`] (CMD-05). Whatever the
//! interface knows implicitly (the active layer, the current colour) is in the
//! input (CMD-07); a command never reads interface state.
//!
//! Every `execute` runs through [`call::recorded`] (docs/adr/0253): one step
//! of the document, all or nothing (the parts outside the undo history too),
//! its integrity kept and a journal row left. [`call::call`] is the protocol
//! the headless host, Python, MCP and agents call by (expectations, request
//! ids, plans, summaries); [`registry`] finds a command by name; [`jobs`]
//! runs one on a reading copy.
//!
//! Pure Rust, native only: no UI, GPU, database, runtime or network
//! (scripts/arch/deps.mjs).
#![forbid(unsafe_code)]
// A build without every module (docs/adr/8054 §11) leaves some of the core's helpers to the missing ones unused.
#![cfg_attr(
    not(all(
        feature = "mod-arch",
        feature = "mod-map",
        feature = "mod-gis",
        feature = "mod-road"
    )),
    allow(dead_code, unused_imports)
)]
// User input must never crash a command.
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

// The read-only viewer core's modules, under their old paths (docs/adr/8054 §8).
pub use kentos_scene_query::{
    blocks, expression_unit, geometry, geometry_store, label_texts, layer_filter, shx_text,
    style_classes, viewport_scope,
};

#[path = "gis/address_define.rs"]
pub mod address_define;
#[cfg(feature = "mod-gis")]
#[path = "gis/addresses.rs"]
pub mod addresses;
#[cfg(feature = "mod-gis")]
#[path = "gis/addresses_check.rs"]
pub mod addresses_check;
#[cfg(feature = "mod-gis")]
#[path = "gis/addresses_compare.rs"]
pub mod addresses_compare;
#[cfg(feature = "mod-gis")]
#[path = "gis/addresses_normalize.rs"]
pub mod addresses_normalize;
#[path = "core/annotation_follow.rs"]
pub mod annotation_follow;
#[path = "core/annotations_scales.rs"]
pub mod annotations_scales;
#[path = "core/arc.rs"]
pub mod arc;
#[path = "core/array.rs"]
pub mod array;
#[path = "core/array_assoc.rs"]
mod array_assoc;
#[path = "core/arrays_adopt.rs"]
pub mod arrays_adopt;
#[path = "core/arrays_edit.rs"]
pub mod arrays_edit;
#[path = "core/arrays_find/mod.rs"]
pub mod arrays_find;
#[path = "core/audit_cmd.rs"]
pub mod audit_cmd;
#[path = "core/block_params.rs"]
pub mod block_params;
#[path = "core/block_variants.rs"]
pub mod block_variants;
#[path = "core/blocks_convert/mod.rs"]
pub mod blocks_convert;
#[path = "core/blocks_define.rs"]
pub mod blocks_define;
#[path = "core/blocks_edit.rs"]
pub mod blocks_edit;
#[path = "core/blocks_find/mod.rs"]
pub mod blocks_find;
#[path = "core/blocks_freeze.rs"]
pub mod blocks_freeze;
#[path = "core/blocks_insert.rs"]
pub mod blocks_insert;
#[path = "core/blocks_library.rs"]
pub mod blocks_library;
#[path = "core/blocks_proxy.rs"]
pub mod blocks_proxy;
#[path = "core/blocks_query.rs"]
pub mod blocks_query;
#[path = "core/blocks_replace/mod.rs"]
pub mod blocks_replace;
#[path = "core/blocks_sync.rs"]
pub mod blocks_sync;
#[path = "core/break_join.rs"]
pub mod break_join;
#[path = "core/call.rs"]
pub mod call;
#[path = "core/changeset.rs"]
pub mod changeset;
#[path = "core/checks.rs"]
mod checks;
#[path = "core/circle.rs"]
pub mod circle;
#[path = "core/cleanup_cmd.rs"]
pub mod cleanup_cmd;
#[path = "core/clipboard_cmd.rs"]
pub mod clipboard_cmd;
#[path = "core/codes.rs"]
pub mod codes;
#[path = "core/constraint_copy.rs"]
pub mod constraint_copy;
#[path = "core/constraint_follow.rs"]
pub mod constraint_follow;
#[cfg(test)]
#[path = "core/constraint_jobs_tests.rs"]
mod constraint_jobs_tests;
#[path = "core/constraint_solve/mod.rs"]
pub mod constraint_solve;
#[path = "core/constraints_edit.rs"]
pub mod constraints_edit;
#[path = "core/constraints_query.rs"]
pub mod constraints_query;
#[path = "core/context.rs"]
mod context;
#[path = "core/corner.rs"]
pub mod corner;
#[path = "core/create.rs"]
pub mod create;
#[path = "core/creating.rs"]
mod creating;
#[path = "gis/csv_table.rs"]
pub mod csv_table;
#[path = "core/curves_edit_cmd.rs"]
pub mod curves_edit_cmd;
#[path = "core/delete.rs"]
pub mod delete;
#[path = "core/dimension.rs"]
mod dimension;
#[path = "core/dimension_create.rs"]
pub mod dimension_create;
#[path = "core/dimension_set_copy.rs"]
pub(crate) mod dimension_set_copy;
#[path = "core/drawing_compare/mod.rs"]
pub mod drawing_compare;
#[path = "core/drawing_inspect/mod.rs"]
pub mod drawing_inspect;
#[path = "core/drawing_repair.rs"]
pub mod drawing_repair;
#[path = "core/drawing_take.rs"]
pub mod drawing_take;
#[path = "gis/fgb_table.rs"]
pub mod fgb_table;
#[path = "gis/fields_write.rs"]
pub mod fields_write;
#[path = "core/file_digest.rs"]
pub mod file_digest;
#[path = "core/file_import_block.rs"]
pub mod file_import_block;
#[path = "core/file_import_csv.rs"]
pub mod file_import_csv;
#[path = "core/file_import_fgb.rs"]
pub mod file_import_fgb;
#[path = "core/file_import_geojson.rs"]
pub mod file_import_geojson;
#[path = "core/file_import_gis.rs"]
pub mod file_import_gis;
#[path = "core/file_import_gml.rs"]
pub mod file_import_gml;
#[path = "core/file_import_gpkg.rs"]
pub mod file_import_gpkg;
#[path = "core/file_import_kml.rs"]
pub mod file_import_kml;
#[path = "core/file_import_parquet.rs"]
pub mod file_import_parquet;
#[path = "core/file_import_pdf.rs"]
pub mod file_import_pdf;
#[path = "core/file_import_shp.rs"]
pub mod file_import_shp;
#[path = "core/file_place.rs"]
pub mod file_place;
#[path = "gis/geopackage.rs"]
pub mod geopackage;
#[cfg(feature = "mod-gis")]
#[path = "gis/gis_derivation.rs"]
pub mod gis_derivation;
#[path = "gis/gis_derive.rs"]
pub mod gis_derive;
#[cfg(feature = "mod-gis")]
#[path = "gis/gis_detach.rs"]
pub mod gis_detach;
#[path = "gis/gis_set.rs"]
pub mod gis_set;
#[cfg(feature = "mod-gis")]
#[path = "gis/gis_takeback.rs"]
pub mod gis_takeback;
#[path = "gis/gml_read.rs"]
pub mod gml_read;
#[path = "gis/gml_table.rs"]
pub mod gml_table;
#[path = "gis/gml_write.rs"]
pub mod gml_write;
#[path = "gis/gpkg_fields.rs"]
pub mod gpkg_fields;
#[path = "gis/gpkg_into.rs"]
pub mod gpkg_into;
#[path = "core/import_merge.rs"]
pub mod import_merge;
#[path = "core/layer_kind.rs"]
pub mod layer_kind;
#[path = "core/lineage.rs"]
pub mod lineage;
#[cfg(feature = "mod-gis")]
#[path = "gis/maplibre.rs"]
pub mod maplibre;
#[path = "core/marks.rs"]
pub mod marks;
#[path = "core/parameters_edit.rs"]
pub mod parameters_edit;
#[cfg(feature = "mod-gis")]
#[path = "gis/processing_batch.rs"]
pub mod processing_batch;
#[path = "gis/processing_host.rs"]
pub mod processing_host;
#[cfg(feature = "mod-gis")]
#[path = "gis/processing_run.rs"]
pub mod processing_run;
#[cfg(feature = "mod-gis")]
#[path = "gis/processing_tools.rs"]
pub mod processing_tools;
#[path = "core/provider.rs"]
pub mod provider;
#[path = "gis/qml.rs"]
pub mod qml;
#[path = "gis/shapefile.rs"]
pub mod shapefile;
#[path = "gis/sld.rs"]
pub mod sld;
#[path = "gis/source_places.rs"]
pub mod source_places;
#[path = "gis/sources/mod.rs"]
pub mod sources;
#[cfg(test)]
#[path = "core/told_tests.rs"]
mod told_tests;
#[cfg(feature = "mod-gis")]
#[path = "gis/xyz_table.rs"]
pub mod xyz_table;
// İç ölçü zinciri (docs/adr/0711).
#[path = "core/dimension_interior.rs"]
pub mod dimension_interior;
#[path = "core/dimensions_edit.rs"]
pub mod dimensions_edit;
#[path = "core/dimensions_query.rs"]
pub mod dimensions_query;
#[path = "gis/fields_edit.rs"]
pub mod fields_edit;
#[path = "core/fonts_report.rs"]
pub mod fonts_report;
#[path = "core/hatch_notes.rs"]
mod hatch_notes;
#[path = "core/hatches_edit.rs"]
pub mod hatches_edit;
#[path = "core/leaders_edit.rs"]
pub mod leaders_edit;
// The fonts folders, read once when a program starts (docs/adr/9313).
/// Veri çıkarımı (docs/adr/1030).
#[path = "core/extract.rs"]
pub mod extract;
#[path = "core/font_folders.rs"]
pub mod font_folders;
#[path = "arch/table_schedule.rs"]
pub mod table_schedule;
#[path = "core/tables_edit.rs"]
pub mod tables_edit;
#[path = "core/texts_check.rs"]
pub mod texts_check;
pub use extract::{run as extract_run, table as extract_table};
#[path = "core/dimension_sets.rs"]
pub mod dimension_sets;
#[path = "core/dimensions_reassociate.rs"]
pub mod dimensions_reassociate;
#[path = "core/texts_edit.rs"]
pub mod texts_edit;
pub use dimension_sets::{
    create as dimension_sets_create, edit as dimension_sets_edit, query as dimension_sets_query,
};
#[path = "core/divide.rs"]
pub mod divide;
#[path = "core/edge_commands.rs"]
mod edge_commands;
#[path = "core/edit.rs"]
pub mod edit;
#[path = "arch/elevation.rs"]
pub mod elevation;
#[path = "core/exchange_write.rs"]
pub mod exchange_write;
#[path = "core/explode.rs"]
pub mod explode;
#[path = "arch/info_templates.rs"]
pub mod info_templates;
#[path = "core/jobs.rs"]
pub mod jobs;
#[path = "core/labels_pin.rs"]
pub mod labels_pin;
#[path = "core/labels_report.rs"]
pub mod labels_report;
#[path = "core/lengthen.rs"]
pub mod lengthen;
#[path = "core/library_edit.rs"]
pub mod library_edit;
#[path = "core/library_refs.rs"]
pub mod library_refs;
#[path = "core/reverse.rs"]
pub mod reverse;
#[path = "core/styles_impact.rs"]
pub mod styles_impact;
pub use audit_cmd::drawing_audit;
pub use break_join::{entities_break, entities_join};
pub use cleanup_cmd::entities_cleanup;
pub use clipboard_cmd::{entities_copy, entities_paste};
pub use curves_edit_cmd::curves_edit;
pub use dimension_create::dimensions_create;
pub use dimension_interior::dimensions_interior;
pub use edge_commands::{entities_chamfer, entities_extend, entities_fillet, entities_trim};
pub use explode::entities_explode;
pub use lengthen::entities_lengthen;
pub use match_props::entities_match;
pub use region::{entities_boundary, entities_hatch};
pub use reverse::entities_reverse;
#[path = "core/adjoin_cmd.rs"]
pub mod adjoin_cmd;
#[path = "core/annotation_labels.rs"]
mod annotation_labels;
#[path = "core/annotations_write.rs"]
pub mod annotations_write;
#[path = "arch/area_rules.rs"]
mod area_rules;
#[path = "core/areas.rs"]
pub mod areas;
#[path = "arch/box_grid.rs"]
pub mod box_grid;
#[path = "core/constructions.rs"]
pub mod constructions;
#[path = "core/crs_models.rs"]
pub mod crs_models;
#[path = "core/crs_transform.rs"]
pub mod crs_transform;
#[path = "core/donut_create.rs"]
pub mod donut_create;
#[path = "core/entities_flatten.rs"]
pub mod entities_flatten;
#[path = "core/entities_order.rs"]
pub mod entities_order;
#[path = "core/entities_pick.rs"]
pub mod entities_pick;
#[path = "core/entities_relate.rs"]
pub mod entities_relate;
#[path = "core/entities_select/mod.rs"]
pub mod entities_select;
#[path = "core/entities_vertex.rs"]
pub mod entities_vertex;
#[cfg(feature = "mod-gis")]
#[path = "gis/images_clip.rs"]
pub mod images_clip;
#[path = "gis/network_ellipses.rs"]
pub mod network_ellipses;
#[path = "core/objects_derive.rs"]
pub mod objects_derive;
#[cfg(feature = "mod-map")]
#[path = "map/parcels.rs"]
pub mod parcels;
#[path = "gis/parquet_table.rs"]
pub mod parquet_table;
#[cfg(feature = "mod-gis")]
#[path = "gis/parquet_write.rs"]
pub mod parquet_write;
/// The grids a project names found beside its file (docs/adr/3580).
#[path = "map/project_grids.rs"]
pub mod project_grids;
#[cfg(feature = "mod-road")]
#[path = "road/roads_edit.rs"]
pub mod roads_edit;
#[path = "core/shape_edits.rs"]
pub mod shape_edits;
#[path = "core/shape_split.rs"]
mod shape_split;
#[path = "core/shapes.rs"]
pub mod shapes;
#[cfg(feature = "mod-map")]
#[path = "map/survey_adjust.rs"]
pub mod survey_adjust;
#[cfg(feature = "mod-map")]
#[path = "map/survey_heights.rs"]
pub mod survey_heights;
#[cfg(feature = "mod-map")]
#[path = "map/survey_points.rs"]
pub mod survey_points;
#[path = "core/text_curves.rs"]
pub mod text_curves;
#[cfg(feature = "mod-gis")]
#[path = "gis/time_version.rs"]
pub mod time_version;
/// `cad.rectangle.create` as the registry runs it ([`shapes`]).
pub mod rectangle_create {
    pub use crate::shapes::{
        execute_rectangle as execute, plan_rectangle as plan, validate_rectangle as validate,
    };
}
/// `cad.polygon.regular` as the registry runs it ([`shapes`]).
pub mod polygon_regular {
    pub use crate::shapes::{
        execute_regular as execute, plan_regular as plan, validate_regular as validate,
    };
}
/// `cad.sector.create` as the registry runs it ([`shapes`]).
pub mod sector_create {
    pub use crate::shapes::{
        execute_sector as execute, plan_sector as plan, validate_sector as validate,
    };
}
/// `cad.revcloud.create` as the registry runs it ([`shapes`]).
pub mod revcloud_create {
    pub use crate::shapes::{
        execute_revcloud as execute, plan_revcloud as plan, validate_revcloud as validate,
    };
}
#[cfg(feature = "mod-gis")]
#[path = "gis/attachments_inspect.rs"]
pub mod attachments_inspect;
#[path = "core/cad_layouts.rs"]
pub mod cad_layouts;
#[path = "core/cad_paper.rs"]
mod cad_paper;
#[path = "core/cad_source.rs"]
mod cad_source;
#[path = "core/curves_construct.rs"]
pub mod curves_construct;
#[path = "core/field_policy.rs"]
pub mod field_policy;
#[path = "gis/fields_usage.rs"]
pub mod fields_usage;
#[path = "core/file_import.rs"]
pub mod file_import;
#[path = "core/file_import_dwg.rs"]
pub mod file_import_dwg;
#[path = "map/grid_refs.rs"]
pub(crate) mod grid_refs;
#[path = "core/import_apply.rs"]
pub mod import_apply;
#[cfg(feature = "mod-gis")]
#[path = "gis/layer_classes.rs"]
pub mod layer_classes;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_compose.rs"]
pub mod layers_compose;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_contingents.rs"]
pub mod layers_contingents;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_data.rs"]
pub mod layers_data;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_edit.rs"]
pub mod layers_edit;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_filter.rs"]
pub mod layers_filter;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_find.rs"]
pub mod layers_find;
#[path = "gis/layers_indexes.rs"]
pub mod layers_indexes;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_info.rs"]
pub mod layers_info;
#[path = "gis/layers_labels.rs"]
pub mod layers_labels;
#[path = "gis/layers_renderer.rs"]
pub mod layers_renderer;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_rows.rs"]
pub mod layers_rows;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_rules.rs"]
pub mod layers_rules;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_service.rs"]
pub mod layers_service;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_session.rs"]
pub mod layers_session;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_subtypes.rs"]
pub mod layers_subtypes;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_table.rs"]
pub mod layers_table;
#[cfg(feature = "mod-gis")]
#[path = "gis/schema_describe.rs"]
pub mod schema_describe;
// A data layer's field counted by its source for İstatistik and Grafik (docs/adr/9181).
#[cfg(feature = "mod-gis")]
#[path = "gis/field_counts.rs"]
pub mod field_counts;
#[cfg(feature = "mod-gis")]
#[path = "gis/layer_export.rs"]
pub mod layer_export;
#[cfg(feature = "mod-gis")]
#[path = "gis/layer_export_kml.rs"]
mod layer_export_kml;
#[cfg(feature = "mod-gis")]
#[path = "gis/layer_export_sinks.rs"]
mod layer_export_sinks;
#[cfg(feature = "mod-gis")]
#[path = "gis/layer_export_streams.rs"]
mod layer_export_streams;
// A project kept in a GeoPackage or a PostgreSQL schema (docs/adr/9107).
#[path = "gis/project_store.rs"]
pub mod project_store;
// A table described for a data layer (docs/adr/9101 §4) and a GeoPackage opened as a project (docs/adr/9116).
#[cfg(feature = "mod-gis")]
#[path = "gis/data_describe.rs"]
pub mod data_describe;
// A data layer's box and its rows' outline as its source has them now (docs/adr/9327).
#[cfg(feature = "mod-gis")]
#[path = "gis/data_extent.rs"]
pub mod data_extent;
#[cfg(feature = "mod-gis")]
#[path = "gis/gpkg_open.rs"]
pub mod gpkg_open;
// The data layers' looks written as their tables' default styles (docs/adr/9117 §4).
#[cfg(feature = "mod-gis")]
#[path = "gis/gpkg_looks.rs"]
pub mod gpkg_looks;
// A new layer made as a new table of a data source (docs/adr/9107 §7).
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_create.rs"]
pub mod layers_create;
// A data layer's table and its fields kept together: columns added, its shape read again (docs/adr/9318).
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_columns.rs"]
pub mod layers_columns;
// A drawing layer moved into a data source (docs/adr/9107 §8).
#[cfg(feature = "mod-gis")]
#[path = "gis/data_take.rs"]
pub mod data_take;
// A table's rows drawn as texts: the data writer every build has reads it (docs/adr/9114).
#[path = "gis/data_text.rs"]
pub mod data_text;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_migrate.rs"]
pub mod layers_migrate;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_migrate_texts.rs"]
mod layers_migrate_texts;
// A save's clashes field by field (docs/adr/9148): the data writer every build has says them.
#[path = "gis/data_clash.rs"]
pub mod data_clash;
// An İfadeyle seç expression's part a data source answers itself (docs/adr/9109).
#[cfg(feature = "mod-gis")]
#[path = "gis/data_condition.rs"]
pub mod data_condition;
#[path = "gis/data_write.rs"]
pub mod data_write;
#[path = "gis/event_follow.rs"]
pub mod event_follow;
#[cfg(feature = "terrain")]
#[path = "core/file_import_landxml.rs"]
pub mod file_import_landxml;
#[path = "core/hatch_patterns_edit.rs"]
pub mod hatch_patterns_edit;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_set.rs"]
pub mod layers_set;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_states.rs"]
pub mod layers_states;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_time.rs"]
pub mod layers_time;
#[path = "gis/layers_translate.rs"]
pub mod layers_translate;
#[path = "core/line.rs"]
pub mod line;
#[path = "core/line_types_edit.rs"]
pub mod line_types_edit;
#[cfg(feature = "mod-gis")]
#[path = "gis/linearref_define.rs"]
pub mod linearref_define;
#[path = "core/match_props.rs"]
pub mod match_props;
#[cfg(feature = "mod-gis")]
#[path = "gis/network_define.rs"]
pub mod network_define;
#[cfg(feature = "terrain")]
#[path = "road/road_alignments.rs"]
pub mod road_alignments;
#[cfg(feature = "mod-road")]
#[path = "road/road_alignments_check.rs"]
pub mod road_alignments_check;
#[cfg(feature = "mod-road")]
#[path = "road/road_alignments_create.rs"]
pub mod road_alignments_create;
#[cfg(feature = "mod-road")]
#[path = "road/road_alignments_edit.rs"]
pub mod road_alignments_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_alignments_label.rs"]
pub mod road_alignments_label;
#[cfg(feature = "mod-road")]
#[path = "road/road_alignments_query.rs"]
pub mod road_alignments_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_corridor_bands.rs"]
pub mod road_corridor_bands;
#[cfg(feature = "mod-road")]
#[path = "road/road_corridors.rs"]
pub mod road_corridors;
#[cfg(feature = "mod-road")]
#[path = "road/road_corridors_daylights.rs"]
pub mod road_corridors_daylights;
#[cfg(feature = "mod-road")]
#[path = "road/road_corridors_preflight.rs"]
pub mod road_corridors_preflight;
#[cfg(feature = "mod-road")]
#[path = "road/road_corridors_protected.rs"]
pub mod road_corridors_protected;
#[cfg(feature = "mod-road")]
#[path = "road/road_corridors_water.rs"]
pub mod road_corridors_water;
#[cfg(feature = "mod-road")]
#[path = "road/road_drawings.rs"]
pub(crate) mod road_drawings;
#[cfg(feature = "mod-road")]
#[path = "road/road_earthwork_bands.rs"]
pub mod road_earthwork_bands;
#[cfg(feature = "mod-road")]
#[path = "road/road_plan_axes.rs"]
pub mod road_plan_axes;
#[cfg(feature = "mod-road")]
#[path = "road/road_profile_splits.rs"]
pub mod road_profile_splits;
#[cfg(feature = "terrain")]
#[path = "road/road_profiles.rs"]
pub mod road_profiles;
#[cfg(feature = "mod-road")]
#[path = "road/road_profiles_check.rs"]
pub mod road_profiles_check;
#[cfg(feature = "mod-road")]
#[path = "road/road_profiles_create.rs"]
pub mod road_profiles_create;
#[cfg(feature = "mod-road")]
#[path = "road/road_profiles_draw.rs"]
pub mod road_profiles_draw;
#[cfg(feature = "mod-road")]
#[path = "road/road_profiles_edit.rs"]
pub mod road_profiles_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_profiles_lengths.rs"]
pub mod road_profiles_lengths;
#[cfg(feature = "mod-road")]
#[path = "road/road_profiles_propose.rs"]
pub mod road_profiles_propose;
#[cfg(feature = "mod-road")]
#[path = "road/road_profiles_query.rs"]
pub mod road_profiles_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_profiles_sight.rs"]
pub mod road_profiles_sight;
#[cfg(feature = "mod-road")]
#[path = "road/road_project.rs"]
pub(crate) mod road_project;
#[cfg(feature = "terrain")]
#[path = "road/road_terrains.rs"]
pub mod road_terrains;
#[cfg(feature = "mod-road")]
pub use road_project::outdated_drawings;
#[cfg(feature = "mod-map")]
#[path = "map/crs_factors.rs"]
pub mod crs_factors;
#[cfg(feature = "terrain")]
#[path = "core/entities_drape.rs"]
pub mod entities_drape;
#[path = "core/entities_grade.rs"]
pub mod entities_grade;
#[path = "core/entities_raise.rs"]
pub mod entities_raise;
#[cfg(feature = "mod-map")]
#[path = "map/map_features.rs"]
pub mod map_features;
#[path = "map/map_work.rs"]
pub mod map_work;
#[cfg(feature = "mod-map")]
#[path = "map/parcel_drafts.rs"]
pub mod parcel_drafts;
#[cfg(feature = "mod-map")]
#[path = "map/parcel_register.rs"]
pub mod parcel_register;
#[cfg(feature = "mod-map")]
#[path = "map/parcels_boundaries.rs"]
pub mod parcels_boundaries;
#[cfg(feature = "mod-map")]
#[path = "map/parcels_check.rs"]
pub mod parcels_check;
#[cfg(feature = "mod-road")]
#[path = "road/road_project_edit.rs"]
pub mod road_project_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_project_graph.rs"]
pub mod road_project_graph;
#[cfg(feature = "mod-road")]
#[path = "road/road_project_produce.rs"]
pub mod road_project_produce;
#[cfg(feature = "mod-road")]
#[path = "road/road_project_query.rs"]
pub mod road_project_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_project_rebuild.rs"]
pub mod road_project_rebuild;
#[cfg(feature = "mod-road")]
#[path = "road/road_project_regional.rs"]
pub(crate) mod road_project_regional;
#[cfg(feature = "mod-road")]
#[path = "road/road_recipe_fields.rs"]
pub(crate) mod road_recipe_fields;
#[cfg(feature = "mod-map")]
#[path = "map/survey_baselines.rs"]
pub mod survey_baselines;
#[cfg(feature = "mod-gis")]
#[path = "gis/topology_clean.rs"]
pub mod topology_clean;
// Parsel alan çizelgesi and its table (docs/adr/9306).
#[cfg(feature = "mod-map")]
#[path = "map/asbuilt_check.rs"]
pub mod asbuilt_check;
#[cfg(feature = "mod-map")]
#[path = "map/asbuilt_package.rs"]
mod asbuilt_package;
#[cfg(feature = "mod-map")]
#[path = "map/asbuilt_review.rs"]
pub mod asbuilt_review;
#[cfg(feature = "mod-map")]
#[path = "map/asbuilt_series.rs"]
pub(crate) mod asbuilt_series;
#[cfg(feature = "mod-map")]
#[path = "map/field_package.rs"]
pub mod field_package;
#[path = "gis/lrs_events.rs"]
pub mod lrs_events;
#[cfg(feature = "mod-map")]
#[path = "map/map_features_reconcile.rs"]
pub mod map_features_reconcile;
#[path = "map/map_survey.rs"]
pub mod map_survey;
#[cfg(feature = "mod-map")]
#[path = "map/map_survey_edit.rs"]
pub mod map_survey_edit;
#[path = "map/map_survey_network.rs"]
pub mod map_survey_network;
#[path = "map/map_survey_places.rs"]
pub mod map_survey_places;
#[path = "map/map_survey_sessions.rs"]
pub(crate) mod map_survey_sessions;
#[cfg(feature = "mod-map")]
#[path = "map/map_work_edit.rs"]
pub mod map_work_edit;
#[path = "map/map_work_profile.rs"]
pub mod map_work_profile;
#[path = "map/map_work_restore.rs"]
pub mod map_work_restore;
#[path = "core/nurbs.rs"]
pub mod nurbs;
#[cfg(feature = "mod-arch")]
#[path = "arch/opening_distances.rs"]
pub mod opening_distances;
#[cfg(feature = "mod-arch")]
#[path = "arch/opening_placement.rs"]
pub mod opening_placement;
#[path = "arch/openings.rs"]
pub(crate) mod openings;
#[cfg(feature = "mod-arch")]
#[path = "arch/openings_create.rs"]
pub mod openings_create;
#[cfg(feature = "mod-arch")]
#[path = "arch/openings_edit.rs"]
pub mod openings_edit;
#[cfg(feature = "mod-map")]
#[path = "map/orthophoto_check.rs"]
pub mod orthophoto_check;
#[cfg(feature = "mod-map")]
#[path = "map/orthophoto_compare.rs"]
pub mod orthophoto_compare;
#[cfg(feature = "mod-map")]
#[path = "map/orthophoto_mosaic.rs"]
mod orthophoto_mosaic;
#[cfg(feature = "mod-map")]
#[path = "map/orthophoto_network.rs"]
pub mod orthophoto_network;
#[cfg(feature = "mod-map")]
#[path = "map/orthophoto_seamlines.rs"]
pub mod orthophoto_seamlines;
#[cfg(feature = "mod-map")]
#[path = "map/orthophoto_seams.rs"]
mod orthophoto_seams;
#[cfg(feature = "mod-map")]
#[path = "map/parcels_report.rs"]
pub mod parcels_report;
#[cfg(feature = "mod-map")]
#[path = "map/pipes_check.rs"]
pub mod pipes_check;
#[cfg(feature = "mod-map")]
#[path = "map/pipes_clearance.rs"]
mod pipes_clearance;
#[cfg(feature = "mod-map")]
#[path = "map/pipes_profile.rs"]
pub mod pipes_profile;
#[cfg(feature = "mod-map")]
#[path = "map/pipes_rules.rs"]
mod pipes_rules;
#[cfg(feature = "mod-map")]
#[path = "map/pointcloud_network.rs"]
pub mod pointcloud_network;
#[cfg(feature = "mod-map")]
#[path = "map/pointcloud_overlap.rs"]
pub mod pointcloud_overlap;
#[cfg(feature = "mod-map")]
#[path = "map/pointcloud_place.rs"]
pub mod pointcloud_place;
#[cfg(feature = "mod-map")]
#[path = "map/pointcloud_register.rs"]
pub mod pointcloud_register;
#[path = "core/profiles_carry.rs"]
pub mod profiles_carry;
#[path = "core/profiles_compare.rs"]
pub mod profiles_compare;
#[path = "core/profiles_names.rs"]
pub mod profiles_names;
#[cfg(feature = "mod-map")]
#[path = "map/readjustment.rs"]
pub mod readjustment;
#[cfg(feature = "mod-map")]
#[path = "map/readjustment_scope.rs"]
pub mod readjustment_scope;
#[cfg(feature = "mod-map")]
#[path = "map/readjustment_sheets.rs"]
pub mod readjustment_sheets;
#[cfg(feature = "mod-road")]
#[path = "road/road_alignments_fit.rs"]
pub mod road_alignments_fit;
#[cfg(feature = "mod-road")]
#[path = "road/road_alignments_impact.rs"]
pub mod road_alignments_impact;
#[cfg(feature = "mod-road")]
#[path = "road/road_alignments_import.rs"]
pub mod road_alignments_import;
#[cfg(feature = "mod-road")]
#[path = "road/road_corridors_draw.rs"]
pub mod road_corridors_draw;
#[cfg(feature = "mod-road")]
#[path = "road/road_corridors_edit.rs"]
pub mod road_corridors_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_corridors_query.rs"]
pub mod road_corridors_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_culverts.rs"]
pub mod road_culverts;
#[cfg(feature = "mod-road")]
#[path = "road/road_culverts_closure.rs"]
pub mod road_culverts_closure;
#[cfg(feature = "mod-road")]
#[path = "road/road_culverts_draw.rs"]
pub mod road_culverts_draw;
#[cfg(feature = "mod-road")]
#[path = "road/road_culverts_edit.rs"]
pub mod road_culverts_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_culverts_hydraulics.rs"]
pub mod road_culverts_hydraulics;
#[cfg(feature = "mod-road")]
#[path = "road/road_culverts_query.rs"]
pub mod road_culverts_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_drainage.rs"]
pub mod road_drainage;
#[cfg(feature = "mod-road")]
#[path = "road/road_drainage_draw.rs"]
pub mod road_drainage_draw;
#[cfg(feature = "mod-road")]
#[path = "road/road_field.rs"]
pub(crate) mod road_field;
#[cfg(feature = "mod-road")]
#[path = "road/road_guardrails.rs"]
pub mod road_guardrails;
#[cfg(feature = "mod-road")]
#[path = "road/road_guardrails_draw.rs"]
pub mod road_guardrails_draw;
#[cfg(feature = "mod-road")]
#[path = "road/road_guardrails_edit.rs"]
pub mod road_guardrails_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_guardrails_query.rs"]
pub mod road_guardrails_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_hauls.rs"]
pub mod road_hauls;
#[cfg(feature = "mod-road")]
#[path = "road/road_hauls_approve.rs"]
pub mod road_hauls_approve;
#[cfg(feature = "mod-road")]
#[path = "road/road_hauls_edit.rs"]
pub mod road_hauls_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_hauls_network.rs"]
pub mod road_hauls_network;
#[cfg(feature = "mod-road")]
#[path = "road/road_hauls_plan.rs"]
pub mod road_hauls_plan;
#[cfg(feature = "mod-road")]
#[path = "road/road_hauls_query.rs"]
pub mod road_hauls_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_hauls_trucks.rs"]
pub mod road_hauls_trucks;
#[cfg(feature = "mod-road")]
#[path = "road/road_heights.rs"]
pub(crate) mod road_heights;
#[cfg(feature = "mod-road")]
#[path = "road/road_ifc.rs"]
pub mod road_ifc;
#[cfg(feature = "mod-road")]
#[path = "road/road_junctions.rs"]
pub mod road_junctions;
#[cfg(feature = "mod-road")]
#[path = "road/road_junctions_clearance.rs"]
pub mod road_junctions_clearance;
#[cfg(feature = "mod-road")]
#[path = "road/road_junctions_draw.rs"]
pub mod road_junctions_draw;
#[cfg(feature = "mod-road")]
#[path = "road/road_junctions_edit.rs"]
pub mod road_junctions_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_junctions_overlap.rs"]
pub mod road_junctions_overlap;
#[cfg(feature = "mod-road")]
#[path = "road/road_junctions_query.rs"]
pub mod road_junctions_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_junctions_tie.rs"]
pub mod road_junctions_tie;
#[cfg(feature = "mod-road")]
#[path = "road/road_landxml.rs"]
pub mod road_landxml;
#[cfg(feature = "mod-road")]
#[path = "road/road_pay.rs"]
pub mod road_pay;
#[cfg(feature = "mod-road")]
#[path = "road/road_pay_edit.rs"]
pub mod road_pay_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_pay_query.rs"]
pub mod road_pay_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_platforms.rs"]
pub mod road_platforms;
#[cfg(feature = "mod-road")]
#[path = "road/road_platforms_draw.rs"]
pub mod road_platforms_draw;
#[cfg(feature = "mod-road")]
#[path = "road/road_platforms_edit.rs"]
pub mod road_platforms_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_platforms_query.rs"]
pub mod road_platforms_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_profiles_fit.rs"]
pub mod road_profiles_fit;
#[cfg(feature = "mod-road")]
#[path = "road/road_profiles_impact.rs"]
pub mod road_profiles_impact;
#[cfg(feature = "mod-road")]
#[path = "road/road_routes.rs"]
pub mod road_routes;
#[cfg(feature = "mod-road")]
#[path = "road/road_routes_draw.rs"]
pub mod road_routes_draw;
#[cfg(feature = "mod-road")]
#[path = "road/road_routes_find.rs"]
pub mod road_routes_find;
#[cfg(feature = "mod-road")]
#[path = "road/road_scene.rs"]
pub mod road_scene;
#[cfg(feature = "mod-road")]
#[path = "road/road_sections.rs"]
pub mod road_sections;
#[cfg(feature = "mod-road")]
#[path = "road/road_sections_draw.rs"]
pub mod road_sections_draw;
#[cfg(feature = "mod-road")]
#[path = "road/road_sections_edit.rs"]
pub mod road_sections_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_sections_query.rs"]
pub mod road_sections_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_sheets.rs"]
pub mod road_sheets;
#[cfg(feature = "mod-road")]
#[path = "road/road_sheets_sections.rs"]
pub mod road_sheets_sections;
#[cfg(feature = "mod-road")]
#[path = "road/road_sources.rs"]
pub mod road_sources;
#[cfg(feature = "mod-road")]
#[path = "road/road_stakeout.rs"]
pub mod road_stakeout;
#[cfg(feature = "mod-road")]
#[path = "road/road_stakeout_send.rs"]
pub mod road_stakeout_send;
#[cfg(feature = "mod-road")]
#[path = "road/road_superelevations.rs"]
pub mod road_superelevations;
#[cfg(feature = "mod-road")]
#[path = "road/road_superelevations_check.rs"]
pub mod road_superelevations_check;
#[cfg(feature = "mod-road")]
#[path = "road/road_superelevations_edit.rs"]
pub mod road_superelevations_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_superelevations_query.rs"]
pub mod road_superelevations_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_superelevations_transitions.rs"]
pub mod road_superelevations_transitions;
#[cfg(feature = "mod-road")]
#[path = "road/road_superelevations_widen.rs"]
pub mod road_superelevations_widen;
#[cfg(feature = "mod-road")]
#[path = "road/road_swept.rs"]
pub mod road_swept;
#[cfg(feature = "mod-road")]
#[path = "road/road_swept_draw.rs"]
pub mod road_swept_draw;
#[cfg(feature = "mod-road")]
#[path = "road/road_templates_edit.rs"]
pub mod road_templates_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrain_cloud.rs"]
pub mod road_terrain_cloud;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_analysis.rs"]
pub mod road_terrains_analysis;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_compare.rs"]
pub mod road_terrains_compare;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_contours.rs"]
pub mod road_terrains_contours;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_coverage.rs"]
pub mod road_terrains_coverage;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_coverage_draw.rs"]
pub mod road_terrains_coverage_draw;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_create.rs"]
pub mod road_terrains_create;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_cutfill.rs"]
pub mod road_terrains_cutfill;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_cutfill_sections.rs"]
mod road_terrains_cutfill_sections;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_density.rs"]
pub mod road_terrains_density;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_edit.rs"]
pub mod road_terrains_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_quality.rs"]
pub mod road_terrains_quality;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_query.rs"]
pub mod road_terrains_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_repair.rs"]
pub mod road_terrains_repair;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_section.rs"]
pub mod road_terrains_section;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_sheet.rs"]
pub mod road_terrains_sheet;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_sparse.rs"]
pub mod road_terrains_sparse;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_stockpile.rs"]
pub mod road_terrains_stockpile;
#[cfg(feature = "mod-road")]
#[path = "road/road_terrains_zeroline.rs"]
pub mod road_terrains_zeroline;
#[cfg(feature = "mod-road")]
#[path = "road/road_volumes.rs"]
pub mod road_volumes;
#[cfg(feature = "mod-road")]
#[path = "road/road_volumes_approve.rs"]
pub mod road_volumes_approve;
#[cfg(feature = "mod-road")]
#[path = "road/road_volumes_compare.rs"]
pub mod road_volumes_compare;
#[cfg(feature = "mod-road")]
#[path = "road/road_volumes_edit.rs"]
pub mod road_volumes_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_volumes_history.rs"]
pub mod road_volumes_history;
#[cfg(feature = "mod-road")]
#[path = "road/road_volumes_ledger.rs"]
pub mod road_volumes_ledger;
#[cfg(feature = "mod-road")]
#[path = "road/road_volumes_progress.rs"]
pub mod road_volumes_progress;
#[cfg(feature = "mod-road")]
#[path = "road/road_volumes_query.rs"]
pub mod road_volumes_query;
#[cfg(feature = "mod-road")]
#[path = "road/road_volumes_states.rs"]
pub mod road_volumes_states;
#[cfg(feature = "mod-road")]
#[path = "road/road_volumes_uncertainty.rs"]
pub mod road_volumes_uncertainty;
#[cfg(feature = "mod-road")]
#[path = "road/road_walls.rs"]
pub mod road_walls;
#[cfg(feature = "mod-road")]
#[path = "road/road_walls_draw.rs"]
pub mod road_walls_draw;
#[cfg(feature = "mod-road")]
#[path = "road/road_walls_edit.rs"]
pub mod road_walls_edit;
#[cfg(feature = "mod-road")]
#[path = "road/road_walls_query.rs"]
pub mod road_walls_query;
#[cfg(feature = "mod-gis")]
#[path = "gis/scenarios_impact.rs"]
pub mod scenarios_impact;
#[cfg(feature = "mod-gis")]
#[path = "gis/scenarios_impact_network.rs"]
mod scenarios_impact_network;
#[cfg(feature = "mod-gis")]
#[path = "gis/scenarios_record.rs"]
pub mod scenarios_record;
#[cfg(feature = "mod-map")]
#[path = "map/separation_number_clear.rs"]
pub mod separation_number_clear;
#[path = "arch/walls.rs"]
pub mod walls;
#[cfg(feature = "mod-arch")]
#[path = "arch/walls_create.rs"]
pub mod walls_create;
#[cfg(feature = "mod-arch")]
#[path = "arch/walls_partition.rs"]
pub mod walls_partition;
#[cfg(feature = "mod-arch")]
#[path = "arch/walls_rectangle.rs"]
pub mod walls_rectangle;
#[path = "map/zoning_check.rs"]
pub mod zoning_check;
#[path = "map/zoning_draft.rs"]
pub mod zoning_draft;
#[path = "map/zoning_symbolize.rs"]
pub mod zoning_symbolize;
// Kapı ve pencere tipleri (docs/adr/0772).
#[path = "arch/door_audit.rs"]
pub(crate) mod door_audit;
#[cfg(feature = "mod-arch")]
#[path = "arch/opening_codes.rs"]
pub mod opening_codes;
#[path = "arch/opening_types.rs"]
pub(crate) mod opening_types;
pub use door_audit::fixture_front;
pub use kentos_scene_query::ceiling_plan;
#[cfg(feature = "mod-arch")]
#[path = "arch/element_types_edit.rs"]
pub mod element_types_edit;
#[path = "core/fixture_audit.rs"]
pub mod fixture_audit;
#[cfg(feature = "mod-arch")]
#[path = "arch/material_quantities.rs"]
pub mod material_quantities;
#[cfg(feature = "mod-arch")]
#[path = "arch/materials_edit.rs"]
pub mod materials_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/modules_edit.rs"]
pub mod modules_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/modules_query.rs"]
pub mod modules_query;
#[cfg(feature = "mod-arch")]
#[path = "arch/opening_types_edit.rs"]
pub mod opening_types_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/openings_query.rs"]
pub mod openings_query;
#[cfg(feature = "mod-arch")]
#[path = "arch/options_edit.rs"]
pub mod options_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/options_query.rs"]
pub mod options_query;
// Türetilmiş çizim: oda iç görünüşü (docs/adr/0799).
#[path = "arch/elevations.rs"]
pub mod elevations;
#[cfg(feature = "mod-arch")]
#[path = "arch/elevations_edit.rs"]
pub mod elevations_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/elevations_query.rs"]
pub mod elevations_query;
#[cfg(feature = "mod-arch")]
#[path = "arch/sections.rs"]
pub mod sections;
#[cfg(feature = "mod-arch")]
#[path = "arch/sections_edit.rs"]
pub mod sections_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/sections_query.rs"]
pub mod sections_query;
#[cfg(feature = "mod-arch")]
#[path = "arch/site_ground.rs"]
pub mod site_ground;
#[cfg(feature = "mod-arch")]
#[path = "arch/wall_distances.rs"]
pub mod wall_distances;
// Binanın IFC 4.3'ü: kentos-ifc'in bağdaştırıcısı (docs/adr/8047).
#[cfg(feature = "mod-arch")]
#[path = "arch/arch_ifc.rs"]
pub mod arch_ifc;
#[cfg(feature = "mod-arch")]
#[path = "arch/ifc_facts.rs"]
pub mod ifc_facts;
// Bir IFC dosyasını okuyup anlatır: görüntüleyicinin okuma yüzü (plan/ifc-uyum.md IFC-12, docs/adr/8073 §6).
#[cfg(feature = "mod-arch")]
#[path = "arch/ifc_inspect.rs"]
pub mod ifc_inspect;
// İki IFC revizyonunu GlobalId ile karşılaştırır (plan/ifc-uyum.md IFC-10, docs/adr/8103).
#[cfg(feature = "mod-arch")]
#[path = "arch/ifc_compare.rs"]
pub mod ifc_compare;
// Sorunları BCF olarak yazar ve okur (docs/adr/8103).
#[cfg(feature = "mod-arch")]
#[path = "arch/bcf_exchange.rs"]
pub mod bcf_exchange;
// IFC dosyalarının koordinat sistemi ve harita dönüşümü: binanın ve yolun ortak kaynağı (docs/adr/8072 §3).
#[cfg(feature = "mod-arch")]
#[path = "arch/arch_recognize.rs"]
pub mod arch_recognize;
// The project's system as an IFC file says it: the building's model and the road's alignments write it, so it is
// built where one of them is (`kentos-ifc` comes with them).
#[cfg(any(feature = "mod-arch", feature = "mod-road"))]
pub mod ifc_system;
// Dijital proje denetimi: EK-9'un modelin cevapladığı soruları (docs/adr/8047 §9).
#[cfg(feature = "mod-arch")]
// Kolonun geçici ölçüleri (docs/adr/0712).
#[cfg(feature = "mod-arch")]
#[path = "arch/column_distances.rs"]
pub mod column_distances;
#[cfg(feature = "mod-arch")]
pub use column_distances::distances as columns_distances;
// Mimari denetim (docs/adr/0703).
#[cfg(feature = "mod-arch")]
#[path = "arch/arch_audit.rs"]
pub mod arch_audit;
#[path = "arch/arch_bonds.rs"]
pub mod arch_bonds;
#[cfg(feature = "mod-arch")]
#[path = "arch/walk.rs"]
pub mod arch_walk;
// Harita bağı: sınır kenarının referansa kalıcı uzaklığı (docs/adr/2580).
#[path = "map/map_bonds.rs"]
pub(crate) mod map_bonds;
// Paralel kaydır'ın referansı ve Bu uzaklığı koru (docs/adr/2580).
#[cfg(feature = "mod-arch")]
#[path = "arch/arch_exceptions.rs"]
pub mod arch_exceptions;
#[path = "arch/edge_shift_reference.rs"]
pub(crate) mod edge_shift_reference;
#[cfg(feature = "mod-arch")]
pub use opening_distances::distances as openings_distances;
#[cfg(feature = "mod-arch")]
pub use wall_distances::distances as walls_distances;
#[path = "arch/spaces.rs"]
pub mod spaces;
#[cfg(feature = "mod-arch")]
#[path = "arch/spaces_create.rs"]
pub mod spaces_create;
// Döşeme ve Döşemeyi düzenle (docs/adr/0722).
#[cfg(feature = "mod-arch")]
#[path = "arch/arch_edit.rs"]
pub mod arch_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/arch_elements.rs"]
pub mod arch_elements;
#[cfg(feature = "mod-arch")]
#[path = "arch/casework_edit.rs"]
pub mod casework_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/casework_run.rs"]
pub mod casework_run;
#[cfg(feature = "mod-arch")]
#[path = "arch/roofs.rs"]
pub mod roofs;
#[cfg(feature = "mod-arch")]
#[path = "arch/slab_quantities.rs"]
pub mod slab_quantities;
#[cfg(feature = "mod-arch")]
#[path = "arch/slabs.rs"]
pub mod slabs;
#[cfg(feature = "mod-arch")]
#[path = "arch/slabs_create.rs"]
pub mod slabs_create;
#[cfg(feature = "mod-arch")]
#[path = "arch/slabs_edit.rs"]
pub mod slabs_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/spaces_discover.rs"]
pub mod spaces_discover;
#[cfg(feature = "mod-arch")]
#[path = "arch/spaces_number.rs"]
pub mod spaces_number;
#[cfg(feature = "mod-arch")]
#[path = "arch/spaces_separators.rs"]
pub mod spaces_separators;
#[path = "core/table_export.rs"]
pub mod table_export;
#[cfg(feature = "mod-arch")]
pub use casework_edit::query as casework_query;
#[cfg(feature = "mod-arch")]
#[path = "arch/arch_form_answers.rs"]
pub mod arch_form_answers;
#[cfg(feature = "mod-arch")]
#[path = "arch/arch_performance.rs"]
pub mod arch_performance;
#[cfg(feature = "mod-arch")]
#[path = "arch/delivery_compare.rs"]
pub mod delivery_compare;
#[cfg(feature = "mod-arch")]
#[path = "arch/delivery_edit.rs"]
pub mod delivery_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/legends.rs"]
pub mod legends;
#[cfg(feature = "mod-arch")]
#[path = "arch/levels_assign.rs"]
pub mod levels_assign;
#[cfg(feature = "mod-arch")]
#[path = "arch/underlay_check.rs"]
pub mod underlay_check;
#[cfg(feature = "mod-arch")]
#[path = "arch/underlay_edit.rs"]
pub mod underlay_edit;
// Son teslim edilen model (docs/adr/8116): the delivered package's model read as it went, the form's facts from it.
#[cfg(feature = "mod-arch")]
#[path = "arch/delivered_model.rs"]
pub mod delivered_model;
// Parselin plan kararları (docs/adr/8072 §5): the zoning plan read for the building's parcel, Mimari's.
#[path = "core/appearance_origin.rs"]
pub mod appearance_origin;
#[path = "core/library_symbols.rs"]
mod library_symbols;
#[cfg(feature = "mod-arch")]
#[path = "arch/north.rs"]
pub mod north;
#[path = "arch/review_notes.rs"]
pub mod review_notes;
#[cfg(feature = "mod-arch")]
#[path = "arch/revisions.rs"]
pub mod revisions;
#[path = "core/standard_libraries.rs"]
pub mod standard_libraries;
#[path = "core/standards_exceptions.rs"]
pub mod standards_exceptions;
#[path = "core/standards_install.rs"]
pub mod standards_install;
#[path = "core/standards_install_library.rs"]
mod standards_install_library;
#[path = "core/standards_palettes.rs"]
pub mod standards_palettes;
#[cfg(feature = "mod-arch")]
#[path = "arch/zoning_parcel.rs"]
pub mod zoning_parcel;
#[cfg(feature = "mod-arch")]
pub use arch_elements::{
    beams_create, columns_create, grids_create, masses_create, railings_create, ramps_create,
    roofs_create, stairs_create,
};
#[path = "arch/schedules.rs"]
pub mod schedules;
#[cfg(feature = "mod-arch")]
#[path = "arch/tags.rs"]
pub mod tags;
pub use schedules::{create as schedules_create, edit as schedules_edit, query as schedules_query};
#[cfg(feature = "mod-arch")]
pub use tags::{check_tags as tags_check, create as tags_create, edit as tags_edit};
#[path = "core/assets_check.rs"]
pub mod assets_check;
#[path = "gis/gpkg_profile.rs"]
pub mod gpkg_profile;
#[path = "gis/gpkg_tiles.rs"]
pub mod gpkg_tiles;
#[cfg(feature = "mod-gis")]
#[path = "gis/images_edit.rs"]
pub mod images_edit;
#[path = "core/inserts_clip.rs"]
pub mod inserts_clip;
#[path = "gis/links.rs"]
pub mod links;
#[cfg(feature = "mod-gis")]
#[path = "gis/mesh_areas.rs"]
pub mod mesh_areas;
#[path = "gis/multidim_source.rs"]
pub mod multidim_source;
#[path = "core/navigator.rs"]
pub mod navigator;
#[path = "core/pdf_underlay.rs"]
pub mod pdf_underlay;
#[path = "gis/raster_files.rs"]
pub mod raster_files;
#[path = "gis/rasters_georef.rs"]
pub mod rasters_georef;
#[cfg(feature = "mod-gis")]
#[path = "gis/rasters_mosaic.rs"]
pub mod rasters_mosaic;
#[cfg(feature = "mod-gis")]
#[path = "gis/rasters_reproject.rs"]
pub mod rasters_reproject;
#[path = "gis/remote_host.rs"]
pub mod remote_host;
#[path = "core/sheets_set.rs"]
pub mod sheets_set;
#[path = "core/sheets_sources.rs"]
pub mod sheets_sources;
#[cfg(feature = "mod-arch")]
#[path = "arch/spaces_finish.rs"]
pub mod spaces_finish;
#[cfg(feature = "mod-gis")]
#[path = "gis/stac_host.rs"]
pub mod stac_host;
#[cfg(feature = "mod-gis")]
#[path = "gis/stac_prepare.rs"]
pub mod stac_prepare;
#[cfg(feature = "mod-gis")]
#[path = "gis/stac_search.rs"]
pub mod stac_search;
#[cfg(feature = "mod-arch")]
#[path = "arch/template_review.rs"]
mod template_review;
#[cfg(feature = "mod-arch")]
#[path = "arch/templates_apply.rs"]
pub mod templates_apply;
#[cfg(feature = "mod-arch")]
#[path = "arch/viewmarks.rs"]
pub mod viewmarks;
#[path = "core/xrefs.rs"]
pub mod xrefs;
#[path = "core/xrefs_bind.rs"]
mod xrefs_bind;
#[path = "core/xrefs_review.rs"]
pub mod xrefs_review;
#[cfg(feature = "mod-arch")]
pub use viewmarks::{
    create as viewmarks_create, edit as viewmarks_edit, references as viewmarks_references,
};
pub use xrefs::{edit as xrefs_edit, list as xrefs_list};
#[path = "arch/dispatch.rs"]
mod arch_dispatch;
#[path = "core/block_values.rs"]
pub mod block_values;
#[cfg(feature = "mod-arch")]
#[path = "arch/color_legend.rs"]
pub mod color_legend;
#[path = "core/dispatch.rs"]
mod core_dispatch;
#[cfg(feature = "mod-gis")]
#[path = "gis/datasets_describe.rs"]
pub mod datasets_describe;
#[path = "gis/datasets_edit.rs"]
pub mod datasets_edit;
#[cfg(feature = "mod-gis")]
#[path = "gis/domains_edit.rs"]
pub mod domains_edit;
#[cfg(feature = "mod-gis")]
#[path = "gis/domains_export.rs"]
pub mod domains_export;
#[cfg(feature = "mod-arch")]
#[path = "arch/elevator_cabins.rs"]
pub mod elevator_cabins;
#[path = "core/exchange_files.rs"]
mod exchange_files;
#[cfg(feature = "mod-gis")]
#[path = "gis/fields_migrate.rs"]
pub mod fields_migrate;
#[cfg(feature = "mod-arch")]
#[path = "arch/fire_audit.rs"]
pub mod fire_audit;
#[cfg(feature = "mod-arch")]
#[path = "arch/fire_marks.rs"]
pub mod fire_marks;
#[path = "gis/forms.rs"]
pub mod forms;
#[cfg(feature = "mod-gis")]
#[path = "gis/forms_audit.rs"]
pub mod forms_audit;
#[cfg(feature = "mod-gis")]
#[path = "gis/forms_compare.rs"]
pub mod forms_compare;
#[cfg(feature = "mod-gis")]
#[path = "gis/forms_edit.rs"]
pub mod forms_edit;
#[cfg(feature = "mod-gis")]
#[path = "gis/forms_export.rs"]
pub mod forms_export;
#[cfg(feature = "mod-gis")]
#[path = "gis/forms_fill.rs"]
pub mod forms_fill;
#[cfg(feature = "mod-gis")]
#[path = "gis/forms_import.rs"]
pub mod forms_import;
#[cfg(feature = "mod-gis")]
#[path = "gis/forms_recompute.rs"]
pub mod forms_recompute;
#[path = "gis/forms_source.rs"]
pub mod forms_source;
#[cfg(feature = "mod-gis")]
#[path = "gis/forms_sources.rs"]
pub mod forms_sources;
#[cfg(feature = "mod-gis")]
#[path = "gis/forms_submit.rs"]
pub mod forms_submit;
#[cfg(feature = "mod-gis")]
#[path = "gis/forms_test.rs"]
pub mod forms_test;
#[cfg(feature = "mod-gis")]
#[path = "gis/forms_transition.rs"]
pub mod forms_transition;
#[cfg(feature = "mod-gis")]
#[path = "gis/forms_validate.rs"]
pub mod forms_validate;
#[path = "gis/dispatch.rs"]
mod gis_dispatch;
#[cfg(feature = "mod-arch")]
#[path = "arch/joinery_audit.rs"]
pub mod joinery_audit;
#[cfg(feature = "mod-gis")]
#[path = "gis/joins_edit.rs"]
pub mod joins_edit;
#[cfg(feature = "mod-gis")]
#[path = "gis/joins_query.rs"]
pub mod joins_query;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_crs.rs"]
pub mod layers_crs;
#[cfg(feature = "mod-gis")]
#[path = "gis/layers_reproject.rs"]
mod layers_reproject;
#[path = "map/dispatch.rs"]
mod map_dispatch;
#[cfg(feature = "mod-gis")]
#[path = "gis/meshes.rs"]
pub mod meshes;
#[path = "core/offset.rs"]
pub mod offset;
#[cfg(feature = "mod-arch")]
#[path = "arch/parking_audit.rs"]
pub mod parking_audit;
#[cfg(feature = "mod-arch")]
#[path = "arch/permit_set.rs"]
pub mod permit_set;
#[path = "core/plot_styles_import.rs"]
pub mod plot_styles_import;
#[path = "core/point.rs"]
pub mod point;
#[path = "map/pointcloud_areas.rs"]
pub mod pointcloud_areas;
#[path = "map/pointclouds.rs"]
pub mod pointclouds;
#[path = "core/points_construct.rs"]
pub mod points_construct;
#[path = "core/polygon.rs"]
pub mod polygon;
#[path = "core/polyline.rs"]
pub mod polyline;
#[path = "core/profile_files.rs"]
pub mod profile_files;
#[path = "core/profiles.rs"]
pub mod profiles;
#[cfg(feature = "mod-arch")]
#[path = "arch/program_check.rs"]
pub mod program_check;
#[cfg(feature = "mod-arch")]
#[path = "arch/program_edit.rs"]
pub mod program_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/provisions_audit.rs"]
pub mod provisions_audit;
#[path = "core/python_call.rs"]
pub mod python_call;
#[cfg(feature = "mod-arch")]
#[path = "arch/railing_audit.rs"]
pub mod railing_audit;
#[cfg(feature = "mod-arch")]
#[path = "arch/railing_voids.rs"]
pub mod railing_voids;
#[cfg(feature = "mod-gis")]
#[path = "gis/records.rs"]
pub mod records;
#[cfg(feature = "mod-gis")]
#[path = "gis/records_duplicate.rs"]
pub mod records_duplicate;
#[cfg(feature = "mod-gis")]
#[path = "gis/records_page.rs"]
pub mod records_page;
#[path = "core/region.rs"]
pub mod region;
#[path = "core/registry.rs"]
pub mod registry;
#[cfg(feature = "mod-arch")]
#[path = "arch/regulation_audit.rs"]
pub mod regulation_audit;
#[path = "gis/relations_edit.rs"]
pub mod relations_edit;
#[path = "core/replay.rs"]
pub mod replay;
#[path = "road/dispatch.rs"]
mod road_dispatch;
#[cfg(feature = "mod-arch")]
#[path = "arch/roof_audit.rs"]
pub mod roof_audit;
#[cfg(feature = "mod-arch")]
#[path = "arch/roof_walls.rs"]
pub mod roof_walls;
#[cfg(feature = "mod-gis")]
#[path = "gis/scenarios_edit.rs"]
pub mod scenarios_edit;
#[cfg(feature = "mod-gis")]
#[path = "gis/sensors_ingest.rs"]
pub mod sensors_ingest;
#[cfg(feature = "mod-gis")]
#[path = "gis/sensors_latest.rs"]
pub mod sensors_latest;
#[path = "core/set.rs"]
pub mod set;
#[path = "core/settings_set.rs"]
pub mod settings_set;
#[cfg(feature = "mod-arch")]
#[path = "arch/shadows.rs"]
pub mod shadows;
#[path = "core/sheets_create.rs"]
pub mod sheets_create;
#[path = "core/sheets_details.rs"]
pub mod sheets_details;
#[path = "core/sheets_edit.rs"]
pub mod sheets_edit;
#[path = "core/sheets_fit.rs"]
pub mod sheets_fit;
#[path = "core/sheets_levels.rs"]
pub mod sheets_levels;
#[path = "core/snap_find.rs"]
pub mod snap_find;
#[path = "gis/source_bytes.rs"]
mod source_bytes;
#[cfg(feature = "mod-gis")]
#[path = "gis/sources_query.rs"]
pub mod sources_query;
#[cfg(feature = "mod-arch")]
#[path = "arch/spaces_edit.rs"]
pub mod spaces_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/spaces_quantities.rs"]
pub mod spaces_quantities;
#[path = "core/standards.rs"]
pub mod standards;
#[path = "core/stretch.rs"]
pub mod stretch;
#[path = "core/style_tables.rs"]
pub mod style_tables;
#[path = "core/styles_edit.rs"]
pub mod styles_edit;
#[path = "gis/subnetwork_follow.rs"]
pub mod subnetwork_follow;
#[path = "gis/subnetworks.rs"]
pub mod subnetworks;
#[path = "gis/subnetworks_update.rs"]
pub mod subnetworks_update;
#[path = "gis/time_export.rs"]
pub mod time_export;
#[path = "gis/time_filter.rs"]
mod time_filter;
#[cfg(feature = "mod-gis")]
#[path = "gis/time_query.rs"]
pub mod time_query;
#[cfg(feature = "mod-gis")]
#[path = "gis/topology_check.rs"]
pub mod topology_check;
#[cfg(feature = "mod-gis")]
#[path = "gis/topology_exceptions.rs"]
pub mod topology_exceptions;
#[path = "gis/topology_follow.rs"]
pub mod topology_follow;
#[cfg(feature = "mod-gis")]
#[path = "gis/topology_repair.rs"]
pub mod topology_repair;
#[path = "core/transform.rs"]
pub mod transform;
#[path = "core/trim.rs"]
pub mod trim;
#[path = "core/ucs_set.rs"]
pub mod ucs_set;
#[path = "core/units_change.rs"]
pub mod units_change;
#[cfg(feature = "mod-arch")]
#[path = "arch/views_edit.rs"]
pub mod views_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/wall_reference.rs"]
pub(crate) mod wall_reference;
#[cfg(feature = "mod-arch")]
#[path = "arch/walls_edit.rs"]
pub mod walls_edit;
#[cfg(feature = "mod-arch")]
#[path = "arch/walls_from_lines.rs"]
pub mod walls_from_lines;
#[cfg(feature = "mod-arch")]
#[path = "arch/walls_joins.rs"]
pub mod walls_joins;
#[path = "core/widths.rs"]
pub mod widths;

pub use context::ExecutionContext;
pub use kentos_commands::{CommandError, CommandResult, CommandWarning};

/// What a command's answer says: its refusal, or its warnings.
pub fn said_of<T>(result: CommandResult<T>) -> Vec<String> {
    match result {
        CommandResult::Completed { warnings, .. } => {
            warnings.into_iter().map(|w| w.message).collect()
        }
        CommandResult::Failed { error }
        | CommandResult::Conflict { error }
        | CommandResult::NeedsInput { error } => vec![error.message],
        CommandResult::Queued { .. } | CommandResult::Cancelled => Vec::new(),
    }
}

pub use kentos_commands::DESKTOP_COMMANDS;

/// Opening external CAD files into a new native drawing.
#[path = "core/cad_open.rs"]
pub mod cad_open;
/// The drawing scale an opened CAD drawing takes from its texts (docs/adr/0626 §5).
#[path = "core/opened_scale.rs"]
pub mod opened_scale;
