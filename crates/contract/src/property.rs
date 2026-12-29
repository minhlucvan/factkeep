//! A property of the pages in a collection. Its values stand in the pages, and here stands what they mean.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Number;

use crate::{Condition, FieldKind, Pointer};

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
    /// What it is for programs, whatever people call it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub means: Option<Means>,
    /// The type of the pages that it leads to. A page of another type at its end gets a hint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Pointer>,
    /// The unit of its numbers, such as `EUR`. The pages hold only the number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The least that its numbers should be.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<Number>,
    /// The most that its numbers should be.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<Number>,
    /// Whether no two pages should have the same value.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only_one: bool,
    /// Whether a page of this kind needs it. It counts only in a kind, and never keeps a page from being begun.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needed: bool,
    /// What it is worked out from, such as `{p-1} * {p-2} / 100`, with the ids of other properties in braces. Then nobody
    /// writes it. Only a kind has such a property.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formula: Option<String>,
    /// The pages that it is added up from. Then nobody writes it either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<FromPages>,
    /// Whether a person removed it. It stays, so that its id is not used again and a view can say its name.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub removed: bool,
}

/// The pages of a kind that lead to a page, and what one value is made of them.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FromPages {
    /// Their kind.
    pub kind: Pointer,
    /// The id of their property that leads to this page.
    pub through: String,
    /// How their values become one.
    pub how: AddUp,
    /// The id of their property that is added up. A count has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// Which of them count, by the ids of their properties. Without it, all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only: Option<Condition>,
}

/// What a property is for programs. Each is there at most once in a collection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Means {
    /// The day of it, or the first one.
    When,
    /// Its last day.
    Until,
    /// Who it is about.
    Who,
    /// How far it is.
    Status,
    /// How much it is.
    Amount,
    /// The page that it is a part of.
    PartOf,
}

impl Means {
    /// The word for it in the file.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::When => "when",
            Self::Until => "until",
            Self::Who => "who",
            Self::Status => "status",
            Self::Amount => "amount",
            Self::PartOf => "part_of",
        }
    }

    /// The kinds of value that can mean it.
    #[must_use]
    pub fn kinds(self) -> &'static [FieldKind] {
        match self {
            Self::When | Self::Until => &[FieldKind::Date, FieldKind::DateTime],
            Self::Who => &[FieldKind::Who],
            Self::Status => &[FieldKind::Status, FieldKind::Choice],
            Self::Amount => &[FieldKind::Number],
            Self::PartOf => &[FieldKind::Page],
        }
    }
}

/// How the values of many pages become one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AddUp {
    /// How many pages there are.
    Count,
    /// All together.
    Sum,
    /// The sum, divided by how many pages have a value.
    Average,
    /// The smallest number, or the first day.
    Smallest,
    /// The largest number, or the last day.
    Largest,
}

impl AddUp {
    /// The word for it in the file.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Count => "count",
            Self::Sum => "sum",
            Self::Average => "average",
            Self::Smallest => "smallest",
            Self::Largest => "largest",
        }
    }

    /// The one with this word. A view has the same words, and a `share` beside them, which is made of two of these.
    #[must_use]
    pub fn of_word(word: &str) -> Option<Self> {
        let all = [Self::Count, Self::Sum, Self::Average, Self::Smallest, Self::Largest];
        all.into_iter().find(|one| one.word() == word)
    }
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

    /// Whether its value is worked out, and nobody writes it.
    #[must_use]
    pub fn is_worked_out(&self) -> bool {
        self.formula.is_some() || self.from.is_some()
    }

    /// What people read.
    #[must_use]
    pub fn called(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.field)
    }

    /// Whether it means this, and its kind of value can. Without a kind that somebody set it cannot, because a new page
    /// could change what the values suggest.
    #[must_use]
    pub fn does_mean(&self, means: Means) -> bool {
        self.means == Some(means) && self.kind.is_some_and(|kind| means.kinds().contains(&kind))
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
