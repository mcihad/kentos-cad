//! The MCP server end to end (docs/adr/0133): a modern client's requests
//! with their `_meta`, a legacy client's handshake, the tools on a drawing
//! (a polygon planned, written, measured, saved and read back), the
//! refusals a model can act on, the resources, and the real process on stdio.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use crate::drawing_layer;
use kentos_mcp::{LEGACY, MODERN, Server};
use kentos_num::hypot;
use serde_json::{Value, json};

// The tests by topic (plan/bakim.md BK-40).
mod blocks;
mod drawing;
mod libraries;
mod project;
mod protocol;

fn meta() -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": MODERN,
        "io.modelcontextprotocol/clientInfo": { "name": "test", "version": "1" },
        "io.modelcontextprotocol/clientCapabilities": {}
    })
}

/// A modern request's answer.
fn ask(server: &mut Server, id: u64, method: &str, mut params: Value) -> Value {
    params["_meta"] = meta();
    server
        .handle(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))
        .expect("an answer")
}

/// A tool call's result.
fn call(server: &mut Server, name: &str, arguments: Value) -> Value {
    let answer = ask(
        server,
        7,
        "tools/call",
        json!({ "name": name, "arguments": arguments }),
    );
    assert_eq!(answer["result"]["resultType"], "complete", "{answer}");
    answer["result"].clone()
}

fn square() -> Value {
    json!([
        {"x": 423500.0, "y": 4512300.0},
        {"x": 423520.0, "y": 4512300.0},
        {"x": 423520.0, "y": 4512312.5},
        {"x": 423500.0, "y": 4512312.5}
    ])
}

/// A stand-in for the desktop's agents' link: a Unix socket answering on a
/// headless drawing as the desktop answers on its open one.
#[cfg(unix)]
fn stand_in_desktop(path: &std::path::Path) -> std::thread::JoinHandle<()> {
    use kentos_headless::{NewDrawing, Op, Session};
    use std::os::unix::net::UnixListener;
    let listener = UnixListener::bind(path).expect("the socket");
    std::thread::spawn(move || {
        let mut session = Session::new(&NewDrawing {
            name: "Masaüstü".into(),
            srid: 5256,
            plot_scale: 1000.0,
            workspace: kentos_commands::Workspace::Cad,
            drawing_font: kentos_commands::DrawingFont::Barlow,
            province: None,
            drawing_unit: None,
            annotation: None,
            cad_work: None,
            heights: None,
        })
        .expect("a drawing");
        let (stream, _) = listener.accept().expect("a connection");
        let mut writer = stream.try_clone().expect("its writer");
        for line in BufReader::new(stream).lines() {
            let Ok(line) = line else { break };
            let request: Value = serde_json::from_str(&line).expect("JSON");
            let params = &request["params"];
            let result = match request["method"].as_str().unwrap_or_default() {
                "hello" => Ok(json!({ "name": "Masaüstü", "objects": session.document().len() })),
                "summary" => Ok(session.summary()),
                "layers" => Ok(serde_json::to_value(session.layers()).expect("layers")),
                "measure" => session
                    .measure(params["uid"].as_str().unwrap_or_default())
                    .map(|m| serde_json::to_value(m).expect("a measure")),
                "run" => session.run(
                    params["command"].as_str().unwrap_or_default(),
                    None,
                    Op::parse(params["op"].as_str().unwrap_or("execute")).expect("op"),
                    params["input"].clone(),
                ),
                // The protocol's call (docs/adr/0253), as the desktop's agent link answers it.
                "call" => session.call(params.clone()),
                other => panic!("{other}"),
            };
            let answer = match result {
                Ok(r) => json!({ "id": request["id"], "ok": true, "result": r }),
                Err(e) => {
                    json!({ "id": request["id"], "ok": false, "code": e.code, "message": e.message })
                }
            };
            writeln!(writer, "{answer}").expect("answered");
        }
    })
}

/// A program's link standing in for it (docs/adr/0802): every connection's `hello` answered with `name`, for
/// `connections` connections, each on a thread of its own while it lasts.
#[cfg(unix)]
fn named_link(path: &std::path::Path, name: &'static str, connections: usize) {
    use std::os::unix::net::UnixListener;
    let listener = UnixListener::bind(path).expect("the socket");
    std::thread::spawn(move || {
        for _ in 0..connections {
            let Ok((stream, _)) = listener.accept() else {
                return;
            };
            std::thread::spawn(move || {
                let mut writer = stream.try_clone().expect("its writer");
                for line in BufReader::new(stream).lines() {
                    let Ok(line) = line else { break };
                    let request: Value = serde_json::from_str(&line).expect("JSON");
                    let answer = match request["method"].as_str() {
                        Some("hello") => json!({ "id": request["id"], "ok": true,
                            "result": { "name": name, "document": 1, "objects": 0 } }),
                        _ => {
                            json!({ "id": request["id"], "ok": false, "code": "unknown_method", "message": "?" })
                        }
                    };
                    if writeln!(writer, "{answer}").is_err() {
                        break;
                    }
                }
            });
        }
    });
}
