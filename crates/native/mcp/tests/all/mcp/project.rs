//! A project through the MCP tools: its layers, units, imports and views. (mcp.rs holds their helpers.)

use super::*;

/// Veri çıkarımı (docs/adr/1030): the run reads the other drawing and the description table without writing them or
/// the drawing; the table is one undo step and keeps its recipe; Tabloyu güncelle of it changes nothing when its
/// sources did not change.
#[test]
fn data_extraction_reads_its_sources_only_and_its_table_keeps_the_recipe() {
    let root =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/commands/v1");
    let folder = root.join("extract");
    let dir = std::env::temp_dir().join(format!("kentos-mcp-extract-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/commands/v1/cad.extract.run.json"
    ))
    .unwrap();
    let setup = fixture["setup"].to_string().replace(
        "$fixture:commands/v1/extract",
        &folder.display().to_string(),
    );
    let snapshot = serde_json::from_str(&setup).expect("the drawing reads");
    let path = dir.join("kat1.kcad");
    std::fs::write(&path, kentos_kcad::encode(&snapshot).expect("encodes")).unwrap();
    let saved = dir.join("saved.kcad");
    let sources = [folder.join("kat2.kcad"), folder.join("aciklama.csv")];
    let before_sources: Vec<Vec<u8>> = sources.iter().map(|p| std::fs::read(p).unwrap()).collect();
    let mut server = Server::new();
    let drawing =
        call(&mut server, "drawing.open", json!({"path": path}))["structuredContent"]["drawing"]
            .clone();
    call(
        &mut server,
        "drawing.save",
        json!({"drawing": drawing, "path": saved}),
    );
    let before = std::fs::read(&saved).unwrap();
    let recipe = fixture["cases"][0]["steps"][0]["input"]["recipe"].clone();
    let base = folder.display().to_string();
    let ran = call(
        &mut server,
        "cad.extract.run",
        json!({"drawing": drawing, "recipe": recipe, "base": base}),
    )["structuredContent"]
        .clone();
    assert_eq!(ran["status"], "completed", "{ran}");
    assert_eq!(ran["output"]["total"][4], "31", "{ran}");
    assert_eq!(ran["output"]["notes"]["readApart"], json!(["Kat2"]));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing": drawing, "path": saved}),
    );
    assert_eq!(
        std::fs::read(&saved).unwrap(),
        before,
        "a run writes nothing"
    );
    let made = call(
        &mut server,
        "cad.extract.table",
        json!({"drawing": drawing, "op": "execute", "recipe": recipe, "base": base, "at": {"x": 30.0, "y": 0.0}}),
    )["structuredContent"]
        .clone();
    assert_eq!(made["status"], "completed", "{made}");
    let uid = made["output"]["uid"].clone();
    let again = call(
        &mut server,
        "cad.tables.edit",
        json!({"drawing": drawing, "op": "execute", "operation": {"kind": "refresh", "uids": [uid], "base": base}}),
    )["structuredContent"]
        .clone();
    assert_eq!(again["status"], "completed", "{again}");
    assert_eq!(
        again["output"]["report"][0]["status"], "unchanged",
        "{again}"
    );
    call(&mut server, "drawing.undo", json!({"drawing": drawing}));
    call(
        &mut server,
        "drawing.save",
        json!({"drawing": drawing, "path": saved}),
    );
    assert_eq!(
        std::fs::read(&saved).unwrap(),
        before,
        "undo takes the table away"
    );
    let after_sources: Vec<Vec<u8>> = sources.iter().map(|p| std::fs::read(p).unwrap()).collect();
    assert_eq!(after_sources, before_sources, "the sources are read only");
    std::fs::remove_dir_all(dir).unwrap();
}

/// A model sets a drawing up as the desktop would (docs/adr/0248): a layer
/// added, renamed and locked, a text style, the plot scale; a user's setting
/// is refused by the schema, not quietly dropped.
#[test]
fn layers_styles_and_settings_go_through_their_tools() {
    let mut server = Server::new();
    let made = call(
        &mut server,
        "drawing.new",
        json!({ "name": "Ofis", "srid": 5256 }),
    );
    let drawing = made["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    let added = call(
        &mut server,
        "cad.layers.edit",
        json!({ "drawing": drawing, "operation": "add", "name": "Duvar", "color": "#FF0000", "lineWeight": 0.5, "activate": true }),
    );
    assert_eq!(added["structuredContent"]["status"], "completed", "{added}");
    let layer = added["structuredContent"]["output"]["layer"]
        .as_str()
        .expect("its id")
        .to_owned();
    let renamed = call(
        &mut server,
        "cad.layers.set",
        json!({ "drawing": drawing, "operation": "rename", "layer": layer, "name": "Duvarlar" }),
    );
    assert_eq!(renamed["structuredContent"]["output"]["changed"], true);
    let locked = call(
        &mut server,
        "cad.layers.set",
        json!({ "drawing": drawing, "operation": "locked", "layer": layer, "value": true }),
    );
    assert_eq!(
        locked["structuredContent"]["output"]["active"],
        layer.as_str()
    );
    let tree = call(&mut server, "drawing.layers", json!({ "drawing": drawing }));
    let node = tree["structuredContent"]["layers"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|n| n["id"] == layer.as_str())
        .expect("the layer");
    assert_eq!(node["name"], "Duvarlar");
    assert_eq!(node["locked"], true);
    assert_eq!(node["style"]["color"], "#FF0000");

    let style = call(
        &mut server,
        "cad.styles.edit",
        json!({ "drawing": drawing, "kind": "text", "operation": "create",
                "text": { "id": "", "name": "Oda adı", "font": "arimo", "height": 2.5 } }),
    );
    assert_eq!(style["structuredContent"]["status"], "completed", "{style}");
    let scaled = call(
        &mut server,
        "cad.settings.set",
        json!({ "drawing": drawing, "plotScale": 100 }),
    );
    assert_eq!(
        scaled["structuredContent"]["output"]["changed"],
        json!(["plotScale"])
    );
    let summary = call(
        &mut server,
        "drawing.summary",
        json!({ "drawing": drawing }),
    );
    assert_eq!(summary["structuredContent"]["settings"]["plotScale"], 100.0);
    assert_eq!(
        summary["structuredContent"]["settings"]["textStyles"][0]["name"],
        "Oda adı"
    );
    // A theme is the user's, not the drawing's: the schema has no such key.
    let refused = ask(
        &mut server,
        9,
        "tools/call",
        json!({ "name": "cad.settings.set", "arguments": { "drawing": drawing, "theme": "dark" } }),
    );
    let text = refused.to_string();
    assert!(text.contains("theme"), "{refused}");
    let summary = call(
        &mut server,
        "drawing.summary",
        json!({ "drawing": drawing }),
    );
    assert_eq!(summary["structuredContent"]["settings"]["plotScale"], 100.0);
}

/// A CAD project in millimetres (docs/adr/0245): a 4000 × 3000 mm room is
/// written in metres, measures 12 m², and the project says mm is its unit.
#[test]
fn a_millimetre_cad_project_takes_metres_and_says_its_unit() {
    let mut server = Server::new();
    let listed = ask(&mut server, 1, "tools/list", json!({}));
    let new = listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .find(|t| t["name"] == "drawing.new")
        .expect("drawing.new")
        .clone();
    assert_eq!(new["inputSchema"]["required"], json!([]));
    assert_eq!(
        new["inputSchema"]["properties"]["drawingUnit"]["enum"],
        json!(["mm", "cm", "m", "in", "ft"])
    );

    let made = call(
        &mut server,
        "drawing.new",
        json!({ "name": "Oda", "drawingUnit": "mm" }),
    );
    assert_eq!(made["isError"], false, "{made}");
    let summary = &made["structuredContent"]["summary"];
    assert_eq!(summary["settings"]["srid"], 0);
    assert_eq!(summary["settings"]["workspace"], "cad");
    assert_eq!(summary["settings"]["drawingUnit"], "mm");
    assert_eq!(summary["settings"]["plotScale"], 1.0);
    assert_eq!(
        summary["units"],
        json!({ "length": "m", "area": "m2", "drawing": "mm" })
    );
    let drawing = made["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    let layer = summary["activeLayer"].as_str().expect("a layer").to_owned();
    let room = json!([{"x": 0.0, "y": 0.0}, {"x": 4.0, "y": 0.0}, {"x": 4.0, "y": 3.0}, {"x": 0.0, "y": 3.0}]);
    let written = call(
        &mut server,
        "cad.polygon.create",
        json!({ "drawing": drawing, "layerId": layer, "pts": room }),
    );
    let uid = written["structuredContent"]["output"]["uid"]
        .as_str()
        .expect("its id")
        .to_owned();
    let measured = call(
        &mut server,
        "drawing.measure",
        json!({ "drawing": drawing, "uid": uid }),
    );
    assert_eq!(measured["structuredContent"]["area"], 12.0);
    assert_eq!(measured["structuredContent"]["length"], 14.0);
    assert_eq!(
        measured["structuredContent"]["units"],
        json!({ "length": "m", "area": "m2", "drawing": "mm" })
    );

    // What the wizard cannot make is refused in its words.
    let refused = call(
        &mut server,
        "drawing.new",
        json!({ "srid": 5256, "drawingUnit": "mm" }),
    );
    assert_eq!(
        refused["structuredContent"]["error"]["code"],
        "invalid_input"
    );
    let unnamed = call(
        &mut server,
        "drawing.new",
        json!({ "srid": 5256, "name": "" }),
    );
    assert_eq!(
        unnamed["structuredContent"]["error"]["message"],
        "Proje adı boş olamaz."
    );
    let unknown = call(&mut server, "drawing.new", json!({ "srid": 4 }));
    assert_eq!(
        unknown["structuredContent"]["error"]["code"],
        "unknown_system"
    );
}

#[test]
fn external_cad_opens_through_mcp_without_creating_a_project_first() {
    let mut server = Server::new();
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/formats/v1/dxf-units/mm.dxf");
    let opened = call(&mut server, "drawing.open", json!({"path":path}));
    assert_eq!(opened["isError"], false, "{opened}");
    let content = &opened["structuredContent"];
    assert_eq!(content["summary"]["settings"]["workspace"], "cad");
    assert_eq!(content["summary"]["settings"]["drawingUnit"], "mm");
    assert!(content["summary"]["openedCad"]["report"].is_object());
    // The wizard's first work, a building in metres at 1:100 (docs/adr/0626 §1).
    let made = call(&mut server, "drawing.new", json!({}));
    assert_eq!(
        made["structuredContent"]["summary"]["units"]["drawing"],
        "m"
    );
    assert_eq!(
        made["structuredContent"]["summary"]["settings"]["plotScale"],
        100.0
    );
}

#[test]
fn ambiguous_cad_open_exposes_the_same_explicit_source_unit_decision_to_ai() {
    let mut server = Server::new();
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/formats/v1/dxf-units/unitless.dxf");
    let rejected = call(&mut server, "drawing.open", json!({"path":path}));
    assert_eq!(rejected["isError"], true);
    assert_eq!(
        rejected["structuredContent"]["error"]["code"],
        "source_unit_required"
    );
    let opened = call(
        &mut server,
        "drawing.open",
        json!({"path":path,"fileUnit":"cm"}),
    );
    assert_eq!(opened["isError"], false, "{opened}");
    assert_eq!(
        opened["structuredContent"]["summary"]["units"]["drawing"],
        "cm"
    );
    assert_eq!(
        opened["structuredContent"]["summary"]["openedCad"]["unit"]["factor"],
        0.01
    );
    let listed = ask(&mut server, 1, "tools/list", json!({}));
    let open = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "drawing.open")
        .unwrap();
    assert!(
        open["inputSchema"]["properties"]["fileUnit"]["enum"]
            .as_array()
            .unwrap()
            .contains(&json!("in"))
    );
}

/// docs/adr/0256: an agent changes a drawing's unit keeping the numbers,
/// measures many objects at once with the basis said once, reads the
/// conventions, and finds every number's unit in the tools' schemas.
#[test]
fn an_agent_changes_the_unit_and_measures_in_a_batch() {
    let mut server = Server::new();
    let listed = ask(&mut server, 1, "tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().expect("tools");
    let change = tools
        .iter()
        .find(|t| t["name"] == "cad.units.change")
        .expect("cad.units.change");
    assert_eq!(change["annotations"]["destructiveHint"], true);
    let line = tools
        .iter()
        .find(|t| t["name"] == "cad.arc.create")
        .expect("cad.arc.create");
    assert_eq!(line["inputSchema"]["properties"]["a0"]["x-unit"], "rad");
    assert_eq!(line["inputSchema"]["properties"]["r"]["x-unit"], "length");

    let made = call(
        &mut server,
        "drawing.new",
        json!({ "name": "Oda", "drawingUnit": "m" }),
    );
    let summary = &made["structuredContent"]["summary"];
    assert_eq!(
        summary["conventions"]["labels"],
        json!({ "x": "X", "y": "Y" })
    );
    let drawing = made["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    let layer = summary["activeLayer"].as_str().expect("a layer").to_owned();
    // A millimetre drawing taken for metres: 4000 × 3000 “m”.
    let room = json!([{"x": 0.0, "y": 0.0}, {"x": 4000.0, "y": 0.0}, {"x": 4000.0, "y": 3000.0}, {"x": 0.0, "y": 3000.0}]);
    let written = call(
        &mut server,
        "cad.polygon.create",
        json!({ "drawing": drawing, "layerId": layer, "pts": room }),
    );
    let uid = written["structuredContent"]["output"]["uid"]
        .as_str()
        .expect("its id")
        .to_owned();
    let changed = call(
        &mut server,
        "cad.units.change",
        json!({ "drawing": drawing, "from": "m", "to": "mm", "geometry": "scale" }),
    );
    assert_eq!(changed["isError"], false, "{changed}");
    assert_eq!(changed["structuredContent"]["output"]["factor"], 0.001);
    let many = call(
        &mut server,
        "drawing.measure",
        json!({ "drawing": drawing, "uids": [uid] }),
    );
    let m = &many["structuredContent"];
    assert_eq!(m["totals"]["area"], 12.0, "{m}");
    assert_eq!(m["units"]["drawing"], "mm");
    assert_eq!(m["basis"]["method"], "plane");
    let no_system = call(
        &mut server,
        "drawing.measure",
        json!({ "drawing": drawing, "uid": uid, "method": "ellipsoid" }),
    );
    assert_eq!(no_system["isError"], true);
    assert_eq!(
        no_system["structuredContent"]["error"]["code"],
        "method_unavailable"
    );
}

/// An agent takes a DXF in (docs/adr/0257 §3): the tool is the catalog's, not
/// destructive (it only adds); the plan says the unit the file declares, the
/// write takes the millimetre room in as metres; a file declaring none is
/// read in the project's unit and says so.
#[test]
fn an_agent_imports_a_dxf_in_its_unit() {
    let mut server = Server::new();
    let listed = ask(&mut server, 1, "tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().expect("tools");
    let import = tools
        .iter()
        .find(|t| t["name"] == "file.import.dxf")
        .expect("file.import.dxf");
    assert_eq!(import["annotations"]["destructiveHint"], false);
    assert!(
        import["inputSchema"]["properties"]
            .get("fileUnit")
            .is_some(),
        "{import}"
    );
    let files = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/formats/v1/dxf-units");
    let made = call(
        &mut server,
        "drawing.new",
        json!({ "name": "Oda", "drawingUnit": "m" }),
    );
    let drawing = made["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    let path = files.join("mm.dxf").display().to_string();
    let planned = call(
        &mut server,
        "file.import.dxf",
        json!({ "drawing": drawing, "op": "plan", "path": path }),
    );
    assert_eq!(planned["isError"], false, "{planned}");
    let unit = &planned["structuredContent"]["output"]["unit"];
    assert_eq!(
        (&unit["declared"], &unit["source"], &unit["factor"]),
        (&json!(4), &json!("declared"), &json!(0.001))
    );
    let done = call(
        &mut server,
        "file.import.dxf",
        json!({ "drawing": drawing, "path": path }),
    );
    assert_eq!(done["isError"], false, "{done}");
    assert_eq!(done["structuredContent"]["output"]["objects"], 5);
    let unitless = call(
        &mut server,
        "file.import.dxf",
        json!({ "drawing": drawing, "op": "plan", "path": files.join("unitless.dxf").display().to_string() }),
    );
    let warnings = unitless["structuredContent"]["warnings"]
        .as_array()
        .expect("warnings");
    assert_eq!(warnings[0]["code"], "unit_assumed", "{unitless}");
}

#[test]
fn an_agent_imports_a_dwg_through_the_pinned_codec() {
    let mut server = Server::new();
    let listed = ask(&mut server, 1, "tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().expect("tools");
    let import = tools
        .iter()
        .find(|t| t["name"] == "file.import.dwg")
        .expect("file.import.dwg");
    assert_eq!(import["annotations"]["destructiveHint"], false);
    assert!(
        import["inputSchema"]["properties"]
            .get("fileUnit")
            .is_some(),
        "{import}"
    );
    let files = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/formats/v1/dwg");
    let made = call(
        &mut server,
        "drawing.new",
        json!({ "name": "Oda", "drawingUnit": "m" }),
    );
    let drawing = made["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    let path = files.join("mm.dwg").display().to_string();
    let planned = call(
        &mut server,
        "file.import.dwg",
        json!({ "drawing": drawing, "op": "plan", "path": path }),
    );
    assert_eq!(planned["isError"], false, "{planned}");
    let unit = &planned["structuredContent"]["output"]["unit"];
    assert_eq!(
        (&unit["declared"], &unit["source"], &unit["factor"]),
        (&json!(4), &json!("declared"), &json!(0.001))
    );
    let done = call(
        &mut server,
        "file.import.dwg",
        json!({ "drawing": drawing, "path": path }),
    );
    assert_eq!(done["isError"], false, "{done}");
    assert_eq!(done["structuredContent"]["output"]["objects"], 5);
}

#[test]
fn an_agent_keeps_and_renames_a_named_view() {
    // docs/adr/0285 §1: the project's named views through the catalog's command.
    let mut server = Server::new();
    let made = call(
        &mut server,
        "drawing.new",
        json!({ "name": "Ada", "drawingUnit": "m" }),
    );
    let drawing = made["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    let saved = call(
        &mut server,
        "cad.views.edit",
        json!({ "drawing": drawing, "edit": { "kind": "save", "name": "Ada 112", "center": { "x": 120.0, "y": 80.0 }, "width": 60.0, "height": 40.0, "twist": 7.0 } }),
    );
    assert_eq!(saved["isError"], false, "{saved}");
    let view = &saved["structuredContent"]["output"]["view"];
    assert_eq!(view["name"], "Ada 112");
    assert_eq!(view["twist"], 7.0 - 2.0 * std::f64::consts::PI);
    let renamed = call(
        &mut server,
        "cad.views.edit",
        json!({ "drawing": drawing, "edit": { "kind": "rename", "name": "Ada 112", "to": "Kuzey" } }),
    );
    assert_eq!(
        renamed["structuredContent"]["output"]["views"][0]["name"],
        "Kuzey"
    );
    let refused = call(
        &mut server,
        "cad.views.edit",
        json!({ "drawing": drawing, "edit": { "kind": "delete", "name": "Yok" } }),
    );
    assert_eq!(refused["isError"], true, "{refused}");
}

#[test]
fn an_agent_sets_a_ucs_and_turns_its_points_explicitly() {
    let mut server = Server::new();
    let made = call(
        &mut server,
        "drawing.new",
        json!({ "name": "Bina", "drawingUnit": "m" }),
    );
    let drawing = made["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    assert!(made["structuredContent"]["summary"]["conventions"]["ucs"].is_null());
    // The building's wall from (100, 200) going north: the UCS's x axis.
    let set = call(
        &mut server,
        "cad.ucs.set",
        json!({ "drawing": drawing, "to": { "kind": "twoPoints", "origin": { "x": 100.0, "y": 200.0 }, "xPoint": { "x": 100.0, "y": 210.0 } } }),
    );
    assert_eq!(set["isError"], false, "{set}");
    let ucs = &set["structuredContent"]["output"]["ucs"];
    assert_eq!(ucs["angle"], std::f64::consts::FRAC_PI_2);
    let saved = call(
        &mut server,
        "cad.ucs.set",
        json!({ "drawing": drawing, "to": { "kind": "save", "name": "Duvar" } }),
    );
    assert_eq!(
        saved["structuredContent"]["output"]["named"],
        json!(["Duvar"])
    );
    let summary = call(
        &mut server,
        "drawing.summary",
        json!({ "drawing": drawing }),
    );
    assert_eq!(
        summary["structuredContent"]["conventions"]["ucs"]["name"],
        "Duvar"
    );
    // 10 along the UCS's x is 10 north in the world; and back.
    let world = call(
        &mut server,
        "drawing.toWorld",
        json!({ "drawing": drawing, "points": [{ "x": 10.0, "y": 0.0 }] }),
    );
    let p = &world["structuredContent"]["points"][0];
    assert!((p["x"].as_f64().unwrap() - 100.0).abs() < 1e-9, "{p}");
    assert!((p["y"].as_f64().unwrap() - 210.0).abs() < 1e-9, "{p}");
    let back = call(
        &mut server,
        "drawing.toUcs",
        json!({ "drawing": drawing, "points": [{ "x": 100.0, "y": 210.0 }], "name": "Duvar" }),
    );
    let q = &back["structuredContent"]["points"][0];
    assert!((q["x"].as_f64().unwrap() - 10.0).abs() < 1e-9, "{q}");
    assert!(q["y"].as_f64().unwrap().abs() < 1e-9, "{q}");
    // The wire is the world: a line given in world points is where they say.
    let layer = made["structuredContent"]["summary"]["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    let line = call(
        &mut server,
        "cad.line.create",
        json!({ "drawing": drawing, "layerId": layer, "a": { "x": 100.0, "y": 200.0 }, "b": { "x": 100.0, "y": 210.0 } }),
    );
    assert_eq!(line["isError"], false, "{line}");
}

#[test]
fn an_agent_must_explicitly_accept_a_reported_polyline_loss() {
    let mut server = Server::new();
    let made = call(
        &mut server,
        "drawing.new",
        json!({"name":"Bütünlük", "drawingUnit":"m"}),
    );
    let drawing = made["structuredContent"]["drawing"]
        .as_str()
        .unwrap()
        .to_owned();
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/formats/v1/cad-io/ocs-0-width.dxf");
    let refused = call(
        &mut server,
        "file.import.dxf",
        json!({"drawing":drawing,"path":source,"op":"plan"}),
    );
    assert_eq!(refused["isError"], true, "{refused}");
    assert_eq!(
        refused["structuredContent"]["error"]["code"], "polyline_geometry_loss",
        "{refused}"
    );
    let accepted = call(
        &mut server,
        "file.import.dxf",
        json!({"drawing":drawing,"path":source,"op":"plan","allowPolylineLoss":true}),
    );
    assert_eq!(accepted["isError"], false, "{accepted}");
    assert!(
        accepted["structuredContent"]["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w["code"] == "import_losses")
    );
}

#[test]
fn spatial_sources_keep_xyz_through_the_agent_import_and_history_tools() {
    fn subset(actual: &Value, expected: &Value) {
        match expected {
            Value::Object(fields) => {
                for (key, value) in fields {
                    subset(&actual[key], value);
                }
            }
            Value::Array(values) => {
                assert_eq!(
                    actual.as_array().map(Vec::len),
                    Some(values.len()),
                    "{actual}"
                );
                for (a, b) in actual.as_array().unwrap().iter().zip(values) {
                    subset(a, b);
                }
            }
            Value::Number(value) => {
                let expected = value.as_f64().unwrap();
                let actual = actual.as_f64().expect("finite XYZ");
                assert!(
                    actual.is_finite()
                        && (actual - expected).abs() <= expected.abs() * 32. * f64::EPSILON + 1e-12,
                    "{actual} != {expected}"
                );
            }
            _ => assert_eq!(actual, expected),
        }
    }
    let data: Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/formats/v1/cad-spatial/expected.json"
    ))
    .unwrap();
    let mut server = Server::new();
    for case in data["cases"].as_array().unwrap() {
        let made = call(&mut server, "drawing.new", json!({"drawingUnit":"mm"}));
        let drawing = made["structuredContent"]["drawing"].clone();
        let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures")
            .join(case["source"].as_str().unwrap());
        let imported = call(
            &mut server,
            "file.import.dxf",
            json!({"drawing":drawing,"path":source,"explodeBlocks":true}),
        );
        assert_eq!(imported["isError"], false, "{}: {imported}", case["name"]);
        for phase in ["import", "redo"] {
            let page = call(&mut server, "drawing.entities", json!({"drawing":drawing}));
            let actual = page["structuredContent"]["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r["entity"].clone())
                .collect::<Vec<_>>();
            subset(&json!(actual), &case["expected"]);
            if phase == "import" {
                let undone = call(&mut server, "drawing.undo", json!({"drawing":drawing}));
                assert_eq!(undone["isError"], false, "{undone}");
                let empty = call(&mut server, "drawing.entities", json!({"drawing":drawing}));
                assert_eq!(empty["structuredContent"]["items"], json!([]));
                let redone = call(&mut server, "drawing.redo", json!({"drawing":drawing}));
                assert_eq!(redone["isError"], false, "{redone}");
            }
        }
        let closed = call(
            &mut server,
            "drawing.close",
            json!({"drawing":drawing,"discard":true}),
        );
        assert_eq!(closed["isError"], false, "{closed}");
    }
}

#[test]
fn new_cad_defaults_follow_the_wizard_for_every_unit() {
    let mut server = Server::new();
    // A local building in metres is drawn at 1:100 (docs/adr/0626 §1).
    for (unit, scale) in [
        ("m", 100.0),
        ("cm", 50.0),
        ("mm", 1.0),
        ("in", 1.0),
        ("ft", 1.0),
    ] {
        let made = call(&mut server, "drawing.new", json!({"drawingUnit":unit}));
        assert_eq!(made["isError"], false, "{made}");
        assert_eq!(
            made["structuredContent"]["summary"]["settings"]["plotScale"], scale,
            "{unit}"
        );
    }
    let listed = ask(&mut server, 1, "tools/list", json!({}));
    let new = listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .find(|t| t["name"] == "drawing.new")
        .expect("new");
    assert_eq!(
        new["inputSchema"]["properties"]["drawingUnit"]["enum"],
        json!(["mm", "cm", "m", "in", "ft"])
    );
}
