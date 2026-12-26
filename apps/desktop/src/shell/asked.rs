//! What a tool asked the host to do once the update is over: a file dialog. One queue, in the order asked.
//!
//! The update's own hooks take what is theirs ([`Asked::took`]); the rest waits for its hook. Leaving the drawing
//! drops what was asked of it and has not been done ([`Asked::clear`]): a late answer must not reach the next one.

/// One thing asked.
#[derive(Debug)]
pub enum Ask {
    /// Metin dosyası yerleştir's file dialog (text_file.rs).
    TextFile,
    /// Resim ekle's file dialog (docs/adr/0192 §5).
    ImageFile,
}

/// The things asked and not yet done.
#[derive(Debug, Default)]
pub struct Asked(Vec<Ask>);

impl Asked {
    pub fn push(&mut self, ask: Ask) {
        self.0.push(ask);
    }

    /// Whether something of this kind was asked, taking every one of them.
    pub fn took(&mut self, is: impl Fn(&Ask) -> bool) -> bool {
        let before = self.0.len();
        self.0.retain(|ask| !is(ask));
        self.0.len() < before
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
    fn each_hook_takes_its_own() {
        let mut asked = Asked::default();
        asked.push(Ask::TextFile);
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
