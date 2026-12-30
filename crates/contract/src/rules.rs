//! The rule of a place: what facts there look like, and what a page needs before a yes.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Artifact, Body, Fact, InvalidShape, Key, is_type};

/// What holds for a place, or for all pages of a type. It is the data of an artifact, so it has versions like any page,
/// and it counts only in a version that a person approved.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "PlaceRules")]
pub struct Rules {
    /// Always [`Rules::FORMAT`]. A program refuses one that it does not know.
    pub format: u64,
    /// The shape of the values at and below this place that are no page, in the words of JSON Schema that we know. A type
    /// has none, because a page can say itself which type it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facts: Option<Value>,
    /// The properties that must be filled before a person can approve a page here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub before_yes: Vec<Needed>,
}

/// A property that a page needs before a yes.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "NeededProperty")]
pub struct Needed {
    /// The id of the property, as the collection of this place describes it.
    pub property: String,
    /// Whether it is enough that someone left it empty on purpose.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub may_be_empty: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Self { format: Self::FORMAT, facts: None, before_yes: Vec::new() }
    }
}

impl Rules {
    /// The format that this program writes.
    pub const FORMAT: u64 = 1;

    /// Reads the rule in a fact. `None` means that the fact holds no data of this kind.
    ///
    /// # Errors
    ///
    /// If a newer program wrote it, or it has another shape.
    #[must_use]
    pub fn read(fact: &Fact) -> Option<Result<Self, InvalidShape>> {
        let Body::Json(data) = Artifact::read(fact)?.ok()?.body else { return None };
        Some(Self::from_data(data).map_err(|problem| InvalidShape { mark: RULES, problem }))
    }

    fn from_data(data: Value) -> Result<Self, String> {
        match data.get("format") {
            Some(format) if *format == Self::FORMAT => {
                serde_json::from_value(data).map_err(|error| error.to_string())
            }
            Some(format) => Err(format!(
                "it has the format {format}, and this program knows only {}: update Factkeep",
                Self::FORMAT
            )),
            None => Err(format!("it does not say its format: add `\"format\": {}`", Self::FORMAT)),
        }
    }

    /// Why this cannot be the rule at `place`, or nothing. `None` is the whole space. Whether the shape for facts can be
    /// used is asked where shapes are known.
    #[must_use]
    pub fn problem(&self, place: Option<&Key>) -> Option<String> {
        if self.facts.is_some() && place.is_some_and(is_type) {
            return Some(
                "a type cannot have `facts`, because a page says itself which type it is: put the shape into the \
                 rule of a folder"
                    .into(),
            );
        }
        let mut seen = BTreeSet::new();
        let twice = self.before_yes.iter().find(|one| !seen.insert(&one.property))?;
        Some(format!("`before_yes` names the property `{}` twice: take one of them out", twice.property))
    }
}

/// The last part of the key.
const RULES: &str = "collection.rules";

/// The key of the rule of a place, or of the whole space.
#[must_use]
pub fn rules_of(place: Option<&Key>) -> Key {
    Key::known(place.map_or_else(|| RULES.to_owned(), |place| format!("{place}/{RULES}")))
}

/// The place whose rule is kept at this key, or `None` for the whole space.
#[must_use]
pub fn place_of_rules(key: &Key) -> Option<Key> {
    key.as_str().strip_suffix(RULES)?.strip_suffix('/').map(|place| Key::known(place.to_owned()))
}

/// Whether the rule of a place is kept at this key. It is no page.
#[must_use]
pub fn is_rules(key: &Key) -> bool {
    key.as_str().rsplit('/').next() == Some(RULES)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{Kind, Status};

    fn key(text: &str) -> Key {
        Key::parse(text).unwrap()
    }

    fn read(data: Value) -> Result<Rules, InvalidShape> {
        let artifact = Artifact {
            title: "The rule".into(),
            body: Body::Json(data),
            cites: Vec::new(),
            from_file: None,
            trashed: false,
            asks: None,
        };
        Rules::read(&Fact::new(artifact.to_value(), Kind::Asserted, Status::Proposed)).unwrap()
    }

    #[test]
    fn a_rule_is_no_page() {
        for place in [None, Some(key("prices")), Some(key("types/product"))] {
            let rules = rules_of(place.as_ref());
            assert!(is_rules(&rules));
            assert_eq!(place_of_rules(&rules), place);
        }
        for page in
            ["prices", "prices/collection.rules/x", "prices/my-collection.rules", "prices/collection.views"]
        {
            assert!(!is_rules(&key(page)), "{page}");
        }
        assert_eq!(rules_of(None), key("collection.rules"));
    }

    #[test]
    fn a_rule_is_read_and_a_wrong_one_says_why() {
        let rules =
            read(json!({"format": 1, "facts": {"type": "object"}, "before_yes": [{"property": "p-1"}]}))
                .unwrap();
        assert_eq!(rules.problem(Some(&key("prices"))), None);
        assert_eq!(rules.before_yes, [Needed { property: "p-1".into(), may_be_empty: false }]);
        for (data, says) in [
            (json!({"format": 2}), "update Factkeep"),
            (json!({"before_yes": []}), "format"),
            (json!({"format": 1, "walls": true}), "walls"),
        ] {
            let why = read(data).unwrap_err().to_string();
            assert!(why.contains(says) && why.contains("collection.rules"), "{why}");
        }
    }

    #[test]
    fn a_type_is_no_wall_and_nothing_is_asked_twice() {
        let wall = Rules { facts: Some(json!({"type": "object"})), ..Rules::default() };
        assert!(wall.problem(Some(&key("types/product"))).unwrap().contains("`facts`"));
        for place in [None, Some(key("prices")), Some(key("shop/types/product"))] {
            assert_eq!(wall.problem(place.as_ref()), None);
        }
        let needed = Needed { property: "p-1".into(), may_be_empty: false };
        let twice = Rules { before_yes: vec![needed.clone(), needed], ..Rules::default() };
        assert!(twice.problem(Some(&key("types/product"))).unwrap().contains("`p-1` twice"));
    }
}
