//! Kapalı alan, Çoklu çizgi, Mesafe ölç, Alan hesapla, Parsel oluştur and
//! Bitişik alan: the web's `PathTool` with
//! its `closed`, `measureOnly` and `parcelLayer` flags and its `AdjoinTool`
//! (`adjoinTool.ts`), on its `PointInputTool` base (`drawTools.ts`), step for
//! step. One tool, six shapes (docs/adr/0021, 0027, 0067, 0162):
//!
//! - points come from clicks (ortho and polar tracking applied) and from
//!   typed text (the shared grammar, `point_text`);
//! - Y turns the next segments into arcs (continuing tangentially, or shaped
//!   once by Açı, Merkez, Yarıçap, İkinci nokta, Doğrultu), D back to lines;
//!   the arc pairs (docs/adr/0288): after an angle typed Merkez (M,
//!   the centre clicked) or Yarıçap (R, typed, then the chord's direction);
//!   after a centre Açı (A, typed) or Uzunluk (U, the chord typed, negative
//!   clockwise); after a radius typed Açı (A, then the chord's direction);
//!   Çoklu çizgi's Kapat (K) in arc mode closes with an arc tangent to the
//!   last edge; Genişlik (E) asks the start width, then the end width (Enter:
//!   the same), the next edge tapers and the ones after keep the end width,
//!   each edge keeping the widths it was drawn with (not in a program without
//!   a polyline's widths, KentOS GIS, docs/adr/0802);
//!   in line mode U continues the last direction by a typed length; G takes
//!   the last point back;
//! - closed: giving the first corner again closes and finishes the area:
//!   typed exactly, or clicked within the snap aperture once there are three
//!   corners; in arc mode the closing edge is the arc being drawn (ADR 0018);
//! - a confirm with enough points (3 closed, 2 open) writes one object in
//!   one undo step through a product command, as the web's tool does: a
//!   closed area through `cad.polygon.create` (docs/adr/0022), a polyline
//!   through `cad.polyline.create` (docs/adr/0027), a parcel through
//!   `cad.entities.create` on the parcel layer, numbered; the measuring
//!   shapes write nothing and say the length, or the area and perimeter;
//!   with fewer points it warns, writes nothing and starts over.
//!
//! Bitişik alan (docs/adr/0162 §3) draws an open path whose ends lie in or on
//! the neighbouring areas; the region it closes with them is written, filled
//! in the preview as the cursor goes (`adjoin`). With no region, Enter says
//! why and the path stays.
//!
//! İzle (İ, kept for the session; docs/adr/0161 §1) has the next segments
//! of line mode follow the visible line work: an unsnapped pointer within the
//! snap aperture of a line goes onto it, and a segment between two points on
//! connected line work runs along it the shortest way, the line work's own
//! corners and arcs added (the shared core's `ops::trace`); closing on the
//! first corner goes back along it too. Not for Sabit ilk nokta's rays nor
//! İçine tıkla.
//!
//! Akış (A, kept for the session; docs/adr/0161 §3): from the first point on,
//! the pointer leaves a vertex each time it is a step (Adım boyu, B; 1 m at
//! first) from the last; snaps, ortho and tracking do not apply to them.
//!
//! Two options of the measuring shapes are docs/adr/0141's:
//!
//! - Mesafe ölç's Sabit ilk nokta (S) measures every new point from the first
//!   (a ruler, rays instead of a chain): the tag and the log say
//!   the distance and semt of each ray, and no total is said. It is offered
//!   before the first point and while it is on; Yay and Uzunluk do not apply.
//! - Alan hesapla's İçine tıkla (I) measures the region a click is inside, as
//!   İçine tıklayarak alan finds it: the visible line work's face, closed
//!   groups inside it as holes (the area is net of them; the perimeter counts
//!   them, as a polygon's). After a measurement Alan olarak çiz (A) writes
//!   the ring last measured (holes included) to the active layer through
//!   `cad.polygon.create`, one undo step named “Alan olarak çiz”.
//!
//! The web's messages are kept word for word. Every calculation is the
//! shared core's (`kentos-geometry-core`); none is written here.

use kentos_commands::{ParcelsCreate, PolygonCreate, PolylineCreate, RingGeometry};
use kentos_domain::Slot;
use kentos_geometry_core::entity::polygon_ring;
use kentos_geometry_core::geom::arc::DEFAULT_STEP;
use kentos_geometry_core::geom::arrangement::{Area as Region, Ring};
use kentos_geometry_core::geom::bulge::{
    bulge_arc, bulge_of_sweep, bulge_path_length, bulge_path_outline, bulge_ring_area,
    bulge_through, has_bulges, segment_tangent, tangent_bulge,
};
use kentos_geometry_core::geom::region::net_area;
use kentos_geometry_core::geometry::{bearing_grad, dist};
use kentos_geometry_core::ops::trace::Traced;
use kentos_geometry_core::tools::drawing::{
    arc_end_about, centre_bulge, chord_end, chord_sweep, offset_along, radial_point, radius_bulge,
    unit_toward,
};
use kentos_geometry_core::tools::locks::square_corner;
use kentos_geometry_core::tools::point_input::Tracking;
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::{ExecutionContext, parcels, polygon, polyline};
use kentos_num::{PI, hypot};

use crate::Vec2;
use crate::adjoin;
use crate::continuation;
use crate::draw_z::{self, Snapped, ZMode};
use crate::faces;
use crate::format::Format;
use crate::ground;
use crate::holes;
use crate::log::Level;
use crate::points::{self, SAME, wire, wire_all};
use crate::prompt::{Prompt, upper_tr};
use crate::reshape_by;
use crate::second::Second;
use crate::tool::{
    Area, Context, Flow, Label, Marker, MarkerShape, Memory, Offers, Pointer, Preview, Stroke, Tag,
    Tone, Tool, ToolOption,
};
use crate::trace_work::WorkCache;
use crate::wall;
use kentos_geometry_core::coords::Coords;

// The type's methods by topic (plan/bakim.md BK-40).
#[path = "path/clicks.rs"]
mod clicks;
#[path = "path/finishing.rs"]
mod finishing;
#[path = "path/options.rs"]
mod options;

/// The closed-area tool's id: its command is `tool.polygon`.
pub const POLYGON_ID: &str = "polygon";
pub const POLYGON_LABEL: &str = "Kapalı alan";
/// The polyline tool's id: its command is `tool.polyline`.
pub const POLYLINE_ID: &str = "polyline";
pub const POLYLINE_LABEL: &str = "Çoklu çizgi";
pub const SPACE_SEPARATOR_ID: &str = "spaceSeparator";
pub const SPACE_SEPARATOR_LABEL: &str = "Mahal ayırıcı";
/// Mesafe ölç: `tool.measure`.
pub const MEASURE_ID: &str = "measure";
pub const MEASURE_LABEL: &str = "Mesafe ölç";
/// Alan hesapla: `tool.area`.
pub const AREA_ID: &str = "area";
pub const AREA_LABEL: &str = "Alan hesapla";
/// Parsel oluştur: `tool.parcel`. Its prompt names it “Parsel”, as the web's tool.
pub const PARCEL_ID: &str = "parcel";
pub const PARCEL_LABEL: &str = "Parsel";
/// The layer parcels go on and are numbered by.
pub const PARCEL_LAYER: &str = "parsel";
/// Alan olarak çiz's undo step (docs/adr/0141).
pub const DRAW_AREA_LABEL: &str = "Alan olarak çiz";
/// Maske's id: its command is `tool.wipeout` (docs/adr/0310 §5).
pub const WIPEOUT_ID: &str = "wipeout";
pub const WIPEOUT_LABEL: &str = "Maske";

/// Dik kapat with the first and the last edge parallel (docs/adr/0166 §4).
pub const NO_SQUARE_CLOSE: &str = "Dik kapatılamıyor: ilk kenar ile son kenar paralel.";

/// What Esc says when it ends a wall chain and keeps it (docs/adr/8001).
pub fn esc_kept(segments: usize) -> String {
    format!(
        "Esc zinciri bitirdi: çizilen {segments} parça duvar kaldı. Araçtan çıkmak için yeniden Esc, geri almak için Ctrl+Z."
    )
}

/// What the tool draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A closed area (kapalı alan): at least 3 corners, closed on its first.
    Closed,
    /// An open polyline (çoklu çizgi): at least 2 points.
    Open,
    /// Mesafe ölç: an open path measured, nothing written.
    MeasureLength,
    /// Alan hesapla: a closed ring measured, nothing written.
    MeasureArea,
    /// Parsel oluştur: a closed area on the parcel layer, numbered.
    Parcel,
    /// Bitişik alan: an open path; the region it closes with the neighbouring areas is written.
    Adjoin,
    /// Delik ekle: a ring cut from the area its first point is in (docs/adr/0173 §5).
    Hole,
    /// Sürdür: a path from an end of a line or a polyline, added to it (docs/adr/0173 §4).
    Continue,
    /// Biçim değiştir: a line of straight edges that reshapes an area or a path (docs/adr/0173 §2–§3).
    Reshape,
    /// Maske: an area that covers what is drawn before it (docs/adr/0310 §5).
    Wipeout,
    /// Duvar: a wall along the path (docs/adr/0339 §6).
    Wall,
}

impl Shape {
    fn id(self) -> &'static str {
        match self {
            Shape::Closed => POLYGON_ID,
            Shape::Open => POLYLINE_ID,
            Shape::MeasureLength => MEASURE_ID,
            Shape::MeasureArea => AREA_ID,
            Shape::Parcel => PARCEL_ID,
            Shape::Adjoin => adjoin::ID,
            Shape::Hole => holes::ADD_ID,
            Shape::Continue => continuation::ID,
            Shape::Reshape => reshape_by::ID,
            Shape::Wipeout => WIPEOUT_ID,
            Shape::Wall => wall::ID,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Shape::Closed => POLYGON_LABEL,
            Shape::Open => POLYLINE_LABEL,
            Shape::MeasureLength => MEASURE_LABEL,
            Shape::MeasureArea => AREA_LABEL,
            Shape::Parcel => PARCEL_LABEL,
            Shape::Adjoin => adjoin::LABEL,
            Shape::Hole => holes::ADD_LABEL,
            Shape::Continue => continuation::LABEL,
            Shape::Reshape => reshape_by::LABEL,
            Shape::Wipeout => WIPEOUT_LABEL,
            Shape::Wall => wall::LABEL,
        }
    }

    /// Whether it is a ring: closed on its first corner, with an area.
    fn closed(self) -> bool {
        matches!(
            self,
            Shape::Closed | Shape::MeasureArea | Shape::Parcel | Shape::Hole | Shape::Wipeout
        )
    }

    /// Points the shape needs.
    fn min(self) -> usize {
        if self.closed() { 3 } else { 2 }
    }
}

/// How the next arc segment is shaped (the arc options). The
/// default follows the path's end tangent; the others last one segment.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spec {
    Tangent,
    /// The included angle in radians (typed in degrees), then the end point.
    Angle {
        sweep: Option<f64>,
    },
    /// The radius (typed), then the end point: the short arc, bending the way the path turns.
    Radius {
        r: Option<f64>,
    },
    /// The centre, then a point on the ray to the end (counter-clockwise).
    Centre {
        c: Option<Vec2>,
    },
    /// A point on the arc, then the end point.
    Second {
        via: Option<Vec2>,
    },
    /// The start direction, then the end point.
    Direction {
        dir: Option<Vec2>,
    },
    /// After an angle, Merkez: the centre clicked ends the arc (docs/adr/0288).
    AngleCentre {
        sweep: f64,
    },
    /// After an angle, Yarıçap (typed), or after a radius, Açı (typed): then the chord's direction ends the arc.
    ChordBy {
        sweep: Option<f64>,
        r: Option<f64>,
    },
    /// After a centre, Açı: the included angle typed ends the arc.
    CentreAngle {
        c: Vec2,
    },
    /// After a centre, Uzunluk: the chord's length typed ends the arc (negative clockwise).
    CentreChord {
        c: Vec2,
    },
}

/// Kapanınca mahal (docs/adr/8022): the space of the loop just closed, seeded at the point inside it farthest from its
/// sides (the pole: an L-shaped room's middle may be outside it), on Etkin kat and the spaces' layer (docs/adr/8008);
/// its net area, or none (and why, said) when refused.
fn write_loop_room(pts: &[Vec2], bulges: &[f64], cx: &mut Context<'_>) -> Option<f64> {
    use crate::arch_layer::Kind;
    let ring = bulge_path_outline(pts, Some(bulges), true, DEFAULT_STEP);
    let (seed, _) = kentos_geometry_core::labels::geom::pole(&[ring], 0.01)?;
    let space = kentos_commands::NewSpace {
        seed: Some(points::wire(seed)),
        scope: Some(kentos_commands::SpaceScope::Project),
        columns: Some(kentos_commands::SpaceColumns::Net),
        arch: cx.new_arch(),
        ..kentos_commands::NewSpace::default()
    };
    let mut made = None;
    let written = crate::arch_layer::writing(&Kind::Space, cx, |layer, cx| {
        let input = kentos_commands::SpacesCreate {
            layer_id: layer.to_owned(),
            spaces: vec![space.clone()],
            color: cx.draft.color_text(),
            line_weight: cx.draft.line_weight,
            expected_revision: None,
        };
        let result = kentos_native_application::spaces_create::execute(
            &mut kentos_native_application::ExecutionContext::new(cx.doc),
            input,
        );
        made = points::written(result, cx).and_then(|out| out.ids.first().copied());
        made.is_some()
    });
    let slot = made.filter(|_| written)?;
    let e = cx.doc.get(kentos_domain::Slot(slot))?;
    match cx.doc.arch_value(e, "area", None) {
        Some(kentos_domain::arch_values::ArchValue::Area(a)) => Some(a),
        _ => Some(0.0),
    }
}

/// The path tool: a closed area or an open polyline.
#[derive(Clone, Debug)]
pub struct Path {
    shape: Shape,
    separator_level: Option<crate::architecture_level::Choice>,
    pts: Vec<Vec2>,
    /// One bulge per drawn segment (pts[i] → pts[i+1]).
    bulges: Vec<f64>,
    /// The effective cursor from the last pointer move.
    hover: Option<Vec2>,
    tracking: Option<Tracking>,
    arc_mode: bool,
    spec: Spec,
    /// A point on the first arc of a path, which has no tangent to follow.
    arc_via: Option<Vec2>,
    /// Line mode: waiting for a typed length along the last direction.
    ask_length: bool,
    /// Akış: waiting for a typed step.
    ask_step: bool,
    /// Çoklu çizgi's Genişlik: waiting for a typed width (docs/adr/0258 §2).
    ask_width: bool,
    /// Genişlik's start width typed, the end width waited for (docs/adr/0288).
    width_start: Option<f64>,
    /// Çoklu çizgi: each edge's start and end widths as it was drawn (docs/adr/0288).
    edge_widths: Vec<[f64; 2]>,
    /// The last closed shape's area, as said (docs/adr/9366): kept on the line before the next shape's first point,
    /// so it is read without the cursor leaving the drawing.
    pub(crate) last_area: Option<String>,
    /// Bulge of the closing segment: an arc when the area was closed on its first corner in arc mode.
    closing: f64,
    /// Where the button went down, while that click is being taken (closing on the first corner).
    pressed_at: Option<[f64; 2]>,
    /// What the session remembered, as of the last call (the prompt sees no context).
    memory: Memory,
    /// Who decides whether Çoklu çizgi's and Kapalı alan's object has Zs, as of the last call; off for the other
    /// shapes (docs/adr/9407 decision 35).
    z_mode: ZMode,
    /// The Zs the shape's points snapped to.
    snapped: Snapped,
    /// The Z the cursor's point would take, when the object has Zs.
    hover_z: Option<f64>,
    /// The options the program offers, as of the last call: Genişlik is a CAD's (docs/adr/0802).
    offers: Offers,
    /// The project's units, as of the last call (Adım boyu's value in the prompt).
    format: Format,
    /// A geographic project's system (GIS-040): Mesafe ölç and Alan hesapla measure on its ellipsoid.
    geographic: Option<kentos_geometry_core::crs::System>,
    /// İçine tıkla: where the pointer is and the region around it.
    inside: Option<(Vec2, Option<Region>)>,
    /// The faces of the visible line work, kept while the drawing and the view stand.
    faces: FaceCache,
    /// The area last measured, which Alan olarak çiz writes; kept until the next measurement starts.
    measured: Option<Region>,
    /// The visible line work İzle follows, kept while the view and the drawing stand.
    work: WorkCache,
    /// İzle's way from the last point to the cursor, for the preview: its two
    /// ends and the way (the preview has no context to find it).
    way: Option<(Vec2, Vec2, Traced)>,
    /// Bitişik alan: the neighbouring areas in view, kept while the view, the drawing and the layers stand.
    neighbours: adjoin::NeighbourCache,
    /// Bitişik alan: the region the preview fills (the path to the cursor, or
    /// as the last click left it when the neighbours are many).
    region: Vec<Region>,
    /// Delik ekle: the area the ring goes into, found at its first point.
    target: Option<Slot>,
    /// Delik ekle: that area's rings (or the one a click would take), lightly filled in the preview.
    target_rings: Vec<Vec<Vec2>>,
    /// Sürdür: the line or polyline continued and its end, the path's first point; none while one is picked.
    cont: Option<continuation::Target>,
    /// Biçim değiştir: the object reshaped, kept from one line to the next; none while one is picked.
    reshape_target: Option<reshape_by::Target>,
    /// Biçim değiştir: what the line to the cursor would make of it, for the preview.
    reshaped: Option<reshape_by::Reshaped>,
    /// Duvar: the value waited for after its key, the styles offered (as of the last call) and the wall the path
    /// to the cursor would make, from the command's plan (docs/adr/0339 §6).
    wall_ask: Option<wall::Ask>,
    wall_offer: Vec<kentos_commands::WallStyleDef>,
    wall_drawn: wall::Drawn,
    /// Giydirme cephe (docs/adr/8070 §7): Duvar drawing a curtain wall.
    curtain: bool,
}

/// The faces İçine tıkla finds regions in ([`faces::Faces`], which is neither
/// `Clone` nor `Debug`): a copy of the tool starts without them.
#[derive(Default)]
struct FaceCache(Option<faces::Faces>);

impl Clone for FaceCache {
    fn clone(&self) -> Self {
        Self(None)
    }
}

impl std::fmt::Debug for FaceCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FaceCache")
    }
}

impl Path {
    pub fn new(shape: Shape) -> Self {
        Self {
            shape,
            separator_level: None,
            pts: Vec::new(),
            bulges: Vec::new(),
            hover: None,
            tracking: None,
            arc_mode: false,
            spec: Spec::Tangent,
            arc_via: None,
            ask_length: false,
            ask_step: false,
            ask_width: false,
            width_start: None,
            edge_widths: Vec::new(),
            last_area: None,
            closing: 0.0,
            pressed_at: None,
            memory: Memory::default(),
            z_mode: ZMode::Off,
            snapped: Snapped::default(),
            hover_z: None,
            offers: Offers::ALL,
            format: Format::default(),
            geographic: None,
            inside: None,
            faces: FaceCache::default(),
            measured: None,
            work: WorkCache::default(),
            way: None,
            neighbours: adjoin::NeighbourCache::default(),
            region: Vec::new(),
            target: None,
            target_rings: Vec::new(),
            cont: None,
            reshape_target: None,
            reshaped: None,
            wall_ask: None,
            wall_offer: Vec::new(),
            wall_drawn: wall::Drawn::default(),
            curtain: false,
        }
    }

    /// Duvar (`tool.wall`, docs/adr/0339 §6).
    pub fn wall() -> Self {
        Self::new(Shape::Wall)
    }

    /// Giydirme cephe (`tool.curtainWall`, docs/adr/8070 §7): Duvar drawing a curtain wall.
    pub fn curtain_wall() -> Self {
        Self {
            curtain: true,
            ..Self::new(Shape::Wall)
        }
    }

    /// The closed-area tool (`tool.polygon`).
    /// Maske (docs/adr/0310 §5).
    pub fn wipeout() -> Self {
        Self::new(Shape::Wipeout)
    }

    pub fn polygon() -> Self {
        Self::new(Shape::Closed)
    }

    /// The polyline tool (`tool.polyline`).
    pub fn polyline() -> Self {
        Self::new(Shape::Open)
    }

    /// The same analytic path input, with an explicit semantic boundary command.
    pub fn space_separator() -> Self {
        let mut tool = Self::polyline();
        tool.separator_level = Some(Default::default());
        tool
    }

    fn closed(&self) -> bool {
        self.shape.closed()
    }

    fn last(&self) -> Option<Vec2> {
        self.pts.last().copied()
    }

    fn see(&mut self, cx: &Context<'_>) {
        if let Some(level) = &mut self.separator_level {
            level.see(cx.doc.settings());
            level.follow_where_walls(cx.level, cx.doc);
        }
        self.memory = *cx.memory;
        self.offers = cx.draft.offers;
        self.z_mode = self.z_mode_now(cx);
        self.format = cx.format();
        self.geographic = matches!(self.shape, Shape::MeasureLength | Shape::MeasureArea)
            .then(|| ground::geographic_system(cx.doc.settings()))
            .flatten();
        if self.shape == Shape::Wall {
            self.wall_offer = wall::offered(cx.doc.settings());
        }
    }

    /// A geographic project's measure on its ellipsoid (GIS-040): the path's length and the ring's area; none in a
    /// projected project or beyond the system.
    fn on_ellipsoid(
        &self,
        pts: &[Vec2],
        bulges: Option<&[f64]>,
        closed: bool,
    ) -> Option<(f64, Option<f64>)> {
        let system = self.geographic.as_ref()?;
        let ring = Ring {
            pts: Coords::plane(pts.to_vec()),
            bulges: bulges.map(<[f64]>::to_vec),
        };
        kentos_geometry_core::crs::ground::ground_measures(system, &[ring], closed, None)
            .ok()
            .map(|m| (m.ellipsoid_length, m.ellipsoid_area))
    }

    /// Whether Çoklu çizgi offers Genişlik (docs/adr/0258): not a room's separator, nor where the program has no
    /// polyline widths (KentOS GIS, docs/adr/0802).
    fn takes_widths(&self) -> bool {
        self.separator_level.is_none() && self.offers.has(ToolOption::Widths)
    }

    /// Duvar: the wall the path to the cursor would make, from the command's plan.
    fn redraw_wall(&mut self, cx: &Context<'_>) {
        if self.separator_level.is_some() {
            self.wall_drawn = wall::Drawn::default();
            let (pts, bulges) = self.preview_path();
            if pts.len() < 2 {
                return;
            }
            let input = self.separator_input(&pts, &bulges, false, cx);
            match kentos_native_application::spaces_separators::plan_in(cx.doc, &input) {
                kentos_commands::CommandResult::Completed { output, .. } => {
                    for e in output.entities {
                        self.wall_drawn.strokes.extend(
                            crate::edge::Outline::of(
                                &kentos_native_application::geometry::shape(&e),
                                Some([4., 3.]),
                                1.5,
                                Tone::Accent,
                            )
                            .strokes,
                        );
                    }
                }
                kentos_commands::CommandResult::Failed { error }
                | kentos_commands::CommandResult::Conflict { error }
                | kentos_commands::CommandResult::NeedsInput { error } => {
                    self.wall_drawn.why = Some(error.message)
                }
                _ => {}
            }
            return;
        }
        if self.shape != Shape::Wall {
            return;
        }
        let (pts, bulges) = self.preview_path();
        self.wall_drawn = wall::drawn(&pts, &bulges, false, self.curtain, cx);
    }

    /// Duvar's chips as they stand; Kapanınca mahal last (docs/adr/8022).
    fn wall_chips(&self, prompt: Prompt) -> Prompt {
        let style = wall::chosen_in(&self.memory, &self.wall_offer);
        wall::chips(prompt, &self.memory, &self.format, style, self.curtain).option_with(
            "Kapanınca mahal",
            "M",
            if self.memory.wall_room {
                "Açık"
            } else {
                "Kapalı"
            },
        )
    }

    /// Duvar's Kapat: the wall closed on its first point (an arc tangent to the last edge in arc mode), written.
    fn close_wall(&mut self, cx: &mut Context<'_>) {
        let pts = self.pts.clone();
        let mut bulges = self.bulges.clone();
        let closing = match (self.arc_mode, self.tangent(), pts.last(), pts.first()) {
            (true, Some(t), Some(&last), Some(&first)) => {
                tangent_bulge(last, t, first).unwrap_or(0.0)
            }
            _ => 0.0,
        };
        bulges.push(closing);
        let length = bulge_path_length(&pts, Some(&bulges), true);
        // Kapanınca mahal (docs/adr/8022): the loop's room written with it, one undo step; a refused room takes the
        // wall back too.
        let room = cx.memory.wall_room;
        let group = room.then(|| cx.doc.begin_group("Duvar ve mahal"));
        let mut written = wall::write(&pts, &bulges, true, self.curtain, cx);
        let mut area = None;
        if written && room {
            area = write_loop_room(&pts, &bulges, cx);
            written = area.is_some();
        }
        if let Some(group) = group {
            if written {
                cx.doc.end_group(group);
            } else {
                cx.doc.cancel_group(group);
            }
        }
        if written {
            let text = match area {
                Some(a) => format!(
                    "Kapalı duvar ve mahali eklendi: duvar {}, mahal {}.",
                    cx.format().length(length),
                    cx.format().area(a)
                ),
                None => format!("Kapalı duvar eklendi: {}", cx.format().length(length)),
            };
            cx.say(Level::Success, text);
        }
        self.reset();
    }

    /// Mesafe ölç with Sabit ilk nokta on: rays from the first point, not a chain.
    fn fixed(&self) -> bool {
        self.shape == Shape::MeasureLength && self.memory.measure_fixed
    }

    /// Who decides whether the vertices given have Zs: Z ile çiz (or the data layer) for a new path; for Sürdür and
    /// Biçim değiştir once the object is picked, the same on its layer where it has Zs, and none where it has none
    /// (docs/adr/9407 decision 48: an edit keeps the object's dimension); none otherwise.
    pub(super) fn z_mode_now(&self, cx: &Context<'_>) -> ZMode {
        let edited = match self.shape {
            Shape::Open | Shape::Closed if self.separator_level.is_none() => return ZMode::of(cx),
            Shape::Continue => self.cont.as_ref().map(|t| t.slot),
            Shape::Reshape => self.reshape_target.as_ref().map(|t| t.slot),
            _ => None,
        };
        match edited.and_then(|slot| cx.doc.get(slot)) {
            Some(e) if kentos_native_application::elevation::has_any(e) => {
                ZMode::on_layer(&e.base().layer_id, cx)
            }
            Some(_) => ZMode::Flat,
            None => ZMode::Off,
        }
    }

    /// İzle and Akış (docs/adr/9407 decision 48): a vertex given on the visible line work takes the line work's Z
    /// there, where the vertices take Zs and no snap gave it one; one off it keeps none (the working elevation).
    pub(super) fn note_traced(&mut self, pts: &[Vec2], cx: &Context<'_>) {
        if !self.z_mode.on() {
            return;
        }
        for &q in pts {
            if self.snapped.at(q).is_none() {
                let z = self.work.z_at(q, cx);
                self.snapped.note(q, z);
            }
        }
    }

    /// Alan hesapla with İçine tıkla on: a click measures the region it is inside.
    fn inside_mode(&self) -> bool {
        self.shape == Shape::MeasureArea && self.memory.area_inside
    }

    /// Whether İzle applies now: on, in line mode, neither Sabit ilk nokta's
    /// rays nor İçine tıkla (docs/adr/0161 §1).
    fn tracing(&self) -> bool {
        self.memory.trace
            && !self.arc_mode
            && !self.fixed()
            && !self.inside_mode()
            && self.shape != Shape::Reshape
    }

    /// Whether Akış applies now, as İzle does, and no number is waited for (docs/adr/0161 §3).
    fn streaming(&self) -> bool {
        self.memory.stream
            && !self.arc_mode
            && !self.fixed()
            && !self.inside_mode()
            && !self.ask_length
            && !self.ask_step
    }

    /// The point new ones are measured from, and ortho, polar tracking and
    /// typed distances go from: the first with Sabit ilk nokta, else the last.
    fn base(&self) -> Option<Vec2> {
        if self.fixed() {
            self.pts.first().copied()
        } else {
            self.last()
        }
    }

    /// Travel direction at the last corner (the end tangent of the last
    /// segment); Sürdür's first segment goes on out of the object's end.
    fn tangent(&self) -> Option<Vec2> {
        let n = self.pts.len();
        if n == 1
            && let Some(t) = &self.cont
        {
            return t.out();
        }
        (n >= 2).then(|| {
            let bulge = self.bulges.get(n - 2).copied().unwrap_or(0.0);
            segment_tangent(self.pts[n - 2], self.pts[n - 1], bulge, true)
        })
    }

    /// Where a segment towards `p` really ends: the centre option puts it on the circle.
    fn end_for(&self, p: Vec2) -> Vec2 {
        match (self.spec, self.last()) {
            (Spec::Centre { c: Some(c) }, Some(last)) if self.arc_mode => {
                radial_point(c, dist(c, last), p).unwrap_or(p)
            }
            // The centre clicked turns the start by the angle (docs/adr/0288).
            (Spec::AngleCentre { sweep }, Some(last)) if self.arc_mode => {
                arc_end_about(p, last, sweep)
            }
            // The chord laid toward the pointer.
            (
                Spec::ChordBy {
                    sweep: Some(sweep),
                    r: Some(r),
                },
                Some(last),
            ) if self.arc_mode => chord_end(last, p, r, sweep).unwrap_or(p),
            _ => p,
        }
    }

    /// The bulge the next segment to `p` would get; `None` when impossible
    /// or still waiting for a value.
    fn next_bulge(&self, p: Vec2) -> Option<f64> {
        let Some(last) = self.last() else {
            return Some(0.0);
        };
        if !self.arc_mode {
            return Some(0.0);
        }
        match self.spec {
            Spec::Angle { sweep } => sweep.map(bulge_of_sweep),
            // Bends the way the path turns towards p; counter-clockwise with no tangent yet.
            Spec::Radius { r } => r.and_then(|r| radius_bulge(last, p, r, self.tangent())),
            Spec::Centre { c } => c.and_then(|c| centre_bulge(c, last, self.end_for(p))),
            Spec::Second { via } => via.map(|via| bulge_through(last, via, p)),
            Spec::Direction { dir } => dir.and_then(|dir| tangent_bulge(last, dir, p)),
            Spec::AngleCentre { sweep } => Some(bulge_of_sweep(sweep)),
            Spec::ChordBy {
                sweep: Some(sweep),
                r: Some(_),
            } => Some(bulge_of_sweep(sweep)),
            // A value is waited for.
            Spec::ChordBy { .. } | Spec::CentreAngle { .. } | Spec::CentreChord { .. } => None,
            Spec::Tangent => match self.tangent() {
                Some(t) => tangent_bulge(last, t, p),
                None => self.arc_via.map(|via| bulge_through(last, via, p)),
            },
        }
    }

    fn accept(&mut self, p: Vec2, cx: &mut Context<'_>) {
        // Maske's Nesne: the area clicked becomes a mask (docs/adr/0310 §5).
        if self.shape == Shape::Wipeout && self.memory.wipeout_object && self.pts.is_empty() {
            self.mask_area_at(p, cx);
            return;
        }
        points::echo(p, cx);
        // A point given while the width is asked leaves the width as it was.
        self.ask_width = false;
        self.width_start = None;
        self.on_point(p, cx);
        self.sync_widths(cx);
        self.refill(false, cx);
        self.redraw_wall(cx);
    }

    /// Çoklu çizgi (docs/adr/0288): every edge drawn since takes the session's widths; after an edge that tapers,
    /// the start width is the end width.
    fn sync_widths(&mut self, cx: &mut Context<'_>) {
        if self.shape != Shape::Open {
            return;
        }
        self.edge_widths.truncate(self.bulges.len());
        while self.edge_widths.len() < self.bulges.len() {
            let pair = [cx.memory.polyline_width, cx.memory.polyline_width_end];
            self.edge_widths.push(pair);
            cx.memory.polyline_width = pair[1];
        }
        self.memory.polyline_width = cx.memory.polyline_width;
        self.memory.polyline_width_end = cx.memory.polyline_width_end;
    }

    /// A value typed for the arc pairs (docs/adr/0288): an angle or a chord after a centre ends the arc; a
    /// radius after an angle, or an angle after a radius, then waits for the chord's direction. False when the
    /// step waits for none of them.
    fn typed_pair(&mut self, n: f64, metres: f64, cx: &mut Context<'_>) -> bool {
        let Some(last) = self.last() else {
            return false;
        };
        let angle = |cx: &mut Context<'_>| {
            if n.abs() < 1e-9 || n.abs() >= 360.0 {
                cx.say(Level::Warn, "İç açı 0 ile ±360 derece arasında olmalı.");
                None
            } else {
                Some((n * PI) / 180.0)
            }
        };
        match self.spec {
            Spec::CentreAngle { c } => {
                if let Some(sweep) = angle(cx) {
                    // The arc ends where the angle turns the start; it goes in as an angle's arc would.
                    let end = arc_end_about(c, last, sweep);
                    self.spec = Spec::Angle { sweep: Some(sweep) };
                    self.accept(end, cx);
                }
                true
            }
            Spec::CentreChord { c } => {
                match chord_sweep(c, last, metres) {
                    Some(sweep) => {
                        let end = arc_end_about(c, last, sweep);
                        self.spec = Spec::Angle { sweep: Some(sweep) };
                        self.accept(end, cx);
                    }
                    None => cx.say(Level::Warn, "Kiriş sıfırdan farklı ve çaptan kısa olmalı."),
                }
                true
            }
            Spec::ChordBy {
                sweep: Some(sweep),
                r: None,
            } => {
                if n > 0.0 {
                    self.spec = Spec::ChordBy {
                        sweep: Some(sweep),
                        r: Some(metres),
                    };
                } else {
                    cx.say(Level::Warn, "Yarıçap sıfırdan büyük olmalı.");
                }
                true
            }
            Spec::ChordBy { sweep: None, r } => {
                if let Some(sweep) = angle(cx) {
                    self.spec = Spec::ChordBy {
                        sweep: Some(sweep),
                        r,
                    };
                }
                true
            }
            _ => false,
        }
    }

    /// The width the prompt shows: one width, or start → end when the next edge tapers.
    fn width_text(&self) -> String {
        let (a, b) = (self.memory.polyline_width, self.memory.polyline_width_end);
        if a == b {
            self.format.length(a)
        } else {
            format!("{} → {}", self.format.length_bare(a), self.format.length(b))
        }
    }

    /// Bitişik alan: the region the preview fills. `live`, the path goes on
    /// to the cursor, unless the neighbours are too many to cut through at
    /// every move (then the region stays as the last click left it).
    fn refill(&mut self, live: bool, cx: &Context<'_>) {
        if self.shape != Shape::Adjoin {
            return;
        }
        let (pts, bulges) = if live {
            self.preview_path()
        } else {
            (self.pts.clone(), self.bulges.clone())
        };
        let neighbours = self.neighbours.get(cx);
        if live && neighbours.edge_count() > adjoin::PREVIEW_EDGES {
            return;
        }
        let region = adjoin::fill(neighbours, &pts, &bulges);
        self.region = region;
    }

    /// The path as the preview draws it: the points given, then İzle's way to
    /// the cursor, or the segment to it (none while a value is waited for).
    fn preview_path(&self) -> (Vec<Vec2>, Vec<f64>) {
        let mut pts = self.pts.clone();
        let mut bulges = self.bulges.clone();
        let end = self.hover.map(|h| self.end_for(h));
        match (self.preview_way(end), end) {
            (Some(way), _) => {
                pts.extend_from_slice(way.pts.get(1..).unwrap_or_default());
                bulges.extend_from_slice(&way.bulges);
            }
            (None, Some(end)) => {
                if let Some(hb) = self.next_bulge(end)
                    && self.last().is_none_or(|last| dist(last, end) > SAME)
                {
                    pts.push(end);
                    bulges.push(hb);
                }
            }
            (None, None) => {}
        }
        (pts, bulges)
    }

    /// İzle's way to `end`, while it still goes from the last point there.
    fn preview_way(&self, end: Option<Vec2>) -> Option<&Traced> {
        self.way
            .as_ref()
            .filter(|(from, to, _)| {
                self.tracing() && Some(*from) == self.last() && Some(*to) == end
            })
            .map(|(_, _, w)| w)
    }
}

/// The perimeter of a region as İçine tıkla says it: its outer ring's and its
/// islands', as a polygon's (`measure::polygon_perimeter`, holes included as in
/// GIS): the region drawn with Alan olarak çiz shows the same in Öznitelikler.
/// Mesafe ölç's and Alan hesapla's measure on the ellipsoid and on the ground
/// (docs/adr/0171 §4a), then in the second system's plane, or why there is
/// none, when the project has a second system (docs/adr/0167 §2).
/// A geographic project's measure (GIS-040): its drawing is in degrees, so the path's length or the area and its
/// perimeter are taken on the system's ellipsoid and said so, in metres; none in a projected project.
fn measured_on_ellipsoid(rings: &[Ring], closed: bool, cx: &Context<'_>) -> Option<String> {
    let f = cx.format();
    Some(
        match ground::on_geographic_ellipsoid(cx.doc.settings(), rings, closed)? {
            Ok((length, Some(area))) if closed => {
                format!(
                    "Elipsoit üstünde: Alan {}   Çevre {}",
                    f.area(area),
                    f.length(length)
                )
            }
            Ok((length, _)) => format!("Elipsoit üstünde: uzunluk {}", f.length(length)),
            Err(()) => ground::UNREACHED.to_owned(),
        },
    )
}

/// An area and its perimeter as the box says them: on a geographic project's ellipsoid, else on the plane as given.
fn area_and_perimeter(rings: &[Ring], area: f64, perimeter: f64, cx: &Context<'_>) -> (f64, f64) {
    match ground::on_geographic_ellipsoid(cx.doc.settings(), rings, true) {
        Some(Ok((length, Some(on_ellipsoid)))) => (on_ellipsoid, length),
        _ => (area, perimeter),
    }
}

/// [`say_second`]'s lines as the box's rows (docs/adr/9328): the ellipsoid's and the ground's measures of a projected
/// project with a ground height, and the second system's.
fn second_rows(rings: &[Ring], closed: bool, cx: &Context<'_>) -> Vec<(String, String)> {
    let f = cx.format();
    let mut lines = ground::lines(cx.doc.settings(), rings, closed, &f);
    if let Some(second) = Second::of(cx.doc.settings()) {
        lines.push(second.measures_line(rings, closed, &f));
    }
    lines
        .into_iter()
        .map(|l| match l.split_once(": ") {
            Some((what, value)) => (what.to_owned(), value.to_owned()),
            None => (String::new(), l),
        })
        .collect()
}

fn say_second(rings: &[Ring], closed: bool, cx: &mut Context<'_>) {
    for line in ground::lines(cx.doc.settings(), rings, closed, &cx.format()) {
        cx.say(Level::Info, line);
    }
    if let Some(second) = Second::of(cx.doc.settings()) {
        let line = second.measures_line(rings, closed, &cx.format());
        cx.say(Level::Info, line);
    }
}

fn perimeter(region: &Region) -> f64 {
    std::iter::once(&region.outer)
        .chain(&region.holes)
        .map(|r| bulge_path_length(&r.pts, r.bulges.as_deref(), true))
        .sum()
}

/// A region as the web's `drawArea` draws an area: its outer ring and holes, lightly filled.
fn region_area(region: &Region, fill: f32, dash: Option<[f32; 2]>) -> Area {
    Area {
        rings: std::iter::once(&region.outer)
            .chain(&region.holes)
            .map(|ring| polygon_ring(&ring.pts, ring.bulges.as_deref()))
            .collect(),
        fill,
        width: 2.0,
        dash,
        fill_tone: Tone::Accent,
    }
}

impl Path {
    /// Chips of the step that takes no point yet, and of İçine tıkla: Mesafe
    /// ölç's Sabit ilk nokta; Alan hesapla's İçine tıkla, and Alan olarak çiz
    /// once something was measured.
    fn first_chips(&self, prompt: Prompt) -> Prompt {
        match self.shape {
            Shape::MeasureLength => {
                prompt.toggle("Sabit ilk nokta", "S", self.memory.measure_fixed)
            }
            Shape::MeasureArea => {
                let prompt = prompt.toggle("İçine tıkla", "I", self.memory.area_inside);
                if self.measured.is_some() && self.pts.is_empty() {
                    prompt.option(DRAW_AREA_LABEL, "A")
                } else {
                    prompt
                }
            }
            // Çoklu çizgi's width can be set before its first point (docs/adr/0258 §2).
            Shape::Open if self.takes_widths() => {
                prompt.option_with("Genişlik", "E", self.width_text())
            }
            // Maske's frame and Nesne (docs/adr/0310 §5).
            Shape::Wipeout => prompt
                .toggle("Çerçeve", "Ç", !self.memory.wipeout_no_frame)
                .toggle("Nesne", "N", self.memory.wipeout_object),
            // Duvar's options before its first point too (docs/adr/0339 §6).
            Shape::Wall => self.wall_chips(prompt),
            _ => prompt,
        }
    }

    /// Sabit ilk nokta: the rays from the first point, each numbered as the
    /// log numbers it, and the cursor's own with its distance and semt.
    fn fixed_preview(&self, format: &Format) -> Preview {
        let Some(first) = self.pts.first().copied() else {
            return Preview::default();
        };
        let mut preview = Preview::default();
        preview.markers.push(Marker {
            at: first,
            shape: MarkerShape::Ring(5.0),
            tone: Tone::Snap,
        });
        for (i, &end) in self.pts.iter().enumerate().skip(1) {
            preview.strokes.push(Stroke::solid(vec![first, end], false));
            preview.markers.push(Marker {
                at: end,
                shape: MarkerShape::Ring(3.0),
                tone: Tone::Accent,
            });
            preview.labels.push(Label {
                at: end,
                text: i.to_string(),
                offset: [6.0, -6.0],
                tone: Tone::Snap,
            });
        }
        if let Some(hover) = self.hover.filter(|h| dist(first, *h) > SAME) {
            preview
                .strokes
                .push(Stroke::dashed(vec![first, hover], false, [6.0, 4.0]));
            preview.tag = Some(Tag {
                at: hover,
                lines: vec![
                    format.length(dist(first, hover)),
                    format!(
                        "{} {}",
                        format.direction_name(),
                        format.direction(bearing_grad(first, hover))
                    ),
                ],
            });
            preview.tracking = self.tracking;
        }
        preview
    }

    /// İçine tıkla: the region under the cursor filled with its area beside
    /// it, and the last one measured (what Alan olarak çiz would write) dashed.
    fn inside_preview(&self, format: &Format) -> Preview {
        let hovered = self.inside.as_ref().and_then(|(_, region)| region.as_ref());
        let mut areas = Vec::new();
        if let Some(measured) = self.measured.as_ref().filter(|m| Some(*m) != hovered) {
            areas.push(region_area(measured, 0.1, Some([5.0, 4.0])));
        }
        let mut tag = None;
        if let Some((at, Some(region))) = &self.inside {
            areas.push(region_area(region, 0.16, None));
            let mut lines = vec![
                format!("Alan {}", format.area(net_area(region))),
                format!("Çevre {}", format.length(perimeter(region))),
            ];
            if !region.holes.is_empty() {
                lines.push(format!("{} ada", region.holes.len()));
            }
            tag = Some(Tag { at: *at, lines });
        }
        Preview {
            areas,
            tag,
            ..Preview::default()
        }
    }
}

impl Path {
    /// Whether the step takes the points the user gives, where Z ile çiz is offered (docs/adr/9407 decision 35): the
    /// first and the next points of straight edges, not a question for a typed value nor an arc's steps.
    pub(super) fn z_step(&self) -> bool {
        !(self.ask_length || self.ask_step || self.ask_width || self.arc_mode)
    }

    /// The shape's own prompt, before Z ile çiz's chip.
    fn shape_prompt(&self) -> Prompt {
        let label = self.label();
        let n = self.pts.len();
        if self.inside_mode() {
            return self.first_chips(Prompt::new(
                label,
                "alanı ölçülecek bölgenin içine tıklayın",
            ));
        }
        if let Some(ask) = self.wall_ask {
            return wall::asked(ask);
        }
        if n == 0 && self.shape == Shape::Adjoin {
            return Prompt::new(
                label,
                "ilk noktayı komşu alanın içinde ya da sınırında belirtin",
            );
        }
        if n == 0 && self.shape == Shape::Wipeout && self.memory.wipeout_object {
            return self.first_chips(Prompt::new(label, "maske yapılacak kapalı alana tıklayın"));
        }
        if n == 0 && self.shape == Shape::Wipeout {
            return self.first_chips(Prompt::new(label, "maskenin ilk köşesini belirtin"));
        }
        if n == 0 && self.shape == Shape::Hole {
            return Prompt::new(label, "deliğin ilk köşesini alanın içinde belirtin");
        }
        if n == 0 && self.shape == Shape::Continue {
            return Prompt::new(label, "sürdürülecek çizginin ucuna yakın tıklayın");
        }
        if n == 0 && self.shape == Shape::Reshape {
            return match self.reshape_target {
                None => Prompt::new(label, "biçimi değişecek alanı ya da çizgiyi seçin"),
                Some(_) => Prompt::new(label, "hattın ilk noktasını belirtin").option("Geri", "G"),
            };
        }
        if n == 0 {
            let prompt = self.first_chips(Prompt::new(label, "ilk noktayı belirtin"));
            return match &self.last_area {
                Some(area) => prompt.note(format!("son alan: {area}")),
                None => prompt,
            };
        }
        let done = n >= self.shape.min();
        // Rays from the first point: no arcs, no direction to go on in.
        if self.fixed() {
            let prompt = Prompt::new(label, "sonraki noktayı belirtin")
                .toggle("Sabit ilk nokta", "S", true)
                .option("Geri", "G");
            return if done {
                prompt.option("Bitir", "Enter")
            } else {
                prompt
            };
        }
        // G takes the point back from here too, rather than start Kapalı alan (docs/adr/0069).
        if self.ask_length {
            return Prompt::new(label, "son doğrultuda devam edilecek uzunluğu yazın")
                .option("Geri", "G");
        }
        if self.ask_step {
            return Prompt::new(label, "akışın adım boyunu yazın").option("Geri", "G");
        }
        if self.ask_width {
            return match self.width_start {
                None => Prompt::new(label, "başlangıç genişliğini yazın (0: genişliksiz)")
                    .option("Geri", "G"),
                Some(start) => Prompt::new(
                    label,
                    format!(
                        "bitiş genişliğini yazın (Enter: {})",
                        self.format.length(start)
                    ),
                )
                .option("Geri", "G"),
            };
        }
        if !self.arc_mode {
            // Biçim değiştir's line: straight edges, not along the line work.
            let straight = self.shape == Shape::Reshape;
            let mut prompt = Prompt::new(label, "sonraki noktayı belirtin");
            // Çoklu çizgi's most used first (docs/adr/9366): Kapat, Geri and Bitir stay on a narrow line, the rarer
            // ones (Akış, Genişlik) fold into Diğer first.
            let open = self.shape == Shape::Open;
            if open {
                if n >= 2 {
                    prompt = prompt.option("Kapat", "K");
                }
                prompt = prompt.option("Geri", "G");
                if done {
                    prompt = prompt.option("Bitir", "Enter");
                }
            }
            if !straight {
                prompt = prompt.option("Yay", "Y");
            }
            prompt = prompt.option("Uzunluk", "U");
            if !straight {
                prompt = prompt.toggle("İzle", "İ", self.memory.trace);
            }
            let mut prompt = prompt.toggle("Akış", "A", self.memory.stream);
            if self.memory.stream {
                prompt = prompt.option_with(
                    "Adım boyu",
                    "B",
                    self.format.length(self.memory.stream_step),
                );
            }
            // Dik kapat once a ring has three corners (docs/adr/0166 §4).
            if self.shape.closed() && n >= 3 {
                prompt = prompt.option("Dik kapat", "D");
            }
            if self.shape == Shape::Wipeout {
                prompt = prompt.toggle("Çerçeve", "Ç", !self.memory.wipeout_no_frame);
            }
            if self.shape == Shape::Wall {
                prompt = self.wall_chips(prompt);
                if n >= 2 {
                    prompt = prompt.option("Kapat", "K");
                }
            }
            // Çoklu çizgi's width (docs/adr/0258); its Kapat, Geri and Bitir lead the line (above).
            if open {
                if self.takes_widths() {
                    prompt = prompt.option_with("Genişlik", "E", self.width_text());
                }
                return prompt;
            }
            let prompt = prompt.option("Geri", "G");
            return if done {
                prompt.option("Bitir", "Enter")
            } else {
                prompt
            };
        }
        let step = match self.spec {
            Spec::Angle { sweep: None } => {
                return Prompt::new(
                    label,
                    "yayın iç açısını derece olarak yazın (artı saat yönünün tersine)",
                );
            }
            Spec::Radius { r: None } => return Prompt::new(label, "yayın yarıçapını yazın"),
            Spec::Angle { .. } | Spec::Radius { .. } => "yayın bitiş noktasını belirtin",
            Spec::Centre { c: Some(_) } => "yayın bitiş doğrultusunu gösterin",
            Spec::Centre { c: None } => "yayın merkezini gösterin",
            Spec::Second { via: Some(_) } | Spec::Direction { dir: Some(_) } => {
                "yayın bitiş noktasını belirtin"
            }
            Spec::Second { via: None } => "yayın üzerinden geçeceği bir nokta belirtin",
            Spec::Direction { dir: None } => "yayın başlangıç doğrultusunu gösterin",
            Spec::AngleCentre { .. } => "yayın merkezini gösterin",
            Spec::ChordBy {
                sweep: Some(_),
                r: None,
            } => {
                return Prompt::new(label, "yayın yarıçapını yazın").option("Geri", "G");
            }
            Spec::ChordBy { sweep: None, .. } => {
                return Prompt::new(
                    label,
                    "yayın iç açısını derece olarak yazın (artı saat yönünün tersine)",
                )
                .option("Geri", "G");
            }
            Spec::ChordBy { .. } => "kirişin doğrultusunu gösterin",
            Spec::CentreAngle { .. } => {
                return Prompt::new(
                    label,
                    "yayın iç açısını derece olarak yazın (artı saat yönünün tersine)",
                )
                .option("Geri", "G");
            }
            Spec::CentreChord { .. } => {
                return Prompt::new(label, "kirişin uzunluğunu yazın (eksi: saat yönünde)")
                    .option("Geri", "G");
            }
            Spec::Tangent if self.tangent().is_none() && self.arc_via.is_none() => {
                "yayın üzerinden geçeceği bir nokta belirtin"
            }
            Spec::Tangent => "yayın bitiş noktasını belirtin",
        };
        self.arc_options(Prompt::new(label, step), done)
    }
}

impl Tool for Path {
    /// Duvar writes on its style's layer (docs/adr/8008).
    fn layer_kind(&self, cx: &Context<'_>) -> Option<crate::arch_layer::Kind> {
        (self.separator_level.is_none() && self.shape == Shape::Wall)
            .then(|| crate::wall::layer_kind(cx, self.curtain))
    }

    /// Mahal ayırıcı's Kat follows the new active level at once while it has walls (docs/adr/0720 §4).
    fn level_changed(&mut self, cx: &mut Context<'_>) {
        self.see(cx);
    }

    /// A point computed by the point calculator, as if clicked.
    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.accept(p, cx);
        true
    }
    fn id(&self) -> &'static str {
        if self.separator_level.is_some() {
            SPACE_SEPARATOR_ID
        } else if self.curtain {
            wall::CURTAIN_ID
        } else {
            self.shape.id()
        }
    }

    /// Perpendicular and tangent snaps are taken from the last point;
    /// with Sabit ilk nokta, from the first.
    fn snap_from(&self) -> Option<Vec2> {
        self.base()
    }

    /// The tangent at the last corner (docs/adr/0166 §1); Sabit ilk nokta's
    /// rays travel nowhere.
    fn travel(&self) -> Option<Vec2> {
        // Rays from a fixed first point, and an arc being drawn, have no edge
        // for Sapma and Dik açı to turn from.
        if self.fixed() || self.arc_mode {
            return None;
        }
        self.tangent()
            .and_then(|t| t.try_unit(kentos_num::tol::SAME_PLACE))
    }

    /// The path so far, for snapping to it (the web's `draftPath`,
    /// docs/adr/0163 §3); Sabit ilk nokta's rays are no path, and İçine
    /// tıkla has no points.
    fn draft_path(&self) -> Option<kentos_geometry_core::entity::Shape> {
        (!self.pts.is_empty() && !self.fixed()).then(|| {
            kentos_geometry_core::entity::Shape::Polyline {
                pts: Coords::plane(self.pts.clone()),
                bulges: has_bulges(Some(&self.bulges)).then(|| self.bulges.clone()),
                holes: None,
                parts: None,
                closed: false,
                widths: None,
            }
        })
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        self.see(cx);
        // Sürdür: an object selected beforehand is the one continued, from
        // the end nearer the pointer until the first new point.
        let selected = match cx.selection.ids() {
            [one] => Some(*one),
            _ => None,
        };
        if self.shape == Shape::Continue
            && self.cont.is_none()
            && let Some(one) = selected
        {
            match continuation::Target::of(one, cx) {
                Ok(mut t) => {
                    t.open = true;
                    if let Some(h) = self.hover {
                        t.nearer(h);
                    }
                    self.pts = vec![t.end()];
                    self.bulges.clear();
                    self.cont = Some(t);
                    self.z_mode = self.z_mode_now(cx);
                }
                Err(Some(why)) => cx.say(Level::Warn, why),
                Err(None) => {}
            }
        }
        // Biçim değiştir: the object selected beforehand, one alone; Topoloji
        // leaves the neighbours as they are (docs/adr/0173 §6).
        if self.shape == Shape::Reshape && self.reshape_target.is_none() {
            if cx.draft.topology {
                cx.say(Level::Info, reshape_by::TOPOLOGY);
            }
            match (cx.selection.len(), selected) {
                (0, _) => {}
                (_, Some(one)) => match reshape_by::Target::of(one, cx) {
                    Ok(t) => {
                        self.reshape_target = Some(t);
                        self.z_mode = self.z_mode_now(cx);
                    }
                    Err(Some(why)) => cx.say(Level::Warn, why),
                    Err(None) => {}
                },
                _ => cx.say(Level::Warn, reshape_by::MANY),
            }
        }
        Flow::Stay
    }

    /// The card wrote what Biçim değiştir, Sürdür or Bitişik alan asked: they start over as after their own write,
    /// the reshaped object kept for the next line, Sürdür picking one again (docs/adr/9407 decision 17).
    fn answered(&mut self, _cx: &mut Context<'_>) -> Flow {
        self.reset();
        Flow::Stay
    }

    /// İçine tıkla clicks inside a region, not on a point: nothing to snap to.
    fn snaps(&self) -> bool {
        !self.inside_mode()
    }

    fn label(&self) -> &'static str {
        if self.separator_level.is_some() {
            SPACE_SEPARATOR_LABEL
        } else if self.curtain {
            wall::CURTAIN_LABEL
        } else {
            self.shape.label()
        }
    }

    /// The shape's prompt with Z ile çiz's chip where the object's Zs are the user's (docs/adr/9407 decision 35).
    fn prompt(&self) -> Prompt {
        if self.z_step() {
            self.z_mode.chip(self.shape_prompt())
        } else {
            self.shape_prompt()
        }
    }

    fn point_count(&self) -> usize {
        self.pts.len()
    }

    /// Duvar's Hiza and Stil menus (docs/adr/0339 §6).
    fn settings(&self, format: &Format) -> Vec<crate::tool_settings::Setting> {
        if let Some(level) = &self.separator_level {
            let mut rows = vec![
                level.setting(),
                crate::tool_settings::Setting::notice(
                    "S",
                    "Sınır",
                    "Sıfır kalınlıklı mahal sınırı; fiziksel duvar veya duvar metrajı oluşturmaz. Enter tek adımda uygular.",
                ),
            ];
            if let Some(why) = &self.wall_drawn.why {
                rows.push(crate::tool_settings::Setting::notice("E", "Durum", why));
            }
            return rows;
        }
        if self.shape != Shape::Wall {
            return Vec::new();
        }
        let mut rows = if self.curtain {
            crate::tool_settings::curtain_rows(&self.memory, format)
        } else {
            crate::tool_settings::wall_rows(&self.memory, &self.wall_offer, format)
        };
        // Kapanınca mahal (docs/adr/8022): Kapat writes the loop's room too.
        rows.push(crate::tool_settings::Setting::toggle(
            "M",
            "Kapanınca mahal",
            self.memory.wall_room,
        ));
        rows
    }
    /// Duvar's Kalınlık and Hiza in the value field after its locks (docs/adr/8018).
    fn cursor_settings(&self) -> &'static [&'static str] {
        if self.shape == Shape::Wall && self.separator_level.is_none() {
            &["E", "H"]
        } else {
            &[]
        }
    }
    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        if let Some(level) = &mut self.separator_level {
            if key != "L" || !level.choose(value) {
                return false;
            }
            self.see(cx);
            self.redraw_wall(cx);
            return true;
        }
        if self.shape != Shape::Wall {
            return false;
        }
        let taken = crate::tool_settings::wall_apply(key, value, cx);
        if taken {
            self.wall_ask = None;
        }
        self.see(cx);
        self.redraw_wall(cx);
        taken
    }
    fn option_choices(&self, key: &str) -> Vec<crate::tool::OptionChoice> {
        if let Some(level) = &self.separator_level {
            return if key == "L" {
                level.setting().choices
            } else {
                Vec::new()
            };
        }
        if self.shape != Shape::Wall || self.wall_ask.is_some() {
            return Vec::new();
        }
        wall::choices(key, &self.memory, &self.wall_offer)
    }

    fn choose_option(&mut self, key: &str, typed: &str, cx: &mut Context<'_>) -> bool {
        if self.separator_level.is_some() {
            return self.configure(key, typed, cx);
        }
        if self.shape != Shape::Wall || !matches!(key, "H" | "S") || (self.curtain && key == "S") {
            return false;
        }
        self.wall_ask = None;
        wall::choose(key, typed, cx);
        self.see(cx);
        self.redraw_wall(cx);
        true
    }

    /// A wall style's name is words: Space types a space.
    fn takes_words(&self) -> bool {
        self.wall_ask == Some(wall::Ask::Style)
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        // Biçim değiştir: the object under the pointer while one is picked; then the object reshaped.
        if self.shape == Shape::Reshape {
            match self.reshape_target {
                None => {
                    let hit = reshape_by::pick_at(p.raw, cx);
                    cx.selection.set_hover(hit);
                    self.hover = None;
                    return;
                }
                Some(t) => cx.selection.set_hover(Some(t.slot)),
            }
        }
        // Sürdür: the object under the pointer while one is picked; then the
        // object continued, its end following the pointer until fixed.
        if self.shape == Shape::Continue {
            match &mut self.cont {
                None => {
                    let hit = continuation::pick_at(p.raw, cx);
                    cx.selection.set_hover(hit);
                    self.hover = None;
                    return;
                }
                Some(t) => {
                    if t.open {
                        t.nearer(p.raw);
                        if let Some(first) = self.pts.first_mut() {
                            *first = t.end();
                        }
                    }
                    cx.selection.set_hover(Some(t.slot));
                }
            }
        }
        let point = self.constrain(p, cx);
        self.hover = Some(point);
        let traced = self.tracing() || self.streaming();
        self.hover_z = self.z_mode.on().then(|| {
            draw_z::snapped(point, p.snap, cx)
                .or_else(|| traced.then(|| self.work.z_at(point, cx)).flatten())
                .unwrap_or_else(|| cx.doc.settings().working_elevation())
        });
        // Akış: the pointer leaves a vertex every step it goes, where it is.
        if self.streaming()
            && let Some(last) = self.last()
            && dist(last, p.raw) >= self.memory.stream_step
        {
            self.pts.push(p.raw);
            self.bulges.push(0.0);
            self.note_traced(&[p.raw], cx);
        }
        // İzle's way to the cursor, for the preview.
        let end = self.end_for(point);
        self.way = match self.last() {
            Some(last) if self.tracing() => self.work.path(last, end, cx).map(|w| (last, end, w)),
            _ => None,
        };
        if self.inside_mode() {
            let region = self.face(point, cx);
            self.inside = Some((point, region));
        }
        // Biçim değiştir: what the line to the cursor would make of the object.
        if let (Shape::Reshape, Some(t)) = (self.shape, self.reshape_target) {
            let (sketch, _) = self.preview_path();
            self.reshaped = reshape_by::preview(&t, &sketch, cx);
        }
        // Delik ekle: the area the ring goes into, or would at a click here.
        if self.shape == Shape::Hole {
            let area = if self.pts.is_empty() {
                holes::target(point, cx)
            } else {
                self.target
            };
            cx.selection.set_hover(area);
            self.target_rings = area.map_or_else(Vec::new, |slot| holes::rings_of(slot, cx));
        }
        self.refill(true, cx);
        self.redraw_wall(cx);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        self.pressed_at = Some(p.screen);
        let point = self.constrain(p, cx);
        self.snapped.note(point, draw_z::snapped(point, p.snap, cx));
        if self.tracing() || self.streaming() {
            self.note_traced(&[point], cx);
        }
        self.accept(point, cx);
        self.pressed_at = None;
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        self.see(cx);
        let key = upper_tr(trim_white(text));
        if key == "L"
            && let Some(level) = &mut self.separator_level
        {
            level.next();
            self.redraw_wall(cx);
            return true;
        }
        // A wall style's name is words, whatever its letters (docs/adr/0339 §6).
        if self.wall_ask == Some(wall::Ask::Style) && key != "G" {
            self.wall_ask = None;
            wall::choose("S", text, cx);
            self.see(cx);
            self.redraw_wall(cx);
            return true;
        }
        if self.switch(&key, cx) || self.option(&key, cx) {
            return true;
        }
        // Lengths are typed in the project's unit (docs/adr/0165 §2) or with their own (docs/adr/0266); an angle
        // is not.
        let value = crate::points::plain_value(text, cx);
        let plain = value.map(|(n, _)| n);
        let metres = value.map_or(f64::NAN, |(_, m)| m);
        if let (Some(ask), Some(_)) = (self.wall_ask, plain) {
            self.wall_ask = None;
            wall::typed(ask, metres, cx);
            self.see(cx);
            self.redraw_wall(cx);
            return true;
        }
        if let Some(n) = plain.filter(|_| self.ask_width) {
            if n >= 0.0 {
                // The start width, then the end width (docs/adr/0288).
                match self.width_start {
                    None => self.width_start = Some(metres),
                    Some(start) => {
                        cx.memory.polyline_width = start;
                        cx.memory.polyline_width_end = metres;
                        self.memory.polyline_width = start;
                        self.memory.polyline_width_end = metres;
                        self.ask_width = false;
                        self.width_start = None;
                    }
                }
            } else {
                cx.say(
                    Level::Warn,
                    "Genişlik eksi olamaz; genişliksiz çizgi için 0 yazın.",
                );
            }
            return true;
        }
        if let Some(n) = plain.filter(|_| self.ask_step) {
            if n > 0.0 {
                cx.memory.stream_step = metres;
                self.memory.stream_step = metres;
                self.ask_step = false;
            } else {
                cx.say(Level::Warn, "Adım boyu sıfırdan büyük olmalı.");
            }
            return true;
        }
        if let Some(n) = plain {
            if self.ask_length {
                match (self.tangent(), self.last()) {
                    (Some(t), Some(last)) if n > 0.0 => {
                        self.ask_length = false;
                        self.accept(offset_along(last, t, metres), cx);
                    }
                    _ => cx.say(Level::Warn, "Uzunluk sıfırdan büyük olmalı."),
                }
                return true;
            }
            if self.arc_mode && self.typed_pair(n, metres, cx) {
                return true;
            }
            if self.arc_mode
                && let Spec::Angle { sweep: None } = self.spec
            {
                if n.abs() < 1e-9 || n.abs() >= 360.0 {
                    cx.say(Level::Warn, "İç açı 0 ile ±360 derece arasında olmalı.");
                } else {
                    self.spec = Spec::Angle {
                        sweep: Some((n * PI) / 180.0),
                    };
                }
                return true;
            }
            if self.arc_mode
                && let Spec::Radius { r: None } = self.spec
            {
                if n > 0.0 {
                    self.spec = Spec::Radius { r: Some(metres) };
                } else {
                    cx.say(Level::Warn, "Yarıçap sıfırdan büyük olmalı.");
                }
                return true;
            }
        }
        // A point typed with its Z (plan/geometri.md GM-42), or why the Z is not taken: Çoklu çizgi and Kapalı alan by
        // their Z mode; a wall's Z is its storey's; Sürdür and Biçim değiştir by the picked object's (decision 48). The
        // other shapes read three numbers as no point, as before.
        let edits = (self.shape == Shape::Continue && self.cont.is_some())
            || (self.shape == Shape::Reshape && self.reshape_target.is_some());
        let typed_z = match self.shape {
            Shape::Open | Shape::Closed | Shape::Wall => {
                draw_z::typed(text, self.z_mode, self.base(), self.hover, cx)
            }
            _ if edits => draw_z::typed(text, self.z_mode, self.base(), self.hover, cx),
            _ => None,
        };
        match typed_z {
            Some(Ok((p, z))) => {
                self.snapped.note(p, Some(z));
                self.accept(p, cx);
                return true;
            }
            Some(Err(why)) => {
                cx.say(Level::Warn, why);
                return true;
            }
            None => {}
        }
        // Object tracking has no line on the desktop yet: a bare number follows the cursor.
        match cx.typed_point(text, self.base(), self.hover) {
            Some(p) => {
                self.accept(p, cx);
                true
            }
            None => false,
        }
    }

    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        // Enter for the end width: the start's (docs/adr/0288).
        if self.ask_width {
            if let Some(start) = self.width_start {
                cx.memory.polyline_width = start;
                cx.memory.polyline_width_end = start;
                self.memory.polyline_width = start;
                self.memory.polyline_width_end = start;
            }
            self.ask_width = false;
            self.width_start = None;
            return Flow::Stay;
        }
        if self.pts.is_empty() {
            return Flow::Exit;
        }
        let revision = cx.doc.revision();
        self.finish(cx);
        if self.separator_level.is_some() && cx.doc.revision() != revision {
            Flow::Exit
        } else {
            Flow::Stay
        }
    }

    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        // Newest first: the tool's own Geri (G), which takes back the last
        // point (or the arc's through-point); with no point, the drawing's undo.
        !self.pts.is_empty() && self.option("G", cx)
    }

    /// Esc on a wall chain (docs/adr/8001): a question asked is left first; then the segments already drawn are written
    /// as Enter writes them and the tool stays for the next chain, as a first Esc commonly ends a chain and keeps
    /// what was drawn. The next Esc leaves. A chain without a finished segment has nothing to keep.
    fn cancel(&mut self, cx: &mut Context<'_>) -> bool {
        if self.shape != Shape::Wall || self.separator_level.is_some() {
            return false;
        }
        if self.wall_ask.take().is_some() {
            self.see(cx);
            return true;
        }
        if self.pts.len() < Shape::Wall.min() {
            return false;
        }
        let segments = self.pts.len() - 1;
        let revision = cx.doc.revision();
        self.finish(cx);
        if cx.doc.revision() != revision {
            cx.say(Level::Info, esc_kept(segments));
        }
        true
    }

    fn preview(&self, format: &Format) -> Preview {
        if self.inside_mode() {
            return self.inside_preview(format);
        }
        if self.fixed() {
            return self.fixed_preview(format);
        }
        let end = self.hover.map(|h| self.end_for(h));
        // İzle: the way along the line work in place of the straight segment,
        // while it still goes from the last point to the cursor.
        let way = self.preview_way(end);
        let hb = end
            .filter(|_| way.is_none())
            .and_then(|e| self.next_bulge(e));
        let (pts, mut bulges) = self.preview_path();
        bulges.push(0.0);
        let area_shape = self.closed() && pts.len() >= 3;
        let ring = area_shape.then(|| bulge_path_outline(&pts, Some(&bulges), true, DEFAULT_STEP));
        let path = if self.separator_level.is_some() {
            Vec::new()
        } else {
            bulge_path_outline(&pts, Some(&bulges), false, DEFAULT_STEP)
        };
        let last = self.last();
        let mut guides = Vec::new();
        // Helper lines for points given before the end point.
        let guide = match self.spec {
            Spec::Second { via } => via,
            Spec::Centre { c } => c,
            _ => self.arc_via,
        };
        match (guide, last, self.hover) {
            (Some(guide), Some(last), _) => guides.push([last, guide]),
            (None, Some(last), Some(hover)) if self.arc_mode && hb.is_none() => {
                guides.push([last, hover]);
            }
            _ => {}
        }
        if let (Spec::Centre { c: Some(c) }, Some(hover)) = (self.spec, self.hover) {
            guides.push([c, hover]);
        }
        let tag = match (self.hover, last, end) {
            (Some(hover), Some(last), Some(end)) => {
                let arc = hb.and_then(|b| bulge_arc(last, end, b));
                let mut lines = match (way, arc) {
                    (Some(w), _) => vec![
                        format.length(w.length),
                        format!("İzle: {} köşe", w.pts.len().saturating_sub(2)),
                    ],
                    (None, Some(a)) => vec![
                        format!("Yay r {}", format.length(a.r)),
                        format!("Yay boyu {}", format.length(a.r * a.sweep.abs())),
                    ],
                    (None, None) => vec![
                        self.on_ellipsoid(&[last, end], None, false).map_or_else(
                            || format.length(dist(last, end)),
                            |(l, _)| format.length(l),
                        ),
                        format!(
                            "{} {}",
                            format.direction_name(),
                            format.direction(bearing_grad(last, end))
                        ),
                    ],
                };
                if self.shape == Shape::MeasureLength {
                    let total = self
                        .on_ellipsoid(&pts, Some(&bulges), false)
                        .map_or_else(|| bulge_path_length(&pts, Some(&bulges), false), |(l, _)| l);
                    lines.push(format!("Toplam {}", format.length(total)));
                }
                if area_shape {
                    let area = self
                        .on_ellipsoid(&pts, Some(&bulges), true)
                        .and_then(|(_, a)| a)
                        .unwrap_or_else(|| bulge_ring_area(&pts, Some(&bulges)).abs());
                    lines.push(format!("Alan {}", format.area(area)));
                }
                // Duvar: the loop so far, to the cursor and back to its first corner, on the walls' path
                // (docs/adr/8022): what Kapat would close.
                if self.shape == Shape::Wall && self.separator_level.is_none() && pts.len() >= 3 {
                    let area = bulge_ring_area(&pts, Some(&bulges)).abs();
                    lines.push(format!("Döngü alanı {}", format.area(area)));
                }
                // Biçim değiştir: the object's size after the line, with the change.
                if let Some(r) = &self.reshaped {
                    lines.push(r.line.clone());
                }
                // Duvar: why the wall to the cursor cannot be drawn.
                if let Some(why) = &self.wall_drawn.why {
                    lines.push(why.clone());
                }
                // The Z the cursor's point takes, when the object has Zs (docs/adr/9407 decision 35).
                if let Some(z) = self.hover_z {
                    lines.push(format!("Z {}", format.length_bare(z)));
                }
                // Bitişik alan: the path's length and the region's area.
                if self.shape == Shape::Adjoin {
                    let length = bulge_path_length(&pts, Some(&bulges), false);
                    lines.push(format!("Yol {}", format.length(length)));
                    if !self.region.is_empty() {
                        let area: f64 = self.region.iter().map(net_area).sum();
                        lines.push(format!("Alan {}", format.area(area)));
                    }
                }
                Some(Tag { at: hover, lines })
            }
            _ => None,
        };
        // The area last measured stays in view, dashed, until the next
        // measurement starts; Bitişik alan's region is filled.
        // Delik ekle: the area the ring goes into, lightly filled under the ring.
        let target = (!self.target_rings.is_empty()).then(|| Area {
            rings: self.target_rings.clone(),
            fill: 0.12,
            width: 1.0,
            dash: None,
            fill_tone: Tone::Accent,
        });
        let reshaped_area = self.reshaped.as_ref().and_then(|r| r.area.clone());
        let areas = target
            .into_iter()
            .chain(reshaped_area)
            .chain(
                self.measured
                    .iter()
                    .map(|region| region_area(region, 0.1, Some([5.0, 4.0]))),
            )
            .chain(self.region.iter().map(|r| region_area(r, 0.16, None)))
            .chain(self.band_preview(&pts, &bulges))
            .chain(self.wall_drawn.areas.iter().cloned())
            .collect();
        Preview {
            path,
            ring,
            guides,
            areas,
            strokes: self
                .reshaped
                .as_ref()
                .and_then(|r| r.stroke.clone())
                .into_iter()
                .chain(self.wall_drawn.strokes.iter().cloned())
                .collect(),
            tracking: tag.as_ref().and(self.tracking),
            tag,
            ..Preview::default()
        }
    }
}
