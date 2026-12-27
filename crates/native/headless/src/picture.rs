//! A picture of the drawing for an agent to look at (docs/adr/9520 §3): the part asked for, or everything drawn, as the
//! print draws it (`kentos_plot::model_plot`: line weights, line types, hatches, texts), a PNG. An agent that sees what
//! it drew finds the door in the wrong wall itself. It is a reading: nothing of the drawing changes.

use kentos_commands::{ModelPlot, PlotWindow, Vec2};
use kentos_domain::Document;
use serde_json::{Value, json};

use crate::HeadlessError;

/// The picture's long side, pixels: absent, and the most and the least asked for. A model reads a picture by its size.
const SIDE: u64 = 1_100;
const SIDE_LEAST: u64 = 500;
const SIDE_MOST: u64 = 2_000;
/// The page's long side, millimetres (A4), and its margin.
const PAGE_LONG: f64 = 297.0;
const MARGIN: f64 = 5.0;

/// `picture` `{bbox?, side?}`: the PNG, base64, what of the drawing it shows, and where a point of the drawing falls on
/// it (`center`, the point in the picture's middle, and `pixelsPerUnit`): what is marked over the picture stands on what
/// it is about.
pub fn picture(doc: &Document, params: &Value) -> Result<Value, HeadlessError> {
    let window = match params.get("bbox").filter(|v| !v.is_null()) {
        None => None,
        Some(v) => {
            let n: Vec<f64> = v
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_f64)
                .collect();
            let [x0, y0, x1, y1] = n[..] else {
                return Err(HeadlessError::new(
                    "invalid_input",
                    "bbox dört sayı olmalı: [minX, minY, maxX, maxY].",
                ));
            };
            Some(PlotWindow {
                a: Vec2 { x: x0, y: y0 },
                b: Vec2 { x: x1, y: y1 },
            })
        }
    };
    let side = params
        .get("side")
        .and_then(Value::as_u64)
        .unwrap_or(SIDE)
        .clamp(SIDE_LEAST, SIDE_MOST);
    let plot = ModelPlot {
        window,
        paper: None,
        landscape: None,
        scale: None,
        margin: Some(MARGIN),
        monochrome: false,
    };
    let dpi = (side as f64 / (PAGE_LONG / 25.4)).round() as u16;
    let shown = window
        .map(|w| {
            [
                w.a.x.min(w.b.x),
                w.a.y.min(w.b.y),
                w.a.x.max(w.b.x),
                w.a.y.max(w.b.y),
            ]
        })
        .or_else(|| kentos_plot::model_plot::extents(doc));
    let (image, plotted) = kentos_plot::model_plot::picture(doc, &plot, "", "", None, dpi)
        .map_err(|e| HeadlessError::new("invalid_input", e.message))?;
    // The part stands in the page's middle at the plot's scale: a metre is 1000 / scale millimetres of the page.
    let center = shown.map(|b| [b[0] + (b[2] - b[0]) / 2.0, b[1] + (b[3] - b[1]) / 2.0]);
    Ok(json!({
        "image": { "mimeType": "image/png", "data": kentos_sheet::template::base64_encode(&image.png) },
        "width": image.width,
        "height": image.height,
        "bbox": shown,
        "scale": plotted.scale,
        "center": center,
        "pixelsPerUnit": 1_000.0 / plotted.scale / 25.4 * f64::from(dpi),
    }))
}

/// `extents`: the box of everything that prints, `[minX, minY, maxX, maxY]`; null for an empty drawing.
pub fn extents(doc: &Document) -> Value {
    json!({ "bbox": kentos_plot::model_plot::extents(doc) })
}
