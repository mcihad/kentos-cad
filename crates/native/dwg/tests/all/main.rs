//! Adapter conformance. Expected geometry comes from the independent ASCII
//! fixtures; this does not substitute for an independent DWG engine audit.
use kentos_contracts::{DwgVersion, DxfReadOptions};

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/formats/v1")
            .join(name),
    )
    .expect("fixture")
}

#[test]
fn every_declared_binary_target_reopens_with_the_expected_signature() {
    let source = fixture("dxf-units/mm.dxf");
    for target in DwgVersion::ALL {
        let bytes =
            kentos_dwg::encode(&source, target).unwrap_or_else(|e| panic!("{target:?}: {e}"));
        assert_eq!(&bytes[..6], target.signature().as_bytes());
        let options = DxfReadOptions {
            unit: Some(kentos_contracts::DrawingUnit::M),
            // R14 cannot carry INSUNITS. Its source unit must be selected;
            // the default path is tested separately and must say "assumed".
            file_unit: (target == DwgVersion::AC1014).then_some(kentos_contracts::FileUnit::Mm),
            ..Default::default()
        };
        let got = kentos_dwg::read(&bytes, &options).unwrap_or_else(|e| panic!("{target:?}: {e}"));
        let expected = kentos_formats::dxf::read(&source, &options).expect("ASCII reference");
        assert_eq!(got.entities, expected.entities, "{target:?}");
        if target == DwgVersion::AC1014 {
            assert_eq!(got.unit.as_ref().map(|u| u.used), Some(4));
            let implicit =
                kentos_dwg::read(&bytes, &DxfReadOptions::default()).expect("legacy read");
            assert!(implicit.unit.expect("decision").assumed);
        } else {
            assert_eq!(got.unit, expected.unit, "{target:?}");
        }
        assert!(
            got.report
                .source
                .iter()
                .any(|f| f.label == "Kaynak DWG sürümü" && f.value == target.label())
        );
    }
}

#[test]
fn layers_blocks_annotations_and_curves_cross_the_codec_boundary() {
    for name in [
        "entities.dxf",
        "blocks.dxf",
        "texts.dxf",
        "styles.dxf",
        "dimension.dxf",
        "hatch.dxf",
        "ocs.dxf",
        "elevations.dxf",
    ] {
        let source = fixture(name);
        let options = DxfReadOptions::default();
        let expected = kentos_formats::dxf::read(&source, &options).expect("ASCII reference");
        let bytes = kentos_dwg::encode(&source, DwgVersion::AC1032)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let got = kentos_dwg::read(&bytes, &options).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            got.report.counts,
            through_the_codec(name, &expected.report.counts),
            "{name}: {:?}",
            got.report
        );
        assert_eq!(
            got.entities.len(),
            got.report.counts.values().sum::<u32>() as usize
        );
        assert_eq!(got.blocks.len(), expected.blocks.len(), "{name}");
        // A file with no constraint says nothing of constraints, though the codec declares their class.
        assert!(
            got.report.notes.iter().all(|n| n.what != "Kısıt"),
            "{name}: {:?}",
            got.report.notes
        );
    }
}

/// The objects by kind the ASCII file reads to, as they come back through the codec's DWG. The codec completes two of
/// `entities.dxf`'s source entities on the way: its IMAGE without a size gets a 1 × 1 one, so the frame KentOS draws in
/// an unnamed image's place is read (the ASCII read leaves that IMAGE out), and its SPLINE known only by its fit points
/// gets the control points through them, read as NURBS (the ASCII read builds its curve through the points).
fn through_the_codec(
    name: &str,
    counts: &std::collections::BTreeMap<String, u32>,
) -> std::collections::BTreeMap<String, u32> {
    let mut counts = counts.clone();
    if name == "entities.dxf" {
        *counts.entry("polyline".to_owned()).or_default() += 1;
        if let Some(n) = counts.remove("spline") {
            *counts.entry("nurbs".to_owned()).or_default() += n;
        }
    }
    counts
}

#[test]
fn unsupported_and_truncated_files_return_errors() {
    for bytes in [
        b"".as_slice(),
        b"AC1009",
        b"AC1033",
        b"not DWG",
        b"AC1032",
        b"AC1014\0\0\0",
    ] {
        assert!(
            kentos_dwg::read(bytes, &DxfReadOptions::default()).is_err(),
            "{bytes:?}"
        );
    }
}

/// A file named .dwg that is something else says what it is: one downloaded "drawing" was a JPEG photograph and the
/// message was "DWG imzası okunamadı desteklenmiyor" (12 November 2026).
#[test]
fn a_file_that_is_not_a_dwg_says_what_it_is() {
    let said = |bytes: &[u8]| {
        kentos_dwg::read(bytes, &DxfReadOptions::default())
            .expect_err("not a DWG")
            .message
    };
    assert_eq!(
        said(b"\xFF\xD8\xFF\xE0\0\x10JFIF"),
        "Bu dosya bir DWG çizimi değil: adı .dwg ile bitse de içinde bir JPEG resmi var."
    );
    assert!(said(b"%PDF-1.7").contains("bir PDF belgesi"));
    assert!(said(b"PK\x03\x04").contains("bir ZIP arşivi"));
    assert!(said(b"  0\r\nSECTION\r\n  2\r\nHEADER").contains("bir DXF çizimi"));
    assert!(said(b"not DWG").contains("DWG sürüm imzası (AC10…) yok"));
    assert!(said(b"AC1009\0\0").contains("Bu DWG'nin sürümü (AC1009) desteklenmiyor"));
}

#[test]
fn a_cancelled_read_returns_no_partial_result() {
    let bytes =
        kentos_dwg::encode(&fixture("dxf-units/mm.dxf"), DwgVersion::AC1032).expect("encoded");
    let mut stop = kentos_formats::watch::Steps(|_, _| false);
    assert_eq!(
        kentos_dwg::read_watched(&bytes, &DxfReadOptions::default(), &mut stop)
            .expect_err("stopped")
            .code,
        "cancelled"
    );
}

#[test]
fn constant_and_tapered_widths_survive_all_binary_targets_without_zero_override_loss() {
    let source = fixture("dxf-import/closed.dxf");
    let options = DxfReadOptions {
        unit: Some(kentos_contracts::DrawingUnit::M),
        file_unit: Some(kentos_contracts::FileUnit::Mm),
        closed_polylines: kentos_contracts::ClosedPolylines::Line,
        ..Default::default()
    };
    let expected = kentos_formats::dxf::read_checked(&source, &options).unwrap();
    for target in DwgVersion::ALL {
        let bytes = kentos_dwg::encode(&source, target).unwrap();
        let got = kentos_dwg::read(&bytes, &options).unwrap();
        assert_eq!(got.entities, expected.entities, "{target:?}");
    }
}

/// Independent codec parses angles into radians before any KentOS read.
/// The binary bridge must preserve resources referenced only by LTYPE.
#[test]
fn complex_linetype_resources_angles_and_upright_cross_the_codec_boundary() {
    let source = fixture("complex-ltype-resources.dxf");
    let parsed = acadrust::DxfReader::from_reader(std::io::Cursor::new(source.clone()))
        .unwrap()
        .read()
        .unwrap();
    let complex = parsed
        .line_types
        .get("FIXED_TEXT")
        .unwrap()
        .elements
        .iter()
        .find_map(|e| e.complex.as_ref())
        .unwrap();
    assert!((complex.rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    assert!(complex.is_upright());
    let options = DxfReadOptions {
        unit: Some(kentos_contracts::DrawingUnit::M),
        scale: Some(50.),
        ..Default::default()
    };
    let expected = kentos_formats::dxf::read(&source, &options).unwrap();
    for target in [DwgVersion::AC1027, DwgVersion::AC1032] {
        let bytes = kentos_dwg::encode(&source, target).unwrap();
        let got = kentos_dwg::read(&bytes, &options).unwrap();
        for name in ["FIXED_TEXT", "FREE_TEXT", "SHAPES"] {
            let pattern = |r: &kentos_contracts::ImportResult| {
                r.line_types
                    .iter()
                    .find(|p| p.name == name)
                    .unwrap()
                    .clone()
            };
            assert_eq!(pattern(&got), pattern(&expected), "{target:?} {name}");
        }
        for name in ["Utility Text", "Variable Text"] {
            let style = |r: &kentos_contracts::ImportResult| {
                r.text_styles
                    .iter()
                    .find(|s| s.name == name)
                    .unwrap()
                    .clone()
            };
            let mut actual = style(&got);
            let expected = style(&expected);
            actual.id = expected.id.clone();
            if let (Some(a), Some(e)) = (actual.oblique, expected.oblique) {
                assert!((a - e).abs() < 1e-12, "oblique degrees: {a} vs {e}");
                actual.oblique = expected.oblique;
            }
            assert_eq!(actual, expected, "{target:?} {name}");
        }
    }
}

/// The reports name the codec this build took: the version and revision of acadrust's main the lock records
/// (docs/adr/8053), not a constant left behind by an earlier codec.
#[test]
fn the_reports_name_the_codec_revision_the_lock_records() {
    let lock = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Cargo.lock"),
    )
    .expect("the lock");
    let package = lock
        .split("[[package]]")
        .find(|p| p.contains("name = \"acadrust\""))
        .expect("acadrust in the lock");
    assert_eq!(kentos_dwg::REVISION.len(), 40, "{}", kentos_dwg::REVISION);
    assert!(
        package.contains(&format!("#{}\"", kentos_dwg::REVISION)),
        "{package}"
    );
    assert!(package.contains(&format!("version = \"{}\"", kentos_dwg::VERSION)));
    let bytes =
        kentos_dwg::encode(&fixture("dxf-units/mm.dxf"), DwgVersion::AC1032).expect("encoded");
    let got = kentos_dwg::read(&bytes, &DxfReadOptions::default()).expect("read");
    let codec = got
        .report
        .source
        .iter()
        .find(|f| f.label == "Kodek")
        .expect("the codec fact");
    assert_eq!(
        codec.value,
        format!(
            "acadrust {} @ {}",
            kentos_dwg::VERSION,
            kentos_dwg::REVISION
        )
    );
}

/// The KentOS document a DXF keeps (docs/adr/9501) goes into every DWG version and comes back byte for byte, and the
/// drawing beside it reads as it does without one.
#[test]
fn the_kentos_document_survives_every_dwg_version() {
    use kentos_formats::dxf::own::{self, Own};
    let input = kentos_formats::dxf::input_from_json(
        r##"{"entities": [{"id": 1, "layerId": "a", "kind": "line", "attrs": {}, "a": {"x": 0.0, "y": 0.0}, "b": {"x": 5.0, "y": 0.0}}],
            "layers": [{"id": "a", "name": "Duvar", "path": [], "color": "#ff0000", "visible": true, "locked": false,
                        "lineType": "continuous", "lineWeight": 0.25}],
            "scale": 100.0, "lengthDecimals": 2, "grads": false}"##,
    )
    .expect("an input");
    // Every byte value, over a record's and a part's border.
    let own = Own {
        digest: "0f".repeat(32),
        document: (0..600_001u32)
            .map(|i| (i.wrapping_mul(2_654_435_761) >> 24) as u8)
            .collect(),
        links: Some((0..300_000u32).map(|i| (i % 253) as u8).collect()),
    };
    let (dxf, _) = kentos_formats::dxf::write_with(&input, Some(&own));
    let (plain, _) = kentos_formats::dxf::write_with(&input, None);
    for version in [
        DwgVersion::AC1014,
        DwgVersion::AC1015,
        DwgVersion::AC1018,
        DwgVersion::AC1021,
        DwgVersion::AC1024,
        DwgVersion::AC1027,
        DwgVersion::AC1032,
    ] {
        let dwg = kentos_dwg::encode(&dxf, version).expect("written");
        let bridge = kentos_dwg::bridge(&dwg, &mut kentos_formats::watch::Quiet).expect("read");
        assert_eq!(
            own::read(bridge.dxf()),
            Some(Ok(own.clone())),
            "{version:?}"
        );
        let entities = |bytes: &[u8]| {
            kentos_dwg::read(bytes, &DxfReadOptions::default())
                .expect("reads")
                .entities
        };
        assert_eq!(
            entities(&dwg),
            entities(&kentos_dwg::encode(&plain, version).expect("written")),
            "{version:?}"
        );
    }
}

/// An insert's own attribute looks and which attributes the drawing shows (docs/adr/9510) come back from every DWG
/// version that has line weights.
#[test]
fn own_attribute_looks_and_the_attributes_shown_survive_the_dwg_versions() {
    use kentos_contracts::{AttributeDisplay, AttributeLook, AttributeText, Entity, TextAlign};
    let mut input = kentos_formats::dxf::input_from_json(
        r##"{"entities": [{"id": 1, "layerId": "a", "kind": "insert", "attrs": {"NO": "7"},
                "block": "018f3a2b-0000-7000-8000-000000000001", "p": {"x": 100.0, "y": 50.0}, "scale": 2.0,
                "rotation": 0.5}],
            "blocks": [{"id": "018f3a2b-0000-7000-8000-000000000001", "name": "DIREK", "base": {"x": 0, "y": 0},
                "entities": [{"kind": "circle", "id": 1, "layerId": "", "attrs": {}, "c": {"x": 0, "y": 0}, "r": 0.5}],
                "attributes": [{"tag": "NO", "value": "?", "p": {"x": 1, "y": 0}, "height": 0.5, "rotation": 0}]}],
            "layers": [{"id": "a", "name": "Duvar", "path": [], "color": "#00ff00", "visible": true, "locked": false,
                        "lineType": "continuous", "lineWeight": 0.25}],
            "scale": 100.0, "lengthDecimals": 2, "grads": false, "attributeDisplay": "on"}"##,
    )
    .expect("an input");
    let Some(Entity::Insert(placed)) = input.entities.first_mut() else {
        panic!("an insert")
    };
    let own = AttributeLook {
        text: Some(AttributeText {
            height: 0.75,
            rotation: 15.0,
            align: Some(TextAlign::MiddleCenter),
            width_factor: Some(0.8),
        }),
        color: Some("#ff0000".to_owned()),
        line_weight: Some(0.5),
    };
    placed.attribute_looks = [("NO".to_owned(), own)].into();
    let (dxf, _) = kentos_formats::dxf::write_with(&input, None);
    for version in [
        DwgVersion::AC1015,
        DwgVersion::AC1018,
        DwgVersion::AC1021,
        DwgVersion::AC1024,
        DwgVersion::AC1027,
        DwgVersion::AC1032,
    ] {
        let dwg = kentos_dwg::encode(&dxf, version).expect("written");
        let read = kentos_dwg::read(&dwg, &DxfReadOptions::default()).expect("reads");
        assert_eq!(
            read.attribute_display,
            Some(AttributeDisplay::On),
            "{version:?}"
        );
        let Some(Entity::Insert(i)) = read.entities.first() else {
            panic!("{version:?}: {:?}", read.entities)
        };
        let look = i
            .attribute_looks
            .get("NO")
            .unwrap_or_else(|| panic!("{version:?}: {i:?} {:?}", read.blocks));
        assert_eq!(look.color.as_deref(), Some("#FF0000"), "{version:?}");
        assert_eq!(look.line_weight, Some(0.5), "{version:?}");
        let text = look.text.as_ref().expect("its text options");
        assert!((text.height - 0.75).abs() < 1e-9, "{version:?}: {text:?}");
        assert!((text.rotation - 15.0).abs() < 1e-9, "{version:?}: {text:?}");
        assert_eq!(
            (text.align, text.width_factor),
            (Some(TextAlign::MiddleCenter), Some(0.8)),
            "{version:?}"
        );
    }
}
