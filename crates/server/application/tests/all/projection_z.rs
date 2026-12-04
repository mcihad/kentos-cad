//! A drawing object's PostGIS geometry with its Zs (docs/adr/9407 decision 31), on a real PostGIS: an XYZ object's
//! is `geometry(…Z)` with every position's Z, an arc's inner points between their edge's ends; one mixing positions
//! with and without a Z stays in plan; a point keeps its Z as its source. The rows of an older projection version are
//! made anew by the rebuild `kentosd migrate` runs, their versions kept; run again, it finds none.

use kentos_application::cad::PROJECTION_VERSION;
use kentos_application::projections::{self, Rebuilt};
use kentos_application::{admin, changes, projects};
use kentos_contracts::{Entity, FeatureChange, ProjectChanges, TenantRole};
use kentos_postgres::testing::TestDb;
use serde_json::json;
use uuid::Uuid;

use crate::common::{envelope, member, new_project, open};

/// The objects, in TM coordinates: a road's axis with an arc, every vertex with its Z; the same with old data's vertex
/// without one; a circle in its plane; a point with its Z.
fn objects() -> Vec<Entity> {
    let v = |x: f64, y: f64, z: serde_json::Value| json!({ "x": 486_500.0 + x, "y": 4_420_200.0 + y, "z": z });
    let path = |z1: serde_json::Value| {
        json!({ "kind": "polyline", "id": 1, "layerId": "cizim", "attrs": {},
            "pts": [v(0.0, 0.0, json!(1043.25)), v(20.0, 0.0, z1), v(20.0, 30.0, json!(1047.0))],
            "bulges": [0.5, 0] })
    };
    [
        path(json!(1045.75)),
        path(json!(null)),
        json!({ "kind": "circle", "id": 1, "layerId": "cizim", "attrs": {},
            "c": { "x": 486_600.0, "y": 4_420_200.0 }, "r": 5, "z": 1040.5 }),
        json!({ "kind": "point", "id": 1, "layerId": "cizim", "attrs": {}, "p": v(50.0, 50.0, json!(1041.0)) }),
    ]
    .into_iter()
    .map(|j| serde_json::from_value(j).unwrap())
    .collect()
}

/// A row as PostGIS holds it: its dimensions, its Zs' range (none in plan), its source, its rules' and its own version.
type Held = (i16, Option<f64>, Option<f64>, String, i32, i64);

async fn held(db: &TestDb, id: Uuid) -> Held {
    sqlx::query_as(
        "select public.st_ndims(geom),
                case when public.st_ndims(geom) = 3 then public.st_zmin(geom) end,
                case when public.st_ndims(geom) = 3 then public.st_zmax(geom) end,
                source_kind, projection_version, version
           from kentos.feature where id = $1",
    )
    .bind(id)
    .fetch_one(&db.owner)
    .await
    .unwrap()
}

#[tokio::test]
async fn an_xyz_objects_geometry_has_its_zs_and_older_rows_are_made_anew() {
    let Some(db) = TestDb::create().await else {
        return;
    };
    admin::create_tenant(&db.owner, "buro", "Büro", 5)
        .await
        .unwrap();
    let ayse = member(&db, "buro", "ayse", TenantRole::ProjectManager).await;
    let project = new_project(&db, &ayse, "Kotlu").await;
    let ayse_p = open(&db, &ayse, project).await;
    let sent = objects();
    let ids: Vec<Uuid> = sent.iter().map(|_| Uuid::new_v4()).collect();
    let features = ids
        .iter()
        .zip(&sent)
        .map(|(id, entity)| FeatureChange::Create {
            id: id.to_string(),
            entity: entity.clone(),
        })
        .collect();
    let input = ProjectChanges {
        blocks: Vec::new(),
        features,
        project: None,
    };
    changes::commit(&db.app, &ayse_p, envelope(&ayse, project, input, &[]))
        .await
        .unwrap();
    let v = PROJECTION_VERSION;
    let want: [Held; 4] = [
        (3, Some(1043.25), Some(1047.0), "cad".into(), v, 1),
        (2, None, None, "cad".into(), v, 1),
        (3, Some(1040.5), Some(1040.5), "cad".into(), v, 1),
        (3, Some(1041.0), Some(1041.0), "geom".into(), v, 1),
    ];
    for (id, want) in ids.iter().zip(&want) {
        assert_eq!(&held(&db, *id).await, want, "{id}");
    }
    // The arc's first inner point: its edge's Z by angle, between the edge's ends.
    let (z, valid): (f64, bool) = sqlx::query_as(
        "select public.st_z(public.st_pointn(geom, 2)), public.st_isvalid(geom) from kentos.feature where id = $1",
    )
    .bind(ids[0])
    .fetch_one(&db.owner)
    .await
    .unwrap();
    assert!(valid && z > 1043.25 && z < 1045.75, "{z}");
    // Every object comes back as it was sent, the point's Z read from its geometry.
    let back = projects::features_by_id(&db.app, &ayse_p, &ids)
        .await
        .unwrap();
    assert_eq!(back.len(), sent.len());
    for record in &back {
        let at = ids
            .iter()
            .position(|id| id.to_string() == record.id)
            .unwrap();
        let mut got = serde_json::to_value(&record.entity).unwrap();
        got["id"] = 1.into();
        assert_eq!(
            got,
            serde_json::to_value(&sent[at]).unwrap(),
            "{}",
            record.id
        );
    }

    // Rows of the older rules: the definitions' geometry in plan, as version 1 wrote it.
    sqlx::query(
        "update kentos.feature set geom = case when source_kind = 'cad' then public.st_force2d(geom) else geom end,
                projection_version = 1
          where project_id = $1",
    )
    .bind(project)
    .execute(&db.owner)
    .await
    .unwrap();
    assert_eq!(held(&db, ids[0]).await.0, 2);
    let done = projections::rebuild(&db.owner).await.unwrap();
    assert_eq!(
        done,
        Rebuilt {
            projects: 1,
            features: 3
        }
    );
    for (id, want) in ids.iter().zip(&want) {
        assert_eq!(&held(&db, *id).await, want, "{id} made anew");
    }
    assert_eq!(
        projections::rebuild(&db.owner).await.unwrap(),
        Rebuilt::default()
    );
    db.close().await;
}
