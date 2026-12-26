//! A drawing saved into the DXF it was opened from (docs/adr/9510): what KentOS changed is written, the rest of the
//! file stays as it was, records KentOS does not read among them. `parts` takes the file apart, `side` compares the
//! drawing as opened with the drawing now, `merge` and `patch` change the records, `assemble` writes the file.
mod assemble;
pub mod compare;
mod groups;
mod links;
mod merge;
pub mod parts;
mod patch;
mod side;
mod text;

pub use assemble::{Merged, merge};
pub use links::of_written;
pub use side::{Sheet, Written};

use parts::File;

/// Why a file cannot be kept as it is and is written whole again (in the user's words).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeedsWhole(pub String);

/// Objects in the drawing's order: each one's key and its records' handles.
pub type Keyed = Vec<(String, Vec<u64>)>;

/// The records of the file behind a drawing's objects: each object's key and its records' handles, in the drawing's
/// order.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Links {
    pub model: Keyed,
    pub blocks: Vec<BlockLinks>,
    /// A sheet's objects by its id.
    pub sheets: Vec<(String, Keyed)>,
    /// Records of one object with another's: a leader and its note.
    pub joined: Vec<(u64, u64)>,
}

/// A block's objects in the definition's order.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BlockLinks {
    pub name: String,
    pub objects: Vec<Vec<u64>>,
    pub attributes: Vec<u64>,
}

/// What a save did to the file's objects.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub kept: usize,
    pub changed: usize,
    pub added: usize,
    pub removed: usize,
}

/// The version ($ACADVER) of the DXF text `bytes`.
pub fn version(bytes: &[u8]) -> Option<String> {
    let file = File::read(bytes).ok()?;
    file.variable("$ACADVER").map(str::to_owned)
}

/// Whether the file has what keeping it needs: the 2000 format or later, a handle on every record, its tables and its
/// root dictionary.
pub(crate) fn keepable(file: &File<'_>) -> Result<(), NeedsWhole> {
    let no = |why: &str| Err(NeedsWhole(why.to_owned()));
    if file.variable("$ACADVER").unwrap_or("") < "AC1015" {
        return no("dosya 2000 biçiminden eski");
    }
    if file.root().is_none()
        || [
            "LAYER",
            "LTYPE",
            "STYLE",
            "APPID",
            "DIMSTYLE",
            "BLOCK_RECORD",
        ]
        .iter()
        .any(|t| file.table(t).is_none())
    {
        return no("dosyanın tabloları ya da sözlükleri eksik");
    }
    let mut seen = std::collections::HashSet::new();
    if file
        .records()
        .any(|r| r.handle == 0 || !seen.insert(r.handle))
    {
        return no("dosyadaki kayıtların tanıtıcıları eksik ya da yinelenmiş");
    }
    let space = file
        .blocks()
        .iter()
        .any(|b| b.name().eq_ignore_ascii_case(b"*Model_Space"));
    if !space {
        return no("dosyanın model uzayı bloğu yok");
    }
    Ok(())
}

/// Whether a DXF can be kept as it is when the drawing is saved into it.
pub fn check(bytes: &[u8]) -> Result<(), NeedsWhole> {
    keepable(&File::read(bytes).map_err(NeedsWhole)?)
}
