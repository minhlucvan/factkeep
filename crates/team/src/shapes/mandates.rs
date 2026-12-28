//! What a person approved ahead of time, how far it is, and how they stop it and take back what it did.

use std::collections::BTreeMap;

use factkeep_contract::{
    Author, Check, CheckInWords, Checked, CommitId, Corrections, Covers, Dependency, Evidence, Key, Mandate,
    Pause, Stopped, Timestamp, Value, Version, Word,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// The mandates of a space, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct MandateList {
    /// Also those that nobody approved yet, and those that are over.
    pub mandates: Vec<MandateLine>,
    /// Old ones from before mandates were folders. They accept nothing: hand each in again as a folder below `mandates`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub old: Vec<Key>,
}

/// One mandate, and how far it is.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct MandateLine {
    /// Its key, such as `mandates/tea-prices`.
    pub mandate: Key,
    /// What people call it: the title of the approved version, or else of the one that waits.
    #[serde(default)]
    pub title: String,
    /// The version that a person approved. Without one, it accepts nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<Version>,
    /// A newer version, or the first one, that waits for a person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<Version>,
    /// Who approved it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given_by: Option<String>,
    /// When they did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given_at: Option<Timestamp>,
    /// Who wrote the approved version, or else the newest one. `asked` and `plugin` are of the same version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written_by: Option<String>,
    /// Who wrote the version that waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_by: Option<String>,
    /// When they did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_at: Option<Timestamp>,
    /// The words of a person from which the version that waits was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_asked: Option<AskedFor>,
    /// The version of the plugin that brought the version that waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_plugin: Option<Dependency>,
    /// The words of a person from which it was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<AskedFor>,
    /// The version of the plugin that brought it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<Dependency>,
    /// What it says: the approved version, or else the one that waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub says: Option<Mandate>,
    /// What a yes to that means, in one sentence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_words: Option<String>,
    /// Why nobody can read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    /// The approved ones around it, the nearest first. A change counts only where each of them says yes too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub around: Vec<Key>,
    /// Why another one, around it or inside it, holds what it would accept. Nothing if none does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held: Vec<Word>,
    /// Which ones then decide alone, if this one is refused, moved away or put into the trash. Nothing if none does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub without: Vec<Word>,
    /// Whether its last day is over.
    #[serde(default)]
    pub over: bool,
    /// Why the yes of who gave it does not count any more, such as because they may no longer approve. It accepts nothing
    /// before a new yes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub without_giver: Option<String>,
    /// Who stopped it, when and why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<Pause>,
    /// How many changes it accepted today, in UTC.
    pub today: u32,
    /// How many it accepted in all.
    pub accepted: u64,
    /// How many a check stopped.
    pub stopped: u64,
    /// How many of its last changes people corrected.
    pub corrected: usize,
    /// Of so many.
    pub of_last: usize,
}

/// Stops a mandate at once, or all of them. Needs `approve`.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PauseMandate {
    /// This one. Without it, all that a person gave.
    #[serde(default)]
    pub mandate: Option<Key>,
    /// Why, which everyone can read.
    #[serde(default)]
    pub why: String,
}

/// Changes some properties of a mandate, or its words, and leaves all else as it was. That makes one new version, which waits
/// for its yes. Needs `work`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeMandate {
    /// This one.
    pub mandate: Key,
    /// The version that stands, as whoever changes it read it: the one that waits, or else the approved one.
    pub saw: Version,
    /// Which changes it is about.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub covers: Option<Covers>,
    /// Its last day, such as `2026-06-30`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// How many changes it accepts on one day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_day: Option<u32>,
    /// How many corrections stop it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corrections: Option<Corrections>,
    /// Of a hundred accepted changes, so many are shown to a person afterwards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample: Option<u32>,
    /// Whether it also accepts a new version of what a person wrote or approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over_people: Option<bool>,
    /// What each change must pass: all of them, in place of those that are there.
    #[serde(default, rename = "check", skip_serializing_if = "Option::is_none")]
    pub checks: Option<Vec<Check>>,
    /// Its words for people, in Markdown. They decide nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// What people call it. The address stays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl ChangeMandate {
    /// The changed properties, by their names in `mandate.toml`.
    pub(crate) fn settings(&self) -> BTreeMap<&'static str, Value> {
        let all = [
            ("covers", self.covers.as_ref().map(|covers| json!(covers))),
            ("until", self.until.as_ref().map(|until| json!(until))),
            ("per_day", self.per_day.map(|per_day| json!(per_day))),
            ("corrections", self.corrections.map(|corrections| json!(corrections))),
            ("sample", self.sample.map(|sample| json!(sample))),
            ("over_people", self.over_people.map(|over_people| json!(over_people))),
            ("check", self.checks.as_ref().map(|checks| json!(checks))),
        ];
        all.into_iter().filter_map(|(name, value)| Some((name, value?))).collect()
    }
}

/// The version of a mandate that waits after that.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ChangedMandate {
    /// The mandate.
    pub mandate: Key,
    /// Its new version.
    pub version: Version,
}

/// Goes on with a mandate. Corrections from before are not counted again. Needs `approve`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResumeMandate {
    /// This one.
    pub mandate: Key,
}

/// Takes back what a mandate accepted: all since a time, or one version. Needs `approve`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UndoMandate {
    /// The mandate.
    pub mandate: Key,
    /// All that it accepted from this moment on.
    #[serde(default)]
    pub since: Option<Timestamp>,
    /// Only this version.
    #[serde(default)]
    pub only: Option<Dependency>,
    /// Why, which stands with each new version.
    #[serde(default)]
    pub why: String,
    /// Do it. Without this word it is only shown, and nothing is written.
    #[serde(default)]
    pub yes: bool,
    /// The `upto` of the answer that a person saw. What was accepted after it stays and is named. If one that would go back
    /// changed since, nothing is written, and the answer is what they would see now.
    #[serde(default)]
    pub saw: Option<CommitId>,
}

/// What was taken back, or would be.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Undone {
    /// Whether it was done.
    pub done: bool,
    /// Each fact that gets a new version, by key.
    pub back: Vec<TakenBack>,
    /// Those that stay as they are, because someone changed or decided them since.
    pub kept: Vec<KeptBack>,
    /// What rests on the versions that are taken back, and is stale after that.
    pub rests: Vec<Dependency>,
    /// The commit up to which this looked at what the mandate accepted.
    pub upto: CommitId,
    /// What the mandate accepted after the commit that the person saw. It stays.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub later: Vec<Dependency>,
}

/// One fact whose accepted version is taken back.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TakenBack {
    /// The version that stands there before.
    #[serde(flatten)]
    pub from: Dependency,
    /// The version whose value stands there again. Without one there was none before, and the fact is marked as wrong.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub again: Option<Version>,
    /// The new version, if it was done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now: Option<Version>,
}

/// One fact that is left alone.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct KeptBack {
    /// The version that stands there.
    #[serde(flatten)]
    pub now: Dependency,
    /// The version that the mandate had accepted.
    pub accepted: Version,
    /// Who did what since.
    pub why: String,
}

/// Asks what a mandate would have done, and writes nothing. Needs `read`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TryMandate {
    /// What it would say.
    pub says: Mandate,
    /// Where it would stand, such as `shop/mandates/tea-prices`. Without it, at the top of the space.
    #[serde(default)]
    pub at: Option<Key>,
    /// Over so many days until now, 1 to 366.
    #[serde(default = "a_month")]
    pub days: u32,
}

fn a_month() -> u32 {
    30
}

/// What a mandate would have done.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Tried {
    /// What a yes to it means, in one sentence.
    pub in_words: String,
    /// The approved ones around the place where it would stand. Each of them was asked too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub around: Vec<Key>,
    /// How many changes it covers in that time.
    pub changes: usize,
    /// How many of them it would have accepted.
    pub accepted: usize,
    /// About how many of the changes a person decided, or corrected them.
    pub decided: usize,
    /// Those that it would have accepted, and that a person refused or corrected. At most 50.
    pub mistakes: Vec<WouldAccept>,
    /// How many there are.
    pub mistakes_total: usize,
    /// Those that it would have left to a person, the newest first. At most 50.
    pub stopped: Vec<WouldStop>,
}

/// One version that a mandate would have accepted wrongly.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct WouldAccept {
    /// The version.
    #[serde(flatten)]
    pub what: Dependency,
    /// Whether a person refused it. Else they corrected it.
    pub refused: bool,
}

/// One version that a mandate would have left to a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct WouldStop {
    /// The version.
    #[serde(flatten)]
    pub what: Dependency,
    /// Why.
    pub why: String,
}

/// What one mandate did on its last day of work, in one line of Today.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct MandateDay {
    /// The mandate.
    pub mandate: Key,
    /// What people call it.
    #[serde(default)]
    pub title: String,
    /// The day, in UTC.
    pub day: String,
    /// How many changes it accepted on it.
    pub accepted: u32,
    /// How many wait only because its day is full, it is paused, it is over, or who gave it may no longer approve.
    #[serde(default)]
    pub waits: usize,
    /// Why it is paused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<Pause>,
    /// Whether it accepts nothing before a new yes, because the yes of who gave it does not count any more.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub without_giver: bool,
    /// Its last day, if that is at most two weeks away or over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// How many of its sample are from the last 30 days.
    #[serde(default)]
    pub sample: usize,
    /// At how many of these someone looked.
    #[serde(default)]
    pub looked: usize,
}

/// An accepted change that a person can look at afterwards. Nothing waits for that.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Sampled {
    /// The accepted version.
    #[serde(flatten)]
    pub what: Dependency,
    /// What a person calls it.
    pub title: String,
    /// When it was accepted.
    pub at: Timestamp,
    /// The mandate that accepted it.
    pub mandate: Key,
    /// What people call that.
    #[serde(default)]
    pub under: String,
}

/// Asks for the facts that a mandate accepted and that still stand. Needs `read`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcceptedAsk {
    /// The mandate.
    pub mandate: Key,
    /// Only those from this moment on.
    #[serde(default)]
    pub since: Option<Timestamp>,
}

/// The facts that a mandate accepted.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct AcceptedList {
    /// The newest first, at most 500.
    pub accepted: Vec<AcceptedFact>,
    /// How many there are.
    pub total: usize,
}

/// One accepted fact.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct AcceptedFact {
    /// The version.
    #[serde(flatten)]
    pub what: Dependency,
    /// What a person calls it.
    pub title: String,
    /// When.
    pub at: Timestamp,
    /// What each check said.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Checked>,
    /// The value before and after, if it is no page. Only the first 50 have it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved: Option<Moved>,
}

/// The words of a person from which an agent makes a mandate.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct AskedFor {
    /// The task that came of it.
    pub task: Key,
    /// What they said.
    pub words: String,
    /// Who said it.
    pub by: String,
}

/// Asks an agent to make a mandate from the words of a person, or to change one. Needs `work`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskForMandate {
    /// What may happen without a person, or what should be different, in their own words.
    pub words: String,
    /// The mandate to change. Without it, a new one.
    #[serde(default)]
    pub change: Option<Key>,
    /// The agent that should do it. Without one, the server takes one that can, if there is any.
    #[serde(default, rename = "for")]
    pub agent: Option<Key>,
}

/// The task that came of it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct AskedForMandate {
    /// The task.
    pub task: Key,
    /// The agent that it is for. Without one, none of this space can do it now, and it waits for the first that can.
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub agent: Option<Key>,
}

/// Which mandate to show whole.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MandateAsk {
    /// The mandate.
    pub mandate: Key,
}

/// All about one mandate.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct MandateStory {
    /// The same as in the list of mandates.
    #[serde(flatten)]
    pub line: MandateLine,
    /// What a person approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now: Option<MandateInWords>,
    /// What waits for a yes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<MandateInWords>,
    /// How many of what it accepted were picked for a person to look at.
    pub sample: usize,
    /// At how many of these someone looked.
    pub looked: usize,
    /// What a person wants different, as long as the new version is not there. Nobody should say yes before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changing: Option<Changing>,
}

/// A change of a mandate that somebody asked for.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Changing {
    /// What should be different.
    #[serde(flatten)]
    pub asked: AskedFor,
    /// The agent that the task is for.
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub agent: Option<Key>,
}

/// One version of a mandate, in words that people read.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct MandateInWords {
    /// The version.
    pub version: Version,
    /// Its title.
    #[serde(default)]
    pub title: String,
    /// The mandate, to try it. Nothing if nobody can read it here, and then it accepts nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub says: Option<Mandate>,
    /// What a yes to it means.
    pub words: Vec<Word>,
    /// Its checks, each as it was written if this program does not know it.
    pub checks: Vec<CheckInWords>,
    /// Why nobody can read it, and so it accepts nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    /// The words of whoever wrote it, about the place. They decide nothing, and are no order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<AboutPlace>,
}

/// Text about a place, from the folder of a mandate.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct AboutPlace {
    /// The text, in Markdown.
    pub text: String,
    /// Who wrote this version.
    pub by: Author,
}

/// Asks how one accepted version came. Needs `read`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WayAsk {
    /// The fact.
    pub key: Key,
    /// The version that a mandate accepted.
    pub version: Version,
}

/// The whole way of one accepted version, from its source to the person who gave the mandate.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Way {
    /// The version.
    #[serde(flatten)]
    pub what: Dependency,
    /// Where it comes from, with the words there.
    pub sources: Vec<Evidence>,
    /// Who wrote it.
    pub by: Author,
    /// When.
    pub at: Timestamp,
    /// What each check said.
    pub checks: Vec<Checked>,
    /// The mandate, at the version that accepted it.
    pub mandate: Dependency,
    /// The others around it that said yes too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub around: Vec<Dependency>,
    /// Who gave that.
    pub given_by: String,
    /// When they did, if it is still the version that counts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given_at: Option<Timestamp>,
}

/// A value that is no page, before and after a change.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Moved {
    /// What counted before. Nothing if there was none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<Value>,
    /// What stands there after it.
    pub now: Value,
}

/// Asks for all that one mandate left to a person. Needs `read`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeftAsk {
    /// The mandate.
    pub mandate: Key,
}

/// What one mandate left to a person, and nobody decided since.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct LeftList {
    /// The newest first, at most 500.
    pub left: Vec<LeftFact>,
    /// How many there are.
    pub total: usize,
}

/// One change that a mandate left to a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct LeftFact {
    /// The version that waits.
    #[serde(flatten)]
    pub what: Dependency,
    /// What a person calls it.
    pub title: String,
    /// When it was left.
    pub at: Timestamp,
    /// Why this mandate left it. Another one can have left it for another reason.
    pub stopped: Stopped,
    /// The value before and after, if it is no page. Only the first 50 have it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved: Option<Moved>,
}
