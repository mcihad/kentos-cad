//! Stored copies as their callers take them (docs/adr/0743 §7): a file project's revision and a checkpoint cut for
//! whoever may not read all of them, the picture drawn from the cut, and no file commit over a base its committer
//! takes cut.

use crate::common;
use crate::project_files::{MINIMAL, commit, commit_envelope, file_project, sha, upload};

use common::{blobs, member, open};
use kentos_application::access::ProjectAccess;
use kentos_application::blobs::Blobs;
use kentos_application::{AppError, admin, files};
use kentos_contracts::{GrantRole, TenantRole};
use kentos_postgres::testing::TestDb;
use uuid::Uuid;

/// A drawing whose first layer keeps `Malik`, marked `redact` by the file's own form; a parcel holds `malik-0` and a
/// text writes it.
fn marked_drawing() -> Vec<u8> {
    let mut doc = kentos_kcad::decode(MINIMAL).unwrap();
    let layer = doc.layers[0].id.clone();
    doc.layers[0].fields =
        serde_json::from_value(serde_json::json!([{ "name": "Malik", "kind": "text" }])).unwrap();
    let body = serde_json::json!({ "revision": 1, "items": [
        { "type": "field", "id": "malik", "field": "Malik", "redact": true }
    ]});
    let typed: kentos_contracts::FormBody = serde_json::from_value(body.clone()).unwrap();
    doc.settings.forms = serde_json::from_value(serde_json::json!([{
        "id": "tapu", "name": "Tapu", "layer": layer, "draft": body,
        "releases": [{ "version": 1, "digest": kentos_contracts::body_digest(&typed), "body": body }]
    }]))
    .unwrap();
    doc.entities.push(
        serde_json::from_value(serde_json::json!({
            "kind": "polygon", "id": 901, "layerId": layer, "attrs": { "Malik": "malik-0" },
            "pts": [{ "x": 0.0, "y": 0.0 }, { "x": 10.0, "y": 0.0 }, { "x": 10.0, "y": 8.0 }]
        }))
        .unwrap(),
    );
    doc.entities.push(
        serde_json::from_value(serde_json::json!({
            "kind": "text", "id": 902, "layerId": layer, "attrs": {}, "p": { "x": 0.0, "y": 12.0 },
            "text": "Sahibi: malik-0", "height": 2.5, "rotation": 0.0
        }))
        .unwrap(),
    );
    for _ in 0..2 {
        doc.uids
            .push(serde_json::from_value(serde_json::json!(Uuid::now_v7().to_string())).unwrap());
    }
    kentos_kcad::encode(&doc).unwrap()
}

/// A file project “Ada 12 dosyası” of Ayşe (Proje yöneticisi, she designs forms) whose first revision is the marked
/// drawing; Veli shares it as `role`. The store, Ayşe's access, Veli's.
async fn shared_marked(db: &TestDb, role: GrantRole) -> (Blobs, ProjectAccess, ProjectAccess) {
    admin::create_tenant(&db.owner, "buro", "Harita Bürosu", 3)
        .await
        .unwrap();
    let ayse = member(db, "buro", "ayse", TenantRole::ProjectManager).await;
    let veli = member(db, "buro", "veli", TenantRole::Viewer).await;
    let project = file_project(db, &ayse, "Ada 12 dosyası").await;
    let by = open(db, &ayse, project).await;
    common::share(db, &by, &veli.actor, role).await;
    let other = open(db, &veli, project).await;
    let store = blobs();
    let up = upload(db, &store, &by, &marked_drawing()).await.unwrap();
    commit(db, &store, commit_envelope(&by, up, "0"), &by)
        .await
        .unwrap();
    (store, by, other)
}

/// docs/adr/0743 §6: a file project's picture for a reader who does not design forms is drawn from the revision cut by
/// the forms the file itself holds (a revision does not bring its forms into the project's row): a text holding a
/// marked value as words shows it hidden. The form designer's picture is whole, kept and tagged apart.
#[tokio::test]
async fn a_revisions_picture_is_cut_by_the_files_own_forms_for_who_does_not_design_them() {
    let Some(db) = TestDb::create().await else {
        return;
    };
    let (store, by, looker) = shared_marked(&db, GrantRole::Viewer).await;
    let seen = kentos_application::preview::project(&db.app, &store, &looker, None, 400, None)
        .await
        .unwrap();
    let svg = seen.picture.as_ref().unwrap().svg.clone();
    assert!(!svg.contains("malik-0"), "{svg}");
    let theirs = kentos_application::preview::project(&db.app, &store, &by, None, 400, None)
        .await
        .unwrap();
    assert!(
        theirs.picture.as_ref().unwrap().svg.contains("malik-0"),
        "the designer's picture is whole"
    );
    assert_ne!(seen.tag, theirs.tag);
    // Kept apart: the viewer's again is the cut one, from the kept picture.
    let again = kentos_application::preview::project(&db.app, &store, &looker, None, 400, None)
        .await
        .unwrap();
    assert!(!again.picture.unwrap().svg.contains("malik-0"));
}

/// The revision itself: the viewer takes it cut (no `Malik`, the text's value hidden, its own SHA-256), the form
/// designer as it was written.
#[tokio::test]
async fn a_revision_is_cut_for_a_viewer_by_the_files_own_forms() {
    let Some(db) = TestDb::create().await else {
        return;
    };
    let (store, by, looker) = shared_marked(&db, GrantRole::Viewer).await;
    let (info, whole) = files::download(&db.app, &store, &by, 1).await.unwrap();
    assert!(!whole.is_cut());
    assert_eq!(sha(&whole.into_bytes().await.unwrap()), info.sha256);
    let (_, cut) = files::download(&db.app, &store, &looker, 1).await.unwrap();
    let kentos_application::stored_copy::Copy::Cut { bytes, sha256 } = cut else {
        panic!("the viewer took the revision whole");
    };
    assert_ne!(sha256, info.sha256);
    let doc = kentos_kcad::decode(&bytes).unwrap();
    let words: Vec<String> = doc
        .entities
        .iter()
        .map(|e| match e {
            kentos_contracts::Entity::Text(t) => t.text.clone(),
            other => serde_json::to_string(&other.base().attrs).unwrap(),
        })
        .collect();
    assert!(words.iter().all(|w| !w.contains("malik-0")), "{words:?}");
    assert!(words.iter().any(|w| w == "Sahibi: ‹gizli›"), "{words:?}");
    // The same caller takes the same bytes again: a download cut short goes on.
    let (_, again) = files::download(&db.app, &store, &looker, 1).await.unwrap();
    assert_eq!(again.into_bytes().await.unwrap(), bytes);
}

/// An editor who does not design forms takes the revision cut, so cannot save over it: the values it never had would
/// go. The form designer saves; nothing marked, the editor saves too.
#[tokio::test]
async fn no_file_commit_over_a_revision_its_committer_takes_cut() {
    let Some(db) = TestDb::create().await else {
        return;
    };
    let (store, by, editor) = shared_marked(&db, GrantRole::Editor).await;
    let (_, cut) = files::download(&db.app, &store, &editor, 1).await.unwrap();
    assert!(cut.is_cut());
    let cut = cut.into_bytes().await.unwrap();
    let up = upload(&db, &store, &editor, &cut).await.unwrap();
    match commit(&db, &store, commit_envelope(&editor, up, "1"), &editor).await {
        Err(AppError::Forbidden(m)) => {
            assert!(m.contains("gizli değerler projeden silinirdi"), "{m}")
        }
        other => panic!("a save over a cut base: {:?}", other.map(|c| c.revision)),
    }
    assert_eq!(
        files::list(&db.app, &by).await.unwrap().current.as_deref(),
        Some("1")
    );
    // The designer saves; then, with the form gone from the file, the editor does too.
    let plain = MINIMAL.to_vec();
    let up = upload(&db, &store, &by, &plain).await.unwrap();
    commit(&db, &store, commit_envelope(&by, up, "1"), &by)
        .await
        .unwrap();
    let (_, now) = files::download(&db.app, &store, &editor, 2).await.unwrap();
    assert!(!now.is_cut());
    let up = upload(&db, &store, &editor, &plain).await.unwrap();
    commit(&db, &store, commit_envelope(&editor, up, "2"), &editor)
        .await
        .unwrap();
}
