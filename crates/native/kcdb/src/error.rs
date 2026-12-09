//! Why a file is refused or a drawing cannot be written: a stable code (the specification's table,
//! docs/specs/kcdb-v1.md §9; programs and fixtures compare it) and a Turkish message that says the cause and the fix
//! (CLAUDE.md §8). The project file codec's own refusals pass through with their code (`Kcad`).

use std::fmt;

use kentos_kcad::KcadError;

/// The specification's error codes (§9), in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Code {
    /// No byte at all.
    Empty,
    /// Not an SQLite database, or one another program made (its `application_id` is not KentOS's).
    NotKcdb,
    /// More than the reader holds in memory (`MAX_FILE`).
    TooLarge,
    /// SQLite cannot read the database: its pages are damaged.
    Damaged,
    /// A major version this reader does not read.
    UnsupportedVersion,
    /// A newer minor version's content, or a project file codec newer than this one.
    NewerVersion,
    /// A required extension this reader does not know.
    UnknownExtension,
    /// A table of the format is missing, is not a table or lacks a column.
    BadSchema,
    /// A key of `kcdb_meta` the reader needs is missing.
    MissingMeta,
    /// A part of the drawing (`kcdb_document`) this reader does not know.
    UnknownPart,
    /// A value that does not read: JSON, a UUID, a number, a tree that does not hold together.
    BadValue,
    /// The drawing the tables hold is not the one whose `.kcad` the file names.
    HashMismatch,
    /// The writer's own check: the database it made did not read back to the drawing.
    VerifyFailed,
    /// The file being written over has what this writer must not touch or cannot keep.
    Unwritable,
    /// Not the file's fault: the user stopped the work.
    Cancelled,
    /// SQLite failed for a reason that is not the file's (memory, a limit).
    Sqlite,
    /// The project file codec refused the drawing; its own code is in `kcad`.
    Kcad,
}

impl Code {
    /// The code as the specification and the fixtures write it.
    pub fn as_str(self) -> &'static str {
        match self {
            Code::Empty => "empty",
            Code::NotKcdb => "not_kcdb",
            Code::TooLarge => "too_large",
            Code::Damaged => "damaged",
            Code::UnsupportedVersion => "unsupported_version",
            Code::NewerVersion => "newer_version",
            Code::UnknownExtension => "unknown_extension",
            Code::BadSchema => "bad_schema",
            Code::MissingMeta => "missing_meta",
            Code::UnknownPart => "unknown_part",
            Code::BadValue => "bad_value",
            Code::HashMismatch => "hash_mismatch",
            Code::VerifyFailed => "verify_failed",
            Code::Unwritable => "unwritable",
            Code::Cancelled => "cancelled",
            Code::Sqlite => "sqlite",
            Code::Kcad => "kcad",
        }
    }
}

/// A refusal: its code, its message and, when the project file codec refused, that codec's error.
#[derive(Clone, Debug, PartialEq)]
pub struct KcdbError {
    pub code: Code,
    pub message: String,
    /// The project file codec's error when `code` is `Kcad` (or `Cancelled` from inside it).
    pub kcad: Option<KcadError>,
}

impl KcdbError {
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            kcad: None,
        }
    }

    /// The code as the specification writes it; for a refusal of the project file codec, that codec's code
    /// (`kcad:bad_value`), so a program can tell them apart.
    pub fn code_text(&self) -> String {
        match &self.kcad {
            Some(e) if self.code == Code::Kcad => format!("kcad:{}", e.code.as_str()),
            _ => self.code.as_str().to_owned(),
        }
    }
}

impl From<KcadError> for KcdbError {
    fn from(e: KcadError) -> Self {
        let code = if e.code == kentos_kcad::Code::Cancelled {
            Code::Cancelled
        } else {
            Code::Kcad
        };
        Self {
            code,
            message: e.message.clone(),
            kcad: Some(e),
        }
    }
}

impl fmt::Display for KcdbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.message, self.code_text())
    }
}

impl std::error::Error for KcdbError {}

/// SQLite's failure while reading a file: damage when SQLite says so, a value of another type than the column holds in
/// the format (§4: text, an integer `ord`) or text that is not UTF-8 as a value that does not read, else a failure of
/// its own.
pub(crate) fn reading(e: rusqlite::Error) -> KcdbError {
    if matches!(
        e,
        rusqlite::Error::InvalidColumnType(..)
            | rusqlite::Error::FromSqlConversionFailure(..)
            | rusqlite::Error::IntegralValueOutOfRange(..)
            | rusqlite::Error::Utf8Error(..)
    ) {
        return bad_value(format!("bir sütundaki değer biçimin türünde değil ({e})"));
    }
    if is_damage(&e) {
        return KcdbError::new(
            Code::Damaged,
            format!(
                "Proje veritabanı okunamıyor: SQLite dosyanın sayfalarını bozuk buldu ({e}). Dosyanın bir yedeğini ya da .kcad kopyasını açın."
            ),
        );
    }
    sqlite(e)
}

/// SQLite's failure for a reason that is not the file's; a constraint that refuses a row is the file's own (an index or
/// a check another program added to the format's tables, §7).
pub(crate) fn sqlite(e: rusqlite::Error) -> KcdbError {
    if matches!(&e, rusqlite::Error::SqliteFailure(f, _) if f.code == rusqlite::ErrorCode::ConstraintViolation)
    {
        return KcdbError::new(
            Code::Unwritable,
            format!(
                "Proje veritabanına yazılmadı: dosyadaki bir kısıt çizimi kabul etmedi ({e}). Dosyaya KentOS dışında bir dizin ya da kısıt eklenmiş olabilir; dosyaya dokunulmadı, projeyi başka bir adla kaydedin."
            ),
        );
    }
    KcdbError::new(
        Code::Sqlite,
        format!(
            "Proje veritabanında SQLite hatası: {e}. Bellek yetmemiş olabilir; öbür programları kapatıp yeniden deneyin, sürerse durumu bildirin."
        ),
    )
}

fn is_damage(e: &rusqlite::Error) -> bool {
    matches!(
        e,
        rusqlite::Error::SqliteFailure(f, _)
            if matches!(f.code, rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase)
    )
}

/// A value the file holds that does not read; `what` says where.
pub(crate) fn bad_value(what: impl fmt::Display) -> KcdbError {
    KcdbError::new(
        Code::BadValue,
        format!(
            "Proje veritabanında okunamayan değer: {what}. Dosya KentOS dışında değiştirilmiş ya da bozulmuş olabilir; bir yedeğini ya da .kcad kopyasını açın."
        ),
    )
}

/// The error of work the watcher stopped.
pub(crate) fn cancelled() -> KcdbError {
    KcdbError::new(
        Code::Cancelled,
        "İşlem durduruldu; açık çizime ve dosyaya dokunulmadı.",
    )
}
