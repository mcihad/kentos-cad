//! The plotter's tests: one binary (docs/adr/0170), each file a module.

#[path = "../support/files.rs"]
mod files;
#[path = "../support/legend_drawing.rs"]
mod legend_drawing;

mod book;
mod model_plot;
mod output;
mod ramp_levels;
mod stair_levels;
mod viewport_layers;
mod viewport_levels;
mod viewport_view_cut;

mod viewport_annotations;

mod multipage_sets;

mod page_setups;

mod plot_ink;

mod document_quality;

mod preview;

mod calibration;
mod coordinate_facts;

mod drawing_set;

mod source_snapshot;

mod block_text_colours;
mod curve_dashes;
mod dots;
mod line_look_order;
mod line_types;
mod missing_symbols;
mod preflight_legend;
mod shx_texts;
mod table_styles;
