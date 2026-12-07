//! The pictures of plan/geometri.md GM-25 (docs/adr/9407 decision 35): Çizgi in a Harita project with Z ile çiz
//! turned on by its key, the line's start snapped on the point 101 and the pointer on 102, the prompt's chip saying
//! the choice is on and the pointer's tag the Z the end takes (102's); the same with the choice off, no Z on the tag;
//! the first with the text size at 16 px; and Çizgi on a CBS project's data layer whose geometry has Z, the prompt
//! saying the layer gives the corners Zs. Those of GM-40 (decision 47): Daire with the choice turned on before its
//! centre, the chip lit beside the methods; Nokta following it, its prompt saying the point takes the snap's Z.
//! Those of GM-44 (decision 48): Çoklu çizgi with İzle, the pointer put on a road with Zs, the tag the road's Z
//! there; Sürdür on that road, the chip in its prompt and the pointer on 103, the tag 103's Z.
//! `tools_screens` takes them in both themes at 1440×900 and 1100×650:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=cizgi-z,cizgi-z-kapali,cizgi-z-yazi,cizgi-z-katman,daire-z,nokta-z,izle-z,surdur-z KENTOS_DIAG_TEXT=canvas cargo test -p kentos-desktop --lib tools_screens -- --ignored --nocapture
//! ```
//!
//! Test code only.

use std::path::PathBuf;

use kentos_commands::{CadWork, Workspace};
use kentos_data::{
    Coord, Curve, Driver, Field, FieldKind, Geometry, GeometryField, NewFeature, NewTable,
    Presence, Value,
};
use serde_json::json;

use crate::app::App;
use crate::tools_scenes::{E, N, Objects, click, hover, open_edited, run, typed};
use crate::tools_screens::Scene;

/// The survey points 101, 102 and 103: where they are and their heights.
const POINTS: [([f64; 2], f64, &str); 3] = [
    ([0.0, 0.0], 812.40, "101"),
    ([24.0, 6.5], 813.15, "102"),
    ([38.0, 21.0], 811.90, "103"),
];

/// The points with their heights and a parcel drawn without Z beside them.
fn ground() -> Objects {
    let mut o = Objects::new();
    for (at, z, name) in POINTS {
        let id = o.point("cizim", at, Some(z));
        o.data(id, &[], Some(name));
    }
    o.path(
        "parsel",
        &[[-6.0, 10.0], [14.0, 12.0], [12.0, 30.0], [-8.0, 27.0]],
        true,
    );
    o
}

/// The view on the points.
fn fitted(app: &mut App) {
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds {
            min_x: E - 14.0,
            min_y: N - 10.0,
            max_x: E + 50.0,
            max_y: N + 34.0,
        },
        24.0,
    );
}

/// The ground in a Harita project at 1:500 working at 810 m, as its file says; Çizgi, Z ile çiz turned on when `z`,
/// the start snapped on 101 and the pointer on 102.
fn drawn(app: &mut App, z: bool) {
    open_edited(app, ground(), |d| {
        let s = &mut d["settings"];
        s["workspace"] = json!(Workspace::Cad.id());
        s["cadWork"] = json!(CadWork::Map.id());
        s["plotScale"] = json!(500.0);
        s["workingElevation"] = json!(810.0);
    });
    app.tab = "home";
    fitted(app);
    run(app, "tool.line");
    if z {
        typed(app, "Z");
    }
    click(app, POINTS[0].0);
    hover(app, POINTS[1].0);
}

/// Z ile çiz on: the chip lit, the tag's Z 813.150.
fn on(app: &mut App) {
    drawn(app, true);
}

/// Z ile çiz off: the chip dark, no Z on the tag.
fn off(app: &mut App) {
    drawn(app, false);
}

/// Z ile çiz on with the text size at 16 px: the chip and the tag grow with the interface.
fn larger(app: &mut App) {
    let _ = app
        .settings
        .choose(&[("appearance.textSize", serde_json::Value::from(16))]);
    app.apply_settings();
    drawn(app, true);
}

/// The ground in the Harita project with `tool` running, Z ile çiz on and the pointer on 102.
fn shape(app: &mut App, tool: &'static str) {
    open_edited(app, ground(), |d| {
        let s = &mut d["settings"];
        s["workspace"] = json!(Workspace::Cad.id());
        s["cadWork"] = json!(CadWork::Map.id());
        s["plotScale"] = json!(500.0);
        s["workingElevation"] = json!(810.0);
    });
    app.tab = "home";
    fitted(app);
    run(app, "tool.line");
    typed(app, "Z");
    run(app, tool);
    hover(app, POINTS[1].0);
}

/// Daire before its centre, Z ile çiz on: the chip lit beside the methods.
fn circle(app: &mut App) {
    shape(app, "tool.circle");
}

/// Nokta with Z ile çiz on: the prompt says the point takes the snap's Z.
fn point(app: &mut App) {
    shape(app, "tool.point");
}

/// The ground with a road whose ends have Zs, (−10, −6) at 811.6 and (44, −6) at 812.8, in the Harita project with
/// Z ile çiz on.
fn road(app: &mut App) {
    let mut o = ground();
    let id = o.path("cizim", &[[-10.0, -6.0], [44.0, -6.0]], false);
    o.fields(id, json!({ "zs": [811.6, 812.8] }));
    open_edited(app, o, |d| {
        let s = &mut d["settings"];
        s["workspace"] = json!(Workspace::Cad.id());
        s["cadWork"] = json!(CadWork::Map.id());
        s["plotScale"] = json!(500.0);
        s["workingElevation"] = json!(810.0);
    });
    app.tab = "home";
    fitted(app);
    run(app, "tool.line");
    typed(app, "Z");
}

/// Çoklu çizgi from a free start, İzle turned on, the pointer 0.5 m off the road 40 m from its west end: the pointer
/// put on the road, the tag the road's Z there (812.489).
fn traced(app: &mut App) {
    road(app);
    run(app, "tool.polyline");
    click(app, [0.0, -12.0]);
    typed(app, "i");
    hover(app, [30.0, -6.5]);
}

/// Sürdür on the road from its east end: the chip in the prompt, the pointer on 103, the tag 103's Z.
fn continued(app: &mut App) {
    road(app);
    run(app, "tool.continue");
    click(app, [43.0, -6.0]);
    hover(app, POINTS[2].0);
}

/// A GeoPackage with a table of roads whose geometry has Z (a LINESTRING Z), one road in it.
fn roads() -> PathBuf {
    let dir = std::env::temp_dir().join("kentos-desktop-draw-z");
    std::fs::create_dir_all(&dir).expect("a folder");
    let path = dir.join(format!("yollar-{}.gpkg", std::process::id()));
    let _ = std::fs::remove_file(&path);
    kentos_geopackage::GeoPackage::create(&path).expect("a file");
    let source = kentos_data_gpkg::Gpkg
        .open(path.to_str().expect("utf-8"))
        .expect("open");
    let mut tx = source.begin().expect("begin");
    tx.create_table(
        &NewTable {
            name: "yollar".into(),
            title: None,
            description: None,
            key: "fid".into(),
            fields: vec![Field::new("ad", FieldKind::Text { max: Some(20) })],
            geometry: Some(GeometryField {
                name: "geom".into(),
                type_name: "LINESTRING".into(),
                z: Presence::Mandatory,
                m: false,
                srid: Some(5256),
            }),
            spatial_index: true,
            system: None,
        },
        true,
    )
    .expect("table");
    let at = |x: f64, y: f64, z: f64| Coord {
        x: E + x,
        y: N + y,
        z: Some(z),
        m: None,
    };
    tx.insert(
        "yollar",
        &[NewFeature {
            fid: None,
            geometry: Some(Geometry::Curve(Curve::Line(vec![
                at(-10.0, -6.0, 811.6),
                at(44.0, -6.0, 812.8),
            ]))),
            values: vec![("ad".into(), Value::Text("Çevre yolu".into()))],
        }],
    )
    .expect("a road");
    tx.commit().expect("commit");
    path
}

/// A CBS project with the points and the roads' table as a data layer, the layer active in its edit session; Çizgi
/// from 101, the pointer on 102: the prompt says the layer gives the corners Zs.
fn data_layer(app: &mut App) {
    crate::data_layers::register();
    open_edited(app, ground(), |d| {
        d["settings"]["workspace"] = json!("gis");
    });
    let path = roads().display().to_string();
    let roads = crate::data_layers::describe(&path, "yollar").expect("described");
    let ids = app.add_data_layers(vec![roads]).expect("added");
    app.layer_pressed(ids[0].clone());
    let doc = app.document.as_mut().expect("a drawing");
    doc.model.start_editing(&ids[0]).expect("editing");
    app.tab = "home";
    fitted(app);
    run(app, "tool.line");
    click(app, POINTS[0].0);
    hover(app, POINTS[1].0);
}

pub(crate) fn scenes() -> Vec<Scene> {
    vec![
        ("cizgi-z", on),
        ("cizgi-z-kapali", off),
        ("cizgi-z-yazi", larger),
        ("cizgi-z-katman", data_layer),
        ("daire-z", circle),
        ("nokta-z", point),
        ("izle-z", traced),
        ("surdur-z", continued),
    ]
}
