//! The kind's own properties in the inspector (design §11): a short list per
//! kind, each a path in the item's JSON, a field of the KentOS inspector and
//! how its value is written there. A change is the core's `SetItemProps`
//! with a JSON merge of that path, for every chosen item of the kind; where
//! the chosen items differ the field says “Çeşitli”.

use kentos_sheet::model::Item;
use kentos_ui::attribute::{Field, Value};
use serde_json::{Value as Json, json};

use crate::designer::Designer;

/// How a property's JSON is shown and written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Conv {
    Text,
    /// A text whose absence is the default (a coordinate list's heading,
    /// docs/adr/0206 §3): empty writes none.
    Optional,
    /// A whole number.
    Int,
    Real,
    /// Lossless numeric text; viewport ratios must not inherit display precision.
    ExactReal,
    Scale,
    /// Micrometres shown as millimetres.
    Mm,
    /// Thousandths of a degree shown as degrees.
    Deg,
    Bool,
    /// One of these JSON strings or numbers, shown by their names.
    Choice(&'static [(&'static str, &'static str)]),
    /// One of the sheet's viewports (the item a scale bar, north arrow or legend reads); none: the first.
    Viewport,
}

/// A property of the kind: where it is and what it is.
#[derive(Clone, Debug)]
pub(crate) struct Prop {
    pub path: &'static [&'static str],
    pub label: &'static str,
    pub conv: Conv,
    pub multiline: bool,
    pub description: &'static str,
}

const fn prop(path: &'static [&'static str], label: &'static str, conv: Conv) -> Prop {
    Prop {
        path,
        label,
        conv,
        multiline: false,
        description: "",
    }
}

const WEIGHTS: &[(&str, &str)] = &[
    ("400", "Normal"),
    ("500", "Orta"),
    ("600", "Yarı kalın"),
    ("700", "Kalın"),
];
const ALIGN: &[(&str, &str)] = &[("left", "Sol"), ("center", "Orta"), ("right", "Sağ")];
const VALIGN: &[(&str, &str)] = &[("top", "Üst"), ("middle", "Orta"), ("bottom", "Alt")];
const FIT: &[(&str, &str)] = &[("none", "Sığdırma"), ("shrinkToFit", "Küçülterek sığdır")];
const BAR_STYLE: &[(&str, &str)] = &[
    ("singleBox", "Tek kutu"),
    ("doubleBox", "Çift kutu"),
    ("ticks", "Çentikli"),
    ("stepped", "Basamaklı"),
    ("hollow", "Boş kutu"),
    ("numeric", "Sayısal ölçek"),
];
const UNIT: &[(&str, &str)] = &[
    ("auto", "Kendiliğinden"),
    ("m", "Metre"),
    ("km", "Kilometre"),
];
const NORTH: &[(&str, &str)] = &[("grid", "Plan kuzeyi"), ("true", "Coğrafi kuzey")];
const NORTH_STYLE: &[(&str, &str)] = &[
    ("kentosK", "KentOS"),
    ("simple", "Basit ok"),
    ("compass", "Pusula"),
];
const PICTURE_FIT: &[(&str, &str)] = &[
    ("contain", "İçine sığdır"),
    ("cover", "Kapla"),
    ("stretch", "Ger"),
    ("original", "Özgün boy"),
];
const LINE_END: &[(&str, &str)] = &[
    ("none", "Yok"),
    ("arrow", "Ok"),
    ("dot", "Nokta"),
    ("bar", "Çizgi"),
];
const BORDER: &[(&str, &str)] = &[("single", "Tek çizgi"), ("double", "Çift çizgi")];

/// The fonts of the core's table by their families' names.
fn font_choices() -> &'static [(&'static str, &'static str)] {
    &[
        ("barlow", "Barlow"),
        ("arimo", "Arimo"),
        ("overpass", "Overpass"),
        ("quicksand", "Quicksand"),
        ("architects-daughter", "Architects Daughter"),
        ("courier-prime", "Courier Prime"),
        ("plex-mono", "IBM Plex Mono"),
    ]
}

/// The properties of a kind (its `type`).
pub(crate) fn props_of(kind: &str) -> Vec<Prop> {
    match kind {
        "viewport" => vec![
            prop(&["kind", "view", "scale"], "Ölçek (1:…)", Conv::Scale),
            prop(
                &["kind", "annotationScale"],
                "Özel açıklama ölçeği (1:…)",
                Conv::ExactReal,
            ),
            prop(
                &["kind", "view", "ratio", "paper"],
                "Oran: kâğıt",
                Conv::ExactReal,
            ),
            prop(
                &["kind", "view", "ratio", "model"],
                "Oran: model",
                Conv::ExactReal,
            ),
            prop(&["kind", "view", "center", "x"], "Merkez Y (m)", Conv::Real),
            prop(&["kind", "view", "center", "y"], "Merkez X (m)", Conv::Real),
            prop(&["kind", "viewLocked"], "Görünümü kilitle", Conv::Bool),
            prop(&["kind", "view", "rotation"], "Dönüş", Conv::Deg),
            prop(&["kind", "labelBand"], "Yazı bandı", Conv::Mm),
        ],
        "text" => vec![
            Prop {
                multiline: true,
                description: "[% @proje_adi %] gibi değerler ve ifadeler yazılabilir.",
                ..prop(&["kind", "content"], "Metin", Conv::Text)
            },
            prop(
                &["kind", "style", "font"],
                "Yazı tipi",
                Conv::Choice(font_choices()),
            ),
            prop(&["kind", "style", "size"], "Boyut", Conv::Mm),
            prop(
                &["kind", "style", "weight"],
                "Kalınlık",
                Conv::Choice(WEIGHTS),
            ),
            prop(&["kind", "style", "italic"], "Eğik", Conv::Bool),
            prop(&["kind", "style", "color"], "Renk", Conv::Text),
            prop(&["kind", "align"], "Yatay hiza", Conv::Choice(ALIGN)),
            prop(&["kind", "valign"], "Dikey hiza", Conv::Choice(VALIGN)),
            prop(&["kind", "wrap"], "Satır kaydır", Conv::Bool),
            prop(&["kind", "fit"], "Sığdırma", Conv::Choice(FIT)),
        ],
        "scaleBar" => vec![
            prop(&["kind", "viewport"], "Görünüm penceresi", Conv::Viewport),
            prop(&["kind", "style"], "Biçim", Conv::Choice(BAR_STYLE)),
            prop(&["kind", "segments"], "Bölüm", Conv::Int),
            prop(&["kind", "unit"], "Birim", Conv::Choice(UNIT)),
            prop(&["kind", "showScale"], "Ölçeği yaz", Conv::Bool),
            prop(&["kind", "height"], "Yükseklik", Conv::Mm),
        ],
        "northArrow" => vec![
            prop(&["kind", "viewport"], "Görünüm penceresi", Conv::Viewport),
            prop(&["kind", "north"], "Kuzey", Conv::Choice(NORTH)),
            prop(&["kind", "style"], "Biçim", Conv::Choice(NORTH_STYLE)),
            prop(&["kind", "note"], "Yakınsama notu", Conv::Bool),
            prop(&["kind", "color"], "Renk", Conv::Text),
        ],
        "legend" => vec![
            prop(&["kind", "viewport"], "Görünüm penceresi", Conv::Viewport),
            prop(&["kind", "title"], "Başlık", Conv::Text),
            prop(&["kind", "columns"], "Sütun", Conv::Int),
        ],
        "picture" => vec![
            prop(&["kind", "fit"], "Sığdırma", Conv::Choice(PICTURE_FIT)),
            prop(&["kind", "clip"], "Çerçevede kırp", Conv::Bool),
        ],
        "shape" => vec![
            prop(&["kind", "fill"], "Dolgu", Conv::Text),
            prop(&["kind", "stroke", "color"], "Çizgi rengi", Conv::Text),
            prop(&["kind", "stroke", "width"], "Çizgi kalınlığı", Conv::Mm),
        ],
        "line" => vec![
            prop(&["kind", "stroke", "color"], "Renk", Conv::Text),
            prop(&["kind", "stroke", "width"], "Kalınlık", Conv::Mm),
            prop(&["kind", "start"], "Başlangıç", Conv::Choice(LINE_END)),
            prop(&["kind", "end"], "Bitiş", Conv::Choice(LINE_END)),
        ],
        "table" => vec![
            prop(&["kind", "title"], "Başlık", Conv::Text),
            prop(&["kind", "header"], "Başlık satırı", Conv::Bool),
            prop(&["kind", "zebra"], "Zebra rengi", Conv::Text),
        ],
        // Its source, what it gives and the points' names are the inspector's own part
        // (inspector_view.rs `coordinate_part`, docs/adr/0206 §2); its headings here, each empty
        // for its default (§3).
        "coordinateList" => vec![
            prop(&["kind", "title"], "Başlık", Conv::Text),
            prop(&["kind", "decimals"], "Ondalık", Conv::Int),
            prop(&["kind", "z"], "Z sütunu", Conv::Bool),
            Prop {
                description: "İlk nokta son satırda yeniden: kapalı şekil.",
                ..prop(&["kind", "closingRow"], "Kapanış satırı", Conv::Bool)
            },
            Prop {
                description: "Kapalı şeklin alanı, çizimin ölçtüğü gibi (yaylar dahil).",
                ..prop(&["kind", "areaRow"], "Alan satırı", Conv::Bool)
            },
            Prop {
                description: "Sütun başlığı; boş: Nokta.",
                ..prop(
                    &["kind", "columns", "point"],
                    "Nokta başlığı",
                    Conv::Optional,
                )
            },
            Prop {
                description: "Boş: Y (m); yerel projede X (m). Birimi başlığa siz yazarsınız.",
                ..prop(&["kind", "columns", "east"], "Doğu başlığı", Conv::Optional)
            },
            Prop {
                description: "Boş: X (m); yerel projede Y (m).",
                ..prop(
                    &["kind", "columns", "north"],
                    "Kuzey başlığı",
                    Conv::Optional,
                )
            },
            Prop {
                description: "Boş: Z (m).",
                ..prop(&["kind", "columns", "z"], "Z başlığı", Conv::Optional)
            },
            Prop {
                description: "Alan satırının sözü; boş: Alan.",
                ..prop(&["kind", "columns", "area"], "Alan sözü", Conv::Optional)
            },
        ],
        "border" => vec![prop(&["kind", "style"], "Biçim", Conv::Choice(BORDER))],
        _ => Vec::new(),
    }
}

fn at<'a>(v: &'a Json, path: &[&str]) -> Option<&'a Json> {
    path.iter().try_fold(v, |v, k| v.get(*k))
}

/// A viewport's own view; none for another item (docs/adr/0206 §1).
pub(crate) fn fixed_viewport(i: &Item) -> Option<&kentos_sheet::kinds::ViewportCamera> {
    match &i.kind {
        kentos_sheet::kinds::ItemKind::Viewport(m) => Some(&m.view),
        _ => None,
    }
}

/// The item's value of a property, as the inspector shows it.
pub(crate) fn read(item_json: &Json, p: &Prop, viewports: &[(String, String)]) -> Value {
    if p.path == ["kind", "viewLocked"] {
        return Value::Bool(
            at(item_json, p.path)
                .and_then(Json::as_bool)
                .unwrap_or(false),
        );
    }
    if p.conv == Conv::Scale {
        let view = at(item_json, &["kind", "view"]);
        let ratio = view.and_then(|v| v.get("ratio"));
        let denominator = ratio
            .and_then(|r| Some(r.get("model")?.as_f64()? / r.get("paper")?.as_f64()?))
            .or_else(|| view?.get("scale")?.as_f64());
        return denominator.map_or(Value::Null, |n| Value::Text(n.to_string()));
    }
    let Some(v) = at(item_json, p.path) else {
        return Value::Null;
    };
    match p.conv {
        Conv::Text | Conv::Optional => v
            .as_str()
            .map_or(Value::Null, |s| Value::Text(s.to_owned())),
        Conv::Scale | Conv::ExactReal => v
            .as_f64()
            .map_or(Value::Null, |n| Value::Text(n.to_string())),
        Conv::Real => v.as_f64().map_or(Value::Null, Value::Real),
        Conv::Int => v.as_i64().map_or(Value::Null, Value::Integer),
        Conv::Mm => v.as_f64().map_or(Value::Null, |x| Value::Real(x / 1000.0)),
        Conv::Deg => v.as_f64().map_or(Value::Null, |x| Value::Real(x / 1000.0)),
        Conv::Bool => v.as_bool().map_or(Value::Null, Value::Bool),
        Conv::Choice(options) => {
            let raw = match v {
                Json::String(s) => s.clone(),
                other => other.to_string(),
            };
            Value::Text(
                options
                    .iter()
                    .find(|(k, _)| *k == raw)
                    .map_or(raw.clone(), |(_, label)| (*label).to_owned()),
            )
        }
        Conv::Viewport => {
            let id = v.as_str().unwrap_or_default();
            Value::Text(
                viewports
                    .iter()
                    .find(|(m, _)| m == id)
                    .map_or_else(|| id.to_owned(), |(_, n)| n.clone()),
            )
        }
    }
}

/// The JSON written for a value the inspector gave; none when it cannot be written (an empty number).
pub(crate) fn write(p: &Prop, value: &Value, viewports: &[(String, String)]) -> Option<Json> {
    let leaf = match (p.conv, value) {
        (Conv::Text, Value::Text(s)) => json!(s),
        (Conv::Text, Value::Null) => json!(""),
        (Conv::Optional, Value::Text(s)) if !s.trim().is_empty() => json!(s),
        (Conv::Optional, Value::Text(_) | Value::Null) => Json::Null,
        (Conv::Scale | Conv::ExactReal, Value::Text(s)) => {
            let n = s.trim().replace(',', ".").parse::<f64>().ok()?;
            if !n.is_finite() {
                return None;
            }
            json!(n)
        }
        (Conv::Scale | Conv::ExactReal | Conv::Real, v) => json!(v.as_f64()?),
        (Conv::Int, v) => json!(v.as_f64()?.round() as i64),
        (Conv::Mm | Conv::Deg, v) => json!((v.as_f64()? * 1000.0).round() as i64),
        (Conv::Bool, Value::Bool(b)) => json!(b),
        (Conv::Choice(options), Value::Text(label)) => {
            let raw = options.iter().find(|(_, l)| l == label).map(|(k, _)| *k)?;
            raw.parse::<i64>().map_or_else(|_| json!(raw), |n| json!(n))
        }
        (Conv::Viewport, Value::Text(name)) => json!(
            viewports
                .iter()
                .find(|(_, n)| n == name)
                .map(|(id, _)| id.clone())?
        ),
        _ => return None,
    };
    // {"kind": {"style": {"size": 2500}}}: a merge that changes only that leaf.
    let patch = p
        .path
        .iter()
        .rev()
        .fold(leaf, |inner, key| json!({ *key: inner }));
    if p.conv == Conv::Scale {
        let n = patch["kind"]["view"]["scale"].as_f64()?;
        // The integer field stays a compatibility fallback; the explicit ratio is authoritative.
        return Some(json!({"kind":{"view":{"ratio":{"paper":1.,"model":n}}}}));
    }
    Some(patch)
}

/// The inspector field of a property.
pub(crate) fn field_of(p: &Prop, viewports: &[(String, String)]) -> Field {
    let mut f = match p.conv {
        Conv::Text | Conv::Optional => Field::text(p.label),
        Conv::Scale | Conv::ExactReal => Field::text(p.label),
        Conv::Real => Field::real(p.label, 6).point(),
        Conv::Int => Field::integer(p.label),
        // The display rule (ADR 0149): a point, never a comma.
        Conv::Mm => Field::real(p.label, 1).unit("mm").point(),
        Conv::Deg => Field::real(p.label, 1).unit("°").point(),
        Conv::Bool => Field::boolean(p.label),
        Conv::Choice(options) => Field::choice(p.label, options.iter().map(|(_, l)| *l)),
        Conv::Viewport => Field::choice(p.label, viewports.iter().map(|(_, n)| n.clone())),
    };
    if p.multiline {
        f = f.multiline();
    }
    if !p.description.is_empty() {
        f = f.description(p.description);
    }
    f
}

/// A property of the chosen items as the inspector holds it.
#[derive(Clone, Debug)]
pub struct KindField {
    pub(crate) prop: Prop,
    pub field: Field,
    pub value: Value,
    /// The chosen items differ here.
    pub varies: bool,
}

/// The sheet's viewports by id and name, for the fields that name one.
pub(crate) fn viewports_of(items: &[Item]) -> Vec<(String, String)> {
    items
        .iter()
        .filter(|i| matches!(i.kind, kentos_sheet::kinds::ItemKind::Viewport(_)))
        .map(|i| (i.id.clone(), i.name.clone()))
        .collect()
}

/// The kind fields of the chosen items: those of their kind when they are all one kind.
pub(crate) fn refresh_fields(d: &mut Designer) {
    let chosen = d.chosen();
    let constraints = chosen.iter().map(|i| i.constraints).collect();
    let kind = chosen.first().map(|i| i.kind.type_name());
    if chosen.is_empty() || chosen.iter().any(|i| Some(i.kind.type_name()) != kind) {
        d.kind_fields.clear();
        d.chosen_constraints = constraints;
        return;
    }
    let viewports = viewports_of(d.items());
    let jsons: Vec<Json> = chosen
        .iter()
        .filter_map(|i| {
            let mut item = (**i).clone();
            if let Ok(view) = kentos_sheet::viewport::effective_fixed_view(i, &d.ctx.named_views)
                && let kentos_sheet::ItemKind::Viewport(m) = &mut item.kind
            {
                m.view = view;
            }
            serde_json::to_value(item).ok()
        })
        .collect();
    let mut out = Vec::new();
    for p in props_of(kind.unwrap_or_default()) {
        if p.path == ["kind", "viewLocked"] && chosen.len() == 1 {
            continue;
        }
        if p.path.starts_with(&["kind", "view", "ratio"])
            && !chosen
                .iter()
                .all(|i| fixed_viewport(i).is_some_and(|v| v.ratio.is_some()))
        {
            continue;
        }
        if p.path.starts_with(&["kind", "view", "center"])
            && !chosen
                .iter()
                .all(|i| fixed_viewport(i).is_some_and(|v| v.center.is_some()))
        {
            continue;
        }
        let values: Vec<Value> = jsons.iter().map(|j| read(j, &p, &viewports)).collect();
        // A property none of the items has (a viewport's centre before it is placed) is not shown.
        if values.iter().all(Value::is_null)
            && !matches!(p.conv, Conv::Text | Conv::Optional | Conv::Viewport)
        {
            continue;
        }
        let varies = values.windows(2).any(|w| w[0] != w[1]);
        out.push(KindField {
        field: {
            let field = field_of(&p, &viewports);
            if p.path.starts_with(&["kind", "view"])
                && chosen
                    .iter()
                    .any(|i| matches!(&i.kind,kentos_sheet::ItemKind::Viewport(m)if m.view_locked||m.source.is_link()))
            {
                field.read_only()
            } else {
                field
            }
        },
        value: if varies {
            Value::Null
        } else {
            values.into_iter().next().unwrap_or_default()
        },
        varies,
        prop: p,
    });
    }
    d.kind_fields = out;
    d.chosen_constraints = constraints;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_property_is_read_and_written_as_a_merge_of_its_path() {
        let p = prop(&["kind", "style", "size"], "Boyut", Conv::Mm);
        let item = json!({ "kind": { "type": "text", "style": { "size": 2500 } } });
        assert_eq!(read(&item, &p, &[]), Value::Real(2.5));
        assert_eq!(
            write(&p, &Value::Real(3.5), &[]),
            Some(json!({ "kind": { "style": { "size": 3500 } } }))
        );
        let w = prop(
            &["kind", "style", "weight"],
            "Kalınlık",
            Conv::Choice(WEIGHTS),
        );
        assert_eq!(
            read(&json!({ "kind": { "style": { "weight": 600 } } }), &w, &[]),
            Value::Text("Yarı kalın".into())
        );
        assert_eq!(
            write(&w, &Value::Text("Kalın".into()), &[]),
            Some(json!({ "kind": { "style": { "weight": 700 } } }))
        );
        let a = prop(&["kind", "align"], "Hiza", Conv::Choice(ALIGN));
        assert_eq!(
            write(&a, &Value::Text("Sağ".into()), &[]),
            Some(json!({ "kind": { "align": "right" } }))
        );
        let m = prop(&["kind", "viewport"], "Görünüm penceresi", Conv::Viewport);
        let viewports = vec![("m1".to_owned(), "Görünüm penceresi".to_owned())];
        assert_eq!(
            read(&json!({ "kind": { "viewport": "m1" } }), &m, &viewports),
            Value::Text("Görünüm penceresi".into())
        );
        assert_eq!(
            write(&m, &Value::Text("Görünüm penceresi".into()), &viewports),
            Some(json!({ "kind": { "viewport": "m1" } }))
        );
        assert_eq!(
            write(
                &prop(&["kind", "segments"], "Bölüm", Conv::Int),
                &Value::Null,
                &[]
            ),
            None
        );
    }

    #[test]
    fn exact_viewport_values_survive_unrelated_edits_and_denominator_text_roundtrips() {
        let cases: Json =
            serde_json::from_str(include_str!("../../../fixtures/sheet/v1/viewports.json"))
                .unwrap();
        for case in cases["cases"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["expected"].get("ratio").is_some())
        {
            let ratio = &case["expected"]["ratio"];
            let mut item = case["sheet"]["items"][0].clone();
            item["kind"]["view"]["ratio"] = ratio.clone();
            let props = props_of("viewport");
            for key in ["paper", "model"] {
                let p = props
                    .iter()
                    .find(|p| p.path == ["kind", "view", "ratio", key])
                    .unwrap();
                let value = read(&item, p, &[]);
                let patch = write(p, &value, &[]).unwrap();
                assert_eq!(
                    at(&patch, p.path).and_then(Json::as_f64),
                    ratio.get(key).and_then(Json::as_f64)
                );
            }
            let scale = props.iter().find(|p| p.conv == Conv::Scale).unwrap();
            let value = read(&item, scale, &[]);
            let patch = write(scale, &value, &[]).unwrap();
            assert_eq!(
                patch["kind"]["view"]["ratio"]["model"].as_f64().unwrap(),
                ratio["model"].as_f64().unwrap() / ratio["paper"].as_f64().unwrap()
            );
        }
        let p = prop(&["kind", "view", "scale"], "Ölçek", Conv::Scale);
        assert!(write(&p, &Value::Text("NaN".into()), &[]).is_none());
        assert_eq!(
            write(&p, &Value::Text("37,5".into()), &[]).unwrap()["kind"]["view"]["ratio"]["model"],
            37.5
        );
    }

    #[test]
    fn every_kind_s_properties_are_its_own() {
        // Each path exists in the kind's defaults (a typo would never show).
        for kind in [
            "viewport",
            "text",
            "scaleBar",
            "northArrow",
            "legend",
            "picture",
            "shape",
            "line",
            "table",
            "coordinateList",
            "border",
        ] {
            let item = Item::new(
                "x",
                "x",
                kentos_sheet::units::RectUm::new(0, 0, 10, 10),
                kentos_sheet::kinds::default_kind(kind).unwrap(),
            );
            let j = serde_json::to_value(&item).unwrap();
            for p in props_of(kind) {
                // Optional fields of the defaults (a viewport's link, a shape's fill) may
                // be absent.
                let optional = matches!(p.conv, Conv::Viewport | Conv::Optional)
                    || p.path.last() == Some(&"fill")
                    || p.path.last() == Some(&"zebra")
                    || p.path.starts_with(&["kind", "view", "ratio"])
                    || p.path.starts_with(&["kind", "view", "center"])
                    || p.path == ["kind", "viewLocked"]
                    || p.path == ["kind", "annotationScale"];
                if p.path == ["kind", "annotationScale"] {
                    assert_eq!(read(&j, &p, &[]), Value::Null);
                }
                if p.path == ["kind", "viewLocked"] {
                    assert_eq!(read(&j, &p, &[]), Value::Bool(false));
                }
                assert!(optional || at(&j, p.path).is_some(), "{kind}: {:?}", p.path);
            }
        }
    }
}
