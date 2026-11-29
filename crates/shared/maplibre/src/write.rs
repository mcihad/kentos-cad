//! A style written as MapLibre JSON: its sources, layers, paint and layout (lib.rs re-exports it).

use super::*;

// ─── Writing ──────────────────────────────────────────────────────────────────────────────────────────

/// The classes of a layer's renderer written into `emit`; how many classes and rules.
pub(super) fn write_renderer(
    emit: &mut Emit<'_>,
    library: &dyn Fn(&str) -> Option<Value>,
    lost: &mut Vec<String>,
) -> usize {
    let renderer = emit.layer.renderer;
    let cx = Cx {
        kinds: emit.layer.kinds,
        opacity: emit.layer.opacity,
    };
    let kind = renderer.get("type").and_then(Value::as_str).unwrap_or("");
    match kind {
        "single" => {
            let sls = set_sls(renderer.get("symbols"), cx, library, lost, "Simge");
            if sls.is_empty() {
                return 0;
            }
            let v = Variant {
                label: emit.layer.name.to_owned(),
                test: None,
                sls,
                min_zoom: None,
                max_zoom: None,
            };
            emit.each(&[v], lost);
            1
        }
        "categorized" => write_categorized(emit, library, lost),
        "graduated" => write_graduated(emit, library, lost),
        "heatmap" => heat::write(emit, lost),
        "rules" => {
            let list = renderer
                .get("rules")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut variants = Vec::new();
            rules_variants(&list, None, cx, library, lost, &mut variants);
            let count = variants.len();
            emit.each(&variants, lost);
            count
        }
        other => {
            lost.push(format!(
                "“{other}” görünüşü MapLibre stiline yazılmadı (tek simge, kategorili, aralıklı, kurallı görünüş ve ısı haritası yazılır)"
            ));
            0
        }
    }
}

pub(super) fn write_categorized(
    emit: &mut Emit<'_>,
    library: &dyn Fn(&str) -> Option<Value>,
    lost: &mut Vec<String>,
) -> usize {
    let renderer = emit.layer.renderer;
    let cx = Cx {
        kinds: emit.layer.kinds,
        opacity: emit.layer.opacity,
    };
    let expr_text = renderer.get("expr").and_then(Value::as_str).unwrap_or("");
    let Some(field) = field_of(expr_text) else {
        lost.push(format!(
            "Kategorili görünüşün “{expr_text}” ifadesi bir alan değil; MapLibre'nin ifadesine çevrilemedi, sınıflar yazılmadı"
        ));
        return 0;
    };
    let mut values: Vec<String> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    let mut variants: Vec<Variant> = Vec::new();
    let mut disabled: Vec<String> = Vec::new();
    for c in renderer
        .get("categories")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let value = c
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let label = c
            .get("label")
            .and_then(Value::as_str)
            .filter(|l| !l.is_empty())
            .unwrap_or(&value)
            .to_owned();
        if c.get("enabled") == Some(&Value::Bool(false)) {
            disabled.push(value);
            continue;
        }
        let sls = set_sls(
            c.get("symbols"),
            cx,
            library,
            lost,
            &format!("“{label}” sınıfı"),
        );
        if sls.is_empty() {
            continue;
        }
        values.push(value.clone());
        labels.push(label.clone());
        variants.push(Variant {
            label,
            test: Some(Filter::Cmp(Op::Eq, field.clone(), Lit::Text(value))),
            sls,
            min_zoom: None,
            max_zoom: None,
        });
    }
    let other = renderer
        .get("other")
        .map(|o| set_sls(Some(o), cx, library, lost, "“Diğerleri” sınıfı"));
    let other = other.filter(|s| !s.is_empty());
    let count = variants.len() + usize::from(other.is_some());
    if count == 0 {
        return 0;
    }
    let all_values: Vec<String> = values.iter().chain(&disabled).cloned().collect();
    let unique = {
        let mut s = all_values.clone();
        s.sort();
        s.dedup();
        s.len() == all_values.len()
    };
    let other_variant = other.map(|sls| Variant {
        label: "Diğerleri".into(),
        test: None,
        sls,
        min_zoom: None,
        max_zoom: None,
    });
    let mut group: Vec<&Variant> = variants.iter().collect();
    if let Some(o) = &other_variant {
        group.push(o);
    }
    if disabled.is_empty() && unique && !variants.is_empty() && alike(&group) {
        let membership = other_variant
            .is_none()
            .then(|| json!(["match", as_text(&field), json!(values), true, false]));
        let mut meta = Map::new();
        let custom: Map<String, Value> = values
            .iter()
            .zip(&labels)
            .filter(|(v, l)| v != l)
            .map(|(v, l)| (v.clone(), json!(l)))
            .collect();
        if !custom.is_empty() {
            meta.insert("kentos:labels".into(), Value::Object(custom));
        }
        let field_c = field.clone();
        let values_c = values.clone();
        let has_other = other_variant.is_some();
        let pick = move |col: &[Value]| {
            let fallback = col[col.len() - 1].clone();
            let n_values = values_c.len();
            let cats = &col[..n_values];
            let fb = if has_other {
                fallback
            } else {
                cats[cats.len() - 1].clone()
            };
            match_of(&field_c, &values_c, cats, &fb)
        };
        merged(emit, &group, &pick, membership, &meta);
        return count;
    }
    // One style layer per class, each with its own filter; the other none of the values.
    let mut all = variants;
    if let Some(mut o) = other_variant {
        let any: Vec<Filter> = all_values
            .iter()
            .map(|v| Filter::Cmp(Op::Eq, field.clone(), Lit::Text(v.clone())))
            .collect();
        o.test = (!any.is_empty()).then(|| Filter::Not(Box::new(Filter::Or(any))));
        all.push(o);
    }
    emit.each(&all, lost);
    count
}

pub(super) fn write_graduated(
    emit: &mut Emit<'_>,
    library: &dyn Fn(&str) -> Option<Value>,
    lost: &mut Vec<String>,
) -> usize {
    let renderer = emit.layer.renderer;
    let cx = Cx {
        kinds: emit.layer.kinds,
        opacity: emit.layer.opacity,
    };
    let expr_text = renderer.get("expr").and_then(Value::as_str).unwrap_or("");
    let Some(field) = field_of(expr_text) else {
        lost.push(format!(
            "Aralıklı görünüşün “{expr_text}” ifadesi bir alan değil; MapLibre'nin ifadesine çevrilemedi, sınıflar yazılmadı"
        ));
        return 0;
    };
    let classes = renderer
        .get("classes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let total = classes.len();
    let mut variants: Vec<Variant> = Vec::new();
    let mut bounds: Vec<(f64, f64)> = Vec::new();
    let mut labels: Vec<Value> = Vec::new();
    for (k, c) in classes.iter().enumerate() {
        let (Some(lo), Some(hi)) = (
            c.get("min").and_then(Value::as_f64),
            c.get("max").and_then(Value::as_f64),
        ) else {
            continue;
        };
        let default_label = format!("{} - {}", num(lo), num(hi));
        let label = c
            .get("label")
            .and_then(Value::as_str)
            .map_or_else(|| default_label.clone(), str::to_owned);
        let sls = set_sls(
            c.get("symbols"),
            cx,
            library,
            lost,
            &format!("“{label}” sınıfı"),
        );
        if sls.is_empty() {
            continue;
        }
        // min ≤ value < max; the last class takes its max too.
        let top = if k + 1 == total { Op::Le } else { Op::Lt };
        bounds.push((lo, hi));
        labels.push(json!(label));
        variants.push(Variant {
            label,
            test: Some(Filter::And(vec![
                Filter::Cmp(Op::Ge, field.clone(), Lit::Num(lo)),
                Filter::Cmp(top, field.clone(), Lit::Num(hi)),
            ])),
            sls,
            min_zoom: None,
            max_zoom: None,
        });
    }
    let count = variants.len();
    if count == 0 {
        return 0;
    }
    let contiguous = bounds.windows(2).all(|w| w[0].1 == w[1].0)
        && bounds.iter().all(|b| b.0 < b.1)
        && count == total;
    let group: Vec<&Variant> = variants.iter().collect();
    if contiguous && alike(&group) {
        let (first, last) = (bounds[0].0, bounds[count - 1].1);
        let filter = all_of(vec![
            has(&field),
            json!([">=", as_num(&field), n(first)]),
            json!(["<=", as_num(&field), n(last)]),
        ]);
        let lows: Vec<f64> = bounds.iter().skip(1).map(|b| b.0).collect();
        let default_labels: Vec<Value> = bounds
            .iter()
            .map(|b| json!(format!("{} - {}", num(b.0), num(b.1))))
            .collect();
        let mut meta = Map::new();
        if labels != default_labels {
            meta.insert("kentos:labels".into(), Value::Array(labels));
        }
        let field_c = field.clone();
        let pick = move |col: &[Value]| step_of(&field_c, &lows, col);
        merged(emit, &group, &pick, filter, &meta);
        return count;
    }
    emit.each(&variants, lost);
    count
}

/// The style of `layers` (bottom first), over `sources` (id → source), `library` giving the project library's
/// symbols by id; `glyphs` the glyph server's URL for the labels' fonts.
pub fn write(
    name: &str,
    layers: &[LayerIn<'_>],
    sources: &Map<String, Value>,
    glyphs: Option<&str>,
    library: &dyn Fn(&str) -> Option<Value>,
) -> Written {
    let mut lost = Vec::new();
    let mut out: Vec<Value> = Vec::new();
    icons::clear();
    let mut rules = 0usize;
    let mut zoomed = false;
    let mut texts = false;
    let mut empty: Vec<String> = Vec::new();
    for layer in layers {
        let k = layer.kinds;
        let mixed = usize::from(k.point) + usize::from(k.line) + usize::from(k.area) > 1;
        let mut emit = Emit {
            layer,
            mixed,
            layers: Vec::new(),
            zoomed: false,
        };
        let mut layer_lost = Vec::new();
        rules += write_renderer(&mut emit, library, &mut layer_lost);
        let before = emit.layers.len();
        label_layers(&mut emit, &mut layer_lost);
        texts |= emit.layers.len() > before
            || emit
                .layers
                .iter()
                .any(|l| l.get("type") == Some(&json!("symbol")));
        zoomed |= emit.zoomed;
        if emit.layers.is_empty() {
            empty.push(layer.id.to_owned());
        }
        let many = layers.len() > 1;
        lost.extend(layer_lost.into_iter().map(|l| {
            if many {
                format!("“{}” katmanı: {l}", layer.name)
            } else {
                l
            }
        }));
        out.extend(emit.layers);
    }
    if zoomed {
        lost.push(
            "ölçek aralıkları yakınlaştırma düzeyine yaklaşık çevrildi (OGC'nin 0,28 mm pikseli, ekvator, 512 pikselli karo)"
                .into(),
        );
    }
    if out
        .iter()
        .any(|l| uses_metres(l.get("paint").unwrap_or(&Value::Null)))
    {
        lost.push(
            "metre cinsinden boylar yakınlaştırmayla büyüyen piksel boylarına çevrildi (ekvatordaki ölçüyle; enlem arttıkça MapLibre'nin Mercator ölçeği metreden farklı olur)"
                .into(),
        );
    }
    let mut style = Map::new();
    style.insert("version".into(), json!(8));
    style.insert("name".into(), json!(name));
    style.insert(
        "metadata".into(),
        json!({ "kentos:format": "kentos-maplibre/1" }),
    );
    style.insert("sources".into(), Value::Object(sources.clone()));
    if texts && let Some(g) = glyphs {
        style.insert("glyphs".into(), json!(g));
    }
    let layers_written = out.len();
    let label_layers = out
        .iter()
        .filter(|l| l.pointer("/metadata/kentos:label").is_some())
        .count();
    style.insert("layers".into(), Value::Array(out));
    let mut text = String::new();
    let _ = writeln!(
        text,
        "{}",
        serde_json::to_string_pretty(&Value::Object(style)).unwrap_or_default()
    );
    Written {
        json: text,
        lost,
        rules,
        layers: layers_written,
        empty,
        labels: label_layers,
        icons: icons::take(),
    }
}

pub(super) fn uses_metres(paint: &Value) -> bool {
    paint.as_object().is_some_and(|p| {
        p.values().any(|v| {
            head(v) == Some("interpolate") && v.get(1).and_then(head) == Some("exponential")
        })
    })
}
