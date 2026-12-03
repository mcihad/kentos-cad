//! pack.rs's tests (kept beside it so the file stays under the size limit; plan/bakim.md BK-40).

use super::*;

#[test]
fn paragraph_flow_survives_packed_transforms_with_stacked_fraction_ranges() {
    use crate::api::json::{self, FromJson};
    let mut shape = Shape::from_json(&Json::parse(r#"{"kind":"text","p":{"x":2,"y":3},"text":"A\t1/2\nİstanbul","height":0.25,"rotation":30,
      "boxWidth":2,"runs":[{"start":2,"end":5,"script":"stack"}],
      "layout":{"indent":0.5,"leftIndent":1,"tabs":[2,4],"columns":{"count":2,"gap":1,"height":2}}}"#).unwrap()).unwrap();
    if let Shape::Text { p, .. } = &mut shape {
        p.x = -0.;
    }
    let mut packed = Packer::default();
    packed.object(1., "yazı", false, &shape);
    assert_eq!(packed.nums[3], 37.);
    let back = unpack(&packed.nums, &packed.strings).unwrap();
    let Shape::Text { p, .. } = &back[0].3 else {
        panic!()
    };
    assert_eq!(p.x.to_bits(), (-0f64).to_bits());
    for m in [
        crate::geom::affine::IDENTITY,
        crate::geom::affine::scaling(2., Vec2::new(0., 0.)),
        crate::geom::affine::translation(4., 5.),
    ] {
        let changed = transform_packed_objects(&packed.nums, &packed.strings, &[m]).unwrap();
        let back = unpack(&changed.nums, &changed.strings).unwrap();
        assert_eq!(
            json::to_string(&back[0].3),
            json::to_string(&transform_shape(&shape, &m))
        );
    }
    let bad = vec![
        "yazı".into(),
        r#"{"kind":"point","p":{"x":0,"y":0}}"#.into(),
    ];
    assert!(unpack(&[1., 0., 0., 37., 1.], &bad).is_err());
    let mut bad = packed.strings.clone();
    *bad.last_mut().unwrap() = "false".into();
    assert!(unpack(&packed.nums, &bad).is_err());
}

#[test]
fn reads_every_kind_like_the_json() {
    let strings: Vec<String> = ["a", "Ada 104", "linear", "lines"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let nums = [
        // A polygon with bulges and a hole on layer "a", labelled.
        1.0,
        0.0,
        1.0,
        3.0,
        4.0,
        0.0,
        0.0,
        10.0,
        0.0,
        10.0,
        10.0,
        0.0,
        10.0,
        4.0,
        0.5,
        0.0,
        0.0,
        0.0,
        1.0,
        3.0,
        4.0,
        4.0,
        6.0,
        4.0,
        5.0,
        6.0,
        -1.0,
        // A text: no alignment, width factor or mask (docs/adr/0145); no box, spacing or runs (docs/adr/0182);
        // no face (docs/adr/0183).
        2.0,
        0.0,
        0.0,
        10.0,
        1.0,
        2.0,
        3.0,
        45.0,
        1.0,
        -1.0,
        f64::NAN,
        0.0,
        f64::NAN,
        f64::NAN,
        0.0,
        -1.0,
        -1.0,
        0.0,
        0.0,
        f64::NAN,
        // No curve (docs/adr/0196).
        0.0,
        // A linear dimension with an angle and no centre, mask or elevations (docs/adr/0147); no look
        // (docs/adr/0183).
        3.0,
        0.0,
        0.0,
        11.0,
        0.0,
        0.0,
        10.0,
        0.0,
        2.0,
        0.5,
        -1.0,
        2.0,
        1.0,
        90.0,
        0.0,
        f64::NAN,
        f64::NAN,
        0.0,
        f64::NAN,
        f64::NAN,
        -1.0,
        -1.0,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        0.0,
        f64::NAN,
        -1.0,
        -1.0,
        -1.0,
        -1.0,
        // No lines (docs/adr/0205 §6): colours and types −1, weights NaN.
        -1.0,
        f64::NAN,
        -1.0,
        -1.0,
        f64::NAN,
        -1.0,
        -1.0,
        // A hatch with one hole.
        4.0,
        0.0,
        0.0,
        12.0,
        3.0,
        0.0,
        0.0,
        4.0,
        0.0,
        4.0,
        4.0,
        1.0,
        3.0,
        1.0,
        1.0,
        2.0,
        1.0,
        2.0,
        2.0,
        3.0,
        45.0,
        1.0,
        // No name, scale, families, gradient or objects it follows (docs/adr/0186).
        -1.0,
        f64::NAN,
        -1.0,
        -1.0,
        -1.0,
    ];
    let mut s = Store::new();
    assert_eq!(s.put_packed(&nums, &strings), Ok(4));
    let mut j = Store::new();
    j.put_json(
        r#"[{"id":1,"layerId":"a","label":"7","kind":"polygon","pts":[{"x":0,"y":0},{"x":10,"y":0},{"x":10,"y":10},{"x":0,"y":10}],"bulges":[0.5,0,0,0],"holes":[{"pts":[{"x":4,"y":4},{"x":6,"y":4},{"x":5,"y":6}]}]},
            {"id":2,"layerId":"a","kind":"text","p":{"x":1,"y":2},"height":3,"rotation":45,"text":"Ada 104"},
            {"id":3,"layerId":"a","kind":"dimension","a":{"x":0,"y":0},"b":{"x":10,"y":0},"offset":2,"height":0.5,"style":"linear","angle":90},
            {"id":4,"layerId":"a","kind":"hatch","ring":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":4}],"holes":[[{"x":1,"y":1},{"x":2,"y":1},{"x":2,"y":2}]],"pattern":{"type":"lines","angle":45,"spacing":1}}]"#,
    )
    .unwrap();
    for id in [1.0, 2.0, 3.0, 4.0] {
        let (a, b) = (s.get(id).unwrap(), j.get(id).unwrap());
        assert_eq!(a.shape, b.shape, "{id}");
        assert_eq!(a.bounds, b.bounds);
        assert_eq!((a.label, a.layer), (b.label, b.layer));
    }
    // Written back from the store's copies, the same numbers and strings
    // (the left-out angle and centre as NaN, as pack.ts writes them).
    let names = s.layer_names();
    let mut w = Packer::default();
    for id in [1.0, 2.0, 3.0, 4.0] {
        let it = s.get(id).unwrap();
        w.object(it.id, names[it.layer as usize], it.label, &it.shape);
    }
    assert_eq!(w.strings, strings);
    assert_eq!(bits(&w.nums), bits(&nums));
}

fn bits(nums: &[f64]) -> Vec<u64> {
    nums.iter().map(|x| x.to_bits()).collect()
}

/// Geometry of every kind, optional fields given and left out, in TM
/// coordinates, with −0, NaN and ±∞ (as the core's JSON writes them).
const SHAPES: &[&str] = &[
    r#"{"kind":"point","p":{"x":486512.34,"y":4420187.52},"z":850.5}"#,
    r##"{"kind":"point","p":{"x":-0,"y":"#NaN"}}"##,
    r##"{"kind":"line","a":{"x":486500.1,"y":4420100.2},"b":{"x":"#Inf","y":"#-Inf"}}"##,
    r#"{"kind":"polyline","pts":[{"x":486500.1,"y":4420100.2},{"x":486540.35,"y":4420101.9},{"x":486538.8,"y":4420141.15}],"bulges":[0.5,-0,0],"holes":[{"pts":[{"x":1,"y":1}]}]}"#,
    r#"{"kind":"polyline","pts":[]}"#,
    r#"{"kind":"polygon","pts":[{"x":486512.34,"y":4420187.52},{"x":486535.757,"y":4420188.723},{"x":486538.221,"y":4420218.986}],"bulges":[0,0.25,0],"holes":[{"pts":[{"x":486520,"y":4420195},{"x":486525,"y":4420195},{"x":486522,"y":4420200}],"bulges":[0,0,-0.1]},{"pts":[{"x":486530,"y":4420200},{"x":486531,"y":4420200},{"x":486531,"y":4420201}]}]}"#,
    r#"{"kind":"polygon","pts":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":4}],"bulges":[],"holes":[]}"#,
    r#"{"kind":"circle","c":{"x":486520,"y":4420200},"r":12.5}"#,
    r#"{"kind":"arc","c":{"x":486520,"y":4420200},"r":12.5,"a0":0.3,"a1":6.1}"#,
    r#"{"kind":"ellipse","c":{"x":486520,"y":4420200},"major":{"x":10,"y":-3},"ratio":0.4,"t0":1,"t1":1}"#,
    r#"{"kind":"xline","p":{"x":486520,"y":4420200},"dir":{"x":0.6,"y":0.8}}"#,
    r#"{"kind":"ray","p":{"x":486520,"y":4420200},"dir":{"x":-1,"y":0}}"#,
    r#"{"kind":"spline","pts":[{"x":486520,"y":4420200},{"x":486530,"y":4420210},{"x":486540,"y":4420205}],"closed":true}"#,
    r#"{"kind":"spline","pts":[],"closed":false}"#,
    r#"{"kind":"text","p":{"x":486520,"y":4420200},"text":"Ada 104 😀","height":2,"rotation":-30}"#,
    r#"{"kind":"text","p":{"x":1,"y":2},"text":"","height":0.5,"rotation":0}"#,
    r#"{"kind":"text","p":{"x":486520,"y":4420200},"text":"Ada 104","height":2,"rotation":30,"align":"middleCenter","widthFactor":0.8,"mask":true}"#,
    r#"{"kind":"text","p":{"x":0,"y":0},"text":"B","height":1,"rotation":0,"align":"topRight"}"#,
    // A face of its own (docs/adr/0183 §2): a typeface, bold, italic and a slant.
    r#"{"kind":"text","p":{"x":2,"y":3},"text":"Ada 105","height":2,"rotation":0,"font":"arimo","bold":true,"italic":true,"oblique":15}"#,
    r#"{"kind":"text","p":{"x":2,"y":3},"text":"Ada 106","height":2,"rotation":0,"textStyle":"0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0101","font":"barlow"}"#,
    r#"{"kind":"dimension","a":{"x":486520,"y":4420200},"b":{"x":486530,"y":4420200},"offset":2,"height":0.5}"#,
    r#"{"kind":"dimension","a":{"x":0,"y":0},"b":{"x":3,"y":4},"offset":-2,"height":0.5,"text":"12,5 m","style":"linear","angle":90}"#,
    r#"{"kind":"dimension","a":{"x":10,"y":0},"b":{"x":0,"y":10},"offset":5,"height":1,"text":"","style":"angular","c":{"x":0,"y":0}}"#,
    r#"{"kind":"dimension","a":{"x":486520,"y":4420200},"b":{"x":486540,"y":4420210},"offset":1.5,"height":0.5,"style":"slope","mask":true,"za":105.25,"zb":-0}"#,
    r#"{"kind":"dimension","a":{"x":0,"y":10},"b":{"x":10,"y":0},"offset":-3,"height":1,"style":"arcLength","c":{"x":0,"y":0}}"#,
    // A look of its own (docs/adr/0183 §3): filled arrowheads, sizes, the value on the line, a typeface.
    r#"{"kind":"dimension","a":{"x":0,"y":0},"b":{"x":8,"y":0},"offset":2,"height":0.5,"arrow":"closed","arrowSize":1.2,"extOffset":0.2,"extBeyond":0.8,"textGap":0.5,"textPlace":"centre","font":"overpass"}"#,
    // The style it follows and how its value is written (docs/adr/0183 §3) cross too.
    r#"{"kind":"dimension","a":{"x":0,"y":0},"b":{"x":8,"y":0},"offset":2,"height":0.5,"dimStyle":"0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0201","decimals":0,"unit":"cm","prefix":"L=","suffix":" cm"}"#,
    r#"{"kind":"hatch","ring":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":4}],"holes":[[{"x":1,"y":1},{"x":2,"y":1},{"x":2,"y":2}],[]],"pattern":{"type":"cross","angle":30,"spacing":0.5}}"#,
    r#"{"kind":"hatch","ring":[{"x":486520,"y":4420200},{"x":486530,"y":4420200},{"x":486525,"y":4420210}],"pattern":{"type":"solid","angle":0,"spacing":1}}"#,
    r#"{"kind":"leader","pts":[{"x":486520,"y":4420200},{"x":486528,"y":4420206}],"text":"Ø150 PVC","height":2,"rotation":30,"arrow":"open","mask":true}"#,
    r#"{"kind":"leader","pts":[{"x":-0,"y":0},{"x":4,"y":3},{"x":9,"y":3}],"height":0.5,"rotation":0}"#,
    // docs/adr/0192: pictures, embedded and linked, mirrored, clipped and see-through.
    r#"{"kind":"image","p":{"x":486520,"y":4420200},"width":40,"height":30,"rotation":0.5,"asset":"resim-0011223344556677"}"#,
    r#"{"kind":"image","p":{"x":-0,"y":20},"width":12,"height":9,"rotation":-2,"mirror":true,"file":"foto/saha.jpg","clip":[{"x":0.1,"y":0.1},{"x":0.9,"y":0.1},{"x":0.5,"y":0.8}],"opacity":0.6}"#,
];

#[test]
fn writes_and_reads_every_kind_bit_for_bit() {
    use crate::api::json::{self, FromJson, Json};
    let shapes: Vec<Shape> = SHAPES
        .iter()
        .map(|t| Shape::from_json(&Json::parse(t).unwrap()).unwrap())
        .collect();
    let layers = ["parsel", "", "Bina çatısı"];
    let mut w = Packer::default();
    for (i, s) in shapes.iter().enumerate() {
        w.object(i as f64 + 1.0, layers[i % 3], i % 2 == 0, s);
    }
    let back = unpack(&w.nums, &w.strings).unwrap();
    assert_eq!(back.len(), shapes.len());
    for (i, (id, layer, label, shape)) in back.iter().enumerate() {
        assert_eq!(
            (*id, layer.as_str(), *label),
            (i as f64 + 1.0, layers[i % 3], i % 2 == 0)
        );
        // The core's JSON tells −0 from 0 and keeps NaN and ±∞.
        assert_eq!(json::to_string(shape), json::to_string(&shapes[i]), "{i}");
    }
    // Written again, the same numbers; each string once.
    let mut again = Packer::default();
    for (id, layer, label, shape) in &back {
        again.object(*id, layer, *label, shape);
    }
    assert_eq!(bits(&again.nums), bits(&w.nums));
    assert_eq!(again.strings, w.strings);
    assert_eq!(
        w.strings.iter().filter(|s| s.as_str() == "parsel").count(),
        1
    );
    // The store reads it as it reads the page's packs.
    let mut s = Store::new();
    assert_eq!(s.put_packed(&w.nums, &w.strings), Ok(shapes.len()));
    for (i, want) in shapes.iter().enumerate() {
        let it = s.get(i as f64 + 1.0).unwrap();
        assert_eq!(json::to_string(&it.shape), json::to_string(want));
    }
}

/// A block's insert (docs/adr/0144) and its attributes' texts (§7): read
/// back as they went, a value that is not text left out.
#[test]
fn an_insert_carries_its_attributes_texts() {
    use crate::api::json::Json;
    use crate::entity::Attrs;
    let text = |s: &str| Json::Str(s.to_owned());
    let with = Shape::Insert {
        params: None,
        block: "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0001".into(),
        p: Vec2::new(486520.25, 4420200.5),
        scale: 2.0,
        y_scale: None,
        rotation: -0.0,
        mirror: Some(true),
        attrs: Some(Attrs(vec![
            ("NO".into(), text("R-12")),
            ("KOT".into(), text("")),
            ("Sayı".into(), Json::Num(3.0)),
        ])),
        places: None,
        clip: None,
        z: None,
    };
    let without = Shape::Insert {
        params: None,
        block: "b".into(),
        p: Vec2::new(1.0, 2.0),
        scale: 1.0,
        y_scale: None,
        rotation: 0.5,
        mirror: None,
        attrs: None,
        places: None,
        clip: None,
        z: None,
    };
    let mut w = Packer::default();
    w.object(1.0, "altyapi", false, &with);
    w.object(2.0, "altyapi", true, &without);
    let back = unpack(&w.nums, &w.strings).unwrap();
    let Shape::Insert {
        attrs,
        rotation,
        mirror,
        ..
    } = &back[0].3
    else {
        panic!("{:?}", back[0].3);
    };
    assert_eq!(
        attrs,
        &Some(Attrs(vec![
            ("NO".into(), text("R-12")),
            ("KOT".into(), text(""))
        ]))
    );
    assert_eq!(
        (rotation.to_bits(), *mirror),
        ((-0.0f64).to_bits(), Some(true))
    );
    assert_eq!(back[1].3, without);
}

/// Without a store, the same records as `Store::transform_packed`:
/// every kind by every affine, affine after affine, id, layer and label
/// kept, the geometry `transform_shape`'s, −0 and NaN bit for bit.
#[test]
fn transforms_packed_objects_as_the_store_does() {
    use crate::api::json::{self, FromJson, Json};
    use crate::geom::affine::{mirror, rotation, scaling, translation};
    let shapes: Vec<Shape> = SHAPES
        .iter()
        .map(|t| Shape::from_json(&Json::parse(t).unwrap()).unwrap())
        .collect();
    let layers = ["parsel", "", "Bina çatısı"];
    let mut w = Packer::default();
    for (i, s) in shapes.iter().enumerate() {
        w.object(i as f64 + 1.0, layers[i % 3], i % 2 == 0, s);
    }
    let affines = [
        translation(12.5, -0.0),
        rotation(0.7, Vec2::new(486520.0, 4420200.0)),
        scaling(2.5, Vec2::new(-0.0, 3.0)),
        mirror(
            Vec2::new(486500.0, 4420100.0),
            Vec2::new(486540.0, 4420160.0),
        ),
    ];
    let out = transform_packed_objects(&w.nums, &w.strings, &affines).unwrap();
    let back = unpack(&out.nums, &out.strings).unwrap();
    assert_eq!(back.len(), shapes.len() * affines.len());
    let mut store = Store::new();
    store.put_packed(&w.nums, &w.strings).unwrap();
    let ids: Vec<f64> = (1..=shapes.len()).map(|i| i as f64).collect();
    let stored = store.transform_packed(&ids, &affines);
    assert_eq!(bits(&out.nums), bits(&stored.nums));
    assert_eq!(out.strings, stored.strings);
    for (k, m) in affines.iter().enumerate() {
        for (i, shape) in shapes.iter().enumerate() {
            let (id, layer, label, got) = &back[k * shapes.len() + i];
            assert_eq!(
                (*id, layer.as_str(), *label),
                (i as f64 + 1.0, layers[i % 3], i % 2 == 0)
            );
            // The core's JSON tells −0 from 0 and keeps NaN and ±∞.
            assert_eq!(
                json::to_string(got),
                json::to_string(&transform_shape(shape, m)),
                "{k}, {i}"
            );
        }
    }
    // Nothing to move, nothing back; a broken pack is an error.
    assert!(
        transform_packed_objects(&[], &w.strings, &affines)
            .unwrap()
            .nums
            .is_empty()
    );
    assert!(transform_packed_objects(&w.nums[..5], &w.strings, &affines).is_err());
}

#[test]
fn a_short_or_bad_pack_is_an_error_not_a_panic() {
    let strings = vec!["a".to_string()];
    let mut s = Store::new();
    assert!(s.put_packed(&[1.0, 0.0, 0.0, 1.0, 0.0], &strings).is_err());
    assert!(
        s.put_packed(&[1.0, 5.0, 0.0, 4.0, 0.0, 0.0, 1.0], &strings)
            .is_err()
    );
    assert!(s.put_packed(&[1.0, 0.0, 0.0, 99.0], &strings).is_err());
    assert!(
        s.put_packed(&[1.0, 0.0, 0.0, 2.0, 1e300], &strings)
            .is_err()
    );
    assert!(s.put_packed(&[1.0, 0.0, 0.0, 2.0, 0.5], &strings).is_err());
    assert!(
        s.put_packed(&[1.0, 0.0, 0.0, f64::NAN, 1.0, 2.0], &strings)
            .is_err()
    );
    assert_eq!(s.put_packed(&[], &strings), Ok(0));
}
