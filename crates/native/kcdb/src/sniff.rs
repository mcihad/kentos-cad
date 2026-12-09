//! What a file is by its first bytes (docs/specs/kcdb-v1.md §3, §8): an SQLite database's header and, at its byte 68,
//! the `application_id` that says which program's database it is.

/// SQLite's file header string, the database file's first 16 bytes.
pub const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";
/// `PRAGMA application_id` of a KentOS project database: “KCDB” as a big-endian 32-bit integer.
pub const APPLICATION_ID: u32 = 0x4B43_4442;
/// The `application_id`s of a GeoPackage: “GPKG” (1.2 and later), “GP10” and “GP11” (1.0 and 1.1).
const GEOPACKAGE_IDS: [u32; 3] = [0x4750_4B47, 0x4750_3130, 0x4750_3131];
/// The database header's length: every field a sniffer reads is inside it.
pub const SQLITE_HEADER: usize = 100;

/// What a file is by its content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sniff {
    /// An SQLite database with KentOS's `application_id`: the reader decides the rest.
    Kcdb,
    /// A GeoPackage: its tables are opened as data (CBS), not as a project.
    GeoPackage,
    /// An SQLite database of another program.
    Sqlite,
    /// Nothing at all.
    Empty,
    /// Anything else.
    Foreign,
}

impl Sniff {
    /// As the specification and the fixtures write it.
    pub fn as_str(self) -> &'static str {
        match self {
            Sniff::Kcdb => "kcdb",
            Sniff::GeoPackage => "geopackage",
            Sniff::Sqlite => "sqlite",
            Sniff::Empty => "empty",
            Sniff::Foreign => "foreign",
        }
    }
}

/// What `data` is; reads at most its first 100 bytes, so a program may sniff the start of a file only.
pub fn sniff(data: &[u8]) -> Sniff {
    if data.is_empty() {
        return Sniff::Empty;
    }
    if !data.starts_with(SQLITE_MAGIC) || data.len() < SQLITE_HEADER {
        return Sniff::Foreign;
    }
    match application_id(data) {
        APPLICATION_ID => Sniff::Kcdb,
        id if GEOPACKAGE_IDS.contains(&id) => Sniff::GeoPackage,
        _ => Sniff::Sqlite,
    }
}

/// The header's `application_id` (byte 68, big-endian); 0 when the header is shorter.
pub(crate) fn application_id(data: &[u8]) -> u32 {
    u32_at(data, 68)
}

/// The header's `user_version` (byte 60, big-endian): the format's major version.
pub(crate) fn user_version(data: &[u8]) -> u32 {
    u32_at(data, 60)
}

fn u32_at(data: &[u8], at: usize) -> u32 {
    match data.get(at..at + 4) {
        Some(&[a, b, c, d]) => u32::from_be_bytes([a, b, c, d]),
        _ => 0,
    }
}
