//! Objects, layers, the file's sections, dimensions, names and line weights written and read back (dxf_write.rs holds their helpers.)

use super::*;

#[test]
fn dimension_object_association_loss_is_reported_in_every_export_form_and_metadata_mode() {
    use kentos_contracts::{DxfForm, ReportSeverity};
    for form in [DxfForm::Native, DxfForm::Block] {
        for metadata in [false, true] {
            let mut entity = dimensions().remove(0);
            let Entity::Dimension(dimension) = &mut entity else {
                unreachable!()
            };
            dimension.refs = Some(
                serde_json::from_value(serde_json::json!({
                    "a":{"uid":"0192f5a1-2900-7000-8000-0000000000d1","place":{"kind":"start"}},
                    "b":{"uid":"0192f5a1-2900-7000-8000-0000000000d1","place":{"kind":"end"}}
                }))
                .unwrap(),
            );
            let mut i = input(vec![entity]);
            i.annotations.dimensions = form;
            i.annotations.metadata = metadata;
            let before = serde_json::to_value(&i).unwrap();
            let (text, report) = write(&i);
            let warning = report.notes.iter().find(|n| n.what == "Ölçü bağı").unwrap();
            assert_eq!(warning.count, 1);
            assert_eq!(warning.severity, Some(ReportSeverity::Warning));
            assert_eq!(warning.reason, dxf::DIMENSION_REFERENCE_LOSS);
            assert_eq!(serde_json::to_value(&i).unwrap(), before);
            let back = read(&text);
            assert!(
                back.entities
                    .iter()
                    .all(|e| !matches!(e, Entity::Dimension(d) if d.refs.is_some()))
            );
            let Entity::Dimension(d) = &mut i.entities[0] else {
                unreachable!()
            };
            d.refs = None;
            assert!(!write(&i).1.notes.iter().any(|n| n.what == "Ölçü bağı"));
        }
    }
}

#[test]
fn every_kind_reads_back_as_the_same_object() {
    let objects = objects();
    let (text, report) = write(&input(objects.clone()));
    let r = read(&text);
    let want: Vec<Entity> = objects.iter().map(|e| expected(e, &layer_name)).collect();
    assert_eq!(r.entities.len(), want.len(), "{:#?}", r.report);
    for (got, want) in r.entities.iter().zip(&want) {
        assert_eq!(got, want);
    }
    // Nothing was approximated on the way back.
    assert!(r.report.skipped.is_empty(), "{:?}", r.report.skipped);
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
    let facts: Vec<(&str, &str)> = r
        .report
        .source
        .iter()
        .map(|f| (f.label.as_str(), f.value.as_str()))
        .collect();
    assert!(facts.contains(&("Sürüm", "DXF 2007 (AC1021)")), "{facts:?}");
    assert!(facts.contains(&("Karakter kodlaması", "UTF-8")));
    assert!(facts.contains(&("Birim ($INSUNITS)", "metre")));
    // The writer's own report: every object by kind, the holes said.
    let written: u32 = report.counts.values().sum();
    assert_eq!(written as usize, objects.len());
    assert_eq!(report.counts.get("hatch"), Some(&4));
    assert_eq!(report.counts.get("dimension"), Some(&7));
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
    assert!(report.notes.iter().any(|n| n.what == "Adalı alan"));
}

#[test]
fn layers_keep_colour_line_type_weight_visibility_and_lock() {
    let (text, report) = write(&input(objects()));
    let r = read(&text);
    let got: Vec<(String, String, LineType, Option<f64>, bool, bool)> = r
        .layers
        .iter()
        .map(|l| {
            (
                l.name.clone(),
                l.color.clone(),
                l.line_type,
                l.line_weight,
                l.visible,
                l.locked,
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            (
                "Parsel sınırı".into(),
                "fg-dim".into(),
                LineType::Continuous,
                Some(0.18),
                true,
                false
            ),
            (
                "Yapı".into(),
                "#7FB2E5".into(),
                LineType::Continuous,
                Some(0.25),
                true,
                false
            ),
            (
                "Yol ekseni".into(),
                "#e06c75".into(),
                LineType::Dashdot,
                Some(0.13),
                true,
                false
            ),
            (
                "Kot noktaları".into(),
                "ink".into(),
                LineType::Dotted,
                Some(0.35),
                false,
                true
            ),
            (
                "Yazılar".into(),
                "fg".into(),
                LineType::Dashed,
                Some(0.5),
                true,
                false
            ),
        ]
    );
    // Theme tokens are said: another program shows them as fixed colours.
    assert!(
        report
            .notes
            .iter()
            .any(|n| n.what == "Katman rengi" && n.reason.contains("fg-dim"))
    );
    // Dashes are sized for paper at the plot scale: 2.5 mm at 1:1000 is 2.5 m.
    assert!(text.contains("DASHED\r\n 70\r\n0\r\n  3\r\nKesikli __ __ __\r\n 72\r\n65\r\n 73\r\n2\r\n 40\r\n3.75\r\n 49\r\n2.5\r\n"));
}

#[test]
fn the_file_has_what_a_reader_needs() {
    let (text, _) = write(&input(objects()));
    assert!(text.ends_with("  0\r\nEOF\r\n"));
    let p = pairs(&text);
    let sections: Vec<&str> = p
        .windows(2)
        .filter(|w| w[0] == (0, "SECTION"))
        .map(|w| w[1].1)
        .collect();
    assert_eq!(
        sections,
        [
            "HEADER", "CLASSES", "TABLES", "BLOCKS", "ENTITIES", "OBJECTS"
        ]
    );
    let tables: Vec<&str> = p
        .windows(2)
        .filter(|w| w[0] == (0, "TABLE"))
        .map(|w| w[1].1)
        .collect();
    assert_eq!(
        tables,
        [
            "VPORT",
            "LTYPE",
            "LAYER",
            "STYLE",
            "VIEW",
            "UCS",
            "APPID",
            "DIMSTYLE",
            "BLOCK_RECORD"
        ]
    );
    // Every handle is unique and below the seed; every owner is a handle of the file.
    let seed = p
        .windows(2)
        .find(|w| w[0] == (9, "$HANDSEED"))
        .map(|w| u64::from_str_radix(w[1].1, 16).expect("seed"))
        .expect("$HANDSEED");
    // Group 5 is also the seed's own code in the header.
    let body = p
        .iter()
        .position(|&x| x == (2, "CLASSES"))
        .expect("CLASSES");
    let handles: Vec<u64> = p[body..]
        .iter()
        .filter(|(c, _)| *c == 5 || *c == 105)
        .map(|(_, v)| u64::from_str_radix(v, 16).expect("handle"))
        .collect();
    let unique: HashSet<u64> = handles.iter().copied().collect();
    assert_eq!(unique.len(), handles.len());
    assert!(handles.iter().all(|&h| h > 0 && h < seed));
    for (code, value) in &p {
        if matches!(code, 330 | 340 | 350 | 360 | 390 | 347 | 1005) && *value != "0" {
            let h = u64::from_str_radix(value, 16).expect("reference");
            assert!(
                unique.contains(&h),
                "group {code} names {value}, which no object has"
            );
        }
    }
    // Every application whose extended data the file holds is registered in the APPID table.
    let registered: HashSet<&str> = p
        .windows(8)
        .filter(|w| w[0] == (0, "APPID"))
        .filter_map(|w| w.iter().find(|x| x.0 == 2).map(|x| x.1))
        .collect();
    assert_eq!(registered, HashSet::from(["ACAD", "KENTOS"]));
    assert!(
        p.iter()
            .filter(|x| x.0 == 1001)
            .all(|x| registered.contains(x.1))
    );
    // The file opens on the drawing: the view's centre lies inside its extent.
    let at = |name: &str, code: i32| -> f64 {
        let i = p.iter().position(|&x| x == (9, name)).expect(name);
        p[i..]
            .iter()
            .find(|x| x.0 == code)
            .map(|x| x.1.parse().expect("number"))
            .expect("value")
    };
    assert!(at("$EXTMIN", 10) < Y0 && at("$EXTMAX", 20) > X0);
    assert_eq!(at("$INSUNITS", 70), 6.0);
    assert_eq!(at("$AUNITS", 70), 2.0);
    // Group codes are right-aligned in three places, as the format's files have them.
    assert!(
        text.starts_with("  0\r\nSECTION\r\n  2\r\nHEADER\r\n  9\r\n$ACADVER\r\n  1\r\nAC1021\r\n")
    );
}

/// Each dimension is a DIMENSION of its DXF type with a block of its own
/// (a block record, BLOCK, the lines and ticks, the arc as an ARC, the
/// value as MTEXT on layer 0 in the dimension's colour) and DXF's style
/// overrides; KentOS reads the same dimensions back (`every_kind_…`).
#[test]
fn a_dimension_is_a_dxf_dimension_with_a_block_of_its_own() {
    let (text, report) = write(&input(dimensions()));
    let p = pairs(&text);
    let dims = entities_of(&p, "DIMENSION");
    assert_eq!(dims.len(), 7);
    let types: Vec<i64> = dims
        .iter()
        .map(|d| group(d, 70).expect("70").parse::<i64>().expect("type") & 7)
        .collect();
    assert_eq!(types, [1, 1, 0, 0, 5, 4, 3]);
    let records: HashSet<&str> = entities_of(&p, "BLOCK_RECORD")
        .iter()
        .filter_map(|r| group(r, 2))
        .collect();
    let blocks = entities_of(&p, "BLOCK");
    let mtexts = entities_of(&p, "MTEXT");
    for (k, d) in dims.iter().enumerate() {
        let name = group(d, 2).expect("block name");
        assert_eq!(name, format!("*D{}", k + 1));
        assert!(records.contains(name), "{name}");
        let block = blocks
            .iter()
            .find(|b| group(b, 2) == Some(name))
            .expect("block");
        assert_eq!(group(block, 70), Some("1"));
        // The DSTYLE data: the text height is the dimension's, as its capitals' in Standard's Arial
        // (0.75 × 1466/2048, docs/adr/8046 §3).
        let at = d
            .iter()
            .position(|x| *x == (1000, "DSTYLE"))
            .expect("DSTYLE");
        assert_eq!(d[at + 2..at + 4], [(1070, "140"), (1040, "0.536865234375")]);
    }
    // Standard shows a redrawn value as KentOS does: DIMZIN and DIMAZIN keep
    // trailing zeros, DIMDSEP is a point, DIMRND is left out (ezdxf rounds 0 to whole numbers).
    let style = entities_of(&p, "DIMSTYLE");
    assert_eq!(style.len(), 1);
    assert_eq!(group(&style[0], 2), Some("Standard"));
    assert_eq!(
        [45, 78, 79, 278].map(|c| group(&style[0], c)),
        [None, Some("0"), Some("0"), Some("46")]
    );
    // The values: the app's for dimensions without a text, the own text otherwise (in MTEXT's notation).
    let values: Vec<&str> = mtexts.iter().map(|m| group(m, 1).expect("text")).collect();
    assert_eq!(
        values,
        [
            "10.500",
            "yol \\{kenar\\} \\\\ 45%%%%%%d ^ ",
            "12.500",
            "13.500",
            "14.500",
            "15.500",
            "Ø 7,00"
        ]
    );
    assert!(
        mtexts
            .iter()
            .all(|m| group(m, 8) == Some("0") && group(m, 62) == Some("0"))
    );
    // The own text is the dimension's text; the others have none (the measured value).
    assert_eq!(group(&dims[1], 1), Some(values[1]));
    assert_eq!(group(&dims[0], 1), Some(""));
    // The angular dimension's arc is one ARC, not chords.
    assert_eq!(entities_of(&p, "ARC").len(), 1);
    assert_eq!(report.counts.get("dimension"), Some(&7));
    assert!(
        other_notes(&report).iter().all(|n| n.what != "Ölçü"),
        "{:?}",
        report.notes
    );
    let r = read(&text);
    assert!(r.entities.iter().all(|e| matches!(e, Entity::Dimension(_))));
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
}

/// A dimension another program moved (its definition point is not where
/// KentOS put it) is drawn by its block, as any other program's dimension.
#[test]
fn a_dimension_changed_elsewhere_is_drawn_by_its_block() {
    let d = dimensions().remove(0);
    let (text, _) = write(&input(vec![d]));
    let at = text.find("  0\r\nDIMENSION\r\n").expect("DIMENSION");
    let ten = at + text[at..].find(" 10\r\n").expect("group 10") + " 10\r\n".len();
    let end = ten + text[ten..].find("\r\n").expect("value");
    let moved = format!("{}{}{}", &text[..ten], "452345.5", &text[end..]);
    let r = read(&moved);
    assert!(!r.entities.iter().any(|e| matches!(e, Entity::Dimension(_))));
    assert!(r.entities.iter().any(|e| matches!(e, Entity::Line(_))));
    let texts: Vec<&TextEntity> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Text(t) => Some(t),
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 1);
    assert_eq!(texts[0].text, "10.500");
    assert!(
        r.report
            .notes
            .iter()
            .any(|n| n.what == "Ölçü (DIMENSION)" && n.reason.contains("başka bir programda"))
    );
    // A definition point that cannot be read leaves the dimension to its block too; nothing is refused.
    let at13 = at + text[at..].find(" 13\r\n").expect("group 13") + " 13\r\n".len();
    let end13 = at13 + text[at13..].find("\r\n").expect("value");
    let broken = format!("{}{}{}", &text[..at13], "x", &text[end13..]);
    let r = read(&broken);
    assert!(!r.entities.iter().any(|e| matches!(e, Entity::Dimension(_))));
    assert!(r.entities.iter().any(|e| matches!(e, Entity::Line(_))));
    assert!(r.report.skipped.is_empty(), "{:?}", r.report.skipped);
}

#[test]
fn what_another_program_changed_wins_over_stale_kentos_data() {
    let arc = Entity::Arc(ArcEntity {
        base: with("parsel", |b| b.color = Some("fg".into())),
        c: tm(0.0, 0.0),
        r: 5.0,
        a0: atan2(3.0, 4.0),
        a1: 2.5,
        z: None,
    });
    let (text, _) = write(&input(vec![arc.clone()]));
    // As written, the radians come back exactly.
    let Entity::Arc(back) = &read(&text).entities[0] else {
        panic!()
    };
    assert_eq!((back.a0, back.a1), (atan2(3.0, 4.0), 2.5));
    assert_eq!(back.base.color.as_deref(), Some("fg"));
    // Another program turns the arc's start to 90° and its colour to red, keeping KentOS's data.
    let at = text.find("  0\r\nARC\r\n").expect("ARC");
    let (head, arc_text) = text.split_at(at);
    let p = pairs(arc_text);
    let start = p
        .iter()
        .find(|x| x.0 == 50)
        .map(|x| x.1.to_string())
        .expect("start angle");
    let edited = format!(
        "{head}{}",
        arc_text
            .replacen(&format!(" 50\r\n{start}\r\n"), " 50\r\n90.0\r\n", 1)
            .replacen(" 62\r\n7\r\n", " 62\r\n1\r\n", 1)
    );
    let Entity::Arc(back) = &read(&edited).entities[0] else {
        panic!()
    };
    assert_eq!(back.a0, std::f64::consts::FRAC_PI_2);
    assert_eq!(back.a1, 2.5);
    assert_eq!(back.base.color.as_deref(), Some("aci:1"));
}

#[test]
fn names_and_attributes_that_dxf_cannot_hold_as_they_are() {
    let mut long = BTreeMap::new();
    long.insert("Açıklama".to_string(), "uzun ".repeat(100));
    long.insert("Satırlar".to_string(), "bir\nİki\tüç".to_string());
    let big: BTreeMap<String, String> = (0..40)
        .map(|i| (format!("A{i}"), "x".repeat(500)))
        .collect();
    let mut layers = layers();
    layers.push(layer(
        "dup",
        "parsel SINIRI",
        &["İmar"],
        "#123456",
        LineType::Continuous,
        0.33,
    ));
    let entities = vec![
        Entity::Point(PointEntity {
            base: with("parsel", |b| b.attrs = long.clone()),
            p: tm(1.0, 1.0),
            z: None,
            parts: None,
        }),
        Entity::Point(PointEntity {
            base: with("parsel", |b| {
                b.attrs = big.clone();
                b.label = Some("büyük".into());
            }),
            p: tm(2.0, 2.0),
            z: None,
            parts: None,
        }),
        Entity::Line(LineEntity {
            base: base("dup"),
            a: tm(0.0, 0.0),
            b: tm(1.0, 0.0),
            za: None,
            zb: None,
        }),
        Entity::Line(LineEntity {
            base: base("yok"),
            a: tm(0.0, 0.0),
            b: tm(0.0, 1.0),
            za: None,
            zb: None,
        }),
        Entity::Text(TextEntity {
            annotative: None,
            base: base("yazi"),
            p: tm(0.0, 0.0),
            text: "iki\nsatır".into(),
            height: 1.0,
            rotation: 0.0,
            align: None,
            width_factor: None,
            mask: false,
            label_of: None,
            label_scale: None,
            paragraph: Default::default(),
            face: Default::default(),
            path: None,
            z: None,
        }),
        Entity::Circle(CircleEntity {
            base: base("parsel"),
            c: tm(0.0, 0.0),
            r: 0.0,
            z: None,
        }),
    ];
    let (text, report) = write(&DxfWriteInput {
        active_layer: None,
        allow_polyline_loss: false,
        layouts: Vec::new(),
        wall_detail: None,
        cut_height: None,
        uids: Default::default(),
        annotations: Default::default(),
        notes: Vec::new(),
        line_type_scale: None,
        attribute_display: None,
        pictures: Default::default(),
        views: Vec::new(),
        line_types: Vec::new(),
        entities: entities.clone(),
        layers,
        scale: 500.0,
        length_decimals: 2,
        grads: false,
        dimension_values: BTreeMap::new(),
        blocks: Vec::new(),
        unit: None,
        text_styles: Vec::new(),
        dimension_styles: Vec::new(),
        table_styles: Vec::new(),
        groups: Vec::new(),
    });
    let r = read(&text);
    // Long values came in pieces and control characters in caret notation: the attributes are back as they were.
    let Entity::Point(p) = &r.entities[0] else {
        panic!()
    };
    assert_eq!(p.base.attrs, long);
    // Over DXF's 16 KB the attributes and label are left out, and that is said.
    let Entity::Point(p) = &r.entities[1] else {
        panic!()
    };
    assert!(p.base.attrs.is_empty() && p.base.label.is_none());
    assert!(report.notes.iter().any(|n| n.what == "Öznitelikler"));
    // Layers of the same name (DXF names ignore case) take their groups in front; a weight DXF lacks moves.
    let Entity::Line(l) = &r.entities[2] else {
        panic!()
    };
    assert_eq!(l.base.layer_id, "İmar - parsel SINIRI");
    assert!(
        r.layers
            .iter()
            .any(|x| x.name == "Kadastro - Parsel sınırı")
    );
    assert!(
        report
            .notes
            .iter()
            .any(|n| n.what == "Çizgi kalınlığı" && n.reason.contains("0.35 mm"))
    );
    // An object on a layer the drawing lacks goes to 0.
    let Entity::Line(l) = &r.entities[3] else {
        panic!()
    };
    assert_eq!(l.base.layer_id, "0");
    // A text of two lines is an MTEXT and comes back so (docs/adr/0182 §5); a circle without a radius is
    // left out and said.
    let Entity::Text(t) = &r.entities[4] else {
        panic!()
    };
    assert_eq!(t.text, "iki\nsatır");
    assert_eq!(r.entities.len(), 5);
    assert!(report.skipped.iter().any(|s| s.what == "Daire"));
}

#[test]
fn nothing_to_write_is_still_a_file_others_open() {
    let (text, report) = write(&DxfWriteInput {
        active_layer: None,
        allow_polyline_loss: false,
        layouts: Vec::new(),
        wall_detail: None,
        cut_height: None,
        uids: Default::default(),
        annotations: Default::default(),
        notes: Vec::new(),
        line_type_scale: None,
        attribute_display: None,
        pictures: Default::default(),
        views: Vec::new(),
        line_types: Vec::new(),
        entities: Vec::new(),
        layers: Vec::new(),
        scale: 1000.0,
        length_decimals: 3,
        grads: false,
        dimension_values: BTreeMap::new(),
        blocks: Vec::new(),
        unit: None,
        text_styles: Vec::new(),
        dimension_styles: Vec::new(),
        table_styles: Vec::new(),
        groups: Vec::new(),
    });
    let r = read(&text);
    assert!(r.entities.is_empty() && r.layers.is_empty());
    assert!(report.counts.is_empty());
    assert!(
        text.contains("  2\r\n0\r\n 70\r\n0\r\n 62\r\n7\r\n"),
        "layer 0"
    );
}

#[test]
fn an_objects_line_weight_goes_out_as_370_and_comes_back_exactly() {
    // docs/adr/0139: the nearest of DXF's weights in 370; one it rounds goes in KentOS's
    // data and comes back exactly, while the file's 370 still is the weight it rounds to.
    let line = |w: Option<f64>, dy: f64| {
        Entity::Line(LineEntity {
            base: with("parsel", |b| b.line_weight = w),
            a: tm(dy, 0.0),
            b: tm(dy, 10.0),
            za: None,
            zb: None,
        })
    };
    let objects = vec![
        line(Some(0.35), 0.0),
        line(Some(0.33), 1.0),
        line(Some(0.0), 2.0),
        line(None, 3.0),
    ];
    let (text, report) = write(&input(objects.clone()));
    let p = pairs(&text);
    let written: Vec<Option<&str>> = entities_of(&p, "LINE")
        .iter()
        .map(|e| group(e, 370))
        .collect();
    assert_eq!(written, [Some("35"), Some("35"), Some("0"), None]);
    assert!(
        report.notes.iter().any(|n| n.what == "Nesne kalınlığı"),
        "{:?}",
        report.notes
    );
    let back = read(&text);
    let weights: Vec<Option<f64>> = back.entities.iter().map(|e| e.base().line_weight).collect();
    assert_eq!(weights, [Some(0.35), Some(0.33), Some(0.0), None]);
    // Another program sets the second one to 0.50 mm: its 370 wins over KentOS's stale 0.33.
    let at = text
        .match_indices("  0\r\nLINE\r\n")
        .nth(1)
        .expect("the second LINE")
        .0;
    let (head, rest) = text.split_at(at);
    let edited = format!(
        "{head}{}",
        rest.replacen("370\r\n35\r\n", "370\r\n50\r\n", 1)
    );
    let weights: Vec<Option<f64>> = read(&edited)
        .entities
        .iter()
        .map(|e| e.base().line_weight)
        .collect();
    assert_eq!(weights[1], Some(0.5));
}
