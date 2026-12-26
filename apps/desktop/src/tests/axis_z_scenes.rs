//! The pictures of docs/adr/9407 decision 36: the third axis named Z wherever a coordinate is
//! shown after X and Y. Öznitelikler's rows of a line's
//! ends (“Z (başlangıç)”, “Z (bitiş)”), a polyline measured at only some corners (“(eksik kot)” under its Z), a point,
//! several objects; the grip's tag, Koordinat oku's box and the hover card; the line again with the text size at 16 px.
//! The ground is the elevation pictures' (`elevation_scenes`). The vertex table is a module's bottom tab, which this
//! binary's CAD project does not have (no module registered): `vertices::tests::screens` and the real window take it.
//! `tools_screens` takes these in both themes at 1440×900 and 1100×650:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=z-cizgi,z-eksik,z-nokta,z-coklu,z-tutamac,z-koordinat,z-kart,z-yazi-cizgi cargo test -p kentos-desktop --lib tools_screens -- --ignored --nocapture
//! ```
//!
//! Test code only.

use kentos_commands::Workspace;
use serde_json::json;

use crate::app::App;
use crate::elevation_scenes::{
    FOOTPATH, KERB, ROAD, SPOT, elevation_ground, fold_upper_stack, panel_room, rest, select,
};
use crate::tools_scenes::{click, hover, open_edited, run};
use crate::tools_screens::Scene;

/// The elevation ground in a CAD project.
fn opened(app: &mut App) {
    open_edited(app, elevation_ground(), |d| {
        let s = &mut d["settings"];
        s["workspace"] = json!(Workspace::Cad.id());
    });
}

/// The road axis (100 m at its start, 109 m at its end) in Öznitelikler.
fn line(app: &mut App) {
    opened(app);
    select(app, &[ROAD]);
    panel_room(app);
}

/// Koordinat oku on the kerb's third vertex (104 m).
fn coordinate(app: &mut App) {
    opened(app);
    run(app, "crs.query");
    click(app, [26.0, 22.0]);
    hover(app, [34.0, 12.0]);
}

/// The text size at 16 px: the rows and their names grow with the interface.
fn larger(app: &mut App) {
    let _ = app
        .settings
        .choose(&[("appearance.textSize", serde_json::Value::from(16))]);
    app.apply_settings();
}

pub(crate) fn scenes() -> Vec<Scene> {
    vec![
        ("z-cizgi", line),
        // The footpath measured at three of its five corners: its Z row's range and “(eksik kot)” under it.
        ("z-eksik", |app| {
            opened(app);
            select(app, &[FOOTPATH]);
            panel_room(app);
        }),
        ("z-nokta", |app| {
            opened(app);
            select(app, &[SPOT]);
            panel_room(app);
        }),
        ("z-coklu", |app| {
            opened(app);
            select(app, &[ROAD, KERB, FOOTPATH]);
            fold_upper_stack(app);
        }),
        // The pointer resting on the kerb's third grip: the tag's Z.
        ("z-tutamac", |app| {
            opened(app);
            select(app, &[KERB]);
            hover(app, [26.0, 22.0]);
        }),
        ("z-koordinat", coordinate),
        // The point measured at 101.3 m: the hover card's Z.
        ("z-kart", |app| {
            opened(app);
            rest(app, [48.0, 24.0]);
        }),
        ("z-yazi-cizgi", |app| {
            larger(app);
            line(app);
        }),
    ]
}
