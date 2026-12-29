//! Kinds of pages, as the app and other programs see them, and what is changed about them.
//!
//! The examples in `kinds/examples.json` are read by a test, so they are always true.

use std::collections::BTreeMap;

use factkeep_contract::{
    Author, Choice, FactId, FieldKind, FromPages, Key, KindCheck, KindRule, Sentence, Timestamp, Value,
    Version,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Number;

/// The kinds of a space: those with Factkeep, those of plugins and those that people made.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct KindList {
    /// The kinds, those with Factkeep first and the others by name.
    pub kinds: Vec<KindShown>,
    /// The sets that can be taken.
    pub sets: Vec<KindSet>,
    /// Whether whoever asks may change something here.
    pub writes: bool,
}

/// One kind of pages.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct KindShown {
    /// Its page, such as `types/variety`.
    pub key: Key,
    /// The version of that page. A kind with Factkeep that nobody changed has none, and the app opens its page all the
    /// same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Version>,
    /// The version of what it has and does. Give it as `saw` with a change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saw: Option<Version>,
    /// What people call one page of it. It is empty as long as nobody gave a name.
    pub name: String,
    /// Its sign, by the names that a page uses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Its colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<factkeep_contract::Color>,
    /// Where it comes from.
    pub from: KindFrom,
    /// What each page of it has.
    pub has: Vec<KindProperty>,
    /// What it does.
    pub does: Vec<KindDoes>,
    /// What must hold between the values of one page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<KindCheckShown>,
    /// The agents and mandates that work with it.
    pub works: Vec<KindWorks>,
    /// How many pages it has, wherever they stand.
    pub pages: usize,
    /// The places whose pages have this kind without saying so themselves.
    pub places: Vec<Key>,
    /// Where the text stands with which a new page begins. It is a page like any other, and may not be there yet.
    pub begins: Key,
    /// Where its card stands on the map, from the left and from the top. Without it the app finds a place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<(u32, u32)>,
    /// Why what it has and does cannot be read. Then `has` and `does` hold only what comes with Factkeep.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

/// Where a kind comes from.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KindFrom {
    /// It comes with Factkeep. It cannot be renamed or thrown away.
    Factkeep,
    /// It comes with this plugin.
    Plugin(Key),
    /// It came with this ready-made set.
    Set(String),
    /// Somebody made it.
    Made(Author),
}

/// Something that each page of a kind has.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct KindProperty {
    /// Never changes. A change names the property by it.
    pub id: String,
    /// What people read.
    pub name: String,
    /// The word in the pages.
    pub field: String,
    /// What its values are.
    #[serde(rename = "type")]
    pub kind: FieldKind,
    /// What there is to choose from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Choice>,
    /// The least that a number may be.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<Number>,
    /// The most that a number may be.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<Number>,
    /// The kind of the pages that it leads to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Key>,
    /// The unit of its numbers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The formula that gives its values, with the ids of other properties in braces. Nobody writes them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formula: Option<String>,
    /// From which pages its values are added up. It is left out if the reader may not see their kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<FromPages>,
    /// Where its values come from, in words for people. Only a value that is worked out has this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    /// Whether a page needs it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needed: bool,
    /// Whether Factkeep itself needs it, so that it cannot be renamed or taken off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
    /// How many pages have a value that does not fit. They keep it.
    #[serde(default, skip_serializing_if = "is_none")]
    pub unfit: usize,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde gives a reference")]
fn is_none(many: &usize) -> bool {
    *many == 0
}

/// Something that a kind does.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct KindDoes {
    /// The sentence, its switch and its rule.
    #[serde(flatten)]
    pub sentence: Sentence,
    /// How it stands.
    pub stands: DoesStand,
    /// The rule in plain words, if there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_says: Option<String>,
    /// Whether Factkeep itself does it, so that it has no switch.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
    /// Whether it makes a task. The map draws a line to Task then.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub makes_task: bool,
    /// The last task that it made, if the reader may see it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_task: Option<Key>,
}

/// Something that must hold between the values of one page.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct KindCheckShown {
    /// Its sentence and its formula.
    #[serde(flatten)]
    pub check: KindCheck,
    /// The formula with the names of now.
    pub says: String,
    /// `counts` once a person said yes to it, with all that it asks. Until then it `waits`.
    pub stands: DoesStand,
    /// The one that a person approved before this was changed. It goes on until this one has a yes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meanwhile: Option<CheckMeanwhile>,
    /// The one that a person approved, if it refuses nothing now, because it can no longer be worked out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rests: Option<CheckRests>,
}

/// An approved check that rests.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct CheckRests {
    /// Its sentence.
    pub words: String,
    /// The property that it asks, and that is gone or holds something else now.
    pub misses: String,
}

/// An approved check that goes on while a changed one waits.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct CheckMeanwhile {
    /// Its sentence.
    pub words: String,
    /// Its formula, with the names of now.
    pub says: String,
}

/// How a sentence stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DoesStand {
    /// No program can do it yet. It is a note for people and agents.
    Note,
    /// An agent is asked to make a rule of it.
    Asked,
    /// There is a rule, and it waits for the yes of a person.
    Waits,
    /// A person said yes, and it happens if it is switched on.
    Counts,
}

/// An agent or a mandate that works with a kind.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct KindWorks {
    /// Its page.
    pub key: Key,
    /// What people call it.
    pub title: String,
    /// Whether it is a mandate and no agent.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mandate: bool,
}

/// A ready-made set of kinds.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct KindSet {
    /// What people read, and what a program names it by.
    pub name: String,
    /// Its sign.
    pub icon: String,
    /// The names of its kinds.
    pub kinds: Vec<String>,
}

/// Makes a kind. Without a name and without a sentence it is empty. Needs `work`.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MakeKind {
    /// What people call one page of it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The kind in a sentence, such as "A customer has an address and a next visit." It gives the name, what the kind has
    /// and what it does.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub say: String,
    /// A kind whose things and sentences it begins with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like: Option<Key>,
}

/// Changes what a kind does and who works with it. What it has is changed with `collection.change` in the place of the
/// kind. Needs `work`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeKind {
    /// The kind.
    pub key: Key,
    /// The `saw` of the kind that was read. Without it, there was none yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saw: Option<Version>,
    /// The change.
    pub what: KindChange,
}

/// One change of a kind.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum KindChange {
    /// Reads a sentence into a kind that is still empty.
    Say(String),
    /// One more thing that it does.
    Does(String),
    /// Switches a sentence on or off.
    Switch {
        /// The id of the sentence.
        id: String,
        /// Whether it is on from now.
        on: bool,
    },
    /// The rule for a sentence, as an agent or a person reads it. It waits for a yes.
    Rule {
        /// The id of the sentence.
        id: String,
        /// The rule.
        rule: KindRule,
    },
    /// Takes a sentence away.
    TakeSentence {
        /// Its id.
        id: String,
    },
    /// Something that must hold between the values of one page. It waits for a yes.
    Check {
        /// The check that this replaces. Without it, it is a new one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        /// What whoever breaks it reads, such as "A visit ends after it begins."
        words: String,
        /// A formula that gives yes or no, such as `Ends > Begins`.
        holds: String,
    },
    /// Takes a check away.
    TakeCheck {
        /// Its id.
        id: String,
    },
    /// One more agent or mandate that works with it.
    Works(Key),
    /// Takes an agent or a mandate off.
    TakeWorks(Key),
    /// Where its card stands on the map. It needs no `saw`.
    At(u32, u32),
}

/// A kind after it was made or changed.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct ChangedKind {
    /// The kind as it is now. It is left out after a card moved, because nothing else of the kind is different then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<KindShown>,
}

/// Says yes to the rule of a sentence, or to a check, exactly as it was read. Needs `approve`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApproveRule {
    /// The kind.
    pub key: Key,
    /// The `saw` of the kind that was read.
    pub saw: Version,
    /// The id of the sentence or of the check.
    pub id: String,
}

/// What the rules of kinds did.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct KindsActed {
    /// The tasks that they made, and those that tell someone.
    pub made: Vec<Key>,
    /// The tasks that say why a rule stopped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stopped: Vec<Key>,
    /// Why a rule with a yes does nothing now, by the kind and the id of its sentence.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub quiet: BTreeMap<String, String>,
}

/// Takes a ready-made set: each of its kinds that is not there yet. Needs `work`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TakeSet {
    /// The name of the set.
    pub name: String,
}

/// What a set added. Give it back to `kind.put_back` to undo it in one step.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TookSet {
    /// The kinds that were made.
    pub made: Vec<Key>,
    /// The kinds of the set that were there already, and stayed as they are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub there: Vec<Key>,
}

/// Puts kinds that came with a set into the trash. One that somebody changed since, or that has pages, stays.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PutBackSet {
    /// The `made` of the answer.
    pub made: Vec<Key>,
}

/// What of a set went.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PutSetBack {
    /// The kinds that are in the trash now.
    pub gone: Vec<Key>,
    /// The kinds that stay, each with the reason.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stay: Vec<StaysKind>,
}

/// A kind that stays.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct StaysKind {
    /// The kind.
    pub key: Key,
    /// Why, in words.
    pub why: String,
}

/// Begins a page of a kind: its text, its sign and its word, if the place does not give it. Needs `work`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeginPage {
    /// Where the page shall stand.
    pub key: Key,
    /// Its title. Without it, it has none yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The kind.
    pub kind: Key,
}

/// The kind of a page, as a page and a line in a list say it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct KindOfPage {
    /// The page of the kind.
    pub key: Key,
    /// What people call one page of it.
    pub name: String,
    /// Its sign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Whether the page says it itself. Else its place does.
    pub own: bool,
}

/// A value that does not fit. The refusal `does_not_fit` names each in `values`, with the `key` of its page, and then
/// nothing is written. A save that kept the text names them in `not_taken`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Unfit {
    /// The word in the page.
    pub name: String,
    /// What fits, in a sentence for people, such as "Germination goes from 0 to 100".
    pub fits: String,
}

/// Pages that lead to this one by a property of their kind.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct LedHere {
    /// The kind of these pages.
    pub kind: Key,
    /// What people call them, such as "Varieties".
    pub name: String,
    /// The property that leads here.
    pub property: String,
    /// The first pages, by their titles.
    pub pages: Vec<LeadingPage>,
    /// How many there are.
    pub total: usize,
}

/// A page that leads to another one.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct LeadingPage {
    /// Where it stands.
    pub key: Key,
    /// Its title.
    pub title: String,
    /// Its sign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// Which value of a page to tell about.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValueAsk {
    /// The page.
    pub key: Key,
    /// The property, by its word in the page.
    pub name: String,
}

/// One value of a page: who wrote it, from what, and what stood there before.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct ValueStory {
    /// The property, by its word in the page.
    pub name: String,
    /// What people call it.
    pub called: String,
    /// The value now.
    pub now: ValueThen,
    /// What stood there before, the newest first.
    pub before: Vec<ValueThen>,
    /// Whether there is more than `before` tells.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub more: bool,
    /// The pages that use it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub used_in: Vec<LeadingPage>,
    /// Values that wait for a yes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waits: Vec<ValueWaits>,
}

/// A value as it stood from one version on.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct ValueThen {
    /// The value: nothing, one text, or a list of texts.
    pub held: Value,
    /// Who wrote it.
    pub by: Author,
    /// When.
    pub at: Timestamp,
    /// The version of the page that said it first.
    pub version: Version,
    /// From what it comes, if that is known. Else somebody wrote it on the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<ValueFrom>,
}

/// From what a value comes.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueFrom {
    /// This task.
    Task {
        /// The task.
        key: Key,
        /// What was to do.
        title: String,
    },
    /// This page or value.
    Page {
        /// Where it stands.
        key: Key,
        /// Its title.
        title: String,
    },
    /// These words of whoever wrote it, such as "the count of 3 February".
    Said(String),
    /// The folder that this space follows.
    Folder,
}

/// A value that waits for a yes.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct ValueWaits {
    /// The value.
    pub held: Value,
    /// Who proposes it.
    pub by: Author,
    /// When.
    pub at: Timestamp,
    /// From what it comes, if that is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<ValueFrom>,
    /// What waits: a draft of the page or a suggestion. Give it back to `value.take`.
    pub what: Key,
    /// Its version.
    pub version: Version,
}

/// Says yes or no to one waiting value. Nothing else of the draft or the suggestion is taken. Needs `approve`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TakeValue {
    /// The page, by what it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
    /// Where the page stands.
    pub key: Key,
    /// The version of the page that was read.
    pub saw: Version,
    /// The property, by its word in the page.
    pub name: String,
    /// The `what` of the waiting value.
    pub what: Key,
    /// Its version that was read.
    pub version: Version,
    /// Yes, or no.
    pub yes: bool,
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{Collection, wire};
    use serde::de::DeserializeOwned;
    use serde_json::json;

    use super::*;

    /// Reads the example with this name, and gives it back as it was.
    fn same<T: DeserializeOwned + Serialize>(all: &Value, name: &str) {
        let examples = all[name].as_array().unwrap_or_else(|| panic!("no example `{name}`"));
        for example in examples {
            let read: T = serde_json::from_value(example.clone()).unwrap_or_else(|no| panic!("{name}: {no}"));
            assert_eq!(json!(read), *example, "{name}");
        }
    }

    #[test]
    fn the_examples_are_true() {
        let all: Value = serde_json::from_str(include_str!("kinds/examples.json")).unwrap();
        same::<KindList>(&all, "GET /v1/kinds");
        same::<MakeKind>(&all, "POST /v1/do/kind.make");
        same::<ChangeKind>(&all, "POST /v1/do/kind.change");
        same::<ApproveRule>(&all, "POST /v1/do/kind.approve_rule");
        same::<ApproveRule>(&all, "POST /v1/do/kind.approve_check");
        same::<TakeSet>(&all, "POST /v1/do/kind.take_set");
        same::<TookSet>(&all, "answer of kind.take_set");
        same::<PutBackSet>(&all, "POST /v1/do/kind.put_back");
        same::<PutSetBack>(&all, "answer of kind.put_back");
        same::<BeginPage>(&all, "POST /v1/do/page.begin");
        same::<KindOfPage>(&all, "`kind` of a page");
        same::<LedHere>(&all, "`led_here` of a page");
        same::<ValueStory>(&all, "GET /v1/page/value");
        same::<TakeValue>(&all, "POST /v1/do/value.take");
        same::<crate::shapes::ChangeCollection>(&all, "POST /v1/do/collection.change");
        same::<Collection>(&all, "what is stored beside the page of a kind");
        let refused = &all["the refusal does_not_fit"];
        serde_json::from_value::<wire::Refusal>(refused.clone()).unwrap();
        serde_json::from_value::<Vec<Unfit>>(refused["values"].clone()).unwrap();
    }
}
