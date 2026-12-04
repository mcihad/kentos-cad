//! The drawing and the steps of the pictures of docs/adr/0142 (vertex
//! elevations): Kot ver at its number step and after its write, Öznitelikler's
//! Kot and 3B rows, the grip's tag, Koordinat oku and the hover card, and the
//! GeoJSON window with `Kotlu nesne`. `tools_screens` takes them (its scenes
//! list adds these) in the dark and the light theme at 1440×900 and 1100×650:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=kot-ver-adim2 cargo test -p kentos-desktop tools_screens -- --ignored --nocapture
//! ```
//!
//! Test code only.

use kentos_domain::Slot;
use kentos_ui::widget::docking;

use crate::app::{App, Message};
use crate::tools_scenes::{Objects, click, forget, hover, open, run, typed};
use crate::tools_screens::Scene;

/// A road axis 40 m long rising 9 m (41 m in space), a kerb with an elevation
/// on every vertex, a footpath measured at only some of its corners, a parcel
/// with a hole and every corner at its height, two survey points and a
/// dimension, which takes no elevation (its Zs are its own values). Slots 1 to
/// 7 in that order.
pub(crate) fn elevation_ground() -> Objects {
    let mut o = Objects::new();
    o.line_z("yol", [2.0, 8.0], [42.0, 8.0], [Some(100.0), Some(109.0)]);
    o.path_z(
        "yol",
        &[[2.0, 16.0], [14.0, 16.0], [26.0, 22.0], [42.0, 22.0]],
        false,
        &[Some(98.5), Some(101.25), Some(104.0), Some(105.25)],
        &[],
    );
    o.path_z(
        "cizim",
        &[
            [2.0, 28.0],
            [12.0, 28.0],
            [22.0, 32.0],
            [32.0, 32.0],
            [42.0, 30.0],
        ],
        false,
        &[Some(100.0), None, Some(102.5), None, Some(104.0)],
        &[],
    );
    o.path_z(
        "parsel",
        &[[50.0, 4.0], [70.0, 4.0], [70.0, 16.0], [50.0, 16.0]],
        true,
        &[Some(120.0), Some(120.5), Some(121.0), Some(120.5)],
        &[(
            &[[56.0, 8.0], [62.0, 8.0], [62.0, 12.0], [56.0, 12.0]],
            &[Some(120.25); 4],
        )],
    );
    o.point("parsel", [48.0, 24.0], Some(101.3));
    o.point("parsel", [52.0, 24.0], None);
    o.dimension("cizim", None, [[54.0, 30.0], [62.0, 30.0]], None, 2.0, serde_json::json!({}));
    o
}

/// The ground with a circle at its plane's Z, a spline measured at only some of its points and a text without a Z
/// (docs/adr/9407 decision 20): slots 8 to 10.
pub(crate) fn plane_ground() -> Objects {
    let mut o = elevation_ground();
    let circle = o.circle("cizim", [80.0, 10.0], 4.0);
    o.fields(circle, serde_json::json!({ "z": 104.5 }));
    let pts: Vec<serde_json::Value> = [[76.0, 22.0], [82.0, 30.0], [88.0, 22.0]]
        .into_iter()
        .map(crate::tools_scenes::xy)
        .collect();
    o.push(
        "cizim",
        serde_json::json!({ "kind": "spline", "pts": pts, "closed": false, "zs": [103.0, null, 105.5] }),
    );
    o.text("cizim", [76.0, 2.0], "Kot 104.50", 1.5, 0.0);
    o
}

pub(crate) const ROAD: Slot = Slot(1);
pub(crate) const KERB: Slot = Slot(2);
pub(crate) const FOOTPATH: Slot = Slot(3);
pub(crate) const PARCEL: Slot = Slot(4);
pub(crate) const SPOT: Slot = Slot(5);
pub(crate) const BARE_SPOT: Slot = Slot(6);
pub(crate) const MEASURE: Slot = Slot(7);
pub(crate) const LEVEL_CIRCLE: Slot = Slot(8);
pub(crate) const CURVE: Slot = Slot(9);
pub(crate) const PLAIN_TEXT: Slot = Slot(10);

/// Objects selected, as a click and a window would leave them; the geometry store follows the
/// drawing, so that their grips are there to rest on.
pub(crate) fn select(app: &mut App, slots: &[Slot]) {
    app.selection.set(slots.iter().copied());
    if let Some(doc) = app.document.as_ref() {
        app.spatial.sync(&doc.model);
    }
}

/// Öznitelikler with the room to show its Geometri rows: the dock's upper stack (Katmanlar,
/// İşlemler) folded to its header and the drawing's own rows (Genel) shut.
pub(crate) fn panel_room(app: &mut App) {
    fold_upper_stack(app);
    let _ = app.update(Message::Cad(crate::cad::Event::Properties(crate::properties::Event::Toggle(
        "general",
    ))));
}

/// The dock's upper stack folded to its header: Öznitelikler has the height of the dock.
pub(crate) fn fold_upper_stack(app: &mut App) {
    let upper = docking::Slot::Docked(docking::Side::Right, 0);
    let _ = app.update(Message::Dock(docking::Event::Collapsed(upper, true)));
}

/// The pointer resting on an object long enough for its rollover card to show.
pub(crate) fn rest(app: &mut App, at: [f64; 2]) {
    hover(app, at);
    app.hover_card_due(app.selection.hover_version());
}

/// The GeoJSON window over the sample drawing (TUREF / TM36, like the file), the file read.
fn geojson_window(app: &mut App) {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/formats/v1/gis/kotlu.geojson");
    app.picker = crate::app::Picker::File(path);
    let task = app.run("file.import.geojson");
    crate::files_testing::drive(app, task);
}

/// Geometri denetimi with its health check alone over the ground (docs/adr/9407 decision 14): the footpath's
/// Eksik kot chosen, its two vertices without Zs ringed.
fn missing_check(app: &mut App) {
    use crate::cad_inspection::Event as C;
    open(app, elevation_ground());
    crate::files_testing::make_cad(app);
    let task = app.update(Message::Run("cad.inspect"));
    crate::files_testing::drive(app, task);
    for e in [
        C::Boundaries(false),
        C::Hatches(false),
        C::Annotations(false),
        C::Health(true),
        C::Run,
        C::Show(0),
    ] {
        let task = app.update(Message::Cad(crate::cad::Event::CadInspection(e)));
        crate::files_testing::drive(app, task);
    }
}

/// Kot ver at its steps and after its write, Öznitelikler's rows, the grip's tag, Koordinat oku,
/// the rollover card, the GeoJSON window and the drawing check's Eksik kot.
pub(crate) fn scenes() -> Vec<Scene> {
    vec![
        ("kot-ver-adim2", |app| {
            open(app, elevation_ground());
            select(app, &[KERB, FOOTPATH, SPOT]);
            run(app, "tool.setElevation");
            hover(app, [30.0, 40.0]);
        }),
        ("kot-ver-adim2-artir", |app| {
            open(app, elevation_ground());
            select(app, &[KERB, FOOTPATH, SPOT]);
            run(app, "tool.setElevation");
            typed(app, "a");
            hover(app, [30.0, 40.0]);
        }),
        ("kot-ver-sonuc", |app| {
            open(app, elevation_ground());
            select(app, &[ROAD, KERB, FOOTPATH, MEASURE]);
            run(app, "tool.setElevation");
            forget(app);
            typed(app, "a");
            typed(app, "2.5");
            hover(app, [30.0, 40.0]);
        }),
        // Yol boyunca doldur: the footpath's missing Zs filled, the kerb with all its Zs left.
        ("kot-ver-doldur", |app| {
            open(app, elevation_ground());
            select(app, &[FOOTPATH, KERB]);
            run(app, "tool.setElevation");
            forget(app);
            typed(app, "d");
            hover(app, [30.0, 40.0]);
        }),
        ("kot-ver-secim", |app| {
            open(app, elevation_ground());
            run(app, "tool.setElevation");
            click(app, [20.0, 8.0]);
            click(app, [8.0, 16.0]);
            hover(app, [30.0, 40.0]);
        }),
        ("oznitelikler-cizgi-kot", |app| {
            open(app, elevation_ground());
            select(app, &[ROAD]);
            panel_room(app);
        }),
        ("oznitelikler-coklu-cizgi-kot", |app| {
            open(app, elevation_ground());
            select(app, &[FOOTPATH]);
            panel_room(app);
        }),
        ("oznitelikler-coklu-cizgi-aralik", |app| {
            open(app, elevation_ground());
            select(app, &[KERB]);
            panel_room(app);
        }),
        ("oznitelikler-alan-kot", |app| {
            open(app, elevation_ground());
            select(app, &[PARCEL]);
            panel_room(app);
        }),
        // A kind in a plane's Kot and a curve's (docs/adr/9407 decision 20).
        ("oznitelikler-daire-kot", |app| {
            open(app, plane_ground());
            select(app, &[LEVEL_CIRCLE]);
            panel_room(app);
        }),
        ("oznitelikler-egri-kot", |app| {
            open(app, plane_ground());
            select(app, &[CURVE]);
            panel_room(app);
        }),
        ("kot-ver-daire-egri", |app| {
            open(app, plane_ground());
            select(app, &[LEVEL_CIRCLE, CURVE, MEASURE]);
            run(app, "tool.setElevation");
            forget(app);
            typed(app, "106.25");
            hover(app, [30.0, 40.0]);
        }),
        ("oznitelikler-coklu-kot", |app| {
            open(app, elevation_ground());
            select(app, &[ROAD, KERB, FOOTPATH]);
            fold_upper_stack(app);
        }),
        ("tutamac-kot", |app| {
            open(app, elevation_ground());
            select(app, &[KERB]);
            hover(app, [26.0, 22.0]);
        }),
        ("tutamac-kot-tasima", |app| {
            open(app, elevation_ground());
            select(app, &[KERB]);
            click(app, [26.0, 22.0]);
            hover(app, [30.0, 27.0]);
        }),
        ("koordinat-oku-kot", |app| {
            open(app, elevation_ground());
            run(app, "crs.query");
            click(app, [26.0, 22.0]);
            click(app, [12.0, 28.0]);
            click(app, [2.0, 8.0]);
            hover(app, [42.0, 22.0]);
        }),
        ("kart-3b-uzunluk", |app| {
            open(app, elevation_ground());
            rest(app, [20.0, 8.0]);
        }),
        ("kart-3b-cevre", |app| {
            open(app, elevation_ground());
            rest(app, [52.0, 10.0]);
        }),
        ("geojson-kotlu", geojson_window),
        ("kot-denetim-bulgu", missing_check),
        // Its button: the missing Zs filled along the path, the check run again.
        ("kot-denetim-onarildi", |app| {
            missing_check(app);
            let task = app.update(Message::Cad(crate::cad::Event::CadInspection(
                crate::cad_inspection::Event::Repair,
            )));
            crate::files_testing::drive(app, task);
        }),
    ]
}

/// A text's tab with its Düzenle corner open: Kot ver among its seldom used tools (docs/adr/9407 decision 20).
pub(crate) fn pointed() -> Vec<crate::tools_screens::Pointed> {
    vec![(
        "kot-ver-yazi-duzenle",
        |app| {
            open(app, plane_ground());
            crate::files_testing::make_cad(app);
            select(app, &[PLAIN_TEXT]);
            let _ = app.update(Message::RibbonTab("ctx.text"));
        },
        |s, app| crate::tools_screens::open_more(s, app, "Düzenle"),
    )]
}
