//! A step's input read as its command's type with the numbers the step's `nonFinite` names put in.
//!
//! JSON carries no NaN or ±∞, so a case names the places (`{ "pts[1].y": "NaN" }`) and the runner reads the input
//! with those numbers there. A place is the input's own: the path of a number in the step's JSON (`a.b[2].c`), which
//! is the path the command's errors name. Nothing is written per command: the input's type reads itself from the
//! JSON, and where it asks for the value at a named place it is given the non-finite number. A place the JSON leaves
//! out (a field with a default) is read as if it were there.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use serde::de::value::{BorrowedStrDeserializer, StringDeserializer};
use serde::de::{
    self, DeserializeOwned, DeserializeSeed, Deserializer, EnumAccess, MapAccess, SeqAccess,
    VariantAccess, Visitor,
};
use serde_json::Value;

type Error = serde_json::Error;

static NULL: Value = Value::Null;

/// A step's `nonFinite` table: the number of each place, and the places the reader came to.
#[derive(Default)]
pub(super) struct Places {
    numbers: BTreeMap<String, f64>,
    met: RefCell<BTreeSet<String>>,
}

impl Places {
    /// The step's table; none for a step without one.
    pub(super) fn of(step: &Value, at: &str) -> Result<Option<Places>, String> {
        let Some(table) = step.get("nonFinite") else {
            return Ok(None);
        };
        let table = table
            .as_object()
            .ok_or_else(|| format!("{at}: nonFinite bir nesne olmalı"))?;
        let mut numbers = BTreeMap::new();
        for (path, value) in table {
            let number = match value.as_str() {
                Some("NaN") => f64::NAN,
                Some("Infinity") => f64::INFINITY,
                Some("-Infinity") => f64::NEG_INFINITY,
                _ => {
                    return Err(format!(
                        "{at}: {path}: NaN, Infinity ya da -Infinity olmalı"
                    ));
                }
            };
            numbers.insert(path.clone(), number);
        }
        Ok(Some(Places {
            numbers,
            met: RefCell::default(),
        }))
    }
}

/// `input` read as `T` with the places' numbers in it. A place the input's type never asks for is an error: the
/// case names a number the command does not take.
pub(super) fn read<T: DeserializeOwned>(
    input: &Value,
    places: &Places,
    at: &str,
) -> Result<T, String> {
    let typed = T::deserialize(At {
        value: input,
        path: String::new(),
        places,
    })
    .map_err(|e| format!("{at}: girdi okunamadı: {e}"))?;
    let met = places.met.borrow();
    match places.numbers.keys().find(|path| !met.contains(*path)) {
        Some(path) => Err(format!("{at}: girdide böyle bir yer yok: {path}")),
        None => Ok(typed),
    }
}

/// A JSON value with its place in the input.
struct At<'a> {
    value: &'a Value,
    path: String,
    places: &'a Places,
}

impl<'a> At<'a> {
    /// The non-finite number named for this place.
    fn named(&self) -> Option<f64> {
        let number = *self.places.numbers.get(&self.path)?;
        self.places.met.borrow_mut().insert(self.path.clone());
        Some(number)
    }

    /// The place of the field `key` of this object.
    fn field(&self, key: &str) -> String {
        if self.path.is_empty() {
            key.to_owned()
        } else {
            format!("{}.{key}", self.path)
        }
    }

    /// The fields the table names in this object and the JSON leaves out.
    fn left_out(&self, map: &serde_json::Map<String, Value>) -> Vec<String> {
        let prefix = self.field("");
        self.places
            .numbers
            .keys()
            .filter_map(|path| path.strip_prefix(prefix.as_str()))
            .filter(|key| !key.is_empty() && !key.contains(['.', '[']) && !map.contains_key(*key))
            .map(str::to_owned)
            .collect()
    }
}

impl<'de> Deserializer<'de> for At<'de> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if let Some(number) = self.named() {
            return visitor.visit_f64(number);
        }
        match self.value {
            Value::Null => visitor.visit_unit(),
            Value::Bool(b) => visitor.visit_bool(*b),
            Value::Number(n) => match (n.as_u64(), n.as_i64(), n.as_f64()) {
                (Some(u), _, _) => visitor.visit_u64(u),
                (_, Some(i), _) => visitor.visit_i64(i),
                (_, _, Some(f)) => visitor.visit_f64(f),
                _ => Err(de::Error::custom(format!("{n}: okunamayan sayı"))),
            },
            Value::String(s) => visitor.visit_borrowed_str(s),
            Value::Array(items) => {
                let mut seq = Items {
                    items: items.iter(),
                    index: 0,
                    path: self.path,
                    places: self.places,
                };
                let read = visitor.visit_seq(&mut seq)?;
                match seq.items.len() {
                    0 => Ok(read),
                    _ => Err(de::Error::invalid_length(items.len(), &"fewer elements")),
                }
            }
            Value::Object(map) => {
                let mut fields = Fields {
                    left_out: self.left_out(map).into_iter(),
                    entries: map.iter(),
                    next: None,
                    at: self,
                };
                let read = visitor.visit_map(&mut fields)?;
                match fields.entries.len() {
                    0 => Ok(read),
                    _ => Err(de::Error::invalid_length(map.len(), &"fewer fields")),
                }
            }
        }
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let named = self.places.numbers.contains_key(&self.path);
        match self.value {
            Value::Null if !named => visitor.visit_none(),
            _ => visitor.visit_some(self),
        }
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        match self.value {
            Value::String(variant) => visitor.visit_enum(BorrowedStrDeserializer::new(variant)),
            Value::Object(map) if map.len() == 1 => {
                let (variant, value) = map.iter().next().expect("one entry");
                visitor.visit_enum(Variant {
                    variant,
                    content: At {
                        value,
                        path: self.field(variant),
                        places: self.places,
                    },
                })
            }
            _ => Err(de::Error::custom(
                "bir metin ya da tek alanlı nesne beklenir",
            )),
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf unit unit_struct seq
        tuple tuple_struct map struct identifier ignored_any
    }
}

/// A list's items, each at `path[i]`.
struct Items<'a> {
    items: std::slice::Iter<'a, Value>,
    index: usize,
    path: String,
    places: &'a Places,
}

impl<'de> SeqAccess<'de> for &mut Items<'de> {
    type Error = Error;

    fn next_element_seed<S: DeserializeSeed<'de>>(
        &mut self,
        seed: S,
    ) -> Result<Option<S::Value>, Error> {
        let Some(value) = self.items.next() else {
            return Ok(None);
        };
        let path = format!("{}[{}]", self.path, self.index);
        self.index += 1;
        seed.deserialize(At {
            value,
            path,
            places: self.places,
        })
        .map(Some)
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.items.len())
    }
}

/// An object's fields, each at `path.key`: the JSON's own, then the ones the table names and the JSON leaves out.
struct Fields<'a> {
    entries: serde_json::map::Iter<'a>,
    left_out: std::vec::IntoIter<String>,
    next: Option<At<'a>>,
    at: At<'a>,
}

impl<'de> MapAccess<'de> for &mut Fields<'de> {
    type Error = Error;

    fn next_key_seed<S: DeserializeSeed<'de>>(
        &mut self,
        seed: S,
    ) -> Result<Option<S::Value>, Error> {
        if let Some((key, value)) = self.entries.next() {
            self.next = Some(At {
                value,
                path: self.at.field(key),
                places: self.at.places,
            });
            return seed.deserialize(Key(key)).map(Some);
        }
        let Some(key) = self.left_out.next() else {
            return Ok(None);
        };
        self.next = Some(At {
            value: &NULL,
            path: self.at.field(&key),
            places: self.at.places,
        });
        seed.deserialize(StringDeserializer::new(key)).map(Some)
    }

    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, Error> {
        match self.next.take() {
            Some(value) => seed.deserialize(value),
            None => Err(de::Error::custom("alanın değeri adından önce istendi")),
        }
    }
}

/// An object's key: a text, or the number or the truth value a map keyed by one reads from its text.
struct Key<'a>(&'a str);

macro_rules! parsed_key {
    ($($method:ident => $visit:ident,)*) => {
        $(
            fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
                match self.0.parse() {
                    Ok(value) => visitor.$visit(value),
                    Err(_) => visitor.visit_borrowed_str(self.0),
                }
            }
        )*
    };
}

impl<'de> Deserializer<'de> for Key<'de> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_borrowed_str(self.0)
    }

    parsed_key! {
        deserialize_bool => visit_bool,
        deserialize_i8 => visit_i8,
        deserialize_i16 => visit_i16,
        deserialize_i32 => visit_i32,
        deserialize_i64 => visit_i64,
        deserialize_i128 => visit_i128,
        deserialize_u8 => visit_u8,
        deserialize_u16 => visit_u16,
        deserialize_u32 => visit_u32,
        deserialize_u64 => visit_u64,
        deserialize_u128 => visit_u128,
        deserialize_f32 => visit_f32,
        deserialize_f64 => visit_f64,
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_some(self)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_enum(BorrowedStrDeserializer::new(self.0))
    }

    serde::forward_to_deserialize_any! {
        char str string bytes byte_buf unit unit_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}

/// A variant written as an object of one field: its name and what it holds.
struct Variant<'a> {
    variant: &'a str,
    content: At<'a>,
}

impl<'de> EnumAccess<'de> for Variant<'de> {
    type Error = Error;
    type Variant = At<'de>;

    fn variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<(S::Value, At<'de>), Error> {
        let name = seed.deserialize(BorrowedStrDeserializer::<Error>::new(self.variant))?;
        Ok((name, self.content))
    }
}

impl<'de> VariantAccess<'de> for At<'de> {
    type Error = Error;

    fn unit_variant(self) -> Result<(), Error> {
        match self.value {
            Value::Null => Ok(()),
            _ => Err(de::Error::custom("değeri olmayan bir seçenek beklenir")),
        }
    }

    fn newtype_variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<S::Value, Error> {
        seed.deserialize(self)
    }

    fn tuple_variant<V: Visitor<'de>>(self, _len: usize, visitor: V) -> Result<V::Value, Error> {
        self.deserialize_any(visitor)
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.deserialize_any(visitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use serde_json::json;
    use std::collections::BTreeMap;

    #[derive(Debug, Deserialize, Serialize, PartialEq)]
    #[serde(rename_all = "camelCase")]
    struct Point {
        x: f64,
        y: f64,
    }

    #[derive(Debug, Deserialize, Serialize, PartialEq)]
    #[serde(tag = "kind", rename_all = "camelCase")]
    enum Layout {
        Grid { dx: f64, dy: f64 },
        Polar { center: Point, fill: f64 },
    }

    #[derive(Debug, Deserialize, Serialize, PartialEq)]
    #[serde(rename_all = "camelCase")]
    enum Shape {
        Unit,
        Circle(f64),
        Box { w: f64, h: f64 },
        Pair(f64, f64),
    }

    #[derive(Debug, Deserialize, Serialize, PartialEq)]
    #[serde(untagged)]
    enum Loose {
        Number(f64),
        Text(String),
    }

    #[derive(Debug, Deserialize, Serialize, PartialEq)]
    #[serde(rename_all = "camelCase")]
    struct Inner {
        scale: f64,
        note: Option<String>,
    }

    #[derive(Debug, Deserialize, Serialize, PartialEq)]
    #[serde(rename_all = "camelCase")]
    struct Input {
        pts: Vec<Point>,
        max_gap: Option<f64>,
        #[serde(default)]
        rotation: f64,
        layout: Layout,
        shapes: Vec<Shape>,
        loose: Loose,
        by_number: BTreeMap<u32, f64>,
        pair: [f64; 2],
        count: u32,
        #[serde(flatten)]
        inner: Inner,
        free: Value,
    }

    fn input() -> Value {
        json!({
            "pts": [{ "x": 1, "y": 2.5 }, { "x": -3, "y": 4 }],
            "maxGap": 0.5,
            "layout": { "kind": "polar", "center": { "x": 1, "y": 2 }, "fill": 360 },
            "shapes": ["unit", { "circle": 2 }, { "box": { "w": 1, "h": 2 } }, { "pair": [3, 4] }],
            "loose": 7,
            "byNumber": { "3": 1.5, "12": 2 },
            "pair": [5, 6],
            "count": 4,
            "scale": 2,
            "note": null,
            "free": { "a": [1, "b", null], "c": 1.5 }
        })
    }

    fn places(table: Value) -> Places {
        Places::of(&json!({ "nonFinite": table }), "t")
            .expect("a table")
            .expect("some places")
    }

    #[test]
    fn without_a_place_the_reader_reads_what_serde_json_reads() {
        let plain: Input = serde_json::from_value(input()).expect("serde_json reads it");
        let read: Input = read(&input(), &Places::default(), "t").expect("the reader reads it");
        assert_eq!(read, plain);
        assert_eq!(read.rotation, 0.0);
        assert_eq!(read.by_number[&12], 2.0);
    }

    #[test]
    fn a_named_place_holds_its_number() {
        let table = json!({
            "pts[1].y": "NaN",
            "maxGap": "Infinity",
            "rotation": "-Infinity",
            "layout.center.x": "NaN",
            "shapes[1].circle": "NaN",
            "shapes[2].box.h": "Infinity",
            "shapes[3].pair[0]": "NaN",
            "loose": "NaN",
            "byNumber.12": "NaN",
            "pair[1]": "NaN",
            "scale": "NaN"
        });
        let read: Input = read(&input(), &places(table), "t").expect("the reader reads it");
        assert!(read.pts[1].y.is_nan() && read.pts[1].x == -3.0 && read.pts[0].y == 2.5);
        assert_eq!(read.max_gap, Some(f64::INFINITY));
        assert_eq!(read.rotation, f64::NEG_INFINITY);
        assert!(
            matches!(&read.layout, Layout::Polar { center, fill } if center.x.is_nan() && center.y == 2.0 && *fill == 360.0)
        );
        assert!(matches!(read.shapes[1], Shape::Circle(r) if r.is_nan()));
        assert!(matches!(read.shapes[2], Shape::Box { w, h } if w == 1.0 && h == f64::INFINITY));
        assert!(matches!(read.shapes[3], Shape::Pair(a, b) if a.is_nan() && b == 4.0));
        assert!(matches!(read.loose, Loose::Number(n) if n.is_nan()));
        assert!(read.by_number[&12].is_nan() && read.by_number[&3] == 1.5);
        assert!(read.pair[1].is_nan() && read.pair[0] == 5.0);
        assert!(read.inner.scale.is_nan());
    }

    #[test]
    fn a_place_the_input_does_not_have_is_refused() {
        for (table, what) in [
            (
                json!({ "pts[5].y": "NaN" }),
                "girdide böyle bir yer yok: pts[5].y",
            ),
            (
                json!({ "nowhere.x": "NaN" }),
                "girdide böyle bir yer yok: nowhere.x",
            ),
            // A whole number cannot be NaN, a point is not a number.
            (json!({ "count": "NaN" }), "girdi okunamadı"),
            (json!({ "pts[0]": "NaN" }), "girdi okunamadı"),
        ] {
            let refused = read::<Input>(&input(), &places(table), "t").expect_err("refused");
            assert!(refused.contains(what), "{refused}");
        }
        assert!(Places::of(&json!({ "nonFinite": { "x": "1" } }), "t").is_err());
        assert!(Places::of(&json!({ "nonFinite": [] }), "t").is_err());
        assert!(Places::of(&json!({}), "t").expect("no table").is_none());
    }
}
