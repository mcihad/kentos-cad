//! The KentOS project database, `.kcdb` v1 (docs/specs/kcdb-v1.md, docs/adr/9408): a project kept in an SQLite file
//! beside the project file, never instead of it. The drawing is in the format's tables (`kcdb_` names: the project's
//! parts, the layer tree, the objects with their ids, the blocks), each value the contract's own JSON; `kcdb_meta`
//! names the SHA-256 of the `.kcad` bytes of the same drawing. Every other table is the file's own: KentOS never reads
//! it and keeps it as it is when it writes the file again, so the data of a later work (ownership, zoning) lives beside
//! the drawing and refers to its objects by their lasting ids.
//!
//! - **Writing** (`encode`, `encode_over`, `encode_parts_over`): the project file codec checks and encodes the drawing
//!   first, its rules deciding what a drawing may hold; the tables are filled in one transaction and the database is
//!   read back to the same `.kcad` bytes before it is handed out.
//! - **Reading** (`to_kcad`, `decode`): the header, the pages, the tables, the versions and the extensions are checked,
//!   the drawing is rebuilt from its rows and encoded again; it is the file's drawing only when those bytes are the
//!   ones `kcdb_meta` names. A program then opens the `.kcad` bytes as it opens a `.kcad`: the same rules, the same
//!   result.
//!
//! Bytes in, bytes out, as `kentos-kcad`: the database is built and read in memory (SQLite's own serialization), so a
//! save stays one atomic write of the file and nothing is left beside it. An independent writer and reader in Python
//! (`tools/kcdb/kcdb.py`) and the fixtures (`fixtures/kcdb/v1`) hold it to the specification.
#![forbid(unsafe_code)]
// A panic stops the program; user data must never cause one (docs/adr/0008).
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

mod error;
mod read;
pub mod schema;
mod sniff;
mod write;

use std::fmt::Write as _;
use std::sync::Arc;

use kentos_contracts::{DocumentSnapshotV2, Entity};
use sha2::{Digest, Sha256};

pub use error::{Code, KcdbError};
pub use kentos_kcad::{Quiet, Step, Watch};
pub use sniff::{APPLICATION_ID, SQLITE_HEADER, SQLITE_MAGIC, Sniff, sniff};

use write::Objects;

/// The file name extension of a project database.
pub const EXTENSION: &str = ".kcdb";
/// The media type of an SQLite database (IANA, `application/vnd.sqlite3`): a project database is one.
pub const MIME: &str = "application/vnd.sqlite3";
/// `kcdb_meta`'s `format`.
pub const FORMAT: &str = "kentos.kcdb";
/// The format's major version: a reader reads only its own.
pub const MAJOR: u32 = 1;
/// The format's minor version: a reader reads every older one, and a newer one whose `min_reader` it reaches.
pub const MINOR: u32 = 0;
/// `PRAGMA user_version` of a file this writer writes: `MAJOR × 10000 + MINOR × 100`, as a GeoPackage writes its own.
pub const USER_VERSION: u32 = MAJOR * 10_000 + MINOR * 100;
/// The largest file read or written: the size up to which SQLite holds a database in memory by default
/// (`SQLITE_MEMDB_DEFAULT_MAXSIZE`) and the desktop reads a project file whole.
pub const MAX_FILE: u64 = 1 << 30;

/// Objects between two reports of a long list (as the project file codec reports them).
pub(crate) const EVERY: usize = 2048;

/// The project database `doc` is saved as: a new file.
pub fn encode(doc: &DocumentSnapshotV2) -> Result<Vec<u8>, KcdbError> {
    encode_over(doc, None, &mut Quiet)
}

/// `encode` over the file it replaces, `previous` its bytes when it is there: when it is a project database, its own
/// tables and the extensions it lists stay as they are and only the drawing's tables are written (§7); a project
/// database this writer cannot keep whole is refused (`unwritable`), any other file is replaced. The stages are
/// reported to `watch` (the project file's writing and reading back, then the tables' writing and reading back), which
/// may stop it.
pub fn encode_over(
    doc: &DocumentSnapshotV2,
    previous: Option<&[u8]>,
    watch: &mut dyn Watch,
) -> Result<Vec<u8>, KcdbError> {
    let kcad = kentos_kcad::encode_verified_watched(doc, watch)?;
    finish(doc, Objects::Plain(&doc.entities), &kcad, previous, watch)
}

/// `encode_over` of a drawing whose objects are held apart, as the open document shares them
/// (`kentos_kcad::encode_verified_parts_watched`): `head` is the drawing with no objects and with their ids, `objects`
/// the objects in the same order. Nothing is copied.
pub fn encode_parts_over(
    head: &DocumentSnapshotV2,
    objects: &[Arc<Entity>],
    previous: Option<&[u8]>,
    watch: &mut dyn Watch,
) -> Result<Vec<u8>, KcdbError> {
    let kcad = kentos_kcad::encode_verified_parts_watched(head, objects, watch)?;
    finish(head, Objects::Shared(objects), &kcad, previous, watch)
}

/// The database of a drawing whose verified `.kcad` bytes are `kcad`, read back before it is handed out: a save writes
/// only a file that opens again to the same drawing.
fn finish(
    head: &DocumentSnapshotV2,
    objects: Objects<'_>,
    kcad: &[u8],
    previous: Option<&[u8]>,
    watch: &mut dyn Watch,
) -> Result<Vec<u8>, KcdbError> {
    let data = write::database(head, objects, kcad, previous, watch)?;
    if data.len() as u64 > MAX_FILE {
        return Err(KcdbError::new(
            Code::TooLarge,
            format!(
                "Proje veritabanı {} bayt olurdu; KentOS en çok {MAX_FILE} baytlık bir .kcdb açar. Projeyi .kcad olarak kaydedin.",
                data.len()
            ),
        ));
    }
    read::report(watch, Step::Verifying)?;
    match to_kcad_watched(&data, watch) {
        Ok(back) if back == kcad => Ok(data),
        Ok(_) => Err(unverified("çizimin baytları farklı")),
        Err(e) if e.code == Code::Cancelled => Err(e),
        Err(e) => Err(unverified(&e.message)),
    }
}

fn unverified(what: &str) -> KcdbError {
    KcdbError::new(
        Code::VerifyFailed,
        format!(
            "Proje veritabanı kaydedilmedi: yazılan veritabanı geri okununca çizimle aynı çıkmadı ({what}). Bu bir yazılım hatasıdır; eski dosyaya dokunulmadı. Projeyi .kcad olarak kaydedin ve durumu bildirin."
        ),
    )
}

/// The `.kcad` bytes of the drawing a project database holds, checked against the SHA-256 the file names: a program
/// opens them as it opens a `.kcad` (`kentos_kcad::decode`), with the same rules and the same result.
pub fn to_kcad(data: &[u8]) -> Result<Vec<u8>, KcdbError> {
    to_kcad_watched(data, &mut Quiet)
}

/// `to_kcad`, the project and its objects reported to `watch` as they are read (then the check, as `Checking`), which
/// may stop it.
pub fn to_kcad_watched(data: &[u8], watch: &mut dyn Watch) -> Result<Vec<u8>, KcdbError> {
    let db = read::open(data)?;
    let meta = read::meta(&db)?;
    read::check_extensions(&db, false)?;
    let doc = read::drawing(&db, watch)?;
    drop(db);
    read::kcad(&doc, &meta, watch)
}

/// The drawing a project database holds: `to_kcad`, then the project file's reader.
pub fn decode(data: &[u8]) -> Result<DocumentSnapshotV2, KcdbError> {
    decode_watched(data, &mut Quiet)
}

/// `decode`, reported to `watch`, which may stop it.
pub fn decode_watched(data: &[u8], watch: &mut dyn Watch) -> Result<DocumentSnapshotV2, KcdbError> {
    let kcad = to_kcad_watched(data, watch)?;
    Ok(kentos_kcad::decode_watched(&kcad, watch)?)
}

/// The SHA-256 of `data` as 64 lowercase hexadecimal digits, hashed in chunks as the project file codec hashes.
pub(crate) fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    for chunk in data.chunks(1 << 20) {
        hasher.update(chunk);
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in &digest[..] {
        let _ = write!(out, "{byte:02x}");
    }
    out
}
