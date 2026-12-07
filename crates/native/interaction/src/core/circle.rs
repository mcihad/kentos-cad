//! Daire: the web's `CircleTool` on its
//! `PointInputTool` base, step for step (docs/adr/0032). Five methods:
//!
//! - centre and radius (the default): the centre, then a point on the circle
//!   or a typed radius; Çap (Ç, or C) asks for the diameter instead, Yarıçap
//!   (R) for the radius again — the choice stays for the next circles;
//! - 2 nokta (2N): the two ends of a diameter;
//! - 3 nokta (3N): three points on the circle (collinear ones warn and start over);
//! - Teğet-teğet-yarıçap (TTY): two objects picked near where the circle is to
//!   touch them, then a typed radius, or Enter for the last circle's;
//! - Teğet-teğet-teğet (TTT): three objects picked the same way.
//!
//! A method is chosen before the first point and stays for the next circles. So is Z ile çiz (Z) where the program
//! offers it (docs/adr/9407 decision 47): the circle lies on the level of the first of its points that snapped to a
//! Z, else on the working elevation.
//! Tangent picks take the nearest edge of the object under the pointer
//! (lines, polylines, closed areas, arcs, circles, construction lines) from
//! the geometry store; snaps are off while picking. Every circle is written
//! through `cad.circle.create`, its own object and undo step, and says “Daire
//! eklendi: r = …”. The circle of 2N, 3N, TTY and TTT is
//! `cad.curves.construct`'s (docs/adr/0289), which refuses with the words the
//! tool says; the previews are the same core's.

use kentos_commands::{CircleCreate, ConstructedCurve, CurveConstruction, EdgeNear, MeasuredPoint};
use kentos_geometry_core::entity::tessellate_circle;
use kentos_geometry_core::geom::arc::Circle as Round;
use kentos_geometry_core::geom::intersect::Edge;
use kentos_geometry_core::geom::tangent_circle::tangent_tangent_radius;
use kentos_geometry_core::geometry::dist;
use kentos_geometry_core::ops::edges::nearest_edge;
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::curves_construct::{curve, curve_at};
use kentos_native_application::{ExecutionContext, circle};

use crate::Vec2;
use crate::draw_z::{self, Snapped, ZMode};
use crate::format::Format;
use crate::log::Level;
use crate::points::{self, Taken, wire};
use crate::prompt::{Prompt, upper_tr};
use crate::spatial::record;
use crate::tool::{Context, Flow, Memory, Pointer, Preview, Stroke, Tag, Tool};

/// The circle tool's id: its command is `tool.circle`.
pub const ID: &str = "circle";
pub const LABEL: &str = "Daire";

/// Kinds a tangent circle may touch.
const TANGENT_KINDS: [&str; 7] = [
    "line", "polyline", "polygon", "arc", "circle", "xline", "ray",
];
/// Segments of a previewed circle (the web's `tessellateCircle(…, 96)`).
const PREVIEW_SEGMENTS: f64 = 96.0;
/// A radius at or below this writes nothing.
const TINY: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Center,
    Two,
    Three,
    Ttr,
    Ttt,
}

/// An object picked for a tangent circle: its persistent id, its nearest edge (for the preview) and where it
/// was clicked.
#[derive(Clone, Debug, PartialEq)]
struct TangentPick {
    uid: String,
    edge: Edge,
    pick: Vec2,
}

impl TangentPick {
    fn near(&self) -> EdgeNear {
        EdgeNear {
            uid: self.uid.clone(),
            near: wire(self.pick),
        }
    }
}

fn at(p: Vec2) -> MeasuredPoint {
    MeasuredPoint::At { at: wire(p) }
}

/// The circle of a construction's answer.
fn round_of(c: &ConstructedCurve) -> Option<Round> {
    match *c {
        ConstructedCurve::Circle { c, r } => Some(Round {
            c: Vec2::new(c.x, c.y),
            r,
        }),
        _ => None,
    }
}

/// The circle tool.
#[derive(Clone, Debug)]
pub struct Circle {
    d: Taken,
    mode: Mode,
    tangents: Vec<TangentPick>,
    /// Centre mode: the second input is a diameter (Çap).
    diameter: bool,
    /// What the session remembered and the project's units, as of the last
    /// call: the prompt offers the last radius.
    seen: Option<(Memory, Format)>,
    /// Who decides whether the circle has a Z, as of the last call.
    z_mode: ZMode,
    /// The Zs the points snapped to.
    snapped: Snapped,
}

impl Default for Circle {
    fn default() -> Self {
        Self {
            d: Taken::default(),
            mode: Mode::Center,
            tangents: Vec::new(),
            diameter: false,
            seen: None,
            z_mode: ZMode::Off,
            snapped: Snapped::default(),
        }
    }
}

impl Circle {
    pub fn new() -> Self {
        Self::default()
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.seen = Some((*cx.memory, cx.format()));
        self.z_mode = ZMode::of(cx);
    }

    fn last_radius(&self) -> f64 {
        self.seen.map_or(0.0, |(m, _)| m.circle_radius)
    }

    fn accept(&mut self, p: Vec2, cx: &mut Context<'_>) {
        self.d.begin(p, cx);
        self.on_point(p, cx);
    }

    fn on_point(&mut self, p: Vec2, cx: &mut Context<'_>) {
        if self.d.last().is_some_and(|last| dist(last, p) < TINY) {
            return;
        }
        self.d.pts.push(p);
        let (a, b, c) = (
            self.d.pts[0],
            self.d.pts.get(1).copied(),
            self.d.pts.get(2).copied(),
        );
        match (self.mode, b, c) {
            (Mode::Center, Some(b), _) => {
                let r = if self.diameter {
                    dist(a, b) / 2.0
                } else {
                    dist(a, b)
                };
                self.commit(a, r, cx);
            }
            (Mode::Two, Some(b), _) => {
                let c = CurveConstruction::CircleTwoPoints { a: at(a), b: at(b) };
                self.construct(&c, cx);
            }
            (Mode::Three, Some(b), Some(c)) => {
                let c = CurveConstruction::CircleThreePoints {
                    a: at(a),
                    b: at(b),
                    c: at(c),
                };
                self.construct(&c, cx);
            }
            _ => {}
        }
    }

    /// Option letters: Ç/C and R after the centre; 2N, 3N, TTY, TTT and M
    /// (back to the centre) before the first point. False when the key is
    /// none of those now.
    fn option(&mut self, key: &str, cx: &mut Context<'_>) -> bool {
        // Z ile çiz before the first point, as a method is chosen.
        if self.d.pts.is_empty() && self.tangents.is_empty() && draw_z::toggle(key, cx) {
            return true;
        }
        if self.mode == Mode::Center && self.d.pts.len() == 1 && matches!(key, "Ç" | "C" | "R") {
            self.diameter = key != "R";
            return true;
        }
        // The ribbon's Merkez, çap (docs/adr/0287): the centre, then the diameter.
        if matches!(key, "MÇ" | "MC") && self.d.pts.is_empty() {
            self.mode = Mode::Center;
            self.diameter = true;
            self.tangents.clear();
            return true;
        }
        let mode = match key {
            "2N" => Mode::Two,
            "3N" => Mode::Three,
            "TTY" => Mode::Ttr,
            "TTT" => Mode::Ttt,
            "M" => Mode::Center,
            _ => return false,
        };
        if !self.d.pts.is_empty() {
            return false;
        }
        self.mode = mode;
        self.tangents.clear();
        true
    }

    fn tangent_modes(&self) -> bool {
        matches!(self.mode, Mode::Ttr | Mode::Ttt)
    }

    /// A tangent pick: the nearest edge of the object under the pointer,
    /// among the kinds a circle can touch.
    fn pick_tangent(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        let hit = cx
            .spatial
            .store()
            .hit_edge(p.raw, cx.pick_tolerance())
            .into_iter()
            .filter_map(|(id, _)| id_slot(id))
            .filter_map(|slot| cx.doc.get(slot))
            .find(|e| TANGENT_KINDS.contains(&e.kind()));
        let Some(entity) = hit else {
            cx.say(
                Level::Warn,
                "Teğet olunacak bir çizgi, çoklu çizgi, yay ya da daireye tıklayın.",
            );
            return;
        };
        let Some(edge) = nearest_edge(&record(entity).3, p.raw) else {
            return;
        };
        let Some(uid) = cx.doc.uid(kentos_domain::Slot(entity.base().id)) else {
            return;
        };
        self.tangents.push(TangentPick {
            uid: uid.to_string(),
            edge,
            pick: p.raw,
        });
        if self.mode == Mode::Ttt && self.tangents.len() == 3 {
            let t = std::mem::take(&mut self.tangents);
            let c = CurveConstruction::CircleTangents {
                first: t[0].near(),
                second: t[1].near(),
                third: t[2].near(),
            };
            self.construct(&c, cx);
        }
    }

    /// Writes the circle `cad.curves.construct` gives for `c` (docs/adr/0289); when it gives none, says its
    /// words. The draft's points go either way; whether one was written.
    fn construct(&mut self, c: &CurveConstruction, cx: &mut Context<'_>) -> bool {
        match curve(cx.doc, c).map(|curve| round_of(&curve)) {
            Ok(Some(round)) => {
                self.commit(round.c, round.r, cx);
                true
            }
            Ok(None) => false,
            Err(why) => {
                cx.say(Level::Warn, why);
                // Three points on a line: the first two stay, the third is asked again (UR-031); the others start over.
                if self.mode == Mode::Three && self.d.pts.len() == 3 {
                    self.d.pts.pop();
                } else {
                    self.d.pts.clear();
                }
                false
            }
        }
    }

    /// The circle of radius `r` touching the two picked objects, for the preview: the command's core.
    fn ttr_circle(&self, r: f64) -> Option<Round> {
        let [t1, t2] = [self.tangents.first()?, self.tangents.get(1)?];
        tangent_tangent_radius(&t1.edge, t1.pick, &t2.edge, t2.pick, r)
    }

    /// TTY's circle through the command; the picks stay when it gives none, for another radius.
    fn commit_tangent(&mut self, r: f64, cx: &mut Context<'_>) {
        let (Some(t1), Some(t2)) = (self.tangents.first(), self.tangents.get(1)) else {
            return;
        };
        let c = CurveConstruction::CircleTangentTangentRadius {
            first: t1.near(),
            second: t2.near(),
            r,
        };
        if self.construct(&c, cx) {
            self.tangents.clear();
        }
    }

    /// Writes the circle through `cad.circle.create` (docs/adr/0032) and
    /// remembers its radius; the draft's points go either way.
    fn commit(&mut self, c: Vec2, r: f64, cx: &mut Context<'_>) {
        if r > TINY && self.write(c, r, cx) {
            cx.memory.circle_radius = r;
            let line = format!("Daire eklendi: r = {}", cx.format().length(r));
            cx.say(Level::Success, line);
        }
        self.d.pts.clear();
        self.snapped.clear();
    }

    /// One circle through the product command: the active layer and the
    /// current colour explicit in its input (CMD-07).
    fn write(&mut self, c: Vec2, r: f64, cx: &mut Context<'_>) -> bool {
        let input = CircleCreate {
            line_type: cx.draft.line_type,
            layer_id: cx.doc.layers().active().to_owned(),
            c: wire(c),
            r,
            z: draw_z::level(&self.d.pts, ZMode::of(cx), &self.snapped, cx),
            color: cx.draft.color_text(),
            line_weight: cx.draft.line_weight,
            attrs: cx.template_attrs(None),
            expected_revision: None,
            label: cx.template_label(),
            symbol: cx.template_symbol(),
        };
        let result = circle::execute(&mut ExecutionContext::new(cx.doc), input);
        match points::written(result, cx) {
            Some(written) => {
                self.d.note(written.id, cx);
                true
            }
            None => false,
        }
    }
}

/// A store id back to a document slot.
fn id_slot(id: f64) -> Option<kentos_domain::Slot> {
    (id >= 0.0 && id <= f64::from(u32::MAX) && id.fract() == 0.0)
        .then_some(kentos_domain::Slot(id as u32))
}

impl Tool for Circle {
    /// A point computed by the point calculator, as if clicked.
    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.accept(p, cx);
        true
    }
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        let n = self.d.pts.len();
        let prompt = match self.mode {
            Mode::Two if n == 0 => Prompt::new(LABEL, "çapın ilk ucunu belirtin"),
            Mode::Two => Prompt::new(LABEL, "çapın ikinci ucunu belirtin"),
            Mode::Three => Prompt::new(
                LABEL,
                match n {
                    0 => "ilk noktayı belirtin",
                    1 => "ikinci noktayı belirtin",
                    2 => "üçüncü noktayı belirtin",
                    _ => "",
                },
            ),
            Mode::Ttr => match self.tangents.len() {
                0 => Prompt::new(LABEL, "ilk teğet çizgi, yay ya da daireyi seçin"),
                1 => Prompt::new(LABEL, "ikinci teğet nesneyi seçin"),
                _ => {
                    let hint = match self.seen {
                        Some((m, format)) if m.circle_radius > 0.0 => {
                            format!(" (Enter: {})", format.length(m.circle_radius))
                        }
                        _ => String::new(),
                    };
                    Prompt::new(LABEL, format!("yarıçapı yazın{hint}"))
                }
            },
            Mode::Ttt => Prompt::new(
                LABEL,
                match self.tangents.len() {
                    0 => "birinci teğet çizgi, yay ya da daireyi seçin",
                    1 => "ikinci teğet nesneyi seçin",
                    2 => "üçüncü teğet nesneyi seçin",
                    _ => "",
                },
            ),
            Mode::Center if n == 0 => Prompt::new(LABEL, "merkez noktasını belirtin")
                .option("2 nokta", "2N")
                .option("3 nokta", "3N")
                .option("Teğet-teğet-yarıçap", "TTY")
                .option("Teğet-teğet-teğet", "TTT"),
            Mode::Center if self.diameter => {
                Prompt::new(LABEL, "çapı gösterin ya da yazın").option("Yarıçap", "R")
            }
            Mode::Center => Prompt::new(LABEL, "yarıçapı gösterin ya da yazın").option("Çap", "Ç"),
        };
        // Z ile çiz before the first point.
        if n == 0 && self.tangents.is_empty() {
            self.z_mode.chip(prompt)
        } else {
            prompt
        }
    }

    fn point_count(&self) -> usize {
        self.d.pts.len()
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        self.see(cx);
        Flow::Stay
    }

    /// No snaps while objects are picked for a tangent circle.
    fn snaps(&self) -> bool {
        !self.tangent_modes()
    }

    fn snap_from(&self) -> Option<Vec2> {
        self.d.last()
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.d.hover = Some(self.d.constrain(p, cx));
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if !self.tangent_modes() {
            let at = self.d.constrain(p, cx);
            self.snapped.note(at, draw_z::snapped(at, p.snap, cx));
            self.accept(at, cx);
        } else if self.tangents.len() < if self.mode == Mode::Ttt { 3 } else { 2 } {
            self.pick_tangent(p, cx);
        }
        self.see(cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        let typed = points::plain_length(text, cx);
        // A length that reads but is not above zero, where a radius or a diameter is asked: said as such (not as words
        // the line could not read), the step kept for the right value.
        let asks_size = (self.mode == Mode::Ttr && self.tangents.len() == 2)
            || (self.mode == Mode::Center && self.d.last().is_some());
        if asks_size
            && typed.is_some_and(|r| r.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater))
        {
            let what = if self.mode == Mode::Center && self.diameter {
                "Çap"
            } else {
                "Yarıçap"
            };
            cx.say(
                Level::Warn,
                format!(
                    "{LABEL}: {what} sıfırdan büyük olmalı; {} cinsinden pozitif bir değer yazın.",
                    cx.format().length_unit_name()
                ),
            );
            return true;
        }
        let radius = typed.filter(|r| *r > 0.0);
        let done = if self.mode == Mode::Ttr && self.tangents.len() == 2 {
            match radius {
                Some(r) => {
                    self.commit_tangent(r, cx);
                    true
                }
                None => false,
            }
        } else if let (Mode::Center, Some(centre), Some(r)) = (self.mode, self.d.last(), radius) {
            self.commit(centre, if self.diameter { r / 2.0 } else { r }, cx);
            true
        } else if self.option(&upper_tr(trim_white(text)), cx) {
            true
        } else {
            match cx.typed_point(text, self.d.last(), self.d.hover) {
                Some(p) => {
                    self.accept(p, cx);
                    true
                }
                None => false,
            }
        };
        self.see(cx);
        done
    }

    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        let last_radius = cx.memory.circle_radius;
        let flow = if self.mode == Mode::Ttr && self.tangents.len() == 2 && last_radius > 0.0 {
            self.commit_tangent(last_radius, cx);
            Flow::Stay
        } else if self.tangent_modes() && !self.tangents.is_empty() {
            self.tangents.clear();
            Flow::Stay
        } else if self.d.pts.is_empty() {
            Flow::Exit
        } else {
            self.d.reset();
            Flow::Stay
        };
        self.see(cx);
        flow
    }

    /// Ctrl+Z (ADR 0018): the circle just written (as an undo), else the
    /// draft starts over; tangent picks stay, as on the web.
    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        let done = self.d.undo_step(false, cx);
        self.see(cx);
        done
    }

    fn preview(&self, format: &Format) -> Preview {
        if self.tangent_modes() {
            let mut preview = Preview {
                squares: self.tangents.iter().map(|t| t.pick).collect(),
                ..Preview::default()
            };
            let last = self.last_radius();
            if self.tangents.len() == 2
                && last > 0.0
                && let Some(round) = self.ttr_circle(last)
            {
                preview.strokes.push(Stroke::dashed(
                    tessellate_circle(round.c, round.r, PREVIEW_SEGMENTS),
                    true,
                    [4.0, 3.0],
                ));
            }
            return preview;
        }
        let (Some(h), Some(&a)) = (self.d.hover, self.d.pts.first()) else {
            return points::chain_preview(&self.d, format);
        };
        let b = self.d.pts.get(1).copied();
        let built = |c: CurveConstruction| curve_at(&c).ok().as_ref().and_then(round_of);
        let round = match (self.mode, b) {
            (Mode::Center, _) => Some(Round {
                c: a,
                r: if self.diameter {
                    dist(a, h) / 2.0
                } else {
                    dist(a, h)
                },
            }),
            (Mode::Two, _) => built(CurveConstruction::CircleTwoPoints { a: at(a), b: at(h) }),
            (_, Some(b)) => built(CurveConstruction::CircleThreePoints {
                a: at(a),
                b: at(b),
                c: at(h),
            }),
            _ => None,
        };
        let Some(round) = round else {
            return points::chain_preview(&self.d, format);
        };
        let from = if self.mode == Mode::Center {
            a
        } else {
            round.c
        };
        Preview {
            strokes: vec![
                Stroke::solid(tessellate_circle(round.c, round.r, PREVIEW_SEGMENTS), true),
                Stroke::dashed(vec![from, h], false, [3.0, 3.0]),
            ],
            tag: Some(Tag {
                at: h,
                // Merkez, çap asks for the diameter: the tag says the diameter, not the radius it halves.
                lines: vec![if self.mode == Mode::Center && self.diameter {
                    format!("çap {}", format.length(round.r * 2.0))
                } else {
                    format!("r {}", format.length(round.r))
                }],
            }),
            ..Preview::default()
        }
    }
}
