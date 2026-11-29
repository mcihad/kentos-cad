//! What is wrong with a form's body and with a project's forms (forms.rs re-exports it).

use super::*;

/// The digest a release keeps of its body: the first 32 hex digits of the SHA-256 of its
/// canonical JSON (docs/adr/0253 §2's rule).
/// The digest of the layer's fields `body` binds, in the layer's order (docs/adr/0444 §2): the first 32 hex
/// digits of the SHA-256 of their canonical JSON.
pub fn bound_fields_digest(body: &FormBody, fields: &[crate::LayerField]) -> String {
    let keys: std::collections::BTreeSet<&str> = body
        .walk()
        .into_iter()
        .filter_map(|(_, i)| match i {
            FormItem::Field(f) => Some(f.field.as_str()),
            _ => None,
        })
        .collect();
    let bound: Vec<&crate::LayerField> = fields.iter().filter(|f| keys.contains(f.key())).collect();
    let value = serde_json::to_value(&bound).unwrap_or(serde_json::Value::Null);
    crate::canonical::id_of(&value)
}

pub fn body_digest(body: &FormBody) -> String {
    let value = serde_json::to_value(body).unwrap_or(serde_json::Value::Null);
    crate::canonical::id_of(&value)
}

/// Whether `id` can name a form or an item: 1–64 of letters, digits, `-`, `_` and `.`.
pub fn form_id_ok(id: &str) -> bool {
    !id.is_empty()
        && id.chars().count() <= MOST_FORM_NAME
        && id
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Whether `name` names a form, a tab or a label: trimmed, 1–64 characters, no control characters.
pub fn form_name_ok(name: &str) -> bool {
    let t = name.trim();
    !t.is_empty()
        && t == name
        && name.chars().count() <= MOST_FORM_NAME
        && !name.chars().any(char::is_control)
}

pub(super) fn text_ok(text: &str, most: usize) -> bool {
    text.chars().count() <= most && !text.chars().any(|c| c.is_control() && c != '\n')
}

/// What is wrong with a form's body by its shape, when anything is: ids that hold and are unique,
/// tabs only at the top and alone there, at most four levels and 500 items, texts and rules within
/// their lengths, one or two columns, a check's rule and message not empty.
pub fn body_problem(body: &FormBody) -> Option<String> {
    if let Some(scope) = &body.scope
        && (scope.trim().is_empty() || scope.chars().count() > MOST_SCOPE_LETTERS)
    {
        return Some(format!(
            "Formun kapsamı boş olamaz ve en çok {MOST_SCOPE_LETTERS} harftir; bütün kayıtlar için kapsamı kaldırın."
        ));
    }
    let all = body.walk();
    if all.len() > MOST_FORM_ITEMS {
        return Some(format!(
            "Bir formda en çok {MOST_FORM_ITEMS} öğe olur; {} var.",
            all.len()
        ));
    }
    let tabs_at_top = body
        .items
        .iter()
        .filter(|i| matches!(i, FormItem::Tab { .. }))
        .count();
    if tabs_at_top > 0 && tabs_at_top != body.items.len() {
        return Some(
            "Formun üstünde sekme varsa üstte yalnız sekmeler olur; öbür öğeler bir sekmenin içine girer.".into(),
        );
    }
    if body.steps && tabs_at_top < 2 {
        return Some("Adım adım form en az iki sekmeden olur; her sekme bir adımdır.".into());
    }
    let mut seen = std::collections::HashSet::new();
    for (depth, item) in &all {
        let id = item.id();
        if !form_id_ok(id) {
            return Some(format!(
                "“{id}” bir öğe kimliği olamaz: 1–64 harf, rakam, “-”, “_” ya da “.” olur."
            ));
        }
        if !seen.insert(id) {
            return Some(format!("“{id}” kimliği formda iki kez kullanılmış."));
        }
        if *depth >= MOST_FORM_DEPTH {
            return Some(format!(
                "“{id}” çok derinde: sekme ve gruplar en çok {MOST_FORM_DEPTH} düzey iç içe olur."
            ));
        }
        match item {
            FormItem::Tab {
                label,
                visible_when,
                ..
            } => {
                if *depth > 0 {
                    return Some(format!("“{label}” sekmesi yalnız formun üstünde olur."));
                }
                if !form_name_ok(label) {
                    return Some(format!(
                        "“{id}” sekmesinin adı boş olamaz ve en çok {MOST_FORM_NAME} karakterdir."
                    ));
                }
                if visible_when.as_deref().is_some_and(|r| !rule_ok(r)) {
                    return Some(rule_problem(id));
                }
            }
            FormItem::Group {
                label,
                columns,
                visible_when,
                ..
            } => {
                if label.as_deref().is_some_and(|l| !form_name_ok(l)) {
                    return Some(format!(
                        "“{id}” grubunun adı boş olamaz ve en çok {MOST_FORM_NAME} karakterdir."
                    ));
                }
                if columns.is_some_and(|c| !(1..=2).contains(&c)) {
                    return Some(format!("“{id}” grubu bir ya da iki sütun olur."));
                }
                if visible_when.as_deref().is_some_and(|r| !rule_ok(r)) {
                    return Some(rule_problem(id));
                }
            }
            FormItem::Related {
                label,
                layer,
                field,
                visible_when,
                columns,
                min,
                max,
                actions,
                ..
            } => {
                if let Some(actions) = actions {
                    let mut seen = actions.clone();
                    seen.sort();
                    seen.dedup();
                    if seen.len() != actions.len() {
                        return Some(format!("“{id}” öğesinin eylemleri birer kez yazılır."));
                    }
                }
                if [min, max]
                    .iter()
                    .any(|n| n.is_some_and(|n| n > MOST_RELATED_COUNT))
                    || *max == Some(0)
                    || matches!((min, max), (Some(a), Some(b)) if a > b)
                {
                    return Some(format!(
                        "“{id}” öğesinin en az sayısı 0 ile {MOST_RELATED_COUNT}, en çok sayısı 1 ile {MOST_RELATED_COUNT} arasındadır; en az en çoktan büyük olamaz."
                    ));
                }
                if columns.len() > MOST_RELATED_COLUMNS {
                    return Some(format!(
                        "“{id}” öğesinin tablosu en çok {MOST_RELATED_COLUMNS} sütun olur; {} var.",
                        columns.len()
                    ));
                }
                if columns
                    .iter()
                    .enumerate()
                    .any(|(i, c)| c.trim().is_empty() || columns[..i].contains(c))
                {
                    return Some(format!(
                        "“{id}” öğesinin sütunları boş olamaz, her alan bir kez."
                    ));
                }
                if label.as_deref().is_some_and(|l| !form_name_ok(l)) {
                    return Some(format!(
                        "“{id}” öğesinin adı boş olamaz ve en çok {MOST_FORM_NAME} karakterdir."
                    ));
                }
                if [layer, field]
                    .iter()
                    .any(|t| t.trim().is_empty() || t.chars().count() > MOST_FORM_NAME)
                {
                    return Some(format!(
                        "“{id}” öğesinin katmanı ve alanı yazılmalı, en çok {MOST_FORM_NAME} karakterdir."
                    ));
                }
                if visible_when.as_deref().is_some_and(|r| !rule_ok(r)) {
                    return Some(rule_problem(id));
                }
            }
            FormItem::Attachments {
                label,
                min,
                max,
                visible_when,
                ..
            } => {
                if label.as_deref().is_some_and(|l| !form_name_ok(l)) {
                    return Some(format!(
                        "“{id}” öğesinin adı boş olamaz ve en çok {MOST_FORM_NAME} karakterdir."
                    ));
                }
                if [min, max]
                    .iter()
                    .any(|n| n.is_some_and(|n| n > MOST_FORM_ATTACHMENTS))
                    || matches!((min, max), (Some(a), Some(b)) if a > b)
                {
                    return Some(format!(
                        "“{id}” öğesinin en az ve en çok sayısı 0 ile {MOST_FORM_ATTACHMENTS} arasındadır, en az en çoktan büyük olamaz."
                    ));
                }
                if visible_when.as_deref().is_some_and(|r| !rule_ok(r)) {
                    return Some(rule_problem(id));
                }
            }
            FormItem::Location {
                label,
                visible_when,
                ..
            } => {
                if label.as_deref().is_some_and(|l| !form_name_ok(l)) {
                    return Some(format!(
                        "“{id}” öğesinin adı boş olamaz ve en çok {MOST_FORM_NAME} karakterdir."
                    ));
                }
                if visible_when.as_deref().is_some_and(|r| !rule_ok(r)) {
                    return Some(rule_problem(id));
                }
            }
            FormItem::Divider {
                label,
                visible_when,
                ..
            } => {
                if label.as_deref().is_some_and(|l| !form_name_ok(l)) {
                    return Some(format!(
                        "“{id}” öğesinin adı boş olamaz ve en çok {MOST_FORM_NAME} karakterdir."
                    ));
                }
                if visible_when.as_deref().is_some_and(|r| !rule_ok(r)) {
                    return Some(rule_problem(id));
                }
            }
            FormItem::Action {
                label,
                kind,
                tool,
                step,
                runs,
                pin,
                visible_when,
                ..
            } => {
                if !form_name_ok(label) {
                    return Some(format!(
                        "“{id}” eyleminin adı boş olamaz ve en çok {MOST_FORM_NAME} karakterdir."
                    ));
                }
                // Each kind its own target, the others none (docs/adr/0442 §5).
                match (kind, tool, step) {
                    (ActionKind::Tool, Some(tool), None) if action_tool_ok(tool) => {}
                    (ActionKind::Tool, Some(tool), None) => {
                        return Some(format!(
                            "“{id}” eylemi kayıtlı bir işlem aracını kimliğiyle anar (attributes.calculate ya da bir eklentinin ext.tr.ornek.vitrin.taks gibi); “{tool}” bir araç kimliği değil. Adres, sorgu ya da betik yazılmaz."
                        ));
                    }
                    (ActionKind::Step, None, Some(step)) if form_name_ok(step) => {}
                    (ActionKind::Recompute | ActionKind::Show, None, None) => {}
                    _ => {
                        return Some(format!(
                            "“{id}” eyleminin hedefi türüne uymuyor: araç eylemi yalnız aracın kimliğini, adım eylemi yalnız adımın adını alır; ötekiler hedef almaz."
                        ));
                    }
                }
                if *kind != ActionKind::Tool && !runs.is_auto() {
                    return Some(format!(
                        "“{id}” eyleminin çalışacağı yer yalnız araç eyleminde seçilir."
                    ));
                }
                // An extension tool's pin: that tool's extension, its version and digest (docs/adr/8057 §12).
                if pin
                    .as_ref()
                    .is_some_and(|p| !extension_pin_ok(p, tool.as_deref()))
                {
                    return Some(format!(
                        "“{id}” eyleminin sabitlemesi geçersiz: yalnız bir eklenti aracında, o eklentinin kimliği, sürümü ve sha256 özetiyle yazılır."
                    ));
                }
                if visible_when.as_deref().is_some_and(|r| !rule_ok(r)) {
                    return Some(rule_problem(id));
                }
            }
            FormItem::Note { text, .. } => {
                if text.trim().is_empty() || !text_ok(text, MOST_FORM_TEXT) {
                    return Some(format!(
                        "“{id}” notu boş olamaz ve en çok {MOST_FORM_TEXT} karakterdir."
                    ));
                }
            }
            FormItem::Field(f) => {
                if f.field.trim().is_empty() || f.field.chars().count() > MOST_FORM_NAME {
                    return Some(format!("“{id}” öğesinin bağlı olduğu alan yazılmamış."));
                }
                if f.label.as_deref().is_some_and(|l| !form_name_ok(l)) {
                    return Some(format!(
                        "“{id}” alanının etiketi boş olamaz ve en çok {MOST_FORM_NAME} karakterdir."
                    ));
                }
                for t in [&f.help, &f.placeholder].into_iter().flatten() {
                    if !text_ok(t, MOST_FORM_TEXT) {
                        return Some(format!(
                            "“{id}” alanının yardımı ya da ipucu en çok {MOST_FORM_TEXT} karakterdir."
                        ));
                    }
                }
                for r in [
                    &f.visible_when,
                    &f.required_when,
                    &f.read_only_when,
                    &f.default_expr,
                    &f.calculate,
                    &f.choice_filter,
                ]
                .into_iter()
                .flatten()
                {
                    if !rule_ok(r) {
                        return Some(rule_problem(id));
                    }
                }
                if f.checks.len() > MOST_FORM_CHECKS {
                    return Some(format!(
                        "“{id}” alanında en çok {MOST_FORM_CHECKS} denetim olur."
                    ));
                }
                for c in &f.checks {
                    if !rule_ok(&c.rule)
                        || c.message.trim().is_empty()
                        || !text_ok(&c.message, MOST_FORM_TEXT)
                    {
                        return Some(format!(
                            "“{id}” alanının denetiminin kuralı ve iletisi boş olamaz; kural en çok {MOST_FORM_RULE}, ileti en çok {MOST_FORM_TEXT} karakterdir."
                        ));
                    }
                }
                if let Some(l) = &f.lookup {
                    let names = [Some(&l.layer), Some(&l.key), l.label.as_ref()]
                        .into_iter()
                        .flatten()
                        .chain(l.matches.iter().flat_map(|m| [&m.field, &m.record]))
                        // docs/adr/0439: its order's, columns', copies' and stamp's fields.
                        .chain(l.sort.iter().map(|s| &s.field))
                        .chain(&l.columns)
                        .chain(l.copy.iter().flat_map(|c| [&c.from, &c.to]))
                        .chain(&l.stamp);
                    if names
                        .clone()
                        .any(|t| t.trim().is_empty() || t.chars().count() > MOST_FORM_NAME)
                        || l.matches.len() > MOST_FORM_CHECKS
                        || l.copy.len() > MOST_FORM_CHECKS
                        || l.filter.as_deref().is_some_and(|r| !rule_ok(r))
                    {
                        return Some(format!(
                            "“{id}” alanının listesinin katmanı, alanları ve süzgeci yazılmalı; adlar en çok {MOST_FORM_NAME}, süzgeç {MOST_FORM_RULE} karakter, en çok {MOST_FORM_CHECKS} eşleşme ve kopya olur."
                        ));
                    }
                    if l.columns.len() > MOST_LOOKUP_COLUMNS
                        || l.limit.is_some_and(|n| n == 0 || n > MOST_LOOKUP_LIMIT)
                        || l.spatial
                            .as_ref()
                            .and_then(|s| s.tolerance)
                            .is_some_and(|t| !t.is_finite() || t < 0.0)
                    {
                        return Some(format!(
                            "“{id}” alanının listesi en çok {MOST_LOOKUP_COLUMNS} sütun gösterir, sayfası 1 ile {MOST_LOOKUP_LIMIT} arasındadır, toleransı sıfır ya da artı bir sayıdır."
                        ));
                    }
                }
                if f.min_search.is_some_and(|n| n == 0 || n > MOST_MIN_SEARCH) {
                    return Some(format!(
                        "“{id}” alanının aramaya başlama harf sayısı 1 ile {MOST_MIN_SEARCH} arasındadır."
                    ));
                }
                if f.default
                    .as_deref()
                    .is_some_and(|d| !text_ok(d, MOST_FORM_TEXT))
                {
                    return Some(format!(
                        "“{id}” alanının varsayılanı en çok {MOST_FORM_TEXT} karakterdir."
                    ));
                }
            }
        }
    }
    if body.tests.len() > MOST_FORM_TESTS {
        return Some(format!(
            "Bir formda en çok {MOST_FORM_TESTS} senaryo olur; {} var.",
            body.tests.len()
        ));
    }
    let mut names = std::collections::HashSet::new();
    for t in &body.tests {
        let name = t.name.trim();
        if name.is_empty() || name != t.name || t.name.chars().count() > 64 {
            return Some(format!(
                "“{}” bir senaryo adı olamaz: 1–64 karakter, başında ve sonunda boşluk olmadan.",
                t.name
            ));
        }
        if !names.insert(name) {
            return Some(format!("“{name}” senaryosu formda iki kez var."));
        }
    }
    // The translations (docs/adr/0443 §5): tags, at most twenty, words as the form's own are written.
    if body.translations.len() > MOST_TRANSLATIONS {
        return Some(format!(
            "Bir form kendi dilinden başka en çok {MOST_TRANSLATIONS} dilde yazılır; {} var.",
            body.translations.len()
        ));
    }
    for (tag, words) in &body.translations {
        if !language_tag_ok(tag) {
            return Some(format!(
                "“{tag}” bir dil etiketi olamaz: iki ya da üç küçük harf, isteğe bağlı tire ve iki büyük harf bölge (en, pt-BR); formun kendi dili (tr) çevrilmez."
            ));
        }
        if words.name.as_deref().is_some_and(|n| !form_name_ok(n)) {
            return Some(format!(
                "“{tag}” çevirisinde formun adı 1–64 karakterdir, başında ve sonunda boşluk ve denetim karakteri olmaz."
            ));
        }
        if words.items.len() > MOST_FORM_ITEMS {
            return Some(format!(
                "“{tag}” çevirisinde en çok {MOST_FORM_ITEMS} öğe olur."
            ));
        }
        for (id, w) in &words.items {
            if !form_id_ok(id) {
                return Some(format!(
                    "“{tag}” çevirisinde “{id}” bir öğe kimliği olamaz."
                ));
            }
            if w.label
                .as_deref()
                .is_some_and(|l| l.trim().is_empty() || !text_ok(l, MOST_FORM_TEXT))
                || w.help
                    .as_deref()
                    .is_some_and(|h| !text_ok(h, MOST_FORM_TEXT))
                || w.placeholder
                    .as_deref()
                    .is_some_and(|h| !text_ok(h, MOST_FORM_TEXT))
                || w.choices.len() > MOST_FORM_ITEMS
                || w.choices
                    .values()
                    .any(|l| l.trim().is_empty() || !text_ok(l, MOST_FORM_TEXT))
            {
                return Some(format!(
                    "“{tag}” çevirisinde “{id}” öğesinin sözleri en çok {MOST_FORM_TEXT} karakterdir, ad boş olmaz."
                ));
            }
        }
    }
    None
}

pub(super) fn rule_ok(rule: &str) -> bool {
    !rule.trim().is_empty() && text_ok(rule, MOST_FORM_RULE)
}

pub(super) fn rule_problem(id: &str) -> String {
    format!("“{id}” öğesinin kuralı boş olamaz ve en çok {MOST_FORM_RULE} karakterdir.")
}

/// What is wrong with a project's forms by their shape, for a reader (KCAD, the server); none when
/// they hold: at most 100, ids and names that hold, unique ids, bodies that hold, releases numbered
/// 1, 2, … with the digest of their body, at most 50, `enforce` only with a release.
pub fn forms_problem(forms: &[ProjectForm]) -> Option<String> {
    if forms.len() > MOST_FORMS {
        return Some(format!(
            "Projede en çok {MOST_FORMS} form olur; {} var.",
            forms.len()
        ));
    }
    for (i, f) in forms.iter().enumerate() {
        if !form_id_ok(&f.id) {
            return Some(format!(
                "“{}” bir form kimliği olamaz: 1–64 harf, rakam, “-”, “_” ya da “.” olur.",
                f.id
            ));
        }
        if forms[..i].iter().any(|g| g.id == f.id) {
            return Some(format!("“{}” kimlikli iki form var.", f.id));
        }
        if !form_name_ok(&f.name) {
            return Some(format!(
                "“{}” formunun adı boş olamaz, en çok {MOST_FORM_NAME} karakterdir ve boşlukla başlayıp bitmez.",
                f.id
            ));
        }
        if f.layer.trim().is_empty() {
            return Some(format!("“{}” formunun katmanı yazılmamış.", f.name));
        }
        if let Some(p) = body_problem(&f.draft) {
            return Some(format!("“{}” formunun taslağı: {p}", f.name));
        }
        if f.releases.len() > MOST_FORM_RELEASES {
            return Some(format!(
                "“{}” formunun en çok {MOST_FORM_RELEASES} yayını olur.",
                f.name
            ));
        }
        for (k, r) in f.releases.iter().enumerate() {
            let expected = f.releases.first().map_or(1, |first| first.version) + k as u32;
            if r.version == 0 || r.version != expected {
                return Some(format!(
                    "“{}” formunun yayınları birer artan sürümlerle sıralanır; {} beklenirken {} var.",
                    f.name, expected, r.version
                ));
            }
            if let Some(p) = body_problem(&r.body) {
                return Some(format!("“{}” formunun {}. yayını: {p}", f.name, r.version));
            }
            if r.digest != body_digest(&r.body) {
                return Some(format!(
                    "“{}” formunun {}. yayınının özeti içeriğine uymuyor; yayın değiştirilmiş.",
                    f.name, r.version
                ));
            }
            if r.note
                .as_deref()
                .is_some_and(|n| !text_ok(n, MOST_FORM_TEXT))
            {
                return Some(format!(
                    "“{}” formunun {}. yayınının notu en çok {MOST_FORM_TEXT} karakterdir.",
                    f.name, r.version
                ));
            }
        }
        if f.enforce && f.releases.is_empty() {
            return Some(format!(
                "“{}” formu yayınlanmadan kuralları her yazmada uygulanamaz; önce yayınlayın.",
                f.name
            ));
        }
        // The reviewers' comments (docs/adr/0441 §5): at most 200, numbered once, with a text.
        let mut numbers: Vec<u32> = f.comments.iter().map(|c| c.id).collect();
        numbers.sort_unstable();
        numbers.dedup();
        if f.comments.len() > MOST_FORM_COMMENTS
            || numbers.len() != f.comments.len()
            || f.comments
                .iter()
                .any(|c| c.id == 0 || c.text.trim().is_empty() || !text_ok(&c.text, MOST_FORM_TEXT))
        {
            return Some(format!(
                "“{}” formunun yorumları kurala uymuyor: en çok {MOST_FORM_COMMENTS}, her biri bir kez numaralı ve metinli.",
                f.name
            ));
        }
    }
    None
}

/// The forms a project keeps: those that hold, the first of an id, at most 100.
pub fn sanitized_forms(forms: Vec<ProjectForm>) -> Vec<ProjectForm> {
    let mut kept: Vec<ProjectForm> = Vec::with_capacity(forms.len().min(MOST_FORMS));
    for f in forms {
        if kept.len() == MOST_FORMS {
            break;
        }
        if forms_problem(std::slice::from_ref(&f)).is_none() && !kept.iter().any(|k| k.id == f.id) {
            kept.push(f);
        }
    }
    kept
}

/// The ids of the forms that bind the fields of `layer`.
pub fn forms_of_layer<'a>(forms: &'a [ProjectForm], layer: &str) -> Vec<&'a ProjectForm> {
    forms.iter().filter(|f| f.layer == layer).collect()
}

// A form's change between two versions (`cad.forms.compare`, docs/adr/0427): `kentos_forms::compare` writes them.
/// What happened to an item from one version to the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum FormChangeKind {
    Added,
    Removed,
    /// Under another tab or group, or elsewhere among its siblings.
    Moved,
    /// Its own properties (its items aside).
    Changed,
}
