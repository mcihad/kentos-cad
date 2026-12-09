//! Writing over a project database another program has added to (docs/specs/kcdb-v1.md §7): its own tables, views and
//! indexes stay as they are, row ids included; what KentOS cannot keep whole it refuses to write over, and any other
//! file is replaced.

use kentos_contracts::DocumentSnapshotV2;
use kentos_kcdb::{Code, Quiet};

use crate::util::{code, drawing, edit, json, one, rows};

/// The drawing fixture with its first object (a point, “P1”) taken away and another name.
fn changed(doc: &DocumentSnapshotV2) -> DocumentSnapshotV2 {
    let mut out = doc.clone();
    out.entities.remove(0);
    out.uids.remove(0);
    out.name = "Ada 101 — ikinci kayıt".into();
    out
}

fn over(doc: &DocumentSnapshotV2, previous: &[u8]) -> Result<Vec<u8>, kentos_kcdb::KcdbError> {
    kentos_kcdb::encode_over(doc, Some(previous), &mut Quiet)
}

/// An ownership table that refers to the objects by their lasting ids, as a later work would add it.
const OWNERSHIP: &str = "CREATE TABLE parsel_malik (uid TEXT NOT NULL REFERENCES kcdb_entities (uid), malik TEXT NOT NULL, pay REAL);
INSERT INTO parsel_malik (uid, malik, pay) SELECT uid, 'Ayşe Yılmaz', 0.5 FROM kcdb_entities WHERE kind = 'polygon';
INSERT INTO parsel_malik (uid, malik, pay) SELECT uid, 'Mehmet Kaya', 0.5 FROM kcdb_entities WHERE kind = 'polygon';
CREATE VIEW parsel_malikleri AS SELECT e.uid, e.layer_id, m.malik, m.pay FROM kcdb_entities e JOIN parsel_malik m USING (uid);
CREATE INDEX parsel_malik_uid ON parsel_malik (uid);
CREATE INDEX kendi_tur_dizini ON kcdb_entities (kind);";

#[test]
fn the_files_own_tables_views_and_indexes_survive_a_save() {
    let doc = drawing("drawing.kcad");
    let first = edit(&kentos_kcdb::encode(&doc).expect("encode"), OWNERSHIP);
    let owners = "SELECT rowid, uid, malik, pay FROM parsel_malik ORDER BY rowid";
    let before = rows(&first, owners);
    assert_eq!(before.len(), 4);

    let next = changed(&doc);
    let saved = over(&next, &first).expect("save over");
    assert_eq!(
        rows(&saved, owners),
        before,
        "the file's own rows, ids included"
    );
    let joined: i64 = one(&saved, "SELECT count(*) FROM parsel_malikleri");
    assert_eq!(
        joined, 4,
        "the view still joins the objects by their lasting ids"
    );
    let indexes: i64 = one(
        &saved,
        "SELECT count(*) FROM sqlite_schema WHERE name IN ('parsel_malik_uid', 'kendi_tur_dizini')",
    );
    assert_eq!(indexes, 2);
    // The drawing is the new one, read as it was written.
    assert_eq!(
        json(&kentos_kcdb::decode(&saved).expect("decode")),
        json(&kentos_kcad::decode(&kentos_kcad::encode(&next).expect("kcad")).expect("kcad"))
    );
    let count: i64 = one(&saved, "SELECT count(*) FROM kcdb_entities");
    assert_eq!(count, 14);
}

#[test]
fn row_ids_of_the_files_own_tables_do_not_change() {
    // A table without INTEGER PRIMARY KEY, with gaps: VACUUM may renumber such rows (sqlite.org/lang_vacuum.html), a
    // save must not.
    let doc = drawing("drawing.kcad");
    let first = edit(
        &kentos_kcdb::encode(&doc).expect("encode"),
        "CREATE TABLE notlar (metin TEXT);
         INSERT INTO notlar VALUES ('bir'), ('iki'), ('üç'), ('dört');
         DELETE FROM notlar WHERE metin IN ('bir', 'üç');",
    );
    let before = rows(&first, "SELECT rowid, metin FROM notlar ORDER BY rowid");
    let saved = over(&changed(&doc), &first).expect("save over");
    assert_eq!(
        rows(&saved, "SELECT rowid, metin FROM notlar ORDER BY rowid"),
        before
    );
    assert_eq!(before[0][0].as_deref(), Some("2"));
}

#[test]
fn an_earlier_drawing_does_not_stay_readable_in_the_file() {
    let mut doc = drawing("drawing.kcad");
    doc.entities[0]
        .base_mut()
        .attrs
        .insert("Gizli".into(), "GIZLI-ISARET-7f3a".into());
    let first = kentos_kcdb::encode(&doc).expect("encode");
    let marker = b"GIZLI-ISARET-7f3a";
    assert!(first.windows(marker.len()).any(|w| w == marker));
    let saved = over(&changed(&doc), &first).expect("save over");
    assert!(
        !saved.windows(marker.len()).any(|w| w == marker),
        "deleted rows are overwritten"
    );
}

#[test]
fn an_extension_a_reader_may_pass_is_read_but_never_written_over() {
    let doc = drawing("drawing.kcad");
    let first = edit(
        &kentos_kcdb::encode(&doc).expect("encode"),
        "INSERT INTO kcdb_extensions VALUES ('parsel_malik', NULL, 'baska.malik-dizini', 'https://example.org/malik', 'write-only');",
    );
    assert_eq!(
        json(&kentos_kcdb::decode(&first).expect("read")),
        json(&kentos_kcdb::decode(&kentos_kcdb::encode(&doc).expect("e")).expect("d"))
    );
    assert_eq!(code(over(&changed(&doc), &first)), Code::Unwritable);
}

#[test]
fn an_extension_a_reader_must_know_stops_the_reading() {
    let doc = drawing("drawing.kcad");
    let data = edit(
        &kentos_kcdb::encode(&doc).expect("encode"),
        "INSERT INTO kcdb_extensions VALUES (NULL, NULL, 'baska.gelecek', 'https://example.org/gelecek', 'read-write');",
    );
    let e = kentos_kcdb::decode(&data).expect_err("refused");
    assert_eq!(e.code, Code::UnknownExtension);
    assert!(e.message.contains("baska.gelecek"), "{}", e.message);
    assert_eq!(code(over(&doc, &data)), Code::Unwritable);
}

#[test]
fn a_trigger_on_the_formats_tables_is_never_run() {
    let doc = drawing("drawing.kcad");
    let data = edit(
        &kentos_kcdb::encode(&doc).expect("encode"),
        "CREATE TABLE silinen (uid TEXT);
         CREATE TRIGGER silinince AFTER DELETE ON kcdb_entities BEGIN INSERT INTO silinen VALUES (old.uid); END;",
    );
    // Reading runs nothing; writing would delete rows, so it is refused.
    kentos_kcdb::decode(&data).expect("read");
    assert_eq!(code(over(&changed(&doc), &data)), Code::Unwritable);
}

#[test]
fn a_constraint_another_program_added_refuses_the_save_and_names_it() {
    let doc = drawing("drawing.kcad");
    let data = edit(
        &kentos_kcdb::encode(&doc).expect("encode"),
        "CREATE UNIQUE INDEX tek_ad ON kcdb_entities (json_extract(definition, '$.attrs.Ad'));",
    );
    // A second object named “P1”: the file's own index refuses it.
    let mut next = doc.clone();
    next.entities[1]
        .base_mut()
        .attrs
        .insert("Ad".into(), "P1".into());
    let e = over(&next, &data).expect_err("refused");
    assert_eq!(e.code, Code::Unwritable, "{e}");
    assert!(e.message.contains("kısıt"), "{}", e.message);
}

#[test]
fn any_other_file_is_replaced_and_a_project_database_it_cannot_keep_is_refused() {
    let doc = drawing("drawing.kcad");
    let fresh = kentos_kcdb::encode(&doc).expect("encode");
    let kcad = kentos_kcad::encode(&doc).expect("kcad");
    let other_sqlite = edit(&fresh, "PRAGMA application_id = 0; CREATE TABLE baska (x);");
    for previous in [&kcad[..], b"not a database", &other_sqlite[..], &[][..]] {
        let saved = over(&doc, previous).expect("replaced");
        assert!(
            saved == fresh,
            "a file that is not a project database is replaced whole"
        );
    }
    // A newer major version, a damaged file: not written over.
    let newer = edit(&fresh, "PRAGMA user_version = 20000;");
    assert_eq!(code(over(&doc, &newer)), Code::Unwritable);
    let mut damaged = fresh.clone();
    damaged.truncate(fresh.len() / 2);
    assert_eq!(code(over(&doc, &damaged)), Code::Unwritable);
    let missing = edit(&fresh, "DROP TABLE kcdb_blocks;");
    assert_eq!(code(over(&doc, &missing)), Code::Unwritable);
}

#[test]
fn a_newer_minor_version_is_written_over_as_this_version() {
    let doc = drawing("drawing.kcad");
    let newer = edit(
        &kentos_kcdb::encode(&doc).expect("encode"),
        "UPDATE kcdb_meta SET value = '1.3' WHERE key = 'version'; PRAGMA user_version = 10300;",
    );
    kentos_kcdb::decode(&newer).expect("min_reader 1.0: this reader reads it");
    let saved = over(&changed(&doc), &newer).expect("save over");
    let version: String = one(&saved, "SELECT value FROM kcdb_meta WHERE key = 'version'");
    assert_eq!(version, "1.0");
    assert_eq!(
        u32::from_be_bytes([saved[60], saved[61], saved[62], saved[63]]),
        10_000
    );
}
