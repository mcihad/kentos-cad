//! Kot ver (docs/adr/0142) through the real app: the ribbon's commands and
//! the prompt's chips reach the tool, what it says lands in the message log,
//! and what it writes is one named undo step. The tool's own mechanics are
//! `crates/native/interaction/tests/all/elevating.rs`. Test code only.

use iced::{Point, Rectangle, Size};
use kentos_commands::Entity;
use kentos_domain::Slot;
use kentos_interaction::Level;

use crate::app::{App, Message};
use crate::catalog::{Standing, catalog};
use crate::elevation_scenes::{
    BARE_SPOT, FOOTPATH, KERB, MEASURE, ROAD, SPOT, elevation_ground,
};
use crate::files_testing::{app_with_drawing as sample, last_said};
use crate::tools_scenes::{open, run, typed};
use crate::viewport::Event;

/// The sample opened on a drawing area of 1000 × 800 logical pixels.
fn app() -> App {
    let mut app = sample();
    let area = Rectangle::new(Point::ORIGIN, Size::new(1000.0, 800.0));
    let _ = app.update(Message::Viewport(Event::Resized(area)));
    app
}

fn chip(app: &mut App, key: &'static str) {
    let _ = app.update(Message::PromptOption(key));
}

fn prompt(app: &App) -> String {
    app.session.prompt().text()
}

/// The lines said since `mark` (a log length).
fn said(app: &App, mark: usize) -> Vec<String> {
    app.log.lines().skip(mark).map(|l| l.text.clone()).collect()
}

fn entity(app: &App, slot: Slot) -> &Entity {
    app.document
        .as_ref()
        .expect("open")
        .model
        .get(slot)
        .expect("the object")
}

fn line_z(app: &App, slot: Slot) -> (Option<f64>, Option<f64>) {
    match entity(app, slot) {
        Entity::Line(l) => (l.za, l.zb),
        other => panic!("{other:?}"),
    }
}

fn path_z(app: &App, slot: Slot) -> Option<Vec<Option<f64>>> {
    match entity(app, slot) {
        Entity::Polyline(p) | Entity::Polygon(p) => p.zs.clone(),
        other => panic!("{other:?}"),
    }
}

fn point_z(app: &App, slot: Slot) -> Option<f64> {
    match entity(app, slot) {
        Entity::Point(p) => p.z,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_ribbons_command_starts_kot_ver_and_the_log_names_it() {
    let mut app = app();
    assert_eq!(
        catalog().get("tool.setElevation").map(|c| c.standing),
        Some(Standing::Runs)
    );
    assert!(app.available("tool.setElevation"));
    run(&mut app, "tool.setElevation");
    assert_eq!(app.session.tool_id(), "setElevation");
    assert_eq!(app.log.last().map(|l| l.level), Some(Level::Command));
    assert_eq!(last_said(&app), "Kot ver");
    assert_eq!(
        prompt(&app),
        "Kot ver: kot verilecek nesneleri seçin [Artır (A) / Kotu kaldır (S) / Yol boyunca doldur (D)]"
    );
}

#[test]
fn its_names_in_the_command_line_start_it() {
    for name in ["KOTVER", "ktv", "SetElevation"] {
        let mut app = app();
        let _ = app.submit_line(name);
        assert_eq!(app.session.tool_id(), "setElevation", "{name}");
    }
}

#[test]
fn a_typed_number_gives_the_selection_its_elevation_in_one_named_undo_step() {
    let mut app = app();
    open(&mut app, elevation_ground());
    // The kerb, a survey point without an elevation, and the dimension, which takes none.
    app.selection.set([KERB, BARE_SPOT, MEASURE]);
    run(&mut app, "tool.setElevation");
    assert_eq!(
        prompt(&app),
        "Kot ver: kotu yazın (m) [Artır (A) / Kotu kaldır (S) / Yol boyunca doldur (D)]"
    );
    typed(&mut app, "100.5");
    let n = app.log.len();
    assert_eq!(
        said(&app, n - 2),
        [
            "Kot verildi: 2 nesne.",
            "1 nesne kot almaz (ölçü, yardımcı çizgi, ışın, raster, nokta bulutu, yapı öğesi ya da kayıt)."
        ]
    );
    assert_eq!(app.log.last().map(|l| l.level), Some(Level::Warn));
    assert_eq!(path_z(&app, KERB), Some(vec![Some(100.5); 4]));
    assert_eq!(point_z(&app, BARE_SPOT), Some(100.5));
    // Back at the first step with nothing selected.
    assert!(app.selection.is_empty());
    assert_eq!(
        prompt(&app),
        "Kot ver: kot verilecek nesneleri seçin [Artır (A) / Kotu kaldır (S) / Yol boyunca doldur (D)]"
    );
    // One undo step, by the tool's name.
    run(&mut app, "edit.undo");
    assert_eq!(last_said(&app), "Geri alındı: Kot ver");
    assert_eq!(
        path_z(&app, KERB),
        Some(vec![Some(98.5), Some(101.25), Some(104.0), Some(105.25)])
    );
    assert_eq!(point_z(&app, BARE_SPOT), None);
}

#[test]
fn the_chips_are_options_of_the_prompt_artir_a_toggle_and_sifirla_at_once() {
    let mut app = app();
    open(&mut app, elevation_ground());
    app.selection.set([ROAD, SPOT]);
    run(&mut app, "tool.setElevation");
    chip(&mut app, "A");
    assert_eq!(
        prompt(&app),
        "Kot ver: eklenecek farkı yazın (m) [Artır (A): açık / Kotu kaldır (S) / Yol boyunca doldur (D)]"
    );
    typed(&mut app, "-1.5");
    assert_eq!(last_said(&app), "Kotlar −1.500 m değişti: 2 nesne.");
    assert_eq!(line_z(&app, ROAD), (Some(98.5), Some(107.5)));
    assert_eq!(point_z(&app, SPOT), Some(99.8));
    // Back at picking with nothing selected; Sıfırla with objects picked writes at once.
    assert!(app.selection.is_empty());
    app.selection.set([ROAD, SPOT]);
    chip(&mut app, "S");
    assert_eq!(last_said(&app), "Kot kaldırıldı (kot yok, 0 değil): 2 nesne.");
    assert_eq!(line_z(&app, ROAD), (None, None));
    assert_eq!(point_z(&app, SPOT), None);
}

/// The app with the elevation ground open.
fn app_after_picking() -> App {
    let mut app = app();
    open(&mut app, elevation_ground());
    app
}

/// The ribbon's methods each start the tool the way they say: Artır on, Sıfırla at once.
#[test]
fn the_ribbons_methods_start_it_the_way_they_say() {
    let mut app = app_after_picking();
    app.selection.set([FOOTPATH]);
    let _ = app.update(Message::RunMethod {
        id: "tool.setElevation",
        option: "A",
        label: "Artır",
    });
    assert_eq!(
        prompt(&app),
        "Kot ver: eklenecek farkı yazın (m) [Artır (A): açık / Kotu kaldır (S) / Yol boyunca doldur (D)]"
    );
    // Sabit is the button itself: a fresh run, Artır off.
    run(&mut app, "tool.cancel");
    run(&mut app, "tool.cancel");
    run(&mut app, "tool.setElevation");
    assert_eq!(
        prompt(&app),
        "Kot ver: kotu yazın (m) [Artır (A) / Kotu kaldır (S) / Yol boyunca doldur (D)]"
    );
    // Sıfırla with a selection resets it.
    run(&mut app, "tool.cancel");
    run(&mut app, "tool.cancel");
    app.selection.set([FOOTPATH, ROAD]);
    let _ = app.update(Message::RunMethod {
        id: "tool.setElevation",
        option: "S",
        label: "Kotu kaldır",
    });
    assert_eq!(last_said(&app), "Kot kaldırıldı (kot yok, 0 değil): 2 nesne.");
    assert_eq!(path_z(&app, FOOTPATH), None);
    assert_eq!(line_z(&app, ROAD), (None, None));
}

/// Yol boyunca doldur from the ribbon's list (docs/adr/9407 §6, decision 13): the footpath's two missing Zs are filled
/// along it, the kerb with all its Zs is left; one undo step.
#[test]
fn the_ribbons_yol_boyunca_doldur_fills_the_missing_zs_along_the_path() {
    let mut app = app_after_picking();
    app.selection.set([FOOTPATH, KERB]);
    let _ = app.update(Message::RunMethod {
        id: "tool.setElevation",
        option: "D",
        label: "Yol boyunca doldur",
    });
    assert_eq!(
        last_said(&app),
        "Eksik kotlar yol boyunca dolduruldu: 2 köşe, 1 nesne."
    );
    let z = path_z(&app, FOOTPATH).expect("its Zs");
    // By hand, at 40 digits: 100 + 2.5 × 10 / (10 + √116) and 102.5 + 1.5 × 10 / (10 + √104).
    let (z1, z3) = (z[1].expect("filled"), z[3].expect("filled"));
    assert!((z1 - 101.203_640_022_295).abs() < 1e-9, "{z1}");
    assert!((z3 - 103.242_646_351_946).abs() < 1e-9, "{z3}");
    assert_eq!((z[0], z[2], z[4]), (Some(100.0), Some(102.5), Some(104.0)));
    assert_eq!(
        path_z(&app, KERB),
        Some(vec![Some(98.5), Some(101.25), Some(104.0), Some(105.25)])
    );
    run(&mut app, "edit.undo");
    assert_eq!(last_said(&app), "Geri alındı: Kot ver");
    assert_eq!(
        path_z(&app, FOOTPATH),
        Some(vec![Some(100.0), None, Some(102.5), None, Some(104.0)])
    );
}

/// Geometri denetimi's Eksik kot (docs/adr/9407 §6, decision 14): the footpath's two vertices without Zs are the
/// drawing's one health finding, ringed without a line between them; the finding's button fills them along the path
/// as one Kot ver step and the check, run again, finds nothing.
#[test]
fn the_drawing_checks_eksik_kot_is_filled_by_its_button() {
    use crate::cad_inspection::Event as C;
    let check = |app: &mut App, e: C| {
        let task = app.update(Message::Cad(crate::cad::Event::CadInspection(e)));
        crate::files_testing::drive(app, task);
    };
    let mut app = app_after_picking();
    crate::files_testing::make_cad(&mut app);
    let task = app.update(Message::Run("cad.inspect"));
    crate::files_testing::drive(&mut app, task);
    for e in [
        C::Boundaries(false),
        C::Hatches(false),
        C::Annotations(false),
        C::Health(true),
        C::Run,
    ] {
        check(&mut app, e);
    }
    let Entity::Polyline(path) = entity(&app, FOOTPATH).clone() else {
        panic!("the footpath")
    };
    let findings = &app.cad.cad_inspection.result().expect("checked").findings;
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].code, "missing_z");
    assert_eq!(findings[0].points, [path.pts[1], path.pts[3]]);
    assert_eq!(
        findings[0].message,
        "Nesnenin 2 köşesinin kotu eksik: Z'li ve Z'siz köşe bir arada."
    );
    check(&mut app, C::Show(0));
    let preview = app.cad_inspection_preview().expect("the finding in the drawing");
    assert_eq!(preview.markers.len(), 2);
    assert!(preview.strokes.is_empty(), "no line between the two vertices");
    assert_eq!(
        preview.tag.map(|t| t.lines),
        Some(vec!["Eksik kot".to_owned()])
    );
    let mark = app.log.len();
    check(&mut app, C::Repair);
    assert!(
        said(&app, mark).contains(
            &"Eksik kotlar yol boyunca dolduruldu: 2 köşe. Geri almak için Geri al.".to_owned()
        ),
        "{:?}",
        said(&app, mark)
    );
    let z = path_z(&app, FOOTPATH).expect("its Zs");
    assert!(z.iter().all(Option::is_some), "{z:?}");
    let again = app.cad.cad_inspection.result().expect("checked again");
    assert!(again.findings.is_empty(), "{:?}", again.findings);
    run(&mut app, "edit.undo");
    assert_eq!(last_said(&app), "Geri alındı: Kot ver");
    assert_eq!(
        path_z(&app, FOOTPATH),
        Some(vec![Some(100.0), None, Some(102.5), None, Some(104.0)])
    );
}

/// A multi-point's points make no path: its Eksik kot says how to give their Zs, and the button does not fill.
#[test]
fn a_multi_points_eksik_kot_has_no_fill() {
    use crate::cad_inspection::Event as C;
    let check = |app: &mut App, e: C| {
        let task = app.update(Message::Cad(crate::cad::Event::CadInspection(e)));
        crate::files_testing::drive(app, task);
    };
    let mut app = app();
    let mut objects = elevation_ground();
    objects.push(
        "parsel",
        serde_json::json!({"kind": "point", "p": {"x": 60.0, "y": 24.0}, "z": 99.0,
            "parts": [{"p": {"x": 64.0, "y": 24.0}}]}),
    );
    open(&mut app, objects);
    crate::files_testing::make_cad(&mut app);
    let task = app.update(Message::Run("cad.inspect"));
    crate::files_testing::drive(&mut app, task);
    for e in [
        C::Boundaries(false),
        C::Hatches(false),
        C::Annotations(false),
        C::Health(true),
        C::Run,
    ] {
        check(&mut app, e);
    }
    let findings = &app.cad.cad_inspection.result().expect("checked").findings;
    let at = findings
        .iter()
        .position(|f| f.message.starts_with("Çoklu noktanın"))
        .expect("the multi-point's finding");
    assert_eq!(
        findings[at].repair,
        "Noktalar yol oluşturmaz: çoklu noktayı Patlat ile ayırıp Z'siz noktalara kotu Kot ver › Sabit ile verin."
    );
    check(&mut app, C::Show(at));
    let revision = app.document.as_ref().expect("open").model.revision().to_string();
    check(&mut app, C::Repair);
    assert_eq!(
        app.document.as_ref().expect("open").model.revision().to_string(),
        revision,
        "nothing written"
    );
}

#[test]
fn esc_steps_back_from_the_number_to_the_picking_and_then_leaves() {
    let mut app = app_after_picking();
    app.selection.set([ROAD]);
    run(&mut app, "tool.setElevation");
    run(&mut app, "tool.cancel");
    assert_eq!(app.session.tool_id(), "setElevation");
    assert!(prompt(&app).contains("kot verilecek nesneleri seçin"));
    assert_eq!(app.selection.len(), 1, "the selection stays");
    run(&mut app, "tool.cancel");
    assert_eq!(app.session.tool_id(), "select");
}

#[test]
fn a_locked_layer_refuses_in_the_commands_own_words_and_the_tool_stays_at_the_number() {
    let mut app = app_after_picking();
    let doc = app.document.as_mut().expect("open");
    doc.model.toggle_layer_locked("yol");
    app.selection.set([ROAD]);
    run(&mut app, "tool.setElevation");
    typed(&mut app, "5");
    assert_eq!(
        last_said(&app),
        "“Yol” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın."
    );
    assert_eq!(line_z(&app, ROAD), (Some(100.0), Some(109.0)));
    assert!(prompt(&app).starts_with("Kot ver: kotu yazın (m)"));
}

/// UR-082: Kot ver's S is named for what it does (the elevation taken away, not set to 0) on the ribbon's list too.
#[test]
fn the_elevation_removal_is_named_kotu_kaldir() {
    use crate::catalog::{Item, catalog};
    let labels: Vec<&str> = catalog()
        .every_tab()
        .flat_map(|t| t.panels.iter())
        .flat_map(|p| p.items.iter())
        .filter_map(|i| match i {
            Item::Split { entries, .. } => Some(entries.iter()),
            _ => None,
        })
        .flatten()
        .filter(|e| e.id == "tool.setElevation" && e.option == Some("S"))
        .map(|e| e.label)
        .collect();
    assert!(!labels.is_empty() && labels.iter().all(|l| *l == "Kotu kaldır"), "{labels:?}");
}
