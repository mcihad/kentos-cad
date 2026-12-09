//! The refusals (docs/specs/kcdb-v1.md §9): what is not a project database, a version this reader does not read, a
//! table, a key or a value that is not there or does not read, and a drawing that is not the one the file names. Each
//! is refused with its code and a message; nothing is ever read half.

use kentos_kcdb::{Code, Sniff};

use crate::util::{code, drawing, edit, edit_with};

fn sample() -> Vec<u8> {
    kentos_kcdb::encode(&drawing("drawing.kcad")).expect("encode")
}

fn refused(data: &[u8]) -> Code {
    code(kentos_kcdb::decode(data))
}

#[test]
fn what_is_not_a_project_database_is_named_for_what_it_is() {
    assert_eq!(kentos_kcdb::sniff(b""), Sniff::Empty);
    assert_eq!(refused(b""), Code::Empty);
    assert_eq!(kentos_kcdb::sniff(b"hello"), Sniff::Foreign);
    assert_eq!(refused(b"hello"), Code::NotKcdb);
    let kcad = kentos_kcad::encode(&drawing("drawing.kcad")).expect("kcad");
    assert_eq!(kentos_kcdb::sniff(&kcad), Sniff::Foreign);
    assert_eq!(refused(&kcad), Code::NotKcdb);
    // The SQLite header alone, too short for its fields.
    assert_eq!(kentos_kcdb::sniff(b"SQLite format 3\0"), Sniff::Foreign);

    let other = edit(&sample(), "PRAGMA application_id = 0;");
    assert_eq!(kentos_kcdb::sniff(&other), Sniff::Sqlite);
    assert_eq!(refused(&other), Code::NotKcdb);
    for gpkg in [0x4750_4B47_u32, 0x4750_3130, 0x4750_3131] {
        let data = edit(&sample(), &format!("PRAGMA application_id = {gpkg};"));
        assert_eq!(kentos_kcdb::sniff(&data), Sniff::GeoPackage);
        let e = kentos_kcdb::decode(&data).expect_err("refused");
        assert_eq!(e.code, Code::NotKcdb);
        assert!(e.message.contains("GeoPackage"), "{}", e.message);
    }
}

#[test]
fn a_major_version_this_reader_does_not_read_is_refused() {
    for version in [0, 9_999, 20_000, 10_000 * 7] {
        let data = edit(&sample(), &format!("PRAGMA user_version = {version};"));
        assert_eq!(refused(&data), Code::UnsupportedVersion, "{version}");
    }
    // A newer minor version is read when its oldest reader is this one.
    let data = edit(&sample(), "PRAGMA user_version = 10900;");
    kentos_kcdb::decode(&data).expect("1.9 with min_reader 1.0");
}

#[test]
fn newer_content_asks_for_a_newer_kentos() {
    let cases = [
        "UPDATE kcdb_meta SET value = '1.1' WHERE key IN ('version', 'min_reader');",
        "UPDATE kcdb_meta SET value = '9' WHERE key = 'kcad_min_reader_minor';",
    ];
    for sql in cases {
        assert_eq!(refused(&edit(&sample(), sql)), Code::NewerVersion, "{sql}");
    }
    let unknown = edit(
        &sample(),
        r#"UPDATE kcdb_meta SET value = '["kentos.gelecek"]' WHERE key = 'kcad_extensions';"#,
    );
    let e = kentos_kcdb::decode(&unknown).expect_err("refused");
    assert_eq!(e.code, Code::UnknownExtension);
    assert!(e.message.contains("kentos.gelecek"), "{}", e.message);
    assert_eq!(
        refused(&edit(
            &sample(),
            "INSERT INTO kcdb_document VALUES ('gelecekBilgisi', '{}');"
        )),
        Code::UnknownPart
    );
}

#[test]
fn a_table_that_is_missing_or_not_a_table_is_a_bad_schema() {
    let cases = [
        "DROP TABLE kcdb_blocks;",
        "DROP TABLE kcdb_extensions;",
        "ALTER TABLE kcdb_entities RENAME COLUMN uid TO kimlik;",
        "DROP TABLE kcdb_meta; CREATE VIEW kcdb_meta AS SELECT 'format' AS key, 'kentos.kcdb' AS value;",
    ];
    for sql in cases {
        assert_eq!(refused(&edit(&sample(), sql)), Code::BadSchema, "{sql}");
    }
}

#[test]
fn a_missing_key_or_a_value_that_does_not_read_is_refused() {
    for key in [
        "format",
        "version",
        "min_reader",
        "kcad_sha256",
        "kcad_length",
        "kcad_extensions",
        "kcad_min_reader_minor",
    ] {
        let data = edit(
            &sample(),
            &format!("DELETE FROM kcdb_meta WHERE key = '{key}';"),
        );
        assert_eq!(refused(&data), Code::MissingMeta, "{key}");
    }
    // `written_by` is information only.
    kentos_kcdb::decode(&edit(
        &sample(),
        "DELETE FROM kcdb_meta WHERE key = 'written_by';",
    ))
    .expect("read");
    let cases = [
        "UPDATE kcdb_meta SET value = 'kentos.baska' WHERE key = 'format';",
        "UPDATE kcdb_meta SET value = 'bir' WHERE key = 'version';",
        "UPDATE kcdb_meta SET value = '2.0' WHERE key = 'min_reader';",
        "UPDATE kcdb_meta SET value = upper(value) WHERE key = 'kcad_sha256';",
        "UPDATE kcdb_meta SET value = '-1' WHERE key = 'kcad_length';",
        // Numbers are decimal digits alone (§5): no sign, no space.
        "UPDATE kcdb_meta SET value = '+' || value WHERE key = 'kcad_length';",
        "UPDATE kcdb_meta SET value = '+1.0' WHERE key = 'version';",
        "UPDATE kcdb_meta SET value = '1. 0' WHERE key = 'min_reader';",
        "UPDATE kcdb_meta SET value = ' 0' WHERE key = 'kcad_min_reader_minor';",
        "UPDATE kcdb_meta SET value = 'kentos.pens' WHERE key = 'kcad_extensions';",
        // The objects' order has a gap, an id is not as KentOS writes it, a layer hangs under one that comes later.
        "UPDATE kcdb_entities SET ord = 100 WHERE ord = 15;",
        "UPDATE kcdb_entities SET uid = upper(uid) WHERE ord = 1;",
        "UPDATE kcdb_layers SET parent = 'nokta' WHERE id = 'parsel';",
        // (Another program that does not enforce references; SQLite compiled into KentOS enforces them by default.)
        "PRAGMA foreign_keys = OFF; UPDATE kcdb_layers SET parent = 'yok' WHERE id = 'parsel';",
        "UPDATE kcdb_entities SET definition = '[1, 2]' WHERE ord = 1;",
        "UPDATE kcdb_entities SET definition = json_set(definition, '$.kind', 'bilinmeyen') WHERE ord = 1;",
        "UPDATE kcdb_document SET value = '\"yok\"' WHERE part = 'settings';",
        // A member the contract does not write (an empty list, a value not given), an object with its slot number.
        "INSERT INTO kcdb_document (part, value) VALUES ('arrays', '[]');",
        "INSERT INTO kcdb_document (part, value) VALUES ('sheets', 'null');",
        "UPDATE kcdb_entities SET definition = json_set(definition, '$.id', 1) WHERE ord = 1;",
        // A layer's id or children in its definition (both come from the rows), a value of another type, text that is
        // not UTF-8.
        "UPDATE kcdb_layers SET definition = json_set(definition, '$.id', 'parsel') WHERE id = 'parsel';",
        "UPDATE kcdb_layers SET definition = json_set(definition, '$.children', json('[]')) WHERE id = 'nokta';",
        "UPDATE kcdb_meta SET value = CAST(value AS BLOB) WHERE key = 'kcad_length';",
        "UPDATE kcdb_entities SET uid = CAST(x'ff' || CAST(substr(uid, 2) AS BLOB) AS TEXT) WHERE ord = 3;",
        "DELETE FROM kcdb_document WHERE part = 'name';",
    ];
    for sql in cases {
        assert_eq!(refused(&edit(&sample(), sql)), Code::BadValue, "{sql}");
    }
}

#[test]
fn a_drawing_changed_outside_kentos_is_not_the_one_the_file_names() {
    let cases = [
        // A coordinate, an attribute, a layer's name, a block of the drawing's head, an object taken away.
        "UPDATE kcdb_entities SET definition = json_set(definition, '$.attrs.Ad', 'P2') WHERE ord = 1;",
        "UPDATE kcdb_layers SET definition = json_set(definition, '$.name', 'Parseller') WHERE id = 'parsel';",
        "UPDATE kcdb_document SET value = '\"Başka ad\"' WHERE part = 'name';",
        "DELETE FROM kcdb_entities WHERE ord = 15;",
        "UPDATE kcdb_meta SET value = '0000000000000000000000000000000000000000000000000000000000000000' WHERE key = 'kcad_sha256';",
        // The header the file names is not the drawing's: an extension the drawing does not use (the length and the
        // digest left as they were).
        r#"UPDATE kcdb_meta SET value = '["kentos.pens"]' WHERE key = 'kcad_extensions';"#,
    ];
    for sql in cases {
        let e = kentos_kcdb::decode(&edit(&sample(), sql)).expect_err(sql);
        assert_eq!(e.code, Code::HashMismatch, "{sql}: {e}");
    }
    // The same values written another way (another program's JSON: spaces, line breaks, members in another order) are
    // the same drawing.
    let same = edit_with(&sample(), |db| {
        let text: String = db
            .query_row(
                "SELECT definition FROM kcdb_entities WHERE ord = 2",
                [],
                |r| r.get(0),
            )
            .expect("definition");
        let value: serde_json::Value = serde_json::from_str(&text).expect("json");
        let mut members: Vec<(String, serde_json::Value)> = value
            .as_object()
            .expect("object")
            .clone()
            .into_iter()
            .collect();
        members.reverse();
        let body: Vec<String> = members
            .iter()
            .map(|(k, v)| {
                format!(
                    "\n  {}: {}",
                    serde_json::to_string(k).expect("key"),
                    serde_json::to_string_pretty(v).expect("value")
                )
            })
            .collect();
        let pretty = format!("{{{}\n}}", body.join(","));
        assert_ne!(pretty, text);
        db.execute(
            "UPDATE kcdb_entities SET definition = ?1 WHERE ord = 2",
            [pretty],
        )
        .expect("update");
    });
    kentos_kcdb::decode(&same).expect("the same values");
}

#[test]
fn damaged_pages_are_refused_and_a_wal_file_is_read_as_its_checkpoint() {
    let data = sample();
    let mut cut = data.clone();
    cut.truncate(data.len() / 2);
    assert_eq!(refused(&cut), Code::Damaged);
    let mut scrambled = data.clone();
    for b in scrambled.iter_mut().skip(4096).take(4096) {
        *b = !*b;
    }
    let got = refused(&scrambled);
    assert!(matches!(got, Code::Damaged | Code::BadSchema), "{got:?}");
    // Header bytes 18 and 19 at 2: a database in WAL mode, checkpointed.
    let mut wal = data.clone();
    wal[18] = 2;
    wal[19] = 2;
    kentos_kcdb::decode(&wal).expect("read as its last checkpoint");
}

#[test]
fn every_code_has_its_name_and_a_kcad_refusal_keeps_its_own() {
    let codes = [
        (Code::Empty, "empty"),
        (Code::NotKcdb, "not_kcdb"),
        (Code::TooLarge, "too_large"),
        (Code::Damaged, "damaged"),
        (Code::UnsupportedVersion, "unsupported_version"),
        (Code::NewerVersion, "newer_version"),
        (Code::UnknownExtension, "unknown_extension"),
        (Code::BadSchema, "bad_schema"),
        (Code::MissingMeta, "missing_meta"),
        (Code::UnknownPart, "unknown_part"),
        (Code::BadValue, "bad_value"),
        (Code::HashMismatch, "hash_mismatch"),
        (Code::VerifyFailed, "verify_failed"),
        (Code::Unwritable, "unwritable"),
        (Code::Cancelled, "cancelled"),
        (Code::Sqlite, "sqlite"),
        (Code::Kcad, "kcad"),
    ];
    for (c, name) in codes {
        assert_eq!(c.as_str(), name);
    }
    // A drawing the project file codec refuses is refused here with its code.
    let mut doc = drawing("drawing.kcad");
    doc.uids[1] = doc.uids[0];
    let e = kentos_kcdb::encode(&doc).expect_err("two objects, one id");
    assert_eq!(e.code, Code::Kcad, "{e}");
    assert!(e.code_text().starts_with("kcad:"), "{}", e.code_text());
}
