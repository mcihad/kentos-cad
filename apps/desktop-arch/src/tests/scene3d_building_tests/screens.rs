//! The building in 3D pictured, element by element (scene3d_building_tests.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

/// The building in 3D, wide and light, narrow and dark: the ribbon's place of 3B görünüm, the viewer with its tree and
/// details (docs/adr/8119) beside the plan, Katlar ▾, the bodies from two sides, a wall clicked and selected in the
/// plan, the ground storey alone, the overlapping rooms red after Denetle and the finding in Denetim;
/// the pictures are the renderer's own (KENTOS_SNAPSHOT_BACKEND=wgpu); `.run/gui-evidence/bina-3b-8067/`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/bina-3b-8067");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let (doc, _, _) = with_an_overlapping_room();
        let mut app = open(doc);
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            // A second frame: the first uploads, the second draws what is resident (the same frame selects again).
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let _ = app.update(Message::RibbonTab("arch"));
        shot(&mut app, "1-serit");
        let _ = app.update(Message::Run("scene3d.view"));
        shot(&mut app, "2-kuzeydogu");
        let seen = *app
            .scene3d_window
            .as_ref()
            .expect("the window")
            .seen
            .lock()
            .expect("seen");
        assert!(
            seen.tiles > 0 && seen.triangles > 0 && seen.waiting == 0,
            "{seen:?}"
        );
        if name == "acik" {
            // Katlar ▾ open on the strip (its button at the strip's end, before Ana pencereye al), the 1. kat
            // unticked from it; a click on the strip's empty middle (after Kesit ▾) closes it.
            use kentos_ui::snapshot::Input;
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            let mut menu = Snapshot::new(size).expect("a renderer");
            menu.settle(&mut app, App::scene3d_shown, &mut update);
            menu.input(
                &mut app,
                App::scene3d_shown,
                &mut update,
                Input::Click(iced::Point::new(1355.0, 15.0)),
            );
            send(&mut app, W::Storey(1));
            menu.settle(&mut app, App::scene3d_shown, &mut update);
            menu.settle(&mut app, App::scene3d_shown, &mut update);
            let file = out.join(format!("2b-katlar-menusu-{name}.png"));
            menu.render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
            menu.input(
                &mut app,
                App::scene3d_shown,
                &mut update,
                Input::Click(iced::Point::new(1150.0, 15.0)),
            );
            send(&mut app, W::Storey(1));
            send(&mut app, W::View(1));
            shot(&mut app, "3-guneybati");
            send(&mut app, W::View(0));
        }
        let wall = click_on(&mut app, WALL).expect("a wall clicked");
        shot(&mut app, "4-duvar-secili");
        send(&mut app, W::Close);
        shot(&mut app, "5-plan-secili");
        let _ = app.update(Message::Run("scene3d.view"));
        send(&mut app, W::Storey(1));
        if name == "acik" {
            shot(&mut app, "6-zemin-kat");
        }
        send(&mut app, W::Close);
        // Denetle: the overlapping rooms are a finding; 3B görünüm paints them red.
        let _ = app.update(Message::Run("arch.audit"));
        app.arch_audit_standards_settle();
        choose_the_overlap(&mut app);
        let _ = app.update(Message::Run("scene3d.view"));
        send(&mut app, W::Storey(1));
        send(&mut app, W::Dolly(2.0));
        shot(&mut app, "7-ortusen-mahaller");
        assert!(
            app.scene3d_window
                .as_ref()
                .expect("the window")
                .scene_parts()
                .contains(&FOUND_ROOM)
        );
        send(&mut app, W::Close);
        shot(&mut app, "8-denetim");
        let _ = wall;
    }
}

/// B9's elements in 3D (docs/adr/8070): the building from the north-east with its roof, its chimney and the ramp; then
/// the ground floor alone, its rooms hidden, with the lift, the basin and the table, from the north-east and the
/// south-west. `.run/gui-evidence/eksik-elemanlar-8070/`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::missing_elements_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn missing_elements_screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/eksik-elemanlar-8070");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(with_the_missing_elements());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let _ = app.update(Message::Run("scene3d.view"));
        shot(&mut app, "1-cati-baca-rampa");
        send(&mut app, W::Storey(1));
        send(&mut app, W::Viewer(kentos_model_view_ui::Message::Spaces));
        send(&mut app, W::Dolly(1.5));
        shot(&mut app, "2-zemin-kat-donati");
        send(&mut app, W::View(1));
        send(&mut app, W::Dolly(1.5));
        shot(&mut app, "3-zemin-kat-guneybati");
        send(&mut app, W::View(3));
        shot(&mut app, "4-zemin-kat-ustten");
        send(&mut app, W::Close);
    }
}

/// Geometri doğruluğu (docs/adr/8071; plan/bim-plan.md BIM-10): the curved building (fixtures/arch/v1/curved-building.kcad)
/// in plan and in 3D, its north wall's and its slabs' arcs smooth (the view's own step), its storeys at ±0.00 and +3.35.
/// `.run/gui-evidence/egri-bina-8071/`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::curved_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn curved_screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/egri-bina-8071");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let curved = || -> kentos_commands::DocumentSnapshotV2 {
        kentos_kcad::decode(include_bytes!(
            "../../../../../fixtures/arch/v1/curved-building.kcad"
        ))
        .expect("decodes")
    };
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(curved());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        app.viewport.camera.fit(
            &kentos_render_wgpu::Bounds {
                min_x: -1.0,
                min_y: -1.0,
                max_x: 11.0,
                max_y: 9.0,
            },
            24.0,
        );
        shot(&mut app, "1-plan");
        let _ = app.update(Message::Run("scene3d.view"));
        shot(&mut app, "2-3b");
        send(&mut app, W::View(1));
        shot(&mut app, "3-3b-guneybati");
        send(&mut app, W::Storey(1));
        send(&mut app, W::View(3));
        shot(&mut app, "4-3b-zemin-kat-ustten");
        // The spiral stair (docs/adr/8071 §9) from 60° over the ground, nearer: its treads climbing round the post.
        send(&mut app, W::Orbit(0.0, -97.0));
        send(&mut app, W::Dolly(3.0));
        shot(&mut app, "5-3b-doner-merdiven");
        send(&mut app, W::Close);
    }
}

/// Dosya › Dışa aktar with the curved building open (docs/adr/8071 §4): IFC dışa aktar (bina) and, beside it, IFC dışa
/// aktar (bina, kesilmiş gövde). `.run/gui-evidence/egri-bina-8071/5-disa-aktar-*.png`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::ifc_export_menu_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn ifc_export_menu_screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/egri-bina-8071");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(
            kentos_kcad::decode(include_bytes!(
                "../../../../../fixtures/arch/v1/curved-building.kcad"
            ))
            .expect("decodes"),
        );
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        app.tab = "file";
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        crate::tools_screens::open_ribbon_menu(&mut snapshot, &mut app, "Dışa aktar");
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join(format!("5-disa-aktar-{name}.png"));
        snapshot
            .render(app.scene3d_shown(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    }
}

/// The section building with a 1 × 1 m shaft (a void, docs/adr/0708) on its 1. kat (docs/adr/8071 §5): in 3D its
/// storey's floor slab has the shaft's hole beside the stair's. `.run/gui-evidence/egri-bina-8071/6-saft-*.png`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::shaft_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn shaft_screens() {
    use iced::Size;
    use kentos_native_application::{ExecutionContext, registry};
    use kentos_ui::snapshot::Snapshot;

    let mut doc = kentos_domain::Document::from_snapshot_v2(building()).expect("opens");
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.spaces.create",
        kentos_commands::CallOp::Execute,
        serde_json::json!({"layerId": "0", "spaces": [{
            "parts": [{"outer": {"pts": [p(9.0, 6.0), p(10.0, 6.0), p(10.0, 7.0), p(9.0, 7.0)]}}],
            "number": "1S1", "name": "Şaft", "void": true, "arch": {"level": "k1"}
        }]}),
    )
    .expect("runs");
    assert_eq!(answer["status"], "completed", "{answer}");
    // The terrace over the 1. kat would hide its floor from above: left out of the picture.
    let terrace = doc
        .entities_with_uids()
        .find_map(|(u, e)| match e {
            Entity::Slab(sl) if sl.slab.role == kentos_commands::SlabRole::Terrace => {
                Some(u.to_string())
            }
            _ => None,
        })
        .expect("the terrace");
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.entities.delete",
        kentos_commands::CallOp::Execute,
        serde_json::json!({"uids": [terrace]}),
    )
    .expect("runs");
    assert_eq!(answer["status"], "completed", "{answer}");
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/egri-bina-8071");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(doc.to_snapshot_v2());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let _ = app.update(Message::Run("scene3d.view"));
        // The 1. kat alone, its rooms off, from above: its floor slab with the stair's hole and the shaft's.
        send(&mut app, W::Storey(0));
        send(&mut app, W::Viewer(kentos_model_view_ui::Message::Spaces));
        send(&mut app, W::View(3));
        snapshot.settle(&mut app, App::view, &mut update);
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join(format!("6-saft-{name}.png"));
        snapshot
            .render(app.scene3d_shown(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
        send(&mut app, W::Close);
    }
}

/// Eğimli döşeme (docs/adr/8071 §6): the section building with a 4 × 3 m slab east of it rising 10 % northward from
/// 3.00 m over the ground, selected: its Öznitelikler's Eğim and Eğim yönü, and in 3D from the south west.
/// `.run/gui-evidence/egri-bina-8071/7-egimli-doseme-*.png`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::sloped_slab_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn sloped_slab_screens() {
    use iced::Size;
    use kentos_native_application::{ExecutionContext, registry};
    use kentos_ui::snapshot::Snapshot;

    let mut doc = kentos_domain::Document::from_snapshot_v2(building()).expect("opens");
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.slabs.create",
        kentos_commands::CallOp::Execute,
        serde_json::json!({"layerId": "0", "slabs": [{
            "parts": [{"outer": {"pts": [p(13.0, 0.0), p(17.0, 0.0), p(17.0, 3.0), p(13.0, 3.0)]}}],
            "thickness": 0.2, "offset": 3.0, "arch": {"level": "zemin"},
            "slope": {"from": p(13.0, 0.0), "to": p(13.0, 3.0), "rise": 0.3}
        }]}),
    )
    .expect("runs");
    assert_eq!(answer["status"], "completed", "{answer}");
    let uid = kentos_domain::Uuid::parse_str(answer["output"]["uids"][0].as_str().expect("its id"))
        .expect("an id");
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/egri-bina-8071");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    // Tall enough for Öznitelikler's Eğim rows under the slab's others.
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 1250.0), "acik"),
        ("dark", Size::new(1280.0, 1150.0), "koyu"),
    ] {
        let mut app = open(doc.to_snapshot_v2());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let slot = app
            .document
            .as_ref()
            .and_then(|d| d.model.slot_of(uid))
            .expect("the sloped slab");
        app.selection.set(vec![slot]);
        app.viewport.camera.fit(
            &kentos_render_wgpu::Bounds {
                min_x: -1.0,
                min_y: -1.0,
                max_x: 18.0,
                max_y: 10.0,
            },
            24.0,
        );
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        shot(&mut app, "7-egimli-doseme-oznitelikler");
        let _ = app.update(Message::Run("scene3d.view"));
        send(&mut app, W::View(1));
        shot(&mut app, "8-egimli-doseme-3b");
        send(&mut app, W::Close);
    }
}

/// Giydirme cephe in plan, in its elevation and in 3D (docs/adr/8070 §7): the plan near it (its mullions on its line,
/// its glass down its middle), the east elevation (its mullions and transoms over the building's east facade), and the
/// building from the north-east. `.run/gui-evidence/giydirme-cephe-8070/`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::curtain_wall_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn curtain_wall_screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/giydirme-cephe-8070");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(with_a_curtain_wall());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let fit = |app: &mut App, min: [f64; 2], max: [f64; 2]| {
            app.viewport.camera.fit(
                &kentos_render_wgpu::Bounds {
                    min_x: min[0],
                    min_y: min[1],
                    max_x: max[0],
                    max_y: max[1],
                },
                24.0,
            );
        };
        // A first frame lays the window out; the plan is framed after it.
        shot(&mut app, "0-acilis");
        fit(&mut app, [10.0, -1.0], [15.0, 4.0]);
        shot(&mut app, "1-plan");
        fit(&mut app, [18.0, -2.0], [34.0, 9.0]);
        shot(&mut app, "2-dogu-gorunusu");
        let _ = app.update(Message::Run("scene3d.view"));
        shot(&mut app, "3-3b-kuzeydogu");
        send(&mut app, W::Close);
    }
}

/// Giydirme cephede kapı ve pencere (docs/adr/8129): the plan near the door (its leaf and swing between the mullions'
/// faces, the glass stopped at its jambs), the east elevation (the door's and the window's lines in their cells, the
/// mullion between the window's bays gone there), and the building from the north-east and from the east in 3D.
/// `.run/gui-evidence/giydirme-kapi-8129/`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::curtain_opening_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn curtain_opening_screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/giydirme-kapi-8129");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(with_curtain_openings());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let fit = |app: &mut App, min: [f64; 2], max: [f64; 2]| {
            app.viewport.camera.fit(
                &kentos_render_wgpu::Bounds {
                    min_x: min[0],
                    min_y: min[1],
                    max_x: max[0],
                    max_y: max[1],
                },
                24.0,
            );
        };
        shot(&mut app, "0-acilis");
        fit(&mut app, [11.0, 1.0], [16.0, 6.0]);
        shot(&mut app, "1-plan-kapi");
        fit(&mut app, [18.0, -2.0], [34.0, 9.0]);
        shot(&mut app, "2-dogu-gorunusu");
        let _ = app.update(Message::Run("scene3d.view"));
        shot(&mut app, "3-3b-kuzeydogu");
        send(&mut app, W::Close);
    }
}

/// Eğimli eleman (docs/adr/8130): the lean-to pergola in plan, in the east elevation and section A, and in 3D from the
/// north-east. `.run/gui-evidence/egimli-eleman-8130/`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::sloped_member_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn sloped_member_screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/egimli-eleman-8130");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(with_a_sloped_pergola());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let fit = |app: &mut App, min: [f64; 2], max: [f64; 2]| {
            app.viewport.camera.fit(
                &kentos_render_wgpu::Bounds {
                    min_x: min[0],
                    min_y: min[1],
                    max_x: max[0],
                    max_y: max[1],
                },
                24.0,
            );
        };
        fit(&mut app, [-2.0, -3.0], [62.0, 12.0]);
        shot(&mut app, "0-hepsi");
        fit(&mut app, [10.0, 0.0], [16.0, 5.0]);
        shot(&mut app, "1-plan");
        fit(&mut app, [18.0, -2.0], [36.0, 9.0]);
        shot(&mut app, "2-dogu-gorunusu");
        fit(&mut app, [38.0, -2.0], [62.0, 9.0]);
        shot(&mut app, "3-kesit-a");
        let _ = app.update(Message::Run("scene3d.view"));
        shot(&mut app, "4-3b-kuzeydogu");
        send(&mut app, W::Close);
    }
}

/// Dikme ve kayıt in plan, in the east elevation and in 3D (docs/adr/8070 §8): the pergola's posts and rails in plan, the
/// same over the east facade in its elevation, and the building from the north-east. `.run/gui-evidence/dikme-kayit-8070/`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::member_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn member_screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/dikme-kayit-8070");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(with_a_pergola());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let fit = |app: &mut App, min: [f64; 2], max: [f64; 2]| {
            app.viewport.camera.fit(
                &kentos_render_wgpu::Bounds {
                    min_x: min[0],
                    min_y: min[1],
                    max_x: max[0],
                    max_y: max[1],
                },
                24.0,
            );
        };
        shot(&mut app, "0-acilis");
        fit(&mut app, [10.5, 0.0], [16.0, 5.0]);
        shot(&mut app, "1-plan");
        fit(&mut app, [18.0, -2.0], [34.0, 9.0]);
        shot(&mut app, "2-dogu-gorunusu");
        let _ = app.update(Message::Run("scene3d.view"));
        shot(&mut app, "3-3b-kuzeydogu");
        send(&mut app, W::Close);
    }
}

/// Kaplama in section and in 3D (docs/adr/8070 §10): section A with the asma tavan under each ground storey room's
/// slab, and the ground storey alone in 3D from the south-west and from above. `.run/gui-evidence/kaplama-8070/`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::covering_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn covering_screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/kaplama-8070");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(with_ceilings());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let fit = |app: &mut App, min: [f64; 2], max: [f64; 2]| {
            app.viewport.camera.fit(
                &kentos_render_wgpu::Bounds {
                    min_x: min[0],
                    min_y: min[1],
                    max_x: max[0],
                    max_y: max[1],
                },
                24.0,
            );
        };
        shot(&mut app, "0-acilis");
        fit(&mut app, [18.0, -2.0], [38.0, 9.0]);
        shot(&mut app, "1-kesit-a");
        let _ = app.update(Message::Run("scene3d.view"));
        send(&mut app, W::Storey(1));
        send(&mut app, W::Viewer(kentos_model_view_ui::Message::Spaces));
        send(&mut app, W::View(1));
        shot(&mut app, "2-3b-zemin-kat-guneybati");
        send(&mut app, W::View(3));
        shot(&mut app, "3-3b-zemin-kat-ustten");
        send(&mut app, W::Close);
    }
}

/// Merdiven ve rampa korkuluğu in section and in 3D (docs/adr/8128): the plan, sections A and B with the stair's and the
/// ramp's top rails and balusters, the building from the north-east with the ramp's railings, and the ground storey
/// alone with the stair's. `.run/gui-evidence/korkuluk-8128/`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::railing_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn railing_screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/korkuluk-8128");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(with_railings());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let fit = |app: &mut App, min: [f64; 2], max: [f64; 2]| {
            app.viewport.camera.fit(
                &kentos_render_wgpu::Bounds {
                    min_x: min[0],
                    min_y: min[1],
                    max_x: max[0],
                    max_y: max[1],
                },
                24.0,
            );
        };
        fit(&mut app, [-1.0, -1.0], [65.0, 10.0]);
        shot(&mut app, "0-hepsi");
        fit(&mut app, [-1.0, -1.0], [17.0, 10.0]);
        shot(&mut app, "1-plan");
        fit(&mut app, [18.0, -2.0], [40.0, 9.0]);
        shot(&mut app, "2-kesit-a");
        fit(&mut app, [43.0, -2.0], [65.0, 9.0]);
        shot(&mut app, "3-kesit-b");
        let _ = app.update(Message::Run("scene3d.view"));
        shot(&mut app, "4-3b-kuzeydogu");
        send(&mut app, W::Storey(1));
        send(&mut app, W::Viewer(kentos_model_view_ui::Message::Spaces));
        send(&mut app, W::Dolly(1.5));
        shot(&mut app, "5-3b-zemin-kat");
        send(&mut app, W::View(1));
        send(&mut app, W::Dolly(1.5));
        shot(&mut app, "6-3b-zemin-kat-guneybati");
        send(&mut app, W::Close);
    }
}

/// Çatı katmanları in section and in 3D (docs/adr/8071 §8): section B with the roof's five layers cut down its fall
/// lines, its eaves near, and the building in 3D. `.run/gui-evidence/cati-katmanlari-8071/`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::roof_layers_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn roof_layers_screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/cati-katmanlari-8071");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(with_a_layered_roof());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let fit = |app: &mut App, min: [f64; 2], max: [f64; 2]| {
            app.viewport.camera.fit(
                &kentos_render_wgpu::Bounds {
                    min_x: min[0],
                    min_y: min[1],
                    max_x: max[0],
                    max_y: max[1],
                },
                24.0,
            );
        };
        fit(&mut app, [18.0, -2.0], [36.0, 9.5]);
        shot(&mut app, "1-kesit-b");
        // Its south eaves near: the five layers each under the one over it, the covering and the insulation hatched.
        fit(&mut app, [20.4, 5.3], [22.6, 6.6]);
        shot(&mut app, "2-kesit-b-sacak");
        let _ = app.update(Message::Run("scene3d.view"));
        send(&mut app, W::View(1));
        shot(&mut app, "3-3b-guneybati");
        send(&mut app, W::Close);
    }
}

/// İçe dönen saçak in plan and in 3D (docs/adr/8071 §10): the L roof's eaves, ridges, hips, its valley and an arrow on
/// each face, then the building from the south-west and the north-east. `.run/gui-evidence/ic-donen-sacak-8071/`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::l_roof_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn l_roof_screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/ic-donen-sacak-8071");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(with_an_l_roof());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        app.viewport.camera.fit(
            &kentos_render_wgpu::Bounds {
                min_x: -2.0,
                min_y: -2.0,
                max_x: 14.0,
                max_y: 11.0,
            },
            24.0,
        );
        shot(&mut app, "1-plan");
        let _ = app.update(Message::Run("scene3d.view"));
        send(&mut app, W::View(1));
        shot(&mut app, "2-3b-guneybati");
        send(&mut app, W::View(0));
        shot(&mut app, "3-3b-kuzeydogu");
        send(&mut app, W::Close);
    }
}

/// Kiriş çizelgesi and Kaplama çizelgesi (docs/adr/8070 §11): the pergola's building with an asma tavan in its first
/// ground storey room, the two schedules placed south of it. `.run/gui-evidence/eleman-cizelgeleri-8070/`:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib scene3d_building_tests::element_schedule_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn element_schedule_screens() {
    use iced::Size;
    use kentos_native_application::{ExecutionContext, registry};
    use kentos_ui::snapshot::Snapshot;

    let mut doc = kentos_domain::Document::from_snapshot_v2(with_a_pergola()).expect("opens");
    let room = doc
        .entities_with_uids()
        .find_map(|(u, e)| match e {
            Entity::Space(s) if !s.space.void && s.space.arch.level.as_deref() == Some("zemin") => {
                Some(u.to_string())
            }
            _ => None,
        })
        .expect("a room");
    for (name, input) in [
        (
            "cad.slabs.create",
            serde_json::json!({"layerId": "0", "slabs": [{"space": room, "thickness": 0.0125, "offset": 2.6125,
                "material": "Alçıpan", "arch": {"level": "zemin"},
                "covering": {"predefined": "CEILING", "name": "Asma tavan"}}]}),
        ),
        (
            "cad.schedules.create",
            serde_json::json!({"layerId": "0", "at": {"x": 0.0, "y": -4.0}, "of": "beams"}),
        ),
        (
            "cad.schedules.create",
            serde_json::json!({"layerId": "0", "at": {"x": 0.0, "y": -10.0}, "of": "coverings"}),
        ),
    ] {
        let answer = registry::run(
            &mut ExecutionContext::new(&mut doc),
            name,
            kentos_commands::CallOp::Execute,
            input,
        )
        .expect("runs");
        assert_eq!(answer["status"], "completed", "{answer}");
    }
    let snap = doc.to_snapshot_v2();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/eleman-cizelgeleri-8070");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 700.0), "koyu"),
    ] {
        let mut app = open(snap.clone());
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::scene3d_shown, &mut update);
            snapshot.settle(app, App::scene3d_shown, &mut update);
            let file = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.scene3d_shown(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        shot(&mut app, "0-acilis");
        app.viewport.camera.fit(
            &kentos_render_wgpu::Bounds {
                min_x: -1.0,
                min_y: -13.0,
                max_x: 9.0,
                max_y: -3.0,
            },
            24.0,
        );
        shot(&mut app, "1-cizelgeler");
    }
}
