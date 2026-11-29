//! The shared GIS core's modules (plan/bakim.md BK-34): data layers and their sources, features, forms, rasters,
//! point clouds, processing and what every project's program shares of them. Each is named from the crate's root as
//! before (`crate::features` is this module's `features`): lib.rs re-exports what is declared here.
//!
//! A new file of the layer is declared here, in its place by name. A module is `pub(crate)` unless a module's
//! package or a program reads it (`pub`).

pub mod address;
pub(crate) mod attribute_table;
pub(crate) mod attribute_values;
pub mod calc;
pub mod charts;
pub(crate) mod data_compare;
pub(crate) mod data_conflict;
pub(crate) mod data_counts;
pub mod data_edits;
pub(crate) mod data_extents;
pub(crate) mod data_info;
pub(crate) mod data_journal;
pub(crate) mod data_labels;
pub mod data_layers;
pub(crate) mod data_pending;
pub(crate) mod data_pick;
pub(crate) mod data_profile;
pub(crate) mod data_profile_names;
pub(crate) mod data_relink;
pub(crate) mod data_rows;
pub(crate) mod data_selection;
pub(crate) mod data_view;
pub mod dataset_window;
pub(crate) mod db_connections;
pub(crate) mod edit_commands;
pub(crate) mod event_links_window;
pub mod expression;
pub mod features;
pub(crate) mod features_reconcile_fill;
pub(crate) mod features_reconcile_window;
pub(crate) mod features_window;
pub(crate) mod forms;
pub(crate) mod gis_windows;
// Each discipline's part of the shell: its windows' state, messages and windows (docs/adr/8054 §6).
#[path = "state.rs"]
pub mod gis;
pub(crate) mod gpkg_open;
pub(crate) mod impact_reach_marks;
pub(crate) mod impact_window;
pub(crate) mod joins_window;
pub(crate) mod labelling;
pub(crate) mod layer_classes;
pub mod layer_create;
pub(crate) mod layer_crs;
pub(crate) mod layer_export;
pub(crate) mod layer_export_extent;
pub(crate) mod layer_fields;
pub(crate) mod layer_filters;
pub(crate) mod layer_info;
pub(crate) mod layer_maplibre;
pub(crate) mod layer_merge;
pub(crate) mod layer_migrate;
pub(crate) mod layer_properties;
pub(crate) mod layer_qml;
pub(crate) mod layer_sld;
pub(crate) mod layer_style_file;
pub(crate) mod layer_translate;
pub(crate) mod layer_types;
pub mod pointclouds;
pub mod points;
pub mod processing;
pub(crate) mod project_store;
pub(crate) mod rasters;
pub(crate) mod reproject_window;
pub mod second_crs;
pub(crate) mod source_counts;
pub(crate) mod source_reconcile;
pub(crate) mod source_status;
pub(crate) mod source_trouble;
pub mod sources;
pub mod statistics;
pub(crate) mod system_select;
pub(crate) mod temporal;
pub mod topology;
