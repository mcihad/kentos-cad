//! KentOS CAD's desktop (docs/adr/0010, 0017): native Iced with the KentOS UI
//! components, the shared Rust contracts and KentOS's own wgpu drawing area
//! (docs/adr/0019), as a library its programs run (docs/adr/0801):
//!
//! - `kentos-cad [--modul <id>] [dosya]`, every module at once: a drawing's
//!   ribbon follows its type and CAD work; `--modul mimari|harita|cbs` makes it
//!   that module's program. `kentos-cad snapshot çıktı.png [çizim.kcad]` draws
//!   the window into an image without opening it, `kentos-cad kullan <iz>`
//!   plays a usage scenario and pictures it ([`all_in_one`]);
//! - `kentos-mimari`, `kentos-harita`, `kentos-gis [dosya]`: one module's own
//!   program, the same library fixed to it ([`module_program`]).

// The test suites' declarations (docs/adr/8054 §7: lib.rs passed 2 000 lines).
include!("test_suites.rs");

#[path = "gis/address/mod.rs"]
pub mod address;
#[path = "shell/aids.rs"]
mod aids;
#[path = "shell/alias_profile.rs"]
mod alias_profile;
#[path = "cad/annotation_scale.rs"]
mod annotation_scale;
#[path = "cad/annotation_styles.rs"]
mod annotation_styles;
#[path = "cad/annotative.rs"]
mod annotative;
#[path = "shell/app.rs"]
pub mod app;
#[path = "shell/bond_notice.rs"]
mod bond_notice;
#[path = "cad/cad_inspection.rs"]
mod cad_inspection;
#[path = "shell/catalog_report_window.rs"]
mod catalog_report_window;
#[path = "shell/clean_report_window.rs"]
mod clean_report_window;
#[path = "shell/exchange_check_window.rs"]
mod exchange_check_window;
#[path = "gis/features_reconcile_fill.rs"]
mod features_reconcile_fill;
#[path = "gis/features_reconcile_window.rs"]
mod features_reconcile_window;
#[path = "gis/features_window.rs"]
mod features_window;
#[path = "cad/flatten_window.rs"]
mod flatten_window;
#[path = "cad/grade_reference.rs"]
mod grade_reference;
#[path = "cad/grade_surface.rs"]
mod grade_surface;
#[path = "cad/grade_window.rs"]
mod grade_window;
#[path = "gis/impact_reach_marks.rs"]
mod impact_reach_marks;
#[path = "gis/impact_window.rs"]
mod impact_window;
#[path = "shell/module_names.rs"]
mod module_names;
#[path = "shell/office_palettes.rs"]
mod office_palettes;
#[path = "shell/open_health.rs"]
mod open_health;
#[path = "shell/overlap_layers_window.rs"]
mod overlap_layers_window;
#[path = "cad/plot_styles_window.rs"]
mod plot_styles_window;
#[path = "cad/project_graph_window.rs"]
mod project_graph_window;
#[path = "shell/recover_file.rs"]
mod recover_file;
#[path = "gis/reproject_window.rs"]
mod reproject_window;
#[path = "cad/section_check_window.rs"]
mod section_check_window;
#[path = "cad/sheet_contours_window.rs"]
mod sheet_contours_window;
#[path = "cad/sheet_details_window.rs"]
mod sheet_details_window;
#[path = "cad/sheet_set.rs"]
mod sheet_set;
#[path = "cad/stockpile_window.rs"]
mod stockpile_window;
#[path = "cad/table_style_window.rs"]
mod table_style_window;
#[path = "shell/tool_settings.rs"]
pub mod tool_settings;
#[path = "shell/underlay_model.rs"]
pub mod underlay_model;
#[path = "shell/unsaved_close.rs"]
pub mod unsaved_close;
#[path = "shell/window_pick.rs"]
mod window_pick;
#[path = "shell/windows/mod.rs"]
pub mod windows;
#[path = "cad/xrefs_review_view.rs"]
mod xrefs_review_view;
#[path = "cad/xrefs_watch.rs"]
mod xrefs_watch;
#[path = "cad/xrefs_window.rs"]
mod xrefs_window;
// Asistan: the user's own AI agent (docs/adr/8056 §4).
#[path = "shell/assistant/mod.rs"]
mod assistant;
// Eklentiler: the user's extension registry, its manager and what the extensions add (docs/adr/8057 §3).
#[path = "shell/extensions/mod.rs"]
mod extensions;
// Çalışan işler: the background work in one list, whoever started it (docs/adr/8057 §102).
#[path = "shell/works/mod.rs"]
mod works;

// Each discipline's part of the shell: its windows' state, messages and windows (docs/adr/8054 §6).
#[path = "gis/state.rs"]
pub mod gis;

#[path = "shell/app_menu/mod.rs"]
pub mod app_menu;
#[path = "shell/appearance.rs"]
pub mod appearance;
#[path = "shell/attachments.rs"]
mod attachments;
#[path = "gis/attribute_table.rs"]
mod attribute_table;
#[path = "gis/attribute_values.rs"]
mod attribute_values;
#[path = "shell/band_ghosts.rs"]
mod band_ghosts;
#[path = "cad/block_attributes.rs"]
mod block_attributes;
#[path = "cad/block_card.rs"]
mod block_card;
#[path = "cad/block_editor/mod.rs"]
mod block_editor;
#[path = "cad/block_parameter_groups.rs"]
mod block_parameter_groups;
#[path = "cad/block_schedule.rs"]
mod block_schedule;
#[path = "cad/block_type_values.rs"]
mod block_type_values;
#[path = "cad/blocks.rs"]
mod blocks;
#[path = "cad/blocks_files.rs"]
mod blocks_files;
#[path = "cad/blocks_library.rs"]
mod blocks_library;
#[path = "cad/blocks_panel/mod.rs"]
mod blocks_panel;
#[path = "shell/bottom.rs"]
pub mod bottom;
#[path = "cad/bound.rs"]
mod bound;
#[path = "gis/calc/mod.rs"]
pub mod calc;
#[path = "shell/catalog.rs"]
pub mod catalog;
#[path = "gis/charts/mod.rs"]
pub mod charts;
#[path = "cad/clip_frames.rs"]
mod clip_frames;
#[path = "cad/clipboard.rs"]
mod clipboard;
#[path = "shell/cloud/mod.rs"]
pub mod cloud;
#[path = "shell/command_bar.rs"]
mod command_bar;
#[path = "cad/constraint_relax.rs"]
mod constraint_relax;
#[path = "cad/constraint_view.rs"]
mod constraint_view;
#[path = "cad/crs.rs"]
mod crs;
#[path = "gis/data_compare.rs"]
mod data_compare;
#[path = "shell/doc_tabs.rs"]
mod doc_tabs;
#[path = "shell/document.rs"]
pub mod document;
#[path = "shell/navigator.rs"]
mod navigator;
#[path = "cad/road_project_panel.rs"]
pub mod road_project_panel;
// Memory a large job freed, given back to the system (plan/render.md RM-19).
#[path = "shell/active_level.rs"]
pub mod active_level;
#[path = "shell/approved_layer.rs"]
pub mod approved_layer;
#[path = "gis/data_conflict.rs"]
mod data_conflict;
#[path = "gis/data_counts.rs"]
mod data_counts;
#[path = "gis/data_edits.rs"]
pub mod data_edits;
#[path = "gis/data_extents.rs"]
mod data_extents;
#[path = "gis/data_info.rs"]
mod data_info;
#[path = "gis/data_journal.rs"]
mod data_journal;
#[path = "gis/data_labels.rs"]
mod data_labels;
#[path = "gis/data_layers.rs"]
pub mod data_layers;
#[path = "gis/data_pending.rs"]
mod data_pending;
#[path = "gis/data_pick.rs"]
mod data_pick;
#[path = "gis/data_profile.rs"]
mod data_profile;
#[path = "gis/data_profile_names.rs"]
mod data_profile_names;
#[path = "gis/data_relink.rs"]
mod data_relink;
#[path = "gis/data_rows.rs"]
mod data_rows;
#[path = "gis/data_selection.rs"]
mod data_selection;
#[path = "gis/data_view.rs"]
mod data_view;
#[path = "gis/dataset_window.rs"]
pub mod dataset_window;
#[path = "gis/db_connections.rs"]
mod db_connections;
#[path = "shell/dialog_sizes.rs"]
mod dialog_sizes;
#[path = "cad/drainage_window.rs"]
mod drainage_window;
#[path = "cad/draw_order.rs"]
mod draw_order;
#[path = "cad/drawing_exchange.rs"]
mod drawing_exchange;
#[path = "cad/drawing_fonts.rs"]
pub mod drawing_fonts;
#[path = "cad/drawing_menus.rs"]
pub mod drawing_menus;
#[path = "cad/drawing_standard.rs"]
mod drawing_standard;
#[path = "gis/edit_commands.rs"]
mod edit_commands;
#[path = "gis/event_links_window.rs"]
mod event_links_window;
#[path = "shell/exchange/mod.rs"]
pub mod exchange;
#[path = "gis/expression/mod.rs"]
pub mod expression;
#[path = "gis/features/mod.rs"]
pub mod features;
#[path = "cad/find_replace.rs"]
mod find_replace;
#[path = "shell/fixture_search.rs"]
mod fixture_search;
#[path = "cad/font_report.rs"]
mod font_report;
#[path = "gis/forms/mod.rs"]
mod forms;
#[path = "shell/give_back.rs"]
pub(crate) mod give_back;
#[path = "shell/glyph_layer.rs"]
pub mod glyph_layer;
#[path = "gis/gpkg_open.rs"]
mod gpkg_open;
#[path = "shell/gpu_frame.rs"]
pub mod gpu_frame;
#[path = "shell/grids.rs"]
mod grids;
#[path = "cad/hatch_patterns_window.rs"]
mod hatch_patterns_window;
#[path = "cad/history/mod.rs"]
mod history;
#[path = "cad/hover_card.rs"]
pub mod hover_card;
#[path = "shell/icons.rs"]
pub mod icons;
#[path = "shell/ifc_facts.rs"]
pub mod ifc_facts;
#[path = "shell/ifc_viewer.rs"]
pub mod ifc_viewer;
#[path = "cad/info_card.rs"]
mod info_card;
#[path = "shell/input.rs"]
mod input;
#[path = "gis/joins_window.rs"]
mod joins_window;
#[path = "shell/keymap.rs"]
pub mod keymap;
#[path = "shell/keys.rs"]
pub mod keys;
#[path = "shell/keytips.rs"]
mod keytips;
#[path = "cad/label_picture.rs"]
mod label_picture;
#[path = "gis/labelling/mod.rs"]
mod labelling;
#[path = "cad/labels/mod.rs"]
pub mod labels;
#[path = "gis/layer_classes.rs"]
mod layer_classes;
#[path = "cad/layer_commands.rs"]
mod layer_commands;
#[path = "gis/layer_create.rs"]
pub mod layer_create;
#[path = "gis/layer_crs.rs"]
mod layer_crs;
#[path = "shell/layer_entries.rs"]
pub mod layer_entries;
#[path = "gis/layer_export.rs"]
mod layer_export;
#[path = "gis/layer_export_extent.rs"]
mod layer_export_extent;
#[path = "gis/layer_fields.rs"]
mod layer_fields;
#[path = "gis/layer_filters.rs"]
mod layer_filters;
#[path = "gis/layer_info.rs"]
mod layer_info;
#[path = "cad/layer_list.rs"]
pub mod layer_list;
#[path = "gis/layer_maplibre.rs"]
mod layer_maplibre;
#[path = "gis/layer_merge.rs"]
mod layer_merge;
#[path = "gis/layer_migrate.rs"]
mod layer_migrate;
#[path = "cad/layer_order.rs"]
mod layer_order;
#[path = "gis/layer_properties.rs"]
mod layer_properties;
#[path = "cad/layer_purge.rs"]
mod layer_purge;
#[path = "gis/layer_qml.rs"]
mod layer_qml;
#[path = "gis/layer_sld.rs"]
mod layer_sld;
#[path = "cad/layer_snap.rs"]
mod layer_snap;
#[path = "cad/layer_states.rs"]
mod layer_states;
#[path = "gis/layer_style_file.rs"]
mod layer_style_file;
#[path = "gis/layer_translate.rs"]
mod layer_translate;
#[path = "cad/layer_tree.rs"]
mod layer_tree;
#[path = "gis/layer_types.rs"]
mod layer_types;
#[path = "cad/layering.rs"]
mod layering;
#[path = "shell/layout.rs"]
pub mod layout;
#[path = "shell/layout_plan.rs"]
pub mod layout_plan;
#[path = "cad/leader_tools.rs"]
mod leader_tools;
#[path = "cad/line_types_window.rs"]
mod line_types_window;
#[path = "shell/locks.rs"]
mod locks;
#[path = "shell/log_plan.rs"]
mod log_plan;
#[path = "cad/map_crs.rs"]
mod map_crs;
#[path = "cad/map_marks.rs"]
mod map_marks;
#[path = "cad/marks.rs"]
pub mod marks;
#[path = "cad/measure_box.rs"]
mod measure_box;
#[path = "shell/message_log.rs"]
mod message_log;
#[path = "shell/modes.rs"]
mod modes;
#[path = "shell/module_parts.rs"]
pub mod module_parts;
// What runs a command (plan/bakim.md BK-32): the row and the family as the shell knows them, and the program's list.
mod command_list;
#[path = "shell/command_rows.rs"]
pub mod command_rows;
// What follows every message (plan/bakim.md BK-33): the hook as the shell knows it, and the program's list of them.
#[path = "shell/after.rs"]
mod after;
mod after_list;
// What a tool asked the host to do once the update is over (plan/bakim.md BK-33).
#[path = "shell/asked.rs"]
pub mod asked;
// The shell's own windows as it knows them (plan/bakim.md BK-30), and the program's list of them.
mod dialog_list;
#[path = "shell/dialogs.rs"]
pub mod dialogs;
#[path = "shell/module_profile.rs"]
pub mod module_profile;
#[path = "shell/module_surfaces.rs"]
pub mod module_surfaces;
#[path = "shell/navigation.rs"]
mod navigation;
#[path = "shell/navigation_cards.rs"]
mod navigation_cards;
#[path = "shell/numbers.rs"]
pub mod numbers;
#[path = "cad/object_info.rs"]
mod object_info;
#[path = "shell/open_report_window.rs"]
mod open_report_window;
#[path = "shell/opening.rs"]
pub mod opening;
#[path = "cad/paragraph_editor.rs"]
mod paragraph_editor;
#[path = "cad/parameters_window/mod.rs"]
mod parameters_window;
#[path = "cad/photo_view.rs"]
mod photo_view;
#[path = "shell/picture.rs"]
pub mod picture;
#[path = "cad/pictures.rs"]
mod pictures;
#[path = "cad/platform_window.rs"]
mod platform_window;
#[path = "shell/point_calc.rs"]
pub mod point_calc;
#[path = "gis/pointclouds/mod.rs"]
pub mod pointclouds;
#[path = "gis/points/mod.rs"]
pub mod points;
#[path = "shell/preview.rs"]
mod preview;
#[path = "gis/processing/mod.rs"]
pub mod processing;
#[path = "shell/program.rs"]
pub mod program;
#[path = "shell/project/mod.rs"]
pub mod project;
#[path = "gis/project_store.rs"]
mod project_store;
#[path = "cad/properties/mod.rs"]
pub mod properties;
#[path = "shell/propose_window.rs"]
pub mod propose_window;
#[path = "shell/python/mod.rs"]
mod python;
#[path = "shell/python_personal.rs"]
mod python_personal;
#[path = "shell/python_setup.rs"]
mod python_setup;
#[path = "gis/rasters/mod.rs"]
mod rasters;
#[path = "shell/recent.rs"]
mod recent;
#[path = "shell/recovery.rs"]
pub mod recovery;
#[path = "shell/review_window.rs"]
pub mod review_window;
#[path = "shell/ribbon_bar.rs"]
mod ribbon_bar;
#[path = "shell/ribbon_keys.rs"]
mod ribbon_keys;
#[path = "shell/ribbon_panels/mod.rs"]
pub mod ribbon_panels;
#[path = "shell/ribbon_plan.rs"]
mod ribbon_plan;
#[path = "shell/ribbon_search.rs"]
pub mod ribbon_search;
#[path = "shell/road_dialog.rs"]
pub mod road_dialog;
#[path = "shell/saving.rs"]
mod saving;
#[path = "shell/scene3d_building.rs"]
pub mod scene3d_building;
#[path = "shell/scene3d_sheet.rs"]
pub mod scene3d_sheet;
#[path = "shell/scene3d_sun.rs"]
pub mod scene3d_sun;
#[path = "shell/scene3d_window.rs"]
pub mod scene3d_window;
#[path = "shell/screen_scale.rs"]
mod screen_scale;
#[path = "cad/search/mod.rs"]
pub mod search;
#[path = "gis/second_crs.rs"]
pub mod second_crs;
#[path = "shell/section_badge.rs"]
mod section_badge;
#[path = "cad/selecting.rs"]
pub mod selecting;
#[path = "cad/selection_chip.rs"]
mod selection_chip;
#[path = "cad/selection_commands.rs"]
mod selection_commands;
#[path = "shell/selection_fit.rs"]
mod selection_fit;
#[path = "cad/selection_roles.rs"]
mod selection_roles;
#[path = "shell/services/mod.rs"]
mod services;
#[path = "shell/settings.rs"]
pub mod settings;
#[path = "shell/settings_keys.rs"]
pub mod settings_keys;
#[path = "shell/settings_look.rs"]
mod settings_look;
#[path = "shell/settings_sections.rs"]
pub mod settings_sections;
#[path = "shell/settings_view.rs"]
pub mod settings_view;
#[path = "cad/sheet_book.rs"]
mod sheet_book;
#[path = "cad/sheet_library.rs"]
mod sheet_library;
#[path = "cad/sheet_model.rs"]
mod sheet_model;
#[path = "cad/sheet_pdf.rs"]
mod sheet_pdf;
#[path = "cad/sheets/mod.rs"]
mod sheets;
#[path = "shell/shortcuts.rs"]
mod shortcuts;
#[path = "cad/snap_cycle.rs"]
mod snap_cycle;
#[path = "cad/snap_menu.rs"]
mod snap_menu;
#[path = "shell/snapshot.rs"]
mod snapshot;
#[path = "gis/source_counts.rs"]
mod source_counts;
#[path = "gis/source_reconcile.rs"]
mod source_reconcile;
#[path = "gis/source_status.rs"]
mod source_status;
#[path = "gis/source_trouble.rs"]
mod source_trouble;
#[path = "gis/sources/mod.rs"]
pub mod sources;
#[path = "shell/split_revision/mod.rs"]
mod split_revision;
#[path = "cad/split_view.rs"]
mod split_view;
#[path = "shell/standard_install.rs"]
mod standard_install;
#[path = "shell/standards.rs"]
pub mod standards;
#[path = "shell/start.rs"]
mod start;
#[path = "gis/statistics/mod.rs"]
pub mod statistics;
#[path = "cad/style/mod.rs"]
pub mod style;
#[path = "cad/style_impact.rs"]
mod style_impact;
#[path = "cad/sub_object.rs"]
mod sub_object;
#[path = "cad/surface_analysis_window.rs"]
mod surface_analysis_window;
#[path = "gis/system_select.rs"]
mod system_select;
#[path = "cad/table_write.rs"]
pub mod table_write;
#[path = "cad/tables/mod.rs"]
pub mod tables;
#[path = "cad/template_editor.rs"]
pub mod template_editor;
#[path = "cad/template_members.rs"]
mod template_members;
#[path = "cad/template_work.rs"]
pub mod template_work;
#[path = "cad/templates.rs"]
mod templates;
#[path = "cad/templates_panel.rs"]
mod templates_panel;
#[path = "gis/temporal/mod.rs"]
mod temporal;
#[path = "cad/terrain_cloud_window.rs"]
mod terrain_cloud_window;
#[path = "cad/terrain_edits.rs"]
mod terrain_edits;
#[path = "cad/terrain_layer.rs"]
mod terrain_layer;
#[path = "cad/terrain_window.rs"]
mod terrain_window;
#[path = "cad/terrain_work.rs"]
pub mod terrain_work;
#[path = "cad/text_field.rs"]
mod text_field;
#[path = "cad/text_file.rs"]
mod text_file;
#[path = "cad/text_tools.rs"]
mod text_tools;
#[path = "shell/toasts.rs"]
mod toasts;
#[path = "gis/topology/mod.rs"]
pub mod topology;
#[path = "shell/traces/mod.rs"]
pub mod traces;
#[path = "cad/tracking.rs"]
mod tracking;
#[path = "cad/typed_names.rs"]
mod typed_names;
#[path = "cad/ucs.rs"]
mod ucs;
#[path = "shell/usage.rs"]
mod usage;
#[path = "cad/vertices/mod.rs"]
pub mod vertices;
#[path = "shell/view.rs"]
pub mod view;
#[path = "cad/view_commands.rs"]
mod view_commands;
#[path = "cad/view_place.rs"]
mod view_place;
#[path = "shell/viewport/mod.rs"]
pub mod viewport;
#[path = "cad/views.rs"]
pub mod views;
#[path = "cad/views_recipe.rs"]
mod views_recipe;
#[path = "shell/zoning_badge.rs"]
pub mod zoning_badge;

#[path = "cad/scene_browse.rs"]
mod scene_browse;

mod launch;
pub use launch::{all_in_one, module_program, program_main};

#[cfg(target_os = "macos")]
#[path = "shell/accessibility.rs"]
mod accessibility;
