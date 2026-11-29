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

fn sources() -> Map<String, Value> {
    let mut m = Map::new();
    m.insert(
        "parsel".into(),
        json!({ "type": "geojson", "data": "parsel.geojson" }),
    );
    m
}

fn write_one(r: &Value, kinds: Kinds) -> Written {
    let l = LayerIn {
        id: "parsel",
        name: "Parsel",
        renderer: r,
        kinds,
        opacity: 1.0,
        source: "parsel",
        source_layer: None,
        label: None,
        labels: None,
    };
    write("Deneme", &[l], &sources(), None, &none)
}

fn fill(color: &str) -> Value {
    json!({ "fill": { "type": "fill", "layers": [
        { "id": "f", "type": "simpleFill", "color": color },
        { "id": "o", "type": "simpleLine", "color": "#232323", "width": 0.5, "unit": "mm" },
    ] } })
}

fn read_back(w: &Written) -> Read {
    let style = parse(&w.json).expect("parses");
    let all: Vec<&StyleLayer> = style.layers.iter().collect();
    renderer_of(&all).expect("reads")
}

#[test]
fn a_categorized_look_is_one_layer_per_symbol_layer_with_a_match() {
    let r = json!({ "type": "categorized", "expr": "[kullanim]", "categories": [
        { "value": "Konut", "label": "Konut", "symbols": fill("#e31a1c") },
        { "value": "Ticaret", "label": "Ticari", "symbols": fill("#1f78b4") },
    ], "other": fill("#33a02c80") });
    let w = write_one(&r, area());
    assert_eq!(w.rules, 3);
    assert!(w.lost.is_empty(), "{:?}", w.lost);
    let style: Value = serde_json::from_str(&w.json).expect("json");
    let layers = style["layers"].as_array().expect("layers");
    assert_eq!(layers.len(), 2, "{}", w.json);
    assert_eq!(layers[0]["type"], "fill");
    assert_eq!(
        layers[0]["paint"]["fill-color"],
        json!([
            "match",
            ["to-string", ["get", "kullanim"]],
            "Konut",
            "#e31a1c",
            "Ticaret",
            "#1f78b4",
            "rgba(51,160,44,0.502)"
        ])
    );
    assert_eq!(layers[1]["type"], "line");
    assert_eq!(layers[1]["paint"]["line-width"], json!(1.8898));
    let back = read_back(&w);
    assert_eq!(back.renderer["type"], "categorized", "{:?}", back.lost);
    assert_eq!(back.renderer["expr"], "[kullanim]");
    assert_eq!(back.renderer["categories"][1]["label"], "Ticari");
    assert_eq!(
        back.renderer["categories"][1]["symbols"]["fill"]["layers"][0]["color"],
        "#1f78b4"
    );
    assert_eq!(
        back.renderer["other"]["fill"]["layers"][0]["color"],
        "#33a02c80"
    );
}

#[test]
fn a_graduated_look_is_a_step_inside_its_bounds() {
    let r = json!({ "type": "graduated", "expr": "[alan]", "classes": [
        { "min": 0, "max": 100, "label": "Küçük", "symbols": fill("#fee5d9") },
        { "min": 100, "max": 500, "label": "Orta", "symbols": fill("#fb6a4a") },
        { "min": 500, "max": 2000, "label": "Büyük", "symbols": fill("#a50f15") },
    ] });
    let w = write_one(&r, area());
    let style: Value = serde_json::from_str(&w.json).expect("json");
    let l = &style["layers"][0];
    assert_eq!(
        l["paint"]["fill-color"],
        json!([
            "step",
            ["to-number", ["get", "alan"]],
            "#fee5d9",
            100,
            "#fb6a4a",
            500,
            "#a50f15"
        ])
    );
    assert_eq!(
        l["filter"],
        json!([
            "all",
            ["has", "alan"],
            [">=", ["to-number", ["get", "alan"]], 0],
            ["<=", ["to-number", ["get", "alan"]], 2000]
        ])
    );
    let back = read_back(&w);
    assert_eq!(back.renderer["type"], "graduated", "{:?}", back.lost);
    let classes = back.renderer["classes"].as_array().expect("classes");
    assert_eq!(classes.len(), 3);
    assert_eq!(classes[1]["min"], 100.0);
    assert_eq!(classes[2]["max"], 2000.0);
    assert_eq!(classes[0]["label"], "Küçük");
}

#[test]
fn rules_become_filters_and_an_else_the_negation_of_its_elders() {
    let r = json!({ "type": "rules", "rules": [
        { "label": "Büyük", "filter": "[alan] > 500", "symbols": fill("#a50f15") },
        { "label": "Konut", "filter": "[kullanim] = 'Konut' ve [kat] >= 3", "symbols": fill("#fb6a4a"),
          "minScale": 1000, "maxScale": 25000 },
        { "label": "Diğer", "isElse": true, "symbols": fill("#cccccc") },
    ] });
    let w = write_one(&r, area());
    assert_eq!(w.rules, 3);
    let style: Value = serde_json::from_str(&w.json).expect("json");
    let layers = style["layers"].as_array().expect("layers");
    assert_eq!(layers.len(), 6);
    assert_eq!(
        layers[0]["filter"],
        json!([
            "all",
            ["has", "alan"],
            [">", ["to-number", ["get", "alan"]], 500]
        ])
    );
    assert!(layers[2]["minzoom"].is_number() && layers[2]["maxzoom"].is_number());
    assert_eq!(layers[4]["metadata"]["kentos:class"], "Diğer");
    let back = read_back(&w);
    assert_eq!(back.renderer["type"], "rules", "{:?}", back.lost);
    let rules = back.renderer["rules"].as_array().expect("rules");
    assert_eq!(rules.len(), 3);
    assert_eq!(rules[0]["filter"], "[alan] > 500");
    assert_eq!(rules[1]["filter"], "[kullanim] = 'Konut' ve [kat] >= 3");
    assert_eq!(rules[1]["minScale"], 1000.0);
    assert_eq!(rules[1]["maxScale"], 25000.0);
    assert_eq!(
        rules[2]["filter"],
        "değil ([alan] > 500 veya ([kullanim] = 'Konut' ve [kat] >= 3))"
    );
}

#[test]
fn units_go_out_in_pixels_and_metres_grow_with_the_zoom() {
    let r = json!({ "type": "single", "symbols": { "line": { "type": "line", "layers": [
        { "id": "l", "type": "simpleLine", "color": "#112233", "width": 5, "unit": "m", "dash": [10, 5], "cap": "round" },
    ] }, "marker": { "type": "marker", "opacity": 0.5, "layers": [
        { "id": "p", "type": "shape", "shape": "star", "size": 6, "unit": "mm", "fill": "#ff0000", "stroke": "#000000", "strokeWidth": 1 },
    ] } } });
    let k = Kinds {
        point: true,
        line: true,
        area: false,
    };
    let w = write_one(&r, k);
    // The star is no circle: a symbol layer of the sprite's icon (docs/adr/0635 §7).
    assert_eq!(w.icons.len(), 1, "{:?}", w.icons);
    assert_eq!(w.icons[0].shape, "star");
    assert!(
        w.lost.iter().any(|l| l.contains("metre cinsinden")),
        "{:?}",
        w.lost
    );
    let style: Value = serde_json::from_str(&w.json).expect("json");
    let layers = style["layers"].as_array().expect("layers");
    let line = &layers[0];
    assert_eq!(
        line["filter"],
        json!(["==", ["geometry-type"], "LineString"])
    );
    assert_eq!(line["paint"]["line-width"][0], "interpolate");
    assert_eq!(line["paint"]["line-dasharray"], json!([2, 1]));
    assert_eq!(line["layout"]["line-cap"], "round");
    let icon = &layers[1];
    assert_eq!(icon["type"], "symbol");
    assert_eq!(icon["filter"], json!(["==", ["geometry-type"], "Point"]));
    assert_eq!(icon["layout"]["icon-image"], json!(w.icons[0].id));
    assert_eq!(icon["paint"]["icon-opacity"], json!(0.5));
    let back = read_back(&w);
    let l = &back.renderer["symbols"]["line"]["layers"][0];
    assert_eq!(l["unit"], "m");
    assert!((l["width"].as_f64().expect("w") - 5.0).abs() < 1e-3, "{l}");
    assert_eq!(l["dash"], json!([10.0, 5.0]));
    let m = &back.renderer["symbols"]["marker"];
    assert_eq!(m["opacity"], 0.5);
    assert_eq!(m["layers"][0]["shape"], "star");
    assert_eq!(m["layers"][0]["unit"], "px");
    assert_eq!(m["layers"][0]["size"], 22.677);
}

#[test]
fn filters_turn_between_the_two_languages() {
    let f = parse_filter("[kat] > 3 ve [ad] gibi 'A%' veya [tur] boş değil").expect("parses");
    let e = expr(&f).expect("says");
    let back = to_filter(&e).expect("reads");
    assert_eq!(filter_text(&back), filter_text(&f));
    for src in [
        "[ad] gibi '%vadi%'",
        "[ad] gibi '%vadi'",
        "[tur] boş",
        "[x] arasında 1 ve 5",
    ] {
        let f = parse_filter(src).expect("parses");
        let back = to_filter(&expr(&f).expect("says")).expect("reads");
        assert_eq!(filter_text(&back), src);
    }
    assert!(expr(&parse_filter("[ad] gibi 'a%b'").expect("parses")).is_none());
}

#[test]
fn a_handwritten_style_reads_in_its_own_forms() {
    let text = r##"{ "version": 8, "sources": {}, "layers": [
        { "id": "bg", "type": "background", "paint": { "background-color": "#fff" } },
        { "id": "kent", "type": "fill", "source": "s", "source-layer": "bina",
          "filter": ["==", "class", "konut"],
          "paint": { "fill-color": "hsl(120, 50%, 50%)", "fill-opacity": 0.8, "fill-outline-color": "#333" } },
        { "id": "kent-line", "type": "line", "source": "s", "source-layer": "bina",
          "filter": ["==", "class", "konut"],
          "paint": { "line-color": "rgb(0,0,255)", "line-width": ["interpolate", ["linear"], ["zoom"], 10, 1, 18, 4] } },
        { "id": "etiket", "type": "symbol", "source": "s", "source-layer": "bina", "layout": { "text-field": "{ad}" } }
    ] }"##;
    let style = parse(text).expect("parses");
    assert_eq!(style.layers.len(), 4);
    let mine: Vec<&StyleLayer> = style
        .layers
        .iter()
        .filter(|l| l.source_layer.as_deref() == Some("bina"))
        .collect();
    let read = renderer_of(&mine).expect("reads");
    assert_eq!(read.renderer["type"], "rules", "{:?}", read.lost);
    assert_eq!(read.renderer["rules"][0]["filter"], "[class] = 'konut'");
    let fill = &read.renderer["rules"][0]["symbols"]["fill"];
    // The outline and the line draw opaque, the fill at 0.8: the opacity goes into the fill's colour.
    assert_eq!(fill["opacity"], Value::Null);
    assert_eq!(fill["layers"][0]["color"], "#40bf40cc");
    assert_eq!(fill["layers"].as_array().map(Vec::len), Some(3));
    // The label layer is a label class now (docs/adr/0635 §4).
    assert!(read.labels.is_some(), "{:?}", read.lost);
    assert!(
        read.lost.iter().any(|l| l.contains("yakınlaştırmaya göre")),
        "{:?}",
        read.lost
    );
}

#[test]
fn labels_become_symbol_layers() {
    let r = json!({ "type": "single", "symbols": fill("#cccccc") });
    let label = json!({ "placement": "inside", "size": 12, "template": "{ad} ({kat})", "weight": 600,
        "color": "#112233", "halo": { "width": 2, "color": "#ffffff" }, "callout": { "kind": "straight" } });
    let l = LayerIn {
        id: "parsel",
        name: "Parsel",
        renderer: &r,
        kinds: area(),
        opacity: 1.0,
        source: "parsel",
        source_layer: None,
        label: Some(&label),
        labels: None,
    };
    let w = write(
        "Deneme",
        &[l],
        &sources(),
        Some("https://example.org/{fontstack}/{range}.pbf"),
        &none,
    );
    let style: Value = serde_json::from_str(&w.json).expect("json");
    assert_eq!(
        style["glyphs"],
        "https://example.org/{fontstack}/{range}.pbf"
    );
    let sym = style["layers"]
        .as_array()
        .expect("l")
        .iter()
        .find(|l| l["type"] == "symbol")
        .expect("symbol");
    assert_eq!(
        sym["layout"]["text-field"],
        json!([
            "concat",
            ["to-string", ["get", "ad"]],
            " (",
            ["to-string", ["get", "kat"]],
            ")"
        ])
    );
    assert_eq!(sym["layout"]["text-font"], json!(["Noto Sans Bold"]));
    assert_eq!(sym["paint"]["text-halo-width"], json!(2));
    assert!(
        w.lost.iter().any(|l| l.contains("çağrı çizgisi")),
        "{:?}",
        w.lost
    );
}

/// With `KENTOS_MAPLIBRE_OUT=dir`, the styles above written there, for the official validator.
#[test]
fn the_styles_are_written_for_the_validator() {
    let Ok(dir) = std::env::var("KENTOS_MAPLIBRE_OUT") else {
        return;
    };
    let cat = json!({ "type": "categorized", "expr": "[kullanim]", "categories": [
        { "value": "Konut", "label": "Konut", "symbols": fill("#e31a1c") },
        { "value": "Ticaret", "label": "Ticari", "symbols": fill("#1f78b4") },
    ], "other": fill("#33a02c80") });
    let grad = json!({ "type": "graduated", "expr": "[alan]", "classes": [
        { "min": 0, "max": 100, "label": "Küçük", "symbols": fill("#fee5d9") },
        { "min": 100, "max": 2000, "label": "Büyük", "symbols": fill("#a50f15") },
    ] });
    let rules = json!({ "type": "rules", "rules": [
        { "label": "Büyük", "filter": "[alan] > 500", "symbols": fill("#a50f15") },
        { "label": "Konut", "filter": "[ad] gibi 'A%' veya [kat] arasında 3 ve 5", "symbols": fill("#fb6a4a"),
          "minScale": 1000, "maxScale": 25000 },
        { "label": "Diğer", "isElse": true, "symbols": fill("#cccccc") },
    ] });
    let marker = json!({ "type": "single", "symbols": { "line": { "type": "line", "layers": [
        { "id": "l", "type": "simpleLine", "color": "#112233", "width": 5, "unit": "m", "dash": [10, 5], "cap": "round" },
    ] }, "marker": { "type": "marker", "opacity": 0.5, "layers": [
        { "id": "p", "type": "shape", "shape": "circle", "size": 6, "unit": "mm", "fill": "#ff0000", "stroke": "#000000", "strokeWidth": 1 },
    ] } } });
    for (name, r, kinds) in [
        ("categorized", cat, area()),
        ("graduated", grad, area()),
        ("rules", rules, area()),
        (
            "marker",
            marker,
            Kinds {
                point: true,
                line: true,
                area: false,
            },
        ),
    ] {
        let label = json!({ "placement": "inside", "size": 12, "template": "{ad}", "weight": 600, "halo": { "width": 2, "color": "#ffffff" } });
        let l = LayerIn {
            id: "parsel",
            name: "Parsel",
            renderer: &r,
            kinds,
            opacity: 1.0,
            source: "parsel",
            source_layer: None,
            label: Some(&label),
            labels: None,
        };
        let w = write(
            "Deneme",
            &[l],
            &sources(),
            Some("https://demotiles.maplibre.org/font/{fontstack}/{range}.pbf"),
            &none,
        );
        std::fs::write(format!("{dir}/{name}.json"), w.json).expect("written");
    }
}

#[test]
fn a_colour_of_a_field_goes_out_as_to_color_and_comes_back() {
    let r = json!({ "type": "single", "symbols": { "fill": { "type": "fill", "layers": [
        { "id": "f", "type": "simpleFill", "color": { "expr": "[renk]", "fallback": "#ff0000" } },
    ] } } });
    let w = write_one(&r, area());
    assert!(w.lost.is_empty(), "{:?}", w.lost);
    let style: Value = serde_json::from_str(&w.json).expect("json");
    assert_eq!(
        style["layers"][0]["paint"]["fill-color"],
        json!(["to-color", ["get", "renk"], "#ff0000"])
    );
    let back = read_back(&w);
    assert_eq!(
        back.renderer["symbols"]["fill"]["layers"][0]["color"],
        json!({ "expr": "[renk]", "fallback": "#ff0000" })
    );
    // No fallback: black, said.
    let r = json!({ "type": "single", "symbols": { "fill": { "type": "fill", "layers": [
        { "id": "f", "type": "simpleFill", "color": { "expr": "[renk]" } },
    ] } } });
    assert!(
        write_one(&r, area())
            .lost
            .iter()
            .any(|l| l.contains("yedek renk yok")),
        "{:?}",
        write_one(&r, area()).lost
    );
}

#[test]
fn a_font_marker_is_a_symbol_layer_and_a_gradient_a_pattern_and_an_svg_are_named_lost() {
    let r = json!({ "type": "single", "symbols": {
        "marker": { "type": "marker", "layers": [
            { "id": "t", "type": "text", "text": "A", "font": "Arial", "size": 6, "unit": "mm", "color": "#aa0000",
              "weight": 700, "rotation": 30, "halo": { "color": "#ffffff", "width": 0.4 } },
            { "id": "v", "type": "svg", "asset": "kapi", "size": 4 } ] },
        "fill": { "type": "fill", "layers": [
            { "id": "g", "type": "gradientFill", "color": "#ff0000", "color2": "#0000ff" },
            { "id": "p", "type": "patternFill", "spacingX": 5, "spacingY": 5, "marker": { "type": "marker", "layers": [] } } ] } } });
    let k = Kinds {
        point: true,
        line: false,
        area: true,
    };
    let w = write_one(&r, k);
    for words in ["Arial", "SVG işareti", "degrade dolgu", "fill-pattern"] {
        assert!(
            w.lost.iter().any(|l| l.contains(words)),
            "{words}: {:?}",
            w.lost
        );
    }
    let style: Value = serde_json::from_str(&w.json).expect("json");
    let sym = style["layers"]
        .as_array()
        .expect("layers")
        .iter()
        .find(|l| l["type"] == "symbol")
        .expect("a symbol layer");
    assert_eq!(sym["layout"]["text-field"], "A");
    assert_eq!(sym["layout"]["text-font"], json!(["Noto Sans Bold"]));
    assert_eq!(sym["layout"]["text-rotate"].as_f64(), Some(-30.0));
    assert_eq!(sym["paint"]["text-halo-color"], "#ffffff");
    assert_eq!(sym["metadata"]["kentos:font"], "Arial");
    let back = read_back(&w);
    let m = &back.renderer["symbols"]["marker"]["layers"][0];
    assert_eq!(m["type"], "text");
    assert_eq!(m["text"], "A");
    assert_eq!(m["font"], "Arial");
    assert_eq!(m["weight"], 700);
    assert_eq!(m["rotation"].as_f64(), Some(30.0));
    assert_eq!(m["color"], "#aa0000");
    assert_eq!(m["halo"]["color"], "#ffffff");
    // A label is no marker.
    let text = r##"{ "version": 8, "sources": {}, "layers": [
        { "id": "etiket", "type": "symbol", "source": "s", "layout": { "text-field": "Hastane" } },
        { "id": "a", "type": "fill", "source": "s", "paint": { "fill-color": "#fff" } } ] }"##;
    let style = parse(text).expect("parses");
    let layers: Vec<&StyleLayer> = style.layers.iter().collect();
    let read = renderer_of(&layers).expect("reads");
    let labels = read.labels.expect("a label class");
    assert_eq!(labels.labels["classes"][0]["style"]["text"], "'Hastane'");
    assert_eq!(labels.labels["classes"][0]["name"], "etiket");
}
