//! Hızlı seç's test (docs/adr/9508): one property of an object against a value.
//!
//! A line type or a weight the object leaves to its layer is `byLayer`, as its colour is: it is not the layer's own
//! value, so an object drawn by its layer is found by that word. Numbers are equal within a billionth of the value, as
//! what is typed is a shown number's.

use kentos_commands::{Entity, PropertyTest, TestOperator, TestedProperty};
use kentos_domain::Document;
use kentos_geometry_core::entity::{Shape, entity_area, entity_length};

use crate::checks::{Stop, error};
use crate::codes;
use crate::geometry::shape;

/// How near two numbers are the same, as a share of the value asked.
const SAME: f64 = 1e-9;

fn fail(message: &str, field: &str) -> Stop {
    Stop::failed(error(
        codes::INVALID_INPUT,
        message.into(),
        Some(format!("region.query.test.{field}")),
    ))
}

fn number(value: &str) -> Option<f64> {
    value.trim().parse().ok().filter(|v: &f64| v.is_finite())
}

/// `byLayer`, which a weight takes beside its numbers.
fn by_layer(value: &str) -> bool {
    value.trim().eq_ignore_ascii_case("byLayer")
}

pub(super) fn check(test: &PropertyTest) -> Result<(), Stop> {
    let numeric = test.property.is_number();
    match test.operator {
        TestOperator::Greater | TestOperator::Less if !numeric => {
            return Err(fail(
                "Büyük ve küçük karşılaştırması yalnız sayılarda kullanılır.",
                "operator",
            ));
        }
        TestOperator::Contains
            if !matches!(test.property, TestedProperty::Text | TestedProperty::Block) =>
        {
            return Err(fail(
                "İçerir karşılaştırması yalnız yazıda ve blok adında kullanılır.",
                "operator",
            ));
        }
        _ => {}
    }
    let word = test.property == TestedProperty::LineWeight
        && by_layer(&test.value)
        && matches!(test.operator, TestOperator::Equal | TestOperator::NotEqual);
    if numeric && !word && number(&test.value).is_none() {
        return Err(fail(
            "Bu özelliğin değeri bir sayı olmalı; ondalık ayırıcı noktadır.",
            "value",
        ));
    }
    if !numeric && test.value.trim().is_empty() && test.property != TestedProperty::Text {
        return Err(fail("Karşılaştırılacak değer boş olamaz.", "value"));
    }
    Ok(())
}

/// An object's value of a property.
enum Value {
    Number(f64),
    Words(String),
}

fn value(doc: &Document, e: &Entity, of: TestedProperty) -> Option<Value> {
    use Value::{Number, Words};
    let base = e.base();
    let measured = |f: fn(&Shape) -> Option<f64>| f(&shape(e)).map(Number);
    match of {
        TestedProperty::Layer => Some(Words(base.layer_id.clone())),
        TestedProperty::Color => Some(Words(
            base.color.clone().unwrap_or_else(|| "byLayer".into()),
        )),
        TestedProperty::LineType => Some(Words(
            base.look
                .line_pattern
                .clone()
                .or_else(|| base.look.line_type.map(|t| t.name().to_owned()))
                .unwrap_or_else(|| "byLayer".into()),
        )),
        TestedProperty::LineTypeScale => Some(Number(base.look.line_type_scale.unwrap_or(1.0))),
        TestedProperty::LineWeight => Some(
            base.line_weight
                .map_or_else(|| Words("byLayer".into()), Number),
        ),
        TestedProperty::Length => measured(entity_length),
        TestedProperty::Area => measured(entity_area),
        TestedProperty::Radius => match e {
            Entity::Circle(c) => Some(Number(c.r)),
            Entity::Arc(a) => Some(Number(a.r)),
            _ => None,
        },
        TestedProperty::Text => match e {
            Entity::Text(t) => Some(Words(t.text.clone())),
            Entity::Dimension(d) => d.text.clone().map(Words),
            Entity::Leader(l) => l.text.clone().map(Words),
            _ => None,
        },
        TestedProperty::Height => match e {
            Entity::Text(t) => Some(Number(t.height)),
            Entity::Dimension(d) => Some(Number(d.height)),
            Entity::Leader(l) => Some(Number(l.height)),
            _ => None,
        },
        TestedProperty::Rotation => match e {
            Entity::Text(t) => Some(Number(t.rotation)),
            Entity::Insert(i) => Some(Number(i.rotation)),
            _ => None,
        },
        TestedProperty::Block => match e {
            Entity::Insert(i) => doc.block(i.block).map(|b| Words(b.name.clone())),
            _ => None,
        },
    }
}

/// An object's value of `of` as a test takes it: a weight as decimal text; none for a property it has not.
pub fn own_words(doc: &Document, e: &Entity, of: TestedProperty) -> Option<String> {
    Some(match value(doc, e, of)? {
        Value::Number(n) => n.to_string(),
        Value::Words(w) => w,
    })
}

pub(super) fn passes(doc: &Document, e: &Entity, test: &PropertyTest) -> bool {
    let Some(own) = value(doc, e, test.property) else {
        return false;
    };
    let asked = test.value.trim();
    match (own, number(asked)) {
        (Value::Number(own), Some(asked)) if test.property.is_number() => {
            let same = (own - asked).abs() <= SAME * asked.abs().max(1.0);
            match test.operator {
                TestOperator::Equal => same,
                TestOperator::NotEqual => !same,
                TestOperator::Greater => own > asked && !same,
                TestOperator::Less => own < asked && !same,
                TestOperator::Contains => false,
            }
        }
        // A weight against the word: a weight of its own is not the layer's; the word is no number.
        (Value::Number(_), _) => test.operator == TestOperator::NotEqual,
        (Value::Words(own), _) => {
            // A layer's id is exact; the other words are one whatever the letters' case.
            let same = if test.property == TestedProperty::Layer {
                own == asked
            } else {
                fold(&own) == fold(asked)
            };
            match test.operator {
                TestOperator::Equal => same,
                TestOperator::NotEqual => !same,
                TestOperator::Contains => fold(&own).contains(&fold(asked)),
                TestOperator::Greater | TestOperator::Less => false,
            }
        }
    }
}

/// Turkish small letters.
fn fold(text: &str) -> String {
    text.chars()
        .flat_map(|c| match c {
            'I' => vec!['ı'],
            'İ' => vec!['i'],
            c => c.to_lowercase().collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use kentos_commands::{CallOp, DocumentSnapshotV1};
    use kentos_domain::Document;
    use serde_json::{Value, json};

    use crate::{ExecutionContext, registry};

    /// A 3 × 4 rectangle (perimeter 14, area 12), a circle of radius 2, a line of 5 with its own dashes and weight,
    /// two texts of 0.2 and 0.3 m.
    fn drawing() -> (Document, Vec<String>) {
        let mut doc = Document::from_snapshot(
            DocumentSnapshotV1::from_json(include_str!(
                "../../../../../../fixtures/interaction/v1/objects.kcad"
            ))
            .unwrap(),
        )
        .unwrap();
        let base = |kind: &str, more: Value| {
            let mut e = json!({"kind": kind, "id": 0, "layerId": "cizim", "attrs": {}});
            e.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            e
        };
        let text = |words: &str, height: f64| {
            base(
                "text",
                json!({"p": {"x": 0, "y": 0}, "text": words, "height": height, "rotation": 90}),
            )
        };
        let mut uids = Vec::new();
        for e in [
            base(
                "polygon",
                json!({"pts": [{"x":0,"y":0},{"x":3,"y":0},{"x":3,"y":4},{"x":0,"y":4}]}),
            ),
            base("circle", json!({"c": {"x": 9, "y": 9}, "r": 2.0})),
            base(
                "line",
                json!({"a": {"x":0,"y":0}, "b": {"x":3,"y":4}, "lineType": "dashed", "lineWeight": 0.35, "color": "#E5484D"}),
            ),
            text("SALON 1", 0.2),
            text("Mutfak", 0.3),
        ] {
            let slot = doc.add(serde_json::from_value(e).unwrap()).unwrap();
            uids.push(doc.uid(slot).unwrap().to_string());
        }
        (doc, uids)
    }

    fn ask(doc: &mut Document, uids: &[String], test: &Value) -> Value {
        registry::run(
            &mut ExecutionContext::new(doc),
            "cad.entities.select",
            CallOp::Execute,
            json!({"region": {"kind": "properties", "source": {"kind": "objects", "uids": uids}, "query": {"test": test}}}),
        )
        .unwrap()
    }

    #[test]
    fn a_property_is_tested_against_a_value_and_nothing_is_written() {
        let (mut doc, uids) = drawing();
        let before = doc.to_snapshot_v2();
        for (property, operator, value, wanted) in [
            ("length", "equal", "5", vec![2]),
            ("length", "greater", "5", vec![0, 1]),
            ("area", "equal", "12", vec![0]),
            ("area", "less", "12.6", vec![0, 1]),
            ("radius", "equal", "2", vec![1]),
            ("height", "greater", "0.2", vec![4]),
            ("rotation", "equal", "90", vec![3, 4]),
            ("text", "contains", "salon", vec![3]),
            ("text", "notEqual", "MUTFAK", vec![3]),
            ("color", "equal", "#e5484d", vec![2]),
            ("color", "equal", "byLayer", vec![0, 1, 3, 4]),
            ("lineType", "equal", "dashed", vec![2]),
            ("lineType", "notEqual", "byLayer", vec![2]),
            ("lineWeight", "equal", "0.35", vec![2]),
            ("lineWeight", "notEqual", "byLayer", vec![2]),
            ("lineTypeScale", "equal", "1", vec![0, 1, 2, 3, 4]),
            ("layer", "equal", "cizim", vec![0, 1, 2, 3, 4]),
            ("layer", "notEqual", "cizim", vec![]),
            ("block", "equal", "Kapı", vec![]),
        ] {
            let test = json!({"property": property, "operator": operator, "value": value});
            let answer = ask(&mut doc, &uids, &test);
            let wanted: Vec<&String> = wanted.into_iter().map(|i: usize| &uids[i]).collect();
            assert_eq!(answer["output"]["uids"], json!(wanted), "{test}: {answer}");
        }
        assert_eq!(doc.to_snapshot_v2(), before);
    }

    #[test]
    fn a_test_that_cannot_be_made_is_refused_where_it_is_wrong() {
        let (mut doc, uids) = drawing();
        for (property, operator, value, field) in [
            ("layer", "greater", "cizim", "operator"),
            ("length", "contains", "5", "operator"),
            ("length", "equal", "beş", "value"),
            ("length", "equal", "inf", "value"),
            ("lineWeight", "greater", "byLayer", "value"),
            ("block", "equal", " ", "value"),
        ] {
            let test = json!({"property": property, "operator": operator, "value": value});
            let answer = ask(&mut doc, &uids, &test);
            assert_eq!(answer["error"]["code"], "invalid_input", "{test}");
            assert_eq!(
                answer["error"]["path"],
                format!("region.query.test.{field}"),
                "{test}"
            );
        }
    }
}
