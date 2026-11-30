//! Fotoğrafı düzenle (docs/adr/0887 §5): the photo viewer's Düzenle opens an object's photo in a light editor: turned
//! a quarter left or right, mirrored, cropped to a box with grips, free or held to a ratio, brighter or darker, more or
//! less contrast. The photo is read upright off the interface's thread (`kentos_image_edit`), shown from a copy at most
//! `PREVIEW` pixels on its longer side; each edit is redrawn at once on that copy, the edits kept in the photo's own
//! pixels and listed in the order made. Kaydet sends them to `cad.photos.edit`, the command every channel uses: the
//! edited photo is kept in the project's library and the attachment names it; Geri al takes the last edit back,
//! Sıfırla all of them; the photo it was is never changed. The window's look is `photo_editor_view`, its stage
//! `photo_stage`.

use std::sync::Arc;

use iced::Task;
use kentos_domain::Slot;
use kentos_image_edit::{Axis, Edit, Raster};

use crate::app::{App, Message};
use crate::photo_stage::{self, Shares};
use crate::photo_view::{self, Picture};

/// The window's title.
pub const TITLE: &str = "Fotoğrafı düzenle";
/// The longest side of the copy the edits are shown on at once.
const PREVIEW: u32 = 1280;
/// The longest side of the copy made off the thread for a zoomed look (within every graphics card's texture size).
const DETAIL: u32 = 4096;

/// The window as the shell knows it (dialogs.rs).
pub static PHOTO_EDITOR: crate::dialogs::Plain =
    crate::dialogs::Plain::shown("photo_editor", "PhotoEditor", App::photo_editor_view)
        .titled(|_| TITLE.to_owned())
        .closing(|app| {
            app.photo_editor = None;
        });

/// The photo read: its size in pixels, the copy it is shown from and that copy as it was taken (Asıl hâli), and the
/// larger copy a zoomed look is made from.
#[derive(Clone)]
pub(crate) struct Loaded {
    pub width: u32,
    pub height: u32,
    pub(crate) small: Raster,
    pub original: Arc<Picture>,
    large: Arc<Raster>,
}

/// A look the zoomed copy is made for: the edits' generation and whether it is Asıl hâli.
pub(crate) type Look = (u64, bool);

/// The shape Kırp's box is held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ratio {
    Free,
    /// The photo's own shape as it is now.
    Photo,
    Square,
    FourThree,
    ThreeTwo,
    SixteenNine,
}

impl Ratio {
    pub const ALL: [Ratio; 6] = [
        Ratio::Free,
        Ratio::Photo,
        Ratio::Square,
        Ratio::FourThree,
        Ratio::ThreeTwo,
        Ratio::SixteenNine,
    ];

    /// The long side per the short one; none for Serbest and the photo's own.
    fn sides(self) -> Option<(f32, f32)> {
        match self {
            Ratio::Free | Ratio::Photo => None,
            Ratio::Square => Some((1.0, 1.0)),
            Ratio::FourThree => Some((4.0, 3.0)),
            Ratio::ThreeTwo => Some((3.0, 2.0)),
            Ratio::SixteenNine => Some((16.0, 9.0)),
        }
    }

    /// Its words on a photo taller than wide (`tall`): the ratio turns with the photo, “3:4” on a standing one.
    pub fn words(self, tall: bool) -> String {
        match (self, self.sides()) {
            (Ratio::Free, _) => "Serbest".into(),
            (Ratio::Photo, _) => "Asıl".into(),
            (_, Some((a, b))) if tall && a != b => format!("{b}:{a}"),
            (_, Some((a, b))) => format!("{a}:{b}"),
            (_, None) => String::new(),
        }
    }
}

/// An answer to Kaydedilmemiş değişiklikler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Discard,
    Stay,
    Save,
}

/// The editor's state.
pub(crate) struct Editor {
    pub(crate) slot: Slot,
    pub(crate) index: usize,
    pub(crate) name: String,
    pub(crate) loaded: Option<Loaded>,
    pub(crate) failed: Option<String>,
    /// The turns, mirrors and crops made, in the photo's own pixels.
    pub(crate) edits: Vec<Edit>,
    pub(crate) brightness: i32,
    pub(crate) contrast: i32,
    /// Kırp's box while it is on, as shares (0–1) of the photo shown.
    pub(crate) cropping: Option<Shares>,
    pub(crate) ratio: Ratio,
    /// Asıl hâli: the photo shown as it was taken.
    pub(crate) original: bool,
    /// Kaydedilmemiş değişiklikler is asked.
    pub(crate) asking: bool,
    pub(crate) preview: Option<Arc<Picture>>,
    /// The size the photo has now (after the edits), in its own pixels.
    pub(crate) size: (u32, u32),
    /// Counts the edits' changes: a zoomed copy made for an older one is not shown.
    pub(crate) generation: u64,
    /// The zoomed copy and the look it was made for.
    pub(crate) detail: Option<(Look, Arc<Picture>)>,
    /// A zoomed copy is being made: one at a time.
    pub(crate) detail_busy: bool,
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
    /// Kırp: on (the box laid out to the ratio) or let go.
    Crop(bool),
    /// The box as it is dragged, as shares of the photo shown.
    CropBox([f32; 4]),
    CropApply,
    Ratio(Ratio),
    Brightness(i32),
    Contrast(i32),
    /// Asıl hâli on or off.
    Original(bool),
    /// The photo is zoomed past its shown copy: a larger one is wanted for the look now.
    Detail,
    /// The larger copy made off the thread, for the look it was asked for.
    DetailMade(Look, Arc<Raster>),
    Undo,
    Reset,
    Save,
    /// Vazgeç, ×, Esc: a crop under way is let go first; unsaved edits ask.
    Cancel,
    Answer(Answer),
}

pub(crate) fn msg(e: Event) -> Message {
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
    pub(crate) fn all_edits(&self) -> Vec<Edit> {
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
        self.generation += 1;
    }

    /// The look shown now.
    pub(crate) fn look(&self) -> Look {
        (self.generation, self.original)
    }

    /// The zoomed copy, when it is made for the look now.
    pub(crate) fn detail_now(&self) -> Option<Arc<Picture>> {
        self.detail
            .as_ref()
            .filter(|(look, _)| *look == self.look())
            .map(|(_, p)| p.clone())
    }

    /// Whether a zoomed copy is to be asked for: the photo read and larger than its shown copy, none made for the look
    /// now, none being made.
    pub(crate) fn wants_detail(&self) -> bool {
        self.loaded
            .as_ref()
            .is_some_and(|l| l.large.width > l.small.width)
            && !self.detail_busy
            && self.detail_now().is_none()
    }

    pub(crate) fn changed(&self) -> bool {
        !self.edits.is_empty() || self.brightness != 0 || self.contrast != 0
    }

    /// The box's width per height in shares of the photo shown, for the ratio chosen; none: free.
    pub(crate) fn share_ratio(&self) -> Option<f32> {
        let (w, h) = (self.size.0.max(1) as f32, self.size.1.max(1) as f32);
        match self.ratio {
            Ratio::Free => None,
            Ratio::Photo => Some(1.0),
            r => {
                let (a, b) = r.sides()?;
                let px = if h > w { b / a } else { a / b };
                Some(px * h / w)
            }
        }
    }

    /// Whether the photo now stands taller than wide.
    pub(crate) fn tall(&self) -> bool {
        self.size.1 > self.size.0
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
            ratio: Ratio::Free,
            original: false,
            asking: false,
            preview: None,
            size: (0, 0),
            generation: 0,
            detail: None,
            detail_busy: false,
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
                Ok((w, h, photo_view::shrunk(photo.raster, DETAIL)))
            },
            move |read| msg(Event::Loaded(slot, index, read)),
        )
    }

    pub(crate) fn photo_editor_event(&mut self, e: Event) -> Task<Message> {
        let Some(ed) = &mut self.photo_editor else {
            return Task::none();
        };
        // A new edit shows the photo as edited again.
        if matches!(
            e,
            Event::Turn(_)
                | Event::Mirror(_)
                | Event::Brightness(_)
                | Event::Contrast(_)
                | Event::Undo
        ) {
            ed.original = false;
        }
        match e {
            Event::Loaded(slot, index, read) if slot == ed.slot && index == ed.index => {
                match read {
                    Ok((width, height, large)) => {
                        let small = photo_view::shrunk(large.clone(), PREVIEW);
                        let original = Arc::new(photo_view::raster_picture(&small));
                        ed.loaded = Some(Loaded {
                            width,
                            height,
                            small,
                            original,
                            large: Arc::new(large),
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
            Event::Crop(on) => {
                ed.cropping = on.then(|| photo_stage::fitted(ed.share_ratio()));
                ed.original = false;
            }
            Event::CropBox(b) => {
                if ed.cropping.is_some() {
                    ed.cropping = Some(b);
                }
            }
            Event::Ratio(r) => {
                ed.ratio = r;
                if ed.cropping.is_some() {
                    ed.cropping = Some(photo_stage::fitted(ed.share_ratio()));
                }
            }
            Event::CropApply => {
                if let Some([x0, y0, x1, y1]) = ed.cropping {
                    let (w, h) = ed.size;
                    let px = |v: f32, n: u32| ((v * n as f32).round() as u32).min(n);
                    let (l, r) = (px(x0.min(x1), w), px(x0.max(x1), w));
                    let (t, b) = (px(y0.min(y1), h), px(y0.max(y1), h));
                    if r > l && b > t && (l, t, r, b) != (0, 0, w, h) {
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
            Event::Original(on) => ed.original = on,
            Event::Detail => {
                if !ed.wants_detail() {
                    return Task::none();
                }
                let Some(l) = &ed.loaded else {
                    return Task::none();
                };
                ed.detail_busy = true;
                let look = ed.look();
                let large = l.large.clone();
                let k = f64::from(large.width) / f64::from(l.width.max(1));
                let edits = if ed.original {
                    Vec::new()
                } else {
                    ed.all_edits()
                };
                return crate::attachments::off_thread(
                    move || Arc::new(on_copy(&large, &edits, k)),
                    move |made| msg(Event::DetailMade(look, made)),
                );
            }
            Event::DetailMade(look, made) => {
                ed.detail_busy = false;
                if look == ed.look() {
                    ed.detail = Some((look, Arc::new(photo_view::raster_picture(&made))));
                }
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
                ed.original = false;
                ed.redraw();
            }
            Event::Save => {
                ed.asking = false;
                return self.save_photo_edits();
            }
            Event::Cancel if ed.asking => ed.asking = false,
            Event::Cancel if ed.cropping.is_some() => ed.cropping = None,
            Event::Cancel if ed.changed() && ed.loaded.is_some() => ed.asking = true,
            Event::Cancel | Event::Answer(Answer::Discard) => {
                self.photo_editor = None;
                self.dialog = None;
            }
            Event::Answer(Answer::Stay) => ed.asking = false,
            Event::Answer(Answer::Save) => {
                ed.asking = false;
                return self.save_photo_edits();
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
