//! The command registry's part of mapping, cadastre and survey commands (docs/adr/8054 §9): each command with its
//! handler's module. How a part is read is in core/dispatch.rs.

/// The mapping, cadastre and survey commands.
#[doc(hidden)]
#[macro_export]
macro_rules! map_commands {
    ($command:expr, $then:ident, $else:expr) => {
        $crate::command_rows!(
            map_arm, $command, $then, $else;
            MAP_WORK_QUERY => map_work;
            MAP_WORK_EDIT => map_work_edit;
            MAP_WORK_RESTORE => map_work_restore;
            CAD_CRS_FACTORS => crs_factors;
            MAP_FEATURES_CODE => map_features;
            CAD_SURVEY_BASELINES => survey_baselines;
            CAD_PARCELS_CHECK => parcels_check;
            CAD_PARCELS_BOUNDARIES => parcels_boundaries;
            CAD_PARCELS_RECORD => parcel_register;
            CAD_PARCELS_RECORDS => parcel_register::list_cmd;
            CAD_PARCELS_REPORT => parcels_report::report;
            CAD_PARCELS_TABLE => parcels_report::table;
            CAD_PARCELS_APPROVE => parcel_drafts;
            CAD_ASBUILT_REVIEW => asbuilt_review;
            CAD_PARCELS_WITHDRAW => parcel_drafts::withdraw;
            CAD_PIPES_CHECK => pipes_check;
            CAD_PIPES_PROFILE => pipes_profile;
            CAD_ASBUILT_CHECK => asbuilt_check;
            CAD_FIELD_PACKAGE => field_package;
            CAD_ZONING_CHECK => zoning_check;
            CAD_ZONING_SYMBOLIZE => zoning_symbolize;
            CAD_ZONING_SYMBOLS_PLACE => zoning_signs;
            CAD_ZONING_SYMBOLS_BIND => zoning_signs_bind;
            CAD_ZONING_ROADS_CREATE => zoning_roads;
            CAD_ZONING_PARTS_SET => zoning_roads::parts;
            CAD_ZONING_AREAS_ASSIGN => zoning_uses;
            CAD_ZONING_ANALYSIS => zoning_analysis;
            CAD_ZONING_ROADS_GRID => zoning_grid;
            CAD_ZONING_PARCELS_LAYOUT => zoning_layout;
            CAD_ZONING_SETBACKS_DRAW => zoning_setbacks;
            CAD_ZONING_LEGEND => zoning_legend;
            CAD_ZONING_MARKS_WRITE => zoning_marks;
            CAD_ZONING_ROADS_AREAS => zoning_road_areas;
            CAD_ZONING_ROADS_EDIT => zoning_road_edit;
            CAD_ZONING_DESIGN_SET => zoning_design;
            CAD_ZONING_NOTES_WRITE => zoning_notes;
            CAD_ZONING_BLOCKS_DEFINE => zoning_blocks;
            CAD_ZONING_BLOCKS_NUMBER => zoning_block_numbers;
            CAD_ZONING_DRAFT => zoning_draft;
            CAD_READJUSTMENT_DISTRIBUTE => readjustment;
            CAD_READJUSTMENT_SCOPE => readjustment_scope;
            CAD_READJUSTMENT_SHEETS => readjustment_sheets;
            CAD_ORTHOPHOTO_CHECK => orthophoto_check;
            CAD_ORTHOPHOTO_COMPARE => orthophoto_compare;
            CAD_ORTHOPHOTO_SEAMLINES => orthophoto_seamlines;
            CAD_ORTHOPHOTO_NETWORK => orthophoto_network::network;
            CAD_ORTHOPHOTO_FOOTPRINT => orthophoto_network::outline;
            CAD_POINTCLOUDS_OVERLAP => pointcloud_overlap;
            CAD_POINTCLOUDS_REGISTER => pointcloud_register;
            CAD_POINTCLOUDS_NETWORK => pointcloud_network;
            CAD_POINTCLOUDS_PLACE => pointcloud_place;
            MAP_SURVEY_QUERY => map_survey;
            MAP_SURVEY_EDIT => map_survey_edit;
            MAP_SURVEY_NETWORK => map_survey_network;
            MAP_FEATURES_RECONCILE => map_features_reconcile;
            CAD_PARCELS_CREATE => parcels;
            CAD_SURVEY_POINTS => survey_points;
            CAD_SURVEY_ADJUST => survey_adjust;
            CAD_POINTCLOUDS_DESCRIBE => pointclouds::describe;
            CAD_POINTCLOUDS_QUERY => pointclouds::query;
            CAD_POINTCLOUDS_REGION => pointcloud_areas::region;
            CAD_POINTCLOUDS_PROFILE => pointcloud_areas::profile;
        )
    };
}

/// One arm: the handler with `mod-map` (docs/adr/8054 §11), else the answer that this build leaves mapping's commands
/// out. The handler's module is never named in a build without it.
#[cfg(feature = "mod-map")]
#[doc(hidden)]
#[macro_export]
macro_rules! map_arm {
    ($then:ident, $handler:tt, $input:ty) => {
        $crate::built_arm!($then, $handler, $input)
    };
}
#[cfg(not(feature = "mod-map"))]
#[doc(hidden)]
#[macro_export]
macro_rules! map_arm {
    ($then:ident, $handler:tt, $input:ty) => {
        $then!(@left_out "harita")
    };
}
