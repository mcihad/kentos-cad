//! The project database (`.kcdb`, docs/adr/9408) as the headless host saves and opens it: a name ending in `.kcdb`
//! writes one, which opens to the drawing its `.kcad` holds; Kaydet over the drawing's own project database keeps the
//! file's own tables, whatever its name; Farklı kaydet to another name writes what that name says; another program's
//! SQLite database is refused with what it is.

use std::path::Path;

use super::*;

/// What the file at `path` is: `kcdb`, `kcad` or `other`.
fn kind(path: &Path) -> &'static str {
    let bytes = std::fs::read(path).expect("the file reads");
    if kentos_kcdb::sniff(&bytes) == kentos_kcdb::Sniff::Kcdb {
        "kcdb"
    } else if kentos_kcad::sniff(&bytes) == kentos_kcad::Sniff::Kcad {
        "kcad"
    } else {
        "other"
    }
}

/// A CAD drawing with one 250 m² area; its id.
fn with_an_area() -> (Session, String) {
    let mut s = drawing_of(Workspace::Cad);
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("an active layer")
        .to_owned();
    let uid = created(
        &s.run("cad.polygon.create", None, Op::Execute, square(&layer))
            .expect("runs"),
    );
    (s, uid)
}

/// One more area on the active layer.
fn another_area(s: &mut Session) -> String {
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("an active layer")
        .to_owned();
    created(
        &s.run("cad.polygon.create", None, Op::Execute, square(&layer))
            .expect("runs"),
    )
}

/// The file's own table, its owners: what a save must keep.
fn own_table(path: &Path) {
    let db = rusqlite::Connection::open(path).expect("the database opens");
    db.execute_batch(
        "CREATE TABLE parsel_malik (uid TEXT NOT NULL, malik TEXT NOT NULL);
         INSERT INTO parsel_malik VALUES ('ilk', 'Ayşe Yılmaz');",
    )
    .expect("a table of its own");
}

fn owner(path: &Path) -> String {
    let db = rusqlite::Connection::open(path).expect("the database opens");
    db.query_row("SELECT malik FROM parsel_malik", [], |r| r.get(0))
        .expect("the table is there")
}

fn objects_in(path: &Path) -> i64 {
    let db = rusqlite::Connection::open(path).expect("the database opens");
    db.query_row("SELECT count(*) FROM kcdb_entities", [], |r| r.get(0))
        .expect("counts")
}

#[test]
fn a_kcdb_name_writes_a_project_database_that_opens_to_the_same_drawing() {
    let (mut s, uid) = with_an_area();
    let dir = scratch("kcdb-save");
    let path = dir.join("ada.kcdb");
    let saved = s.save(Some(&path)).expect("saves");
    assert!(saved["bytes"].as_u64().unwrap_or(0) > 0, "{saved}");
    assert_eq!(s.summary()["dirty"], false);
    assert_eq!(kind(&path), "kcdb");
    assert_eq!(objects_in(&path), 1);

    let back = Session::open(&path).expect("reads back");
    assert_eq!(back.summary()["objects"], 1);
    assert_eq!(back.measure(&uid).expect("the same id").area, Some(250.0));
    // The drawing its .kcad holds: written as a .kcad, it reads the same.
    let kcad = dir.join("ada.kcad");
    s.save(Some(&kcad)).expect("saves as .kcad");
    assert_eq!(kind(&kcad), "kcad");
    let as_kcad = Session::open(&kcad).expect("reads back");
    assert_eq!(
        serde_json::to_value(as_kcad.document().to_snapshot_v2()).expect("json"),
        serde_json::to_value(back.document().to_snapshot_v2()).expect("json")
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn kaydet_over_its_own_project_database_keeps_the_files_own_tables() {
    let (mut s, _) = with_an_area();
    let dir = scratch("kcdb-own");
    let path = dir.join("ada.kcdb");
    s.save(Some(&path)).expect("saves");
    own_table(&path);

    let mut s = Session::open(&path).expect("opens");
    another_area(&mut s);
    s.save(None).expect("Kaydet writes where it was read from");
    assert_eq!(kind(&path), "kcdb");
    assert_eq!(owner(&path), "Ayşe Yılmaz");
    assert_eq!(objects_in(&path), 2);
    assert_eq!(Session::open(&path).expect("opens").summary()["objects"], 2);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_project_database_under_another_name_stays_one_and_keeps_its_tables() {
    let (mut s, _) = with_an_area();
    let dir = scratch("kcdb-renamed");
    let database = dir.join("ada.kcdb");
    s.save(Some(&database)).expect("saves");
    own_table(&database);
    // Renamed by someone: its content says what it is.
    let path = dir.join("ada.kcad");
    std::fs::rename(&database, &path).expect("renames");

    let mut s = Session::open(&path).expect("opens");
    another_area(&mut s);
    s.save(None).expect("saves");
    assert_eq!(kind(&path), "kcdb", "its own tables are not lost to a name");
    assert_eq!(owner(&path), "Ayşe Yılmaz");
    assert_eq!(objects_in(&path), 2);

    // Farklı kaydet to a new name writes what that name says.
    let copy = dir.join("kopya.kcad");
    s.save(Some(&copy)).expect("saves");
    assert_eq!(kind(&copy), "kcad");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_kcdb_name_over_another_file_replaces_it_whole() {
    let (mut s, _) = with_an_area();
    let dir = scratch("kcdb-replace");
    // Another program's SQLite database, then a .kcad, under the name: a save there was asked for.
    let path = dir.join("baska.kcdb");
    rusqlite::Connection::open(&path)
        .expect("opens")
        .execute_batch("CREATE TABLE notlar (metin TEXT); INSERT INTO notlar VALUES ('eski');")
        .expect("a database");
    let Err(refused) = Session::open(&path) else {
        panic!("another program's database is refused");
    };
    assert_eq!(refused.code, "file_unreadable");
    assert!(
        refused.message.contains("KentOS proje veritabanı değil"),
        "{}",
        refused.message
    );
    s.save(Some(&path)).expect("saves");
    assert_eq!(kind(&path), "kcdb");
    let db = rusqlite::Connection::open(&path).expect("opens");
    let tables: i64 = db
        .query_row(
            "SELECT count(*) FROM sqlite_schema WHERE name = 'notlar'",
            [],
            |r| r.get(0),
        )
        .expect("counts");
    assert_eq!(tables, 0, "a new file, not that one's tables");
    let _ = std::fs::remove_dir_all(dir);
}
