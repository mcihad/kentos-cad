//! What a panel's form takes, as a JSON Schema (docs/adr/8057 §131): the panel's inputs by their ids, for an agent
//! that runs a command reading the form. Values are given as the panel's own code gives them (`ctx.panel.set`).
//!
//! Left out are the files (the user chooses them), what the panel works out itself (`calculate`), and an input nobody
//! sees: one whose `visibleWhen` reads no other input is the extension's own memory, not a question.

use serde_json::{Map, Value, json};

use super::rules::{self, Rules};
use super::{Choice, Component, PanelDefinition};
use crate::Problem;
use crate::manifest::Manifest;

/// The inputs of `panel` an agent may give a value: the ones a command names (`inputs`), all of them when it names none.
pub fn input_schema(panel: &PanelDefinition, only: &[String]) -> Value {
    let body: Vec<Value> = panel
        .body
        .iter()
        .filter_map(|c| serde_json::to_value(c).ok())
        .collect();
    let inputs = rules::inputs_of(&body);
    let none = Rules::default();
    let properties: Map<String, Value> = panel
        .body
        .iter()
        .enumerate()
        .filter_map(|(at, c)| {
            let id = c.id()?;
            if !only.is_empty() && !only.iter().any(|named| named == id) {
                return None;
            }
            let own = panel.rules.get(at).unwrap_or(&none);
            if own.calculate.is_some() {
                return None;
            }
            let mut field = field(c)?;
            let mut said: Vec<String> = Vec::new();
            said.extend(field["description"].as_str().map(str::to_owned));
            if let Some(when) = &own.visible_when {
                let asked = rules::compile(when, &inputs)
                    .is_ok_and(|rule| rule.fields.iter().any(|f| f != id));
                if !asked {
                    return None;
                }
                said.push(format!("yalnız {when} iken sorulur"));
            }
            if c.required() {
                said.push("zorunlu".to_owned());
            }
            if !said.is_empty() {
                field["description"] = json!(said.join("; "));
            }
            Some((id.to_owned(), field))
        })
        .collect();
    json!({ "type": "object", "properties": properties, "additionalProperties": false })
}

/// The commands of `manifest` that read the panel in the file `path` name inputs it has.
pub(crate) fn check(manifest: &Manifest, path: &str, panel: &Value) -> Vec<Problem> {
    // A panel that does not read has its own problems, said with its file.
    let Some(panel) = super::read(panel) else {
        return Vec::new();
    };
    let inputs: Vec<&str> = panel
        .body
        .iter()
        .filter(|c| field(c).is_some())
        .filter_map(Component::id)
        .collect();
    let entrypoints = &manifest.entrypoints;
    let here = |id: &str| {
        let mut panels = entrypoints.panels.iter();
        panels.any(|p| p.id == id && p.definition == path)
    };
    let mut out = Vec::new();
    for (i, command) in entrypoints.commands.iter().enumerate() {
        if !command.panel.as_deref().is_some_and(here) {
            continue;
        }
        for (j, id) in command.inputs.iter().enumerate() {
            if !inputs.contains(&id.as_str()) {
                out.push(
                    Problem::new(
                        "manifest_command_panel",
                        format!("“{id}”, {path} panelinin bir girdisi değil."),
                    )
                    .file("manifest.json")
                    .at(format!("/entrypoints/commands/{i}/inputs/{j}")),
                );
            }
        }
    }
    out
}

/// An input as the schema says it; none for what holds no value and for a file.
fn field(c: &Component) -> Option<Value> {
    let bounds = |mut out: Value, min: Option<f64>, max: Option<f64>| {
        if let Some(min) = min {
            out["minimum"] = json!(min);
        }
        if let Some(max) = max {
            out["maximum"] = json!(max);
        }
        out
    };
    Some(match c {
        Component::TextField {
            label, placeholder, ..
        } => {
            let mut out = json!({ "type": "string", "title": label });
            if let Some(words) = placeholder {
                out["description"] = json!(words);
            }
            out
        }
        Component::NumberField {
            label,
            unit,
            min,
            max,
            ..
        } => {
            let title = unit
                .as_ref()
                .map_or_else(|| label.clone(), |u| format!("{label} ({u})"));
            bounds(json!({ "type": "number", "title": title }), *min, *max)
        }
        Component::Select { label, options, .. } => {
            let mut out = choice(options);
            out["title"] = json!(label);
            out
        }
        Component::MultiSelect { label, options, .. } => {
            json!({ "type": "array", "title": label, "items": choice(options) })
        }
        Component::Checkbox { label, .. } => json!({ "type": "boolean", "title": label }),
        Component::DateField { label, .. } => {
            json!({ "type": "string", "title": label, "description": "YYYY-AA-GG" })
        }
        Component::TimeField { label, .. } => {
            json!({ "type": "string", "title": label, "description": "SS:DD" })
        }
        Component::DateTimeField { label, .. } => {
            json!({ "type": "string", "title": label, "description": "YYYY-AA-GGTSS:DD" })
        }
        Component::LayerPicker { label, .. } => {
            json!({ "type": "string", "title": label, "description": "katmanın kimliği" })
        }
        Component::FieldPicker { label, .. } => {
            json!({ "type": "string", "title": label, "description": "katmanın bir alanının adı" })
        }
        Component::FeaturePicker { label, .. } => {
            json!({ "type": "array", "title": label, "items": { "type": "string" },
                    "description": "nesnelerin kalıcı kimlikleri" })
        }
        Component::PointPicker { label, .. } => {
            json!({ "type": "array", "title": label, "items": { "type": "number" }, "minItems": 2, "maxItems": 2,
                    "description": "[x, y], metre" })
        }
        Component::ShapePicker { label, shape, .. } => {
            json!({ "type": "object", "title": label,
                    "description": format!("GeoJSON {}, metre", shape.geojson_type()) })
        }
        _ => return None,
    })
}

/// One of `options`; what each means, where its value does not say it.
fn choice(options: &[Choice]) -> Value {
    let values: Vec<&str> = options.iter().map(|o| o.value.as_str()).collect();
    let mut out = json!({ "type": "string", "enum": values });
    let said: Vec<String> = options
        .iter()
        .filter(|o| o.label != o.value)
        .map(|o| format!("{}: {}", o.value, o.label))
        .collect();
    if !said.is_empty() {
        out["description"] = json!(said.join("; "));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_agent_is_told_a_panels_inputs_and_what_their_choices_mean() {
        let panel = super::super::read(&json!({
            "format": "kentos.ui.panel", "schemaVersion": 1, "title": "Denetim",
            "body": [
                { "type": "text", "text": "Bilgiler" },
                { "type": "select", "id": "nizam", "label": "Yapı nizamı", "options": [
                    { "value": "ayrik", "label": "Ayrık nizam" }, { "value": "bitisik", "label": "Bitişik nizam" } ] },
                { "type": "numberField", "id": "kat", "label": "Kat adedi", "min": 1, "max": 60, "required": true },
                { "type": "numberField", "id": "cekme", "label": "Ön bahçe", "unit": "m" },
                { "type": "numberField", "id": "yan", "label": "Yan bahçe", "visibleWhen": "nizam = 'ayrik'" },
                { "type": "checkbox", "id": "derin", "label": "Ayrıntılı" },
                { "type": "multiSelect", "id": "konular", "label": "Konular", "options": [
                    { "value": "imar", "label": "imar" } ] },
                { "type": "select", "id": "yagmurlama", "label": "Yağmurlama", "options": [
                    { "value": "-", "label": "Çizimde yazan" }, { "value": "Var", "label": "Var" } ] },
                { "type": "textField", "id": "cizim", "label": "Çizim", "visibleWhen": "cizim = '-'" },
                { "type": "numberField", "id": "toplam", "label": "Toplam", "calculate": "kat * 3" },
                { "type": "filePicker", "id": "dosya", "label": "Dosya" },
                { "type": "button", "id": "basla", "label": "Denetle", "command": "denetle" },
                { "type": "table", "id": "sonuc" }
            ]
        }))
        .expect("a panel");
        let schema = input_schema(&panel, &[]);
        let fields = schema["properties"].as_object().unwrap();
        let ids: std::collections::BTreeSet<&str> = fields.keys().map(String::as_str).collect();
        // Not the file, nor what the panel works out, nor what only its code writes.
        assert_eq!(
            ids,
            [
                "cekme",
                "derin",
                "kat",
                "konular",
                "nizam",
                "yagmurlama",
                "yan"
            ]
            .into()
        );
        assert_eq!(fields["nizam"]["enum"], json!(["ayrik", "bitisik"]));
        assert_eq!(
            fields["nizam"]["description"],
            "ayrik: Ayrık nizam; bitisik: Bitişik nizam"
        );
        // A choice whose value says it is not told twice.
        assert_eq!(fields["yagmurlama"]["description"], "-: Çizimde yazan");
        assert_eq!(fields["kat"]["minimum"], 1.0);
        assert_eq!(fields["kat"]["description"], "zorunlu");
        assert_eq!(
            fields["yan"]["description"],
            "yalnız nizam = 'ayrik' iken sorulur"
        );
        assert_eq!(fields["cekme"]["title"], "Ön bahçe (m)");
        assert_eq!(fields["konular"]["items"]["enum"], json!(["imar"]));
        assert!(fields["konular"]["items"].get("description").is_none());
        // A command that names its inputs takes those alone.
        let schema = input_schema(&panel, &["kat".to_owned(), "dosya".to_owned()]);
        let ids: Vec<&String> = schema["properties"].as_object().unwrap().keys().collect();
        assert_eq!(ids, ["kat"]);
    }
}
