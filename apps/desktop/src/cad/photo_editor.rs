//! Fotoğrafı düzenle (docs/adr/0887 §5): the photo viewer's Düzenle opens an object's photo in a light editor: turned
//! a quarter left or right, mirrored, cropped by dragging a box over it, brighter or darker, more or less contrast.
//! The photo is read upright off the interface's thread (`kentos_image_edit`), shown from a copy at most `PREVIEW` pixels
//! on its longer side; each edit is redrawn at once on that copy, the edits kept in the photo's own pixels. Kaydet sends
//! them to `cad.photos.edit`, the command every channel uses: the edited photo is kept in the project's library and the
//! attachment names it; Geri al takes the last edit back, Sıfırla all of them; the photo it was is never changed.

use std::sync::Arc;

use iced::widget::canvas::{self, Frame, Path, Stroke};
use iced::widget::{column, container, row, slider, stack};
use iced::{Center, Color, Element, Fill, Point, Rectangle, Renderer, Size, Task, Theme, mouse};
use kentos_domain::Slot;
use kentos_image_edit::{Axis, Edit, Raster};
use kentos_ui::theme::Tokens;
use kentos_ui::widget::Dialog as Frame_;
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::exchange::words;
use crate::photo_view::{self, Fit, Picture};

/// The window's title.
pub const TITLE: &str = "Fotoğrafı düzenle";
/// The longest side of the copy the edits are shown on.
const PREVIEW: u32 = 1280;
/// The box the photo is shown in.
const BOX: (f32, f32) = (860.0, 500.0);

/// The window as the shell knows it (dialogs.rs).
pub static PHOTO_EDITOR: crate::dialogs::Plain =
    crate::dialogs::Plain::shown("photo_editor", "PhotoEditor", App::photo_editor_view)
        .titled(|_| TITLE.to_owned())
        .closing(|app| {
            app.photo_editor = None;
        });

/// The photo read: its size in pixels and the copy it is shown from.
#[derive(Clone)]
struct Loaded {
    width: u32,
    height: u32,
    small: Raster,
}

/// The editor's state.
pub(crate) struct Editor {
    slot: Slot,
    index: usize,
    name: String,
    loaded: Option<Loaded>,
    failed: Option<String>,
    /// The turns, mirrors and crops made, in the photo's own pixels.
    edits: Vec<Edit>,
    brightness: i32,
    contrast: i32,
    /// Kırp's box while it is drawn: its corners as shares (0–1) of the photo shown.
    cropping: Option<Option<[f32; 4]>>,
    preview: Option<Arc<Picture>>,
    /// The size the photo has now (after the edits), in its own pixels.
    size: (u32, u32),
}

impl std::fmt::Debug for Editor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Editor")
            .field("slot", &self.slot)
            .field("index", &self.index)
            .field("edits", &self.edits)
            .finish_non_exhaustive()
    }
}

/// What happens in the editor.
#[derive(Debug, Clone)]
pub enum Event {
    /// The photo read, upright: its size and its copy, or why not.
    Loaded(Slot, usize, Result<(u32, u32, Raster), String>),
    Turn(i32),
    Mirror(Axis),
    /// Kırp: the box drawn (on) or let go (off).
    Crop(bool),
    /// The box being drawn, as shares of the photo shown.
    CropBox([f32; 4]),
    CropApply,
    Brightness(i32),
    Contrast(i32),
    Undo,
    Reset,
    Save,
    Cancel,
}

fn msg(e: Event) -> Message {
    crate::attachments::msg(crate::attachments::Event::PhotoEditor(e))
}

/// `edits` made on the shown copy: a crop scaled by `k` (the copy's pixels per the photo's), held inside the copy.
fn on_copy(small: &Raster, edits: &[Edit], k: f64) -> Raster {
    let mut r = small.clone();
    for e in edits {
        r = match e {
            Edit::Crop {
                x,
                y,
                width,
                height,
            } => {
                let at = |v: u32| (f64::from(v) * k).round() as u32;
                let (cx, cy) = (at(*x).min(r.width - 1), at(*y).min(r.height - 1));
                let cw = at(*width).clamp(1, r.width - cx);
                let ch = at(*height).clamp(1, r.height - cy);
                r.cropped(cx, cy, cw, ch).unwrap_or(r)
            }
            Edit::Turn { quarters } => r.turned(*quarters),
            Edit::Mirror { axis } => r.mirrored(*axis),
            Edit::Adjust {
                brightness,
                contrast,
            } => r.adjusted(*brightness, *contrast),
        };
    }
    r
}

/// The command's edit of the editor's.
fn command_edit(e: &Edit) -> kentos_commands::PhotoEdit {
    use kentos_commands::{PhotoAxis, PhotoEdit};
    match e {
        Edit::Turn { quarters } => PhotoEdit::Turn {
            quarters: *quarters,
        },
        Edit::Mirror { axis } => PhotoEdit::Mirror {
            axis: match axis {
                Axis::Horizontal => PhotoAxis::Horizontal,
                Axis::Vertical => PhotoAxis::Vertical,
            },
        },
        Edit::Crop {
            x,
            y,
            width,
            height,
        } => PhotoEdit::Crop {
            x: *x,
            y: *y,
            width: *width,
            height: *height,
        },
        Edit::Adjust {
            brightness,
            contrast,
        } => PhotoEdit::Adjust {
            brightness: *brightness,
            contrast: *contrast,
        },
    }
}

impl Editor {
    /// The edits Kaydet sends: the turns, mirrors and crops, then brightness and contrast when they are not 0.
    fn all_edits(&self) -> Vec<Edit> {
        let mut out = self.edits.clone();
        if self.brightness != 0 || self.contrast != 0 {
            out.push(Edit::Adjust {
                brightness: self.brightness,
                contrast: self.contrast,
            });
        }
        out
    }

    /// The shown copy drawn again for the edits now, and the photo's size after them.
    fn redraw(&mut self) {
        let Some(l) = &self.loaded else {
            return;
        };
        let k = f64::from(l.small.width) / f64::from(l.width.max(1));
        let shown = on_copy(&l.small, &self.all_edits(), k);
        self.size =
            kentos_image_edit::size_after(l.width, l.height, &self.edits).unwrap_or(self.size);
        self.preview = Some(Arc::new(photo_view::raster_picture(&shown)));
    }

    fn changed(&self) -> bool {
        !self.edits.is_empty() || self.brightness != 0 || self.contrast != 0
    }
}

/// Kırp's layer over the photo: the box drawn by dragging, what is cut away dimmed.
struct CropLayer {
    /// Where the photo is drawn in the box.
    shown: Rectangle,
    rect: Option<[f32; 4]>,
}

impl CropLayer {
    fn share(&self, p: Point) -> [f32; 2] {
        [
            ((p.x - self.shown.x) / self.shown.width).clamp(0.0, 1.0),
            ((p.y - self.shown.y) / self.shown.height).clamp(0.0, 1.0),
        ]
    }
}

impl canvas::Program<Message> for CropLayer {
    /// Where the drag began, as shares.
    type State = Option<[f32; 2]>;

    fn update(
        &self,
        start: &mut Option<[f32; 2]>,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let at = cursor.position_in(bounds)?;
        match event {
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let s = self.share(at);
                *start = Some(s);
                Some(
                    canvas::Action::publish(msg(Event::CropBox([s[0], s[1], s[0], s[1]])))
                        .and_capture(),
                )
            }
            iced::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let s = (*start)?;
                let e = self.share(at);
                Some(
                    canvas::Action::publish(msg(Event::CropBox([s[0], s[1], e[0], e[1]])))
                        .and_capture(),
                )
            }
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                start.take()?;
                Some(canvas::Action::capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _start: &Option<[f32; 2]>,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let Some([x0, y0, x1, y1]) = self.rect else {
            return vec![frame.into_geometry()];
        };
        let s = self.shown;
        let (left, right) = (x0.min(x1), x0.max(x1));
        let (top, bottom) = (y0.min(y1), y0.max(y1));
        let (l, r) = (s.x + left * s.width, s.x + right * s.width);
        let (t, b) = (s.y + top * s.height, s.y + bottom * s.height);
        let dim = Color::from_rgba(0.0, 0.0, 0.0, 0.5);
        for (x, y, w, h) in [
            (s.x, s.y, s.width, t - s.y),
            (s.x, b, s.width, s.y + s.height - b),
            (s.x, t, l - s.x, b - t),
            (r, t, s.x + s.width - r, b - t),
        ] {
            if w > 0.0 && h > 0.0 {
                frame.fill_rectangle(Point::new(x, y), Size::new(w, h), dim);
            }
        }
        let accent = Tokens::of(theme).accent;
        frame.stroke(
            &Path::rectangle(Point::new(l, t), Size::new(r - l, b - t)),
            Stroke::default().with_width(2.0).with_color(accent),
        );
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _start: &Option<[f32; 2]>,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }
}

impl App {
    /// Düzenle in the viewer: the object's photo at `index` read off the thread, the window opened.
    pub(crate) fn open_photo_editor(&mut self, slot: Slot, index: usize) -> Task<Message> {
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let Some(a) = doc
            .model
            .get(slot)
            .and_then(|e| e.base().attachments.get(index))
            .cloned()
        else {
            return Task::none();
        };
        let source = crate::attachments::photo_key(&a).and_then(|k| self.photo_source(&k));
        self.photo_editor = Some(Editor {
            slot,
            index,
            name: a.name.clone(),
            loaded: None,
            failed: None,
            edits: Vec::new(),
            brightness: 0,
            contrast: 0,
            cropping: None,
            preview: None,
            size: (0, 0),
        });
        self.photo_viewer = None;
        self.show(&PHOTO_EDITOR);
        let Some(source) = source else {
            if let Some(e) = &mut self.photo_editor {
                e.failed = Some("Bu fotoğrafın baytlarına ulaşılamadı.".into());
            }
            return Task::none();
        };
        crate::attachments::off_thread(
            move || {
                let bytes = photo_view::bytes_of(&source)
                    .ok_or_else(|| "Fotoğraf okunamadı ya da bulunamadı.".to_owned())?;
                let photo = kentos_image_edit::decode(&bytes).map_err(|e| e.to_string())?;
                let (w, h) = (photo.raster.width, photo.raster.height);
                Ok((w, h, photo_view::shrunk(photo.raster, PREVIEW)))
            },
            move |read| msg(Event::Loaded(slot, index, read)),
        )
    }

    pub(crate) fn photo_editor_event(&mut self, e: Event) -> Task<Message> {
        let Some(ed) = &mut self.photo_editor else {
            return Task::none();
        };
        match e {
            Event::Loaded(slot, index, read) if slot == ed.slot && index == ed.index => {
                match read {
                    Ok((width, height, small)) => {
                        ed.loaded = Some(Loaded {
                            width,
                            height,
                            small,
                        });
                        ed.size = (width, height);
                        ed.redraw();
                    }
                    Err(why) => ed.failed = Some(why),
                }
            }
            Event::Loaded(..) => {}
            Event::Turn(q) => {
                ed.edits.push(Edit::Turn { quarters: q });
                ed.redraw();
            }
            Event::Mirror(axis) => {
                ed.edits.push(Edit::Mirror { axis });
                ed.redraw();
            }
            Event::Crop(on) => ed.cropping = on.then_some(None),
            Event::CropBox(b) => {
                if ed.cropping.is_some() {
                    ed.cropping = Some(Some(b));
                }
            }
            Event::CropApply => {
                if let Some(Some([x0, y0, x1, y1])) = ed.cropping {
                    let (w, h) = ed.size;
                    let px = |v: f32, n: u32| ((v * n as f32).round() as u32).min(n);
                    let (l, r) = (px(x0.min(x1), w), px(x0.max(x1), w));
                    let (t, b) = (px(y0.min(y1), h), px(y0.max(y1), h));
                    if r > l && b > t {
                        ed.edits.push(Edit::Crop {
                            x: l,
                            y: t,
                            width: r - l,
                            height: b - t,
                        });
                        ed.redraw();
                    }
                }
                ed.cropping = None;
            }
            Event::Brightness(v) => {
                ed.brightness = v;
                ed.redraw();
            }
            Event::Contrast(v) => {
                ed.contrast = v;
                ed.redraw();
            }
            Event::Undo => {
                if ed.brightness != 0 || ed.contrast != 0 {
                    ed.brightness = 0;
                    ed.contrast = 0;
                } else {
                    ed.edits.pop();
                }
                ed.redraw();
            }
            Event::Reset => {
                ed.edits.clear();
                ed.brightness = 0;
                ed.contrast = 0;
                ed.cropping = None;
                ed.redraw();
            }
            Event::Save => return self.save_photo_edits(),
            Event::Cancel => {
                self.photo_editor = None;
                self.dialog = None;
            }
        }
        Task::none()
    }

    /// Kaydet: `cad.photos.edit` with the edits made; the window closes on success, says why on a refusal.
    fn save_photo_edits(&mut self) -> Task<Message> {
        let Some(ed) = &self.photo_editor else {
            return Task::none();
        };
        let Some(doc) = self.document.as_mut() else {
            return Task::none();
        };
        let Some(uid) = doc.model.uid(ed.slot) else {
            return Task::none();
        };
        let input = kentos_commands::PhotosEdit {
            uid: uid.to_string(),
            index: ed.index as u32,
            edits: ed.all_edits().iter().map(command_edit).collect(),
            drawing: doc.path.as_ref().map(|p| p.display().to_string()),
            quality: None,
            expected_revision: None,
        };
        let done = kentos_native_application::photos_edit::execute(
            &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
            input,
        );
        match done {
            kentos_commands::CommandResult::Completed { output, .. } => {
                self.photo_editor = None;
                self.dialog = None;
                self.say(
                    kentos_interaction::Level::Success,
                    format!(
                        "“{}” düzenlendi ve projeye kaydedildi ({} × {} piksel); asıl fotoğraf değişmedi.",
                        output.attachment.name, output.width, output.height
                    ),
                );
            }
            kentos_commands::CommandResult::Failed { error }
            | kentos_commands::CommandResult::Conflict { error }
            | kentos_commands::CommandResult::NeedsInput { error } => {
                if let Some(ed) = &mut self.photo_editor {
                    ed.failed = Some(error.message);
                }
            }
            _ => {}
        }
        Task::none()
    }

    pub(crate) fn photo_editor_view(&self) -> Element<'_, Message> {
        let Some(ed) = &self.photo_editor else {
            return label::caption("").into();
        };
        let (bw, bh) = BOX;
        let cropping = ed.cropping.is_some();
        let picture: Element<'_, Message> = match &ed.preview {
            Some(p) => {
                let [x, y, w, h] = photo_view::contained(bw, bh, p.width as f32, p.height as f32);
                let layer = CropLayer {
                    shown: Rectangle::new(Point::new(x, y), Size::new(w, h)),
                    rect: ed.cropping.flatten(),
                };
                let mut on = stack![photo_view::photo(Some(p.clone()), bw, bh, Fit::Contain)];
                if cropping {
                    on = on.push(canvas::Canvas::new(layer).width(bw).height(bh));
                }
                on.into()
            }
            None => container(label::muted(if ed.failed.is_some() {
                "Fotoğraf açılamadı"
            } else {
                "Fotoğraf okunuyor…"
            }))
            .width(bw)
            .height(bh)
            .center_x(bw)
            .center_y(bh)
            .into(),
        };
        let ready = ed.loaded.is_some();
        let tool = |words_: &'static str, e: Event| {
            words::secondary(words_, (ready && !cropping).then(|| msg(e)))
        };
        let tools = if cropping {
            row![
                label::body("Kırpılacak alanı fotoğrafın üstünde sürükleyerek seçin."),
                iced::widget::Space::new().width(Fill),
                words::secondary("Kırpmayı bırak", Some(msg(Event::Crop(false)))),
                words::primary("Kırp", ed.cropping.flatten().map(|_| msg(Event::CropApply))),
            ]
        } else {
            row![
                tool("Sola döndür", Event::Turn(-1)),
                tool("Sağa döndür", Event::Turn(1)),
                tool("Yatay çevir", Event::Mirror(Axis::Horizontal)),
                tool("Dikey çevir", Event::Mirror(Axis::Vertical)),
                tool("Kırp…", Event::Crop(true)),
            ]
        }
        .spacing(8)
        .align_y(Center);
        let slider_row = |title: &'static str, value: i32, on: fn(i32) -> Event| {
            row![
                container(label::body(title)).width(90),
                slider(-100..=100, value, move |v| msg(on(v))).width(Fill),
                container(label::mono(format!("{value:+}"))).width(48),
            ]
            .spacing(10)
            .align_y(Center)
        };
        let (w, h) = ed.size;
        let mut body = column![
            tools,
            container(picture).width(Fill).center_x(Fill),
            slider_row("Parlaklık", ed.brightness, Event::Brightness),
            slider_row("Kontrast", ed.contrast, Event::Contrast),
            row![
                label::strong(ed.name.clone()),
                label::mono(if ready {
                    format!("{w} × {h} piksel")
                } else {
                    String::new()
                }),
                container(label::muted(
                    "Asıl fotoğraf değişmez; düzenlenen hâli projeye kaydedilir."
                ))
                .width(Fill),
            ]
            .spacing(12)
            .align_y(Center),
        ]
        .spacing(10);
        if let Some(why) = &ed.failed {
            body = body.push(label::caption(why.clone()).style(style::text::danger));
        }
        let changed = ready && ed.changed() && !cropping;
        Frame_::new(TITLE)
            .push(body)
            .action(words::secondary(
                "Geri al",
                changed.then(|| msg(Event::Undo)),
            ))
            .action(words::secondary(
                "Sıfırla",
                changed.then(|| msg(Event::Reset)),
            ))
            .action(words::secondary("Vazgeç", Some(msg(Event::Cancel))))
            .action(words::primary("Kaydet", changed.then(|| msg(Event::Save))))
            .width(920.0)
            .modal(msg(Event::Cancel))
    }
}

#[cfg(test)]
impl App {
    /// The editor as a test reads it: whether the photo is read, its size after the edits, how many edits.
    pub(crate) fn photo_editor_now(&self) -> Option<(bool, (u32, u32), usize)> {
        self.photo_editor
            .as_ref()
            .map(|e| (e.loaded.is_some(), e.size, e.all_edits().len()))
    }
}
