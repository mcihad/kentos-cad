//! Writing a project database (docs/specs/kcdb-v1.md §4–§7): the drawing in the format's tables, `kcdb_meta` naming
//! the `.kcad` bytes of the same drawing, built in memory and handed over as the file's bytes. Over a database that is
//! there, only the drawing's tables are replaced: the file's own tables and the extensions stay as they are.

use std::collections::HashSet;
use std::sync::Arc;

use kentos_contracts::{DocumentSnapshotV2, Entity, LayerNode};
use kentos_kcad::{Step, Watch};
use rusqlite::{Connection, MAIN_DB, Transaction, params};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::error::{Code, KcdbError, sqlite};
use crate::read::{self, report};
use crate::schema::{self, BLOCKS, CREATE, DOCUMENT, ENTITIES, LAYERS, META, PREFIX, meta};
use crate::sniff::{self, APPLICATION_ID, Sniff};
use crate::{EVERY, FORMAT, MAJOR, MINOR, USER_VERSION, sha256_hex};

/// The drawing's objects as the caller holds them: in the snapshot, or apart and shared as the open document keeps
/// them (`kentos_kcad::encode_verified_parts_watched`).
#[derive(Clone, Copy)]
pub(crate) enum Objects<'a> {
    Plain(&'a [Entity]),
    Shared(&'a [Arc<Entity>]),
}

impl<'a> Objects<'a> {
    fn len(self) -> usize {
        match self {
            Objects::Plain(o) => o.len(),
            Objects::Shared(o) => o.len(),
        }
    }

    fn get(self, i: usize) -> Option<&'a Entity> {
        match self {
            Objects::Plain(o) => o.get(i),
            Objects::Shared(o) => o.get(i).map(Arc::as_ref),
        }
    }
}

/// The database's bytes: `head` (the drawing, its objects aside or not, with their ids) and `objects`, whose verified
/// `.kcad` bytes are `kcad`, over `previous` when it is a project database whose own tables are kept.
pub(crate) fn database(
    head: &DocumentSnapshotV2,
    objects: Objects<'_>,
    kcad: &[u8],
    previous: Option<&[u8]>,
    watch: &mut dyn Watch,
) -> Result<Vec<u8>, KcdbError> {
    if head.uids.len() != objects.len() {
        return Err(bug("nesne sayısı ile kimlik sayısı farklı"));
    }
    let header = kentos_kcad::header_of(kcad)?;
    let (mut db, over) = open(previous)?;
    let tx = db.transaction().map_err(sqlite)?;
    if over {
        for table in schema::DRAWING_TABLES {
            tx.execute(&format!("DELETE FROM {table}"), [])
                .map_err(sqlite)?;
        }
    }
    put_meta(&tx, kcad, &header)?;
    put_parts(&tx, head)?;
    put_layers(&tx, &head.layers)?;
    put_entities(&tx, head, objects, watch)?;
    put_blocks(&tx, head)?;
    tx.commit().map_err(sqlite)?;
    let data = db.serialize(MAIN_DB).map_err(sqlite)?;
    Ok(data.to_vec())
}

/// A new database with the format's tables, or `previous` when it is a project database this writer may write over
/// (then `true`).
fn open(previous: Option<&[u8]>) -> Result<(Connection, bool), KcdbError> {
    if let Some(data) = previous.filter(|d| sniff::sniff(d) == Sniff::Kcdb) {
        return Ok((over(data)?, true));
    }
    let db = Connection::open_in_memory().map_err(sqlite)?;
    db.execute_batch(&format!(
        "PRAGMA application_id = {APPLICATION_ID}; PRAGMA user_version = {USER_VERSION}; {CREATE}"
    ))
    .map_err(sqlite)?;
    Ok((db, false))
}

/// The database that is there, checked before anything of it is replaced (§7): its version, pages, tables and
/// extensions, and no trigger on the format's tables (replacing their rows would run it).
fn over(data: &[u8]) -> Result<Connection, KcdbError> {
    read::check_header(data).map_err(|e| match e.code {
        Code::UnsupportedVersion | Code::TooLarge => unwritable(&e.message),
        _ => unwritable("dosya okunamıyor"),
    })?;
    let db = read::deserialize(data, false).map_err(|_| unwritable("dosya okunamıyor"))?;
    let verdict = db.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0));
    if !matches!(verdict.as_deref(), Ok("ok")) {
        return Err(unwritable(
            "SQLite dosyanın sayfalarını bozuk buldu; yazılsaydı bozukluk büyüyebilirdi",
        ));
    }
    schema::check(&db, true)?;
    read::check_extensions(&db, true)?;
    let triggers: i64 = db
        .query_row(
            "SELECT count(*) FROM sqlite_schema WHERE type = 'trigger' AND substr(tbl_name, 1, 5) = ?1",
            [PREFIX],
            |r| r.get(0),
        )
        .map_err(sqlite)?;
    if triggers > 0 {
        return Err(unwritable(&format!(
            "dosyada KentOS'un tablolarına ({PREFIX}…) bağlı tetikleyici var; KentOS bu tabloları yazarken onlar çalışırdı"
        )));
    }
    // The file's own tables may refer to the format's (§7): no reference is enforced and nothing cascades. What is
    // deleted is overwritten: a drawing's earlier objects do not stay readable in the file's free pages.
    db.execute_batch(&format!(
        "PRAGMA foreign_keys = OFF; PRAGMA secure_delete = ON; PRAGMA user_version = {USER_VERSION};"
    ))
    .map_err(sqlite)?;
    Ok(db)
}

fn put_meta(
    tx: &Transaction<'_>,
    kcad: &[u8],
    header: &kentos_kcad::Header,
) -> Result<(), KcdbError> {
    let extensions = serde_json::to_string(&header.extensions).map_err(|e| bug(&e.to_string()))?;
    let rows: [(&str, String); 8] = [
        (meta::FORMAT, FORMAT.to_owned()),
        (meta::VERSION, format!("{MAJOR}.{MINOR}")),
        (meta::MIN_READER, format!("{MAJOR}.0")),
        (meta::KCAD_SHA256, sha256_hex(kcad)),
        (meta::KCAD_LENGTH, kcad.len().to_string()),
        (meta::KCAD_EXTENSIONS, extensions),
        (
            meta::KCAD_MIN_READER_MINOR,
            header.min_reader_minor.to_string(),
        ),
        (
            meta::WRITTEN_BY,
            format!("KentOS {}", env!("CARGO_PKG_VERSION")),
        ),
    ];
    let mut stmt = tx
        .prepare(&format!("INSERT INTO {META} (key, value) VALUES (?1, ?2)"))
        .map_err(sqlite)?;
    for (key, value) in rows {
        stmt.execute(params![key, value]).map_err(sqlite)?;
    }
    Ok(())
}

/// The members of the drawing's JSON but its tabled ones, one row each, as the contract's JSON has them (§6.1). Every
/// member is named: a member the contract gains does not compile until it has its place here, in `schema::PARTS` and
/// in the specification.
fn put_parts(tx: &Transaction<'_>, head: &DocumentSnapshotV2) -> Result<(), KcdbError> {
    let DocumentSnapshotV2 {
        format,
        version,
        name,
        settings,
        origin,
        home_view,
        layers: _,
        active_layer,
        entities: _,
        uids: _,
        styles,
        blocks: _,
        project_id,
        migrated_from,
        sheets,
        arrays,
        dimension_sets,
        casework,
        constraints,
        requests,
    } = head;
    let mut parts: Vec<(&str, Value)> = vec![
        ("format", json(format)?),
        ("version", json(version)?),
        ("name", json(name)?),
        ("settings", json(settings)?),
        ("origin", json(origin)?),
        ("activeLayer", json(active_layer)?),
        ("styles", json(styles)?),
    ];
    // As the contract skips them in its JSON (`skip_serializing_if`).
    if let Some(v) = home_view {
        parts.push(("homeView", json(v)?));
    }
    if let Some(v) = project_id {
        parts.push(("projectId", json(v)?));
    }
    if let Some(v) = migrated_from {
        parts.push(("migratedFrom", json(v)?));
    }
    if let Some(v) = sheets {
        parts.push(("sheets", json(v)?));
    }
    if !arrays.is_empty() {
        parts.push(("arrays", json(arrays)?));
    }
    if !dimension_sets.is_empty() {
        parts.push(("dimensionSets", json(dimension_sets)?));
    }
    if !casework.is_empty() {
        parts.push(("casework", json(casework)?));
    }
    if !constraints.is_empty() {
        parts.push(("constraints", json(constraints)?));
    }
    if !requests.is_empty() {
        parts.push(("requests", json(requests)?));
    }
    let mut stmt = tx
        .prepare(&format!(
            "INSERT INTO {DOCUMENT} (part, value) VALUES (?1, ?2)"
        ))
        .map_err(sqlite)?;
    for (part, value) in parts {
        stmt.execute(params![part, value.to_string()])
            .map_err(sqlite)?;
    }
    Ok(())
}

/// The layer tree, a row per node in depth-first order with its parent's id (§6.2); the node's JSON without its id and
/// its children.
fn put_layers(tx: &Transaction<'_>, layers: &[LayerNode]) -> Result<(), KcdbError> {
    let Value::Array(roots) = json(layers)? else {
        return Err(bug("katman ağacı bir JSON dizisi değil"));
    };
    let mut stmt = tx
        .prepare(&format!(
            "INSERT INTO {LAYERS} (ord, id, parent, definition) VALUES (?1, ?2, ?3, ?4)"
        ))
        .map_err(sqlite)?;
    let mut seen: HashSet<String> = HashSet::new();
    let mut ord = 0i64;
    let mut stack: Vec<(Value, Option<String>)> =
        roots.into_iter().rev().map(|n| (n, None)).collect();
    while let Some((node, parent)) = stack.pop() {
        let Value::Object(mut definition) = node else {
            return Err(bug("katman düğümü bir JSON nesnesi değil"));
        };
        let Some(Value::String(id)) = definition.remove("id") else {
            return Err(bug("katman düğümünün kimliği yok"));
        };
        let children = match definition.remove("children") {
            Some(Value::Array(children)) => children,
            None => Vec::new(),
            Some(_) => return Err(bug("katman düğümünün altı bir dizi değil")),
        };
        if !seen.insert(id.clone()) {
            return Err(KcdbError::new(
                Code::BadValue,
                format!(
                    "Proje veritabanı yazılmadı: çizimde “{id}” kimlikli iki katman var; bir projede katman kimliği tektir. Projeyi .kcad olarak kaydedin ve durumu bildirin."
                ),
            ));
        }
        ord += 1;
        stmt.execute(params![
            ord,
            id,
            parent,
            Value::Object(definition).to_string()
        ])
        .map_err(sqlite)?;
        stack.extend(children.into_iter().rev().map(|c| (c, Some(id.clone()))));
    }
    Ok(())
}

/// The objects in their order with their ids, without the open document's slot (§6.3).
fn put_entities(
    tx: &Transaction<'_>,
    head: &DocumentSnapshotV2,
    objects: Objects<'_>,
    watch: &mut dyn Watch,
) -> Result<(), KcdbError> {
    let total = objects.len();
    let mut stmt = tx
        .prepare(&format!(
            "INSERT INTO {ENTITIES} (ord, uid, definition) VALUES (?1, ?2, ?3)"
        ))
        .map_err(sqlite)?;
    for (i, uid) in head.uids.iter().enumerate() {
        let entity = objects.get(i).ok_or_else(|| bug("nesne eksik"))?;
        let mut definition = members(entity)?;
        definition.remove("id");
        let ord = i64::try_from(i + 1).map_err(|_| bug("nesne sayısı"))?;
        stmt.execute(params![
            ord,
            uid.to_text(),
            Value::Object(definition).to_string()
        ])
        .map_err(sqlite)?;
        if (i + 1) % EVERY == 0 {
            report(watch, Step::Writing { done: i + 1, total })?;
        }
    }
    report(watch, Step::Writing { done: total, total })
}

/// The block definitions in their order (§6.4).
fn put_blocks(tx: &Transaction<'_>, head: &DocumentSnapshotV2) -> Result<(), KcdbError> {
    let mut stmt = tx
        .prepare(&format!(
            "INSERT INTO {BLOCKS} (ord, definition) VALUES (?1, ?2)"
        ))
        .map_err(sqlite)?;
    for (i, block) in head.blocks.iter().enumerate() {
        let ord = i64::try_from(i + 1).map_err(|_| bug("blok sayısı"))?;
        stmt.execute(params![ord, json(block)?.to_string()])
            .map_err(sqlite)?;
    }
    Ok(())
}

fn json<T: Serialize + ?Sized>(value: &T) -> Result<Value, KcdbError> {
    serde_json::to_value(value).map_err(|e| bug(&format!("JSON'a çevrilemedi: {e}")))
}

fn members<T: Serialize + ?Sized>(value: &T) -> Result<Map<String, Value>, KcdbError> {
    match json(value)? {
        Value::Object(map) => Ok(map),
        _ => Err(bug("bir JSON nesnesi beklenirdi")),
    }
}

/// A writer's own failure: the drawing could not be put into the tables as the contract says.
fn bug(what: &str) -> KcdbError {
    KcdbError::new(
        Code::VerifyFailed,
        format!(
            "Proje veritabanı yazılmadı: {what}. Bu bir yazılım hatasıdır; eski dosyaya dokunulmadı. Projeyi .kcad olarak kaydedin ve durumu bildirin."
        ),
    )
}

fn unwritable(why: &str) -> KcdbError {
    KcdbError::new(
        Code::Unwritable,
        format!(
            "Var olan proje veritabanının üzerine yazılmadı: {why}. Dosyanın öbür tabloları kaybolmasın diye dokunulmadı; projeyi başka bir adla kaydedin."
        ),
    )
}
