//! The tools the session runs, in one table (plan/bakim.md BK-24): a tool's id, which is the interface command
//! `tool.<id>`, and how a new one is made. The list of ids ([`TOOLS`]) and the function that makes a tool by its id
//! ([`make`]) are both this table: a new tool adds its row, and an id written twice is an unreachable row the
//! compiler says.

use crate::align::{self, Align};
use crate::arc::{self, Arc};
use crate::array::{self, Array};
use crate::array_path;
use crate::breaking::{self, Break};
use crate::circle::{self, Circle};
use crate::corner::{self, CornerTool};
use crate::erase::{self, Erase};
use crate::lengthen::{self, Lengthen};
use crate::line::{self, Line};
use crate::mirror::{self, Mirror};
use crate::move_copy::{self, Move};
use crate::navigate::{self, Pan, ZoomWindow};
use crate::object::{self, ObjectAction};
use crate::offset::{self, Offset};
use crate::path::{self, Path};
use crate::perpendicular::{self, Perpendicular};
use crate::point::{self, Point};
use crate::polar::{self, Polar};
use crate::rectangle::{self, Rectangle};
use crate::regular::{self, RegularPolygon};
use crate::reshape::{self, Reshape};
use crate::rotate::{self, Rotate};
use crate::rotated::{self, RotatedRectangle};
use crate::scale::{self, Scale};
use crate::stretch::{self, Stretch};
use crate::tool::Tool;
use crate::trim::{self, Boundary};
use crate::vertex::{self, Vertex};
use crate::wall_rectangle;
use crate::{
    adjoin, angle, arch_tools, area, between, block_define, block_insert, boundary, cleanup,
    cloud_query, construction, continuation, coordinate, coordinate_labels, copy_base, dimension,
    dimension_chain, divide, donut, draw_order, ellipse, hatch, hatch_selected, holes,
    labels_to_text, layer_move, layer_tools, leader, match_properties, meeting, opening_tools,
    paragraph, parallel, polygonize, quick_dimension, reshape_by, revcloud, sector, select_circle,
    select_containing, select_fence, select_polygon, select_similar, set_elevation, space_tools,
    spline, split, station_offset, tag_tools, text, text_file, topology, vertex_points,
    viewmark_tools, wall, wall_edit_tools, wall_from_lines,
};

macro_rules! tools {
    ($($id:path => $new:expr,)*) => {
        /// Ids of the tools the session runs; each is the interface command `tool.<id>`.
        pub const TOOLS: &[&str] = &[$($id,)*];

        /// The tool with this id, new; none for an id the session does not know.
        pub(crate) fn make(id: &str) -> Option<Box<dyn Tool>> {
            Some(match id {
                $($id => Box::new($new),)*
                _ => return None,
            })
        }
    };
}

tools! {
    path::POLYGON_ID => Path::polygon(),
    // Maske (docs/adr/0310 §5).
    path::WIPEOUT_ID => Path::wipeout(),
    // Duvar and Çizgiden duvar (docs/adr/0339 §6).
    wall::ID => Path::wall(),
    wall_from_lines::ID => wall_from_lines::WallFromLines::tool(),
    // docs/adr/8048 §4: Planı tanı.
    crate::plan_recognize::ID => crate::plan_recognize::PlanRecognize::tool(),
    wall_rectangle::ID => wall_rectangle::WallRectangle::new(),
    // Oda (docs/adr/8021): the rectangle's walls, its room and tag.
    wall_rectangle::ROOM_ID => wall_rectangle::WallRectangle::room(),
    crate::wall_partition::ID => crate::wall_partition::Partition::new(),
    // Giydirme cephe (docs/adr/8070 §7): Duvar drawing a curtain wall.
    wall::CURTAIN_ID => Path::curtain_wall(),
    // Duvarı kaydır (docs/adr/0790 §1).
    crate::wall_shift::ID => crate::wall_shift::WallShift::new(),
    crate::wall_dimensions::ID => crate::wall_dimensions::WallDimensions::default(),
    crate::plan_dimensions::ID => crate::plan_dimensions::PlanDimensions::new(),
    // Doğrama kodları (docs/adr/8028).
    crate::opening_codes_tool::ID => crate::opening_codes_tool::OpeningCodes::new(),
    // Parsel (docs/adr/8032).
    crate::parcel_tool::ID => crate::parcel_tool::ParcelTool::new(),
    // Kaçış yolları (docs/adr/8035 §2).
    crate::escape_tool::ID => crate::escape_tool::EscapeRoutes::new(),
    crate::walk_tool::ID => crate::walk_tool::WalkTool::default(),
    // İç ölçü zinciri (docs/adr/0711 §5).
    crate::interior_dims::ID => crate::interior_dims::InteriorDimensions::default(),
    // The wall edits by a click (docs/adr/0340 §6).
    wall_edit_tools::SPLIT_ID => wall_edit_tools::WallEditTool::split(),
    wall_edit_tools::JOIN_ID => wall_edit_tools::WallEditTool::join(),
    wall_edit_tools::EXTEND_ID => wall_edit_tools::WallEditTool::extend(),
    wall_edit_tools::TRIM_ID => wall_edit_tools::WallEditTool::trim(),
    wall_edit_tools::FLIP_ID => wall_edit_tools::WallEditTool::flip(),
    wall_edit_tools::RESTYLE_ID => wall_edit_tools::WallEditTool::restyle(),
    wall_edit_tools::JOINS_ID => wall_edit_tools::WallEditTool::joins(),
    // Kapı, Pencere, Boşluk and the openings' edits (docs/adr/0341 §5).
    opening_tools::DOOR_ID => opening_tools::OpeningTool::door(),
    opening_tools::WINDOW_ID => opening_tools::OpeningTool::window(),
    opening_tools::OPENING_ID => opening_tools::OpeningTool::opening(),
    // Niş and Baca (docs/adr/0719).
    opening_tools::NICHE_ID => opening_tools::OpeningTool::niche(),
    opening_tools::FLUE_ID => opening_tools::OpeningTool::flue(),
    opening_tools::FLIP_ID => opening_tools::OpeningEditTool::flip(),
    opening_tools::MOVE_ID => opening_tools::OpeningEditTool::mover(),
    opening_tools::NUMBER_ID => opening_tools::OpeningEditTool::number(),
    crate::opening_array::ID => crate::opening_array::Array::default(),
    space_tools::SPACE_ID => space_tools::SpaceTool::new(),
    crate::slab_tools::SLAB_ID => crate::slab_tools::SlabTool::new(),
    crate::slab_edge_tool::ID => crate::slab_edge_tool::SlabEdgeTool::default(),
    crate::ceiling_device_tool::ID => crate::ceiling_device_tool::CeilingDeviceTool::default(),
    // Kaplama (docs/adr/8070 §10).
    crate::covering_tool::ID => crate::covering_tool::CoveringTool::new(),
    crate::space_discover::ID => crate::space_discover::Discover::default(),
    crate::space_number::ID => crate::space_number::Number::default(),
    path::SPACE_SEPARATOR_ID => Path::space_separator(),
    space_tools::SPLIT_ID => space_tools::SpaceSplitTool::new(),
    space_tools::REBOUND_ID => space_tools::SpaceReboundTool::default(),
    space_tools::SOURCES_ID => space_tools::SpaceSourcesTool::default(),
    arch_tools::GRID_ID => arch_tools::GridTool::new(),
    arch_tools::COLUMN_ID => arch_tools::ColumnTool::new(),
    // Dikme and Kayıt (docs/adr/8070 §8): Kolon's and Kiriş's members.
    arch_tools::POST_ID => arch_tools::ColumnTool::post(),
    arch_tools::STAIR_ID => arch_tools::FlightTool::stair(),
    arch_tools::SPIRAL_ID => arch_tools::FlightTool::curved_stair(),
    arch_tools::RAMP_ID => arch_tools::FlightTool::ramp(),
    // docs/adr/8041 §1: Kiriş; 8172–8178: temeller, Radye, profiller, arazi, Zemin kotu, Renk planı lejandı, Gölge, Kütle.
    crate::beam_tools::BEAM_ID => crate::beam_tools::BeamTool::new(),
    crate::beam_tools::RAIL_ID => crate::beam_tools::BeamTool::rail(),
    crate::footing_tools::PAD_ID => crate::footing_tools::FootingTool::pad(),
    crate::footing_tools::STRIP_ID => crate::footing_tools::FootingTool::strip(),
    crate::slab_tools::RAFT_ID => crate::slab_tools::SlabTool::raft(),
    crate::profile_tools::MOULDING_ID => crate::profile_tools::ProfileTool::moulding(),
    crate::profile_tools::COPING_ID => crate::profile_tools::ProfileTool::coping(),
    crate::ground_tool::ID => crate::ground_tool::GroundTool::new(),
    crate::ground_level_tool::ID => crate::ground_level_tool::GroundLevelTool::new(),
    crate::color_legend_tool::ID => crate::color_legend_tool::ColorLegendTool::new(),
    crate::shadow_tool::ID => crate::shadow_tool::ShadowTool::new(),
    crate::mass_tool::ID => crate::mass_tool::MassTool::new(),
    // docs/adr/8044 §4: Çatı; §6: Çatı bacası, Çatı penceresi.
    crate::roof_tools::ROOF_ID => crate::roof_tools::RoofTool::new(),
    crate::roof_part_tools::CHIMNEY_ID => crate::roof_part_tools::RoofPartTool::chimney(),
    crate::roof_part_tools::WINDOW_ID => crate::roof_part_tools::RoofPartTool::window(),
    crate::roof_part_tools::DOWNPIPE_ID => crate::roof_part_tools::RoofPartTool::downpipe(),
    // docs/adr/8045 §3: Korkuluk.
    crate::railing_tools::RAILING_ID => crate::railing_tools::RailingTool::new(),
    arch_tools::GRID_NUMBER_ID => arch_tools::GridNumberTool::new(),
    crate::grid_system::ID => crate::grid_system::GridSystemTool::new(),
    crate::module_place::ID => crate::module_place::ModulePlace::new(),
    // docs/adr/0799: Oda iç görünüşü.
    crate::room_elevation::ID => crate::room_elevation::RoomElevationTool::new(),
    // docs/adr/8042: Kesit çıkar; docs/adr/8043: Görünüş çıkar.
    crate::section_tool::ID => crate::section_tool::SectionTool::new(),
    crate::section_tool::FACADE_ID => crate::section_tool::SectionTool::facades(),
    // docs/adr/0789 §2: Kırpma çerçevesi.
    crate::view_crop::ID => crate::view_crop::ViewCrop::new(),
    crate::casework::ID => crate::casework::Casework::new(),
    tag_tools::TAG_ID => tag_tools::TagTool::new(),
    tag_tools::TAG_ALL_ID => tag_tools::TagAllTool::new(),
    tag_tools::SCHEDULE_ID => tag_tools::ScheduleTool::new(kentos_commands::ScheduleOf::Openings),
    tag_tools::SCHEDULE_SPACES_ID => tag_tools::ScheduleTool::new(kentos_commands::ScheduleOf::Spaces),
    tag_tools::SCHEDULE_FINISHES_ID => tag_tools::ScheduleTool::of_preset(tag_tools::SchedulePreset::Finishes),
    tag_tools::SCHEDULE_FIXTURES_ID => tag_tools::ScheduleTool::new(kentos_commands::ScheduleOf::Fixtures),
    tag_tools::SCHEDULE_UNITS_ID => tag_tools::ScheduleTool::new(kentos_commands::ScheduleOf::Units),
    tag_tools::SCHEDULE_AREAS_ID => tag_tools::ScheduleTool::of_preset(tag_tools::SchedulePreset::AreaTable),
    tag_tools::SCHEDULE_LAND_SHARES_ID => tag_tools::ScheduleTool::of_preset(tag_tools::SchedulePreset::LandShares),
    tag_tools::SCHEDULE_ROOM_LIST_ID => tag_tools::ScheduleTool::of_preset(tag_tools::SchedulePreset::RoomList),
    crate::joinery_list_tool::ID => crate::joinery_list_tool::JoineryListTool::new(),
    crate::renovation_legend_tool::ID => crate::renovation_legend_tool::RenovationLegendTool::new(),
    viewmark_tools::SECTION_ID => viewmark_tools::ViewMarkTool::new(kentos_commands::ViewMarkForm::Section),
    viewmark_tools::ELEVATION_ID => viewmark_tools::ViewMarkTool::new(kentos_commands::ViewMarkForm::Elevation),
    viewmark_tools::DETAIL_ID => viewmark_tools::ViewMarkTool::new(kentos_commands::ViewMarkForm::Detail),
    viewmark_tools::FLOOR_ID => viewmark_tools::FinishTool::new(kentos_commands::FinishSurface::Floor),
    viewmark_tools::CEILING_ID => viewmark_tools::FinishTool::new(kentos_commands::FinishSurface::Ceiling),
    line::ID => Line::new(),
    path::POLYLINE_ID => Path::polyline(),
    // Mesafe ölç, Alan hesapla and Parsel oluştur: the path tool's other shapes (docs/adr/0067).
    path::MEASURE_ID => Path::new(path::Shape::MeasureLength),
    path::AREA_ID => Path::new(path::Shape::MeasureArea),
    path::PARCEL_ID => Path::new(path::Shape::Parcel),
    // Bitişik alan: the path tool's shape that closes on the neighbouring areas (docs/adr/0162 §3).
    adjoin::ID => Path::new(path::Shape::Adjoin),
    erase::ID => Erase::new(),
    point::ID => Point::new(),
    circle::ID => Circle::new(),
    arc::ID => Arc::new(),
    rectangle::ID => Rectangle::new(),
    rotated::ID => RotatedRectangle::new(),
    regular::ID => RegularPolygon::new(),
    move_copy::MOVE_ID => Move::tool(),
    move_copy::COPY_ID => Move::copy_tool(),
    rotate::ID => Rotate::tool(),
    scale::ID => Scale::tool(),
    mirror::ID => Mirror::tool(),
    stretch::ID => Stretch::new(),
    array::ID => Array::tool(),
    polar::ID => Polar::tool(),
    align::ID => Align::tool(),
    crate::align_distribute::ID => crate::align_distribute::AlignDistribute::tool(),
    crate::text_along::ID => crate::text_along::TextAlong::new(),
    crate::text_along::CURVE_ID => crate::text_along::TextCurve::tool(),
    offset::ID => Offset::new(),
    trim::TRIM_ID => Boundary::trim(),
    trim::EXTEND_ID => Boundary::extend(),
    corner::FILLET_ID => CornerTool::fillet(),
    corner::CHAMFER_ID => CornerTool::chamfer(),
    breaking::ID => Break::new(),
    object::JOIN_ID => ObjectAction::join(),
    object::EXPLODE_ID => ObjectAction::explode(),
    object::READABLE_ID => ObjectAction::readable(),
    lengthen::ID => Lengthen::new(),
    vertex::ID => Vertex::new(),
    navigate::PAN_ID => Pan::new(),
    navigate::ZOOM_WINDOW_ID => ZoomWindow::new(),
    // Drawing tools, round 3 (docs/adr/0057).
    ellipse::ID => crate::ellipse::Ellipse::new(),
    spline::ID => crate::spline::Spline::new(),
    crate::nurbs_tool::ID => crate::nurbs_tool::NurbsTool::new(),
    // The user coordinate system (docs/adr/0261).
    crate::ucs_tool::OBJECT_ID => crate::ucs_tool::UcsTool::object(),
    crate::ucs_tool::TWO_POINTS_ID => crate::ucs_tool::UcsTool::two_points(),
    crate::ucs_tool::ORIGIN_ID => crate::ucs_tool::UcsTool::origin(),
    crate::ucs_tool::ROTATE_ID => crate::ucs_tool::UcsTool::rotate(),
    crate::ucs_tool::NAMED_ID => crate::ucs_tool::UcsTool::named(),
    // docs/adr/0285 §2: Görünümü döndür.
    crate::view_twist::ID => crate::view_twist::ViewTwist::new(),
    construction::XLINE_ID => crate::construction::Xline::new(),
    construction::RAY_ID => crate::construction::Ray::new(),
    // Çizim ekleri (docs/adr/0197).
    crate::drawing_extras::TANGENT_ID => crate::drawing_extras::TangentLine::new(),
    crate::drawing_extras::FOURTH_ID => crate::drawing_extras::FourthCorner::new(),
    crate::drawing_extras::RINGS_ID => crate::drawing_extras::RangeRings::new(),
    // Plan yolu çizimi (docs/adr/0198).
    crate::plan_road::ROAD_ID => crate::plan_road::PlanRoad::new(),
    crate::plan_road::JUNCTIONS_ID => crate::plan_road::RoadJunctions::tool(),
    crate::plan_road::MEDIAN_ID => crate::plan_road::MedianClose::new(),
    parallel::ID => crate::parallel::Parallel::new(),
    perpendicular::IN_ID => Perpendicular::perpendicular_in(),
    perpendicular::OUT_ID => Perpendicular::perpendicular_out(),
    donut::ID => crate::donut::Donut::new(),
    crate::symbol_place::ID => crate::symbol_place::SymbolPlace::new(),
    crate::zoning_sign::ID => crate::zoning_sign::ZoningSign::new(),
    crate::plan_road_axis::ID => crate::plan_road_axis::PlanRoadAxis::new(),
    crate::plan_road_grid::ID => crate::plan_road_grid::PlanRoadGrid::new(),
    crate::plan_parcels::ID => crate::plan_parcels::PlanParcels::new(),
    crate::plan_setbacks::ID => crate::plan_setbacks::PlanSetbacks::new(),
    crate::plan_legend::ID => crate::plan_legend::PlanLegend::new(),
    crate::plan_block::ID => crate::plan_block::PlanBlock::new(),
    crate::plan_road_edit::ID => crate::plan_road_edit::PlanRoadEdit::new(),
    crate::plan_road_parallel::ID => crate::plan_road_parallel::PlanRoadParallel::new(),
    crate::plan_part::ID => crate::plan_part::PlanPartTool::new(),
    crate::plan_use::ID => crate::plan_use::PlanUseTool::new(),
    crate::plan_conditions::ID => crate::plan_conditions::PlanConditionsTool::new(),
    revcloud::ID => crate::revcloud::RevCloud::new(),
    point::SPOT_ID => Point::spot(),
    divide::ID => crate::divide::Divide::new(),
    text::ID => crate::text::Text::new(),
    paragraph::ID => crate::paragraph::ParagraphText::new(),
    text_file::ID => crate::text_file::PlaceTextFile::new(),
    leader::ID => crate::leader::Leader::new(),
    dimension::ID => crate::dimension::Dimension::new(),
    hatch::ID => crate::hatch::Hatch::new(),
    hatch_selected::ID => crate::hatch_selected::HatchSelected::tool(),
    // Taramayı düzenle (docs/adr/0329 §4).
    crate::hatch_edit::ID => crate::hatch_edit::HatchEditor::new(),
    // Blocks (docs/adr/0144).
    block_define::ID => crate::block_define::BlockDefine::tool(),
    block_insert::ID => crate::block_insert::BlockInsert::new(),
    // Taban noktasıyla kopyala (docs/adr/0309).
    copy_base::ID => crate::copy_base::CopyBase::tool(),
    // Nesnenin üstüne ve altına (docs/adr/0310).
    draw_order::ABOVE_ID => crate::draw_order::DrawOrder::above(),
    draw_order::UNDER_ID => crate::draw_order::DrawOrder::under(),
    // Alan işlemleri (docs/adr/0065).
    area::UNION_ID => crate::area::AreaAction::union(),
    area::INTERSECT_ID => crate::area::AreaAction::intersect(),
    area::SUBTRACT_ID => crate::area::AreaSubtract::tool(),
    area::SPLIT_ID => crate::area::AreaSplit::tool(),
    area::TO_AREA_ID => crate::area::AreaAction::to_area(),
    area::TO_POLYLINE_ID => crate::area::AreaAction::to_polyline(),
    area::PARTS_JOIN_ID => crate::area::AreaAction::parts_join(),
    area::PARTS_SPLIT_ID => crate::area::AreaAction::parts_split(),
    boundary::ID => crate::boundary::Boundary::new(),
    // Drawing and editing tools of docs/adr/0140, phase 1.
    reshape::FILLET_ALL_ID => Reshape::fillet_all(),
    reshape::CHAMFER_ALL_ID => Reshape::chamfer_all(),
    reshape::REVERSE_ID => Reshape::reverse(),
    reshape::SIMPLIFY_ID => Reshape::simplify(),
    split::ID => crate::split::Split::new(),
    cleanup::ID => crate::cleanup::Cleanup::new(),
    match_properties::ID => crate::match_properties::MatchProperties::new(),
    // Drawing tools of docs/adr/0140, phase 2.
    sector::ID => crate::sector::Sector::new(),
    between::ID => crate::between::PointsBetween::new(),
    meeting::ID => crate::meeting::IntersectPoint::new(),
    angle::ID => crate::angle::MeasureAngle::new(),
    coordinate::ID => crate::coordinate::CrsQuery::new(),
    coordinate::ELEVATION_ID => crate::coordinate::CrsQuery::elevation(),
    // docs/adr/0207 §7: Nokta bulutu XYZ sor.
    cloud_query::ID => crate::cloud_query::CloudQuery::new(),
    dimension_chain::CONTINUE_ID => crate::dimension_chain::DimensionChain::continued(),
    dimension_chain::BASELINE_ID => crate::dimension_chain::DimensionChain::baseline(),
    // docs/adr/0322: Merkez işareti, Eksen çizgisi and Kot.
    crate::dimension_marks::CENTER_MARK_ID => crate::dimension_marks::DimensionMarks::center_mark(),
    crate::dimension_marks::CENTER_LINE_ID => crate::dimension_marks::DimensionMarks::center_line(),
    crate::dimension_marks::ELEVATION_ID => crate::dimension_marks::DimensionMarks::elevation(),
    // docs/adr/0721: Kuzey oku, Revizyon işaretle and Malzeme lejandı.
    crate::symbols::NORTH_ID => crate::symbols::NorthArrow::new(),
    crate::revcloud::MARK_ID => crate::revcloud::RevCloud::mark(),
    crate::symbols::LEGEND_ID => crate::symbols::MaterialLegend::new(),
    crate::annotative::PLACE_ID => crate::annotative::AnnotativePlace::new(),
    // docs/adr/0147 §7: Hızlı ölçü.
    quick_dimension::ID => crate::quick_dimension::QuickDimension::tool(),
    // Phase 3: the array along a path (Çit, İki yana and Kaynağı sil are options of existing tools).
    array_path::ID => crate::array_path::ArrayPath::tool(),
    // docs/adr/0141: Dik ayak ölç, then the selecting tools that go back to Seç.
    station_offset::ID => station_offset::StationOffset::new(),
    select_fence::ID => select_fence::SelectFence::new(),
    select_circle::ID => select_circle::SelectCircle::new(),
    select_containing::ID => select_containing::SelectContaining::new(),
    // docs/adr/0187: Çokgenle seç and Benzerini seç.
    select_polygon::ID => select_polygon::SelectPolygon::new(),
    select_similar::ID => select_similar::SelectSimilar::new(),
    // docs/adr/0142: Kot ver.
    set_elevation::ID => set_elevation::SetElevation::tool(),
    // Yeni sürüm oluştur and Sona erdir (docs/adr/0210 §7).
    crate::time_version::VERSION_ID => crate::time_version::TimeVersion::tool(true),
    crate::time_version::END_ID => crate::time_version::TimeVersion::tool(false),
    // docs/adr/0148: Topolojik temizlik.
    topology::ID => crate::topology::Topology::new(),
    // docs/adr/0151: Toplu alan.
    polygonize::ID => crate::polygonize::Polygonize::new(),
    // docs/adr/0152: Köşelere nokta.
    vertex_points::ID => crate::vertex_points::VertexPoints::tool(),
    // docs/adr/0175 §3: Etiketleri yazıya çevir.
    labels_to_text::ID => crate::labels_to_text::LabelsToText::new(),
    // docs/adr/0173 §5: Delik ekle, Deliği sil, Deliği doldur.
    holes::ADD_ID => Path::new(path::Shape::Hole),
    holes::REMOVE_ID => crate::holes::HoleClick::remove(),
    holes::FILL_ID => crate::holes::HoleClick::fill(),
    // docs/adr/0173 §4: Sürdür, the path tool's shape that continues a line or a polyline.
    continuation::ID => Path::new(path::Shape::Continue),
    // docs/adr/0173 §2–§3: Biçim değiştir, the path tool's shape that reshapes an area or a path.
    reshape_by::ID => Path::new(path::Shape::Reshape),
    // docs/adr/0177 §1: the layer actions by an object.
    layer_tools::OFF_ID => layer_tools::LayerTool::off(),
    layer_tools::ISOLATE_ID => layer_tools::LayerTool::isolate(),
    layer_tools::LOCK_ID => layer_tools::LayerTool::lock(),
    layer_tools::ACTIVE_ID => layer_tools::LayerTool::make_active(),
    layer_tools::FREEZE_ID => layer_tools::LayerTool::freeze(),
    // Bilgi (docs/adr/0225 §5): an object's card.
    crate::identify::ID => crate::identify::IdentifyTool::default(),
    // Konumdan adres (docs/adr/0229 §13).
    crate::address_reverse::ID => crate::address_reverse::AddressReverse::new(),
    // docs/adr/0177 §2: Katmanı eşle and Katmana kopyala.
    layer_move::MATCH_ID => layer_move::LayerMove::layer_match(),
    layer_move::COPY_ID => layer_move::LayerMove::copy_to_layer(),
    // docs/adr/0212 §4: the label tools.
    crate::label_tools::MOVE_ID => crate::label_tools::LabelTool::move_label(),
    crate::label_tools::ROTATE_ID => crate::label_tools::LabelTool::rotate_label(),
    crate::label_tools::PIN_ID => crate::label_tools::LabelTool::pin_label(),
    crate::label_tools::HIDE_ID => crate::label_tools::LabelTool::hide_label(),
    // docs/adr/0185: Koordinat yaz and Köşelere koordinat yaz.
    coordinate_labels::ID => coordinate_labels::CoordinateLabel::new(),
    coordinate_labels::VERTICES_ID => coordinate_labels::CoordinateVertices::tool(),
    // docs/adr/0189: Km yaz.
    crate::station_labels::ID => crate::station_labels::StationLabels::new(),
    // docs/adr/0190: Orta hat.
    crate::centerline::ID => crate::centerline::Centerline::new(),
    // docs/adr/0191: Paralel kaydır.
    crate::edge_shift::ID => crate::edge_shift::EdgeShift::new(),
    // docs/adr/0249 §3: Yeniden bağla.
    crate::dimension_reassociate::ID => crate::dimension_reassociate::DimensionReassociate::new(),
    // docs/adr/0335: Kısıt.
    crate::constraint_tool::ID => crate::constraint_tool::ConstraintTool::new(),
    // docs/adr/0301: Diziyi düzenle.
    crate::array_edit::ID => crate::array_edit::ArrayEdit::new(),
    // docs/adr/0303: Eğriyi düzenle.
    crate::curve_edit::ID => crate::curve_edit::CurveEditTool::new(),
    // docs/adr/0306: Denetle.
    crate::audit::ID => crate::audit::Audit::new(),
    // docs/adr/0192: Resim ekle and Resmi kırp.
    crate::image_insert::ID => crate::image_insert::ImageInsert::new(),
    crate::image_clip::ID => crate::image_clip::ImageClip::new(),
    // docs/adr/0351 §1: Kırp.
    crate::insert_clip::ID => crate::insert_clip::InsertClip::new(),
    // docs/adr/0209: En kısa yol, Hizmet alanı and Şebeke izleme.
    crate::network::route::ID => crate::network::route::NetRoute::new(),
    crate::network::area::ID => crate::network::area::NetArea::new(),
    crate::network::trace::ID => crate::network::trace::NetTrace::new(),
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every row makes the tool it names: the tool a row makes says the row's id as its own.
    #[test]
    fn a_row_makes_the_tool_it_names() {
        let mut seen = std::collections::BTreeSet::new();
        for id in TOOLS {
            assert!(seen.insert(*id), "{id} twice");
            let tool = make(id).unwrap_or_else(|| panic!("{id} is made"));
            assert_eq!(tool.id(), *id);
        }
        assert!(make("no such tool").is_none());
    }
}
