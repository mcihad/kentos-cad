//! What a package leaves out (docs/adr/0596 §3): an object named in `leaveOut` keeps its link as it is and its file is
//! not copied; a name the drawing does not have is refused with its place; a bound layer's source is neither copied nor
//! embedded, and asking for it is refused before anything is written.

use super::*;

const FIRST: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3000";
const SECOND: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3001";

/// A drawing in `work` with two linked pictures: one file under two names.
fn with_pictures(work: &std::path::Path) -> Session {
    let logo =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/interaction/v1/logo.png");
    let mut snapshot =
        serde_json::to_value(new_drawing().document().to_snapshot_v2()).expect("json");
    let layer = snapshot["activeLayer"].clone();
    for (id, uid, file) in [(100, FIRST, "a.png"), (101, SECOND, "b.png")] {
        std::fs::copy(&logo, work.join(file)).expect("copied");
        snapshot["entities"]
            .as_array_mut()
            .expect("entities")
            .push(json!({
            "kind": "image", "id": id, "layerId": layer, "attrs": {}, "p": { "x": 0.0, "y": 0.0 },
            "width": 10.0, "height": 10.0, "rotation": 0.0, "file": file }));
        snapshot["uids"]
            .as_array_mut()
            .expect("uids")
            .push(json!(uid));
    }
    let typed: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_value(snapshot).expect("a snapshot");
    let project = work.join("proje.kcad");
    std::fs::write(
        &project,
        kentos_kcad::encode_verified(&typed).expect("encoded"),
    )
    .expect("written");
    Session::open(&project).expect("opens")
}

fn package(s: &mut Session, work: &std::path::Path, op: &str, extra: Value) -> Value {
    let mut input = json!({ "path": work.join("paket").display().to_string(),
                            "from": work.display().to_string() });
    for (k, v) in extra.as_object().expect("fields") {
        input[k] = v.clone();
    }
    s.call(json!({ "command": "file.package", "op": op, "input": input }))
        .expect("answers")
}

#[test]
fn a_picture_left_out_is_not_copied_and_the_other_is() {
    let work = scratch("package-leave");
    let mut s = with_pictures(&work);
    let done = package(&mut s, &work, "execute", json!({ "leaveOut": [FIRST] }));
    assert_eq!(done["status"], "completed", "{done}");
    let files: Vec<&str> = done["output"]["files"]
        .as_array()
        .expect("files")
        .iter()
        .filter_map(|f| f["path"].as_str())
        .collect();
    assert_eq!(files, ["veri/b.png"]);
    let left = &done["output"]["left"][0];
    assert_eq!(
        (
            left["why"].as_str(),
            left["at"].as_str(),
            left["path"].as_str()
        ),
        (Some("excluded"), Some(FIRST), Some("a.png")),
        "{done}"
    );
    assert!(!work.join("paket/veri/a.png").exists());
    let _ = std::fs::remove_dir_all(work);
}

#[test]
fn what_the_package_cannot_do_is_refused_with_its_place() {
    let work = scratch("package-leave-refused");
    let mut s = with_pictures(&work);
    let unknown = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3999";
    for (extra, path) in [
        (json!({ "leaveOut": [unknown] }), "leaveOut[0]"),
        (json!({ "leaveOut": [SECOND, "xref:plan"] }), "leaveOut[1]"),
        (json!({ "geopackages": "copy" }), "geopackages"),
        (json!({ "databases": "embed" }), "databases"),
    ] {
        let refused = package(&mut s, &work, "execute", extra.clone());
        assert_eq!(refused["status"], "failed", "{extra}: {refused}");
        assert_eq!(refused["error"]["path"], path, "{extra}: {refused}");
    }
    // Kept, as every bound link is: the same package.
    let kept = package(
        &mut s,
        &work,
        "plan",
        json!({ "geopackages": "keep", "databases": "keep" }),
    );
    assert_eq!(kept["status"], "completed", "{kept}");
    assert!(!work.join("paket").exists());
    let _ = std::fs::remove_dir_all(work);
}
