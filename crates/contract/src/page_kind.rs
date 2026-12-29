//! What a kind of pages says beside its properties: what it does, who works with it, and where its card stands.
//!
//! A kind is the type at `types/NAME`. Its page says what it is for, and all of this stands in the views beside it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Key, Test, is_type};

/// What a kind says beside its properties. It is a part of [`Collection`](crate::Collection).
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageKind {
    /// What it does, in the order that people see.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub does: Vec<Sentence>,
    /// What must hold on each of its pages. One counts only in a version that a person approved.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<KindCheck>,
    /// The agents and mandates that work with it. It gives them no right.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub works: Vec<Key>,
    /// Where its card stands on the map, from the left and from the top. Without it the app finds a place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<(u32, u32)>,
    /// The ready-made set that it came with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set: Option<String>,
}

/// Something that must hold between the values of one page.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindCheck {
    /// Never changes, and is never used again in this kind.
    pub id: String,
    /// What whoever breaks it reads, such as "A visit ends after it begins."
    pub words: String,
    /// A formula that gives yes or no, such as `{p-2} > {p-1}`, with the ids of properties in braces.
    pub holds: String,
}

/// One thing that a kind does, in the words of a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sentence {
    /// Never changes, and is never used again in this kind.
    pub id: String,
    /// What a person wrote.
    pub words: String,
    /// Whether it is switched on.
    pub on: bool,
    /// What programs do for it. Without it, the sentence is only a note. It counts only in a version that a person
    /// approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<KindRule>,
}

/// A sentence as programs read it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindRule {
    /// What it waits for.
    pub when: When,
    /// What it does then.
    pub then: Then,
}

/// What the rule of a kind waits for.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum When {
    /// A value becomes like this and was not before.
    Becomes {
        /// The id of the property.
        property: String,
        /// What must hold.
        test: Test,
        /// What it is compared with, if the test needs something.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        value: String,
    },
    /// The value is another one.
    Changes {
        /// The id of the property.
        property: String,
    },
    /// So many days before the day in this property.
    Before {
        /// The id of the property.
        property: String,
        /// How many days. 0 is the day itself.
        days: u32,
    },
    /// A person approves a page of this kind.
    Approved,
    /// Nobody wrote in a page of this kind for so many days.
    Quiet {
        /// How many days.
        days: u32,
    },
}

/// What the rule of a kind does.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Then {
    /// Makes a task on that page.
    Task {
        /// What is to do.
        words: String,
        /// Who does it. Without anybody, it is open to all.
        #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
        whom: Option<Whom>,
    },
    /// Tells someone in Today.
    Tell {
        /// What.
        words: String,
        /// Whom.
        #[serde(rename = "for")]
        whom: Whom,
    },
}

/// Someone whom a rule names.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Whom {
    /// Whoever stands in the property with this id.
    Property(String),
    /// This person or agent.
    Is(Key),
}

impl PageKind {
    /// The most sentences of one kind.
    pub const MOST_DOES: usize = 50;
    /// The most checks of one kind.
    pub const MOST_CHECKS: usize = 50;
    /// The most agents and mandates of one kind.
    pub const MOST_WORKS: usize = 50;
    /// The most letters of a sentence.
    pub const MOST_WORDS: usize = 500;

    /// Whether nobody said anything.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Why this cannot be kept, or nothing. Whoever writes refuses it.
    #[must_use]
    pub fn problem(&self) -> Option<String> {
        let most = |what: &str, many: usize, most: usize| {
            (many > most).then(|| format!("a kind has at most {most} {what}, and these are {many}"))
        };
        most("sentences", self.does.len(), Self::MOST_DOES)
            .or_else(|| most("agents and mandates", self.works.len(), Self::MOST_WORKS))
            .or_else(|| most("checks", self.checks.len(), Self::MOST_CHECKS))
            .or_else(|| {
                let twice = |at: usize, id: &str| self.checks[..at].iter().any(|other| other.id == id);
                let found = self.checks.iter().enumerate().find(|(at, one)| twice(*at, &one.id));
                found.map(|(_, one)| format!("the check `{}` is there twice: give one another id", one.id))
            })
            .or_else(|| {
                let is_wrong = |one: &&KindCheck| {
                    let long = one.words.chars().count();
                    one.words.trim().is_empty() || long > Self::MOST_WORDS || one.holds.trim().is_empty()
                };
                let help = "a check says in 1 to 500 letters what must hold, and has a formula";
                self.checks.iter().find(is_wrong).map(|_| help.to_owned())
            })
            .or_else(|| {
                let twice =
                    |at: usize, one: &Sentence| self.does[..at].iter().any(|other| other.id == one.id);
                let found = self.does.iter().enumerate().find(|(at, one)| twice(*at, one));
                found.map(|(_, one)| format!("the sentence `{}` is there twice: give one another id", one.id))
            })
            .or_else(|| {
                let is_wrong = |one: &&Sentence| {
                    one.words.trim().is_empty() || one.words.chars().count() > Self::MOST_WORDS
                };
                let found = self.does.iter().find(is_wrong);
                found.map(|_| format!("a sentence has 1 to {} letters", Self::MOST_WORDS))
            })
    }
}

/// Where the text stands with which a new page of this kind begins. It is a page like any other.
#[must_use]
pub fn beginning_of(kind: &Key) -> Option<Key> {
    is_type(kind).then(|| Key::known(format!("{kind}/{BEGINS}")))
}

/// The kind whose pages begin with the text at this key.
#[must_use]
pub fn kind_of_beginning(key: &Key) -> Option<Key> {
    let kind = Key::known(key.as_str().strip_suffix(BEGINS)?.strip_suffix('/')?.to_owned());
    is_type(&kind).then_some(kind)
}

const BEGINS: &str = "begins";

#[cfg(test)]
mod tests {
    use super::*;

    fn sentence(id: &str) -> Sentence {
        Sentence { id: id.into(), words: "When it is low, order again".into(), on: true, rule: None }
    }

    #[test]
    fn two_sentences_have_two_ids() {
        let one = PageKind { does: vec![sentence("a"), sentence("b")], ..PageKind::default() };
        assert_eq!(one.problem(), None);
        let two = PageKind { does: vec![sentence("a"), sentence("a")], ..PageKind::default() };
        assert!(two.problem().unwrap().contains("twice"));
    }

    #[test]
    fn the_beginning_of_a_kind_is_a_page_below_it() {
        let key = |text: &str| Key::parse(text).unwrap();
        let begins = beginning_of(&key("types/variety")).unwrap();
        assert_eq!(begins, key("types/variety/begins"));
        assert_eq!(kind_of_beginning(&begins), Some(key("types/variety")));
        for other in ["varieties/begins", "types/begins", "types/a/b/begins", "types/a/mybegins"] {
            assert_eq!(kind_of_beginning(&key(other)), None, "{other}");
        }
        assert_eq!(beginning_of(&key("varieties")), None);
    }
}
