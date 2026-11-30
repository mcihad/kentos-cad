//! What a Veri girişi may do with a record's children and write of a record holds to the shared cases the
//! independent reference writes (scripts/fixtures/child_writes_cases.py, fixtures/forms/v1/child-writes.json;
//! docs/adr/0764, 0766): each offered action's refusal, each change's, each new record's and each change of the
//! attachments'.

use std::collections::BTreeMap;

use kentos_contracts::{Attachment, Entity, LayerField, ProjectForm, RelatedAction};
use kentos_expression::Unit;
use kentos_forms::reach::{Caller, Reach};
use kentos_forms::{
    Attrs, ChildEntry, ChildPermits, EntryRefusal, entry_attachments_refusal, entry_create_refusal,
    entry_write_refusal, related_offer,
};
use serde_json::{Value, json};

const CASES: &str = include_str!("../../../../../fixtures/forms/v1/child-writes.json");

struct World {
    fields: BTreeMap<String, Vec<LayerField>>,
    forms: Vec<ProjectForm>,
}

impl World {
    fn read(doc: &Value) -> World {
        World {
            fields: serde_json::from_value(doc["fields"].clone()).expect("the fields"),
            forms: serde_json::from_value(doc["forms"].clone()).expect("the forms"),
        }
    }

    fn reach(&self) -> Reach {
        Reach::new(
            &self.forms,
            |l| self.fields.get(l).map_or(&[][..], Vec::as_slice),
            &[],
            Unit::METRE,
            Caller::through_forms(),
        )
    }
}

fn attrs(v: &Value) -> Attrs {
    serde_json::from_value(v.clone()).expect("attributes")
}

/// The cases' attachments: an embedded photo, a linked document, a web address, by kind.
fn attachments(v: &Value) -> Vec<Attachment> {
    v.as_array()
        .expect("attachments")
        .iter()
        .map(|a| {
            let mut j = match a["kind"].as_str().unwrap() {
                "photo" => json!({ "name": a["name"], "asset": format!("foto-{}", a["name"].as_str().unwrap()) }),
                "document" => json!({ "name": a["name"], "file": format!("belgeler/{}", a["name"].as_str().unwrap()) }),
                "link" => json!({ "name": a["name"], "url": "https://kayit.k.test/1" }),
                other => panic!("an attachment kind: {other}"),
            };
            if let Some(n) = a.get("note") {
                j["note"] = n.clone();
            }
            serde_json::from_value(j).expect("an attachment")
        })
        .collect()
}

/// A new object of `kind` on `layer` with `attrs` and `attachments`.
fn object(kind: &str, layer: &str, attrs: &Value, attachments: &Value) -> Entity {
    let base = json!({ "id": 1, "layerId": layer, "attrs": attrs,
                       "attachments": serde_json::to_value(self::attachments(attachments)).unwrap() });
    let shape = match kind {
        "point" => json!({ "kind": "point", "p": { "x": 0.0, "y": 0.0 } }),
        "line" => {
            json!({ "kind": "line", "a": { "x": 0.0, "y": 0.0 }, "b": { "x": 1.0, "y": 0.0 } })
        }
        "polyline" | "polygon" => json!({ "kind": kind,
            "pts": [{ "x": 0.0, "y": 0.0 }, { "x": 4.0, "y": 0.0 }, { "x": 4.0, "y": 3.0 }] }),
        "record" => json!({ "kind": "record" }),
        "text" => {
            json!({ "kind": "text", "p": { "x": 0.0, "y": 0.0 }, "text": "Arıza", "height": 2.5, "rotation": 0.0 })
        }
        "circle" => json!({ "kind": "circle", "c": { "x": 0.0, "y": 0.0 }, "r": 2.0 }),
        "insert" => json!({ "kind": "insert", "block": "0199aaaa-0000-7000-8000-000000000001",
            "p": { "x": 0.0, "y": 0.0 }, "scale": 1.0, "rotation": 0.0 }),
        other => panic!("an object kind: {other}"),
    };
    let mut j = shape;
    for (k, v) in base.as_object().unwrap() {
        j[k] = v.clone();
    }
    serde_json::from_value(j).unwrap_or_else(|e| panic!("a {kind}: {e}"))
}

/// The refusal a case expects.
fn expected(e: &Value) -> Option<EntryRefusal> {
    match e.get("problem").and_then(Value::as_str) {
        None => None,
        Some("noForm") => Some(EntryRefusal::NoForm),
        Some("hidden") => Some(EntryRefusal::Hidden(
            e["field"].as_str().unwrap().to_owned(),
        )),
        Some("attachment") => Some(EntryRefusal::Attachment(
            e["name"].as_str().unwrap().to_owned(),
        )),
        Some("notARecord") => None,
        Some(other) => panic!("{other}"),
    }
}

/// The kind of refusal a message is: what the reference names.
fn kind(message: &str, record: Option<&str>) -> &'static str {
    if message.starts_with("Önce kaydı kaydedin") {
        "unsaved"
    } else if Some(message) == record {
        "record"
    } else if message.contains("katmanı kilitli") {
        "childLocked"
    } else if message.contains("rolünüz nesne yazmaya") {
        "noWrites"
    } else if message.contains("kayıt silemez") {
        "noDelete"
    } else if message.contains("yayımlanmış formu yok") {
        "noForm"
    } else if message.contains("formunda yok") {
        "fieldHidden"
    } else {
        panic!("an unknown refusal: {message}")
    }
}

#[test]
fn child_writes_hold_to_the_shared_cases() {
    let doc: Value = serde_json::from_str(CASES).expect("the cases");
    let world = World::read(&doc);
    let reach = world.reach();
    let mut offers = 0;
    for case in doc["offers"].as_array().expect("offers") {
        let name = case["name"].as_str().unwrap();
        let p = &case["permits"];
        let text = |k: &str| p.get(k).and_then(Value::as_str).map(str::to_owned);
        // The child as the reference saw it, and as the rule makes it from the same forms.
        let child = p.get("child").map(|c| {
            let given = ChildEntry {
                layer: c["layer"].as_str().unwrap().to_owned(),
                field: c["field"].as_str().unwrap().to_owned(),
                form: c["form"].as_bool().unwrap(),
                shows_field: c["showsField"].as_bool().unwrap(),
            };
            assert_eq!(
                ChildEntry::of(&reach, &given.layer, &given.layer, &given.field),
                given,
                "{name}: the child entry"
            );
            given
        });
        let permits = ChildPermits {
            saved: p["saved"].as_bool().unwrap(),
            record_locked: text("recordLocked"),
            child_locked: text("childLocked"),
            no_writes: p.get("noWrites").and_then(Value::as_bool).unwrap_or(false),
            attributes_only: p
                .get("attributesOnly")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            child,
        };
        let actions: Option<Vec<RelatedAction>> =
            serde_json::from_value(case["actions"].clone()).expect("actions");
        let got: Vec<(RelatedAction, Option<&'static str>)> =
            related_offer(actions.as_deref(), &permits)
                .into_iter()
                .map(|o| {
                    let k = o
                        .refused
                        .as_deref()
                        .map(|m| kind(m, permits.record_locked.as_deref()));
                    (o.action, k)
                })
                .collect();
        let want: Vec<(RelatedAction, Option<&'static str>)> = case["expect"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                let a: RelatedAction = serde_json::from_value(e["action"].clone()).unwrap();
                let k = e["refused"].as_str().map(|s| match s {
                    "unsaved" => "unsaved",
                    "record" => "record",
                    "childLocked" => "childLocked",
                    "noWrites" => "noWrites",
                    "noDelete" => "noDelete",
                    "noForm" => "noForm",
                    "fieldHidden" => "fieldHidden",
                    other => panic!("{other}"),
                });
                (a, k)
            })
            .collect();
        assert_eq!(got, want, "{name}");
        offers += 1;
    }
    let mut writes = 0;
    for case in doc["writes"].as_array().expect("writes") {
        let name = case["name"].as_str().unwrap();
        let layer = case["layer"].as_str().unwrap();
        let got = entry_write_refusal(
            &reach,
            layer,
            &attrs(&case["before"]),
            &attrs(&case["after"]),
        );
        let want = match case["expect"].get("problem").and_then(Value::as_str) {
            None => None,
            Some("noForm") => Some(EntryRefusal::NoForm),
            Some("hidden") => Some(EntryRefusal::Hidden(
                case["expect"]["field"].as_str().unwrap().to_owned(),
            )),
            Some(other) => panic!("{other}"),
        };
        assert_eq!(got, want, "{name}");
        if let Some(r) = got {
            assert!(r.message(layer).contains(layer), "{name}: names the layer");
        }
        writes += 1;
    }
    assert!(
        offers >= 20 && writes >= 20,
        "{offers} offers, {writes} writes"
    );
    let mut creates = 0;
    for case in doc["creates"].as_array().expect("creates") {
        let name = case["name"].as_str().unwrap();
        let layer = case["layer"].as_str().unwrap();
        let e = object(
            case["kind"].as_str().unwrap(),
            layer,
            &case["attrs"],
            &case["attachments"],
        );
        let got = entry_create_refusal(&reach, layer, &e);
        if case["expect"].get("problem").and_then(Value::as_str) == Some("notARecord") {
            assert!(
                matches!(got, Some(EntryRefusal::NotARecord(_))),
                "{name}: {got:?}"
            );
        } else {
            assert_eq!(got, expected(&case["expect"]), "{name}");
        }
        if let Some(r) = got {
            assert!(r.message(layer).contains(layer), "{name}: names the layer");
        }
        creates += 1;
    }
    let mut changes = 0;
    for case in doc["attachments"].as_array().expect("attachments") {
        let name = case["name"].as_str().unwrap();
        let layer = case["layer"].as_str().unwrap();
        let got = entry_attachments_refusal(
            &reach,
            layer,
            &attachments(&case["before"]),
            &attachments(&case["after"]),
        );
        assert_eq!(got, expected(&case["expect"]), "{name}");
        changes += 1;
    }
    assert!(
        creates >= 20 && changes >= 10,
        "{creates} creates, {changes} attachment changes"
    );
}
