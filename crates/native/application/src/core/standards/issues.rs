//! A standard's issues found in the drawing (standards.rs re-exports it).

use super::*;

/// The findings, in their order.
pub fn issues(doc: &Document, standard: &DrawingStandard) -> Vec<StandardIssue> {
    let tree = doc.layers();
    let mut all = Vec::new();
    leaves(tree.nodes(), &mut all);
    let mut out = Vec::new();
    let mut issue = |kind,
                     subject: &str,
                     layer: Option<&str>,
                     expected: Option<String>,
                     found: Option<String>,
                     objects: usize,
                     fixable: bool,
                     message: String| {
        out.push(StandardIssue {
            kind,
            subject: subject.to_owned(),
            layer: layer.map(str::to_owned),
            expected,
            found,
            objects: count(objects),
            fixable,
            message,
            state: StandardIssueState::Open,
            reason: None,
        });
    };
    // The standard's layers.
    for l in &standard.layers {
        let name = l.name.trim();
        let Some(n) = all.iter().find(|n| fold_name(&n.name) == fold_name(name)) else {
            issue(
                StandardIssueKind::MissingLayer,
                name,
                None,
                Some(name.to_owned()),
                None,
                0,
                true,
                format!("“{name}” katmanı çizimde yok; Standardı uygula onu ekler."),
            );
            continue;
        };
        let plot = n.plot != Some(false);
        // A named pattern takes precedence over the built-in fallback in the
        // renderer. The v1 standard describes only built-in types, so it
        // cannot decide which named definition is equivalent or replace it.
        if let Some(pattern) = n.style.line_pattern.as_deref() {
            issue(
                StandardIssueKind::LayerLineType,
                &n.name,
                Some(&n.id),
                Some(l.line_type.name().to_owned()),
                Some(pattern.to_owned()),
                0,
                false,
                format!(
                    "“{}” katmanı “{}” adlı özel çizgi tipini kullanıyor; standart {} istiyor. Çizgi tipini açıkça seçin; standart bu tanımı otomatik değiştirmez.",
                    n.name,
                    pattern,
                    l.line_type.label()
                ),
            );
        }
        let differences = [
            (
                StandardIssueKind::LayerColor,
                "rengi",
                fold_name(&l.color) == fold_name(&n.style.color),
                (l.color.clone(), n.style.color.clone()),
                (l.color.clone(), n.style.color.clone()),
            ),
            (
                StandardIssueKind::LayerLineType,
                "çizgi tipi",
                l.line_type == n.style.line_type,
                (
                    l.line_type.name().to_owned(),
                    n.style.line_type.name().to_owned(),
                ),
                (
                    l.line_type.label().to_owned(),
                    n.style.line_type.label().to_owned(),
                ),
            ),
            (
                StandardIssueKind::LayerWeight,
                "kalınlığı",
                (l.line_weight - n.style.line_weight).abs() <= 1e-9,
                (weight_text(l.line_weight), weight_text(n.style.line_weight)),
                (
                    format!("{} mm", weight_text(l.line_weight)),
                    format!("{} mm", weight_text(n.style.line_weight)),
                ),
            ),
            (
                StandardIssueKind::LayerPlot,
                "Yazdır'ı",
                l.plot == plot,
                (plot_text(l.plot).to_owned(), plot_text(plot).to_owned()),
                (plot_text(l.plot).to_owned(), plot_text(plot).to_owned()),
            ),
        ];
        for (kind, what, same, (expected, found), (want, have)) in differences {
            if !same {
                issue(
                    kind,
                    &n.name,
                    Some(&n.id),
                    Some(expected),
                    Some(found),
                    0,
                    true,
                    format!("“{}” katmanının {what} {have}, standartta {want}.", n.name),
                );
            }
        }
    }
    // The drawing's other layers.
    for n in &all {
        if standard_index(standard, &n.name).is_some() {
            continue;
        }
        if let Some(i) = belongs(standard, &n.name) {
            let to = standard.layers[i].name.trim();
            let locked = tree.is_locked(&n.id);
            let message = if locked {
                format!(
                    "“{}” katmanı standartta yok ve kilitli; kilidini açın, Standardı uygula nesnelerini “{to}” katmanına taşır.",
                    n.name
                )
            } else {
                format!(
                    "“{}” katmanı standartta yok; Standardı uygula nesnelerini “{to}” katmanına taşır.",
                    n.name
                )
            };
            issue(
                StandardIssueKind::LayerName,
                &n.name,
                Some(&n.id),
                Some(to.to_owned()),
                Some(n.name.clone()),
                0,
                !locked,
                message,
            );
        } else if !standard.naming.iter().any(|p| pattern_matches(p, &n.name)) {
            let message = if standard.naming.is_empty() {
                format!(
                    "“{}” adı standartta yok; katmanı yeniden adlandırın ya da Katmanları çevir'le bir standart katmana taşıyın.",
                    n.name
                )
            } else {
                format!(
                    "“{}” adı standartta yok ve {} adlarına uymuyor; katmanı yeniden adlandırın ya da Katmanları çevir'le bir standart katmana taşıyın.",
                    n.name,
                    standard.naming.join(", ")
                )
            };
            issue(
                StandardIssueKind::LayerName,
                &n.name,
                Some(&n.id),
                None,
                Some(n.name.clone()),
                0,
                false,
                message,
            );
        }
        if !standard.line_types.is_empty()
            && let Some(pattern) = n.style.line_pattern.as_deref()
        {
            issue(
                StandardIssueKind::LayerLineType,
                &n.name,
                Some(&n.id),
                Some(
                    standard
                        .line_types
                        .iter()
                        .map(|t| t.name())
                        .collect::<Vec<_>>()
                        .join(","),
                ),
                Some(pattern.to_owned()),
                0,
                false,
                format!(
                    "“{}” katmanı “{}” adlı özel çizgi tipini kullanıyor; standart yerleşik çizgi tipleri tarif ediyor. Eşlemeyi elle değerlendirin.",
                    n.name, pattern
                ),
            );
        }
        if !standard.line_types.is_empty() && !standard.line_types.contains(&n.style.line_type) {
            issue(
                StandardIssueKind::LayerLineType,
                &n.name,
                Some(&n.id),
                Some(
                    standard
                        .line_types
                        .iter()
                        .map(|t| t.name())
                        .collect::<Vec<_>>()
                        .join(","),
                ),
                Some(n.style.line_type.name().to_owned()),
                0,
                false,
                format!(
                    "“{}” katmanının çizgi tipi {}; standart yalnız {} çizgi tiplerini kullanır.",
                    n.name,
                    n.style.line_type.label(),
                    types_text(&standard.line_types)
                ),
            );
        }
    }
    // The fonts and the styles.
    let settings = doc.settings();
    if let Some(&first) = standard.fonts.first() {
        let font = settings.drawing_font.unwrap_or(DrawingFont::Barlow);
        if !standard.fonts.contains(&font) {
            issue(
                StandardIssueKind::ProjectFont,
                font_label(font),
                None,
                Some(font_id(first).to_owned()),
                Some(font_id(font).to_owned()),
                0,
                true,
                format!(
                    "Projenin yazı tipi {}; standart {} kullanır.",
                    font_label(font),
                    fonts_text(&standard.fonts)
                ),
            );
        }
    }
    for s in &settings.text_styles {
        let wanted = standard
            .text_styles
            .iter()
            .find(|t| fold_name(t.name.trim()) == fold_name(s.name.trim()));
        let expected = match wanted {
            Some(t) => Some(t.font),
            None => standard
                .fonts
                .first()
                .copied()
                .filter(|_| !standard.fonts.contains(&s.font)),
        };
        if let Some(f) = expected.filter(|f| *f != s.font) {
            issue(
                StandardIssueKind::TextFont,
                &s.name,
                None,
                Some(font_id(f).to_owned()),
                Some(font_id(s.font).to_owned()),
                0,
                true,
                format!(
                    "“{}” yazı stilinin yazı tipi {}, standartta {}.",
                    s.name,
                    font_label(s.font),
                    font_label(f)
                ),
            );
        }
        if let Some(height) = wanted.and_then(|t| t.height)
            && s.height.is_none_or(|found| (found - height).abs() > 1e-9)
        {
            let found = s
                .height
                .map(|h| format!("{h} mm"))
                .unwrap_or_else(|| "araç varsayılanı".to_owned());
            issue(
                StandardIssueKind::TextStyleHeight,
                &s.name,
                None,
                Some(format!("{height} mm")),
                Some(found.clone()),
                0,
                false,
                format!(
                    "“{}” yazı stilinin kâğıt yüksekliği {found}; standartta {height} mm. Stili elle düzenleyin.",
                    s.name
                ),
            );
        }
        if wanted.is_none() && !standard.text_styles.is_empty() {
            issue(
                StandardIssueKind::TextStyleName,
                &s.name,
                None,
                None,
                Some(s.name.clone()),
                0,
                false,
                format!(
                    "“{}” yazı stili standartta yok; yazılarını standardın bir stiline geçirin.",
                    s.name
                ),
            );
        }
    }
    for t in &standard.text_styles {
        let name = t.name.trim();
        if !settings
            .text_styles
            .iter()
            .any(|s| fold_name(s.name.trim()) == fold_name(name))
        {
            issue(
                StandardIssueKind::MissingTextStyle,
                name,
                None,
                Some(name.to_owned()),
                None,
                0,
                true,
                format!("“{name}” yazı stili projede yok; Standardı uygula onu ekler."),
            );
        }
    }
    for s in &settings.dimension_styles {
        if let Some(wanted) = standard
            .dimension_styles
            .iter()
            .find(|d| fold_name(d.name.trim()) == fold_name(s.name.trim()))
            && (s.height - wanted.height).abs() > 1e-9
        {
            issue(
                StandardIssueKind::DimensionStyleHeight,
                &s.name,
                None,
                Some(format!("{} mm", wanted.height)),
                Some(format!("{} mm", s.height)),
                0,
                false,
                format!(
                    "“{}” ölçü stilinin kâğıt yazı yüksekliği {} mm; standartta {} mm. Stili elle düzenleyin.",
                    s.name, s.height, wanted.height
                ),
            );
        }
        if !standard.dimension_styles.is_empty()
            && !standard
                .dimension_styles
                .iter()
                .any(|d| fold_name(d.name.trim()) == fold_name(s.name.trim()))
        {
            issue(
                StandardIssueKind::DimensionStyleName,
                &s.name,
                None,
                None,
                Some(s.name.clone()),
                0,
                false,
                format!(
                    "“{}” ölçü stili standartta yok; ölçülerini standardın bir stiline geçirin.",
                    s.name
                ),
            );
        }
    }
    for d in &standard.dimension_styles {
        let name = d.name.trim();
        if !settings
            .dimension_styles
            .iter()
            .any(|s| fold_name(s.name.trim()) == fold_name(name))
        {
            issue(
                StandardIssueKind::MissingDimensionStyle,
                name,
                None,
                Some(name.to_owned()),
                None,
                0,
                true,
                format!("“{name}” ölçü stili projede yok; Standardı uygula onu ekler."),
            );
        }
    }
    // The objects.
    let mut by_type = [0usize; 4];
    let mut named_types = std::collections::BTreeMap::<String, (String, usize)>::new();
    let mut own = 0usize;
    for e in doc.entities() {
        let b = e.base();
        if let Some(t) = b.look.line_type {
            by_type[LineType::ALL.iter().position(|x| *x == t).unwrap_or(0)] += 1;
        }
        if let Some(pattern) = b.look.line_pattern.as_deref() {
            let entry = named_types
                .entry(fold_name(pattern))
                .or_insert_with(|| (pattern.to_owned(), 0));
            entry.1 += 1;
        }
        if b.color.is_some()
            || b.line_weight.is_some()
            || b.look.line_type.is_some()
            || b.look.line_pattern.is_some()
        {
            own += 1;
        }
    }
    if !standard.line_types.is_empty() {
        // Definitions are checked once, not once per placement. A named
        // pattern inside a reusable block is not necessarily present on any
        // top-level object's base, including when the block is unused.
        for block in doc.blocks() {
            let mut patterns = std::collections::BTreeMap::<String, (String, usize)>::new();
            let mut types = [0usize; 4];
            for part in &block.entities {
                if let Some(name) = part.base().look.line_pattern.as_deref() {
                    let entry = patterns
                        .entry(fold_name(name))
                        .or_insert_with(|| (name.to_owned(), 0));
                    entry.1 += 1;
                } else if let Some(line_type) = part.base().look.line_type
                    && let Some(index) = LineType::ALL.iter().position(|t| *t == line_type)
                {
                    types[index] += 1;
                }
            }
            for (_, (name, pieces)) in patterns {
                issue(
                    StandardIssueKind::ObjectLineType,
                    &format!("Blok: {}", block.name),
                    None,
                    Some(types_text(&standard.line_types)),
                    Some(name.clone()),
                    0,
                    false,
                    format!(
                        "“{}” blok tanımındaki {pieces} parça “{name}” özel çizgi tipini kullanıyor; standart yalnız {} yerleşik çizgi tiplerini tanımlar. Tanım bir kez denetlendi; yerleştirme sayısı bu bulguya dahil değildir.",
                        block.name,
                        types_text(&standard.line_types)
                    ),
                );
            }
            for (index, line_type) in LineType::ALL.into_iter().enumerate() {
                let pieces = types[index];
                if pieces > 0 && !standard.line_types.contains(&line_type) {
                    issue(
                        StandardIssueKind::ObjectLineType,
                        &format!("Blok: {}", block.name),
                        None,
                        Some(types_text(&standard.line_types)),
                        Some(line_type.name().to_owned()),
                        0,
                        false,
                        format!(
                            "“{}” blok tanımındaki {pieces} parça {} çizgi tipini kullanıyor; standart yalnız {} çizgi tiplerini tanımlar. Tanım bir kez denetlendi; yerleştirme sayısı bu bulguya dahil değildir.",
                            block.name,
                            line_type.label(),
                            types_text(&standard.line_types)
                        ),
                    );
                }
            }
        }
        for (_, (name, objects)) in named_types {
            issue(
                StandardIssueKind::ObjectLineType,
                &name,
                None,
                Some(types_text(&standard.line_types)),
                Some(name.clone()),
                objects,
                false,
                format!(
                    "{objects} nesnenin kendi özel çizgi tipi “{name}”; standart yalnız {} yerleşik çizgi tiplerini tanımlar. Eşleme bilinmediği için çizgi tipini elle seçin.",
                    types_text(&standard.line_types)
                ),
            );
        }
        for (i, t) in LineType::ALL.into_iter().enumerate() {
            if by_type[i] > 0 && !standard.line_types.contains(&t) {
                issue(
                    StandardIssueKind::ObjectLineType,
                    t.label(),
                    None,
                    None,
                    Some(t.name().to_owned()),
                    by_type[i],
                    false,
                    format!(
                        "{} nesnenin kendi çizgi tipi {}; standart yalnız {} çizgi tiplerini kullanır.",
                        by_type[i],
                        t.label(),
                        types_text(&standard.line_types)
                    ),
                );
            }
        }
    }
    if standard.by_layer && own > 0 {
        issue(
            StandardIssueKind::OwnLook,
            "Katmana göre",
            None,
            None,
            None,
            own,
            false,
            format!(
                "{own} nesnenin kendi rengi, çizgi tipi ya da kalınlığı var; standartta nesneler görünüşünü katmanından alır. Özellik kopyala ya da Öznitelikler'in “Katmana göre”siyle düzeltin."
            ),
        );
    }
    if standard.by_layer {
        for block in doc.blocks() {
            let pieces = block
                .entities
                .iter()
                .filter(|part| {
                    let b = part.base();
                    b.color.is_some()
                        || b.line_weight.is_some()
                        || b.look.line_type.is_some()
                        || b.look.line_pattern.is_some()
                })
                .count();
            if pieces > 0 {
                issue(
                    StandardIssueKind::OwnLook,
                    &format!("Blok: {}", block.name),
                    None,
                    Some("Katmana göre".to_owned()),
                    Some(format!("{pieces} parça")),
                    0,
                    false,
                    format!(
                        "“{}” blok tanımındaki {pieces} parçada açıkça atanmış renk, çizgi tipi veya kalınlık var; standart katmana göre görünüş ister. Tanım bir kez denetlendi; yerleştirme sayısı bu bulguya dahil değildir.",
                        block.name
                    ),
                );
            }
        }
    }
    out
}

// ── cad.standards.check ─────────────────────────────────────────────────────

/// Checks `input`.
pub fn validate_check(_cx: &ExecutionContext<'_>, input: &StandardsCheck) -> CommandResult<()> {
    if let Err(stop) = standard_of(input.name.as_deref(), input.standard.as_ref()) {
        return stop.into();
    }
    checks::passed(check_resources(input.resources.as_ref()))
}

/// The report; the same as [`execute_check`].
pub fn plan_check(
    cx: &ExecutionContext<'_>,
    input: &StandardsCheck,
) -> CommandResult<StandardsReport> {
    report(cx.doc, input)
}

/// The report. Writes nothing.
pub fn execute_check(
    cx: &mut ExecutionContext<'_>,
    input: StandardsCheck,
) -> CommandResult<StandardsReport> {
    report(cx.doc, &input)
}

pub(super) fn report(doc: &Document, input: &StandardsCheck) -> CommandResult<StandardsReport> {
    checks::completed(checked_report(
        doc,
        input.name.as_deref(),
        input.standard.as_ref(),
        input.resources.as_ref(),
        input.origin.as_ref(),
    ))
}
