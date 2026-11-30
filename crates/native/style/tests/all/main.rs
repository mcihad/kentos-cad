//! The style crate's integration tests as one binary: every module is a test
//! file of its own, the ones run alone (by `--test`) beside this folder.
//! One binary links once where each file was linked on its own.

mod bohhbuy_library;
mod bound_legend;
mod classify;
mod designer;
mod general_library;
mod generator_timing;
mod kstil;
mod legend;
mod line_type_timing;
mod mpyy_profile;
mod object_templates;
mod own_symbol_seen_through;
mod phases;
mod renderer_timing;
mod table_lines;
mod tally;
mod template_form;
mod units;
mod wall_views;
mod weight_caps;
mod wide_block_paths;
