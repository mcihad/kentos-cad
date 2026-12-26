//! The undo steps a running tool wrote, for its Geri option: the newest goes, as long as the drawing is as the tool
//! left it (docs/adr/9505 §5). Ctrl+Z stays the drawing's own.

use crate::log::Level;
use crate::tool::Context;

/// How many steps the tool wrote and the drawing's revision after the newest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Made {
    count: usize,
    at: Option<u64>,
}

impl Made {
    /// The tool wrote one step just now.
    pub fn note(&mut self, cx: &Context<'_>) {
        self.count += 1;
        self.at = Some(cx.doc.revision());
    }

    /// Whether there is one to take back.
    pub fn any(&self) -> bool {
        self.count > 0
    }

    /// Takes the newest back; when something else changed the drawing since, says so and leaves it.
    pub fn take_back(&mut self, cx: &mut Context<'_>) -> bool {
        if !self.any() {
            return false;
        }
        if self.at != Some(cx.doc.revision()) {
            cx.say(
                Level::Warn,
                "Çizim son adımdan sonra değişti; geri almak için Ctrl+Z kullanın.",
            );
            return false;
        }
        cx.doc.undo();
        self.count -= 1;
        self.at = Some(cx.doc.revision());
        true
    }
}
