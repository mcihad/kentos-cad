//! A record's photo the cloud keeps (docs/adr/0883): an attachment `cloud:<id>` names one of the project's
//! attachments, and a commit that writes one is judged by it. The attachment must be the project's and a photo (PNG or
//! JPEG); a Veri girişi names only the photos it added itself where its record did not hold them before, so a record
//! cannot be made a way to read someone else's photo.

use std::collections::HashMap;

use kentos_contracts::FeatureChange;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::access::ProjectAccess;
use crate::error::{AppError, AppResult};

/// Refuses `changes` when a record they write names a cloud photo that is not the project's photo, or, for a Veri
/// girişi (`entry`), one it newly names that it did not add.
pub(super) async fn check_cloud_photos(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
    changes: &[FeatureChange],
    entry: bool,
) -> AppResult<()> {
    // Each written record's cloud photos, with the change's place.
    let mut named: Vec<(usize, Uuid, String, Uuid)> = Vec::new();
    for (i, c) in changes.iter().enumerate() {
        let (id, entity) = match c {
            FeatureChange::Create { id, entity }
            | FeatureChange::Update { id, entity }
            | FeatureChange::Edit { id, entity, .. } => (id, entity),
            FeatureChange::Delete { .. } => continue,
        };
        let Ok(record) = Uuid::parse_str(id) else {
            continue;
        };
        for a in &entity.base().attachments {
            if let Some(cloud) = a.cloud_id() {
                let Ok(photo) = Uuid::parse_str(cloud) else {
                    return Err(AppError::invalid_at(
                        format!("features[{i}].entity.attachments"),
                        format!("“{}” ekinin bulut kimliği geçersiz: {cloud}", a.name),
                    ));
                };
                named.push((i, record, a.name.clone(), photo));
            }
        }
    }
    if named.is_empty() {
        return Ok(());
    }
    let ids: Vec<Uuid> = named.iter().map(|n| n.3).collect();
    let kept: HashMap<Uuid, (String, Uuid)> = sqlx::query_as::<_, (Uuid, String, Uuid)>(
        "select id, media_type, created_by from kentos.project_attachment
          where tenant_id = $1 and project_id = $2 and id = any($3)",
    )
    .bind(access.tenant)
    .bind(access.project)
    .bind(&ids)
    .fetch_all(&mut **tx)
    .await?
    .into_iter()
    .map(|(id, media, by)| (id, (media, by)))
    .collect();
    // What the records held before: a Veri girişi keeps those, whoever added them.
    let held: HashMap<Uuid, Vec<String>> = if entry {
        let records: Vec<Uuid> = named.iter().map(|n| n.1).collect();
        super::current_copies(tx, access, &records)
            .await?
            .into_iter()
            .map(|(id, r)| {
                let assets = r
                    .entity
                    .base()
                    .attachments
                    .iter()
                    .filter_map(|a| a.cloud_id().map(str::to_owned))
                    .collect();
                (id, assets)
            })
            .collect()
    } else {
        HashMap::new()
    };
    for (i, record, name, photo) in &named {
        let at = format!("features[{i}].entity.attachments");
        let Some((media, by)) = kept.get(photo) else {
            return Err(AppError::invalid_at(
                at,
                format!(
                    "“{name}” eki bulutta bu projenin eki değil (silinmiş ya da başka projenin olabilir). Fotoğrafı yeniden yükleyin."
                ),
            ));
        };
        if !crate::attachments::PHOTOS.contains(&media.as_str()) {
            return Err(AppError::invalid_at(
                at,
                format!(
                    "“{name}” eki fotoğraf değil ({media}); kayda bulutta yalnız PNG ya da JPEG fotoğraf bağlanır."
                ),
            ));
        }
        let before = held
            .get(record)
            .is_some_and(|h| h.contains(&photo.to_string()));
        if entry && !before && *by != access.actor.user_id {
            return Err(AppError::forbidden(format!(
                "“{name}” fotoğrafını siz eklemediniz; Veri girişi kayda yalnız kendi yüklediği fotoğrafı bağlar."
            )));
        }
    }
    Ok(())
}
