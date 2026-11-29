//! The volume window pictured (volume_window_tests.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

/// The window, wide and narrow, light and dark; `.run/gui-evidence/yol-y8-*`:
///
/// ```text
/// cargo test -p kentos-desktop --lib volume_window_tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik-genis"),
        ("dark", Size::new(1100.0, 650.0), "koyu-dar"),
    ] {
        let mut app = app();
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::view, &mut update);
            let file = out.join(format!("yol-y8-{file}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let _ = app.update(Message::RibbonTab("corridor"));
        let _ = app.update(Message::Run("volume.editor"));
        shot(&mut app, "kubaj");
        // Between the surfaces of the side corridor, the stale one.
        send(&mut app, W::Show(true));
        shot(&mut app, "kubaj-cetvel");
        // Stripped and benched: the topsoil and the benches in the sheet.
        send(&mut app, W::AddStrip);
        send(&mut app, W::Strip(0, 1, "600".into()));
        send(&mut app, W::Strip(0, 2, "0,3".into()));
        send(&mut app, W::Bench(0, "3".into()));
        send(&mut app, W::Bench(1, "0,5".into()));
        shot(&mut app, "kubaj-siyirma");
        send(&mut app, W::Choose(1));
        send(&mut app, W::Show(false));
        shot(&mut app, "kubaj-yuzey");
        send(&mut app, W::Cancel);
        // Approved, then its corridor sampled more densely: the window says how today's figures differ.
        let _ = app.update(Message::Run("volume.editor"));
        send(&mut app, W::Choose(0));
        send(&mut app, W::Approve(true));
        send(&mut app, W::Cancel);
        densify(&mut app);
        let _ = app.update(Message::Run("volume.editor"));
        send(&mut app, W::Choose(0));
        shot(&mut app, "kubaj-onay");
        send(&mut app, W::Cancel);
    }
}

/// The Kübaj window on its tidy layout (DESIGN.md §7.19) with a rule and the pavement layers; `.run/gui-evidence/yol-y26/`:
///
/// ```text
/// cargo test -p kentos-desktop --lib volume_window_tests::screens_rules -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_rules() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-y26");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik-genis"),
        ("dark", Size::new(1100.0, 650.0), "koyu-dar"),
    ] {
        let mut app = app();
        paved(&mut app);
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::view, &mut update);
            let file = out.join(format!("y26-3-{file}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let _ = app.update(Message::RibbonTab("corridor"));
        let _ = app.update(Message::Run("volume.editor"));
        send(&mut app, W::Choose(0));
        shot(&mut app, "kubaj-yol-zemin");
        send(
            &mut app,
            W::Rule(Some(kentos_commands::VolumeRule::FormationGround)),
        );
        send(&mut app, W::View(crate::volume_window::Shown::Layers));
        shot(&mut app, "kubaj-formasyon-tabakalar");
        send(&mut app, W::Cancel);
    }
}

/// The Y30.3 pictures, `.run/gui-evidence/yol-y26/y30-3-*`:
///
/// ```text
/// cargo test -p kentos-desktop --lib volume_window_tests::screens_curve -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_curve() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-y26");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik-genis"),
        ("dark", Size::new(1100.0, 650.0), "koyu-dar"),
    ] {
        let mut app = app();
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::view, &mut update);
            let file = out.join(format!("y30-3-{file}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let _ = app.update(Message::RibbonTab("corridor"));
        // Each state on a window opened afresh: a switch's slide does not run in a snapshot, and a state changed under
        // a drawn switch would show it half way.
        let _ = app.update(Message::Run("volume.editor"));
        send(&mut app, W::Choose(0));
        send(&mut app, W::Curve(true));
        shot(&mut app, "kubaj-kurp");
        send(&mut app, W::Cancel);
        // A second app and renderer: the snapshot keeps its widget tree, so a switch drawn on keeps sliding.
        let mut other = self::app();
        let _ = other
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        other.apply_settings();
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let _ = other.update(Message::RibbonTab("corridor"));
        let _ = other.update(Message::Run("volume.editor"));
        send(&mut other, W::Choose(0));
        send(
            &mut other,
            W::Method(kentos_commands::VolumeMethod::Prismoidal),
        );
        snapshot.settle(&mut other, App::view, &mut |app: &mut App, message| {
            let _ = app.update(message);
        });
        let file = out.join(format!("y30-3-kubaj-kurp-prizmoidal-{name}.png"));
        snapshot
            .render(other.view(), &other.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    }
}

/// The Kübaj window's tables on the kit's data table (DESIGN.md §7.6): the factors and strips typed in a grid, the sheet
/// scrolling under its head; `.run/gui-evidence/tablolar/`:
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib volume_window_tests::screens_tables -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_tables() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/tablolar");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1440.0, 900.0), "koyu"),
    ] {
        let mut app = app();
        paved(&mut app);
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::view, &mut update);
            let file = out.join(format!("kubaj-{file}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        let _ = app.update(Message::RibbonTab("corridor"));
        let _ = app.update(Message::Run("volume.editor"));
        send(&mut app, W::Choose(0));
        for (j, row) in [["0", "120", "1,25", "0,90"], ["120", "600", "1,30", "0,95"]]
            .iter()
            .enumerate()
        {
            for (k, v) in row.iter().enumerate() {
                send(&mut app, W::Factor(j, k, (*v).into()));
            }
        }
        send(&mut app, W::Line(1));
        send(&mut app, W::AddStrip);
        for (k, v) in ["0", "600", "0,30"].iter().enumerate() {
            send(&mut app, W::Strip(0, k, (*v).into()));
        }
        send(&mut app, W::Show(true));
        shot(&mut app, "cetvel");
        send(&mut app, W::Cancel);
    }
}

/// The budget in Kübaj, light and dark; `.run/gui-evidence/yol-y35/`:
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib volume_window_tests::screens_uncertainty -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_uncertainty() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-y35");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1440.0, 900.0), "koyu"),
    ] {
        for (sigma, beta, accept, step) in [("0,05", "0,02", "3", "tutar"), ("2", "", "1", "yakin")]
        {
            let mut app = app();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            let _ = app.update(Message::RibbonTab("corridor"));
            let _ = app.update(Message::Run("volume.editor"));
            send(&mut app, W::Choose(0));
            for (k, v) in [(0, sigma), (1, beta), (2, accept)] {
                send(&mut app, W::Uncertainty(k, v.into()));
            }
            send(&mut app, W::View(crate::volume_window::Shown::Budget));
            let mut snapshot = Snapshot::new(size).expect("a renderer");
            let mut update = |app: &mut App, m: Message| {
                let _ = app.update(m);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("y35-{step}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        }
    }
}

/// The progress in Kübaj, light and dark: October's survey against September's, and a survey of the western half;
/// `.run/gui-evidence/yol-y36/`:
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib volume_window_tests::screens_progress -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_progress() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-y36");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1440.0, 900.0), "koyu"),
    ] {
        for (survey, previous, step) in [("t-4", Some("t-3"), "ekim"), ("t-5", None, "bati")] {
            let mut app = surveyed();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            let _ = app.update(Message::RibbonTab("corridor"));
            let _ = app.update(Message::Run("volume.editor"));
            send(&mut app, W::Choose(0));
            send(&mut app, W::Survey(Some(survey.into())));
            send(&mut app, W::Previous(previous.map(Into::into)));
            let mut snapshot = Snapshot::new(size).expect("a renderer");
            let mut update = |app: &mut App, m: Message| {
                let _ = app.update(m);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("y36-{step}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        }
    }
}

/// The comparison in Kübaj, light and dark: the main road against the wider curve and the higher crest;
/// `.run/gui-evidence/yol-y37/`:
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib volume_window_tests::screens_compare -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_compare() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-y37");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, name) in [("light", "acik"), ("dark", "koyu")] {
        for (picked, step) in [(&["v-5", "v-6"][..], "iki"), (&["v-6"][..], "kot")] {
            let mut app = alternatives();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            let _ = app.update(Message::RibbonTab("corridor"));
            let _ = app.update(Message::Run("volume.editor"));
            send(&mut app, W::Choose(0));
            for id in picked {
                send(&mut app, W::Alternative((*id).into(), true));
            }
            let mut snapshot = Snapshot::new(Size::new(1440.0, 900.0)).expect("a renderer");
            let mut update = |app: &mut App, m: Message| {
                let _ = app.update(m);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("y37-{step}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        }
    }
}

/// The ledger in Kübaj, light and dark: by 100 m with its bars and concentration, the largest stretches, by regions;
/// `.run/gui-evidence/yol-y43/`:
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib volume_window_tests::screens_ledger -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_ledger() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-y43");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik-genis"),
        ("dark", Size::new(1100.0, 650.0), "koyu-dar"),
    ] {
        let mut app = app();
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::RibbonTab("corridor"));
        let _ = app.update(Message::Run("volume.editor"));
        send(&mut app, W::Choose(0));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, m: Message| {
            let _ = app.update(m);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::view, &mut update);
            let file = out.join(format!("y43-{file}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        send(&mut app, W::View(crate::volume_window::Shown::Ledger));
        shot(&mut app, "defter");
        send(&mut app, W::View(crate::volume_window::Shown::Largest));
        shot(&mut app, "en-buyuk");
        send(&mut app, W::View(crate::volume_window::Shown::Ledger));
        send(&mut app, W::LedgerDecimals(0));
        send(&mut app, W::LedgerRegions(true));
        shot(&mut app, "bolgeler");
        send(&mut app, W::LedgerDecimals(2));
        send(&mut app, W::LedgerFactors);
        shot(&mut app, "katsayilar");
    }
}

/// The approvals' history in Kübaj, light and dark: two hakediş, the second after the corridor was sampled more densely,
/// then revoked; `.run/gui-evidence/yol-y44/`:
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib volume_window_tests::screens_history -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_history() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-y44");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik-genis"),
        ("dark", Size::new(1100.0, 650.0), "koyu-dar"),
    ] {
        let mut app = app();
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::RibbonTab("corridor"));
        let _ = app.update(Message::Run("volume.editor"));
        send(&mut app, W::Choose(0));
        send(&mut app, W::ApprovalNote("1. hakediş".into()));
        send(&mut app, W::Approve(true));
        send(&mut app, W::Cancel);
        densify(&mut app);
        let _ = app.update(Message::Run("volume.editor"));
        send(&mut app, W::Choose(0));
        send(&mut app, W::ApprovalNote("2. hakediş".into()));
        send(&mut app, W::Approve(true));
        send(&mut app, W::View(crate::volume_window::Shown::History));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, m: Message| {
            let _ = app.update(m);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::view, &mut update);
            let file = out.join(format!("y44-{file}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        shot(&mut app, "iki-hakedis");
        send(&mut app, W::ApprovalNote("Zemin raporu değişti".into()));
        send(&mut app, W::Approve(false));
        send(&mut app, W::View(crate::volume_window::Shown::History));
        shot(&mut app, "kaldirildi");
    }
}

/// The states: the sample's fill factor told, light and wide; densities with masses, dark and narrow.
/// `.run/gui-evidence/yol-y51/`:
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib volume_window_tests::screens_states -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_states() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-y51");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (case, theme, size, name) in [
        (
            "Ana kübaj: sıkışma 0,9 zeminin yapamayacağını söylüyor",
            "light",
            Size::new(1440.0, 900.0),
            "katsayi-acik-genis",
        ),
        (
            "Yoğunluklu iki satır: kütleler",
            "light",
            Size::new(1440.0, 900.0),
            "yogunluk-acik-genis",
        ),
        (
            "Yoğunluk ve katsayı karışık",
            "dark",
            Size::new(1100.0, 650.0),
            "karisik-koyu-dar",
        ),
        (
            "Kaya: sıkışık yerindekinden hafif",
            "dark",
            Size::new(1440.0, 900.0),
            "kaya-koyu-genis",
        ),
    ] {
        let mut app = states_app(case);
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::RibbonTab("corridor"));
        let _ = app.update(Message::Run("volume.editor"));
        send(&mut app, W::Choose(0));
        send(&mut app, W::View(crate::volume_window::Shown::States));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, m: Message| {
            let _ = app.update(m);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join(format!("y51-hacim-halleri-{name}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    }
}

/// `.run/gui-evidence/yol-y69/`:
///
/// ```text
/// cargo test -p kentos-desktop --lib volume_window_tests::screens_grid -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_grid() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-y69");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik-genis"),
        ("dark", Size::new(1100.0, 650.0), "koyu-dar"),
    ] {
        let mut app = app();
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        let _ = app.update(Message::RibbonTab("corridor"));
        let _ = app.update(Message::Run("volume.new"));
        send(&mut app, W::Name("Izgara kübajı".into()));
        send(&mut app, W::Method(kentos_commands::VolumeMethod::Grid));
        send(&mut app, W::Cell("2".into()));
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join(format!("y69-izgara-{name}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    }
}

/// The progress refused and as a draft, light and dark; `.run/gui-evidence/yol-num04/`:
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib volume_window_tests::screens_heights -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_heights() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-num04");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik"),
        ("dark", Size::new(1100.0, 800.0), "koyu"),
    ] {
        for (assume, step) in [(false, "ret"), (true, "taslak")] {
            let (mut app, _) = surveyed_as("Ölçünün düşey sistemi bilinmiyor: ret");
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            let _ = app.update(Message::RibbonTab("corridor"));
            let _ = app.update(Message::Run("volume.editor"));
            send(&mut app, W::Choose(0));
            send(&mut app, W::Survey(Some("t-3".into())));
            send(&mut app, W::AssumeHeights(assume));
            let mut snapshot = Snapshot::new(size).expect("a renderer");
            let mut update = |app: &mut App, m: Message| {
                let _ = app.update(m);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("num04-donem-{step}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        }
    }
}

/// Kübaj on a section method's volume and a surfaces method's, light; `.run/gui-evidence/yol-y102/`:
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib volume_window_tests::screens_basis -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_basis() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-y102");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (k, step) in [(0, "kesitler"), (1, "yuzeyler")] {
        let mut app = surveyed();
        let _ = app.update(Message::RibbonTab("corridor"));
        let _ = app.update(Message::Run("volume.editor"));
        send(&mut app, W::Choose(k));
        let mut snapshot = Snapshot::new(Size::new(1440.0, 900.0)).expect("a renderer");
        let mut update = |app: &mut App, m: Message| {
            let _ = app.update(m);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join(format!("y102-kubaj-{step}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    }
}

/// Kübaj saying what it is computed from (docs/adr/1040): the ground never accepted, light at 1440 px; accepted,
/// light; a ground point deleted after it was accepted, dark at 1100 px; `.run/gui-evidence/yol-y105/`:
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib volume_window_tests::screens_sources -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_sources() {
    use iced::Size;
    use kentos_native_application::ExecutionContext;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-y105");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let mut app = app();
    let _ = app.update(Message::RibbonTab("corridor"));
    let _ = app.update(Message::Run("volume.editor"));
    send(&mut app, W::Choose(0));
    for (step, theme, size) in [
        ("kabul-edilmedi", "light", Size::new(1440.0, 900.0)),
        ("kabul-edildi", "light", Size::new(1440.0, 900.0)),
        (
            "kabulden-sonra-degisti-koyu",
            "dark",
            Size::new(1100.0, 760.0),
        ),
    ] {
        match step {
            "kabul-edildi" => {
                let _ = kentos_native_application::road_terrains_edit::execute(
                    &mut ExecutionContext::new(model(&mut app)),
                    kentos_commands::TerrainsEdit {
                        operation: kentos_commands::TerrainsEditOperation::Accept,
                        surface: None,
                        id: Some("t-1".into()),
                        expected_revision: None,
                    },
                );
            }
            "kabulden-sonra-degisti-koyu" => {
                let first = model(&mut app)
                    .entities_with_uids()
                    .next()
                    .map(|(uid, _)| uid.to_string())
                    .expect("a point");
                let _ = kentos_native_application::delete::execute(
                    &mut ExecutionContext::new(model(&mut app)),
                    serde_json::from_value(serde_json::json!({ "uids": [first] }))
                        .expect("the input"),
                );
            }
            _ => {}
        }
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        send(&mut app, W::Choose(0));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, m: Message| {
            let _ = app.update(m);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join(format!("y105-kubaj-kaynaklar-{step}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    }
}

/// Kübaj approved, then its corridor written again (sampled more densely): the approval's note says how today's figures
/// differ and which source moved since (docs/adr/1041); light at 1440 px, dark at 1100 px; `.run/gui-evidence/yol-y106/`:
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib volume_window_tests::screens_approval_sources -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens_approval_sources() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/yol-y106");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (name, theme, size) in [
        ("acik", "light", Size::new(1440.0, 900.0)),
        ("koyu", "dark", Size::new(1100.0, 760.0)),
    ] {
        let mut app = app();
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::RibbonTab("corridor"));
        let _ = app.update(Message::Run("volume.editor"));
        send(&mut app, W::Choose(0));
        send(&mut app, W::ApprovalNote("1. hakediş".into()));
        send(&mut app, W::Approve(true));
        send(&mut app, W::Cancel);
        densify(&mut app);
        let _ = app.update(Message::Run("volume.editor"));
        send(&mut app, W::Choose(0));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, m: Message| {
            let _ = app.update(m);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join(format!("y106-kubaj-onaydan-beri-{name}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    }
}
