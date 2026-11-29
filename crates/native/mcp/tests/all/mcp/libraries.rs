//! Block libraries, publication and guarded block edits through the MCP tools (mcp.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

#[test]
fn library_replacement_refuses_invalid_scene_values_before_writing_through_mcp() {
    let dir =
        std::env::temp_dir().join(format!("kentos-mcp-library-safety-{}", std::process::id()));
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
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let before = std::fs::read(&path).unwrap();
    let entities =
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]
            .clone();
    let exported = call(
        &mut server,
        "cad.blocks.edit",
        json!({"drawing":drawing,"operation":"export"}),
    );
    let mut library: Value = serde_json::from_str(
        exported["structuredContent"]["output"]["library"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    let valid = library.clone();
    library["blocks"][0]
        .as_object_mut()
        .unwrap()
        .remove("dynamic");
    for op in ["validate", "plan", "execute"] {
        let answer = call(
            &mut server,
            "cad.blocks.edit",
            json!({"drawing":drawing,"operation":"import","replace":true,"library":library.to_string(),"op":op}),
        );
        assert_eq!(answer["structuredContent"]["status"], "failed", "{answer}");
        assert_eq!(
            answer["structuredContent"]["error"]["code"],
            "invalid_parameter_value"
        );
        assert_eq!(answer["structuredContent"]["error"]["path"], "library");
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":path}),
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(
            call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"],
            entities
        );
    }
    let plain_path = dir.join("plain.kcad");
    std::fs::write(&plain_path, &before).unwrap();
    let plain_drawing = call(&mut server, "drawing.open", json!({"path":plain_path}))["structuredContent"]["drawing"].clone();
    let plain = call(
        &mut server,
        "cad.blocks.edit",
        json!({
            "drawing":plain_drawing,"operation":"dynamic","block":valid["blocks"][0]["id"],"dynamic":null
        }),
    );
    assert_eq!(plain["structuredContent"]["status"], "completed", "{plain}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":plain_drawing,"path":plain_path}),
    );
    for op in ["validate", "plan", "execute"] {
        let answer = call(
            &mut server,
            "file.import.block",
            json!({
                "drawing":drawing,"path":plain_path,"mode":"blocks","replace":true,"op":op
            }),
        );
        assert_eq!(answer["structuredContent"]["status"], "failed", "{answer}");
        assert_eq!(
            answer["structuredContent"]["error"]["code"],
            "block_refused"
        );
        assert_eq!(answer["structuredContent"]["error"]["path"], "path");
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":path}),
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
    let mut compatible = valid;
    compatible["blocks"][0]["entities"].as_array_mut().unwrap().push(json!({"kind":"line","id":5,"layerId":"","attrs":{},"a":{"x":0.06,"y":0.45},"b":{"x":0.3,"y":0.45}}));
    let mut input = json!({"drawing":drawing,"operation":"import","replace":true,"library":compatible.to_string(),"op":"plan"});
    let plan = call(&mut server, "cad.blocks.edit", input.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let answer = call(&mut server, "cad.blocks.edit", input);
    assert_eq!(
        answer["structuredContent"]["status"], "completed",
        "{answer}"
    );
    assert_eq!(
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"],
        entities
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
fn coordinated_nested_library_updates_plan_execute_and_undo_through_mcp() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-library-batch-{}", std::process::id()));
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
    let entities =
        call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]
            .clone();
    let exported = call(
        &mut server,
        "cad.blocks.edit",
        json!({"drawing":drawing,"operation":"export"}),
    );
    let mut library: Value = serde_json::from_str(
        exported["structuredContent"]["output"]["library"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    let mut child = library["blocks"][0].clone();
    child["id"] = json!("22222222-3333-4444-8555-666666666666");
    child["name"] = json!("Yeni çocuk");
    library["blocks"][0]["entities"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "kind":"insert","id":5,"layerId":"","attrs":{},"block":child["id"],
            "p":{"x":1.5,"y":0},"scale":1,"rotation":0,"parameters":{"Genişlik":1.0}
        }));
    library["blocks"].as_array_mut().unwrap().push(child);
    for rename in [false, true] {
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":path}),
        );
        let before = std::fs::read(&path).unwrap();
        let mut input = json!({"drawing":drawing,"operation":"import","replace":true,"library":library.to_string(),"op":"plan"});
        let plan = call(&mut server, "cad.blocks.edit", input.clone())["structuredContent"].clone();
        assert_eq!(plan["status"], "completed", "{plan}");
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":path}),
        );
        assert_eq!(std::fs::read(&path).unwrap(), before, "plan only reads");
        input["op"] = json!("execute");
        input["expected"] = json!({"plan":plan["planId"]});
        let answer = call(&mut server, "cad.blocks.edit", input);
        assert_eq!(
            answer["structuredContent"]["status"], "completed",
            "{answer}"
        );
        assert_eq!(
            call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"],
            entities
        );
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":path}),
        );
        let saved = std::fs::read(&path).unwrap();
        assert_ne!(saved, before);
        let reopened = call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]
            ["drawing"]
            .clone();
        let roundtrip = dir.join("roundtrip.kcad");
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":reopened,"path":roundtrip}),
        );
        assert_eq!(std::fs::read(roundtrip).unwrap(), saved);
        call(&mut server, "drawing.undo", json!({"drawing":drawing}));
        call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":path}),
        );
        assert_eq!(std::fs::read(&path).unwrap(), before, "one undo");
        if !rename {
            let again = call(
                &mut server,
                "cad.blocks.edit",
                json!({"drawing":drawing,"operation":"import","replace":true,"library":library.to_string()}),
            );
            assert_eq!(again["structuredContent"]["status"], "completed", "{again}");
            library["blocks"][1]["dynamic"] = serde_json::from_str(
                &library["blocks"][1]["dynamic"]
                    .to_string()
                    .replace("Genişlik", "Açıklık"),
            )
            .unwrap();
            let values = library["blocks"][0]["entities"][4]["parameters"]
                .as_object_mut()
                .unwrap();
            let width = values.remove("Genişlik").unwrap();
            values.insert("Açıklık".into(), width);
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn library_formula_refresh_uses_guarded_mcp_plan_and_refuses_a_bad_instance() {
    let dir = std::env::temp_dir().join(format!(
        "kentos-mcp-library-formulas-{}",
        std::process::id()
    ));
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
    let exported = call(
        &mut server,
        "cad.blocks.edit",
        json!({"drawing":drawing,"operation":"export"}),
    );
    let mut library: Value = serde_json::from_str(
        exported["structuredContent"]["output"]["library"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    let mut dynamic = library["blocks"][0]["dynamic"].clone();
    dynamic["parameters"].as_array_mut().unwrap().push(json!({"kind":"linear","name":"Yarım","from":{"x":0.,"y":0.},"to":{"x":0.45,"y":0.},"rule":{"expression":"@Genişlik / 2"}}));
    let defined = call(
        &mut server,
        "cad.blocks.edit",
        json!({"drawing":drawing,"operation":"dynamic","block":library["blocks"][0]["id"],"dynamic":dynamic}),
    );
    assert_eq!(
        defined["structuredContent"]["status"], "completed",
        "{defined}"
    );
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let before = std::fs::read(&path).unwrap();
    dynamic["parameters"][4]["rule"]["expression"] = json!("@Genişlik / 3");
    library["blocks"][0]["dynamic"] = dynamic.clone();
    let mut input = json!({"drawing":drawing,"operation":"import","replace":true,"library":library.to_string(),"op":"plan"});
    let plan = call(&mut server, "cad.blocks.edit", input.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let applied = call(&mut server, "cad.blocks.edit", input);
    assert_eq!(
        applied["structuredContent"]["status"], "completed",
        "{applied}"
    );
    let items=call(&mut server,"drawing.entities",json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let uids: Vec<_> = items
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["uid"].clone())
        .collect();
    let values = call(
        &mut server,
        "cad.blocks.parameters",
        json!({"drawing":drawing,"operation":"get","uids":uids}),
    );
    for row in values["structuredContent"]["output"]["inserts"]
        .as_array()
        .unwrap()
    {
        let width = row["values"]["Genişlik"].as_f64().unwrap();
        assert!((row["values"]["Yarım"].as_f64().unwrap() - width / 3.).abs() < 1e-12);
    }
    call(&mut server, "drawing.undo", json!({"drawing":drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    dynamic["parameters"][4]["rule"]["expression"] = json!("@Genişlik / abs(@Genişlik - 1)");
    library["blocks"][0]["dynamic"] = dynamic;
    for op in ["validate", "plan", "execute"] {
        let answer = call(
            &mut server,
            "cad.blocks.edit",
            json!({"drawing":drawing,"operation":"import","replace":true,"library":library.to_string(),"op":op}),
        );
        assert_eq!(answer["structuredContent"]["status"], "failed", "{answer}");
        assert_eq!(
            answer["structuredContent"]["error"]["code"],
            "invalid_parameter_value"
        );
        assert_eq!(answer["structuredContent"]["error"]["path"], "library");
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
fn block_publication_metadata_is_a_guarded_mcp_edit_and_persists() {
    let dir = std::env::temp_dir().join(format!(
        "kentos-mcp-block-publication-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("published.kcad");
    std::fs::write(
        &path,
        include_bytes!("../../../../../../fixtures/kcad/v2/block-publication.kcad"),
    )
    .unwrap();
    let before = std::fs::read(&path).unwrap();
    let snapshot = kentos_native_application::file_import_block::read_drawing(&before).unwrap();
    let block = snapshot.blocks[0].id;
    let mut publication = serde_json::to_value(
        snapshot.blocks[0]
            .card
            .as_ref()
            .unwrap()
            .publication
            .as_ref()
            .unwrap(),
    )
    .unwrap();
    publication["release"] = json!(3);
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let mut input = json!({"drawing":drawing,"operation":"card","block":block,"publication":publication,"op":"plan"});
    let plan = call(&mut server, "cad.blocks.edit", input.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let result = call(&mut server, "cad.blocks.edit", input);
    assert_eq!(
        result["structuredContent"]["status"], "completed",
        "{result}"
    );
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let after =
        kentos_native_application::file_import_block::read_drawing(&std::fs::read(&path).unwrap())
            .unwrap();
    assert_eq!(
        after.blocks[0]
            .card
            .as_ref()
            .unwrap()
            .publication
            .as_ref()
            .unwrap()
            .release,
        3
    );
    assert_eq!(after.blocks[0].card.as_ref().unwrap().version, 7);
    assert_eq!(after.entities, snapshot.entities);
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
fn selected_publication_upgrade_is_readonly_until_guarded_apply_and_one_undo_in_mcp() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-block-upgrade-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("upgrade.kcad");
    let before = include_bytes!("../../../../../../fixtures/kcad/v2/block-publication.kcad");
    std::fs::write(&path, before).unwrap();
    let snapshot = kentos_native_application::file_import_block::read_drawing(before).unwrap();
    let mut block = snapshot.blocks[0].clone();
    let from = block.id;
    block
        .card
        .as_mut()
        .unwrap()
        .publication
        .as_mut()
        .unwrap()
        .release = 3;
    let library = json!({"format":"kentos.blocks","version":2,"blocks":[block]}).to_string();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let mut input = json!({"drawing":drawing,"from":from,"to":from,"library":library,"uids":[snapshot.uids[1].to_text()],"op":"plan"});
    let plan = call(&mut server, "cad.blocks.replace", input.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let written = call(&mut server, "cad.blocks.replace", input);
    assert_eq!(
        written["structuredContent"]["status"], "completed",
        "{written}"
    );
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let after =
        kentos_native_application::file_import_block::read_drawing(&std::fs::read(&path).unwrap())
            .unwrap();
    assert_eq!(after.blocks.len(), 2);
    assert_eq!(after.blocks[0], snapshot.blocks[0]);
    assert_eq!(after.entities[0], snapshot.entities[0]);
    assert_eq!(after.entities[2], snapshot.entities[2]);
    assert_ne!(after.entities[1], snapshot.entities[1]);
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
fn parameter_group_metadata_uses_guarded_mcp_edit_without_mutating_instances() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-block-groups-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("groups.kcad");
    let before = include_bytes!("../../../../../../fixtures/kcad/v2/block-publication.kcad");
    std::fs::write(&path, before).unwrap();
    let source = kentos_native_application::file_import_block::read_drawing(before).unwrap();
    let mut dynamic = serde_json::to_value(source.blocks[0].dynamic.as_ref().unwrap()).unwrap();
    dynamic["parameterGroups"] = json!([{"name":"Kanat","parameters":["Yön","Genişlik"]}]);
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let mut input = json!({"drawing":drawing,"operation":"dynamic","block":source.blocks[0].id,"dynamic":dynamic,"op":"plan"});
    let plan = call(&mut server, "cad.blocks.edit", input.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let written = call(&mut server, "cad.blocks.edit", input);
    assert_eq!(
        written["structuredContent"]["status"], "completed",
        "{written}"
    );
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let after =
        kentos_native_application::file_import_block::read_drawing(&std::fs::read(&path).unwrap())
            .unwrap();
    assert_eq!(after.entities, source.entities);
    assert_eq!(after.blocks[0].card, source.blocks[0].card);
    assert_eq!(
        serde_json::to_value(after.blocks[0].dynamic.as_ref().unwrap()).unwrap(),
        dynamic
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
fn guarded_block_unit_correction_updates_dynamic_values_and_undoes_exactly() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-block-units-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("units.kcad");
    let before = include_bytes!("../../../../../../fixtures/kcad/v2/block-parameter-groups.kcad");
    std::fs::write(&path, before).unwrap();
    let source = kentos_native_application::file_import_block::read_drawing(before).unwrap();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let mut input = json!({"drawing":drawing,"operation":"units","block":source.blocks[0].id,"units":"mm","rescale":true,"op":"plan"});
    let plan = call(&mut server, "cad.blocks.edit", input.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let result = call(&mut server, "cad.blocks.edit", input);
    assert_eq!(
        result["structuredContent"]["status"], "completed",
        "{result}"
    );
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let after =
        kentos_native_application::file_import_block::read_drawing(&std::fs::read(&path).unwrap())
            .unwrap();
    let dynamic = serde_json::to_value(&after.blocks[0].dynamic).unwrap();
    assert_eq!(dynamic["parameters"][0]["to"]["x"], json!(0.0009));
    let entities = serde_json::to_value(&after.entities).unwrap();
    assert_eq!(entities[1]["parameters"]["Genişlik"], json!(0.001));
    assert_eq!(
        entities[1]["p"],
        serde_json::to_value(&source.entities).unwrap()[1]["p"]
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
fn guarded_polar_formula_refreshes_empty_inserts_and_saves_points_through_mcp() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-polar-formula-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("polar.kcad");
    let before = include_bytes!("../../../../../../fixtures/kcad/v2/block-parameter-groups.kcad");
    std::fs::write(&path, before).unwrap();
    let source = kentos_native_application::file_import_block::read_drawing(before).unwrap();
    let mut dynamic = serde_json::to_value(&source.blocks[0].dynamic).unwrap();
    dynamic["parameters"].as_array_mut().unwrap().push(json!({"kind":"polar","name":"Uç","from":{"x":0,"y":0},"to":{"x":1.8,"y":0},"rule":{"expression":"@Genişlik * 2 + 0.1"}}));
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let mut input = json!({"drawing":drawing,"operation":"dynamic","block":source.blocks[0].id,"dynamic":dynamic,"op":"plan"});
    let plan = call(&mut server, "cad.blocks.edit", input.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let a = call(&mut server, "cad.blocks.edit", input);
    assert_eq!(a["structuredContent"]["status"], "completed", "{a}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let after =
        kentos_native_application::file_import_block::read_drawing(&std::fs::read(&path).unwrap())
            .unwrap();
    let entities = serde_json::to_value(&after.entities).unwrap();
    assert!((entities[0]["parameters"]["Uç"]["x"].as_f64().unwrap() - 1.9).abs() < 1e-12);
    assert!((entities[1]["parameters"]["Uç"]["x"].as_f64().unwrap() - 2.1).abs() < 1e-12);
    assert_eq!(entities[1]["parameters"]["Uç"]["y"], json!(0.));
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
fn guarded_formula_chain_orders_dependencies_and_refuses_cycles_through_mcp() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-formula-chain-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("chain.kcad");
    let before = include_bytes!("../../../../../../fixtures/kcad/v2/block-parameter-groups.kcad");
    std::fs::write(&path, before).unwrap();
    let source = kentos_native_application::file_import_block::read_drawing(before).unwrap();
    let mut dynamic = serde_json::to_value(&source.blocks[0].dynamic).unwrap();
    let first = dynamic["parameters"].as_array().unwrap().len();
    dynamic["parameters"].as_array_mut().unwrap().extend([
        json!({"kind":"linear","name":"Nihai","from":{"x":0.,"y":0.},"to":{"x":0.6,"y":0.},"rule":{"expression":"@Ara + 1"}}),
        json!({"kind":"linear","name":"Ara","from":{"x":0.,"y":0.},"to":{"x":0.1,"y":0.},"rule":{"expression":"@Nihai + 1"}}),
    ]);
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let mut input = json!({"drawing":drawing,"operation":"dynamic","block":source.blocks[0].id,"dynamic":dynamic,"op":"plan"});
    let a = call(&mut server, "cad.blocks.edit", input.clone())["structuredContent"].clone();
    assert_eq!(a["error"]["code"], "invalid_dynamic_block", "{a}");
    assert!(
        a["error"]["message"]
            .as_str()
            .unwrap()
            .contains("“Nihai” → “Ara” → “Nihai”"),
        "{a}"
    );
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    input["dynamic"]["parameters"][first]["rule"] =
        json!({"expression":"1 / @Ara","min":0.4,"max":1.2});
    input["dynamic"]["parameters"][first + 1]["rule"] = json!({"expression":"@genislik * 2"});
    let plan = call(&mut server, "cad.blocks.edit", input.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let a = call(&mut server, "cad.blocks.edit", input);
    assert_eq!(a["structuredContent"]["status"], "completed", "{a}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let after =
        kentos_native_application::file_import_block::read_drawing(&std::fs::read(&path).unwrap())
            .unwrap();
    let entities = serde_json::to_value(&after.entities).unwrap();
    assert_eq!(entities[1]["parameters"]["Nihai"], json!(0.5));
    assert_eq!(entities[1]["parameters"]["Ara"], json!(2.));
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
fn guarded_common_block_values_save_and_undo_without_writing_instance_overrides() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-common-block-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("common.kcad");
    let before = include_bytes!("../../../../../../fixtures/kcad/v2/block-type-values.kcad");
    std::fs::write(&path, before).unwrap();
    let source = kentos_native_application::file_import_block::read_drawing(before).unwrap();
    let mut dynamic = serde_json::to_value(&source.blocks[0].dynamic).unwrap();
    dynamic["typeValues"]["Genişlik"] = json!(1.2);
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path":path}))["structuredContent"]["drawing"]
            .clone();
    let mut input = json!({"drawing":drawing,"operation":"dynamic","block":source.blocks[0].id,"dynamic":dynamic,"op":"plan"});
    let plan = call(&mut server, "cad.blocks.edit", input.clone())["structuredContent"].clone();
    assert_eq!(plan["status"], "completed", "{plan}");
    input["op"] = json!("execute");
    input["expected"] = json!({"plan":plan["planId"]});
    let a = call(&mut server, "cad.blocks.edit", input);
    assert_eq!(a["structuredContent"]["status"], "completed", "{a}");
    call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":path}),
    );
    let after =
        kentos_native_application::file_import_block::read_drawing(&std::fs::read(&path).unwrap())
            .unwrap();
    assert_eq!(after.entities, source.entities);
    assert_eq!(after.blocks[1], source.blocks[1]);
    assert_eq!(
        after.blocks[0].dynamic.as_ref().unwrap().type_values["Genişlik"],
        kentos_commands::ParamValue::Number(1.2)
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
