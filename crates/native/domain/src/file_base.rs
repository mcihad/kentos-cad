//! The DWG or DXF a drawing stands on (docs/adr/9510): the file's bytes, the drawing as it was in them and which
//! records its objects are. A save writes the difference into the file and leaves the rest of it as it is. Session
//! state: a drawing built from a snapshot has none.
use std::path::PathBuf;
use std::sync::Arc;

use kentos_formats::dxf::keep::Links;

use crate::Document;

pub struct FileBase {
    /// The file as it was read or written.
    pub bytes: Arc<Vec<u8>>,
    pub dwg: bool,
    /// The folder it is in: its links to other files start there.
    pub folder: Option<PathBuf>,
    /// The drawing the file held.
    pub document: Document,
    /// The file's records behind the drawing's objects, by their persistent ids.
    pub links: Links,
}

/// Without the file's bytes and the whole drawing.
impl std::fmt::Debug for FileBase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileBase")
            .field("bytes", &self.bytes.len())
            .field("dwg", &self.dwg)
            .finish_non_exhaustive()
    }
}

impl FileBase {
    /// The base of `document`, which the file `bytes` holds; `links` are its objects' records there.
    pub fn new(
        bytes: Arc<Vec<u8>>,
        dwg: bool,
        folder: Option<PathBuf>,
        document: &Document,
        links: Links,
    ) -> Arc<Self> {
        let mut document = document.reading_copy();
        // The step before is not kept alive by the last.
        document.file_base = None;
        Arc::new(FileBase {
            bytes,
            dwg,
            folder,
            document,
            links,
        })
    }
}

impl Document {
    /// The file a save writes into, when the drawing was opened from one that can be kept.
    pub fn file_base(&self) -> Option<&Arc<FileBase>> {
        self.file_base.as_ref()
    }

    /// Not an edit: what the drawing holds is the same.
    pub fn set_file_base(&mut self, base: Option<Arc<FileBase>>) {
        self.file_base = base;
    }

    /// Its objects' persistent ids in the drawing's order, as text.
    pub fn uid_texts(&self) -> Vec<String> {
        self.entities_with_uids()
            .map(|(uid, _)| uid.to_string())
            .collect()
    }
}
