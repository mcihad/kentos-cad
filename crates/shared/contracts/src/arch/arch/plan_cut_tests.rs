use super::*;

/// The plan's cut height (docs/adr/8012): its own, else 1.10; outside 0.30–3.00 m it does not hold.
#[test]
fn the_plan_cut_is_its_own_else_one_ten_and_held_to_its_range() {
    let mut a = ArchSettings::default();
    assert_eq!(a.plan_cut(), crate::PLAN_CUT_HEIGHT);
    assert!(!a.has_plan_cut());
    a.cut_height = Some(1.2);
    assert_eq!(a.plan_cut(), 1.2);
    assert!(a.has_plan_cut() && a.problem().is_none());
    for bad in [0.1, 3.5, f64::NAN] {
        a.cut_height = Some(bad);
        assert_eq!(
            a.problem().map(|(at, _)| at),
            Some("cutHeight".to_owned()),
            "{bad}"
        );
    }
    let json = serde_json::to_value(ArchSettings {
        cut_height: Some(1.2),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(json, serde_json::json!({ "cutHeight": 1.2 }));
}

/// docs/adr/8013: TS 88-23 / ISO 128-23's groups by the scale; an object's pen read as its 1:50 width.
#[test]
fn the_line_group_goes_by_the_scale_only_when_asked() {
    let wide: Vec<f64> = [10.0, 20.0, 30.0, 50.0, 75.0, 100.0, 150.0, 200.0, 500.0]
        .map(line_group)
        .to_vec();
    assert_eq!(wide, vec![0.7, 0.7, 0.5, 0.5, 0.35, 0.35, 0.25, 0.25, 0.25]);
    let mut a = ArchSettings::default();
    assert_eq!(a.pens_at(200.0), 1.0, "absent: every object its own pen");
    a.line_groups = Some(LineGroups::Own);
    assert_eq!(a.pens_at(200.0), 1.0);
    a.line_groups = Some(LineGroups::ByScale);
    // The wall's 0.5 and the opening's 0.25 at 1:200, 1:100, 1:50 and 1:20.
    let at = |scale: f64| (0.5 * a.pens_at(scale), 0.25 * a.pens_at(scale));
    assert_eq!(at(200.0), (0.25, 0.125));
    assert_eq!(at(100.0), (0.35, 0.175));
    assert_eq!(at(50.0), (0.5, 0.25));
    assert_eq!(at(20.0), (0.7, 0.35));
    let json = serde_json::to_value(&a).unwrap();
    assert_eq!(json, serde_json::json!({ "lineGroups": "byScale" }));
}

/// Plan notları (docs/adr/8084): a value over 0 and at most 20 m, its source said, one note a measure; written as
/// `planNotes`, absent when there is none.
#[test]
fn plan_notes_are_checked_and_written_as_the_parcel_s() {
    let note = |key, value, source: &str| PlanNote {
        key,
        value,
        source: source.into(),
    };
    let mut a = ArchSettings {
        plan_notes: vec![
            note(
                PlanNoteKey::GroundStoreyHeight,
                4.5,
                "UİP 12.3.2019, plan notu 7",
            ),
            note(PlanNoteKey::StoreyHeight, 3.2, "plan notu 8"),
        ],
        ..Default::default()
    };
    assert_eq!(a.problem(), None);
    let json = serde_json::to_value(&a).unwrap();
    assert_eq!(
        json["planNotes"][0],
        serde_json::json!({"key": "groundStoreyHeight", "value": 4.5, "source": "UİP 12.3.2019, plan notu 7"})
    );
    let back: ArchSettings = serde_json::from_value(json).unwrap();
    assert_eq!(back, a);
    assert!(a.has_plan_notes());
    let path = |a: &ArchSettings| a.problem().map(|(p, _)| p);
    a.plan_notes[1].value = 0.0;
    assert_eq!(path(&a).as_deref(), Some("planNotes.1.value"));
    a.plan_notes[1].value = 3.2;
    a.plan_notes[1].source = "  ".into();
    assert_eq!(path(&a).as_deref(), Some("planNotes.1.source"));
    a.plan_notes[1] = note(PlanNoteKey::GroundStoreyHeight, 4.0, "plan notu 9");
    assert_eq!(path(&a).as_deref(), Some("planNotes.1.key"));
    assert!(
        !serde_json::to_string(&ArchSettings::default())
            .unwrap()
            .contains("planNotes")
    );
}

/// A building's own plan notes (docs/adr/8163): a measure it notes takes the place of the project's, the others are
/// the project's; a storey in no building reads the project's; checked as the project's, said with its name.
#[test]
fn a_building_s_own_plan_notes_come_before_the_project_s_on_its_storeys() {
    let note = |key, value, source: &str| PlanNote {
        key,
        value,
        source: source.into(),
    };
    let mut a = ArchSettings {
        plan_notes: vec![
            note(
                PlanNoteKey::BuildingHeight,
                9.5,
                "UİP 12.3.2019, plan notu 3",
            ),
            note(PlanNoteKey::Storeys, 3.0, "UİP 12.3.2019, plan notu 3"),
        ],
        ..Default::default()
    };
    a.program.buildings = vec![
        crate::ProgramBuilding {
            id: "a".into(),
            name: "A Blok".into(),
            levels: vec!["a0".into(), "a1".into()],
            plan_notes: vec![
                note(PlanNoteKey::PlinthMost, 2.0, "kademe hattı A alanı"),
                note(PlanNoteKey::BuildingHeight, 12.5, "kademe hattı A alanı"),
            ],
            ..Default::default()
        },
        crate::ProgramBuilding {
            id: "b".into(),
            name: "B Blok".into(),
            levels: vec!["b0".into()],
            ..Default::default()
        },
    ];
    assert_eq!(a.problem(), None);
    assert!(a.program.has_building_plan_notes());
    let on = |level: &str| -> Vec<(PlanNoteKey, f64)> {
        a.plan_notes_on(level)
            .into_iter()
            .map(|n| (n.key, n.value))
            .collect()
    };
    assert_eq!(
        on("a1"),
        [
            (PlanNoteKey::PlinthMost, 2.0),
            (PlanNoteKey::BuildingHeight, 12.5),
            (PlanNoteKey::Storeys, 3.0)
        ]
    );
    assert_eq!(
        on("b0"),
        [
            (PlanNoteKey::BuildingHeight, 9.5),
            (PlanNoteKey::Storeys, 3.0)
        ]
    );
    assert_eq!(
        on("yok"),
        on("b0"),
        "a storey in no building reads the project's"
    );
    let json = serde_json::to_value(&a.program.buildings[0]).unwrap();
    assert_eq!(
        json["planNotes"][1],
        serde_json::json!({"key": "buildingHeight", "value": 12.5, "source": "kademe hattı A alanı"})
    );
    assert!(
        serde_json::to_value(&a.program.buildings[1])
            .unwrap()
            .get("planNotes")
            .is_none()
    );
    let mut b = a.clone();
    b.program.buildings[0].plan_notes[0].key = PlanNoteKey::BuildingHeight;
    let (path, why) = b.problem().expect("one note a measure");
    assert_eq!(path, "program.buildings[0].planNotes.1.key");
    assert!(
        why.starts_with(
            "“A Blok” binasının plan notları: “Bina yüksekliği (en çok)” için iki plan notu var"
        ),
        "{why}"
    );
    a.program.buildings[0].plan_notes[0].value = 11.0;
    assert_eq!(
        a.problem().map(|(p, _)| p).as_deref(),
        Some("program.buildings[0].planNotes.0.value")
    );
}

/// The plan's building height and storey count (docs/adr/8098): a height up to 1000 m, a whole number of storeys from
/// 1 to 200; written by their names.
#[test]
fn the_plan_s_building_height_and_storey_count_are_notes_of_their_own() {
    let note = |key, value| PlanNote {
        key,
        value,
        source: "UİP 12.3.2019, plan notu 3".into(),
    };
    let mut a = ArchSettings {
        plan_notes: vec![
            note(PlanNoteKey::BuildingHeight, 9.5),
            note(PlanNoteKey::Storeys, 3.0),
        ],
        ..Default::default()
    };
    assert_eq!(a.problem(), None);
    assert!(a.has_plan_limits());
    let json = serde_json::to_value(&a).unwrap();
    assert_eq!(json["planNotes"][0]["key"], "buildingHeight");
    assert_eq!(json["planNotes"][1]["key"], "storeys");
    assert_eq!(serde_json::from_value::<ArchSettings>(json).unwrap(), a);
    let path = |a: &ArchSettings| a.problem().map(|(p, _)| p);
    a.plan_notes[1].value = 2.5;
    assert_eq!(
        path(&a).as_deref(),
        Some("planNotes.1.value"),
        "a storey count is a whole number"
    );
    a.plan_notes[1].value = 201.0;
    assert_eq!(path(&a).as_deref(), Some("planNotes.1.value"));
    a.plan_notes[1].value = 3.0;
    a.plan_notes[0].value = 24.0;
    assert_eq!(path(&a), None, "a building is higher than a storey");
    a.plan_notes[0].value = 1001.0;
    assert_eq!(path(&a).as_deref(), Some("planNotes.0.value"));
    assert!(
        !ArchSettings {
            plan_notes: vec![note(PlanNoteKey::StoreyHeight, 3.0)],
            ..Default::default()
        }
        .has_plan_limits()
    );
    assert_eq!(
        (
            PlanNoteKey::Storeys.unit(),
            PlanNoteKey::BuildingHeight.unit()
        ),
        ("kat", "m")
    );
}

/// Bölge (docs/adr/8085): written by its name, absent when not said; the facts' names are the same.
#[test]
fn the_zone_is_written_by_its_name() {
    let a = ArchSettings {
        zone: Some(Zone::ResidentialShops),
        ..Default::default()
    };
    let json = serde_json::to_value(&a).unwrap();
    assert_eq!(json["zone"], "residentialShops");
    assert_eq!(serde_json::from_value::<ArchSettings>(json).unwrap(), a);
    for z in Zone::ALL {
        assert_eq!(serde_json::to_value(z).unwrap(), z.name());
    }
    assert!(
        !serde_json::to_string(&ArchSettings::default())
            .unwrap()
            .contains("zone")
    );
}

/// Bölge from a plan decision's Kullanım (docs/adr/8143): the profile's codes and labels, nothing else.
#[test]
fn the_zone_is_read_from_the_plan_s_uses() {
    let read = |t: &str| Zone::from_plan(t);
    assert_eq!(
        (
            read("konut"),
            read(" Ticaret "),
            read("ticaret-konut"),
            read("TİCARET + KONUT ALANI"),
            read("egitim")
        ),
        (
            Some(Zone::Residential),
            Some(Zone::Commercial),
            Some(Zone::Mixed),
            Some(Zone::Mixed),
            Some(Zone::Other)
        )
    );
    assert_eq!(
        (read("Konut alanı"), read("Park")),
        (Some(Zone::Residential), Some(Zone::Other))
    );
    assert_eq!(
        (read("konut+ticaret"), read("ticari"), read("")),
        (None, None, None)
    );
    // MPYY's detailed uses (docs/adr/9255 §12): its two dwelling areas, the mixed use by MPYY's name, the rest other.
    assert_eq!(
        (
            read("gelisme-konut"),
            read("Yerleşik konut alanı"),
            read("Ticaret-konut alanı"),
            read("ilkokul"),
            read("ÇOCUK BAHÇESİ VE OYUN ALANI"),
            read("ticaret-turizm")
        ),
        (
            Some(Zone::Residential),
            Some(Zone::Residential),
            Some(Zone::Mixed),
            Some(Zone::Other),
            Some(Zone::Other),
            Some(Zone::Other)
        )
    );
}

/// Yapı nizamı (docs/adr/8141): written by its name, absent when not said; read from a plan decision's code or label
/// only.
#[test]
fn the_layout_is_written_by_its_name_and_read_from_the_plan_s_codes() {
    let a = ArchSettings {
        layout: Some(BuildingLayout::Twin),
        ..Default::default()
    };
    let json = serde_json::to_value(&a).unwrap();
    assert_eq!(json["layout"], "twin");
    assert_eq!(serde_json::from_value::<ArchSettings>(json).unwrap(), a);
    for l in BuildingLayout::ALL {
        assert_eq!(serde_json::to_value(l).unwrap(), l.name());
    }
    assert!(
        !serde_json::to_string(&ArchSettings::default())
            .unwrap()
            .contains("layout")
    );
    let read = |t: &str| BuildingLayout::from_plan(t);
    assert_eq!(
        (
            read("A"),
            read(" bl "),
            read("I"),
            read("b"),
            read("BİTİŞİK"),
            read("İKİZ")
        ),
        (
            Some(BuildingLayout::Detached),
            Some(BuildingLayout::Block),
            Some(BuildingLayout::Twin),
            Some(BuildingLayout::Attached),
            Some(BuildingLayout::Attached),
            Some(BuildingLayout::Twin)
        )
    );
    assert_eq!(
        (read("AYRIK"), read("Blok")),
        (Some(BuildingLayout::Detached), Some(BuildingLayout::Block))
    );
    assert_eq!(
        (read("A-3"), read("ayrık nizam"), read("")),
        (None, None, None)
    );
}

/// Taşıyıcı sistem (docs/adr/8094): written by its name, traditional only when said and only of cut stone masonry.
#[test]
fn the_structure_is_written_by_its_names() {
    let stone = BuildingStructure {
        system: StructuralSystem::CutStoneMasonry,
        traditional: true,
    };
    let a = ArchSettings {
        structure: Some(stone),
        ..Default::default()
    };
    let json = serde_json::to_value(&a).unwrap();
    assert_eq!(
        json["structure"],
        serde_json::json!({"system": "cutStoneMasonry", "traditional": true})
    );
    assert_eq!(serde_json::from_value::<ArchSettings>(json).unwrap(), a);
    assert!(a.traditional_cut_stone() && a.problem().is_none());
    for s in StructuralSystem::ALL {
        assert_eq!(serde_json::to_value(s).unwrap(), s.name());
    }
    let plain = BuildingStructure {
        system: StructuralSystem::CutStoneMasonry,
        traditional: false,
    };
    assert_eq!(
        serde_json::to_value(plain).unwrap(),
        serde_json::json!({"system": "cutStoneMasonry"})
    );
    assert!(
        !ArchSettings {
            structure: Some(plain),
            ..Default::default()
        }
        .traditional_cut_stone()
    );
    let wrong = ArchSettings {
        structure: Some(BuildingStructure {
            system: StructuralSystem::ReinforcedConcrete,
            traditional: true,
        }),
        ..Default::default()
    };
    assert_eq!(
        wrong.problem().map(|p| p.0).as_deref(),
        Some("structure.traditional")
    );
    assert!(
        serde_json::from_value::<BuildingStructure>(serde_json::json!({"system": "stone"}))
            .is_err()
    );
    assert!(
        !serde_json::to_string(&ArchSettings::default())
            .unwrap()
            .contains("structure")
    );
}
