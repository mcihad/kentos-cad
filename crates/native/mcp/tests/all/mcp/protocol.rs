//! The MCP server's protocol: the handshake, the resources, the refusals, the journal and the desktop's link. (mcp.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

/// A command the catalog says only reads (`effect: query`) is read-only to a client, a file command that writes a file
/// is not, and no command that changes the drawing is (docs/adr/0622 §8).
#[test]
fn the_read_only_hint_follows_the_catalogs_effect() {
    let mut server = Server::new();
    let listed = ask(&mut server, 1, "tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().expect("tools");
    let catalog = serde_json::to_value(kentos_commands::catalog()).expect("the catalog");
    let mut reads = 0;
    for c in catalog["commands"].as_array().expect("commands") {
        let id = c["id"].as_str().expect("an id");
        let Some(tool) = tools.iter().find(|t| t["name"] == id) else {
            continue;
        };
        // A file command writes its file, but the print check; a query that writes a file of its own is destructive.
        let writes_file = (id.starts_with("file.")
            && id != "file.preflight.sheets"
            && id != "file.publish.status")
            || tool["annotations"]["destructiveHint"] == true;
        let read_only = c["effect"] == "query" && !writes_file;
        assert_eq!(tool["annotations"]["readOnlyHint"], read_only, "{id}");
        if read_only {
            reads += 1;
            assert_eq!(tool["annotations"]["destructiveHint"], false, "{id}");
        }
    }
    // The audit's 41 commands without the hint are among them (cad.topology.check, cad.texts.check …).
    assert!(reads >= 50, "{reads}");
    for id in [
        "cad.topology.check",
        "cad.texts.check",
        "cad.sources.query",
        "cad.time.query",
    ] {
        let tool = tools.iter().find(|t| t["name"] == id).expect("the command");
        assert_eq!(tool["annotations"]["readOnlyHint"], true, "{id}");
    }
    for id in [
        "file.export.dxf",
        "file.package",
        "cad.layers.edit",
        "cad.profiles.import",
        "cad.rasters.gpkgwrite",
    ] {
        let tool = tools.iter().find(|t| t["name"] == id).expect("the command");
        assert_eq!(tool["annotations"]["readOnlyHint"], false, "{id}");
    }
}

#[test]
fn a_modern_client_discovers_lists_and_draws_a_measured_polygon_it_saves_and_reads_back() {
    let mut server = Server::new();
    let found = ask(&mut server, 1, "server/discover", json!({}));
    assert_eq!(found["result"]["supportedVersions"], json!([MODERN]));
    assert_eq!(found["result"]["capabilities"]["tools"], json!({}));
    assert_eq!(
        found["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
        "kentos-mcp"
    );
    assert!(
        found["result"]["instructions"]
            .as_str()
            .is_some_and(|t| t.contains("drawing"))
    );

    let listed = ask(&mut server, 2, "tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().expect("tools");
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    for name in [
        "drawing.new",
        "drawing.open",
        "drawing.entities",
        "cad.polygon.create",
        "cad.entities.set",
        "cad.entities.offset",
        "cad.layers.service",
        "cad.network.define",
        "cad.linearref.define",
        "cad.addresses.define",
        "cad.layers.time",
        "cad.scenarios.edit",
        "cad.layers.labels",
        "cad.labels.pin",
        "cad.layers.renderer",
        "cad.layers.edit",
        "cad.layers.set",
        "cad.layers.states",
        "cad.styles.edit",
        "cad.settings.set",
    ] {
        assert!(names.contains(&name), "{name}");
    }
    // A map service layer's command removes a layer too (docs/adr/0208 §15), a network's its definition (0209 §11),
    // a layer's time its time and a scenario's apply its layers (0210 §11), a labelling or a pin with null (0212 §5),
    // a renderer with null (0213 §5), address data's definition (0229 §14), Ötele's deleteSource its sources (0246).
    for name in [
        "cad.entities.offset",
        "cad.layers.service",
        "cad.network.define",
        "cad.linearref.define",
        "cad.addresses.define",
        "cad.layers.time",
        "cad.scenarios.edit",
        "cad.layers.labels",
        "cad.labels.pin",
        "cad.layers.renderer",
        "cad.layers.edit",
        "cad.layers.set",
        "cad.layers.states",
        "cad.styles.edit",
        "cad.settings.set",
        "cad.views.edit",
        "cad.forms.edit",
        "cad.forms.submit",
        "cad.forms.fill",
        "cad.relations.edit",
        "cad.rasters.gpkgread",
        "cad.rasters.gpkgwrite",
        "cad.profiles.import",
        "cad.profiles.migrate",
    ] {
        let tool = tools
            .iter()
            .find(|t| t["name"] == name)
            .expect("the command");
        assert_eq!(tool["annotations"]["destructiveHint"], true, "{name}");
    }
    for name in [
        "project.list",
        "project.open",
        "project.share",
        "project.create",
        "project.rename",
        "jobs.start",
        "jobs.status",
        "jobs.cancel",
        "jobs.result",
    ] {
        assert!(names.contains(&name), "{name}");
    }
    // Asking for a job may write the project (a commit); reading one and taking its result do not.
    for (name, read_only) in [
        ("jobs.start", false),
        ("jobs.status", true),
        ("jobs.cancel", false),
        ("jobs.result", true),
    ] {
        let tool = tools.iter().find(|t| t["name"] == name).expect("the tool");
        assert_eq!(tool["annotations"]["readOnlyHint"], read_only, "{name}");
        assert_eq!(tool["annotations"]["openWorldHint"], true, "{name}");
        assert_eq!(tool["inputSchema"]["required"][0], "tenant");
        assert_eq!(tool["inputSchema"]["required"][1], "project");
    }
    let share = tools
        .iter()
        .find(|t| t["name"] == "project.share")
        .expect("the command");
    assert_eq!(share["inputSchema"]["required"][0], "tenant");
    assert_eq!(share["inputSchema"]["required"][1], "project");
    assert_eq!(share["annotations"]["openWorldHint"], true);
    let create = tools
        .iter()
        .find(|t| t["name"] == "project.create")
        .expect("the command");
    assert!(
        create["inputSchema"]["properties"].get("project").is_none(),
        "a new project has none yet"
    );
    let polygon = tools
        .iter()
        .find(|t| t["name"] == "cad.polygon.create")
        .expect("the command");
    assert_eq!(polygon["inputSchema"]["required"][0], "drawing");
    assert_eq!(
        polygon["inputSchema"]["properties"]["op"]["enum"],
        json!(["execute", "plan", "validate"])
    );
    assert!(polygon["inputSchema"]["$defs"].is_object());
    // Again the same list, in the same order.
    assert_eq!(
        ask(&mut server, 3, "tools/list", json!({}))["result"]["tools"],
        listed["result"]["tools"]
    );

    // A drawing's objects saved in its file: a CAD project's (docs/adr/9196 §2).
    let made = call(
        &mut server,
        "drawing.new",
        json!({ "name": "Ada 101", "srid": 5256, "workspace": "cad" }),
    );
    let drawing = made["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    let layer = made["structuredContent"]["summary"]["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();

    let plan = call(
        &mut server,
        "cad.polygon.create",
        json!({ "drawing": drawing, "op": "plan", "layerId": layer, "pts": square() }),
    );
    assert_eq!(plan["isError"], false);
    assert_eq!(plan["structuredContent"]["status"], "completed");
    assert_eq!(
        plan["structuredContent"]["output"]["entity"]["kind"],
        "polygon"
    );
    let summary = call(
        &mut server,
        "drawing.summary",
        json!({ "drawing": drawing }),
    );
    assert_eq!(
        summary["structuredContent"]["objects"], 0,
        "a plan writes nothing"
    );

    let written = call(
        &mut server,
        "cad.polygon.create",
        json!({ "drawing": drawing, "layerId": layer, "pts": square() }),
    );
    let uid = written["structuredContent"]["output"]["uid"]
        .as_str()
        .expect("its id")
        .to_owned();
    // The text is the same JSON, for clients that read only text.
    let text: Value =
        serde_json::from_str(written["content"][0]["text"].as_str().expect("text")).expect("JSON");
    assert_eq!(text, written["structuredContent"]);

    let measured = call(
        &mut server,
        "drawing.measure",
        json!({ "drawing": drawing, "uid": uid }),
    );
    assert_eq!(measured["structuredContent"]["area"], 250.0);
    let page = call(
        &mut server,
        "drawing.entities",
        json!({ "drawing": drawing, "kinds": ["polygon"], "bbox": [423499, 4512299, 423501, 4512301] }),
    );
    assert_eq!(page["structuredContent"]["items"][0]["uid"], uid.as_str());

    let dir = std::env::temp_dir().join(format!("kentos-mcp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let path = dir.join("ada.kcad");
    let saved = call(
        &mut server,
        "drawing.save",
        json!({ "drawing": drawing, "path": path }),
    );
    assert_eq!(saved["isError"], false, "{saved}");
    let closed = call(&mut server, "drawing.close", json!({ "drawing": drawing }));
    assert_eq!(closed["isError"], false, "saved, so it closes");

    let again = call(&mut server, "drawing.open", json!({ "path": path }));
    let reopened = again["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    assert_ne!(reopened, drawing, "a new handle");
    let measured = call(
        &mut server,
        "drawing.measure",
        json!({ "drawing": reopened, "uid": uid }),
    );
    assert_eq!(
        measured["structuredContent"]["area"], 250.0,
        "the same id, the same area"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn refusals_a_model_can_act_on_are_results_and_malformed_requests_are_errors() {
    let mut server = Server::new();
    let made = call(&mut server, "drawing.new", json!({ "srid": 5256 }));
    let drawing = made["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();

    let refused = call(
        &mut server,
        "cad.polygon.create",
        json!({ "drawing": drawing, "layerId": "yok", "pts": square() }),
    );
    assert_eq!(refused["isError"], true);
    assert_eq!(refused["structuredContent"]["status"], "failed");
    assert_eq!(
        refused["structuredContent"]["error"]["code"],
        "layer_not_found"
    );

    let shape = call(
        &mut server,
        "cad.polygon.create",
        json!({ "drawing": drawing, "layerId": 3 }),
    );
    assert_eq!(shape["isError"], true);
    assert_eq!(shape["structuredContent"]["error"]["code"], "invalid_input");
    let unknown = call(&mut server, "drawing.summary", json!({ "drawing": "yok" }));
    assert_eq!(
        unknown["structuredContent"]["error"]["code"],
        "unknown_drawing"
    );
    let no_crs = call(&mut server, "drawing.new", json!({ "name": "CRS'siz" }));
    assert_eq!(
        no_crs["structuredContent"]["error"]["code"],
        "invalid_input"
    );

    // Unsaved work is not thrown away unasked.
    call(
        &mut server,
        "cad.point.create",
        json!({ "drawing": drawing, "layerId": made["structuredContent"]["summary"]["activeLayer"], "p": {"x": 1.0, "y": 2.0} }),
    );
    let kept = call(&mut server, "drawing.close", json!({ "drawing": drawing }));
    assert_eq!(kept["structuredContent"]["error"]["code"], "unsaved");
    let gone = call(
        &mut server,
        "drawing.close",
        json!({ "drawing": drawing, "discard": true }),
    );
    assert_eq!(gone["isError"], false);

    let no_tool = ask(
        &mut server,
        9,
        "tools/call",
        json!({ "name": "yok", "arguments": {} }),
    );
    assert_eq!(no_tool["error"]["code"], -32602);
    let no_method = ask(&mut server, 10, "yok/yok", json!({}));
    assert_eq!(no_method["error"]["code"], -32601);
    // No version, no handshake: malformed.
    let bare = server
        .handle(&json!({ "jsonrpc": "2.0", "id": 11, "method": "tools/list" }))
        .expect("an answer");
    assert_eq!(bare["error"]["code"], -32602);
    // A version this server does not speak: which it does.
    let old = server
        .handle(&json!({ "jsonrpc": "2.0", "id": 12, "method": "tools/list",
            "params": { "_meta": { "io.modelcontextprotocol/protocolVersion": "1900-01-01",
                                   "io.modelcontextprotocol/clientCapabilities": {} } } }))
        .expect("an answer");
    assert_eq!(old["error"]["code"], -32022);
    assert_eq!(
        old["error"]["data"],
        json!({ "supported": [MODERN], "requested": "1900-01-01" })
    );
    let no_capabilities = server
        .handle(&json!({ "jsonrpc": "2.0", "id": 13, "method": "tools/list",
            "params": { "_meta": { "io.modelcontextprotocol/protocolVersion": MODERN } } }))
        .expect("an answer");
    assert_eq!(no_capabilities["error"]["code"], -32602);
}

/// The installed extensions an agent reads and is told about (plan/eklenti.md ADIM 18): a 2026-07-28 stream and a
/// legacy subscription each hear once when the desktop disables one; the registry written back the same says nothing;
/// a cancelled stream hears nothing more; the tool list is the build's and is not offered.
#[test]
fn an_agent_is_told_when_the_installed_extensions_change() {
    use kentos_extension_host::{Choice, Grant, Options, Registry};
    use kentos_extensions::manifest::Capability;
    use kentos_extensions::version::Version;

    let root = std::env::temp_dir().join(format!("kentos-mcp-eklenti-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let host = || {
        kentos_extensions::Host::this(
            Version::parse(env!("CARGO_PKG_VERSION")).expect("the version"),
        )
    };
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/extensions/v1/ornek-kent");
    let id = "tr.ornek.kent-rehberi";
    let mut registry = Registry::open(&root, host(), Options::default()).expect("the registry");
    let choice = Choice {
        grant: Grant {
            capabilities: vec![
                Capability::UiRibbonTab,
                Capability::DataSource,
                Capability::Network,
            ],
            python: false,
        },
        enable: true,
        replace_source: false,
    };
    registry
        .install_folder(&fixture, &choice)
        .unwrap_or_else(|p| panic!("{p:#?}"));

    let mut server = Server::new().with_extensions_root(&root);
    let read = ask(
        &mut server,
        1,
        "resources/read",
        json!({ "uri": "kentos://extensions/installed" }),
    );
    assert_eq!(read["result"]["ttlMs"], 0, "{read}");
    assert_eq!(read["result"]["cacheScope"], "private");
    let view: Value = serde_json::from_str(
        read["result"]["contents"][0]["text"]
            .as_str()
            .expect("text"),
    )
    .expect("JSON");
    assert_eq!(view["extensions"][0]["id"], id);
    assert!(
        view["contributions"]
            .as_array()
            .is_some_and(|c| !c.is_empty()),
        "{view}"
    );

    let found = ask(&mut server, 2, "server/discover", json!({}));
    assert_eq!(
        found["result"]["capabilities"]["resources"],
        json!({ "subscribe": true })
    );
    assert_eq!(found["result"]["ttlMs"], 3_600_000);
    let ack = ask(
        &mut server,
        3,
        "subscriptions/listen",
        json!({ "notifications": { "toolsListChanged": true,
            "resourceSubscriptions": ["kentos://extensions/installed", "kentos://catalog"] } }),
    );
    assert_eq!(
        ack["method"], "notifications/subscriptions/acknowledged",
        "{ack}"
    );
    assert_eq!(
        ack["params"]["_meta"]["io.modelcontextprotocol/subscriptionId"],
        3
    );
    assert_eq!(
        ack["params"]["notifications"],
        json!({ "resourceSubscriptions": ["kentos://extensions/installed"] }),
        "what is honoured, nothing else"
    );
    assert_eq!(server.notices(), Vec::<Value>::new(), "nothing changed yet");

    // The desktop disables it.
    registry.disable(id).expect("disabled");
    let told = server.notices();
    assert_eq!(
        told,
        vec![
            json!({ "jsonrpc": "2.0", "method": "notifications/resources/updated",
            "params": { "_meta": { "io.modelcontextprotocol/subscriptionId": 3 },
                        "uri": "kentos://extensions/installed" } })
        ]
    );
    assert_eq!(server.notices(), Vec::<Value>::new(), "told once");
    let file = root.join("registry.json");
    let text = std::fs::read_to_string(&file).expect("the registry");
    std::fs::write(&file, format!("{text}\n")).expect("written back");
    assert_eq!(
        server.notices(),
        Vec::<Value>::new(),
        "the same view says nothing"
    );

    assert!(
        server
            .handle(
                &json!({ "jsonrpc": "2.0", "method": "notifications/cancelled",
                "params": { "requestId": 3, "reason": "bitti" } })
            )
            .is_none()
    );
    registry.enable(id).expect("enabled");
    assert_eq!(
        server.notices(),
        Vec::<Value>::new(),
        "a cancelled stream hears nothing"
    );

    // A legacy client: told only after its handshake, without _meta; another resource cannot be watched.
    let mut old = Server::new().with_extensions_root(&root);
    old.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": { "protocolVersion": "2025-11-25", "capabilities": {} } }))
        .expect("an answer");
    let refused = old
        .handle(
            &json!({ "jsonrpc": "2.0", "id": 2, "method": "resources/subscribe",
            "params": { "uri": "kentos://catalog" } }),
        )
        .expect("an answer");
    assert_eq!(refused["error"]["code"], -32602);
    let subscribed = old
        .handle(
            &json!({ "jsonrpc": "2.0", "id": 3, "method": "resources/subscribe",
            "params": { "uri": "kentos://extensions/installed" } }),
        )
        .expect("an answer");
    assert_eq!(subscribed["result"], json!({}));
    old.handle(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    registry.disable(id).expect("disabled");
    assert_eq!(
        old.notices(),
        vec![
            json!({ "jsonrpc": "2.0", "method": "notifications/resources/updated",
            "params": { "uri": "kentos://extensions/installed" } })
        ]
    );
    let listen = old
        .handle(
            &json!({ "jsonrpc": "2.0", "id": 4, "method": "subscriptions/listen", "params": {} }),
        )
        .expect("an answer");
    assert_eq!(
        listen["error"]["code"], -32601,
        "2026-07-28's, not a legacy client's"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_legacy_client_shakes_hands_and_is_served_without_meta() {
    let mut server = Server::new();
    let hello = server
        .handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "eski", "version": "1" } } }))
        .expect("an answer");
    assert_eq!(hello["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(hello["result"]["serverInfo"]["name"], "kentos-mcp");
    assert!(hello["result"]["capabilities"]["tools"].is_object());
    // A version it does not know gets the newest legacy one.
    let mut other = Server::new();
    let newest = other
        .handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2024-01-01" } }))
        .expect("an answer");
    assert_eq!(newest["result"]["protocolVersion"], LEGACY[0]);

    assert!(
        server
            .handle(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
            .is_none(),
        "a notification has no answer"
    );
    let listed = server
        .handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }))
        .expect("an answer");
    assert!(
        listed["result"]["tools"]
            .as_array()
            .is_some_and(|t| !t.is_empty())
    );
    assert!(
        listed["result"].get("resultType").is_none(),
        "legacy results as legacy clients know them"
    );
    let pong = server
        .handle(&json!({ "jsonrpc": "2.0", "id": 3, "method": "ping" }))
        .expect("an answer");
    assert_eq!(pong["result"], json!({}));
}

#[test]
fn the_catalog_and_the_open_drawings_are_resources() {
    let mut server = Server::new();
    let made = call(
        &mut server,
        "drawing.new",
        json!({ "name": "Kaynak", "srid": 5256 }),
    );
    let drawing = made["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    let listed = ask(&mut server, 1, "resources/list", json!({}));
    let uris: Vec<&str> = listed["result"]["resources"]
        .as_array()
        .expect("resources")
        .iter()
        .filter_map(|r| r["uri"].as_str())
        .collect();
    assert_eq!(
        uris,
        [
            "kentos://session/overview".to_owned(),
            "kentos://catalog/categories".to_owned(),
            "kentos://extensions/installed".to_owned(),
            "kentos://sdk/ai-kek-pack".to_owned(),
            "kentos://sdk/llms.txt".to_owned(),
            "kentos://catalog".to_owned(),
            format!("kentos://drawing/{drawing}")
        ]
    );
    // What an agent writing an extension reads first (docs/adr/8057 §20): the guide, the signatures, an example.
    let sdk = ask(
        &mut server,
        12,
        "resources/read",
        json!({ "uri": "kentos://sdk/ai-kek-pack" }),
    );
    let sdk: Value =
        serde_json::from_str(sdk["result"]["contents"][0]["text"].as_str().expect("text"))
            .expect("JSON");
    assert_eq!(sdk["format"], "kentos.ai-kek-pack");
    assert!(
        sdk["api"]["stub"]
            .as_str()
            .is_some_and(|t| t.contains("class GisAuditFacts:"))
    );
    // What an agent reads first (docs/adr/8056 §5): the drawings in one read, the catalog's parts.
    let overview = ask(
        &mut server,
        10,
        "resources/read",
        json!({ "uri": "kentos://session/overview" }),
    );
    let overview: Value = serde_json::from_str(
        overview["result"]["contents"][0]["text"]
            .as_str()
            .expect("text"),
    )
    .expect("JSON");
    assert_eq!(overview["drawings"][0]["drawing"], drawing.as_str());
    assert_eq!(overview["drawings"][0]["summary"]["name"], "Kaynak");
    assert_eq!(overview["drawings"][0]["doors"][0], "cad.run");
    let parts = ask(
        &mut server,
        11,
        "resources/read",
        json!({ "uri": "kentos://catalog/categories" }),
    );
    assert!(
        parts["result"]["contents"][0]["text"]
            .as_str()
            .is_some_and(|t| t.contains("arch.run"))
    );
    let catalog = ask(
        &mut server,
        2,
        "resources/read",
        json!({ "uri": "kentos://catalog" }),
    );
    let text = catalog["result"]["contents"][0]["text"]
        .as_str()
        .expect("text");
    let parsed: Value = serde_json::from_str(text).expect("JSON");
    assert_eq!(parsed["format"], "kentos.commands");
    let one = ask(
        &mut server,
        3,
        "resources/read",
        json!({ "uri": format!("kentos://drawing/{drawing}") }),
    );
    assert!(
        one["result"]["contents"][0]["text"]
            .as_str()
            .is_some_and(|t| t.contains("Kaynak"))
    );
    let none = ask(
        &mut server,
        4,
        "resources/read",
        json!({ "uri": "kentos://yok" }),
    );
    assert_eq!(none["error"]["code"], -32602);
}

#[test]
fn the_process_speaks_json_lines_on_stdio() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kentos-mcp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the server starts");
    let mut stdin = child.stdin.take().expect("its input");
    let mut lines = BufReader::new(child.stdout.take().expect("its output")).lines();
    let mut send = |message: Value| {
        writeln!(stdin, "{message}").expect("written");
        stdin.flush().expect("flushed");
    };
    send(
        json!({ "jsonrpc": "2.0", "id": 1, "method": "server/discover", "params": { "_meta": meta() } }),
    );
    send(json!({ "jsonrpc": "2.0", "method": "notifications/cancelled", "params": {} }));
    send(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call",
        "params": { "_meta": meta(), "name": "drawing.new", "arguments": { "srid": 5256 } } }));
    let mut read = || -> Value {
        serde_json::from_str(&lines.next().expect("a line").expect("read")).expect("JSON")
    };
    let first = read();
    assert_eq!(first["id"], 1);
    assert_eq!(first["result"]["supportedVersions"][0], MODERN);
    let second = read();
    assert_eq!(second["id"], 2, "the notification had no answer");
    assert_eq!(second["result"]["isError"], false);
    send(json!("bozuk"));
    let broken: Value =
        serde_json::from_str(&lines.next().expect("a line").expect("read")).expect("JSON");
    assert_eq!(broken["error"]["code"], -32600);
    child.kill().expect("stopped");
    let _ = child.wait();
}

#[test]
fn the_servers_tools_need_the_account_the_environment_names() {
    if std::env::var_os("KENTOS_URL").is_some() {
        return; // A developer's own server is named: this test is about none.
    }
    let mut server = Server::new();
    let listed = call(&mut server, "project.list", json!({}));
    assert_eq!(listed["isError"], true);
    assert_eq!(
        listed["structuredContent"]["error"]["code"],
        "not_configured"
    );
    let job = call(
        &mut server,
        "jobs.status",
        json!({ "tenant": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f", "project": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f",
                "job": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f" }),
    );
    assert_eq!(job["structuredContent"]["error"]["code"], "not_configured");
    let shared = call(
        &mut server,
        "project.share",
        json!({ "tenant": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f", "project": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f",
                "userId": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f", "role": "viewer" }),
    );
    assert_eq!(
        shared["structuredContent"]["error"]["code"],
        "not_configured"
    );
}

#[cfg(unix)]
#[test]
fn a_desktop_handle_sends_the_tools_to_the_drawing_on_the_screen() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-masaustu-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let path = dir.join("m.sock");
    let desktop = stand_in_desktop(&path);
    let mut server = Server::new();

    let attached = call(&mut server, "desktop.attach", json!({ "path": path }));
    assert_eq!(attached["isError"], false, "{attached}");
    assert_eq!(attached["structuredContent"]["desktop"]["name"], "Masaüstü");
    let handle = attached["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    assert!(handle.starts_with("desktop-"));

    let summary = call(&mut server, "drawing.summary", json!({ "drawing": handle }));
    let layer = summary["structuredContent"]["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    let written = call(
        &mut server,
        "cad.polygon.create",
        json!({ "drawing": handle, "layerId": layer, "pts": square() }),
    );
    assert_eq!(
        written["structuredContent"]["status"], "completed",
        "{written}"
    );
    let uid = written["structuredContent"]["output"]["uid"]
        .as_str()
        .expect("its id")
        .to_owned();
    let measured = call(
        &mut server,
        "drawing.measure",
        json!({ "drawing": handle, "uid": uid }),
    );
    assert_eq!(measured["structuredContent"]["area"], 250.0);
    let refused = call(
        &mut server,
        "cad.polygon.create",
        json!({ "drawing": handle, "layerId": "yok", "pts": square() }),
    );
    assert_eq!(refused["isError"], true, "the desktop's command refused");
    assert_eq!(
        refused["structuredContent"]["error"]["code"],
        "layer_not_found"
    );

    let saved = call(&mut server, "drawing.save", json!({ "drawing": handle }));
    assert_eq!(
        saved["structuredContent"]["error"]["code"], "desktop_user",
        "the user saves"
    );
    let listed = call(&mut server, "drawing.list", json!({}));
    assert_eq!(listed["structuredContent"]["drawings"][0]["desktop"], true);
    let closed = call(&mut server, "drawing.close", json!({ "drawing": handle }));
    assert_eq!(closed["structuredContent"]["detached"], true);
    let gone = call(&mut server, "drawing.summary", json!({ "drawing": handle }));
    assert_eq!(
        gone["structuredContent"]["error"]["code"],
        "unknown_drawing"
    );
    desktop.join().expect("the stand-in ended");

    let none = call(
        &mut server,
        "desktop.attach",
        json!({ "path": dir.join("yok.sock") }),
    );
    assert_eq!(none["structuredContent"]["error"]["code"], "no_desktop");
    let _ = std::fs::remove_dir_all(dir);
}

/// docs/adr/0802: every KentOS program opens a link of its own beside the others, and `desktop.attach` names the
/// program; none named, kentos-cad's. `path` stands for every program's, and so does `KENTOS_DESKTOP` (the real
/// process, its environment of its own: a runtime folder made here).
#[cfg(unix)]
#[test]
fn desktop_attach_names_the_program_whose_link_it_takes() {
    // Under /tmp, not the temporary folder: a Unix socket's path holds at most 104 bytes on macOS (108 on Linux), and
    // macOS's long default TMPDIR (/var/folders/…/T/) put `…/kentos-cad/masaustu-harita.sock` past it.
    let base = std::path::Path::new("/tmp").join(format!("kmcp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let folder = base.join("kentos-cad");
    std::fs::create_dir_all(&folder).expect("a folder");
    named_link(&folder.join("masaustu.sock"), "kentos-cad'in çizimi", 1);
    named_link(
        &folder.join("masaustu-harita.sock"),
        "KentOS Harita'nın çizimi",
        2,
    );

    // In the process: a program it does not know is refused; a path wins, the refusal says where to open it.
    let mut server = Server::new();
    let unknown = call(&mut server, "desktop.attach", json!({ "program": "detay" }));
    assert_eq!(unknown["isError"], true);
    assert_eq!(
        unknown["structuredContent"]["error"]["code"],
        "invalid_input"
    );
    let message = unknown["structuredContent"]["error"]["message"]
        .as_str()
        .expect("why");
    assert!(
        message.contains("mimari") && message.contains("cbs"),
        "{message}"
    );
    let none = call(
        &mut server,
        "desktop.attach",
        json!({ "program": "mimari", "path": folder.join("yok.sock") }),
    );
    assert_eq!(none["structuredContent"]["error"]["code"], "no_desktop");
    let message = none["structuredContent"]["error"]["message"]
        .as_str()
        .expect("why");
    assert!(
        message.contains("yok.sock") && message.contains("KentOS Mimari'de Python sekmesinden"),
        "{message}"
    );
    // The tool says it takes a program, one of the four.
    let listed = ask(&mut server, 2, "tools/list", json!({}));
    let attach = listed["result"]["tools"]
        .as_array()
        .and_then(|t| t.iter().find(|t| t["name"] == "desktop.attach"))
        .expect("the tool")
        .clone();
    assert_eq!(
        attach["inputSchema"]["properties"]["program"]["enum"],
        json!(["mimari", "harita", "cbs", "yol"])
    );

    // The real process in a runtime folder of its own.
    let run = |desktop: Option<&std::path::Path>, calls: &[Value]| -> Vec<Value> {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kentos-mcp"));
        command
            .env("XDG_RUNTIME_DIR", &base)
            .env_remove("KENTOS_DESKTOP")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(path) = desktop {
            command.env("KENTOS_DESKTOP", path);
        }
        let mut child = command.spawn().expect("the server starts");
        let mut stdin = child.stdin.take().expect("its input");
        let mut lines = BufReader::new(child.stdout.take().expect("its output")).lines();
        let mut out = Vec::new();
        for (i, arguments) in calls.iter().enumerate() {
            let request = json!({ "jsonrpc": "2.0", "id": i + 1, "method": "tools/call",
                "params": { "_meta": meta(), "name": "desktop.attach", "arguments": arguments } });
            writeln!(stdin, "{request}").expect("written");
            stdin.flush().expect("flushed");
            let line = lines.next().expect("a line").expect("read");
            let answer: Value = serde_json::from_str(&line).expect("JSON");
            assert_eq!(answer["id"], i + 1);
            out.push(answer["result"].clone());
        }
        child.kill().expect("stopped");
        let _ = child.wait();
        out
    };
    let answers = run(
        None,
        &[
            json!({}),
            json!({ "program": "harita" }),
            json!({ "program": "cbs" }),
        ],
    );
    assert_eq!(answers[0]["isError"], false, "{}", answers[0]);
    assert_eq!(
        answers[0]["structuredContent"]["desktop"]["name"], "kentos-cad'in çizimi",
        "none named: kentos-cad's"
    );
    assert_eq!(answers[1]["isError"], false, "{}", answers[1]);
    assert_eq!(
        answers[1]["structuredContent"]["desktop"]["name"],
        "KentOS Harita'nın çizimi"
    );
    // KentOS GIS's link is not open: the refusal names its socket and where to open it.
    assert_eq!(
        answers[2]["structuredContent"]["error"]["code"],
        "no_desktop"
    );
    let message = answers[2]["structuredContent"]["error"]["message"]
        .as_str()
        .expect("why");
    assert!(
        message.contains(&folder.join("masaustu-cbs.sock").display().to_string())
            && message.contains("KentOS GIS'te Python sekmesinden"),
        "{message}"
    );
    // KENTOS_DESKTOP stands for every program's link.
    let harita = folder.join("masaustu-harita.sock");
    let answers = run(Some(&harita), &[json!({ "program": "cbs" })]);
    assert_eq!(
        answers[0]["structuredContent"]["desktop"]["name"], "KentOS Harita'nın çizimi",
        "{}",
        answers[0]
    );
    let _ = std::fs::remove_dir_all(base);
}

/// The protocol through MCP (docs/adr/0253): a command's summary and its
/// stamps, a request sent again, what a call expects, a job, the journal.
#[test]
fn a_model_writes_by_the_protocol_with_requests_stamps_jobs_and_a_journal() {
    let mut server = Server::new();
    let made = call(&mut server, "drawing.new", json!({ "srid": 5256 }));
    let handle = made["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    let layer = made["structuredContent"]["summary"]["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    let args =
        json!({ "drawing": handle, "layerId": layer, "pts": square(), "requestId": "model:1" });
    let first = call(&mut server, "cad.polygon.create", args.clone());
    assert_eq!(first["isError"], false, "{first}");
    let answer = &first["structuredContent"];
    let uid = answer["output"]["uid"].as_str().expect("a uid").to_owned();
    assert_eq!(answer["summary"]["added"], json!([uid.clone()]));
    let stamp = answer["summary"]["stamps"]["objects"][&uid]
        .as_str()
        .expect("a stamp")
        .to_owned();
    // Sent again: the same answer, written once.
    let again = call(&mut server, "cad.polygon.create", args);
    assert_eq!(again["structuredContent"]["replayed"], true);
    let summary = call(&mut server, "drawing.summary", json!({ "drawing": handle }));
    assert_eq!(summary["structuredContent"]["objects"], 1);
    // A stale stamp writes nothing and names its object.
    let moved = call(
        &mut server,
        "cad.entities.transform",
        json!({ "drawing": handle, "uids": [uid], "transform": { "kind": "move", "dx": 1.0, "dy": 0.0 },
                "expected": { "objects": { uid.clone(): stamp.clone() } } }),
    );
    assert_eq!(moved["isError"], false, "{moved}");
    let stale = call(
        &mut server,
        "cad.entities.delete",
        json!({ "drawing": handle, "uids": [uid], "expected": { "objects": { uid.clone(): stamp } } }),
    );
    assert_eq!(stale["isError"], true);
    assert_eq!(stale["structuredContent"]["error"]["code"], "stale_state");
    assert_eq!(
        stale["structuredContent"]["error"]["uids"],
        json!([uid.clone()])
    );
    assert_eq!(stale["structuredContent"]["error"]["retryable"], true);
    // A job.
    let started = call(
        &mut server,
        "drawing.job.start",
        json!({ "drawing": handle, "command": "cad.entities.transform",
                "input": { "uids": [uid], "transform": { "kind": "move", "dx": 1.0, "dy": 0.0 } } }),
    );
    let id = started["structuredContent"]["id"]
        .as_str()
        .expect("a job")
        .to_owned();
    let done = call(
        &mut server,
        "drawing.job.wait",
        json!({ "drawing": handle, "id": id }),
    );
    assert_eq!(done["structuredContent"]["phase"], "done", "{done}");
    let late = call(
        &mut server,
        "drawing.job.cancel",
        json!({ "drawing": handle, "id": id }),
    );
    assert_eq!(
        late["structuredContent"]["error"]["code"],
        "already_committed"
    );
    // The journal, replayed on a new drawing.
    let journal = call(&mut server, "drawing.journal", json!({ "drawing": handle }));
    let calls = journal["structuredContent"]["calls"]
        .as_array()
        .expect("rows")
        .len();
    assert!(calls >= 3, "{journal}");
    let other = call(&mut server, "drawing.new", json!({ "srid": 5256 }));
    let other = other["structuredContent"]["drawing"]
        .as_str()
        .expect("a handle")
        .to_owned();
    let report = call(
        &mut server,
        "drawing.replay",
        json!({ "drawing": other, "journal": journal["structuredContent"] }),
    );
    assert_eq!(report["structuredContent"]["failed"], 0, "{report}");
    assert!(
        report["structuredContent"]["same"]
            .as_u64()
            .is_some_and(|n| n >= 3)
    );
}
