//! The core's JSON of the shapes whose points carry their Zs (docs/adr/9407 §5 and decision 16, plan/geometri.md
//! GM-26): each list of points is one (a path's vertices, a hole's, a part's; a line's or a dimension's two points; a
//! point's place with a multi-point's other points), the old fields beside the places are read and turned, never
//! written, and a list some of whose points have a `z` or a Z given twice is refused.

use kentos_geometry_core::api::json::{FromJson, Json, to_string};
use kentos_geometry_core::coords::{Coords, MIXED, TWICE, Z};
use kentos_geometry_core::entity::{Entity, Shape};

fn read(text: &str) -> Result<Entity, String> {
    Entity::from_json(&Json::parse(text).expect("JSON"))
}

/// Read, written and read again: the same entity; the writing.
fn written(text: &str) -> String {
    let e = read(text).expect("read");
    let w = to_string(&e);
    assert_eq!(read(&w).expect("read again"), e, "{w}");
    w
}

fn refused(text: &str, words: &str) {
    let e = read(text).expect_err("refused");
    assert!(e.contains(words), "{e}");
}

#[test]
fn a_paths_points_carry_its_zs() {
    let text = r#"{"kind":"polyline","pts":[{"x":0,"y":0,"z":100.5},{"x":1,"y":0,"z":null},{"x":2,"y":0,"z":102}]}"#;
    let Shape::Polyline { pts, .. } = read(text).expect("read").shape else {
        panic!("a polyline")
    };
    assert_eq!(pts.z(), &Z::Gaps(vec![Some(100.5), None, Some(102.0)]));
    assert_eq!(written(text), text);
    let plain = r#"{"kind":"polygon","pts":[{"x":0,"y":0},{"x":9,"y":0},{"x":0,"y":9}]}"#;
    assert_eq!(written(plain), plain);
    let each = Coords::each(vec![Default::default(); 2], vec![1.0, 2.0]).expect("one each");
    assert_eq!(
        to_string(&each),
        r#"[{"x":0,"y":0,"z":1},{"x":0,"y":0,"z":2}]"#
    );
    assert_eq!(
        Coords::from_json(&Json::parse(&to_string(&each)).expect("JSON")),
        Ok(each)
    );
}

#[test]
fn the_old_fields_are_read_and_written_in_the_points() {
    let cases = [
        (
            r#"{"id":4,"kind":"point","p":{"x":1,"y":2},"z":3.5,"parts":[{"p":{"x":4,"y":5}}]}"#,
            r#"{"id":4,"kind":"point","p":{"x":1,"y":2,"z":3.5},"parts":[{"p":{"x":4,"y":5,"z":null}}]}"#,
        ),
        (
            r#"{"kind":"line","a":{"x":0,"y":0},"b":{"x":3,"y":4},"za":5}"#,
            r#"{"kind":"line","a":{"x":0,"y":0,"z":5},"b":{"x":3,"y":4,"z":null}}"#,
        ),
        (
            r#"{"kind":"polyline","pts":[{"x":0,"y":0},{"x":1,"y":0}],"zs":[1,2],"parts":[{"pts":[{"x":5,"y":5},{"x":6,"y":5}],"zs":[null,4]}]}"#,
            r#"{"kind":"polyline","pts":[{"x":0,"y":0,"z":1},{"x":1,"y":0,"z":2}],"parts":[{"pts":[{"x":5,"y":5,"z":null},{"x":6,"y":5,"z":4}]}]}"#,
        ),
        (
            r#"{"kind":"polygon","pts":[{"x":0,"y":0},{"x":9,"y":0},{"x":0,"y":9}],"holes":[{"pts":[{"x":1,"y":1},{"x":2,"y":1},{"x":1,"y":2}],"zs":[7,8,9]}]}"#,
            r#"{"kind":"polygon","pts":[{"x":0,"y":0},{"x":9,"y":0},{"x":0,"y":9}],"holes":[{"pts":[{"x":1,"y":1,"z":7},{"x":2,"y":1,"z":8},{"x":1,"y":2,"z":9}]}]}"#,
        ),
        (
            r#"{"kind":"dimension","a":{"x":0,"y":0},"b":{"x":4,"y":3},"offset":1,"height":2.5,"c":{"x":1,"y":1},"zb":2}"#,
            r#"{"kind":"dimension","a":{"x":0,"y":0,"z":null},"b":{"x":4,"y":3,"z":2},"offset":1,"height":2.5,"c":{"x":1,"y":1}}"#,
        ),
    ];
    for (old, new) in cases {
        let e = read(old).expect("read");
        assert!(
            e.rest
                .iter()
                .all(|(k, _)| !["z", "za", "zb", "zs"].contains(&k.as_str())),
            "{old}: {:?}",
            e.rest
        );
        assert_eq!(written(old), new);
        assert_eq!(written(new), new);
    }
    // Zs that are not one per vertex are no path's (docs/adr/9407 decision 6): an XY path.
    let short = r#"{"kind":"polyline","pts":[{"x":0,"y":0},{"x":1,"y":0}],"zs":[5]}"#;
    assert_eq!(
        written(short),
        r#"{"kind":"polyline","pts":[{"x":0,"y":0},{"x":1,"y":0}]}"#
    );
}

#[test]
fn a_line_and_a_point_keep_their_zs_through_the_json() {
    let Shape::Line { za, zb, .. } =
        read(r#"{"kind":"line","a":{"x":0,"y":0,"z":null},"b":{"x":3,"y":4,"z":-2.25}}"#)
            .expect("read")
            .shape
    else {
        panic!("a line")
    };
    assert_eq!((za, zb), (None, Some(-2.25)));
    let Shape::Point { z, parts, .. } =
        read(r#"{"kind":"point","p":{"x":1,"y":2,"z":null},"parts":[{"p":{"x":4,"y":5,"z":6}}]}"#)
            .expect("read")
            .shape
    else {
        panic!("a point")
    };
    assert_eq!(z, None);
    assert_eq!(parts.expect("parts")[0].z, Some(6.0));
}

#[test]
fn a_list_some_of_whose_points_have_a_z_is_refused() {
    refused(
        r#"{"kind":"polyline","pts":[{"x":0,"y":0,"z":1},{"x":1,"y":0}]}"#,
        MIXED,
    );
    refused(
        r#"{"kind":"polyline","pts":[{"x":0,"y":0},{"x":1,"y":0,"z":null}]}"#,
        MIXED,
    );
    refused(
        r#"{"kind":"line","a":{"x":0,"y":0,"z":1},"b":{"x":1,"y":0}}"#,
        MIXED,
    );
    refused(
        r#"{"kind":"point","p":{"x":0,"y":0,"z":1},"parts":[{"p":{"x":1,"y":0}}]}"#,
        MIXED,
    );
    refused(
        r#"{"kind":"polygon","pts":[{"x":0,"y":0},{"x":9,"y":0},{"x":0,"y":9}],"holes":[{"pts":[{"x":1,"y":1,"z":1},{"x":2,"y":1},{"x":1,"y":2}]}]}"#,
        MIXED,
    );
    refused(
        r#"{"kind":"dimension","a":{"x":0,"y":0},"b":{"x":4,"y":3,"z":1},"offset":1,"height":1}"#,
        MIXED,
    );
    // Each list its own: Zs on the ring, none on its hole.
    read(r#"{"kind":"polygon","pts":[{"x":0,"y":0,"z":1},{"x":9,"y":0,"z":1},{"x":0,"y":9,"z":1}],"holes":[{"pts":[{"x":1,"y":1},{"x":2,"y":1},{"x":1,"y":2}]}]}"#)
        .expect("two lists");
}

#[test]
fn a_z_given_twice_is_refused() {
    refused(
        r#"{"kind":"polyline","pts":[{"x":0,"y":0,"z":1},{"x":1,"y":0,"z":null}],"zs":[1,null]}"#,
        TWICE,
    );
    refused(
        r#"{"kind":"line","a":{"x":0,"y":0,"z":1},"b":{"x":1,"y":0,"z":null},"zb":4}"#,
        TWICE,
    );
    refused(r#"{"kind":"point","p":{"x":0,"y":0,"z":1},"z":1}"#, TWICE);
    refused(
        r#"{"kind":"polygon","pts":[{"x":0,"y":0},{"x":9,"y":0},{"x":0,"y":9}],"parts":[{"pts":[{"x":1,"y":1,"z":1},{"x":2,"y":1,"z":1},{"x":1,"y":2,"z":1}],"zs":[1,1,1]}]}"#,
        TWICE,
    );
}
