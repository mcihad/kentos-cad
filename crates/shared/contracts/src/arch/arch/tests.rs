use super::*;

fn wall(pts: &[(f64, f64)], width: f64) -> WallFields {
    WallFields {
        pts: pts.iter().map(|&(x, y)| Vec2 { x, y }).collect(),
        bulges: None,
        closed: false,
        width,
        justify: WallJustify::Center,
        offset: 0.0,
        style: None,
        components: Vec::new(),
        caps: WallCaps::Closed,
        fill: None,
        height: None,
        arch: ArchInfo::default(),
        joins: WallJoins::default(),
        cleanup: true,
        curtain: None,
    }
}

#[test]
fn the_builtin_styles_hold_and_their_walls_too() {
    let styles = builtin_wall_styles();
    assert_eq!(wall_styles_problem(&styles), None);
    for s in &styles {
        let mut w = wall(&[(0.0, 0.0), (5.0, 0.0)], s.new_width());
        w.components = s.components.clone();
        assert_eq!(w.problem(), None, "{}", s.name);
        let t = w.thicknesses().unwrap();
        assert!(
            (t.iter().fold(0.0, |a, b| a + b) - w.width).abs() < 1e-12,
            "{}",
            s.name
        );
    }
}

#[test]
fn the_rest_takes_what_the_width_leaves() {
    let s = &builtin_wall_styles()[0];
    assert_eq!(
        component_thicknesses(0.30, &s.components).unwrap()[1],
        0.30 - 0.10
    );
    assert_eq!(component_thicknesses(0.09, &s.components), None);
    let mut w = wall(&[(0.0, 0.0), (5.0, 0.0)], 0.09);
    w.components = s.components.clone();
    assert_eq!(w.problem().unwrap().0, "width");
}

#[test]
fn a_path_needs_two_distinct_points_and_a_closed_one_three() {
    assert_eq!(wall(&[(0.0, 0.0)], 0.2).problem().unwrap().0, "pts");
    assert_eq!(
        wall(&[(0.0, 0.0), (0.0, 0.0)], 0.2).problem().unwrap().0,
        "pts[1]"
    );
    let mut w = wall(&[(0.0, 0.0), (4.0, 0.0)], 0.2);
    w.closed = true;
    w.bulges = Some(vec![0.0, 0.0]);
    assert_eq!(w.problem().unwrap().0, "pts");
    w.bulges = Some(vec![1.0, 1.0]);
    assert_eq!(w.problem(), None, "a round wall of two half circles");
}

#[test]
fn the_detail_follows_the_scale_unless_set() {
    assert_eq!(WallDetail::at_scale(20.0), WallDetail::Detailed);
    assert_eq!(WallDetail::at_scale(50.0), WallDetail::Standard);
    assert_eq!(WallDetail::at_scale(100.0), WallDetail::Schematic);
    let set = ArchSettings {
        levels: Vec::new(),
        detail: Some(WallDetail::Detailed),
        space_method: None,
        phase_view: None,
        ..Default::default()
    };
    assert_eq!(set.detail_at(500.0), WallDetail::Detailed);
}

#[test]
fn room_choices_are_optional_ordered_exact_text_and_reading_a_prefix_changes_nothing() {
    let old = ArchSettings::default();
    assert!(!old.has_space_choices());
    assert_eq!(serde_json::to_value(&old).unwrap(), serde_json::json!({}));
    let a: ArchSettings = serde_json::from_value(serde_json::json!({
        "levels":[{"id":"zemin","name":"Zemin kat","elevation":0.}],
        "spaceNames":["Mutfak","mutfak","Çalışma"],"spaceUsages":["Konut","Ofis"],
        "spaceNumberPrefixes":{"zemin":"Z-"}
    }))
    .unwrap();
    let before = a.clone();
    assert_eq!(a.problem(), None);
    assert!(a.has_space_choices());
    assert_eq!(a.space_first_number("zemin").as_deref(), Some("Z-001"));
    assert_eq!(a.space_first_number("yok"), None);
    assert_eq!(a, before);
    assert_eq!(
        serde_json::from_value::<ArchSettings>(serde_json::to_value(&a).unwrap()).unwrap(),
        a
    );
}

/// The level a drawing opens on (docs/adr/0720 §1): a level, null for Katsız, absent for its ground level; one of
/// the project's, and none without levels.
#[test]
fn the_level_state_is_a_level_katsiz_or_absent_and_needs_the_projects_levels() {
    let levels = serde_json::json!([{"id":"zemin","name":"Zemin kat","elevation":0.},{"id":"k1","name":"1. kat","elevation":3.}]);
    let read = |extra: serde_json::Value| {
        let mut v = serde_json::json!({ "levels": levels });
        v.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        serde_json::from_value::<ArchSettings>(v).unwrap()
    };
    let on = read(serde_json::json!({"activeLevel":"k1","levelView":"below"}));
    assert_eq!(
        (on.active_level.clone(), on.level_view),
        (Some(Some("k1".into())), Some(LevelView::Below))
    );
    assert!(on.has_level_state() && on.problem().is_none());
    let katsiz = read(serde_json::json!({"activeLevel":null}));
    assert_eq!(katsiz.active_level, Some(None));
    assert_eq!(
        serde_json::to_value(&katsiz).unwrap()["activeLevel"],
        serde_json::Value::Null
    );
    assert!(katsiz.problem().is_none());
    let plain = read(serde_json::json!({}));
    assert!(!plain.has_level_state());
    assert!(
        serde_json::to_value(&plain)
            .unwrap()
            .get("activeLevel")
            .is_none()
    );
    assert_eq!(
        read(serde_json::json!({"activeLevel":"yok"}))
            .problem()
            .unwrap()
            .0,
        "activeLevel"
    );
    let bare: ArchSettings =
        serde_json::from_value(serde_json::json!({"levelView":"active"})).unwrap();
    assert_eq!(bare.problem().unwrap().0, "levelView");
    assert_eq!(
        LevelView::ALL.map(LevelView::name),
        ["all", "active", "below"]
    );
}

#[test]
fn room_choice_limits_and_unknown_prefix_levels_are_rejected_without_normalizing_values() {
    for key in ["spaceNames", "spaceUsages"] {
        for values in [
            serde_json::json!([""]),
            serde_json::json!([" "]),
            serde_json::json!([" Mutfak"]),
            serde_json::json!(["Mutfak "]),
            serde_json::json!(["A\nB"]),
            serde_json::json!(["A", "A"]),
            serde_json::json!(["x".repeat(257)]),
            serde_json::json!((0..257).map(|i| format!("N{i}")).collect::<Vec<_>>()),
        ] {
            let a: ArchSettings = serde_json::from_value(serde_json::json!({key:values})).unwrap();
            assert!(a.problem().unwrap().0.starts_with(key));
        }
        let a: ArchSettings =
            serde_json::from_value(serde_json::json!({key:["ç".repeat(256)]})).unwrap();
        assert_eq!(a.problem(), None);
    }
    let mut a: ArchSettings = serde_json::from_value(serde_json::json!({
        "levels":[{"id":"zemin","name":"Zemin kat","elevation":0.}],
        "spaceNumberPrefixes":{"yok":"Z-"}
    }))
    .unwrap();
    assert_eq!(a.problem().unwrap().0, "spaceNumberPrefixes.yok");
    a.space_number_prefixes.clear();
    for prefix in [
        "".to_owned(),
        " ".into(),
        "Z- ".into(),
        "A\t".into(),
        "ç".repeat(254),
    ] {
        a.space_number_prefixes.insert("zemin".into(), prefix);
        assert_eq!(a.problem().unwrap().0, "spaceNumberPrefixes.zemin");
    }
    a.space_number_prefixes
        .insert("zemin".into(), "ç".repeat(253));
    assert_eq!(a.problem(), None);
    assert_eq!(a.space_first_number("zemin").unwrap().chars().count(), 256);
    let mut many = ArchSettings::default();
    for i in 0..1500 {
        let id = format!("floor-{i}");
        many.levels.push(ArchLevel {
            id: id.clone(),
            name: format!("Kat {i}"),
            elevation: i as f64,
            height: None,
        });
        many.space_number_prefixes.insert(id, format!("{i}-"));
    }
    assert_eq!(many.problem(), None);
    many.space_number_prefixes
        .insert("missing".into(), "X-".into());
    assert_eq!(many.problem().unwrap().0, "spaceNumberPrefixes.missing");
}
