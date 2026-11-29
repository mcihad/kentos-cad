//! The volume window's chart (volume_window.rs re-exports it).

use super::*;

impl canvas::Program<Message> for Departures<'_> {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let t = Tokens::of(theme);
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let caption = |frame: &mut canvas::Frame, words: String, p: Point, color: Color| {
            frame.fill_text(Text {
                content: words,
                position: p,
                color,
                size: Pixels(typography::caption()),
                font: typography::ui(),
                ..Text::default()
            });
        };
        let colours = [
            t.accent,
            Color::from_rgb8(0xea, 0x58, 0x0c),
            Color::from_rgb8(0x16, 0xa3, 0x4a),
            Color::from_rgb8(0x93, 0x33, 0xea),
            t.danger,
        ];
        let s1 = self
            .traces
            .iter()
            .flat_map(|r| r.plan.last().map(|p| p.0))
            .fold(1.0, f64::max);
        let top_plan = self
            .traces
            .iter()
            .flat_map(|r| r.plan.iter().map(|p| p.1))
            .fold(0.05, f64::max)
            * 1.1;
        let top_z = self
            .traces
            .iter()
            .flat_map(|r| r.height.iter().filter_map(|p| p.1.map(f64::abs)))
            .fold(0.05, f64::max)
            * 1.1;
        let (left, right, top, gap) = (64.0f64, 12.0f64, 18.0f64, 22.0f64);
        let usable = bounds.height as f64 - top - 22.0 - gap;
        let band = usable / 2.0;
        let width = bounds.width as f64 - left - right;
        let x = |s: f64| (left + s / s1 * width) as f32;
        // The plan band: 0 at its bottom; the height band: 0 in its middle.
        let y_plan = |v: f64| (top + band - v / top_plan * band) as f32;
        let z0 = top + band + gap + band / 2.0;
        let y_z = |v: f64| (z0 - v / top_z * band / 2.0) as f32;
        let grid = Stroke::default()
            .with_color(Color {
                a: 0.35,
                ..t.border
            })
            .with_width(1.0);
        let axis = Stroke::default().with_color(t.muted).with_width(1.0);
        frame.stroke(
            &Path::line(
                Point::new(x(0.0), y_plan(0.0)),
                Point::new(x(s1), y_plan(0.0)),
            ),
            axis,
        );
        frame.stroke(
            &Path::line(Point::new(x(0.0), z0 as f32), Point::new(x(s1), z0 as f32)),
            axis,
        );
        for (v, y) in [
            (top_plan / 1.1, y_plan(top_plan / 1.1)),
            (top_z / 1.1, y_z(top_z / 1.1)),
            (-top_z / 1.1, y_z(-top_z / 1.1)),
        ] {
            frame.stroke(
                &Path::line(Point::new(x(0.0), y), Point::new(x(s1), y)),
                grid,
            );
            caption(
                &mut frame,
                format!("{} m", grouped(v, if v.abs() < 1.0 { 2 } else { 1 })),
                Point::new(4.0, y - 7.0),
                t.muted,
            );
        }
        caption(
            &mut frame,
            "Planda uzaklık".into(),
            Point::new(left as f32 + 6.0, top as f32 - 16.0),
            t.muted,
        );
        caption(
            &mut frame,
            "Kot farkı".into(),
            Point::new(left as f32 + 6.0, (top + band + gap) as f32 - 16.0),
            t.muted,
        );
        // The tolerance, dashed, in the plan band.
        let dashed = Stroke {
            line_dash: canvas::LineDash {
                segments: &[4.0, 4.0],
                offset: 0,
            },
            ..Stroke::default().with_color(t.muted).with_width(1.0)
        };
        frame.stroke(
            &Path::line(
                Point::new(x(0.0), y_plan(0.01)),
                Point::new(x(s1), y_plan(0.01)),
            ),
            dashed,
        );
        for (i, r) in self.traces.iter().enumerate() {
            let colour = colours[i % colours.len()];
            let line = Path::new(|b| {
                for (k, (s, d)) in r.plan.iter().enumerate() {
                    let p = Point::new(x(*s), y_plan(d.min(top_plan)));
                    if k == 0 { b.move_to(p) } else { b.line_to(p) }
                }
            });
            frame.stroke(&line, Stroke::default().with_color(colour).with_width(1.6));
            let z = Path::new(|b| {
                let mut on = false;
                for (s, dz) in &r.height {
                    match dz {
                        Some(v) => {
                            let p = Point::new(x(*s), y_z(*v));
                            if on {
                                b.line_to(p)
                            } else {
                                b.move_to(p)
                            }
                            on = true;
                        }
                        None => on = false,
                    }
                }
            });
            frame.stroke(&z, Stroke::default().with_color(colour).with_width(1.6));
        }
        let base = bounds.height - 18.0;
        let mut lx = left as f32;
        for (i, r) in self.traces.iter().enumerate() {
            let colour = colours[i % colours.len()];
            frame.fill_rectangle(
                Point::new(lx, base + 5.0),
                iced::Size::new(14.0, 3.0),
                colour,
            );
            caption(
                &mut frame,
                r.name.clone(),
                Point::new(lx + 18.0, base),
                t.text,
            );
            lx += 18.0 + 6.4 * r.name.chars().count() as f32 + 24.0;
        }
        caption(
            &mut frame,
            "Kesikli: 1 cm tolerans · yatay: alternatifin istasyonu".into(),
            Point::new(lx, base),
            t.muted,
        );
        vec![frame.into_geometry()]
    }
}

/// The ledger drawn (docs/adr/0949): each group's cut above and fill below the axis with their shares; beside, the cut's
/// and the fill's concentration along the road against the even spread.
pub(super) struct Book<'a> {
    pub(super) read: &'a kentos_commands::VolumeLedgerRead,
}

/// The approvals drawn (docs/adr/0950): each approval's cut and fill as a step from the one before, standing ones
/// filled, ended ones hollow and revoked ones crossed; today after them.
pub(super) struct Approvals<'a> {
    pub(super) read: &'a kentos_commands::VolumeHistoryRead,
}
