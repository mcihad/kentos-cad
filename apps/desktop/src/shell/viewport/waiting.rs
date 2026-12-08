//! A frame that leaves work for the next wakes the window for it (plan/bakim.md BK-104): the glyph atlas's letters
//! past their time (docs/adr/9212 §5), the styled atlas's images (docs/adr/0090). The area asks for the next frame as
//! one begins (`Viewport::update`), but the renderer learns what it left only as it draws, after the frame began: a
//! last frame begins none, and its letters waited for the pointer to move (a dimension read “8” for “8.000”).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use iced::futures::Stream;
use iced::futures::StreamExt;
use iced::futures::channel::mpsc::{self, UnboundedSender};

/// Where a frame's wake goes: the window's subscription once it listens.
struct Ear {
    out: Mutex<Option<UnboundedSender<()>>>,
    /// A wake is on its way: the frames before it is heard send no other.
    told: AtomicBool,
}

impl Ear {
    const fn new() -> Self {
        Self {
            out: Mutex::new(None),
            told: AtomicBool::new(false),
        }
    }

    fn wake(&self) {
        if self.told.swap(true, Ordering::AcqRel) {
            return;
        }
        let out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        if out.as_ref().is_none_or(|o| o.unbounded_send(()).is_err()) {
            self.told.store(false, Ordering::Release);
        }
    }

    fn listen(&'static self) -> impl Stream<Item = crate::app::Message> {
        let (out, wakes) = mpsc::unbounded();
        *self.out.lock().unwrap_or_else(PoisonError::into_inner) = Some(out);
        self.told.store(false, Ordering::Release);
        wakes.map(move |()| {
            self.told.store(false, Ordering::Release);
            crate::app::Message::FrameWaits
        })
    }
}

static EAR: Ear = Ear::new();

/// The window woken for another frame: the frame just drawn left work for it.
pub(crate) fn wake() {
    EAR.wake();
}

/// The window's message each time a frame left work for the next: a message draws the window again.
pub fn woken() -> impl Stream<Item = crate::app::Message> {
    EAR.listen()
}

#[cfg(test)]
mod tests {
    use iced::futures::FutureExt;

    use super::*;

    /// A wake is heard as one message, however many frames left work before it was; the next frame that leaves work
    /// wakes it again. Nothing is sent before the window listens.
    #[test]
    fn a_frame_that_leaves_work_wakes_the_window_once() {
        static OWN: Ear = Ear::new();
        OWN.wake();
        let mut wakes = Box::pin(OWN.listen());
        let mut heard = || match wakes.next().now_or_never() {
            Some(Some(crate::app::Message::FrameWaits)) => true,
            None => false,
            Some(_) => panic!("another message"),
        };
        assert!(!heard(), "none before it listened");
        OWN.wake();
        OWN.wake();
        assert!(heard());
        assert!(!heard(), "one message for two frames");
        OWN.wake();
        assert!(heard());
    }

    /// A picture of a drawing with a dimension, taken as the owner's are: the frame it is has every letter the
    /// glyph layer was given (the dimension's “8.000”, the north arrow's letter, the scale bar's), none left for a
    /// frame after; the first frame of a new atlas leaves some past their time.
    #[test]
    fn a_picture_has_every_letter_of_the_drawing() {
        use crate::app::{App, Message};

        let mut app = crate::files_testing::app_with_drawing();
        crate::tools_scenes::open(&mut app, crate::elevation_scenes::elevation_ground());
        let size = iced::Size::new(1100.0, 650.0);
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = kentos_ui::snapshot::Snapshot::new(size).expect("a renderer");
        assert!(
            snapshot.renderer_name().contains("wgpu"),
            "the drawing area is drawn by the GPU renderer only, got {}",
            snapshot.renderer_name()
        );
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let _ = snapshot.render(app.view(), &app.theme());
        let status = app.viewport.status();
        assert!(status.stats.glyphs >= 5, "{:?}", status.stats);
        assert!(!status.glyphs_pending, "letters left for another frame");
    }
}
