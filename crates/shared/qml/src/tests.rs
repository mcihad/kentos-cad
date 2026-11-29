//! The crate's `tests` (kept in their own file; plan/bakim.md BK-40).

use super::*;

fn none(_: &str) -> Option<Value> {
    None
}

fn area() -> Kinds {
    Kinds {
        point: false,
        line: false,
        area: true,
    }
}

#[test]
fn a_categorized_look_goes_out_and_comes_back() {
    let r = json!({ "type": "categorized", "expr": "[kullanim]", "categories": [
        { "value": "Konut", "label": "Konut", "symbols": { "fill": { "type": "fill", "opacity": 0.5, "layers": [
            { "id": "f", "type": "simpleFill", "color": "#e31a1c" },
            { "id": "o", "type": "simpleLine", "color": "#232323", "width": 0.5, "unit": "mm", "cap": "butt", "join": "miter" },
        ] } } },
    ], "other": { "fill": { "type": "fill", "layers": [{ "id": "f", "type": "simpleFill", "color": "#33a02c80" }] } } });
    let w = write(&r, &[], area(), &none);
    assert_eq!(w.rules, 2, "{:?}", w.lost);
    assert!(w.lost.is_empty(), "{:?}", w.lost);
    let back = read(&w.xml).expect("reads");
    assert_eq!(back.renderer["type"], "categorized");
    assert_eq!(back.renderer["expr"], "[kullanim]");
    let fill = &back.renderer["categories"][0]["symbols"]["fill"];
    assert_eq!(fill["opacity"], 0.5);
    assert_eq!(fill["layers"][0]["color"], "#e31a1c");
    assert_eq!(fill["layers"][1]["width"], 0.5);
    assert_eq!(fill["layers"][1]["cap"], "butt");
    assert_eq!(
        back.renderer["other"]["fill"]["layers"][0]["color"],
        "#33a02c80"
    );
}

#[test]
fn rule_filters_turn_between_the_two_languages() {
    let f = parse_filter("[kat] > 3 ve [ad] gibi 'A%' veya [tur] boş değil").expect("parses");
    let q = qgis_text(&f);
    assert_eq!(
        q,
        "(\"kat\" > 3 AND \"ad\" LIKE 'A%') OR \"tur\" IS NOT NULL"
    );
    let back = parse_qgis(&q).expect("reads");
    assert_eq!(back, f);
    let list = parse_qgis("\"k\" IN (1, 'b')").expect("in");
    assert_eq!(filter_text(&list), "[k] = 1 veya [k] = 'b'");
    assert!(parse_qgis("upper(\"k\") = 'A'").is_none());
}

#[test]
fn a_marker_turns_the_other_way_and_keeps_its_unit() {
    let r = json!({ "type": "single", "symbols": { "marker": { "type": "marker", "layers": [
        { "id": "p", "type": "shape", "shape": "x", "size": 6, "unit": "px", "fill": null, "stroke": "#000000", "strokeWidth": 1, "rotation": 30 },
    ] } } });
    let k = Kinds {
        point: true,
        line: false,
        area: false,
    };
    let w = write(&r, &[], k, &none);
    assert!(w.xml.contains("value=\"cross2\""));
    assert!(
        w.xml
            .contains("name=\"angle\" type=\"QString\" value=\"-30\"")
    );
    let back = read(&w.xml).expect("reads");
    let m = &back.renderer["symbols"]["marker"]["layers"][0];
    assert_eq!(m["shape"], "x");
    assert_eq!(m["unit"], "px");
    assert_eq!(m["rotation"], 30.0);
    assert_eq!(m["fill"], Value::Null);
}

#[test]
fn what_a_qml_cannot_say_is_named() {
    let r = json!({ "type": "single", "symbols": { "fill": { "type": "fill", "layers": [
        { "id": "h", "type": "imageFill", "asset": "doku", "tileSize": 4, "angle": 45 },
        { "id": "f", "type": "simpleFill", "color": "#ffffff" },
    ] } } });
    let w = write(&r, &[], Kinds::ALL, &none);
    assert_eq!(w.rules, 1);
    assert!(
        w.lost.iter().any(|l| l.contains("resim dolgusu")),
        "{:?}",
        w.lost
    );
}

#[test]
fn a_hatch_a_marker_line_and_data_defined_values_go_out_and_come_back() {
    let r = json!({ "type": "single", "symbols": { "fill": { "type": "fill", "layers": [
        { "id": "h", "type": "hatchFill", "angle": 30, "spacing": 2.5, "width": 0.2, "color": "#336699", "unit": "mm" },
        { "id": "o", "type": "simpleLine", "color": "#000000", "width": { "expr": "[Kat] / 10", "fallback": 0.3 }, "unit": "mm" },
        { "id": "m", "type": "markerLine", "placement": "interval", "interval": 4, "offsetAlong": 1, "unit": "mm",
          "marker": { "type": "marker", "layers": [{ "id": "p", "type": "shape", "shape": "triangle", "size": { "expr": "[Kat] * 2 + 1", "fallback": 2 },
            "rotation": { "expr": "[yön]", "fallback": 0 }, "unit": "mm", "fill": "#ff0000" }] } },
    ] } } });
    let w = write(&r, &[], area(), &none);
    assert!(w.lost.is_empty(), "{:?}", w.lost);
    assert!(w.xml.contains("class=\"LinePatternFill\""), "{}", w.xml);
    assert!(
        w.xml.contains("value=\"&quot;Kat&quot; / 10\""),
        "{}",
        w.xml
    );
    assert!(w.xml.contains("value=\"-(&quot;yön&quot;)\""), "{}", w.xml);
    let back = read(&w.xml).expect("reads");
    let layers = &back.renderer["symbols"]["fill"]["layers"];
    assert_eq!(layers[0]["type"], "hatchFill");
    assert_eq!(layers[0]["angle"], 30.0);
    assert_eq!(layers[0]["spacing"], 2.5);
    assert_eq!(
        layers[1]["width"],
        json!({ "expr": "[Kat] / 10", "fallback": 0.3 })
    );
    assert_eq!(layers[2]["type"], "markerLine");
    assert_eq!(layers[2]["offsetAlong"], 1.0);
    let p = &layers[2]["marker"]["layers"][0];
    assert_eq!(p["size"]["expr"], "[Kat] * 2 + 1");
    assert_eq!(p["rotation"]["expr"], "[yön]");
    assert_eq!(back.lost, Vec::<String>::new());
}

#[test]
fn value_expressions_say_themselves_or_not() {
    assert_eq!(
        qgis_value("-([a] + 2) * b").as_deref(),
        Some("-(\"a\" + 2) * \"b\"")
    );
    assert_eq!(
        kentos_value("\"Ad Soyad\" % 3").as_deref(),
        Some("[Ad Soyad] % 3")
    );
    // With functions, word by word (docs/adr/0635 §6); what neither says stays out.
    assert_eq!(qgis_value("abs([a])").as_deref(), Some("abs(\"a\")"));
    assert_eq!(
        kentos_value("round(\"a\", 1)").as_deref(),
        Some("yuvarla([a], 1)")
    );
    assert_eq!(qgis_value("$alan * 2"), None);
    assert_eq!(kentos_value("regexp_match(\"a\", 'x')"), None);
    assert_eq!(negated(&negated("\"a\" * 2")), "\"a\" * 2");
}

fn area_look(layers: Value) -> Value {
    json!({ "type": "single", "symbols": { "fill": { "type": "fill", "layers": layers } } })
}

fn point_look(layers: Value) -> Value {
    json!({ "type": "single", "symbols": { "marker": { "type": "marker", "layers": layers } } })
}

fn points() -> Kinds {
    Kinds {
        point: true,
        line: false,
        area: false,
    }
}

#[test]
fn gradients_go_out_and_come_back_in_their_three_shapes() {
    for (shape, inverted, angle) in [
        ("linear", false, 0.0),
        ("linear", true, 90.0),
        ("linear", false, 180.0),
        ("cylinder", false, 0.0),
        ("spherical", false, 0.0),
        ("spherical", true, 0.0),
    ] {
        let g = json!({ "id": "g", "type": "gradientFill", "shape": shape, "angle": angle,
            "inverted": inverted, "color": "#ff0000", "color2": "#0000ff" });
        let w = write(&area_look(json!([g.clone()])), &[], area(), &none);
        assert!(w.lost.is_empty(), "{shape}: {:?}", w.lost);
        assert!(w.xml.contains("class=\"GradientFill\""), "{}", w.xml);
        let back = read(&w.xml).expect("reads");
        assert_eq!(back.lost, Vec::<String>::new(), "{shape}");
        let l = &back.renderer["symbols"]["fill"]["layers"][0];
        assert_eq!(l["shape"], shape);
        assert_eq!(l["angle"].as_f64().unwrap_or(0.0), angle);
        // A reflected sphere and a swapped linear gradient come back with the colours the way they ran.
        let (a, b) = (l["color"].as_str().unwrap(), l["color2"].as_str().unwrap());
        if inverted {
            assert_eq!((a, b), ("#0000ff", "#ff0000"), "{shape} inverted");
        } else {
            assert_eq!((a, b), ("#ff0000", "#0000ff"), "{shape}");
        }
    }
}

#[test]
fn a_gradient_at_a_slant_and_a_plain_conic_one_are_said() {
    let g = json!({ "id": "g", "type": "gradientFill", "shape": "linear", "angle": 30, "color": "#ff0000", "color2": "#0000ff" });
    let w = write(&area_look(json!([g])), &[], area(), &none);
    assert_eq!(w.lost.len(), 1, "{:?}", w.lost);
    assert!(w.lost[0].contains("açılı degradenin"));
    let conic = w.xml.replace(
        "name=\"type\" type=\"QString\" value=\"0\"",
        "name=\"type\" type=\"QString\" value=\"2\"",
    );
    let back = read(&conic).expect("reads");
    assert!(
        back.lost.iter().any(|l| l.contains("konik degrade")),
        "{:?}",
        back.lost
    );
    assert_eq!(
        back.renderer["symbols"]["fill"]["layers"][0]["shape"],
        "linear"
    );
}

#[test]
fn data_defined_colours_go_out_and_come_back_on_every_layer() {
    let r = area_look(json!([
        { "id": "g", "type": "gradientFill", "shape": "spherical", "color": { "expr": "[Renk]", "fallback": "#ff0000" },
          "color2": { "expr": "[Renk2]" } },
        { "id": "f", "type": "simpleFill", "color": { "expr": "[Dolgu]", "fallback": "#00ff00" } },
        { "id": "o", "type": "simpleLine", "color": { "expr": "[Kenar]", "fallback": "#000000" }, "width": 0.3, "unit": "mm" },
    ]));
    let w = write(&r, &[], area(), &none);
    assert!(w.lost.is_empty(), "{:?}", w.lost);
    // The sphere's first QML colour is its centre, KentOS's second.
    assert!(w.xml.contains("name=\"color2\" type=\"Map\""), "{}", w.xml);
    let back = read(&w.xml).expect("reads");
    assert_eq!(back.lost, Vec::<String>::new());
    let l = &back.renderer["symbols"]["fill"]["layers"];
    assert_eq!(
        l[0]["color"],
        json!({ "expr": "[Renk]", "fallback": "#ff0000" })
    );
    assert_eq!(l[0]["color2"], json!({ "expr": "[Renk2]" }));
    assert_eq!(
        l[1]["color"],
        json!({ "expr": "[Dolgu]", "fallback": "#00ff00" })
    );
    assert_eq!(
        l[2]["color"],
        json!({ "expr": "[Kenar]", "fallback": "#000000" })
    );
    // An expression that is not fields and operators is said, its fallback written.
    let text = area_look(json!([
        { "id": "f", "type": "simpleFill", "color": { "expr": "renk_tablosu([a])", "fallback": "#00ff00" } },
    ]));
    let w = write(&text, &[], area(), &none);
    assert_eq!(w.lost.len(), 1, "{:?}", w.lost);
    assert!(w.lost[0].contains("bir ifadeyle"), "{:?}", w.lost);
    let m = point_look(json!([
        { "id": "p", "type": "shape", "shape": "circle", "size": 3, "unit": "mm",
          "fill": { "expr": "[Renk]", "fallback": "#ff0000" }, "stroke": { "expr": "[Çizgi]" } },
    ]));
    let w = write(&m, &[], points(), &none);
    let back = read(&w.xml).expect("reads");
    let p = &back.renderer["symbols"]["marker"]["layers"][0];
    assert_eq!(
        p["fill"],
        json!({ "expr": "[Renk]", "fallback": "#ff0000" })
    );
    assert_eq!(p["stroke"], json!({ "expr": "[Çizgi]" }));
    assert!(back.lost.is_empty(), "{:?}", back.lost);
}

#[test]
fn a_point_pattern_goes_out_and_comes_back() {
    let r = area_look(json!([
        { "id": "p", "type": "patternFill", "unit": "mm", "spacingX": 6, "spacingY": 4, "stagger": true, "angle": 30,
          "offset": [1, 2], "marker": { "type": "marker", "layers": [
            { "id": "m", "type": "shape", "shape": "star", "size": 2, "unit": "mm", "fill": "#228833" }] } },
    ]));
    let w = write(&r, &[], area(), &none);
    assert_eq!(w.lost.len(), 1, "{:?}", w.lost);
    assert!(w.lost[0].contains("dizilimi"), "{:?}", w.lost);
    assert!(w.xml.contains("class=\"PointPatternFill\""), "{}", w.xml);
    // QML turns the grid clockwise and counts the offset's y downward.
    assert!(
        w.xml
            .contains("name=\"angle\" type=\"QString\" value=\"-30\""),
        "{}",
        w.xml
    );
    assert!(
        w.xml
            .contains("name=\"offset_y\" type=\"QString\" value=\"-2\""),
        "{}",
        w.xml
    );
    assert!(
        w.xml
            .contains("name=\"displacement_x\" type=\"QString\" value=\"3\""),
        "{}",
        w.xml
    );
    let back = read(&w.xml).expect("reads");
    assert_eq!(back.lost, Vec::<String>::new());
    let l = &back.renderer["symbols"]["fill"]["layers"][0];
    assert_eq!(l["type"], "patternFill");
    assert_eq!(
        (l["spacingX"].as_f64(), l["spacingY"].as_f64()),
        (Some(6.0), Some(4.0))
    );
    assert_eq!(l["stagger"], true);
    assert_eq!(l["angle"], 30.0);
    assert_eq!(l["offset"], json!([1.0, 2.0]));
    assert_eq!(l["marker"]["layers"][0]["shape"], "star");
    // What KentOS's pattern has and QML's has not is said.
    let more = area_look(json!([
        { "id": "p", "type": "patternFill", "unit": "mm", "spacingX": 6, "spacingY": 4, "jitter": 0.3, "coverage": 0.5,
          "marker": { "type": "marker", "layers": [{ "id": "m", "type": "shape", "shape": "circle", "size": 2 }] } },
    ]));
    assert!(
        write(&more, &[], area(), &none)
            .lost
            .iter()
            .any(|l| l.contains("rastgele sapması"))
    );
}

#[test]
fn an_svg_marker_carries_its_drawing_inside_the_qml() {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 4 4\"><circle cx=\"2\" cy=\"2\" r=\"2\"/></svg>";
    let r = point_look(json!([
        { "id": "v", "type": "svg", "asset": "agac", "svgData": svg, "size": 4, "unit": "mm", "rotation": 30,
          "fill": "#112233", "stroke": { "expr": "[Çizgi]", "fallback": "#445566" } },
    ]));
    let w = write(&r, &[], points(), &none);
    assert!(w.lost.is_empty(), "{:?}", w.lost);
    assert!(w.xml.contains("class=\"SvgMarker\""), "{}", w.xml);
    assert!(w.xml.contains("value=\"base64:"), "{}", w.xml);
    let back = read(&w.xml).expect("reads");
    assert_eq!(back.lost, Vec::<String>::new());
    assert_eq!(back.assets.len(), 1);
    assert_eq!(back.assets[0].svg, svg);
    let v = &back.renderer["symbols"]["marker"]["layers"][0];
    assert_eq!(v["type"], "svg");
    assert_eq!(v["asset"], back.assets[0].id);
    assert_eq!(v["rotation"], 30.0);
    assert_eq!(v["fill"], "#112233");
    assert_eq!(
        v["stroke"],
        json!({ "expr": "[Çizgi]", "fallback": "#445566" })
    );
    // A marker whose drawing the library lacks, and one that names a file, are said.
    let none_there = point_look(json!([{ "id": "v", "type": "svg", "asset": "yok", "size": 4 }]));
    assert!(
        write(&none_there, &[], points(), &none)
            .lost
            .iter()
            .any(|l| l.contains("çizimi kitaplıkta yok"))
    );
    let file = w.xml.replace(
        &format!(
            "base64:{}",
            kentos_formats::style_extras::b64_encode(svg.as_bytes())
        ),
        "/usr/share/agac.svg",
    );
    let back = read(&file).expect_err("nothing is left to read");
    assert!(back.contains("çizebileceği"), "{back}");
}

#[test]
fn a_text_marker_is_a_font_marker() {
    let r = point_look(json!([
        { "id": "t", "type": "text", "text": "★", "font": "Arial", "weight": 700, "italic": true, "size": 6, "unit": "mm",
          "rotation": 15, "color": { "expr": "[Renk]", "fallback": "#aa0000" }, "halo": { "color": "#ffffff", "width": 0.4 } },
    ]));
    let w = write(&r, &[], points(), &none);
    assert!(w.lost.is_empty(), "{:?}", w.lost);
    assert!(w.xml.contains("class=\"FontMarker\""), "{}", w.xml);
    assert!(
        w.xml
            .contains("name=\"font_style\" type=\"QString\" value=\"Bold Italic\""),
        "{}",
        w.xml
    );
    let back = read(&w.xml).expect("reads");
    assert_eq!(back.lost, Vec::<String>::new());
    let t = &back.renderer["symbols"]["marker"]["layers"][0];
    assert_eq!(t["text"], "★");
    assert_eq!(
        (
            t["font"].as_str(),
            t["weight"].as_f64(),
            t["italic"].as_bool()
        ),
        (Some("Arial"), Some(700.0), Some(true))
    );
    assert_eq!(t["rotation"], 15.0);
    assert_eq!(
        t["color"],
        json!({ "expr": "[Renk]", "fallback": "#aa0000" })
    );
    assert_eq!(t["halo"], json!({ "color": "#ffffff", "width": 0.4 }));
    // QML's marker is one character, and its character may come from a field.
    let long = point_look(
        json!([{ "id": "t", "type": "text", "text": { "expr": "[Kod]", "fallback": "AB" }, "size": 3 }]),
    );
    let w = write(&long, &[], points(), &none);
    assert_eq!(w.lost.len(), 1, "{:?}", w.lost);
    assert!(w.lost[0].contains("yalnız ilk karakter"), "{:?}", w.lost);
    let back = read(&w.xml).expect("reads");
    assert_eq!(
        back.renderer["symbols"]["marker"]["layers"][0]["text"],
        json!({ "expr": "[Kod]", "fallback": "A" })
    );
}
