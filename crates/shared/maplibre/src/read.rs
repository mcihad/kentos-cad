//! A MapLibre style read: its layers and its expressions back into filters (lib.rs re-exports it).

use super::*;

// ─── Reading ──────────────────────────────────────────────────────────────────────────────────────────

pub use kentos_formats::sld::Read;

/// A layer of a style as the reader holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct StyleLayer {
    pub id: String,
    /// MapLibre's layer type.
    pub kind: String,
    pub source: Option<String>,
    pub source_layer: Option<String>,
    pub filter: Option<Value>,
    pub paint: Map<String, Value>,
    pub layout: Map<String, Value>,
    pub min_zoom: Option<f64>,
    pub max_zoom: Option<f64>,
    pub metadata: Map<String, Value>,
}

impl StyleLayer {
    /// The KentOS layer a KentOS style wrote this style layer for.
    pub fn kentos_layer(&self) -> Option<&str> {
        self.metadata.get("kentos:layer").and_then(Value::as_str)
    }
}

/// A style as the reader holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub name: Option<String>,
    pub layers: Vec<StyleLayer>,
}

pub(super) fn object(v: &Value, key: &str) -> Map<String, Value> {
    v.get(key)
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

/// A style's layers, or why the text is not a MapLibre style.
pub fn parse(text: &str) -> Result<Style, String> {
    let root: Value =
        serde_json::from_str(text).map_err(|_| "Dosya okunabilir bir JSON değil.".to_owned())?;
    let Some(obj) = root.as_object() else {
        return Err("Dosya bir MapLibre stili değil: kökü bir nesne değil.".into());
    };
    if let Some(v) = obj.get("version")
        && v != &json!(8)
    {
        return Err(format!(
            "Dosya bir MapLibre stili değil ya da sürümü okunamıyor: version {v}, yalnız 8 okunur."
        ));
    }
    let Some(list) = obj.get("layers").and_then(Value::as_array) else {
        return Err("Stilde katman listesi (layers) yok.".into());
    };
    let mut layers = Vec::new();
    for l in list {
        let (Some(id), Some(kind)) = (
            l.get("id").and_then(Value::as_str),
            l.get("type").and_then(Value::as_str),
        ) else {
            continue;
        };
        layers.push(StyleLayer {
            id: id.to_owned(),
            kind: kind.to_owned(),
            source: l.get("source").and_then(Value::as_str).map(str::to_owned),
            source_layer: l
                .get("source-layer")
                .and_then(Value::as_str)
                .map(str::to_owned),
            filter: l.get("filter").cloned(),
            paint: object(l, "paint"),
            layout: object(l, "layout"),
            min_zoom: l.get("minzoom").and_then(Value::as_f64),
            max_zoom: l.get("maxzoom").and_then(Value::as_f64),
            metadata: object(l, "metadata"),
        });
    }
    Ok(Style {
        name: obj.get("name").and_then(Value::as_str).map(str::to_owned),
        layers,
    })
}

// ── Expressions back into filters ─────────────────────────────────────────────

pub(super) fn lit_of(v: &Value) -> Option<Lit> {
    match v {
        Value::Number(x) => x.as_f64().map(Lit::Num),
        Value::String(s) => Some(Lit::Text(s.clone())),
        Value::Bool(b) => Some(Lit::Text(b.to_string())),
        _ => None,
    }
}

/// The field an operand reads: `["get", f]`, alone or under a conversion.
pub(super) fn operand_field(v: &Value) -> Option<String> {
    let a = v.as_array()?;
    match a.first()?.as_str()? {
        "get" if a.len() == 2 => a[1].as_str().map(str::to_owned),
        "to-number" | "to-string" | "number" | "string" if a.len() == 2 => operand_field(&a[1]),
        _ => None,
    }
}

pub(super) fn flip(op: Op) -> Op {
    match op {
        Op::Lt => Op::Gt,
        Op::Le => Op::Ge,
        Op::Gt => Op::Lt,
        Op::Ge => Op::Le,
        other => other,
    }
}

pub(super) fn op_of(name: &str) -> Option<Op> {
    Some(match name {
        "==" => Op::Eq,
        "!=" => Op::Ne,
        "<" => Op::Lt,
        "<=" => Op::Le,
        ">" => Op::Gt,
        ">=" => Op::Ge,
        _ => return None,
    })
}

/// The labels of a `match`/`in` as texts.
pub(super) fn labels_of(v: &Value) -> Option<Vec<Lit>> {
    match v {
        // `["literal", [..]]` holds the labels; a plain array is the labels themselves.
        Value::Array(a) if a.len() == 2 && a[0] == json!("literal") => labels_of(&a[1]),
        Value::Array(a) => a.iter().map(lit_of).collect(),
        other => lit_of(other).map(|l| vec![l]),
    }
}

pub(super) fn or_of_eq(field: &str, labels: Vec<Lit>) -> Filter {
    let mut parts: Vec<Filter> = labels
        .into_iter()
        .map(|l| Filter::Cmp(Op::Eq, field.to_owned(), l))
        .collect();
    if parts.len() == 1 {
        parts.remove(0)
    } else {
        Filter::Or(parts)
    }
}

/// The geometry types a filter part says (`Point`, `LineString`, `Polygon`), when it is one.
pub(super) fn geometry_of(v: &Value) -> Option<Vec<String>> {
    let a = v.as_array()?;
    let kinds = |l: Vec<Lit>| -> Option<Vec<String>> {
        let mut out: Vec<String> = Vec::new();
        for l in l {
            let Lit::Text(t) = l else { return None };
            let t = t.trim_start_matches("Multi").to_owned();
            if !out.contains(&t) {
                out.push(t);
            }
        }
        Some(out)
    };
    let is_geom = |x: &Value| x == &json!(["geometry-type"]) || x == &json!("$type");
    match a.first()?.as_str()? {
        "==" if a.len() == 3 => {
            if is_geom(&a[1]) {
                kinds(vec![lit_of(&a[2])?])
            } else if is_geom(&a[2]) {
                kinds(vec![lit_of(&a[1])?])
            } else {
                None
            }
        }
        "match"
            if a.len() == 5 && is_geom(&a[1]) && a[3] == json!(true) && a[4] == json!(false) =>
        {
            kinds(labels_of(&a[2])?)
        }
        "in" if a.len() == 3 && is_geom(&a[1]) => kinds(labels_of(&a[2])?),
        "in" if a.len() > 2 && a[1] == json!("$type") => {
            kinds(a[2..].iter().map(lit_of).collect::<Option<Vec<_>>>()?)
        }
        _ => None,
    }
}

/// A MapLibre filter expression (the expression form or the legacy one) as a filter.
pub(super) fn to_filter(v: &Value) -> Option<Filter> {
    let a = v.as_array()?;
    let name = a.first()?.as_str()?;
    if let Some(op) = op_of(name)
        && a.len() == 3
    {
        // The legacy form names the key by a bare string.
        let key = |x: &Value| {
            x.as_str()
                .filter(|k| !k.starts_with('$'))
                .map(str::to_owned)
        };
        let (field, lit_v, op) = if let Some(f) = operand_field(&a[1]) {
            (f, &a[2], op)
        } else if let Some(f) = operand_field(&a[2]) {
            (f, &a[1], flip(op))
        } else if let Some(f) = key(&a[1]) {
            (f, &a[2], op)
        } else {
            return like_of(v);
        };
        if lit_v.is_null() {
            return match op {
                Op::Eq => Some(Filter::Null(field)),
                Op::Ne => Some(Filter::Not(Box::new(Filter::Null(field)))),
                _ => None,
            };
        }
        return match lit_of(lit_v)? {
            Lit::Text(t) if t.is_empty() && op == Op::Eq => Some(Filter::Null(field)),
            Lit::Text(t) if t.is_empty() && op == Op::Ne => {
                Some(Filter::Not(Box::new(Filter::Null(field))))
            }
            l => Some(Filter::Cmp(op, field, l)),
        };
    }
    match name {
        "all" => {
            let mut parts: Vec<Filter> = Vec::new();
            for p in &a[1..] {
                match to_filter(p)? {
                    Filter::And(inner) => parts.extend(inner),
                    other => parts.push(other),
                }
            }
            Some(tidy(parts))
        }
        "any" => {
            // The pattern the writer gives a null: not there, or an empty text.
            if a.len() == 3
                && let Some(Filter::Null(f)) = null_pattern(&a[1], &a[2])
            {
                return Some(Filter::Null(f));
            }
            let parts: Option<Vec<Filter>> = a[1..].iter().map(to_filter).collect();
            let parts = parts?;
            Some(match parts.len() {
                1 => parts.into_iter().next()?,
                _ => Filter::Or(parts),
            })
        }
        "!" if a.len() == 2 => {
            if let Some(f) = has_of(&a[1]) {
                return Some(Filter::Null(f));
            }
            Some(Filter::Not(Box::new(to_filter(&a[1])?)))
        }
        "has" if a.len() == 2 => a[1]
            .as_str()
            .map(|f| Filter::Not(Box::new(Filter::Null(f.to_owned())))),
        "!has" if a.len() == 2 => a[1].as_str().map(|f| Filter::Null(f.to_owned())),
        "in" | "!in" => {
            let (field, labels) = if a.len() == 3 && operand_field(&a[1]).is_some() {
                (operand_field(&a[1])?, labels_of(&a[2])?)
            } else if a.len() >= 2 && a[1].as_str().is_some_and(|k| !k.starts_with('$')) {
                (
                    a[1].as_str()?.to_owned(),
                    a[2..].iter().map(lit_of).collect::<Option<Vec<_>>>()?,
                )
            } else {
                return None;
            };
            let f = or_of_eq(&field, labels);
            Some(if name == "!in" {
                Filter::Not(Box::new(f))
            } else {
                f
            })
        }
        "match" if a.len() == 5 => {
            let field = operand_field(&a[1])?;
            let f = or_of_eq(&field, labels_of(&a[2])?);
            match (&a[3], &a[4]) {
                (Value::Bool(true), Value::Bool(false)) => Some(f),
                (Value::Bool(false), Value::Bool(true)) => Some(Filter::Not(Box::new(f))),
                _ => None,
            }
        }
        _ => None,
    }
}

/// `["!", ["has", f]]`'s field.
pub(super) fn has_of(v: &Value) -> Option<String> {
    let a = v.as_array()?;
    (a.len() == 2 && a[0] == json!("has")).then(|| a[1].as_str().map(str::to_owned))?
}

pub(super) fn null_pattern(not_there: &Value, empty: &Value) -> Option<Filter> {
    let a = not_there.as_array()?;
    if a.len() != 2 || a[0] != json!("!") {
        return None;
    }
    let f = has_of(&a[1])?;
    let e = empty.as_array()?;
    (e.len() == 3
        && e[0] == json!("==")
        && operand_field(&e[1]).as_deref() == Some(&f)
        && e[2] == json!(""))
    .then_some(Filter::Null(f))
}

/// The LIKE patterns the writer gives a prefix, a suffix and a containment.
pub(super) fn like_of(v: &Value) -> Option<Filter> {
    let a = v.as_array()?;
    if a.len() != 3 {
        return None;
    }
    let (op, x, y) = (a[0].as_str()?, &a[1], &a[2]);
    let slice = x.as_array()?;
    match (op, slice.first().and_then(Value::as_str)) {
        ("==", Some("slice")) => {
            let field = operand_field(slice.get(1)?)?;
            let body = y.as_str()?;
            let len = body.chars().count();
            if slice.len() == 4 && slice[2] == json!(0) && slice[3].as_u64()? as usize == len {
                return Some(Filter::Like(field, format!("{body}%")));
            }
            if slice.len() == 3 {
                let from = slice[2].as_array()?;
                if from.len() == 3
                    && from[0] == json!("-")
                    && from[2].as_u64()? as usize == len
                    && from[1].as_array()?.first().and_then(Value::as_str) == Some("length")
                {
                    return Some(Filter::Like(field, format!("%{body}")));
                }
            }
            None
        }
        ("!=", Some("index-of")) if y == &json!(-1) => {
            let body = slice.get(1)?.as_str()?;
            let field = operand_field(slice.get(2)?)?;
            Some(Filter::Like(field, format!("%{body}%")))
        }
        _ => None,
    }
}

pub(super) fn mentions(f: &Filter, field: &str) -> bool {
    match f {
        Filter::Cmp(_, n, _) | Filter::Between(n, _, _) | Filter::Null(n) | Filter::Like(n, _) => {
            n == field
        }
        Filter::And(p) | Filter::Or(p) => p.iter().any(|x| mentions(x, field)),
        Filter::Not(i) => mentions(i, field),
    }
}

/// An `all`'s parts tidied: a `has` guard whose field another part reads dropped, the same part said twice said
/// once, a pair of bounds a Between.
pub(super) fn tidy(parts: Vec<Filter>) -> Filter {
    let mut kept: Vec<Filter> = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        if let Filter::Not(inner) = p
            && let Filter::Null(field) = &**inner
            && parts.iter().enumerate().any(|(j, q)| {
                j != i
                    && mentions(q, field)
                    && !matches!(q, Filter::Not(x) if matches!(&**x, Filter::Null(_)))
            })
        {
            continue;
        }
        if !kept.contains(p) {
            kept.push(p.clone());
        }
    }
    if kept.len() == 2
        && let (Filter::Cmp(Op::Ge, f1, Lit::Num(a)), Filter::Cmp(Op::Le, f2, Lit::Num(b))) =
            (&kept[0], &kept[1])
        && f1 == f2
    {
        return Filter::Between(f1.clone(), *a, *b);
    }
    match kept.len() {
        1 => kept.remove(0),
        _ => Filter::And(kept),
    }
}

/// A layer's filter: what it says of the objects, and of their geometry.
pub(super) struct FilterIn {
    pub(super) filter: Option<Filter>,
    pub(super) geometry: Option<Vec<String>>,
}

pub(super) fn filter_in(v: Option<&Value>) -> Result<FilterIn, String> {
    let Some(v) = v else {
        return Ok(FilterIn {
            filter: None,
            geometry: None,
        });
    };
    if v == &json!(true) {
        return Ok(FilterIn {
            filter: None,
            geometry: None,
        });
    }
    let parts: Vec<&Value> = match v.as_array() {
        Some(a) if a.first() == Some(&json!("all")) => a[1..].iter().collect(),
        _ => vec![v],
    };
    let mut geometry: Option<Vec<String>> = None;
    let mut rest: Vec<Value> = Vec::new();
    for p in parts {
        match geometry_of(p) {
            Some(g) => geometry = Some(g),
            None => rest.push(p.clone()),
        }
    }
    let filter = match rest.len() {
        0 => None,
        _ => {
            let mut all = vec![json!("all")];
            all.extend(rest);
            Some(to_filter(&Value::Array(all)).ok_or_else(|| {
                "süzgeci KentOS'un ifadesine çevrilemedi (yalnız alanın değerinin karşılaştırmaları, boşluk, in, match ve all, any, ! okunur)"
                    .to_owned()
            })?)
        }
    };
    Ok(FilterIn { filter, geometry })
}
