//! Fotoğrafı düzenle's look (docs/adr/0887 §5): the photo on its stage at the left, as large as the window lets it;
//! the tools at the right in the order a photo is put right (turn it upright, crop it, set its light), then what has
//! been done, in order, with Geri al and Sıfırla under it. The footer holds Asıl hâli (the photo as it was taken, to
//! compare) at its start, Vazgeç and Kaydet at its end. While Kırp is on, the other tools wait and say so.

use iced::widget::canvas::{self, Frame, Path};
use iced::widget::{Column, column, container, row, scrollable, slider, space, stack};
use iced::{Center, Color, Element, Fill, Padding, Point, Rectangle, Renderer, Size, Theme, mouse};
use kentos_image_edit::{Axis, Edit};
use kentos_ui::icon::{Icon, Tone, icon};
use kentos_ui::theme::{Tokens, metrics};
use kentos_ui::widget::picture::Picture as Zoom;
use kentos_ui::widget::{Confirm, Dialog, Pairs, Responsive, Segmented, horizontal_divider, strip};
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::exchange::words;
use crate::photo_editor::{Answer, Editor, Event, Ratio, TITLE, msg};
use crate::photo_stage::{Shares, Stage};
use crate::photo_view::{self, Fit};

/// The tools' column.
const PANEL: f32 = 300.0;
/// The room around the photo on its stage (the trim marks and the box's label stand in it).
const MARGIN: f32 = 34.0;

fn glyph(name: &str) -> Icon {
    crate::icons::from_web(Some(name))
}

fn on_box(b: Shares) -> Message {
    msg(Event::CropBox(b))
}

/// A tool: its icon and its words, the window's secondary face, filling its cell.
fn tool<'a>(name: &str, words: &'a str, on: Option<Message>) -> Element<'a, Message> {
    iced::widget::button(
        row![icon(glyph(name)).size(18.0), label::body(words)]
            .spacing(8)
            .align_y(Center),
    )
    .on_press_maybe(on)
    .width(Fill)
    .padding(metrics::action())
    .style(style::button::secondary)
    .into()
}

/// A section's head: its name, and beside it what it holds.
fn head<'a>(name: &'a str, beside: Option<Element<'a, Message>>) -> Element<'a, Message> {
    let mut r = row![label::strong(name), space().width(Fill)].align_y(Center);
    if let Some(b) = beside {
        r = r.push(b);
    }
    r.into()
}

/// The words of an edit in Yapılanlar, with its icon.
fn edit_words(e: &Edit) -> (&'static str, String) {
    match e {
        Edit::Turn { quarters } => match quarters.rem_euclid(4) {
            1 => ("rotate", "Sağa döndürüldü".into()),
            3 => ("rotateLeft", "Sola döndürüldü".into()),
            _ => ("rotate", "Yarım tur döndürüldü".into()),
        },
        Edit::Mirror {
            axis: Axis::Horizontal,
        } => ("mirror", "Yatay çevrildi".into()),
        Edit::Mirror {
            axis: Axis::Vertical,
        } => ("mirrorVertical", "Dikey çevrildi".into()),
        Edit::Crop { width, height, .. } => {
            ("viewCrop", format!("Kırpıldı: {width} × {height} piksel"))
        }
        Edit::Adjust {
            brightness,
            contrast,
        } => {
            let mut parts = Vec::new();
            if *brightness != 0 {
                parts.push(format!("parlaklık {brightness:+}"));
            }
            if *contrast != 0 {
                parts.push(format!("kontrast {contrast:+}"));
            }
            ("sun", format!("Işık: {}", parts.join(", ")))
        }
    }
}

/// A size in pixels, its unit quiet.
fn pixels<'a>(w: u32, h: u32) -> Element<'a, Message> {
    row![label::body(format!("{w} × {h}")), label::caption("piksel")]
        .spacing(4)
        .align_y(iced::alignment::Vertical::Bottom)
        .into()
}

/// The rail under a light slider: 0 (the photo as taken) in its middle, the share from there to the value in the
/// accent; while the tools wait, the handle drawn quiet in place of the slider's.
struct Rail {
    value: i32,
    waiting: bool,
}

/// The slider's handle radius (`style::field::slider`), where its travel starts and ends.
const HANDLE: f32 = 7.0;

impl canvas::Program<Message> for Rail {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let t = Tokens::of(theme);
        let mut frame = Frame::new(renderer, bounds.size());
        let (w, y) = (bounds.width, bounds.height / 2.0);
        let at = |v: i32| HANDLE + (w - 2.0 * HANDLE) * (v + 100) as f32 / 200.0;
        let track =
            Path::rounded_rectangle(Point::new(0.0, y - 2.0), Size::new(w, 4.0), 2.0.into());
        frame.fill(&track, t.border);
        let (mid, here) = (at(0), at(self.value));
        let fill = if self.waiting {
            t.border_strong()
        } else {
            t.accent
        };
        if (here - mid).abs() > 0.5 {
            frame.fill_rectangle(
                Point::new(mid.min(here), y - 2.0),
                Size::new((here - mid).abs(), 4.0),
                fill,
            );
        }
        frame.fill_rectangle(
            Point::new(mid - 0.5, y - 6.0),
            Size::new(1.0, 12.0),
            t.border_strong(),
        );
        if self.waiting {
            let knob = Path::circle(Point::new(here, y), HANDLE);
            frame.fill(&knob, t.field);
            frame.stroke(
                &knob,
                canvas::Stroke::default()
                    .with_width(1.5)
                    .with_color(t.border),
            );
        }
        vec![frame.into_geometry()]
    }
}

/// The slider over its rail: the kit's handle, its own rails left clear for the rail drawn under it.
fn clear_rails(theme: &Theme, status: slider::Status) -> slider::Style {
    let mut s = style::field::slider(theme, status);
    s.rail.backgrounds = (Color::TRANSPARENT.into(), Color::TRANSPARENT.into());
    s
}

/// A light setting: its name, its value and Sıfırla on a line, the slider under them.
fn light<'a>(
    name: &'a str,
    reset: &'a str,
    value: i32,
    on: fn(i32) -> Event,
    waiting: bool,
) -> Element<'a, Message> {
    let rail = canvas::Canvas::new(Rail { value, waiting })
        .width(Fill)
        .height(22);
    let control: Element<'a, Message> = if waiting {
        rail.into()
    } else {
        stack![
            rail,
            slider(-100..=100, value, move |v| msg(on(v)))
                .height(22)
                .style(clear_rails)
        ]
        .into()
    };
    let shown = if value == 0 {
        "0".to_owned()
    } else {
        format!("{value:+}")
    };
    column![
        row![
            label::body(name),
            space().width(Fill),
            label::mono(shown),
            strip::icon_button(
                glyph("undo"),
                reset,
                (value != 0 && !waiting).then(|| msg(on(0)))
            ),
        ]
        .spacing(6)
        .align_y(Center),
        control,
    ]
    .spacing(2)
    .into()
}

impl App {
    /// The window's width and the stage's height for the application's window now: as large as it lets them.
    fn photo_stage_size(&self) -> (f32, f32) {
        let width = (self.window_size.width - 96.0).clamp(760.0, 1240.0);
        let stage_h = (self.window_size.height - 250.0).clamp(340.0, 680.0);
        (width, stage_h)
    }

    pub(crate) fn photo_editor_view(&self) -> Element<'_, Message> {
        let Some(ed) = &self.photo_editor else {
            return label::caption("").into();
        };
        let (width, sh) = self.photo_stage_size();
        let row_ = row![stage(ed, sh), panel(ed, sh)].spacing(16);
        let ready = ed.loaded.is_some();
        let cropping = ed.cropping.is_some();
        let changed = ready && ed.changed();
        let compare = strip::toggle(
            Some(glyph("compare")),
            "Asıl hâli",
            "Asıl hâli: fotoğrafı düzenlemeden önceki hâliyle gösterir; yeniden basınca düzenlenen hâline döner.",
            ed.original,
            msg(Event::Original(!ed.original)),
        );
        let mut frame = Dialog::new(TITLE)
            .push(row_)
            .action(words::secondary("Vazgeç", Some(msg(Event::Cancel))))
            .action(words::primary(
                "Kaydet",
                (changed && !cropping).then(|| msg(Event::Save)),
            ))
            .width(width);
        if changed && !cropping {
            frame = frame.aside(compare);
        }
        if !ed.asking {
            return frame.modal(msg(Event::Cancel));
        }
        let question = Confirm::new(
            "Kaydedilmemiş değişiklikler",
            msg(Event::Answer(Answer::Discard)),
            msg(Event::Answer(Answer::Stay)),
        )
        .message(format!(
            "“{}” üzerinde kaydedilmemiş değişiklikler var. Pencere kapanırsa bu değişiklikler kaybolur.",
            ed.name
        ))
        .confirm("Kaydetmeden kapat")
        .keep("Kaydet ve kapat", msg(Event::Answer(Answer::Save)));
        stack![
            frame.modal(msg(Event::Cancel)),
            question.modal(msg(Event::Answer(Answer::Stay)))
        ]
        .into()
    }
}

/// The photo on its stage, `sh` high and as wide as the panel leaves it, in the kit's zooming picture: the wheel zooms
/// about the pointer, a drag pans (the middle button while Kırp's box takes the left), a double click fits; −, the zoom
/// and + with Sığdır at its top right, shown whole from the start (the owner did not find the zoom behind the pill).
fn stage(ed: &Editor, sh: f32) -> Element<'_, Message> {
    let ground = |t: &Theme| {
        let t = Tokens::of(t);
        container::Style {
            background: Some(t.window.into()),
            border: iced::Border {
                radius: 6.0.into(),
                width: 1.0,
                color: t.border,
            },
            ..container::Style::default()
        }
    };
    let content: Element<'_, Message> = if shown(ed).is_some() {
        Zoom::new(Responsive::new(move |size| stage_at(ed, size)))
            .bar_open()
            .width(Fill)
            .height(Fill)
            .into()
    } else {
        let says = match &ed.failed {
            Some(_) => "Fotoğraf açılamadı",
            None => "Fotoğraf okunuyor…",
        };
        container(label::muted(says)).center(Fill).into()
    };
    container(content)
        .padding(1)
        .width(Fill)
        .height(sh)
        .style(ground)
        .into()
}

/// The copy shown for the look now: as edited, or as taken (Asıl hâli).
fn shown(ed: &Editor) -> Option<std::sync::Arc<crate::photo_view::Picture>> {
    if ed.original {
        ed.loaded.as_ref().map(|l| l.original.clone())
    } else {
        ed.preview.clone()
    }
}

/// The stage laid out at `size` (the zoomed picture's, larger than the window's box when zoomed in): the photo fitted
/// inside its margin, drawn from the larger copy once it is made for the look now; past the shown copy's own pixels
/// the larger one is asked for.
fn stage_at(ed: &Editor, size: Size) -> Element<'_, Message> {
    let Some(copy) = shown(ed) else {
        return space().into();
    };
    let (iw, ih) = (size.width - 2.0 * MARGIN, size.height - 2.0 * MARGIN);
    let [x, y, w, h] = photo_view::contained(iw, ih, copy.width as f32, copy.height as f32);
    let at = Rectangle::new(Point::new(MARGIN + x, MARGIN + y), Size::new(w, h));
    let past_copy = w > copy.width as f32;
    let picture = ed.detail_now().filter(|_| past_copy).unwrap_or(copy);
    let photo = container(photo_view::photo(Some(picture), w, h, Fit::Contain)).padding(Padding {
        top: at.y,
        left: at.x,
        ..Padding::ZERO
    });
    let layer = Stage {
        shown: at,
        crop: ed.cropping,
        ratio: ed.share_ratio(),
        size: ed.size,
        on_box,
        detail: (past_copy && ed.wants_detail()).then(|| msg(Event::Detail)),
    };
    stack![
        photo,
        canvas::Canvas::new(layer)
            .width(size.width)
            .height(size.height)
    ]
    .into()
}

/// The tools, `sh` high, scrolling inside when they do not fit.
fn panel(ed: &Editor, sh: f32) -> Element<'_, Message> {
    let ready = ed.loaded.is_some();
    let cropping = ed.cropping.is_some();
    let free = ready && !cropping;
    let on = |e: Event| free.then(|| msg(e));
    let (w, h) = ed.size;
    let mut about = Pairs::new().push(
        label::caption("Fotoğraf"),
        label::body(ed.name.clone()).wrapping(iced::widget::text::Wrapping::WordOrGlyph),
    );
    if let Some(l) = &ed.loaded {
        about = about.push(label::caption("Asıl boyut"), pixels(l.width, l.height));
        if (l.width, l.height) != (w, h) {
            about = about.push(label::caption("Yeni boyut"), pixels(w, h));
        }
    }
    let turn = column![
        head("Döndür ve çevir", None),
        row![
            tool("rotateLeft", "Sola döndür", on(Event::Turn(-1))),
            tool("rotate", "Sağa döndür", on(Event::Turn(1))),
        ]
        .spacing(8),
        row![
            tool("mirror", "Yatay çevir", on(Event::Mirror(Axis::Horizontal))),
            tool(
                "mirrorVertical",
                "Dikey çevir",
                on(Event::Mirror(Axis::Vertical))
            ),
        ]
        .spacing(8),
    ]
    .spacing(8);
    let tall = ed.tall();
    let ratios = Segmented::new_with(
        Ratio::ALL.map(|r| Choice(r, tall)),
        Choice(ed.ratio, tall),
        |c: Choice| msg(Event::Ratio(c.0)),
        |_| ready,
    )
    .width(Fill)
    .compact();
    let mut crop = Column::new()
        .spacing(8)
        .push(head("Kırp", None))
        .push(ratios);
    crop = if cropping {
        crop.push(
            label::caption(
                "Köşeleri ve kenarları sürükleyin, kutuyu içinden tutup taşıyın; dışında sürüklemek yeni kutu çizer. \
                 Uygulayın ya da bırakın: öbür araçlar o zamana dek bekler.",
            )
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        )
        .push(
            row![
                tool("viewCrop", "Uygula", Some(msg(Event::CropApply))),
                words::ghost("Bırak", Some(msg(Event::Crop(false)))),
            ]
            .spacing(8)
            .align_y(Center),
        )
    } else {
        crop.push(tool("viewCrop", "Kırpmaya başla", on(Event::Crop(true))))
    };
    let lights = column![
        head("Işık", None),
        light(
            "Parlaklık",
            "Sıfırla: parlaklığı 0'a, fotoğrafın çekildiği hâline döndürür.",
            ed.brightness,
            Event::Brightness,
            !free
        ),
        light(
            "Kontrast",
            "Sıfırla: kontrastı 0'a, fotoğrafın çekildiği hâline döndürür.",
            ed.contrast,
            Event::Contrast,
            !free
        ),
    ]
    .spacing(10);
    let changed = ed.changed();
    let mut done = Column::new().spacing(6);
    let all = ed.all_edits();
    if all.is_empty() {
        done = done.push(
            label::caption("Henüz bir değişiklik yok. Döndürün, kırpın ya da ışığı ayarlayın.")
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        );
    }
    let last = all.len().saturating_sub(1);
    for (k, e) in all.iter().enumerate() {
        let (name, words_) = edit_words(e);
        let line = if k == last {
            label::body(words_)
        } else {
            label::body(words_).style(style::text::muted)
        };
        done = done.push(
            row![icon(glyph(name)).size(14.0).tone(Tone::Muted), line]
                .spacing(8)
                .align_y(Center),
        );
    }
    let history = column![
        head(
            "Yapılanlar",
            (!all.is_empty()).then(|| label::caption(all.len().to_string()).into())
        ),
        done,
        row![
            words::secondary("Geri al", (free && changed).then(|| msg(Event::Undo))),
            words::secondary("Sıfırla", (free && changed).then(|| msg(Event::Reset))),
        ]
        .spacing(8),
    ]
    .spacing(8);
    let mut body = column![
        about,
        horizontal_divider(),
        turn,
        horizontal_divider(),
        crop,
        horizontal_divider(),
        lights,
        horizontal_divider(),
        history,
        label::caption("Asıl fotoğraf değişmez; düzenlenen hâli projeye ayrı kaydedilir.")
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
    ]
    .spacing(14)
    .padding(Padding {
        right: 12.0,
        ..Padding::ZERO
    });
    if let Some(why) = &ed.failed {
        body = body.push(
            label::caption(why.clone())
                .style(style::text::danger)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        );
    }
    container(scrollable(body).height(sh)).width(PANEL).into()
}

/// A ratio's segment, its words turned with the photo.
#[derive(Clone, Copy, PartialEq)]
struct Choice(Ratio, bool);

impl std::fmt::Display for Choice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.words(self.1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edits_are_listed_in_plain_words() {
        assert_eq!(edit_words(&Edit::Turn { quarters: 1 }).1, "Sağa döndürüldü");
        assert_eq!(
            edit_words(&Edit::Turn { quarters: -1 }).1,
            "Sola döndürüldü"
        );
        assert_eq!(
            edit_words(&Edit::Crop {
                x: 0,
                y: 0,
                width: 1200,
                height: 800
            })
            .1,
            "Kırpıldı: 1200 × 800 piksel"
        );
        assert_eq!(
            edit_words(&Edit::Adjust {
                brightness: 20,
                contrast: -10
            })
            .1,
            "Işık: parlaklık +20, kontrast -10"
        );
        assert_eq!(Ratio::FourThree.words(false), "4:3");
        assert_eq!(Ratio::FourThree.words(true), "3:4");
        assert_eq!(Ratio::Square.words(true), "1:1");
    }
}
