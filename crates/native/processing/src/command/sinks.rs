//! A run's results written to their sinks: files, databases and tables (command.rs re-exports it).

use super::*;

/// Whether the system lets the sink's file be written (docs/adr/8057 §120), asked before the write: its folder takes a
/// file, and a file that is there takes a write. Said in words: a folder without the right to write came back as the
/// database library's “unable to open database file”, a read-only file as “attempt to write a readonly database”.
pub(super) fn write_right(path: &Path, there: bool) -> Result<(), String> {
    use std::io::ErrorKind;
    let folder = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let probe = passing_file(path);
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
    {
        Ok(file) => {
            drop(file);
            let _ = std::fs::remove_file(&probe);
        }
        Err(e) if e.kind() == ErrorKind::PermissionDenied => {
            return Err(format!(
                "{} klasörüne yazma izni yok; başka bir klasör seçin",
                folder.display()
            ));
        }
        Err(e) => {
            return Err(format!(
                "{} klasörüne yazılamıyor: {}",
                folder.display(),
                io_words(&e)
            ));
        }
    }
    if there && let Err(e) = std::fs::OpenOptions::new().write(true).open(path) {
        return Err(if e.kind() == ErrorKind::PermissionDenied {
            "dosya salt okunur ya da ona yazma izni yok".to_owned()
        } else {
            format!("dosya yazmaya açılamadı: {}", io_words(&e))
        });
    }
    Ok(())
}

/// A system error in words where it has some.
pub(super) fn io_words(e: &std::io::Error) -> String {
    use std::io::ErrorKind;
    match e.kind() {
        ErrorKind::ReadOnlyFilesystem => "sürücü salt okunur".to_owned(),
        ErrorKind::StorageFull => "diskte yer yok".to_owned(),
        _ => e.to_string(),
    }
}

/// The passing file a write is made in beside the target.
pub(super) fn passing_file(path: &Path) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    path.with_extension(format!(
        "gpkg.kentos-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

/// The objects a run made on `copy` written to the sink's GeoPackage, each layer they are on a table; the other
/// objects of the copy are left out first (docs/adr/0508 §4, 0549).
///
/// - A new file is made beside the target under a passing name and, with `write`, put in its place in one step.
/// - Into a file that is there (`addTables`, `replaceTables`) the tables go in one SQLite transaction on the file
///   itself: nothing of it is there until it commits, and a refusal, a failure or a stop rolls it back. A plan does
///   the same on a passing copy of the file, and removes the copy.
/// - The rows go in batches of [`BATCH_ROWS`]; `flow` is asked before each.
pub(crate) fn write_sink(
    copy: &mut Document,
    added: &[Slot],
    texts: &[TextTable],
    target: &Target,
    write: bool,
    lineage: &Lineage<'_>,
    flow: &dyn BatchFlow,
) -> Result<Sunk, Box<CommandError>> {
    let at = Some("sink.path".to_owned());
    let keep: HashSet<Slot> = added.iter().copied().collect();
    let others: Vec<Slot> = copy
        .entities()
        .map(|e| Slot(e.base().id))
        .filter(|s| !keep.contains(s))
        .collect();
    copy.remove(&others);
    let mut layers: Vec<String> = Vec::new();
    for s in added {
        if let Some(e) = copy.get(*s)
            && !layers.contains(&e.base().layer_id)
        {
            layers.push(e.base().layer_id.clone());
        }
    }
    if layers.is_empty() && texts.is_empty() {
        return Err(refused(
            codes::NOTHING_TO_EXPORT,
            "Araç yeni nesne yapmadı; dosyaya yazılacak sonuç yok (değiştiren ya da seçen araçların sonucu çizimdedir; \
             aracın tablo çıktısını yazmak için sink.tables verin)."
                .into(),
            at,
        ));
    }
    if let Some((address, schema)) = &target.database {
        return write_database(
            copy, &layers, texts, target, address, schema, write, lineage, flow,
        );
    }
    let path = &target.path;
    let fresh = target.mode == SinkMode::New;
    // Where the tables are written: a new file in a passing one, a file that is there in itself (a plan: in a copy).
    let (work, in_place) = if fresh || !write {
        (passing_file(path), false)
    } else {
        (path.clone(), true)
    };
    let said = Said {
        head: "GeoPackage yazılamadı",
        shown: path.display().to_string(),
        work: work.display().to_string(),
        ending: if in_place || path.exists() {
            "Eski dosya olduğu gibi kaldı."
        } else {
            "Dosya yazılmadı."
        },
    };
    if let Err(why) = write_right(path, !fresh) {
        return Err(refused(
            codes::FILE_UNWRITABLE,
            format!("“{}” yazılamadı: {why}. {}", path.display(), said.ending),
            at,
        ));
    }
    if !in_place {
        let _ = std::fs::remove_file(&work);
    }
    if !fresh && !write {
        std::fs::copy(path, &work).map_err(|e| said.unwritable(e))?;
    }
    let outcome = write_tables(
        copy,
        &layers,
        texts,
        &work,
        target.mode,
        lineage,
        flow,
        &said,
    );
    let finished = match outcome {
        Ok(f) => f,
        Err(e) => {
            if !in_place {
                let _ = std::fs::remove_file(&work);
            }
            return match e {
                Stop::Cancelled => Ok(Sunk::Cancelled),
                Stop::Refused(why) => Err(why),
            };
        }
    };
    if finished.written.tables.is_empty() {
        if !in_place {
            let _ = std::fs::remove_file(&work);
        }
        // Nothing was committed (the transaction found nothing to write), so the file is as it was.
        return Err(refused(
            codes::NOTHING_TO_EXPORT,
            "Aracın yaptığı nesnelerin GeoPackage'da geometrisi yok (yazı, ölçü, blok, tarama); dosyaya yazılacak sonuç yok."
                .into(),
            at,
        ));
    }
    let measured = std::fs::File::open(&work)
        .and_then(|f| kentos_commands::encoding::sha256_reader_hex(std::io::BufReader::new(f)));
    let (bytes, sha256) = match measured {
        Ok(m) => m,
        Err(e) => {
            if !in_place {
                let _ = std::fs::remove_file(&work);
            }
            return Err(said.unwritable(e));
        }
    };
    if fresh && write {
        if let Err(e) = std::fs::rename(&work, path) {
            let _ = std::fs::remove_file(&work);
            return Err(said.unwritable(e));
        }
    } else if !in_place {
        let _ = std::fs::remove_file(&work);
    }
    let answer = sink_answer(
        finished.written,
        target.mode,
        finished.untouched,
        kentos_geopackage::UIDS_EXTENSION,
        path.display().to_string(),
        bytes,
        sha256,
    );
    Ok(Sunk::Done(Box::new(answer)))
}

/// The objects a run made written to a PostGIS database (docs/adr/0592 §2). The tables are made first in a passing
/// GeoPackage by the writer a file's sink uses (their shape, columns, Z and M, the losses are the same), then read back
/// and made in the database in one transaction ([`TableProvider::create_tables`]): each a new table under the schema,
/// its key the rows' fid, their lasting ids in the schema's `kentos_uids`, the lineage its comment. A table of the same
/// name is refused, or with `replaceTables` (or `overwrite`) taken out and made again. A plan writes the passing file
/// and asks the database which names it has; nothing is written there.
///
/// [`TableProvider::create_tables`]: kentos_native_application::provider::TableProvider::create_tables
#[allow(clippy::too_many_arguments)]
pub(super) fn write_database(
    copy: &Document,
    layers: &[String],
    texts: &[TextTable],
    target: &Target,
    address: &str,
    schema: &str,
    write: bool,
    lineage: &Lineage<'_>,
    flow: &dyn BatchFlow,
) -> Result<Sunk, Box<CommandError>> {
    use kentos_native_application::provider::{self, NewTable, ProviderError, TableClash};
    let at = Some("sink.path".to_owned());
    let Some(db) = provider::postgis() else {
        return Err(refused(
            codes::SOURCE_UNREACHABLE,
            "Bu ortamda PostGIS sağlayıcısı yok; sonuç bir GeoPackage'a yazılabilir.".into(),
            at,
        ));
    };
    let work = passing_file(&std::env::temp_dir().join("kentos-sink.gpkg"));
    let _ = std::fs::remove_file(&work);
    // The passing file is where the tables are made, not the user's: said as it is.
    let said = Said {
        head: "Sonucun tabloları hazırlanamadı",
        shown: work.display().to_string(),
        work: work.display().to_string(),
        ending: "Veritabanına dokunulmadı.",
    };
    let finished = match write_tables(
        copy,
        layers,
        texts,
        &work,
        SinkMode::New,
        lineage,
        flow,
        &said,
    ) {
        Ok(f) => f,
        Err(e) => {
            let _ = std::fs::remove_file(&work);
            return match e {
                Stop::Cancelled => Ok(Sunk::Cancelled),
                Stop::Refused(why) => Err(why),
            };
        }
    };
    let mut written = finished.written;
    if written.tables.is_empty() {
        let _ = std::fs::remove_file(&work);
        return Err(refused(
            codes::NOTHING_TO_EXPORT,
            "Aracın yaptığı nesnelerin veritabanında geometrisi yok (yazı, ölçü, blok, tarama); yazılacak sonuç yok."
                .into(),
            at,
        ));
    }
    let made = utc_now();
    let read = (|| -> Result<Vec<NewTable>, String> {
        let gp = kentos_geopackage::GeoPackage::open(&work, false).map_err(|e| e.0)?;
        let all = gp.layers().map_err(|e| e.0)?;
        let mut out = Vec::with_capacity(written.tables.len());
        for t in &written.tables {
            let layer = all
                .iter()
                .find(|l| l.name == t.table)
                .ok_or_else(|| format!("“{}” tablosu geçici dosyada bulunamadı", t.table))?;
            let srid = match layer.srs_id {
                Some(id) if id > 0 => gp
                    .srs(id)
                    .map_err(|e| e.0)?
                    .filter(|s| s.organization.eq_ignore_ascii_case("EPSG"))
                    .and_then(|s| u32::try_from(s.organization_id).ok()),
                _ => None,
            };
            let rows = gp
                .rows(layer, &kentos_geopackage::Query::default())
                .map_err(|e| e.0)?
                .into_iter()
                .map(|r| {
                    Ok(kentos_geopackage::NewRow {
                        fid: Some(r.fid),
                        geometry: r.geometry.transpose().map_err(|e| e.to_string())?,
                        values: r.values,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            let mut uids: Vec<(i64, Uuid)> = gp
                .uids(&layer.name)
                .map_err(|e| e.0)?
                .into_iter()
                .filter_map(|(pk, u)| Uuid::parse_str(&u).ok().map(|u| (pk, u)))
                .collect();
            uids.sort_unstable_by_key(|(pk, _)| *pk);
            out.push(NewTable {
                name: format!("{schema}.{}", layer.name),
                layer: layer.clone(),
                srid,
                rows,
                uids,
                comment: lineage.document(
                    &format!("{schema}.{}", t.table),
                    t.layer.as_deref(),
                    t.output.as_deref(),
                    &made,
                ),
            });
        }
        let _ = gp.close();
        Ok(out)
    })();
    let _ = std::fs::remove_file(&work);
    let tables = read.map_err(|why| {
        refused(
            codes::FILE_UNWRITABLE,
            format!("Sonucun tabloları hazırlanamadı: {why}. Veritabanına dokunulmadı."),
            at.clone(),
        )
    })?;
    let clash = if target.mode == SinkMode::ReplaceTables || target.overwrite {
        TableClash::Replace
    } else {
        TableClash::Refuse
    };
    let taken = |name: &str| {
        refused(
            codes::TABLE_EXISTS,
            format!(
                "“{name}” tablosu veritabanında var; yenisiyle değiştirmek için sink.mode: replaceTables verin ya da \
                 başka bir şemaya (sink.schema) yazın. Veritabanına dokunulmadı."
            ),
            at.clone(),
        )
    };
    let failed = |e: ProviderError| match e {
        ProviderError::Exists(name) => taken(&name),
        ProviderError::Unreachable(why) => refused(
            codes::SOURCE_UNREACHABLE,
            format!("{address} veritabanına ulaşılamadı: {why}. Veritabanına dokunulmadı."),
            at.clone(),
        ),
        other => refused(
            codes::FILE_UNWRITABLE,
            format!(
                "Veritabanına yazılamadı: {}. Hiçbir tablo yazılmadı.",
                provider_words(&other)
            ),
            at.clone(),
        ),
    };
    let (replaced, batches) = if write {
        let mut go = |done: u64, total: u64| {
            flow.progress(done, total);
            !flow.stopped()
        };
        match db.create_tables(address, &tables, clash, BATCH_ROWS, &mut go) {
            Ok(Some(done)) => done,
            Ok(None) => return Ok(Sunk::Cancelled),
            Err((_, e)) => return Err(failed(e)),
        }
    } else {
        // The plan: which names the database has, and how many batches the rows would go in.
        let there: HashSet<String> = db
            .tables(address)
            .map_err(failed)?
            .into_iter()
            .map(|t| t.name)
            .collect();
        let mut replaced = Vec::with_capacity(tables.len());
        for t in &tables {
            let is = there.contains(&t.name);
            if is && clash == TableClash::Refuse {
                return Err(taken(&t.name));
            }
            replaced.push(is);
        }
        let batches = tables
            .iter()
            .map(|t| t.rows.len().div_ceil(BATCH_ROWS) as u32)
            .sum();
        (replaced, batches)
    };
    for (t, r) in written.tables.iter_mut().zip(replaced) {
        t.table = format!("{schema}.{}", t.table);
        t.replaced = r;
    }
    written.batches = batches;
    let answer = sink_answer(
        written,
        target.mode,
        Vec::new(),
        "kentos_uids",
        address.to_owned(),
        0,
        String::new(),
    );
    Ok(Sunk::Done(Box::new(answer)))
}

/// A provider's error in words.
pub(super) fn provider_words(e: &kentos_native_application::provider::ProviderError) -> String {
    use kentos_native_application::provider::ProviderError as E;
    match e {
        E::Unreachable(w)
        | E::Refused(w)
        | E::Unreadable(w)
        | E::NoKey(w)
        | E::NoTable(w)
        | E::Exists(w) => w.clone(),
        E::Changed => "kaynak değişti".into(),
        E::RowsChanged(k) | E::RowsDenied(k) => format!("{} satır", k.len()),
        E::KeyRepeats(c, v) => format!("{c} anahtarında {v} yineleniyor"),
        E::Constraint { name, detail, .. } => match name {
            Some(n) => format!("“{n}” kısıtı reddetti: {detail}"),
            None => format!("bir kısıt reddetti: {detail}"),
        },
    }
}

/// What a sink's answer says of the tables written: the file or database, its tables, the losses.
pub(super) fn sink_answer(
    written: kentos_native_application::geopackage::Written,
    mode: SinkMode,
    untouched: Vec<String>,
    ids: &str,
    path: String,
    bytes: u64,
    sha256: String,
) -> (GpkgExported, SinkReport, Vec<CommandWarning>) {
    let mut warnings = Vec::new();
    let mut said: Vec<String> = Vec::new();
    if !written.left.is_empty() {
        let parts: Vec<String> = written
            .left
            .iter()
            .map(|(k, n)| format!("{n} {k}"))
            .collect();
        said.push(format!(
            "GeoPackage'da karşılığı olmayan nesneler yazılmadı: {}.",
            parts.join(", ")
        ));
    }
    if written.approximated > 0 {
        said.push(format!(
            "{} eğri (elips, eğri, NURBS) 0,1 mm'lik kirişlerle yazıldı.",
            written.approximated
        ));
    }
    for (table, from, to) in &written.renamed {
        said.push(format!(
            "“{table}” tablosunda “{from}” özniteliği “{to}” sütununa yazıldı: aynı adda (büyük küçük harf ayrı) bir sütun vardı."
        ));
    }
    if !said.is_empty() {
        warnings.push(CommandWarning {
            code: codes::EXPORT_LOSSES.into(),
            message: said.join(" "),
            path: Some("sink".into()),
        });
    }
    let dimension = |flag: u8| match flag {
        0 => SinkDimension::None,
        1 => SinkDimension::All,
        _ => SinkDimension::Some,
    };
    let report = SinkReport {
        mode,
        tables: written
            .tables
            .iter()
            .map(|t| SinkTable {
                table: t.table.clone(),
                layer: t.layer.clone(),
                output: t.output.clone(),
                rows: t.rows,
                geometry: t.geometry.clone(),
                z: dimension(t.z),
                m: dimension(t.m),
                replaced: t.replaced,
                columns: t
                    .columns
                    .iter()
                    .map(|(a, c)| SinkColumn {
                        attribute: a.clone(),
                        column: c.clone(),
                    })
                    .collect(),
            })
            .collect(),
        untouched,
        batches: written.batches,
        batch_rows: BATCH_ROWS as u32,
        ids: ids.to_owned(),
    };
    let exported = GpkgExported {
        path,
        bytes,
        sha256,
        tables: written
            .tables
            .into_iter()
            .map(|t| GpkgTableExported {
                table: t.table,
                layer: t.layer.or(t.output).unwrap_or_default(),
                rows: t.rows,
                geometry: t.geometry,
                indexes: t.indexes,
                // The sink's own report says each table written again (`sinkReport`); the export's fields are the
                // export's (docs/adr/9191).
                replaced: false,
                appended: false,
                already: 0,
            })
            .collect(),
        left: written.left,
        approximated: written.approximated,
        relations: Vec::new(),
        styles: 0,
        kept: Vec::new(),
    };
    (exported, report, warnings)
}

/// Why the tables were not written.
pub(super) enum Stop {
    Cancelled,
    Refused(Box<CommandError>),
}

/// What a committed write holds.
pub(super) struct Finished {
    pub(super) written: kentos_native_application::geopackage::Written,
    /// The tables the file had before that the write left alone.
    pub(super) untouched: Vec<String>,
}

/// The tables written in `work` in one transaction: committed when every batch is in, rolled back (the session
/// dropped) when anything stops it. Its refusals name the file as `said` does.
#[allow(clippy::too_many_arguments)]
pub(super) fn write_tables(
    copy: &Document,
    layers: &[String],
    texts: &[TextTable],
    work: &Path,
    mode: SinkMode,
    lineage: &Lineage<'_>,
    flow: &dyn BatchFlow,
    said: &Said,
) -> Result<Finished, Stop> {
    use kentos_native_application::geopackage::{Clash, Flow, WriteStop, write_with_tables};
    let path_text = &said.shown;
    let fresh = mode == SinkMode::New;
    let unwritable = |why: String| Stop::Refused(said.unwritable(why));
    let mut gp = if fresh {
        kentos_geopackage::GeoPackage::create(work).map_err(|e| unwritable(e.0))?
    } else {
        kentos_geopackage::GeoPackage::open(work, true).map_err(|e| {
            Stop::Refused(refused(
                codes::IMPORT_UNREADABLE,
                format!(
                    "{path_text} GeoPackage olarak açılamadı: {}. Dosyaya dokunulmadı.",
                    e.0.replace(&said.work, path_text)
                ),
                Some("sink.path".to_owned()),
            ))
        })?
    };
    let before: Vec<String> = if fresh {
        Vec::new()
    } else {
        gp.layers()
            .map_err(|e| unwritable(e.0))?
            .into_iter()
            .map(|l| l.name)
            .collect()
    };
    let session = gp.session().map_err(|e| unwritable(e.0))?;
    let stopped = || flow.stopped();
    let progress = |done: u64, total: u64| flow.progress(done, total);
    let clash = match mode {
        SinkMode::New => None,
        SinkMode::AddTables => Some(Clash::Refuse),
        SinkMode::ReplaceTables => Some(Clash::Replace),
    };
    let written = write_with_tables(
        copy,
        layers,
        texts,
        &session,
        clash,
        BATCH_ROWS,
        &Flow {
            stopped: &stopped,
            progress: &progress,
        },
    )
    .map_err(|stop| match stop {
        WriteStop::Cancelled => Stop::Cancelled,
        WriteStop::Taken { table, replaceable } => Stop::Refused(refused(
            if replaceable {
                codes::TABLE_EXISTS
            } else {
                codes::TABLE_NOT_REPLACEABLE
            },
            if replaceable {
                format!(
                    "“{table}” tablosu {path_text} dosyasında var (tablonun adı katmanın ya da aracın tablo çıktısının adıdır); üzerine yazmak için sink.mode: replaceTables verin ya da başka bir dosyaya yazın. Dosyaya dokunulmadı."
                )
            } else {
                format!(
                    "“{table}” adı {path_text} dosyasında bir nesne ya da öznitelik tablosu değil (başka bir tür tablo ya da bir eklentinin tablosu); aynı adlı tablo değiştirilmez. Dosyaya dokunulmadı."
                )
            },
            Some("sink.path".to_owned()),
        )),
        WriteStop::Srs(why) => Stop::Refused(refused(codes::CRS_MISMATCH, why, Some("sink.path".to_owned()))),
        // Rows added to a table of the file's (docs/adr/9191): a sink never asks it.
        WriteStop::Unfit { code, message } => Stop::Refused(refused(code, message, Some("sink.path".to_owned()))),
        WriteStop::Failed(why) => unwritable(why),
    })?;
    if written.tables.is_empty() {
        // Dropping the session rolls back what little it did (the spatial reference system).
        drop(session);
        return Ok(Finished {
            written,
            untouched: Vec::new(),
        });
    }
    // Each table says what it came from (docs/adr/0511): GeoPackage's metadata extension.
    let made = utc_now();
    for t in &written.tables {
        session
            .add_metadata(
                &t.table,
                LINEAGE_STANDARD,
                "application/json",
                &lineage.document(&t.table, t.layer.as_deref(), t.output.as_deref(), &made),
                &made,
            )
            .map_err(|e| unwritable(e.0))?;
    }
    if flow.stopped() {
        return Err(Stop::Cancelled);
    }
    session.commit().map_err(|e| unwritable(e.0))?;
    gp.close().map_err(|e| unwritable(e.0))?;
    let replaced: Vec<String> = written
        .tables
        .iter()
        .filter(|t| t.replaced)
        .map(|t| t.table.to_ascii_lowercase())
        .collect();
    let untouched = before
        .into_iter()
        .filter(|n| !replaced.contains(&n.to_ascii_lowercase()))
        .collect();
    Ok(Finished { written, untouched })
}
