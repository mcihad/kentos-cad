//! A drawing through a project database and back (docs/specs/kcdb-v1.md §6, §8): every valid project file fixture
//! gives back the same `.kcad` bytes and the same drawing, every float64 bit for bit; the rows are the contract's JSON.

use std::sync::Arc;

use kentos_kcdb::{Code, Sniff, Step};
use serde_json::Value;

use crate::util::{drawing, json, one, rows, valid_kcad};

#[test]
fn every_valid_project_file_fixture_round_trips_through_a_project_database() {
    let names = valid_kcad();
    assert!(names.len() >= 290, "{} fixtures", names.len());
    for name in &names {
        let doc = drawing(name);
        let kcad = kentos_kcad::encode(&doc).unwrap_or_else(|e| panic!("{name}: {e}"));
        let data = kentos_kcdb::encode(&doc).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(kentos_kcdb::sniff(&data), Sniff::Kcdb, "{name}");
        let back = kentos_kcdb::to_kcad(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(back == kcad, "{name}: the .kcad bytes differ");
        let read = kentos_kcdb::decode(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            json(&read),
            json(&kentos_kcad::decode(&kcad).expect("kcad")),
            "{name}"
        );
    }
}

#[test]
fn the_parts_are_the_members_of_the_contract_json() {
    for name in valid_kcad() {
        let doc = drawing(&name);
        let data = kentos_kcdb::encode(&doc).expect("encode");
        let Value::Object(mut whole) = serde_json::to_value(&doc).expect("json") else {
            panic!("{name}: not an object");
        };
        for tabled in kentos_kcdb::schema::TABLED {
            whole.remove(tabled);
        }
        let parts: serde_json::Map<String, Value> =
            rows(&data, "SELECT part, value FROM kcdb_document")
                .into_iter()
                .map(|r| {
                    let part = r[0].clone().expect("part");
                    let value =
                        serde_json::from_str(r[1].as_deref().expect("value")).expect("json");
                    (part, value)
                })
                .collect();
        assert_eq!(parts, whole, "{name}");
        for part in parts.keys() {
            assert!(
                kentos_kcdb::schema::PARTS.contains(&part.as_str()),
                "{name}: {part}"
            );
        }
    }
}

#[test]
fn layers_objects_and_blocks_are_rows_a_query_can_name() {
    let doc = drawing("drawing.kcad");
    let data = kentos_kcdb::encode(&doc).expect("encode");
    // The tree depth first, each node under its parent; the generated columns read the definition.
    assert_eq!(
        rows(
            &data,
            "SELECT id, parent, name, type FROM kcdb_layers ORDER BY ord"
        ),
        [
            ["kadastro", "", "Kadastro", "group"],
            ["parsel", "kadastro", "Parsel", "layer"],
            ["yapi", "kadastro", "Yapı", "layer"],
            ["nokta", "", "Nokta", "layer"],
        ]
        .map(|r| r.map(|c| (!c.is_empty()).then(|| c.to_owned())).to_vec())
    );
    let objects = rows(
        &data,
        "SELECT ord, uid, kind, layer_id FROM kcdb_entities ORDER BY ord",
    );
    assert_eq!(objects.len(), doc.entities.len());
    for (i, row) in objects.iter().enumerate() {
        assert_eq!(row[0].as_deref(), Some((i + 1).to_string().as_str()));
        assert_eq!(row[1], Some(doc.uids[i].to_text()));
        let entity = serde_json::to_value(&doc.entities[i]).expect("json");
        assert_eq!(row[2].as_deref(), entity["kind"].as_str());
        assert_eq!(row[3].as_deref(), entity["layerId"].as_str());
    }
    // The slot is not written: a reader numbers the objects as a .kcad reader does.
    let ids: i64 = one(
        &data,
        "SELECT count(*) FROM kcdb_entities WHERE json_type(definition, '$.id') IS NOT NULL",
    );
    assert_eq!(ids, 0);
    // The index on the layer answers a query by layer.
    let parcels: i64 = one(
        &data,
        "SELECT count(*) FROM kcdb_entities WHERE layer_id = 'parsel'",
    );
    assert_eq!(parcels, 6);
    let plan = rows(
        &data,
        "EXPLAIN QUERY PLAN SELECT ord FROM kcdb_entities WHERE layer_id = 'parsel'",
    );
    assert!(
        plan.iter().any(|r| r
            .last()
            .and_then(|d| d.as_deref())
            .is_some_and(|d| d.contains("kcdb_entities_layer"))),
        "{plan:?}"
    );

    let blocks = drawing("clipping.kcad");
    let data = kentos_kcdb::encode(&blocks).expect("encode");
    let names = rows(&data, "SELECT name FROM kcdb_blocks ORDER BY ord");
    let want: Vec<Vec<Option<String>>> = blocks
        .blocks
        .iter()
        .map(|b| vec![Some(b.name.clone())])
        .collect();
    assert_eq!(names, want);
}

#[test]
fn the_header_names_kentos_and_the_version() {
    let data = kentos_kcdb::encode(&drawing("drawing.kcad")).expect("encode");
    assert!(data.starts_with(b"SQLite format 3\0"));
    assert_eq!(&data[68..72], b"KCDB", "application_id");
    assert_eq!(
        u32::from_be_bytes([data[60], data[61], data[62], data[63]]),
        10_000,
        "user_version"
    );
    assert_eq!((data[18], data[19]), (1, 1), "rollback journal, not WAL");
    let encoding: String = one(&data, "PRAGMA encoding");
    assert_eq!(encoding, "UTF-8");
    let meta = rows(
        &data,
        "SELECT key, value FROM kcdb_meta WHERE key IN ('format', 'version', 'min_reader') ORDER BY key",
    );
    assert_eq!(
        meta,
        [
            ["format", "kentos.kcdb"],
            ["min_reader", "1.0"],
            ["version", "1.0"]
        ]
        .map(|r| r.map(|c| Some(c.to_owned())).to_vec())
    );
}

#[test]
fn meta_names_the_kcad_bytes_of_the_drawing() {
    let doc = drawing("pens.kcad");
    let kcad = kentos_kcad::encode(&doc).expect("kcad");
    let head = kentos_kcad::header_of(&kcad).expect("header");
    let data = kentos_kcdb::encode(&doc).expect("encode");
    let length: String = one(
        &data,
        "SELECT value FROM kcdb_meta WHERE key = 'kcad_length'",
    );
    assert_eq!(length, kcad.len().to_string());
    let names: String = one(
        &data,
        "SELECT value FROM kcdb_meta WHERE key = 'kcad_extensions'",
    );
    assert_eq!(
        serde_json::from_str::<Vec<String>>(&names).expect("names"),
        head.extensions
    );
    assert!(
        head.extensions.iter().any(|e| e == "kentos.pens"),
        "{:?}",
        head.extensions
    );
    let sha: String = one(
        &data,
        "SELECT value FROM kcdb_meta WHERE key = 'kcad_sha256'",
    );
    assert_eq!(sha.len(), 64);
    assert!(
        sha.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
}

#[test]
fn the_same_drawing_gives_the_same_bytes_and_its_parts_the_same_file() {
    let doc = drawing("drawing.kcad");
    let data = kentos_kcdb::encode(&doc).expect("encode");
    assert!(kentos_kcdb::encode(&doc).expect("encode") == data);
    let mut head = doc.clone();
    let objects: Vec<Arc<_>> = std::mem::take(&mut head.entities)
        .into_iter()
        .map(Arc::new)
        .collect();
    let parts = kentos_kcdb::encode_parts_over(&head, &objects, None, &mut kentos_kcdb::Quiet)
        .expect("parts");
    assert!(parts == data);
}

#[test]
fn the_stages_are_reported_and_a_stop_stops_them() {
    let doc = drawing("dimension-set-scales.kcad");
    let mut seen = Vec::new();
    let data = kentos_kcdb::encode_over(&doc, None, &mut |step: Step<'_>| {
        seen.push(match step {
            Step::Checking { .. } => "checking",
            Step::Project { .. } => "project",
            Step::Reading { .. } => "reading",
            Step::Writing { .. } => "writing",
            Step::Verifying => "verifying",
        });
        true
    })
    .expect("encode");
    assert!(
        seen.contains(&"writing") && seen.contains(&"verifying") && seen.contains(&"project"),
        "{seen:?}"
    );

    // Stopped while writing, while reading back, while reading: nothing is given back.
    for stop_at in ["writing", "verifying", "project"] {
        let result = kentos_kcdb::encode_over(&doc, None, &mut |step: Step<'_>| {
            let name = match step {
                Step::Writing { .. } => "writing",
                Step::Verifying => "verifying",
                Step::Project { .. } => "project",
                _ => "",
            };
            name != stop_at
        });
        assert_eq!(
            result.map(|_| ()).map_err(|e| e.code),
            Err(Code::Cancelled),
            "{stop_at}"
        );
    }
    let read = kentos_kcdb::decode_watched(&data, &mut |step: Step<'_>| {
        !matches!(step, Step::Reading { .. })
    });
    assert_eq!(read.map(|_| ()).map_err(|e| e.code), Err(Code::Cancelled));
}
