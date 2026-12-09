//! The KCDB v1 fixtures (fixtures/kcdb/v1, docs/specs/kcdb-v1.md §12): the independent writer's files
//! (scripts/fixtures/kcdb_v1_reference.py, tools/kcdb/kcdb.py) read here as expected.json says, this crate's writing of
//! the same drawings holding the same rows, and the file this crate writes (kentos/), which the independent reader
//! reads too.

use serde_json::Value;

use crate::util::{drawing, read, rows};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../fixtures/kcdb/v1/");

#[test]
fn every_fixture_reads_as_expected_json_says() {
    let expected: Value =
        serde_json::from_slice(&read(&format!("{DIR}expected.json"))).expect("expected.json");
    let files = expected["files"].as_array().expect("files");
    assert!(files.len() > 30, "expected.json lists every fixture");
    for case in files {
        let file = case["file"].as_str().expect("file");
        let data = read(&format!("{DIR}{file}"));
        assert_eq!(
            kentos_kcdb::sniff(&data).as_str(),
            case["sniff"].as_str().expect("sniff"),
            "{file}: sniff"
        );
        match (
            kentos_kcdb::to_kcad(&data),
            case.get("kcad"),
            case.get("error"),
        ) {
            (Ok(bytes), Some(kcad), None) => {
                let kcad = kcad.as_str().expect("kcad");
                assert!(
                    bytes == read(&format!("{DIR}{kcad}")),
                    "{file}: its drawing's .kcad is not {kcad}"
                );
                // The drawing opens as that .kcad opens.
                let doc = kentos_kcdb::decode(&data).unwrap_or_else(|e| panic!("{file}: {e}"));
                let want = kentos_kcad::decode(&bytes).expect("the .kcad reads");
                assert!(doc == want, "{file}: not the drawing of {kcad}");
            }
            (Err(e), None, Some(code)) => {
                assert_eq!(e.code_text(), code.as_str().expect("error"), "{file}: {e}");
                assert!(
                    kentos_kcdb::decode(&data).is_err(),
                    "{file}: decode reads what to_kcad refuses"
                );
            }
            (Ok(_), _, Some(code)) => panic!("{file}: read, but expected.json says {code}"),
            (Err(e), Some(_), _) => panic!("{file}: refused, but expected.json says valid: {e}"),
            (_, kcad, error) => {
                panic!("{file}: expected.json gives kcad {kcad:?} and error {error:?}")
            }
        }
    }
}

#[test]
fn this_writer_writes_the_tables_and_rows_the_independent_writer_wrote() {
    for name in ["drawing", "pens", "blocks", "clipping"] {
        let ours = kentos_kcdb::encode(&drawing(&format!("{name}.kcad"))).expect("encode");
        same_rows(name, &ours, &read(&format!("{DIR}{name}.kcdb")));
    }
}

/// The file KentOS writes, committed so the independent reader reads it too (`--check`). The bytes are SQLite's own
/// layout, so the file is written again only on request, as the exchange files are (docs/adr/0025):
/// `KENTOS_WRITE_KCDB=1 cargo test -p kentos-kcdb fixtures`.
#[test]
fn the_file_kentos_writes_holds_what_the_committed_one_holds() {
    let ours = kentos_kcdb::encode(&drawing("drawing.kcad")).expect("encode");
    let path = format!("{DIR}kentos/drawing.kcdb");
    if std::env::var_os("KENTOS_WRITE_KCDB").is_some() {
        std::fs::create_dir_all(format!("{DIR}kentos")).expect("kentos/");
        std::fs::write(&path, &ours).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
    same_rows("kentos/drawing", &ours, &read(&path));
}

/// Two project databases with the same header identity, the same objects of the format and the same rows.
fn same_rows(name: &str, ours: &[u8], theirs: &[u8]) {
    // The header's identity (§3) and the format's objects, statement for statement (§4).
    for at in [60, 68] {
        assert_eq!(
            ours.get(at..at + 4),
            theirs.get(at..at + 4),
            "{name}: header byte {at}"
        );
    }
    let schema = "SELECT type, name, tbl_name, sql FROM sqlite_schema \
                      WHERE name LIKE 'kcdb%' OR name LIKE 'sqlite_autoindex_kcdb%' ORDER BY name";
    assert_eq!(rows(ours, schema), rows(theirs, schema), "{name}: schema");
    // The rows, every JSON value compared as a value: the formatting is a writer's choice (§6.5).
    for (table, sql) in [
        (
            "kcdb_meta",
            "SELECT key, value FROM kcdb_meta WHERE key <> 'written_by' ORDER BY key",
        ),
        (
            "kcdb_document",
            "SELECT part, value FROM kcdb_document ORDER BY part",
        ),
        (
            "kcdb_layers",
            "SELECT ord, id, parent, definition FROM kcdb_layers ORDER BY ord",
        ),
        (
            "kcdb_entities",
            "SELECT ord, uid, definition FROM kcdb_entities ORDER BY ord",
        ),
        (
            "kcdb_blocks",
            "SELECT ord, definition FROM kcdb_blocks ORDER BY ord",
        ),
        (
            "kcdb_extensions",
            "SELECT table_name, column_name, extension_name, definition, scope FROM kcdb_extensions",
        ),
    ] {
        let (a, b) = (rows(ours, sql), rows(theirs, sql));
        assert_eq!(a.len(), b.len(), "{name}: {table} rows");
        for (x, y) in a.iter().zip(&b) {
            assert_eq!(x.len(), y.len());
            for (u, v) in x.iter().zip(y) {
                let same = match (u, v) {
                    (Some(u), Some(v)) => match (
                        serde_json::from_str::<Value>(u),
                        serde_json::from_str::<Value>(v),
                    ) {
                        (Ok(p), Ok(q)) => same_value(&p, &q),
                        _ => u == v,
                    },
                    _ => u == v,
                };
                assert!(same, "{name}: {table}: {u:?} ≠ {v:?}");
            }
        }
    }
}

/// The same JSON value: numbers as the numbers they are (`2` and `2.0` are one binary64), members in any order.
fn same_value(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) if x.is_f64() || y.is_f64() => {
            x.as_f64() == y.as_f64()
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same_value(p, q))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, p)| y.get(k).is_some_and(|q| same_value(p, q)))
        }
        _ => a == b,
    }
}
