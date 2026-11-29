//! Blocks, arrays and their libraries through the MCP tools: searches, adoptions, replacements and guarded edits. (mcp.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

#[test]
fn linear_array_search_is_read_only_and_its_reviewed_proposal_uses_the_shared_adoption_command() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-array-find-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("source.json");
    let saved = dir.join("saved.kcad");
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/commands/v1/cad.arrays.find.json"
    ))
    .unwrap();
    std::fs::write(&path, fixture["setup"].to_string()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let records=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let seed = records
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["entity"]["id"] == 4)
        .unwrap()["uid"]
        .clone();
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    let before = std::fs::read(&saved).unwrap();
    let found = call(
        &mut server,
        "cad.arrays.find",
        json!({"drawing":drawing,"source":seed}),
    )["structuredContent"]
        .clone();
    assert_eq!(found["status"], "completed", "{found}");
    let candidate = &found["output"]["matches"][0];
    assert_eq!(candidate["present"], 6);
    assert_eq!(candidate["missing"], 2);
    assert_eq!(candidate["adoption"]["layout"]["count"], 8);
    assert!(candidate["adoption"]["items"][2].get("uid").is_none());
    assert!(candidate["adoption"]["items"][6].get("uid").is_none());
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert_eq!(std::fs::read(&saved).unwrap(), before);
    let mut proposed = candidate["adoption"].clone();
    proposed["drawing"] = drawing.clone();
    proposed["op"] = json!("plan");
    let review =
        call(&mut server, "cad.arrays.adopt", proposed.clone())["structuredContent"].clone();
    assert_eq!(review["status"], "completed", "{review}");
    proposed["op"] = json!("execute");
    proposed["expected"] = json!({"plan":review["planId"]});
    let made = call(&mut server, "cad.arrays.adopt", proposed)["structuredContent"].clone();
    assert_eq!(made["status"], "completed", "{made}");
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert_eq!(std::fs::read(&saved).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn array_search_at_large_coordinates_preserves_every_root_for_agents() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/commands/v1/cad.arrays.find.json"
    ))
    .unwrap();
    for (index, case) in fixture["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["name"].as_str().unwrap().starts_with("büyük koordinatta"))
        .enumerate()
    {
        let dir = std::env::temp_dir().join(format!(
            "kentos-mcp-precise-array-{}-{index}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("source.json");
        let saved = dir.join("saved.kcad");
        std::fs::write(&path, case["setup"].to_string()).unwrap();
        let mut server = Server::new();
        let drawing = call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]
            ["drawing"]
            .clone();
        let records =
            call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]
                ["items"]
                .clone();
        let mut input = case["steps"][0]["input"].clone();
        let source: u64 = input["source"]
            .as_str()
            .unwrap()
            .strip_prefix("$uidOf:")
            .unwrap()
            .parse()
            .unwrap();
        input["source"] = records
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["entity"]["id"] == source)
            .unwrap()["uid"]
            .clone();
        input["drawing"] = drawing.clone();
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":saved}),
        );
        let before = std::fs::read(&saved).unwrap();
        let found = call(&mut server, "cad.arrays.find", input)["structuredContent"].clone();
        assert_eq!(found["status"], "completed", "{found}");
        assert_eq!(
            found["output"]["matches"].as_array().unwrap().len(),
            1,
            "{found}"
        );
        let candidate = &found["output"]["matches"][0];
        assert_eq!(
            candidate["present"].as_u64().unwrap() as usize,
            records.as_array().unwrap().len()
        );
        assert_eq!(candidate["missing"], 0);
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":saved}),
        );
        assert_eq!(std::fs::read(&saved).unwrap(), before);
        let mut proposal = candidate["adoption"].clone();
        proposal["drawing"] = drawing.clone();
        proposal["op"] = json!("plan");
        let plan =
            call(&mut server, "cad.arrays.adopt", proposal.clone())["structuredContent"].clone();
        assert_eq!(plan["status"], "completed", "{plan}");
        proposal["op"] = json!("execute");
        proposal["expected"] = json!({"plan":plan["planId"]});
        let applied = call(&mut server, "cad.arrays.adopt", proposal)["structuredContent"].clone();
        assert_eq!(applied["status"], "completed", "{applied}");
        call(&mut server, "drawing.undo", json!({"drawing":drawing}));
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":saved}),
        );
        assert_eq!(std::fs::read(&saved).unwrap(), before);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn attribute_tag_rename_keeps_existing_values_in_mcp_plan_execute_save_and_undo() {
    let dir = std::env::temp_dir().join(format!(
        "kentos-mcp-block-attribute-identity-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("block.kcad");
    let baseline =
        include_bytes!("../../../../../../fixtures/interaction/v1/block-attribute-identity.kcad");
    std::fs::write(&path, baseline).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let block = before[0]["entity"]["block"].clone();
    let input = json!({"drawing":drawing,"operation":"attributes","block":block,"renames":{"NO":"KOD"},"attributes":[
        {"tag":"KOD","prompt":"Bileşen kodu","value":"YENİ VARSAYILAN","height":0.6,"rotation":0,"p":{"x":1,"y":0.2},"movable":true},
        {"tag":"TIP","prompt":"Bileşen tipi","value":"Standart","height":0.35,"rotation":0,"p":{"x":1,"y":-0.5}}
    ]});
    for op in ["validate", "plan"] {
        let mut p = input.clone();
        p["op"] = json!(op);
        let result = call(&mut server, "cad.blocks.edit", p);
        assert_eq!(
            result["structuredContent"]["status"], "completed",
            "{result}"
        );
        assert_eq!(
            call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]
                ["items"],
            before
        );
    }
    let written = call(&mut server, "cad.blocks.edit", input);
    assert_eq!(
        written["structuredContent"]["status"], "completed",
        "{written}"
    );
    assert_eq!(written["structuredContent"]["output"]["sync"]["inserts"], 3);
    let after=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    for (old, new) in before
        .as_array()
        .unwrap()
        .iter()
        .zip(after.as_array().unwrap())
    {
        assert_eq!(new["entity"]["attrs"]["KOD"], old["entity"]["attrs"]["NO"]);
        assert!(new["entity"]["attrs"].get("NO").is_none());
        assert_eq!(new["entity"]["attrs"]["TIP"], old["entity"]["attrs"]["TIP"]);
        assert_eq!(new["uid"], old["uid"]);
    }
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let saved = std::fs::read(&path).unwrap();
    assert_ne!(saved, baseline);
    let reopened =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":reopened}))["structuredContent"]["items"],
        after
    );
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
fn component_export_plan_discloses_static_and_association_loss_without_writing() {
    let dir = std::env::temp_dir().join(format!(
        "kentos-mcp-component-export-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("component.kcad");
    let baseline =
        include_bytes!("../../../../../../fixtures/interaction/v1/block-parametric-component.kcad");
    std::fs::write(&source, baseline).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":source}))["structuredContent"]["drawing"]
            .clone();
    let path = dir.join("component.dxf");
    let planned = call(
        &mut server,
        "file.export.dxf",
        json!({"drawing":drawing,"path":path,"op":"plan"}),
    )["structuredContent"]
        .clone();
    assert_eq!(planned["status"], "completed", "{planned}");
    assert!(!path.exists());
    let notes = planned["output"]["report"]["notes"].as_array().unwrap();
    for kind in ["Dinamik blok", "Ölçü bağı"] {
        assert!(
            notes
                .iter()
                .any(|n| n["what"] == kind && n["severity"] == "warning"),
            "{notes:?}"
        );
    }
    let association = notes.iter().find(|n| n["what"] == "Ölçü bağı").unwrap();
    assert!(
        association["reason"]
            .as_str()
            .unwrap()
            .contains("kendiliğinden izlemez")
    );
    let written = call(
        &mut server,
        "file.export.dxf",
        json!({"drawing":drawing,"path":path}),
    )["structuredContent"]
        .clone();
    assert_eq!(written["status"], "completed", "{written}");
    assert_eq!(written["output"]["report"], planned["output"]["report"]);
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":source}),
    );
    assert_eq!(std::fs::read(&source).unwrap(), baseline);
    let back =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let records = call(&mut server, "drawing.entities", json!({"drawing":back}))["structuredContent"]["items"].clone();
    let dimension = records
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["entity"]["kind"] == "dimension")
        .unwrap();
    assert!(dimension["entity"]["refs"].is_null());
    let measured = call(&mut server, "cad.dimensions.query", json!({"drawing":back}))["structuredContent"]["output"]["dimensions"][0]["measured"].as_f64().unwrap();
    assert!((measured - 1.1).abs() < 1e-9);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn repeat_recognition_is_read_only_and_exposes_ordered_member_identity_maps_to_agents() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-repeat-query-{}", std::process::id()));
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
    let mut uids = Vec::new();
    for x in [0.0, 10.0] {
        let line = call(
            &mut server,
            "cad.line.create",
            json!({"drawing":drawing,"layerId":layer,"a":{"x":x,"y":0.0},"b":{"x":x+2.0,"y":0.0}}),
        )["structuredContent"]
            .clone();
        assert_eq!(line["status"], "completed", "{line}");
        uids.push(line["output"]["uid"].clone());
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
        json!({"drawing":drawing,"source":[uids[0]],"op":"plan"}),
    )["structuredContent"]
        .clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    let groups = plan["output"]["matches"].as_array().unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[1]["members"], json!([uids[1]]));
    assert_eq!(groups[1]["at"]["x"], 10.0);
    let executed = call(
        &mut server,
        "cad.blocks.find",
        json!({"drawing":drawing,"source":[uids[0]]}),
    )["structuredContent"]
        .clone();
    assert_eq!(executed["status"], "completed", "{executed}");
    assert_eq!(executed["output"], plan["output"]);
    let empty = call(
        &mut server,
        "cad.blocks.find",
        json!({"drawing":drawing,"source":[uids[0]],"uids":[]}),
    )["structuredContent"]
        .clone();
    assert_eq!(empty["output"]["matches"], json!([]));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_block_definition_review_is_read_only_and_its_plan_guards_the_same_write() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-block-review-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("door.kcad");
    let baseline = include_bytes!("../../../../../../fixtures/kcad/v2/dynamic-blocks.kcad");
    std::fs::write(&path, baseline).unwrap();
    let raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/kcad/v2/dynamic-blocks.json"
    ))
    .unwrap();
    let block = raw["blocks"][0]["id"].clone();
    let mut pieces = raw["blocks"][0]["entities"].as_array().unwrap().clone();
    pieces.push(json!({"kind":"line","id":5,"layerId":"","attrs":{},
        "a":{"x":0.06,"y":0.45},"b":{"x":0.3,"y":0.45}}));
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let before=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let mut input =
        json!({"drawing":drawing,"operation":"update","block":block,"entities":pieces,"op":"plan"});
    let planned = call(&mut server, "cad.blocks.edit", input.clone());
    let plan = &planned["structuredContent"];
    assert_eq!(plan["status"], "completed", "{planned}");
    assert_eq!(plan["summary"]["blocks"]["changed"], json!([block]));
    assert_eq!(plan["summary"]["counts"]["changed"], 0);
    assert!(plan["planId"].as_str().is_some_and(|s| !s.is_empty()));
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"],
        before
    );
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), baseline);
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let written = call(&mut server, "cad.blocks.edit", input);
    assert_eq!(
        written["structuredContent"]["status"], "completed",
        "{written}"
    );
    assert_eq!(
        written["structuredContent"]["summary"]["counts"],
        plan["summary"]["counts"]
    );
    assert_eq!(
        plan["output"]["changed"][0]["entities"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    assert_eq!(
        written["structuredContent"]["output"]["changed"],
        json!([block])
    );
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
fn a_named_block_parameter_reset_keeps_unrelated_visibility_in_mcp() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-block-reset-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("door.kcad");
    std::fs::write(
        &path,
        include_bytes!("../../../../../../fixtures/kcad/v2/dynamic-blocks.kcad"),
    )
    .unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let uid = call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"][0]["uid"].clone();
    let set = call(
        &mut server,
        "cad.blocks.parameters",
        json!({
            "drawing":drawing,"operation":"set","uids":[uid],
            "values":{"Genişlik":1.05,"Görünüş":"Sade"}
        }),
    );
    assert_eq!(set["structuredContent"]["status"], "completed", "{set}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let before = std::fs::read(&path).unwrap();
    for name in ["Genişlik", "Tip"] {
        let mut input =
            json!({"drawing":drawing,"operation":"reset","uids":[uid],"names":[name],"op":"plan"});
        let planned = call(&mut server, "cad.blocks.parameters", input.clone());
        assert_eq!(
            planned["structuredContent"]["status"], "completed",
            "{planned}"
        );
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":path}),
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
        input["op"] = json!("execute");
        input["expected"] = json!({"plan":planned["structuredContent"]["planId"]});
        let written = call(&mut server, "cad.blocks.parameters", input);
        assert_eq!(
            written["structuredContent"]["status"], "completed",
            "{written}"
        );
        let values = &written["structuredContent"]["output"]["inserts"][0]["values"];
        assert_eq!(values["Genişlik"], 0.9);
        assert_eq!(values["Görünüş"], "Sade");
        call(&mut server, "drawing.undo", json!({"drawing":drawing}));
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":path}),
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn block_replacement_refuses_incompatible_values_and_preserves_compatible_overrides_in_mcp() {
    let dir = std::env::temp_dir().join(format!(
        "kentos-mcp-block-replace-parameters-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("door.kcad");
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
    let uid = &item["uid"];
    let source = &item["entity"]["block"];
    let compatible = call(
        &mut server,
        "cad.blocks.edit",
        json!({"drawing":drawing,"operation":"duplicate","block":source,"name":"Yeni kapı"}),
    )["structuredContent"]["output"]["added"][0]
        .clone();
    let plain = call(
        &mut server,
        "cad.blocks.edit",
        json!({"drawing":drawing,"operation":"duplicate","block":source,"name":"Düz kapı"}),
    )["structuredContent"]["output"]["added"][0]
        .clone();
    let cleared = call(
        &mut server,
        "cad.blocks.edit",
        json!({"drawing":drawing,"operation":"dynamic","block":plain,"dynamic":null}),
    );
    assert_eq!(
        cleared["structuredContent"]["status"], "completed",
        "{cleared}"
    );
    let set = call(
        &mut server,
        "cad.blocks.parameters",
        json!({"drawing":drawing,"operation":"set","uids":[uid],"values":{"Genişlik":1.05,"Görünüş":"Sade"}}),
    );
    assert_eq!(set["structuredContent"]["status"], "completed", "{set}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let before = std::fs::read(&path).unwrap();
    for op in ["validate", "plan", "execute"] {
        let refused = call(
            &mut server,
            "cad.blocks.replace",
            json!({"drawing":drawing,"from":source,"to":plain,"uids":[uid],"op":op}),
        );
        assert_eq!(
            refused["structuredContent"]["status"], "failed",
            "{refused}"
        );
        assert_eq!(
            refused["structuredContent"]["error"]["code"],
            "invalid_parameter_value"
        );
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":path}),
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
    let mut input =
        json!({"drawing":drawing,"from":source,"to":compatible,"uids":[uid],"op":"plan"});
    let planned = call(&mut server, "cad.blocks.replace", input.clone());
    assert_eq!(
        planned["structuredContent"]["status"], "completed",
        "{planned}"
    );
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":planned["structuredContent"]["planId"]});
    let written = call(&mut server, "cad.blocks.replace", input);
    assert_eq!(
        written["structuredContent"]["status"], "completed",
        "{written}"
    );
    let item = call(
        &mut server,
        "drawing.entity",
        json!({"drawing":drawing,"uid":uid}),
    )["structuredContent"]
        .clone();
    assert_eq!(item["entity"]["block"], compatible, "{item}");
    assert_eq!(item["entity"]["parameters"]["Genişlik"], 1.05);
    assert_eq!(item["entity"]["parameters"]["Görünüş"], "Sade");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let saved = std::fs::read(&path).unwrap();
    let reopened =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let read = call(
        &mut server,
        "drawing.entity",
        json!({"drawing":reopened,"uid":uid}),
    )["structuredContent"]
        .clone();
    assert_eq!(read, item);
    assert_ne!(saved, before);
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
fn a_closed_path_array_has_the_same_four_sides_in_agent_preview_execute_and_closure_edits() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-closed-array-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("source.kcad");
    let saved = dir.join("saved.kcad");
    let mut raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/commands/v1/cad.blocks.find.json"
    ))
    .unwrap();
    raw["setup"]["entities"] = json!([
        {"kind":"circle","id":1,"layerId":"a","attrs":{},"c":{"x":0.,"y":0.},"r":0.12},
        {"kind":"polyline","id":2,"layerId":"a","attrs":{},"closed":true,
         "pts":[{"x":0.,"y":0.},{"x":4.,"y":0.},{"x":4.,"y":4.},{"x":0.,"y":4.}]}
    ]);
    raw["setup"]["settings"]["drawingUnit"] = json!("mm");
    std::fs::write(&source, serde_json::to_vec(&raw["setup"]).unwrap()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":source}))["structuredContent"]["drawing"]
            .clone();
    let rows = call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let circle = rows[0]["uid"].clone();
    let path = rows[1]["uid"].clone();
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    let before = std::fs::read(&saved).unwrap();
    let expected = [
        (0., 0.),
        (2., 0.),
        (4., 0.),
        (4., 2.),
        (4., 4.),
        (2., 4.),
        (0., 4.),
        (0., 2.),
    ];
    let mut input = json!({"drawing":drawing,"uids":[circle],"layout":{"kind":"path","path":path,"count":8,"align":false},"associative":true,"op":"plan"});
    let plan = call(&mut server, "cad.entities.array", input.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    let preview: Vec<_> = plan["output"]["entities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e["c"]["x"].as_f64().unwrap(), e["c"]["y"].as_f64().unwrap()))
        .collect();
    assert_eq!(preview, expected[1..]);
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert_eq!(std::fs::read(&saved).unwrap(), before);
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let made = call(&mut server, "cad.entities.array", input)["structuredContent"].clone();
    assert_eq!(made["status"], "completed", "{made}");
    let ids = made["output"]["created"].as_array().unwrap().clone();
    let positions = |server: &mut Server| {
        let rows = call(server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"].clone();
        ids.iter()
            .map(|uid| {
                let e = &rows
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|r| r["uid"] == *uid)
                    .unwrap()["entity"];
                assert_eq!(e["kind"], "insert");
                (e["p"]["x"].as_f64().unwrap(), e["p"]["y"].as_f64().unwrap())
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(positions(&mut server), expected);
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    let after = std::fs::read(&saved).unwrap();
    for kind in ["open", "close"] {
        let changed = call(
            &mut server,
            "cad.curves.edit",
            json!({"drawing":drawing,"uid":path,"edit":{"kind":kind}}),
        )["structuredContent"]
            .clone();
        assert_eq!(changed["status"], "completed", "{changed}");
    }
    assert_eq!(
        positions(&mut server),
        expected,
        "all eight UUIDs stay addressable"
    );
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert_eq!(std::fs::read(&saved).unwrap(), after);
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert_eq!(std::fs::read(&saved).unwrap(), before);
    call(&mut server, "drawing.redo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert_eq!(std::fs::read(&saved).unwrap(), after);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn polar_array_patterns_use_the_same_guarded_adoption_and_keep_unmatched_roots() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/commands/v1/cad.arrays.find.json"
    ))
    .unwrap();
    let cases = fixture["cases"].as_array().unwrap().iter().filter(|c| {
        let name = c["name"].as_str().unwrap();
        name.starts_with("kutupsal: iki eksik") || name.starts_with("kutupsal: iç kaynak")
    });
    for (index, case) in cases.enumerate() {
        let dir = std::env::temp_dir().join(format!(
            "kentos-mcp-polar-array-{}-{index}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("source.json");
        let saved = dir.join("saved.kcad");
        std::fs::write(&path, case["setup"].to_string()).unwrap();
        let mut server = Server::new();
        let drawing = call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]
            ["drawing"]
            .clone();
        let records =
            call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]
                ["items"]
                .clone();
        let mut input = case["steps"][0]["input"].clone();
        let source: u64 = input["source"]
            .as_str()
            .unwrap()
            .strip_prefix("$uidOf:")
            .unwrap()
            .parse()
            .unwrap();
        input["source"] = records
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["entity"]["id"] == source)
            .unwrap()["uid"]
            .clone();
        input["drawing"] = drawing.clone();
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":saved}),
        );
        let before = std::fs::read(&saved).unwrap();
        let found = call(&mut server, "cad.arrays.find", input)["structuredContent"].clone();
        assert_eq!(found["status"], "completed", "{found}");
        assert_eq!(found["output"]["matches"].as_array().unwrap().len(), 1);
        let candidate = &found["output"]["matches"][0];
        assert_eq!(
            (candidate["present"].as_u64(), candidate["missing"].as_u64()),
            (Some(6), Some(2))
        );
        assert_eq!(candidate["adoption"]["layout"]["kind"], "polar");
        assert_eq!(candidate["adoption"]["layout"]["fill"], 360.);
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":saved}),
        );
        assert_eq!(std::fs::read(&saved).unwrap(), before);
        let mut proposal = candidate["adoption"].clone();
        proposal["drawing"] = drawing.clone();
        proposal["op"] = json!("plan");
        let plan =
            call(&mut server, "cad.arrays.adopt", proposal.clone())["structuredContent"].clone();
        assert_eq!(plan["status"], "completed", "{plan}");
        proposal["op"] = json!("execute");
        proposal["expected"] = json!({"plan":plan["planId"]});
        let applied = call(&mut server, "cad.arrays.adopt", proposal)["structuredContent"].clone();
        assert_eq!(applied["status"], "completed", "{applied}");
        let after =
            call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]
                ["items"]
                .clone();
        assert_eq!(
            after, records,
            "Every original root, including the unmatched one, must remain."
        );
        call(&mut server, "drawing.undo", json!({"drawing":drawing}));
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":saved}),
        );
        assert_eq!(std::fs::read(&saved).unwrap(), before);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn path_array_patterns_preserve_the_guide_unmatched_roots_and_guarded_undo() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/commands/v1/cad.arrays.find.json"
    ))
    .unwrap();
    let cases = fixture["cases"].as_array().unwrap().iter().filter(|c| {
        let name = c["name"].as_str().unwrap();
        name.starts_with("yol: köşeli")
            || name.starts_with("yol: köşede")
            || name.starts_with("yol: analitik")
    });
    for (index, case) in cases.enumerate() {
        let dir = std::env::temp_dir().join(format!(
            "kentos-mcp-path-array-{}-{index}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("source.json");
        let saved = dir.join("saved.kcad");
        std::fs::write(&path, case["setup"].to_string()).unwrap();
        let mut server = Server::new();
        let drawing = call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]
            ["drawing"]
            .clone();
        let records =
            call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]
                ["items"]
                .clone();
        let mut input = case["steps"][0]["input"].clone();
        let source: u64 = input["source"]
            .as_str()
            .unwrap()
            .strip_prefix("$uidOf:")
            .unwrap()
            .parse()
            .unwrap();
        input["source"] = records
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["entity"]["id"] == source)
            .unwrap()["uid"]
            .clone();
        let guide: u64 = input["path"]
            .as_str()
            .unwrap()
            .strip_prefix("$uidOf:")
            .unwrap()
            .parse()
            .unwrap();
        input["path"] = records
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["entity"]["id"] == guide)
            .unwrap()["uid"]
            .clone();
        input["drawing"] = drawing.clone();
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":saved}),
        );
        let before = std::fs::read(&saved).unwrap();
        let found = call(&mut server, "cad.arrays.find", input)["structuredContent"].clone();
        assert_eq!(found["status"], "completed", "{found}");
        assert_eq!(found["output"]["matches"].as_array().unwrap().len(), 1);
        let candidate = &found["output"]["matches"][0];
        assert_eq!(
            (candidate["present"].as_u64(), candidate["missing"].as_u64()),
            (Some(6), Some(2))
        );
        assert_eq!(candidate["adoption"]["layout"]["kind"], "path");
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":saved}),
        );
        assert_eq!(std::fs::read(&saved).unwrap(), before);
        let mut proposal = candidate["adoption"].clone();
        proposal["drawing"] = drawing.clone();
        proposal["op"] = json!("plan");
        let plan =
            call(&mut server, "cad.arrays.adopt", proposal.clone())["structuredContent"].clone();
        assert_eq!(plan["status"], "completed", "{plan}");
        proposal["op"] = json!("execute");
        proposal["expected"] = json!({"plan":plan["planId"]});
        let applied = call(&mut server, "cad.arrays.adopt", proposal)["structuredContent"].clone();
        assert_eq!(applied["status"], "completed", "{applied}");
        let after =
            call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]
                ["items"]
                .clone();
        assert_eq!(
            after, records,
            "Every original root, including the unmatched one, must remain."
        );
        call(&mut server, "drawing.undo", json!({"drawing":drawing}));
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":saved}),
        );
        assert_eq!(std::fs::read(&saved).unwrap(), before);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn reviewed_array_adoption_keeps_original_inserts_dimensions_two_gaps_and_guarded_undo() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-adopt-array-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("source.json");
    let saved = dir.join("saved.kcad");
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/commands/v1/cad.arrays.adopt.json"
    ))
    .unwrap();
    std::fs::write(&path, fixture["setup"].to_string()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let records = call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let roots: std::collections::HashMap<_, _> = records
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["entity"]["id"].as_u64().unwrap(), r["uid"].clone()))
        .collect();
    let measure = json!({"kind":"aligned",
        "a":{"kind":"place","uid":roots[&4],"path":[0],"place":{"kind":"start"}},
        "b":{"kind":"place","uid":roots[&5],"path":[0],"place":{"kind":"start"}}});
    let dimension = call(
        &mut server,
        "cad.dimensions.create",
        json!({"drawing":drawing,"measure":measure,
        "at":{"x":7.,"y":1.},"layerId":"a","height":0.18}),
    )["structuredContent"]
        .clone();
    assert_eq!(dimension["status"], "completed", "{dimension}");
    let dimension = dimension["output"]["created"][0].clone();
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    let before = std::fs::read(&saved).unwrap();
    let items: Vec<_> = (0..8)
        .map(|k| match k {
            2 | 6 => json!({}),
            1 => json!({"uid":roots[&(k+1)],"kept":true}),
            _ => json!({"uid":roots[&(k+1)]}),
        })
        .collect();
    let mut input = json!({"drawing":drawing,"source":roots[&1],"layout":{"kind":"line","count":8,"dx":2.,"dy":0.,"fit":false},"items":items,"op":"plan"});
    let plan = call(&mut server, "cad.arrays.adopt", input.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    assert_eq!(plan["output"]["missing"], 2);
    assert_eq!(plan["output"]["kept"], 1);
    assert_eq!(
        plan["summary"]["sources"]["objects"]
            .as_object()
            .unwrap()
            .len(),
        6
    );
    assert_eq!(
        plan["summary"]["undo"]["label"],
        "Mevcut blokları diziye bağla"
    );
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert_eq!(std::fs::read(&saved).unwrap(), before);
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let made = call(&mut server, "cad.arrays.adopt", input)["structuredContent"].clone();
    assert_eq!(made["status"], "completed", "{made}");
    assert_eq!(made["output"]["retained"].as_array().unwrap().len(), 6);
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    let adopted = std::fs::read(&saved).unwrap();
    let initial = kentos_native_application::file_import_block::read_drawing(&before).unwrap();
    let after = kentos_native_application::file_import_block::read_drawing(&adopted).unwrap();
    assert_eq!(initial.entities, after.entities);
    assert_eq!(initial.uids, after.uids);
    assert_eq!(initial.blocks, after.blocks);
    assert_eq!(initial.settings, after.settings);
    assert_eq!(after.arrays.len(), 1);
    assert!(after.arrays[0].items[2].uid.is_none());
    assert!(after.arrays[0].items[6].uid.is_none());
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert_eq!(std::fs::read(&saved).unwrap(), before);
    call(&mut server, "drawing.redo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert_eq!(std::fs::read(&saved).unwrap(), adopted);
    let edited = call(
        &mut server,
        "cad.arrays.edit",
        json!({"drawing":drawing,"array":made["output"]["array"],
        "edit":{"kind":"layout","layout":{"kind":"line","count":10,"dx":3.,"dy":0.,"fit":false}}}),
    )["structuredContent"]
        .clone();
    assert_eq!(edited["status"], "completed", "{edited}");
    let records=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let dim = records
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["uid"] == dimension)
        .unwrap();
    assert_eq!(dim["entity"]["a"]["x"], 9.);
    assert_eq!(dim["entity"]["b"]["x"], 12.);
    assert_eq!(dim["entity"]["refs"]["a"]["uid"], roots[&4]);
    assert_eq!(dim["entity"]["refs"]["a"]["path"], json!([0]));
    assert!(dim["entity"]["refs"]["a"]["broken"].is_null());
    // Moving every root preserves the relative pattern but invalidates its old absolute review.
    let second =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let mut guarded = json!({"drawing":second,"source":roots[&1],"layout":{"kind":"line","count":8,"dx":2.,"dy":0.,"fit":false},"items":items,"op":"plan"});
    let first = call(&mut server, "cad.arrays.adopt", guarded.clone())["structuredContent"].clone();
    assert_eq!(first["status"], "completed", "{first}");
    let selected: Vec<_> = [1, 2, 4, 5, 6, 8]
        .into_iter()
        .map(|k| roots[&k].clone())
        .collect();
    let moved = call(
        &mut server,
        "cad.entities.transform",
        json!({"drawing":second,"uids":selected,
        "transform":{"kind":"move","dx":1.,"dy":1.}}),
    )["structuredContent"]
        .clone();
    assert_eq!(moved["status"], "completed", "{moved}");
    let current =
        call(&mut server, "cad.arrays.adopt", guarded.clone())["structuredContent"].clone();
    assert_eq!(current["status"], "completed", "{current}");
    assert_ne!(first["planId"], current["planId"]);
    let guarded_file = dir.join("guarded.kcad");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":second,"path":guarded_file}),
    );
    let unchanged = std::fs::read(&guarded_file).unwrap();
    guarded["op"] = json!("execute");
    guarded["expected"] = json!({"plan":first["planId"]});
    let stale = call(&mut server, "cad.arrays.adopt", guarded)["structuredContent"].clone();
    assert_eq!(stale["status"], "conflict", "{stale}");
    assert_eq!(stale["error"]["code"], "plan_changed");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":second,"path":guarded_file}),
    );
    assert_eq!(std::fs::read(&guarded_file).unwrap(), unchanged);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn explicit_nested_attribute_scope_is_guarded_and_preserves_every_reference() {
    let dir = std::env::temp_dir().join(format!(
        "kentos-mcp-nested-tag-scope-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("component.kcad");
    let baseline =
        include_bytes!("../../../../../../fixtures/interaction/v1/block-parametric-component.kcad");
    std::fs::write(&path, baseline).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let input = json!({"drawing":drawing,"operation":"attributes","block":"0192f5a1-2900-7000-8000-0000000000c1","renameNested":true,"renames":{"NO":"ODA"},"attributes":[{"tag":"ODA","prompt":"Kapı kodu","value":"K-?","height":0.1,"rotation":0,"p":{"x":0.2,"y":-0.25},"movable":true}]});
    let mut planned = input.clone();
    planned["op"] = json!("plan");
    let plan = call(&mut server, "cad.blocks.edit", planned)["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    assert_eq!(plan["output"]["changed"].as_array().unwrap().len(), 2);
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), baseline);
    let mut guarded = input;
    guarded["expected"] = json!({"plan":plan["planId"]});
    let written = call(&mut server, "cad.blocks.edit", guarded)["structuredContent"].clone();
    assert_eq!(written["status"], "completed", "{written}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let saved = std::fs::read(&path).unwrap();
    let items=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    assert_eq!(items[0]["entity"]["attrs"]["ODA"], "K-1");
    assert_eq!(items[1]["entity"]["attrs"]["ODA"], "K-2");
    let library = call(
        &mut server,
        "cad.blocks.edit",
        json!({"drawing":drawing,"operation":"export"}),
    )["structuredContent"]["output"]["library"]
        .clone();
    let library: Value = serde_json::from_str(library.as_str().unwrap()).unwrap();
    assert_eq!(library["blocks"][1]["entities"][0]["attrs"]["ODA"], "İÇ-1");
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), baseline);
    call(&mut server, "drawing.redo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), saved);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn chosen_repeat_conversion_preserves_dimension_identity_and_a_guarded_single_undo_for_agents() {
    let dir =
        std::env::temp_dir().join(format!("kentos-mcp-repeat-convert-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("source.kcad");
    let after = dir.join("after.kcad");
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
    for (a, b) in [(0., 2.), (12., 10.)] {
        let line = call(
            &mut server,
            "cad.line.create",
            json!({"drawing":drawing,"layerId":layer,"a":{"x":a,"y":0.},"b":{"x":b,"y":0.}}),
        )["structuredContent"]
            .clone();
        assert_eq!(line["status"], "completed", "{line}");
        ids.push(line["output"]["uid"].clone());
    }
    let dim=call(&mut server,"cad.entities.create",json!({"drawing":drawing,"layerId":layer,"objects":[{"geometry":{"kind":"dimension","a":{"x":12.,"y":0.},"b":{"x":15.,"y":1.},"offset":1.,"height":0.1}}]}))["structuredContent"].clone();
    assert_eq!(dim["status"], "completed", "{dim}");
    let dim = dim["output"]["created"][0].clone();
    let bound=call(&mut server,"cad.dimensions.reassociate",json!({"drawing":drawing,"uid":dim,"points":[{"point":"a","to":{"uid":ids[1],"place":{"kind":"start"}}}]}))["structuredContent"].clone();
    assert_eq!(bound["status"], "completed", "{bound}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":source}),
    );
    let before = std::fs::read(&source).unwrap();
    let mut input = json!({"drawing":drawing,"name":"Tekrar","source":[ids[0]],"groups":[[ids[0]],[ids[1]]],"rotations":false,"op":"plan"});
    let plan = call(&mut server, "cad.blocks.convert", input.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    assert_eq!(plan["output"]["mapping"].as_array().unwrap().len(), 2);
    assert_eq!(plan["output"]["dimensions"][0]["after"]["path"], json!([0]));
    assert_eq!(
        plan["output"]["dimensions"][0]["after"]["place"]["kind"],
        "end"
    );
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":source}),
    );
    assert_eq!(std::fs::read(&source).unwrap(), before);
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let written = call(&mut server, "cad.blocks.convert", input)["structuredContent"].clone();
    assert_eq!(written["status"], "completed", "{written}");
    assert_eq!(written["output"]["mapping"], plan["output"]["mapping"]);
    let records=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    for uid in &ids {
        assert!(
            records
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["uid"] == *uid && r["entity"]["kind"] == "insert")
        );
    }
    let d = records
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["uid"] == dim)
        .unwrap();
    assert!(d["entity"]["refs"]["a"]["broken"].is_null());
    assert_eq!(d["entity"]["a"]["x"], 12.);
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":after}),
    );
    let converted = std::fs::read(&after).unwrap();
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":source}),
    );
    assert_eq!(std::fs::read(&source).unwrap(), before);
    call(&mut server, "drawing.redo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":after}),
    );
    assert_eq!(std::fs::read(&after).unwrap(), converted);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn agents_keep_each_text_value_through_explicit_attribute_maps_guarded_conversion_and_undo() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-text-values-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("source.kcad");
    let saved = dir.join("saved.kcad");
    let mut raw: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/commands/v1/cad.blocks.find.json"
    ))
    .unwrap();
    raw["setup"]["entities"] = json!([
        {"kind":"line","id":1,"layerId":"a","attrs":{},"a":{"x":0.,"y":0.},"b":{"x":2.,"y":0.}},
        {"kind":"text","id":2,"layerId":"a","attrs":{},"p":{"x":0.5,"y":0.2},"text":"A01","height":0.2,"rotation":0.},
        {"kind":"line","id":3,"layerId":"a","attrs":{},"a":{"x":10.,"y":0.},"b":{"x":12.,"y":0.}},
        {"kind":"text","id":4,"layerId":"a","attrs":{},"p":{"x":10.5,"y":0.2},"text":"A02","height":0.2,"rotation":0.}]);
    std::fs::write(&source, serde_json::to_vec(&raw["setup"]).unwrap()).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":source}))["structuredContent"]["drawing"]
            .clone();
    let rows=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let ids: Vec<_> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["uid"].clone())
        .collect();
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    let before = std::fs::read(&saved).unwrap();
    let found = call(
        &mut server,
        "cad.blocks.find",
        json!({"drawing":drawing,"source":[ids[0],ids[1]],"textVariants":true}),
    )["structuredContent"]
        .clone();
    assert_eq!(found["status"], "completed", "{found}");
    assert_eq!(found["output"]["matches"].as_array().unwrap().len(), 2);
    assert_eq!(found["warnings"][0]["path"], "textVariants");
    let mut args = json!({"drawing":drawing,"name":"Numaralı","source":[ids[0],ids[1]],"groups":[[ids[0],ids[1]],[ids[2],ids[3]]],"textToAttributes":true,"op":"plan"});
    let plan = call(&mut server, "cad.blocks.convert", args.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    let maps = plan["output"]["mapping"].as_array().unwrap();
    assert_eq!(
        maps.iter()
            .filter(|m| m["attribute"] == "TEXT_1" && m["path"] == json!([]))
            .count(),
        2
    );
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert_eq!(std::fs::read(&saved).unwrap(), before);
    args["op"] = json!("execute");
    args["expected"] = json!({"plan":plan["planId"]});
    let done = call(&mut server, "cad.blocks.convert", args)["structuredContent"].clone();
    assert_eq!(done["status"], "completed", "{done}");
    let rows=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    assert_eq!(rows.as_array().unwrap().len(), 2);
    assert_eq!(rows[0]["entity"]["attrs"]["TEXT_1"], "A01");
    assert_eq!(rows[1]["entity"]["attrs"]["TEXT_1"], "A02");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    let after = std::fs::read(&saved).unwrap();
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert_eq!(std::fs::read(&saved).unwrap(), before);
    call(&mut server, "drawing.redo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":saved}),
    );
    assert_eq!(std::fs::read(&saved).unwrap(), after);
    std::fs::remove_dir_all(dir).unwrap();
}
