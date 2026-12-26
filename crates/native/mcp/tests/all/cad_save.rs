//! Real MCP host (docs/adr/9501): an agent saves a drawing as DWG and DXF, opens it again as the same drawing and saves
//! over it; another program's drawing is refused.
use crate::called as call;
use kentos_mcp::Server;
use serde_json::json;

#[test]
fn an_agent_saves_dwg_and_dxf_and_opens_them_as_the_same_drawing() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures");
    let dir = std::env::temp_dir().join(format!("kentos-mcp-cad-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut server = Server::new();
    let opened = call(
        &mut server,
        "drawing.open",
        json!({"path":root.join("kcad/v2/arch-elements.kcad")}),
    );
    assert_eq!(opened["isError"], false, "{opened}");
    let drawing = opened["structuredContent"]["drawing"].clone();
    let items = |server: &mut Server, drawing: &serde_json::Value| {
        call(server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"]
            .clone()
    };
    let was = items(&mut server, &drawing);
    assert!(was.as_array().is_some_and(|a| !a.is_empty()), "{was}");
    for name in ["plan.dwg", "plan.dxf"] {
        let path = dir.join(name);
        let saved = call(
            &mut server,
            "drawing.save",
            json!({"drawing":drawing,"path":path}),
        );
        assert_eq!(saved["isError"], false, "{saved}");
        assert!(saved["structuredContent"]["report"].is_object(), "{saved}");
        let again = call(&mut server, "drawing.open", json!({"path":path}));
        let other = again["structuredContent"]["drawing"].clone();
        assert_eq!(items(&mut server, &other), was, "{name}");
        // Over itself, without a path.
        let over = call(&mut server, "drawing.save", json!({"drawing":other}));
        assert_eq!(over["isError"], false, "{over}");
        assert!(dir.join(format!("{name}.bak")).exists());
    }
    let office = dir.join("ofis.dxf");
    std::fs::copy(root.join("formats/v1/dxf-units/mm.dxf"), &office).unwrap();
    let refused = call(
        &mut server,
        "drawing.save",
        json!({"drawing":drawing,"path":office}),
    );
    assert_eq!(
        refused["structuredContent"]["error"]["code"], "source_overwrite",
        "{refused}"
    );
    let _ = std::fs::remove_dir_all(dir);
}
