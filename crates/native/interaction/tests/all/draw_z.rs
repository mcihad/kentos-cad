//! Z ile çiz (docs/adr/9407 §4, decision 35): Çizgi, Çoklu çizgi and Kapalı alan write Zs where the program offers
//! the choice and it is on (KentOS Harita, KentOS Yol and kentos-cad: every option here), or where the active data
//! layer's geometry column has Z, whatever the program; each vertex takes the Z of what it snapped to, any other the
//! working elevation. KentOS Mimari and KentOS GIS do not offer it. The drawing: the traces' empty one with a working
//! elevation of 3.25 m, a point with a Z of 12.5 at (10, 0) and an open polyline at (0, 20), (10, 20), (20, 20) with
//! Zs 1.5, none and 7; the bench shows 8 px a metre, so the 11 px snap aperture is 1.375 m. Expected values are worked
//! out by hand.

use crate::common;

use common::{Bench, rel};
use kentos_commands::{Entity, LineEntity, PathEntity};
use kentos_interaction::{Format, Level, Offers, ToolOption};

/// The drawing's working elevation.
pub(super) const LEVEL: f64 = 3.25;

/// A layer of a GeoPackage's lines, its column with Z or without: the drawing's active layer, being edited.
pub(super) fn data_layer(z: bool) -> String {
    let mut drawing: serde_json::Value =
        serde_json::from_str(common::EMPTY).expect("the drawing reads");
    let layer = serde_json::json!({
        "id": "yollar", "name": "Yollar", "type": "layer", "visible": true, "locked": false, "expanded": true,
        "style": { "color": "fg", "lineType": "continuous", "lineWeight": 0.25 }, "children": [],
        "data": {
            "driver": "gpkg", "address": "/yok/yollar.gpkg", "table": "yollar", "key": "fid",
            "geometry": { "column": "geom", "typeName": "LINESTRING", "srid": 5256, "z": z }
        }
    });
    drawing["layers"]
        .as_array_mut()
        .expect("layers")
        .push(layer);
    drawing["activeLayer"] = "yollar".into();
    drawing.to_string()
}

/// `drawing` with the objects and the working elevation, snapping on, the program's options but `left_out`.
pub(super) fn bench_on(drawing: &str, left_out: &[ToolOption]) -> Bench {
    let mut b = Bench::on(drawing);
    let mut settings = b.doc.settings().clone();
    settings.working_elevation = Some(LEVEL);
    b.doc.set_settings(settings);
    b.draft.offers = Offers::without(left_out);
    b.add_point_z("cizim", [10.0, 0.0], 12.5);
    let mut path = PathEntity {
        space_separator: None,
        ms: None,
        base: common::base("cizim"),
        pts: Vec::new(),
        bulges: None,
        holes: None,
        zs: Some(vec![Some(1.5), None, Some(7.0)]),
        parts: None,
        closed: false,
        widths: None,
    };
    path.pts = [[0.0, 20.0], [10.0, 20.0], [20.0, 20.0]]
        .iter()
        .map(|p| kentos_commands::Vec2 {
            x: common::E + p[0],
            y: common::N + p[1],
        })
        .collect();
    b.doc.add(Entity::Polyline(path)).expect("a slot");
    b
}

/// The empty drawing in a program leaving `left_out` out.
pub(super) fn bench(left_out: &[ToolOption]) -> Bench {
    bench_on(common::EMPTY, left_out)
}

/// The newest object as a line.
fn newest_line(b: &Bench) -> LineEntity {
    match b.newest() {
        Entity::Line(l) => l.clone(),
        other => panic!("a line, not {other:?}"),
    }
}

/// The newest object as a polyline or an area: its vertices and Zs.
pub(super) fn newest_path(b: &Bench) -> (Vec<[f64; 2]>, Option<Vec<Option<f64>>>) {
    match b.newest() {
        Entity::Polyline(p) | Entity::Polygon(p) => {
            (p.pts.iter().map(|q| rel(*q)).collect(), p.zs.clone())
        }
        other => panic!("a path, not {other:?}"),
    }
}

/// A program offering it: listed off at first, Z turns it over and says what it does; Çizgi, Çoklu çizgi and Kapalı
/// alan share the choice, and it is kept for the next run.
#[test]
fn z_turns_the_choice_over_and_says_what_it_does() {
    let mut b = bench(&[]);
    b.start("line");
    assert!(b.options().contains(&"Z"), "{:?}", b.options());
    assert!(b.session.prompt().text().ends_with("[Z ile çiz (Z)]"));
    assert!(b.type_text("z"), "the key in lower case too");
    assert!(b.memory.draw_z);
    assert_eq!(b.last_level(), Some(Level::Info));
    assert_eq!(
        b.last_text(),
        Some(
            "Z ile çiz açık: her köşe kenetlendiği noktanın Z'sini, kenet Z vermezse çalışma kotunu (3.250) alır."
        )
    );
    assert!(
        b.session.prompt().text().ends_with("[Z ile çiz (Z): açık]"),
        "{}",
        b.session.prompt().text()
    );
    // The next tool keeps it.
    b.start("polygon");
    assert!(
        b.session.prompt().text().ends_with("[Z ile çiz (Z): açık]"),
        "{}",
        b.session.prompt().text()
    );
    assert!(b.type_text("Z"));
    assert!(!b.memory.draw_z);
    assert_eq!(
        b.last_text(),
        Some("Z ile çiz kapalı: yeni nesneler Z'siz çizilir.")
    );
    b.start("polyline");
    assert!(
        b.session.prompt().text().ends_with("/ Z ile çiz (Z)]"),
        "{}",
        b.session.prompt().text()
    );
}

/// Each end takes the Z of what it snapped to: a point's, a polyline's vertex; a free click, and a vertex without a
/// Z, take the working elevation. The cursor's tag says the Z it would take.
#[test]
fn a_line_drawn_with_zs_takes_the_snaps_or_the_working_elevation() {
    let mut b = bench(&[]);
    b.memory.draw_z = true;
    b.start("line");
    let format = Format::default();
    b.move_to(10.0, 0.0);
    let tag = b.session.preview(&format).expect("a tool runs").tag;
    assert_eq!(tag.expect("the Z beside the cursor").lines, ["Z 12.500"]);
    b.click(10.0, 0.0);
    b.click(30.0, 30.0);
    let line = newest_line(&b);
    assert_eq!((rel(line.a), rel(line.b)), ([10.0, 0.0], [30.0, 30.0]));
    assert_eq!((line.za, line.zb), (Some(12.5), Some(LEVEL)));
    // On to the polyline's last vertex, then its middle one without a Z.
    b.move_to(20.0, 20.0);
    let tag = b.session.preview(&format).expect("a tool runs").tag;
    assert_eq!(
        tag.expect("a tag").lines.last().map(String::as_str),
        Some("Z 7.000")
    );
    b.click(20.0, 20.0);
    assert_eq!(newest_line(&b).zb, Some(7.0));
    b.click(10.0, 20.0);
    let line = newest_line(&b);
    assert_eq!(
        (rel(line.b), line.za, line.zb),
        ([10.0, 20.0], Some(7.0), Some(LEVEL))
    );
}

/// Without the choice on, the lines have no Zs even where they snap to one, as before.
#[test]
fn off_the_line_has_no_zs() {
    let mut b = bench(&[]);
    b.start("line");
    b.click(10.0, 0.0);
    b.click(20.0, 20.0);
    let line = newest_line(&b);
    assert_eq!((line.za, line.zb), (None, None));
    let format = Format::default();
    b.move_to(30.0, 30.0);
    let tag = b.session.preview(&format).expect("a tool runs").tag;
    assert!(
        !tag.expect("a tag").lines.iter().any(|l| l.starts_with('Z')),
        "no Z said"
    );
}

/// Çoklu çizgi and Kapalı alan: every vertex has a Z, the snapped ones' theirs.
#[test]
fn a_polyline_and_an_area_drawn_with_zs_take_their_vertices_zs() {
    let mut b = bench(&[]);
    b.memory.draw_z = true;
    b.start("polyline");
    b.click(0.0, 20.0);
    b.click(30.0, 30.0);
    b.click(10.0, 0.0);
    b.confirm();
    assert_eq!(
        newest_path(&b),
        (
            vec![[0.0, 20.0], [30.0, 30.0], [10.0, 0.0]],
            Some(vec![Some(1.5), Some(LEVEL), Some(12.5)])
        )
    );
    b.start("polygon");
    b.click(10.0, 0.0);
    b.click(40.0, 0.0);
    b.click(40.0, -30.0);
    b.confirm();
    assert_eq!(
        newest_path(&b),
        (
            vec![[10.0, 0.0], [40.0, 0.0], [40.0, -30.0]],
            Some(vec![Some(12.5), Some(LEVEL), Some(LEVEL)])
        )
    );
}

/// A typed point is no snap: it takes the working elevation.
#[test]
fn a_typed_point_takes_the_working_elevation() {
    let mut b = bench(&[]);
    b.memory.draw_z = true;
    b.start("line");
    b.click(10.0, 0.0);
    assert!(b.type_text("@0,8"));
    let line = newest_line(&b);
    assert_eq!(
        (rel(line.b), line.za, line.zb),
        ([10.0, 8.0], Some(12.5), Some(LEVEL))
    );
}

/// KentOS Mimari and KentOS GIS do not offer it: no Z in the prompt, the key is no option, and a choice kept on from
/// another program draws no Zs.
#[test]
fn a_program_without_the_choice_draws_no_zs() {
    for left_out in [
        &[
            ToolOption::Bearing,
            ToolOption::PointNames,
            ToolOption::Recorded,
            ToolOption::DrawZ,
        ][..],
        &[ToolOption::Blocks, ToolOption::Widths, ToolOption::DrawZ][..],
    ] {
        let mut b = bench(left_out);
        b.memory.draw_z = true;
        b.start("line");
        assert!(!b.options().contains(&"Z"), "{:?}", b.options());
        assert!(!b.session.prompt().text().contains("Z ile çiz"));
        let before = b.log.len();
        b.type_text("Z");
        assert!(b.memory.draw_z, "not turned over");
        assert!(
            !b.said(before).iter().any(|(_, t)| t.contains("Z ile çiz")),
            "{:?}",
            b.said(before)
        );
        b.click(10.0, 0.0);
        b.click(30.0, 30.0);
        let line = newest_line(&b);
        assert_eq!((line.za, line.zb), (None, None), "{left_out:?}");
        b.start("polygon");
        assert!(!b.options().contains(&"Z"), "{:?}", b.options());
    }
}

/// A data layer's column decides in every program: one with Z gives every vertex a Z and says so, the choice not
/// listed; one without gives none, the choice kept on or not.
#[test]
fn a_data_layer_s_column_decides() {
    for left_out in [
        &[][..],
        &[ToolOption::Blocks, ToolOption::Widths, ToolOption::DrawZ][..],
    ] {
        let mut b = bench_on(&data_layer(true), left_out);
        b.doc.start_editing("yollar").expect("editable");
        b.start("line");
        assert!(!b.options().contains(&"Z"), "{:?}", b.options());
        assert!(
            b.session
                .prompt()
                .text()
                .contains("Z'li katman: köşeler Z alır"),
            "{}",
            b.session.prompt().text()
        );
        b.click(10.0, 0.0);
        b.click(30.0, 30.0);
        let line = newest_line(&b);
        assert_eq!(line.base.layer_id, "yollar");
        assert_eq!(
            (line.za, line.zb),
            (Some(12.5), Some(LEVEL)),
            "{left_out:?}"
        );

        let mut b = bench_on(&data_layer(false), left_out);
        b.doc.start_editing("yollar").expect("editable");
        b.memory.draw_z = true;
        b.start("polyline");
        assert!(!b.options().contains(&"Z"), "{:?}", b.options());
        b.click(10.0, 0.0);
        b.click(30.0, 30.0);
        b.confirm();
        assert_eq!(newest_path(&b).1, None, "{left_out:?}");
    }
}

/// An arc's steps and a typed value's question do not list it, and Z there turns nothing over.
#[test]
fn only_the_points_steps_list_it() {
    let mut b = bench(&[]);
    b.start("polyline");
    b.click(30.0, 30.0);
    b.click(40.0, 30.0);
    assert!(b.options().contains(&"Z"));
    assert!(b.type_text("U"));
    assert!(!b.options().contains(&"Z"), "{:?}", b.options());
    b.type_text("Z");
    assert!(!b.memory.draw_z);
    // The length typed, the next point's step lists it again.
    assert!(b.type_text("5"));
    assert_eq!(b.points(), 3);
    assert!(b.options().contains(&"Z"));
    assert!(b.type_text("Y"));
    assert!(!b.options().contains(&"Z"), "{:?}", b.options());
    b.type_text("Z");
    assert!(!b.memory.draw_z);
}

/// `text` with the bench's offset: a point typed at (`x`, `y`) of the drawing, its third number as written.
pub(super) fn at(x: f64, y: f64, z: &str) -> String {
    format!("{},{},{z}", common::E + x, common::N + y)
}

/// The project's work set (its axes: Harita's Y,X, Yol's X,Y; docs/adr/9407 decision 36).
fn worked(b: &mut Bench, work: kentos_commands::CadWork) {
    let mut settings = b.doc.settings().clone();
    settings.workspace = Some(kentos_commands::Workspace::Cad);
    settings.cad_work = Some(work);
    b.doc.set_settings(settings);
}

/// A point typed with a third number, `Y,X,Z` (plan/geometri.md GM-42): with Z ile çiz on, the vertex takes that Z;
/// with semicolons a comma is a decimal mark; a space separates too; the Z may be negative or carry its unit. A
/// point typed with two numbers takes the working elevation, as before.
#[test]
fn a_point_typed_with_a_z_takes_it() {
    let mut b = bench(&[]);
    b.memory.draw_z = true;
    b.start("line");
    assert!(b.type_text(&at(0.0, 0.0, "8.5")));
    assert!(b.type_text(&format!("{} {} -1.25", common::E + 20.0, common::N)));
    let line = newest_line(&b);
    assert_eq!((rel(line.a), rel(line.b)), ([0.0, 0.0], [20.0, 0.0]));
    assert_eq!((line.za, line.zb), (Some(8.5), Some(-1.25)));
    b.start("polyline");
    assert!(b.type_text(&format!("{};{};12,5", common::E, common::N + 40.0)));
    assert!(b.type_text(&at(10.0, 40.0, "250cm")));
    assert!(b.type_text(&format!("{},{}", common::E + 20.0, common::N + 40.0)));
    b.confirm();
    assert_eq!(
        newest_path(&b),
        (
            vec![[0.0, 40.0], [10.0, 40.0], [20.0, 40.0]],
            Some(vec![Some(12.5), Some(2.5), Some(LEVEL)])
        )
    );
}

/// Where the Z is not taken, the point is not given and the reason is said, in the project's axes: Z ile çiz off
/// (Harita's Y,X, Yol's X,Y), a relative point, a data layer whose column has no Z, a program without the choice
/// (Mimari). A data layer whose column has Z takes it.
#[test]
fn where_a_typed_z_is_not_taken_the_reason_is_said() {
    let refused = |b: &mut Bench, text: &str| -> String {
        let before = b.points();
        assert!(b.type_text(text), "{text}");
        assert_eq!(b.points(), before, "{text}: no point given");
        assert_eq!(b.last_level(), Some(Level::Warn), "{text}");
        b.last_text().expect("a reason").to_owned()
    };
    for (work, axes) in [
        (kentos_commands::CadWork::Map, "Y,X"),
        (kentos_commands::CadWork::Road, "X,Y"),
    ] {
        let mut b = bench(&[]);
        worked(&mut b, work);
        b.start("line");
        assert_eq!(
            refused(&mut b, &at(0.0, 0.0, "8.5")),
            format!(
                "Z ile çiz kapalı: yazılan Z alınmaz. Z'yi almak için Z ile çiz'i açın (Z) ya da noktayı {axes} olarak yazın."
            )
        );
        b.memory.draw_z = true;
        b.start("polyline");
        assert!(b.type_text(&at(0.0, 0.0, "8.5")));
        let rel_axes = axes.replace("Y,X", "dY,dX").replace("X,Y", "dX,dY");
        assert_eq!(
            refused(&mut b, "@1,2,3"),
            format!(
                "Göreli girişte Z yazılmaz: köşenin Z'sini {axes},Z ile mutlak yazın ya da @{rel_axes} ile göreli yazın."
            )
        );
    }
    let mut b = bench_on(&data_layer(false), &[]);
    b.doc.start_editing("yollar").expect("editable");
    b.memory.draw_z = true;
    b.start("line");
    assert_eq!(
        refused(&mut b, &at(0.0, 0.0, "8.5")),
        "Etkin katmanın geometri sütunu Z almaz: yazılan Z alınmaz. Noktayı Y,X olarak yazın ya da Z'li bir katmana çizin."
    );
    let mut b = bench_on(&data_layer(true), &[]);
    b.doc.start_editing("yollar").expect("editable");
    b.start("line");
    assert!(b.type_text(&at(0.0, 0.0, "8.5")));
    assert!(b.type_text(&at(20.0, 0.0, "9")));
    assert_eq!(
        (newest_line(&b).za, newest_line(&b).zb),
        (Some(8.5), Some(9.0))
    );
    let mut b = bench(&[ToolOption::DrawZ]);
    worked(&mut b, kentos_commands::CadWork::Architecture);
    b.memory.draw_z = true;
    b.start("line");
    assert_eq!(
        refused(&mut b, &at(0.0, 0.0, "8.5")),
        "Burada yeni nesnelerin Z'si yazılmaz (Z'yi katın kotu ya da veri katmanının sütunu verir): noktayı X,Y olarak yazın."
    );
}
