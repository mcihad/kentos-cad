//! The general symbol library as the engine reads it, its Genel (docs/adr/9118) and Kent (docs/adr/9119) branches:
//! every symbol's id says its branch and kind and sits in a category that exists, every layer is one its kind draws, every shape, font and pictogram is known (an unknown
//! shape would draw as a circle, an unknown font as the default), every pictogram is an SVG drawing the desktop reads,
//! every symbol draws a preview, and every category holds symbols. The file is written by
//! `scripts/style/general_library.py`.

use std::collections::BTreeSet;

use kentos_native_style::batches::{SHAPE_IDS, font_family};
use kentos_native_style::library::{ItemKind, Source};
use kentos_native_style::preview::preview;
use kentos_native_style::{StylePalette, system};
use serde_json::Value;

/// The layer types a symbol of each kind draws.
pub(crate) fn allowed(kind: &str) -> &'static [&'static str] {
    match kind {
        "marker" => &["shape", "svg", "text"],
        "line" => &["simpleLine", "markerLine"],
        "fill" => &[
            "simpleFill",
            "hatchFill",
            "patternFill",
            "gradientFill",
            "centroidMarker",
            "simpleLine",
            "markerLine",
        ],
        _ => &[],
    }
}

/// A marker's layers (inside a marker line, a pattern or a centroid marker) are a marker symbol's.
pub(crate) fn check_layers(
    id: &str,
    kind: &str,
    layers: &[Value],
    lib: &kentos_native_style::StyleLibrary,
    problems: &mut Vec<String>,
) {
    for layer in layers {
        let t = layer["type"].as_str().unwrap_or("");
        if !allowed(kind).contains(&t) {
            problems.push(format!("{id}: a {kind} symbol does not draw a “{t}” layer"));
        }
        match t {
            "shape" => {
                let shape = layer["shape"].as_str().unwrap_or("");
                if !SHAPE_IDS.contains(&shape) {
                    problems.push(format!("{id}: shape “{shape}” is not one the shader draws"));
                }
            }
            "svg" => {
                let asset = layer["asset"].as_str().unwrap_or("");
                if lib.asset(asset).is_none() {
                    problems.push(format!("{id}: pictogram “{asset}” is not in the library"));
                }
            }
            "text" => {
                let font = layer["font"].as_str().unwrap_or("");
                if font_family(font).is_none() {
                    problems.push(format!("{id}: font “{font}” is not a text marker's face"));
                }
            }
            _ => {}
        }
        if let Some(inner) = layer["marker"]["layers"].as_array() {
            check_layers(id, "marker", inner, lib, problems);
        }
    }
}

#[test]
fn every_general_symbol_is_one_the_engine_draws_in_a_category_that_exists() {
    let lib = system::library();
    let (items, categories) = lib.dump(Source::System);
    let paths: BTreeSet<Vec<String>> = categories
        .iter()
        .filter_map(|c| c["path"].as_array())
        .map(|p| {
            p.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .collect();
    let ours = |id: &str| id.starts_with("genel.") || id.starts_with("kent.");
    let general: Vec<&Value> = items
        .iter()
        .filter(|i| i["id"].as_str().is_some_and(ours))
        .collect();
    let symbols: Vec<&Value> = general
        .iter()
        .copied()
        .filter(|i| i["kind"] == "symbol")
        .collect();
    assert!(
        symbols.len() >= 330,
        "{} general and city symbols",
        symbols.len()
    );
    let palette = StylePalette::paper();
    let mut problems = Vec::new();
    let mut used: BTreeSet<Vec<String>> = BTreeSet::new();
    for item in &symbols {
        let id = item["id"].as_str().unwrap_or("");
        let kind = item["symbol"]["type"].as_str().unwrap_or("");
        let short = match kind {
            "marker" => "nokta.",
            "line" => "cizgi.",
            "fill" => "alan.",
            other => {
                problems.push(format!("{id}: kind “{other}”"));
                continue;
            }
        };
        let path: Vec<String> = item["path"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        // The id's branch is its category's top: genel.… under Genel, kent.… under Kent.
        let branch = match path.first().map(String::as_str) {
            Some("Genel") => "genel.",
            Some("Kent") => "kent.",
            other => {
                problems.push(format!("{id}: under {other:?}, not Genel or Kent"));
                continue;
            }
        };
        if !id.starts_with(&format!("{branch}{short}")) {
            problems.push(format!(
                "{id}: a {kind} symbol under {:?} has an id starting with {branch}{short}",
                path[0]
            ));
        }
        // The category and each one above it are listed.
        for n in 1..=path.len() {
            if !paths.contains(&path[..n]) {
                problems.push(format!("{id}: category {:?} is not listed", &path[..n]));
            }
        }
        used.insert(path.clone());
        if item["name"].as_str().is_none_or(str::is_empty) {
            problems.push(format!("{id}: no name"));
        }
        let layers = item["symbol"]["layers"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        if layers.is_empty() {
            problems.push(format!("{id}: no layers"));
        }
        check_layers(id, kind, &layers, &lib, &mut problems);
        if let Err(why) = preview(&item["symbol"], None, (96.0, 64.0), None, &palette, &lib) {
            problems.push(format!("{id}: no preview: {why}"));
        } else if preview(&item["symbol"], None, (96.0, 64.0), None, &palette, &lib)
            .is_ok_and(|p| p.layer.batches.is_empty())
        {
            problems.push(format!("{id}: the preview draws nothing"));
        }
    }
    // Every category under Genel and Kent but the pictograms' holds symbols, directly or below.
    for path in paths
        .iter()
        .filter(|p| p.first().is_some_and(|f| f == "Genel" || f == "Kent"))
    {
        let pictograms = path.get(1).is_some_and(|s| s == "Piktogramlar");
        if !pictograms && !used.iter().any(|u| u.starts_with(path)) {
            problems.push(format!("category {path:?} holds no symbol"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_general_pictogram_is_an_svg_drawing_the_desktop_reads() {
    let lib = system::library();
    let assets: Vec<_> = lib
        .items(Some(Source::System))
        .into_iter()
        .filter(|(i, _)| i.kind() == ItemKind::Asset && i.id().starts_with("genel.svg."))
        .collect();
    assert!(assets.len() >= 110, "{} pictograms", assets.len());
    let no_glyphs = |_: &str, _: Option<&str>, _: f64, _: bool| None;
    for (item, _) in assets {
        let data = item.value()["data"].as_str().unwrap_or("");
        match kentos_native_style::svg::picture(data, &no_glyphs) {
            Some(kentos_native_style::picture::Picture::Vector { view, nodes }) => {
                assert_eq!(view, [0.0, 0.0, 100.0, 100.0], "{}", item.id());
                assert!(!nodes.is_empty(), "{} draws nothing", item.id());
            }
            other => panic!("{} is not a vector drawing: {other:?}", item.id()),
        }
    }
}

/// A leafy tree's crown is written by its formula in metres (`varsayılan(sayı([Taç]), 6)`): 6 m across, on the drawing
/// at any plot scale, as the point's own symbol and as drawing objects (Çizim olarak).
#[test]
fn a_shipped_tree_draws_six_metres_across() {
    use kentos_native_style::batches::{BatchKind, DecodeOptions, Unit, decode};
    use kentos_native_style::program::{BuildOptions, build_layer};

    const TREE: &str = "kent.nokta.agac.yaprakli";
    let lib = system::library();
    let tree = lib.symbol(TREE).expect("the tree");
    assert!(tree["layers"][0]["size"]["expr"].is_string(), "{tree}");
    let point: kentos_contracts::Entity = serde_json::from_value(serde_json::json!({
        "kind": "point", "id": 1, "layerId": "a", "attrs": {}, "p": { "x": 0, "y": 0 }, "symbol": TREE,
    }))
    .expect("a point");
    let style: kentos_contracts::LayerStyle = serde_json::from_value(serde_json::json!({
        "color": "#4E79A7", "lineType": "continuous", "lineWeight": 0.25,
    }))
    .expect("a style");
    let mut store = kentos_geometry_core::store::Store::new();
    let shape = kentos_scene_query::geometry::shape(&point);
    store.put_many(std::iter::once((1.0, "a", false, shape)));
    for plot_scale in [200.0, 1000.0] {
        let opts = BuildOptions {
            origin: kentos_geometry_core::Vec2::new(0.0, 0.0),
            plot_scale,
            screen: false,
            hairlines: false,
            screen_widths: false,
            clip: None,
            library: &lib,
            view: Default::default(),
            layer_styles: None,
            line_types: None,
        };
        let (_, batches) = build_layer(&store, &style, &[&point], &opts).expect("builds");
        let layer = decode(
            batches,
            &DecodeOptions {
                palette: &StylePalette::paper(),
                plot_scale,
                library: &lib,
                view: Default::default(),
                hold_weights: false,
                fixed_weights: false,
                weight_scale: 1.0,
                text_outlines: None,
            },
        )
        .expect("decodes");
        let sizes: Vec<_> = layer
            .batches
            .iter()
            .filter_map(|b| match &b.kind {
                BatchKind::Marker { extent, .. } => Some((*extent, b.reach_unit)),
                _ => None,
            })
            .collect();
        // The crown and its outline 6 m wide (a height of 0: the drawing's own proportions, a square), the trunk 0.45 m.
        let crown = ([6.0, 0.0], Unit::World);
        assert_eq!(sizes[..2], [crown, crown], "1:{plot_scale}");
    }
    let svg = |id: &str| lib.asset(id).and_then(|a| a.data()).map(str::to_owned);
    let drawing = kentos_style_library::drawing::symbol_drawing(tree, &svg, &Default::default())
        .expect("draws");
    assert_eq!(drawing.size, 6.0);
}
