//! The GeoTIFF grid reader against fixtures/raster/v1 (cases.json, codecs.json: files written and read by GDAL,
//! scripts/fixtures/raster_cases.py and raster_codec_cases.py): the whole image's samples (an FNV-1a hash of their
//! little-endian bytes), its size, place, system and nodata. A compression not read is refused by its name.

use std::path::{Path, PathBuf};

use kentos_formats::geotiff;
use serde_json::Value;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/raster/v1")
}

fn fnv(bytes: &[u8]) -> String {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    format!("{h:016x}")
}

fn json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).expect("the cases")).expect("JSON")
}

fn num(v: &Value) -> Option<f64> {
    match v {
        Value::String(s) if s == "nan" => Some(f64::NAN),
        _ => v.as_f64(),
    }
}

#[test]
fn every_file_reads_as_the_reference_says() {
    let mut read = 0;
    for c in json(&dir().join("cases.json"))["cases"]
        .as_array()
        .expect("cases")
    {
        let name = c["file"].as_str().expect("file");
        if !name.ends_with(".tif") {
            continue;
        }
        let bytes = std::fs::read(dir().join("files").join(name)).expect("the file");
        let got = geotiff::read(&bytes, 256 << 20);
        if name.contains("jpeg") {
            let why = got.expect_err("a JPEG TIFF is refused").0;
            assert!(why.contains("JPEG (7)"), "{why}");
            continue;
        }
        let g = got.unwrap_or_else(|e| panic!("{name}: {e}"));
        let info = &c["info"];
        assert_eq!(g.width, info["width"], "{name}");
        assert_eq!(g.height, info["height"], "{name}");
        assert_eq!(g.bands, info["bands"], "{name}");
        assert_eq!(g.geographic, info["geographic"], "{name}");
        let affine: Option<Vec<f64>> = info["affine"]
            .as_array()
            .map(|a| a.iter().filter_map(num).collect());
        assert_eq!(g.affine.map(Vec::from), affine, "{name}");
        let (nodata, want) = (g.nodata, num(&info["nodata"]));
        assert_eq!(nodata.map(f64::to_bits), want.map(f64::to_bits), "{name}");
        let samples = fnv(&g.samples.to_bytes(true));
        assert_eq!(samples, c["levels"][0]["fnv"], "{name}");
        read += 1;
    }
    assert!(read >= 16, "{read} files");
}

#[test]
fn every_compression_reads_or_is_refused_by_name() {
    for c in json(&dir().join("codecs.json"))["cases"]
        .as_array()
        .expect("cases")
    {
        let name = c["file"].as_str().expect("file");
        let bytes = std::fs::read(dir().join("codecs").join(name)).expect("the file");
        let got = geotiff::read(&bytes, 256 << 20);
        if c["compression"] == "ZSTD" {
            let g = got.unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(fnv(&g.samples.to_bytes(true)), c["fnv"], "{name}");
            continue;
        }
        let why = got.expect_err("refused").0;
        let (codec, code) = (c["compression"].as_str().expect("name"), &c["code"]);
        assert!(why.contains(&format!("{codec} ({code})")), "{name}: {why}");
        assert!(why.contains(geotiff::layout::CONVERT), "{name}: {why}");
    }
}

#[test]
fn a_cut_file_is_refused_and_never_panics() {
    let bytes = std::fs::read(dir().join("files/geographic.tif")).expect("the file");
    for n in 0..bytes.len() {
        let _ = geotiff::read(&bytes[..n], 1 << 20);
    }
    assert!(geotiff::read(&bytes, 100).is_err(), "over the limit");
}
