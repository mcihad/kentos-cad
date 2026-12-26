//! The layers of a drawing in the file's own LAYER table (docs/adr/9507): what another program reads, and what KentOS
//! reads when the file is no longer the drawing it wrote.
use super::*;
use std::path::Path;

use kentos_commands::DwgVersion;
use kentos_formats::watch::Quiet;
use kentos_native_application::cad_open::{Format, Opened, open_in};
use kentos_native_application::cad_own::Kept;

fn done(s: &mut Session, command: &str, input: Value) -> Value {
    let answer = s
        .call(json!({ "command": command, "input": input }))
        .expect("runs");
    assert_eq!(answer["status"], "completed", "{answer}");
    answer
}

fn layer(s: &mut Session, name: &str, more: Value) -> String {
    let mut input = json!({ "operation": "add", "name": name });
    for (k, v) in more.as_object().into_iter().flatten() {
        input[k] = v.clone();
    }
    done(s, "cad.layers.edit", input)["output"]["layer"]
        .as_str()
        .expect("its id")
        .to_owned()
}

/// A drawing with one point and layers holding nothing: a locked, a hidden and a frozen one, the active one too.
fn layered() -> Session {
    let mut s = Session::new(&kentos_headless::new_drawing(&json!({})).expect("a drawing"))
        .expect("a session");
    let on = layer(&mut s, "A-WALL", json!({ "color": "#FF8800" }));
    done(
        &mut s,
        "cad.point.create",
        json!({ "layerId": on, "p": { "x": 12.25, "y": 3.5 } }),
    );
    layer(&mut s, "A-LOCK", json!({ "locked": true }));
    layer(&mut s, "A-HIDE", json!({ "visible": false }));
    let cold = layer(&mut s, "A-COLD", json!({}));
    done(
        &mut s,
        "cad.layers.set",
        json!({ "operation": "frozen", "layer": cold, "value": true }),
    );
    // Each property the format's layer record has (docs/adr/9507 §5–§7).
    let all = layer(
        &mut s,
        "A-PROP",
        json!({ "color": "aci:30", "lineWeightDefault": true, "transparency": 0.4 }),
    );
    for set in [
        json!({ "operation": "describe", "layer": all, "description": "Taşıyıcı akslar" }),
        json!({ "operation": "viewportFrozen", "layer": all, "value": true }),
        json!({ "operation": "plot", "layer": all, "value": false }),
    ] {
        done(&mut s, "cad.layers.set", set);
    }
    layer(
        &mut s,
        "A-THIN",
        json!({ "color": "aci:7", "lineWeight": 0.0 }),
    );
    layer(
        &mut s,
        "A-QUARTER",
        json!({ "color": "#FF7F00", "lineWeight": 0.25 }),
    );
    let made = done(
        &mut s,
        "cad.point.create",
        json!({ "layerId": all, "p": { "x": 5.0, "y": 6.0 } }),
    );
    let point = made["output"]["uid"].as_str().expect("its id").to_owned();
    for set in [
        json!({ "uids": [point], "operation": "color", "color": "aci:5" }),
        json!({ "uids": [point], "operation": "lineWeight", "lineWeightDefault": true }),
    ] {
        done(&mut s, "cad.entities.set", set);
    }
    layer(&mut s, "A-NOW", json!({ "activate": true }));
    s
}

/// The files `s` saves, as (its name, its bytes).
pub(super) fn saved(s: &mut Session, dir: &Path) -> Vec<(&'static str, Vec<u8>)> {
    ["plan.dxf", "plan.dwg"]
        .into_iter()
        .map(|name| {
            let path = dir.join(name);
            s.save(Some(&path)).expect("saves");
            (name, std::fs::read(&path).expect("the file"))
        })
        .collect()
}

/// `bytes` as another program leaves it: the point moved, everything else as it was.
fn changed(name: &str, bytes: &[u8]) -> (Vec<u8>, Format) {
    let moved = |dxf: &[u8]| {
        let text = String::from_utf8(dxf.to_vec()).expect("UTF-8");
        let mut hits = 0;
        let text: Vec<String> = text
            .lines()
            .map(|l| {
                if l.trim() == "12.25" {
                    hits += 1;
                    l.replace("12.25", "12.75")
                } else {
                    l.to_owned()
                }
            })
            .collect();
        assert!(hits > 0, "the point's own number");
        (text.join("\n") + "\n").into_bytes()
    };
    if name.ends_with(".dxf") {
        return (moved(bytes), Format::Dxf);
    }
    let read = kentos_dwg::bridge(bytes, &mut Quiet).expect("the codec reads it");
    let again = kentos_dwg::encode(&moved(read.dxf()), DwgVersion::AC1032).expect("writes");
    (again, Format::Dwg)
}

pub(super) fn reopened(name: &str, bytes: &[u8]) -> Opened {
    let (bytes, format) = changed(name, bytes);
    let opened = open_in(Path::new(name), &bytes, format, None, &mut Quiet)
        .unwrap_or_else(|e| panic!("{name}: {}", e.message));
    assert_eq!(opened.kept, Kept::Changed, "{name}");
    opened
}

#[test]
fn the_file_s_own_table_holds_every_layer_and_the_active_one() {
    let dir = scratch("layer-table");
    for (name, bytes) in saved(&mut layered(), &dir) {
        let opened = reopened(name, &bytes);
        let layers = opened.document.layers();
        let seen = |n: &str| {
            let l = layers
                .leaves()
                .into_iter()
                .find(|l| l.name == n)
                .unwrap_or_else(|| panic!("{name}: {n} yok"));
            (l.visible, l.locked, l.frozen == Some(true))
        };
        assert_eq!(seen("A-WALL"), (true, false, false), "{name}");
        assert_eq!(seen("A-LOCK"), (true, true, false), "{name}");
        assert_eq!(seen("A-HIDE"), (false, false, false), "{name}");
        assert_eq!(seen("A-COLD"), (true, false, true), "{name}");
        let active = layers.get(layers.active()).expect("the active layer");
        assert_eq!(active.name, "A-NOW", "{name}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Colour numbers, the default weight apart from 0 and 0.25, transparency, description, plotting and the freeze in new
/// viewports: each from the layer's own record.
#[test]
fn every_property_of_a_layer_is_in_its_record() {
    let dir = scratch("layer-properties");
    for (name, bytes) in saved(&mut layered(), &dir) {
        let opened = reopened(name, &bytes);
        let layers = opened.document.layers();
        let of = |n: &str| {
            layers
                .leaves()
                .into_iter()
                .find(|l| l.name == n)
                .unwrap_or_else(|| panic!("{name}: {n} yok"))
        };
        let all = of("A-PROP");
        assert_eq!(all.style.color, "aci:30", "{name}");
        assert!(all.style.default_weight(), "{name}");
        assert_eq!(all.style.transparency, Some(0.4), "{name}");
        assert_eq!(
            all.description.as_deref(),
            Some("Taşıyıcı akslar"),
            "{name}"
        );
        assert_eq!(all.viewport_frozen, Some(true), "{name}");
        assert_eq!(all.plot, Some(false), "{name}");
        let thin = of("A-THIN");
        assert_eq!(
            (thin.style.color.as_str(), thin.style.line_weight),
            ("ink", 0.0),
            "{name}"
        );
        assert!(!thin.style.default_weight(), "{name}");
        let quarter = of("A-QUARTER");
        assert_eq!(quarter.style.color.to_uppercase(), "#FF7F00", "{name}");
        assert_eq!(quarter.style.line_weight, 0.25, "{name}");
        assert!(!quarter.style.default_weight(), "{name}");
        assert_eq!(quarter.viewport_frozen, None, "{name}");
        let point = opened
            .document
            .entities()
            .find(|e| e.base().layer_id == all.id)
            .expect("its point");
        assert_eq!(point.base().color.as_deref(), Some("aci:5"), "{name}");
        assert_eq!(point.base().line_weight, Some(0.25), "{name}");
        assert!(point.base().look.line_weight_default, "{name}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// The same files left in `.run/layers/` for a reader outside the program:
/// `cargo test -p kentos-headless --test headless layer_table::files -- --ignored`.
#[test]
#[ignore = "writes files for another reader"]
fn files() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../.run/layers");
    std::fs::create_dir_all(&dir).expect("the folder");
    saved(&mut layered(), &dir);
}
