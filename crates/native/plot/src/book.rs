//! The project's sheet book as a PDF without a window (docs/adr/0252 §3):
//! what the headless host (Python, MCP) writes for `export_pdf`, as the
//! desktop's Dışa aktar › PDF writes it — the sheets' display lists with the
//! same inputs (the project, its system, the coordinate lists and legends
//! of [`crate::inputs`]), each placed viewport as the shown layers'
//! paths at its scale ([`crate::viewports`]), the drawing's faces.
//!
//! Viewport text is laid out by the shared spatial/paragraph engine with bundled faces.
//! Rich viewport styles use the native CPU twin of the GPU shaders; SVG assets use
//! the bundled-font SVG rasterizer. Missing image sources fail the whole export.

use kentos_contracts::ProjectSettings;
use kentos_domain::Document;
use kentos_native_style::library::{Source, StyleLibrary};
use kentos_scene_query::Spatial;
use kentos_sheet::display::{self, Prim, ProjectInfo, RenderInputs, RenderMode};
use kentos_sheet::model::SheetBook;
use kentos_sheet::pdf::{PdfAsset, PdfInputs, PdfOptions, PdfViewport};
use kentos_sheet::preflight::Finding;
use kentos_sheet::profile::Capabilities;
use kentos_sheet::project::read_project_sheets;

use crate::inputs::sheet_data;
use crate::viewports::ViewportSource;

/// A PDF of the book, the sheets it holds in order, and what it writes
/// differently from the window's.
#[derive(Debug)]
pub struct BookPdf {
    pub bytes: Vec<u8>,
    /// The sheets written, a page each, by id.
    pub sheets: Vec<String>,
    /// The shared core's preflight findings.
    pub findings: Vec<Finding>,
    /// Findings retain page ownership, including a shared master item on several pages.
    pub sheet_findings: Vec<(String, Finding)>,
    /// Rasterization choices, target resolution and explicit resource limits.
    pub notes: Vec<String>,
    /// What each page paints and its content digest, in page order (docs/adr/1090 §4).
    pub pages: Vec<kentos_sheet::pdf::PageAudit>,
}

/// Why a book PDF was not written: a code a program decides by and the words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlotError {
    pub code: String,
    pub message: String,
}

impl PlotError {
    pub(crate) fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            message: message.into(),
        }
    }
}

/// The project's system as the sheet's title block names it; none for a local project.
pub(crate) fn crs_name(settings: &ProjectSettings) -> Option<String> {
    if !settings.has_system() {
        return None;
    }
    Some(match &settings.custom_crs {
        Some(d) if settings.srid == kentos_project::crs::LOCAL_SRID => d.name.clone(),
        _ => kentos_project::crs::system(settings.srid)
            .map_or_else(|| format!("EPSG:{}", settings.srid), |s| s.name.clone()),
    })
}

/// The style library a drawing's viewports are built with: the system's symbols and the project's own.
pub fn library_of(doc: &Document) -> StyleLibrary {
    let mut library = kentos_native_style::system::library();
    let own = doc.styles();
    library.load(Source::Project, &own.items, &own.categories);
    library
}

/// What every sheet is drawn with besides its own data: the project, its system, the date and
/// the user the title block writes (`date` as `2026-10-13`).
pub fn base_inputs(doc: &Document, user: &str, date: &str) -> RenderInputs {
    let settings = doc.settings();
    let name = crs_name(settings);
    let facts = kentos_project::facts::coordinate_facts(settings);
    RenderInputs {
        mode: RenderMode::Export,
        named_views: settings.drawn_views(),
        project: ProjectInfo {
            name: doc.name().to_owned(),
            user: user.to_owned(),
            date: date.to_owned(),
            crs_name: name.unwrap_or_default(),
            datum: facts.datum,
            ellipsoid: facts.ellipsoid,
            projection: facts.projection,
            heights: facts.heights,
            epsg: facts.epsg,
            // The drawing's own variables, read after the book's, and what the drawing says of
            // itself for a title block (docs/adr/8037).
            variables: crate::inputs::drawing_variables(doc),
        },
        capabilities: Capabilities {
            georeferenced: settings.has_system(),
            plot_scale: Some(settings.plot_scale.round())
                .filter(|s| *s >= 1.0)
                .map(|s| s as u32),
            // Nothing is added to a sheet here.
            frozen_layers: Vec::new(),
        },
        ..RenderInputs::default()
    }
}

/// Today as the title block writes it (`2026-10-13`), from the system clock (UTC).
pub fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // A day number since 1970-01-01 as a civil date (H. Hinnant's algorithm).
    let z = i64::try_from(secs / 86_400).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Which copy of the drawing a viewport draws: its scale's and its annotation scale's bits, and the level whose plan shows
/// the stairs under it from above with whether it shows the level below too.
type ScaledKey = (
    u64,
    u64,
    Option<(String, bool)>,
    Option<kentos_commands::WallDetail>,
    Vec<kentos_commands::OptionChoice>,
    // A viewport showing a phase other than the drawing's (docs/adr/8039 §2): its walls joined and cut as it stands; the
    // view's name.
    Option<&'static str>,
);

/// How a page's viewports are drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Drawn {
    /// As the PDF has them: lines and letters, painted only where it cannot write them.
    Written,
    /// Painted at the sheet's own fineness: a sheet's preview.
    Painted,
    /// Painted this many dots to the inch: a picture that goes on its page dot for dot.
    PaintedAt(u16),
}

/// Draws the viewports of a book's pages as vectors (the book PDF's): each viewport of a display
/// list its content at its scale, what could not be said told in `finish`.
pub(crate) struct ViewportDrawer<'a> {
    doc: &'a Document,
    spatial: &'a Spatial,
    library: &'a StyleLibrary,
    /// The drawing as the viewports at a scale draw it (docs/adr/0323 §2): a copy per scale where an annotative
    /// object draws otherwise there; per scale and level where the level's plan shows the stairs under it from above
    /// (docs/adr/0724 §4).
    annotative: bool,
    scaled: std::collections::HashMap<ScaledKey, Option<(Document, Spatial)>>,
    pub(crate) notes: Vec<String>,
    errors: Vec<String>,
    pub(crate) drawing: Option<String>,
    pub(crate) drawn: Drawn,
    pub(crate) sources: Option<std::sync::Arc<crate::source_images::SourceImages>>,
    /// Inspect the exact prepared source without producing any viewport pixels.
    line_type_check: Option<Result<Vec<String>, String>>,
}

impl<'a> ViewportDrawer<'a> {
    pub(crate) fn new(doc: &'a Document, spatial: &'a Spatial, library: &'a StyleLibrary) -> Self {
        Self {
            doc,
            spatial,
            library,
            annotative: doc.has_annotative(),
            scaled: std::collections::HashMap::new(),
            notes: Vec::new(),
            errors: Vec::new(),
            drawing: None,
            drawn: Drawn::Written,
            sources: None,
            line_type_check: None,
        }
    }

    pub(crate) fn inspect_line_types(
        &mut self,
        book: &SheetBook,
        m: &kentos_sheet::display::ViewportPrim,
        sheet: &str,
    ) -> Result<Vec<String>, String> {
        self.line_type_check = Some(Ok(Vec::new()));
        let _ = self.draw(book, m, sheet);
        self.line_type_check
            .take()
            .unwrap_or_else(|| Ok(Vec::new()))
    }

    /// One viewport's content, or none for a viewport with no ground (an unplaced one).
    pub(crate) fn draw(
        &mut self,
        book: &SheetBook,
        m: &kentos_sheet::display::ViewportPrim,
        sheet: &str,
    ) -> Option<PdfViewport> {
        let doc = self.doc;
        let extent = m.extent?;
        let center = m.view.center?;
        let origin = kentos_geometry_core::Vec2::new(center.x, center.y);
        let at = m.view.scale.max(1e-6);
        let annotation = m.view.annotation_denominator();
        // A level's plan showing the stairs under it from above (docs/adr/0724 §4) or the slabs over it dashed
        // (docs/adr/8012, step 3) wants a store of its own.
        let upper = m
            .level
            .as_ref()
            .filter(|l| crate::layers::shows_from_above(doc, l));
        // A viewport showing a phase other than the drawing's (docs/adr/0774 §3) joins and cuts its walls as that phase
        // stands (docs/adr/8039 §2): a new door in an existing wall is no hole in the existing plan.
        let drawn = doc
            .settings()
            .arch
            .as_ref()
            .and_then(|a| a.phase_view)
            .unwrap_or_default();
        let phased = m.phase.filter(|v| *v != drawn);
        let key = (
            at.to_bits(),
            annotation.to_bits(),
            upper.map(|l| (l.id.clone(), l.below)),
            // A linked view's own wall detail (docs/adr/0781 §1).
            m.wall_detail,
            // A linked view's design options (docs/adr/0788 §3): their walls join, the primaries' do not.
            m.options.to_vec(),
            phased.map(kentos_contracts::PhaseView::name),
        );
        // Walls at a detail other than the drawing's (docs/adr/0339 §4) want a copy of their own too.
        let walls = Spatial::walls_differ_with(doc, at, m.wall_detail);
        let options = !m.options.is_empty();
        let copied = walls || upper.is_some() || options || phased.is_some();
        if (self.annotative || copied) && !self.scaled.contains_key(&key) {
            let copy = self
                .annotative
                .then(|| doc.at_scale(annotation))
                .flatten()
                .or_else(|| copied.then(|| doc.reading_copy()))
                .map(|copy| match phased {
                    Some(view) => copy.with_phase_view(view),
                    None => copy,
                });
            let copy = copy.map(|copy| {
                let mut spatial = Spatial::new();
                spatial.ignore_object_isolation();
                spatial.set_wall_scale(Some(at));
                spatial.set_wall_detail(m.wall_detail);
                spatial.set_option_view(m.options.to_vec());
                spatial.reload(&copy);
                if let Some(l) = upper {
                    spatial.set_level_view(&copy, crate::layers::level_view(l), Some(l.id.clone()));
                }
                (copy, spatial)
            });
            self.scaled.insert(key.clone(), copy);
        }
        let own;
        let src = match self.scaled.get(&key) {
            Some(Some((copy, spatial))) => {
                own = ViewportSource {
                    level: m.level.as_ref(),
                    phase: m.phase,
                    ceiling: m.ceiling,
                    hidden: &m.hidden,
                    pens: &m.pens,
                    mono: m.mono,
                    options: &m.options,
                    doc: copy,
                    store: spatial.store(),
                    library: self.library,
                    origin,
                };
                &own
            }
            _ => &ViewportSource {
                level: m.level.as_ref(),
                phase: m.phase,
                ceiling: m.ceiling,
                hidden: &m.hidden,
                pens: &m.pens,
                mono: m.mono,
                options: &m.options,
                doc,
                store: self.spatial.store(),
                library: self.library,
                origin,
            },
        };
        if self.line_type_check.is_some() {
            self.line_type_check = Some(crate::viewports::line_type_losses(src, m));
            return None;
        }
        let label_spatial = match self.scaled.get(&key) {
            Some(Some((_, spatial))) => spatial,
            _ => self.spatial,
        };
        let labels = crate::labels::viewport_labels(src.doc, label_spatial, m);
        let vector = if self.drawn != Drawn::Written {
            Err(Vec::new())
        } else {
            crate::viewports::vector_content_clipped(
                src,
                &m.layers,
                &m.layer_overrides,
                m.view.scale,
                extent,
                &labels,
                kentos_sheet::plot_profile::for_sheet(book, sheet)
                    .ok()
                    .flatten(),
                crate::viewports::ground_clip(m).as_deref(),
            )
        };
        let content = match vector {
            Ok(content) => content,
            Err(unsupported) => {
                let dpi = match self.drawn {
                    Drawn::PaintedAt(dpi) => dpi,
                    _ => book.sheet(sheet).map_or(300, |s| s.export.dpi),
                };
                match crate::raster::viewport(
                    src,
                    m,
                    &labels,
                    dpi,
                    self.drawing.as_deref(),
                    kentos_sheet::plot_profile::for_sheet(book, sheet)
                        .ok()
                        .flatten(),
                    self.sources.clone(),
                ) {
                    Ok(png) => {
                        self.notes.push(format!("“{}” görünüm penceresi {} dpi hedefiyle resim olarak yazıldı (en çok 8192 px/32 MP): {}.",book.item(&m.item).map_or(m.item.as_str(),|i|i.name.as_str()),dpi,
                            unsupported.iter().map(|(name,why)|format!("{name} ({})",why.join(", "))).collect::<Vec<_>>().join("; ")));
                        kentos_sheet::pdf::ViewportContent::Raster(png)
                    }
                    Err(e) => {
                        self.errors.push(e);
                        return None;
                    }
                }
            }
        };
        Some(PdfViewport {
            sheet: None,
            item: m.item.clone(),
            content,
        })
    }

    /// What the headless host leaves out, said once.
    pub(crate) fn finish(self) -> Result<Vec<String>, PlotError> {
        if !self.errors.is_empty() {
            return Err(PlotError::new(
                "plot_asset_unreadable",
                self.errors.join(" "),
            ));
        }
        Ok(self.notes)
    }
}

/// The book's chosen sheets (none: all, in the book's order) as a PDF of the drawing `doc`.
pub fn book_pdf(
    doc: &Document,
    sheets: &[String],
    user: &str,
    date: &str,
) -> Result<BookPdf, PlotError> {
    book_pdf_at(doc, sheets, user, date, None)
}

/// As book_pdf, with the drawing's file for linked image resolution.
pub fn book_pdf_at(
    doc: &Document,
    sheets: &[String],
    user: &str,
    date: &str,
    drawing: Option<&str>,
) -> Result<BookPdf, PlotError> {
    book_pdf_options(doc, sheets, user, date, drawing, None)
}

/// Every native host uses this preparation and writer; options change selection/presentation only.
pub fn book_pdf_options(
    doc: &Document,
    sheets: &[String],
    user: &str,
    date: &str,
    drawing: Option<&str>,
    options: Option<kentos_sheet::pdf::PdfOptions>,
) -> Result<BookPdf, PlotError> {
    book_pdf_controlled(doc, sheets, user, date, drawing, options, None)
}

/// A cancellable batch uses the same scene and writer; progress advances at page boundaries.
pub fn book_pdf_controlled(
    doc: &Document,
    sheets: &[String],
    user: &str,
    date: &str,
    drawing: Option<&str>,
    options: Option<kentos_sheet::pdf::PdfOptions>,
    progress: Option<&kentos_native_application::jobs::Progress>,
) -> Result<BookPdf, PlotError> {
    check_stop(progress)?;
    let captured = crate::provenance::Capture::new(doc, user, date, drawing)?;
    check_stop(progress)?;
    book_pdf_captured(&captured, sheets, options, progress)
}
/// Reuse one immutable source/context/resource set over a whole publication batch.
pub fn book_pdf_captured(
    captured: &crate::provenance::Capture,
    sheets: &[String],
    options: Option<kentos_sheet::pdf::PdfOptions>,
    progress: Option<&kentos_native_application::jobs::Progress>,
) -> Result<BookPdf, PlotError> {
    let doc = &captured.doc;
    let drawing = captured.drawing.as_deref();
    let (book, mut inputs, defaults, notes) =
        prepare_captured(captured, sheets, Drawn::Written, progress)?;
    inputs.keywords = Some(captured.keywords()?);
    let options = options.unwrap_or(defaults);
    crate::images::svg_assets(
        &book,
        &mut inputs,
        &options,
        book.sheets
            .iter()
            .map(|s| s.export.dpi)
            .max()
            .unwrap_or(300),
    )
    .map_err(|e| PlotError::new("plot_asset_unreadable", e))?;
    check_stop(progress)?;
    let (bytes, pages) = kentos_sheet::pdf::to_pdf_audited(&book, &inputs, &options)
        .map_err(|e| PlotError::new(&e.code, e.message))?;
    check_stop(progress)?;
    let mut findings = kentos_sheet::pdf::findings(&book, &inputs, &options)
        .map_err(|e| PlotError::new(&e.code, e.message))?;
    let mut sheet_findings = Vec::new();
    for id in &options.sheets {
        let page = kentos_sheet::pdf::PdfOptions {
            sheets: vec![id.clone()],
            ..options.clone()
        };
        let mut own = kentos_sheet::pdf::findings(&book, &inputs, &page)
            .map_err(|e| PlotError::new(&e.code, e.message))?;
        for finding in crate::preflight::inspect_captured(
            doc,
            &book,
            id,
            &inputs.render,
            drawing,
            Some(captured.images.clone()),
        )? {
            if finding.code != "svg_not_in_pdf"
                && !own.iter().any(|f| {
                    f.code == finding.code
                        && f.item == finding.item
                        && f.severity == finding.severity
                })
            {
                own.push(finding);
            }
        }
        own.extend(crate::preflight::raster_resolution(&book, &inputs, id)?);
        for finding in own {
            if !findings.iter().any(|f| {
                f.code == finding.code && f.item == finding.item && f.severity == finding.severity
            }) {
                findings.push(finding.clone());
            }
            sheet_findings.push((id.clone(), finding));
        }
    }
    Ok(BookPdf {
        bytes,
        sheets: options.sheets,
        findings,
        sheet_findings,
        notes,
        pages,
    })
}

pub(crate) fn prepare_captured(
    captured: &crate::provenance::Capture,
    sheets: &[String],
    drawn: Drawn,
    progress: Option<&kentos_native_application::jobs::Progress>,
) -> Result<(SheetBook, PdfInputs, PdfOptions, Vec<String>), PlotError> {
    let doc = &captured.doc;
    let drawing = captured.drawing.as_deref();
    let user = &captured.user;
    let date = &captured.date;
    let sources = Some(captured.images.clone());
    check_stop(progress)?;
    let Some(kept) = doc.sheets() else {
        return Err(PlotError::new(
            "no_sheets",
            "Projede pafta yok: önce bir pafta ekleyin (cad.sheets.edit ya da Pafta kipi).",
        ));
    };
    let (book, pictures): (SheetBook, _) =
        read_project_sheets(kept).map_err(|e| PlotError::new(&e.code, e.message))?;
    let chosen: Vec<String> = if sheets.is_empty() {
        book.sheets.iter().map(|s| s.id.clone()).collect()
    } else {
        sheets.to_vec()
    };
    let mut spatial = Spatial::new();
    spatial.ignore_object_isolation();
    spatial.reload(doc);
    let library = library_of(doc);
    let mut render = base_inputs(doc, user, date);
    for id in &chosen {
        check_stop(progress)?;
        let findings =
            crate::preflight::inspect_captured(doc, &book, id, &render, drawing, sources.clone())?;
        if let Some(f) = findings.iter().find(|f| {
            matches!(
                f.code.as_str(),
                "missing_named_view" | "bad_scale" | "bad_value" | "plot_provider_unsupported" | "linetype_unsupported"
                    | "text_field_stale" | "text_field_unverified" | "viewport_text_unsupported"
                    | "text_layout_unsupported" | "text_shx_unsupported" | "table_field_stale" | "table_field_unverified"
                    | "table_field_source_stale" | "table_field_source_unverified"
                    | "block_field_unverified" | "block_text_field_stale" | "block_text_field_unverified" | "block_text_layout_unsupported"
                    | "block_table_field_stale" | "block_table_field_unverified"
                    | "block_table_field_source_stale" | "block_table_field_source_unverified"
                    // A drawing not up to date on a viewport: not delivered until drawn again.
                    | "outdated_drawing"
            )
        }) {
            return Err(PlotError::new(&f.code, &f.message));
        }
    }
    // Each sheet's coordinate lists, legends and convergence, from the ground its viewports cover.
    for id in &chosen {
        check_stop(progress)?;
        let Some(sheet) = book.sheet(id) else {
            continue;
        };
        let list = display::display_list(&book, id, &render).ok();
        let data = sheet_data(doc, &spatial, &library, &[], &book, sheet, list.as_ref());
        render.viewports.extend(data.viewports);
        render.coordinates.extend(data.coordinates);
        render.legends.extend(data.legends);
    }
    if chosen.is_empty() {
        return Err(PlotError::new("no_sheets", "Pafta kitabında pafta yok."));
    }
    let mut drawer = ViewportDrawer::new(doc, &spatial, &library);
    drawer.drawn = drawn;
    drawer.drawing = drawing.map(str::to_owned);
    drawer.sources = sources.clone();
    let mut viewports: Vec<PdfViewport> = Vec::new();
    for (page, id) in chosen.iter().enumerate() {
        check_stop(progress)?;
        if let Some(p) = progress {
            p.set(page as u64, chosen.len() as u64);
        }
        let list = display::display_list(&book, id, &render)
            .map_err(|e| PlotError::new(&e.code, e.message))?;
        for p in &list.prims {
            let Prim::Viewport(m) = p else {
                continue;
            };
            if m.view.center.is_none()
                || viewports
                    .iter()
                    .any(|x| x.item == m.item && x.sheet.as_ref() == Some(id))
            {
                continue;
            }
            if let Some(mut viewport) = drawer.draw(&book, m, id) {
                viewport.sheet = Some(id.clone());
                viewports.push(viewport);
            }
        }
    }
    if let Some(p) = progress {
        p.set(chosen.len() as u64, chosen.len() as u64);
    }
    check_stop(progress)?;
    let notes = drawer.finish()?;
    let assets = pictures
        .into_iter()
        .map(|(sha256, data)| PdfAsset {
            sha256,
            data,
            raster: None,
        })
        .collect();
    let inputs = PdfInputs {
        render,
        // Only a PDF carries them.
        fonts: if drawn == Drawn::Written {
            crate::fonts::pdf_fonts()
        } else {
            Vec::new()
        },
        assets,
        viewports,
        keywords: None,
    };
    let options = PdfOptions {
        sheets: chosen.clone(),
        layers: true,
        pdfa: false,
    };
    Ok((book, inputs, options, notes))
}

fn check_stop(
    progress: Option<&kentos_native_application::jobs::Progress>,
) -> Result<(), PlotError> {
    if progress.is_some_and(|p| p.stopped()) {
        Err(PlotError::new("cancelled", "Pafta çıktısı iptal edildi."))
    } else {
        Ok(())
    }
}

/// Native host default for an unsigned/local print job; callers may supply an explicit author.
pub fn current_user() -> String {
    std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_default()
}

#[cfg(test)]
mod phase_tests {
    use super::*;

    /// The holes in the wall's face (y = +0.15) as `store` draws it, metres from its start, to the centimetre.
    fn holes(store: &kentos_geometry_core::store::Store, wall: f64) -> Vec<(f64, f64)> {
        use kentos_geometry_core::entity::Shape;
        let x = store
            .get(wall)
            .and_then(|it| it.expanded.clone())
            .expect("the wall's pieces");
        let mut runs: Vec<(f64, f64)> = x
            .shapes
            .iter()
            .filter_map(|s| match s {
                Shape::Polyline { pts, .. }
                    if pts.len() == 2 && pts.iter().all(|p| (p.y - 0.15).abs() < 1e-6) =>
                {
                    Some((pts[0].x.min(pts[1].x), pts[0].x.max(pts[1].x)))
                }
                _ => None,
            })
            .collect();
        runs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let cm = |v: f64| (v * 100.0).round() / 100.0;
        runs.windows(2)
            .filter(|w| w[1].0 - w[0].1 > 1e-6)
            .map(|w| (cm(w[0].1), cm(w[1].0)))
            .collect()
    }

    /// A viewport showing a phase other than the drawing's (docs/adr/0774 §3) draws from a copy of its own whose walls are
    /// joined and cut as that phase stands (docs/adr/8039 §2): the drawing shows Mevcut durum (the window's hole, not
    /// the new door's), the viewport Yeni durum (the door's hole, the window closed up).
    #[test]
    fn a_viewport_with_its_own_phase_cuts_its_walls_as_that_phase_stands() {
        let snapshot: kentos_contracts::DocumentSnapshotV2 = serde_json::from_str(include_str!(
            "../../../../fixtures/kcad/v2/opening-phases.json"
        ))
        .unwrap();
        let doc = Document::from_snapshot_v2(snapshot).unwrap();
        let spatial = Spatial::of(&doc);
        let wall = 1.0;
        // The window's and the passage's holes (the passage is its wall's, Mevcut); not the new door's.
        assert_eq!(
            holes(spatial.store(), wall),
            vec![(3.4, 4.6), (5.1, 5.7)],
            "the drawing: Mevcut durum"
        );
        let library = library_of(&doc);
        let mut viewports = ViewportDrawer::new(&doc, &spatial, &library);
        let viewport = |phase: Option<&str>| -> kentos_sheet::display::ViewportPrim {
            let mut m = serde_json::json!({
                "item": "m1",
                "clip": {"left": 0, "top": 0, "width": 200000, "height": 100000},
                "rotation": 0,
                "view": {"scale": 50.0, "rotation": 0, "center": {"x": 3.0, "y": 0.0}},
                "layers": {"type": "all"},
                "extent": [-1.0, -2.0, 7.0, 2.0]
            });
            if let Some(p) = phase {
                m["phase"] = serde_json::json!(p);
            }
            serde_json::from_value(m).unwrap()
        };
        let book = SheetBook::default();
        let _ = viewports.draw(&book, &viewport(Some("proposed")), "page");
        let copies: Vec<&(Document, Spatial)> = viewports
            .scaled
            .values()
            .filter_map(Option::as_ref)
            .collect();
        assert_eq!(copies.len(), 1, "the viewport's own copy");
        let (copy, copied) = copies[0];
        assert_eq!(
            copy.settings().arch.as_ref().and_then(|a| a.phase_view),
            Some(kentos_contracts::PhaseView::Proposed)
        );
        assert_eq!(
            holes(copied.store(), wall),
            vec![(1.05, 1.95), (5.1, 5.7)],
            "the viewport: Yeni durum"
        );
        // A viewport showing the drawing's own phase, or none, draws from the drawing.
        let _ = viewports.draw(&book, &viewport(Some("existing")), "page");
        let _ = viewports.draw(&book, &viewport(None), "page");
        assert_eq!(
            viewports.scaled.values().filter(|v| v.is_some()).count(),
            1,
            "no other copy"
        );
        // The drawing itself is untouched.
        assert_eq!(holes(spatial.store(), wall), vec![(3.4, 4.6), (5.1, 5.7)]);
    }

    /// A viewport showing a view other than the drawing's leaves out on paper what that view hides (docs/adr/8039 §6): the
    /// drawing in Tümü, a new wall (layer `yeni`) is not drawn in Mevcut durum, a wall pulled down (layer `iptal`) not in
    /// Yeni durum; in Tümü both are.
    #[test]
    fn a_viewport_with_its_own_phase_leaves_out_what_its_view_hides() {
        let mut snapshot: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../fixtures/kcad/v2/opening-phases.json"
        ))
        .unwrap();
        snapshot["settings"]["arch"] = serde_json::json!({});
        for (id, name) in [("yeni", "Yeni"), ("iptal", "İptal")] {
            snapshot["layers"].as_array_mut().unwrap().push(serde_json::json!({
                "id": id, "name": name, "type": "layer", "visible": true, "locked": false, "expanded": true,
                "style": {"color": "#404040", "lineType": "continuous", "lineWeight": 0.5}, "children": []
            }));
        }
        for (id, layer, y, phase) in [(5, "yeni", 1.5, "new"), (6, "iptal", -1.5, "demolish")] {
            snapshot["entities"].as_array_mut().unwrap().push(serde_json::json!({
                "kind": "wall", "id": id, "layerId": layer, "attrs": {},
                "pts": [{"x": 0.0, "y": y}, {"x": 6.0, "y": y}], "width": 0.2, "justify": "center",
                "arch": {"phase": phase}
            }));
            snapshot["uids"]
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!(format!(
                    "0192f5a1-2590-7000-8000-00000000007{id}"
                )));
        }
        // A room pulled down with its wall (İptal), drawn round its own outline.
        snapshot["entities"].as_array_mut().unwrap().push(serde_json::json!({
            "kind": "space", "id": 7, "layerId": "iptal", "attrs": {},
            "parts": [{"outer": {"pts": [
                {"x": 0.5, "y": -2.5}, {"x": 5.5, "y": -2.5}, {"x": 5.5, "y": -1.6}, {"x": 0.5, "y": -1.6}
            ]}}],
            "name": "Depo", "arch": {"phase": "demolish"}
        }));
        snapshot["uids"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!("0192f5a1-2590-7000-8000-000000000077"));
        let doc = Document::from_snapshot_v2(serde_json::from_value(snapshot).unwrap()).unwrap();
        let spatial = Spatial::of(&doc);
        let library = library_of(&doc);
        let mut viewports = ViewportDrawer::new(&doc, &spatial, &library);
        let book = SheetBook::default();
        // The layers a viewport of `phase` draws something on.
        let mut drawn = |phase: Option<&str>| -> Vec<String> {
            let mut m = serde_json::json!({
                "item": "m1",
                "clip": {"left": 0, "top": 0, "width": 200000, "height": 100000},
                "rotation": 0,
                "view": {"scale": 50.0, "rotation": 0, "center": {"x": 3.0, "y": 0.0}},
                "layers": {"type": "all"},
                "extent": [-1.0, -3.0, 7.0, 3.0]
            });
            if let Some(p) = phase {
                m["phase"] = serde_json::json!(p);
            }
            let m: kentos_sheet::display::ViewportPrim = serde_json::from_value(m).unwrap();
            match viewports.draw(&book, &m, "page").map(|p| p.content) {
                Some(kentos_sheet::pdf::ViewportContent::Vector(v)) => v
                    .layers
                    .into_iter()
                    .filter(|l| !l.paths.is_empty())
                    .map(|l| l.id)
                    .collect(),
                other => panic!("a vector viewport: {other:?}"),
            }
        };
        let all = drawn(None);
        assert!(
            all.contains(&"yeni".to_owned()) && all.contains(&"iptal".to_owned()),
            "Tümü: {all:?}"
        );
        let existing = drawn(Some("existing"));
        assert!(
            !existing.contains(&"yeni".to_owned()),
            "Mevcut durum: {existing:?}"
        );
        assert!(
            existing.contains(&"iptal".to_owned()),
            "Mevcut durum: {existing:?}"
        );
        let proposed = drawn(Some("proposed"));
        assert!(
            !proposed.contains(&"iptal".to_owned()),
            "Yeni durum: {proposed:?}"
        );
        assert!(
            proposed.contains(&"yeni".to_owned()),
            "Yeni durum: {proposed:?}"
        );
        // Tadilat projesi (docs/adr/8039 §5): the wall pulled down dashed on paper too, the others not.
        let m: kentos_sheet::display::ViewportPrim = serde_json::from_value(serde_json::json!({
            "item": "m1",
            "clip": {"left": 0, "top": 0, "width": 200000, "height": 100000},
            "rotation": 0,
            "view": {"scale": 50.0, "rotation": 0, "center": {"x": 3.0, "y": 0.0}},
            "layers": {"type": "all"},
            "extent": [-1.0, -3.0, 7.0, 3.0],
            "phase": "renovation"
        }))
        .unwrap();
        let Some(kentos_sheet::pdf::ViewportContent::Vector(v)) =
            viewports.draw(&book, &m, "page").map(|p| p.content)
        else {
            panic!("a vector viewport");
        };
        let dashed = |layer: &str| -> (usize, usize) {
            let paths = v
                .layers
                .iter()
                .filter(|l| l.id == layer)
                .flat_map(|l| &l.paths);
            let stroked: Vec<_> = paths.filter_map(|p| p.stroke.as_ref()).collect();
            (
                stroked.iter().filter(|s| !s.dash.is_empty()).count(),
                stroked.len(),
            )
        };
        // The wall's lines dashed; the room pulled down left out (docs/adr/8039 §6): the plan names the rooms as they
        // will be, and its outline over the wall's faces drew them as one solid line (two dashes out of step).
        let (d, n) = dashed("iptal");
        assert!(n > 0 && d == n, "İptal dashed: {d} of {n}");
        assert!(
            !v.layers
                .iter()
                .filter(|l| l.id == "iptal")
                .flat_map(|l| &l.paths)
                .any(|p| p.closed),
            "the room pulled down is not drawn"
        );
        let (d, n) = dashed("yeni");
        assert!(n > 0 && d == 0, "İlave not dashed: {d} of {n}");
    }
}
