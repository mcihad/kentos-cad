//! An agent drawing fast (docs/adr/9520): a whole plan in one call through the product's commands, a write that only
//! adds written in the same call, one that changes shown first, the drawing's picture and its state in words.

use kentos_commands::{DrawingFont, DrawingUnit};
use kentos_headless::agent_tools::{self, Guard};
use kentos_headless::{HeadlessError, NewDrawing, Session};
use serde_json::{Value, json};

fn drawing() -> Session {
    Session::new(&NewDrawing {
        name: "Ajan".into(),
        srid: 0,
        plot_scale: 50.0,
        drawing_font: DrawingFont::Barlow,
        drawing_unit: Some(DrawingUnit::M),
        building: true,
    })
    .expect("a drawing")
}

fn tool(s: &mut Session, g: &mut Guard, name: &str, args: &Value) -> Result<Value, HeadlessError> {
    agent_tools::call(s, g, name, args)
}

fn objects(s: &Session) -> u64 {
    s.summary()["objects"].as_u64().expect("a count")
}

/// A flat of two rooms, as a model writes it: the doors before their walls, layers that are not there yet.
fn flat() -> Value {
    json!({
        "label": "İki odalı plan",
        "layers": [{ "name": "Duvar", "color": "#E0B040", "lineWeight": 0.5 }],
        "items": [
            { "kind": "door", "layer": "Kapı", "wall": "dis", "at": [2.0, 0.0], "type": "Kapı 90", "as": "giris" },
            { "kind": "door", "layer": "Kapı", "wall": "bölme", "along": 1.5, "type": "Kapı 90" },
            { "kind": "window", "layer": "Pencere", "wall": "dis", "at": [6.5, 6.0], "type": "Pencere 120" },
            { "kind": "wall", "as": "dis", "layer": "Duvar", "pts": [[0, 0], [8, 0], [8, 6], [0, 6]], "closed": true, "width": 0.25 },
            { "kind": "wall", "as": "bölme", "layer": "duvar", "pts": [[4, 0], [4, 6]], "width": 0.1 },
            { "kind": "space", "layer": "Mahal", "at": [2, 3], "name": "Salon" },
            { "kind": "space", "layer": "Mahal", "at": [6, 3], "name": "Yatak odası" },
            { "kind": "column", "layer": "Kolon", "at": [4, 6], "size": [0.3, 0.5] },
            { "kind": "dimension", "layer": "Ölçü", "pts": [[0, 0], [4, 0], [8, 0]], "offset": -1.0 },
            { "kind": "rectangle", "layer": "Mobilya", "at": [0.5, 4.0], "size": [2.0, 0.9] },
            { "kind": "circle", "layer": "Mobilya", "at": [2, 2], "r": 0.5 },
            { "kind": "arc", "layer": "Mobilya", "at": [6, 2], "r": 0.5, "from": 0, "to": 90 },
            { "kind": "line", "layer": "Mobilya", "pts": [[5, 1], [7, 1]] },
            { "kind": "text", "layer": "Yazı", "at": [4, -2], "text": "ZEMİN KAT PLANI", "height": 0.3, "align": "middleCenter" },
        ]
    })
}

#[test]
fn a_whole_plan_is_drawn_in_one_call_and_one_undo_step() {
    let mut s = drawing();
    let mut g = Guard::new();
    let before = objects(&s);
    let done = tool(&mut s, &mut g, "scene.draw", &flat()).expect("drawn");
    assert_eq!(done["written"], true, "{done:#}");
    // Two walls, three openings, two spaces, a column, two dimensions of the chain, four shapes and a text.
    assert_eq!(done["added"], 15, "{done:#}");
    assert_eq!(objects(&s), before + 15);
    // Eight layers named, those a new drawing starts with found by name and not added again.
    let added = done["layersAdded"].as_array().map_or(0, Vec::len);
    assert!((1..8).contains(&added), "{done:#}");
    let names = serde_json::to_string(s.layers()).unwrap();
    for name in [
        "Duvar", "Kapı", "Pencere", "Mahal", "Kolon", "Ölçü", "Mobilya", "Yazı",
    ] {
        assert_eq!(
            names.matches(&format!("\"name\":\"{name}\"")).count(),
            1,
            "{name}"
        );
    }
    for name in ["dis", "bölme", "giris"] {
        let uid = done["uids"][name].as_str().expect("its id").to_owned();
        assert!(s.entity(&uid).is_ok(), "{name}");
    }
    // The door is in the wall it named: the objects are the commands' own, not lines.
    let door = s.entity(done["uids"]["giris"].as_str().unwrap()).unwrap();
    assert!(
        door.to_string()
            .contains(done["uids"]["dis"].as_str().unwrap()),
        "{door:#}"
    );
    assert!(
        done.to_string().len() < 1_500,
        "the answer stays short: {done}"
    );
    assert_eq!(s.undo().as_deref(), Some("İki odalı plan"));
    assert_eq!(
        objects(&s),
        before,
        "one undo step takes the whole plan back"
    );
}

#[test]
fn a_second_call_draws_on_the_first_ones_layers_and_walls() {
    let mut s = drawing();
    let mut g = Guard::new();
    let first = tool(&mut s, &mut g, "scene.draw", &flat()).expect("drawn");
    let wall = first["uids"]["dis"].clone();
    let layers = s.layers().len();
    let done = tool(
        &mut s,
        &mut g,
        "scene.draw",
        &json!({ "items": [
            { "kind": "window", "layer": "PENCERE", "wall": wall, "at": [2, 6], "type": "Pencere 120" },
            { "kind": "command", "command": "cad.line.create", "input": { "layerId": "Mobilya", "a": { "x": 0, "y": -3 }, "b": { "x": 8, "y": -3 } } },
        ] }),
    )
    .expect("drawn");
    assert_eq!(
        (&done["written"], &done["added"]),
        (&json!(true), &json!(2)),
        "{done:#}"
    );
    assert_eq!(
        s.layers().len(),
        layers,
        "a layer there is found whatever its case"
    );
}

#[test]
fn a_wrong_item_draws_nothing_and_says_which() {
    let mut s = drawing();
    let mut g = Guard::new();
    let before = objects(&s);
    let e = tool(
        &mut s,
        &mut g,
        "scene.draw",
        &json!({ "items": [
        { "kind": "line", "pts": [[0, 0], [1, 0]] }, { "kind": "circle", "at": [0, 0] } ] }),
    )
    .expect_err("no radius");
    assert_eq!(e.code, "invalid_input");
    assert!(
        e.message.contains("items[1]") && e.message.contains('r'),
        "{}",
        e.message
    );
    // A command's own refusal comes back whole, nothing of the call written.
    let refused = tool(
        &mut s,
        &mut g,
        "scene.draw",
        &json!({ "items": [
        { "kind": "line", "pts": [[0, 0], [1, 0]] },
        { "kind": "door", "wall": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3002", "at": [0, 0] } ] }),
    )
    .expect("an answer");
    assert_ne!(refused["status"], "completed", "{refused:#}");
    assert_eq!(refused["written"], false);
    assert!(refused["error"]["message"].is_string());
    assert_eq!(objects(&s), before);
}

#[test]
fn auto_writes_what_only_adds_and_shows_what_changes() {
    let mut s = drawing();
    let mut g = Guard::new();
    let drawn = tool(
        &mut s,
        &mut g,
        "scene.draw",
        &json!({ "items": [
        { "kind": "line", "as": "a", "pts": [[0, 0], [4, 0]] } ] }),
    )
    .expect("drawn");
    let uid = drawn["uids"]["a"].clone();
    let run =
        json!({ "command": "cad.entities.delete", "input": { "uids": [uid] }, "mode": "auto" });
    let shown = tool(&mut s, &mut g, "cad.run", &run).expect("a plan");
    assert_eq!(
        (&shown["written"], &shown["removed"]),
        (&json!(false), &json!(1)),
        "{shown:#}"
    );
    assert_eq!(objects(&s), 1, "nothing taken away without the second word");
    let mut execute = run.clone();
    execute["mode"] = json!("execute");
    execute["planId"] = shown["planId"].clone();
    tool(&mut s, &mut g, "cad.run", &execute).expect("executed");
    assert_eq!(objects(&s), 0);
    // A set with one step that takes away is shown too, whatever else it adds.
    let layer = s.summary()["activeLayer"].clone();
    let set = tool(&mut s, &mut g, "command.batch", &json!({ "mode": "auto", "steps": [
        { "command": "cad.line.create", "as": "c", "input": { "layerId": layer, "a": { "x": 0, "y": 0 }, "b": { "x": 1, "y": 0 } } },
        { "command": "cad.entities.delete", "input": { "uids": ["$c"] } } ] }))
    .expect("a plan");
    assert_eq!(set["written"], false, "{set:#}");
    assert_eq!(objects(&s), 0);
}

#[test]
fn a_steps_name_written_as_name_still_names_it() {
    let mut s = drawing();
    let mut g = Guard::new();
    let done = tool(&mut s, &mut g, "command.batch", &json!({ "mode": "auto", "steps": [
        { "command": "cad.layers.edit", "name": "k", "input": { "operation": "add", "name": "Aks" } },
        { "command": "cad.line.create", "input": { "layerId": "$k.layer", "a": { "x": 0, "y": 0 }, "b": { "x": 1, "y": 0 } } } ] }))
    .expect("drawn");
    assert_eq!(
        (&done["written"], &done["added"]),
        (&json!(true), &json!(1)),
        "{done:#}"
    );
}

#[test]
fn the_picture_is_a_png_of_the_part_asked_for() {
    let mut s = drawing();
    let mut g = Guard::new();
    let nothing = tool(&mut s, &mut g, "scene.picture", &json!({})).expect_err("an empty drawing");
    assert_eq!(nothing.code, "invalid_input");
    tool(&mut s, &mut g, "scene.draw", &flat()).expect("drawn");
    let seen = tool(&mut s, &mut g, "scene.picture", &json!({})).expect("a picture");
    assert_eq!(seen["image"]["mimeType"], "image/png");
    assert!(
        seen["image"]["data"]
            .as_str()
            .unwrap()
            .starts_with("iVBORw0KGgo")
    );
    let long = seen["width"]
        .as_u64()
        .unwrap()
        .max(seen["height"].as_u64().unwrap());
    assert!((1_050..=1_150).contains(&long), "{long}");
    let near = tool(
        &mut s,
        &mut g,
        "scene.picture",
        &json!({ "bbox": [0, 0, 4, 6], "side": 500 }),
    )
    .expect("a part");
    assert_eq!(near["bbox"], json!([0.0, 0.0, 4.0, 6.0]));
    if let Ok(folder) = std::env::var("KENTOS_AGENT_PICTURE") {
        for (name, picture) in [("butun", &seen), ("oda", &near)] {
            std::fs::write(
                format!("{folder}/ajan-{name}.txt"),
                picture["image"]["data"].as_str().unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn the_context_says_the_state_in_a_few_lines() {
    let mut s = drawing();
    let mut g = Guard::new();
    tool(&mut s, &mut g, "scene.draw", &flat()).expect("drawn");
    let words = agent_tools::context(&mut s).expect("a drawing");
    assert!(words.contains("çizim ölçeği: 1:"), "{words}");
    for part in [
        "15 nesne",
        "etkin katman: ",
        "Pencere",
        "çizilenlerin kutusu: x ",
    ] {
        assert!(words.contains(part), "{part} in {words}");
    }
    assert!(words.len() < 900, "{} bytes: {words}", words.len());
}

/// What drawing the flat costs an agent, the old way and this one: model turns and bytes read and written, printed.
#[test]
#[ignore = "a measurement, printed"]
fn the_cost_of_drawing_a_plan() {
    let mut s = drawing();
    let mut g = Guard::new();
    let bytes = |v: &Value| v.to_string().len();
    let tools: usize = agent_tools::tools()
        .iter()
        .map(|t| t.name.len() + t.description.len() + bytes(&t.input))
        .sum();
    let draw = agent_tools::tools()
        .into_iter()
        .find(|t| t.name == "scene.draw")
        .unwrap();
    println!(
        "tools {tools} bytes, scene.draw alone {}",
        draw.description.len() + bytes(&draw.input)
    );
    // The old way: the state, then each command searched and described, the batch planned and executed.
    let mut read = 0;
    let mut turns = 0;
    for (name, args) in [("drawing.summary", json!({})), ("scene.layers", json!({}))] {
        read += bytes(&tool(&mut s, &mut g, name, &args).unwrap());
        turns += 1;
    }
    for word in [
        "katman", "duvar", "kapı", "mahal", "kolon", "ölçü", "nesne", "yazı",
    ] {
        read += bytes(&tool(&mut s, &mut g, "catalog.search", &json!({ "query": word })).unwrap());
    }
    for c in [
        "cad.layers.edit",
        "cad.walls.create",
        "cad.openings.create",
        "cad.spaces.create",
        "cad.columns.create",
        "cad.dimensions.create",
        "cad.entities.create",
    ] {
        read += bytes(&tool(&mut s, &mut g, "catalog.describe", &json!({ "command": c })).unwrap());
    }
    turns += 2;
    let mut plan = flat();
    plan["mode"] = json!("plan");
    let began = std::time::Instant::now();
    let planned = tool(&mut s, &mut g, "scene.draw", &plan).unwrap();
    println!("planned in {:?}", began.elapsed());
    turns += 2;
    println!(
        "old way: {turns} turns at least, {} bytes read",
        read + 2 * bytes(&planned)
    );
    let began = std::time::Instant::now();
    let done = tool(&mut s, &mut g, "scene.draw", &flat()).unwrap();
    println!(
        "one call: 1 turn, {} bytes written, {} read, {:?}",
        bytes(&flat()),
        bytes(&done),
        began.elapsed()
    );
    let began = std::time::Instant::now();
    let seen = tool(&mut s, &mut g, "scene.picture", &json!({})).unwrap();
    println!(
        "picture {}x{}, {} bytes, {:?}",
        seen["width"],
        seen["height"],
        bytes(&seen),
        began.elapsed()
    );
}
