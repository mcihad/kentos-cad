//! The import windows' Zs (docs/adr/9407 decision 32) driven as the user drives them, on the drawings of the shared
//! cases of `file.import.geojson`, `.csv` and `.dxf`: a file with Zs in ED50 / TM36 moved into the TUREF / TM36
//! project asks what the command asks, the window offering Nesnelerin kotları and Z'ler; each answer then takes in
//! what the case takes (Z'ler › Bırakılsın the objects without their Zs, Nesnelerin kotları › Projeninkiyle aynı with
//! them, Elipsoit yüksekliği and Çevrilsin turned through the geoid). A file whose datum stays takes its Zs as they
//! are. And their pictures.

use std::path::PathBuf;

use kentos_commands::ZMove;
use kentos_domain::Slot;
use serde_json::Value;

use super::tests::{count, run, send};
use super::{Event, Window, csv_exchange, drawing_import, gis_import, zs};
use crate::app::{App, Message, Picker};
use crate::traces::Control;

pub(super) fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A command's shared cases (`fixtures/commands/v1/<name>.json`).
pub(super) fn cases(command: &str) -> Value {
    let path = root().join(format!("fixtures/commands/v1/{command}.json"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("the cases")).expect("JSON")
}

/// A shared case by the start of its name.
pub(super) fn case(cases: &Value, name: &str) -> Value {
    cases["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .find(|c| c["name"].as_str().is_some_and(|n| n.starts_with(name)))
        .cloned()
        .unwrap_or_else(|| panic!("no case “{name}”"))
}

/// The drawing of a case: its own, else the file's.
fn opened(cases: &Value, case: &Value) -> App {
    opened_setup(case.get("setup").unwrap_or(&cases["setup"]))
}

/// A drawing of the cases opened in the program.
pub(super) fn opened_setup(setup: &Value) -> App {
    let v1: kentos_commands::DocumentSnapshotV1 =
        serde_json::from_value(setup.clone()).expect("reads");
    let snapshot = kentos_commands::migrate_v1(v1).expect("migrates");
    let (mut app, _) = App::boot(None);
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

/// The question a case's step asks: its code and words.
pub(super) fn question(case: &Value) -> (String, String) {
    let error = &case["steps"][0]["result"]["error"];
    let text = |k: &str| error[k].as_str().expect(k).to_owned();
    (text("code"), text("message"))
}

/// The command's words as the window says them, written out here: its inputs by the window's choices.
fn in_the_window(words: &str) -> String {
    let said = words
        .replace("fromHeights", "“Nesnelerin kotları”")
        .replace("(z: drop)", "(Z'ler › Bırakılsın)");
    assert_ne!(said, words, "the question names the inputs");
    said
}

/// A field as the cases name it.
fn field_of(object: &Value, name: &str) -> Value {
    object.get(name).cloned().unwrap_or(Value::Null)
}

/// The same JSON, numbers within `within`; an object's keys compared whole (a point without `z` has none).
pub(super) fn close(got: &Value, want: &Value, within: f64, at: &str) {
    match (got, want) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().expect("a number"), b.as_f64().expect("a number"));
            assert!((a - b).abs() <= within, "{at}: {a} ≠ {b}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{at}: length");
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                close(x, y, within, &format!("{at}[{i}]"));
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
            keys.sort();
            keys.dedup();
            for k in keys {
                close(
                    a.get(k).unwrap_or(&Value::Null),
                    b.get(k).unwrap_or(&Value::Null),
                    within,
                    &format!("{at}.{k}"),
                );
            }
        }
        _ => assert_eq!(got, want, "{at}"),
    }
}

/// The drawing's objects as the case's step expects them: each named field whole, within its `within`.
fn as_the_case(app: &App, case: &Value) {
    let step = &case["steps"][0];
    let within = step["within"].as_f64().unwrap_or(1e-9);
    let doc = &app.document.as_ref().expect("a drawing").model;
    let fields = step["expect"]["fields"].as_object().expect("the fields");
    assert!(!fields.is_empty());
    for (slot, want) in fields {
        let entity = doc
            .get(Slot(slot.parse().expect("a slot")))
            .expect("the object");
        let got = serde_json::to_value(entity).expect("JSON");
        for (k, v) in want.as_object().expect("fields") {
            close(
                &field_of(&got, k),
                v,
                within,
                &format!("{}: {slot}.{k}", case["name"]),
            );
        }
    }
}

fn gis_window(app: &App) -> &gis_import::State {
    match &app.exchange {
        Some(Window::GisImport(s)) => s,
        other => panic!("the GeoJSON window, not {other:?}"),
    }
}

fn gis(app: &mut App, e: gis_import::Event) {
    send(app, Event::GisImport(e));
}

/// The ED50 file of the GeoJSON cases opened in a case's drawing, its move asked.
fn geojson_moved(name: &str) -> (App, Value) {
    let all = cases("file.import.geojson");
    let c = case(&all, name);
    let mut app = opened(&all, &c);
    app.picker = Picker::File(root().join("fixtures/gis-import/v1/kotlu-ed50.geojson"));
    run(&mut app, "file.import.geojson");
    assert_eq!(
        gis_window(&app).crs.srid,
        Some(2322),
        "the file's crs member"
    );
    gis(&mut app, gis_import::Event::Convert(true));
    (app, c)
}

/// The project's heights unsaid: the window asks as the command does, İçe aktar waits; Z'ler › Bırakılsın moves the
/// objects without their Zs, and İçe aktar takes them in as the case does.
#[test]
fn a_geojson_with_zs_asks_and_birakilsin_takes_them_in_without_their_zs() {
    let all = cases("file.import.geojson");
    let (mut app, _) = geojson_moved("kotlu-ed50.geojson, Z'ler bırakılır");
    let asked = case(&all, "kotlu-ed50.geojson (ED50 / TM36)");
    let s = gis_window(&app);
    assert_eq!(s.refused.as_ref(), Some(&question(&asked)));
    assert!(s.z_asked, "Nesnelerin kotları and Z'ler offered");
    let before = count(&app);
    gis(&mut app, gis_import::Event::Run);
    assert_eq!(count(&app), before, "nothing before the answer");
    gis(&mut app, gis_import::Event::Z(ZMove::Drop));
    let s = gis_window(&app);
    assert_eq!(s.refused, None);
    let (_, moved) = s.moved.as_ref().expect("moved");
    assert_eq!(
        moved.zs.map(|z| (z.how, z.objects)),
        Some((kentos_commands::ZWay::Dropped, 3))
    );
    gis(&mut app, gis_import::Event::Run);
    assert!(app.exchange.is_none(), "{:?}", app.exchange);
    as_the_case(&app, &case(&all, "kotlu-ed50.geojson, Z'ler bırakılır"));
}

/// The project's heights said: Nesnelerin kotları › Projeninkiyle aynı keeps the Zs (one vertical system), as the case
/// whose objects' heights are the project's.
#[test]
fn the_objects_heights_as_the_project_s_keep_their_zs() {
    let (mut app, c) = geojson_moved("kotlu-ed50.geojson, nesnelerin kotları projeninkiyle aynı");
    assert_eq!(
        gis_window(&app)
            .refused
            .as_ref()
            .map(|(code, _)| code.as_str()),
        Some("vertical_datum")
    );
    let at = zs::heights_at(app.project_heights().as_ref(), "Projeninkiyle aynı").expect("offered");
    gis(&mut app, gis_import::Event::Heights(at));
    let (_, moved) = gis_window(&app).moved.as_ref().expect("moved");
    assert_eq!(moved.zs.map(|z| z.how), Some(kentos_commands::ZWay::Kept));
    gis(&mut app, gis_import::Event::Run);
    assert!(app.exchange.is_none(), "{:?}", app.exchange);
    as_the_case(&app, &c);
}

/// Elipsoit yüksekliği and Çevrilsin: the Zs turned through the project's geoid (the shared cases' synthetic one), as
/// the case does.
#[test]
fn ellipsoidal_heights_turned_through_the_geoid_are_the_case_s() {
    let bytes = std::fs::read(root().join("fixtures/geoid/v1/tg.gtx")).expect("the geoid");
    let model = kentos_native_application::crs_models::read(&bytes).expect("reads");
    kentos_geometry_core::crs::geoid::register(
        &kentos_native_application::crs_models::sha256(&bytes),
        model.grid,
    );
    let (mut app, c) = geojson_moved("kotlu-ed50.geojson, elipsoit yüksekliği, z: geoid");
    let at =
        zs::heights_at(app.project_heights().as_ref(), "Elipsoit yüksekliği").expect("offered");
    gis(&mut app, gis_import::Event::Heights(at));
    // Still asked: the ellipsoidal heights' datum changes.
    assert_eq!(
        gis_window(&app)
            .refused
            .as_ref()
            .map(|(code, _)| code.as_str()),
        Some("vertical_datum")
    );
    gis(&mut app, gis_import::Event::Z(ZMove::Geoid));
    assert_eq!(gis_window(&app).refused, None);
    gis(&mut app, gis_import::Event::Run);
    assert!(app.exchange.is_none(), "{:?}", app.exchange);
    as_the_case(&app, &c);
}

fn csv_window(app: &App) -> &csv_exchange::ImportState {
    match &app.exchange {
        Some(Window::CsvImport(s)) => s,
        _ => panic!("the CSV window"),
    }
}

/// The CSV of the cases with a .prj beside it naming ED50 / TM36 (the command's `srid` of the case).
fn csv_with_prj() -> PathBuf {
    let dir = crate::files_testing::scratch("zs-csv");
    let path = dir.join("kotlu-ed50.csv");
    std::fs::copy(root().join("fixtures/csv/v1/kotlu-ed50.csv"), &path).expect("copied");
    std::fs::write(
        dir.join("kotlu-ed50.prj"),
        r#"PROJCS["ED50 / TM 36",AUTHORITY["EPSG","2322"]]"#,
    )
    .expect("written");
    path
}

/// CSV içe aktar: the move asked plans the command's question, Nesnelerin kotları and Z'ler offered; Bırakılsın
/// plans the drop with its warning and İçe aktar takes the rows in as the case does.
#[test]
fn a_csv_with_zs_asks_and_birakilsin_takes_its_rows_in_without_their_zs() {
    let all = cases("file.import.csv");
    let dropped = case(&all, "ED50 / TM36'daki satırlar Z'leri bırakılarak");
    let mut app = opened(&all, &dropped);
    app.picker = Picker::File(csv_with_prj());
    run(&mut app, "file.import.csv");
    assert!(!csv_window(&app).asks_z, "nothing moves yet");
    send(&mut app, Event::Csv(csv_exchange::Event::Reproject));
    let s = csv_window(&app);
    let (_, words) = question(&case(&all, "ED50 / TM36'daki Z'li satırlar"));
    assert_eq!(s.plan.as_ref().expect_err("asked"), &in_the_window(&words));
    assert!(s.asks_z);
    send(
        &mut app,
        Event::Csv(csv_exchange::Event::ZAnswer(ZMove::Drop)),
    );
    let s = csv_window(&app);
    let (out, warnings) = s.plan.as_ref().expect("planned");
    assert_eq!(
        out.tables[0].z.map(|z| (z.how, z.objects)),
        Some((kentos_commands::ZWay::Dropped, 2))
    );
    assert!(
        warnings.iter().any(|w| w.code == "z_dropped"),
        "{warnings:?}"
    );
    send(&mut app, Event::Csv(csv_exchange::Event::Run));
    assert!(app.exchange.is_none());
    as_the_case(&app, &dropped);
}

fn drawing_window(app: &App) -> &drawing_import::State {
    match &app.exchange {
        Some(Window::DrawingImport(s)) => s,
        _ => panic!("the DXF window"),
    }
}

/// The DXF of the cases in a case's drawing, its system chosen and the move asked.
fn dxf_moved(name: &str, srid: u32) -> (App, Value) {
    let all = cases("file.import.dxf");
    let c = case(&all, name);
    let mut app = opened(&all, &c);
    app.picker = Picker::File(root().join("fixtures/formats/v1/dxf-import/z.dxf"));
    run(&mut app, "file.import.dxf");
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::Crs(srid)),
    );
    // The window offers the move once the file is read: its extent says where the move goes.
    let convert = app
        .dialog_control(Control::Check("Projenin sistemine çevir", true))
        .expect("Projenin sistemine çevir offered")
        .expect("a message");
    let task = app.update(convert);
    crate::files_testing::drive(&mut app, task);
    (app, c)
}

/// DXF içe aktar: İçe aktar asks as the command does and writes nothing; Z'ler › Bırakılsın, picked through the
/// trace's control, then takes the objects in without their Zs as the case does.
#[test]
fn a_dxf_with_zs_asks_on_ice_aktar_and_birakilsin_takes_it_in() {
    let all = cases("file.import.dxf");
    let (mut app, c) = dxf_moved("Z'li DXF ED50 / TM36'dan, Z'ler bırakılır", 2322);
    let before = count(&app);
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(count(&app), before, "nothing written");
    let (_, words) = question(&case(&all, "Z'li DXF ED50 / TM36'dan TUREF'e"));
    assert_eq!(drawing_window(&app).asked, Some(in_the_window(&words)));
    let pick = app
        .dialog_control(Control::Pick(zs::ZS, zs::DROP))
        .expect("Z'ler offered")
        .expect("a message");
    let task = app.update(pick);
    crate::files_testing::drive(&mut app, task);
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert!(app.exchange.is_none(), "{:?}", app.exchange);
    as_the_case(&app, &c);
}

/// A DXF whose datum stays (TUREF / TM33 into TM36): nothing asked, the Zs as they are.
#[test]
fn a_dxf_whose_datum_stays_keeps_its_zs_unasked() {
    let (mut app, c) = dxf_moved("Z'li DXF TUREF / TM33'ten", 5255);
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert!(app.exchange.is_none(), "{:?}", app.exchange);
    as_the_case(&app, &c);
}

/// The GeoJSON window asking and answered, the CSV window asking and the DXF window asking, light and wide, dark and
/// narrow; `.run/gui-evidence/gm-32-alim/`:
///
/// ```text
/// cargo test -p kentos-desktop --lib exchange::zs_tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;
    let out = root().join(".run/gui-evidence/gm-32-alim");
    std::fs::create_dir_all(&out).expect("a folder");
    // The DXF window is the longest: its question and two choices under the move need a taller window, scrolled.
    for (theme, size, tall, name) in [
        (
            "light",
            Size::new(1440.0, 900.0),
            Size::new(1440.0, 1240.0),
            "acik-genis",
        ),
        (
            "dark",
            Size::new(1100.0, 760.0),
            Size::new(1100.0, 1240.0),
            "koyu-dar",
        ),
    ] {
        let looked = |mut app: App, size: Size| {
            let _ = app
                .settings
                .choose(&[("appearance.theme", Value::from(theme))]);
            app.apply_settings();
            let _ = app.update(Message::WindowResized(size));
            app
        };
        // `to_end`: the window's content scrolled to its end, the wheel over its middle.
        let pictured = |app: &mut App, stem: &str, size: Size, to_end: bool| {
            let mut snapshot = Snapshot::new(size).expect("a renderer");
            let mut update = |app: &mut App, m: Message| {
                let _ = app.update(m);
            };
            snapshot.settle(app, App::view, &mut update);
            if to_end {
                let middle = iced::Point::new(size.width / 2.0, size.height / 2.0);
                snapshot.input(
                    app,
                    App::view,
                    &mut update,
                    kentos_ui::snapshot::Input::Scroll(middle, -200.0),
                );
            }
            let file = out.join(format!("{stem}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes");
            println!("{}", file.display());
        };
        let picture = |app: &mut App, stem: &str, size: Size| pictured(app, stem, size, false);
        let (app, _) = geojson_moved("kotlu-ed50.geojson, Z'ler bırakılır");
        let mut app = looked(app, size);
        picture(&mut app, "1-geojson-soru", size);
        gis(&mut app, gis_import::Event::Z(ZMove::Drop));
        picture(&mut app, "2-geojson-birakilsin", size);

        let (app, _) = geojson_moved("kotlu-ed50.geojson, nesnelerin kotları projeninkiyle aynı");
        let mut app = looked(app, size);
        let at =
            zs::heights_at(app.project_heights().as_ref(), "Projeninkiyle aynı").expect("offered");
        gis(&mut app, gis_import::Event::Heights(at));
        picture(&mut app, "3-geojson-projeninkiyle-ayni", size);

        let all = cases("file.import.csv");
        let mut app = looked(
            opened(
                &all,
                &case(&all, "ED50 / TM36'daki satırlar Z'leri bırakılarak"),
            ),
            size,
        );
        app.picker = Picker::File(csv_with_prj());
        run(&mut app, "file.import.csv");
        send(&mut app, Event::Csv(csv_exchange::Event::Reproject));
        picture(&mut app, "4-csv-soru", size);

        let (app, _) = dxf_moved("Z'li DXF ED50 / TM36'dan, Z'ler bırakılır", 2322);
        let mut app = looked(app, tall);
        send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
        pictured(&mut app, "5-dxf-soru", tall, true);
    }
}
