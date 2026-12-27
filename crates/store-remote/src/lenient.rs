//! Reads an answer and passes over the fields that this program does not know, so that a server may say more than it did
//! when this program was made.
//!
//! The types themselves stay strict, because in a request and in a store an unknown field is a mistake.

use serde::de::value::{MapDeserializer, SeqDeserializer};
use serde::de::{DeserializeOwned, Deserializer, EnumAccess, IntoDeserializer, VariantAccess, Visitor};
use serde::forward_to_deserialize_any;
use serde_json::{Error, Map, Value};

/// Reads JSON as this type. What it holds as plain JSON, such as the value of a fact, keeps every field.
pub(crate) fn read<A: DeserializeOwned>(text: &[u8]) -> Result<A, Error> {
    // Nearly every answer fits as it is, and then it is read only once.
    serde_json::from_slice(text).or_else(|_| A::deserialize(Lenient(serde_json::from_slice(text)?)))
}

struct Lenient(Value);

fn only(mut all: Map<String, Value>, known: &[&str]) -> Map<String, Value> {
    all.retain(|name, _| known.contains(&name.as_str()));
    all
}

fn map<'de, V: Visitor<'de>>(all: Map<String, Value>, visitor: V) -> Result<V::Value, Error> {
    visitor.visit_map(MapDeserializer::new(all.into_iter().map(|(name, value)| (name, Lenient(value)))))
}

fn list<'de, V: Visitor<'de>>(all: Vec<Value>, visitor: V) -> Result<V::Value, Error> {
    let mut all = SeqDeserializer::new(all.into_iter().map(Lenient));
    let read = visitor.visit_seq(&mut all)?;
    // Only fields have names, so one more in a list is a mistake.
    all.end().map(|()| read)
}

impl<'de> IntoDeserializer<'de, Error> for Lenient {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for Lenient {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self.0 {
            Value::Array(all) => list(all, visitor),
            Value::Object(all) => map(all, visitor),
            plain => plain.deserialize_any(visitor),
        }
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        known: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        match self.0 {
            Value::Object(all) => map(only(all, known), visitor),
            other => Self(other).deserialize_any(visitor),
        }
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if self.0.is_null() { visitor.visit_none() } else { visitor.visit_some(self) }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        match self.0 {
            Value::Object(all) if all.len() == 1 => match all.into_iter().next() {
                Some((variant, value)) => visitor.visit_enum(Variant(variant, value)),
                None => Value::Null.deserialize_enum(name, variants, visitor),
            },
            other => other.deserialize_enum(name, variants, visitor),
        }
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf unit unit_struct seq tuple
        tuple_struct map identifier ignored_any
    }
}

/// The name of a variant, and what it holds.
struct Variant(String, Value);

impl<'de> EnumAccess<'de> for Variant {
    type Error = Error;
    type Variant = Lenient;

    fn variant_seed<S: serde::de::DeserializeSeed<'de>>(self, seed: S) -> Result<(S::Value, Lenient), Error> {
        Ok((seed.deserialize(self.0.into_deserializer())?, Lenient(self.1)))
    }
}

impl<'de> VariantAccess<'de> for Lenient {
    type Error = Error;

    fn unit_variant(self) -> Result<(), Error> {
        serde::Deserialize::deserialize(self)
    }

    fn newtype_variant_seed<S: serde::de::DeserializeSeed<'de>>(self, seed: S) -> Result<S::Value, Error> {
        seed.deserialize(self)
    }

    fn tuple_variant<V: Visitor<'de>>(self, _: usize, visitor: V) -> Result<V::Value, Error> {
        self.deserialize_any(visitor)
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        known: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.deserialize_struct("", known, visitor)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use std::collections::BTreeMap;

    use serde::Deserialize;
    use serde_json::json;

    use super::*;

    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Inner {
        #[serde(alias = "before")]
        now: Option<u64>,
    }

    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields, rename_all = "snake_case")]
    enum Kind {
        Plain,
        Pair(u8, Inner),
        One(Inner),
        Named { inner: Inner },
    }

    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Whole {
        kinds: Vec<Kind>,
        by_name: BTreeMap<String, Inner>,
        value: Value,
        half: f64,
        none: Option<Inner>,
    }

    #[test]
    fn every_kind_of_type_is_read() {
        let inner = json!({"now": 1, "new": 1});
        let whole = json!({
            "kinds": ["plain", {"pair": [1, inner]}, {"one": {"before": 2, "new": 1}},
                      {"named": {"inner": inner, "new": 1}}],
            "by_name": {"x": inner}, "value": {"new": [1]}, "half": 0.5, "none": null, "new": null,
        });
        let one = |now| Inner { now: Some(now) };
        let expected = Whole {
            kinds: vec![Kind::Plain, Kind::Pair(1, one(1)), Kind::One(one(2)), Kind::Named { inner: one(1) }],
            by_name: BTreeMap::from([("x".into(), one(1))]),
            value: json!({"new": [1]}),
            half: 0.5,
            none: None,
        };
        assert_eq!(read::<Whole>(whole.to_string().as_bytes()).unwrap(), expected);
    }

    #[test]
    fn what_does_not_fit_is_still_wrong() {
        for wrong in [json!({"now": "1"}), json!([1, 2]), json!(3)] {
            assert!(read::<Inner>(wrong.to_string().as_bytes()).is_err(), "{wrong}");
        }
        assert!(read::<Whole>(br#"{"kinds": []}"#).unwrap_err().to_string().contains("by_name"));
        assert!(read::<Kind>(br#""other""#).unwrap_err().to_string().contains("other"));
    }
}
