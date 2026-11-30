//! Fotoğrafı düzenle's stage (docs/adr/0887 §5): the layer drawn over the photo. The photo lies on the stage as a sheet
//! on a table, trim marks at its corners; while Kırp is on, the box kept is drawn in the drawing's own grip language
//! (DESIGN.md §8): a filled square at each corner, a diamond at each edge's middle, the thirds faint inside, what is cut
//! away dimmed, and the box's size in pixels beside it as a measure's label. A corner or an edge is dragged, the box
//! moved by its inside, a new one drawn outside it; a ratio holds it to its shape. The stage is laid out at the zoomed
//! picture's size, so the box and its grips stay sharp and the pointer's place is the content's own.

use iced::widget::canvas::{self, Frame, Path, Stroke, Text};
use iced::{Color, Pixels, Point, Rectangle, Renderer, Size, Theme, mouse};
use kentos_ui::theme::{Tokens, typography};

use crate::app::Message;

/// The least share of the photo a box keeps on a side.
const LEAST: f32 = 0.02;
/// How near (logical pixels) a corner or an edge takes the pointer.
const REACH_CORNER: f32 = 11.0;
const REACH_EDGE: f32 = 7.0;

/// A box as shares of the photo shown: left, top, right, bottom (0–1, left < right, top < bottom).
pub(crate) type Shares = [f32; 4];

/// What a drag holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Grab {
    /// A corner (0 top left, 1 top right, 2 bottom right, 3 bottom left).
    Corner(usize),
    /// An edge (0 top, 1 right, 2 bottom, 3 left).
    Edge(usize),
    /// The inside: where it was taken and the box then.
    Move([f32; 2], Shares),
    /// Outside the box: a new one from here.
    New([f32; 2]),
}

/// The box `ratio` (its width per height, in shares) holds, as large as fits centred: a ratio of none, the photo less a
/// tenth's margin.
pub(crate) fn fitted(ratio: Option<f32>) -> Shares {
    let Some(a) = ratio.filter(|a| a.is_finite() && *a > 0.0) else {
        return [0.05, 0.05, 0.95, 0.95];
    };
    let (mut w, mut h) = (0.9, 0.9 / a);
    if h > 0.9 {
        h = 0.9;
        w = 0.9 * a;
    }
    [0.5 - w / 2.0, 0.5 - h / 2.0, 0.5 + w / 2.0, 0.5 + h / 2.0]
}

/// The box from a corner held fixed to the point `to`, held to `ratio` and inside the photo.
fn from_corner(fixed: [f32; 2], to: [f32; 2], ratio: Option<f32>) -> Shares {
    let (dx, dy) = (to[0] - fixed[0], to[1] - fixed[1]);
    let (sx, sy) = (
        if dx < 0.0 { -1.0 } else { 1.0 },
        if dy < 0.0 { -1.0 } else { 1.0 },
    );
    let room_x = if sx > 0.0 { 1.0 - fixed[0] } else { fixed[0] };
    let room_y = if sy > 0.0 { 1.0 - fixed[1] } else { fixed[1] };
    let (mut w, mut h) = (dx.abs().min(room_x), dy.abs().min(room_y));
    if let Some(a) = ratio {
        // The side the pointer leads by, the other from the ratio; both within the room.
        if w / a.max(1e-6) > h {
            h = w / a;
        } else {
            w = h * a;
        }
        let k = (room_x / w.max(1e-6)).min(room_y / h.max(1e-6)).min(1.0);
        (w, h) = (w * k, h * k);
    }
    let (w, h) = (w.max(LEAST), h.max(LEAST));
    let (x1, y1) = (fixed[0] + sx * w, fixed[1] + sy * h);
    sorted([fixed[0], fixed[1], x1, y1])
}

fn sorted([a, b, c, d]: Shares) -> Shares {
    [
        a.min(c).clamp(0.0, 1.0),
        b.min(d).clamp(0.0, 1.0),
        a.max(c).clamp(0.0, 1.0),
        b.max(d).clamp(0.0, 1.0),
    ]
}

/// The box a drag makes with the pointer at `at` (shares), from `rect` as it was when it began.
pub(crate) fn dragged(grab: Grab, rect: Shares, at: [f32; 2], ratio: Option<f32>) -> Shares {
    let [l, t, r, b] = rect;
    let at = [at[0].clamp(0.0, 1.0), at[1].clamp(0.0, 1.0)];
    match grab {
        Grab::Corner(i) => {
            let fixed = [[r, b], [l, b], [l, t], [r, t]][i];
            from_corner(fixed, at, ratio)
        }
        Grab::New(start) => from_corner(start, at, ratio),
        Grab::Move(from, start) => {
            let (w, h) = (start[2] - start[0], start[3] - start[1]);
            let x = (start[0] + at[0] - from[0]).clamp(0.0, 1.0 - w);
            let y = (start[1] + at[1] - from[1]).clamp(0.0, 1.0 - h);
            [x, y, x + w, y + h]
        }
        Grab::Edge(e) => {
            let mut out = rect;
            match e {
                0 => out[1] = at[1].min(b - LEAST),
                1 => out[2] = at[0].max(l + LEAST),
                2 => out[3] = at[1].max(t + LEAST),
                _ => out[0] = at[0].min(r - LEAST),
            }
            // A ratio keeps the shape: the other side grows about its middle, as far as the photo lets it.
            if let Some(a) = ratio {
                if e % 2 == 0 {
                    let h = out[3] - out[1];
                    let cx = (l + r) / 2.0;
                    let w = (h * a).min(2.0 * cx.min(1.0 - cx));
                    let h = w / a;
                    out = if e == 0 {
                        [cx - w / 2.0, b - h, cx + w / 2.0, b]
                    } else {
                        [cx - w / 2.0, t, cx + w / 2.0, t + h]
                    };
                } else {
                    let w = out[2] - out[0];
                    let cy = (t + b) / 2.0;
                    let h = (w / a).min(2.0 * cy.min(1.0 - cy));
                    let w = h * a;
                    out = if e == 1 {
                        [l, cy - h / 2.0, l + w, cy + h / 2.0]
                    } else {
                        [r - w, cy - h / 2.0, r, cy + h / 2.0]
                    };
                }
            }
            sorted(out)
        }
    }
}

/// What the pointer at `p` (logical pixels) takes of `rect` drawn at `shown`.
pub(crate) fn grab_at(shown: Rectangle, rect: Shares, p: Point) -> Grab {
    let px = |s: Shares| {
        [
            shown.x + s[0] * shown.width,
            shown.y + s[1] * shown.height,
            shown.x + s[2] * shown.width,
            shown.y + s[3] * shown.height,
        ]
    };
    let [l, t, r, b] = px(rect);
    let share = [
        ((p.x - shown.x) / shown.width).clamp(0.0, 1.0),
        ((p.y - shown.y) / shown.height).clamp(0.0, 1.0),
    ];
    for (i, (x, y)) in [(l, t), (r, t), (r, b), (l, b)].into_iter().enumerate() {
        if (p.x - x).abs() <= REACH_CORNER && (p.y - y).abs() <= REACH_CORNER {
            return Grab::Corner(i);
        }
    }
    let along_x = p.x >= l && p.x <= r;
    let along_y = p.y >= t && p.y <= b;
    if along_x && (p.y - t).abs() <= REACH_EDGE {
        return Grab::Edge(0);
    }
    if along_y && (p.x - r).abs() <= REACH_EDGE {
        return Grab::Edge(1);
    }
    if along_x && (p.y - b).abs() <= REACH_EDGE {
        return Grab::Edge(2);
    }
    if along_y && (p.x - l).abs() <= REACH_EDGE {
        return Grab::Edge(3);
    }
    if along_x && along_y {
        Grab::Move(share, rect)
    } else {
        Grab::New(share)
    }
}

/// The layer over the photo.
pub(crate) struct Stage {
    /// Where the photo is drawn on the stage.
    pub shown: Rectangle,
    /// The box kept, while Kırp is on.
    pub crop: Option<Shares>,
    /// The box's width per height, in shares; none: free.
    pub ratio: Option<f32>,
    /// The photo's size now, in its own pixels (the box's label).
    pub size: (u32, u32),
    /// What a box drawn says.
    pub on_box: fn(Shares) -> Message,
    /// Said once the stage is drawn past the shown copy's own pixels (zoomed in): a larger copy is wanted.
    pub detail: Option<Message>,
}

impl canvas::Program<Message> for Stage {
    /// The drag under way.
    type State = Option<Grab>;

    fn update(
        &self,
        grab: &mut Option<Grab>,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        // Zoomed past the shown copy: the larger one is asked for on the next quiet event (never a press: a crop
        // begins there).
        if let (Some(m), None) = (&self.detail, *grab) {
            if matches!(
                event,
                iced::Event::Window(_)
                    | iced::Event::Mouse(
                        mouse::Event::CursorMoved { .. } | mouse::Event::WheelScrolled { .. }
                    )
            ) {
                return Some(canvas::Action::publish(m.clone()));
            }
        }
        let rect = self.crop?;
        match event {
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let p = cursor.position_in(bounds)?;
                let g = grab_at(self.shown, rect, p);
                *grab = Some(g);
                let start = match g {
                    Grab::New(s) => [s[0], s[1], s[0], s[1]],
                    _ => rect,
                };
                Some(canvas::Action::publish((self.on_box)(start)).and_capture())
            }
            iced::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let g = (*grab)?;
                let p = cursor.position_in(bounds)?;
                let at = [
                    (p.x - self.shown.x) / self.shown.width,
                    (p.y - self.shown.y) / self.shown.height,
                ];
                Some(
                    canvas::Action::publish((self.on_box)(dragged(g, rect, at, self.ratio)))
                        .and_capture(),
                )
            }
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                grab.take()?;
                Some(canvas::Action::capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _grab: &Option<Grab>,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let t = Tokens::of(theme);
        let mut frame = Frame::new(renderer, bounds.size());
        let s = self.shown;
        // The trim marks: an L outside each corner, as a sheet's.
        let (gap, arm) = (5.0, 14.0);
        let marks = Stroke::default().with_width(1.0).with_color(t.muted);
        for (x, y, sx, sy) in [
            (s.x, s.y, -1.0, -1.0),
            (s.x + s.width, s.y, 1.0, -1.0),
            (s.x + s.width, s.y + s.height, 1.0, 1.0),
            (s.x, s.y + s.height, -1.0, 1.0),
        ] {
            frame.stroke(
                &Path::line(
                    Point::new(x + sx * gap, y),
                    Point::new(x + sx * (gap + arm), y),
                ),
                marks,
            );
            frame.stroke(
                &Path::line(
                    Point::new(x, y + sy * gap),
                    Point::new(x, y + sy * (gap + arm)),
                ),
                marks,
            );
        }
        let Some([x0, y0, x1, y1]) = self.crop else {
            return vec![frame.into_geometry()];
        };
        let (l, r) = (s.x + x0 * s.width, s.x + x1 * s.width);
        let (top, bot) = (s.y + y0 * s.height, s.y + y1 * s.height);
        // What is cut away, under the stage's own ground.
        let dim = Color {
            a: 0.62,
            ..t.window
        };
        for (x, y, w, h) in [
            (s.x, s.y, s.width, top - s.y),
            (s.x, bot, s.width, s.y + s.height - bot),
            (s.x, top, l - s.x, bot - top),
            (r, top, s.x + s.width - r, bot - top),
        ] {
            if w > 0.5 && h > 0.5 {
                frame.fill_rectangle(Point::new(x, y), Size::new(w, h), dim);
            }
        }
        // The thirds, faint.
        let thirds = Stroke::default().with_width(1.0).with_color(Color {
            a: 0.45,
            ..t.accent
        });
        for k in [1.0 / 3.0, 2.0 / 3.0] {
            let x = l + (r - l) * k;
            let y = top + (bot - top) * k;
            frame.stroke(&Path::line(Point::new(x, top), Point::new(x, bot)), thirds);
            frame.stroke(&Path::line(Point::new(l, y), Point::new(r, y)), thirds);
        }
        frame.stroke(
            &Path::rectangle(Point::new(l, top), Size::new(r - l, bot - top)),
            Stroke::default().with_width(1.5).with_color(t.accent),
        );
        // The grips: squares at the corners, diamonds at the edges' middles (DESIGN.md §8).
        let grip = Stroke::default().with_width(1.5).with_color(t.accent);
        let half = 4.0;
        for (x, y) in [(l, top), (r, top), (r, bot), (l, bot)] {
            let square = Path::rectangle(Point::new(x - half, y - half), Size::new(8.0, 8.0));
            frame.fill(&square, t.accent);
        }
        let (mx, my) = ((l + r) / 2.0, (top + bot) / 2.0);
        for (x, y) in [(mx, top), (r, my), (mx, bot), (l, my)] {
            let diamond = Path::new(|p| {
                p.move_to(Point::new(x, y - 5.0));
                p.line_to(Point::new(x + 5.0, y));
                p.line_to(Point::new(x, y + 5.0));
                p.line_to(Point::new(x - 5.0, y));
                p.close();
            });
            frame.fill(&diamond, t.field);
            frame.stroke(&diamond, grip);
        }
        // The box's size as a measure's label: below its right corner, inside the stage.
        let (w, h) = self.size;
        let words = format!(
            "{} × {} piksel",
            ((x1 - x0) * w as f32).round() as u32,
            ((y1 - y0) * h as f32).round() as u32
        );
        let size = typography::caption();
        let lw = words.chars().count() as f32 * size * 0.56 + 12.0;
        let lh = size + 9.0;
        let lx = (r - lw).clamp(0.0, bounds.width - lw);
        let ly = if bot + 8.0 + lh <= bounds.height {
            bot + 8.0
        } else {
            (bot - lh - 8.0).max(0.0)
        };
        let tag = Path::rounded_rectangle(Point::new(lx, ly), Size::new(lw, lh), 4.0.into());
        frame.fill(&tag, t.popover);
        frame.stroke(&tag, Stroke::default().with_width(1.0).with_color(t.accent));
        frame.fill_text(Text {
            content: words,
            position: Point::new(lx + lw / 2.0, ly + lh / 2.0),
            color: t.text,
            size: Pixels(size),
            font: typography::ui(),
            align_x: iced::widget::text::Alignment::Center,
            align_y: iced::alignment::Vertical::Center,
            ..Text::default()
        });
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        grab: &Option<Grab>,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        let (Some(rect), Some(p)) = (self.crop, cursor.position_in(bounds)) else {
            return mouse::Interaction::default();
        };
        match grab.unwrap_or_else(|| grab_at(self.shown, rect, p)) {
            Grab::Corner(0 | 2) => mouse::Interaction::ResizingDiagonallyDown,
            Grab::Corner(_) => mouse::Interaction::ResizingDiagonallyUp,
            Grab::Edge(0 | 2) => mouse::Interaction::ResizingVertically,
            Grab::Edge(_) => mouse::Interaction::ResizingHorizontally,
            Grab::Move(..) => mouse::Interaction::Grab,
            Grab::New(_) => mouse::Interaction::Crosshair,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Shares, b: Shares) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5)
    }

    #[test]
    fn a_ratio_fits_the_largest_centred_box() {
        assert!(close(fitted(None), [0.05, 0.05, 0.95, 0.95]));
        assert!(close(fitted(Some(1.0)), [0.05, 0.05, 0.95, 0.95]));
        // Twice as wide as tall: the width leads.
        assert!(close(fitted(Some(2.0)), [0.05, 0.275, 0.95, 0.725]));
        // Twice as tall as wide: the height leads.
        assert!(close(fitted(Some(0.5)), [0.275, 0.05, 0.725, 0.95]));
    }

    #[test]
    fn a_corner_drag_keeps_the_opposite_corner_and_the_ratio_inside_the_photo() {
        let rect = [0.2, 0.2, 0.6, 0.6];
        // The bottom right corner, free: the box follows the pointer.
        assert!(close(
            dragged(Grab::Corner(2), rect, [0.8, 0.5], None),
            [0.2, 0.2, 0.8, 0.5]
        ));
        // Held square: the side the pointer leads by.
        assert!(close(
            dragged(Grab::Corner(2), rect, [0.8, 0.5], Some(1.0)),
            [0.2, 0.2, 0.8, 0.8]
        ));
        // Past the photo, held square: as large as the room lets it.
        assert!(close(
            dragged(Grab::Corner(2), rect, [1.4, 1.2], Some(1.0)),
            [0.2, 0.2, 1.0, 1.0]
        ));
        // The top left dragged past the fixed corner: the box turns over, still sorted.
        assert!(close(
            dragged(Grab::Corner(0), rect, [0.9, 0.7], None),
            [0.6, 0.6, 0.9, 0.7]
        ));
    }

    #[test]
    fn an_edge_moves_its_side_and_the_inside_moves_the_box_within_the_photo() {
        let rect = [0.2, 0.2, 0.6, 0.6];
        assert!(close(
            dragged(Grab::Edge(1), rect, [0.9, 0.0], None),
            [0.2, 0.2, 0.9, 0.6]
        ));
        // Held square, the right edge out: it grows about its middle.
        assert!(close(
            dragged(Grab::Edge(1), rect, [0.8, 0.0], Some(1.0)),
            [0.2, 0.1, 0.8, 0.7]
        ));
        // Moved past the right edge: held inside.
        assert!(close(
            dragged(Grab::Move([0.4, 0.4], rect), rect, [0.9, 0.5], None),
            [0.6, 0.3, 1.0, 0.7]
        ));
    }

    #[test]
    fn the_pointer_takes_a_corner_an_edge_the_inside_or_draws_anew() {
        let shown = Rectangle::new(Point::new(100.0, 50.0), Size::new(400.0, 200.0));
        let rect = [0.25, 0.25, 0.75, 0.75];
        assert_eq!(
            grab_at(shown, rect, Point::new(203.0, 98.0)),
            Grab::Corner(0)
        );
        assert_eq!(
            grab_at(shown, rect, Point::new(300.0, 201.0)),
            Grab::Edge(2)
        );
        assert!(matches!(
            grab_at(shown, rect, Point::new(300.0, 150.0)),
            Grab::Move(..)
        ));
        assert!(matches!(
            grab_at(shown, rect, Point::new(120.0, 60.0)),
            Grab::New(_)
        ));
    }
}
