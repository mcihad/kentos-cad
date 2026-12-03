//! Where a text's lines and characters stand (entity.rs re-exports it).

use super::*;

/// Where and how large a text is (a text object, a block's text piece, a
/// draft): its `p`, which point of it `p` is, its height, turn and width
/// factor (docs/adr/0145). Everything that measures a text measures it
/// through this: its box, its pick, its label's origin and its mask.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextPlace<'a> {
    pub p: Vec2,
    pub text: &'a str,
    pub height: f64,
    /// Degrees, counter-clockwise from east.
    pub rotation: f64,
    pub align: Option<TextAlign>,
    pub width_factor: Option<f64>,
    /// A multi-line text's box width, line spacing and letter formats
    /// (docs/adr/0182); none, none and none for a text of one line.
    pub box_width: Option<f64>,
    pub line_spacing: Option<f64>,
    pub runs: &'a [crate::text::paragraph::Run],
    /// Its indents, tabs and columns (docs/adr/0324 §1); none for none.
    pub flow: Option<&'a crate::text::paragraph::Flow>,
    /// Its own typeface, bold and slant (docs/adr/0183 §2): measured in the
    /// typeface, bold in the bold table; `lean` (the slant's tangent) leans
    /// its box with its letters. None, false and 0 for the project's look.
    pub font: Option<Font>,
    pub bold: bool,
    /// Actual italic face selection for the explicit Unicode profile.
    pub italic: bool,
    pub lean: f64,
    /// The curve its letters stand on (docs/adr/0196); none for a straight text.
    pub path: Option<&'a crate::text::along::Curve>,
}

impl<'a> TextPlace<'a> {
    /// A text shape's place; none for any other shape.
    pub fn of(s: &'a Shape) -> Option<TextPlace<'a>> {
        match s {
            Shape::Text {
                p,
                text,
                height,
                rotation,
                align,
                width_factor,
                box_width,
                line_spacing,
                runs,
                flow,
                face,
                path,
                ..
            } => Some(TextPlace {
                p: *p,
                text,
                height: *height,
                rotation: *rotation,
                align: *align,
                width_factor: *width_factor,
                box_width: *box_width,
                line_spacing: *line_spacing,
                runs: runs.as_deref().unwrap_or_default(),
                flow: flow.as_deref(),
                font: face.font,
                bold: face.is_bold(),
                italic: face.font.is_some() && face.italic,
                lean: face.lean(),
                path: path.as_ref(),
            }),
            _ => None,
        }
    }

    /// A text of one line at `p`: no box, spacing or formats.
    pub fn line(
        p: Vec2,
        text: &'a str,
        height: f64,
        rotation: f64,
        align: Option<TextAlign>,
        width_factor: Option<f64>,
    ) -> TextPlace<'a> {
        TextPlace {
            p,
            text,
            height,
            rotation,
            align,
            width_factor,
            box_width: None,
            line_spacing: None,
            runs: &[],
            flow: None,
            font: None,
            bold: false,
            italic: false,
            lean: 0.0,
            path: None,
        }
    }

    /// It along its curve (docs/adr/0196), measured in its typeface or
    /// `font`; none for a straight text.
    pub fn along(&self, font: Font) -> Option<crate::text::along::Along<'a>> {
        Some(crate::text::along::Along {
            p: self.p,
            rotation: self.rotation,
            curve: self.path?,
            text: self.text,
            runs: self.runs,
            height: self.height,
            width_factor: self.width_factor.unwrap_or(1.0),
            align: self.align,
            font: self.font_or(font),
            bold: self.bold,
            lean: self.lean,
        })
    }

    /// Whether the store gives it records of its pieces rather than one
    /// (`paragraph_records`): laid out in lines, or along a curve.
    pub fn by_records(&self) -> bool {
        self.is_paragraph() || self.path.is_some()
    }

    /// Whether it is laid out in lines (docs/adr/0182): it has a line break,
    /// a box, a line spacing or letter formats.
    pub fn is_paragraph(&self) -> bool {
        self.box_width.is_some()
            || self.line_spacing.is_some()
            || !self.runs.is_empty()
            || self.flow.is_some()
            || self.text.contains('\n')
    }

    /// The typeface it is measured in: its own, else `drawing` (the project's).
    pub fn font_or(&self, drawing: Font) -> Font {
        self.font.unwrap_or(drawing)
    }

    /// Whether the document explicitly selected the frozen Unicode profile.
    pub fn is_unicode(&self) -> bool {
        self.flow
            .is_some_and(|f| f.engine == Some(crate::text::paragraph::Engine::UnicodeV1))
    }

    /// One glyph plan for model geometry and both drawing targets. This is
    /// fallible: unsupported text never silently gets a different font metric.
    pub fn unicode_plan(
        &self,
        font: Font,
    ) -> Result<crate::text::shaping::placed::Layout, crate::text::shaping::Error> {
        crate::text::shaping::placed::layout(self, font, self.italic)
    }

    pub(super) fn check_profile(&self, font: Font) -> Result<(), String> {
        if self.is_unicode() {
            self.unicode_plan(font).map_err(|e| e.message(self.text))?;
        }
        Ok(())
    }

    /// Curved text's actual cluster baseline and direction; legacy scalar
    /// widths never participate in a Unicode profile's straighten/readable tools.
    pub fn curved_baseline(&self, font: Font) -> Option<(Vec2, f64)> {
        if !self.is_unicode() {
            return self.along(font).map(|a| a.straight());
        }
        self.path?;
        let plan = self.unicode_plan(font).ok()?;
        let (Some(first), Some(last)) = (plan.clusters.first(), plan.clusters.last()) else {
            return Some((self.p, self.rotation));
        };
        let d = Vec2::new(last.mid.x - first.mid.x, last.mid.y - first.mid.y);
        let turn = if plan.clusters.len() == 1 || kentos_num::hypot(d.x, d.y) <= 1e-9 {
            first.turn
        } else {
            crate::text::along::degrees(kentos_num::atan2(d.y, d.x))
        };
        Some((
            Vec2::new(self.p.x + first.at.x, self.p.y + first.at.y),
            turn,
        ))
    }
    pub fn readable_curve(&self, font: Font) -> Option<crate::text::along::Placed> {
        if !self.is_unicode() {
            return self.along(font)?.readable();
        }
        let (_, turn) = self.curved_baseline(font)?;
        if !crate::text::along::upside_down(turn) {
            return None;
        }
        let (p, rotation, curve) = self.path?.reversed(self.p, self.rotation);
        Some(crate::text::along::Placed {
            p,
            rotation,
            curve,
            align: crate::text::along::swapped(self.align, true),
        })
    }

    /// Its lines and box (docs/adr/0182 §2).
    pub fn layout(&self, font: Font) -> crate::text::paragraph::Layout {
        if self.is_unicode() {
            use crate::text::{
                paragraph::{Layout, Line},
                shaping::{self, Style},
            };
            let laid = shaping::rich::layout(
                self.text,
                self.runs,
                Style {
                    family: self.font_or(font).drawn().id(),
                    weight: if self.bold { 600 } else { 400 },
                    italic: self.italic,
                    ..Style::default()
                },
                shaping::paragraph::Settings {
                    height: self.height,
                    width_factor: self.width_factor.unwrap_or(1.),
                    box_width: if self.path.is_some() {
                        None
                    } else {
                        self.box_width
                    },
                    line_spacing: self.line_spacing.unwrap_or(1.),
                    along: if self.path.is_some() {
                        0.
                    } else {
                        self.align.map_or(0., TextAlign::along)
                    },
                    flow: if self.path.is_some() { None } else { self.flow },
                },
            );
            return match laid {
                Ok(laid) => Layout {
                    lines: laid
                        .flow
                        .pieces
                        .iter()
                        .map(|p| Line {
                            start: p.scalars.start as usize,
                            end: p.scalars.end as usize,
                            width: p.line.advance * self.height * self.width_factor.unwrap_or(1.),
                            x: p.at[0],
                            y: -p.at[1],
                        })
                        .collect(),
                    width: laid.flow.width,
                    pitch: laid.flow.pitch,
                    depth: laid.flow.depth,
                },
                // A failed profile has a finite one-em error marker. Never
                // use legacy approximate widths for a Unicode profile.
                Err(_) => Layout {
                    lines: Vec::new(),
                    width: self.height,
                    pitch: self.height,
                    depth: 1,
                },
            };
        }
        crate::text::paragraph::lay_out(&crate::text::paragraph::Paragraph {
            text: self.text,
            runs: self.runs,
            height: self.height,
            width_factor: self.width_factor.unwrap_or(1.0),
            box_width: self.box_width,
            line_spacing: self.line_spacing.unwrap_or(1.0),
            along: self.align.map_or(0.0, TextAlign::along),
            font: self.font_or(font),
            bold: self.bold,
            flow: self.flow,
        })
    }

    /// Its box's width, how far its last baseline is under its first (0 for
    /// one line), its line count and its baselines' distance.
    pub(super) fn extent(&self, font: Font) -> (f64, f64, usize, f64) {
        if !self.is_paragraph() {
            let w = crate::text::width_em_in(self.text, self.font_or(font), self.bold)
                * self.height
                * self.width_factor.unwrap_or(1.0);
            return (w, 0.0, 1, 0.0);
        }
        let laid = self.layout(font);
        let n = laid.depth;
        (
            laid.width,
            n.saturating_sub(1) as f64 * laid.pitch,
            n,
            laid.pitch,
        )
    }

    /// Where `p` stands from its origin for `align`: along its box and up
    /// from its first baseline (`text::paragraph::rise`).
    pub(super) fn shares(&self, align: Option<TextAlign>, font: Font) -> (f64, f64) {
        let Some(a) = align else {
            return (0.0, 0.0);
        };
        let (w, _, n, pitch) = self.extent(font);
        (
            a.along() * w,
            crate::text::paragraph::rise(a.up(), self.height, n, pitch),
        )
    }

    /// Its width, metres: its letters' advances in `font` at its height,
    /// times its width factor; a multi-line text's box.
    pub fn width(&self, font: Font) -> f64 {
        self.extent(font).0
    }

    /// Its direction along the baseline and up from it.
    pub(super) fn axes(&self) -> (Vec2, Vec2) {
        let r = (self.rotation * PI) / 180.0;
        let (c, s) = (cos(r), sin(r));
        (Vec2::new(c, s), Vec2::new(-s, c))
    }

    /// Where its baseline starts, the point its letters are written from:
    /// `p` less its alignment's share of its width along the baseline and
    /// of its height up from it.
    pub fn origin(&self, font: Font) -> Vec2 {
        if self.is_unicode() && self.path.is_some() {
            return self.curved_baseline(font).map_or(self.p, |b| b.0);
        }
        // Along a curve, its first letter's (docs/adr/0196 §2).
        if let Some(a) = self.along(font) {
            return a.letters().first().map_or(self.p, |l| l.at);
        }
        if self.align.is_none() {
            return self.p;
        }
        let (u, v) = self.axes();
        let (along, up) = self.shares(self.align, font);
        Vec2::new(
            self.p.x - u.x * along - v.x * up,
            self.p.y - u.y * along - v.y * up,
        )
    }

    /// The box from `(x0, y0)` to `(x1, y1)` in metres of its own frame
    /// (along its baseline and up from it), counted from its origin; a
    /// leaning text's leans with its letters (a point `y` up moves `y` times
    /// the slant's tangent along, docs/adr/0183 §2).
    pub(super) fn frame(
        &self,
        font: Font,
        (x0, y0): (f64, f64),
        (x1, y1): (f64, f64),
    ) -> Vec<Vec2> {
        let o = self.origin(font);
        let (u, v) = self.axes();
        let k = self.lean;
        let at = |x: f64, y: f64| {
            let x = x + y * k;
            Vec2::new(o.x + u.x * x + v.x * y, o.y + u.y * x + v.y * y)
        };
        vec![at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1)]
    }

    /// Its rotated box: its width from its origin, one line tall and a
    /// little over for descenders and accents (0.23 of its height under
    /// the baseline, 1.15 over it).
    pub fn outline(&self, font: Font) -> Vec<Vec2> {
        self.outline_grown(font, 0.0)
    }

    /// Its rotated box `margin` wider all round (a hatch leaves it open so,
    /// docs/adr/0186 §4).
    pub fn outline_grown(&self, font: Font, margin: f64) -> Vec<Vec2> {
        if self.is_unicode() {
            let frame = self
                .unicode_plan(font)
                .ok()
                .and_then(|p| p.frame)
                .unwrap_or([0., -0.23 * self.height, self.height, 1.15 * self.height]);
            let [a, b, c, d] = frame;
            let (u, v) = self.axes();
            return [
                [a - margin, b - margin],
                [c + margin, b - margin],
                [c + margin, d + margin],
                [a - margin, d + margin],
            ]
            .map(|[x, y]| Vec2::new(self.p.x + u.x * x + v.x * y, self.p.y + u.y * x + v.y * y))
            .to_vec();
        }
        // Along a curve, its letters' boxes as one ring (docs/adr/0196 §2.7).
        if let Some(a) = self.along(font) {
            let letters = a.letters();
            if !letters.is_empty() {
                return a.outline(&letters, margin);
            }
        }
        let h = self.height * 1.15;
        let (w, below, _, _) = self.extent(font);
        self.frame(
            font,
            (-margin, -h * 0.2 - below - margin),
            (w + margin, h + margin),
        )
    }

    /// Okunur yap (docs/adr/0145 §3): a text that reads upside down (turned
    /// more than 90° and at most 270°, its turn taken from 0 up to 360) is
    /// turned half round about the middle of its box, so the box stays where
    /// it was; its new point and turn. None for a text that reads.
    pub fn readable(&self, font: Font) -> Option<(Vec2, f64)> {
        // Along a curve its curve turns instead (`Along::readable`, docs/adr/0196 §3).
        if self.path.is_some() {
            return None;
        }
        if !self.is_paragraph() {
            return self.readable_at(self.width(font));
        }
        // A multi-line text turns about its box's middle too (docs/adr/0182): its point moves w·(1 − 2a)
        // along and 0.92·h − below − 2·rise up its old first baseline.
        let r = ((self.rotation % 360.0) + 360.0) % 360.0;
        if !(r > 90.0 && r <= 270.0) {
            return None;
        }
        if self.is_unicode() {
            // The conservative frame includes the real glyph overhang and
            // shear. Turning about a legacy em box would move that frame.
            let [a, b, c, d] = self.unicode_plan(font).ok()?.frame?;
            let (u, v) = self.axes();
            return Some((
                Vec2::new(
                    self.p.x + u.x * (a + c) + v.x * (b + d),
                    self.p.y + u.y * (a + c) + v.y * (b + d),
                ),
                (r + 180.0) % 360.0,
            ));
        }
        let (w, below, _, _) = self.extent(font);
        let (along, rise) = self.shares(self.align, font);
        let t = (r * PI) / 180.0;
        let (u, v) = (Vec2::new(cos(t), sin(t)), Vec2::new(-sin(t), cos(t)));
        let along = w - 2.0 * along;
        let up = self.height * 0.92 - below - 2.0 * rise;
        Some((
            Vec2::new(
                self.p.x + u.x * along + v.x * up,
                self.p.y + u.y * along + v.y * up,
            ),
            (r + 180.0) % 360.0,
        ))
    }

    /// `readable` with its width given (the shared cases give it,
    /// fixtures/text/v1/readable.json). Its point moves w·(1 − 2a) along and
    /// h·(0.92 − 2b) up its old baseline, a and b its alignment's shares
    /// (0.92: its box is 0.23 of its height under the baseline and 1.15 over
    /// it); its turn is 180° more.
    pub fn readable_at(&self, width: f64) -> Option<(Vec2, f64)> {
        let r = ((self.rotation % 360.0) + 360.0) % 360.0;
        if !(r > 90.0 && r <= 270.0) {
            return None;
        }
        let (a, b) = self.align.map_or((0.0, 0.0), |a| (a.along(), a.up()));
        let t = (r * PI) / 180.0;
        let (u, v) = (Vec2::new(cos(t), sin(t)), Vec2::new(-sin(t), cos(t)));
        let along = width * (1.0 - 2.0 * a);
        let up = self.height * (0.92 - 2.0 * b);
        Some((
            Vec2::new(
                self.p.x + u.x * along + v.x * up,
                self.p.y + u.y * along + v.y * up,
            ),
            (r + 180.0) % 360.0,
        ))
    }

    /// Hizayı değiştir (docs/adr/0145 §6, Öznitelikler's Hiza): the point of
    /// its box `to` is, so it stays where it is with that alignment.
    pub fn realigned(&self, to: Option<TextAlign>, font: Font) -> Vec2 {
        // Along a curve its point is the curve's start; its letters move along it (docs/adr/0196 §1).
        if self.path.is_some() {
            return self.p;
        }
        if !self.is_paragraph() {
            return self.realigned_at(to, self.width(font));
        }
        // A multi-line text by its box and lines (docs/adr/0182).
        let ((a, b), (a2, b2)) = (self.shares(self.align, font), self.shares(to, font));
        let (u, v) = self.axes();
        Vec2::new(
            self.p.x + u.x * (a2 - a) + v.x * (b2 - b),
            self.p.y + u.y * (a2 - a) + v.y * (b2 - b),
        )
    }

    /// `realigned` with its width given (fixtures/text/v1/realign.json): its
    /// point moves w·(a′ − a) along its baseline and h·(b′ − b) up from it,
    /// a, b its alignment's shares and a′, b′ those of `to`.
    pub fn realigned_at(&self, to: Option<TextAlign>, width: f64) -> Vec2 {
        let shares = |a: Option<TextAlign>| a.map_or((0.0, 0.0), |a| (a.along(), a.up()));
        let ((a, b), (a2, b2)) = (shares(self.align), shares(to));
        let (u, v) = self.axes();
        let along = width * (a2 - a);
        let up = self.height * (b2 - b);
        Vec2::new(
            self.p.x + u.x * along + v.x * up,
            self.p.y + u.y * along + v.y * up,
        )
    }

    /// The box its mask fills (docs/adr/0145 §4): its outline with a tenth
    /// of its height around it.
    pub fn mask(&self, font: Font) -> Vec<Vec2> {
        if self.is_unicode() {
            return self.outline_grown(font, self.height * 0.1);
        }
        let (h, m) = (self.height * 1.15, self.height * 0.1);
        let (w, below, _, _) = self.extent(font);
        self.frame(font, (-m, -h * 0.2 - m - below), (w + m, h + m))
    }
}

/// Whether the outline is a closed ring.
pub fn is_closed_outline(e: &Shape) -> bool {
    match e {
        Shape::Polygon { .. } | Shape::Circle { .. } | Shape::Hatch { .. } => true,
        Shape::Spline { closed, .. } => *closed,
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            ..
        } => is_full_ellipse(&ellipse_geom(*c, *major, *ratio, *t0, *t1)),
        _ => false,
    }
}

/// The box of an object; text measured in Barlow (the store measures in the project's face, `entity_bounds_in`).
pub fn entity_bounds(e: &Shape) -> Bounds {
    entity_bounds_in(e, Font::DEFAULT)
}
