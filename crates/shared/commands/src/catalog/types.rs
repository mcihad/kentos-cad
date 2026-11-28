//! Every product command's types, written once (plan/bakim.md BK-21): a command's id, its version, its input and
//! output types and, when an app runs it, its plan's type. A new command adds its row here.
//!
//! A command's descriptor takes its id, its version and its three schemas from its row ([`of`]), and the catalog's
//! tests read every example with the row's types: an example's input must parse as its command's input type and its
//! output as its output type (docs/adr/0013). The same pairing was written by hand in each descriptor and twice
//! more in the tests.

use super::{CommandDescriptor, schema};

/// The rows, handed to `$with` as `ID(version): Input => Output [, Plan];` each.
macro_rules! command_types {
    ($with:ident) => {
        $with! {
            PROJECT_CHANGES(crate::PROJECT_CHANGES_VERSION): crate::ProjectChanges => crate::CommitResult;
            PROJECT_SHARE(crate::PROJECT_SHARE_VERSION): crate::ProjectShare => crate::ProjectAccessChange;
            PROJECT_ACCESS_REVOKE(crate::PROJECT_ACCESS_REVOKE_VERSION): crate::ProjectAccessRevoke => crate::ProjectAccessChange;
            PROJECT_CREATE(crate::PROJECT_CREATE_VERSION): crate::ProjectCreate => crate::ProjectInfo;
            PROJECT_RENAME(crate::PROJECT_RENAME_VERSION): crate::ProjectRename => crate::ProjectCatalogChange;
            PROJECT_METADATA_UPDATE(crate::PROJECT_METADATA_UPDATE_VERSION): crate::ProjectMetadataUpdate => crate::ProjectCatalogChange;
            PROJECT_DUPLICATE(crate::PROJECT_DUPLICATE_VERSION): crate::ProjectDuplicate => crate::ProjectDuplicated;
            PROJECT_ARCHIVE(crate::PROJECT_ARCHIVE_VERSION): crate::EmptyInput => crate::ProjectCatalogChange;
            PROJECT_UNARCHIVE(crate::PROJECT_UNARCHIVE_VERSION): crate::EmptyInput => crate::ProjectCatalogChange;
            PROJECT_TRASH(crate::PROJECT_TRASH_VERSION): crate::EmptyInput => crate::ProjectCatalogChange;
            PROJECT_RESTORE(crate::PROJECT_RESTORE_VERSION): crate::EmptyInput => crate::ProjectCatalogChange;
            PROJECT_PURGE(crate::PROJECT_PURGE_VERSION): crate::ProjectPurge => crate::ProjectPurged;
            PROJECT_FAVORITE(crate::PROJECT_FAVORITE_VERSION): crate::ProjectFavorite => crate::ProjectCatalogChange;
            PROJECT_FILE_COMMIT(crate::PROJECT_FILE_COMMIT_VERSION): crate::FileCommit => crate::FileCommitted;
            PROJECT_CONVERT(crate::PROJECT_CONVERT_VERSION): crate::ProjectConvert => crate::ProjectDuplicated;
            PROJECT_IMPORT(crate::PROJECT_IMPORT_VERSION): crate::ProjectImport => crate::ProjectImported;
            PROJECT_INVITE(crate::PROJECT_INVITE_VERSION): crate::ProjectInvite => crate::InvitationChange;
            PROJECT_INVITATION_REVOKE(crate::PROJECT_INVITATION_REVOKE_VERSION): crate::InvitationRevoke => crate::InvitationChange;
            PROJECT_CHECKPOINT_CREATE(crate::PROJECT_CHECKPOINT_CREATE_VERSION): crate::CheckpointCreate => crate::CheckpointChange;
            PROJECT_CHECKPOINT_DELETE(crate::PROJECT_CHECKPOINT_DELETE_VERSION): crate::CheckpointDelete => crate::CheckpointChange;
            PROJECT_CHECKPOINT_RESTORE(crate::PROJECT_CHECKPOINT_RESTORE_VERSION): crate::CheckpointRestore => crate::ProjectDuplicated;
            CAD_POLYGON_CREATE(crate::CAD_POLYGON_CREATE_VERSION): crate::PolygonCreate => crate::PolygonCreated, crate::PolygonPlan;
            CAD_LINE_CREATE(crate::CAD_LINE_CREATE_VERSION): crate::LineCreate => crate::LineCreated, crate::LinePlan;
            CAD_POLYLINE_CREATE(crate::CAD_POLYLINE_CREATE_VERSION): crate::PolylineCreate => crate::PolylineCreated, crate::PolylinePlan;
            CAD_ENTITIES_DELETE(crate::CAD_ENTITIES_DELETE_VERSION): crate::EntitiesDelete => crate::EntitiesDeleted, crate::EntitiesDeletePlan;
            CAD_POINT_CREATE(crate::CAD_POINT_CREATE_VERSION): crate::PointCreate => crate::PointCreated, crate::PointPlan;
            CAD_CIRCLE_CREATE(crate::CAD_CIRCLE_CREATE_VERSION): crate::CircleCreate => crate::CircleCreated, crate::CirclePlan;
            CAD_ARC_CREATE(crate::CAD_ARC_CREATE_VERSION): crate::ArcCreate => crate::ArcCreated, crate::ArcPlan;
            CAD_ENTITIES_TRANSFORM(crate::CAD_ENTITIES_TRANSFORM_VERSION): crate::EntitiesTransform => crate::EntitiesTransformed, crate::EntitiesTransformPlan;
            CAD_ENTITIES_EDIT(crate::CAD_ENTITIES_EDIT_VERSION): crate::EntitiesEdit => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_ARRAY(crate::CAD_ENTITIES_ARRAY_VERSION): crate::EntitiesArray => crate::EntitiesArrayed, crate::EntitiesArrayPlan;
            CAD_DRAWING_INSPECT(crate::CAD_DRAWING_INSPECT_VERSION): crate::DrawingInspect => crate::DrawingInspected, crate::DrawingInspected;
            CAD_ARRAYS_FIND(crate::CAD_ARRAYS_FIND_VERSION): crate::ArraysFind => crate::ArraysFound, crate::ArraysFound;
            CAD_ARRAYS_ADOPT(crate::CAD_ARRAYS_ADOPT_VERSION): crate::ArraysAdopt => crate::ArraysAdopted, crate::ArraysAdoptPlan;
            CAD_ARRAYS_EDIT(crate::CAD_ARRAYS_EDIT_VERSION): crate::ArraysEdit => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_CONSTRAINTS_EDIT(crate::CAD_CONSTRAINTS_EDIT_VERSION): crate::ConstraintsEdit => crate::ConstraintsEdited, crate::ConstraintsEditPlan;
            CAD_CONSTRAINTS_QUERY(crate::CAD_CONSTRAINTS_QUERY_VERSION): crate::ConstraintsQuery => crate::ConstraintsListed, crate::ConstraintsListed;
            CAD_PARAMETERS_EDIT(crate::CAD_PARAMETERS_EDIT_VERSION): crate::ParametersEdit => crate::ParametersEdited, crate::ParametersEditPlan;
            CAD_ENTITIES_EXPLODE(crate::CAD_ENTITIES_EXPLODE_VERSION): crate::EntitiesExplode => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_CURVES_EDIT(crate::CAD_CURVES_EDIT_VERSION): crate::CurvesEdit => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_MATCH(crate::CAD_ENTITIES_MATCH_VERSION): crate::EntitiesMatch => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_CLEANUP(crate::CAD_ENTITIES_CLEANUP_VERSION): crate::EntitiesCleanup => crate::EntitiesCleaned, crate::EntitiesCleanupPlan;
            CAD_DRAWING_AUDIT(crate::CAD_DRAWING_AUDIT_VERSION): crate::DrawingAudit => crate::DrawingAudited, crate::DrawingAudited;
            CAD_DRAWING_COMPARE(crate::CAD_DRAWING_COMPARE_VERSION): crate::DrawingCompare => crate::DrawingCompared, crate::DrawingCompared;
            CAD_ENTITIES_COPY(crate::CAD_ENTITIES_COPY_VERSION): crate::EntitiesCopy => crate::Clip, crate::Clip;
            CAD_ENTITIES_PASTE(crate::CAD_ENTITIES_PASTE_VERSION): crate::EntitiesPaste => crate::EntitiesPasted, crate::EntitiesPastePlan;
            CAD_NURBS_CREATE(crate::CAD_NURBS_CREATE_VERSION): crate::NurbsCreate => crate::NurbsCreated, crate::NurbsPlan;
            CAD_WALLS_CREATE(crate::CAD_WALLS_CREATE_VERSION): crate::WallsCreate => crate::WallsCreated, crate::WallsPlan;
            CAD_WALLS_RECTANGLE(crate::CAD_WALLS_RECTANGLE_VERSION): crate::WallsRectangle => crate::WallsCreated, crate::WallsPlan;
            CAD_WALLS_FROM_LINES(crate::CAD_WALLS_FROM_LINES_VERSION): crate::WallsFromLines => crate::WallsFromLinesDone, crate::WallsFromLinesPlan;
            CAD_ARCH_RECOGNIZE(crate::CAD_ARCH_RECOGNIZE_VERSION): crate::ArchRecognize => crate::ArchRecognized, crate::ArchRecognizePlan;
            CAD_WALLS_EDIT(crate::CAD_WALLS_EDIT_VERSION): crate::WallsEdit => crate::WallsEdited, crate::WallsEdited;
            CAD_WALLS_JOINS(crate::CAD_WALLS_JOINS_VERSION): crate::WallsJoins => crate::WallsJoined, crate::WallsJoined;
            CAD_WALLS_DISTANCES(crate::CAD_WALLS_DISTANCES_VERSION): crate::WallsDistancesInput => crate::WallsDistances, crate::WallsDistances;
            CAD_COLUMNS_DISTANCES(crate::CAD_COLUMNS_DISTANCES_VERSION): crate::ColumnsDistancesInput => crate::ColumnsDistances, crate::ColumnsDistances;
            CAD_DIMENSIONS_INTERIOR(crate::CAD_DIMENSIONS_INTERIOR_VERSION): crate::DimensionsInterior => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_OPENINGS_CREATE(crate::CAD_OPENINGS_CREATE_VERSION): crate::OpeningsCreate => crate::OpeningsCreated, crate::OpeningsPlan;
            CAD_SPACES_CREATE(crate::CAD_SPACES_CREATE_VERSION): crate::SpacesCreate => crate::SpacesCreated, crate::SpacesPlan;
            CAD_SLABS_CREATE(crate::CAD_SLABS_CREATE_VERSION): crate::SlabsCreate => crate::SlabsCreated, crate::SlabsPlan;
            CAD_SLABS_EDIT(crate::CAD_SLABS_EDIT_VERSION): crate::SlabsEdit => crate::SlabsEdited, crate::SlabsEdited;
            CAD_SPACES_DISCOVER(crate::CAD_SPACES_DISCOVER_VERSION): crate::SpacesDiscover => crate::SpacesCreated, crate::SpacesDiscovered;
            CAD_SPACES_NUMBER(crate::CAD_SPACES_NUMBER_VERSION): crate::SpacesNumber => crate::SpacesEdited, crate::SpacesEdited;
            CAD_SPACES_SEPARATORS(crate::CAD_SPACES_SEPARATORS_VERSION): crate::SpacesSeparators => crate::SpaceSeparatorsChanged, crate::SpaceSeparatorsPlan;
            CAD_GRIDS_CREATE(crate::CAD_GRIDS_CREATE_VERSION): crate::GridsCreate => crate::GridsCreated, crate::GridsPlan;
            CAD_COLUMNS_CREATE(crate::CAD_COLUMNS_CREATE_VERSION): crate::ColumnsCreate => crate::ColumnsCreated, crate::ColumnsPlan;
            CAD_STAIRS_CREATE(crate::CAD_STAIRS_CREATE_VERSION): crate::StairsCreate => crate::StairsCreated, crate::StairsPlan;
            CAD_RAMPS_CREATE(crate::CAD_RAMPS_CREATE_VERSION): crate::RampsCreate => crate::RampsCreated, crate::RampsPlan;
            CAD_BEAMS_CREATE(crate::CAD_BEAMS_CREATE_VERSION): crate::BeamsCreate => crate::BeamsCreated, crate::BeamsPlan;
            CAD_ROOFS_CREATE(crate::CAD_ROOFS_CREATE_VERSION): crate::RoofsCreate => crate::RoofsCreated, crate::RoofsPlan;
            CAD_RAILINGS_CREATE(crate::CAD_RAILINGS_CREATE_VERSION): crate::RailingsCreate => crate::RailingsCreated, crate::RailingsPlan;
            CAD_MASSES_CREATE(crate::CAD_MASSES_CREATE_VERSION): crate::MassesCreate => crate::MassesCreated, crate::MassesPlan;
            CAD_ARCH_EDIT(crate::CAD_ARCH_EDIT_VERSION): crate::ArchEdit => crate::ArchEdited, crate::ArchEdited;
            CAD_TAGS_CREATE(crate::CAD_TAGS_CREATE_VERSION): crate::TagsCreate => crate::TagsCreated, crate::TagsPlan;
            CAD_TAGS_CHECK(crate::CAD_TAGS_CHECK_VERSION): crate::TagsCheck => crate::TagsChecked, crate::TagsChecked;
            CAD_TAGS_EDIT(crate::CAD_TAGS_EDIT_VERSION): crate::TagsEdit => crate::TagsEdited, crate::TagsEdited;
            CAD_VIEWMARKS_CREATE(crate::CAD_VIEWMARKS_CREATE_VERSION): crate::ViewMarksCreate => crate::ViewMarksCreated, crate::ViewMarksPlan;
            CAD_VIEWMARKS_EDIT(crate::CAD_VIEWMARKS_EDIT_VERSION): crate::ViewMarksEdit => crate::ViewMarksEdited, crate::ViewMarksEdited;
            CAD_VIEWMARKS_REFERENCES(crate::CAD_VIEWMARKS_REFERENCES_VERSION): crate::ViewMarksReferences => crate::ViewMarksReferenced, crate::ViewMarksReferenced;
            CAD_SPACES_FINISH(crate::CAD_SPACES_FINISH_VERSION): crate::SpacesFinish => crate::SpacesFinished, crate::SpacesFinished;
            CAD_TEMPLATES_APPLY(crate::CAD_TEMPLATES_APPLY_VERSION): crate::TemplatesApply => crate::TemplatesApplied, crate::TemplatesApplied;
            CAD_PROFILES_APPLY(crate::CAD_PROFILES_APPLY_VERSION): crate::ProfilesApply => crate::ProfilesApplied, crate::ProfilesApplied;
            CAD_PROFILES_CHECK(crate::CAD_PROFILES_CHECK_VERSION): crate::ProfilesCheck => crate::ProfilesReport, crate::ProfilesReport;
            CAD_PROFILES_IMPORT(crate::CAD_PROFILES_IMPORT_VERSION): crate::ProfilesImport => crate::ProfileImported, crate::ProfileImported;
            CAD_PROFILES_LIST(crate::CAD_PROFILES_LIST_VERSION): crate::ProfilesList => crate::ProfilesListed, crate::ProfilesListed;
            CAD_PROFILES_MIGRATE(crate::CAD_PROFILES_MIGRATE_VERSION): crate::ProfilesMigrate => crate::ProfilesMigrated, crate::ProfilesMigrated;
            CAD_PROFILES_COMPARE(crate::CAD_PROFILES_COMPARE_VERSION): crate::ProfilesCompare => crate::ProfilesCompared, crate::ProfilesCompared;
            CAD_PROFILES_CARRY(crate::CAD_PROFILES_CARRY_VERSION): crate::ProfilesCarry => crate::ProfilesCarried, crate::ProfilesCarried;
            CAD_PROFILES_REMOVE(crate::CAD_PROFILES_REMOVE_VERSION): crate::ProfilesRemove => crate::ProfileRemoved, crate::ProfileRemoved;
            CAD_PROFILES_NAMES(crate::CAD_PROFILES_NAMES_VERSION): crate::ProfilesNames => crate::ProfileNames, crate::ProfileNames;
            CAD_SHEETS_SET(crate::CAD_SHEETS_SET_VERSION): crate::SheetsSet => crate::SheetsSetResult, crate::SheetsSetResult;
            CAD_NAVIGATOR_READ(crate::CAD_NAVIGATOR_READ_VERSION): crate::NavigatorRead => crate::NavigatorReadResult, crate::NavigatorReadResult;
            CAD_XREFS_EDIT(crate::CAD_XREFS_EDIT_VERSION): crate::XrefsEdit => crate::XrefsEdited, crate::XrefsEdited;
            CAD_XREFS_LIST(crate::CAD_XREFS_LIST_VERSION): crate::XrefsList => crate::XrefsListed, crate::XrefsListed;
            CAD_IMAGES_EDIT(crate::CAD_IMAGES_EDIT_VERSION): crate::ImagesEdit => crate::ImagesEdited, crate::ImagesEdited;
            CAD_RASTERS_GEOREF(crate::CAD_RASTERS_GEOREF_VERSION): crate::RastersGeoref => crate::RastersGeoreffed, crate::RastersGeoreffed;
            CAD_RASTERS_MOSAIC(crate::CAD_RASTERS_MOSAIC_VERSION): crate::RastersMosaic => crate::RastersMosaicked, crate::RastersMosaicked;
            CAD_RASTERS_REPROJECT(crate::CAD_RASTERS_REPROJECT_VERSION): crate::RastersReproject => crate::RastersReprojected, crate::RastersReprojected;
            CAD_RASTERS_GPKGREAD(crate::CAD_RASTERS_GPKGREAD_VERSION): crate::RastersGpkgRead => crate::RastersGpkgReadDone, crate::RastersGpkgReadDone;
            CAD_RASTERS_GPKGWRITE(crate::CAD_RASTERS_GPKGWRITE_VERSION): crate::RastersGpkgWrite => crate::RastersGpkgWritten, crate::RastersGpkgWritten;
            CAD_INSERTS_CLIP(crate::CAD_INSERTS_CLIP_VERSION): crate::InsertsClip => crate::InsertsClipped, crate::InsertsClipped;
            CAD_ASSETS_CHECK(crate::CAD_ASSETS_CHECK_VERSION): crate::AssetsCheck => crate::AssetsChecked, crate::AssetsChecked;
            CAD_STAC_SEARCH(crate::CAD_STAC_SEARCH_VERSION): crate::StacSearch => crate::StacSearched, crate::StacSearched;
            CAD_STAC_PREPARE(crate::CAD_STAC_PREPARE_VERSION): crate::StacPrepare => crate::StacPrepared, crate::StacPrepared;
            CAD_TIME_QUERY(crate::CAD_TIME_QUERY_VERSION): crate::TimeQuery => crate::TimeQueried, crate::TimeQueried;
            CAD_SENSORS_INGEST(crate::CAD_SENSORS_INGEST_VERSION): crate::SensorsIngest => crate::SensorsIngested, crate::SensorsIngestPlan;
            CAD_SENSORS_LATEST(crate::CAD_SENSORS_LATEST_VERSION): crate::SensorsLatest => crate::SensorsLatestAnswer, crate::SensorsLatestAnswer;
            CAD_POINTCLOUDS_DESCRIBE(crate::CAD_POINTCLOUDS_DESCRIBE_VERSION): crate::PointCloudsDescribe => crate::PointCloudsDescribed, crate::PointCloudsDescribed;
            CAD_POINTCLOUDS_QUERY(crate::CAD_POINTCLOUDS_QUERY_VERSION): crate::PointCloudsQuery => crate::PointCloudsQueried, crate::PointCloudsQueried;
            CAD_POINTCLOUDS_REGION(crate::CAD_POINTCLOUDS_REGION_VERSION): crate::PointCloudsRegion => crate::PointCloudsRegioned, crate::PointCloudsRegioned;
            CAD_POINTCLOUDS_PROFILE(crate::CAD_POINTCLOUDS_PROFILE_VERSION): crate::PointCloudsProfile => crate::PointCloudsProfiled, crate::PointCloudsProfiled;
            CAD_MESHES_DESCRIBE(crate::CAD_MESHES_DESCRIBE_VERSION): crate::MeshesDescribe => crate::MeshesDescribed, crate::MeshesDescribed;
            CAD_MESHES_QUERY(crate::CAD_MESHES_QUERY_VERSION): crate::MeshesQuery => crate::MeshesQueried, crate::MeshesQueried;
            CAD_MESHES_REGION(crate::CAD_MESHES_REGION_VERSION): crate::MeshesRegion => crate::MeshesRegioned, crate::MeshesRegioned;
            CAD_MESHES_PROFILE(crate::CAD_MESHES_PROFILE_VERSION): crate::MeshesProfile => crate::MeshesProfiled, crate::MeshesProfiled;
            CAD_SCHEDULES_CREATE(crate::CAD_SCHEDULES_CREATE_VERSION): crate::SchedulesCreate => crate::SchedulesCreated, crate::SchedulesPlan;
            CAD_EXTRACT_RUN(crate::CAD_EXTRACT_RUN_VERSION): crate::ExtractRun => crate::ExtractRan, crate::ExtractRan;
            CAD_EXTRACT_TABLE(crate::CAD_EXTRACT_TABLE_VERSION): crate::ExtractTable => crate::ExtractTabled, crate::ExtractTablePlan;
            CAD_SCHEDULES_EDIT(crate::CAD_SCHEDULES_EDIT_VERSION): crate::SchedulesEdit => crate::SchedulesEdited, crate::SchedulesEdited;
            CAD_SPACES_EDIT(crate::CAD_SPACES_EDIT_VERSION): crate::SpacesEdit => crate::SpacesEdited, crate::SpacesEdited;
            CAD_SPACES_QUANTITIES(crate::CAD_SPACES_QUANTITIES_VERSION): crate::SpacesQuantities => crate::SpacesQuantified, crate::SpacesQuantified;
            CAD_OPENINGS_EDIT(crate::CAD_OPENINGS_EDIT_VERSION): crate::OpeningsEdit => crate::OpeningsEdited, crate::OpeningsEdited;
            CAD_OPENINGS_DISTANCES(crate::CAD_OPENINGS_DISTANCES_VERSION): crate::OpeningsDistancesInput => crate::OpeningsDistances, crate::OpeningsDistances;
            CAD_OPENING_TYPES_EDIT(crate::CAD_OPENING_TYPES_EDIT_VERSION): crate::OpeningTypesEdit => crate::OpeningTypesEdited, crate::OpeningTypesEdited;
            CAD_ELEMENT_TYPES_EDIT(crate::CAD_ELEMENT_TYPES_EDIT_VERSION): crate::ElementTypesEdit => crate::ElementTypesEdited, crate::ElementTypesEdited;
            CAD_MODULES_EDIT(crate::CAD_MODULES_EDIT_VERSION): crate::ModulesEdit => crate::ModulesEdited, crate::ModulesEdited;
            CAD_MATERIALS_EDIT(crate::CAD_MATERIALS_EDIT_VERSION): crate::MaterialsEdit => crate::MaterialsEdited, crate::MaterialsEdited;
            CAD_MODULES_QUERY(crate::CAD_MODULES_QUERY_VERSION): crate::ModulesQuery => crate::ModulesQueried, crate::ModulesQueried;
            CAD_OPTIONS_EDIT(crate::CAD_OPTIONS_EDIT_VERSION): crate::OptionsEdit => crate::OptionsEdited, crate::OptionsEdited;
            CAD_OPTIONS_QUERY(crate::CAD_OPTIONS_QUERY_VERSION): crate::OptionsQuery => crate::OptionsQueried, crate::OptionsQueried;
            CAD_ELEVATIONS_EDIT(crate::CAD_ELEVATIONS_EDIT_VERSION): crate::ElevationsEdit => crate::ElevationsEdited, crate::ElevationsEdited;
            CAD_ELEVATIONS_QUERY(crate::CAD_ELEVATIONS_QUERY_VERSION): crate::ElevationsQuery => crate::ElevationsQueried, crate::ElevationsQueried;
            CAD_SECTIONS_EDIT(crate::CAD_SECTIONS_EDIT_VERSION): crate::BuildingSectionsEdit => crate::BuildingSectionsEdited, crate::BuildingSectionsEdited;
            CAD_SECTIONS_QUERY(crate::CAD_SECTIONS_QUERY_VERSION): crate::BuildingSectionsQuery => crate::BuildingSectionsQueried, crate::BuildingSectionsQueried;
            CAD_OPENINGS_QUERY(crate::CAD_OPENINGS_QUERY_VERSION): crate::OpeningsQuery => crate::OpeningsQueried, crate::OpeningsQueried;
            CAD_ARCH_AUDIT(crate::CAD_ARCH_AUDIT_VERSION): crate::ArchAudit => crate::ArchAudited, crate::ArchAudited;
            CAD_ARCH_WALK(crate::CAD_ARCH_WALK_VERSION): crate::ArchWalk => crate::ArchWalked, crate::ArchWalked;
            CAD_ARCH_EXCEPTIONS(crate::CAD_ARCH_EXCEPTIONS_VERSION): crate::ArchExceptions => crate::ArchExceptionsEdited, crate::ArchExceptionsEdited;
            CAD_PROGRAM_EDIT(crate::CAD_PROGRAM_EDIT_VERSION): crate::ProgramEdit => crate::ProgramEdited, crate::ProgramEdited;
            CAD_PROGRAM_CHECK(crate::CAD_PROGRAM_CHECK_VERSION): crate::ProgramCheck => crate::ProgramChecked, crate::ProgramChecked;
            CAD_LEVELS_ASSIGN(crate::CAD_LEVELS_ASSIGN_VERSION): crate::LevelsAssign => crate::LevelsAssigned, crate::LevelsAssigned;
            CAD_ARCH_PERFORMANCE(crate::CAD_ARCH_PERFORMANCE_VERSION): crate::ArchPerformance => crate::ArchPerformanceDone, crate::ArchPerformanceDone;
            CAD_FORM_ANSWER(crate::CAD_FORM_ANSWER_VERSION): crate::ArchFormAnswers => crate::ArchFormAnswersDone, crate::ArchFormAnswersDone;
            CAD_UNDERLAY_EDIT(crate::CAD_UNDERLAY_EDIT_VERSION): crate::UnderlayEdit => crate::UnderlayEdited, crate::UnderlayEdited;
            CAD_UNDERLAY_CHECK(crate::CAD_UNDERLAY_CHECK_VERSION): crate::UnderlayCheck => crate::UnderlayChecked, crate::UnderlayChecked;
            CAD_DELIVERY_EDIT(crate::CAD_DELIVERY_EDIT_VERSION): crate::DeliveryEdit => crate::DeliveryEdited, crate::DeliveryEdited;
            CAD_ZONING_PARCEL(crate::CAD_ZONING_PARCEL_VERSION): crate::ZoningParcel => crate::ZoningParcelDecided, crate::ZoningParcelDecided;
            CAD_NORTH_CREATE(crate::CAD_NORTH_CREATE_VERSION): crate::NorthCreate => crate::NorthCreated, crate::NorthPlan;
            CAD_REVISIONS_MARK(crate::CAD_REVISIONS_MARK_VERSION): crate::RevisionsMark => crate::RevisionMarked, crate::RevisionPlan;
            CAD_LEGENDS_MATERIALS(crate::CAD_LEGENDS_MATERIALS_VERSION): crate::LegendsMaterials => crate::LegendMade, crate::LegendPlan;
            CAD_CASEWORK_RUN(crate::CAD_CASEWORK_RUN_VERSION): crate::CaseworkRun => crate::CaseworkBuilt, crate::CaseworkPlan;
            CAD_CASEWORK_EDIT(crate::CAD_CASEWORK_EDIT_VERSION): crate::CaseworkEdit => crate::CaseworkBuilt, crate::CaseworkPlan;
            CAD_CASEWORK_QUERY(crate::CAD_CASEWORK_QUERY_VERSION): crate::CaseworkQuery => crate::CaseworkRuns, crate::CaseworkRuns;
            CAD_ENTITIES_FLATTEN(crate::CAD_ENTITIES_FLATTEN_VERSION): crate::EntitiesFlatten => crate::EntitiesFlattened, crate::EntitiesFlattened;
            CAD_ENTITIES_ORDER(crate::CAD_ENTITIES_ORDER_VERSION): crate::EntitiesOrder => crate::EntitiesOrdered, crate::EntitiesOrderPlan;
            CAD_ANNOTATIONS_SCALES(crate::CAD_ANNOTATIONS_SCALES_VERSION): crate::AnnotationsScales => crate::AnnotationsScaled, crate::AnnotationsScalesPlan;
            CAD_ENTITIES_OFFSET(crate::CAD_ENTITIES_OFFSET_VERSION): crate::EntitiesOffset => crate::EntitiesOffsetMade, crate::EntitiesOffsetPlan;
            CAD_DIMENSIONS_REASSOCIATE(crate::CAD_DIMENSIONS_REASSOCIATE_VERSION): crate::DimensionsReassociate => crate::DimensionsReassociated, crate::DimensionsReassociatePlan;
            CAD_DIMENSION_SETS_CREATE(crate::CAD_DIMENSION_SETS_VERSION): crate::DimensionSetsCreateInput => crate::DimensionSetsChanged, crate::DimensionSetsPlan;
            CAD_DIMENSION_SETS_EDIT(crate::CAD_DIMENSION_SETS_VERSION): crate::DimensionSetsEditInput => crate::DimensionSetsChanged, crate::DimensionSetsPlan;
            CAD_DIMENSION_SETS_QUERY(crate::CAD_DIMENSION_SETS_VERSION): crate::DimensionSetsQueryInput => crate::DimensionSetsQueried, crate::DimensionSetsQueried;
            CAD_DIMENSIONS_CREATE(crate::CAD_DIMENSIONS_CREATE_VERSION): crate::DimensionsCreate => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_DIMENSIONS_EDIT(crate::CAD_DIMENSIONS_EDIT_VERSION): crate::DimensionsEdit => crate::DimensionsEdited, crate::DimensionsEditPlan;
            CAD_DIMENSIONS_QUERY(crate::CAD_DIMENSIONS_QUERY_VERSION): crate::DimensionsQuery => crate::DimensionsRead, crate::DimensionsRead;
            CAD_FIELDS_EDIT(crate::CAD_FIELDS_EDIT_VERSION): crate::FieldsEdit => crate::FieldsEdited, crate::TextsPlan;
            CAD_TABLES_EDIT(crate::CAD_TABLES_EDIT_VERSION): crate::TablesEdit => crate::TablesEdited, crate::TablesPlan;
            CAD_LEADERS_EDIT(crate::CAD_LEADERS_EDIT_VERSION): crate::LeadersEdit => crate::LeadersEdited, crate::LeadersPlan;
            CAD_HATCHES_EDIT(crate::CAD_HATCHES_EDIT_VERSION): crate::HatchesEdit => crate::HatchesEdited, crate::HatchesPlan;
            CAD_TEXTS_EDIT(crate::CAD_TEXTS_EDIT_VERSION): crate::TextsEdit => crate::TextsEdited, crate::TextsPlan;
            CAD_TEXTS_CHECK(crate::CAD_TEXTS_CHECK_VERSION): crate::TextsCheck => crate::TextsChecked, crate::TextsChecked;
            CAD_FONTS_REPORT(crate::CAD_FONTS_REPORT_VERSION): crate::FontsReport => crate::FontsReported, crate::FontsReported;
            CAD_ENTITIES_TRIM(crate::CAD_ENTITIES_TRIM_VERSION): crate::EntitiesTrim => crate::EntitiesTrimmed, crate::EntitiesTrimPlan;
            CAD_ENTITIES_EXTEND(crate::CAD_ENTITIES_EXTEND_VERSION): crate::EntitiesTrim => crate::EntitiesTrimmed, crate::EntitiesTrimPlan;
            CAD_ENTITIES_FILLET(crate::CAD_ENTITIES_FILLET_VERSION): crate::EntitiesFillet => crate::EntitiesCornered, crate::EntitiesCornerPlan;
            CAD_ENTITIES_CHAMFER(crate::CAD_ENTITIES_CHAMFER_VERSION): crate::EntitiesChamfer => crate::EntitiesCornered, crate::EntitiesCornerPlan;
            CAD_ENTITIES_STRETCH(crate::CAD_ENTITIES_STRETCH_VERSION): crate::EntitiesStretch => crate::EntitiesStretched, crate::EntitiesStretchPlan;
            CAD_ENTITIES_BREAK(crate::CAD_ENTITIES_BREAK_VERSION): crate::EntitiesBreak => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_JOIN(crate::CAD_ENTITIES_JOIN_VERSION): crate::EntitiesJoin => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_REVERSE(crate::CAD_ENTITIES_REVERSE_VERSION): crate::EntitiesReverse => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_LENGTHEN(crate::CAD_ENTITIES_LENGTHEN_VERSION): crate::EntitiesLengthen => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_DIVIDE(crate::CAD_ENTITIES_DIVIDE_VERSION): crate::EntitiesDivide => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_ENTITIES_BOUNDARY(crate::CAD_ENTITIES_BOUNDARY_VERSION): crate::EntitiesBoundary => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_ENTITIES_HATCH(crate::CAD_ENTITIES_HATCH_VERSION): crate::EntitiesHatch => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_ENTITIES_CREATE(crate::CAD_ENTITIES_CREATE_VERSION): crate::EntitiesCreate => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_ENTITIES_SET(crate::CAD_ENTITIES_SET_VERSION): crate::EntitiesSetProperties => crate::EntitiesPropertiesSet, crate::EntitiesSetPropertiesPlan;
            CAD_BLOCKS_DEFINE(crate::CAD_BLOCKS_DEFINE_VERSION): crate::BlocksDefine => crate::BlockDefined, crate::BlocksDefinePlan;
            CAD_BLOCKS_EDIT(crate::CAD_BLOCKS_EDIT_VERSION): crate::BlocksEdit => crate::BlocksEdited, crate::BlocksEditPlan;
            CAD_BLOCKS_INSERT(crate::CAD_BLOCKS_INSERT_VERSION): crate::BlocksInsert => crate::BlockInserted, crate::BlocksInsertPlan;
            CAD_BLOCKS_REPLACE(crate::CAD_BLOCKS_REPLACE_VERSION): crate::BlocksReplace => crate::BlocksReplaced, crate::BlocksReplaced;
            CAD_BLOCKS_QUERY(crate::CAD_BLOCKS_QUERY_VERSION): crate::BlocksQuery => crate::BlocksQueried, crate::BlocksQueried;
            CAD_BLOCKS_CONVERT(crate::CAD_BLOCKS_CONVERT_VERSION): crate::BlocksConvert => crate::BlocksConverted, crate::BlocksConvertPlan;
            CAD_BLOCKS_FIND(crate::CAD_BLOCKS_FIND_VERSION): crate::BlocksFind => crate::BlocksFound, crate::BlocksFound;
            CAD_BLOCKS_PARAMETERS(crate::CAD_BLOCKS_PARAMETERS_VERSION): crate::BlocksParameters => crate::BlocksParametersOut, crate::BlocksParametersOut;
            CAD_BLOCKS_PROXY(crate::CAD_BLOCKS_PROXY_VERSION): crate::BlocksProxy => crate::BlocksProxied, crate::BlocksProxied;
            CAD_BLOCKS_FREEZE(crate::CAD_BLOCKS_FREEZE_VERSION): crate::BlocksFreeze => crate::BlocksFrozen, crate::BlocksFrozen;
            FILE_IMPORT_BLOCK(crate::FILE_IMPORT_BLOCK_VERSION): crate::ImportBlock => crate::BlockFileImported, crate::BlockFileImported;
            FILE_EXPORT_BLOCK(crate::FILE_EXPORT_BLOCK_VERSION): crate::ExportBlock => crate::BlockFileExported, crate::BlockFileExported;
            FILE_RECOVER(crate::FILE_RECOVER_VERSION): crate::RecoverKcad => crate::KcadRecovered, crate::KcadRecovered;
            FILE_EXCHANGE_CHECK(crate::FILE_EXCHANGE_CHECK_VERSION): crate::ExchangeCheck => crate::ExchangeChecked, crate::ExchangeChecked;
            FILE_EXCHANGE_MATRIX(crate::FILE_EXCHANGE_MATRIX_VERSION): crate::ExchangeMatrix => crate::ExchangeMatrixed, crate::ExchangeMatrixed;
            CAD_LAYERS_SERVICE(crate::CAD_LAYERS_SERVICE_VERSION): crate::LayersService => crate::LayersServiced, crate::LayersServicePlan;
            CAD_NETWORK_DEFINE(crate::CAD_NETWORK_DEFINE_VERSION): crate::NetworkDefine => crate::NetworkDefined, crate::NetworkDefined;
            CAD_LINEARREF_DEFINE(crate::CAD_LINEARREF_DEFINE_VERSION): crate::LinearRefDefine => crate::LinearRefDefined, crate::LinearRefDefined;
            ROAD_TERRAINS_CREATE(crate::ROAD_TERRAINS_CREATE_VERSION): crate::TerrainsCreate => crate::TerrainsWritten, crate::TerrainsWritten;
            ROAD_TERRAINS_EDIT(crate::ROAD_TERRAINS_EDIT_VERSION): crate::TerrainsEdit => crate::TerrainsWritten, crate::TerrainsWritten;
            ROAD_TERRAINS_QUERY(crate::ROAD_TERRAINS_QUERY_VERSION): crate::TerrainsQuery => crate::TerrainsQueried, crate::TerrainsQueried;
            ROAD_TERRAINS_CONTOURS(crate::ROAD_TERRAINS_CONTOURS_VERSION): crate::TerrainsContours => crate::TerrainsContoured, crate::TerrainsContoured;
            ROAD_TERRAINS_SHEET_CONTOURS(crate::ROAD_TERRAINS_SHEET_CONTOURS_VERSION): crate::TerrainsSheetContours => crate::TerrainsSheetContoured, crate::TerrainsSheetContoured;
            ROAD_TERRAINS_SECTIONCHECK(crate::ROAD_TERRAINS_SECTIONCHECK_VERSION): crate::TerrainsSectionCheck => crate::TerrainsSectionChecked, crate::TerrainsSectionChecked;
            ROAD_TERRAINS_ZEROLINE(crate::ROAD_TERRAINS_ZEROLINE_VERSION): crate::TerrainsZeroLine => crate::TerrainsZeroLined, crate::TerrainsZeroLined;
            ROAD_TERRAINS_CUTFILL(crate::ROAD_TERRAINS_CUTFILL_VERSION): crate::TerrainsCutFill => crate::TerrainsCutFilled, crate::TerrainsCutFilled;
            FILE_IMPORT_LANDXML(crate::FILE_IMPORT_LANDXML_VERSION): crate::ImportLandxml => crate::LandxmlImported, crate::LandxmlImported;
            ROAD_ALIGNMENTS_CREATE(crate::ROAD_ALIGNMENTS_CREATE_VERSION): crate::AlignmentsCreate => crate::AlignmentsWritten, crate::AlignmentsWritten;
            ROAD_ALIGNMENTS_EDIT(crate::ROAD_ALIGNMENTS_EDIT_VERSION): crate::AlignmentsEdit => crate::AlignmentsWritten, crate::AlignmentsWritten;
            ROAD_ALIGNMENTS_QUERY(crate::ROAD_ALIGNMENTS_QUERY_VERSION): crate::AlignmentsQuery => crate::AlignmentsQueried, crate::AlignmentsQueried;
            ROAD_ALIGNMENTS_LABEL(crate::ROAD_ALIGNMENTS_LABEL_VERSION): crate::AlignmentsLabel => crate::AlignmentsLabelled, crate::AlignmentsLabelled;
            ROAD_PROFILES_CREATE(crate::ROAD_PROFILES_CREATE_VERSION): crate::ProfilesCreate => crate::ProfilesWritten, crate::ProfilesWritten;
            ROAD_PROFILES_EDIT(crate::ROAD_PROFILES_EDIT_VERSION): crate::ProfilesEdit => crate::ProfilesWritten, crate::ProfilesWritten;
            ROAD_PROFILES_QUERY(crate::ROAD_PROFILES_QUERY_VERSION): crate::ProfilesQuery => crate::ProfilesQueried, crate::ProfilesQueried;
            ROAD_PROFILES_DRAW(crate::ROAD_PROFILES_DRAW_VERSION): crate::ProfilesDraw => crate::ProfilesDrawn, crate::ProfilesDrawn;
            ROAD_PROFILES_SIGHT(crate::ROAD_PROFILES_SIGHT_VERSION): crate::ProfilesSight => crate::ProfilesSightRead, crate::ProfilesSightRead;
            ROAD_PROFILES_PROPOSE(crate::ROAD_PROFILES_PROPOSE_VERSION): crate::ProfilesPropose => crate::ProfileProposed, crate::ProfileProposed;
            ROAD_ALIGNMENTS_CHECK(crate::ROAD_ALIGNMENTS_CHECK_VERSION): crate::AlignmentsCheck => crate::AlignmentsChecked, crate::AlignmentsChecked;
            ROAD_PROFILES_CHECK(crate::ROAD_PROFILES_CHECK_VERSION): crate::RoadProfilesCheck => crate::RoadProfilesChecked, crate::RoadProfilesChecked;
            ROAD_PROFILES_LENGTHS(crate::ROAD_PROFILES_LENGTHS_VERSION): crate::RoadProfilesLengths => crate::RoadProfileLengths, crate::RoadProfileLengths;
            ROAD_TEMPLATES_EDIT(crate::ROAD_TEMPLATES_EDIT_VERSION): crate::TemplatesEdit => crate::TemplatesWritten, crate::TemplatesWritten;
            ROAD_SECTIONS_EDIT(crate::ROAD_SECTIONS_EDIT_VERSION): crate::SectionsEdit => crate::SectionsWritten, crate::SectionsWritten;
            ROAD_SECTIONS_QUERY(crate::ROAD_SECTIONS_QUERY_VERSION): crate::SectionsQuery => crate::SectionsQueried, crate::SectionsQueried;
            ROAD_SECTIONS_DRAW(crate::ROAD_SECTIONS_DRAW_VERSION): crate::SectionsDraw => crate::SectionsDrawn, crate::SectionsDrawn;
            ROAD_SUPERELEVATIONS_EDIT(crate::ROAD_SUPERELEVATIONS_EDIT_VERSION): crate::SuperelevationsEdit => crate::SuperelevationsWritten, crate::SuperelevationsWritten;
            ROAD_SUPERELEVATIONS_QUERY(crate::ROAD_SUPERELEVATIONS_QUERY_VERSION): crate::SuperelevationsQuery => crate::SuperelevationsQueried, crate::SuperelevationsQueried;
            ROAD_SUPERELEVATIONS_CHECK(crate::ROAD_SUPERELEVATIONS_CHECK_VERSION): crate::SuperelevationsCheck => crate::SuperelevationsChecked, crate::SuperelevationsChecked;
            ROAD_SUPERELEVATIONS_WIDEN(crate::ROAD_SUPERELEVATIONS_WIDEN_VERSION): crate::SuperelevationsWiden => crate::SuperelevationsWidened, crate::SuperelevationsWidened;
            ROAD_SUPERELEVATIONS_TRANSITIONS(crate::ROAD_SUPERELEVATIONS_TRANSITIONS_VERSION): crate::SuperelevationsTransitions => crate::SuperelevationsTransitioned, crate::SuperelevationsTransitioned;
            ROAD_CORRIDORS_EDIT(crate::ROAD_CORRIDORS_EDIT_VERSION): crate::CorridorsEdit => crate::CorridorsWritten, crate::CorridorsWritten;
            ROAD_CORRIDORS_QUERY(crate::ROAD_CORRIDORS_QUERY_VERSION): crate::CorridorsQuery => crate::CorridorsQueried, crate::CorridorsQueried;
            ROAD_CORRIDORS_DRAW(crate::ROAD_CORRIDORS_DRAW_VERSION): crate::CorridorsDraw => crate::CorridorsDrawn, crate::CorridorsDrawn;
            ROAD_CORRIDORS_WATER(crate::ROAD_CORRIDORS_WATER_VERSION): crate::CorridorsWater => crate::CorridorsWatered, crate::CorridorsWatered;
            ROAD_CORRIDORS_DAYLIGHTS(crate::ROAD_CORRIDORS_DAYLIGHTS_VERSION): crate::CorridorsDaylights => crate::CorridorDaylights, crate::CorridorDaylights;
            ROAD_CORRIDORS_PROTECTED(crate::ROAD_CORRIDORS_PROTECTED_VERSION): crate::CorridorsProtected => crate::CorridorProtected, crate::CorridorProtected;
            ROAD_CORRIDORS_PREFLIGHT(crate::ROAD_CORRIDORS_PREFLIGHT_VERSION): crate::CorridorsPreflight => crate::CorridorPreflight, crate::CorridorPreflight;
            ROAD_VOLUMES_EDIT(crate::ROAD_VOLUMES_EDIT_VERSION): crate::VolumesEdit => crate::VolumesWritten, crate::VolumesWritten;
            ROAD_VOLUMES_QUERY(crate::ROAD_VOLUMES_QUERY_VERSION): crate::VolumesQuery => crate::VolumesQueried, crate::VolumesQueried;
            ROAD_VOLUMES_APPROVE(crate::ROAD_VOLUMES_APPROVE_VERSION): crate::VolumesApprove => crate::VolumesWritten, crate::VolumesWritten;
            ROAD_VOLUMES_UNCERTAINTY(crate::ROAD_VOLUMES_UNCERTAINTY_VERSION): crate::VolumesUncertainty => crate::VolumeUncertaintyReport, crate::VolumeUncertaintyReport;
            ROAD_VOLUMES_PROGRESS(crate::ROAD_VOLUMES_PROGRESS_VERSION): crate::VolumesProgress => crate::VolumeProgressReport, crate::VolumeProgressReport;
            ROAD_VOLUMES_COMPARE(crate::ROAD_VOLUMES_COMPARE_VERSION): crate::VolumesCompare => crate::VolumesCompared, crate::VolumesCompared;
            ROAD_VOLUMES_LEDGER(crate::ROAD_VOLUMES_LEDGER_VERSION): crate::VolumesLedger => crate::VolumeLedgerRead, crate::VolumeLedgerRead;
            ROAD_VOLUMES_STATES(crate::ROAD_VOLUMES_STATES_VERSION): crate::VolumesStates => crate::VolumeStatesRead, crate::VolumeStatesRead;
            ROAD_PROFILES_IMPACT(crate::ROAD_PROFILES_IMPACT_VERSION): crate::ProfilesImpact => crate::ProfileImpact, crate::ProfileImpact;
            ROAD_ALIGNMENTS_IMPACT(crate::ROAD_ALIGNMENTS_IMPACT_VERSION): crate::AlignmentsImpact => crate::AlignmentImpact, crate::AlignmentImpact;
            ROAD_VOLUMES_HISTORY(crate::ROAD_VOLUMES_HISTORY_VERSION): crate::VolumesHistory => crate::VolumeHistoryRead, crate::VolumeHistoryRead;
            ROAD_HAULS_EDIT(crate::ROAD_HAULS_EDIT_VERSION): crate::HaulsEdit => crate::HaulsWritten, crate::HaulsWritten;
            ROAD_HAULS_QUERY(crate::ROAD_HAULS_QUERY_VERSION): crate::HaulsQuery => crate::HaulsQueried, crate::HaulsQueried;
            ROAD_HAULS_PLAN(crate::ROAD_HAULS_PLAN_VERSION): crate::HaulsPlan => crate::HaulPlanned, crate::HaulPlanned;
            ROAD_HAULS_APPROVE(crate::ROAD_HAULS_APPROVE_VERSION): crate::HaulsApprove => crate::HaulsWritten, crate::HaulsWritten;
            ROAD_HAULS_NETWORK(crate::ROAD_HAULS_NETWORK_VERSION): crate::HaulsNetwork => crate::HaulNetworkRead, crate::HaulNetworkRead;
            ROAD_HAULS_TRUCKS(crate::ROAD_HAULS_TRUCKS_VERSION): crate::HaulsTrucks => crate::HaulTrucked, crate::HaulTrucked;
            ROAD_GUARDRAILS_EDIT(crate::ROAD_GUARDRAILS_EDIT_VERSION): crate::GuardrailsEdit => crate::GuardrailsWritten, crate::GuardrailsWritten;
            ROAD_GUARDRAILS_QUERY(crate::ROAD_GUARDRAILS_QUERY_VERSION): crate::GuardrailsQuery => crate::GuardrailsQueried, crate::GuardrailsQueried;
            ROAD_GUARDRAILS_DRAW(crate::ROAD_GUARDRAILS_DRAW_VERSION): crate::GuardrailsDraw => crate::GuardrailsDrawn, crate::GuardrailsDrawn;
            ROAD_CULVERTS_EDIT(crate::ROAD_CULVERTS_EDIT_VERSION): crate::CulvertsEdit => crate::CulvertsWritten, crate::CulvertsWritten;
            ROAD_CULVERTS_QUERY(crate::ROAD_CULVERTS_QUERY_VERSION): crate::CulvertsQuery => crate::CulvertsQueried, crate::CulvertsQueried;
            ROAD_CULVERTS_DRAW(crate::ROAD_CULVERTS_DRAW_VERSION): crate::CulvertsDraw => crate::CulvertsDrawn, crate::CulvertsDrawn;
            ROAD_CULVERTS_HYDRAULICS(crate::ROAD_CULVERTS_HYDRAULICS_VERSION): crate::CulvertsHydraulics => crate::CulvertHydraulicsRead, crate::CulvertHydraulicsRead;
            ROAD_CULVERTS_CLOSURE(crate::ROAD_CULVERTS_CLOSURE_VERSION): crate::CulvertsClosure => crate::CulvertClosureRead, crate::CulvertClosureRead;
            ROAD_PLATFORMS_EDIT(crate::ROAD_PLATFORMS_EDIT_VERSION): crate::PlatformsEdit => crate::PlatformsWritten, crate::PlatformsWritten;
            ROAD_TERRAINS_FROM_CLOUD(crate::ROAD_TERRAINS_FROM_CLOUD_VERSION): crate::TerrainsFromCloud => crate::TerrainsFromCloudWritten, crate::TerrainsFromCloudWritten;
            ROAD_DRAINAGE_QUERY(crate::ROAD_DRAINAGE_QUERY_VERSION): crate::DrainageQuery => crate::DrainageQueried, crate::DrainageQueried;
            ROAD_DRAINAGE_DRAW(crate::ROAD_DRAINAGE_DRAW_VERSION): crate::DrainageDraw => crate::DrainageDrawn, crate::DrainageDrawn;
            ROAD_SWEPT_QUERY(crate::ROAD_SWEPT_QUERY_VERSION): crate::SweptQuery => crate::SweptQueried, crate::SweptQueried;
            ROAD_TERRAINS_ANALYSIS(crate::ROAD_TERRAINS_ANALYSIS_VERSION): crate::TerrainsAnalysis => crate::TerrainsAnalysed, crate::TerrainsAnalysed;
            ROAD_TERRAINS_COMPARE(crate::ROAD_TERRAINS_COMPARE_VERSION): crate::TerrainsCompare => crate::TerrainsCompared, crate::TerrainsCompared;
            ROAD_TERRAINS_QUALITY(crate::ROAD_TERRAINS_QUALITY_VERSION): crate::TerrainsQuality => crate::TerrainsQualityRead, crate::TerrainsQualityRead;
            ROAD_TERRAINS_REPAIR(crate::ROAD_TERRAINS_REPAIR_VERSION): crate::TerrainsRepair => crate::TerrainsRepaired, crate::TerrainsRepaired;
            ROAD_TERRAINS_COVERAGE(crate::ROAD_TERRAINS_COVERAGE_VERSION): crate::TerrainsCoverage => crate::TerrainsCovered, crate::TerrainsCovered;
            ROAD_TERRAINS_LOW_CONFIDENCE_DRAW(crate::ROAD_TERRAINS_LOW_CONFIDENCE_DRAW_VERSION): crate::TerrainsCoverageDraw => crate::TerrainsCoverageDrawn, crate::TerrainsCoverageDrawn;
            ROAD_TERRAINS_DENSITY(crate::ROAD_TERRAINS_DENSITY_VERSION): crate::TerrainsDensity => crate::TerrainsDensityRead, crate::TerrainsDensityRead;
            ROAD_TERRAINS_STOCKPILE(crate::ROAD_TERRAINS_STOCKPILE_VERSION): crate::TerrainsStockpile => crate::TerrainsStockpiled, crate::TerrainsStockpiled;
            ROAD_TERRAINS_SPARSE_DRAW(crate::ROAD_TERRAINS_SPARSE_DRAW_VERSION): crate::TerrainsSparseDraw => crate::TerrainsCoverageDrawn, crate::TerrainsCoverageDrawn;
            ROAD_SWEPT_DRAW(crate::ROAD_SWEPT_DRAW_VERSION): crate::SweptDraw => crate::SweptDrawn, crate::SweptDrawn;
            ROAD_PLATFORMS_QUERY(crate::ROAD_PLATFORMS_QUERY_VERSION): crate::PlatformsQuery => crate::PlatformsQueried, crate::PlatformsQueried;
            ROAD_PLATFORMS_DRAW(crate::ROAD_PLATFORMS_DRAW_VERSION): crate::PlatformsDraw => crate::PlatformsDrawn, crate::PlatformsDrawn;
            ROAD_WALLS_EDIT(crate::ROAD_WALLS_EDIT_VERSION): crate::RetainingWallsEdit => crate::RetainingWallsWritten, crate::RetainingWallsWritten;
            ROAD_WALLS_QUERY(crate::ROAD_WALLS_QUERY_VERSION): crate::RetainingWallsQuery => crate::RetainingWallsQueried, crate::RetainingWallsQueried;
            ROAD_WALLS_DRAW(crate::ROAD_WALLS_DRAW_VERSION): crate::RetainingWallsDraw => crate::RetainingWallsDrawn, crate::RetainingWallsDrawn;
            ROAD_PAY_EDIT(crate::ROAD_PAY_EDIT_VERSION): crate::PayEdit => crate::PayWritten, crate::PayWritten;
            ROAD_PAY_QUERY(crate::ROAD_PAY_QUERY_VERSION): crate::PayQuery => crate::PayQueried, crate::PayQueried;
            ROAD_ROUTES_FIND(crate::ROAD_ROUTES_FIND_VERSION): crate::RoutesFind => crate::RouteFound, crate::RouteFound;
            ROAD_ROUTES_DRAW(crate::ROAD_ROUTES_DRAW_VERSION): crate::RoutesDraw => crate::RoutesDrawn, crate::RoutesDrawn;
            ROAD_JUNCTIONS_EDIT(crate::ROAD_JUNCTIONS_EDIT_VERSION): crate::JunctionsEdit => crate::JunctionsWritten, crate::JunctionsWritten;
            ROAD_JUNCTIONS_QUERY(crate::ROAD_JUNCTIONS_QUERY_VERSION): crate::JunctionsQuery => crate::JunctionsQueried, crate::JunctionsQueried;
            ROAD_JUNCTIONS_CLEARANCE(crate::ROAD_JUNCTIONS_CLEARANCE_VERSION): crate::JunctionsClearance => crate::JunctionsCleared, crate::JunctionsCleared;
            ROAD_JUNCTIONS_TIE(crate::ROAD_JUNCTIONS_TIE_VERSION): crate::JunctionsTie => crate::JunctionsTied, crate::JunctionsTied;
            ROAD_JUNCTIONS_OVERLAP(crate::ROAD_JUNCTIONS_OVERLAP_VERSION): crate::JunctionsOverlap => crate::JunctionsOverlapped, crate::JunctionsOverlapped;
            ROAD_PROJECT_QUERY(crate::ROAD_PROJECT_QUERY_VERSION): crate::RoadProjectQuery => crate::RoadProjectTree, crate::RoadProjectTree;
            ROAD_PROJECT_GRAPH(crate::ROAD_PROJECT_GRAPH_VERSION): crate::RoadProjectGraphQuery => crate::RoadProjectGraph, crate::RoadProjectGraph;
            ROAD_PROJECT_REBUILD(crate::ROAD_PROJECT_REBUILD_VERSION): crate::RoadProjectRebuild => crate::RoadProjectRebuilt, crate::RoadProjectRebuilt;
            ROAD_PROJECT_PRODUCE(crate::ROAD_PROJECT_PRODUCE_VERSION): crate::RoadProjectProduce => crate::RoadProjectProduced, crate::RoadProjectProduced;
            ROAD_PROJECT_EDIT(crate::ROAD_PROJECT_EDIT_VERSION): crate::RoadProjectEdit => crate::RoadProjectEdited, crate::RoadProjectEdited;
            MAP_WORK_QUERY(crate::MAP_WORK_QUERY_VERSION): crate::MapWorkQuery => crate::MapWorkTree, crate::MapWorkTree;
            MAP_WORK_EDIT(crate::MAP_WORK_EDIT_VERSION): crate::MapWorkEdit => crate::MapWorkEdited, crate::MapWorkEdited;
            MAP_WORK_RESTORE(crate::MAP_WORK_RESTORE_VERSION): crate::MapWorkRestore => crate::MapWorkRestored, crate::MapWorkRestored;
            CAD_CRS_FACTORS(crate::CAD_CRS_FACTORS_VERSION): crate::CrsFactors => crate::CrsFactorsRead, crate::CrsFactorsRead;
            MAP_FEATURES_CODE(crate::MAP_FEATURES_CODE_VERSION): crate::FeaturesCode => crate::FeaturesCoded, crate::FeaturesCoded;
            CAD_SURVEY_BASELINES(crate::CAD_SURVEY_BASELINES_VERSION): crate::SurveyBaselines => crate::SurveyBaselinesAdjusted, crate::SurveyBaselinesAdjusted;
            CAD_ENTITIES_GRADE(crate::CAD_ENTITIES_GRADE_VERSION): crate::EntitiesGrade => crate::EntitiesGraded, crate::EntitiesGraded;
            CAD_ENTITIES_RAISE(crate::CAD_ENTITIES_RAISE_VERSION): crate::EntitiesRaise => crate::EntitiesRaised, crate::EntitiesRaised;
            CAD_ENTITIES_DRAPE(crate::CAD_ENTITIES_DRAPE_VERSION): crate::EntitiesDrape => crate::EntitiesDraped, crate::EntitiesDraped;
            CAD_TOPOLOGY_CLEAN(crate::CAD_TOPOLOGY_CLEAN_VERSION): crate::TopologyClean => crate::TopologyCleaned, crate::TopologyCleaned;
            CAD_PARCELS_CHECK(crate::CAD_PARCELS_CHECK_VERSION): crate::ParcelsCheck => crate::ParcelsChecked, crate::ParcelsChecked;
            CAD_PARCELS_BOUNDARIES(crate::CAD_PARCELS_BOUNDARIES_VERSION): crate::ParcelsBoundaries => crate::ParcelsBounded, crate::ParcelsBounded;
            CAD_PARCELS_RECORD(crate::CAD_PARCELS_RECORD_VERSION): crate::ParcelsRecord => crate::ParcelsRecorded, crate::ParcelsRecorded;
            CAD_PARCELS_RECORDS(crate::CAD_PARCELS_RECORDS_VERSION): crate::ParcelsRecords => crate::ParcelsRecordsListed, crate::ParcelsRecordsListed;
            CAD_PARCELS_REPORT(crate::CAD_PARCELS_REPORT_VERSION): crate::ParcelsReport => crate::ParcelsReported, crate::ParcelsReported;
            CAD_PARCELS_TABLE(crate::CAD_PARCELS_TABLE_VERSION): crate::ParcelsTable => crate::ParcelsTabled, crate::ParcelsTablePlan;
            CAD_PARCELS_APPROVE(crate::CAD_PARCELS_APPROVE_VERSION): crate::ParcelsApprove => crate::ParcelsApproved, crate::ParcelsApproved;
            CAD_ASBUILT_REVIEW(crate::CAD_ASBUILT_REVIEW_VERSION): crate::AsbuiltReview => crate::AsbuiltReviewed, crate::AsbuiltReviewed;
            CAD_PARCELS_WITHDRAW(crate::CAD_PARCELS_WITHDRAW_VERSION): crate::ParcelsWithdraw => crate::ParcelsWithdrawn, crate::ParcelsWithdrawn;
            CAD_PIPES_CHECK(crate::CAD_PIPES_CHECK_VERSION): crate::PipesCheck => crate::PipesChecked, crate::PipesChecked;
            CAD_PIPES_PROFILE(crate::CAD_PIPES_PROFILE_VERSION): crate::PipesProfile => crate::PipesProfiled, crate::PipesProfiled;
            CAD_ASBUILT_CHECK(crate::CAD_ASBUILT_CHECK_VERSION): crate::AsbuiltCheck => crate::AsbuiltChecked, crate::AsbuiltChecked;
            CAD_FIELD_PACKAGE(crate::CAD_FIELD_PACKAGE_VERSION): crate::FieldPackage => crate::FieldPackaged, crate::FieldPackaged;
            CAD_ZONING_CHECK(crate::CAD_ZONING_CHECK_VERSION): crate::ZoningCheck => crate::ZoningChecked, crate::ZoningChecked;
            CAD_ZONING_SYMBOLIZE(crate::CAD_ZONING_SYMBOLIZE_VERSION): crate::ZoningSymbolize => crate::ZoningSymbolized, crate::ZoningSymbolized;
            CAD_ZONING_DRAFT(crate::CAD_ZONING_DRAFT_VERSION): crate::ZoningDraft => crate::ZoningDrafted, crate::ZoningDrafted;
            CAD_SCENARIOS_IMPACT(crate::CAD_SCENARIOS_IMPACT_VERSION): crate::ScenariosImpact => crate::ScenariosImpacted, crate::ScenariosImpacted;
            CAD_SCENARIOS_RECORD(crate::CAD_SCENARIOS_RECORD_VERSION): crate::ScenariosRecord => crate::ScenariosRecorded, crate::ScenariosRecorded;
            CAD_READJUSTMENT_DISTRIBUTE(crate::CAD_READJUSTMENT_DISTRIBUTE_VERSION): crate::ReadjustmentDistribute => crate::ReadjustmentDistributed, crate::ReadjustmentDistributed;
            CAD_READJUSTMENT_SCOPE(crate::CAD_READJUSTMENT_SCOPE_VERSION): crate::ReadjustmentScope => crate::ReadjustmentScoped, crate::ReadjustmentScoped;
            CAD_READJUSTMENT_SHEETS(crate::CAD_READJUSTMENT_SHEETS_VERSION): crate::ReadjustmentSheets => crate::ReadjustmentSheetsMade, crate::ReadjustmentSheetsMade;
            CAD_ORTHOPHOTO_CHECK(crate::CAD_ORTHOPHOTO_CHECK_VERSION): crate::OrthophotoCheck => crate::OrthophotoChecked, crate::OrthophotoChecked;
            CAD_POINTCLOUDS_REGISTER(crate::CAD_POINTCLOUDS_REGISTER_VERSION): crate::PointCloudsRegister => crate::PointCloudsRegistered, crate::PointCloudsRegistered;
            CAD_POINTCLOUDS_NETWORK(crate::CAD_POINTCLOUDS_NETWORK_VERSION): crate::PointCloudsNetwork => crate::PointCloudsNetworked, crate::PointCloudsNetworked;
            CAD_POINTCLOUDS_PLACE(crate::CAD_POINTCLOUDS_PLACE_VERSION): crate::PointCloudsPlace => crate::PointCloudsPlaced, crate::EntitiesEditPlan;
            CAD_ORTHOPHOTO_COMPARE(crate::CAD_ORTHOPHOTO_COMPARE_VERSION): crate::OrthophotoCompare => crate::OrthophotoCompared, crate::OrthophotoCompared;
            CAD_ORTHOPHOTO_SEAMLINES(crate::CAD_ORTHOPHOTO_SEAMLINES_VERSION): crate::OrthophotoSeamlines => crate::OrthophotoSeamlinesBuilt, crate::OrthophotoSeamlinesBuilt;
            CAD_ORTHOPHOTO_NETWORK(crate::CAD_ORTHOPHOTO_NETWORK_VERSION): crate::OrthophotoNetwork => crate::OrthophotoNetworkBuilt, crate::OrthophotoNetworkBuilt;
            CAD_ORTHOPHOTO_FOOTPRINT(crate::CAD_ORTHOPHOTO_FOOTPRINT_VERSION): crate::OrthophotoFootprint => crate::OrthophotoFootprintBuilt, crate::OrthophotoFootprintBuilt;
            CAD_POINTCLOUDS_OVERLAP(crate::CAD_POINTCLOUDS_OVERLAP_VERSION): crate::PointCloudsOverlap => crate::PointCloudsOverlapped, crate::PointCloudsOverlapped;
            MAP_SURVEY_QUERY(crate::MAP_SURVEY_QUERY_VERSION): crate::MapSurveyQuery => crate::MapSurveyTree, crate::MapSurveyTree;
            MAP_SURVEY_NETWORK(crate::MAP_SURVEY_NETWORK_VERSION): crate::MapSurveyNetwork => crate::MapSurveyNetworked, crate::MapSurveyNetworked;
            MAP_FEATURES_RECONCILE(crate::MAP_FEATURES_RECONCILE_VERSION): crate::FeaturesReconcile => crate::FeaturesReconciled, crate::FeaturesReconciled;
            MAP_SURVEY_EDIT(crate::MAP_SURVEY_EDIT_VERSION): crate::MapSurveyEdit => crate::MapSurveyEdited, crate::MapSurveyEdited;
            ROAD_JUNCTIONS_DRAW(crate::ROAD_JUNCTIONS_DRAW_VERSION): crate::JunctionsDraw => crate::JunctionsDrawn, crate::JunctionsDrawn;
            ROAD_STAKEOUT_QUERY(crate::ROAD_STAKEOUT_QUERY_VERSION): crate::StakeoutQuery => crate::StakeoutQueried, crate::StakeoutQueried;
            FILE_EXPORT_LANDXML(crate::FILE_EXPORT_LANDXML_VERSION): crate::ExportLandxml => crate::LandxmlExported, crate::LandxmlExported;
            FILE_EXPORT_IFC(crate::FILE_EXPORT_IFC_VERSION): crate::ExportIfc => crate::IfcExported, crate::IfcExported;
            CAD_ARCH_IFC(crate::CAD_ARCH_IFC_VERSION): crate::ExportIfcBuilding => crate::IfcBuildingExported, crate::IfcBuildingExported;
            CAD_IFC_INSPECT(crate::CAD_IFC_INSPECT_VERSION): crate::IfcInspect => crate::IfcInspected, crate::IfcInspected;
            CAD_IFC_COMPARE(crate::CAD_IFC_COMPARE_VERSION): crate::IfcCompare => crate::IfcCompared, crate::IfcCompared;
            CAD_BCF_WRITE(crate::CAD_BCF_WRITE_VERSION): crate::BcfWrite => crate::BcfWritten, crate::BcfWritten;
            CAD_BCF_READ(crate::CAD_BCF_READ_VERSION): crate::BcfRead => crate::BcfReadOutput, crate::BcfReadOutput;
            FILE_EXPORT_GLTF(crate::FILE_EXPORT_GLTF_VERSION): crate::ExportGltf => crate::GltfExported, crate::GltfExported;
            ROAD_STAKEOUT_SEND(crate::ROAD_STAKEOUT_SEND_VERSION): crate::StakeoutSend => crate::StakeoutSent, crate::StakeoutSent;
            ROAD_SHEETS_PLAN(crate::ROAD_SHEETS_PLAN_VERSION): crate::RoadSheetsPlan => crate::RoadSheetsLaid, crate::RoadSheetsLaid;
            ROAD_SHEETS_SECTIONS(crate::ROAD_SHEETS_SECTIONS_VERSION): crate::RoadSheetsSections => crate::RoadSheetsLaid, crate::RoadSheetsLaid;
            ROAD_ALIGNMENTS_FIT(crate::ROAD_ALIGNMENTS_FIT_VERSION): crate::AlignmentsFit => crate::AlignmentFitted, crate::AlignmentFitted;
            ROAD_PROFILES_FIT(crate::ROAD_PROFILES_FIT_VERSION): crate::ProfilesFit => crate::ProfileFitted, crate::ProfileFitted;
            ROAD_ALIGNMENTS_IMPORT(crate::ROAD_ALIGNMENTS_IMPORT_VERSION): crate::AlignmentsImport => crate::AlignmentsImported, crate::AlignmentsImported;
            CAD_SUBNETWORKS_FIND(crate::CAD_SUBNETWORKS_FIND_VERSION): crate::SubnetworksFind => crate::SubnetworksFound, crate::SubnetworksFound;
            CAD_SUBNETWORKS_UPDATE(crate::CAD_SUBNETWORKS_UPDATE_VERSION): crate::SubnetworksUpdate => crate::SubnetworksUpdated, crate::SubnetworksUpdated;
            CAD_ADDRESSES_DEFINE(crate::CAD_ADDRESSES_DEFINE_VERSION): crate::AddressesDefine => crate::AddressesDefined, crate::AddressesDefined;
            CAD_ADDRESSES_CHECK(crate::CAD_ADDRESSES_CHECK_VERSION): crate::AddressesCheck => crate::AddressesChecked, crate::AddressesChecked;
            CAD_ADDRESSES_COMPARE(crate::CAD_ADDRESSES_COMPARE_VERSION): crate::AddressesCompare => crate::AddressesCompared, crate::AddressesCompared;
            CAD_ADDRESSES_NORMALIZE(crate::CAD_ADDRESSES_NORMALIZE_VERSION): crate::AddressesNormalize => crate::AddressesNormalized, crate::AddressesNormalized;
            CAD_TOPOLOGY_CHECK(crate::CAD_TOPOLOGY_CHECK_VERSION): crate::TopologyCheck => crate::TopologyChecked, crate::TopologyChecked;
            CAD_TOPOLOGY_EXCEPTIONS(crate::CAD_TOPOLOGY_EXCEPTIONS_VERSION): crate::TopologyExceptions => crate::TopologyExceptionsEdited, crate::TopologyExceptionsEdited;
            CAD_TOPOLOGY_REPAIR(crate::CAD_TOPOLOGY_REPAIR_VERSION): crate::TopologyRepair => crate::TopologyRepaired, crate::TopologyRepaired;
            CAD_LAYERS_TIME(crate::CAD_LAYERS_TIME_VERSION): crate::LayersTime => crate::LayersTimed, crate::LayersTimePlan;
            CAD_SCENARIOS_EDIT(crate::CAD_SCENARIOS_EDIT_VERSION): crate::ScenariosEdit => crate::ScenariosEdited, crate::ScenariosEditPlan;
            CAD_LAYERS_FILTER(crate::CAD_LAYERS_FILTER_VERSION): crate::LayersFilter => crate::LayersFiltered, crate::LayersFilterPlan;
            CAD_LAYERS_DATA(crate::CAD_LAYERS_DATA_VERSION): crate::LayersData => crate::LayersDataDone, crate::LayersDataPlan;
            CAD_LAYERS_ROWS(crate::CAD_LAYERS_ROWS_VERSION): crate::LayersRows => crate::LayerRowsAnswer, crate::LayerRowsAnswer;
            CAD_LAYERS_CLASSES(crate::CAD_LAYERS_CLASSES_VERSION): crate::LayersClasses => crate::LayerClassesAnswer, crate::LayerClassesAnswer;
            CAD_LAYERS_EXPORT(crate::CAD_LAYERS_EXPORT_VERSION): crate::LayersExport => crate::LayersExported, crate::LayersExported;
            CAD_LAYERS_CREATE(crate::CAD_LAYERS_CREATE_VERSION): crate::LayersCreate => crate::LayersCreated, crate::LayersCreated;
            CAD_LAYERS_COLUMNS(crate::CAD_LAYERS_COLUMNS_VERSION): crate::LayersColumns => crate::LayersColumnsDone, crate::LayersColumnsDone;
            CAD_LAYERS_MIGRATE(crate::CAD_LAYERS_MIGRATE_VERSION): crate::LayersMigrate => crate::LayersMigrated, crate::LayersMigrated;
            CAD_LAYERS_SESSION(crate::CAD_LAYERS_SESSION_VERSION): crate::LayersSession => crate::LayersSessionDone, crate::LayersSessionDone;
            CAD_LAYERS_CRS(crate::CAD_LAYERS_CRS_VERSION): crate::LayersCrs => crate::LayersCrsSet, crate::LayersCrsSet;
            CAD_LAYERS_REPROJECT(crate::CAD_LAYERS_REPROJECT_VERSION): crate::LayersReproject => crate::LayersReprojected, crate::LayersReprojected;
            CAD_LAYERS_TABLE(crate::CAD_LAYERS_TABLE_VERSION): crate::LayersTable => crate::LayersComposed, crate::LayersComposePlan;
            CAD_LAYERS_SUBTYPES(crate::CAD_LAYERS_SUBTYPES_VERSION): crate::LayersSubtypes => crate::LayersComposed, crate::LayersComposePlan;
            CAD_LAYERS_CONTINGENTS(crate::CAD_LAYERS_CONTINGENTS_VERSION): crate::LayersContingents => crate::LayersComposed, crate::LayersComposePlan;
            CAD_LAYERS_RULES(crate::CAD_LAYERS_RULES_VERSION): crate::LayersRules => crate::LayersComposed, crate::LayersComposePlan;
            CAD_LAYERS_INDEXES(crate::CAD_LAYERS_INDEXES_VERSION): crate::LayersIndexes => crate::LayersComposed, crate::LayersComposePlan;
            CAD_LAYERS_COMPOSE(crate::CAD_LAYERS_COMPOSE_VERSION): crate::LayersCompose => crate::LayersComposed, crate::LayersComposePlan;
            CAD_LAYERS_INFO(crate::CAD_LAYERS_INFO_VERSION): crate::LayersInfo => crate::LayersInformed, crate::LayersInfoPlan;
            CAD_LAYERS_LABELS(crate::CAD_LAYERS_LABELS_VERSION): crate::LayersLabels => crate::LayersLabelled, crate::LayersLabelsPlan;
            CAD_LABELS_PIN(crate::CAD_LABELS_PIN_VERSION): crate::LabelsPin => crate::LabelsPinned, crate::LabelsPinPlan;
            CAD_LABELS_REPORT(crate::CAD_LABELS_REPORT_VERSION): crate::LabelsReport => crate::LabelsReported, crate::LabelsReported;
            CAD_LAYERS_RENDERER(crate::CAD_LAYERS_RENDERER_VERSION): crate::LayersRenderer => crate::LayersRendered, crate::LayersRendererPlan;
            CAD_LAYERS_EDIT(crate::CAD_LAYERS_EDIT_VERSION): crate::LayersEdit => crate::LayersEdited, crate::LayersEdited;
            CAD_LAYERS_SET(crate::CAD_LAYERS_SET_VERSION): crate::LayersSet => crate::LayersChanged, crate::LayersChanged;
            CAD_LAYERS_STATES(crate::CAD_LAYERS_STATES_VERSION): crate::LayersStates => crate::LayerStatesDone, crate::LayerStatesDone;
            CAD_LAYERS_FIND(crate::CAD_LAYERS_FIND_VERSION): crate::LayersFind => crate::LayersFound, crate::LayersFound;
            CAD_FIELDS_USAGE(crate::CAD_FIELDS_USAGE_VERSION): crate::FieldsUsage => crate::FieldsUsed, crate::FieldsUsed;
            CAD_LAYERS_TRANSLATE(crate::CAD_LAYERS_TRANSLATE_VERSION): crate::LayersTranslate => crate::LayersTranslated, crate::LayersTranslated;
            CAD_STANDARDS_PALETTES(crate::CAD_STANDARDS_PALETTES_VERSION): crate::StandardsPalettes => crate::StandardsPalettesRead, crate::StandardsPalettesRead;
            CAD_STANDARDS_RESOLVE(crate::CAD_STANDARDS_RESOLVE_VERSION): crate::StandardsResolve => crate::StandardsResolved, crate::StandardsResolved;
            CAD_STANDARDS_CONFLICTS(crate::CAD_STANDARDS_CONFLICTS_VERSION): crate::StandardsConflicts => crate::StandardsConflictsReport, crate::StandardsConflictsReport;
            CAD_STANDARDS_INSTALL(crate::CAD_STANDARDS_INSTALL_VERSION): crate::StandardsInstall => crate::StandardsInstalled, crate::StandardsInstalled;
            CAD_STANDARDS_EXCEPTIONS(crate::CAD_STANDARDS_EXCEPTIONS_VERSION): crate::StandardsExceptions => crate::StandardsExceptionsEdited, crate::StandardsExceptionsEdited;
            CAD_DRAWING_REPAIR(crate::CAD_DRAWING_REPAIR_VERSION): crate::DrawingRepair => crate::DrawingRepaired, crate::DrawingRepaired;
            CAD_DRAWING_TAKE(crate::CAD_DRAWING_TAKE_VERSION): crate::DrawingTake => crate::DrawingTaken, crate::DrawingTaken;
            CAD_REVIEW_NOTES_EDIT(crate::CAD_REVIEW_NOTES_EDIT_VERSION): crate::ReviewNotesEdit => crate::ReviewNotesEdited, crate::ReviewNotesEdited;
            CAD_REVIEW_NOTES_LIST(crate::CAD_REVIEW_NOTES_LIST_VERSION): crate::ReviewNotesList => crate::ReviewNotesListed, crate::ReviewNotesListed;
            CAD_STANDARDS_CHECK(crate::CAD_STANDARDS_CHECK_VERSION): crate::StandardsCheck => crate::StandardsReport, crate::StandardsReport;
            CAD_LINE_TYPES_EDIT(crate::CAD_LINE_TYPES_EDIT_VERSION): crate::LineTypesEdit => crate::LineTypesEdited, crate::LineTypesEdited;
            CAD_HATCH_PATTERNS_EDIT(crate::CAD_HATCH_PATTERNS_EDIT_VERSION): crate::HatchPatternsEdit => crate::HatchPatternsEdited, crate::HatchPatternsEdited;
            CAD_LIBRARY_EDIT(crate::CAD_LIBRARY_EDIT_VERSION): crate::LibraryEdit => crate::LibraryEdited, crate::LibraryEdited;
            CAD_STYLES_IMPACT(crate::CAD_STYLES_IMPACT_VERSION): crate::StylesImpact => crate::StyleImpact, crate::StyleImpact;
            CAD_STANDARDS_APPLY(crate::CAD_STANDARDS_APPLY_VERSION): crate::StandardsApply => crate::StandardsApplied, crate::StandardsApplied;
            CAD_STYLES_EDIT(crate::CAD_STYLES_EDIT_VERSION): crate::StylesEdit => crate::StylesEdited, crate::StylesEdited;
            CAD_SETTINGS_SET(crate::CAD_SETTINGS_SET_VERSION): crate::SettingsSet => crate::SettingsChanged, crate::SettingsChanged;
            CAD_UCS_SET(crate::CAD_UCS_SET_VERSION): crate::UcsSet => crate::UcsChanged, crate::UcsChanged;
            CAD_VIEWS_EDIT(crate::CAD_VIEWS_EDIT_VERSION): crate::ViewsEdit => crate::ViewsEdited, crate::ViewsEdited;
            CAD_FORMS_EDIT(crate::CAD_FORMS_EDIT_VERSION): crate::FormsEdit => crate::FormsEdited, crate::FormsEdited;
            CAD_FORMS_VALIDATE(crate::CAD_FORMS_VALIDATE_VERSION): crate::FormsValidate => crate::FormsValidated, crate::FormsValidated;
            CAD_FORMS_SUBMIT(crate::CAD_FORMS_SUBMIT_VERSION): crate::FormsSubmit => crate::FormsSubmitted, crate::FormsSubmitted;
            CAD_FORMS_FILL(crate::CAD_FORMS_FILL_VERSION): crate::FormsFill => crate::FormsFilled, crate::FormsFilled;
            CAD_JOINS_EDIT(crate::CAD_JOINS_EDIT_VERSION): crate::JoinsEdit => crate::JoinsEdited, crate::JoinsEdited;
            CAD_JOINS_QUERY(crate::CAD_JOINS_QUERY_VERSION): crate::JoinsQuery => crate::JoinsAnswer, crate::JoinsAnswer;
            CAD_DATASETS_EDIT(crate::CAD_DATASETS_EDIT_VERSION): crate::DatasetsEdit => crate::DatasetsEdited, crate::DatasetsEditPlan;
            CAD_DATASETS_DESCRIBE(crate::CAD_DATASETS_DESCRIBE_VERSION): crate::DatasetsDescribe => crate::DatasetsDescribed, crate::DatasetsDescribed;
            CAD_RELATIONS_EDIT(crate::CAD_RELATIONS_EDIT_VERSION): crate::RelationsEdit => crate::RelationsEdited, crate::RelationsEdited;
            CAD_FORMS_AUDIT(crate::CAD_FORMS_AUDIT_VERSION): crate::FormsAudit => crate::FormsAudited, crate::FormsAudited;
            CAD_FORMS_TEST(crate::CAD_FORMS_TEST_VERSION): crate::FormsTest => crate::FormsTested, crate::FormsTested;
            CAD_DOMAINS_EDIT(crate::CAD_DOMAINS_EDIT_VERSION): crate::DomainsEdit => crate::DomainsEdited, crate::DomainsEdited;
            CAD_DOMAINS_EXPORT(crate::CAD_DOMAINS_EXPORT_VERSION): crate::DomainsExport => crate::DomainsPackage, crate::DomainsPackage;
            CAD_FIELDS_MIGRATE(crate::CAD_FIELDS_MIGRATE_VERSION): crate::FieldsMigrate => crate::FieldsMigrated, crate::FieldsMigrated;
            CAD_ATTACHMENTS_INSPECT(crate::CAD_ATTACHMENTS_INSPECT_VERSION): crate::AttachmentsInspect => crate::AttachmentsInspected, crate::AttachmentsInspected;
            CAD_SCHEMA_DESCRIBE(crate::CAD_SCHEMA_DESCRIBE_VERSION): crate::SchemaDescribe => crate::SchemaDescribed, crate::SchemaDescribed;
            CAD_FORMS_EXPORT(crate::CAD_FORMS_EXPORT_VERSION): crate::FormsExport => crate::FormPackage, crate::FormPackage;
            CAD_FORMS_IMPORT(crate::CAD_FORMS_IMPORT_VERSION): crate::FormsImport => crate::FormsImported, crate::FormsImported;
            CAD_FORMS_TRANSITION(crate::CAD_FORMS_TRANSITION_VERSION): crate::FormsTransition => crate::FormsTransitioned, crate::FormsTransitioned;
            CAD_FORMS_COMPARE(crate::CAD_FORMS_COMPARE_VERSION): crate::FormsCompare => crate::FormsCompared, crate::FormsCompared;
            CAD_FORMS_SOURCES(crate::CAD_FORMS_SOURCES_VERSION): crate::FormsSources => crate::FormsSourced, crate::FormsSourced;
            CAD_FORMS_RECOMPUTE(crate::CAD_FORMS_RECOMPUTE_VERSION): crate::FormsRecompute => crate::FormsRecomputed, crate::FormsRecomputed;
            CAD_RECORDS_CREATE(crate::CAD_RECORDS_CREATE_VERSION): crate::RecordsCreate => crate::RecordsCreated, crate::RecordsPlan;
            CAD_RECORDS_DUPLICATE(crate::CAD_RECORDS_DUPLICATE_VERSION): crate::RecordsDuplicate => crate::RecordsDuplicated, crate::RecordsDuplicatePlan;
            CAD_SHEETS_LEVELS(crate::CAD_SHEETS_LEVELS_VERSION): crate::SheetsLevels => crate::SheetsEdited, crate::SheetsEdited;
            CAD_SHEETS_DETAILS(crate::CAD_SHEETS_DETAILS_VERSION): crate::SheetsDetails => crate::SheetsDetailed, crate::SheetsDetailed;
            CAD_PLOTSTYLES_IMPORT(crate::CAD_PLOTSTYLES_IMPORT_VERSION): crate::PlotStylesImport => crate::PlotStylesImported, crate::PlotStylesImported;
            CAD_SHEETS_CREATE(1): crate::SheetsCreate => crate::SheetsEdited, crate::SheetsEdited;
            CAD_SHEETS_FIT(1): crate::SheetsFit => crate::SheetsEdited, crate::SheetsEdited;
            CAD_SHEETS_EDIT(crate::CAD_SHEETS_EDIT_VERSION): crate::SheetsEdit => crate::SheetsEdited, crate::SheetsEdited;
            CAD_UNITS_CHANGE(crate::CAD_UNITS_CHANGE_VERSION): crate::UnitsChange => crate::UnitsChanged, crate::UnitsChanged;
            FILE_IMPORT_DXF(crate::FILE_IMPORT_DXF_VERSION): crate::ImportDxf => crate::DxfImported, crate::DxfImported;
            FILE_IMPORT_DWG(crate::FILE_IMPORT_DWG_VERSION): crate::ImportDxf => crate::DxfImported, crate::DxfImported;
            FILE_IMPORT_PDF(crate::FILE_IMPORT_PDF_VERSION): crate::ImportPdf => crate::PdfImported, crate::PdfImported;
            FILE_IMPORT_GPKG(crate::FILE_IMPORT_GPKG_VERSION): crate::ImportGpkg => crate::GpkgImported, crate::GpkgImported;
            CAD_GIS_DERIVATION(crate::CAD_GIS_DERIVATION_VERSION): crate::GisDerivation => crate::GisDerived, crate::GisDerived;
            CAD_GIS_DETACH(crate::CAD_GIS_DETACH_VERSION): crate::GisDetach => crate::GisDetached, crate::GisDetached;
            CAD_GIS_TAKEBACK(crate::CAD_GIS_TAKEBACK_VERSION): crate::GisTakeback => crate::GisTaken, crate::GisTaken;
            FILE_EXPORT_GIS(crate::FILE_EXPORT_GIS_VERSION): crate::ExportGis => crate::GisExported, crate::GisExported;
            CAD_SOURCES_DESCRIBE(crate::CAD_SOURCES_DESCRIBE_VERSION): crate::SourcesDescribe => crate::SourcesDescribed, crate::SourcesDescribed;
            CAD_SOURCES_EDIT(crate::CAD_SOURCES_EDIT_VERSION): crate::SourcesEdit => crate::SourcesEdited, crate::SourcesEdited;
            CAD_SOURCES_SYNC(crate::CAD_SOURCES_SYNC_VERSION): crate::SourcesSync => crate::SourcesSynced, crate::SourcesSynced;
            CAD_SOURCES_RELATE(crate::CAD_SOURCES_RELATE_VERSION): crate::SourcesRelate => crate::SourcesRelated, crate::SourcesRelated;
            CAD_SOURCES_RECONCILE(crate::CAD_SOURCES_RECONCILE_VERSION): crate::SourcesReconcile => crate::SourcesReconciled, crate::SourcesReconciled;
            CAD_RECORDS_PAGE(crate::CAD_RECORDS_PAGE_VERSION): crate::RecordsPage => crate::RecordsPaged, crate::RecordsPaged;
            CAD_SOURCES_QUERY(crate::CAD_SOURCES_QUERY_VERSION): crate::SourcesQuery => crate::SourcesQueried, crate::SourcesQueried;
            CAD_FIELDS_WRITE(crate::CAD_FIELDS_WRITE_VERSION): crate::FieldsWrite => crate::FieldsWritten, crate::FieldsWritten;
            CAD_PROCESSING_TOOLS(crate::CAD_PROCESSING_TOOLS_VERSION): crate::ProcessingTools => crate::ProcessingToolsListed, crate::ProcessingToolsListed;
            CAD_PROCESSING_RUN(crate::CAD_PROCESSING_RUN_VERSION): crate::ProcessingRun => crate::ProcessingRan, crate::ProcessingRan;
            CAD_PROCESSING_BATCH(crate::CAD_PROCESSING_BATCH_VERSION): crate::ProcessingBatch => crate::ProcessingBatched, crate::ProcessingBatched;
            CAD_CHANGESET_APPLY(crate::CAD_CHANGESET_APPLY_VERSION): crate::ChangesetApply => crate::ChangesetApplied, crate::ChangesetApplied;
            FILE_EXPORT_DXF(crate::FILE_EXPORT_DXF_VERSION): crate::ExportDxf => crate::DxfExported, crate::DxfExported;
            FILE_EXPORT_DWG(crate::FILE_EXPORT_DWG_VERSION): crate::ExportDwg => crate::DwgExported, crate::DwgExported;
            FILE_EXPORT_GPKG(crate::FILE_EXPORT_GPKG_VERSION): crate::ExportGpkg => crate::GpkgExported, crate::GpkgExported;
            FILE_EXPORT_SHP(crate::FILE_EXPORT_SHP_VERSION): crate::ExportShp => crate::ShpExported, crate::ShpExported;
            FILE_EXPORT_CSV(crate::FILE_EXPORT_CSV_VERSION): crate::ExportCsv => crate::CsvExported, crate::CsvExported;
            FILE_EXPORT_ATLAS(crate::FILE_EXPORT_ATLAS_VERSION): crate::ExportAtlas => crate::AtlasExported, crate::AtlasExported;
            FILE_IMPORT_CSV(crate::FILE_IMPORT_CSV_VERSION): crate::ImportCsv => crate::GpkgImported, crate::GpkgImported;
            FILE_EXPORT_FGB(crate::FILE_EXPORT_FGB_VERSION): crate::ExportFgb => crate::FgbExported, crate::FgbExported;
            FILE_IMPORT_FGB(crate::FILE_IMPORT_FGB_VERSION): crate::ImportFgb => crate::GpkgImported, crate::GpkgImported;
            FILE_EXPORT_PARQUET(crate::FILE_EXPORT_PARQUET_VERSION): crate::ExportParquet => crate::ParquetExported, crate::ParquetExported;
            FILE_IMPORT_PARQUET(crate::FILE_IMPORT_PARQUET_VERSION): crate::ImportParquet => crate::GpkgImported, crate::GpkgImported;
            FILE_IMPORT_SHP(crate::FILE_IMPORT_SHP_VERSION): crate::ImportShp => crate::GisImported, crate::GisImported;
            FILE_IMPORT_GEOJSON(crate::FILE_IMPORT_GEOJSON_VERSION): crate::ImportGeojson => crate::GisImported, crate::GisImported;
            FILE_IMPORT_KML(crate::FILE_IMPORT_KML_VERSION): crate::ImportKml => crate::GisImported, crate::GisImported;
            FILE_EXPORT_GML(crate::FILE_EXPORT_GML_VERSION): crate::ExportGml => crate::GmlExported, crate::GmlExported;
            FILE_IMPORT_GML(crate::FILE_IMPORT_GML_VERSION): crate::ImportGml => crate::GpkgImported, crate::GpkgImported;
            FILE_EXPORT_XYZ(crate::FILE_EXPORT_XYZ_VERSION): crate::ExportXyz => crate::XyzExported, crate::XyzExported;
            FILE_EXPORT_TABLE(crate::FILE_EXPORT_TABLE_VERSION): crate::ExportTable => crate::TableExported, crate::TableExported;
            CAD_SCHEDULES_QUERY(crate::CAD_SCHEDULES_QUERY_VERSION): crate::SchedulesQuery => crate::SchedulesQueried, crate::SchedulesQueried;
            FILE_EXPORT_SLD(crate::FILE_EXPORT_SLD_VERSION): crate::ExportSld => crate::SldExported, crate::SldExported;
            FILE_IMPORT_SLD(crate::FILE_IMPORT_SLD_VERSION): crate::ImportSld => crate::SldImported, crate::SldImported;
            FILE_EXPORT_QML(crate::FILE_EXPORT_QML_VERSION): crate::ExportQml => crate::QmlExported, crate::QmlExported;
            FILE_IMPORT_QML(crate::FILE_IMPORT_QML_VERSION): crate::ImportQml => crate::QmlImported, crate::QmlImported;
            FILE_EXPORT_MAPLIBRE(crate::FILE_EXPORT_MAPLIBRE_VERSION): crate::ExportMaplibre => crate::MaplibreExported, crate::MaplibreExported;
            FILE_IMPORT_MAPLIBRE(crate::FILE_IMPORT_MAPLIBRE_VERSION): crate::ImportMaplibre => crate::MaplibreImported, crate::MaplibreImported;
            FILE_PACKAGE(crate::FILE_PACKAGE_VERSION): crate::PackageProject => crate::ProjectPackaged, crate::ProjectPackaged;
            FILE_EXPORT_PDF(crate::FILE_EXPORT_PDF_VERSION): crate::ExportPdf => crate::PdfExported, crate::PdfExported;
            FILE_PREFLIGHT_SHEETS(crate::FILE_PREFLIGHT_SHEETS_VERSION): crate::PreflightSheets => crate::SheetsPreflighted, crate::SheetsPreflighted;
            FILE_PUBLISH_SHEETS(crate::FILE_PUBLISH_SHEETS_VERSION): crate::PublishSheets => crate::SheetsPublished, crate::SheetsPublished;
            FILE_PUBLISH_STATUS(crate::FILE_PUBLISH_STATUS_VERSION): crate::PublishStatus => crate::PublishStatusReport, crate::PublishStatusReport;
            FILE_REVIEW_PACKAGE(crate::FILE_REVIEW_PACKAGE_VERSION): crate::ReviewPackage => crate::PackageReviewed, crate::PackageReviewed;
            CAD_SNAP_FIND(crate::CAD_SNAP_FIND_VERSION): crate::SnapFind => crate::SnapFound, crate::SnapFound;
            CAD_DONUT_CREATE(crate::CAD_DONUT_CREATE_VERSION): crate::DonutCreate => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_RECTANGLE_CREATE(crate::CAD_RECTANGLE_CREATE_VERSION): crate::RectangleCreate => crate::PolygonCreated, crate::PolygonPlan;
            CAD_POLYGON_REGULAR(crate::CAD_POLYGON_REGULAR_VERSION): crate::RegularPolygonCreate => crate::PolygonCreated, crate::PolygonPlan;
            CAD_SECTOR_CREATE(crate::CAD_SECTOR_CREATE_VERSION): crate::SectorCreate => crate::PolygonCreated, crate::PolygonPlan;
            CAD_SHAPES_EDIT(crate::CAD_SHAPES_EDIT_VERSION): crate::ShapesEdit => crate::ShapesEdited, crate::EntitiesEditPlan;
            CAD_OBJECTS_DERIVE(crate::CAD_OBJECTS_DERIVE_VERSION): crate::ObjectsDerive => crate::ObjectsDerived, crate::EntitiesCreatePlan;
            CAD_ROADS_EDIT(crate::CAD_ROADS_EDIT_VERSION): crate::RoadsEdit => crate::RoadsEdited, crate::EntitiesEditPlan;
            CAD_IMAGES_CLIP(crate::CAD_IMAGES_CLIP_VERSION): crate::ImagesClip => crate::ImagesClipped, crate::EntitiesEditPlan;
            CAD_TIME_VERSION(crate::CAD_TIME_VERSION_VERSION): crate::TimeVersion => crate::TimeVersioned, crate::EntitiesEditPlan;
            CAD_SURVEY_POINTS(crate::CAD_SURVEY_POINTS_VERSION): crate::SurveyPoints => crate::SurveyPointsWritten, crate::EntitiesCreatePlan;
            CAD_SURVEY_ADJUST(crate::CAD_SURVEY_ADJUST_VERSION): crate::SurveyAdjust => crate::SurveyAdjusted, crate::EntitiesEditPlan;
            CAD_ANNOTATIONS_WRITE(crate::CAD_ANNOTATIONS_WRITE_VERSION): crate::AnnotationsWrite => crate::AnnotationsWritten, crate::EntitiesCreatePlan;
            CAD_AREAS_EDIT(crate::CAD_AREAS_EDIT_VERSION): crate::AreasEdit => crate::AreasEdited, crate::EntitiesEditPlan;
            CAD_CONSTRUCTIONS_CREATE(crate::CAD_CONSTRUCTIONS_CREATE_VERSION): crate::ConstructionsCreate => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_PARCELS_CREATE(crate::CAD_PARCELS_CREATE_VERSION): crate::ParcelsCreate => crate::ParcelCreated, crate::ParcelPlan;
            CAD_ENTITIES_ADJOIN(crate::CAD_ENTITIES_ADJOIN_VERSION): crate::EntitiesAdjoin => crate::PolygonCreated, crate::PolygonPlan;
            CAD_REVCLOUD_CREATE(crate::CAD_REVCLOUD_CREATE_VERSION): crate::RevcloudCreate => crate::PolygonCreated, crate::PolygonPlan;
            CAD_ENTITIES_VERTEX(crate::CAD_ENTITIES_VERTEX_VERSION): crate::EntitiesVertex => crate::EntitiesVertexed, crate::EntitiesVertexPlan;
            CAD_ENTITIES_PICK(crate::CAD_ENTITIES_PICK_VERSION): crate::EntitiesPick => crate::EntitiesPicked, crate::EntitiesPicked;
            CAD_CRS_TRANSFORM(crate::CAD_CRS_TRANSFORM_VERSION): crate::CrsTransform => crate::CrsTransformed, crate::CrsTransformed;
            CAD_ENTITIES_RELATE(crate::CAD_ENTITIES_RELATE_VERSION): crate::EntitiesRelate => crate::EntitiesRelated, crate::EntitiesRelated;
            CAD_ENTITIES_SELECT(crate::CAD_ENTITIES_SELECT_VERSION): crate::EntitiesSelect => crate::EntitiesSelected, crate::EntitiesSelected;
            CAD_ENTITIES_ISOLATE(crate::CAD_ENTITIES_ISOLATE_VERSION): crate::EntitiesIsolate => crate::EntitiesIsolated, crate::EntitiesIsolated;
            CAD_POINTS_CONSTRUCT(crate::CAD_POINTS_CONSTRUCT_VERSION): crate::PointsConstruct => crate::PointsConstructed, crate::PointsConstructed;
            CAD_CURVES_CONSTRUCT(crate::CAD_CURVES_CONSTRUCT_VERSION): crate::CurvesConstruct => crate::CurvesConstructed, crate::CurvesConstructed;
            CAD_WALLS_PARTITION(crate::CAD_WALLS_PARTITION_VERSION): crate::WallsPartition => crate::WallsCreated, crate::WallPartitionPlan;
        }
    };
}

/// A command's descriptor with what its row says: its id, its version and the schemas of its types. The rest
/// (title, summary, effect, hosts, examples…) is the descriptor's own to say.
macro_rules! descriptors {
    ($($id:ident($version:expr): $input:ty => $output:ty $(, $plan:ty)?;)*) => {
        pub(super) fn of(id: &str) -> CommandDescriptor {
            let (version, input, output, plan) = match id {
                $(crate::$id => (
                    $version,
                    schema::<$input>(),
                    schema::<$output>(),
                    descriptors!(@plan $($plan)?),
                ),)*
                other => panic!("{other}: add its row to catalog/types.rs"),
            };
            CommandDescriptor {
                id: id.into(),
                version,
                title: String::new(),
                summary: String::new(),
                aliases: Vec::new(),
                effect: super::CommandEffect::Query,
                hosts: Vec::new(),
                headless: false,
                requires: Vec::new(),
                permissions: Vec::new(),
                undo: super::CommandUndo::None,
                cost: super::CommandCost::Instant,
                input,
                output,
                plan,
                capabilities: None,
                examples: Vec::new(),
            }
        }
    };
    (@plan $plan:ty) => { Some(schema::<$plan>()) };
    (@plan) => { None };
}

command_types!(descriptors);

/// The two readers the rows make for the tests.
#[cfg(test)]
macro_rules! readers {
    ($($id:ident($version:expr): $input:ty => $output:ty $(, $plan:ty)?;)*) => {
        /// Whether the example `input` of the command `id` parses as the command's input type; none for a command
        /// without a row.
        pub(super) fn input_parses(id: &str, input: &serde_json::Value) -> Option<serde_json::Result<()>> {
            match id {
                $(crate::$id => Some(serde_json::from_value::<$input>(input.clone()).map(|_| ())),)*
                _ => None,
            }
        }

        /// Whether the example `output` of the command `id` parses as the command's output type.
        pub(super) fn output_parses(id: &str, output: &serde_json::Value) -> Option<serde_json::Result<()>> {
            match id {
                $(crate::$id => Some(serde_json::from_value::<$output>(output.clone()).map(|_| ())),)*
                _ => None,
            }
        }
    };
}

#[cfg(test)]
command_types!(readers);
