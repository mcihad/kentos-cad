//! Köşe tablosu's writes against `fixtures/vertex-table/v1/edits.json`
//! (`scripts/fixtures/vertex_edit_cases.py`, worked out from the rules with
//! no KentOS code), as the web's `vertexEdit.test.ts`.

// Test harness code: the std float methods are fine here.
#![allow(clippy::disallowed_methods)]

use kentos_domain::Slot;
use serde_json::{Value, json};

use super::edit::{At, Column, Draft, cell_text, remove, rows_of, write_cell, write_draft};

/// Bulges within 1e-12 (relative), every other number exactly; a missing field is null.
fn same(a: &Value, e: &Value, path: &str) -> Result<(), String> {
    match (a, e) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (
                x.as_f64().unwrap_or(f64::NAN),
                y.as_f64().unwrap_or(f64::NAN),
            );
            let close = if path.contains(".bulges") {
                (x - y).abs() <= 1e-12 * y.abs().max(1.0)
            } else {
                x == y
            };
            if close {
                Ok(())
            } else {
                Err(format!("{path}: {x} ≠ {y}"))
            }
        }
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                return Err(format!("{path}: {} öğe ≠ {} öğe", x.len(), y.len()));
            }
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                same(p, q, &format!("{path}[{i}]"))?;
            }
            Ok(())
        }
        (Value::Object(x), Value::Object(y)) => {
            let mut keys: Vec<&String> = x.keys().chain(y.keys()).collect();
            keys.sort();
            keys.dedup();
            for k in keys {
                same(
                    x.get(k).unwrap_or(&Value::Null),
                    y.get(k).unwrap_or(&Value::Null),
                    &format!("{path}.{k}"),
                )?;
            }
            Ok(())
        }
        _ if a == e => Ok(()),
        _ => Err(format!("{path}: {a} ≠ {e}")),
    }
}

/// An object as the cases compare it: line work's paths with their
/// elevations and bulges (null when every edge is straight).
fn view(e: &kentos_commands::Entity) -> Value {
    use kentos_commands::Entity;
    if !matches!(
        e,
        Entity::Line(_) | Entity::Polyline(_) | Entity::Polygon(_)
    ) {
        return json!({ "kind": e.kind() });
    }
    let paths: Vec<Value> = kentos_native_application::elevation::paths(e)
        .iter()
        .map(|p| {
            let b: Vec<f64> = (0..p.pts.len())
                .map(|i| {
                    p.bulges
                        .as_ref()
                        .and_then(|b| b.get(i).copied())
                        .unwrap_or(0.0)
                })
                .collect();
            let arcs = b.iter().any(|x| x.abs() > 1e-12);
            json!({
                "pts": p.pts.iter().map(|q| [q.x, q.y]).collect::<Vec<_>>(),
                "zs": p.zs,
                "bulges": if arcs { json!(b) } else { Value::Null },
            })
        })
        .collect();
    // A measured route's measures, path by path (docs/adr/0224 §6).
    let ms = kentos_native_application::elevation::measure_paths(e);
    if kentos_native_application::elevation::elevated(&ms) {
        let ms: Vec<_> = ms.iter().map(|p| p.zs.clone()).collect();
        return json!({ "kind": e.kind(), "paths": paths, "ms": ms });
    }
    json!({ "kind": e.kind(), "paths": paths })
}

/// Every case of `fixtures/vertex-table/v1/edits.json` on its own drawing,
/// through the table's writes: the drawing after, the messages said, the
/// undo step, whether the cell stays open and where the next draft goes.
#[test]
fn every_write_is_the_references() {
    let file: Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/vertex-table/v1/edits.json"
    ))
    .expect("edits.json reads");
    assert_eq!(file["format"], "kentos.vertex-edits");
    let layers: Vec<Value> = file["layers"]
        .as_array()
        .expect("layers")
        .iter()
        .map(|l| {
            json!({ "id": l["id"], "name": l["name"], "type": "layer", "visible": true, "locked": l["locked"], "expanded": true,
                "style": { "color": "fg", "lineType": "continuous", "lineWeight": 0.25 }, "children": [] })
        })
        .collect();
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() >= 50, "{} cases", cases.len());
    let mut off = Vec::new();
    for c in cases {
        let name = c["name"].as_str().unwrap_or_default();
        let snapshot = json!({
            "format": "kentos.document", "version": 1, "name": name,
            "settings": { "srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                "plotScale": 1000, "workspace": "cad", "drawingFont": "barlow" },
            "origin": { "x": 0, "y": 0 }, "layers": layers, "activeLayer": "cizim", "entities": c["objects"],
            "styles": { "items": [], "categories": [] }
        });
        let snapshot = kentos_commands::DocumentSnapshotV1::from_json(&snapshot.to_string())
            .expect("the case's drawing");
        let mut doc = kentos_domain::Document::from_snapshot(snapshot).expect("opens");
        let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
        let index = |v: &Value| v.as_u64().unwrap_or_default() as usize;
        let (said, step, stay, next) = if let Some(a) = c.get("cell") {
            let col = Column::from_key(a["column"].as_str().unwrap_or_default()).expect("a column");
            let at = At {
                path: index(&a["path"]),
                index: index(&a["index"]),
            };
            let slot = Slot(a["id"].as_u64().unwrap_or_default() as u32);
            let out = write_cell(&mut doc, slot, at, col, &text(&a["text"]));
            (out.said, out.step, out.stay, None)
        } else if let Some(a) = c.get("draft") {
            let at = At {
                path: index(&a["path"]),
                index: index(&a["after"]),
            };
            let d = Draft {
                east: text(&a["east"]),
                north: text(&a["north"]),
                z: text(&a["z"]),
            };
            let slot = Slot(a["id"].as_u64().unwrap_or_default() as u32);
            let (out, next) = write_draft(&mut doc, slot, at, &d);
            (
                out.said,
                out.step,
                out.stay,
                Some(next.map_or(Value::Null, |n| json!([n.path, n.index]))),
            )
        } else {
            let a = &c["remove"];
            let at: Vec<At> = a["at"]
                .as_array()
                .expect("at")
                .iter()
                .map(|x| At {
                    path: index(&x[0]),
                    index: index(&x[1]),
                })
                .collect();
            let slot = Slot(a["id"].as_u64().unwrap_or_default() as u32);
            let out = remove(&mut doc, slot, &at, None);
            (out.said, out.step, out.stay, None)
        };
        let objects: Vec<Value> = doc.entities().map(view).collect();
        let undone = match step {
            Some(_) => doc.undo(),
            None => doc.can_undo().then(|| "yazıldı".to_owned()),
        };
        let mut seen = json!({ "said": said, "step": undone, "stay": stay, "objects": objects });
        if let Some(next) = next {
            seen["next"] = next;
        }
        if let Err(e) = same(&seen, &c["expected"], name) {
            off.push(e);
        }
    }
    assert!(
        off.is_empty(),
        "{} durum farklı:\n{}",
        off.len(),
        off.join("\n")
    );
}

/// A cell opens with its value whole, in a local project's unit.
#[test]
fn a_cell_opens_with_the_value_whole() {
    let e: kentos_commands::Entity = serde_json::from_value(json!({
        "kind": "polyline", "id": 1, "layerId": "0", "attrs": {},
        "pts": [{ "x": 1.25, "y": 2.0 }, { "x": 3.0, "y": 4.5 }, { "x": 6.0, "y": 4.5 }],
        "bulges": [0.5, 0.0, 0.0], "zs": [10.0, null, null]
    }))
    .expect("a polyline");
    let rows = rows_of(&e);
    let (first, second) = (&rows[0], &rows[1]);
    assert_eq!(
        [
            cell_text(first, Column::East, 1.0),
            cell_text(first, Column::North, 1.0),
            cell_text(first, Column::Z, 1.0),
            cell_text(second, Column::Z, 1.0),
        ],
        ["1.25", "2", "10", ""].map(str::to_owned)
    );
    let radius: f64 = cell_text(first, Column::Radius, 1.0)
        .parse()
        .expect("a number");
    assert_eq!(Some(radius), first.radius);
    assert_eq!(cell_text(second, Column::Radius, 1.0), "");
    assert_eq!(cell_text(first, Column::East, 100.0), "125");
}

fn app_with_vertices() -> crate::app::App {
    let (mut app, _) = crate::app::App::boot(None);
    let snapshot = kentos_commands::DocumentSnapshotV1::from_json(include_str!(
        "../../../../../fixtures/interaction/v1/vertex-table.kcad"
    ))
    .expect("the drawing reads");
    let doc = crate::document::Document::new(snapshot, None).expect("opens");
    let _ = app.update(crate::app::Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

fn ev(app: &mut crate::app::App, e: super::Event) {
    let _ = app.update(crate::app::Message::Cad(crate::cad::Event::Vertices(e)));
}

/// Köşe tablosu's pictures (docs/adr/0172), the web's `shots.mjs
/// vertextable`: the parcel's table with a row selected and its vertex
/// ringed, a Y written with Enter (the row below open), a radius refused,
/// a vertex added with Satır ekle, the road's arcs, two objects selected.
#[test]
#[ignore = "writes pictures: cargo test -p kentos-desktop vertices::tests::screens -- --ignored --nocapture"]
fn screens() {
    use super::{Event, Walk};
    use crate::app::{App, Message};
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
        for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
            for name in [
                "kose-tablosu",
                "kose-tablosu-duzenle",
                "kose-tablosu-yaricap",
                "kose-tablosu-satir-ekle",
                "kose-tablosu-yol",
                "kose-tablosu-coklu",
            ] {
                let mut app = app_with_vertices();
                let _ = app
                    .settings
                    .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
                app.apply_settings();
                let ids = match name {
                    "kose-tablosu-yol" => vec![Slot(2)],
                    "kose-tablosu-coklu" => vec![Slot(1), Slot(2)],
                    _ => vec![Slot(1)],
                };
                app.selection.set(ids);
                let _ = app.update(Message::Run("view.coords"));
                let _ = app.update(Message::BottomResized(300.0));
                let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
                let mut update = |app: &mut App, message| {
                    let _ = app.update(message);
                };
                snapshot.settle(&mut app, App::view, &mut update);
                match name {
                    "kose-tablosu" => ev(&mut app, Event::Press(2)),
                    "kose-tablosu-duzenle" => {
                        ev(&mut app, Event::Press(1));
                        ev(&mut app, Event::Edit(1, Column::East));
                        ev(&mut app, Event::Input("486761.5".into()));
                        ev(&mut app, Event::Finish(Some(Walk::Down)));
                    }
                    "kose-tablosu-yaricap" => {
                        ev(&mut app, Event::Press(0));
                        ev(&mut app, Event::Edit(0, Column::Radius));
                        ev(&mut app, Event::Input("10".into()));
                        ev(&mut app, Event::Finish(Some(Walk::Down)));
                    }
                    // Satır ekle under the first row: a vertex written, the next draft open under it.
                    "kose-tablosu-satir-ekle" => {
                        ev(&mut app, Event::Press(0));
                        ev(&mut app, Event::AddRow);
                        ev(&mut app, Event::Input("486730".into()));
                        ev(&mut app, Event::Finish(Some(Walk::Right)));
                        ev(&mut app, Event::Input("4420190".into()));
                        ev(&mut app, Event::Finish(Some(Walk::Down)));
                    }
                    _ => {}
                }
                snapshot.settle(&mut app, App::view, &mut update);
                if app.cad.vertices.editing() {
                    // The field takes the keyboard with its text selected, as the app's task
                    // gives it when the edit opens.
                    let task = super::focus_field();
                    use iced::futures::StreamExt as _;
                    if let Some(mut stream) = iced_runtime::task::into_stream(task) {
                        while let Some(action) = iced::futures::executor::block_on(stream.next()) {
                            if let iced_runtime::Action::Widget(operation) = action {
                                snapshot.operate(app.view(), operation);
                            }
                        }
                    }
                    snapshot.settle(&mut app, App::view, &mut update);
                }
                let file = out.join(format!("{name}-{width}x{height}{suffix}.png"));
                snapshot
                    .render(app.view(), &app.theme())
                    .save(&file)
                    .expect("writes the picture");
                println!("{}", file.display());
            }
        }
    }
}
