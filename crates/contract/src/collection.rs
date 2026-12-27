//! A folder of pages as a collection: how it is looked at, and where that is kept.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Artifact, Body, Fact, Key};

/// What a person set for one collection. It is the data of an artifact, so it has versions like any page.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Views {
    /// The kinds that a person set. Any other field has the kind that its values suggest.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, FieldKind>,
    /// The views, in their order.
    pub views: Vec<View>,
}

impl Views {
    /// Reads the views in a fact. `None` means that it holds something else.
    #[must_use]
    pub fn read(fact: &Fact) -> Option<Self> {
        match Artifact::read(fact)?.ok()?.body {
            Body::Json(data) => serde_json::from_value(data).ok(),
            _ => None,
        }
    }
}

/// One way to look at a collection.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    /// What a person calls it.
    pub name: String,
    /// How it is drawn.
    pub layout: Layout,
    /// The field that makes the groups, or the days of a calendar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// Which pages are in it. All of these must hold.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub only: Vec<Only>,
    /// The order. Without it the pages stand by their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
    /// The fields that are not shown.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hide: Vec<String>,
}

/// How a view is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// Rows and columns.
    Table,
    /// One column for each group.
    Board,
    /// Cards.
    Gallery,
    /// One line for each page.
    List,
    /// The days of a month.
    Calendar,
}

/// A condition on one field.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Only {
    /// The field.
    pub field: String,
    /// What must hold.
    pub test: Test,
    /// What it is compared with. `filled` and `empty` need nothing.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
}

/// What a condition asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Test {
    /// The same, or one of several.
    Is,
    /// Anything else, also nothing.
    IsNot,
    /// The words are somewhere in it.
    Has,
    /// Something stands there.
    Filled,
    /// Nothing stands there.
    Empty,
    /// More, or later.
    Over,
    /// Less, or earlier.
    Under,
}

/// The order of a view.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sort {
    /// The field, or nothing for the title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// Whether the largest comes first.
    #[serde(default)]
    pub down: bool,
}

/// What the values of a field are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    /// Any words.
    Words,
    /// Numbers.
    Number,
    /// Days, such as `2026-02-06`.
    Date,
    /// Yes or no.
    Check,
    /// One of a few.
    Choice,
    /// Several of a few.
    Many,
    /// A link to a page, such as `[[suppliers/Saltwater]]`.
    Page,
}

/// The last part of the key.
const VIEWS: &str = "collection.views";

/// The key of the views of a place, or of the whole space.
#[must_use]
pub fn views_of(place: Option<&Key>) -> Key {
    Key::known(place.map_or_else(|| VIEWS.to_owned(), |place| format!("{place}/{VIEWS}")))
}

/// The place whose views are kept at this key, or `None` for the whole space.
#[must_use]
pub fn place_of_views(key: &Key) -> Option<Key> {
    key.as_str().strip_suffix(VIEWS)?.strip_suffix('/').map(|place| Key::known(place.to_owned()))
}

/// Whether the views of a collection are kept at this key. They are no page and no file, so no list, no search and no
/// folder outside shows them.
#[must_use]
pub fn is_views(key: &Key) -> bool {
    key.as_str().rsplit('/').next() == Some(VIEWS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_are_no_page() {
        let key = |text: &str| Key::parse(text).unwrap();
        assert_eq!(views_of(Some(&key("teas/black"))), key("teas/black/collection.views"));
        assert_eq!(views_of(None), key("collection.views"));
        for place in [None, Some(key("teas"))] {
            let views = views_of(place.as_ref());
            assert!(is_views(&views));
            assert_eq!(place_of_views(&views), place);
        }
        for page in ["teas", "teas/collection.views/x", "teas/my-collection.views", "teas/collection"] {
            assert!(!is_views(&key(page)), "{page}");
        }
    }
}
