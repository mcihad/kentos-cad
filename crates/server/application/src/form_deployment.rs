//! A cloud project's form deployment (docs/adr/0771): who of the Veri girişi uses each published form, and whether a
//! sent record's decision needs another person (dört göz). The server's own record beside the project
//! (`kentos.project.form_deployment`), set whole by `project.forms.deploy` (`forms.publish`) and read by whoever
//! designs or publishes forms.
//!
//! - A Veri girişi outside a form's audience does not have that form: the resolver is built with it withdrawn for
//!   them (`for_caller`), so a layer whose every live form is not theirs is closed to them.
//! - Dört göz is judged with the workflow's steps (changes.rs): the decision on a sent record is not its sender's.

use kentos_contracts::{
    CommandEnvelope, FormDeployment, PROJECT_FORMS_DEPLOY, PROJECT_FORMS_DEPLOY_VERSION,
    ProjectPermission, ProjectSettings,
};
use serde_json::{Value, json};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::access::ProjectAccess;
use crate::changes::{check_target, lock};
use crate::commands::input;
use crate::error::{AppError, AppResult};
use crate::{idempotency, journal};

/// The project's deployment as stored (none set: the default, every form everyone's, no dört göz).
pub(crate) async fn of(
    tx: &mut Transaction<'static, Postgres>,
    tenant: Uuid,
    project: Uuid,
) -> AppResult<FormDeployment> {
    let value: Option<Value> = sqlx::query_scalar(
        "select form_deployment from kentos.project where tenant_id = $1 and id = $2",
    )
    .bind(tenant)
    .bind(project)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(value
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default())
}

/// `settings` as the Veri girişi `access` has them: a form whose audience it is not in is withdrawn for it, so a
/// layer whose every live form is not its own is closed to it (not free, as a layer no form binds is). Anyone else's
/// are as they are.
pub(crate) fn for_caller(
    mut settings: ProjectSettings,
    deployment: &FormDeployment,
    access: &ProjectAccess,
) -> ProjectSettings {
    if access.through_forms() && !deployment.audiences.is_empty() {
        let me = access.actor.user_id.to_string();
        for f in settings.forms.iter_mut().filter(|f| !f.releases.is_empty()) {
            if !deployment.uses(&f.id, &me) {
                f.withdrawn = true;
            }
        }
    }
    settings
}

/// `GET …/projects/{project}/forms/deployment`: the deployment, for whoever designs or publishes forms.
pub async fn read(db: &kentos_postgres::Db, access: &ProjectAccess) -> AppResult<FormDeployment> {
    access.live()?;
    if !access.allows(ProjectPermission::FormsDesign) {
        access.require(ProjectPermission::FormsPublish)?;
    }
    let mut tx = db.scoped(access.scope()).await?;
    let d = of(&mut tx, access.tenant, access.project).await?;
    tx.commit().await?;
    Ok(d)
}

/// `project.forms.deploy` v1: the deployment set whole (`forms.publish`); the forms it names are the project's.
pub async fn deploy(
    db: &kentos_postgres::Db,
    access: &ProjectAccess,
    envelope: CommandEnvelope,
) -> AppResult<FormDeployment> {
    let wanted: FormDeployment = input(
        &envelope,
        PROJECT_FORMS_DEPLOY,
        PROJECT_FORMS_DEPLOY_VERSION,
    )?;
    check_target(&envelope, access)?;
    idempotency::check_key(&envelope)?;
    let text = idempotency::request_text(&envelope);
    let mut tx = db.scoped(access.scope()).await?;
    let now = lock(&mut tx, access).await?;
    if let Some(earlier) =
        idempotency::earlier::<FormDeployment>(&mut tx, &now, &envelope, &text).await?
    {
        tx.commit().await?;
        return Ok(earlier);
    }
    now.writable()?;
    now.require(ProjectPermission::FormsPublish)?;
    if let Some(problem) = wanted.problem() {
        return Err(AppError::invalid_at("audiences", problem));
    }
    let (settings, revision): (Value, i64) = sqlx::query_as(
        "select settings, data_revision from kentos.project where tenant_id = $1 and id = $2",
    )
    .bind(now.tenant)
    .bind(now.project)
    .fetch_one(&mut *tx)
    .await?;
    let settings: ProjectSettings = serde_json::from_value(settings)
        .map_err(|e| AppError::invalid(format!("Projenin ayarları okunamadı: {e}")))?;
    if let Some((i, a)) = wanted
        .audiences
        .iter()
        .enumerate()
        .find(|(_, a)| !settings.forms.iter().any(|f| f.id == a.form))
    {
        return Err(AppError::invalid_at(
            format!("audiences[{i}].form"),
            format!(
                "Projede “{}” kimlikli form yok; formun kimliğini Formlar penceresinden alın.",
                a.form
            ),
        ));
    }
    sqlx::query("update kentos.project set form_deployment = $3 where tenant_id = $1 and id = $2")
        .bind(now.tenant)
        .bind(now.project)
        .bind(serde_json::to_value(&wanted).expect("a deployment serializes"))
        .execute(&mut *tx)
        .await?;
    journal::audit(
        &mut tx,
        &now,
        PROJECT_FORMS_DEPLOY,
        Some(envelope.request_id.as_str()),
        revision,
        json!({
            "fourEyes": wanted.four_eyes,
            "audiences": wanted.audiences.iter().map(|a| json!({ "form": a.form, "people": a.users.len() })).collect::<Vec<_>>(),
        }),
    )
    .await?;
    idempotency::record(&mut tx, &now, &envelope, &text, &wanted).await?;
    tx.commit().await?;
    Ok(wanted)
}

/// The person whose step last moved the record `id` (from the audit rows' steps, docs/adr/0769); none when no step
/// moved it on the server.
pub(crate) async fn last_stepper(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
    id: &str,
) -> AppResult<Option<Uuid>> {
    Ok(sqlx::query_scalar(
        "select actor from kentos.audit_event
          where tenant_id = $1 and project_id = $2 and action = 'project.changes'
            and detail->'steps' @> jsonb_build_array(jsonb_build_object('record', $3::text))
          order by id desc limit 1",
    )
    .bind(access.tenant)
    .bind(access.project)
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?
    .flatten())
}
