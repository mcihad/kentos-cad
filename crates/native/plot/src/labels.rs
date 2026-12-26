//! Viewport text from the shared spatial/paragraph layout, without a window or UI font system (CAD-SHEET-06).
use kentos_contracts::{DrawingFont, Entity, TextFace};
use kentos_domain::{Document, Slot};
use kentos_geometry_core::{
    Vec2,
    text::paragraph::{self, Run, Script},
};
use kentos_project::format::Format;
use kentos_scene_query::Spatial;
use kentos_scene_query::spatial::LabelSpot;
use kentos_sheet::{display::ViewportPrim, pdf::TextAnchor};

use crate::viewports::{PX_MM, ViewportLabel};

/// The object a label spot is written for.
pub fn spot_slot(s: &LabelSpot) -> Slot {
    slot(s)
}

fn slot(s: &LabelSpot) -> Slot {
    match s {
        LabelSpot::Dimension { slot, .. }
        | LabelSpot::Text { slot, .. }
        | LabelSpot::PieceText { slot, .. }
        | LabelSpot::PieceDimension { slot, .. }
        | LabelSpot::Line { slot, .. }
        | LabelSpot::ParagraphMask { slot, .. }
        | LabelSpot::Cell { slot, .. } => *slot,
    }
}

pub(crate) fn paper_color(c: Option<&str>) -> String {
    match c.map(kentos_contracts::colour::drawn) {
        Some("fg" | "label" | "ink") | None => "#111111".into(),
        Some("fg-dim") => "#68717d".into(),
        Some("paper") => "#ffffff".into(),
        Some(c) => c.to_owned(),
    }
}

/// A block's text's colour on paper (docs/adr/8053 §14): the piece's own, else the layer it follows (the insert's on
/// the block's layer; `find`: as the view shows it), else the insert's own, else the insert's layer's. Before, it was
/// the insert's: a definition's green words were printed in the insert's colour.
fn piece_color<'a>(
    ink: &kentos_scene_query::spatial::PieceInk,
    insert: &Entity,
    layer: &'a kentos_contracts::LayerNode,
    find: impl Fn(&str) -> Option<&'a kentos_contracts::LayerNode>,
) -> String {
    let followed = match ink.layer.as_deref() {
        Some("") => Some(layer),
        Some(id) => find(id),
        None => None,
    };
    paper_color(
        ink.color
            .as_deref()
            .or(followed.map(|l| l.style.color.as_str()))
            .or(insert.base().color.as_deref())
            .or(Some(&layer.style.color)),
    )
}

fn label(layer: &str, font: DrawingFont) -> ViewportLabel {
    ViewportLabel {
        unicode: None,
        layer: layer.into(),
        text: String::new(),
        at: Vec2::new(0., 0.),
        anchor: TextAnchor::LeftBaseline,
        rotation: 0.,
        size: 0.,
        weight: 400,
        italic: false,
        font: Some(font),
        color: "#111111".into(),
        halo: "#ffffff".into(),
        mask: None,
        underline: None,
        fill: None,
        stroke: None,
        width_factor: 1.,
        lean: 0.,
        shx: None,
    }
}

/// A text's face on the sheet (docs/adr/0183 §2): its own typeface, weight, italic and slant; without one the
/// project's, upright (docs/adr/9313 §6: a text of one line was italic before).
fn face(l: &mut ViewportLabel, f: &TextFace) {
    if let Some(font) = f.font {
        l.font = Some(font);
        l.weight = if f.bold { 600 } else { 400 };
        l.italic = f.italic;
        l.lean = kentos_num::tan(f.oblique.unwrap_or(0.).to_radians());
    } else {
        l.italic = false;
    }
    if l.italic
        && !crate::fonts::FACE_KEYS
            .iter()
            .any(|(id, _, italic)| *italic && Some(*id) == l.font.map(crate::fonts::sheet_font))
    {
        l.lean += 0.25;
    }
}

/// An object's line weight on the paper (mm): its own, else its layer's (0 the thinnest line).
fn weight_of(entity: &Entity, layer: f64) -> f64 {
    entity.base().line_weight.unwrap_or(layer).max(0.)
}

/// `l` as its SHX strokes: its words are these lines (ADR 1125); its mask, when it has one, the text's box.
fn shx(
    l: &mut ViewportLabel,
    p: &kentos_native_application::shx_text::Placed,
    weight: f64,
    masked: bool,
) {
    l.shx = Some((
        p.paths
            .iter()
            .map(|line| line.iter().map(|q| [q.x, q.y]).collect())
            .collect(),
        weight,
    ));
    l.mask = masked.then(|| p.outline.iter().map(|q| [q.x, q.y]).collect());
}

fn ring(at: Vec2, rotation: f64, width: f64, height: f64, lean: f64) -> Vec<[f64; 2]> {
    let (s, c) = kentos_num::sin_cos(rotation.to_radians());
    [[0., 0.], [width, 0.], [width, height], [0., height]]
        .map(|[x, y]| {
            let x = x + y * lean;
            [at.x + c * x - s * y, at.y + s * x + c * y]
        })
        .to_vec()
}

fn width(l: &ViewportLabel, height: f64) -> f64 {
    let style = kentos_sheet::style::TextStyle {
        font: l.font.map_or("barlow", crate::fonts::sheet_font).into(),
        size: 1_000_000,
        weight: l.weight,
        italic: l.italic,
        color: l.color.clone(),
    };
    kentos_sheet::text::text_width(&l.text, &style) as f64 / 1_000_000. * height * l.width_factor
}

fn mask(l: &mut ViewportLabel, ground_height: f64, ground_width: f64, centered: bool) {
    let w = if ground_width > 0. {
        ground_width
    } else {
        width(l, ground_height)
    };
    let (s, c) = kentos_num::sin_cos(l.rotation.to_radians());
    let x = if centered { -w / 2. } else { 0. };
    let margin = ground_height * 0.1;
    let offset = Vec2::new(
        l.at.x + c * (x - margin) + s * ground_height * 0.23,
        l.at.y + s * (x - margin) - c * ground_height * 0.23,
    );
    l.mask = Some(ring(
        offset,
        l.rotation,
        w + margin * 2.,
        ground_height * 1.38,
        l.lean,
    ));
}

/// The viewport's text at its physical print size; layer selection/freeze/plot overrides are shared with vector paths.
pub fn viewport_labels(doc: &Document, spatial: &Spatial, m: &ViewportPrim) -> Vec<ViewportLabel> {
    labels_in_view(
        doc,
        spatial,
        &m.view,
        &m.layers,
        &m.layer_overrides,
        m.level.as_ref(),
        (m.phase, &m.hidden, &m.pens, m.mono, &m.options, m.ceiling),
        m.extent,
    )
}

/// Text collector shared by the desktop PDF and headless viewport export.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::type_complexity)]
pub fn labels_in_view(
    doc: &Document,
    spatial: &Spatial,
    view: &kentos_sheet::display::CameraPrim,
    layers: &kentos_sheet::kinds::ViewportLayers,
    overrides: &[kentos_sheet::kinds::LayerOverride],
    level: Option<&kentos_sheet::kinds::ViewportLevel>,
    recipe: (
        Option<kentos_contracts::PhaseView>,
        &[kentos_contracts::ViewCategory],
        &[kentos_contracts::RecipePen],
        bool,
        &[kentos_contracts::OptionChoice],
        Option<kentos_contracts::CeilingRange>,
    ),
    extent: Option<[f64; 4]>,
) -> Vec<ViewportLabel> {
    let Some(bounds) = extent else {
        return Vec::new();
    };
    // A linked view's recipe (docs/adr/0774 §3): the words of the objects its phase or categories leave out, out too.
    let mut recipe_out: std::collections::HashSet<u32> =
        if recipe.0.is_some() || !recipe.1.is_empty() || !recipe.4.is_empty() {
            crate::layers::viewport_phasing_of(doc, recipe.0, recipe.1, recipe.4)
                .hidden()
                .collect()
        } else {
            Default::default()
        };
    if let Some(range) = recipe.5 {
        recipe_out.extend(kentos_scene_query::ceiling_plan::hidden(
            doc,
            level.map(|l| l.id.as_str()),
            range,
        ));
    }
    // A level's plan (docs/adr/0716): the other levels' words out, the one under it faint.
    let (left_out, faint) = level
        .map(|l| crate::layers::level_looks(doc, l))
        .unwrap_or_default();
    let scale = view.scale.max(1e-6);
    let pixels = kentos_sheet::projection::Scale::for_rendering(scale)
        .pixels_per_metre(1. / (PX_MM * 1000.));
    let shown = crate::layers::viewport_layers(
        doc.layers().nodes(),
        &doc.settings().layer_states,
        layers,
        overrides,
    );
    let visible: std::collections::HashMap<_, _> =
        shown.iter().map(|n| (n.id.as_str(), n)).collect();
    let spots = spatial.labels_print(
        Vec2::new(bounds[0], bounds[1]),
        Vec2::new(bounds[2], bounds[3]),
        pixels,
        &|id| visible.contains_key(id),
    );
    let format = Format::of(doc.settings());
    let font = doc.settings().drawing_font.unwrap_or(DrawingFont::Barlow);
    let shx_of = |t: &kentos_contracts::TextEntity| {
        kentos_native_application::shx_text::place_cached(doc.settings(), doc.styles(), t)
    };
    let mut out = Vec::new();
    let mut filled = std::collections::HashSet::new();
    // The last table's shape as its table style draws it (docs/adr/1127 §1): its cells come one after another.
    let mut drawn_table: Option<(Slot, kentos_geometry_core::entity::Shape)> = None;
    // Where the words of an object drawn faint start: made faint when the next object's begin, and at the end.
    let mut faint_from: Option<usize> = None;
    let fade = |out: &mut [ViewportLabel]| {
        for l in out {
            l.color = crate::layers::faint_on_paper(&l.color);
            if let Some(u) = &mut l.unicode {
                for c in u.colors.iter_mut().flatten() {
                    *c = crate::layers::faint_on_paper(c);
                }
            }
        }
    };
    // A recipe's pens and black and white (docs/adr/0783 §1): the words of an object take its category's pen colour,
    // black in black and white; recoloured from where they start when the next object's begin, and at the end.
    let mut pen_from: Option<(usize, String)> = None;
    let pen_color = |kind: &str| -> Option<String> {
        let category = kentos_contracts::PenCategory::of_kind(kind);
        recipe
            .2
            .iter()
            .find(|p| p.of == category)
            .and_then(|p| p.color.clone())
            .or_else(|| recipe.3.then(|| kentos_contracts::MONO_LINE.to_owned()))
    };
    let recolor = |out: &mut [ViewportLabel], c: &str| {
        for l in out {
            l.color = c.to_owned();
            if let Some(u) = &mut l.unicode {
                u.colors.fill(Some(c.to_owned()));
            }
        }
    };
    for spot in spots {
        if let Some((from, c)) = pen_from.take() {
            recolor(&mut out[from..], &c);
        }
        if let Some(from) = faint_from.take() {
            fade(&mut out[from..]);
        }
        let id = slot(&spot);
        if left_out.contains(&id.0) || recipe_out.contains(&id.0) {
            continue;
        }
        if faint.contains(&id.0) {
            faint_from = Some(out.len());
        }
        let Some(entity) = doc.get(id) else { continue };
        let Some(layer) = visible.get(entity.base().layer_id.as_str()) else {
            continue;
        };
        if let Some(c) = pen_color(entity.kind()) {
            pen_from = Some((out.len(), c));
        }
        let mut l = label(&layer.id, font);
        l.color = paper_color(entity.base().color.as_deref().or(Some(&layer.style.color)));
        let ground_height;
        let mut ground_mask = 0.;
        let mut centered = false;
        match (&spot, entity) {
            (
                LabelSpot::Dimension {
                    at,
                    angle,
                    value,
                    unit,
                    prefix,
                    mask: masked,
                    ..
                },
                Entity::Dimension(d),
            ) => {
                l.at = *at;
                l.rotation = *angle;
                ground_height = d.height;
                centered = true;
                l.text = format.dimension_value(
                    prefix,
                    unit,
                    *value,
                    &d.look,
                    d.text.as_deref().filter(|t| !t.is_empty()),
                );
                l.font = Some(d.look.font.unwrap_or(font));
                l.weight = 500;
                l.anchor = TextAnchor::CenterBaseline;
                l.color = paper_color(
                    d.look
                        .text_color
                        .as_deref()
                        .or(entity.base().color.as_deref())
                        .or(Some(&layer.style.color)),
                );
                if *masked {
                    ground_mask = -1.;
                }
                // In its style's SHX text style (docs/adr/1023): the font's strokes, the value's own box its mask.
                if let Some(t) = kentos_native_application::shx_text::dimension_value(
                    doc.settings(),
                    d.look.dim_style.as_deref(),
                    kentos_contracts::Vec2 { x: at.x, y: at.y },
                    *angle,
                    d.height,
                    &l.text,
                ) && let Some(Ok(p)) = shx_of(&t).as_deref()
                {
                    shx(
                        &mut l,
                        p,
                        weight_of(entity, layer.style.line_weight),
                        *masked,
                    );
                    ground_mask = 0.;
                }
            }
            (
                LabelSpot::Text {
                    at,
                    rotation,
                    width_factor,
                    mask,
                    ..
                },
                Entity::Text(t),
            ) => {
                l.at = *at;
                l.rotation = *rotation;
                ground_height = t.height;
                ground_mask = *mask;
                l.width_factor = *width_factor;
                l.text = t.text.clone();
                face(&mut l, &t.face);
                // In its style's embedded SHX font (ADR 1125): the font's strokes, its mask its own box.
                if let Some(Ok(p)) = shx_of(t).as_deref() {
                    shx(
                        &mut l,
                        p,
                        weight_of(entity, layer.style.line_weight),
                        t.mask,
                    );
                    ground_mask = 0.;
                }
            }
            (
                LabelSpot::Text {
                    at, rotation, mask, ..
                },
                Entity::Leader(t),
            ) => {
                l.at = *at;
                l.rotation = *rotation;
                ground_height = t.height;
                ground_mask = *mask;
                l.text = t.text.clone().unwrap_or_default();
                face(&mut l, &TextFace::default());
                // In its leader style's SHX text style (docs/adr/1025).
                if let Some(n) = kentos_native_application::shx_text::leader_note(
                    doc.settings(),
                    t.leader_style.as_deref(),
                    kentos_contracts::Vec2 { x: at.x, y: at.y },
                    *rotation,
                    t.height,
                    &l.text,
                ) && let Some(Ok(p)) = shx_of(&n).as_deref()
                {
                    shx(
                        &mut l,
                        p,
                        weight_of(entity, layer.style.line_weight),
                        *mask > 0.0,
                    );
                    ground_mask = 0.;
                }
            }
            (
                LabelSpot::PieceText {
                    at,
                    rotation,
                    height,
                    text,
                    attribute,
                    width_factor,
                    mask,
                    face: f,
                    placed,
                    ink,
                    ..
                },
                _,
            ) => {
                l.color = piece_color(ink, entity, layer, |id| visible.get(id).map(|l| &***l));
                l.at = *at;
                l.rotation = *rotation;
                ground_height = *height;
                ground_mask = *mask;
                l.width_factor = *width_factor;
                l.text = kentos_scene_query::spatial::shown_text(
                    text,
                    attribute.as_deref(),
                    &entity.base().attrs,
                )
                .into();
                face(
                    &mut l,
                    &kentos_native_application::geometry::contract_face(f.clone()),
                );
                // A block's text in its style's embedded SHX font (docs/adr/1020), as the text object is (ADR 1125):
                // the insert's line weight, the piece's own box as its mask.
                if let Some(t) = placed
                    .as_deref()
                    .and_then(|s| kentos_native_application::shx_text::piece_text(s, &l.text))
                    && let Some(Ok(p)) = shx_of(&t).as_deref()
                {
                    shx(
                        &mut l,
                        p,
                        weight_of(entity, layer.style.line_weight),
                        t.mask,
                    );
                    ground_mask = 0.;
                }
            }
            (
                LabelSpot::PieceDimension {
                    at,
                    angle,
                    height,
                    text,
                    value,
                    unit,
                    prefix,
                    mask: masked,
                    look,
                    ..
                },
                _,
            ) => {
                let look = kentos_native_application::geometry::contract_look(look.clone());
                l.at = *at;
                l.rotation = *angle;
                ground_height = *height;
                centered = true;
                l.anchor = TextAnchor::CenterBaseline;
                l.weight = 500;
                l.font = Some(look.font.unwrap_or(font));
                l.color = paper_color(
                    look.text_color
                        .as_deref()
                        .or(entity.base().color.as_deref())
                        .or(Some(&layer.style.color)),
                );
                l.text = format.dimension_value(
                    prefix,
                    unit,
                    *value,
                    &look,
                    text.as_deref().filter(|t| !t.is_empty()),
                );
                if *masked {
                    ground_mask = -1.;
                }
                if let Some(t) = kentos_native_application::shx_text::dimension_value(
                    doc.settings(),
                    look.dim_style.as_deref(),
                    kentos_contracts::Vec2 { x: at.x, y: at.y },
                    *angle,
                    *height,
                    &l.text,
                ) && let Some(Ok(p)) = shx_of(&t).as_deref()
                {
                    shx(
                        &mut l,
                        p,
                        weight_of(entity, layer.style.line_weight),
                        *masked,
                    );
                    ground_mask = 0.;
                }
            }
            (
                LabelSpot::Line {
                    unicode: Some(text),
                    at,
                    height,
                    ..
                },
                _,
            ) => {
                l.at = *at;
                l.text = text.source.clone();
                ground_height = *height;
                l.unicode = Some(crate::viewports::UnicodeLabel {
                    text: text.clone(),
                    scale: 1.,
                    rotation: 0.,
                    colors: text
                        .runs
                        .iter()
                        .map(|r| r.color.as_deref().map(|c| paper_color(Some(c))))
                        .collect(),
                });
                l.mask = text
                    .mask_outline()
                    .map(|points| points.map(|[x, y]| [at.x + x, at.y + y]).to_vec());
            }
            (
                LabelSpot::Line {
                    at,
                    rotation,
                    height,
                    width_factor,
                    start,
                    end,
                    piece,
                    face: f,
                    placed,
                    ink,
                    ..
                },
                _,
            ) => {
                if piece.is_some() || placed.is_some() {
                    l.color = piece_color(ink, entity, layer, |id| visible.get(id).map(|l| &***l));
                }
                // A block's multi-line text in its SHX font, whole at its first line's place (docs/adr/1022).
                if let Some(t) = placed
                    .as_deref()
                    .and_then(kentos_native_application::shx_text::placed_piece)
                    .filter(|t| shx_of(t).is_some_and(|p| p.is_ok()))
                {
                    if *start == 0
                        && let Some(Ok(p)) = shx_of(&t).as_deref()
                    {
                        l.text = t.text.clone();
                        l.size =
                            kentos_sheet::projection::Scale::for_rendering(scale).paper_mm(*height);
                        shx(&mut l, p, weight_of(entity, layer.style.line_weight), false);
                        out.push(l);
                    }
                    continue;
                }
                let (text, runs, f) = match (piece, entity) {
                    (Some(p), _) => (
                        p.0.clone(),
                        p.1.clone(),
                        f.as_ref()
                            .map(|f| kentos_native_application::geometry::contract_face(f.clone()))
                            .unwrap_or_default(),
                    ),
                    // An SHX text whole at its first line's place (ADR 1125).
                    (None, Entity::Text(t)) if shx_of(t).is_some_and(|p| p.is_ok()) => {
                        if *start == 0
                            && let Some(Ok(p)) = shx_of(t).as_deref()
                        {
                            l.text = t.text.clone();
                            l.size = kentos_sheet::projection::Scale::for_rendering(scale)
                                .paper_mm(*height);
                            shx(&mut l, p, weight_of(entity, layer.style.line_weight), false);
                            out.push(l);
                        }
                        continue;
                    }
                    (None, Entity::Text(t)) => (
                        t.text.clone(),
                        kentos_native_application::geometry::core_runs(&t.paragraph.runs)
                            .unwrap_or_default(),
                        (*t.face).clone(),
                    ),
                    _ => continue,
                };
                l.at = *at;
                l.rotation = *rotation;
                l.width_factor = *width_factor;
                face(&mut l, &f);
                out.extend(line(l, &text, &runs, *start, *end, *height, scale));
                continue;
            }
            (
                LabelSpot::ParagraphMask {
                    at,
                    rotation,
                    width,
                    height,
                    lean,
                    placed,
                    ..
                },
                _,
            ) => {
                // An SHX text's mask is its own box (ADR 1125), a block's piece's too (docs/adr/1022).
                let own = match entity {
                    Entity::Text(t) => shx_of(t),
                    _ => placed
                        .as_deref()
                        .and_then(kentos_native_application::shx_text::placed_piece)
                        .and_then(|t| shx_of(&t)),
                };
                l.fill = Some(match own.as_deref() {
                    Some(Ok(p)) => p.outline.iter().map(|q| [q.x, q.y]).collect(),
                    _ => ring(*at, *rotation, *width, *height, *lean),
                });
                l.color = "#ffffff".into();
                out.push(l);
                continue;
            }
            (
                LabelSpot::Cell {
                    at,
                    rotation,
                    row,
                    col,
                    bold,
                    line,
                    ..
                },
                Entity::Table(t),
            ) => {
                // As its table style draws it where it sets nothing itself (docs/adr/1126 §3, 1127 §1).
                if drawn_table.as_ref().is_none_or(|(of, _)| *of != id) {
                    drawn_table = Some((
                        id,
                        kentos_native_application::geometry::styled_table(t, doc.settings()),
                    ));
                }
                let drawn = kentos_contracts::styled(t, doc.settings());
                let t: &kentos_contracts::TableEntity = &drawn;
                let Some(g) = drawn_table
                    .as_ref()
                    .and_then(|(_, shape)| kentos_geometry_core::geom::table::table_geom(shape))
                else {
                    continue;
                };
                if filled.insert(id) {
                    for fill in g.fills() {
                        let mut p = l.clone();
                        p.fill = Some(fill.corners.map(|p| [p.x, p.y]).to_vec());
                        p.color = fill.fill;
                        out.push(p);
                    }
                }
                let Some(text) = t.cells.get(*row).and_then(|r| r.get(*col)) else {
                    continue;
                };
                // The line of its words this place stands for (docs/adr/1030 §7).
                l.text = kentos_geometry_core::geom::table::cell_line(text, *line).to_owned();
                l.at = *at;
                l.rotation = *rotation;
                // Its cell style's height, else the table's (docs/adr/1127 §1).
                ground_height = g.style_at(*row, *col).height.unwrap_or(t.height);
                face(&mut l, &t.face);
                if *bold {
                    l.weight = 600;
                }
                l.color = paper_color(
                    t.cell_style(*row, *col)
                        .color
                        .as_deref()
                        .or(entity.base().color.as_deref())
                        .or(Some(&layer.style.color)),
                );
                // In its face's SHX text style (docs/adr/1026), as a text is.
                if let Some(w) = kentos_native_application::shx_text::words_in(
                    doc.settings(),
                    &t.face,
                    kentos_contracts::Vec2 { x: at.x, y: at.y },
                    *rotation,
                    ground_height,
                    &l.text,
                ) && let Some(Ok(p)) = shx_of(&w).as_deref()
                {
                    shx(&mut l, p, weight_of(entity, layer.style.line_weight), false);
                }
            }
            _ => continue,
        }
        l.size = kentos_sheet::projection::Scale::for_rendering(scale).paper_mm(ground_height);
        if ground_mask != 0. {
            mask(&mut l, ground_height, ground_mask, centered);
        }
        if !l.text.is_empty() && l.size > 0. {
            out.push(l);
        }
    }
    if let Some((from, c)) = pen_from {
        recolor(&mut out[from..], &c);
    }
    if let Some(from) = faint_from {
        fade(&mut out[from..]);
    }
    out
}

fn line(
    base: ViewportLabel,
    text: &str,
    runs: &[Run],
    start: usize,
    end: usize,
    height: f64,
    scale: f64,
) -> Vec<ViewportLabel> {
    let chars: Vec<char> = text.chars().collect();
    let end = end.min(chars.len());
    let mut i = start.min(end);
    let mut x = 0.;
    let mut out = Vec::new();
    let font = kentos_native_application::geometry::drawing_font(base.font);
    let (s, c) = kentos_num::sin_cos(base.rotation.to_radians());
    let em = height * base.width_factor / 1000.;
    while i < end {
        let run = runs
            .iter()
            .find(|r| r.start as usize <= i && i < (r.end as usize));
        let mut j = i + 1;
        while j < end
            && runs
                .iter()
                .find(|r| r.start as usize <= j && j < (r.end as usize))
                == run
        {
            j += 1;
        }
        let bold = base.weight >= 600 || run.is_some_and(|r| r.bold);
        let script = run.and_then(|r| r.script);
        let mut pieces: Vec<(String, f64, f64, f64, f64)> = Vec::new();
        let stack = run
            .filter(|r| {
                script == Some(Script::Stack) && r.start as usize >= i && r.end as usize <= j
            })
            .and_then(|r| paragraph::stack_parts(&chars, r, font, bold));
        let advance;
        if let Some((q, mark, num, den)) = stack {
            let upper: String = chars[i..q].iter().collect();
            let lower: String = chars[q + 1..j].iter().collect();
            if mark == '#' {
                let slash = paragraph::advance(font, '/', bold, true);
                pieces.push((
                    upper,
                    x,
                    paragraph::STACK_OVER * height,
                    paragraph::SCRIPT_SIZE,
                    0.,
                ));
                pieces.push(("/".into(), x + num * em, 0., paragraph::SCRIPT_SIZE, 0.));
                pieces.push((
                    lower,
                    x + (num + slash) * em,
                    paragraph::STACK_UNDER * height,
                    paragraph::SCRIPT_SIZE,
                    0.,
                ));
                advance = (num + slash + den) * em;
            } else {
                let w = num.max(den);
                pieces.push((
                    upper,
                    x + (w - num) / 2. * em,
                    paragraph::STACK_OVER * height,
                    paragraph::SCRIPT_SIZE,
                    0.,
                ));
                pieces.push((
                    lower,
                    x + (w - den) / 2. * em,
                    paragraph::STACK_UNDER * height,
                    paragraph::SCRIPT_SIZE,
                    0.,
                ));
                if mark == '/' {
                    pieces.push((
                        String::new(),
                        x,
                        paragraph::STACK_BAR * height + 0.12 * height * paragraph::SCRIPT_SIZE,
                        paragraph::SCRIPT_SIZE,
                        w * em,
                    ));
                }
                advance = w * em;
            }
        } else {
            advance = chars[i..j]
                .iter()
                .map(|ch| paragraph::advance(font, *ch, bold, script.is_some()))
                .sum::<f64>()
                * em;
            let lift = match script {
                Some(Script::Super) => 0.4 * height,
                Some(Script::Sub) => -0.15 * height,
                _ => 0.,
            };
            pieces.push((
                chars[i..j].iter().collect(),
                x,
                lift,
                if script.is_some() { 0.6 } else { 1. },
                if run.is_some_and(|r| r.underline) {
                    advance
                } else {
                    0.
                },
            ));
        }
        for (text, along, lift, k, underline) in pieces {
            let mut l = base.clone();
            l.weight = if bold { 600 } else { 400 };
            l.italic |= run.is_some_and(|r| r.italic);
            if let Some(color) = run.and_then(|r| r.color.as_deref()) {
                l.color = paper_color(Some(color));
            }
            let along = along + lift * base.lean;
            l.at = Vec2::new(
                base.at.x + c * along - s * lift,
                base.at.y + s * along + c * lift,
            );
            l.text = text;
            l.size = kentos_sheet::projection::Scale::for_rendering(scale).paper_mm(height * k);
            if underline > 0. {
                let d = height * k * 0.12;
                let start = Vec2::new(l.at.x + s * d, l.at.y - c * d);
                l.underline = Some(ring(start, l.rotation, underline, height * k * 0.06, 0.));
            }
            out.push(l);
        }
        x += advance;
        i = j;
    }
    out
}
