//! A relation's delete rule on the server (docs/adr/0768): a commit that deletes a parent leaves no child holding it
//! against the rule (`restrict` refuses while one is left, `cascade` asks them deleted, `unlink` their link emptied,
//! `keep` keeps them); a child on a locked layer keeps its link and a code another parent still holds keeps its
//! children, as the desktop's document does. Real database (`KENTOS_TEST_DB=required` makes a missing one a failure).

use crate::common;

use common::{envelope, member, new_project, open};
use kentos_application::access::ProjectAccess;
use kentos_application::{AppError, changes, tenancy};
use kentos_contracts::{
    DocumentSnapshotV1, Entity, FeatureChange, LayerNode, ProjectChanges, ProjectPatch,
    ProjectSettings, TenantRole,
};
use kentos_postgres::testing::TestDb;
use serde_json::{Value, json};
use uuid::Uuid;

const SAMPLE: &str = include_str!("../../../../../fixtures/document/v1/sample.json");

fn layers(child_locked: bool) -> Vec<LayerNode> {
    let layer = |id: &str, name: &str, locked: bool, fields: Value| {
        json!({ "id": id, "name": name, "type": "layer", "visible": true, "locked": locked, "expanded": true,
                "style": { "color": "ink", "lineType": "continuous", "lineWeight": 0.25 }, "children": [],
                "fields": fields })
    };
    serde_json::from_value(json!([
        layer("bina", "Bina", false, json!([{ "name": "Kod", "kind": "text" }])),
        layer("sayac", "Sayaç", child_locked, json!([
            { "name": "No", "kind": "text" }, { "name": "bina", "kind": "text" }, { "name": "binaKod", "kind": "text" }
        ]))
    ]))
    .unwrap()
}

/// One relation `bina` → `sayac` through the child's `bina` field (the parent's id), or through `binaKod` (the
/// parent's `Kod`) when `by_code`, with `rule`.
async fn set_relation(w: &World, rule: &str, by_code: bool, child_locked: bool) {
    let mut settings: ProjectSettings = DocumentSnapshotV1::from_json(SAMPLE).unwrap().settings;
    let mut r = json!({ "id": "sayaclar", "name": "Binanın sayaçları", "parent": "bina", "child": "sayac",
                        "field": if by_code { "binaKod" } else { "bina" } });
    if by_code {
        r["parentKey"] = json!("Kod");
    }
    if rule != "unlink" {
        r["onDelete"] = json!(rule);
    }
    settings.relations = serde_json::from_value(json!([r])).unwrap();
    let meta: i64 = sqlx::query_scalar("select meta_version from kentos.project where id = $1")
        .bind(w.project)
        .fetch_one(&w.db.owner)
        .await
        .unwrap();
    let meta = meta.to_string();
    let done = changes::commit(
        &w.db.app,
        &w.owner,
        envelope(
            &w.pm,
            w.project,
            ProjectChanges {
                features: Vec::new(),
                blocks: Vec::new(),
                project: Some(ProjectPatch {
                    settings: Some(settings),
                    layers: Some(layers(child_locked)),
                    active_layer: Some("bina".into()),
                    ..ProjectPatch::default()
                }),
            },
            &[("@project", meta.as_str())],
        ),
    )
    .await;
    assert!(done.is_ok(), "{done:?}");
}

fn point(layer: &str, attrs: Value, x: f64) -> Entity {
    serde_json::from_value(json!({
        "kind": "point", "id": 1, "layerId": layer, "attrs": attrs, "p": { "x": 486500.0 + x, "y": 4420200.0 }
    }))
    .unwrap()
}

struct World {
    db: TestDb,
    pm: tenancy::Access,
    owner: ProjectAccess,
    project: Uuid,
}

async fn world() -> Option<World> {
    let db = TestDb::create().await?;
    kentos_application::admin::create_tenant(&db.owner, "buro", "Büro", 3)
        .await
        .unwrap();
    let pm = member(&db, "buro", "yonetici", TenantRole::ProjectManager).await;
    let project = new_project(&db, &pm, "Sayaçlar").await;
    let owner = open(&db, &pm, project).await;
    Some(World {
        db,
        pm,
        owner,
        project,
    })
}

impl World {
    async fn send(&self, features: Vec<FeatureChange>) -> Result<(), AppError> {
        let ids: Vec<Uuid> = features
            .iter()
            .filter_map(|c| match c {
                FeatureChange::Update { id, .. } | FeatureChange::Delete { id } => {
                    Uuid::parse_str(id).ok()
                }
                _ => None,
            })
            .collect();
        let versions: Vec<(String, String)> =
            kentos_application::projects::features_by_id(&self.db.app, &self.owner, &ids)
                .await
                .unwrap()
                .into_iter()
                .map(|r| (r.id, r.version))
                .collect();
        let expected: Vec<(&str, &str)> = versions
            .iter()
            .map(|(i, v)| (i.as_str(), v.as_str()))
            .collect();
        changes::commit(
            &self.db.app,
            &self.owner,
            envelope(
                &self.pm,
                self.project,
                ProjectChanges {
                    features,
                    blocks: Vec::new(),
                    project: None,
                },
                &expected,
            ),
        )
        .await
        .map(|_| ())
    }

    /// A building (code `kod`) and a meter on it, both written; their ids.
    async fn building_and_meter(&self, kod: &str, x: f64) -> (String, String) {
        let (b, s) = (Uuid::new_v4().to_string(), Uuid::new_v4().to_string());
        self.send(vec![
            FeatureChange::Create {
                id: b.clone(),
                entity: point("bina", json!({ "Kod": kod }), x),
            },
            FeatureChange::Create {
                id: s.clone(),
                entity: point(
                    "sayac",
                    json!({ "No": "1", "bina": b, "binaKod": kod }),
                    x + 1.0,
                ),
            },
        ])
        .await
        .unwrap();
        (b, s)
    }
}

fn delete(id: &str) -> FeatureChange {
    FeatureChange::Delete { id: id.to_owned() }
}

fn refused(r: Result<(), AppError>, words: &str) {
    match r {
        Err(AppError::Invalid { message, .. }) => assert!(message.contains(words), "{message}"),
        other => panic!("not refused for “{words}”: {other:?}"),
    }
}

#[tokio::test]
async fn restrict_refuses_while_a_child_holds_the_parent() {
    let Some(w) = world().await else { return };
    set_relation(&w, "restrict", false, false).await;
    let (b, s) = w.building_and_meter("B-1", 0.0).await;
    refused(w.send(vec![delete(&b)]).await, "engeller");
    // The child unlinked in the same command: nothing holds it.
    w.send(vec![
        FeatureChange::Update {
            id: s.clone(),
            entity: point("sayac", json!({ "No": "1" }), 1.0),
        },
        delete(&b),
    ])
    .await
    .unwrap();
    // Both deleted together.
    let (b2, s2) = w.building_and_meter("B-2", 10.0).await;
    w.send(vec![delete(&s2), delete(&b2)]).await.unwrap();
    w.db.close().await;
}

#[tokio::test]
async fn cascade_and_unlink_ask_the_children_followed_in_the_same_command() {
    let Some(w) = world().await else { return };
    set_relation(&w, "cascade", false, false).await;
    let (b, s) = w.building_and_meter("B-1", 0.0).await;
    refused(w.send(vec![delete(&b)]).await, "birlikte silinmesini");
    w.send(vec![delete(&b), delete(&s)]).await.unwrap();

    set_relation(&w, "unlink", false, false).await;
    let (b, s) = w.building_and_meter("B-2", 10.0).await;
    refused(w.send(vec![delete(&b)]).await, "boşaltılmasını");
    w.send(vec![
        delete(&b),
        FeatureChange::Update {
            id: s.clone(),
            entity: point("sayac", json!({ "No": "1", "binaKod": "B-2" }), 11.0),
        },
    ])
    .await
    .unwrap();
    w.db.close().await;
}

#[tokio::test]
async fn keep_a_locked_child_layer_and_a_code_still_held_leave_the_children() {
    let Some(w) = world().await else { return };
    // Keep: the children keep their link.
    set_relation(&w, "keep", false, false).await;
    let (b, _) = w.building_and_meter("B-1", 0.0).await;
    w.send(vec![delete(&b)]).await.unwrap();
    // A code another building still holds keeps the meters that hold it.
    set_relation(&w, "restrict", true, false).await;
    let (b, _) = w.building_and_meter("B-2", 10.0).await;
    let twin = Uuid::new_v4().to_string();
    w.send(vec![FeatureChange::Create {
        id: twin.clone(),
        entity: point("bina", json!({ "Kod": "B-2" }), 20.0),
    }])
    .await
    .unwrap();
    w.send(vec![delete(&b)]).await.unwrap();
    refused(w.send(vec![delete(&twin)]).await, "engeller");
    // A locked child layer keeps its links, as the document leaves them.
    set_relation(&w, "cascade", false, false).await;
    let (b, _) = w.building_and_meter("B-3", 30.0).await;
    set_relation(&w, "cascade", false, true).await;
    w.send(vec![delete(&b)]).await.unwrap();
    w.db.close().await;
}
