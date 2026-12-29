//! What stands behind `?`, read as a type like the content of an action, so that a wrong name is refused there too.

use serde::de::value::{Error, MapDeserializer, StringDeserializer};
use serde::de::{DeserializeOwned, Error as _, IntoDeserializer, Visitor};
use serde::{Deserializer, forward_to_deserialize_any};

use crate::api::unknown::misread;
use crate::refused::Refused;

pub(crate) fn asked<T: DeserializeOwned>(query: &str) -> Result<T, Refused> {
    let wrong = |error: Error| misread("the address is not right", &error.to_string());
    let pairs = query.split('&').filter(|pair| !pair.is_empty()).map(|pair| {
        let (name, word) = pair.split_once('=').unwrap_or((pair, ""));
        Ok((plain(name)?, Word(plain(word)?)))
    });
    let pairs = pairs.collect::<Result<Vec<_>, Error>>().map_err(wrong)?;
    T::deserialize(MapDeserializer::new(pairs.into_iter())).map_err(wrong)
}

/// Takes the signs of an address out of a word.
fn plain(word: &str) -> Result<String, Error> {
    let mut bytes = Vec::with_capacity(word.len());
    let mut rest = word.bytes();
    while let Some(byte) = rest.next() {
        bytes.push(match byte {
            b'+' => b' ',
            b'%' => {
                let mut digit = || char::from(rest.next()?).to_digit(16);
                let sign =
                    digit().zip(digit()).and_then(|(first, second)| u8::try_from(first * 16 + second).ok());
                sign.ok_or_else(|| Error::custom(format!("`{word}` has a `%` without two digits of hex")))?
            }
            other => other,
        });
    }
    String::from_utf8(bytes).map_err(|_| Error::custom(format!("`{word}` is no text")))
}

/// One word, which its type reads as text, a number, a yes or a choice.
struct Word(String);

impl IntoDeserializer<'_, Error> for Word {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

macro_rules! parsed {
    ($($read:ident $visit:ident)*) => {$(
        fn $read<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
            match self.0.parse() {
                Ok(value) => visitor.$visit(value),
                Err(_) => Err(Error::custom(format!("`{}` is not {}", self.0, Wanted(&visitor)))),
            }
        }
    )*};
}

/// What a type wants, in its own words.
struct Wanted<'a, V>(&'a V);

impl<'de, V: Visitor<'de>> std::fmt::Display for Wanted<'_, V> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.expecting(out)
    }
}

impl<'de> Deserializer<'de> for Word {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_string(self.0)
    }

    parsed! {
        deserialize_bool visit_bool
        deserialize_i32 visit_i32
        deserialize_u32 visit_u32
        deserialize_u64 visit_u64
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_some(self)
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
        choices: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        let word: StringDeserializer<Error> = self.0.into_deserializer();
        word.deserialize_enum(name, choices, visitor)
    }

    forward_to_deserialize_any! {
        i8 i16 i64 u8 u16 f32 f64 char str string bytes byte_buf unit unit_struct seq tuple tuple_struct map struct
        identifier ignored_any
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use factkeep_team::shapes::DayAsk;

    use super::asked;

    /// Scenario: decide-today: The morning far from UTC
    #[test]
    fn a_clock_ahead_or_behind_is_read() {
        let offset = |query: &str| asked::<DayAsk>(query).map(|ask| ask.offset);
        assert_eq!(offset("day=2026-12-28&offset=420").ok(), Some(Some(420)));
        assert_eq!(offset("day=2026-12-28&offset=-300").ok(), Some(Some(-300)));
        assert_eq!(offset("day=2026-12-28").ok(), Some(None));
        assert!(offset("day=2026-12-28&offset=soon").is_err());
    }
}
