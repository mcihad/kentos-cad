//! Objects, blocks, inserts, hatches, layers and heights read from DXF (dxf.rs holds their helpers.)

use super::*;

/// Hand-authored LTYPE/STYLE tags: no TEXT entity uses these resources.
/// Group 50 is degrees, independently of a round trip through our writer.
#[test]
fn complex_linetypes_retain_style_only_resources_shape_files_and_physical_parameters() {
    let r = dxf::read(
        &fixture("complex-ltype-resources.dxf"),
        &DxfReadOptions {
            unit: Some(kentos_contracts::DrawingUnit::M),
            scale: Some(50.),
            ..Default::default()
        },
    )
    .unwrap();
    let fixed = r
        .text_styles
        .iter()
        .find(|s| s.name == "Utility Text")
        .expect("style used only by linetype");
    // 200 mm / 50 => 4 paper mm of capitals; in Barlow (its file) they are 0.7 of the em, KentOS's height
    // (docs/adr/8046 §3).
    assert!(
        fixed.height.is_some_and(|h| (h - 4.0 / 0.7).abs() < 1e-12),
        "{:?}",
        fixed.height
    );
    assert_eq!(fixed.font_file.as_deref(), Some("Barlow-Regular.ttf"));
    assert_eq!(fixed.width_factor, Some(0.8));
    assert_eq!(fixed.oblique, Some(12.));
    assert!(r.text_styles.iter().any(|s| s.name == "Variable Text"));
    let pattern = |name: &str| r.line_types.iter().find(|p| p.name == name).unwrap();
    let text = |name: &str| {
        pattern(name)
            .elements
            .iter()
            .find_map(|e| e.text.as_ref())
            .unwrap()
    };
    assert_eq!(text("FIXED_TEXT").style, "UTILITY TEXT");
    assert_eq!(text("FIXED_TEXT").place.scale, 2.); // fixed STYLE height: S is dimensionless
    assert!((text("FREE_TEXT").place.scale - 0.0002).abs() < 1e-12);
    for name in ["FIXED_TEXT", "FREE_TEXT"] {
        let p = &text(name).place;
        assert!((p.rotation - 90.).abs() < 1e-12);
        assert!(p.absolute);
        assert_eq!((p.x, p.y), (0.01, -0.005));
        assert_eq!(pattern(name).elements[0].length, 0.1);
    }
    assert!(text("FIXED_TEXT").place.upright);
    assert!(!text("FREE_TEXT").place.upright);
    let shapes: Vec<_> = pattern("SHAPES")
        .elements
        .iter()
        .filter_map(|e| e.shape.as_ref())
        .collect();
    assert_eq!(shapes.len(), 2);
    assert_eq!((&*shapes[0].name, &*shapes[0].file), ("132", "fence.shx"));
    assert_eq!((&*shapes[1].name, &*shapes[1].file), ("3", "pipes.shx"));
    for shape in shapes {
        assert!((shape.place.rotation - 45.).abs() < 1e-12);
    }
}

#[test]
fn every_kind_with_layers_colours_and_the_turkish_code_page() {
    let r = read("entities.dxf");
    let facts: Vec<(&str, &str)> = r
        .report
        .source
        .iter()
        .map(|f| (f.label.as_str(), f.value.as_str()))
        .collect();
    assert!(facts.contains(&("Sürüm", "DXF 2000 (AC1015)")), "{facts:?}");
    assert!(facts.contains(&("Karakter kodlaması", "Windows-1254 (Türkçe)")));
    assert!(facts.contains(&("Birim ($INSUNITS)", "metre")));

    let layer = |n: &str| {
        r.layers
            .iter()
            .find(|l| l.name == n)
            .unwrap_or_else(|| panic!("layer {n}"))
    };
    assert_eq!(
        (layer("PARSEL").color.as_str(), layer("PARSEL").line_weight),
        ("aci:1", Some(0.35))
    );
    let road = layer("Yol ekseni");
    assert_eq!(
        (road.color.as_str(), road.visible, road.line_type),
        ("aci:5", false, LineType::Dashed)
    );
    assert!(layer("Kot").locked);
    // The Turkish name came through Windows-1254; a frozen layer is frozen, its eye open (docs/adr/0311 §1).
    assert!(layer("Yazı").frozen == Some(true) && layer("Yazı").visible);
    assert_eq!(layer("0").color, "ink");

    let e = &r.entities;
    let Entity::Line(l) = &e[0] else {
        panic!("{:?}", e[0])
    };
    // Coordinates bit for bit.
    assert_eq!(
        (l.a, l.b),
        (v(452000.125, 4412000.5), v(452010.25, 4412005.75))
    );
    assert_eq!(l.base.layer_id, "PARSEL");
    let Entity::Polygon(p) = &e[1] else {
        panic!("{:?}", e[1])
    };
    assert_eq!(p.pts.len(), 4);
    assert_eq!(p.bulges, Some(vec![0.0, 0.5, 0.0, 0.0]));
    let Entity::Polyline(p) = &e[2] else {
        panic!("{:?}", e[2])
    };
    assert_eq!(p.bulges, Some(vec![-1.0, 0.0]));
    // Its constant width (43) is every edge's; an open line's last vertex has none (docs/adr/0258 §2).
    assert_eq!(p.widths, Some(vec![[0.5, 0.5], [0.5, 0.5], [0.0, 0.0]]));
    let Entity::Polyline(p) = &e[3] else {
        panic!("{:?}", e[3])
    };
    assert_eq!(
        (p.pts.clone(), p.bulges.clone()),
        (
            vec![v(0.0, 0.0), v(4.0, 0.0), v(4.0, 4.0)],
            Some(vec![1.0, 0.0])
        )
    );
    let Entity::Circle(c) = &e[4] else {
        panic!("{:?}", e[4])
    };
    assert_eq!(
        (c.c, c.r, c.base.color.as_deref()),
        (v(100.0, 200.0), 2.5, Some("aci:1"))
    );
    let Entity::Arc(a) = &e[5] else {
        panic!("{:?}", e[5])
    };
    assert_eq!((a.a0, a.a1), (30.0 * PI / 180.0, 120.0 * PI / 180.0));
    let Entity::Ellipse(el) = &e[6] else {
        panic!("{:?}", e[6])
    };
    assert_eq!(
        (el.c, el.major, el.ratio, el.t0, el.t1),
        (v(50.0, 60.0), v(10.0, 0.0), 0.5, 0.0, PI)
    );
    let Entity::Spline(s) = &e[7] else {
        panic!("{:?}", e[7])
    };
    assert_eq!((s.pts.len(), s.closed), (4, false));
    // A control-point SPLINE is kept as the NURBS curve it is (docs/adr/0259 §4).
    let Entity::Nurbs(n) = &e[8] else {
        panic!("{:?}", e[8])
    };
    assert_eq!(
        (n.ctrl.first(), n.ctrl.last(), n.knots.len()),
        (
            Some(&v(0.0, 0.0)),
            Some(&v(2.0, 0.0)),
            n.ctrl.len() + n.degree as usize + 1
        )
    );
    let Entity::Point(pt) = &e[9] else {
        panic!("{:?}", e[9])
    };
    assert_eq!(
        (pt.p, pt.z, pt.base.layer_id.as_str()),
        (v(452001.0, 4412001.0), Some(105.25), "Kot")
    );
    let Entity::Point(pt) = &e[10] else {
        panic!("{:?}", e[10])
    };
    assert_eq!(pt.z, None);
    let Entity::Text(t) = &e[11] else {
        panic!("{:?}", e[11])
    };
    assert_eq!(
        (
            t.text.as_str(),
            t.p,
            t.height,
            t.rotation,
            t.base.color.as_deref()
        ),
        (
            "Ada 101 Ø20 İş",
            v(452005.0, 4412005.0),
            2.5,
            30.0,
            Some("aci:3")
        )
    );
    let Entity::Text(t) = &e[12] else {
        panic!("{:?}", e[12])
    };
    // An MTEXT is one multi-line text, its attachment point its box's (docs/adr/0182 §5).
    assert_eq!(
        (t.text.as_str(), t.p, t.align),
        (
            "Birinci satır\nIkinci satır",
            v(10.0, 20.0),
            Some(TextAlign::TopLeft)
        )
    );
    let Entity::Polygon(p) = &e[13] else {
        panic!("{:?}", e[13])
    };
    assert_eq!(
        p.pts,
        vec![v(0.0, 0.0), v(1.0, 0.0), v(1.0, 1.0), v(0.0, 1.0)]
    );
    let Entity::Xline(x) = &e[14] else {
        panic!("{:?}", e[14])
    };
    assert_eq!((x.p, x.dir), (v(5.0, 5.0), v(0.0, 1.0)));
    let Entity::Ray(x) = &e[15] else {
        panic!("{:?}", e[15])
    };
    assert!(near(x.dir, v(0.6, 0.8)));
    assert_eq!(e.len(), 16);

    assert!(skipped(&r, "IMAGE").is_some_and(|s| s.contains("raster")));
    assert!(skipped(&r, "Kâğıt uzayı nesnesi").is_none());
    assert_eq!(r.layouts.len(), 1);
    assert_eq!(r.layouts[0].entities.len(), 1);
    // Widths are read, no longer said lost (docs/adr/0258 §2).
    assert!(
        !r.report
            .notes
            .iter()
            .any(|n| n.what == "Genişlikli çoklu çizgi")
    );
    // A curve taken exactly is not said to be changed (docs/adr/0259 §4).
    assert!(
        !r.report
            .notes
            .iter()
            .any(|n| n.what == "Denetim noktalı eğri (SPLINE)")
    );
    assert_eq!(
        (
            count(&r, "text"),
            count(&r, "polygon"),
            count(&r, "polyline"),
            count(&r, "nurbs")
        ),
        (2, 2, 2, 1)
    );
    let b = r.bounds.expect("extent");
    assert!(b.max_x >= 452020.0 && b.min_x <= 0.0);
}

#[test]
fn the_mirrored_object_coordinate_system() {
    let r = read("ocs.dxf");
    let e = &r.entities;
    // x → −x; a counter-clockwise arc turns clockwise, so its ends swap.
    let Entity::Arc(a) = &e[0] else {
        panic!("{:?}", e[0])
    };
    assert_eq!((a.c, a.r), (v(-10.0, 5.0), 2.0));
    assert!(
        (a.a0 - PI / 2.0).abs() < 1e-15 && (a.a1 - PI).abs() < 1e-15,
        "{a:?}"
    );
    let Entity::Circle(c) = &e[1] else {
        panic!("{:?}", e[1])
    };
    assert_eq!((c.c, c.r), (v(-10.0, 5.0), 3.0));
    let Entity::Polyline(p) = &e[2] else {
        panic!("{:?}", e[2])
    };
    assert_eq!(
        (p.pts.clone(), p.bulges.clone()),
        (vec![v(-1.0, 0.0), v(-3.0, 0.0)], Some(vec![-1.0]))
    );
    let Entity::Text(t) = &e[3] else {
        panic!("{:?}", e[3])
    };
    assert_eq!((t.p, t.rotation), (v(-4.0, 1.0), 0.0));
    // The ellipse's minor axis is normal × major: it points down, so the arc runs from (0, −1) to (2, 0).
    let Entity::Ellipse(el) = &e[4] else {
        panic!("{:?}", e[4])
    };
    let at = |t: f64| {
        let m = v(-el.major.y * el.ratio, el.major.x * el.ratio);
        v(
            el.c.x + el.major.x * cos(t) + m.x * sin(t),
            el.c.y + el.major.y * cos(t) + m.y * sin(t),
        )
    };
    assert!(
        near(at(el.t0), v(0.0, -1.0)) && near(at(el.t1), v(2.0, 0.0)),
        "{el:?}"
    );
    assert!((el.ratio - 0.5).abs() < 1e-15);
}

/// blocks.dxf with its blocks kept (docs/adr/0144 §5), worked out by hand:
/// NO, KAPI, DAIRE and KENDI are definitions 1–4 in the file's order, their
/// objects on layer 0 (NO's BYBLOCK circle takes no colour: the insert's);
/// KAPI holds NO as an insert (at 10, 0; twice as large; a quarter turn) and
/// its point at Z 1.5. In the drawing KAPI's insert stands at (1000, 2000),
/// turned a quarter, blue, at its Z of 100 (docs/adr/9407 decision 27): the
/// point stays at 1.5 in its definition, at 101.5 in the drawing as the file
/// puts it. NO's 2 × 2 array is opened as before, and said; DAIRE's unequal
/// scales are its insert's; KENDI's insert of itself is left out of its
/// definition; YOK has no definition.
#[test]
fn blocks_are_kept_as_definitions_and_inserts_place_them() {
    let r = read("blocks.dxf");
    let names: Vec<(&str, BlockId)> = r.blocks.iter().map(|b| (b.name.as_str(), b.id)).collect();
    let id = |n: u8| {
        let mut bytes = [0u8; 16];
        bytes[15] = n;
        BlockId(bytes)
    };
    assert_eq!(
        names,
        [
            ("NO", id(1)),
            ("KAPI", id(2)),
            ("DAIRE", id(3)),
            ("KENDI", id(4))
        ]
    );
    let no = &r.blocks[0];
    assert_eq!((no.base.x, no.base.y), (1.0, 1.0));
    let [Entity::Circle(c), Entity::Line(l)] = no.entities.as_slice() else {
        panic!("{:?}", no.entities)
    };
    assert_eq!(
        (
            c.c,
            c.r,
            c.base.color.as_deref(),
            c.base.layer_id.as_str(),
            c.base.id
        ),
        (v(1.0, 1.0), 0.5, None, "", 1)
    );
    // On 0: the block's layer (none of its own); on DETAY: named, for Patlat.
    assert_eq!(
        (l.a, l.b, l.base.layer_id.as_str(), l.base.id),
        (v(1.0, 1.0), v(2.0, 1.0), "DETAY", 2)
    );
    let [Entity::Insert(inner), Entity::Point(pt)] = r.blocks[1].entities.as_slice() else {
        panic!("{:?}", r.blocks[1].entities)
    };
    assert_eq!(
        (
            inner.block,
            inner.p,
            inner.scale,
            inner.rotation,
            inner.mirror
        ),
        (id(1), v(10.0, 0.0), 2.0, PI / 2.0, false)
    );
    assert_eq!((pt.p, pt.z), (v(3.0, 4.0), Some(1.5)));
    assert!(
        r.blocks[3].entities.is_empty(),
        "KENDI's insert of itself is left out"
    );

    /// An insert as the test reads it: its block, where, scale, turn, layer and colour.
    type Placed<'a> = (BlockId, Vec2, f64, f64, &'a str, Option<&'a str>);
    let inserts: Vec<Placed> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Insert(i) => Some((
                i.block,
                i.p,
                i.scale,
                i.rotation,
                i.base.layer_id.as_str(),
                i.base.color.as_deref(),
            )),
            _ => None,
        })
        .collect();
    // KAPI carries a height (its point at 1.5) and its insert stands at 100: the insert keeps its Z, so it is kept,
    // and its point stays in the definition (docs/adr/9407 decision 27).
    assert_eq!(
        inserts,
        [
            (
                id(2),
                v(1000.0, 2000.0),
                1.0,
                PI / 2.0,
                "KAPILAR",
                Some("aci:5")
            ),
            (id(1), v(0.0, 0.0), 1.0, 0.0, "DIZI", None),
            (id(1), v(10.0, 0.0), 1.0, 0.0, "DIZI", None),
            (id(1), v(0.0, 20.0), 1.0, 0.0, "DIZI", None),
            (id(1), v(10.0, 20.0), 1.0, 0.0, "DIZI", None),
            (id(3), v(50.0, 50.0), 3.0, 0.0, "0", None),
            (id(4), v(0.0, 0.0), 1.0, 0.0, "0", None),
        ]
    );
    let zs: Vec<Option<f64>> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Insert(i) => Some(i.z),
            _ => None,
        })
        .collect();
    // The others at the file's 0, no elevation (decision 27's zero rule).
    assert_eq!(zs, [Some(100.0), None, None, None, None, None, None]);
    assert!(!r.entities.iter().any(|e| matches!(e, Entity::Point(_))));
    // DAIRE's unequal scales stay its insert's own y factor (docs/adr/0315 §3).
    let daire = r
        .entities
        .iter()
        .find_map(|e| match e {
            Entity::Insert(i) if i.block == id(3) => Some(i),
            _ => None,
        })
        .expect("DAIRE's insert");
    assert!(daire.y_scale.is_some_and(|y| y != 3.0), "{daire:?}");
    // NO's array is four placements of NO (docs/adr/9518); the NO inside KAPI stays in KAPI's definition.
    let circles = r
        .entities
        .iter()
        .filter(|e| matches!(e, Entity::Circle(_)))
        .count();
    assert_eq!(circles, 0);
    let notes: Vec<&str> = r.report.notes.iter().map(|n| n.reason.as_str()).collect();
    assert!(
        notes.contains(&"her yerleştirmesi ayrı blok olarak alındı"),
        "{notes:?}"
    );
    assert!(
        !notes.iter().any(|n| n.contains("kotlu bloğun")),
        "{notes:?}"
    );
    // NO's line on DETAY follows DETAY as other programs draw it: nothing to say (docs/adr/0315 §2).
    assert!(r.report.notes.iter().all(|n| n.what != "Blok (BLOCK)"));
    let reasons: Vec<&str> = r.report.skipped.iter().map(|s| s.reason.as_str()).collect();
    assert!(
        reasons
            .iter()
            .any(|s| s.contains("“KENDI” bloğu kendini içeriyor")),
        "{reasons:?}"
    );
    assert!(
        reasons
            .iter()
            .any(|s| s.contains("“YOK” blok tanımı dosyada yok")),
        "{reasons:?}"
    );
    let facts: Vec<(&str, &str)> = r
        .report
        .source
        .iter()
        .map(|f| (f.label.as_str(), f.value.as_str()))
        .collect();
    // DAIRE is placed now that its stretched insert is kept, KAPI now that its insert keeps its Z.
    assert!(facts.contains(&("Blok", "4 tanım")), "{facts:?}");
    // Blokları patlat: no definition, every insert opened; KAPI's point stands at 101.5 as the file puts it.
    let open = opened("blocks.dxf");
    assert!(open.blocks.is_empty());
    assert!(!open.entities.iter().any(|e| matches!(e, Entity::Insert(_))));
    let point = open.entities.iter().find_map(|e| match e {
        Entity::Point(p) => Some((p.p, p.z, p.base.layer_id.clone())),
        _ => None,
    });
    assert_eq!(
        point,
        Some((v(996.0, 2003.0), Some(101.5), "KAPILAR".to_string()))
    );
}

#[test]
fn an_anonymous_block_is_a_block_and_a_table_s_own_is_none() {
    // A dynamic block's copy the file does not name the source of (docs/adr/9518), one nothing places and a table's
    // own drawing: the placed one is a block with a name of its own.
    let block = |name: &'static str| {
        groups(&[
            (0, "BLOCK"),
            (2, name),
            (70, "1"),
            (10, "0"),
            (20, "0"),
            (0, "LINE"),
            (8, "0"),
            (10, "0"),
            (20, "0"),
            (11, "1"),
            (21, "0"),
            (0, "ENDBLK"),
        ])
    };
    let blocks = ["*U1", "*U2", "*T1"].into_iter().flat_map(block).collect();
    let entities = groups(&[
        (0, "INSERT"),
        (8, "0"),
        (2, "*U1"),
        (10, "5"),
        (20, "5"),
        (0, "INSERT"),
        (8, "0"),
        (2, "*T1"),
        (10, "7"),
        (20, "7"),
    ]);
    let bytes = dxf_of(&[("BLOCKS", blocks), ("ENTITIES", entities)]);
    let r = dxf::read(&bytes, &DxfReadOptions::default()).expect("read");
    let [b] = r.blocks.as_slice() else {
        panic!("{:?}", r.blocks)
    };
    assert_eq!((b.name.as_str(), b.entities.len()), ("Adsız U1", 1));
    let [Entity::Insert(i), Entity::Line(l)] = r.entities.as_slice() else {
        panic!("{:?}", r.entities)
    };
    assert_eq!((i.block, i.p), (b.id, v(5.0, 5.0)));
    assert_eq!((l.a, l.b), (v(7.0, 7.0), v(8.0, 7.0)));
    let notes: Vec<&str> = r.report.notes.iter().map(|n| n.reason.as_str()).collect();
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("dosyadaki o anki biçimiyle blok olarak alındı")),
        "{notes:?}"
    );
}

#[test]
fn nested_and_array_inserts_with_attributes() {
    let r = opened("blocks.dxf");
    let circles: Vec<(Vec2, f64, Option<String>, String)> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Circle(c) => Some((c.c, c.r, c.base.color.clone(), c.base.layer_id.clone())),
            _ => None,
        })
        .collect();
    // KAPI at (1000, 2000) turned 90°, holding NO at (10, 0) turned 90° and scaled 2: the circle lands at (1000, 2010), r 1.
    assert_eq!(
        circles[0],
        (
            v(1000.0, 2010.0),
            1.0,
            Some("ink".to_string()),
            "KAPILAR".to_string()
        )
    );
    // The 2 × 2 array of NO, 10 apart in columns and 20 in rows.
    let array: Vec<Vec2> = circles[1..].iter().map(|c| c.0).collect();
    assert_eq!(
        array,
        vec![v(0.0, 0.0), v(10.0, 0.0), v(0.0, 20.0), v(10.0, 20.0)]
    );
    assert!(circles[1..].iter().all(|c| c.1 == 0.5 && c.3 == "DIZI"));
    let lines: Vec<(Vec2, Vec2, String)> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Line(l) => Some((l.a, l.b, l.base.layer_id.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        lines[0],
        (v(1000.0, 2010.0), v(998.0, 2010.0), "DETAY".to_string())
    );
    assert_eq!(lines.len(), 5);
    let point = r.entities.iter().find_map(|e| match e {
        Entity::Point(p) => Some((p.p, p.z, p.base.layer_id.clone())),
        _ => None,
    });
    // (3, 4) turned 90° and moved; its elevation 1.5 sits on the insert's 100.
    assert_eq!(
        point,
        Some((v(996.0, 2003.0), Some(101.5), "KAPILAR".to_string()))
    );
    let texts: Vec<&str> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Text(t) => Some(t.text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, vec!["P-7"]);
    let Some(Entity::Ellipse(el)) = r.entities.iter().find(|e| matches!(e, Entity::Ellipse(_)))
    else {
        panic!("no ellipse")
    };
    assert_eq!(
        (el.c, el.major, el.ratio, el.t0, el.t1),
        (v(50.0, 50.0), v(3.0, 0.0), 1.0 / 3.0, 0.0, 0.0)
    );
    assert!(skipped(&r, "Blok (INSERT)").is_some());
    let reasons: Vec<&str> = r.report.skipped.iter().map(|s| s.reason.as_str()).collect();
    assert!(
        reasons
            .iter()
            .any(|s| s.contains("“KENDI” bloğu kendini içeriyor")),
        "{reasons:?}"
    );
    assert!(
        reasons
            .iter()
            .any(|s| s.contains("“YOK” blok tanımı dosyada yok"))
    );
    assert!(skipped(&r, "Görünmez öznitelik (ATTRIB)").is_some());
    // An ASCII-only file reads the same in any code page; the report names the declared one.
    let facts: Vec<(&str, &str)> = r
        .report
        .source
        .iter()
        .map(|f| (f.label.as_str(), f.value.as_str()))
        .collect();
    assert!(
        facts.contains(&("Karakter kodlaması", "Windows-1254 (Türkçe)")),
        "{facts:?}"
    );
}

#[test]
fn hatches_with_islands_solid_fill_and_a_cross_pattern() {
    let r = read("hatch.dxf");
    let hatches: Vec<_> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Hatch(h) => Some(h),
            _ => None,
        })
        .collect();
    assert_eq!(hatches.len(), 3);
    let h = hatches[0];
    assert_eq!(
        h.ring,
        vec![v(0.0, 0.0), v(10.0, 0.0), v(10.0, 10.0), v(0.0, 10.0)]
    );
    let holes = h.holes.as_ref().expect("island");
    assert_eq!(holes.len(), 1);
    // The clockwise arc edge is stored mirrored: it dips through (5, 5).
    assert!(
        holes[0].iter().any(|p| near(*p, v(5.0, 5.0))),
        "{:?}",
        holes[0]
    );
    assert!(holes[0].iter().all(|p| p.y <= 7.0 + 1e-9));
    // A predefined pattern keeps its name and its families as the file gives them (docs/adr/0186 §9).
    let p = &h.pattern;
    assert_eq!(
        (p.kind, p.name.as_deref(), p.angle, p.scale),
        (HatchPatternType::Pattern, Some("ANSI31"), 0.0, Some(1.0))
    );
    let f = &p.lines.as_ref().expect("families")[0];
    assert!(
        f.angle == 45.0 && f.offset[0].abs() < 1e-9 && (f.offset[1] - 3.175).abs() < 1e-9,
        "{f:?}"
    );
    assert_eq!(hatches[1].pattern.kind, HatchPatternType::Solid);
    assert_eq!(hatches[1].ring.len(), 72);
    let net = &hatches[2].pattern;
    assert_eq!(
        (net.kind, net.name.as_deref()),
        (HatchPatternType::Pattern, Some("NET"))
    );
    let lines = net.lines.as_ref().expect("families");
    assert_eq!(
        lines
            .iter()
            .map(|l| (l.angle, l.offset))
            .collect::<Vec<_>>(),
        vec![(0.0, [0.0, 3.175]), (90.0, [0.0, 3.175])]
    );
}

#[test]
fn hatch_patterns_gradients_and_what_is_said() {
    let r = read("hatch-patterns.dxf");
    let hatches: Vec<_> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Hatch(h) => Some(h),
            _ => None,
        })
        .collect();
    assert_eq!(hatches.len(), 8);
    let pattern = |k: usize| &hatches[k].pattern;
    let lines = |k: usize| pattern(k).lines.clone().unwrap_or_default();
    // Predefined, turned 30° and twice as large, its dots and dashes.
    assert_eq!(
        (
            pattern(0).kind,
            pattern(0).name.as_deref(),
            pattern(0).angle,
            pattern(0).scale
        ),
        (HatchPatternType::Pattern, Some("ANSI36"), 30.0, Some(2.0))
    );
    assert!(
        same_families(
            &lines(0),
            &[family(
                45.0,
                [0.0, 0.0],
                [5.08, 1.905],
                &[7.9375, -1.5875, 0.0, -1.5875]
            )]
        ),
        "{:?}",
        lines(0)
    );
    // A custom pattern KentOS does not know is drawn from its own families.
    assert_eq!(
        (pattern(1).name.as_deref(), pattern(1).scale),
        (Some("KAROLAJ"), Some(0.5))
    );
    assert!(
        same_families(
            &lines(1),
            &[
                family(0.0, [0.0, 0.0], [0.0, 10.0], &[]),
                family(90.0, [2.0, 0.0], [0.0, 10.0], &[10.0, -10.0])
            ]
        ),
        "{:?}",
        lines(1)
    );
    // Gradients: the first colour is the hatch's own, the second the gradient's.
    let g = pattern(2).gradient.as_ref().expect("gradient");
    assert_eq!(
        (pattern(2).kind, g.shape, g.inverted, g.color2.as_str()),
        (
            HatchPatternType::Gradient,
            GradientShape::Spherical,
            false,
            "#7FB2E5"
        )
    );
    assert_eq!(hatches[2].base.color.as_deref(), Some("#FF0000"));
    let g = pattern(3).gradient.as_ref().expect("gradient");
    assert_eq!(
        (g.shape, g.inverted, g.color2.as_str()),
        (GradientShape::Linear, true, "#FFFFFF")
    );
    assert!(
        (pattern(3).angle - 30.0).abs() < 1e-9,
        "{}",
        pattern(3).angle
    );
    assert_eq!(hatches[3].base.color.as_deref(), Some("#0000FF"));
    // An associative hatch follows nothing; a pattern without its lines is the library's.
    assert!(hatches[4].assoc.is_none());
    assert_eq!(pattern(5).name.as_deref(), Some("LINE"));
    assert!(same_families(
        &lines(5),
        &[family(0.0, [0.0, 0.0], [0.0, 3.175], &[])]
    ));
    assert_eq!(pattern(5).scale, Some(2.0));
    // User-defined and doubled: crossed lines.
    assert_eq!(
        (pattern(6).kind, pattern(6).angle, pattern(6).spacing),
        (HatchPatternType::Cross, 15.0, 2.5)
    );
    // Seen from below (210 = 0, 0, −1): reflected, turned the other way.
    assert_eq!((pattern(7).angle, pattern(7).scale), (170.0, Some(1.0)));
    assert!(
        same_families(
            &lines(7),
            &[
                family(0.0, [0.0, 0.0], [0.0, -6.35], &[]),
                family(270.0, [0.0, 0.0], [6.35, -6.35], &[6.35, -6.35])
            ]
        ),
        "{:?}",
        lines(7)
    );
    let notes: Vec<&str> = r.report.notes.iter().map(|n| n.reason.as_str()).collect();
    for said in [
        "“INVCURVED” degradesi en yakın biçimle (doğrusal, ters) alındı",
        "ilişkili tarama ilişkisiz alındı; sınır nesnelerini izlemez",
        "“LINE” deseninin çizgileri dosyada yok; kitaplıktaki tanımıyla alındı",
    ] {
        assert!(notes.contains(&said), "{said}: {notes:?}");
    }
}

#[test]
fn a_dimension_is_its_block_exploded() {
    let r = read("dimension.dxf");
    assert_eq!(
        (
            count(&r, "line"),
            count(&r, "polygon"),
            count(&r, "text"),
            count(&r, "point")
        ),
        (1, 1, 1, 0)
    );
    assert!(r.entities.iter().all(|e| match e {
        Entity::Line(l) => l.base.layer_id == "OLCU",
        Entity::Polygon(p) => p.base.layer_id == "OLCU",
        Entity::Text(t) =>
            t.base.layer_id == "OLCU"
                && t.text == "10.00"
                // Standing on its MTEXT's attachment point, the bottom's centre (docs/adr/0145 §7).
                && t.p == v(5.0, 5.5)
                && t.align == Some(TextAlign::BottomCenter),
        _ => false,
    }));
    assert!(r.report.notes.iter().any(|n| n.what == "Ölçü (DIMENSION)"));
    assert!(skipped(&r, "Ölçü (DIMENSION)").is_some_and(|s| s.contains("çizim bloğu dosyada yok")));
}

#[test]
fn files_that_are_not_ascii_dxf_say_what_to_do() {
    let err = |bytes: &[u8]| {
        dxf::read(bytes, &DxfReadOptions::default())
            .err()
            .unwrap_or_default()
    };
    assert!(err(b"AC1027\x00\x00\x00binary").contains("DWG dosyası"));
    assert!(err(b"AutoCAD Binary DXF\r\n\x1a\x00").contains("ikili (binary) DXF"));
    assert!(err(b"Nokta 1 452000 4412000\n").contains("grup kodu bir sayı olmalı"));
    assert!(err(b"  1\nmerhaba\n").contains("DXF dosyası değil"));
    assert!(
        err(b"  0\nSECTION\n  2\nENTITIES\n  0\nLINE\n 10\n")
            .contains("dosya bir grup kodundan sonra bitiyor")
    );
}

#[test]
fn layer_names_are_spelled_as_the_layer_table_spells_them() {
    // DXF layer names ignore case: two lines on "PARSEL" and "parsel" belong to the table's "Parsel".
    let tables = groups(&[
        (0, "TABLE"),
        (2, "LAYER"),
        (0, "LAYER"),
        (2, "Parsel"),
        (70, "0"),
        (62, "1"),
        (6, "CONTINUOUS"),
        (0, "ENDTAB"),
    ]);
    let mut entities = Vec::new();
    for layer in ["PARSEL", "parsel"] {
        entities.extend(groups(&[
            (0, "LINE"),
            (8, layer),
            (10, "0"),
            (20, "0"),
            (11, "1"),
            (21, "1"),
        ]));
    }
    let r = dxf::read(
        &dxf_of(&[("TABLES", tables), ("ENTITIES", entities)]),
        &DxfReadOptions::default(),
    )
    .expect("read");
    assert_eq!(
        r.layers
            .iter()
            .map(|l| (l.name.as_str(), l.color.as_str(), l.count))
            .collect::<Vec<_>>(),
        vec![("Parsel", "aci:1", 2)]
    );
    assert!(
        r.entities
            .iter()
            .all(|e| matches!(e, Entity::Line(l) if l.base.layer_id == "Parsel"))
    );
}

#[test]
fn an_attribute_that_cannot_be_read_is_reported() {
    let blocks = groups(&[
        (0, "BLOCK"),
        (2, "B"),
        (70, "0"),
        (10, "0"),
        (20, "0"),
        (0, "POINT"),
        (8, "0"),
        (10, "1"),
        (20, "2"),
        (0, "ENDBLK"),
    ]);
    let entities = groups(&[
        (0, "INSERT"),
        (8, "K"),
        (66, "1"),
        (2, "B"),
        (10, "100"),
        (20, "200"),
        (0, "ATTRIB"),
        (8, "K"),
        (10, "abc"),
        (20, "0"),
        (40, "1"),
        (1, "P-1"),
        (0, "SEQEND"),
    ]);
    let r = dxf::read(
        &dxf_of(&[("BLOCKS", blocks), ("ENTITIES", entities)]),
        &DxfReadOptions {
            explode_blocks: true,
            ..DxfReadOptions::default()
        },
    )
    .expect("read");
    // The block's point arrives; the broken attribute is named with its line and why.
    assert!(
        matches!(r.entities.as_slice(), [Entity::Point(p)] if p.p == v(101.0, 202.0) && p.base.layer_id == "K")
    );
    let item = r
        .report
        .skipped
        .iter()
        .find(|s| s.what == "Blok özniteliği (ATTRIB)")
        .expect("reported");
    assert!(item.reason.contains("sayı okunamadı (grup 10"), "{item:?}");
    assert_eq!(item.lines.len(), 1);
}

#[test]
fn nested_blocks_that_draw_nothing_cannot_stall_the_reader() {
    // Eleven levels, each inserting the next ten times: 10¹⁰ inserts of a block holding only an
    // attribute definition. The walk stops at its limit and says so.
    let mut blocks = Vec::new();
    for k in 0..10 {
        blocks.extend(groups(&[
            (0, "BLOCK"),
            (2, &format!("L{k}")),
            (70, "0"),
            (10, "0"),
            (20, "0"),
        ]));
        for _ in 0..10 {
            blocks.extend(groups(&[
                (0, "INSERT"),
                (8, "0"),
                (2, &format!("L{}", k + 1)),
                (10, "1"),
                (20, "1"),
            ]));
        }
        blocks.extend(groups(&[(0, "ENDBLK")]));
    }
    blocks.extend(groups(&[
        (0, "BLOCK"),
        (2, "L10"),
        (70, "0"),
        (10, "0"),
        (20, "0"),
        (0, "ATTDEF"),
        (8, "0"),
        (0, "ENDBLK"),
    ]));
    let entities = groups(&[(0, "INSERT"), (8, "0"), (2, "L0"), (10, "0"), (20, "0")]);
    let bytes = dxf_of(&[("BLOCKS", blocks), ("ENTITIES", entities)]);
    let t0 = std::time::Instant::now();
    let opts = DxfReadOptions {
        max_entities: 1000,
        explode_blocks: true,
        ..DxfReadOptions::default()
    };
    let r = dxf::read(&bytes, &opts).expect("read");
    assert!(t0.elapsed().as_secs() < 5);
    assert!(r.entities.is_empty());
    assert!(
        r.report.skipped.iter().any(|s| s.what == "Blok (INSERT)"
            && s.reason.contains("8000 nesneden fazlasını dolaştırdı")),
        "{:?}",
        r.report.skipped
    );
}

#[test]
fn a_minsert_array_opens_by_columns_and_rows_and_is_capped() {
    let blocks = groups(&[
        (0, "BLOCK"),
        (2, "P"),
        (70, "0"),
        (10, "0"),
        (20, "0"),
        (0, "POINT"),
        (8, "0"),
        (10, "0"),
        (20, "0"),
        (0, "ENDBLK"),
    ]);
    let minsert = |cols: &str, rows: &str| {
        groups(&[
            (0, "INSERT"),
            (8, "D"),
            (2, "P"),
            (10, "0"),
            (20, "0"),
            (70, cols),
            (71, rows),
            (44, "2"),
            (45, "5"),
        ])
    };
    // The placements, and the points of an array opened.
    let points = |r: &ImportResult| -> Vec<Vec2> {
        r.entities
            .iter()
            .filter_map(|e| match e {
                Entity::Insert(i) => Some(i.p),
                Entity::Point(p) => Some(p.p),
                _ => None,
            })
            .collect()
    };
    let r = dxf::read(
        &dxf_of(&[("BLOCKS", blocks.clone()), ("ENTITIES", minsert("3", "2"))]),
        &DxfReadOptions::default(),
    )
    .expect("read");
    assert_eq!(
        points(&r),
        vec![
            v(0.0, 0.0),
            v(2.0, 0.0),
            v(4.0, 0.0),
            v(0.0, 5.0),
            v(2.0, 5.0),
            v(4.0, 5.0)
        ]
    );
    assert!(r.entities.iter().all(|e| matches!(e, Entity::Insert(_))));
    // More than 10 000 columns: exploded, 10 000 of each row, and the rest is reported.
    let r = dxf::read(
        &dxf_of(&[("BLOCKS", blocks), ("ENTITIES", minsert("10001", "2"))]),
        &DxfReadOptions::default(),
    )
    .expect("read");
    let pts = points(&r);
    assert_eq!(pts.len(), 20_000);
    assert_eq!(
        (
            pts.iter().filter(|p| p.y == 5.0).count(),
            pts.iter().map(|p| p.x).fold(0.0, f64::max)
        ),
        (10_000, 19_998.0)
    );
    assert!(skipped(&r, "Blok dizisi (MINSERT)").is_some_and(|s| s.contains("10001 × 2")));
}

#[test]
fn a_large_file_reads_in_one_pass() {
    let mut text = String::from("  0\nSECTION\n  2\nENTITIES\n");
    for i in 0..60_000 {
        text.push_str(&format!(
            "  0\nLINE\n  8\nL{}\n 10\n{i}.5\n 20\n{}.25\n 11\n{}\n 21\n0\n",
            i % 7,
            i * 2,
            i + 1
        ));
    }
    text.push_str("  0\nENDSEC\n  0\nEOF\n");
    let t0 = std::time::Instant::now();
    let r = dxf::read(text.as_bytes(), &DxfReadOptions::default()).expect("read");
    assert_eq!(r.entities.len(), 60_000);
    assert_eq!(r.layers.len(), 7);
    let Entity::Line(l) = &r.entities[59_999] else {
        panic!()
    };
    assert_eq!(l.a, v(59_999.5, 119_998.25));
    // Far below a second even unoptimised; a quadratic pass would take minutes.
    assert!(t0.elapsed().as_secs() < 20);
    let limit = DxfReadOptions {
        max_entities: 1000,
        ..DxfReadOptions::default()
    };
    let limited = dxf::read(text.as_bytes(), &limit).expect("read");
    assert_eq!(limited.entities.len(), 1000);
    // How many were left out, counted and said (docs/adr/9211).
    let left = limited
        .report
        .skipped
        .iter()
        .find(|i| i.what == "Nesne sınırı")
        .expect("said");
    assert_eq!(left.count, 59_000);
    assert!(
        left.reason
            .contains("ilk 1.000 nesne alındı, kalan 59.000 nesne alınmadı"),
        "{}",
        left.reason
    );
    assert!(
        skipped(&limited, "Blok (INSERT)").is_none(),
        "no nested block is blamed"
    );
}

#[test]
fn an_object_takes_its_own_line_weight_and_a_block_member_its_inserts() {
    // docs/adr/0139: 370 in hundredths of a mm; −1 BYLAYER and −3 the drawing's default are the
    // layer's; −2 BYBLOCK is the insert's, and an insert that says BYLAYER hands on its layer's.
    let tables = groups(&[
        (0, "TABLE"),
        (2, "LAYER"),
        (0, "LAYER"),
        (2, "KALIN"),
        (70, "0"),
        (62, "7"),
        (370, "70"),
        (0, "ENDTAB"),
    ]);
    let blocks = groups(&[
        (0, "BLOCK"),
        (2, "KAPI"),
        (8, "0"),
        (10, "0"),
        (20, "0"),
        (0, "LINE"),
        (8, "0"),
        (370, "-2"),
        (10, "0"),
        (20, "0"),
        (11, "1"),
        (21, "0"),
        (0, "LINE"),
        (8, "0"),
        (370, "18"),
        (10, "0"),
        (20, "1"),
        (11, "1"),
        (21, "1"),
        (0, "ENDBLK"),
    ]);
    let line = |weight: Option<&str>| {
        let mut g = vec![(0, "LINE".to_string()), (8, "0".to_string())];
        if let Some(w) = weight {
            g.push((370, w.to_string()));
        }
        g.extend(groups(&[(10, "0"), (20, "0"), (11, "5"), (21, "5")]));
        g
    };
    let insert = |layer: &str, weight: &str| {
        groups(&[
            (0, "INSERT"),
            (2, "KAPI"),
            (8, layer),
            (370, weight),
            (10, "10"),
            (20, "10"),
        ])
    };
    let mut entities = Vec::new();
    for w in [
        Some("35"),
        Some("0"),
        Some("-1"),
        Some("-3"),
        None,
        Some("x"),
        Some("211"),
    ] {
        entities.extend(line(w));
    }
    entities.extend(insert("0", "50"));
    entities.extend(insert("KALIN", "-1"));
    let r = dxf::read(
        &dxf_of(&[
            ("TABLES", tables),
            ("BLOCKS", blocks),
            ("ENTITIES", entities),
        ]),
        &DxfReadOptions {
            explode_blocks: true,
            ..DxfReadOptions::default()
        },
    )
    .expect("read");
    let weights: Vec<Option<f64>> = r.entities.iter().map(|e| e.base().line_weight).collect();
    assert_eq!(
        weights,
        [
            Some(0.35),
            Some(0.0),
            None,
            // -3 is the drawing's default, drawn 0.25 (docs/adr/9507 §5).
            Some(0.25),
            None,
            None,
            Some(2.11),
            // The first insert (50): its BYBLOCK member takes 0.50, its own-weight member keeps 0.18.
            Some(0.5),
            Some(0.18),
            // The second says BYLAYER on KALIN (0.70): its BYBLOCK member takes the layer's.
            Some(0.7),
            Some(0.18),
        ]
    );
}

#[test]
fn vertices_take_the_heights_a_file_gives_them() {
    let r = opened("elevations.dxf");
    let e = &r.entities;
    assert_eq!(e.len(), 24, "{:?}", r.report);
    assert!(r.report.skipped.is_empty(), "{:?}", r.report.skipped);
    // Lines: both ends, a 2D one (Z 0 is no elevation), and one end at 0 with the other above it.
    assert_eq!(ends(&e[0]), (Some(105.5), Some(107.25)));
    assert_eq!(ends(&e[1]), (None, None));
    assert_eq!(ends(&e[2]), (Some(0.0), Some(12.5)));
    // 3D polylines: a 0 among the heights stays a height; one that is 0 all along is a 2D one.
    assert_eq!(
        heights(&e[3]),
        Some(vec![Some(10.0), Some(12.5), Some(0.0), Some(15.25)])
    );
    assert!(matches!(e[3], Entity::Polyline(_)) && matches!(e[4], Entity::Polygon(_)));
    assert_eq!(
        heights(&e[4]),
        Some(vec![Some(20.0), Some(21.0), Some(22.0), Some(23.0)])
    );
    assert_eq!(heights(&e[5]), None);
    // LWPOLYLINEs: the elevation is every vertex's; 0 is none; an arc stays; a mirrored plane's Z runs the other way.
    assert_eq!(heights(&e[6]), all(250.5, 3));
    assert_eq!(heights(&e[7]), None);
    let Entity::Polyline(arc) = &e[8] else {
        panic!("{:?}", e[8])
    };
    assert_eq!(
        (arc.bulges.clone(), heights(&e[8])),
        (Some(vec![1.0, 0.0]), all(-12.75, 3))
    );
    let Entity::Polyline(mirrored) = &e[9] else {
        panic!("{:?}", e[9])
    };
    assert_eq!(mirrored.pts, vec![v(-1.0, 1.0), v(-3.0, 1.0), v(-3.0, 4.0)]);
    assert_eq!(heights(&e[9]), all(5.0, 3));
    // A 2D POLYLINE's elevation is its plane's.
    assert_eq!(heights(&e[10]), all(42.0, 3));
    // The block at Z 100: a LINE at 1 and 2, a LWPOLYLINE at 38 = 0 and a 2D LINE (an insert at a height
    // gives what is inside it that height) and a 3D POLYLINE at 0, 5 and 10; all on the insert's layer.
    assert_eq!(ends(&e[11]), (Some(101.0), Some(102.0)));
    let Entity::Line(l) = &e[11] else { panic!() };
    assert_eq!(
        (l.a, l.b, l.base.layer_id.as_str()),
        (v(1000.0, 2000.0), v(1010.0, 2000.0), "PLAN")
    );
    assert_eq!(heights(&e[12]), all(100.0, 2));
    assert_eq!(
        heights(&e[13]),
        Some(vec![Some(100.0), Some(105.0), Some(110.0)])
    );
    assert_eq!(ends(&e[14]), (Some(100.0), Some(100.0)));
    // The same block at Z 0 with its Z scaled by 2: heights stretch, and what has none still has none.
    assert_eq!(ends(&e[15]), (Some(2.0), Some(4.0)));
    assert_eq!(heights(&e[16]), None);
    assert_eq!(
        heights(&e[17]),
        Some(vec![Some(0.0), Some(10.0), Some(20.0)])
    );
    assert_eq!(ends(&e[18]), (None, None));
    let Entity::Point(p) = &e[19] else {
        panic!("{:?}", e[19])
    };
    assert_eq!(p.z, Some(88.8));
    // KentOS's data: zeros that are heights, a vertex with none, and a mark gone stale (the vertex it
    // names has a height of its own now, another program's edit wins).
    assert_eq!(ends(&e[20]), (Some(0.0), None));
    assert_eq!(heights(&e[21]), all(0.0, 3));
    assert_eq!(heights(&e[22]), Some(vec![Some(5.0), None, Some(7.0)]));
    assert_eq!(heights(&e[23]), Some(vec![Some(5.0), Some(0.0), Some(7.0)]));
    // The report says how many objects came with elevations, once, as a fact of the file.
    let facts: Vec<(&str, &str)> = r
        .report
        .source
        .iter()
        .map(|f| (f.label.as_str(), f.value.as_str()))
        .collect();
    assert!(facts.contains(&("Kotlu nesne", "19")), "{facts:?}");
}

#[test]
fn a_closed_polyline_preserves_a_vertical_closing_segment() {
    let vertex = |x: &str, y: &str, z: &str| {
        groups(&[
            (0, "VERTEX"),
            (8, "0"),
            (10, x),
            (20, y),
            (30, z),
            (70, "32"),
        ])
    };
    let mut entities = groups(&[
        (0, "POLYLINE"),
        (8, "0"),
        (66, "1"),
        (10, "0"),
        (20, "0"),
        (30, "0"),
        (70, "9"),
    ]);
    for v in [
        ("0", "0", "10"),
        ("4", "0", "11"),
        ("4", "4", "12"),
        ("0", "4", "13"),
        ("0", "0", "99"),
    ] {
        entities.extend(vertex(v.0, v.1, v.2));
    }
    entities.extend(groups(&[(0, "SEQEND"), (8, "0")]));
    let bytes = dxf_of(&[("ENTITIES", entities)]);
    let r = dxf::read(
        &bytes,
        &DxfReadOptions {
            closed_polylines: kentos_contracts::ClosedPolylines::Line,
            ..Default::default()
        },
    )
    .expect("read");
    assert_eq!(r.entities.len(), 1, "{:?}", r.report);
    assert_eq!(
        heights(&r.entities[0]),
        Some(vec![
            Some(10.0),
            Some(11.0),
            Some(12.0),
            Some(13.0),
            Some(99.0)
        ])
    );
    let said = r
        .report
        .notes
        .iter()
        .find(|n| n.what == "Halka kapanışının Z'si");
    assert!(
        said.is_none(),
        "vertical segment must survive: {:?}",
        r.report.notes
    );
}

#[test]
fn a_drawing_without_a_height_says_nothing_of_heights() {
    // Nothing above 0 in the file: no elevation on any object, and no fact of them.
    let r = read("hatch.dxf");
    assert!(!r.report.source.iter().any(|f| f.label == "Kotlu nesne"));
    assert!(r.entities.iter().all(|e| !e.has_z()));
    // The block of blocks.dxf sits at Z 100: what is drawn in it stands there, the point and the lines alike.
    let r = opened("blocks.dxf");
    assert!(r.report.source.iter().any(|f| f.label == "Kotlu nesne"));
    let Some(Entity::Line(l)) = r.entities.iter().find(|e| matches!(e, Entity::Line(_))) else {
        panic!("no line")
    };
    assert_eq!((l.za, l.zb), (Some(100.0), Some(100.0)));
}
