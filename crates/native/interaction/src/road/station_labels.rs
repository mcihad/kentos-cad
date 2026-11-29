//! Km yaz (docs/adr/0189; Netcad's Obje Üzerinde Dizi with ??KM labels; the
//! web's `StationLabelTool`, `apps/web/src/tools/stationLabelTool.ts`): a
//! route's stations at the multiples of an interval of its km and its ends,
//! and at each a tick, the km as a text square to the route, a cross-section
//! and a point. Where and what is the core's (`ops::stationing`); the tool
//! picks the route, shows everything faint and writes it through
//! `cad.entities.create` (step “Km yaz”) on the active layer, in the current
//! colour.
//!
//! - A click on a route (a line, a polyline, an arc, a circle, an ellipse, a
//!   fit-point curve, an area's outer ring) picks it; a single selected route
//!   is taken at the start. Enter, Uygula or a quick right click writes and
//!   the tool waits for the next route. Esc and Ctrl+Z let the route go; Esc
//!   with none leaves.
//! - The options are the session's (`Memory::station_*`): Aralık (A, m of
//!   km), Başlangıç (B, a km), Ters (T, each route's own), Yazı (Y: sol,
//!   sağ, yok; the key turns to the next, the chip offers them), Yükseklik
//!   (H, paper mm), Stil (S, a CAD project's), İşaret (İ), Enkesit (E, the
//!   half width; 0 none), Nokta (N, the offset, the right positive; an empty
//!   Enter none), Uçlar (U).
//! - On a route with measures (docs/adr/0224 §6) Ölçü (M) shows, on when the
//!   route is picked: the km are its measures (`ops::stationing::
//!   measure_stations`), and Başlangıç and Ters, which the measures settle,
//!   are not offered.

use kentos_commands::{AnnotationKind, AnnotationWork, AnnotationsWrite, StationText};
use kentos_domain::Slot;
use kentos_geometry_core::entity::Shape;
use kentos_geometry_core::ops::lrs::{self, Route as Measures};
use kentos_geometry_core::ops::stationing::{self as rules, Look, Rules, Side, Stationing};
use kentos_geometry_core::tools::point_calc::{km_text, km_value, route_of};
use kentos_geometry_core::tools::point_text::{parse_number, trim_white};
use kentos_native_application::{ExecutionContext, annotations_write};

use crate::Vec2;
use crate::format::{Format, js_number};
use crate::log::Level;
use crate::modify::MAX_GHOSTS;
use crate::points;
use crate::prompt::{Prompt, upper_tr};
use crate::styles;
use crate::tool::{
    Context, Cursor, Flow, Marker, MarkerShape, Memory, OptionChoice, Pointer, Preview, Stroke,
    TextGhost, Tone, Tool,
};

/// The tool's id: its command is `tool.stationLabels`.
pub const ID: &str = "stationLabels";
pub const LABEL: &str = "Km yaz";
/// Aralık at the start, metres of km.
pub const FIRST_INTERVAL: f64 = 20.0;
/// Yükseklik at the start, paper mm.
pub const FIRST_HEIGHT_MM: f64 = 2.0;
/// The tick's half length, paper mm.
pub const TICK_MM: f64 = 2.0;
/// Why a click gave no route.
pub const NO_OBJECT_HERE: &str = "Tıklanan yerde nesne yok; çizginin, yayın, dairenin, elipsin, eğrinin ya da alanın üzerine tıklayın.";

/// The values Yazı offers, in its key's order: the side, its name, its icon.
pub const SIDES: [(Option<Side>, &str); 3] = [
    (Some(Side::Left), "sol"),
    (Some(Side::Right), "sağ"),
    (None, "yok"),
];

/// What a key asked for, waiting for its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asking {
    Interval,
    Start,
    Height,
    Section,
    Point,
    Style,
}

/// The route walked: the object's slot and its shape as it was picked, and
/// its measures when it has any (docs/adr/0224 §6).
#[derive(Clone, Debug)]
struct Route {
    slot: Slot,
    shape: Shape,
    measures: Option<Measures>,
}

impl Route {
    /// The object at `slot` as a route Km yaz walks; none when it has no way.
    fn of(slot: Slot, e: &kentos_commands::Entity) -> Option<Route> {
        let shape = kentos_native_application::geometry::shape(e);
        route_of(&shape)?;
        let measures = kentos_native_application::geometry::route(e)
            .filter(|r| lrs::measure_range(r).is_some());
        Some(Route {
            slot,
            shape,
            measures,
        })
    }
}

pub struct StationLabels {
    route: Option<Route>,
    reverse: bool,
    /// Ölçü: the km are the route's measures (each route's own, on when it is picked).
    by_measure: bool,
    asking: Option<Asking>,
    /// What the route takes now, or why nothing; worked out again when the
    /// options, the project or the route changed.
    plan: Option<Result<Stationing, String>>,
    seen: Option<(Memory, Format, styles::Seen, bool, bool, Option<Slot>)>,
    /// What the plan was written with: the texts' height (m), face and width.
    height: f64,
    face: kentos_commands::TextFace,
    width_factor: f64,
}

impl Default for StationLabels {
    fn default() -> Self {
        Self::new()
    }
}

/// The side's name as the prompt says it.
fn side_name(side: Option<Side>) -> &'static str {
    SIDES
        .iter()
        .find(|(s, _)| *s == side)
        .map_or("sol", |(_, name)| name)
}

/// The paper height, mm: a CAD project's chosen style's when it fixes one,
/// else Yükseklik's.
fn height_mm(cx: &Context<'_>) -> f64 {
    let settings = cx.doc.settings();
    styles::shown(settings)
        .then(|| styles::text_style(cx.memory, settings).and_then(|s| s.height))
        .flatten()
        .unwrap_or_else(|| cx.annotation_mm(AnnotationKind::Station))
}

impl StationLabels {
    pub fn new() -> Self {
        Self {
            route: None,
            reverse: false,
            by_measure: false,
            asking: None,
            plan: None,
            seen: None,
            height: 1.0,
            face: kentos_commands::TextFace::default(),
            width_factor: 1.0,
        }
    }

    /// Whether the km are the route's measures: Ölçü is on and the route has them.
    fn measuring(&self) -> bool {
        self.by_measure && self.route.as_ref().is_some_and(|r| r.measures.is_some())
    }

    /// Takes a route: its own Ters off, Ölçü on when it has measures.
    fn take(&mut self, route: Route) {
        self.by_measure = route.measures.is_some();
        self.route = Some(route);
        self.reverse = false;
    }

    /// Lets the route go, with its own options.
    fn drop_route(&mut self) {
        self.route = None;
        self.reverse = false;
        self.by_measure = false;
    }

    /// The plan for the route as the options are now; worked out again only
    /// when something it depends on changed.
    fn see(&mut self, cx: &mut Context<'_>) {
        let key = (
            cx.seen_memory(),
            cx.format(),
            styles::Seen::text(cx),
            self.reverse,
            self.by_measure,
            self.route.as_ref().map(|r| r.slot),
        );
        if self.seen.as_ref() == Some(&key) {
            return;
        }
        self.seen = Some(key);
        let Some(route) = &self.route else {
            self.plan = None;
            return;
        };
        let m = *cx.memory;
        let f = cx.format();
        let scale = cx.doc.settings().plot_scale / 1000.0;
        self.height = height_mm(cx) * scale;
        self.face = styles::text_face(cx);
        self.width_factor = styles::text_width_factor(cx).unwrap_or(1.0);
        let r = Rules {
            interval: m.station_interval,
            start: m.station_start,
            reverse: self.reverse,
            ends: m.station_ends,
            decimals: f.length_decimals,
        };
        let look = Look {
            text: m.station_text,
            height: self.height,
            tick: if m.station_tick { TICK_MM * scale } else { 0.0 },
            section: m.station_section,
            point: m.station_point,
        };
        let plan = match route.measures.as_ref().filter(|_| self.by_measure) {
            Some(measures) => rules::measure_stationing(measures, &r, &look),
            None => rules::stationing(&route.shape, &r, &look),
        };
        if let Err(why) = &plan {
            cx.say(Level::Warn, why.clone());
        }
        self.plan = Some(plan);
    }

    /// The route under the click: the most specific object that has one.
    fn pick(&mut self, at: Vec2, cx: &mut Context<'_>) {
        let hits = cx.spatial.hits(at, cx.pick_tolerance());
        if hits.is_empty() {
            cx.say(Level::Warn, NO_OBJECT_HERE);
            return;
        }
        let found = hits
            .into_iter()
            .find_map(|slot| Route::of(slot, cx.doc.get(slot)?));
        match found {
            Some(route) => {
                self.take(route);
                self.seen = None;
                self.see(cx);
            }
            None => cx.say(Level::Warn, rules::NO_ROUTE),
        }
    }

    /// Writes the plan in one step and says what came of it; the tool waits for the next route.
    fn write(&mut self, cx: &mut Context<'_>) {
        self.see(cx);
        let Some(Ok(plan)) = &self.plan else {
            return;
        };
        let Some(route) = &self.route else {
            return;
        };
        if plan.ticks.is_empty()
            && plan.texts.is_empty()
            && plan.sections.is_empty()
            && plan.points.is_empty()
        {
            cx.say(
                Level::Warn,
                format!(
                    "{LABEL}: yazılacak bir şey yok; Yazı, İşaret, Enkesit ya da Nokta’yı açın."
                ),
            );
            return;
        }
        // The command lays the same stations out again and writes them (docs/adr/0622 §9).
        let m = *cx.memory;
        let input = AnnotationsWrite {
            layer_id: cx.doc.layers().active().to_owned(),
            work: AnnotationWork::Stations {
                id: crate::edge::uid(cx.doc, route.slot),
                interval: m.station_interval,
                start: m.station_start,
                reverse: self.reverse,
                measures: self.measuring(),
                ends: m.station_ends,
                text: match m.station_text {
                    Some(Side::Left) => StationText::Left,
                    Some(Side::Right) => StationText::Right,
                    None => StationText::None,
                },
                tick: m.station_tick,
                section: m.station_section,
                point: m.station_point,
            },
            height: Some(height_mm(cx)),
            face: Some(self.face.clone()),
            width_factor: (self.width_factor != 1.0).then_some(self.width_factor),
            color: cx.draft.color_text(),
            expected_revision: None,
        };
        let result = annotations_write::execute(&mut ExecutionContext::new(cx.doc), input);
        let Some(out) = points::written(result, cx) else {
            return;
        };
        let count = out.count;
        cx.say(
            Level::Success,
            format!("{LABEL}: {count} istasyon yazıldı."),
        );
        // By measure, a stretch whose corners have no M stays without stations (UR2-043: Sürdür's 7.619 m past the
        // last measured corner went unsaid): its length is said, so the last km is not taken for the route's end.
        if self.measuring()
            && let Some(kentos_commands::Entity::Polyline(p)) = cx.doc.get(route.slot)
            && let Some(ms) = &p.ms
        {
            let n = p.pts.len().min(ms.len());
            let seg = |i: usize| {
                (kentos_num::powi(p.pts[i + 1].x - p.pts[i].x, 2)
                    + kentos_num::powi(p.pts[i + 1].y - p.pts[i].y, 2))
                .sqrt()
            };
            let first = ms[..n].iter().position(Option::is_some);
            let last = ms[..n].iter().rposition(Option::is_some);
            if let (Some(first), Some(last)) = (first, last) {
                let head: f64 = (0..first).map(seg).sum();
                let tail: f64 = (last..n.saturating_sub(1)).map(seg).sum();
                let f = cx.format();
                for (len, side) in [(head, "başındaki"), (tail, "sonundaki")] {
                    if len > 1e-9 {
                        cx.say(
                            Level::Warn,
                            format!(
                                "{LABEL}: güzergâhın {side} {} ölçüsüz (köşelerinde M yok), istasyon yazılmadı; son istasyon \
                                 güzergâhın ucu değil. Bu köşelere M verin ya da Ölçü'yü (M) kapatıp geometrik uzunlukla yazın.",
                                f.length(len)
                            ),
                        );
                    }
                }
            }
        }
        self.drop_route();
        self.plan = None;
        self.seen = None;
    }

    /// A key's option: what became of it, `None` when it is none.
    fn option(&mut self, key: &str, cx: &mut Context<'_>) -> Option<()> {
        let measuring = self.measuring();
        let m = &mut cx.memory;
        match key {
            "A" => self.asking = Some(Asking::Interval),
            "M" if self.route.as_ref().is_some_and(|r| r.measures.is_some()) => {
                self.by_measure = !self.by_measure;
            }
            "B" if !measuring => self.asking = Some(Asking::Start),
            "T" if !measuring => self.reverse = !self.reverse,
            "Y" => {
                let at = SIDES
                    .iter()
                    .position(|(s, _)| *s == m.station_text)
                    .unwrap_or(0);
                m.station_text = SIDES[(at + 1) % SIDES.len()].0;
            }
            "H" => self.asking = Some(Asking::Height),
            "S" if styles::shown(cx.doc.settings()) => self.asking = Some(Asking::Style),
            "İ" => m.station_tick = !m.station_tick,
            "E" => self.asking = Some(Asking::Section),
            "N" => self.asking = Some(Asking::Point),
            "U" => m.station_ends = !m.station_ends,
            _ => return None,
        }
        Some(())
    }

    /// A value typed for what is asked: a wrong one is said and asked again.
    fn answer(&mut self, text: &str, cx: &mut Context<'_>) {
        let Some(what) = self.asking else {
            return;
        };
        let t = trim_white(text);
        let f = cx.format();
        let refused = |cx: &mut Context<'_>, why: &str| {
            cx.say(Level::Warn, format!("{why}; “{t}” yazıldı."));
        };
        match what {
            Asking::Interval => match parse_number(t) {
                Some(n) if n > 0.0 && n.is_finite() => {
                    cx.memory.station_interval = n;
                    self.asking = None;
                }
                _ => refused(
                    cx,
                    "Aralık sıfırdan büyük bir uzunluk olmalı (km’nin metresi)",
                ),
            },
            Asking::Start => match km_value(t) {
                Some(v) => {
                    cx.memory.station_start = v;
                    self.asking = None;
                }
                None => refused(
                    cx,
                    "Başlangıç bir km olmalı: k+mmm.mmm ya da metre (ör. 0+000)",
                ),
            },
            Asking::Height => match parse_number(t) {
                Some(n) if n > 0.0 && n.is_finite() => {
                    cx.memory.heights.set(AnnotationKind::Station, Some(n));
                    self.asking = None;
                }
                _ => refused(cx, "Yükseklik sıfırdan büyük bir sayı olmalı (kâğıtta mm)"),
            },
            Asking::Section => match crate::points::plain_value(t, cx)
                .or_else(|| parse_number(t).map(|n| (n, f.to_metres(n))))
            {
                Some((n, m)) if n >= 0.0 && n.is_finite() => {
                    cx.memory.station_section = m;
                    self.asking = None;
                }
                _ => refused(
                    cx,
                    "Enkesitin yarı genişliği sıfır ya da daha büyük bir uzunluk olmalı (0: yok)",
                ),
            },
            Asking::Point => match crate::points::plain_value(t, cx)
                .or_else(|| parse_number(t).map(|n| (n, f.to_metres(n))))
            {
                Some((n, m)) if n.is_finite() => {
                    cx.memory.station_point = Some(m);
                    self.asking = None;
                }
                _ => refused(
                    cx,
                    "Noktanın sapması bir uzunluk olmalı (sağa artı; boş Enter: nokta yok)",
                ),
            },
            Asking::Style => {
                if styles::take_text(t, cx) {
                    self.asking = None;
                }
            }
        }
    }
}

impl Tool for StationLabels {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        if let Some(what) = self.asking {
            let step = match what {
                Asking::Interval => "km aralığını metre olarak yazın (ör. 20)",
                Asking::Start => "güzergâhın başındaki km’yi yazın (ör. 0+000)",
                Asking::Height => "kâğıt üzerindeki yazı yüksekliğini mm olarak yazın",
                Asking::Section => "enkesitin yarı genişliğini yazın (0: yok)",
                Asking::Point => "noktaların sapmasını yazın (sağa artı; boş Enter: nokta yok)",
                Asking::Style => "yazı stilini menüden seçin ya da adını yazın",
            };
            return Prompt::new(LABEL, step);
        }
        let Some((m, f, style, ..)) = &self.seen else {
            return Prompt::new(LABEL, "güzergâha tıklayın (km’si ilk köşesinde başlar)");
        };
        let on = |b: bool| if b { "açık" } else { "kapalı" };
        let step = match &self.plan {
            Some(Ok(plan)) => format!(
                "{} istasyon; Enter ile yazın ya da başka bir güzergâha tıklayın",
                plan.stations.len()
            ),
            Some(Err(_)) => "bu seçeneklerle yazılamıyor; seçenekleri değiştirin ya da başka bir güzergâha tıklayın".to_owned(),
            None => "güzergâha tıklayın (km’si ilk köşesinde başlar)".to_owned(),
        };
        let section = if m.station_section > 0.0 {
            f.length(m.station_section)
        } else {
            "yok".to_owned()
        };
        let point = m
            .station_point
            .map_or_else(|| "yok".to_owned(), |o| f.length(o));
        let measured = self.route.as_ref().is_some_and(|r| r.measures.is_some());
        let mut prompt = Prompt::new(LABEL, step)
            .option_with(
                "Aralık",
                "A",
                format!("{} m", js_number(m.station_interval)),
            )
            .option_if(measured, "Ölçü", "M", on(self.by_measure));
        // The measures settle where the km start and which way they run.
        if !self.measuring() {
            prompt = prompt
                .option_with(
                    "Başlangıç",
                    "B",
                    km_text(m.station_start, f.length_decimals),
                )
                .toggle("Ters", "T", self.reverse);
        }
        let prompt = prompt
            .option_with("Yazı", "Y", side_name(m.station_text))
            .option_with(
                "Yükseklik",
                "H",
                format!("{} mm", js_number(m.heights.mm(AnnotationKind::Station))),
            )
            .option_if(style.shown, "Stil", "S", style.chosen.clone())
            .option_with("İşaret", "İ", on(m.station_tick))
            .option_with("Enkesit", "E", section)
            .option_with("Nokta", "N", point)
            .option_with("Uçlar", "U", on(m.station_ends));
        if self.route.is_some() {
            prompt.option("Uygula", "Enter")
        } else {
            prompt
        }
    }

    fn point_count(&self) -> usize {
        usize::from(self.route.is_some())
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        // A single selected route is taken at once.
        let selected: Vec<Slot> = cx.selection.ids().to_vec();
        if let [slot] = selected[..]
            && let Some(route) = cx.doc.get(slot).and_then(|e| Route::of(slot, e))
        {
            self.take(route);
        }
        self.see(cx);
        Flow::Stay
    }

    fn snaps(&self) -> bool {
        false
    }

    /// A style's name is words: Space types a space (docs/adr/0183 §4).
    fn takes_words(&self) -> bool {
        self.asking == Some(Asking::Style)
    }

    fn cursor(&self) -> Cursor {
        Cursor::Pick
    }

    fn pointer_move(&mut self, _p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if self.asking.is_some() {
            return;
        }
        self.pick(p.raw, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        if self.asking.is_some() {
            self.answer(text, cx);
        } else if self.option(&upper_tr(trim_white(text)), cx).is_none() {
            return false;
        }
        self.see(cx);
        true
    }

    fn option_choices(&self, key: &str) -> Vec<OptionChoice> {
        match (key, &self.seen) {
            ("Y", Some((m, ..))) => SIDES
                .iter()
                .map(|&(side, name)| OptionChoice {
                    label: name.to_owned(),
                    typed: name.to_owned(),
                    icon: None,
                    preview: None,
                    checked: side == m.station_text,
                    command: None,
                })
                .collect(),
            ("S", Some((_, _, style, ..))) if style.shown => {
                style.choices(styles::TEXT_STYLES_ENTRY, styles::TEXT_STYLES)
            }
            _ => Vec::new(),
        }
    }

    fn choose_option(&mut self, key: &str, typed: &str, cx: &mut Context<'_>) -> bool {
        let taken = match key {
            "Y" => match SIDES.iter().find(|(_, name)| *name == typed.trim()) {
                Some(&(side, _)) => {
                    cx.memory.station_text = side;
                    true
                }
                None => false,
            },
            "S" if styles::shown(cx.doc.settings()) => {
                if styles::take_text(typed, cx) {
                    self.asking = None;
                }
                true
            }
            _ => false,
        };
        self.see(cx);
        taken
    }

    /// Enter: a value being asked ends (Nokta's empty one is no point);
    /// with a route, the plan is written; with none, the tool leaves.
    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        if let Some(what) = self.asking.take() {
            if what == Asking::Point {
                cx.memory.station_point = None;
            }
            self.see(cx);
            return Flow::Stay;
        }
        if self.route.is_none() {
            return Flow::Exit;
        }
        self.write(cx);
        self.see(cx);
        Flow::Stay
    }

    /// Esc: a value being asked, then the route, go first.
    fn cancel(&mut self, cx: &mut Context<'_>) -> bool {
        if self.asking.take().is_some() {
            return true;
        }
        if self.route.is_some() {
            self.drop_route();
            self.seen = None;
            self.see(cx);
            return true;
        }
        false
    }

    /// Ctrl+Z: the route goes; with none the drawing is undone.
    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        if self.asking.take().is_some() {
            return true;
        }
        if self.route.is_some() {
            self.drop_route();
            self.seen = None;
            self.see(cx);
            return true;
        }
        false
    }

    fn preview(&self, _format: &Format) -> Preview {
        let Some(Ok(plan)) = &self.plan else {
            return Preview::default();
        };
        let mut out = Preview::default();
        let faint = |a: Vec2, b: Vec2| Stroke::solid(vec![a, b], false).tone(Tone::Snap);
        for t in plan.ticks.iter().take(MAX_GHOSTS) {
            out.strokes.push(faint(t.a, t.b));
        }
        for s in plan.sections.iter().take(MAX_GHOSTS) {
            out.strokes
                .push(Stroke::dashed(vec![s.a, s.b], false, [4.0, 3.0]).tone(Tone::Snap));
        }
        for p in plan.points.iter().take(MAX_GHOSTS) {
            out.markers.push(Marker {
                at: p.p,
                shape: MarkerShape::Ring(3.0),
                tone: Tone::Snap,
            });
        }
        out.texts = plan
            .texts
            .iter()
            .take(MAX_GHOSTS)
            .map(|t| TextGhost {
                p: t.p,
                text: t.text.clone(),
                height: self.height,
                rotation: t.rotation,
                align: t.align,
                mask: false,
                face: self.face.clone(),
                width_factor: self.width_factor,
            })
            .collect();
        out
    }
}
