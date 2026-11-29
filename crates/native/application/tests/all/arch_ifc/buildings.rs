//! Whole buildings in IFC: rafters, ramps, curtain walls, ceilings, schedules, curved and sloped bodies, shafts, several blocks, declared readings (arch_ifc.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

/// Eğimli eleman (docs/adr/8130): a 5/10 Ahşap rafter east of the building, from x 20 to 24 along y 0, its underside
/// 2.50 m over the ground storey's floor at its start, rising 3 m to its end: a 3–4–5 triangle, its grade 3/4, its
/// length 5 m. Its depth across its axis is a level one's, so upright it is 0.10 × 5/4 = 0.125 deep: its top 2.625 at
/// x 20 and 5.625 at x 24. A section across it at x 22 cuts it 5 cm wide from 4.00 to 4.125. In the IFC model it is an
/// IfcMember RAFTER whose Pset_MemberCommon says its slope, atan 3/4 (36.87°), its body the sloped solid. Worked by
/// hand. A frame beam takes no rise, a bent member neither; 0 levels the rafter again.
#[test]
fn a_sloped_rafter_rises_along_its_axis_and_says_its_slope() {
    use kentos_commands::CallOp;
    use kentos_geometry_core::Vec2 as P;
    use kentos_geometry_core::geom::section::{self as sec, Frame, Height};
    use kentos_native_application::{ExecutionContext, registry, sections};
    let mut doc = building();
    let run = |doc: &mut Document, name: &str, input: serde_json::Value| {
        registry::run(
            &mut ExecutionContext::new(doc),
            name,
            CallOp::Execute,
            input,
        )
        .unwrap()
    };
    let answer = run(
        &mut doc,
        "cad.beams.create",
        serde_json::json!({"layerId": "0", "beams": [{
            "pts": [{"x": 20.0, "y": 0.0}, {"x": 24.0, "y": 0.0}], "width": 0.05, "height": 0.1, "baseOffset": 2.5,
            "material": "Ahşap", "member": {"predefined": "RAFTER"}, "rise": 3.0, "arch": {"level": "zemin"}
        }]}),
    );
    assert_eq!(answer["status"], "completed", "{answer}");
    let uid = answer["output"]["uids"][0].as_str().unwrap().to_owned();
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let m = sections::model(&doc);
    let i = (0..m.solids.len())
        .find(|&i| m.owners[i].as_deref() == Some(uid.as_str()))
        .expect("its solid");
    let Height::Sloped(s) = &m.solids[i].height else {
        panic!("{:?}", m.solids[i].height)
    };
    assert!(
        near(s.dx, 0.75) && near(s.dy, 0.0) && near(s.thickness, 0.125),
        "{s:?}"
    );
    assert!(
        near(s.z(P::new(20.0, 0.0)), 2.625) && near(s.z(P::new(24.0, 0.0)), 5.625),
        "{s:?}"
    );
    let frame = Frame::new(P::new(22.0, -1.0), P::new(22.0, 1.0), true, None).unwrap();
    let cut = sec::section(&frame, &m.solids);
    let piece = cut.cut.iter().find(|c| c.solid == i).expect("cut across");
    let zs: Vec<f64> = piece.ring.iter().map(|q| q.y).collect();
    let (z0, z1) = (
        zs.iter().copied().fold(f64::INFINITY, f64::min),
        zs.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    );
    assert!(near(z0, 4.0) && near(z1, 4.125), "{zs:?}");
    // The IFC model.
    let (b, written) = arch_ifc::building(&doc, "2026-11-18T12:00:00", "KentOS Mimari");
    assert_eq!(written.left, Vec::new(), "every object written");
    let id = kentos_domain::Uuid::parse_str(&uid).unwrap().as_u128();
    let e = b
        .elements
        .iter()
        .find(|e| e.id == Some(id))
        .expect("its element");
    assert_eq!((e.class, e.predefined), (Class::Member, "RAFTER"));
    let slope = e
        .psets
        .iter()
        .find(|p| p.name == "Pset_MemberCommon")
        .and_then(|p| p.props.iter().find(|(k, _)| k == "Slope"))
        .map(|(_, v)| v.clone());
    assert_eq!(slope, Some(Value::PlaneAngle(kentos_num::atan(0.75f64))));
    assert!(
        matches!(
            e.shapes.as_slice(),
            [kentos_ifc::building::Shape::Faces { .. }]
        ),
        "{:?}",
        e.shapes
    );
    // A frame beam takes no rise; nor does a bent member; 0 levels it.
    let frame_beam = run(
        &mut doc,
        "cad.beams.create",
        serde_json::json!({"layerId": "0", "beams": [{
            "pts": [{"x": 20.0, "y": 3.0}, {"x": 24.0, "y": 3.0}], "width": 0.25, "height": 0.5, "rise": 1.0
        }]}),
    );
    assert_eq!(
        (
            frame_beam["error"]["code"].as_str(),
            frame_beam["error"]["path"].as_str()
        ),
        (Some("invalid_beam"), Some("beams[0].rise"))
    );
    let bent = run(
        &mut doc,
        "cad.beams.create",
        serde_json::json!({"layerId": "0", "beams": [{
            "pts": [{"x": 20.0, "y": 3.0}, {"x": 24.0, "y": 3.0}, {"x": 24.0, "y": 5.0}], "width": 0.05, "height": 0.1,
            "member": {"predefined": "BRACE"}, "rise": 1.0
        }]}),
    );
    assert_eq!(bent["error"]["code"], "invalid_beam", "{bent}");
    let level = run(
        &mut doc,
        "cad.arch.edit",
        serde_json::json!({"uids": [uid], "operation": {"kind": "set", "rise": 0.0}}),
    );
    assert_eq!(level["status"], "completed", "{level}");
    let slot = doc
        .slot_of(kentos_domain::Uuid::parse_str(&uid).unwrap())
        .unwrap();
    let Some(kentos_commands::Entity::Beam(beam)) = doc.get(slot) else {
        panic!("a beam")
    };
    assert_eq!(beam.beam.rise, None);
}

/// B9's first acceptance (plan/bim-plan.md BIM-09; docs/adr/8070 §9, §11): the section building with a ramp, a curtain
/// wall, the library's lift, a post, a rail and an asma tavan. Its IFC model leaves nothing out; each new element has its
/// body in the section model (so the section, the elevation and the 3D view draw it) and its object in the file; the
/// curtain wall is a row of the doors and windows' schedule, the lift of the fixtures', the post of the columns', the
/// rail of the beams' and the asma tavan of the coverings'.
#[test]
fn the_sample_building_with_a_ramp_a_curtain_wall_and_a_lift_leaves_nothing_out() {
    use kentos_commands::{CallOp, ScheduleOf};
    use kentos_native_application::{ExecutionContext, registry, sections};
    let mut doc = building();
    let run = |doc: &mut Document, name: &str, input: serde_json::Value| -> serde_json::Value {
        let answer = registry::run(
            &mut ExecutionContext::new(doc),
            name,
            CallOp::Execute,
            input,
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{name}: {answer}");
        answer
    };
    let uid = |answer: &serde_json::Value| {
        answer["output"]["uids"][0]
            .as_str()
            .or_else(|| answer["output"]["uid"].as_str())
            .unwrap()
            .to_owned()
    };
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    let ramp = uid(&run(
        &mut doc,
        "cad.ramps.create",
        serde_json::json!({"layerId": "0", "ramps": [{
            "pts": [p(30.0, 0.0), p(36.0, 0.0), p(36.0, 4.0)], "width": 1.5, "rise": 0.75, "arch": {"level": "zemin"}
        }]}),
    ));
    let curtain = uid(&run(
        &mut doc,
        "cad.walls.create",
        serde_json::json!({"layerId": "0", "walls": [{
            "pts": [p(20.0, -3.0), p(26.0, -3.0)], "width": 0.15, "height": 3.0, "arch": {"level": "zemin"},
            "curtain": {"spacing": 1.5, "rows": 1.2, "panel": "Cam", "frames": "Alüminyum"}
        }]}),
    ));
    let library = include_str!("../../../../../../catalog/v1/blocks/kentos-temel.kblok");
    run(
        &mut doc,
        "cad.blocks.edit",
        serde_json::json!({"operation": "import", "library": library}),
    );
    let lift = uid(&run(
        &mut doc,
        "cad.blocks.insert",
        serde_json::json!({
            "name": "Asansör", "at": p(5.0, 6.0), "layerId": "0", "arch": {"level": "zemin"},
            "attributes": {"KISI": "8", "YUK": "630"}
        }),
    ));
    let post = uid(&run(
        &mut doc,
        "cad.columns.create",
        serde_json::json!({"layerId": "0", "columns": [{
            "at": p(28.0, 2.0), "width": 0.1, "height": 2.4, "material": "Çelik", "member": {"predefined": "POST"},
            "arch": {"level": "zemin"}
        }]}),
    ));
    let rail = uid(&run(
        &mut doc,
        "cad.beams.create",
        serde_json::json!({"layerId": "0", "beams": [{
            "pts": [p(27.0, 0.0), p(29.0, 0.0)], "width": 0.05, "height": 0.1, "baseOffset": 1.0, "material": "Çelik",
            "member": {"predefined": "USERDEFINED", "name": "Kayıt"}, "arch": {"level": "zemin"}
        }]}),
    ));
    let ceiling = uid(&run(
        &mut doc,
        "cad.slabs.create",
        serde_json::json!({"layerId": "0", "slabs": [{
            "parts": [{"outer": {"pts": [p(1.0, 1.0), p(4.0, 1.0), p(4.0, 4.0), p(1.0, 4.0)]}}], "thickness": 0.0125,
            "offset": 2.6, "material": "Alçıpan", "arch": {"level": "zemin"},
            "covering": {"predefined": "CEILING", "name": "Asma tavan"}
        }]}),
    ));
    // Every new element's body in the section model.
    let m = sections::model(&doc);
    for (what, u) in [
        ("rampa", &ramp),
        ("giydirme cephe", &curtain),
        ("asansör", &lift),
        ("dikme", &post),
        ("kayıt", &rail),
        ("asma tavan", &ceiling),
    ] {
        assert!(
            m.owners.iter().any(|o| o.as_deref() == Some(u.as_str())),
            "{what} kesit modelinde yok"
        );
    }
    // The IFC model: nothing left out, each its class.
    let (b, written) = arch_ifc::building(&doc, "2026-11-16T12:00:00", "KentOS Mimari");
    assert_eq!(written.left, Vec::new(), "the loss list is empty");
    let class_of = |u: &str| {
        let id = kentos_domain::Uuid::parse_str(u).unwrap().as_u128();
        b.elements
            .iter()
            .find(|e| e.id == Some(id))
            .map(|e| e.class)
    };
    assert_eq!(class_of(&ramp), Some(Class::Ramp));
    assert_eq!(class_of(&curtain), Some(Class::CurtainWall));
    assert_eq!(class_of(&lift), Some(Class::TransportElement));
    assert_eq!(class_of(&post), Some(Class::Member));
    assert_eq!(class_of(&rail), Some(Class::Member));
    assert_eq!(class_of(&ceiling), Some(Class::Covering));
    // Every body closed (docs/adr/8071 §1): the ramp's faces, the stair's treads, the curtain wall's frames and panels,
    // the lift's box, the walls, slabs, columns and beams.
    for e in &b.elements {
        for s in &e.shapes {
            assert_eq!(
                kentos_ifc::closed::faults(s),
                Vec::<String>::new(),
                "{} {s:?}",
                e.name
            );
        }
    }
    // The schedules: the curtain wall among the doors and windows, the lift among the fixtures, the post among the
    // columns.
    let listed = |of: ScheduleOf, u: &str| {
        doc.schedule_rows(of, &of.default_columns(), None, &[], false, false)
            .members
            .iter()
            .any(|row| row.iter().any(|m| m == u))
    };
    assert!(
        listed(ScheduleOf::Openings, &curtain),
        "the curtain wall in the doors and windows' schedule"
    );
    assert!(
        listed(ScheduleOf::Fixtures, &lift),
        "the lift in the fixtures' schedule"
    );
    assert!(
        listed(ScheduleOf::Columns, &post),
        "the post in the columns' schedule"
    );
    assert!(
        listed(ScheduleOf::Beams, &rail),
        "the rail in the beams' schedule"
    );
    assert!(
        listed(ScheduleOf::Coverings, &ceiling),
        "the asma tavan in the coverings' schedule"
    );
}

/// Kaplama (docs/adr/8070 §10; EK-6 Tablo 6.20): an asma tavan drawn from one of the section building's rooms (bound to
/// it, 12.5 mm Alçıpan, its top 2.60 over its storey's floor) and a floor covering drawn by hand. Worked out here: the
/// ceiling a plate from 2.5875 to 2.60 on EK-2's Asma Tavan (MM-ASTV-ALCIPAN), its outline the room's. Neither is a floor
/// of the building: the walls' heights and the rooms' ceilings stay as they were. In the IFC model an IfcCovering
/// CEILING named MM-KPL-Asma_tavan and an IfcCovering FLOORING; no IfcSlab more; nothing left out.
#[test]
fn a_ceiling_from_a_room_and_a_floor_covering_are_ifc_coverings() {
    use kentos_commands::CallOp;
    use kentos_geometry_core::geom::section::Height;
    use kentos_native_application::{ExecutionContext, registry, sections};
    let mut doc = building();
    let (room, room_fields) = doc
        .entities_with_uids()
        .find_map(|(u, e)| match e {
            Entity::Space(s) if !s.space.void && s.space.arch.level.as_deref() == Some("zemin") => {
                Some((u.to_string(), s.space.clone()))
            }
            _ => None,
        })
        .expect("a ground storey room");
    let walls_before: Vec<Option<f64>> = doc
        .entities()
        .filter_map(|e| match e {
            Entity::Wall(w) => Some(doc.wall_height(&w.wall)),
            _ => None,
        })
        .collect();
    let ceiling_before = doc.room_height(&room_fields).map(|h| h.ceiling);
    let (_, before) = arch_ifc::building(&doc, "2026-11-16T12:00:00", "KentOS Mimari");
    let run = |doc: &mut Document, input: serde_json::Value| {
        let answer = registry::run(
            &mut ExecutionContext::new(doc),
            "cad.slabs.create",
            CallOp::Execute,
            input,
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{answer}");
        answer["output"]["uids"][0].as_str().unwrap().to_owned()
    };
    let ceiling = run(
        &mut doc,
        serde_json::json!({"layerId": "0", "slabs": [{
            "space": room, "thickness": 0.0125, "offset": 2.6, "material": "Alçıpan",
            "arch": {"level": "zemin"}, "covering": {"predefined": "CEILING", "name": "Asma tavan"}
        }]}),
    );
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    let floor = run(
        &mut doc,
        serde_json::json!({"layerId": "0", "slabs": [{
            "parts": [{"outer": {"pts": [p(20.0, 0.0), p(24.0, 0.0), p(24.0, 3.0), p(20.0, 3.0)]}}],
            "thickness": 0.02, "offset": 0.02, "arch": {"level": "zemin"}, "covering": {"predefined": "FLOORING"}
        }]}),
    );
    // Not a floor of the building.
    let walls_after: Vec<Option<f64>> = doc
        .entities()
        .filter_map(|e| match e {
            Entity::Wall(w) => Some(doc.wall_height(&w.wall)),
            _ => None,
        })
        .collect();
    assert_eq!(
        walls_after, walls_before,
        "the walls do not stop at a covering"
    );
    assert_eq!(
        doc.room_height(&room_fields).map(|h| h.ceiling),
        ceiling_before,
        "nor the room's ceiling"
    );
    // Its plate in the section model.
    let m = sections::model(&doc);
    let i = (0..m.solids.len())
        .find(|&i| m.owners[i].as_deref() == Some(ceiling.as_str()))
        .expect("its plate");
    let Height::Prism { bottom, top } = m.solids[i].height else {
        panic!("a prism")
    };
    assert!(
        (bottom - 2.5875).abs() < 1e-9 && (top - 2.6).abs() < 1e-9,
        "{bottom} {top}"
    );
    assert_eq!(m.looks[i].layer, "MM-ASTV-ALCIPAN");
    assert!(!m.looks[i].heavy);
    // The IFC model.
    let (b, written) = arch_ifc::building(&doc, "2026-11-16T12:00:00", "KentOS Mimari");
    assert_eq!(written.left, Vec::new());
    assert_eq!((written.coverings, written.slabs), (2, before.slabs));
    let element = |uid: &str| {
        let id = kentos_domain::Uuid::parse_str(uid).unwrap().as_u128();
        b.elements
            .iter()
            .find(|e| e.id == Some(id))
            .expect("its element")
    };
    let c = element(&ceiling);
    assert_eq!(
        (c.class, c.predefined, c.name.as_str()),
        (Class::Covering, "CEILING", "MM-KPL-Asma_tavan")
    );
    assert_eq!(c.material.as_deref(), Some("Alçıpan"));
    let f = element(&floor);
    assert_eq!(
        (f.class, f.predefined, f.name.as_str()),
        (Class::Covering, "FLOORING", "MM-KPL-Zemin_kaplaması")
    );
    let text = kentos_ifc::building::write(&b);
    assert_eq!(text.matches("IFCCOVERING(").count(), 2);
    // The ceiling bound to its room covers it (docs/adr/8127, `IfcRelCoversSpaces`); the floor covering drawn beside
    // the building stands in no room and covers none.
    let ceiling_at = b
        .elements
        .iter()
        .position(|e| e.id == element(&ceiling).id)
        .expect("the ceiling");
    let room_at = b.spaces.iter().position(|sp| {
        sp.id.map(|i| kentos_domain::Uuid::from_u128(i).to_string()) == Some(room.clone())
    });
    assert_eq!(
        b.covers,
        vec![(room_at.expect("the room"), vec![ceiling_at])]
    );
    assert_eq!(text.matches("IFCRELCOVERSSPACES(").count(), 1);
    // Each covering's plate is a layer set of one, its words, material and thickness (docs/adr/8166; EK-6 Tablo 6.20's
    // Kaplama Malzemesi and Kaplama Kalınlığı), laid down from its top: the ceiling's 2.60 m, the floor's 0.02 m.
    let set_of = |at: usize| {
        b.layer_sets
            .iter()
            .find(|(k, ..)| *k == at)
            .map(|(_, n, l)| (n.clone(), l.clone()))
    };
    let floor_at = b
        .elements
        .iter()
        .position(|e| e.id == element(&floor).id)
        .expect("the floor covering");
    let (name, layers) = set_of(ceiling_at).expect("the ceiling's set");
    assert_eq!(name, "Kaplama katmanları");
    let plate: Vec<(&str, Option<&str>, f64, Option<&str>)> = layers
        .iter()
        .map(|l| {
            (
                l.name.as_str(),
                l.material.as_deref(),
                l.thickness,
                l.category,
            )
        })
        .collect();
    assert_eq!(plate, [("Asma tavan", Some("Alçıpan"), 0.0125, None)]);
    let (_, layers) = set_of(floor_at).expect("the floor covering's set");
    assert_eq!(
        layers
            .iter()
            .map(|l| (l.name.as_str(), l.thickness))
            .collect::<Vec<_>>(),
        [("Zemin kaplaması", 0.02)]
    );
    assert_eq!(
        b.layer_usages
            .iter()
            .find(|(k, _)| *k == ceiling_at)
            .map(|(_, t)| *t),
        Some(2.6)
    );
    assert_eq!(
        b.layer_usages
            .iter()
            .find(|(k, _)| *k == floor_at)
            .map(|(_, t)| *t),
        Some(0.02)
    );
    assert!(usages(&b) >= 2);
    assert_eq!(
        text.matches("IFCMATERIALLAYERSETUSAGE(").count(),
        usages(&b),
        "one for each set and top"
    );
    if let Some(path) = std::env::var_os("KENTOS_WRITE_IFC_COVERINGS") {
        std::fs::write(path, &text).expect("the file kept");
    }
}

/// Kiriş çizelgesi and Kaplama çizelgesi (docs/adr/8070 §11): placed in the section building, each lists its own (its
/// beams and its rail; its covering, not its floors) and the drawing is written with architecture data 6 and read back
/// as it was.
#[test]
fn beam_and_covering_schedules_list_their_own_and_round_trip_under_arch_data_6() {
    use kentos_commands::{CallOp, ScheduleOf};
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = building();
    let run = |doc: &mut Document, name: &str, input: serde_json::Value| -> serde_json::Value {
        let answer = registry::run(
            &mut ExecutionContext::new(doc),
            name,
            CallOp::Execute,
            input,
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{name}: {answer}");
        answer
    };
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    let rail = run(
        &mut doc,
        "cad.beams.create",
        serde_json::json!({"layerId": "0", "beams": [{
            "pts": [p(27.0, 0.0), p(29.0, 0.0)], "width": 0.05, "height": 0.1, "baseOffset": 1.0,
            "member": {"predefined": "USERDEFINED", "name": "Kayıt"}, "arch": {"level": "zemin"}
        }]}),
    )["output"]["uids"][0]
        .as_str()
        .unwrap()
        .to_owned();
    let covering = run(
        &mut doc,
        "cad.slabs.create",
        serde_json::json!({"layerId": "0", "slabs": [{
            "parts": [{"outer": {"pts": [p(20.0, 0.0), p(24.0, 0.0), p(24.0, 3.0), p(20.0, 3.0)]}}],
            "thickness": 0.02, "offset": 0.02, "covering": {"predefined": "FLOORING"}
        }]}),
    )["output"]["uids"][0]
        .as_str()
        .unwrap()
        .to_owned();
    let beams = doc.schedule_rows(
        ScheduleOf::Beams,
        &ScheduleOf::Beams.default_columns(),
        None,
        &[],
        false,
        false,
    );
    assert!(
        beams.members.iter().any(|r| r.contains(&rail)),
        "the rail among the beams"
    );
    assert!(beams.members.len() > 1, "the frame's beams too");
    let coverings = doc.schedule_rows(
        ScheduleOf::Coverings,
        &ScheduleOf::Coverings.default_columns(),
        None,
        &[],
        false,
        false,
    );
    assert_eq!(
        coverings.members,
        vec![vec![covering]],
        "the covering alone, no floor"
    );
    run(
        &mut doc,
        "cad.schedules.create",
        serde_json::json!({"layerId": "0", "at": p(0.0, -20.0), "of": "beams"}),
    );
    let snap = doc.to_snapshot_v2();
    assert_eq!(
        kentos_kcad::arch_version(&snap),
        kentos_kcad::ARCH_WITH_ELEMENT_SCHEDULES
    );
    let bytes = kentos_kcad::encode(&snap).expect("encodes");
    assert_eq!(
        kentos_kcad::decode(&bytes).expect("decodes"),
        snap,
        "the schedule read back"
    );
}

/// Geometri doğruluğu (docs/adr/8071; plan/bim-plan.md BIM-10's first acceptance) on the curved building
/// (fixtures/arch/v1/curved-building.kcad, scripts/fixtures/curved_building.py): its north wall an arc, two storeys of
/// different heights at different levels. Against the closed forms the fixture works out without KentOS code
/// (curved-building.json): every wall's and slab's base quantities, its body's bottom and top over ±0.00, each room's
/// net floor area, the spiral stair's treads and post. The curved wall's, the slabs' and the stair's arcs are written as
/// arcs (no chords: nothing said about them), the window through the curved wall runs along its faces' arcs, and every
/// body is closed.
/// The cut body of every wall (its Reference View's) is its net volume. `KENTOS_WRITE_IFC_CURVED=1` writes
/// fixtures/arch/v1/ifc/egri-bina.ifc (Design Transfer) and egri-bina-referans.ifc (Reference View), which
/// `scripts/fixtures/curved_ifc_check.py` reads with IfcOpenShell against the same closed forms.
#[test]
fn the_curved_building_s_bodies_are_their_closed_forms() {
    use kentos_commands::CallOp;
    use kentos_ifc::building::Shape;
    use kentos_native_application::{ExecutionContext, registry};
    let snap: DocumentSnapshotV2 = kentos_kcad::decode(include_bytes!(
        "../../../../../../fixtures/arch/v1/curved-building.kcad"
    ))
    .unwrap();
    let mut doc = Document::from_snapshot_v2(snap).unwrap();
    let expected: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/arch/v1/curved-building.json"
    ))
    .unwrap();
    let (b, written) = arch_ifc::building(&doc, "2026-11-16T12:00:00", "KentOS Mimari");
    assert_eq!(written.left, Vec::new(), "the loss list is empty");
    let element = |u: &str| {
        let id = kentos_domain::Uuid::parse_str(u).unwrap().as_u128();
        b.elements
            .iter()
            .find(|e| e.id == Some(id))
            .unwrap_or_else(|| panic!("{u} not written"))
    };
    let number = |v: &Value| match v {
        Value::Length(x) | Value::Area(x) | Value::Volume(x) => *x,
        other => panic!("{other:?}"),
    };
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1.0);
    for (set, of) in [
        ("walls", "Qto_WallBaseQuantities"),
        ("slabs", "Qto_SlabBaseQuantities"),
    ] {
        for (u, want) in expected[set].as_object().unwrap() {
            let e = element(u);
            let q = e
                .qtos
                .iter()
                .find(|q| q.name == of)
                .unwrap_or_else(|| panic!("{}: no {of}", e.name));
            for (k, v) in want.as_object().unwrap() {
                let got = q
                    .quantities
                    .iter()
                    .find(|(n, _)| n == k)
                    .map(|(_, v)| number(v));
                let v = v.as_f64().unwrap();
                assert!(
                    got.is_some_and(|g| near(g, v)),
                    "{} {k}: {got:?}, the closed form {v}; {:?}",
                    e.name,
                    e.shapes
                );
            }
        }
    }
    // Each body where its storey's level puts it.
    for (u, want) in expected["bodies"].as_object().unwrap() {
        let e = element(u);
        let floor = b.storeys[e.storey].elevation;
        let (low, high) = e
            .shapes
            .iter()
            .fold((f64::MAX, f64::MIN), |(l, h), s| match s {
                Shape::Prism { bottom, top, .. } => (l.min(floor + bottom), h.max(floor + top)),
                Shape::Faces { .. } => (l, h),
            });
        let (bottom, top) = (want[0].as_f64().unwrap(), want[1].as_f64().unwrap());
        assert!(
            near(low, bottom) && near(high, top),
            "{}: {low} → {high}, not {bottom} → {top}",
            e.name
        );
    }
    // The rooms' quantities (docs/adr/8071 §7), the inner faces' arc measured as an arc, from floor to ceiling.
    for (u, want) in expected["spaces"].as_object().unwrap() {
        let id = kentos_domain::Uuid::parse_str(u).unwrap().as_u128();
        let s = b
            .spaces
            .iter()
            .find(|s| s.id == Some(id))
            .expect("the room written");
        for (k, v) in want.as_object().unwrap() {
            let got = s
                .qtos
                .iter()
                .flat_map(|q| &q.quantities)
                .find(|(n, _)| n == k)
                .map(|(_, v)| number(v));
            let v = v.as_f64().unwrap();
            assert!(
                got.is_some_and(|g| near(g, v)),
                "{} {k}: {got:?}, the closed form {v}",
                s.name
            );
        }
        assert!(
            near(s.top - s.bottom, want["Height"].as_f64().unwrap()),
            "{}: {} → {}",
            s.name,
            s.bottom,
            s.top
        );
        assert!(
            s.bulges.iter().any(|r| r.iter().any(|x| *x != 0.0)),
            "{}: its arc written as an arc",
            s.name
        );
    }
    // The spiral stair (docs/adr/0709, 8071): its treads pieces of a ring and its centre post a cylinder, their arcs
    // true; each one's bottom, top and plan area what the fixture works out, in the order it climbs, the post last.
    for (u, want) in expected["stairs"].as_object().unwrap() {
        let e = element(u);
        assert_eq!(
            (e.class, e.predefined),
            (Class::Stair, "SPIRAL_STAIR"),
            "{}",
            e.name
        );
        let floor = b.storeys[e.storey].elevation;
        let got: Vec<[f64; 3]> = e
            .shapes
            .iter()
            .map(|s| match s {
                Shape::Prism {
                    rings,
                    bulges,
                    bottom,
                    top,
                } => {
                    assert!(
                        bulges.iter().flatten().any(|x| *x != 0.0),
                        "{}: its arcs as arcs",
                        e.name
                    );
                    [
                        floor + bottom,
                        floor + top,
                        kentos_ifc::quantities::area(rings, bulges),
                    ]
                }
                Shape::Faces { .. } => panic!("{}: a prism", e.name),
            })
            .collect();
        let mut wanted: Vec<[f64; 3]> = want["treads"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| [0, 1, 2].map(|k| t[k].as_f64().unwrap()))
            .collect();
        wanted.push([0, 1, 2].map(|k| want["post"][k].as_f64().unwrap()));
        assert_eq!(
            got.len(),
            wanted.len(),
            "{}: its treads and its post",
            e.name
        );
        for (g, w) in got.iter().zip(&wanted) {
            assert!(
                (0..3).all(|k| near(g[k], w[k])),
                "{}: {g:?}, the closed form {w:?}",
                e.name
            );
        }
        let v: f64 = e.shapes.iter().map(kentos_ifc::quantities::volume).sum();
        assert!(near(v, want["volume"].as_f64().unwrap()), "{}: {v}", e.name);
    }
    // Every body closed; the curved walls' and the slabs' with their arcs, the curved walls' windows too.
    for e in &b.elements {
        for s in &e.shapes {
            assert_eq!(
                kentos_ifc::closed::faults(s),
                Vec::<String>::new(),
                "{}",
                e.name
            );
        }
    }
    let curved: Vec<usize> = (0..b.elements.len())
        .filter(|&k| {
            b.elements[k].shapes.iter().any(|s| matches!(s, Shape::Prism { bulges, .. } if bulges.iter().flatten().any(|x| *x != 0.0)))
        })
        .collect();
    let classes: Vec<Class> = curved.iter().map(|&k| b.elements[k].class).collect();
    assert_eq!(
        classes.iter().filter(|c| **c == Class::Wall).count(),
        2,
        "the two curved walls: {classes:?}"
    );
    assert_eq!(
        classes.iter().filter(|c| **c == Class::Slab).count(),
        3,
        "the three slabs: {classes:?}"
    );
    assert_eq!(
        classes.iter().filter(|c| **c == Class::Stair).count(),
        1,
        "the spiral stair: {classes:?}"
    );
    let arched = b
        .openings
        .iter()
        .filter(|o| o.bulges.iter().any(|x| *x != 0.0))
        .count();
    assert_eq!(
        arched, 2,
        "a window through each curved wall along its faces' arcs"
    );
    let text = kentos_ifc::building::write(&b);
    assert!(text.contains("IFCARCINDEX(") && text.contains("IFCINDEXEDPOLYCURVE("));
    // Nothing said about chords: the arcs are written as arcs.
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.arch.ifc",
        CallOp::Plan,
        serde_json::json!({"path": "/tmp/egri-bina.ifc"}),
    )
    .unwrap();
    assert_eq!(answer["status"], "completed", "{answer}");
    let said = answer["warnings"].to_string();
    assert!(!said.contains("düz parçalarla"), "{said}");
    // The cut body (docs/adr/8071 §4): each wall less its openings is its net volume, each band closed, its arcs kept.
    for (u, want) in expected["walls"].as_object().unwrap() {
        let k = b
            .elements
            .iter()
            .position(|e| e.id == Some(kentos_domain::Uuid::parse_str(u).unwrap().as_u128()))
            .unwrap();
        let hosted: Vec<&kentos_ifc::building::Opening> =
            b.openings.iter().filter(|o| o.host == k).collect();
        let body = kentos_ifc::quantities::cut(&b.elements[k].shapes, &hosted);
        let v: f64 = body.iter().map(kentos_ifc::quantities::volume).sum();
        let net = want["NetVolume"].as_f64().unwrap();
        assert!(
            near(v, net),
            "{}: the cut body {v}, the closed form {net}",
            b.elements[k].name
        );
        for s in &body {
            assert_eq!(
                kentos_ifc::closed::faults(s),
                Vec::<String>::new(),
                "{}",
                b.elements[k].name
            );
        }
    }
    let mut reference = b.clone();
    reference.view = kentos_ifc::building::View::Reference;
    let cut_text = kentos_ifc::building::write(&reference);
    assert!(
        cut_text.contains("ViewDefinition [ReferenceView]")
            && cut_text.contains(",'Reference','SweptSolid',")
    );
    if std::env::var_os("KENTOS_WRITE_IFC_CURVED").is_some() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/arch/v1/ifc");
        std::fs::write(dir.join("egri-bina.ifc"), &text).expect("the file kept");
        std::fs::write(dir.join("egri-bina-referans.ifc"), &cut_text).expect("the file kept");
    }
}

/// Döşemede boşluk ve şaft (docs/adr/8071 §5): on the section building a 1 × 1 m shaft (a void, docs/adr/0708) on
/// the 1. kat, clear of the stair's hole. Worked out here, as the quantities read voids (docs/adr/0722 §5: the slabs of the
/// void's storey): the 1. kat's floor slab (12.25 × 9.25 m less the stair's 2.85 × 3.94 m hole) and the terrace over
/// it (12.25 × 9.25 m) lose the shaft's square; the ground's slab does not. In the IFC model each slab's body is its own
/// outline and the hole and the shaft are its openings; their net areas and volumes take them out, in either view;
/// every body closed.
#[test]
fn a_shaft_takes_its_floor_out_of_its_storey_s_slab() {
    use kentos_commands::CallOp;
    use kentos_ifc::building::{Shape, View};
    use kentos_native_application::{ExecutionContext, registry, sections};
    let mut doc = building();
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.spaces.create",
        CallOp::Execute,
        serde_json::json!({"layerId": "0", "spaces": [{
            "parts": [{"outer": {"pts": [p(9.0, 6.0), p(10.0, 6.0), p(10.0, 7.0), p(9.0, 7.0)]}}],
            "number": "1S1", "name": "Şaft", "void": true, "arch": {"level": "k1"}
        }]}),
    )
    .unwrap();
    assert_eq!(answer["status"], "completed", "{answer}");
    let shaft = answer["output"]["uids"][0].as_str().unwrap().to_owned();
    // The section model: the 1. kat's slab cut, the others not.
    let m = sections::model(&doc);
    assert_eq!(m.slab_cuts.len(), 2, "{:?}", m.slab_cuts);
    assert!(m.slab_cuts.iter().all(|c| c.source == shaft));
    let (b, written) = arch_ifc::building(&doc, "2026-11-16T12:00:00", "KentOS Mimari");
    assert_eq!(written.left, Vec::new());
    let slabs: Vec<(usize, &kentos_ifc::building::Element)> = b
        .elements
        .iter()
        .enumerate()
        .filter(|(_, e)| e.class == Class::Slab)
        .collect();
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let (whole, hole, square) = (12.25 * 9.25, 2.85 * 3.94, 1.0);
    let mut cut_slabs = 0;
    for (k, e) in &slabs {
        let hosted: Vec<&kentos_ifc::building::Opening> =
            b.openings.iter().filter(|o| o.host == *k).collect();
        let q = e
            .qtos
            .iter()
            .find(|q| q.name == "Qto_SlabBaseQuantities")
            .expect("its quantities");
        let get = |n: &str| match q.quantities.iter().find(|(k, _)| k == n).map(|(_, v)| v) {
            Some(Value::Area(x) | Value::Volume(x) | Value::Length(x)) => *x,
            other => panic!("{n}: {other:?}"),
        };
        // Its body its own outline: one ring each layer.
        assert!(
            e.shapes
                .iter()
                .all(|s| matches!(s, Shape::Prism { rings, .. } if rings.len() == 1)),
            "{}",
            e.name
        );
        assert!(
            near(get("GrossArea"), whole),
            "{} {}",
            e.name,
            get("GrossArea")
        );
        let holes = if hosted.iter().any(|o| o.name == "MM-ACL-Döşeme_boşluğu") {
            hole
        } else {
            0.0
        };
        match hosted.len() {
            0 => assert!(near(get("NetArea"), whole), "{}", e.name),
            1 | 2 => {
                cut_slabs += 1;
                assert!(
                    hosted.iter().any(|o| o.name == "MM-ACL-1S1_Şaft"),
                    "{:?}",
                    hosted
                );
                assert!(
                    near(get("NetArea"), whole - holes - square),
                    "{} {}",
                    e.name,
                    get("NetArea")
                );
                let depth = get("Width");
                assert!(
                    near(get("NetVolume"), (whole - holes - square) * depth),
                    "{}",
                    e.name
                );
                let body = kentos_ifc::quantities::cut(&e.shapes, &hosted);
                let v: f64 = body.iter().map(kentos_ifc::quantities::volume).sum();
                assert!(near(v, get("NetVolume")), "{v}");
                for s in &body {
                    assert_eq!(
                        kentos_ifc::closed::faults(s),
                        Vec::<String>::new(),
                        "{}",
                        e.name
                    );
                }
            }
            n => panic!("{}: {n} openings", e.name),
        }
    }
    assert_eq!(
        cut_slabs, 2,
        "the 1. kat's floor slab and the terrace over it"
    );
    // Both views write it closed; the Reference View's slab is cut.
    for view in [View::DesignTransfer, View::Reference] {
        let mut v = b.clone();
        v.view = view;
        assert_eq!(
            kentos_ifc::closed::open_bodies(&v),
            Vec::<(String, String)>::new()
        );
    }
}

/// Eğimli döşeme (docs/adr/8071 §6): on the section building a 4 × 3 m slab east of it at (20, 0)–(24, 3), 20 cm thick,
/// rising 30 cm northward over its 3 m (10 %), its top at its tail 3.00 over the ground (offset 3.0 on Zemin kat), and
/// a wall under it from (20, 1.5) to (24, 1.5). Worked out here: its plate's upright thickness 0.2 · √1.01, its
/// volume 12 · 0.2 · √1.01 m³, its area as it lies 12 · √1.01 m², its pitch atan 0.1; the wall stops under its
/// structure at its middle (22, 1.5): 3.00 + 0.15 − 0.2 · √1.01 over the ground. In the IFC model a closed face set,
/// whose volume IfcOpenShell measures the same (`KENTOS_WRITE_IFC_SLOPED=1` writes fixtures/arch/v1/ifc/egimli-doseme.ifc
/// for scripts/fixtures/curved_ifc_check.py's sloped part).
#[test]
fn a_sloped_slab_is_a_sloped_plate_of_its_closed_forms() {
    use kentos_commands::CallOp;
    use kentos_geometry_core::geom::section::Height;
    use kentos_ifc::building::Shape;
    use kentos_native_application::{ExecutionContext, registry, sections};
    let mut doc = building();
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    let run = |doc: &mut Document, name: &str, input: serde_json::Value| -> String {
        let answer = registry::run(
            &mut ExecutionContext::new(doc),
            name,
            CallOp::Execute,
            input,
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{name}: {answer}");
        answer["output"]["uids"][0].as_str().unwrap().to_owned()
    };
    let slab = run(
        &mut doc,
        "cad.slabs.create",
        serde_json::json!({"layerId": "0", "slabs": [{
            "parts": [{"outer": {"pts": [p(20.0, 0.0), p(24.0, 0.0), p(24.0, 3.0), p(20.0, 3.0)]}}],
            "thickness": 0.2, "offset": 3.0, "arch": {"level": "zemin"},
            "slope": {"from": p(20.0, 0.0), "to": p(20.0, 3.0), "rise": 0.3}
        }]}),
    );
    let wall = run(
        &mut doc,
        "cad.walls.create",
        serde_json::json!({"layerId": "0", "walls": [{
            "pts": [p(20.0, 1.5), p(24.0, 1.5)], "width": 0.2, "arch": {"level": "zemin"}
        }]}),
    );
    let k = (1.0_f64 + 0.01).sqrt();
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    // The section model: a sloped plate, its top 3.00 at y 0 and 3.30 at y 3.
    let m = sections::model(&doc);
    let i = m
        .owners
        .iter()
        .position(|o| o.as_deref() == Some(slab.as_str()))
        .expect("its plate");
    let Height::Sloped(s) = &m.solids[i].height else {
        panic!("{:?}", m.solids[i].height)
    };
    let z = |x: f64, y: f64| s.z(kentos_geometry_core::Vec2::new(x, y));
    assert!(
        near(z(20.0, 0.0), 3.0) && near(z(24.0, 3.0), 3.3),
        "{} {}",
        z(20.0, 0.0),
        z(24.0, 3.0)
    );
    assert!(near(s.thickness, 0.2 * k), "{}", s.thickness);
    // The wall under it stops under its structure at the wall's middle.
    let Some(Entity::Wall(w)) = doc
        .entities_with_uids()
        .find_map(|(u, e)| (u.to_string() == wall).then_some(e))
    else {
        panic!("the wall")
    };
    let top = doc.wall_foot(&w.wall) + doc.wall_height(&w.wall).expect("a height");
    assert!(near(top, 3.0 + 0.15 - 0.2 * k), "{top}");
    // The IFC model.
    let (b, written) = arch_ifc::building(&doc, "2026-11-16T12:00:00", "KentOS Mimari");
    assert_eq!(written.left, Vec::new());
    let id = kentos_domain::Uuid::parse_str(&slab).unwrap().as_u128();
    let e = b
        .elements
        .iter()
        .find(|e| e.id == Some(id))
        .expect("written");
    assert_eq!(e.class, Class::Slab);
    assert!(
        e.shapes.iter().all(|s| matches!(s, Shape::Faces { .. })),
        "{:?}",
        e.shapes
    );
    for s in &e.shapes {
        assert_eq!(kentos_ifc::closed::faults(s), Vec::<String>::new());
    }
    let v: f64 = e.shapes.iter().map(kentos_ifc::quantities::volume).sum();
    assert!(near(v, 12.0 * 0.2 * k), "{v}");
    let q = e
        .qtos
        .iter()
        .find(|q| q.name == "Qto_SlabBaseQuantities")
        .expect("its quantities");
    let get = |n: &str| match q.quantities.iter().find(|(k, _)| k == n).map(|(_, v)| v) {
        Some(Value::Area(x) | Value::Volume(x) | Value::Length(x)) => *x,
        other => panic!("{n}: {other:?}"),
    };
    assert!(
        near(get("Width"), 0.2)
            && near(get("GrossArea"), 12.0 * k)
            && near(get("NetVolume"), 12.0 * 0.2 * k)
    );
    let pitch = e
        .psets
        .iter()
        .flat_map(|p| &p.props)
        .find(|(n, _)| n == "PitchAngle")
        .map(|(_, v)| v.clone());
    assert!(
        matches!(pitch, Some(Value::PlaneAngle(a)) if near(a, kentos_num::atan(0.1_f64))),
        "{pitch:?}"
    );
    // The 3D view's triangles close the same volume.
    let mesh = kentos_ifc::mesh::meshes(&b)
        .into_iter()
        .find(|m| m.id == Some(id))
        .expect("its mesh");
    let mv: f64 = mesh
        .triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|k| mesh.vertices[k as usize]);
            (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                + a[2] * (b[0] * c[1] - b[1] * c[0]))
                / 6.0
        })
        .sum();
    assert!(near(mv.abs(), 12.0 * 0.2 * k), "{mv}");
    if std::env::var_os("KENTOS_WRITE_IFC_SLOPED").is_some() {
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/arch/v1/ifc/egimli-doseme.ifc");
        std::fs::write(out, kentos_ifc::building::write(&b)).expect("the file kept");
    }
}

/// Kapalı mahal hacmi (docs/adr/8071 §7): a ground room of the section building stands from its floor (the ground slab's
/// finished top, ±0.00) to the 1. kat slab's plastered underside: 3.00 less its finish and screed (0.07), its structure
/// (0.15) and its plaster (0.02), 2.76 m. Its quantities say so: Height 2.76, its volumes its areas by it. An asma tavan
/// at 2.60 brings its ceiling down: Height and FinishCeilingHeight 2.60.
#[test]
fn a_room_is_closed_from_its_floor_to_its_ceiling() {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = building();
    let room = doc
        .entities_with_uids()
        .find_map(|(u, e)| match e {
            Entity::Space(s) if s.space.arch.level.as_deref() == Some("zemin") && !s.space.void => {
                Some(u)
            }
            _ => None,
        })
        .expect("a ground room");
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let quantity = |b: &kentos_ifc::building::Building, n: &str| -> Option<f64> {
        let s = b.spaces.iter().find(|s| s.id == Some(room.as_u128()))?;
        s.qtos
            .iter()
            .flat_map(|q| &q.quantities)
            .find(|(k, _)| k == n)
            .map(|(_, v)| match v {
                Value::Length(x) | Value::Area(x) | Value::Volume(x) => *x,
                other => panic!("{other:?}"),
            })
    };
    let (b, _) = arch_ifc::building(&doc, "2026-11-16T12:00:00", "KentOS Mimari");
    let s = b
        .spaces
        .iter()
        .find(|s| s.id == Some(room.as_u128()))
        .expect("written");
    assert!(
        near(s.bottom, 0.0) && near(s.top, 2.76),
        "{} → {}",
        s.bottom,
        s.top
    );
    assert!(near(quantity(&b, "Height").unwrap(), 2.76));
    assert_eq!(quantity(&b, "FinishCeilingHeight"), None, "no asma tavan");
    let gross = quantity(&b, "GrossFloorArea").unwrap();
    assert!(near(quantity(&b, "GrossVolume").unwrap(), gross * 2.76));
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.spaces.edit",
        CallOp::Execute,
        serde_json::json!({"uids": [room.to_string()], "operation": {"kind": "set", "suspendedCeiling": 2.6}}),
    )
    .unwrap();
    assert_eq!(answer["status"], "completed", "{answer}");
    let (b, _) = arch_ifc::building(&doc, "2026-11-16T12:00:00", "KentOS Mimari");
    assert!(
        near(quantity(&b, "Height").unwrap(), 2.6)
            && near(quantity(&b, "FinishCeilingHeight").unwrap(), 2.6)
    );
    for s in &b.spaces {
        let body = kentos_ifc::building::Shape::Prism {
            rings: s.rings.clone(),
            bulges: s.bulges.clone(),
            bottom: s.bottom,
            top: s.top,
        };
        assert_eq!(
            kentos_ifc::closed::faults(&body),
            Vec::<String>::new(),
            "{}",
            s.name
        );
    }
}

/// Bina başına model (docs/adr/8072 §2) on `two_blocks`: A's file holds its three storeys (−3.00, ±0.00, +3.00 over its
/// ±0.00) and the basement's slab; B's its one storey at ±0.00 over its own ±0.00, the building placed 1.20 up (its walls
/// standing at +1.20 over the project's, no second offset), no basement; the site and the project the same in both.
/// `KENTOS_WRITE_IFC_BLOCKS=1` writes fixtures/arch/v1/ifc/blok-a.ifc and blok-b.ifc for
/// scripts/fixtures/curved_ifc_check.py's blocks part.
#[test]
fn two_blocks_are_two_models_with_their_own_zero_and_the_basement_once() {
    use kentos_ifc::building::{Shape, write};
    let doc = two_blocks();
    let stamp = "2026-11-16T12:00:00";
    let (a, written_a, unplaced) =
        arch_ifc::building_of(&doc, "a", stamp, "KentOS Mimari").expect("A Blok");
    assert_eq!((unplaced, written_a.left.len()), (0, 0));
    let (b, written_b, _) =
        arch_ifc::building_of(&doc, "b", stamp, "KentOS Mimari").expect("B Blok");
    assert_eq!(written_b.left, Vec::new());
    assert!(arch_ifc::building_of(&doc, "c", stamp, "KentOS Mimari").is_none());
    let storeys = |x: &kentos_ifc::building::Building| {
        let mut v: Vec<(String, f64)> = x
            .storeys
            .iter()
            .map(|s| (s.long_name.clone().unwrap(), s.elevation))
            .collect();
        v.sort_by(|p, q| p.1.total_cmp(&q.1));
        v
    };
    assert_eq!(
        storeys(&a),
        vec![
            ("Bodrum kat".into(), -3.0),
            ("Zemin kat".into(), 0.0),
            ("1. kat".into(), 3.0)
        ]
    );
    assert_eq!(storeys(&b), vec![("B zemin kat".to_owned(), 0.0)]);
    assert_eq!((a.zero, b.zero), (0.0, 1.2));
    let count = |x: &kentos_ifc::building::Building, c: Class| {
        x.elements.iter().filter(|e| e.class == c).count()
    };
    assert_eq!(count(&b, Class::Wall), 4);
    assert_eq!(count(&b, Class::Slab), 0, "the basement is A Blok's");
    assert_eq!(b.spaces.len(), 1);
    assert_eq!(
        count(&a, Class::Slab),
        4,
        "the ground, the 1. kat's, the terrace and the basement"
    );
    assert!(
        a.spaces.len() > 1
            && a.spaces
                .iter()
                .all(|s| s.long_name.as_deref() != Some("Dükkân"))
    );
    // B's walls stand at +1.20 over the project's ±0.00: its zero, its storey's elevation over it, their own foot.
    for e in b.elements.iter().filter(|e| e.class == Class::Wall) {
        let low = e
            .shapes
            .iter()
            .filter_map(|s| match s {
                Shape::Prism { bottom, .. } => Some(*bottom),
                Shape::Faces { .. } => None,
            })
            .fold(f64::MAX, f64::min);
        assert!(
            (b.zero + b.storeys[e.storey].elevation + low - 1.2).abs() < 1e-9,
            "{}: {low}",
            e.name
        );
    }
    // One site and one project in both files; each building its own name.
    let (fa, fb) = (write(&a), write(&b));
    let line = |f: &str, what: &str| {
        f.lines()
            .find(|l| l.contains(what))
            .map(|l| l.split_once('=').unwrap().1.to_owned())
    };
    assert_eq!(line(&fa, "IFCSITE("), line(&fb, "IFCSITE("));
    assert_eq!(line(&fa, "IFCPROJECT("), line(&fb, "IFCPROJECT("));
    assert!(
        fa.contains("'MM-BNA-A_Blok'") && fb.contains("'MM-BNA-B_Blok'"),
        "{}",
        line(&fb, "IFCBUILDING(").unwrap_or_default()
    );
    if std::env::var_os("KENTOS_WRITE_IFC_BLOCKS").is_some() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/arch/v1/ifc");
        std::fs::write(dir.join("blok-a.ifc"), fa).expect("the file kept");
        std::fs::write(dir.join("blok-b.ifc"), fb).expect("the file kept");
    }
}

/// The same drawing written on two days keeps every GlobalId (docs/adr/8117; plan/ifc-uyum.md §7 "Kimlik"; IFC 4.3,
/// Software Identity: the IFC-GUID has to be persistent): the storeys, the openings, the zones, the units' groups, the
/// property sets and the relationships too, not only the objects with a KentOS id; none twice. A door added elsewhere
/// leaves every GlobalId the file had.
#[test]
fn a_drawing_written_another_day_keeps_every_global_id() {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = building();
    let run = |doc: &mut Document, name: &str, input: serde_json::Value| -> serde_json::Value {
        let answer = registry::run(
            &mut ExecutionContext::new(doc),
            name,
            CallOp::Execute,
            input,
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{name}: {answer}");
        answer
    };
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    // A curtain wall and a library's lift: parts the export makes of their own (mullions, panels, the lift's fixtures).
    run(
        &mut doc,
        "cad.walls.create",
        serde_json::json!({"layerId": "0", "walls": [{
            "pts": [p(20.0, -3.0), p(26.0, -3.0)], "width": 0.15, "height": 3.0, "arch": {"level": "zemin"},
            "curtain": {"spacing": 1.5, "rows": 1.2, "panel": "Cam", "frames": "Alüminyum"}
        }]}),
    );
    let library = include_str!("../../../../../../catalog/v1/blocks/kentos-temel.kblok");
    run(
        &mut doc,
        "cad.blocks.edit",
        serde_json::json!({"operation": "import", "library": library}),
    );
    run(
        &mut doc,
        "cad.blocks.insert",
        serde_json::json!({
            "name": "Asansör", "at": p(5.0, 6.0), "layerId": "0", "arch": {"level": "zemin"},
            "attributes": {"KISI": "8", "YUK": "630"}
        }),
    );
    let before = global_ids(&doc, "2026-11-16T12:00:00");
    assert!(before.len() > 100, "{} GlobalIds", before.len());
    assert_eq!(
        global_ids(&doc, "2026-11-18T09:30:00"),
        before,
        "another day, the same GlobalIds"
    );
    let once: std::collections::BTreeSet<&String> = before.iter().collect();
    assert_eq!(once.len(), before.len(), "no GlobalId twice");
    // A door in a wall of its own, away from the rest.
    let wall = run(
        &mut doc,
        "cad.walls.create",
        serde_json::json!({"layerId": "0", "walls": [{
            "pts": [p(40.0, 0.0), p(46.0, 0.0)], "width": 0.2, "height": 3.0, "arch": {"level": "zemin"}
        }]}),
    );
    let wall = wall["output"]["uids"][0]
        .as_str()
        .expect("the wall")
        .to_owned();
    run(
        &mut doc,
        "cad.openings.create",
        serde_json::json!({"layerId": "0", "openings": [{"host": wall, "at": 3.0, "width": 0.9}]}),
    );
    let after = global_ids(&doc, "2026-11-19T08:00:00");
    let lost: Vec<&String> = before.iter().filter(|g| !after.contains(g)).collect();
    assert!(
        lost.is_empty(),
        "GlobalIds the door's change took away: {lost:?}"
    );
    assert!(after.len() > before.len());
}

/// What the drawing says without being told is changed on the element (docs/adr/8124): a wall declared inside writes
/// `IsExternal` false and its doors and windows follow it; a slab declared outside writes true; a column declared not to
/// carry writes `LoadBearing` false. Undeclared, the drawing's reading stands.
#[test]
fn a_declared_reading_is_written_over_the_drawing_s() {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = building();
    let prop = |b: &kentos_ifc::building::Building, id: u128, set: &str, key: &str| {
        b.elements
            .iter()
            .find(|e| e.id == Some(id))
            .and_then(|e| {
                e.psets
                    .iter()
                    .filter(|p| p.name == set)
                    .flat_map(|p| p.props.iter())
                    .find(|(n, _)| n == key)
            })
            .map(|(_, v)| v.clone())
    };
    let (before, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    // An outer wall with an opening in it, a floor slab and a column of the frame.
    let hosts: std::collections::BTreeSet<String> = doc
        .entities()
        .filter_map(|e| match e {
            Entity::Opening(o) if o.opening.form == OpeningForm::Window => {
                Some(o.opening.host.clone())
            }
            _ => None,
        })
        .collect();
    let wall = doc
        .entities_with_uids()
        .find(|(u, e)| {
            matches!(e, Entity::Wall(_))
                && hosts.contains(&u.to_string())
                && prop(&before, u.as_u128(), "Pset_WallCommon", "IsExternal")
                    == Some(Value::Bool(true))
        })
        .map(|(u, _)| u)
        .expect("an outer wall with a window");
    let window = doc
        .entities_with_uids()
        .find(|(_, e)| matches!(e, Entity::Opening(o) if o.opening.host == wall.to_string() && o.opening.form == OpeningForm::Window))
        .map(|(u, _)| u.as_u128())
        .expect("its window");
    let slab = doc
        .entities_with_uids()
        .find(|(_, e)| matches!(e, Entity::Slab(s) if s.slab.covering.is_none() && s.slab.role == kentos_commands::SlabRole::Floor))
        .map(|(u, _)| u)
        .expect("a floor slab");
    let column = doc
        .entities_with_uids()
        .find(|(_, e)| matches!(e, Entity::Column(c) if c.column.member.is_none()))
        .map(|(u, _)| u)
        .expect("a column");
    assert_eq!(
        prop(&before, window, "Pset_WindowCommon", "IsExternal"),
        Some(Value::Bool(true))
    );
    assert_eq!(
        prop(&before, slab.as_u128(), "Pset_SlabCommon", "IsExternal"),
        Some(Value::Bool(false))
    );
    assert_eq!(
        prop(
            &before,
            column.as_u128(),
            "Pset_ColumnCommon",
            "LoadBearing"
        ),
        Some(Value::Bool(true))
    );
    let run = |doc: &mut Document, op: serde_json::Value| {
        let answer = registry::run(
            &mut ExecutionContext::new(doc),
            "cad.arch.performance",
            CallOp::Execute,
            serde_json::json!({"operation": op}),
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{answer}");
    };
    let author = serde_json::json!({"kind": "author"});
    run(
        &mut doc,
        serde_json::json!({"kind": "objects", "uids": [wall.to_string()], "external": {"external": false, "basis": author}}),
    );
    run(
        &mut doc,
        serde_json::json!({"kind": "objects", "uids": [slab.to_string()], "external": {"external": true, "basis": author}}),
    );
    run(
        &mut doc,
        serde_json::json!({"kind": "objects", "uids": [column.to_string()], "loadBearing": {"bearing": false, "basis": author}}),
    );
    let (after, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    assert_eq!(
        prop(&after, wall.as_u128(), "Pset_WallCommon", "IsExternal"),
        Some(Value::Bool(false))
    );
    assert_eq!(
        prop(&after, window, "Pset_WindowCommon", "IsExternal"),
        Some(Value::Bool(false)),
        "the window follows its wall"
    );
    assert_eq!(
        prop(&after, slab.as_u128(), "Pset_SlabCommon", "IsExternal"),
        Some(Value::Bool(true))
    );
    assert_eq!(
        prop(&after, column.as_u128(), "Pset_ColumnCommon", "LoadBearing"),
        Some(Value::Bool(false))
    );
    // The fire rules read the same: the wall is no exterior wall, the column no frame's; every wall reads as the model
    // did before (the framed storey's outer walls on the outline, docs/adr/8124).
    let read_before: Vec<(String, bool)> = before
        .elements
        .iter()
        .filter(|e| e.class == Class::Wall)
        .filter_map(|e| {
            let id = kentos_domain::Uuid::from_u128(e.id?);
            let v = prop(&before, e.id?, "Pset_WallCommon", "IsExternal")?;
            Some((id.to_string(), v == Value::Bool(true)))
        })
        .collect();
    let fire = doc.fire_elements();
    let of = |u: kentos_domain::Uuid| {
        fire.iter()
            .find(|f| f.uid == u.to_string())
            .expect("a fire element")
            .clone()
    };
    assert_eq!(
        (of(wall).exterior, of(wall).outline),
        (false, true),
        "declared inside, read on the outline"
    );
    for (u, outside) in &read_before {
        assert_eq!(
            fire.iter().find(|f| &f.uid == u).map(|f| f.outline),
            Some(*outside),
            "{u}"
        );
    }
    assert!(!of(column).frame);
    // And the property panel's reading says why.
    let read = doc
        .outside_reading(
            &wall.to_string(),
            doc.get(doc.slot_of(wall).unwrap()).unwrap(),
        )
        .unwrap();
    assert_eq!(
        (read.value, read.why),
        (true, "katın dış çizgisinde olduğu için dışarıda")
    );
}

/// The IFC Tag (docs/adr/8124): an element's own number (a door's mark, a column's tag), else its type's joinery code,
/// else its id.
#[test]
fn an_element_s_tag_is_its_number_else_its_type_s_code_else_its_id() {
    let mut doc = building();
    let column = doc
        .entities_with_uids()
        .find(|(_, e)| matches!(e, Entity::Column(c) if c.column.member.is_none()))
        .map(|(u, _)| u)
        .expect("a column");
    let slot = doc.slot_of(column).unwrap();
    let mut e = doc.get(slot).unwrap().clone();
    if let Entity::Column(c) = &mut e {
        c.column.tag = Some("S1".into());
    }
    assert!(doc.update(slot, e), "the column tagged");
    let (b, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    let tag = |id: u128| {
        b.elements
            .iter()
            .find(|e| e.id == Some(id))
            .and_then(|e| e.tag.clone())
    };
    assert_eq!(tag(column.as_u128()).as_deref(), Some("S1"));
    let wall = doc
        .entities_with_uids()
        .find(|(_, e)| matches!(e, Entity::Wall(_)))
        .map(|(u, _)| u)
        .unwrap();
    assert_eq!(
        tag(wall.as_u128()),
        Some(wall.to_string()),
        "a wall without a number: its id"
    );
    for (u, e) in doc.entities_with_uids() {
        let Entity::Opening(o) = e else { continue };
        if !matches!(o.opening.form, OpeningForm::Door | OpeningForm::Window) {
            continue;
        }
        let code = o.opening.style.as_deref().and_then(|id| {
            doc.settings()
                .arch
                .as_ref()?
                .opening_types
                .iter()
                .find(|t| t.id == id)?
                .code
                .clone()
        });
        let want = o
            .opening
            .number
            .clone()
            .or(code)
            .unwrap_or_else(|| u.to_string());
        assert_eq!(tag(u.as_u128()), Some(want), "{u}");
    }
}

/// The project's accepted survey points are survey annotations in the site (docs/adr/8124; EK-7 Tablo 7.9): named by
/// their mark, their source said, their height over ±0.00; without ±0.00's height none is written.
#[test]
fn an_accepted_survey_point_is_a_survey_annotation_of_the_site() {
    let mut snap: DocumentSnapshotV2 = kentos_kcad::decode(include_bytes!(
        "../../../../../../fixtures/arch/v1/section-building.kcad"
    ))
    .unwrap();
    let uid = "0192f5a1-8124-7000-8000-000000000001";
    let id = snap.entities.iter().map(|e| e.base().id).max().unwrap_or(0) + 1;
    let layer = snap.entities[0].base().layer_id.clone();
    snap.entities.push(
        serde_json::from_value(
            serde_json::json!({"kind": "point", "id": id, "layerId": layer, "attrs": {},
            "p": {"x": -3.0, "y": -4.0}, "z": 1285.10}),
        )
        .unwrap(),
    );
    snap.uids
        .push(kentos_commands::EntityId::parse(uid).unwrap());
    snap.settings.map_survey = Some(
        serde_json::from_value(serde_json::json!({"points": [{"id": "kn-1", "mark": "P1",
            "uid": uid, "result": {"revision": 1, "solutions": ["sc-1"], "method": "single", "lat": 39.75, "lon": 37.02,
            "height": 1320.0, "srid": 5254, "antenna": [], "x": 412345.0, "y": 4401234.0, "z": 1285.10,
            "chain": "complete"}}]}))
        .unwrap(),
    );
    let doc = Document::from_snapshot_v2(snap.clone()).unwrap();
    assert!(
        arch_ifc::surveys(&doc).is_empty(),
        "±0.00 of unknown height: the height is not guessed"
    );
    snap.settings
        .arch
        .get_or_insert_with(Default::default)
        .site
        .get_or_insert_with(Default::default)
        .datum = Some(1285.40);
    let doc = Document::from_snapshot_v2(snap).unwrap();
    let (b, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    assert_eq!(b.surveys.len(), 1);
    let s = &b.surveys[0];
    assert_eq!(s.name, "P1");
    assert!(
        s.description.contains("kn-1")
            && s.description.contains("Tek çözüm")
            && s.description.contains("sc-1")
    );
    assert!(
        (s.at[2] - -0.30).abs() < 1e-9 && s.at[0] == -3.0 && s.at[1] == -4.0,
        "{:?}",
        s.at
    );
    let text = kentos_ifc::building::write(&b);
    assert_eq!(text.matches("IFCANNOTATION(").count(), 1);
    assert!(
        text.contains("'P1','Ölçüm noktası kn-1") || text.contains("'P1','\\X2\\"),
        "its name and source"
    );
    assert!(text.contains(".SURVEY.)"));
    assert!(text.contains("'Annotation','Point'"));
}

/// A room's own emsal state (docs/adr/8125) wins over its words: one room counted out with its article, one an emsal
/// increase (DİĞER) with the administration's rule; the report sums the increase apart, the model writes its zone
/// DIGER with the basis as its description. Every room has its kind and `IsExternal`.
#[test]
fn a_room_s_own_emsal_state_counts_and_an_increase_is_a_diger_zone() {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    // The section building with a parcel's zoning: its report sums the rooms.
    let mut snap: DocumentSnapshotV2 = kentos_kcad::decode(include_bytes!(
        "../../../../../../fixtures/arch/v1/section-building.kcad"
    ))
    .unwrap();
    snap.settings
        .arch
        .get_or_insert_with(Default::default)
        .zoning = Some(kentos_commands::Zoning {
        parcel_area: 450.0,
        far: Some(1.5),
        coverage: Some(0.4),
        ..Default::default()
    });
    let mut doc = Document::from_snapshot_v2(snap).unwrap();
    let rooms: Vec<String> = doc
        .entities_with_uids()
        .filter(|(_, e)| matches!(e, Entity::Space(s) if !s.space.void))
        .map(|(u, _)| u.to_string())
        .take(2)
        .collect();
    let before = doc.zoning_report().expect("a zoning");
    let gross = |doc: &Document, uid: &str| {
        doc.zoning_rooms()
            .into_iter()
            .find(|r| r.uid == uid)
            .map(|r| r.gross)
            .unwrap()
    };
    let (g0, g1) = (gross(&doc, &rooms[0]), gross(&doc, &rooms[1]));
    for (uid, emsal) in rooms.iter().zip([
        serde_json::json!({"count": "exempt", "basis": "Planlı Alanlar İmar Yönetmeliği 22/1-a"}),
        serde_json::json!({"count": "bonus", "basis": "Sivas İmar Yönetmeliği 22/k"}),
    ]) {
        let input =
            serde_json::json!({"uids": [uid], "operation": {"kind": "set", "emsal": emsal}});
        let answer = registry::run(
            &mut ExecutionContext::new(&mut doc),
            "cad.spaces.edit",
            CallOp::Execute,
            input,
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{answer}");
    }
    let after = doc.zoning_report().expect("a zoning");
    assert!(
        (after.bonus - g1).abs() < 1e-9,
        "the increase apart: {} vs {g1}",
        after.bonus
    );
    assert!(
        (after.included - (before.included - g0 - g1)).abs() < 1e-6,
        "both out of katlar alanı"
    );
    assert!((after.exempt - (before.exempt + g0)).abs() < 1e-6);
    let table = doc.zoning_table();
    assert!(
        table
            .rows
            .iter()
            .any(|r| r[0].contains("Emsal artışı (DİĞER)")),
        "{:?}",
        table.rows
    );
    // The model: a DIGER zone on its storey, its basis the description.
    let (b, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    let diger: Vec<_> = b
        .zones
        .iter()
        .filter(|z| {
            z.psets
                .iter()
                .flat_map(|p| p.props.iter())
                .any(|(k, v)| k == "EmsalDurumu" && *v == Value::Label("DIGER".into()))
        })
        .collect();
    assert_eq!(diger.len(), 1);
    assert!(
        diger[0]
            .description
            .as_deref()
            .is_some_and(|d| d.contains("Sivas İmar Yönetmeliği 22/k")),
        "{:?}",
        diger[0].description
    );
    // Every room has its kind (EK-6 Tablo 6.58): the section building's are inside, none a car park.
    for s in &b.spaces {
        assert_eq!(s.predefined, "INTERNAL", "{}", s.name);
    }
}
