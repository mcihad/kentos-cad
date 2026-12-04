//! A kind in a plane at its plane's Z and a curve's points at their Zs, written and read back (docs/adr/9407 decision
//! 27; dxf_write.rs holds the helpers). A drawing is written twice, flat and raised: the raised one reads back as the
//! flat one does, each object with the Zs it was given, and nothing more is said of it.

use super::*;

/// The Z given to the `i`th object: 100 m and a third, a metre more for each.
fn z_of(i: usize) -> f64 {
    100.0 + 1.0 / 3.0 + i as f64
}

/// `e` given Zs from `z`: a plane's, a curve's points' rising from it (every third point without one), a dimension's
/// two; false for an object that takes none here.
fn raise(e: &mut Entity, z: f64) -> bool {
    if let Some(at) = e.plane_z_mut() {
        *at = Some(z);
        return true;
    }
    let rising = |n: usize| -> Vec<Option<f64>> {
        (0..n)
            .map(|k| (k % 3 != 1).then_some(z + 0.5 * k as f64))
            .collect()
    };
    match e {
        Entity::Spline(s) => s.zs = Some(rising(s.pts.len())),
        Entity::Nurbs(n) => {
            n.zs = Some(rising(n.ctrl.len()));
            n.fit_zs = n.fit.as_ref().map(|f| rising(f.len()));
        }
        Entity::Dimension(d) => {
            d.za = Some(z);
            d.zb = Some(z + 0.25);
        }
        _ => return false,
    }
    true
}

/// `to` with `from`'s Zs (the fields `raise` gives).
fn with_zs(mut to: Entity, from: &Entity) -> Entity {
    if let (Some(at), Some(z)) = (to.plane_z_mut(), from.plane_z()) {
        *at = Some(z);
    }
    match (&mut to, from) {
        (Entity::Spline(t), Entity::Spline(f)) => t.zs.clone_from(&f.zs),
        (Entity::Nurbs(t), Entity::Nurbs(f)) => {
            t.zs.clone_from(&f.zs);
            t.fit_zs.clone_from(&f.fit_zs);
        }
        (Entity::Dimension(t), Entity::Dimension(f)) => {
            (t.za, t.zb) = (f.za, f.zb);
        }
        _ => {}
    }
    to
}

/// `input` written and read back flat and raised: each raised object reads back as its flat one with its Zs, the
/// reader says nothing more, and the file's fact counts the raised too. How many objects were raised.
fn reads_back_raised(name: &str, input: DxfWriteInput) -> usize {
    let flat = read(&write(&input).0);
    assert_eq!(
        flat.entities.len(),
        input.entities.len(),
        "{name}: one object read back for each written"
    );
    let mut sent = input;
    let given: Vec<bool> = sent
        .entities
        .iter_mut()
        .enumerate()
        .map(|(i, e)| raise(e, z_of(i)))
        .collect();
    let (text, _) = write(&sent);
    let back = read(&text);
    assert_eq!(
        back.entities.len(),
        sent.entities.len(),
        "{name}: {:#?}",
        back.report
    );
    for (i, ((got, was), given)) in back
        .entities
        .iter()
        .zip(&flat.entities)
        .zip(&sent.entities)
        .enumerate()
    {
        assert_eq!(*got, with_zs(was.clone(), given), "{name}: object {i}");
    }
    let said = |r: &ImportResult| {
        let mut all: Vec<String> = r
            .report
            .notes
            .iter()
            .chain(&r.report.skipped)
            .map(|n| format!("{}: {}", n.what, n.reason))
            .collect();
        all.sort();
        all
    };
    assert_eq!(said(&back), said(&flat), "{name}");
    // The raised and the ones that came with elevations of their own.
    let elevated = back
        .report
        .source
        .iter()
        .find(|f| f.label == "Kotlu nesne")
        .map_or(0, |f| f.value.parse().expect("a count"));
    let had = flat
        .entities
        .iter()
        .zip(&given)
        .filter(|(e, given)| **given || kentos_formats::import::has_elevation(e))
        .count();
    assert_eq!(elevated, had, "{name}");
    given.iter().filter(|g| **g).count()
}

#[test]
fn every_kind_in_a_plane_and_every_curve_reads_back_at_its_zs() {
    // The kinds' own list: circles, arcs, ellipses, texts, splines (one closed), NURBS curves (with fit points and
    // periodic), hatches and every style of dimension.
    assert_eq!(reads_back_raised("objects", input(objects())), 22);
    // The writer's fixtures: texts and attributes' inserts; paragraphs (MTEXT); texts along a curve (a block of
    // letters); leaders (their vertices and note, an arrow's block); tables (an INSERT of a block); dimensions;
    // hatches; the styles' texts, dimensions and inserts. Each object of a kind that takes a Z is raised.
    for (name, n) in [
        ("texts", 16),
        ("paragraphs", 6),
        ("curved", 3),
        ("leaders", 18),
        ("tables", 3),
        ("dimensions", 7),
        ("hatches", 6),
        ("styles", 15),
    ] {
        assert_eq!(reads_back_raised(name, fixture_input(name)), n, "{name}");
    }
    // Blocks' inserts, one mirrored, scaled and turned; the block kept, its objects in its plan (the third insert
    // places a block the export does not have: left out of this).
    let mut blocks = lights();
    blocks.entities.truncate(2);
    assert_eq!(reads_back_raised("lights", blocks), 2);
}

/// The file's own groups: each kind's Z where DXF keeps it, a 0 that is a height marked as data in KentOS's data, a
/// point without a Z written at 0 and named there.
#[test]
fn the_zs_are_dxf_s_own_groups() {
    let mut circle = objects().remove(8);
    let mut zero = circle.clone();
    raise(&mut circle, 12.5);
    raise(&mut zero, 0.0);
    let Some(Entity::Spline(mut spline)) = objects()
        .into_iter()
        .find(|e| matches!(e, Entity::Spline(_)))
    else {
        panic!("a spline")
    };
    spline.zs = Some(vec![Some(1.5), None, Some(2.5), Some(3.5), Some(4.5)]);
    let Some(Entity::Nurbs(mut nurbs)) = objects()
        .into_iter()
        .find(|e| matches!(e, Entity::Nurbs(_)))
    else {
        panic!("a NURBS curve")
    };
    nurbs.zs = Some(vec![Some(7.0), Some(8.0), None]);
    nurbs.fit_zs = Some(vec![Some(7.0), Some(9.0)]);
    let (text, report) = write(&input(vec![
        circle,
        zero,
        Entity::Spline(spline),
        Entity::Nurbs(nurbs),
    ]));
    let p = pairs(&text);
    let circles = entities_of(&p, "CIRCLE");
    assert_eq!(group(&circles[0], 30), Some("12.5"));
    assert!(!circles[0].contains(&(1000, "z")));
    assert_eq!(group(&circles[1], 30), Some("0.0"));
    assert!(circles[1].contains(&(1000, "z")), "{:?}", circles[1]);
    let splines = entities_of(&p, "SPLINE");
    let zs = |e: &Vec<(i32, &str)>, code: i32| -> Vec<f64> {
        e.iter()
            .filter(|x| x.0 == code)
            .map(|x| x.1.parse().expect("a number"))
            .collect()
    };
    // KentOS's own curve: its fit points at their Zs, the second at 0 and named; its control points at the same
    // curve's Zs in space (none where one it is built from is missing: 0).
    assert_eq!(zs(&splines[0], 31), [1.5, 0.0, 2.5, 3.5, 4.5]);
    assert_eq!(zs(&splines[0], 30).len(), 3 * 4 + 1);
    // The points without a Z, a bit each (hexadecimal).
    let noz = |e: &Vec<(i32, &str)>| {
        let at = e.iter().position(|x| *x == (1000, "noz")).expect("noz");
        e[at + 1].1.to_owned()
    };
    assert_eq!(noz(&splines[0]), "2");
    // The NURBS curve: its control points', then its fit points'; the third control point is named.
    assert_eq!(zs(&splines[1], 30), [7.0, 8.0, 0.0]);
    assert_eq!(zs(&splines[1], 31), [7.0, 9.0]);
    assert_eq!(noz(&splines[1]), "4");
    // And the writer says the points written at 0.
    assert!(
        report
            .notes
            .iter()
            .any(|n| n.what == "Kotsuz köşe" && n.count == 2),
        "{:?}",
        report.notes
    );
}

/// A KentOS insert scales its block in the plan, not in Z (docs/adr/9407 decision 3): its heights rise by the insert's
/// Z and stay their own. Written so (its Z scale 1), the file puts them there too; read back, it stays a block. So
/// does a flat block that places one with heights ("Küme" places "Direk").
#[test]
fn a_scaled_insert_of_a_block_with_heights_leaves_its_heights_unscaled() {
    let post = Entity::Line(LineEntity {
        ma: None,
        mb: None,
        base: base(""),
        a: v(0.0, 0.0),
        b: v(1.0, 0.0),
        za: Some(1.0),
        zb: Some(2.0),
    });
    let inner = insert("", 1, tm(0.0, 0.0), 1.0, 0.0, false);
    let blocks = vec![
        definition(1, "Direk", v(0.0, 0.0), vec![post]),
        definition(2, "Küme", v(0.0, 0.0), vec![inner]),
    ];
    for (block, name) in [(1, "Direk"), (2, "Küme")] {
        let mut placed = insert("yapi", block, tm(10.0, 20.0), 2.0, 0.0, false);
        *placed.plane_z_mut().expect("an insert's plane") = Some(10.0);
        let sent = DxfWriteInput {
            blocks: blocks.clone(),
            ..input(vec![placed])
        };
        let (text, _) = write(&sent);
        let r = read(&text);
        let [Entity::Insert(i)] = r.entities.as_slice() else {
            panic!("{name}: {:?}", r.entities)
        };
        assert_eq!((i.scale, i.z), (2.0, Some(10.0)), "{name}");
        // Opened (Blokları patlat), the post stands at 10 + 1 and 10 + 2, as KentOS's Patlat puts it.
        let opened = dxf::read(
            text.as_bytes(),
            &DxfReadOptions {
                explode_blocks: true,
                ..Default::default()
            },
        )
        .expect("read");
        let [Entity::Line(l)] = opened.entities.as_slice() else {
            panic!("{name}: {:?}", opened.entities)
        };
        assert_eq!((l.za, l.zb), (Some(11.0), Some(12.0)), "{name}");
    }
}
