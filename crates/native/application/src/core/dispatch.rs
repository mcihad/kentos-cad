//! The command registry's part of the drawing's core commands (docs/adr/8054 §9), and what the five parts share.
//!
//! A part lists each of its commands with its handler: `ID => the handler's module, from this crate's root;`. That is
//! all a part says of a command: its input type is the table of commands' (`kentos_commands::inputs`). `X_commands!`
//! calls `$then!(handler, InputType)` for the command named, where `handler` is the module with the command's
//! `validate`, `plan` and `execute`; in a build without the command's discipline (docs/adr/8054 §11) it calls
//! `$then!(@left_out "the module's name")`; for another id it gives `$else`.
//!
//! The parts are exported for the two that walk them: the registry (core/registry.rs) and the fixture runner of this
//! crate's tests, which runs every shared case through the same rows ([`by_command`]).

/// The drawing's core commands, every module's.
#[doc(hidden)]
#[macro_export]
macro_rules! core_commands {
    ($command:expr, $then:ident, $else:expr) => {
        $crate::command_rows!(
            core_arm, $command, $then, $else;
            CAD_POLYGON_CREATE => polygon;
            CAD_LINE_CREATE => line;
            CAD_POLYLINE_CREATE => polyline;
            CAD_ENTITIES_DELETE => delete;
            CAD_POINT_CREATE => point;
            CAD_SYMBOLS_PLACE => symbols_place;
            CAD_DONUT_CREATE => donut_create;
            CAD_CIRCLE_CREATE => circle;
            CAD_ARC_CREATE => arc;
            CAD_ENTITIES_TRANSFORM => transform;
            CAD_ENTITIES_EDIT => edit;
            CAD_ENTITIES_ARRAY => array;
            CAD_ENTITIES_CREATE => create;
            CAD_ENTITIES_SET => set;
            CAD_BLOCKS_DEFINE => blocks_define;
            CAD_BLOCKS_EDIT => blocks_edit;
            FILE_IMPORT_LANDXML => file_import_landxml;
            CAD_ENTITIES_GRADE => entities_grade;
            CAD_ENTITIES_RAISE => entities_raise;
            CAD_ENTITIES_DRAPE => entities_drape;
            CAD_PROFILES_COMPARE => profiles_compare;
            CAD_PROFILES_CARRY => profiles_carry;
            CAD_ENTITIES_OFFSET => offset;
            CAD_POINTS_CONSTRUCT => points_construct;
            CAD_CURVES_CONSTRUCT => curves_construct;
            CAD_SNAP_FIND => snap_find;
            CAD_ENTITIES_ISOLATE => entities_select::isolation;
            CAD_ENTITIES_SELECT => entities_select;
            CAD_ENTITIES_PICK => entities_pick;
            CAD_ENTITIES_RELATE => entities_relate;
            CAD_CRS_TRANSFORM => crs_transform;
            CAD_ENTITIES_VERTEX => entities_vertex;
            CAD_RECTANGLE_CREATE => rectangle_create;
            CAD_POLYGON_REGULAR => polygon_regular;
            CAD_SECTOR_CREATE => sector_create;
            CAD_REVCLOUD_CREATE => revcloud_create;
            CAD_ENTITIES_ADJOIN => adjoin_cmd;
            CAD_CONSTRUCTIONS_CREATE => constructions;
            CAD_AREAS_EDIT => areas;
            CAD_ANNOTATIONS_WRITE => annotations_write;
            CAD_OBJECTS_DERIVE => objects_derive;
            CAD_SHAPES_EDIT => shape_edits;
            CAD_NURBS_CREATE => nurbs;
            CAD_SHEETS_SET => sheets_set;
            CAD_NAVIGATOR_READ => navigator;
            CAD_XREFS_EDIT => xrefs_edit;
            CAD_XREFS_LIST => xrefs_list;
            CAD_ASSETS_CHECK => assets_check;
            CAD_INSERTS_CLIP => inserts_clip;
            CAD_EXTRACT_RUN => extract_run;
            CAD_EXTRACT_TABLE => extract_table;
            CAD_ANNOTATIONS_SCALES => annotations_scales;
            CAD_ENTITIES_ORDER => entities_order;
            CAD_ENTITIES_FLATTEN => entities_flatten;
            CAD_UCS_SET => ucs_set;
            CAD_ENTITIES_TRIM => entities_trim;
            CAD_ENTITIES_EXTEND => entities_extend;
            CAD_ENTITIES_FILLET => entities_fillet;
            CAD_ENTITIES_CHAMFER => entities_chamfer;
            CAD_ENTITIES_STRETCH => stretch;
            CAD_ENTITIES_BREAK => entities_break;
            CAD_ENTITIES_JOIN => entities_join;
            CAD_ENTITIES_REVERSE => entities_reverse;
            CAD_ENTITIES_LENGTHEN => entities_lengthen;
            CAD_DRAWING_INSPECT => drawing_inspect;
            CAD_ARRAYS_FIND => arrays_find;
            CAD_ARRAYS_ADOPT => arrays_adopt;
            CAD_ARRAYS_EDIT => arrays_edit;
            CAD_CONSTRAINTS_EDIT => constraints_edit;
            CAD_CONSTRAINTS_QUERY => constraints_query;
            CAD_PARAMETERS_EDIT => parameters_edit;
            CAD_ENTITIES_EXPLODE => entities_explode;
            CAD_CURVES_EDIT => curves_edit;
            CAD_ENTITIES_MATCH => entities_match;
            CAD_ENTITIES_CLEANUP => entities_cleanup;
            CAD_DRAWING_AUDIT => drawing_audit;
            CAD_DRAWING_COMPARE => drawing_compare;
            CAD_DRAWING_TAKE => drawing_take;
            CAD_DRAWING_REPAIR => drawing_repair;
            CAD_ENTITIES_COPY => entities_copy;
            CAD_ENTITIES_PASTE => entities_paste;
            CAD_ENTITIES_DIVIDE => divide;
            CAD_ENTITIES_BOUNDARY => entities_boundary;
            CAD_ENTITIES_HATCH => entities_hatch;
            CAD_DIMENSIONS_REASSOCIATE => dimensions_reassociate;
            CAD_DIMENSIONS_CREATE => dimensions_create;
            CAD_DIMENSIONS_INTERIOR => dimensions_interior;
            CAD_DIMENSION_SETS_CREATE => dimension_sets_create;
            CAD_DIMENSION_SETS_EDIT => dimension_sets_edit;
            CAD_DIMENSION_SETS_QUERY => dimension_sets_query;
            CAD_DIMENSIONS_EDIT => dimensions_edit;
            CAD_DIMENSIONS_QUERY => dimensions_query;
            CAD_FONTS_REPORT => fonts_report;
            CAD_LEADERS_EDIT => leaders_edit;
            CAD_HATCHES_EDIT => hatches_edit;
            CAD_TABLES_EDIT => tables_edit;
            CAD_TEXTS_EDIT => texts_edit;
            CAD_TEXTS_CHECK => texts_check;
            CAD_LABELS_PIN => labels_pin;
            CAD_LABELS_REPORT => labels_report;
            CAD_STANDARDS_CHECK => standards::check;
            CAD_STANDARDS_CONFLICTS => standards::conflicts;
            CAD_STANDARDS_INSTALL => standards_install;
            CAD_STANDARDS_EXCEPTIONS => standards_exceptions;
            CAD_STANDARDS_RESOLVE => standards::resolve;
            CAD_STANDARDS_PALETTES => standards_palettes;
            CAD_STANDARDS_APPLY => standards::apply;
            CAD_PROFILES_APPLY => profiles::apply;
            CAD_PROFILES_CHECK => profiles::check;
            CAD_PROFILES_IMPORT => profile_files::import;
            CAD_PROFILES_LIST => profile_files::list;
            CAD_PROFILES_MIGRATE => profile_files::migrate;
            CAD_PROFILES_REMOVE => profile_files::remove;
            CAD_PROFILES_NAMES => profiles_names;
            CAD_LINE_TYPES_EDIT => line_types_edit;
            CAD_HATCH_PATTERNS_EDIT => hatch_patterns_edit;
            CAD_LIBRARY_EDIT => library_edit;
            CAD_STYLES_IMPACT => styles_impact;
            CAD_BLOCKS_INSERT => blocks_insert;
            CAD_BLOCKS_REPLACE => blocks_replace;
            CAD_BLOCKS_QUERY => blocks_query;
            CAD_BLOCKS_FIND => blocks_find;
            CAD_BLOCKS_CONVERT => blocks_convert;
            CAD_BLOCKS_PARAMETERS => block_params;
            CAD_BLOCKS_PROXY => blocks_proxy;
            CAD_BLOCKS_FREEZE => blocks_freeze;
            FILE_IMPORT_BLOCK => file_import_block;
            CAD_STYLES_EDIT => styles_edit;
            CAD_SETTINGS_SET => settings_set;
            CAD_UNITS_CHANGE => units_change;
            FILE_IMPORT_DXF => file_import;
            FILE_IMPORT_DWG => file_import_dwg;
            FILE_IMPORT_NCZ => file_import_ncz;
            FILE_IMPORT_GPKG => file_import_gpkg;
            FILE_IMPORT_CSV => file_import_csv;
            FILE_IMPORT_FGB => file_import_fgb;
            FILE_IMPORT_PARQUET => file_import_parquet;
            FILE_IMPORT_GML => file_import_gml;
            FILE_IMPORT_SHP => file_import_shp;
            FILE_IMPORT_GEOJSON => file_import_geojson;
            FILE_IMPORT_KML => file_import_kml;
            FILE_IMPORT_PDF => file_import_pdf;
            CAD_SHEETS_CREATE => sheets_create;
            CAD_SHEETS_FIT => sheets_fit;
            CAD_SHEETS_LEVELS => sheets_levels;
            CAD_SHEETS_DETAILS => sheets_details;
            CAD_PLOTSTYLES_IMPORT => plot_styles_import;
            CAD_SHEETS_EDIT => sheets_edit;
            CAD_CHANGESET_APPLY => changeset;
        )
    };
}

/// A part's rows as a `match`: a command's id gives its arm (`$arm`, the part's), another id gives `$else`.
#[doc(hidden)]
#[macro_export]
macro_rules! command_rows {
    ($arm:ident, $command:expr, $then:ident, $else:expr; $($id:ident => $($handler:ident)::+;)*) => {
        match $command {
            $(kentos_commands::$id => {
                $crate::$arm!($then, [$($handler)::+], kentos_commands::inputs::$id)
            })*
            _ => $else,
        }
    };
}

/// An arm of a command this build runs: `$then!(handler, InputType)`, `handler` being the command's module.
#[doc(hidden)]
#[macro_export]
macro_rules! built_arm {
    ($then:ident, [$($handler:tt)+], $input:ty) => {{
        #[allow(unused_imports)]
        use $crate::$($handler)+ as handler;
        $then!(handler, $input)
    }};
}

/// Calls `$then!(handler, InputType)` for the command named `$command`: `handler` is the module with the command's
/// `validate`, `plan` and `execute`, `InputType` its input's type. For a command of a discipline this build leaves out
/// (docs/adr/8054 §11) it calls `$then!(@left_out "the module's name")`; for a name that is no command's it gives
/// `$else`. The disciplines' parts are asked in turn (docs/adr/8054 §9): core, architecture, mapping, GIS, road.
#[macro_export]
macro_rules! by_command {
    ($command:expr, $then:ident, $else:expr) => {
        $crate::core_commands!(
            $command,
            $then,
            $crate::arch_commands!(
                $command,
                $then,
                $crate::map_commands!(
                    $command,
                    $then,
                    $crate::gis_commands!(
                        $command,
                        $then,
                        $crate::road_commands!($command, $then, $else)
                    )
                )
            )
        )
    };
}

/// One arm of the core's part: the handler; for the two commands that drape onto or read a terrain surface, the
/// handler only where the build has terrains ([`terrain_arm`]).
#[doc(hidden)]
#[macro_export]
macro_rules! core_arm {
    ($then:ident, [file_import_landxml], $input:ty) => {
        $crate::terrain_arm!($then, [file_import_landxml], $input)
    };
    ($then:ident, [entities_drape], $input:ty) => {
        $crate::terrain_arm!($then, [entities_drape], $input)
    };
    ($then:ident, $handler:tt, $input:ty) => {
        $crate::built_arm!($then, $handler, $input)
    };
}

/// A core command that drapes onto or reads a terrain surface (TIN): with road design or mapping (feature `terrain`,
/// docs/adr/8054 §11), else the answer that this build has none.
#[cfg(feature = "terrain")]
#[doc(hidden)]
#[macro_export]
macro_rules! terrain_arm {
    ($then:ident, $handler:tt, $input:ty) => {
        $crate::built_arm!($then, $handler, $input)
    };
}
#[cfg(not(feature = "terrain"))]
#[doc(hidden)]
#[macro_export]
macro_rules! terrain_arm {
    ($then:ident, $handler:tt, $input:ty) => {
        $then!(@left_out "yol ya da harita")
    };
}
