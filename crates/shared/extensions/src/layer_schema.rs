//! An extension's layer schema, `schema.json` (docs/adr/8057 §23): the layers it needs with their fields and the value
//! lists the fields link, set up on the drawing by the extension's own command
//! (`ctx.apply_declarative_schema`, kentos.ext) as one undo step. Checked here when the package is read, each problem
//! with its JSON pointer, so that a broken schema is said by the inspector, not by a half-made drawing.
//!
//! The words are KentOS's own: a layer's `geometry` is a layer type (`point`, `line`, `area`, `annotation`, `mixed`),
//! a field is a layer field (`name`, `kind`, `alias`, `required`, `default`, `length`, `min`, `max`, `domain` …). A
//! layer's `name` is its id in the drawing: the schema finds it again on the next run, as the template's layers are
//! found by theirs.
//!
//! The group and the layers with their fields are set up; a field takes the values of the list it links.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use crate::problem::Problem;

/// `schema.json`'s `format`, when given.
pub const FORMAT: &str = "kentos.layerSchema";
/// The version this KentOS sets up; `version`, when given, may not be later.
pub const VERSION: u64 = 1;

/// A layer's types (`cad.layers.edit`'s `geometry`).
pub const GEOMETRIES: [&str; 5] = ["point", "line", "area", "annotation", "mixed"];
/// What a field holds (KentOS's `LayerFieldKind`).
pub const FIELD_KINDS: [&str; 12] = [
    "text", "integer", "decimal", "date", "boolean", "datetime", "time", "bigint", "instant",
    "uuid", "json", "binary",
];

const TOP: [&str; 5] = ["format", "version", "group", "domains", "layers"];
const LAYER: [&str; 4] = ["name", "title", "geometry", "fields"];
const FIELD: [&str; 12] = [
    "name",
    "kind",
    "alias",
    "required",
    "default",
    "length",
    "min",
    "max",
    "minExclusive",
    "maxExclusive",
    "domain",
    "multiple",
];
const DOMAIN: [&str; 10] = [
    "id",
    "name",
    "kind",
    "values",
    "min",
    "max",
    "minExclusive",
    "maxExclusive",
    "unit",
    "description",
];
const CHOICE: [&str; 3] = ["code", "label", "description"];

/// A layer's schema name: lowercase letters, digits and `_`, a letter first, at most 63 (`bagimsiz_bolum`).
fn is_layer_name(name: &str) -> bool {
    let b = name.as_bytes();
    !b.is_empty()
        && b.len() <= 63
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
}

/// A value list's id: ASCII letters, digits, `-`, `_` and `.`, 1–64.
fn is_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
}

struct Check<'a> {
    file: &'a str,
    problems: Vec<Problem>,
}

impl Check<'_> {
    fn add(&mut self, at: String, message: String) {
        self.problems.push(
            Problem::new("layer_schema", message)
                .file(self.file.to_owned())
                .at(at),
        );
    }

    /// The object's keys outside `known`.
    fn keys(&mut self, at: &str, object: &Map<String, Value>, known: &[&str]) {
        for key in object.keys().filter(|k| !known.contains(&k.as_str())) {
            self.add(
                format!("{at}/{key}"),
                format!(
                    "“{key}” bu şemada bilinmeyen bir alan; olanlar: {}.",
                    known.join(", ")
                ),
            );
        }
    }

    /// A text that must be there and not blank.
    fn text<'v>(&mut self, at: &str, object: &'v Map<String, Value>, key: &str) -> Option<&'v str> {
        match object.get(key) {
            Some(Value::String(s)) if !s.trim().is_empty() => Some(s),
            Some(_) => {
                self.add(
                    format!("{at}/{key}"),
                    format!("“{key}” boş olmayan bir metin olmalı."),
                );
                None
            }
            None => {
                self.add(at.to_owned(), format!("“{key}” gerekli."));
                None
            }
        }
    }

    /// A text that may be left out; when given, not blank.
    fn optional_text(&mut self, at: &str, object: &Map<String, Value>, key: &str) {
        if let Some(value) = object.get(key)
            && !value.as_str().is_some_and(|s| !s.trim().is_empty())
        {
            self.add(
                format!("{at}/{key}"),
                format!("“{key}” boş olmayan bir metin olmalı."),
            );
        }
    }

    fn boolean(&mut self, at: &str, object: &Map<String, Value>, key: &str) {
        if object.get(key).is_some_and(|v| !v.is_boolean()) {
            self.add(
                format!("{at}/{key}"),
                format!("“{key}” true ya da false olmalı."),
            );
        }
    }

    /// An array that may be left out; its items, each an object.
    fn objects<'v>(
        &mut self,
        at: &str,
        value: Option<&'v Value>,
    ) -> Vec<(String, &'v Map<String, Value>)> {
        let Some(value) = value else {
            return Vec::new();
        };
        let Some(items) = value.as_array() else {
            self.add(at.to_owned(), "Bir liste ([…]) olmalı.".to_owned());
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, item) in items.iter().enumerate() {
            match item.as_object() {
                Some(object) => out.push((format!("{at}/{i}"), object)),
                None => self.add(format!("{at}/{i}"), "Bir nesne ({…}) olmalı.".to_owned()),
            }
        }
        out
    }
}

/// `schema.json` (`kentos.layerSchema` 1) as a JSON Schema (docs/adr/8057 §28): an editor's checking and completion,
/// an agent's reference. Built from the same key lists and vocabularies [`check`] reads by, so a key added to one is
/// a key of the other (each key's kind is given here; a key without one is a test's failure). What a schema cannot
/// say (a field's value list among this schema's, names once) is [`check`]'s: it stays the judge.
pub fn json_schema() -> Value {
    use serde_json::json;
    let text = json!({ "type": "string", "pattern": "\\S" });
    let written =
        json!({ "type": "string", "description": "Metin olarak yazılır (\"0\", \"10.5\")." });
    let boolean = json!({ "type": "boolean" });
    let layer_name = json!({ "type": "string", "pattern": "^[a-z][a-z0-9_]{0,62}$" });
    let id = json!({ "type": "string", "pattern": "^[A-Za-z0-9._-]{1,64}$" });
    let kind = json!({ "enum": FIELD_KINDS });
    // An object of `keys`, each key's schema from `kind_of`, closed as the check is (an unknown key refused).
    let object = |keys: &[&str], required: &[&str], kind_of: &dyn Fn(&str) -> Option<Value>| {
        let properties: Map<String, Value> = keys
            .iter()
            .map(|k| {
                let schema = kind_of(k).unwrap_or_else(|| panic!("“{k}”: its kind is not given"));
                ((*k).to_owned(), schema)
            })
            .collect();
        json!({ "type": "object", "properties": properties, "required": required,
                "additionalProperties": false })
    };
    let choice = object(&CHOICE, &["code", "label"], &|k| match k {
        "code" | "label" => Some(text.clone()),
        "description" => Some(json!({ "type": "string" })),
        _ => None,
    });
    let mut domain = object(&DOMAIN, &["id"], &|k| match k {
        "id" => Some(id.clone()),
        "name" => Some(text.clone()),
        "kind" => Some(kind.clone()),
        "values" => Some(json!({ "type": "array", "items": choice.clone() })),
        "min" | "max" => Some(written.clone()),
        "minExclusive" | "maxExclusive" => Some(boolean.clone()),
        "unit" | "description" => Some(json!({ "type": "string" })),
        _ => None,
    });
    // Values or a range.
    domain["anyOf"] = json!([
        { "required": ["values"], "properties": { "values": { "minItems": 1 } } },
        { "required": ["min"] },
        { "required": ["max"] }
    ]);
    let field = object(&FIELD, &["name", "kind"], &|k| match k {
        "name" | "alias" => Some(text.clone()),
        "kind" => Some(kind.clone()),
        "required" | "multiple" | "minExclusive" | "maxExclusive" => Some(boolean.clone()),
        "default" | "min" | "max" => Some(written.clone()),
        "length" => Some(json!({ "type": "integer", "minimum": 1, "maximum": 10_000 })),
        "domain" => Some(
            json!({ "type": "string", "description": "Bu şemanın domains listesindeki bir kimlik." }),
        ),
        _ => None,
    });
    let layer = object(&LAYER, &["name"], &|k| match k {
        "name" => Some(layer_name.clone()),
        "title" => Some(text.clone()),
        "geometry" => Some(json!({ "enum": GEOMETRIES })),
        "fields" => Some(json!({ "type": "array", "items": field.clone() })),
        _ => None,
    });
    let mut schema = object(&TOP, &["layers"], &|k| match k {
        "format" => Some(json!({ "const": FORMAT })),
        "version" => Some(json!({ "type": "integer", "minimum": 1, "maximum": VERSION })),
        "group" => Some(
            json!({ "type": "object", "required": ["id"], "additionalProperties": false,
                                "properties": { "id": layer_name.clone(), "name": text.clone() } }),
        ),
        "domains" => Some(json!({ "type": "array", "items": domain.clone() })),
        "layers" => Some(json!({ "type": "array", "minItems": 1, "items": layer.clone() })),
        _ => None,
    });
    if let Some(o) = schema.as_object_mut() {
        o.insert(
            "$schema".into(),
            json!("https://json-schema.org/draft/2020-12/schema"),
        );
        o.insert(
            "title".into(),
            json!("KentOS extension layer schema (kentos.layerSchema 1)"),
        );
    }
    schema
}

/// What is wrong with `value`, `schema.json` read as JSON (`file` its path in the package).
pub fn check(file: &str, value: &Value) -> Vec<Problem> {
    let mut c = Check {
        file,
        problems: Vec::new(),
    };
    let Some(top) = value.as_object() else {
        c.add(
            String::new(),
            "Katman şeması bir JSON nesnesi ({…}) olmalı.".to_owned(),
        );
        return c.problems;
    };
    c.keys("", top, &TOP);
    if let Some(format) = top.get("format")
        && format.as_str() != Some(FORMAT)
    {
        c.add("/format".to_owned(), format!("Biçim “{FORMAT}” olmalı."));
    }
    if let Some(version) = top.get("version") {
        match version.as_u64() {
            Some(v) if (1..=VERSION).contains(&v) => {}
            Some(v) if v > VERSION => c.add(
                "/version".to_owned(),
                format!("Şema sürüm {v}; bu KentOS {VERSION}. sürümü kurar: daha yeni bir KentOS gerekir."),
            ),
            _ => c.add("/version".to_owned(), format!("Sürüm 1 ile {VERSION} arasında bir tam sayı olmalı.")),
        }
    }
    if let Some(group) = top.get("group") {
        match group.as_object() {
            Some(g) => {
                c.keys("/group", g, &["id", "name"]);
                if let Some(id) = c.text("/group", g, "id")
                    && !is_layer_name(id)
                {
                    c.add(
                        "/group/id".to_owned(),
                        format!("“{id}” bir grup kimliği değil: küçük harf, rakam ve _, harfle başlar (ör. mahal)."),
                    );
                }
                c.optional_text("/group", g, "name");
            }
            None => c.add(
                "/group".to_owned(),
                "Grup bir nesne ({\"id\", \"name\"}) olmalı.".to_owned(),
            ),
        }
    }
    // The value lists, first: the fields link them.
    let mut domains = BTreeSet::new();
    for (at, d) in c.objects("/domains", top.get("domains")) {
        c.keys(&at, d, &DOMAIN);
        if let Some(id) = c.text(&at, d, "id") {
            if !is_id(id) {
                c.add(
                    format!("{at}/id"),
                    format!(
                        "“{id}” bir değer listesi kimliği değil: harf, rakam, -, _ ve ., en çok 64."
                    ),
                );
            } else if !domains.insert(id.to_owned()) {
                c.add(
                    format!("{at}/id"),
                    format!("“{id}” kimlikli iki değer listesi var."),
                );
            }
        }
        c.optional_text(&at, d, "name");
        if let Some(kind) = d.get("kind")
            && !kind.as_str().is_some_and(|k| FIELD_KINDS.contains(&k))
        {
            c.add(
                format!("{at}/kind"),
                format!("Tür şunlardan biri olmalı: {}.", FIELD_KINDS.join(", ")),
            );
        }
        let values = c.objects(&format!("{at}/values"), d.get("values"));
        let ranged = d.contains_key("min") || d.contains_key("max");
        if values.is_empty() && !ranged {
            c.add(
                at.clone(),
                "Değer listesi değerler (values) ya da aralık (min, max) ister.".to_owned(),
            );
        }
        let mut codes = BTreeSet::new();
        for (vat, v) in values {
            c.keys(&vat, v, &CHOICE);
            if let Some(code) = c.text(&vat, v, "code")
                && !codes.insert(code.to_owned())
            {
                c.add(
                    format!("{vat}/code"),
                    format!("“{code}” kodu listede iki kez."),
                );
            }
            c.text(&vat, v, "label");
        }
        for key in ["min", "max"] {
            if d.get(key).is_some_and(|v| !v.is_string()) {
                c.add(
                    format!("{at}/{key}"),
                    format!("“{key}” metin olarak yazılır (\"0\", \"10,5\" değil \"10.5\")."),
                );
            }
        }
        c.boolean(&at, d, "minExclusive");
        c.boolean(&at, d, "maxExclusive");
    }
    // The layers and their fields.
    let layers_at = "/layers";
    let layer_items = match top.get("layers") {
        Some(v) => c.objects(layers_at, Some(v)),
        None => {
            c.add(
                String::new(),
                "“layers” gerekli: en az bir katman.".to_owned(),
            );
            Vec::new()
        }
    };
    if top
        .get("layers")
        .and_then(Value::as_array)
        .is_some_and(Vec::is_empty)
    {
        c.add(layers_at.to_owned(), "En az bir katman olmalı.".to_owned());
    }
    let mut layers = BTreeSet::new();
    for (at, l) in layer_items {
        c.keys(&at, l, &LAYER);
        if let Some(name) = c.text(&at, l, "name") {
            if !is_layer_name(name) {
                c.add(
                    format!("{at}/name"),
                    format!("“{name}” bir katman şeması adı değil: küçük harf, rakam ve _, harfle başlar (ör. bagimsiz_bolum)."),
                );
            } else if !layers.insert(name.to_owned()) {
                c.add(
                    format!("{at}/name"),
                    format!("“{name}” adlı iki katman var."),
                );
            }
        }
        c.optional_text(&at, l, "title");
        if let Some(geometry) = l.get("geometry")
            && !geometry.as_str().is_some_and(|g| GEOMETRIES.contains(&g))
        {
            c.add(
                format!("{at}/geometry"),
                format!(
                    "Katman türü şunlardan biri olmalı: {}.",
                    GEOMETRIES.join(", ")
                ),
            );
        }
        let mut fields = BTreeSet::new();
        for (fat, f) in c.objects(&format!("{at}/fields"), l.get("fields")) {
            c.keys(&fat, f, &FIELD);
            if let Some(field) = c.text(&fat, f, "name")
                && !fields.insert(field.to_lowercase())
            {
                c.add(
                    format!("{fat}/name"),
                    format!("“{field}” alanı katmanda iki kez."),
                );
            }
            match f.get("kind").and_then(Value::as_str) {
                Some(kind) if FIELD_KINDS.contains(&kind) => {}
                Some(_) | None => c.add(
                    format!("{fat}/kind"),
                    format!(
                        "Alanın türü (kind) şunlardan biri olmalı: {}.",
                        FIELD_KINDS.join(", ")
                    ),
                ),
            }
            if let Some(domain) = f.get("domain") {
                match domain.as_str() {
                    Some(id) if domains.contains(id) => {}
                    Some(id) => c.add(
                        format!("{fat}/domain"),
                        format!("“{id}” değer listesi bu şemanın domains listesinde yok."),
                    ),
                    None => c.add(
                        format!("{fat}/domain"),
                        "Değer listesinin kimliği metin olmalı.".to_owned(),
                    ),
                }
            }
            c.optional_text(&fat, f, "alias");
            c.boolean(&fat, f, "required");
            c.boolean(&fat, f, "multiple");
            for key in ["default", "min", "max"] {
                if f.get(key).is_some_and(|v| !v.is_string()) {
                    c.add(
                        format!("{fat}/{key}"),
                        format!("“{key}” metin olarak yazılır."),
                    );
                }
            }
            if let Some(length) = f.get("length")
                && !length.as_u64().is_some_and(|n| (1..=10_000).contains(&n))
            {
                c.add(
                    format!("{fat}/length"),
                    "Uzunluk 1 ile 10 000 arasında bir tam sayı olmalı.".to_owned(),
                );
            }
        }
    }
    c.problems
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn mahal() -> Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/extensions/v1/mahal/schema.json");
        serde_json::from_str(&std::fs::read_to_string(path).expect("the fixture")).expect("JSON")
    }

    #[test]
    fn the_reference_schema_passes() {
        let problems = check("schema.json", &mahal());
        assert!(problems.is_empty(), "{problems:#?}");
    }

    #[test]
    fn each_mistake_is_said_where_it_is() {
        let mut s = mahal();
        s["layers"][0]["geometry"] = json!("polygon");
        s["layers"][1]["fields"][0]["kind"] = json!("string");
        s["layers"][2]["fields"][2]["domain"] = json!("yok");
        s["layers"][3]["name"] = json!("Defin Kaydi");
        s["domains"][0]["values"][1]["code"] = json!("BOS");
        s["renk"] = json!("mavi");
        let problems = check("schema.json", &s);
        let at: Vec<&str> = problems.iter().filter_map(|p| p.at.as_deref()).collect();
        assert_eq!(
            at,
            [
                "/renk",
                "/domains/0/values/1/code",
                "/layers/0/geometry",
                "/layers/1/fields/0/kind",
                "/layers/2/fields/2/domain",
                "/layers/3/name",
            ],
            "{problems:#?}"
        );
        let newer = json!({"version": 2, "layers": [{"name": "a"}]});
        let problems = check("schema.json", &newer);
        assert!(
            problems[0].message.contains("daha yeni bir KentOS"),
            "{problems:#?}"
        );
    }
}
