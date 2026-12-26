//! A project opened from its delivery package finds its grids there, through a real AI host (docs/adr/3580). The
//! open-files sample (fixtures/exchange/v1/devir.json), its heights orthometric on a geoid model of its own (TG-20 with
//! its
//! last node moved a millimetre, so no other run holds it) and a datum choice shifting by the Türkiye NTv2 grid, is
//! packed over MCP with both grids in the device's library. With the library empty: the project file alone names
//! both missing; the package's file finds both in `izgaralar/` (its SHA-256 checked), the library left unwritten.
use kentos_mcp::{MODERN, Server};
use serde_json::{Value, json};

#[path = "../../headless/tests/support/drawing_file.rs"]
mod drawing_file;

fn call(s: &mut Server, name: &str, args: Value) -> Value {
    let args = drawing_file::with_files(args);
    s.handle(&json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":args,"_meta":{"io.modelcontextprotocol/protocolVersion":MODERN,"io.modelcontextprotocol/clientInfo":{"name":"package-grids-found-test","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}}}})).unwrap()["result"].clone()
}

fn hex(bytes: &[u8]) -> String {
    kentos_commands::encoding::sha256_hex(bytes)
}

/// The places opening found the drawing's grids, by kind.
fn places(opened: &Value) -> Vec<(String, String)> {
    opened["structuredContent"]["summary"]["grids"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|g| {
                    (
                        g["kind"].as_str().unwrap().to_owned(),
                        g["place"].as_str().unwrap().to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_package_s_grids_are_found_when_it_is_opened_over_mcp() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir =
        std::env::temp_dir().join(format!("kentos-package-grids-found-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (library, empty) = (dir.join("izgara"), dir.join("bos"));
    std::fs::create_dir_all(&library).unwrap();
    std::fs::create_dir_all(&empty).unwrap();
    let mut geoid_bytes = std::fs::read(root.join("fixtures/geoid/v1/tg.gtx")).unwrap();
    let n = geoid_bytes.len();
    let last = f32::from_be_bytes(geoid_bytes[n - 4..].try_into().unwrap()) + 0.001;
    geoid_bytes[n - 4..].copy_from_slice(&last.to_be_bytes());
    let ntv2_bytes = std::fs::read(root.join("fixtures/geodesy/v1/ntv2/tr.gsb")).unwrap();
    let (geoid, ntv2) = (hex(&geoid_bytes), hex(&ntv2_bytes));
    std::fs::write(library.join(format!("{geoid}.gtx")), &geoid_bytes).unwrap();
    std::fs::write(library.join(format!("{ntv2}.gsb")), &ntv2_bytes).unwrap();
    // This binary's one test: the library is read where every host reads it, KENTOS_GRID_DIR.
    unsafe { std::env::set_var("KENTOS_GRID_DIR", &library) };
    let mut drawing: Value =
        serde_json::from_str(include_str!("../../../../fixtures/exchange/v1/devir.json")).unwrap();
    drawing["settings"]["heights"] = json!({ "kind": "orthometric", "verticalSrid": 5775, "geoid": { "name": "TG-20 (paket)", "sha256": geoid } });
    drawing["settings"]["datumTransforms"] = json!([{ "from": "ED50", "to": "TUREF", "name": "Bölge 7", "grid": { "id": ntv2, "file": "tr.gsb", "size": ntv2_bytes.len() } }]);
    let snapshot: kentos_commands::DocumentSnapshotV2 = serde_json::from_value(drawing).unwrap();
    let path = dir.join("ada.dxf");
    std::fs::write(&path, kentos_kcad::encode(&snapshot).unwrap()).unwrap();
    let mut server = Server::new();
    let opened = call(&mut server, "drawing.open", json!({"path": path}));
    assert_eq!(opened["isError"], false, "{opened}");
    assert_eq!(
        places(&opened),
        [
            ("ntv2".into(), "library".into()),
            ("geoid".into(), "library".into())
        ]
    );
    let out = dir.join("teslim");
    let r = call(
        &mut server,
        "file.package",
        json!({"drawing": opened["structuredContent"]["drawing"], "path": out, "name": "ada"}),
    );
    assert_eq!(r["isError"], false, "{r}");
    // Another machine: its library holds neither.
    unsafe { std::env::set_var("KENTOS_GRID_DIR", &empty) };
    // The project file alone: both missing.
    let alone = dir.join("tek");
    std::fs::create_dir_all(&alone).unwrap();
    std::fs::copy(out.join("ada.dwg"), alone.join("ada.dwg")).unwrap();
    let opened = call(
        &mut server,
        "drawing.open",
        json!({"path": alone.join("ada.dwg")}),
    );
    assert_eq!(
        places(&opened),
        [
            ("ntv2".into(), "missing".into()),
            ("geoid".into(), "missing".into())
        ]
    );
    // The package's file: both found beside it.
    let opened = call(
        &mut server,
        "drawing.open",
        json!({"path": out.join("ada.dwg")}),
    );
    assert_eq!(opened["isError"], false, "{opened}");
    assert_eq!(
        places(&opened),
        [
            ("ntv2".into(), "package".into()),
            ("geoid".into(), "package".into())
        ]
    );
    assert_eq!(
        std::fs::read_dir(&empty).unwrap().count(),
        0,
        "the library is not written"
    );
    let _ = std::fs::remove_dir_all(dir);
}
