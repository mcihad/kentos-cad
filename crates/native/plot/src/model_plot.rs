//! The drawing on paper without a sheet of the project (docs/adr/9508): Yazdır from the model, and `file.export.pdf`
//! with `model`. A copy of the drawing gets a book of one page with one viewport on the part asked for, and the
//! sheets' own writer ([`crate::book`]) prints it: line weights, line types, hatches, texts and annotative objects
//! come out as a sheet's viewport draws them. The drawing itself keeps its book as it is.

use kentos_contracts::{ModelPlot, ModelPlotted, PaperScaleRatio};
use kentos_domain::Document;
use kentos_native_application::sheets_fit::extent_of;
use kentos_sheet::kinds::{GroundPoint, ItemKind, default_kind};
use kentos_sheet::model::{Item, Orientation, Paper, Sheet, SheetBook};
use kentos_sheet::pdf::ViewportContent;
use kentos_sheet::plot_profile::{
    PlotColor, PlotProfile, PlotStyle, StyleEntry, StyleKey, TableKind,
};
use kentos_sheet::print_setup::{AppliedPageSetup, PlotSettings};
use kentos_sheet::units::{Margins, RectUm, Um};
use resvg::tiny_skia::Pixmap;

use crate::book::{BookPdf, Drawn, PlotError, prepare_captured};
use crate::provenance::Capture;

/// The page's id in the copy's book.
pub const PAGE: &str = "model";
/// No object on a shown, printed layer.
pub const NOTHING: &str = "nothing_to_plot";
/// The window's corners are not finite or it has no width or height.
pub const BAD_WINDOW: &str = "bad_plot_window";
pub const BAD_PAPER: &str = "bad_plot_paper";
pub const BAD_MARGIN: &str = "bad_plot_margin";
pub const BAD_SCALE: &str = "bad_plot_scale";

/// The margin a page gets when none is said, millimetres.
pub const MARGIN_MM: f64 = 10.0;
/// The black profile's id and its one style.
const BLACK: &str = "siyah";
/// A part with no width or no height (one horizontal line) is taken this wide, metres.
const LEAST: f64 = 0.001;

/// The papers a page may have, by the table's ids, with their names.
pub fn papers() -> Vec<(&'static str, String)> {
    Paper::STANDARD
        .iter()
        .map(|p| {
            let name = kentos_sheet::paper::paper_sizes()
                .iter()
                .find(|s| s.id == *p)
                .map_or_else(|| p.id().to_uppercase(), |s| s.name.clone());
            (p.id(), name)
        })
        .collect()
}

/// The box of the objects that print: on layers that are shown, not frozen and not marked as not printed.
pub fn extents(doc: &Document) -> Option<[f64; 4]> {
    let tree = doc.layers();
    let printed: std::collections::HashSet<&str> = tree
        .leaves()
        .into_iter()
        .map(|l| l.id.as_str())
        .filter(|id| tree.is_visible(id) && !tree.is_frozen(id) && tree.printed(id))
        .collect();
    // What a temporary isolation hides prints: it is the screen's, as in a sheet's viewports.
    extent_of(
        doc,
        doc.entities()
            .filter(|e| printed.contains(e.base().layer_id.as_str())),
    )
}

/// A page worked out: the copy with its one-page book, and what the page is.
pub struct Page {
    pub doc: Document,
    pub plotted: ModelPlotted,
}

fn refused(code: &str, message: impl Into<String>) -> PlotError {
    PlotError::new(code, message)
}

/// The part printed as `[min x, min y, max x, max y]`.
fn part(doc: &Document, plot: &ModelPlot) -> Result<[f64; 4], PlotError> {
    let Some(w) = plot.window else {
        return extents(doc).ok_or_else(|| {
            refused(
                NOTHING,
                "Görünen ve basılan katmanlarda yazdırılacak nesne yok.",
            )
        });
    };
    let b = [
        w.a.x.min(w.b.x),
        w.a.y.min(w.b.y),
        w.a.x.max(w.b.x),
        w.a.y.max(w.b.y),
    ];
    if !b.iter().all(|v| v.is_finite()) || b[2] - b[0] <= 0.0 || b[3] - b[1] <= 0.0 {
        return Err(refused(
            BAD_WINDOW,
            "Yazdırma penceresinin köşeleri sayı olmalı; eni ve boyu sıfırdan büyük olmalı.",
        ));
    }
    Ok(b)
}

/// The denominator at which `w` × `h` metres just fit `width` × `height` of paper.
fn fitting(w: f64, h: f64, width: Um, height: Um) -> f64 {
    let metres = |um: Um| f64::from(um) / 1e6;
    (w / metres(width)).max(h / metres(height))
}

/// The drawing ready to print: its copy with a book of the one page.
pub fn page(doc: &Document, plot: &ModelPlot) -> Result<Page, PlotError> {
    let b = part(doc, plot)?;
    let (w, h) = ((b[2] - b[0]).max(LEAST), (b[3] - b[1]).max(LEAST));
    let paper = match plot.paper.as_deref() {
        None => Paper::A4,
        Some(id) => *Paper::STANDARD
            .iter()
            .find(|p| p.id().eq_ignore_ascii_case(id.trim()))
            .ok_or_else(|| {
                refused(
                    BAD_PAPER,
                    format!("“{id}” kâğıdı yok; A0–A5 ya da B0–B4 verin."),
                )
            })?,
    };
    let margin = plot.margin.unwrap_or(MARGIN_MM);
    let laid = |landscape: bool| {
        let turn = if landscape {
            Orientation::Landscape
        } else {
            Orientation::Portrait
        };
        let mut page = kentos_sheet::paper::standard_page(paper, turn)
            .ok_or_else(|| refused(BAD_PAPER, "Kâğıdın boyu tabloda yok."))?;
        let short = f64::from(page.size.width.min(page.size.height)) / 1000.0;
        if !margin.is_finite() || margin < 0.0 || margin * 2.0 >= short {
            return Err(refused(
                BAD_MARGIN,
                format!(
                    "Kenar boşluğu 0 ile kâğıdın yarısı ({} mm) arasında olmalı.",
                    short / 2.0
                ),
            ));
        }
        let m = kentos_sheet::units::round_um(margin * 1000.0);
        page.margins = Margins {
            top: m,
            right: m,
            bottom: m,
            left: m,
        };
        Ok(page)
    };
    let page = match plot.landscape {
        Some(landscape) => laid(landscape)?,
        None => {
            let (upright, side) = (laid(false)?, laid(true)?);
            let fit = |p: &kentos_sheet::model::Page| {
                let r = p.margin_rect();
                fitting(w, h, r.width, r.height)
            };
            if fit(&side) < fit(&upright) {
                side
            } else {
                upright
            }
        }
    };
    let area = page.margin_rect();
    let fit = fitting(w, h, area.width, area.height);
    let scale = plot.scale.unwrap_or(fit);
    if !PaperScaleRatio::valid_denominator(scale) || scale > 1e6 {
        return Err(refused(
            BAD_SCALE,
            "Ölçeğin paydası sıfırdan büyük ve en çok 1 000 000 olmalı.",
        ));
    }
    let book = SheetBook {
        sheets: vec![sheet(doc, plot, page.clone(), area, b, [w, h], scale)?],
        ..SheetBook::default()
    };
    let mut copy = doc.reading_copy();
    copy.set_sheets(
        kentos_sheet::project::project_sheets(&book, |_| None)
            .map_err(|e| PlotError::new(&e.code, e.message))?,
    )
    .map_err(|e| PlotError::new("book_unreadable", e))?;
    Ok(Page {
        doc: copy,
        plotted: ModelPlotted {
            paper: paper.id().to_owned(),
            landscape: page.orientation == Orientation::Landscape,
            scale,
            // The fit is the scale's own bound: a scale typed from it is not turned down by its last digit.
            fits: fit <= scale * (1.0 + 1e-9),
        },
    })
}

/// The page's sheet: one viewport, as large as the part comes out, in the middle of `area`.
fn sheet(
    doc: &Document,
    plot: &ModelPlot,
    page: kentos_sheet::model::Page,
    area: RectUm,
    b: [f64; 4],
    [w, h]: [f64; 2],
    scale: f64,
) -> Result<Sheet, PlotError> {
    // A window prints what is inside it alone; the whole drawing takes the whole printable area, so a line on its
    // edge keeps its full weight.
    let side = |metres: f64, most: Um| {
        if plot.window.is_none() {
            return most;
        }
        kentos_sheet::units::round_um((metres / scale * 1e6).min(f64::from(most))).max(1)
    };
    let (width, height) = (side(w, area.width), side(h, area.height));
    let frame = RectUm {
        left: area.left + (area.width - width) / 2,
        top: area.top + (area.height - height) / 2,
        width,
        height,
    };
    let Some(ItemKind::Viewport(mut view)) = default_kind("viewport") else {
        return Err(PlotError::new("book_unreadable", "Görünüm penceresi yok."));
    };
    view.view.center = Some(GroundPoint {
        x: b[0] + (b[2] - b[0]) / 2.0,
        y: b[1] + (b[3] - b[1]) / 2.0,
    });
    view.view.scale = scale.round().max(1.0) as u32;
    view.view.ratio = Some(PaperScaleRatio {
        paper: 1.0,
        model: scale,
    });
    view.frame_plot = false;
    let plot = plot.monochrome.then(|| {
        let profile = black();
        AppliedPageSetup {
            source: None,
            settings: PlotSettings {
                profile: Some(profile.id.clone()),
                profile_snapshot: Some(profile),
                ..PlotSettings::default()
            },
        }
    });
    let sheet = serde_json::json!({ "id": PAGE, "name": doc.name(), "page": page });
    let mut sheet: Sheet = serde_json::from_value(sheet)
        .map_err(|e| PlotError::new("book_unreadable", e.to_string()))?;
    sheet.plot = plot;
    sheet.items = vec![Item::new(
        "model-view",
        "Model",
        frame,
        ItemKind::Viewport(view),
    )];
    Ok(sheet)
}

/// Every colour black, all else as drawn.
fn black() -> PlotProfile {
    PlotProfile {
        id: BLACK.to_owned(),
        name: "Siyah".to_owned(),
        kind: TableKind::Named,
        entries: vec![StyleEntry {
            key: StyleKey::Named {
                name: BLACK.to_owned(),
            },
            style: PlotStyle {
                color: PlotColor::Black,
                ..PlotStyle::object()
            },
        }],
        assignments: Vec::new(),
        default_style: Some(BLACK.to_owned()),
        source: None,
    }
}

/// The page as a PDF.
pub fn pdf(
    doc: &Document,
    plot: &ModelPlot,
    user: &str,
    date: &str,
    drawing: Option<&str>,
) -> Result<(BookPdf, ModelPlotted), PlotError> {
    let page = page(doc, plot)?;
    let mut made = crate::book::book_pdf_at(&page.doc, &[PAGE.to_owned()], user, date, drawing)?;
    made.sheets.clear();
    Ok((made, page.plotted))
}

/// A picture of the page: its dots as red, green, blue, opaque, and the same as a PNG.
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub png: Vec<u8>,
}

/// The page as a picture `dpi` fine: the window's preview, the PDF's own drawing. The drawing is painted at the
/// picture's own fineness and put on the page dot for dot (docs/adr/9522 §6): through the sheets' preview it was
/// painted at the print's 300 dpi, written as a file, read again and scaled down.
pub fn picture(
    doc: &Document,
    plot: &ModelPlot,
    drawing: Option<&str>,
    dpi: u16,
) -> Result<(Picture, ModelPlotted), PlotError> {
    if !(36..=1200).contains(&dpi) {
        return Err(PlotError::new("bad_dpi", "Çözünürlük 36–1200 dpi olmalı."));
    }
    let page = page(doc, plot)?;
    let captured = Capture::new(&page.doc, "", "", drawing)?;
    let (book, inputs, _, _) =
        prepare_captured(&captured, &[PAGE.into()], Drawn::PaintedAt(dpi), None)?;
    let size = book
        .sheet(PAGE)
        .map(|s| s.page.size)
        .ok_or_else(|| PlotError::new("book_unreadable", "Pafta yok."))?;
    let dots = |um: Um| (f64::from(um) * f64::from(dpi) / 25_400.0).ceil().max(1.0) as u32;
    let (width, height) = (dots(size.width), dots(size.height));
    if width > 16_384 || height > 16_384 || u64::from(width) * u64::from(height) > 120_000_000 {
        return Err(PlotError::new(
            "page_too_large",
            "Resim 16384 piksel/120 MP sınırını aşıyor; çözünürlüğü düşürün.",
        ));
    }
    let mut rgba = vec![255; width as usize * height as usize * 4];
    for viewport in inputs.viewports {
        let ViewportContent::Raster(painted) = viewport.content else {
            continue;
        };
        let part = Pixmap::decode_png(&painted.png)
            .map_err(|e| PlotError::new("preview_unwritable", e.to_string()))?;
        // The page's one viewport stands in its middle.
        let (left, top) = (
            width.saturating_sub(part.width()) / 2,
            height.saturating_sub(part.height()) / 2,
        );
        let wide = part.width().min(width) as usize;
        let lines = part.pixels().chunks_exact(part.width() as usize);
        for (y, line) in lines.take(height as usize).enumerate() {
            let start = ((top as usize + y) * width as usize + left as usize) * 4;
            let out = rgba[start..start + wide * 4].as_chunks_mut::<4>().0;
            for (dot, p) in out.iter_mut().zip(line) {
                // The colours come multiplied by how much they cover; the paper's white shows through the rest.
                let paper = 255 - p.alpha();
                *dot = [p.red() + paper, p.green() + paper, p.blue() + paper, 255];
            }
        }
    }
    let png = crate::raster::png_at(&rgba, width, height, Some(dpi))
        .map_err(|e| PlotError::new("preview_unwritable", e))?;
    let made = Picture {
        width,
        height,
        rgba,
        png,
    };
    Ok((made, page.plotted))
}
