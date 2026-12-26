//! The desktop's objects reach the geometry store as they are (docs/adr/0029): `spatial::record` turns each object of
//! the drawing in `fixtures/store-records/v1/cases.json`, one of every kind, into the very shape the core reads from
//! the object's own JSON.

use kentos_commands::DocumentSnapshotV1;
use kentos_geometry_core::api::json::{self, FromJson, Json};
use kentos_geometry_core::entity::Entity;
use kentos_interaction::spatial::record;

const CASES: &str = include_str!("../../../../../fixtures/store-records/v1/cases.json");

#[test]
fn every_object_becomes_the_shape_the_core_reads() {
    let fixture = Json::parse(CASES).expect("the cases read");
    assert_eq!(
        fixture.get("format"),
        &Json::Str("kentos.store-records".into())
    );
    assert_eq!(fixture.get("version"), &Json::Num(1.0));
    let document = fixture.get("document");
    let snapshot =
        DocumentSnapshotV1::from_json(&json::to_string(document)).expect("the drawing reads");
    let Json::Arr(objects) = document.get("entities") else {
        panic!("entities");
    };
    assert_eq!(objects.len(), snapshot.entities.len());
    assert!(objects.len() >= 37);
    for (entity, object) in snapshot.entities.iter().zip(objects) {
        let (id, layer, label, shape) = record(entity);
        let what = format!("{} {id}", entity.kind());
        assert_eq!(object.get("id"), &Json::Num(id), "{what}");
        assert_eq!(object.get("layerId"), &Json::Str(layer.into()), "{what}");
        let named = matches!(object.get("label"), Json::Str(l) if !l.is_empty());
        assert_eq!(label, named, "{what}");
        let read = Entity::from_json(object).expect("the object reads");
        assert_eq!(shape, read.shape, "{what}");
    }
}
