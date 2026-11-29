//! GIS exchange: Shapefile, SLD, QML, CSV, FlatGeobuf, GML, XYZ, and exports that keep what they must (headless.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

#[test]
fn shapefiles_go_out_whole_with_what_they_cannot_hold_said() {
    // docs/adr/0514: the drawing as a folder, an archive and one .shp; plan writes nothing; the losses said; the
    // files read back through KentOS's own reader; the refusals. KENTOS_WRITE_SHP=1 keeps the folder in
    // fixtures/shapefile/v1/out for scripts/fixtures/shp_export_cases.py, which reads it with OGR.
    let dir = scratch("shp");
    let mut s = shapefile_drawing();
    let folder = dir.join("teslim");
    let p = folder.display().to_string();
    let planned = s
        .call(json!({ "command": "file.export.shp", "op": "plan", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(planned["status"], "completed", "{planned}");
    assert!(!folder.exists(), "plan wrote nothing");
    let written = s
        .call(json!({ "command": "file.export.shp", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(written["status"], "completed", "{written}");
    assert_eq!(
        written["output"], planned["output"],
        "the plan says what is written"
    );
    let sets: Vec<(String, String, u64)> = written["output"]["sets"]
        .as_array()
        .expect("sets")
        .iter()
        .map(|t| {
            (
                t["name"].as_str().unwrap_or_default().to_owned(),
                t["shape"].as_str().unwrap_or("").to_owned(),
                t["rows"].as_u64().unwrap_or(0),
            )
        })
        .collect();
    let want = |name: &str, shape: &str, rows: u64| {
        assert!(
            sets.iter()
                .any(|(n, s, r)| n == name && s == shape && *r == rows),
            "{name} {shape} {rows}: {sets:?}"
        );
    };
    want("parsel", "POLYGON", 3);
    want("yol", "POLYLINEZ", 3);
    want("nokta_nokta", "POINTZ", 1);
    want("nokta_alan", "POLYGON", 1);
    want("egri", "POLYGON", 1);
    want("egri_yol", "POLYLINE", 1);
    want("malik", "", 2);
    assert_eq!(written["output"]["left"]["yazı"], 1, "{written}");
    assert_eq!(written["output"]["approximated"], 3, "{written}");
    assert!(written["output"]["prj"].as_bool().unwrap_or(false));
    let renamed = written["output"]["renamed"].to_string();
    assert!(renamed.contains("Mülkiyet"), "{renamed}");
    let warnings = written["warnings"].to_string();
    assert!(warnings.contains("export_losses"), "{warnings}");
    for f in [
        "parsel.shp",
        "parsel.shx",
        "parsel.dbf",
        "parsel.prj",
        "parsel.cpg",
        "malik.dbf",
    ] {
        assert!(folder.join(f).exists(), "{f}");
    }
    assert!(
        !folder.join("malik.shp").exists(),
        "a table alone is a .dbf"
    );
    // Read back by KentOS's reader: the parcel's values and its hole.
    let read = |stem: &str| {
        let b = |x: &str| std::fs::read(folder.join(format!("{stem}.{x}"))).ok();
        let (shp, shx, dbf, prj, cpg) = (b("shp"), b("shx"), b("dbf"), b("prj"), b("cpg"));
        kentos_formats::shp::read(
            &kentos_formats::shp::Files {
                shp: shp.as_deref().expect("shp"),
                shx: shx.as_deref(),
                dbf: dbf.as_deref(),
                prj: prj.as_deref(),
                cpg: cpg.as_deref(),
            },
            &Default::default(),
        )
        .expect("reads")
    };
    let parsel = read("parsel");
    assert_eq!(
        parsel.declared_crs.as_ref().and_then(|c| c.srid),
        Some(5256),
        "{:?}",
        parsel.declared_crs
    );
    let first = serde_json::to_value(&parsel.entities[0]).expect("JSON");
    assert_eq!(first["attrs"]["ada"], "Çağlayan", "{first}");
    assert_eq!(first["attrs"]["kimlik"], "9007199254740993", "{first}");
    assert_eq!(first["attrs"]["tescil"], "2024-02-29", "{first}");
    assert_eq!(first["attrs"]["tapulu"], "true", "{first}");
    let yol = read("yol");
    let road = serde_json::to_value(&yol.entities[0]).expect("JSON");
    assert_eq!(
        road["ms"],
        json!([0.0, 50.0, 101.0]),
        "the measures go: {road}"
    );
    // The archive: the same files in one.
    let zip = dir.join("teslim.zip");
    let z = s
        .call(json!({ "command": "file.export.shp", "input": { "path": zip.display().to_string(), "encoding": "windows-1254" } }))
        .expect("answers");
    assert_eq!(z["status"], "completed", "{z}");
    let listed = kentos_formats::zip::list(&std::fs::read(&zip).expect("zip"), &Default::default())
        .expect("a zip");
    assert!(listed.iter().any(|l| l.file_name() == "parsel.cpg"));
    // One .shp: one layer of one family; the export of several refused.
    let one = dir.join("yollar.shp");
    let yol_id = written["output"]["sets"]
        .as_array()
        .and_then(|a| a.iter().find(|t| t["name"] == "yol"))
        .and_then(|t| t["layer"].as_str())
        .expect("yol")
        .to_owned();
    let single = s
        .call(json!({ "command": "file.export.shp", "input": { "path": one.display().to_string(), "layers": [yol_id] } }))
        .expect("answers");
    assert_eq!(single["status"], "completed", "{single}");
    assert!(dir.join("yollar.dbf").exists());
    let several = s
        .call(json!({ "command": "file.export.shp", "input": { "path": dir.join("hepsi.shp").display().to_string() } }))
        .expect("answers");
    assert_eq!(several["error"]["code"], "several_shapefiles", "{several}");
    let again = s
        .call(json!({ "command": "file.export.shp", "input": { "path": p } }))
        .expect("answers");
    assert_eq!(again["error"]["code"], "file_exists", "{again}");
    let unknown = s
        .call(json!({ "command": "file.export.shp", "input": { "path": dir.join("yeni").display().to_string(), "layers": ["yok"] } }))
        .expect("answers");
    assert_eq!(unknown["error"]["code"], "layer_not_found", "{unknown}");
    if std::env::var_os("KENTOS_WRITE_SHP").is_some() {
        let kept = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/shapefile/v1/out");
        let _ = std::fs::remove_dir_all(&kept);
        std::fs::create_dir_all(&kept).expect("the folder");
        for e in std::fs::read_dir(&folder).expect("the folder") {
            let e = e.expect("a file");
            std::fs::copy(e.path(), kept.join(e.file_name())).expect("kept");
        }
        std::fs::copy(&zip, kept.join("teslim-1254.zip")).expect("kept");
    }
}

#[test]
fn layer_looks_go_out_as_sld_and_come_back() {
    // docs/adr/0516: a categorized, a graduated and a single look written as SLD 1.1; what SE cannot say is said;
    // each read back by file.import.sld into another layer gives the same classes. With KENTOS_WRITE_SLD=1 the
    // files go to fixtures/sld/v1/out for scripts/fixtures/sld_cases.py, which opens them in an independent GIS
    // program.
    let src = format!(
        "{}/../../../fixtures/geopackage/v1/qgis.gpkg",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut s = new_drawing();
    let took = s
        .call(json!({ "command": "file.import.gpkg", "input": { "path": src } }))
        .expect("answers");
    assert_eq!(took["status"], "completed", "{took}");
    let id = |name: &str| -> String {
        took["output"]["layers"]
            .as_array()
            .and_then(|ls| ls.iter().find(|l| l["name"] == name))
            .and_then(|l| l["id"].as_str())
            .unwrap_or_else(|| panic!("{name}"))
            .to_owned()
    };
    let (parsel, yol, egri, nokta) = (id("parsel"), id("yol"), id("egri"), id("nokta"));
    // An SLD with an embedded SVG marker brings its drawing into the project's library (docs/adr/0571 §3).
    let svg = s
        .call(json!({ "command": "file.import.sld", "input": { "layer": nokta,
            "path": format!("{}/../../../fixtures/sld/v1/qgis-svg.sld", env!("CARGO_MANIFEST_DIR")) } }))
        .expect("answers");
    assert_eq!(svg["status"], "completed", "{svg}");
    let drawing = svg["output"]["renderer"]["symbols"]["marker"]["layers"][0]["asset"]
        .as_str()
        .expect("an asset")
        .to_owned();
    let fill = |c: &str| {
        json!({ "fill": { "type": "fill", "layers": [
            { "id": "f", "type": "simpleFill", "color": c },
            { "id": "o", "type": "simpleLine", "color": "#222222", "width": 0.28, "unit": "mm" } ] } })
    };
    let looks = [
        (
            "kentos-kategorili.sld",
            parsel.clone(),
            json!({ "type": "categorized", "expr": "[ada]", "categories": [
                { "value": "A", "label": "Ada A", "symbols": fill("#e41a1c") },
                { "value": "B", "label": "Ada B", "symbols": fill("#377eb8") } ] }),
            "categorized",
        ),
        (
            "kentos-aralikli.sld",
            egri.clone(),
            json!({ "type": "graduated", "expr": "alan", "classes": [
                { "min": 0.0, "max": 500.0, "label": "küçük", "symbols": fill("#fee5d9") },
                { "min": 500.0, "max": 1000.0, "label": "orta", "symbols": fill("#fcae91") },
                { "min": 1000.0, "max": 5000.0, "label": "büyük", "symbols": fill("#de2d26") } ] }),
            "graduated",
        ),
        (
            "kentos-sade.sld",
            yol.clone(),
            json!({ "type": "single", "symbols": {
                "line": { "type": "line", "layers": [
                    { "id": "l", "type": "simpleLine", "color": "#3366cc", "width": 0.8, "unit": "mm",
                      "dash": [3.0, 1.5], "cap": "round", "join": "round" },
                    { "id": "w", "type": "simpleLine", "color": { "expr": "[renk]", "fallback": "#ffffff" }, "width": 0.2 } ] },
                "fill": { "type": "fill", "layers": [ { "id": "h", "type": "hatchFill", "angle": 45, "spacing": 2,
                    "width": 0.2, "color": "#000000" } ] } } }),
            "single",
        ),
        (
            "kentos-desen.sld",
            parsel.clone(),
            json!({ "type": "single", "symbols": { "fill": { "type": "fill", "layers": [
                { "id": "g", "type": "gradientFill", "shape": "linear", "color": "#ff0000", "color2": "#0000ff" },
                { "id": "p", "type": "patternFill", "spacingX": 5.0, "spacingY": 6.0, "unit": "mm",
                  "marker": { "type": "marker", "layers": [
                    { "id": "m", "type": "shape", "shape": "circle", "size": 2.0, "unit": "mm", "fill": "#00aa00" } ] } } ] } } }),
            "pattern",
        ),
        (
            "kentos-isaretler.sld",
            nokta.clone(),
            json!({ "type": "single", "symbols": { "marker": { "type": "marker", "layers": [
                { "id": "v", "type": "svg", "asset": drawing, "size": 5.0, "unit": "mm", "rotation": -20.0 },
                { "id": "t", "type": "text", "text": "A", "font": "Arial", "size": 6.0, "unit": "mm", "color": "#aa0000",
                  "rotation": -15.0, "halo": { "color": "#ffffff", "width": 0.4 } } ] } } }),
            "marks",
        ),
        (
            "kentos-renk.sld",
            parsel.clone(),
            json!({ "type": "single", "symbols": { "fill": { "type": "fill", "layers": [
                { "id": "f", "type": "simpleFill", "color": { "expr": "[renk]", "fallback": "#ff0000" } },
                { "id": "o", "type": "simpleLine", "width": 0.28, "unit": "mm",
                  "color": { "expr": "[kenar]", "fallback": "#000000" } } ] } } }),
            "dd",
        ),
    ];
    let dir = std::env::temp_dir().join(format!("kentos-sld-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    for (name, layer, renderer, kind) in &looks {
        let set = s
            .call(json!({ "command": "cad.layers.renderer", "input": { "layer": layer, "renderer": renderer } }))
            .expect("answers");
        assert_eq!(set["status"], "completed", "{set}");
        let path = dir.join(name);
        let planned = s
            .call(json!({ "command": "file.export.sld", "op": "plan",
                "input": { "layer": layer, "path": path.display().to_string() } }))
            .expect("answers");
        assert_eq!(planned["status"], "completed", "{planned}");
        assert!(!path.exists(), "plan writes nothing");
        let out = s
            .call(json!({ "command": "file.export.sld",
                "input": { "layer": layer, "path": path.display().to_string() } }))
            .expect("answers");
        assert_eq!(out["status"], "completed", "{out}");
        assert_eq!(out["output"]["bytes"], planned["output"]["bytes"]);
        let text = std::fs::read_to_string(&path).expect("written");
        assert!(text.contains("<StyledLayerDescriptor"), "{text}");
        if *kind == "single" {
            // The data-defined colour said; the hatch is the area's, not written for a line layer.
            let lost = out["output"]["lost"].to_string();
            assert!(lost.contains("alan adı olarak yazıldı"), "{out}");
            assert!(
                text.contains("<ogc:PropertyName>renk</ogc:PropertyName>"),
                "{text}"
            );
            assert!(!text.contains("PolygonSymbolizer"), "{text}");
            assert_eq!(out["warnings"][0]["code"], "export_losses", "{out}");
        } else if *kind == "pattern" {
            let lost = out["output"]["lost"].to_string();
            assert!(
                lost.contains("degrade") && lost.contains("hücre aralığı"),
                "{out}"
            );
            assert!(text.contains("<se:GraphicFill>"), "{text}");
        } else if *kind == "dd" {
            assert!(
                out["output"]["lost"]
                    .to_string()
                    .contains("her SLD okuyucusu alana bağlı rengi okumaz"),
                "{out}"
            );
        } else if *kind == "marks" {
            assert!(out["output"].get("lost").is_none(), "{out}");
            assert!(
                text.contains("image/svg+xml") && text.contains("ttf://Arial"),
                "{text}"
            );
        } else {
            assert!(out["output"].get("lost").is_none(), "{out}");
        }
        // Read back into the curve layer: the same kind and classes.
        let back = s
            .call(json!({ "command": "file.import.sld",
                "input": { "layer": egri, "path": path.display().to_string() } }))
            .expect("answers");
        assert_eq!(back["status"], "completed", "{back}");
        if !["pattern", "marks", "dd"].contains(kind) {
            assert_eq!(back["output"]["kind"], *kind, "{back}");
        }
        let r = &back["output"]["renderer"];
        match *kind {
            "pattern" => {
                let l = &r["symbols"]["fill"]["layers"];
                assert_eq!(l[0]["type"], "patternFill", "{r}");
                assert_eq!(l[0]["marker"]["layers"][0]["fill"], "#00aa00");
            }
            "marks" => {
                let m = &r["symbols"]["marker"]["layers"];
                assert_eq!(
                    (m[0]["type"].as_str(), m[0]["asset"].as_str()),
                    (Some("svg"), Some(drawing.as_str())),
                    "{r}"
                );
                assert_eq!(m[0]["rotation"].as_f64(), Some(-20.0));
                assert_eq!(
                    (
                        m[1]["type"].as_str(),
                        m[1]["text"].as_str(),
                        m[1]["font"].as_str()
                    ),
                    (Some("text"), Some("A"), Some("Arial"))
                );
                assert_eq!(m[1]["halo"]["color"], "#ffffff");
            }
            "dd" => {
                let l = &r["symbols"]["fill"]["layers"];
                assert_eq!(
                    l[0]["color"],
                    json!({ "expr": "[renk]", "fallback": "#808080" }),
                    "{r}"
                );
                assert_eq!(
                    l[1]["color"],
                    json!({ "expr": "[kenar]", "fallback": "#000000" }),
                    "{r}"
                );
            }
            _ => {}
        }
        if *kind == "categorized" {
            assert_eq!(back["output"]["renderer"]["expr"], "[ada]");
            assert_eq!(back["output"]["renderer"]["categories"][1]["value"], "B");
        }
        if *kind == "graduated" {
            assert_eq!(back["output"]["renderer"]["classes"][2]["max"], 5000.0);
        }
        // Written over only when asked.
        let again = s
            .call(json!({ "command": "file.export.sld",
                "input": { "layer": layer, "path": path.display().to_string() } }))
            .expect("answers");
        assert_eq!(again["error"]["code"], "file_exists", "{again}");
        if std::env::var_os("KENTOS_WRITE_SLD").is_some() {
            let out_dir = format!(
                "{}/../../../fixtures/sld/v1/out",
                env!("CARGO_MANIFEST_DIR")
            );
            std::fs::create_dir_all(&out_dir).expect("a folder");
            std::fs::copy(&path, format!("{out_dir}/{name}")).expect("kept");
        }
    }
    let missing = s
        .call(json!({ "command": "file.export.sld",
            "input": { "layer": "yok", "path": dir.join("x.sld").display().to_string() } }))
        .expect("answers");
    assert_eq!(missing["error"]["code"], "layer_not_found", "{missing}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn layer_looks_go_out_as_qml_and_come_back() {
    // docs/adr/0555: categorized, graduated, rule-based and single looks written as QML layer style files; what a QML
    // cannot say is said; each read back by file.import.qml gives the same renderer. With KENTOS_WRITE_QML=1 the
    // files go to fixtures/qml/v1/out for scripts/fixtures/qml_cases.py, which loads them in an independent GIS
    // program.
    let src = format!(
        "{}/../../../fixtures/geopackage/v1/qgis.gpkg",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut s = new_drawing();
    let took = s
        .call(json!({ "command": "file.import.gpkg", "input": { "path": src } }))
        .expect("answers");
    assert_eq!(took["status"], "completed", "{took}");
    let id = |name: &str| -> String {
        took["output"]["layers"]
            .as_array()
            .and_then(|ls| ls.iter().find(|l| l["name"] == name))
            .and_then(|l| l["id"].as_str())
            .unwrap_or_else(|| panic!("{name}"))
            .to_owned()
    };
    let (parsel, yol, nokta) = (id("parsel"), id("yol"), id("nokta"));
    // A QML with an embedded SVG marker brings its drawing into the project's library (docs/adr/0571 §3).
    let svg = s
        .call(json!({ "command": "file.import.qml", "input": { "layer": nokta,
            "path": format!("{}/../../../fixtures/qml/v1/qgis-svg.qml", env!("CARGO_MANIFEST_DIR")) } }))
        .expect("answers");
    assert_eq!(svg["status"], "completed", "{svg}");
    let drawing =
        svg["output"]["renderer"]["categories"][0]["symbols"]["marker"]["layers"][0]["asset"]
            .as_str()
            .expect("an asset")
            .to_owned();
    let fill = |c: &str| {
        json!({ "fill": { "type": "fill", "layers": [
            { "id": "f", "type": "simpleFill", "color": c },
            { "id": "o", "type": "simpleLine", "color": "#222222", "width": 0.4, "unit": "mm", "cap": "butt", "join": "miter" } ] } })
    };
    let looks = [
        (
            "kentos-kategorili.qml",
            parsel.clone(),
            json!({ "type": "categorized", "expr": "[ada]", "categories": [
                { "value": "A", "label": "Ada A", "symbols": fill("#e41a1c") },
                { "value": "B", "label": "Ada B", "symbols": fill("#377eb8") } ],
                "other": fill("#99999980") }),
            "categorized",
        ),
        (
            "kentos-aralikli.qml",
            parsel.clone(),
            json!({ "type": "graduated", "expr": "[alan]", "classes": [
                { "min": 0.0, "max": 500.0, "label": "küçük", "symbols": fill("#fee5d9") },
                { "min": 500.0, "max": 1000.0, "label": "orta", "symbols": fill("#fcae91") },
                { "min": 1000.0, "max": 5000.0, "label": "büyük", "symbols": fill("#de2d26") } ] }),
            "graduated",
        ),
        (
            "kentos-kurallar.qml",
            parsel.clone(),
            json!({ "type": "rules", "rules": [
                { "id": "r1", "label": "Tapulu", "filter": "[tapulu] = 1", "symbols": fill("#1b9e77"),
                  "children": [ { "id": "r2", "label": "Büyük", "filter": "[alan] > 1000 ve [ada] <> 'B'",
                    "minScale": 500, "maxScale": 10000, "symbols": fill("#d95f02") } ] },
                { "id": "r3", "label": "Diğer", "isElse": true, "symbols": fill("#7570b3") } ] }),
            "rules",
        ),
        (
            "kentos-cizgi.qml",
            yol.clone(),
            json!({ "type": "single", "symbols": { "line": { "type": "line", "opacity": 0.8, "layers": [
                { "id": "l", "type": "simpleLine", "color": "#3366cc", "width": 0.8, "unit": "mm",
                  "dash": [3.0, 1.5], "cap": "round", "join": "round" },
                { "id": "m", "type": "simpleLine", "color": "#ffffff", "width": 2.0, "unit": "m" } ] } } }),
            "single",
        ),
        (
            "kentos-nokta.qml",
            nokta.clone(),
            json!({ "type": "single", "symbols": { "marker": { "type": "marker", "layers": [
                { "id": "p", "type": "shape", "shape": "triangle", "size": 3.0, "unit": "mm", "fill": "#ff0000",
                  "stroke": "#000000", "strokeWidth": 0.3, "rotation": -30.0 },
                { "id": "g", "type": "shape", "shape": "gear", "size": 2.0, "unit": "mm", "fill": "#00ff00" } ] } } }),
            "single",
        ),
        (
            "kentos-tarama.qml",
            parsel.clone(),
            json!({ "type": "single", "symbols": { "fill": { "type": "fill", "layers": [
                { "id": "f", "type": "simpleFill", "color": "#ffffff" },
                { "id": "h", "type": "hatchFill", "angle": 30.0, "spacing": 2.5, "width": 0.2, "color": "#336699",
                  "unit": "mm", "offset": 0.5 },
                { "id": "o", "type": "simpleLine", "color": "#aa0000", "unit": "mm",
                  "width": { "expr": "[alan] / 1000", "fallback": 0.5 } } ] } } }),
            "single",
        ),
        (
            "kentos-isaretli.qml",
            yol.clone(),
            json!({ "type": "single", "symbols": { "line": { "type": "line", "layers": [
                { "id": "l", "type": "simpleLine", "color": "#3366cc", "width": 0.6, "unit": "mm" },
                { "id": "m", "type": "markerLine", "placement": "interval", "interval": 4.0, "offsetAlong": 1.0,
                  "unit": "mm", "marker": { "type": "marker", "layers": [
                    { "id": "p", "type": "shape", "shape": "triangle", "unit": "mm", "fill": "#ff0000",
                      "size": { "expr": "[kat] * 2 + 1", "fallback": 2.0 },
                      "rotation": { "expr": "[yon]", "fallback": 0.0 } } ] } } ] } } }),
            "single",
        ),
        (
            "kentos-degrade.qml",
            parsel.clone(),
            json!({ "type": "categorized", "expr": "[ada]", "categories": [
                { "value": "A", "label": "Doğrusal", "symbols": { "fill": { "type": "fill", "layers": [
                    { "id": "g", "type": "gradientFill", "shape": "linear", "color": "#ff0000", "color2": "#0000ff", "angle": 30.0 } ] } } },
                { "value": "B", "label": "Küre", "symbols": { "fill": { "type": "fill", "layers": [
                    { "id": "g", "type": "gradientFill", "shape": "spherical", "color": "#ffff00", "color2": "#008000" } ] } } },
                { "value": "C", "label": "Silindir", "symbols": { "fill": { "type": "fill", "layers": [
                    { "id": "g", "type": "gradientFill", "shape": "cylinder", "color": "#ffffff", "color2": "#000000", "angle": 90.0 } ] } } } ] }),
            "categorized",
        ),
        (
            "kentos-desen.qml",
            parsel.clone(),
            json!({ "type": "single", "symbols": { "fill": { "type": "fill", "layers": [
                { "id": "p", "type": "patternFill", "spacingX": 5.0, "spacingY": 6.0, "unit": "mm", "stagger": true,
                  "angle": 30.0, "offset": [1.0, 2.0],
                  "marker": { "type": "marker", "layers": [
                    { "id": "m", "type": "shape", "shape": "circle", "size": 1.5, "unit": "mm", "fill": "#00aa00" } ] } } ] } } }),
            "single",
        ),
        (
            "kentos-svg.qml",
            nokta.clone(),
            json!({ "type": "single", "symbols": { "marker": { "type": "marker", "layers": [
                { "id": "v", "type": "svg", "asset": drawing, "size": 5.0, "unit": "mm", "fill": "#ff0000",
                  "stroke": "#000000", "rotation": -20.0 } ] } } }),
            "single",
        ),
        (
            "kentos-yazi.qml",
            nokta.clone(),
            json!({ "type": "single", "symbols": { "marker": { "type": "marker", "layers": [
                { "id": "t", "type": "text", "text": "A", "font": "Arial", "size": 6.0, "unit": "mm", "weight": 700,
                  "italic": true, "color": "#aa0000", "rotation": -15.0, "halo": { "color": "#ffffff", "width": 0.4 } } ] } } }),
            "single",
        ),
        (
            "kentos-renkler.qml",
            parsel.clone(),
            json!({ "type": "single", "symbols": { "fill": { "type": "fill", "layers": [
                { "id": "f", "type": "simpleFill", "color": { "expr": "[renk]", "fallback": "#ff0000" } },
                { "id": "o", "type": "simpleLine", "width": 0.4, "unit": "mm",
                  "color": { "expr": "[kenar]", "fallback": "#000000" } } ] } } }),
            "single",
        ),
    ];
    let dir = std::env::temp_dir().join(format!("kentos-qml-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    for (name, layer, renderer, kind) in &looks {
        let set = s
            .call(json!({ "command": "cad.layers.renderer", "input": { "layer": layer, "renderer": renderer } }))
            .expect("answers");
        assert_eq!(set["status"], "completed", "{set}");
        let path = dir.join(name);
        let planned = s
            .call(json!({ "command": "file.export.qml", "op": "plan",
                "input": { "layer": layer, "path": path.display().to_string() } }))
            .expect("answers");
        assert_eq!(planned["status"], "completed", "{planned}");
        assert!(!path.exists(), "plan writes nothing");
        let out = s
            .call(json!({ "command": "file.export.qml",
                "input": { "layer": layer, "path": path.display().to_string() } }))
            .expect("answers");
        assert_eq!(out["status"], "completed", "{out}");
        assert_eq!(out["output"]["bytes"], planned["output"]["bytes"]);
        let text = std::fs::read_to_string(&path).expect("written");
        assert!(text.contains("<renderer-v2"), "{text}");
        let lost = out["output"]["lost"].to_string();
        match *name {
            "kentos-nokta.qml" => assert!(lost.contains("gear"), "{out}"),
            "kentos-aralikli.qml" => assert!(lost.contains("alt sınırı"), "{out}"),
            "kentos-degrade.qml" => assert!(lost.contains("açılı degradenin"), "{out}"),
            "kentos-desen.qml" => assert!(lost.contains("desenin"), "{out}"),
            _ => assert!(out["output"].get("lost").is_none(), "{out}"),
        }
        // Read back into the same layer: the same renderer, but for the graduated bounds and the gear.
        let back = s
            .call(json!({ "command": "file.import.qml",
                "input": { "layer": layer, "path": path.display().to_string() } }))
            .expect("answers");
        assert_eq!(back["status"], "completed", "{back}");
        assert_eq!(back["output"]["kind"], *kind, "{back}");
        let r = &back["output"]["renderer"];
        match *name {
            "kentos-kategorili.qml" => {
                assert_eq!(r["categories"][1]["value"], "B");
                assert_eq!(r["other"]["fill"]["layers"][0]["color"], "#99999980");
                assert_eq!(
                    r["categories"][0]["symbols"]["fill"]["layers"][1]["width"],
                    0.4
                );
            }
            "kentos-kurallar.qml" => {
                assert_eq!(r["rules"][0]["filter"], "[tapulu] = 1");
                assert_eq!(
                    r["rules"][0]["children"][0]["filter"],
                    "[alan] > 1000 ve [ada] <> 'B'"
                );
                assert_eq!(r["rules"][0]["children"][0]["maxScale"], 10000.0);
                assert_eq!(r["rules"][1]["isElse"], true);
            }
            "kentos-cizgi.qml" => {
                let line = &r["symbols"]["line"];
                assert_eq!(line["opacity"], 0.8);
                assert_eq!(line["layers"][0]["dash"], json!([3.0, 1.5]));
                assert_eq!(line["layers"][1]["unit"], "m");
            }
            "kentos-nokta.qml" => {
                let m = &r["symbols"]["marker"]["layers"][0];
                assert_eq!(m["rotation"], -30.0);
                assert_eq!(m["strokeWidth"], 0.3);
            }
            "kentos-tarama.qml" => {
                let l = &r["symbols"]["fill"]["layers"];
                assert_eq!(l[1]["type"], "hatchFill", "{r}");
                assert_eq!(l[1]["angle"], 30.0);
                assert_eq!(l[1]["spacing"], 2.5);
                assert_eq!(l[1]["offset"], 0.5);
                assert_eq!(
                    l[2]["width"],
                    json!({ "expr": "[alan] / 1000", "fallback": 0.5 })
                );
            }
            "kentos-degrade.qml" => {
                let g = |i: usize| &r["categories"][i]["symbols"]["fill"]["layers"][0];
                assert_eq!(
                    (g(0)["shape"].as_str(), g(0)["angle"].as_f64()),
                    (Some("linear"), Some(30.0)),
                    "{r}"
                );
                assert_eq!(
                    (g(0)["color"].as_str(), g(0)["color2"].as_str()),
                    (Some("#ff0000"), Some("#0000ff"))
                );
                assert_eq!(
                    (g(1)["shape"].as_str(), g(1)["color"].as_str()),
                    (Some("spherical"), Some("#ffff00"))
                );
                assert_eq!(
                    (g(2)["shape"].as_str(), g(2)["angle"].as_f64()),
                    (Some("cylinder"), Some(90.0)),
                    "{r}"
                );
            }
            "kentos-desen.qml" => {
                let p = &r["symbols"]["fill"]["layers"][0];
                assert_eq!(p["type"], "patternFill", "{r}");
                assert_eq!(
                    (p["spacingX"].as_f64(), p["spacingY"].as_f64()),
                    (Some(5.0), Some(6.0))
                );
                assert_eq!(p["stagger"], true);
                assert_eq!(p["angle"].as_f64(), Some(30.0));
                assert_eq!(p["offset"], json!([1.0, 2.0]));
                assert_eq!(p["marker"]["layers"][0]["fill"], "#00aa00");
            }
            "kentos-svg.qml" => {
                let v = &r["symbols"]["marker"]["layers"][0];
                assert_eq!(v["type"], "svg", "{r}");
                assert_eq!(
                    v["asset"], drawing,
                    "the drawing the file carried is the library's"
                );
                assert_eq!(v["rotation"].as_f64(), Some(-20.0));
                assert!(text.contains("base64:"), "{text}");
            }
            "kentos-yazi.qml" => {
                let t = &r["symbols"]["marker"]["layers"][0];
                assert_eq!(
                    (t["text"].as_str(), t["font"].as_str(), t["weight"].as_u64()),
                    (Some("A"), Some("Arial"), Some(700))
                );
                assert_eq!(t["italic"], true);
                assert_eq!(t["halo"]["color"], "#ffffff");
                assert_eq!(t["rotation"].as_f64(), Some(-15.0));
            }
            "kentos-renkler.qml" => {
                let l = &r["symbols"]["fill"]["layers"];
                assert_eq!(
                    l[0]["color"],
                    json!({ "expr": "[renk]", "fallback": "#ff0000" }),
                    "{r}"
                );
                assert_eq!(
                    l[1]["color"],
                    json!({ "expr": "[kenar]", "fallback": "#000000" }),
                    "{r}"
                );
            }
            "kentos-isaretli.qml" => {
                let m = &r["symbols"]["line"]["layers"][1];
                assert_eq!(m["type"], "markerLine", "{r}");
                assert_eq!(m["interval"], 4.0);
                assert_eq!(m["offsetAlong"], 1.0);
                let p = &m["marker"]["layers"][0];
                assert_eq!(
                    p["size"],
                    json!({ "expr": "[kat] * 2 + 1", "fallback": 2.0 })
                );
                // Turned twice, the angle comes back as written; a zero angle is the format's default and not written.
                assert_eq!(p["rotation"], json!({ "expr": "[yon]" }));
            }
            _ => {}
        }
        // Written over only when asked.
        let again = s
            .call(json!({ "command": "file.export.qml",
                "input": { "layer": layer, "path": path.display().to_string() } }))
            .expect("answers");
        assert_eq!(again["error"]["code"], "file_exists", "{again}");
        if std::env::var_os("KENTOS_WRITE_QML").is_some() {
            let out_dir = format!(
                "{}/../../../fixtures/qml/v1/out",
                env!("CARGO_MANIFEST_DIR")
            );
            std::fs::create_dir_all(&out_dir).expect("a folder");
            std::fs::copy(&path, format!("{out_dir}/{name}")).expect("kept");
        }
    }
    let missing = s
        .call(json!({ "command": "file.export.qml",
            "input": { "layer": "yok", "path": dir.join("x.qml").display().to_string() } }))
        .expect("answers");
    assert_eq!(missing["error"]["code"], "layer_not_found", "{missing}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn csv_tables_go_out_and_come_back() {
    // docs/adr/0522: the GeoPackage's layers written as CSVs (WKT, its .csvt and .prj) and read back into a new
    // drawing: the same objects, arcs exact; X/Y writes the points and counts the rest. With KENTOS_WRITE_CSV=1 the
    // files go to fixtures/csv/v1/out for scripts/fixtures/csv_exchange_cases.py, which reads them with OGR.
    let src = format!(
        "{}/../../../fixtures/geopackage/v1/qgis.gpkg",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut s = new_drawing();
    let took = s
        .call(json!({ "command": "file.import.gpkg", "input": { "path": src } }))
        .expect("answers");
    assert_eq!(took["status"], "completed", "{took}");
    let id = |name: &str| -> String {
        took["output"]["layers"]
            .as_array()
            .and_then(|ls| ls.iter().find(|l| l["name"] == name))
            .and_then(|l| l["id"].as_str())
            .unwrap_or_else(|| panic!("{name}"))
            .to_owned()
    };
    let dir = std::env::temp_dir().join(format!("kentos-csv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    for name in ["parsel", "yol", "egri"] {
        let path = dir.join(format!("kentos-{name}.csv"));
        let planned = s
            .call(json!({ "command": "file.export.csv", "op": "plan",
                "input": { "path": path.display().to_string(), "layers": [id(name)] } }))
            .expect("answers");
        assert_eq!(planned["status"], "completed", "{planned}");
        assert!(!path.exists(), "plan writes nothing");
        let out = s
            .call(json!({ "command": "file.export.csv",
                "input": { "path": path.display().to_string(), "layers": [id(name)] } }))
            .expect("answers");
        assert_eq!(out["status"], "completed", "{out}");
        assert_eq!(out["output"]["columns"][0], "WKT", "{out}");
        assert!(path.with_extension("csvt").exists() && path.with_extension("prj").exists());
        // Back into a new drawing: the same number of objects, onto a new layer.
        let mut back = new_drawing();
        let got = back
            .call(json!({ "command": "file.import.csv", "input": { "path": path.display().to_string() } }))
            .expect("answers");
        assert_eq!(got["status"], "completed", "{got}");
        assert_eq!(
            got["output"]["objects"],
            took["output"]["tables"]
                .as_array()
                .and_then(|ts| ts.iter().find(|t| t["table"] == name))
                .map(|t| t["objects"].clone())
                .unwrap_or_default(),
            "{name}: {got}"
        );
        if std::env::var_os("KENTOS_WRITE_CSV").is_some() {
            let out_dir = format!(
                "{}/../../../fixtures/csv/v1/out",
                env!("CARGO_MANIFEST_DIR")
            );
            std::fs::create_dir_all(&out_dir).expect("a folder");
            for ext in ["csv", "csvt", "prj"] {
                std::fs::copy(
                    path.with_extension(ext),
                    format!("{out_dir}/kentos-{name}.{ext}"),
                )
                .expect("kept");
            }
        }
    }
    // X/Y: the points only, the rest counted.
    let path = dir.join("noktalar.csv");
    let out = s
        .call(json!({ "command": "file.export.csv",
            "input": { "path": path.display().to_string(), "geometry": "xy", "separator": "semicolon" } }))
        .expect("answers");
    assert_eq!(out["status"], "completed", "{out}");
    assert_eq!(out["output"]["columns"][0], "X");
    assert!(
        out["output"]["left"]["alan"].as_u64().unwrap_or(0) > 0,
        "{out}"
    );
    assert_eq!(out["warnings"][0]["code"], "export_losses", "{out}");
    let again = s
        .call(json!({ "command": "file.export.csv",
            "input": { "path": path.display().to_string(), "geometry": "xy" } }))
        .expect("answers");
    assert_eq!(again["error"]["code"], "file_exists", "{again}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn flatgeobufs_go_out_and_come_back() {
    // docs/adr/0544: the GeoPackage's layers written as FlatGeobufs (with the spatial index when every object has a
    // position) and read back into a new drawing: the same objects, arcs exact; the whole drawing in one file with
    // its `katman` column. With KENTOS_WRITE_FGB=1 the files go to fixtures/fgb/v1/out for
    // scripts/fixtures/fgb_exchange_cases.py, which reads them with OGR.
    let src = format!(
        "{}/../../../fixtures/geopackage/v1/qgis.gpkg",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut s = new_drawing();
    let took = s
        .call(json!({ "command": "file.import.gpkg", "input": { "path": src } }))
        .expect("answers");
    assert_eq!(took["status"], "completed", "{took}");
    let id = |name: &str| -> String {
        took["output"]["layers"]
            .as_array()
            .and_then(|ls| ls.iter().find(|l| l["name"] == name))
            .and_then(|l| l["id"].as_str())
            .unwrap_or_else(|| panic!("{name}"))
            .to_owned()
    };
    let dir = std::env::temp_dir().join(format!("kentos-fgb-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let mut written = Vec::new();
    for (name, layers) in [
        ("parsel", vec![id("parsel")]),
        ("yol", vec![id("yol")]),
        ("nokta", vec![id("nokta")]),
        ("egri", vec![id("egri")]),
        ("egri_yol", vec![id("egri_yol")]),
        ("hepsi", Vec::new()),
    ] {
        let path = dir.join(format!("kentos-{name}.fgb"));
        let planned = s
            .call(json!({ "command": "file.export.fgb", "op": "plan",
                "input": { "path": path.display().to_string(), "layers": layers } }))
            .expect("answers");
        assert_eq!(planned["status"], "completed", "{planned}");
        assert!(!path.exists(), "plan writes nothing");
        let out = s
            .call(json!({ "command": "file.export.fgb",
                "input": { "path": path.display().to_string(), "layers": layers } }))
            .expect("answers");
        assert_eq!(out["status"], "completed", "{out}");
        assert_eq!(
            out["output"], planned["output"],
            "plan says what execute writes"
        );
        let mut back = new_drawing();
        let got = back
            .call(json!({ "command": "file.import.fgb", "input": { "path": path.display().to_string() } }))
            .expect("answers");
        assert_eq!(got["status"], "completed", "{got}");
        assert_eq!(
            got["output"]["objects"], out["output"]["features"],
            "{name}: {got}"
        );
        written.push((name, path));
    }
    if std::env::var_os("KENTOS_WRITE_FGB").is_some() {
        let out_dir = format!(
            "{}/../../../fixtures/fgb/v1/out",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::create_dir_all(&out_dir).expect("a folder");
        for (name, path) in &written {
            std::fs::copy(path, format!("{out_dir}/kentos-{name}.fgb")).expect("kept");
        }
    }
    let again = s
        .call(json!({ "command": "file.export.fgb",
            "input": { "path": written[0].1.display().to_string(), "layers": [id("parsel")] } }))
        .expect("answers");
    assert_eq!(again["error"]["code"], "file_exists", "{again}");
    let broken = dir.join("bozuk.fgb");
    std::fs::write(&broken, b"fgb\x03fgb\x00\xff\xff\xff\xff").expect("written");
    let refused = s
        .call(json!({ "command": "file.import.fgb", "input": { "path": broken.display().to_string() } }))
        .expect("answers");
    assert_eq!(refused["error"]["code"], "import_unreadable", "{refused}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn gmls_go_out_and_come_back() {
    // docs/adr/0545: the GeoPackage's layers written as GML 3.2 with their schema and read back into a new drawing:
    // the same objects, arcs exact; the whole drawing in one file with a feature type for each layer; WGS 84 with
    // the axes latitude first. With KENTOS_WRITE_GML=1 the files go to fixtures/gml/v1/out for
    // scripts/fixtures/gml_exchange_cases.py, which reads them with OGR; and the fixtures' GML (GDAL's) read and
    // written again go to fixtures/gml/v1/geri.
    let src = format!(
        "{}/../../../fixtures/geopackage/v1/qgis.gpkg",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut s = new_drawing();
    let took = s
        .call(json!({ "command": "file.import.gpkg", "input": { "path": src } }))
        .expect("answers");
    assert_eq!(took["status"], "completed", "{took}");
    let id = |name: &str| -> String {
        took["output"]["layers"]
            .as_array()
            .and_then(|ls| ls.iter().find(|l| l["name"] == name))
            .and_then(|l| l["id"].as_str())
            .unwrap_or_else(|| panic!("{name}"))
            .to_owned()
    };
    let dir = std::env::temp_dir().join(format!("kentos-gml-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let mut written: Vec<(String, std::path::PathBuf)> = Vec::new();
    for (name, layers) in [
        ("parsel", vec![id("parsel")]),
        ("yol", vec![id("yol")]),
        ("nokta", vec![id("nokta")]),
        ("egri", vec![id("egri")]),
        ("egri_yol", vec![id("egri_yol")]),
        ("hepsi", Vec::new()),
    ] {
        let path = dir.join(format!("kentos-{name}.gml"));
        let planned = s
            .call(json!({ "command": "file.export.gml", "op": "plan",
                "input": { "path": path.display().to_string(), "layers": layers } }))
            .expect("answers");
        assert_eq!(planned["status"], "completed", "{planned}");
        assert!(!path.exists(), "plan writes nothing");
        let out = s
            .call(json!({ "command": "file.export.gml",
                "input": { "path": path.display().to_string(), "layers": layers } }))
            .expect("answers");
        assert_eq!(out["status"], "completed", "{out}");
        assert_eq!(
            out["output"], planned["output"],
            "plan says what execute writes"
        );
        assert!(
            path.with_extension("xsd").exists(),
            "the schema is beside the file"
        );
        let mut back = new_drawing();
        let got = back
            .call(json!({ "command": "file.import.gml", "input": { "path": path.display().to_string() } }))
            .expect("answers");
        assert_eq!(got["status"], "completed", "{got}");
        assert_eq!(
            got["output"]["objects"], out["output"]["features"],
            "{name}: {got}"
        );
        if name == "hepsi" {
            assert_eq!(
                got["output"]["tables"].as_array().map(Vec::len),
                Some(6),
                "a type for each layer: {got}"
            );
        }
        written.push((name.to_owned(), path));
    }
    // WGS 84: the axes go latitude first and come back longitude first.
    let mut wgs = wgs_drawing();
    let yer = format!(
        "{}/../../../fixtures/geopackage/v1/wgs84.gpkg",
        env!("CARGO_MANIFEST_DIR")
    );
    let took = wgs
        .call(json!({ "command": "file.import.gpkg", "input": { "path": yer } }))
        .expect("answers");
    assert_eq!(took["status"], "completed", "{took}");
    let path = dir.join("kentos-yer.gml");
    let out = wgs
        .call(json!({ "command": "file.export.gml", "input": { "path": path.display().to_string() } }))
        .expect("answers");
    assert_eq!(out["status"], "completed", "{out}");
    let text = std::fs::read_to_string(&path).expect("written");
    assert!(text.contains("urn:ogc:def:crs:EPSG::4326"), "{text}");
    assert!(
        text.contains("<gml:pos>39.9208 32.8541</gml:pos>"),
        "latitude first: {text}"
    );
    let back = wgs_drawing()
        .call(json!({ "command": "file.import.gml", "input": { "path": path.display().to_string() } }))
        .expect("answers");
    assert_eq!(back["status"], "completed", "{back}");
    written.push(("yer".to_owned(), path));
    // The fixtures read and written again.
    let mut redone: Vec<(String, std::path::PathBuf)> = Vec::new();
    for entry in std::fs::read_dir(gml_fixture("")).expect("the fixtures") {
        let p = entry.expect("an entry").path();
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        let skip = [
            "bozuk.gml",
            "xml-degil.gml",
            "kesik.gml",
            "crs84.gml",
            "bos.gml",
        ];
        if p.extension().is_none_or(|e| e != "gml") || skip.contains(&name.as_str()) {
            continue;
        }
        let mut drawing = if name == "yer.gml" {
            wgs_drawing()
        } else {
            new_drawing()
        };
        let got = drawing
            .call(json!({ "command": "file.import.gml", "input": { "path": p.display().to_string() } }))
            .expect("answers");
        assert_eq!(got["status"], "completed", "{name}: {got}");
        let to = dir.join(format!("geri-{name}"));
        let out = drawing
            .call(json!({ "command": "file.export.gml", "input": { "path": to.display().to_string() } }))
            .expect("answers");
        assert_eq!(out["status"], "completed", "{name}: {out}");
        redone.push((name, to));
    }
    if std::env::var_os("KENTOS_WRITE_GML").is_some() {
        let base = gml_fixture("");
        for (sub, files) in [("out", &written), ("geri", &redone)] {
            let to = format!("{base}{sub}");
            std::fs::create_dir_all(&to).expect("a folder");
            for (name, path) in files {
                let stem = if sub == "out" {
                    format!("kentos-{name}")
                } else {
                    name.trim_end_matches(".gml").to_owned()
                };
                std::fs::copy(path, format!("{to}/{stem}.gml")).expect("kept");
                std::fs::copy(path.with_extension("xsd"), format!("{to}/{stem}.xsd"))
                    .expect("kept");
            }
        }
    }
    let again = s
        .call(json!({ "command": "file.export.gml",
            "input": { "path": written[0].1.display().to_string(), "layers": [id("parsel")] } }))
        .expect("answers");
    assert_eq!(again["error"]["code"], "file_exists", "{again}");
    let noschema = dir.join("sema-yok.gml");
    let out = s
        .call(json!({ "command": "file.export.gml",
            "input": { "path": noschema.display().to_string(), "layers": [id("nokta")], "schema": false } }))
        .expect("answers");
    assert_eq!(out["status"], "completed", "{out}");
    assert!(
        !noschema.with_extension("xsd").exists(),
        "no schema was asked for"
    );
    assert!(
        !std::fs::read_to_string(&noschema)
            .expect("written")
            .contains("schemaLocation")
    );
    let as_schema = dir.join("ad.xsd");
    let refused = s
        .call(json!({ "command": "file.export.gml", "input": { "path": as_schema.display().to_string() } }))
        .expect("answers");
    assert_eq!(refused["error"]["code"], "invalid_file_path", "{refused}");
    let missing = s
        .call(json!({ "command": "file.export.gml",
            "input": { "path": dir.join("yok.gml").display().to_string(), "layers": ["yok"] } }))
        .expect("answers");
    assert_eq!(missing["error"]["code"], "layer_not_found", "{missing}");
    let broken = dir.join("bozuk.gml");
    std::fs::write(&broken, b"<a><b></a>").expect("written");
    let refused = s
        .call(json!({ "command": "file.import.gml", "input": { "path": broken.display().to_string() } }))
        .expect("answers");
    assert_eq!(refused["error"]["code"], "import_unreadable", "{refused}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn xyz_files_go_out() {
    // docs/adr/0545: the GeoPackage's points and vertices as X Y Z lines. With KENTOS_WRITE_XYZ=1 the files go to
    // fixtures/xyz/v1/out for scripts/fixtures/gml_exchange_cases.py, which makes the lines from OGR's geometries.
    let src = format!(
        "{}/../../../fixtures/geopackage/v1/qgis.gpkg",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut s = new_drawing();
    let took = s
        .call(json!({ "command": "file.import.gpkg", "input": { "path": src } }))
        .expect("answers");
    assert_eq!(took["status"], "completed", "{took}");
    let id = |name: &str| -> String {
        took["output"]["layers"]
            .as_array()
            .and_then(|ls| ls.iter().find(|l| l["name"] == name))
            .and_then(|l| l["id"].as_str())
            .unwrap_or_else(|| panic!("{name}"))
            .to_owned()
    };
    let dir = std::env::temp_dir().join(format!("kentos-xyz-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let cases = [
        ("nokta", json!({ "layers": [id("nokta")] })),
        (
            "yol",
            json!({ "layers": [id("yol")], "vertices": "all", "separator": "comma", "decimals": 3, "header": true }),
        ),
        (
            "parsel",
            json!({ "layers": [id("parsel")], "vertices": "all" }),
        ),
        (
            "egri",
            json!({ "layers": [id("egri")], "vertices": "all", "separator": "semicolon" }),
        ),
        (
            "egri_yol",
            json!({ "layers": [id("egri_yol")], "vertices": "all", "separator": "tab" }),
        ),
        ("hepsi", json!({ "vertices": "all" })),
        (
            "hepsi-kotlu",
            json!({ "vertices": "all", "withoutZ": "skip" }),
        ),
    ];
    let mut written = Vec::new();
    for (name, extra) in cases {
        let path = dir.join(format!("xyz-{name}.xyz"));
        let mut input = extra.clone();
        input["path"] = json!(path.display().to_string());
        let planned = s
            .call(json!({ "command": "file.export.xyz", "op": "plan", "input": input }))
            .expect("answers");
        assert_eq!(planned["status"], "completed", "{planned}");
        assert!(!path.exists(), "plan writes nothing");
        let out = s
            .call(json!({ "command": "file.export.xyz", "input": input }))
            .expect("answers");
        assert_eq!(out["status"], "completed", "{out}");
        assert_eq!(
            out["output"], planned["output"],
            "plan says what execute writes"
        );
        let text = std::fs::read_to_string(&path).expect("written");
        let lines = text.lines().count() as u64 - u64::from(input["header"] == true);
        assert_eq!(out["output"]["points"], lines, "{name}");
        assert_eq!(out["output"]["srid"], 5256);
        written.push((name, path));
    }
    // A layer of areas has no points: said, and what to ask for.
    let none = s
        .call(json!({ "command": "file.export.xyz",
            "input": { "path": dir.join("yok.xyz").display().to_string(), "layers": [id("parsel")] } }))
        .expect("answers");
    assert_eq!(none["error"]["code"], "nothing_to_export", "{none}");
    let too_many = s
        .call(json!({ "command": "file.export.xyz",
            "input": { "path": dir.join("cok.xyz").display().to_string(), "decimals": 16 } }))
        .expect("answers");
    assert_eq!(too_many["error"]["code"], "invalid_input", "{too_many}");
    let again = s
        .call(json!({ "command": "file.export.xyz",
            "input": { "path": written[0].1.display().to_string(), "layers": [id("nokta")] } }))
        .expect("answers");
    assert_eq!(again["error"]["code"], "file_exists", "{again}");
    if std::env::var_os("KENTOS_WRITE_XYZ").is_some() {
        let to = format!(
            "{}/../../../fixtures/xyz/v1/out",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::create_dir_all(&to).expect("a folder");
        for (name, path) in &written {
            std::fs::copy(path, format!("{to}/kentos-{name}.xyz")).expect("kept");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A Shapefile, a GeoJSON file and a KML go into a drawing as the product commands (docs/adr/0563): each is one
/// recorded step under its command's name, the plan says what execute takes, the file's system is a question the
/// input answers, and the journal replays on another drawing.
#[test]
fn gis_files_are_taken_in_by_their_commands() {
    let mut s = new_drawing();
    for (command, name, srid, objects) in [
        ("file.import.shp", "nokta.shp", None, 1),
        ("file.import.shp", "katmanlar.zip", None, 5),
        ("file.import.geojson", "katmanli.geojson", None, 3),
        (
            "file.import.geojson",
            "parsel-rfc7946.geojson",
            Some(4326),
            2,
        ),
        ("file.import.kml", "nokta.kml", Some(4326), 1),
    ] {
        let mut input = json!({ "path": gis_fixture(name) });
        if srid.is_some() {
            input["reproject"] = json!(true);
        }
        let planned = s
            .call(json!({ "command": command, "op": "plan", "input": input }))
            .expect("answers");
        assert_eq!(planned["status"], "completed", "{name}: {planned}");
        let took = s
            .call(json!({ "command": command, "input": input }))
            .expect("answers");
        assert_eq!(took["status"], "completed", "{name}: {took}");
        assert_eq!(took["output"]["objects"], objects, "{name}: {took}");
        assert_eq!(
            took["output"]["objects"], planned["output"]["objects"],
            "{name}"
        );
        assert_eq!(
            took["output"]["moved"].is_object(),
            srid.is_some(),
            "{name}: {took}"
        );
    }
    // The system is a question: WGS 84 coordinates are not moved unless asked.
    let refused = s
        .call(json!({ "command": "file.import.geojson",
            "input": { "path": gis_fixture("nokta-rfc7946.geojson") } }))
        .expect("answers");
    assert_eq!(refused["error"]["code"], "crs_mismatch", "{refused}");
    assert_eq!(refused["error"]["path"], "reproject");
    // Each import is a row of the journal named by the command, and the journal replays on another drawing.
    let journal = s.journal();
    let rows: Vec<&str> = journal["calls"]
        .as_array()
        .expect("rows")
        .iter()
        .filter_map(|r| r["command"].as_str())
        .filter(|c| c.starts_with("file.import."))
        .collect();
    assert_eq!(
        rows,
        [
            "file.import.shp",
            "file.import.shp",
            "file.import.geojson",
            "file.import.geojson",
            "file.import.kml"
        ]
    );
    let mut other = new_drawing();
    let report = other.replay(journal).expect("replays");
    assert!(
        report["steps"]
            .as_array()
            .expect("steps")
            .iter()
            .filter(|r| r["command"]
                .as_str()
                .is_some_and(|c| c.starts_with("file.import.")))
            .all(|r| r["outcome"] == "same"),
        "{report}"
    );
}

#[test]
fn explicit_selection_is_atomic_and_never_an_edit() {
    let mut s = new_drawing();
    let active = s.summary()["activeLayer"]
        .as_str()
        .expect("active")
        .to_owned();
    let uid = created(
        &s.run("cad.polygon.create", None, Op::Execute, square(&active))
            .expect("created"),
    );
    let before = s.summary();
    assert_eq!(s.select(&json!([uid, uid])).expect("select"), 1);
    assert_eq!(s.selection(), vec![uid.clone()]);
    for bad in [
        Value::Null,
        json!("bad"),
        json!([uid, 17]),
        json!([uid, "missing"]),
    ] {
        assert!(s.select(&bad).is_err());
        assert_eq!(s.selection(), vec![uid.clone()]);
    }
    assert_eq!(s.summary(), before, "selection changes no document state");
    assert!(
        new_drawing().selection().is_empty(),
        "sessions are isolated"
    );
    let _ = s
        .run(
            "cad.entities.delete",
            None,
            Op::Execute,
            json!({"uids":[uid]}),
        )
        .expect("delete");
    assert!(s.selection().is_empty());
}

#[test]
fn nested_dynamic_exports_keep_default_visibility_values_transforms_and_reuse_static_variants() {
    use kentos_commands::{BlockDefinition, DrawingUnit, DxfReadOptions, Entity};
    for unit in [DrawingUnit::Mm, DrawingUnit::M] {
        let mut raw: Value = serde_json::from_str(include_str!(
            "../../../../../fixtures/kcad/v2/dynamic-blocks.json"
        ))
        .unwrap();
        raw["settings"]["drawingUnit"] = json!(unit);
        let source = raw["blocks"][0]["id"].clone();
        let visibility = raw["blocks"][0]["dynamic"]["parameters"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|p| p["kind"] == "visibility")
            .unwrap();
        visibility["states"].as_array_mut().unwrap().reverse();
        let parent = "0192f5a1-2900-7000-8000-0000000000e1";
        raw["blocks"].as_array_mut().unwrap().push(json!({
            "id":parent,"name":"Giriş","base":{"x":0.,"y":0.},"units":"m","entities":[{
                "kind":"insert","id":1,"layerId":"","attrs":{},"block":source,"p":{"x":0.,"y":0.},"scale":1.,"rotation":0.,"parameters":{"Genişlik":1.2}
            }]
        }));
        raw["entities"] = json!([
            {"kind":"insert","id":1,"layerId":"kapilar","attrs":{},"block":source,"p":{"x":0.,"y":0.},"scale":1.,"rotation":0.},
            {"kind":"insert","id":2,"layerId":"kapilar","attrs":{},"block":parent,"p":{"x":10.,"y":20.},"scale":2.,"rotation":std::f64::consts::FRAC_PI_2},
            {"kind":"insert","id":3,"layerId":"kapilar","attrs":{},"block":parent,"p":{"x":20.,"y":20.},"scale":1.,"rotation":0.},
            {"kind":"insert","id":4,"layerId":"kapilar","attrs":{},"block":source,"p":{"x":4.,"y":0.},"scale":1.,"rotation":0.,"parameters":{"Görünüş":"Açılım"}}
        ]);
        raw["uids"] = json!(
            (1..=4)
                .map(|n| format!("0192f5a1-2900-7000-8000-{n:012x}"))
                .collect::<Vec<_>>()
        );
        let snapshot: kentos_commands::DocumentSnapshotV2 = serde_json::from_value(raw).unwrap();
        let mut session =
            Session::from_bytes(&kentos_kcad::encode_verified(&snapshot).unwrap()).unwrap();
        let before = session.to_bytes().unwrap();
        let dir = scratch("nested-static-blocks");
        let path = dir.join("nested.dxf");
        let plan = session
            .call(json!({"command":"file.export.dxf","op":"plan","input":{"path":path}}))
            .unwrap();
        assert_eq!(plan["status"], "completed", "{plan}");
        assert!(!path.exists());
        assert_eq!(session.to_bytes().unwrap(), before);
        let result = session
            .call(json!({"command":"file.export.dxf","input":{"path":path}}))
            .unwrap();
        assert_eq!(result["status"], "completed", "{result}");
        assert_eq!(session.to_bytes().unwrap(), before);
        let notes = result["output"]["report"]["notes"].as_array().unwrap();
        assert!(
            notes.iter().any(|n| n["what"] == "Dinamik blok"
                && n["reason"].as_str().unwrap().contains("İç içe")
                && n["severity"] == "warning"),
            "{notes:?}"
        );
        let bytes = std::fs::read(&path).unwrap();
        let read = kentos_formats::dxf::read(
            &bytes,
            &DxfReadOptions {
                unit: Some(unit),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(read.blocks.iter().all(|b| b.dynamic.is_none()));
        assert!(
            read.entities
                .iter()
                .all(|e| !matches!(e,Entity::Insert(i) if !i.parameters.is_empty()))
        );
        assert!(
            read.blocks
                .iter()
                .flat_map(|b| &b.entities)
                .all(|e| !matches!(e,Entity::Insert(i) if !i.parameters.is_empty()))
        );
        let parent: &BlockDefinition = read.blocks.iter().find(|b| b.name == "Giriş").unwrap();
        let Entity::Insert(child) = &parent.entities[0] else {
            panic!("nested insert")
        };
        let nested = read.blocks.iter().find(|b| b.id == child.block).unwrap();
        assert_eq!(
            read.blocks.iter().filter(|b| b.name == nested.name).count(),
            1,
            "shared parent reuses one child variant"
        );
        let placing = kentos_formats::blocks::Placing::new(&read.blocks);
        let inserts = read
            .entities
            .iter()
            .filter_map(|e| {
                if let Entity::Insert(i) = e {
                    Some(i)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(inserts.len(), 4);
        let direct = placing.placed(inserts[0]);
        assert_eq!(
            direct
                .iter()
                .filter(|e| matches!(e, Entity::Line(_)))
                .count(),
            3
        );
        assert!(!direct.iter().any(|e| matches!(e, Entity::Arc(_))));
        let transformed = placing.placed(inserts[1]);
        assert_eq!(transformed.len(), 3);
        assert!(transformed.iter().any(|e|matches!(e,Entity::Line(l) if (l.a.x-10.).abs()<1e-8&&(l.a.y-20.).abs()<1e-8&&(l.b.x-7.6).abs()<1e-8&&(l.b.y-20.).abs()<1e-8)),"{transformed:?}");
        let alternative = placing.placed(inserts[3]);
        assert!(
            alternative
                .iter()
                .any(|e| matches!(e,Entity::Arc(a) if (a.r-0.9).abs()<1e-8))
        );
        let other = dir.join("same.dxf");
        session
            .call(json!({"command":"file.export.dxf","input":{"path":other}}))
            .unwrap();
        assert_eq!(
            std::fs::read(other).unwrap(),
            bytes,
            "repeat export deterministic"
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
