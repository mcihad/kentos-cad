//! A roof's rows of Öznitelikler (entity.rs asks; plan/bakim.md BK-40).

use super::*;

/// A roof's rows: its slopes, eaves and ridge, and each part's top (docs/adr/8071).
pub(super) fn rows(kit: &Kit) -> Vec<Row> {
    let Entity::Roof(r) = kit.e else {
        return Vec::new();
    };
    let doc = kit.doc;
    let slot = kit.slot;
    let locked = kit.locked;
    let f = kit.f;
    let area_of = kit.area_of;
    let length_of = kit.length_of;
    let edit = |editor: Editor| (!locked).then_some(editor);
    let metres = |label: &'static str, value: f64| kit.metres(label, value);
    let area = |m2: f64| kit.area(m2);
    let mut geo = Vec::new();
    let x = &r.roof;
    let settings = doc.model.settings();
    let roof_edit = |which: ArchField| edit(Editor::Number(Field::Arch(slot, which)));
    let roof_length = |label: &'static str, v: Option<f64>, which: ArchField| match v {
        Some(v) => metres(label, v).editor(roof_edit(which)),
        None => Row::text(label, "Yok").editor(roof_edit(which)),
    };
    // Named for the roof: what the object is (Nesne türü) is beside it under Bilgiler.
    geo.push(Row::text("Çatı türü", x.kind_name()));
    let mut slopes: Vec<f64> = x.slopes.iter().flatten().copied().collect();
    slopes.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    if !slopes.is_empty() {
        let words: Vec<String> = slopes
            .iter()
            .map(|s| kentos_geometry_core::geom::roof::slope_words(*s))
            .collect();
        // Typed, every sloping edge takes it; the gable ends stay.
        geo.push(Row::text("Eğim", words.join(" / ")).editor(roof_edit(ArchField::RoofSlope)));
    }
    let gables = x.slopes.iter().filter(|s| s.is_none()).count();
    if gables > 0 && gables < x.slopes.len() {
        geo.push(Row::text("Kalkan", format!("{gables} kenar")));
    }
    let eaves = kentos_native_application::geometry::storey_top(settings, x.arch.level.as_deref())
        .unwrap_or(0.0)
        + x.offset;
    let core: Vec<kentos_geometry_core::Vec2> = x
        .pts
        .iter()
        .map(|q| kentos_geometry_core::Vec2::new(q.x, q.y))
        .collect();
    let spec = kentos_geometry_core::geom::roof::RoofSpec {
        slopes: x.slopes.clone(),
        base: eaves,
        ..Default::default()
    };
    geo.push(Row::text(
        "Saçak kotu",
        kentos_geometry_core::geom::roof::level_words(eaves),
    ));
    if let Ok(rise) = kentos_geometry_core::geom::roof::ridge_rise(&core, &spec) {
        geo.push(Row::text(
            "Mahya kotu",
            kentos_geometry_core::geom::roof::level_words(eaves + rise),
        ));
        geo.push(metres("Mahya yüksekliği", rise));
    }
    geo.push(roof_length("Saçak", x.overhang, ArchField::Overhang));
    geo.push(
        Row::text("Kaplama", x.material_name())
            .editor(edit(Editor::Text(Field::Arch(slot, ArchField::Material)))),
    );
    // Its thickness (docs/adr/8071 §8): typed while it has no layers, else theirs together.
    if x.layers.is_empty() {
        geo.push(metres("Kalınlık", x.thickness_m()).editor(roof_edit(ArchField::RoofThickness)));
    } else {
        geo.push(Row {
            held: true,
            ..metres("Kalınlık", x.thickness_m())
        });
        geo.push(Row::note("Katmanlarının toplamı, çatı yüzüne dik"));
    }
    // Its gutter and snow guard (docs/adr/8044 §8; Sivas İmar Yönetmeliği 42/5): along its sloping eaves.
    geo.push(roof_length("Oluk", x.gutter, ArchField::Gutter));
    geo.push(roof_length(
        "Kar siperliği",
        x.snow_guard,
        ArchField::SnowGuard,
    ));
    // Its chimneys, vents and windows (docs/adr/8044 §6), numbered within their kind when more than one: each
    // one's size and a chimney's or a vent's top over ±0.00.
    if let kentos_geometry_core::entity::Shape::Roof { pts, roof: spec } =
        kentos_native_application::geometry::roof_shape(r, settings)
    {
        for (k, (part, core)) in x.parts.iter().zip(&spec.parts).enumerate() {
            let of_kind = x.parts.iter().filter(|p| p.kind == part.kind).count();
            let nth = x.parts[..=k].iter().filter(|p| p.kind == part.kind).count();
            let label = if of_kind > 1 {
                format!("{} {nth}", part.kind.label())
            } else {
                part.kind.label().to_owned()
            };
            let size = if part.kind == kentos_commands::RoofPartKind::Downpipe {
                format!("Ø{}", f.length(part.width))
            } else {
                format!("{} × {}", f.length_bare(part.width), f.length(part.depth))
            };
            let text = match kentos_geometry_core::geom::roof::part_top(&pts, &spec, core) {
                Some(top) => format!(
                    "{size} · tepesi {}",
                    kentos_geometry_core::geom::roof::level_words(top)
                ),
                None => size,
            };
            // Its size typed (“0,5 × 0,6”); its top follows.
            let k16 = u16::try_from(k).unwrap_or(u16::MAX);
            geo.push(Row::text(label, text).editor(edit(Editor::Text(Field::Arch(
                slot,
                ArchField::RoofPart(k16),
            )))));
        }
        // Parçayı sil: one of them taken away, the others kept, as one undo step.
        if !x.parts.is_empty() {
            let items = x
                .parts
                .iter()
                .enumerate()
                .map(|(k, part)| {
                    let nth = x.parts[..=k].iter().filter(|p| p.kind == part.kind).count();
                    let mut rest = x.parts.clone();
                    rest.remove(k);
                    Choice::Pick {
                        label: format!("{} {nth}", part.kind.label()),
                        swatch: None,
                        icon: None,
                        wide: false,
                        chosen: false,
                        enabled: !locked,
                        message: Message::Cad(crate::cad::Event::Properties(Event::Arch(
                            slot,
                            kentos_commands::ArchOperation::Set(Box::new(
                                kentos_commands::ArchChange {
                                    parts: Some(rest),
                                    ..Default::default()
                                },
                            )),
                        ))),
                    }
                })
                .collect();
            geo.push(
                Row::text("Parçayı sil", "Seçin").editor(edit(Editor::Select {
                    text: "Seçin…".to_owned(),
                    swatch: None,
                    icon: None,
                    items,
                })),
            );
        }
    }
    geo.push(metres("Çevre", length_of.unwrap_or(0.0)));
    geo.extend(area(area_of.unwrap_or(0.0)));
    geo
}
