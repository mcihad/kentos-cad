//! What a tool is and what it gets. The host feeds
//! pointer events and typed text; the tool changes the drawing only through
//! the document and says what to draw as [`Preview`] data.

use kentos_commands::AnnotationKind;
use kentos_domain::Document;
use kentos_geometry_core::entity::Shape as GeomShape;
use kentos_geometry_core::geometry::Bounds;
use kentos_geometry_core::store::snap::{SnapHit, SnapKind};
use kentos_geometry_core::tools::point_input::Tracking;
use kentos_num::round_half_up;

use crate::Vec2;
use crate::format::Format;
use crate::log::{Level, Line};
use crate::object_tracking::{Aids, ObjectTracking};
use crate::prompt::Prompt;
use crate::select::SelectBox;
use crate::selection::Selection;
use crate::spatial::Spatial;

/// A transient typed preview. This never writes or changes remembered values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputPreview {
    #[default]
    Off,
    Ready,
    Invalid,
}

/// Where the pointer is, as a tool sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointer {
    /// The world point it stands for (x east, y north): the object snap's
    /// point when one applies, else `raw`.
    pub world: Vec2,
    /// The world point under it, through the view's float64 camera, before snapping.
    pub raw: Vec2,
    /// Logical pixels from the drawing area's top-left corner.
    pub screen: [f64; 2],
    /// Shift held: turns ortho over for this point, and adds to the selection.
    pub shift: bool,
    /// The object snap `world` came from. A snapped point is exact: ortho and
    /// polar tracking never move it.
    pub snap: Option<SnapHit>,
    /// `world` is where object tracking locked the cursor (no snap under it):
    /// exact as a snap is (docs/adr/0085).
    pub tracked: bool,
    /// The platform's command key held (Ctrl; ⌘ on macOS): a click selects the sub-object it falls on
    /// (docs/adr/0276).
    pub ctrl: bool,
}

impl Pointer {
    /// The pointer at `raw`, on `snap`'s point when there is one.
    pub fn new(raw: Vec2, screen: [f64; 2], shift: bool, snap: Option<SnapHit>) -> Self {
        Self {
            world: snap.map_or(raw, |s| s.point),
            raw,
            screen,
            shift,
            snap,
            tracked: false,
            ctrl: false,
        }
    }

    /// With the platform's command key held or not.
    pub fn with_ctrl(mut self, ctrl: bool) -> Self {
        self.ctrl = ctrl;
        self
    }

    /// On the point object tracking locked the cursor to, when there is no
    /// snap.
    pub fn tracked(mut self, lock: Option<Vec2>) -> Self {
        if let (None, Some(p)) = (self.snap, lock) {
            self.world = p;
            self.tracked = true;
        }
        self
    }
}

/// The view a tool works through (docs/adr/8054 §8: the viewer core's, re-exported).
pub use kentos_scene_query::view::View;

/// Where Seç asks the data layers for rows ([`ViewChange::DataSelect`]), in the drawing's units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DataRegion {
    /// A click: the row under `at` within `reach`.
    Point { at: Vec2, reach: f64 },
    /// A box between two corners: every row wholly inside it, or every row meeting it (`crossing`).
    Box { a: Vec2, b: Vec2, crossing: bool },
}

/// A change of the view a tool asks for (docs/adr/0056): Kaydır drags it,
/// Pencere yakınlaştır fits a box. The host's camera takes the changes, in order, right
/// after the call that made them.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewChange {
    /// The view follows the pointer by logical pixels, right and down.
    Pan { dx: f64, dy: f64 },
    /// This world box as large as it fits, `padding` logical pixels in from the edges (`camera.fit`).
    Fit { bounds: Bounds, padding: f64 },
    /// A text field over the drawing where the text will start (Yazı); the host gives back what was typed
    /// with [`Tool::text_typed`].
    Text(TextField),
    /// The paragraph editor at a multi-line text's box (Çok satırlı yazı,
    /// docs/adr/0182 §4); the host gives back what was written with
    /// [`Tool::paragraph_typed`].
    Paragraph(ParagraphField),
    /// The point a window asked for (Çizimden, [`crate::pick::PickPoint`],
    /// docs/adr/0070), or none when the user left without one.
    Picked(Option<Vec2>),
    /// Objects picked for a window's field ([`crate::pick_objects::PickObjects`],
    /// docs/adr/0088): kept (the selection holds them), or left (Esc).
    PickedObjects(bool),
    /// A copy for the host's clipboard (Taban noktasıyla kopyala, [`crate::copy_base`], docs/adr/0309).
    Copied(Box<kentos_commands::Clip>),
    /// Blok oluştur's base point ([`crate::block_define`], docs/adr/0144): the
    /// host opens the window that names a block of the selected objects.
    DefineBlock(Vec2),
    /// Blok ekle's point for a block with attribute definitions
    /// ([`crate::block_insert`], docs/adr/0144 §7): the host asks their
    /// values and gives them back with [`Tool::values_given`].
    AttributeValues(kentos_commands::BlockId),
    /// Metin dosyası yerleştir's file ([`crate::text_file`], docs/adr/0145 §6):
    /// the host picks one and gives back its name and bytes with [`Tool::file_given`].
    OpenTextFile,
    /// Resim ekle's picture ([`crate::image_insert`], docs/adr/0192 §5): the
    /// host picks a PNG or JPEG and gives it back read with [`Tool::image_given`].
    OpenImageFile,
    /// A table to place from the cursor, its top left corner at the origin
    /// (Köşelere koordinat yaz's Çizelge, docs/adr/0185 §1): the host runs
    /// Tablo ekle's placement ([`crate::table_place::TablePlace`]) with it
    /// under this name.
    PlaceTable(Box<kentos_commands::EntityGeometry>, &'static str),
    /// Koordinat oku's point (docs/adr/0204 §8): the host reads the values
    /// of the shown rasters under it and says them once read.
    RasterValues(Vec2),
    /// Nokta bulutu XYZ sor's place (docs/adr/0207 §7): the host reads the
    /// shown clouds' nearest point within `reach` (world units) of `at` at
    /// full resolution, says it and gives it back with [`Tool::cloud_found`].
    CloudQuery { at: Vec2, reach: f64 },
    /// A question to one of the project's networks (Ağ analizi's tools,
    /// docs/adr/0209 §12): the host's network thread builds the network when
    /// it must and answers off the interface's thread, with
    /// [`Tool::network_answered`].
    Network(Box<crate::network::NetworkAsk>),
    /// A network analysis that wrote or chose its result (docs/adr/9334): the host keeps it in İşlemler's history, as a
    /// processing tool's run.
    Ran(Box<crate::network::AnalysisRun>),
    /// A command the host runs for the tool, as a click on its button would
    /// (Ağ analizi's tools open Ağlar with G, docs/adr/0209 §10).
    Command(&'static str),
    /// Bilgi's card (docs/adr/0225 §5): the object it shows and the drawing's
    /// point it was clicked at, or none (closed).
    InfoCard(Option<(kentos_domain::Slot, Vec2)>),
    /// The objects under Bilgi's click, the card's first (docs/adr/9145), and the click's reach (world units): the card
    /// says how many and goes to the next with [`Tool::info_shown`]; the host asks the shown data layers' rows under the
    /// same click within the reach, counted with them (docs/adr/9167). Pushed before the click's
    /// [`ViewChange::InfoCard`].
    InfoHits(Vec<kentos_domain::Slot>, f64),
    /// Bilgi's click on no object of the drawing (docs/adr/9101 §6): the host
    /// asks the shown data layers' tables for the row under `at` within
    /// `reach` (world units), shows its card and gives the row back with
    /// [`Tool::data_found`].
    DataInfo { at: Vec2, reach: f64 },
    /// Seç's click on no object of the drawing, or its box (docs/adr/9103 §5): the host takes the rows of the data
    /// layers being edited under it into the drawing and adds their objects to the selection; a data layer that is not
    /// being edited (the active one) selects its rows in its table. The selection the tool left stays.
    DataSelect(DataRegion),
    /// Konumdan adres's place (docs/adr/0229 §13): the host looks for its
    /// address in the Adres tab's source and shows it there.
    AddressAt(Vec2),
    /// The view's twist (Görünümü döndür, docs/adr/0285 §2): the angle of the
    /// screen's x axis from the world's x, counter-clockwise, radians; the
    /// view turns about its middle.
    Twist(f64),
    /// The shape an extension's map tool asked for ([`crate::capture::Capture`], plan/eklenti.md ADIM 19), or none
    /// when the user left without one.
    Captured(Option<crate::capture::Shape>),
    /// A selecting step left objects of other layers out while Otomatik seçim is off (docs/adr/0622 §5): the host
    /// says so where it is seen and offers to turn Otomatik seçim on. In a Mimari drawing every object sits on its
    /// tool's layer, so with it off a click selected nothing and only a cut status line said why (19 November 2026).
    LayerLeftOut,
}

/// Where a text field opens and how its text will look: its start, height in
/// metres and angle in degrees counter-clockwise from east, which point of
/// the text `at` is and its letters' width factor (docs/adr/0145), and what
/// it opens with, selected (Yazı's Artır).
#[derive(Clone, Debug, PartialEq)]
pub struct TextField {
    pub at: Vec2,
    pub height: f64,
    pub rotation: f64,
    pub align: Option<kentos_commands::TextAlign>,
    pub width_factor: f64,
    pub initial: Option<String>,
    /// What the empty field shows, and the hint under it; none: Yazı's.
    pub placeholder: Option<&'static str>,
    pub hint: Option<&'static str>,
    /// Enter in the empty field answers with an empty text (Kılavuz: the
    /// arrow without a note, docs/adr/0146 §7); otherwise it is as Esc.
    pub empty: bool,
    /// The text style's face it will have (docs/adr/0183 §2); none for Standart.
    pub face: kentos_commands::TextFace,
}

/// Where the paragraph editor opens and how its text will look (docs/adr/0182
/// §4): its point (the box's top left; the text's alignment the top's left),
/// height in metres, turn in degrees, box width (none: the lines end at their
/// breaks), line spacing (none: 1) and mask.
#[derive(Clone, Debug, PartialEq)]
pub struct ParagraphField {
    pub at: Vec2,
    pub height: f64,
    pub rotation: f64,
    pub box_width: Option<f64>,
    pub line_spacing: Option<f64>,
    pub mask: bool,
    /// The text style's face and width factor it will have (docs/adr/0183
    /// §2); none and none for Standart.
    pub face: kentos_commands::TextFace,
    pub width_factor: Option<f64>,
}

/// One value an option offers in its menu (Yazı's Hiza, docs/adr/0145 §6;
/// a style, docs/adr/0183 §4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionChoice {
    pub label: String,
    /// What typing it after the option's key gives (“sağ üst”): the command
    /// history says it.
    pub typed: String,
    /// Its icon's name; none for a list of names (the styles).
    pub icon: Option<&'static str>,
    /// A wide sample drawn in its menu instead of the icon (a hatch
    /// pattern's, docs/adr/0186 §11); a colour written `#rrggbb` is a swatch
    /// before its name instead (a zoning use's, docs/adr/9255 §12).
    pub preview: Option<&'static str>,
    pub checked: bool,
    /// A command the host runs instead of choosing (“Yazı stilleri…” opens
    /// its window); none for a value.
    pub command: Option<&'static str>,
}

/// The pointer's look over the drawing while a tool runs:
/// the drawing's crosshair for a point, a shorter one with a pick box for
/// an object, or an open hand for Kaydır. The host draws the crosshair.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cursor {
    /// A point is wanted.
    #[default]
    Cross,
    /// An object is wanted: the select tool, Sil, Tarama, the edge tools and
    /// Sahneden seç.
    Pick,
    Grab,
}

/// Drafting aids that change where a point goes, and what a click picks
/// (the typed settings' `drafting.*` and `snap.*`, docs/adr/0023, 0029).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Draft {
    pub ortho: bool,
    /// Dik açı (`drafting.rightAngle`, docs/adr/0166 §4): from the tool's
    /// second edge on, each edge square to the one before.
    pub right_angle: bool,
    /// Polar tracking's step in degrees; `None` when it is off.
    pub polar: Option<f64>,
    /// How near a click must be to a point to be that point (kenet yarıçapı), logical pixels.
    pub snap_aperture: f64,
    /// Object snap is on (F3, `drafting.snap`).
    pub snap: bool,
    /// The snap kinds that apply, as `SnapKind::bit`s (`snap.*`, see [`snap_kinds`]).
    pub snap_kinds: u32,
    /// Karelaj's spacings, east (Y) and north (X), metres (`snap.gridEast`,
    /// `snap.gridNorth`, docs/adr/0163 §1).
    pub snap_grid: [f64; 2],
    /// The drawing's user coordinate system, origin and angle (docs/adr/0261
    /// §4): Karelaj's nodes are on its axes. The host keeps it with the
    /// drawing's settings; none: the world's.
    pub ucs: Option<(Vec2, f64)>,
    /// The object being drawn is snapped to too (`snap.self`, §3).
    pub snap_self: bool,
    /// The screen scales snapping works between, as 1:N denominators
    /// (`snap.scaleMin`, `snap.scaleMax`; 0 no limit, §5).
    pub snap_scale: [f64; 2],
    /// How near a click must be to an object to pick it (`drafting.pickAperture`), logical pixels.
    pub pick_aperture: f64,
    /// Object tracking is on (Shift+F3, `drafting.tracking`, docs/adr/0085).
    pub tracking: bool,
    /// Topological editing is on (`drafting.topology`, docs/adr/0160): a
    /// grip puts the shared corners and edges of the objects around it right
    /// with the object it edits.
    pub topology: bool,
    /// Points count as shared corners too (Noktalar da, `drafting.topologyPoints`).
    pub topology_points: bool,
    /// A neighbour on a locked layer stops the edit (Kilitli komşuda durdur, `drafting.topologyStopOnLocked`,
    /// docs/adr/1261) instead of the shared boundary splitting.
    pub topology_stop_on_locked: bool,
    /// The overlap control (`drafting.overlap`, docs/adr/0162 §1): a new
    /// area drawn by its outline loses what overlaps its neighbours.
    pub overlap: Overlap,
    /// The colour new objects take (the ribbon's Renk): one of the drawing colours (`ink`, `#E5484D`
    /// …) or an object template's (docs/adr/0176 §3), explicit in the
    /// product command's input (CMD-07); `None`: the layer's (“Katmana göre”).
    pub color: Option<DraftColor>,
    /// The line weight new objects drawn with lines take, mm (the ribbon's
    /// Kalınlık; docs/adr/0139); `None`:
    /// the layer's (“Katmana göre”).
    pub line_weight: Option<f64>,
    /// The line type new objects drawn with lines take (the ribbon's Çizgi
    /// tipi; docs/adr/0260 §2); `None`: the layer's (“Katmana göre”).
    pub line_type: Option<kentos_commands::LineType>,
    /// How a geographic second system's values are written
    /// (`display.geographic`, docs/adr/0167 §1).
    pub geographic: crate::second::Notation,
    /// Seçim süzgeci (`drafting.selectFilter`, docs/adr/0187 §5): the kinds
    /// that may be selected, as [`crate::selectable::bit`]s; `None` while the
    /// filter is off.
    pub select_kinds: Option<u32>,
    /// Yerleşmeyen etiketleri göster (`graphics.unplacedLabels`, docs/adr/0212
    /// §4): the label tools take the unplaced labels it draws.
    pub unplaced_labels: bool,
    /// The tools' options the program running them offers (docs/adr/0802): a
    /// module's program leaves out what is not its work; every one here.
    pub offers: Offers,
}

/// A tool option only some programs offer (docs/adr/0802): KentOS Mimari, a
/// building on its own coordinates, has no survey's; KentOS GIS no blocks'
/// and no polyline widths'; neither has Z ile çiz (docs/adr/9407 decision
/// 35). The desktop leaves its program's out of
/// [`Draft::offers`] (module_surfaces.rs); kentos-cad, the headless server,
/// Python, MCP and the shared traces offer every one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolOption {
    /// Ölçülendirme's Semt (T, docs/adr/0147).
    Bearing,
    /// Nokta's Ad (A) and Kod (K), and its question where a point already is
    /// (docs/adr/0152): a building's points have neither.
    PointNames,
    /// Çizgi's recorded measurements: a polar point typed writes Kayıtlı
    /// uzunluk and Kayıtlı semt (docs/adr/0180).
    Recorded,
    /// Blocks: Böl's Blok (B), with its Nokta (N) and Hizala (H) (docs/adr/0299).
    Blocks,
    /// A polyline's widths: Çoklu çizgi's Genişlik (E, docs/adr/0258) and the
    /// grip menu's Kenar genişliği… (docs/adr/0288).
    Widths,
    /// Çizgi's, Çoklu çizgi's and Kapalı alan's Z ile çiz (Z, docs/adr/9407 §4, decision 35): the new object's
    /// dimension is the user's choice. A building's elements take their Zs from the storey; a data layer's objects
    /// take theirs from its geometry column, whatever the program.
    DrawZ,
}

impl ToolOption {
    pub const ALL: [ToolOption; 6] = [
        ToolOption::Bearing,
        ToolOption::PointNames,
        ToolOption::Recorded,
        ToolOption::Blocks,
        ToolOption::Widths,
        ToolOption::DrawZ,
    ];

    const fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// The tool options a program offers (docs/adr/0802): every one but those
/// left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offers(u8);

impl Offers {
    /// Every option: kentos-cad's and every host's but a module's program.
    pub const ALL: Offers = Offers((1 << ToolOption::ALL.len()) - 1);

    /// Every option but `left_out`.
    pub fn without(left_out: &[ToolOption]) -> Offers {
        Offers(left_out.iter().fold(Self::ALL.0, |bits, o| bits & !o.bit()))
    }

    /// Whether `option` is offered.
    pub fn has(self, option: ToolOption) -> bool {
        self.0 & option.bit() != 0
    }
}

impl Default for Offers {
    fn default() -> Self {
        Self::ALL
    }
}

impl Default for Draft {
    /// The defaults: ortho and polar off, an 11 px snap aperture,
    /// snapping on with its default kinds (all but nearest and the
    /// additions of docs/adr/0163), a 1 m Karelaj, the object being drawn
    /// snapped to, every scale, a 5 px pick
    /// aperture, topological editing off, the layer's colour and weight
    /// (app/state.ts, the settings schema).
    fn default() -> Self {
        Self {
            ucs: None,
            ortho: false,
            right_angle: false,
            polar: None,
            snap_aperture: 11.0,
            snap: true,
            snap_kinds: default_snap_kinds(),
            snap_grid: [1.0, 1.0],
            snap_self: true,
            snap_scale: [0.0, 0.0],
            pick_aperture: 5.0,
            tracking: true,
            topology: false,
            topology_points: false,
            topology_stop_on_locked: false,
            overlap: Overlap::Allow,
            color: None,
            line_type: None,
            line_weight: None,
            geographic: crate::second::Notation::Dms,
            select_kinds: None,
            unplaced_labels: false,
            offers: Offers::ALL,
        }
    }
}

/// The overlap control's modes (`drafting.overlap`, docs/adr/0162 §1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Overlap {
    /// Serbest: a new area is written as drawn.
    #[default]
    Allow,
    /// Kendi katmanında önle: the visible areas of its own layer.
    Layer,
    /// Seçili katmanlarda önle: those of the chosen layers ([`Context::overlap_layers`]).
    Layers,
}

impl Overlap {
    /// The setting's value: `allow`, `layer` or `layers` (anything else: Serbest).
    pub fn parse(value: &str) -> Overlap {
        match value {
            "layer" => Overlap::Layer,
            "layers" => Overlap::Layers,
            _ => Overlap::Allow,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Overlap::Allow => "allow",
            Overlap::Layer => "layer",
            Overlap::Layers => "layers",
        }
    }
}

/// The snap kinds the settings turn on, as `SnapKind::bit`s, where the endpoint setting also brings
/// quadrants (its text says so: “dairelerin çeyrek noktaları”). `on` reads
/// a `snap.*` setting.
pub fn snap_kinds(on: impl Fn(&str) -> bool) -> u32 {
    let mut kinds = 0;
    for (key, kind) in [
        ("snap.endpoint", SnapKind::Endpoint),
        ("snap.midpoint", SnapKind::Midpoint),
        ("snap.center", SnapKind::Center),
        ("snap.node", SnapKind::Node),
        ("snap.endpoint", SnapKind::Quadrant),
        ("snap.intersection", SnapKind::Intersection),
        ("snap.perpendicular", SnapKind::Perpendicular),
        ("snap.nearest", SnapKind::Nearest),
        ("snap.tangent", SnapKind::Tangent),
        ("snap.centroid", SnapKind::Centroid),
        ("snap.extension", SnapKind::Extension),
        ("snap.parallel", SnapKind::Parallel),
        ("snap.grid", SnapKind::Grid),
        ("snap.insertion", SnapKind::Insertion),
    ] {
        if on(key) {
            kinds |= kind.bit();
        }
    }
    kinds
}

/// The snap kinds on at first, as the settings schema has them: all but
/// nearest and the additions of docs/adr/0163.
pub fn default_snap_kinds() -> u32 {
    snap_kinds(|key| {
        !matches!(
            key,
            "snap.nearest" | "snap.centroid" | "snap.extension" | "snap.parallel" | "snap.grid"
        )
    })
}

/// Metres of paper per logical pixel at 96 dpi (0.26458 mm): the one rule (`kentos_geometry_core::scale`).
use kentos_geometry_core::scale::METRES_PER_PX;

/// The view's screen scale as the status bar shows it, the N of 1:N, from
/// the metres one logical pixel spans.
pub fn screen_scale(metres_per_px: f64) -> f64 {
    round_half_up(metres_per_px / METRES_PER_PX)
}

/// A colour new objects take, as a product command writes it: a theme token
/// (`ink`) or a hex (`#E5484D`, with alpha `#E5484D80`). At most nine ASCII
/// bytes, so [`Draft`] stays `Copy`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DraftColor {
    len: u8,
    bytes: [u8; DraftColor::MAX_BYTES],
}

impl DraftColor {
    const MAX_BYTES: usize = 9;

    /// The colour, or `None` for a text longer than nine bytes or not ASCII
    /// (no colour a command takes is).
    pub fn new(text: &str) -> Option<Self> {
        if text.len() > Self::MAX_BYTES || !text.is_ascii() {
            return None;
        }
        let mut bytes = [0; Self::MAX_BYTES];
        bytes[..text.len()].copy_from_slice(text.as_bytes());
        Some(Self {
            len: text.len() as u8,
            bytes,
        })
    }

    pub fn as_str(&self) -> &str {
        // Written from ASCII in `new`: always UTF-8.
        std::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or_default()
    }
}

impl std::fmt::Debug for DraftColor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.as_str())
    }
}

impl Draft {
    /// The current colour as a command's input takes it (CMD-07); `None`:
    /// the layer's.
    pub fn color_text(&self) -> Option<String> {
        self.color.map(|c| c.as_str().to_owned())
    }

    /// Whether snapping works at screen scale 1:`n` (docs/adr/0163 §5):
    /// not nearer than `snap.scaleMin`, not farther than `snap.scaleMax`, 0
    /// no limit. Out of it no snap shows, a one-shot snap neither.
    pub fn snap_in_range(&self, n: f64) -> bool {
        let [min, max] = self.snap_scale;
        (min <= 0.0 || n >= min) && (max <= 0.0 || n <= max)
    }

    /// What rests acquire at screen scale 1:`n` (docs/adr/0085, 0163 §2):
    /// tracking points while tracking is on; ends' extensions and edges'
    /// directions while snapping takes Uzantı and Paralel there.
    pub fn aids(&self, n: f64) -> Aids {
        let snapping = self.snap && self.snap_in_range(n);
        Aids {
            tracking: self.tracking,
            extension: snapping && self.snap_kinds & SnapKind::Extension.bit() != 0,
            parallel: snapping && self.snap_kinds & SnapKind::Parallel.bit() != 0,
        }
    }
}

/// The rectangle tool's corners: sharp, rounded
/// by a radius (Köşe yuvarla) or cut by a distance (Pah).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Corners {
    Sharp,
    Fillet(f64),
    Chamfer(f64),
}

/// Uzat-kısalt's mode: the moving end
/// follows the mouse, or every clicked end changes by a difference, a
/// percentage or to a total length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthenMode {
    Dynamic,
    Delta,
    Percent,
    Total,
}

/// Ölçülendirme's style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DimensionMode {
    #[default]
    Aligned,
    Linear,
    Angular,
    Radius,
    Diameter,
    /// Koordinat, Yay uzunluğu, Kırıklı yarıçap, Semt and Eğim (docs/adr/0147 §7).
    Ordinate,
    ArcLength,
    Jogged,
    Azimuth,
    Slope,
}

/// A picture file the host read for Resim ekle (docs/adr/0192 §5): its
/// name, its path (to link it; none where the host has none), its project
/// library image (`library`'s one item) and that item's id (to embed it),
/// its size in pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageFile {
    pub name: String,
    pub path: Option<String>,
    pub id: String,
    pub library: kentos_commands::ProjectStyles,
    pub width: u32,
    pub height: u32,
}

// The short texts and number lists [`Memory`] keeps (kept.rs).
pub use crate::kept::{Name, Values};
// What the tools keep from one run to the next (tool_memory.rs).
pub use crate::tool_memory::Memory;

/// A project's user coordinate system as the shared core's frame (docs/adr/0261 §1).
pub fn frame_of(
    settings: &kentos_commands::ProjectSettings,
) -> kentos_geometry_core::tools::ucs::Frame {
    match settings.ucs {
        Some(u) => {
            kentos_geometry_core::tools::ucs::Frame::new(Vec2::new(u.origin.x, u.origin.y), u.angle)
        }
        None => kentos_geometry_core::tools::ucs::Frame::WORLD,
    }
}

/// What a tool works with during one call.
pub struct Context<'a> {
    /// The open drawing: the only way a tool changes anything.
    pub doc: &'a mut Document,
    pub view: &'a dyn View,
    pub draft: Draft,
    /// Messages for the user, newest last; the host shows them.
    pub log: &'a mut Vec<Line>,
    /// The geometry store, in step with the document when the call began
    /// (docs/adr/0029): what a click picks.
    pub spatial: &'a Spatial,
    /// The selection: the select tool changes it, the erase tool deletes it.
    pub selection: &'a mut Selection,
    /// What the drawing tools remember between runs.
    pub memory: &'a mut Memory,
    /// Changes of the view the tool asks for (Kaydır, Pencere yakınlaştır):
    /// the host applies them after the call.
    pub view_changes: &'a mut Vec<ViewChange>,
    /// Object tracking's points and lock (docs/adr/0085): a typed distance
    /// goes along the line the cursor is locked to.
    pub tracking: &'a ObjectTracking,
    /// Shift is held now: what a selecting tool finds is added to the
    /// selection instead of replacing it (docs/adr/0141). A pointer event
    /// carries it too ([`Pointer::shift`]); this is for Enter and the like.
    pub shift: bool,
    /// Seçili katmanlarda önle's layers, by id (docs/adr/0162 §1): the
    /// session's, not a setting (settings hold no lists).
    pub overlap_layers: &'a [String],
    /// The digitizing locks (docs/adr/0166): what holds the next point. The
    /// session lets one-shot locks go when the tool's reference moves; the
    /// tools read them through [`crate::points`]'s cursor rule.
    pub locks: &'a mut crate::locks::LockState,
    /// The object template being drawn with (docs/adr/0176 §3): what every
    /// object the tool writes takes besides its geometry; none while the
    /// tool runs by itself.
    pub template: Option<&'a crate::templates::Stamp>,
    /// Etkin kat (docs/adr/0713): the level new walls, columns, stairs and ramps go on, one of the drawing's; none: no
    /// level (a project without levels, or Katsız chosen).
    pub level: Option<&'a str>,
    /// The last write the architectural bonds refused (docs/adr/0790 §2), with its bonds in the way: the host shows it
    /// with its way through (Bağı kaldır, Bu iki bağı kaldır) until a write goes through or it is closed.
    pub refused: &'a mut Option<kentos_commands::CommandError>,
    /// The last measurement, for the host's box (docs/adr/9328): Mesafe ölç, Alan hesapla, Açı ölç and Koordinat oku
    /// set it as they say it in the log.
    pub measured: &'a mut Option<crate::measured::Measurement>,
}

impl Context<'_> {
    pub fn format(&self) -> Format {
        Format::of(self.doc.settings())
    }

    /// Etkin kat as a new architectural object's input takes it (docs/adr/0713, CMD-07); none without one. An axis's:
    /// an axis has no tadilat durumu (a building element's is [`Self::new_arch`]).
    pub fn level_arch(&self) -> Option<kentos_commands::ArchInfo> {
        self.level.map(|id| kentos_commands::ArchInfo {
            level: Some(id.to_owned()),
            ..Default::default()
        })
    }

    /// The tadilat durumu a new building element takes (docs/adr/8039 §3): the state of the view it is drawn in.
    /// Mevcut durum and Yıkım planı draw the building as it stands (Mevcut), Yeni durum and Tadilat projesi the works
    /// (İlave); Tümü none.
    pub fn drawn_phase(&self) -> Option<kentos_commands::ArchPhase> {
        use kentos_commands::{ArchPhase, PhaseView};
        match self
            .doc
            .settings()
            .arch
            .as_ref()
            .and_then(|a| a.phase_view)
            .unwrap_or_default()
        {
            PhaseView::All => None,
            PhaseView::Existing | PhaseView::Demolition => Some(ArchPhase::Existing),
            PhaseView::Proposed | PhaseView::Renovation => Some(ArchPhase::New),
        }
    }

    /// `arch` with [`Self::drawn_phase`] (docs/adr/8039 §3): what a tool that chooses its own level writes.
    pub fn phased(
        &self,
        arch: Option<kentos_commands::ArchInfo>,
    ) -> Option<kentos_commands::ArchInfo> {
        let Some(phase) = self.drawn_phase() else {
            return arch;
        };
        Some(kentos_commands::ArchInfo {
            phase: Some(phase),
            ..arch.unwrap_or_default()
        })
    }

    /// Etkin kat and the view's tadilat durumu as a new building element's input takes them (docs/adr/0713, 3039
    /// §3): a wall, column, stair, ramp, room, block drawn in Yeni durum is İlave; none without either.
    pub fn new_arch(&self) -> Option<kentos_commands::ArchInfo> {
        self.phased(self.level_arch())
    }

    /// A new annotation's height of `kind` on paper, mm: what its tool was
    /// given in this drawing, else the project's (docs/adr/0205 §2).
    pub fn annotation_mm(&self, kind: AnnotationKind) -> f64 {
        self.memory
            .heights
            .get(kind)
            .unwrap_or_else(|| self.doc.settings().annotation_mm(kind))
    }

    /// The session's memory as a tool's prompt shows it: every kind's
    /// height resolved (typed in this drawing, else the project's).
    pub fn seen_memory(&self) -> Memory {
        let mut m = *self.memory;
        for kind in AnnotationKind::ALL {
            m.heights.set(kind, Some(self.annotation_mm(kind)));
        }
        m
    }

    /// The same in the drawing at the plot scale, metres (`mm / 1000 ×
    /// scale`, the expression every tool writes with).
    pub fn annotation_height(&self, kind: AnnotationKind) -> f64 {
        kentos_commands::paper_height(
            self.annotation_mm(kind),
            self.view
                .paper_scale()
                .unwrap_or(self.doc.settings().plot_scale),
        )
    }

    /// The symbol a new object takes: its object template's (docs/adr/0176
    /// §3); none without one.
    pub fn template_symbol(&self) -> Option<String> {
        self.template.and_then(|t| t.symbol.clone())
    }

    /// The label a new object takes: its object template's; none without one.
    pub fn template_label(&self) -> Option<String> {
        self.template.and_then(|t| t.label.clone())
    }

    /// The attributes a new object takes: its object template's, the tool's
    /// own (`own`: Nokta's Kod) over them; none when both are empty.
    pub fn template_attrs(
        &self,
        own: Option<std::collections::BTreeMap<String, String>>,
    ) -> Option<std::collections::BTreeMap<String, String>> {
        let mut attrs = self.template.map(|t| t.attrs.clone()).unwrap_or_default();
        attrs.extend(own.unwrap_or_default());
        (!attrs.is_empty()).then_some(attrs)
    }

    /// The point `distance` along the tracking line the cursor is locked to
    /// (a typed distance while tracking); none when
    /// the cursor is on no single line.
    pub fn track_along(&self, distance: f64) -> Option<Vec2> {
        self.tracking.along(distance)
    }

    /// The drawing's user coordinate system (docs/adr/0261 §1): the world's
    /// without one.
    pub fn frame(&self) -> kentos_geometry_core::tools::ucs::Frame {
        frame_of(self.doc.settings())
    }

    /// How far the UCS's x axis is turned from east, degrees (docs/adr/0261 §4):
    /// a new hatch's pattern angle is from it.
    pub fn ucs_degrees(&self) -> f64 {
        (self.frame().angle * 180.0) / kentos_num::PI
    }

    /// Typed point text: an absolute, relative or
    /// polar point, or a distance along the tracking line or toward
    /// `cursor`; its lengths and coordinates typed in the project's unit
    /// (docs/adr/0165 §2), a polar angle in its type's way and angle unit (§4),
    /// all in the drawing's UCS (docs/adr/0261 §4); the point in the world.
    pub fn typed_point(
        &self,
        text: &str,
        last: Option<Vec2>,
        cursor: Option<Vec2>,
    ) -> Option<Vec2> {
        let format = self.format();
        // Relative input is measured from a reference point, when one is set (docs/adr/0166 §5).
        let last = self.locks.reference.or(last);
        kentos_geometry_core::tools::ucs::point_from_text_framed(
            text,
            last,
            cursor,
            |d| self.track_along(d),
            |v| format.to_metres(v),
            format.angles(),
            &self.frame(),
        )
    }

    /// A typed length (a distance, a radius, a tolerance, an elevation) in
    /// the project's unit, in metres; none for no
    /// number. Counts, angles, factors and paper millimetres are read with
    /// `parse_number`.
    pub fn typed_length(&self, text: &str) -> Option<f64> {
        // Feet and inches with their marks in any project (docs/adr/0262 §3).
        let format = self.format();
        kentos_geometry_core::tools::point_text::parse_length(text)
            .map(|l| l.metres(|n| format.to_metres(n)))
    }

    pub(crate) fn say(&mut self, level: Level, text: impl Into<String>) {
        self.log.push(Line::new(level, text));
    }

    /// The world length the pick aperture spans at this zoom: the aperture over the camera's scale.
    pub(crate) fn pick_tolerance(&self) -> f64 {
        self.view.world_length(self.draft.pick_aperture)
    }
}

/// Whether the tool stays after a confirm, or the session goes back to idle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Stay,
    Exit,
}

/// A measurement shown beside the cursor.
#[derive(Clone, Debug, PartialEq)]
pub struct Tag {
    /// The cursor's world point; the host places the tag below-right of it.
    pub at: Vec2,
    pub lines: Vec<String>,
}

/// The colour a preview part is drawn in, from the theme:
/// the accent, the danger colour (what a trim takes away, a vertex to go) or
/// the snap colour (a corner's reach).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Accent,
    Danger,
    Snap,
}

/// A line of a draft: the circle,
/// the arc or the rectangle that would be written, a dashed guide circle.
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    /// World points, curves already tessellated by the shared core.
    pub pts: Vec<Vec2>,
    pub closed: bool,
    /// Dash and gap, logical pixels; solid when none.
    pub dash: Option<[f32; 2]>,
    /// Logical pixels.
    pub width: f32,
    pub tone: Tone,
}

impl Stroke {
    /// A solid 1 px line.
    pub fn solid(pts: Vec<Vec2>, closed: bool) -> Self {
        Self {
            pts,
            closed,
            dash: None,
            width: 1.0,
            tone: Tone::Accent,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn dashed(pts: Vec<Vec2>, closed: bool, dash: [f32; 2]) -> Self {
        Self {
            dash: Some(dash),
            ..Self::solid(pts, closed)
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

/// What the running tool wants drawn over the drawing; the drawing itself
/// does not change until a confirm (ADR 0018, “Önizleme”). World
/// coordinates; arcs already tessellated by the shared core.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preview {
    /// The shape so far with the cursor's segment, open.
    pub path: Vec<Vec2>,
    /// The closed shape (dashed, lightly filled) once it has three corners.
    pub ring: Option<Vec<Vec2>>,
    /// Helper lines, dashed: to a point given before an arc's end, and the like.
    pub guides: Vec<[Vec2; 2]>,
    /// Lines of the draft (docs/adr/0032).
    pub strokes: Vec<Stroke>,
    /// Points marked with a 9 px square: the objects picked for a tangent circle.
    pub squares: Vec<Vec2>,
    /// Points marked with a 7 px square, solid: points and texts among a
    /// modify tool's ghosts (docs/adr/0037).
    pub marks: Vec<Vec2>,
    pub tag: Option<Tag>,
    /// The tag's colour: the danger colour where it names what goes.
    pub tag_tone: Tone,
    /// Marks at points, drawn 2 px wide: a corner found under the cursor, a
    /// vertex to add or remove (docs/adr/0047).
    pub markers: Vec<Marker>,
    /// A polar tracking ray the cursor is locked to.
    pub tracking: Option<Tracking>,
    /// Filled areas: a corridor, a donut (docs/adr/0057).
    pub areas: Vec<Area>,
    /// Short texts beside points: the reference line's start “A” (docs/adr/0057).
    pub labels: Vec<Label>,
    /// The lines of a hatch to come, drawn faint (docs/adr/0062).
    pub hatch: Vec<[Vec2; 2]>,
    /// Texts to come, drawn faint as text objects are drawn (Etiketleri yazıya çevir, docs/adr/0175 §3).
    pub texts: Vec<TextGhost>,
    /// A table's words to come, drawn faint in its face (Tablo ekle's
    /// placement, docs/adr/0184 §3).
    pub cells: Vec<CellGhost>,
}

/// A table's cell to come: where its words' baseline starts, its words,
/// its height on the ground, bold (a heading row's), the table's face.
#[derive(Clone, Debug, PartialEq)]
pub struct CellGhost {
    pub at: Vec2,
    pub text: String,
    pub height: f64,
    pub bold: bool,
    pub face: kentos_commands::TextFace,
}

/// A text to come: where its alignment puts it, its text, its height on
/// the ground, its turn in degrees and its alignment (none: the left of its
/// baseline); over its mask; in its face (a style's, docs/adr/0183 §2) and
/// width factor.
#[derive(Clone, Debug, PartialEq)]
pub struct TextGhost {
    pub p: Vec2,
    pub text: String,
    pub height: f64,
    pub rotation: f64,
    pub align: Option<kentos_geometry_core::text::TextAlign>,
    pub mask: bool,
    pub face: kentos_commands::TextFace,
    pub width_factor: f64,
}

/// An area of a draft, filled in its tone and outlined: the outer ring, then
/// its holes (even-odd).
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    pub rings: Vec<Vec<Vec2>>,
    /// The fill's opacity over the tone's colour.
    pub fill: f32,
    /// The outline, logical pixels.
    pub width: f32,
    /// The outline's dash and gap, logical pixels; solid when none (a hatch's region, docs/adr/0062).
    pub dash: Option<[f32; 2]>,
    /// The fill's colour: the accent, or the snap colour for every other
    /// piece Alan böl would leave (docs/adr/0065).
    pub fill_tone: Tone,
}

/// A text at a world point, moved by a logical pixel offset (right and down).
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub at: Vec2,
    pub text: String,
    pub offset: [f32; 2],
    pub tone: Tone,
}

/// A mark at a world point, sized in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    pub at: Vec2,
    pub shape: MarkerShape,
    pub tone: Tone,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MarkerShape {
    /// A circle of this radius (the corner tools' 7 px ring).
    Ring(f32),
    /// An × this far from its centre (a vertex to remove).
    Cross(f32),
    /// A + this far from its centre (a vertex to add).
    Plus(f32),
    /// A 1 px circle of this radius (Böl's points to come; docs/adr/0057).
    Circle(f32),
    /// The right angle at a perpendicular's foot: an 8 px square corner, 1
    /// px, its sides towards these world points (docs/adr/0057).
    RightAngle { along: Vec2, up: Vec2 },
    /// A filled disc of this radius (Şebeke izleme's starts, docs/adr/0209 §10).
    Dot(f32),
    /// A filled 8 px disc with its number in the background's colour (En kısa yol's stops, docs/adr/0209 §10).
    Numbered(u32),
    /// A filled square this far from its centre (Şebeke izleme's valves to close, docs/adr/0209 §10).
    Square(f32),
}

/// An interactive tool.
pub trait Tool {
    /// The tool's id (`polygon`); its command is `tool.<id>`.
    fn id(&self) -> &'static str;
    /// The tool's name in the prompt (`Kapalı alan`).
    fn label(&self) -> &'static str;
    fn prompt(&self) -> Prompt;
    /// Points the running command has taken.
    fn point_count(&self) -> usize;
    /// Right after it starts, with what the session knows: the erase tool deletes the selection and leaves.
    /// Etkin kat changed under the running tool (docs/adr/0720 §4): it sees the context again, so its settings and
    /// its preview follow at once, the pointer resting where it was.
    fn level_changed(&mut self, _cx: &mut Context<'_>) {}
    /// The document changed without a pointer event (Undo/Redo, script or
    /// another editor). Refresh transient decorations without writing it.
    fn document_changed(&mut self, _cx: &Context<'_>) {}
    /// The card's answer wrote what this tool's write asked (docs/adr/9407 decision 17): it goes on as after its own
    /// write. It ends unless it says otherwise.
    fn answered(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    /// İşlemler › Geçmiş's Yeniden aç on a run this tool recorded with [`ViewChange::Ran`] (docs/adr/9334): its settings
    /// and inputs given back; false when the tool records no runs.
    fn reopen(
        &mut self,
        _values: &std::collections::BTreeMap<String, serde_json::Value>,
        _cx: &mut Context<'_>,
    ) -> bool {
        false
    }

    fn activate(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Stay
    }
    /// Whether object snaps apply while it runs.
    fn snaps(&self) -> bool {
        true
    }
    /// The point perpendicular and tangent snaps are taken from: the last
    /// point given.
    fn snap_from(&self) -> Option<Vec2> {
        None
    }
    /// The only layers (ids) its points snap to: an extension's map tool's `snapLayers` (docs/adr/8057 §9); none:
    /// every layer.
    fn snap_layers(&self) -> Option<Vec<String>> {
        None
    }
    /// The object being drawn, its points so far (not the segment to the
    /// cursor) as an open path: snapped to as one more object while
    /// `snap.self` is on (docs/adr/0163 §3).
    fn draft_path(&self) -> Option<GeomShape> {
        None
    }
    /// The unit direction the object being drawn travels at its last point
    /// (its last edge's; a path's tangent there): Sapma turns from it and
    /// Dik açı keeps square to it (docs/adr/0166 §1, §4). None before the first edge.
    fn travel(&self) -> Option<Vec2> {
        None
    }
    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>);
    /// The left button went down.
    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>);
    /// The left button came up.
    fn pointer_up(&mut self, _p: &Pointer, _cx: &mut Context<'_>) {}
    /// Native pointer capture was lost: drop a mouse gesture without applying
    /// it. Explicitly picked command points and values remain available.
    fn pointer_cancel(&mut self, _cx: &mut Context<'_>) {}
    /// Typed text: a coordinate, a number or an option. False when not understood.
    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool;
    /// Only opted-in tools see unfinished editor text. A readonly context
    /// makes an accidental semantic write impossible in this path.
    fn previews_input(&self) -> bool {
        false
    }
    fn preview_input(&mut self, _text: Option<&str>, _cx: &Context<'_>) -> InputPreview {
        InputPreview::Off
    }
    /// The values an option chooses between, for its chip and the right
    /// button's menu to offer as a menu (Yazı's Hiza, docs/adr/0145 §6); none: the chip sends the key.
    fn option_choices(&self, _key: &str) -> Vec<OptionChoice> {
        Vec::new()
    }
    /// Values for the active tool's separate settings pane, never the selection's properties.
    fn settings(&self, _format: &Format) -> Vec<crate::tool_settings::Setting> {
        Vec::new()
    }
    /// The keys of its `settings` the value field beside the cursor offers after the locks, in Tab's order
    /// (docs/adr/8018): Duvar's Kalınlık and Hiza. Each is written as the pane writes it (`configure`).
    fn cursor_settings(&self) -> &'static [&'static str] {
        &[]
    }
    /// The layer kind of what the tool writes (docs/adr/8008): the panel's Katman says its layer. None for a tool that
    /// writes no Mimari object, or keeps a layer choice of its own (Duvar ölçüleri's Ölçü katmanı).
    fn layer_kind(&self, _cx: &Context<'_>) -> Option<crate::arch_layer::Kind> {
        None
    }
    /// An explicit field commit (Enter/blur); typing a draft in the host writes nothing.
    fn configure(&mut self, _key: &str, _value: &str, _cx: &mut Context<'_>) -> bool {
        false
    }
    /// One of `option_choices(key)` chosen, as typing the key and then
    /// `typed`; false when this step takes none.
    fn choose_option(&mut self, _key: &str, _typed: &str, _cx: &mut Context<'_>) -> bool {
        false
    }
    /// Enter, Space or a quick right click.
    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow;
    /// Whether the tool takes a confirm at all. Kaydır and Pencere yakınlaştır take none: Enter and
    /// Space repeat the last command, a quick right click does what it does
    /// with no command running (docs/adr/0056).
    fn confirms(&self) -> bool {
        true
    }
    /// Whether this step asks for words (a style's name, docs/adr/0183 §4):
    /// Space types a space in the command line then, Enter alone confirms.
    fn takes_words(&self) -> bool {
        false
    }
    /// Whether this step asks for an angle as `<45` (Uzat-kısalt's arc angle, docs/adr/0298): the session then
    /// leaves `<` to the tool instead of locking the next point's direction (docs/adr/0166 §6).
    fn takes_angle(&self) -> bool {
        false
    }
    /// The pointer's look over the drawing while it runs.
    fn cursor(&self) -> Cursor {
        Cursor::Cross
    }
    /// Ctrl+Z while the tool runs: takes back its newest step and returns
    /// true, or false when nothing is pending and the drawing is undone instead.
    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool;
    /// The answer of a text field it asked for ([`ViewChange::Text`]): the
    /// typed text (Enter, a click elsewhere), or none (Esc).
    fn text_typed(&mut self, _text: Option<&str>, _cx: &mut Context<'_>) {}
    /// What its text field holds as it is typed (before Enter): a tool that shows what the value would do
    /// (Duvarın mesafesi's effects, docs/adr/0770 §3) reads it here.
    fn text_draft(&mut self, _text: &str, _cx: &mut Context<'_>) {}
    /// The answer of the paragraph editor it asked for
    /// ([`ViewChange::Paragraph`]): the text, its letter formats and its layout (Tamam; docs/adr/0324 §3),
    /// or none (Vazgeç).
    fn paragraph_typed(
        &mut self,
        _typed: Option<(
            &str,
            &[kentos_commands::TextRun],
            Option<&kentos_commands::ParagraphLayout>,
        )>,
        _cx: &mut Context<'_>,
    ) {
    }
    /// The file it asked for ([`ViewChange::OpenTextFile`]): its name and
    /// bytes, or none (the picker cancelled).
    fn file_given(&mut self, _file: Option<(&str, &[u8])>, _cx: &mut Context<'_>) {}
    /// The picture it asked for ([`ViewChange::OpenImageFile`]), read; none
    /// when the picker was cancelled or the file could not be read (said).
    fn image_given(&mut self, _file: Option<ImageFile>, _cx: &mut Context<'_>) {}
    /// The point XYZ sor's place found ([`ViewChange::CloudQuery`]), or none.
    fn cloud_found(&mut self, _found: Option<[f64; 3]>, _cx: &mut Context<'_>) {}
    /// The data layer's row found under Bilgi's click ([`ViewChange::DataInfo`]), as an object of no drawing, or none.
    fn data_found(&mut self, _found: Option<&kentos_commands::Entity>, _cx: &mut Context<'_>) {}
    /// The object Bilgi's card went to among the click's hits ([`ViewChange::InfoHits`], docs/adr/9145).
    fn info_shown(&mut self, _slot: kentos_domain::Slot, _cx: &mut Context<'_>) {}
    /// A network's answer to a question the tool asked ([`ViewChange::Network`]).
    fn network_answered(&mut self, _reply: crate::network::NetworkReply, _cx: &mut Context<'_>) {}
    /// The answer of the values it asked for ([`ViewChange::AttributeValues`]):
    /// the attributes to write (Yerleştir), or none (Vazgeç, Esc).
    fn values_given(
        &mut self,
        _values: Option<&std::collections::BTreeMap<String, String>>,
        _cx: &mut Context<'_>,
    ) {
    }
    /// Esc while the tool runs: it steps back (drops the object it picked,
    /// leaves a sub-step) and returns true, or false when it has nothing to
    /// drop and the session leaves it.
    fn cancel(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }
    fn preview(&self, format: &Format) -> Preview;
    /// The tool is done and leaves after the call that finished it (a click or typed text: a move written).
    fn finished(&self) -> bool {
        false
    }
    /// The selection box being drawn by a tool that picks objects itself
    /// (the modify tools before their points), for the host to show.
    fn select_box(&self) -> Option<SelectBox> {
        None
    }
    /// Whether the tool takes points computed elsewhere: the point
    /// calculator runs over it (docs/adr/0083).
    fn accepts_points(&self) -> bool {
        false
    }
    /// A computed point, as if clicked at this step: the same as a typed
    /// point, no ortho or polar applied. False
    /// when this step takes no point.
    fn accept_point(&mut self, _p: Vec2, _cx: &mut Context<'_>) -> bool {
        false
    }
    /// A tool run over a suspended command (the point calculator): the
    /// point it hands to that command once it has finished.
    fn computed(&self) -> Option<Vec2> {
        None
    }
    /// Whether the drawing shows the labels hidden by hand while it runs,
    /// faint (Etiketi gizle's Göster, docs/adr/0212 §4).
    fn shows_hidden_labels(&self) -> bool {
        false
    }
}
