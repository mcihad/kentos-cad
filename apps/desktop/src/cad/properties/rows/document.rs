//! What the panel shows with nothing selected: the values new objects take, the drawing's summary, the zoning's emsal
//! and TAKS.

use super::*;

/// No selection: the values new objects take, as Genel (docs/adr/9509); each choice sets the current one, as the
/// ribbon's lists do. A new object's scale and transparency are its layer's: said, not chosen.
pub(in crate::cad_layer::properties) fn current_section(
    doc: &Document,
    draft: &kentos_interaction::Draft,
) -> Section {
    let layers = doc.model.layers();
    let active = layers.active();
    let pens = &doc.settings().pens;
    let color = Some(draft.color.as_ref().map(|c| c.as_str()));
    let weight = Some(draft.line_weight);
    Section {
        id: "general".into(),
        title: "Genel".into(),
        rows: vec![
            Row::text("Renk", color_text(color)).editor(Some(color_editor(&[], color))),
            Row::text("Katman", layer_path(layers, active)).editor(Some(layer_editor(
                doc,
                &[],
                Some(active),
            ))),
            line_type_row(doc, &[], Some(draft.line_type), Some(None)),
            Row::text("Çizgi tipi ölçeği", "1"),
            Row::text("Çizgi kalınlığı", weight_text(pens, weight)).editor(Some(weight_editor(
                pens,
                &[],
                weight,
            ))),
            Row::text("Saydamlık", "Katmana göre"),
        ],
    }
}

/// No selection: the drawing's summary; its coordinate system with `crs`.
pub(super) fn document_section(doc: &Document) -> Section {
    let s = doc.settings();
    let layers = doc.model.layers();
    let active = layers
        .get(layers.active())
        .map_or_else(|| "—".to_owned(), |n| layer_path(layers, &n.id));
    // The name the title and the opening's words say too (docs/adr/9138).
    let mut rows = vec![Row::text("Proje adı", doc.shown_name().into_owned())];
    if let Some(name) = doc.file_name() {
        rows.push(Row::text("Dosya", name.into_owned()));
    }
    if let Some(path) = &doc.path {
        rows.push(Row::text("Dosya yolu", path.display().to_string()));
    }
    rows.extend([
        Row::figure("Çizim ölçeği", crate::project::scale_label(s.plot_scale)),
        Row::figure("Nesne sayısı", doc.entity_count().to_string()),
        Row::text("Etkin katman", active),
    ]);
    Section {
        id: "doc".into(),
        title: "Çizim".into(),
        rows,
    }
}

/// No selection, the project with a zoning (docs/adr/8030): its emsal and TAKS against their limits, live as the
/// status bar's badge, with the room the badge has not on a narrow bar.
pub(super) fn zoning_section(doc: &Document) -> Option<Section> {
    let r = doc.model.zoning_report()?;
    // The display rule Emsal ve TAKS tablosu writes by (its noise rounded away first): a footprint of 89.999… m² on 400
    // m² is TAKS 0,23 in both, not 0,22 here (docs/adr/8079 §5).
    let comma = |v: f64| kentos_domain::text_fields::number_text(v, 1.0, 2, true);
    let against = |v: f64, l: Option<f64>| match l {
        Some(l) if v > l + 1e-9 => format!("{} / {} · aşıldı", comma(v), comma(l)),
        Some(l) => format!("{} / {}", comma(v), comma(l)),
        None => comma(v),
    };
    Some(Section {
        id: "zoning".into(),
        title: "İmar durumu".into(),
        rows: {
            let mut rows = vec![
                Row::figure("Parsel alanı", comma(r.parcel)).unit("m²"),
                Row::figure("Emsal", against(r.far(), r.far_limit)),
                Row::figure("TAKS", against(r.coverage(), r.coverage_limit)),
            ];
            // The site plan's garden distances (docs/adr/8032).
            if crate::zoning_badge::site(doc).is_some() {
                let short = crate::zoning_badge::short_edges(doc);
                rows.push(Row::text(
                    "Bahçe mesafeleri",
                    if short.is_empty() {
                        "uygun".to_owned()
                    } else {
                        format!("dar: {}", short.join("; "))
                    },
                ));
            }
            rows
        },
    })
}
