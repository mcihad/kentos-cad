//! emit.rs's tests (kept beside it so the file stays under the size limit; plan/bakim.md BK-40).

use super::*;

fn base(layer: &str, label: Option<&str>) -> EntityBase {
    EntityBase {
        look: Default::default(),
        id: 0,
        layer_id: layer.into(),
        color: None,
        attrs: label
            .map(|l| BTreeMap::from([("Etiket".to_owned(), l.to_owned())]))
            .unwrap_or_default(),
        label: None,
        symbol: None,
        line_weight: None,
        label_pins: Vec::new(),
        attachments: Vec::new(),
    }
}

/// A 20 m square parcel at `x`, labelled.
fn parcel(layer: &str, x: f64, label: &str) -> Entity {
    let pts =
        [(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)].map(|(a, b)| Vec2 { x: x + a, y: b });
    Entity::Polygon(PathEntity {
        space_separator: None,
        ms: None,
        base: base(layer, Some(label)),
        pts: pts.to_vec(),
        bulges: None,
        holes: None,
        zs: None,
        parts: None,
        closed: true,
        widths: None,
    })
}

fn text(layer: &str, x: f64, y: f64, s: &str) -> Entity {
    Entity::Text(TextEntity {
        annotative: None,
        base: base(layer, None),
        p: Vec2 { x, y },
        text: s.into(),
        height: 2.5,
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
    })
}

/// Every legend mark a code stands for is a symbol of KentOS's system library, an area symbol of the uygulama
/// imar planı with a centroid mark (docs/adr/9218); a trade area's level is read by its mark.
#[test]
fn the_legend_marks_are_the_system_librarys_area_symbols() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../native/style/assets/system-library.kstil");
    let library: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("the library")).expect("json");
    let items = library["items"].as_array().expect("items");
    let mut found = 0;
    for n in 0..=200 {
        let code = format!("S{n}");
        let Some((id, read)) = legend_mark(&code) else {
            continue;
        };
        found += 1;
        let item = items
            .iter()
            .find(|i| i["id"] == id)
            .unwrap_or_else(|| panic!("{code}: {id} is not in the library"));
        let layers = item["symbol"]["layers"].as_array().expect("layers");
        assert_eq!(item["symbol"]["type"], "fill", "{code}");
        assert!(
            layers.iter().any(|l| l["type"] == "centroidMarker"),
            "{code}: {id} has a centroid mark"
        );
        if let Some((key, _)) = read {
            assert!(
                item.to_string().contains(&format!("[{key}]")),
                "{code}: its mark reads {key}"
            );
        }
    }
    assert_eq!(found, 47);
    // The overlays' area and line symbols, by their numbers in the writing program's library (docs/adr/9219).
    let kind = |id: &str| {
        items
            .iter()
            .find(|i| i["id"] == id)
            .map(|i| i["symbol"]["type"].as_str().unwrap_or("").to_owned())
    };
    let (mut areas, mut lines) = (0, 0);
    for n in 0..=255u8 {
        if let Some(id) = overlay_area(n) {
            areas += 1;
            assert_eq!(kind(id).as_deref(), Some("fill"), "{n}: {id}");
            assert!(
                legend_mark(&format!("S{n}")).is_none(),
                "{n}: an overlay's number is no plan area's mark"
            );
        }
        if let Some(id) = overlay_area_of_line(n) {
            areas += 1;
            assert_eq!(kind(id).as_deref(), Some("fill"), "{n}: {id}");
            assert!(
                overlay_line(n).is_none(),
                "{n}: a line type is an area's or a line's, not both"
            );
        }
        if let Some(id) = overlay_line(n) {
            lines += 1;
            assert_eq!(kind(id).as_deref(), Some("line"), "{n}: {id}");
        }
    }
    assert_eq!((areas, lines), (13, 11));
    assert_eq!(
        legend_mark("S6"),
        Some(("mpyy.uip.calisma.ticaret-alani", Some(("Kademe", "1"))))
    );
    assert_eq!(
        legend_mark("S75"),
        Some(("mpyy.uip.egitim.anaokulu-alani", None))
    );
    assert_eq!(
        legend_mark("S101"),
        None,
        "the writing program draws a park's mark empty"
    );
    assert_eq!(
        legend_mark("S180"),
        None,
        "a private institution's Ö mark has no row in the legend"
    );
}

#[test]
fn a_parcels_number_is_the_part_after_its_block() {
    assert_eq!(parcel_number("1588/10"), Some("10"));
    assert_eq!(parcel_number(" 103/TH4 "), Some("TH4"));
    assert_eq!(parcel_number("6587"), Some("6587"));
    assert_eq!(parcel_number("TESCİL HARİCİ"), None);
    assert_eq!(parcel_number("KORUNMA"), None);
    assert_eq!(parcel_number("A/5"), None, "a block is a number");
    assert_eq!(parcel_number("12/"), None);
    assert!(
        block_and_parcel("1588/10") && !block_and_parcel("6587") && !block_and_parcel("OA_2_1")
    );
}

/// Of twelve parcels, the eight a text of their layer numbers keep only it; the four others get their number at
/// their centroid, centred, 3 m high. A layer of a few labelled areas, or of words, gets none.
#[test]
fn only_the_parcels_no_text_numbers_get_their_label_written() {
    let mut all = Vec::new();
    for i in 0..12 {
        let x = f64::from(i) * 30.0;
        all.push(parcel("KADASTRO", x, &format!("101/{i}")));
        if i % 3 != 0 {
            // The number inside, as the writing program's own texts are; one of them the whole label.
            all.push(text(
                "KADASTRO",
                x + 8.0,
                9.0,
                &if i == 1 {
                    "101/1".to_owned()
                } else {
                    i.to_string()
                },
            ));
        }
    }
    // The number of another parcel inside this one does not number it; nor does a text of another layer.
    all.push(text("KADASTRO", 3.0 * 30.0 + 5.0, 5.0, "7"));
    all.push(text("YAZI", 6.0 * 30.0 + 5.0, 5.0, "6"));
    for i in 0..5 {
        all.push(parcel(
            "AZ",
            1000.0 + f64::from(i) * 30.0,
            &format!("5/{i}"),
        ));
    }
    for i in 0..12 {
        all.push(parcel("PLAN", 2000.0 + f64::from(i) * 30.0, "KONUT"));
        // A plan's areas numbered without a block: the writing program writes none of them.
        all.push(parcel(
            "PL_KONUT",
            3000.0 + f64::from(i) * 30.0,
            &(70 + i).to_string(),
        ));
    }
    // A parcel under another (its centroid in both): not written, whatever the label says.
    all.push(parcel("KADASTRO", 400.0, "101/40"));
    all.push(parcel("KADASTRO", 405.0, "101/41"));
    let (numbers, shown, shared) = parcel_numbers(&all);
    assert_eq!((shown, shared), (8, 2));
    let written: Vec<(&str, f64, f64)> = numbers
        .iter()
        .map(|e| match e {
            Entity::Text(t) => {
                assert_eq!(
                    (t.height, t.align, t.base.layer_id.as_str()),
                    (3.0, Some(TextAlign::MiddleCenter), "KADASTRO")
                );
                (t.text.as_str(), t.p.x, t.p.y)
            }
            _ => panic!("a text"),
        })
        .collect();
    assert_eq!(
        written,
        [
            ("0", 10.0, 10.0),
            ("3", 100.0, 10.0),
            ("6", 190.0, 10.0),
            ("9", 280.0, 10.0)
        ]
    );
}

#[test]
fn black_and_white_are_ink() {
    assert_eq!(app_color(0xFF00_0000), "ink");
    assert_eq!(app_color(0xFFFF_FFFF), "ink");
    assert_eq!(app_color(0xFF10_1410), "ink", "all but black");
    assert_eq!(app_color(0xFF00_0100), "ink");
    assert_eq!(app_color(0xFFF5_F5F5), "ink", "all but white");
    assert_eq!(app_color(0xFF40_4040), "#404040", "a grey stays");
    assert_eq!(app_color(0xFF00_00FF), "#0000FF");
}

#[test]
fn a_version_is_a_build_number() {
    let h = |v: &str| Header {
        version_name: v.into(),
        ..Header::default()
    };
    assert_eq!(version(&h("8.5.6.1095")), Some("8.5.6.1095"));
    assert_eq!(version(&h("5.2.0.1035N")), Some("5.2.0.1035N"));
    assert_eq!(version(&h("À÷PA,²A@TAB23")), None);
}

#[test]
fn a_symbol_turns_and_scales_about_its_anchor() {
    let p = Place::new(Vec2 { x: 100.0, y: 50.0 }, 0.5, 90.0);
    assert_eq!(p.apply((10.0, 0.0)), Vec2 { x: 100.0, y: 55.0 });
    assert_eq!(p.apply((0.0, 10.0)), Vec2 { x: 95.0, y: 50.0 });
}

/// The city plan NCZ lost a whole turn whose ends meet (plan/render.md RM-17); what still falls says why and where.
#[test]
fn a_full_turn_whose_ends_meet_is_a_circle_and_what_falls_says_where() {
    use crate::format::Sink;
    let mut em = Emitter::new(&NczReadOptions::default());
    let arc = |x: f64, y: f64, r: f64, a0: f64, a1: f64| format::Entity {
        radius: r,
        start_angle: a0,
        end_angle: a1,
        ..record(Kind::Arc, &[(x, y, 0.0)])
    };
    let circle = |x: f64, y: f64, r: f64| format::Entity {
        radius: r,
        ..record(Kind::Circle, &[(x, y, 0.0)])
    };
    let pi = std::f64::consts::PI;
    for e in [
        // A whole turn short of a hair, in radians: its ends meet.
        arc(100.0, 200.0, 5.0, -pi, pi - 1e-13),
        // Next to no sweep: no arc.
        arc(300.0, 400.0, 5.0, 1.0, 1.0 + 1e-13),
        // A radius of nothing; two that are no number.
        arc(500.0, 600.0, 0.0, 0.0, 1.0),
        circle(700.0, 800.0, f64::NAN),
        circle(701.0, 801.0, f64::NAN),
    ] {
        em.entity(&e);
    }
    assert!(
        matches!(em.out.as_slice(), [Entity::Circle(c)] if c.r == 5.0 && c.c == Vec2 { x: 100.0, y: 200.0 }),
        "{:?}",
        em.out
    );
    em.tally(&Header::default(), &[]);
    let report = std::mem::take(&mut em.report).import();
    let skipped: Vec<(&str, u32, &str)> = report
        .skipped
        .iter()
        .map(|i| (i.what.as_str(), i.count, i.reason.as_str()))
        .collect();
    for want in [
        ("Yay", 1, "açıklığı boş; ilki Y 300, X 400 yakınında"),
        (
            "Yay",
            1,
            "yarıçapı sıfır ya da eksi; ilki Y 500, X 600 yakınında",
        ),
        (
            "Daire",
            2,
            "yarıçapı sayı değil; ilki Y 700, X 800 yakınında",
        ),
    ] {
        assert!(skipped.contains(&want), "{want:?} in {skipped:?}");
    }
    assert!(report.notes.iter().any(|i| i.what == "Yay"
        && i.count == 1
        && i.reason == "tam tur ya da daha geniş olduğu için daire olarak alındı"));
}

/// A record of `kind` on one layer whose vertices the file gave (x easting, y northing, z).
fn record(kind: Kind, coords: &[(f64, f64, f64)]) -> format::Entity {
    format::Entity {
        kind,
        layer_name: "KOT".into(),
        coords: coords
            .iter()
            .map(|&(x, y, z)| format::Coord { x, y, z })
            .collect(),
        ..format::Entity::default()
    }
}

#[test]
fn heights_come_from_the_vertices_the_file_gave_and_from_nothing_else() {
    use crate::format::Sink;
    let mut em = Emitter::new(&NczReadOptions::default());
    let ring = |z: [f64; 4]| {
        [
            (0.0, 0.0, z[0]),
            (10.0, 0.0, z[1]),
            (10.0, 10.0, z[2]),
            (0.0, 10.0, z[3]),
            (0.0, 0.0, z[0]),
        ]
    };
    for e in [
        // 0-2: lines: both ends, a 2D one (Z 0 is no elevation), one end at 0 with the other above it
        record(Kind::Line, &[(1.0, 2.0, 105.5), (3.0, 4.0, 107.25)]),
        record(Kind::Line, &[(1.0, 2.0, 0.0), (3.0, 4.0, 0.0)]),
        record(Kind::Line, &[(1.0, 2.0, 0.0), (3.0, 4.0, 12.5)]),
        // 3-5: polylines: a 0 among the heights is a height; all 0; a Z that is not a number leaves its vertex without
        record(
            Kind::Polyline,
            &[(0.0, 0.0, 10.0), (10.0, 0.0, 0.0), (10.0, 10.0, 12.5)],
        ),
        record(Kind::Polyline, &[(0.0, 0.0, 0.0), (10.0, 0.0, 0.0)]),
        record(
            Kind::Polyline,
            &[(0.0, 0.0, 10.0), (10.0, 0.0, f64::NAN), (10.0, 10.0, -2.5)],
        ),
        // 6-7: areas drawn point by point: the closing vertex goes with its height; all 0
        record(Kind::Polygon, &ring([1.0, 2.0, 3.0, 4.0])),
        record(Kind::Polygon, &ring([0.0; 4])),
        // 8-10: corners the reader made up (a sheet's, a rectangle's) or knows one of (a triangle's) have no height to give
        record(Kind::MapSheet, &ring([5.0, 5.0, 5.0, 5.0])),
        record(
            Kind::Triangle,
            &[(0.0, 0.0, 5.0), (10.0, 0.0, 0.0), (0.0, 10.0, 0.0)],
        ),
        record(Kind::SmartObject, &ring([7.0, 7.0, 7.0, 7.0])),
    ] {
        assert!(em.entity(&e));
    }
    let report = std::mem::take(&mut em.report).import();
    assert!(report.skipped.is_empty());
    let out = &em.out;
    let Entity::Line(l) = &out[0] else {
        panic!("{:?}", out[0])
    };
    assert_eq!((l.za, l.zb), (Some(105.5), Some(107.25)));
    for i in [1, 2] {
        let Entity::Line(l) = &out[i] else {
            panic!("{:?}", out[i])
        };
        assert_eq!(
            (l.za, l.zb),
            if i == 1 {
                (None, None)
            } else {
                (Some(0.0), Some(12.5))
            }
        );
    }
    let zs = |i: usize| match &out[i] {
        Entity::Polyline(p) | Entity::Polygon(p) => p.zs.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(zs(3), Some(vec![Some(10.0), Some(0.0), Some(12.5)]));
    assert_eq!(zs(4), None);
    assert_eq!(zs(5), Some(vec![Some(10.0), None, Some(-2.5)]));
    assert!(matches!(out[6], Entity::Polygon(_)));
    assert_eq!(
        zs(6),
        Some(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)])
    );
    assert_eq!(zs(7), None);
    assert_eq!((zs(8), zs(9), zs(10)), (None, None, None));
    // The heights are counted where every import says it: as a fact of the file.
    let mut result = ImportResult {
        layouts: Vec::new(),
        source_handles: Vec::new(),
        line_type_scale: None,
        line_types: Vec::new(),
        entities: out.clone(),
        layers: Vec::new(),
        report,
        bounds: None,
        declared_crs: None,
        view: None,
        blocks: Vec::new(),
        text_styles: Vec::new(),
        dimension_styles: Vec::new(),
        table_styles: Vec::new(),
        unit: None,
    };
    kentos_formats::import::summarise(&mut result);
    assert!(
        result
            .report
            .source
            .iter()
            .any(|f| (f.label.as_str(), f.value.as_str()) == ("Kotlu nesne", "5")),
        "{:?}",
        result.report.source
    );
}

#[test]
fn a_note_wraps_at_its_width() {
    let lines = wrapped("bir iki üç dört beş", 3.0, 1.0, Font::DEFAULT);
    assert!(lines.len() > 1);
    assert_eq!(lines.join(" "), "bir iki üç dört beş");
    assert_eq!(wrapped("a\n\nb", 100.0, 1.0, Font::DEFAULT), ["a", "", "b"]);
}
