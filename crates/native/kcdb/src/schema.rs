//! The format's tables (docs/specs/kcdb-v1.md §4–§7): their definitions as a writer makes them, the columns a reader
//! needs of each, the keys of `kcdb_meta` and the parts of the drawing `kcdb_document` holds. The definitions are the
//! specification's text: the independent writer (`tools/kcdb/kcdb.py`) makes the same tables.

use rusqlite::{Connection, OptionalExtension};

use crate::error::{Code, KcdbError, reading};

/// Every table, index and other object of the format is named with this prefix; any other name is the file's own
/// (§7: KentOS never reads it and keeps it as it is when it writes the file again).
pub const PREFIX: &str = "kcdb_";

pub const META: &str = "kcdb_meta";
pub const DOCUMENT: &str = "kcdb_document";
pub const LAYERS: &str = "kcdb_layers";
pub const ENTITIES: &str = "kcdb_entities";
pub const BLOCKS: &str = "kcdb_blocks";
pub const EXTENSIONS: &str = "kcdb_extensions";

/// The format's objects as a writer makes them, in this order (§4). SQLite keeps each statement's text in
/// `sqlite_schema`; the generated columns read the definition's JSON, so a query can name an object's kind and layer
/// and a layer's name without a second copy of them.
pub const CREATE: &str = "CREATE TABLE kcdb_meta (
  key TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL
) WITHOUT ROWID;
CREATE TABLE kcdb_document (
  part TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL CHECK (json_valid(value))
) WITHOUT ROWID;
CREATE TABLE kcdb_layers (
  ord INTEGER PRIMARY KEY,
  id TEXT NOT NULL UNIQUE,
  parent TEXT REFERENCES kcdb_layers (id),
  definition TEXT NOT NULL CHECK (json_valid(definition)),
  name TEXT GENERATED ALWAYS AS (json_extract(definition, '$.name')) VIRTUAL,
  type TEXT GENERATED ALWAYS AS (json_extract(definition, '$.type')) VIRTUAL
);
CREATE TABLE kcdb_entities (
  ord INTEGER PRIMARY KEY,
  uid TEXT NOT NULL UNIQUE CHECK (length(uid) = 36),
  definition TEXT NOT NULL CHECK (json_valid(definition)),
  kind TEXT GENERATED ALWAYS AS (json_extract(definition, '$.kind')) VIRTUAL,
  layer_id TEXT GENERATED ALWAYS AS (json_extract(definition, '$.layerId')) VIRTUAL
);
CREATE INDEX kcdb_entities_layer ON kcdb_entities (layer_id);
CREATE TABLE kcdb_blocks (
  ord INTEGER PRIMARY KEY,
  definition TEXT NOT NULL CHECK (json_valid(definition)),
  name TEXT GENERATED ALWAYS AS (json_extract(definition, '$.name')) VIRTUAL
);
CREATE TABLE kcdb_extensions (
  table_name TEXT,
  column_name TEXT,
  extension_name TEXT NOT NULL,
  definition TEXT NOT NULL,
  scope TEXT NOT NULL CHECK (scope IN ('read-write', 'write-only')),
  CONSTRAINT kcdb_extensions_tce UNIQUE (table_name, column_name, extension_name)
);";

/// The tables a reader needs and the columns it reads of each (§4); a table may have more columns.
pub(crate) const COLUMNS: [(&str, &[&str]); 6] = [
    (META, &["key", "value"]),
    (DOCUMENT, &["part", "value"]),
    (LAYERS, &["ord", "id", "parent", "definition"]),
    (ENTITIES, &["ord", "uid", "definition"]),
    (BLOCKS, &["ord", "definition"]),
    (
        EXTENSIONS,
        &[
            "table_name",
            "column_name",
            "extension_name",
            "definition",
            "scope",
        ],
    ),
];

/// The tables whose rows are the drawing: a writer replaces them whole; `kcdb_extensions` it keeps.
pub(crate) const DRAWING_TABLES: [&str; 5] = [META, DOCUMENT, LAYERS, ENTITIES, BLOCKS];

/// `kcdb_meta`'s keys (§5).
pub mod meta {
    /// `kentos.kcdb`.
    pub const FORMAT: &str = "format";
    /// The writer's version of the format, `MAJOR.MINOR`.
    pub const VERSION: &str = "version";
    /// The oldest reader version that reads the file correctly, `MAJOR.MINOR`.
    pub const MIN_READER: &str = "min_reader";
    /// The SHA-256 of the drawing's `.kcad` bytes, 64 lowercase hexadecimal digits.
    pub const KCAD_SHA256: &str = "kcad_sha256";
    /// Their number, in decimal.
    pub const KCAD_LENGTH: &str = "kcad_length";
    /// The required extensions those bytes name, a JSON array of names (docs/specs/kcad-v2.md §3.6.1).
    pub const KCAD_EXTENSIONS: &str = "kcad_extensions";
    /// Their header's `minReaderMinor` (docs/specs/kcad-v2.md §3.2), in decimal.
    pub const KCAD_MIN_READER_MINOR: &str = "kcad_min_reader_minor";
    /// Information only: the program that wrote the file.
    pub const WRITTEN_BY: &str = "written_by";
}

/// The members of the drawing's contract JSON (`DocumentSnapshotV2`) that `kcdb_document` holds, one row each when
/// the JSON has them (§6.1). The layer tree, the objects with their ids and the block definitions have tables of their
/// own (`TABLED`).
pub const PARTS: [&str; 16] = [
    "format",
    "version",
    "name",
    "settings",
    "origin",
    "homeView",
    "activeLayer",
    "styles",
    "projectId",
    "migratedFrom",
    "sheets",
    "arrays",
    "dimensionSets",
    "casework",
    "constraints",
    "requests",
];

/// The members with tables of their own.
pub const TABLED: [&str; 4] = ["layers", "entities", "uids", "blocks"];

/// Checks that every table a reader needs is an ordinary table with the columns it reads (§4). `writing` words the
/// refusal for a writer about to write over the file.
pub(crate) fn check(db: &Connection, writing: bool) -> Result<(), KcdbError> {
    for (table, columns) in COLUMNS {
        let found: Option<(String, Option<String>)> = db
            .query_row(
                "SELECT type, sql FROM sqlite_schema WHERE name = ?1",
                [table],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(reading)?;
        let problem = match found {
            None => Some(format!("“{table}” tablosu yok")),
            Some((kind, _)) if kind != "table" => {
                Some(format!("“{table}” bir tablo değil ({kind})"))
            }
            Some((_, Some(sql))) if is_virtual(&sql) => Some(format!("“{table}” bir sanal tablo")),
            Some(_) => {
                let mut have = db
                    .prepare("SELECT name FROM pragma_table_xinfo(?1)")
                    .map_err(reading)?;
                let names: Vec<String> = have
                    .query_map([table], |r| r.get(0))
                    .map_err(reading)?
                    .collect::<Result<_, _>>()
                    .map_err(reading)?;
                columns
                    .iter()
                    .find(|c| !names.iter().any(|n| n == *c))
                    .map(|c| format!("“{table}” tablosunda “{c}” sütunu yok"))
            }
        };
        if let Some(problem) = problem {
            return Err(bad_schema(&problem, writing));
        }
    }
    Ok(())
}

/// A virtual table's statement (`CREATE VIRTUAL TABLE …`): its rows are a module's, not the file's.
fn is_virtual(sql: &str) -> bool {
    let mut words = sql.split_ascii_whitespace();
    words
        .next()
        .is_some_and(|w| w.eq_ignore_ascii_case("create"))
        && words
            .next()
            .is_some_and(|w| w.eq_ignore_ascii_case("virtual"))
}

fn bad_schema(problem: &str, writing: bool) -> KcdbError {
    if writing {
        KcdbError::new(
            Code::Unwritable,
            format!(
                "Var olan proje veritabanının üzerine yazılmadı: {problem}. Dosyanın öbür tabloları kaybolmasın diye dokunulmadı; projeyi başka bir adla kaydedin."
            ),
        )
    } else {
        KcdbError::new(
            Code::BadSchema,
            format!(
                "Proje veritabanının yapısı bozuk: {problem}. Dosya KentOS dışında değiştirilmiş olabilir; bir yedeğini ya da .kcad kopyasını açın."
            ),
        )
    }
}
