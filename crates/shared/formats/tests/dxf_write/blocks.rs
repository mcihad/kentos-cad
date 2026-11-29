//! Blocks, inserts and the project's unit written and read back (dxf_write.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

/// The blocks are BLOCKs with their records, the ones they hold first, the
/// unused one left out; their objects are the block's, on 0 or their own
/// layer, BYBLOCK where they have no colour or weight of their own; the
/// inserts are INSERTs (mirrored as −Y, turned in degrees); what cannot be
/// written is said. The file still has what a DXF reader needs.
#[test]
fn blocks_are_written_as_blocks_their_inserts_as_inserts() {
    let (text, report) = write(&lights());
    let p = pairs(&text);
    let records: Vec<(&str, &str)> = entities_of(&p, "BLOCK_RECORD")
        .iter()
        .map(|r| (group(r, 2).unwrap_or(""), group(r, 5).unwrap_or("")))
        .collect();
    let names: Vec<&str> = records.iter().map(|r| r.0).collect();
    assert_eq!(names, ["*Model_Space", "*Paper_Space", "Lamba", "Direk"]);
    let blocks = blocks_of(&p);
    let written: Vec<&str> = blocks.iter().map(|b| b.0).collect();
    assert_eq!(written, ["*Model_Space", "*Paper_Space", "Lamba", "Direk"]);
    for (name, owner, objects) in &blocks[2..] {
        let record = records.iter().find(|r| r.0 == *name).map(|r| r.1);
        assert_eq!(Some(*owner), record, "{name}'s BLOCK is its record's");
        for o in objects {
            assert_eq!(group(o, 330), record, "{name}: {o:?}");
        }
    }
    let lamba = &blocks[2].2;
    // The bulb: on 0 with its own colour (true colour 0xF5D90A), BYBLOCK weight; the arm: on its own layer, BYBLOCK colour.
    assert_eq!(
        (
            group(&lamba[0], 8),
            group(&lamba[0], 420),
            group(&lamba[0], 370)
        ),
        (Some("0"), Some("16111882"), Some("-2"))
    );
    assert_eq!(
        (
            group(&lamba[1], 8),
            group(&lamba[1], 62),
            group(&lamba[1], 370)
        ),
        (Some("Yapı"), Some("0"), Some("-2"))
    );
    let direk = &blocks[3].2;
    let nested = direk
        .iter()
        .find(|o| o[0] == (0, "INSERT"))
        .expect("the lamp's insert");
    assert_eq!(
        (group(nested, 2), group(nested, 50)),
        (Some("Lamba"), Some("90.0"))
    );
    let inserts = entities_of(&p, "INSERT");
    let placed: Vec<Vec<(i32, &str)>> = inserts
        .iter()
        .filter(|i| group(i, 330) == Some("17"))
        .cloned()
        .collect();
    assert_eq!(placed.len(), 2, "the unknown block's insert is left out");
    let first = &placed[0];
    assert_eq!(
        [2, 8, 41, 42, 43].map(|c| group(first, c)),
        [
            Some("Direk"),
            Some("Yapı"),
            Some("2.5"),
            Some("-2.5"),
            Some("2.5")
        ]
    );
    let degrees: f64 = group(first, 50).expect("50").parse().expect("degrees");
    assert_eq!(degrees, 0.1 * 180.0 / std::f64::consts::PI);
    // What was not written is said; the unused block is not a note.
    let skipped: Vec<&str> = report.skipped.iter().map(|s| s.reason.as_str()).collect();
    assert_eq!(
        skipped,
        ["bloğunun tanımı dışa aktarılanlarda yok; yazılmadı"]
    );
    assert!(!text.contains("Kullanılmayan"));
    assert_eq!(report.counts.get("insert"), Some(&2));
    assert_eq!(
        report.counts.get("circle"),
        None,
        "a block's objects are not the drawing's"
    );
    // The header's extent holds the inserts' blocks, placed: the mirrored, scaled pole reaches 15 m.
    let at = |name: &str, code: i32| -> f64 {
        let i = p.iter().position(|&x| x == (9, name)).expect(name);
        p[i..]
            .iter()
            .find(|x| x.0 == code)
            .map(|x| x.1.parse().expect("number"))
            .expect("value")
    };
    assert!(
        at("$EXTMIN", 20) < X0 + 20.0 - 14.0,
        "{}",
        at("$EXTMIN", 20)
    );
    let unique: HashSet<&str> = p.iter().filter(|x| x.0 == 5).map(|x| x.1).collect();
    assert_eq!(
        unique.len(),
        p.iter().filter(|x| x.0 == 5).count(),
        "handles are unique"
    );
}

/// KentOS's own file reads back as the same blocks and inserts: the
/// definitions with their objects (a ring back in its polygon, a layer by
/// its DXF name, none of its own as none), the inserts exactly (the turn
/// from KentOS's data, the mirror from −Y, colour and attribute).
#[test]
fn blocks_read_back_as_the_same_blocks() {
    let input = lights();
    let (text, _) = write(&input);
    let r = read(&text);
    let names: Vec<&str> = r.blocks.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(names, ["Lamba", "Direk"]);
    let (lamba, direk) = (&r.blocks[0], &r.blocks[1]);
    let expect = |e: &Entity, layer: &str| {
        let mut e = e.clone();
        e.base_mut().layer_id = layer.into();
        e
    };
    let given = |n: u8| {
        input
            .blocks
            .iter()
            .find(|b| b.id == block_id(n))
            .expect("given")
    };
    assert_eq!(lamba.base, given(2).base);
    assert_eq!(
        lamba.entities,
        [
            expect(&given(2).entities[0], ""),
            expect(&given(2).entities[1], "Yapı")
        ]
    );
    assert_eq!(direk.base, given(1).base);
    assert_eq!(direk.entities[..2], given(1).entities[..2]);
    let Entity::Insert(nested) = &direk.entities[2] else {
        panic!("{:?}", direk.entities[2])
    };
    assert_eq!(
        (
            nested.block,
            nested.p,
            nested.scale,
            nested.rotation,
            nested.mirror
        ),
        (
            lamba.id,
            v(1.0, 8.0),
            1.0,
            std::f64::consts::FRAC_PI_2,
            false
        )
    );
    let inserts: Vec<&InsertEntity> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Insert(i) => Some(i),
            _ => None,
        })
        .collect();
    let Entity::Insert(first) = &input.entities[0] else {
        panic!("an insert")
    };
    assert_eq!(
        (
            inserts[0].block,
            inserts[0].p,
            inserts[0].scale,
            inserts[0].rotation,
            inserts[0].mirror
        ),
        (direk.id, first.p, 2.5, 0.1, true)
    );
    assert_eq!(inserts[0].base.color.as_deref(), Some("#E5484D"));
    assert_eq!(
        inserts[0].base.attrs.get("No").map(String::as_str),
        Some("7")
    );
    assert_eq!(inserts[0].base.layer_id, "Yapı");
    assert_eq!(
        (inserts[1].scale, inserts[1].rotation, inserts[1].mirror),
        (1.0, 0.0, false)
    );
}

/// Names DXF cannot take as they are, and a block that holds itself.
#[test]
fn block_names_dxf_refuses_change_and_a_block_holding_itself_is_written_once() {
    let dot = || pole_like();
    let input = DxfWriteInput {
        allow_polyline_loss: false,
        layouts: Vec::new(),
        blocks: vec![
            definition(1, "Kapi", v(0.0, 0.0), vec![dot()]),
            definition(2, "KAPI", v(0.0, 0.0), vec![dot()]),
            definition(3, "*Adsız", v(0.0, 0.0), vec![dot()]),
            definition(4, "Ağaç/Çınar", v(0.0, 0.0), vec![dot()]),
            definition(
                5,
                "Döngü",
                v(0.0, 0.0),
                vec![dot(), insert("", 5, v(1.0, 0.0), 1.0, 0.0, false)],
            ),
        ],
        ..input(
            (1..=5)
                .map(|n| insert("parsel", n, tm(f64::from(n), 0.0), 1.0, 0.0, false))
                .collect(),
        )
    };
    let (text, report) = write(&input);
    let r = read(&text);
    let names: Vec<&str> = r.blocks.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(names, ["Kapi", "KAPI (2)", "_Adsız", "Ağaç_Çınar", "Döngü"]);
    let notes: Vec<&str> = report
        .notes
        .iter()
        .filter(|n| n.what == "Blok adı")
        .map(|n| n.reason.as_str())
        .collect();
    assert_eq!(
        notes,
        [
            "“KAPI” bloğu “KAPI (2)” adıyla yazıldı (aynı adlı başka bir blok var; DXF blok adları büyük/küçük harf ayırmaz)",
            "“*Adsız” bloğu “_Adsız” adıyla yazıldı (DXF'in kabul etmediği karakterler “_” oldu)",
            "“Ağaç/Çınar” bloğu “Ağaç_Çınar” adıyla yazıldı (DXF'in kabul etmediği karakterler “_” oldu)",
        ]
    );
    assert!(
        report
            .skipped
            .iter()
            .any(|s| s.reason == "“Döngü” bloğu kendini içeriyor; o yerleştirme yazılmadı"),
        "{:?}",
        report.skipped
    );
    assert_eq!(
        r.blocks[4].entities.len(),
        1,
        "written once, without its insert of itself"
    );
    assert_eq!(
        r.entities
            .iter()
            .filter(|e| matches!(e, Entity::Insert(_)))
            .count(),
        5
    );
}

/// The blocks' fixture (`fixtures/formats/v1/dxf-write/blocks.input.json`,
/// written by hand) goes out as its committed bytes: `KENTOS_WRITE_DXF=1`
/// rewrites them (read the difference first), and `scripts/fixtures/dxf_write_reference.py`
/// checks them against the input without KentOS's code.
#[test]
fn the_blocks_fixture_is_written_to_its_committed_bytes() {
    let report = written_as_committed("blocks");
    let notes: Vec<(&str, &str)> = report
        .notes
        .iter()
        .map(|n| (n.what.as_str(), n.reason.as_str()))
        .collect();
    assert_eq!(
        notes,
        [
            (
                "Katman rengi",
                "“Parsel sınırı”: “fg-dim” (ikincil mürekkep) tema rengi DXF'te 8 (gri) oldu"
            ),
            (
                "Blok adı",
                "“Ağaç/Çınar” bloğu “Ağaç_Çınar” adıyla yazıldı (DXF'in kabul etmediği karakterler “_” oldu)"
            ),
            (
                "Adalı alan",
                "adaları ayrı kapalı çoklu çizgiler olarak yazıldı (KentOS'a geri okununca yine adalı alan olur)"
            ),
            (
                "Öznitelik etiketi",
                "“Direk” bloğunun “Kol boyu” etiketi “Kol_boyu” olarak yazıldı (DXF'te etiket boşluk içermez, büyük küçük harf ayırmaz); adı ATTDEF'in KentOS verisinde, KentOS geri okurken düzeltir"
            ),
            (
                "Blok açıklaması",
                "DXF'te açıklama tek satırdır; satır sonları boşluk oldu"
            ),
        ]
    );
    let skipped: Vec<&str> = report.skipped.iter().map(|s| s.reason.as_str()).collect();
    assert_eq!(
        skipped,
        ["bloğunun tanımı dışa aktarılanlarda yok; yazılmadı"]
    );
}

/// A local project's drawing in millimetres (docs/adr/0165 §2): $INSUNITS 4,
/// every coordinate and length a thousand times its metres, the paper sizes
/// in millimetres too; read back into the same project it is the same
/// drawing in metres, and nothing is said of the unit.
#[test]
fn a_local_project_is_written_in_its_unit_and_read_back_in_metres() {
    let objects = objects();
    let mut mm = input(objects.clone());
    mm.unit = Some(DrawingUnit::Mm);
    let (text, report) = write(&mm);
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
    let (metres, _) = write(&input(objects.clone()));
    let (p, q) = (pairs(&text), pairs(&metres));
    let header = |p: &[(i32, &str)], name: &str, code: i32| -> f64 {
        let i = p.iter().position(|&x| x == (9, name)).expect(name);
        p[i..]
            .iter()
            .find(|x| x.0 == code)
            .map(|x| x.1.parse().expect("number"))
            .expect("value")
    };
    assert_eq!(
        (header(&p, "$INSUNITS", 70), header(&q, "$INSUNITS", 70)),
        (4.0, 6.0)
    );
    assert_eq!(
        header(&p, "$EXTMIN", 10),
        header(&q, "$EXTMIN", 10) * 1000.0
    );
    // The first line's start, and a circle's radius, a thousand times the metres.
    // The first of a kind that has the group.
    let value = |p: &[(i32, &str)], kind: &str, code: i32| -> f64 {
        entities_of(p, kind)
            .iter()
            .find_map(|e| e.iter().find(|x| x.0 == code))
            .map(|x| x.1.parse().expect("number"))
            .expect("value")
    };
    assert_eq!(value(&p, "LINE", 10), value(&q, "LINE", 10) * 1000.0);
    assert_eq!(value(&p, "CIRCLE", 40), value(&q, "CIRCLE", 40) * 1000.0);
    // A line type's dashes: millimetres on paper at 1:1000, in the drawing's millimetres.
    assert_eq!(value(&p, "LTYPE", 49), value(&q, "LTYPE", 49) * 1000.0);
    let r = dxf::read(
        text.as_bytes(),
        &DxfReadOptions {
            unit: Some(DrawingUnit::Mm),
            ..DxfReadOptions::default()
        },
    )
    .expect("reads");
    assert!(
        r.report.notes.iter().all(|n| n.what != "Birim"),
        "{:?}",
        r.report.notes
    );
    let want: Vec<Entity> = objects.iter().map(|e| expected(e, &layer_name)).collect();
    assert_eq!(r.entities.len(), want.len());
    for (got, want) in r.entities.iter().zip(&want) {
        assert!(same_within(got, want), "{got:?}\n{want:?}");
    }
}

/// An inch project's drawing (docs/adr/0262 §1): $INSUNITS 1, a line's
/// start in inches (metres × 10000 ÷ 254); read back into the same project
/// it is the drawing in metres again.
#[test]
fn an_inch_project_is_written_in_inches_and_read_back_in_metres() {
    let objects = objects();
    let mut inch = input(objects.clone());
    inch.unit = Some(DrawingUnit::In);
    let (text, report) = write(&inch);
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
    let (metres, _) = write(&input(objects.clone()));
    let (p, q) = (pairs(&text), pairs(&metres));
    let units = |p: &[(i32, &str)]| -> f64 {
        let i = p
            .iter()
            .position(|&x| x == (9, "$INSUNITS"))
            .expect("$INSUNITS");
        p[i..]
            .iter()
            .find(|x| x.0 == 70)
            .map(|x| x.1.parse().expect("number"))
            .expect("value")
    };
    assert_eq!(units(&p), 1.0);
    let value = |p: &[(i32, &str)], kind: &str, code: i32| -> f64 {
        entities_of(p, kind)
            .iter()
            .find_map(|e| e.iter().find(|x| x.0 == code))
            .map(|x| x.1.parse().expect("number"))
            .expect("value")
    };
    let (inches, m) = (value(&p, "LINE", 10), value(&q, "LINE", 10));
    assert!((inches - m * 10_000.0 / 254.0).abs() < 1e-6, "{inches} {m}");
    let r = dxf::read(
        text.as_bytes(),
        &DxfReadOptions {
            unit: Some(DrawingUnit::In),
            ..DxfReadOptions::default()
        },
    )
    .expect("reads");
    let want: Vec<Entity> = objects.iter().map(|e| expected(e, &layer_name)).collect();
    assert_eq!(r.entities.len(), want.len());
    for (got, want) in r.entities.iter().zip(&want) {
        assert!(same_within(got, want), "{got:?}\n{want:?}");
    }
}
