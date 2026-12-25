//! Every product command, written once: its id, its version, who runs it, its input and
//! output types and, when an app runs it, its plan's type. A new command adds its row here.
//!
//! What was a list of its own is made from the rows: the catalog's descriptors take their id, version, hosts and
//! schemas from them (`catalog::types`), the catalog's tests read every example with the rows' types, and the
//! commands the application layer runs on an open drawing are the rows marked `desktop` ([`DESKTOP_COMMANDS`]).
//!
//! Who runs a command: `desktop`, the application layer's registry, on the open drawing (the desktop program, the
//! headless host, Python and MCP through it); `file`, the headless host's commands that write files.

/// The rows, handed to `$with` as `ID(version) runner: Input => Output [, Plan];` each. Their order is the order of
/// the lists made from them.
macro_rules! command_table {
    ($with:ident) => {
        $with! {
            CAD_DIMENSION_SETS_CREATE(crate::CAD_DIMENSION_SETS_VERSION) desktop: crate::DimensionSetsCreateInput => crate::DimensionSetsChanged, crate::DimensionSetsPlan;
            CAD_DIMENSION_SETS_EDIT(crate::CAD_DIMENSION_SETS_VERSION) desktop: crate::DimensionSetsEditInput => crate::DimensionSetsChanged, crate::DimensionSetsPlan;
            CAD_DIMENSION_SETS_QUERY(crate::CAD_DIMENSION_SETS_VERSION) desktop: crate::DimensionSetsQueryInput => crate::DimensionSetsQueried, crate::DimensionSetsQueried;
            CAD_POLYGON_CREATE(crate::CAD_POLYGON_CREATE_VERSION) desktop: crate::PolygonCreate => crate::PolygonCreated, crate::PolygonPlan;
            CAD_LINE_CREATE(crate::CAD_LINE_CREATE_VERSION) desktop: crate::LineCreate => crate::LineCreated, crate::LinePlan;
            CAD_POLYLINE_CREATE(crate::CAD_POLYLINE_CREATE_VERSION) desktop: crate::PolylineCreate => crate::PolylineCreated, crate::PolylinePlan;
            CAD_ENTITIES_DELETE(crate::CAD_ENTITIES_DELETE_VERSION) desktop: crate::EntitiesDelete => crate::EntitiesDeleted, crate::EntitiesDeletePlan;
            CAD_POINT_CREATE(crate::CAD_POINT_CREATE_VERSION) desktop: crate::PointCreate => crate::PointCreated, crate::PointPlan;
            CAD_CIRCLE_CREATE(crate::CAD_CIRCLE_CREATE_VERSION) desktop: crate::CircleCreate => crate::CircleCreated, crate::CirclePlan;
            CAD_ARC_CREATE(crate::CAD_ARC_CREATE_VERSION) desktop: crate::ArcCreate => crate::ArcCreated, crate::ArcPlan;
            CAD_ENTITIES_TRANSFORM(crate::CAD_ENTITIES_TRANSFORM_VERSION) desktop: crate::EntitiesTransform => crate::EntitiesTransformed, crate::EntitiesTransformPlan;
            CAD_ENTITIES_EDIT(crate::CAD_ENTITIES_EDIT_VERSION) desktop: crate::EntitiesEdit => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_ARRAY(crate::CAD_ENTITIES_ARRAY_VERSION) desktop: crate::EntitiesArray => crate::EntitiesArrayed, crate::EntitiesArrayPlan;
            CAD_UCS_SET(crate::CAD_UCS_SET_VERSION) desktop: crate::UcsSet => crate::UcsChanged, crate::UcsChanged;
            CAD_VIEWS_EDIT(crate::CAD_VIEWS_EDIT_VERSION) desktop: crate::ViewsEdit => crate::ViewsEdited, crate::ViewsEdited;
            CAD_ATTACHMENTS_INSPECT(crate::CAD_ATTACHMENTS_INSPECT_VERSION) desktop: crate::AttachmentsInspect => crate::AttachmentsInspected, crate::AttachmentsInspected;
            CAD_PHOTOS_EDIT(crate::CAD_PHOTOS_EDIT_VERSION) desktop: crate::PhotosEdit => crate::PhotoEdited, crate::PhotoEdited;
            CAD_HATCHES_EDIT(crate::CAD_HATCHES_EDIT_VERSION) desktop: crate::HatchesEdit => crate::HatchesEdited, crate::HatchesPlan;
            CAD_LEADERS_EDIT(crate::CAD_LEADERS_EDIT_VERSION) desktop: crate::LeadersEdit => crate::LeadersEdited, crate::LeadersPlan;
            CAD_TABLES_EDIT(crate::CAD_TABLES_EDIT_VERSION) desktop: crate::TablesEdit => crate::TablesEdited, crate::TablesPlan;
            CAD_FIELDS_EDIT(crate::CAD_FIELDS_EDIT_VERSION) desktop: crate::FieldsEdit => crate::FieldsEdited, crate::TextsPlan;
            CAD_TEXTS_EDIT(crate::CAD_TEXTS_EDIT_VERSION) desktop: crate::TextsEdit => crate::TextsEdited, crate::TextsPlan;
            CAD_TEXTS_CHECK(crate::CAD_TEXTS_CHECK_VERSION) desktop: crate::TextsCheck => crate::TextsChecked, crate::TextsChecked;
            CAD_FONTS_REPORT(crate::CAD_FONTS_REPORT_VERSION) desktop: crate::FontsReport => crate::FontsReported, crate::FontsReported;
            CAD_ANNOTATIONS_SCALES(crate::CAD_ANNOTATIONS_SCALES_VERSION) desktop: crate::AnnotationsScales => crate::AnnotationsScaled, crate::AnnotationsScalesPlan;
            CAD_ENTITIES_FLATTEN(crate::CAD_ENTITIES_FLATTEN_VERSION) desktop: crate::EntitiesFlatten => crate::EntitiesFlattened, crate::EntitiesFlattened;
            CAD_ENTITIES_ORDER(crate::CAD_ENTITIES_ORDER_VERSION) desktop: crate::EntitiesOrder => crate::EntitiesOrdered, crate::EntitiesOrderPlan;
            CAD_NURBS_CREATE(crate::CAD_NURBS_CREATE_VERSION) desktop: crate::NurbsCreate => crate::NurbsCreated, crate::NurbsPlan;
            CAD_GRIDS_CREATE(crate::CAD_GRIDS_CREATE_VERSION) desktop: crate::GridsCreate => crate::GridsCreated, crate::GridsPlan;
            CAD_COLUMNS_CREATE(crate::CAD_COLUMNS_CREATE_VERSION) desktop: crate::ColumnsCreate => crate::ColumnsCreated, crate::ColumnsPlan;
            CAD_STAIRS_CREATE(crate::CAD_STAIRS_CREATE_VERSION) desktop: crate::StairsCreate => crate::StairsCreated, crate::StairsPlan;
            CAD_RAMPS_CREATE(crate::CAD_RAMPS_CREATE_VERSION) desktop: crate::RampsCreate => crate::RampsCreated, crate::RampsPlan;
            CAD_BEAMS_CREATE(crate::CAD_BEAMS_CREATE_VERSION) desktop: crate::BeamsCreate => crate::BeamsCreated, crate::BeamsPlan;
            CAD_ROOFS_CREATE(crate::CAD_ROOFS_CREATE_VERSION) desktop: crate::RoofsCreate => crate::RoofsCreated, crate::RoofsPlan;
            CAD_RAILINGS_CREATE(crate::CAD_RAILINGS_CREATE_VERSION) desktop: crate::RailingsCreate => crate::RailingsCreated, crate::RailingsPlan;
            CAD_MASSES_CREATE(crate::CAD_MASSES_CREATE_VERSION) desktop: crate::MassesCreate => crate::MassesCreated, crate::MassesPlan;
            CAD_ARCH_EDIT(crate::CAD_ARCH_EDIT_VERSION) desktop: crate::ArchEdit => crate::ArchEdited, crate::ArchEdited;
            CAD_TAGS_CREATE(crate::CAD_TAGS_CREATE_VERSION) desktop: crate::TagsCreate => crate::TagsCreated, crate::TagsPlan;
            CAD_TAGS_CHECK(crate::CAD_TAGS_CHECK_VERSION) desktop: crate::TagsCheck => crate::TagsChecked, crate::TagsChecked;
            CAD_TAGS_EDIT(crate::CAD_TAGS_EDIT_VERSION) desktop: crate::TagsEdit => crate::TagsEdited, crate::TagsEdited;
            CAD_SCHEDULES_CREATE(crate::CAD_SCHEDULES_CREATE_VERSION) desktop: crate::SchedulesCreate => crate::SchedulesCreated, crate::SchedulesPlan;
            CAD_EXTRACT_RUN(crate::CAD_EXTRACT_RUN_VERSION) desktop: crate::ExtractRun => crate::ExtractRan, crate::ExtractRan;
            CAD_EXTRACT_TABLE(crate::CAD_EXTRACT_TABLE_VERSION) desktop: crate::ExtractTable => crate::ExtractTabled, crate::ExtractTablePlan;
            CAD_SCHEDULES_EDIT(crate::CAD_SCHEDULES_EDIT_VERSION) desktop: crate::SchedulesEdit => crate::SchedulesEdited, crate::SchedulesEdited;
            CAD_SCHEDULES_QUERY(crate::CAD_SCHEDULES_QUERY_VERSION) desktop: crate::SchedulesQuery => crate::SchedulesQueried, crate::SchedulesQueried;
            CAD_VIEWMARKS_CREATE(crate::CAD_VIEWMARKS_CREATE_VERSION) desktop: crate::ViewMarksCreate => crate::ViewMarksCreated, crate::ViewMarksPlan;
            CAD_VIEWMARKS_EDIT(crate::CAD_VIEWMARKS_EDIT_VERSION) desktop: crate::ViewMarksEdit => crate::ViewMarksEdited, crate::ViewMarksEdited;
            CAD_VIEWMARKS_REFERENCES(crate::CAD_VIEWMARKS_REFERENCES_VERSION) desktop: crate::ViewMarksReferences => crate::ViewMarksReferenced, crate::ViewMarksReferenced;
            CAD_SPACES_FINISH(crate::CAD_SPACES_FINISH_VERSION) desktop: crate::SpacesFinish => crate::SpacesFinished, crate::SpacesFinished;
            CAD_TEMPLATES_APPLY(crate::CAD_TEMPLATES_APPLY_VERSION) desktop: crate::TemplatesApply => crate::TemplatesApplied, crate::TemplatesApplied;
            CAD_SHEETS_SET(crate::CAD_SHEETS_SET_VERSION) desktop: crate::SheetsSet => crate::SheetsSetResult, crate::SheetsSetResult;
            CAD_NAVIGATOR_READ(crate::CAD_NAVIGATOR_READ_VERSION) desktop: crate::NavigatorRead => crate::NavigatorReadResult, crate::NavigatorReadResult;
            CAD_XREFS_EDIT(crate::CAD_XREFS_EDIT_VERSION) desktop: crate::XrefsEdit => crate::XrefsEdited, crate::XrefsEdited;
            CAD_XREFS_LIST(crate::CAD_XREFS_LIST_VERSION) desktop: crate::XrefsList => crate::XrefsListed, crate::XrefsListed;
            CAD_INSERTS_CLIP(crate::CAD_INSERTS_CLIP_VERSION) desktop: crate::InsertsClip => crate::InsertsClipped, crate::InsertsClipped;
            CAD_ASSETS_CHECK(crate::CAD_ASSETS_CHECK_VERSION) desktop: crate::AssetsCheck => crate::AssetsChecked, crate::AssetsChecked;
            CAD_IMAGES_CLIP(crate::CAD_IMAGES_CLIP_VERSION) desktop: crate::ImagesClip => crate::ImagesClipped, crate::EntitiesEditPlan;
            CAD_IMAGES_EDIT(crate::CAD_IMAGES_EDIT_VERSION) desktop: crate::ImagesEdit => crate::ImagesEdited, crate::ImagesEdited;
            CAD_SPACES_DISCOVER(crate::CAD_SPACES_DISCOVER_VERSION) desktop: crate::SpacesDiscover => crate::SpacesCreated, crate::SpacesDiscovered;
            CAD_SPACES_NUMBER(crate::CAD_SPACES_NUMBER_VERSION) desktop: crate::SpacesNumber => crate::SpacesEdited, crate::SpacesEdited;
            CAD_SPACES_SEPARATORS(crate::CAD_SPACES_SEPARATORS_VERSION) desktop: crate::SpacesSeparators => crate::SpaceSeparatorsChanged, crate::SpaceSeparatorsPlan;
            CAD_SPACES_CREATE(crate::CAD_SPACES_CREATE_VERSION) desktop: crate::SpacesCreate => crate::SpacesCreated, crate::SpacesPlan;
            CAD_SPACES_EDIT(crate::CAD_SPACES_EDIT_VERSION) desktop: crate::SpacesEdit => crate::SpacesEdited, crate::SpacesEdited;
            CAD_PROGRAM_EDIT(crate::CAD_PROGRAM_EDIT_VERSION) desktop: crate::ProgramEdit => crate::ProgramEdited, crate::ProgramEdited;
            CAD_PROGRAM_CHECK(crate::CAD_PROGRAM_CHECK_VERSION) desktop: crate::ProgramCheck => crate::ProgramChecked, crate::ProgramChecked;
            CAD_SPACES_QUANTITIES(crate::CAD_SPACES_QUANTITIES_VERSION) desktop: crate::SpacesQuantities => crate::SpacesQuantified, crate::SpacesQuantified;
            CAD_SLABS_CREATE(crate::CAD_SLABS_CREATE_VERSION) desktop: crate::SlabsCreate => crate::SlabsCreated, crate::SlabsPlan;
            CAD_SLABS_EDIT(crate::CAD_SLABS_EDIT_VERSION) desktop: crate::SlabsEdit => crate::SlabsEdited, crate::SlabsEdited;
            CAD_OPENINGS_CREATE(crate::CAD_OPENINGS_CREATE_VERSION) desktop: crate::OpeningsCreate => crate::OpeningsCreated, crate::OpeningsPlan;
            CAD_OPENINGS_EDIT(crate::CAD_OPENINGS_EDIT_VERSION) desktop: crate::OpeningsEdit => crate::OpeningsEdited, crate::OpeningsEdited;
            CAD_OPENING_TYPES_EDIT(crate::CAD_OPENING_TYPES_EDIT_VERSION) desktop: crate::OpeningTypesEdit => crate::OpeningTypesEdited, crate::OpeningTypesEdited;
            CAD_ELEMENT_TYPES_EDIT(crate::CAD_ELEMENT_TYPES_EDIT_VERSION) desktop: crate::ElementTypesEdit => crate::ElementTypesEdited, crate::ElementTypesEdited;
            CAD_OPENINGS_QUERY(crate::CAD_OPENINGS_QUERY_VERSION) desktop: crate::OpeningsQuery => crate::OpeningsQueried, crate::OpeningsQueried;
            CAD_MATERIALS_EDIT(crate::CAD_MATERIALS_EDIT_VERSION) desktop: crate::MaterialsEdit => crate::MaterialsEdited, crate::MaterialsEdited;
            CAD_MODULES_EDIT(crate::CAD_MODULES_EDIT_VERSION) desktop: crate::ModulesEdit => crate::ModulesEdited, crate::ModulesEdited;
            CAD_MODULES_QUERY(crate::CAD_MODULES_QUERY_VERSION) desktop: crate::ModulesQuery => crate::ModulesQueried, crate::ModulesQueried;
            CAD_OPTIONS_EDIT(crate::CAD_OPTIONS_EDIT_VERSION) desktop: crate::OptionsEdit => crate::OptionsEdited, crate::OptionsEdited;
            CAD_OPTIONS_QUERY(crate::CAD_OPTIONS_QUERY_VERSION) desktop: crate::OptionsQuery => crate::OptionsQueried, crate::OptionsQueried;
            CAD_ELEVATIONS_EDIT(crate::CAD_ELEVATIONS_EDIT_VERSION) desktop: crate::ElevationsEdit => crate::ElevationsEdited, crate::ElevationsEdited;
            CAD_ELEVATIONS_QUERY(crate::CAD_ELEVATIONS_QUERY_VERSION) desktop: crate::ElevationsQuery => crate::ElevationsQueried, crate::ElevationsQueried;
            CAD_SECTIONS_EDIT(crate::CAD_SECTIONS_EDIT_VERSION) desktop: crate::BuildingSectionsEdit => crate::BuildingSectionsEdited, crate::BuildingSectionsEdited;
            CAD_SECTIONS_QUERY(crate::CAD_SECTIONS_QUERY_VERSION) desktop: crate::BuildingSectionsQuery => crate::BuildingSectionsQueried, crate::BuildingSectionsQueried;
            CAD_OPENINGS_DISTANCES(crate::CAD_OPENINGS_DISTANCES_VERSION) desktop: crate::OpeningsDistancesInput => crate::OpeningsDistances, crate::OpeningsDistances;
            CAD_WALLS_DISTANCES(crate::CAD_WALLS_DISTANCES_VERSION) desktop: crate::WallsDistancesInput => crate::WallsDistances, crate::WallsDistances;
            CAD_COLUMNS_DISTANCES(crate::CAD_COLUMNS_DISTANCES_VERSION) desktop: crate::ColumnsDistancesInput => crate::ColumnsDistances, crate::ColumnsDistances;
            CAD_ARCH_AUDIT(crate::CAD_ARCH_AUDIT_VERSION) desktop: crate::ArchAudit => crate::ArchAudited, crate::ArchAudited;
            CAD_ARCH_WALK(crate::CAD_ARCH_WALK_VERSION) desktop: crate::ArchWalk => crate::ArchWalked, crate::ArchWalked;
            CAD_ARCH_EXCEPTIONS(crate::CAD_ARCH_EXCEPTIONS_VERSION) desktop: crate::ArchExceptions => crate::ArchExceptionsEdited, crate::ArchExceptionsEdited;
            CAD_CASEWORK_RUN(crate::CAD_CASEWORK_RUN_VERSION) desktop: crate::CaseworkRun => crate::CaseworkBuilt, crate::CaseworkPlan;
            CAD_CASEWORK_EDIT(crate::CAD_CASEWORK_EDIT_VERSION) desktop: crate::CaseworkEdit => crate::CaseworkBuilt, crate::CaseworkPlan;
            CAD_CASEWORK_QUERY(crate::CAD_CASEWORK_QUERY_VERSION) desktop: crate::CaseworkQuery => crate::CaseworkRuns, crate::CaseworkRuns;
            CAD_LEVELS_ASSIGN(crate::CAD_LEVELS_ASSIGN_VERSION) desktop: crate::LevelsAssign => crate::LevelsAssigned, crate::LevelsAssigned;
            CAD_ARCH_PERFORMANCE(crate::CAD_ARCH_PERFORMANCE_VERSION) desktop: crate::ArchPerformance => crate::ArchPerformanceDone, crate::ArchPerformanceDone;
            CAD_FORM_ANSWER(crate::CAD_FORM_ANSWER_VERSION) desktop: crate::ArchFormAnswers => crate::ArchFormAnswersDone, crate::ArchFormAnswersDone;
            CAD_DELIVERY_EDIT(crate::CAD_DELIVERY_EDIT_VERSION) desktop: crate::DeliveryEdit => crate::DeliveryEdited, crate::DeliveryEdited;
            CAD_UNDERLAY_EDIT(crate::CAD_UNDERLAY_EDIT_VERSION) desktop: crate::UnderlayEdit => crate::UnderlayEdited, crate::UnderlayEdited;
            CAD_UNDERLAY_CHECK(crate::CAD_UNDERLAY_CHECK_VERSION) desktop: crate::UnderlayCheck => crate::UnderlayChecked, crate::UnderlayChecked;
            CAD_SYMBOLS_PLACE(crate::CAD_SYMBOLS_PLACE_VERSION) desktop: crate::SymbolsPlace => crate::SymbolsPlaced, crate::SymbolsPlacePlan;
            CAD_NORTH_CREATE(crate::CAD_NORTH_CREATE_VERSION) desktop: crate::NorthCreate => crate::NorthCreated, crate::NorthPlan;
            CAD_REVISIONS_MARK(crate::CAD_REVISIONS_MARK_VERSION) desktop: crate::RevisionsMark => crate::RevisionMarked, crate::RevisionPlan;
            CAD_LEGENDS_MATERIALS(crate::CAD_LEGENDS_MATERIALS_VERSION) desktop: crate::LegendsMaterials => crate::LegendMade, crate::LegendPlan;
            CAD_LEGENDS_COLORS(crate::CAD_LEGENDS_COLORS_VERSION) desktop: crate::LegendsColors => crate::ColorLegendMade, crate::ColorLegendPlan;
            CAD_ARCH_ESCAPES(crate::CAD_ARCH_ESCAPES_VERSION) desktop: crate::ArchEscapes => crate::EscapesDrawn, crate::EscapesPlan;
            CAD_ARCH_SHADOWS(crate::CAD_ARCH_SHADOWS_VERSION) desktop: crate::ArchShadows => crate::ShadowsDrawn, crate::ShadowsPlan;
            CAD_SITE_SET(crate::CAD_SITE_SET_VERSION) desktop: crate::SiteSet => crate::SiteSetDone, crate::SiteSetPlan;
            CAD_SHEETS_PERMIT(crate::CAD_SHEETS_PERMIT_VERSION) desktop: crate::SheetsPermit => crate::SheetsPermitDone, crate::SheetsPermitPlan;
            CAD_WALLS_CREATE(crate::CAD_WALLS_CREATE_VERSION) desktop: crate::WallsCreate => crate::WallsCreated, crate::WallsPlan;
            CAD_WALLS_RECTANGLE(crate::CAD_WALLS_RECTANGLE_VERSION) desktop: crate::WallsRectangle => crate::WallsCreated, crate::WallsPlan;
            CAD_WALLS_PARTITION(crate::CAD_WALLS_PARTITION_VERSION) desktop: crate::WallsPartition => crate::WallsCreated, crate::WallPartitionPlan;
            CAD_WALLS_FROM_LINES(crate::CAD_WALLS_FROM_LINES_VERSION) desktop: crate::WallsFromLines => crate::WallsFromLinesDone, crate::WallsFromLinesPlan;
            CAD_ARCH_RECOGNIZE(crate::CAD_ARCH_RECOGNIZE_VERSION) desktop: crate::ArchRecognize => crate::ArchRecognized, crate::ArchRecognizePlan;
            CAD_WALLS_EDIT(crate::CAD_WALLS_EDIT_VERSION) desktop: crate::WallsEdit => crate::WallsEdited, crate::WallsEdited;
            CAD_WALLS_JOINS(crate::CAD_WALLS_JOINS_VERSION) desktop: crate::WallsJoins => crate::WallsJoined, crate::WallsJoined;
            CAD_DONUT_CREATE(crate::CAD_DONUT_CREATE_VERSION) desktop: crate::DonutCreate => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_RECTANGLE_CREATE(crate::CAD_RECTANGLE_CREATE_VERSION) desktop: crate::RectangleCreate => crate::PolygonCreated, crate::PolygonPlan;
            CAD_POLYGON_REGULAR(crate::CAD_POLYGON_REGULAR_VERSION) desktop: crate::RegularPolygonCreate => crate::PolygonCreated, crate::PolygonPlan;
            CAD_SECTOR_CREATE(crate::CAD_SECTOR_CREATE_VERSION) desktop: crate::SectorCreate => crate::PolygonCreated, crate::PolygonPlan;
            CAD_REVCLOUD_CREATE(crate::CAD_REVCLOUD_CREATE_VERSION) desktop: crate::RevcloudCreate => crate::PolygonCreated, crate::PolygonPlan;
            CAD_CONSTRUCTIONS_CREATE(crate::CAD_CONSTRUCTIONS_CREATE_VERSION) desktop: crate::ConstructionsCreate => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_AREAS_EDIT(crate::CAD_AREAS_EDIT_VERSION) desktop: crate::AreasEdit => crate::AreasEdited, crate::EntitiesEditPlan;
            CAD_ANNOTATIONS_WRITE(crate::CAD_ANNOTATIONS_WRITE_VERSION) desktop: crate::AnnotationsWrite => crate::AnnotationsWritten, crate::EntitiesCreatePlan;
            CAD_SHAPES_EDIT(crate::CAD_SHAPES_EDIT_VERSION) desktop: crate::ShapesEdit => crate::ShapesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_VERTEX(crate::CAD_ENTITIES_VERTEX_VERSION) desktop: crate::EntitiesVertex => crate::EntitiesVertexed, crate::EntitiesVertexPlan;
            CAD_ENTITIES_PICK(crate::CAD_ENTITIES_PICK_VERSION) desktop: crate::EntitiesPick => crate::EntitiesPicked, crate::EntitiesPicked;
            CAD_CRS_TRANSFORM(crate::CAD_CRS_TRANSFORM_VERSION) desktop: crate::CrsTransform => crate::CrsTransformed, crate::CrsTransformed;
            CAD_ENTITIES_ISOLATE(crate::CAD_ENTITIES_ISOLATE_VERSION) desktop: crate::EntitiesIsolate => crate::EntitiesIsolated, crate::EntitiesIsolated;
            CAD_ENTITIES_SELECT(crate::CAD_ENTITIES_SELECT_VERSION) desktop: crate::EntitiesSelect => crate::EntitiesSelected, crate::EntitiesSelected;
            CAD_SNAP_FIND(crate::CAD_SNAP_FIND_VERSION) desktop: crate::SnapFind => crate::SnapFound, crate::SnapFound;
            CAD_POINTS_CONSTRUCT(crate::CAD_POINTS_CONSTRUCT_VERSION) desktop: crate::PointsConstruct => crate::PointsConstructed, crate::PointsConstructed;
            CAD_CURVES_CONSTRUCT(crate::CAD_CURVES_CONSTRUCT_VERSION) desktop: crate::CurvesConstruct => crate::CurvesConstructed, crate::CurvesConstructed;
            CAD_ENTITIES_OFFSET(crate::CAD_ENTITIES_OFFSET_VERSION) desktop: crate::EntitiesOffset => crate::EntitiesOffsetMade, crate::EntitiesOffsetPlan;
            CAD_ENTITIES_CREATE(crate::CAD_ENTITIES_CREATE_VERSION) desktop: crate::EntitiesCreate => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_ENTITIES_SET(crate::CAD_ENTITIES_SET_VERSION) desktop: crate::EntitiesSetProperties => crate::EntitiesPropertiesSet, crate::EntitiesSetPropertiesPlan;
            CAD_BLOCKS_DEFINE(crate::CAD_BLOCKS_DEFINE_VERSION) desktop: crate::BlocksDefine => crate::BlockDefined, crate::BlocksDefinePlan;
            CAD_BLOCKS_EDIT(crate::CAD_BLOCKS_EDIT_VERSION) desktop: crate::BlocksEdit => crate::BlocksEdited, crate::BlocksEditPlan;
            CAD_ENTITIES_GRADE(crate::CAD_ENTITIES_GRADE_VERSION) desktop: crate::EntitiesGrade => crate::EntitiesGraded, crate::EntitiesGraded;
            CAD_ENTITIES_RAISE(crate::CAD_ENTITIES_RAISE_VERSION) desktop: crate::EntitiesRaise => crate::EntitiesRaised, crate::EntitiesRaised;
            CAD_ARCH_IFC(crate::CAD_ARCH_IFC_VERSION) desktop: crate::ExportIfcBuilding => crate::IfcBuildingExported, crate::IfcBuildingExported;
            CAD_IFC_INSPECT(crate::CAD_IFC_INSPECT_VERSION) desktop: crate::IfcInspect => crate::IfcInspected, crate::IfcInspected;
            CAD_IFC_COMPARE(crate::CAD_IFC_COMPARE_VERSION) desktop: crate::IfcCompare => crate::IfcCompared, crate::IfcCompared;
            CAD_BCF_WRITE(crate::CAD_BCF_WRITE_VERSION) desktop: crate::BcfWrite => crate::BcfWritten, crate::BcfWritten;
            CAD_BCF_READ(crate::CAD_BCF_READ_VERSION) desktop: crate::BcfRead => crate::BcfReadOutput, crate::BcfReadOutput;
            CAD_DIMENSIONS_REASSOCIATE(crate::CAD_DIMENSIONS_REASSOCIATE_VERSION) desktop: crate::DimensionsReassociate => crate::DimensionsReassociated, crate::DimensionsReassociatePlan;
            CAD_DIMENSIONS_CREATE(crate::CAD_DIMENSIONS_CREATE_VERSION) desktop: crate::DimensionsCreate => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_DIMENSIONS_INTERIOR(crate::CAD_DIMENSIONS_INTERIOR_VERSION) desktop: crate::DimensionsInterior => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_DIMENSIONS_EDIT(crate::CAD_DIMENSIONS_EDIT_VERSION) desktop: crate::DimensionsEdit => crate::DimensionsEdited, crate::DimensionsEditPlan;
            CAD_DIMENSIONS_QUERY(crate::CAD_DIMENSIONS_QUERY_VERSION) desktop: crate::DimensionsQuery => crate::DimensionsRead, crate::DimensionsRead;
            CAD_ENTITIES_TRIM(crate::CAD_ENTITIES_TRIM_VERSION) desktop: crate::EntitiesTrim => crate::EntitiesTrimmed, crate::EntitiesTrimPlan;
            CAD_ENTITIES_EXTEND(crate::CAD_ENTITIES_EXTEND_VERSION) desktop: crate::EntitiesTrim => crate::EntitiesTrimmed, crate::EntitiesTrimPlan;
            CAD_ENTITIES_FILLET(crate::CAD_ENTITIES_FILLET_VERSION) desktop: crate::EntitiesFillet => crate::EntitiesCornered, crate::EntitiesCornerPlan;
            CAD_ENTITIES_CHAMFER(crate::CAD_ENTITIES_CHAMFER_VERSION) desktop: crate::EntitiesChamfer => crate::EntitiesCornered, crate::EntitiesCornerPlan;
            CAD_ENTITIES_STRETCH(crate::CAD_ENTITIES_STRETCH_VERSION) desktop: crate::EntitiesStretch => crate::EntitiesStretched, crate::EntitiesStretchPlan;
            CAD_ENTITIES_BREAK(crate::CAD_ENTITIES_BREAK_VERSION) desktop: crate::EntitiesBreak => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_JOIN(crate::CAD_ENTITIES_JOIN_VERSION) desktop: crate::EntitiesJoin => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_REVERSE(crate::CAD_ENTITIES_REVERSE_VERSION) desktop: crate::EntitiesReverse => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_LENGTHEN(crate::CAD_ENTITIES_LENGTHEN_VERSION) desktop: crate::EntitiesLengthen => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_DRAWING_INSPECT(crate::CAD_DRAWING_INSPECT_VERSION) desktop: crate::DrawingInspect => crate::DrawingInspected, crate::DrawingInspected;
            CAD_ARRAYS_FIND(crate::CAD_ARRAYS_FIND_VERSION) desktop: crate::ArraysFind => crate::ArraysFound, crate::ArraysFound;
            CAD_ARRAYS_ADOPT(crate::CAD_ARRAYS_ADOPT_VERSION) desktop: crate::ArraysAdopt => crate::ArraysAdopted, crate::ArraysAdoptPlan;
            CAD_ARRAYS_EDIT(crate::CAD_ARRAYS_EDIT_VERSION) desktop: crate::ArraysEdit => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_CONSTRAINTS_EDIT(crate::CAD_CONSTRAINTS_EDIT_VERSION) desktop: crate::ConstraintsEdit => crate::ConstraintsEdited, crate::ConstraintsEditPlan;
            CAD_CONSTRAINTS_QUERY(crate::CAD_CONSTRAINTS_QUERY_VERSION) desktop: crate::ConstraintsQuery => crate::ConstraintsListed, crate::ConstraintsListed;
            CAD_PARAMETERS_EDIT(crate::CAD_PARAMETERS_EDIT_VERSION) desktop: crate::ParametersEdit => crate::ParametersEdited, crate::ParametersEditPlan;
            CAD_ENTITIES_EXPLODE(crate::CAD_ENTITIES_EXPLODE_VERSION) desktop: crate::EntitiesExplode => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_CURVES_EDIT(crate::CAD_CURVES_EDIT_VERSION) desktop: crate::CurvesEdit => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_MATCH(crate::CAD_ENTITIES_MATCH_VERSION) desktop: crate::EntitiesMatch => crate::EntitiesEdited, crate::EntitiesEditPlan;
            CAD_ENTITIES_CLEANUP(crate::CAD_ENTITIES_CLEANUP_VERSION) desktop: crate::EntitiesCleanup => crate::EntitiesCleaned, crate::EntitiesCleanupPlan;
            CAD_DRAWING_AUDIT(crate::CAD_DRAWING_AUDIT_VERSION) desktop: crate::DrawingAudit => crate::DrawingAudited, crate::DrawingAudited;
            CAD_DRAWING_COMPARE(crate::CAD_DRAWING_COMPARE_VERSION) desktop: crate::DrawingCompare => crate::DrawingCompared, crate::DrawingCompared;
            CAD_DRAWING_TAKE(crate::CAD_DRAWING_TAKE_VERSION) desktop: crate::DrawingTake => crate::DrawingTaken, crate::DrawingTaken;
            CAD_DRAWING_REPAIR(crate::CAD_DRAWING_REPAIR_VERSION) desktop: crate::DrawingRepair => crate::DrawingRepaired, crate::DrawingRepaired;
            CAD_REVIEW_NOTES_EDIT(crate::CAD_REVIEW_NOTES_EDIT_VERSION) desktop: crate::ReviewNotesEdit => crate::ReviewNotesEdited, crate::ReviewNotesEdited;
            CAD_REVIEW_NOTES_LIST(crate::CAD_REVIEW_NOTES_LIST_VERSION) desktop: crate::ReviewNotesList => crate::ReviewNotesListed, crate::ReviewNotesListed;
            CAD_ENTITIES_COPY(crate::CAD_ENTITIES_COPY_VERSION) desktop: crate::EntitiesCopy => crate::Clip, crate::Clip;
            CAD_ENTITIES_PASTE(crate::CAD_ENTITIES_PASTE_VERSION) desktop: crate::EntitiesPaste => crate::EntitiesPasted, crate::EntitiesPastePlan;
            CAD_ENTITIES_DIVIDE(crate::CAD_ENTITIES_DIVIDE_VERSION) desktop: crate::EntitiesDivide => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_ENTITIES_BOUNDARY(crate::CAD_ENTITIES_BOUNDARY_VERSION) desktop: crate::EntitiesBoundary => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_ENTITIES_HATCH(crate::CAD_ENTITIES_HATCH_VERSION) desktop: crate::EntitiesHatch => crate::EntitiesCreated, crate::EntitiesCreatePlan;
            CAD_LAYERS_EDIT(crate::CAD_LAYERS_EDIT_VERSION) desktop: crate::LayersEdit => crate::LayersEdited, crate::LayersEdited;
            CAD_LAYERS_SET(crate::CAD_LAYERS_SET_VERSION) desktop: crate::LayersSet => crate::LayersChanged, crate::LayersChanged;
            CAD_LAYERS_STATES(crate::CAD_LAYERS_STATES_VERSION) desktop: crate::LayersStates => crate::LayerStatesDone, crate::LayerStatesDone;
            CAD_LAYERS_FIND(crate::CAD_LAYERS_FIND_VERSION) desktop: crate::LayersFind => crate::LayersFound, crate::LayersFound;
            CAD_LAYERS_TRANSLATE(crate::CAD_LAYERS_TRANSLATE_VERSION) desktop: crate::LayersTranslate => crate::LayersTranslated, crate::LayersTranslated;
            CAD_STANDARDS_CHECK(crate::CAD_STANDARDS_CHECK_VERSION) desktop: crate::StandardsCheck => crate::StandardsReport, crate::StandardsReport;
            CAD_STANDARDS_CONFLICTS(crate::CAD_STANDARDS_CONFLICTS_VERSION) desktop: crate::StandardsConflicts => crate::StandardsConflictsReport, crate::StandardsConflictsReport;
            CAD_STANDARDS_INSTALL(crate::CAD_STANDARDS_INSTALL_VERSION) desktop: crate::StandardsInstall => crate::StandardsInstalled, crate::StandardsInstalled;
            CAD_STANDARDS_EXCEPTIONS(crate::CAD_STANDARDS_EXCEPTIONS_VERSION) desktop: crate::StandardsExceptions => crate::StandardsExceptionsEdited, crate::StandardsExceptionsEdited;
            CAD_STANDARDS_RESOLVE(crate::CAD_STANDARDS_RESOLVE_VERSION) desktop: crate::StandardsResolve => crate::StandardsResolved, crate::StandardsResolved;
            CAD_STANDARDS_PALETTES(crate::CAD_STANDARDS_PALETTES_VERSION) desktop: crate::StandardsPalettes => crate::StandardsPalettesRead, crate::StandardsPalettesRead;
            CAD_STANDARDS_APPLY(crate::CAD_STANDARDS_APPLY_VERSION) desktop: crate::StandardsApply => crate::StandardsApplied, crate::StandardsApplied;
            CAD_LINE_TYPES_EDIT(crate::CAD_LINE_TYPES_EDIT_VERSION) desktop: crate::LineTypesEdit => crate::LineTypesEdited, crate::LineTypesEdited;
            CAD_HATCH_PATTERNS_EDIT(crate::CAD_HATCH_PATTERNS_EDIT_VERSION) desktop: crate::HatchPatternsEdit => crate::HatchPatternsEdited, crate::HatchPatternsEdited;
            FILE_IMPORT_BLOCK(crate::FILE_IMPORT_BLOCK_VERSION) desktop: crate::ImportBlock => crate::BlockFileImported, crate::BlockFileImported;
            CAD_BLOCKS_INSERT(crate::CAD_BLOCKS_INSERT_VERSION) desktop: crate::BlocksInsert => crate::BlockInserted, crate::BlocksInsertPlan;
            CAD_BLOCKS_REPLACE(crate::CAD_BLOCKS_REPLACE_VERSION) desktop: crate::BlocksReplace => crate::BlocksReplaced, crate::BlocksReplaced;
            CAD_BLOCKS_QUERY(crate::CAD_BLOCKS_QUERY_VERSION) desktop: crate::BlocksQuery => crate::BlocksQueried, crate::BlocksQueried;
            CAD_BLOCKS_FIND(crate::CAD_BLOCKS_FIND_VERSION) desktop: crate::BlocksFind => crate::BlocksFound, crate::BlocksFound;
            CAD_BLOCKS_CONVERT(crate::CAD_BLOCKS_CONVERT_VERSION) desktop: crate::BlocksConvert => crate::BlocksConverted, crate::BlocksConvertPlan;
            CAD_BLOCKS_PARAMETERS(crate::CAD_BLOCKS_PARAMETERS_VERSION) desktop: crate::BlocksParameters => crate::BlocksParametersOut, crate::BlocksParametersOut;
            CAD_BLOCKS_PROXY(crate::CAD_BLOCKS_PROXY_VERSION) desktop: crate::BlocksProxy => crate::BlocksProxied, crate::BlocksProxied;
            CAD_BLOCKS_FREEZE(crate::CAD_BLOCKS_FREEZE_VERSION) desktop: crate::BlocksFreeze => crate::BlocksFrozen, crate::BlocksFrozen;
            CAD_LIBRARY_EDIT(crate::CAD_LIBRARY_EDIT_VERSION) desktop: crate::LibraryEdit => crate::LibraryEdited, crate::LibraryEdited;
            CAD_STYLES_IMPACT(crate::CAD_STYLES_IMPACT_VERSION) desktop: crate::StylesImpact => crate::StyleImpact, crate::StyleImpact;
            CAD_STYLES_EDIT(crate::CAD_STYLES_EDIT_VERSION) desktop: crate::StylesEdit => crate::StylesEdited, crate::StylesEdited;
            CAD_SETTINGS_SET(crate::CAD_SETTINGS_SET_VERSION) desktop: crate::SettingsSet => crate::SettingsChanged, crate::SettingsChanged;
            CAD_UNITS_CHANGE(crate::CAD_UNITS_CHANGE_VERSION) desktop: crate::UnitsChange => crate::UnitsChanged, crate::UnitsChanged;
            FILE_IMPORT_DXF(crate::FILE_IMPORT_DXF_VERSION) desktop: crate::ImportDxf => crate::DxfImported, crate::DxfImported;
            FILE_IMPORT_DWG(crate::FILE_IMPORT_DWG_VERSION) desktop: crate::ImportDxf => crate::DxfImported, crate::DxfImported;
            FILE_IMPORT_NCZ(crate::FILE_IMPORT_NCZ_VERSION) desktop: crate::ImportDxf => crate::DxfImported, crate::DxfImported;
            FILE_IMPORT_PDF(crate::FILE_IMPORT_PDF_VERSION) desktop: crate::ImportPdf => crate::PdfImported, crate::PdfImported;
            CAD_SHEETS_CREATE(1) desktop: crate::SheetsCreate => crate::SheetsEdited, crate::SheetsEdited;
            CAD_SHEETS_FIT(1) desktop: crate::SheetsFit => crate::SheetsEdited, crate::SheetsEdited;
            CAD_SHEETS_LEVELS(crate::CAD_SHEETS_LEVELS_VERSION) desktop: crate::SheetsLevels => crate::SheetsEdited, crate::SheetsEdited;
            CAD_SHEETS_DETAILS(crate::CAD_SHEETS_DETAILS_VERSION) desktop: crate::SheetsDetails => crate::SheetsDetailed, crate::SheetsDetailed;
            CAD_PLOTSTYLES_IMPORT(crate::CAD_PLOTSTYLES_IMPORT_VERSION) desktop: crate::PlotStylesImport => crate::PlotStylesImported, crate::PlotStylesImported;
            CAD_SHEETS_EDIT(crate::CAD_SHEETS_EDIT_VERSION) desktop: crate::SheetsEdit => crate::SheetsEdited, crate::SheetsEdited;
            CAD_CHANGESET_APPLY(crate::CAD_CHANGESET_APPLY_VERSION) desktop: crate::ChangesetApply => crate::ChangesetApplied, crate::ChangesetApplied;
            FILE_EXPORT_DXF(crate::FILE_EXPORT_DXF_VERSION) file: crate::ExportDxf => crate::DxfExported, crate::DxfExported;
            FILE_EXPORT_DWG(crate::FILE_EXPORT_DWG_VERSION) file: crate::ExportDwg => crate::DwgExported, crate::DwgExported;
            FILE_EXPORT_PDF(crate::FILE_EXPORT_PDF_VERSION) file: crate::ExportPdf => crate::PdfExported, crate::PdfExported;
            FILE_PUBLISH_SHEETS(crate::FILE_PUBLISH_SHEETS_VERSION) file: crate::PublishSheets => crate::SheetsPublished, crate::SheetsPublished;
            FILE_PREFLIGHT_SHEETS(crate::FILE_PREFLIGHT_SHEETS_VERSION) file: crate::PreflightSheets => crate::SheetsPreflighted, crate::SheetsPreflighted;
            FILE_PUBLISH_STATUS(crate::FILE_PUBLISH_STATUS_VERSION) file: crate::PublishStatus => crate::PublishStatusReport, crate::PublishStatusReport;
            FILE_REVIEW_PACKAGE(crate::FILE_REVIEW_PACKAGE_VERSION) file: crate::ReviewPackage => crate::PackageReviewed, crate::PackageReviewed;
            FILE_EXPORT_BLOCK(crate::FILE_EXPORT_BLOCK_VERSION) file: crate::ExportBlock => crate::BlockFileExported, crate::BlockFileExported;
            FILE_PACKAGE(crate::FILE_PACKAGE_VERSION) file: crate::PackageProject => crate::ProjectPackaged, crate::ProjectPackaged;
            FILE_RECOVER(crate::FILE_RECOVER_VERSION) file: crate::RecoverKcad => crate::KcadRecovered, crate::KcadRecovered;
            FILE_EXCHANGE_CHECK(crate::FILE_EXCHANGE_CHECK_VERSION) file: crate::ExchangeCheck => crate::ExchangeChecked, crate::ExchangeChecked;
            FILE_EXCHANGE_MATRIX(crate::FILE_EXCHANGE_MATRIX_VERSION) file: crate::ExchangeMatrix => crate::ExchangeMatrixed, crate::ExchangeMatrixed;
            FILE_EXPORT_TABLE(crate::FILE_EXPORT_TABLE_VERSION) file: crate::ExportTable => crate::TableExported, crate::TableExported;
        }
    };
}
// The catalog's descriptors and the readers of its tests walk the rows too (`catalog::types`).
#[cfg(feature = "schema")]
pub(crate) use command_table;

const DESKTOP: u8 = 0;
const FILE: u8 = 1;
macro_rules! runners {
    ($($id:ident($version:expr) $runner:ident: $input:ty => $output:ty $(, $plan:ty)?;)*) => {
        /// Every row's id, version and runner.
        const ALL: &[(&str, u32, u8)] = &[$((crate::$id, $version, runners!(@code $runner)),)*];
    };
    (@code desktop) => { DESKTOP };
    (@code file) => { FILE };
}

command_table!(runners);

/// How many rows a runner has.
const fn count(runner: u8) -> usize {
    let (mut n, mut i) = (0, 0);
    while i < ALL.len() {
        if ALL[i].2 == runner {
            n += 1;
        }
        i += 1;
    }
    n
}

/// A runner's rows, in the table's order.
const fn rows<const N: usize>(runner: u8) -> [(&'static str, u32); N] {
    let mut out = [("", 0); N];
    let (mut n, mut i) = (0, 0);
    while i < ALL.len() {
        if ALL[i].2 == runner {
            out[n] = (ALL[i].0, ALL[i].1);
            n += 1;
        }
        i += 1;
    }
    out
}

const DESKTOP_ROWS: [(&str, u32); count(DESKTOP)] = rows(DESKTOP);

/// The product commands the application layer runs on an open drawing, by id and version (docs/adr/0013): the rows
/// marked `desktop`. Each has its handler in `kentos-native-application`, whose registry names it.
pub const DESKTOP_COMMANDS: &[(&str, u32)] = &DESKTOP_ROWS;

const FILE_ROWS: [(&str, u32); count(FILE)] = rows(FILE);

/// The commands that write files, by id and version: the rows marked `file`. The headless host runs them beside the
/// drawing's ([`DESKTOP_COMMANDS`]).
pub const FILE_COMMANDS: &[(&str, u32)] = &FILE_ROWS;

macro_rules! input_types {
    ($($id:ident($version:expr) $runner:ident: $input:ty => $output:ty $(, $plan:ty)?;)*) => {
        /// A command's input type under the command's own name: `inputs::CAD_LINE_CREATE` is `LineCreate`. Whoever
        /// reads a call's input for a command (the application layer's registry) names the type by the command, so
        /// the pairing is written in the table alone.
        #[allow(non_camel_case_types)]
        pub mod inputs {
            $(pub type $id = $input;)*
        }
    };
}

command_table!(input_types);

/// A command's hosts as the catalog says them.
#[cfg(feature = "schema")]
pub(crate) fn hosts(id: &str) -> Vec<kentos_contracts::catalog::CommandHost> {
    use kentos_contracts::catalog::CommandHost;
    if ALL.iter().any(|row| row.0 == id) {
        vec![CommandHost::Desktop]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_one_row_and_a_runner() {
        let mut seen = std::collections::BTreeSet::new();
        for (id, version, runner) in ALL {
            assert!(seen.insert(*id), "{id} twice");
            assert!(*version >= 1 && *runner <= FILE, "{id}");
        }
        assert_eq!(DESKTOP_COMMANDS.len() + FILE_COMMANDS.len(), ALL.len());
        assert_eq!(FILE_COMMANDS.len(), 13);
    }
}
