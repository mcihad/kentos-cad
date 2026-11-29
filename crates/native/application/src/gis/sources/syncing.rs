//! The `cad.sources.sync` command: a data layer read again from its source (mod.rs re-exports it).

use super::*;

/// The undo step of a reload: “Kaynaktan oku: tablo”.
pub fn read_step(table: &str) -> String {
    format!("Kaynaktan oku: {table}")
}

/// The rows outside a part's area that follow a write (docs/adr/0531, 0585): their edits, how many kept their shape,
/// and, read from a database, what each was when read (its key, lasting id and hash), checked again under the lock.
#[derive(Default)]
pub(super) struct Followed {
    pub(super) rows: Vec<(i64, gpkg::NewRow)>,
    pub(super) left: u32,
    pub(super) expect: HashMap<i64, (Uuid, u64)>,
}

/// Whether a shape has a problem Geçerliliği denetle names (docs/adr/0201 §6) other than a repeated vertex: what
/// GEOS's validity says of a ring (a repeated vertex is valid there).
pub(super) fn invalid(s: &kentos_geometry_core::entity::Shape) -> bool {
    use kentos_geometry_core::ops::geoprocess::validity::{Kind, problems};
    problems(s).iter().any(|p| p.kind != Kind::Repeated)
}

/// The table's rows outside the part's area (none in the drawing) sharing the corners and edges the layer's written
/// objects changed: read again by the changes' box from the source (a file from the same state, a database's table by
/// its index), put right by the topology core (`topology_edit::changes`, `apply`: the same rule as the drawing's
/// Topoloji), back in the table's system as rows. A row left with too few vertices, or newly invalid (docs/adr/0585
/// §3), refuses a strict write; a loose one keeps that row as it is.
#[allow(clippy::too_many_arguments)]
pub(super) fn follow_outside(
    doc: &Document,
    link: &SourceLink,
    source: Origin<'_>,
    area: Option<[f64; 4]>,
    stored: &Stored,
    columns: &[gpkg::Column],
    mover: Option<&Mover>,
    profile: SyncTopology,
) -> Result<Followed, Stop> {
    use kentos_geometry_core::entity::Shape;
    use kentos_geometry_core::ops::topology_edit::{self, Neighbour, SAME};
    // A whole table is all in the drawing: nothing lies outside it.
    if area.is_none() {
        return Ok(Followed::default());
    }
    if matches!(source, Origin::File(_)) && stored.outside.is_empty() {
        return Ok(Followed::default());
    }
    let shares = |s: &Shape| {
        matches!(
            s,
            Shape::Line { .. } | Shape::Polyline { .. } | Shape::Polygon { .. }
        )
    };
    let before: HashMap<Uuid, kentos_commands::Entity> =
        stored.in_project(mover).into_iter().collect();
    let mut changes = Vec::new();
    for (uid, e) in doc.by_layer_with_uids(&link.layer) {
        let Some(old) = before.get(&uid) else {
            continue;
        };
        let (was, now) = (crate::geometry::shape(old), crate::geometry::shape(e));
        if shares(&was) && shares(&now) {
            changes.extend(topology_edit::changes(&was, &now));
        }
    }
    if changes.is_empty() {
        return Ok(Followed::default());
    }
    let anchors: Vec<_> = changes.iter().map(crate::topology_follow::anchor).collect();
    let mut b = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for p in &anchors {
        b = [
            b[0].min(p.x - SAME),
            b[1].min(p.y - SAME),
            b[2].max(p.x + SAME),
            b[3].max(p.y + SAME),
        ];
    }
    let near_box = table_area(Some(b), mover).ok().flatten().ok_or_else(|| {
        refuse(
            codes::INVALID_EXTENT,
            format!(
                "“{}” katmanının değişen köşeleri tablonun sistemine çevrilemiyor.",
                link.layer
            ),
            "layer",
        )
    })?;
    // A file is read again from the same state; a database's rows by the box, each checked again under the lock.
    let near = match source {
        Origin::File(path) => {
            let near = load_or_refuse(path, &link.table, "layer", Some(near_box))?;
            if near.sha256 != stored.sha256 {
                return Err(conflict(
                    codes::SOURCE_CHANGED,
                    format!(
                        "{} okunurken değişti; üzerine yazılmadı. Yeniden deneyin.",
                        link.path
                    ),
                    "layer",
                ));
            }
            near
        }
        Origin::Database(address) => {
            load_database(address, &link.table, at_one("layer"), Some(near_box))?
        }
    };
    let database = matches!(source, Origin::Database(_));
    let outside = |u: &Uuid| {
        if database {
            !stored.rows.contains_key(u)
        } else {
            stored.outside.contains_key(u)
        }
    };
    let in_drawing: HashSet<Uuid> = doc
        .by_layer_with_uids(&link.layer)
        .map(|(u, _)| u)
        .collect();
    let candidates: Vec<(Uuid, kentos_commands::Entity)> = near
        .in_project(mover)
        .into_iter()
        .filter(|(u, e)| {
            outside(u) && !in_drawing.contains(u) && shares(&crate::geometry::shape(e))
        })
        .collect();
    let list: Vec<Neighbour> = candidates
        .iter()
        .map(|(_, e)| Neighbour {
            shape: crate::geometry::shape(e),
            locked: false,
        })
        .collect();
    let answer = topology_edit::apply(&list, &changes, false);
    // Each followed row's shape, and whether it would be newly invalid (a row invalid before keeps following).
    let mut followed = Vec::new();
    let mut broken = 0usize;
    for (i, shape) in answer.edited {
        let Some((uid, e)) = candidates.get(i) else {
            continue;
        };
        let shape = crate::topology_follow::straight(shape);
        if invalid(&shape) && !invalid(&list[i].shape) {
            broken += 1;
            continue;
        }
        followed.push((*uid, e, shape));
    }
    let left = answer.invalid + broken;
    if left > 0 && profile == SyncTopology::Strict {
        return Err(refuse(
            codes::OUTSIDE_NEIGHBOUR_INVALID,
            format!(
                "Alanın dışındaki {left} komşu kayıt ortak köşeyi izleyince geçersiz kalırdı; hiçbir şey yazılmadı. Alanı genişletip komşuları da çalışma kopyasına alın ya da gevşek kipte (loose) yazın."
            ),
            "topology",
        ));
    }
    let geometry = stored.layer.geometry.as_ref().map(|g| g.type_name.as_str());
    let mut rows = Vec::new();
    let mut expect = HashMap::new();
    for (uid, e, shape) in followed {
        let Some(mut next) = crate::geometry::with_shape(e, shape) else {
            continue;
        };
        if let Some(m) = mover
            && kentos_formats::reproject::move_entity(&mut next, &m.project, &m.source, &m.choices)
                .is_err()
        {
            continue;
        }
        let Some(&(fid, ..)) = near.rows.get(&uid) else {
            continue;
        };
        if let Ok(Some(row)) = gp::row_for(&next, columns, geometry) {
            if database {
                expect.insert(fid, (uid, base::hash_of(e)));
            }
            rows.push((fid, row));
        }
    }
    rows.sort_by_key(|(fid, _)| *fid);
    Ok(Followed {
        rows,
        left: left as u32,
        expect,
    })
}

pub(super) fn sync_run(
    doc: &mut Document,
    input: &SourcesSync,
    write: bool,
) -> Result<(SourcesSynced, Vec<CommandWarning>), Stop> {
    if !input.with.is_empty() && input.direction == SyncDirection::Read {
        return Err(refuse(
            codes::INVALID_INPUT,
            "with yalnız yazma (direction write) içindir: okuma her katmanı ayrı alır.",
            "with",
        ));
    }
    let primary = doc
        .settings()
        .sources
        .iter()
        .find(|s| s.layer == input.layer)
        .map(|s| s.kind);
    // A write is one transaction, one layer or several: a GeoPackage's through `together` (docs/adr/0532 §1), a
    // PostGIS database's through `database` (docs/adr/0584 §1).
    if input.direction == SyncDirection::Write {
        let mut ids = vec![input.layer.clone()];
        ids.extend(input.with.iter().cloned());
        return if primary == Some(SourceKind::Postgis) {
            database::write(doc, &ids, write, input.topology)
        } else {
            together::write(doc, &ids, write, input.topology)
        };
    }
    let Some(mut link) = doc
        .settings()
        .sources
        .iter()
        .find(|s| s.layer == input.layer)
        .cloned()
    else {
        return Err(refuse(
            codes::SOURCE_NOT_FOUND,
            format!(
                "“{}” katmanı bir kaynağa bağlı değil; önce cad.sources.edit ile bağlayın.",
                input.layer
            ),
            "layer",
        ));
    };
    if doc.layers().get(&link.layer).is_none() {
        return Err(refuse(
            codes::LAYER_NOT_FOUND,
            format!(
                "Bağlı “{}” katmanı çizimde yok; bağı çözün (cad.sources.edit unlink).",
                link.layer
            ),
            "layer",
        ));
    }
    let address = link.path.clone();
    let source = origin_from(link.kind, &address);
    if let Origin::File(path) = source
        && !path.is_file()
    {
        return Err(refuse(
            codes::SOURCE_GONE,
            format!(
                "{} yerinde yok; dosyanın yeni yerini cad.sources.edit relink ile verin.",
                link.path
            ),
            "layer",
        ));
    }
    if let Origin::File(path) = source
        && let Some(rec) = crate::gis_derive::derived_table(path, &link.table)
    {
        return Err(refuse(
            codes::DERIVED_DATASET,
            derived_message(&link.table, &rec),
            "layer",
        ));
    }
    let mover = mover_for(doc, link.srid).map_err(|why| {
        refuse(
            codes::CRS_MISMATCH,
            format!("“{}” eşitlenemez: {why}.", link.layer),
            "layer",
        )
    })?;
    let area = table_area(link.extent, mover.as_ref()).map_err(|()| {
        refuse(
            codes::INVALID_EXTENT,
            format!(
                "“{}” katmanının alan sınırı tablonun sistemine çevrilemiyor.",
                link.layer
            ),
            "layer",
        )
    })?;
    let mut stored = load_at(source, &link.table, at_one("layer"), area)?;
    stored.reachable(mover.as_ref());
    match input.direction {
        // Written above.
        SyncDirection::Write => database::write(doc, &[link.layer], write, input.topology),
        SyncDirection::Read => {
            if input.topology.is_some() {
                return Err(refuse(
                    codes::TOPOLOGY_ON_READ,
                    "Komşuların izlenmesi (topology) yalnız yazarken olur; okumada tablonun satırları olduğu gibi gelir."
                        .to_owned(),
                    "topology",
                ));
            }
            if doc.layers().is_locked(&link.layer) {
                return Err(refuse(
                    codes::LAYER_LOCKED,
                    format!(
                        "“{}” katmanı kilitli; kilidi Katmanlar panelinden açın.",
                        link.layer
                    ),
                    "layer",
                ));
            }
            if !input.discard && layer_digest(doc, &link.layer) != link.digest {
                return Err(conflict(
                    codes::PENDING_CHANGES,
                    format!(
                        "“{}” katmanı dosyayla son eşleştiğinden beri değişti; okumak bu değişiklikleri götürür. Önce yazın (direction write) ya da discard ile tablonun hâlini alın.",
                        link.layer
                    ),
                    "layer",
                ));
            }
            // A mapped many-to-many reference is read from its mapping table, not from a column (docs/adr/0532 §2).
            together::patch_read(doc, &link, &mut stored)?;
            // The columns' made defaults and foreign keys, read again with the rows (docs/adr/0753).
            let refs = match source {
                Origin::File(p) => references::of_file(p, &link.table),
                Origin::Database(a) => references::of_database(a, &link.table),
            };
            // Its CHECK and unique constraints too (docs/adr/0755 §1): a constraint gone from the table goes from the
            // link, a list it gave a field with it.
            let held = match source {
                Origin::File(p) => constraints::of_file(p, &stored.layer, &stored.fields),
                Origin::Database(a) => constraints::of_database(a, &link.table),
            };
            let known = refs.is_ok() && held.is_ok();
            let mut referred = Vec::new();
            if let Err(why) = &held {
                referred.push(constraints::unread(&link.table, why, "layer"));
            }
            let held = held.unwrap_or_else(|_| provider::TableConstraints {
                checks: link.checks.clone(),
                uniques: link.uniques.clone(),
            });
            referred.extend(references::table_fields(
                &mut stored.fields,
                &stored.layer.columns,
                &refs,
                &held.checks,
                kentos_forms::Dialect::of(link.kind),
                &link.table,
                "layer",
            ));
            // Columns renamed in the source: the layer's fields follow, and every place that names them
            // (docs/adr/0635 §1).
            let fields_now = doc
                .layers()
                .get(&link.layer)
                .map(|n| n.fields.clone())
                .unwrap_or_default();
            let renames = renamed_columns(&fields_now, &stored.fields);
            let objects = stored.in_project(mover.as_ref());
            let wanted: HashSet<Uuid> = objects.iter().map(|(u, _)| *u).collect();
            // The label pins of the layer's objects, by the key when the layer has one (docs/adr/0533 §1).
            let pins = follow_pins(doc, &link, &objects, &stored.outside);
            let mut updates: Vec<(Slot, kentos_commands::Entity)> = Vec::new();
            let mut adds = Vec::new();
            for (uid, mut e) in objects {
                match doc
                    .slot_of(uid)
                    .and_then(|s| doc.get(s).map(|old| (s, old)))
                {
                    Some((slot, old)) => {
                        let changed = gp::essence(old) != gp::essence(&e)
                            || old.base().layer_id != link.layer;
                        let pinned = pins.set.get(&uid);
                        if (changed || pinned.is_some())
                            && let Some(mut next) = if changed {
                                gp::with_essence(old, &e)
                            } else {
                                Some(old.clone())
                            }
                        {
                            next.base_mut().layer_id = link.layer.clone();
                            if let Some(p) = pinned {
                                next.base_mut().label_pins = p.clone();
                            }
                            updates.push((slot, next));
                        }
                    }
                    None => {
                        e.base_mut().layer_id = link.layer.clone();
                        if let Some(p) = pins.set.get(&uid) {
                            e.base_mut().label_pins = p.clone();
                        }
                        adds.push((uid, e));
                    }
                }
            }
            let gone: Vec<Slot> = doc
                .by_layer_with_uids(&link.layer)
                .filter(|(u, _)| !wanted.contains(u))
                .filter_map(|(u, _)| doc.slot_of(u))
                .collect();
            let out = SourcesSynced {
                followed: 0,
                left: 0,
                added: adds.len() as u32,
                modified: updates.len() as u32,
                removed: gone.len() as u32,
                columns: Vec::new(),
                source: stored.sha256.clone(),
                pins: pins.report.clone(),
                revision: doc.revision().to_string(),
                layers: Vec::new(),
                relations: Vec::new(),
                renamed: renames
                    .iter()
                    .map(|(from, to)| kentos_commands::RenamedColumn {
                        from: from.clone(),
                        to: to.clone(),
                    })
                    .collect(),
            };
            let mut warnings = pins.warnings.clone();
            warnings.extend(referred);
            if !renames.is_empty() {
                warnings.push(CommandWarning {
                    code: codes::SOURCE_COLUMNS_RENAMED.into(),
                    message: format!(
                        "Kaynakta yeniden adlandırılan sütunları katmanın alanları izledi: {}. Görünüş, etiketler, formlar ve ilişkiler yeni adı aldı.",
                        renames
                            .iter()
                            .map(|(a, b)| format!("{a} → {b}"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    path: Some("layer".into()),
                });
            }
            warnings.extend(crate::fields_usage::library_warning(
                doc,
                &link.layer,
                &renames,
                "layer",
            ));
            if !write {
                return Ok((out, warnings));
            }
            let label = read_step(&link.table);
            // The table's rules come with its rows (docs/adr/0750): a field of a NOT NULL column without a default is
            // required, a literal default is the field's when it has none; nothing the layer asks for is taken away. Its
            // made defaults and foreign keys' lists follow the table (docs/adr/0753).
            let ruled: Vec<kentos_commands::LayerField> = fields_now
                .iter()
                .map(|f| {
                    let mut f = f.clone();
                    if let Some((_, to)) = renames.iter().find(|(from, _)| *from == f.name) {
                        f.name = to.clone();
                    }
                    if let Some(t) = stored.fields.iter().find(|t| t.name == f.name) {
                        f.required |= t.required;
                        if f.default.is_none() {
                            f.default.clone_from(&t.default);
                        }
                        // The decimals a numeric(p, s) column keeps (docs/adr/0755 §3).
                        if f.kind == t.kind && f.scale.is_none() {
                            f.scale = t.scale;
                        }
                        references::follow(&mut f, t, known);
                    }
                    f
                })
                .collect();
            doc.transact(&label, |doc| {
                if !renames.is_empty() || ruled != fields_now {
                    doc.set_layer_fields(&link.layer, ruled, &renames)
                        .map_err(|e| e.0)?;
                }
                if !updates.is_empty() {
                    doc.update_many(updates, &label);
                }
                if !adds.is_empty() {
                    doc.add_many_with_uids(adds, &label).map_err(|e| e.0)?;
                }
                if !gone.is_empty() {
                    doc.remove(&gone);
                }
                Ok::<(), String>(())
            })
            .map_err(|why| refuse(codes::IMPORT_UNREADABLE, why, "layer"))?;
            link.revision = stored.sha256;
            link.digest = layer_digest(doc, &link.layer);
            // The key column renamed too: the binding names it as the table does now (docs/adr/0635 §1).
            if let Some((_, to)) = link
                .key
                .as_ref()
                .and_then(|k| renames.iter().find(|(from, _)| from == k))
            {
                link.key = Some(to.clone());
            }
            // The pins of rows outside the part wait in the binding (docs/adr/0578 §3).
            link.parked = pins.parked.clone();
            link.checks = held.checks;
            link.uniques = held.uniques;
            set_link(doc, Some(link.clone()), None);
            base::take(doc, &link, None);
            Ok((
                SourcesSynced {
                    revision: doc.revision().to_string(),
                    ..out
                },
                warnings,
            ))
        }
    }
}

/// The columns renamed in the source since the layer last matched it (docs/adr/0635 §1), old name to new: a field of
/// the layer the table lacks and a column of the table the layer lacks, at the same place among the fields and of the
/// same kind. SQLite's and PostgreSQL's `RENAME COLUMN` keep a column's place and type; a column dropped or added
/// before it moves the places and nothing is taken for a rename (the field stays, as before).
pub(crate) fn renamed_columns(
    layer: &[kentos_commands::LayerField],
    table: &[kentos_commands::LayerField],
) -> Vec<(String, String)> {
    if layer.len() != table.len() {
        return Vec::new();
    }
    let in_table: HashSet<&str> = table.iter().map(|f| f.name.as_str()).collect();
    let in_layer: HashSet<&str> = layer.iter().map(|f| f.name.as_str()).collect();
    layer
        .iter()
        .zip(table)
        .filter(|(l, t)| {
            !in_table.contains(l.name.as_str())
                && !in_layer.contains(t.name.as_str())
                && l.kind == t.kind
        })
        .map(|(l, t)| (l.name.clone(), t.name.clone()))
        .collect()
}

/// Writes the bound layers among `layers` to their sources in one transaction (docs/adr/0532 §1), as
/// `cad.sources.sync` with `with` does, `write` false saying only what it would do. `source_not_found` when none of
/// them is bound; layers that are not bound are left out.
pub(crate) fn commit(
    doc: &mut Document,
    layers: &[String],
    write: bool,
) -> Result<(SourcesSynced, Vec<CommandWarning>), Stop> {
    let bound: Vec<String> = layers
        .iter()
        .filter(|l| doc.settings().sources.iter().any(|s| s.layer == **l))
        .cloned()
        .collect();
    let Some(first) = bound.first() else {
        return Err(refuse(
            codes::SOURCE_NOT_FOUND,
            "Kaynağa yazma istendi ama kaydın ve alt kayıtlarının katmanlarından hiçbiri bir kaynağa bağlı değil; önce cad.sources.edit ile bağlayın.",
            "commit",
        ));
    };
    let input = SourcesSync {
        layer: first.clone(),
        direction: SyncDirection::Write,
        discard: false,
        with: bound[1..].to_vec(),
        topology: None,
    };
    sync_run(doc, &input, write)
}

pub fn sync_validate(cx: &ExecutionContext<'_>, input: &SourcesSync) -> CommandResult<()> {
    let mut copy = cx.doc.clone();
    crate::checks::passed(sync_run(&mut copy, input, false))
}

pub fn sync_plan(cx: &ExecutionContext<'_>, input: &SourcesSync) -> CommandResult<SourcesSynced> {
    let mut copy = cx.doc.clone();
    crate::checks::completed_with(sync_run(&mut copy, input, false))
}

pub fn sync_execute(
    cx: &mut ExecutionContext<'_>,
    input: SourcesSync,
) -> CommandResult<SourcesSynced> {
    // One step of the drawing and its own row in the journal (docs/adr/0253 §3, 0548 §4).
    crate::call::recorded(
        cx,
        kentos_commands::CAD_SOURCES_SYNC,
        kentos_commands::CAD_SOURCES_SYNC_VERSION,
        input,
        written_sync_execute,
    )
}

/// [`sync_execute`]'s write; `call::recorded` runs it as one step and journals it.
pub(super) fn written_sync_execute(
    cx: &mut ExecutionContext<'_>,
    input: SourcesSync,
) -> CommandResult<SourcesSynced> {
    // A plan through the protocol runs this on a reading copy: it writes no file then (docs/adr/0532 §4).
    let write = !(cx.dry() && input.direction == SyncDirection::Write);
    crate::checks::completed_with(sync_run(cx.doc, &input, write))
}
