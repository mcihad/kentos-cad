//! Real LAYOUT/VIEWPORT records and paper-space objects, separate from model geometry.
use super::{
    emit::{Ctx, Emitter, Library, Out},
    entity::Parsed,
    lexer::{Lexer, Pair},
    strings::Decoder,
    trace::{Part, Trace},
};
use crate::{
    num::{parse_int, parse_real},
    report::Report,
    units,
    watch::{STOPPED, Watch},
};
use kentos_contracts::ImportDecisionTopic::Paper;
use kentos_contracts::{CadLayout, CadViewport, DxfReadOptions, Vec2};
use std::collections::{BTreeMap, HashMap};

fn num(groups: &[Pair<'_>], code: i32, default: f64) -> f64 {
    groups
        .iter()
        .find(|p| p.code == code)
        .and_then(|p| parse_real(p.text()))
        .unwrap_or(default)
}
fn text(groups: &[Pair<'_>], code: i32, dec: Decoder) -> String {
    groups
        .iter()
        .find(|p| p.code == code)
        .map(|p| dec.string(p.value))
        .unwrap_or_default()
}

/// The handle `code` holds; 0 for none.
fn handle_of(groups: &[Pair<'_>], code: i32) -> u64 {
    groups
        .iter()
        .find(|p| p.code == code)
        .and_then(|p| u64::from_str_radix(p.text().trim(), 16).ok())
        .unwrap_or(0)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn read(
    bytes: &[u8],
    lib: &Library,
    mut paper: Vec<Parsed>,
    dec: Decoder,
    options: &DxfReadOptions,
    model_scale: units::Scale,
    report: &mut Report,
    watch: &mut dyn Watch,
    trace: Option<&mut Trace>,
) -> Result<Vec<CadLayout>, String> {
    let mut traced: HashMap<String, Part> = HashMap::new();
    let mut joined = Vec::new();
    let mut lex = Lexer::new(bytes);
    let mut layouts: BTreeMap<String, (CadLayout, f64)> = BTreeMap::new();
    let mut owners = HashMap::new();
    let mut viewports = Vec::new();
    let mut plot_layers = HashMap::new();
    let mut seen = 0u32;
    while let Some(p) = lex.next()? {
        if p.code != 0 {
            continue;
        }
        seen += 1;
        if seen.is_multiple_of(2048) && !watch.step(950, 1000) {
            return Err(STOPPED.into());
        }
        let groups = lex.until_zero()?;
        if p.text() == "LAYER" {
            plot_layers.insert(
                text(&groups, 2, dec).to_uppercase(),
                num(&groups, 290, 1.) != 0.,
            );
        }
        if p.text() == "LAYOUT" {
            let at = groups
                .iter()
                .position(|p| p.code == 100 && p.text() == "AcDbLayout");
            let layout_groups = at.map_or(groups.as_slice(), |i| &groups[i + 1..]);
            let name = text(layout_groups, 1, dec);
            if name.is_empty() || name.eq_ignore_ascii_case("Model") {
                continue;
            }
            let width = num(&groups, 44, 420.);
            let height = num(&groups, 45, 297.);
            if !(width > 0. && height > 0. && width <= 1_000_000. && height <= 1_000_000.) {
                report.decide(
                    Paper,
                    "paper_layout_invalid_size",
                    "LAYOUT",
                    "pafta boyutu geçersiz; boyutsuz/boş pafta kaydı oluşturulmadı",
                    0,
                );
                continue;
            }
            let paper_units = num(&groups, 72, 1.);
            if paper_units != 0. && paper_units != 1. {
                report.skip(
                    "LAYOUT",
                    "piksel/özel plot birimli pafta 2B kâğıt ölçüsüne çevrilemedi",
                    p.line,
                );
                report.decide_quiet(
                    Paper,
                    "paper_units_unsupported",
                    &name,
                    "piksel/özel plot birimli pafta 2B kâğıt ölçüsüne çevrilemedi; alınmadı",
                    p.line,
                );
                continue;
            }
            let per = if paper_units == 0. { 25.4 } else { 1. };
            if paper_units == 0. {
                report.decide_quiet(
                    Paper,
                    "paper_inches_to_mm",
                    &name,
                    "pafta inç biriminde; ölçüleri 25,4 ile milimetreye çevrildi",
                    p.line,
                );
            }
            let owner = layout_groups
                .iter()
                .find(|p| p.code == 330)
                .and_then(|p| u64::from_str_radix(p.text().trim(), 16).ok());
            if let Some(block) = owner.and_then(|h| lib.block_records.get(&h)) {
                owners.insert(block.to_uppercase(), name.clone());
            }
            if layouts.len() >= 256 {
                return Err("DXF pafta sınırı (256) aşıldı; dosyayı bölün.".into());
            }
            layouts.insert(
                name.clone(),
                (
                    CadLayout {
                        name,
                        width_mm: width,
                        height_mm: height,
                        tab_order: num(layout_groups, 71, 1.).max(0.) as u32,
                        ..Default::default()
                    },
                    per,
                ),
            );
        } else if p.text() == "VIEWPORT" {
            // The viewport numbered 1 is the paperspace editor, not a model view frame.
            if num(&groups, 69, 1.) > 1. && num(&groups, 68, 1.) >= 0. {
                viewports.push((p.line, groups));
            }
        }
    }
    // Inactive paper spaces keep their objects in *Paper_SpaceN blocks.
    for (name, block) in &lib.blocks {
        if name.starts_with("*PAPER_SPACE") {
            for entity in &block.entities {
                let mut entity = entity.clone();
                entity.common.layout = owners.get(name).cloned().unwrap_or_default();
                paper.push(entity);
            }
        }
    }
    if layouts.is_empty() && (!paper.is_empty() || !viewports.is_empty()) {
        report.decide(
            Paper,
            "paper_default_a3",
            "LAYOUT",
            "kâğıt uzayı var, LAYOUT boyutu yok; A3 (420 × 297 mm) pafta oluşturuldu",
            0,
        );
        let mut names: std::collections::BTreeSet<String> = paper
            .iter()
            .map(|p| p.common.layout.clone())
            .chain(viewports.iter().map(|(_, groups)| text(groups, 410, dec)))
            .filter(|n| !n.is_empty())
            .collect();
        if names.is_empty() {
            names.insert("Layout1".into());
        }
        if names.len() > 256 {
            return Err("DXF pafta sınırı (256) aşıldı.".into());
        }
        for (i, name) in names.into_iter().enumerate() {
            layouts.insert(
                name.clone(),
                (
                    CadLayout {
                        name,
                        width_mm: 420.,
                        height_mm: 297.,
                        tab_order: i as u32 + 1,
                        ..Default::default()
                    },
                    1.,
                ),
            );
        }
    }
    let first = layouts
        .iter()
        .min_by_key(|(_, (l, _))| l.tab_order)
        .map(|(name, _)| name.clone())
        .unwrap_or_default();
    let mut objects: HashMap<String, Vec<Parsed>> = HashMap::new();
    for mut entity in paper {
        if entity.name == "VIEWPORT" {
            continue;
        }
        let name = if entity.common.layout.is_empty() {
            entity
                .common
                .owner
                .and_then(|h| lib.block_records.get(&h))
                .and_then(|b| owners.get(&b.to_uppercase()))
                .cloned()
                .unwrap_or_else(|| first.clone())
        } else {
            entity.common.layout.clone()
        };
        if !layouts.contains_key(&name) {
            report.skip(
                &entity.name,
                "kâğıt nesnesinin geçerli LAYOUT kaydı bulunamadı",
                entity.line,
            );
            continue;
        }
        entity.common.paper = false;
        objects.entry(name).or_default().push(entity);
    }
    let mut used_boundaries = std::collections::HashSet::new();
    for (line, groups) in viewports {
        let mut name = text(&groups, 410, dec);
        if name.is_empty() {
            name = groups
                .iter()
                .find(|p| p.code == 330)
                .and_then(|p| u64::from_str_radix(p.text().trim(), 16).ok())
                .and_then(|h| lib.block_records.get(&h))
                .and_then(|b| owners.get(&b.to_uppercase()))
                .cloned()
                .unwrap_or_else(|| first.clone());
        }
        let name = &name;
        let Some((layout, per)) = layouts.get_mut(name) else {
            report.skip("VIEWPORT", "görünümün paftası bulunamadı", line);
            continue;
        };
        let flags = groups
            .iter()
            .find(|p| p.code == 90)
            .and_then(|p| parse_int(p.text()))
            .unwrap_or(0);
        if flags & 1 != 0
            || num(&groups, 16, 0.) != 0.
            || num(&groups, 26, 0.) != 0.
            || num(&groups, 36, 1.) <= 0.
        {
            report.skip(
                "VIEWPORT",
                "perspektif/eğik 3B görünüm 2B pafta görünümüne aktarılmadı",
                line,
            );
            continue;
        }
        let width = num(&groups, 40, 0.) * *per;
        let height = num(&groups, 41, 0.) * *per;
        let view_height = model_scale.apply(num(&groups, 45, 0.));
        if !(width > 0. && height > 0. && view_height > 0.) {
            report.skip("VIEWPORT", "görünümün kâğıt/model boyutu geçersiz", line);
            continue;
        }
        // The file turns the drawing counter-clockwise on the paper; the sheet's angle is clockwise.
        let turn = (-num(&groups, 51, 0.)).rem_euclid(360.);
        let twist = if turn < 360. { turn } else { 0. }.to_radians();
        let (sn, cs) = (crate::math::sin(twist), crate::math::cos(twist));
        let (cx, cy) = (num(&groups, 12, 0.), num(&groups, 22, 0.));
        let mut boundary = Vec::new();
        let mut frame_plot = plot_layers
            .get(&text(&groups, 8, dec).to_uppercase())
            .copied()
            .unwrap_or(true);
        if flags & 65536 != 0 {
            let handle = groups
                .iter()
                .find(|p| p.code == 340)
                .and_then(|p| u64::from_str_radix(p.text().trim(), 16).ok());
            let source = handle.and_then(|h| {
                objects
                    .get(name)
                    .and_then(|items| items.iter().find(|p| p.handle == Some(h)))
            });
            let vertices = source.and_then(|entity| {
                if entity.common.extrusion != [0., 0., 1.] {
                    return None;
                }
                match &entity.kind {
                    super::entity::Kind::LwPolyline {
                        pts,
                        bulges,
                        closed: true,
                        ..
                    } if bulges.iter().all(|b| *b == 0.) => Some(pts.clone()),
                    super::entity::Kind::Polyline { flags, verts, .. }
                        if flags & 1 != 0 && verts.iter().all(|v| v.bulge == 0.) =>
                    {
                        Some(verts.iter().map(|v| [v.p[0], v.p[1]]).collect())
                    }
                    _ => None,
                }
            });
            let Some(mut vertices) = vertices.filter(|v| v.len() >= 3 && v.len() <= 256) else {
                report.skip("VIEWPORT","kırpma sınırı bulunamadı veya düz kenarlı kapalı çokgen değil; kapsamı büyütmemek için görünüm aktarılmadı",line);
                continue;
            };
            if vertices.len() > 3 && vertices.first() == vertices.last() {
                vertices.pop();
            }
            boundary = vertices
                .iter()
                .map(|p| Vec2 {
                    x: p[0] * *per,
                    y: p[1] * *per,
                })
                .collect();
            if let Some(entity) = source {
                frame_plot = frame_plot
                    && plot_layers
                        .get(&entity.common.layer.to_uppercase())
                        .copied()
                        .unwrap_or(true);
            }
            if let Some(h) = handle {
                used_boundaries.insert((name.to_string(), h));
            }
        }
        traced
            .entry(name.clone())
            .or_default()
            .viewports
            .push(handle_of(&groups, 5));
        if flags & 65536 != 0 {
            joined.push((handle_of(&groups, 340), handle_of(&groups, 5)));
        }
        layout.viewports.push(CadViewport {
            paper_clip_mm: boundary,
            frame_plot,
            locked: flags & 16384 != 0,
            paper_center_mm: Vec2 {
                x: num(&groups, 10, 0.) * *per,
                y: num(&groups, 20, 0.) * *per,
            },
            width_mm: width,
            height_mm: height,
            view_center: Vec2 {
                x: model_scale.apply(num(&groups, 17, 0.) + cs * cx - sn * cy),
                y: model_scale.apply(num(&groups, 27, 0.) + sn * cx + cs * cy),
            },
            view_height,
            twist,
        });
        if groups.iter().any(|p| p.code == 331) {
            report.decide(
                Paper,
                "paper_viewport_frozen_layers_dropped",
                "VIEWPORT",
                "görünümde dondurulmuş katmanlar bu CAD köprüsünde aktarılmadı",
                line,
            );
        }
    }
    for (name, items) in &mut objects {
        items.retain(|p| {
            p.handle
                .is_none_or(|h| !used_boundaries.contains(&(name.clone(), h)))
        });
    }
    for (name, (layout, per)) in &mut layouts {
        let mut emitter = Emitter::new(lib, Out::new(1_000_000, 8_000_000), true);
        emitter.project_font = options
            .drawing_font
            .unwrap_or(kentos_contracts::DrawingFont::Barlow);
        emitter.out.trace = trace.is_some().then(Default::default);
        for entity in objects.remove(name).unwrap_or_default() {
            emitter.emit(&entity, &Ctx::model());
        }
        emitter.notes_done();
        if let Some(marks) = emitter.out.trace.take() {
            let read = marks.finish(&mut emitter.out.entities, &[]);
            traced.entry(name.clone()).or_default().objects = read.model;
            joined.extend(read.joined);
        }
        layout.entities = emitter.out.entities;
        for entity in &mut layout.entities {
            if entity.base().color.is_none() {
                entity.base_mut().color = lib
                    .layer_colors
                    .get(&entity.base().layer_id.to_uppercase())
                    .cloned();
            }
            units::entity(
                entity,
                units::Scale {
                    mul: *per,
                    div: 1000.,
                },
            );
        }
        report.absorb_losses(emitter.out.report.import());
    }
    let mut result: Vec<_> = layouts.into_values().map(|(layout, _)| layout).collect();
    // Many writers emit an empty default Layout1 even for model-only drawings.
    // It is not a user sheet until it has paper content or an actual model view.
    result.retain(|l| {
        let kept = !l.name.eq_ignore_ascii_case("Layout1")
            || !l.entities.is_empty()
            || !l.viewports.is_empty();
        if !kept {
            report.decide_quiet(
                Paper,
                "paper_empty_layout_left_out",
                &l.name,
                "boş varsayılan pafta (nesnesi ve görünümü yok) alınmadı",
                0,
            );
        }
        kept
    });
    result.sort_by_key(|l| l.tab_order);
    if let Some(trace) = trace {
        trace.layouts = result
            .iter()
            .map(|l| Part {
                name: l.name.clone(),
                ..traced.remove(&l.name).unwrap_or_default()
            })
            .collect();
        trace.joined.extend(joined);
    }
    if !result.is_empty() {
        report.decide_quiet(
            Paper,
            "paper_layouts_read",
            "Pafta",
            &format!(
                "{} pafta, {} görünüm penceresiyle alındı",
                result.len(),
                result.iter().map(|l| l.viewports.len()).sum::<usize>()
            ),
            0,
        );
        report.fact(
            "Pafta",
            format!(
                "{} gerçek pafta, {} görünüm penceresi",
                result.len(),
                result.iter().map(|l| l.viewports.len()).sum::<usize>()
            ),
        );
    }
    Ok(result)
}
