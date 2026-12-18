//! What the drawing tools keep from one run to the next, for as long as the app lives (docs/adr/0032, 0047): a
//! tool's last values, its options and the session's toggles. The host keeps one [`Memory`]; a tool reads and writes
//! it through its context.

use crate::kept::{Heights, Name, Values};
use crate::tool::{Corners, DimensionMode, LengthenMode};

/// What the drawing tools keep from one run to the next (docs/adr/0032, 0047): the host keeps it for as long as the
/// app lives. A new app starts with the defaults below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Memory {
    /// The last circle's radius, offered by Teğet-teğet-yarıçap (`CircleTool.lastRadius`); 0: none yet.
    pub circle_radius: f64,
    /// The rectangle tool's rotation, radians (`RectangleTool.rotation`).
    pub rect_rotation: f64,
    /// The rectangle tool's corners (`RectangleTool.corners`).
    pub rect_corners: Corners,
    /// The regular polygon's side count (`RegularPolygonTool.sides`).
    pub polygon_sides: u32,
    /// Whether the regular polygon's circle passes through its corners
    /// (`RegularPolygonTool.inscribed`), else it touches its edges.
    pub polygon_inscribed: bool,
    /// Ötele's distance (`OffsetTool.distance`), metres.
    pub offset_distance: f64,
    /// Ötele's “Noktadan geç” (`OffsetTool.through`): the copy passes through the clicked point.
    pub offset_through: bool,
    /// Explicit user consent for approximated ellipse/spline/NURBS parallels.
    pub offset_approximate: bool,
    /// Maximum error of a curve parallel, metres; independent of the camera.
    pub offset_tolerance: f64,
    /// Whether fillet and chamfer cut the corner's sides back (`CornerTool.trimSides`, Kırp).
    pub corner_trim: bool,
    /// The last fillet radius (`FilletTool.last`); none yet.
    pub fillet_radius: Option<f64>,
    /// The last chamfer distances (`ChamferTool.last`); none yet.
    pub chamfer: Option<(f64, f64)>,
    /// Birleştir's end gap tolerance (`JoinTool.tolerance`), metres.
    pub join_tolerance: f64,
    /// Birleştir's Zincir: a click joins the chain of the object clicked
    /// (`JoinTool.chain`, docs/adr/0161 §2).
    pub join_chain: bool,
    /// Uzat-kısalt's mode and values (`LengthenTool.mode`, `LengthenTool.values`).
    pub lengthen_mode: LengthenMode,
    pub lengthen_delta: f64,
    pub lengthen_percent: f64,
    pub lengthen_total: f64,
    /// Fark's and Toplam's arc angle, radians, when one was typed (`<45`; docs/adr/0298): an arc then changes by
    /// its included angle; a plain number typed drops it.
    pub lengthen_delta_angle: Option<f64>,
    pub lengthen_total_angle: Option<f64>,
    /// Dizi's last rows, columns and spacing, east and north (`ArrayTool.last`).
    pub array_rows: u32,
    pub array_cols: u32,
    pub array_dx: f64,
    pub array_dy: f64,
    /// The array tools' İlişkili (docs/adr/0302): an associative array instead of independent copies; off at start,
    /// as the copies were.
    pub array_associative: bool,
    /// Kutupsal dizi's count, fill angle in degrees and whether the copies
    /// turn (`PolarArrayTool.last`).
    pub polar_count: u32,
    pub polar_fill: f64,
    pub polar_rotate: bool,
    /// Whether Hizala scales to fit its second pair (`AlignTool.scale`).
    pub align_scale: bool,
    /// Yardımcı çizgi's typed angle, degrees (`XlineTool.angle`; docs/adr/0057).
    pub xline_angle: f64,
    /// Paralel çizgi's left and right distances, metres, whether the axis
    /// is drawn and whether the corridor is one area (`ParallelLineTool`).
    pub parallel_left: f64,
    pub parallel_right: f64,
    pub parallel_axis: bool,
    pub parallel_area: bool,
    /// Halka's inner and outer diameters, metres (`DonutTool`).
    pub donut_inner: f64,
    pub donut_outer: f64,
    /// Revizyon bulutu: a rectangle (else a polygon), and its arc length in
    /// paper millimetres (`RevCloudTool`).
    pub cloud_rect: bool,
    pub cloud_arc_mm: f64,
    /// Böl: the parts, the step in metres, and whether the step applies (`DivideTool`).
    pub divide_parts: u32,
    pub divide_step: f64,
    pub divide_by_step: bool,
    /// Böl's block (none: points), whether its inserts turn with the object, the open object's ends that also
    /// get a place, and a step's first distance in metres (none: at the step; docs/adr/0299).
    pub divide_block: Option<kentos_commands::BlockId>,
    pub divide_align: bool,
    pub divide_ends: kentos_commands::DivideEnds,
    pub divide_start: Option<f64>,
    /// The annotation tools' Yükseklik typed in this drawing, paper mm, by
    /// kind (docs/adr/0205 §2): none
    /// is the project's height of the kind. Another drawing opened forgets
    /// them (`Memory::forget_heights`).
    pub heights: Heights,
    /// Yazı's angle in degrees (`TextTool.angle`).
    pub text_angle: f64,
    /// Yazı's Hiza (none: the left of the baseline), Genişlik, Zemin and
    /// Artır (`TextTool.align`, `.widthFactor`, `.mask`, `.increment`; docs/adr/0145 §6).
    pub text_align: Option<kentos_commands::TextAlign>,
    pub text_width_factor: f64,
    pub text_mask: bool,
    pub text_increment: bool,
    /// Eğri boyunca yazı's Hiza and Konum as one alignment (`TextAlongTool.align`, docs/adr/0196 §4).
    pub along_align: kentos_commands::TextAlign,
    /// Dördüncü köşe's Çıktı: the four corners as an area, else the fourth as a point
    /// (`FourthCornerTool.area`, docs/adr/0197 §4).
    pub fourth_area: bool,
    /// Menzil halkaları's Aralık (metres), Sayı and Işın (`RangeRingsTool.spacing`,
    /// `.count`, `.rays`; docs/adr/0197 §4).
    pub ring_spacing: f64,
    pub ring_count: u32,
    pub ring_rays: u32,
    /// Plan yolu's kind (an index of `plan_road::ROAD_KINDS`), each kind's
    /// width, the kerbs and the median (metres, 0 none) and Eksen
    /// (`PlanRoadTool.kind`, `.widths`, `.kerb`, `.median`, `.axis`; docs/adr/0198 §2).
    pub road_kind: u8,
    pub road_widths: [f64; 3],
    pub road_kerb: f64,
    pub road_median: f64,
    pub road_axis: bool,
    /// Yol's width (metres), kind (an index of `ZoningRoadKind::ALL`) and turning circle at a free end (metres, 0
    /// none), docs/adr/9255.
    pub plan_road_width: f64,
    pub plan_road_kind: u8,
    /// Yol ızgarası's block length and depth, m (between the roads' edges), and whether it draws roads on its border.
    pub plan_grid_length: f64,
    pub plan_grid_depth: f64,
    pub plan_grid_edges: bool,
    /// Whether Yol and Yol ızgarası place each road's width sign on the active layer.
    pub plan_road_signs: bool,
    /// Whether Yol düzenle trims the parcels a wider road cuts into.
    pub plan_trim_parcels: bool,
    /// Whether Yol ends a road at a point that meets a road or the plan boundary (“Değince bitir”); off until tried in
    /// the real window (plan/imar.md).
    pub plan_road_finish_on_touch: bool,
    /// Yol düzenle's sidewalk, median and bicycle lane, m (docs/adr/9255 §46); below 0: left as the road has it, 0:
    /// taken away.
    pub plan_road_sidewalk: f64,
    pub plan_road_median: f64,
    pub plan_road_cycle: f64,
    /// Parsellere böl's frontage, m, its rows (1 or 2), its remainder (an index of `plan_parcels::REMAINDERS`) and whether
    /// the edge nearest the cursor is the front.
    pub plan_parcel_frontage: f64,
    /// Parsellere böl's parcel area, m²; 0: by the frontage.
    pub plan_parcel_area: f64,
    /// Whether Parsellere böl widens the strips at a block end that faces a road (a corner parcel's front garden).
    pub plan_parcel_corner: bool,
    /// Whether Parsellere böl lays out by the box method (docs/adr/9255 §51) instead of strips.
    pub plan_parcel_box: bool,
    /// Whether Parsellere böl lays out by the skeleton method (docs/adr/9255 §54); before the box method.
    pub plan_parcel_skeleton: bool,
    pub plan_parcel_rows: u8,
    pub plan_parcel_remainder: u8,
    pub plan_parcel_near: bool,
    pub plan_road_turn: f64,
    /// Plandaki yeri's part (an index of `plan_part::PARTS`); none chosen yet: the plan's boundary while it has none.
    pub plan_part: Option<u8>,
    /// Kullanım's use: an index of the profile's use list, `plan_use::NO_USE` for Kullanımsız; none chosen yet: the first
    /// use the plan's level offers.
    pub plan_use: Option<u8>,
    /// Yapılaşma koşulu's brush.
    pub plan_conditions: crate::plan_conditions::Kept,
    /// Kavşak temizle's Ada köşesi and Kaldırım köşesi, metres (0: not
    /// rounded; `RoadJunctionsTool.ada`, `.kerb`; docs/adr/0198 §3).
    pub junction_ada: f64,
    pub junction_kerb: f64,
    /// Refüj kapat's Uç: half circles, else straight (`MedianCloseTool.round`, docs/adr/0198 §4).
    pub median_round: bool,
    /// Çok satırlı yazı's line spacing (`ParagraphTextTool.lineSpacing`, docs/adr/0182 §4): 1 none.
    pub paragraph_spacing: f64,
    /// Kılavuz's arrowhead (none: the filled triangle), its size in the
    /// note's height (none: 1; docs/adr/0205 §7) and Zemin (`LeaderTool.arrow`,
    /// `.arrowSize`, `.mask`; docs/adr/0146 §7); its height is its own kind's.
    pub leader_arrow: Option<kentos_commands::LeaderArrow>,
    pub leader_arrow_size: Option<f64>,
    pub leader_mask: bool,
    /// Tarama's and Çoklu tara's pattern (an index into the core's
    /// `tools::hatch::choices`), its Ölçek and Açı (degrees), İkinci renk
    /// (0xRRGGBB) and Ters, whether the region is found by the line work
    /// rather than a closed object, whether closed objects inside are left
    /// out, whether the hatch follows its objects and whether texts and
    /// inserts are left open (`HatchTool.choice`, `.scale`, `.angle`,
    /// `.color2`, `.inverted`, `.byLines`, `.islands`, `.assoc`, `.texts`;
    /// docs/adr/0186 §4).
    pub hatch_choice: usize,
    pub hatch_scale: f64,
    pub hatch_angle: f64,
    pub hatch_color2: u32,
    pub hatch_inverted: bool,
    pub hatch_by_lines: bool,
    pub hatch_islands: bool,
    /// Adalar's third state, İç içe: the islands' insides hatched again (docs/adr/0329 §1).
    pub hatch_nested: bool,
    /// Boşluk: the line work's gaps Tarama closes, metres (docs/adr/0329 §3).
    pub hatch_gap: f64,
    pub hatch_assoc: bool,
    /// Taramayı düzenle's mode (`hatch_edit::Mode::ALL`'s place) and Biçim (docs/adr/0329 §4).
    pub hatch_edit_mode: u8,
    pub hatch_recreate_polyline: bool,
    pub hatch_texts: bool,
    /// docs/adr/0331: a project pattern chosen (its place among the project's; none: the library's choice), Ölçek of
    /// the drawing instead of the paper, the origin's rule (0 the world's, 1 bottom left, 2 bottom right, 3 top left,
    /// 4 top right, 5 the middle, 6 a point) and its point, the boxes of every region at once, Ölçekli.
    pub hatch_user: Option<u16>,
    /// A spatial plan legend's hatch chosen (`plan_hatches()`' place, docs/adr/9382); none: the library's choice.
    pub hatch_plan: Option<u16>,
    /// Arka plan of the next hatches, 0xRRGGBB (docs/adr/9382); none: no background.
    pub hatch_background: Option<u32>,
    pub hatch_world: bool,
    pub hatch_origin: u8,
    pub hatch_origin_at: Option<kentos_geometry_core::Vec2>,
    pub hatch_origin_across: bool,
    pub hatch_annotative: bool,
    /// docs/adr/0332 §1: Saydamlık (0 to 0.9) and Sıra (`hatch_options::ORDERS`' place) of the next hatches.
    pub hatch_transparency: f64,
    pub hatch_order: u8,
    /// Kullanıcı tanımlı and Renk (docs/adr/9372): lines a given distance apart in the drawing, and the hatch's colour.
    pub hatch_spaced: crate::hatch_options::Spaced,
    /// Alan kesiştir's Kaynakları sil, Alan çıkar's Çıkarılanları sil and
    /// İçine tıklayarak alan's Adalar (`AreaIntersectTool.erase`,
    /// `AreaSubtractTool.eraseCutters`, `BoundaryTool.islands`).
    pub area_intersect_erase: bool,
    pub area_subtract_erase: bool,
    pub boundary_islands: bool,
    /// Tek nesne of Alan birleştir, kesiştir and çıkar: the result one
    /// multi-part area (`AreaTools.oneObject`, docs/adr/0143).
    pub area_one_object: bool,
    /// Ölçülendirme's style, its linear direction lock in degrees (0 ΔY, 90 ΔX;
    /// none: from where the line is placed) and whether an angle is measured
    /// from its vertex (`DimensionTool.mode`, `.lock`, `.byVertex`).
    pub dimension_mode: DimensionMode,
    pub dimension_lock: Option<f64>,
    pub dimension_by_vertex: bool,
    /// Koordinat's axis lock in degrees (0 its Y, 90 its X; none: from the
    /// cursor) and Yay uzunluğu's Kısmi (`DimensionTool.ordinateLock`,
    /// `.arcPartial`; docs/adr/0147 §7).
    pub ordinate_lock: Option<f64>,
    pub arc_partial: bool,
    /// Semt's and Eğim's Kenardan: an edge clicked gives the two points
    /// (`DimensionTool.byEdge`; docs/adr/0147 §7).
    pub dimension_by_edge: bool,
    /// Ölçülendirme's Zemin (Z): the value written over the drawing's
    /// background (`DimensionTool.mask`; docs/adr/0147 §7).
    pub dimension_mask: bool,
    /// Sadeleştir's tolerance, metres (docs/adr/0140). Tüm köşeleri yuvarla and
    /// Tüm köşelere pah keep their values in `fillet_radius` and `chamfer`,
    /// as the one-corner tools do.
    pub simplify_tolerance: f64,
    /// Parçala's part count (Eşit parçalara) and piece length, metres (Uzunluktan).
    pub split_parts: u32,
    pub split_length: f64,
    /// Ara nokta's part count, and the distances (metres) and ratios last typed.
    pub between_parts: u32,
    pub between_distances: Values,
    pub between_ratios: Values,
    /// Kesişim noktası's last distance, metres, offered by Enter (docs/adr/0140).
    pub meeting_distance: f64,
    /// The newest aligned or linear dimension written, by its persistent id:
    /// where Zincir ölçü and Baz ölçü start when none is clicked.
    pub last_dimension: Option<kentos_domain::Uuid>,
    /// The text style Yazı, Çok satırlı yazı and Metin dosyası yerleştir
    /// write in, and the dimension style of every dimension tool, by their
    /// ids (docs/adr/0183 §4); none: Standart. A style the project no
    /// longer has is Standart.
    pub text_style: Option<kentos_domain::Uuid>,
    pub dimension_style: Option<kentos_domain::Uuid>,
    /// Wall dimension tool preferences; paper spacing stays in mm, never drawing units.
    pub wall_dimensions_gap_mm: f64,
    pub wall_dimensions_rows: u8,
    pub wall_dimensions_centers: bool,
    /// Kenarlar → Bütün kenarlar (docs/adr/0700); a façade's or a space's Dört yan (docs/adr/0729).
    pub wall_dimensions_around: bool,
    /// Kaynak türü: a wall's edge (0), a façade (1), a space (2) (docs/adr/0729 §7).
    pub wall_dimensions_mode: u8,
    /// A façade's or a space's direction square to its source's longest edge, and its walls' cores measured.
    pub wall_dimensions_across: bool,
    pub wall_dimensions_core: bool,
    /// Pafta ölçekleri (docs/adr/0730 §1): the sheets' scales, ascending, the unused places 0; Sığmayan yazı → Yerinde.
    pub wall_dimensions_scales: [f64; 8],
    pub wall_dimensions_keep_tight: bool,
    /// İç ölçü zinciri's choices (docs/adr/0711 §5): every line of a wall, a column's ends (0), centres (1) or
    /// nothing (2), the overall dimension.
    pub interior_skins: bool,
    pub interior_columns: u8,
    pub interior_total: bool,
    /// Mutfak dizisi's module width, countertop depth (metres) and wall cabinets (docs/adr/0706).
    pub casework_module: f64,
    pub casework_depth: f64,
    pub casework_upper: bool,
    /// Mutfak dizisi's Biçim (corners: 0 straight, 1 an L, 2 a U) and Köşe (docs/adr/0727 §7).
    pub casework_corners: u8,
    pub casework_corner: kentos_commands::CaseworkCorner,
    /// Aks ağı's spacings across x and y, its extension (metres), its columns and their width and depth
    /// (docs/adr/0707).
    pub grid_system_x: Values,
    pub grid_system_y: Values,
    pub grid_system_extension: f64,
    pub grid_system_columns: bool,
    pub grid_system_column: (f64, f64),
    /// Duvar's width (metres), justification, base line offset and style (`wall::style_key` of its id; none: no
    /// style) (docs/adr/0339 §6).
    pub wall_width: f64,
    pub wall_justify: kentos_commands::WallJustify,
    pub wall_offset: f64,
    pub wall_style: Option<u64>,
    /// Duvar's Kapanınca mahal (docs/adr/8022): a loop closed with Kapat writes its room's space too, one undo step.
    pub wall_room: bool,
    /// Giydirme cephe's largest panel width and height (its mullions' and transoms' largest spacing, metres;
    /// docs/adr/8070 §7).
    pub curtain_spacing: f64,
    pub curtain_rows: f64,
    /// Katman anahtarı (docs/adr/8008): Mimari objects go on their kinds' EK-4 layers instead of the active one.
    /// KentOS Mimari turns it on at start.
    pub layer_keys: bool,
    /// Çizgiden duvar's Çiftler, Kaynağı koru and its pairs' widest wall, metres (docs/adr/0339 §6).
    pub wall_pairs: bool,
    /// Opt-in closed contour conversion; never changes Each/Pairs defaults.
    pub wall_contours: bool,
    pub wall_keep_sources: bool,
    pub wall_pair_max: f64,
    /// Ötele's “İki yana” (both sides) and “Kaynağı sil” (delete the source).
    pub offset_both: bool,
    pub offset_erase: bool,
    /// Yol boyunca dizi's count, spacing (metres), whether the spacing rules
    /// (the count then fills the path) and whether the copies turn along it.
    pub path_count: u32,
    pub path_spacing: f64,
    pub path_by_spacing: bool,
    pub path_align: bool,
    /// Mesafe ölç's “Sabit ilk nokta” (every point is measured from the first),
    /// Alan hesapla's “İçine tıkla” (a click inside a closed region measures
    /// it) and Daireyle seç's “Kesişen” (touching objects are selected too;
    /// docs/adr/0141).
    pub measure_fixed: bool,
    pub area_inside: bool,
    pub circle_crossing: bool,
    /// Çokgenle seç's mode: İçindekiler, Kesişenler or Dışındakiler
    /// (docs/adr/0187 §2).
    pub polygon_select: kentos_geometry_core::store::polygon::PolygonMode,
    /// Benzerini seç's criteria (docs/adr/0187 §4): all on at first.
    pub similar: crate::select_similar::Criteria,
    /// The path tools' İzle: the next segments follow the visible line work
    /// (docs/adr/0161 §1).
    pub trace: bool,
    /// Z ile çiz (docs/adr/9407 §4, decision 35): Çizgi, Çoklu çizgi and Kapalı alan write their new objects with Zs,
    /// each vertex the Z of what it snapped to or the working elevation; off at start, the objects as before.
    pub draw_z: bool,
    /// The path tools' Akış and its step, metres: the pointer leaves a vertex
    /// every step it goes (docs/adr/0161 §3).
    pub stream: bool,
    pub stream_step: f64,
    /// Çoklu çizgi's Genişlik, metres: every edge's start and end width; 0 none
    /// (docs/adr/0258 §2). Kept for the session.
    pub polyline_width: f64,
    /// Genişlik's end width, metres (docs/adr/0288): the next edge tapers from `polyline_width` to it, the ones
    /// after keep it.
    pub polyline_width_end: f64,
    /// The arc Yay wrote last when it was given clockwise (docs/adr/0289): its slot. Its way ends at its stored
    /// start, so Devam goes on from there: from the last point given.
    pub arc_drawn_back: Option<u32>,
    /// Kopyala's Kip (docs/adr/0291): one copy, then the tool leaves; kept for the session.
    pub copy_single: bool,
    /// The last displacement Taşı or Kopyala used (docs/adr/0291), east, north and up (0 when none was typed, docs/adr/9407
    /// decision 34): Yer değiştirme's Enter.
    pub last_displacement: Option<[f64; 3]>,
    /// Aynala's Yazılar (docs/adr/0292; DXF's MIRRTEXT): the texts turn with the mirror instead of staying
    /// readable; the tool and the grip mode share it for the session.
    pub mirror_text_mirrored: bool,
    /// Buda's and Uzat's Uzantılar (docs/adr/0294): the boundaries bound along their
    /// extensions too; the two tools share it for the session.
    pub trim_edge_mode: bool,
    /// NURBS eğrisi's method (control points, else fit points) and degree
    /// (docs/adr/0259 §6), kept for the session.
    pub nurbs_control: bool,
    pub nurbs_degree: u32,
    /// Eğriyi düzenle's Çoklu çizgiye çevir tolerance, metres (docs/adr/0303), kept for the session.
    pub curve_tolerance: f64,
    /// Özellik kopyala's switches turned off, one bit each (docs/adr/0304), kept for the session.
    pub match_off: u16,
    /// Çizimi temizle's tolerance, metres, and options (docs/adr/0305), kept for the session.
    pub cleanup_tolerance: f64,
    pub cleanup_overlaps: bool,
    pub cleanup_end_to_end: bool,
    pub cleanup_straight: bool,
    pub cleanup_ignore_look: bool,
    /// Patlat's density of an exploded curve (docs/adr/0308), kept for the session: the way (0 deviation, 1 count,
    /// 2 step) and each way's value.
    pub explode_way: u8,
    pub explode_count: u32,
    pub explode_step: f64,
    pub explode_deviation: f64,
    /// Maske's options (docs/adr/0310 §5), kept for the session: its frame hidden (shown
    /// at first), and Nesne: an area clicked becomes a mask.
    pub wipeout_no_frame: bool,
    pub wipeout_object: bool,
    /// Denetle's options (docs/adr/0306), kept for the session: repair, remove the unused text and dimension styles.
    pub audit_fix: bool,
    pub audit_purge_text: bool,
    pub audit_purge_dims: bool,
    /// Blok ekle's block, scale, turn in degrees and mirror
    /// (`BlockInsertTool.block`, `.scale`, `.rotation`, `.mirror`; docs/adr/0144).
    pub block_insert: Option<kentos_commands::BlockId>,
    pub block_scale: f64,
    /// Blok ekle's own y factor (docs/adr/0315 §3); none: the x one.
    pub block_y_scale: Option<f64>,
    pub block_rotation: f64,
    pub block_mirror: bool,
    /// Blok ekle's Boyut (docs/adr/9375): the block's size read as paper millimetres at the drawing scale.
    pub block_paper: bool,
    /// Blok ekle's Ölçekli (docs/adr/9385): a block sized on paper follows the drawing scale.
    pub block_annotative: bool,
    /// Blok ekle's Duvara hizala (docs/adr/0702): near a wall's face the block stands on it, its x along it.
    pub block_to_wall: bool,
    /// Sembol yerleştir's symbol, size, unit, turn and form (docs/adr/9377).
    pub symbol_place: crate::symbol_place::Kept,
    /// İmar sembolü's kind, size and turn (docs/adr/9378).
    pub zoning_sign: crate::zoning_sign::Kept,
    /// Topolojik temizlik's tolerance, metres, and its four works
    /// (`TopologyTool.tolerance`, `.works`; docs/adr/0148 §3).
    pub topology_tolerance: f64,
    pub topology_works: kentos_geometry_core::ops::topology::TopoWorks,
    /// Toplu alan's Adalar and the attribute its labels go to
    /// (`PolygonizeTool.islands`, `.attribute`; docs/adr/0151 §3, §4).
    pub polygonize_islands: bool,
    pub polygonize_attribute: Name,
    /// Nokta's Ad, Kod and Kot: the next point's name (it moves on by
    /// Artır), the points' code and elevation; Köşelere nokta starts from
    /// the name and gives its code (`SurveyPointTool.next`, `.code`, `.z`;
    /// docs/adr/0152 §2, §5).
    pub point_name: Name,
    pub point_code: Name,
    pub point_z: Option<f64>,
    /// Nokta's Katman (docs/adr/9364): the active layer (true) instead of the drawing's standard Nokta layer, as chosen
    /// for the session; without that layer the points go to the active one anyway.
    pub point_active: bool,
    /// Etiketleri yazıya çevir's Örtüşenler de, Zemin, Katman (the active
    /// layer instead of the text layer) and Nesneye bağlı
    /// (`LabelsToTextTool.every`, `.mask`, `.active`, `.linked`; docs/adr/0175 §3).
    pub labels_every: bool,
    pub labels_mask: bool,
    pub labels_active: bool,
    pub labels_linked: bool,
    /// Koordinat yaz's Kollu, Yön, Şablon (empty: the project type's) and
    /// Basamak (none: the project's), and Köşelere koordinat yaz's Çizelge
    /// (`coordinateOptions`; docs/adr/0185 §5); its Yükseklik is `heights`'.
    pub coordinate_leader: bool,
    pub coordinate_direction: kentos_geometry_core::ops::coordinate_labels::Direction,
    pub coordinate_template: Name,
    pub coordinate_decimals: Option<u8>,
    pub coordinate_schedule: bool,
    /// Nokta hesapla's Km ve sapma: the route's first km, metres
    /// (`PointCalcTool.kmStart`; docs/adr/0188 §2).
    pub calc_km_start: f64,
    /// Km yaz's options (`StationLabelTool`'s statics; docs/adr/0189): Aralık
    /// and Başlangıç (metres of km), Yazı's side (none: no text), İşaret,
    /// Enkesit's half width and Nokta's offset (metres; 0 and none: none),
    /// Uçlar; its Yükseklik is `heights`'.
    pub station_interval: f64,
    pub station_start: f64,
    pub station_text: Option<kentos_geometry_core::ops::stationing::Side>,
    pub station_tick: bool,
    pub station_section: f64,
    pub station_point: Option<f64>,
    pub station_ends: bool,
    /// Orta hat's options (`centerlineOptions`; docs/adr/0190): Adım
    /// (metres) and Zincir.
    pub centerline_step: f64,
    pub centerline_chain: bool,
    /// Resim ekle's Bağlı and Resmi kırp's Çokgen (docs/adr/0192 §5).
    pub image_linked: bool,
    pub image_clip_polygon: bool,
    /// Kırpma çerçevesi's view by its place among the named views (docs/adr/0789 §2): the one the Görünümler window
    /// chose for it; taken once.
    pub view_crop: Option<usize>,
    /// Ağ analizi's tools (docs/adr/0209 §10):
    /// the network last chosen by its id (empty: the first of the tool's
    /// kind), the cost by its name (empty or one the network lacks:
    /// Uzunluk), Sıra; Hizmet alanı's breaks for each kind of cost (length,
    /// speed, field; empty: the kind's own), Yön (toward the facilities),
    /// Biçim (rings), Birleşik's opposite (one area each), Kenar payı
    /// (metres) and Çizgiler; Şebeke izleme's Tür.
    pub network: Name,
    pub network_cost: Name,
    pub network_reorder: kentos_geometry_core::ops::network::Reorder,
    /// Saat (docs/adr/0521 §4): the time of day the network tools ask at, minutes; none, every hour alike.
    pub network_time: Option<u32>,
    /// Araç profili and Tarih (docs/adr/0567): the vehicle (a profile's name; empty, none) and the day (days since
    /// 1970-01-01) the network tools ask for.
    pub network_profile: Name,
    pub network_day: Option<i64>,
    pub network_breaks: [Values; 3],
    pub network_toward: bool,
    pub network_rings: bool,
    pub network_separate: bool,
    pub network_trim: f64,
    pub network_lines: bool,
    /// Hizmet alanı writes its approximate areas (the second round's T35): off, only the reached ways.
    pub network_areas: bool,
    pub network_trace: kentos_geometry_core::ops::network::TraceKind,
    /// Gölge's place typed, time zone, day and hours (docs/adr/8177 §3.3).
    pub sun_shadow: crate::shadow_tool::Kept,
}

impl Memory {
    /// Another drawing opened: the heights typed in the last one are
    /// forgotten, the new one's annotations take its own project's
    /// (docs/adr/0205 §2).
    pub fn forget_heights(&mut self) {
        self.heights = Heights::default();
    }

    /// Nokta's name series, code and height, taken from the memory (UR2-060: one drawing's series, code and measured
    /// height went on in another's points): a drawing set aside keeps them, another starts with none.
    pub fn take_point(&mut self) -> (Name, Name, Option<f64>) {
        let kept = (self.point_name, self.point_code, self.point_z);
        (self.point_name, self.point_code, self.point_z) = (Name::EMPTY, Name::EMPTY, None);
        kept
    }

    /// A drawing's Nokta memory back (its tab in front again).
    pub fn give_point(&mut self, (name, code, z): (Name, Name, Option<f64>)) {
        (self.point_name, self.point_code, self.point_z) = (name, code, z);
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self {
            circle_radius: 0.0,
            rect_rotation: 0.0,
            rect_corners: Corners::Sharp,
            polygon_sides: 6,
            polygon_inscribed: true,
            offset_distance: 1.0,
            offset_through: false,
            offset_approximate: false,
            offset_tolerance: 1e-4,
            corner_trim: true,
            fillet_radius: None,
            chamfer: None,
            join_tolerance: 0.001,
            join_chain: false,
            lengthen_mode: LengthenMode::Dynamic,
            lengthen_delta: 1.0,
            lengthen_percent: 100.0,
            lengthen_total: 10.0,
            lengthen_delta_angle: None,
            lengthen_total_angle: None,
            array_rows: 2,
            array_cols: 3,
            array_dx: 10.0,
            array_dy: 10.0,
            array_associative: false,
            polar_count: 6,
            polar_fill: 360.0,
            polar_rotate: true,
            align_scale: false,
            xline_angle: 0.0,
            parallel_left: 5.0,
            parallel_right: 5.0,
            parallel_axis: true,
            parallel_area: false,
            donut_inner: 0.5,
            donut_outer: 1.0,
            cloud_rect: true,
            cloud_arc_mm: 8.0,
            divide_parts: 4,
            divide_step: 10.0,
            divide_by_step: false,
            divide_block: None,
            divide_align: true,
            divide_ends: kentos_commands::DivideEnds::None,
            divide_start: None,
            heights: Heights::default(),
            text_angle: 0.0,
            text_align: None,
            text_width_factor: 1.0,
            text_mask: false,
            text_increment: false,
            along_align: kentos_commands::TextAlign::BottomCenter,
            fourth_area: false,
            ring_spacing: 5.0,
            ring_count: 3,
            ring_rays: 0,
            road_kind: 0,
            road_widths: [10.0, 5.0, 2.5],
            road_kerb: 0.0,
            // The spatial plans regulation's narrowest traffic road in a development area (m.26/6-c).
            plan_road_width: 10.0,
            plan_road_kind: 0,
            plan_grid_length: 100.0,
            plan_grid_depth: 40.0,
            plan_grid_edges: false,
            plan_road_signs: true,
            plan_trim_parcels: true,
            plan_road_finish_on_touch: false,
            plan_road_sidewalk: -1.0,
            plan_road_median: -1.0,
            plan_road_cycle: -1.0,
            plan_parcel_frontage: 15.0,
            plan_parcel_area: 0.0,
            plan_parcel_corner: false,
            plan_parcel_box: false,
            plan_parcel_skeleton: false,
            plan_parcel_rows: 2,
            plan_parcel_remainder: 0,
            plan_parcel_near: false,
            plan_road_turn: 0.0,
            plan_part: None,
            plan_use: None,
            plan_conditions: crate::plan_conditions::Kept::default(),
            road_median: 0.0,
            road_axis: false,
            junction_ada: 5.0,
            junction_kerb: 8.0,
            median_round: true,
            paragraph_spacing: 1.0,
            leader_arrow: None,
            leader_arrow_size: None,
            leader_mask: false,
            hatch_choice: kentos_geometry_core::tools::hatch::DEFAULT_CHOICE,
            hatch_scale: 1.0,
            hatch_angle: 0.0,
            hatch_spaced: crate::hatch_options::Spaced::OFF,
            hatch_color2: 0xFF_FF_FF,
            hatch_inverted: false,
            hatch_by_lines: false,
            hatch_islands: true,
            hatch_nested: false,
            hatch_gap: 0.0,
            hatch_assoc: true,
            hatch_edit_mode: 0,
            hatch_recreate_polyline: false,
            // UR-004: texts and inserts are left open unless asked otherwise, so a hatch never runs over words.
            hatch_texts: true,
            hatch_user: None,
            hatch_plan: None,
            hatch_background: None,
            hatch_world: false,
            hatch_origin: 0,
            hatch_origin_at: None,
            hatch_origin_across: false,
            hatch_annotative: false,
            hatch_transparency: 0.0,
            hatch_order: 0,
            area_intersect_erase: false,
            area_subtract_erase: false,
            boundary_islands: true,
            area_one_object: false,
            dimension_mode: DimensionMode::Aligned,
            dimension_lock: None,
            dimension_by_vertex: false,
            ordinate_lock: None,
            arc_partial: false,
            dimension_by_edge: false,
            dimension_mask: false,
            simplify_tolerance: 0.01,
            split_parts: 4,
            split_length: 10.0,
            between_parts: 4,
            between_distances: Values::default(),
            between_ratios: Values::default(),
            meeting_distance: 10.0,
            last_dimension: None,
            text_style: None,
            dimension_style: None,
            wall_dimensions_gap_mm: 7.5,
            wall_dimensions_rows: 3,
            wall_dimensions_centers: false,
            wall_dimensions_around: false,
            wall_dimensions_mode: 0,
            wall_dimensions_across: false,
            wall_dimensions_core: false,
            wall_dimensions_scales: [0.0; 8],
            wall_dimensions_keep_tight: false,
            interior_skins: false,
            interior_columns: 0,
            interior_total: false,
            casework_module: kentos_commands::DEFAULT_CASEWORK_MODULE,
            casework_depth: kentos_commands::DEFAULT_CASEWORK_DEPTH,
            casework_upper: false,
            casework_corners: 0,
            casework_corner: kentos_commands::CaseworkCorner::Blind,
            grid_system_x: Values::default(),
            grid_system_y: Values::default(),
            grid_system_extension: kentos_commands::DEFAULT_GRID_EXTENSION,
            grid_system_columns: false,
            grid_system_column: (0.3, 0.5),
            wall_width: kentos_commands::DEFAULT_WALL_WIDTH,
            wall_justify: kentos_commands::WallJustify::Center,
            wall_offset: 0.0,
            wall_room: false,
            // KentOS's own common panel size (docs/adr/8070 §7).
            curtain_spacing: 1.5,
            curtain_rows: 1.2,
            wall_style: None,
            layer_keys: false,
            wall_pairs: false,
            wall_contours: false,
            wall_keep_sources: false,
            wall_pair_max: kentos_commands::DEFAULT_PAIR_WIDTH,
            offset_both: false,
            offset_erase: false,
            path_count: 5,
            path_spacing: 10.0,
            path_by_spacing: false,
            path_align: true,
            measure_fixed: false,
            area_inside: false,
            circle_crossing: false,
            polygon_select: kentos_geometry_core::store::polygon::PolygonMode::Inside,
            similar: crate::select_similar::Criteria::ALL,
            trace: false,
            draw_z: false,
            stream: false,
            stream_step: 1.0,
            polyline_width: 0.0,
            polyline_width_end: 0.0,
            arc_drawn_back: None,
            copy_single: false,
            last_displacement: None,
            mirror_text_mirrored: false,
            trim_edge_mode: false,
            nurbs_control: false,
            nurbs_degree: 3,
            curve_tolerance: 0.01,
            match_off: 0,
            cleanup_tolerance: kentos_commands::CLEANUP_TOLERANCE,
            cleanup_overlaps: true,
            cleanup_end_to_end: false,
            cleanup_straight: true,
            cleanup_ignore_look: false,
            explode_way: 0,
            wipeout_no_frame: false,
            wipeout_object: false,
            explode_count: 24,
            explode_step: 1.0,
            explode_deviation: kentos_commands::EXPLODE_DEVIATION,
            audit_fix: true,
            audit_purge_text: false,
            audit_purge_dims: false,
            block_insert: None,
            block_scale: 1.0,
            block_y_scale: None,
            block_rotation: 0.0,
            block_mirror: false,
            block_paper: false,
            block_annotative: false,
            symbol_place: crate::symbol_place::Kept::default(),
            zoning_sign: crate::zoning_sign::Kept::default(),
            block_to_wall: false,
            topology_tolerance: crate::topology::FIRST_TOLERANCE,
            topology_works: crate::topology::FIRST_WORKS,
            polygonize_islands: true,
            polygonize_attribute: Name::new(crate::polygonize::FIRST_ATTRIBUTE)
                .unwrap_or(Name::EMPTY),
            point_name: Name::EMPTY,
            point_code: Name::EMPTY,
            point_z: None,
            point_active: false,
            labels_every: false,
            labels_mask: false,
            labels_active: false,
            labels_linked: false,
            coordinate_leader: true,
            coordinate_direction: kentos_geometry_core::ops::coordinate_labels::Direction::Auto,
            coordinate_template: Name::EMPTY,
            coordinate_decimals: None,
            coordinate_schedule: false,
            calc_km_start: 0.0,
            station_interval: crate::station_labels::FIRST_INTERVAL,
            station_start: 0.0,
            station_text: Some(kentos_geometry_core::ops::stationing::Side::Left),
            station_tick: true,
            station_section: 0.0,
            station_point: None,
            station_ends: true,
            centerline_step: crate::centerline::FIRST_STEP,
            centerline_chain: true,
            image_linked: false,
            image_clip_polygon: false,
            view_crop: None,
            network: Name::EMPTY,
            network_cost: Name::EMPTY,
            network_reorder: kentos_geometry_core::ops::network::Reorder::None,
            network_time: None,
            network_profile: Name::EMPTY,
            network_day: None,
            network_breaks: [Values::default(); 3],
            network_toward: false,
            network_rings: false,
            network_separate: false,
            network_trim: crate::network::FIRST_TRIM,
            network_lines: false,
            network_areas: true,
            network_trace: kentos_geometry_core::ops::network::TraceKind::Connected,
            sun_shadow: crate::shadow_tool::Kept::DEFAULT,
        }
    }
}
