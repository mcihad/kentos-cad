//! A reader's refusal by its kind (plan/bakim.md BK-54): the file is not of the format, of it in a form the reader does
//! not take, larger than the reader reads, or broken. The message says what and why in the file's words; a command
//! answers with the kind's code (`import_wrong_format`, `import_unsupported`, `import_too_large`, `import_unreadable`),
//! never with one read from the words. A text refusal of a helper is a broken file's (`From<String>`). Here, under
//! every reader (the zip archive's, the formats', the GeoPackage's), so that each says its kind.

use std::fmt;

/// Why a file was not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Not of the format it was read as: its first bytes, its root, an archive without the format's file.
    NotThisFormat(String),
    /// Of the format, in a form the reader does not take: an encoding, a depth past the reader's, a compression method.
    Unsupported(String),
    /// Larger than the reader reads: more entries or bytes than its limit, a compression ratio no file has.
    TooLarge(String),
    /// Of the format but broken, cut short or empty.
    Broken(String),
}

impl Fault {
    /// What is said.
    pub fn message(&self) -> &str {
        match self {
            Fault::NotThisFormat(m)
            | Fault::Unsupported(m)
            | Fault::TooLarge(m)
            | Fault::Broken(m) => m,
        }
    }

    pub fn into_message(self) -> String {
        match self {
            Fault::NotThisFormat(m)
            | Fault::Unsupported(m)
            | Fault::TooLarge(m)
            | Fault::Broken(m) => m,
        }
    }

    /// The same kind with `f` over its message (a caller's words around the reader's).
    pub fn map(self, f: impl FnOnce(String) -> String) -> Fault {
        match self {
            Fault::NotThisFormat(m) => Fault::NotThisFormat(f(m)),
            Fault::Unsupported(m) => Fault::Unsupported(f(m)),
            Fault::TooLarge(m) => Fault::TooLarge(f(m)),
            Fault::Broken(m) => Fault::Broken(f(m)),
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl From<String> for Fault {
    fn from(message: String) -> Self {
        Fault::Broken(message)
    }
}

impl From<&str> for Fault {
    fn from(message: &str) -> Self {
        Fault::Broken(message.to_owned())
    }
}

impl From<Fault> for String {
    fn from(fault: Fault) -> Self {
        fault.into_message()
    }
}
