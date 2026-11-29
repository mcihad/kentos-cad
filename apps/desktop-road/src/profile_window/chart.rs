//! The profile window's chart (profile_window.rs re-exports it).

use super::*;

/// The profile drawn: the terrain, the design line, its PVIs and curves, and the bands under them; for the split views
/// (road_views_window.rs) a km's vertical line, and a press telling the station under it.
pub(crate) struct Chart<'a> {
    pub(super) ground: &'a Ground,
    pub(super) vertical: Option<Vertical>,
    pub(super) pvis: Vec<(f64, f64)>,
    pub(super) names: Vec<String>,
    pub(super) chosen: Option<usize>,
    pub(super) exaggeration: f64,
    pub(super) cursor: Option<f64>,
    pub(super) on_station: Option<fn(f64) -> Message>,
    /// The split views' short chart: no bands, the length across the width, the exaggeration as far as it fits.
    pub(super) compact: bool,
    /// The crossings (docs/adr/0946): name, station, over the road, elevation, the grade line's limit.
    pub(super) crossings: Vec<(String, f64, bool, f64, f64)>,
    /// The stretches the PVIs typed change (docs/adr/0962), shaded.
    pub(super) changed: Vec<(f64, f64)>,
}

/// Where the chart draws: the plot, its horizontal scale (px per m) and the length shown.
pub(super) struct Plot {
    pub(super) area: Rectangle,
    pub(super) sx: f64,
    pub(super) length: f64,
}

impl<'a> Chart<'a> {
    /// A profile on its terrain, for the split views: the design from `def` (none when it does not build), the km line
    /// at `cursor`, a press telling its station.
    pub(crate) fn of(
        ground: &'a Ground,
        def: Option<&ProfileDef>,
        exaggeration: f64,
        cursor: Option<f64>,
        on_station: fn(f64) -> Message,
    ) -> Self {
        let pvis: Vec<(f64, f64)> = def.map_or_else(Vec::new, |d| {
            d.pvis.iter().map(|p| (p.station, p.elevation)).collect()
        });
        let vertical = def.and_then(|d| {
            core::vertical::build(&kentos_native_application::road_profiles::pvis_of(d)).ok()
        });
        Chart {
            ground,
            vertical,
            pvis,
            names: Vec::new(),
            chosen: None,
            exaggeration,
            cursor,
            on_station: Some(on_station),
            compact: false,
            crossings: def.map_or_else(Vec::new, chart_crossings),
            changed: Vec::new(),
        }
    }

    /// Short: no bands, the length across the width.
    pub(crate) fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// The kms marked, only those near the part shown: where the km grows with the station, the chart's own at least
    /// 90 px apart (finer as it is laid out larger, docs/adr/0937 §3); else the alignment's round kms.
    pub(super) fn ticks(
        &self,
        sx: f64,
        shown: &crate::picture::Shown,
        left: f32,
    ) -> Vec<(f64, String)> {
        let g = self.ground;
        let near = |s: f64| shown.has_x(left + (s * sx) as f32);
        if !g.plain || g.length <= 0.0 || sx <= 0.0 {
            return g.ticks.iter().filter(|(s, _)| near(*s)).cloned().collect();
        }
        let step = crate::picture::step(90.0 / sx).max(1.0);
        let digits = crate::picture::decimals(step);
        let from = (f64::from(shown.part.x - left - 60.0) / sx).max(0.0);
        let to = (f64::from(shown.part.x + shown.part.width - left + 60.0) / sx).min(g.length);
        let mut out = Vec::new();
        let mut k = ((g.km0 + from) / step).ceil() * step;
        while k <= g.km0 + to + 1e-9 {
            out.push((k - g.km0, km_text(k, digits)));
            k += step;
        }
        out
    }

    /// The bands' top in a chart `height` high.
    pub(super) fn bands_top(&self, height: f32) -> f32 {
        if self.compact {
            height
        } else {
            height - BAND * BANDS.len() as f32
        }
    }

    /// The plot and its scale in `bounds`, none when there is nothing to draw.
    pub(super) fn plot(&self, bounds: Size) -> Option<Plot> {
        let bands_top = self.bands_top(bounds.height);
        // The plot starts a little right of the bands' names, so the first km's values stay clear of them.
        let area = Rectangle {
            x: LEFT + 30.0,
            y: 10.0,
            width: bounds.width - LEFT - 60.0,
            height: bands_top - 22.0,
        };
        let length = self
            .ground
            .length
            .max(self.pvis.last().map_or(0.0, |p| p.0));
        let (lo, hi) = self.range().filter(|_| length > 0.0)?;
        // One horizontal scale fits the length; the vertical is it times the exaggeration, unless the heights do not fit.
        let across = area.width as f64 / length;
        let sx = if self.compact {
            across
        } else {
            across.min(area.height as f64 / ((hi - lo) * self.exaggeration))
        };
        Some(Plot { area, sx, length })
    }

    /// The elevations shown: the terrain's and the design's, a little wider.
    pub(super) fn range(&self) -> Option<(f64, f64)> {
        let zs = self
            .ground
            .points
            .iter()
            .filter_map(|p| p.z)
            .chain(self.pvis.iter().map(|p| p.1))
            .chain(
                self.vertical
                    .iter()
                    .flat_map(|v| v.curves.iter().flat_map(|c| [c.start[1], c.end[1]])),
            )
            .chain(self.crossings.iter().flat_map(|c| [c.3, c.4]));
        let (lo, hi) = zs.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), z| {
            (lo.min(z), hi.max(z))
        });
        (lo.is_finite() && hi.is_finite()).then(|| {
            let pad = ((hi - lo) * 0.08).max(0.5);
            (lo - pad, hi + pad)
        })
    }
}

impl canvas::Program<Message> for Chart<'_> {
    /// Whether the km line is being dragged.
    type State = bool;

    fn update(
        &self,
        dragging: &mut bool,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let on = self.on_station?;
        let station = |at: Point| {
            let p = self.plot(bounds.size())?;
            Some(((f64::from(at.x - p.area.x)) / p.sx).clamp(0.0, p.length))
        };
        match event {
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let s = station(cursor.position_in(bounds)?)?;
                *dragging = true;
                Some(canvas::Action::publish(on(s)).and_capture())
            }
            iced::Event::Mouse(mouse::Event::CursorMoved { .. }) if *dragging => {
                let at = cursor.position()?;
                let s = station(Point::new(at.x - bounds.x, at.y - bounds.y))?;
                Some(canvas::Action::publish(on(s)).and_capture())
            }
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if *dragging => {
                *dragging = false;
                Some(canvas::Action::request_redraw())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _: &bool,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let t = Tokens::of(theme);
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let bands_top = self.bands_top(bounds.height);
        let (
            Some(Plot {
                area: plot,
                sx,
                length,
            }),
            Some((lo, hi)),
        ) = (self.plot(bounds.size()), self.range())
        else {
            frame.fill_text(Text {
                content: "PVI'leri ve yüzeyi verince boykesit burada çizilir.".into(),
                position: Point::new(LEFT, 20.0),
                color: t.muted,
                size: Pixels(typography::caption()),
                font: typography::ui(),
                ..Text::default()
            });
            return vec![frame.into_geometry()];
        };
        let sy = if self.compact {
            (sx * self.exaggeration).min(f64::from(plot.height) / (hi - lo))
        } else {
            sx * self.exaggeration
        };
        let x = |s: f64| plot.x + (s * sx) as f32;
        let y = |z: f64| plot.y + plot.height - ((z - lo) * sy) as f32;
        let thin = |c: Color| Stroke::default().with_color(c).with_width(1.0);
        // The stretches the PVIs typed change, under everything (docs/adr/0962).
        for (a, b) in &self.changed {
            let (xa, xb) = (x(*a), x(*b).max(x(*a) + 1.0));
            frame.fill_rectangle(
                Point::new(xa, plot.y),
                Size::new(xb - xa, plot.height),
                Color {
                    a: 0.16,
                    ..t.warning
                },
            );
        }
        let word =
            |frame: &mut canvas::Frame, s: String, at: Point, color: Color, centred: bool| {
                frame.fill_text(Text {
                    content: s,
                    position: at,
                    color,
                    size: Pixels(typography::caption()),
                    font: typography::ui(),
                    align_x: if centred {
                        iced::widget::text::Alignment::Center
                    } else {
                        iced::widget::text::Alignment::Default
                    },
                    ..Text::default()
                });
            };
        // Zoomed in a picture (docs/adr/0937 §3): the grid from the pixels (heights at least 40 px apart, kms 90 px),
        // finer as the chart is laid out larger; the elevations' labels and the bands stay on the part shown.
        let shown = crate::picture::Shown::of(bounds.size());
        let rows = if self.compact {
            0.0
        } else {
            BANDS.len() as f32
        };
        let bands_top = shown.bottom(bands_top, BAND * rows);
        let bands_moved = bands_top < self.bands_top(bounds.height) - 0.5;
        // A canvas writes all its words over all its fills: a backdrop cannot hide a word under it. So the words that
        // would fall on the moved bands, or under the moved band names, are not written (docs/adr/0937 §3).
        let names_x = shown.left(6.0);
        let names_right = if names_x > 6.5 {
            names_x - 4.0 + LEFT - 8.0
        } else {
            f32::NEG_INFINITY
        };
        let above_bands = |top: f32| !bands_moved || top + 15.0 < bands_top;
        let step = crate::picture::step(40.0 / sy);
        let places = crate::picture::decimals(step);
        let labels_x = shown.left(plot.x - 34.0);
        let mut heights = Vec::new();
        let mut z = (lo / step).ceil() * step;
        while z <= hi {
            if shown.has_y(y(z)) {
                frame.stroke(
                    &Path::line(Point::new(plot.x, y(z)), Point::new(x(length), y(z))),
                    thin(t.border),
                );
                heights.push(z);
            }
            z += step;
        }
        let ticks = self.ticks(sx, &shown, plot.x);
        for (s, _) in &ticks {
            frame.stroke(
                &Path::line(
                    Point::new(x(*s), plot.y),
                    Point::new(x(*s), bands_top + BAND * rows),
                ),
                thin(t.border),
            );
        }
        // The terrain, broken where it is off the surface.
        let terrain = Path::new(|b| {
            let mut open = false;
            for p in &self.ground.points {
                match p.z {
                    Some(z) if open && !p.gap => b.line_to(Point::new(x(p.station), y(z))),
                    Some(z) => {
                        b.move_to(Point::new(x(p.station), y(z)));
                        open = true;
                    }
                    None => open = false,
                }
            }
        });
        frame.stroke(
            &terrain,
            Stroke::default().with_color(t.text).with_width(1.3),
        );
        // The PVIs' tangent polygon, dashed, and the design line.
        if self.pvis.len() > 1 {
            let tangents = Path::new(|b| {
                for (i, p) in self.pvis.iter().enumerate() {
                    let at = Point::new(x(p.0), y(p.1));
                    if i == 0 { b.move_to(at) } else { b.line_to(at) }
                }
            });
            frame.stroke(
                &tangents,
                Stroke {
                    line_dash: LineDash {
                        segments: &[4.0, 3.0],
                        offset: 0,
                    },
                    ..thin(t.muted)
                },
            );
        }
        let red = t.danger;
        // What the road crosses (docs/adr/0946): a bridge's deck over the line, a culvert's box under it, the limit
        // dashed between; green where the line keeps it, red where it does not.
        for (name, s, above, z, limit) in &self.crossings {
            let line_z = self.vertical.as_ref().and_then(|v| v.at(*s)).map(|q| q.0);
            let kept = line_z.is_none_or(|lz| {
                if *above {
                    lz <= *limit + 1e-9
                } else {
                    lz >= *limit - 1e-9
                }
            });
            let colour = if kept { t.success } else { t.danger };
            let (cx, half) = (x(*s), 14.0f32);
            if !shown.has_x(cx) {
                continue;
            }
            if *above {
                // The deck: its underside at z, a slab above.
                frame.fill_rectangle(
                    Point::new(cx - half, y(*z) - 6.0),
                    Size::new(2.0 * half, 6.0),
                    Color { a: 0.85, ..t.muted },
                );
            } else {
                // The culvert: a box whose top is z.
                frame.stroke(
                    &Path::rectangle(Point::new(cx - 8.0, y(*z)), Size::new(16.0, 12.0)),
                    Stroke::default().with_color(t.muted).with_width(1.5),
                );
            }
            let dash = Stroke {
                line_dash: LineDash {
                    segments: &[3.0, 2.0],
                    offset: 0,
                },
                ..Stroke::default().with_color(colour).with_width(1.5)
            };
            frame.stroke(
                &Path::line(
                    Point::new(cx - half - 6.0, y(*limit)),
                    Point::new(cx + half + 6.0, y(*limit)),
                ),
                dash,
            );
            frame.stroke(
                &Path::line(Point::new(cx, y(*z)), Point::new(cx, y(*limit))),
                thin(colour),
            );
            let top = if *above { y(*z) - 22.0 } else { y(*z) + 16.0 };
            if above_bands(top) {
                word(&mut frame, name.clone(), Point::new(cx, top), colour, true);
            }
        }
        if let Some(v) = &self.vertical {
            let n = (plot.width as usize).max(50);
            let design = Path::new(|b| {
                for i in 0..=n {
                    let s = v.start + (v.end - v.start) * i as f64 / n as f64;
                    if let Some((z, _, _)) = v.at(s) {
                        let at = Point::new(x(s), y(z));
                        if i == 0 { b.move_to(at) } else { b.line_to(at) }
                    }
                }
            });
            frame.stroke(&design, Stroke::default().with_color(red).with_width(2.0));
            for c in &v.curves {
                curve_marks(&mut frame, c, &x, &y, red);
                // Away from the PVI: under a crest's curve, over a sag's.
                let (hi_z, lo_z) = [c.start[1], c.end[1]]
                    .into_iter()
                    .chain(c.extreme.map(|e| e[1]))
                    .fold((f64::NEG_INFINITY, f64::INFINITY), |(h, l), z| {
                        (h.max(z), l.min(z))
                    });
                let place_y = if c.crest {
                    y(lo_z) + 8.0
                } else {
                    y(hi_z) - 22.0
                };
                let kind = match c.curve {
                    VCurve::Asymmetric { .. } => "asim.",
                    VCurve::Circle { .. } => "R",
                    _ => "par.",
                };
                if above_bands(place_y) {
                    word(
                        &mut frame,
                        format!("{} {kind} K={}", c.pvi, comma(c.k.unwrap_or(0.0), 1)),
                        Point::new(x(0.5 * (c.start[0] + c.end[0])), place_y),
                        red,
                        true,
                    );
                }
            }
        }
        for (i, p) in self.pvis.iter().enumerate() {
            let on = self.chosen == Some(i);
            let mark = Path::circle(Point::new(x(p.0), y(p.1)), if on { 5.0 } else { 3.5 });
            frame.stroke(
                &mark,
                Stroke::default()
                    .with_color(if on { t.accent } else { red })
                    .with_width(1.5),
            );
            if let Some(name) = self.names.get(i).filter(|_| above_bands(y(p.1) - 16.0)) {
                word(
                    &mut frame,
                    name.clone(),
                    Point::new(x(p.0) + 6.0, y(p.1) - 16.0),
                    t.muted,
                    false,
                );
            }
        }
        // The elevations' labels over the drawing, above the bands.
        for z in heights {
            if y(z) < bands_top - 4.0 {
                let moved = labels_x > plot.x - 33.5;
                crate::picture::label(
                    &mut frame,
                    comma(z, places),
                    Point::new(labels_x, y(z) - 7.0),
                    t.muted,
                    false,
                    moved.then_some(t.field.scale_alpha(0.9)),
                );
            }
        }
        // The bands: moved up over the drawing on its own ground when the view is above them.
        let names: &[&str] = if self.compact { &[] } else { &BANDS };
        if bands_moved && !names.is_empty() {
            // Down to the part's bottom: the scrollbar's strip under the bands shows no drawing either.
            let down = (shown.part.y + shown.part.height - bands_top).max(BAND * rows);
            frame.fill(
                &Path::rectangle(
                    Point::new(shown.part.x, bands_top),
                    Size::new(shown.part.width, down),
                ),
                t.field,
            );
        }
        if names_x > 6.5 && !names.is_empty() {
            frame.fill(
                &Path::rectangle(
                    Point::new(names_x - 4.0, bands_top),
                    Size::new(LEFT - 8.0, BAND * rows),
                ),
                t.field,
            );
        }
        for (k, name) in names.iter().enumerate() {
            let top = bands_top + BAND * k as f32;
            frame.stroke(
                &Path::line(Point::new(0.0, top), Point::new(bounds.width, top)),
                thin(t.border),
            );
            word(
                &mut frame,
                (*name).to_owned(),
                Point::new(names_x, top + 3.0),
                if k == 3 { red } else { t.muted },
                false,
            );
        }
        let mut before: Option<f64> = None;
        for (s, km) in ticks.iter().filter(|_| !self.compact) {
            let cx = x(*s);
            let black = self.ground.at(*s);
            let design = self.vertical.as_ref().and_then(|v| v.at(*s)).map(|r| r.0);
            let cells = [
                Some(km.clone()),
                before.map(|b| comma(s - b, 0)),
                black.map(|z| comma(z, 2)),
                design.map(|z| comma(z, 2)),
                design
                    .zip(black)
                    .map(|(r, b)| format!("{}{}", if r >= b { "+" } else { "" }, comma(r - b, 2))),
            ];
            for (k, cell) in cells
                .into_iter()
                .enumerate()
                .filter(|_| cx - 34.0 > names_right)
            {
                if let Some(text) = cell {
                    let color = if k == 3 { red } else { t.text };
                    word(
                        &mut frame,
                        text,
                        Point::new(cx, bands_top + BAND * k as f32 + 3.0),
                        color,
                        true,
                    );
                }
            }
            before = Some(*s);
        }
        // The km of the split views: a line through the plot and the bands, its km and elevations at its foot.
        if let Some(c) = self.cursor.filter(|c| (0.0..=length).contains(c)) {
            let cx = x(c);
            let line = Stroke {
                line_dash: LineDash {
                    segments: &[5.0, 3.0],
                    offset: 0,
                },
                ..thin(t.accent)
            };
            frame.stroke(
                &Path::line(Point::new(cx, plot.y), Point::new(cx, bands_top)),
                Stroke { width: 1.4, ..line },
            );
            for z in [
                self.ground.at(c),
                self.vertical.as_ref().and_then(|v| v.at(c)).map(|r| r.0),
            ]
            .into_iter()
            .flatten()
            {
                frame.fill(&Path::circle(Point::new(cx, y(z)), 3.0), t.accent);
            }
        }
        // The grades between the PVIs.
        let grade_top = bands_top + BAND * 5.0;
        for w in self.pvis.windows(2).filter(|_| !self.compact) {
            let ((s0, z0), (s1, z1)) = (w[0], w[1]);
            if s1 <= s0 {
                continue;
            }
            let g = (z1 - z0) / (s1 - s0);
            frame.stroke(
                &Path::line(
                    Point::new(x(s1), grade_top),
                    Point::new(x(s1), grade_top + BAND),
                ),
                thin(t.muted),
            );
            if x(0.5 * (s0 + s1)) - 48.0 <= names_right {
                continue;
            }
            word(
                &mut frame,
                format!(
                    "{} L={}",
                    kentos_road::profile::grade_text(g).replace('.', ","),
                    comma(s1 - s0, 1)
                ),
                Point::new(x(0.5 * (s0 + s1)), grade_top + 3.0),
                t.text,
                true,
            );
        }
        vec![frame.into_geometry()]
    }
}

/// A curve's start and end, short ticks across the design line.
pub(super) fn curve_marks(
    frame: &mut canvas::Frame,
    c: &CurveReport,
    x: &dyn Fn(f64) -> f32,
    y: &dyn Fn(f64) -> f32,
    color: Color,
) {
    for p in [c.start, c.end] {
        frame.stroke(
            &Path::line(
                Point::new(x(p[0]), y(p[1]) - 6.0),
                Point::new(x(p[0]), y(p[1]) + 6.0),
            ),
            Stroke::default().with_color(color).with_width(1.2),
        );
    }
}

/// A profile's crossings for its chart (docs/adr/0946).
pub(super) fn chart_crossings(d: &ProfileDef) -> Vec<(String, f64, bool, f64, f64)> {
    d.crossings
        .iter()
        .map(|c| {
            let above = c.side == kentos_commands::CrossingSide::Above;
            let limit = if above {
                c.elevation - c.clearance
            } else {
                c.elevation + c.clearance
            };
            (c.name.clone(), c.station, above, c.elevation, limit)
        })
        .collect()
}
