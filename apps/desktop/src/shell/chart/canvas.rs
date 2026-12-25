//! A chart on a canvas (docs/adr/0227 §5): laid out in its room and painted, the shapes as one picture in the screen's
//! pixels (paint.rs), the texts over it in the interface's typeface; kept until the chart, its room or the theme change.

use std::cell::Cell;

use iced::advanced::image::{FilterMethod, Handle};
use iced::alignment::Vertical;
use iced::widget::canvas::{self, Frame, Geometry, Text};
use iced::widget::text::{Alignment as Align, LineHeight, Shaping};
use iced::{Color, Pixels, Point, Rectangle, Renderer, Size, Theme, mouse};
use kentos_geometry_core::ops::charts::Work;
use kentos_geometry_core::ops::charts::layout::{
    Align as TextAlign, Baseline, Frame as Room, Layout, Prim,
};
use kentos_ui::theme::{Tokens, typography};

use super::paint::picture;
use super::palette::color;
use crate::app::Message;

/// The chart's picture as last painted, and what it was painted for.
#[derive(Default)]
pub(crate) struct Painted {
    cache: canvas::Cache,
    /// The chart's stamp, the theme's colours and the pixel ratio.
    key: Cell<Option<(u64, u64, u32)>>,
}

/// The room's text: the interface's caption size and typeface.
pub(crate) fn room(size: Size) -> Room {
    Room {
        width: size.width,
        height: size.height,
        font: typography::caption(),
        family: typography::current().family.name().to_owned(),
    }
}

/// What the theme's colours of the chart come to, to know when to paint again.
fn theme_key(t: &Tokens) -> u64 {
    let c = |c: Color| {
        u64::from(
            c.into_rgba8()
                .iter()
                .fold(0u32, |a, b| a << 8 | u32::from(*b)),
        )
    };
    c(t.surface) ^ c(t.accent).rotate_left(17) ^ c(t.text).rotate_left(34) ^ u64::from(t.is_dark)
}

/// A laid-out chart painted in a frame of `size`: its shapes one picture in the screen's pixels (`scale` of them a
/// chart pixel), its texts over it in the interface's typeface.
fn paint(frame: &mut Frame, layout: &Layout, t: &Tokens, size: Size, scale: f32) {
    let k = scale.max(0.5);
    let (pw, ph) = (
        (size.width * k).ceil() as u32,
        (size.height * k).ceil() as u32,
    );
    if let Some(pixels) = picture(layout, t, pw, ph, k) {
        frame.draw_image(
            Rectangle::new(Point::ORIGIN, Size::new(pw as f32 / k, ph as f32 / k)),
            canvas::Image::new(Handle::from_rgba(pw, ph, pixels))
                .filter_method(FilterMethod::Linear)
                .snap(true),
        );
    }
    texts(frame, layout, t);
}

/// An extension panel's chart (docs/adr/8057 §25): its work laid out in its room and painted as the Grafik tab paints
/// its own, without the tab's pointer (a panel's chart selects nothing).
pub(crate) struct Still<'a> {
    pub work: &'a std::cell::RefCell<Work>,
    pub painted: &'a Painted,
    /// The chart's rows' stamp: painted again when they change.
    pub stamp: u64,
    pub scale: f32,
}

impl canvas::Program<Message> for Still<'_> {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let t = Tokens::of(theme);
        let key = (self.stamp, theme_key(&t), self.scale.to_bits());
        if self.painted.key.get() != Some(key) {
            self.painted.cache.clear();
            self.painted.key.set(Some(key));
        }
        let geometry = self.painted.cache.draw(renderer, bounds.size(), |frame| {
            let size = bounds.size();
            if size.width < 10.0 || size.height < 10.0 {
                return;
            }
            let laid = self.work.borrow_mut().lay_out(&room(size)).cloned();
            if let Some(layout) = laid {
                paint(frame, &layout, &t, size, self.scale);
            }
        });
        vec![geometry]
    }
}

/// The layout's texts in the interface's typeface.
fn texts(frame: &mut Frame, layout: &Layout, t: &Tokens) {
    for p in &layout.prims {
        let Prim::Text {
            x,
            y,
            text,
            size,
            weight,
            align,
            baseline,
            color: role,
        } = p
        else {
            continue;
        };
        frame.fill_text(Text {
            content: text.clone(),
            position: Point::new(*x, *y),
            color: color(t, *role),
            size: Pixels(*size),
            font: if *weight >= 600 {
                typography::ui_strong()
            } else {
                typography::ui()
            },
            align_x: match align {
                TextAlign::Start => Align::Left,
                TextAlign::Middle => Align::Center,
                TextAlign::End => Align::Right,
            },
            align_y: match baseline {
                Baseline::Top => Vertical::Top,
                Baseline::Middle => Vertical::Center,
                Baseline::Bottom => Vertical::Bottom,
            },
            line_height: LineHeight::Relative(1.0),
            shaping: Shaping::Advanced,
            ..Text::default()
        });
    }
}
