//! `cad.standards.check` v1 and `cad.standards.apply` v1 (docs/adr/0312
//! §2–§3): what a drawing breaks of a drawing standard, and the separate,
//! planned fix. The check writes nothing; its findings come in the
//! standard's layers' order, then the drawing's other layers in the tree's,
//! then the project's font and its styles, then the objects. The apply merges
//! the layers that belong to a standard layer into it (Katmanları çevir's
//! write), adds the standard layers the drawing lacks, gives the others their
//! look and Yazdır (one undo step “Standardı uygula”), then the fonts and
//! the missing styles (project settings, docs/adr/0183). The shared cases
//! are `fixtures/commands/v1/cad.standards.{check,apply}.json`
//! (`scripts/fixtures/standards_cases.py`).

// Parts of this file in their own files, at their old paths.
#[path = "standards/issues.rs"]
mod issues;
pub use issues::*;
#[path = "standards/resources.rs"]
mod resources;
use resources::*;

use kentos_commands::{
    CommandResult, CommandWarning, DimensionStyleDef, DrawingFont, DrawingStandard, LayerNode,
    LayerNodeType, LayerStyle, LayersTranslate, LineType, StandardConflict, StandardIssue,
    StandardIssueKind, StandardIssueState, StandardOrigin, StandardProvenance, StandardsApplied,
    StandardsApply, StandardsCheck, StandardsConflicts, StandardsConflictsReport, StandardsReport,
    StandardsResolve, StandardsResolved, TextStyleDef, TranslateRule, built_in_standard,
    built_in_standards, fold_name, font_id, font_label, pattern_matches, standard_problem,
};
use kentos_domain::{Document, NewLayer, Uuid};

use crate::checks::{self, Stop, error, fail};
use crate::{ExecutionContext, codes, layers_translate, style_tables};

/// The step's name.
pub const APPLY: &str = "Standardı uygula";

/// `cad.standards.check`'s operations as the registry calls them.
pub mod check {
    pub use super::{execute_check as execute, plan_check as plan, validate_check as validate};
}

/// `cad.standards.apply`'s operations as the registry calls them.
pub mod apply {
    pub use super::{execute_apply as execute, plan_apply as plan, validate_apply as validate};
}

pub mod conflicts {
    pub use super::{
        execute_conflicts as execute, plan_conflicts as plan, validate_conflicts as validate,
    };
}

pub mod resolve {
    pub use super::{
        execute_resolve as execute, plan_resolve as plan, validate_resolve as validate,
    };
}

pub fn validate_resolve(cx: &ExecutionContext<'_>, _input: &StandardsResolve) -> CommandResult<()> {
    match read_project_packages(cx.doc) {
        Ok(packages) if packages.is_empty() => fail(
            codes::NO_STANDARD,
            "Projeye bağlı standart yok.".into(),
            "standardDocs",
        )
        .into(),
        Ok(_) => CommandResult::Completed {
            output: (),
            warnings: Vec::new(),
        },
        Err(stop) => stop.into(),
    }
}

pub fn plan_resolve(
    cx: &ExecutionContext<'_>,
    _input: &StandardsResolve,
) -> CommandResult<StandardsResolved> {
    resolve_project(cx.doc)
}

pub fn execute_resolve(
    cx: &mut ExecutionContext<'_>,
    _input: StandardsResolve,
) -> CommandResult<StandardsResolved> {
    resolve_project(cx.doc)
}

pub(crate) fn resolve_project(doc: &Document) -> CommandResult<StandardsResolved> {
    use std::collections::BTreeSet;
    let packages = match read_project_packages(doc) {
        Ok(packages) if !packages.is_empty() => packages,
        Ok(_) => {
            return fail(
                codes::NO_STANDARD,
                "Projeye bağlı standart yok.".into(),
                "standardDocs",
            )
            .into();
        }
        Err(stop) => return stop.into(),
    };
    let mut result = packages[0].standard.clone();
    let origin = |package: &kentos_commands::StandardPackage| StandardOrigin {
        id: package.id.clone(),
        revision: package.revision.clone(),
    };
    let first_origin = origin(&packages[0]);
    let mut resources = kentos_commands::StandardResources::default();
    let mut provenance = StandardProvenance {
        rules: first_origin.clone(),
        layers: result
            .layers
            .iter()
            .map(|item| (item.name.clone(), first_origin.clone()))
            .collect(),
        text_styles: result
            .text_styles
            .iter()
            .map(|item| (item.name.clone(), first_origin.clone()))
            .collect(),
        dimension_styles: result
            .dimension_styles
            .iter()
            .map(|item| (item.name.clone(), first_origin.clone()))
            .collect(),
        line_types: Default::default(),
        hatch_patterns: Default::default(),
        blocks: Default::default(),
        sheet_templates: Default::default(),
        leader_styles: Default::default(),
        text_style_definitions: Default::default(),
        dimension_style_definitions: Default::default(),
        tool_palettes: Default::default(),
        table_style_definitions: Default::default(),
    };
    let mut layers: BTreeSet<_> = result
        .layers
        .iter()
        .map(|item| fold_name(item.name.trim()))
        .collect();
    let mut texts: BTreeSet<_> = result
        .text_styles
        .iter()
        .map(|item| fold_name(item.name.trim()))
        .collect();
    let mut dimensions: BTreeSet<_> = result
        .dimension_styles
        .iter()
        .map(|item| fold_name(item.name.trim()))
        .collect();
    let mut line_types = BTreeSet::new();
    let mut hatch_patterns = BTreeSet::new();
    let mut blocks = BTreeSet::new();
    let mut sheet_templates = BTreeSet::new();
    let mut leader_styles = BTreeSet::new();
    let mut text_style_definitions = BTreeSet::new();
    let mut dimension_style_definitions = BTreeSet::new();
    let mut tool_palettes = BTreeSet::new();
    let mut table_style_definitions = BTreeSet::new();
    for package in &packages {
        let Some(source) = &package.resources else {
            continue;
        };
        for item in &source.line_types {
            if line_types.insert(item.name.trim().to_lowercase()) {
                provenance
                    .line_types
                    .insert(item.name.clone(), origin(package));
                resources.line_types.push(item.clone());
            }
        }
        for item in &source.hatch_patterns {
            if hatch_patterns.insert(item.name.trim().to_lowercase()) {
                provenance
                    .hatch_patterns
                    .insert(item.name.clone(), origin(package));
                resources.hatch_patterns.push(item.clone());
            }
        }
        for item in &source.blocks {
            if blocks.insert(kentos_commands::blocks::name_key(&item.name)) {
                provenance.blocks.insert(item.name.clone(), origin(package));
                resources.blocks.push(item.clone());
            }
        }
        for item in &source.sheet_templates {
            if sheet_templates.insert(item.template_id.to_lowercase()) {
                provenance
                    .sheet_templates
                    .insert(item.template_id.clone(), origin(package));
                resources.sheet_templates.push(item.clone());
            }
        }
        for item in &source.leader_styles {
            if leader_styles.insert(item.name.trim().to_lowercase()) {
                provenance
                    .leader_styles
                    .insert(item.name.clone(), origin(package));
                resources.leader_styles.push(item.clone());
            }
        }
        for item in &source.text_style_definitions {
            if text_style_definitions.insert(item.name.trim().to_lowercase()) {
                provenance
                    .text_style_definitions
                    .insert(item.name.clone(), origin(package));
                resources.text_style_definitions.push(item.clone());
            }
        }
        for item in &source.dimension_style_definitions {
            if dimension_style_definitions.insert(item.name.trim().to_lowercase()) {
                provenance
                    .dimension_style_definitions
                    .insert(item.name.clone(), origin(package));
                resources.dimension_style_definitions.push(item.clone());
            }
        }
        // Office tool palettes (docs/adr/1014): an id once, the first standard's.
        for item in &source.tool_palettes {
            if tool_palettes.insert(item.id.to_lowercase()) {
                provenance
                    .tool_palettes
                    .insert(item.id.clone(), origin(package));
                resources.tool_palettes.push(item.clone());
            }
        }
        // Table styles (docs/adr/1126 §6): a name once, case aside, the first standard's.
        for item in &source.table_style_definitions {
            if table_style_definitions.insert(item.name.trim().to_lowercase()) {
                provenance
                    .table_style_definitions
                    .insert(item.name.clone(), origin(package));
                resources.table_style_definitions.push(item.clone());
            }
        }
    }
    for package in packages.iter().skip(1) {
        for item in &package.standard.layers {
            if layers.insert(fold_name(item.name.trim())) {
                provenance.layers.insert(item.name.clone(), origin(package));
                result.layers.push(item.clone());
            }
        }
        for item in &package.standard.text_styles {
            if texts.insert(fold_name(item.name.trim())) {
                provenance
                    .text_styles
                    .insert(item.name.clone(), origin(package));
                result.text_styles.push(item.clone());
            }
        }
        for item in &package.standard.dimension_styles {
            if dimensions.insert(fold_name(item.name.trim())) {
                provenance
                    .dimension_styles
                    .insert(item.name.clone(), origin(package));
                result.dimension_styles.push(item.clone());
            }
        }
    }
    result.name = "Projeye bağlı standartlar".into();
    result.description = format!(
        "Genel kurallar ilk kaynaktan, her adlı tanım ilk bulunduğu kaynaktan alınır. İlk kaynak: {}.",
        packages[0].id
    );
    if let Some(why) = standard_problem(&result) {
        return fail(codes::INVALID_STANDARD, why, "standardDocs").into();
    }
    CommandResult::Completed {
        output: StandardsResolved {
            standard: result,
            resources,
            sources: packages.into_iter().map(|p| p.id).collect(),
            provenance,
            revision: doc.revision().to_string(),
        },
        warnings: Vec::new(),
    }
}

pub fn validate_conflicts(
    _cx: &ExecutionContext<'_>,
    _input: &StandardsConflicts,
) -> CommandResult<()> {
    CommandResult::Completed {
        output: (),
        warnings: Vec::new(),
    }
}

pub fn plan_conflicts(
    cx: &ExecutionContext<'_>,
    _input: &StandardsConflicts,
) -> CommandResult<StandardsConflictsReport> {
    project_conflicts(cx.doc)
}

pub fn execute_conflicts(
    cx: &mut ExecutionContext<'_>,
    _input: StandardsConflicts,
) -> CommandResult<StandardsConflictsReport> {
    project_conflicts(cx.doc)
}

fn read_project_packages(doc: &Document) -> Result<Vec<kentos_commands::StandardPackage>, Stop> {
    let mut packages = Vec::new();
    for (index, document) in doc.settings().standard_docs.iter().enumerate() {
        match kentos_commands::parse_standard_document(document.text.as_bytes()) {
            Ok((_, Some(package))) => packages.push(package),
            Ok((_, None)) => {
                return Err(fail(
                    codes::INVALID_STANDARD,
                    "Bağlı standart sürümlü değil.".into(),
                    &format!("standardDocs[{index}]"),
                ));
            }
            Err(why) => {
                return Err(fail(
                    codes::INVALID_STANDARD,
                    why,
                    &format!("standardDocs[{index}]"),
                ));
            }
        }
    }
    Ok(packages)
}

fn project_conflicts(doc: &Document) -> CommandResult<StandardsConflictsReport> {
    use std::collections::BTreeMap;
    fn values(fields: &[String], value: serde_json::Value) -> BTreeMap<String, serde_json::Value> {
        fields
            .iter()
            .map(|field| {
                (
                    field.clone(),
                    value.get(field).cloned().unwrap_or(serde_json::Value::Null),
                )
            })
            .collect()
    }
    fn global_rules(standard: &DrawingStandard) -> serde_json::Value {
        serde_json::json!({"naming":standard.naming, "fonts":standard.fonts,
            "lineTypes":standard.line_types, "byLayer":standard.by_layer})
    }
    fn layer_values(layer: &kentos_commands::StandardLayer) -> serde_json::Value {
        serde_json::json!({"color":layer.color, "lineType":layer.line_type,
            "lineWeight":layer.line_weight, "plot":layer.plot, "from":layer.from})
    }
    let packages = match read_project_packages(doc) {
        Ok(packages) => packages,
        Err(stop) => return stop.into(),
    };
    let mut layers: BTreeMap<String, (&String, &kentos_commands::StandardLayer)> = BTreeMap::new();
    let mut texts: BTreeMap<String, (&String, &kentos_commands::StandardTextStyle)> =
        BTreeMap::new();
    let mut dimensions: BTreeMap<String, (&String, &kentos_commands::StandardDimensionStyle)> =
        BTreeMap::new();
    let mut line_types: BTreeMap<String, (&String, &kentos_commands::LineTypeDef)> =
        BTreeMap::new();
    let mut hatch_patterns: BTreeMap<String, (&String, &kentos_commands::HatchPatternDef)> =
        BTreeMap::new();
    let mut blocks: BTreeMap<String, (&String, &kentos_commands::StandardBlockReference)> =
        BTreeMap::new();
    let mut sheet_templates: BTreeMap<
        String,
        (&String, &kentos_commands::StandardSheetTemplateReference),
    > = BTreeMap::new();
    let mut leader_styles: BTreeMap<String, (&String, &kentos_commands::LeaderStyleDef)> =
        BTreeMap::new();
    let mut text_style_definitions: BTreeMap<String, (&String, &kentos_commands::TextStyleDef)> =
        BTreeMap::new();
    let mut dimension_style_definitions: BTreeMap<
        String,
        (&String, &kentos_commands::DimensionStyleDef),
    > = BTreeMap::new();
    let mut table_style_definitions: BTreeMap<String, (&String, &kentos_commands::TableStyleDef)> =
        BTreeMap::new();
    let mut conflicts = Vec::new();
    for package in &packages {
        if let Some(first) = packages.first().filter(|first| first.id != package.id) {
            let mut fields = Vec::new();
            if first.standard.naming != package.standard.naming {
                fields.push("naming".into());
            }
            if first.standard.fonts != package.standard.fonts {
                fields.push("fonts".into());
            }
            if first.standard.line_types != package.standard.line_types {
                fields.push("lineTypes".into());
            }
            if first.standard.by_layer != package.standard.by_layer {
                fields.push("byLayer".into());
            }
            if !fields.is_empty() {
                let first_values = values(&fields, global_rules(&first.standard));
                let later_values = values(&fields, global_rules(&package.standard));
                conflicts.push(StandardConflict {
                    kind: "rules".into(),
                    name: "Genel kurallar".into(),
                    first_id: first.id.clone(),
                    later_id: package.id.clone(),
                    fields,
                    first_values,
                    later_values,
                });
            }
        }
        for layer in &package.standard.layers {
            let key = fold_name(layer.name.trim());
            if let Some((first_id, first)) = layers.get(&key) {
                let first: &kentos_commands::StandardLayer = first;
                let mut fields = Vec::new();
                if !first.color.eq_ignore_ascii_case(&layer.color) {
                    fields.push("color".into());
                }
                if first.line_type != layer.line_type {
                    fields.push("lineType".into());
                }
                if (first.line_weight - layer.line_weight).abs() > 1e-9 {
                    fields.push("lineWeight".into());
                }
                if first.plot != layer.plot {
                    fields.push("plot".into());
                }
                if first.from != layer.from {
                    fields.push("from".into());
                }
                if !fields.is_empty() {
                    let first_values = values(&fields, layer_values(first));
                    let later_values = values(&fields, layer_values(layer));
                    conflicts.push(StandardConflict {
                        kind: "layer".into(),
                        name: layer.name.clone(),
                        first_id: (*first_id).clone(),
                        later_id: package.id.clone(),
                        fields,
                        first_values,
                        later_values,
                    });
                }
            } else {
                layers.insert(key, (&package.id, layer));
            }
        }
        for style in &package.standard.text_styles {
            let key = fold_name(style.name.trim());
            if let Some((first_id, first)) = texts.get(&key) {
                let first: &kentos_commands::StandardTextStyle = first;
                let mut fields = Vec::new();
                if first.font != style.font {
                    fields.push("font".into());
                }
                let height_differs = match (first.height, style.height) {
                    (Some(a), Some(b)) => (a - b).abs() > 1e-9,
                    (None, None) => false,
                    _ => true,
                };
                if height_differs {
                    fields.push("height".into());
                }
                if !fields.is_empty() {
                    let first_values = values(&fields, serde_json::json!(first));
                    let later_values = values(&fields, serde_json::json!(style));
                    conflicts.push(StandardConflict {
                        kind: "textStyle".into(),
                        name: style.name.clone(),
                        first_id: (*first_id).clone(),
                        later_id: package.id.clone(),
                        fields,
                        first_values,
                        later_values,
                    });
                }
            } else {
                texts.insert(key, (&package.id, style));
            }
        }
        for style in &package.standard.dimension_styles {
            let key = fold_name(style.name.trim());
            if let Some((first_id, first)) = dimensions.get(&key) {
                let first: &kentos_commands::StandardDimensionStyle = first;
                if (first.height - style.height).abs() > 1e-9 {
                    let fields = vec!["height".into()];
                    let first_values = values(&fields, serde_json::json!(first));
                    let later_values = values(&fields, serde_json::json!(style));
                    conflicts.push(StandardConflict {
                        kind: "dimensionStyle".into(),
                        name: style.name.clone(),
                        first_id: (*first_id).clone(),
                        later_id: package.id.clone(),
                        fields,
                        first_values,
                        later_values,
                    });
                }
            } else {
                dimensions.insert(key, (&package.id, style));
            }
        }
        if let Some(resources) = &package.resources {
            for item in &resources.line_types {
                let key = item.name.trim().to_lowercase();
                if let Some((first_id, first)) = line_types.get(&key) {
                    let first_value = serde_json::to_value(first).unwrap_or_default();
                    let later_value = serde_json::to_value(item).unwrap_or_default();
                    let fields = resource_differences(&first_value, &later_value);
                    if !fields.is_empty() {
                        conflicts.push(StandardConflict {
                            kind: "lineTypeDefinition".into(),
                            name: item.name.clone(),
                            first_id: (*first_id).clone(),
                            later_id: package.id.clone(),
                            first_values: values(&fields, first_value),
                            later_values: values(&fields, later_value),
                            fields,
                        });
                    }
                } else {
                    line_types.insert(key, (&package.id, item));
                }
            }
            for item in &resources.hatch_patterns {
                let key = item.name.trim().to_lowercase();
                if let Some((first_id, first)) = hatch_patterns.get(&key) {
                    let first_value = serde_json::to_value(first).unwrap_or_default();
                    let later_value = serde_json::to_value(item).unwrap_or_default();
                    let fields = resource_differences(&first_value, &later_value);
                    if !fields.is_empty() {
                        conflicts.push(StandardConflict {
                            kind: "hatchPatternDefinition".into(),
                            name: item.name.clone(),
                            first_id: (*first_id).clone(),
                            later_id: package.id.clone(),
                            first_values: values(&fields, first_value),
                            later_values: values(&fields, later_value),
                            fields,
                        });
                    }
                } else {
                    hatch_patterns.insert(key, (&package.id, item));
                }
            }
            for item in &resources.blocks {
                let key = kentos_commands::blocks::name_key(&item.name);
                if let Some((first_id, first)) = blocks.get(&key) {
                    let first_value = serde_json::to_value(first).unwrap_or_default();
                    let later_value = serde_json::to_value(item).unwrap_or_default();
                    let fields = resource_differences(&first_value, &later_value);
                    if !fields.is_empty() {
                        conflicts.push(StandardConflict {
                            kind: "blockReference".into(),
                            name: item.name.clone(),
                            first_id: (*first_id).clone(),
                            later_id: package.id.clone(),
                            first_values: values(&fields, first_value),
                            later_values: values(&fields, later_value),
                            fields,
                        });
                    }
                } else {
                    blocks.insert(key, (&package.id, item));
                }
            }
            for item in &resources.sheet_templates {
                let key = item.template_id.to_lowercase();
                if let Some((first_id, first)) = sheet_templates.get(&key) {
                    if first.revision != item.revision {
                        let fields = vec!["revision".into()];
                        let first_value = serde_json::to_value(first).unwrap_or_default();
                        let later_value = serde_json::to_value(item).unwrap_or_default();
                        conflicts.push(StandardConflict {
                            kind: "sheetTemplateReference".into(),
                            name: item.template_id.clone(),
                            first_id: (*first_id).clone(),
                            later_id: package.id.clone(),
                            first_values: values(&fields, first_value),
                            later_values: values(&fields, later_value),
                            fields,
                        });
                    }
                } else {
                    sheet_templates.insert(key, (&package.id, item));
                }
            }
            for item in &resources.leader_styles {
                let key = item.name.trim().to_lowercase();
                if let Some((first_id, first)) = leader_styles.get(&key) {
                    let mut first_value = serde_json::to_value(first).unwrap_or_default();
                    let mut later_value = serde_json::to_value(item).unwrap_or_default();
                    for value in [&mut first_value, &mut later_value] {
                        if let Some(map) = value.as_object_mut() {
                            map.remove("id");
                            map.remove("name");
                        }
                    }
                    let fields = leader_style_differences(&first_value, &later_value);
                    if !fields.is_empty() {
                        conflicts.push(StandardConflict {
                            kind: "leaderStyleDefinition".into(),
                            name: item.name.clone(),
                            first_id: (*first_id).clone(),
                            later_id: package.id.clone(),
                            first_values: values(&fields, first_value),
                            later_values: values(&fields, later_value),
                            fields,
                        });
                    }
                } else {
                    leader_styles.insert(key, (&package.id, item));
                }
            }
            for item in &resources.text_style_definitions {
                let key = item.name.trim().to_lowercase();
                if let Some((first_id, first)) = text_style_definitions.get(&key) {
                    let first_value = resource_appearance(first);
                    let later_value = resource_appearance(item);
                    let fields = style_differences(&first_value, &later_value);
                    if !fields.is_empty() {
                        conflicts.push(StandardConflict {
                            kind: "textStyleDefinition".into(),
                            name: item.name.clone(),
                            first_id: (*first_id).clone(),
                            later_id: package.id.clone(),
                            first_values: values(&fields, first_value),
                            later_values: values(&fields, later_value),
                            fields,
                        });
                    }
                } else {
                    text_style_definitions.insert(key, (&package.id, item));
                }
            }
            for item in &resources.dimension_style_definitions {
                let key = item.name.trim().to_lowercase();
                if let Some((first_id, first)) = dimension_style_definitions.get(&key) {
                    let first_value = resource_appearance(first);
                    let later_value = resource_appearance(item);
                    let fields = style_differences(&first_value, &later_value);
                    if !fields.is_empty() {
                        conflicts.push(StandardConflict {
                            kind: "dimensionStyleDefinition".into(),
                            name: item.name.clone(),
                            first_id: (*first_id).clone(),
                            later_id: package.id.clone(),
                            first_values: values(&fields, first_value),
                            later_values: values(&fields, later_value),
                            fields,
                        });
                    }
                } else {
                    dimension_style_definitions.insert(key, (&package.id, item));
                }
            }
            // Table styles (docs/adr/1126 §6): every cell style compared, its id and name aside.
            for item in &resources.table_style_definitions {
                let key = item.name.trim().to_lowercase();
                if let Some((first_id, first)) = table_style_definitions.get(&key) {
                    let first_value = resource_appearance(first);
                    let later_value = resource_appearance(item);
                    let fields = style_differences(&first_value, &later_value);
                    if !fields.is_empty() {
                        conflicts.push(StandardConflict {
                            kind: "tableStyleDefinition".into(),
                            name: item.name.clone(),
                            first_id: (*first_id).clone(),
                            later_id: package.id.clone(),
                            first_values: values(&fields, first_value),
                            later_values: values(&fields, later_value),
                            fields,
                        });
                    }
                } else {
                    table_style_definitions.insert(key, (&package.id, item));
                }
            }
        }
    }
    CommandResult::Completed {
        output: StandardsConflictsReport {
            conflicts,
            revision: doc.revision().to_string(),
        },
        warnings: Vec::new(),
    }
}

fn resource_differences(first: &serde_json::Value, later: &serde_json::Value) -> Vec<String> {
    style_differences(first, later)
        .into_iter()
        .filter(|field| field != "name")
        .collect()
}

fn leader_style_differences(first: &serde_json::Value, later: &serde_json::Value) -> Vec<String> {
    style_differences(first, later)
}

pub(crate) fn resource_appearance<T: serde::Serialize>(item: &T) -> serde_json::Value {
    // A resource is a plain record: its JSON is an object, with nothing to fail on.
    let mut value = serde_json::to_value(item).unwrap_or_default();
    if let Some(object) = value.as_object_mut() {
        object.remove("id");
        object.remove("name");
    }
    value
}

pub(crate) fn style_differences(
    first: &serde_json::Value,
    later: &serde_json::Value,
) -> Vec<String> {
    fn equal(a: &serde_json::Value, b: &serde_json::Value) -> bool {
        match (a, b) {
            (serde_json::Value::Number(a), serde_json::Value::Number(b)) => a
                .as_f64()
                .zip(b.as_f64())
                .is_some_and(|(a, b)| (a - b).abs() <= 1e-9),
            (serde_json::Value::Array(a), serde_json::Value::Array(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(a, b)| equal(a, b))
            }
            (serde_json::Value::Object(a), serde_json::Value::Object(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .all(|(key, value)| b.get(key).is_some_and(|other| equal(value, other)))
            }
            _ => a == b,
        }
    }
    let mut fields = std::collections::BTreeSet::new();
    for value in [first, later] {
        if let Some(object) = value.as_object() {
            fields.extend(object.keys().cloned());
        }
    }
    fields
        .into_iter()
        .filter(|field| {
            !first
                .get(field)
                .zip(later.get(field))
                .is_some_and(|(a, b)| equal(a, b))
        })
        .collect()
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The standard an input names or gives; or why not.
pub(crate) fn standard_of(
    name: Option<&str>,
    given: Option<&DrawingStandard>,
) -> Result<DrawingStandard, Stop> {
    let standard = match (name, given) {
        (_, Some(s)) => s.clone(),
        (Some(n), None) => built_in_standard(n).ok_or_else(|| {
            fail(
                codes::STANDARD_NOT_FOUND,
                format!(
                    "“{n}” adlı yerleşik standart yok; bunlardan birini verin: {}.",
                    built_in_standards().join(", ")
                ),
                "name",
            )
        })?,
        (None, None) => {
            return Err(fail(
                codes::NO_STANDARD,
                format!(
                    "Standardı adıyla (name: {}) ya da kendisini (standard) verin.",
                    built_in_standards().join(", ")
                ),
                "name",
            ));
        }
    };
    if let Some(p) = standard_problem(&standard) {
        return Err(fail(
            codes::INVALID_STANDARD,
            format!("Standart geçersiz: {p}."),
            "standard",
        ));
    }
    Ok(standard)
}

fn leaves<'a>(nodes: &'a [LayerNode], out: &mut Vec<&'a LayerNode>) {
    for n in nodes {
        if n.kind == LayerNodeType::Layer {
            out.push(n);
        }
        leaves(&n.children, out);
    }
}

fn weight_text(w: f64) -> String {
    format!("{w}")
}

fn plot_text(p: bool) -> &'static str {
    if p { "açık" } else { "kapalı" }
}

fn types_text(types: &[LineType]) -> String {
    types
        .iter()
        .map(|t| t.label())
        .collect::<Vec<_>>()
        .join(", ")
}

fn fonts_text(fonts: &[DrawingFont]) -> String {
    fonts
        .iter()
        .map(|f| font_label(*f))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The standard layer a drawing's layer belongs to by its `from`: its index.
fn belongs(standard: &DrawingStandard, name: &str) -> Option<usize> {
    standard
        .layers
        .iter()
        .position(|l| l.from.as_deref().is_some_and(|p| pattern_matches(p, name)))
}

fn standard_index(standard: &DrawingStandard, name: &str) -> Option<usize> {
    let folded = fold_name(name.trim());
    standard
        .layers
        .iter()
        .position(|l| fold_name(l.name.trim()) == folded)
}

/// The check's report, its findings marked accepted or lapsed by the project's accepted findings against the
/// standard's source (docs/adr/1129 §2); `cad.standards.exceptions` reads the same.
pub(crate) fn checked_report(
    doc: &Document,
    name: Option<&str>,
    given: Option<&DrawingStandard>,
    resources: Option<&kentos_commands::StandardResources>,
    origin: Option<&kentos_commands::StandardOrigin>,
) -> Result<StandardsReport, Stop> {
    let standard = standard_of(name, given)?;
    check_resources(resources)?;
    let mut issues = issues(doc, &standard);
    if let Some(resources) = resources {
        issues.extend(resource_issues(doc, resources)?);
    }
    let origin = source_of(&standard, origin);
    let (mut accepted, mut lapsed) = (0, 0);
    for issue in &mut issues {
        let Some(e) = doc
            .settings()
            .standard_exceptions
            .iter()
            .find(|e| names(e, issue, &origin))
        else {
            continue;
        };
        issue.state = if e.revision == origin.revision
            && e.expected == issue.expected
            && e.found == issue.found
        {
            accepted += 1;
            StandardIssueState::Accepted
        } else {
            lapsed += 1;
            StandardIssueState::Lapsed
        };
        issue.reason = Some(e.reason.clone());
    }
    Ok(StandardsReport {
        standard: standard.name.clone(),
        fixable: count(issues.iter().filter(|i| i.fixable).count()),
        accepted: count(accepted),
        lapsed: count(lapsed),
        issues,
        revision: doc.revision().to_string(),
    })
}

/// The source accepted findings are bound to: the one given, else the standard's name without a revision.
pub(crate) fn source_of(
    standard: &DrawingStandard,
    origin: Option<&kentos_commands::StandardOrigin>,
) -> kentos_commands::StandardOrigin {
    origin
        .cloned()
        .unwrap_or_else(|| kentos_commands::StandardOrigin {
            id: standard.name.clone(),
            revision: String::new(),
        })
}

/// A finding's kind as the check names it (`layerColor`).
pub(crate) fn kind_name(kind: StandardIssueKind) -> String {
    serde_json::to_value(kind)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Whether the accepted finding `e` names `issue` against `origin` (its revision and values aside).
pub(crate) fn names(
    e: &kentos_commands::StandardException,
    issue: &StandardIssue,
    origin: &kentos_commands::StandardOrigin,
) -> bool {
    e.kind == kind_name(issue.kind)
        && e.subject == issue.subject
        && e.layer == issue.layer
        && e.standard == origin.id
}

fn check_resources(resources: Option<&kentos_commands::StandardResources>) -> Result<(), Stop> {
    let Some(resources) = resources else {
        return Ok(());
    };
    if let Some(problem) = kentos_commands::line_types_problem(&resources.line_types) {
        return Err(fail(
            codes::INVALID_STANDARD,
            problem,
            "resources.lineTypes",
        ));
    }
    if let Some(problem) = kentos_commands::hatch_patterns_problem(&resources.hatch_patterns) {
        return Err(fail(
            codes::INVALID_STANDARD,
            problem,
            "resources.hatchPatterns",
        ));
    }
    if let Some(problem) = kentos_commands::standard_blocks_problem(&resources.blocks) {
        return Err(fail(codes::INVALID_STANDARD, problem, "resources.blocks"));
    }
    if let Some(problem) =
        kentos_commands::standard_sheet_templates_problem(&resources.sheet_templates)
    {
        return Err(fail(
            codes::INVALID_STANDARD,
            problem,
            "resources.sheetTemplates",
        ));
    }
    if let Some(problem) = kentos_commands::leader_styles_problem(&resources.leader_styles) {
        return Err(fail(
            codes::INVALID_STANDARD,
            problem,
            "resources.leaderStyles",
        ));
    }
    if let Some(problem) = kentos_commands::text_styles_problem(&resources.text_style_definitions) {
        return Err(fail(
            codes::INVALID_STANDARD,
            problem,
            "resources.textStyleDefinitions",
        ));
    }
    if let Some(problem) =
        kentos_commands::dimension_styles_problem(&resources.dimension_style_definitions)
    {
        return Err(fail(
            codes::INVALID_STANDARD,
            problem,
            "resources.dimensionStyleDefinitions",
        ));
    }
    if let Some(problem) =
        kentos_commands::table_style_defs_problem(&resources.table_style_definitions)
    {
        return Err(fail(
            codes::INVALID_STANDARD,
            problem,
            "resources.tableStyleDefinitions",
        ));
    }
    Ok(())
}

fn check_apply(doc: &Document, input: &StandardsApply) -> Result<DrawingStandard, Stop> {
    let standard = standard_of(input.name.as_deref(), input.standard.as_ref())?;
    checks::revision(doc, input.expected_revision.as_deref())?;
    if let Some(parent) = input.parent.as_deref() {
        match doc.layers().get(parent) {
            None => {
                return Err(fail(
                    codes::LAYER_NOT_FOUND,
                    format!(
                        "“{parent}” kimlikli katman ya da grup çizimde yok. Var olan bir grubun kimliğini verin."
                    ),
                    "parent",
                ));
            }
            Some(g) if g.kind != LayerNodeType::Group => {
                return Err(fail(
                    codes::NOT_A_GROUP,
                    format!(
                        "“{}” bir katman; yeni katmanlar yalnız bir grubun içine eklenir. Bir grubun kimliğini verin ya da parent'ı vermeyin (en üst).",
                        g.name
                    ),
                    "parent",
                ));
            }
            _ => {}
        }
    }
    if input.rename
        && let Some(rules) = rules_of(doc, &standard)
    {
        // Katmanları çevir's refusals, at the standard: its rules are the standard's layers.
        layers_translate::check(doc, &translate_input(rules, input.parent.clone())).map_err(
            |stop| {
                let mut e = stop.into_error();
                if e.path.as_deref().is_some_and(|p| p.starts_with("rules")) {
                    e.path = Some("standard".into());
                }
                Stop::failed(e)
            },
        )?;
    }
    Ok(standard)
}

/// The translation's rules: one per standard layer with layers to merge; none when nothing belongs.
fn rules_of(doc: &Document, standard: &DrawingStandard) -> Option<Vec<TranslateRule>> {
    let mut all = Vec::new();
    leaves(doc.layers().nodes(), &mut all);
    let any = all.iter().any(|n| {
        standard_index(standard, &n.name).is_none() && belongs(standard, &n.name).is_some()
    });
    any.then(|| {
        standard
            .layers
            .iter()
            .filter_map(|l| {
                Some(TranslateRule {
                    from: l.from.clone()?,
                    to: l.name.trim().to_owned(),
                    color: Some(l.color.clone()),
                    line_type: Some(l.line_type),
                    line_weight: Some(l.line_weight),
                })
            })
            .collect()
    })
}

fn translate_input(rules: Vec<TranslateRule>, parent: Option<String>) -> LayersTranslate {
    LayersTranslate {
        rules,
        parent,
        expected_revision: None,
    }
}

/// Checks `input` against the document, writing nothing.
pub fn validate_apply(cx: &ExecutionContext<'_>, input: &StandardsApply) -> CommandResult<()> {
    checks::passed(check_apply(cx.doc, input))
}

/// The preview: the same write on a reading copy; the drawing stays.
pub fn plan_apply(
    cx: &ExecutionContext<'_>,
    input: &StandardsApply,
) -> CommandResult<StandardsApplied> {
    let standard = match check_apply(cx.doc, input) {
        Ok(s) => s,
        Err(stop) => return stop.into(),
    };
    let mut copy = cx.doc.reading_copy();
    match write(&mut copy, input, &standard, &|_| "-".to_owned()) {
        CommandResult::Completed {
            mut output,
            warnings,
        } => {
            output.revision = cx.doc.revision().to_string();
            CommandResult::Completed { output, warnings }
        }
        other => other,
    }
}

/// Brings the drawing to the standard.
pub fn execute_apply(
    cx: &mut ExecutionContext<'_>,
    input: StandardsApply,
) -> CommandResult<StandardsApplied> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_STANDARDS_APPLY,
        kentos_commands::CAD_STANDARDS_APPLY_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: StandardsApply,
) -> CommandResult<StandardsApplied> {
    let standard = match check_apply(cx.doc, &input) {
        Ok(s) => s,
        Err(stop) => return stop.into(),
    };
    write(cx.doc, &input, &standard, &|_| Uuid::now_v7().to_string())
}

pub(crate) fn write(
    doc: &mut Document,
    input: &StandardsApply,
    standard: &DrawingStandard,
    fresh: &dyn Fn(usize) -> String,
) -> CommandResult<StandardsApplied> {
    let mut out = StandardsApplied {
        changed: false,
        created: Vec::new(),
        restyled: Vec::new(),
        translations: Vec::new(),
        objects: 0,
        text_styles: Vec::new(),
        dimension_styles: Vec::new(),
        font: false,
        revision: doc.revision().to_string(),
    };
    let mut warnings: Vec<CommandWarning> = Vec::new();
    let group = doc.begin_group(APPLY);
    // 1. The layers that belong to a standard layer merged into it.
    if input.rename
        && let Some(rules) = rules_of(doc, standard)
    {
        match layers_translate::write(doc, &translate_input(rules, input.parent.clone())) {
            CommandResult::Completed {
                output,
                warnings: w,
            } => {
                out.translations = output.translations;
                out.objects = output.objects;
                out.created.extend(output.created);
                out.restyled.extend(output.restyled);
                warnings.extend(w);
            }
            CommandResult::Failed { error } => {
                doc.cancel_group(group);
                return CommandResult::Failed { error };
            }
            CommandResult::Conflict { error } => {
                doc.cancel_group(group);
                return CommandResult::Conflict { error };
            }
            CommandResult::NeedsInput { error } => {
                doc.cancel_group(group);
                return CommandResult::NeedsInput { error };
            }
            _ => {}
        }
    }
    // 2. The standard layers: added, or given their look and Yazdır.
    let mut created_here: Vec<(usize, String)> = Vec::new();
    for (i, l) in standard.layers.iter().enumerate() {
        let name = l.name.trim();
        let found = {
            let mut all = Vec::new();
            leaves(doc.layers().nodes(), &mut all);
            all.iter()
                .find(|n| fold_name(&n.name) == fold_name(name))
                .map(|n| (n.id.clone(), n.style.clone(), n.plot != Some(false)))
        };
        match found {
            Some((id, style, plot)) => {
                let just_made = out.created.contains(&id);
                if !(input.restyle || just_made) {
                    continue;
                }
                let next = LayerStyle {
                    color: l.color.clone(),
                    line_type: l.line_type,
                    line_weight: l.line_weight,
                    line_weight_default: false,
                    ..style.clone()
                };
                let mut changed = false;
                if next != style {
                    changed |= doc.set_layer_style(&id, next, APPLY);
                }
                if plot != l.plot {
                    changed |= doc.set_layer_plot(&id, l.plot);
                }
                if changed && !just_made && !out.restyled.contains(&id) {
                    out.restyled.push(id);
                }
            }
            None if input.layers => {
                let mut new = NewLayer::layer(name);
                new.style = LayerStyle {
                    color: l.color.clone(),
                    line_type: l.line_type,
                    line_weight: l.line_weight,
                    line_weight_default: false,
                    ..kentos_domain::default_style()
                };
                // The addition must carry its print flag too: changing this after recording
                // LayerAdd loses the non-printing value when the addition is redone.
                new.plot = (!l.plot).then_some(false);
                match doc.add_layer_at(new, input.parent.as_deref(), None, None, false) {
                    Ok(id) => {
                        created_here.push((i, id));
                    }
                    Err(r) => {
                        doc.cancel_group(group);
                        return Stop::failed(error(
                            codes::LAYER_REFUSED,
                            r.0,
                            Some("standard".into()),
                        ))
                        .into();
                    }
                }
            }
            None => {}
        }
    }
    // The added layers in the standard's order, after those Katmanları çevir added.
    created_here.sort_by_key(|(i, _)| *i);
    out.created
        .extend(created_here.into_iter().map(|(_, id)| id));
    doc.end_group(group);
    // 3. The fonts and the styles: project settings.
    if input.styles {
        let mut settings = doc.settings().clone();
        if let Some(&first) = standard.fonts.first()
            && !standard
                .fonts
                .contains(&settings.drawing_font.unwrap_or(DrawingFont::Barlow))
        {
            settings.drawing_font = Some(first);
            doc.set_settings(settings.clone());
            out.font = true;
        }
        let mut texts = doc.settings().text_styles.clone();
        let mut fresh_at = 0usize;
        let mut touched = false;
        for s in &mut texts {
            let wanted = standard
                .text_styles
                .iter()
                .find(|t| fold_name(t.name.trim()) == fold_name(s.name.trim()))
                .map(|t| t.font)
                .or_else(|| {
                    standard
                        .fonts
                        .first()
                        .copied()
                        .filter(|_| !standard.fonts.contains(&s.font))
                });
            if let Some(f) = wanted.filter(|f| *f != s.font) {
                s.font = f;
                out.text_styles.push(s.name.clone());
                touched = true;
            }
        }
        for t in &standard.text_styles {
            let name = t.name.trim();
            if !texts
                .iter()
                .any(|s| fold_name(s.name.trim()) == fold_name(name))
            {
                texts.push(TextStyleDef {
                    id: fresh(fresh_at),
                    name: name.to_owned(),
                    font: t.font,
                    bold: false,
                    italic: false,
                    oblique: None,
                    height: t.height,
                    width_factor: None,
                    font_file: None,
                    big_font_file: None,
                });
                fresh_at += 1;
                out.text_styles.push(name.to_owned());
                touched = true;
            }
        }
        if touched {
            // The texts that follow a refonted style follow it, those on locked layers left (docs/adr/0183).
            style_tables::save_text_styles(doc, texts);
        }
        let mut dims = doc.settings().dimension_styles.clone();
        let mut added = false;
        for d in &standard.dimension_styles {
            let name = d.name.trim();
            if !dims
                .iter()
                .any(|s| fold_name(s.name.trim()) == fold_name(name))
            {
                dims.push(DimensionStyleDef {
                    id: fresh(fresh_at),
                    name: name.to_owned(),
                    height: d.height,
                    ..DimensionStyleDef::default()
                });
                fresh_at += 1;
                out.dimension_styles.push(name.to_owned());
                added = true;
            }
        }
        if added {
            style_tables::save_dimension_styles(doc, dims);
        }
    }
    out.changed = !out.created.is_empty()
        || !out.restyled.is_empty()
        || !out.translations.is_empty()
        || !out.text_styles.is_empty()
        || !out.dimension_styles.is_empty()
        || out.font;
    out.revision = doc.revision().to_string();
    CommandResult::Completed {
        output: out,
        warnings,
    }
}
