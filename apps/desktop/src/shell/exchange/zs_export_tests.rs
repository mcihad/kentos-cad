//! The Zs of an export into WGS 84 on the desktop (docs/adr/9407 decision 33), driven as a usage trace drives the
//! windows (by the words they show, plan/bakim.md BK-102) on the drawing of `cad.layers.export`'s WGS 84 cases (TUREF / TM36, Antalya heights through the synthetic TG geoid; its
//! data layer left out, its source being the cases' own): GeoJSON dışa aktar and Farklı kaydet ask what the command
//! asks and write nothing before the answer; Z'ler › Bırakılsın writes the positions without Zs and Çevrilsin turns them
//! through the geoid, each as the case writes them. KML asks the same, refuses Çevrilsin (no geoid model turns heights
//! into EGM96) and writes without Zs on Bırakılsın; GPX writes the project's heights unasked. And their pictures.

use std::path::{Path, PathBuf};

use kentos_commands::ZMove;
use serde_json::Value;

use super::tests::{run, said};
use super::zs_tests::{case, cases, close, opened_setup, question, root};
use super::{Window, geojson_export, wgs84_export, zs};
use crate::app::{App, Message, Picker};
use crate::layer_export::Event as Export;
use crate::traces::Control;

const COMMAND: &str = "cad.layers.export.wgs84";
/// The cases' question: the layer of two points with Zs written as GeoJSON, then as KML.
const ASKED: &str = "GeoJSON, proje Antalya kotunda";
const KML_ASKED: &str = "KML, proje Antalya kotunda";

/// The TG geoid of the cases registered by its SHA-256, as the project's heights name it.
fn geoid() {
    let bytes = std::fs::read(root().join("fixtures/geoid/v1/tg.gtx")).expect("the geoid");
    let model = kentos_native_application::crs_models::read(&bytes).expect("reads");
    kentos_geometry_core::crs::geoid::register(
        &kentos_native_application::crs_models::sha256(&bytes),
        model.grid,
    );
}

/// The cases' drawing without its data layer.
fn drawing(all: &Value) -> App {
    let mut setup = all["setup"].clone();
    setup["layers"]
        .as_array_mut()
        .expect("layers")
        .retain(|l| l["id"] != "serbest");
    opened_setup(&setup)
}

/// The command's question as a window says it: the objects counted in its words, the answer by Z'ler's choices.
fn as_the_window(words: &str) -> String {
    let said = zs::words(&words.replacen("Katmanın 2 nesnesi Z'li", "2 nesnenin Z'si var", 1));
    assert!(
        !said.contains("zMove"),
        "the answer named by the window: {said}"
    );
    said
}

/// Each feature's coordinates by its `ad`, in order of it.
fn positions(geojson: &Value) -> Vec<(String, Value)> {
    let mut out: Vec<(String, Value)> = geojson["features"]
        .as_array()
        .expect("features")
        .iter()
        .map(|f| {
            (
                f["properties"]["ad"].as_str().expect("ad").to_owned(),
                f["geometry"]["coordinates"].clone(),
            )
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// The file written as the case's file reads back: each point's longitude, latitude and Z (or none) within its
/// `within`.
fn as_the_case(path: &Path, case: &Value) {
    let read = case["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .find(|s| s["op"] == "readFile")
        .expect("the case reads its file back");
    let text = std::fs::read_to_string(path).expect("written");
    let got = positions(&serde_json::from_str(&text).expect("GeoJSON"));
    let want = positions(&read["returns"]);
    assert_eq!(
        got.iter().map(|p| &p.0).collect::<Vec<_>>(),
        want.iter().map(|p| &p.0).collect::<Vec<_>>()
    );
    let within = read["within"].as_f64().expect("within");
    for ((ad, g), (_, w)) in got.iter().zip(&want) {
        close(g, w, within, &format!("{}: {ad}", case["name"]));
    }
}

fn geojson_window(app: &App) -> &geojson_export::State {
    match &app.exchange {
        Some(Window::GeoJsonExport(s)) => s,
        other => panic!("the GeoJSON window, not {other:?}"),
    }
}

fn wgs84_window(app: &App) -> &wgs84_export::State {
    match &app.exchange {
        Some(Window::Wgs84Export(s)) => s,
        other => panic!("the KML or GPX window, not {other:?}"),
    }
}

/// A control of the open window used as a usage trace uses it (traces/answers.rs): the message it sends is sent and
/// what it starts run; one that sends nothing changes nothing; one the window does not answer fails the test.
fn by_trace(app: &mut App, control: Control<'_>) {
    let sent = app
        .dialog_control(control)
        .unwrap_or_else(|why| panic!("{control}: {why}"));
    if let Some(m) = sent {
        let task = app.update(m);
        crate::files_testing::drive(app, task);
    }
}

/// The scope Tümü, the two other layers' boxes off: Kotlu alone.
fn kotlu_alone(app: &mut App) {
    by_trace(app, Control::Pick("Yazılacak nesneler", "Tümü"));
    for other in ["karma", "duz"] {
        let words = app.layer_path(other);
        by_trace(app, Control::Check(&words, false));
    }
}

/// GeoJSON dışa aktar on Kotlu alone, moved into WGS 84.
fn geojson_opened(app: &mut App) {
    run(app, "file.export.geojson");
    assert_eq!(app.dialog_title().as_deref(), Some("GeoJSON dışa aktar"));
    kotlu_alone(app);
    by_trace(
        app,
        Control::Pick("Koordinatlar", "GeoJSON (RFC 7946, WGS 84)"),
    );
    assert!(geojson_window(app).wgs84_chosen());
}

/// KML/KMZ or GPX dışa aktar on Kotlu alone.
fn wgs84_opened(app: &mut App, command: &'static str) {
    run(app, command);
    kotlu_alone(app);
}

const RUN: Control<'static> = Control::Press("Dışa aktar…");
const DROP: Control<'static> = Control::Pick(zs::ZS, zs::DROP);
const TURN: Control<'static> = Control::Pick(zs::ZS, zs::TURN);

/// GeoJSON dışa aktar: Dışa aktar asks as the command does and writes nothing; Bırakılsın writes the positions
/// without Zs and says so, Çevrilsin turns the Zs through the geoid: each file as the case's.
#[test]
fn geojson_asks_and_each_answer_writes_as_the_case() {
    geoid();
    let all = cases(COMMAND);
    let path = crate::files_testing::scratch("zs-disa-geojson").join("kotlu.geojson");
    let mut app = drawing(&all);
    app.picker = Picker::File(path.clone());
    geojson_opened(&mut app);
    assert!(
        app.dialog_control(DROP).is_err(),
        "Z'ler is not there before it is asked"
    );
    by_trace(&mut app, RUN);
    let (code, words) = question(&case(&all, ASKED));
    assert_eq!(code, "vertical_datum");
    let s = geojson_window(&app);
    assert_eq!(s.status(), Some(&(true, as_the_window(&words))));
    assert!(s.asks_z, "Z'ler offered");
    assert!(!path.exists(), "nothing written before the answer");

    by_trace(&mut app, DROP);
    assert_eq!(geojson_window(&app).status(), None);
    by_trace(&mut app, RUN);
    assert!(app.exchange.is_none(), "{:?}", app.exchange);
    assert!(
        said(
            &app,
            "2 nesnenin Z'leri bırakılır (Z'ler › Bırakılsın); nesneler Z'siz yazılır."
        ),
        "{}",
        crate::files_testing::last_said(&app)
    );
    as_the_case(&path, &case(&all, "GeoJSON, zMove: drop"));

    geojson_opened(&mut app);
    by_trace(&mut app, RUN);
    assert!(geojson_window(&app).asks_z, "asked again");
    by_trace(&mut app, TURN);
    by_trace(&mut app, RUN);
    assert!(app.exchange.is_none(), "{:?}", app.exchange);
    as_the_case(&path, &case(&all, "GeoJSON, zMove: geoid"));
}

/// KML/KMZ dışa aktar: asked as the command asks; Çevrilsin refused as the command refuses it (KML's heights are
/// EGM96's, which no geoid model turns into); Bırakılsın writes the placemarks without altitudes.
#[test]
fn kml_asks_refuses_cevrilsin_and_birakilsin_writes_without_zs() {
    geoid();
    let all = cases(COMMAND);
    let c = case(&all, KML_ASKED);
    let error = |i: usize| -> String {
        c["steps"][i]["result"]["error"]["message"]
            .as_str()
            .expect("the step's words")
            .to_owned()
    };
    let path = crate::files_testing::scratch("zs-disa-kml").join("kotlu.kml");
    let mut app = drawing(&all);
    app.picker = Picker::File(path.clone());
    wgs84_opened(&mut app, "file.export.kml");
    assert_eq!(app.dialog_title().as_deref(), Some("KML/KMZ dışa aktar"));
    by_trace(&mut app, Control::Pick("Dosya", "KML"));
    by_trace(&mut app, RUN);
    let s = wgs84_window(&app);
    assert_eq!(s.status(), Some(&(true, as_the_window(&error(0)))));
    assert!(s.asks_z, "Z'ler offered");

    by_trace(&mut app, TURN);
    by_trace(&mut app, RUN);
    assert_eq!(
        wgs84_window(&app).status(),
        Some(&(true, as_the_window(&error(1))))
    );
    assert!(!path.exists(), "nothing written before an answer it takes");

    by_trace(&mut app, DROP);
    by_trace(&mut app, RUN);
    assert!(app.exchange.is_none(), "{:?}", app.exchange);
    let bytes = std::fs::read(&path).expect("written");
    let text = String::from_utf8(bytes.clone()).expect("UTF-8");
    assert!(!text.contains("altitudeMode"), "{text}");
    let back = kentos_formats::kml::read(&bytes, 0).expect("reads back");
    assert_eq!(back.entities.len(), 2);
    for e in &back.entities {
        match e {
            kentos_commands::Entity::Point(p) => assert_eq!(p.z, None, "{p:?}"),
            other => panic!("a point, not {other:?}"),
        }
    }
}

/// GPX dışa aktar: GPX's elevation names no vertical datum, so the project's heights (metres) are written unasked.
#[test]
fn gpx_writes_the_project_s_heights_unasked() {
    let all = cases(COMMAND);
    let path = crate::files_testing::scratch("zs-disa-gpx").join("kotlu.gpx");
    let mut app = drawing(&all);
    app.picker = Picker::File(path.clone());
    wgs84_opened(&mut app, "file.export.gpx");
    assert_eq!(app.dialog_title().as_deref(), Some("GPX dışa aktar"));
    by_trace(&mut app, Control::Pick("Çizgiler", "İz (trk)"));
    assert!(
        app.dialog_control(DROP).is_err(),
        "GPX asks nothing about the Zs"
    );
    by_trace(&mut app, RUN);
    assert!(app.exchange.is_none(), "{:?}", app.exchange);
    let read = kentos_formats::gnss::gpx::read(&std::fs::read(&path).expect("written"));
    let mut heights: Vec<Option<f64>> = read.points.iter().map(|p| p.height).collect();
    heights.sort_by(|a, b| a.unwrap_or(f64::NAN).total_cmp(&b.unwrap_or(f64::NAN)));
    assert_eq!(heights, [Some(1043.25), Some(1043.5)]);
}

/// The export of Farklı kaydet, written here on the test's thread as the window writes it off its own.
fn exported(app: &App) -> crate::layer_export::Exported {
    let input = app.export_input(app.gis.layer_export.as_ref().expect("the window"));
    let doc = app
        .document
        .as_ref()
        .expect("a drawing")
        .model
        .reading_copy();
    kentos_native_application::layer_export::written(&doc, &input, &|| false, &|_| {})
}

/// Farklı kaydet… as GeoJSON: the command's question said in the window's foot and Z'ler offered under Z boyutu;
/// Bırakılsın sent as `zMove` and the file written as the case's. Another format does not send it.
#[test]
fn farkli_kaydet_asks_offers_zler_and_birakilsin_writes_as_the_case() {
    let all = cases(COMMAND);
    let path = crate::files_testing::scratch("zs-farkli-kaydet").join("kotlu.geojson");
    let mut app = drawing(&all);
    let _ = app.layer_export_event(Export::Open("kotlu".into(), false));
    let title = app.dialog_title().expect("the window's title");
    assert!(title.starts_with("Farklı kaydet — "), "{title}");
    by_trace(&mut app, Control::Pick("Biçim", "GeoJSON"));
    let file = path.display().to_string();
    by_trace(&mut app, Control::Fill("Dosya", &file));
    assert!(app.dialog_control(DROP).is_err(), "not asked yet");
    let answer = exported(&app);
    let error = answer.clone().expect_err("asked");
    let (code, words) = question(&case(&all, ASKED));
    assert_eq!(
        (error.code.as_str(), error.message.as_str()),
        (code.as_str(), words.as_str())
    );
    let _ = app.layer_export_event(Export::Done(0, Box::new(answer)));
    let w = app.gis.layer_export.as_ref().expect("the window stays");
    assert_eq!(w.said(), Some(zs::words(&words).as_str()));
    assert!(w.zs_offered(), "Z'ler offered");
    assert!(!path.exists(), "nothing written");

    by_trace(&mut app, DROP);
    let w = app.gis.layer_export.as_ref().expect("the window");
    assert_eq!(w.said(), None);
    assert_eq!(app.export_input(w).z_move, Some(ZMove::Drop));
    let (out, warnings, _) = exported(&app).expect("written");
    assert_eq!(out.written, 2);
    assert!(
        warnings.iter().any(|w| w.code == "z_dropped"),
        "{warnings:?}"
    );
    as_the_case(&path, &case(&all, "GeoJSON, zMove: drop"));

    by_trace(&mut app, Control::Pick("Biçim", "Shapefile"));
    let w = app.gis.layer_export.as_ref().expect("the window");
    assert!(!w.zs_offered(), "only into WGS 84");
    assert!(
        app.dialog_control(DROP).is_err(),
        "Z'ler is not there for a Shapefile"
    );
    assert_eq!(app.export_input(w).z_move, None);
}

/// The windows asking and answered, light and wide, dark and narrow; `.run/gui-evidence/gm-32-disa/`:
///
/// ```text
/// cargo test -p kentos-desktop --lib exchange::zs_export_tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;
    geoid();
    let all = cases(COMMAND);
    let out = root().join(".run/gui-evidence/gm-32-disa");
    std::fs::create_dir_all(&out).expect("a folder");
    let file =
        |name: &str| -> PathBuf { crate::files_testing::scratch("zs-disa-resim").join(name) };
    for (theme, size, name) in [
        ("light", Size::new(1440.0, 900.0), "acik-genis"),
        ("dark", Size::new(1100.0, 760.0), "koyu-dar"),
    ] {
        let fresh = || {
            let mut app = drawing(&all);
            let _ = app
                .settings
                .choose(&[("appearance.theme", Value::from(theme))]);
            app.apply_settings();
            let _ = app.update(Message::WindowResized(size));
            app
        };
        let picture = |app: &mut App, stem: &str| {
            let mut snapshot = Snapshot::new(size).expect("a renderer");
            let mut update = |app: &mut App, m: Message| {
                let _ = app.update(m);
            };
            snapshot.settle(app, App::view, &mut update);
            let to = out.join(format!("{stem}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&to)
                .expect("writes");
            println!("{}", to.display());
        };

        let mut app = fresh();
        app.picker = Picker::File(file("kotlu.geojson"));
        geojson_opened(&mut app);
        by_trace(&mut app, RUN);
        picture(&mut app, "1-geojson-soru");
        by_trace(&mut app, DROP);
        picture(&mut app, "2-geojson-birakilsin");

        let mut app = fresh();
        app.picker = Picker::File(file("kotlu.kml"));
        wgs84_opened(&mut app, "file.export.kml");
        by_trace(&mut app, RUN);
        by_trace(&mut app, TURN);
        by_trace(&mut app, RUN);
        picture(&mut app, "3-kml-cevrilsin-reddedilir");

        let mut app = fresh();
        wgs84_opened(&mut app, "file.export.gpx");
        picture(&mut app, "4-gpx-kotlar");

        let mut app = fresh();
        let _ = app.layer_export_event(Export::Open("kotlu".into(), false));
        by_trace(&mut app, Control::Pick("Biçim", "GeoJSON"));
        let path = file("farkli.geojson").display().to_string();
        by_trace(&mut app, Control::Fill("Dosya", &path));
        let answer = exported(&app);
        let _ = app.layer_export_event(Export::Done(0, Box::new(answer)));
        picture(&mut app, "5-farkli-kaydet-soru");
    }
}
