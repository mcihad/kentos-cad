//! The drawing objects' PostGIS geometry made anew when its rules change (CLAUDE.md §15, docs/adr/9407 decision
//! 31): a row whose `projection_version` is older than [`PROJECTION_VERSION`] gets its geometry from its source
//! again, a block insert's from its project's blocks. A row whose geometry is its source is the source already; its
//! version number moves alone. The rows' versions stay: their sources did not change. `kentosd migrate` runs it after
//! the schema's migrations.

use kentos_contracts::BlockDefinition;
use kentos_formats::blocks::Placing;
use sqlx::PgPool;
use uuid::Uuid;

use crate::cad::{PROJECTION_VERSION, projected};
use crate::error::{AppError, AppResult};
use crate::projects::{FEATURE_COLUMNS, FeatureRow, record};

/// Rows read and written at a time.
const PAGE: i64 = 1000;

/// What a rebuild did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rebuilt {
    /// Projects with an older row.
    pub projects: u64,
    /// Rows whose geometry was made anew (their definitions the source).
    pub features: u64,
}

/// Makes every older row's geometry anew, a project at a time, each in a transaction of its own under the
/// project's lock (a commit to it waits). `owner`: the owner role's pool, which row-level security does not narrow.
pub async fn rebuild(owner: &PgPool) -> AppResult<Rebuilt> {
    let projects: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "select distinct tenant_id, project_id from kentos.feature where projection_version < $1",
    )
    .bind(PROJECTION_VERSION)
    .fetch_all(owner)
    .await?;
    let mut done = Rebuilt::default();
    for (tenant, project) in projects {
        done.features += rebuild_project(owner, tenant, project).await.map_err(|e| {
            AppError::invalid(format!(
                "{project} projesinin izdüşümü yeniden kurulamadı: {e}"
            ))
        })?;
        done.projects += 1;
    }
    Ok(done)
}

/// One project's older rows; how many definitions' geometry was made anew.
async fn rebuild_project(owner: &PgPool, tenant: Uuid, project: Uuid) -> AppResult<u64> {
    let mut tx = owner.begin().await?;
    sqlx::query("select 1 from kentos.project where tenant_id = $1 and id = $2 for update")
        .bind(tenant)
        .bind(project)
        .fetch_optional(&mut *tx)
        .await?;
    let blocks: Vec<BlockDefinition> = crate::blocks::read(&mut tx, tenant, project, false)
        .await?
        .into_iter()
        .map(|b| b.block)
        .collect();
    let placing = Placing::new(&blocks);
    let (mut after, mut made) = (Uuid::nil(), 0);
    loop {
        let rows: Vec<FeatureRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "select {FEATURE_COLUMNS} from kentos.feature
              where tenant_id = $1 and project_id = $2 and source_kind = 'cad' and projection_version < $3 and id > $4
              order by id limit $5"
        )))
        .bind(tenant)
        .bind(project)
        .bind(PROJECTION_VERSION)
        .bind(after)
        .bind(PAGE)
        .fetch_all(&mut *tx)
        .await?;
        let Some(last) = rows.last() else {
            break;
        };
        after = last.0;
        let mut ids = Vec::with_capacity(rows.len());
        let mut geoms = Vec::with_capacity(rows.len());
        for row in rows {
            ids.push(row.0);
            geoms.push(projected(&record(row)?.entity, &placing));
        }
        made += ids.len() as u64;
        sqlx::query(
            "update kentos.feature f set geom = public.st_geomfromwkb(u.geom, f.srid), projection_version = $5
               from unnest($3::uuid[], $4::bytea[]) as u(id, geom)
              where f.tenant_id = $1 and f.project_id = $2 and f.id = u.id",
        )
        .bind(tenant)
        .bind(project)
        .bind(&ids)
        .bind(&geoms)
        .bind(PROJECTION_VERSION)
        .execute(&mut *tx)
        .await?;
    }
    // A row whose geometry is its source: no rule made it.
    sqlx::query(
        "update kentos.feature set projection_version = $3
          where tenant_id = $1 and project_id = $2 and projection_version < $3",
    )
    .bind(tenant)
    .bind(project)
    .bind(PROJECTION_VERSION)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(made)
}
