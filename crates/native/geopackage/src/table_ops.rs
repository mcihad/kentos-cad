//! Tables listed, dropped, appended and finished, their extents, metadata and systems (lib.rs re-exports it).

use super::*;

/// The tables of `gpkg_contents` on `conn`, in its order, with their columns: [`GeoPackage::layers`], inside a
/// transaction too.
pub fn layers_in(conn: &Connection) -> Result<Vec<Layer>> {
    let mut st = conn.prepare(
        "SELECT table_name, data_type, identifier, description, min_x, min_y, max_x, max_y, srs_id
         FROM gpkg_contents ORDER BY rowid",
    )?;
    let base: Vec<_> = st
        .query_map([], |r| {
            let b: [Option<f64>; 4] = [r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?];
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<String>>(3)?,
                match b {
                    [Some(a), Some(b), Some(c), Some(d)] => Some([a, b, c, d]),
                    _ => None,
                },
                r.get::<_, Option<i32>>(8)?,
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut out = Vec::with_capacity(base.len());
    for (name, data_type, identifier, description, bounds, srs_id) in base {
        let geometry = conn
            .query_row(
                "SELECT column_name, geometry_type_name, z, m FROM gpkg_geometry_columns WHERE table_name = ?1",
                [&name],
                |r| {
                    Ok(GeometryColumn {
                        name: r.get(0)?,
                        type_name: r.get(1)?,
                        z: r.get(2)?,
                        m: r.get(3)?,
                    })
                },
            )
            .ok();
        let mut fid = String::new();
        let mut columns = Vec::new();
        // `table_xinfo` says generated columns too (`hidden` 2 virtual, 3 stored; 1 a virtual table's hidden
        // column, left out); their expression is in the table's text (docs/adr/0754 §1).
        let mut info = conn.prepare(&format!("PRAGMA table_xinfo({})", quote(&name)))?;
        let cols: Vec<(String, String, bool, Option<String>, i64, i64)> = info
            .query_map([], |r| {
                Ok((
                    r.get(1)?,
                    r.get(2)?,
                    r.get::<_, i64>(3)? != 0,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                ))
            })?
            .collect::<rusqlite::Result<_>>()?;
        let create: Option<String> = if cols.iter().any(|c| matches!(c.5, 2 | 3)) {
            conn.query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [&name],
                |r| r.get(0),
            )
            .ok()
        } else {
            None
        };
        for (col, decl, not_null, default, pk, hidden) in cols {
            let default = match hidden {
                0 => default,
                2 | 3 => Some(made::generated_clause(
                    create
                        .as_deref()
                        .and_then(|c| made::generation_of(c, &col))
                        .as_deref(),
                    hidden == 3,
                )),
                _ => continue,
            };
            if pk == 1 && fid.is_empty() && ColumnKind::read(&decl) == ColumnKind::Integer {
                fid = col;
            } else if geometry
                .as_ref()
                .is_some_and(|g| g.name.eq_ignore_ascii_case(&col))
            {
            } else {
                columns.push(Column {
                    name: col,
                    kind: ColumnKind::read(&decl),
                    decl,
                    not_null,
                    default,
                });
            }
        }
        if fid.is_empty() {
            fid = "rowid".into();
        }
        let indexed = match &geometry {
            Some(g) => has_index_in(conn, &name, &g.name)?,
            None => false,
        };
        out.push(Layer {
            name,
            data_type: DataType::read(&data_type),
            identifier,
            description,
            bounds,
            srs_id,
            geometry,
            fid,
            columns,
            indexed,
        });
    }
    Ok(out)
}

pub(super) fn has_index_in(conn: &Connection, table: &str, column: &str) -> Result<bool> {
    let n: i64 = conn.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
        [format!("rtree_{table}_{column}")],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

/// Takes a feature or attribute table out of the file, with everything of it (see [`Session::drop_table`]), inside the
/// caller's transaction.
pub fn drop_table_in(conn: &Connection, name: &str) -> Result<()> {
    let exact = registered_name_in(conn, name)?.unwrap_or_else(|| name.to_owned());
    let geometry: Option<String> = conn
        .query_row(
            "SELECT column_name FROM gpkg_geometry_columns WHERE table_name = ?1",
            [&exact],
            |r| r.get(0),
        )
        .ok();
    let has = |t: &str| -> Result<bool> {
        let n: i64 = conn.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [t],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    };
    if let Some(column) = &geometry {
        let r = format!("rtree_{exact}_{column}");
        if has(&r)? {
            conn.execute_batch(&format!("DROP TABLE {};", quote(&r)))?;
        }
        conn.execute(
            "DELETE FROM gpkg_extensions WHERE table_name = ?1 AND column_name = ?2",
            params![exact, column],
        )?;
    }
    if has("gpkg_metadata_reference")? && has("gpkg_metadata")? {
        let docs: Vec<i64> = {
            let mut st = conn
                .prepare("SELECT md_file_id FROM gpkg_metadata_reference WHERE table_name = ?1")?;
            st.query_map([&exact], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        conn.execute(
            "DELETE FROM gpkg_metadata_reference WHERE table_name = ?1",
            [&exact],
        )?;
        for id in docs {
            conn.execute(
                "DELETE FROM gpkg_metadata WHERE id = ?1
                   AND NOT EXISTS (SELECT 1 FROM gpkg_metadata_reference WHERE md_file_id = ?1 OR md_parent_id = ?1)",
                [id],
            )?;
        }
    }
    if has("kentos_uids")? {
        conn.execute("DELETE FROM kentos_uids WHERE table_name = ?1", [&exact])?;
    }
    // Its columns' shown names and rules (the schema extension, docs/adr/9191): a table written again under the name
    // has columns of its own.
    if has("gpkg_data_columns")? {
        conn.execute(
            "DELETE FROM gpkg_data_columns WHERE table_name = ?1",
            [&exact],
        )?;
    }
    if has("gpkg_ogr_contents")? {
        conn.execute(
            "DELETE FROM gpkg_ogr_contents WHERE table_name = ?1",
            [&exact],
        )?;
    }
    conn.execute(
        "DELETE FROM gpkg_extensions WHERE table_name = ?1",
        [&exact],
    )?;
    conn.execute(
        "DELETE FROM gpkg_geometry_columns WHERE table_name = ?1",
        [&exact],
    )?;
    conn.execute("DELETE FROM gpkg_contents WHERE table_name = ?1", [&exact])?;
    conn.execute_batch(&format!("DROP TABLE {};", quote(&exact)))?;
    Ok(())
}

/// The exact name `gpkg_contents` keeps a table under (the case it was written in).
pub fn registered_name_in(conn: &Connection, name: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT table_name FROM gpkg_contents WHERE table_name = ?1 COLLATE NOCASE",
            [name],
            |r| r.get(0),
        )
        .ok())
}

/// Makes an empty table inside the caller's transaction (docs/adr/9100 §5): its SQL table, its contents and geometry
/// column rows, its spatial index with its triggers; rows inserted later keep the index by those triggers.
pub fn create_table_in(conn: &Connection, def: &TableDef) -> Result<()> {
    let w = start_in(conn, def)?;
    finish_in(conn, w)
}

/// Sets a feature table's box in `gpkg_contents` to its rows' (by the spatial index when it has one), none when it has
/// no geometry; the table's time with it.
pub fn refresh_extent_in(conn: &Connection, table: &str, column: &str) -> Result<()> {
    let r = format!("rtree_{table}_{column}");
    let indexed: i64 = conn.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
        [&r],
        |x| x.get(0),
    )?;
    let sql = if indexed > 0 {
        format!(
            "SELECT min(minx), min(miny), max(maxx), max(maxy) FROM {}",
            quote(&r)
        )
    } else {
        let c = quote(column);
        format!(
            "SELECT min(ST_MinX({c})), min(ST_MinY({c})), max(ST_MaxX({c})), max(ST_MaxY({c})) FROM {}",
            quote(table)
        )
    };
    let b: [Option<f64>; 4] = conn.query_row(&sql, [], |x| {
        Ok([x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?])
    })?;
    conn.execute(
        "UPDATE gpkg_contents SET min_x = ?2, min_y = ?3, max_x = ?4, max_y = ?5,
           last_change = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE table_name = ?1",
        params![table, b[0], b[1], b[2], b[3]],
    )?;
    Ok(())
}

pub(super) fn start_in(conn: &Connection, def: &TableDef) -> Result<TableWrite> {
    if def
        .columns
        .iter()
        .any(|c| c.name.eq_ignore_ascii_case("fid"))
        || def
            .geometry
            .as_ref()
            .is_some_and(|g| g.name.eq_ignore_ascii_case("fid"))
    {
        return Err(Error(format!(
            "“{}” tablosunun bir sütunu fid adını taşıyor",
            def.name
        )));
    }
    let t = quote(&def.name);
    let mut cols = vec!["\"fid\" INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL".to_owned()];
    if let Some(g) = &def.geometry {
        cols.push(format!("{} {}", quote(&g.name), g.type_name));
    }
    for c in &def.columns {
        let decl = if c.decl.trim().is_empty() {
            c.kind.decl()
        } else {
            c.decl.clone()
        };
        let mut s = format!("{} {decl}", quote(&c.name));
        if c.not_null {
            s.push_str(" NOT NULL");
        }
        // A column another table made the value of itself (docs/adr/0754) is a plain column here: its values are
        // written, its clause is another database's.
        if let Some(d) = c
            .default
            .as_ref()
            .filter(|_| Making::of(c) == Making::Plain)
        {
            s.push_str(&format!(" DEFAULT {d}"));
        }
        cols.push(s);
    }
    conn.execute_batch(&format!("CREATE TABLE {t} ({});", cols.join(", ")))?;
    conn.execute(
        "INSERT INTO gpkg_contents (table_name, data_type, identifier, description, srs_id) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            def.name,
            def.data_type.key(),
            def.identifier.clone().unwrap_or_else(|| def.name.clone()),
            def.description.clone().unwrap_or_default(),
            def.srs_id
        ],
    )?;
    if let Some(g) = &def.geometry {
        conn.execute(
            "INSERT INTO gpkg_geometry_columns VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                def.name,
                g.name,
                g.type_name,
                def.srs_id.unwrap_or(-1),
                g.z,
                g.m
            ],
        )?;
    }
    Ok(TableWrite {
        def: def.clone(),
        fid: "fid".to_owned(),
        existing: false,
        bounds: None,
        curved: Default::default(),
        rows: 0,
    })
}

pub(super) fn append_in(
    conn: &Connection,
    w: &mut TableWrite,
    rows: &[NewRow],
    uids: Option<&[String]>,
) -> Result<Vec<i64>> {
    let def = &w.def;
    let t = quote(&def.name);
    let srs = def.srs_id.unwrap_or(-1);
    let mut names = vec![quote(&w.fid)];
    if let Some(g) = &def.geometry {
        names.push(quote(&g.name));
    }
    names.extend(def.columns.iter().map(|c| quote(&c.name)));
    let marks = vec!["?"; names.len()].join(", ");
    let mut fids = Vec::with_capacity(rows.len());
    let (mut bounds, mut curved) = (w.bounds, std::mem::take(&mut w.curved));
    {
        let mut st = conn.prepare_cached(&format!(
            "INSERT INTO {t} ({}) VALUES ({marks})",
            names.join(", ")
        ))?;
        for row in rows {
            if row.values.len() != def.columns.len() {
                return Err(Error(format!(
                    "“{}” tablosunun satırında {} değer var, {} sütun bekleniyor",
                    def.name,
                    row.values.len(),
                    def.columns.len()
                )));
            }
            let mut args = vec![row.fid.map_or(Value::Null, Value::Integer)];
            if def.geometry.is_some() {
                args.push(match &row.geometry {
                    Some(g) => {
                        curved.extend(g.curved_type());
                        if let Some(b) = g.bounds() {
                            bounds = Some(match bounds {
                                None => b,
                                Some(a) => [
                                    a[0].min(b[0]),
                                    a[1].min(b[1]),
                                    a[2].max(b[2]),
                                    a[3].max(b[3]),
                                ],
                            });
                        }
                        Value::Blob(write_blob(srs, g))
                    }
                    None => Value::Null,
                });
            }
            args.extend(row.values.iter().cloned());
            st.execute(rusqlite::params_from_iter(args.iter()))?;
            fids.push(conn.last_insert_rowid());
        }
    }
    if let Some(uids) = uids {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS kentos_uids (table_name TEXT NOT NULL, fid INTEGER NOT NULL, uid TEXT NOT NULL,
             PRIMARY KEY (table_name, fid));",
        )?;
        ensure_extensions(conn)?;
        register_uids(conn)?;
        let mut st =
            conn.prepare_cached("INSERT OR REPLACE INTO kentos_uids VALUES (?1, ?2, ?3)")?;
        for (fid, uid) in fids.iter().zip(uids) {
            st.execute(params![def.name, fid, uid])?;
        }
    }
    w.bounds = bounds;
    w.curved = curved;
    w.rows += rows.len() as u64;
    Ok(fids)
}

pub(super) fn finish_in(conn: &Connection, w: TableWrite) -> Result<()> {
    let def = &w.def;
    if let Some(b) = w.bounds {
        conn.execute(
            "UPDATE gpkg_contents SET min_x = ?2, min_y = ?3, max_x = ?4, max_y = ?5 WHERE table_name = ?1",
            params![def.name, b[0], b[1], b[2], b[3]],
        )?;
    }
    if w.existing {
        // A table rows were added to (docs/adr/9191): changed now, and GDAL's count of its rows, when the file keeps
        // one, the rows it has.
        conn.execute(
            "UPDATE gpkg_contents SET last_change = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE table_name = ?1",
            [&def.name],
        )?;
        let counted: i64 = conn.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'gpkg_ogr_contents'",
            [],
            |r| r.get(0),
        )?;
        if counted > 0 {
            conn.execute(
                &format!(
                    "UPDATE gpkg_ogr_contents SET feature_count = (SELECT count(*) FROM {}) WHERE table_name = ?1 COLLATE NOCASE",
                    quote(&def.name)
                ),
                [&def.name],
            )?;
        }
    }
    if let Some(g) = &def.geometry {
        if !w.existing {
            index(conn, &def.name, &g.name)?;
        }
        // Each non-linear type written, by its own name (GeoPackage Annex F.1): a GEOMETRY column of arcs registers
        // gpkg_geom_CIRCULARSTRING and its kin, never gpkg_geom_GEOMETRY, which no reader knows.
        if !w.curved.is_empty() {
            ensure_extensions(conn)?;
        }
        for t in &w.curved {
            conn.execute(
                "INSERT OR IGNORE INTO gpkg_extensions VALUES (?1, ?2, ?3, 'http://www.geopackage.org/spec/#extension_geometry_types', 'read-write')",
                params![def.name, g.name, format!("gpkg_geom_{t}")],
            )?;
        }
    }
    Ok(())
}

pub(super) fn add_metadata_in(
    conn: &Connection,
    table: &str,
    standard: &str,
    mime: &str,
    metadata: &str,
    timestamp: &str,
) -> Result<i64> {
    const DEFINITION: &str = "http://www.geopackage.org/spec120/#extension_metadata";
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS gpkg_metadata (
           id INTEGER CONSTRAINT m_pk PRIMARY KEY ASC NOT NULL,
           md_scope TEXT NOT NULL DEFAULT 'dataset',
           md_standard_uri TEXT NOT NULL,
           mime_type TEXT NOT NULL DEFAULT 'text/xml',
           metadata TEXT NOT NULL DEFAULT '');
         CREATE TABLE IF NOT EXISTS gpkg_metadata_reference (
           reference_scope TEXT NOT NULL,
           table_name TEXT,
           column_name TEXT,
           row_id_value INTEGER,
           timestamp DATETIME NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
           md_file_id INTEGER NOT NULL,
           md_parent_id INTEGER,
           CONSTRAINT crmr_mfi_fk FOREIGN KEY (md_file_id) REFERENCES gpkg_metadata(id),
           CONSTRAINT crmr_mpi_fk FOREIGN KEY (md_parent_id) REFERENCES gpkg_metadata(id));",
    )?;
    for t in ["gpkg_metadata", "gpkg_metadata_reference"] {
        ensure_extensions(conn)?;
        conn.execute(
            "INSERT OR IGNORE INTO gpkg_extensions VALUES (?1, NULL, 'gpkg_metadata', ?2, 'read-write')",
            params![t, DEFINITION],
        )?;
    }
    conn.execute(
        "INSERT INTO gpkg_metadata (md_scope, md_standard_uri, mime_type, metadata) VALUES ('dataset', ?1, ?2, ?3)",
        params![standard, mime, metadata],
    )?;
    let id = conn.last_insert_rowid();
    conn.execute(
        "INSERT INTO gpkg_metadata_reference (reference_scope, table_name, timestamp, md_file_id) VALUES ('table', ?1, ?2, ?3)",
        params![table, timestamp, id],
    )?;
    Ok(id)
}

pub(super) fn read_srs(conn: &Connection, id: i32) -> Result<Option<Srs>> {
    let r = conn.query_row(
        "SELECT srs_name, srs_id, organization, organization_coordsys_id, definition, description
         FROM gpkg_spatial_ref_sys WHERE srs_id = ?1",
        [id],
        |r| {
            Ok(Srs {
                name: r.get(0)?,
                id: r.get(1)?,
                organization: r.get(2)?,
                organization_id: r.get(3)?,
                definition: r.get(4)?,
                description: r.get(5)?,
            })
        },
    );
    match r {
        Ok(s) => Ok(Some(s)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub(super) fn insert_srs(conn: &Connection, s: &Srs) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO gpkg_spatial_ref_sys VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            s.name,
            s.id,
            s.organization,
            s.organization_id,
            s.definition,
            s.description
        ],
    )?;
    Ok(())
}
