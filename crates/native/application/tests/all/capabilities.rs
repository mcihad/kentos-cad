//! The catalog's capabilities are true (docs/adr/0253 §7): every code a
//! shared case answers with is listed for its command, every listed code a
//! case reaches or is named here with the reason no case does; and for the
//! commands that pick objects by kind, an object of each kind is tried: a
//! listed kind is taken, another is refused with the listed code.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
#[path = "capabilities/unreached.rs"]
mod unreached;
use unreached::*;

use kentos_commands::capabilities::{KINDS, PROTOCOL_CODES, capabilities_of};
use kentos_commands::{CallOp, DocumentSnapshotV2, FILE_COMMANDS};
use kentos_domain::{Document, Uuid};
use kentos_native_application::{DESKTOP_COMMANDS, ExecutionContext, registry};
use serde_json::{Value, json};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// Every code the shared cases answer with, by command.
fn reached() -> BTreeMap<String, BTreeSet<String>> {
    fn walk(v: &Value, out: &mut BTreeSet<String>) {
        match v {
            Value::Object(map) => {
                if map.contains_key("status")
                    && let Some(code) = map
                        .get("error")
                        .and_then(|e| e.get("code"))
                        .and_then(Value::as_str)
                {
                    out.insert(code.to_owned());
                }
                if let Some(Value::Array(ws)) = map.get("warnings") {
                    for w in ws {
                        if let Some(code) = w.get("code").and_then(Value::as_str) {
                            out.insert(code.to_owned());
                        }
                    }
                }
                map.values().for_each(|x| walk(x, out));
            }
            Value::Array(items) => items.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for dir in ["fixtures/commands/v1", "fixtures/commands/v1/desktop"] {
        let mut files: Vec<PathBuf> = std::fs::read_dir(root().join(dir))
            .expect("the folder")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        files.sort();
        for file in files {
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&file).expect("reads"))
                .expect("json");
            let command = v["command"].as_str().expect("command").to_owned();
            // A step that runs another command (its `command`) reaches that command's codes, the ones its catalog
            // lists; a code it does not list is the file's command's (a hatch's cutout gone by a delete step).
            for case in v["cases"].as_array().into_iter().flatten() {
                match case["steps"].as_array() {
                    Some(steps) => {
                        for step in steps {
                            let Some(id) = step["command"].as_str().filter(|id| *id != command)
                            else {
                                walk(step, out.entry(command.clone()).or_default());
                                continue;
                            };
                            let listed: BTreeSet<String> = capabilities_of(id)
                                .map(|c| c.refusals.into_iter().chain(c.warnings).collect())
                                .unwrap_or_default();
                            let mut got = BTreeSet::new();
                            walk(step, &mut got);
                            for code in got {
                                let owner = if listed.contains(&code) { id } else { &command };
                                out.entry(owner.to_owned()).or_default().insert(code);
                            }
                        }
                    }
                    None => walk(case, out.entry(command.clone()).or_default()),
                }
            }
        }
    }
    out
}

#[test]
fn every_code_a_case_reaches_is_listed_and_every_listed_one_is_reached_or_explained() {
    let reached = reached();
    let mut problems = Vec::new();
    // The change set answers with its steps' codes too.
    let every: BTreeSet<String> = DESKTOP_COMMANDS
        .iter()
        .filter_map(|(id, _)| capabilities_of(id))
        .flat_map(|c| c.refusals.into_iter().chain(c.warnings))
        .collect();
    for (id, _) in DESKTOP_COMMANDS {
        let Some(c) = capabilities_of(id) else {
            problems.push(format!("{id}: yetenekleri yok"));
            continue;
        };
        let listed: BTreeSet<String> = c.refusals.iter().chain(&c.warnings).cloned().collect();
        let got = reached.get(*id).cloned().unwrap_or_default();
        for code in &got {
            // The protocol's codes any call may answer with (the constraints' follow, docs/adr/0337) need no listing.
            let ok = listed.contains(code)
                || PROTOCOL_CODES.contains(&code.as_str())
                || (*id == "cad.changeset.apply" && every.contains(code));
            if !ok {
                problems.push(format!("{id}: durumlar {code} veriyor, katalog anmıyor"));
            }
        }
        for code in &listed {
            if !got.contains(code) && why_unreached(id, code).is_none() {
                problems.push(format!(
                    "{id}: {code} anılıyor ama hiçbir durum onu vermiyor ve gerekçesi yok"
                ));
            }
        }
    }
    // Every command of the catalog the desktop or the headless host runs has its capabilities.
    for (id, _) in FILE_COMMANDS {
        assert!(capabilities_of(id).is_some(), "{id}");
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// An object of every kind, each in a drawing of the shared samples that has it.
fn one_of_each_kind() -> BTreeMap<&'static str, (Document, Uuid)> {
    let mut out = BTreeMap::new();
    let dir = root().join("fixtures/kcad/v2");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("the folder")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension().is_some_and(|x| x == "json")
                && p.file_name().is_none_or(|n| n != "expected.json")
        })
        .collect();
    files.sort();
    for file in files {
        let Ok(snapshot) = serde_json::from_str::<DocumentSnapshotV2>(
            &std::fs::read_to_string(&file).expect("reads"),
        ) else {
            continue;
        };
        let Ok(doc) = Document::from_snapshot_v2(snapshot) else {
            continue;
        };
        let wanted: Vec<(&'static str, Uuid)> = KINDS
            .iter()
            .filter(|k| !out.contains_key(*k))
            .filter_map(|k| {
                doc.entities()
                    .find(|e| e.kind() == *k)
                    .and_then(|e| doc.uid(kentos_domain::Slot(e.base().id)))
                    .map(|u| (*k, u))
            })
            .collect();
        for (kind, uid) in wanted {
            out.insert(kind, (doc.clone(), uid));
        }
    }
    out
}

/// The code `command` answers `validate` of `input` with: none when it is taken.
fn refusal(doc: &mut Document, command: &str, input: Value) -> Option<String> {
    let mut cx = ExecutionContext::new(doc);
    let answer = registry::run(&mut cx, command, CallOp::Validate, input).expect("runs");
    match answer["status"].as_str() {
        Some("failed") | Some("conflict") => answer["error"]["code"].as_str().map(str::to_owned),
        _ => None,
    }
}

/// The form a target's note names, given to a sample that is not in it
/// before it is tried: Çoklu tara takes a closed curve (an open one is
/// refused with `not_closed`, as its note says).
type Form = fn(&mut kentos_commands::Entity);
fn curved_space(e: &mut kentos_commands::Entity) {
    if let kentos_commands::Entity::Space(s) = e {
        s.space.parts = vec![
            serde_json::from_value(json!({"outer":{
            "pts":[{"x":-1.,"y":0.},{"x":1.,"y":0.}],"bulges":[1.,1.]}}))
            .unwrap(),
        ];
        s.space.seed = None;
        s.space.columns = kentos_commands::SpaceColumns::Ignore;
    }
}
// Kind capabilities need a geometry that fits the requested operation. In particular a two-vertex arc
// cannot stand in for a straight corner, and a straight polyline cannot prove the radius target's arc support.
fn straight_path(e: &mut kentos_commands::Entity) {
    if let kentos_commands::Entity::Polyline(p) | kentos_commands::Entity::Polygon(p) = e {
        p.pts = vec![
            kentos_commands::Vec2 { x: 0., y: 0. },
            kentos_commands::Vec2 { x: 5., y: 0. },
            kentos_commands::Vec2 { x: 5., y: 5. },
        ];
        p.bulges = None;
        p.parts = None;
        p.holes = None;
        p.widths = None;
        p.zs = None;
        p.ms = None;
    }
}
fn curved_path(e: &mut kentos_commands::Entity) {
    straight_path(e);
    if let kentos_commands::Entity::Polyline(p) | kentos_commands::Entity::Polygon(p) = e {
        p.bulges = Some(vec![1., 0., 0.]);
    }
}
const FORMS: &[(&str, &str, Form)] = &[
    ("cad.blocks.find", "text", |e| {
        if let kentos_commands::Entity::Text(t) = e {
            t.label_of = None;
            t.label_scale = None;
            t.annotative = None;
            t.path = None;
            t.paragraph = Default::default();
            t.text = "TEST".into();
            t.height = 1.;
            t.rotation = 0.;
        }
    }),
    ("cad.dimensions.create", "polyline", curved_path),
    ("cad.dimensions.create", "polygon", curved_path),
    ("cad.entities.fillet", "polyline", straight_path),
    ("cad.entities.chamfer", "polyline", straight_path),
    ("cad.points.construct", "polyline", straight_path),
    ("cad.spaces.separators", "polyline", |e| {
        if let kentos_commands::Entity::Polyline(p) = e {
            p.pts = vec![
                kentos_commands::Vec2 { x: 0., y: 0. },
                kentos_commands::Vec2 { x: 5., y: 0. },
            ];
            p.bulges = None;
            p.closed = false;
            p.parts = None;
            p.holes = None;
            p.widths = None;
            p.zs = None;
            p.ms = None;
            p.space_separator = None;
        }
    }),
    ("cad.dimensions.create", "space", curved_space),
    // Kat ver: a polyline takes a level as a room separator (docs/adr/0717).
    ("cad.levels.assign", "polyline", |e| {
        if let kentos_commands::Entity::Polyline(p) = e {
            p.space_separator = Some(Default::default());
        }
    }),
    ("cad.entities.hatch", "spline", |e| {
        if let kentos_commands::Entity::Spline(s) = e {
            s.closed = true;
        }
    }),
];

// Its cases draw walls (docs/adr/8054 §11).
#[cfg(feature = "mod-arch")]
#[test]
fn a_listed_kind_is_taken_and_another_is_refused_with_the_listed_code() {
    let kinds = one_of_each_kind();
    assert_eq!(
        kinds.len(),
        KINDS.len(),
        "the samples lack a kind: {:?}",
        KINDS
            .iter()
            .filter(|k| !kinds.contains_key(*k))
            .collect::<Vec<_>>()
    );
    // The command, the operation its targets name (none: the whole), the input for an object.
    type Make = fn(&str) -> Value;
    let tries: &[(&str, Option<&str>, Make)] = &[
        (
            "cad.spaces.number",
            None,
            |u| json!({"uids":[u],"first":"TEST-001"}),
        ),
        // A level the sample drawing lacks: a kind with a level is refused for it, another for its kind (docs/adr/0717).
        (
            "cad.levels.assign",
            None,
            |u| json!({ "uids": [u], "level": "yok" }),
        ),
        (
            "cad.spaces.separators",
            Some("set"),
            |u| json!({"operation":{"kind":"set","uids":[u]}}),
        ),
        (
            "cad.spaces.separators",
            Some("clear"),
            |u| json!({"operation":{"kind":"clear","uids":[u]}}),
        ),
        (
            "cad.entities.offset",
            None,
            |u| json!({ "uids": [u], "by": { "kind": "distance", "distance": 0.5, "side": { "x": 1.0e9, "y": 1.0e9 } } }),
        ),
        // Sabit on a circle: a circle and an arc have the part, another kind is refused for it (docs/adr/0335).
        ("cad.constraints.edit", Some("circle"), |u| {
            json!({ "edit": { "kind": "add", "constraints": [{ "rule": { "kind": "fix",
                    "a": { "uid": u, "element": { "kind": "circle" } } } }] } })
        }),
        // Duvarlardan bul with a seed far away: a space is refused for the seed, another kind is not one (docs/adr/0342 §4).
        (
            "cad.spaces.edit",
            None,
            |u| json!({ "uids": [u], "operation": { "kind": "set", "name": "Oda" } }),
        ),
        // Çevir: an opening turns, another kind is not one (docs/adr/0341 §4).
        (
            "cad.openings.edit",
            None,
            |u| json!({ "uids": [u], "operation": { "kind": "flip", "what": "side" } }),
        ),
        (
            "cad.dimensions.reassociate",
            None,
            |u| json!({ "uid": u, "points": [{ "point": "a" }] }),
        ),
        // Kaldır: a picture takes it (nothing to take away writes nothing), another kind is not one (docs/adr/0622 §9).
        (
            "cad.images.clip",
            None,
            |u| json!({ "uid": u, "clip": { "kind": "remove" } }),
        ),
        (
            "cad.entities.fillet",
            Some("vertex"),
            |u| json!({ "corner": { "kind": "vertex", "uid": u, "index": 1 }, "radius": 0.001 }),
        ),
        (
            "cad.entities.chamfer",
            Some("vertex"),
            |u| json!({ "corner": { "kind": "vertex", "uid": u, "index": 1 }, "distance": 0.001 }),
        ),
        (
            "cad.entities.transform",
            None,
            |u| json!({ "uids": [u], "transform": { "kind": "move", "dx": 1.0, "dy": 0.0 } }),
        ),
        ("cad.blocks.find", None, |u| json!({"source":[u]})),
        (
            "cad.entities.array",
            None,
            |u| json!({ "uids": [u], "layout": { "kind": "grid", "rows": 1, "cols": 2, "dx": 1.0, "dy": 0.0 } }),
        ),
        // A window around everything: a kind that stretches has a corner in it.
        ("cad.entities.stretch", None, |u| {
            json!({
                "window": { "min": { "x": -1.0e12, "y": -1.0e12 }, "max": { "x": 1.0e12, "y": 1.0e12 } },
                "dx": 1.0, "dy": 0.0, "uids": [u]
            })
        }),
        // A point off the object: a kind that breaks is refused for the point (break_failed), not for its kind.
        (
            "cad.entities.break",
            None,
            |u| json!({ "uid": u, "first": { "x": 0.0, "y": 0.0 } }),
        ),
        // A seed alone: a kind that chains has nothing to join, another is not joinable. (Two
        // objects meeting end to end, the whole's target, cannot be made of one sample object.)
        (
            "cad.entities.join",
            Some("chain"),
            |u| json!({ "uids": [u], "chain": { "kind": "objects", "uids": [u] } }),
        ),
        // A layer that is not there: a kind that divides is refused for the layer, after its points.
        (
            "cad.entities.divide",
            None,
            |u| json!({ "uid": u, "division": { "kind": "parts", "count": 2 }, "layerId": "yok" }),
        ),
        (
            "cad.entities.hatch",
            Some("objects"),
            |u| json!({ "region": { "kind": "objects", "uids": [u] }, "pattern": { "name": "Dolu" }, "layerId": "yok" }),
        ),
        // A circle's or an arc's edge: a kind that has one is refused for the layer, or for a dimension
        // that does not form there, not for its kind.
        ("cad.dimensions.create", Some("radius"), |u| {
            json!({ "measure": { "kind": "radius", "of": { "uid": u, "near": { "x": 0.0, "y": 0.0 } } },
                    "at": { "x": 1.0e9, "y": 1.0e9 }, "layerId": "yok" })
        }),
        // Parsel alan çizelgesi: an area is listed, another object is refused as no parcel (docs/adr/9306).
        ("cad.parcels.report", None, |u| json!({ "uids": [u] })),
        (
            "cad.parcels.table",
            None,
            |u| json!({ "uids": [u], "at": { "x": 0.0, "y": 0.0 } }),
        ),
        // Çoklu çizgiye çevir: a NURBS curve takes it, a polyline is refused for the edit (not its kind).
        (
            "cad.curves.edit",
            None,
            |u| json!({ "uid": u, "edit": { "kind": "toPolyline", "tolerance": 1.0 } }),
        ),
        // Nesne: a kind that gives axes sets the UCS, another is refused for its kind.
        (
            "cad.ucs.set",
            Some("object"),
            |u| json!({ "to": { "kind": "object", "uid": u, "at": { "x": 0.0, "y": 0.0 } } }),
        ),
        // Paralel: a kind with a straight edge gives the point, another is refused for its kind (docs/adr/0270).
        ("cad.points.construct", Some("parallel"), |u| {
            json!({ "constructions": [{ "kind": "parallel", "through": { "kind": "at", "at": { "x": 0.0, "y": 0.0 } },
                    "edge": { "uid": u, "near": { "x": 0.0, "y": 0.0 } }, "distance": 1.0 }] })
        }),
        ("cad.dimensions.create", Some("arcLength"), |u| {
            json!({ "measure": { "kind": "arcLength", "of": { "uid": u, "near": { "x": 0.0, "y": 0.0 } } },
                    "at": { "x": 1.0e9, "y": 1.0e9 }, "layerId": "yok" })
        }),
    ];
    let mut problems = Vec::new();
    for (command, operation, make) in tries {
        let c = capabilities_of(command).expect("listed");
        let target = c
            .targets
            .iter()
            .find(|t| t.operation.as_deref() == *operation)
            .unwrap_or_else(|| panic!("{command}: no target {operation:?}"));
        let code = target.refused_with.clone().expect("a refusing code");
        for kind in KINDS {
            let taken = if target.kinds.iter().any(|k| k == "*") {
                !target.except.iter().any(|k| k == kind)
            } else {
                target.kinds.iter().any(|k| k == kind)
            };
            let (doc, uid) = &kinds[kind];
            let mut doc = doc.clone();
            // An object on a locked layer is refused for its layer first: unlock it.
            let layer = doc
                .get(doc.slot_of(*uid).expect("there"))
                .map(|e| e.base().layer_id.clone())
                .unwrap_or_default();
            doc.set_layer_locked(&layer, false);
            if let Some((_, _, form)) = FORMS.iter().find(|(c, k, _)| c == command && *k == kind) {
                let slot = doc.slot_of(*uid).expect("there");
                let mut e = doc.get(slot).expect("there").clone();
                form(&mut e);
                assert!(
                    doc.update(slot, e),
                    "{command}: {kind} could not be given its form"
                );
            }
            let got = refusal(&mut doc, command, make(&uid.to_string()));
            let refused_for_kind = got.as_deref() == Some(code.as_str());
            if taken && refused_for_kind {
                problems.push(format!(
                    "{command}: {kind} listede ama {code} ile reddedildi"
                ));
            }
            if !taken && !refused_for_kind {
                problems.push(format!(
                    "{command}: {kind} listede değil ama {code} ile reddedilmedi ({got:?})"
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// `cad.entities.select`'s `too_many_points`, which no shared case reaches (see [`UNREACHED`]): a fence of more than
/// 100 000 points and a list of more than 100 000 objects are refused at the list, before any is read.
#[test]
fn selections_beyond_the_limit_are_refused() {
    let (mut doc, _) = one_of_each_kind().into_values().next().expect("a drawing");
    let n = kentos_commands::MAX_SELECT_ITEMS + 1;
    let points: Vec<Value> = (0..n)
        .map(|i| json!({ "x": i as f64, "y": (i % 7) as f64 }))
        .collect();
    let fence = json!({ "region": { "kind": "fence", "points": points, "tolerance": 0 } });
    assert_eq!(
        refusal(&mut doc, "cad.entities.select", fence).as_deref(),
        Some("too_many_points")
    );
    let uids = vec![json!("0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001"); n];
    let list = json!({ "region": { "kind": "objects", "uids": uids } });
    assert_eq!(
        refusal(&mut doc, "cad.entities.select", list).as_deref(),
        Some("too_many_points")
    );
}

/// `cad.plotstyles.import`'s `plot_style_file_too_large` and `file_unreadable`, which no shared case reaches (see
/// [`UNREACHED`]): a table past 4 MiB is refused before it is read, a file the user may not read says so.
#[test]
fn plot_style_files_beyond_the_limit_and_unreadable_files_are_refused() {
    let (mut doc, _) = one_of_each_kind().into_values().next().expect("a drawing");
    let dir = std::env::temp_dir().join(format!("kentos-ctb-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let big = dir.join("buyuk.ctb");
    let mut bytes = b"PIAFILEVERSION_2.0,CTBVER1,compress\r\npmzlibcodec".to_vec();
    bytes.resize(4 * 1024 * 1024 + 1, 0);
    std::fs::write(&big, &bytes).expect("writes");
    assert_eq!(
        refusal(&mut doc, "cad.plotstyles.import", json!({ "path": big })).as_deref(),
        Some("plot_style_file_too_large")
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let shut = dir.join("kapali.ctb");
        std::fs::write(&shut, b"PIAFILEVERSION_2.0,CTBVER1").expect("writes");
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000)).expect("chmod");
        // A user who may read anything (root) reads it anyway; the refusal is then the reader's.
        if std::fs::read(&shut).is_err() {
            assert_eq!(
                refusal(&mut doc, "cad.plotstyles.import", json!({ "path": shut })).as_deref(),
                Some("file_unreadable")
            );
        }
        let _ = std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o644));
    }
    let _ = std::fs::remove_dir_all(dir);
}
