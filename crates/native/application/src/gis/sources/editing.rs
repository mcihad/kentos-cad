//! The `cad.sources.edit` command: a data layer's edits written back to its source (mod.rs re-exports it).

use super::*;

pub(super) fn next_id(doc: &Document) -> String {
    let taken: HashSet<&str> = doc
        .settings()
        .sources
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    (1..)
        .map(|n| format!("kaynak-{n}"))
        .find(|id| !taken.contains(id.as_str()))
        .unwrap_or_default()
}

pub(super) fn existing_layer(doc: &Document, id: &str, at: &str) -> Result<(), Stop> {
    match doc.layers().get(id) {
        None => Err(refuse(
            codes::LAYER_NOT_FOUND,
            format!("“{id}” kimlikli katman çizimde yok; var olan bir katmanın kimliğini verin."),
            at,
        )),
        Some(node) if node.kind != LayerNodeType::Layer => Err(refuse(
            codes::NOT_A_LAYER,
            format!("“{}” bir grup; yalnız katman bağlanır.", node.name),
            at,
        )),
        Some(node) if doc.layers().is_locked(id) => Err(refuse(
            codes::LAYER_LOCKED,
            format!(
                "“{}” katmanı kilitli; kilidi Katmanlar panelinden açın.",
                node.name
            ),
            at,
        )),
        Some(_) => Ok(()),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn link_table(
    doc: &mut Document,
    path: &str,
    table: &str,
    layer: Option<&str>,
    reproject: bool,
    extent: Option<[f64; 4]>,
    key: Option<&str>,
    steps: Steps<'_>,
) -> Result<(SourcesEdited, Vec<CommandWarning>), Stop> {
    let at = origin(path, "edit.path")?;
    if let Some(k) = key
        && let Some(why) = kentos_commands::key_problem(k)
    {
        return Err(refuse(
            codes::INVALID_KEY,
            format!("Anahtar alanı {why}."),
            "edit.key",
        ));
    }
    if let Some(e) = &extent {
        let why = kentos_commands::extent_problem(e).map(|w| format!("Alan sınırının {w}."));
        let why = why.or_else(|| {
            layer.map(|_| {
                "Var olan katmana bağlamada alan sınırı olmaz: katman tablonun bütün nesnelerini taşır. Yeni katmana bağlayın (layer vermeden).".to_owned()
            })
        });
        if let Some(why) = why {
            return Err(refuse(codes::INVALID_EXTENT, why, "edit.extent"));
        }
    }
    if doc.settings().sources.len() >= MAX_SOURCES {
        return Err(refuse(
            codes::TOO_MANY_SOURCES,
            format!("Projede {MAX_SOURCES} bağlı katman var; birini çözmeden yenisi bağlanamaz."),
            "edit",
        ));
    }
    if let Some(s) = doc
        .settings()
        .sources
        .iter()
        .find(|s| s.path == path && s.table == table)
    {
        return Err(refuse(
            codes::SOURCE_BOUND,
            format!(
                "“{table}” tablosu zaten “{}” katmanına bağlı ({}).",
                s.layer, s.id
            ),
            "edit.table",
        ));
    }
    // A derivative of a drawing is never bound back (docs/adr/0530 §4): its chords would stand for the drawing's arcs.
    if let Origin::File(p) = at
        && let Some(rec) = crate::gis_derive::derived_table(p, table)
    {
        return Err(refuse(
            codes::DERIVED_DATASET,
            derived_message(table, &rec),
            "edit.table",
        ));
    }
    // A database table bound by an area reads only the area's rows (docs/adr/0582 §1): its shape first, for the
    // area in its system.
    let db_area = match at {
        Origin::Database(address) if extent.is_some() => {
            database_area(doc, address, table, extent)?
        }
        _ => None,
    };
    // Onto a new layer from a file the import reads the rows; the table's own rows are read only to compare a layer.
    steps.at(0)?;
    let mut stored = match at {
        Origin::File(p) if layer.is_none() => {
            refused_load(p, table, "edit.table", load_meta(p, table))?
        }
        Origin::Database(address) => load_database_in(
            address,
            table,
            At {
                address: "edit.path",
                table: "edit.table",
            },
            db_area,
            steps,
        )?,
        Origin::File(_) => load_at(
            at,
            table,
            At {
                address: "edit.path",
                table: "edit.table",
            },
            db_area,
        )?,
    };
    let project = doc.settings().srid;
    if let Some(s) = stored.srid.filter(|&s| s != project && !reproject) {
        return Err(refuse(
            codes::CRS_MISMATCH,
            format!(
                "“{table}” tablosu EPSG:{s} sisteminde, proje EPSG:{project}. Katmanın nesneleri projenin sisteminde, tablonunkiler kendi sisteminde tutulsun diye reproject verin ya da projeyi EPSG:{s}'de açın."
            ),
            "edit.reproject",
        ));
    }
    let mover = mover_for(doc, stored.srid).map_err(|why| {
        refuse(
            codes::CRS_MISMATCH,
            format!("“{table}” bağlanamaz: {why}."),
            "edit.reproject",
        )
    })?;
    if extent.is_some() && stored.layer.geometry.is_none() {
        return Err(refuse(
            codes::INVALID_EXTENT,
            format!("“{table}” tablosunun geometrisi yok; alan sınırı geometrili tabloda olur."),
            "edit.extent",
        ));
    }
    let area = table_area(extent, mover.as_ref()).map_err(|()| {
        refuse(
            codes::INVALID_EXTENT,
            format!("Alan sınırı “{table}” tablosunun sistemine çevrilemiyor."),
            "edit.extent",
        )
    })?;
    stored.reachable(mover.as_ref());
    // A key names the rows the layer will hold: the table's own, or the layer given's objects.
    if let Some(k) = key
        && layer.is_none()
    {
        // The import reads a file's rows later; a key is checked against them now, before anything is written.
        let rows = match at {
            Origin::File(p) => {
                let mut all = refused_load(p, table, "edit.table", load(p, table, area))?;
                all.reachable(mover.as_ref());
                all.in_project(mover.as_ref())
            }
            Origin::Database(_) => stored.in_project(mover.as_ref()),
        };
        key_check(k, rows.iter().map(|(u, e)| (*u, e)), "edit.key")?;
    }
    let mut warnings = Vec::new();
    // A GeoPackage on a network share (docs/adr/0627 §8): SQLite's locks do not hold there; said, not refused.
    if let Origin::File(p) = at
        && let Some(kind) = crate::file_place::network_share(p)
    {
        warnings.push(CommandWarning {
            code: codes::NETWORK_SHARE.into(),
            message: format!(
                "{} bir ağ paylaşımında ({kind}). SQLite'ın kilitleri ağ dosya sistemlerinde güvenilir değildir: dosyaya aynı anda tek kişi yazmalı; birlikte düzenleme için KentOS sunucusunu ya da PostGIS'i kullanın.",
                p.display()
            ),
            path: Some("edit.path".into()),
        });
    }
    // The table's CHECK and unique constraints come with the link (docs/adr/0755 §1).
    let held = match at {
        Origin::Database(_) => constraints::of_database(path, table),
        Origin::File(p) => constraints::of_file(p, &stored.layer, &stored.fields),
    };
    if let Err(why) = &held {
        warnings.push(constraints::unread(table, why, "edit.table"));
    }
    let provider::TableConstraints {
        checks: table_checks,
        uniques: table_uniques,
    } = held.unwrap_or_default();
    let dialect = kentos_forms::Dialect::of(at.kind());
    steps.at(2)?;
    let (layer, objects, layers) = match layer {
        Some(id) => {
            existing_layer(doc, id, "edit.layer")?;
            if let Some(s) = doc.settings().sources.iter().find(|s| s.layer == id) {
                return Err(refuse(
                    codes::SOURCE_BOUND,
                    format!(
                        "“{id}” katmanı zaten “{}” tablosuna bağlı ({}).",
                        s.table, s.id
                    ),
                    "edit.layer",
                ));
            }
            let d = diff(doc, id, &stored, mover.as_ref());
            if !d.is_empty() || d.mismatch.is_some() {
                return Err(refuse(
                    codes::SOURCE_DIFFERS,
                    format!(
                        "“{id}” katmanı “{table}” tablosunun nesnelerini taşımıyor: tabloda olmayan {}, farklı {}, katmanda olmayan {} nesne. Tabloyu yeni bir katmana bağlayın (layer vermeden).",
                        d.insert.len(),
                        d.update.len(),
                        d.delete.len()
                    ),
                    "edit.layer",
                ));
            }
            if let Some(k) = key {
                key_check(k, doc.by_layer_with_uids(id), "edit.key")?;
            }
            (id.to_owned(), 0, Vec::new())
        }
        None if matches!(at, Origin::Database(_)) => {
            // The columns' made defaults and foreign keys come with the fields (docs/adr/0753).
            let refs = references::of_database(path, table);
            warnings.extend(references::table_fields(
                &mut stored.fields,
                &stored.layer.columns,
                &refs,
                &table_checks,
                dialect,
                table,
                "edit.table",
            ));
            let (layer, objects, layers, w) =
                link_database_layer(doc, path, &mut stored, mover.as_ref())?;
            warnings.extend(w);
            (layer, objects, layers)
        }
        None => {
            let input = ImportGpkg {
                path: path.to_owned(),
                tables: vec![table.to_owned()],
                layers: Default::default(),
                reproject: mover.is_some(),
                from_heights: None,
                z: None,
                merge: None,
                rejects: None,
            };
            let (out, w) = crate::file_import_gpkg::run_with(doc, &input, true, area, false)?;
            // A table without geometry has no system to declare.
            let geometry = stored.layer.geometry.is_some();
            warnings.extend(
                w.into_iter()
                    .filter(|w| geometry || w.code != codes::CRS_UNDECLARED),
            );
            let layer = out
                .tables
                .first()
                .map(|t| t.layer.clone())
                .unwrap_or_default();
            // The columns' made defaults and foreign keys on the fields the import made (docs/adr/0753).
            if let Origin::File(p) = at {
                let refs = references::of_file(p, table);
                let mut fields = doc
                    .layers()
                    .get(&layer)
                    .map(|n| n.fields.clone())
                    .unwrap_or_default();
                let before = fields.clone();
                warnings.extend(references::table_fields(
                    &mut fields,
                    &stored.layer.columns,
                    &refs,
                    &table_checks,
                    dialect,
                    table,
                    "edit.table",
                ));
                if fields != before {
                    doc.set_layer_fields(&layer, fields, &[])
                        .map_err(|e| refuse(codes::IMPORT_UNREADABLE, e.0, "edit.table"))?;
                }
            }
            let layers: Vec<ImportedLayer> = out.layers;
            (layer, out.objects, layers)
        }
    };
    // A geometry column none of whose rows hold one (docs/adr/0745 §3): the rows came as records, so nothing is drawn;
    // said before the layer looks empty for no reason. Some rows without geometry are ordinary and nothing is said of
    // them: they are records in the attribute table.
    if let Some(column) = &stored.layer.geometry {
        let (all, bare) = doc.by_layer(&layer).fold((0usize, 0usize), |(a, b), e| {
            (a + 1, b + usize::from(!e.has_geometry()))
        });
        if all > 0 && bare == all {
            let column = &column.name;
            warnings.push(CommandWarning {
                code: codes::ROWS_WITHOUT_GEOMETRY.into(),
                message: format!(
                    "“{table}” tablosunun {all} satırının hiçbirinde “{column}” sütununda geometri yok: çizimde görünecek bir şey yok, satırlar kayıt olarak Öznitelik tablosunda. Geometriyi veritabanında doldurun ya da başka bir geometri sütunu olan tabloyu bağlayın."
                ),
                path: Some("edit.table".into()),
            });
        }
    }
    steps.at(3)?;
    // The table's rows are in the drawing now: let them go before the layer is digested.
    let Stored {
        sha256: revision,
        srid,
        writable,
        ..
    } = stored;
    let link = SourceLink {
        id: next_id(doc),
        kind: at.kind(),
        path: path.to_owned(),
        relative: None,
        table: table.to_owned(),
        digest: layer_digest(doc, &layer),
        layer,
        revision,
        srid,
        extent,
        key: key.map(str::to_owned),
        parked: Vec::new(),
        checks: table_checks,
        uniques: table_uniques,
        writable,
    };
    steps.at(4)?;
    set_link(doc, Some(link.clone()), None);
    // The layer holds the table's rows as a reload reads them (docs/adr/0538 §1).
    base::take(doc, &link, None);
    Ok((
        SourcesEdited {
            link: Some(link),
            objects,
            layers,
            pins: None,
            revision: doc.revision().to_string(),
        },
        warnings,
    ))
}

/// A database table's rows onto a new layer with the table's columns as fields, its lasting ids kept, one undo step
/// (“PostGIS: şema.tablo”); the rows moved into the project's system when the table is in another.
pub(super) fn link_database_layer(
    doc: &mut Document,
    address: &str,
    stored: &mut Stored,
    mover: Option<&Mover>,
) -> Result<(String, u32, Vec<ImportedLayer>, Vec<CommandWarning>), Stop> {
    let source = stored.layer.name.clone();
    let name = source
        .rsplit_once('.')
        .map_or(source.as_str(), |(_, t)| t)
        .to_owned();
    let objects = stored.take_in_project(mover);
    let count = objects.len() as u32;
    let plan = crate::import_apply::ImportPlan {
        source_srid: stored.srid,
        label: format!("PostGIS: {source}"),
        layers: vec![(
            source.clone(),
            crate::import_apply::LayerTarget::New {
                name,
                style: Box::new(kentos_domain::default_style()),
                visible: true,
                locked: false,
                fields: stored.fields.clone(),
                plot: None,
                frozen: None,
            },
        )],
        group: None,
    };
    if let Some((uid, _)) = objects.iter().find(|(u, _)| doc.slot_of(*u).is_some()) {
        return Err(refuse(
            codes::ENTITY_EXISTS,
            format!(
                "Tablodaki bir satırın kalıcı kimliği ({uid}) çizimde zaten bir nesnenin: {address} › {source} daha önce alınmış."
            ),
            "edit.table",
        ));
    }
    let applied = crate::import_apply::apply_import_with_uids(doc, objects, &plan)
        .map_err(|why| refuse(codes::IMPORT_UNREADABLE, why, "edit.table"))?;
    let layer = applied
        .targets
        .iter()
        .find(|(s, _)| *s == source)
        .map(|(_, t)| t.clone())
        .unwrap_or_default();
    let mut warnings = Vec::new();
    if !stored.losses.is_empty() {
        warnings.push(CommandWarning {
            code: codes::IMPORT_LOSSES.into(),
            message: format!(
                "{source} tablosunun bazı değerleri olduğu gibi alınamadı: {}.",
                stored.losses.iter().cloned().collect::<Vec<_>>().join("; ")
            ),
            path: Some("edit.table".into()),
        });
    }
    let layers = applied
        .made
        .iter()
        .map(|(id, name)| ImportedLayer {
            id: id.clone(),
            name: name.clone(),
        })
        .collect();
    Ok((layer, count, layers, warnings))
}

pub(super) fn edit_run(
    doc: &mut Document,
    input: &SourcesEdit,
    steps: Steps<'_>,
) -> Result<(SourcesEdited, Vec<CommandWarning>), Stop> {
    match &input.edit {
        // A CBS project's data is its tables (docs/adr/9196 §2): a table is its data layer, never a copy bound to it.
        SourcesEditOp::Link { table, .. }
            if doc.settings().project_type() == Some(kentos_commands::Workspace::Gis) =>
        {
            Err(refuse(
                codes::BOUND_IN_GIS,
                format!(
                    "Bu bir CBS projesi: verisi kaynağın tablolarında durur, “{table}” tablosunun nesnelerini projeye \
                     kopyalayan bağlı katman CBS'de yoktur. Tabloyu veri katmanı olarak ekleyin (cad.layers.data; \
                     masaüstünde Katmanlar ▸ Veri katmanı ekle). Bağlı katman Harita projesinin teslim yoludur."
                ),
                "edit",
            ))
        }
        SourcesEditOp::Link {
            path,
            table,
            layer,
            reproject,
            extent,
            key,
        } => link_table(
            doc,
            path,
            table,
            layer.as_deref(),
            *reproject,
            *extent,
            key.as_deref(),
            steps,
        ),
        SourcesEditOp::Key { id, key } => {
            let Some(mut link) = link_of(doc, id).cloned() else {
                return Err(refuse(
                    codes::SOURCE_NOT_FOUND,
                    format!("“{id}” kimlikli bir bağ yok; cad.sources.describe bağları listeler."),
                    "edit.id",
                ));
            };
            if let Some(k) = key {
                if let Some(why) = kentos_commands::key_problem(k) {
                    return Err(refuse(
                        codes::INVALID_KEY,
                        format!("Anahtar alanı {why}."),
                        "edit.key",
                    ));
                }
                key_check(k, doc.by_layer_with_uids(&link.layer), "edit.key")?;
            }
            // The key is the binding's setting, an undo step of its own (docs/adr/0636 §5).
            let before = doc.source_state(id);
            link.key = key.clone();
            set_link(doc, Some(link.clone()), None);
            doc.record_source(id, before, &format!("Bağın anahtarı: {}", link.table));
            Ok((
                SourcesEdited {
                    link: Some(link),
                    objects: 0,
                    layers: Vec::new(),
                    pins: None,
                    revision: doc.revision().to_string(),
                },
                Vec::new(),
            ))
        }
        SourcesEditOp::Extent { id, extent } => change_extent(doc, id, *extent),
        SourcesEditOp::Unlink { id } => {
            if link_of(doc, id).is_none() {
                return Err(refuse(
                    codes::SOURCE_NOT_FOUND,
                    format!("“{id}” kimlikli bir bağ yok; cad.sources.describe bağları listeler."),
                    "edit.id",
                ));
            }
            set_link(doc, None, Some(id));
            Ok((
                SourcesEdited {
                    link: None,
                    objects: 0,
                    layers: Vec::new(),
                    pins: None,
                    revision: doc.revision().to_string(),
                },
                Vec::new(),
            ))
        }
        SourcesEditOp::Relink { id, path } => {
            let Some(mut link) = link_of(doc, id).cloned() else {
                return Err(refuse(
                    codes::SOURCE_NOT_FOUND,
                    format!("“{id}” kimlikli bir bağ yok; cad.sources.describe bağları listeler."),
                    "edit.id",
                ));
            };
            let at = origin(path, "edit.path")?;
            if at.kind() != link.kind {
                return Err(refuse(
                    codes::INVALID_ADDRESS,
                    format!(
                        "{path} bağın kaynağıyla aynı türden değil (dosya ya da veritabanı); başka türden bir kaynak için bağı çözüp yeniden bağlayın."
                    ),
                    "edit.path",
                ));
            }
            let sha = match at {
                Origin::File(p) => {
                    file_sha(p).map_err(|why| refuse(codes::IMPORT_UNREADABLE, why, "edit.path"))?
                }
                Origin::Database(_) => load_at(at, &link.table, at_one("edit.path"), None)?.sha256,
            };
            if sha != link.revision {
                return Err(conflict(
                    codes::SOURCE_CHANGED,
                    format!(
                        "{path} katmanın son eşleştiği dosya değil (içeriği farklı). Aynı dosyanın yeni yerini verin; başka bir dosyayı bağlamak için bağı çözüp yeniden bağlayın."
                    ),
                    "edit.path",
                ));
            }
            // Only the table is asked for: its rows are read again by the next sync.
            match at {
                Origin::File(p) => {
                    refused_load(p, &link.table, "edit.path", load_meta(p, &link.table))?;
                }
                Origin::Database(_) => {
                    load_at(at, &link.table, at_one("edit.path"), None)?;
                }
            }
            link.path = path.clone();
            // The next save writes the new place's relative path (docs/adr/0506).
            link.relative = None;
            set_link(doc, Some(link.clone()), None);
            Ok((
                SourcesEdited {
                    link: Some(link),
                    objects: 0,
                    layers: Vec::new(),
                    pins: None,
                    revision: doc.revision().to_string(),
                },
                Vec::new(),
            ))
        }
    }
}

/// The area of a part's working copy changed (docs/adr/0533 §2): the table read again in the new area as one undo
/// step. The layer must match its table, so nothing the layer holds is lost with the rows that leave it; the label
/// pins of an object that leaves are said.
pub(super) fn change_extent(
    doc: &mut Document,
    id: &str,
    extent: Option<[f64; 4]>,
) -> Result<(SourcesEdited, Vec<CommandWarning>), Stop> {
    let Some(link) = link_of(doc, id).cloned() else {
        return Err(refuse(
            codes::SOURCE_NOT_FOUND,
            format!("“{id}” kimlikli bir bağ yok; cad.sources.describe bağları listeler."),
            "edit.id",
        ));
    };
    if let Some(e) = &extent {
        let why = kentos_commands::extent_problem(e).map(|w| format!("Alan sınırının {w}."));
        if let Some(why) = why {
            return Err(refuse(codes::INVALID_EXTENT, why, "edit.extent"));
        }
        if let Origin::Database(address) = origin_of(&link) {
            database_area(doc, address, &link.table, extent)?;
        }
        if let Origin::File(p) = origin_of(&link)
            && p.is_file()
            && refused_load(p, &link.table, "edit.id", load_meta(p, &link.table))?
                .layer
                .geometry
                .is_none()
        {
            return Err(refuse(
                codes::INVALID_EXTENT,
                format!(
                    "“{}” tablosunun geometrisi yok; alan sınırı geometrili tabloda olur.",
                    link.table
                ),
                "edit.extent",
            ));
        }
    }
    if extent == link.extent {
        return Ok((
            SourcesEdited {
                link: Some(link),
                objects: 0,
                layers: Vec::new(),
                pins: None,
                revision: doc.revision().to_string(),
            },
            Vec::new(),
        ));
    }
    if layer_digest(doc, &link.layer) != link.digest {
        return Err(conflict(
            codes::PENDING_CHANGES,
            format!(
                "“{}” katmanı dosyayla son eşleştiğinden beri değişti; alanı değiştirmek bu değişiklikleri götürür. Önce yazın (cad.sources.sync write).",
                link.layer
            ),
            "edit.id",
        ));
    }
    let mut next = link.clone();
    next.extent = extent;
    let input = SourcesSync {
        layer: link.layer.clone(),
        direction: SyncDirection::Read,
        discard: false,
        with: Vec::new(),
        topology: None,
    };
    let label = format!("Alan sınırı: {}", link.table);
    // The binding as it was goes into the step with the rows (docs/adr/0636 §5): undo gives back both.
    let before = doc.source_state(id);
    let (synced, warnings) = doc.transact(&label, |doc| {
        set_link(doc, Some(next), None);
        let out = sync_run(doc, &input, true)?;
        doc.record_source(id, before, &label);
        Ok(out)
    })?;
    Ok((
        SourcesEdited {
            link: link_of(doc, id).cloned(),
            objects: synced.added,
            layers: Vec::new(),
            pins: synced.pins,
            revision: doc.revision().to_string(),
        },
        warnings,
    ))
}

pub fn edit_validate(cx: &ExecutionContext<'_>, input: &SourcesEdit) -> CommandResult<()> {
    let mut copy = cx.doc.clone();
    crate::checks::passed(edit_run(&mut copy, input, Steps::default()))
}

pub fn edit_plan(cx: &ExecutionContext<'_>, input: &SourcesEdit) -> CommandResult<SourcesEdited> {
    let mut copy = cx.doc.clone();
    crate::checks::completed_with(edit_run(&mut copy, input, Steps::default()).map(
        |(mut out, w)| {
            out.revision = cx.doc.revision().to_string();
            (out, w)
        },
    ))
}

pub fn edit_execute(
    cx: &mut ExecutionContext<'_>,
    input: SourcesEdit,
) -> CommandResult<SourcesEdited> {
    // One step of the drawing and its own row in the journal (docs/adr/0253 §3, 0548 §4).
    crate::call::recorded(
        cx,
        kentos_commands::CAD_SOURCES_EDIT,
        kentos_commands::CAD_SOURCES_EDIT_VERSION,
        input,
        written_edit_execute,
    )
}

/// [`edit_execute`]'s write; `call::recorded` runs it as one step and journals it.
pub(super) fn written_edit_execute(
    cx: &mut ExecutionContext<'_>,
    input: SourcesEdit,
) -> CommandResult<SourcesEdited> {
    // A bind run as a job says its steps and stops when asked (docs/adr/0757 §1).
    let job = cx.job;
    crate::checks::completed_with(edit_run(cx.doc, &input, Steps(job)))
}
