//! The command registry's part of architecture's commands (docs/adr/8054 §9): each command with its handler's module.
//! How a part is read is in core/dispatch.rs.

/// Architecture's commands.
#[doc(hidden)]
#[macro_export]
macro_rules! arch_commands {
    ($command:expr, $then:ident, $else:expr) => {
        $crate::command_rows!(
            arch_arm, $command, $then, $else;
            CAD_ARCH_IFC => arch_ifc;
            CAD_IFC_INSPECT => ifc_inspect;
            CAD_IFC_COMPARE => ifc_compare;
            CAD_BCF_WRITE => bcf_exchange::write;
            CAD_BCF_READ => bcf_exchange::read;
            CAD_WALLS_CREATE => walls_create;
            CAD_WALLS_RECTANGLE => walls_rectangle;
            CAD_WALLS_PARTITION => walls_partition;
            CAD_WALLS_FROM_LINES => walls_from_lines;
            CAD_ARCH_RECOGNIZE => arch_recognize;
            CAD_WALLS_EDIT => walls_edit;
            CAD_WALLS_JOINS => walls_joins;
            CAD_OPENINGS_CREATE => openings_create;
            CAD_OPENINGS_EDIT => openings_edit;
            CAD_OPENING_TYPES_EDIT => opening_types_edit;
            CAD_MATERIALS_EDIT => materials_edit;
            CAD_ELEMENT_TYPES_EDIT => element_types_edit;
            CAD_OPENINGS_QUERY => openings_query;
            CAD_MODULES_EDIT => modules_edit;
            CAD_MODULES_QUERY => modules_query;
            CAD_OPTIONS_EDIT => options_edit;
            CAD_OPTIONS_QUERY => options_query;
            CAD_ELEVATIONS_EDIT => elevations_edit;
            CAD_ELEVATIONS_QUERY => elevations_query;
            CAD_SECTIONS_EDIT => sections_edit;
            CAD_SECTIONS_QUERY => sections_query;
            CAD_OPENINGS_DISTANCES => openings_distances;
            CAD_WALLS_DISTANCES => walls_distances;
            CAD_ARCH_AUDIT => arch_audit;
            CAD_ARCH_WALK => arch_walk;
            CAD_ARCH_EXCEPTIONS => arch_exceptions;
            CAD_CASEWORK_RUN => casework_run;
            CAD_CASEWORK_EDIT => casework_edit;
            CAD_CASEWORK_QUERY => casework_query;
            CAD_LEVELS_ASSIGN => levels_assign;
            CAD_ARCH_PERFORMANCE => arch_performance;
            CAD_FORM_ANSWER => arch_form_answers;
            CAD_DELIVERY_EDIT => delivery_edit;
            CAD_UNDERLAY_EDIT => underlay_edit;
            CAD_UNDERLAY_CHECK => underlay_check;
            CAD_ZONING_PARCEL => zoning_parcel;
            CAD_NORTH_CREATE => north;
            CAD_REVISIONS_MARK => revisions;
            CAD_LEGENDS_MATERIALS => legends;
            CAD_LEGENDS_COLORS => color_legend;
            CAD_ARCH_ESCAPES => fire_marks;
            CAD_ARCH_SHADOWS => shadows;
            CAD_SITE_SET => site_set;
            CAD_SHEETS_PERMIT => sheets_permit;
            CAD_SPACES_CREATE => spaces_create;
            CAD_SLABS_CREATE => slabs_create;
            CAD_SLABS_EDIT => slabs_edit;
            CAD_SPACES_DISCOVER => spaces_discover;
            CAD_SPACES_NUMBER => spaces_number;
            CAD_SPACES_SEPARATORS => spaces_separators;
            CAD_ROOFS_CREATE => roofs_create;
            CAD_ARCH_EDIT => arch_edit;
            CAD_TAGS_CREATE => tags_create;
            CAD_TAGS_CHECK => tags_check;
            CAD_TAGS_EDIT => tags_edit;
            CAD_VIEWMARKS_CREATE => viewmarks_create;
            CAD_VIEWMARKS_EDIT => viewmarks_edit;
            CAD_VIEWMARKS_REFERENCES => viewmarks_references;
            CAD_SPACES_FINISH => spaces_finish;
            CAD_TEMPLATES_APPLY => templates_apply;
            CAD_SCHEDULES_CREATE => schedules_create;
            CAD_SCHEDULES_EDIT => schedules_edit;
            CAD_SCHEDULES_QUERY => schedules_query;
            CAD_SPACES_EDIT => spaces_edit;
            CAD_PROGRAM_EDIT => program_edit;
            CAD_PROGRAM_CHECK => program_check;
            CAD_SPACES_QUANTITIES => spaces_quantities;
            CAD_VIEWS_EDIT => views_edit;
            CAD_REVIEW_NOTES_EDIT => review_notes;
            CAD_REVIEW_NOTES_LIST => review_notes::list_cmd;
            // The building elements (moved from the core's part, docs/adr/8056 §1: they are architecture's).
            CAD_COLUMNS_DISTANCES => columns_distances;
            CAD_GRIDS_CREATE => grids_create;
            CAD_COLUMNS_CREATE => columns_create;
            CAD_STAIRS_CREATE => stairs_create;
            CAD_RAMPS_CREATE => ramps_create;
            CAD_BEAMS_CREATE => beams_create;
            CAD_RAILINGS_CREATE => railings_create;
            CAD_MASSES_CREATE => masses_create;
        )
    };
}

/// One arm: the handler with `mod-arch` (docs/adr/8054 §11), else the answer that this build leaves architecture's commands
/// out. The handler's module is never named in a build without it.
#[cfg(feature = "mod-arch")]
#[doc(hidden)]
#[macro_export]
macro_rules! arch_arm {
    ($then:ident, $handler:tt, $input:ty) => {
        $crate::built_arm!($then, $handler, $input)
    };
}
#[cfg(not(feature = "mod-arch"))]
#[doc(hidden)]
#[macro_export]
macro_rules! arch_arm {
    ($then:ident, $handler:tt, $input:ty) => {
        $then!(@left_out "mimari")
    };
}
