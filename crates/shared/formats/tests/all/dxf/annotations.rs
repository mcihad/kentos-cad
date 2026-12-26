//! Attributes, texts, leaders, dimensions, MTEXT, styles, exploded inserts and line types read from DXF (dxf.rs holds their helpers.)

use super::*;

/// ROGAR's attribute definitions (docs/adr/0144 §7, fixtures/formats/v1/attributes.dxf):
/// NO (a default, left), KOT (none), the invisible GIZLI, the constant SABIT
/// and ORTA (centred on 0, 1.2) become its attributes in the file's order
/// (docs/adr/9510); a second NO and one without a tag are left out, each said. The first insert's ATTRIBs are its attributes:
/// NO and KOT shown by the insert itself (no text of their own), the hidden
/// GIZLI kept as a value, EK (no definition) a value and a text as before.
#[test]
fn a_blocks_attribute_definitions_come_in_as_its_attributes() {
    let r = read("attributes.dxf");
    let [rogar] = r.blocks.as_slice() else {
        panic!("{:?}", r.blocks)
    };
    /// An attribute as the test reads it: tag, prompt, default, place, height, turn.
    type Attribute<'a> = (&'a str, Option<&'a str>, Option<&'a str>, Vec2, f64, f64);
    let attributes: Vec<Attribute> = rogar
        .attributes
        .iter()
        .map(|a| {
            (
                a.tag.as_str(),
                a.prompt.as_deref(),
                a.value.as_deref(),
                a.p,
                a.height,
                a.rotation,
            )
        })
        .collect();
    // ORTA stands centred on its baseline at its alignment point (11), as the drawing's twin
    // TEXT at (487130, 4420211.2) does (docs/adr/0145 §7).
    let twin = r
        .entities
        .iter()
        .find_map(|e| match e {
            Entity::Text(t) if t.text == "MERKEZ" => Some((t.p, t.align)),
            _ => None,
        })
        .expect("the twin text");
    assert_eq!(
        twin,
        (v(487130.0, 4420211.2), Some(TextAlign::BaselineCenter))
    );
    let orta = v(0.0, 1.2);
    assert_eq!(
        rogar.attributes.iter().map(|a| a.align).collect::<Vec<_>>(),
        [None, None, None, None, Some(TextAlign::BaselineCenter)]
    );
    let modes: Vec<(bool, bool, bool)> = rogar
        .attributes
        .iter()
        .map(|a| (a.options.invisible, a.options.constant, a.options.movable))
        .collect();
    // The file locks none of them (no 280 after the tag); a constant one never moves.
    assert_eq!(
        modes,
        [
            (false, false, true),
            (false, false, true),
            (true, false, true),
            (false, true, false),
            (false, false, true)
        ]
    );
    assert_eq!(
        attributes[..4],
        [
            (
                "NO",
                Some("Rögar numarası"),
                Some("R-?"),
                v(0.9, 0.15),
                0.5,
                0.0
            ),
            ("KOT", Some("Kapak kotu"), None, v(0.9, -0.55), 0.4, 0.0),
            ("GIZLI", Some("Gizli"), Some("x"), v(0.0, -1.0), 0.3, 0.0),
            ("SABIT", None, Some("SBT"), v(-0.2, -1.2), 0.3, 0.0),
        ]
    );
    let (tag, prompt, value, p, height, rotation) = attributes[4];
    assert_eq!(
        (tag, prompt, value, height, rotation),
        ("ORTA", Some("Orta"), Some("MERKEZ"), 0.3, 0.0)
    );
    assert_eq!(p, orta);
    let [Entity::Circle(c)] = rogar.entities.as_slice() else {
        panic!("{:?}", rogar.entities)
    };
    assert_eq!(c.r, 0.75);
    let left_out: Vec<&str> = r
        .report
        .skipped
        .iter()
        .filter(|s| s.what == "Blok öznitelik tanımı (ATTDEF)")
        .map(|s| s.reason.as_str())
        .collect();
    assert_eq!(
        left_out,
        [
            "“NO” etiketi blokta ikinci kez var; ilki alındı",
            "etiketi yok"
        ]
    );
    // The inserts: the first with its four values, the second with none; EK's text between them.
    let placed: Vec<String> = r
        .entities
        .iter()
        .map(|e| match e {
            Entity::Insert(i) => format!("insert {:?} {:?}", (i.p.x, i.p.y), i.base.attrs),
            Entity::Text(t) => format!("text {} {:?}", t.text, (t.p.x, t.p.y)),
            other => format!("{other:?}"),
        })
        .collect();
    assert_eq!(
        placed[..3],
        [
            r#"insert (487100.0, 4420200.0) {"EK": "ekstra", "GIZLI": "secret", "KOT": "101.35", "NO": "R-12"}"#,
            "text ekstra (487100.0, 4420202.0)",
            "insert (487110.0, 4420200.0) {}",
        ]
    );
    assert!(noted(&r, "Blok özniteliği (ATTRIB)").is_some_and(|n| n.contains("karşılığı olmayan")));
    // A hidden ATTRIB of a kept insert is its value: not a text left out.
    assert!(skipped(&r, "Görünmez öznitelik (ATTRIB)").is_none());
}

/// With Blokları patlat the inserts open: the ATTRIBs come in as texts, as
/// before (the hidden one said), the constant attribute as its text, the
/// other definitions as nothing.
#[test]
fn an_opened_blocks_attributes_come_in_as_texts() {
    let r = opened("attributes.dxf");
    assert!(r.blocks.is_empty());
    let texts: Vec<&str> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Text(t) => Some(t.text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["SBT", "R-12", "101.35", "ekstra", "SBT", "MERKEZ"]);
    assert!(skipped(&r, "Görünmez öznitelik (ATTRIB)").is_some());
}

/// Texts of docs/adr/0145 §7 (fixtures/formats/v1/texts.dxf; the places
/// worked out by hand): a justified TEXT stands on its alignment point (11)
/// with the alignment its 72 and 73 name, whatever its 10 says; 72 = 4 is
/// the middle's centre; one without an 11 stands on its 10; 41 is its width
/// factor when it may be one; aligned (72 = 3) and fitted (72 = 5) ones lie
/// between their points, their height or width factor from their width in
/// Arimo, said; KentOS's data gives a mask. An MTEXT's attachment point is
/// its lines' alignment, the lines a gap (5/3 of the height) apart from it;
/// its background fill (90: 1 or 2, not a frame's 16) a mask. An attribute
/// definition and an ATTRIB its block does not define are justified as a
/// TEXT is; a non-uniform scale widens an opened block's text.
#[test]
fn texts_take_their_alignment_width_factor_and_mask() {
    use TextAlign::*;
    let r = read("texts.dxf");
    let e = &r.entities;
    let at = |i: usize| placed(&e[i]);
    let h = 2.0;
    assert_eq!(at(0), ("SOL", v(0.0, 0.0), h, 0.0, None, None, false));
    assert_eq!(
        at(1),
        (
            "ORTA",
            v(30.0, 0.0),
            h,
            0.0,
            Some(BaselineCenter),
            None,
            false
        )
    );
    assert_eq!(
        at(2),
        (
            "SAG",
            v(60.0, 0.0),
            h,
            0.0,
            Some(BaselineRight),
            None,
            false
        )
    );
    let rows = [
        ["SOL ALT", "ORTA ALT", "SAG ALT"],
        ["SOL ORTA", "ORTA ORTA", "SAG ORTA"],
        ["SOL UST", "ORTA UST", "SAG UST"],
    ];
    let aligns = [
        [BottomLeft, BottomCenter, BottomRight],
        [MiddleLeft, MiddleCenter, MiddleRight],
        [TopLeft, TopCenter, TopRight],
    ];
    for (row, (words, aligns)) in rows.iter().zip(aligns).enumerate() {
        for (col, (words, align)) in words.iter().zip(aligns).enumerate() {
            let p = v(30.0 * col as f64, 10.0 * (row + 1) as f64);
            assert_eq!(
                at(3 + 3 * row + col),
                (*words, p, h, 0.0, Some(align), None, false)
            );
        }
    }
    assert_eq!(
        at(12),
        (
            "MIDDLE",
            v(100.0, 0.0),
            h,
            0.0,
            Some(MiddleCenter),
            None,
            false
        )
    );
    assert_eq!(
        at(13),
        ("GENIS", v(100.0, 10.0), h, 30.0, None, Some(0.8), false)
    );
    assert_eq!(at(14), ("BOZUK", v(100.0, 20.0), h, 0.0, None, None, false));
    assert!(noted(&r, "Yazı genişliği (41)").is_some_and(|n| n.contains("1 alındı")));
    // HIZALI runs 10 m at a width factor of 1: its height makes it that long.
    let (words, p, height, rotation, align, widths, mask) = at(15);
    assert_eq!(
        (words, p, rotation, align, widths, mask),
        ("HIZALI", v(130.0, 0.0), 0.0, None, None, false)
    );
    assert!(
        (height - 10.0 / text_width("HIZALI")).abs() < 1e-12,
        "{height}"
    );
    assert!(noted(&r, "Hizalı yazı (72 = 3)").is_some());
    // SIGDIR runs 10 m up at a height of 2: its width factor makes it that long.
    let (words, p, height, rotation, align, widths, mask) = at(16);
    assert_eq!(
        (words, p, height, align, mask),
        ("SIGDIR", v(130.0, 10.0), 2.0, None, false)
    );
    assert!((rotation - 90.0).abs() < 1e-12, "{rotation}");
    let fitted = widths.expect("a width factor");
    assert!(
        (fitted - 10.0 / (text_width("SIGDIR") * 2.0)).abs() < 1e-12,
        "{fitted}"
    );
    assert!(noted(&r, "Sığdırılmış yazı (72 = 5)").is_some());
    assert_eq!(
        at(17),
        (
            "TEK NOKTA",
            v(160.0, 0.0),
            h,
            0.0,
            Some(MiddleCenter),
            None,
            false
        )
    );
    assert_eq!(
        at(18),
        ("ZEMINLI", v(160.0, 10.0), h, 0.0, None, None, true)
    );
    // An MTEXT is one multi-line text at its attachment point, its box's (docs/adr/0182 §5): the top's left.
    assert_eq!(
        at(19),
        (
            "UST SOL\nIKINCI",
            v(0.0, 50.0),
            h,
            0.0,
            Some(TopLeft),
            None,
            false
        )
    );
    assert_eq!(
        at(20),
        (
            "MERKEZ",
            v(30.0, 50.0),
            h,
            0.0,
            Some(MiddleCenter),
            None,
            true
        )
    );
    // The bottom's right, three lines: the last line's bottom on the insertion point.
    assert_eq!(
        at(21),
        (
            "A\nB\nC",
            v(60.0, 50.0),
            3.0,
            0.0,
            Some(BottomRight),
            None,
            false
        )
    );
    assert_eq!(
        at(22),
        (
            "ALT SOL",
            v(0.0, 70.0),
            h,
            0.0,
            Some(BottomLeft),
            None,
            false
        )
    );
    // ETIKET's insert holds its value; its definition's attribute is justified as a TEXT.
    let Entity::Insert(etiket) = &e[23] else {
        panic!("{:?}", e[23])
    };
    assert_eq!(etiket.base.attrs.get("NO").map(String::as_str), Some("7"));
    let definition = r
        .blocks
        .iter()
        .find(|b| b.name == "ETIKET")
        .expect("ETIKET");
    let [no] = definition.attributes.as_slice() else {
        panic!("{:?}", definition.attributes)
    };
    assert_eq!(
        (no.tag.as_str(), no.p, no.height, no.align, no.width_factor),
        ("NO", v(1.5, 0.0), 0.5, Some(MiddleCenter), Some(0.9))
    );
    // YAZILI at an X scale of 3 stays an insert with its own y factor (docs/adr/0315 §3): its text is 3 wide at the
    // same height where it is drawn.
    let Entity::Insert(yazili) = &e[24] else {
        panic!("{:?}", e[24])
    };
    assert_eq!(
        (yazili.p, yazili.scale, yazili.y_scale, yazili.mirror),
        (v(200.0, 20.0), 3.0, Some(1.0), false)
    );
    assert!(matches!(&e[25], Entity::Insert(_)));
    assert_eq!(
        at(26),
        (
            "SERBEST",
            v(225.0, 5.0),
            1.0,
            0.0,
            Some(TopRight),
            None,
            false
        )
    );
    assert_eq!(e.len(), 27);
    // Nothing is placed by a guess of its width any more.
    assert!(
        r.report.notes.iter().all(|n| !n.reason.contains("tahmin")),
        "{:?}",
        r.report.notes
    );
}

/// The leaders of fixtures/formats/v1/leaders.dxf (docs/adr/0146 §8): a
/// LEADER's MTEXT, after it or before it in the file, is its note (the
/// first line; the others stay texts); a hookline's end gives way to the
/// leader's own landing; the arrowhead comes from the arrow block's name
/// (the style's, or the entity's own DSTYLE data), every DXF arrowhead
/// KentOS has (docs/adr/0205 §7); without a note the height is 40, else the
/// style's arrow; the arrowhead's size is the arrow (DIMASZ × DIMSCALE)
/// over 40; a MULTILEADER is its first line with its content as the note,
/// its arrowhead's size its arrow over its text's height.
#[test]
fn leaders_come_with_their_notes_arrowheads_and_heights() {
    let r = read("leaders.dxf");
    let e = &r.entities;
    let dot = Some(LeaderArrow::Dot);
    let open = Some(LeaderArrow::Open);
    // A: its MTEXT after it; the hookline's end (8.5, 5) gives way to the leader's own landing.
    assert_eq!(
        leader(&e[0]),
        (
            vec![v(0.0, 0.0), v(6.0, 5.0)],
            Some("Mevcut bina"),
            2.5,
            0.0,
            None,
            false
        )
    );
    // B: its MTEXT before it, at 30° over a background; Harita's arrow block is _Dot.
    let (pts, note, height, turn, arrow, mask) = leader(&e[1]);
    assert_eq!(
        (pts, note, height, arrow, mask),
        (
            vec![v(40.0, -10.0), v(36.0, -6.0)],
            Some("Ø150 PVC"),
            2.0,
            dot,
            true
        )
    );
    assert!((turn - 30.0).abs() < 1e-9, "{turn}");
    // Its second line stays a text, under the note as it was under the first line, 2 × 5/3
    // along the note's up; the note 2.5 heights from the last vertex, its landing to the left.
    let Entity::Text(dn) = &e[2] else {
        panic!("{:?}", e[2])
    };
    // The other lines are one text (docs/adr/0182 §5): its first line's top one pitch under the note's,
    // at the note's side.
    assert_eq!(
        (dn.text.as_str(), dn.height, dn.mask, dn.align, dn.rotation),
        ("DN 150", 2.0, true, Some(TextAlign::TopRight), turn)
    );
    let (s, c) = (sin(turn * PI / 180.0), cos(turn * PI / 180.0));
    let note = v(36.0 - 5.0 * c, -6.0 - 5.0 * s);
    // From the note's middle down to its baseline, one pitch on, up to that line's top.
    let k = 2.0 - 2.0 * 5.0 / 3.0 - 0.5 * 2.0;
    assert!(near(dn.p, v(note.x - s * k, note.y + c * k)), "{:?}", dn.p);
    // C: neither an annotation nor an arrowhead; no 40: Harita's arrow, 1.8 × 2.
    assert_eq!(
        leader(&e[3]),
        (
            vec![v(60.0, 0.0), v(64.0, 4.0)],
            None,
            3.6,
            0.0,
            Some(LeaderArrow::None),
            false
        )
    );
    // D: a spline path read straight; its MTEXT's formatting dropped.
    assert_eq!(
        leader(&e[4]),
        (
            vec![v(80.0, 0.0), v(84.0, 3.0), v(88.0, 3.0)],
            Some("Vana"),
            1.5,
            0.0,
            None,
            false
        )
    );
    // F: the MTEXT it names is not in the file.
    assert_eq!(
        leader(&e[5]),
        (
            vec![v(100.0, -20.0), v(104.0, -16.0)],
            None,
            2.0,
            0.0,
            None,
            false
        )
    );
    // G: its own DSTYLE data gives _Open and an arrow of 3 (Standard's scale, 1).
    assert_eq!(
        leader(&e[6]),
        (
            vec![v(120.0, -20.0), v(116.0, -16.0)],
            None,
            3.0,
            0.0,
            open,
            false
        )
    );
    // K: _ArchTick, Mimari çentik.
    assert_eq!(
        leader(&e[7]),
        (
            vec![v(140.0, -20.0), v(144.0, -16.0)],
            None,
            1.0,
            0.0,
            Some(LeaderArrow::ArchTick),
            false
        )
    );
    // H: its first leader line to its leader's last point; the content's first line its note.
    assert_eq!(
        leader(&e[8]),
        (
            vec![v(100.0, 0.0), v(104.0, 4.0), v(106.0, 6.0)],
            Some("Ada 101"),
            2.0,
            0.0,
            open,
            true
        )
    );
    let Entity::Text(parsel) = &e[9] else {
        panic!("{:?}", e[9])
    };
    // Under its note (106 + 2.5 × 2, 6), one line pitch down, at the note's side: its top there.
    assert_eq!(
        (parsel.text.as_str(), parsel.height, parsel.align),
        ("Parsel 5", 2.0, Some(TextAlign::TopLeft))
    );
    assert!(
        near(parsel.p, v(111.0, 6.0 + 2.0 - 2.0 * 5.0 / 3.0 - 1.0)),
        "{:?}",
        parsel.p
    );
    // I: its block content is not taken; its height is the context's arrow, 1.5.
    assert_eq!(
        leader(&e[10]),
        (
            vec![v(120.0, 0.0), v(124.0, 4.0), v(126.0, 4.0)],
            None,
            1.5,
            0.0,
            None,
            false
        )
    );
    assert!(matches!(&e[11], Entity::Insert(_)));
    assert_eq!(e.len(), 12);
    // VANA's leader took the MTEXT that came before it in the block.
    let vana = r.blocks.iter().find(|b| b.name == "VANA").expect("VANA");
    assert_eq!(vana.entities.len(), 2);
    assert_eq!(
        leader(&vana.entities[1]),
        (
            vec![v(1.0, 0.0), v(3.0, 2.0)],
            Some("V"),
            0.5,
            0.0,
            None,
            false
        )
    );
    assert_eq!(
        (count(&r, "leader"), count(&r, "text"), count(&r, "insert")),
        (9, 2, 1)
    );
    let said = |what: &str, part: &str| {
        r.report
            .notes
            .iter()
            .any(|n| n.what == what && n.reason.contains(part))
    };
    assert!(said("Kılavuz (LEADER)", "ilk satırı kılavuzun notu oldu"));
    assert!(said("Kılavuz (LEADER)", "eğri yolu"));
    assert!(said("Kılavuz (LEADER)", "bağlı notu (340) dosyada yok"));
    assert!(
        !r.report
            .notes
            .iter()
            .any(|n| n.reason.contains("KentOS'ta yok"))
    );
    // The arrowheads' sizes (docs/adr/0205 §7): Standard's 2.5 over 40, Harita's 1.8 × 2 over 2, the
    // MULTILEADER's 1 over its text's 2; none where 40 is not given or the arrow is as high as it.
    let size = |e: &Entity| match e {
        Entity::Leader(l) => l.arrow_size,
        other => panic!("not a leader: {other:?}"),
    };
    assert_eq!(
        [0, 1, 3, 4, 5, 6, 7, 8, 10].map(|i| size(&e[i])),
        [
            None,
            Some(1.8),
            None,
            Some(2.5 / 1.5),
            Some(1.25),
            None,
            Some(2.5),
            Some(0.5),
            None
        ]
    );
    assert_eq!(size(&vana.entities[1]), Some(5.0));
    // Its second leader line is its arm (docs/adr/0326 §1).
    assert_eq!(
        e.iter()
            .filter(|x| matches!(x, Entity::Leader(l) if l.arms.len() == 1))
            .count(),
        1
    );
    assert!(said("Çoklu kılavuz (MULTILEADER)", "blok içeriği alınmadı"));
    assert!(said("Çoklu kılavuz (MULTILEADER)", "eğri ok çizgisi"));
    assert!(r.report.skipped.is_empty(), "{:?}", r.report.skipped);
    // Blokları patlat: VANA's leader comes into the drawing with its note, where the insert puts it.
    let o = opened("leaders.dxf");
    let opened: Vec<Leader<'_>> = o
        .entities
        .iter()
        .filter(|e| matches!(e, Entity::Leader(l) if l.text.as_deref() == Some("V")))
        .map(leader)
        .collect();
    assert_eq!(
        opened,
        vec![(
            vec![v(161.0, 0.0), v(163.0, 2.0)],
            Some("V"),
            0.5,
            0.0,
            None,
            false
        )]
    );
    assert_eq!((count(&o, "leader"), count(&o, "text")), (10, 2));
}

/// Another program's new dimensions (docs/adr/0147 §8;
/// `fixtures/formats/v1/dimension-kinds.dxf`, written as a 2007 DXF writes
/// them): the ordinates measured from the origin, the arc length and the
/// jogged radius come in as KentOS's own, as high as their style's text
/// (DIMTXT 2 × DIMSCALE 1.5), the arc length's value over the background by
/// its own DIMTFILL; an ordinate measured from another origin is its block,
/// and said; another program's aligned dimension is its block, as before.
#[test]
fn another_program_s_new_dimensions_come_in_as_kentos_s_own() {
    use kentos_contracts::DimensionStyle;
    let r = read("dimension-kinds.dxf");
    let dims: Vec<_> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Dimension(d) => Some(d),
            _ => None,
        })
        .collect();
    let [east, north, arc, jogged] = dims.as_slice() else {
        panic!("four dimensions: {dims:?}")
    };
    // The east (DXF's X type, bit 64): its point, its line's end; no offset, the style's height.
    assert_eq!(
        (
            east.style,
            east.angle,
            east.a,
            east.b,
            east.offset,
            east.height
        ),
        (
            Some(DimensionStyle::Ordinate),
            Some(0.0),
            v(452310.0, 4412320.0),
            v(452310.0, 4412345.0),
            0.0,
            3.0
        )
    );
    assert_eq!(
        (east.text.as_deref(), east.mask, east.base.layer_id.as_str()),
        (None, false, "OLCU")
    );
    // The north, with its own words.
    assert_eq!(
        (north.angle, north.b, north.text.as_deref()),
        (Some(90.0), v(452275.0, 4412320.0), Some("X=4412320.00"))
    );
    // The arc from the east to the north about (452350, 4412300), its dimension arc 3 m out, masked.
    assert_eq!(
        (arc.style, arc.a, arc.b, arc.c, arc.mask),
        (
            Some(DimensionStyle::ArcLength),
            v(452360.0, 4412300.0),
            v(452350.0, 4412310.0),
            Some(v(452350.0, 4412300.0)),
            true
        )
    );
    assert!((arc.offset - 3.0).abs() < 1e-9, "{arc:?}");
    // The jogged radius: the true centre, the point on the arc, the centre shown; its jog 8 m
    // from the centre shown; "R<>" is the measured value.
    assert_eq!(
        (
            jogged.style,
            jogged.a,
            jogged.b,
            jogged.c,
            jogged.text.as_deref()
        ),
        (
            Some(DimensionStyle::Jogged),
            v(452400.0, 4412100.0),
            v(452475.244432, 4412306.732377),
            Some(v(452465.584951, 4412288.964585)),
            None
        )
    );
    assert!((jogged.offset - 8.0).abs() < 1e-5, "{jogged:?}");
    // The ordinate from another origin and the aligned one: their blocks' lines and values.
    assert_eq!((count(&r, "line"), count(&r, "text")), (4, 2));
    assert!(r.report.notes.iter().any(|n| {
        n.what == "Ölçü (DIMENSION)"
            && n.reason
                .starts_with("koordinat ölçüsünün başlangıcı (0, 0) değil")
            && n.count == 1
    }));
}

/// Multi-line texts of docs/adr/0182 §5 (fixtures/formats/v1/mtext.dxf,
/// written by hand as other programs write them): each MTEXT one text, its line
/// breaks, box (41) and spacing (44); a font switch's bold, an ACI colour
/// switch, a stack over nothing raised, an underline with a true colour
/// (blue in the high byte); heights, fractions, two faces, over and strike
/// lines, slants, letter spacing and a paragraph's alignment dropped and
/// named; TEXT's codes, a hard space and escapes; a width switch first the
/// width factor; a turn in radians; one of nothing but codes skipped.
#[test]
fn an_mtext_is_one_text_with_its_lines_and_formats() {
    use kentos_contracts::{TextRun, TextScript};
    let r = read("mtext.dxf");
    let e = &r.entities;
    assert_eq!(e.len(), 5);
    let text = |i: usize| match &e[i] {
        Entity::Text(t) => t.clone(),
        other => panic!("{other:?}"),
    };
    let run = |start: u32, end: u32| TextRun {
        start,
        end,
        ..TextRun::default()
    };
    let red = Some("#FF0000".to_owned());
    let t = text(0);
    assert_eq!(
        (
            t.text.as_str(),
            t.p,
            t.height,
            t.align,
            t.paragraph.box_width,
            t.paragraph.line_spacing
        ),
        (
            "Parsel 12\nAlan: 450 m2\naltı çizili",
            v(0.0, 0.0),
            2.5,
            Some(TextAlign::TopLeft),
            Some(30.0),
            Some(1.5)
        )
    );
    assert_eq!(
        t.paragraph.runs,
        vec![
            TextRun {
                bold: true,
                ..run(0, 9)
            },
            TextRun {
                color: red.clone(),
                ..run(10, 21)
            },
            TextRun {
                script: Some(TextScript::Super),
                color: red.clone(),
                ..run(21, 22)
            },
            TextRun {
                color: red,
                ..run(22, 23)
            },
            TextRun {
                underline: true,
                color: Some("#0000FF".into()),
                ..run(23, 34)
            },
        ]
    );
    let t = text(1);
    assert_eq!(
        (t.text.as_str(), t.align, t.paragraph.runs.len()),
        (
            "Büyük Tımes Üst çizik eğik aralık ortalı 11/2",
            Some(TextAlign::MiddleCenter),
            1
        )
    );
    // `\S1/2;` is a stacked fraction (docs/adr/0324 §4): its three letters one run.
    let stack = &t.paragraph.runs[0];
    assert_eq!(
        (stack.start, stack.end, stack.script),
        (42, 45, Some(TextScript::Stack))
    );
    assert_eq!(
        noted(&r, "Çok satırlı yazı (MTEXT)").as_deref(),
        Some(
            "biçimlendirmesinden kaldırılan: yükseklik, yazı tipi, üst ve üstü çizili çizgi, harf aralığı, eğiklik açısı, paragraf biçimi"
        )
    );
    let t = text(2);
    assert_eq!(
        (t.text.as_str(), t.align),
        ("45° ±0.05 Ø20 {sabit} a\\b", Some(TextAlign::BottomLeft))
    );
    let t = text(3);
    assert_eq!(
        (t.text.as_str(), t.width_factor),
        ("Dar yazı\nikinci", Some(0.8))
    );
    let t = text(4);
    assert_eq!(
        (
            t.text.as_str(),
            t.paragraph.box_width,
            t.paragraph.line_spacing
        ),
        ("Dönük kutulu not", Some(15.0), Some(2.0))
    );
    assert!((t.rotation - 90.0).abs() < 1e-9, "{}", t.rotation);
    // An empty text loses nothing: said, not counted lost (docs/adr/9231).
    assert!(skipped(&r, "Çok satırlı yazı (MTEXT)").is_none());
    assert!(
        r.report.notes.iter().any(
            |n| n.what == "Çok satırlı yazı (MTEXT)" && n.reason == "boş; çizilecek yazısı yok"
        ),
        "{:?}",
        r.report.notes
    );
}

/// Another program's text and dimension styles (`styles.dxf`, docs/adr/0183
/// §7), at 1:500 and the project's typeface Barlow: the styles the objects
/// follow, numbered as met, their sizes paper mm; Standard is Standart (no
/// style, no face); a style the file lacks gives nothing. Worked out by hand
/// from the file and the ADR's rules.
#[test]
fn another_programs_styles_come_in_as_the_projects() {
    use kentos_contracts::{
        DimensionArrow, DimensionLook, DimensionStyleDef, DimensionTextPlace, DrawingFont,
        DrawingUnit, TextFace, TextStyleDef,
    };
    let r = dxf::read(
        &fixture("styles.dxf"),
        &DxfReadOptions {
            scale: Some(500.0),
            ..DxfReadOptions::default()
        },
    )
    .expect("reads");
    let text = |id: &str, name: &str| TextStyleDef {
        id: id.into(),
        name: name.into(),
        font: DrawingFont::Barlow,
        bold: false,
        italic: false,
        oblique: None,
        height: None,
        width_factor: None,
        font_file: None,
        big_font_file: None,
    };
    assert_eq!(
        r.text_styles,
        [
            TextStyleDef {
                font: DrawingFont::Arial,
                bold: true,
                font_file: Some("arial.ttf".into()),
                big_font_file: None,
                ..text("dxf-text-1", "ADA")
            },
            // romans.shx is no typeface of KentOS's: the project's; 1.25 m at 1:500 is 2.5 mm.
            TextStyleDef {
                oblique: Some(15.0),
                height: Some(2.5),
                width_factor: Some(0.8),
                font_file: Some("romans.shx".into()),
                big_font_file: None,
                ..text("dxf-text-2", "YOL")
            },
            TextStyleDef {
                font: DrawingFont::CourierPrime,
                italic: true,
                font_file: Some("couri.ttf".into()),
                big_font_file: None,
                ..text("dxf-text-3", "NOT")
            },
            TextStyleDef {
                bold: true,
                font_file: Some("Barlow-Bold.ttf".into()),
                big_font_file: None,
                ..text("dxf-text-4", "Başlık")
            },
        ]
    );
    let faces: Vec<(String, TextFace)> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Text(t) => Some((t.text.clone(), (*t.face).clone())),
            _ => None,
        })
        .collect();
    let face = |style: Option<&str>, font: Option<DrawingFont>| TextFace {
        text_style: style.map(str::to_owned),
        font,
        ..TextFace::default()
    };
    assert_eq!(
        faces,
        [
            ("Standart yazı".to_owned(), TextFace::default()),
            (
                "Ada 101".to_owned(),
                TextFace {
                    bold: true,
                    ..face(Some("dxf-text-1"), Some(DrawingFont::Arial))
                }
            ),
            // Its own slant (51) over its style's.
            (
                "Ada 102".to_owned(),
                TextFace {
                    bold: true,
                    oblique: Some(10.0),
                    ..face(Some("dxf-text-1"), Some(DrawingFont::Arial))
                }
            ),
            (
                "Atatürk Caddesi".to_owned(),
                TextFace {
                    oblique: Some(15.0),
                    ..face(Some("dxf-text-2"), Some(DrawingFont::Barlow))
                }
            ),
            (
                "Not\nikinci satır".to_owned(),
                TextFace {
                    italic: true,
                    ..face(Some("dxf-text-3"), Some(DrawingFont::CourierPrime))
                }
            ),
            (
                "Pafta".to_owned(),
                TextFace {
                    bold: true,
                    ..face(Some("dxf-text-4"), Some(DrawingFont::Barlow))
                }
            ),
            ("Kayıp stil".to_owned(), TextFace::default()),
        ]
    );
    // Sizes in paper mm: DIMSCALE times the drawing units, 2 mm a metre at 1:500.
    let plain = |id: &str, name: &str, height: f64| DimensionStyleDef {
        id: id.into(),
        name: name.into(),
        height,
        arrow: None,
        arrow_size: None,
        ext_offset: None,
        ext_beyond: None,
        text_gap: None,
        text_place: None,
        decimals: None,
        unit: None,
        prefix: None,
        suffix: None,
        font: None,
        ..Default::default()
    };
    assert_eq!(
        r.dimension_styles,
        [
            DimensionStyleDef {
                // Ticks: a 45° tick of √2 × DIMTSZ.
                arrow_size: Some(2.0 * std::f64::consts::SQRT_2),
                ext_offset: Some(1.0),
                ext_beyond: Some(2.0),
                text_gap: Some(1.6),
                text_place: Some(DimensionTextPlace::Centre),
                decimals: Some(3),
                unit: Some(DrawingUnit::Cm),
                prefix: Some("L=".into()),
                font: Some(DrawingFont::Arial),
                // Its DIMTXSTY, by the style's name (docs/adr/1023). ADA is arial.ttf: its DIMTXT of 6 mm is the
                // capitals' height, KentOS's em 6 / (1466/2048) (docs/adr/8046 §3); the others are in Standard, txt.
                text_style: Some("ADA".into()),
                ..plain("dxf-dim-1", "KADASTRO", 6.0 / (1466.0 / 2048.0))
            },
            DimensionStyleDef {
                arrow: Some(DimensionArrow::Dot),
                arrow_size: Some(2.0),
                decimals: Some(2),
                ..plain("dxf-dim-2", "NOKTA", 5.0)
            },
            DimensionStyleDef {
                arrow: Some(DimensionArrow::Closed),
                arrow_size: Some(4.0),
                ..plain("dxf-dim-3", "OZEL", 5.0)
            },
            DimensionStyleDef {
                arrow: Some(DimensionArrow::None),
                text_gap: Some(1.0),
                ..plain("dxf-dim-4", "YOK", 4.0)
            },
        ]
    );
    let looks: Vec<(f64, DimensionLook)> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Dimension(d) => Some((d.height, d.look.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(looks.len(), 5);
    let near = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 1e-12);
    // KADASTRO: its sizes times the value's height (DIMTXT × DIMSCALE, 3 m of capitals in ADA's Arial: an em of
    // 3 / (1466/2048), docs/adr/8046 §3); the sizes are lengths, the same.
    let em = 3.0 / (1466.0 / 2048.0);
    let (h, k) = &looks[0];
    assert!((*h - em).abs() < 1e-12, "{h}");
    assert!(near(k.arrow_size, std::f64::consts::SQRT_2 / em), "{k:?}");
    assert!(
        near(k.ext_offset, 0.5 / em) && near(k.ext_beyond, 1.0 / em) && near(k.text_gap, 0.8 / em),
        "{k:?}"
    );
    assert_eq!(
        DimensionLook {
            arrow_size: None,
            ext_offset: None,
            ext_beyond: None,
            text_gap: None,
            ..k.clone()
        },
        DimensionLook {
            dim_style: Some("dxf-dim-1".into()),
            text_place: Some(DimensionTextPlace::Centre),
            decimals: Some(3),
            unit: Some(DrawingUnit::Cm),
            prefix: Some("L=".into()),
            font: Some(DrawingFont::Arial),
            ..DimensionLook::default()
        }
    );
    // NOKTA with its own DIMDEC 1 (DSTYLE).
    assert_eq!(
        looks[1],
        (
            2.5,
            DimensionLook {
                dim_style: Some("dxf-dim-2".into()),
                arrow: Some(DimensionArrow::Dot),
                arrow_size: Some(0.4),
                decimals: Some(1),
                ..DimensionLook::default()
            }
        )
    );
    assert_eq!(
        looks[2],
        (
            2.5,
            DimensionLook {
                dim_style: Some("dxf-dim-3".into()),
                arrow: Some(DimensionArrow::Closed),
                arrow_size: Some(0.8),
                ..DimensionLook::default()
            }
        )
    );
    assert_eq!(
        looks[3],
        (
            2.0,
            DimensionLook {
                dim_style: Some("dxf-dim-4".into()),
                arrow: Some(DimensionArrow::None),
                text_gap: Some(0.25),
                ..DimensionLook::default()
            }
        )
    );
    // Standard is Standart: no style, its record's look the dimension's own (a filled arrow as tall as the value).
    assert_eq!(
        looks[4],
        (
            2.5,
            DimensionLook {
                arrow: Some(DimensionArrow::Closed),
                ..DimensionLook::default()
            }
        )
    );
    let notes: Vec<String> = r
        .report
        .notes
        .iter()
        .filter(|n| n.what.contains("stili"))
        .map(|n| format!("{}: {}", n.what, n.reason))
        .collect();
    assert_eq!(
        notes,
        [
            "Yazı stili (STYLE): “YOL” stilinin yazı tipi “romans.shx” KentOS'ta yok; projenin yazı tipiyle alındı",
            "Ölçü stili (DIMSTYLE): “OZEL” stilinin ok bloğu “_BoxFilled” KentOS'ta yok; dolu ok alındı",
        ]
    );
}

#[test]
fn a_definitions_by_layer_line_type_is_its_layers_and_by_block_the_inserts() {
    // docs/adr/0312 §4: in a definition, BYLAYER (or no 6) on a layer other than 0 is that layer's line type, as its
    // colour and weight; on 0 and BYBLOCK it is none (the insert's, when it is drawn).
    let tables = groups(&[
        (0, "TABLE"),
        (2, "LAYER"),
        (0, "LAYER"),
        (2, "ESKI"),
        (70, "0"),
        (62, "1"),
        (6, "DASHED"),
        (0, "ENDTAB"),
    ]);
    let line = |layer: &'static str, ltype: Option<&'static str>| {
        let mut g = vec![(0, "LINE"), (8, layer)];
        if let Some(t) = ltype {
            g.push((6, t));
        }
        g.extend([(10, "0"), (20, "0"), (11, "1"), (21, "1")]);
        groups(&g)
    };
    let mut blocks = groups(&[(0, "BLOCK"), (2, "B"), (70, "0"), (10, "0"), (20, "0")]);
    blocks.extend(line("ESKI", None));
    blocks.extend(line("ESKI", Some("BYLAYER")));
    blocks.extend(line("ESKI", Some("BYBLOCK")));
    blocks.extend(line("0", None));
    blocks.extend(line("0", Some("BYLAYER")));
    blocks.extend(groups(&[(0, "ENDBLK")]));
    let entities = groups(&[(0, "INSERT"), (8, "0"), (2, "B"), (10, "0"), (20, "0")]);
    let r = dxf::read(
        &dxf_of(&[
            ("TABLES", tables),
            ("BLOCKS", blocks),
            ("ENTITIES", entities),
        ]),
        &DxfReadOptions::default(),
    )
    .expect("read");
    // BYLAYER stays its layer's (`byLayer`, docs/adr/0315 §2): ESKI's dashes on ESKI, the insert's layer's on 0;
    // BYBLOCK is the insert's.
    let types: Vec<(Option<LineType>, bool)> = r.blocks[0]
        .entities
        .iter()
        .map(|e| {
            let look = &e.base().look;
            (
                look.line_type,
                look.by_layer
                    .contains(&kentos_contracts::LookPart::LineType),
            )
        })
        .collect();
    assert_eq!(
        types,
        [
            (None, true),
            (None, true),
            (None, false),
            (None, true),
            (None, true)
        ]
    );
}

#[test]
fn an_exploded_inserts_parts_with_values_of_their_own_are_not_their_layers() {
    // Docs/adr/8053 §12, §13: a block placed from behind (its plane turned over) is exploded into the definition that
    // inserts it, on layer 0 and BYLAYER, with an attribute of its own colour. No part with a value of its own is also its
    // layer's, which KCAD refuses ("Renk nesnenin kendi değeri; katmana göre olamaz").
    let line = |colour: &'static str, weight: &'static str| {
        groups(&[
            (0, "LINE"),
            (8, "0"),
            (62, colour),
            (370, weight),
            (10, "0"),
            (20, "0"),
            (11, "1"),
            (21, "1"),
        ])
    };
    let mut blocks = groups(&[(0, "BLOCK"), (2, "*U1"), (70, "1"), (10, "0"), (20, "0")]);
    blocks.extend(line("0", "-2"));
    blocks.extend(line("3", "50"));
    blocks.extend(line("256", "-1"));
    blocks.extend(groups(&[
        (0, "ENDBLK"),
        (0, "BLOCK"),
        (2, "B"),
        (70, "0"),
        (10, "0"),
        (20, "0"),
    ]));
    blocks.extend(groups(&[
        (0, "INSERT"),
        (8, "0"),
        (66, "1"),
        (2, "*U1"),
        (10, "0"),
        (20, "0"),
        (230, "-1"),
        (0, "ATTRIB"),
        (8, "0"),
        (62, "3"),
        (10, "0"),
        (20, "0"),
        (40, "1"),
        (1, "P-1"),
        (2, "NO"),
        (70, "0"),
        (0, "SEQEND"),
    ]));
    blocks.extend(groups(&[(0, "ENDBLK")]));
    let entities = groups(&[(0, "INSERT"), (8, "0"), (2, "B"), (10, "0"), (20, "0")]);
    let r = dxf::read(
        &dxf_of(&[("BLOCKS", blocks), ("ENTITIES", entities)]),
        &DxfReadOptions::default(),
    )
    .expect("read");
    let b = r.blocks.iter().find(|b| b.name == "B").expect("B kept");
    use kentos_contracts::LookPart::{Color, LineWeight};
    let parts: Vec<(bool, bool, bool, bool)> = b
        .entities
        .iter()
        .map(|e| {
            let (base, look) = (e.base(), &e.base().look);
            assert_eq!(
                kentos_contracts::look_problem(
                    look,
                    base.color.is_some(),
                    base.line_weight.is_some(),
                    true
                ),
                None,
                "{e:?}"
            );
            (
                base.color.is_some(),
                look.by_layer.contains(&Color),
                base.line_weight.is_some(),
                look.by_layer.contains(&LineWeight),
            )
        })
        .collect();
    assert_eq!(
        parts,
        [
            // BYBLOCK: the insert's, whose colour and weight are its layer's; on 0 the line is on that layer.
            (false, true, false, true),
            // Its own green and 0,5 mm.
            (true, false, true, false),
            // BYLAYER: its layer's (here the outer insert's).
            (false, true, false, true),
            // The attribute's own green, the rest of the insert's look written on it.
            (true, false, false, true),
        ]
    );
}

#[test]
fn an_exploded_inserts_objects_take_only_their_by_block_parts_from_it() {
    // Docs/adr/8053 §13: an exploded insert hands its BYBLOCK parts on; an object's own line type, its BYLAYER and
    // its own transparency stay its own. Before, the insert's whole look was written over its objects': in one real
    // project 40 nested lines lost their own dashes, in another 373 BYLAYER lines took an insert's.
    let tables = groups(&[
        (0, "TABLE"),
        (2, "LAYER"),
        (0, "LAYER"),
        (2, "KAT"),
        (70, "0"),
        (62, "5"),
        (6, "DASHDOT"),
        (0, "ENDTAB"),
    ]);
    let line =
        |layer: &'static str, ltype: Option<&'static str>, transparency: Option<&'static str>| {
            let mut g = vec![(0, "LINE"), (8, layer)];
            if let Some(t) = ltype {
                g.push((6, t));
            }
            if let Some(t) = transparency {
                g.push((440, t));
            }
            g.extend([(10, "0"), (20, "0"), (11, "1"), (21, "1")]);
            groups(&g)
        };
    let mut anonymous = groups(&[(0, "BLOCK"), (2, "*U1"), (70, "1"), (10, "0"), (20, "0")]);
    anonymous.extend(line("0", Some("DASHED"), None));
    anonymous.extend(line("0", Some("BYBLOCK"), Some("16777216")));
    anonymous.extend(line("KAT", None, None));
    anonymous.extend(line("KAT", Some("BYBLOCK"), None));
    anonymous.extend(groups(&[(0, "ENDBLK")]));
    // The insert: its own dotted line type and 50 % transparency (alpha 128); from behind, so it is exploded.
    let insert = groups(&[
        (0, "INSERT"),
        (8, "KAT"),
        (6, "DOT"),
        (440, "33554560"),
        (2, "*U1"),
        (10, "0"),
        (20, "0"),
        (230, "-1"),
    ]);
    let read = |blocks: Vec<(i32, String)>, entities: Vec<(i32, String)>| {
        dxf::read(
            &dxf_of(&[
                ("TABLES", tables.clone()),
                ("BLOCKS", blocks),
                ("ENTITIES", entities),
            ]),
            &DxfReadOptions::default(),
        )
        .expect("read")
    };
    let looks = |entities: &[Entity]| -> Vec<(Option<LineType>, Option<f64>, bool)> {
        entities
            .iter()
            .map(|e| {
                let look = &e.base().look;
                (
                    look.line_type,
                    look.transparency,
                    look.by_layer
                        .contains(&kentos_contracts::LookPart::LineType),
                )
            })
            .collect()
    };
    // In the drawing.
    let r = read(anonymous.clone(), insert.clone());
    assert_eq!(
        looks(&r.entities),
        [
            // Its own dashes, not the insert's dots.
            (Some(LineType::Dashed), None, false),
            // BYBLOCK: the insert's dots and transparency.
            (Some(LineType::Dotted), Some(0.5), false),
            // BYLAYER on KAT: its layer's (none in the drawing).
            (None, None, false),
            // BYBLOCK on a layer of its own: the insert's.
            (Some(LineType::Dotted), None, false),
        ]
    );
    // In a kept block's definition, the insert there on 0 and BYLAYER.
    let mut blocks = anonymous;
    blocks.extend(groups(&[
        (0, "BLOCK"),
        (2, "B"),
        (70, "0"),
        (10, "0"),
        (20, "0"),
    ]));
    blocks.extend(groups(&[
        (0, "INSERT"),
        (8, "0"),
        (2, "*U1"),
        (10, "0"),
        (20, "0"),
        (230, "-1"),
    ]));
    blocks.extend(groups(&[(0, "ENDBLK")]));
    let r = read(
        blocks,
        groups(&[(0, "INSERT"), (8, "0"), (2, "B"), (10, "0"), (20, "0")]),
    );
    let b = r.blocks.iter().find(|b| b.name == "B").expect("B kept");
    assert_eq!(
        looks(&b.entities),
        [
            (Some(LineType::Dashed), None, false),
            // BYBLOCK on 0: on the insert's layer, the line type its layer's.
            (None, None, true),
            (None, None, true),
            // BYBLOCK on KAT: the insert's line type is its layer's, the outer insert's (BYBLOCK).
            (None, None, false),
        ]
    );
}

/// An associative hatch of model space is tied to the objects its paths name (97, 330s) by their places in the
/// import, its closed polyline the outer object and its circle an island, the file's seed kept (docs/adr/0333 §2).
#[test]
fn an_associative_hatch_is_tied_to_its_objects() {
    let r = read("dxf-hatch/in/assoc-polyline.dxf");
    let place = |e: &Entity| {
        r.entities
            .iter()
            .position(|x| std::ptr::eq(x, e))
            .map(|i| i as u32)
    };
    let ring = r
        .entities
        .iter()
        .find(|e| matches!(e, Entity::Polyline(_) | Entity::Polygon(_)));
    let circle = r.entities.iter().find(|e| matches!(e, Entity::Circle(_)));
    let Some(Entity::Hatch(h)) = r.entities.iter().find(|e| matches!(e, Entity::Hatch(_))) else {
        panic!("a hatch: {:?}", r.report);
    };
    let a = h
        .assoc
        .as_ref()
        .unwrap_or_else(|| panic!("tied: {:?}", r.report));
    assert_eq!(
        a.outer
            .as_ref()
            .and_then(kentos_contracts::import_placeholder_index),
        ring.and_then(place)
    );
    assert_eq!(
        a.islands
            .iter()
            .map(kentos_contracts::import_placeholder_index)
            .collect::<Vec<_>>(),
        vec![circle.and_then(place)]
    );
    assert!(near(a.seed, Vec2 { x: 1.0, y: 1.0 }));
    // Lines closing a face are its bounds.
    let r = read("dxf-hatch/in/assoc-lines.dxf");
    let Some(Entity::Hatch(h)) = r.entities.iter().find(|e| matches!(e, Entity::Hatch(_))) else {
        panic!("a hatch");
    };
    let a = h
        .assoc
        .as_ref()
        .unwrap_or_else(|| panic!("tied: {:?}", r.report));
    assert_eq!((a.outer, a.bounds.len()), (None, 4));
}

/// Another program's constraints (docs/adr/0338 §4): a constraint group in the OBJECTS section is said, not read; the
/// geometry comes as drawn. A file without one says nothing of constraints.
#[test]
fn constraint_groups_are_said_not_read() {
    let line = "0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n10\n0\n20\n0\n11\n4\n21\n0\n0\nENDSEC\n";
    let objects = "0\nSECTION\n2\nOBJECTS\n0\nACDBASSOC2DCONSTRAINTGROUP\n5\n1F\n\
                   0\nACDBASSOC2DCONSTRAINTGROUP\n5\n2A\n0\nENDSEC\n";
    let with = format!("{line}{objects}0\nEOF\n");
    let r = dxf::read(with.as_bytes(), &DxfReadOptions::default()).expect("reads");
    assert_eq!(r.entities.len(), 1, "the line comes as drawn");
    let said: Vec<_> = r
        .report
        .notes
        .iter()
        .filter(|n| n.what == "Kısıt")
        .collect();
    assert_eq!(said.len(), 1, "{:?}", r.report.notes);
    assert!(
        said[0].reason.contains("2 kısıt grubu"),
        "{}",
        said[0].reason
    );
    let without = format!("{line}0\nEOF\n");
    let r = dxf::read(without.as_bytes(), &DxfReadOptions::default()).expect("reads");
    assert!(r.report.notes.iter().all(|n| n.what != "Kısıt"));
    // CLASSES declares the class, by its name and its program name, in files with no constraint (a codec's whole class
    // list): not a constraint group.
    let classes = "0\nSECTION\n2\nCLASSES\n0\nCLASS\n  1\nACDBASSOC2DCONSTRAINTGROUP\n  2\n\
                   AcDbAssoc2dConstraintGroup\n  3\nObjectDBX Classes\n0\nENDSEC\n";
    let declared = format!("{classes}{line}0\nEOF\n");
    let r = dxf::read(declared.as_bytes(), &DxfReadOptions::default()).expect("reads");
    assert!(
        r.report.notes.iter().all(|n| n.what != "Kısıt"),
        "{:?}",
        r.report.notes
    );
    // Its objects after the declaration are counted, the CRLF lines and the code's spaces too.
    let both = format!("{classes}{line}{objects}0\nEOF\n").replace('\n', "\r\n");
    let r = dxf::read(both.as_bytes(), &DxfReadOptions::default()).expect("reads");
    assert!(
        r.report
            .notes
            .iter()
            .any(|n| n.what == "Kısıt" && n.reason.contains("2 kısıt grubu")),
        "{:?}",
        r.report.notes
    );
}

/// docs/adr/1001 §2: a pattern past a LIN file's 12 elements comes whole (16); past the 256 a drawing keeps it is cut
/// to 256 and said in the report, never silently.
#[test]
fn long_ltype_patterns_are_kept_whole_or_cut_with_a_note() {
    let text = format!(
        "0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLTYPE\n{}{}0\nENDTAB\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n0\nENDSEC\n0\nEOF\n",
        long_ltype("UZUN16", 16),
        long_ltype("UZUN300", 300)
    );
    let r = dxf::read(
        text.as_bytes(),
        &DxfReadOptions {
            unit: Some(kentos_contracts::DrawingUnit::M),
            ..Default::default()
        },
    )
    .unwrap();
    let elements = |name: &str| {
        r.line_types
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.elements.len())
    };
    assert_eq!(elements("UZUN16"), Some(16));
    assert_eq!(
        elements("UZUN300"),
        Some(kentos_contracts::MAX_STORED_PATTERN_ELEMENTS)
    );
    assert_eq!(kentos_contracts::line_types_problem(&r.line_types), None);
    let note = r
        .report
        .notes
        .iter()
        .find(|n| n.what == "Çizgi tipi deseni")
        .expect("the cut is said");
    assert!(
        note.reason.contains("UZUN300")
            && note.reason.contains("300")
            && note.reason.contains("256"),
        "{}",
        note.reason
    );
    assert!(
        !r.report.notes.iter().any(|n| n.reason.contains("UZUN16")),
        "a kept pattern is not a loss"
    );
}

/// A TrueType text's height is its capitals' height in other programs (docs/adr/8046 §3), KentOS's is its face's
/// em: a 40 of 2.5 in Arial is an em of 2.5 / (1466 / 2048) — Arial's capital H
/// is 1466 of its 2048 units. A shape file's (romans.shx, txt) is its capitals' in both; a TrueType face KentOS has not
/// got is drawn in Barlow, its capitals 0.7 of the em; a file without a STYLE table is in txt.
#[test]
fn a_truetype_text_s_height_is_its_capitals_height() {
    let style = |name: &'static str, file: &'static str| {
        vec![
            (0, "STYLE"),
            (2, name),
            (70, "0"),
            (40, "0"),
            (41, "1"),
            (50, "0"),
            (71, "0"),
            (42, "2.5"),
            (3, file),
            (4, ""),
        ]
    };
    let mut tables = vec![(0, "TABLE"), (2, "STYLE")];
    for (name, file) in [
        ("ARIAL", "arial.ttf"),
        ("SHX", "romans.shx"),
        ("TXT", "txt"),
        ("TIMES", "times.ttf"),
        ("COUR", "courbd.ttf"),
    ] {
        tables.extend(style(name, file));
    }
    tables.push((0, "ENDTAB"));
    let mut entities = Vec::new();
    for (s, y) in [
        ("ARIAL", "0"),
        ("SHX", "10"),
        ("TXT", "20"),
        ("TIMES", "30"),
        ("COUR", "40"),
    ] {
        entities.extend([
            (0, "TEXT"),
            (8, "0"),
            (10, "0"),
            (20, y),
            (40, "2.5"),
            (1, s),
            (7, s),
        ]);
    }
    let r = dxf::read(
        &dxf_of(&[("TABLES", groups(&tables)), ("ENTITIES", groups(&entities))]),
        &DxfReadOptions::default(),
    )
    .expect("read");
    let heights: Vec<(String, f64)> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Text(t) => Some((t.text.clone(), t.height)),
            _ => None,
        })
        .collect();
    assert_eq!(
        heights,
        vec![
            ("ARIAL".to_owned(), 2.5 / (1466.0 / 2048.0)),
            ("SHX".to_owned(), 2.5),
            ("TXT".to_owned(), 2.5),
            ("TIMES".to_owned(), 2.5 / (1356.0 / 2048.0)),
            ("COUR".to_owned(), 2.5 / (1213.0 / 2048.0)),
        ]
    );
    // Without a STYLE table: Standard, txt.shx.
    let bare = dxf::read(
        &dxf_of(&[(
            "ENTITIES",
            groups(&[
                (0, "TEXT"),
                (8, "0"),
                (10, "0"),
                (20, "0"),
                (40, "2.5"),
                (1, "Ada"),
            ]),
        )]),
        &DxfReadOptions::default(),
    )
    .expect("read");
    assert!(matches!(&bare.entities[..], [Entity::Text(t)] if t.height == 2.5));
}

/// An MTEXT's height, line spacing and indents are in its capitals' height too (docs/adr/8046 §3): other programs'
/// lines are 5/3 × 40 × 44 apart and its indents and tab stops multiples of 40, KentOS's of its em. An Arial MTEXT of
/// 40 = 2.5 is an em of 2.5 / (1466/2048) whose lines stand as far apart as other programs draw them: spacing 1466/2048
/// without a 44, twice that with 44 = 2; its first-line indent of 2 (5 drawing units) is 2 × 1466/2048 ems. In an SHX
/// style none changes.
#[test]
fn an_mtext_s_height_spacing_and_indents_are_its_capitals() {
    let arial = 1466.0 / 2048.0;
    let tables = groups(&[
        (0, "TABLE"),
        (2, "STYLE"),
        (0, "STYLE"),
        (2, "ARIAL"),
        (70, "0"),
        (40, "0"),
        (41, "1"),
        (50, "0"),
        (71, "0"),
        (42, "2.5"),
        (3, "arial.ttf"),
        (4, ""),
        (0, "STYLE"),
        (2, "SHX"),
        (70, "0"),
        (40, "0"),
        (41, "1"),
        (50, "0"),
        (71, "0"),
        (42, "2.5"),
        (3, "romans.shx"),
        (4, ""),
        (0, "ENDTAB"),
    ]);
    let mtext = |style: &'static str,
                 y: &'static str,
                 spacing: Option<&'static str>,
                 words: &'static str| {
        let mut g = vec![
            (0, "MTEXT"),
            (8, "0"),
            (10, "0"),
            (20, y),
            (40, "2.5"),
            (41, "0"),
            (71, "1"),
            (1, words),
            (7, style),
        ];
        if let Some(s) = spacing {
            g.extend([(73, "1"), (44, s)]);
        }
        g
    };
    let mut entities = Vec::new();
    entities.extend(mtext("ARIAL", "0", None, "Bir\\Piki"));
    entities.extend(mtext("ARIAL", "10", Some("2"), "Bir\\Piki"));
    entities.extend(mtext("ARIAL", "20", None, "\\pxi2;Girintili"));
    entities.extend(mtext("SHX", "30", Some("2"), "Bir\\Piki"));
    let r = dxf::read(
        &dxf_of(&[("TABLES", tables), ("ENTITIES", groups(&entities))]),
        &DxfReadOptions::default(),
    )
    .expect("read");
    let texts: Vec<&kentos_contracts::TextEntity> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Text(t) => Some(t),
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 4);
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-12;
    assert!(near(texts[0].height, 2.5 / arial), "{}", texts[0].height);
    assert!(
        texts[0]
            .paragraph
            .line_spacing
            .is_some_and(|s| near(s, arial)),
        "{:?}",
        texts[0].paragraph.line_spacing
    );
    assert!(
        texts[1]
            .paragraph
            .line_spacing
            .is_some_and(|s| near(s, 2.0 * arial)),
        "{:?}",
        texts[1].paragraph.line_spacing
    );
    let indent = texts[2].paragraph.layout.as_ref().and_then(|l| l.indent);
    assert!(indent.is_some_and(|i| near(i, 2.0 * arial)), "{indent:?}");
    // The same lines in KentOS's ems: 5/3 × em × spacing = 5/3 × 40 × 44.
    let pitch = |t: &kentos_contracts::TextEntity| {
        5.0 / 3.0 * t.height * t.paragraph.line_spacing.unwrap_or(1.0)
    };
    assert!(near(pitch(texts[0]), 5.0 / 3.0 * 2.5) && near(pitch(texts[1]), 5.0 / 3.0 * 2.5 * 2.0));
    assert_eq!(
        (texts[3].height, texts[3].paragraph.line_spacing),
        (2.5, Some(2.0)),
        "SHX: as the file says"
    );
}
