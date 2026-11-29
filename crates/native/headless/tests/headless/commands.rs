//! The headless host's commands: drawing, measuring, groups, refusals, pages, the protocol and jobs (headless.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

/// A CBS project's file holds no drawing layer's objects (docs/adr/9196 §2): Python's and MCP's save refuses them as
/// the desktop's does and says which layer and how (`cad.layers.migrate`); the structure alone saves. The desktop's
/// test moves the layer and saves (tests/cbs_storage_tests.rs).
#[test]
fn a_cbs_projects_file_takes_no_drawing_layers_objects() {
    let mut s = new_drawing();
    let active = s.summary()["activeLayer"]
        .as_str()
        .expect("an active layer")
        .to_owned();
    let uid = created(
        &s.run("cad.polygon.create", None, Op::Execute, square(&active))
            .expect("runs"),
    );
    let dir = scratch("cbs-save");
    let path = dir.join("kent.kcad");
    let refused = s.save(Some(&path)).expect_err("refused");
    assert_eq!(refused.code, "data_held_in_file");
    assert!(
        refused
            .message
            .starts_with("Kaydedilmedi: bu bir CBS projesi"),
        "{}",
        refused.message
    );
    assert!(
        refused.message.contains("cad.layers.migrate"),
        "{}",
        refused.message
    );
    assert!(!path.exists());
    let gone = s
        .run(
            "cad.entities.delete",
            None,
            Op::Execute,
            json!({ "uids": [uid] }),
        )
        .expect("runs");
    assert_eq!(gone["status"], "completed", "{gone}");
    s.save(Some(&path)).expect("saves");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_polygon_is_made_measured_moved_to_a_layer_saved_and_read_back() {
    // A CAD project's file keeps its objects (docs/adr/9196 §2).
    let mut s = drawing_of(Workspace::Cad);
    let summary = s.summary();
    assert_eq!(summary["settings"]["srid"], 5256);
    assert_eq!(summary["objects"], 0);
    let active = summary["activeLayer"]
        .as_str()
        .expect("an active layer")
        .to_owned();

    // Planned first: nothing is written.
    let plan = s
        .run("cad.polygon.create", Some(1), Op::Plan, square(&active))
        .expect("runs");
    assert_eq!(plan["status"], "completed", "{plan}");
    assert_eq!(s.summary()["objects"], 0);

    let uid = created(
        &s.run("cad.polygon.create", None, Op::Execute, square(&active))
            .expect("runs"),
    );
    let m = s.measure(&uid).expect("measures");
    assert_eq!(m.kind, "polygon");
    assert_eq!(m.area, Some(250.0));
    assert_eq!(m.length, Some(65.0));

    // Onto another layer of the standard tree.
    let layers = serde_json::to_value(s.layers()).expect("the tree");
    let target = first_layer_other_than(&layers, &active).expect("another layer");
    let moved = s
        .run(
            "cad.entities.set",
            None,
            Op::Execute,
            json!({"uids": [uid], "operation": "layer", "layerId": target}),
        )
        .expect("runs");
    assert_eq!(moved["status"], "completed", "{moved}");
    assert_eq!(s.entity(&uid).expect("found")["entity"]["layerId"], target);

    let dir = scratch("save");
    let path = dir.join("ada.kcad");
    let saved = s.save(Some(&path)).expect("saves");
    assert!(saved["bytes"].as_u64().unwrap_or(0) > 0);
    assert_eq!(s.summary()["dirty"], false);

    let back = Session::open(&path).expect("reads back");
    assert_eq!(back.summary()["objects"], 1);
    assert_eq!(back.measure(&uid).expect("same id").area, Some(250.0));
    assert_eq!(
        back.entity(&uid).expect("found")["entity"]["layerId"],
        target
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_group_is_one_undo_step_and_a_cancelled_one_leaves_nothing() {
    let mut s = new_drawing();
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();

    s.begin_group("Betik").expect("opens");
    for _ in 0..3 {
        created(
            &s.run("cad.polygon.create", None, Op::Execute, square(&layer))
                .expect("runs"),
        );
    }
    assert!(s.cancel_group());
    assert_eq!(
        s.summary()["objects"],
        0,
        "a failed script leaves nothing half done"
    );

    s.begin_group("Betik").expect("opens");
    for _ in 0..3 {
        created(
            &s.run("cad.polygon.create", None, Op::Execute, square(&layer))
                .expect("runs"),
        );
    }
    assert!(s.end_group());
    assert_eq!(s.summary()["objects"], 3);
    assert_eq!(s.undo().as_deref(), Some("Betik"));
    assert_eq!(s.summary()["objects"], 0, "one step takes all three back");
}

#[test]
fn a_refusal_is_the_commands_own_answer_and_the_hosts_failures_say_why() {
    let mut s = new_drawing();
    // The command refuses: its CommandResult says why.
    let refused = s
        .run(
            "cad.polygon.create",
            None,
            Op::Execute,
            square("yok-boyle-katman"),
        )
        .expect("answers");
    assert_eq!(refused["status"], "failed");
    assert_eq!(refused["error"]["code"], "layer_not_found");

    // The host refuses: a server command, an unknown one, input of another shape.
    let server = s
        .run("project.rename", None, Op::Execute, json!({}))
        .expect_err("the server's");
    assert_eq!(server.code, "server_command");
    let unknown = s
        .run("cad.nothing", None, Op::Execute, json!({}))
        .expect_err("unknown");
    assert_eq!(unknown.code, "unknown_command");
    let shape = s
        .run(
            "cad.polygon.create",
            None,
            Op::Execute,
            json!({"layerId": 3}),
        )
        .expect_err("not its type");
    assert_eq!(shape.code, "invalid_input");
    let version = s
        .run("cad.polygon.create", Some(99), Op::Execute, square("x"))
        .expect_err("no such version");
    assert_eq!(version.code, "unknown_version");
}

#[test]
fn every_command_marked_desktop_runs_here_and_the_catalog_lists_them_all() {
    let catalog = catalog();
    let commands = catalog["commands"].as_array().expect("commands");
    let desktop: Vec<(&str, u64)> = commands
        .iter()
        .filter(|c| {
            c["hosts"]
                .as_array()
                .is_some_and(|h| h.iter().any(|x| x == "desktop"))
        })
        .map(|c| {
            (
                c["id"].as_str().unwrap_or(""),
                c["version"].as_u64().unwrap_or(0),
            )
        })
        .collect();
    let mut here: Vec<(&str, u64)> = kentos_headless::commands()
        .iter()
        .map(|(n, v)| (*n, u64::from(*v)))
        .collect();
    let mut listed = desktop.clone();
    here.sort_unstable();
    listed.sort_unstable();
    assert_eq!(here, listed);
    for c in commands {
        assert!(
            c["input"].is_object() && c["output"].is_object(),
            "{}: schemas",
            c["id"]
        );
    }
}

#[test]
fn pages_follow_the_drawing_and_a_cursor_reads_on() {
    let mut s = new_drawing();
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    let mut uids = Vec::new();
    for _ in 0..5 {
        uids.push(created(
            &s.run("cad.polygon.create", None, Op::Execute, square(&layer))
                .expect("runs"),
        ));
    }
    let first = s.entities(None, None, None, None, Some(2)).expect("a page");
    let got: Vec<&str> = first.items.iter().map(|i| i.uid.as_str()).collect();
    assert_eq!(
        got,
        uids[..2].iter().map(String::as_str).collect::<Vec<_>>()
    );
    let next = first.next.clone().expect("more");
    let rest = s
        .entities(None, None, None, Some(next), Some(10))
        .expect("the rest");
    assert_eq!(rest.items.len(), 3);
    assert!(rest.next.is_none());
    let none = s
        .entities(None, Some(vec!["line".into()]), None, None, None)
        .expect("a page");
    assert!(none.items.is_empty());
}

#[test]
fn a_drawing_another_host_owns_answers_the_same_requests_by_name() {
    use kentos_headless::rpc;
    let snapshot = kentos_project::new_project::new_project(&NewDrawing {
        name: "Konsol".into(),
        srid: 5256,
        plot_scale: 1000.0,
        workspace: Workspace::Cad,
        drawing_font: DrawingFont::Barlow,
        province: None,
        drawing_unit: None,
        annotation: None,
        cad_work: None,
        heights: None,
    })
    .expect("a new project");
    let mut doc = kentos_domain::Document::from_snapshot(snapshot).expect("a document");
    let layer = doc.layers().active().to_owned();

    let answer = rpc::call(
        &mut doc,
        "run",
        &json!({"command": "cad.polygon.create", "op": "execute", "input": square(&layer)}),
    )
    .expect("runs");
    let uid = created(&answer);
    let summary = rpc::call(&mut doc, "summary", &json!({})).expect("a summary");
    assert_eq!(summary["objects"], 1);
    assert_eq!(summary["canUndo"], true);
    let measure = rpc::call(&mut doc, "measure", &json!({"uid": uid})).expect("measures");
    assert_eq!(measure["area"], 250.0);
    let page = rpc::call(
        &mut doc,
        "entities",
        &json!({"kinds": ["polygon"], "bbox": [423499, 4512299, 423501, 4512301], "limit": 5}),
    )
    .expect("a page");
    assert_eq!(page["items"][0]["uid"], uid.as_str());
    let one = rpc::call(&mut doc, "entity", &json!({"uid": uid})).expect("the object");
    assert_eq!(one["entity"]["kind"], "polygon");
    let layers = rpc::call(&mut doc, "layers", &json!(null)).expect("the tree");
    assert!(layers.as_array().is_some_and(|n| !n.is_empty()));

    let unknown = rpc::call(&mut doc, "undo", &json!({})).expect_err("the host's own");
    assert_eq!(unknown.code, "unknown_method");
    let shape =
        rpc::call(&mut doc, "entities", &json!({"bbox": [1, 2]})).expect_err("four numbers");
    assert_eq!(shape.code, "invalid_input");
    let missing = rpc::call(&mut doc, "run", &json!({"op": "execute"})).expect_err("no command");
    assert_eq!(missing.code, "invalid_input");
}

/// A CAD project in millimetres asked by name (docs/adr/0245): the room is
/// written in metres and measured in m²; the project says mm is its unit.
#[test]
fn a_millimetre_cad_project_is_drawn_and_measured_in_metres() {
    let choices = kentos_headless::new_drawing(
        &json!({ "name": "Oda", "workspace": "cad", "drawingUnit": "mm" }),
    )
    .expect("the wizard's project");
    let mut s = Session::new(&choices).expect("a new project");
    let summary = s.summary();
    assert_eq!(summary["settings"]["srid"], 0);
    assert_eq!(summary["settings"]["drawingUnit"], "mm");
    assert_eq!(
        summary["units"],
        json!({ "length": "m", "area": "m2", "drawing": "mm" })
    );
    let layer = summary["activeLayer"].as_str().expect("a layer").to_owned();
    let uid = created(
        &s.run(
            "cad.polygon.create",
            None,
            Op::Execute,
            json!({ "layerId": layer, "pts": [
                {"x": 0.0, "y": 0.0}, {"x": 4.0, "y": 0.0}, {"x": 4.0, "y": 3.0}, {"x": 0.0, "y": 3.0}
            ] }),
        )
        .expect("runs"),
    );
    let m = s.measure(&uid).expect("measures");
    assert_eq!((m.area, m.length), (Some(12.0), Some(14.0)));
    assert_eq!(
        serde_json::to_value(&m.units).expect("units"),
        json!({ "length": "m", "area": "m2", "drawing": "mm" })
    );
    // A geographic project's values are degrees.
    let wgs = kentos_headless::new_drawing(&json!({ "srid": 4326 })).expect("a project");
    let s = Session::new(&wgs).expect("a new project");
    assert_eq!(s.summary()["units"]["length"], "degree");
    // A unit for a project with a system is refused, not dropped.
    let refused = kentos_headless::new_drawing(&json!({ "srid": 5256, "drawingUnit": "cm" }))
        .expect_err("refused");
    assert_eq!(refused.code, "invalid_input");
}

/// docs/adr/0256 §4, §5: a measure says what it was taken in and how; a
/// batch gives each object, the sums and the basis once; the ellipsoid's
/// and the ground's need a system and a height; the summary gives the axes'
/// and angles' conventions.
#[test]
fn a_measure_says_its_basis_and_a_batch_sums() {
    let choices = kentos_headless::new_drawing(
        &json!({ "name": "Oda", "workspace": "cad", "drawingUnit": "mm" }),
    )
    .expect("the wizard's project");
    let mut s = Session::new(&choices).expect("a new project");
    let summary = s.summary();
    assert_eq!(
        summary["conventions"],
        json!({ "workspace": "cad", "axes": { "x": "east", "y": "north" }, "labels": { "x": "X", "y": "Y" },
                "polar": { "zero": "east", "turn": "ccw" }, "angleUnit": "deg" })
    );
    let layer = summary["activeLayer"].as_str().expect("a layer").to_owned();
    let room = created(
        &s.run(
            "cad.polygon.create",
            None,
            Op::Execute,
            json!({ "layerId": layer, "pts": [
                {"x": 0.0, "y": 0.0}, {"x": 4.0, "y": 0.0}, {"x": 4.0, "y": 3.0}, {"x": 0.0, "y": 3.0}
            ] }),
        )
        .expect("runs"),
    );
    let wall = created(
        &s.run(
            "cad.line.create",
            None,
            Op::Execute,
            json!({ "layerId": layer, "a": {"x": 0.0, "y": 0.0}, "b": {"x": 0.0, "y": 2.5} }),
        )
        .expect("runs"),
    );
    let m = s.measure(&room).expect("measures");
    assert_eq!(
        serde_json::to_value(&m.basis).expect("basis"),
        json!({ "srid": 0, "system": "Yerel (koordinat sistemi yok)", "kind": "local", "frame": "world", "method": "plane" })
    );
    let many = s
        .measure_many(
            &[room.clone(), wall.clone()],
            kentos_headless::Method::Plane,
        )
        .expect("measures");
    assert_eq!(
        (many.totals.count, many.totals.area, many.totals.length),
        (2, 12.0, 16.5)
    );
    assert_eq!(many.items[1].area, None);
    // No system: no ellipsoid.
    let refused = s
        .measure_by(&room, kentos_headless::Method::Ellipsoid)
        .expect_err("no system");
    assert_eq!(refused.code, "method_unavailable");
    // Over the rpc, as the desktop's console and its agents ask.
    let mut doc = s.document().clone();
    let answer = kentos_headless::rpc::call(
        &mut doc,
        "measureMany",
        &json!({ "uids": [room, wall], "method": null }),
    )
    .expect("answers");
    assert_eq!(answer["totals"]["area"], 12.0);

    // A CBS project in TUREF / TM33: the plane's and the ellipsoid's, and the ground's with a height.
    let tm = kentos_headless::new_drawing(&json!({ "srid": 5256 })).expect("a project");
    let mut s = Session::new(&tm).expect("a new project");
    assert_eq!(
        s.summary()["conventions"]["labels"],
        json!({ "x": "Y", "y": "X" })
    );
    assert_eq!(
        s.summary()["conventions"]["polar"],
        json!({ "zero": "north", "turn": "cw" })
    );
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    let (x, y) = (500_000.0, 4_400_000.0);
    let square = created(
        &s.run(
            "cad.polygon.create",
            None,
            Op::Execute,
            json!({ "layerId": layer, "pts": [
                {"x": x, "y": y}, {"x": x + 100.0, "y": y}, {"x": x + 100.0, "y": y + 100.0}, {"x": x, "y": y + 100.0}
            ] }),
        )
        .expect("runs"),
    );
    let plane = s.measure(&square).expect("plane");
    assert_eq!(plane.area, Some(10_000.0));
    let ellipsoid = s
        .measure_by(&square, kentos_headless::Method::Ellipsoid)
        .expect("ellipsoid");
    assert_eq!(ellipsoid.basis.kind, "projected");
    assert_eq!(ellipsoid.basis.method, kentos_headless::Method::Ellipsoid);
    // On the central meridian the projection's scale is k0 = 1: the ellipsoid's area is the plane's over k0².
    let area = ellipsoid.area.expect("an area");
    assert!((area - 10_000.0).abs() < 1.0, "{area}");
    let ground = s
        .measure_by(&square, kentos_headless::Method::Ground)
        .expect_err("no height");
    assert_eq!(ground.code, "method_unavailable");
}

#[test]
fn a_call_answers_with_its_summary_and_a_page_gives_each_object_its_stamp() {
    let mut s = new_drawing();
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    let answer = s
        .call(json!({ "command": "cad.polygon.create", "input": square(&layer), "requestId": "betik:1" }))
        .expect("answers");
    let uid = created(&answer);
    assert_eq!(answer["summary"]["added"], json!([uid.clone()]));
    let call = answer["call"].as_u64().expect("a journal row");
    // The page's stamp is the summary's.
    let page = s.entities(None, None, None, None, None).expect("a page");
    let item = page.items.iter().find(|i| i.uid == uid).expect("listed");
    assert_eq!(
        answer["summary"]["stamps"]["objects"][&uid],
        json!(item.stamp)
    );
    // The summary of the drawing gives the parts' stamps.
    let stamps = &s.summary()["stamps"];
    for part in ["layers", "settings", "styles", "sheets"] {
        assert_eq!(stamps[part].as_str().map(str::len), Some(16), "{part}");
    }
    // Sent again: answered as before, applied once.
    let again = s
        .call(json!({ "command": "cad.polygon.create", "input": square(&layer), "requestId": "betik:1" }))
        .expect("answers");
    assert_eq!(again["replayed"], true);
    assert_eq!(s.summary()["objects"], 1);
    // The journal has the row, and replays on a new drawing.
    let journal = s.journal();
    assert_eq!(journal["format"], "kentos.replay/1");
    assert_eq!(journal["calls"][0]["seq"].as_u64(), Some(call));
    let mut other = new_drawing();
    let report = other.replay(journal).expect("replays");
    assert_eq!(
        (report["same"].as_u64(), report["failed"].as_u64()),
        (Some(1), Some(0))
    );
    assert_eq!(other.summary()["objects"], 1);
}

#[test]
fn a_command_runs_as_a_job_and_its_write_comes_in() {
    let mut s = new_drawing();
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    let started = s
        .start(json!({ "command": "cad.polygon.create", "input": square(&layer) }))
        .expect("starts");
    let id = started["id"].as_str().expect("an id").to_owned();
    assert!(matches!(
        started["phase"].as_str(),
        Some("queued" | "computing" | "staged" | "done")
    ));
    let done = s.wait(&id).expect("waits");
    assert_eq!(done["phase"], "done", "{done}");
    assert_eq!(s.summary()["objects"], 1);
    // Stopping it now: the write stands.
    let refused = s.cancel(&id).expect_err("refused");
    assert_eq!(refused.code, "already_committed");
    assert_eq!(s.job("yok").expect_err("unknown").code, "unknown_job");
}
