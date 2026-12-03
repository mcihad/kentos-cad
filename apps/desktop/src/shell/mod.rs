//! The shell layer's modules (plan/bakim.md BK-34): the window, its panels and menus, the files, the cloud, the
//! extensions, and what every project's program shares. Each is named from the crate's root as before (`crate::app` is
//! this module's `app`): lib.rs re-exports what is declared here.
//!
//! A new file of the layer is declared here, in its place by name. A module is `pub(crate)` unless a module's
//! package or a program reads it (`pub`).

#[cfg(target_os = "macos")]
pub(crate) mod accessibility;
// Memory a large job freed, given back to the system (plan/render.md RM-19).
pub mod active_level;
// What follows every message (plan/bakim.md BK-33): the hook as the shell knows it, and the program's list of them.
pub(crate) mod after;
pub(crate) mod aids;
pub(crate) mod alias_profile;
pub mod app;
pub mod app_menu;
pub mod appearance;
pub mod approved_layer;
// What a tool asked the host to do once the update is over (plan/bakim.md BK-33).
pub mod asked;
// Asistan: the user's own AI agent (docs/adr/8056 §4).
pub(crate) mod assistant;
pub(crate) mod attachments;
pub(crate) mod attachments_cloud;
pub(crate) mod band_ghosts;
pub(crate) mod bond_notice;
pub mod bottom;
pub mod catalog;
pub(crate) mod catalog_report_window;
pub(crate) mod clean_report_window;
pub mod cloud;
pub(crate) mod command_bar;
pub mod command_rows;
pub(crate) mod dialog_sizes;
pub mod dialogs;
pub(crate) mod doc_tabs;
pub mod document;
pub mod exchange;
pub(crate) mod exchange_check_window;
// Eklentiler: the user's extension registry, its manager and what the extensions add (docs/adr/8057 §3).
pub(crate) mod about;
pub(crate) mod extensions;
pub(crate) mod fixture_search;
pub(crate) mod give_back;
pub mod glyph_layer;
pub mod gpu_frame;
pub(crate) mod grids;
pub mod icons;
pub mod ifc_facts;
pub mod ifc_viewer;
pub(crate) mod input;
pub mod keymap;
pub mod keys;
pub(crate) mod keytips;
pub(crate) mod last_views;
pub mod layer_entries;
pub mod layout;
pub mod layout_plan;
pub(crate) mod locks;
pub(crate) mod log_plan;
pub(crate) mod message_log;
pub mod mixed_notice;
pub(crate) mod modes;
pub(crate) mod module_names;
pub mod module_parts;
pub mod module_profile;
pub mod module_surfaces;
pub(crate) mod navigation;
pub(crate) mod navigation_cards;
pub(crate) mod navigator;
pub mod numbers;
pub(crate) mod office_palettes;
pub(crate) mod open_health;
pub(crate) mod open_report_window;
pub mod opening;
pub(crate) mod overlap_layers_window;
pub mod picture;
pub mod point_calc;
pub(crate) mod preview;
pub mod program;
pub mod project;
pub mod propose_window;
pub(crate) mod python;
pub(crate) mod python_personal;
pub(crate) mod python_setup;
pub(crate) mod recent;
pub(crate) mod recover_file;
pub mod recovery;
pub mod review_window;
pub(crate) mod ribbon_bar;
pub(crate) mod ribbon_keys;
pub mod ribbon_panels;
pub(crate) mod ribbon_plan;
pub mod ribbon_search;
pub mod road_dialog;
pub(crate) mod saving;
pub mod scene3d_building;
pub mod scene3d_sheet;
pub mod scene3d_sun;
pub mod scene3d_window;
pub(crate) mod screen_scale;
pub(crate) mod section_badge;
pub(crate) mod selection_fit;
pub(crate) mod services;
pub mod settings;
pub mod settings_keys;
pub(crate) mod settings_look;
pub mod settings_sections;
pub mod settings_view;
pub(crate) mod shortcuts;
pub(crate) mod snapshot;
pub(crate) mod split_revision;
pub(crate) mod standard_install;
pub mod standards;
pub(crate) mod start;
pub(crate) mod toasts;
pub mod tool_settings;
pub mod traces;
pub mod underlay_model;
pub mod unsaved_close;
pub(crate) mod usage;
pub mod view;
pub mod viewport;
pub(crate) mod window_pick;
pub mod windows;
// Çalışan işler: the background work in one list, whoever started it (docs/adr/8057 §102).
pub(crate) mod works;
pub mod zoning_badge;
