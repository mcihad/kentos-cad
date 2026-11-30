//! The shared cases (fixtures/image/v1/edit-cases.json, scripts/fixtures/image_edit_cases.py): their pixels made by
//! Pillow and by the ADR's brightness rule written out in Python, without this crate.

use kentos_image_edit::{Edit, Raster, apply};
use serde_json::Value;

fn cases() -> Value {
    let text = include_str!("../../../../../fixtures/image/v1/edit-cases.json");
    serde_json::from_str(text).expect("the cases read")
}

fn raster(v: &Value) -> Raster {
    let hex = v["rgba"].as_str().expect("pixels");
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
        .collect();
    Raster::new(
        v["width"].as_u64().expect("a width") as u32,
        v["height"].as_u64().expect("a height") as u32,
        bytes,
    )
    .expect("as many pixels as its size")
}

fn edits(v: &Value) -> Vec<Edit> {
    serde_json::from_value(v.clone()).expect("the edits read as a command sends them")
}

#[test]
fn each_edit_gives_the_references_pixels() {
    let all = cases();
    let source = raster(&all["source"]);
    let list = all["cases"].as_array().expect("cases");
    assert!(list.len() >= 20);
    for case in list {
        let name = case["name"].as_str().expect("a name");
        let got =
            apply(source.clone(), &edits(&case["edits"])).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(got, raster(&case["expected"]), "{name}");
    }
}

#[test]
fn an_edit_that_cannot_be_made_refuses_them_all_and_says_why() {
    let all = cases();
    let source = raster(&all["source"]);
    for case in all["refused"].as_array().expect("refusals") {
        let name = case["name"].as_str().expect("a name");
        let says = case["says"].as_str().expect("words");
        match apply(source.clone(), &edits(&case["edits"])) {
            Err(e) => assert!(e.to_string().contains(says), "{name}: {e}"),
            Ok(_) => panic!("{name}: made"),
        }
    }
}

#[test]
fn each_exif_orientation_is_made_upright_as_the_reference_does() {
    let all = cases();
    let source = raster(&all["source"]);
    for case in all["orientations"].as_array().expect("orientations") {
        let n = case["orientation"].as_u64().expect("1-8") as u16;
        assert_eq!(source.clone().oriented(n), raster(case), "orientation {n}");
    }
}
