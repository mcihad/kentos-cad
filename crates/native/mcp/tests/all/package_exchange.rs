//! The delivery package's open file through a real AI host (docs/adr/2780): the blocks sample
//! (fixtures/exchange/v1/devir-blok.json) opened as a .kcad file over MCP and packed with DXF. The package holds the
//! file and the report under `devir/`; its matrix keeps the block and the table and loses the relation (ADR 2380's
//! table), as `paket.json` says too. A format KentOS no longer writes is refused.
use crate::call;
use kentos_mcp::Server;
use serde_json::{Value, json};

#[test]
fn the_package_carries_the_open_files_and_their_matrix_over_mcp() {
    let snapshot: kentos_commands::DocumentSnapshotV2 = serde_json::from_str(include_str!(
        "../../../../../fixtures/exchange/v1/devir-blok.json"
    ))
    .unwrap();
    let dir = std::env::temp_dir().join(format!("kentos-package-exchange-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("blok.kcad");
    std::fs::write(&path, kentos_kcad::encode(&snapshot).unwrap()).unwrap();
    let mut server = Server::new();
    let opened = call(&mut server, "drawing.open", json!({"path": path}));
    assert_eq!(opened["isError"], false, "{opened}");
    let drawing = opened["structuredContent"]["drawing"].clone();
    let out = dir.join("teslim");
    let r = call(
        &mut server,
        "file.package",
        json!({"drawing": drawing, "path": out, "name": "blok", "exchange": {"formats": ["dxf"]}}),
    );
    assert_eq!(r["isError"], false, "{r}");
    for file in ["devir/blok.dxf", "devir/devir-raporu.csv"] {
        assert!(out.join(file).is_file(), "{file}");
    }
    let rows = r["structuredContent"]["output"]["exchange"]["rows"]
        .as_array()
        .unwrap()
        .clone();
    let state = |aspect: &str| {
        rows.iter().find(|x| x["aspect"] == aspect).unwrap()["cells"][0]["state"].clone()
    };
    assert_eq!(state("blocks"), "kept");
    assert_eq!(state("tables"), "kept");
    assert_eq!(state("relations"), "lost");
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(out.join("paket.json")).unwrap()).unwrap();
    assert_eq!(manifest["exchange"]["rows"], json!(rows));
    let refused = call(
        &mut server,
        "file.package",
        json!({"drawing": drawing, "path": dir.join("baska"), "name": "blok", "exchange": {"formats": ["gpkg"]}}),
    );
    assert_eq!(refused["isError"], true, "{refused}");
    assert!(!dir.join("baska").exists());
    let _ = std::fs::remove_dir_all(dir);
}
