//! What a tool asked the host to do once the update is over (plan/bakim.md BK-33): a file dialog, values read off the
//! thread, a command to run. One queue, in the order asked.
//!
//! The update's own hooks take what is theirs ([`Asked::take`]); the rest waits for its hook. Leaving the drawing
//! drops what was asked of it and has not been done ([`Asked::clear`]): a late answer must not reach the next one.

/// One thing asked.
#[derive(Debug)]
pub enum Ask {
    /// Metin dosyası yerleştir's file dialog (text_file.rs).
    TextFile,
    /// Resim ekle's file dialog (docs/adr/0192 §5).
    ImageFile,
    /// A command a tool asked the host to run.
    Command(&'static str),
}

/// The things asked and not yet done.
#[derive(Debug, Default)]
pub struct Asked(Vec<Ask>);

impl Asked {
    pub fn push(&mut self, ask: Ask) {
        self.0.push(ask);
    }

    /// Takes the asks `mine` takes (it gives back what is not its own), in the order they were asked.
    pub fn take<T>(&mut self, mut mine: impl FnMut(Ask) -> Result<T, Ask>) -> Vec<T> {
        let mut taken = Vec::new();
        for ask in std::mem::take(&mut self.0) {
            match mine(ask) {
                Ok(own) => taken.push(own),
                Err(other) => self.0.push(other),
            }
        }
        taken
    }

    /// Whether something of this kind was asked, taking every one of them.
    pub fn took(&mut self, is: impl Fn(&Ask) -> bool) -> bool {
        !self
            .take(|ask| if is(&ask) { Ok(()) } else { Err(ask) })
            .is_empty()
    }

    /// Drops what `is` names (a test that will not have its file dialog).
    pub fn drop_those(&mut self, is: impl Fn(&Ask) -> bool) {
        self.0.retain(|ask| !is(ask));
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_hook_takes_its_own_in_the_order_asked() {
        let mut asked = Asked::default();
        asked.push(Ask::Command("layer.list"));
        asked.push(Ask::TextFile);
        asked.push(Ask::Command("view.zoomExtents"));
        let commands = asked.take(|ask| match ask {
            Ask::Command(id) => Ok(id),
            other => Err(other),
        });
        assert_eq!(commands, ["layer.list", "view.zoomExtents"]);
        assert!(asked.took(|a| matches!(a, Ask::TextFile)));
        assert!(!asked.took(|a| matches!(a, Ask::TextFile)), "taken once");
        assert!(!asked.took(|a| matches!(a, Ask::ImageFile)));
        // What no hook took yet is still there, until the drawing is left.
        asked.push(Ask::ImageFile);
        assert_eq!(asked.0.len(), 1);
        asked.clear();
        assert!(asked.0.is_empty());
    }
}
