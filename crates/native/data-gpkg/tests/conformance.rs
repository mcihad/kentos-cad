//! The GeoPackage driver answers the conformance suite's questions (docs/adr/9100 §8), on a file it made itself.

use std::path::PathBuf;

use kentos_data::{Driver, conformance};
use kentos_data_gpkg::Gpkg;

fn fresh(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("kentos-data-gpkg");
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join(format!("{name}-{}.gpkg", std::process::id()));
    let _ = std::fs::remove_file(&path);
    kentos_geopackage::GeoPackage::create(&path).expect("create");
    path
}

#[test]
fn the_driver_passes_the_conformance_suite() {
    let path = fresh("uygunluk");
    let source = Gpkg.open(path.to_str().expect("utf-8")).expect("open");
    let report = conformance::run(source.as_ref(), "parseller", 5256).expect("run");
    assert!(
        report.failures.is_empty(),
        "{} of {} checks failed:\n{}",
        report.failures.len(),
        report.checks,
        report.failures.join("\n")
    );
    assert!(report.checks > 80, "{} checks", report.checks);
    // The catalog says the table without reading its rows.
    let tables = source.tables().expect("tables");
    let t = tables
        .iter()
        .find(|t| t.name == "parseller")
        .expect("table");
    assert_eq!(t.rows, Some(conformance::N as u64));
    assert!(t.writable);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_second_run_replaces_the_table_and_the_spatial_index_follows_edits() {
    let path = fresh("yeniden");
    let source = Gpkg.open(path.to_str().expect("utf-8")).expect("open");
    for _ in 0..2 {
        let report = conformance::run(source.as_ref(), "parseller", 5256).expect("run");
        assert!(report.failures.is_empty(), "{}", report.failures.join("\n"));
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_new_table_writes_its_system_by_name_and_definition() {
    let path = fresh("sistem");
    let source = Gpkg.open(path.to_str().expect("utf-8")).expect("open");
    let mut table = conformance::table("parseller", 5256);
    table.system = Some(kentos_data::SystemText {
        name: "TUREF / TM36".into(),
        wkt: "PROJCS[\"TUREF / TM36\",GEOGCS[\"TUREF\"]]".into(),
    });
    let mut tx = source.begin().expect("begin");
    tx.create_table(&table, false).expect("table");
    // A second table in the same system adds no second row.
    table.name = "parseller_2".into();
    tx.create_table(&table, false).expect("second table");
    tx.commit().expect("commit");
    let conn = rusqlite::Connection::open(&path).expect("file");
    let rows: Vec<(String, String, String, i64)> = conn
        .prepare("SELECT srs_name, organization, definition, organization_coordsys_id FROM gpkg_spatial_ref_sys WHERE srs_id = 5256")
        .expect("query")
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .expect("rows")
        .collect::<Result<_, _>>()
        .expect("read");
    assert_eq!(
        rows,
        vec![(
            "TUREF / TM36".into(),
            "EPSG".into(),
            "PROJCS[\"TUREF / TM36\",GEOGCS[\"TUREF\"]]".into(),
            5256
        )]
    );
    // The second table, titled as the first, is listed under a name of its own (the identifier is unique).
    let ids: Vec<(String, String)> = conn
        .prepare("SELECT table_name, identifier FROM gpkg_contents ORDER BY table_name")
        .expect("query")
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .expect("rows")
        .collect::<Result<_, _>>()
        .expect("read");
    assert_eq!(
        ids,
        vec![
            ("parseller".into(), "Uygunluk parselleri".into()),
            (
                "parseller_2".into(),
                "Uygunluk parselleri (parseller_2)".into()
            )
        ]
    );
    drop(conn);
    let _ = std::fs::remove_file(&path);
}

/// A query layer's text is one statement for SQLite too (docs/adr/9401 §3). SQLite reads `` `…` `` and `[…]` as names,
/// which the shared check does not: a `;` after such a name ends the statement, and what followed it was run with the
/// query. Here it would hide a table behind an empty one of its name on the kept connection.
#[test]
fn a_query_s_text_cannot_change_what_the_connection_reads() {
    let path = fresh("tek-deyim");
    let source = Gpkg.open(path.to_str().expect("utf-8")).expect("open");
    let report = conformance::run(source.as_ref(), "parseller", 5256).expect("run");
    assert!(report.failures.is_empty(), "{}", report.failures.join("\n"));
    let all = kentos_data::Request::default();
    let before = source.count("parseller", &all, false).expect("count");
    assert!(before > 0);
    for hides in [
        "SELECT 1 AS `a\"`; CREATE TEMP VIEW parseller AS SELECT * FROM main.parseller WHERE 0; --\"",
        "SELECT 1 AS [a\"]; CREATE TEMP VIEW parseller AS SELECT * FROM main.parseller WHERE 0; --\"",
    ] {
        assert!(
            kentos_data::query::check(hides).is_ok(),
            "the shared check reads one statement: {hides}"
        );
        let refused = source.query_columns(hides).expect_err("refused");
        assert_eq!(
            source.count("parseller", &all, false).expect("count"),
            before,
            "after {hides}"
        );
        assert!(refused.to_string().contains("Tek bir sorgu"), "{refused}");
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_table_without_a_system_text_is_named_by_its_code() {
    let path = fresh("kod");
    let source = Gpkg.open(path.to_str().expect("utf-8")).expect("open");
    let mut tx = source.begin().expect("begin");
    tx.create_table(&conformance::table("parseller", 2320), false)
        .expect("table");
    tx.commit().expect("commit");
    let conn = rusqlite::Connection::open(&path).expect("file");
    let row: (String, String) = conn
        .query_row(
            "SELECT srs_name, definition FROM gpkg_spatial_ref_sys WHERE srs_id = 2320",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .expect("row");
    assert_eq!(row, ("EPSG:2320".into(), "undefined".into()));
    drop(conn);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_geopackage_keeps_projects_beside_its_tables() {
    let path = fresh("projeler");
    let source = Gpkg.open(path.to_str().expect("utf-8")).expect("open");
    // A table first: the projects do not change it, and it stays the only layer listed.
    let report = conformance::run(source.as_ref(), "parseller", 5256).expect("run");
    assert!(report.failures.is_empty(), "{}", report.failures.join("\n"));
    let store = source.project_store().expect("a GeoPackage keeps projects");
    let report = conformance::projects(store, None).expect("projects");
    assert!(
        report.failures.is_empty(),
        "{} of {}:\n{}",
        report.failures.len(),
        report.checks,
        report.failures.join("\n")
    );
    assert!(report.checks >= 14, "{} checks", report.checks);
    store
        .write_project(None, "Sivas altyapı", b"KCAD", Some("deneme"))
        .expect("kept");
    let names: Vec<String> = source
        .tables()
        .expect("tables")
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(names, ["parseller"]);
    // Registered as an extension; not a layer.
    let conn = rusqlite::Connection::open(&path).expect("file");
    let ext: i64 = conn
        .query_row(
            "SELECT count(*) FROM gpkg_extensions WHERE table_name = 'kentos_projects' AND extension_name = 'kentos_projects'",
            [],
            |r| r.get(0),
        )
        .expect("extension row");
    assert_eq!(ext, 1);
    let listed: i64 = conn
        .query_row(
            "SELECT count(*) FROM gpkg_contents WHERE table_name = 'kentos_projects'",
            [],
            |r| r.get(0),
        )
        .expect("contents");
    assert_eq!(listed, 0);
    drop(conn);
    let _ = std::fs::remove_file(&path);
}

/// plan/geometri.md GM-39: the driver writes a row's Z and M as its column's flag says. A column that takes none
/// refuses a geometry with one, a column that asks for one refuses a geometry without, an optional one takes either;
/// a geometry with it at some positions only is refused by all three. An insert and an update are asked alike, and a
/// refused write leaves the table as it was.
#[test]
fn the_driver_refuses_a_z_or_an_m_its_column_does_not_hold() {
    use kentos_data::{Change, Coord, Curve, Geometry, NewFeature, Presence, Request};
    let path = fresh("bayrak");
    let source = Gpkg.open(path.to_str().expect("utf-8")).expect("open");
    let line = |z: [Option<f64>; 2], m: [Option<f64>; 2]| {
        Geometry::Curve(Curve::Line(vec![
            Coord {
                x: 500_000.0,
                y: 4_400_000.0,
                z: z[0],
                m: m[0],
            },
            Coord {
                x: 500_010.0,
                y: 4_400_000.0,
                z: z[1],
                m: m[1],
            },
        ]))
    };
    let flat = [None, None];
    let full = [Some(10.0), Some(12.5)];
    let half = [Some(10.0), None];
    // (flag, a row with it at every position, without, at one position only) → written?
    let expected = [
        (Presence::Prohibited, false, true),
        (Presence::Mandatory, true, false),
        (Presence::Optional, true, true),
    ];
    for (dimension, of) in [("z", 0), ("m", 1)] {
        for (flag, with_ok, without_ok) in expected {
            let name = format!("{dimension}_{}", flag.flag());
            let mut table = conformance::table(&name, 5256);
            if let Some(g) = table.geometry.as_mut() {
                g.type_name = "LINESTRING".into();
                if of == 0 {
                    g.z = flag;
                } else {
                    // M is a yes or no here; an optional M column is the GeoPackage's own flag 2, made below.
                    g.m = flag != Presence::Prohibited;
                }
            }
            let mut tx = source.begin().expect("begin");
            tx.create_table(&table, false).expect("table");
            tx.commit().expect("commit");
            if of == 1 {
                let conn = rusqlite::Connection::open(&path).expect("file");
                conn.execute(
                    "UPDATE gpkg_geometry_columns SET m = ?1 WHERE table_name = ?2",
                    rusqlite::params![flag.flag(), name],
                )
                .expect("the M flag");
                kentos_data::registry().forget(path.to_str().expect("utf-8"));
            }
            let source = Gpkg
                .open(path.to_str().expect("utf-8"))
                .expect("open again");
            let row = |values: [Option<f64>; 2]| {
                if of == 0 {
                    line(values, flat)
                } else {
                    line(flat, values)
                }
            };
            let insert = |g: Geometry| {
                let mut tx = source.begin().expect("begin");
                let done = tx.insert(
                    &name,
                    &[NewFeature {
                        fid: None,
                        geometry: Some(g),
                        values: vec![],
                    }],
                );
                match done {
                    Ok(_) => tx.commit().map(|_| true).expect("commit"),
                    Err(e) => {
                        assert!(
                            e.to_string().contains(&format!(
                                "“{name}” tablosunun “geom” sütununa yazılamadı"
                            )),
                            "{e}"
                        );
                        let _ = tx.rollback();
                        false
                    }
                }
            };
            assert_eq!(insert(row(full)), with_ok, "{name}: a row with {dimension}");
            assert_eq!(
                insert(row(flat)),
                without_ok,
                "{name}: a row without {dimension}"
            );
            assert!(
                !insert(row(half)),
                "{name}: a row with {dimension} at one position only"
            );
            // An update is asked as an insert: the row written first takes a geometry the column does not hold.
            let written = source.count(&name, &Request::all(), false).expect("count");
            assert_eq!(
                written,
                u64::from(with_ok) + u64::from(without_ok),
                "{name}: refused writes leave nothing"
            );
            let mut tx = source.begin().expect("begin");
            let changed = tx.update(
                &name,
                &[Change {
                    fid: 1,
                    geometry: Some(Some(row(half))),
                    values: vec![],
                }],
            );
            assert!(
                changed.is_err(),
                "{name}: an update with {dimension} at one position only"
            );
            let _ = tx.rollback();
        }
    }
    let _ = std::fs::remove_file(&path);
}
