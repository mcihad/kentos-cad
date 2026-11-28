//! The command registry's part of road design commands (docs/adr/8054 §9): `road_commands!` calls `crate::road_dispatch::road_arm!($command, $then, module, InputType)`
//! for one of them, else gives `$else`. The registry (core/registry.rs) chains the parts; the handlers' names are
//! resolved where the registry calls it.

macro_rules! road_commands {
    ($command:expr, $then:ident, $else:expr) => {
        crate::road_dispatch::road_rows!(
            $command, $then, $else;
            ROAD_TERRAINS_CREATE => road_terrains_create;
            ROAD_TERRAINS_EDIT => road_terrains_edit;
            ROAD_TERRAINS_QUERY => road_terrains_query;
            ROAD_TERRAINS_CONTOURS => road_terrains_contours;
            ROAD_TERRAINS_SHEET_CONTOURS => road_terrains_sheet;
            ROAD_TERRAINS_SECTIONCHECK => road_terrains_section;
            ROAD_TERRAINS_ZEROLINE => road_terrains_zeroline;
            ROAD_TERRAINS_CUTFILL => road_terrains_cutfill;
            ROAD_ALIGNMENTS_CREATE => road_alignments_create;
            ROAD_ALIGNMENTS_EDIT => road_alignments_edit;
            ROAD_ALIGNMENTS_QUERY => road_alignments_query;
            ROAD_ALIGNMENTS_LABEL => road_alignments_label;
            ROAD_PROFILES_CREATE => road_profiles_create;
            ROAD_PROFILES_EDIT => road_profiles_edit;
            ROAD_PROFILES_QUERY => road_profiles_query;
            ROAD_PROFILES_DRAW => road_profiles_draw;
            ROAD_PROFILES_SIGHT => road_profiles_sight;
            ROAD_PROFILES_PROPOSE => road_profiles_propose;
            ROAD_ALIGNMENTS_CHECK => road_alignments_check;
            ROAD_PROFILES_CHECK => road_profiles_check;
            ROAD_PROFILES_LENGTHS => road_profiles_lengths;
            ROAD_TEMPLATES_EDIT => road_templates_edit;
            ROAD_SECTIONS_EDIT => road_sections_edit;
            ROAD_SECTIONS_QUERY => road_sections_query;
            ROAD_SECTIONS_DRAW => road_sections_draw;
            ROAD_SUPERELEVATIONS_EDIT => road_superelevations_edit;
            ROAD_SUPERELEVATIONS_QUERY => road_superelevations_query;
            ROAD_SUPERELEVATIONS_CHECK => road_superelevations_check;
            ROAD_SUPERELEVATIONS_WIDEN => road_superelevations_widen;
            ROAD_SUPERELEVATIONS_TRANSITIONS => road_superelevations_transitions;
            ROAD_CORRIDORS_EDIT => road_corridors_edit;
            ROAD_CORRIDORS_QUERY => road_corridors_query;
            ROAD_CORRIDORS_WATER => road_corridors_water;
            ROAD_CORRIDORS_DAYLIGHTS => road_corridors_daylights;
            ROAD_CORRIDORS_PROTECTED => road_corridors_protected;
            ROAD_CORRIDORS_PREFLIGHT => road_corridors_preflight;
            ROAD_CORRIDORS_DRAW => road_corridors_draw;
            ROAD_VOLUMES_EDIT => road_volumes_edit;
            ROAD_VOLUMES_QUERY => road_volumes_query;
            ROAD_VOLUMES_APPROVE => road_volumes_approve;
            ROAD_VOLUMES_UNCERTAINTY => road_volumes_uncertainty;
            ROAD_VOLUMES_PROGRESS => road_volumes_progress;
            ROAD_VOLUMES_COMPARE => road_volumes_compare;
            ROAD_VOLUMES_LEDGER => road_volumes_ledger;
            ROAD_VOLUMES_STATES => road_volumes_states;
            ROAD_PROFILES_IMPACT => road_profiles_impact;
            ROAD_ALIGNMENTS_IMPACT => road_alignments_impact;
            ROAD_VOLUMES_HISTORY => road_volumes_history;
            ROAD_HAULS_EDIT => road_hauls_edit;
            ROAD_HAULS_PLAN => road_hauls_plan;
            ROAD_HAULS_APPROVE => road_hauls_approve;
            ROAD_HAULS_NETWORK => road_hauls_network;
            ROAD_HAULS_TRUCKS => road_hauls_trucks;
            ROAD_HAULS_QUERY => road_hauls_query;
            ROAD_GUARDRAILS_EDIT => road_guardrails_edit;
            ROAD_GUARDRAILS_QUERY => road_guardrails_query;
            ROAD_GUARDRAILS_DRAW => road_guardrails_draw;
            ROAD_CULVERTS_EDIT => road_culverts_edit;
            ROAD_CULVERTS_QUERY => road_culverts_query;
            ROAD_CULVERTS_DRAW => road_culverts_draw;
            ROAD_CULVERTS_HYDRAULICS => road_culverts_hydraulics;
            ROAD_CULVERTS_CLOSURE => road_culverts_closure;
            ROAD_WALLS_EDIT => road_walls_edit;
            ROAD_WALLS_QUERY => road_walls_query;
            ROAD_WALLS_DRAW => road_walls_draw;
            ROAD_TERRAINS_FROM_CLOUD => road_terrain_cloud;
            ROAD_DRAINAGE_QUERY => road_drainage;
            ROAD_DRAINAGE_DRAW => road_drainage_draw;
            ROAD_SWEPT_QUERY => road_swept;
            ROAD_SWEPT_DRAW => road_swept_draw;
            ROAD_TERRAINS_ANALYSIS => road_terrains_analysis;
            ROAD_TERRAINS_COMPARE => road_terrains_compare;
            ROAD_TERRAINS_QUALITY => road_terrains_quality;
            ROAD_TERRAINS_REPAIR => road_terrains_repair;
            ROAD_TERRAINS_COVERAGE => road_terrains_coverage;
            ROAD_TERRAINS_LOW_CONFIDENCE_DRAW => road_terrains_coverage_draw;
            ROAD_TERRAINS_DENSITY => road_terrains_density;
            ROAD_TERRAINS_STOCKPILE => road_terrains_stockpile;
            ROAD_TERRAINS_SPARSE_DRAW => road_terrains_sparse;
            ROAD_PLATFORMS_EDIT => road_platforms_edit;
            ROAD_PLATFORMS_QUERY => road_platforms_query;
            ROAD_PLATFORMS_DRAW => road_platforms_draw;
            ROAD_PAY_EDIT => road_pay_edit;
            ROAD_PAY_QUERY => road_pay_query;
            ROAD_ROUTES_FIND => road_routes_find;
            ROAD_ROUTES_DRAW => road_routes_draw;
            ROAD_JUNCTIONS_EDIT => road_junctions_edit;
            ROAD_JUNCTIONS_QUERY => road_junctions_query;
            ROAD_JUNCTIONS_DRAW => road_junctions_draw;
            ROAD_JUNCTIONS_CLEARANCE => road_junctions_clearance;
            ROAD_JUNCTIONS_TIE => road_junctions_tie;
            ROAD_JUNCTIONS_OVERLAP => road_junctions_overlap;
            ROAD_PROJECT_QUERY => road_project_query;
            ROAD_PROJECT_GRAPH => road_project_graph;
            ROAD_PROJECT_REBUILD => road_project_rebuild;
            ROAD_PROJECT_PRODUCE => road_project_produce;
            ROAD_PROJECT_EDIT => road_project_edit;
            ROAD_STAKEOUT_QUERY => road_stakeout;
            FILE_EXPORT_LANDXML => road_landxml;
            FILE_EXPORT_IFC => road_ifc;
            FILE_EXPORT_GLTF => road_scene;
            ROAD_STAKEOUT_SEND => road_stakeout_send;
            ROAD_SHEETS_PLAN => road_sheets;
            ROAD_SHEETS_SECTIONS => road_sheets_sections;
            ROAD_ALIGNMENTS_FIT => road_alignments_fit;
            ROAD_PROFILES_FIT => road_profiles_fit;
            ROAD_ALIGNMENTS_IMPORT => road_alignments_import;
            CAD_ROADS_EDIT => roads_edit;
        )
    };
}
pub(crate) use road_commands;

/// The rows as a `match`: a command's id gives its arm, the input type being the command's own in the table of
/// commands (`kentos_commands::inputs`); another id gives `$else`.
macro_rules! road_rows {
    ($command:expr, $then:ident, $else:expr; $($id:ident => $module:ident;)*) => {
        match $command {
            $(kentos_commands::$id => crate::road_dispatch::road_arm!(
                $command,
                $then,
                $module,
                kentos_commands::inputs::$id
            ),)*
            _ => $else,
        }
    };
}
pub(crate) use road_rows;

/// One arm: the handler with `mod-road` (docs/adr/8054 §11), else the answer that this build has no yol commands.
/// The handler's module is never named in a build without it.
#[cfg(feature = "mod-road")]
macro_rules! road_arm {
    ($command:expr, $then:ident, $module:ident, $input:ty) => {
        $then!($module, $input)
    };
}
#[cfg(not(feature = "mod-road"))]
macro_rules! road_arm {
    ($command:expr, $then:ident, $module:ident, $input:ty) => {
        Err(crate::registry::not_built($command, "yol"))
    };
}
pub(crate) use road_arm;
