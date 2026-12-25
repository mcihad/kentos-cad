//! The catalog's commands of layers, styles, standards, sheets, attachments and imports (docs/adr/0013): `descriptors` lists them in the catalog's order, each
//! command's descriptor is a function of its own named after the command.

use super::*;

mod attachments;
mod imports;
mod layers;
mod sheets;
mod standards;

pub(super) fn descriptors() -> Vec<CommandDescriptor> {
    vec![
        layers::cad_layers_edit(),
        layers::cad_layers_set(),
        layers::cad_layers_states(),
        layers::cad_layers_find(),
        layers::cad_layers_translate(),
        standards::cad_line_types_edit(),
        standards::cad_hatch_patterns_edit(),
        standards::cad_library_edit(),
        standards::cad_styles_impact(),
        standards::cad_standards_resolve(),
        standards::cad_standards_palettes(),
        standards::cad_standards_install(),
        standards::cad_standards_exceptions(),
        standards::cad_standards_conflicts(),
        standards::cad_standards_check(),
        standards::cad_standards_apply(),
        standards::cad_styles_edit(),
        sheets::cad_settings_set(),
        sheets::cad_ucs_set(),
        sheets::cad_views_edit(),
        attachments::cad_attachments_inspect(),
        attachments::cad_photos_edit(),
        sheets::cad_units_change(),
        imports::file_import_pdf(),
        imports::file_import_dxf(),
        imports::file_import_dwg(),
        imports::file_import_ncz(),
        sheets::cad_sheets_create(),
        sheets::cad_sheets_fit(),
        sheets::cad_sheets_levels(),
        sheets::cad_sheets_details(),
        standards::cad_plotstyles_import(),
        sheets::cad_sheets_edit(),
    ]
}
