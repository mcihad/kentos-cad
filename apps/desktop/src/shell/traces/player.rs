//! The player: it drives the real [`App`] with what its window would send,
//! step by step, and reads back what a step can see (the web runner's
//! `act` and `observe`).

use crate::gis;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use iced::futures::StreamExt;
use iced::keyboard::Modifiers;
use iced::time::Instant;
use iced::{Point, Rectangle, Task, event, mouse, window};

use kentos_commands::{DocumentSnapshotV1, Entity};
use kentos_geometry_core::text::paragraph::Toggle;
use kentos_render_wgpu::Vec2;

use crate::app::{App, Message, Picker};
use crate::document::Document;
use crate::keys;
use crate::marks::snap_name;
use crate::viewport::{self, Gesture};

use super::answers::Control;
use super::command_line::CommandLine;
use super::compare::compare;
use super::folder;
use super::format::{Step, Trace};
use super::keyboard::{Stroke, Variant, chord_stroke, stroke_for};

/// Where the drawing area is in the test runner's window (logical pixels): the
/// place a 1440 × 900 window gives it, with an odd size and a half-pixel
/// top so pixel rounding is exercised.
#[cfg(any(test, feature = "testing"))]
pub const AREA: Rectangle = Rectangle {
    x: 0.0,
    y: 123.5,
    width: 1119.0,
    height: 641.0,
};

/// The newest object as a step sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    pub kind: String,
    /// A path's corners, a line's two ends, a point's place, an arc's start
    /// and end (counter-clockwise, as stored); absolute.
    pub pts: Vec<[f64; 2]>,
    pub bulges: Vec<f64>,
    /// A circle's or an arc's centre (absolute) and radius (docs/adr/0032).
    pub center: Option<[f64; 2]>,
    pub radius: Option<f64>,
    /// A text's content (docs/adr/0144 §7).
    pub text: Option<String>,
    /// A text's alignment's name (none: the left of the baseline), width
    /// factor and mask (docs/adr/0145).
    pub align: Option<String>,
    pub width_factor: Option<f64>,
    pub mask: Option<bool>,
    /// A text's turn in degrees.
    pub rotation: Option<f64>,
    /// A text's curve's vertices past its point; none for a straight text (docs/adr/0196).
    pub curve: Option<usize>,
    /// A text's height on the ground (docs/adr/0175).
    pub height: Option<f64>,
    /// A leader's arrowhead's name; none the filled arrow (docs/adr/0146).
    pub arrow: Option<String>,
    /// A dimension's direction in degrees: a linear one's measured, an
    /// ordinate's axis (docs/adr/0147).
    pub angle: Option<f64>,
    /// The text beside it (a survey point's name), its attributes and a
    /// point's elevation (docs/adr/0152).
    pub label: Option<String>,
    pub attrs: std::collections::BTreeMap<String, String>,
    pub z: Option<f64>,
    /// The outer path's vertex elevations, a line's two ends', `None` none
    /// (docs/adr/0142, 0160); empty for other kinds.
    pub zs: Vec<Option<f64>>,
    /// An area's holes, in all its parts (docs/adr/0173 §5); none for other kinds.
    pub holes: Option<usize>,
    /// The slot of the object a linked text writes the label of (0 when no
    /// object of the drawing has its id) and its scale (docs/adr/0175 §4);
    /// none for a text of its own and other kinds.
    pub label_of: Option<u32>,
    pub label_scale: Option<f64>,
    /// An associative dimension's references: `a`, `b:vertex_gone` (docs/adr/0249 §3).
    pub refs: Vec<String>,
    /// A multi-line text's box width, line spacing and runs (docs/adr/0182); none for other kinds.
    pub box_width: Option<f64>,
    pub line_spacing: Option<f64>,
    pub runs: Vec<kentos_commands::TextRun>,
    /// Its own symbol, colour and line weight, and its layer's name (docs/adr/0176 §3).
    pub symbol: Option<String>,
    pub color: Option<String>,
    pub line_weight: Option<f64>,
    pub layer: String,
    /// A text's style and face, a dimension's style and look (docs/adr/0183); none for other kinds.
    pub face: Option<kentos_commands::TextFace>,
    pub look: Option<kentos_commands::DimensionLook>,
    /// A table's cells and look (docs/adr/0184); none for other kinds.
    pub table: Option<TableSeen>,
    /// A hatch's pattern and how many objects it follows (docs/adr/0186); none for other kinds.
    pub pattern: Option<super::format::HatchPatternSeen>,
    pub assoc: Option<usize>,
}

/// A table as a step sees it: its cells, sizes, merged ranges, columns'
/// alignment by name, heading row, lines by name, frame width and source's kind.
#[derive(Debug, Clone, PartialEq)]
pub struct TableSeen {
    pub cells: Vec<Vec<String>>,
    pub rows: Vec<f64>,
    pub columns: Vec<f64>,
    pub merges: Vec<kentos_commands::CellRange>,
    pub aligns: Option<Vec<String>>,
    pub header: bool,
    pub grid: Option<String>,
    pub frame: Option<f64>,
    pub source: Option<String>,
}

impl Seen {
    /// An object of `doc` as a step sees it: a path's corners; a line's two
    /// ends; a point's or a text's place; an arc's start and end; a
    /// dimension's measured points.
    pub fn of(e: &Entity, doc: &kentos_domain::Document) -> Self {
        let (pts, bulges) = match e {
            Entity::Polygon(p) | Entity::Polyline(p) => (
                p.pts.iter().map(|v| [v.x, v.y]).collect(),
                p.bulges.clone().unwrap_or_default(),
            ),
            Entity::Line(l) => (vec![[l.a.x, l.a.y], [l.b.x, l.b.y]], Vec::new()),
            Entity::Point(p) => (vec![[p.p.x, p.p.y]], Vec::new()),
            Entity::Text(t) => (vec![[t.p.x, t.p.y]], Vec::new()),
            // A table's top left corner (docs/adr/0184).
            Entity::Table(t) => (vec![[t.p.x, t.p.y]], Vec::new()),
            // A leader's vertices, the tip first (docs/adr/0146).
            Entity::Leader(l) => (l.pts.iter().map(|v| [v.x, v.y]).collect(), Vec::new()),
            // A hatch's outer ring (docs/adr/0186 §6: it follows its objects).
            Entity::Hatch(h) => (h.ring.iter().map(|v| [v.x, v.y]).collect(), Vec::new()),
            // A picture's part shown: its clip's corners, else its frame's (docs/adr/0192).
            Entity::Image(i) => (
                kentos_geometry_core::geom::image::shown(
                    &kentos_native_application::geometry::core_image(&i.image),
                )
                .iter()
                .map(|v| [v.x, v.y])
                .collect(),
                Vec::new(),
            ),
            Entity::Arc(a) => (
                [a.a0, a.a1]
                    .iter()
                    .map(|t| [a.c.x + a.r * t.cos(), a.c.y + a.r * t.sin()])
                    .collect(),
                Vec::new(),
            ),
            // A spline's fit points; an ellipse's axis ends (major, minor,
            // counter-clockwise) or an elliptical arc's start and end; a
            // construction line's point and one metre along it (docs/adr/0057).
            Entity::Spline(s) => (s.pts.iter().map(|v| [v.x, v.y]).collect(), Vec::new()),
            // A NURBS curve's control points (docs/adr/0259).
            Entity::Nurbs(n) => (n.ctrl.iter().map(|v| [v.x, v.y]).collect(), Vec::new()),
            // A wall's path as drawn (docs/adr/0339 §1).
            Entity::Wall(w) => (
                w.wall.pts.iter().map(|v| [v.x, v.y]).collect(),
                w.wall.bulges.clone().unwrap_or_default(),
            ),
            // An opening's jambs (docs/adr/0341 §1).
            Entity::Opening(o) => (
                o.opening.place.iter().map(|v| [v.x, v.y]).collect(),
                Vec::new(),
            ),
            // A space's first ring (docs/adr/0342 §1).
            Entity::Space(s) => (
                s.space
                    .parts
                    .first()
                    .map(|p| p.outer.pts.iter().map(|v| [v.x, v.y]).collect())
                    .unwrap_or_default(),
                Vec::new(),
            ),
            // A slab's first ring (docs/adr/0722 §1).
            Entity::Slab(s) => (
                s.slab
                    .parts
                    .first()
                    .map(|p| p.outer.pts.iter().map(|v| [v.x, v.y]).collect())
                    .unwrap_or_default(),
                Vec::new(),
            ),
            // A grid's ends, a stair's or ramp's walking line, a column's centre (docs/adr/0343 §1).
            Entity::Grid(g) => (g.grid.pts.iter().map(|v| [v.x, v.y]).collect(), Vec::new()),
            Entity::Stair(st) => (
                st.stair.pts.iter().map(|v| [v.x, v.y]).collect(),
                Vec::new(),
            ),
            Entity::Ramp(r) => (r.ramp.pts.iter().map(|v| [v.x, v.y]).collect(), Vec::new()),
            Entity::Tag(t) => (vec![[t.tag.at.x, t.tag.at.y]], Vec::new()),
            Entity::ViewMark(m) => (
                m.mark.points.iter().map(|v| [v.x, v.y]).collect(),
                Vec::new(),
            ),
            Entity::Column(c) => (vec![[c.column.at.x, c.column.at.y]], Vec::new()),
            Entity::Ellipse(e) => {
                let at = |t: f64| {
                    let (m, r) = (e.major, e.ratio);
                    [
                        e.c.x + m.x * kentos_num::cos(t) - m.y * r * kentos_num::sin(t),
                        e.c.y + m.y * kentos_num::cos(t) + m.x * r * kentos_num::sin(t),
                    ]
                };
                let pts = if e.t0 == e.t1 {
                    (0..4)
                        .map(|i| at(f64::from(i) * std::f64::consts::FRAC_PI_2))
                        .collect()
                } else {
                    vec![at(e.t0), at(e.t1)]
                };
                (pts, Vec::new())
            }
            Entity::Xline(x) | Entity::Ray(x) => (
                vec![[x.p.x, x.p.y], [x.p.x + x.dir.x, x.p.y + x.dir.y]],
                Vec::new(),
            ),
            // A dimension's measured points, and an angle's vertex (docs/adr/0061).
            Entity::Dimension(d) => (
                [d.a, d.b].iter().chain(&d.c).map(|v| [v.x, v.y]).collect(),
                Vec::new(),
            ),
            // An insert's point, and where the definition's points one metre
            // east and north of its base go: turn, scale and mirror (docs/adr/0144).
            Entity::Insert(i) => {
                let (s, c) = kentos_num::sin_cos(i.rotation);
                let k = if i.mirror { -1.0 } else { 1.0 };
                let (x, y, m) = (i.p.x, i.p.y, i.scale);
                (
                    vec![
                        [x, y],
                        [x + m * c, y + m * s],
                        [x - m * k * s, y + m * k * c],
                    ],
                    Vec::new(),
                )
            }
            _ => (Vec::new(), Vec::new()),
        };
        let (center, radius) = match e {
            Entity::Circle(c) => (Some([c.c.x, c.c.y]), Some(c.r)),
            Entity::Arc(a) => (Some([a.c.x, a.c.y]), Some(a.r)),
            Entity::Ellipse(e) => (Some([e.c.x, e.c.y]), None),
            _ => (None, None),
        };
        Seen {
            kind: e.kind().to_owned(),
            pts,
            bulges,
            center,
            radius,
            text: match e {
                Entity::Text(t) => Some(t.text.clone()),
                Entity::Leader(l) => l.text.clone(),
                _ => None,
            },
            align: match e {
                Entity::Text(t) => t.align.map(|a| a.name().to_owned()),
                _ => None,
            },
            width_factor: match e {
                Entity::Text(t) => Some(t.width_factor.unwrap_or(1.0)),
                _ => None,
            },
            mask: match e {
                Entity::Text(t) => Some(t.mask),
                Entity::Leader(l) => Some(l.mask),
                Entity::Dimension(d) => Some(d.mask),
                _ => None,
            },
            rotation: match e {
                Entity::Text(t) => Some(t.rotation),
                Entity::Leader(l) => Some(l.rotation),
                _ => None,
            },
            curve: match e {
                Entity::Text(t) => t.path.as_ref().map(|c| c.pts.len()),
                _ => None,
            },
            height: match e {
                Entity::Text(t) => Some(t.height),
                Entity::Dimension(d) => Some(d.height),
                _ => None,
            },
            arrow: match e {
                Entity::Leader(l) => l.arrow.map(|a| a.name().to_owned()),
                _ => None,
            },
            angle: match e {
                Entity::Dimension(d) => d.angle,
                _ => None,
            },
            label: e.base().label.clone(),
            attrs: e.base().attrs.clone(),
            z: match e {
                Entity::Point(p) => p.z,
                Entity::Circle(c) => c.z,
                Entity::Arc(a) => a.z,
                _ => None,
            },
            zs: match e {
                Entity::Line(l) => vec![l.za, l.zb],
                Entity::Polygon(p) | Entity::Polyline(p) => {
                    p.zs.clone().unwrap_or_else(|| vec![None; p.pts.len()])
                }
                _ => Vec::new(),
            },
            holes: match e {
                Entity::Polygon(p) => Some(
                    p.holes.as_ref().map_or(0, Vec::len)
                        + p.parts
                            .iter()
                            .flatten()
                            .map(|part| part.holes.as_ref().map_or(0, Vec::len))
                            .sum::<usize>(),
                ),
                Entity::Hatch(h) => Some(h.holes.as_ref().map_or(0, Vec::len)),
                _ => None,
            },
            label_of: match e {
                Entity::Text(t) => t.label_of.map(|id| {
                    doc.slot_of(kentos_domain::Uuid::from_bytes(id.0))
                        .map_or(0, |slot| slot.0)
                }),
                _ => None,
            },
            refs: match e {
                Entity::Dimension(d) => d.refs.as_ref().map_or_else(Vec::new, |r| {
                    r.each()
                        .map(|(k, s)| match &s.broken {
                            Some(why) => format!("{k}:{why}"),
                            None => k.to_owned(),
                        })
                        .collect()
                }),
                _ => Vec::new(),
            },
            label_scale: match e {
                Entity::Text(t) => t.label_scale,
                _ => None,
            },
            box_width: match e {
                Entity::Text(t) => t.paragraph.box_width,
                _ => None,
            },
            line_spacing: match e {
                Entity::Text(t) => t.paragraph.line_spacing,
                _ => None,
            },
            runs: match e {
                Entity::Text(t) => t.paragraph.runs.clone(),
                _ => Vec::new(),
            },
            symbol: e.base().symbol.clone(),
            color: e.base().color.clone(),
            line_weight: e.base().line_weight,
            layer: doc
                .layers()
                .get(&e.base().layer_id)
                .map_or_else(String::new, |l| l.name.clone()),
            face: match e {
                Entity::Text(t) => Some(t.face.clone().into_inner()),
                _ => None,
            },
            look: match e {
                Entity::Dimension(d) => Some(d.look.clone()),
                _ => None,
            },
            table: match e {
                Entity::Table(t) => Some(TableSeen {
                    cells: t.cells.clone(),
                    rows: t.rows.clone(),
                    columns: t.columns.clone(),
                    merges: t.merges.clone(),
                    aligns: t
                        .aligns
                        .as_ref()
                        .map(|a| a.iter().map(|x| x.name().to_owned()).collect()),
                    header: t.header,
                    grid: t.grid.map(|g| g.name().to_owned()),
                    frame: t.frame,
                    source: t.source.as_ref().map(|s| s.kind().to_owned()),
                }),
                _ => None,
            },
            pattern: match e {
                Entity::Hatch(h) => Some(super::format::HatchPatternSeen {
                    kind: serde_json::to_value(h.pattern.kind)
                        .ok()
                        .and_then(|v| v.as_str().map(str::to_owned))
                        .unwrap_or_default(),
                    name: h.pattern.name.clone(),
                    shape: h.pattern.gradient.as_ref().and_then(|g| {
                        serde_json::to_value(g.shape)
                            .ok()
                            .and_then(|v| v.as_str().map(str::to_owned))
                    }),
                }),
                _ => None,
            },
            assoc: match e {
                Entity::Hatch(h) => Some(
                    h.assoc
                        .as_ref()
                        .map_or(0, |a| 1 + a.islands.len() + a.cutouts.len()),
                ),
                _ => None,
            },
        }
    }
}

/// What a trace step can see.
#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    pub tool: String,
    pub points: usize,
    /// The prompt's whole text.
    pub prompt: String,
    /// What the step wrote to the command line, in order, at every level.
    pub messages: Vec<String>,
    pub options: Vec<String>,
    pub dynamic_input: Option<String>,
    pub command_line: String,
    pub entities: usize,
    pub newest: Option<Seen>,
    pub can_undo: bool,
    pub can_redo: bool,
    pub dirty: bool,
    pub log: Option<String>,
    pub metres_per_pixel: f64,
    /// The view's centre, absolute.
    pub view_center: [f64; 2],
    pub selected: Vec<u32>,
    pub hover: Option<u32>,
    /// Sıradakini seç's chip: the candidate chosen, of how many.
    pub cycle: Option<super::format::CycleSeen>,
    /// The snap marker's kind, as the web names it.
    pub snap: Option<String>,
    /// Every object's id in the drawing's order.
    pub ids: Vec<u32>,
    /// Every object by its id (the `objects` expectation, docs/adr/0037).
    pub objects: BTreeMap<u32, Seen>,
    /// Object tracking's acquired points, absolute (docs/adr/0085).
    pub track_points: Vec<[f64; 2]>,
    /// The lock, absolute.
    pub track: Option<TrackSeen>,
    /// The open window's title (answers.rs).
    pub dialog: Option<String>,
    /// The bottom panel's open tab, by its title (docs/adr/0178).
    pub panel: Option<String>,
    /// Arama's count line and rows, while its tab is open.
    pub search: Option<(String, Vec<String>)>,
    /// Adres's status line and rows, while its tab is open (docs/adr/0229 §13).
    pub address: Option<(String, Vec<String>)>,
    /// Öznitelik tablosu's count, headers and rows, while its tab is open.
    pub feature_table: Option<(String, Vec<String>, Vec<String>)>,
    /// Grafik's kind, headers, rows and marked elements (1 first), while its tab is open.
    pub chart: Option<crate::charts::ChartSeen>,
    /// İstatistik's count and summary rows, while its tab is open.
    pub statistics: Option<(String, Vec<String>)>,
    /// Topoloji's count line and rows, while its tab is open.
    pub topology: Option<(String, Vec<String>)>,
    /// The place the data search marked, absolute.
    pub mark: Option<[f64; 2]>,
    /// Genel bakış's extent, absolute, while it shows (docs/adr/0181).
    pub overview: Option<Option<[f64; 4]>>,
    /// Büyüteç's zoom, side and centre (absolute) while it shows.
    pub magnifier: Option<(u32, &'static str, Option<[f64; 2]>)>,
    /// Zaman sürgüsü's words, position and last while it is open (docs/adr/0210 §5).
    pub time: Option<(String, i64, i64)>,
    /// The digitizing locks' words (docs/adr/0166 §6).
    pub locks: Vec<String>,
    /// What rules the next point's place now (docs/adr/0268 §1); read only when a step expects it.
    pub aid: Option<&'static str>,
    /// The active layer's groups and name (docs/adr/0176 §3).
    pub active_layer: Vec<String>,
    /// The layers and groups hidden or locked of their own, by their paths (docs/adr/0177 §1).
    pub hidden_layers: Vec<String>,
    pub locked_layers: Vec<String>,
    pub layers: Vec<String>,
    /// The layer tree's counts by path, as its rows show them (docs/adr/0211 §4).
    pub layer_counts: std::collections::BTreeMap<String, String>,
    /// The layers' Katman çizimi by path, where they have one (docs/adr/0226 §3, §4).
    pub layer_compose: std::collections::BTreeMap<String, serde_json::Value>,
    /// Every object's label pins, by its id, where it has any (docs/adr/0212 §2).
    pub label_pins: BTreeMap<u32, Vec<kentos_commands::LabelPin>>,
    /// The project's named views, in order (docs/adr/0789 §2).
    pub named_views: Vec<kentos_commands::NamedView>,
    /// The colour and line weight new objects take now.
    pub current_color: Option<String>,
    pub current_weight: Option<f64>,
    /// Bilgi's card while it shows (docs/adr/0225 §5).
    pub info_card: Option<InfoCardSeen>,
    /// The bonds in the way marked now, their words (docs/adr/0790 §1).
    pub bonds_in_way: Vec<String>,
    /// The refusal's card: its way through, `""` with none (docs/adr/0790 §2).
    pub bond_notice: Option<String>,
    /// The card of a call that joins vertices with Zs and vertices without is open (docs/adr/9407 decision 12).
    pub mixed_notice: bool,
}

/// Bilgi's card as a step sees it: the object's id, the title, the rows (“ad: değer”), the text, the
/// actions' names and the attachments' count.
#[derive(Clone, Debug, PartialEq)]
pub struct InfoCardSeen {
    pub id: u32,
    pub title: String,
    pub rows: Vec<String>,
    pub text: Option<String>,
    pub actions: Vec<String>,
    pub targets: Vec<String>,
    pub attachments: usize,
}

/// Object tracking's lock as a step sees it: the point and each line's origin and angle.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackSeen {
    pub point: [f64; 2],
    pub lines: Vec<([f64; 2], f64)>,
}

/// What takes a `shot` step's picture: the app, the picture's name, and
/// whether the command line has the keyboard.
pub type Shot<'s> = &'s mut dyn FnMut(&mut App, &str, bool);

/// Plays a trace on an app.
pub struct Player<'a> {
    pub app: &'a mut App,
    trace: &'a Trace,
    variant: Variant,
    origin: Vec2,
    area: Rectangle,
    gesture: Gesture,
    clock: Instant,
    /// The command line's own state: its keyboard, its suggestion list, its focus reports.
    line: CommandLine,
    file: PathBuf,
    /// Where Yazı's field over the drawing was open after the last step, and
    /// whether it opened since and nothing was typed in it yet: Artır's
    /// number in it is chosen, and typing replaces it (the widget's `select_all`).
    field_at: Option<Vec2>,
    field_fresh: bool,
    /// The pointer goes to the trace's point itself, not to the device pixel
    /// it falls in (`exact_pointer`).
    exact: bool,
}

impl<'a> Player<'a> {
    /// Opens the trace's drawing in `app` and sets the view, the draft aids
    /// and the preferences. `area` is where the
    /// drawing area is; `file` answers the file picker.
    pub fn new(
        app: &'a mut App,
        trace: &'a Trace,
        variant: Variant,
        area: Rectangle,
        file: PathBuf,
    ) -> Result<Self, String> {
        let d = &trace.draft;
        let bytes = std::fs::read(folder().join(&trace.document))
            .map_err(|e| format!("{}: {e}", trace.document))?;
        // Opened as a new drawing: no path, so a save goes to the picker's file. A KCAD v2 file (its constraints, a
        // drawing's bonds: docs/adr/0790) or the v1 JSON.
        let doc = if bytes.starts_with(b"\x89KCAD") {
            let snapshot =
                kentos_kcad::decode(&bytes).map_err(|e| format!("{}: {e}", trace.document))?;
            Document::from_v2(snapshot, None)?
        } else {
            let text = String::from_utf8(bytes).map_err(|e| format!("{}: {e}", trace.document))?;
            let snapshot = DocumentSnapshotV1::from_json(&text)
                .map_err(|e| format!("{}: {e}", trace.document))?;
            Document::new(snapshot, None)?
        };
        let mut player = Self {
            app,
            trace,
            variant,
            origin: Vec2::new(trace.view.center[0], trace.view.center[1]),
            area,
            gesture: Gesture::default(),
            clock: Instant::now(),
            line: CommandLine::default(),
            file,
            field_at: None,
            field_fresh: false,
            exact: false,
        };
        player.app.picker = Picker::File(match &trace.open_file {
            Some(name) => super::folder().join(name),
            None => player.file.clone(),
        });
        // Object tracking's dwell passes on the player's clock (`rest`), never
        // on a thread's: a move that crosses a snap acquires nothing (docs/adr/0085).
        player.app.dwell_on_time = false;
        // Through the settings, as the web runner sets its signals: a toggle
        // later (F3, F8) starts from these, and the other drafting values
        // (snap kinds, apertures, polar step) are the settings' defaults.
        let refused = player.app.settings.choose(&[
            ("drafting.grid", d.grid.into()),
            ("drafting.ortho", d.ortho.into()),
            ("drafting.polar", d.polar.into()),
            ("drafting.snap", d.snap.into()),
            ("drafting.tracking", d.tracking.into()),
            ("drafting.topology", d.topology.into()),
            ("drafting.topologyPoints", d.topology_points.into()),
            (
                "drafting.overlap",
                d.overlap
                    .clone()
                    .unwrap_or_else(|| "allow".to_owned())
                    .into(),
            ),
            (
                "drafting.cursorInput",
                trace.prefs.cursor_input.unwrap_or(true).into(),
            ),
            // A trace's right click is the quick right click: Enter for a command that takes a
            // confirm, the time-sensitive right click, which the desktop has on this choice; its
            // own default opens the menu of what is going on (docs/adr/0622 §6, drawing_menus.rs).
            (crate::drawing_menus::RIGHT_CLICK_ENTER, true.into()),
            (
                "graphics.highlightColor",
                trace
                    .prefs
                    .highlight_color
                    .clone()
                    .unwrap_or_else(|| "accent".to_owned())
                    .into(),
            ),
            (
                "graphics.highlightWidth",
                trace.prefs.highlight_width.unwrap_or(1).into(),
            ),
        ]);
        if !refused.is_empty() {
            return Err(format!("{}: ayarlar alınmadı: {refused:?}", trace.id));
        }
        player.app.overlap_layers = d.overlap_layers.clone();
        player.app.apply_settings();
        // The area reports its place first, as it does before any pointer event.
        player.mouse(mouse::Event::CursorLeft, mouse::Cursor::Unavailable)?;
        player.apply(Message::Opened(Some(Ok(Box::new(doc)))))?;
        let camera = &mut player.app.viewport.camera;
        camera.center = player.origin;
        camera.scale = 1.0 / trace.view.metres_per_pixel;
        Ok(player)
    }

    /// Puts the pointer on the trace's point itself, a fraction of a pixel as
    /// it may be, as the web's player does: a usage scenario's pictures of the
    /// two platforms then show what the same points give (`kentos-cad
    /// kullan`). The tests keep the screen's device pixels.
    pub fn exact_pointer(&mut self) {
        self.exact = true;
    }

    /// Plays the steps up to and including `last` (all when `None`);
    /// returns every expectation that did not hold, by step. A step that
    /// cannot be played ends the trace.
    pub fn play(&mut self, last: Option<usize>) -> Vec<String> {
        self.play_with(last, None)
    }

    /// Plays the whole trace, calling `shot` at each `shot` step with the app,
    /// the picture's name and whether the command line has the keyboard (so
    /// the picture can show its suggestion list); the expectations' problems.
    pub fn play_shots(&mut self, shot: Shot<'_>) -> Vec<String> {
        self.play_with(None, Some(shot))
    }

    fn play_with(&mut self, last: Option<usize>, mut shot: Option<Shot<'_>>) -> Vec<String> {
        let mut problems = Vec::new();
        for (i, step) in self.trace.steps.iter().enumerate() {
            if last.is_some_and(|last| i >= last) {
                break;
            }
            if let (Some(name), Some(take)) = (&step.shot, shot.as_mut()) {
                let line = self.line_has_keyboard();
                take(self.app, name, line);
                continue;
            }
            let label = format!("adım {} {}", i + 1, describe(step));
            let said = self.app.log.last_id();
            if let Err(error) = self.act(step) {
                problems.push(format!("{label}: {error}"));
                break;
            }
            if let Some(expect) = &step.expect {
                let mut seen = self.observe();
                if expect.aid.is_some() {
                    seen.aid = self.app.aid_now().map(kentos_interaction::Aid::key);
                }
                seen.messages = self
                    .app
                    .log
                    .lines()
                    .filter(|line| line.id > said)
                    .map(|line| line.text.clone())
                    .collect();
                let mut bad = compare(expect, &seen, self.trace);
                if let Some(want) = &expect.journal {
                    bad.extend(super::journal::problems(self.app, self.trace, want));
                }
                if !bad.is_empty() {
                    problems.push(format!("{label}: {}", bad.join("; ")));
                }
            }
        }
        problems
    }

    fn act(&mut self, step: &Step) -> Result<(), String> {
        self.keep_labels();
        let done = self.act_step(step);
        let at = self.app.cad.text_field.as_ref().map(|f| f.at);
        if at.is_some() && at != self.field_at {
            self.field_fresh = true;
        }
        self.field_at = at;
        done
    }

    /// The drawing area's labels placed and kept as drawing it does every frame (docs/adr/0212 §3.8):
    /// the label tools find the label clicked among them, and the player draws no picture.
    fn keep_labels(&self) {
        let camera = &self.app.viewport.camera;
        let view = camera.visible_bounds();
        let _ = self.app.spatial.labels_shown(
            kentos_interaction::Vec2::new(view.min_x, view.min_y),
            kentos_interaction::Vec2::new(view.max_x, view.max_y),
            camera.scale,
            self.app.label_size(),
            self.app.label_engine().options,
            true,
        );
    }

    fn act_step(&mut self, step: &Step) -> Result<(), String> {
        // An object template, as choosing it does (docs/adr/0176 §3).
        if let Some(id) = &step.template {
            return self.apply(Message::DrawTemplate(id.clone()));
        }
        // Şablonu uygula, as the panel's Seçili nesnelere uygula does (§6).
        if let Some(id) = &step.apply_template {
            return self.apply(Message::ApplyTemplate(id.clone()));
        }
        // Shift pressed or let go with the pointer still (docs/adr/0268 §2).
        if let Some(held) = step.hold {
            let modifiers = if held {
                Modifiers::SHIFT
            } else {
                Modifiers::empty()
            };
            return self.apply(Message::Modifiers(modifiers));
        }
        if let Some(id) = &step.run {
            let command = crate::catalog::catalog()
                .get(id)
                .ok_or(format!("{id}: böyle bir komut yok"))?;
            return self.apply(Message::Run(command.id));
        }
        // The bottom panel's Arama tab, answered by its controls (docs/adr/0178).
        if let Some(title) = &step.panel {
            return self.answer_panel(title, step);
        }
        // Genel bakış's picture pressed where it shows the point (docs/adr/0181).
        if let Some([e, n]) = step.overview {
            let world = Vec2::new(self.origin.x + e, self.origin.y + n);
            let at = self
                .app
                .overview_point(world)
                .ok_or("Genel bakış açık değil ya da çizimde gösterecek nesne yok")?;
            self.apply(Message::Navigation(crate::navigation_cards::Event::Press(
                at,
            )))?;
            return self.apply(Message::Navigation(crate::navigation_cards::Event::Release));
        }
        // Büyüteç's zoom buttons by their words.
        if let Some(words) = &step.magnifier {
            if !self.app.magnifier_shown() {
                return Err("Büyüteç açık değil".to_owned());
            }
            let zoom = kentos_geometry_core::tools::navigation::ZOOMS
                .into_iter()
                .find(|z| format!("{z}×") == *words)
                .ok_or(format!("Büyüteç'te “{words}” düğmesi yok"))?;
            return self.apply(Message::Navigation(crate::navigation_cards::Event::Zoom(
                zoom,
            )));
        }
        // Zaman sürgüsü's bar, a button by its words (docs/adr/0210 §10).
        if let Some(words) = &step.timebar {
            if !self.app.gis.time.slider.open {
                return Err("Zaman sürgüsü açık değil".to_owned());
            }
            use crate::temporal::Event;
            let event = match words.as_str() {
                "Başa" => Event::First,
                "Geri" => Event::Prev,
                "Oynat" | "Durdur" => Event::PlayStop,
                "İleri" => Event::Next,
                "Sona" => Event::Last,
                "Kapat" => Event::Close,
                "Anlık" => Event::Ranged(false),
                "Aralık" => Event::Ranged(true),
                other => return Err(format!("Zaman sürgüsünde “{other}” düğmesi yok")),
            };
            return self.apply(Message::Gis(gis::Event::Time(event)));
        }
        // The bonds' refusal card, a button by its words (docs/adr/0790 §2).
        if let Some(words) = &step.bond_notice {
            let Some(error) = &self.app.bonds_refused else {
                return Err("yoldaki bağların kartı açık değil".to_owned());
            };
            let event = match kentos_interaction::bond_refusal::way_through(&error.bonds) {
                _ if words == "Kapat" => crate::bond_notice::Event::Close,
                Some((_, said)) if said == *words => crate::bond_notice::Event::Remove,
                _ => return Err(format!("yoldaki bağların kartında “{words}” düğmesi yok")),
            };
            return self.apply(Message::BondNotice(event));
        }
        // The card of a call that joins vertices with Zs and vertices without, a button by its words (docs/adr/9407
        // decision 12).
        if let Some(words) = &step.mixed_notice {
            if self.app.mixed.asked.is_none() {
                return Err("karışık Z kartı açık değil".to_owned());
            }
            use kentos_commands::MixedDimensions;
            let event = match words.as_str() {
                "Kapat" => crate::mixed_notice::Event::Close,
                "Z'siz yaz" => crate::mixed_notice::Event::Answer(MixedDimensions::Drop),
                _ if self.app.mixed_work_words().as_deref() == Some(words.as_str()) => {
                    crate::mixed_notice::Event::Answer(MixedDimensions::Work)
                }
                _ => return Err(format!("karışık Z kartında “{words}” düğmesi yok")),
            };
            return self.apply(Message::MixedNotice(event));
        }
        if let Some(key) = &step.key {
            // Yazı's field over the drawing: Enter keeps what is typed (its text box's submit).
            if key == "Enter" && self.app.cad.text_field.is_some() {
                return self.apply(Message::Cad(crate::cad::Event::TextField(
                    crate::text_field::Event::Keep,
                )));
            }
            // Backspace in it takes the chosen text away when it opened with one (Nokta's
            // Ad and Kod emptied, docs/adr/0152 §2), else the last character.
            if key == "Backspace"
                && let Some(open) = &self.app.cad.text_field
            {
                let mut now = open.text.clone();
                if std::mem::take(&mut self.field_fresh) {
                    now.clear();
                } else {
                    now.pop();
                }
                return self.apply(Message::Cad(crate::cad::Event::TextField(
                    crate::text_field::Event::Input(now),
                )));
            }
            return self.press(&chord_stroke(key, self.variant.layout)?);
        }
        if let Some(text) = &step.text {
            // Yazı's field takes what is typed; Artır's number, chosen as it opened, is typed over.
            if let Some(open) = &self.app.cad.text_field {
                let now = if std::mem::take(&mut self.field_fresh) {
                    text.clone()
                } else {
                    format!("{}{text}", open.text)
                };
                return self.apply(Message::Cad(crate::cad::Event::TextField(
                    crate::text_field::Event::Input(now),
                )));
            }
            for ch in text.chars() {
                // A capital typed into the value field is Shift and the letter, as a keyboard
                // types it (a point's name, docs/adr/0152 §4); on the drawing an option letter
                // goes without Shift.
                let stroke = if ch.is_uppercase() && self.app.field.is_some() {
                    chord_stroke(&format!("Shift+{ch}"), self.variant.layout)?
                } else {
                    stroke_for(&ch.to_string(), self.variant.layout)?
                };
                self.press(&stroke)?;
            }
            return Ok(());
        }
        if let Some(at) = step.move_to {
            let position = self.window_point(at)?;
            return self.cursor_to(position);
        }
        if let Some(at) = step.rest {
            // The web waits 500 ms, past the 350 ms dwell: the wait ends as its timer would.
            let position = self.window_point(at)?;
            self.cursor_to(position)?;
            self.clock += Duration::from_millis(500);
            if let Some(number) = self.app.tracking.dwell() {
                self.apply(Message::TrackDwell(number))?;
            }
            return Ok(());
        }
        if let Some(at) = step.click {
            return self.holding(step, |player| player.click(at, mouse::Button::Left));
        }
        // Grafik's element pressed, as a click on the chart publishes it (docs/adr/0227 §6).
        if let Some(n) = step.chart_press {
            if self.app.chart_seen().is_none() {
                return Err("Grafik açık değil".to_owned());
            }
            let held = match (step.shift == Some(true), step.ctrl == Some(true)) {
                (true, _) => Modifiers::SHIFT,
                (_, true) => Modifiers::CTRL,
                _ => Modifiers::empty(),
            };
            self.apply(Message::Modifiers(held))?;
            let done = self.apply(Message::Gis(gis::Event::Charts(
                crate::charts::Event::Press(n.checked_sub(1)),
            )));
            self.apply(Message::Modifiers(Modifiers::empty()))?;
            return done;
        }
        if let Some([from, to]) = step.drag {
            return self.holding(step, |player| player.drag(from, to));
        }
        if let Some(events) = &step.mouse {
            return self.holding(step, |player| player.hand(events));
        }
        if let Some(side) = step.click_number.as_ref().or(step.click_lock.as_ref()) {
            let away = |v: &Vec2| match side.as_str() {
                "west" => Some(v.x),
                "east" => Some(-v.x),
                "south" => Some(v.y),
                "north" => Some(-v.y),
                _ => None,
            };
            if away(&Vec2::new(0.0, 0.0)).is_none() {
                return Err(format!("bilinmeyen yan {side}"));
            }
            let at = if step.click_lock.is_some() {
                self.app.session.temporary_locks()
            } else {
                self.app.session.temporary_numbers()
            };
            let n = at
                .into_iter()
                .min_by(|a, b| away(a).unwrap_or(0.0).total_cmp(&away(b).unwrap_or(0.0)))
                .ok_or("geçici ölçü ya da kilidi yok: duvar seçili ve imleç kenarında mı?")?;
            return self.click(
                [n.x - self.origin.x, n.y - self.origin.y],
                mouse::Button::Left,
            );
        }
        if let Some(at) = step.double_click {
            self.click(at, mouse::Button::Left)?;
            return self.click(at, mouse::Button::Left);
        }
        // The paragraph editor (docs/adr/0182 §4): typed over, letters formatted, kept or dropped.
        if let Some(p) = &step.paragraph {
            use crate::paragraph_editor::Event as P;
            use iced::widget::text_editor::{Action, Edit};
            if self.app.cad.paragraph.is_none() {
                return Err("çok satırlı yazı düzenleyicisi açık değil".to_owned());
            }
            if let Some(text) = &p.text {
                let _ = self
                    .app
                    .update(Message::Cad(crate::cad::Event::Paragraph(P::Edit(
                        Action::SelectAll,
                    ))));
                let _ = self
                    .app
                    .update(Message::Cad(crate::cad::Event::Paragraph(P::Edit(
                        Action::Edit(Edit::Paste(std::sync::Arc::new(text.clone()))),
                    ))));
            }
            for (start, end, toggle) in &p.formats {
                let toggle = match toggle {
                    serde_json::Value::String(s) => match s.as_str() {
                        "bold" => Toggle::Bold,
                        "italic" => Toggle::Italic,
                        "underline" => Toggle::Underline,
                        "super" => Toggle::Super,
                        "sub" => Toggle::Sub,
                        "stack" => Toggle::Stack,
                        other => return Err(format!("bilinmeyen biçim {other}")),
                    },
                    other => Toggle::Color(other["color"].as_str().map(str::to_owned)),
                };
                let _ = self
                    .app
                    .update(Message::Cad(crate::cad::Event::Paragraph(P::Select(
                        *start as usize,
                        *end as usize,
                    ))));
                let _ = self
                    .app
                    .update(Message::Cad(crate::cad::Event::Paragraph(P::Format(
                        toggle,
                    ))));
            }
            match p.close.as_deref() {
                Some("keep") => {
                    let _ = self
                        .app
                        .update(Message::Cad(crate::cad::Event::Paragraph(P::Keep)));
                }
                Some("drop") => {
                    let _ = self
                        .app
                        .update(Message::Cad(crate::cad::Event::Paragraph(P::Drop)));
                }
                _ => {}
            }
            return Ok(());
        }
        if let Some(at) = step.right_click {
            return self.click(at, mouse::Button::Right);
        }
        if let Some(target) = &step.focus {
            if target != "commandLine" {
                return Err(format!("bilinmeyen odak {target}"));
            }
            // The pointer goes down to the command line, off the drawing, and clicks it.
            let below = Point::new(
                self.area.x + self.area.width / 2.0,
                self.area.y + self.area.height + 20.0,
            );
            self.cursor_to(below)?;
            self.mouse(
                mouse::Event::ButtonPressed(mouse::Button::Left),
                mouse::Cursor::Available(below),
            )?;
            if let Some(report) = self.line.click() {
                self.apply(report)?;
            }
            return self.mouse(
                mouse::Event::ButtonReleased(mouse::Button::Left),
                mouse::Cursor::Available(below),
            );
        }
        if step.save_and_reopen == Some(true) {
            // An import's openFile answers only its source picker. Save/reopen
            // must use the scratch KCAD, not silently reopen the source DXF.
            let session = self.app.document.as_ref().map(|d| d.session);
            self.app.picker = Picker::File(self.file.clone());
            self.press(&chord_stroke("Ctrl+S", self.variant.layout)?)?;
            self.apply(Message::DocTabs(crate::doc_tabs::Event::Close(
                self.app.doc_tabs.at,
            )))?;
            self.press(&chord_stroke("Ctrl+O", self.variant.layout)?)?;
            return if self
                .app
                .document
                .as_ref()
                .is_some_and(|d| d.path.as_ref() == Some(&self.file) && Some(d.session) != session)
            {
                Ok(())
            } else {
                Err("Kaydedilen KCAD yeni bir belge oturumunda yeniden açılmadı".to_owned())
            };
        }
        if let Some(title) = &step.dialog {
            return self.answer(title, step);
        }
        if step.expect.is_some() || step.shot.is_some() {
            return Ok(());
        }
        Err("adımda eylem yok".to_owned())
    }

    /// The window pixel a trace point (east, north from the view's centre)
    /// falls on, rounded to the screen's device pixels (not with
    /// `exact_pointer`). A point off the drawing area stops the trace instead
    /// of missing silently.
    fn window_point(&self, [de, dn]: [f64; 2]) -> Result<Point, String> {
        let world = Vec2::new(self.origin.x + de, self.origin.y + dn);
        let [x, y] = self.app.viewport.camera.world_to_screen(world);
        let dpr = f64::from(self.variant.dpr);
        let exact = self.exact;
        let round = |v: f64| if exact { v } else { (v * dpr).round() / dpr };
        let window = Point::new(
            round(f64::from(self.area.x) + x) as f32,
            round(f64::from(self.area.y) + y) as f32,
        );
        if !self.area.contains(window) {
            return Err(format!(
                "[{de}, {dn}] çizim alanının dışında ({}, {} px); izin noktalarını README'deki kutuda tutun",
                window.x, window.y
            ));
        }
        Ok(window)
    }

    fn cursor_to(&mut self, position: Point) -> Result<(), String> {
        self.mouse(
            mouse::Event::CursorMoved { position },
            mouse::Cursor::Available(position),
        )
    }

    fn click(&mut self, at: [f64; 2], button: mouse::Button) -> Result<(), String> {
        let position = self.window_point(at)?;
        self.cursor_to(position)?;
        let cursor = mouse::Cursor::Available(position);
        self.mouse(mouse::Event::ButtonPressed(button), cursor)?;
        // A click anywhere outside the command line's text box takes its keyboard.
        if let Some(report) = self.line.click_elsewhere() {
            self.apply(report)?;
        }
        // A right press shorter than the hold that would open the command menu.
        if button == mouse::Button::Right {
            self.clock += Duration::from_millis(40);
        }
        self.mouse(mouse::Event::ButtonReleased(button), cursor)?;
        self.clock += Duration::from_millis(40);
        Ok(())
    }

    /// Runs a pointer action with the step's keys held: the window reports
    /// the modifiers before and after, as for a key.
    fn holding(
        &mut self,
        step: &Step,
        act: impl FnOnce(&mut Self) -> Result<(), String>,
    ) -> Result<(), String> {
        let shift = step.shift == Some(true);
        if shift {
            self.apply(Message::Modifiers(Modifiers::SHIFT))?;
        }
        let done = act(self);
        if shift {
            self.apply(Message::Modifiers(Modifiers::empty()))?;
        }
        done
    }

    /// Plays step `index` (from 0) halfway, for an image: a drag stops with
    /// the button still down at its end, the box showing, and a `mouse` step before its last left release. Other steps
    /// play whole.
    pub fn halfway(&mut self, index: usize) -> Result<(), String> {
        let step = self
            .trace
            .steps
            .get(index)
            .ok_or(format!("{}. adım yok", index + 1))?;
        // A hand's events but its last left release: the box shows as it is held (docs/adr/0277).
        if let Some(events) = &step.mouse {
            let held = match events.last() {
                Some(last) if last.release.as_deref() == Some("left") => {
                    &events[..events.len() - 1]
                }
                _ => &events[..],
            };
            return self.hand(held);
        }
        let Some([from, to]) = step.drag else {
            return self.act(step);
        };
        let shift = step.shift == Some(true);
        if shift {
            self.apply(Message::Modifiers(Modifiers::SHIFT))?;
        }
        let a = self.window_point(from)?;
        let b = self.window_point(to)?;
        self.cursor_to(a)?;
        self.mouse(
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Cursor::Available(a),
        )?;
        self.cursor_to(b)
    }

    /// A `mouse` step (docs/adr/0277): every point to the window first, with the view as the step began, then the
    /// events in order through the drawing area's own gesture, as a hand on the mouse makes them.
    fn hand(&mut self, events: &[super::format::MouseEvent]) -> Result<(), String> {
        let mut placed = Vec::with_capacity(events.len());
        for e in events {
            let at = match e.to.or(e.at) {
                Some(p) => Some(self.window_point(p)?),
                None => None,
            };
            placed.push(at);
        }
        let button = |name: &str| match name {
            "left" => Ok(mouse::Button::Left),
            "middle" => Ok(mouse::Button::Middle),
            "right" => Ok(mouse::Button::Right),
            other => Err(format!("bilinmeyen fare tuşu “{other}”")),
        };
        let mut hand: Option<Point> = None;
        for (e, at) in events.iter().zip(placed) {
            if let Some(at) = at {
                self.cursor_to(at)?;
                hand = Some(at);
            }
            let cursor = hand.map_or(mouse::Cursor::Unavailable, mouse::Cursor::Available);
            if let Some(name) = &e.press {
                self.mouse(mouse::Event::ButtonPressed(button(name)?), cursor)?;
                if name == "left"
                    && let Some(report) = self.line.click_elsewhere()
                {
                    self.apply(report)?;
                }
            }
            if let Some(name) = &e.release {
                self.mouse(mouse::Event::ButtonReleased(button(name)?), cursor)?;
                // Past the middle button's double click: the next press is a press of its own.
                self.clock += Duration::from_millis(600);
            }
            if let Some(lines) = e.wheel {
                self.mouse(
                    mouse::Event::WheelScrolled {
                        delta: mouse::ScrollDelta::Lines { x: 0.0, y: lines },
                    },
                    cursor,
                )?;
            }
        }
        Ok(())
    }

    /// The left button down at `from`, moved through the middle to `to`,
    /// released there.
    fn drag(&mut self, from: [f64; 2], to: [f64; 2]) -> Result<(), String> {
        let a = self.window_point(from)?;
        let middle = self.window_point([(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0])?;
        let b = self.window_point(to)?;
        self.cursor_to(a)?;
        self.mouse(
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Cursor::Available(a),
        )?;
        if let Some(report) = self.line.click_elsewhere() {
            self.apply(report)?;
        }
        self.cursor_to(middle)?;
        self.cursor_to(b)?;
        self.mouse(
            mouse::Event::ButtonReleased(mouse::Button::Left),
            mouse::Cursor::Available(b),
        )?;
        self.clock += Duration::from_millis(40);
        Ok(())
    }

    /// A `dialog` step: the window titled `title` is open; its fields are
    /// filled, its boxes set and its button pressed, each through the
    /// message the control sends (answers.rs).
    fn answer(&mut self, title: &str, step: &Step) -> Result<(), String> {
        let open = self.app.dialog_title();
        if open.as_deref() != Some(title) {
            let open = open.map_or_else(|| "yok".to_owned(), |t| format!("“{t}”"));
            return Err(format!("“{title}” penceresi açık değil (açık: {open})"));
        }
        let fills = step.fill.iter().flat_map(|f| f.0.iter());
        let mut controls: Vec<Control<'_>> = fills
            .map(|(label, text)| Control::Fill(label, text))
            .collect();
        let checks = step.check.iter().flat_map(|c| c.0.iter());
        controls.extend(checks.map(|(words, on)| Control::Check(words, *on)));
        controls.extend(
            step.pick
                .iter()
                .flat_map(|p| p.0.iter())
                .map(|(name, item)| Control::Pick(name, item)),
        );
        controls.extend(step.press.as_deref().map(Control::Press));
        for control in controls {
            if let Some(message) = self.app.dialog_control(control)? {
                self.apply(message)?;
            }
        }
        Ok(())
    }

    /// A `panel` step (docs/adr/0178): the Arama tab is open; its box is
    /// filled, its field buttons and boxes set, its lists given an item, a
    /// header and a row pressed, a button pressed and a key sent to the box,
    /// each through the message the control sends (search/mod.rs).
    fn answer_panel(&mut self, title: &str, step: &Step) -> Result<(), String> {
        let table = title == crate::log_plan::TAB_TABLE;
        let topology = title == crate::log_plan::TAB_TOPOLOGY;
        let address = title == crate::log_plan::TAB_ADDRESS;
        if title != crate::log_plan::TAB_SEARCH && !table && !topology && !address {
            return Err(format!("“{title}” sekmesi izden yanıtlanamıyor"));
        }
        if self.app.bottom_tab_title() != Some(title) {
            let open = self
                .app
                .bottom_tab_title()
                .map_or_else(|| "yok".to_owned(), |t| format!("“{t}”"));
            return Err(format!("“{title}” sekmesi açık değil (açık: {open})"));
        }
        let mut controls: Vec<Control<'_>> = step
            .fill
            .iter()
            .flat_map(|f| f.0.iter())
            .map(|(label, text)| Control::Fill(label, text))
            .collect();
        controls.extend(
            step.check
                .iter()
                .flat_map(|c| c.0.iter())
                .map(|(words, on)| Control::Check(words, *on)),
        );
        controls.extend(
            step.pick
                .iter()
                .flat_map(|p| p.0.iter())
                .map(|(list, item)| Control::Pick(list, item)),
        );
        controls.extend(step.sort.as_deref().map(Control::Sort));
        controls.extend(step.row.map(Control::Row));
        controls.extend(step.press.as_deref().map(Control::Press));
        controls.extend(step.key.as_deref().map(Control::Key));
        // Öznitelik tablosu's cell (docs/adr/0199 §4): double-clicked, typed over, Enter.
        if let (true, Some(cell)) = (table, &step.edit) {
            for message in self.app.features_edit(cell.row, &cell.column, &cell.text)? {
                self.apply(message)?;
            }
        }
        for control in controls {
            let answered = if table {
                self.app.features_control(control)?
            } else if topology {
                self.app.topology_control(control)?
            } else if address {
                self.app.address_control(control)?
            } else {
                self.app.data_control(control)?
            };
            let Some(message) = answered else {
                continue;
            };
            // A row is pressed with the keys the step holds.
            let held = match control {
                Control::Row(_) => {
                    let mut held = Modifiers::empty();
                    if step.shift == Some(true) {
                        held |= Modifiers::SHIFT;
                    }
                    if step.ctrl == Some(true) {
                        held |= Modifiers::CTRL;
                    }
                    held
                }
                _ => Modifiers::empty(),
            };
            if !held.is_empty() {
                self.apply(Message::Modifiers(held))?;
            }
            self.apply(message)?;
            if !held.is_empty() {
                self.apply(Message::Modifiers(Modifiers::empty()))?;
            }
        }
        Ok(())
    }

    /// A mouse event through the drawing area's own gesture code.
    fn mouse(&mut self, event: mouse::Event, cursor: mouse::Cursor) -> Result<(), String> {
        self.clock += Duration::from_millis(1);
        let event = iced::Event::Mouse(event);
        if let Some((Some(e), _)) =
            viewport::gesture(&mut self.gesture, &event, self.area, cursor, self.clock)
        {
            self.apply(Message::Viewport(e))?;
        }
        Ok(())
    }

    /// A key press: to the command line when it has the keyboard, else (and
    /// when it lets the key through) to the app's subscription. The modifier
    /// state goes before and after, as the window reports it.
    fn press(&mut self, stroke: &Stroke) -> Result<(), String> {
        if !stroke.modifiers.is_empty() {
            self.apply(Message::Modifiers(stroke.modifiers))?;
        }
        let event = stroke.event();
        let taken = if self.line.has_keyboard() {
            self.line.key(self.app, &event)
        } else {
            None
        };
        match taken {
            Some(messages) => {
                for message in messages {
                    self.apply(message)?;
                }
            }
            None => {
                if let Some(message) =
                    keys::key_event(event, event::Status::Ignored, window::Id::unique())
                {
                    self.apply(message)?;
                }
            }
        }
        if !stroke.modifiers.is_empty() {
            self.apply(Message::Modifiers(Modifiers::empty()))?;
        }
        Ok(())
    }

    /// Gives the app a message and runs the task it returns to its end.
    pub(super) fn apply(&mut self, message: Message) -> Result<(), String> {
        let task = self.app.update(message);
        self.run(task)
    }

    /// Runs a task: its messages go back to the app; a widget operation
    /// runs on the command line's model, which reports a focus change to the
    /// app as the widget does. An operation the model cannot follow stops the
    /// trace rather than let the command line's state go wrong unseen.
    fn run(&mut self, task: Task<Message>) -> Result<(), String> {
        let Some(mut stream) = iced_runtime::task::into_stream(task) else {
            return Ok(());
        };
        // One action at a time, as the runtime takes them: the task of an
        // operation that reports back (`widget::operate`) ends only once its
        // operation has run and been dropped.
        while let Some(action) = iced::futures::executor::block_on(stream.next()) {
            match action {
                iced_runtime::Action::Output(message) => self.apply(message)?,
                iced_runtime::Action::Widget(mut operation) => {
                    let report = self.line.operate(operation.as_mut())?;
                    drop(operation);
                    if let Some(report) = report {
                        self.apply(report)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Whether the command line's text box has the keyboard now (the snapshot shows it so).
    pub fn line_has_keyboard(&self) -> bool {
        self.line.has_keyboard()
    }

    /// What the step can see, read from the app.
    pub fn observe(&self) -> Observation {
        let app = &*self.app;
        let doc = app.document.as_ref();
        let newest = doc.and_then(|d| {
            d.model
                .entities()
                .max_by_key(|e| e.base().id)
                .map(|e| Seen::of(e, &d.model))
        });
        let objects = doc.map_or_else(BTreeMap::new, |d| {
            d.model
                .entities()
                .map(|e| (e.base().id, Seen::of(e, &d.model)))
                .collect()
        });
        Observation {
            tool: app.session.tool_id().to_owned(),
            points: app.session.point_count(),
            prompt: app.prompt().text(),
            messages: Vec::new(),
            options: app.prompt().keys().into_iter().map(str::to_owned).collect(),
            dynamic_input: app.field.as_ref().map(|f| f.text.clone()),
            locks: app.locks.words(&app.format()),
            aid: None,
            command_line: app.command_input.clone(),
            entities: doc.map_or(0, Document::entity_count),
            newest,
            can_undo: doc.is_some_and(|d| d.model.can_undo()),
            can_redo: doc.is_some_and(|d| d.model.can_redo()),
            dirty: doc.is_some_and(Document::dirty),
            log: app.last_level.map(|l| l.as_str().to_owned()),
            metres_per_pixel: 1.0 / app.viewport.camera.scale,
            view_center: [app.viewport.camera.center.x, app.viewport.camera.center.y],
            selected: app.selection.ids().iter().map(|s| s.0).collect(),
            hover: app.selection.hover().map(|s| s.0),
            cycle: app.selection.cycle().map(|c| super::format::CycleSeen {
                index: c.index,
                count: c.candidates.len(),
            }),
            snap: app.snap.map(|s| snap_name(s.kind).to_owned()),
            ids: doc.map_or_else(Vec::new, |d| {
                d.model.entities().map(|e| e.base().id).collect()
            }),
            objects,
            track_points: app.tracking.points().iter().map(|p| [p.x, p.y]).collect(),
            // The web reads the lock only while no snap wins over it.
            track: app
                .tracking
                .track()
                .filter(|_| app.snap.is_none())
                .map(|t| TrackSeen {
                    point: [t.point.x, t.point.y],
                    lines: t
                        .lines
                        .iter()
                        .map(|l| ([l.origin.x, l.origin.y], l.angle))
                        .collect(),
                }),
            dialog: app.dialog_title(),
            panel: app.bottom_tab_title().map(str::to_owned),
            search: app.data_seen(),
            address: app.address_seen(),
            feature_table: app.features_seen(),
            chart: app.chart_seen(),
            statistics: app.statistics_seen(),
            topology: app.topology_seen(),
            // Adres's mark when it has one, else Koordinata git's (they give way to each other).
            mark: app
                .address_mark_label()
                .map(|(p, _)| p)
                .or_else(|| app.data_mark())
                .map(|p| [p.x, p.y]),
            overview: app.overview_extent(),
            magnifier: app.magnifier_state(),
            time: app.gis.time.slider.open.then(|| {
                let s = &app.gis.time.slider;
                (s.label(), s.position, s.last)
            }),
            active_layer: doc.map_or_else(Vec::new, |d| {
                let layers = d.model.layers();
                let mut names = Vec::new();
                let mut at = layers.get(layers.active());
                while let Some(node) = at {
                    names.insert(0, node.name.clone());
                    at = layers.parent(&node.id);
                }
                names
            }),
            hidden_layers: doc
                .map_or_else(Vec::new, |d| layer_paths(d.model.layers(), |n| !n.visible)),
            locked_layers: doc
                .map_or_else(Vec::new, |d| layer_paths(d.model.layers(), |n| n.locked)),
            layers: doc.map_or_else(Vec::new, |d| layer_paths(d.model.layers(), |_| true)),
            layer_counts: doc.map_or_else(Default::default, |d| layer_counts(app, d)),
            layer_compose: doc.map_or_else(Default::default, |d| {
                let layers = d.model.layers();
                layer_paths(layers, |n| n.compose.is_some())
                    .into_iter()
                    .zip(composed(layers.nodes()))
                    .collect()
            }),
            label_pins: doc.map_or_else(BTreeMap::new, |d| {
                d.model
                    .entities()
                    .filter(|e| !e.base().label_pins.is_empty())
                    .map(|e| (e.base().id, e.base().label_pins.clone()))
                    .collect()
            }),
            named_views: doc.map_or_else(Vec::new, |d| d.model.settings().named_views.clone()),
            current_color: app.draft.color_text(),
            current_weight: app.draft.line_weight,
            info_card: app.info_card.and_then(|(slot, _)| {
                let e = doc?.model.get(slot)?;
                let card = app.slot_card(slot)?;
                Some(InfoCardSeen {
                    id: e.base().id,
                    title: card.title,
                    // As the card reads: an empty value is “—”.
                    rows: card
                        .rows
                        .into_iter()
                        .map(|(k, v)| format!("{k}: {}", if v.is_empty() { "—" } else { &v }))
                        .collect(),
                    text: card.text,
                    actions: app.slot_actions(slot).into_iter().map(|a| a.name).collect(),
                    targets: app
                        .slot_actions(slot)
                        .into_iter()
                        .map(|a| a.error.or(a.target).unwrap_or_default())
                        .collect(),
                    attachments: e.base().attachments.len(),
                })
            }),
            bonds_in_way: app
                .drawing_preview(&app.format())
                .map(|p| {
                    p.labels
                        .into_iter()
                        .filter(|l| l.text.starts_with('×'))
                        .map(|l| l.text)
                        .collect()
                })
                .unwrap_or_default(),
            bond_notice: app.bonds_refused.as_ref().map(|e| {
                kentos_interaction::bond_refusal::way_through(&e.bonds)
                    .map(|(_, said)| said)
                    .unwrap_or_default()
            }),
            mixed_notice: app.mixed.asked.is_some(),
        }
    }
}

/// Every node's count as the layer tree shows it, by path (docs/adr/0211 §4).
fn layer_counts(
    app: &App,
    doc: &crate::document::Document,
) -> std::collections::BTreeMap<String, String> {
    let layers = doc.model.layers();
    let mut out = std::collections::BTreeMap::new();
    let mut stack: Vec<&kentos_commands::LayerNode> = layers.nodes().iter().collect();
    while let Some(node) = stack.pop() {
        let (shown, total, filtered) = app.layer_counted(doc, node);
        out.insert(
            layers.path(&node.id),
            if filtered {
                format!("{shown} / {total}")
            } else {
                total.to_string()
            },
        );
        stack.extend(node.children.iter());
    }
    out
}

/// The paths of the tree's nodes that `which` takes, in tree order.
/// The layers' compositions in tree order, as `layer_paths` lists the layers that have one.
fn composed(nodes: &[kentos_commands::LayerNode]) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    for node in nodes {
        if let Some(c) = &node.compose {
            out.push(serde_json::to_value(c).unwrap_or(serde_json::Value::Null));
        }
        out.extend(composed(&node.children));
    }
    out
}

fn layer_paths(
    layers: &kentos_domain::LayerTree,
    which: impl Fn(&kentos_commands::LayerNode) -> bool,
) -> Vec<String> {
    fn walk(
        nodes: &[kentos_commands::LayerNode],
        layers: &kentos_domain::LayerTree,
        which: &dyn Fn(&kentos_commands::LayerNode) -> bool,
        out: &mut Vec<String>,
    ) {
        for node in nodes {
            if which(node) {
                out.push(layers.path(&node.id));
            }
            walk(&node.children, layers, which, out);
        }
    }
    let mut out = Vec::new();
    walk(layers.nodes(), layers, &which, &mut out);
    out
}

impl Drop for Player<'_> {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.file);
    }
}

/// A step's action for the report, without its expectations and note.
fn describe(step: &Step) -> String {
    let pair = |[a, b]: [f64; 2]| format!("[{a}, {b}]");
    if let Some(id) = &step.template {
        format!("template {id}")
    } else if let Some(id) = &step.apply_template {
        format!("applyTemplate {id}")
    } else if let Some(held) = step.hold {
        format!("{} Shift", if held { "hold" } else { "release" })
    } else if let Some(id) = &step.run {
        format!("run {id}")
    } else if let Some(key) = &step.key {
        format!("key {key}")
    } else if let Some(text) = &step.text {
        format!("text {text:?}")
    } else if let Some(at) = step.move_to {
        format!("move {}", pair(at))
    } else if let Some(at) = step.rest {
        format!("rest {}", pair(at))
    } else if let Some(n) = step.chart_press {
        format!("chartPress {n}")
    } else if let Some(at) = step.click {
        let held = if step.shift == Some(true) {
            "Shift+"
        } else {
            ""
        };
        format!("{held}click {}", pair(at))
    } else if let Some([from, to]) = step.drag {
        let held = if step.shift == Some(true) {
            "Shift+"
        } else {
            ""
        };
        format!("{held}drag {} → {}", pair(from), pair(to))
    } else if let Some(events) = &step.mouse {
        format!("mouse ({} olay)", events.len())
    } else if let Some(side) = &step.click_number {
        format!("clickNumber {side}")
    } else if let Some(side) = &step.click_lock {
        format!("clickLock {side}")
    } else if let Some(at) = step.double_click {
        format!("doubleClick {}", pair(at))
    } else if let Some(at) = step.right_click {
        format!("rightClick {}", pair(at))
    } else if let Some(target) = &step.focus {
        format!("focus {target}")
    } else if step.save_and_reopen.is_some() {
        "saveAndReopen".to_owned()
    } else if let Some(title) = &step.panel {
        format!("panel {title}")
    } else if let Some(title) = &step.dialog {
        let press = step
            .press
            .as_deref()
            .map_or_else(String::new, |p| format!(" → {p}"));
        format!("dialog {title}{press}")
    } else if let Some(name) = &step.shot {
        format!("shot {name}")
    } else {
        "beklenti".to_owned()
    }
}
