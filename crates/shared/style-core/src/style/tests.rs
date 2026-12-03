//! The style engine's own rules: units, marker places, waves, the inside
//! point of an area, renderers and the layer build (batches, levels,
//! dimension hairlines). The frozen answers of random symbols and layers
//! are held in `tests/style.rs` (fixtures/style/v1/cases.json).

use kentos_geometry_core::coords::Coords;
use std::collections::HashMap;

use kentos_geometry_core::Vec2;
use kentos_geometry_core::api::json::Json;
use kentos_geometry_core::entity::{PointPart, Shape};
use kentos_geometry_core::store::Store;
use kentos_num::{PI, cos, maximum, minimum, sin};

use super::batch::Batches;
use super::build::{
    LayerObjects, MODE_DIMENSION, MODE_RENDERER, MODE_SET, Program, build_layer, compile_one,
    styled_parts,
};
use super::compile::{Env, Geom, to_drawn, to_world};
use super::model::Unit;
use super::place::{
    MAX_MARKERS_PER_PATH, MAX_WAVES_PER_PATH, PlaceGroup, WaveSpec, interior_point, place_along,
    place_along_counted, wave_paths, wave_paths_counted,
};
use super::prim::PrimUnit;

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

fn square(s: f64) -> Vec<Vec2> {
    vec![v(0.0, 0.0), v(s, 0.0), v(s, s), v(0.0, s)]
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn units_turn_paper_mm_into_metres_and_keep_px_for_drawn_sizes() {
    let aspects = HashMap::new();
    let env = |plot_scale| Env {
        plot_scale,
        aspects: &aspects,
        screen: false,
        screen_widths: false,
        cad_phase: false,
        moment: None,
    };
    assert_eq!(to_world(1.0, Unit::Mm, &env(1000.0)), 1.0);
    assert_eq!(to_world(2.0, Unit::Mm, &env(500.0)), 1.0);
    assert_eq!(to_world(3.0, Unit::M, &env(1000.0)), 3.0);
    assert!(close(to_world(96.0, Unit::Px, &env(1000.0)), 25.4));
    assert_eq!(to_drawn(4.0, Unit::Px, &env(1000.0)), (4.0, PrimUnit::Px));
    assert_eq!(
        to_drawn(0.5, Unit::Mm, &env(2000.0)),
        (1.0, PrimUnit::World)
    );
}

#[test]
fn screen_sized_symbols_draw_paper_mm_as_px_and_keep_placement_in_metres() {
    let aspects = HashMap::new();
    let env = Env {
        plot_scale: 2000.0,
        aspects: &aspects,
        screen: true,
        screen_widths: false,
        cad_phase: false,
        moment: None,
    };
    // Drawn sizes: 25.4 mm is 96 px whatever the scale, so zooming does not change them.
    let (w, u) = to_drawn(25.4, Unit::Mm, &env);
    assert!(close(w, 96.0) && u == PrimUnit::Px);
    assert_eq!(to_drawn(4.0, Unit::Px, &env), (4.0, PrimUnit::Px));
    // Map units stay metres; placing lengths follow the view's scale.
    assert_eq!(to_drawn(3.0, Unit::M, &env), (3.0, PrimUnit::World));
    assert_eq!(to_world(1.0, Unit::Mm, &env), 2.0);
}

/// docs/adr/9115: a data layer's lines on the model screen keep their paper width at every scale: a stroke's paper mm
/// (its width and dashes) go to the shader in px; a width in metres stays on the ground, and without the flag a paper
/// width thins with the world as before.
#[test]
fn a_data_layers_line_widths_on_the_model_screen_are_drawn_in_px() {
    use super::compile::{Values, stroke_style};
    use super::model::{Base, Dd, SimpleLine};
    struct Nothing;
    impl Values for Nothing {
        fn number(&self, _: usize) -> Option<f64> {
            None
        }
        fn text(&self, _: usize) -> Option<String> {
            None
        }
        fn truth(&self, _: usize) -> Option<bool> {
            None
        }
    }
    let line = |unit: Unit, width: f64| SimpleLine {
        base: Base {
            enabled: None,
            opacity: None,
            unit,
            effects: None,
        },
        color: Some(Dd::Fixed("#C0392B".into())),
        width: Some(Dd::Fixed(width)),
        dash: Some(vec![2.0, 1.0]),
        dash_offset: None,
        line_type_loss: None,
        cad_marks: None,
        cap: None,
        join: None,
        offset: None,
        rings: None,
        wave: None,
        blur: None,
        shift: None,
    };
    let aspects = HashMap::new();
    let env = |screen_widths| Env {
        plot_scale: 1000.0,
        aspects: &aspects,
        screen: false,
        screen_widths,
        cad_phase: false,
        moment: None,
    };
    // 0.7 mm: 2.65 px whatever the scale; its dashes too.
    let st = stroke_style(&line(Unit::Mm, 0.7), 0.0, &Nothing, &env(true)).expect("a stroke");
    assert!(
        close(st.width, 0.7 / super::compile::MM_PER_PX) && st.unit == PrimUnit::Px,
        "{} {:?}",
        st.width,
        st.unit
    );
    let dash = st.dash.expect("dashes");
    assert!(
        close(dash[0], 2.0 / super::compile::MM_PER_PX)
            && close(dash[1], 1.0 / super::compile::MM_PER_PX)
    );
    // A width on the ground stays in metres.
    let st = stroke_style(&line(Unit::M, 0.7), 0.0, &Nothing, &env(true)).expect("a stroke");
    assert!(close(st.width, 0.7) && st.unit == PrimUnit::World);
    // Without the flag (a drawing layer, a sheet): paper mm in the world, 0.7 m at 1:1000.
    let st = stroke_style(&line(Unit::Mm, 0.7), 0.0, &Nothing, &env(false)).expect("a stroke");
    assert!(close(st.width, 0.7) && st.unit == PrimUnit::World);
}

#[test]
fn places_markers_at_intervals_vertices_ends_and_centres() {
    let path = [v(0.0, 0.0), v(10.0, 0.0), v(10.0, 10.0)];
    let at = |p: Vec<super::place::Placed>| p.iter().map(|q| (q.at.x, q.at.y)).collect::<Vec<_>>();
    assert_eq!(
        at(place_along(&path, false, "interval", 5.0, 0.0, None, 0.0)),
        [
            (0.0, 0.0),
            (5.0, 0.0),
            (10.0, 0.0),
            (10.0, 5.0),
            (10.0, 10.0)
        ]
    );
    let shifted: Vec<f64> = place_along(&path, false, "interval", 5.0, 2.5, None, 0.0)
        .iter()
        .map(|p| p.at.x + p.at.y)
        .collect();
    assert_eq!(shifted, [2.5, 7.5, 12.5, 17.5]);
    // A closed square does not repeat its start.
    assert_eq!(
        place_along(&square(10.0), true, "interval", 10.0, 0.0, None, 0.0).len(),
        4
    );
    let corners = place_along(&path, false, "vertex", 0.0, 0.0, None, 0.0);
    assert_eq!(corners.len(), 3);
    assert!(close(corners[1].angle, PI / 4.0));
    assert_eq!(
        at(place_along(
            &path,
            false,
            "innerVertex",
            0.0,
            0.0,
            None,
            0.0
        )),
        [(10.0, 0.0)]
    );
    assert_eq!(
        at(place_along(&path, false, "center", 0.0, 0.0, None, 0.0)),
        [(10.0, 0.0)]
    );
    assert_eq!(
        at(place_along(
            &path,
            false,
            "segmentCenter",
            0.0,
            0.0,
            None,
            0.0
        )),
        [(5.0, 0.0), (10.0, 5.0)]
    );
    assert!(close(
        place_along(&path, false, "last", 0.0, 0.0, None, 0.0)[0].angle,
        PI / 2.0
    ));
    // No interval, or NaN: nothing; a tiny one stops at the cap.
    assert!(place_along(&path, false, "interval", 0.0, 0.0, None, 0.0).is_empty());
    assert!(place_along(&path, false, "interval", f64::NAN, 0.0, None, 0.0).is_empty());
    assert_eq!(
        place_along(&path, false, "interval", 1e-9, 0.0, None, 0.0).len(),
        MAX_MARKERS_PER_PATH
    );
    // A single point is a place facing east; an empty path none.
    assert_eq!(
        at(place_along(
            &[v(3.0, 4.0)],
            false,
            "interval",
            5.0,
            0.0,
            None,
            0.0
        )),
        [(3.0, 4.0)]
    );
    assert!(place_along(&[], false, "first", 0.0, 0.0, None, 0.0).is_empty());
}

#[test]
fn groups_wrap_on_closed_paths_and_are_cut_at_open_ends() {
    let group = Some(PlaceGroup {
        count: 3.0,
        spacing: 1.0,
    });
    let closed: Vec<(f64, f64)> = place_along(&square(10.0), true, "first", 0.0, 0.0, group, 0.0)
        .iter()
        .map(|p| (p.at.x, p.at.y))
        .collect();
    assert_eq!(closed, [(0.0, 1.0), (0.0, 0.0), (1.0, 0.0)]);
    let open: Vec<f64> = place_along(
        &[v(0.0, 0.0), v(10.0, 0.0)],
        false,
        "first",
        0.0,
        0.0,
        group,
        0.0,
    )
    .iter()
    .map(|p| p.at.x)
    .collect();
    assert_eq!(open, [0.0, 1.0]);
}

#[test]
fn keeps_codes_clear_of_sharp_corners_only() {
    // 16 places round a 20 m square, 4 on its corners; a place exactly `clear` from a corner stays.
    let sq = square(20.0);
    assert_eq!(
        place_along(&sq, true, "interval", 5.0, 0.0, None, 0.0).len(),
        16
    );
    assert_eq!(
        place_along(&sq, true, "interval", 5.0, 0.0, None, 1.0).len(),
        12
    );
    assert_eq!(
        place_along(&sq, true, "interval", 5.0, 0.0, None, 5.0).len(),
        12
    );
    assert_eq!(
        place_along(&sq, true, "interval", 5.0, 0.0, None, 5.5).len(),
        4
    );
    // Gentle 15° turns are not corners.
    let ring: Vec<Vec2> = (0..24)
        .map(|i| {
            let a = f64::from(i) * PI / 12.0;
            v(20.0 * cos(a), 20.0 * sin(a))
        })
        .collect();
    let plain = place_along(&ring, true, "interval", 5.0, 0.0, None, 0.0).len();
    assert_eq!(
        place_along(&ring, true, "interval", 5.0, 0.0, None, 5.0).len(),
        plain
    );
}

/// plan/render.md RM-11: a path's markers past the old 50 000 are drawn; past the limit each one is drawn or counted,
/// none left out unseen.
#[test]
fn a_long_line_keeps_every_marker_and_counts_those_past_the_limit() {
    // A 60 km line of 1 m ticks: 60 001 places. The old limit drew 50 000 and lost the last 10 km.
    let (placed, left) = place_along_counted(
        &[v(0.0, 0.0), v(60_000.0, 0.0)],
        false,
        "interval",
        1.0,
        0.0,
        None,
        0.0,
    );
    assert_eq!((placed.len(), left), (60_001, 0));
    assert!(close(placed[60_000].at.x, 60_000.0));
    // Past the limit: the first places drawn, the rest counted.
    let (placed, left) = place_along_counted(
        &[v(0.0, 0.0), v(1_500_000.0, 0.0)],
        false,
        "interval",
        1.0,
        0.0,
        None,
        0.0,
    );
    assert_eq!(placed.len(), MAX_MARKERS_PER_PATH);
    assert_eq!(placed.len() as u64 + left, 1_500_001);
    assert!(close(placed[MAX_MARKERS_PER_PATH - 1].at.x, 999_999.0));
    // Groups of three on a ring of 400 000 places: 1 200 000 markers, the limit's worth drawn.
    let group = Some(PlaceGroup {
        count: 3.0,
        spacing: 0.1,
    });
    let (placed, left) =
        place_along_counted(&square(100_000.0), true, "interval", 1.0, 0.0, group, 0.0);
    assert_eq!((placed.len(), left), (MAX_MARKERS_PER_PATH, 200_000));
}

/// As markers, waves past their limit are counted (RM-11): 120 000 fit, 50 000 drawn.
#[test]
fn waves_past_their_limit_are_counted() {
    let path = [v(0.0, 0.0), v(600_000.0, 0.0)];
    let (pieces, left) = wave_paths_counted(&path, false, &wave("sine", 5.0, 5.0, false, None));
    assert_eq!((pieces.len(), left), (MAX_WAVES_PER_PATH, 70_000));
    let (_, left) = wave_paths_counted(
        &[v(0.0, 0.0), v(20.0, 0.0)],
        false,
        &wave("sine", 5.0, 5.0, true, None),
    );
    assert_eq!(left, 0);
}

/// A layer's build says what its paths left out (RM-11): every marker of every style, and the waves.
#[test]
fn a_layer_build_says_the_markers_and_waves_its_paths_left_out() {
    let ticks = r##"{"type":"line","layers":[{"id":"t","type":"markerLine","unit":"m","placement":"interval","interval":1,
        "marker":{"type":"marker","layers":[
            {"id":"a","type":"shape","shape":"circle","size":0.5,"fill":"#FF0000"},
            {"id":"b","type":"shape","shape":"square","size":0.3,"fill":"#0000FF"}]}}]}"##;
    let waves = r##"{"type":"line","layers":[{"id":"w","type":"simpleLine","color":"#0000FF","width":0.3,
        "wave":{"shape":"sine","length":5,"amplitude":1,"connect":false}}]}"##;
    let p = format!(
        r##"{{"symbols":{{}},"renderer":null,"sets":[{{"line":{ticks}}},{{"line":{waves}}}],"refs":[],"colors":["#FF0000"],"assets":{{}}}}"##
    );
    let out = build_out(
        &p,
        &[
            line((0.0, 0.0), (1_000_100.0, 0.0), &[], [MODE_SET, 0, 0, 0]),
            line((0.0, 0.0), (600_000.0, 0.0), &[], [MODE_SET, 1, 0, 0]),
        ],
        v(0.0, 0.0),
        &[],
    );
    // 1 000 101 places, the limit's drawn: 101 left of each of the two markers.
    assert_eq!(out.markers_left, 202);
    // Waves of 5 mm on paper, 5 m at 1:1000: 120 000 fit, 50 000 drawn.
    assert_eq!(out.waves_left, 70_000);
    assert_eq!(out.dropped, 0);
}

fn wave(
    shape: &str,
    length: f64,
    spacing: f64,
    connect: bool,
    offset_along: Option<f64>,
) -> WaveSpec {
    WaveSpec {
        shape: shape.into(),
        length,
        amplitude: 1.0,
        spacing,
        connect,
        offset_along,
    }
}

#[test]
fn lays_sine_waves_along_a_path_connected_or_as_dashes() {
    let path = [v(0.0, 0.0), v(20.0, 0.0)];
    let joined = wave_paths(&path, false, &wave("sine", 5.0, 5.0, true, None));
    assert_eq!(joined.len(), 1);
    let pts = &joined[0];
    assert_eq!(pts[0], v(0.0, 0.0));
    assert_eq!(pts[pts.len() - 1], v(20.0, 0.0));
    // A quarter of the first wave is its crest, one amplitude to the left.
    let top = pts.iter().map(|p| p.y).fold(f64::MIN, maximum);
    let bottom = pts.iter().map(|p| p.y).fold(f64::MAX, minimum);
    assert!(close(top, 1.0) && close(bottom, -1.0));
    // Two 7-unit repeats fit in 20; each wave is its own piece, centred on the path.
    let dashed = wave_paths(&path, false, &wave("sine", 5.0, 7.0, false, None));
    assert_eq!(dashed.len(), 2);
    assert!(close(dashed[0][0].x, 4.0));
    assert!(close(dashed[1][dashed[1].len() - 1].x, 16.0));
}

#[test]
fn anchors_waves_at_the_path_start_so_markers_stay_in_step() {
    let path = [v(0.0, 0.0), v(20.0, 0.0)];
    let waves = wave_paths(&path, false, &wave("sine", 4.0, 5.0, false, Some(1.0)));
    let starts: Vec<f64> = waves.iter().map(|w| w[0].x).collect();
    assert_eq!(starts.len(), 4);
    for (s, want) in starts.iter().zip([1.0, 6.0, 11.0, 16.0]) {
        assert!(close(*s, want));
    }
    assert!(close(waves[3][waves[3].len() - 1].x, 20.0));
    // A closed square wraps the anchor into the first repeat.
    let ring = wave_paths(
        &square(10.0),
        true,
        &wave("sine", 4.0, 5.0, false, Some(11.0)),
    );
    assert_eq!(ring.len(), 8);
    assert!(close(ring[0][0].x, 1.0));
    // No wave length: the path as it is.
    assert_eq!(
        wave_paths(&path, false, &wave("sine", 0.0, 5.0, true, None)),
        vec![path.to_vec()]
    );
}

#[test]
fn finds_a_point_inside_any_area_never_in_a_hole() {
    assert_eq!(interior_point(&[square(10.0)]), Some(v(5.0, 5.0)));
    let u = vec![
        v(0.0, 0.0),
        v(30.0, 0.0),
        v(30.0, 30.0),
        v(20.0, 30.0),
        v(20.0, 10.0),
        v(10.0, 10.0),
        v(10.0, 30.0),
        v(0.0, 30.0),
    ];
    let p = interior_point(&[u]).expect("inside point");
    let in_u = (p.y < 10.0 && p.x > 0.0 && p.x < 30.0)
        || (p.x < 10.0 && p.x > 0.0)
        || (p.x > 20.0 && p.x < 30.0);
    assert!(in_u);
    let donut = interior_point(&[
        square(10.0),
        vec![v(3.0, 3.0), v(3.0, 7.0), v(7.0, 7.0), v(7.0, 3.0)],
    ])
    .expect("inside point");
    assert!(!(donut.x > 3.0 && donut.x < 7.0 && donut.y > 3.0 && donut.y < 7.0));
    assert_eq!(interior_point(&[]), None);
}

// ── Layers ─────────────────────────────────────────────────────────────

/// One object of a layer build: its geometry, attributes and how it is drawn (mode, set or symbol, simple set, colour).
struct Obj {
    shape: Shape,
    attrs: &'static [(&'static str, &'static str)],
    how: [i32; 4],
}

fn line(
    a: (f64, f64),
    b: (f64, f64),
    attrs: &'static [(&'static str, &'static str)],
    how: [i32; 4],
) -> Obj {
    Obj {
        shape: Shape::Line {
            a: v(a.0, a.1),
            b: v(b.0, b.1),
            za: None,
            zb: None,
        },
        attrs,
        how,
    }
}

/// Builds a layer as the page does: the store, the program and the table of the fields its expressions read.
fn build(program: &str, objects: &[Obj], origin: Vec2) -> (Vec<Json>, Vec<f32>) {
    build_banded(program, objects, origin, &[])
}

/// As `build`, the objects in the draw order bands given (docs/adr/0260 §3).
fn build_banded(
    program: &str,
    objects: &[Obj],
    origin: Vec2,
    bands: &[i32],
) -> (Vec<Json>, Vec<f32>) {
    let out = build_out(program, objects, origin, bands);
    let Json::Arr(batches) = Json::parse(&out.json).expect("json") else {
        panic!("not an array: {}", out.json);
    };
    (batches, out.data)
}

/// As `build_banded`, the build's whole answer.
fn build_out(program: &str, objects: &[Obj], origin: Vec2, bands: &[i32]) -> Batches {
    let program = Program::read(program).expect("program");
    let mut store = Store::new();
    let mut ids = Vec::new();
    let mut how = Vec::new();
    let mut texts = String::new();
    let mut lens = Vec::new();
    let mut numbers = Vec::new();
    for (i, o) in objects.iter().enumerate() {
        let id = (i + 1) as f64;
        store.put(id, "k", false, o.shape.clone());
        ids.push(id);
        how.extend_from_slice(&o.how);
        for f in &program.fields {
            match o.attrs.iter().find(|(k, _)| k == f) {
                Some((_, value)) => {
                    texts.push_str(value);
                    lens.push(value.encode_utf16().count() as i32);
                }
                None => lens.push(-1),
            }
        }
        assert!(
            !program.needs.label
                && !program.needs.layer
                && !program.needs.kind
                && !program.needs.vertices
        );
        if program.needs.id {
            numbers.push(id);
        }
    }
    let objects = LayerObjects {
        ids: &ids,
        objects: &how,
        texts: &texts,
        text_lens: &lens,
        numbers: &numbers,
        pieces: &[],
        bands,
    };
    build_layer(&store, &program, &objects, None, origin, 1000.0, false).expect("build")
}

fn text(v: &Json) -> &str {
    match v {
        Json::Str(s) => s,
        _ => "",
    }
}

fn number(v: &Json) -> Option<f64> {
    match v {
        Json::Num(x) => Some(*x),
        _ => None,
    }
}

const RED: &str =
    r##"{"type":"line","layers":[{"id":"r","type":"simpleLine","color":"#FF0000","width":0.3}]}"##;
const BLUE: &str =
    r##"{"type":"line","layers":[{"id":"b","type":"simpleLine","color":"#0000FF","width":0.3}]}"##;

/// The stroke batches' colours and scale ranges, in draw order.
fn strokes(batches: &[Json]) -> Vec<(String, Option<f64>, Option<f64>)> {
    batches
        .iter()
        .filter(|b| text(b.get("kind")) == "stroke")
        .map(|b| {
            (
                text(b.get("style").get("color")).to_string(),
                number(b.get("minScale")),
                number(b.get("maxScale")),
            )
        })
        .collect()
}

fn program(renderer: &str) -> String {
    format!(
        r##"{{"symbols":{{}},"renderer":{renderer},"sets":[],"refs":[],"colors":["#000000"],"assets":{{}}}}"##
    )
}

#[test]
fn categorized_graduated_and_single_renderers() {
    let cat = program(&format!(
        r#"{{"type":"categorized","expr":"Tur","categories":[{{"value":"yol","label":"Yol","symbols":{{"line":{RED}}}}}],"other":{{"line":{BLUE}}}}}"#
    ));
    let draw = |p: &str, attrs: &'static [(&'static str, &'static str)]| {
        strokes(
            &build(
                p,
                &[line(
                    (0.0, 0.0),
                    (1.0, 0.0),
                    attrs,
                    [MODE_RENDERER, 0, -1, 0],
                )],
                v(0.0, 0.0),
            )
            .0,
        )
    };
    assert_eq!(
        draw(&cat, &[("Tur", "yol")]),
        [("#FF0000".into(), None, None)]
    );
    assert_eq!(
        draw(&cat, &[("Tur", "dere")]),
        [("#0000FF".into(), None, None)]
    );
    // A switched-off category draws its objects with nothing, not with the
    // others; a later category of the same value does not take them either.
    let off = program(&format!(
        r#"{{"type":"categorized","expr":"Tur","categories":[{{"value":"yol","label":"Yol","symbols":{{"line":{RED}}},"enabled":false}},{{"value":"yol","label":"Yol 2","symbols":{{"line":{RED}}}}}],"other":{{"line":{BLUE}}}}}"#
    ));
    assert_eq!(draw(&off, &[("Tur", "yol")]), []);
    assert_eq!(
        draw(&off, &[("Tur", "dere")]),
        [("#0000FF".into(), None, None)]
    );
    // 10 is in the last class: its max is included.
    let grad = program(&format!(
        r#"{{"type":"graduated","expr":"$uzunluk * 10","classes":[{{"min":0,"max":5,"label":"kısa","symbols":{{"line":{RED}}}}},{{"min":5,"max":10,"label":"uzun","symbols":{{"line":{BLUE}}}}}]}}"#
    ));
    assert_eq!(draw(&grad, &[]), [("#0000FF".into(), None, None)]);
    // Switched off in the layer tree (docs/adr/9105 §3): the class keeps its object and draws nothing, the class
    // before it does not take it.
    let grad_off = program(&format!(
        r#"{{"type":"graduated","expr":"$uzunluk * 10","classes":[{{"min":0,"max":5,"label":"kısa","symbols":{{"line":{RED}}}}},{{"min":5,"max":10,"label":"uzun","symbols":{{"line":{BLUE}}},"enabled":false}}]}}"#
    ));
    assert_eq!(draw(&grad_off, &[]), []);
    // “Diğer değerler” switched off: a value no category holds draws nothing; a category's value still draws.
    let other_off = program(&format!(
        r#"{{"type":"categorized","expr":"Tur","categories":[{{"value":"yol","label":"Yol","symbols":{{"line":{RED}}}}}],"other":{{"line":{BLUE}}},"otherEnabled":false}}"#
    ));
    assert_eq!(draw(&other_off, &[("Tur", "dere")]), []);
    assert_eq!(
        draw(&other_off, &[("Tur", "yol")]),
        [("#FF0000".into(), None, None)]
    );
    let single = program(&format!(
        r#"{{"type":"single","symbols":{{"line":{RED}}}}}"#
    ));
    assert_eq!(draw(&single, &[]).len(), 1);
}

#[test]
fn rules_draw_every_match_narrow_scales_and_catch_the_rest() {
    let rules = program(&format!(
        r#"{{"type":"rules","rules":[
            {{"id":"1","label":"Anayol","filter":"Tur = 'ana'","symbols":{{"line":{RED}}},"maxScale":5000,"children":[{{"id":"1a","label":"Yakın","minScale":100,"maxScale":2000,"symbols":{{"line":{BLUE}}}}}]}},
            {{"id":"2","label":"Hepsi","symbols":{{"line":{BLUE}}}}},
            {{"id":"3","label":"Diğer","isElse":true,"symbols":{{"line":{RED}}}}}]}}"#
    ));
    let (batches, _) = build(
        &rules,
        &[line(
            (0.0, 0.0),
            (1.0, 0.0),
            &[("Tur", "ana")],
            [MODE_RENDERER, 0, -1, 0],
        )],
        v(0.0, 0.0),
    );
    assert_eq!(
        strokes(&batches),
        [
            ("#FF0000".into(), None, Some(5000.0)),
            ("#0000FF".into(), Some(100.0), Some(2000.0)),
            ("#0000FF".into(), None, None)
        ]
    );
    let else_only = program(&format!(
        r#"{{"type":"rules","rules":[{{"id":"x","label":"x","filter":"yanlış","symbols":{{"line":{BLUE}}}}},{{"id":"y","label":"y","isElse":true,"symbols":{{"line":{RED}}}}}]}}"#
    ));
    let (batches, _) = build(
        &else_only,
        &[line((0.0, 0.0), (1.0, 0.0), &[], [MODE_RENDERER, 0, -1, 0])],
        v(0.0, 0.0),
    );
    assert_eq!(strokes(&batches), [("#FF0000".into(), None, None)]);
}

#[test]
fn a_rule_calls_an_extensions_function_answered_without_waiting() {
    // docs/adr/8057 §8: a rule's condition calls an extension's function; the host answers what it has at once and
    // an answer it does not have yet is empty (the rule draws nothing, the else rule takes the object); built again
    // after the answers came, the rule takes it. Without the function registered the condition does not compile.
    use crate::expr::external::{Arg, ExternalCalls, ExternalDef};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    const NAME: &str = "ext.tr.ornek.imar-denetim.ada-parsel";
    struct Host(AtomicBool);
    impl ExternalCalls for Host {
        fn call(&self, name: &str, rows: &[Vec<Arg>]) -> Vec<Arg> {
            assert_eq!(name, NAME);
            rows.iter()
                .map(|r| match (&r[0], &r[1], self.0.load(Ordering::Relaxed)) {
                    (Arg::Text(a), Arg::Text(p), true) => Arg::Text(format!("{a}/{p}")),
                    _ => Arg::Null,
                })
                .collect()
        }
    }
    let rules = program(&format!(
        r#"{{"type":"rules","rules":[
            {{"id":"1","label":"101/2","filter":"{NAME}(ada, parsel) = '101/2'","symbols":{{"line":{RED}}}}},
            {{"id":"2","label":"Diğer","isElse":true,"symbols":{{"line":{BLUE}}}}}]}}"#
    ));
    let host = Arc::new(Host(AtomicBool::new(false)));
    super::externals::set_externals(
        vec![ExternalDef {
            name: NAME.into(),
            description: "Ada/parsel".into(),
            refused: None,
        }],
        host.clone(),
    );
    let draw = || {
        strokes(
            &build(
                &rules,
                &[line(
                    (0.0, 0.0),
                    (1.0, 0.0),
                    &[("ada", "101"), ("parsel", "2")],
                    [MODE_RENDERER, 0, -1, 0],
                )],
                v(0.0, 0.0),
            )
            .0,
        )
    };
    assert_eq!(
        draw(),
        [("#0000FF".into(), None, None)],
        "not answered yet: the else rule"
    );
    host.0.store(true, Ordering::Relaxed);
    super::externals::answers_changed();
    assert_eq!(
        draw(),
        [("#FF0000".into(), None, None)],
        "answered: the rule"
    );
}

#[test]
fn equal_styles_share_a_batch_of_origin_relative_segments() {
    let p = format!(
        r##"{{"symbols":{{}},"renderer":null,"sets":[{{"line":{RED}}}],"refs":[],"colors":["#FF0000"],"assets":{{}}}}"##
    );
    let objects = [
        line(
            (486010.0, 4420010.0),
            (486020.0, 4420010.0),
            &[],
            [MODE_SET, 0, 0, 0],
        ),
        line(
            (486020.0, 4420010.0),
            (486020.0, 4420030.0),
            &[],
            [MODE_SET, 0, 0, 0],
        ),
    ];
    let (batches, data) = build(&p, &objects, v(486000.0, 4420000.0));
    assert_eq!(batches.len(), 1);
    let b = &batches[0];
    // Six numbers a segment: its ends from the origin, the distance so far and which ends are the path's.
    assert_eq!(number(b.get("len")), Some(12.0));
    assert_eq!(&data[..6], &[10.0, 10.0, 20.0, 10.0, 0.0, 3.0]);
    assert_eq!(&data[6..], &[20.0, 10.0, 20.0, 30.0, 0.0, 3.0]);
    let Json::Arr(bounds) = b.get("bounds") else {
        panic!("bounds")
    };
    assert_eq!(
        bounds.iter().filter_map(number).collect::<Vec<_>>(),
        [10.0, 10.0, 20.0, 30.0]
    );
}

/// A line type's pattern runs on along a polyline as a continuous pattern (docs/adr/0313 §4): each segment carries
/// the distance from the path's start, the same number the desktop's, the web's and the plot's dashes start from,
/// so a dash cut at a vertex goes on past it; a closed line's closing edge goes on from its last.
#[test]
fn a_pattern_runs_on_along_a_path_past_its_vertices() {
    let p = format!(
        r##"{{"symbols":{{}},"renderer":null,"sets":[{{"line":{RED}}}],"refs":[],"colors":["#FF0000"],"assets":{{}}}}"##
    );
    let path = |closed: bool| Obj {
        shape: Shape::Polyline {
            pts: Coords::plane(vec![v(0.0, 0.0), v(3.0, 4.0), v(3.0, 10.0)]),
            bulges: None,
            holes: None,
            parts: None,
            closed,
            widths: None,
        },
        attrs: &[],
        how: [MODE_SET, 0, 0, 0],
    };
    let (_, data) = build(&p, &[path(false)], v(0.0, 0.0));
    let d: Vec<f32> = data.chunks(6).map(|s| s[4]).collect();
    assert_eq!(d, [0.0, 5.0]);
    // Only the path's own ends take the caps: 1 the start, 2 the end (the low two bits).
    let ends: Vec<u32> = data.chunks(6).map(|s| s[5] as u32 & 3).collect();
    assert_eq!(ends, [1, 2]);
    // docs/adr/9226: above them the joins' codes, the start's and the end's. The vertex at (3, 4) turns 36.87° left:
    // 210 steps of 1024 a half turn, code 1234, the first segment's end and the second's start.
    let meta: Vec<u32> = data.chunks(6).map(|s| s[5] as u32).collect();
    assert_eq!(meta, [1 + 8192 * 1234, 2 + 4 * 1234]);
    let (_, data) = build(&p, &[path(true)], v(0.0, 0.0));
    let d: Vec<f32> = data.chunks(6).map(|s| s[4]).collect();
    assert_eq!(d, [0.0, 5.0, 11.0]);
    // Closed, every vertex is a join, the closing one too; a join's code is the same in both its segments.
    let meta: Vec<u32> = data.chunks(6).map(|s| s[5] as u32).collect();
    let codes: Vec<[u32; 2]> = meta
        .iter()
        .map(|m| [(m >> 2) & 2047, (m >> 13) & 2047])
        .collect();
    assert!(meta.iter().all(|m| m & 3 == 0), "no caps: {meta:?}");
    for k in 0..3 {
        assert_ne!(codes[k][1], 0);
        assert_eq!(codes[k][1], codes[(k + 1) % 3][0], "join {k}");
    }
    // Left turns all round: 36.87°, 163.9° and 159.8°, a whole turn.
    let turns: u32 = codes.iter().map(|c| c[1] - 1024).sum();
    assert_eq!(turns, 2048);
}

#[test]
fn dimensions_keep_their_hairlines_at_every_scale() {
    // A rule with a scale range comes first; the dimension after it is not limited by that range.
    let rules = program(&format!(
        r#"{{"type":"rules","rules":[{{"id":"1","label":"Yakın","maxScale":500,"symbols":{{"line":{RED}}}}}]}}"#
    ));
    let dim = Obj {
        shape: Shape::Dimension {
            a: v(0.0, 0.0),
            b: v(10.0, 0.0),
            offset: 3.0,
            height: 1.0,
            text: None,
            style: None,
            angle: None,
            c: None,
            mask: None,
            za: None,
            zb: None,
            look: Default::default(),
        },
        attrs: &[],
        how: [MODE_DIMENSION, 0, -1, 0],
    };
    let (batches, _) = build(
        &rules,
        &[
            line((0.0, 0.0), (1.0, 0.0), &[], [MODE_RENDERER, 0, -1, 0]),
            dim,
        ],
        v(0.0, 0.0),
    );
    let s = strokes(&batches);
    assert_eq!(s.len(), 2);
    assert_eq!(s[0], ("#FF0000".into(), None, Some(500.0)));
    assert_eq!(s[1], ("#000000".into(), None, None));
}

/// A dimension's lines in its look's colours, weights and types (docs/adr/0205 §6): the extension lines
/// apart from the dimension line and its ticks; weights on paper at the plot scale, dashes too; with Kalınlık
/// off every one a hairline.
#[test]
fn a_dimension_draws_its_lines_as_its_look_names_them() {
    use kentos_geometry_core::geom::dimension::look::{Look, LookLines};
    let dim = |hairlines: bool| {
        let look = Look {
            lines: LookLines {
                dim_line_color: Some("#C0392B".into()),
                dim_line_weight: Some(0.35),
                dim_line_type: Some("dashed".into()),
                ext_color: Some("#7F8C8D".into()),
                ..Default::default()
            }
            .boxed(),
            ..Default::default()
        };
        let obj = Obj {
            shape: Shape::Dimension {
                a: v(0.0, 0.0),
                b: v(10.0, 0.0),
                offset: 3.0,
                height: 1.0,
                text: None,
                style: None,
                angle: None,
                c: None,
                mask: None,
                za: None,
                zb: None,
                look: Box::new(look),
            },
            attrs: &[],
            how: [MODE_DIMENSION, 0, -1, 0],
        };
        let p = format!(
            r##"{{"symbols":{{}},"renderer":null,"sets":[],"refs":[],"colors":["#000000"],"assets":{{}}{}}}"##,
            if hairlines {
                r#","hairlines":true"#
            } else {
                ""
            }
        );
        build(&p, &[obj], v(0.0, 0.0)).0
    };
    let batches = dim(false);
    let looks: Vec<(String, f64, String, bool)> = batches
        .iter()
        .filter(|b| text(b.get("kind")) == "stroke")
        .map(|b| {
            let st = b.get("style");
            (
                text(st.get("color")).to_string(),
                number(st.get("width")).unwrap_or(-1.0),
                text(st.get("unit")).to_string(),
                matches!(st.get("dash"), Json::Arr(_)),
            )
        })
        .collect();
    // The extension lines in their colour, hairlines; the dimension line 0.35 mm at 1:1000 (0.35 m), dashed.
    assert!(
        looks.contains(&("#7F8C8D".into(), 0.0, "px".into(), false)),
        "{looks:?}"
    );
    assert!(
        looks.contains(&("#C0392B".into(), 0.35, "world".into(), true)),
        "{looks:?}"
    );
    assert!(
        !looks.iter().any(|l| l.0 == "#000000"),
        "nothing in the object's colour: {looks:?}"
    );
    // Kalınlık off: the weight goes, the colours and the dashes stay.
    let thin = dim(true);
    assert!(
        thin.iter()
            .filter(|b| text(b.get("kind")) == "stroke")
            .all(|b| number(b.get("style").get("width")) == Some(0.0))
    );
}

#[test]
fn one_symbol_draws_nothing_on_text_and_dimensions() {
    let call = |entity: &str| {
        let input = format!(
            r#"{{"symbol":{RED},"entity":{entity},"layerName":"","kindLabel":"","vertices":null,"plotScale":1000,"assets":{{}}}}"#
        );
        compile_one(&Json::parse(&input).expect("input")).expect("compile")
    };
    let empty = r#"{"strokes":[],"fills":[],"markers":[]}"#;
    assert_eq!(
        call(
            r#"{"id":1,"layerId":"a","attrs":{},"kind":"dimension","a":{"x":0,"y":0},"b":{"x":10,"y":0},"offset":3,"height":1}"#
        ),
        empty
    );
    assert_eq!(
        call(
            r#"{"id":1,"layerId":"a","attrs":{},"kind":"text","p":{"x":0,"y":0},"text":"A","height":1,"rotation":0}"#
        ),
        empty
    );
    assert_ne!(
        call(
            r#"{"id":1,"layerId":"a","attrs":{},"kind":"line","a":{"x":0,"y":0},"b":{"x":10,"y":0}}"#
        ),
        empty
    );
}

/// A point stands for an area at the area's own point (an NCZ plan's legend mark, docs/adr/9218): a fill symbol on
/// it draws its centroid marks there and none of its fills; on an area the same symbol fills and marks the centroid.
#[test]
fn a_fill_symbol_on_a_point_draws_its_centroid_marks_there() {
    let symbol = r##"{"type":"fill","layers":[{"id":"f","type":"simpleFill","color":"#00A9E6"},{"id":"c","type":"centroidMarker","marker":{"type":"marker","layers":[{"id":"m","type":"shape","shape":"triangle","size":10.5,"fill":"paper","stroke":"ink","strokeWidth":0.3}]}}]}"##;
    let call = |entity: &str| {
        let input = format!(
            r#"{{"symbol":{symbol},"entity":{entity},"layerName":"","kindLabel":"","vertices":null,"plotScale":1000,"assets":{{}}}}"#
        );
        Json::parse(&compile_one(&Json::parse(&input).expect("input")).expect("compile"))
            .expect("output")
    };
    let point = call(r#"{"id":1,"layerId":"a","attrs":{},"kind":"point","p":{"x":12.5,"y":-4}}"#);
    let count = |out: &Json, key: &str| match out.get(key) {
        Json::Arr(items) => items.len(),
        _ => 0,
    };
    assert_eq!(
        (
            count(&point, "fills"),
            count(&point, "strokes"),
            count(&point, "markers")
        ),
        (0, 0, 1),
        "the mark alone"
    );
    let Json::Arr(marks) = point.get("markers") else {
        panic!("markers")
    };
    let at = marks[0].get("at");
    assert_eq!(
        (number(at.get("x")), number(at.get("y"))),
        (Some(12.5), Some(-4.0)),
        "at the point itself"
    );
    let area = call(
        r#"{"id":1,"layerId":"a","attrs":{},"kind":"polygon","pts":[{"x":0,"y":0},{"x":10,"y":0},{"x":10,"y":10},{"x":0,"y":10}]}"#,
    );
    assert_eq!(
        (count(&area, "fills"), count(&area, "markers")),
        (1, 1),
        "an area is filled and marked"
    );
}

/// A leader (docs/adr/0146 §5) through its set: its line and landing
/// stroked with the line symbol, its filled arrowhead with the fill symbol,
/// solid; an open arrowhead's sides are strokes, no fill.
#[test]
fn a_leader_strokes_its_lines_and_fills_its_arrowhead() {
    let p = format!(
        r##"{{"symbols":{{}},"renderer":null,"sets":[{{"line":{RED},"fill":{{"type":"fill","layers":[{{"id":"s","type":"simpleFill","color":"#FF0000"}}]}}}}],"refs":[],"colors":["#FF0000"],"assets":{{}}}}"##
    );
    let leader = |arrow: Option<&str>| Obj {
        shape: Shape::Leader {
            blocks: None,
            arms: None,
            pts: vec![v(0.0, 0.0), v(0.0, 4.0)],
            text: Some("Not".into()),
            height: 3.0,
            rotation: 0.0,
            arrow: arrow.map(str::to_owned),
            arrow_size: None,
            mask: None,
            z: None,
        },
        attrs: &[],
        how: [MODE_SET, 0, 0, 0],
    };
    let kinds = |batches: &[Json]| {
        batches
            .iter()
            .map(|b| text(b.get("kind")).to_owned())
            .collect::<Vec<_>>()
    };
    // Fills before lines; one stroke batch holds the line and the landing.
    let (filled, data) = build(&p, &[leader(None)], v(0.0, 0.0));
    assert_eq!(kinds(&filled), ["fill", "stroke"]);
    assert_eq!(text(filled[0].get("style").get("color")), "#FF0000");
    // The triangle: three corners, two numbers each.
    assert_eq!(number(filled[0].get("len")), Some(6.0));
    assert!(!data.is_empty());
    let (open, _) = build(&p, &[leader(Some("open"))], v(0.0, 0.0));
    assert_eq!(kinds(&open), ["stroke"]);
    assert_eq!(strokes(&open), [("#FF0000".into(), None, None)]);
}

/// Draw order bands (docs/adr/0260 §3): without them a layer's fills draw
/// under all its strokes; an object brought to the front gets its own band,
/// so its fill draws over the strokes of those behind it.
#[test]
fn an_object_brought_to_the_front_draws_its_fill_over_the_strokes_behind() {
    let p = format!(
        r##"{{"symbols":{{}},"renderer":null,"sets":[{{"line":{RED},"fill":{{"type":"fill","layers":[{{"id":"s","type":"simpleFill","color":"#FF0000"}}]}}}}],"refs":[],"colors":["#FF0000"],"assets":{{}}}}"##
    );
    let leader = |y: f64| Obj {
        shape: Shape::Leader {
            blocks: None,
            arms: None,
            pts: vec![v(0.0, y), v(0.0, y + 4.0)],
            text: None,
            height: 3.0,
            rotation: 0.0,
            arrow: None,
            arrow_size: None,
            mask: None,
            z: None,
        },
        attrs: &[],
        how: [MODE_SET, 0, 0, 0],
    };
    let kinds = |batches: &[Json]| {
        batches
            .iter()
            .map(|b| text(b.get("kind")).to_owned())
            .collect::<Vec<_>>()
    };
    let two = [leader(0.0), leader(10.0)];
    let (flat, _) = build_banded(&p, &two, v(0.0, 0.0), &[]);
    assert_eq!(kinds(&flat), ["fill", "stroke"]);
    let (same, _) = build_banded(&p, &two, v(0.0, 0.0), &[0, 0]);
    assert_eq!(kinds(&same), ["fill", "stroke"]);
    let (front, _) = build_banded(&p, &two, v(0.0, 0.0), &[2, 0]);
    assert_eq!(kinds(&front), ["fill", "stroke", "fill", "stroke"]);
    // The second band is the first object's: its arrowhead is at y = 0.
    let bounds = |b: &Json| match b.get("bounds") {
        Json::Arr(xs) => xs.get(1).and_then(number).unwrap_or(f64::NAN),
        _ => f64::NAN,
    };
    assert!(bounds(&front[2]) < 1.0 && bounds(&front[0]) > 9.0);
}

/// A multi-point object (docs/adr/0174) is drawn point by point with the
/// point symbol: its record's every point a marker, and through a layer's
/// marker set the same batches as its points one by one.
#[test]
fn a_multi_point_object_draws_every_point() {
    let pts = [v(0.0, 0.0), v(5.0, 1.0), v(9.0, -2.0)];
    let multi = Shape::Point {
        p: pts[0],
        z: None,
        parts: Some(
            pts[1..]
                .iter()
                .map(|&p| PointPart { p, z: Some(100.0) })
                .collect(),
        ),
    };
    let mut buf = Vec::new();
    let parts = styled_parts(&multi, None, &mut buf);
    assert_eq!(parts.len(), 3);
    for (g, p) in parts.iter().zip(pts) {
        assert!(matches!(g, Geom::Marker(q) if *q == p), "{g:?}");
    }
    let marker = r##"{"type":"marker","layers":[{"id":"m","type":"shape","shape":"circle","size":2,"fill":"#FF0000"}]}"##;
    let p = format!(
        r##"{{"symbols":{{}},"renderer":null,"sets":[{{"marker":{marker}}}],"refs":[],"colors":["#FF0000"],"assets":{{}}}}"##
    );
    let obj = |shape: Shape| Obj {
        shape,
        attrs: &[],
        how: [MODE_SET, 0, 0, 0],
    };
    let one = pts.map(|p| {
        obj(Shape::Point {
            p,
            z: None,
            parts: None,
        })
    });
    let (together, a) = build(&p, &[obj(multi)], v(0.0, 0.0));
    let (apart, b) = build(&p, &one, v(0.0, 0.0));
    assert!(!together.is_empty());
    assert_eq!(together, apart);
    assert_eq!(a, b);
}
