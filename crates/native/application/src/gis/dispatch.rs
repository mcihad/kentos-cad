//! The command registry's part of GIS commands (docs/adr/8054 §9): `gis_commands!` calls `crate::gis_dispatch::gis_arm!($command, $then, module, InputType)`
//! for one of them, else gives `$else`. The registry (core/registry.rs) chains the parts; the handlers' names are
//! resolved where the registry calls it.

macro_rules! gis_commands {
    ($command:expr, $then:ident, $else:expr) => {
        crate::gis_dispatch::gis_rows!(
            $command, $then, $else;
            CAD_LAYERS_SERVICE => layers_service;
            CAD_NETWORK_DEFINE => network_define;
            CAD_LINEARREF_DEFINE => linearref_define;
            CAD_TOPOLOGY_CLEAN => topology_clean;
            CAD_SCENARIOS_IMPACT => scenarios_impact;
            CAD_SCENARIOS_RECORD => scenarios_record;
            CAD_SUBNETWORKS_FIND => subnetworks;
            CAD_SUBNETWORKS_UPDATE => subnetworks_update;
            CAD_SOURCES_DESCRIBE => sources_describe;
            CAD_SOURCES_EDIT => sources_edit;
            CAD_SOURCES_SYNC => sources_sync;
            CAD_SOURCES_RECONCILE => sources_reconcile;
            CAD_SOURCES_RELATE => sources_relate;
            CAD_RECORDS_PAGE => records_page;
            CAD_SOURCES_QUERY => sources_query;
            CAD_FIELDS_WRITE => fields_write;
            CAD_PROCESSING_TOOLS => processing_tools;
            CAD_PROCESSING_RUN => processing_run;
            CAD_PROCESSING_BATCH => processing_batch;
            CAD_IMAGES_CLIP => images_clip;
            CAD_TIME_VERSION => time_version;
            CAD_IMAGES_EDIT => images_edit;
            CAD_RASTERS_MOSAIC => rasters_mosaic;
            CAD_RASTERS_REPROJECT => rasters_reproject;
            CAD_RASTERS_GPKGREAD => gpkg_tiles_read;
            CAD_RASTERS_GPKGWRITE => gpkg_tiles_write;
            CAD_STAC_SEARCH => stac_search;
            CAD_STAC_PREPARE => stac_prepare;
            CAD_MESHES_DESCRIBE => meshes_describe;
            CAD_MESHES_QUERY => meshes_query;
            CAD_MESHES_REGION => meshes_region;
            CAD_MESHES_PROFILE => meshes_profile;
            CAD_TIME_QUERY => time_query;
            CAD_SENSORS_INGEST => sensors_ingest;
            CAD_SENSORS_LATEST => sensors_latest;
            CAD_RASTERS_GEOREF => rasters_georef;
            CAD_FORMS_EDIT => forms_edit;
            CAD_FORMS_VALIDATE => forms_validate;
            CAD_FORMS_SUBMIT => forms_submit;
            CAD_FORMS_FILL => forms_fill;
            CAD_FORMS_AUDIT => forms_audit;
            CAD_FORMS_TEST => forms_test;
            CAD_FORMS_COMPARE => forms_compare;
            CAD_FORMS_SOURCES => forms_sources;
            CAD_FORMS_TRANSITION => forms_transition;
            CAD_DOMAINS_EDIT => domains_edit;
            CAD_DOMAINS_EXPORT => domains_export;
            CAD_FIELDS_MIGRATE => fields_migrate;
            CAD_ATTACHMENTS_INSPECT => attachments_inspect;
            CAD_SCHEMA_DESCRIBE => schema_describe;
            CAD_FORMS_EXPORT => forms_export;
            CAD_FORMS_IMPORT => forms_import;
            CAD_FORMS_RECOMPUTE => forms_recompute;
            CAD_RECORDS_CREATE => records;
            CAD_RECORDS_DUPLICATE => records_duplicate;
            CAD_RELATIONS_EDIT => relations_edit;
            CAD_JOINS_EDIT => joins_edit;
            CAD_JOINS_QUERY => joins_query;
            CAD_DATASETS_EDIT => datasets_edit;
            CAD_DATASETS_DESCRIBE => datasets_describe;
            CAD_ADDRESSES_CHECK => addresses_check;
            CAD_ADDRESSES_COMPARE => addresses_compare;
            CAD_ADDRESSES_NORMALIZE => addresses_normalize;
            CAD_TOPOLOGY_CHECK => topology_check;
            CAD_TOPOLOGY_EXCEPTIONS => topology_exceptions;
            CAD_TOPOLOGY_REPAIR => topology_repair;
            CAD_FIELDS_EDIT => fields_edit;
            CAD_ADDRESSES_DEFINE => address_define;
            CAD_LAYERS_TIME => layers_time;
            CAD_SCENARIOS_EDIT => scenarios_edit;
            CAD_LAYERS_FILTER => layers_filter;
            CAD_LAYERS_ROWS => layers_rows;
            CAD_LAYERS_DATA => layers_data;
            CAD_LAYERS_SESSION => layers_session;
            CAD_LAYERS_CLASSES => layer_classes;
            CAD_LAYERS_EXPORT => layer_export;
            CAD_LAYERS_CREATE => layers_create;
            CAD_LAYERS_COLUMNS => layers_columns;
            CAD_LAYERS_MIGRATE => layers_migrate;
            CAD_LAYERS_CRS => layers_crs_assign;
            CAD_LAYERS_REPROJECT => layers_reproject;
            CAD_LAYERS_COMPOSE => layers_compose;
            CAD_LAYERS_INFO => layers_info;
            CAD_LAYERS_TABLE => layers_table;
            CAD_LAYERS_SUBTYPES => layers_subtypes;
            CAD_LAYERS_CONTINGENTS => layers_contingents;
            CAD_LAYERS_RULES => layers_rules;
            CAD_LAYERS_INDEXES => layers_indexes;
            CAD_LAYERS_LABELS => layers_labels;
            CAD_LAYERS_RENDERER => layers_renderer;
            CAD_LAYERS_EDIT => layers_edit;
            CAD_LAYERS_SET => layers_set;
            CAD_LAYERS_STATES => layers_states;
            CAD_LAYERS_FIND => layers_find;
            CAD_FIELDS_USAGE => fields_usage;
            CAD_LAYERS_TRANSLATE => layers_translate;
            FILE_IMPORT_SLD => sld;
            FILE_IMPORT_QML => qml;
            FILE_IMPORT_MAPLIBRE => maplibre;
            CAD_GIS_DERIVATION => gis_derivation;
            CAD_GIS_TAKEBACK => gis_takeback;
            CAD_GIS_DETACH => gis_detach;
        )
    };
}
pub(crate) use gis_commands;

/// The rows as a `match`: a command's id gives its arm, the input type being the command's own in the table of
/// commands (`kentos_commands::inputs`); another id gives `$else`.
macro_rules! gis_rows {
    ($command:expr, $then:ident, $else:expr; $($id:ident => $module:ident;)*) => {
        match $command {
            $(kentos_commands::$id => crate::gis_dispatch::gis_arm!(
                $command,
                $then,
                $module,
                kentos_commands::inputs::$id
            ),)*
            _ => $else,
        }
    };
}
pub(crate) use gis_rows;

/// One arm: the handler with `mod-gis` (docs/adr/8054 §11), else the answer that this build has no CBS commands.
/// The handler's module is never named in a build without it.
#[cfg(feature = "mod-gis")]
macro_rules! gis_arm {
    ($command:expr, $then:ident, $module:ident, $input:ty) => {
        $then!($module, $input)
    };
}
#[cfg(not(feature = "mod-gis"))]
macro_rules! gis_arm {
    ($command:expr, $then:ident, $module:ident, $input:ty) => {
        Err(crate::registry::not_built($command, "CBS"))
    };
}
pub(crate) use gis_arm;
