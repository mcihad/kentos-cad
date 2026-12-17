//! Yol (docs/adr/9255): a road of the zoning plan drawn as its centre line. The axis is clicked (snapping) or typed;
//! while it is drawn the blocks the plan would have with it are shown filled, worked out by the command's own plan
//! (`cad.zoning.roads.create`), so the junction, the corners cut and the blocks born are seen before the click. Enter
//! or a right click writes the road in one step “Yol”; the blocks follow it in the same step. The tool stays for the
//! next road.
//!
//! Yay (A, docs/adr/9255 §44) makes the next parts arcs, each tangent to the part before it (the first part straight),
//! a road's curve drawn with its end point alone.
//!
//! Genişlik (G), Tür (T) and Dönüş (D) stay for as long as the app lives ([`crate::tool::Memory`]); the panel shows
//! them while the tool runs and the value field beside the cursor takes the width.

use kentos_commands::{CommandResult, PlanPart, ZoningRoad, ZoningRoadKind, ZoningRoadsCreate};
use kentos_geometry_core::geom::bulge::{bulge_path_length, bulge_path_outline, bulge_via};
use kentos_geometry_core::geometry::dist;
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::zoning_roads::{self, number_text};
use kentos_num::TAU;

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::points::{self, Taken};
use crate::prompt::{Prompt, upper_tr};
use crate::tool::{Context, Flow, Memory, OptionChoice, Pointer, Preview, Stroke, Tag, Tone, Tool};
use crate::tool_settings::{Setting, choices};

/// Yol's id: its command is `tool.planRoadAxis`.
pub const ID: &str = "planRoadAxis";
pub const LABEL: &str = "Yol";

/// The widths the panel offers, m: the widths approved plans draw most.
const WIDTHS: [f64; 7] = [7.0, 10.0, 12.0, 15.0, 20.0, 25.0, 30.0];
/// How finely a preview draws an arc.
const SEGMENTS: f64 = 96.0;

/// A value Yol asks for on the command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asking {
    Width,
    Turn,
}

/// The blocks the plan would have with the road drawn so far: their rings to draw, how many.
#[derive(Clone, Debug, Default)]
struct Ghost {
    rings: Vec<Vec<Vec<Vec2>>>,
    blocks: usize,
}

/// Yol.
#[derive(Clone, Debug, Default)]
pub struct PlanRoadAxis {
    d: Taken,
    asking: Option<Asking>,
    seen: Option<(Memory, Format)>,
    ghost: Option<Ghost>,
    /// The blocks the plan has now, for the count a written road reports.
    blocks_now: usize,
    /// The layer the width signs go on (the active one), when they are placed.
    sign_layer: Option<String>,
    /// Each part's bulge so far (0: straight), one fewer than the points.
    bulges: Vec<f64>,
    /// How the next parts are drawn: straight, arcs tangent to the part before, or arcs through a point.
    arc: ArcMode,
    /// The point a three-point arc passes through, clicked before its end.
    through: Option<Vec2>,
}

/// Yay's modes (docs/adr/9255 §44, §52).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ArcMode {
    #[default]
    Off,
    /// An arc tangent to the part before: its end alone.
    Tangent,
    /// An arc through a point: the point, then its end.
    Through,
}

impl ArcMode {
    fn next(self) -> ArcMode {
        match self {
            ArcMode::Off => ArcMode::Tangent,
            ArcMode::Tangent => ArcMode::Through,
            ArcMode::Through => ArcMode::Off,
        }
    }

    fn label(self) -> &'static str {
        match self {
            ArcMode::Off => "kapalı",
            ArcMode::Tangent => "teğet",
            ArcMode::Through => "üç nokta",
        }
    }
}

/// The bulge of the arc from `a`, leaving it along `dir`, to `b`: the angle from the tangent to the chord is a quarter
/// of the arc's turn doubled (bulge = tan(turn / 4) = tan(that angle / 2)). None when `b` lies (almost) behind `a`.
fn tangent_bulge(dir: Vec2, a: Vec2, b: Vec2) -> Option<f64> {
    let (cx, cy) = (b.x - a.x, b.y - a.y);
    let alpha = kentos_num::atan2(dir.x * cy - dir.y * cx, dir.x * cx + dir.y * cy);
    (alpha.abs() < 0.99 * kentos_num::PI).then(|| kentos_num::tan(alpha / 2.0))
}

/// The direction a path of `pts` and part `bulges` leaves its last point: its last chord turned by half its arc.
fn end_direction(pts: &[Vec2], bulges: &[f64]) -> Option<Vec2> {
    let n = pts.len();
    if n < 2 {
        return None;
    }
    let (a, b) = (pts[n - 2], pts[n - 1]);
    let turn = 2.0 * kentos_num::atan(bulges.get(n - 2).copied().unwrap_or(0.0));
    let c = kentos_num::atan2(b.y - a.y, b.x - a.x) + turn;
    Some(Vec2::new(kentos_num::cos(c), kentos_num::sin(c)))
}

/// A road's bulges as the command takes them: one a point, the last 0; none when every part is straight.
fn wire_bulges(bulges: &[f64]) -> Option<Vec<f64>> {
    bulges
        .iter()
        .any(|b| *b != 0.0)
        .then(|| bulges.iter().copied().chain([0.0]).collect())
}

/// The layer Yol's and Yol ızgarası's width signs go on: the active one, when Genişlik yazısı is on.
pub(crate) fn sign_layer(cx: &Context<'_>) -> Option<String> {
    cx.memory
        .plan_road_signs
        .then(|| cx.doc.layers().active().to_owned())
}

pub(crate) fn kind_of(m: &Memory) -> ZoningRoadKind {
    ZoningRoadKind::ALL[usize::from(m.plan_road_kind).min(ZoningRoadKind::ALL.len() - 1)]
}

/// The blocks a drawing has now.
pub(crate) fn blocks_in(cx: &Context<'_>) -> usize {
    cx.doc
        .entities()
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Block))
        .count()
}

/// A preview point of a contract point.
fn at(p: &kentos_commands::Vec2) -> Vec2 {
    Vec2::new(p.x, p.y)
}

/// A ring's outline, its arcs drawn as the preview draws them.
pub(crate) fn ring_points(pts: &[kentos_commands::Vec2], bulges: Option<&[f64]>) -> Vec<Vec2> {
    let pts: Vec<Vec2> = pts.iter().map(at).collect();
    bulge_path_outline(
        &kentos_geometry_core::coords::Coords::plane(pts),
        bulges,
        true,
        TAU / SEGMENTS,
    )
}

impl PlanRoadAxis {
    pub fn new() -> Self {
        Self::default()
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.seen = Some((*cx.memory, cx.format()));
        self.sign_layer = sign_layer(cx);
    }

    fn memory(&self) -> Memory {
        self.seen.map(|(m, _)| m).unwrap_or_default()
    }

    fn format(&self) -> Format {
        self.seen.map(|(_, f)| f).unwrap_or_default()
    }

    /// The bulge of the part from the last point to `p`: an arc tangent to the part before (Yay teğet), an arc through
    /// the point clicked (Yay üç nokta), else straight. None when a tangent arc would turn back.
    fn bulge_to(&self, p: Vec2) -> Option<f64> {
        match self.arc {
            ArcMode::Off => Some(0.0),
            ArcMode::Tangent => {
                let (Some(last), Some(dir)) =
                    (self.d.last(), end_direction(&self.d.pts, &self.bulges))
                else {
                    return Some(0.0);
                };
                tangent_bulge(dir, last, p)
            }
            ArcMode::Through => Some(
                self.d
                    .last()
                    .zip(self.through)
                    .and_then(|(last, m)| bulge_via(last, m, p))
                    .unwrap_or(0.0),
            ),
        }
    }

    /// The road along `pts` and its parts' `bulges` at the kept values, as the command takes it.
    fn road(&self, pts: &[Vec2], bulges: &[f64]) -> ZoningRoad {
        let m = self.memory();
        ZoningRoad {
            pts: points::wire_all(pts),
            bulges: wire_bulges(bulges),
            closed: false,
            width: m.plan_road_width,
            kind: kind_of(&m),
            turn: (m.plan_road_turn > 0.0).then_some(m.plan_road_turn),
        }
    }

    fn command(&self, pts: &[Vec2], bulges: &[f64]) -> ZoningRoadsCreate {
        ZoningRoadsCreate {
            layer_id: None,
            roads: vec![self.road(pts, bulges)],
            sign_layer_id: self.sign_layer.clone(),
            expected_revision: None,
        }
    }

    /// The blocks the plan would have with the axis drawn to `to`, by the command's plan.
    fn work_out(&mut self, to: Vec2, cx: &Context<'_>) {
        let mut pts = self.d.pts.clone();
        pts.push(to);
        let mut bulges = self.bulges.clone();
        bulges.push(self.bulge_to(to).unwrap_or(0.0));
        if pts.len() < 2 || pts.windows(2).all(|w| dist(w[0], w[1]) < points::SAME) {
            self.ghost = None;
            return;
        }
        self.ghost = match zoning_roads::plan_in(cx.doc, &self.command(&pts, &bulges)) {
            CommandResult::Completed { output, .. } => Some(Ghost {
                rings: output
                    .blocks
                    .iter()
                    .filter_map(|e| match e {
                        kentos_commands::Entity::Polygon(p) => {
                            let mut rings = vec![ring_points(&p.pts, p.bulges.as_deref())];
                            for h in p.holes.iter().flatten() {
                                rings.push(ring_points(&h.pts, h.bulges.as_deref()));
                            }
                            Some(rings)
                        }
                        _ => None,
                    })
                    .collect(),
                blocks: output.blocks.len(),
            }),
            _ => None,
        };
    }

    /// The road along the points in, written in one step; the points start over.
    fn write(&mut self, cx: &mut Context<'_>) {
        self.see(cx);
        let pts = self.d.pts.clone();
        let bulges = std::mem::take(&mut self.bulges);
        self.through = None;
        if pts.len() < 2 {
            self.d.reset();
            return;
        }
        let before = blocks_in(cx);
        let decided = crate::plan_brush::decided_blocks(cx);
        let m = self.memory();
        let result = zoning_roads::execute(
            &mut kentos_native_application::ExecutionContext::new(cx.doc),
            self.command(&pts, &bulges),
        );
        let f = cx.format();
        if points::written(result, cx).is_some() {
            let after = blocks_in(cx);
            let change = match after.cmp(&before) {
                std::cmp::Ordering::Greater => format!(" ({} yeni)", after - before),
                std::cmp::Ordering::Less => format!(" ({} birleşti)", before - after),
                std::cmp::Ordering::Equal => String::new(),
            };
            let gone = crate::plan_brush::gone_words(&decided, cx);
            cx.say(
                if gone.is_empty() {
                    Level::Success
                } else {
                    Level::Warn
                },
                format!(
                    "{} eklendi: {} genişlik, {} uzunluk. Planda {} ada{change}.{gone}",
                    kind_of(&m).label(),
                    f.length(m.plan_road_width),
                    f.length(bulge_path_length(
                        &pts,
                        wire_bulges(&bulges).as_deref(),
                        false
                    )),
                    after
                ),
            );
            self.blocks_now = after;
        }
        self.d.reset();
        self.ghost = None;
    }

    /// A width or a radius typed for the value asked; false when it is not a number.
    fn value(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        let Some((_, v)) = crate::points::plain_value(text, cx) else {
            return false;
        };
        match self.asking {
            Some(Asking::Width) => {
                if !(v > 0.0 && v <= kentos_commands::MAX_PLAN_ROAD_WIDTH) {
                    cx.say(
                        Level::Warn,
                        "Yolun genişliği 0'dan büyük, en çok 200 m olmalı.",
                    );
                    return true;
                }
                cx.memory.plan_road_width = v;
            }
            Some(Asking::Turn) => {
                if !(0.0..=kentos_commands::MAX_PLAN_ROAD_WIDTH).contains(&v) {
                    cx.say(
                        Level::Warn,
                        "Dönüş dairesinin yarıçapı 0 ile 200 m arasında olmalı; 0 dairesiz.",
                    );
                    return true;
                }
                cx.memory.plan_road_turn = v;
            }
            None => return false,
        }
        self.asking = None;
        self.see(cx);
        true
    }

    /// An option's letter: whether it was one.
    fn option(&mut self, key: &str, cx: &mut Context<'_>) -> bool {
        match key {
            "T" => {
                cx.memory.plan_road_kind =
                    (cx.memory.plan_road_kind + 1) % ZoningRoadKind::ALL.len() as u8;
            }
            "G" => self.asking = Some(Asking::Width),
            "D" => self.asking = Some(Asking::Turn),
            "A" => {
                self.arc = self.arc.next();
                self.through = None;
            }
            _ => return false,
        }
        self.see(cx);
        true
    }

    pub(crate) fn kind_choices(&self) -> Vec<OptionChoice> {
        kind_choices(&self.memory())
    }
}

/// Genişlik's choices, the kept width checked (a width typed that is not among them added): Yol, Yol düzenle.
pub(crate) fn width_choices(m: &Memory, f: &Format) -> Vec<OptionChoice> {
    let width = number_text(m.plan_road_width);
    let mut widths = choices(
        &WIDTHS
            .iter()
            .map(|w| (number_text(*w), format!("{} m", number_text(*w))))
            .collect::<Vec<_>>()
            .iter()
            .map(|(t, l)| (t.as_str(), l.as_str()))
            .collect::<Vec<_>>(),
        &width,
    );
    if !widths.iter().any(|c| c.checked) {
        widths.push(OptionChoice {
            label: f.length(m.plan_road_width),
            typed: width,
            icon: None,
            preview: None,
            checked: true,
            command: None,
        });
    }
    widths
}

/// Tür's choices, the kept one checked (Yol, Yol ızgarası).
pub(crate) fn kind_choices(m: &Memory) -> Vec<OptionChoice> {
    let now = kind_of(m);
    ZoningRoadKind::ALL
        .iter()
        .map(|k| OptionChoice {
            label: k.label().to_owned(),
            typed: k.code().to_owned(),
            icon: None,
            preview: None,
            checked: *k == now,
            command: None,
        })
        .collect()
}

impl Tool for PlanRoadAxis {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        let (m, f) = (self.memory(), self.format());
        let unit = f.length_unit_label();
        let options = |p: Prompt| {
            p.option_with("Genişlik", "G", f.length(m.plan_road_width))
                .option_with("Tür", "T", kind_of(&m).label())
                .option_with(
                    "Dönüş",
                    "D",
                    if m.plan_road_turn > 0.0 {
                        f.length(m.plan_road_turn)
                    } else {
                        "yok".to_owned()
                    },
                )
                .option_with("Yay", "A", self.arc.label())
        };
        match self.asking {
            Some(Asking::Width) => Prompt::new(
                LABEL,
                format!(
                    "yolun genişliğini {unit} olarak yazın (Enter: {})",
                    f.plain(m.plan_road_width)
                ),
            ),
            Some(Asking::Turn) => Prompt::new(
                LABEL,
                format!(
                    "serbest uçtaki dönüş dairesinin yarıçapını {unit} olarak yazın; 0 dairesiz (Enter: {})",
                    f.plain(m.plan_road_turn)
                ),
            ),
            None if self.d.pts.is_empty() => {
                options(Prompt::new(LABEL, "yol ekseninin ilk noktasını belirtin"))
            }
            None if m.plan_road_finish_on_touch => options(Prompt::new(
                LABEL,
                "eksenin sonraki noktasını belirtin; bir yola ya da sınıra değen nokta, Enter ya da sağ tık yolu bitirir",
            )),
            None if self.arc == ArcMode::Through && self.through.is_none() => {
                options(Prompt::new(LABEL, "yayın geçeceği noktayı belirtin"))
            }
            None if self.arc == ArcMode::Through => options(Prompt::new(
                LABEL,
                "yayın bitiş noktasını belirtin; Esc geçiş noktasını kaldırır",
            )),
            None if self.arc == ArcMode::Tangent && self.d.pts.len() >= 2 => options(Prompt::new(
                LABEL,
                "yayın bitiş noktasını belirtin (önceki parçaya teğet); Enter ya da sağ tık yolu bitirir",
            )),
            None if self.arc == ArcMode::Tangent => options(Prompt::new(
                LABEL,
                "ilk parça düzdür, yay ondan sonra gelir: eksenin sonraki noktasını belirtin",
            )),
            None => options(Prompt::new(
                LABEL,
                "eksenin sonraki noktasını belirtin; Enter ya da sağ tık yolu bitirir",
            )),
        }
    }

    fn point_count(&self) -> usize {
        self.d.pts.len()
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        self.see(cx);
        self.blocks_now = blocks_in(cx);
        Flow::Stay
    }

    fn snap_from(&self) -> Option<Vec2> {
        self.d.last()
    }

    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.asking = None;
        if self.d.last().is_some_and(|q| dist(q, p) < points::SAME) {
            return true;
        }
        // Yay üç nokta: the first click after a point is the point the arc passes through.
        if self.arc == ArcMode::Through && !self.d.pts.is_empty() && self.through.is_none() {
            self.through = Some(p);
            self.see(cx);
            return true;
        }
        if self.arc == ArcMode::Through
            && let (Some(last), Some(m)) = (self.d.last(), self.through)
            && bulge_via(last, m, p).is_none()
        {
            cx.say(
                Level::Warn,
                "Yayın üç noktası bir doğru üstünde; bitişi başka yere verin ya da Esc ile geçiş noktasını kaldırın.",
            );
            return true;
        }
        let bulge = if self.d.pts.is_empty() {
            None
        } else {
            match self.bulge_to(p) {
                Some(b) => Some(b),
                None => {
                    cx.say(
                        Level::Warn,
                        "Yay geriye dönemez: noktayı önceki parçanın gidişi yönünde verin ya da Yay'ı kapatın (A).",
                    );
                    return true;
                }
            }
        };
        self.d.begin(p, cx);
        self.d.pts.push(p);
        self.bulges.extend(bulge);
        self.through = None;
        self.see(cx);
        // Değince bitir: a point after the first that meets a road or the boundary ends the road.
        if cx.memory.plan_road_finish_on_touch
            && self.d.pts.len() >= 2
            && zoning_roads::meets_plan(
                cx.doc,
                kentos_commands::Vec2 { x: p.x, y: p.y },
                cx.memory.plan_road_width,
            )
        {
            self.write(cx);
        }
        true
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        let to = self.d.constrain(p, cx);
        self.d.hover = Some(to);
        if self.d.pts.is_empty() {
            self.ghost = None;
        } else {
            self.work_out(to, cx);
        }
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        let point = self.d.constrain(p, cx);
        self.accept_point(point, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        self.see(cx);
        let typed = trim_white(text);
        if self.option(&upper_tr(typed), cx) {
            return true;
        }
        if self.asking.is_some() {
            return self.value(typed, cx);
        }
        let Some(p) = cx.typed_point(text, self.d.last(), self.d.hover) else {
            return false;
        };
        self.accept_point(p, cx)
    }

    fn option_choices(&self, key: &str) -> Vec<OptionChoice> {
        if key == "T" {
            self.kind_choices()
        } else {
            Vec::new()
        }
    }

    fn choose_option(&mut self, key: &str, typed: &str, cx: &mut Context<'_>) -> bool {
        if key != "T" {
            return false;
        }
        let word = trim_white(typed).to_lowercase();
        let Some(i) = ZoningRoadKind::ALL
            .iter()
            .position(|k| k.code() == word || upper_tr(k.label()) == upper_tr(typed))
        else {
            return false;
        };
        cx.memory.plan_road_kind = i as u8;
        self.see(cx);
        true
    }

    fn settings(&self, f: &Format) -> Vec<Setting> {
        let m = self.memory();
        let mut out = vec![
            Setting::choice("G", "Genişlik", width_choices(&m, f)).open(),
            Setting::choice("T", "Tür", self.kind_choices()),
            Setting::toggle("Y", "Genişlik yazısı", m.plan_road_signs),
            Setting::toggle("B", "Değince bitir", m.plan_road_finish_on_touch),
            Setting::text(
                "D",
                "Dönüş dairesi",
                if m.plan_road_turn > 0.0 {
                    f.length(m.plan_road_turn)
                } else {
                    "Yok".into()
                },
            ),
        ];
        if let Some(least) = kind_of(&m).least_width()
            && m.plan_road_width < least
        {
            out.push(Setting::notice(
                "U",
                "Dar yol",
                format!(
                    "Gelişme alanında {} en az {} m olur (Mekânsal Planlar Yapım Yönetmeliği m.26/6-c). Yine çizilir.",
                    kind_of(&m).label().to_lowercase(),
                    number_text(least)
                ),
            ));
        }
        out.push(Setting::hint(
            "H",
            "Nasıl",
            "Yolun eksenini tıklayın. Kavşak, köşe kırığı ve adalar yolların bıraktığı yerde kendiliğinden oluşur; yol \
             değişince adalar onu izler. Enter ya da sağ tık yolu bitirir, araç sıradaki yolu bekler.",
        ));
        out
    }

    fn cursor_settings(&self) -> &'static [&'static str] {
        &["G"]
    }

    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        let ok = match key {
            "G" => match cx.typed_length(trim_white(value).trim_end_matches('m').trim()) {
                Some(w) if w > 0.0 && w <= kentos_commands::MAX_PLAN_ROAD_WIDTH => {
                    cx.memory.plan_road_width = w;
                    true
                }
                _ => false,
            },
            "T" => self.choose_option("T", value, cx),
            "Y" => {
                cx.memory.plan_road_signs = trim_white(value) == "yes";
                true
            }
            "B" => {
                cx.memory.plan_road_finish_on_touch = trim_white(value) == "yes";
                true
            }
            "D" => {
                let words = upper_tr(trim_white(value));
                if words.is_empty() || words == "YOK" {
                    cx.memory.plan_road_turn = 0.0;
                    true
                } else {
                    match cx.typed_length(trim_white(value)) {
                        Some(r) if (0.0..=kentos_commands::MAX_PLAN_ROAD_WIDTH).contains(&r) => {
                            cx.memory.plan_road_turn = r;
                            true
                        }
                        _ => false,
                    }
                }
            }
            _ => false,
        };
        if !ok {
            cx.say(
                Level::Warn,
                "Değer okunamadı; genişliği ve yarıçapı metre olarak yazın.",
            );
        }
        self.see(cx);
        if let Some(h) = self.d.hover
            && !self.d.pts.is_empty()
        {
            self.work_out(h, cx);
        }
        ok
    }

    /// A value asked: it stays as it was. Else the road along the points in; none: the tool leaves.
    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        if self.asking.take().is_some() {
            return Flow::Stay;
        }
        if self.d.pts.is_empty() {
            return Flow::Exit;
        }
        self.write(cx);
        Flow::Stay
    }

    fn cancel(&mut self, _cx: &mut Context<'_>) -> bool {
        if self.asking.take().is_some() {
            return true;
        }
        self.ghost = None;
        if self.through.take().is_some() {
            return true;
        }
        let popped = self.d.pts.pop().is_some();
        self.bulges.truncate(self.d.pts.len().saturating_sub(1));
        popped
    }

    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        self.cancel(cx)
    }

    /// The axis so far to the cursor, dashed; the plan's blocks with it, filled; the kind, the size and the blocks'
    /// count beside the cursor.
    fn preview(&self, format: &Format) -> Preview {
        let mut preview = Preview {
            tracking: self.d.tracking,
            ..Preview::default()
        };
        let Some(h) = self.d.hover else {
            return preview;
        };
        if self.d.pts.is_empty() {
            return preview;
        }
        let axis: Vec<Vec2> = self.d.pts.iter().copied().chain([h]).collect();
        let mut bulges = self.bulges.clone();
        bulges.push(self.bulge_to(h).unwrap_or(0.0));
        let bulges = wire_bulges(&bulges);
        let drawn = match &bulges {
            Some(b) => bulge_path_outline(
                &kentos_geometry_core::coords::Coords::plane(axis.clone()),
                Some(b),
                false,
                TAU / SEGMENTS,
            ),
            None => axis.clone(),
        };
        preview
            .strokes
            .push(Stroke::dashed(drawn, false, [8.0, 3.0]));
        let m = self.memory();
        let mut lines = vec![
            kind_of(&m).label().to_owned(),
            format!(
                "{} × {}",
                format.length(m.plan_road_width),
                format.length(bulge_path_length(&axis, bulges.as_deref(), false))
            ),
        ];
        if let Some(g) = &self.ghost {
            for rings in &g.rings {
                preview.areas.push(crate::tool::Area {
                    rings: rings.clone(),
                    fill: 0.14,
                    width: 1.2,
                    dash: None,
                    fill_tone: Tone::Accent,
                });
            }
            let change = g.blocks as i64 - self.blocks_now as i64;
            lines.push(match change {
                0 => format!("{} ada", g.blocks),
                c if c > 0 => format!("{} ada (+{c})", g.blocks),
                c => format!("{} ada ({c})", g.blocks),
            });
        }
        preview.tag = Some(Tag { at: h, lines });
        preview
    }
}
