//! Versioned KentOS contracts (CLAUDE.md §14): the shapes that cross a
//! boundary between the programs and stored files.
//! They are defined once, here.
//!
//! The `schema` feature (on by default) derives JSON Schema for every
//! contract type; the product command catalog (`catalog`, docs/adr/0013) is
//! built from it.
//!
//! `settings` (docs/adr/0023) is the typed settings schema and the rules every
//! host validates, resolves and stores settings by.
//!
//! Rules (docs/adr/0002-contracts-fixtures.md):
//! - every stored or sent document carries `format` and `version`; readers
//!   reject versions they do not know instead of guessing;
//! - geometry is float64 and lossless (arcs, bulges, holes are kept);
//! - the style engine's own types (renderers, library items) are opaque JSON
//!   in v1 and become typed when the style core moves to Rust.

// A value most objects leave at its default, held apart.
#[path = "core/annotation.rs"]
pub mod annotation;
#[path = "core/annotation_scale.rs"]
pub mod annotation_scale;
#[path = "core/annotative.rs"]
pub mod annotative;
#[path = "arch/arch.rs"]
pub mod arch;
#[path = "arch/arch_elements.rs"]
pub mod arch_elements;
#[path = "arch/arch_modules.rs"]
pub mod arch_modules;
#[path = "arch/arch_options.rs"]
pub mod arch_options;
#[path = "arch/arch_tags.rs"]
pub mod arch_tags;
#[path = "core/assets.rs"]
pub mod assets;
#[path = "core/assoc_array.rs"]
pub mod assoc_array;
#[path = "core/attachment.rs"]
pub mod attachment;
#[path = "arch/beam.rs"]
pub mod beam;
#[path = "core/block_dynamic.rs"]
pub mod block_dynamic;
#[path = "core/blocks.rs"]
pub mod blocks;
#[path = "core/cad.rs"]
pub mod cad;
#[path = "core/cad_array.rs"]
pub mod cad_array;
#[path = "core/cad_blocks.rs"]
pub mod cad_blocks;
#[path = "core/cad_edit.rs"]
pub mod cad_edit;
#[path = "core/cad_properties.rs"]
pub mod cad_properties;
#[path = "core/cad_ucs.rs"]
pub mod cad_ucs;
#[path = "core/cad_views.rs"]
pub mod cad_views;
#[path = "core/canonical.rs"]
pub mod canonical;
#[path = "arch/casework.rs"]
pub mod casework;
#[path = "core/catalog.rs"]
pub mod catalog;
#[path = "core/change_effects.rs"]
pub mod change_effects;
#[path = "core/codes.rs"]
pub mod codes;
#[path = "core/command.rs"]
pub mod command;
#[path = "core/command_call.rs"]
pub mod command_call;
#[path = "core/constraint_expr/mod.rs"]
pub mod constraint_expr;
#[path = "core/constraints.rs"]
pub mod constraints;
#[path = "arch/covering.rs"]
pub mod covering;
#[path = "map/crs.rs"]
pub mod crs;
#[path = "arch/deliveries.rs"]
pub mod deliveries;
#[path = "core/derivation.rs"]
pub mod derivation;
#[path = "core/dimension_set.rs"]
pub mod dimension_set;
#[path = "core/document.rs"]
pub mod document;
#[path = "arch/ek4.rs"]
pub mod ek4;
#[path = "arch/element_types.rs"]
pub mod element_types;
#[path = "map/heights.rs"]
pub mod heights;
#[path = "core/images.rs"]
pub mod images;
#[path = "core/inserts_clip.rs"]
pub mod inserts_clip;
#[path = "arch/land_share.rs"]
pub mod land_share;
#[path = "core/lean.rs"]
pub mod lean;
#[path = "core/line_types.rs"]
pub mod line_types;
#[path = "core/line_weights.rs"]
pub mod line_weights;
#[path = "arch/mass.rs"]
pub mod mass;
#[path = "arch/materials.rs"]
pub mod materials;
#[path = "arch/member.rs"]
pub mod member;
#[path = "arch/opening.rs"]
pub mod opening;
#[path = "arch/opening_types.rs"]
pub mod opening_types;
#[path = "arch/package_review.rs"]
pub mod package_review;
#[path = "core/particulars.rs"]
pub mod particulars;
#[path = "arch/performance.rs"]
pub mod performance;
#[path = "core/point_xy.rs"]
mod point_xy;
#[path = "arch/program.rs"]
pub mod program;
#[path = "arch/program_share.rs"]
pub mod program_share;
#[path = "arch/project_standards.rs"]
pub mod project_standards;
#[path = "arch/railing.rs"]
pub mod railing;
#[path = "gis/raster_georef.rs"]
pub mod raster_georef;
#[path = "arch/review_notes.rs"]
pub mod review_notes;
pub mod road;
#[path = "arch/roof.rs"]
pub mod roof;
#[path = "arch/slab.rs"]
pub mod slab;
#[path = "arch/space.rs"]
pub mod space;
#[path = "arch/standard_exceptions.rs"]
pub mod standard_exceptions;
#[path = "core/table_style_defs.rs"]
pub mod table_style_defs;
#[path = "arch/underlays.rs"]
pub mod underlays;
#[path = "core/xref.rs"]
pub mod xref;
// The drawing's typeface: KentOS's own faces or a fonts folder's family (docs/adr/9313).
#[path = "core/audit_job.rs"]
pub mod audit_job;
#[path = "core/drawing_font.rs"]
pub mod drawing_font;
#[path = "core/encoding.rs"]
pub mod encoding;
#[path = "core/entity.rs"]
pub mod entity;
#[path = "core/entity_arch.rs"]
mod entity_arch;
#[path = "core/extraction.rs"]
pub mod extraction;
#[path = "core/fields.rs"]
pub mod fields;
#[path = "core/file_exchange.rs"]
pub mod file_exchange;
#[path = "core/file_export.rs"]
pub mod file_export;
#[path = "core/file_import.rs"]
pub mod file_import;
#[path = "core/file_package.rs"]
pub mod file_package;
#[path = "core/file_pdf.rs"]
pub mod file_pdf;
#[path = "core/file_preflight.rs"]
pub mod file_preflight;
#[path = "core/file_publish.rs"]
pub mod file_publish;
#[path = "core/formats.rs"]
pub mod formats;
#[path = "core/hatch.rs"]
pub mod hatch;
#[path = "core/identity.rs"]
pub mod identity;
#[path = "core/image.rs"]
pub mod image;
#[path = "core/layer.rs"]
pub mod layer;
#[path = "gis/layer_compose.rs"]
pub mod layer_compose;
#[path = "core/look.rs"]
pub mod look;
#[path = "core/nurbs.rs"]
pub mod nurbs;
#[path = "gis/pointcloud.rs"]
pub mod pointcloud;
#[path = "core/project_type.rs"]
pub mod project_type;
#[path = "gis/raster.rs"]
pub mod raster;
#[path = "arch/schedule.rs"]
pub mod schedule;
#[path = "core/settings/mod.rs"]
pub mod settings;
#[path = "core/shape_resource.rs"]
pub mod shape_resource;
#[path = "core/sheets.rs"]
pub mod sheets;
#[path = "core/style.rs"]
pub mod style;
#[path = "core/subref.rs"]
pub mod subref;
#[path = "core/table.rs"]
pub mod table;
#[path = "core/table_cells.rs"]
pub mod table_cells;
#[path = "core/table_formula.rs"]
pub mod table_formula;
#[path = "core/text_field.rs"]
pub mod text_field;
#[path = "core/ui_catalog.rs"]
pub mod ui_catalog;
#[path = "core/units.rs"]
pub mod units;
#[path = "core/variables.rs"]
pub mod variables;
#[path = "arch/viewmark.rs"]
pub mod viewmark;

pub use annotation::*;
pub use annotation_scale::*;
pub use annotative::*;
pub use arch::*;
pub use arch_elements::*;
pub use arch_modules::*;
pub use arch_options::*;
pub use arch_tags::*;
pub use assets::*;
pub use assoc_array::*;
pub use attachment::*;
pub use beam::*;
pub use block_dynamic::*;
pub use cad::*;
pub use cad_array::*;
pub use cad_blocks::*;
pub use cad_edit::*;
pub use cad_properties::*;
pub use cad_ucs::*;
pub use cad_views::*;
pub use casework::*;
pub use catalog::*;
pub use change_effects::{CHANGE_EFFECTS, CatalogEffect, ChangeEffect, EffectPart, EffectUndo};
pub use command::*;
pub use command_call::*;
pub use constraint_expr::*;
pub use constraints::*;
pub use covering::*;
pub use crs::*;
pub use deliveries::*;
pub use derivation::*;
pub use dimension_set::*;
pub use document::*;
pub use ek4::*;
pub use element_types::*;
pub use entity::*;
pub use fields::*;
pub use file_exchange::*;
pub use file_export::*;
pub use file_import::*;
pub use file_package::*;
pub use file_pdf::*;
pub use file_preflight::*;
pub use file_publish::*;
pub use heights::*;
pub use images::*;
pub use inserts_clip::*;
pub use land_share::*;
pub use lean::{Lean, LeanDefault};
pub use line_types::*;
pub use mass::*;
pub use materials::*;
pub use member::*;
pub use opening::*;
pub use opening_types::*;
pub use package_review::*;
pub use performance::*;
pub use program::*;
pub use program_share::*;
pub use project_standards::*;
pub use railing::*;
pub use raster_georef::*;
pub use review_notes::*;
pub use road::*;
pub use roof::*;
pub use slab::*;
pub use space::*;
pub use standard_exceptions::*;
pub use table_style_defs::*;
pub use text_field::*;
pub use underlays::*;
pub use xref::*;
#[path = "core/file_cad.rs"]
mod file_cad;
pub use file_cad::*;
pub use formats::*;
pub use hatch::*;
pub use identity::*;
pub use image::*;
pub use layer::*;
pub use layer_compose::*;
pub use look::*;
pub use nurbs::*;
pub use pointcloud::*;
pub use project_type::*;
pub use raster::*;
pub use settings::*;
pub use sheets::*;
pub use style::*;
pub use subref::*;
#[path = "core/dimension_options.rs"]
pub mod dimension_options;
pub use dimension_options::*;
pub use extraction::*;
pub use particulars::{CUT_PARTICULAR, PERSONAL_PARTICULARS};
pub use schedule::*;
pub use table::*;
pub use table_cells::*;
pub use ui_catalog::*;
pub use variables::*;
pub use viewmark::*;

/// Version of this set of contracts, reported by the API's health endpoint.
pub const CONTRACTS_VERSION: u32 = 1;

#[path = "core/tool_layers.rs"]
pub mod tool_layers;
pub use line_weights::{Pen, pens_problem};
pub use tool_layers::{AnnotationTool, ToolLayer, tool_layer, tool_layers_problem};
#[path = "core/paper_scale.rs"]
mod paper_scale;
pub use paper_scale::PaperScaleRatio;

#[path = "core/sheet_info.rs"]
mod sheet_info;
pub use sheet_info::DrawingInfo;

#[path = "core/derived_entities.rs"]
mod derived_entities;
pub use derived_entities::DerivedEntitiesPlan;
