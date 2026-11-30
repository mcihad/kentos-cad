//! A relation's delete rule on the server (docs/adr/0768): a commit that deletes a parent leaves none of its children
//! holding it, as the relation's rule says. `cascade` deletes them, `unlink` empties their link, `restrict` refuses the
//! deletion while one is left; `keep` keeps them. The desktop's document does the following in the same step
//! (`relation_follow.rs`) and sends it with the deletion; the server judges what the commit leaves, whoever sent it. As
//! the document does, a child on a locked layer keeps its link, and a code another parent still holds keeps the
//! children that hold it. What a child holds is the shared rule (`kentos_forms::relation_links`).

use std::collections::{HashMap, HashSet};

use kentos_contracts::{
    Entity, FeatureChange, LayerNode, ProjectRelation, ProjectSettings, RelationDelete,
};
use kentos_forms::relation_links::{holds_code, parent_code};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::access::ProjectAccess;
use crate::error::{AppError, AppResult};

/// Refuses `changes` when a parent they delete leaves a child holding it against its relation's rule.
pub(super) async fn check_relations(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
    settings: &ProjectSettings,
    tree: &[LayerNode],
    changes: &[FeatureChange],
) -> AppResult<()> {
    if settings.relations.is_empty() {
        return Ok(());
    }
    let deleted: Vec<(usize, Uuid)> = changes
        .iter()
        .enumerate()
        .filter_map(|(i, c)| match c {
            FeatureChange::Delete { id } => Uuid::parse_str(id).ok().map(|u| (i, u)),
            _ => None,
        })
        .collect();
    if deleted.is_empty() {
        return Ok(());
    }
    let gone: HashSet<Uuid> = deleted.iter().map(|(_, u)| *u).collect();
    let written: HashMap<Uuid, &Entity> = changes
        .iter()
        .filter_map(|c| match c {
            FeatureChange::Create { id, entity }
            | FeatureChange::Update { id, entity }
            | FeatureChange::Edit { id, entity, .. } => Some((Uuid::parse_str(id).ok()?, entity)),
            FeatureChange::Delete { .. } => None,
        })
        .collect();
    let ids: Vec<Uuid> = gone.iter().copied().collect();
    let parents = super::current_copies(tx, access, &ids).await?;
    let after = Leaving {
        gone: &gone,
        written: &written,
    };
    for (at, uid) in &deleted {
        let Some(parent) = parents.get(uid) else {
            continue;
        };
        let layer = &parent.entity.base().layer_id;
        for r in settings
            .relations
            .iter()
            .filter(|r| r.parent == *layer && r.on_delete != RelationDelete::Keep)
        {
            if crate::projects::find_layer(tree, &r.child).is_some_and(|(_, locked)| locked) {
                continue;
            }
            let key = match r.parent_key.as_deref() {
                Some(k) => match field_name(tree, &r.parent, k) {
                    Some(name) => Some(name),
                    None => continue,
                },
                None => None,
            };
            let Some(code) = parent_code(
                key.as_deref(),
                &uid.to_string(),
                &parent.entity.base().attrs,
            ) else {
                continue;
            };
            if let Some(name) = &key
                && after
                    .holding(tx, access, &r.parent, name, &code, |v, c| {
                        kentos_contracts::trim_white(v) == c
                    })
                    .await?
                    > 0
            {
                continue;
            }
            let Some(field) = field_name(tree, &r.child, &r.field) else {
                continue;
            };
            let left = after
                .holding(tx, access, &r.child, &field, &code, holds_code)
                .await?;
            if left > 0 {
                return Err(refusal(r, left, *at, &layer_name(tree, &r.child)));
            }
        }
    }
    Ok(())
}

/// What the commit leaves: the records it deletes, the ones it writes.
struct Leaving<'a> {
    gone: &'a HashSet<Uuid>,
    written: &'a HashMap<Uuid, &'a Entity>,
}

impl Leaving<'_> {
    /// How many records of `layer` hold `code` in `field` once the commit is in, by `holds` (stored ones as the commit
    /// leaves them, new ones it writes).
    async fn holding(
        &self,
        tx: &mut Transaction<'static, Postgres>,
        access: &ProjectAccess,
        layer: &str,
        field: &str,
        code: &str,
        holds: impl Fn(&str, &str) -> bool,
    ) -> AppResult<usize> {
        let rows: Vec<(Uuid, Option<String>)> = sqlx::query_as(
            "select id, properties->>$4 from kentos.feature
              where tenant_id = $1 and project_id = $2 and layer_id = $3 and strpos(coalesce(properties->>$4, ''), $5) > 0",
        )
        .bind(access.tenant)
        .bind(access.project)
        .bind(layer)
        .bind(field)
        .bind(code)
        .fetch_all(&mut **tx)
        .await?;
        let stored: HashSet<Uuid> = rows.iter().map(|(id, _)| *id).collect();
        let value_after = |id: &Uuid, stored: Option<&str>| -> Option<String> {
            match self.written.get(id) {
                Some(e) if e.base().layer_id == layer => e.base().attrs.get(field).cloned(),
                Some(_) => None,
                None => stored.map(str::to_owned),
            }
        };
        let kept = rows
            .iter()
            .filter(|(id, _)| !self.gone.contains(id))
            .filter(|(id, v)| value_after(id, v.as_deref()).is_some_and(|v| holds(&v, code)))
            .count();
        let made = self
            .written
            .iter()
            .filter(|(id, e)| !stored.contains(id) && e.base().layer_id == layer)
            .filter(|(_, e)| e.base().attrs.get(field).is_some_and(|v| holds(v, code)))
            .count();
        Ok(kept + made)
    }
}

/// The attribute name of `layer`'s field whose key is `key`.
fn field_name(tree: &[LayerNode], layer: &str, key: &str) -> Option<String> {
    crate::projects::find_layer(tree, layer)
        .and_then(|(n, _)| n.fields.iter().find(|f| f.key() == key))
        .map(|f| f.name.clone())
}

fn layer_name(tree: &[LayerNode], layer: &str) -> String {
    crate::projects::find_layer(tree, layer)
        .map_or_else(|| layer.to_owned(), |(n, _)| n.name.clone())
}

/// The refusal of a deletion at `at` that leaves `left` of `r`'s children on `child` holding their parent.
fn refusal(r: &ProjectRelation, left: usize, at: usize, child: &str) -> AppError {
    let what = match r.on_delete {
        RelationDelete::Restrict => format!(
            "“{}” ilişkisi alt kaydı olan üst kaydın silinmesini engeller; “{child}” katmanında {left} alt kaydı var. Önce alt kayıtları silin ya da bağlarını koparın.",
            r.name
        ),
        RelationDelete::Cascade => format!(
            "“{}” ilişkisi alt kayıtların üst kayıtla birlikte silinmesini ister; komut “{child}” katmanında {left} alt kaydı bırakıyor. Alt kayıtları da aynı komutla silin.",
            r.name
        ),
        _ => format!(
            "“{}” ilişkisi üst kayıt silinince alt kayıtların bağının boşaltılmasını ister; komut “{child}” katmanında {left} alt kaydı bağlı bırakıyor. Bağı aynı komutla boşaltın.",
            r.name
        ),
    };
    AppError::invalid_at(format!("features[{at}]"), what)
}
