//! Texts, attributes, leaders, dimensions, paragraphs, styles, tables, curved texts and hatches by their fixtures (dxf_write.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

/// The millimetre fixture (`fixtures/formats/v1/dxf-write/units.input.json`,
/// docs/adr/0165 §2) goes out as its committed bytes, which
/// `scripts/fixtures/dxf_write_reference.py` checks without KentOS's code:
/// $INSUNITS 4 and every coordinate and length in millimetres.
#[test]
fn the_units_fixture_is_written_to_its_committed_bytes() {
    let report = written_as_committed("units");
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
}

/// The texts' fixture (`fixtures/formats/v1/dxf-write/texts.input.json`,
/// docs/adr/0145 §7) goes out as its committed bytes, which
/// `scripts/fixtures/dxf_write_reference.py` checks without KentOS's code;
/// the masks are said.
#[test]
fn the_texts_fixture_is_written_to_its_committed_bytes() {
    let report = written_as_committed("texts");
    let notes: Vec<(&str, &str, u32)> = report
        .notes
        .iter()
        .map(|n| (n.what.as_str(), n.reason.as_str(), n.count))
        .collect();
    assert_eq!(
        notes,
        [(
            "Yazı zemini",
            "DXF yazısının zemini yoktur: zemin KentOS verisi olarak yazıldı; başka programlar göstermez, KentOS geri okur",
            2
        )]
    );
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
}

/// Texts go out justified (72, 73 and 11; an attribute's 72, 74 and 11),
/// widened (41) and masked (KentOS's data) and come back as they were:
/// every alignment at its point exactly, the block's attribute definition
/// and its insert's value (docs/adr/0145 §7).
#[test]
fn texts_read_back_with_their_alignment_width_factor_and_mask() {
    let input = fixture_input("texts");
    let (text, _) = write(&input);
    let r = read(&text);
    let texts = |entities: &[Entity]| -> Vec<Entity> {
        entities
            .iter()
            .filter(|e| matches!(e, Entity::Text(_)))
            .map(|e| {
                let mut e = e.clone();
                let b = e.base_mut();
                b.id = 0;
                b.layer_id.clear();
                e
            })
            .collect()
    };
    assert_eq!(texts(&r.entities), texts(&input.entities));
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
    let [etiket] = r.blocks.as_slice() else {
        panic!("{:?}", r.blocks)
    };
    assert_eq!(etiket.attributes, input.blocks[0].attributes);
    let Some(Entity::Insert(i)) = r.entities.iter().find(|e| matches!(e, Entity::Insert(_))) else {
        panic!("no insert")
    };
    assert_eq!(i.base.attrs.get("No").map(String::as_str), Some("12"));
}

/// A block's attribute definitions and its inserts' values go out as ATTDEF
/// and ATTRIB and come back (docs/adr/0144 §7; the blocks fixture's Direk):
/// the tags as DXF wrote them, the values as the inserts showed them (a
/// default shown comes back as the insert's value), the other attributes
/// from KentOS's data, and no ATTRIB comes back as a text of its own.
#[test]
fn attributes_go_out_as_attdef_and_attrib_and_come_back() {
    let input = blocks_input();
    let (text, _) = write(&input);
    let r = read(&text);
    let direk = r.blocks.iter().find(|b| b.name == "Direk").expect("Direk");
    let given = input
        .blocks
        .iter()
        .find(|b| b.name == "Direk")
        .expect("Direk given");
    let back: Vec<(&str, Option<&str>, Option<&str>)> = direk
        .attributes
        .iter()
        .map(|a| (a.tag.as_str(), a.prompt.as_deref(), a.value.as_deref()))
        .collect();
    assert_eq!(
        back,
        [
            ("No", Some("Direk numarası"), Some("?")),
            ("Tür", Some("Lamba türü"), None),
            ("Kol boyu", None, Some("2.5 m")),
        ]
    );
    for (a, g) in direk.attributes.iter().zip(&given.attributes) {
        assert_eq!(
            (a.p, a.height, a.rotation),
            (g.p, g.height, g.rotation),
            "{}",
            a.tag
        );
    }
    assert_eq!(
        insert_values(&r, "Direk"),
        [
            vec![
                ("Kol boyu", "2.5 m"),
                ("Malzeme", "Çelik"),
                ("No", "7"),
                ("Tür", "LED")
            ],
            vec![("Kol boyu", "2.5 m"), ("No", "?"), ("Tür", "")],
        ]
    );
    assert!(
        !r.entities.iter().any(|e| matches!(e, Entity::Text(_))),
        "no ATTRIB comes back as a text"
    );
}

/// An insert's attribute values go out once, as its ATTRIBs: an ATTRIB
/// another program edited comes back edited, and an ATTRIB wins over
/// KentOS's data under its tag (§7).
#[test]
fn an_attrib_edited_elsewhere_wins() {
    // An attribute no definition holds whose value is on two lines stays in KentOS's data (docs/adr/3980, 4380).
    let mut input = blocks_input();
    if let Entity::Insert(i) = &mut input.entities[0] {
        i.base.attrs.insert("Bakım".into(), "iki\nsatır".into());
    }
    let (text, _) = write(&input);
    // KentOS's data of the first insert holds only that one: Malzeme went out as an ATTRIB too.
    let p = pairs(&text);
    let first = entities_of(&p, "INSERT")
        .into_iter()
        .find(|e| group(e, 2) == Some("Direk"))
        .expect("Direk's first insert");
    let data: Vec<&str> = first.iter().filter(|g| g.0 == 1000).map(|g| g.1).collect();
    assert!(
        data.contains(&"Bakım")
            && !data.contains(&"Malzeme")
            && !data.contains(&"No")
            && !data.contains(&"Tür"),
        "{data:?}"
    );
    // Another program sets its No to 8.
    let seven = "AcDbAttribute\r\n  2\r\nNo\r\n";
    let at = text.find("  0\r\nATTRIB\r\n").expect("an ATTRIB");
    let (head, rest) = text.split_at(at);
    let (value, tag) = (
        rest.find("  1\r\n7\r\n").expect("a 7"),
        rest.find(seven).expect("No's ATTRIB"),
    );
    assert!(value < tag, "the first ATTRIB is No's, 7");
    let edited = format!("{head}{}", rest.replacen("  1\r\n7\r\n", "  1\r\n8\r\n", 1));
    let back = read(&edited);
    let values = insert_values(&back, "Direk");
    assert_eq!(
        values[0].iter().find(|(k, _)| *k == "No"),
        Some(&("No", "8"))
    );
    // KentOS's data says No is the two lines (a hand edit): the ATTRIB's 7 wins.
    let clash = text.replacen("1000\r\nBakım\r\n", "1000\r\nNo\r\n", 1);
    assert_ne!(clash, text);
    let back = read(&clash);
    let values = insert_values(&back, "Direk");
    assert_eq!(
        values[0],
        [
            ("Kol boyu", "2.5 m"),
            ("Malzeme", "Çelik"),
            ("No", "7"),
            ("Tür", "LED")
        ]
    );
}

/// An insert's attributes no definition of its block holds go out as
/// invisible ATTRIBs (docs/adr/3980): tagged by their names, flag 70 = 1,
/// out of KentOS's data, and come back as the insert's attributes and no
/// text. A name that is no DXF tag as it is (a space) goes out as its tag with
/// "_", one that differs from another only by case with "_2" (docs/adr/4380),
/// their names in KentOS's data, said; a value on two lines stays in KentOS's
/// data alone, said. All come back as they were. A block without any
/// definition gets its ATTRIBs and SEQEND too.
#[test]
fn attributes_without_a_definition_go_out_as_invisible_attribs() {
    let mut input = blocks_input();
    let Entity::Insert(first) = &mut input.entities[0] else {
        panic!("Direk's first insert")
    };
    first.base.attrs.insert("Bakım notu".into(), "2026".into());
    first.base.attrs.insert("NOT".into(), "a".into());
    first.base.attrs.insert("Not".into(), "b".into());
    first
        .base
        .attrs
        .insert("Açıklama".into(), "iki\nsatır".into());
    let given = first.base.attrs.clone();
    let (text, report) = write(&input);
    let p = pairs(&text);
    let insert_at = p
        .iter()
        .position(|g| *g == (0, "INSERT"))
        .expect("an INSERT");
    let after = &p[insert_at + 1..];
    let seqend = after
        .iter()
        .position(|g| *g == (0, "SEQEND"))
        .expect("its SEQEND");
    let attribs: Vec<Vec<(i32, &str)>> = entities_of(&after[..seqend], "ATTRIB");
    let invisible: Vec<(&str, &str)> = attribs
        .iter()
        .filter(|a| group(a, 70) == Some("1"))
        .map(|a| {
            (
                group(a, 2).unwrap_or_default(),
                group(a, 1).unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        invisible,
        [
            ("Bakım_notu", "2026"),
            ("Malzeme", "Çelik"),
            ("NOT", "a"),
            ("Not_2", "b")
        ],
        "the two lines' value is not one line"
    );
    assert!(
        report
            .notes
            .iter()
            .any(|n| n.what == "Öznitelik" && n.reason.contains("yalnız KentOS verisinde kaldı")),
        "{:?}",
        report.notes
    );
    let renamed = report
        .notes
        .iter()
        .filter(|n| {
            n.what == "Öznitelik etiketi" && n.reason.contains("KentOS geri okurken düzeltir")
        })
        .count();
    // The two extra names and the definition's Kol boyu (docs/adr/4800).
    assert_eq!(renamed, 3, "{:?}", report.notes);
    let back = read(&text);
    let values = insert_values(&back, "Direk");
    // Every attribute back as it was; and, as before, the definition's default shown (Kol boyu, its name back by docs/adr/4800) as the insert's value.
    let mut want: Vec<(&str, &str)> = given
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    want.push(("Kol boyu", "2.5 m"));
    want.sort_unstable();
    assert_eq!(values[0], want, "every attribute back as it was");
    assert!(
        !back.entities.iter().any(|e| matches!(e, Entity::Text(_))),
        "no ATTRIB comes back as a text"
    );
}

/// docs/adr/4380: a name with a space goes out under its tag (“Bakım_notu”), the name in KentOS's data; read back,
/// the ATTRIB under the tag takes the name and its value the file's: edited elsewhere, the edit; its tag's case changed
/// elsewhere, still (DXF's tags are case-blind); deleted elsewhere, gone (KentOS's data does not bring it back); its
/// name taken by another ATTRIB (a hand edit of KentOS's data), the file wins and the tag stays as it is.
#[test]
fn a_tag_written_for_a_name_comes_back_by_kentos_data_and_the_file_wins() {
    let mut input = blocks_input();
    if let Entity::Insert(i) = &mut input.entities[0] {
        i.base.attrs.insert("Bakım notu".into(), "2026".into());
    }
    let (text, _) = write(&input);
    assert!(
        text.contains("  2\r\nBakım_notu\r\n 70\r\n1\r\n"),
        "its invisible ATTRIB under its tag"
    );
    assert!(
        text.contains("1000\r\ntagname\r\n1000\r\nBakım_notu\r\n1000\r\nBakım notu\r\n"),
        "its name in KentOS's data"
    );
    let value = |back: &ImportResult, k: &str| {
        insert_values(back, "Direk")[0]
            .iter()
            .find(|(n, _)| *n == k)
            .map(|(_, v)| v.to_string())
    };
    let back = read(&text);
    assert_eq!(value(&back, "Bakım notu").as_deref(), Some("2026"));
    assert_eq!(value(&back, "Bakım_notu"), None);
    // Edited elsewhere: the edit, under the name.
    let edited = text.replacen("  1\r\n2026\r\n", "  1\r\n2027\r\n", 1);
    assert_ne!(edited, text);
    assert_eq!(value(&read(&edited), "Bakım notu").as_deref(), Some("2027"));
    // Its tag upper-cased elsewhere: still the name.
    let upper = text.replacen("  2\r\nBakım_notu\r\n", "  2\r\nBAKIM_NOTU\r\n", 1);
    assert_eq!(value(&read(&upper), "Bakım notu").as_deref(), Some("2026"));
    // Deleted elsewhere: the ATTRIB's groups gone, the attribute gone.
    let start = text.find("  2\r\nBakım_notu\r\n").expect("its tag");
    let begin = text[..start]
        .rfind("  0\r\nATTRIB\r\n")
        .expect("its ATTRIB");
    let end = begin + 1 + text[begin + 1..].find("  0\r\n").expect("the next entity");
    let deleted = format!("{}{}", &text[..begin], &text[end..]);
    let back = read(&deleted);
    assert_eq!(value(&back, "Bakım notu"), None);
    assert_eq!(value(&back, "Bakım_notu"), None);
    // KentOS's data names it No, which an ATTRIB holds: No stays the file's 7, the tag keeps its value.
    let clash = text.replacen(
        "1000\r\nBakım_notu\r\n1000\r\nBakım notu\r\n",
        "1000\r\nBakım_notu\r\n1000\r\nNo\r\n",
        1,
    );
    assert_ne!(clash, text);
    let back = read(&clash);
    assert_eq!(value(&back, "No").as_deref(), Some("7"));
    assert_eq!(value(&back, "Bakım_notu").as_deref(), Some("2026"));
}

/// docs/adr/4800: a definition's tag DXF's tags cannot hold as the name is (“Kol boyu”) goes out as “Kol_boyu” with its
/// name in the ATTDEF's KentOS data, and only that ATTDEF's; read back, the definition and its inserts' values take the
/// name. The file wins: its tag upper-cased elsewhere (other programs write tags in capitals), still the name; renamed
/// elsewhere (the definition and its ATTRIBs), the new tag, and that is said; the record gone, the tag; the name
/// another ATTDEF's tag (a hand edit of KentOS's data), the tag stays.
#[test]
fn a_definition_s_tag_comes_back_by_its_attdef_s_kentos_data_and_the_file_wins() {
    let (text, _) = write(&blocks_input());
    let record = "1001\r\nKENTOS\r\n1002\r\n{\r\n1000\r\ntagname\r\n1000\r\nKol_boyu\r\n1000\r\nKol boyu\r\n1002\r\n}\r\n";
    assert_eq!(
        text.matches(record).count(),
        1,
        "the name in Kol_boyu's ATTDEF alone"
    );
    let attdef = text.find("  0\r\nATTDEF\r\n").expect("an ATTDEF");
    let no_record = |s: &str| !s.contains("tagname");
    let p = pairs(&text);
    for d in entities_of(&p, "ATTDEF") {
        let own = d.iter().any(|g| g.0 == 1000 && g.1 == "tagname");
        assert_eq!(own, group(&d, 2) == Some("Kol_boyu"), "{:?}", group(&d, 2));
    }
    assert!(
        no_record(&text[..attdef]),
        "no record before the definitions"
    );
    let tags = |r: &ImportResult| -> Vec<String> {
        r.blocks
            .iter()
            .find(|b| b.name == "Direk")
            .expect("Direk")
            .attributes
            .iter()
            .map(|a| a.tag.clone())
            .collect()
    };
    let first = |r: &ImportResult, k: &str| {
        insert_values(r, "Direk")[0]
            .iter()
            .find(|(n, _)| *n == k)
            .map(|(_, v)| v.to_string())
    };
    let back = read(&text);
    assert_eq!(tags(&back), ["No", "Tür", "Kol boyu"]);
    assert_eq!(first(&back, "Kol boyu").as_deref(), Some("2.5 m"));
    assert_eq!(first(&back, "Kol_boyu"), None);
    // Upper-cased elsewhere, in the definition and the ATTRIBs: still the name.
    let upper = text.replace("  2\r\nKol_boyu\r\n", "  2\r\nKOL_BOYU\r\n");
    assert_ne!(upper, text);
    let back = read(&upper);
    assert_eq!(tags(&back), ["No", "Tür", "Kol boyu"]);
    assert_eq!(first(&back, "Kol boyu").as_deref(), Some("2.5 m"));
    // Renamed elsewhere: the new tag, the record not taken, said.
    let renamed = text.replace("  2\r\nKol_boyu\r\n", "  2\r\nKOL_UZUNLUK\r\n");
    let back = read(&renamed);
    assert_eq!(tags(&back), ["No", "Tür", "KOL_UZUNLUK"]);
    assert_eq!(first(&back, "KOL_UZUNLUK").as_deref(), Some("2.5 m"));
    assert_eq!(first(&back, "Kol boyu"), None);
    assert!(
        back.report
            .notes
            .iter()
            .any(|n| n.what == "Öznitelik etiketi"
                && n.reason
                    .contains("“KOL_UZUNLUK” etiketi KentOS'un yazdığı “Kol_boyu” değil")),
        "{:?}",
        back.report.notes
    );
    // The record gone (another program dropped KentOS's data): the tag.
    let bare = text.replace(record, "");
    let back = read(&bare);
    assert_eq!(tags(&back), ["No", "Tür", "Kol_boyu"]);
    assert_eq!(first(&back, "Kol_boyu").as_deref(), Some("2.5 m"));
    // The record names it No, an ATTDEF's tag: the tag stays.
    let clash = text.replace(
        "1000\r\nKol_boyu\r\n1000\r\nKol boyu\r\n",
        "1000\r\nKol_boyu\r\n1000\r\nNo\r\n",
    );
    let back = read(&clash);
    assert_eq!(tags(&back), ["No", "Tür", "Kol_boyu"]);
    assert_eq!(first(&back, "No").as_deref(), Some("7"));
}

/// DXF's attribute texts are one line: a line break in a value, a default
/// or a prompt becomes a space, and is said.
#[test]
fn an_attribute_text_on_more_lines_is_written_on_one_and_said() {
    let mut input = blocks_input();
    let said = |input: &DxfWriteInput| {
        write(input)
            .1
            .notes
            .iter()
            .filter(|n| n.what == "Öznitelik")
            .count()
    };
    assert_eq!(said(&input), 0);
    if let Entity::Insert(i) = &mut input.entities[0] {
        i.base.attrs.insert("No".into(), "7\nA".into());
    }
    let (text, _) = write(&input);
    assert!(text.contains("  1\r\n7 A\r\n"), "the value on one line");
    assert_eq!(said(&input), 1);
    let mut input = blocks_input();
    let direk = input
        .blocks
        .iter_mut()
        .find(|b| b.name == "Direk")
        .expect("Direk");
    direk.attributes[0].prompt = Some("Direk\nnumarası".into());
    assert_eq!(said(&input), 1);
    let r = read(&write(&input).0);
    let back = r.blocks.iter().find(|b| b.name == "Direk").expect("Direk");
    assert_eq!(back.attributes[0].prompt.as_deref(), Some("Direk numarası"));
}

/// The leaders' fixture (`fixtures/formats/v1/dxf-write/leaders.input.json`,
/// docs/adr/0146 §8) goes out as its committed bytes, which
/// `scripts/fixtures/dxf_write_reference.py` checks without KentOS's code;
/// every arrowhead is its DXF block (docs/adr/0205 §7): nothing is said.
#[test]
fn the_leaders_fixture_is_written_to_its_committed_bytes() {
    let report = written_as_committed("leaders");
    assert!(other_notes(&report).is_empty(), "{:?}", report.notes);
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
}

/// A drawing's block named as a DXF arrow block (`_Open`) keeps its
/// name: the leader's open arrowhead is then KentOS's data, said; another
/// program draws Standard's filled one, KentOS reads the open one back.
#[test]
fn a_block_with_an_arrow_block_s_name_keeps_it() {
    let mut input = fixture_input("leaders");
    input.blocks[0].name = "_Open".into();
    let (text, report) = write(&input);
    assert!(
        report
            .notes
            .iter()
            .any(|n| n.what == "Kılavuz oku"
                && n.reason.contains("çizimin bir bloğunun adıyla aynı")),
        "{:?}",
        report.notes
    );
    let r = read(&text);
    let open = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Leader(l) => Some(l.arrow),
            _ => None,
        })
        .filter(|a| *a == Some(kentos_contracts::LeaderArrow::Open))
        .count();
    assert_eq!(open, 1);
}

/// Leaders go out as LEADERs with their notes' MTEXTs and come back as they
/// were: their vertices (the landing's end written as a hookline goes
/// again), notes (one with an escaped backslash and braces, one with a tab
/// MTEXT cannot hold), heights, turns exactly, arrowheads, masks, colour and
/// weight; the block's leader with its note. No note comes as a text of its
/// own (docs/adr/0146 §8).
#[test]
fn leaders_read_back_as_they_were() {
    let input = fixture_input("leaders");
    let (text, _) = write(&input);
    let r = read(&text);
    let leaders = |entities: &[Entity]| -> Vec<Entity> {
        entities
            .iter()
            .filter(|e| matches!(e, Entity::Leader(_)))
            .map(|e| {
                let mut e = e.clone();
                let b = e.base_mut();
                b.id = 0;
                b.layer_id.clear();
                e
            })
            .collect()
    };
    assert_eq!(leaders(&r.entities).len(), 17);
    assert_eq!(leaders(&r.entities), leaders(&input.entities));
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
    assert!(r.entities.iter().all(|e| !matches!(e, Entity::Text(_))));
    let [vana] = r.blocks.as_slice() else {
        panic!("{:?}", r.blocks)
    };
    assert_eq!(leaders(&vana.entities), leaders(&input.blocks[0].entities));
}

/// The new dimensions' fixture (`fixtures/formats/v1/dxf-write/dimensions.input.json`,
/// docs/adr/0147 §8) goes out as its committed bytes, which
/// `scripts/fixtures/dxf_write_reference.py` checks without KentOS's code:
/// an ordinate of the east and one of the north (DIMENSION type 6), an arc
/// length (ARC_DIMENSION), a jogged radius (LARGE_RADIAL_DIMENSION), Semt
/// and Eğim as aligned ones, a masked aligned one; Semt and Eğim are said.
#[test]
fn the_dimensions_fixture_is_written_to_its_committed_bytes() {
    let report = written_as_committed("dimensions");
    let notes: Vec<(&str, &str, u32)> = other_notes(&report)
        .into_iter()
        .map(|n| (n.what.as_str(), n.reason.as_str(), n.count))
        .collect();
    assert_eq!(
        notes,
        [(
            "Ölçü",
            "semt ve eğim ölçüleri DXF'te hizalı ölçü olarak, kendi çizgileri ve değeriyle yazıldı; başka programlar çizgilerini gösterir, KentOS ölçü olarak geri okur",
            2
        )]
    );
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
}

/// The new dimensions come back as they were (docs/adr/0147 §8): their
/// kinds, points, centres, offsets, heights, an ordinate's axis, a slope's
/// elevations and the mask; nothing is said.
#[test]
fn the_new_dimensions_read_back_as_they_were() {
    let input = fixture_input("dimensions");
    let (text, _) = write(&input);
    let r = read(&text);
    let dims = |entities: &[Entity]| -> Vec<Entity> {
        entities
            .iter()
            .filter(|e| matches!(e, Entity::Dimension(_)))
            .map(|e| {
                let mut e = e.clone();
                let b = e.base_mut();
                b.id = 0;
                b.layer_id.clear();
                e
            })
            .collect()
    };
    assert_eq!(dims(&r.entities).len(), 7);
    assert_eq!(dims(&r.entities), dims(&input.entities));
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
}

/// Multi-part lines and multi-point objects (docs/adr/0174 §5): DXF has
/// none, so each part goes out as a polyline and each point as a POINT, in
/// the committed bytes `scripts/fixtures/dxf_write_reference.py` checks
/// without KentOS's code; the report says so once for each; read back,
/// every part is a polyline and every point a point of its own with the
/// object's layer, colour, attributes and label.
#[test]
fn multi_part_lines_and_points_go_out_part_by_part() {
    let report = written_as_committed("parts");
    let notes: Vec<&str> = report.notes.iter().map(|n| n.what.as_str()).collect();
    assert!(notes.contains(&"Çok parçalı çoklu çizgi"), "{notes:?}");
    assert!(notes.contains(&"Çok noktalı nesne"), "{notes:?}");
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
    let input = fixture_input("parts");
    let (text, _) = write(&input);
    let r = read(&text);
    let paths: Vec<&kentos_contracts::PathEntity> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Polyline(p) => Some(p),
            _ => None,
        })
        .collect();
    let Entity::Polyline(road) = &input.entities[0] else {
        panic!("a polyline")
    };
    // The road's four parts, then the one-part polyline.
    assert_eq!(paths.len(), 5);
    for (k, p) in paths[..4].iter().enumerate() {
        assert_eq!(p.base.attrs, road.base.attrs, "part {k}");
        assert_eq!(p.base.label, road.base.label, "part {k}");
        assert_eq!(p.base.color, road.base.color, "part {k}");
        assert!(p.parts.is_none(), "part {k}");
    }
    let parts = road.parts.as_deref().expect("parts");
    assert_eq!(paths[1].pts, parts[0].pts);
    assert_eq!(paths[2].bulges.as_deref().map(|b| b[0]), Some(0.5));
    assert_eq!(paths[3].zs, parts[2].zs);
    let points: Vec<&kentos_contracts::PointEntity> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Point(p) => Some(p),
            _ => None,
        })
        .collect();
    assert_eq!(points.len(), 4);
    assert_eq!(
        points[..3].iter().map(|p| p.z).collect::<Vec<_>>(),
        [Some(850.5), None, Some(0.0)]
    );
    assert!(points.iter().all(|p| p.parts.is_none()));
    assert_eq!(points[1].base.label.as_deref(), Some("N-1"));
}

/// The multi-line texts' fixture (`fixtures/formats/v1/dxf-write/paragraphs.input.json`,
/// docs/adr/0182 §5) goes out as its committed bytes, which
/// `scripts/fixtures/dxf_write_reference.py` checks without KentOS's code;
/// the baseline alignment moved to the top and the raised letters a stack
/// cannot hold are said.
#[test]
fn the_paragraphs_fixture_is_written_to_its_committed_bytes() {
    let report = written_as_committed("paragraphs");
    let notes: Vec<(&str, u32)> = report
        .notes
        .iter()
        .map(|n| (n.what.as_str(), n.count))
        .collect();
    assert_eq!(
        notes,
        [("Çok satırlı yazı", 1), ("Çok satırlı yazı", 1)],
        "{:?}",
        report.notes
    );
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
}

/// Multi-line texts go out as MTEXT and come back as they were (docs/adr/0182
/// §5): their lines, box, spacing, width factor, mask, turn and letter
/// formats exactly; a baseline alignment as the top's, where the text stood;
/// raised letters a stack cannot hold on the line; a block's own.
#[test]
fn paragraphs_read_back_as_they_were() {
    let input = fixture_input("paragraphs");
    let (text, _) = write(&input);
    let r = read(&text);
    let texts = |entities: &[Entity]| -> Vec<TextEntity> {
        entities
            .iter()
            .filter_map(|e| match e {
                Entity::Text(t) => {
                    let mut t = t.clone();
                    t.base.id = 0;
                    t.base.layer_id.clear();
                    Some(t)
                }
                _ => None,
            })
            .collect()
    };
    let (got, want) = (texts(&r.entities), texts(&input.entities));
    assert_eq!(got.len(), 5);
    for i in [0, 1, 2] {
        assert_eq!(got[i], want[i], "text {}", i + 1);
    }
    // The baseline's left went out as the top's left: the same text where it stood.
    assert_eq!(
        (got[3].text.as_str(), got[3].align),
        (
            want[3].text.as_str(),
            Some(kentos_contracts::TextAlign::TopLeft)
        )
    );
    assert!(
        (got[3].p.y - (want[3].p.y + want[3].height)).abs() < 1e-9,
        "{:?}",
        got[3].p
    );
    // “1/2” cannot be stacked: it reads back on the line, the other run kept.
    assert_eq!(got[4].text, want[4].text);
    assert_eq!(got[4].paragraph.runs, want[4].paragraph.runs[1..]);
    let [note] = r.blocks.as_slice() else {
        panic!("{:?}", r.blocks)
    };
    let [Entity::Text(inside)] = note.entities.as_slice() else {
        panic!("{:?}", note.entities)
    };
    let Entity::Text(given) = &input.blocks[0].entities[0] else {
        panic!()
    };
    assert_eq!(
        (&inside.text, &inside.paragraph, inside.align),
        (&given.text, &given.paragraph, given.align)
    );
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
}

/// The styles' fixture (`fixtures/formats/v1/dxf-write/styles.input.json`,
/// docs/adr/0183 §7) goes out as its committed bytes, which
/// `scripts/fixtures/dxf_write_reference.py` checks without KentOS's code;
/// the open arrow and the dot without DXF's arrowhead blocks are said once.
#[test]
fn the_styles_fixture_is_written_to_its_committed_bytes() {
    let report = written_as_committed("styles");
    let notes: Vec<(&str, u32)> = other_notes(&report)
        .into_iter()
        .map(|n| (n.what.as_str(), n.count))
        .collect();
    assert_eq!(notes, [("Ölçü stili", 2)], "{:?}", report.notes);
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
}

/// The objects' styles go out as STYLE and DIMSTYLE records and come back
/// as they were (docs/adr/0183 §7): the styles the objects follow, each as
/// the project had it (its KENTOS data), under the reader's ids in the order
/// met (the block's first) and not one the objects do not follow; every
/// text's face and every dimension's look, their own changes too; a
/// styleless face without a style, Standard as Standart.
#[test]
fn styles_read_back_as_they_were() {
    let input = fixture_input("styles");
    let (text, _) = write(&input);
    let r = read(&text);
    let names = |v: Vec<&str>| v.into_iter().map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(
        r.text_styles
            .iter()
            .map(|s| s.name.clone())
            .collect::<Vec<_>>(),
        names(vec!["Ada no", "Yol adı", "Not"])
    );
    assert_eq!(
        r.dimension_styles
            .iter()
            .map(|s| s.name.clone())
            .collect::<Vec<_>>(),
        names(vec![
            "Mimari", "Kadastro", "Noktalı", "Açık", "Oksuz", "Renkli"
        ])
    );
    // The reader's id → the project's.
    let mut ids = BTreeMap::new();
    for (i, s) in r.text_styles.iter().enumerate() {
        assert_eq!(s.id, format!("dxf-text-{}", i + 1));
        let given = input
            .text_styles
            .iter()
            .find(|g| g.name == s.name)
            .expect("given");
        assert_eq!(
            kentos_contracts::TextStyleDef {
                id: given.id.clone(),
                ..s.clone()
            },
            *given
        );
        ids.insert(s.id.clone(), given.id.clone());
    }
    for (i, s) in r.dimension_styles.iter().enumerate() {
        assert_eq!(s.id, format!("dxf-dim-{}", i + 1));
        let given = input
            .dimension_styles
            .iter()
            .find(|g| g.name == s.name)
            .expect("given");
        assert_eq!(
            kentos_contracts::DimensionStyleDef {
                id: given.id.clone(),
                ..s.clone()
            },
            *given
        );
        ids.insert(s.id.clone(), given.id.clone());
    }
    let ours = |entities: &[Entity]| -> Vec<Entity> {
        entities
            .iter()
            .map(|e| {
                let mut e = e.clone();
                let base = e.base_mut();
                base.id = 0;
                base.layer_id.clear();
                match &mut e {
                    Entity::Text(t) => {
                        t.face.text_style = t
                            .face
                            .text_style
                            .take()
                            .map(|id| ids.get(&id).cloned().unwrap_or(id));
                    }
                    Entity::Dimension(d) => {
                        d.look.dim_style = d
                            .look
                            .dim_style
                            .take()
                            .map(|id| ids.get(&id).cloned().unwrap_or(id));
                    }
                    _ => {}
                }
                e
            })
            .collect()
    };
    let given: Vec<Entity> = ours(&input.entities)
        .into_iter()
        .filter(|e| !matches!(e, Entity::Insert(_)))
        .collect();
    let got: Vec<Entity> = ours(&r.entities)
        .into_iter()
        .filter(|e| !matches!(e, Entity::Insert(_)))
        .collect();
    assert_eq!(got.len(), given.len());
    for (i, (g, w)) in got.iter().zip(&given).enumerate() {
        assert_eq!(g, w, "object {}", i + 1);
    }
    let [block] = r.blocks.as_slice() else {
        panic!("{:?}", r.blocks)
    };
    assert_eq!(ours(&block.entities), ours(&input.blocks[0].entities));
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
}

/// The tables' fixture (`fixtures/formats/v1/dxf-write/tables.input.json`,
/// docs/adr/0184 §7) goes out as its committed bytes, which
/// `scripts/fixtures/dxf_write_reference.py` checks without KentOS's code:
/// each table an anonymous block of lines and texts and its INSERT, said once
/// for the three.
#[test]
fn the_tables_fixture_is_written_to_its_committed_bytes() {
    let report = written_as_committed("tables");
    let notes: Vec<(&str, u32)> = report
        .notes
        .iter()
        .map(|n| (n.what.as_str(), n.count))
        .collect();
    assert_eq!(notes, [("Tablo", 3)], "{:?}", report.notes);
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
}

/// Tables go out as anonymous blocks with their KENTOS data and come back as
/// they were (docs/adr/0184 §7): cells, sizes, merged range, alignments,
/// heading row, lines, frame, face, colour, label and attributes; a file's
/// source kept, a schedule's dropped (the objects read have ids of their own).
#[test]
fn tables_read_back_as_they_were() {
    let input = fixture_input("tables");
    let (text, _) = write(&input);
    let r = read(&text);
    let tables = |entities: &[Entity]| -> Vec<kentos_contracts::TableEntity> {
        entities
            .iter()
            .filter_map(|e| match e {
                Entity::Table(t) => {
                    let mut t = (**t).clone();
                    t.base.id = 0;
                    t.base.layer_id.clear();
                    t.base.line_weight = None;
                    Some(t)
                }
                _ => None,
            })
            .collect()
    };
    let (got, mut want) = (tables(&r.entities), tables(&input.entities));
    assert_eq!(got.len(), 3, "{:?}", r.report);
    want[0].source = None;
    assert_eq!(got, want);
    assert!(r.blocks.is_empty(), "{:?}", r.blocks);
}

/// The curved texts' fixture (`fixtures/formats/v1/dxf-write/curved.input.json`,
/// docs/adr/0196 §5) goes out as its committed bytes, which
/// `scripts/fixtures/dxf_write_reference.py` checks without KentOS's code:
/// each text along a curve an anonymous block of its letters where the
/// reference's layout puts them, and its INSERT; said once for the two, the
/// mask once.
#[test]
fn the_curved_fixture_is_written_to_its_committed_bytes() {
    let report = written_as_committed("curved");
    let notes: Vec<(&str, u32)> = report
        .notes
        .iter()
        .map(|n| (n.what.as_str(), n.count))
        .collect();
    assert_eq!(
        notes,
        [("Eğri boyunca yazı", 2), ("Eğri boyunca yazı", 1)],
        "{:?}",
        report.notes
    );
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
}

/// Texts along a curve go out as anonymous blocks with their KENTOS data and
/// come back as they were (docs/adr/0196 §5): words, height, turn, curve,
/// alignment, face, width factor, mask, colour and attributes; the straight
/// text stays a TEXT.
#[test]
fn curved_texts_read_back_as_they_were() {
    let input = fixture_input("curved");
    let (text, _) = write(&input);
    let r = read(&text);
    let texts = |entities: &[Entity]| -> Vec<kentos_contracts::TextEntity> {
        entities
            .iter()
            .filter_map(|e| match e {
                Entity::Text(t) => {
                    let mut t = t.clone();
                    t.base.id = 0;
                    t.base.layer_id.clear();
                    t.base.line_weight = None;
                    Some(t)
                }
                _ => None,
            })
            .collect()
    };
    let (got, want) = (texts(&r.entities), texts(&input.entities));
    assert_eq!(got.len(), 3, "{:?}", r.report);
    assert_eq!(got, want);
    assert!(r.blocks.is_empty(), "{:?}", r.blocks);
}

/// The hatches' fixture (`fixtures/formats/v1/dxf-write/hatches.input.json`,
/// docs/adr/0186 §9) goes out as its committed bytes, which
/// `scripts/fixtures/dxf_write_reference.py` checks without KentOS's code:
/// patterns turned and scaled, gradients by name with their two colours, the
/// tie left out and said once.
#[test]
fn the_hatches_fixture_is_written_to_its_committed_bytes() {
    let report = written_as_committed("hatches");
    let notes: Vec<(&str, &str, u32)> = report
        .notes
        .iter()
        .map(|n| (n.what.as_str(), n.reason.as_str(), n.count))
        .collect();
    assert_eq!(
        notes,
        [(
            "Tarama",
            "sınır nesneleri dosyaya yazılmadığından ilişkili tarama ilişkisiz yazıldı; DXF'te sınırını izlemez",
            1
        )],
        "{:?}",
        report.notes
    );
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
}
