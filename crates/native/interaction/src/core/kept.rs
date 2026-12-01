//! The short texts and number lists the tools' [`crate::tool::Memory`] keeps, which is `Copy` (split from tool.rs):
//! an attribute's name, a network's id, a library symbol's id, Ara nokta's distances, Hizmet alanı's breaks, the
//! annotation tools' heights.

use kentos_commands::AnnotationKind;

/// A short text kept in [`crate::tool::Memory`], which is `Copy`: at most `BYTES / 4` characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Text<const BYTES: usize> {
    len: u16,
    bytes: [u8; BYTES],
}

/// An attribute's name, a network's id: at most 60 characters.
pub type Name = Text<240>;
/// A library symbol's id (Sembol yerleştir, docs/adr/9377): at most 160 characters.
pub type LongName = Text<640>;

impl<const BYTES: usize> Text<BYTES> {
    pub const MAX_CHARS: usize = BYTES / 4;
    /// The empty text.
    pub const EMPTY: Self = Self {
        len: 0,
        bytes: [0; BYTES],
    };

    /// The text, or `None` when it is longer than [`Text::MAX_CHARS`] characters.
    pub fn new(text: &str) -> Option<Self> {
        if text.chars().count() > Self::MAX_CHARS {
            return None;
        }
        let mut bytes = [0; BYTES];
        bytes[..text.len()].copy_from_slice(text.as_bytes());
        Some(Self {
            len: text.len() as u16,
            bytes,
        })
    }

    pub fn as_str(&self) -> &str {
        // Written from a `&str` in `new`: always UTF-8.
        std::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or_default()
    }
}

/// A short list of numbers typed as one answer (Ara nokta's distances and
/// ratios), kept in [`crate::tool::Memory`], which is `Copy`: at most [`Values::MAX`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Values {
    len: u8,
    v: [f64; Values::MAX],
}

impl Values {
    pub const MAX: usize = 32;

    /// The list, or `None` when it is longer than [`Values::MAX`].
    pub fn from_slice(list: &[f64]) -> Option<Self> {
        if list.len() > Self::MAX {
            return None;
        }
        let mut v = [0.0; Self::MAX];
        v[..list.len()].copy_from_slice(list);
        Some(Self {
            len: list.len() as u8,
            v,
        })
    }

    pub fn as_slice(&self) -> &[f64] {
        &self.v[..usize::from(self.len)]
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl Default for Values {
    fn default() -> Self {
        Self {
            len: 0,
            v: [0.0; Self::MAX],
        }
    }
}

/// The annotation tools' heights typed in one drawing, paper mm, by
/// [`AnnotationKind`] (docs/adr/0205 §2); none: the project's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heights([Option<f64>; 7]);

impl Heights {
    /// What `kind`'s tool was given in this drawing; none while it is the project's.
    pub fn get(&self, kind: AnnotationKind) -> Option<f64> {
        self.0[kind as usize]
    }

    /// `kind`'s tool given `mm` (none: the project's again).
    pub fn set(&mut self, kind: AnnotationKind, mm: Option<f64>) {
        self.0[kind as usize] = mm;
    }

    /// `kind`'s height as a prompt writes it: the one held (a tool's seen
    /// memory holds them all, `Context::seen_memory`), else its default.
    pub fn mm(&self, kind: AnnotationKind) -> f64 {
        self.get(kind).unwrap_or_else(|| kind.default_mm())
    }
}
