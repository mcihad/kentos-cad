//! ui_panel.rs's `tests` (kept beside it so the file stays under the size limit).

use serde_json::json;

use super::*;

fn panel() -> Value {
    json!({
        "format": "kentos.ui.panel", "schemaVersion": 1, "title": "Yapı ara",
        "body": [
            { "type": "text", "text": "Numarası yazılan yapıları listeler." },
            { "type": "textField", "id": "sorgu", "label": "Yapı no", "placeholder": "Y-01" },
            { "type": "numberField", "id": "en-az", "label": "En az alan", "min": 0, "unit": "m²" },
            { "type": "select", "id": "durum", "label": "Durum", "value": "hepsi",
              "options": [{ "value": "hepsi", "label": "Hepsi" }, { "value": "numarasiz", "label": "Numarasız" }] },
            { "type": "checkbox", "id": "secili", "label": "Yalnız seçililer" },
            { "type": "layerPicker", "id": "katman", "label": "Katman", "geometry": "area" },
            { "type": "button", "id": "ara", "label": "Ara", "command": "yapi-ara", "table": "sonuc", "primary": true },
            { "type": "table", "id": "sonuc", "label": "Sonuçlar" },
            { "type": "fieldPicker", "id": "alan", "label": "Alan", "layer": "katman", "kinds": ["integer", "decimal"],
              "onChange": "yapi-ara" },
            { "type": "featurePicker", "id": "nesneler", "label": "Nesneler", "layer": "katman", "geometry": "area" },
            { "type": "tree", "id": "agac", "label": "Adalara göre", "group": ["ada"] },
            { "type": "card", "id": "kartlar", "label": "Yapılar", "title": "no", "tag": "durum" },
            { "type": "dateField", "id": "tarih", "label": "Ruhsat tarihi", "min": "2020-01-01",
              "onChange": "yapi-ara" },
            { "type": "multiSelect", "id": "katlar", "label": "Katlar", "value": ["1"],
              "options": [{ "value": "1", "label": "Bir" }, { "value": "2", "label": "İki" }] },
            { "type": "timeField", "id": "saat", "label": "Saat", "value": "09:00", "min": "08:00", "max": "17:30",
              "onChange": "yapi-ara" },
            { "type": "dateTimeField", "id": "gecerli", "label": "Geçerlilik sonu",
              "min": "2026-01-01T00:00" },
            { "type": "chart", "id": "grafik", "label": "Adalara göre", "kind": "bar", "of": "agac",
              "category": "ada" }
        ]
    })
}

/// What fills a panel for the drawing in front (docs/adr/8057 §133) is one of the extension's commands, said where it is
/// written when it is not; a panel without it reads as before.
#[test]
fn a_panels_on_document_is_one_of_its_commands() {
    let panel = |on: Value| {
        json!({ "format": FORMAT, "schemaVersion": VERSION, "title": "Denetim", "onDocument": on,
            "body": [{ "type": "textField", "id": "ad", "label": "Ad" }] })
    };
    let good = panel(json!("doldur"));
    assert!(check("ui/d.panel.json", &good, &["doldur"]).is_empty());
    let read_back = read(&good).expect("a panel");
    assert_eq!(read_back.on_document.as_deref(), Some("doldur"));
    let written = serde_json::to_value(&read_back).expect("written");
    assert_eq!(written["onDocument"], "doldur");
    for wrong in [json!("yok"), json!(true)] {
        let said = check("ui/d.panel.json", &panel(wrong), &["doldur"]);
        let at: Vec<_> = said.iter().filter_map(|p| p.at.as_deref()).collect();
        assert_eq!(at, ["/onDocument"], "{said:?}");
    }
    let mut without = good.clone();
    without.as_object_mut().unwrap().remove("onDocument");
    assert_eq!(read(&without).expect("a panel").on_document, None);
}

/// A panel's outputs may stand under a sash (docs/adr/8057 §69): `split` true or false, said where it is written
/// otherwise.
#[test]
fn a_panels_split_is_true_or_false() {
    let panel = |split: Value| {
        json!({ "format": "kentos.ui.panel", "schemaVersion": 1, "title": "Ara", "split": split,
            "body": [{ "type": "table", "id": "t" }] })
    };
    assert!(check("p.json", &panel(json!(true)), &[]).is_empty());
    assert!(read(&panel(json!(true))).expect("a panel").split);
    assert!(
        !read(
            &json!({ "format": "kentos.ui.panel", "schemaVersion": 1, "title": "A", "body": [] })
        )
        .expect("a panel")
        .split
    );
    let said: Vec<String> = check("p.json", &panel(json!("evet")), &[])
        .into_iter()
        .filter_map(|p| p.at)
        .collect();
    assert_eq!(said, ["/split"]);
}

/// A shape picker draws a line, an area, a rectangle or a circle; another shape is said where it is written.
#[test]
fn a_shape_picker_says_what_is_drawn() {
    let value = json!({ "format": "kentos.ui.panel", "schemaVersion": 1, "title": "Alan",
        "body": [
            { "type": "shapePicker", "id": "alan", "label": "Alan", "shape": "polygon", "required": true },
            { "type": "shapePicker", "id": "yol", "label": "Yol", "shape": "spiral" }
        ] });
    let said: Vec<String> = check("p.json", &value, &[])
        .into_iter()
        .filter_map(|p| p.at)
        .collect();
    assert!(said.contains(&"/body/1/shape".to_owned()), "{said:?}");
    assert!(!said.iter().any(|at| at.starts_with("/body/0")), "{said:?}");
    assert_eq!(PickShape::Line.geojson_type(), "LineString");
    assert_eq!(PickShape::Circle.geojson_type(), "Polygon");
}

/// A divider needs no id; a number field's step is a positive number, said where it is written otherwise.
#[test]
fn a_divider_is_a_line_and_a_step_is_positive() {
    let value = json!({ "format": "kentos.ui.panel", "schemaVersion": 1, "title": "Adım",
        "body": [
            { "type": "divider" },
            { "type": "numberField", "id": "a", "label": "A", "step": 0.5, "min": 0, "max": 10 },
            { "type": "numberField", "id": "b", "label": "B", "step": 0 }
        ] });
    let said: Vec<String> = check("p.json", &value, &[])
        .into_iter()
        .filter_map(|p| p.at)
        .collect();
    assert_eq!(said, ["/body/2/step"], "{said:?}");
    let panel = read(&json!({ "format": "kentos.ui.panel", "schemaVersion": 1, "title": "Adım",
        "body": [{ "type": "divider" }, { "type": "numberField", "id": "a", "label": "A", "step": 5 }] }))
    .expect("a panel");
    assert!(matches!(panel.body[0], Component::Divider { id: None }));
    assert!(matches!(
        panel.body[1],
        Component::NumberField {
            step: Some(5.0),
            ..
        }
    ));
}

/// A point is two numbers: typed with a decimal point and a comma or a space between, or decimal commas with a
/// semicolon; given as JSON `[x, y]`; shown to the millimetre.
#[test]
fn a_point_is_typed_as_two_numbers() {
    assert_eq!(
        typed_point("500123.45, 4401234.5"),
        Some([500123.45, 4401234.5])
    );
    assert_eq!(typed_point(" 10 20 "), Some([10.0, 20.0]));
    assert_eq!(typed_point("10,5; 20,25"), Some([10.5, 20.25]));
    assert_eq!(typed_point("10.5,20"), Some([10.5, 20.0]));
    for wrong in ["", "10", "a, b", "1, 2, 3", "10,5 20,5"] {
        assert_eq!(typed_point(wrong), None, "{wrong:?}");
    }
    assert_eq!(point_value(&serde_json::json!([1.0, 2])), Some([1.0, 2.0]));
    assert_eq!(point_value(&serde_json::json!([1.0])), None);
    assert_eq!(point_words([500123.456_78, 2.0]), "500123.457, 2.000");
}

#[test]
fn a_panel_passes_and_reads_as_kentos_draws_it() {
    let value = panel();
    assert!(check("ui/ara.panel.json", &value, &["yapi-ara"]).is_empty());
    let read = read(&value).expect("read");
    assert_eq!(read.title, "Yapı ara");
    assert_eq!(read.body.len(), 17);
    assert_eq!(read.body.iter().filter(|c| c.is_input()).count(), 11);
    assert!(
        matches!(&read.body[16], Component::Chart { kind: Some(ChartKind::Bar), of: Some(o), category: Some(c),
                                                    aggregate: None, .. } if o == "agac" && c == "ada")
    );
    assert!(
        matches!(&read.body[14], Component::TimeField { value: Some(v), max: Some(m), .. }
        if v == "09:00" && m == "17:30")
    );
    assert_eq!(read.body[14].on_change(), Some("yapi-ara"));
    assert!(
        matches!(&read.body[15], Component::DateTimeField { min: Some(m), .. } if m == "2026-01-01T00:00")
    );
    assert!(matches!(&read.body[13], Component::MultiSelect { value, .. } if value == &["1"]));
    assert_eq!(read.body[12].on_change(), Some("yapi-ara"));
    assert!(
        matches!(&read.body[5], Component::LayerPicker { geometry: Some(g), .. } if g == "area")
    );
    assert!(
        matches!(&read.body[6], Component::Button { command, table: Some(t), .. }
        if command == "yapi-ara" && t == "sonuc")
    );
    assert!(
        matches!(&read.body[8], Component::FieldPicker { layer, kinds, .. }
        if layer == "katman" && kinds == &["integer", "decimal"])
    );
    assert!(
        matches!(&read.body[9], Component::FeaturePicker { layer: Some(l), multiple: true, .. } if l == "katman"),
        "it takes many objects unless it says otherwise"
    );
    assert_eq!(read.body[8].on_change(), Some("yapi-ara"));
    assert_eq!(read.body[9].on_change(), None);
    assert!(matches!(&read.body[10], Component::Tree { group, .. } if group == &["ada"]));
    assert!(
        matches!(&read.body[11], Component::Card { title: Some(t), tag: Some(g), .. }
        if t == "no" && g == "durum")
    );
    // A button's rows may go to a card; a card needs no title or tag.
    let mut to_card = panel();
    to_card["body"][6]["table"] = json!("kartlar");
    to_card["body"][11] = json!({ "type": "card", "id": "kartlar" });
    assert!(check("ui/ara.panel.json", &to_card, &["yapi-ara"]).is_empty());
    // And to figures: their columns named or the first two.
    let mut to_stats = panel();
    to_stats["body"][6]["table"] = json!("ozet");
    to_stats["body"][11] =
        json!({ "type": "stats", "id": "ozet", "label": "Özet", "unit": "birim" });
    assert!(check("ui/ara.panel.json", &to_stats, &["yapi-ara"]).is_empty());
    // A row pressed runs a command of the extension's (docs/adr/8057 §127).
    let mut pressed = panel();
    for at in [7, 10, 11] {
        pressed["body"][at]["onSelect"] = json!("yapi-ara");
    }
    assert!(check("ui/ara.panel.json", &pressed, &["yapi-ara"]).is_empty());
    let read = super::read(&pressed).expect("read");
    for at in [7, 10, 11] {
        assert_eq!(read.body[at].on_select(), Some("yapi-ara"));
    }
    assert_eq!(read.body[6].on_select(), None);
    pressed["body"][7]["onSelect"] = json!("baska");
    pressed["body"][16]["onSelect"] = json!("yapi-ara");
    let at: Vec<String> = check("ui/ara.panel.json", &pressed, &["yapi-ara"])
        .into_iter()
        .filter_map(|p| p.at)
        .collect();
    assert_eq!(at, ["/body/7/onSelect", "/body/16/onSelect"]);
    to_stats["body"][11]["value"] = json!(" ");
    assert_eq!(
        check("ui/ara.panel.json", &to_stats, &["yapi-ara"])[0]
            .at
            .as_deref(),
        Some("/body/11/value")
    );
}

/// ADR 8057 §25, the coverage report of the panel's components, names every type Kapı 1 knows: a new type is
/// written there with what it covers.
#[test]
fn every_component_type_is_in_the_coverage_report() {
    let adr = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../docs/adr/8057-phase-3-extension-packages.md"),
    )
    .expect("ADR 8057");
    let report = adr.split("\n## §25.").nth(1).expect("its §25");
    let report = report.split("\n## §").next().unwrap_or(report);
    for kind in component_types() {
        assert!(keys_of(kind).is_some(), "{kind}");
        assert!(
            report.contains(&format!("`{kind}`")),
            "ADR 8057 §25 does not name `{kind}`: add it to the coverage report"
        );
    }
}

#[test]
fn a_components_rules_are_checked_where_they_are_written() {
    // docs/adr/8057 §33: every component may be shown by a rule, an input that can be asked for asked by one, a
    // button or a typed field usable by one; a rule compiles against the panel's inputs; read, the definition
    // carries them in the body's order.
    let mut p = panel();
    p["body"][0]["visibleWhen"] = json!("secili");
    p["body"][1]["requiredWhen"] = json!("durum = 'hepsi'");
    p["body"][6]["enabledWhen"] = json!("[en-az] > 0 or sorgu <> ''");
    assert!(
        check("ui/ara.panel.json", &p, &["yapi-ara"]).is_empty(),
        "{:?}",
        check("ui/ara.panel.json", &p, &["yapi-ara"])
    );
    let read = read(&p).expect("read");
    assert_eq!(read.rules.len(), read.body.len());
    assert_eq!(read.rules[0].visible_when.as_deref(), Some("secili"));
    assert_eq!(
        read.rules[6].enabled_when.as_deref(),
        Some("[en-az] > 0 or sorgu <> ''")
    );
    assert!(read.rules[2].is_empty());
    // A rule a component does not take, one that names no input, one that is not text.
    p["body"][7]["requiredWhen"] = json!("secili");
    p["body"][3]["enabledWhen"] = json!("secili");
    p["body"][5]["visibleWhen"] = json!("mahalle = 'Merkez'");
    p["body"][4]["visibleWhen"] = json!(true);
    let said: Vec<(String, String)> = check("ui/ara.panel.json", &p, &["yapi-ara"])
        .into_iter()
        .map(|pr| (pr.at.unwrap_or_default(), pr.message))
        .collect();
    let at: Vec<&str> = said.iter().map(|(a, _)| a.as_str()).collect();
    assert_eq!(
        at,
        [
            "/body/3/enabledWhen",
            "/body/4/visibleWhen",
            "/body/5/visibleWhen",
            "/body/7/requiredWhen"
        ],
        "{said:#?}"
    );
    assert!(
        said[0].1.contains("bilinmeyen bir alan") && said[0].1.contains("visibleWhen"),
        "{}",
        said[0].1
    );
    assert!(
        said[2]
            .1
            .starts_with("“mahalle” paneldeki bir girdinin kimliği değil"),
        "{}",
        said[2].1
    );
}

#[test]
fn each_mistake_is_said_where_it_is() {
    let mut p = panel();
    p["body"][1]["id"] = json!("Sorgu");
    p["body"][2]["max"] = json!(-1);
    p["body"][3]["value"] = json!("yok");
    p["body"][5]["geometry"] = json!("polygon");
    p["body"][6]["command"] = json!("ara");
    p["body"][6]["table"] = json!("liste");
    p["body"][8]["layer"] = json!("sonuc");
    p["body"][8]["kinds"] = json!(["sayi"]);
    p["body"][9]["multiple"] = json!("evet");
    p["body"][9]["onChange"] = json!("say");
    p["body"][10]["group"] = json!(["ada", "ada"]);
    p["body"][11]["tag"] = json!("no");
    p["body"][12]["max"] = json!("2019-02-30");
    p["body"][13]["value"] = json!(["1", "1"]);
    p["body"][14]["value"] = json!("25:00");
    p["body"][15]["max"] = json!("2025-12-31T23:59");
    p["body"][1]["required"] = json!("evet");
    p["body"][16]["kind"] = json!("radar");
    p["body"][16]["aggregate"] = json!("sum");
    p["body"][16]["of"] = json!("sorgu");
    p["body"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": "slider", "id": "x" }));
    p["body"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": "fieldPicker", "id": "y", "label": "Y" }));
    p["renk"] = json!("mavi");
    let at: Vec<String> = check("ui/ara.panel.json", &p, &["yapi-ara"])
        .into_iter()
        .filter_map(|p| p.at)
        .collect();
    assert_eq!(
        at,
        [
            "/renk",
            "/body/1/id",
            "/body/1/required",
            "/body/2/min",
            "/body/3/value",
            "/body/5/geometry",
            "/body/6/command",
            "/body/6/table",
            "/body/8/layer",
            "/body/8/kinds/0",
            "/body/9/onChange",
            "/body/9/multiple",
            "/body/10/group",
            "/body/11/tag",
            "/body/12/max",
            "/body/13/value",
            "/body/14/value",
            "/body/15/min",
            "/body/16/kind",
            "/body/16/aggregate",
            "/body/16/of",
            "/body/17/type",
            "/body/18"
        ]
    );
}
