//! Katmanın koordinatlarını dönüştür's preview (reproject_window.rs, docs/adr/2500) on the drawing of
//! `cad.layers.reproject`'s shared cases: a layer's Koordinat sistemi ▸ Dönüştür ▸ opens the window on the command's plan, which is the shared
//! case's (each object's shift, the notes, the shifts summed up, the chain's verdict, the warnings) with nothing
//! written; Uygula writes the case's move as one undo step, Vazgeç nothing; a layer whose text and circle do not move
//! says each reason counted, as the case does, and Nesneleri seç selects the objects. A layer with Zs whose datum
//! shifts asks, as its case does (docs/adr/9407 decision 32): Z'ler › Bırakılsın or Nesnelerin kotları › Projeninkiyle
//! aynı plans it again, each the case's plan; Elipsoit yüksekliği and Çevrilsin plan the Zs through the geoid, the chain
//! naming its grid (plan/geometri.md GM-52). And its pictures.

use crate::gis;
use kentos_domain::Slot;
use serde_json::Value;

use crate::app::{App, Dialog, Message};
use crate::layer_crs::Event as L;
use crate::reproject_window::Event as R;
use crate::traces::Control;

fn cases() -> Value {
    serde_json::from_str(include_str!("../../../../fixtures/commands/v1/cad.layers.reproject.json")).expect("cases")
}

/// The cases of objects with Zs, the project's heights said (docs/adr/9407 decision 32).
fn z_cases() -> Value {
    serde_json::from_str(include_str!("../../../../fixtures/commands/v1/cad.layers.reproject.z.json")).expect("cases")
}

/// A shared case by the start of its name.
fn case(name: &str) -> Value {
    case_of(&cases(), name)
}

fn case_of(cases: &Value, name: &str) -> Value {
    cases["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .find(|c| c["name"].as_str().is_some_and(|n| n.starts_with(name)))
        .cloned()
        .expect(name)
}

/// The cases' drawing (a version 1 document, given its objects' ids as any opened file is).
fn opened() -> App {
    opened_from(&cases())
}

fn opened_from(cases: &Value) -> App {
    let v1: kentos_commands::DocumentSnapshotV1 = serde_json::from_value(cases["setup"].clone()).expect("reads");
    let snapshot = kentos_commands::migrate_v1(v1).expect("migrates");
    let (mut app, _) = App::boot(None);
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

/// A case's expected JSON with the drawing's own ids and revision for `$uidOf:N` and `$current`.
fn resolved(app: &App, v: &Value) -> Value {
    let doc = &app.document.as_ref().expect("a drawing").model;
    match v {
        Value::String(s) if s.starts_with("$uidOf:") => {
            let slot: u32 = s["$uidOf:".len()..].parse().expect("a slot");
            Value::from(doc.uid(Slot(slot)).expect("an id").to_string())
        }
        Value::String(s) if s == "$current" => Value::from(doc.revision().to_string()),
        Value::Array(a) => Value::Array(a.iter().map(|x| resolved(app, x)).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), resolved(app, x))).collect()),
        other => other.clone(),
    }
}

/// The same JSON, numbers within a millimetre (the case's `within`), `$any` taking anything.
fn close(got: &Value, want: &Value, at: &str) {
    match (got, want) {
        (_, Value::String(s)) if s == "$any" => {}
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().expect("a number"), b.as_f64().expect("a number"));
            assert!((a - b).abs() <= 1e-3, "{at}: {a} ≠ {b}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{at}: length");
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                close(x, y, &format!("{at}[{i}]"));
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
            keys.sort();
            keys.dedup();
            for k in keys {
                close(a.get(k).unwrap_or(&Value::Null), b.get(k).unwrap_or(&Value::Null), &format!("{at}.{k}"));
            }
        }
        _ => assert_eq!(got, want, "{at}"),
    }
}

fn plan(app: &App) -> (Value, Value) {
    let (out, warnings) = app
        .gis
        .reproject
        .plan
        .clone()
        .expect("a plan")
        .expect("not refused");
    (
        serde_json::to_value(out).expect("json"),
        serde_json::to_value(warnings).expect("json"),
    )
}

fn point(app: &App, slot: u32) -> kentos_commands::Entity {
    app.document.as_ref().expect("a drawing").model.get(Slot(slot)).cloned().expect("the object")
}

#[test]
fn the_preview_is_the_shared_case_s_plan_and_uygula_writes_it() {
    let mut app = opened();
    let revision = app.document.as_ref().map(|d| d.model.revision());
    let before = (point(&app, 15), point(&app, 16));
    let _ = app.update(Message::Gis(gis::Event::LayerCrs(L::Reproject(
        "uzak".into(),
        Some(2322),
    ))));
    assert_eq!(app.dialog, Some(Dialog::Gis(gis::GisDialogKind::Reproject)));
    let c = case("önizleme: kullanım alanlarının dışındaki nokta");
    let want = resolved(&app, &c["steps"][0]["result"]);
    let (out, warnings) = plan(&app);
    close(&out, &want["output"], "plan");
    close(&warnings, &want["warnings"], "warnings");
    // The point far north is listed first, with its three notes; nothing is written yet.
    assert_eq!(out["shifts"][0]["notes"].as_array().map(Vec::len), Some(3));
    assert_eq!(app.document.as_ref().map(|d| d.model.revision()), revision);
    assert_eq!((point(&app, 15), point(&app, 16)), before);
    // Uygula writes the case's move.
    let _ = app.update(Message::Gis(gis::Event::Reproject(R::Apply)));
    assert_eq!(app.dialog, None);
    let moved = resolved(&app, &c["steps"][1]["expect"]["entities"]);
    for slot in [15, 16] {
        close(
            &serde_json::to_value(point(&app, slot)).expect("json"),
            &moved[slot.to_string()],
            &format!("object {slot}"),
        );
    }
    assert!(crate::files_testing::last_said(&app).contains("2 nesnesi"), "{}", crate::files_testing::last_said(&app));
    // One undo step takes it back.
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!((point(&app, 15), point(&app, 16)), before);
}

/// The window's refusal: its code and words.
fn refused(app: &App) -> crate::reproject_window::Refused {
    app.gis.reproject.plan.clone().expect("a plan").expect_err("refused")
}

#[test]
fn vazgec_writes_nothing_and_the_old_sheet_s_preview_is_the_case_s() {
    let mut app = opened();
    let revision = app.document.as_ref().map(|d| d.model.revision());
    let _ = app.update(Message::Gis(gis::Event::LayerCrs(L::Reproject(
        "eski".into(),
        Some(2322),
    ))));
    // The old sheet's point has a Z and ED50's datum shifts: the window asks as the command does, Uygula waits.
    let asked = &case("ED50 / TM36'da sanılan eski pafta")["steps"][0]["result"]["error"];
    let r = refused(&app);
    assert_eq!((Value::from(r.code.clone()), Value::from(r.message.clone())), (asked["code"].clone(), asked["message"].clone()));
    assert!(app.dialog_control(Control::Pick(crate::exchange::zs::ZS, crate::exchange::zs::DROP)).is_ok());
    // Z'ler › Bırakılsın: the case's plan, the point without its Z.
    let _ = app.update(Message::Gis(gis::Event::Reproject(R::Z(kentos_commands::ZMove::Drop))));
    let want = resolved(&app, &case("plan hiçbir şey yazmaz")["steps"][0]["result"]);
    let (out, warnings) = plan(&app);
    close(&out, &want["output"], "plan");
    close(&warnings, &want["warnings"], "warnings");
    let _ = app.update(Message::Gis(gis::Event::Reproject(R::Close)));
    assert_eq!(app.dialog, None);
    assert_eq!(app.document.as_ref().map(|d| d.model.revision()), revision);
}

/// The project's heights said: Nesnelerin kotları › Projeninkiyle aynı, picked through the trace's control, plans the
/// case's move (the Zs as they are) and Uygula writes its objects.
#[test]
fn the_objects_heights_as_the_project_s_keep_their_zs() {
    let cases = z_cases();
    let mut app = opened_from(&cases);
    let _ = app.update(Message::Gis(gis::Event::LayerCrs(L::Reproject(
        "eski".into(),
        Some(2322),
    ))));
    let asked = &case_of(&cases, "ED50'den, nesnelerin kotları söylenmemiş")["steps"][0]["result"]["error"];
    assert_eq!(Value::from(refused(&app).message), asked["message"]);
    let pick = app
        .dialog_control(Control::Pick(crate::exchange::zs::HEIGHTS, "Projeninkiyle aynı"))
        .expect("the choice")
        .expect("a message");
    let _ = app.update(pick);
    let c = case_of(&cases, "nesnelerin kotları projeninkiyle aynı");
    let want = resolved(&app, &c["steps"][0]["result"]);
    let (out, warnings) = plan(&app);
    close(&out, &want["output"], "plan");
    close(&warnings, &want["warnings"], "warnings");
    let _ = app.update(Message::Gis(gis::Event::Reproject(R::Apply)));
    assert_eq!(app.dialog, None);
    let moved = resolved(&app, &c["steps"][0]["expect"]["entities"]);
    for slot in [2, 3] {
        close(&serde_json::to_value(point(&app, slot)).expect("json"), &moved[slot.to_string()], &format!("object {slot}"));
    }
}

/// The shared cases' synthetic geoid, as a device's library gives it.
fn geoid_registered() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/geoid/v1/tg.gtx");
    let bytes = std::fs::read(path).expect("the geoid");
    let model = kentos_native_application::crs_models::read(&bytes).expect("reads");
    kentos_geometry_core::crs::geoid::register(&kentos_native_application::crs_models::sha256(&bytes), model.grid);
}

/// The old sheet's Zs said ellipsoidal and turned (Çevrilsin): the window plans them through the project's geoid.
fn turned_through_the_geoid(cases: &Value) -> App {
    geoid_registered();
    let mut app = opened_from(cases);
    let _ = app.update(Message::Gis(gis::Event::LayerCrs(L::Reproject("eski".into(), Some(2322)))));
    let pick = app
        .dialog_control(Control::Pick(crate::exchange::zs::HEIGHTS, "Elipsoit yüksekliği"))
        .expect("the choice")
        .expect("a message");
    let _ = app.update(pick);
    let _ = app.update(Message::Gis(gis::Event::Reproject(R::Z(kentos_commands::ZMove::Geoid))));
    app
}

/// Zs turned through the geoid: the preview is the case's plan, its chain's verdict that of the way the heights go
/// too, naming the geoid's grid (plan/geometri.md GM-52), which the window says.
#[test]
fn zs_turned_through_the_geoid_name_its_grid() {
    let cases = z_cases();
    let app = turned_through_the_geoid(&cases);
    let c = case_of(&cases, "elipsoit yüksekliği, z: geoid");
    let want = resolved(&app, &c["steps"][0]["result"]);
    let (out, warnings) = plan(&app);
    close(&out, &want["output"], "plan");
    close(&warnings, &want["warnings"], "warnings");
    assert_eq!(out["grids"][0]["name"], "TG-20 (sentetik)");
    assert!(out["reasons"].as_array().expect("reasons").contains(&Value::from("height_accuracy_unknown")));
}

#[test]
fn a_refused_layer_says_each_reason_and_selects_its_objects() {
    let mut app = opened();
    let _ = app.update(Message::Gis(gis::Event::LayerCrs(L::Reproject(
        "yazilar".into(),
        Some(4326),
    ))));
    let want = resolved(
        &app,
        &case("ret: nedenler karışıkken")["steps"][0]["result"]["error"],
    );
    let refused = app
        .gis
        .reproject
        .plan
        .clone()
        .expect("a plan")
        .expect_err("refused");
    assert_eq!(Value::from(refused.message.clone()), want["message"]);
    assert_eq!(
        serde_json::to_value(&refused.uids).expect("json"),
        want["uids"]
    );
    // Uygula waits; Nesneleri seç selects the three objects and closes the window.
    let _ = app.update(Message::Gis(gis::Event::Reproject(R::Apply)));
    let _ = app.update(Message::Gis(gis::Event::Reproject(R::Select)));
    assert_eq!(app.dialog, None);
    let mut picked: Vec<u32> = app.selection.ids().iter().map(|s| s.0).collect();
    picked.sort_unstable();
    assert_eq!(picked, vec![17, 18, 19]);
}

/// The preview of the far point's layer (its notes), of the old sheet's (a plain move) and the refused layer's, light
/// and wide, dark and narrow; `.run/gui-evidence/yeniden-izdusur-2500/`:
///
/// ```text
/// cargo test -p kentos-desktop --lib reproject_window_tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence/yeniden-izdusur-2500");
    std::fs::create_dir_all(&out).expect("a folder");
    for (layer, from, stem) in [
        ("uzak", 2322, "1-notlu"),
        ("eski", 2322, "2-eski-pafta"),
        ("yazilar", 4326, "3-ret"),
        ("eski", 2322, "4-z-birakilsin"),
        ("eski", 2322, "5-z-geoitle"),
    ] {
        for (theme, size, name) in
            [("light", Size::new(1440.0, 900.0), "acik-genis"), ("dark", Size::new(1100.0, 760.0), "koyu-dar")]
        {
            // The Zs turned through the geoid (5): the cases of objects with Zs.
            let mut app = if stem.starts_with('5') { turned_through_the_geoid(&z_cases()) } else { opened() };
            let _ = app.settings.choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            let _ = app.update(Message::WindowResized(size));
            let _ = app.update(Message::Run("view.zoomExtents"));
            if !stem.starts_with('5') {
                let _ = app.update(Message::Gis(gis::Event::LayerCrs(L::Reproject(layer.into(), Some(from)))));
            }
            // The old sheet's Zs asked about (2), and answered Bırakılsın (4).
            if stem.starts_with('4') {
                let _ = app.update(Message::Gis(gis::Event::Reproject(R::Z(kentos_commands::ZMove::Drop))));
            }
            let mut snapshot = Snapshot::new(size).expect("a renderer");
            let mut update = |app: &mut App, m: Message| {
                let _ = app.update(m);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("{stem}-{name}.png"));
            snapshot.render(app.view(), &app.theme()).save(&file).expect("writes");
            println!("{}", file.display());
        }
    }
}
