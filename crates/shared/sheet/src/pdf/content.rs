//! A sheet's display list as a page's content stream: every primitive the
//! core draws as a vector (paths, rectangles, arcs as Bézier curves), text
//! in the embedded faces at the core's positions, pictures as images,
//! clips (turned ones too) and group opacity as the graphics state's alpha.
//!
//! The page's user space is the PDF's: points, y up. The core's paper is
//! micrometres, y down; `x` and `y` below turn one into the other.

use std::collections::BTreeMap;

use pdf_writer::types::{LineCapStyle, LineJoinStyle, TextRenderingMode};
use pdf_writer::{Content, Name, Ref, Str, TextStr};

use super::fonts::Fonts;
use crate::display::{ArcSeg, ClipPrim, ImagePrim, Seg, TextPrim};
use crate::style::{LineCap, LineJoin, Stroke};
use crate::units::{Mdeg, RectUm, Um, corners};

/// Points per micrometre.
pub(super) const PT: f64 = 72.0 / 25_400.0;

/// A colour of the core (`#rgb`, `#rrggbb`, `#rrggbbaa`): RGB and alpha, 0–1; none for anything
/// else (“none”).
pub(super) fn color(s: &str) -> Option<([f32; 3], f32)> {
    let h = s.strip_prefix('#')?;
    let byte = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    let (rgb, a) = match h.len() {
        3 => {
            let d = |i: usize| {
                u8::from_str_radix(h.get(i..i + 1)?, 16)
                    .ok()
                    .map(|v| v * 17)
            };
            ([d(0)?, d(1)?, d(2)?], 255)
        }
        6 => ([byte(0)?, byte(2)?, byte(4)?], 255),
        8 => ([byte(0)?, byte(2)?, byte(4)?], byte(6)?),
        _ => return None,
    };
    Some((rgb.map(|v| f32::from(v) / 255.0), f32::from(a) / 255.0))
}

/// The page being written: its content and the resources it names.
pub(super) struct Page<'a> {
    pub c: Content,
    /// The page's height, points.
    h: f64,
    pub fonts: &'a Fonts,
    pub used_fonts: BTreeMap<String, Ref>,
    pub xobjects: BTreeMap<String, Ref>,
    /// Graphics states by name: fill and stroke alpha.
    pub gstates: BTreeMap<String, (f32, f32)>,
    /// Optional content groups by name.
    pub properties: BTreeMap<String, Ref>,
    /// The groups' opacity in force.
    alpha: f32,
    /// The graphics state's alpha as last set, saved with `q`.
    set: (f32, f32),
    saved: Vec<(f32, f32, f32)>,
    /// The colours and line style in force, saved with `q`: a path drawn as the one before it writes none of them
    /// again (a viewport's thousands of parcels share one pen).
    pen: Pen,
    pens: Vec<Pen>,
    /// What the page paints, counted as it is written (docs/adr/1090 §4).
    pub audit: super::PageAudit,
}

/// What of the graphics state the page last wrote; none: not known (the page's start, or a state that was not
/// written by these).
#[derive(Clone, Debug, Default, PartialEq)]
struct Pen {
    fill: Option<[f32; 3]>,
    stroke: Option<[f32; 3]>,
    width: Option<f32>,
    cap: Option<u8>,
    join: Option<u8>,
    dash: Option<(Vec<f32>, f32)>,
}

impl<'a> Page<'a> {
    pub fn new(height_um: Um, fonts: &'a Fonts) -> Self {
        Page {
            c: Content::new(),
            h: f64::from(height_um) * PT,
            fonts,
            used_fonts: BTreeMap::new(),
            xobjects: BTreeMap::new(),
            gstates: BTreeMap::new(),
            properties: BTreeMap::new(),
            alpha: 1.0,
            set: (1.0, 1.0),
            saved: Vec::new(),
            pen: Pen::default(),
            pens: Vec::new(),
            audit: super::PageAudit::default(),
        }
    }

    /// One painting counted: filled, stroked at `stroke` points wide, an even-odd fill, under the alpha in force.
    pub fn note_paint(&mut self, fill: bool, stroke: Option<f64>, even_odd: bool) {
        let a = &mut self.audit;
        if fill {
            a.fills += 1;
            if even_odd {
                a.even_odd_fills += 1;
            }
        }
        if let Some(w) = stroke {
            a.strokes += 1;
            let mm = w * 25.4 / 72.0;
            if mm <= 0.0 {
                a.hairlines += 1;
            } else {
                if mm < super::THIN_LINE_MM {
                    a.thin_lines += 1;
                }
                a.min_stroke_mm = Some(
                    a.min_stroke_mm
                        .map_or(mm, |m: f64| if mm < m { mm } else { m }),
                );
            }
        }
        if (fill || stroke.is_some()) && (self.set.0 < 0.999 || self.set.1 < 0.999) {
            a.transparent += 1;
        }
    }

    /// A paper point (µm, y down) on the page (points, y up).
    pub fn xy(&self, p: [f64; 2]) -> (f32, f32) {
        ((p[0] * PT) as f32, (self.h - p[1] * PT) as f32)
    }

    pub fn save(&mut self) {
        self.c.save_state();
        self.saved.push((self.alpha, self.set.0, self.set.1));
        self.pens.push(self.pen.clone());
    }

    pub fn restore(&mut self) {
        self.c.restore_state();
        if let Some((a, f, s)) = self.saved.pop() {
            self.alpha = a;
            self.set = (f, s);
        }
        self.pen = self.pens.pop().unwrap_or_default();
    }

    /// The fill colour, written when it is not the one in force.
    pub fn fill_rgb(&mut self, rgb: [f32; 3]) {
        if self.pen.fill != Some(rgb) {
            self.c.set_fill_rgb(rgb[0], rgb[1], rgb[2]);
            self.pen.fill = Some(rgb);
        }
    }

    /// The stroke colour, written when it is not the one in force.
    pub fn stroke_rgb(&mut self, rgb: [f32; 3]) {
        if self.pen.stroke != Some(rgb) {
            self.c.set_stroke_rgb(rgb[0], rgb[1], rgb[2]);
            self.pen.stroke = Some(rgb);
        }
    }

    fn width(&mut self, w: f32) {
        if self.pen.width != Some(w) {
            self.c.set_line_width(w);
            self.pen.width = Some(w);
        }
    }

    fn join(&mut self, join: LineJoinStyle) {
        let k = join as u8;
        if self.pen.join != Some(k) {
            self.c.set_line_join(join);
            self.pen.join = Some(k);
        }
    }

    fn dash(&mut self, dash: Vec<f32>, phase: f32) {
        if self
            .pen
            .dash
            .as_ref()
            .is_none_or(|(d, p)| d != &dash || *p != phase)
        {
            self.c.set_dash_pattern(dash.iter().copied(), phase);
            self.pen.dash = Some((dash, phase));
        }
    }

    /// A group's opacity on everything painted until its `restore`.
    pub fn group(&mut self, opacity: u8) {
        self.save();
        self.alpha *= f32::from(opacity.min(100)) / 100.0;
    }

    /// The graphics state's alpha for the next painting (the groups' times the colours').
    pub fn alpha_for(&mut self, fill: f32, stroke: f32) {
        let want = (self.alpha * fill, self.alpha * stroke);
        if (want.0 - self.set.0).abs() < 1e-4 && (want.1 - self.set.1).abs() < 1e-4 {
            return;
        }
        let name = format!(
            "A{}_{}",
            (want.0 * 1000.0).round() as u32,
            (want.1 * 1000.0).round() as u32
        );
        self.c.set_parameters(Name(name.as_bytes()));
        self.gstates.insert(name, want);
        self.set = want;
    }

    // ── Paths ────────────────────────────────────────────────────────────

    pub fn move_to(&mut self, p: [f64; 2]) {
        let (x, y) = self.xy(p);
        self.c.move_to(x, y);
    }

    pub fn line_to(&mut self, p: [f64; 2]) {
        let (x, y) = self.xy(p);
        self.c.line_to(x, y);
    }

    fn cubic(&mut self, a: [f64; 2], b: [f64; 2], c: [f64; 2]) {
        let (x1, y1) = self.xy(a);
        let (x2, y2) = self.xy(b);
        let (x3, y3) = self.xy(c);
        self.c.cubic_to(x1, y1, x2, y2, x3, y3);
    }

    /// A polygon (closed) or a polyline of paper points.
    pub fn poly(&mut self, pts: &[[f64; 2]], closed: bool) {
        let Some(first) = pts.first() else {
            return;
        };
        self.move_to(*first);
        for p in &pts[1..] {
            self.line_to(*p);
        }
        if closed {
            self.c.close_path();
        }
    }

    /// The core's path: moves, lines, arcs of ellipses (as Bézier curves) and closes.
    pub fn path(&mut self, segs: &[Seg]) {
        let mut open = false;
        for s in segs {
            match s {
                Seg::M(p) => {
                    self.move_to(f(*p));
                    open = true;
                }
                Seg::L(p) => {
                    if open {
                        self.line_to(f(*p));
                    } else {
                        self.move_to(f(*p));
                        open = true;
                    }
                }
                Seg::C(ps) => {
                    if !open {
                        self.move_to(f(ps[0]));
                        open = true;
                    }
                    self.cubic(f(ps[0]), f(ps[1]), f(ps[2]));
                }
                Seg::A(a) => {
                    self.arc(a, open);
                    open = true;
                }
                Seg::Z => {
                    self.c.close_path();
                }
            }
        }
    }

    /// An arc: a line to its start first (a move when the path has no point yet), then Bézier
    /// curves of at most a quarter turn each.
    fn arc(&mut self, a: &ArcSeg, open: bool) {
        let (rx, ry) = (f64::from(a.radius[0]), f64::from(a.radius[1]));
        let c = f(a.center);
        let rot = rad(a.rotation);
        let (sr, cr) = (kentos_num::sin(rot), kentos_num::cos(rot));
        // A point and the derivative of the ellipse at angle t (clockwise on the paper).
        let at = |t: f64| {
            let (s, k) = (kentos_num::sin(t), kentos_num::cos(t));
            let (x, y) = (rx * k, ry * s);
            [c[0] + x * cr - y * sr, c[1] + x * sr + y * cr]
        };
        let d = |t: f64| {
            let (s, k) = (kentos_num::sin(t), kentos_num::cos(t));
            let (x, y) = (-rx * s, ry * k);
            [x * cr - y * sr, x * sr + y * cr]
        };
        let start = rad(a.start);
        let sweep = rad(a.sweep);
        let p0 = at(start);
        if open {
            self.line_to(p0);
        } else {
            self.move_to(p0);
        }
        if sweep == 0.0 || (rx <= 0.0 && ry <= 0.0) {
            return;
        }
        let n = libm::ceil(sweep.abs() / (core::f64::consts::FRAC_PI_2 + 1e-9)).max(1.0) as usize;
        let step = sweep / n as f64;
        let k = 4.0 / 3.0 * kentos_num::tan(step / 4.0);
        for i in 0..n {
            let t0 = start + step * i as f64;
            let t1 = t0 + step;
            let (a0, a1) = (at(t0), at(t1));
            let (d0, d1) = (d(t0), d(t1));
            self.cubic(
                [a0[0] + k * d0[0], a0[1] + k * d0[1]],
                [a1[0] - k * d1[0], a1[1] - k * d1[1]],
                a1,
            );
        }
    }

    /// A rectangle turned about its centre, its corners rounded by `radius`.
    pub fn rect(&mut self, r: &RectUm, rotation: Mdeg, radius: Um) {
        let radius = f64::from(radius)
            .min(f64::from(r.width) / 2.0)
            .min(f64::from(r.height) / 2.0)
            .max(0.0);
        if radius <= 0.0 {
            let cs = corners(r, rotation);
            self.poly(&cs, true);
            return;
        }
        let c = r.center();
        let (w2, h2) = (f64::from(r.width) / 2.0, f64::from(r.height) / 2.0);
        let rot = rad(rotation);
        let (s, k) = (kentos_num::sin(rot), kentos_num::cos(rot));
        let turn = |x: f64, y: f64| [c[0] + x * k - y * s, c[1] + x * s + y * k];
        // Corner arcs as quarter circles, clockwise from the top edge.
        let q = 4.0 / 3.0 * (core::f64::consts::SQRT_2 - 1.0) * radius;
        self.move_to(turn(-w2 + radius, -h2));
        self.line_to(turn(w2 - radius, -h2));
        self.cubic(
            turn(w2 - radius + q, -h2),
            turn(w2, -h2 + radius - q),
            turn(w2, -h2 + radius),
        );
        self.line_to(turn(w2, h2 - radius));
        self.cubic(
            turn(w2, h2 - radius + q),
            turn(w2 - radius + q, h2),
            turn(w2 - radius, h2),
        );
        self.line_to(turn(-w2 + radius, h2));
        self.cubic(
            turn(-w2 + radius - q, h2),
            turn(-w2, h2 - radius + q),
            turn(-w2, h2 - radius),
        );
        self.line_to(turn(-w2, -h2 + radius));
        self.cubic(
            turn(-w2, -h2 + radius - q),
            turn(-w2 + radius - q, -h2),
            turn(-w2 + radius, -h2),
        );
        self.c.close_path();
    }

    // ── Painting ─────────────────────────────────────────────────────────

    /// The path `build` makes, filled and/or stroked as [`paint`](Self::paint); a dash of length zero (a dot) with
    /// butt or square ends prints as a round dot the line's width, as a model line's does (docs/adr/1124, ek): the
    /// dashes and fill first, then the same path again with the dots alone, round-capped.
    pub fn paint_built(
        &mut self,
        build: &dyn Fn(&mut Self),
        fill: Option<&str>,
        stroke: Option<&Stroke>,
        even_odd: bool,
    ) {
        let dash = |s: &Stroke| {
            s.dash
                .iter()
                .map(|d| f64::from(*d) * PT)
                .collect::<Vec<_>>()
        };
        let Some((s, split)) = stroke
            .filter(|s| s.cap != LineCap::Round)
            .and_then(|s| super::dots::split(&dash(s), 0.0).map(|d| (s, d)))
        else {
            build(self);
            self.paint(fill, stroke, even_odd);
            return;
        };
        build(self);
        match &split.dashes {
            Some((d, phase)) => self.paint_as(fill, Some((s, d, *phase, s.cap)), even_odd),
            None => self.paint_as(fill, None, even_odd),
        }
        build(self);
        self.paint_as(
            None,
            Some((s, &split.dots.0, split.dots.1, LineCap::Round)),
            false,
        );
    }

    /// The path just built filled and/or stroked; dropped when neither paints.
    pub fn paint(&mut self, fill: Option<&str>, stroke: Option<&Stroke>, even_odd: bool) {
        let dash: Option<Vec<f64>> =
            stroke.map(|s| s.dash.iter().map(|d| f64::from(*d) * PT).collect());
        self.paint_as(
            fill,
            stroke.zip(dash.as_deref()).map(|(s, d)| (s, d, 0.0, s.cap)),
            even_odd,
        );
    }

    /// [`paint`](Self::paint) with the stroke's dashes (points), phase and ends given.
    fn paint_as(
        &mut self,
        fill: Option<&str>,
        stroke: Option<(&Stroke, &[f64], f64, LineCap)>,
        even_odd: bool,
    ) {
        let fill = fill.and_then(color);
        let line =
            stroke.and_then(|(s, d, phase, cap)| color(&s.color).map(|c| ((s, d, phase, cap), c)));
        self.alpha_for(
            fill.map_or(1.0, |(_, a)| a),
            line.map_or(1.0, |(_, (_, a))| a),
        );
        if let Some((rgb, _)) = fill {
            self.fill_rgb(rgb);
        }
        if let Some(((s, dash, phase, cap), (rgb, _))) = line {
            self.stroke_rgb(rgb);
            self.line_style_phase(f64::from(s.width) * PT, dash, phase, cap, s.join);
        }
        self.note_paint(
            fill.is_some(),
            line.map(|((s, ..), _)| (f64::from(s.width) * PT).max(0.0)),
            even_odd,
        );
        match (fill.is_some(), line.is_some(), even_odd) {
            (true, true, false) => self.c.fill_nonzero_and_stroke(),
            (true, true, true) => self.c.fill_even_odd_and_stroke(),
            (true, false, false) => self.c.fill_nonzero(),
            (true, false, true) => self.c.fill_even_odd(),
            (false, true, _) => self.c.stroke(),
            (false, false, _) => self.c.end_path(),
        };
    }

    /// A line's width, dashes (points), pattern phase (points), ends and corners; each part written when it is not
    /// the one in force. The phase is folded in f64 before conversion, avoiding ambiguous negative PDF 1.7 phases.
    pub fn line_style_phase(
        &mut self,
        width: f64,
        dash: &[f64],
        phase: f64,
        cap: LineCap,
        join: LineJoin,
    ) {
        self.width(width.max(0.0) as f32);
        let cap = match cap {
            LineCap::Butt => LineCapStyle::ButtCap,
            LineCap::Round => LineCapStyle::RoundCap,
            LineCap::Square => LineCapStyle::ProjectingSquareCap,
        };
        if self.pen.cap != Some(cap as u8) {
            self.c.set_line_cap(cap);
            self.pen.cap = Some(cap as u8);
        }
        self.join(match join {
            LineJoin::Miter => LineJoinStyle::MiterJoin,
            LineJoin::Round => LineJoinStyle::RoundJoin,
            LineJoin::Bevel => LineJoinStyle::BevelJoin,
        });
        let period = dash.iter().map(|d| d.max(0.0)).sum::<f64>()
            * if dash.len() % 2 == 1 { 2. } else { 1. };
        let phase = if period > 0.0 {
            phase.rem_euclid(period) as f32
        } else {
            0.0
        };
        let dash: Vec<f32> = dash.iter().map(|d| d.max(0.0) as f32).collect();
        if dash.iter().any(|d| *d > 0.0) {
            self.dash(dash, phase);
        } else {
            self.dash(Vec::new(), 0.0);
        }
    }

    // ── Clips ────────────────────────────────────────────────────────────

    /// A clip until its `restore`: the rectangle turned about its centre.
    pub fn clip(&mut self, c: &ClipPrim) {
        self.audit.clips += 1;
        self.save();
        self.rect(&c.rect, c.rotation, 0);
        self.c.clip_nonzero();
        self.c.end_path();
    }

    // ── Text ─────────────────────────────────────────────────────────────

    /// A line of the core's text from the start of its baseline, turned clockwise about it.
    pub fn text(&mut self, t: &TextPrim) {
        let rotation = rad(t.rotation);
        self.text_at(
            &t.text,
            (&t.font, t.weight, t.italic),
            f64::from(t.size) * PT,
            f(t.at),
            rotation,
            &t.color,
            t.halo.as_deref(),
        );
    }

    /// Text in a face at a paper point (µm), `size` in points, `turn` clockwise on the paper (radians).
    #[allow(clippy::too_many_arguments)]
    pub fn text_at(
        &mut self,
        text: &str,
        face: (&str, u16, bool),
        size: f64,
        at: [f64; 2],
        turn: f64,
        fill: &str,
        halo: Option<&str>,
    ) {
        self.text_shaped(text, face, size, at, turn, (1.0, 0.0), fill, halo);
    }

    /// [`Self::text_at`], its letters `shape.0` times as wide and leaning forward by the tangent `shape.1`
    /// (a drawing text's width factor and slant, docs/adr/0324 §6).
    #[allow(clippy::too_many_arguments)]
    pub fn text_shaped(
        &mut self,
        text: &str,
        face: (&str, u16, bool),
        size: f64,
        at: [f64; 2],
        turn: f64,
        shape: (f64, f64),
        fill: &str,
        halo: Option<&str>,
    ) {
        let fonts = self.fonts;
        let Some((rgb, alpha)) = color(fill) else {
            return;
        };
        if size <= 0.0 || text.is_empty() {
            return;
        }
        // The pieces its faces draw (a letter the face lacks in another face, never a box).
        let runs = fonts.runs(face.0, face.1, face.2, text);
        if runs.is_empty() {
            return;
        }
        for (font, _) in &runs {
            self.used_fonts.insert(font.name.clone(), font.font);
        }
        self.audit.texts += 1;
        let (x, y) = self.xy(at);
        let (s, k) = (kentos_num::sin(turn) as f32, kentos_num::cos(turn) as f32);
        // Clockwise on the paper is clockwise on the page: the baseline (cos, −sin), the letters' up (sin, cos);
        // widened along the baseline, leaning forward by the slant.
        let (w, lean) = (shape.0 as f32, shape.1 as f32);
        let matrix = [w * k, -w * s, s + lean * k, k - lean * s, x, y];
        let show = |c: &mut Content, mode: TextRenderingMode| {
            c.begin_text();
            c.set_text_matrix(matrix);
            c.set_text_rendering_mode(mode);
            // Each piece goes on where the one before it ended.
            for (font, codes) in &runs {
                c.set_font(Name(font.name.as_bytes()), size as f32);
                c.show(Str(codes));
            }
            c.end_text();
        };
        if let Some((hrgb, halpha)) = halo.and_then(color) {
            self.alpha_for(1.0, halpha);
            self.stroke_rgb(hrgb);
            self.width((size / 5.0) as f32);
            self.join(LineJoinStyle::RoundJoin);
            self.dash(Vec::new(), 0.0);
            // The halo is the same letters stroked under them: an empty replacement text (PDF 1.5's `ActualText`) keeps
            // a reader (pdftotext, search, a screen reader) from taking them twice (docs/adr/0695's PDF gate).
            self.c
                .begin_marked_content_with_properties(Name(b"Span"))
                .properties()
                .actual_text(TextStr(""));
            show(&mut self.c, TextRenderingMode::Stroke);
            self.c.end_marked_content();
        }
        self.alpha_for(alpha, 1.0);
        self.fill_rgb(rgb);
        show(&mut self.c, TextRenderingMode::Fill);
    }

    /// A frozen glyph plan. Matrices are relative paper mm with y up;
    /// only the viewport/frame's rotation and the page's unit conversion remain.
    pub fn glyph_text(
        &mut self,
        text: &super::GlyphText,
        actual: &str,
        at: [f64; 2],
        turn: f64,
        style: Option<&crate::plot_profile::PlotStyle>,
    ) {
        let (s, c) = (kentos_num::sin(turn), kentos_num::cos(turn));
        let point = |[x, y]: [f64; 2]| {
            [
                at[0] + 1000. * (c * x + s * y),
                at[1] + 1000. * (s * x - c * y),
            ]
        };
        let ink = |color: &str| {
            style.map_or_else(
                || color.to_owned(),
                |style| crate::plot_profile::apply::color(color, style),
            )
        };
        self.c
            .begin_marked_content_with_properties(Name(b"Span"))
            .properties()
            .actual_text(TextStr(actual));
        if !actual.is_empty() {
            self.audit.texts += 1;
        }
        for glyph in &text.glyphs {
            let Some(font) = self.fonts.glyphs.get(glyph.font) else {
                continue;
            };
            let Some(code) = font.code(glyph) else {
                continue;
            };
            let Some((rgb, alpha)) = color(&ink(&glyph.color)) else {
                continue;
            };
            let [a, b, e, d, x, y] = glyph.matrix;
            let (x, y) = self.xy(point([x, y]));
            let k = 1000. * PT;
            let matrix = [
                (k * (c * a + s * b)) as f32,
                (k * (-s * a + c * b)) as f32,
                (k * (c * e + s * d)) as f32,
                (k * (-s * e + c * d)) as f32,
                x,
                y,
            ];
            self.used_fonts.insert(font.name.clone(), font.font);
            self.alpha_for(alpha, 1.);
            self.fill_rgb(rgb);
            self.c.begin_text();
            self.c.set_font(Name(font.name.as_bytes()), 1.);
            self.c.set_text_matrix(matrix);
            self.c.set_text_rendering_mode(TextRenderingMode::Fill);
            self.c.show(Str(&code));
            self.c.end_text();
        }
        self.c.end_marked_content();
        for rule in &text.rules {
            self.poly(&rule.corners.map(point), true);
            self.paint(Some(&ink(&rule.color)), None, false);
        }
    }

    // ── Pictures ─────────────────────────────────────────────────────────

    /// A picture (its image object named `name`) in its rectangle, turned about its centre;
    /// without one, the missing picture's light box.
    pub fn image(&mut self, img: &ImagePrim, image: Option<(&str, Ref)>) {
        let opacity = f32::from(img.opacity.min(100)) / 100.0;
        match image {
            Some((name, r)) => {
                self.audit.images += 1;
                self.xobjects.insert(name.to_owned(), r);
                self.save();
                self.alpha_for(opacity, opacity);
                self.place(&img.rect, img.rotation);
                self.c.x_object(Name(name.as_bytes()));
                self.restore();
            }
            None => {
                self.rect(&img.rect, img.rotation, 0);
                self.paint(Some("#f2f2f2"), Some(&Stroke::solid("#b4b4b4", 180)), false);
            }
        }
    }

    /// The unit square onto a rectangle turned about its centre (an image's space).
    pub fn place(&mut self, r: &RectUm, rotation: Mdeg) {
        let cs = corners(r, rotation);
        // Image space: (0,0) is the bottom left (the paper's bottom-left corner), (1,1) the top right.
        let (bl, br, tl) = (self.xy(cs[3]), self.xy(cs[2]), self.xy(cs[0]));
        self.c.transform([
            br.0 - bl.0,
            br.1 - bl.1,
            tl.0 - bl.0,
            tl.1 - bl.1,
            bl.0,
            bl.1,
        ]);
    }
}

/// A point of the core (µm) as floats.
pub(super) fn f(p: [i32; 2]) -> [f64; 2] {
    [f64::from(p[0]), f64::from(p[1])]
}

/// Thousandths of a degree as radians.
pub(super) fn rad(a: Mdeg) -> f64 {
    f64::from(a) / 1000.0 * core::f64::consts::PI / 180.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_read_as_the_core_writes_them() {
        assert_eq!(color("#ff0000"), Some(([1.0, 0.0, 0.0], 1.0)));
        assert_eq!(color("#fff"), Some(([1.0, 1.0, 1.0], 1.0)));
        assert_eq!(
            color("#00000080").map(|(_, a)| (a * 255.0).round()),
            Some(128.0)
        );
        assert_eq!(color("none"), None);
        assert_eq!(color("#12"), None);
    }

    /// The paper's corner (0, 0) is the page's top left; a micrometre is 72/25 400 of a point.
    #[test]
    fn the_paper_is_the_page() {
        let fonts = Fonts::default();
        let page = Page::new(297_000, &fonts);
        let (x, y) = page.xy([420_000.0, 0.0]);
        assert!(
            (x - 1190.551).abs() < 1e-3 && (y - 841.8898).abs() < 1e-3,
            "{x} {y}"
        );
        assert_eq!(page.xy([0.0, 297_000.0]), (0.0, 0.0));
    }

    #[test]
    fn dash_phase_is_folded_and_part_of_the_saved_graphics_state_cache() {
        let fonts = Fonts::default();
        let mut page = Page::new(297_000, &fonts);
        let set = |p: &mut Page<'_>, phase| {
            p.line_style_phase(0.25, &[2., 1., 3.], phase, LineCap::Butt, LineJoin::Round)
        };
        set(&mut page, -2.); // odd recipe repeats twice: period 12, phase 10.
        set(&mut page, -2.);
        page.save();
        set(&mut page, 2.); // same lengths, different phase must be written.
        page.restore();
        set(&mut page, 10.); // restored phase: no redundant operator.
        page.line_style_phase(0.25, &[], 0.0, LineCap::Butt, LineJoin::Round);
        let stream = String::from_utf8(page.c.finish().to_vec()).unwrap();
        assert_eq!(stream.matches("[2 1 3] 10 d").count(), 1, "{stream}");
        assert_eq!(stream.matches("[2 1 3] 2 d").count(), 1, "{stream}");
        assert_eq!(stream.matches("[] 0 d").count(), 1, "{stream}");
    }

    /// docs/adr/1124 (ek): a paper line's own dash of length zero prints as a round dot the line's width, as a model line's
    /// does (ADR 1124): the path is stroked twice, its dashes with its own ends, then its dots alone round-capped; a
    /// line without a dot is written once, as before. 1 mm on, 1 off, a dot, 1 off (period 3 mm): dashes [1 2] mm
    /// from 0, dots [0 3] mm at phase 1 mm (the dot is 2 mm in).
    #[test]
    fn a_paper_lines_dot_prints_round() {
        let fonts = Fonts::default();
        let mut page = Page::new(297_000, &fonts);
        let stroke = Stroke {
            dash: vec![1000, 1000, 0, 1000],
            ..Stroke::solid("#000000", 500)
        };
        let build = |p: &mut Page<'_>| {
            p.move_to([10_000.0, 10_000.0]);
            p.line_to([50_000.0, 10_000.0]);
        };
        page.paint_built(&build, None, Some(&stroke), false);
        let plain = Stroke {
            dash: vec![1000, 1000],
            ..Stroke::solid("#000000", 500)
        };
        page.paint_built(&build, None, Some(&plain), false);
        let stream = String::from_utf8(page.c.finish().to_vec()).unwrap();
        let mm = 72.0 / 25.4;
        let num = |v: f64| format!("{}", v as f32);
        assert_eq!(
            stream.lines().filter(|l| *l == "S").count(),
            3,
            "two strokes for the dotted line, one for the plain: {stream}"
        );
        assert!(
            stream.contains(&format!("[{} {}] 0 d", num(mm), num(2.0 * mm))),
            "the dashes: {stream}"
        );
        assert!(
            stream.contains(&format!("[0 {}] {} d", num(3.0 * mm), num(mm))),
            "the dots: {stream}"
        );
        assert_eq!(
            stream.lines().filter(|l| *l == "1 J").count(),
            1,
            "round ends only for the dots: {stream}"
        );
    }
}
