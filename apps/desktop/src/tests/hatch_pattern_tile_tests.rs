//! Seçimden desen oluştur (usage review G30-35, docs/adr/9387): a tile drawn in the drawing (its box a rectangle, a
//! brick's lines inside), selected, made a pattern in the Tarama desenleri window. The pattern opens in the designer as a
//! new one, nothing written until Kaydet; saved, Tarama offers it and its PAT text reads back the same. `screens` draws
//! the designer and a parcel hatched with it into `.run/gui-evidence/kullanim-9387/`.

use iced::Size;
use kentos_domain::Slot;
use serde_json::{Value, json};

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, command, make_cad};
use crate::hatch_patterns_window::Event as PatternsEvent;

/// A 2 × 1 m tile beside the drawing's parcel: its box, a course line, a head joint below it and one above at the
/// box's edge (a brick bond), all selected.
fn drawn_tile() -> (App, [f64; 2]) {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    // Beside the drawing's parcel (its first corner), so a picture shows both.
    let model = &app.document.as_ref().expect("a drawing").model;
    let corner = model
        .entities()
        .find_map(|e| match e {
            kentos_commands::Entity::Polygon(p) | kentos_commands::Entity::Polyline(p) => p.pts.first().copied(),
            _ => None,
        })
        .unwrap_or_else(|| model.origin());
    let at = [corner.x + 30.0, corner.y];
    let p = |x: f64, y: f64| json!({ "x": at[0] + x, "y": at[1] + y });
    let made = command(
        &mut app,
        "cad.entities.create",
        json!({ "layerId": "parsel", "objects": [
            { "geometry": { "kind": "polyline", "closed": true, "pts": [p(0.0, 0.0), p(2.0, 0.0), p(2.0, 1.0), p(0.0, 1.0)] } },
            { "geometry": { "kind": "line", "a": p(0.0, 0.5), "b": p(2.0, 0.5) } },
            { "geometry": { "kind": "line", "a": p(1.0, 0.0), "b": p(1.0, 0.5) } },
            { "geometry": { "kind": "line", "a": p(0.0, 0.5), "b": p(0.0, 1.0) } },
        ] }),
    );
    let slots: Vec<Slot> = made["output"]["ids"]
        .as_array()
        .expect("made")
        .iter()
        .filter_map(Value::as_u64)
        .map(|i| Slot(i as u32))
        .collect();
    assert_eq!(slots.len(), 4, "{made}");
    app.selection.set(slots);
    (app, at)
}

fn send(app: &mut App, e: PatternsEvent) {
    let _ = app.update(crate::hatch_patterns_window::msg(e));
}

#[test]
fn the_selected_tile_becomes_a_pattern_written_only_by_kaydet() {
    let (mut app, _) = drawn_tile();
    let _ = app.update(Message::Run("hatchPatterns.manage"));
    send(&mut app, PatternsEvent::FromSelection);
    let defs = |app: &App| app.document.as_ref().expect("a drawing").settings().hatch_patterns.clone();
    assert!(defs(&app).is_empty(), "nothing written before Kaydet");
    let editor = app
        .cad
        .hatch_patterns_window
        .as_ref()
        .and_then(|w| w.editor.clone())
        .expect("the designer open on the tile's pattern");
    let def = editor.read().expect("a pattern");
    assert_eq!(def.name, "KARO1");
    // The box is the rectangle, not a line of the pattern: three families, the course a whole line 1 m apart, the
    // head joints half a metre on, half a metre off, the box's width apart.
    assert_eq!(def.lines.len(), 3, "{def:?}");
    assert_eq!((def.lines[0].angle, def.lines[0].offset), (0.0, [0.0, 1.0]));
    assert!(def.lines[0].dashes.is_empty());
    assert_eq!((def.lines[1].angle, def.lines[1].offset[1]), (90.0, 2.0));
    assert_eq!(def.lines[1].dashes, vec![0.5, -0.5]);
    assert_eq!(def.lines[2].origin, [0.0, 0.5]);

    use crate::hatch_pattern_editor::Edit;
    send(&mut app, PatternsEvent::Editor(Edit::Name("TUGLA-KARO".into())));
    send(&mut app, PatternsEvent::SaveEditor);
    let saved = defs(&app);
    assert_eq!(saved.len(), 1);
    assert_eq!((saved[0].name.as_str(), saved[0].lines.len()), ("TUGLA-KARO", 3));
    let _ = app.update(Message::Run("tool.hatch"));
    assert!(app.session.option_choices("D").iter().any(|c| c.label == "TUGLA-KARO (proje)"));
    let _ = app.update(Message::Run("tool.cancel"));

    // Its PAT text reads back the same families: another program opens it.
    let out = command(&mut app, "cad.hatchpatterns.edit", json!({ "operation": "export" }));
    let pat = out["output"]["pat"].as_str().expect("the PAT text");
    let read = kentos_formats::pat::read_pat(pat, kentos_commands::HatchPatternUnit::Drawing, "karo.pat");
    assert!(read.problems.is_empty(), "{:?}", read.problems);
    assert_eq!(read.patterns[0].lines, saved[0].lines);
}

#[test]
fn nothing_selected_and_a_skew_line_are_said() {
    let (mut app, at) = drawn_tile();
    let rectangle = app.selection.ids()[0];
    let _ = app.update(Message::Run("hatchPatterns.manage"));
    app.selection.set([]);
    send(&mut app, PatternsEvent::FromSelection);
    let said = |app: &App| app.cad.hatch_patterns_window.as_ref().and_then(|w| w.said.clone()).map(|s| s.1);
    assert!(said(&app).is_some_and(|s| s.contains("Desen olacak nesne verilmedi")), "{:?}", said(&app));
    // A line the 2 × 1 box does not repeat along (its slope 0.37 a box's width): said with its reason, no designer.
    let p = |x: f64, y: f64| json!({ "x": at[0] + x, "y": at[1] + y });
    let made = command(
        &mut app,
        "cad.entities.create",
        json!({ "layerId": "parsel", "objects": [{ "geometry": { "kind": "line", "a": p(0.0, 0.0), "b": p(2.0, 0.37) } }] }),
    );
    let slot = made["output"]["ids"][0].as_u64().expect("made") as u32;
    app.selection.set([rectangle, Slot(slot)]);
    let _ = app.update(Message::Run("hatchPatterns.manage"));
    send(&mut app, PatternsEvent::FromSelection);
    assert!(said(&app).is_some_and(|s| s.contains("kendini tekrarladığı bir yönde değil")), "{:?}", said(&app));
    assert!(app.cad.hatch_patterns_window.as_ref().is_some_and(|w| w.editor.is_none()));
}

/// The pictures: the window with the tile selected, the designer on its pattern, a parcel hatched with it.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib hatch_pattern_tile_tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::files_testing::usage_shots("9387", "01-secimden-pencere", || {
        let (mut app, _) = drawn_tile();
        let _ = app.update(Message::Run("hatchPatterns.manage"));
        app
    });
    crate::files_testing::usage_shots("9387", "02-secimden-tasarlayici", || {
        let (mut app, _) = drawn_tile();
        let _ = app.update(Message::Run("hatchPatterns.manage"));
        send(&mut app, PatternsEvent::FromSelection);
        send(
            &mut app,
            PatternsEvent::Editor(crate::hatch_pattern_editor::Edit::Name("TUGLA-KARO".into())),
        );
        app
    });
    crate::files_testing::usage_shots("9387", "03-secimden-tarama", || {
        let (mut app, at) = drawn_tile();
        let mut shown: Vec<Slot> = app.selection.ids().to_vec();
        let _ = app.update(Message::Run("hatchPatterns.manage"));
        send(&mut app, PatternsEvent::FromSelection);
        send(
            &mut app,
            PatternsEvent::Editor(crate::hatch_pattern_editor::Edit::Name("TUGLA-KARO".into())),
        );
        send(&mut app, PatternsEvent::SaveEditor);
        send(&mut app, PatternsEvent::Close);
        let p = |x: f64, y: f64| json!({ "x": at[0] + x, "y": at[1] + y });
        let wall = command(
            &mut app,
            "cad.entities.create",
            json!({ "layerId": "parsel", "objects": [{ "geometry": { "kind": "polyline", "closed": true,
                "pts": [p(3.0, 0.0), p(13.0, 0.0), p(13.0, 6.0), p(3.0, 6.0)] } }] }),
        );
        let uid = wall["output"]["created"][0].as_str().expect("the wall").to_owned();
        shown.extend(wall["output"]["ids"][0].as_u64().map(|i| Slot(i as u32)));
        let hatch = command(
            &mut app,
            "cad.entities.hatch",
            json!({ "layerId": "parsel", "pattern": { "name": "TUGLA-KARO", "scale": 1.0, "basis": "world" },
                    "region": { "kind": "objects", "uids": [uid] } }),
        );
        assert!(hatch["output"]["created"][0].is_string(), "{hatch}");
        // The tile and the wall hatched with it in sight, nothing selected.
        let _ = app.update(Message::WindowResized(Size::new(1440.0, 900.0)));
        let _ = shown;
        let _ = app.update(Message::Run("view.zoomExtents"));
        app.selection.set([]);
        app
    });
}
