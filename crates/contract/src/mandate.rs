//! What a person approves ahead of time, what a mandate said about one version, and how far a mandate is.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Number, Value, json};

use crate::artifact::unwrap;
use crate::reserved::{REVIEWS, RULING, TALLY};
use crate::{Dependency, Fact, FactId, Key, Kind, Status, Timestamp, Version, is_beside};

/// A kind of change that a person approves ahead of time, as `mandate.toml` in a folder says. The folder lies at
/// `mandates/NAME`, or at `shop/mandates/NAME` for what is below `shop`. Its words for people are in `README.md`.
///
/// An agent may suggest one. Only a version that a person approved counts. What passes its checks is accepted, and that is
/// never an approval.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mandate {
    /// Which changes it is about.
    pub covers: Covers,
    /// The last day on which it accepts something, such as `2026-06-30`, in UTC.
    #[serde(deserialize_with = "a_day")]
    pub until: String,
    /// So many changes does it accept on one day.
    #[serde(default = "a_hundred")]
    pub per_day: u32,
    /// How many corrections stop it.
    #[serde(default)]
    pub corrections: Corrections,
    /// Of a hundred accepted changes, so many are shown to a person afterwards.
    #[serde(default = "five")]
    pub sample: u32,
    /// Whether it also accepts a new version of what a person wrote or approved. Such a page can then go into the trash too.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub over_people: bool,
    /// What each change must pass. Without one, every change that it covers passes.
    #[serde(default, rename = "check", skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Check>,
}

/// Which changes a mandate is about.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Covers {
    /// This key and everything below it. Without it, all that is below the place that holds its `mandates`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<Key>,
    /// Who writes the changes, or which source they rest on, such as `agents/reader` or `sys/sources/tea-news`. All agents
    /// are `agents`.
    pub from: Vec<Key>,
}

/// How many corrections by people stop a mandate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Corrections {
    /// So many are still fine.
    pub allowed: u32,
    /// Of so many changes that it accepted last.
    pub of_last: u32,
}

impl Default for Corrections {
    fn default() -> Self {
        Self { allowed: 2, of_last: 50 }
    }
}

/// Reads a day. TOML has days of its own, and they come as an object with one text.
fn a_day<'de, D: Deserializer<'de>>(input: D) -> Result<String, D::Error> {
    let given = Value::deserialize(input)?;
    let day = given.as_str().or_else(|| given.as_object().and_then(|day| day.values().next())?.as_str());
    day.map(str::to_owned).ok_or_else(|| serde::de::Error::custom("give a day, such as 2026-06-30"))
}

fn a_hundred() -> u32 {
    100
}

fn five() -> u32 {
    5
}

/// One thing that a change must pass.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize)]
#[serde(untagged)]
pub enum Check {
    /// A rule that is built in.
    Rule(Rule),
    /// A tool of a bundle.
    Tool(AskTool),
    /// Another agent.
    Judge(AskJudge),
}

/// A tool of a bundle that says yes or no.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskTool {
    /// The bundle and the name of the tool, such as `shop/plugins/feeds/unit-is-right`.
    pub tool: Key,
}

/// An agent that judges the work of another one.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskJudge {
    /// The agent, such as `agents/checker`.
    pub judge: Key,
    /// When it says yes.
    pub instructions: String,
}

/// A rule that is built in. One that cannot be worked out is a doubt.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Rule {
    /// A number moves by at most so much, and keeps its unit.
    MovesAtMost {
        /// Percent of the value before.
        percent: Number,
    },
    /// The value is one of these.
    OneOf {
        /// The values.
        values: Vec<Value>,
    },
    /// The fact with the same name in another scope says the same.
    AgreesWith {
        /// The other scope.
        scope: Key,
        /// So many percent of the other value may lie between them.
        percent: Number,
        /// The scope whose value counts if they differ by more. Without it, a person decides.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        first: Option<Key>,
    },
    /// It quotes a person, or a source that is named.
    SaidBy {
        /// Whose words count, such as `people` or `people/ana`.
        names: Vec<Key>,
    },
    /// It replaces nothing.
    NewOnly {},
}

impl Rule {
    /// The name of [`Rule::MovesAtMost`], as a ruling keeps it.
    pub const MOVES_AT_MOST: &str = "moves-at-most";
}

impl<'de> Deserialize<'de> for Check {
    /// By hand, or a small slip in a rule would only say that nothing fits.
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(input)?;
        let has = |name: &str| value.get(name).is_some();
        let read = match (has("rule"), has("tool"), has("judge")) {
            (true, false, false) => serde_json::from_value(value).map(Self::Rule),
            (false, true, false) => serde_json::from_value(value).map(Self::Tool),
            (false, false, true) => serde_json::from_value(value).map(Self::Judge),
            _ => return Err(serde::de::Error::custom("a check names one of `rule`, `tool` and `judge`")),
        };
        read.map_err(serde::de::Error::custom)
    }
}

impl Mandate {
    /// The part of a key that holds mandates, such as in `shop/mandates/tea-prices`.
    pub const FOLDER: &str = "mandates";
    /// The file with its properties. Only that decides.
    pub const FILE: &str = "mandate.toml";
    /// The file with its words for people. They decide nothing.
    pub const WORDS: &str = "README.md";
    /// Where mandates were before 28 December 2026. One that is there counts no more.
    pub const OLD: &str = "sys/mandates";
    /// So many can stand inside each other.
    pub const DEEPEST: usize = 4;
    /// The most that one can accept on a day.
    pub const MOST_PER_DAY: u32 = 10_000;
    /// The most acceptances among which corrections are counted.
    pub const MOST_OF_LAST: u32 = 200;
    const MOST_CHECKS: usize = 20;

    /// The place that holds its `mandates`, and its name there. The highest one counts, so no name inside a mandate begins
    /// a place of its own.
    fn split(key: &Key) -> Option<(&str, &str)> {
        let all = key.as_str();
        let mut at = 0;
        for part in all.split('/') {
            let after = at + part.len() + 1;
            if part == Self::FOLDER {
                return all.get(after..).filter(|name| !name.is_empty()).map(|name| (&all[..at], name));
            }
            at = after;
        }
        None
    }

    /// Whether a mandate can be at this key, directly below a `mandates` or inside another one.
    #[must_use]
    pub fn is_place(key: &Key) -> bool {
        !crate::reserved::is_ours(key) && !is_beside(key) && Self::split(key).is_some()
    }

    /// The place that holds the `mandates` of this one. It works only there. `None` at the top of a space.
    #[must_use]
    pub fn home(key: &Key) -> Option<Key> {
        let (home, _) = Self::split(key)?;
        (!home.is_empty()).then(|| Key::known(home.trim_end_matches('/').into()))
    }

    /// Its name without the place, such as `prices/tea`.
    #[must_use]
    pub fn name(key: &Key) -> &str {
        Self::split(key).map_or(key.as_str(), |(_, name)| name)
    }

    /// Where the mandates around this one would be, the nearest first.
    pub fn around(key: &Key) -> impl Iterator<Item = Key> + use<> {
        let levels = Self::name(key).matches('/').count();
        let above = |key: &Key| key.as_str().rsplit_once('/').map(|(above, _)| Key::known(above.into()));
        std::iter::successors(above(key), above).take(if Self::is_place(key) { levels } else { 0 })
    }

    /// Where the mandate with this name is: at the top of the space, if no place is named. `None` if it cannot be a name.
    #[must_use]
    pub fn key(name: &str) -> Option<Key> {
        let whole = Key::parse(name).ok()?;
        if Self::is_place(&whole) || Self::is_old(&whole) {
            return Some(whole);
        }
        Key::parse(&format!("{}/{name}", Self::FOLDER)).ok()
    }

    /// Whether a mandate from before 28 December 2026 is at this key. It accepts nothing, and what it accepted still names it.
    #[must_use]
    pub fn is_old(key: &Key) -> bool {
        key.as_str().rsplit_once('/').is_some_and(|(place, _)| place == Self::OLD)
    }

    /// The last moment of its last day.
    #[must_use]
    pub fn ends(&self) -> Option<Timestamp> {
        Timestamp::end_of_day(&self.until, 0).ok()
    }

    /// Why nobody can work by it, if so.
    #[must_use]
    pub fn problem(&self) -> Option<String> {
        let Self { covers, per_day, corrections, sample, checks, .. } = self;
        let sys = Key::known("sys".into());
        if self.ends().is_none() {
            return Some(format!("`until` is `{}`: give its last day, such as \"2026-06-30\"", self.until));
        }
        if covers.from.is_empty() {
            return Some(
                "`from` is empty: say whose changes it covers, such as `agents/reader`, or `agents` for all of them"
                    .into(),
            );
        }
        if let Some(scope) = covers.scope.as_ref().filter(|scope| scope.is_within(&sys)) {
            return Some(format!("`scope` is `{scope}`, which belongs to Factkeep: name a scope of facts"));
        }
        if !(1..=Self::MOST_PER_DAY).contains(per_day) {
            return Some(format!("`per_day` must be 1 to {}", Self::MOST_PER_DAY));
        }
        if !(1..=Self::MOST_OF_LAST).contains(&corrections.of_last)
            || corrections.allowed >= corrections.of_last
        {
            return Some(format!(
                "`corrections` must allow fewer than `of_last`, and `of_last` must be 1 to {}",
                Self::MOST_OF_LAST
            ));
        }
        if *sample > 100 {
            return Some("`sample` must be 0 to 100: it is so many in a hundred".into());
        }
        if checks.len() > Self::MOST_CHECKS {
            return Some(format!("it has {} checks, and {} is the most", checks.len(), Self::MOST_CHECKS));
        }
        checks.iter().find_map(Check::problem)
    }
}

impl Check {
    /// One check as it was written. `None` if this program does not know it.
    #[must_use]
    pub fn read(written: &Value) -> Option<Self> {
        Self::deserialize(written).ok()
    }

    fn problem(&self) -> Option<String> {
        let sys = Key::known("sys".into());
        let bad = |percent: &Number| {
            let is_good = percent.as_f64().is_some_and(|percent| (0.0..=1_000_000.0).contains(&percent));
            (!is_good).then(|| format!("`percent` is {percent}: give 0 or more"))
        };
        match self {
            Self::Rule(Rule::MovesAtMost { percent }) => bad(percent),
            Self::Rule(Rule::AgreesWith { scope, percent, .. }) => bad(percent).or_else(|| {
                scope.is_within(&sys).then(|| format!("`{scope}` belongs to Factkeep: name a scope of facts"))
            }),
            Self::Rule(Rule::OneOf { values }) if values.is_empty() => {
                Some("`one-of` has no `values`, so nothing could pass: name them".into())
            }
            Self::Rule(Rule::SaidBy { names }) if names.is_empty() => {
                Some("`said-by` has no `names`: say whose words count, such as `people`".into())
            }
            Self::Judge(AskJudge { judge, .. }) if !judge.as_str().starts_with("agents/") => {
                Some(format!("`{judge}` in `judge` is no agent: name one, such as `agents/checker`"))
            }
            Self::Judge(AskJudge { instructions, .. }) if instructions.trim().is_empty() => {
                Some("a judge needs `instructions`: say when it says yes".into())
            }
            _ => None,
        }
    }

    /// Built-in rules come first, then scripts, then agents.
    #[must_use]
    pub fn turn(&self) -> u8 {
        match self {
            Self::Rule(_) => 0,
            Self::Tool(_) => 1,
            Self::Judge(_) => 2,
        }
    }

    /// What a person calls it.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Self::Rule(rule) => match rule {
                Rule::MovesAtMost { .. } => Rule::MOVES_AT_MOST,
                Rule::OneOf { .. } => "one-of",
                Rule::AgreesWith { .. } => "agrees-with",
                Rule::SaidBy { .. } => "said-by",
                Rule::NewOnly {} => "new-only",
            }
            .into(),
            Self::Tool(AskTool { tool }) => tool.to_string(),
            Self::Judge(AskJudge { judge, .. }) => judge.to_string(),
        }
    }
}

/// What a mandate said about one version of a fact. It is the value of the fact `sys/reviews/`, the key and `/ruling`,
/// under the name `_ruling`.
///
/// Only the ledger writes it. It rests on that version first, then on the mandate, then on the facts that were compared.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ruling {
    /// The mandate, at the version that a person had approved.
    pub mandate: Dependency,
    /// The others that it stands inside, or that stand inside the same one, and that had to say yes too. The nearest first.
    /// Nothing if it waits.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub around: Vec<Dependency>,
    /// The person who gave the mandate.
    pub given_by: String,
    /// Whether the version is accepted. Else it waits for a person.
    pub accepted: bool,
    /// Why it waits. Nothing if it is accepted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped: Option<Stopped>,
    /// Each check that was made, in order. None comes after one that did not say yes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Checked>,
    /// Whether it is one of the sample that a person looks at afterwards.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sample: bool,
    /// The version that stands here again, because a person took back what came after it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub again: Option<Version>,
    /// The other mandates that left the version to a person too, each with its own reason. Nothing if it is accepted.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<AlsoLeft>,
}

/// Another mandate that covers a change and left it to a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlsoLeft {
    /// The mandate, at the version that a person had approved.
    pub mandate: Dependency,
    /// Why it left the change.
    pub stopped: Stopped,
}

/// Why a change waits for a person although a mandate covers it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stopped {
    /// What kind of reason it is.
    pub by: StoppedBy,
    /// The reason in words.
    pub why: String,
}

/// What stops a change that a mandate covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoppedBy {
    /// A check said no, or was not sure.
    Check,
    /// A person wrote or approved what was there before.
    Person,
    /// The mandate accepted as much as it may on that day.
    Day,
    /// The mandate was paused.
    Pause,
    /// Its last day was over.
    End,
    /// Who gave it may no longer approve, or could not for a time since.
    Giver,
    /// Another mandate, around it or inside it, is in the way: it does not cover the change, or nobody can read it.
    Nested,
}

/// What one check said.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checked {
    /// Which check, such as `moves-at-most`.
    pub check: String,
    /// Its answer.
    pub says: Says,
    /// Why, with the numbers.
    pub why: String,
    /// The fact that it compared with, at the version that it had.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<Dependency>,
}

/// A part of a sentence about a mandate. Whoever shows it says a place by its name and a day as people write it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Word {
    /// Words as they are.
    Text(String),
    /// A place, a page, a person or an agent.
    Place(Key),
    /// A day, such as `2026-06-30`.
    Day(String),
}

/// A check in words that people read.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct CheckInWords {
    /// What it is called. Nothing if this program does not know it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What it asks for, with its limit. What this program does not know stands there as it was written.
    pub says: Vec<Word>,
    /// What it cannot do, for whoever says yes to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub but: Option<String>,
}

/// The answer of a check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Says {
    /// It passes.
    Yes,
    /// It does not.
    No,
    /// Nobody can tell. That is no yes.
    Unsure,
}

impl Ruling {
    const NAME: &str = "ruling";

    /// Where the ruling about a fact is. Its history holds the earlier ones.
    #[must_use]
    pub fn key(of: &Key) -> Key {
        Key::known(format!("{REVIEWS}/{of}/{}", Self::NAME))
    }

    /// The fact that this key holds the ruling about. `None` if it is no key of a ruling.
    #[must_use]
    pub fn about(key: &Key) -> Option<Key> {
        let of = key.as_str().strip_prefix(REVIEWS)?.strip_prefix('/')?;
        of.strip_suffix(Self::NAME)?.strip_suffix('/').map(|of| Key::known(of.into()))
    }

    /// Every mandate that accepted the version, the innermost first. Nothing if it waits.
    pub fn accepting(&self) -> impl Iterator<Item = &Dependency> {
        std::iter::once(&self.mandate).chain(&self.around).filter(|_| self.accepted)
    }

    /// Reads the ruling that a fact holds, if it holds one.
    #[must_use]
    pub fn read(fact: &Fact) -> Option<Self> {
        unwrap(&fact.value, RULING)?.ok()
    }

    /// The fact to store, about this version.
    #[must_use]
    pub fn fact(&self, about: Dependency) -> Fact {
        let mut fact = Fact::new(json!({RULING: self}), Kind::Derived, Status::Supported);
        let mut seen = BTreeSet::new();
        let with = self.checks.iter().filter_map(|checked| checked.with.clone());
        fact.rests_on = [about, self.mandate.clone()]
            .into_iter()
            .chain(self.around.clone())
            .chain(with)
            .filter(|one| seen.insert(one.key.clone()))
            .collect();
        fact
    }
}

/// How far a mandate is. It is the value of the fact `sys/tallies/ID`, under the name `_tally`. It goes by the id of the
/// page, so it follows a move, and another mandate with the same name begins at zero. Only the ledger writes it, with each change that the mandate covers, so two changes at one moment are counted one after the other.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tally {
    /// The day that `today` and `over` count, in UTC.
    pub day: String,
    /// How many it accepted on that day.
    pub today: u32,
    /// How many waited on that day because it was full.
    #[serde(default)]
    pub over: u32,
    /// How many it accepted in all.
    pub accepted: u64,
    /// How many a check stopped in all.
    #[serde(default)]
    pub stopped: u64,
    /// The last ones that it accepted since a person let it go on, the newest last.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last: Vec<Dependency>,
    /// If it is paused, since when and why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<Pause>,
}

/// Why a mandate accepts nothing until a person lets it go on.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pause {
    /// Who paused it. Without a name, it stopped itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// When.
    pub at: Timestamp,
    /// The reason.
    pub why: String,
    /// The changes that people corrected or took back, if that is the reason.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub corrected: Vec<Dependency>,
}

impl Tally {
    /// Every tally is directly below this key.
    pub const SCOPE: &str = "sys/tallies";

    /// Where that of a mandate is.
    #[must_use]
    pub fn key(mandate: &FactId) -> Key {
        Key::known(format!("{}/{}", Self::SCOPE, mandate.as_str().to_lowercase()))
    }

    /// Whether a tally can be at this key.
    pub(crate) fn is_place(key: &Key) -> bool {
        key.as_str().rsplit_once('/').is_some_and(|(place, _)| place == Self::SCOPE)
    }

    /// Reads the tally that a fact holds, if it holds one.
    #[must_use]
    pub fn read(fact: &Fact) -> Option<Self> {
        unwrap(&fact.value, TALLY)?.ok()
    }

    /// The fact to store.
    #[must_use]
    pub fn fact(&self) -> Fact {
        Fact::new(json!({TALLY: self}), Kind::Derived, Status::Supported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{StoreError, Write, belongs_to_tasks, is_kept};

    fn key(text: &str) -> Key {
        Key::parse(text).unwrap()
    }

    fn whole() -> Value {
        json!({
            "covers": {"scope": "shop/market", "from": ["sys/sources/tea-news"]}, "until": "2026-06-30",
            "check": [
                {"rule": "moves-at-most", "percent": 20},
                {"rule": "one-of", "values": [4, "4 EUR"]},
                {"rule": "agrees-with", "scope": "shop/supplier", "percent": 2.5, "first": "shop/supplier"},
                {"rule": "said-by", "names": ["people"]},
                {"rule": "new-only"},
                {"tool": "shop/plugins/feeds/unit-is-right"},
                {"judge": "agents/checker", "instructions": "Say yes if the quote names this price."},
            ],
        })
    }

    fn fact(value: Value) -> Fact {
        Fact::new(value, Kind::Asserted, Status::Proposed)
    }

    fn read(value: Value) -> Result<Mandate, String> {
        let mandate: Mandate = serde_json::from_value(value).map_err(|error| error.to_string())?;
        mandate.problem().map_or(Ok(mandate), Err)
    }

    fn write(at: &str, value: Value) -> Result<(), StoreError> {
        Write::new(key(at), fact(value)).check()
    }

    #[test]
    fn a_mandate_is_read_as_it_was_written() {
        let mandate = read(whole()).unwrap();
        assert_eq!((mandate.per_day, mandate.sample, mandate.over_people), (100, 5, false));
        assert_eq!(mandate.corrections, Corrections { allowed: 2, of_last: 50 });
        assert_eq!(mandate.ends().unwrap().to_string(), "2026-06-30T23:59:59.999Z");
        assert_eq!(mandate.checks.iter().map(Check::turn).collect::<Vec<_>>(), [0, 0, 0, 0, 0, 1, 2]);
        assert_eq!(read(json!(mandate)), Ok(mandate));
        // A day of TOML has no quotes, and comes as an object.
        let mut day = whole();
        day["until"] = json!({"$__toml_private_datetime": "2026-06-30"});
        assert_eq!(read(day), read(whole()));
    }

    #[test]
    fn a_mandate_that_cannot_hold_says_why() {
        for (at, value, says) in [
            ("/until", json!("soon"), "last day"),
            ("/per_day", json!(0), "`per_day`"),
            ("/sample", json!(101), "`sample`"),
            ("/corrections", json!({"allowed": 50, "of_last": 50}), "`of_last`"),
            ("/covers", json!({"from": []}), "`from` is empty"),
            ("/covers", json!({"scope": "sys/reviews", "from": ["agents"]}), "belongs to Factkeep"),
            ("/check", json!([{"rule": "moves-at-most", "percent": -1}]), "`percent`"),
            ("/check", json!([{"rule": "moves-at-most"}]), "percent"),
            ("/check", json!([{"rule": "moves-a-lot"}]), "moves-a-lot"),
            ("/check", json!([{"rule": "one-of", "values": []}]), "`values`"),
            ("/check", json!([{"rule": "said-by", "names": []}]), "`names`"),
            ("/check", json!([{"judge": "people/ana", "instructions": "x"}]), "no agent"),
            ("/check", json!([{"judge": "agents/a", "instructions": " "}]), "`instructions`"),
            ("/check", json!([{"name": "x"}]), "`rule`, `tool` and `judge`"),
        ] {
            let mut wrong = whole();
            wrong[&at[1..]] = value;
            let refused = read(wrong).unwrap_err();
            assert!(refused.contains(says), "{at}: {refused}");
        }
        let mut endless = whole();
        endless.as_object_mut().unwrap().remove("until");
        assert!(read(endless).unwrap_err().contains("until"));
    }

    #[test]
    fn each_has_a_place_of_its_own() {
        for (name, home, own, around) in [
            ("mandates/tea", None, "tea", &[][..]),
            ("mandates/prices/tea", None, "prices/tea", &["mandates/prices"][..]),
            (
                "money/eu/mandates/a/b/c",
                Some("money/eu"),
                "a/b/c",
                &["money/eu/mandates/a/b", "money/eu/mandates/a"][..],
            ),
            // The highest one counts, or an inner one could leave those around it.
            (
                "mandates/prices/mandates/tea",
                None,
                "prices/mandates/tea",
                &["mandates/prices/mandates", "mandates/prices"][..],
            ),
        ] {
            let at = key(name);
            assert!(Mandate::is_place(&at), "{name}");
            assert_eq!((Mandate::home(&at), Mandate::name(&at)), (home.map(key), own), "{name}");
            assert_eq!(
                Mandate::around(&at).collect::<Vec<_>>(),
                around.iter().map(|one| key(one)).collect::<Vec<_>>()
            );
            assert_eq!(Mandate::key(name), Some(at));
        }
        for name in [
            "mandates",
            "shop/mandates",
            "shop/mandates-2/a",
            "sys/mandates/tea",
            "mandates/tea/collection.views",
        ] {
            assert!(!Mandate::is_place(&key(name)), "{name}");
        }
        assert_eq!(Mandate::key("tea-prices"), Some(key("mandates/tea-prices")));
        assert_eq!(Mandate::key("prices/tea"), Some(key("mandates/prices/tea")));
        assert_eq!(Mandate::key(""), None);
    }

    /// Nobody writes at the old place any more. What stands there is still read.
    #[test]
    fn the_old_place_is_closed() {
        let old = key("sys/mandates/tea-prices");
        assert!(Mandate::is_old(&old) && !is_kept(&old));
        assert_eq!(Mandate::key("sys/mandates/tea-prices"), Some(old));
        for at in ["sys/mandates/tea-prices", "mandates/tea-prices"] {
            assert!(write(at, json!({"_mandate": whole()})).is_err(), "{at}");
        }
    }

    #[test]
    fn a_tally_goes_by_the_page_and_not_by_its_name() {
        let tally = Tally::key(&FactId::parse("F1042-K9F2A7QX3M").unwrap());
        assert!(tally == key("sys/tallies/f1042-k9f2a7qx3m") && belongs_to_tasks(&tally));
        let one = Tally { day: "2026-05-04".into(), today: 1, accepted: 1, ..Tally::default() };
        assert_eq!(Tally::read(&one.fact()), Some(one));
    }

    /// No mandate asks yet whether a page is closed. So nobody may close one, or a mandate would tell of it. This goes
    /// away with the scenarios of "A mandate works behind one wall".
    #[test]
    fn nothing_can_be_closed_while_no_mandate_asks_for_it() {
        for at in ["sys/access", "sys/access/shop", "sys/access/shop/staff"] {
            for value in [json!(1), json!({"_access": {"members": {"people/ana": "read"}}})] {
                assert!(write(at, value).is_err(), "{at}");
            }
        }
    }

    #[test]
    fn a_ruling_stands_beside_the_decision() {
        let link = |name: &str, version| Dependency::new(key(name), Version(version));
        let checked = Checked {
            check: "agrees-with".into(),
            says: Says::Yes,
            why: "both say 4".into(),
            with: Some(link("shop/supplier/tea", 3)),
        };
        let ruling = Ruling {
            mandate: link("mandates/tea-prices", 1),
            given_by: "people/ana".into(),
            accepted: true,
            stopped: None,
            checks: vec![checked.clone(), checked],
            sample: false,
            again: None,
            around: Vec::new(),
            also: Vec::new(),
        };
        let stored = ruling.fact(link("shop/market/tea", 2));
        assert_eq!(Ruling::read(&stored), Some(ruling));
        // Without such a list nothing is written about it, so an older answer reads as before.
        assert!(!stored.value.to_string().contains("also"), "{}", stored.value);
        let rests: Vec<_> = stored.rests_on.iter().map(|link| link.key.as_str()).collect();
        assert_eq!(rests, ["shop/market/tea", "mandates/tea-prices", "shop/supplier/tea"]);
        let at = Ruling::key(&key("shop/market/tea"));
        assert_eq!(at, key("sys/reviews/shop/market/tea/ruling"));
        assert_eq!(Ruling::about(&at), Some(key("shop/market/tea")));
        assert_eq!(Ruling::about(&key("sys/reviews/a/decision")), None);
        write(at.as_str(), stored.value.clone()).unwrap();
        for (at, value) in [("shop/x", stored.value), (at.as_str(), json!(1))] {
            assert!(matches!(write(at, value), Err(StoreError::WrongMandate { .. })), "{at}");
        }
    }
}
