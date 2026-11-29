//! A standard's resources checked (standards.rs re-exports it).

use super::*;

pub(super) fn resource_issues(
    doc: &Document,
    resources: &kentos_commands::StandardResources,
) -> Result<Vec<StandardIssue>, Stop> {
    // Scan uses once. A standard may carry many named definitions; scanning a
    // large drawing for each definition would make a read-only check expensive.
    // A hatch keeps its own pattern geometry, so its name is a reference hint,
    // not a promise that replacing the project definition changes that hatch.
    let mut line_uses = std::collections::BTreeMap::<String, [usize; 4]>::new();
    let mut hatch_uses = std::collections::BTreeMap::<String, [usize; 2]>::new();
    let line_names: std::collections::BTreeSet<_> = resources
        .line_types
        .iter()
        .map(|item| item.name.trim().to_lowercase())
        .collect();
    let hatch_names: std::collections::BTreeSet<_> = resources
        .hatch_patterns
        .iter()
        .map(|item| item.name.trim().to_lowercase())
        .collect();
    if !line_names.is_empty() || !hatch_names.is_empty() {
        if !line_names.is_empty() {
            let mut layer_leaves = Vec::new();
            leaves(doc.layers().nodes(), &mut layer_leaves);
            for layer in layer_leaves {
                if let Some(name) = layer.style.line_pattern.as_deref() {
                    let key = name.trim().to_lowercase();
                    if line_names.contains(&key) {
                        line_uses.entry(key).or_default()[0] += 1;
                    }
                }
            }
            for state in &doc.settings().layer_states {
                for node in &state.nodes {
                    if let Some(name) = node
                        .style
                        .as_ref()
                        .and_then(|style| style.line_pattern.as_deref())
                    {
                        let key = name.trim().to_lowercase();
                        if line_names.contains(&key) {
                            line_uses.entry(key).or_default()[1] += 1;
                        }
                    }
                }
            }
        }
        let mut record_entity = |entity: &kentos_commands::Entity, direct: bool| {
            if !line_names.is_empty()
                && let Some(name) = entity.base().look.line_pattern.as_deref()
            {
                let key = name.trim().to_lowercase();
                if line_names.contains(&key) {
                    line_uses.entry(key).or_default()[if direct { 2 } else { 3 }] += 1;
                }
            }
            if !hatch_names.is_empty()
                && let kentos_commands::Entity::Hatch(hatch) = entity
                && let Some(name) = hatch.pattern.name.as_deref()
            {
                let key = name.trim().to_lowercase();
                if hatch_names.contains(&key) {
                    hatch_uses.entry(key).or_default()[if direct { 0 } else { 1 }] += 1;
                }
            }
        };
        for entity in doc.entities() {
            record_entity(entity, true);
        }
        for block in doc.blocks() {
            for entity in &block.entities {
                record_entity(entity, false);
            }
        }
    }
    // Named annotation styles are linked by their local IDs, not by the
    // office package's IDs. Count references once for all requested styles.
    let mut text_uses = std::collections::BTreeMap::<String, [usize; 2]>::new();
    let mut dimension_uses = std::collections::BTreeMap::<String, [usize; 2]>::new();
    let mut leader_uses = std::collections::BTreeMap::<String, [usize; 2]>::new();
    let mut line_type_style_uses = std::collections::BTreeMap::<String, usize>::new();
    if !resources.text_style_definitions.is_empty()
        || !resources.dimension_style_definitions.is_empty()
        || !resources.leader_styles.is_empty()
    {
        let mut record_style = |entity: &kentos_commands::Entity, direct: bool| {
            let index = if direct { 0 } else { 1 };
            match entity {
                kentos_commands::Entity::Text(text) => {
                    if let Some(id) = &text.face.text_style {
                        text_uses.entry(id.clone()).or_default()[index] += 1;
                    }
                }
                kentos_commands::Entity::Dimension(dimension) => {
                    if let Some(id) = &dimension.look.dim_style {
                        dimension_uses.entry(id.clone()).or_default()[index] += 1;
                    }
                }
                kentos_commands::Entity::Leader(leader) => {
                    if let Some(id) = &leader.leader_style {
                        leader_uses.entry(id.clone()).or_default()[index] += 1;
                    }
                }
                _ => {}
            }
        };
        for entity in doc.entities() {
            record_style(entity, true);
        }
        for block in doc.blocks() {
            for entity in &block.entities {
                record_style(entity, false);
            }
        }
        if !resources.text_style_definitions.is_empty() {
            for line_type in &doc.settings().line_types {
                let mut names = std::collections::BTreeSet::new();
                for element in &line_type.elements {
                    if let Some(text) = &element.text {
                        names.insert(text.style.to_ascii_lowercase());
                    }
                }
                for name in names {
                    *line_type_style_uses.entry(name).or_default() += 1;
                }
            }
        }
    }
    let mut block_uses = std::collections::BTreeMap::<kentos_commands::BlockId, [usize; 2]>::new();
    let local_blocks: std::collections::BTreeMap<_, _> = if resources.blocks.is_empty() {
        Default::default()
    } else {
        for entity in doc.entities() {
            if let kentos_commands::Entity::Insert(insert) = entity {
                block_uses.entry(insert.block).or_default()[0] += 1;
            }
        }
        for block in doc.blocks() {
            for entity in &block.entities {
                if let kentos_commands::Entity::Insert(insert) = entity {
                    block_uses.entry(insert.block).or_default()[1] += 1;
                }
            }
        }
        doc.blocks()
            .iter()
            .map(|block| (kentos_commands::blocks::name_key(&block.name), block))
            .collect()
    };
    fn unit_name(unit: kentos_commands::BlockUnits) -> &'static str {
        use kentos_commands::BlockUnits as U;
        match unit {
            U::Mm => "mm",
            U::Cm => "cm",
            U::M => "m",
            U::In => "in",
            U::Ft => "ft",
            U::Unitless => "Birimsiz",
        }
    }
    fn resource_geometry<T: serde::Serialize>(item: &T) -> serde_json::Value {
        let mut value = serde_json::to_value(item).unwrap_or_default();
        if let Some(object) = value.as_object_mut() {
            for field in ["id", "name", "description", "source"] {
                object.remove(field);
            }
        }
        value
    }
    let mut issues = Vec::new();
    for expected in &resources.line_types {
        let [layers, states, objects, block_parts] = line_uses
            .get(&expected.name.trim().to_lowercase())
            .copied()
            .unwrap_or_default();
        let impact = format!(
            " Bu ad {layers} katmanda, {states} kayıtlı katman durumunda, {objects} doğrudan nesnede ve {block_parts} blok parçasında kullanılıyor."
        );
        let found = doc
            .settings()
            .line_types
            .iter()
            .find(|item| item.name.to_lowercase() == expected.name.to_lowercase());
        let (kind, message, found_value) = match found {
            None => (
                StandardIssueKind::MissingLineTypeDefinition,
                format!(
                    "“{}” çizgi tipi çizimde yok; kaynağı inceleyip açıkça yükleyin.{impact}",
                    expected.name,
                ),
                None,
            ),
            Some(found)
                if !style_differences(&resource_geometry(expected), &resource_geometry(found))
                    .is_empty() =>
            {
                (
                    StandardIssueKind::LineTypeDefinition,
                    format!(
                        "“{}” çizgi tipinin içeriği ofis standardından farklı; eşlemeyi veya değişimi açıkça inceleyin.{impact}",
                        expected.name,
                    ),
                    Some(resource_geometry(found).to_string()),
                )
            }
            Some(_) => continue,
        };
        issues.push(StandardIssue {
            kind,
            subject: expected.name.clone(),
            layer: None,
            expected: Some(resource_geometry(expected).to_string()),
            found: found_value,
            objects: count(objects),
            fixable: false,
            message,
            state: StandardIssueState::Open,
            reason: None,
        });
    }
    for expected in &resources.hatch_patterns {
        let [objects, block_parts] = hatch_uses
            .get(&expected.name.trim().to_lowercase())
            .copied()
            .unwrap_or_default();
        let impact = format!(
            " Bu ad {objects} doğrudan taramada ve {block_parts} blok parçasında geçiyor; taramalar kendi desen geometrilerini saklar."
        );
        let found = doc
            .settings()
            .hatch_patterns
            .iter()
            .find(|item| item.name.to_lowercase() == expected.name.to_lowercase());
        let (kind, message, found_value) = match found {
            None => (
                StandardIssueKind::MissingHatchPatternDefinition,
                format!(
                    "“{}” tarama deseni çizimde yok; kaynağı inceleyip açıkça yükleyin.{impact}",
                    expected.name,
                ),
                None,
            ),
            Some(found)
                if !style_differences(&resource_geometry(expected), &resource_geometry(found))
                    .is_empty() =>
            {
                (
                    StandardIssueKind::HatchPatternDefinition,
                    format!(
                        "“{}” tarama deseninin içeriği ofis standardından farklı; eşlemeyi veya değişimi açıkça inceleyin.{impact}",
                        expected.name,
                    ),
                    Some(resource_geometry(found).to_string()),
                )
            }
            Some(_) => continue,
        };
        issues.push(StandardIssue {
            kind,
            subject: expected.name.clone(),
            layer: None,
            expected: Some(resource_geometry(expected).to_string()),
            found: found_value,
            objects: count(objects),
            fixable: false,
            message,
            state: StandardIssueState::Open,
            reason: None,
        });
    }
    for expected in &resources.blocks {
        let found = local_blocks
            .get(&kentos_commands::blocks::name_key(&expected.name))
            .copied();
        // Direct placements and references inside other block definitions are
        // distinct: replacing a definition can affect both. Never infer that
        // matching publication metadata proves its geometry is identical.
        let [direct_placements, nested_references] = found
            .and_then(|block| block_uses.get(&block.id))
            .copied()
            .unwrap_or_default();
        let impact = format!(
            " Çizimde {direct_placements} doğrudan yerleştirme ve blok tanımlarında {nested_references} iç başvuru var."
        );
        let expected_publication = serde_json::json!({"publication": &expected.publication});
        let Some(found) = found else {
            issues.push(StandardIssue {
                kind: StandardIssueKind::MissingBlockReference,
                subject: expected.name.clone(),
                layer: None,
                expected: Some(resource_geometry(expected).to_string()),
                found: None,
                objects: 0,
                fixable: false,
                message: format!(
                    "“{}” yayımlanmış bloğu çizimde yok; kitaplıktan açıkça yükleyin.{impact}",
                    expected.name,
                ),
                state: StandardIssueState::Open,
                reason: None,
            });
            continue;
        };
        let publication = found
            .card
            .as_ref()
            .and_then(|card| card.publication.as_ref());
        let actual_publication = serde_json::json!({"publication": publication});
        if actual_publication != expected_publication {
            issues.push(StandardIssue {
                kind: StandardIssueKind::BlockPublication,
                subject: expected.name.clone(),
                layer: None,
                expected: Some(expected_publication.to_string()),
                found: Some(actual_publication.to_string()),
                objects: count(direct_placements),
                fixable: false,
                message: format!(
                    "“{}” bloğunun yayın kimliği veya sürümü ofis standardından farklı; eşlemeyi inceleyin.{impact}",
                    expected.name,
                ),
                state: StandardIssueState::Open,
                reason: None,
            });
        }
        if let Some(unit) = expected.units.filter(|unit| found.units != Some(*unit)) {
            issues.push(StandardIssue {
                kind: StandardIssueKind::BlockUnit,
                subject: expected.name.clone(),
                layer: None,
                expected: Some(unit_name(unit).to_owned()),
                found: Some(found.units.map_or("Belirtilmemiş", unit_name).to_owned()),
                objects: count(direct_placements),
                fixable: false,
                message: format!(
                    "“{}” bloğunun çizim birimi ofis standardından farklı; ölçeği veya bloğu kendiliğinden değiştirmeyin.{impact}",
                    expected.name,
                ),
                state: StandardIssueState::Open,
                reason: None,
            });
        }
    }
    for expected in &resources.leader_styles {
        let found =
            doc.settings().leader_styles.iter().find(|item| {
                item.name.trim().to_lowercase() == expected.name.trim().to_lowercase()
            });
        let expected_value = resource_geometry(expected);
        let [direct, block_parts] = found
            .and_then(|item| leader_uses.get(&item.id))
            .copied()
            .unwrap_or_default();
        let impact = if found.is_some() {
            format!(
                " Bu yerel stil {direct} doğrudan kılavuzda ve {block_parts} blok parçasında kullanılıyor."
            )
        } else {
            String::new()
        };
        let (kind, message, found_value) = match found {
            None => (
                StandardIssueKind::MissingLeaderStyleDefinition,
                format!(
                    "“{}” kılavuz stili çizimde yok; stili açıkça kurun.",
                    expected.name
                ),
                None,
            ),
            Some(found)
                if !leader_style_differences(&resource_geometry(found), &expected_value)
                    .is_empty() =>
            {
                (
                    StandardIssueKind::LeaderStyleDefinition,
                    format!(
                        "“{}” kılavuz stilinin görünüşü ofis standardından farklı; değişimi açıkça inceleyin.{impact}",
                        expected.name,
                    ),
                    Some(resource_geometry(found).to_string()),
                )
            }
            Some(_) => continue,
        };
        issues.push(StandardIssue {
            kind,
            subject: expected.name.clone(),
            layer: None,
            expected: Some(expected_value.to_string()),
            found: found_value,
            objects: count(direct),
            fixable: false,
            message,
            state: StandardIssueState::Open,
            reason: None,
        });
    }
    for expected in &resources.text_style_definitions {
        let found =
            doc.settings().text_styles.iter().find(|item| {
                item.name.trim().to_lowercase() == expected.name.trim().to_lowercase()
            });
        let expected_value = resource_appearance(expected);
        let [direct, block_parts] = found
            .and_then(|item| text_uses.get(&item.id))
            .copied()
            .unwrap_or_default();
        let line_types = found
            .and_then(|item| line_type_style_uses.get(&item.name.to_ascii_lowercase()))
            .copied()
            .unwrap_or_default();
        let impact = if found.is_some() {
            format!(
                " Bu yerel stil {direct} doğrudan yazıda, {block_parts} blok parçasında ve {line_types} çizgi tipi tanımında kullanılıyor."
            )
        } else {
            String::new()
        };
        let (kind, message, found_value) = match found {
            None => (
                StandardIssueKind::MissingTextStyleDefinition,
                format!(
                    "“{}” yazı stili çizimde yok; stili açıkça kurun.",
                    expected.name
                ),
                None,
            ),
            Some(found)
                if !style_differences(&resource_appearance(found), &expected_value).is_empty() =>
            {
                (
                    StandardIssueKind::TextStyleDefinition,
                    format!(
                        "“{}” yazı stilinin tam tanımı ofis standardından farklı; değişimi açıkça inceleyin.{impact}",
                        expected.name
                    ),
                    Some(resource_appearance(found).to_string()),
                )
            }
            Some(_) => continue,
        };
        issues.push(StandardIssue {
            kind,
            subject: expected.name.clone(),
            layer: None,
            expected: Some(expected_value.to_string()),
            found: found_value,
            objects: count(direct),
            fixable: false,
            message,
            state: StandardIssueState::Open,
            reason: None,
        });
    }
    for expected in &resources.dimension_style_definitions {
        let found =
            doc.settings().dimension_styles.iter().find(|item| {
                item.name.trim().to_lowercase() == expected.name.trim().to_lowercase()
            });
        let expected_value = resource_appearance(expected);
        let [direct, block_parts] = found
            .and_then(|item| dimension_uses.get(&item.id))
            .copied()
            .unwrap_or_default();
        let impact = if found.is_some() {
            format!(
                " Bu yerel stil {direct} doğrudan ölçüde ve {block_parts} blok parçasında kullanılıyor."
            )
        } else {
            String::new()
        };
        let (kind, message, found_value) = match found {
            None => (
                StandardIssueKind::MissingDimensionStyleDefinition,
                format!(
                    "“{}” ölçü stili çizimde yok; stili açıkça kurun.",
                    expected.name
                ),
                None,
            ),
            Some(found)
                if !style_differences(&resource_appearance(found), &expected_value).is_empty() =>
            {
                (
                    StandardIssueKind::DimensionStyleDefinition,
                    format!(
                        "“{}” ölçü stilinin tam tanımı ofis standardından farklı; değişimi açıkça inceleyin.{impact}",
                        expected.name
                    ),
                    Some(resource_appearance(found).to_string()),
                )
            }
            Some(_) => continue,
        };
        issues.push(StandardIssue {
            kind,
            subject: expected.name.clone(),
            layer: None,
            expected: Some(expected_value.to_string()),
            found: found_value,
            objects: count(direct),
            fixable: false,
            message,
            state: StandardIssueState::Open,
            reason: None,
        });
    }
    // Table styles (docs/adr/1126 §6): by name, every cell style compared; the tables that follow a differing local
    // style are its impact (direct tables in `objects`, those inside block definitions in the message).
    if !resources.table_style_definitions.is_empty() {
        let mut table_uses = std::collections::BTreeMap::<&str, [usize; 2]>::new();
        let defined = doc
            .blocks()
            .iter()
            .flat_map(|b| b.entities.iter().map(|e| (e, 1)));
        for (entity, index) in doc.entities().map(|e| (e, 0)).chain(defined) {
            if let kentos_commands::Entity::Table(t) = entity
                && let Some(id) = t.table_style.as_deref()
            {
                table_uses.entry(id).or_default()[index] += 1;
            }
        }
        for expected in &resources.table_style_definitions {
            let found = doc.settings().table_styles.iter().find(|item| {
                item.name.trim().to_lowercase() == expected.name.trim().to_lowercase()
            });
            let expected_value = resource_appearance(expected);
            let [direct, block_parts] = found
                .and_then(|item| table_uses.get(item.id.as_str()))
                .copied()
                .unwrap_or_default();
            let (kind, message, found_value) = match found {
                None => (
                    StandardIssueKind::MissingTableStyleDefinition,
                    format!(
                        "“{}” tablo stili çizimde yok; stili açıkça kurun.",
                        expected.name
                    ),
                    None,
                ),
                Some(found)
                    if !style_differences(&resource_appearance(found), &expected_value)
                        .is_empty() =>
                {
                    (
                        StandardIssueKind::TableStyleDefinition,
                        format!(
                            "“{}” tablo stilinin hücre stilleri ofis standardından farklı; değişimi açıkça inceleyin. Bu yerel stil {direct} doğrudan tabloda ve {block_parts} blok parçasında kullanılıyor.",
                            expected.name
                        ),
                        Some(resource_appearance(found).to_string()),
                    )
                }
                Some(_) => continue,
            };
            issues.push(StandardIssue {
                kind,
                subject: expected.name.clone(),
                layer: None,
                expected: Some(expected_value.to_string()),
                found: found_value,
                objects: count(direct),
                fixable: false,
                message,
                state: StandardIssueState::Open,
                reason: None,
            });
        }
    }
    if !resources.sheet_templates.is_empty()
        && let Some(sheets) = doc.sheets()
    {
        // A sheet records the source revision it was made from. The
        // standard checks that provenance without altering the layout.
        let (book, _) = kentos_sheet::project::read_project_sheets(sheets)
            .map_err(|e| fail(&e.code, e.message, "sheets"))?;
        for sheet in &book.sheets {
            let Some(origin) = &sheet.origin else {
                continue;
            };
            let approved = resources
                .sheet_templates
                .iter()
                .find(|item| item.template_id.to_lowercase() == origin.template_id.to_lowercase());
            if approved.is_some_and(|item| item.revision == origin.revision) {
                continue;
            }
            issues.push(StandardIssue {
                kind: StandardIssueKind::SheetTemplateOrigin,
                subject: approved
                    .map_or_else(|| origin.template_id.clone(), |item| item.template_id.clone()),
                layer: None,
                expected: approved
                    .map(|item| format!("{} · sürüm {}", item.template_id, item.revision)),
                found: Some(format!("{} · sürüm {}", origin.template_id, origin.revision)),
                objects: 0,
                fixable: false,
                message: format!(
                    "“{}” paftasının şablon kökeni ofis standardındaki onaylı şablon sürümüyle uyuşmuyor; pafta kendiliğinden yeniden oluşturulmaz.",
                    sheet.name
                ),
                state: StandardIssueState::Open,
                reason: None,
            });
        }
    }
    Ok(issues)
}

// ── cad.standards.apply ─────────────────────────────────────────────────────
