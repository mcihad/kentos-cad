//! Looks, line types, fonts, annotations, hatch boundaries, walls and building objects written and read back (dxf_write.rs holds their helpers.)

use super::*;

/// Patterns and gradients come back as they went out (docs/adr/0186 §9):
/// exactly from KentOS's data; without it (another program dropped it)
/// from the groups to a billionth, an inverted linear gradient the linear
/// one turned half round. A tie does not come back: the file's hatch
/// follows nothing.
#[test]
fn hatches_read_back_as_they_were() {
    let input = fixture_input("hatches");
    let (text, _) = write(&input);
    let hatches = |entities: &[Entity]| -> Vec<HatchEntity> {
        entities
            .iter()
            .filter_map(|e| match e {
                Entity::Hatch(h) => {
                    let mut h = h.clone();
                    h.base.id = 0;
                    h.base.layer_id.clear();
                    h.base.line_weight = None;
                    h.assoc = None;
                    Some(h)
                }
                _ => None,
            })
            .collect()
    };
    let want = hatches(&input.entities);
    let r = read(&text);
    assert_eq!(hatches(&r.entities), want);
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
    // Without KentOS's exact pattern the groups say it.
    let bare = read(&text.replace("\n1000\r\nhatch\r\n", "\n1000\r\nhatch-\r\n"));
    assert_ne!(bare.entities, r.entities);
    let mut want = want;
    let linear = &mut want[2].pattern;
    linear.angle = 210.0;
    linear.gradient.as_mut().expect("gradient").inverted = false;
    let got = hatches(&bare.entities);
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(&want) {
        let (g, w) = (
            serde_json::to_value(g).expect("JSON"),
            serde_json::to_value(w).expect("JSON"),
        );
        assert!(close_json(&g, &w), "{g}\n{w}");
    }
}

/// An object's look (docs/adr/0260): its own line type (with its LTYPE
/// record), pattern scale and transparency go out as 6, 48 and 440 and come
/// back as they were; a layer not printed goes out with 290 off and comes back
/// so; the objects are written in their drawing order, read back without it.
#[test]
fn an_objects_look_and_a_layers_plot_go_out_and_come_back() {
    let looked = |order: Option<i32>, f: &dyn Fn(&mut kentos_contracts::ObjectLook)| {
        Entity::Line(LineEntity {
            base: with("yapi", |b| {
                f(&mut b.look);
                b.look.order = order;
            }),
            a: tm(0.0, 0.0),
            b: tm(10.0, 0.0),
            za: None,
            zb: None,
        })
    };
    let objects = vec![
        looked(Some(2), &|l| {
            l.line_type = Some(LineType::Dashed);
            l.line_type_scale = Some(2.5);
            l.transparency = Some(0.5);
        }),
        looked(None, &|l| l.line_type = Some(LineType::Dotted)),
        looked(Some(-1), &|l| l.transparency = Some(0.9)),
    ];
    let mut inp = input(objects.clone());
    inp.layers[1].plot = Some(false);
    let (text, _) = write(&inp);
    let p = pairs(&text);
    let lines = entities_of(&p, "LINE");
    // Written in drawing order: −1, then 0 (no order), then 2.
    assert_eq!(group(&lines[0], 440), Some("33554457"));
    assert_eq!(group(&lines[1], 6), Some("DOT"));
    assert_eq!(group(&lines[2], 6), Some("DASHED"));
    assert_eq!(group(&lines[2], 48).map(|s| s.trim()), Some("2.5"));
    assert_eq!(group(&lines[2], 440), Some("33554560"));
    let r = read(&text);
    let looks: Vec<_> = r.entities.iter().map(|e| e.base().look.clone()).collect();
    assert_eq!(looks[0].transparency, Some(0.9));
    assert_eq!(looks[1].line_type, Some(LineType::Dotted));
    assert_eq!(
        (
            looks[2].line_type,
            looks[2].line_type_scale,
            looks[2].transparency
        ),
        (Some(LineType::Dashed), Some(2.5), Some(0.5))
    );
    assert!(looks.iter().all(|l| l.order.is_none()));
    let yapi = r
        .layers
        .iter()
        .find(|l| l.name == "Yapı")
        .expect("the layer");
    assert_eq!(yapi.plot, Some(false));
    assert!(
        r.layers
            .iter()
            .filter(|l| l.name != "Yapı")
            .all(|l| l.plot.is_none())
    );
}

/// The project's line types go out as LTYPE records and come back as the project's (docs/adr/0313 §6): a drawing
/// pattern as it is, a paper one in drawing units at the plot scale, a text attached to the element before it with
/// the Standard style, a shape left out and said; the layers and objects name them; $LTSCALE the project's.
#[test]
fn line_types_with_patterns_go_out_and_come_back() {
    use kentos_contracts::{
        LineTypeDef, PatternElement, PatternPlace, PatternShape, PatternText, PatternUnit,
    };
    let plain = |l: f64| PatternElement {
        length: l,
        text: None,
        shape: None,
    };
    let place = PatternPlace {
        scale: 0.1,
        rotation: 0.0,
        absolute: false,
        upright: false,
        x: -0.1,
        y: -0.05,
    };
    let gaz = LineTypeDef {
        name: "GAZ".into(),
        description: "Gaz hattı".into(),
        elements: vec![
            plain(0.5),
            plain(-0.2),
            PatternElement {
                length: 0.0,
                text: Some(PatternText {
                    text: "GAZ".into(),
                    style: "STANDARD".into(),
                    place: place.clone(),
                }),
                shape: None,
            },
            plain(-0.25),
        ],
        unit: PatternUnit::Drawing,
        source: Some("deneme.lin".into()),
    };
    let sinir = LineTypeDef {
        name: "SINIR".into(),
        description: String::new(),
        elements: vec![
            plain(0.25),
            plain(-0.1),
            PatternElement {
                length: 0.0,
                text: None,
                shape: Some(PatternShape {
                    name: "CIRC1".into(),
                    file: "ltypeshp.shx".into(),
                    place,
                }),
            },
            plain(-0.1),
        ],
        unit: PatternUnit::Drawing,
        source: None,
    };
    let ince = LineTypeDef {
        name: "KESIK-INCE".into(),
        description: String::new(),
        elements: vec![plain(2.0), plain(-1.0)],
        unit: PatternUnit::Paper,
        source: None,
    };
    let mut base = base("parsel");
    base.look.line_pattern = Some("KESIK-INCE".into());
    base.look.line_type = Some(LineType::Dashed);
    let l = LineEntity {
        base,
        a: Vec2 { x: 0.0, y: 0.0 },
        b: Vec2 { x: 10.0, y: 0.0 },
        za: None,
        zb: None,
    };
    let mut input = input(vec![Entity::Line(l)]);
    input.layers[0].line_pattern = Some("GAZ".into());
    input.layers[0].line_type = LineType::Dashed;
    input.line_types = vec![gaz.clone(), sinir, ince];
    input.line_type_scale = Some(2.5);
    let (text, report) = write(&input);
    assert!(
        report
            .notes
            .iter()
            .any(|n| n.what == "Çizgi tipi" && n.reason.contains("SINIR")),
        "the shape is said: {:?}",
        report.notes
    );
    let r = dxf::read(text.as_bytes(), &DxfReadOptions::default()).expect("reads");
    assert_eq!(r.line_type_scale, Some(2.5));
    let names: Vec<&str> = r.line_types.iter().map(|t| t.name.as_str()).collect();
    assert!(
        names.starts_with(&["GAZ", "SINIR", "KESIK-INCE"]),
        "{names:?}"
    );
    // The drawing pattern as it was, its text's style the Standard record's name.
    let back = &r.line_types[0];
    assert_eq!(back.elements.len(), 4);
    assert_eq!(back.elements[0].length, 0.5);
    let t = back.elements[2].text.as_ref().expect("its text");
    assert_eq!((t.text.as_str(), t.style.as_str()), ("GAZ", "STANDARD"));
    assert_eq!((t.place.scale, t.place.x, t.place.y), (0.1, -0.1, -0.05));
    // The paper pattern: 2 mm and 1 mm at 1:1000 are 2 m and 1 m in the drawing.
    let paper = &r.line_types[2];
    assert_eq!(paper.unit, PatternUnit::Drawing);
    assert_eq!(
        paper.elements.iter().map(|e| e.length).collect::<Vec<_>>(),
        [2.0, -1.0]
    );
    let layer = r
        .layers
        .iter()
        .find(|l| l.name == "Parsel sınırı")
        .expect("the layer");
    assert_eq!(layer.line_pattern.as_deref(), Some("GAZ"));
    assert_eq!(
        r.entities[0].base().look.line_pattern.as_deref(),
        Some("KESIK-INCE")
    );
    assert_eq!(r.entities[0].base().look.line_type, Some(LineType::Dashed));
}

#[test]
fn numeric_shx_marks_write_real_anonymous_shape_styles_and_keep_units_and_upright() {
    let mut input = input(Vec::new());
    input.unit = Some(DrawingUnit::Mm);
    input.scale = 20.;
    input.line_types=serde_json::from_value(serde_json::json!([
        {"name":"FENCE","unit":"paper","elements":[{"length":5.},{"length":-1.},{"length":0.,"shape":{"name":"1","file":"fence.shx","scale":1.5,"rotation":45.,"upright":true,"x":-0.5,"y":0.25}},{"length":-2.}]},
        {"name":"FENCE_ABSOLUTE","unit":"paper","elements":[{"length":5.},{"length":-1.},{"length":0.,"shape":{"name":"#1","file":"FENCE.SHX","scale":2.,"rotation":30.,"absolute":true}},{"length":-2.}]},
        {"name":"GATES","unit":"drawing","elements":[{"length":5.},{"length":-1.},{"length":0.,"shape":{"name":"2","file":"gates.shx"}},{"length":-2.}]}
    ])).unwrap();
    let (text, report) = write(&input);
    assert!(
        !report
            .notes
            .iter()
            .any(|n| n.reason.contains("şekli yazılmadı"))
    );
    assert!(text.contains("AC1027"));
    let pairs = pairs(&text);
    let styles = entities_of(&pairs, "STYLE");
    let anonymous: Vec<_> = styles.iter().filter(|s| s.contains(&(70, "1"))).collect();
    assert_eq!(anonymous.len(), 2);
    for style in &anonymous {
        assert!(style.contains(&(2, "")));
    }
    let handles: Vec<_> = anonymous
        .iter()
        .map(|s| u64::from_str_radix(s.iter().find(|g| g.0 == 5).unwrap().1, 16).unwrap())
        .collect();
    let references: Vec<_> = entities_of(&pairs, "LTYPE")
        .iter()
        .flat_map(|s| s.iter().filter(|g| g.0 == 340).map(|g| g.1))
        .collect();
    assert_eq!(references.len(), 3);
    assert!(
        references
            .iter()
            .all(|h| handles.contains(&u64::from_str_radix(h, 16).unwrap()))
    );
    assert_eq!(references[0], references[1]);
    assert_ne!(references[0], references[2]);
    let read = dxf::read(text.as_bytes(), &DxfReadOptions::default()).unwrap();
    let a = read.line_types[0]
        .elements
        .iter()
        .find_map(|e| e.shape.as_ref())
        .unwrap();
    assert_eq!((&*a.name, &*a.file), ("1", "fence.shx"));
    assert_eq!((a.place.scale, a.place.x, a.place.y), (30., -10., 5.));
    assert!(a.place.upright);
    assert!(!a.place.absolute);
    assert_eq!(a.place.rotation, 45.);
    let a = read.line_types[1]
        .elements
        .iter()
        .find_map(|e| e.shape.as_ref())
        .unwrap();
    assert_eq!(a.place.scale, 40.);
    assert!(a.place.absolute);
    assert_eq!(a.place.rotation, 30.);
}

/// A text style's Big Font is STYLE group 4 beside its SHX font in group 3 (docs/adr/1120 §4).
#[test]
fn a_text_styles_big_font_is_written_as_group_4_and_read_back() {
    use kentos_contracts::{
        DrawingFont, LineTypeDef, PatternElement, PatternPlace, PatternText, PatternUnit,
        TextStyleDef,
    };
    let mut i = input(Vec::new());
    i.text_styles = vec![TextStyleDef {
        id: "cjk".into(),
        name: "CJK".into(),
        font: DrawingFont::Barlow,
        bold: false,
        italic: false,
        oblique: None,
        height: None,
        width_factor: None,
        font_file: Some("kentos-uni.shx".into()),
        big_font_file: Some("kentos-big.shx".into()),
    }];
    let element = |length: f64, text: Option<PatternText>| PatternElement {
        length,
        text,
        shape: None,
    };
    i.line_types = vec![LineTypeDef {
        name: "SU".into(),
        description: String::new(),
        source: None,
        unit: PatternUnit::Paper,
        elements: vec![
            element(5., None),
            element(-2., None),
            element(
                0.,
                Some(PatternText {
                    text: "ŞU\\M+18140".into(),
                    style: "CJK".into(),
                    place: PatternPlace {
                        scale: 2.,
                        rotation: 0.,
                        absolute: false,
                        upright: false,
                        x: 0.,
                        y: -1.,
                    },
                }),
            ),
            element(-2., None),
        ],
    }];
    let (text, _) = write(&i);
    assert!(
        text.contains("  3\r\nkentos-uni.shx\r\n  4\r\nkentos-big.shx\r\n"),
        "group 4 beside group 3"
    );
    let back = read(&text);
    let s = back.text_styles.iter().find(|s| s.name == "CJK").unwrap();
    assert_eq!(s.big_font_file.as_deref(), Some("kentos-big.shx"));
    let p = back.line_types.iter().find(|p| p.name == "SU").unwrap();
    let t = p.elements.iter().find_map(|e| e.text.as_ref()).unwrap();
    assert_eq!(t.text, "ŞU\\M+18140", "the \\M+ code stays the Big Font's");
}

#[test]
fn complex_linetype_exports_its_actual_style_handle_fixed_height_and_degree_angle() {
    use kentos_contracts::{
        DrawingFont, LineTypeDef, PatternElement, PatternPlace, PatternText, PatternUnit,
        TextStyleDef,
    };
    let mut i = input(Vec::new());
    i.unit = Some(DrawingUnit::Mm);
    i.scale = 50.;
    i.text_styles = vec![TextStyleDef {
        id: "utility".into(),
        name: "Utility/Water".into(),
        font: DrawingFont::Barlow,
        bold: false,
        italic: false,
        oblique: Some(12.),
        height: Some(4.),
        width_factor: Some(0.8),
        font_file: Some("Barlow-Regular.ttf".into()),
        big_font_file: None,
    }];
    let make = |name: &str, style: &str| LineTypeDef {
        name: name.into(),
        description: String::new(),
        source: None,
        unit: PatternUnit::Paper,
        elements: vec![
            PatternElement {
                length: 5.,
                text: None,
                shape: None,
            },
            PatternElement {
                length: -2.,
                text: None,
                shape: None,
            },
            PatternElement {
                length: 0.,
                shape: None,
                text: Some(PatternText {
                    text: "HW".into(),
                    style: style.into(),
                    place: PatternPlace {
                        scale: 2.,
                        rotation: 90.,
                        absolute: true,
                        upright: false,
                        x: 0.1,
                        y: -0.05,
                    },
                }),
            },
            PatternElement {
                length: -2.,
                text: None,
                shape: None,
            },
        ],
    };
    i.line_types = vec![
        make("WATER", "Utility/Water"),
        make("MISSING", "Unresolved Font Style"),
    ];
    let before = serde_json::to_value(&i).unwrap();
    let (text, report) = write(&i);
    assert!(
        text.lines()
            .collect::<Vec<_>>()
            .as_chunks::<2>()
            .0
            .iter()
            .any(|p| p[0].trim() == "50" && p[1].parse::<f64>().ok() == Some(90.)),
        "raw DXF angle must be degrees"
    );
    assert!(
        text.contains("AC1021"),
        "existing version stays unchanged without U"
    );
    assert_eq!(serde_json::to_value(&i).unwrap(), before);
    let r = dxf::read(
        text.as_bytes(),
        &DxfReadOptions {
            unit: Some(DrawingUnit::M),
            scale: Some(50.),
            ..Default::default()
        },
    )
    .unwrap();
    let p = r.line_types.iter().find(|p| p.name == "WATER").unwrap();
    let text = p.elements.iter().find_map(|e| e.text.as_ref()).unwrap();
    assert_eq!(text.style, "UTILITY_WATER");
    assert_eq!(text.place.scale, 2.);
    assert!((text.place.rotation - 90.).abs() < 1e-12);
    assert!((text.place.x - 0.005).abs() < 1e-12);
    assert!(
        r.text_styles
            .iter()
            .any(|s| s.name == "Utility_Water"
                && s.font_file.as_deref() == Some("Barlow-Regular.ttf"))
    );
    assert!(
        report
            .notes
            .iter()
            .any(|n| n.what == "Çizgi tipi" && n.reason.contains("Unresolved Font Style"))
    );
    i.line_types[0].elements[2]
        .text
        .as_mut()
        .unwrap()
        .place
        .upright = true;
    let (upright, _) = write(&i);
    assert!(
        upright.contains("AC1027"),
        "U requires a compatible R2013 header"
    );
    assert!(
        upright.contains(" 74\r\n11\r\n"),
        "text + absolute + upright bits"
    );
    let back = read(&upright);
    assert!(
        back.line_types
            .iter()
            .find(|p| p.name == "WATER")
            .unwrap()
            .elements
            .iter()
            .find_map(|e| e.text.as_ref())
            .unwrap()
            .place
            .upright
    );
}

/// An attribute's options go into the ATTDEF's 70 (docs/adr/0317 §1): invisible 1, verify 4; its lock into the 280
/// after them (docs/adr/9510). An insert's ATTRIB says the same, and a constant one has none.
#[test]
fn an_attribute_s_options_are_its_flags() {
    let mut input = blocks_input();
    let direk = input
        .blocks
        .iter_mut()
        .find(|b| b.name == "Direk")
        .expect("Direk");
    direk.attributes[0].options.invisible = true;
    direk.attributes[0].options.verify = true;
    let (text, _) = write(&input);
    let at = text.find("AcDbAttributeDefinition").expect("an ATTDEF");
    let def = &text[at..at + 120];
    assert!(def.contains(" 70\r\n5\r\n"), "{def:?}");
    let (plain, _) = write(&blocks_input());
    let at = plain.find("AcDbAttributeDefinition").expect("an ATTDEF");
    assert!(plain[at..at + 120].contains(" 70\r\n0\r\n280\r\n1\r\n"));
    let attribs = |t: &str| t.matches("  0\r\nATTRIB\r\n").count();
    assert_eq!(attribs(&text), attribs(&plain));
    let mut input = blocks_input();
    for a in input.blocks.iter_mut().flat_map(|b| &mut b.attributes) {
        a.options.constant = true;
    }
    let (fixed, _) = write(&input);
    assert!(attribs(&fixed) < attribs(&plain));
}

/// A leader's other arms (docs/adr/0326 §1) go out each as a LEADER of its own (other programs draw them) and in the
/// leader's KentOS data; they come back as its arms, the arm LEADERs left out. Content blocks and tips' bindings are
/// not written, and that is said.
#[test]
fn a_leaders_arms_read_back_as_they_were() {
    let input = fixture_input("leaders");
    let mut first = input
        .entities
        .iter()
        .find_map(|e| match e {
            Entity::Leader(l) if l.text.is_some() => Some(l.clone()),
            _ => None,
        })
        .expect("a noted leader");
    let p = first.pts[0];
    first.arms = vec![
        kentos_contracts::LeaderArm {
            pts: vec![v(p.x + 3.0, p.y - 2.0)],
            tip: None,
        },
        kentos_contracts::LeaderArm {
            pts: vec![v(p.x - 1.5, p.y + 4.0), v(p.x + 0.5, p.y + 5.0)],
            tip: None,
        },
    ];
    let one = DxfWriteInput {
        entities: vec![Entity::Leader(first.clone())],
        blocks: Vec::new(),
        ..input
    };
    let (text, report) = write(&one);
    assert_eq!(entities_of(&pairs(&text), "LEADER").len(), 3);
    assert!(other_notes(&report).is_empty(), "{:?}", report.notes);
    let r = read(&text);
    let leaders: Vec<&kentos_contracts::LeaderEntity> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Leader(l) => Some(l),
            _ => None,
        })
        .collect();
    assert_eq!(leaders.len(), 1);
    assert_eq!(leaders[0].arms, first.arms);
    assert_eq!(leaders[0].pts, first.pts);
}

/// The annotations' forms (docs/adr/0327 §6): written as their look in blocks with KentOS's data, dimensions and
/// leaders come back whole (their kinds, points, texts and looks); without KentOS's data a table comes back as the
/// block it draws, a native dimension as a dimension. Each kind is said once with its form.
#[test]
fn annotations_come_back_by_the_form_and_data_they_were_written_with() {
    use kentos_contracts::{DxfAnnotations, DxfForm};
    let kinds = |r: &ImportResult, k: &str| r.entities.iter().filter(|e| e.kind() == k).count();
    // Dimensions and leaders as blocks, with KentOS's data.
    for (name, kind, what) in [
        ("dimensions", "dimension", "Ölçü"),
        ("leaders", "leader", "Kılavuz"),
    ] {
        let mut input = fixture_input(name);
        input.annotations = DxfAnnotations {
            dimensions: DxfForm::Block,
            leaders: DxfForm::Block,
            metadata: true,
        };
        let n = input.entities.iter().filter(|e| e.kind() == kind).count();
        let (text, report) = write(&input);
        let p = pairs(&text);
        // A block definition's are written as they are (the form is the drawing's objects').
        let inside = input
            .blocks
            .iter()
            .flat_map(|b| &b.entities)
            .filter(|e| matches!(e.kind(), "dimension" | "leader"))
            .count();
        assert_eq!(
            entities_of(&p, "DIMENSION").len() + entities_of(&p, "LEADER").len(),
            inside,
            "{name}"
        );
        assert!(
            report
                .notes
                .iter()
                .any(|n| n.what == what && n.reason.starts_with("blok görünüşü olarak")),
            "{:?}",
            report.notes
        );
        let r = read(&text);
        assert_eq!(kinds(&r, kind), n, "{name}: {:?}", r.report);
        let geometry = |e: &Entity| {
            let mut v = serde_json::to_value(e).expect("JSON");
            for k in [
                "id",
                "layerId",
                "attrs",
                "label",
                "color",
                "lineWeight",
                "refs",
                "tip",
                "blocks",
            ] {
                v.as_object_mut().expect("object").remove(k);
            }
            v
        };
        let wrote: Vec<serde_json::Value> = input
            .entities
            .iter()
            .filter(|e| e.kind() == kind)
            .map(geometry)
            .collect();
        let back: Vec<serde_json::Value> = r
            .entities
            .iter()
            .filter(|e| e.kind() == kind)
            .map(geometry)
            .collect();
        assert_eq!(wrote, back, "{name}");
    }
    // A table without KentOS's data: its block, no table.
    let mut input = fixture_input("tables");
    input.annotations = DxfAnnotations {
        metadata: false,
        ..DxfAnnotations::default()
    };
    let (text, report) = write(&input);
    assert!(
        report
            .notes
            .iter()
            .any(|n| n.what == "Tablo" && n.reason.contains("KentOS verisi olmadan")),
        "{:?}",
        report.notes
    );
    let r = read(&text);
    assert_eq!(kinds(&r, "table"), 0);
    // A native dimension without KentOS's data: still a dimension.
    let mut input = fixture_input("dimensions");
    input.annotations.metadata = false;
    let (text, _) = write(&input);
    let n = input
        .entities
        .iter()
        .filter(|e| e.kind() == "dimension")
        .count();
    let r = read(&text);
    // What DXF cannot say of a dimension KentOS draws its own way comes in as its lines and texts, and is said.
    let exploded: u32 = r
        .report
        .notes
        .iter()
        .filter(|n| n.what == "Ölçü (DIMENSION)")
        .map(|n| n.count)
        .sum();
    assert_eq!(
        kinds(&r, "dimension") + exploded as usize,
        n,
        "{:?}",
        r.report
    );
    assert!(kinds(&r, "dimension") >= 4);
}

/// A hatch's exact boundary (docs/adr/0328 §1): its arcs, an ellipse's hole and a spline edge go out as HATCH edges
/// and come back as the same loops, within a nanometre and a billionth of a radian; nothing is taken in pieces.
#[test]
fn a_hatch_boundary_goes_out_and_comes_back_exact() {
    use kentos_contracts::{HatchCurve, HatchLoop};
    use std::f64::consts::TAU;
    let o = tm(0.0, 0.0);
    let p = |x: f64, y: f64| v(o.x + x, o.y + y);
    let boundary = vec![
        HatchLoop {
            pts: vec![p(0.0, 0.0), p(12.0, 0.0), p(12.0, 8.0), p(0.0, 8.0)],
            bulges: Some(vec![0.0, -0.25, 0.0, 0.4]),
            curves: None,
        },
        HatchLoop {
            pts: vec![p(8.0, 4.0)],
            bulges: None,
            curves: Some(vec![Some(HatchCurve::Ellipse {
                c: p(6.0, 4.0),
                major: v(2.0, 0.0),
                ratio: 0.5,
                t0: 0.0,
                t1: -TAU,
            })]),
        },
        HatchLoop {
            pts: vec![p(2.0, 1.0), p(4.0, 1.0)],
            bulges: None,
            curves: Some(vec![
                None,
                Some(HatchCurve::Nurbs {
                    degree: 2,
                    ctrl: vec![p(4.0, 1.0), p(3.0, 3.0), p(2.0, 1.0)],
                    knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                    weights: Some(vec![1.0, 0.5, 1.0]),
                }),
            ]),
        },
    ];
    let hatch = Entity::Hatch(HatchEntity {
        base: base("yapi"),
        ring: vec![p(0.0, 0.0), p(12.0, 0.0), p(12.0, 8.0), p(0.0, 8.0)],
        holes: None,
        pattern: Box::new(HatchPattern::user(HatchPatternType::Solid, 0.0, 1.0)),
        assoc: None,
        boundary: Some(boundary.clone()),
        annotative: None,
        z: None,
    });
    let (text, _) = write(&input(vec![hatch]));
    let r = read(&text);
    assert!(
        r.report.notes.iter().all(|n| !n.reason.contains("parçalı")),
        "{:?}",
        r.report.notes
    );
    // The outer loop with its islands: the reader makes one hatch of the outer ring and its holes.
    let got: Vec<HatchLoop> = r
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Hatch(h) => h.boundary.clone(),
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(got.len(), 3, "{got:#?}");
    let near = |a: Vec2, b: Vec2| kentos_formats::math::hypot(a.x - b.x, a.y - b.y) < 1e-9;
    for (g, w) in got.iter().zip(&boundary) {
        assert_eq!(g.pts.len(), w.pts.len(), "{g:?}");
        assert!(g.pts.iter().zip(&w.pts).all(|(a, b)| near(*a, *b)), "{g:?}");
        for (i, (a, b)) in g
            .bulges
            .clone()
            .unwrap_or(vec![0.0; g.pts.len()])
            .iter()
            .zip(w.bulges.clone().unwrap_or(vec![0.0; w.pts.len()]))
            .enumerate()
        {
            assert!((a - b).abs() < 1e-9, "{i}: {a} {b}");
        }
        let curves = |l: &HatchLoop| l.curves.clone().unwrap_or(vec![None; l.pts.len()]);
        for (a, b) in curves(g).iter().zip(curves(w)) {
            match (a, b) {
                (None, None) => {}
                (
                    Some(HatchCurve::Ellipse {
                        c,
                        major,
                        ratio,
                        t0,
                        t1,
                    }),
                    Some(HatchCurve::Ellipse {
                        c: c2,
                        major: m2,
                        ratio: r2,
                        t0: s0,
                        t1: s1,
                    }),
                ) => {
                    assert!(near(*c, c2) && near(*major, m2) && (ratio - r2).abs() < 1e-12);
                    assert!(((t1 - t0) - (s1 - s0)).abs() < 1e-9, "{t0} {t1}");
                }
                (
                    Some(HatchCurve::Nurbs { ctrl, weights, .. }),
                    Some(HatchCurve::Nurbs {
                        ctrl: c2,
                        weights: w2,
                        ..
                    }),
                ) => {
                    assert!(ctrl.iter().zip(&c2).all(|(a, b)| near(*a, *b)));
                    assert_eq!(weights.as_deref(), w2.as_deref());
                }
                (a, b) => panic!("{a:?} {b:?}"),
            }
        }
    }
}

/// A wall (docs/adr/0339 §4): DXF has no wall, so it goes out as the plain pieces the drawing shows at the detail
/// asked for: at standard, the faces, the caps and its component's ANSI31 hatch; at schematic, its fill; the report
/// says so.
#[test]
fn a_wall_goes_out_as_its_pieces_at_its_detail() {
    use kentos_contracts::{ComponentHatch, WallComponent, WallDetail, WallEntity, WallFields};
    let o = tm(0.0, 0.0);
    let component = |name: &str, thickness: Option<f64>, hatch: Option<&str>| WallComponent {
        name: name.into(),
        material: None,
        material_id: None,
        thickness,
        edge: None,
        hatch: hatch.map(|p| ComponentHatch {
            pattern: p.into(),
            scale: 1.0,
            angle: 0.0,
            color: None,
        }),
        detail: WallDetail::Standard,
        priority: None,
        wrap: false,
    };
    let wall = Entity::Wall(WallEntity {
        base: base("yapi"),
        wall: Box::new(WallFields {
            pts: vec![o, v(o.x + 6.0, o.y), v(o.x + 6.0, o.y + 4.0)],
            bulges: None,
            closed: false,
            width: 0.25,
            justify: Default::default(),
            offset: 0.0,
            style: None,
            components: vec![
                component("Tuğla", None, Some("ANSI31")),
                component("Sıva", Some(0.03), None),
            ],
            caps: Default::default(),
            fill: Some("#5A5A5A".into()),
            height: None,
            arch: Default::default(),
            joins: Default::default(),
            cleanup: true,
            curtain: None,
        }),
    });
    // With KentOS's data the wall goes as its pieces' block and comes back as itself (docs/adr/0347 §2).
    let mut whole = input(vec![wall.clone()]);
    whole.wall_detail = Some(WallDetail::Standard);
    let (text, report) = write(&whole);
    assert!(
        report.notes.iter().any(|n| n.what == "Duvar"),
        "{:?}",
        report.notes
    );
    let back = read(&text);
    let Entity::Wall(sent) = &wall else {
        unreachable!()
    };
    assert!(
        matches!(back.entities.as_slice(), [Entity::Wall(w)] if w.wall == sent.wall),
        "{:?}",
        back.entities
    );
    // Without it, the pieces themselves (another program's file).
    let kinds = |detail: WallDetail| {
        let mut i = input(vec![wall.clone()]);
        i.wall_detail = Some(detail);
        i.annotations.metadata = false;
        let (text, report) = write(&i);
        assert!(
            report.notes.iter().any(|n| n.what == "Duvar"),
            "{:?}",
            report.notes
        );
        let r = read(&text);
        let mut kinds: Vec<String> = r
            .entities
            .iter()
            .map(|e| {
                serde_json::to_value(e).unwrap()["kind"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect();
        kinds.sort();
        (r, kinds)
    };
    let (r, standard) = kinds(WallDetail::Standard);
    assert!(standard.iter().any(|k| k == "hatch"), "{standard:?}");
    assert!(
        standard
            .iter()
            .filter(|k| *k == "polyline" || *k == "line")
            .count()
            >= 4,
        "{standard:?}"
    );
    let ansi = r
        .entities
        .iter()
        .any(|e| matches!(e, Entity::Hatch(h) if h.pattern.name.as_deref() == Some("ANSI31")));
    assert!(ansi, "the brick's hatch");
    let (r, schematic) = kinds(WallDetail::Schematic);
    assert!(
        r.entities
            .iter()
            .any(|e| matches!(e, Entity::Hatch(h) if h.pattern.kind == HatchPatternType::Solid)),
        "{schematic:?}"
    );
    assert!(
        !r.entities
            .iter()
            .any(|e| matches!(e, Entity::Hatch(h) if h.pattern.name.as_deref() == Some("ANSI31")))
    );
}

/// Walls with a tadilat durumu (docs/adr/8039 §4): each wall's lines on its layer's state layer, the iptal one dashed
/// (Mimarlar Odası's technique), its hatch on that layer's "-T" (EK-4 4.14.5 after the state); a wall without a state
/// stays on its layer, its hatch on the layer's "-T", as before. The report says how many.
#[test]
fn walls_with_a_renovation_state_go_on_their_state_layers() {
    use kentos_contracts::{
        ArchInfo, ArchPhase, ComponentHatch, WallComponent, WallDetail, WallEntity, WallFields,
    };
    let wall = |id: u32, y: f64, phase: Option<ArchPhase>| {
        let mut b = base("mm-duva-tugla");
        b.id = id;
        let o = tm(0.0, y);
        Entity::Wall(WallEntity {
            base: b,
            wall: Box::new(WallFields {
                pts: vec![o, v(o.x + 6.0, o.y)],
                bulges: None,
                closed: false,
                width: 0.25,
                justify: Default::default(),
                offset: 0.0,
                style: None,
                components: vec![WallComponent {
                    name: "Tuğla".into(),
                    material: None,
                    material_id: None,
                    thickness: None,
                    edge: None,
                    hatch: Some(ComponentHatch {
                        pattern: "ANSI31".into(),
                        scale: 1.0,
                        angle: 0.0,
                        color: None,
                    }),
                    detail: WallDetail::Standard,
                    priority: Some(1),
                    wrap: false,
                }],
                caps: Default::default(),
                fill: Some("#5A5A5A".into()),
                height: None,
                arch: ArchInfo {
                    phase,
                    ..Default::default()
                },
                joins: Default::default(),
                cleanup: true,
                curtain: None,
            }),
        })
    };
    let mut i = input(vec![
        wall(1, 0.0, Some(ArchPhase::Demolish)),
        wall(2, 10.0, Some(ArchPhase::New)),
        wall(3, 20.0, None),
    ]);
    i.layers.push(layer(
        "mm-duva-tugla",
        "MM-DUVA-TUGLA",
        &[],
        "ink",
        LineType::Continuous,
        0.5,
    ));
    i.wall_detail = Some(WallDetail::Standard);
    i.annotations.metadata = false;
    let (text, report) = write(&i);
    let r = read(&text);
    // Each wall's lines and hatches by its place along y.
    let layers_at = |y: f64, hatch: bool| -> Vec<String> {
        let mut out: Vec<String> = r
            .entities
            .iter()
            .filter(|e| matches!(e, Entity::Hatch(_)) == hatch)
            .filter(|e| {
                // A point of the piece: a line's end, a polyline's or a hatch's first corner.
                let at = match e {
                    Entity::Line(l) => Some(l.a.y),
                    Entity::Polyline(p) => p.pts.first().map(|p| p.y),
                    Entity::Hatch(h) => h.ring.first().map(|p| p.y),
                    _ => None,
                };
                at.is_some_and(|at| (at - tm(0.0, y).y).abs() <= 0.2)
            })
            .map(|e| e.base().layer_id.clone())
            .collect();
        out.sort();
        out.dedup();
        out
    };
    assert_eq!(layers_at(0.0, false), ["MM-DUVA-TUGLA-IPTAL"]);
    assert_eq!(layers_at(0.0, true), ["MM-DUVA-TUGLA-IPTAL-T"]);
    assert_eq!(layers_at(10.0, false), ["MM-DUVA-TUGLA-ILAVE"]);
    assert_eq!(layers_at(10.0, true), ["MM-DUVA-TUGLA-ILAVE-T"]);
    assert_eq!(layers_at(20.0, false), ["MM-DUVA-TUGLA"]);
    assert_eq!(layers_at(20.0, true), ["MM-DUVA-TUGLA-T"]);
    // The iptal layer is dashed; the others as their layer.
    let line_type = |name: &str| {
        r.layers
            .iter()
            .find(|l| l.name == name)
            .map(|l| l.line_type)
    };
    assert_eq!(line_type("MM-DUVA-TUGLA-IPTAL"), Some(LineType::Dashed));
    assert_eq!(line_type("MM-DUVA-TUGLA-ILAVE"), Some(LineType::Continuous));
    assert!(
        report
            .notes
            .iter()
            .any(|n| n.what == "Tadilat durumu" && n.count == 2),
        "{:?}",
        report.notes
    );
}

/// A wall on an EK-4 layer (docs/adr/8008): its hatches go on the layer's "-T" (the 2026 Dijital Hazırlama
/// Yönetmeliği's EK-4 4.14.5), its lines stay on the layer; the file has both layers. A wall on another layer keeps its
/// hatch with it.
#[test]
fn an_ek4_walls_hatches_go_on_its_t_layer() {
    use kentos_contracts::{ComponentHatch, WallComponent, WallDetail, WallEntity, WallFields};
    let o = tm(0.0, 0.0);
    let wall = |layer: &str| {
        Entity::Wall(WallEntity {
            base: base(layer),
            wall: Box::new(WallFields {
                pts: vec![o, v(o.x + 6.0, o.y)],
                bulges: None,
                closed: false,
                width: 0.25,
                justify: Default::default(),
                offset: 0.0,
                style: None,
                components: vec![WallComponent {
                    name: "Tuğla".into(),
                    material: None,
                    material_id: None,
                    thickness: None,
                    edge: None,
                    hatch: Some(ComponentHatch {
                        pattern: "ANSI31".into(),
                        scale: 1.0,
                        angle: 0.0,
                        color: None,
                    }),
                    detail: WallDetail::Standard,
                    priority: Some(1),
                    wrap: false,
                }],
                caps: Default::default(),
                fill: Some("#5A5A5A".into()),
                height: None,
                arch: Default::default(),
                joins: Default::default(),
                cleanup: true,
                curtain: None,
            }),
        })
    };
    let mut i = input(vec![wall("mm-duva-tugla")]);
    i.layers.push(layer(
        "mm-duva-tugla",
        "MM-DUVA-TUGLA",
        &[],
        "ink",
        LineType::Continuous,
        0.5,
    ));
    i.wall_detail = Some(WallDetail::Standard);
    i.annotations.metadata = false;
    let (text, _) = write(&i);
    assert!(
        text.contains("\nMM-DUVA-TUGLA-T\n") || text.contains("\r\nMM-DUVA-TUGLA-T\r\n"),
        "the hatch layer in the table"
    );
    let r = read(&text);
    let hatch_layers: Vec<&str> = r
        .entities
        .iter()
        .filter(|e| matches!(e, Entity::Hatch(_)))
        .map(|e| e.base().layer_id.as_str())
        .collect();
    assert_eq!(hatch_layers, ["MM-DUVA-TUGLA-T"]);
    assert!(
        r.entities
            .iter()
            .filter(|e| !matches!(e, Entity::Hatch(_)))
            .all(|e| e.base().layer_id == "MM-DUVA-TUGLA")
    );
    // A wall on another layer keeps its hatch with it.
    let mut i = input(vec![wall("yapi")]);
    i.wall_detail = Some(WallDetail::Standard);
    i.annotations.metadata = false;
    let (text, _) = write(&i);
    assert!(!text.contains("-T\n"));
    let r = read(&text);
    let yapi = layer_name("yapi");
    assert!(
        r.entities
            .iter()
            .filter(|e| matches!(e, Entity::Hatch(_)))
            .all(|e| e.base().layer_id == yapi)
    );
}

/// A text in KentOS's own face goes out in Standard, which other programs draw as Arial (arial.ttf): its 41 is the
/// factor that makes Arial's line as wide as KentOS draws it (docs/adr/8046 §2). The factors here are measured on the
/// faces' files by the independent reference (scripts/fixtures/dxf_write_reference.py: Barlow's advances over Arimo's,
/// Arial's metric twin): a bold line against Arial's regular, Standard's only file (bold is not kept, its width is); a
/// table's heading row is bold as KentOS draws it; a text with a typeface of its own is not fitted; KentOS reads its
/// own width factors back.
#[test]
fn a_text_in_kentos_s_own_face_is_as_wide_in_arial_as_kentos_draws_it() {
    let text = |words: &str,
                bold: bool,
                width_factor: Option<f64>,
                font: Option<kentos_contracts::DrawingFont>| {
        Entity::Text(TextEntity {
            annotative: None,
            base: base("yazi"),
            p: tm(5.0, 5.0),
            text: words.into(),
            height: 2.5,
            rotation: 0.0,
            align: None,
            width_factor,
            mask: false,
            label_of: None,
            label_scale: None,
            paragraph: Default::default(),
            face: kentos_contracts::TextFace {
                bold,
                font,
                ..Default::default()
            }
            .into(),
            path: None,
            z: None,
        })
    };
    let table: Entity = serde_json::from_value(serde_json::json!({
        "kind": "table", "id": 9, "layerId": "yazi", "attrs": {}, "p": {"x": Y0, "y": X0}, "rotation": 0,
        "height": 2.5, "rows": [5, 5], "columns": [30, 30], "header": true,
        "cells": [["Genişlik (m)", "Yükseklik (m)"], ["1.20", "2.10"]]
    }))
    .expect("a table");
    let entities = vec![
        text("yatak odası 1", false, None, None),
        text("yatak odası 1", true, None, None),
        text("yatak odası 1", false, Some(1.2), None),
        text(
            "yatak odası 1",
            false,
            None,
            Some(kentos_contracts::DrawingFont::Arimo),
        ),
        table,
    ];
    let (out, _) = write(&input(entities));
    let p = pairs(&out);
    let factor = |words: &str| {
        entities_of(&p, "TEXT")
            .iter()
            .filter(|e| group(e, 1) == Some(words))
            .map(|e| group(e, 41))
            .collect::<Vec<_>>()
    };
    // Arial is 8.6 % wider than Barlow on this line: 0.921; bold Barlow over regular Arial 0.931; 1.2 × 0.921.
    assert_eq!(
        factor("yatak odası 1"),
        [Some("0.921"), Some("0.931"), Some("1.1052"), None]
    );
    assert_eq!(
        factor("Genişlik (m)"),
        [Some("0.961")],
        "a heading cell, bold"
    );
    assert_eq!(factor("1.20"), [Some("0.892")], "a body cell");
    let back: Vec<Option<f64>> = read(&out)
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Text(t) => Some(t.width_factor),
            _ => None,
        })
        .collect();
    assert_eq!(
        back,
        [None, None, Some(1.2), None],
        "KentOS's own width factors back"
    );
}

/// UR-022: KentOS's own architectural DXF reads back each
/// object whole: none comes as its block's lines with “KentOS verisi okunamadı”.
#[test]
fn kentos_architectural_objects_read_back_whole() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../fixtures/formats/v1/dxf-arch/mimari.dxf"
    ))
    .expect("the fixture");
    let r = dxf::read(
        &bytes,
        &DxfReadOptions {
            unit: Some(DrawingUnit::M),
            ..DxfReadOptions::default()
        },
    )
    .expect("reads");
    let broken: Vec<_> = r
        .report
        .notes
        .iter()
        .chain(&r.report.skipped)
        .filter(|n| n.reason.contains("okunamadı"))
        .collect();
    assert!(broken.is_empty(), "{broken:?}");
    assert!(
        r.entities.iter().any(|e| matches!(e, Entity::Stair(_))),
        "the stair whole"
    );
}

/// UR-085: a hatch written with the circle it follows keeps its tie and is not said to lose it; written without the
/// circle (left out of the selection) it is said, once.
#[test]
fn a_hatch_written_with_its_boundary_is_not_said_untied() {
    let circle_uid = "0b5e6c1a-2f4d-4c8e-9a71-3d2b8f6e4c01";
    let circle: Entity = serde_json::from_value(serde_json::json!({
        "kind": "circle", "id": 1, "layerId": "0", "attrs": {}, "c": {"x": 20.0, "y": 5.0}, "r": 2.0
    }))
    .expect("a circle");
    let ring: Vec<serde_json::Value> = (0..32)
        .map(|k| {
            let a = std::f64::consts::TAU * f64::from(k) / 32.0;
            serde_json::json!({"x": 20.0 + 2.0 * kentos_formats::math::cos(a), "y": 5.0 + 2.0 * kentos_formats::math::sin(a)})
        })
        .collect();
    let hatch: Entity = serde_json::from_value(serde_json::json!({
        "kind": "hatch", "id": 2, "layerId": "0", "attrs": {}, "ring": ring,
        "pattern": {"type": "lines", "angle": 45, "spacing": 1},
        "assoc": {"outer": circle_uid, "seed": {"x": 20.0, "y": 5.0}}
    }))
    .expect("a hatch");
    let mut with = input(vec![circle, hatch.clone()]);
    with.uids.insert(
        1,
        kentos_contracts::EntityId::parse(circle_uid).expect("a uid"),
    );
    with.uids.insert(
        2,
        kentos_contracts::EntityId::parse("0b5e6c1a-2f4d-4c8e-9a71-3d2b8f6e4c02").expect("a uid"),
    );
    let (text, report) = write(&with);
    assert!(
        report.notes.iter().all(|n| n.what != "Tarama"),
        "{:?}",
        report.notes
    );
    assert!(text.contains("AcDbHatch"));
    let mut without = input(vec![hatch]);
    without.uids.insert(
        2,
        kentos_contracts::EntityId::parse("0b5e6c1a-2f4d-4c8e-9a71-3d2b8f6e4c02").expect("a uid"),
    );
    let (_, report) = write(&without);
    let said: Vec<&str> = report
        .notes
        .iter()
        .filter(|n| n.what == "Tarama")
        .map(|n| n.reason.as_str())
        .collect();
    assert_eq!(
        said,
        [
            "sınır nesneleri dosyaya yazılmadığından ilişkili tarama ilişkisiz yazıldı; DXF'te sınırını izlemez"
        ]
    );
}

/// UR-092: a tied hatch whose island was added over its seed: the file's seed is moved into the hatched ring, so the
/// hatch read back keeps its tie to both circles.
#[test]
fn an_island_over_the_seed_does_not_lose_the_tie() {
    let (outer, island) = (
        "0b5e6c1a-2f4d-4c8e-9a71-3d2b8f6e4c11",
        "0b5e6c1a-2f4d-4c8e-9a71-3d2b8f6e4c12",
    );
    let circle = |id: u32, r: f64| -> Entity {
        serde_json::from_value(serde_json::json!({
            "kind": "circle", "id": id, "layerId": "0", "attrs": {}, "c": {"x": 20.0, "y": 5.0}, "r": r
        }))
        .expect("a circle")
    };
    let ring = |r: f64| -> Vec<serde_json::Value> {
        (0..64)
            .map(|k| {
                let a = std::f64::consts::TAU * f64::from(k) / 64.0;
                serde_json::json!({"x": 20.0 + r * kentos_formats::math::cos(a), "y": 5.0 + r * kentos_formats::math::sin(a)})
            })
            .collect()
    };
    let hatch: Entity = serde_json::from_value(serde_json::json!({
        "kind": "hatch", "id": 3, "layerId": "0", "attrs": {}, "ring": ring(2.0), "holes": [ring(0.5)],
        "pattern": {"type": "lines", "angle": 45, "spacing": 0.25},
        "assoc": {"outer": outer, "islands": [island], "seed": {"x": 19.9943, "y": 4.9791}}
    }))
    .expect("a hatch");
    let mut i = input(vec![circle(1, 2.0), circle(2, 0.5), hatch]);
    for (id, uid) in [
        (1, outer),
        (2, island),
        (3, "0b5e6c1a-2f4d-4c8e-9a71-3d2b8f6e4c13"),
    ] {
        i.uids
            .insert(id, kentos_contracts::EntityId::parse(uid).expect("a uid"));
    }
    let (text, _) = write(&i);
    let r = read(&text);
    let tied = r
        .entities
        .iter()
        .any(|e| matches!(e, Entity::Hatch(h) if h.assoc.is_some()));
    assert!(tied, "{:?}", r.report);
}

/// A placed symbol's own size and turn (docs/adr/9377) goes out in KentOS's data with its point and comes back; on a
/// point without its own symbol a reader drops it.
#[test]
fn a_placed_symbol_s_size_and_turn_come_back() {
    let placed = |symbol: Option<&str>, place| {
        Entity::Point(PointEntity {
            base: with("kot", |b| {
                b.symbol = symbol.map(str::to_owned);
                b.look.symbol_place = place;
            }),
            p: tm(10.0, 20.0),
            z: None,
            parts: None,
        })
    };
    let tree = kentos_contracts::SymbolPlace {
        size: 3.0,
        unit: kentos_contracts::SymbolSizeUnit::Paper,
        angle: 30.0,
    };
    let pole = kentos_contracts::SymbolPlace {
        size: 2.5,
        unit: kentos_contracts::SymbolSizeUnit::World,
        angle: 0.0,
    };
    let sent = vec![
        placed(Some("genel.nokta.doga.agac"), Some(tree)),
        placed(Some("genel.nokta.altyapi.elektrik-diregi"), Some(pole)),
    ];
    let (text, _) = write(&input(sent));
    assert!(text.contains("symbolplace"));
    let back = read(&text);
    let places: Vec<_> = back
        .entities
        .iter()
        .map(|e| (e.base().symbol.clone(), e.base().look.symbol_place))
        .collect();
    assert_eq!(
        places,
        [
            (Some("genel.nokta.doga.agac".into()), Some(tree)),
            (
                Some("genel.nokta.altyapi.elektrik-diregi".into()),
                Some(pole)
            ),
        ]
    );
}

/// A hatch's background (docs/adr/9382) goes out as AutoCAD's own `HATCHBACKGROUNDCOLOR` (registered in APPID, its 1071
/// 0xC2RRGGBB) and comes back; a file without one registers no such application; another program's background by a
/// palette index comes back as that index's colour.
#[test]
fn a_hatch_s_background_goes_out_as_autocad_keeps_it_and_comes_back() {
    let hatch = |background: Option<&str>| {
        Entity::Hatch(HatchEntity {
            base: with("0", |b| b.look.background = background.map(str::to_owned)),
            ring: vec![tm(0.0, 0.0), tm(10.0, 0.0), tm(10.0, 10.0), tm(0.0, 10.0)],
            holes: None,
            pattern: Box::new(kentos_contracts::HatchPattern {
                kind: kentos_contracts::HatchPatternType::Lines,
                angle: 45.0,
                spacing: 1.0,
                name: None,
                scale: None,
                lines: None,
                gradient: None,
                origin: None,
                tile: None,
            }),
            assoc: None,
            boundary: None,
            annotative: None,
            z: None,
        })
    };
    let (text, _) = write(&input(vec![hatch(Some("#A8D08D")), hatch(None)]));
    assert!(
        text.contains("\nHATCHBACKGROUNDCOLOR\r\n"),
        "registered and written"
    );
    let value = (0xC2A8_D08Du32 as i32).to_string();
    assert!(text.contains(&format!("1071\r\n{value}\r\n")), "{value}");
    let back = read(&text);
    let backgrounds: Vec<_> = back
        .entities
        .iter()
        .map(|e| e.base().look.background.clone())
        .collect();
    assert_eq!(backgrounds, [Some("#A8D08D".to_owned()), None]);
    let (plain, _) = write(&input(vec![hatch(None)]));
    assert!(!plain.contains("HATCHBACKGROUNDCOLOR"));
    // Yellow by its palette index, as Autodesk's own example writes it.
    let yellow = read(&text.replace(&value, "-1023410174"));
    assert_eq!(
        yellow.entities[0].base().look.background.as_deref(),
        Some("#FFFF00")
    );
}

/// Every mode of a block's attributes comes back from the file (docs/adr/9510): invisible, constant, verified, preset,
/// movable, and a multiline one with its lines and box; an insert's moved attribute stands where it was moved to.
#[test]
fn an_attribute_s_modes_lines_and_places_come_back() {
    let mut input = blocks_input();
    let direk = input
        .blocks
        .iter_mut()
        .find(|b| b.name == "Direk")
        .expect("Direk");
    let id = direk.id;
    let first = direk.attributes[0].clone();
    let with = |tag: &str, set: &dyn Fn(&mut kentos_contracts::AttributeOptions)| {
        let mut a = first.clone();
        a.tag = tag.to_owned();
        a.value = Some("bir".to_owned());
        set(&mut a.options);
        a
    };
    direk.attributes = vec![
        with("GIZLI", &|o| o.invisible = true),
        with("SABIT", &|o| o.constant = true),
        with("SOR", &|o| o.verify = true),
        with("HAZIR", &|o| o.preset = true),
        with("GEZER", &|o| o.movable = true),
        with("NOT", &|o| {
            o.multiline = true;
            o.box_width = Some(4.0);
        }),
    ];
    direk.attributes[5].value = Some("bir\niki".to_owned());
    let modes: Vec<_> = direk.attributes.iter().map(|a| a.options.clone()).collect();
    let moved = v(first.p.x + 3.0, first.p.y - 2.0);
    let insert = input
        .entities
        .iter_mut()
        .find_map(|e| match e {
            Entity::Insert(i) if i.block == id => Some(i),
            _ => None,
        })
        .expect("an insert of it");
    insert.base.attrs = [
        ("GEZER".to_owned(), "burada".to_owned()),
        ("NOT".to_owned(), "üç\ndört".to_owned()),
        ("GIZLI".to_owned(), "saklı".to_owned()),
    ]
    .into();
    insert.attribute_places = [("GEZER".to_owned(), moved)].into();
    let (bytes, report, _) = dxf::write_saved(&input, None, true);
    assert!(
        !report
            .notes
            .iter()
            .any(|n| n.what == "Öznitelik" && n.reason.contains("satır sonları")),
        "{:?}",
        report.notes
    );
    let r = read(&String::from_utf8(bytes).expect("UTF-8"));
    let back = r.blocks.iter().find(|b| b.name == "Direk").expect("Direk");
    let got: Vec<_> = back.attributes.iter().map(|a| a.options.clone()).collect();
    assert_eq!(got, modes);
    assert_eq!(back.attributes[5].value.as_deref(), Some("bir\niki"));
    let i = r
        .entities
        .iter()
        .find_map(|e| match e {
            Entity::Insert(i) if i.block == back.id => Some(i),
            _ => None,
        })
        .expect("the insert");
    let value = |tag: &str| i.base.attrs.get(tag).map(String::as_str);
    assert_eq!(
        (value("GEZER"), value("NOT"), value("GIZLI"), value("SABIT")),
        (Some("burada"), Some("üç\ndört"), Some("saklı"), None)
    );
    assert_eq!(i.attribute_places.len(), 1, "{:?}", i.attribute_places);
    let at = i.attribute_places["GEZER"];
    assert!(
        (at.x - moved.x).abs() < 1e-6 && (at.y - moved.y).abs() < 1e-6,
        "{at:?} for {moved:?}"
    );
}

#[test]
fn which_attributes_show_goes_out_and_back_as_the_header_s_variable() {
    use kentos_contracts::AttributeDisplay;
    for (display, mode) in [
        (None, 1),
        (Some(AttributeDisplay::On), 2),
        (Some(AttributeDisplay::Off), 0),
    ] {
        let mut input = input(Vec::new());
        input.attribute_display = display;
        let (text, _) = write(&input);
        let at = text.find("$ATTMODE").expect("the variable");
        let number: Vec<&str> = text[at..].lines().skip(1).take(2).map(str::trim).collect();
        assert_eq!(number, ["70", mode.to_string().as_str()]);
        assert_eq!(read(&text).attribute_display, display);
    }
}

#[test]
fn an_insert_s_own_attribute_looks_go_out_as_its_attribs_and_come_back() {
    use kentos_contracts::{AttributeLook, AttributeText, TextAlign};
    let mut input = blocks_input();
    let direk = input
        .blocks
        .iter_mut()
        .find(|b| b.name == "Direk")
        .expect("Direk");
    let id = direk.id;
    let first = direk.attributes[0].clone();
    let named = |tag: &str| {
        let mut a = first.clone();
        a.tag = tag.to_owned();
        a.value = Some("bir".to_owned());
        a
    };
    direk.attributes = vec![named("YAZI"), named("RENK"), named("TANIM")];
    let own = AttributeText {
        height: first.height * 1.5,
        rotation: 45.0,
        align: Some(TextAlign::MiddleCenter),
        width_factor: Some(0.8),
    };
    let Entity::Insert(mut placed) = insert("yol", 0, v(100.0, 200.0), 2.0, 30.0, false) else {
        panic!("an insert")
    };
    placed.block = id;
    placed.attribute_looks = [
        (
            "YAZI".to_owned(),
            AttributeLook {
                text: Some(own.clone()),
                ..Default::default()
            },
        ),
        (
            "RENK".to_owned(),
            AttributeLook {
                text: None,
                color: Some("#FF0000".to_owned()),
                line_weight: Some(0.5),
            },
        ),
    ]
    .into();
    input.entities = vec![Entity::Insert(placed)];
    let r = read(&write(&input).0);
    let Some(Entity::Insert(i)) = r.entities.first() else {
        panic!("{:?}", r.entities)
    };
    let tags: Vec<&str> = i.attribute_looks.keys().map(String::as_str).collect();
    assert_eq!(tags, ["RENK", "YAZI"], "the third is the definition's");
    let colour = &i.attribute_looks["RENK"];
    assert_eq!(
        (&colour.text, colour.color.as_deref(), colour.line_weight),
        (&None, Some("#FF0000"), Some(0.5))
    );
    let text = &i.attribute_looks["YAZI"];
    assert_eq!((&text.color, text.line_weight), (&None, None));
    let back = text.text.as_ref().expect("its text options");
    assert!((back.height - own.height).abs() < 1e-9, "{back:?}");
    assert!((back.rotation - own.rotation).abs() < 1e-9, "{back:?}");
    assert_eq!(
        (back.align, back.width_factor),
        (own.align, own.width_factor)
    );
}
