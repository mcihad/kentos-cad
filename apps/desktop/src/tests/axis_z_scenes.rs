//! The pictures of plan/geometri.md GM-34 (docs/adr/9407 decision 36): the third axis named Z wherever a coordinate is
//! shown, after the module's two: Y, X, Z in a Harita project, X, Y, Z in a Yol one. Öznitelikler's rows of a line's
//! ends (“Z (başlangıç)”, “Z (bitiş)”), a polyline measured at only some corners (“(eksik kot)” under its Z), a point,
//! several objects; the grip's tag, Koordinat oku's box and the hover card; the line again with the text size at 16 px.
//! The ground is the elevation pictures' (`elevation_scenes`). The vertex table is a module's bottom tab, which this
//! binary's CAD project does not have (no module registered): `vertices::tests::screens` and the real window take it.
//! `tools_screens` takes these in both themes at 1440×900 and 1100×650:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=z-harita-cizgi,z-yol-cizgi,z-harita-eksik,z-harita-nokta,z-harita-coklu,z-harita-tutamac,z-harita-koordinat,z-yol-koordinat,z-harita-kart,z-yazi-cizgi KENTOS_DIAG_TEXT=canvas cargo test -p kentos-desktop --lib tools_screens -- --ignored --nocapture
//! ```
//!
//! Test code only.

use kentos_commands::{CadWork, Workspace};
use serde_json::json;

use crate::app::App;
use crate::elevation_scenes::{
    FOOTPATH, KERB, ROAD, SPOT, elevation_ground, fold_upper_stack, panel_room, rest, select,
};
use crate::tools_scenes::{click, hover, open_edited, run};
use crate::tools_screens::Scene;

/// The elevation ground in a CAD project of `work`: Harita names the axes as the surveyor does, Yol as a drawing does.
fn opened(app: &mut App, work: CadWork) {
    open_edited(app, elevation_ground(), |d| {
        let s = &mut d["settings"];
        s["workspace"] = json!(Workspace::Cad.id());
        s["cadWork"] = json!(work.id());
    });
}

/// The road axis (100 m at its start, 109 m at its end) in Öznitelikler.
fn line(app: &mut App, work: CadWork) {
    opened(app, work);
    select(app, &[ROAD]);
    panel_room(app);
}

/// Koordinat oku on the kerb's third vertex (104 m).
fn coordinate(app: &mut App, work: CadWork) {
    opened(app, work);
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
        ("z-harita-cizgi", |app| line(app, CadWork::Map)),
        ("z-yol-cizgi", |app| line(app, CadWork::Road)),
        // The footpath measured at three of its five corners: its Z row's range and “(eksik kot)” under it.
        ("z-harita-eksik", |app| {
            opened(app, CadWork::Map);
            select(app, &[FOOTPATH]);
            panel_room(app);
        }),
        ("z-harita-nokta", |app| {
            opened(app, CadWork::Map);
            select(app, &[SPOT]);
            panel_room(app);
        }),
        ("z-harita-coklu", |app| {
            opened(app, CadWork::Map);
            select(app, &[ROAD, KERB, FOOTPATH]);
            fold_upper_stack(app);
        }),
        // The pointer resting on the kerb's third grip: the tag's Z.
        ("z-harita-tutamac", |app| {
            opened(app, CadWork::Map);
            select(app, &[KERB]);
            hover(app, [26.0, 22.0]);
        }),
        ("z-harita-koordinat", |app| coordinate(app, CadWork::Map)),
        ("z-yol-koordinat", |app| coordinate(app, CadWork::Road)),
        // The point measured at 101.3 m: the hover card's Z.
        ("z-harita-kart", |app| {
            opened(app, CadWork::Map);
            rest(app, [48.0, 24.0]);
        }),
        ("z-yazi-cizgi", |app| {
            larger(app);
            line(app, CadWork::Map);
        }),
    ]
}
