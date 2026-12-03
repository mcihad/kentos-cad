//! block.rs's tests (kept beside it so the file stays under the size limit; plan/bakim.md BK-40).

use super::*;
use crate::api::json::FromJson;

fn entity(text: &str) -> Entity {
    Entity::from_json(&Json::parse(text).expect("JSON")).expect("an entity")
}

#[test]
fn native_document_paths_keep_closure_widths_and_local_identity_without_changing_legacy_json() {
    let path = r#"{"kind":"polyline","id":7,"layerId":"a","attrs":{},"pts":[{"x":0,"y":0},{"x":4,"y":0},{"x":0,"y":4}],"bulges":[0,0,0.25],"closed":true,"widths":[[0,0],[0,0],[0.1,0.2]]}"#;
    let value = Json::parse(path).unwrap();
    let native = Entity::from_document_json(&value).unwrap();
    assert!(
        matches!(&native.shape, Shape::Polyline { closed:true, widths:Some(w), .. } if w[2] == [0.1,0.2])
    );
    assert!(matches!(
        Entity::from_json(&value).unwrap().shape,
        Shape::Polyline {
            closed: false,
            widths: None,
            ..
        }
    ));
    assert_eq!(
        native.rest.iter().find(|(k, _)| k == "id").unwrap().1,
        Json::Num(7.0)
    );
    let written = crate::api::json::to_string(&native);
    assert_eq!(written.matches("\"closed\"").count(), 1);
    assert_eq!(
        Entity::from_document_json(&Json::parse(&written).unwrap()).unwrap(),
        native
    );
    let definitions = Json::parse(&format!(
        r#"[{{"id":"p","base":{{"x":0,"y":0}},"entities":[{path}]}}]"#
    ))
    .unwrap();
    let blocks = Blocks::from_document_json(&definitions).unwrap();
    let insert =
        entity(r#"{"kind":"insert","block":"p","p":{"x":0,"y":0},"scale":1,"rotation":0}"#);
    let mid = crate::ops::subref::point_in(
        &blocks,
        &insert,
        &[0],
        crate::ops::subref::Place::Mid {
            part: 0,
            ring: 0,
            index: 2,
        },
    )
    .unwrap();
    assert!((mid.x + 0.5).abs() < 1e-12 && (mid.y - 2.0).abs() < 1e-12);
    for bad in [
        path.replace("true", "\"true\""),
        path.replace("[0.1,0.2]", "[-0.1,0.2]"),
        path.replace("[0.1,0.2]", "[\"#NaN\",0.2]"),
    ] {
        assert!(Entity::from_document_json(&Json::parse(&bad).unwrap()).is_err());
    }
}

const ROGAR: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0002";
const DIREK: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0001";

/// Rögar: a 2×1 rectangle and a red line, base (1, 0); Direk: a point and
/// Rögar turned a quarter, base (0, 0).
fn blocks() -> Blocks {
    Blocks::new(vec![
        Definition {
            dynamic: None,
            underlay: None,
            id: DIREK.into(),
            base: Vec2::new(0.0, 0.0),
            entities: vec![
                entity(r#"{"kind":"point","id":1,"layerId":"","attrs":{},"p":{"x":0,"y":5}}"#),
                entity(&format!(
                    r##"{{"kind":"insert","id":2,"layerId":"","attrs":{{}},"color":"#00FF00","block":"{ROGAR}","p":{{"x":10,"y":0}},"scale":1,"rotation":{}}}"##,
                    PI / 2.0
                )),
            ],
            attributes: Vec::new(),
        },
        Definition {
            dynamic: None,
            underlay: None,
            id: ROGAR.into(),
            base: Vec2::new(1.0, 0.0),
            entities: vec![
                entity(
                    r#"{"kind":"polygon","id":1,"layerId":"0","attrs":{},"pts":[{"x":1,"y":0},{"x":3,"y":0},{"x":3,"y":1},{"x":1,"y":1}]}"#,
                ),
                entity(
                    r##"{"kind":"line","id":2,"layerId":"","color":"#FF0000","attrs":{},"a":{"x":1,"y":0},"b":{"x":3,"y":1}}"##,
                ),
            ],
            attributes: Vec::new(),
        },
    ])
}

fn insert(block: &str, p: (f64, f64), scale: f64, rotation: f64, mirror: bool) -> Shape {
    Shape::Insert {
        params: None,
        block: block.into(),
        p: Vec2::new(p.0, p.1),
        scale,
        y_scale: None,
        rotation,
        mirror: mirror.then_some(true),
        attrs: None,
        places: None,
        clip: None,
        z: None,
    }
}

fn corners(s: &Shape) -> Vec<(f64, f64)> {
    match s {
        Shape::Polygon { pts, .. } => pts.iter().map(|q| (q.x, q.y)).collect(),
        Shape::Line { a, b, .. } => vec![(a.x, a.y), (b.x, b.y)],
        Shape::Point { p, .. } => vec![(p.x, p.y)],
        other => panic!("{other:?}"),
    }
}

/// Worked by hand: Rögar at (100, 200), a quarter turn, twice its size.
/// Relative to the base (1, 0) the rectangle is (0,0) (2,0) (2,1) (0,1);
/// doubled (0,0) (4,0) (4,2) (0,2); turned (x, y) → (−y, x): (0,0) (0,4)
/// (−2,4) (−2,0); moved to (100, 200). Whole numbers stay whole.
#[test]
fn a_quarter_turn_keeps_whole_numbers() {
    let b = blocks();
    let pieces = b.expand(&insert(ROGAR, (100.0, 200.0), 2.0, PI / 2.0, false));
    assert_eq!(pieces.len(), 2);
    assert_eq!(
        corners(&pieces[0].shape),
        [(100.0, 200.0), (100.0, 204.0), (98.0, 204.0), (98.0, 200.0)]
    );
    assert_eq!(corners(&pieces[1].shape), [(100.0, 200.0), (98.0, 204.0)]);
    assert_eq!(pieces[0].color, None);
    assert_eq!(pieces[1].color.as_deref(), Some("#FF0000"));
}

/// A door: its leaf, its swing arc and its number attribute, base (0, 0). Mirrored in the definition's x
/// axis the swing turns over; the number reads upright (docs/adr/0292): its up turned back, top for
/// baseline, its value the insert's. Mirrored and turned half a turn (a mirror in the y axis), its baseline
/// turns back: right for left, still at 0°.
#[test]
fn a_mirrored_door_keeps_its_number_readable() {
    const DOOR: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0003";
    let blocks = Blocks::new(vec![Definition {
        dynamic: None,
        underlay: None,
        id: DOOR.into(),
        base: Vec2::new(0.0, 0.0),
        entities: vec![
            entity(
                r#"{"kind":"line","id":1,"layerId":"","attrs":{},"a":{"x":0,"y":0},"b":{"x":0,"y":0.9}}"#,
            ),
            entity(&format!(
                r#"{{"kind":"arc","id":2,"layerId":"","attrs":{{}},"c":{{"x":0,"y":0}},"r":0.9,"a0":0,"a1":{}}}"#,
                PI / 2.0
            )),
        ],
        attributes: vec![Attribute {
            tag: "NO".into(),
            value: "?".into(),
            p: Vec2::new(0.45, 0.3),
            height: 0.15,
            rotation: 0.0,
            align: None,
            width_factor: None,
            invisible: false,
            constant: false,
            movable: false,
            multiline: false,
            box_width: None,
        }],
    }]);
    let mut attrs = Attrs::default();
    attrs
        .0
        .push(("NO".to_owned(), Json::Str("K-12".to_owned())));
    let door = |rotation: f64| Shape::Insert {
        params: None,
        block: DOOR.into(),
        p: Vec2::new(10.0, 20.0),
        scale: 1.0,
        y_scale: None,
        rotation,
        mirror: Some(true),
        attrs: Some(attrs.clone()),
        places: None,
        clip: None,
        z: None,
    };
    let texts = |pieces: &[Piece]| -> Vec<(f64, f64, f64, Option<TextAlign>, String)> {
        pieces
            .iter()
            .filter_map(|q| match &q.shape {
                Shape::Text {
                    p,
                    rotation,
                    align,
                    text,
                    ..
                } => {
                    let shown = q
                        .attribute
                        .as_ref()
                        .and_then(|tag| attrs.shown(tag).map(str::to_owned))
                        .unwrap_or_else(|| text.clone());
                    Some((p.x, p.y, *rotation, *align, shown))
                }
                _ => None,
            })
            .collect()
    };
    let pieces = blocks.expand(&door(0.0));
    // The swing arc mirrored: from east clockwise to south, stored counter-clockwise from 270° to 360°.
    let Some(Shape::Arc { a0, a1, .. }) = pieces
        .iter()
        .map(|q| &q.shape)
        .find(|s| matches!(s, Shape::Arc { .. }))
    else {
        panic!("an arc");
    };
    assert!(
        ((a0 - 3.0 * PI / 2.0).abs() < 1e-12) && a1.abs() < 1e-12,
        "{a0} {a1}"
    );
    assert_eq!(
        texts(&pieces),
        [(
            10.45,
            19.7,
            0.0,
            Some(TextAlign::TopLeft),
            "K-12".to_owned()
        )]
    );
    let pieces = blocks.expand(&door(PI));
    let shown = texts(&pieces);
    let [(x, y, rotation, align, ref value)] = shown[..] else {
        panic!("one text");
    };
    assert!(
        (x - 9.55).abs() < 1e-12 && (y - 20.3).abs() < 1e-12,
        "{x} {y}"
    );
    assert!(
        rotation.abs() < 1e-9 || (rotation - 360.0).abs() < 1e-9,
        "{rotation}"
    );
    assert_eq!(
        (align, value.as_str()),
        (Some(TextAlign::BaselineRight), "K-12")
    );
}

/// Mirrored in the definition's x axis, then a half turn: (x, y) → (x, −y)
/// → (−x, y). The rectangle (0,0) (2,0) (2,1) (0,1) becomes (0,0) (−2,0)
/// (−2,1) (0,1), moved to (5, 5).
#[test]
fn a_mirror_then_a_half_turn() {
    let pieces = blocks().expand(&insert(ROGAR, (5.0, 5.0), 1.0, PI, true));
    assert_eq!(
        corners(&pieces[0].shape),
        [(5.0, 5.0), (3.0, 5.0), (3.0, 6.0), (5.0, 6.0)]
    );
    // Mirrored and three quarter turns: M (x, y) → (x, −y), R(270°) (u, v)
    // → (v, −u); together (x, y) → (−y, −x).
    let pieces = blocks().expand(&insert(ROGAR, (0.0, 0.0), 1.0, 3.0 * (PI / 2.0), true));
    assert_eq!(
        corners(&pieces[0].shape),
        [(0.0, 0.0), (0.0, -2.0), (-1.0, -2.0), (-1.0, 0.0)]
    );
}

/// A drawing point on an insert back in the definition's coordinates,
/// worked by hand: base (1.5, 1), placed at (−4, −7) twice as large, a
/// quarter turn, mirrored. The definition's (2.5, 1) is (1, 0) from the
/// base: mirrored (1, 0), turned (0, 1), doubled (0, 2): at (−4, −5).
/// Its (1.5, 0) is (0, −1): mirrored (0, 1), turned (−1, 0), doubled
/// (−2, 0): at (−6, −7).
#[test]
fn a_point_on_an_insert_goes_back_into_the_definition() {
    let base = Vec2::new(1.5, 1.0);
    let p = Vec2::new(-4.0, -7.0);
    let quarter = PI / 2.0;
    // The insertion point is the base point, however it is placed.
    for (rotation, mirror) in [(0.0, false), (quarter, true), (PI, false), (-quarter, true)] {
        assert_eq!(insert_local(base, p, 2.0, rotation, mirror, p), Some(base));
    }
    let back = |x, y| insert_local(base, p, 2.0, quarter, true, Vec2::new(x, y));
    assert_eq!(back(-4.0, -5.0), Some(Vec2::new(2.5, 1.0)));
    assert_eq!(back(-6.0, -7.0), Some(Vec2::new(1.5, 0.0)));
    // Any turn: there and back through `insert_matrix`.
    let local = Vec2::new(3.25, -0.5);
    let at = crate::geom::affine::apply(&insert_matrix(base, p, 0.8, 0.3, true), local);
    let back = insert_local(base, p, 0.8, 0.3, true, at).expect("a scale");
    assert!((back.x - local.x).abs() < 1e-12 && (back.y - local.y).abs() < 1e-12);
    assert_eq!(insert_local(base, p, 0.0, 0.0, false, p), None);
    assert_eq!(insert_local(base, p, f64::NAN, 0.0, false, p), None);
}

/// Two levels: Direk holds Rögar turned a quarter at (10, 0), coloured
/// green; Direk placed at (1000, 2000). Rögar's rectangle relative to its
/// base turned: (0,0) (0,2) (−1,2) (−1,0), at (10, 0), then at Direk's
/// place. Its uncoloured rectangle takes the nested insert's green; the
/// red line keeps its red.
#[test]
fn nested_blocks_expand_through_both_levels() {
    let b = blocks();
    let pieces = b.expand(&insert(DIREK, (1000.0, 2000.0), 1.0, 0.0, false));
    assert_eq!(pieces.len(), 3);
    assert_eq!(corners(&pieces[0].shape), [(1000.0, 2005.0)]);
    assert_eq!(
        corners(&pieces[1].shape),
        [
            (1010.0, 2000.0),
            (1010.0, 2002.0),
            (1009.0, 2002.0),
            (1009.0, 2000.0)
        ]
    );
    assert_eq!(pieces[1].color.as_deref(), Some("#00FF00"));
    assert_eq!(pieces[2].color.as_deref(), Some("#FF0000"));
    // Flattened once: the definition's pieces are relative to its base.
    assert_eq!(b.get(DIREK).map(|f| f.pieces.len()), Some(3));
}

#[test]
fn unknown_blocks_and_cycles_expand_to_nothing_more() {
    let b = blocks();
    assert!(
        b.expand(&insert("yok", (0.0, 0.0), 1.0, 0.0, false))
            .is_empty()
    );
    // A holds B, B holds A: each stops where the cycle closes.
    let ring = Blocks::new(vec![
        Definition {
            dynamic: None,
            underlay: None,
            id: "a".into(),
            base: Vec2::new(0.0, 0.0),
            entities: vec![entity(
                r#"{"kind":"insert","id":1,"layerId":"","attrs":{},"block":"b","p":{"x":0,"y":0},"scale":1,"rotation":0}"#,
            )],
            attributes: Vec::new(),
        },
        Definition {
            dynamic: None,
            underlay: None,
            id: "b".into(),
            base: Vec2::new(0.0, 0.0),
            entities: vec![
                entity(r#"{"kind":"point","id":1,"layerId":"","attrs":{},"p":{"x":1,"y":1}}"#),
                entity(
                    r#"{"kind":"insert","id":2,"layerId":"","attrs":{},"block":"a","p":{"x":0,"y":0},"scale":1,"rotation":0}"#,
                ),
            ],
            attributes: Vec::new(),
        },
    ]);
    assert_eq!(ring.get("a").map(|f| f.pieces.len()), Some(1));
    assert!(ring.get("b").is_some());
}

/// Patlat opens one level: Direk's point and Rögar's insert, the insert
/// with its own similarity composed; the point takes the insert's layer
/// (it has none of its own) and colour.
#[test]
fn explode_opens_one_level() {
    let b = blocks();
    let placed = entity(&format!(
        r##"{{"kind":"insert","id":7,"layerId":"altyapi","color":"#123456","attrs":{{}},"block":"{DIREK}","p":{{"x":1000,"y":2000}},"scale":2,"rotation":0}}"##
    ));
    let Cut::Pieces(parts) = b.explode(&placed) else {
        panic!("pieces");
    };
    assert_eq!(parts.len(), 2);
    assert_eq!(corners(&parts[0].shape), [(1000.0, 2010.0)]);
    let field = |e: &Entity, k: &str| e.rest.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    assert_eq!(
        field(&parts[0], "layerId"),
        Some(Json::Str("altyapi".into()))
    );
    assert_eq!(field(&parts[0], "color"), Some(Json::Str("#123456".into())));
    assert_eq!(field(&parts[0], "id"), None);
    // The nested insert: at (1020, 2000), twice its size, still a quarter turn, its own green.
    match &parts[1].shape {
        Shape::Insert {
            block,
            p,
            scale,
            rotation,
            mirror,
            ..
        } => {
            assert_eq!(block, ROGAR);
            assert_eq!(
                (p.x, p.y, *scale, *rotation, *mirror),
                (1020.0, 2000.0, 2.0, PI / 2.0, None)
            );
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(field(&parts[1], "color"), Some(Json::Str("#00FF00".into())));
    // Exploding the nested insert then gives the rectangle where the expansion drew it.
    let Cut::Pieces(inner) = b.explode(&parts[1]) else {
        panic!("pieces");
    };
    let expanded = b.expand(&placed.shape);
    assert_eq!(corners(&inner[0].shape), corners(&expanded[1].shape));
    assert!(matches!(
        b.explode(&entity(
            r#"{"kind":"point","id":1,"layerId":"a","attrs":{},"p":{"x":0,"y":0}}"#
        )),
        Cut::Error(_)
    ));
}
#[test]
fn twenty_pdf_paint_looks_survive_recursive_flatten_and_keep_white_knockouts() {
    for n in 0..20 {
        let fade = f64::from(n % 5) * 0.2;
        let monochrome = n % 2 == 1;
        let child = Definition {
            id: ROGAR.into(),
            base: Vec2::new(0., 0.),
            attributes: vec![],
            dynamic: None,
            underlay: Some(Underlay { fade, monochrome }),
            entities: vec![
                entity(
                    r##"{"kind":"polygon","id":1,"layerId":"","color":"#cc3333","attrs":{},"pts":[{"x":0,"y":0},{"x":2,"y":0},{"x":2,"y":2},{"x":0,"y":2}]}"##,
                ),
                entity(
                    r##"{"kind":"polygon","id":2,"layerId":"","color":"#ffffff","attrs":{},"pts":[{"x":0.5,"y":0.5},{"x":1.5,"y":0.5},{"x":1.5,"y":1.5},{"x":0.5,"y":1.5}]}"##,
                ),
                entity(
                    r##"{"kind":"line","id":3,"layerId":"","attrs":{},"a":{"x":0,"y":0},"b":{"x":2,"y":0}}"##,
                ),
            ],
        };
        let parent = Definition {
            id: DIREK.into(),
            base: Vec2::new(0., 0.),
            attributes: vec![],
            dynamic: None,
            underlay: None,
            entities: vec![entity(&format!(
                r#"{{"kind":"insert","id":1,"layerId":"","attrs":{{}},"block":"{ROGAR}","p":{{"x":10,"y":20}},"scale":2,"rotation":0}}"#
            ))],
        };
        let before = child.entities.clone();
        let blocks = Blocks::new(if n < 10 {
            vec![parent, child]
        } else {
            vec![child, parent]
        });
        let flat = blocks.get(DIREK).unwrap();
        assert_eq!(
            flat.pieces
                .iter()
                .map(|p| p.stroke.pdf_fill)
                .collect::<Vec<_>>(),
            vec![true, true, false]
        );
        assert_eq!(
            flat.pieces[0].color.as_deref(),
            if monochrome { None } else { Some("#cc3333") }
        );
        assert_eq!(flat.pieces[1].color.as_deref(), Some("#ffffff"));
        for piece in &flat.pieces {
            assert_eq!(
                piece.stroke.transparency,
                if fade > 0. { Some(fade) } else { None }
            );
        }
        assert_eq!(blocks.get(ROGAR).unwrap().entities, before);
    }
}

/// A non-similar insert (docs/adr/0315 §3) places its objects in plan: each vertex keeps its Z, a line's ends theirs,
/// a path with widths its level (docs/adr/9407 §3).
#[test]
fn a_non_similar_insert_s_objects_keep_their_zs() {
    const KOT: &str = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0003";
    let v = Vec2::new;
    let path = Shape::Polyline {
        pts: Coords::each(
            vec![v(0.0, 0.0), v(4.0, 0.0), v(4.0, 2.0)],
            vec![10.0, 11.0, 12.5],
        )
        .expect("a Z each"),
        bulges: None,
        holes: None,
        parts: None,
        closed: false,
        widths: None,
    };
    let wide = Shape::Polyline {
        pts: Coords::level(vec![v(0.0, 0.0), v(2.0, 0.0)], 7.0).expect("a level"),
        bulges: None,
        holes: None,
        parts: None,
        closed: false,
        widths: Some(vec![[0.5, 0.5], [0.5, 0.5]]),
    };
    let line = Shape::Line {
        a: v(0.0, 0.0),
        b: v(1.0, 1.0),
        za: Some(3.0),
        zb: Some(4.0),
    };
    let b = Blocks::new(vec![Definition {
        dynamic: None,
        underlay: None,
        id: KOT.into(),
        base: v(0.0, 0.0),
        entities: vec![Entity::new(path), Entity::new(wide), Entity::new(line)],
        attributes: Vec::new(),
    }]);
    let mut placed = insert(KOT, (100.0, 200.0), 2.0, 0.0, false);
    if let Shape::Insert { y_scale, .. } = &mut placed {
        *y_scale = Some(3.0);
    }
    let Cut::Pieces(parts) = b.explode(&Entity::new(placed)) else {
        panic!("pieces");
    };
    let zs = |s: &Shape| match s {
        Shape::Polyline { pts, .. } => pts.zs(),
        Shape::Line { za, zb, .. } => Some(vec![*za, *zb]),
        other => panic!("{other:?}"),
    };
    assert_eq!(
        zs(&parts[0].shape),
        Some(vec![Some(10.0), Some(11.0), Some(12.5)])
    );
    assert_eq!(zs(&parts[1].shape), Some(vec![Some(7.0), Some(7.0)]));
    assert_eq!(zs(&parts[2].shape), Some(vec![Some(3.0), Some(4.0)]));
    // In plan the affine: x doubled, y tripled, moved to (100, 200); the level held once still.
    let Shape::Polyline { pts, .. } = &parts[0].shape else {
        unreachable!()
    };
    assert_eq!(
        pts.xy(),
        &[v(100.0, 200.0), v(108.0, 200.0), v(108.0, 206.0)]
    );
    let Shape::Polyline { pts, widths, .. } = &parts[1].shape else {
        unreachable!()
    };
    assert_eq!(pts.z(), &crate::coords::Z::Level(7.0));
    assert!(widths.is_some(), "the widths measured again");
}
