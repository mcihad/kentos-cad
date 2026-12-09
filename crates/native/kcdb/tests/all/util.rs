//! What the tests share: the project file fixtures and a database changed by hand, as another program changes it.

use kentos_contracts::DocumentSnapshotV2;
use rusqlite::types::FromSql;
use rusqlite::{Connection, MAIN_DB};
use serde_json::Value;

pub const KCAD_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../fixtures/kcad/v2/");

pub fn read(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The valid `.kcad` fixtures, as fixtures/kcad/v2/expected.json lists them.
pub fn valid_kcad() -> Vec<String> {
    let expected: Value =
        serde_json::from_slice(&read(&format!("{KCAD_DIR}expected.json"))).expect("expected.json");
    expected["files"]
        .as_array()
        .expect("files")
        .iter()
        .filter(|f| f.get("error").is_none() && f["sniff"] == "kcad")
        .map(|f| f["file"].as_str().expect("file").to_owned())
        .collect()
}

/// A fixture's drawing, as the project file's reader gives it.
pub fn drawing(name: &str) -> DocumentSnapshotV2 {
    kentos_kcad::decode(&read(&format!("{KCAD_DIR}{name}")))
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// A drawing as JSON text: float64 in its shortest round-trip form, so -0.0 and 0.0 differ.
pub fn json(doc: &DocumentSnapshotV2) -> String {
    serde_json::to_string(doc).expect("serializes")
}

/// The database `data` after `sql`, run as another program would run it.
pub fn edit(data: &[u8], sql: &str) -> Vec<u8> {
    let mut db = Connection::open_in_memory().expect("memory");
    db.deserialize_read_exact(MAIN_DB, data, data.len(), false)
        .expect("deserialize");
    db.execute_batch(sql)
        .unwrap_or_else(|e| panic!("{sql}: {e}"));
    db.serialize(MAIN_DB).expect("serialize").to_vec()
}

/// The database `data` after `change`, made with a connection as another program would make it.
pub fn edit_with(data: &[u8], change: impl FnOnce(&Connection)) -> Vec<u8> {
    let mut db = Connection::open_in_memory().expect("memory");
    db.deserialize_read_exact(MAIN_DB, data, data.len(), false)
        .expect("deserialize");
    change(&db);
    db.serialize(MAIN_DB).expect("serialize").to_vec()
}

/// One value `sql` gives of the database `data`.
pub fn one<T: FromSql>(data: &[u8], sql: &str) -> T {
    let mut db = Connection::open_in_memory().expect("memory");
    db.deserialize_read_exact(MAIN_DB, data, data.len(), true)
        .expect("deserialize");
    db.query_row(sql, [], |r| r.get(0))
        .unwrap_or_else(|e| panic!("{sql}: {e}"))
}

/// Every row `sql` gives, its columns as text (numbers in decimal, NULL as `None`).
pub fn rows(data: &[u8], sql: &str) -> Vec<Vec<Option<String>>> {
    use rusqlite::types::Value as Sql;
    let mut db = Connection::open_in_memory().expect("memory");
    db.deserialize_read_exact(MAIN_DB, data, data.len(), true)
        .expect("deserialize");
    let mut stmt = db.prepare(sql).unwrap_or_else(|e| panic!("{sql}: {e}"));
    let n = stmt.column_count();
    stmt.query_map([], |r| {
        (0..n)
            .map(|i| {
                r.get::<_, Sql>(i).map(|v| match v {
                    Sql::Null => None,
                    Sql::Integer(i) => Some(i.to_string()),
                    Sql::Real(f) => Some(f.to_string()),
                    Sql::Text(t) => Some(t),
                    Sql::Blob(b) => Some(format!("{b:02x?}")),
                })
            })
            .collect::<Result<Vec<_>, _>>()
    })
    .expect("query")
    .collect::<Result<_, _>>()
    .expect("rows")
}

/// The refusal's code, or a panic naming what was read.
pub fn code<T>(result: Result<T, kentos_kcdb::KcdbError>) -> kentos_kcdb::Code {
    match result {
        Ok(_) => panic!("read, but a refusal was expected"),
        Err(e) => {
            assert!(!e.message.is_empty());
            e.code
        }
    }
}
