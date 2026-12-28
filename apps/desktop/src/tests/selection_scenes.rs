//! The pictures of docs/adr/0187 (Seçim ekleri) in a CAD project at 1:500:
//! two parcels sharing an edge, a red parcel above them, a road, a point on
//! their shared corner, a line and a circle. A click on the shared edge with
//! Sıradakini seç's chip and its list; Çokgenle seç on Kesişenler before the
//! last corner and its answer; Benzerini seç from the first parcel; Seçim
//! süzgeci without Kapalı alan after a window over the drawing, the Süzgeç cell's
//! menu, the menu still open after two more kinds unticked from it, and the
//! ribbon's Seçim süzgeci ▾. A window, a crossing and a lasso being drawn, a selection question and a hot grip with its
//! menu (docs/adr/9506). `tools_screens` takes them in
//! the dark and the light theme at 1440×900 and 1100×650:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=secim-cip,secim-cokgen cargo test -p kentos-desktop tools_screens -- --ignored --nocapture
//! ```
//!
//! Test code only.

use kentos_ui::snapshot::Snapshot;
use serde_json::json;

use crate::app::{App, Message};
use crate::files_testing::find_texts;
use crate::tools_scenes::{E, N, Objects, at, click, hover, open, run, typed};
use crate::tools_screens::{
    Pointed, Scene, open_folded, open_ribbon_menu, press_caption, press_keys,
};
use crate::viewport::Event;

/// Parcels A (1) and B (2), the road (3), the corner point (4), the red
/// parcel (5), the line (6) and the circle (7).
fn ground() -> Objects {
    let mut o = Objects::new();
    o.path(
        "parsel",
        &[[-20.0, -10.0], [0.0, -10.0], [0.0, 10.0], [-20.0, 10.0]],
        true,
    );
    o.path(
        "parsel",
        &[[0.0, -10.0], [20.0, -10.0], [20.0, 10.0], [0.0, 10.0]],
        true,
    );
    o.line("yol", [-25.0, -14.0], [25.0, -14.0]);
    o.point("cizim", [0.0, 10.0], None);
    let red = o.path(
        "parsel",
        &[[-20.0, 12.0], [0.0, 12.0], [0.0, 18.0], [-20.0, 18.0]],
        true,
    );
    o.fields(red, json!({ "color": "#E5484D" }));
    o.line("cizim", [5.0, 0.0], [15.0, 0.0]);
    o.circle("cizim", [-10.0, 0.0], 3.0);
    o
}

/// The drawing in a CAD project at 1:500, Giriş's tab open, the view about it.
fn shown(app: &mut App) {
    open(app, ground());
    {
        let doc = app.document.as_mut().expect("a drawing");
        let mut settings = doc.settings().clone();
        settings.plot_scale = 500.0;
        doc.model.set_settings(settings);
    }
    app.tab = "home";
    app.command_expanded = false;
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds {
            min_x: E - 30.0,
            min_y: N - 18.0,
            max_x: E + 30.0,
            max_y: N + 22.0,
        },
        24.0,
    );
}

/// A click on the parcels' shared edge: the first selected, the chip “1/2” beside it.
fn chip(app: &mut App) {
    shown(app);
    click(app, [0.0, 0.0]);
    hover(app, [8.0, -5.0]);
}

/// The concave polygon's corners, east and north from the drawing's origin.
const CORNERS: [[f64; 2]; 6] = [
    [-24.0, -12.0],
    [4.0, -12.0],
    [4.0, 2.0],
    [-6.0, 2.0],
    [-6.0, 12.0],
    [-24.0, 12.0],
];

/// Çokgenle seç on Kesişenler, five corners given, the pointer at the sixth.
fn polygon(app: &mut App) {
    shown(app);
    run(app, "tool.selectPolygon");
    typed(app, "K");
    for p in &CORNERS[..5] {
        click(app, *p);
    }
    hover(app, CORNERS[5]);
}

/// Its answer: the two parcels, the red one along its edge and the circle.
fn polygon_done(app: &mut App) {
    polygon(app);
    click(app, CORNERS[5]);
    run(app, "tool.confirm");
    hover(app, [26.0, 18.0]);
}

/// Benzerini seç from the first parcel: its like selected, the criteria in the prompt.
fn similar(app: &mut App) {
    shown(app);
    click(app, [-10.0, 6.0]);
    run(app, "tool.selectSimilar");
    hover(app, [26.0, 18.0]);
}

/// Seçim süzgeci without Kapalı alan, then a window over the drawing: the
/// rest selected, the cell on and what it left out said.
fn filtered(app: &mut App) {
    shown(app);
    run(app, "edit.selectFilter.polygon");
    dragging(app, &[[-28.0, 21.0], [28.0, -18.0]]);
    let to = at(app, [28.0, -18.0]);
    let _ = app.update(Message::Viewport(Event::Released(to)));
    hover(app, [26.0, 18.0]);
}

/// The button pressed at the first point and held while the pointer goes over the others.
fn dragging(app: &mut App, path: &[[f64; 2]]) {
    for (i, p) in path.iter().enumerate() {
        let to = at(app, *p);
        let _ = app.update(Message::Viewport(Event::Moved(to)));
        if i == 0 {
            let _ = app.update(Message::Viewport(Event::Pressed(to)));
        }
    }
}

/// docs/adr/9506: a window from left to right, the button still down.
fn window(app: &mut App) {
    shown(app);
    dragging(app, &[[-28.0, 21.0], [2.0, -12.0]]);
}

/// The same leftwards: a crossing.
fn crossing(app: &mut App) {
    shown(app);
    dragging(app, &[[27.0, 14.0], [-6.0, -4.0]]);
}

/// By the setting's lasso: the button held and the pointer led round the red parcel and the circle.
fn lasso(app: &mut App) {
    shown(app);
    let refused = app.settings.choose(&[("drafting.pickDrag", "lasso".into())]);
    assert!(refused.is_empty(), "{refused:?}");
    app.apply_settings();
    dragging(
        app,
        &[
            [-27.0, 20.5],
            [-12.0, 20.0],
            [3.0, 19.0],
            [4.0, 11.0],
            [-4.0, 4.0],
            [-4.0, -6.0],
            [-14.0, -6.0],
            [-26.0, 4.0],
        ],
    );
}

/// Sil with two objects picked: what the question reads and the history says.
fn question(app: &mut App) {
    shown(app);
    run(app, "tool.erase");
    click(app, [10.0, 0.0]);
    click(app, [-7.0, 0.0]);
    hover(app, [8.0, -5.0]);
}

/// A line's hot grip on Taşı after one Enter.
fn hot_grip(app: &mut App) {
    shown(app);
    click(app, [10.0, 0.0]);
    click(app, [15.0, 0.0]);
    run(app, "tool.confirm");
    hover(app, [18.0, 5.0]);
}

/// docs/adr/1027: 30 001 lines all selected, past both limits: the selection highlighted as the box round it and
/// Öznitelikler giving the size and kinds only.
fn large(app: &mut App) {
    let mut o = Objects::new();
    for k in 0..30_001u32 {
        let (x, y) = (f64::from(k % 300), f64::from(k / 300));
        o.line("cizim", [x, y], [x + 0.6, y + 0.4]);
    }
    open(app, o);
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds { min_x: E - 10.0, min_y: N - 10.0, max_x: E + 310.0, max_y: N + 110.0 },
        24.0,
    );
    let ids: Vec<kentos_domain::Slot> = (1..=30_001).map(kentos_domain::Slot).collect();
    app.selection.set(ids);
}

pub(crate) fn scenes() -> Vec<Scene> {
    vec![
        ("secim-buyuk", large),
        ("secim-cip", chip),
        ("secim-cokgen", polygon),
        ("secim-cokgen-sonuc", polygon_done),
        ("secim-benzeri", similar),
        ("secim-suzgec", filtered),
        ("secim-pencere", window),
        ("secim-kesen", crossing),
        ("secim-kement", lasso),
        ("secim-soru", question),
        ("tutamac-kip", hot_grip),
    ]
}

/// The chip's list, the Süzgeç cell's menu, the same menu after two kinds
/// unticked from one opening (it stays open, docs/adr/0187 §5, 8 Ekim) and
/// Giriş › Seçim süzgeci ▾, the same list under its on/off row.
pub(crate) fn pointed() -> Vec<Pointed> {
    vec![
        ("secim-cip-liste", chip, |s, app| {
            press_caption(s, app, "1/2", false, false)
        }),
        ("secim-suzgec-menu", filtered, |s, app| {
            press_caption(s, app, "Süzgeç", true, false)
        }),
        ("secim-suzgec-coklu", filtered, |s, app| {
            use iced::keyboard::key::Named::{ArrowDown, Enter};
            press_caption(s, app, "Süzgeç", true, false);
            press_keys(s, app, &[ArrowDown, Enter, ArrowDown, Enter]);
        }),
        ("secim-suzgec-serit", filtered, ribbon_filter_menu),
        ("tutamac-menu", hot_grip, |_, app| {
            let to = at(app, [18.0, 5.0]);
            let _ = app.right_clicked(to);
        }),
    ]
}

/// Giriş › Seçim süzgeci ▾ opened; a narrow window folds the Seçim panel,
/// whose menu holds the drop-down as a submenu.
fn ribbon_filter_menu(s: &mut Snapshot, app: &mut App) {
    open_ribbon_menu(s, app, "Seçim süzgeci");
    if find_texts(s, app, "Seçilebilir türler").is_empty() {
        open_folded(s, app, "Seçim");
        press_caption(s, app, "Seçim süzgeci", false, false);
    }
}
