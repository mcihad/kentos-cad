//! The one resolver of what a caller reads and takes out, on the server (docs/adr/0550). A Veri girişi is told
//! nothing of the records out of its reach: not in a count, an extent, an event, a conflict, a form's lookup;
//! a layer whose forms are all withdrawn reads nothing. A field a form marks `redact` is cut from a copy of
//! the project a form designer does not take (the project's file, an export job), and a copy stored as it was
//! written is not given to whoever may not take it all; a job's result cut for a reach that changed while it
//! ran is refused at the finish. Real database (`KENTOS_TEST_DB=required` makes a missing one a failure).

use crate::common;

use std::time::Duration;

use common::{blobs, envelope, member, new_project, open, share};
use kentos_application::access::ProjectAccess;
use kentos_application::jobs::{JobLimits, work_once_between};
use kentos_application::{
    AppError, admin, changes, checkpoints, events, jobs, listing, projects, snapshot, tenancy,
};
use kentos_contracts::{
    DocumentSnapshotV1, Entity, FeatureChange, FeatureOp, GrantRole, LayerNode, ProjectChanges,
    ProjectPatch, ProjectSettings, ServerJobCreate, ServerJobState, SignInMethod, TenantRole,
};
use kentos_postgres::testing::TestDb;
use serde_json::{Value, json};
use uuid::Uuid;

const SAMPLE: &str = include_str!("../../../../../fixtures/document/v1/sample.json");
const LEASE: Duration = Duration::from_secs(30);

fn layers() -> Vec<LayerNode> {
    let layer = |id: &str, name: &str, fields: Value| {
        json!({
            "id": id, "name": name, "type": "layer", "visible": true, "locked": false, "expanded": true,
            "style": { "color": "ink", "lineType": "continuous", "lineWeight": 0.25 }, "children": [],
            "fields": fields
        })
    };
    serde_json::from_value(json!([
        layer(
            "cizim",
            "Çizim",
            json!([
                { "name": "Durum", "kind": "text" },
                { "name": "Sorumlu", "kind": "text" },
                { "name": "Malik", "kind": "text" },
                { "name": "Mahalle", "kind": "text" },
                { "name": "Not", "kind": "text" }
            ])
        ),
        layer(
            "mahalle",
            "Mahalle",
            json!([
                { "name": "Ad", "kind": "text" },
                { "name": "Sorumlu", "kind": "text" }
            ])
        )
    ]))
    .unwrap()
}

/// One form as the project stores it: published (its release is the body), the draft the same unless it is
/// given.
fn form(
    id: &str,
    layer: &str,
    items: Value,
    scope: Option<&str>,
    withdrawn: bool,
    draft_items: Option<Value>,
) -> Value {
    form_v(id, layer, items, scope, withdrawn, draft_items, None)
}

/// Like [`form`], with a second release `later` (a published release is never changed: a new one is added).
fn form_v(
    id: &str,
    layer: &str,
    items: Value,
    scope: Option<&str>,
    withdrawn: bool,
    draft_items: Option<Value>,
    later: Option<Value>,
) -> Value {
    let release = |version: u32, items: &Value| {
        let body = json!({ "revision": 1, "scope": scope, "items": items });
        let typed: kentos_contracts::FormBody = serde_json::from_value(body.clone()).unwrap();
        json!({ "version": version, "digest": kentos_contracts::body_digest(&typed), "body": body })
    };
    let mut releases = vec![release(1, &items)];
    if let Some(l) = &later {
        releases.push(release(2, l));
    }
    let current = later.clone().unwrap_or_else(|| items.clone());
    let draft = match draft_items {
        Some(d) => json!({ "revision": 2, "scope": scope, "items": d }),
        None => json!({ "revision": 1, "scope": scope, "items": current }),
    };
    let mut f =
        json!({ "id": id, "name": id, "layer": layer, "draft": draft, "releases": releases });
    if withdrawn {
        f["withdrawn"] = json!(true);
    }
    f
}

fn field(name: &str) -> Value {
    json!({ "type": "field", "id": name.to_lowercase(), "field": name })
}

fn marked(name: &str) -> Value {
    json!({ "type": "field", "id": name.to_lowercase(), "field": name, "redact": true })
}

fn lookup_field() -> Value {
    json!({ "type": "field", "id": "mahalle", "field": "Mahalle", "lookup": { "layer": "mahalle", "key": "Ad" } })
}

/// A patch that sets the project's layers and forms.
fn patch(forms: Vec<Value>) -> ProjectPatch {
    let mut settings: ProjectSettings = DocumentSnapshotV1::from_json(SAMPLE).unwrap().settings;
    settings.forms = serde_json::from_value(Value::Array(forms)).unwrap();
    ProjectPatch {
        settings: Some(settings),
        layers: Some(layers()),
        ..ProjectPatch::default()
    }
}

async fn meta_of(db: &TestDb, project: Uuid) -> String {
    let meta: i64 = sqlx::query_scalar("select meta_version from kentos.project where id = $1")
        .bind(project)
        .fetch_one(&db.owner)
        .await
        .unwrap();
    meta.to_string()
}

/// The owner sets the forms.
async fn set_forms(
    db: &TestDb,
    owner: &ProjectAccess,
    pm: &tenancy::Access,
    project: Uuid,
    forms: Vec<Value>,
) {
    let meta = meta_of(db, project).await;
    let done = changes::commit(
        &db.app,
        owner,
        envelope(
            pm,
            project,
            ProjectChanges {
                project: Some(patch(forms)),
                ..features(Vec::new())
            },
            &[("@project", meta.as_str())],
        ),
    )
    .await;
    assert!(done.is_ok(), "{done:?}");
}

fn features(list: Vec<FeatureChange>) -> ProjectChanges {
    ProjectChanges {
        features: list,
        blocks: Vec::new(),
        project: None,
    }
}

fn polygon(layer: &str, attrs: Value, x: f64) -> Entity {
    serde_json::from_value(json!({
        "kind": "polygon", "id": 1, "layerId": layer, "attrs": attrs,
        "pts": [{ "x": 486500.0 + x, "y": 4420200.0 }, { "x": 486510.0 + x, "y": 4420200.0 }, { "x": 486510.0 + x, "y": 4420208.0 }]
    }))
    .unwrap()
}

/// A member of "buro" with an e-mail, signed in.
async fn person(db: &TestDb, login: &str, email: &str) -> tenancy::Access {
    let user = admin::create_local_user(&db.owner, login, login, Some(email), common::PASSWORD)
        .await
        .unwrap();
    admin::set_membership(&db.owner, "buro", login, TenantRole::Viewer, true)
        .await
        .unwrap();
    let actor = kentos_application::identity::actor_of(&db.app, user, SignInMethod::Local)
        .await
        .unwrap()
        .unwrap();
    let tenant: Uuid = sqlx::query_scalar("select id from kentos.tenant where slug = 'buro'")
        .fetch_one(&db.owner)
        .await
        .unwrap();
    tenancy::access(&db.app, &actor, tenant).await.unwrap()
}

const ALI: &str = "ali@belediye.test";
const AYSE: &str = "ayse@belediye.test";

/// The usual project: the owner `pm`, an editor, a viewer, two Veri girişi (Ali, Ayşe); three records on `cizim`,
/// Ali's two first and Ayşe's the last (the farthest east), the form `hasar` scoped by e-mail, `Malik` marked
/// `redact` in it.
struct World {
    db: TestDb,
    pm: tenancy::Access,
    owner: ProjectAccess,
    project: Uuid,
    editor: ProjectAccess,
    editor_who: tenancy::Access,
    looker: ProjectAccess,
    ali: ProjectAccess,
    ali_who: tenancy::Access,
    ayse: ProjectAccess,
    ids: Vec<String>,
}

async fn world() -> Option<World> {
    let db = TestDb::create().await?;
    admin::create_tenant(&db.owner, "buro", "Büro", 6)
        .await
        .unwrap();
    let pm = member(&db, "buro", "yonetici", TenantRole::ProjectManager).await;
    let editor_who = person(&db, "duzenleyici", "duzen@belediye.test").await;
    let viewer = person(&db, "izleyici", "izle@belediye.test").await;
    let ali = person(&db, "ali", ALI).await;
    let ayse = person(&db, "ayse", AYSE).await;
    let project = new_project(&db, &pm, "Hasar tespiti").await;
    let owner = open(&db, &pm, project).await;
    share(&db, &owner, &editor_who.actor, GrantRole::Editor).await;
    share(&db, &owner, &viewer.actor, GrantRole::Viewer).await;
    share(&db, &owner, &ali.actor, GrantRole::Entry).await;
    share(&db, &owner, &ayse.actor, GrantRole::Entry).await;
    let editor = open(&db, &editor_who, project).await;
    let looker = open(&db, &viewer, project).await;
    let ali_p = open(&db, &ali, project).await;
    let ayse_p = open(&db, &ayse, project).await;
    set_forms(
        &db,
        &owner,
        &pm,
        project,
        vec![form(
            "hasar",
            "cizim",
            json!([field("Durum"), field("Sorumlu"), marked("Malik")]),
            Some("Sorumlu = @kullanici_eposta"),
            false,
            None,
        )],
    )
    .await;
    let ids: Vec<String> = (0..3).map(|_| Uuid::new_v4().to_string()).collect();
    let whose = [ALI, ALI, AYSE];
    changes::commit(
        &db.app,
        &editor,
        envelope(
            &editor_who,
            project,
            features(
                ids.iter()
                    .zip(whose)
                    .enumerate()
                    .map(|(i, (id, w))| FeatureChange::Create {
                        id: id.clone(),
                        entity: polygon(
                            "cizim",
                            json!({ "Durum": "iyi", "Sorumlu": w, "Malik": format!("malik-{i}"), "Not": "ofis" }),
                            20.0 * i as f64,
                        ),
                    })
                    .collect(),
            ),
            &[],
        ),
    )
    .await
    .unwrap();
    Some(World {
        db,
        pm,
        owner,
        project,
        editor,
        editor_who,
        looker,
        ali: ali_p,
        ali_who: ali,
        ayse: ayse_p,
        ids,
    })
}

fn attrs_of(entity: &Entity) -> serde_json::Map<String, Value> {
    serde_json::to_value(&entity.base().attrs)
        .unwrap()
        .as_object()
        .unwrap()
        .clone()
}

#[tokio::test]
async fn a_veri_girisi_is_told_nothing_of_the_records_out_of_its_reach() {
    let Some(w) = world().await else { return };
    let db = &w.db;
    // A count and an extent: Ali's two records, not the third; the editor's all three.
    let ed = listing::details(&db.app, &w.editor).await.unwrap();
    let ali = listing::details(&db.app, &w.ali).await.unwrap();
    assert_eq!(
        (ed.feature_count.as_str(), ali.feature_count.as_str()),
        ("3", "2")
    );
    let (b_ed, b_ali) = (ed.bounds.unwrap(), ali.bounds.unwrap());
    assert!(
        b_ali.max_x < b_ed.max_x,
        "Ayşe's record is the farthest east: {b_ali:?} {b_ed:?}"
    );
    assert_eq!(
        projects::info(&db.app, &w.ali).await.unwrap().feature_count,
        "2"
    );

    // The event of the commit: Ayşe's record, which Ali never reached, is not told of at all (docs/adr/0738 §3;
    // it was told as a removal before).
    let page = events::after(&db.app, &w.ali, 0, 100).await.unwrap();
    let created = page
        .events
        .iter()
        .find(|e| e.features.iter().any(|f| f.id == w.ids[0]))
        .expect("the commit's event");
    let by_id = |id: &str| created.features.iter().find(|f| f.id == id);
    assert_eq!(by_id(&w.ids[0]).unwrap().op, FeatureOp::Create);
    assert!(by_id(&w.ids[0]).unwrap().version.is_some());
    assert_eq!(created.features.len(), 2, "{:?}", created.features);
    assert!(by_id(&w.ids[2]).is_none(), "Ayşe's record is not told of");
    assert!(
        page.events
            .iter()
            .flat_map(|e| e.features.iter())
            .all(|f| f.id != w.ids[2])
    );
    let seen = events::after(&db.app, &w.editor, 0, 100).await.unwrap();
    let all = seen.events.iter().find(|e| e.features.len() == 3).unwrap();
    assert!(
        all.features
            .iter()
            .all(|f| f.op == FeatureOp::Create && f.version.is_some())
    );

    // A conflict on his own record shows it as he reads it; one on Ayşe's is a 404 whatever the version.
    let stale = |i: usize, who: &tenancy::Access| {
        envelope(
            who,
            w.project,
            features(vec![FeatureChange::Update {
                id: w.ids[i].clone(),
                entity: polygon(
                    "cizim",
                    json!({ "Durum": "kotu", "Sorumlu": if i == 2 { AYSE } else { ALI } }),
                    0.0,
                ),
            }]),
            &[(w.ids[i].as_str(), "999")],
        )
    };
    let ali_who = w.ali_who.clone();
    match changes::commit(&db.app, &w.ali, stale(0, &ali_who)).await {
        Err(AppError::Conflict { conflicts, .. }) => {
            let current = conflicts[0].current.as_ref().expect("his record");
            let attrs = attrs_of(&current.entity);
            assert!(
                attrs.contains_key("Durum") && attrs.contains_key("Malik"),
                "what his form shows"
            );
            assert!(
                !attrs.contains_key("Not"),
                "what it does not show stays unsaid: {attrs:?}"
            );
        }
        other => panic!("a conflict: {other:?}"),
    }
    let other = changes::commit(&db.app, &w.ali, stale(2, &ali_who)).await;
    assert!(matches!(other, Err(AppError::NotFound(_))), "{other:?}");
    // The history's counts are not his either.
    assert!(
        checkpoints::list(&db.app, &w.ali)
            .await
            .unwrap()
            .checkpoints
            .iter()
            .all(|c| c.objects.is_none())
    );
    w.db.close().await;
}

#[tokio::test]
async fn a_lookup_never_says_whether_a_record_out_of_reach_exists() {
    let Some(w) = world().await else { return };
    let db = &w.db;
    // The neighbourhoods: Ali reaches "Acik", not Ayşe's "Gizli".
    let m1 = Uuid::new_v4().to_string();
    let m2 = Uuid::new_v4().to_string();
    set_forms(
        db,
        &w.owner,
        &w.pm,
        w.project,
        vec![
            form_v(
                "hasar",
                "cizim",
                json!([field("Durum"), field("Sorumlu"), marked("Malik")]),
                Some("Sorumlu = @kullanici_eposta"),
                false,
                None,
                Some(json!([field("Durum"), field("Sorumlu"), lookup_field()])),
            ),
            form(
                "mahalle",
                "mahalle",
                json!([field("Ad"), field("Sorumlu")]),
                Some("Sorumlu = @kullanici_eposta"),
                false,
                None,
            ),
        ],
    )
    .await;
    changes::commit(
        &db.app,
        &w.editor,
        envelope(
            &w.editor_who,
            w.project,
            features(vec![
                FeatureChange::Create {
                    id: m1,
                    entity: polygon("mahalle", json!({ "Ad": "Acik", "Sorumlu": ALI }), 100.0),
                },
                FeatureChange::Create {
                    id: m2,
                    entity: polygon("mahalle", json!({ "Ad": "Gizli", "Sorumlu": AYSE }), 120.0),
                },
            ]),
            &[],
        ),
    )
    .await
    .unwrap();
    let ali_who = w.ali_who.clone();
    let version = || async {
        let v: i64 = sqlx::query_scalar("select version from kentos.feature where id = $1")
            .bind(Uuid::parse_str(&w.ids[0]).unwrap())
            .fetch_one(&db.owner)
            .await
            .unwrap();
        v.to_string()
    };
    let write = |mahalle: &'static str| {
        let w = &w;
        let ali_who = &ali_who;
        let version = version();
        async move {
            let v = version.await;
            changes::commit(
                &w.db.app,
                &w.ali,
                envelope(
                    ali_who,
                    w.project,
                    features(vec![FeatureChange::Update {
                        id: w.ids[0].clone(),
                        entity: polygon(
                            "cizim",
                            json!({ "Durum": "iyi", "Sorumlu": ALI, "Mahalle": mahalle }),
                            0.0,
                        ),
                    }]),
                    &[(w.ids[0].as_str(), v.as_str())],
                ),
            )
            .await
        }
    };
    let reachable = write("Acik").await;
    assert!(reachable.is_ok(), "{reachable:?}");
    let hidden = write("Gizli").await;
    let missing = write("Hiç").await;
    let said = |r: &Result<_, AppError>| match r {
        Err(AppError::Forbidden(m)) => m.replace("Gizli", "X").replace("Hiç", "X"),
        other => panic!("refused: {other:?}"),
    };
    // A value that exists only out of reach is refused as one that does not exist at all.
    assert_eq!(said(&hidden), said(&missing));
    w.db.close().await;
}

#[tokio::test]
async fn a_layer_whose_forms_are_all_withdrawn_reads_nothing_for_a_veri_girisi() {
    let Some(w) = world().await else { return };
    let db = &w.db;
    assert_eq!(
        listing::details(&db.app, &w.ali)
            .await
            .unwrap()
            .feature_count,
        "2"
    );
    set_forms(
        db,
        &w.owner,
        &w.pm,
        w.project,
        vec![form(
            "hasar",
            "cizim",
            json!([field("Durum"), field("Sorumlu"), marked("Malik")]),
            Some("Sorumlu = @kullanici_eposta"),
            true,
            None,
        )],
    )
    .await;
    let page = projects::features(&db.app, &w.ali, None, 100)
        .await
        .unwrap();
    assert!(page.features.is_empty());
    let d = listing::details(&db.app, &w.ali).await.unwrap();
    assert_eq!(d.feature_count, "0");
    assert!(d.bounds.is_none());
    // The editor is not narrowed by a form that no longer exists for data entry.
    assert_eq!(
        projects::features(&db.app, &w.editor, None, 100)
            .await
            .unwrap()
            .features
            .len(),
        3
    );
    w.db.close().await;
}

fn attrs_in(bytes: &[u8]) -> Vec<serde_json::Map<String, Value>> {
    let doc = kentos_kcad::decode(bytes).unwrap();
    doc.entities.iter().map(attrs_of).collect()
}

#[tokio::test]
async fn a_copy_is_cut_of_the_marked_fields_unless_its_taker_designs_forms_and_a_stored_one_is_cut_too()
 {
    let Some(w) = world().await else { return };
    let db = &w.db;
    // The viewer's file lacks `Malik`; the owner (a form designer) has it; the others are untouched.
    let cut = snapshot::snapshot(&db.app, &w.looker).await.unwrap();
    let whole = snapshot::snapshot(&db.app, &w.owner).await.unwrap();
    assert_eq!(cut.objects, 3);
    let (cut, whole) = (attrs_in(&cut.bytes), attrs_in(&whole.bytes));
    assert!(
        cut.iter()
            .all(|a| !a.contains_key("Malik") && a["Durum"] == "iyi" && a["Not"] == "ofis"),
        "{cut:?}"
    );
    assert!(whole.iter().all(|a| a.contains_key("Malik")), "{whole:?}");
    // A Veri girişi has no right to a copy at all.
    assert!(matches!(
        snapshot::snapshot(&db.app, &w.ali).await,
        Err(AppError::Forbidden(_))
    ));

    // A checkpoint is stored as it was written: the owner takes it so, the viewer cut while a field is marked
    // (docs/adr/0743 §7).
    let store = blobs();
    let job = jobs::create(
        &db.app,
        &w.owner,
        ServerJobCreate {
            kind: "project.checkpoint".into(),
            input: json!({ "name": "Teslim" }),
            request_id: "k".into(),
            timeout_seconds: None,
            fresh: false,
        },
        &JobLimits::default(),
    )
    .await
    .unwrap();
    let done = jobs::work_once(
        &db.app,
        &store,
        Uuid::now_v7(),
        LEASE,
        &JobLimits::default(),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(done.state, ServerJobState::Succeeded, "{job:?}");
    let id = Uuid::parse_str(
        checkpoints::list(&db.app, &w.owner)
            .await
            .unwrap()
            .checkpoints[0]
            .id
            .as_str(),
    )
    .unwrap();
    let (_, whole) = checkpoints::download(&db.app, &store, &w.owner, id)
        .await
        .unwrap();
    assert!(!whole.is_cut());
    let whole = attrs_in(&whole.into_bytes().await.unwrap());
    assert!(whole.iter().all(|a| a.contains_key("Malik")), "{whole:?}");
    let (_, cut) = checkpoints::download(&db.app, &store, &w.looker, id)
        .await
        .unwrap();
    assert!(cut.is_cut());
    let cut = attrs_in(&cut.into_bytes().await.unwrap());
    assert!(
        cut.iter()
            .all(|a| !a.contains_key("Malik") && a["Durum"] == "iyi"),
        "{cut:?}"
    );
    // Nothing marked today: the checkpoint's own forms marked it when it was made, so the viewer takes it cut still.
    set_forms(
        db,
        &w.owner,
        &w.pm,
        w.project,
        vec![form_v(
            "hasar",
            "cizim",
            json!([field("Durum"), field("Sorumlu"), marked("Malik")]),
            Some("Sorumlu = @kullanici_eposta"),
            false,
            None,
            Some(json!([field("Durum"), field("Sorumlu"), field("Malik")])),
        )],
    )
    .await;
    let (_, still) = checkpoints::download(&db.app, &store, &w.looker, id)
        .await
        .unwrap();
    assert!(still.is_cut());
    w.db.close().await;
}

/// docs/adr/0743 §5: a text or a table holding a marked field's value as words (an alanlı yazı, a schedule's cell) has it
/// hidden in the copy and in the picture whoever may not take every field gets; the form designer's are whole, and the
/// two pictures are tagged apart.
#[tokio::test]
async fn a_text_or_a_table_holding_a_marked_value_is_cut_in_the_copy_and_the_picture() {
    let Some(w) = world().await else { return };
    let db = &w.db;
    let text: Entity = serde_json::from_value(json!({
        "kind": "text", "id": 1, "layerId": "mahalle", "attrs": {}, "p": { "x": 486500.0, "y": 4420230.0 },
        "text": "Sahibi: malik-0", "height": 2.5, "rotation": 0.0
    }))
    .unwrap();
    let table: Entity = serde_json::from_value(json!({
        "kind": "table", "id": 1, "layerId": "mahalle", "attrs": {}, "p": { "x": 486500.0, "y": 4420260.0 },
        "rotation": 0.0, "height": 1.25, "rows": [2.5, 2.5], "columns": [8.0, 12.0],
        "cells": [["Ada", "Sahibi"], ["101", "malik-1"]]
    }))
    .unwrap();
    changes::commit(
        &db.app,
        &w.editor,
        envelope(
            &w.editor_who,
            w.project,
            features(vec![
                FeatureChange::Create {
                    id: Uuid::new_v4().to_string(),
                    entity: text,
                },
                FeatureChange::Create {
                    id: Uuid::new_v4().to_string(),
                    entity: table,
                },
            ]),
            &[],
        ),
    )
    .await
    .unwrap();
    let words = |bytes: &[u8]| -> String {
        let doc = kentos_kcad::decode(bytes).unwrap();
        doc.entities
            .iter()
            .filter_map(|e| match e {
                Entity::Text(t) => Some(t.text.clone()),
                Entity::Table(t) => Some(t.cells.concat().join("|")),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" / ")
    };
    // The viewer's copy: the values hidden as words, the other words kept.
    let cut = words(&snapshot::snapshot(&db.app, &w.looker).await.unwrap().bytes);
    assert!(
        cut.contains("Sahibi: ‹gizli›") && cut.contains("101|‹gizli›"),
        "{cut}"
    );
    assert!(!cut.contains("malik-"), "{cut}");
    // The form designer's, whole.
    let whole = words(&snapshot::snapshot(&db.app, &w.owner).await.unwrap().bytes);
    assert!(
        whole.contains("Sahibi: malik-0") && whole.contains("malik-1"),
        "{whole}"
    );
    // The picture: the viewer's has no value and is tagged apart from the designer's.
    let store = blobs();
    let seen = kentos_application::preview::project(&db.app, &store, &w.looker, None, 400, None)
        .await
        .unwrap();
    let svg = seen.picture.as_ref().unwrap().svg.clone();
    assert!(!svg.contains("malik-"), "{svg}");
    let theirs = kentos_application::preview::project(&db.app, &store, &w.owner, None, 400, None)
        .await
        .unwrap();
    assert!(
        theirs.picture.as_ref().unwrap().svg.contains("malik-0"),
        "the designer's picture is whole"
    );
    assert_ne!(seen.tag, theirs.tag);
    w.db.close().await;
}

/// docs/adr/0743 §8: a Veri girişi reads a record's attachments only as an attachments item of its forms accepts them,
/// and lists none of the project's own; its write keeps the ones it does not read, as they were.
#[tokio::test]
async fn a_veri_girisi_reads_attachments_through_an_attachments_item_and_its_write_keeps_the_rest()
{
    let Some(w) = world().await else { return };
    let db = &w.db;
    let id = Uuid::parse_str(&w.ids[0]).unwrap();
    let read = |who: &ProjectAccess| {
        let who = who.clone();
        let app = db.app.clone();
        async move {
            projects::features_by_id(&app, &who, &[id])
                .await
                .unwrap()
                .remove(0)
        }
    };
    // The editor gives Ali's first record a photo and a document.
    let mut record = read(&w.editor).await;
    let both: Vec<kentos_contracts::Attachment> = serde_json::from_value(json!([
        { "name": "cephe.jpg", "asset": "foto-1" },
        { "name": "tapu.pdf", "file": "belgeler/tapu.pdf" }
    ]))
    .unwrap();
    record.entity.base_mut().attachments = both.clone();
    changes::commit(
        &db.app,
        &w.editor,
        envelope(
            &w.editor_who,
            w.project,
            features(vec![FeatureChange::Update {
                id: record.id.clone(),
                entity: record.entity.clone(),
            }]),
            &[(record.id.as_str(), record.version.as_str())],
        ),
    )
    .await
    .unwrap();
    let names = |r: &kentos_contracts::FeatureRecord| -> Vec<String> {
        r.entity
            .base()
            .attachments
            .iter()
            .map(|a| a.name.clone())
            .collect()
    };
    // Its form has no attachments item: Ali reads none; the viewer reads both.
    assert!(names(&read(&w.ali).await).is_empty());
    assert_eq!(names(&read(&w.looker).await), ["cephe.jpg", "tapu.pdf"]);
    // A form for photos: the photo alone.
    set_forms(
        db,
        &w.owner,
        &w.pm,
        w.project,
        vec![form_v(
            "hasar",
            "cizim",
            json!([field("Durum"), field("Sorumlu"), marked("Malik")]),
            Some("Sorumlu = @kullanici_eposta"),
            false,
            None,
            Some(json!([
                field("Durum"),
                field("Sorumlu"),
                marked("Malik"),
                { "type": "attachments", "id": "fotolar", "accept": "photo" }
            ])),
        )],
    )
    .await;
    let his = read(&w.ali).await;
    assert_eq!(names(&his), ["cephe.jpg"]);
    // He writes the record as he read it: the document he never read stays, in its place.
    let mut entity = his.entity.clone();
    entity
        .base_mut()
        .attrs
        .insert("Durum".into(), "kotu".into());
    let done = changes::commit(
        &db.app,
        &w.ali,
        envelope(
            &w.ali_who,
            w.project,
            features(vec![FeatureChange::Update {
                id: his.id.clone(),
                entity,
            }]),
            &[(his.id.as_str(), his.version.as_str())],
        ),
    )
    .await;
    assert!(done.is_ok(), "{done:?}");
    let now = read(&w.editor).await;
    assert_eq!(now.entity.base().attachments, both);
    assert_eq!(now.entity.base().attrs["Durum"], "kotu");
    // The project's own attachments are not his to list; the viewer lists them.
    assert!(matches!(
        kentos_application::attachments::list(&db.app, &w.ali).await,
        Err(AppError::Forbidden(_))
    ));
    assert!(
        kentos_application::attachments::list(&db.app, &w.looker)
            .await
            .is_ok()
    );
    w.db.close().await;
}

/// docs/adr/0766: a Veri girişi makes a record through its layer's live form, within its scope and with the fields
/// it shows; a field it does not show, an object that is no record, a record out of its scope and a deletion are
/// refused. It adds the attachments its form's attachments item takes, and no other.
#[tokio::test]
async fn a_veri_girisi_makes_a_record_through_its_form_within_its_scope() {
    let Some(w) = world().await else { return };
    let db = &w.db;
    let make = |entity: Entity| {
        let (app, ali, who, project) =
            (db.app.clone(), w.ali.clone(), w.ali_who.clone(), w.project);
        async move {
            let id = Uuid::new_v4().to_string();
            changes::commit(
                &app,
                &ali,
                envelope(
                    &who,
                    project,
                    features(vec![FeatureChange::Create {
                        id: id.clone(),
                        entity,
                    }]),
                    &[],
                ),
            )
            .await
            .map(|_| id)
        }
    };
    let refused = |r: Result<String, AppError>, words: &str| match r {
        Err(AppError::Forbidden(m)) => assert!(m.contains(words), "{m}"),
        other => panic!("not refused for “{words}”: {other:?}"),
    };
    // His own new record: made, and his to read.
    let id = make(polygon(
        "cizim",
        json!({ "Durum": "iyi", "Sorumlu": ALI }),
        60.0,
    ))
    .await
    .unwrap();
    let mine = projects::features_by_id(&db.app, &w.ali, &[Uuid::parse_str(&id).unwrap()])
        .await
        .unwrap();
    assert_eq!(attrs_of(&mine[0].entity)["Durum"], "iyi");
    // Out of his scope, with a field his form does not show, an object that is no record: refused.
    refused(
        make(polygon(
            "cizim",
            json!({ "Durum": "iyi", "Sorumlu": AYSE }),
            80.0,
        ))
        .await,
        "kapsamının dışında",
    );
    refused(
        make(polygon(
            "cizim",
            json!({ "Durum": "iyi", "Sorumlu": ALI, "Not": "saha" }),
            90.0,
        ))
        .await,
        "“Not” alanı",
    );
    let text: Entity = serde_json::from_value(json!({
        "kind": "text", "id": 1, "layerId": "cizim", "attrs": { "Sorumlu": ALI },
        "p": { "x": 486500.0, "y": 4420290.0 }, "text": "Hasar", "height": 2.5, "rotation": 0.0
    }))
    .unwrap();
    refused(make(text).await, "yalnız kayıt ekler");
    // A layer no form writes takes none of his records.
    refused(
        make(polygon("mahalle", json!({ "Ad": "Merkez" }), 100.0)).await,
        "yayımlanmış formu yok",
    );
    // He deletes nothing, his own record either.
    let gone = changes::commit(
        &db.app,
        &w.ali,
        envelope(
            &w.ali_who,
            w.project,
            features(vec![FeatureChange::Delete { id: id.clone() }]),
            &[(id.as_str(), mine[0].version.as_str())],
        ),
    )
    .await;
    assert!(
        matches!(&gone, Err(AppError::Forbidden(m)) if m.contains("kayıt silmez")),
        "{gone:?}"
    );
    // A form whose attachments item takes documents: he adds an address, not a photo.
    set_forms(
        db,
        &w.owner,
        &w.pm,
        w.project,
        vec![form_v(
            "hasar",
            "cizim",
            json!([field("Durum"), field("Sorumlu"), marked("Malik")]),
            Some("Sorumlu = @kullanici_eposta"),
            false,
            None,
            Some(json!([
                field("Durum"),
                field("Sorumlu"),
                marked("Malik"),
                { "type": "attachments", "id": "belgeler", "accept": "document" }
            ])),
        )],
    )
    .await;
    let with = |list: Value| {
        let mut e = polygon("cizim", json!({ "Durum": "iyi", "Sorumlu": ALI }), 110.0);
        e.base_mut().attachments = serde_json::from_value(list).unwrap();
        e
    };
    make(with(
        json!([{ "name": "tutanak", "url": "https://belge.k.test/1" }]),
    ))
    .await
    .unwrap();
    refused(
        make(with(json!([{ "name": "cephe.jpg", "asset": "foto-1" }]))).await,
        "“cephe.jpg” eki",
    );
    w.db.close().await;
}

/// An upload of `bytes` named `name` by `who`, received whole; its id.
async fn uploaded(
    db: &TestDb,
    store: &kentos_application::blobs::Blobs,
    who: &kentos_application::identity::Actor,
    name: &str,
    bytes: &[u8],
) -> String {
    use sha2::{Digest, Sha256};
    let sha: String = Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let open = kentos_application::uploads::begin(
        &db.app,
        who,
        kentos_contracts::UploadBegin {
            name: name.into(),
            size: bytes.len() as u64,
            sha256: sha,
        },
    )
    .await
    .unwrap();
    let id = Uuid::parse_str(&open.id).unwrap();
    let scanner = kentos_application::scan::Scanner::rules_only();
    kentos_application::uploads::receive(&db.app, store, &scanner, who, id, 0, bytes)
        .await
        .unwrap();
    open.id
}

/// docs/adr/0883: a Veri girişi brings a photo from the field: it uploads it as the project's attachment, its record
/// names it (`cloud:<id>`), and it opens it again; another Veri girişi does not, nor names it in its own record. A
/// file that is no photo, and a photo no record of the project holds, are refused.
#[tokio::test]
async fn a_veri_girisi_keeps_its_field_photo_in_the_cloud_and_its_record_names_it() {
    let Some(w) = world().await else { return };
    let db = &w.db;
    let store = blobs();
    set_forms(
        db,
        &w.owner,
        &w.pm,
        w.project,
        vec![form_v(
            "hasar",
            "cizim",
            json!([field("Durum"), field("Sorumlu"), marked("Malik")]),
            Some("Sorumlu = @kullanici_eposta"),
            false,
            None,
            Some(json!([
                field("Durum"),
                field("Sorumlu"),
                marked("Malik"),
                { "type": "attachments", "id": "fotolar", "accept": "photo" }
            ])),
        )],
    )
    .await;
    let mut jpeg = vec![
        0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10, b'J', b'F', b'I', b'F', 0x00,
    ];
    jpeg.extend((0..2_000u32).map(|i| (i % 251) as u8));
    // His photo becomes the project's attachment.
    let upload = uploaded(db, &store, &w.ali_who.actor, "cephe.jpg", &jpeg).await;
    let photo = kentos_application::attachments::add(
        &db.app,
        &store,
        &w.ali,
        kentos_contracts::AttachmentCreate {
            upload_id: upload,
            note: None,
            revision: None,
        },
    )
    .await
    .unwrap();
    // His record names it; he reads it back and opens the photo.
    let id = Uuid::parse_str(&w.ids[0]).unwrap();
    let his = projects::features_by_id(&db.app, &w.ali, &[id])
        .await
        .unwrap()
        .remove(0);
    let mut entity = his.entity.clone();
    entity.base_mut().attachments = serde_json::from_value(json!([
        { "name": "cephe.jpg", "asset": format!("cloud:{}", photo.id) }
    ]))
    .unwrap();
    let done = changes::commit(
        &db.app,
        &w.ali,
        envelope(
            &w.ali_who,
            w.project,
            features(vec![FeatureChange::Update {
                id: his.id.clone(),
                entity,
            }]),
            &[(his.id.as_str(), his.version.as_str())],
        ),
    )
    .await;
    assert!(done.is_ok(), "{done:?}");
    let (_, mut file) = kentos_application::attachments::open(&db.app, &store, &w.ali, &photo.id)
        .await
        .unwrap();
    let mut got = Vec::new();
    tokio::io::AsyncReadExt::read_to_end(&mut file, &mut got)
        .await
        .unwrap();
    assert_eq!(got, jpeg);
    // The editor (who downloads) opens it too.
    assert!(
        kentos_application::attachments::open(&db.app, &store, &w.editor, &photo.id)
            .await
            .is_ok()
    );
    // Ayşe, another Veri girişi: the record is not in her reach, the photo not hers.
    let ayse_who = person(db, "ayse2", "ayse2@belediye.test").await;
    share(db, &w.owner, &ayse_who.actor, GrantRole::Entry).await;
    let ayse = open(db, &ayse_who, w.project).await;
    assert!(matches!(
        kentos_application::attachments::open(&db.app, &store, &ayse, &photo.id).await,
        Err(AppError::NotFound(_))
    ));
    // Nor does Ali name a photo he did not add, nor bring a file that is no photo.
    let other = uploaded(db, &store, &w.editor_who.actor, "plan.jpg", &jpeg).await;
    let theirs = kentos_application::attachments::add(
        &db.app,
        &store,
        &w.editor,
        kentos_contracts::AttachmentCreate {
            upload_id: other,
            note: None,
            revision: None,
        },
    )
    .await
    .unwrap();
    let second = Uuid::parse_str(&w.ids[1]).unwrap();
    let rec = projects::features_by_id(&db.app, &w.ali, &[second])
        .await
        .unwrap()
        .remove(0);
    let mut entity = rec.entity.clone();
    entity.base_mut().attachments = serde_json::from_value(json!([
        { "name": "plan.jpg", "asset": format!("cloud:{}", theirs.id) }
    ]))
    .unwrap();
    let named = changes::commit(
        &db.app,
        &w.ali,
        envelope(
            &w.ali_who,
            w.project,
            features(vec![FeatureChange::Update {
                id: rec.id.clone(),
                entity,
            }]),
            &[(rec.id.as_str(), rec.version.as_str())],
        ),
    )
    .await;
    assert!(
        matches!(&named, Err(AppError::Forbidden(m)) if m.contains("siz eklemediniz")),
        "{named:?}"
    );
    let pdf = uploaded(
        db,
        &store,
        &w.ali_who.actor,
        "tutanak.pdf",
        b"%PDF-1.4\n%%EOF\n",
    )
    .await;
    let refused = kentos_application::attachments::add(
        &db.app,
        &store,
        &w.ali,
        kentos_contracts::AttachmentCreate {
            upload_id: pdf,
            note: None,
            revision: None,
        },
    )
    .await;
    assert!(
        matches!(&refused, Err(AppError::Forbidden(m)) if m.contains("yalnız fotoğraf")),
        "{:?}",
        refused.map(|_| ())
    );
    // A photo that is not the project's: refused for anyone.
    let rec = projects::features_by_id(&db.app, &w.editor, &[second])
        .await
        .unwrap()
        .remove(0);
    let mut entity = rec.entity.clone();
    entity.base_mut().attachments = serde_json::from_value(json!([
        { "name": "yok.jpg", "asset": format!("cloud:{}", Uuid::now_v7()) }
    ]))
    .unwrap();
    let gone = changes::commit(
        &db.app,
        &w.editor,
        envelope(
            &w.editor_who,
            w.project,
            features(vec![FeatureChange::Update {
                id: rec.id.clone(),
                entity,
            }]),
            &[(rec.id.as_str(), rec.version.as_str())],
        ),
    )
    .await;
    assert!(
        matches!(&gone, Err(AppError::Invalid { message, .. }) if message.contains("bu projenin eki değil")),
        "{gone:?}"
    );
    w.db.close().await;
}

/// The envelope of `project.forms.deploy` with `input`.
fn deploy_envelope(
    who: &tenancy::Access,
    project: Uuid,
    input: Value,
) -> kentos_contracts::CommandEnvelope {
    kentos_contracts::CommandEnvelope {
        command_name: kentos_contracts::PROJECT_FORMS_DEPLOY.into(),
        version: kentos_contracts::PROJECT_FORMS_DEPLOY_VERSION,
        tenant_id: who.tenant.to_string(),
        project_id: project.to_string(),
        request_id: format!("istek-{}", Uuid::new_v4()),
        idempotency_key: Uuid::new_v4().to_string(),
        expected_versions: Default::default(),
        input,
    }
}

/// docs/adr/0884: a form's audience: set by whoever publishes forms, read by them; a Veri girişi outside it does not
/// have the form, and a layer whose every live form is not theirs is closed to them.
#[tokio::test]
async fn a_form_s_audience_leaves_it_out_for_a_veri_girisi_outside() {
    let Some(w) = world().await else { return };
    let db = &w.db;
    let ali_id = w.ali_who.actor.user_id.to_string();
    let deployment = json!({ "audiences": [{ "form": "hasar", "users": [ali_id] }] });
    // An editor does not publish: refused; an unknown form: refused.
    let by_editor = kentos_application::form_deployment::deploy(
        &db.app,
        &w.editor,
        deploy_envelope(&w.editor_who, w.project, deployment.clone()),
    )
    .await;
    assert!(
        matches!(by_editor, Err(AppError::Forbidden(_))),
        "{by_editor:?}"
    );
    let unknown = kentos_application::form_deployment::deploy(
        &db.app,
        &w.owner,
        deploy_envelope(
            &w.pm,
            w.project,
            json!({ "audiences": [{ "form": "yok", "users": [] }] }),
        ),
    )
    .await;
    assert!(
        matches!(&unknown, Err(AppError::Invalid { message, .. }) if message.contains("“yok” kimlikli form yok")),
        "{unknown:?}"
    );
    kentos_application::form_deployment::deploy(
        &db.app,
        &w.owner,
        deploy_envelope(&w.pm, w.project, deployment.clone()),
    )
    .await
    .unwrap();
    let read = kentos_application::form_deployment::read(&db.app, &w.owner)
        .await
        .unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap(), deployment);
    assert!(
        kentos_application::form_deployment::read(&db.app, &w.ali)
            .await
            .is_err()
    );
    // Ali has the form: his records; Ayşe does not: the layer is closed to her.
    let records = |who: ProjectAccess| {
        let app = db.app.clone();
        async move {
            projects::features(&app, &who, None, 100)
                .await
                .unwrap()
                .features
                .len()
        }
    };
    assert_eq!(records(w.ali.clone()).await, 2);
    assert_eq!(records(w.ayse.clone()).await, 0);
    let ayse_id = w.ids[2].clone();
    let hers = projects::features_by_id(&db.app, &w.owner, &[Uuid::parse_str(&ayse_id).unwrap()])
        .await
        .unwrap()
        .remove(0);
    let ayse_who = kentos_application::tenancy::access(&db.app, &w.ayse.actor, w.ayse.tenant)
        .await
        .unwrap();
    let write = changes::commit(
        &db.app,
        &w.ayse,
        envelope(
            &ayse_who,
            w.project,
            features(vec![FeatureChange::Update {
                id: ayse_id.clone(),
                entity: polygon("cizim", json!({ "Durum": "kotu", "Sorumlu": AYSE }), 40.0),
            }]),
            &[(ayse_id.as_str(), hers.version.as_str())],
        ),
    )
    .await;
    assert!(
        matches!(
            write,
            Err(AppError::Forbidden(_)) | Err(AppError::NotFound(_))
        ),
        "{write:?}"
    );
    w.db.close().await;
}

#[tokio::test]
async fn an_export_is_cut_for_its_asker_and_refused_when_the_reach_changed_while_it_ran() {
    let Some(w) = world().await else { return };
    let db = &w.db;
    let store = blobs();
    let limits = JobLimits::default();
    let ask = |who: &ProjectAccess, request: &str| {
        let who = who.clone();
        let request = request.to_owned();
        let db = &db.app;
        let limits = &limits;
        async move {
            jobs::create(
                db,
                &who,
                ServerJobCreate {
                    kind: "project.export".into(),
                    input: json!({}),
                    request_id: request,
                    timeout_seconds: None,
                    fresh: false,
                },
                limits,
            )
            .await
            .unwrap()
        }
    };
    let read_artifact = |job: &kentos_contracts::ServerJob| {
        let id = Uuid::parse_str(&job.id).unwrap();
        let who = w.editor.clone();
        let (db, store) = (&db.app, &store);
        async move {
            let (_, mut file) = jobs::artifact(db, store, &who, id).await.unwrap();
            let mut bytes = Vec::new();
            tokio::io::AsyncReadExt::read_to_end(&mut file, &mut bytes)
                .await
                .unwrap();
            bytes
        }
    };
    // The editor's export is cut.
    let first = ask(&w.editor, "bir").await;
    let done = jobs::work_once(&db.app, &store, Uuid::now_v7(), LEASE, &limits)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(done.state, ServerJobState::Succeeded);
    let attrs = attrs_in(&read_artifact(&first).await);
    assert!(attrs.iter().all(|a| !a.contains_key("Malik")), "{attrs:?}");

    // A field marked while the job runs: what it built was cut by the marks as they were, so it is refused.
    let second = ask(&w.editor, "iki").await;
    let (pm, owner, project) = (&w.pm, &w.owner, w.project);
    let done = work_once_between(&db.app, &store, Uuid::now_v7(), LEASE, &limits, || async {
        set_forms(
            db,
            owner,
            pm,
            project,
            vec![form(
                "hasar",
                "cizim",
                json!([field("Durum"), field("Sorumlu"), marked("Malik")]),
                Some("Sorumlu = @kullanici_eposta"),
                false,
                Some(json!([
                    field("Durum"),
                    field("Sorumlu"),
                    marked("Malik"),
                    marked("Not")
                ])),
            )],
        )
        .await;
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(done.state, ServerJobState::Failed);
    let failed = jobs::get(&db.app, &w.editor, Uuid::parse_str(&second.id).unwrap())
        .await
        .unwrap();
    assert_eq!(
        failed.error.as_ref().unwrap().code,
        "reach_changed",
        "{failed:?}"
    );
    assert!(failed.artifact.is_none());

    // A form designer demoted to editor while the export runs: the copy built whole is refused.
    let designer = person(db, "tasarimci", "tasarim@belediye.test").await;
    share(db, &w.owner, &designer.actor, GrantRole::Manager).await;
    let by = open(db, &designer, w.project).await;
    let third = ask(&by, "uc").await;
    let (owner, actor) = (&w.owner, &designer.actor);
    let done = work_once_between(&db.app, &store, Uuid::now_v7(), LEASE, &limits, || async {
        share(db, owner, actor, GrantRole::Editor).await;
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(done.state, ServerJobState::Failed);
    let failed = jobs::get(&db.app, &w.owner, Uuid::parse_str(&third.id).unwrap())
        .await
        .unwrap();
    assert_eq!(
        failed.error.as_ref().unwrap().code,
        "reach_changed",
        "{failed:?}"
    );
    w.db.close().await;
}
