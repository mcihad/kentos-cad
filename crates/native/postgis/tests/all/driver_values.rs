//! The bound layer's reading next to the data driver's, value by value, on one table of every common type
//! (plan/bakim.md BK-52): why the bound layer does not read its rows through the data driver. Its values go into the
//! drawing and into each row's base (the hash a write is checked against), its revision is their SHA-256; read through
//! the data driver, four types would come back otherwise and every bound layer would look changed by someone else:
//! - `real`: the bound layer reads the stored single exactly (`::float8`), the data driver its shortest decimal;
//! - `timestamp` and `timestamptz`: PostgreSQL's text, the data driver's with `T` between the date and the time;
//! - `oid`: a text, the data driver's an integer.
//!
//! A geography table read in an area keeps other rows too: the bound layer's area is the plain box on the longitudes
//! and latitudes (the rows that belong to the layer), the data driver's the geography's own `&&`, which takes more (a
//! box to fetch for a view). Geometries come back the same, byte for byte, curves and empties among them.

use std::str::FromStr;

use kentos_contracts::encoding::sha256_hex;
use kentos_data::{Cancel, Driver, Request, Value as D};
use kentos_geopackage::Value as G;
use kentos_native_application::provider::TableProvider;
use sqlx::postgres::{PgConnectOptions, PgConnection};
use sqlx::{ConnectOptions, Row};

const TABLE: &str = "public.kentos_olcum";
const GEOGRAPHY: &str = "public.kentos_olcum_cografya";

const SETUP: &str = r#"
DROP TABLE IF EXISTS public.kentos_olcum;
DROP TABLE IF EXISTS public.kentos_olcum_cografya;
DROP DOMAIN IF EXISTS public.kentos_olcum_sayi;
CREATE DOMAIN public.kentos_olcum_sayi AS integer;
CREATE TABLE public.kentos_olcum (
  fid serial PRIMARY KEY, geom geometry,
  k smallint, t integer, b bigint, r real, d double precision, n numeric(12,3), nn numeric, e boolean,
  g date, z timestamp, zt timestamptz, s time, st timetz, iv interval,
  x text, v varchar(20), c char(5), y bytea, j json, jb jsonb, u uuid, o oid, ip inet, a text[],
  dm public.kentos_olcum_sayi);
INSERT INTO public.kentos_olcum (geom, k, t, b, r, d, n, nn, e, g, z, zt, s, st, iv, x, v, c, y, j, jb, u, o, ip, a, dm)
VALUES
 ('SRID=5256;POINT(1 2)', 1, 2, 3, 0.1, 0.1, 12.345, 1e30, true, '2024-06-01', '2024-06-01 10:00:00',
  '2024-06-01 10:00:00+00', '10:00:00', '10:00:00+03', '1 day 02:00', 'Çiğdem İş', 'ışık', 'ab', '\x00ff',
  '{"a":1}', '{"b": [1, 2]}', 'a0eebc99-9c0b-4ef8-bb6d-6bb9bd380a11', 123, '10.0.0.1/24', '{a,b}', 7),
 ('SRID=5256;POLYGON((0 0,10 0,10 10,0 10,0 0),(2 2,3 2,3 3,2 2))', -32768, -2147483648, -9223372036854775808,
  'NaN', '-0', -0.5, 'NaN', false, '0044-03-15 BC', '2024-06-01 10:00:00.123456',
  '2024-06-01 10:00:00.5+03', '23:59:59.999999', '00:00:00-12', '-3 mons 1 day', '', 'a''b"c', '     ', '\x',
  '[]', '{"ü": "ş", "a": null}', '00000000-0000-0000-0000-000000000000', 0, '::1', '{}', -1),
 (NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL,
  NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
 ('SRID=5256;CIRCULARSTRING(0 0,1 1,2 0)', 32767, 2147483647, 9223372036854775807, 1e-40, 5e-324,
  999999999.999, 123456789012345678901234567890.123456789, true, '9999-12-31', 'infinity', '-infinity',
  '24:00:00', '12:34:56.789+05:30', '1 year 2 mons 3 days 04:05:06.789', E'tab\there\nline', 'x', 'abcde',
  '\xdeadbeef', '{"n": 1.10}', '{"n": 1.10}', 'ffffffff-ffff-ffff-ffff-ffffffffffff', 4294967295,
  '192.168.0.0/16', '{"a b",NULL,"c,d"}', 2147483647),
 ('SRID=5256;POINT EMPTY', 0, 0, 0, 3.4028235e38, 1.7976931348623157e308, -0.001, '-0', true, '2000-02-29',
  '1999-12-31 23:59:59.999999', '1970-01-01 00:00:00+00', '00:00:00', '00:00:00+00', '0', 'İIıi', 'ĞÜŞÖÇ',
  'é', '\x00', 'null', 'null', 'a0eebc99-9c0b-4ef8-bb6d-6bb9bd380a12', 1, '10.0.0.1', '{1,2}', 0),
 ('SRID=5256;POINT ZM(1 2 3 4)', 5, 6, 7, 1.5, 0.30000000000000004, 1.5, 0.1, false, '2024-01-01',
  '2024-01-01 00:00:00', '2024-01-01 12:00:00-05', '12:00:00', '12:00:00+00', '00:00:00.000001', 'a', 'b', 'c',
  '\x01', '1', '1', 'a0eebc99-9c0b-4ef8-bb6d-6bb9bd380a13', 2, '10.0.0.2', '{x}', 1),
 ('SRID=5256;MULTIPOLYGON(((0 0,1 0,1 1,0 0)),((5 5,6 5,6 6,5 5)))', 8, 9, 10, 16777217, 9007199254740993,
  0.5, 2.5, true, '2024-06-01', '2024-06-01 10:00:00', '2024-06-01 10:00:00+00', '10:00:00', '10:00:00+03',
  '1 day', 'Z', 'Z', 'Z', '\x02', '{}', '{}', 'a0eebc99-9c0b-4ef8-bb6d-6bb9bd380a14', 3, '10.0.0.3', '{z}', 2),
 ('SRID=5256;LINESTRING Z(0 0 0,1 1 1)', 11, 12, 13, -1e-45, -5e-324, 0.25, 1e-30, false, '2024-06-01',
  '2024-06-01 10:00:00', '2024-06-01 10:00:00+00', '10:00:00', '10:00:00+03', '1 day', 'Z', 'Z', 'Z', '\x03', '{}',
  '{}', 'a0eebc99-9c0b-4ef8-bb6d-6bb9bd380a15', 4, '10.0.0.4', '{z}', 3);
CREATE TABLE public.kentos_olcum_cografya (fid serial PRIMARY KEY, geom geography(Geometry, 4326), ad text);
INSERT INTO public.kentos_olcum_cografya (geom, ad) VALUES
 ('SRID=4326;POINT(30 35)', 'iç'), ('SRID=4326;POINT(30 40.3)', 'üst kenarın biraz üstü'),
 ('SRID=4326;POINT(30 40.45)', 'büyük çemberin üstü'), ('SRID=4326;POINT(30 29.9)', 'alt kenarın biraz altı'),
 ('SRID=4326;POINT(19.95 35)', 'sol kenarın biraz dışı'),
 ('SRID=4326;LINESTRING(10 41,50 41)', 'kutunun üstünden geçen çizgi');
"#;

const TEARDOWN: &str =
    "DROP TABLE IF EXISTS public.kentos_olcum; DROP TABLE IF EXISTS public.kentos_olcum_cografya;
DROP DOMAIN IF EXISTS public.kentos_olcum_sayi;";

/// A data driver's value as the bound layer's kind of value, read for what it says: a yes or no as 1 or 0, every
/// text-like value as its text.
fn natural(v: &D) -> G {
    match v {
        D::Null => G::Null,
        D::Bool(b) => G::Integer(i64::from(*b)),
        D::Int(i) => G::Integer(*i),
        D::Real(r) => G::Real(*r),
        D::Blob(b) => G::Blob(b.clone()),
        D::Decimal(t) | D::Text(t) | D::Date(t) | D::DateTime(t) | D::Time(t) | D::Json(t) => {
            G::Text(t.clone())
        }
    }
}

/// The same value, NaN and the sign of zero included.
fn same(a: &G, b: &G) -> bool {
    format!("{a:?}") == format!("{b:?}")
}

/// Runs `statements`; after the setup, each row's key and geometry as PostGIS writes it.
async fn sql(address: &str, statements: &str) -> Vec<(i64, Option<Vec<u8>>)> {
    let password = std::env::var("PGPASSWORD").unwrap_or_default();
    let mut conn: PgConnection = PgConnectOptions::from_str(address)
        .expect("address")
        .password(&password)
        .connect()
        .await
        .expect("connect");
    sqlx::raw_sql(sqlx::AssertSqlSafe(statements))
        .execute(&mut conn)
        .await
        .expect("statements");
    if statements == TEARDOWN {
        return Vec::new();
    }
    sqlx::query("SELECT fid::bigint, ST_AsBinary(geom) FROM public.kentos_olcum ORDER BY fid")
        .fetch_all(&mut conn)
        .await
        .expect("wkb")
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect()
}

fn features(address: &str, table: &str, request: &Request) -> Vec<kentos_data::Feature> {
    let source = kentos_data_postgis::PostGis.open(address).expect("open");
    let mut out = Vec::new();
    source
        .features(table, request, &Cancel::new(), &mut |part| {
            out.extend(part);
            true
        })
        .expect("features");
    out
}

/// What the two readings gave, gathered before the tables are dropped and anything is asserted.
struct Seen {
    rows: usize,
    geometries_apart: Vec<i64>,
    columns_apart: Vec<String>,
    bound: Vec<(String, G)>,
    revisions: (String, String),
    area: (Vec<i64>, Vec<i64>),
}

fn read_both(address: &str, raw: &[(i64, Option<Vec<u8>>)]) -> Seen {
    let old = kentos_postgis::PostGis::new().expect("provider");
    let read = old.read(address, TABLE, None).expect("bound layer's read");
    let new = features(address, TABLE, &Request::default());
    let source = kentos_data_postgis::PostGis.open(address).expect("open");
    let fields: Vec<String> = source
        .schema(TABLE)
        .expect("schema")
        .fields
        .iter()
        .map(|f| f.name.clone())
        .collect();
    let mut seen = Seen {
        rows: read.rows.len().min(new.len()),
        geometries_apart: Vec::new(),
        columns_apart: Vec::new(),
        bound: Vec::new(),
        revisions: (read.revision.clone(), String::new()),
        area: (Vec::new(), Vec::new()),
    };
    // The revision as the bound layer writes it, from the data driver's values.
    let mut digest = Vec::new();
    for ((o, n), (fid, wkb)) in read.rows.iter().zip(&new).zip(raw) {
        assert_eq!((o.fid, n.fid), (*fid, *fid), "rows in key order");
        let rewritten = n
            .geometry
            .as_ref()
            .and_then(|g| g.as_ref().ok())
            .map(kentos_data::geom::write_wkb);
        if rewritten.as_ref() != wkb.as_ref() {
            seen.geometries_apart.push(*fid);
        }
        digest.extend_from_slice(&n.fid.to_le_bytes());
        match &rewritten {
            Some(b) => {
                digest.extend_from_slice(&(b.len() as u64).to_le_bytes());
                digest.extend_from_slice(b);
            }
            None => digest.extend_from_slice(&u64::MAX.to_le_bytes()),
        }
        for (i, column) in read.layer.columns.iter().enumerate() {
            let at = fields
                .iter()
                .position(|f| *f == column.name)
                .expect("one column");
            let theirs = natural(&n.values[at]);
            if !same(&o.values[i], &theirs) && !seen.columns_apart.contains(&column.name) {
                seen.columns_apart.push(column.name.clone());
            }
            if *fid == 1 {
                seen.bound.push((column.name.clone(), o.values[i].clone()));
            }
            digest.extend_from_slice(format!("{theirs:?}").as_bytes());
            digest.push(0);
        }
    }
    seen.revisions.1 = sha256_hex(&digest);
    let area = [20.0, 30.0, 40.0, 40.0];
    seen.area.0 = old
        .read(address, GEOGRAPHY, Some(area))
        .expect("bound layer's area")
        .rows
        .iter()
        .map(|r| r.fid)
        .collect();
    seen.area.1 = features(
        address,
        GEOGRAPHY,
        &Request {
            bbox: Some(area),
            ..Request::default()
        },
    )
    .iter()
    .map(|f| f.fid)
    .collect();
    seen
}

#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
fn the_bound_layer_reads_four_types_apart_from_the_data_driver() {
    let Ok(address) = std::env::var("KENTOS_PG_URL") else {
        eprintln!("KENTOS_PG_URL yok: iki sürücünün değerleri karşılaştırılmadı");
        return;
    };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let raw = rt.block_on(sql(&address, SETUP));
    let seen = std::panic::catch_unwind(|| read_both(&address, &raw));
    // The tables go before anything is asserted: the other tests read the whole catalogue.
    rt.block_on(sql(&address, TEARDOWN));
    let seen = seen.unwrap_or_else(|e| std::panic::resume_unwind(e));

    assert_eq!(seen.rows, 8);
    assert!(
        seen.geometries_apart.is_empty(),
        "{:?}",
        seen.geometries_apart
    );
    assert_eq!(seen.columns_apart, ["r", "z", "zt", "o"]);
    let bound = |name: &str| {
        seen.bound
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| format!("{v:?}"))
    };
    // The single nearest to 0.1, widened: what the column holds, not what was typed.
    assert_eq!(
        bound("r"),
        Some(format!("{:?}", G::Real(f64::from(0.1_f32))))
    );
    assert_eq!(
        bound("z").as_deref(),
        Some(r#"Text("2024-06-01 10:00:00")"#)
    );
    assert_eq!(
        bound("zt").as_deref(),
        Some(r#"Text("2024-06-01 10:00:00+00")"#)
    );
    assert_eq!(bound("o").as_deref(), Some(r#"Text("123")"#));
    assert_ne!(seen.revisions.0, seen.revisions.1);
    // The box 20–40 E, 30–40 N: the plain box keeps the point inside; the geography's `&&` also the one just above
    // its top edge and the one just left of it.
    assert_eq!(seen.area, (vec![1], vec![1, 2, 5]));
}
