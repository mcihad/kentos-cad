use super::*;

fn source(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/formats/v1")
        .join(name)
}

/// A DWG or DXF of another program opens as the drawing itself and a save writes into it (docs/adr/9510); an NCZ is only
/// read. Opening changes no file, and a copy saved elsewhere is the same drawing.
#[test]
fn another_program_s_dwg_and_dxf_are_the_drawing_s_own_file_and_an_ncz_is_only_read() {
    let dir = scratch("cad-direct-open");
    for name in [
        "../../exchange/v1/set.dxf",
        "units-once/in.dxf",
        "dwg/mm.dwg",
        "ncz/01-her-tur.ncz",
    ] {
        let original = std::fs::read(source(name)).expect("source");
        // A copy: the save writes over it.
        let path = dir.join(PathBuf::from(name).file_name().expect("a name"));
        std::fs::write(&path, &original).expect("a copy");
        let mut s = Session::open(&path).expect("CAD opens directly");
        let summary = s.summary();
        assert_eq!(summary["settings"]["workspace"], "cad");
        assert!(summary["openedCad"]["report"].is_object());
        assert!(!s.document().is_empty());
        assert!(s.undo().is_none(), "opening is the baseline");
        assert_eq!(std::fs::read(&path).expect("untouched"), original);
        let expected = s.document().to_snapshot_v2();
        if name.ends_with(".ncz") {
            assert!(summary["path"].is_null(), "an NCZ is never the save path");
            assert_eq!(s.save(None).expect_err("must choose path").code, "no_path");
            let refused = s.save(Some(&path)).expect_err("an NCZ is not written");
            assert_eq!(refused.code, "invalid_file_path");
            assert_eq!(std::fs::read(&path).expect("untouched"), original);
        } else {
            assert_eq!(summary["path"], path.display().to_string(), "{name}");
            s.save(None).expect("saved into its file");
            let backup = kentos_headless::cad_save::backup_path(&path);
            assert_eq!(std::fs::read(&backup).expect("the backup"), original);
            let back = Session::open(&path).expect("reopens");
            assert_eq!(back.document().to_snapshot_v2(), expected, "{name}");
        }
        let target = dir.join(format!(
            "{}-kopya.dxf",
            path.file_stem().unwrap().to_string_lossy()
        ));
        s.save(Some(&target)).expect("saved elsewhere");
        let back = Session::open(&target).expect("native reopen");
        assert_eq!(back.document().to_snapshot_v2(), expected, "{name}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// A DXF without handles or the tables a drawing stands on opens too, but nothing can be saved into it: the drawing goes
/// to a file of its own.
#[test]
fn a_dxf_too_bare_to_be_saved_into_is_only_read() {
    let dir = scratch("cad-bare-open");
    let path = dir.join("mm.dxf");
    let original = std::fs::read(source("dxf-units/mm.dxf")).expect("source");
    std::fs::write(&path, &original).expect("a copy");
    let mut s = Session::open(&path).expect("opens");
    assert!(s.summary()["path"].is_null());
    assert_eq!(s.save(None).expect_err("must choose path").code, "no_path");
    let refused = s.save(Some(&path)).expect_err("not over it");
    assert_eq!(refused.code, "source_overwrite");
    assert_eq!(std::fs::read(&path).expect("untouched"), original);
    let target = dir.join("kopya.dxf");
    s.save(Some(&target)).expect("saved elsewhere");
    let back = Session::open(&target).expect("reopens");
    assert_eq!(
        back.document().to_snapshot_v2(),
        s.document().to_snapshot_v2()
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// A drawing asked for without a unit is a building in metres at 1:100 (docs/adr/0626 §1); a millimetre one is drawn at
/// 1:1, one on a coordinate system at 1:1000.
#[test]
fn local_cad_defaults_to_a_building_in_metres() {
    let choices = kentos_headless::new_drawing(&json!({})).expect("default CAD");
    assert_eq!(choices.drawing_unit, Some(kentos_commands::DrawingUnit::M));
    assert_eq!(choices.plot_scale, 100.0);
    assert_eq!(choices.srid, 0);
    let detail = kentos_headless::new_drawing(&json!({ "drawingUnit":"mm"})).expect("a detail");
    assert_eq!(detail.plot_scale, 1.0);
    let survey = kentos_headless::new_drawing(&json!({ "srid":5256})).expect("a site plan");
    assert_eq!(survey.plot_scale, 1000.0);
    assert_eq!(survey.drawing_unit, None);
}

/// An NCZ's circles, arcs and texts open in the plane of the height their records hold (docs/adr/9407 decision 27),
/// through the reader every channel opens it with (MCP, Python, the agent), and keep it saved as KentOS's own file.
#[test]
fn an_nczs_circles_arcs_and_texts_open_at_their_zs_and_keep_them_saved() {
    let dir = scratch("ncz-planes");
    let zs = |s: &Session| -> Vec<Option<f64>> {
        s.document()
            .entities()
            .filter_map(|e| match e {
                kentos_commands::Entity::Circle(c) => Some(c.z),
                kentos_commands::Entity::Arc(a) => Some(a.z),
                kentos_commands::Entity::Text(t) => Some(t.z),
                _ => None,
            })
            .collect()
    };
    // `seed_heights` (scripts/fixtures/ncz_reference.py): a circle at 0 and a text whose height was the pen's have none.
    let want = [
        Some(1043.25),
        None,
        Some(1044.5),
        Some(1045.75),
        Some(1046.125),
        None,
        Some(-12.5),
    ];
    let mut s = Session::open(&source("ncz/09-kotlar.ncz")).expect("NCZ opens");
    assert_eq!(zs(&s), want);
    let target = dir.join("09-kotlar.dxf");
    s.save(Some(&target)).expect("native save");
    assert_eq!(zs(&Session::open(&target).expect("native reopen")), want);
    let _ = std::fs::remove_dir_all(dir);
}
