//! A new line, polyline and area with Zs through the MCP host (docs/adr/9407 §1, decision 35): an agent gives each
//! point its `z` to the same commands the drawing tools run, and the drawing holds them; a list some of whose points
//! have a `z` and some none is refused with the command's own message, nothing written. Expected values are worked out
//! by hand.
use crate::called as call;
use kentos_mcp::Server;
use serde_json::{Value, json};

/// A CAD drawing with one layer, opened on the host.
fn opened(server: &mut Server) -> Value {
    let doc = json!({"format":"kentos.document","version":1,"name":"Z'li çizim",
        "settings":{"srid":5256,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad",
                    "plotScale":1000.0,"workspace":"cad"},
        "origin":{"x":487000.0,"y":4420000.0},
        "layers":[{"id":"yapi","name":"Yapı","type":"layer","visible":true,"locked":false,"expanded":true,
                   "style":{"color":"fg","lineType":"continuous","lineWeight":0.25},"children":[]}],
        "activeLayer":"yapi","entities":[],"styles":{"items":[],"categories":[]}});
    let dir = std::env::temp_dir().join(format!("kentos-mcp-new-zs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("z.json");
    std::fs::write(&source, doc.to_string()).unwrap();
    call(server, "drawing.open", json!({"path":source}))["structuredContent"]["drawing"].clone()
}

/// The drawing's objects' points' Zs, in the drawing's order: a line's ends, a path's vertices.
fn zs(server: &mut Server, drawing: &Value) -> Vec<Vec<Value>> {
    let items =
        call(server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"]
            .clone();
    items
        .as_array()
        .expect("the objects")
        .iter()
        .map(|item| &item["entity"])
        .map(|e| match e["kind"].as_str() {
            Some("line") => vec![e["a"]["z"].clone(), e["b"]["z"].clone()],
            _ => e["pts"]
                .as_array()
                .expect("points")
                .iter()
                .map(|p| p["z"].clone())
                .collect(),
        })
        .collect()
}

#[test]
fn an_agent_draws_a_line_a_polyline_and_an_area_with_zs() {
    let mut server = Server::new();
    let drawing = opened(&mut server);
    let line = call(
        &mut server,
        "cad.line.create",
        json!({"drawing":drawing,"layerId":"yapi",
               "a":{"x":487010.0,"y":4420010.0,"z":12.5},"b":{"x":487030.0,"y":4420022.5,"z":3.25}}),
    );
    assert_eq!(line["isError"], false, "{line}");
    let polyline = call(
        &mut server,
        "cad.polyline.create",
        json!({"drawing":drawing,"layerId":"yapi","pts":[
            {"x":487000.0,"y":4420000.0,"z":1.5},{"x":487020.0,"y":4420000.0,"z":0.0},
            {"x":487020.0,"y":4420012.5,"z":-2.0}]}),
    );
    assert_eq!(polyline["isError"], false, "{polyline}");
    let area = call(
        &mut server,
        "cad.polygon.create",
        json!({"drawing":drawing,"layerId":"yapi","pts":[
            {"x":487000.0,"y":4420000.0,"z":10.0},{"x":487040.0,"y":4420000.0,"z":10.0},
            {"x":487040.0,"y":4420030.0,"z":12.0}]}),
    );
    assert_eq!(area["isError"], false, "{area}");
    assert_eq!(
        zs(&mut server, &drawing),
        [
            vec![json!(12.5), json!(3.25)],
            vec![json!(1.5), json!(0.0), json!(-2.0)],
            vec![json!(10.0), json!(10.0), json!(12.0)],
        ]
    );
    // One point without a `z` among points with one: the command's refusal, nothing written.
    let mixed = call(
        &mut server,
        "cad.polyline.create",
        json!({"drawing":drawing,"layerId":"yapi","pts":[
            {"x":487000.0,"y":4420000.0,"z":1.5},{"x":487020.0,"y":4420000.0}]}),
    );
    assert_eq!(mixed["isError"], true, "{mixed}");
    let error = &mixed["structuredContent"]["error"];
    assert_eq!(error["code"], "invalid_input", "{mixed}");
    assert_eq!(error["path"], "pts[1].z", "{mixed}");
    assert_eq!(
        error["message"],
        "2. noktanın z'si yok, ilk noktanınki var: yeni nesnenin ya her noktası z taşır ya hiçbiri. Eksik z'leri verin ya da hepsini kaldırın."
    );
    assert_eq!(zs(&mut server, &drawing).len(), 3);
}
