//! The writers that move into WGS 84, GPX and RFC 7946 GeoJSON (docs/adr/0222
//! §5, §7), against fixtures/formats/v1/wgs84/ (scripts/fixtures/
//! wgs84_write_cases.py writes the inputs and, with --check, holds the files
//! written here to them with PROJ, no KentOS code): each writer's bytes as
//! committed (`KENTOS_WRITE_WGS84=1` rewrites them), and what it says.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use kentos_contracts::{ExportReport, GeoJsonWriteInput, GpxWriteInput};
use kentos_formats::wgs84::{DROPPED_Z, WGS84, Zs};
use kentos_formats::{geojson, gnss::gpx, gnss::gpx_write};
use kentos_geometry_core::api::json::{FromJson, Json};
use kentos_geometry_core::crs::{Choice, System, transform_in};
use serde_json::Value;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/formats/v1/wgs84")
}

fn parsed<T: FromJson>(v: &Value) -> T {
    T::from_json(&Json::parse(&v.to_string()).expect("JSON")).expect("the value")
}

#[test]
fn the_writers_write_as_committed() {
    let mut names: Vec<String> = std::fs::read_dir(dir())
        .expect("wgs84/")
        .filter_map(|e| {
            let p = e.ok()?.path();
            Some(
                p.file_name()?
                    .to_str()?
                    .strip_suffix(".case.json")?
                    .to_owned(),
            )
        })
        .collect();
    names.sort();
    assert!(names.len() >= 3);
    let update = std::env::var_os("KENTOS_WRITE_WGS84").is_some();
    for name in names {
        let case: Value = serde_json::from_str(
            &std::fs::read_to_string(dir().join(format!("{name}.case.json"))).expect("the case"),
        )
        .expect("JSON");
        let from: System = parsed(&case["system"]);
        let choices: Vec<Choice> = parsed(&case["choices"]);
        let format = case["format"].as_str().expect("a format");
        let (bytes, report) = match format {
            "gpx" => {
                let input: GpxWriteInput =
                    serde_json::from_value::<gpx_write::WriteInput>(case["input"].clone())
                        .map(|w| w.0)
                        .unwrap_or_else(|e| panic!("{name}: {e}"));
                gpx_write::write(&input, &from, &choices, &Zs::Kept)
            }
            _ => {
                let input: GeoJsonWriteInput =
                    serde_json::from_value::<geojson::WriteInput>(case["input"].clone())
                        .map(|w| w.0)
                        .unwrap_or_else(|e| panic!("{name}: {e}"));
                geojson::write_wgs84(&input, &from, &choices, &Zs::Kept)
            }
        };
        let path = dir().join(format!("{name}.{format}"));
        if update {
            std::fs::write(&path, &bytes).expect("write");
        }
        assert_eq!(
            bytes,
            std::fs::read(&path).unwrap_or_default(),
            "{name}: the writer's bytes differ from the committed file (KENTOS_WRITE_WGS84=1 rewrites it; read the difference first)"
        );
        assert!(
            report.notes.iter().any(|n| n.what == "Daire"),
            "{name}: {:?}",
            report.notes
        );
        if format == "gpx" {
            assert!(
                report
                    .notes
                    .iter()
                    .any(|n| n.what == "Alan" && n.count == 3),
                "{name}: {:?}",
                report.notes
            );
            assert!(
                report.notes.iter().any(|n| n.what == "Öznitelik"),
                "{name}: {:?}",
                report.notes
            );
            assert_eq!(report.counts.get("text"), Some(&1), "{name}");
        } else {
            assert!(
                report
                    .notes
                    .iter()
                    .any(|n| n.what == "Koordinat sistemi" && n.reason.contains("WGS 84")),
                "{name}: {:?}",
                report.notes
            );
            assert!(
                report.skipped.iter().any(|s| s.what == "Yazı"),
                "{name}: {:?}",
                report.skipped
            );
        }
    }
}

/// A position read back: longitude, latitude and its height when written.
type Position = (f64, f64, Option<f64>);

/// The positions of a GeoJSON file, in order.
fn geojson_positions(bytes: &[u8]) -> (Vec<Position>, u32) {
    fn walk(c: &Value, out: &mut Vec<Position>) {
        let Some(list) = c.as_array() else { return };
        if list.first().is_some_and(Value::is_number) {
            let n = |i: usize| list.get(i).and_then(Value::as_f64);
            out.push((n(0).expect("lon"), n(1).expect("lat"), n(2)));
        } else {
            list.iter().for_each(|m| walk(m, out));
        }
    }
    let v: Value = serde_json::from_slice(bytes).expect("GeoJSON");
    let (mut out, mut with) = (Vec::new(), 0u32);
    for f in v["features"].as_array().expect("features") {
        let at = out.len();
        walk(&f["geometry"]["coordinates"], &mut out);
        with += u32::from(out[at..].iter().any(|p| p.2.is_some()));
    }
    (out, with)
}

/// The positions of a GPX file: its points', routes' and tracks'.
fn gpx_positions(bytes: &[u8], report: &ExportReport) -> (Vec<Position>, u32) {
    let read = gpx::read(bytes);
    assert!(read.problems.is_empty(), "{:?}", read.problems);
    let with = report
        .notes
        .iter()
        .find(|n| n.what == "Kot")
        .map_or(0, |n| n.count);
    (
        read.points
            .iter()
            .map(|p| (p.lon, p.lat, p.height))
            .collect(),
        with,
    )
}

fn dropped_count(report: &ExportReport) -> Option<u32> {
    report
        .notes
        .iter()
        .find(|n| n.what == DROPPED_Z)
        .map(|n| n.count)
}

/// What a writer does with the Zs it is told (docs/adr/9407 decision 33), each case's input written three ways: as
/// they are; dropped (every position without one, the objects that had one counted); moved by a mover that takes each
/// vertex the plane's way and its Z ten metres up (a vertex without one by the plane's way).
#[test]
fn a_writer_drops_or_turns_the_zs_it_is_told() {
    for name in ["geojson", "gpx-iz", "gpx-rota"] {
        let case: Value = serde_json::from_str(
            &std::fs::read_to_string(dir().join(format!("{name}.case.json"))).expect("the case"),
        )
        .expect("JSON");
        let from: System = parsed(&case["system"]);
        let choices: Vec<Choice> = parsed(&case["choices"]);
        let (system, datum) = (from.clone(), choices.clone());
        let up = Zs::Moved(Arc::new(move |p, z| {
            transform_in(&system, &WGS84, p, &datum).map(|t| (t.point, z + 10.0))
        }));
        let geojson_input = || -> GeoJsonWriteInput {
            serde_json::from_value::<geojson::WriteInput>(case["input"].clone())
                .map(|w| w.0)
                .expect("the input")
        };
        let gpx_input = || -> GpxWriteInput {
            serde_json::from_value::<gpx_write::WriteInput>(case["input"].clone())
                .map(|w| w.0)
                .expect("the input")
        };
        let written = |zs: &Zs| -> (Vec<Position>, u32, Option<u32>) {
            if name == "geojson" {
                let (bytes, report) = geojson::write_wgs84(&geojson_input(), &from, &choices, zs);
                let (positions, with) = geojson_positions(&bytes);
                (positions, with, dropped_count(&report))
            } else {
                let (bytes, report) = gpx_write::write(&gpx_input(), &from, &choices, zs);
                let (positions, with) = gpx_positions(&bytes, &report);
                (positions, with, dropped_count(&report))
            }
        };
        let (kept, with, none) = written(&Zs::Kept);
        assert!(with > 0 && none.is_none(), "{name}: {with} {none:?}");
        assert!(
            kept.iter().any(|p| p.2.is_none()),
            "{name}: a vertex without a Z"
        );
        let (dropped, _, count) = written(&Zs::Dropped);
        assert_eq!(
            count,
            Some(with),
            "{name}: the objects whose Zs were left out"
        );
        // What a window asks the heights' rule about is what the writer writes with Zs.
        let counted = if name == "geojson" {
            let input = geojson_input();
            kentos_formats::wgs84::with_z(&input.entities, &input.blocks)
        } else {
            let input = gpx_input();
            kentos_formats::wgs84::with_z(&input.entities, &input.blocks)
        };
        assert_eq!(Some(counted), count, "{name}: the objects with Zs counted");
        let (moved, _, none) = written(&up);
        assert_eq!(none, None, "{name}");
        assert_eq!(kept.len(), dropped.len(), "{name}");
        assert_eq!(kept.len(), moved.len(), "{name}");
        for ((k, d), m) in kept.iter().zip(&dropped).zip(&moved) {
            assert_eq!((k.0, k.1), (d.0, d.1), "{name}: a dropped Z's position");
            assert_eq!((k.0, k.1), (m.0, m.1), "{name}: a moved Z's position");
            assert_eq!(d.2, None, "{name}: a Z left out");
            match (k.2, m.2) {
                (Some(k), Some(m)) => assert!((k + 10.0 - m).abs() < 1e-9, "{name}: {k} → {m}"),
                (None, None) => {}
                other => {
                    panic!("{name}: a Z where there was none, or none where there was: {other:?}")
                }
            }
        }
    }
}
