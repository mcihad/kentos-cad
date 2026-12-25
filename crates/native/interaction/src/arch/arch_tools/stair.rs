//! Merdiven ve Rampa: the stair and ramp tools (arch_tools.rs re-exports it).

use super::*;

// ── Merdiven ve Rampa ──────────────────────────────────────────────────────────────────────────────────────────

/// Merdiven or Rampa: a walking line of two to four points and its values. A stair is drawn from its height
/// (docs/adr/0704): its risers as many as keep each under the highest riser unless given, its last flight ending at
/// its last riser, its cut line at the plan's cut height; the preview is the command's plan, risers and all.
#[derive(Clone, Debug)]
pub struct FlightTool {
    pub(super) ramp: bool,
    /// Döner merdiven (docs/adr/0709): its points its centre and its walking line's start; the pointer's way round the
    /// centre turns it. `spiral`: started as Döner merdiven (its own tool).
    pub(super) curved: bool,
    pub(super) spiral: bool,
    /// The turn the pointer has gone round the centre from the start (counter-clockwise positive) and its last angle.
    pub(super) turned: f64,
    pub(super) seen_at: Option<f64>,
    /// The planned curved stair: its walking line's radius and turn.
    pub(super) arc_design: Option<(f64, f64)>,
    pub(super) width: f64,
    /// A stair's whole rise, its highest riser, its risers (0: from the height), its tread, its cut height.
    pub(super) height: f64,
    /// The rise was typed (Y): Etkin kat's height is no longer followed (docs/adr/0713's 27 October addendum).
    pub(super) height_typed: bool,
    /// Etkin kat's floor-to-floor height, as last seen: the stair's rise until one is typed.
    pub(super) level_height: Option<f64>,
    pub(super) max_riser: f64,
    pub(super) risers: u32,
    pub(super) tread: f64,
    pub(super) cut: Option<f64>,
    /// Whether Kesme yüksekliği was given (K): else the tool takes the project's plan cut height (docs/adr/8012).
    pub(super) cut_given: bool,
    pub(super) numbering: bool,
    /// The last flight ends at the last riser, a ramp's where its slope says (else where it was clicked).
    pub(super) fit: bool,
    /// The sides with a railing (docs/adr/0705 §2).
    pub(super) railings: Option<Railings>,
    /// A curved stair's centre post, its diameter (docs/adr/0724 §3).
    pub(super) post: Option<f64>,
    pub(super) landing: Option<f64>,
    /// Balansman (docs/adr/8045 §1): the treads balanced either side of each turn instead of a landing; none: landings.
    pub(super) winders: Option<u32>,
    /// The planned balanced stair's narrowest tread at its inner side (PAİY 31/2-c: at least 0.10 m).
    pub(super) narrow: Option<f64>,
    /// En uzun kol: a landing wherever a sloped run would be longer (docs/adr/0723 §1).
    pub(super) max_run: Option<f64>,
    /// A ramp's start (docs/adr/0723 §2): its own elevation typed, else Etkin kat's elevation plus `base_offset`.
    pub(super) ramp_base: Option<f64>,
    pub(super) base_offset: f64,
    /// Etkin kat's floor elevation, as last seen.
    pub(super) level_elevation: Option<f64>,
    pub(super) rise: f64,
    pub(super) slope: Option<f64>,
    pub(super) pts: Vec<Vec2>,
    pub(super) hover: Option<Vec2>,
    pub(super) ask: Option<Ask>,
    pub(super) drawn: Preview,
    pub(super) why: Option<String>,
    pub(super) notes: Vec<String>,
    /// The planned stair: its risers, a riser's height, its tread and its walking line's length.
    pub(super) design: Option<(u32, f64, f64, f64)>,
    /// The planned ramp: its slope (given or its rise over its sloped length), its sloped length, its levels.
    pub(super) ramp_design: Option<(f64, f64, f64, f64)>,
    /// Horizontal path specified by the user and signed adjustment of its final straight flight.
    pub(super) fitted_path: Option<(f64, f64)>,
}

/// A railing choice's words.
pub(super) fn railing_words(r: Railings) -> &'static str {
    r.words()
}

/// Korkuluk: none, left, right or both, as one walks up (docs/adr/0705 §2).
pub(super) fn railings_setting(on: Option<Railings>) -> Setting {
    Setting::choice(
        "O",
        "Korkuluk",
        crate::tool_settings::choices(
            &[
                ("none", "Yok"),
                ("left", "Sol"),
                ("right", "Sağ"),
                ("both", "İki yan"),
            ],
            on.map_or("none", Railings::as_str),
        ),
    )
}

/// The plan of a stair or ramp drawn as the preview: its pieces as strokes (dashed past a stair's cut), its numbers
/// as ghost texts.
pub(crate) fn flight_drawn(entities: &[Entity], scale: f64, out: &mut Preview) {
    for e in entities {
        for piece in arch::pieces(&shape(e), scale) {
            match &piece.shape {
                kentos_geometry_core::entity::Shape::Text {
                    p, text, height, ..
                } => out.texts.push(TextGhost {
                    p: *p,
                    text: text.clone(),
                    height: *height,
                    rotation: 0.0,
                    align: Some(kentos_geometry_core::text::TextAlign::MiddleCenter),
                    mask: false,
                    face: Default::default(),
                    width_factor: 1.0,
                }),
                other => {
                    let dash =
                        (piece.stroke.line_type.as_deref() == Some("dashed")).then_some([5.0, 4.0]);
                    out.strokes
                        .extend(Outline::of(other, dash, 1.5, Tone::Accent).strokes);
                }
            }
        }
    }
}

impl FlightTool {
    pub fn stair() -> Self {
        Self {
            ramp: false,
            curved: false,
            spiral: false,
            turned: 0.0,
            seen_at: None,
            arc_design: None,
            width: 1.2,
            height: 3.0,
            height_typed: false,
            level_height: None,
            max_riser: kentos_commands::DEFAULT_MAX_RISER,
            risers: 0,
            tread: 0.28,
            cut: Some(kentos_commands::PLAN_CUT_HEIGHT),
            cut_given: false,
            numbering: false,
            fit: true,
            railings: None,
            post: None,
            landing: None,
            winders: None,
            narrow: None,
            max_run: None,
            ramp_base: None,
            base_offset: 0.0,
            level_elevation: None,
            rise: 0.5,
            slope: None,
            pts: Vec::new(),
            hover: None,
            ask: None,
            drawn: Preview::default(),
            why: None,
            notes: Vec::new(),
            design: None,
            ramp_design: None,
            fitted_path: None,
        }
    }

    /// Rampa: 1.50 m wide, 0.50 m up at 6 % (KentOS's default, not a regulation's), its last flight ending where its
    /// slope says.
    pub fn ramp() -> Self {
        Self {
            ramp: true,
            width: 1.5,
            slope: Some(6.0),
            ..Self::stair()
        }
    }

    /// Döner merdiven (docs/adr/0709): 1.00 m wide, its walking line's radius where its start is clicked.
    pub fn curved_stair() -> Self {
        Self {
            curved: true,
            spiral: true,
            width: 1.0,
            ..Self::stair()
        }
    }

    /// A stair's rise: typed, else Etkin kat's height (docs/adr/0713's 27 October addendum), else its default.
    pub(super) fn stair_height(&self) -> f64 {
        self.followed_height().unwrap_or(self.height)
    }

    /// Etkin kat's height while the stair follows it.
    pub(super) fn followed_height(&self) -> Option<f64> {
        if self.height_typed {
            None
        } else {
            self.level_height
        }
    }

    /// Sees Etkin kat's height (a positive, finite floor to floor) and its elevation.
    pub(super) fn see_level(&mut self, cx: &Context<'_>) {
        self.level_elevation = cx.level.and_then(|id| {
            cx.doc
                .settings()
                .arch
                .as_ref()?
                .levels
                .iter()
                .find(|l| l.id == id)
                .map(|l| l.elevation)
        });
        self.level_height = cx
            .level
            .and_then(|id| {
                cx.doc
                    .settings()
                    .arch
                    .as_ref()?
                    .levels
                    .iter()
                    .find(|l| l.id == id)?
                    .height
            })
            .filter(|h| h.is_finite() && *h > 0.0 && *h <= 100.0);
    }

    /// The stair's rise in the settings: Etkin kat's, said so.
    pub(super) fn height_words(&self, f: &Format) -> String {
        match self.followed_height() {
            Some(h) => format!("{} · katın", f.length(h)),
            None => f.length(self.height),
        }
    }

    /// A ramp's start in the settings and the prompt: its own, else its level's plus its offset, said so.
    pub(super) fn base_words(&self, f: &Format) -> String {
        match (self.ramp_base, self.level_elevation) {
            (Some(b), _) => f.length(b),
            (None, Some(e)) if self.base_offset == 0.0 => format!("{} · katın", f.length(e)),
            (None, Some(e)) => format!(
                "{} · katın {}{}",
                f.length(e + self.base_offset),
                if self.base_offset < 0.0 { "−" } else { "+" },
                f.length(self.base_offset.abs())
            ),
            (None, None) => f.length(self.base_offset),
        }
    }

    /// A ramp's start on the prompt: its own, else Kat and its offset.
    pub(super) fn base_option(&self) -> String {
        match (self.ramp_base, self.level_elevation) {
            (Some(b), _) => b.to_string(),
            (None, Some(_)) if self.base_offset == 0.0 => "Kat".into(),
            (None, Some(_)) if self.base_offset < 0.0 => format!("Kat−{}", -self.base_offset),
            (None, Some(_)) => format!("Kat+{}", self.base_offset),
            (None, None) => self.base_offset.to_string(),
        }
    }

    /// A ramp's start as the command takes it (docs/adr/0723 §2): its own base, else bound to Etkin kat.
    pub(super) fn ramp_start(&self, cx: &Context<'_>) -> (Option<f64>, Option<f64>) {
        match (self.ramp_base, cx.level) {
            (Some(b), _) => (Some(b), None),
            (None, Some(_)) => (None, Some(self.base_offset)),
            (None, None) => ((self.base_offset != 0.0).then_some(self.base_offset), None),
        }
    }

    pub(super) fn name(&self) -> &'static str {
        match (self.ramp, self.curved) {
            (true, _) => "Rampa",
            (false, true) => "Döner merdiven",
            (false, false) => "Merdiven",
        }
    }

    /// Whether the clicks draw a curved stair.
    pub(super) fn spiralling(&self) -> bool {
        self.curved && !self.ramp
    }

    /// The angle of `p` round the clicked centre.
    pub(super) fn angle_of(&self, p: Vec2) -> Option<f64> {
        let c = *self.pts.first()?;
        let (dx, dy) = (p.x - c.x, p.y - c.y);
        (dx != 0.0 || dy != 0.0).then(|| kentos_num::atan2(dy, dx))
    }

    /// Follows the pointer round the centre (docs/adr/0709): its turn grows by each move's own, so that going on round
    /// past a half turn keeps its way; less than a whole turn.
    pub(super) fn follow(&mut self, p: Vec2) {
        if !self.spiralling() || self.pts.len() != 2 {
            return;
        }
        let Some(a) = self.angle_of(p) else { return };
        if let Some(last) = self.seen_at.or_else(|| self.angle_of(self.pts[1])) {
            let tau = std::f64::consts::TAU;
            let d = (a - last + std::f64::consts::PI).rem_euclid(tau) - std::f64::consts::PI;
            self.turned = (self.turned + d).clamp(-(tau - 1e-6), tau - 1e-6);
        }
        self.seen_at = Some(a);
    }

    /// A curved stair's walking line and its bulges: from its start round its centre by the pointer's turn; with Son
    /// kol rıhtlara göre a quarter turn its way (the command ends it at its last riser). None before the start or with
    /// no turn yet.
    pub(super) fn arc_line(&self) -> Option<(Vec<Vec2>, Vec<f64>)> {
        let [c, a] = self.pts[..] else { return None };
        if self.turned.abs() < 1e-6 {
            return None;
        }
        let sweep = if self.fit {
            std::f64::consts::FRAC_PI_2.copysign(self.turned)
        } else {
            self.turned
        };
        let r = kentos_num::hypot(a.x - c.x, a.y - c.y);
        let t = kentos_num::atan2(a.y - c.y, a.x - c.x) + sweep;
        Some((
            vec![a, Vec2::new(c.x + r * t.cos(), c.y + r * t.sin())],
            vec![(sweep / 4.0).tan(), 0.0],
        ))
    }

    /// Writes the curved stair the pointer has turned; says so when it has not turned yet.
    pub(super) fn write_arc(&mut self, cx: &mut Context<'_>) {
        match self.arc_line() {
            Some((pts, bulges)) => {
                if self.write_run(&pts, Some(bulges), cx) {
                    self.pts.clear();
                    self.turned = 0.0;
                    self.seen_at = None;
                }
            }
            None => cx.say(
                Level::Warn,
                "Döner merdivenin yönü yok: imleci merkezin çevresinde merdivenin döneceği yana götürün ya da dönüşü derece yazın.",
            ),
        }
    }

    pub(super) fn line(&self, with_hover: bool) -> Vec<Vec2> {
        let mut pts = self.pts.clone();
        // The pointer still on the point just given is no next point (UR-018): the preview is the path given so far,
        // not a turn of no length the path check would call an error.
        if with_hover
            && let Some(h) = self.hover
            && pts
                .last()
                .is_none_or(|l| kentos_num::hypot(l.x - h.x, l.y - h.y) > 1e-6)
        {
            if pts.len() == kentos_commands::MAX_FLIGHT_POINTS {
                pts.pop();
            }
            pts.push(h);
        }
        pts
    }

    /// A stair's or a ramp's layer kind (docs/adr/8008).
    pub(super) fn layer_kind(&self) -> crate::arch_layer::Kind {
        if self.ramp {
            crate::arch_layer::Kind::Ramp
        } else {
            crate::arch_layer::Kind::Stair
        }
    }

    /// Writes the walking line `pts` on its layer, opened with it when missing (docs/adr/8008): written when the
    /// drawing changed.
    pub(super) fn write_run(
        &self,
        pts: &[Vec2],
        bulges: Option<Vec<f64>>,
        cx: &mut Context<'_>,
    ) -> bool {
        crate::arch_layer::writing(&self.layer_kind(), cx, |_, cx| {
            let generation = cx.doc.generation();
            self.run(pts, bulges, cx, true);
            cx.doc.generation() != generation
        })
    }

    /// The plan or the write for the walking line `pts`.
    pub(super) fn run(
        &self,
        pts: &[Vec2],
        bulges: Option<Vec<f64>>,
        cx: &mut Context<'_>,
        write: bool,
    ) -> (Vec<Entity>, Option<String>, Vec<String>) {
        // The stair's or ramp's layer (docs/adr/8008).
        let layer_id = crate::arch_layer::planned(&self.layer_kind(), cx);
        let color = cx.draft.color_text();
        let line_weight = cx.draft.line_weight;
        if self.ramp {
            let (base, base_offset) = self.ramp_start(cx);
            let input = RampsCreate {
                layer_id,
                ramps: vec![NewRamp {
                    base,
                    base_offset,
                    pts: points::wire_all(pts),
                    width: self.width,
                    rise: self.rise,
                    slope: self.slope,
                    landing: self.landing,
                    max_run: self.max_run,
                    fit: self.fit.then_some(true),
                    railings: self.railings,
                    // Etkin kat (docs/adr/0713).
                    arch: cx.new_arch(),
                    ..NewRamp::default()
                }],
                color,
                line_weight,
                expected_revision: None,
            };
            if write {
                let result = ramps_create::execute(&mut ExecutionContext::new(cx.doc), input);
                if points::written(result, cx).is_some() {
                    cx.say(
                        Level::Success,
                        if self.fit {
                            "Rampa çizildi; son kol eğime göre bitti."
                        } else {
                            "Rampa çizildi."
                        },
                    );
                }
                return (Vec::new(), None, Vec::new());
            }
            planned(ramps_create::plan_in(cx.doc, &input), |p| p.ramps)
        } else {
            let balanced = self
                .winders
                .filter(|_| !self.spiralling() && pts.len() >= 3);
            let input = StairsCreate {
                layer_id,
                stairs: vec![NewStair {
                    pts: points::wire_all(pts),
                    bulges,
                    width: self.width,
                    risers: self.risers,
                    tread: self.tread,
                    // Following Etkin kat's height: bound to it, its rise follows the level (docs/adr/0724 §1).
                    height: self
                        .followed_height()
                        .is_none()
                        .then(|| self.stair_height()),
                    height_from_level: self.followed_height().is_some().then_some(true),
                    max_riser: Some(self.max_riser),
                    cut_height: self.cut,
                    fit: self.fit.then_some(true),
                    // Balanced turns take the landings' place (docs/adr/8045 §1); a straight stair has no turn.
                    landing: self.landing.filter(|_| balanced.is_none()),
                    winders: balanced,
                    numbering: self.numbering.then_some(true),
                    railings: self.railings,
                    post: self.post.filter(|_| self.spiralling()),
                    // Etkin kat (docs/adr/0713).
                    arch: cx.new_arch(),
                    ..NewStair::default()
                }],
                color,
                line_weight,
                expected_revision: None,
            };
            if write {
                let result = stairs_create::execute(&mut ExecutionContext::new(cx.doc), input);
                if points::written(result, cx).is_some() {
                    cx.say(
                        Level::Success,
                        match (self.spiralling(), self.fit) {
                            (true, true) => "Döner merdiven çizildi; yay son rıhtta bitti.",
                            (true, false) => "Döner merdiven çizildi.",
                            (false, true) => "Merdiven çizildi; son kol son rıhtta bitti.",
                            (false, false) => "Merdiven çizildi.",
                        },
                    );
                }
                return (Vec::new(), None, Vec::new());
            }
            planned(stairs_create::plan_in(cx.doc, &input), |p| p.stairs)
        }
    }

    pub(super) fn see(&mut self, cx: &mut Context<'_>) {
        self.see_level(cx);
        self.drawn = Preview::default();
        self.why = None;
        self.notes.clear();
        self.design = None;
        self.ramp_design = None;
        self.fitted_path = None;
        self.arc_design = None;
        self.narrow = None;
        let (pts, bulges) = if self.spiralling() {
            match self.arc_line() {
                Some((pts, bulges)) => (pts, Some(bulges)),
                None => {
                    self.circles();
                    return;
                }
            }
        } else {
            (self.line(true), None)
        };
        if pts.len() < 2 {
            return;
        }
        let (made, why, notes) = self.run(&pts, bulges, cx, false);
        flight_drawn(&made, cx.doc.settings().plot_scale, &mut self.drawn);
        if self.fit
            && !self.spiralling()
            && let Some(entity) = made.first()
        {
            self.mark_fitted_end(&pts, entity);
        }
        self.arc_design = made.iter().find_map(|e| match e {
            Entity::Stair(s) => {
                let [a, b] = s.stair.pts[..] else { return None };
                kentos_geometry_core::geom::bulge::bulge_arc(
                    kentos_geometry_core::vec2::Vec2::new(a.x, a.y),
                    kentos_geometry_core::vec2::Vec2::new(b.x, b.y),
                    s.stair.bulge(),
                )
                .map(|arc| (arc.r, arc.sweep))
            }
            _ => None,
        });
        self.design = made.iter().find_map(|e| match e {
            Entity::Stair(s) => {
                let walk: Vec<kentos_geometry_core::vec2::Vec2> = s
                    .stair
                    .pts
                    .iter()
                    .map(|p| kentos_geometry_core::vec2::Vec2::new(p.x, p.y))
                    .collect();
                Some((
                    s.stair.risers,
                    s.stair.riser_height,
                    s.stair.tread,
                    arch::Walk::curved(&walk, s.stair.bulge()).length(),
                ))
            }
            _ => None,
        });
        self.narrow = made.iter().find_map(|e| match e {
            Entity::Stair(s) if s.stair.winders.is_some() => {
                let kentos_geometry_core::entity::Shape::Stair { pts, stair } = shape(e) else {
                    return None;
                };
                arch::winder_treads(&pts, &stair)
                    .iter()
                    .map(|(_, inner, _)| *inner)
                    .reduce(f64::min)
            }
            _ => None,
        });
        self.ramp_design = made.iter().find_map(|e| match e {
            Entity::Ramp(r) => {
                let shape = shape(e);
                let kentos_geometry_core::entity::Shape::Ramp { pts, ramp } = &shape else {
                    return None;
                };
                let run = arch::ramp_run(&arch::Walk::of(pts), ramp);
                let slope = r.ramp.slope.unwrap_or(if run > 0.0 {
                    r.ramp.rise / run * 100.0
                } else {
                    0.0
                });
                let base = r.ramp.base.unwrap_or(0.0);
                Some((slope, run, base, base + r.ramp.rise))
            }
            _ => None,
        });
        self.why = why;
        self.notes = notes;
    }

    pub(super) fn mark_fitted_end(&mut self, path: &[Vec2], entity: &Entity) {
        let end = match entity {
            Entity::Stair(s) => s.stair.pts.last(),
            Entity::Ramp(r) => r.ramp.pts.last(),
            _ => None,
        };
        let ([.., turn, entered], Some(end)) = (path, end) else {
            return;
        };
        let fitted = Vec2::new(end.x, end.y);
        let delta = kentos_num::hypot(fitted.x - turn.x, fitted.y - turn.y)
            - kentos_num::hypot(entered.x - turn.x, entered.y - turn.y);
        if delta.abs() <= 1e-6 {
            return;
        }
        self.fitted_path = Some((arch::Walk::of(path).length(), delta));
        self.drawn.markers.extend([
            Marker {
                at: *entered,
                shape: MarkerShape::Ring(5.0),
                tone: Tone::Accent,
            },
            Marker {
                at: fitted,
                shape: MarkerShape::Square(3.0),
                tone: Tone::Snap,
            },
        ]);
        self.drawn.labels.push(Label {
            at: fitted,
            text: "Bitiş".into(),
            offset: [8.0, -14.0],
            tone: Tone::Snap,
        });
    }

    /// Before a curved stair turns: its walking line's circle through the pointer (or its start) and its sides' circles
    /// half its width in and out, dashed.
    pub(super) fn circles(&mut self) {
        let Some(&c) = self.pts.first() else { return };
        let Some(at) = self.pts.get(1).copied().or(self.hover) else {
            return;
        };
        let r = kentos_num::hypot(at.x - c.x, at.y - c.y);
        if r <= 0.0 {
            return;
        }
        for (radius, dash) in [
            (r, None),
            (r - self.width / 2.0, Some([5.0, 4.0])),
            (r + self.width / 2.0, Some([5.0, 4.0])),
        ] {
            if radius > 0.0 {
                let circle = kentos_geometry_core::entity::Shape::Circle {
                    c: kentos_geometry_core::vec2::Vec2::new(c.x, c.y),
                    r: radius,
                    z: None,
                };
                self.drawn
                    .strokes
                    .extend(Outline::of(&circle, dash, 1.5, Tone::Accent).strokes);
            }
        }
    }

    /// The planned stair in words: its risers and their height, its tread, the step rule, its walking line; a ramp's
    /// slope, sloped length and levels.
    pub(super) fn design_words(&self, f: &Format) -> Vec<String> {
        let end_note = self.fitted_path.map(|(entered, delta)| {
            format!(
                "Girilen hat {} · bitiş {} {}",
                f.length(entered),
                f.length(delta.abs()),
                if delta > 0.0 { "ileride" } else { "geride" }
            )
        });
        if let Some((slope, run, from, to)) = self.ramp_design {
            let mut words = vec![
                format!(
                    "Eğim %{} · eğimli kolların yatay boyu {}",
                    crate::fixed(slope, 2),
                    f.length(run)
                ),
                format!("Kot {} → {}", arch::level_text(from), arch::level_text(to)),
            ];
            words.extend(end_note);
            return words;
        }
        let Some((risers, riser, tread, run)) = self.design else {
            return Vec::new();
        };
        let mut out = vec![
            format!(
                "{risers} rıht × {}, basamak {}",
                f.length(riser),
                f.length(tread)
            ),
            format!(
                "2R+G {} · yürüme çizgisi {}",
                f.length(2.0 * riser + tread),
                f.length(run)
            ),
        ];
        out.extend(end_note);
        // A curved stair's tread is measured on its walking line; on its inner side it is shorter (docs/adr/0709).
        if let Some((r, sweep)) = self.arc_design {
            // Going up a counter-clockwise stair one turns left.
            out.push(format!(
                "yarıçap {} · {}° {} döner",
                f.length(r),
                crate::fixed(sweep.abs().to_degrees(), 0),
                if sweep < 0.0 { "sağa" } else { "sola" },
            ));
            out.push(format!(
                "iç kenarda basamak {}",
                f.length(tread * (r - self.width / 2.0) / r)
            ));
        }
        // A balanced stair's narrowest tread at its inner side (PAİY 31/2-c: at least 0.10 m; docs/adr/8045 §1).
        if let Some(narrow) = self.narrow {
            out.push(if narrow < 0.10 - 1e-9 {
                format!(
                    "en dar iç basamak {}: PAİY 31/2-c'nin 0,10 m'sinden dar; balansman basamağını artırın",
                    f.length(narrow)
                )
            } else {
                format!("en dar iç basamak {} (PAİY 31/2-c: en az 0,10 m)", f.length(narrow))
            });
        }
        out
    }

    /// Applies one setting's value: the stair's or the ramp's own; false when it does not read.
    pub(super) fn apply(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        let words = upper_tr(trim_white(value));
        let length =
            |cx: &mut Context<'_>| cx.typed_length(value).filter(|v| v.is_finite() && *v > 0.0);
        match key {
            // Genişlik is E in every Mimari tool (docs/adr/8003); G is Geri.
            "E" => length(cx).map(|v| self.width = v).is_some(),
            "H" if words.is_empty() || words.starts_with("GEN") => {
                self.landing = None;
                true
            }
            "H" => length(cx).map(|v| self.landing = Some(v)).is_some(),
            // Balansman (docs/adr/8045 §1): empty or "yok" a landing at each turn, a whole count the treads balanced
            // either side of it.
            "A" if !self.ramp && (words.is_empty() || words.starts_with("YOK")) => {
                self.winders = None;
                true
            }
            "A" if !self.ramp => match trim_white(value).parse::<u32>() {
                Ok(n) if n >= 1 => {
                    self.winders = Some(n);
                    true
                }
                _ => false,
            },
            "L" if self.ramp && (words.is_empty() || words.starts_with("YOK")) => {
                self.max_run = None;
                true
            }
            "L" if self.ramp => length(cx).map(|v| self.max_run = Some(v)).is_some(),
            // Empty or Kat: Etkin kat's elevation; Kat+0.15: over it; a number: its own (docs/adr/0723 §2).
            "Z" if self.ramp && (words.is_empty() || words.starts_with("KAT")) => {
                let rest = trim_white(value).get(3..).unwrap_or("").trim();
                let rest = rest.strip_prefix('+').unwrap_or(rest).trim();
                let offset = if rest.is_empty() {
                    Some(0.0)
                } else {
                    cx.typed_length(rest).filter(|v| v.is_finite())
                };
                offset
                    .map(|o| {
                        self.ramp_base = None;
                        self.base_offset = o;
                    })
                    .is_some()
            }
            "Z" if self.ramp => cx
                .typed_length(value)
                .filter(|v| v.is_finite())
                .map(|v| self.ramp_base = Some(v))
                .is_some(),
            "Y" if self.ramp => cx
                .typed_length(value)
                .filter(|v| v.is_finite())
                .map(|v| self.rise = v)
                .is_some(),
            "M" if self.ramp && (words.is_empty() || words.starts_with("HES")) => {
                self.slope = None;
                true
            }
            "M" if self.ramp => parse_number(value)
                .filter(|v| *v > 0.0)
                .map(|v| self.slope = Some(v))
                .is_some(),
            // Empty or Kat: Etkin kat's height again (docs/adr/0713's 27 October addendum).
            "Y" if words.is_empty() || words.contains("KAT") => {
                self.height_typed = false;
                true
            }
            "Y" => length(cx)
                .map(|v| {
                    self.height = v;
                    self.height_typed = true;
                })
                .is_some(),
            "R" => length(cx).map(|v| self.max_riser = v).is_some(),
            "S" if words.is_empty() || words.starts_with("HES") => {
                self.risers = 0;
                true
            }
            "S" => parse_number(value)
                .filter(|v| {
                    *v >= 0.0 && *v <= f64::from(kentos_commands::MAX_RISERS) && v.fract() == 0.0
                })
                .map(|v| self.risers = v as u32)
                .is_some(),
            "D" => length(cx).map(|v| self.tread = v).is_some(),
            "K" if words.is_empty() || words == "YOK" || parse_number(value) == Some(0.0) => {
                self.cut = None;
                self.cut_given = true;
                true
            }
            "K" => length(cx)
                .map(|v| {
                    self.cut = Some(v);
                    self.cut_given = true;
                })
                .is_some(),
            // Merkez direği (docs/adr/0724 §3): empty, Yok or 0 none.
            "M" if !self.ramp
                && (words.is_empty() || words == "YOK" || parse_number(value) == Some(0.0)) =>
            {
                self.post = None;
                true
            }
            "M" if !self.ramp => length(cx).map(|v| self.post = Some(v)).is_some(),
            "O" => match words.as_str() {
                "" | "NONE" | "YOK" => {
                    self.railings = None;
                    true
                }
                "LEFT" | "SOL" => {
                    self.railings = Some(Railings::Left);
                    true
                }
                // The settings pane sends `right`, which Turkish capitals make RİGHT.
                "RIGHT" | "RİGHT" | "SAĞ" => {
                    self.railings = Some(Railings::Right);
                    true
                }
                w if w == "BOTH" || w.starts_with("İKİ") => {
                    self.railings = Some(Railings::Both);
                    true
                }
                _ => false,
            },
            "B" if !self.ramp => {
                let curved = match words.as_str() {
                    w if w == "CURVED" || w.starts_with("DÖNER") => true,
                    w if w == "STRAIGHT"
                        || w == "STRAİGHT"
                        || w.starts_with("DÜZ")
                        || w.starts_with("YOL") =>
                    {
                        false
                    }
                    _ => return false,
                };
                self.shape(curved);
                true
            }
            "U" => match words.as_str() {
                // The settings pane's `fit` and `clicked` in Turkish capitals are FİT and CLİCKED.
                w if w == "FIT"
                    || w == "FİT"
                    || w.starts_with("RIHT")
                    || w.starts_with("EĞİM")
                    || w.starts_with("YAY") =>
                {
                    self.fit = true;
                    true
                }
                w if w == "CLICKED" || w == "CLİCKED" || w.starts_with("TIKLA") => {
                    self.fit = false;
                    true
                }
                _ => false,
            },
            "N" => match words.as_str() {
                "YES" | "AÇIK" | "EVET" => {
                    self.numbering = true;
                    true
                }
                "NO" | "KAPALI" | "HAYIR" => {
                    self.numbering = false;
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }
}

impl FlightTool {
    /// Why a setting's value did not go in, the setting's own rule only (a ramp's Eğim never hears of risers), and
    /// that the value before stays.
    pub(super) fn refusal(&self, key: &str) -> String {
        let rule = match (key, self.ramp) {
            ("M", true) => {
                return format!(
                    "Değer uygulanmadı: Eğim (%) sıfırdan büyük bir yüzde olmalı (ör. 6); boş ya da Hesaplanır yükseklik farkından hesaplar. Eğim {} kaldı.",
                    self.slope
                        .map_or_else(|| "hesaplanır".into(), |v| format!("%{v}"))
                );
            }
            ("E", _) => "Genişlik sıfırdan büyük bir uzunluk olmalı".into(),
            ("H", _) => {
                "Sahanlık sıfırdan büyük bir uzunluk olmalı; boş ya da Genel genişliği alır".into()
            }
            ("A", false) => {
                "Balansman 1 ya da daha büyük bir tam sayı olmalı; Yok her dönüşte sahanlık koyar"
                    .into()
            }
            ("L", true) => "En uzun kol sıfırdan büyük bir uzunluk olmalı; Yok kolu bölmez".into(),
            ("Z", true) => "Başlangıç kotu bir sayı ya da Kat, Kat+0.15 gibi olmalı".into(),
            ("Y", true) => "Yükseklik farkı bir sayı olmalı".into(),
            ("Y", false) => {
                "Yükseklik sıfırdan büyük bir uzunluk olmalı; boş ya da Kat etkin katınkini alır"
                    .into()
            }
            ("R", _) => "En fazla rıht sıfırdan büyük bir uzunluk olmalı".into(),
            ("S", _) => format!(
                "Rıht sayısı 0 (hesaplanır) ile {} arası bir tam sayı olmalı",
                kentos_commands::MAX_RISERS
            ),
            ("D", _) => "Basamak sıfırdan büyük bir uzunluk olmalı".into(),
            ("K", _) => {
                "Kesme yüksekliği sıfırdan büyük bir uzunluk olmalı; 0 ya da Yok kesmeyi kapatır"
                    .into()
            }
            ("M", false) => {
                "Merkez direği sıfırdan büyük bir uzunluk olmalı; 0 ya da Yok direksiz bırakır"
                    .into()
            }
            ("O", _) => "Korkuluk Yok, Sol, Sağ ya da İki yan olmalı".into(),
            ("B", _) => "Biçim Düz ya da Döner olmalı".into(),
            ("U", _) => "Son kol Eğime/Rıhtlara göre ya da Tıklanan yerde biter olmalı".into(),
            ("N", _) => "Basamak numaraları Açık ya da Kapalı olmalı".into(),
            _ => "Bu ayar bu araçta yok".into(),
        };
        format!("Değer uygulanmadı: {rule}; önceki değer korundu.")
    }

    /// Biçim: a curved or a straight stair; the points clicked so far go with the other shape's (they mean other things).
    pub(super) fn shape(&mut self, curved: bool) {
        if self.curved != curved {
            self.curved = curved;
            self.pts.clear();
            self.turned = 0.0;
            self.seen_at = None;
        }
    }
}

impl Tool for FlightTool {
    fn layer_kind(&self, _cx: &Context<'_>) -> Option<crate::arch_layer::Kind> {
        Some(FlightTool::layer_kind(self))
    }

    fn id(&self) -> &'static str {
        match (self.ramp, self.spiral) {
            (true, _) => RAMP_ID,
            (false, true) => SPIRAL_ID,
            (false, false) => STAIR_ID,
        }
    }

    fn label(&self) -> &'static str {
        self.name()
    }

    fn cursor(&self) -> Cursor {
        Cursor::Cross
    }

    fn snap_from(&self) -> Option<Vec2> {
        self.pts.last().copied()
    }

    fn point_count(&self) -> usize {
        self.pts.len()
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        // A stair's cut line where the project's plan is cut (docs/adr/8012), unless one was given.
        if !self.ramp && !self.cut_given {
            self.cut = Some(cx.doc.settings().plan_cut());
        }
        self.see_level(cx);
        Flow::Stay
    }

    /// The stair's height follows the new level's at once (docs/adr/0720 §4).
    fn level_changed(&mut self, cx: &mut Context<'_>) {
        self.see(cx);
    }

    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        if self.pts.pop().is_some() {
            self.turned = 0.0;
            self.seen_at = None;
            self.hover = self.pts.last().copied();
            self.see(cx);
            return true;
        }
        false
    }

    fn prompt(&self) -> Prompt {
        if let Some(ask) = self.ask {
            return Prompt::new(self.name(), ask_words(ask)).option("Geri", "G");
        }
        if self.spiralling() {
            let n = |v: f64| v.to_string();
            let step = match self.pts.len() {
                0 => "döner merdivenin merkezine tıklayın",
                1 => "yürüme çizgisinin başına tıklayın (merkeze uzaklığı yarıçap; çıkış buradan)",
                _ if self.fit => {
                    "imleci merdivenin döneceği yana götürüp tıklayın; yay son rıhtta biter"
                }
                _ => "yayın bitişine tıklayın ya da dönüşü derece yazın (eksi: saat yönünde)",
            };
            return Prompt::new(self.name(), step)
                .option_with("Biçim", "B", "Döner")
                .option_with(
                    "Yükseklik",
                    "Y",
                    self.followed_height()
                        .map_or_else(|| n(self.height), |h| format!("{} (katın)", n(h))),
                )
                .option_with("En fazla rıht", "R", n(self.max_riser))
                .option_with(
                    "Rıht sayısı",
                    "S",
                    if self.risers == 0 {
                        "Hesaplanır".into()
                    } else {
                        self.risers.to_string()
                    },
                )
                .option_with("Basamak", "D", n(self.tread))
                .option_with("Genişlik", "E", n(self.width))
                .option_with(
                    "Kesme yüksekliği",
                    "K",
                    self.cut.map_or_else(|| "Yok".into(), n),
                )
                .option_with(
                    "Merkez direği",
                    "M",
                    self.post.map_or_else(|| "Yok".into(), n),
                )
                .option_with(
                    "Basamak numaraları",
                    "N",
                    if self.numbering { "Açık" } else { "Kapalı" },
                )
                .option_with("Korkuluk", "O", self.railings.map_or("Yok", railing_words))
                .option_with(
                    "Yay boyu",
                    "U",
                    if self.fit {
                        "Rıhtlara göre"
                    } else {
                        "Tıklanan yerde"
                    },
                );
        }
        let n = |v: f64| v.to_string();
        if self.ramp {
            let step = match self.pts.len() {
                0 => "orta çizginin başına tıklayın",
                1 if self.fit => "çıkış yönüne ya da dönüşe tıklayın; son kol eğime göre biter",
                1 => "sonraki noktaya tıklayın",
                kentos_commands::MAX_FLIGHT_POINTS => {
                    "son noktayı değiştirin ya da ayarları düzeltip Enter ile bitirin"
                }
                _ => "sonraki noktaya tıklayın ya da Enter ile yazın",
            };
            return Prompt::new(self.name(), step)
                .option_with("Yükseklik farkı", "Y", n(self.rise))
                .option_with(
                    "Eğim",
                    "M",
                    self.slope
                        .map_or_else(|| "Hesaplanır".into(), |s| format!("%{s}")),
                )
                .option_with("Genişlik", "E", n(self.width))
                .option_with(
                    "Sahanlık",
                    "H",
                    self.landing.map_or_else(|| "Genişlik kadar".into(), n),
                )
                .option_with(
                    "En uzun kol",
                    "L",
                    self.max_run.map_or_else(|| "Yok".into(), n),
                )
                .option_with("Başlangıç kotu", "Z", self.base_option())
                .option_with("Korkuluk", "O", self.railings.map_or("Yok", railing_words))
                .option_with(
                    "Son kol",
                    "U",
                    if self.fit {
                        "Eğime göre"
                    } else {
                        "Tıklanan yerde"
                    },
                )
                .option("Bitir", "Enter");
        }
        let step = match self.pts.len() {
            0 => "yürüme çizgisinin başına tıklayın (çıkış buradan)",
            1 if self.fit => "çıkış yönüne ya da dönüşe tıklayın; son kol rıhtlara göre biter",
            1 => "çıkış yönüne ya da dönüşe tıklayın",
            kentos_commands::MAX_FLIGHT_POINTS => {
                "son noktayı değiştirin ya da ayarları düzeltip Enter ile bitirin"
            }
            _ => "dönüşe tıklayın ya da Enter ile bitirin",
        };
        Prompt::new(self.name(), step)
            .option_with("Biçim", "B", "Düz, L, U")
            .option_with(
                "Yükseklik",
                "Y",
                self.followed_height()
                    .map_or_else(|| n(self.height), |h| format!("{} (katın)", n(h))),
            )
            .option_with("En fazla rıht", "R", n(self.max_riser))
            .option_with(
                "Rıht sayısı",
                "S",
                if self.risers == 0 {
                    "Hesaplanır".into()
                } else {
                    self.risers.to_string()
                },
            )
            .option_with("Basamak", "D", n(self.tread))
            .option_with("Genişlik", "E", n(self.width))
            .option_with(
                "Sahanlık",
                "H",
                self.landing.map_or_else(|| "Genişlik kadar".into(), n),
            )
            .option_with("Balansman", "A", winders_words(self.winders))
            .option_with(
                "Kesme yüksekliği",
                "K",
                self.cut.map_or_else(|| "Yok".into(), n),
            )
            .option_with(
                "Basamak numaraları",
                "N",
                if self.numbering { "Açık" } else { "Kapalı" },
            )
            .option_with("Korkuluk", "O", self.railings.map_or("Yok", railing_words))
            .option_with(
                "Son kol",
                "U",
                if self.fit {
                    "Rıhtlara göre"
                } else {
                    "Tıklanan yerde"
                },
            )
            .option("Bitir", "Enter")
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.hover = Some(p.world);
        self.follow(p.world);
        self.see(cx);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.accept_point(p.world, cx);
    }

    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.see_level(cx);
        self.hover = Some(p);
        if self.pts.last() == Some(&p) && !(self.spiralling() && self.pts.len() == 2) {
            if self.spiralling() && self.pts.len() == 1 {
                cx.say(
                    Level::Warn,
                    "Yürüme çizgisinin başlangıcı merkezden farklı bir nokta olmalı.",
                );
            }
            return true;
        }
        if self.spiralling() {
            // Its centre, its start, then the end of its turn (docs/adr/0709).
            match self.pts.len() {
                0 | 1 => {
                    self.pts.push(p);
                    self.turned = 0.0;
                    self.seen_at = None;
                }
                _ => {
                    self.follow(p);
                    self.write_arc(cx);
                }
            }
            self.see(cx);
            return true;
        }
        if self.pts.len() == kentos_commands::MAX_FLIGHT_POINTS {
            self.pts.pop();
        }
        self.pts.push(p);
        if self.pts.len() == kentos_commands::MAX_FLIGHT_POINTS
            && self.write_run(&self.pts, None, cx)
        {
            self.pts.clear();
        }
        self.see(cx);
        true
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        let key = upper_tr(trim_white(text));
        if let Some(ask) = self.ask {
            if key == "G" {
                self.ask = None;
                return true;
            }
            let field = match ask {
                Ask::Width => "E",
                Ask::Landing => "H",
                Ask::RampRun => "L",
                Ask::RampBase => "Z",
                Ask::Rise | Ask::Height => "Y",
                Ask::Slope => "M",
                Ask::MaxRiser => "R",
                Ask::Risers => "S",
                Ask::Tread => "D",
                Ask::Cut => "K",
                Ask::Post => "M",
                Ask::Winders => "A",
                _ => "",
            };
            if !self.apply(field, text, cx) {
                cx.say(Level::Warn, self.refusal(field));
                return true;
            }
            self.ask = None;
            self.see(cx);
            return true;
        }
        self.ask = match key.as_str() {
            "E" => Some(Ask::Width),
            "H" => Some(Ask::Landing),
            "L" if self.ramp => Some(Ask::RampRun),
            "Z" if self.ramp => Some(Ask::RampBase),
            "Y" if self.ramp => Some(Ask::Rise),
            "M" if self.ramp => Some(Ask::Slope),
            "Y" => Some(Ask::Height),
            "R" if !self.ramp => Some(Ask::MaxRiser),
            "S" if !self.ramp => Some(Ask::Risers),
            "D" if !self.ramp => Some(Ask::Tread),
            "K" if !self.ramp => Some(Ask::Cut),
            "M" if self.spiralling() => Some(Ask::Post),
            "A" if !self.ramp && !self.curved => Some(Ask::Winders),
            "N" if !self.ramp => {
                self.numbering = !self.numbering;
                self.see(cx);
                return true;
            }
            "U" => {
                self.fit = !self.fit;
                self.see(cx);
                return true;
            }
            "B" if !self.ramp => {
                self.shape(!self.curved);
                self.see(cx);
                return true;
            }
            "O" => {
                self.railings = match self.railings {
                    None => Some(Railings::Left),
                    Some(Railings::Left) => Some(Railings::Right),
                    Some(Railings::Right) => Some(Railings::Both),
                    Some(Railings::Both) => None,
                };
                self.see(cx);
                return true;
            }
            _ => {
                // A curved stair's turn typed in the project's angle (docs/adr/0709): its way, and with Yay tıklanan
                // yerde its size.
                if self.spiralling()
                    && self.pts.len() == 2
                    && let Some(n) = parse_number(text)
                {
                    let tau = std::f64::consts::TAU;
                    self.turned = cx
                        .format()
                        .angle_from_typed(n)
                        .clamp(-(tau - 1e-6), tau - 1e-6);
                    self.write_arc(cx);
                    self.see(cx);
                    return true;
                }
                if let Some(p) = cx.typed_point(text, self.pts.last().copied(), self.hover) {
                    return self.accept_point(p, cx);
                }
                return false;
            }
        };
        true
    }

    fn settings(&self, f: &Format) -> Vec<Setting> {
        let landing = self
            .landing
            .map_or_else(|| "Genişlik kadar".into(), |v| f.length(v));
        if self.ramp {
            let mut rows = vec![
                Setting::text("Y", "Yükseklik farkı", f.length(self.rise)),
                Setting::text(
                    "M",
                    "Eğim (%)",
                    self.slope
                        .map_or_else(|| "Hesaplanır".into(), |s| s.to_string()),
                ),
                Setting::text("E", "Genişlik", f.length(self.width)),
                Setting::text("H", "Sahanlık", landing),
                Setting::text(
                    "L",
                    "En uzun kol",
                    self.max_run.map_or_else(|| "Yok".into(), |v| f.length(v)),
                ),
                Setting::text("Z", "Başlangıç kotu", self.base_words(f)),
                railings_setting(self.railings),
                Setting::choice(
                    "U",
                    "Son kol",
                    crate::tool_settings::choices(
                        &[
                            ("fit", "Eğime göre biter"),
                            ("clicked", "Tıklanan yerde biter"),
                        ],
                        if self.fit { "fit" } else { "clicked" },
                    ),
                ),
            ];
            let words = self.design_words(f);
            if !words.is_empty() {
                rows.push(Setting::hint("T", "Tasarım", words.join("; ")));
            }
            rows.push(Setting::hint(
                "P",
                "Profil",
                "Eğim KentOS'un öntanımlı değeridir; erişilebilirlik yönetmeliği denetimi değildir.",
            ));
            return rows;
        }
        let mut rows = vec![
            Setting::choice(
                "B",
                "Biçim",
                crate::tool_settings::choices(
                    &[("straight", "Düz, L ya da U"), ("curved", "Döner")],
                    if self.curved { "curved" } else { "straight" },
                ),
            ),
            Setting::text("Y", "Yükseklik", self.height_words(f)),
            Setting::text("R", "En fazla rıht", f.length(self.max_riser)),
            Setting::text(
                "S",
                "Rıht sayısı",
                if self.risers == 0 {
                    "Hesaplanır".into()
                } else {
                    self.risers.to_string()
                },
            ),
            Setting::text("D", "Basamak", f.length(self.tread)),
            Setting::text("E", "Genişlik", f.length(self.width)),
            Setting::text("H", "Sahanlık", landing),
            Setting::text("A", "Balansman", winders_words(self.winders)),
            Setting::text(
                "M",
                "Merkez direği",
                self.post.map_or_else(|| "Yok".into(), |v| f.length(v)),
            ),
            Setting::text(
                "K",
                "Kesme yüksekliği",
                self.cut.map_or_else(|| "Yok".into(), |v| f.length(v)),
            ),
            Setting::toggle("N", "Basamak numaraları", self.numbering),
            railings_setting(self.railings),
            Setting::choice(
                "U",
                if self.curved { "Yay boyu" } else { "Son kol" },
                crate::tool_settings::choices(
                    &[
                        ("fit", "Rıhtlara göre biter"),
                        ("clicked", "Tıklanan yerde biter"),
                    ],
                    if self.fit { "fit" } else { "clicked" },
                ),
            ),
        ];
        if self.curved {
            // A curved stair has no turns, so no landings and no balancing (docs/adr/0709, 8045 §1).
            rows.retain(|r| r.key != "H" && r.key != "A");
        } else {
            // A straight stair has no centre post (docs/adr/0724 §3).
            rows.retain(|r| r.key != "M");
        }
        let words = self.design_words(f);
        if !words.is_empty() {
            rows.push(Setting::hint("T", "Tasarım", words.join("; ")));
        }
        rows.push(Setting::hint(
            "P",
            "Profil",
            "En fazla rıht, basamak ve kesme KentOS'un öntanımlı değerleridir. Mimari denetim'in Merdiven profili İmar Yönetmeliği md. 31'in değerleriyle denetler; mevzuat onayı değildir.",
        ));
        rows
    }

    fn option_choices(&self, key: &str) -> Vec<OptionChoice> {
        self.settings(&Format::default())
            .into_iter()
            .find(|s| s.key == key)
            .map_or_else(Vec::new, |s| s.choices)
    }

    fn choose_option(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        self.configure(key, value, cx)
    }

    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        if self.apply(key, value, cx) {
            self.ask = None;
            self.see(cx);
            return true;
        }
        cx.say(Level::Warn, self.refusal(key));
        false
    }

    fn takes_words(&self) -> bool {
        self.ask.is_some()
    }

    fn cancel(&mut self, cx: &mut Context<'_>) -> bool {
        if self.ask.take().is_some() {
            return true;
        }
        if !self.pts.is_empty() {
            self.pts.clear();
            self.turned = 0.0;
            self.seen_at = None;
            self.see(cx);
            return true;
        }
        false
    }

    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        self.see_level(cx);
        if self.spiralling() {
            if self.pts.len() == 2 {
                self.write_arc(cx);
                self.see(cx);
                return Flow::Stay;
            }
            return Flow::Exit;
        }
        if self.pts.len() >= 2 {
            if self.write_run(&self.pts, None, cx) {
                self.pts.clear();
            } else {
                self.hover = self.pts.last().copied();
            }
            self.see(cx);
            return Flow::Stay;
        }
        Flow::Exit
    }

    fn preview(&self, format: &Format) -> Preview {
        let mut out = self.drawn.clone();
        out.path = if self.spiralling() {
            // The radius: the centre to the start, or to the pointer before the start.
            match (self.pts.first(), self.pts.get(1).copied().or(self.hover)) {
                (Some(&c), Some(a)) => vec![c, a],
                _ => Vec::new(),
            }
        } else {
            self.line(true)
        };
        out.tag = self.hover.map(|at| {
            let mut lines = vec![self.name().to_owned()];
            if let Some(why) = &self.why {
                lines.push(why.clone());
            } else {
                lines.extend(self.design_words(format));
                lines.extend(self.notes.iter().take(2).cloned());
            }
            Tag { at, lines }
        });
        out.tag_tone = if self.why.is_some() {
            Tone::Danger
        } else {
            Tone::Accent
        };
        out
    }
}
