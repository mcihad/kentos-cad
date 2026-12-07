//! Projects and reading their objects (CLAUDE.md §15, §21.2). Opening a
//! project reads its metadata first (with the event cursor of that moment),
//! then the objects page by page; events after the cursor fill in whatever
//! changed while the pages were read.
//!
//! Who sees what (docs/adr/0015): a project's own use cases take a
//! [`ProjectAccess`]; the lists are listing.rs. The creator of a project is
//! its owner.
//!
//! A deleted project (in the trash, lifecycle.rs) is left out of the lists
//! and refuses opening (410, `project_deleted`) to those who had access; its
//! rows stay for recovery. An archived one opens read-only.
//!
//! Opening a project (its first page of objects) and creating one mark it in
//! the person's recently used projects (docs/adr/0028).

use kentos_contracts::{
    FeaturePage, FeatureRecord, LayerNode, LayerNodeType, ProjectCreate, ProjectInfo,
    ProjectStorage, ProjectType,
};
use kentos_expression::pushdown::{Dialect, Param};
use kentos_forms::reach::{Caller, Reach};
use kentos_forms::scope::ScopeSql;
use kentos_postgres::Scope;
use serde_json::Value;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::access::{self, ProjectAccess, not_found};
use crate::cad::{Stored, from_stored};
use crate::error::{AppError, AppResult};
use crate::tenancy::{Access, Capability};

pub const PAGE_MAX: i64 = 2000;

/// A leaf layer of the tree and whether it is locked (itself or through a parent group).
pub fn find_layer<'a>(tree: &'a [LayerNode], id: &str) -> Option<(&'a LayerNode, bool)> {
    fn walk<'a>(nodes: &'a [LayerNode], id: &str, locked: bool) -> Option<(&'a LayerNode, bool)> {
        for n in nodes {
            let here = locked || n.locked;
            if n.id == id {
                return Some((n, here));
            }
            if let Some(found) = walk(&n.children, id, here) {
                return Some(found);
            }
        }
        None
    }
    walk(tree, id, false)
}

/// Unique ids, at least one layer, and the active layer is a layer (not a group).
pub fn check_tree(tree: &[LayerNode], active: &str) -> AppResult<()> {
    fn ids<'a>(nodes: &'a [LayerNode], out: &mut Vec<&'a str>) {
        for n in nodes {
            out.push(&n.id);
            ids(&n.children, out);
        }
    }
    let mut all = Vec::new();
    ids(tree, &mut all);
    let count = all.len();
    all.sort_unstable();
    all.dedup();
    if all.len() != count {
        return Err(AppError::invalid(
            "Katman ağacında aynı kimlik birden çok kez var.",
        ));
    }
    snaps(tree)?;
    schemas(tree)?;
    services(tree)?;
    // The layers' time settings and the scenarios (docs/adr/0210 §2), the tree whole.
    if let Some(problem) = kentos_contracts::scenarios_problem(tree) {
        return Err(AppError::invalid(format!("Katman ağacı: {problem}.")));
    }
    // The layers' filters (docs/adr/0211 §2): on a layer with objects, by their rules.
    if let Some(problem) = kentos_contracts::filters_problem(tree) {
        return Err(AppError::invalid(format!("Katman ağacı: {problem}.")));
    }
    // The layers' labelling (docs/adr/0212 §2): on a layer, by its rules.
    if let Some(problem) = kentos_contracts::labels_problem(tree) {
        return Err(AppError::invalid(format!("Katman ağacı: {problem}.")));
    }
    // The layers' actions and cards (docs/adr/0225 §4, §5): on a layer with objects, by their rules.
    if let Some(problem) = kentos_contracts::infos_problem(tree) {
        return Err(AppError::invalid(format!("Katman ağacı: {problem}.")));
    }
    // The layers' compositions (docs/adr/0226 §3, §4): on a layer, a mask into the tree's other layers.
    if let Some(problem) = kentos_contracts::composes_problem(tree) {
        return Err(AppError::invalid(format!("Katman ağacı: {problem}.")));
    }
    match find_layer(tree, active) {
        Some((n, _)) if n.kind == LayerNodeType::Layer => Ok(()),
        _ => Err(AppError::invalid(format!(
            "Etkin katman “{active}” ağaçta bir katman değil."
        ))),
    }
}

/// A layer's own snapping as the KCAD readers take it (docs/adr/0163 §4):
/// on a layer only, exactly one of `off` and a list of known kinds.
fn snaps(nodes: &[LayerNode]) -> AppResult<()> {
    for n in nodes {
        if let Some(snap) = &n.snap {
            if n.kind == LayerNodeType::Group {
                return Err(AppError::invalid(format!(
                    "“{}” bir grup; grubun keneti olmaz, kenet yalnız katmanındır.",
                    n.name
                )));
            }
            if let Some(problem) = snap.problem() {
                return Err(AppError::invalid(format!(
                    "“{}” katmanının keneti: {problem}.",
                    n.name
                )));
            }
        }
        snaps(&n.children)?;
    }
    Ok(())
}

/// A layer's fields as the KCAD readers take them (docs/adr/0199 §1): on a
/// layer only, by their rules (`kentos_contracts::fields_problem`). An empty
/// list is none (the contract does not write one).
fn schemas(nodes: &[LayerNode]) -> AppResult<()> {
    for n in nodes {
        if !n.fields.is_empty() {
            if n.kind == LayerNodeType::Group {
                return Err(AppError::invalid(format!(
                    "“{}” bir grup; grubun alanları olmaz, alanlar yalnız katmanındır.",
                    n.name
                )));
            }
            if let Some(problem) = kentos_contracts::fields_problem(&n.fields) {
                return Err(AppError::invalid(format!(
                    "“{}” katmanının alanları: {problem}",
                    n.name
                )));
            }
        }
        // A layer's indexes (docs/adr/0758 §1), as the KCAD readers take them.
        if !n.indexes.is_empty() {
            if n.kind == LayerNodeType::Group {
                return Err(AppError::invalid(format!(
                    "“{}” bir grup; grubun dizinleri olmaz, dizinler yalnız katmanındır.",
                    n.name
                )));
            }
            if let Some((_, problem)) =
                kentos_contracts::layer_indexes_problem(&n.fields, &n.indexes)
            {
                return Err(AppError::invalid(format!(
                    "“{}” katmanının dizinleri: {problem}",
                    n.name
                )));
            }
        }
        schemas(&n.children)?;
    }
    Ok(())
}

/// A layer's map service and source as the KCAD readers take them
/// (docs/adr/0208 §2, §10): on a layer only, not both, each by its rules.
/// That a connection named is the project's and that no object is on a
/// service layer are the project's whole links (`check_services`).
fn services(nodes: &[LayerNode]) -> AppResult<()> {
    for n in nodes {
        if (n.service.is_some() || n.feed.is_some()) && n.kind == LayerNodeType::Group {
            return Err(AppError::invalid(format!(
                "“{}” bir grup; grubun servisi ve veri kaynağı olmaz, ikisi de yalnız katmanındır.",
                n.name
            )));
        }
        if n.service.is_some() && n.feed.is_some() {
            return Err(AppError::invalid(format!(
                "“{}” katmanı hem servisten çizilir hem nesnelerini bir kaynaktan alır; ikisi birden olmaz.",
                n.name
            )));
        }
        if let Some(problem) = n.service.as_ref().and_then(|s| s.problem()) {
            return Err(AppError::invalid(format!(
                "“{}” katmanının servisi: {problem}",
                n.name
            )));
        }
        if let Some(problem) = n.feed.as_ref().and_then(|f| f.problem()) {
            return Err(AppError::invalid(format!(
                "“{}” katmanının veri kaynağı: {problem}",
                n.name
            )));
        }
        services(&n.children)?;
    }
    Ok(())
}

/// A project's connections and the links of its layers' services
/// (docs/adr/0208 §2): the connections by their rules, a connection named
/// is the project's. Objects are checked as they are written (`writable_layer`).
pub fn check_services(
    tree: &[LayerNode],
    connections: &[kentos_contracts::ServiceConnection],
) -> AppResult<()> {
    if let Some(problem) = kentos_contracts::connections_problem(connections) {
        return Err(AppError::invalid(problem));
    }
    match kentos_contracts::service_links(tree, connections, &[]) {
        Some(fault) => Err(AppError::invalid(format!("{}.", fault.words()))),
        None => Ok(()),
    }
}

/// A project's networks by their rules (docs/adr/0209 §2), as the files' readers and
/// `cad.network.define` check them; a refusal names the field at `path`. The layers a
/// network names need not exist: a missing one is left out when the network is built.
pub fn check_networks(networks: &[kentos_contracts::NetworkDef], path: &str) -> AppResult<()> {
    match kentos_contracts::networks_problem(networks) {
        Some(problem) => Err(AppError::invalid_at(
            path,
            format!("Projenin ağları geçersiz: {problem}."),
        )),
        None => Ok(()),
    }
}

/// A project's address data by its rules (docs/adr/0229 §2), as the files' readers and
/// `cad.addresses.define` check it; a refusal names the field at `path`. The layers a
/// locator names need not exist: a missing one is left out when the locator is built.
pub fn check_address_locators(
    locators: &[kentos_contracts::AddressLocator],
    path: &str,
) -> AppResult<()> {
    match kentos_contracts::address_locators_problem(locators) {
        Some(problem) => Err(AppError::invalid_at(
            path,
            format!("Projenin adres verisi geçersiz: {problem}."),
        )),
        None => Ok(()),
    }
}

/// The data profiles and mappings a project carries inside its file by the file format's rules
/// (docs/adr/0735): the database project's `.kcad` snapshot could not be written otherwise. Their
/// documents are the profile commands' to judge.
pub fn check_profile_files(
    files: &[kentos_contracts::ProjectProfileFile],
    path: &str,
) -> AppResult<()> {
    match kentos_contracts::profile_files_problem(files) {
        Some(problem) => Err(AppError::invalid_at(
            path,
            format!("Projenin taşıdığı profiller geçersiz: {problem}."),
        )),
        None => Ok(()),
    }
}

/// A CAD work is a CAD project's (docs/adr/0801): the file format refuses one on any other project, a CBS one or one
/// whose type is not asked, and so does the server. Like the type, it is not locked here.
pub fn check_cad_work(settings: &kentos_contracts::ProjectSettings, path: &str) -> AppResult<()> {
    if settings.cad_work.is_some()
        && settings.project_type() != Some(kentos_contracts::Workspace::Cad)
    {
        return Err(AppError::invalid_at(
            path,
            "cadWork yalnız CAD projesinin ayarıdır (workspace cad); başka türde ya da türü seçilmemiş projede verilmez.",
        ));
    }
    Ok(())
}

/// A project's associative arrays by the contract's rules but for the blocks
/// and objects they name (`arrays_shape_problem`, docs/adr/0300 §5), refused
/// at their place under `path`; the blocks and objects are the document's.
pub fn check_arrays(arrays: &[kentos_contracts::AssocArray], path: &str) -> AppResult<()> {
    match kentos_contracts::arrays_shape_problem(arrays) {
        Some((fault, why)) => {
            let place = match fault {
                kentos_contracts::ArrayFault::Array(i) => format!("{path}[{i}]"),
                kentos_contracts::ArrayFault::Item(i, k) => format!("{path}[{i}].items[{k}]"),
            };
            Err(AppError::invalid_at(
                place,
                format!("İlişkili dizi: {why}."),
            ))
        }
        None => Ok(()),
    }
}

/// A project's constraints by the contract's rules but for the objects they name (`constraints_problem` without the
/// ids, docs/adr/0336 §3), refused at their place under `path`; the objects are the document's.
pub fn check_constraints(set: &kentos_contracts::ConstraintSet, path: &str) -> AppResult<()> {
    match kentos_contracts::constraints_problem(set, None) {
        Some((at, why)) => {
            let place = match at.split_once('/') {
                Some((part, i)) => format!("{path}.{part}[{i}]"),
                None => format!("{path}.{at}"),
            };
            Err(AppError::invalid_at(place, format!("Kısıtlar: {why}.")))
        }
        None => Ok(()),
    }
}

/// A project's kitchen runs by the contract's rules (`casework_problem`, docs/adr/0727 §5), refused at their place
/// under `path`; the objects and walls they name are the document's.
pub fn check_casework(runs: &[kentos_contracts::CaseworkRecord], path: &str) -> AppResult<()> {
    match kentos_contracts::casework_problem(runs) {
        Some((i, why)) => Err(AppError::invalid_at(format!("{path}[{i}]"), why)),
        None => Ok(()),
    }
}

/// The kitchen runs as a column holds them: none when there are none.
pub(crate) fn casework_value(
    runs: &[kentos_contracts::CaseworkRecord],
) -> AppResult<Option<Value>> {
    if runs.is_empty() {
        return Ok(None);
    }
    Ok(Some(json(&runs)?))
}

/// Architectural dimension recipes are never pruned during transfer: broken hosts remain repairable.
pub fn check_dimension_sets(sets: &[kentos_contracts::DimensionSet], path: &str) -> AppResult<()> {
    if let Some((i, why)) = kentos_contracts::dimension_sets_problem(sets) {
        return Err(AppError::invalid_at(format!("{path}[{i}]"), why));
    }
    Ok(())
}

pub(crate) fn check_dimension_layers(
    sets: &[kentos_contracts::DimensionSet],
    layers: &[LayerNode],
    path: &str,
) -> AppResult<()> {
    for (i, set) in sets.iter().enumerate() {
        if !find_layer(layers, &set.layer_id)
            .is_some_and(|(node, _)| node.kind == LayerNodeType::Layer)
        {
            return Err(AppError::invalid_at(
                format!("{path}[{i}].layerId"),
                "Otomatik ölçünün hedefi projede bir katman olmalı.",
            ));
        }
    }
    Ok(())
}

/// The final feature state of the same transaction must hold every active child.
/// Sources may be missing (a retained broken recipe); active dimensions may not.
pub(crate) async fn check_dimension_members(
    tx: &mut Transaction<'static, Postgres>,
    tenant: Uuid,
    project: Uuid,
    sets: &[kentos_contracts::DimensionSet],
    path: &str,
) -> AppResult<()> {
    let ids: Vec<Uuid> = sets
        .iter()
        .flat_map(|s| s.members.iter().map(|m| Uuid::from_bytes(m.uid.0)))
        .collect();
    if ids.is_empty() {
        return Ok(());
    }
    let found: Vec<(Uuid, Option<Value>)> = sqlx::query_as("select id, cad_definition from kentos.feature where tenant_id = $1 and project_id = $2 and id = any($3) and kind = 'dimension'")
        .bind(tenant).bind(project).bind(&ids).fetch_all(&mut **tx).await?;
    let found: std::collections::HashMap<_, _> = found.into_iter().collect();
    for (i, set) in sets.iter().enumerate() {
        for (k, member) in set.members.iter().enumerate() {
            if !found.contains_key(&Uuid::from_bytes(member.uid.0)) {
                return Err(AppError::invalid_at(
                    format!("{path}[{i}].members[{k}].uid"),
                    "Otomatik ölçünün aktif üyesi aynı işlem sonunda bir ölçü nesnesi olmalı. Tarifi ve üyelerini birlikte gönderin.",
                ));
            }
            let refs: Option<kentos_contracts::DimensionRefs> = found
                .get(&Uuid::from_bytes(member.uid.0))
                .and_then(Option::as_ref)
                .and_then(|definition| definition.get("refs"))
                .cloned()
                .map(serde_json::from_value)
                .transpose()
                .map_err(|e| {
                    AppError::invalid_at(
                        format!("{path}[{i}].members[{k}]"),
                        format!("Ölçünün kaynak başvuruları okunamadı: {e}"),
                    )
                })?;
            let clean = |reference: &Option<kentos_contracts::SubRef>| {
                reference.as_ref().map(|r| {
                    let mut r = r.clone();
                    r.broken = None;
                    r
                })
            };
            if !refs.is_some_and(|refs| {
                clean(&refs.a) == Some(member.a.clone())
                    && clean(&refs.b) == Some(member.b.clone())
                    && refs.c.is_none()
                    && refs.rule.is_none()
            }) {
                return Err(AppError::invalid_at(
                    format!("{path}[{i}].members[{k}]"),
                    "Ölçü üyesinin kaynak başvuruları tarifiyle aynı olmalı.",
                ));
            }
        }
    }
    Ok(())
}

pub(crate) fn dimension_sets_value(
    sets: &[kentos_contracts::DimensionSet],
) -> AppResult<Option<Value>> {
    if sets.is_empty() {
        Ok(None)
    } else {
        Ok(Some(json(&sets)?))
    }
}

/// The constraints as a column holds them: none when there are none.
pub(crate) fn constraints_value(set: &kentos_contracts::ConstraintSet) -> AppResult<Option<Value>> {
    if set.is_empty() {
        return Ok(None);
    }
    Ok(Some(json(set)?))
}

/// The arrays as a column holds them: none when there are none.
pub(crate) fn arrays_value(arrays: &[kentos_contracts::AssocArray]) -> AppResult<Option<Value>> {
    if arrays.is_empty() {
        return Ok(None);
    }
    Ok(Some(json(&arrays)?))
}

/// A project's sheet book by the file format's rules (`sheets_problem`,
/// docs/adr/0251), refused at its place under `path`. The book's own rules
/// are the sheet core's: the clients read it, the server keeps it.
pub fn check_sheets(sheets: Option<&kentos_contracts::ProjectSheets>, path: &str) -> AppResult<()> {
    match sheets.and_then(kentos_contracts::sheets_problem) {
        Some((fault, why)) => {
            let place = match fault {
                kentos_contracts::SheetsFault::Book => format!("{path}.book"),
                kentos_contracts::SheetsFault::Picture(i) => format!("{path}.pictures[{i}].sha256"),
            };
            Err(AppError::invalid_at(place, format!("{fault}: {why}.")))
        }
        None => Ok(()),
    }
}

/// The stored name of a storage mode (`project.storage`, migration 0006).
pub fn storage_name(storage: ProjectStorage) -> &'static str {
    match storage {
        ProjectStorage::Database => "database",
        ProjectStorage::File => "file",
    }
}

/// The storage a project type keeps (docs/adr/9196 §2, CLAUDE.md §25 rule 5), from the modules' shared definition: a
/// CAD type's (`cad`, `architecture`, `zoningPlan`, `landReadjustment`, `subdivision`, `road`) whole project is its
/// file's revisions; a CBS project's is the database's. A type no module has keeps the database's, as before.
pub fn storage_of_type(project_type: ProjectType) -> ProjectStorage {
    match kentos_launch::Module::of_project_type(project_type.name())
        .map(kentos_launch::Module::storage)
    {
        Some(kentos_launch::Storage::File) => ProjectStorage::File,
        Some(kentos_launch::Storage::Database) | None => ProjectStorage::Database,
    }
}

/// The storage a new or converted project of `project_type` is kept in: its type's, asked for or not; the other one is
/// refused with the reason (docs/adr/9196 §2): a CAD type's whole project is its file, a CBS project's data its
/// database.
pub fn check_storage(
    project_type: ProjectType,
    asked: Option<ProjectStorage>,
    path: &str,
) -> AppResult<ProjectStorage> {
    let own = storage_of_type(project_type);
    match asked {
        None => Ok(own),
        Some(storage) if storage == own => Ok(storage),
        Some(ProjectStorage::Database) => Err(AppError::invalid_at(
            path,
            format!(
                "“{}” türündeki bir projenin tamamı proje dosyasındadır; bulutta yalnız dosya revizyonu olarak \
                 saklanır. Saklama biçimini dosya seçin.",
                type_words(project_type)
            ),
        )),
        Some(ProjectStorage::File) => Err(AppError::invalid_at(
            path,
            format!(
                "“{}” türündeki bir projenin verisi veritabanındadır; bulutta yalnız veritabanı projesi olarak \
                 saklanır. Saklama biçimini veritabanı seçin.",
                type_words(project_type)
            ),
        )),
    }
}

/// A project type as Bulut projeleri names it.
pub(crate) fn type_words(project_type: ProjectType) -> &'static str {
    match project_type {
        ProjectType::Cad => "Genel CAD",
        ProjectType::Gis => "CBS",
        ProjectType::LandReadjustment => "18 uygulaması",
        ProjectType::ZoningPlan => "İmar planı",
        ProjectType::Subdivision => "İfraz / tevhit",
        ProjectType::Road => "Yol",
        ProjectType::Architecture => "Mimari",
    }
}

/// A stored storage mode; anything else is the database's (the column's check allows no other).
pub fn storage_of(name: &str) -> ProjectStorage {
    if name == "file" {
        ProjectStorage::File
    } else {
        ProjectStorage::Database
    }
}

pub fn check_name(name: &str) -> AppResult<()> {
    if name.trim().is_empty() || name.len() > 200 {
        return Err(AppError::invalid_at(
            "name",
            "Proje adı boş olamaz ve en çok 200 karakter olabilir.",
        ));
    }
    Ok(())
}

/// Only SRIDs PostGIS knows are accepted (the same catalogue the transformations will use),
/// and 0: a local project's, no coordinate system (PostGIS's “unknown”, docs/adr/0165 §2).
pub async fn check_srid(tx: &mut Transaction<'static, Postgres>, srid: u32) -> AppResult<()> {
    if srid == 0 {
        return Ok(());
    }
    let known: bool =
        sqlx::query_scalar("select exists (select 1 from public.spatial_ref_sys where srid = $1)")
            .bind(srid as i32)
            .fetch_one(&mut **tx)
            .await?;
    if known {
        Ok(())
    } else {
        Err(AppError::invalid(format!(
            "EPSG:{srid} koordinat sistemi tanınmıyor."
        )))
    }
}

fn json<T: serde::Serialize>(v: &T) -> AppResult<Value> {
    serde_json::to_value(v).map_err(|e| AppError::invalid(e.to_string()))
}

pub(crate) fn rfc3339(t: time::OffsetDateTime) -> String {
    t.format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}

/// The project an earlier create with this key made (the actor's own creates only).
async fn created_with(
    tx: &mut Transaction<'static, Postgres>,
    access: &Access,
    key: &str,
) -> AppResult<Option<Uuid>> {
    Ok(sqlx::query_scalar(
        "select project_id from kentos.command_log where tenant_id = $1 and idempotency_key = $2 and command_name = 'project.create' and actor = $3",
    )
    .bind(access.tenant)
    .bind(key)
    .bind(access.actor.user_id)
    .fetch_optional(&mut **tx)
    .await?)
}

/// Marks the project in scope as opened by the caller now (their recently used projects).
pub(crate) async fn opened(
    tx: &mut Transaction<'static, Postgres>,
    tenant: Uuid,
    project: Uuid,
    user: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "insert into kentos.project_recent (tenant_id, project_id, user_id) values ($1, $2, $3)
         on conflict (tenant_id, project_id, user_id) do update set opened_at = now()",
    )
    .bind(tenant)
    .bind(project)
    .bind(user)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Opens a new, empty project owned by its creator, with its catalog
/// metadata (docs/adr/0028); `idempotency_key` makes a retried create return
/// the same project, also when two copies of the request arrive at once.
pub async fn create(
    db: &kentos_postgres::Db,
    access: &Access,
    input: ProjectCreate,
    idempotency_key: Option<&str>,
) -> AppResult<ProjectInfo> {
    access.require(Capability::ProjectCreate)?;
    check_name(&input.name)?;
    check_tree(&input.layers, &input.active_layer)?;
    check_services(&input.layers, &input.settings.connections)?;
    check_networks(&input.settings.networks, "settings.networks")?;
    check_address_locators(&input.settings.address_locators, "settings.addressLocators")?;
    check_profile_files(&input.settings.profile_files, "settings.profileFiles")?;
    check_cad_work(&input.settings, "settings.cadWork")?;
    check_sheets(input.sheets.as_ref(), "sheets")?;
    check_arrays(&input.arrays, "arrays")?;
    check_constraints(&input.constraints, "constraints")?;
    check_dimension_sets(&input.dimension_sets, "dimensionSets")?;
    check_dimension_layers(&input.dimension_sets, &input.layers, "dimensionSets")?;
    check_casework(&input.casework, "casework")?;
    if input
        .dimension_sets
        .iter()
        .any(|set| !set.members.is_empty())
    {
        return Err(AppError::invalid_at(
            "dimensionSets",
            "Yeni proje henüz üye nesne içermez. Mimari ölçü dizilerini çizimin içeriğiyle aynı içe aktarma işleminde veya project.changes v2 ile gönderin.",
        ));
    }
    let description =
        crate::catalog::check_description(input.description.as_deref().unwrap_or(""))?;
    let tags = crate::catalog::normalize_tags(input.tags.as_deref().unwrap_or(&[]))?;
    let project_type = input.project_type.unwrap_or_default();
    // A CAD type's whole project is its file (docs/adr/9196 §2): kept as one unless asked otherwise, refused in the
    // database.
    let storage = check_storage(project_type, input.storage, "storage")?;
    let id = Uuid::now_v7();
    // The new project is in scope from the start: its audit and command log rows belong to it.
    let mut tx = db
        .scoped(Scope {
            project: Some(id),
            ..access.scope()
        })
        .await?;
    if let Some(key) = idempotency_key
        && let Some(earlier) = created_with(&mut tx, access, key).await?
    {
        tx.commit().await?;
        return info(
            db,
            &access::project(db, &access.actor, access.tenant, earlier).await?,
        )
        .await;
    }
    check_srid(&mut tx, input.settings.srid).await?;
    sqlx::query(
        "insert into kentos.project (tenant_id, id, name, srid, settings, layers, active_layer, origin_x, origin_y, home_view, styles, created_by, owner_user_id,
                                     description, project_type, tags, storage, sheets, arrays, constraints, dimension_sets, casework)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21)",
    )
    .bind(access.tenant)
    .bind(id)
    .bind(input.name.trim())
    .bind(input.settings.srid as i32)
    .bind(json(&input.settings)?)
    .bind(json(&input.layers)?)
    .bind(&input.active_layer)
    .bind(input.origin.x)
    .bind(input.origin.y)
    .bind(input.home_view.map(|b| json(&b)).transpose()?)
    .bind(json(&input.styles)?)
    .bind(access.actor.user_id)
    .bind(&description)
    .bind(project_type.name())
    .bind(&tags)
    .bind(storage_name(storage))
    .bind(input.sheets.as_ref().map(json).transpose()?)
    .bind(arrays_value(&input.arrays)?)
    .bind(constraints_value(&input.constraints)?)
    .bind(dimension_sets_value(&input.dimension_sets)?)
    .bind(casework_value(&input.casework)?)
    .execute(&mut *tx)
    .await?;
    sqlx::query("insert into kentos.audit_event (tenant_id, project_id, actor, action, detail) values ($1, $2, $3, 'project.create', $4)")
        .bind(access.tenant)
        .bind(id)
        .bind(access.actor.user_id)
        .bind(serde_json::json!({
            "name": input.name.trim(),
            "projectType": project_type.name(),
            "storage": storage_name(storage),
        }))
        .execute(&mut *tx)
        .await?;
    opened(&mut tx, access.tenant, id, access.actor.user_id).await?;
    if let Some(key) = idempotency_key {
        let logged = sqlx::query(
            "insert into kentos.command_log (tenant_id, idempotency_key, project_id, command_name, request_hash, response, actor)
             values ($1, $2, $3, 'project.create', public.digest($4, 'sha256'), '{}'::jsonb, $5)",
        )
        .bind(access.tenant)
        .bind(key)
        .bind(id)
        .bind(&input.name)
        .bind(access.actor.user_id)
        .execute(&mut *tx)
        .await;
        match logged {
            Ok(_) => {}
            // The same create arrived twice at once and the other copy won: nothing of this one stays; answer with its project.
            Err(sqlx::Error::Database(d)) if d.code().as_deref() == Some("23505") => {
                drop(tx);
                let mut tx = db.scoped(access.scope()).await?;
                let earlier = created_with(&mut tx, access, key).await?;
                tx.commit().await?;
                let Some(earlier) = earlier else {
                    return Err(AppError::invalid(
                        "Bu idempotency anahtarı başka bir istek için kullanılmış; her isteğe yeni bir anahtar verin.",
                    ));
                };
                return info(
                    db,
                    &access::project(db, &access.actor, access.tenant, earlier).await?,
                )
                .await;
            }
            Err(e) => return Err(e.into()),
        }
    }
    tx.commit().await?;
    info(
        db,
        &access::project(db, &access.actor, access.tenant, id).await?,
    )
    .await
}

/// The refusal for a deleted project (in the trash), the same wherever it is asked for.
pub(crate) fn gone(name: &str) -> AppError {
    AppError::deleted(format!(
        "“{name}” projesi silindi (çöp kutusunda); açılamaz ve değiştirilemez. Proje sahibi ya da kurum yöneticisi onu çöp kutusundan geri yükleyebilir."
    ))
}

type ProjectRow = (
    String,
    Value,
    Value,
    String,
    f64,
    f64,
    Option<Value>,
    Value,
    i64,
    i64,
    i64,
    i64,
    bool,
    String,
    Option<Value>,
    Value,
);

/// A project's metadata, object count and the event cursor of this moment:
/// the newest event's, or the log's horizon once old events were removed
/// (never below it, or a client would be sent to reopen again and again).
/// Counted only after the access check, inside the project's scope.
pub async fn info(db: &kentos_postgres::Db, access: &ProjectAccess) -> AppResult<ProjectInfo> {
    access.live()?;
    let mut tx = db.scoped(access.scope()).await?;
    let row: Option<ProjectRow> = sqlx::query_as(
        "select p.name, p.settings, p.layers, p.active_layer, p.origin_x, p.origin_y, p.home_view, p.styles, p.meta_version, p.data_revision,
                (select count(*) from kentos.feature f where f.tenant_id = p.tenant_id and f.project_id = p.id),
                greatest(coalesce((select max(seq) from kentos.outbox_event o where o.tenant_id = p.tenant_id and o.project_id = p.id), 0),
                         coalesce((select pruned_through from kentos.outbox_horizon h where h.tenant_id = p.tenant_id and h.project_id = p.id), 0)),
                p.deleted_at is not null, p.storage, p.sheets,
                jsonb_build_object('arrays', p.arrays, 'constraints', p.constraints, 'dimensionSets', p.dimension_sets,
                                   'casework', p.casework)
           from kentos.project p where p.tenant_id = $1 and p.id = $2",
    )
    .bind(access.tenant)
    .bind(access.project)
    .fetch_optional(&mut *tx)
    .await?;
    // Its block definitions, in the same moment (docs/adr/0144 §5).
    let blocks = crate::blocks::read(&mut tx, access.tenant, access.project, false).await?;
    // A Veri girişi counts only the records in its reach (docs/adr/0539): the others are not there.
    let reached = match reading_for(&mut tx, access).await? {
        Some(reading) if reading.narrows() => Some(reached_count(&mut tx, access, &reading).await?),
        _ => None,
    };
    tx.commit().await?;
    let (
        name,
        settings,
        layers,
        active_layer,
        ox,
        oy,
        home,
        styles,
        meta,
        rev,
        count,
        cursor,
        deleted,
        storage,
        sheets,
        mut meta_parts,
    ) = row.ok_or_else(not_found)?;
    // The arrays and the constraints, read as one object (a row of sixteen columns at most).
    let part =
        |name: &str, parts: &mut Value| Some(parts.get_mut(name)?.take()).filter(|v| !v.is_null());
    let arrays = part("arrays", &mut meta_parts);
    let constraints = part("constraints", &mut meta_parts);
    let dimension_sets = part("dimensionSets", &mut meta_parts);
    let casework = part("casework", &mut meta_parts);
    if deleted {
        return Err(gone(&name));
    }
    let bad = |e: serde_json::Error| AppError::invalid(format!("Proje kaydı okunamadı: {e}"));
    let mut settings: kentos_contracts::ProjectSettings =
        serde_json::from_value(settings).map_err(bad)?;
    let mut sheets: Option<kentos_contracts::ProjectSheets> = sheets
        .map(serde_json::from_value)
        .transpose()
        .map_err(bad)?;
    // The künye's personal particulars only to whoever works on the objects (docs/adr/8100).
    if !access.sees_particulars() {
        settings.cut_particulars();
        if let Some(sheets) = sheets.as_mut() {
            sheets.cut_particulars();
        }
    }
    Ok(ProjectInfo {
        blocks: crate::blocks::records(blocks),
        id: access.project.to_string(),
        tenant_id: access.tenant.to_string(),
        tenant_name: access.tenant_name.clone(),
        tenant_kind: access.tenant_kind,
        access: access.view(),
        state: access.state(),
        name,
        settings,
        origin: kentos_contracts::Vec2 { x: ox, y: oy },
        home_view: home.map(serde_json::from_value).transpose().map_err(bad)?,
        layers: serde_json::from_value(layers).map_err(bad)?,
        active_layer,
        styles: serde_json::from_value(styles).map_err(bad)?,
        sheets,
        arrays: arrays
            .map(serde_json::from_value)
            .transpose()
            .map_err(bad)?
            .unwrap_or_default(),
        constraints: constraints
            .map(serde_json::from_value)
            .transpose()
            .map_err(bad)?
            .unwrap_or_default(),
        dimension_sets: dimension_sets
            .map(serde_json::from_value)
            .transpose()
            .map_err(bad)?
            .unwrap_or_default(),
        casework: casework
            .map(serde_json::from_value)
            .transpose()
            .map_err(bad)?
            .unwrap_or_default(),
        meta_version: meta.to_string(),
        data_revision: rev.to_string(),
        feature_count: reached.unwrap_or(count).to_string(),
        event_cursor: cursor.to_string(),
        storage: storage_of(&storage),
    })
}

pub(crate) type FeatureRow = (
    Uuid,
    i64,
    String,
    String,
    String,
    Option<Vec<u8>>,
    Option<Value>,
    Value,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<f64>,
    Option<Value>,
    Option<Value>,
    Option<Value>,
);

/// A stored object's columns, as [`record`] reads them. The geometry's bytes only where it is the source: a CAD object's
/// stored geometry is its projection, made again from its definition, and is not read (plan/geometri.md GM-55; on
/// 200 000 objects half of them CAD circles, 24% less time and 112 MB less read).
pub(crate) const FEATURE_COLUMNS: &str = "id, version, layer_id, kind, source_kind, case when source_kind = 'geom' then public.st_asbinary(geom) end, cad_definition, properties, label, color, symbol, line_weight, label_pins, attachments, look";

pub(crate) fn record(
    (
        id,
        version,
        layer_id,
        kind,
        source_kind,
        geom,
        cad_definition,
        properties,
        label,
        color,
        symbol,
        line_weight,
        label_pins,
        attachments,
        look,
    ): FeatureRow,
) -> AppResult<FeatureRecord> {
    let source_kind = if source_kind == "geom" { "geom" } else { "cad" };
    let stored = Stored {
        layer_id,
        kind,
        source_kind,
        geom,
        cad_definition,
        properties,
        label,
        color,
        symbol,
        line_weight,
        label_pins,
        attachments,
        look,
    };
    let entity = from_stored(&stored)
        .map_err(|e| AppError::invalid(format!("Nesne {id} okunamadı: {e}")))?;
    Ok(FeatureRecord {
        id: id.to_string(),
        version: version.to_string(),
        entity,
    })
}

/// What a caller reads of the records, from the one resolver (docs/adr/0411 §6, 0539, 0550): the
/// fields its forms show and mark, the records they reach.
pub(crate) struct Reading {
    pub reach: Reach,
    tree: Vec<LayerNode>,
}

impl Reading {
    /// Whether any layer's records are narrowed for the caller.
    pub fn narrows(&self) -> bool {
        self.reach.narrows_rows()
    }

    /// The layers whose records are narrowed: a scope's, or a layer whose forms are all withdrawn.
    pub fn scoped_layers(&self) -> Vec<String> {
        self.reach.limited_layers()
    }

    /// Whether a stored object is within reach.
    pub fn sees(&self, r: &FeatureRecord) -> bool {
        crate::form_guard::in_reach(&self.reach, &self.tree, &r.entity, &r.id)
    }
}

/// The reach of `access` over the project's records, for any caller (docs/adr/0550): its class from its
/// permissions, its forms, layers and `@` values from the project as it is now.
pub(crate) async fn reading_of(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
) -> AppResult<Reading> {
    let (name, settings, layers, deployment): (String, Value, Value, Value) = sqlx::query_as(
        "select name, settings, layers, form_deployment from kentos.project where tenant_id = $1 and id = $2",
    )
    .bind(access.tenant)
    .bind(access.project)
    .fetch_one(&mut **tx)
    .await?;
    let settings: kentos_contracts::ProjectSettings = serde_json::from_value(settings)
        .map_err(|e| AppError::invalid(format!("Projenin ayarları okunamadı: {e}")))?;
    // A Veri girişi has only the forms whose audience it is in (docs/adr/0884).
    let deployment = serde_json::from_value(deployment).unwrap_or_default();
    let settings = crate::form_deployment::for_caller(settings, &deployment, access);
    let tree: Vec<LayerNode> = serde_json::from_value(layers)
        .map_err(|e| AppError::invalid(format!("Proje katmanları okunamadı: {e}")))?;
    let variables = crate::form_guard::variables_for(&name, &settings, &access.actor);
    let reach = crate::form_guard::reach_with(&settings, &tree, &variables, caller_of(access));
    Ok(Reading { reach, tree })
}

/// The class of caller a project role is for the resolver (docs/adr/0550 §1): a Veri girişi reads
/// through forms alone; whoever designs forms takes whole copies; anyone else reads every record.
pub(crate) fn caller_of(access: &ProjectAccess) -> Caller {
    Caller {
        through_forms: access.through_forms(),
        designs: access.allows(kentos_contracts::ProjectPermission::FormsDesign),
    }
}

/// What a duplicate, a restore or a conversion starts from is a stored copy taken whole into a new project: whoever
/// may not take every field starts none of them (docs/adr/0550 §3), since the new project would lack the values for
/// good. Fine while no form marks a field `redact`, and for whoever designs forms. A revision or a checkpoint itself
/// is downloaded cut instead (`stored_copy`, docs/adr/0743 §7).
pub(crate) async fn require_whole_copy(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
) -> AppResult<()> {
    if reading_of(tx, access).await?.reach.whole_copy_ok() {
        return Ok(());
    }
    Err(AppError::forbidden(
        "Bu projede formların “örneklerde gizle” dediği alanlar var; projeyi çoğaltmak, geri yüklemek ya da dönüştürmek yeni projeye bütün değerleri taşır ve yalnız form tasarlayanlara açıktır. Güncel hâlini ya da bir revizyonu indirebilirsiniz: gizli alanlar kesilmiş gelir.",
    ))
}

/// A stored copy taken whole (an export job's file, a file into a dossier) for `access` (docs/adr/8100): refused when
/// the caller reads the künye's personal particulars cut and the copy carries any, read from its bytes as they are. A
/// revision or a checkpoint downloaded is cut instead (`stored_copy`). The file is left at its start.
pub(crate) async fn require_particulars(
    access: &ProjectAccess,
    file: &mut tokio::fs::File,
) -> AppResult<()> {
    use tokio::io::{AsyncReadExt as _, AsyncSeekExt as _};
    if access.sees_particulars() {
        return Ok(());
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .await
        .map_err(AppError::Storage)?;
    file.seek(std::io::SeekFrom::Start(0))
        .await
        .map_err(AppError::Storage)?;
    let _turn = crate::files::verifying()
        .acquire()
        .await
        .map_err(|e| AppError::Storage(std::io::Error::other(e)))?;
    let carries = tokio::task::spawn_blocking(move || {
        kentos_kcad::decode(&bytes).map(|doc| {
            doc.settings.has_particulars()
                || doc.sheets.as_ref().is_some_and(|s| s.has_particulars())
        })
    })
    .await
    .map_err(|e| AppError::Storage(std::io::Error::other(e)))?
    .map_err(|e| AppError::invalid(format!("Saklanan kopya okunamadı: {}", e.message)))?;
    if carries {
        return Err(AppError::forbidden(format!(
            "“{}” projesinin saklanan bu kopyası künyenin kişisel bilgilerini (yapı sahibi, müellif, sicil …) taşır; \
             olduğu gibi saklandığı için kesilemez ve yalnız projenin nesnelerini yazabilenlere verilir; proje sahibinden \
             Düzenleyici rolü isteyin.",
            access.name
        )));
    }
    Ok(())
}

/// How `access` reads the objects when forms narrow it: a Veri girişi's reading; none for anyone else,
/// who reads every record and every field.
pub(crate) async fn reading_for(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
) -> AppResult<Option<Reading>> {
    if !access.through_forms() {
        return Ok(None);
    }
    Ok(Some(reading_of(tx, access).await?))
}

/// The ids of the records of the narrowed layers a Veri girişi reaches: the others' are all of them.
pub(crate) async fn reached_ids(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
    reading: &Reading,
) -> AppResult<Vec<Uuid>> {
    let (sql, params) = reached_condition(reading);
    if sql.is_empty() {
        return Ok(Vec::new());
    }
    let text = format!(
        "select {FEATURE_COLUMNS} from kentos.feature where tenant_id = $1 and project_id = $2 and ({sql})"
    );
    let mut query = sqlx::query_as::<_, FeatureRow>(sqlx::AssertSqlSafe(text))
        .bind(access.tenant)
        .bind(access.project);
    for p in params {
        query = match p {
            ScopeParam::Layers(l) => query.bind(l),
            ScopeParam::Pushed(Param::Text(t)) => query.bind(t),
            ScopeParam::Pushed(Param::Number(x)) => query.bind(x),
        };
    }
    let rows = query.fetch_all(&mut **tx).await?;
    let mut seen = Vec::new();
    for row in rows {
        let r = record(row)?;
        if reading.sees(&r) {
            seen.push(Uuid::parse_str(&r.id).expect("stored ids are UUIDs"));
        }
    }
    Ok(seen)
}

/// A value [`reached_condition`] binds after the tenant and the project.
enum ScopeParam {
    Layers(Vec<String>),
    Pushed(Param),
}

/// The condition the scoped layers' rows are read with (docs/adr/0649 §1): a layer whose scope has a part
/// the database can check is read with it (`layer_id = $n and …`), one whose scope has none is read whole,
/// one that reaches nothing is not read. The rows read are judged again with the scope, so the SQL only
/// has to keep every row within reach. Empty: no row is read. Its placeholders start at `$3`.
fn reached_condition(reading: &Reading) -> (String, Vec<ScopeParam>) {
    let column = |name: &str| format!("(properties->>'{}')", name.replace('\'', "''"));
    let mut whole = Vec::new();
    let mut parts = Vec::new();
    let mut pushed: Vec<Param> = Vec::new();
    for layer in reading.scoped_layers() {
        // `$3` is the layers read whole; a pushed layer binds its id, then its scope's values.
        let at = 4 + pushed.len();
        match reading
            .reach
            .scope_sql(&layer, &column, Dialect::Postgres, at)
        {
            Some(ScopeSql::Nothing) => {}
            Some(ScopeSql::Where(p)) => {
                parts.push(format!("(layer_id = ${at} and {})", p.sql));
                pushed.push(Param::Text(layer));
                pushed.extend(p.params);
            }
            None | Some(ScopeSql::Judge) => whole.push(layer),
        }
    }
    if whole.is_empty() && parts.is_empty() {
        return (String::new(), Vec::new());
    }
    let mut sql = "layer_id = any($3)".to_owned();
    for p in parts {
        sql.push_str(" or ");
        sql.push_str(&p);
    }
    let mut params = vec![ScopeParam::Layers(whole)];
    params.extend(pushed.into_iter().map(ScopeParam::Pushed));
    (sql, params)
}

/// How many objects a narrowed Veri girişi reads: the unscoped layers' counted, the scoped ones'
/// read and judged.
async fn reached_count(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
    reading: &Reading,
) -> AppResult<i64> {
    let scoped = reading.scoped_layers();
    let others: i64 = sqlx::query_scalar(
        "select count(*) from kentos.feature where tenant_id = $1 and project_id = $2 and layer_id <> all($3)",
    )
    .bind(access.tenant)
    .bind(access.project)
    .bind(&scoped)
    .fetch_one(&mut **tx)
    .await?;
    Ok(others + reached_ids(tx, access, reading).await?.len() as i64)
}

/// `records` as `access` reads them: a Veri girişi's through its forms (docs/adr/0411 §6), the records
/// out of its forms' reach left out as if they were not there (docs/adr/0539, 0550).
pub(crate) fn as_read(
    records: Vec<FeatureRecord>,
    reading: Option<&Reading>,
) -> Vec<FeatureRecord> {
    match reading {
        None => records,
        Some(reading) => records
            .into_iter()
            .filter(|r| reading.sees(r))
            .map(|mut r| {
                r.entity = crate::form_guard::projected(r.entity, &reading.reach);
                r
            })
            .collect(),
    }
}

/// The project in scope, still visible to the caller and not deleted: 404
/// when they lost their role since the access check, 410 when it was deleted.
async fn live_project(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
) -> AppResult<()> {
    let row: Option<(String, bool)> = sqlx::query_as(
        "select name, deleted_at is not null from kentos.project where tenant_id = $1 and id = $2",
    )
    .bind(access.tenant)
    .bind(access.project)
    .fetch_optional(&mut **tx)
    .await?;
    match row {
        None => Err(not_found()),
        Some((name, true)) => Err(gone(&name)),
        Some(_) => Ok(()),
    }
}

/// Objects in id order after `after`, at most `limit` (≤ 2 000). The first
/// page is opening the project: it goes to the caller's recently used ones.
pub async fn features(
    db: &kentos_postgres::Db,
    access: &ProjectAccess,
    after: Option<Uuid>,
    limit: i64,
) -> AppResult<FeaturePage> {
    access.live()?;
    let limit = limit.clamp(1, PAGE_MAX);
    let mut tx = db.scoped(access.scope()).await?;
    live_project(&mut tx, access).await?;
    if after.is_none() {
        opened(&mut tx, access.tenant, access.project, access.actor.user_id).await?;
    }
    let reading = reading_for(&mut tx, access).await?;
    // The first page says how the caller reads the layers (docs/adr/9194): with the reading that cuts the records, or,
    // for one who reads every field, the project's own.
    let layers = match (after, reading.as_ref()) {
        (Some(_), _) => Vec::new(),
        (None, Some(r)) => crate::form_guard::layers_read(&r.tree, &r.reach),
        (None, None) => {
            let r = reading_of(&mut tx, access).await?;
            crate::form_guard::layers_read(&r.tree, &r.reach)
        }
    };
    let (features, next) = match reading.as_ref().filter(|r| r.narrows()) {
        Some(reading) => reached_page(&mut tx, access, reading, after, limit).await?,
        None => {
            let rows: Vec<FeatureRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
                "select {FEATURE_COLUMNS} from kentos.feature where tenant_id = $1 and project_id = $2 and id > $3 order by id limit $4"
            )))
            .bind(access.tenant)
            .bind(access.project)
            .bind(after.unwrap_or(Uuid::nil()))
            .bind(limit + 1)
            .fetch_all(&mut *tx)
            .await?;
            let more = rows.len() as i64 > limit;
            let features: Vec<FeatureRecord> = rows
                .into_iter()
                .take(limit as usize)
                .map(record)
                .collect::<AppResult<_>>()?;
            let next = more
                .then(|| features.last().map(|f| f.id.clone()))
                .flatten();
            (features, next)
        }
    };
    tx.commit().await?;
    let features = as_read(features, reading.as_ref());
    Ok(FeaturePage {
        features,
        next,
        layers,
    })
}

/// A page of a Veri girişi whose forms narrow its records (docs/adr/0738 §2): in id order after `after`, the
/// rows of the layers it reads whole and those its scopes keep in the database (docs/adr/0649 §1), each judged
/// with the scopes, read on until `limit` are within reach or none is left. The page is full but for the last;
/// its cursor is the last record given, never one out of reach, and is given only when one within reach follows.
async fn reached_page(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
    reading: &Reading,
    after: Option<Uuid>,
    limit: i64,
) -> AppResult<(Vec<FeatureRecord>, Option<String>)> {
    let (condition, params) = reached_condition(reading);
    let scoped = reading.scoped_layers();
    // The condition binds `$3` on; the narrowed layers, the cursor and the size come after it.
    let at = 3 + params.len();
    let narrowed = if condition.is_empty() {
        "false".to_owned()
    } else {
        condition
    };
    let text = format!(
        "select {FEATURE_COLUMNS} from kentos.feature where tenant_id = $1 and project_id = $2 \
         and (layer_id <> all(${at}) or ({narrowed})) and id > ${} order by id limit ${}",
        at + 1,
        at + 2
    );
    let mut given: Vec<FeatureRecord> = Vec::new();
    let mut from = after.unwrap_or(Uuid::nil());
    loop {
        let mut query = sqlx::query_as::<_, FeatureRow>(sqlx::AssertSqlSafe(text.clone()))
            .bind(access.tenant)
            .bind(access.project);
        for p in &params {
            query = match p {
                ScopeParam::Layers(l) => query.bind(l.clone()),
                ScopeParam::Pushed(Param::Text(t)) => query.bind(t.clone()),
                ScopeParam::Pushed(Param::Number(x)) => query.bind(*x),
            };
        }
        let rows = query
            .bind(scoped.clone())
            .bind(from)
            .bind(limit + 1)
            .fetch_all(&mut **tx)
            .await?;
        let read = rows.len() as i64;
        for row in rows {
            let r = record(row)?;
            from = Uuid::parse_str(&r.id).expect("stored ids are UUIDs");
            if reading.sees(&r) {
                given.push(r);
                if given.len() as i64 > limit {
                    break;
                }
            }
        }
        if given.len() as i64 > limit || read <= limit {
            break;
        }
    }
    let next = (given.len() as i64 > limit).then(|| given[limit as usize - 1].id.clone());
    given.truncate(limit as usize);
    Ok((given, next))
}

/// The current copies of some objects (after an event says they changed); missing ones are left out.
pub async fn features_by_id(
    db: &kentos_postgres::Db,
    access: &ProjectAccess,
    ids: &[Uuid],
) -> AppResult<Vec<FeatureRecord>> {
    access.live()?;
    if ids.len() as i64 > PAGE_MAX {
        return Err(AppError::invalid(format!(
            "Bir istekte en çok {PAGE_MAX} nesne istenebilir."
        )));
    }
    let mut tx = db.scoped(access.scope()).await?;
    live_project(&mut tx, access).await?;
    let rows: Vec<FeatureRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {FEATURE_COLUMNS} from kentos.feature where tenant_id = $1 and project_id = $2 and id = any($3) order by id"
    )))
    .bind(access.tenant)
    .bind(access.project)
    .bind(ids)
    .fetch_all(&mut *tx)
    .await?;
    let reading = reading_for(&mut tx, access).await?;
    tx.commit().await?;
    let records = rows
        .into_iter()
        .map(record)
        .collect::<AppResult<Vec<_>>>()?;
    Ok(as_read(records, reading.as_ref()))
}

#[cfg(test)]
mod tests {
    use kentos_contracts::{LayerSnap, LayerStyle, LineType};

    use super::*;

    fn node(
        id: &str,
        kind: LayerNodeType,
        snap: Option<LayerSnap>,
        children: Vec<LayerNode>,
    ) -> LayerNode {
        LayerNode {
            mobile: None,
            source_crs: None,
            geometry: None,
            table_styles: Vec::new(),
            subtypes: None,
            contingents: Vec::new(),
            frozen: None,
            plot: None,
            id: id.to_owned(),
            name: id.to_owned(),
            kind,
            visible: true,
            locked: false,
            expanded: true,
            style: LayerStyle {
                line_pattern: None,
                color: "fg".to_owned(),
                line_type: LineType::Continuous,
                line_weight: 0.25,
                fill: None,
                point: None,
                label: None,
                pick_interior: None,
                renderer: None,
                labels: None,
            },
            children,
            snap,
            fields: Vec::new(),
            service: None,
            data: None,
            feed: None,
            time: None,
            scenario: None,
            replaces: None,
            actions: Vec::new(),
            card: None,
            compose: None,
            filter: None,
            rules: Vec::new(),
            indexes: Vec::new(),
            dataset: None,
            derivation: None,
            class_counts: None,
            origin: None,
        }
    }

    /// A layer's own snapping is checked as the files' readers check it (docs/adr/0163 §4).
    #[test]
    fn a_layers_snapping_is_one_of_off_and_known_kinds_on_a_layer() {
        let off = || {
            Some(LayerSnap {
                off: true,
                kinds: None,
            })
        };
        let kinds = |k: &[&str]| {
            Some(LayerSnap {
                off: false,
                kinds: Some(k.iter().map(|s| (*s).to_owned()).collect()),
            })
        };
        let tree = |snap| vec![node("a", LayerNodeType::Layer, snap, Vec::new())];
        assert!(check_tree(&tree(off()), "a").is_ok());
        assert!(check_tree(&tree(kinds(&["endpoint", "grid"])), "a").is_ok());
        for bad in [
            kinds(&[]),
            kinds(&["quadrant"]),
            kinds(&["endpoint", "endpoint"]),
            Some(LayerSnap {
                off: true,
                kinds: Some(vec!["node".to_owned()]),
            }),
            Some(LayerSnap::default()),
        ] {
            assert!(check_tree(&tree(bad.clone()), "a").is_err(), "{bad:?}");
        }
        let group = vec![node(
            "g",
            LayerNodeType::Group,
            off(),
            vec![node("a", LayerNodeType::Layer, None, Vec::new())],
        )];
        assert!(check_tree(&group, "a").is_err(), "a group keeps none");
    }

    /// A layer's time setting and the scenarios are checked as the files' readers check them (docs/adr/0210 §2).
    #[test]
    fn times_and_scenarios_keep_their_rules_in_the_tree() {
        use kentos_contracts::{LayerTime, ScenarioInfo};
        let time = |start: &str, end: Option<&str>| LayerTime {
            start: start.to_owned(),
            end: end.map(str::to_owned),
            key: None,
            cumulative: false,
            recorded_start: None,
            recorded_end: None,
        };
        let mut timed = node("a", LayerNodeType::Layer, None, Vec::new());
        timed.time = Some(time("baslangic", Some("bitis")));
        assert!(check_tree(&[timed.clone()], "a").is_ok());
        let mut same = timed.clone();
        same.time = Some(time("tarih", Some("tarih")));
        let refused = check_tree(&[same], "a").unwrap_err();
        assert!(
            refused
                .to_string()
                .contains("başlangıç ve bitiş aynı alan olamaz"),
            "{refused}"
        );
        // A scenario standing for a base layer, and the same base layer twice in it.
        let mut copy = node("a2", LayerNodeType::Layer, None, Vec::new());
        copy.replaces = Some("a".to_owned());
        let mut group = node("s", LayerNodeType::Group, None, vec![copy.clone()]);
        group.scenario = Some(ScenarioInfo::default());
        assert!(check_tree(&[group.clone(), timed.clone()], "a").is_ok());
        let mut again = copy.clone();
        again.id = "a3".to_owned();
        group.children.push(again);
        assert!(check_tree(&[group, timed.clone()], "a").is_err());
        // A layer standing for another outside a scenario.
        assert!(check_tree(&[copy, timed], "a").is_err());
    }

    /// A layer's filter is checked as the files' readers check it (docs/adr/0211 §2): on a layer,
    /// by its rules; a group keeps none.
    #[test]
    fn a_layers_filter_keeps_its_rules_on_a_layer() {
        use kentos_contracts::{EntityId, LayerFilter};
        let with = |kind, filter: LayerFilter| {
            let mut n = node("a", kind, None, Vec::new());
            n.filter = Some(filter);
            n
        };
        let arsa = || LayerFilter {
            expression: Some("Nitelik = 'Arsa'".to_owned()),
            objects: Vec::new(),
        };
        assert!(check_tree(&[with(LayerNodeType::Layer, arsa())], "a").is_ok());
        let listed = LayerFilter {
            expression: None,
            objects: vec![EntityId([7; 16])],
        };
        assert!(check_tree(&[with(LayerNodeType::Layer, listed)], "a").is_ok());
        for (bad, says) in [
            (LayerFilter::default(), "ne ifade ne nesne listesi"),
            (
                LayerFilter {
                    expression: Some(" Nitelik = 'Arsa'".to_owned()),
                    objects: Vec::new(),
                },
                "boşluk",
            ),
            (
                LayerFilter {
                    expression: None,
                    objects: vec![EntityId([7; 16]), EntityId([7; 16])],
                },
                "iki kez",
            ),
        ] {
            let e = check_tree(&[with(LayerNodeType::Layer, bad)], "a").expect_err(says);
            assert!(e.to_string().contains(says), "{e}");
        }
        let mut group = with(LayerNodeType::Group, arsa());
        group.children = vec![node("b", LayerNodeType::Layer, None, Vec::new())];
        let e = check_tree(&[group], "b").expect_err("a group keeps none");
        assert!(e.to_string().contains("grubun süzgeci olmaz"), "{e}");
    }

    /// A layer's fields are checked as the files' readers check them (docs/adr/0199 §1).
    #[test]
    fn a_layers_fields_keep_their_rules_on_a_layer() {
        use kentos_contracts::{LayerField, LayerFieldKind};
        let with = |kind, fields: Vec<LayerField>| {
            let mut n = node("a", kind, None, Vec::new());
            n.fields = fields;
            n
        };
        let ada = || LayerField::new("Ada", LayerFieldKind::Text);
        assert!(check_tree(&[with(LayerNodeType::Layer, vec![ada()])], "a").is_ok());
        let twice = vec![ada(), LayerField::new("ADA", LayerFieldKind::Integer)];
        let e = check_tree(&[with(LayerNodeType::Layer, twice)], "a").expect_err("a name twice");
        assert!(e.to_string().contains("adlı iki alan var"), "{e}");
        let mut group = with(LayerNodeType::Group, vec![ada()]);
        group.children = vec![node("b", LayerNodeType::Layer, None, Vec::new())];
        assert!(check_tree(&[group], "b").is_err(), "a group keeps none");
    }

    /// A project's networks are checked as the files' readers check them (docs/adr/0209 §2).
    #[test]
    fn a_projects_networks_keep_their_rules() {
        use kentos_contracts::{
            NetworkConnect, NetworkDef, NetworkDirection, NetworkKind, NetworkLayer,
        };
        let net = |id: &str, name: &str, tolerance: f64| NetworkDef {
            id: id.to_owned(),
            name: name.to_owned(),
            kind: NetworkKind::Road,
            edges: vec![NetworkLayer {
                layer: "yol".to_owned(),
                filter: None,
            }],
            junctions: Vec::new(),
            connect: NetworkConnect::Ends,
            tolerance,
            direction: NetworkDirection::Both,
            costs: Vec::new(),
            closed: None,
            turns: None,
            levels: None,
            terminals: None,
            subnetworks: None,
            profiles: Vec::new(),
            closures: None,
        };
        const AT: &str = "settings.networks";
        assert!(check_networks(&[], AT).is_ok());
        assert!(
            check_networks(&[net("ag-1", "Yollar", 0.01), net("ag-2", "Su", 0.01)], AT).is_ok()
        );
        let e =
            check_networks(&[net("ag-1", "Yollar", 11.0)], AT).expect_err("a tolerance over 10 m");
        assert!(e.to_string().contains("0,0001 ile 10 m"), "{e}");
        let twice = [net("ag-1", "Yollar", 0.01), net("ag-2", "YOLLAR", 0.01)];
        let e = check_networks(&twice, AT).expect_err("a name twice");
        assert!(e.to_string().contains("adlı ağ iki kez var"), "{e}");
    }

    #[test]
    fn the_carried_profiles_keep_the_file_formats_rules() {
        use kentos_contracts::{ProfileFileKind, ProjectProfileFile};
        let file = |kind, name: &str| ProjectProfileFile {
            kind,
            name: name.to_owned(),
            text: "{}".to_owned(),
        };
        const AT: &str = "settings.profileFiles";
        assert!(check_profile_files(&[], AT).is_ok());
        let ok = [
            file(ProfileFileKind::Profile, "park"),
            file(ProfileFileKind::Mapping, "park"),
        ];
        assert!(check_profile_files(&ok, AT).is_ok());
        let twice = [
            file(ProfileFileKind::Profile, "park"),
            file(ProfileFileKind::Profile, "park"),
        ];
        let e = check_profile_files(&twice, AT).expect_err("a name twice");
        assert!(e.to_string().contains("iki kez yazılmış"), "{e}");
        let e = check_profile_files(&[file(ProfileFileKind::Profile, "Park")], AT)
            .expect_err("a name the rule refuses");
        assert!(
            e.to_string().contains("profil ya da eşleme adı olamaz"),
            "{e}"
        );
    }

    #[test]
    fn a_cad_work_is_a_cad_projects() {
        use kentos_contracts::{CadWork, ProjectSettings, Workspace};
        const AT: &str = "settings.cadWork";
        let settings = |workspace: Option<Workspace>, cad_work: Option<CadWork>| {
            let mut s: ProjectSettings = serde_json::from_value(serde_json::json!({
                "srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2",
                "angleUnit": "deg", "plotScale": 1000.0
            }))
            .expect("settings");
            s.workspace = workspace;
            s.cad_work = cad_work;
            s
        };
        assert!(check_cad_work(&settings(Some(Workspace::Cad), Some(CadWork::Map)), AT).is_ok());
        assert!(check_cad_work(&settings(Some(Workspace::Cad), None), AT).is_ok());
        assert!(check_cad_work(&settings(Some(Workspace::Gis), None), AT).is_ok());
        for (workspace, why) in [
            (Some(Workspace::Gis), "a CBS project's"),
            (None, "a project's without a type"),
            (Some(Workspace::LegacyHybrid), "the former Hibrit's"),
        ] {
            let e = check_cad_work(&settings(workspace, Some(CadWork::Architecture)), AT)
                .expect_err(why);
            assert!(e.to_string().contains("yalnız CAD projesinin"), "{e}");
        }
    }
}
