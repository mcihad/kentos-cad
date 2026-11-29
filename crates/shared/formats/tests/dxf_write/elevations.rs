//! Elevations, paths and multi-part areas written and read back (dxf_write.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

/// A drawing without elevations is the file it was before elevations were
/// (docs/adr/0142): the same bytes, so nothing an old reader was given changes.
/// The length and fingerprint are those the writer gave for `objects()` before
/// the elevations existed (without the NURBS curves, which came later, docs/adr/0259), with two changes since: a
/// polyline's 70 carries PLINEGEN (128; docs/adr/0313 §5), two bytes more in each of its six polylines' groups; a
/// text in KentOS's own face carries its Arial fit in its 41 and its KENTOS data (docs/adr/8046 §2), 134 bytes more; a
/// TrueType text's 40 is its capitals' height (§3), 11 bytes more; so is a dimension's DIMTXT, 140 bytes more; an
/// aligned text's point is lowered so its baseline stays, its own point kept, 1 bytes more; a spline's last knot, its
/// chord's length, is the nearest double (docs/adr/9403 §6: a last place away in its six places), 12 bytes fewer.
#[test]
fn a_drawing_without_elevations_is_written_byte_for_byte_as_before() {
    let old: Vec<Entity> = objects()
        .into_iter()
        .filter(|e| !matches!(e, Entity::Nurbs(_)))
        .collect();
    let (bytes, report) = dxf::write(&input(old));
    if frozen::kept("dxf-without-elevations.dxf", &bytes) {
        return;
    }
    assert_eq!(frozen::print(&bytes), (38300, 0xc991_46ae_9db3_425d));
    // And it says nothing of elevations.
    assert!(
        report
            .notes
            .iter()
            .all(|n| n.what != "Kot (Z)" && n.what != "Kotsuz köşe")
    );
}

#[test]
fn elevations_read_back_as_the_same_objects() {
    let objects = elevated();
    let (text, report) = write(&input(objects.clone()));
    let r = read(&text);
    assert_eq!(r.entities.len(), objects.len(), "{:#?}", r.report);
    for (i, (got, sent)) in r.entities.iter().zip(&objects).enumerate() {
        let mut want = expected(sent, &layer_name);
        // Arcs at several heights were written without: the arcs stayed, the heights did not.
        if i == 8 {
            let Entity::Polyline(p) = &mut want else {
                panic!()
            };
            p.zs = None;
        }
        assert_eq!(*got, want, "object {i}");
    }
    assert!(r.report.skipped.is_empty(), "{:?}", r.report.skipped);
    // How many objects have elevations is a fact of the file, as it comes back.
    assert!(
        r.report
            .source
            .iter()
            .any(|f| (f.label.as_str(), f.value.as_str()) == ("Kotlu nesne", "8")),
        "{:?}",
        r.report.source
    );
    // The writer says what it did with them.
    let noted: Vec<(&str, u32)> = report
        .notes
        .iter()
        .map(|n| (n.what.as_str(), n.count))
        .collect();
    let n = |what: &str, part: &str| {
        report
            .notes
            .iter()
            .find(|i| i.what == what && i.reason.contains(part))
            .map(|i| i.count)
    };
    assert_eq!(n("Kot (Z)", "LINE'ın Z'si"), Some(3), "{noted:?}");
    assert_eq!(
        n("Kot (Z)", "3B çoklu çizgi (POLYLINE) olarak"),
        Some(3),
        "{noted:?}"
    );
    assert_eq!(n("Kot (Z)", "köşe kotları aynı"), Some(2), "{noted:?}");
    assert_eq!(n("Kot (Z)", "köşe kotları farklı"), Some(1), "{noted:?}");
    assert_eq!(n("Kotsuz köşe", "0 yazıldı"), Some(3), "{noted:?}");
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
}

#[test]
fn a_path_with_elevations_is_a_3d_polyline_and_a_line_holds_its_ends_heights() {
    let all = elevated();
    let (text, _) = write(&input(all[..6].to_vec()));
    let p = pairs(&text);
    // The lines: each end's Z, 0 where an end has none.
    let lines = entities_of(&p, "LINE");
    let z = |l: &Vec<(i32, &str)>| {
        (
            group(l, 30).map(|s| s.parse::<f64>().expect("z")),
            group(l, 31).map(|s| s.parse::<f64>().expect("z")),
        )
    };
    assert_eq!(z(&lines[0]), (Some(105.5 + 1.0 / 3.0), Some(-107.25)));
    assert_eq!(z(&lines[1]), (Some(0.0), Some(12.0)));
    // The paths and the area's outline and elevated hole: 3D polylines (the flat hole stays a LWPOLYLINE), each closed by its own flag.
    let polylines = entities_of(&p, "POLYLINE");
    assert_eq!(polylines.len(), 4);
    let flags: Vec<&str> = polylines.iter().filter_map(|e| group(e, 70)).collect();
    assert_eq!(flags, ["8", "8", "9", "9"]);
    assert!(polylines.iter().all(|e| group(e, 100) == Some("AcDbEntity")
        && e.contains(&(100, "AcDb3dPolyline"))
        && group(e, 66) == Some("1")));
    assert_eq!(entities_of(&p, "LWPOLYLINE").len(), 1);
    // A vertex has its own Z, 0 where it has none, and every VERTEX and SEQEND has a handle, an owner and a layer of its own.
    let vertices = entities_of(&p, "VERTEX");
    assert_eq!(vertices.len(), 4 + 3 + 4 + 4);
    let first: Vec<f64> = vertices[..4]
        .iter()
        .map(|v| group(v, 30).expect("z").parse().expect("z"))
        .collect();
    assert_eq!(first, [10.0, 0.0, 12.5 + 1.0 / 3.0, -3.0]);
    assert!(
        vertices
            .iter()
            .all(|v| v.contains(&(100, "AcDb3dPolylineVertex"))
                && group(v, 70) == Some("32")
                && group(v, 330).is_some()
                && group(v, 8).is_some())
    );
    let ends = entities_of(&p, "SEQEND");
    assert_eq!(ends.len(), 4);
    // KentOS's data rides between a polyline's header and its vertices: the vertex without an elevation (the
    // second), the label and the attribute.
    let header = &polylines[0];
    assert!(
        header.contains(&(1001, "KENTOS"))
            && header.contains(&(1000, "label"))
            && header.contains(&(1000, "attr"))
    );
    let at = header
        .iter()
        .position(|x| *x == (1000, "noz"))
        .expect("noz");
    assert_eq!(header[at + 1], (1000, "2"));
    // Handles stay unique, owners real, in a drawing of nothing else.
    let handles: Vec<&str> = p.iter().filter(|x| x.0 == 5).map(|x| x.1).collect();
    let unique: HashSet<&str> = handles.iter().copied().collect();
    assert_eq!(unique.len(), handles.len());
    assert!(
        p.iter()
            .filter(|x| x.0 == 330 && x.1 != "0")
            .all(|x| unique.contains(x.1))
    );
}

#[test]
fn a_path_with_arcs_keeps_them_and_holds_one_elevation_at_most() {
    let all = elevated();
    let (text, _) = write(&input(vec![all[6].clone(), all[7].clone(), all[8].clone()]));
    let p = pairs(&text);
    assert!(entities_of(&p, "POLYLINE").is_empty());
    let lw = entities_of(&p, "LWPOLYLINE");
    assert_eq!(lw.len(), 3);
    // At one height it is the LWPOLYLINE's own elevation (38), 0 too (KentOS's data says it is on purpose); at several, none.
    assert_eq!(group(&lw[0], 38), Some("250.5"));
    assert_eq!(group(&lw[1], 38), Some("0.0"));
    assert!(lw[1].contains(&(1000, "z")));
    assert_eq!(group(&lw[2], 38), None);
    // The arcs are there in all three.
    assert!(lw.iter().all(|e| e.iter().any(|x| x.0 == 42)));
}

#[test]
fn what_cannot_be_written_is_left_out_and_said() {
    let bad = |za: f64| {
        Entity::Line(LineEntity {
            ma: None,
            mb: None,
            base: base("parsel"),
            a: tm(0.0, 0.0),
            b: tm(1.0, 1.0),
            za: Some(za),
            zb: None,
        })
    };
    let path = Entity::Polyline(PathEntity {
        space_separator: None,
        ms: None,
        base: base("yol"),
        pts: vec![tm(0.0, 0.0), tm(1.0, 0.0)],
        bulges: None,
        holes: None,
        zs: Some(vec![Some(1.0), Some(f64::INFINITY)]),
        parts: None,
        closed: false,
        widths: None,
    });
    let (text, report) = write(&input(vec![bad(f64::NAN), path, bad(5.0)]));
    let r = read(&text);
    // The two objects with a height that is no number are not written; the line with a good one is.
    assert_eq!(r.entities.len(), 1);
    assert_eq!(
        report
            .skipped
            .iter()
            .map(|i| (i.what.as_str(), i.count))
            .collect::<Vec<_>>(),
        [("Çizgi", 1), ("Çoklu çizgi", 1)]
    );
    // A list of elevations that does not match the vertices is flat: nothing to write it from.
    let short = Entity::Polyline(PathEntity {
        space_separator: None,
        ms: None,
        base: base("yol"),
        pts: vec![tm(0.0, 0.0), tm(1.0, 0.0), tm(2.0, 0.0)],
        bulges: None,
        holes: None,
        zs: Some(vec![Some(1.0)]),
        parts: None,
        closed: false,
        widths: None,
    });
    let (text, _) = write(&input(vec![short]));
    assert!(entities_of(&pairs(&text), "POLYLINE").is_empty());
}

/// A multi-part area (docs/adr/0143): DXF has no such object, so each part
/// is a closed polyline carrying the object's data, its holes linked to it.
/// Read back, the parts are areas of their own, each with its holes.
#[test]
fn a_multi_part_area_is_one_closed_polyline_a_part() {
    let ring = |x: f64| {
        vec![
            tm(x, 0.0),
            tm(x + 10.0, 0.0),
            tm(x + 10.0, 10.0),
            tm(x, 10.0),
        ]
    };
    let hole = RingGeometry {
        pts: vec![tm(22.0, 2.0), tm(24.0, 2.0), tm(24.0, 4.0)],
        bulges: None,
        zs: None,
    };
    let area = Entity::Polygon(PathEntity {
        space_separator: None,
        ms: None,
        base: with("parsel", |b| {
            b.attrs.insert("Ada".into(), "101".into());
            b.label = Some("101/5".into());
        }),
        pts: ring(0.0),
        bulges: None,
        holes: None,
        zs: None,
        parts: Some(vec![kentos_contracts::AreaPart {
            ms: None,
            pts: ring(20.0),
            bulges: None,
            holes: Some(vec![hole.clone()]),
            zs: None,
        }]),
        closed: false,
        widths: None,
    });
    let (text, report) = write(&input(vec![area]));
    assert_eq!(entities_of(&pairs(&text), "LWPOLYLINE").len(), 3);
    assert!(
        report.notes.iter().any(|n| n.what == "Çok parçalı alan"),
        "{:?}",
        report.notes
    );
    assert_eq!(report.counts.get("polygon"), Some(&1));
    let back = read(&text);
    let areas: Vec<&PathEntity> = back
        .entities
        .iter()
        .map(|e| match e {
            Entity::Polygon(p) => p,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(areas.len(), 2);
    assert_eq!(
        (areas[0].pts.clone(), areas[0].holes.clone()),
        (ring(0.0), None)
    );
    assert_eq!(
        (areas[1].pts.clone(), areas[1].holes.clone()),
        (ring(20.0), Some(vec![hole]))
    );
    for a in areas {
        assert_eq!(
            (
                a.base.attrs.get("Ada").map(String::as_str),
                a.base.label.as_deref()
            ),
            (Some("101"), Some("101/5"))
        );
    }
}
