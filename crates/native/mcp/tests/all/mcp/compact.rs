//! The profile the program starts with, as an agent draws with it (docs/adr/9520 §6): a drawing it need not name, a
//! plan in one call, its picture, the ready requests, the instructions that say so.

use kentos_mcp::Profile;

use super::*;

fn room() -> Value {
    json!({ "items": [
        { "kind": "wall", "as": "d", "layer": "Duvar", "pts": [[0, 0], [6, 0], [6, 4], [0, 4]], "closed": true, "width": 0.2 },
        { "kind": "door", "layer": "Kapı", "wall": "d", "at": [3, 0], "type": "Kapı 90" },
        { "kind": "space", "layer": "Mahal", "at": [3, 2], "name": "Oda" } ] })
}

#[test]
fn a_plan_is_drawn_in_one_call_without_naming_the_only_drawing_and_looked_at() {
    let mut server = Server::with_profile(Profile::Compact);
    let listed = ask(&mut server, 1, "tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().unwrap().clone();
    let draw = tools.iter().find(|t| t["name"] == "scene.draw").unwrap();
    assert_eq!(
        draw["inputSchema"]["required"],
        json!(["items"]),
        "drawing is not asked for"
    );
    assert!(draw["inputSchema"]["properties"]["drawing"].is_object());

    call(&mut server, "drawing.new", json!({}));
    let done = call(&mut server, "scene.draw", room());
    assert_eq!(done["isError"], false, "{done:#}");
    let said = &done["structuredContent"];
    assert_eq!(
        (&said["written"], &said["added"]),
        (&json!(true), &json!(3)),
        "{said:#}"
    );

    let seen = call(&mut server, "scene.picture", json!({ "side": 500 }));
    assert_eq!(seen["isError"], false, "{seen:#}");
    let picture = &seen["content"][0];
    assert_eq!(
        (&picture["type"], &picture["mimeType"]),
        (&json!("image"), &json!("image/png"))
    );
    assert!(picture["data"].as_str().unwrap().starts_with("iVBORw0KGgo"));
    assert!(
        seen["structuredContent"].get("image").is_none(),
        "its bytes are not words too"
    );
    assert!(seen["content"][1]["text"].as_str().unwrap().len() < 300);

    // Two open: which one is asked, not guessed.
    call(&mut server, "drawing.new", json!({}));
    let which = call(&mut server, "scene.draw", room());
    assert_eq!(which["isError"], true);
    assert_eq!(which["structuredContent"]["error"]["code"], "invalid_input");
}

#[test]
fn the_ready_requests_carry_the_users_words() {
    let mut server = Server::with_profile(Profile::Compact);
    let found = ask(&mut server, 1, "server/discover", json!({}));
    assert!(found["result"]["capabilities"]["prompts"].is_object());
    assert!(
        found["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("scene.draw")
    );
    let listed = ask(&mut server, 2, "prompts/list", json!({}));
    let names: Vec<&str> = listed["result"]["prompts"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p["name"].as_str())
        .collect();
    assert_eq!(names, ["plan-ciz", "cizimi-denetle", "olculendir"]);
    let get = |server: &mut Server, params: Value| ask(server, 3, "prompts/get", params);
    let plan = get(
        &mut server,
        json!({ "name": "plan-ciz", "arguments": { "istek": "10 × 8 m, 2+1 daire" } }),
    );
    let text = plan["result"]["messages"][0]["content"]["text"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        text.contains("10 × 8 m, 2+1 daire") && !text.contains("{istek}"),
        "{text}"
    );
    // A tool a prompt names is one the profile has.
    let listed = ask(&mut server, 4, "tools/list", json!({}));
    let tools = listed["result"]["tools"].to_string();
    for name in ["plan-ciz", "cizimi-denetle", "olculendir"] {
        let said = get(
            &mut server,
            json!({ "name": name, "arguments": { "istek": "x" } }),
        );
        let said = said["result"]["messages"][0]["content"]["text"]
            .as_str()
            .unwrap()
            .to_owned();
        for word in said.split(|c: char| !(c.is_ascii_alphanumeric() || "._".contains(c))) {
            let word = word.trim_matches('.');
            if ["scene.", "drawing.", "audit."]
                .iter()
                .any(|p| word.starts_with(p))
            {
                assert!(
                    tools.contains(&format!("\"name\":\"{word}\"")),
                    "{name}: {word}"
                );
            }
        }
    }
    assert_eq!(
        get(&mut server, json!({ "name": "plan-ciz" }))["error"]["code"],
        -32602
    );
    assert_eq!(
        get(&mut server, json!({ "name": "yok" }))["error"]["code"],
        -32602
    );
}

/// The real process with its link pointed at a stand-in: never at a desktop the user has open.
#[cfg(unix)]
#[test]
fn a_call_with_nothing_open_draws_on_the_desktops_drawing() {
    let dir = std::env::temp_dir().join(format!("kentos-mcp-hizli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let run = |link: &std::path::Path, names: &[(&str, Value)]| -> Vec<Value> {
        let mut child = Command::new(env!("CARGO_BIN_EXE_kentos-mcp"))
            .env("KENTOS_DESKTOP", link)
            .env("XDG_RUNTIME_DIR", &dir)
            .env_remove("KENTOS_MCP_PROFILE")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the server starts");
        let mut stdin = child.stdin.take().expect("its input");
        let mut lines = BufReader::new(child.stdout.take().expect("its output")).lines();
        let mut out = Vec::new();
        for (name, arguments) in names {
            let request = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "_meta": meta(), "name": name, "arguments": arguments } });
            writeln!(stdin, "{request}").expect("written");
            stdin.flush().expect("flushed");
            let line = lines.next().expect("a line").expect("read");
            out.push(serde_json::from_str::<Value>(&line).expect("JSON")["result"].clone());
        }
        child.kill().expect("stopped");
        let _ = child.wait();
        out
    };
    let link = dir.join("m.sock");
    let desktop = stand_in_desktop(&link);
    let answers = run(
        &link,
        &[("scene.draw", room()), ("drawing.summary", json!({}))],
    );
    assert_eq!(
        answers[0]["structuredContent"]["written"], true,
        "{:#}",
        answers[0]
    );
    assert_eq!(
        answers[1]["structuredContent"]["objects"], 3,
        "the same drawing, still attached"
    );
    desktop.join().expect("the stand-in ends with the link");
    // No link and nothing open: what to do is said.
    let none = run(&dir.join("yok.sock"), &[("scene.draw", room())]);
    assert_eq!(none[0]["structuredContent"]["error"]["code"], "no_document");
    assert!(
        none[0]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Ajanlara aç")
    );
    let _ = std::fs::remove_dir_all(dir);
}
