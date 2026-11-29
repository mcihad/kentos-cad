//! Real MCP host: an agent makes Ruhsat takımı (docs/adr/8037) with `cad.sheets.permit`: the künye written first, the
//! set's sheets numbered on UP-01 on A3, and the particulars still missing said; an unknown building is refused.
use crate::called as call;
use kentos_mcp::Server;
use serde_json::json;

#[test]
fn an_agent_makes_the_permit_set() {
    let p = |x: f64, y: f64| json!({"x": x, "y": y});
    let doc = json!({"format":"kentos.document","version":1,"name":"Ruhsat",
    "settings":{"srid":0,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"deg","plotScale":100.0,
                "workspace":"cad","arch":{"levels":[
                    {"id":"zemin","name":"Zemin kat","elevation":0.0,"height":3.0},
                    {"id":"kat-1","name":"1. kat","elevation":3.0,"height":3.0}]}},
    "origin":{"x":0.0,"y":0.0},
    "layers":[{"id":"plan","name":"Plan","type":"layer","visible":true,"locked":false,"expanded":true,
               "style":{"color":"fg","lineType":"continuous","lineWeight":0.25},"children":[]}],
    "activeLayer":"plan","styles":{"items":[],"categories":[]},"entities":[]});
    let dir = std::env::temp_dir().join(format!("kentos-mcp-permit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("ruhsat.json");
    std::fs::write(&source, doc.to_string()).unwrap();
    let mut server = Server::new();
    let opened = call(&mut server, "drawing.open", json!({"path":source}));
    assert_eq!(opened["isError"], false, "{opened}");
    let drawing = opened["structuredContent"]["drawing"].clone();
    let ring = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 8.0), p(0.0, 8.0)];
    let walls = call(
        &mut server,
        "cad.walls.create",
        json!({"drawing":drawing,"layerId":"plan","walls":[
            {"pts":ring,"closed":true,"width":0.2,"arch":{"level":"zemin"}},
            {"pts":ring,"closed":true,"width":0.2,"arch":{"level":"kat-1"}}]}),
    );
    assert_eq!(walls["isError"], false, "{walls}");
    let made = call(
        &mut server,
        "cad.sheets.permit",
        json!({"drawing":drawing,"values":[{"name":"ada","text":"112"},{"name":"parsel","text":"7"}]}),
    );
    assert_eq!(made["isError"], false, "{made}");
    let output = &made["structuredContent"]["output"];
    assert_eq!(output["paper"], "a3", "{output}");
    let numbers: Vec<&str> = output["sheets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["number"].as_str().unwrap())
        .collect();
    assert_eq!(numbers, ["UP-01", "UP-02", "UP-03", "UP-04"]);
    assert_eq!(output["sheets"][3]["title"], "1. kat planı");
    let missing = output["missing"].as_array().unwrap();
    assert!(
        missing.iter().all(|m| m != "Ada" && m != "Parsel"),
        "{output}"
    );
    let refused = call(
        &mut server,
        "cad.sheets.permit",
        json!({"drawing":drawing,"building":"yok"}),
    );
    assert_eq!(
        refused["structuredContent"]["error"]["code"], "building_not_found",
        "{refused}"
    );
    let _ = std::fs::remove_dir_all(dir);
}
