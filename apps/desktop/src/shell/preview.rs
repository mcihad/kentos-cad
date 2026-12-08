//! What the running tool shows over the drawing (docs/adr/0021, ADR 0018
//! “Önizleme”): its draft on a canvas layer above KentOS's wgpu drawing
//! area, the measurement tag below-right of the cursor and the value field
//! above-right of it, as widgets.
//!
//! The web draws the same things on its overlay canvas, apart from the
//! document's GPU layers (`PathTool.draw`, `drawTag`, `CursorInput`). The
//! draft changes with every pointer move and holds a few points, so it is
//! not a scene part: the wgpu scene is rebuilt only when the document changes
//! (ADR 0019), and the tag and the field need text, which the pipeline does
//! not draw yet (REN-12). World points become screen points through the
//! float64 camera; the float32 canvas gets only screen offsets.
//!
//! The camera is the one the drawing area shows at that frame (docs/adr/9251):
//! while the wheel turns or the middle button pans, the area draws with its
//! live camera and the app builds nothing (viewport/live.rs). The draft and the
//! marks read that camera whenever they draw, so a line, a polyline or a wall
//! being drawn stays on the screen through the whole gesture, its lines one
//! pixel wide. Before, they waited for the view to settle: the owner could not
//! see what they were drawing while they zoomed.

use iced::widget::canvas::{self, LineDash, Path, Stroke};
use iced::widget::{Space, canvas as canvas_widget, column, container, row, stack, text};
use iced::{Color, Element, Fill, Point, Rectangle, Renderer, Theme, Vector, border, mouse};

use kentos_commands::DrawingFont;
use kentos_interaction::{MarkerShape, Preview, Tone, Vec2};
use kentos_render_wgpu::Camera;
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::beside_clear_of;

use crate::app::Message;
use crate::marks::Marks;
use crate::viewport::follow::{Follow, Follows};
use crate::viewport::live::LiveView;

/// A preview label's halo, logical pixels (the map's marks').
const LABEL_HALO: f32 = 1.5;

/// The value field as it shows: what is typed, where, what can be typed,
/// the lock the number is for and the locks held (docs/adr/0166 §6).
pub struct FieldView<'a> {
    pub text: &'a str,
    pub token: u64,
    pub at: Vec2,
    pub hint: String,
    /// Uzunluk, Açı or Semt, Sapma: the lock the number is for; a tool's setting (Kalınlık, Hiza, docs/adr/8018);
    /// none for a point.
    pub label: Option<&'a str>,
    /// The locks held, as the chips say them; the first is the length's when `length_first`.
    pub locks: Vec<String>,
    pub length_first: bool,
}

/// The layer over the drawing area: the selection box and the snap marker
/// (marks.rs, docs/adr/0029), the draft, the tag and the value field, and
/// the digitizing locks' tag above-left of the cursor (docs/adr/0166 §6).
/// Always present, empty when there is nothing to show, so the drawing
/// area keeps its place in the widget tree (and its gesture state).
///
/// `camera` is the one it is built for; `live`, the drawing area's live camera
/// (viewport/live.rs). While the wheel turns or the middle button pans, the
/// area draws with that camera and the app builds nothing: the marks and the
/// draft read it whenever they draw, and the cards beside a place of the
/// drawing go with that place (docs/adr/9251). A tool's preview is on every
/// frame of a gesture, where the scene of the same frame puts it. None in
/// Büyüteç's window, which draws with its own camera.
pub fn layer<'a>(
    camera: &Camera,
    live: Option<&LiveView>,
    mut marks: Marks,
    preview: Option<Preview>,
    field: Option<FieldView<'a>>,
    lock_tag: Option<(String, Vec2)>,
    font: DrawingFont,
) -> Element<'a, Message> {
    let screen = |p: Vec2| {
        let [x, y] = camera.world_to_screen(p);
        Point::new(x as f32, y as f32)
    };
    // A card beside a place of the drawing goes with it while a gesture moves the view, at its own size.
    let pinned = |at: Vec2, card: Element<'a, Message>| -> Element<'a, Message> {
        match live {
            Some(live) => Follow::new(*camera, live.clone(), Follows::Pinned(at), card).into(),
            None => card,
        }
    };
    marks.live = live.cloned();
    // Where the snap marker stands on the screen: its name above-right of it is kept clear of the tag.
    let snapped_at = marks.snap.as_ref().map(|hit| screen(hit.point));
    let mut layers: Vec<Element<'a, Message>> = Vec::new();
    // The snap colour of the drawing (`--canvas-snap`): a corner's reach is drawn in it.
    let snap = marks.colors.snap;
    let halo = marks.colors.halo;
    let pointer = marks
        .crosshair
        .take()
        .map(|crosshair| crate::marks::PointerMark {
            crosshair,
            colors: marks.colors,
        });
    if !marks.is_empty() {
        layers.push(canvas_widget(marks).width(Fill).height(Fill).into());
    }
    if let Some(preview) = preview {
        let tag = preview.tag.clone();
        let tag_tone = preview.tag_tone;
        layers.push(
            canvas_widget(Draft {
                preview,
                camera: *camera,
                live: live.cloned(),
                snap,
                font,
                halo,
            })
            .width(Fill)
            .height(Fill)
            .into(),
        );
        if let Some(tag) = tag {
            // Below right of the cursor; on its other side where the drawing's
            // edge would cut the tag off. Turned above, it keeps off the snap
            // marker's name, else goes left of the cursor (docs/adr/9407
            // decision 49).
            let at = screen(tag.at);
            let clear = snapped_at.map_or(0.0, |s| {
                (at.y - s.y + crate::marks::snap_name_reach() + 2.0).max(0.0)
            });
            layers.push(pinned(
                tag.at,
                beside_clear_of(
                    measurement(tag.lines, tag_tone, snap),
                    Point::new(at.x.round(), at.y.round()),
                    Vector::new(16.0, 16.0),
                    clear,
                ),
            ));
        }
    }
    if let Some((label, world)) = lock_tag {
        // Above left of the cursor: the value field is above right of it, the tool's tag below right.
        let at = screen(world);
        layers.push(pinned(
            world,
            kentos_ui::widget::beside_above_left(
                measurement(vec![label], Tone::Snap, snap),
                Point::new(at.x.round(), at.y.round()),
                Vector::new(16.0, 16.0),
            ),
        ));
    }
    // Above dimension/text masks; editable value fields stay above the CAD pointer.
    if let Some(pointer) = pointer {
        layers.push(canvas_widget(pointer).width(Fill).height(Fill).into());
    }
    if let Some(field) = field {
        // Above right of the cursor, its foot clear of the tag below right of
        // it however many locks it lists; left of it near the drawing's right
        // edge, lower near its top, never outside it (the web's
        // `besidePointer`, DESIGN.md §7.4.2).
        let world = field.at;
        let at = screen(world);
        layers.push(pinned(
            world,
            kentos_ui::widget::beside_above_right(
                value_field(field, snap),
                Point::new(at.x.round(), at.y.round()),
                Vector::new(18.0, 8.0),
            ),
        ));
    }
    if layers.is_empty() {
        return Space::new().width(Fill).height(Fill).into();
    }
    stack(layers).width(Fill).height(Fill).into()
}

/// The measurement beside the cursor: length and bearing, or the arc's
/// radius and length, and the area once there are three corners; in the
/// danger colour where it names what goes (a vertex to remove).
fn measurement<'a>(lines: Vec<String>, tone: Tone, snap: Color) -> Element<'a, Message> {
    // The point calculator's readings are in the drawing's snap colour.
    let color = move |t: &Tokens| match tone {
        Tone::Danger => t.danger,
        Tone::Snap => snap,
        Tone::Accent => t.accent,
    };
    let lines = column(lines.into_iter().map(|line| {
        text(line)
            .font(typography::ui_strong())
            .size(typography::caption())
            .style(move |theme: &Theme| text::Style {
                color: Some(color(&Tokens::of(theme))),
            })
            .into()
    }))
    .spacing(1);
    container(lines)
        .padding([3, 6])
        .style(move |theme: &Theme| {
            let t = Tokens::of(theme);
            container::Style {
                background: Some(t.popover.scale_alpha(0.92).into()),
                border: border::width(1).color(color(&t)),
                ..container::Style::default()
            }
        })
        .into()
}

/// The value field: what is typed so far with a
/// caret, and what can be typed (`hint`, in the project's axes); in a
/// lock's field its name before it, and the locks held as chips under it,
/// each with its × (docs/adr/0166 §6).
fn value_field<'a>(field: FieldView<'a>, snap: Color) -> Element<'a, Message> {
    let FieldView {
        text: value,
        token,
        hint,
        label,
        locks,
        length_first,
        ..
    } = field;
    let input = kentos_ui::widget::text_field("", value)
        .id(crate::input::field_widget_id(token))
        .on_input(move |text| Message::CursorValueInput {
            token,
            text,
            pasted: false,
        })
        .on_paste(move |text| Message::CursorValueInput {
            token,
            text,
            pasted: true,
        })
        .on_submit(Message::CursorValueSubmit(token))
        .font(typography::mono())
        .size(typography::body())
        .width(typography::scaled(170.0));
    let hint = text(hint)
        .size(typography::caption() - 1.0)
        .style(|theme: &Theme| text::Style {
            color: Some(Tokens::of(theme).muted),
        });
    let input: Element<'a, Message> = match label {
        Some(name) => row![
            container(
                text(name)
                    .font(typography::ui_strong())
                    .size(typography::caption())
                    .style(|theme: &Theme| text::Style {
                        color: Some(Tokens::of(theme).accent),
                    })
            )
            .padding([0, 2]),
            input
        ]
        .spacing(4)
        .align_y(iced::Center)
        .into(),
        None => input.into(),
    };
    let chips = (!locks.is_empty()).then(|| {
        iced::widget::Row::with_children(
            locks
                .into_iter()
                .enumerate()
                .map(|(i, words)| lock_chip(words, i == 0 && length_first, snap)),
        )
        .spacing(4)
        .wrap()
    });
    let mut body = column![input].spacing(2);
    if let Some(chips) = chips {
        body = body.push(container(chips).padding([3, 0]));
    }
    container(body.push(container(hint).padding([2, 2])))
        .padding(4)
        .style(|theme: &Theme| {
            let t = Tokens::of(theme);
            container::Style {
                background: Some(t.popover.into()),
                border: border::rounded(kentos_ui::theme::shape::radius(4.0))
                    .width(1)
                    .color(t.accent.scale_alpha(0.6)),
                shadow: iced::Shadow {
                    color: Color::BLACK.scale_alpha(0.3),
                    offset: iced::Vector::new(0.0, 2.0),
                    blur_radius: 8.0,
                },
                ..container::Style::default()
            }
        })
        .into()
}

/// A lock held, as a chip in the snap colour: the lock, its words, and a ×
/// that lets it go (the length's or the direction's).
fn lock_chip<'a>(words: String, length: bool, snap: Color) -> Element<'a, Message> {
    let drop = iced::widget::button(
        kentos_ui::icon::icon(kentos_ui::icon::Icon::Close)
            .size(11.0)
            .tone(kentos_ui::icon::Tone::Muted),
    )
    .padding(kentos_ui::theme::metrics::icon_small(11.0))
    .style(kentos_ui::style::button::ghost)
    .on_press(Message::DropLock(length));
    container(
        row![
            kentos_ui::icon::icon(crate::icons::from_web(Some("lock")))
                .size(11.0)
                .color(snap),
            text(words)
                .font(typography::mono())
                .size(typography::caption()),
            drop
        ]
        .spacing(4)
        .align_y(iced::Center),
    )
    .padding([0, 2])
    .height(typography::scaled(20.0))
    .align_y(iced::Center)
    .style(move |theme: &Theme| container::Style {
        text_color: Some(Tokens::of(theme).text),
        border: border::rounded(kentos_ui::theme::shape::radius(3.0))
            .width(1)
            .color(snap),
        ..container::Style::default()
    })
    .into()
}

/// The draft's lines, in the accent colour, and
/// the parts a tool gives another tone: what a trim takes away in the danger
/// colour, a corner's reach in the snap colour (docs/adr/0047).
struct Draft {
    preview: Preview,
    /// The camera the preview was built for: the app's.
    camera: Camera,
    /// The drawing area's live camera, read when the draft draws (docs/adr/9251): while a gesture moves the view the
    /// draft stands where the scene of the same frame puts its points, its lines one pixel wide.
    live: Option<LiveView>,
    snap: Color,
    /// The drawing's face and the drawing area's colour: texts to come are drawn in them (docs/adr/0175 §3).
    font: DrawingFont,
    halo: Color,
}

impl Draft {
    /// The camera the draft draws with now: the area's live one, else the one it was built for.
    fn shown(&self) -> Camera {
        self.live.as_ref().map_or(self.camera, LiveView::camera)
    }
}

/// A world point on the screen of `camera`.
fn screen_of(camera: &Camera, p: Vec2) -> Point {
    let [x, y] = camera.world_to_screen(p);
    Point::new(x as f32, y as f32)
}

/// A line through world points on the screen of `camera`; none for fewer than two.
fn path_of(camera: &Camera, points: &[Vec2], closed: bool) -> Option<Path> {
    (points.len() >= 2).then(|| {
        Path::new(|b| {
            b.move_to(screen_of(camera, points[0]));
            for p in &points[1..] {
                b.line_to(screen_of(camera, *p));
            }
            if closed {
                b.close();
            }
        })
    })
}

impl canvas::Program<Message> for Draft {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let tokens = Tokens::of(theme);
        let accent = tokens.accent;
        let tone = |t: Tone| match t {
            Tone::Accent => accent,
            Tone::Danger => tokens.danger,
            Tone::Snap => self.snap,
        };
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        // The camera this frame of the area is drawn with (docs/adr/9251): a gesture's live one while it runs.
        let camera = self.shown();
        let screen = |p: Vec2| screen_of(&camera, p);
        let path = |points: &[Vec2], closed: bool| path_of(&camera, points, closed);
        let dashed = |segments: &'static [f32]| Stroke {
            line_dash: LineDash {
                segments,
                offset: 0,
            },
            ..Stroke::default().with_color(accent).with_width(1.0)
        };
        // Filled areas under the lines: a corridor, a
        // donut; holes left out (even-odd), outlined solid (docs/adr/0057) or
        // dashed, as the region a hatch will fill (docs/adr/0062).
        for area in &self.preview.areas {
            let rings: Vec<Path> = area.rings.iter().filter_map(|r| path(r, true)).collect();
            if rings.is_empty() {
                continue;
            }
            let shape = Path::new(|b| {
                for ring in &area.rings {
                    if let Some((first, rest)) = ring.split_first() {
                        b.move_to(screen(*first));
                        for p in rest {
                            b.line_to(screen(*p));
                        }
                        b.close();
                    }
                }
            });
            frame.fill(
                &shape,
                canvas::Fill {
                    style: canvas::Style::Solid(tone(area.fill_tone).scale_alpha(area.fill)),
                    rule: canvas::fill::Rule::EvenOdd,
                },
            );
            let dash = area.dash.unwrap_or_default();
            for ring in &rings {
                frame.stroke(
                    ring,
                    Stroke {
                        line_dash: LineDash {
                            segments: if area.dash.is_some() { &dash } else { &[] },
                            offset: 0,
                        },
                        ..Stroke::default().with_color(accent).with_width(area.width)
                    },
                );
            }
        }
        // A hatch's lines to come, faint (docs/adr/0062).
        if !self.preview.hatch.is_empty() {
            let lines = Path::new(|b| {
                for [p, q] in &self.preview.hatch {
                    b.move_to(screen(*p));
                    b.line_to(screen(*q));
                }
            });
            frame.stroke(
                &lines,
                Stroke::default()
                    .with_color(accent.scale_alpha(0.6))
                    .with_width(1.0),
            );
        }
        // The closed shape once it has three corners: dashed, lightly filled.
        if let Some(ring) = self.preview.ring.as_deref().and_then(|r| path(r, true)) {
            frame.fill(&ring, accent.scale_alpha(0.08));
            frame.stroke(&ring, dashed(&[4.0, 4.0]));
        }
        if let Some(path) = path(&self.preview.path, false) {
            frame.stroke(&path, Stroke::default().with_color(accent).with_width(1.0));
        }
        for [a, b] in &self.preview.guides {
            if let Some(guide) = path(&[*a, *b], false) {
                frame.stroke(&guide, dashed(&[2.0, 3.0]));
            }
        }
        // The circle, the arc or the rectangle a tool would write, and its guides
        // (docs/adr/0032): as the web's `strokePath` draws them.
        for line in &self.preview.strokes {
            let Some(path) = path(&line.pts, line.closed) else {
                continue;
            };
            let dash = line.dash.unwrap_or_default();
            let stroke = Stroke {
                line_dash: LineDash {
                    segments: if line.dash.is_some() { &dash } else { &[] },
                    offset: 0,
                },
                ..Stroke::default()
                    .with_color(tone(line.tone))
                    .with_width(line.width)
            };
            frame.stroke(&path, stroke);
        }
        // A corner found under the cursor, a vertex to add or remove: 2 px marks
        // (docs/adr/0047); Böl's points to come and a perpendicular's right
        // angle: 1 px, where the point falls (docs/adr/0057).
        for m in &self.preview.markers {
            let at = screen(m.at);
            let (x, y) = (at.x.round() + 0.5, at.y.round() + 0.5);
            let mark = Path::new(|b| match m.shape {
                MarkerShape::Ring(r) => b.circle(Point::new(x, y), r),
                MarkerShape::Cross(h) => {
                    b.move_to(Point::new(x - h, y - h));
                    b.line_to(Point::new(x + h, y + h));
                    b.move_to(Point::new(x + h, y - h));
                    b.line_to(Point::new(x - h, y + h));
                }
                MarkerShape::Plus(h) => {
                    b.move_to(Point::new(x - h, y));
                    b.line_to(Point::new(x + h, y));
                    b.move_to(Point::new(x, y - h));
                    b.line_to(Point::new(x, y + h));
                }
                MarkerShape::Circle(r) => b.circle(at, r),
                // Filled below; their outline in the halo's colour (docs/adr/0209 §10).
                MarkerShape::Dot(r) => b.circle(at, r),
                MarkerShape::Numbered(_) => b.circle(at, 8.0),
                MarkerShape::Square(h) => {
                    b.rectangle(Point::new(x - h, y - h), iced::Size::new(2.0 * h, 2.0 * h))
                }
                MarkerShape::RightAngle { along, up } => {
                    // The web's `drawRightAngle`: 8 px along each side, on screen.
                    let unit = |to: Vec2| {
                        let s = screen(to);
                        let (dx, dy) = (s.x - at.x, s.y - at.y);
                        let l = dx.hypot(dy);
                        (l >= 1e-9).then(|| (dx / l, dy / l))
                    };
                    if let (Some(u), Some(v)) = (unit(along), unit(up)) {
                        let k = 8.0;
                        b.move_to(Point::new(at.x + u.0 * k, at.y + u.1 * k));
                        b.line_to(Point::new(at.x + (u.0 + v.0) * k, at.y + (u.1 + v.1) * k));
                        b.line_to(Point::new(at.x + v.0 * k, at.y + v.1 * k));
                    }
                }
            });
            // A network tool's stop or start: a filled disc, outlined in the halo, a stop's number in it (the web's
            // `drawPoints`, docs/adr/0209 §10).
            if let MarkerShape::Dot(_) | MarkerShape::Numbered(_) | MarkerShape::Square(_) = m.shape
            {
                frame.fill(&mark, tone(m.tone));
                frame.stroke(
                    &mark,
                    Stroke::default().with_color(self.halo).with_width(1.5),
                );
                if let MarkerShape::Numbered(n) = m.shape {
                    frame.fill_text(canvas::Text {
                        content: n.to_string(),
                        position: Point::new(at.x, at.y + 0.5),
                        color: self.halo,
                        size: iced::Pixels(11.0),
                        font: typography::ui_strong(),
                        align_x: iced::widget::text::Alignment::Center,
                        align_y: iced::alignment::Vertical::Center,
                        ..canvas::Text::default()
                    });
                }
                continue;
            }
            let width = match m.shape {
                MarkerShape::Circle(_) | MarkerShape::RightAngle { .. } => 1.0,
                _ => 2.0,
            };
            frame.stroke(
                &mark,
                Stroke::default().with_color(tone(m.tone)).with_width(width),
            );
        }
        // Texts to come, faint, as text objects will draw them (docs/adr/0175 §3).
        for t in &self.preview.texts {
            // No alignment: the left of the baseline.
            let (along, up) = t.align.map_or((0.0, 0.0), |a| (a.along(), a.up()));
            crate::labels::ghost(
                &mut frame,
                &t.text,
                screen(t.p),
                (t.height * camera.scale) as f32,
                // Clockwise on the screen, the view's twist taken in (docs/adr/0285 §2).
                (-(t.rotation.to_radians() - camera.twist)) as f32,
                (along as f32, up as f32),
                (&t.face, t.width_factor as f32),
                self.font,
                (accent.scale_alpha(0.65), self.halo),
                t.mask,
            );
        }
        // A table's words to come, faint, in its face (docs/adr/0184 §3).
        for c in &self.preview.cells {
            crate::labels::cell_ghost(
                &mut frame,
                &c.text,
                screen(c.at),
                (c.height * camera.scale) as f32,
                c.bold,
                &c.face,
                self.font,
                (accent.scale_alpha(0.65), self.halo),
            );
        }
        // Short texts beside points: a reference line's start “A” (docs/adr/0057), a room's number to come
        // (docs/adr/0653). Over eight copies in the halo's colour, as the map's marks: a line under one does not cross it.
        for label in &self.preview.labels {
            let at = screen(label.at);
            let text = |position: Point, color: Color| canvas::Text {
                content: label.text.clone(),
                position,
                color,
                size: iced::Pixels(typography::scaled(11.0)),
                font: typography::ui_strong(),
                align_y: iced::alignment::Vertical::Bottom,
                ..canvas::Text::default()
            };
            let position = Point::new(at.x + label.offset[0], at.y + label.offset[1]);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                frame.fill_text(text(
                    position + Vector::new(a.cos() * LABEL_HALO, a.sin() * LABEL_HALO),
                    self.halo,
                ));
            }
            frame.fill_text(text(position, tone(label.tone)));
        }
        // The objects picked for a tangent circle: a 9 px square where each was clicked.
        for p in &self.preview.squares {
            let at = screen(*p);
            let square = Path::rectangle(
                Point::new(at.x.round() - 4.5, at.y.round() - 4.5),
                iced::Size::new(9.0, 9.0),
            );
            frame.stroke(
                &square,
                Stroke::default().with_color(accent).with_width(1.0),
            );
        }
        // Points and texts among a modify tool's ghosts: a 7 px square each, solid (docs/adr/0037).
        for p in &self.preview.marks {
            let at = screen(*p);
            let square = Path::rectangle(
                Point::new(at.x.round() - 3.5, at.y.round() - 3.5),
                iced::Size::new(7.0, 7.0),
            );
            frame.stroke(
                &square,
                Stroke::default().with_color(accent).with_width(1.0),
            );
        }
        // A polar tracking ray across the area.
        if let Some(tracking) = self.preview.tracking {
            let o = screen(tracking.origin);
            let rad = tracking.angle.to_radians();
            let (dx, dy) =
                crate::marks::screen_dir(&camera, kentos_num::cos(rad), kentos_num::sin(rad), 1e4);
            let far = Point::new(o.x + dx, o.y + dy);
            let ray = Path::line(o, far);
            frame.stroke(
                &ray,
                Stroke {
                    line_dash: LineDash {
                        segments: &[2.0, 4.0],
                        offset: 0,
                    },
                    ..Stroke::default()
                        .with_color(accent.scale_alpha(0.7))
                        .with_width(1.0)
                },
            );
        }
        vec![frame.into_geometry()]
    }
}

/// Pictures of the round-3 drawing tools' previews (docs/adr/0057), of
/// Ölçülendirme's (docs/adr/0061), Tarama's (docs/adr/0062) and the area
/// tools' (docs/adr/0065), for the owner: each trace played up to a pointer
/// move that shows its preview.
/// Not run by default: `cargo test -p kentos-desktop preview::screens -- --ignored --nocapture`.
#[cfg(test)]
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    use crate::app::App;
    use crate::traces::{Player, Trace, VARIANTS, scratch_file};

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    // Name, trace, the steps played (the last one a pointer move over the preview).
    let shots = [
        ("cizim-elips", "ellipse-spline", 4),
        ("cizim-egri", "ellipse-spline", 27),
        ("cizim-yardimci-cizgi", "construction-lines", 3),
        ("cizim-paralel", "parallel-line", 21),
        ("cizim-dik", "perpendiculars", 4),
        ("cizim-halka", "donut-cloud", 14),
        ("cizim-bulut", "donut-cloud", 28),
        ("cizim-bol", "spot-divide", 10),
        ("olcu-hizali", "dimensions", 4),
        ("olcu-dogrusal", "dimensions", 11),
        ("olcu-aci", "dimensions", 24),
        ("olcu-yaricap", "dimensions", 31),
        ("tarama-parsel", "hatches", 2),
        ("tarama-cizgiler", "hatches", 10),
        ("tarama-dolu", "hatches", 23),
        ("alan-bol", "areas", 10),
        ("alan-cikar", "areas", 18),
        ("alan-icine-tikla", "areas", 22),
        // On the Harita tab, where their commands are.
        ("harita-mesafe", "measure-parcel", 7),
        ("harita-alan", "measure-parcel", 16),
        ("harita-parsel", "measure-parcel", 24),
    ];
    for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
        for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
            for (name, id, steps) in shots {
                let (mut app, _) = App::boot(None);
                let _ = app
                    .settings
                    .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
                app.apply_settings();
                // A CBS project's ribbon (the drawings are not asked their type): Harita
                // holds the measuring, Düzenle the drawing tools.
                app.tab = if name.starts_with("harita-") {
                    "map"
                } else {
                    "edit"
                };
                let trace = Trace::by_id(id).expect("the trace");
                let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
                let mut update = |app: &mut App, message| {
                    let _ = app.update(message);
                };
                snapshot.settle(&mut app, App::view, &mut update);
                let text = std::fs::read_to_string(crate::traces::folder().join(&trace.document))
                    .expect("the drawing");
                let doc = crate::document::Document::new(
                    kentos_commands::DocumentSnapshotV1::from_json(&text).expect("reads"),
                    None,
                )
                .expect("opens");
                let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
                snapshot.settle(&mut app, App::view, &mut update);
                // The player opens the drawing again: its line is said once.
                app.log.clear();
                let area = app.viewport.bounds;
                let file = scratch_file(&trace, VARIANTS[0]);
                let mut player =
                    Player::new(&mut app, &trace, VARIANTS[0], area, file).expect("plays");
                let problems = player.play(Some(steps));
                assert!(problems.is_empty(), "{name}: {problems:?}");
                drop(player);
                snapshot.settle(&mut app, App::view, &mut update);
                let file = out.join(format!("{name}-{width}x{height}{suffix}.png"));
                snapshot
                    .render(app.view(), &app.theme())
                    .save(&file)
                    .expect("writes the picture");
                println!("{}", file.display());
            }
        }
    }
}
