//! What is changed about a collection.

use factkeep_contract::{
    Author, Collection, FactId, FieldKind, Font, Frame, FromPages, Key, Record, SavedView, Timestamp, Version,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Number;

/// Changes what the properties and views of a collection are, and no page. Needs `work`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeCollection {
    /// The place whose pages it shows. Without it, the whole space.
    #[serde(rename = "in", default, skip_serializing_if = "Option::is_none")]
    pub place: Option<Key>,
    /// The version of the collection that was read. Without it, there was none yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saw: Option<Version>,
    /// Writes nothing, and only says what would come of it.
    #[serde(rename = "try", default, skip_serializing_if = "std::ops::Not::not")]
    pub is_try: bool,
    /// The change.
    pub what: CollectionChange,
}

/// One change. A property is named by its id, or by `field:` and its word as long as nobody described it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CollectionChange {
    /// Puts one page right after another one in the lists, or first. Both stand directly below the place. The other pages
    /// come in the order that people gave them, and then by name. It says which page it means, so it needs no `saw`.
    Put {
        /// The page to put somewhere else.
        page: FactId,
        /// The page before it. Without it, it comes first.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<FactId>,
    },
    /// How the page at this place is shown, one of its settings at a time. So it needs no `saw`. Only a person does this.
    Page(FrameChange),
    /// What people read.
    Rename {
        /// The property.
        property: String,
        /// Its new name. If it is empty, people read the word in the pages.
        name: String,
    },
    /// The word that new values are written under. The one of before still counts.
    Word {
        /// The property.
        property: String,
        /// The new word.
        field: String,
    },
    /// What the values are.
    Type {
        /// The property.
        property: String,
        /// Without it, the values suggest it.
        #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
        kind: Option<FieldKind>,
    },
    /// The word of a choice. The one of before still counts.
    Choice {
        /// The property.
        property: String,
        /// The choice, by its id or by its word of now.
        choice: String,
        /// The new word.
        word: String,
    },
    /// One more choice.
    AddChoice {
        /// The property.
        property: String,
        /// Its word.
        word: String,
    },
    /// Offers a choice no longer. The pages keep it.
    RemoveChoice {
        /// The property.
        property: String,
        /// The choice, by its id or by its word of now.
        choice: String,
    },
    /// Takes a property out of the collection. The pages keep their values.
    Remove {
        /// The property.
        property: String,
    },
    /// Brings back a property that was taken out. It means what it meant before.
    BringBack {
        /// Its id.
        property: String,
    },
    /// One more property, also if no page has it yet.
    Add {
        /// What people read. Its word in the pages is made from it.
        name: String,
        /// What its values are.
        #[serde(rename = "type")]
        kind: FieldKind,
    },
    /// One more property of a kind whose values are worked out, so that nobody writes them.
    AddWorkedOut {
        /// What people read. Its word in the pages is made from it.
        name: String,
        /// Where its values come from. They also say its type and its unit.
        how: WorkOut,
    },
    /// Where the values of a property of a kind come from. What pages say of it by hand stays in them and does not count.
    WorkOut {
        /// The property.
        property: String,
        /// Without it, people and agents write the values by hand again.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<WorkOut>,
    },
    /// The unit of its numbers, such as `kg` or `EUR/h`. No value is converted.
    Unit {
        /// The property.
        property: String,
        /// Without it, they have none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unit: Option<String>,
    },
    /// Whether a page needs it. It counts only in a kind.
    Needed {
        /// The property.
        property: String,
        /// Whether it is needed from now.
        is: bool,
    },
    /// Between which numbers its values stand. Without one, that side is open.
    Limits {
        /// The property.
        property: String,
        /// The least.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<Number>,
        /// The most.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<Number>,
    },
    /// All its choices, in their order. A word that is there keeps its id, and one that is missing is offered no longer.
    Choices {
        /// The property.
        property: String,
        /// The words.
        words: Vec<String>,
    },
    /// The kind of the pages that it leads to.
    LeadsTo {
        /// The property.
        property: String,
        /// The page of the kind, such as `types/supplier`. Without it, it leads to any page.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<Key>,
    },
    /// The kind of the pages below this place, if they do not say one themselves. It needs a place that is no kind.
    Gives {
        /// The page of the kind. Without it, the place above says it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<Key>,
    },
    /// All views in their order. A new one has an empty id.
    Views(Vec<SavedView>),
}

/// Where a value comes from that nobody writes.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum WorkOut {
    /// A formula of other properties of the same page, such as `Stock * Germination`. It names them by what people read,
    /// in square brackets if there are several words, or by their ids in braces.
    Formula(String),
    /// A count, a sum, an average, the smallest or the largest over pages that lead to this one.
    From(FromPages),
}

/// What came of a change, or would come of it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ChangedCollection {
    /// The version of the collection now. Nothing if there is none yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saw: Option<Version>,
    /// Whether it was only tried.
    pub tried: bool,
    /// How the pages fitted the property before. Not for views.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<PropertyFit>,
    /// How they fit it now. Not for views, and not if it was removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<PropertyFit>,
    /// The whole collection, if something was written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection: Option<Collection>,
}

/// How the pages of a place fit one property.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PropertyFit {
    /// What its values are.
    #[serde(rename = "type")]
    pub kind: FieldKind,
    /// How many pages have it.
    pub pages: usize,
    /// How many values do not fit.
    pub unfit: usize,
    /// How many pages have two words for it that say different things.
    pub both: usize,
}

/// One setting of how a page is shown.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameChange {
    /// The font. Without one, it is the one of the app.
    Font(Option<Font>),
    /// Whether it takes the full width.
    Wide(bool),
    /// Whether its text is small.
    Small(bool),
    /// Whether the app keeps people from writing in it by accident.
    Locked(bool),
    /// The program in whose window an agent works, such as `claude-code`. Without one, nobody says it.
    Program(Option<String>),
}

impl CollectionChange {
    /// The property that it is about, if there is one already.
    #[must_use]
    pub fn property(&self) -> Option<&String> {
        match self {
            Self::Rename { property, .. }
            | Self::Word { property, .. }
            | Self::Type { property, .. }
            | Self::Choice { property, .. }
            | Self::AddChoice { property, .. }
            | Self::RemoveChoice { property, .. }
            | Self::Choices { property, .. }
            | Self::WorkOut { property, .. }
            | Self::Unit { property, .. }
            | Self::Needed { property, .. }
            | Self::Limits { property, .. }
            | Self::LeadsTo { property, .. }
            | Self::Remove { property }
            | Self::BringBack { property } => Some(property),
            Self::Put { .. }
            | Self::Page(_)
            | Self::Add { .. }
            | Self::AddWorkedOut { .. }
            | Self::Gives { .. }
            | Self::Views(_) => None,
        }
    }
}

impl FrameChange {
    /// Sets it, and leaves the others.
    pub fn set(self, frame: &mut Frame) {
        match self {
            Self::Font(font) => frame.font = font,
            Self::Wide(is) => frame.wide = is,
            Self::Small(is) => frame.small = is,
            Self::Locked(is) => frame.locked = is,
            Self::Program(name) => frame.program = name,
        }
    }
}

/// Who locked a page, and when. It comes from the versions of its views, so nobody can write another name there.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct LockedPage {
    /// The page.
    pub key: Key,
    /// Who locked it.
    pub by: Author,
    /// When.
    pub at: Timestamp,
}

impl LockedPage {
    /// Whether the page at `key` is locked, by all versions of its views, the oldest first.
    #[must_use]
    pub fn read(key: &Key, views: &[Record]) -> Option<Self> {
        let is_locked = |record: &&Record| Frame::of(&record.fact).locked;
        let first = views.iter().rev().take_while(is_locked).last()?;
        Some(Self { key: key.clone(), by: first.by.clone(), at: first.recorded_at })
    }

    /// What an agent is told that wrote these pages, or nothing. All programs say it with these words.
    #[must_use]
    pub fn told(all: &[Self]) -> Option<String> {
        let one = |Self { key, by, .. }: &Self| {
            format!("`{key}` was locked by {}", by.person.as_deref().unwrap_or("a person"))
        };
        let which: Vec<String> = all.iter().map(one).collect();
        (!all.is_empty()).then(|| {
            format!(
                "{}, so that nobody changes it by accident. Your change is written all the same: tell a person about it, \
                 or take it back if nobody asked for it",
                which.join(", and ")
            )
        })
    }
}
