//! Files planned and written, blocks, DXF, GeoPackage and project packages (headless.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

#[test]
fn a_file_is_planned_without_writing_and_written_whole() {
    let dir = scratch("files");
    let mut s = new_drawing();
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    created(
        &s.run("cad.polygon.create", None, Op::Execute, square(&layer))
            .expect("runs"),
    );
    let path = dir.join("cizim.dxf");
    let p = path.display().to_string();
    // The plan says what it would write; nothing is.
    let planned = s
        .call(json!({ "command": "file.export.dxf", "op": "plan", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(planned["status"], "completed", "{planned}");
    assert!(planned["output"]["bytes"].as_u64().is_some_and(|b| b > 0));
    assert_eq!(planned["output"]["objects"], 1);
    assert!(!path.exists());
    // Written: the bytes and the digest are the plan's.
    let written = s
        .call(json!({ "command": "file.export.dxf", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(written["output"]["sha256"], planned["output"]["sha256"]);
    let bytes = std::fs::read(&path).expect("written");
    assert_eq!(
        bytes.len() as u64,
        written["output"]["bytes"].as_u64().expect("bytes")
    );
    assert_eq!(
        kentos_commands::encoding::sha256_hex(&bytes),
        written["output"]["sha256"].as_str().expect("sha256")
    );
    // No temporary file is left beside it.
    let left: Vec<_> = std::fs::read_dir(&dir)
        .expect("lists")
        .filter_map(Result::ok)
        .collect();
    assert_eq!(left.len(), 1);
    // A file there is not written over unless asked; the journal names the file written.
    let again = s
        .call(json!({ "command": "file.export.dxf", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(again["error"]["code"], "file_exists");
    let journal = s.journal();
    let rows = journal["calls"].as_array().expect("rows");
    let row = rows
        .iter()
        .find(|r| r["command"] == "file.export.dxf")
        .expect("a row");
    assert_eq!(row["effects"][0]["path"], p);
    assert_eq!(row["effects"][0]["sha256"], written["output"]["sha256"]);
    // Replayed on another drawing: the file is planned again, not written, and is the same file.
    let before = std::fs::metadata(&path)
        .expect("there")
        .modified()
        .expect("a time");
    let mut other = new_drawing();
    let report = other.replay(journal.clone()).expect("replays");
    let file_row = report["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .find(|r| r["command"] == "file.export.dxf")
        .expect("the file's row")
        .clone();
    assert_eq!(file_row["outcome"], "same", "{report}");
    assert_eq!(
        std::fs::metadata(&path)
            .expect("there")
            .modified()
            .expect("a time"),
        before
    );
    // A drawing that would write another file: it differs; nothing is written.
    let mut changed = new_drawing();
    created(
        &changed
            .run(
                "cad.point.create",
                None,
                Op::Execute,
                json!({ "layerId": layer, "p": { "x": 9.0, "y": 9.0 } }),
            )
            .expect("runs"),
    );
    let report = changed.replay(journal.clone()).expect("replays");
    let file_row = report["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .find(|r| r["command"] == "file.export.dxf")
        .expect("the row")
        .clone();
    assert_eq!(file_row["outcome"], "differs", "{report}");
    // The writes the drawing does not have: refused with their places.
    for (input, code, path) in [
        (json!({ "path": "goreli.dxf" }), "invalid_file_path", "path"),
        (
            json!({ "path": dir.join("yok/a.dxf").display().to_string() }),
            "invalid_file_path",
            "path",
        ),
        (
            json!({ "path": dir.display().to_string() }),
            "invalid_file_path",
            "path",
        ),
        (
            json!({ "path": dir.join("b.dxf").display().to_string(), "layers": ["yok"] }),
            "layer_not_found",
            "layers[0]",
        ),
    ] {
        let a = s
            .call(json!({ "command": "file.export.dxf", "input": input }))
            .expect("answers");
        assert_eq!(
            (a["error"]["code"].as_str(), a["error"]["path"].as_str()),
            (Some(code), Some(path)),
            "{a}"
        );
    }
    // A drawing without sheets has no PDF; a file command cannot go into a change set.
    let pdf = s
        .call(json!({ "command": "file.export.pdf", "input": { "path": dir.join("p.pdf").display().to_string() } }))
        .expect("answers");
    assert_eq!(pdf["error"]["code"], "no_sheets");
    let set = s
        .call(json!({ "command": "cad.changeset.apply", "input": { "steps": [{ "command": "file.export.dxf", "input": { "path": p } }] } }))
        .expect("answers");
    assert_eq!(set["error"]["code"], "side_effect_in_changeset");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A millimetre's detail on real coordinates (plan/cad.md `CAD-DATA-25`,
/// docs/specs/numeric-policy.md §7): a 1 mm square and two 1 mm lines in
/// TUREF / TM33, 4 412 km north. The square measures what its own corners
/// give, worked out here from their differences (exact in float64: the
/// corners are within a factor of two of each other); the trim meets the
/// crossing within a nanometre; a 0.25 mm offset is 0.25 mm; the `.kcad`
/// and the DXF give every coordinate back bit for bit.
#[test]
fn a_millimetre_detail_on_tm_coordinates_survives_measure_edits_and_files() {
    let mut s = new_drawing();
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    let (x, y): (f64, f64) = (487_512.345_678, 4_412_345.678_901);
    let mm: f64 = 0.001;
    let corners = [(x, y), (x + mm, y), (x + mm, y + mm), (x, y + mm)];
    let pts: Vec<Value> = corners
        .iter()
        .map(|(px, py)| json!({ "x": px, "y": py }))
        .collect();
    let square = created(
        &s.run(
            "cad.polygon.create",
            None,
            Op::Execute,
            json!({ "layerId": layer, "pts": pts }),
        )
        .expect("runs"),
    );
    // The sides as float64 holds them: x + 0.001 is the double nearest to it.
    let dx = (x + mm) - x;
    let dy = (y + mm) - y;
    assert!(
        (dx - mm).abs() < 1e-10 && (dy - mm).abs() < 1e-9,
        "{dx} {dy}"
    );
    let m = s.measure(&square).expect("measures");
    let area = m.area.expect("an area");
    assert!(
        (area - dx * dy).abs() <= 1e-18,
        "{area} against {}",
        dx * dy
    );
    let length = m.length.expect("a length");
    assert!((length - 2.0 * (dx + dy)).abs() <= 1e-15, "{length}");

    // Two 1 mm lines crossing 0.5 mm from the corner: the vertical one trimmed at the other.
    let across = created(
        &s.run(
            "cad.line.create",
            None,
            Op::Execute,
            json!({ "layerId": layer, "a": {"x": x, "y": y + 0.0005}, "b": {"x": x + mm, "y": y + 0.0005} }),
        )
        .expect("runs"),
    );
    let up = created(
        &s.run(
            "cad.line.create",
            None,
            Op::Execute,
            json!({ "layerId": layer, "a": {"x": x + 0.0005, "y": y}, "b": {"x": x + 0.0005, "y": y + mm} }),
        )
        .expect("runs"),
    );
    let trimmed = s
        .run(
            "cad.entities.trim",
            None,
            Op::Execute,
            json!({ "boundaries": { "kind": "objects", "uids": [across] },
                    "picks": [{ "uid": up, "at": {"x": x + 0.0005, "y": y + 0.0009} }] }),
        )
        .expect("runs");
    assert_eq!(trimmed["status"], "completed", "{trimmed}");
    let line = s.entity(&up).expect("the line");
    let (bx, by) = (
        line["entity"]["b"]["x"].as_f64().expect("x"),
        line["entity"]["b"]["y"].as_f64().expect("y"),
    );
    assert!(
        (bx - (x + 0.0005)).abs() <= 1e-9 && (by - (y + 0.0005)).abs() <= 1e-9,
        "{bx} {by}"
    );

    // Saved and opened again: every number is the same float64.
    let bytes = s.to_bytes().expect("saves");
    let again = Session::from_bytes(&bytes).expect("opens");
    for uid in [&square, &across, &up] {
        assert_eq!(
            again.entity(uid).expect("there"),
            s.entity(uid).expect("there"),
            "{uid}"
        );
    }

    // As a DXF and read back: the shortest decimal that gives the double back.
    let dir = scratch("large-coordinates");
    let path = dir.join("milimetre.dxf");
    s.export_dxf(&path).expect("writes");
    let read = kentos_formats::dxf::read(
        &std::fs::read(&path).expect("the file"),
        &kentos_commands::DxfReadOptions::default(),
    )
    .expect("reads");
    let back = read
        .entities
        .iter()
        .find_map(|e| match e {
            kentos_commands::Entity::Polygon(p) => Some(p.pts.clone()),
            _ => None,
        })
        .expect("the square");
    let want: Vec<kentos_commands::Vec2> = corners
        .iter()
        .map(|(px, py)| kentos_commands::Vec2 { x: *px, y: *py })
        .collect();
    assert_eq!(back, want);
}

#[test]
fn a_block_is_written_to_a_file_and_read_into_another_drawing() {
    // WBLOCK and its reading back (docs/adr/0316 §3): the block's objects as a drawing, its base at the origin,
    // brought into another drawing as one block; the objects named, with a base of their own; the refusals.
    let dir = scratch("wblock");
    let mut s = new_drawing();
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    let uid = created(
        &s.run("cad.polygon.create", None, Op::Execute, square(&layer))
            .expect("runs"),
    );
    let defined = s
        .call(json!({ "command": "cad.blocks.define", "input": {
            "name": "Kare", "base": { "x": 423500.0, "y": 4512300.0 }, "uids": [uid], "replace": false } }))
        .expect("answers");
    assert_eq!(defined["status"], "completed", "{defined}");
    let block = defined["output"]["block"].clone();
    let path = dir.join("kare.kcad");
    let p = path.display().to_string();
    // Planned: nothing written; written: the plan's bytes.
    let planned = s
        .call(json!({ "command": "file.export.block", "op": "plan", "input": { "path": p, "block": block } }))
        .expect("answers");
    assert_eq!(planned["status"], "completed", "{planned}");
    assert_eq!(planned["output"]["objects"], 1);
    assert!(!path.exists());
    let written = s
        .call(json!({ "command": "file.export.block", "input": { "path": p, "block": block } }))
        .expect("answers");
    assert_eq!(written["status"], "completed", "{written}");
    assert_eq!(written["output"]["sha256"], planned["output"]["sha256"]);
    let bytes = std::fs::read(&path).expect("written");
    let drawing = kentos_kcad::decode(&bytes).expect("a .kcad v2 drawing");
    assert_eq!(drawing.entities.len(), 1);
    // The base at the origin: the square's corner is (0, 0) in the file.
    let first = serde_json::to_value(&drawing.entities[0]).expect("JSON");
    assert_eq!(first["pts"][0], json!({ "x": 0.0, "y": 0.0 }), "{first}");
    // Read into another drawing as one block named after the file, one undo step.
    let mut other = new_drawing();
    let taken = other
        .call(json!({ "command": "file.import.block", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(taken["status"], "completed", "{taken}");
    let made = other
        .blocks()
        .into_iter()
        .find(|b| b.name == "kare")
        .expect("the block");
    assert_eq!(made.entities.len(), 1);
    assert_eq!(made.base, kentos_commands::Vec2 { x: 0.0, y: 0.0 });
    // A file there is kept unless asked.
    let again = s
        .call(json!({ "command": "file.export.block", "input": { "path": p, "block": block } }))
        .expect("answers");
    assert_eq!(again["error"]["code"], "file_exists", "{again}");
    // The objects named, with their own base.
    let q = dir.join("secilen.kcad").display().to_string();
    let chosen = s
        .call(json!({ "command": "file.export.block", "input": {
            "path": q, "uids": [], "base": { "x": 423510.0, "y": 4512300.0 } } }))
        .expect("answers");
    assert_eq!(chosen["error"]["code"], "no_entities", "{chosen}");
    // Refusals: neither a block nor objects, an unknown block, an object not there.
    for (input, code) in [
        (json!({ "path": q }), "no_block"),
        (
            json!({ "path": q, "block": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d9999" }),
            "unknown_block",
        ),
        (
            json!({ "path": q, "uids": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d9999"] }),
            "entity_not_found",
        ),
        (
            json!({ "path": "kare.kcad", "block": block }),
            "invalid_file_path",
        ),
    ] {
        let answer = s
            .call(json!({ "command": "file.export.block", "input": input }))
            .expect("answers");
        assert_eq!(answer["error"]["code"], code, "{answer}");
    }
    assert!(!std::path::Path::new(&q).exists());
}

#[test]
fn a_varied_dynamic_insert_goes_to_dxf_as_the_block_it_draws() {
    // DXF has no place for KentOS's parameters (docs/adr/0319 §5): an insert of the library's door 1.2 m wide and
    // left-handed is written as a plain block “Kapı V1” of what it draws; one at its defaults places “Kapı” as it is;
    // the report says the parameters were not written.
    let dir = scratch("dynamic-dxf");
    let mut s = new_drawing();
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    let library = s
        .call(json!({ "command": "cad.blocks.edit", "input": { "operation": "import", "name": "kentos-temel" } }))
        .expect("answers");
    assert_eq!(library["status"], "completed", "{library}");
    for (x, values) in [
        (423500.0, json!({ "Genişlik": 1.2, "Sol el": true })),
        (423505.0, json!({})),
        (423510.0, json!({ "Genişlik": 1.2, "Sol el": true })),
    ] {
        let placed = s
            .call(json!({ "command": "cad.blocks.insert", "input": {
                "name": "Kapı", "at": { "x": x, "y": 4512300.0 }, "layerId": layer, "parameters": values } }))
            .expect("answers");
        assert_eq!(placed["status"], "completed", "{placed}");
    }
    let path = dir.join("kapilar.dxf");
    let written = s
        .call(json!({ "command": "file.export.dxf", "input": { "path": path.display().to_string() } }))
        .expect("answers");
    assert_eq!(written["status"], "completed", "{written}");
    let notes = written["output"]["report"]["notes"].to_string();
    assert!(notes.contains("Dinamik blok"), "{notes}");
    assert!(notes.contains("“Kapı V1”"), "{notes}");
    let text = String::from_utf8_lossy(&std::fs::read(&path).expect("written")).into_owned();
    // Both blocks, the variant once though two inserts place it.
    assert_eq!(
        text.matches("  2\r\nKapı V1\r\n").count(),
        4,
        "BLOCK, its record and two INSERTs"
    );
    assert!(text.contains("  2\r\nKapı\r\n"));
    // Read back, the variant is a plain block whose leaf reaches 1.2 m from the hinge, to the left.
    let read = kentos_formats::dxf::read(
        &std::fs::read(&path).expect("written"),
        &kentos_commands::DxfReadOptions::default(),
    )
    .expect("reads");
    let variant = read
        .blocks
        .iter()
        .find(|b| b.name == "Kapı V1")
        .expect("the variant block");
    assert!(variant.dynamic.is_none());
    let min_x = variant
        .entities
        .iter()
        .filter_map(|e| match e {
            kentos_commands::Entity::Line(l) => Some(l.a.x.min(l.b.x)),
            _ => None,
        })
        .fold(f64::INFINITY, f64::min);
    assert!((min_x + 1.2).abs() < 1e-9, "{min_x}");
}

/// DXF HATCH round trip with independent files (docs/adr/0333 §4): each file of fixtures/formats/v1/dxf-hatch/in
/// (written by scripts/fixtures/dxf_hatch_cases.py without KentOS code) taken into a new local drawing and written
/// out again; the associative ones tie to their objects in the import's step. KENTOS_WRITE_DXF=1 writes the outputs
/// to out/, which the script checks against the inputs.
#[test]
fn dxf_hatches_go_round() {
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/formats/v1/dxf-hatch");
    let dir = scratch("dxf-hatch");
    let write = std::env::var_os("KENTOS_WRITE_DXF").is_some();
    for name in [
        "assoc-polyline",
        "assoc-lines",
        "edges",
        "gradients",
        "custom-pattern",
    ] {
        let mut s = Session::new(&NewDrawing {
            name: "Tarama".into(),
            srid: 0,
            plot_scale: 100.0,
            workspace: Workspace::Cad,
            drawing_font: DrawingFont::Barlow,
            province: None,
            drawing_unit: None,
            annotation: None,
            cad_work: None,
            heights: None,
        })
        .expect("a new project");
        let input = root.join("in").join(format!("{name}.dxf"));
        let answer = s
            .call(json!({ "command": "file.import.dxf", "input": { "path": input.display().to_string() } }))
            .expect("answers");
        assert_eq!(answer["status"], "completed", "{name}: {answer}");
        let hatches: Vec<&kentos_commands::HatchEntity> = s
            .document()
            .entities()
            .filter_map(|e| match e {
                kentos_commands::Entity::Hatch(h) => Some(h),
                _ => None,
            })
            .collect();
        if name.starts_with("assoc") {
            assert!(
                hatches.iter().all(|h| h.assoc.as_ref().is_some_and(|a| a
                    .objects()
                    .all(|id| kentos_commands::import_placeholder_index(id).is_none()))),
                "{name}: tied to the objects' own ids: {:?} {answer}",
                hatches.iter().map(|h| &h.assoc).collect::<Vec<_>>()
            );
        }
        let out = dir.join(format!("{name}.dxf"));
        s.export_dxf(&out).expect("written");
        let bytes = std::fs::read(&out).expect("read back");
        let kept = root.join("out").join(format!("{name}.dxf"));
        if write {
            std::fs::create_dir_all(kept.parent().expect("a folder")).expect("the folder");
            std::fs::write(&kept, &bytes).expect("kept");
        } else {
            assert_eq!(
                std::fs::read(&kept).ok().as_deref(),
                Some(bytes.as_slice()),
                "{name}: KENTOS_WRITE_DXF=1 writes it; read the difference"
            );
        }
    }
}

#[test]
fn constraints_are_said_not_written_to_dxf() {
    // DXF gets the geometry as solved; KentOS's constraints and parameters are not written (docs/adr/0338 §4).
    let dir = scratch("constraints-dxf");
    let mut s = new_drawing();
    let layer = s.summary()["activeLayer"]
        .as_str()
        .expect("a layer")
        .to_owned();
    let line = s
        .call(json!({ "command": "cad.line.create", "input": {
            "layerId": layer, "a": { "x": 423500.0, "y": 4512300.0 }, "b": { "x": 423504.0, "y": 4512300.2 } } }))
        .expect("answers");
    assert_eq!(line["status"], "completed", "{line}");
    let uid = line["output"]["uid"].as_str().expect("a uid").to_owned();
    let seg =
        json!({ "uid": uid, "element": { "kind": "segment", "part": 0, "ring": 0, "index": 0 } });
    let start = json!({ "uid": uid, "element": { "kind": "point", "place": { "kind": "start" } } });
    let end = json!({ "uid": uid, "element": { "kind": "point", "place": { "kind": "end" } } });
    let added = s
        .call(json!({ "command": "cad.constraints.edit", "input": { "edit": { "kind": "add", "constraints": [
            { "rule": { "kind": "horizontal", "a": seg } },
            { "rule": { "kind": "distance", "a": start, "b": end, "parameter": "" }, "value": "5" } ] } } }))
        .expect("answers");
    assert_eq!(added["status"], "completed", "{added}");
    let path = dir.join("kisitli.dxf");
    let written = s
        .call(json!({ "command": "file.export.dxf", "input": { "path": path.display().to_string() } }))
        .expect("answers");
    assert_eq!(written["status"], "completed", "{written}");
    let notes = written["output"]["report"]["notes"].to_string();
    assert!(notes.contains("Kısıt"), "{notes}");
    assert!(notes.contains("1 parametre"), "{notes}");
}

#[test]
fn a_geopackage_goes_in_and_out_keeping_ids_values_and_arcs() {
    // docs/adr/0502: another GIS program's file into a drawing, the drawing out as a GeoPackage, that into another
    // drawing: the same objects with the same lasting ids; plan writes nothing; the refusals.
    let dir = scratch("gpkg");
    let src = format!(
        "{}/../../../fixtures/geopackage/v1/qgis.gpkg",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut s = new_drawing();
    let took = s
        .call(json!({ "command": "file.import.gpkg", "input": { "path": src } }))
        .expect("answers");
    assert_eq!(took["status"], "completed", "{took}");
    assert_eq!(took["output"]["objects"], 10, "{took}");
    let first = objects_by_uid(&s);
    let out = dir.join("teslim.gpkg");
    let p = out.display().to_string();
    let planned = s
        .call(json!({ "command": "file.export.gpkg", "op": "plan", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(planned["status"], "completed", "{planned}");
    assert!(!out.exists());
    let written = s
        .call(json!({ "command": "file.export.gpkg", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(written["status"], "completed", "{written}");
    assert_eq!(
        written["output"]["tables"].as_array().map(Vec::len),
        Some(6),
        "{written}"
    );
    assert!(
        written["warnings"].as_array().is_some_and(Vec::is_empty),
        "{written}"
    );
    assert!(out.exists());
    let again = s
        .call(json!({ "command": "file.export.gpkg", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(again["error"]["code"], "file_exists", "{again}");
    let unknown = s
        .call(json!({ "command": "file.export.gpkg", "input": { "path": p, "layers": ["yok"], "overwrite": true } }))
        .expect("answers");
    assert_eq!(unknown["error"]["code"], "layer_not_found", "{unknown}");
    let mut t = new_drawing();
    let back = t
        .call(json!({ "command": "file.import.gpkg", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(back["status"], "completed", "{back}");
    let second = objects_by_uid(&t);
    assert_eq!(first.len(), second.len());
    for (uid, a) in &first {
        let b = second
            .get(uid)
            .unwrap_or_else(|| panic!("{uid} geri gelmedi"));
        // An arc's bulge goes out through its middle point and back: within a few units in the last place.
        let (sa, sb) = (a.to_string(), b.to_string());
        if sa != sb {
            let (ea, eb) = (&a["entity"], &b["entity"]);
            assert_eq!(ea["kind"], eb["kind"], "{uid}");
            assert_eq!(ea["attrs"], eb["attrs"], "{uid}");
            assert_eq!(ea["pts"], eb["pts"], "{uid}");
            for (x, y) in ea["bulges"]
                .as_array()
                .into_iter()
                .flatten()
                .zip(eb["bulges"].as_array().into_iter().flatten())
            {
                let (x, y) = (x.as_f64().expect("bulge"), y.as_f64().expect("bulge"));
                assert!((x - y).abs() <= 1e-12, "{uid}: {x} ≠ {y}");
            }
        }
    }
    if std::env::var_os("KENTOS_WRITE_GPKG").is_some() {
        let keep = format!(
            "{}/../../../fixtures/geopackage/v1/kentos-export.gpkg",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::copy(&out, keep).expect("copied");
    }
}

#[test]
fn a_geopackage_carries_its_relations_and_styles_both_ways() {
    // docs/adr/0627 §6, §7: another GIS program's relation and default style into a drawing (a reference field and a
    // relation, the layer's look), the drawing out as a GeoPackage (the relation KentOS's related table with its
    // document, the look that program's default style), that into another drawing: the same relation, field values
    // and look.
    let dir = scratch("gpkg-profile");
    let src = format!(
        "{}/../../../fixtures/geopackage/v1/profil-qgis.gpkg",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut s = new_drawing();
    let took = s
        .call(json!({ "command": "file.import.gpkg", "input": { "path": src } }))
        .expect("answers");
    assert_eq!(took["status"], "completed", "{took}");
    assert_eq!(
        took["output"]["relations"],
        json!(["parsel-malik"]),
        "{took}"
    );
    assert_eq!(took["output"]["styles"], 1, "{took}");
    let first = objects_by_uid(&s);
    let out = dir.join("profil.gpkg");
    let p = out.display().to_string();
    let written = s
        .call(json!({ "command": "file.export.gpkg", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(written["status"], "completed", "{written}");
    assert_eq!(
        written["output"]["relations"],
        json!([{ "mapping": "parsel_malik", "base": "parsel", "related": "malik", "rows": 4 }]),
        "{written}"
    );
    assert_eq!(written["output"]["styles"], 1, "{written}");
    let mut t = new_drawing();
    let back = t
        .call(json!({ "command": "file.import.gpkg", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(back["status"], "completed", "{back}");
    assert_eq!(
        back["output"]["relations"],
        json!(["parsel-malik"]),
        "{back}"
    );
    assert_eq!(back["output"]["styles"], 1, "{back}");
    // The relation's field holds the same owners' ids, the objects their own.
    let second = objects_by_uid(&t);
    assert_eq!(first.len(), second.len());
    for (uid, a) in &first {
        let b = second
            .get(uid)
            .unwrap_or_else(|| panic!("{uid} geri gelmedi"));
        assert_eq!(a["entity"]["attrs"], b["entity"]["attrs"], "{uid}");
    }
    if std::env::var_os("KENTOS_WRITE_GPKG").is_some() {
        let keep = format!(
            "{}/../../../fixtures/geopackage/v1/kentos-profil.gpkg",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::copy(&out, keep).expect("copied");
    }
}

#[test]
fn a_project_is_packed_with_its_files_and_opens_where_the_folder_goes() {
    // docs/adr/0506: a bound GeoPackage, a linked picture (relative to the project's folder), a raster with its world
    // file, a missing file and a database's table; the package copies the files once each, rewrites the links, says
    // what it left; moved elsewhere and opened, the bound layer finds its copy again and matches it.
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures");
    let dir = scratch("package");
    let work = dir.join("is");
    std::fs::create_dir_all(work.join("foto")).expect("folders");
    let gpkg = work.join("kadastro.gpkg");
    std::fs::copy(fixtures.join("geopackage/v1/qgis.gpkg"), &gpkg).expect("copied");
    std::fs::copy(
        fixtures.join("interaction/v1/logo.png"),
        work.join("foto/logo.png"),
    )
    .expect("copied");
    // The project's own profile and mapping beside the project file (docs/adr/0558): copied byte for byte under
    // `profiller/`; another file, a folder inside it and a file that cannot be read are not.
    let profiles = fixtures.join("profiles/v1/files");
    std::fs::create_dir_all(work.join("profiller/eski")).expect("folders");
    for (from, to) in [
        ("park-bahce.profil.json", "park-bahce.profil.json"),
        ("sivas-bel.eslem.json", "sivas-bel.eslem.json"),
        ("peyzaj.profil.json", "eski/peyzaj.profil.json"),
        ("bozuk.json", "notlar.txt"),
    ] {
        std::fs::copy(profiles.join(from), work.join("profiller").join(to)).expect("copied");
    }
    #[cfg(unix)]
    let unreadable = {
        use std::os::unix::fs::PermissionsExt;
        let path = work.join("profiller/kilitli.profil.json");
        std::fs::copy(profiles.join("peyzaj.profil.json"), &path).expect("copied");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).expect("locked");
        // A process that may read it anyway (root) leaves nothing out: the test then expects the copy.
        std::fs::File::open(&path).is_err()
    };
    #[cfg(not(unix))]
    let unreadable = false;
    // Bound layers are a map's delivery, not a CBS project's (docs/adr/9196 §2).
    let mut s = drawing_of(Workspace::Cad);
    let linked = s
        .call(json!({ "command": "cad.sources.edit", "input": { "edit": {
            "kind": "link", "path": gpkg.display().to_string(), "table": "parsel" } } }))
        .expect("answers");
    assert_eq!(linked["status"], "completed", "{linked}");
    // Pictures and a database's link: written into the drawing as a project file keeps them.
    let mut snapshot = serde_json::to_value(s.document().to_snapshot_v2()).expect("json");
    let layer = snapshot["activeLayer"].clone();
    let raster = fixtures
        .join("raster/v1/files/rgb.png")
        .display()
        .to_string();
    let picture = |id: u64, file: &str| {
        json!({ "kind": "image", "id": id, "layerId": layer, "attrs": {},
        "p": { "x": 0.0, "y": 0.0 }, "width": 10.0, "height": 10.0, "rotation": 0.0, "file": file })
    };
    let next = snapshot["entities"].as_array().map_or(0, Vec::len) as u64 + 100;
    let list = snapshot["entities"].as_array_mut().expect("entities");
    list.push(picture(next, "foto/logo.png"));
    list.push(picture(next + 1, "foto/logo.png"));
    list.push(picture(next + 2, "/yok/kayip.jpg"));
    list.push(json!({ "kind": "raster", "id": next + 3, "layerId": layer, "attrs": {},
        "affine": [0.0, 1.0, 0.0, 0.0, 0.0, -1.0], "width": 4, "height": 4, "bands": 3, "sample": "u8",
        "file": raster, "srid": 5256, "style": { "render": "rgb", "bands": [1, 2, 3] } }));
    let uids = snapshot["uids"].as_array_mut().expect("uids");
    for k in 0..4 {
        uids.push(json!(format!(
            "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d{:04x}",
            0x3000 + k
        )));
    }
    let mut db = snapshot["settings"]["sources"][0].clone();
    db["id"] = json!("kaynak-2");
    db["kind"] = json!("postgis");
    db["path"] = json!("postgresql://cbs@veri.belediye.local/kent");
    db["layer"] = json!("cizim");
    snapshot["settings"]["sources"]
        .as_array_mut()
        .expect("sources")
        .push(db);
    let typed: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_value(snapshot).expect("a snapshot");
    let project = work.join("proje.kcad");
    std::fs::write(
        &project,
        kentos_kcad::encode_verified(&typed).expect("encoded"),
    )
    .expect("written");
    let mut s = Session::open(&project).expect("opens");
    let out = dir.join("teslim");
    let input = json!({ "path": out.display().to_string(), "name": "kadastro", "from": work.display().to_string() });
    let planned = s
        .call(json!({ "command": "file.package", "op": "plan", "input": input }))
        .expect("answers");
    assert_eq!(planned["status"], "completed", "{planned}");
    assert!(!out.exists(), "plan writes nothing");
    let done = s
        .call(json!({ "command": "file.package", "input": input }))
        .expect("answers");
    assert_eq!(done["status"], "completed", "{done}");
    let files: Vec<(String, String, u64)> = done["output"]["files"]
        .as_array()
        .expect("files")
        .iter()
        .map(|f| {
            (
                f["path"].as_str().unwrap_or_default().to_owned(),
                f["kind"].as_str().unwrap_or_default().to_owned(),
                f["links"].as_u64().unwrap_or(0),
            )
        })
        .collect();
    let mut want: Vec<(String, String, u64)> = vec![
        ("veri/logo.png".into(), "picture".into(), 2),
        ("veri/rgb.png".into(), "picture".into(), 1),
        ("veri/rgb.pgw".into(), "sidecar".into(), 1),
        ("veri/kadastro.gpkg".into(), "source".into(), 1),
    ];
    if !unreadable {
        want.push(("profiller/kilitli.profil.json".into(), "profile".into(), 0));
    }
    want.push((
        "profiller/park-bahce.profil.json".into(),
        "profile".into(),
        0,
    ));
    want.push(("profiller/sivas-bel.eslem.json".into(), "mapping".into(), 0));
    assert_eq!(files, want, "{done}");
    let left: Vec<String> = done["output"]["left"]
        .as_array()
        .expect("left")
        .iter()
        .map(|l| {
            format!(
                "{}:{}",
                l["why"].as_str().unwrap_or_default(),
                l["path"].as_str().unwrap_or_default()
            )
        })
        .collect();
    let mut want_left = vec![
        "missing:/yok/kayip.jpg".to_owned(),
        "database:postgresql://cbs@veri.belediye.local/kent".to_owned(),
    ];
    if unreadable {
        want_left.push(format!(
            "unreadable:{}",
            work.join("profiller/kilitli.profil.json").display()
        ));
    }
    assert_eq!(left, want_left);
    assert_eq!(done["warnings"][0]["code"], "package_left", "{done}");
    for f in &files {
        assert!(out.join(&f.0).is_file(), "{}", f.0);
    }
    // The profiles are the sources' bytes, the folder's other files are not in the package.
    for name in ["park-bahce.profil.json", "sivas-bel.eslem.json"] {
        assert_eq!(
            std::fs::read(out.join("profiller").join(name)).expect("copy"),
            std::fs::read(profiles.join(name)).expect("source"),
            "{name} byte for byte"
        );
    }
    assert!(!out.join("profiller/notlar.txt").exists());
    assert!(!out.join("profiller/eski").exists());
    let again = s
        .call(json!({ "command": "file.package", "input": input }))
        .expect("answers");
    assert_eq!(again["error"]["code"], "file_exists", "{again}");
    // The folder moved and the old data gone: the bound layer finds its copy by its relative path.
    let moved = dir.join("baska-bilgisayar");
    std::fs::rename(&out, &moved).expect("moved");
    std::fs::remove_file(&gpkg).expect("old data gone");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(
            work.join("profiller/kilitli.profil.json"),
            std::fs::Permissions::from_mode(0o644),
        );
    }
    let mut opened = Session::open(&moved.join("kadastro.kcad")).expect("opens");
    assert_eq!(opened.located().moved.len(), 1, "{:?}", opened.located());
    let state = opened
        .call(json!({ "command": "cad.sources.describe", "input": {} }))
        .expect("answers");
    let link = &state["output"]["links"][0];
    assert_eq!(
        (
            link["found"].clone(),
            link["changed"].clone(),
            link["edited"].clone()
        ),
        (json!(true), json!(false), json!(false)),
        "{state}"
    );
    assert_eq!(
        link["link"]["path"],
        moved.join("veri/kadastro.gpkg").display().to_string()
    );
    let pictures: Vec<String> = opened
        .document()
        .to_snapshot_v2()
        .entities
        .iter()
        .filter_map(|e| {
            serde_json::to_value(e)
                .ok()?
                .get("file")?
                .as_str()
                .map(str::to_owned)
        })
        .collect();
    assert_eq!(
        pictures,
        [
            "veri/logo.png",
            "veri/logo.png",
            "/yok/kayip.jpg",
            "veri/rgb.png"
        ]
    );
    // Where the folder went the project's profiles and mapping are beside the project file again (docs/adr/0558).
    let listed = opened
        .call(json!({ "command": "cad.profiles.list", "input": {
            "drawing": moved.join("kadastro.kcad").display().to_string() } }))
        .expect("answers");
    let kept: Vec<(String, String, bool)> = listed["output"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter(|i| i["source"] == "project")
        .map(|i| {
            (
                i["name"].as_str().unwrap_or_default().to_owned(),
                i["kind"].as_str().unwrap_or_default().to_owned(),
                i.get("problem").is_none(),
            )
        })
        .collect();
    let mut want_kept: Vec<(String, String, bool)> = Vec::new();
    if !unreadable {
        // The locked file holds the `peyzaj` profile under another name: listed, with its problem.
        want_kept.push(("kilitli".into(), "profile".into(), false));
    }
    want_kept.push(("park-bahce".into(), "profile".into(), true));
    want_kept.push(("sivas-bel".into(), "mapping".into(), true));
    assert_eq!(kept, want_kept, "{listed}");
    let refused = s
        .call(json!({ "command": "file.package", "input": { "path": "goreli/klasor" } }))
        .expect("answers");
    assert_eq!(refused["error"]["code"], "invalid_file_path", "{refused}");
    // scripts/fixtures/package_cases.py reads the moved package with the independent KCAD reader and hashlib.
    if let Ok(out) = std::env::var("KENTOS_PACKAGE_OUT") {
        std::fs::write(
            out,
            json!({ "package": moved.display().to_string() }).to_string(),
        )
        .expect("written");
    }
}

#[test]
fn a_package_carries_the_references_sources_and_says_the_fonts() {
    // docs/adr/0350 §4: an external reference's source copied byte for byte (its digest holds, so the moved package's
    // reference is ok), an image found by the project's search path, a text style naming an SHX font left out, and
    // paket.json listing all of it.
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures");
    let dir = scratch("transmit");
    let work = dir.join("is");
    std::fs::create_dir_all(work.join("mimari")).expect("folders");
    std::fs::create_dir_all(dir.join("ortak")).expect("folders");
    let plan = work.join("mimari/plan.kcad");
    std::fs::copy(fixtures.join("xref/v1/plan.kcad"), &plan).expect("copied");
    std::fs::copy(
        fixtures.join("interaction/v1/logo.png"),
        dir.join("ortak/logo.png"),
    )
    .expect("copied");
    let project = work.join("ofis.kcad");
    let mut s = new_drawing();
    let layer =
        serde_json::to_value(s.document().to_snapshot_v2()).expect("json")["activeLayer"].clone();
    let attached = s
        .call(json!({ "command": "cad.xrefs.edit", "input": {
            "operation": { "kind": "attach", "path": plan.display().to_string(), "layerId": layer },
            "drawing": project.display().to_string() } }))
        .expect("answers");
    assert_eq!(attached["status"], "completed", "{attached}");
    let mut snapshot = serde_json::to_value(s.document().to_snapshot_v2()).expect("json");
    let next = snapshot["entities"].as_array().map_or(0, Vec::len) as u64 + 100;
    snapshot["entities"].as_array_mut().expect("entities").push(json!({ "kind": "image", "id": next,
        "layerId": layer, "attrs": {}, "p": { "x": 0.0, "y": 0.0 }, "width": 4.0, "height": 3.0, "rotation": 0.0,
        "file": "/eski/makine/logo.png" }));
    snapshot["uids"]
        .as_array_mut()
        .expect("uids")
        .push(json!("0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3100"));
    snapshot["settings"]["xrefPaths"] = json!(["../ortak"]);
    snapshot["settings"]["textStyles"] =
        json!([{ "id": "s1", "name": "Pafta", "font": "barlow", "fontFile": "romans.shx" }]);
    let typed: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_value(snapshot).expect("a snapshot");
    std::fs::write(
        &project,
        kentos_kcad::encode_verified(&typed).expect("encoded"),
    )
    .expect("written");
    let mut s = Session::open(&project).expect("opens");
    let out = dir.join("teslim");
    let done = s
        .call(json!({ "command": "file.package", "input": {
            "path": out.display().to_string(), "name": "ofis", "from": work.display().to_string() } }))
        .expect("answers");
    assert_eq!(done["status"], "completed", "{done}");
    let kinds: Vec<(String, String)> = done["output"]["files"]
        .as_array()
        .expect("files")
        .iter()
        .map(|f| {
            (
                f["path"].as_str().unwrap_or_default().to_owned(),
                f["kind"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        kinds,
        [
            ("veri/logo.png".to_owned(), "picture".to_owned()),
            ("veri/plan.kcad".to_owned(), "xref".to_owned())
        ],
        "{done}"
    );
    // The plan's own nested reference's source is not on this computer: said, as the font drawn in another face.
    assert_eq!(
        done["output"]["left"],
        json!([
            { "kind": "xref", "path": "/proje/detay.kcad", "why": "missing", "at": "xref:plan|Detay" },
            { "kind": "font", "path": "romans.shx", "why": "substituted", "at": "stil:Pafta" }
        ])
    );
    // No text in the drawing: no face drawn.
    assert_eq!(done["output"]["faces"], Value::Null, "{done}");
    let manifest = out.join("paket.json");
    assert_eq!(done["output"]["manifest"], manifest.display().to_string());
    let text = std::fs::read(&manifest).expect("the manifest");
    assert_eq!(
        done["output"]["manifestSha256"],
        kentos_commands::encoding::sha256_hex(&text)
    );
    // Moved elsewhere, the reference is found where the package put it, its digest the same.
    let moved = dir.join("baska-bilgisayar");
    std::fs::rename(&out, &moved).expect("moved");
    std::fs::remove_file(&plan).expect("old source gone");
    let mut opened = Session::open(&moved.join("ofis.kcad")).expect("opens");
    let checked = opened
        .call(json!({ "command": "cad.assets.check", "input": { "drawing": moved.join("ofis.kcad").display().to_string() } }))
        .expect("answers");
    let states: Vec<(String, String, String)> = checked["output"]["assets"]
        .as_array()
        .expect("assets")
        .iter()
        .map(|a| {
            (
                a["kind"].as_str().unwrap_or_default().to_owned(),
                a["via"].as_str().unwrap_or_default().to_owned(),
                a["state"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        states,
        [
            ("xref".to_owned(), "none".to_owned(), "missing".to_owned()),
            ("xref".to_owned(), "relative".to_owned(), "ok".to_owned()),
            ("image".to_owned(), "relative".to_owned(), "ok".to_owned())
        ],
        "{checked}"
    );
    // scripts/fixtures/package_cases.py reads this package too.
    if let Ok(out) = std::env::var("KENTOS_TRANSMIT_OUT") {
        std::fs::write(
            out,
            json!({ "package": moved.display().to_string() }).to_string(),
        )
        .expect("written");
    }
}

#[test]
fn arch_dxf_goes_round() {
    // Every architectural object goes to DXF as its pieces' block and an INSERT carrying it, and comes back as itself,
    // its references to the others tied to their new ids (docs/adr/0347 §2).
    let dir = scratch("arch-dxf");
    let mut s = arch_room();
    let file = dir.join("mimari.dxf");
    s.export_dxf(&file).expect("written");
    let mut back = Session::new(&NewDrawing {
        name: "Geri".into(),
        srid: 0,
        plot_scale: 50.0,
        workspace: Workspace::Cad,
        drawing_font: DrawingFont::Barlow,
        province: None,
        drawing_unit: None,
        annotation: None,
        cad_work: None,
        heights: None,
    })
    .expect("a new project");
    let answer = back
        .call(json!({ "command": "file.import.dxf", "input": { "path": file.display().to_string() } }))
        .expect("answers");
    assert_eq!(answer["status"], "completed", "{answer}");
    let uid = |d: &kentos_domain::Document, e: &kentos_commands::Entity| {
        d.uid(kentos_domain::Slot(e.base().id))
            .map(|u| u.to_string())
            .expect("an id")
    };
    let before: Vec<(String, Value)> = s
        .document()
        .entities()
        .filter(|e| arch_kind(e))
        .map(|e| (uid(s.document(), e), serde_json::to_value(e).expect("json")))
        .collect();
    let after: Vec<(String, Value)> = back
        .document()
        .entities()
        .filter(|e| arch_kind(e))
        .map(|e| {
            (
                uid(back.document(), e),
                serde_json::to_value(e).expect("json"),
            )
        })
        .collect();
    let kinds: std::collections::BTreeSet<&str> = before
        .iter()
        .filter_map(|(_, e)| e["kind"].as_str())
        .collect();
    assert_eq!(kinds.len(), 10, "every architectural kind: {kinds:?}");
    assert_eq!(before.len(), after.len(), "{answer}");
    // The ids in the writing drawing → in the reading one, by the objects' order.
    let ids: std::collections::HashMap<&str, &str> = before
        .iter()
        .zip(&after)
        .map(|((a, _), (b, _))| (a.as_str(), b.as_str()))
        .collect();
    for ((_, a), (_, b)) in before.iter().zip(&after) {
        let mut want = a.clone();
        let map = want.as_object_mut().expect("an object");
        map.insert("id".into(), b["id"].clone());
        map.insert("layerId".into(), b["layerId"].clone());
        for key in ["host", "of"] {
            if let Some(Value::String(r)) = map.get_mut(key) {
                *r = ids.get(r.as_str()).copied().unwrap_or("?").to_owned();
            }
        }
        if let Some(Value::Array(list)) = map.get_mut("grids") {
            for r in list {
                if let Value::String(r) = r {
                    *r = ids.get(r.as_str()).copied().unwrap_or("?").to_owned();
                }
            }
        }
        assert_eq!(&want, b, "{}", a["kind"]);
    }
    // The pair the independent check reads (scripts/fixtures/arch_dxf_cases.py).
    if std::env::var_os("KENTOS_WRITE_DXF").is_some() {
        let root =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/formats/v1/dxf-arch");
        std::fs::create_dir_all(&root).expect("the folder");
        std::fs::copy(&file, root.join("mimari.dxf")).expect("kept");
        s.save(Some(&root.join("mimari.kcad"))).expect("saved");
    }
}
