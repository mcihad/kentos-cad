//! The drawing on one page without a sheet (docs/adr/9508), held to pages worked out outside KentOS
//! (scripts/fixtures/model_plot_cases.py): the paper's side, the scale, and where the drawing's line ends up on the
//! page of the PDF itself.

use kentos_contracts::{DrawingFont, DrawingUnit, Entity, ModelPlot};
use kentos_domain::Document;
use kentos_plot::model_plot;
use kentos_project::new_project::{NewProject, new_project};
use serde_json::{Value, json};

use crate::files::pdf_pages;

/// A drawing of one line on the active layer.
fn drawing(line: &[f64]) -> Document {
    let mut snapshot = new_project(&NewProject {
        name: "Baskı".into(),
        srid: 0,
        plot_scale: 100.0,
        drawing_font: DrawingFont::Barlow,
        drawing_unit: Some(DrawingUnit::Mm),
        building: false,
    })
    .expect("a new project");
    let line: Entity = serde_json::from_value(json!({
        "kind": "line", "id": 1, "layerId": snapshot.active_layer, "attrs": {},
        "a": { "x": line[0], "y": line[1] }, "b": { "x": line[2], "y": line[3] }
    }))
    .expect("a line");
    snapshot.entities.push(line);
    Document::from_snapshot(snapshot).expect("opens")
}

fn numbers(v: &Value) -> Vec<f64> {
    v.as_array()
        .expect("numbers")
        .iter()
        .map(|n| n.as_f64().expect("a number"))
        .collect()
}

#[test]
fn the_drawing_prints_where_the_page_s_arithmetic_puts_it() {
    let data: Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/sheet/v1/model-plot.json"
    ))
    .expect("the cases");
    let cases = data["cases"].as_array().expect("cases");
    assert!(cases.len() >= 20);
    for case in cases {
        let name = &case["name"];
        let doc = drawing(&numbers(&case["line"]));
        let plot: ModelPlot = serde_json::from_value(case["plot"].clone()).expect("a plot");
        let want = &case["expected"];
        let (made, page) =
            model_plot::pdf(&doc, &plot, "deneme", "2026-12-26", None).expect("a PDF");
        assert_eq!(json!(page.landscape), want["landscape"], "{name}");
        assert_eq!(json!(page.fits), want["fits"], "{name}");
        let scale = want["scale"].as_f64().expect("a scale");
        assert!(
            (page.scale / scale - 1.0).abs() < 1e-9,
            "{name}: {}",
            page.scale
        );
        let pages = pdf_pages(&made.bytes);
        assert_eq!(pages.len(), 1, "{name}: one page");
        let size = numbers(&want["page"]);
        assert!(
            (pages[0].width - size[0]).abs() < 0.01 && (pages[0].height - size[1]).abs() < 0.01,
            "{name}: {} × {}",
            pages[0].width,
            pages[0].height
        );
        let Some(segment) = want.get("segment").map(numbers) else {
            continue;
        };
        let there = |s: &[f64; 4]| {
            let near = |t: [f64; 4]| t.iter().zip(&segment).all(|(a, b)| (a - b).abs() < 0.02);
            near(*s) || near([s[2], s[3], s[0], s[1]])
        };
        assert!(
            pages[0].segments.iter().any(there),
            "{name}: {segment:?} not among {:?}",
            pages[0].segments
        );
        // The project's own book is as it was.
        assert!(doc.sheets().is_none(), "{name}");
    }
}

#[test]
fn a_picture_shows_the_drawing_at_any_fineness() {
    // The line goes from corner to corner, so it passes the picture's middle.
    let doc = drawing(&[0.0, 0.0, 10.0, 8.0]);
    let plot: ModelPlot = serde_json::from_value(json!({ "margin": 5 })).expect("a plot");
    for dpi in [43u16, 72, 96, 171] {
        let (made, page) = model_plot::picture(&doc, &plot, None, dpi).expect("a picture");
        assert!(page.landscape, "{dpi}");
        let side = |mm: f64| (mm / 25.4 * f64::from(dpi)).ceil() as u32;
        assert_eq!(
            (made.width, made.height),
            (side(297.0), side(210.0)),
            "{dpi}"
        );
        let dark = |x: u32, y: u32| {
            let at = ((y * made.width + x) * 4) as usize;
            255 - u32::from(made.rgba[at])
        };
        let (x, y) = (made.width / 2, made.height / 2);
        let ink: u32 = (y - 2..=y + 2).map(|y| dark(x, y)).sum();
        assert!(ink > 60, "{dpi}: {ink}");
        assert_eq!(dark(2, 2), 0, "{dpi}: the margin is white");
    }
}

#[test]
fn a_plot_that_cannot_be_made_says_why() {
    let doc = drawing(&[0.0, 0.0, 10.0, 8.0]);
    let empty = {
        let mut d = drawing(&[0.0, 0.0, 1.0, 1.0]);
        let line = d
            .entities()
            .map(|e| kentos_domain::Slot(e.base().id))
            .collect::<Vec<_>>();
        d.remove(&line);
        d
    };
    for (doc, plot, code) in [
        (&empty, json!({}), model_plot::NOTHING),
        (&doc, json!({ "paper": "a9" }), model_plot::BAD_PAPER),
        (&doc, json!({ "margin": -1 }), model_plot::BAD_MARGIN),
        (&doc, json!({ "margin": 105 }), model_plot::BAD_MARGIN),
        (&doc, json!({ "scale": 0 }), model_plot::BAD_SCALE),
        (&doc, json!({ "scale": -100 }), model_plot::BAD_SCALE),
        (&doc, json!({ "scale": 2e6 }), model_plot::BAD_SCALE),
        (
            &doc,
            json!({ "window": { "a": { "x": 1, "y": 1 }, "b": { "x": 1, "y": 4 } } }),
            model_plot::BAD_WINDOW,
        ),
    ] {
        let plot: ModelPlot = serde_json::from_value(plot).expect("reads");
        let refused = model_plot::page(doc, &plot).err().expect("refused");
        assert_eq!(refused.code, code, "{}", refused.message);
    }
}
