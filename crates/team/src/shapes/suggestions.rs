//! What is asked and answered about other words for a page that an agent tries.

use factkeep_contract::{
    Dependency, Key, SaidOfTry, Timestamp, Tried, TryAct, TryState, Unreadable, Version,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::files::Hash;

/// Other words for a page, which only the agent that asks works with. The page stays as it is.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeginTry {
    /// The page.
    pub page: Key,
    /// The version that was read.
    pub saw: Version,
    /// The file, if the page is a folder, such as `AGENTS.md`. Only a file in Markdown can be tried.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// What changes, one after the other. Each of the old words stands there once.
    pub edits: Vec<Tried>,
    /// Why this is better, in a sentence.
    pub why: String,
}

/// A page that came of the new words, for a person to judge.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NameResult {
    /// The suggestion.
    pub suggestion: Key,
    /// The page or the draft, with the version that shows it.
    pub result: Dependency,
}

/// Takes back an idea, before a person says anything.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WithdrawTry {
    /// The suggestion.
    pub suggestion: Key,
}

/// What a person says about a suggestion.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecideTry {
    /// The suggestion.
    pub suggestion: Key,
    /// The version of the suggestion that was read.
    pub saw: Version,
    /// Yes, longer, no, or taking a yes back.
    pub act: TryAct,
    /// The version of the page that was read. A yes and taking it back need it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_saw: Option<Version>,
    /// The version of the page that comes back, if a yes is taken back. The person has read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back: Option<Version>,
    /// The words. A no needs some.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// What must still be at these versions, such as the decisions about the results that were read with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unmoved: Vec<Dependency>,
}

/// Which suggestions to list.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TriesAsk {
    /// Only those for this page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<Key>,
    /// Only those of this agent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<Key>,
    /// Only those that stand like this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<TryState>,
    /// Go on after this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<Key>,
    /// How many, 1 to 100. Without it, 50.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
}

/// Suggestions, the newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Tries {
    /// Those of this part.
    pub suggestions: Vec<TryShown>,
    /// How many there are in all parts.
    pub total: usize,
    /// Give this as `after` for the next part. Without it there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<Key>,
    /// Those that nobody can read, with what is wrong. They are not in `total`, and a filter by state does not hide them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<Unreadable>,
}

/// One suggestion, with all that a person needs to decide.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TryShown {
    /// The suggestion and its version.
    #[serde(flatten)]
    pub what: Dependency,
    /// The page where it stands now, in its newest version.
    pub page: Dependency,
    /// What a person calls the page.
    pub title: String,
    /// The file, if the page is a folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// What changes.
    pub edits: Vec<TriedWords>,
    /// Why the agent thinks that it is better.
    pub why: String,
    /// The agent that tries it.
    pub by: Key,
    /// When it began.
    pub at: Timestamp,
    /// How it stands.
    pub state: TryState,
    /// How many results a person reads before they decide.
    pub wants: u32,
    /// The results so far.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub results: Vec<TryResult>,
    /// How many more results there are that this caller may not read. Nothing else is said about them.
    #[serde(default, skip_serializing_if = "is_none_of_them")]
    pub hidden: usize,
    /// What a person said last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said: Option<SaidOfTry>,
    /// The person who decides. Without one, it is anyone who may approve.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decides: Option<Key>,
    /// What whoever asks can say about it now.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub can: Vec<TryAct>,
    /// Why there is no yes now, or why a yes cannot be taken back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why_not: Option<String>,
    /// The decisions about the results, as they are here. A yes gives them back as `unmoved`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub judged: Vec<Dependency>,
}

impl TryShown {
    /// So many letters of the name. They keep mistakes away, and are no secret.
    const NAME: usize = 16;

    /// Names what a person saw here: the suggestion, the page and what was said about each result. Whoever decides gives it
    /// back, so that the decision holds only for that. `can` and the like follow from those and from who asks.
    pub fn shown(&self) -> String {
        let results: Vec<(&Dependency, Option<bool>)> =
            self.results.iter().map(|result| (&result.what, result.good)).collect();
        let all = json!([self.what, self.page, self.judged, results, self.hidden]);
        Hash::of(all.to_string().as_bytes()).to_string().chars().take(Self::NAME).collect()
    }
}

/// Old words and new ones, and whether the old ones can still be changed.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TriedWords {
    /// The words of the page.
    pub old: String,
    /// The words that are tried.
    pub new: String,
    /// Whether the old words stand on the page once, after the edits before this one.
    pub stands: bool,
}

/// A result of a suggestion.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TryResult {
    /// The page, with the version that the agent named.
    #[serde(flatten)]
    pub what: Dependency,
    /// What a person calls it.
    pub title: String,
    /// Whether a person approved it or sent it back. Without it, nobody has judged it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub good: Option<bool>,
    /// What they said.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
}

/// What an agent tries, as it comes with a task. No person approved any of these words.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Trying {
    /// What these words are, and what they never allow.
    pub note: String,
    /// The open ones first, and then those that a person decided about lately.
    pub suggestions: Vec<OwnTry>,
}

/// One idea of the agent that claims.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct OwnTry {
    /// The suggestion.
    pub suggestion: Key,
    /// The page.
    pub page: Key,
    /// The file, if the page is a folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The words of the page, and those to try.
    pub edits: Vec<Tried>,
    /// How it stands.
    pub state: TryState,
    /// How many results it has.
    pub has: usize,
    /// How many it needs before a person decides.
    pub wants: u32,
    /// What a person said last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said: Option<SaidOfTry>,
}

/// What someone did with a suggestion, in the journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TryDid {
    /// An agent began to try something.
    Began,
    /// The agent took its idea back.
    Withdrew,
    /// A person said yes, and the page has the new words.
    Yes,
    /// A person wants to read more results.
    Longer,
    /// A person said no.
    No,
    /// A person took a yes back, and the old words stand again.
    TookBack,
}

#[allow(clippy::trivially_copy_pass_by_ref, reason = "serde gives a reference")]
fn is_none_of_them(count: &usize) -> bool {
    *count == 0
}
