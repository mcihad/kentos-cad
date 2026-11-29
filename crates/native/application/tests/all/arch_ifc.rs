//! The building as IFC 4.3 (docs/adr/8047) on the section building (fixtures/arch/v1/section-building.kcad): every wall,
//! door, window and room of the drawing is one IfcWall, IfcDoor, IfcWindow and IfcSpace, named as EK-5 §5.5 names it.
//! `KENTOS_WRITE_IFC_BUILDING=1` writes fixtures/arch/v1/ifc/kesit-binasi.ifc, which `scripts/fixtures/arch_ifc_check.py`
//! reads with IfcOpenShell against the fixture's own definition (scripts/fixtures/section_building.py), not KentOS's.

use kentos_commands::{DocumentSnapshotV2, Entity, OpeningForm};
use kentos_domain::Document;
use kentos_ifc::building::{Class, Value};
use kentos_native_application::arch_ifc;

// The tests by topic (plan/bakim.md BK-40).
mod buildings;
mod elements;

fn building() -> Document {
    let snap: DocumentSnapshotV2 = kentos_kcad::decode(include_bytes!(
        "../../../../../fixtures/arch/v1/section-building.kcad"
    ))
    .unwrap();
    Document::from_snapshot_v2(snap).unwrap()
}

/// The usages the file writes (docs/adr/8166): one for each set and top among the elements laid from their top.
fn usages(b: &kentos_ifc::building::Building) -> usize {
    let mut seen: Vec<(String, String, u64)> = Vec::new();
    for (k, top) in &b.layer_usages {
        let Some((_, name, layers)) = b.layer_sets.iter().find(|(i, ..)| i == k) else {
            continue;
        };
        let key = (name.clone(), format!("{layers:?}"), top.to_bits());
        if !seen.contains(&key) {
            seen.push(key);
        }
    }
    seen.len()
}

/// The künye a permit set writes into the drawing's variables (docs/adr/8037), as an office fills it.
const KUNYE: [(&str, &str); 18] = [
    ("proje_kodu", "260123"),
    ("bina_kodu", "00"),
    ("revizyon_no", "000"),
    ("il", "Sivas"),
    ("ilce", "Merkez"),
    ("mahalle", "Esentepe"),
    ("ada", "1234"),
    ("parsel", "5"),
    ("tapu_kaydi", "12/345"),
    ("mimar", "Ayşe Nur Yılmaz"),
    ("mimar_soyadi", "Yılmaz"),
    ("mimar_unvan", "Y. Mimar"),
    ("sicil_no", "41234"),
    ("buro_adi", "Örnek Mimarlık"),
    ("vergi_no", "1234567890"),
    ("buro_adres", "Atatürk Cad. No:1 Sivas"),
    // EK-7 Tablo 7.1 (docs/adr/8074 §3): the project's description, and the building kind its project type.
    ("proje_aciklama", "İki katlı konut, kesit örneği"),
    ("yapi_turu", "yeni bina"),
];

pub(crate) fn with_kunye() -> Document {
    Document::from_snapshot_v2(kunye_snapshot()).unwrap()
}

/// The section building's snapshot with its künye, its system and its ±0.00's elevation.
pub(crate) fn kunye_snapshot() -> DocumentSnapshotV2 {
    let mut snap: DocumentSnapshotV2 = kentos_kcad::decode(include_bytes!(
        "../../../../../fixtures/arch/v1/section-building.kcad"
    ))
    .unwrap();
    for (name, value) in KUNYE {
        snap.settings
            .variables
            .push(kentos_commands::ProjectVariable {
                name: name.into(),
                label: name.into(),
                value: kentos_commands::VariableValue::Text(value.into()),
                ..Default::default()
            });
    }
    // TUREF / TM33 (Sivas), Antalya heights, ±0.00 at 1285.40 m (EK-7 Tablo 7.6–7.7).
    snap.settings.srid = 5255;
    snap.settings.heights = Some(kentos_commands::HeightReference {
        kind: kentos_commands::HeightKind::Orthometric,
        vertical_srid: Some(5775),
        geoid: None,
    });
    if let Some(arch) = snap.settings.arch.as_mut() {
        arch.site = Some(kentos_commands::SitePlan {
            datum: Some(1285.4),
            ..Default::default()
        });
    }
    snap
}

/// The section building as A Blok over a basement both blocks share, and B Blok 20 m east entered 1.20 m higher (its own
/// ground level at +1.20): its four walls and a room (docs/adr/8072 §2, §4). A Blok (A1) spans the basement, the ground
/// floor and the 1. kat; B Blok (B1, its ±0.00 1.20 over A's) the basement and its own ground level; the basement counts
/// in A Blok; a slab under both on the basement.
pub(crate) fn two_blocks() -> Document {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = building();
    let mut settings = doc.settings().clone();
    let arch = settings.arch.as_mut().expect("its levels");
    for (id, name, elevation) in [
        ("bodrum", "Bodrum kat", -3.0),
        ("b-zemin", "B zemin kat", 1.2),
    ] {
        arch.levels.push(
            serde_json::from_value(
                serde_json::json!({"id": id, "name": name, "elevation": elevation, "height": 3.0}),
            )
            .unwrap(),
        );
    }
    arch.program.buildings = serde_json::from_value(serde_json::json!([
        {"id": "a", "name": "A Blok", "levels": ["bodrum", "zemin", "k1"], "code": "A1", "usage": "Konut", "zero": 0.0},
        {"id": "b", "name": "B Blok", "levels": ["bodrum", "b-zemin"], "code": "B1", "usage": "Ticaret", "zero": 1.2}
    ]))
    .unwrap();
    arch.program.shared = vec![kentos_commands::SharedLevel {
        level: "bodrum".into(),
        building: "a".into(),
    }];
    doc.set_settings(settings);
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    let rect =
        |x0: f64, y0: f64, x1: f64, y1: f64| vec![p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)];
    let run = |doc: &mut Document, name: &str, input: serde_json::Value| {
        let answer = registry::run(
            &mut ExecutionContext::new(doc),
            name,
            CallOp::Execute,
            input,
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{name}: {answer}");
    };
    run(
        &mut doc,
        "cad.slabs.create",
        serde_json::json!({"layerId": "0", "slabs": [{
            "parts": [{"outer": {"pts": rect(-0.125, -0.125, 26.125, 9.125)}}], "thickness": 0.3, "arch": {"level": "bodrum"}
        }]}),
    );
    let corners = [(20.0, 0.0), (26.0, 0.0), (26.0, 5.0), (20.0, 5.0)];
    let walls: Vec<serde_json::Value> = (0..4)
        .map(|k| {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            serde_json::json!({"pts": [p(a.0, a.1), p(b.0, b.1)], "width": 0.25, "arch": {"level": "b-zemin"}})
        })
        .collect();
    run(
        &mut doc,
        "cad.walls.create",
        serde_json::json!({"layerId": "0", "walls": walls}),
    );
    run(
        &mut doc,
        "cad.spaces.create",
        serde_json::json!({"layerId": "0", "spaces": [{
            "parts": [{"outer": {"pts": rect(20.125, 0.125, 25.875, 4.875)}}], "number": "B01", "name": "Dükkân",
            "arch": {"level": "b-zemin"}
        }]}),
    );
    doc
}

/// Every GlobalId of a file written from the drawing: the first attribute of each instance that has one.
fn global_ids(doc: &Document, stamp: &str) -> Vec<String> {
    let (b, _) = arch_ifc::building(doc, stamp, "KentOS Mimari");
    let text = kentos_ifc::building::write(&b);
    text.lines()
        .filter_map(|l| {
            let i = l.find("('")?;
            let g = l.get(i + 2..i + 24)?;
            (l.get(i + 24..i + 25) == Some("'") && kentos_ifc::step::unguid(g).is_some())
                .then(|| g.to_owned())
        })
        .collect()
}
