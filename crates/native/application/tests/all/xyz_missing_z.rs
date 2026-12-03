//! XYZ yaz and missing Zs (docs/adr/9407 §6, decision 15): a path whose vertices mix Zs and no Zs is refused with
//! `withoutZ: zero`, as a 0 among its real Zs is no elevation; with `skip` its positions with Zs are written and the
//! ones without counted. An object with no Z at all keeps its zeros, said in the losses, a multi-point's points are
//! written as single points are, and a line's vertices are not read when only points are asked for.

use kentos_commands::{DocumentSnapshotV1, ExportXyz};
use kentos_domain::Document;
use kentos_native_application::xyz_table;
use serde_json::{Value, json};

/// A path with a vertex without a Z between two with (on `yol`), a point with one, a path without any (on `duz`), a
/// multi-point with a point with a Z and one without (on `nokta`).
fn drawing() -> Document {
    let layer = |id: &str| {
        json!({"id": id, "name": id, "type": "layer", "visible": true, "locked": false, "expanded": true,
               "style": {"color": "fg", "lineType": "continuous", "lineWeight": 0.25}, "children": []})
    };
    let p = |x: f64, y: f64| json!({"x": 487_000.0 + x, "y": 4_420_000.0 + y});
    let v = json!({
        "format": "kentos.document", "version": 1, "name": "Eksik kot",
        "settings": {"srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                     "plotScale": 1000, "workspace": "hybrid", "drawingFont": "barlow"},
        "origin": {"x": 487_000, "y": 4_420_000}, "layers": [layer("yol"), layer("duz"), layer("nokta")],
        "activeLayer": "yol",
        "entities": [
            {"kind": "polyline", "id": 1, "layerId": "yol", "attrs": {},
             "pts": [p(0.0, 0.0), p(10.0, 0.0), p(20.0, 0.0)], "zs": [100.0, null, 102.0]},
            {"kind": "point", "id": 2, "layerId": "yol", "attrs": {}, "p": p(5.0, 5.0), "z": 101.0},
            {"kind": "polyline", "id": 3, "layerId": "duz", "attrs": {}, "pts": [p(0.0, 10.0), p(10.0, 10.0)]},
            {"kind": "point", "id": 4, "layerId": "nokta", "attrs": {}, "p": p(30.0, 0.0), "z": 103.0,
             "parts": [{"p": p(35.0, 0.0)}]}
        ],
        "styles": {"items": [], "categories": []}
    });
    Document::from_snapshot(DocumentSnapshotV1::from_json(&v.to_string()).expect("a drawing"))
        .expect("opens")
}

fn input(more: Value) -> ExportXyz {
    let mut v = json!({"path": "eksik.xyz"});
    v.as_object_mut()
        .expect("an object")
        .extend(more.as_object().expect("an object").clone());
    serde_json::from_value(v).expect("an input")
}

/// The path on `yol` is counted, the multi-point on `nokta` is not.
#[test]
fn zeros_for_a_path_with_missing_zs_are_refused() {
    let Err((code, message, path)) =
        xyz_table::export(&drawing(), &input(json!({"vertices": "all"})))
    else {
        panic!("refused")
    };
    assert_eq!(code, "missing_z");
    assert_eq!(path, "withoutZ");
    assert_eq!(
        message,
        "1 nesnenin kotu eksik (Z'li ve Z'siz köşe bir arada): Z'siz konumlarına 0 yazılırdı ve gerçek kotların \
         arasında sahte bir kot olurdu. Kot ver › Yol boyunca doldur ile doldurun ya da kotsuz konumları atlayın \
         (withoutZ: skip)."
    );
}

#[test]
fn skipped_the_positions_with_zs_are_written_and_the_others_counted() {
    let made = xyz_table::export(
        &drawing(),
        &input(json!({"vertices": "all", "withoutZ": "skip", "layers": ["yol", "duz"]})),
    )
    .expect("written");
    assert_eq!(
        String::from_utf8(made.bytes).expect("text"),
        "487000 4420000 100\n487020 4420000 102\n487005 4420005 101\n"
    );
    assert_eq!(
        (made.output.points, made.output.objects, made.output.with_z),
        (3, 2, 3)
    );
    assert_eq!(made.output.lost, ["3 kotsuz konum yazılmadı"]);
}

#[test]
fn an_object_without_any_z_keeps_its_zeros() {
    let made = xyz_table::export(
        &drawing(),
        &input(json!({"vertices": "all", "layers": ["duz"]})),
    )
    .expect("written");
    assert_eq!(
        String::from_utf8(made.bytes).expect("text"),
        "487000 4420010 0\n487010 4420010 0\n"
    );
    assert_eq!(
        made.output.lost,
        ["2 konumun kotu yok: üçüncü sütuna 0 yazıldı (çizimde konum kotsuz kalır)"]
    );
}

#[test]
fn a_paths_vertices_are_not_read_when_only_points_are_asked_for() {
    let made = xyz_table::export(&drawing(), &input(json!({"layers": ["yol"]}))).expect("written");
    assert_eq!(
        String::from_utf8(made.bytes).expect("text"),
        "487005 4420005 101\n"
    );
    assert_eq!(
        made.output.lost,
        ["XYZ'de satırı olmayan nesneler yazılmadı: 1 çizgi"]
    );
}

#[test]
fn a_multi_points_point_without_z_is_written_as_a_single_points() {
    let made =
        xyz_table::export(&drawing(), &input(json!({"layers": ["nokta"]}))).expect("written");
    assert_eq!(
        String::from_utf8(made.bytes).expect("text"),
        "487030 4420000 103\n487035 4420000 0\n"
    );
    assert_eq!(
        made.output.lost,
        ["1 konumun kotu yok: üçüncü sütuna 0 yazıldı (çizimde konum kotsuz kalır)"]
    );
}
