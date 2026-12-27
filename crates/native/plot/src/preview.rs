//! Window-free print preview: the PDF's scene, profiles, physical transform and bundled faces.
use crate::book::{Drawn, PlotError};
use kentos_domain::Document;
use kentos_sheet::{
    display::{self, Prim},
    pdf::ViewportContent,
    svg::{AssetHref, SvgOptions, ViewportImage},
    template::base64_encode,
};

pub struct PageImage {
    pub svg: String,
    pub png: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub source: kentos_contracts::SheetPublishPin,
    pub provenance: serde_json::Value,
}

/// A single printed page; raster memory is bounded, never silently reduced in resolution.
pub fn page(
    doc: &Document,
    sheet: &str,
    user: &str,
    date: &str,
    drawing: Option<&str>,
    dpi: u16,
) -> Result<PageImage, PlotError> {
    let captured = crate::provenance::Capture::new(doc, user, date, drawing)?;
    page_captured(&captured, sheet, dpi)
}
/// A screen preview and an exported image use the exact same captured model/resources as PDF.
pub fn page_captured(
    captured: &crate::provenance::Capture,
    sheet: &str,
    dpi: u16,
) -> Result<PageImage, PlotError> {
    if !(36..=1200).contains(&dpi) {
        return Err(PlotError::new("bad_dpi", "Çözünürlük 36–1200 dpi olmalı."));
    }
    let (book, inputs, _, _) =
        crate::book::prepare_captured(captured, &[sheet.into()], Drawn::Painted, None)?;
    let list = display::display_list(&book, sheet, &inputs.render)
        .map_err(|e| PlotError::new(&e.code, e.message))?;
    let mut options = SvgOptions {
        placeholders: true,
        ..Default::default()
    };
    for viewport in inputs.viewports {
        if let ViewportContent::Raster(r) = viewport.content {
            options.viewports.push(ViewportImage {
                item: viewport.item,
                href: format!("data:image/png;base64,{}", base64_encode(&r.png)),
            });
        }
    }
    for mut a in inputs.assets {
        if !a.data.starts_with(b"\x89PNG") && !a.data.starts_with(&[0xff, 0xd8]) {
            a.data = crate::svg_source::prepare(&a.data)
                .map_err(|e| PlotError::new("plot_asset_unreadable", e))?;
        }
        let mime = if a.data.starts_with(&[0xff, 0xd8]) {
            "image/jpeg"
        } else if a.data.starts_with(b"\x89PNG") {
            "image/png"
        } else {
            "image/svg+xml"
        };
        options.assets.push(AssetHref {
            sha256: a.sha256,
            href: format!("data:{mime};base64,{}", base64_encode(&a.data)),
        });
    }
    let plan = kentos_sheet::print_setup::plan_for(&book, sheet)
        .map_err(|e| PlotError::new(&e.code, e.message))?;
    let mut svg = kentos_sheet::svg::to_svg_plotted(&list, &options, plan.as_ref());
    // usvg 0.45 consumes SVG 1.1 image references. Keep external SVG portable too.
    svg = svg
        .replace(
            "xmlns=\"http://www.w3.org/2000/svg\"",
            "xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\"",
        )
        .replace(" href=\"", " xlink:href=\"");
    // SVG remains portable outside KentOS; the rasterizer also loads these exact faces directly.
    let mut fonts = String::from("<style>");
    for (bytes, (font, weight, italic)) in crate::fonts::bundled_faces() {
        if !list
            .prims
            .iter()
            .any(|p| matches!(p,Prim::Text(t) if t.font==font))
        {
            continue;
        }
        let family = kentos_sheet::svg::css_family(font)
            .split(',')
            .next()
            .unwrap_or("Barlow");
        fonts.push_str(&format!("@font-face{{font-family:{family};font-weight:{weight};font-style:{};src:url(data:font/ttf;base64,{})}}",if italic {"italic"} else {"normal"},base64_encode(bytes)));
    }
    fonts.push_str("</style>");
    if let Some(i) = svg.find("<rect") {
        svg.insert_str(i, &fonts);
    }
    let provenance = captured.metadata()?;
    let source_json = serde_json::to_string(&provenance)
        .map_err(|e| PlotError::new("preview_unwritable", e.to_string()))?;
    let escaped = kentos_codec::xml::escape(&source_json);
    if let Some(at) = svg.find("<rect") {
        svg.insert_str(
            at,
            &format!("<metadata id=\"kentos-source\">{escaped}</metadata>"),
        );
    }
    let width = (f64::from(list.size.width) * f64::from(dpi) / 25400.)
        .ceil()
        .max(1.) as u32;
    let height = (f64::from(list.size.height) * f64::from(dpi) / 25400.)
        .ceil()
        .max(1.) as u32;
    if width > 16384 || height > 16384 || u64::from(width) * u64::from(height) > 120_000_000 {
        return Err(PlotError::new(
            "page_too_large",
            "Pafta 16384 piksel/120 MP sınırını aşıyor; çözünürlüğü düşürün.",
        ));
    }
    let mut db = resvg::usvg::fontdb::Database::new();
    for (bytes, _) in crate::fonts::bundled_faces() {
        db.load_font_data(bytes.to_vec());
    }
    let opts = resvg::usvg::Options {
        font_family: "Barlow".into(),
        fontdb: std::sync::Arc::new(db),
        image_href_resolver: resvg::usvg::ImageHrefResolver {
            resolve_string: Box::new(|_, _| None),
            ..Default::default()
        },
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_data(svg.as_bytes(), &opts)
        .map_err(|e| PlotError::new("preview_unwritable", e.to_string()))?;
    let mut pix = resvg::tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| PlotError::new("preview_unwritable", "Önizleme için bellek ayrılamadı."))?;
    let size = tree.size();
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(
            width as f32 / size.width(),
            height as f32 / size.height(),
        ),
        &mut pix.as_mut(),
    );
    let rgba = pix
        .pixels()
        .iter()
        .flat_map(|p| {
            let p = p.demultiply();
            [p.red(), p.green(), p.blue(), p.alpha()]
        })
        .collect::<Vec<_>>();
    let png = crate::raster::png_with_source(&rgba, width, height, Some(dpi), Some(&source_json))
        .map_err(|e| PlotError::new("preview_unwritable", e))?;
    Ok(PageImage {
        source: captured.pin().clone(),
        provenance,
        svg,
        png,
        width,
        height,
        rgba,
    })
}
