//! PostGIS as a bound layer's source (docs/adr/0505, plan/gis.md CBS-04): the product commands' `TableProvider` over
//! sqlx, TLS with rustls and the system's root certificates. A table is read whole, as a GeoPackage table is
//! (`kentos_geopackage`'s layer, rows and values; geometries as ISO WKB), its revision the SHA-256 of its rows in key
//! order. An edit runs in one transaction: the table locked against writers, its revision checked again, the columns
//! added, the rows updated, inserted and deleted, the lasting ids of inserted rows kept in the schema's `kentos_uids`.
//! Passwords never come from the project: the address carries none. A database's password is the one typed for this
//! session or saved on the device for its server, port, database and user (`connections`, docs/adr/0623), else the
//! environment's `PGPASSWORD` or `~/.pgpass`.
//!
//! Tables with a single integer primary key are listed; a feature table is one in `geometry_columns`.

use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use std::time::Duration;

use kentos_contracts::encoding::sha256_hex;
use kentos_geopackage::{self as gpkg, ColumnKind, DataType, Value};
use kentos_native_application::provider::{
    Created, DbRelation, Edited, MapWrite, NewTable, Param, ProviderError, ProviderRead,
    ProviderScan, ProviderShape, ProviderTable, Reach, Reference, RowCheck, TableClash,
    TableConstraints, TableEdit, TableProvider, Unreached, register_postgis,
};
use sqlx::postgres::{PgConnectOptions, PgConnection, PgRow};
use sqlx::{Connection, Executor, Row};

pub mod connections;
mod constraints;
mod create;
mod junctions;
pub mod probe;
mod references;

/// How long a connection may take before the database counts as unreachable.
const CONNECT: Duration = Duration::from_secs(15);

/// The provider: a runtime of its own on the calling thread.
pub struct PostGis {
    runtime: tokio::runtime::Runtime,
}

impl PostGis {
    pub fn new() -> Result<Self, String> {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map(|runtime| PostGis { runtime })
            .map_err(|e| e.to_string())
    }
}

/// Registers the PostGIS provider for this process's product commands.
pub fn register() {
    if let Ok(p) = PostGis::new() {
        register_postgis(Box::new(p));
    }
}

fn unreachable(e: impl std::fmt::Display) -> ProviderError {
    ProviderError::Unreachable(e.to_string())
}

fn refused<E: std::fmt::Display + 'static>(e: E) -> ProviderError {
    // One of the table's constraints said by its kind and name (docs/adr/0755 §5).
    if let Some(v) = (&e as &dyn std::any::Any)
        .downcast_ref::<sqlx::Error>()
        .and_then(constraints::violation)
    {
        return v;
    }
    ProviderError::Refused(e.to_string())
}

// An identifier quoted, `schema.table` split and quoted: the data driver's spelling, one for both.
use kentos_data_postgis::spell::{qualified, quote};

async fn connect(address: &str) -> Result<PgConnection, ProviderError> {
    connect_within(address, CONNECT)
        .await
        .map_err(|d| ProviderError::Unreachable(d.message))
}

/// A connection that waits `wait` at most, its failure said by its kind (docs/adr/0763 §1).
async fn connect_within(address: &str, wait: Duration) -> Result<PgConnection, probe::Diagnosis> {
    let mut options = PgConnectOptions::from_str(address).map_err(|e| probe::Diagnosis {
        problem: probe::Problem::Other,
        message: e.to_string(),
    })?;
    // The drivers' one password finder (the session's, then the device's, unless the host registered its own), else
    // PGPASSWORD (else ~/.pgpass, which sqlx read with the address): a data layer's connection asks the same.
    connections::register_secrets();
    let known = kentos_data::secrets::password(
        options.get_host(),
        options.get_port(),
        options.get_database().unwrap_or_default(),
        options.get_username(),
    )
    .or_else(|| std::env::var("PGPASSWORD").ok().filter(|p| !p.is_empty()));
    let given = known.is_some();
    if let Some(pw) = known {
        options = options.password(&pw);
    }
    // Named and set as the data driver's connections are (`spell::SESSION`): the same dates, strings and floats.
    options = options.application_name(kentos_data_postgis::spell::APPLICATION);
    let at = probe::Endpoint {
        host: options.get_host(),
        port: options.get_port(),
        database: options.get_database().unwrap_or_default(),
        user: options.get_username(),
    };
    match tokio::time::timeout(wait, PgConnection::connect_with(&options)).await {
        Err(_) => Err(probe::Diagnosis {
            problem: probe::Problem::Timeout,
            message: format!(
                "{}:{} {} saniyede yanıt vermedi: sunucu kapalı, adres yanlış ya da ağ engelli olabilir",
                at.host,
                at.port,
                seconds(wait)
            ),
        }),
        Ok(Err(e)) => Err(probe::diagnose(&e, &at, given)),
        Ok(Ok(mut c)) => match c.execute(kentos_data_postgis::spell::SESSION).await {
            Ok(_) => Ok(c),
            Err(e) => Err(probe::diagnose(&e, &at, given)),
        },
    }
}

/// A wait in seconds for people: whole when whole, else with one decimal (`0,5`).
fn seconds(wait: Duration) -> String {
    let ms = wait.as_millis();
    if ms.is_multiple_of(1000) {
        (ms / 1000).to_string()
    } else {
        format!("{},{}", ms / 1000, (ms % 1000) / 100)
    }
}

/// A connection's failure as a form says it (docs/adr/0763 §1).
fn unreached(d: probe::Diagnosis) -> Reach {
    use probe::Problem as P;
    Reach {
        problem: match d.problem {
            P::Host | P::Refused => Unreached::Offline,
            P::Timeout => Unreached::Timeout,
            P::PasswordNeeded | P::Password | P::Access => Unreached::Denied,
            P::Database => Unreached::Missing,
            P::Tls | P::Certificate | P::Other => Unreached::Failed,
        },
        message: d.message,
    }
}

/// A column's kind from its PostgreSQL type (`format_type`): exact numbers (`numeric`) and times as text, so nothing
/// passes through a double that should not.
fn kind_of(decl: &str) -> ColumnKind {
    let d = decl.to_ascii_lowercase();
    let len = d
        .split_once('(')
        .and_then(|(_, r)| r.trim_end_matches(')').parse::<u32>().ok());
    match d.split('(').next().unwrap_or_default().trim() {
        "smallint" | "integer" | "bigint" => ColumnKind::Integer,
        "real" | "double precision" => ColumnKind::Real,
        "boolean" => ColumnKind::Boolean,
        "date" => ColumnKind::Date,
        "character varying" | "character" => ColumnKind::Text(len),
        "text" => ColumnKind::Text(None),
        "bytea" => ColumnKind::Blob(None),
        _ => ColumnKind::Other(decl.to_owned()),
    }
}

/// A new column's PostgreSQL type from its kind.
fn pg_type(c: &gpkg::Column) -> String {
    match &c.kind {
        ColumnKind::Integer => "bigint".into(),
        ColumnKind::Real => "double precision".into(),
        ColumnKind::Boolean => "boolean".into(),
        ColumnKind::Date => "date".into(),
        ColumnKind::DateTime => "timestamp".into(),
        ColumnKind::Text(Some(n)) => format!("varchar({n})"),
        ColumnKind::Text(None) | ColumnKind::Other(_) => "text".into(),
        ColumnKind::Blob(_) => "bytea".into(),
    }
}

/// What a select reads a column as.
fn read_as(c: &gpkg::Column) -> String {
    let q = quote(&c.name);
    match c.kind {
        ColumnKind::Integer => format!("{q}::bigint"),
        ColumnKind::Real => format!("{q}::float8"),
        ColumnKind::Boolean => format!("{q}::boolean"),
        ColumnKind::Blob(_) => format!("{q}::bytea"),
        _ => format!("{q}::text"),
    }
}

/// A table's, a view's or a query's shape: its definition, system, whether rows can be written, and what a select
/// reads from (`schema.table` quoted, or the query as a subquery; docs/adr/0582 §3).
struct Shape {
    layer: gpkg::Layer,
    srid: Option<u32>,
    writable: bool,
    from: String,
    /// The schema whose `kentos_uids` keeps lasting ids; none for a query.
    schema: Option<String>,
    /// The geometry column is PostGIS's `geography`: read through `::geometry`, not written (docs/adr/0745 §2).
    geography: bool,
}

/// The geometry a select or a box condition reads: the column, a `geography` one as `geometry` (PostGIS's cast keeps
/// the coordinates and the system; its `&&` would take a geography box).
fn geom_of(s: &Shape, g: &gpkg::GeometryColumn) -> String {
    if s.geography {
        format!("{}::geometry", quote(&g.name))
    } else {
        quote(&g.name)
    }
}

/// The integer columns a view or a query is keyed by, in the order looked for (the common names first).
const KEYS: [&str; 4] = ["fid", "id", "gid", "ogc_fid"];

/// What `table` names: a query when it starts with `SELECT` or `WITH`, else a table or a view.
fn is_query(table: &str) -> bool {
    let word: String = table
        .trim_start()
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .collect::<String>()
        .to_ascii_lowercase();
    word == "select" || word == "with"
}

/// A query's own checks and its name (`sorgu_` and the first 16 digits of its SHA-256: the same query, the same
/// lasting ids).
fn query_of(table: &str) -> Result<(String, String), ProviderError> {
    let sql = table.trim();
    if sql.contains(';') {
        return Err(ProviderError::Unreadable(
            "sorgu katmanı tek bir SELECT deyimidir; noktalı virgül olmaz".into(),
        ));
    }
    Ok((
        sql.to_owned(),
        format!("sorgu_{}", &sha256_hex(sql.as_bytes())[..16]),
    ))
}

/// A view's or a query's key: the first of `KEYS` among its integer columns.
fn key_among(name: &str, attributes: &[(String, String)]) -> Result<String, ProviderError> {
    KEYS.iter()
        .find_map(|k| {
            attributes
                .iter()
                .find(|(n, d)| n == k && kind_of(d) == ColumnKind::Integer)
                .map(|(n, _)| n.clone())
        })
        .ok_or_else(|| ProviderError::NoKey(name.to_owned()))
}

/// A geometry column's type, system and whether it is a `geography` from its declared type
/// (`geometry(MultiPolygon,5256)`, `geometry`, `geography(Point,4326)`, `geography`). A `geography` without a system is
/// WGS 84's, as PostGIS takes it (docs/adr/0745 §2).
fn geometry_decl(decl: &str) -> Option<(String, Option<u32>, bool)> {
    let d = decl.trim();
    let lower = d.to_ascii_lowercase();
    let geography = lower.starts_with("geography");
    if !geography && !lower.starts_with("geometry") {
        return None;
    }
    let fallback = geography.then_some(4326);
    let inner = d
        .split_once('(')
        .map(|(_, r)| r.trim_end_matches(')').to_owned());
    let Some(inner) = inner else {
        return Some(("GEOMETRY".into(), fallback, geography));
    };
    let mut parts = inner.split(',');
    let kind = parts
        .next()
        .unwrap_or("Geometry")
        .trim()
        .to_ascii_uppercase();
    let srid = parts
        .next()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .filter(|&s| s > 0)
        .or(fallback);
    Some((kind, srid, geography))
}

/// The geometry column of a type and dimension as `geometry_columns` says it.
fn geometry_column(name: String, kind: &str, dims: i32) -> gpkg::GeometryColumn {
    let up = kind.to_ascii_uppercase();
    let (base, z, m) = if let Some(b) = up.strip_suffix("ZM") {
        (b.to_owned(), 1, 1)
    } else if let Some(b) = up.strip_suffix('Z') {
        (b.to_owned(), 1, 0)
    } else if let Some(b) = up.strip_suffix('M') {
        (b.to_owned(), 0, 1)
    } else {
        (up, u8::from(dims >= 3), u8::from(dims >= 4))
    };
    gpkg::GeometryColumn {
        name,
        type_name: base,
        z,
        m,
    }
}

fn layer_of(
    name: String,
    geometry: Option<gpkg::GeometryColumn>,
    srid: Option<u32>,
    fid: String,
    columns: Vec<gpkg::Column>,
) -> gpkg::Layer {
    gpkg::Layer {
        name,
        data_type: if geometry.is_some() {
            DataType::Features
        } else {
            DataType::Attributes
        },
        identifier: None,
        description: None,
        bounds: None,
        srs_id: srid.and_then(|s| i32::try_from(s).ok()),
        geometry,
        fid,
        columns,
        indexed: false,
    }
}

/// A table's columns as `pg_attribute` says them: name, type, NOT NULL and the default's text, or, for a column the
/// table makes the value of itself, its clause as the DDL writes it (docs/adr/0754 §1): an identity's
/// (`attidentity`, PostgreSQL 10) or a generated column's with its expression (`attgenerated`, 12; virtual ones 18).
fn attributes_sql(version: i32) -> String {
    let identity = if version >= 100_000 {
        "a.attidentity"
    } else {
        "''::\"char\""
    };
    let generated = if version >= 120_000 {
        "a.attgenerated"
    } else {
        "''::\"char\""
    };
    format!(
        "SELECT a.attname::text, format_type(a.atttypid, a.atttypmod), a.attnotnull,
                CASE WHEN {identity} = 'a' THEN 'GENERATED ALWAYS AS IDENTITY'
                     WHEN {identity} = 'd' THEN 'GENERATED BY DEFAULT AS IDENTITY'
                     WHEN {generated} = 's' THEN 'GENERATED ALWAYS AS (' || pg_get_expr(d.adbin, d.adrelid) || ') STORED'
                     WHEN {generated} = 'v' THEN 'GENERATED ALWAYS AS (' || pg_get_expr(d.adbin, d.adrelid) || ') VIRTUAL'
                     ELSE pg_get_expr(d.adbin, d.adrelid) END
         FROM pg_attribute a LEFT JOIN pg_attrdef d ON d.adrelid = a.attrelid AND d.adnum = a.attnum
         WHERE a.attrelid = $1::regclass AND a.attnum > 0 AND NOT a.attisdropped ORDER BY a.attnum"
    )
}

fn columns_of(
    attributes: Vec<(String, String, bool, Option<String>)>,
    fid: &str,
    geometry: Option<&String>,
) -> Vec<gpkg::Column> {
    attributes
        .into_iter()
        .filter(|(n, ..)| n != fid && Some(n) != geometry)
        .map(|(name, decl, not_null, default)| gpkg::Column {
            kind: kind_of(&decl),
            name,
            decl,
            not_null,
            default,
        })
        .collect()
}

async fn shape(conn: &mut PgConnection, table: &str) -> Result<Shape, ProviderError> {
    if is_query(table) {
        return query_shape(conn, table).await;
    }
    let (sql_name, schema, name) = qualified(table);
    let exists: Option<String> = sqlx::query_scalar("SELECT to_regclass($1)::text")
        .bind(&sql_name)
        .fetch_one(&mut *conn)
        .await
        .map_err(unreachable)?;
    if exists.is_none() {
        return Err(ProviderError::NoTable(table.to_owned()));
    }
    let (relkind, version): (String, i32) = sqlx::query_as(
        "SELECT relkind::text, current_setting('server_version_num')::int FROM pg_class WHERE oid = $1::regclass",
    )
    .bind(&sql_name)
    .fetch_one(&mut *conn)
    .await
    .map_err(unreachable)?;
    let view = matches!(relkind.as_str(), "v" | "m");
    let attributes: Vec<(String, String, bool, Option<String>)> =
        sqlx::query_as(sqlx::AssertSqlSafe(attributes_sql(version)))
            .bind(&sql_name)
            .fetch_all(&mut *conn)
            .await
            .map_err(unreachable)?;
    let full = format!("{schema}.{name}");
    let fid = if view {
        let named: Vec<(String, String)> = attributes
            .iter()
            .map(|(n, d, ..)| (n.clone(), d.clone()))
            .collect();
        key_among(&full, &named)?
    } else {
        let keys: Vec<(String, String)> = sqlx::query_as(
            "SELECT a.attname::text, format_type(a.atttypid, a.atttypmod) FROM pg_index i
             JOIN pg_attribute a ON a.attrelid = i.indrelid AND a.attnum = ANY(i.indkey)
             WHERE i.indrelid = $1::regclass AND i.indisprimary",
        )
        .bind(&sql_name)
        .fetch_all(&mut *conn)
        .await
        .map_err(unreachable)?;
        match keys.as_slice() {
            [(k, t)] if matches!(t.as_str(), "smallint" | "integer" | "bigint") => k.clone(),
            _ => {
                return Err(ProviderError::NoTable(format!(
                    "{table} (tam sayı birincil anahtarı yok)"
                )));
            }
        }
    };
    // A `geometry` column first, else a `geography` one (docs/adr/0745 §2).
    let geometry: Option<(String, String, i32, i32, bool)> = sqlx::query_as(
        "SELECT f_geometry_column::text, type::text, srid, coord_dimension, false FROM geometry_columns
          WHERE f_table_schema = $1 AND f_table_name = $2
         UNION ALL
         SELECT f_geography_column::text, type::text, srid, coord_dimension, true FROM geography_columns
          WHERE f_table_schema = $1 AND f_table_name = $2
         ORDER BY 5 LIMIT 1",
    )
    .bind(&schema)
    .bind(&name)
    .fetch_optional(&mut *conn)
    .await
    .map_err(unreachable)?;
    let gname = geometry.as_ref().map(|g| g.0.clone());
    let geography = geometry.as_ref().is_some_and(|g| g.4);
    // An untyped `geometry` column takes any dimension: Z and M optional (docs/adr/0584 §2).
    let untyped = gname.as_ref().is_some_and(|g| {
        attributes
            .iter()
            .any(|(n, d, ..)| n == g && !d.contains('('))
    });
    let columns = columns_of(attributes, &fid, gname.as_ref());
    let writable: bool = !view
        && !geography
        && sqlx::query_scalar("SELECT has_table_privilege($1::regclass, 'INSERT,UPDATE,DELETE')")
            .bind(&sql_name)
            .fetch_one(&mut *conn)
            .await
            .map_err(unreachable)?;
    let srid = geometry
        .as_ref()
        .and_then(|g| u32::try_from(g.2).ok())
        .filter(|&s| s > 0);
    let geometry = geometry.map(|(column, kind, _, dims, _)| {
        let mut g = geometry_column(column, &kind, dims);
        if untyped {
            (g.z, g.m) = (2, 2);
        }
        g
    });
    Ok(Shape {
        layer: layer_of(full, geometry, srid, fid, columns),
        srid,
        writable,
        from: sql_name,
        schema: Some(schema),
        geography,
    })
}

/// A query's shape (docs/adr/0582 §3): its columns as a temporary view says them, in a transaction rolled back (a view
/// is only made, the query does not run; PostgreSQL refuses a view that would write), its geometry the first geometry
/// column, its system the declared one or the first geometry's.
async fn query_shape(conn: &mut PgConnection, table: &str) -> Result<Shape, ProviderError> {
    let (sql, name) = query_of(table)?;
    let attributes: Vec<(String, String, bool, Option<String>)> = {
        let mut tx = conn.begin().await.map_err(unreachable)?;
        tx.execute(sqlx::AssertSqlSafe(format!(
            "CREATE TEMP VIEW kentos_sorgu AS {sql}"
        )))
        .await
        .map_err(|e| ProviderError::Unreadable(e.to_string()))?;
        let found = sqlx::query_as(
            "SELECT a.attname::text, format_type(a.atttypid, a.atttypmod), false, NULL::text FROM pg_attribute a
             WHERE a.attrelid = 'pg_temp.kentos_sorgu'::regclass AND a.attnum > 0 AND NOT a.attisdropped
             ORDER BY a.attnum",
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(unreachable)?;
        tx.rollback().await.map_err(unreachable)?;
        found
    };
    let named: Vec<(String, String)> = attributes
        .iter()
        .map(|(n, d, ..)| (n.clone(), d.clone()))
        .collect();
    let fid = key_among(&name, &named)?;
    let from = format!("({sql}) AS q");
    let geometry = attributes.iter().find_map(|(n, d, ..)| {
        geometry_decl(d).map(|(kind, srid, geography)| (n.clone(), kind, srid, geography))
    });
    let srid = match &geometry {
        None => None,
        Some((_, _, Some(s), _)) => Some(*s),
        Some((g, ..)) => {
            let first: Option<i32> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "SELECT ST_SRID({q}::geometry) FROM {from} WHERE {q} IS NOT NULL LIMIT 1",
                q = quote(g)
            )))
            .fetch_optional(&mut *conn)
            .await
            .map_err(|e| ProviderError::Unreadable(e.to_string()))?;
            first.and_then(|s| u32::try_from(s).ok()).filter(|&s| s > 0)
        }
    };
    let gname = geometry.as_ref().map(|g| g.0.clone());
    let geography = geometry.as_ref().is_some_and(|g| g.3);
    let columns = columns_of(attributes, &fid, gname.as_ref());
    let geometry = geometry.map(|(column, kind, ..)| geometry_column(column, &kind, 2));
    Ok(Shape {
        layer: layer_of(name, geometry, srid, fid, columns),
        srid,
        writable: false,
        from,
        schema: None,
        geography,
    })
}

/// What a select reads of a row: its key, its geometry as WKB (or none) and `columns`' values.
fn select_of(s: &Shape, columns: &[gpkg::Column], geometry: bool) -> String {
    let mut select = vec![format!("{}::bigint", quote(&s.layer.fid))];
    select.push(match (&s.layer.geometry, geometry) {
        (Some(g), true) => format!("ST_AsBinary({})", geom_of(s, g)),
        _ => "NULL::bytea".into(),
    });
    select.extend(columns.iter().map(read_as));
    select.join(", ")
}

/// A row read by `select_of`.
fn row_of(
    r: &PgRow,
    columns: &[gpkg::Column],
) -> Result<(gpkg::Row, Option<Vec<u8>>), ProviderError> {
    let fid: i64 = r.try_get(0).map_err(unreachable)?;
    let wkb: Option<Vec<u8>> = r.try_get(1).map_err(unreachable)?;
    Ok((
        gpkg::Row {
            fid,
            geometry: wkb.as_deref().map(gpkg::read_wkb),
            values: values_of(r, columns, 2)?,
        },
        wkb,
    ))
}

/// The box condition of `area` on the shape's geometry (its placeholders from `$first`), none without one.
fn area_where(s: &Shape, area: Option<[f64; 4]>, first: usize) -> Option<String> {
    let (g, _) = (s.layer.geometry.as_ref()?, area?);
    Some(format!(
        "{} && ST_MakeEnvelope(${}, ${}, ${}, ${}, {})",
        geom_of(s, g),
        first,
        first + 1,
        first + 2,
        first + 3,
        s.srid.unwrap_or(0)
    ))
}

/// The rows in key order, all of them or those whose box meets `area`, and their revision (the SHA-256 of what was
/// read, the area first; docs/adr/0582 §1). A key seen twice is refused (a view's or a query's).
async fn rows(
    conn: &mut PgConnection,
    s: &Shape,
    area: Option<[f64; 4]>,
) -> Result<(Vec<gpkg::Row>, String), ProviderError> {
    let boxed = area_where(s, area, 1);
    let sql = format!(
        "SELECT {} FROM {} {} ORDER BY {}",
        select_of(s, &s.layer.columns, true),
        s.from,
        boxed
            .as_ref()
            .map_or(String::new(), |w| format!("WHERE {w}")),
        quote(&s.layer.fid)
    );
    let mut q = sqlx::query(sqlx::AssertSqlSafe(sql.as_str()));
    if boxed.is_some()
        && let Some(a) = area
    {
        for v in a {
            q = q.bind(v);
        }
    }
    let found: Vec<PgRow> = q.fetch_all(&mut *conn).await.map_err(unreachable)?;
    let mut digest = Vec::new();
    if let (Some(a), Some(_)) = (area, &boxed) {
        digest.extend_from_slice(b"area");
        for v in a {
            digest.extend_from_slice(&v.to_le_bytes());
        }
    }
    let mut out: Vec<gpkg::Row> = Vec::with_capacity(found.len());
    for r in &found {
        let (row, wkb) = row_of(r, &s.layer.columns)?;
        if out.last().is_some_and(|p| p.fid == row.fid) {
            return Err(ProviderError::KeyRepeats(s.layer.name.clone(), row.fid));
        }
        digest.extend_from_slice(&row.fid.to_le_bytes());
        match &wkb {
            Some(b) => {
                digest.extend_from_slice(&(b.len() as u64).to_le_bytes());
                digest.extend_from_slice(b);
            }
            None => digest.extend_from_slice(&u64::MAX.to_le_bytes()),
        }
        for v in &row.values {
            digest.extend_from_slice(format!("{v:?}").as_bytes());
            digest.push(0);
        }
        out.push(row);
    }
    Ok((out, sha256_hex(&digest)))
}

/// The rows of `keys`, as they now are, in key order (docs/adr/0582 §2).
async fn rows_by_keys(
    conn: &mut PgConnection,
    s: &Shape,
    keys: &[i64],
) -> Result<Vec<gpkg::Row>, ProviderError> {
    let sql = format!(
        "SELECT {} FROM {} WHERE {} = ANY($1) ORDER BY {}",
        select_of(s, &s.layer.columns, true),
        s.from,
        quote(&s.layer.fid),
        quote(&s.layer.fid)
    );
    let found: Vec<PgRow> = sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(keys)
        .fetch_all(&mut *conn)
        .await
        .map_err(unreachable)?;
    found
        .iter()
        .map(|r| row_of(r, &s.layer.columns).map(|(row, _)| row))
        .collect()
}

/// Of `keys`, those whose rows the account sees but may not change: seen by a plain select, not by one `FOR UPDATE`
/// (which takes the UPDATE privilege and the row security's UPDATE policies). A key no select sees is not here: the
/// update finds no row and says so. Without the privilege at all, every key.
async fn denied_keys(
    conn: &mut PgConnection,
    s: &Shape,
    keys: &[i64],
) -> Result<Vec<i64>, ProviderError> {
    let seen_sql = format!(
        "SELECT {}::bigint FROM {} WHERE {} = ANY($1)",
        quote(&s.layer.fid),
        s.from,
        quote(&s.layer.fid)
    );
    let seen: Vec<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(seen_sql.as_str()))
        .bind(keys)
        .fetch_all(&mut *conn)
        .await
        .map_err(refused)?;
    let mine_sql = format!("{seen_sql} FOR UPDATE");
    let mine: HashSet<i64> = match sqlx::query_scalar(sqlx::AssertSqlSafe(mine_sql.as_str()))
        .bind(keys)
        .fetch_all(&mut *conn)
        .await
    {
        Ok(found) => found.into_iter().collect(),
        Err(e) if is_denied(&e) => HashSet::new(),
        Err(e) => return Err(refused(e)),
    };
    let mut out: Vec<i64> = seen.into_iter().filter(|k| !mine.contains(k)).collect();
    out.sort_unstable();
    Ok(out)
}

/// Whether the database said the account lacks a privilege (SQLSTATE 42501).
fn is_denied(e: &sqlx::Error) -> bool {
    e.as_database_error().and_then(|d| d.code()).as_deref() == Some("42501")
}

/// A write's error: the row `key` the account may not change, or a refusal.
fn denied_or_refused(e: sqlx::Error, key: i64) -> ProviderError {
    if is_denied(&e) {
        ProviderError::RowsDenied(vec![key])
    } else {
        refused(e)
    }
}

/// A row's values for `columns`, read from `first` on.
fn values_of(
    r: &PgRow,
    columns: &[gpkg::Column],
    first: usize,
) -> Result<Vec<Value>, ProviderError> {
    let mut values = Vec::with_capacity(columns.len());
    for (i, c) in columns.iter().enumerate() {
        let at = i + first;
        let v = match c.kind {
            ColumnKind::Integer => r
                .try_get::<Option<i64>, _>(at)
                .map_err(unreachable)?
                .map(Value::Integer),
            ColumnKind::Real => r
                .try_get::<Option<f64>, _>(at)
                .map_err(unreachable)?
                .map(Value::Real),
            ColumnKind::Boolean => r
                .try_get::<Option<bool>, _>(at)
                .map_err(unreachable)?
                .map(|b| Value::Integer(i64::from(b))),
            ColumnKind::Blob(_) => r
                .try_get::<Option<Vec<u8>>, _>(at)
                .map_err(unreachable)?
                .map(Value::Blob),
            _ => r
                .try_get::<Option<String>, _>(at)
                .map_err(unreachable)?
                .map(Value::Text),
        }
        .unwrap_or(Value::Null);
        values.push(v);
    }
    Ok(values)
}

/// Whether the table's geometry column has a spatial index (a box is then found through it, docs/adr/0581 §2).
async fn indexed(conn: &mut PgConnection, s: &Shape) -> Result<bool, ProviderError> {
    let Some(g) = &s.layer.geometry else {
        return Ok(false);
    };
    // A query's rows have no index of their own.
    if s.schema.is_none() {
        return Ok(false);
    }
    let sql_name = s.from.clone();
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pg_index i JOIN pg_class c ON c.oid = i.indexrelid
         JOIN pg_am am ON am.oid = c.relam
         JOIN pg_attribute a ON a.attrelid = i.indrelid AND a.attnum = ANY(i.indkey)
         WHERE i.indrelid = $1::regclass AND am.amname IN ('gist', 'spgist', 'brin') AND a.attname = $2)",
    )
    .bind(&sql_name)
    .bind(&g.name)
    .fetch_one(&mut *conn)
    .await
    .map_err(unreachable)
}

/// The rows a question asks for, a part at a time in key order (docs/adr/0581 §2): the box through `&&` (the index
/// when there is one), the condition as the application sent it, the key after the last part's.
async fn scan(
    conn: &mut PgConnection,
    s: &Shape,
    q: &ProviderScan<'_>,
    f: &mut dyn FnMut(Vec<gpkg::Row>) -> bool,
) -> Result<u64, ProviderError> {
    let sql_name = s.from.clone();
    let columns: Vec<gpkg::Column> = match q.columns {
        None => s.layer.columns.clone(),
        Some(list) => list
            .iter()
            .map(|&i| {
                s.layer
                    .columns
                    .get(i)
                    .cloned()
                    .ok_or_else(|| refused(format!("{}: {i}. sütun yok", s.layer.name)))
            })
            .collect::<Result<_, _>>()?,
    };
    let key = quote(&s.layer.fid);
    let mut select = vec![format!("{key}::bigint")];
    select.push(match (&s.layer.geometry, q.geometry) {
        (Some(g), true) => format!("ST_AsBinary({})", geom_of(s, g)),
        _ => "NULL::bytea".into(),
    });
    select.extend(columns.iter().map(read_as));
    let params = q.filter.map_or(&[][..], |(_, p)| p);
    let mut wheres = Vec::new();
    if let Some((sql, _)) = q.filter {
        wheres.push(format!("({sql})"));
    }
    let mut next = params.len();
    let boxed = match (&s.layer.geometry, q.bbox) {
        (Some(g), Some(_)) => {
            let srid = s.srid.unwrap_or(0);
            wheres.push(format!(
                "{} && ST_MakeEnvelope(${}, ${}, ${}, ${}, {srid})",
                geom_of(s, g),
                next + 1,
                next + 2,
                next + 3,
                next + 4
            ));
            next += 4;
            q.bbox
        }
        _ => None,
    };
    // The order's column among those read (docs/adr/0591 §1): each part starts after the last row's value and key.
    let ordered = match &q.order {
        None => None,
        Some(o) => {
            let at = q
                .columns
                .map_or(Some(o.column), |list| {
                    list.iter().position(|&i| i == o.column)
                })
                .ok_or_else(|| refused(format!("{}. sütun sıralanıyor ama okunmuyor", o.column)))?;
            let c = s
                .layer
                .columns
                .get(o.column)
                .ok_or_else(|| refused(format!("{}: {}. sütun yok", s.layer.name, o.column)))?;
            Some((at, quote(&c.name), c.decl.clone(), o.descending))
        }
    };
    let mut place: Option<(gpkg::Value, i64)> = q.order.as_ref().and_then(|o| o.after.clone());
    let mut after = q.after.unwrap_or(i64::MIN);
    let mut handed = 0u64;
    loop {
        let mut conditions = wheres.clone();
        let mut extra: Vec<Option<String>> = Vec::new();
        match &ordered {
            None => conditions.push(format!("{key} > ${}", next + 1)),
            Some((_, c, decl, d)) => match &place {
                None => {}
                Some((gpkg::Value::Null, _)) => {
                    conditions.push(format!("({c} IS NULL AND {key} > ${})", next + 1));
                }
                Some((value, _)) => {
                    let past = if *d { "<" } else { ">" };
                    let v = format!("CAST(${} AS {decl})", next + 2);
                    conditions.push(format!(
                        "({c} {past} {v} OR ({c} = {v} AND {key} > ${}) OR {c} IS NULL)",
                        next + 1
                    ));
                    extra.push(Some(match value {
                        gpkg::Value::Integer(i) => i.to_string(),
                        gpkg::Value::Real(x) => x.to_string(),
                        gpkg::Value::Text(t) => t.clone(),
                        _ => String::new(),
                    }));
                }
            },
        }
        let order_by = match &ordered {
            None => key.clone(),
            Some((_, c, _, d)) => {
                format!("{c} {} NULLS LAST, {key}", if *d { "DESC" } else { "ASC" })
            }
        };
        let sql = format!(
            "SELECT {} FROM {sql_name}{}{} ORDER BY {order_by} LIMIT {}",
            select.join(", "),
            if conditions.is_empty() { "" } else { " WHERE " },
            conditions.join(" AND "),
            q.chunk.max(1)
        );
        let mut query = sqlx::query(sqlx::AssertSqlSafe(sql.as_str()));
        for p in params {
            query = match p {
                Param::Number(x) => query.bind(*x),
                Param::Text(t) => query.bind(t.clone()),
            };
        }
        if let Some(b) = boxed {
            for v in b {
                query = query.bind(v);
            }
        }
        let last_key = match (&ordered, &place) {
            (None, _) => Some(after),
            (Some(_), Some((_, k))) => Some(*k),
            (Some(_), None) => None,
        };
        if let Some(k) = last_key {
            query = query.bind(k);
        }
        for v in extra.into_iter().flatten() {
            query = query.bind(v);
        }
        let found: Vec<PgRow> = query.fetch_all(&mut *conn).await.map_err(unreachable)?;
        let done = found.len() < q.chunk.max(1);
        let mut part = Vec::with_capacity(found.len());
        for r in &found {
            let fid: i64 = r.try_get(0).map_err(unreachable)?;
            let wkb: Option<Vec<u8>> = r.try_get(1).map_err(unreachable)?;
            part.push(gpkg::Row {
                fid,
                geometry: wkb.as_deref().map(gpkg::read_wkb),
                values: values_of(r, &columns, 2)?,
            });
            after = fid;
        }
        if let (Some((at, ..)), Some(r)) = (&ordered, part.last()) {
            place = Some((r.values[*at].clone(), r.fid));
        }
        handed += part.len() as u64;
        if part.is_empty() || !f(part) || done {
            return Ok(handed);
        }
    }
}

async fn uids(
    conn: &mut PgConnection,
    schema: &str,
    table: &str,
) -> Result<HashMap<i64, String>, ProviderError> {
    let side = format!("{}.kentos_uids", quote(schema));
    let exists: Option<String> = sqlx::query_scalar("SELECT to_regclass($1)::text")
        .bind(&side)
        .fetch_one(&mut *conn)
        .await
        .map_err(unreachable)?;
    if exists.is_none() {
        return Ok(HashMap::new());
    }
    let found: Vec<(i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT pk, uid::text FROM {side} WHERE table_name = $1"
    )))
    .bind(table)
    .fetch_all(&mut *conn)
    .await
    .map_err(unreachable)?;
    Ok(found.into_iter().collect())
}

/// A value bound for a column: text cast to the column's type, or bytes.
enum Bound {
    Text(Option<String>),
    Bytes(Option<Vec<u8>>),
}

fn bound(v: &Value) -> Bound {
    match v {
        Value::Null => Bound::Text(None),
        Value::Integer(i) => Bound::Text(Some(i.to_string())),
        Value::Real(r) => Bound::Text(Some(format!("{r:?}"))),
        Value::Text(t) => Bound::Text(Some(t.clone())),
        Value::Blob(b) => Bound::Bytes(Some(b.clone())),
    }
}

/// A transaction that cannot change the database: a view's and a query's rows are read in one (docs/adr/0582 §3).
async fn read_only(
    conn: &mut PgConnection,
) -> Result<sqlx::Transaction<'_, sqlx::Postgres>, ProviderError> {
    let mut tx = conn.begin().await.map_err(unreachable)?;
    tx.execute("SET TRANSACTION READ ONLY")
        .await
        .map_err(unreachable)?;
    Ok(tx)
}

/// The lasting ids KentOS keeps for the rows of `s` (none for a query).
async fn uids_of(
    conn: &mut PgConnection,
    s: &Shape,
) -> Result<HashMap<i64, String>, ProviderError> {
    match &s.schema {
        Some(schema) => uids(conn, schema, &s.layer.name).await,
        None => Ok(HashMap::new()),
    }
}

/// One table's edits inside an open transaction (docs/adr/0582 §2, 0584 §1): the table locked, the rows the edits touch
/// checked (or the area's revision), the edits written, the area's revision before and after.
async fn edit_in(
    tx: &mut PgConnection,
    table: &str,
    area: Option<[f64; 4]>,
    revision: &str,
    check: Option<&mut RowCheck<'_>>,
    edits: &gpkg::Edits,
) -> Result<Edited, ProviderError> {
    let s = shape(&mut *tx, table).await?;
    if !s.writable {
        return Err(refused(format!("{} salt okunur", s.layer.name)));
    }
    let sql_name = s.from.clone();
    let full = s.layer.name.clone();
    let schema = s.schema.clone().unwrap_or_default();
    tx.execute(sqlx::AssertSqlSafe(format!(
        "LOCK TABLE {sql_name} IN SHARE ROW EXCLUSIVE MODE"
    )))
    .await
    .map_err(refused)?;
    // The rows the edits touch, as they now are, against the layer's base (docs/adr/0582 §2).
    let checked = check.is_some();
    if let Some(check) = check {
        let mut touched: Vec<i64> = edits.update.iter().map(|(fid, _)| *fid).collect();
        touched.extend(edits.delete.iter().copied());
        touched.sort_unstable();
        touched.dedup();
        if !touched.is_empty() {
            let now = rows_by_keys(&mut *tx, &s, &touched).await?;
            if let Err(changed) = check(&s.layer, &now) {
                return Err(ProviderError::RowsChanged(changed));
            }
        }
    }
    let (_, before) = rows(&mut *tx, &s, area).await?;
    if (!checked || !revision.is_empty()) && before != revision {
        return Err(ProviderError::Changed);
    }
    // The rows the edits change that the account sees but may not change (docs/adr/0585 §2): refused before a row is
    // written, so a strict write is all or nothing over privileges and row security too.
    let mut keys: Vec<i64> = edits.update.iter().map(|(fid, _)| *fid).collect();
    keys.extend(edits.delete.iter().copied());
    keys.sort_unstable();
    keys.dedup();
    if !keys.is_empty() {
        let denied = denied_keys(&mut *tx, &s, &keys).await?;
        if !denied.is_empty() {
            return Err(ProviderError::RowsDenied(denied));
        }
    }
    for c in &edits.add_columns {
        tx.execute(sqlx::AssertSqlSafe(format!(
            "ALTER TABLE {sql_name} ADD COLUMN {} {}",
            quote(&c.name),
            pg_type(c)
        )))
        .await
        .map_err(refused)?;
    }
    // The columns written, in the rows' order: the table's, then those added.
    let mut columns: Vec<(String, String, bool)> = s
        .layer
        .columns
        .iter()
        .map(|c| {
            (
                quote(&c.name),
                c.decl.clone(),
                matches!(c.kind, ColumnKind::Blob(_)),
            )
        })
        .collect();
    columns.extend(edits.add_columns.iter().map(|c| {
        (
            quote(&c.name),
            pg_type(c),
            matches!(c.kind, ColumnKind::Blob(_)),
        )
    }));
    let srid = s.srid.unwrap_or(0);
    let geom = s.layer.geometry.as_ref().map(|g| quote(&g.name));
    let mut targets: Vec<String> = Vec::new();
    let mut slots: Vec<String> = Vec::new();
    let mut n = 0usize;
    if let Some(g) = &geom {
        n += 1;
        targets.push(g.clone());
        slots.push(format!("ST_SetSRID(ST_GeomFromWKB(${n}), {srid})"));
    }
    for (q, decl, bytes) in &columns {
        n += 1;
        targets.push(q.clone());
        slots.push(if *bytes {
            format!("${n}")
        } else {
            format!("CAST(${n} AS {decl})")
        });
    }
    let width = columns.len();
    let bind_row = |row: &gpkg::NewRow| -> Result<(Option<Vec<u8>>, Vec<Bound>), ProviderError> {
        if row.values.len() != width {
            return Err(refused(format!(
                "satırda {} değer var, {width} sütun bekleniyor",
                row.values.len()
            )));
        }
        Ok((
            row.geometry.as_ref().map(gpkg::write_wkb),
            row.values.iter().map(bound).collect(),
        ))
    };
    macro_rules! with_values {
        ($q:expr, $wkb:expr, $vals:expr) => {{
            let mut q = $q;
            if geom.is_some() {
                q = q.bind($wkb);
            }
            for v in $vals {
                q = match v {
                    Bound::Text(t) => q.bind(t),
                    Bound::Bytes(b) => q.bind(b),
                };
            }
            q
        }};
    }
    // A column the table makes itself is not set: PostgreSQL takes no value but DEFAULT for a generated column or an
    // identity it always numbers (docs/adr/0754 §2). The added columns are plain.
    let first = usize::from(geom.is_some());
    let writes: Vec<bool> = (0..targets.len())
        .map(|i| {
            i < first
                || s.layer
                    .columns
                    .get(i - first)
                    .is_none_or(|c| gpkg::Making::of(c).written())
        })
        .collect();
    if !edits.update.is_empty() && writes.iter().any(|w| *w) {
        let mut k = 0usize;
        let sets: Vec<String> = targets
            .iter()
            .zip(&slots)
            .zip(&writes)
            .filter(|(_, w)| **w)
            .map(|((t, slot), _)| {
                k += 1;
                format!("{t} = {}", renumber(slot, k))
            })
            .collect();
        let sql = format!(
            "UPDATE {sql_name} SET {} WHERE {} = ${}",
            sets.join(", "),
            quote(&s.layer.fid),
            k + 1
        );
        for (fid, row) in &edits.update {
            let (wkb, vals) = bind_row(row)?;
            let vals: Vec<Bound> = vals
                .into_iter()
                .enumerate()
                .filter(|(i, _)| writes[first + i])
                .map(|(_, v)| v)
                .collect();
            let q =
                with_values!(sqlx::query(sqlx::AssertSqlSafe(sql.as_str())), wkb, vals).bind(*fid);
            let done = q
                .execute(&mut *tx)
                .await
                .map_err(|e| denied_or_refused(e, *fid))?;
            if done.rows_affected() != 1 {
                return Err(refused(format!(
                    "{full} tablosunda {fid} anahtarlı satır yok"
                )));
            }
        }
    }
    // An updated row's generated columns read again: the table worked them out from its new values (docs/adr/0754).
    let back: Vec<usize> = s
        .layer
        .columns
        .iter()
        .enumerate()
        .filter(|(_, c)| gpkg::Making::of(c).read_back())
        .map(|(i, _)| i)
        .collect();
    let mut refreshed: Vec<(i64, Vec<(usize, gpkg::Value)>)> = Vec::new();
    if !back.is_empty() && !edits.update.is_empty() {
        let keys: Vec<i64> = edits.update.iter().map(|(fid, _)| *fid).collect();
        for row in rows_by_keys(&mut *tx, &s, &keys).await? {
            let got = back
                .iter()
                .filter_map(|i| row.values.get(*i).map(|v| (*i, v.clone())))
                .collect();
            refreshed.push((row.fid, got));
        }
    }
    let mut inserted = Vec::with_capacity(edits.insert.len());
    let mut lefts: Vec<Vec<usize>> = Vec::with_capacity(edits.insert.len());
    // A new row's empty value of a column with a default is the table's: `DEFAULT` in its place (docs/adr/0750), the
    // slots after it numbered on; so is any value of a column the table always makes (docs/adr/0754).
    for (_, row) in &edits.insert {
        let (wkb, vals) = bind_row(row)?;
        let left = gpkg::left_to_default(&s.layer.columns, &row.values);
        let sql = if targets.is_empty() {
            format!(
                "INSERT INTO {sql_name} DEFAULT VALUES RETURNING {}::bigint",
                quote(&s.layer.fid)
            )
        } else {
            let mut k = 0usize;
            let places: Vec<String> = slots
                .iter()
                .enumerate()
                .map(|(i, slot)| {
                    if i >= first && left.contains(&(i - first)) {
                        return "DEFAULT".to_owned();
                    }
                    k += 1;
                    renumber(slot, k)
                })
                .collect();
            format!(
                "INSERT INTO {sql_name} ({}) VALUES ({}) RETURNING {}::bigint",
                targets.join(", "),
                places.join(", "),
                quote(&s.layer.fid)
            )
        };
        let vals: Vec<Bound> = vals
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !left.contains(i))
            .map(|(_, v)| v)
            .collect();
        let q = with_values!(
            sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql.as_str())),
            wkb,
            vals
        );
        inserted.push(q.fetch_one(&mut *tx).await.map_err(refused)?);
        lefts.push(left);
    }
    // What the table gave the columns left to their defaults, read back as any row is read.
    let mut filled: Vec<Vec<(usize, gpkg::Value)>> = vec![Vec::new(); inserted.len()];
    let keys: Vec<i64> = inserted
        .iter()
        .zip(&lefts)
        .filter(|(_, l)| !l.is_empty())
        .map(|(k, _)| *k)
        .collect();
    if !keys.is_empty() {
        let back = rows_by_keys(&mut *tx, &s, &keys).await?;
        for ((key, left), out) in inserted.iter().zip(&lefts).zip(filled.iter_mut()) {
            if let Some(row) = back.iter().find(|r| r.fid == *key) {
                *out = left
                    .iter()
                    .filter_map(|i| row.values.get(*i).map(|v| (*i, v.clone())))
                    .collect();
            }
        }
    }
    if !edits.delete.is_empty() {
        let sql = format!("DELETE FROM {sql_name} WHERE {} = $1", quote(&s.layer.fid));
        for fid in &edits.delete {
            sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
                .bind(*fid)
                .execute(&mut *tx)
                .await
                .map_err(|e| denied_or_refused(e, *fid))?;
        }
    }
    if !edits.insert.is_empty() || !edits.delete.is_empty() {
        let side = format!("{}.kentos_uids", quote(&schema));
        tx.execute(sqlx::AssertSqlSafe(format!(
            "CREATE TABLE IF NOT EXISTS {side} (table_name text NOT NULL, pk bigint NOT NULL, uid uuid NOT NULL,
             PRIMARY KEY (table_name, pk))"
        )))
        .await
        .map_err(|e| refused(format!("kalıcı kimliklerin tablosu ({side}) açılamadı: {e}")))?;
        let put = format!(
            "INSERT INTO {side} VALUES ($1, $2, CAST($3 AS uuid)) ON CONFLICT (table_name, pk) DO UPDATE SET uid = EXCLUDED.uid"
        );
        for (pk, (uid, _)) in inserted.iter().zip(&edits.insert) {
            sqlx::query(sqlx::AssertSqlSafe(put.as_str()))
                .bind(&full)
                .bind(*pk)
                .bind(uid)
                .execute(&mut *tx)
                .await
                .map_err(refused)?;
        }
        let gone = format!("DELETE FROM {side} WHERE table_name = $1 AND pk = $2");
        for fid in &edits.delete {
            sqlx::query(sqlx::AssertSqlSafe(gone.as_str()))
                .bind(&full)
                .bind(*fid)
                .execute(&mut *tx)
                .await
                .map_err(refused)?;
        }
    }
    lineage_in(&mut *tx, &schema, &full, &edits.lineage).await?;
    let s = shape(&mut *tx, table).await?;
    let (_, after) = rows(&mut *tx, &s, area).await?;
    Ok(Edited {
        inserted,
        filled,
        refreshed,
        before,
        after,
    })
}

/// A value slot (`CAST($3 AS text)`, `$3`) with its parameter numbered `k` instead.
fn renumber(slot: &str, k: usize) -> String {
    let Some(at) = slot.find('$') else {
        return slot.to_owned();
    };
    let end = slot[at + 1..]
        .find(|c: char| !c.is_ascii_digit())
        .map_or(slot.len(), |n| at + 1 + n);
    format!("{}${k}{}", &slot[..at], &slot[end..])
}

/// The written rows' parents (docs/adr/0598 §3), in the edit's transaction: each row's rows of the schema's
/// `kentos_lineage` replaced by the drawing's; the table made only when a row has a parent.
async fn lineage_in(
    tx: &mut PgConnection,
    schema: &str,
    table: &str,
    rows: &[(String, Vec<gpkg::LineageRow>)],
) -> Result<(), ProviderError> {
    if rows.is_empty() || schema.is_empty() {
        return Ok(());
    }
    let side = format!("{}.kentos_lineage", quote(schema));
    let has: bool = sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL")
        .bind(&side)
        .fetch_one(&mut *tx)
        .await
        .map_err(refused)?;
    let any = rows.iter().any(|(_, r)| !r.is_empty());
    if !has && !any {
        return Ok(());
    }
    if !has {
        tx.execute(sqlx::AssertSqlSafe(format!(
            "CREATE TABLE {side} (table_name text NOT NULL, child uuid NOT NULL, parent uuid NOT NULL, operation text NOT NULL,
             step text NOT NULL, PRIMARY KEY (table_name, child, parent, operation, step))"
        )))
        .await
        .map_err(|e| refused(format!("soy kayıtlarının tablosu ({side}) açılamadı: {e}")))?;
    }
    let gone = format!("DELETE FROM {side} WHERE table_name = $1 AND child = CAST($2 AS uuid)");
    let put = format!(
        "INSERT INTO {side} VALUES ($1, CAST($2 AS uuid), CAST($3 AS uuid), $4, $5) ON CONFLICT DO NOTHING"
    );
    for (child, parents) in rows {
        sqlx::query(sqlx::AssertSqlSafe(gone.as_str()))
            .bind(table)
            .bind(child)
            .execute(&mut *tx)
            .await
            .map_err(refused)?;
        for p in parents {
            sqlx::query(sqlx::AssertSqlSafe(put.as_str()))
                .bind(table)
                .bind(child)
                .bind(&p.parent)
                .bind(&p.operation)
                .bind(&p.step)
                .execute(&mut *tx)
                .await
                .map_err(refused)?;
        }
    }
    Ok(())
}

/// A box's corners as a row: min x, min y, max x, max y, each NULL without statistics.
type Corners = (Option<f64>, Option<f64>, Option<f64>, Option<f64>);

/// The box PostgreSQL's statistics estimate for a table's geometry column (`ST_EstimatedExtent`, docs/adr/0599 §2);
/// none for a table never analysed, a view, or a box that is not finite.
async fn estimated_extent(
    conn: &mut PgConnection,
    schema: &str,
    table: &str,
    column: &str,
) -> Option<[f64; 4]> {
    let row: Option<Corners> = sqlx::query_as(
        "SELECT ST_XMin(e)::float8, ST_YMin(e)::float8, ST_XMax(e)::float8, ST_YMax(e)::float8
           FROM (SELECT ST_EstimatedExtent($1, $2, $3)::box3d AS e) s",
    )
    .bind(schema)
    .bind(table)
    .bind(column)
    .fetch_optional(&mut *conn)
    .await
    .ok()
    .flatten();
    let (Some(x0), Some(y0), Some(x1), Some(y1)) = row? else {
        return None;
    };
    let b = [x0, y0, x1, y1];
    (b.iter().all(|v| v.is_finite()) && x0 <= x1 && y0 <= y1).then_some(b)
}

impl TableProvider for PostGis {
    fn reach(&self, address: &str, table: &str, wait: Duration) -> Result<(), Reach> {
        self.runtime.block_on(async {
            let started = std::time::Instant::now();
            let mut conn = connect_within(address, wait).await.map_err(unreached)?;
            let (quoted, _, _) = qualified(table);
            let left = wait.saturating_sub(started.elapsed()).max(Duration::from_millis(50));
            let asked = tokio::time::timeout(
                left,
                sqlx::query_as::<_, (bool, Option<bool>)>(
                    "SELECT to_regclass($1) IS NOT NULL, has_table_privilege(to_regclass($1), 'SELECT')",
                )
                .bind(&quoted)
                .fetch_one(&mut conn),
            )
            .await;
            let _ = conn.close().await;
            match asked {
                Err(_) => Err(Reach {
                    problem: Unreached::Timeout,
                    message: format!("Veritabanı “{table}” tablosunu {} saniyede söylemedi.", seconds(wait)),
                }),
                // A schema the account may not look into (no USAGE) refuses the name's lookup itself.
                Ok(Err(sqlx::Error::Database(db))) if db.code().as_deref() == Some("42501") => Err(Reach {
                    problem: Unreached::Denied,
                    message: format!("Bu kullanıcının “{table}” tablosunun şemasına erişim yetkisi yok (USAGE)."),
                }),
                Ok(Err(e)) => Err(Reach {
                    problem: Unreached::Failed,
                    message: format!("“{table}” tablosu sorulamadı: {e}"),
                }),
                Ok(Ok((false, _))) => Err(Reach {
                    problem: Unreached::Missing,
                    message: format!("Veritabanında “{table}” tablosu yok."),
                }),
                Ok(Ok((true, Some(false)))) => Err(Reach {
                    problem: Unreached::Denied,
                    message: format!("Bu kullanıcının “{table}” tablosunu okuma yetkisi yok (SELECT)."),
                }),
                Ok(Ok(_)) => Ok(()),
            }
        })
    }

    fn tables(&self, address: &str) -> Result<Vec<ProviderTable>, ProviderError> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await?;
            let names: Vec<(String, String, Option<String>)> = sqlx::query_as(
                "SELECT n.nspname::text, c.relname::text, obj_description(c.oid, 'pg_class')::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                 WHERE c.relkind IN ('r', 'p', 'v', 'm') AND n.nspname NOT IN ('pg_catalog', 'information_schema', 'topology', 'tiger')
                   AND n.nspname NOT LIKE 'pg_toast%'
                   AND c.relname NOT IN ('spatial_ref_sys', 'kentos_uids', 'kentos_lineage', 'geometry_columns', 'geography_columns')
                 ORDER BY n.nspname, c.relname",
            )
            .fetch_all(&mut conn)
            .await
            .map_err(unreachable)?;
            let mut out = Vec::new();
            for (schema, name, comment) in names {
                let table = format!("{schema}.{name}");
                // Tables without a single integer key and views without one of KEYS are not read, so not listed.
                let Ok(s) = shape(&mut conn, &table).await else { continue };
                let rows: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {}", s.from)))
                    .fetch_one(&mut conn)
                    .await
                    .map_err(unreachable)?;
                let g = s.layer.geometry.as_ref();
                let extent = match g {
                    Some(g) => estimated_extent(&mut conn, &schema, &name, &g.name).await,
                    None => None,
                };
                out.push(ProviderTable {
                    data: if g.is_some() { "features" } else { "attributes" }.into(),
                    rows: rows.max(0) as u64,
                    geometry: g.map(|g| g.type_name.clone()),
                    srid: s.srid,
                    extent,
                    z: g.is_some_and(|g| g.z != 0),
                    m: g.is_some_and(|g| g.m != 0),
                    columns: s.layer.columns.clone(),
                    writable: s.writable,
                    name: table,
                    comment,
                });
            }
            let _ = conn.close().await;
            Ok(out)
        })
    }

    fn read(
        &self,
        address: &str,
        table: &str,
        area: Option<[f64; 4]>,
    ) -> Result<ProviderRead, ProviderError> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await?;
            let s = shape(&mut conn, table).await?;
            let uids = uids_of(&mut conn, &s).await?;
            let (rows, revision) = {
                let mut tx = read_only(&mut conn).await?;
                let read = rows(&mut tx, &s, area).await?;
                tx.rollback().await.map_err(unreachable)?;
                read
            };
            let _ = conn.close().await;
            Ok(ProviderRead {
                layer: s.layer,
                rows,
                uids,
                srid: s.srid,
                writable: s.writable,
                revision,
            })
        })
    }

    fn describe(&self, address: &str, table: &str) -> Result<ProviderShape, ProviderError> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await?;
            let mut s = shape(&mut conn, table).await?;
            s.layer.indexed = indexed(&mut conn, &s).await?;
            let uids = uids_of(&mut conn, &s).await?;
            let _ = conn.close().await;
            Ok(ProviderShape {
                layer: s.layer,
                srid: s.srid,
                uids,
            })
        })
    }

    fn scan(
        &self,
        address: &str,
        table: &str,
        q: &ProviderScan<'_>,
        f: &mut dyn FnMut(Vec<gpkg::Row>) -> bool,
    ) -> Result<u64, ProviderError> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await?;
            let s = shape(&mut conn, table).await?;
            let handed = {
                let mut tx = read_only(&mut conn).await?;
                let handed = scan(&mut tx, &s, q, f).await?;
                tx.rollback().await.map_err(unreachable)?;
                handed
            };
            let _ = conn.close().await;
            Ok(handed)
        })
    }

    fn edit(
        &self,
        address: &str,
        table: &str,
        area: Option<[f64; 4]>,
        revision: &str,
        check: Option<&mut RowCheck<'_>>,
        edits: &gpkg::Edits,
    ) -> Result<Edited, ProviderError> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await?;
            let mut tx = conn.begin().await.map_err(unreachable)?;
            let edited = edit_in(&mut tx, table, area, revision, check, edits).await?;
            tx.commit().await.map_err(refused)?;
            let _ = conn.close().await;
            Ok(edited)
        })
    }

    fn edit_many(
        &self,
        address: &str,
        items: Vec<TableEdit<'_, '_>>,
    ) -> Result<Vec<Edited>, (usize, ProviderError)> {
        self.edit_many_mapped(address, items, &[])
    }

    fn edit_many_mapped(
        &self,
        address: &str,
        items: Vec<TableEdit<'_, '_>>,
        maps: &[MapWrite],
    ) -> Result<Vec<Edited>, (usize, ProviderError)> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await.map_err(|e| (0, e))?;
            let mut tx = conn.begin().await.map_err(|e| (0, unreachable(e)))?;
            // Every table locked first, in its name's order, so two writers of the same tables cannot wait on each
            // other (docs/adr/0584 §1); the junction tables of their references with them (docs/adr/0590 §3).
            let mut order: Vec<(String, usize)> = Vec::with_capacity(items.len() + maps.len());
            for (i, t) in items.iter().enumerate() {
                let s = shape(&mut tx, t.table).await.map_err(|e| (i, e))?;
                if !s.writable {
                    return Err((i, refused(format!("{} salt okunur", s.layer.name))));
                }
                order.push((s.from.clone(), i));
            }
            for (m, w) in maps.iter().enumerate() {
                order.push((qualified(&w.mapping).0, items.len() + m));
            }
            order.sort();
            order.dedup_by(|a, b| a.0 == b.0);
            for (from, i) in &order {
                tx.execute(sqlx::AssertSqlSafe(format!(
                    "LOCK TABLE {from} IN SHARE ROW EXCLUSIVE MODE"
                )))
                .await
                .map_err(|e| (*i, refused(e)))?;
            }
            let n = items.len();
            let mut out = Vec::with_capacity(n);
            for (i, t) in items.into_iter().enumerate() {
                out.push(
                    edit_in(&mut tx, t.table, t.area, t.revision, t.check, t.edits)
                        .await
                        .map_err(|e| (i, e))?,
                );
            }
            for (m, w) in maps.iter().enumerate() {
                junctions::write(&mut tx, w, &out)
                    .await
                    .map_err(|e| (n + m, e))?;
            }
            tx.commit().await.map_err(|e| (0, refused(e)))?;
            let _ = conn.close().await;
            Ok(out)
        })
    }

    fn references(
        &self,
        address: &str,
        table: &str,
        most: usize,
    ) -> Result<Vec<Reference>, ProviderError> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await?;
            let found = references::read(&mut conn, table, most).await;
            let _ = conn.close().await;
            found
        })
    }

    fn constraints(&self, address: &str, table: &str) -> Result<TableConstraints, ProviderError> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await?;
            let found = constraints::read(&mut conn, table).await;
            let _ = conn.close().await;
            found
        })
    }

    fn relation(
        &self,
        address: &str,
        child: &str,
        parent: &str,
    ) -> Result<DbRelation, ProviderError> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await?;
            let found = junctions::relation(&mut conn, child, parent).await;
            let _ = conn.close().await;
            found
        })
    }

    fn mapping_rows(&self, address: &str, mapping: &str) -> Result<Vec<(i64, i64)>, ProviderError> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await?;
            let rows = junctions::rows(&mut conn, mapping).await;
            let _ = conn.close().await;
            rows
        })
    }

    fn map(
        &self,
        address: &str,
        child: &str,
        parent: &str,
        mapping: &str,
        pairs: &[(i64, i64)],
    ) -> Result<(), ProviderError> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await?;
            let mut tx = conn.begin().await.map_err(unreachable)?;
            junctions::map(&mut tx, child, parent, mapping, pairs).await?;
            tx.commit().await.map_err(refused)?;
            let _ = conn.close().await;
            Ok(())
        })
    }

    fn unmap(&self, address: &str, mapping: &str) -> Result<(), ProviderError> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await?;
            let mut tx = conn.begin().await.map_err(unreachable)?;
            junctions::unmap(&mut tx, mapping).await?;
            tx.commit().await.map_err(refused)?;
            let _ = conn.close().await;
            Ok(())
        })
    }

    fn detach(&self, address: &str, notes: &[(String, String)]) -> Result<usize, ProviderError> {
        self.runtime.block_on(async {
            let mut conn = connect(address).await?;
            let mut tx = conn.begin().await.map_err(unreachable)?;
            let mut left = 0usize;
            for (table, note) in notes {
                let (sql_name, schema, name) = qualified(table);
                tx.execute(sqlx::AssertSqlSafe(format!(
                    "COMMENT ON TABLE {sql_name} IS '{}'",
                    note.replace('\'', "''")
                )))
                .await
                .map_err(refused)?;
                let side = format!("{}.kentos_uids", quote(&schema));
                let has: bool = sqlx::query_scalar(
                    "SELECT EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                      WHERE n.nspname = $1 AND c.relname = 'kentos_uids')",
                )
                .bind(&schema)
                .fetch_one(&mut *tx)
                .await
                .map_err(refused)?;
                if has {
                    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
                        "DELETE FROM {side} WHERE table_name = $1"
                    )))
                    .bind(format!("{schema}.{name}"))
                    .execute(&mut *tx)
                    .await
                    .map_err(refused)?;
                    left += done.rows_affected() as usize;
                }
            }
            tx.commit().await.map_err(refused)?;
            let _ = conn.close().await;
            Ok(left)
        })
    }

    fn create_tables(
        &self,
        address: &str,
        tables: &[NewTable],
        clash: TableClash,
        batch: usize,
        go: &mut dyn FnMut(u64, u64) -> bool,
    ) -> Created {
        self.runtime.block_on(async {
            let mut conn = connect(address).await.map_err(|e| (0, e))?;
            let mut tx = conn.begin().await.map_err(|e| (0, unreachable(e)))?;
            let made = create::create(&mut tx, tables, clash, batch, go).await;
            let out = match made {
                Ok(Some(done)) => {
                    tx.commit().await.map_err(|e| (0, refused(e)))?;
                    Ok(Some(done))
                }
                other => {
                    let _ = tx.rollback().await;
                    other
                }
            };
            let _ = conn.close().await;
            out
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A database that cannot be reached is said by its kind (docs/adr/0763 §1).
    #[test]
    fn a_closed_port_is_offline_and_a_silent_server_a_timeout() {
        let provider = PostGis::new().expect("runtime");
        let closed = std::net::TcpListener::bind("127.0.0.1:0").expect("port");
        let port = closed.local_addr().expect("address").port();
        drop(closed);
        let at = format!("postgresql://kentos@127.0.0.1:{port}/yok");
        let r = provider
            .reach(&at, "public.ilce", Duration::from_millis(2000))
            .expect_err("closed");
        assert_eq!(r.problem, Unreached::Offline, "{}", r.message);
        assert!(
            r.message.contains("bağlantıyı kabul etmedi"),
            "{}",
            r.message
        );
        // The kernel takes the connection into the backlog; nobody ever answers.
        let silent = std::net::TcpListener::bind("127.0.0.1:0").expect("port");
        let port = silent.local_addr().expect("address").port();
        let at = format!("postgresql://kentos@127.0.0.1:{port}/sessiz");
        let started = std::time::Instant::now();
        let r = provider
            .reach(&at, "public.ilce", Duration::from_millis(300))
            .expect_err("silent");
        assert_eq!(r.problem, Unreached::Timeout, "{}", r.message);
        assert!(r.message.contains("0,3 saniyede"), "{}", r.message);
        assert!(started.elapsed() < Duration::from_secs(3));
        drop(silent);
    }

    #[test]
    fn each_connection_problem_is_one_state() {
        use probe::Problem as P;
        let of = |problem| {
            unreached(probe::Diagnosis {
                problem,
                message: String::new(),
            })
            .problem
        };
        assert_eq!(of(P::Host), Unreached::Offline);
        assert_eq!(of(P::Refused), Unreached::Offline);
        assert_eq!(of(P::Timeout), Unreached::Timeout);
        assert_eq!(of(P::PasswordNeeded), Unreached::Denied);
        assert_eq!(of(P::Password), Unreached::Denied);
        assert_eq!(of(P::Access), Unreached::Denied);
        assert_eq!(of(P::Database), Unreached::Missing);
        assert_eq!(of(P::Tls), Unreached::Failed);
        assert_eq!(of(P::Certificate), Unreached::Failed);
        assert_eq!(of(P::Other), Unreached::Failed);
        assert_eq!(seconds(Duration::from_secs(15)), "15");
        assert_eq!(seconds(Duration::from_millis(300)), "0,3");
        assert_eq!(seconds(Duration::from_millis(2500)), "2,5");
    }

    #[test]
    fn geometry_and_geography_columns_read_their_type_and_system() {
        assert_eq!(
            geometry_decl("geometry(MultiPolygon,5256)"),
            Some(("MULTIPOLYGON".into(), Some(5256), false))
        );
        assert_eq!(
            geometry_decl("geometry"),
            Some(("GEOMETRY".into(), None, false))
        );
        assert_eq!(
            geometry_decl("geometry(PointZ)"),
            Some(("POINTZ".into(), None, false))
        );
        assert_eq!(
            geometry_decl("geography(Point,4326)"),
            Some(("POINT".into(), Some(4326), true))
        );
        assert_eq!(
            geometry_decl("geography(LineString)"),
            Some(("LINESTRING".into(), Some(4326), true))
        );
        assert_eq!(
            geometry_decl("geography"),
            Some(("GEOMETRY".into(), Some(4326), true))
        );
        assert_eq!(
            geometry_decl("geography(Polygon,4258)"),
            Some(("POLYGON".into(), Some(4258), true))
        );
        assert_eq!(geometry_decl("text"), None);
    }

    #[test]
    fn types_read_as_kinds_and_new_columns_get_types() {
        assert_eq!(kind_of("integer"), ColumnKind::Integer);
        assert_eq!(kind_of("character varying(40)"), ColumnKind::Text(Some(40)));
        assert_eq!(
            kind_of("numeric(12,2)"),
            ColumnKind::Other("numeric(12,2)".into())
        );
        assert_eq!(kind_of("double precision"), ColumnKind::Real);
        let c = gpkg::Column {
            name: "durum".into(),
            decl: String::new(),
            kind: ColumnKind::Text(None),
            not_null: false,
            default: None,
        };
        assert_eq!(pg_type(&c), "text");
        assert_eq!(qualified("kadastro.parsel").0, "\"kadastro\".\"parsel\"");
        assert_eq!(qualified("parsel").1, "public");
    }
}
