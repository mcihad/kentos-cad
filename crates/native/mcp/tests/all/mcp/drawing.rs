//! Drawing through the MCP tools: the semantic commands, constraints, grips and their plans and undo. (mcp.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

#[test]
fn analytic_line_arc_fillet_uses_the_same_endpoint_pick_and_plan_through_mcp() {
    let mut raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/interaction/v1/objects.kcad"
    ))
    .unwrap();
    raw["settings"]["workspace"] = json!("cad");
    raw["settings"]["srid"] = json!(0);
    raw["settings"]["drawingUnit"] = json!("m");
    raw["entities"] = json!([
        {"kind":"line","id":1,"layerId":"cizim","attrs":{},"a":{"x":-5.,"y":0.},"b":{"x":10.,"y":0.}},
        {"kind":"arc","id":2,"layerId":"cizim","attrs":{},"c":{"x":4.,"y":3.},"r":2.,"a0":std::f64::consts::PI,"a1":0.}
    ]);
    let dir = std::env::temp_dir().join(format!("kentos-mcp-curved-fillet-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("fillet.json");
    std::fs::write(&path, raw.to_string()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let uids = call(
        &mut server,
        "cad.entities.select",
        json!({"drawing":drawing,"region":{"kind":"all"}}),
    )["structuredContent"]["output"]["uids"]
        .clone();
    let corner = json!({"kind":"lines","first":{"uid":uids[0],"at":{"x":0.,"y":0.}},"second":{"uid":uids[1],"at":{"x":2.049,"y":3.007}}});
    let plan = call(
        &mut server,
        "cad.entities.fillet",
        json!({"drawing":drawing,"op":"plan","corner":corner,"radius":1.}),
    );
    assert_eq!(plan["structuredContent"]["status"], "completed", "{plan}");
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    let made = call(
        &mut server,
        "cad.entities.fillet",
        json!({"drawing":drawing,"corner":corner,"radius":1.}),
    );
    assert_eq!(made["structuredContent"]["status"], "completed", "{made}");
    assert_eq!(
        made["structuredContent"]["output"]["created"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let entities=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    assert_eq!(entities.as_array().unwrap().len(), 3);
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn property_selection_and_bulk_text_height_use_the_same_command_through_mcp() {
    let mut raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/interaction/v1/objects.kcad"
    ))
    .unwrap();
    raw["settings"]["workspace"] = json!("cad");
    raw["settings"]["srid"] = json!(0);
    raw["settings"]["drawingUnit"] = json!("m");
    raw["entities"] = json!([
        {"kind":"text","id":1,"layerId":"cizim","attrs":{},"p":{"x":0,"y":0},"text":"A","height":0.3,"rotation":0},
        {"kind":"text","id":2,"layerId":"cizim","attrs":{},"p":{"x":2,"y":0},"text":"B","height":0.5,"rotation":0},
        {"kind":"line","id":3,"layerId":"cizim","attrs":{},"a":{"x":0,"y":1},"b":{"x":5,"y":1}}
    ]);
    let dir = std::env::temp_dir().join(format!(
        "kentos-mcp-property-selection-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("selection.json");
    std::fs::write(&path, raw.to_string()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let region = json!({"kind":"properties","source":{"kind":"all"},"query":{"textHeightMin":0.3,"textHeightMax":0.3}});
    let selected = call(
        &mut server,
        "cad.entities.select",
        json!({"drawing":drawing,"region":region}),
    )["structuredContent"]["output"]["uids"]
        .clone();
    assert_eq!(selected.as_array().unwrap().len(), 1);
    let processing = call(
        &mut server,
        "cad.processing.run",
        json!({"drawing":drawing,"tool":"selection.byExpression","parameters":{"input":{"scope":"all"},"condition":"true","cadFilter":true,"textHeightMin":0.3,"textHeightMax":0.3}}),
    );
    assert_eq!(
        processing["structuredContent"]["output"]["selected"], selected,
        "{processing}"
    );
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let input = json!({"drawing":drawing,"edit":{"kind":"height","uids":selected,"height":0.35},"op":"plan"});
    let planned = call(&mut server, "cad.texts.edit", input);
    assert_eq!(
        planned["structuredContent"]["status"], "completed",
        "{planned}"
    );
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    let changed = call(
        &mut server,
        "cad.texts.edit",
        json!({"drawing":drawing,"edit":{"kind":"height","uids":selected,"height":0.35}}),
    );
    assert_eq!(
        changed["structuredContent"]["output"]["changed"], selected,
        "{changed}"
    );
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    let isolate = json!({"kind":"isolate","uids":selected});
    let planned = call(
        &mut server,
        "cad.entities.isolate",
        json!({"drawing":drawing,"action":isolate,"op":"plan"}),
    );
    assert_eq!(
        planned["structuredContent"]["output"]["hidden"], 2,
        "{planned}"
    );
    assert_eq!(
        call(
            &mut server,
            "cad.entities.select",
            json!({"drawing":drawing,"region":{"kind":"all"}})
        )["structuredContent"]["output"]["uids"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    let isolated = call(
        &mut server,
        "cad.entities.isolate",
        json!({"drawing":drawing,"action":isolate}),
    );
    assert_eq!(
        isolated["structuredContent"]["output"]["retained"], 1,
        "{isolated}"
    );
    assert_eq!(
        call(
            &mut server,
            "cad.entities.select",
            json!({"drawing":drawing,"region":{"kind":"all"}})
        )["structuredContent"]["output"]["uids"],
        selected
    );
    let processing = call(
        &mut server,
        "cad.processing.run",
        json!({"drawing":drawing,"tool":"selection.byExpression","parameters":{"input":{"scope":"all"},"condition":"true"}}),
    );
    assert_eq!(
        processing["structuredContent"]["output"]["selected"], selected,
        "{processing}"
    );
    call(
        &mut server,
        "cad.entities.isolate",
        json!({"drawing":drawing,"action":{"kind":"end"}}),
    );
    assert_eq!(
        call(
            &mut server,
            "cad.entities.select",
            json!({"drawing":drawing,"region":{"kind":"all"}})
        )["structuredContent"]["output"]["uids"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// Ötele by its meaning (docs/adr/0246): the line 2 of the traces' drawing
/// moved 0.2 m west is the copy the desktop's Ötele tool writes for the same
/// request (crates/native/interaction, tests/all/edits.rs) and Python's
/// (python/tests/test_offset.py): x = 486979.8 from y = 4420006 to 4420018.
#[test]
fn an_offset_by_its_meaning_gives_the_tools_copy() {
    let scene = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../fixtures/interaction/v1/edits.kcad"
    );
    let mut server = Server::new();
    let opened = call(&mut server, "drawing.open", json!({ "path": scene }));
    let drawing = opened["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    let page = call(
        &mut server,
        "drawing.entities",
        json!({ "drawing": drawing, "kinds": ["line"], "bbox": [486979, 4420005, 486981, 4420019] }),
    );
    let line = page["structuredContent"]["items"]
        .as_array()
        .and_then(|items| items.iter().find(|i| i["entity"]["id"] == 2))
        .and_then(|i| i["uid"].as_str())
        .expect("the line 2")
        .to_owned();
    let ask_offset = |op: &str| {
        json!({
            "drawing": drawing,
            "op": op,
            "uids": [line],
            "by": { "kind": "distance", "distance": 0.2, "side": { "x": 486977.0, "y": 4420010.0 } }
        })
    };
    let planned = call(&mut server, "cad.entities.offset", ask_offset("plan"));
    assert_eq!(planned["isError"], false, "{planned}");
    let copy = planned["structuredContent"]["output"]["entities"][0].clone();
    let written = call(&mut server, "cad.entities.offset", ask_offset("execute"));
    assert_eq!(written["isError"], false, "{written}");
    let output = &written["structuredContent"]["output"];
    assert_eq!(output["distances"], json!([0.2]));
    let made = output["created"][0].as_str().expect("a copy").to_owned();
    let page = call(
        &mut server,
        "drawing.entities",
        json!({ "drawing": drawing, "kinds": ["line"], "bbox": [486979.7, 4420005, 486979.9, 4420019] }),
    );
    let written_copy = page["structuredContent"]["items"]
        .as_array()
        .and_then(|items| items.iter().find(|i| i["uid"] == made.as_str()))
        .map(|i| i["entity"].clone())
        .expect("the copy");
    for (end, y) in [("a", 4420006.0), ("b", 4420018.0)] {
        assert_eq!(written_copy[end], json!({ "x": 486979.8, "y": y }), "{end}");
        assert_eq!(copy[end], written_copy[end], "the plan is what was written");
    }
    let refused = call(
        &mut server,
        "cad.entities.offset",
        json!({ "drawing": drawing, "uids": [line], "by": { "kind": "distance", "distance": 0.0, "side": { "x": 0.0, "y": 0.0 } } }),
    );
    assert_eq!(refused["isError"], true);
    assert_eq!(
        refused["structuredContent"]["error"]["code"],
        "invalid_distance"
    );
    assert_eq!(refused["structuredContent"]["error"]["path"], "by.distance");
    let undone = call(&mut server, "drawing.undo", json!({ "drawing": drawing }));
    assert_eq!(undone["structuredContent"]["step"], "Ötele");
}

#[test]
fn selection_and_donut_use_the_same_native_commands_as_python() {
    let mut server = Server::new();
    let made = call(&mut server, "drawing.new", json!({"workspace":"cad"}));
    let drawing = made["structuredContent"]["drawing"].clone();
    let summary = made["structuredContent"]["summary"].clone();
    let layer = summary["activeLayer"].clone();
    let locked = call(
        &mut server,
        "cad.settings.set",
        json!({"drawing":drawing,"projectType":"gis","plotScale":500}),
    );
    assert_eq!(
        locked["structuredContent"]["error"]["code"], "project_type_locked",
        "{locked}"
    );
    let after = call(&mut server, "drawing.summary", json!({"drawing":drawing}));
    assert_eq!(
        after["structuredContent"]["settings"], summary["settings"],
        "whole input refused"
    );
    let ring = call(
        &mut server,
        "cad.donut.create",
        json!({"drawing":drawing,"layerId":layer,
        "center":{"x":0.0,"y":0.0},"inner":2.0,"outer":6.0}),
    );
    assert_eq!(ring["structuredContent"]["status"], "completed", "{ring}");
    let uid = ring["structuredContent"]["output"]["created"][0].clone();
    let selected = call(
        &mut server,
        "drawing.select",
        json!({"drawing":drawing,"uids":[uid,uid]}),
    );
    assert_eq!(selected["structuredContent"]["selected"], 1, "{selected}");
    let selection = call(&mut server, "drawing.selection", json!({"drawing":drawing}));
    assert_eq!(selection["structuredContent"]["uids"], json!([uid]));
    for bad in [
        json!(null),
        json!("not-a-list"),
        json!([uid, 17]),
        json!([uid, "missing"]),
    ] {
        let failed = call(
            &mut server,
            "drawing.select",
            json!({"drawing":drawing,"uids":bad}),
        );
        assert_eq!(failed["isError"], true, "{failed}");
        let selection = call(&mut server, "drawing.selection", json!({"drawing":drawing}));
        assert_eq!(selection["structuredContent"]["uids"], json!([uid]));
    }
    let after = call(&mut server, "drawing.summary", json!({"drawing":drawing}));
    assert_eq!(
        after["structuredContent"]["revision"],
        ring["structuredContent"]["output"]["revision"]
    );
    let _ = call(
        &mut server,
        "cad.entities.delete",
        json!({"drawing":drawing,"uids":[uid]}),
    );
    let selection = call(&mut server, "drawing.selection", json!({"drawing":drawing}));
    assert_eq!(selection["structuredContent"]["uids"], json!([]));
}

/// The architecture tool is semantic for an agent too: clear dimensions, preview, one undo, and
/// the existing space engine measure the resulting wall without client-side geometry generation.
#[test]
fn a_rectangular_architectural_room_uses_the_same_semantic_command() {
    let mut server = Server::new();
    let made = call(&mut server, "drawing.new", json!({"workspace":"cad"}));
    let drawing = made["structuredContent"]["drawing"].clone();
    let layer = made["structuredContent"]["summary"]["activeLayer"].clone();
    let listed = ask(&mut server, 1, "tools/list", json!({}));
    let tool = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "cad.walls.rectangle")
        .expect("semantic tool");
    assert_eq!(tool["annotations"]["readOnlyHint"], false);
    let mut input = json!({"drawing":drawing,"layerId":layer,
        "frame":{"kind":"size","corner":{"x":0,"y":0},"length":4,"width":3,
            "toward":{"x":5,"y":4}},"reference":"inner","width":0.2,"op":"plan"});
    let preview = call(&mut server, "cad.walls.rectangle", input.clone());
    assert_eq!(preview["isError"], false, "{preview}");
    assert_eq!(
        preview["structuredContent"]["output"]["walls"][0]["kind"],
        "wall"
    );
    let summary = call(&mut server, "drawing.summary", json!({"drawing":drawing}));
    assert_eq!(
        summary["structuredContent"]["objects"], 0,
        "plan wrote a wall"
    );
    input["op"] = json!("execute");
    let done = call(&mut server, "cad.walls.rectangle", input);
    assert_eq!(done["isError"], false, "{done}");
    assert_eq!(
        done["structuredContent"]["output"]["uids"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let _ = call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    let summary = call(&mut server, "drawing.summary", json!({"drawing":drawing}));
    assert_eq!(
        summary["structuredContent"]["objects"], 0,
        "not one undo step"
    );
    let _ = call(&mut server, "drawing.redo", json!({"drawing":drawing}));
    let room = call(
        &mut server,
        "cad.spaces.create",
        json!({"drawing":drawing,"layerId":layer,
        "spaces":[{"seed":{"x":2,"y":1.5},"name":"Oda","number":"01"}]}),
    );
    assert_eq!(room["isError"], false, "{room}");
    let measured = call(
        &mut server,
        "cad.spaces.quantities",
        json!({"drawing":drawing}),
    );
    assert_eq!(
        measured["structuredContent"]["output"]["spaces"][0]["area"],
        12.0
    );
    let summary = call(&mut server, "drawing.summary", json!({"drawing":drawing}));
    assert_eq!(summary["structuredContent"]["objects"], 2);
    assert_eq!(summary["structuredContent"]["settings"]["plotScale"], 100.0);
}

#[test]
fn measured_partition_is_discoverable_and_plannable_without_client_geometry() {
    let mut server = Server::new();
    let made = call(&mut server, "drawing.new", json!({"workspace":"cad"}));
    let drawing = made["structuredContent"]["drawing"].clone();
    let layer = made["structuredContent"]["summary"]["activeLayer"].clone();
    let listed = ask(&mut server, 1, "tools/list", json!({}));
    assert!(
        listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["name"] == "cad.walls.partition")
    );
    let room = call(
        &mut server,
        "cad.walls.rectangle",
        json!({"drawing":drawing,"layerId":layer,
        "frame":{"kind":"corners","a":{"x":0,"y":0},"b":{"x":8,"y":6}},"width":0.2}),
    );
    let source = room["structuredContent"]["output"]["uids"][0].clone();
    let mut input = json!({"drawing":drawing,"op":"plan","source":{"wall":source,"edge":0},"distance":3,
        "wall":{"layerId":layer,"walls":[{"pts":[],"width":0.15}]}});
    let preview = call(&mut server, "cad.walls.partition", input.clone());
    assert_eq!(preview["isError"], false, "{preview}");
    assert_eq!(preview["structuredContent"]["output"]["clearDistance"], 3.0);
    let count = call(&mut server, "drawing.summary", json!({"drawing":drawing}));
    assert_eq!(count["structuredContent"]["objects"], 1);
    input["op"] = json!("execute");
    let done = call(&mut server, "cad.walls.partition", input);
    assert_eq!(done["isError"], false, "{done}");
    let _ = call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    let count = call(&mut server, "drawing.summary", json!({"drawing":drawing}));
    assert_eq!(count["structuredContent"]["objects"], 1);
}

#[test]
fn architectural_template_review_preserves_settings_and_undoes_as_one_package() {
    let mut server = Server::new();
    let made = call(&mut server, "drawing.new", json!({"workspace":"cad"}));
    let drawing = made["structuredContent"]["drawing"].clone();
    let before = made["structuredContent"]["summary"].clone();
    let listed = ask(&mut server, 1, "tools/list", json!({}));
    let tool = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "cad.templates.apply")
        .unwrap();
    assert!(
        tool["inputSchema"]["properties"]["settingsMode"].is_object(),
        "{tool}"
    );
    let input = json!({"drawing":drawing,"name":"mimari","settingsMode":"keep","op":"plan"});
    let plan = call(&mut server, "cad.templates.apply", input.clone());
    assert_eq!(plan["isError"], false, "{plan}");
    let output = &plan["structuredContent"]["output"];
    assert_eq!(output["unit"], "m");
    assert_eq!(output["review"]["plotScale"], 100.0);
    let after_plan = call(&mut server, "drawing.summary", json!({"drawing":drawing}));
    assert_eq!(
        after_plan["structuredContent"], before,
        "plan wrote to the drawing"
    );
    let mut input = input;
    input["op"] = json!("execute");
    input["expectedRevision"] = output["revision"].clone();
    let done = call(&mut server, "cad.templates.apply", input);
    assert_eq!(done["isError"], false, "{done}");
    assert_eq!(
        done["structuredContent"]["output"]["review"]["mode"],
        "keep"
    );
    assert_eq!(
        done["structuredContent"]["output"]["sheets"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    let after = call(&mut server, "drawing.summary", json!({"drawing":drawing}));
    // The metre default is canonically omitted in settings; the semantic output
    // above reports the resolved unit. Preserve the stored representation too.
    assert_eq!(
        after["structuredContent"]["settings"]["drawingUnit"],
        before["settings"]["drawingUnit"]
    );
    assert_eq!(after["structuredContent"]["settings"]["plotScale"], 100.0);
    let _ = call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    let undone = call(&mut server, "drawing.summary", json!({"drawing":drawing}));
    assert_eq!(undone["structuredContent"]["settings"], before["settings"]);
    assert_eq!(undone["structuredContent"]["layers"], before["layers"]);
    let _ = call(&mut server, "drawing.redo", json!({"drawing":drawing}));
    let redone = call(&mut server, "drawing.summary", json!({"drawing":drawing}));
    assert_eq!(
        redone["structuredContent"]["settings"],
        after["structuredContent"]["settings"]
    );
    assert_eq!(
        redone["structuredContent"]["layers"],
        after["structuredContent"]["layers"]
    );
}

#[test]
fn bounded_curve_offset_requires_consent_and_reports_the_source_through_mcp() {
    let mut raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/interaction/v1/objects.kcad"
    ))
    .unwrap();
    raw["settings"]["workspace"] = json!("cad");
    raw["entities"] = json!([{"kind":"nurbs","id":1,"layerId":"cizim","attrs":{},"degree":2,
        "ctrl":[{"x":1.,"y":0.},{"x":1.,"y":1.},{"x":0.,"y":1.}],"knots":[0.,0.,0.,1.,1.,1.],
        "weights":[1.,std::f64::consts::FRAC_1_SQRT_2,1.],"closed":false}]);
    let dir =
        std::env::temp_dir().join(format!("kentos-mcp-bounded-offset-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("curve.json");
    std::fs::write(&path, raw.to_string()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let uids = call(
        &mut server,
        "cad.entities.select",
        json!({"drawing":drawing,"region":{"kind":"all"}}),
    )["structuredContent"]["output"]["uids"]
        .clone();
    let input = json!({"drawing":drawing,"uids":uids,"by":{"kind":"distance","distance":0.3,"side":{"x":2.,"y":2.}}});
    let failed = call(&mut server, "cad.entities.offset", input.clone());
    assert_eq!(failed["structuredContent"]["status"], "failed");
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    let mut input = input;
    input["approximation"] = json!({"tolerance":0.0001});
    input["op"] = json!("plan");
    let plan = call(&mut server, "cad.entities.offset", input.clone());
    assert_eq!(plan["structuredContent"]["status"], "completed");
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    input["op"] = json!("execute");
    let done = call(&mut server, "cad.entities.offset", input);
    assert_eq!(done["structuredContent"]["status"], "completed", "{done}");
    let r = &done["structuredContent"]["output"]["approximations"][0];
    assert_eq!(r["source"], uids[0]);
    assert_eq!(r["copyIndex"], 0);
    assert!(r["errorBound"].as_f64().unwrap() <= 0.0001);
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn ellipse_extension_is_analytic_and_atomic_through_mcp() {
    let mut raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/interaction/v1/objects.kcad"
    ))
    .unwrap();
    raw["settings"]["workspace"] = json!("cad");
    raw["origin"] = json!({"x":0,"y":0});
    raw["entities"] = json!([
        {"kind":"ellipse","id":1,"layerId":"cizim","attrs":{"QA":"ellipse"},"c":{"x":0,"y":0},"major":{"x":4,"y":0},"ratio":0.5,"t0":0,"t1":std::f64::consts::FRAC_PI_2},
        {"kind":"line","id":2,"layerId":"cizim","attrs":{},"a":{"x":-2,"y":0},"b":{"x":-2,"y":3}}
    ]);
    let dir =
        std::env::temp_dir().join(format!("kentos-mcp-ellipse-extend-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("curve.json");
    std::fs::write(&path, raw.to_string()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let source = &before[0]["uid"];
    let boundary = &before[1]["uid"];
    let mut input = json!({"drawing":drawing,"picks":[{"uid":source,"at":{"x":0,"y":2}}],"boundaries":{"kind":"objects","uids":[boundary]},"op":"plan"});
    let plan = call(&mut server, "cad.entities.extend", input.clone());
    assert_eq!(plan["structuredContent"]["status"], "completed", "{plan}");
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    input["op"] = json!("execute");
    let done = call(&mut server, "cad.entities.extend", input);
    assert_eq!(done["structuredContent"]["status"], "completed", "{done}");
    let after=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    assert_eq!(after[0]["uid"], *source);
    assert_eq!(after[0]["entity"]["kind"], "ellipse");
    assert_eq!(after[0]["entity"]["attrs"]["QA"], "ellipse");
    assert!(
        (after[0]["entity"]["t1"].as_f64().unwrap() - 2. * std::f64::consts::PI / 3.).abs() < 1e-12
    );
    assert_eq!(
        after[0]["entity"],
        plan["structuredContent"]["output"]["changed"][0]
    );
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn weighted_nurbs_dimension_refs_follow_the_same_mcp_edit_and_undo() {
    let mut raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/interaction/v1/objects.kcad"
    ))
    .unwrap();
    raw["settings"]["workspace"] = json!("cad");
    raw["origin"] = json!({"x":0,"y":0});
    raw["entities"] = json!([
        {"kind":"nurbs","id":1,"layerId":"cizim","attrs":{},"degree":2,"ctrl":[{"x":1,"y":0},{"x":1,"y":1},{"x":0,"y":1}],"knots":[2,2,2,6,6,6],"weights":[1,std::f64::consts::FRAC_1_SQRT_2,1]},
        {"kind":"dimension","id":2,"layerId":"cizim","attrs":{},"a":{"x":1,"y":0},"b":{"x":0.7,"y":0.7},"height":0.1,"offset":0.2}
    ]);
    let dir = std::env::temp_dir().join(format!("kentos-mcp-nurbs-refs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("curve.json");
    std::fs::write(&path, raw.to_string()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let rows=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let source = &rows[0]["uid"];
    let dimension = &rows[1]["uid"];
    let bound = call(
        &mut server,
        "cad.dimensions.reassociate",
        json!({"drawing":drawing,"uid":dimension,"points":[
            {"point":"a","to":{"uid":source,"place":{"kind":"start"}}},
            {"point":"b","to":{"uid":source,"place":{"kind":"along","part":0,"ring":0,"index":0,"t":0.5}}}
        ]}),
    );
    assert_eq!(bound["structuredContent"]["status"], "completed", "{bound}");
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let done = call(
        &mut server,
        "cad.curves.edit",
        json!({"drawing":drawing,"uid":source,"edit":{"kind":"moveControl","index":0,"at":{"x":2,"y":0}}}),
    );
    assert_eq!(done["structuredContent"]["status"], "completed", "{done}");
    let after=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let d = &after[1]["entity"];
    assert_eq!(d["a"], json!({"x":2.,"y":0.}));
    assert!((d["b"]["x"].as_f64().unwrap() - 1.).abs() < 1e-13);
    assert!((d["b"]["y"].as_f64().unwrap() - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-13);
    assert!(d["refs"]["a"].get("broken").is_none());
    assert!(d["refs"]["b"].get("broken").is_none());
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn split_curved_holed_area_keeps_each_mcp_hatch_on_its_seed_piece() {
    let mut raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/interaction/v1/objects.kcad"
    ))
    .unwrap();
    raw["settings"]["workspace"] = json!("cad");
    raw["entities"] = json!([{"kind":"polygon","id":1,"layerId":"cizim","attrs":{},
        "pts":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":2},{"x":0,"y":2}],"bulges":[0,1,0,1],
        "holes":[{"pts":[{"x":0.5,"y":0.5},{"x":1.5,"y":0.5},{"x":1.5,"y":1.5},{"x":0.5,"y":1.5}]}]}]);
    let dir = std::env::temp_dir().join(format!("kentos-mcp-area-ties-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("area.json");
    std::fs::write(&path, raw.to_string()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let source=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"][0]["uid"].clone();
    for x in [1., 3.] {
        let out = call(
            &mut server,
            "cad.entities.hatch",
            json!({"drawing":drawing,"region":{"kind":"point","at":{"x":x,"y":1.75}},"pattern":{"name":"ANSI31"},"layerId":"cizim"}),
        );
        assert_eq!(out["structuredContent"]["status"], "completed", "{out}");
    }
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let out = call(
        &mut server,
        "cad.areas.edit",
        json!({"drawing":drawing,"work":{"kind":"split","ids":[source],"line":[{"x":2,"y":-1},{"x":2,"y":3}]}}),
    );
    assert_eq!(out["structuredContent"]["status"], "completed", "{out}");
    let after=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    assert_eq!(after[1]["entity"]["assoc"]["outer"], source);
    assert_eq!(
        after[2]["entity"]["assoc"]["outer"],
        out["structuredContent"]["output"]["created"][0]
    );
    assert!(after[2]["entity"].get("holes").is_none());
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn ellipse_axis_constraints_use_the_same_mcp_diagnosis_and_keep_analytic_geometry() {
    let mut raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/interaction/v1/objects.kcad"
    ))
    .unwrap();
    raw["settings"]["workspace"] = json!("cad");
    raw["origin"] = json!({"x":0,"y":0});
    raw["entities"] = json!([
        {"kind":"ellipse","id":1,"layerId":"cizim","attrs":{},"c":{"x":0,"y":0},"major":{"x":4,"y":0},"ratio":0.5,"t0":0,"t1":0},
        {"kind":"line","id":2,"layerId":"cizim","attrs":{},"a":{"x":4,"y":0},"b":{"x":7,"y":0}}
    ]);
    let dir = std::env::temp_dir().join(format!(
        "kentos-mcp-ellipse-constraints-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ellipse.json");
    std::fs::write(&path, raw.to_string()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let items=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let part = |i: usize, p: &str| json!({"uid":items[i]["uid"],"element":{"kind":"point","place":{"kind":p}}});
    let (c, s, l) = (part(0, "center"), part(0, "start"), part(1, "start"));
    let added = call(
        &mut server,
        "cad.constraints.edit",
        json!({"drawing":drawing,"edit":{"kind":"add","constraints":[
            {"rule":{"kind":"fix","a":c}},{"rule":{"kind":"horizontal","a":c,"b":s}},
            {"rule":{"kind":"distance","a":c,"b":s,"parameter":"eksen"},"value":"4"},
            {"rule":{"kind":"coincident","a":s,"b":l}}
        ]}}),
    );
    assert_eq!(added["structuredContent"]["status"], "completed", "{added}");
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    for expression in ["45deg", "2m + 45deg", "2m / 1m"] {
        let input = json!({"drawing":drawing,"edits":[{"kind":"set","name":"eksen","expression":expression}]});
        let mut preview = input.clone();
        preview["op"] = json!("plan");
        let planned = call(&mut server, "cad.parameters.edit", preview);
        let actual = call(&mut server, "cad.parameters.edit", input);
        assert_eq!(actual["structuredContent"]["status"], "failed", "{actual}");
        assert_eq!(
            actual["structuredContent"]["error"]["code"],
            "parameter_kind"
        );
        assert_eq!(
            actual["structuredContent"]["error"],
            planned["structuredContent"]["error"]
        );
        assert_eq!(
            call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]
                ["items"],
            before
        );
    }
    let input = json!({"drawing":drawing,"edits":[{"kind":"set","name":"eksen","expression":"6"}]});
    let mut plan_input = input.clone();
    plan_input["op"] = json!("plan");
    let plan = call(&mut server, "cad.parameters.edit", plan_input);
    assert_eq!(plan["structuredContent"]["status"], "completed", "{plan}");
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    let done = call(&mut server, "cad.parameters.edit", input);
    assert_eq!(done["structuredContent"]["status"], "completed", "{done}");
    let after=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let e = &after[0]["entity"];
    assert_eq!(e["kind"], "ellipse");
    assert!((e["major"]["x"].as_f64().unwrap() - 6.).abs() < 1e-9);
    assert!((e["ratio"].as_f64().unwrap() - 1. / 3.).abs() < 1e-9);
    assert_eq!(e["t0"], e["t1"]);
    assert!((after[1]["entity"]["a"]["x"].as_f64().unwrap() - 6.).abs() < 1e-9);
    let query = call(
        &mut server,
        "cad.constraints.query",
        json!({"drawing":drawing}),
    );
    let mut q = query["structuredContent"]["output"]["diagnosis"].clone();
    let mut written = done["structuredContent"]["output"]["diagnosis"].clone();
    q.as_object_mut().unwrap().remove("iterations");
    written.as_object_mut().unwrap().remove("iterations");
    assert_eq!(q, written);
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    // Free the direction only, keeping the centre, length and attached line.
    let horizontal = added["structuredContent"]["output"]["added"][1].clone();
    let removed = call(
        &mut server,
        "cad.constraints.edit",
        json!({"drawing":drawing,"edit":{"kind":"remove","ids":[horizontal]}}),
    );
    assert_eq!(
        removed["structuredContent"]["status"], "completed",
        "{removed}"
    );
    let free_before = call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let turn = json!({"drawing":drawing,"edit":{"kind":"add","constraints":[{"rule":{"kind":"vertical","a":c,"b":s}}]}});
    let mut turn_plan = turn.clone();
    turn_plan["op"] = json!("plan");
    let planned = call(&mut server, "cad.constraints.edit", turn_plan);
    assert_eq!(
        planned["structuredContent"]["status"], "completed",
        "{planned}"
    );
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        free_before
    );
    let turned = call(&mut server, "cad.constraints.edit", turn);
    assert_eq!(
        turned["structuredContent"]["status"], "completed",
        "{turned}"
    );
    let rotated = call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let e = &rotated[0]["entity"];
    assert!(e["major"]["x"].as_f64().unwrap().abs() < 1e-8);
    assert!((e["major"]["y"].as_f64().unwrap().abs() - 4.).abs() < 1e-8);
    assert!((e["ratio"].as_f64().unwrap() - 0.5).abs() < 1e-8);
    assert!(
        (rotated[1]["entity"]["a"]["y"].as_f64().unwrap() - e["major"]["y"].as_f64().unwrap())
            .abs()
            < 1e-8
    );
    let turn_query = call(
        &mut server,
        "cad.constraints.query",
        json!({"drawing":drawing}),
    );
    let mut q = turn_query["structuredContent"]["output"]["diagnosis"].clone();
    let mut written = turned["structuredContent"]["output"]["diagnosis"].clone();
    q.as_object_mut().unwrap().remove("iterations");
    written.as_object_mut().unwrap().remove("iterations");
    assert_eq!(q, written);
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        free_before
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bounded_nurbs_end_constraints_share_mcp_plan_diagnosis_and_undo() {
    let mut raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/interaction/v1/objects.kcad"
    ))
    .unwrap();
    raw["settings"]["workspace"] = json!("cad");
    raw["settings"]["drawingUnit"] = json!("mm");
    raw["origin"] = json!({"x":0,"y":0});
    raw["entities"] = json!([
        {"kind":"nurbs","id":1,"layerId":"cizim","attrs":{},"degree":3,"ctrl":[{"x":0,"y":0},{"x":1,"y":3},{"x":3,"y":3},{"x":4,"y":3},{"x":6,"y":0}],"knots":[2,2,2,2,3,8,8,8,8],"weights":[1,2,0.7,3,1]},
        {"kind":"line","id":2,"layerId":"cizim","attrs":{},"a":{"x":6,"y":0},"b":{"x":10,"y":0}}
    ]);
    let dir = std::env::temp_dir().join(format!(
        "kentos-mcp-nurbs-constraints-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("nurbs.json");
    std::fs::write(&path, raw.to_string()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let items=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let part = |i: usize, p: &str| json!({"uid":items[i]["uid"],"element":{"kind":"point","place":{"kind":p}}});
    let (a, b, l) = (part(0, "start"), part(0, "end"), part(1, "start"));
    let added = call(
        &mut server,
        "cad.constraints.edit",
        json!({"drawing":drawing,"edit":{"kind":"add","constraints":[
            {"rule":{"kind":"fix","a":a}},{"rule":{"kind":"horizontal","a":a,"b":b}},
            {"rule":{"kind":"distance","a":a,"b":b,"parameter":"aciklik"},"value":"6m"},
            {"rule":{"kind":"coincident","a":b,"b":l}}
        ]}}),
    );
    assert_eq!(added["structuredContent"]["status"], "completed", "{added}");
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let input =
        json!({"drawing":drawing,"edits":[{"kind":"set","name":"aciklik","expression":"8m"}]});
    let mut plan_input = input.clone();
    plan_input["op"] = json!("plan");
    let plan = call(&mut server, "cad.parameters.edit", plan_input);
    assert_eq!(plan["structuredContent"]["status"], "completed", "{plan}");
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    let written = call(&mut server, "cad.parameters.edit", input);
    assert_eq!(
        written["structuredContent"]["status"], "completed",
        "{written}"
    );
    let after=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let n = &after[0]["entity"];
    assert_eq!(n["kind"], "nurbs");
    assert!((n["ctrl"][4]["x"].as_f64().unwrap() - 8.).abs() < 1e-8);
    assert_eq!(
        &n["ctrl"].as_array().unwrap()[..4],
        &before[0]["entity"]["ctrl"].as_array().unwrap()[..4]
    );
    for key in ["degree", "knots", "weights"] {
        assert_eq!(n[key], before[0]["entity"][key]);
    }
    assert!((after[1]["entity"]["a"]["x"].as_f64().unwrap() - 8.).abs() < 1e-8);
    let query = call(
        &mut server,
        "cad.constraints.query",
        json!({"drawing":drawing}),
    );
    let mut q = query["structuredContent"]["output"]["diagnosis"].clone();
    let mut w = written["structuredContent"]["output"]["diagnosis"].clone();
    q.as_object_mut().unwrap().remove("iterations");
    w.as_object_mut().unwrap().remove("iterations");
    assert_eq!(q, w);
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn insert_anchor_constraints_share_mcp_plan_diagnosis_and_single_undo() {
    let dir = std::env::temp_dir().join(format!(
        "kentos-mcp-insert-constraints-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("block.json");
    std::fs::write(
        &path,
        include_str!("../../../../../../fixtures/interaction/v1/constraint-block-anchors.kcad"),
    )
    .unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let items=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let mut geometry = json!({});
    for key in [
        "kind", "block", "p", "scale", "yScale", "rotation", "mirror",
    ] {
        geometry[key] = items[1]["entity"][key].clone();
    }
    geometry["p"] = json!({"x":6.,"y":2.});
    let input = json!({"drawing":drawing,"operation":"grip","changes":[{"kind":"update","uid":items[1]["uid"],"geometry":geometry}]});
    let mut plan = input.clone();
    plan["op"] = json!("plan");
    let p = call(&mut server, "cad.entities.edit", plan);
    assert_eq!(p["structuredContent"]["status"], "completed", "{p}");
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        items
    );
    let written = call(&mut server, "cad.entities.edit", input);
    assert_eq!(
        written["structuredContent"]["status"], "completed",
        "{written}"
    );
    let changed=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let mut expected = items[1]["entity"].clone();
    expected["p"] = json!({"x":6.,"y":2.});
    assert_eq!(changed[1]["entity"], expected);
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        items
    );
    let part = |i: usize, place: Value| json!({"uid":items[i]["uid"],"element":{"kind":"point","place":place}});
    let a = part(0, json!({"kind":"node","part":0}));
    let b = part(1, json!({"kind":"node","part":0}));
    let l = part(2, json!({"kind":"start"}));
    let added = call(
        &mut server,
        "cad.constraints.edit",
        json!({"drawing":drawing,"edit":{"kind":"add","constraints":[{"rule":{"kind":"fix","a":a}},{"rule":{"kind":"horizontal","a":a,"b":b}},{"rule":{"kind":"distance","a":a,"b":b,"parameter":"yerlesim"},"value":"6m"},{"rule":{"kind":"coincident","a":b,"b":l}}]}}),
    );
    assert_eq!(added["structuredContent"]["status"], "completed", "{added}");
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let input =
        json!({"drawing":drawing,"edits":[{"kind":"set","name":"yerlesim","expression":"8m"}]});
    let mut plan_input = input.clone();
    plan_input["op"] = json!("plan");
    let planned = call(&mut server, "cad.parameters.edit", plan_input);
    assert_eq!(
        planned["structuredContent"]["status"], "completed",
        "{planned}"
    );
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    let written = call(&mut server, "cad.parameters.edit", input);
    assert_eq!(
        written["structuredContent"]["status"], "completed",
        "{written}"
    );
    let after=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let mut expected = before[1]["entity"].clone();
    expected["p"] = json!({"x":8.,"y":0.});
    assert_eq!(after[1]["entity"], expected);
    assert_eq!(after[1]["uid"], before[1]["uid"]);
    assert_eq!(after[2]["entity"]["a"], json!({"x":8.,"y":0.}));
    let queried = call(
        &mut server,
        "cad.constraints.query",
        json!({"drawing":drawing}),
    );
    let mut q = queried["structuredContent"]["output"]["diagnosis"].clone();
    let mut w = written["structuredContent"]["output"]["diagnosis"].clone();
    q.as_object_mut().unwrap().remove("iterations");
    w.as_object_mut().unwrap().remove("iterations");
    assert_eq!(q, w);
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn temporary_first_object_hold_diagnoses_saved_constraints_in_mcp() {
    let dir =
        std::env::temp_dir().join(format!("kentos-mcp-temporary-hold-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("block.json");
    std::fs::write(
        &path,
        include_str!("../../../../../../fixtures/interaction/v1/constraint-block-anchors.kcad"),
    )
    .unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let items = call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let part = |i: usize| json!({"uid":items[i]["uid"],"element":{"kind":"point","place":{"kind":"node","part":0}}});
    let result = call(
        &mut server,
        "cad.constraints.edit",
        json!({"drawing":drawing,"edit":{"kind":"add","constraints":[{"rule":{"kind":"fix","a":part(0)}}]}}),
    );
    assert_eq!(
        result["structuredContent"]["status"], "completed",
        "{result}"
    );
    let input = json!({"drawing":drawing,"hold":[items[0]["uid"]],"edit":{"kind":"add","constraints":[{"rule":{"kind":"coincident","a":part(0),"b":part(1)}}]}});
    let mut plan_input = input.clone();
    plan_input["op"] = json!("plan");
    let planned = call(&mut server, "cad.constraints.edit", plan_input);
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        items
    );
    let written = call(&mut server, "cad.constraints.edit", input);
    assert_eq!(
        written["structuredContent"]["status"], "completed",
        "{written}"
    );
    let w = &written["structuredContent"]["output"]["diagnosis"];
    assert_eq!(planned["structuredContent"]["output"]["diagnosis"], *w);
    assert_eq!(w["status"], "fully");
    assert!(w.get("redundant").is_none());
    let mut q = call(
        &mut server,
        "cad.constraints.query",
        json!({"drawing":drawing}),
    )["structuredContent"]["output"]["diagnosis"]
        .clone();
    q["iterations"] = w["iterations"].clone();
    assert_eq!(q, *w);
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        items
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_elliptical_arc_grip_target_and_follower_share_mcp_plan_query_and_undo() {
    let dir =
        std::env::temp_dir().join(format!("kentos-mcp-ellipse-target-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("arc.json");
    std::fs::write(
        &path,
        include_str!("../../../../../../fixtures/interaction/v1/constraint-ellipse-drag.kcad"),
    )
    .unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let original=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let part = |i: usize, p: &str| json!({"uid":original[i]["uid"],"element":{"kind":"point","place":{"kind":p}}});
    let r = call(
        &mut server,
        "cad.constraints.edit",
        json!({"drawing":drawing,"edit":{"kind":"add","constraints":[{"rule":{"kind":"fix","a":part(0,"center")}},{"rule":{"kind":"distance","a":part(0,"start"),"b":part(0,"end"),"parameter":"kiris"},"value":"4.47213595499958m"},{"rule":{"kind":"coincident","a":part(0,"end"),"b":part(1,"start")}}]}}),
    );
    assert_eq!(r["structuredContent"]["status"], "completed", "{r}");
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let mut g = json!({});
    for key in ["kind", "c", "major", "ratio", "t0", "t1"] {
        g[key] = before[0]["entity"][key].clone();
    }
    g["t0"] = json!(0.3);
    let input = json!({"drawing":drawing,"operation":"grip","changes":[{"kind":"update","uid":before[0]["uid"],"geometry":g}]});
    let mut p = input.clone();
    p["op"] = json!("plan");
    let planned = call(&mut server, "cad.entities.edit", p);
    assert_eq!(
        planned["structuredContent"]["status"], "completed",
        "{planned}"
    );
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    assert_eq!(
        planned["structuredContent"]["summary"]["changed"]
            .as_array()
            .unwrap()
            .len(),
        2,
        "{planned}"
    );
    assert_eq!(
        planned["structuredContent"]["summary"]["dependents"],
        json!([before[1]["uid"]])
    );
    let r = call(&mut server, "cad.entities.edit", input);
    assert_eq!(r["structuredContent"]["status"], "completed", "{r}");
    let after=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    assert_eq!(
        planned["structuredContent"]["output"]["changed"],
        json!([after[0]["entity"]])
    );
    let e = &after[0]["entity"];
    let t = e["t0"].as_f64().unwrap();
    let a = e["major"]["x"].as_f64().unwrap();
    let b = e["major"]["y"].as_f64().unwrap();
    let ratio = e["ratio"].as_f64().unwrap();
    let x = e["c"]["x"].as_f64().unwrap() + a * t.cos() - b * ratio * t.sin();
    let y = e["c"]["y"].as_f64().unwrap() + b * t.cos() + a * ratio * t.sin();
    assert!(hypot(x - 4. * 0.3f64.cos(), y - 2. * 0.3f64.sin()) < 1e-8);
    assert_eq!(e["attrs"], before[0]["entity"]["attrs"]);
    assert_eq!(after[0]["uid"], before[0]["uid"]);
    assert_ne!(after[1]["entity"]["a"], before[1]["entity"]["a"]);
    let q = call(
        &mut server,
        "cad.constraints.query",
        json!({"drawing":drawing}),
    );
    assert_eq!(q["structuredContent"]["output"]["diagnosis"]["dof"], 6);
    assert!(
        q["structuredContent"]["output"]["constraints"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["holds"] == true)
    );
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_circular_path_edge_radius_shares_mcp_plan_persistence_query_and_undo() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-path-arc-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("arc.json");
    std::fs::write(
        &path,
        include_str!("../../../../../../fixtures/interaction/v1/constraint-arc-edge.kcad"),
    )
    .unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let items=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let uid = items[0]["uid"].clone();
    let point = |i| json!({"uid":uid,"element":{"kind":"point","place":{"kind":"vertex","part":0,"ring":0,"index":i}}});
    let added = call(
        &mut server,
        "cad.constraints.edit",
        json!({"drawing":drawing,"edit":{"kind":"add","constraints":[{"rule":{"kind":"fix","a":point(0)}},{"rule":{"kind":"fix","a":point(1)}},{"rule":{"kind":"radius","a":{"uid":uid,"element":{"kind":"arcEdge","part":0,"ring":0,"index":0}},"parameter":"r1"},"value":"2.5m"}]}}),
    );
    assert_eq!(added["structuredContent"]["status"], "completed", "{added}");
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let input = json!({"drawing":drawing,"edits":[{"kind":"set","name":"r1","expression":"3m"}]});
    let mut preview = input.clone();
    preview["op"] = json!("plan");
    let p = call(&mut server, "cad.parameters.edit", preview);
    assert_eq!(p["structuredContent"]["status"], "completed", "{p}");
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    let r = call(&mut server, "cad.parameters.edit", input);
    assert_eq!(r["structuredContent"]["status"], "completed", "{r}");
    let after=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    assert_eq!(
        p["structuredContent"]["output"]["changed"],
        json!([after[0]["entity"]])
    );
    assert_eq!(after[0]["uid"], uid);
    for key in ["kind", "id", "layerId", "attrs", "pts", "widths"] {
        assert_eq!(after[0]["entity"][key], before[0]["entity"][key]);
    }
    let b = after[0]["entity"]["bulges"][0].as_f64().unwrap();
    assert!((b - (3. - 5_f64.sqrt()) / 2.).abs() < 1e-8);
    let q = call(
        &mut server,
        "cad.constraints.query",
        json!({"drawing":drawing}),
    );
    assert_eq!(q["structuredContent"]["output"]["diagnosis"]["dof"], 0);
    assert!(
        q["structuredContent"]["output"]["constraints"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["holds"] == true)
    );
    let saved = dir.join("new.kcad");
    let result = call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert!(!result["isError"].as_bool().unwrap_or(false), "{result}");
    let again =
        call(&mut server, "drawing.open", json!({"path":saved}))["structuredContent"]["drawing"]
            .clone();
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":again}))["structuredContent"]["items"],
        after
    );
    let reopened = call(
        &mut server,
        "cad.constraints.query",
        json!({"drawing":again}),
    );
    assert!(
        reopened["structuredContent"]["output"]["constraints"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["holds"] == true)
    );
    let refused = call(
        &mut server,
        "cad.parameters.edit",
        json!({"drawing":drawing,"edits":[{"kind":"set","name":"r1","expression":"1.5m"}]}),
    );
    assert_eq!(refused["structuredContent"]["status"], "failed");
    assert_eq!(
        refused["structuredContent"]["error"]["code"],
        "constraint_conflict"
    );
    assert!(
        refused["structuredContent"]["error"]["message"]
            .as_str()
            .unwrap()
            .contains("sabit uçları 4 m uzaklıkta; yarıçap en az 2 m olmalı")
    );
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        after
    );
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn parameter_units_mcp_legacy_audit_is_readonly_and_repair_is_explicit() {
    let mut snapshot: kentos_commands::DocumentSnapshotV2 = serde_json::from_str(include_str!(
        "../../../../../../fixtures/kcad/v2/constraints.json"
    ))
    .unwrap();
    snapshot.settings.angle_unit = kentos_commands::AngleUnit::Grad;
    snapshot.constraints = serde_json::from_value(json!({"constraints":[],"parameters":[{"name":"legacy","kind":"number","expression":"pi"}]})).unwrap();
    let doc = kentos_domain::Document::from_snapshot_v2(snapshot).unwrap();
    let dir = std::env::temp_dir().join(format!("kentos-mcp-unit-legacy-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("legacy.kcad");
    kentos_headless::files::write(&doc, &path).unwrap();
    let before = std::fs::read(&path).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let query = call(
        &mut server,
        "cad.constraints.query",
        json!({"drawing":drawing}),
    );
    assert_eq!(query["structuredContent"]["status"], "completed", "{query}");
    assert_eq!(
        query["structuredContent"]["warnings"][0]["code"],
        "parameter_units_legacy"
    );
    assert_eq!(
        query["structuredContent"]["warnings"][0]["path"],
        "parameters[0].expression"
    );
    let saved = call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert!(!saved["isError"].as_bool().unwrap_or(false), "{saved}");
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let repaired = call(
        &mut server,
        "cad.parameters.edit",
        json!({"drawing":drawing,"edits":[{"kind":"set","name":"legacy","expression":"pi / 1rad"}]}),
    );
    assert_eq!(
        repaired["structuredContent"]["status"], "completed",
        "{repaired}"
    );
    assert!(
        (repaired["structuredContent"]["output"]["values"][0]["value"]
            .as_f64()
            .unwrap()
            - std::f64::consts::PI)
            .abs()
            < 1e-12
    );
    let query = call(
        &mut server,
        "cad.constraints.query",
        json!({"drawing":drawing}),
    );
    assert!(
        query["structuredContent"]["warnings"]
            .as_array()
            .is_none_or(Vec::is_empty),
        "{query}"
    );
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn full_ellipse_seam_survives_axis_swap_plan_save_and_undo_through_mcp() {
    let dir = std::env::temp_dir().join(format!(
        "kentos-mcp-full-ellipse-seam-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ellipse.kcad");
    let mut raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/interaction/v1/objects.kcad"
    ))
    .unwrap();
    raw["settings"]["workspace"] = json!("cad");
    raw["entities"] = json!([
        {"kind":"ellipse","id":1,"layerId":"cizim","attrs":{"QA":"full-phase"},
         "c":{"x":487000,"y":4420000},"major":{"x":4,"y":0},"ratio":0.5,"t0":0.6,"t1":0.6},
        {"kind":"line","id":2,"layerId":"cizim","attrs":{},
         "a":{"x":487000. + 4.*0.6f64.cos(),"y":4420000. + 2.*0.6f64.sin()},"b":{"x":487008,"y":4420003}}
    ]);
    std::fs::write(&path, raw.to_string()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let items = call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let part = |i: usize, p: &str| json!({"uid":items[i]["uid"],"element":{"kind":"point","place":{"kind":p}}});
    let r = call(
        &mut server,
        "cad.constraints.edit",
        json!({"drawing":drawing,"edit":{"kind":"add","constraints":[
            {"rule":{"kind":"fix","a":part(0,"center")}},
            {"rule":{"kind":"coincident","a":part(0,"start"),"b":part(1,"start")}}
        ]}}),
    );
    assert_eq!(r["structuredContent"]["status"], "completed", "{r}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let before = std::fs::read(&path).unwrap();
    let phase = 0.6 - std::f64::consts::FRAC_PI_2;
    let input = json!({"drawing":drawing,"operation":"grip","changes":[{"kind":"update","uid":items[0]["uid"],
        "geometry":{"kind":"ellipse","c":{"x":487000,"y":4420000},"major":{"x":0,"y":2},"ratio":0.75,"t0":phase,"t1":phase}}]});
    let mut plan = input.clone();
    plan["op"] = json!("plan");
    let planned = call(&mut server, "cad.entities.edit", plan);
    assert_eq!(
        planned["structuredContent"]["status"], "completed",
        "{planned}"
    );
    let written = call(&mut server, "cad.entities.edit", input);
    assert_eq!(
        written["structuredContent"]["status"], "completed",
        "{written}"
    );
    let after = call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    assert_eq!(
        planned["structuredContent"]["output"]["changed"],
        json!([after[0]["entity"]])
    );
    assert_eq!(after[0]["uid"], items[0]["uid"]);
    assert_eq!(after[0]["entity"]["attrs"]["QA"], "full-phase");
    let p = &after[1]["entity"]["a"];
    assert!(
        hypot(
            p["x"].as_f64().unwrap() - (487000. + 1.5 * 0.6f64.cos()),
            p["y"].as_f64().unwrap() - (4420000. + 2. * 0.6f64.sin())
        ) < 3e-9
    );
    let q = call(
        &mut server,
        "cad.constraints.query",
        json!({"drawing":drawing}),
    );
    assert!(
        q["structuredContent"]["output"]["constraints"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["holds"] == true)
    );
    assert_eq!(q["structuredContent"]["output"]["diagnosis"]["dof"], 5);
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_ne!(std::fs::read(&path).unwrap(), before);
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn named_ellipse_axis_grip_keeps_measure_follower_save_and_single_undo_through_mcp() {
    let dir = std::env::temp_dir().join(format!(
        "kentos-mcp-ellipse-axis-intent-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ellipse.kcad");
    std::fs::write(
        &path,
        include_bytes!("../../../../../../fixtures/interaction/v1/constraint-ellipse-axis.kcad"),
    )
    .unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let before = std::fs::read(&path).unwrap();
    let items=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let input = json!({"drawing":drawing,"operation":"grip","changes":[{"kind":"ellipseAxis","uid":items[0]["uid"],"index":1,"at":{"x":487000,"y":4420003}}]});
    let mut plan = input.clone();
    plan["op"] = json!("plan");
    let planned = call(&mut server, "cad.entities.edit", plan);
    assert_eq!(
        planned["structuredContent"]["status"], "completed",
        "{planned}"
    );
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        items
    );
    let result = call(&mut server, "cad.entities.edit", input);
    assert_eq!(
        result["structuredContent"]["status"], "completed",
        "{result}"
    );
    let after=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    assert_eq!(
        planned["structuredContent"]["output"]["changed"],
        json!([after[0]["entity"]])
    );
    assert_eq!(after[0]["uid"], items[0]["uid"]);
    assert_ne!(after[1]["entity"]["a"], items[1]["entity"]["a"]);
    let e = &after[0]["entity"];
    let major = &e["major"];
    let a = hypot(major["x"].as_f64().unwrap(), major["y"].as_f64().unwrap());
    assert!((a * e["ratio"].as_f64().unwrap() - 3.).abs() < 1e-8);
    let q = call(
        &mut server,
        "cad.constraints.query",
        json!({"drawing":drawing}),
    )["structuredContent"]["output"]
        .clone();
    assert!(
        q["constraints"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["holds"] == true)
    );
    assert_eq!(q["diagnosis"]["dof"], 4);
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_ne!(std::fs::read(&path).unwrap(), before);
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn technical_plate_parameters_grip_lock_and_explicit_relax_share_atomic_mcp_path() {
    let dir =
        std::env::temp_dir().join(format!("kentos-mcp-technical-plate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("plate.kcad");
    let baseline =
        include_bytes!("../../../../../../fixtures/interaction/v1/constraint-technical-plate.kcad");
    let check = |server: &mut Server, drawing: &Value, count, dof| {
        let q =
            call(server, "cad.constraints.query", json!({"drawing":drawing}))["structuredContent"]
                ["output"]
                .clone();
        let cs = q["constraints"].as_array().unwrap();
        assert_eq!(cs.len(), count);
        assert!(cs.iter().all(|c| c["holds"] == true), "{q}");
        assert_eq!(q["diagnosis"]["dof"], dof, "{q}");
        assert!(
            q["diagnosis"]["conflicting"].is_null() && q["diagnosis"]["broken"].is_null(),
            "{q}"
        );
        q
    };
    for (name, value) in [
        ("delik_yaricapi", "1.5"),
        ("taban", "7"),
        ("delik_araligi", "8"),
        ("grip", ""),
    ] {
        std::fs::write(&path, baseline).unwrap();
        let mut server = Server::new();
        let drawing = call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]
            ["drawing"]
            .clone();
        let before =
            call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]
                ["items"]
                .clone();
        check(&mut server, &drawing, 24, 4);
        let (command, input) = if name == "grip" {
            (
                "cad.entities.edit",
                json!({"drawing":drawing,"operation":"grip","changes":[{"kind":"ellipseAxis","uid":before[7]["uid"],"index":1,"at":{"x":487019.,"y":4420007.}}]}),
            )
        } else {
            (
                "cad.parameters.edit",
                json!({"drawing":drawing,"edits":[{"kind":"set","name":name,"expression":value}]}),
            )
        };
        let mut plan = input.clone();
        plan["op"] = json!("plan");
        let p = call(&mut server, command, plan);
        assert_eq!(p["structuredContent"]["status"], "completed", "{p}");
        assert_eq!(
            call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]
                ["items"],
            before
        );
        let done = call(&mut server, command, input);
        assert_eq!(done["structuredContent"]["status"], "completed", "{done}");
        let q = check(&mut server, &drawing, 24, 4);
        let after =
            call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]
                ["items"]
                .clone();
        let a = after.as_array().unwrap();
        let b = before.as_array().unwrap();
        if name == "grip" {
            assert_eq!(&a[..7], &b[..7]);
            assert_ne!(a[8]["entity"]["a"], b[8]["entity"]["a"]);
        } else {
            assert_eq!(&a[7..], &b[7..]);
            let left = &a[4]["entity"];
            let right = &a[5]["entity"];
            let line = &a[6]["entity"];
            let r = if name == "delik_yaricapi" { 1.5 } else { 1. };
            assert!((left["r"].as_f64().unwrap() - r).abs() < 1e-9);
            assert!((right["r"].as_f64().unwrap() - r).abs() < 1e-9);
            assert!(
                (line["a"]["y"].as_f64().unwrap() - left["c"]["y"].as_f64().unwrap() - r).abs()
                    < 1e-8
            );
            assert!(
                right["c"]["x"].as_f64().unwrap() > left["c"]["x"].as_f64().unwrap(),
                "hole branch preserved"
            );
            let reference = q["constraints"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["constraint"]["reference"] == true)
                .unwrap();
            let width: f64 = if name == "taban" { 14. } else { 12. };
            assert!((reference["measured"].as_f64().unwrap() - hypot(width, 8.)).abs() < 1e-8);
        }
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":path}),
        );
        assert_ne!(std::fs::read(&path).unwrap(), baseline);
        call(&mut server, "drawing.undo", json!({"drawing":drawing}));
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":path}),
        );
        assert_eq!(std::fs::read(&path).unwrap(), baseline);
    }
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    call(
        &mut server,
        "cad.layers.set",
        json!({"drawing":drawing,"operation":"locked","layer":"cizim","value":true}),
    );
    let refused = call(
        &mut server,
        "cad.parameters.edit",
        json!({"drawing":drawing,"edits":[{"kind":"set","name":"delik_yaricapi","expression":"1.5"}]}),
    );
    assert_eq!(
        refused["structuredContent"]["error"]["code"], "layer_locked",
        "{refused}"
    );
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    call(
        &mut server,
        "cad.layers.set",
        json!({"drawing":drawing,"operation":"locked","layer":"cizim","value":false}),
    );
    let mut geometry = before[0]["entity"].clone();
    geometry
        .as_object_mut()
        .unwrap()
        .retain(|k, _| ["kind", "a", "b"].contains(&k.as_str()));
    geometry["a"] = json!({"x":487001.,"y":4420000.});
    let mut input = json!({"drawing":drawing,"operation":"grip","changes":[{"kind":"update","uid":before[0]["uid"],"geometry":geometry}]});
    let refused = call(&mut server, "cad.entities.edit", input.clone());
    assert_eq!(
        refused["structuredContent"]["error"]["code"], "constraint_conflict",
        "{refused}"
    );
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    input["relaxConstraints"] = json!(true);
    let relaxed = call(&mut server, "cad.entities.edit", input);
    assert_eq!(
        relaxed["structuredContent"]["status"], "completed",
        "{relaxed}"
    );
    assert!(
        relaxed["structuredContent"]["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w["code"] == "constraints_relaxed")
    );
    check(&mut server, &drawing, 21, 9);
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), baseline);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn curved_tapered_polyline_recognition_uses_the_same_read_only_plan_for_agents() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-repeat-path-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("source.kcad");
    let mut server = Server::new();
    let made = call(
        &mut server,
        "drawing.new",
        json!({"workspace":"cad","drawingUnit":"mm"}),
    )["structuredContent"]
        .clone();
    let drawing = made["drawing"].clone();
    let layer = made["summary"]["activeLayer"].clone();
    let mut ids = Vec::new();
    for (pts, bulges, widths) in [
        (
            json!([{"x":0.,"y":0.},{"x":2.,"y":0.},{"x":1.5,"y":1.}]),
            json!([0.25, 0., -0.1]),
            json!([[0.1, 0.2], [0.2, 0.3], [0.3, 0.1]]),
        ),
        (
            json!([{"x":12.,"y":0.},{"x":10.,"y":0.},{"x":11.5,"y":1.}]),
            json!([-0.25, 0.1, 0.]),
            json!([[0.2, 0.1], [0.1, 0.3], [0.3, 0.2]]),
        ),
    ] {
        let answer = call(&mut server, "cad.polyline.create", json!({"drawing":drawing,"layerId":layer,"pts":pts,"bulges":bulges,"widths":widths,"closed":true}))["structuredContent"].clone();
        assert_eq!(answer["status"], "completed", "{answer}");
        ids.push(answer["output"]["uid"].clone());
    }
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let before = std::fs::read(&path).unwrap();
    let plan = call(
        &mut server,
        "cad.blocks.find",
        json!({"drawing":drawing,"source":[ids[0]],"op":"plan"}),
    )["structuredContent"]
        .clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    assert_eq!(plan["output"]["matches"].as_array().unwrap().len(), 2);
    assert_eq!(plan["output"]["matches"][1]["members"], json!([ids[1]]));
    let answer = call(
        &mut server,
        "cad.blocks.find",
        json!({"drawing":drawing,"source":[ids[0]]}),
    )["structuredContent"]
        .clone();
    assert_eq!(answer["output"], plan["output"]);
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn default_visibility_and_nested_static_export_share_the_mcp_command_path() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-nested-static-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("doors.kcad");
    std::fs::write(
        &path,
        include_bytes!("../../../../../../fixtures/kcad/v2/dynamic-blocks.kcad"),
    )
    .unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let item=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"][0].clone();
    let uid = item["uid"].clone();
    let source = item["entity"]["block"].clone();
    let raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/kcad/v2/dynamic-blocks.json"
    ))
    .unwrap();
    let mut dynamic = raw["blocks"][0]["dynamic"].clone();
    dynamic["parameters"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p["kind"] == "visibility")
        .unwrap()["states"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let edit = call(
        &mut server,
        "cad.blocks.edit",
        json!({"drawing":drawing,"operation":"dynamic","block":source,"dynamic":dynamic}),
    );
    assert_eq!(edit["structuredContent"]["status"], "completed", "{edit}");
    let proxy = call(
        &mut server,
        "cad.blocks.proxy",
        json!({"drawing":drawing,"uids":[uid]}),
    );
    assert_eq!(
        proxy["structuredContent"]["output"]["inserts"][0]["entities"]
            .as_array()
            .unwrap()
            .len(),
        3,
        "default Sade hides the swing for agents too"
    );
    let values = call(
        &mut server,
        "cad.blocks.parameters",
        json!({"drawing":drawing,"operation":"set","uids":[uid],"values":{"Genişlik":1.2}}),
    );
    assert_eq!(
        values["structuredContent"]["status"], "completed",
        "{values}"
    );
    let parent = call(
        &mut server,
        "cad.blocks.define",
        json!({"drawing":drawing,"name":"Giriş","uids":[uid],"base":{"x":0.,"y":0.},"replace":true,"layerId":"kapilar"}),
    );
    assert_eq!(
        parent["structuredContent"]["status"], "completed",
        "{parent}"
    );
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let before = std::fs::read(&path).unwrap();
    let dxf = dir.join("nested.dxf");
    let planned = call(
        &mut server,
        "file.export.dxf",
        json!({"drawing":drawing,"op":"plan","path":dxf}),
    );
    assert_eq!(
        planned["structuredContent"]["status"], "completed",
        "{planned}"
    );
    assert!(!dxf.exists());
    let notes = planned["structuredContent"]["output"]["report"]["notes"]
        .as_array()
        .unwrap();
    assert!(
        notes.iter().any(|n| n["what"] == "Dinamik blok"
            && n["severity"] == "warning"
            && n["reason"].as_str().unwrap().contains("İç içe")),
        "{notes:?}"
    );
    let exported = call(
        &mut server,
        "file.export.dxf",
        json!({"drawing":drawing,"path":dxf}),
    );
    assert_eq!(
        exported["structuredContent"]["status"], "completed",
        "{exported}"
    );
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let back =
        call(&mut server, "drawing.open", json!({"path":dxf}))["structuredContent"]["drawing"]
            .clone();
    let items = call(&mut server, "drawing.entities", json!({"drawing":back}))["structuredContent"]
        ["items"]
        .clone();
    let at_origin = items
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["entity"]["p"]["x"].as_f64() == Some(0.))
        .unwrap();
    let library = call(
        &mut server,
        "cad.blocks.edit",
        json!({"drawing":back,"operation":"export","blocks":[at_origin["entity"]["block"]]}),
    );
    assert_eq!(
        library["structuredContent"]["status"], "completed",
        "{library}"
    );
    let exported: Value = serde_json::from_str(
        library["structuredContent"]["output"]["library"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    let definitions = exported["blocks"].as_array().unwrap();
    let parent = definitions.iter().find(|b| b["name"] == "Giriş").unwrap();
    let child = definitions
        .iter()
        .find(|b| b["id"] == parent["entities"][0]["block"])
        .unwrap();
    assert!(child.get("dynamic").is_none());
    assert_eq!(child["entities"].as_array().unwrap().len(), 3);
    assert!(
        child["entities"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["kind"] == "line" && (e["b"]["y"].as_f64().unwrap() - 1.2).abs() < 1e-9)
    );
    std::fs::remove_dir_all(dir).unwrap();
}
