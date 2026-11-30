//! A form's workflow on the server (docs/adr/0767, its audit 0769, dört göz 0884): a record's state changes only by one of the workflow's steps. A
//! Veri girişi takes the steps from the first state or a draft state (it sends; the centre decides); a locked record
//! takes only a step's reason; a step that asks a valid record or a reason refuses one without. A writer the form
//! does not judge (its rules not enforced) is free, as on every other path. Real database
//! (`KENTOS_TEST_DB=required` makes a missing one a failure).

use crate::common;

use common::{envelope, member, new_project, open, share};
use kentos_application::access::ProjectAccess;
use kentos_application::{AppError, changes, projects, tenancy};
use kentos_contracts::{
    DocumentSnapshotV1, Entity, FeatureChange, GrantRole, LayerNode, ProjectChanges, ProjectPatch,
    ProjectSettings, TenantRole,
};
use kentos_postgres::testing::TestDb;
use serde_json::{Value, json};
use uuid::Uuid;

const SAMPLE: &str = include_str!("../../../../../fixtures/document/v1/sample.json");

fn layers() -> Vec<LayerNode> {
    serde_json::from_value(json!([{
        "id": "ariza", "name": "Arıza", "type": "layer", "visible": true, "locked": false, "expanded": true,
        "style": { "color": "ink", "lineType": "continuous", "lineWeight": 0.25 }, "children": [],
        "fields": [
            { "name": "Durum", "kind": "text", "values": [
                { "code": "taslak", "label": "Taslak" }, { "code": "gonderildi", "label": "Gönderildi" },
                { "code": "onaylandi", "label": "Onaylandı" }, { "code": "iade", "label": "İade edildi" }
            ] },
            { "name": "Aciklama", "kind": "text" },
            { "name": "Gerekce", "kind": "text" },
            { "name": "Gecmis", "kind": "text" }
        ]
    }]))
    .unwrap()
}

/// The fault form: the description required; Gönder (from a draft, asks a valid record), Onayla, Geri gönder (with a
/// reason); sent and approved records locked; the log in Gecmis. `enforce`: its rules hold on every path.
fn form(enforce: bool) -> Value {
    let body = json!({ "revision": 1, "items": [
        { "type": "field", "id": "aciklama", "field": "Aciklama", "required": true }
    ], "workflow": {
        "field": "Durum", "initial": "taslak", "locked": ["gonderildi", "onaylandi"], "drafts": ["taslak", "iade"],
        "log": "Gecmis",
        "steps": [
            { "label": "Gönder", "from": ["taslak", "iade"], "to": "gonderildi", "valid": true },
            { "label": "Onayla", "from": ["gonderildi"], "to": "onaylandi" },
            { "label": "Geri gönder", "from": ["gonderildi"], "to": "iade", "reason": "Gerekce" }
        ]
    }});
    let typed: kentos_contracts::FormBody = serde_json::from_value(body.clone()).unwrap();
    let mut f = json!({ "id": "ariza", "name": "Arıza formu", "layer": "ariza", "draft": body,
        "releases": [{ "version": 1, "digest": kentos_contracts::body_digest(&typed), "body": body }] });
    if enforce {
        f["enforce"] = json!(true);
    }
    f
}

async fn meta_of(db: &TestDb, project: Uuid) -> String {
    let meta: i64 = sqlx::query_scalar("select meta_version from kentos.project where id = $1")
        .bind(project)
        .fetch_one(&db.owner)
        .await
        .unwrap();
    meta.to_string()
}

async fn set_form(
    db: &TestDb,
    owner: &ProjectAccess,
    pm: &tenancy::Access,
    project: Uuid,
    f: Value,
) {
    let mut settings: ProjectSettings = DocumentSnapshotV1::from_json(SAMPLE).unwrap().settings;
    settings.forms = serde_json::from_value(json!([f])).unwrap();
    let meta = meta_of(db, project).await;
    let done = changes::commit(
        &db.app,
        owner,
        envelope(
            pm,
            project,
            ProjectChanges {
                features: Vec::new(),
                blocks: Vec::new(),
                project: Some(ProjectPatch {
                    settings: Some(settings),
                    layers: Some(layers()),
                    active_layer: Some("ariza".into()),
                    ..ProjectPatch::default()
                }),
            },
            &[("@project", meta.as_str())],
        ),
    )
    .await;
    assert!(done.is_ok(), "{done:?}");
}

fn fault(attrs: Value, x: f64) -> Entity {
    serde_json::from_value(json!({
        "kind": "point", "id": 1, "layerId": "ariza", "attrs": attrs,
        "p": { "x": 486500.0 + x, "y": 4420200.0 }
    }))
    .unwrap()
}

struct World {
    db: TestDb,
    pm: tenancy::Access,
    owner: ProjectAccess,
    project: Uuid,
    editor: ProjectAccess,
    editor_who: tenancy::Access,
    ali: ProjectAccess,
    ali_who: tenancy::Access,
}

async fn world() -> Option<World> {
    let db = TestDb::create().await?;
    kentos_application::admin::create_tenant(&db.owner, "buro", "Büro", 6)
        .await
        .unwrap();
    let pm = member(&db, "buro", "yonetici", TenantRole::ProjectManager).await;
    let editor_who = member(&db, "buro", "duzenleyici", TenantRole::Viewer).await;
    let ali_who = member(&db, "buro", "ali", TenantRole::Viewer).await;
    let project = new_project(&db, &pm, "Arızalar").await;
    let owner = open(&db, &pm, project).await;
    share(&db, &owner, &editor_who.actor, GrantRole::Editor).await;
    share(&db, &owner, &ali_who.actor, GrantRole::Entry).await;
    let editor = open(&db, &editor_who, project).await;
    let ali = open(&db, &ali_who, project).await;
    set_form(&db, &owner, &pm, project, form(false)).await;
    Some(World {
        db,
        pm,
        owner,
        project,
        editor,
        editor_who,
        ali,
        ali_who,
    })
}

impl World {
    /// A new fault by the editor; its id.
    async fn made(&self, attrs: Value, x: f64) -> String {
        let id = Uuid::new_v4().to_string();
        changes::commit(
            &self.db.app,
            &self.editor,
            envelope(
                &self.editor_who,
                self.project,
                ProjectChanges {
                    features: vec![FeatureChange::Create {
                        id: id.clone(),
                        entity: fault(attrs, x),
                    }],
                    blocks: Vec::new(),
                    project: None,
                },
                &[],
            ),
        )
        .await
        .unwrap();
        id
    }

    /// `who` writes `id`'s attributes as `attrs`, at the version it holds now.
    async fn write(
        &self,
        who: &ProjectAccess,
        whose: &tenancy::Access,
        id: &str,
        attrs: Value,
    ) -> Result<(), AppError> {
        let record =
            projects::features_by_id(&self.db.app, &self.editor, &[Uuid::parse_str(id).unwrap()])
                .await
                .unwrap()
                .remove(0);
        let mut entity = record.entity.clone();
        entity.base_mut().attrs = serde_json::from_value(attrs).unwrap();
        changes::commit(
            &self.db.app,
            who,
            envelope(
                whose,
                self.project,
                ProjectChanges {
                    features: vec![FeatureChange::Update {
                        id: id.to_owned(),
                        entity,
                    }],
                    blocks: Vec::new(),
                    project: None,
                },
                &[(id, record.version.as_str())],
            ),
        )
        .await
        .map(|_| ())
    }
}

fn refused(r: Result<(), AppError>, words: &str) {
    match r {
        Err(AppError::Forbidden(m)) | Err(AppError::Invalid { message: m, .. }) => {
            assert!(m.contains(words), "“{words}” not in: {m}")
        }
        other => panic!("not refused for “{words}”: {other:?}"),
    }
}

#[tokio::test]
async fn a_veri_girisi_sends_by_a_step_and_the_centre_decides() {
    let Some(w) = world().await else { return };
    let (ali, ali_who) = (&w.ali, &w.ali_who);
    let id = w.made(json!({ "Aciklama": "Vana sızdırıyor" }), 0.0).await;
    let line = "Ali · Gönder (Taslak → Gönderildi)";
    // Gönder from the first state: his to take.
    w.write(
        ali,
        ali_who,
        &id,
        json!({ "Aciklama": "Vana sızdırıyor", "Durum": "gonderildi", "Gecmis": line }),
    )
    .await
    .unwrap();
    // The audit row says by which form's release and which step (docs/adr/0769), no value of the record.
    let detail: Value = sqlx::query_scalar(
        "select detail from kentos.audit_event where project_id = $1 and action = 'project.changes' order by id desc limit 1",
    )
    .bind(w.project)
    .fetch_one(&w.db.owner)
    .await
    .unwrap();
    assert_eq!(
        detail["forms"],
        json!([{ "form": "ariza", "release": 1, "records": 1 }])
    );
    assert_eq!(
        detail["steps"],
        json!([{ "record": id, "form": "ariza", "release": 1, "step": "Gönder", "from": "taslak", "to": "gonderildi" }])
    );
    assert!(!detail.to_string().contains("Vana"), "{detail}");
    // Onayla from a sent record: not his.
    refused(
        w.write(
            ali,
            ali_who,
            &id,
            json!({ "Aciklama": "Vana sızdırıyor", "Durum": "onaylandi", "Gecmis": line }),
        )
        .await,
        "Veri girişi “Onayla” adımını atamaz",
    );
    // A state no step leads to.
    let other = w.made(json!({ "Aciklama": "Kapak kırık" }), 10.0).await;
    refused(
        w.write(
            ali,
            ali_who,
            &other,
            json!({ "Aciklama": "Kapak kırık", "Durum": "onaylandi" }),
        )
        .await,
        "bu iki durum arasında adım yok",
    );
    // Gönder asks a valid record: the description is required.
    let empty = w.made(json!({}), 20.0).await;
    refused(
        w.write(ali, ali_who, &empty, json!({ "Durum": "gonderildi" }))
            .await,
        "geçerli bir kayıt ister",
    );
    w.db.close().await;
}

#[tokio::test]
async fn an_enforcing_form_judges_the_centre_s_steps_too() {
    let Some(w) = world().await else { return };
    set_form(&w.db, &w.owner, &w.pm, w.project, form(true)).await;
    let id = w.made(json!({ "Aciklama": "Vana sızdırıyor" }), 0.0).await;
    let (ed, ed_who) = (&w.editor, &w.editor_who);
    w.write(
        ed,
        ed_who,
        &id,
        json!({ "Aciklama": "Vana sızdırıyor", "Durum": "gonderildi" }),
    )
    .await
    .unwrap();
    // A sent record is locked: its description does not change with a step.
    refused(
        w.write(
            ed,
            ed_who,
            &id,
            json!({ "Aciklama": "Başka", "Durum": "iade", "Gerekce": "Eksik" }),
        )
        .await,
        "durumundaki kayıt değiştirilemez",
    );
    // Geri gönder names a reason: refused without, taken with.
    refused(
        w.write(
            ed,
            ed_who,
            &id,
            json!({ "Aciklama": "Vana sızdırıyor", "Durum": "iade" }),
        )
        .await,
        "gerekçesi",
    );
    w.write(
        ed,
        ed_who,
        &id,
        json!({ "Aciklama": "Vana sızdırıyor", "Durum": "iade", "Gerekce": "Fotoğraf yok" }),
    )
    .await
    .unwrap();
    // Back in a draft state: the Veri girişi sends it again.
    w.write(
        &w.ali,
        &w.ali_who,
        &id,
        json!({ "Aciklama": "Vana sızdırıyor, fotoğraf eklendi", "Durum": "gonderildi", "Gerekce": "Fotoğraf yok" }),
    )
    .await
    .unwrap();
    w.db.close().await;
}

#[tokio::test]
async fn a_form_that_does_not_enforce_leaves_the_centre_free() {
    let Some(w) = world().await else { return };
    let id = w.made(json!({ "Aciklama": "Vana sızdırıyor" }), 0.0).await;
    // The editor's own path is not the form's: no step asked (docs/adr/0428 §2).
    w.write(
        &w.editor,
        &w.editor_who,
        &id,
        json!({ "Aciklama": "Vana sızdırıyor", "Durum": "onaylandi" }),
    )
    .await
    .unwrap();
    w.db.close().await;
}

/// docs/adr/0884 §2: with dört göz, the decision on a sent record is not its sender's: the editor who sent it does not
/// approve it, another editor does. Without it, the sender may.
#[tokio::test]
async fn dort_goz_keeps_the_decision_from_the_one_who_sent() {
    let Some(w) = world().await else { return };
    set_form(&w.db, &w.owner, &w.pm, w.project, form(true)).await;
    let other_who = member(&w.db, "buro", "ikinci", TenantRole::Viewer).await;
    share(&w.db, &w.owner, &other_who.actor, GrantRole::Editor).await;
    let other = open(&w.db, &other_who, w.project).await;
    let deploy = |four_eyes: bool| kentos_contracts::CommandEnvelope {
        command_name: kentos_contracts::PROJECT_FORMS_DEPLOY.into(),
        version: kentos_contracts::PROJECT_FORMS_DEPLOY_VERSION,
        tenant_id: w.pm.tenant.to_string(),
        project_id: w.project.to_string(),
        request_id: format!("istek-{}", Uuid::new_v4()),
        idempotency_key: Uuid::new_v4().to_string(),
        expected_versions: Default::default(),
        input: json!({ "fourEyes": four_eyes }),
    };
    kentos_application::form_deployment::deploy(&w.db.app, &w.owner, deploy(true))
        .await
        .unwrap();
    let (ed, ed_who) = (&w.editor, &w.editor_who);
    let id = w.made(json!({ "Aciklama": "Vana sızdırıyor" }), 0.0).await;
    w.write(
        ed,
        ed_who,
        &id,
        json!({ "Aciklama": "Vana sızdırıyor", "Durum": "gonderildi" }),
    )
    .await
    .unwrap();
    refused(
        w.write(
            ed,
            ed_who,
            &id,
            json!({ "Aciklama": "Vana sızdırıyor", "Durum": "onaylandi" }),
        )
        .await,
        "Dört göz",
    );
    w.write(
        &other,
        &other_who,
        &id,
        json!({ "Aciklama": "Vana sızdırıyor", "Durum": "onaylandi" }),
    )
    .await
    .unwrap();
    // Without dört göz the sender decides.
    kentos_application::form_deployment::deploy(&w.db.app, &w.owner, deploy(false))
        .await
        .unwrap();
    let next = w.made(json!({ "Aciklama": "Kapak kırık" }), 10.0).await;
    w.write(
        ed,
        ed_who,
        &next,
        json!({ "Aciklama": "Kapak kırık", "Durum": "gonderildi" }),
    )
    .await
    .unwrap();
    w.write(
        ed,
        ed_who,
        &next,
        json!({ "Aciklama": "Kapak kırık", "Durum": "onaylandi" }),
    )
    .await
    .unwrap();
    w.db.close().await;
}
