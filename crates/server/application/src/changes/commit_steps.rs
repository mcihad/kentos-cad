//! Two steps of a change commit (changes.rs's `commit_in` runs them in its transaction; plan/bakim.md BK-40): the
//! project patch's checks and the write.

use super::*;

/// The project patch checked against its own rules: the layers' services, the settings, the networks, the sheet book, the arrays, the dimension sets, the kitchen runs, the constraints and the coordinate system. The settings as they are stored come back for the forms' guard.
pub(super) async fn check_patch(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
    patch: &kentos_contracts::ProjectPatch,
    project: Uuid,
    tree: &[LayerNode],
    srid: i32,
    new_srid: u32,
) -> AppResult<ProjectSettings> {
    // A layer's service names one of the project's connections (docs/adr/0208 §2): checked with the settings after
    // the patch, the stored ones when it brings none.
    if patch.layers.is_some() || patch.settings.is_some() {
        let connections = match &patch.settings {
            Some(s) => s.connections.clone(),
            None => {
                let stored: Value = sqlx::query_scalar(
                    "select settings from kentos.project where tenant_id = $1 and id = $2",
                )
                .bind(access.tenant)
                .bind(project)
                .fetch_one(&mut **tx)
                .await?;
                stored
                    .get("connections")
                    .cloned()
                    .map(serde_json::from_value::<Vec<kentos_contracts::ServiceConnection>>)
                    .transpose()
                    .map_err(|e| {
                        AppError::invalid(format!("Projenin bağlantıları okunamadı: {e}"))
                    })?
                    .unwrap_or_default()
            }
        };
        check_services(tree, &connections)?;
    }
    // The settings as they are, and as the patch leaves them: the forms' permissions and rules
    // (docs/adr/0411 §3).
    let stored_settings: ProjectSettings = {
        let stored: Value = sqlx::query_scalar(
            "select settings from kentos.project where tenant_id = $1 and id = $2",
        )
        .bind(access.tenant)
        .bind(project)
        .fetch_one(&mut **tx)
        .await?;
        serde_json::from_value(stored)
            .map_err(|e| AppError::invalid(format!("Projenin ayarları okunamadı: {e}")))?
    };
    if let Some(settings) = &patch.settings {
        for need in crate::form_guard::settings_needs(&stored_settings, settings) {
            access.require(need)?;
        }
        if let Some((path, why)) = crate::form_guard::settings_problem(settings) {
            return Err(AppError::invalid_at(path, why));
        }
        if let Some(why) = crate::form_guard::releases_problem(&stored_settings, settings) {
            return Err(AppError::invalid_at("project.settings.forms", why));
        }
    }
    // A project's networks keep their rules (docs/adr/0209 §2); the layers they name need not exist.
    if let Some(settings) = &patch.settings {
        check_networks(&settings.networks, "project.settings.networks")?;
        // So does its address data (docs/adr/0229 §2).
        check_address_locators(
            &settings.address_locators,
            "project.settings.addressLocators",
        )?;
        // And the profiles it carries inside its file (docs/adr/0735).
        crate::projects::check_profile_files(
            &settings.profile_files,
            "project.settings.profileFiles",
        )?;
        // A CAD work is a CAD project's (docs/adr/0801).
        crate::projects::check_cad_work(settings, "project.settings.cadWork")?;
    }
    // The sheet book keeps the file format's rules (docs/adr/0251).
    if let Some(Some(sheets)) = &patch.sheets {
        check_sheets(Some(sheets), "project.sheets")?;
    }
    // So do the associative arrays, but for their blocks and objects (docs/adr/0300 §5).
    if let Some(arrays) = &patch.arrays {
        crate::projects::check_arrays(arrays, "project.arrays")?;
    }
    if let Some(sets) = &patch.dimension_sets {
        crate::projects::check_dimension_sets(sets, "project.dimensionSets")?;
    }
    // So do the kitchen runs, but for the objects and walls they name (docs/adr/0727 §5).
    if let Some(runs) = &patch.casework {
        crate::projects::check_casework(runs, "project.casework")?;
    }
    // So do the constraints, but for the objects they name (docs/adr/0336 §3).
    if let Some(set) = &patch.constraints {
        crate::projects::check_constraints(set, "project.constraints")?;
    }
    if new_srid != srid as u32 {
        check_srid(tx, new_srid).await?;
    }
    Ok(stored_settings)
}

/// The objects and the block definitions written, each under its key: what was deleted, the versions given and the events for the journal.
pub(super) async fn write_changes(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
    plan: &[Planned],
    block_plan: &BlockPlan,
    project: Uuid,
    created_version: i64,
    new_srid: u32,
) -> AppResult<(
    Uuid,
    BTreeMap<String, String>,
    Vec<String>,
    Vec<EventFeature>,
    Vec<EventBlock>,
)> {
    // 5. Write.
    let actor = access.actor.user_id;
    let mut versions = BTreeMap::new();
    let mut deleted = Vec::new();
    let mut events = Vec::with_capacity(plan.len());
    for p in plan {
        match (&p.op, &p.stored) {
            (FeatureOp::Delete, _) => {
                sqlx::query("delete from kentos.feature where tenant_id = $1 and project_id = $2 and id = $3")
                    .bind(access.tenant)
                    .bind(project)
                    .bind(p.id)
                    .execute(&mut **tx)
                    .await?;
                deleted.push(p.id.to_string());
                events.push(EventFeature {
                    id: p.id.to_string(),
                    op: FeatureOp::Delete,
                    version: None,
                });
            }
            (op, Some(s)) => {
                let version: i64 = sqlx::query_scalar(
                    "insert into kentos.feature (tenant_id, project_id, id, layer_id, kind, source_kind, srid, geom, cad_definition, properties,
                                                 label, color, symbol, line_weight, label_pins, attachments, look, projection_version, created_by, updated_by, version)
                     values ($1, $2, $3, $4, $5, $6, $7, public.st_geomfromwkb($8, $7), $9, $10, $11, $12, $13, $17, $18, $19, $20, $14, $15, $15, $16)
                     on conflict (tenant_id, project_id, id) do update set
                       layer_id = excluded.layer_id, kind = excluded.kind, source_kind = excluded.source_kind, srid = excluded.srid,
                       geom = excluded.geom, cad_definition = excluded.cad_definition, properties = excluded.properties,
                       label = excluded.label, color = excluded.color, symbol = excluded.symbol, line_weight = excluded.line_weight,
                       label_pins = excluded.label_pins, attachments = excluded.attachments, look = excluded.look,
                       projection_version = excluded.projection_version, updated_by = excluded.updated_by,
                       updated_at = now(), version = kentos.feature.version + 1
                     returning version",
                )
                .bind(access.tenant)
                .bind(project)
                .bind(p.id)
                .bind(&s.layer_id)
                .bind(&s.kind)
                .bind(s.source_kind)
                .bind(new_srid as i32)
                .bind(&s.geom)
                .bind(&s.cad_definition)
                .bind(&s.properties)
                .bind(&s.label)
                .bind(&s.color)
                .bind(&s.symbol)
                .bind(PROJECTION_VERSION)
                .bind(actor)
                .bind(created_version)
                .bind(s.line_weight)
                .bind(&s.label_pins)
                .bind(&s.attachments)
                .bind(&s.look)
                .fetch_one(&mut **tx)
                .await?;
                versions.insert(p.id.to_string(), version.to_string());
                events.push(EventFeature {
                    id: p.id.to_string(),
                    op: *op,
                    version: Some(version.to_string()),
                });
            }
            (_, None) => unreachable!("creates and updates carry an object"),
        }
    }
    // The block definitions, each under its key.
    let mut block_events = Vec::with_capacity(block_plan.changes.len());
    for (id, op, stored) in &block_plan.changes {
        let key = block_key(*id);
        let row = Uuid::from_bytes(id.0);
        match (op, stored) {
            (FeatureOp::Delete, _) => {
                sqlx::query("delete from kentos.block_definition where tenant_id = $1 and project_id = $2 and id = $3")
                    .bind(access.tenant)
                    .bind(project)
                    .bind(row)
                    .execute(&mut **tx)
                    .await?;
                deleted.push(key);
                block_events.push(EventBlock {
                    id: id.to_string(),
                    op: FeatureOp::Delete,
                    version: None,
                });
            }
            (op, Some((name, value))) => {
                let version: i64 = sqlx::query_scalar(
                    "insert into kentos.block_definition (tenant_id, project_id, id, name, definition, version, created_by, updated_by)
                     values ($1, $2, $3, $4, $5, $6, $7, $7)
                     on conflict (tenant_id, project_id, id) do update set
                       name = excluded.name, definition = excluded.definition, updated_by = excluded.updated_by,
                       updated_at = now(), version = kentos.block_definition.version + 1
                     returning version",
                )
                .bind(access.tenant)
                .bind(project)
                .bind(row)
                .bind(name)
                .bind(value)
                .bind(created_version)
                .bind(actor)
                .fetch_one(&mut **tx)
                .await?;
                versions.insert(key, version.to_string());
                block_events.push(EventBlock {
                    id: id.to_string(),
                    op: *op,
                    version: Some(version.to_string()),
                });
            }
            (_, None) => unreachable!("creates and updates carry a definition"),
        }
    }
    Ok((actor, versions, deleted, events, block_events))
}
