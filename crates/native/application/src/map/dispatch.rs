//! The command registry's part of mapping, cadastre and survey commands (docs/adr/8054 §9): `map_commands!` calls `crate::map_dispatch::map_arm!($command, $then, module, InputType)`
//! for one of them, else gives `$else`. The registry (core/registry.rs) chains the parts; the handlers' names are
//! resolved where the registry calls it.

macro_rules! map_commands {
    ($command:expr, $then:ident, $else:expr) => {
        crate::map_dispatch::map_rows!(
            $command, $then, $else;
            MAP_WORK_QUERY => map_work;
            MAP_WORK_EDIT => map_work_edit;
            MAP_WORK_RESTORE => map_work_restore;
            CAD_CRS_FACTORS => crs_factors;
            MAP_FEATURES_CODE => map_features;
            CAD_SURVEY_BASELINES => survey_baselines;
            CAD_PARCELS_CHECK => parcels_check;
            CAD_PARCELS_BOUNDARIES => parcels_boundaries;
            CAD_PARCELS_RECORD => parcel_register;
            CAD_PARCELS_RECORDS => parcel_register_list;
            CAD_PARCELS_REPORT => parcels_report_query;
            CAD_PARCELS_TABLE => parcels_report_table;
            CAD_PARCELS_APPROVE => parcel_approve;
            CAD_ASBUILT_REVIEW => asbuilt_review;
            CAD_PARCELS_WITHDRAW => parcel_withdraw;
            CAD_PIPES_CHECK => pipes_check;
            CAD_PIPES_PROFILE => pipes_profile;
            CAD_ASBUILT_CHECK => asbuilt_check;
            CAD_FIELD_PACKAGE => field_package;
            CAD_ZONING_CHECK => zoning_check;
            CAD_ZONING_SYMBOLIZE => zoning_symbolize;
            CAD_ZONING_DRAFT => zoning_draft;
            CAD_READJUSTMENT_DISTRIBUTE => readjustment;
            CAD_READJUSTMENT_SCOPE => readjustment_scope;
            CAD_READJUSTMENT_SHEETS => readjustment_sheets;
            CAD_ORTHOPHOTO_CHECK => orthophoto_check;
            CAD_ORTHOPHOTO_COMPARE => orthophoto_compare;
            CAD_ORTHOPHOTO_SEAMLINES => orthophoto_seamlines;
            CAD_ORTHOPHOTO_NETWORK => orthophoto_network;
            CAD_ORTHOPHOTO_FOOTPRINT => orthophoto_footprint;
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
            CAD_POINTCLOUDS_DESCRIBE => pointclouds_describe;
            CAD_POINTCLOUDS_QUERY => pointclouds_query;
            CAD_POINTCLOUDS_REGION => pointclouds_region;
            CAD_POINTCLOUDS_PROFILE => pointclouds_profile;
        )
    };
}
pub(crate) use map_commands;

/// The rows as a `match`: a command's id gives its arm, the input type being the command's own in the table of
/// commands (`kentos_commands::inputs`); another id gives `$else`.
macro_rules! map_rows {
    ($command:expr, $then:ident, $else:expr; $($id:ident => $module:ident;)*) => {
        match $command {
            $(kentos_commands::$id => crate::map_dispatch::map_arm!(
                $command,
                $then,
                $module,
                kentos_commands::inputs::$id
            ),)*
            _ => $else,
        }
    };
}
pub(crate) use map_rows;

/// One arm: the handler with `mod-map` (docs/adr/8054 §11), else the answer that this build has no harita commands.
/// The handler's module is never named in a build without it.
#[cfg(feature = "mod-map")]
macro_rules! map_arm {
    ($command:expr, $then:ident, $module:ident, $input:ty) => {
        $then!($module, $input)
    };
}
#[cfg(not(feature = "mod-map"))]
macro_rules! map_arm {
    ($command:expr, $then:ident, $module:ident, $input:ty) => {
        Err(crate::registry::not_built($command, "harita"))
    };
}
pub(crate) use map_arm;
