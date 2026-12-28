use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::artifact::{unwrap, wrap};
use crate::reserved::SUGGESTION;
use crate::{Dependency, Fact, FactId, Key, Kind, Status, Timestamp, Version, path_problem};

/// Other words for a page, which one agent tries in its own work while the page stays as it is. It is the value of a fact
/// under the single name `_suggestion`, at `sys/suggestions/`, the id of the page, the agent and a number.
///
/// The fact rests on the version of the page that the agent read. Whether a result is good stands in the decision about
/// that result and nowhere here, so no agent can write it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Suggestion {
    /// The file that it is about, if the page is a folder, such as `AGENTS.md`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// What changes. Each of the old words stands there once.
    pub edits: Vec<Tried>,
    /// Why the agent thinks that it is better.
    pub why: String,
    /// How many results a person wants to read before they decide. Only a person changes it.
    pub wants: u32,
    /// The results so far, each with the version that the agent named.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub results: Vec<Dependency>,
    /// Whether the agent took it back itself.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub withdrawn: bool,
    /// What a person said last about it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said: Option<SaidOfTry>,
}

/// Old words, and the ones that an agent tries in their place.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "TriedEdit")]
pub struct Tried {
    /// The words as they stand on the page.
    pub old: String,
    /// The words to try. None takes the old ones away.
    pub new: String,
}

/// What a person said about a suggestion.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaidOfTry {
    /// What.
    pub act: TryAct,
    /// The person. On a server this comes from the key, never from the request.
    pub by: String,
    /// When.
    pub at: Timestamp,
    /// The words. A no has some.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// If it is a yes: what it did to the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrote: Option<Wrote>,
}

/// What a yes did to the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wrote {
    /// The version with the new words.
    pub version: Version,
    /// The version before it, which comes back if someone takes the yes back.
    pub before: Version,
}

/// What a person can say about a suggestion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TryAct {
    /// The new words count for everybody.
    Yes,
    /// It goes on, with more results to read.
    Longer,
    /// The old words stay, and the same is not asked again.
    No,
    /// The yes does not count any more. The old words come back, and it goes on.
    TakeBack,
}

/// How a suggestion stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TryState {
    /// The agent tries it.
    Open,
    /// A person said yes.
    Yes,
    /// A person said no.
    No,
    /// The agent took it back.
    Withdrawn,
}

impl Suggestion {
    /// Every suggestion is below this key.
    pub const SCOPE: &str = "sys/suggestions";
    /// How many results a person reads, unless they say to try longer. This is a guess.
    pub const RESULTS: u32 = 3;
    /// The most results that a suggestion can want.
    pub const MOST_RESULTS: u32 = 30;
    /// The most places on a page that one suggestion changes.
    pub const MOST_EDITS: usize = 10;
    /// The longest that all its words are together, in characters. They reach each later instance of the agent.
    pub const LONGEST: usize = 2_000;

    /// Where the suggestions for a page are, by the id of the page. So a page can move.
    pub fn place(page: &FactId) -> Key {
        Key::known(format!("{}/{}", Self::SCOPE, page.as_str().to_lowercase()))
    }

    /// Where a suggestion of this agent for a page is. The first one has the number 1.
    pub fn key(page: &FactId, agent: &Key, number: usize) -> Key {
        Key::known(format!("{}/{agent}/{number}", Self::place(page)))
    }

    /// The page and the agent that a key names. `None` means that this is no place for a suggestion.
    pub fn of(key: &Key) -> Option<(FactId, Key)> {
        let (page, rest) = key.as_str().strip_prefix(Self::SCOPE)?.strip_prefix('/')?.split_once('/')?;
        let (agent, number) = rest.rsplit_once('/')?;
        number.parse::<usize>().ok()?;
        Some((FactId::parse(&page.to_uppercase()).ok()?, Key::parse(agent).ok()?))
    }

    /// Reads the suggestion that a fact holds, if it holds a whole one.
    pub fn read(fact: &Fact) -> Option<Self> {
        unwrap::<Self>(&fact.value, SUGGESTION)?.ok().filter(|one| one.problem().is_none())
    }

    /// The fact to store. It rests on the version of the page that the agent read.
    pub fn fact(&self, page: Dependency) -> Fact {
        let mut fact = Fact::new(wrap(self, SUGGESTION), Kind::Asserted, Status::Supported);
        fact.rests_on = vec![page];
        fact
    }

    /// How it stands.
    pub fn state(&self) -> TryState {
        match self.said.as_ref().map(|said| said.act) {
            Some(TryAct::Yes) => TryState::Yes,
            Some(TryAct::No) => TryState::No,
            _ if self.withdrawn => TryState::Withdrawn,
            _ => TryState::Open,
        }
    }

    /// What is wrong with it, and what to do.
    pub fn problem(&self) -> Option<String> {
        let words = self.edits.iter().flat_map(|edit| [&edit.old, &edit.new]).chain([&self.why]);
        let length: usize = words.map(|text| text.chars().count()).sum();
        let wants = self.wants as usize;
        if self.edits.is_empty() || self.edits.len() > Self::MOST_EDITS {
            return Some(format!(
                "a suggestion changes 1 to {} places, and this one {}: suggest one idea at a time",
                Self::MOST_EDITS,
                self.edits.len()
            ));
        }
        if self.why.trim().is_empty() {
            return Some("`why` is empty: say in a sentence why the new words are better".into());
        }
        if length > Self::LONGEST {
            return Some(format!(
                "the words of a suggestion and its reason have at most {} characters together, and these have {length}: \
                 name only the words that change",
                Self::LONGEST
            ));
        }
        if let Some(edit) = self.edits.iter().find(|edit| edit.old.trim().is_empty() || edit.old == edit.new)
        {
            return Some(if edit.old == edit.new {
                "the old words and the new ones are the same: say what changes".into()
            } else {
                "there are no old words: give those that stand on the page".into()
            });
        }
        if let Some(problem) = path_problem(self.path.as_deref()) {
            return Some(format!("`path`: {problem}"));
        }
        if self.wants == 0 || self.wants > Self::MOST_RESULTS || self.results.len() > wants {
            return Some(format!(
                "a suggestion has at most the results that a person wants to read, which are 1 to {}",
                Self::MOST_RESULTS
            ));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::{belongs_to_tasks, is_kept, mark};

    fn key(text: &str) -> Key {
        Key::parse(text).unwrap()
    }

    fn whole() -> Value {
        json!({"edits": [{"old": "one text", "new": "two texts"}], "why": "Ana often asks for a second one.", "wants": 3})
    }

    fn page() -> Dependency {
        Dependency::new(key("agents/writer"), Version(4))
    }

    fn read(value: Value) -> Option<Suggestion> {
        Suggestion::read(&Fact::new(json!({"_suggestion": value}), Kind::Asserted, Status::Supported))
    }

    #[test]
    fn it_is_read_as_it_was_written() {
        let mut one = read(whole()).unwrap();
        assert_eq!((one.state(), one.wants), (TryState::Open, Suggestion::RESULTS));
        one.path = Some("AGENTS.md".into());
        one.results = vec![Dependency::new(key("sys/drafts/may/1"), Version(1))];
        let at = Timestamp::from_millis(0).unwrap();
        let wrote = Some(Wrote { version: Version(5), before: Version(4) });
        let said = |act| Some(SaidOfTry { act, by: "people/ana".into(), at, text: "x".into(), wrote });
        for (act, state) in [
            (TryAct::Yes, TryState::Yes),
            (TryAct::No, TryState::No),
            (TryAct::Longer, TryState::Open),
            (TryAct::TakeBack, TryState::Open),
        ] {
            one.said = said(act);
            let fact = one.fact(page());
            assert_eq!((Suggestion::read(&fact), one.state()), (Some(one.clone()), state));
            assert_eq!((mark(&fact.value), &fact.rests_on), (Some("_suggestion"), &vec![page()]));
        }
        one.said = said(TryAct::Longer);
        one.withdrawn = true;
        assert_eq!(one.state(), TryState::Withdrawn);
    }

    #[test]
    fn its_place_names_the_page_and_the_agent() {
        for id in ["F1042-K9F2A7QX3M", "F7-S3Q2KRWK2P"] {
            let id = FactId::parse(id).unwrap();
            let at = Suggestion::key(&id, &key("agents/writer"), 2);
            assert_eq!(
                at.as_str(),
                format!("sys/suggestions/{}/agents/writer/2", id.as_str().to_lowercase())
            );
            assert_eq!(Suggestion::of(&at), Some((id.clone(), key("agents/writer"))));
            assert!(at.is_within(&Suggestion::place(&id)) && is_kept(&at) && belongs_to_tasks(&at));
        }
        for other in
            ["sys/suggestions", "sys/suggestions/f1042-3-k9f2", "sys/suggestions/may/agents/writer/1"]
        {
            assert_eq!(Suggestion::of(&key(other)), None, "{other}");
        }
        assert_eq!(Suggestion::of(&key("sys/suggestions/f1042-k9f2a7qx3m/agents/writer/x")), None);
    }

    /// Scenario: suggestions: The words are too long
    #[test]
    fn what_is_not_whole_is_named() {
        let result = json!({"key": "a", "version": 1});
        for (field, value, says) in [
            ("edits", json!([]), "1 to 10 places"),
            ("edits", json!(vec![json!({"old": "a", "new": "b"}); 11]), "1 to 10 places"),
            ("edits", json!([{"old": " ", "new": "b"}]), "no old words"),
            ("edits", json!([{"old": "a", "new": "a"}]), "the same"),
            ("edits", json!([{"old": "a", "new": "é".repeat(1_968)}]), "2000 characters"),
            ("why", json!(" \n"), "`why` is empty"),
            ("path", json!("../AGENTS.md"), "`path`"),
            ("wants", json!(0), "1 to 30"),
            ("wants", json!(31), "1 to 30"),
            ("results", json!(vec![result; 4]), "at most the results"),
        ] {
            let mut one = whole();
            one[field] = value;
            let problem = serde_json::from_value::<Suggestion>(one.clone()).unwrap().problem();
            assert!(problem.as_ref().is_some_and(|said| said.contains(says)), "{field}: {problem:?}");
            assert_eq!(read(one), None, "{field}");
        }
        let mut longest = whole();
        longest["edits"] = json!([{"old": "a", "new": "é".repeat(1_967)}]);
        assert!(read(longest).is_some(), "letters count, and not bytes");
        let mut more = whole();
        more["good"] = json!(3);
        assert_eq!(read(more), None, "nobody writes here how many were good");
    }
}
