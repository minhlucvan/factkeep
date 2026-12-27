//! A property of the pages in a collection. Its values stand in the pages, and here stands what they mean.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::FieldKind;

/// What people call one field of many pages, and which words in the pages mean it.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "CollectionProperty")]
pub struct Property {
    /// Never changes, and is never used again in this collection.
    pub id: String,
    /// What people read. Without it they read `field`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The word in the front matter. New values are written under it.
    pub field: String,
    /// Older words. A page that has one of them has the property.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub was: Vec<String>,
    /// What its values are, if a person said so. Else the values suggest it.
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<FieldKind>,
    /// What there is to choose from, in the order that people see.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Choice>,
    /// What the pages at the other end call the pages that link to them, such as "Varieties".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_side: Option<String>,
    /// Whether a person removed it. It stays, so that its id is not used again and a view can say its name.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub removed: bool,
}

/// One value to choose.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    /// Never changes, and is never used again in this property.
    pub id: String,
    /// The word that people read, and that new values have.
    pub word: String,
    /// Older words. A page with one of them has this choice.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub was: Vec<String>,
    /// Whether a person removed it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub removed: bool,
}

impl Property {
    /// Stands before the word of a field that nobody described yet, where else an id would stand.
    const BY_WORD: &str = "field:";

    /// The property of a field that nobody described yet.
    #[must_use]
    pub fn by_word(field: &str) -> Self {
        Self { id: format!("{}{field}", Self::BY_WORD), field: field.into(), ..Self::default() }
    }

    /// The word of the field, if this is no id but names a field that nobody described.
    #[must_use]
    pub fn word_in(id: &str) -> Option<&str> {
        id.strip_prefix(Self::BY_WORD)
    }

    /// What people read.
    #[must_use]
    pub fn called(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.field)
    }

    /// Whether this word in a page means this property.
    #[must_use]
    pub fn has(&self, word: &str) -> bool {
        self.field == word || self.was.iter().any(|was| was == word)
    }

    /// The choice that this value of a page is. A removed one counts only if no other has the word.
    #[must_use]
    pub fn choice(&self, value: &str) -> Option<&Choice> {
        let has = |choice: &&Choice| choice.word == value || choice.was.iter().any(|was| was == value);
        let mut all = self.choices.iter().filter(has);
        all.clone().find(|choice| !choice.removed).or_else(|| all.next())
    }
}
