//! The `cad.sources.describe` command: what a drawing's data layers come from and how they stand (mod.rs re-exports it).

use super::*;

pub(super) fn table_of(
    file: &GeoPackage,
    l: gpkg::Layer,
    srid: Option<u32>,
    writable: bool,
) -> Result<SourceTable, String> {
    let rows = file.count(&l).map_err(|e| e.0)?;
    let g = l.geometry.as_ref();
    let can = writable && matches!(l.data_type, DataType::Features | DataType::Attributes);
    Ok(SourceTable {
        data: match l.data_type {
            DataType::Features => "features",
            DataType::Attributes => "attributes",
            _ => "other",
        }
        .into(),
        rows,
        geometry: g.map(|g| g.type_name.clone()),
        srid,
        extent: l
            .bounds
            .filter(|b| b.iter().all(|v| v.is_finite()) && b[0] <= b[2] && b[1] <= b[3]),
        columns: l
            .columns
            .iter()
            .map(|c| SourceColumn {
                name: c.name.clone(),
                declared: c.decl.clone(),
                kind: gp::column_kind(c),
            })
            .collect(),
        capabilities: SourceCapabilities {
            read: true,
            insert: can,
            update: can,
            delete: can,
            transaction: true,
            z: g.is_some_and(|g| g.z != 0),
            m: g.is_some_and(|g| g.m != 0),
            curves: true,
        },
        relations: Vec::new(),
        name: l.name,
    })
}

pub(super) fn describe_file(path: &Path) -> Result<Vec<SourceTable>, String> {
    let file = GeoPackage::open(path, false).map_err(|e| e.0)?;
    let writable = !readonly(path);
    let mut out = Vec::new();
    let all = file.layers().map_err(|e| e.0)?;
    for l in all.iter().cloned() {
        if !matches!(l.data_type, DataType::Features | DataType::Attributes) {
            continue;
        }
        let srid = match l.srs_id.filter(|&id| id > 0) {
            Some(id) => file
                .srs(id)
                .map_err(|e| e.0)?
                .filter(|s| {
                    s.organization.eq_ignore_ascii_case("EPSG") && s.definition != "undefined"
                })
                .and_then(|s| u32::try_from(s.organization_id).ok()),
            None => None,
        };
        let mut table = table_of(&file, l, srid, writable)?;
        table.relations = relations::listed(&file, &all, &table.name);
        out.push(table);
    }
    Ok(out)
}

/// A database's tables as `cad.sources.describe` says them.
pub(super) fn describe_database(address: &str) -> Result<Vec<SourceTable>, Stop> {
    let p = database_provider("path")?;
    let tables = p
        .tables(address)
        .map_err(|e| provider_stop(e, address, at_one("path")))?;
    Ok(tables
        .into_iter()
        .map(|t| SourceTable {
            columns: t
                .columns
                .iter()
                .map(|c| SourceColumn {
                    name: c.name.clone(),
                    declared: c.decl.clone(),
                    kind: gp::column_kind(c),
                })
                .collect(),
            capabilities: SourceCapabilities {
                read: true,
                insert: t.writable,
                update: t.writable,
                delete: t.writable,
                transaction: true,
                z: t.z,
                m: t.m,
                curves: true,
            },
            name: t.name,
            data: t.data,
            rows: t.rows,
            geometry: t.geometry,
            srid: t.srid,
            extent: t.extent,
            relations: Vec::new(),
        })
        .collect())
}

pub(super) fn state_of(doc: &Document, link: &SourceLink, ties: &[relations::Tie]) -> SourceState {
    let edited = layer_digest(doc, &link.layer) != link.digest;
    let mut state = SourceState {
        link: link.clone(),
        found: false,
        changed: false,
        edited,
        added: 0,
        modified: 0,
        removed: 0,
        objects: count(doc.by_layer_with_uids(&link.layer).count()),
        rows: None,
        total: None,
        filtered: crate::layer_filter::passing(doc, &link.layer),
        error: None,
        next: SourceNext::Relink,
    };
    let area = mover_for(doc, link.srid)
        .ok()
        .and_then(|m| table_area(link.extent, m.as_ref()).ok())
        .flatten();
    // docs/adr/0651 §3: why the table was not read is said, in the provider's own words.
    let loaded = match origin_of(link) {
        Origin::File(path) => {
            state.found = path.is_file();
            if state.found {
                load(path, &link.table, area)
                    .map_err(|why| state.error = Some(why.to_string()))
                    .ok()
            } else {
                state.error = Some(format!(
                    "{} yerinde değil: taşınmış ya da silinmiş olabilir; Kaynak ▸ Yeniden bağla ile yerini gösterin.",
                    link.path
                ));
                None
            }
        }
        // A database is there when it answers.
        Origin::Database(address) => match load_database(address, &link.table, at_one(""), area) {
            Ok(s) => {
                state.found = true;
                Some(s)
            }
            Err(stop) => {
                state.error = Some(stop.into_error().message);
                None
            }
        },
    };
    if let (Some(mut s), Ok(mover)) = (loaded, mover_for(doc, link.srid)) {
        state.changed = s.sha256 != link.revision;
        state.total = Some(count(s.rows.len() + s.outside.len()));
        s.reachable(mover.as_ref());
        state.rows = Some(count(s.rows.len()));
        let skip: Vec<String> = ties
            .iter()
            .filter(|t| matches!(t.kept, relations::Kept::Mapped(_)) && t.child_layer == link.layer)
            .map(|t| t.field.clone())
            .collect();
        let d = diff_skipping(doc, &link.layer, &s, mover.as_ref(), &skip);
        state.added = d.insert.len() as u32;
        state.modified = d.update.len() as u32;
        state.removed = d.delete.len() as u32;
    }
    state.next = SourceNext::of(
        state.found,
        state.rows.is_some(),
        state.changed,
        state.edited,
        state.added + state.modified + state.removed,
    );
    state
}

/// The source of the object in `slot` (docs/adr/0651 §1): Bilgi kartı's line; none when its layer is not bound.
pub fn object_source(doc: &Document, slot: kentos_domain::Slot) -> Option<ObjectSource> {
    let uid = doc.uid(slot)?;
    objects_of(doc, &[uid.to_string()]).ok()?.pop()
}

/// The sources of the objects `uids` names (docs/adr/0651 §1), from the bindings' bases: no table is read. An object
/// of a layer no table is bound to is left out.
pub(super) fn objects_of(doc: &Document, uids: &[String]) -> Result<Vec<ObjectSource>, Stop> {
    let mut wanted = Vec::with_capacity(uids.len());
    for (i, text) in uids.iter().enumerate() {
        let path = format!("uids[{i}]");
        let found = Uuid::parse_str(text)
            .ok()
            .and_then(|u| doc.slot_of(u).map(|slot| (u, slot)));
        let Some((uid, slot)) = found else {
            return Err(refuse(
                codes::ENTITY_NOT_FOUND,
                format!(
                    "“{text}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin."
                ),
                &path,
            ));
        };
        wanted.push((text.clone(), uid, slot));
    }
    // Each binding's base text (sorted rows: an object's row is found by binary search, decoding only the rows it
    // probes); none without a base taken at the binding's revision and digest.
    let mut unedited: HashMap<String, bool> = HashMap::new();
    let mut out = Vec::new();
    for (text, uid, slot) in wanted {
        let Some(e) = doc.get(slot) else { continue };
        let layer = &e.base().layer_id;
        let Some(link) = doc.settings().sources.iter().find(|l| &l.layer == layer) else {
            continue;
        };
        let rows = doc
            .settings()
            .source_bases
            .iter()
            .find(|b| b.source == link.id && b.revision == link.revision && b.digest == link.digest)
            .map(|b| b.rows.as_str());
        let state = match rows {
            Some(rows) => match kentos_commands::base_row_of(rows, uid.as_bytes()) {
                None => ObjectSourceState::Added,
                Some(r) if r.1 == base::ABSENT => ObjectSourceState::Added,
                Some(r) if r.1 == base::hash_of(e) => ObjectSourceState::Matched,
                Some(_) => ObjectSourceState::Edited,
            },
            // Without a base, only a layer as it was when they matched tells.
            None => {
                let same = *unedited
                    .entry(link.id.clone())
                    .or_insert_with(|| layer_digest(doc, &link.layer) == link.digest);
                if same {
                    ObjectSourceState::Matched
                } else {
                    ObjectSourceState::Unknown
                }
            }
        };
        let value = link
            .key
            .as_ref()
            .and_then(|k| e.base().attrs.get(k).cloned());
        out.push(ObjectSource {
            uid: text,
            source: link.id.clone(),
            table: link.table.clone(),
            key: link.key.clone(),
            value,
            writable: link.writable,
            state,
        });
    }
    Ok(out)
}

/// The bound layers whose source holds what `report`'s step wrote (docs/adr/0598 §4): every object the step changed in
/// a bound layer is, before its undo, as the layer's base holds it (or absent from both), and the undo would make one
/// differ. Undo is the drawing's; the next write puts the undo in the source, checked against the rows it changes.
/// Reads no table: the bases are the project's.
pub fn undoing_written(doc: &Document, report: &kentos_domain::StepReport) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for link in &doc.settings().sources {
        let mine: Vec<&kentos_domain::ObjectChange> = report
            .objects
            .iter()
            .filter(|o| {
                o.after
                    .as_deref()
                    .or(o.before.as_deref())
                    .is_some_and(|e| e.base().layer_id == link.layer)
            })
            .collect();
        if mine.is_empty() {
            continue;
        }
        let Some(bases) = base::of(doc, link) else {
            continue;
        };
        let held = |e: Option<&kentos_commands::Entity>, uid: &Uuid| match (e, bases.get(uid)) {
            (Some(e), Some(b)) => base::hash_of(e) == b.layer,
            (None, None) => true,
            (None, Some(b)) => b.layer == base::ABSENT,
            (Some(_), None) => false,
        };
        let written = mine.iter().all(|o| held(o.after.as_deref(), &o.uid));
        let differs = mine.iter().any(|o| !held(o.before.as_deref(), &o.uid));
        if written && differs {
            let name = doc
                .layers()
                .get(&link.layer)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| link.layer.clone());
            out.push(name);
        }
    }
    out
}

/// The layers among `layers` whose bound file no longer is what their working copy was read from (docs/adr/0640 §4):
/// its SHA-256 (kept while the file's stamp is the same, so asking again is cheap) differs from the link's revision,
/// or it cannot be read. Each by its layer's name. A database's rows are not hashed here: its tables are asked only by
/// their own commands.
pub fn stale_layers(doc: &Document, layers: &[&str]) -> Vec<String> {
    doc.settings()
        .sources
        .iter()
        .filter(|l| l.kind == SourceKind::Geopackage && layers.contains(&l.layer.as_str()))
        .filter(|l| file_sha(Path::new(&l.path)).map_or(true, |sha| sha != l.revision))
        .map(|l| {
            doc.layers()
                .get(&l.layer)
                .map_or_else(|| l.layer.clone(), |n| n.name.clone())
        })
        .collect()
}

/// The state of one bound layer, as `cad.sources.describe` gives it (the same function, so the rule that says what
/// waits is not written twice): the Öznitelik tablosu's source line reads it (docs/adr/0546 §3). It reads the table,
/// so a caller keeps the answer and asks again only when something it depends on changed. None: the layer is not
/// bound.
pub fn layer_state(doc: &Document, layer: &str) -> Option<SourceState> {
    let link = doc.settings().sources.iter().find(|l| l.layer == layer)?;
    Some(state_of(doc, link, &relations::ties(doc)))
}

pub(super) fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

pub(super) fn describe_run(
    doc: &Document,
    input: &SourcesDescribe,
) -> Result<(SourcesDescribed, Vec<CommandWarning>), Stop> {
    let revision = doc.revision().to_string();
    if !input.uids.is_empty() {
        if input.path.is_some() {
            return Err(refuse(
                codes::INVALID_INPUT,
                "path ile uids birlikte verilmez: dosyanın tablolarını ya da nesnelerin kaynağını sorun.".to_owned(),
                "uids",
            ));
        }
        return Ok((
            SourcesDescribed {
                tables: Vec::new(),
                links: Vec::new(),
                objects: objects_of(doc, &input.uids)?,
                revision,
            },
            Vec::new(),
        ));
    }
    match &input.path {
        Some(path) => {
            let tables = match origin(path, "path")? {
                Origin::File(p) => describe_file(p).map_err(|why| {
                    refuse(
                        codes::IMPORT_UNREADABLE,
                        format!("{path} GeoPackage olarak okunamadı: {why}"),
                        "path",
                    )
                })?,
                Origin::Database(address) => describe_database(address)?,
            };
            Ok((
                SourcesDescribed {
                    tables,
                    links: Vec::new(),
                    objects: Vec::new(),
                    revision,
                },
                Vec::new(),
            ))
        }
        None => {
            let ties = relations::ties(doc);
            Ok((
                SourcesDescribed {
                    tables: Vec::new(),
                    links: doc
                        .settings()
                        .sources
                        .iter()
                        .map(|l| state_of(doc, l, &ties))
                        .collect(),
                    objects: Vec::new(),
                    revision,
                },
                Vec::new(),
            ))
        }
    }
}

pub fn describe_validate(cx: &ExecutionContext<'_>, input: &SourcesDescribe) -> CommandResult<()> {
    crate::checks::passed(describe_run(cx.doc, input))
}

pub fn describe_plan(
    cx: &ExecutionContext<'_>,
    input: &SourcesDescribe,
) -> CommandResult<SourcesDescribed> {
    crate::checks::completed_with(describe_run(cx.doc, input))
}

pub fn describe_execute(
    cx: &mut ExecutionContext<'_>,
    input: SourcesDescribe,
) -> CommandResult<SourcesDescribed> {
    crate::checks::completed_with(describe_run(cx.doc, &input))
}
