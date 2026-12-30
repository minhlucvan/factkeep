use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::reserved::TRIGGERS;
use crate::{CommitId, Dependency, Fact, Key, Kind, Status, Task, Timestamp, Version};

/// Tools that a team added, as `plugin.toml` in a folder says. The folder lies at `shop/plugins/sales`, or at
/// `plugins/sales` for the whole workspace.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bundle {
    /// The last part of its key.
    pub name: String,
    /// What its author calls this version. The store has a number of its own.
    pub version: String,
    /// How a tool is spoken to. This is [`Bundle::PROTOCOL`].
    pub protocol: u32,
    /// Each tool by its name.
    #[serde(default)]
    pub tools: BTreeMap<String, Tool>,
    /// What asks a tool by itself, each by its name.
    #[serde(default)]
    pub triggers: BTreeMap<String, Trigger>,
    /// A program that runs agents, if the bundle brings one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub harness: Option<Harness>,
    /// The pages that it brings into the app, each by its name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pages: BTreeMap<String, BundlePage>,
}

/// A page that a bundle brings into the app. It names a part that the app has already, and holds no code.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BundlePage {
    /// What it is called at the side and on the page. It is shown as plain words.
    pub title: String,
    /// The part of the app that it shows.
    pub shows: AppPart,
}

/// A part of the app that a bundle can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppPart {
    /// The agents that the harness of the bundle runs.
    Agents,
}

/// A program that runs agents. It works only behind a wall of the computer, and speaks the Agent Client Protocol over its input and
/// output.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Harness {
    /// What it is, in one line.
    pub about: String,
    /// The file of the bundle that names the exact version of the program and of all that it needs, such as
    /// `package-lock.json`. The computer must have installed it with the same file.
    pub lock: String,
    /// The program and its words.
    pub run: Vec<String>,
    /// Settings of the program. In a value, `{proxy}` stands for the only address that it can call, and `{home}` for its home
    /// folder. No key belongs here.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
    /// The hosts that it cannot do without, such as that of its model. They count only if the computer allows them.
    #[serde(default)]
    pub hosts: Vec<String>,
    /// What stays of the home folder of an agent until it starts again, such as the folder with its sessions. All else
    /// there is gone each time, so one bad session cannot change the settings of the next one.
    #[serde(default)]
    pub keeps: Vec<String>,
    /// What it asks of its space beside the tools for agents, by the names in [`Harness::CALLS`]. Only `agents/admin` gets
    /// them, whatever another agent with this harness asks for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calls: Vec<String>,
}

impl Harness {
    /// All that a harness can ask for: the name, the method and the address. None of them approves, refuses or gives a right.
    /// `page.trash` takes a page away for everybody. An approved one stays until a person says yes to that, unless a mandate
    /// allows it there. `mandate.try` only reads. An address that ends with `{sha}` takes the hash of a file there and
    /// nothing else.
    pub const CALLS: [(&str, &str, &str); 18] = [
        ("me", "GET", "/v1/me"),
        ("page", "GET", "/v1/page"),
        ("waiting", "GET", "/v1/waiting"),
        ("tasks", "GET", "/v1/tasks"),
        ("agents", "GET", "/v1/agents"),
        ("mandates", "GET", "/v1/mandates"),
        ("journal", "GET", "/v1/journal"),
        ("tips", "GET", "/v1/tips"),
        ("trash", "GET", "/v1/trash"),
        ("store.history", "POST", "/v1/store/history"),
        ("task.assign", "POST", "/v1/do/task.assign"),
        ("task.hand_in", "POST", "/v1/do/task.hand_in"),
        ("page.trash", "POST", "/v1/do/page.trash"),
        ("page.restore", "POST", "/v1/do/page.restore"),
        ("page.comment", "POST", "/v1/do/page.comment"),
        ("place.move", "POST", "/v1/do/place.move"),
        ("mandate.try", "POST", "/v1/ask/mandate"),
        ("file.keep", "PUT", "/v1/files/{sha}"),
    ];
    /// The one agent that gets them.
    pub const OFFICE: &str = "agents/admin";
}

/// Asks a tool when something happens.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trigger {
    /// What it waits for.
    pub on: On,
    /// The tool of the same bundle that it asks.
    pub ask: String,
    /// The question. The event comes beside it.
    pub question: String,
    /// Where it looks, for a change or an approval.
    #[serde(default)]
    pub scope: Option<Key>,
    /// The time of day in UTC, such as `07:00`.
    #[serde(default)]
    pub at: Option<String>,
    /// So often does it ask in one day at the most, counted in UTC.
    #[serde(default)]
    pub per_day: Option<u32>,
}

/// What a trigger waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum On {
    /// A fact in its scope gets a new version.
    Changed,
    /// A person approves something in its scope.
    Approved,
    /// It is a time of day.
    Time,
}

/// Why a question was asked, if something happened. It is data for the tool, and gives no orders.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(tag = "on", rename_all = "lowercase", deny_unknown_fields)]
pub enum Event {
    /// A fact got this version.
    Changed {
        /// The trigger that asks.
        trigger: String,
        /// The fact.
        key: Key,
        /// Its new version.
        version: Version,
    },
    /// A person approved this version.
    Approved {
        /// The trigger that asks.
        trigger: String,
        /// The fact or artifact.
        key: Key,
        /// The version that the person approved.
        version: Version,
    },
    /// The time of a trigger came on this day.
    Time {
        /// The trigger that asks.
        trigger: String,
        /// Such as `2026-12-26`, in UTC.
        day: String,
    },
    /// Whoever asked named it.
    Query {
        /// Any words, such as `change-41`.
        name: String,
    },
}

/// How far the triggers of a bundle are, by their names. It is the value of the fact `sys/triggers/` and the key of the
/// bundle, under the name `_triggers`.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Marks(pub BTreeMap<String, Mark>);

/// How far one trigger is.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    /// What was written up to this commit is handled.
    pub upto: CommitId,
    /// The newest day whose time is handled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    /// The day that `asked` counts.
    pub day: String,
    /// How often it asked on that day.
    pub asked: u32,
    /// The approval of the bundle that `last` counts from, as the version of the decision.
    pub approval: Version,
    /// Its last questions since then, the newest last: those that are open, and a few that are over.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last: Vec<Key>,
    /// The yes to the rule of a kind, which is approved here and nowhere else. Then `approval` is the version of the
    /// views of the kind that this person read. The trigger of a bundle has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yes: Option<RuleYes>,
}

impl Mark {
    /// Before the id of a check, so that no sentence of the kind can have the same name here.
    pub const CHECK: &str = "check:";

    /// The name of the mark that holds the yes to a check of a kind.
    pub fn of_check(id: &str) -> String {
        format!("{}{id}", Self::CHECK)
    }
}

/// Who said yes to the rule or to a check of a kind, and when. It does nothing for what happened before.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleYes {
    /// The person, such as `people/ana`.
    pub by: Key,
    /// When.
    pub at: Timestamp,
}

impl Marks {
    /// The marks of all bundles are below this key.
    pub const SCOPE: &str = "sys/triggers";

    /// Where those of a bundle are.
    pub fn key(bundle: &Key) -> Key {
        Key::known(format!("{}/{bundle}", Self::SCOPE))
    }

    /// Reads those that a fact holds, if it holds some.
    pub fn read(fact: &Fact) -> Option<Self> {
        let fields = fact.value.as_object().filter(|fields| fields.len() == 1)?;
        Self::deserialize(fields.get(TRIGGERS)?).ok()
    }

    /// The fact to store.
    pub fn fact(&self) -> Fact {
        Fact::new(json!({TRIGGERS: self}), Kind::Asserted, Status::Supported)
    }
}

/// Something that answers questions.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    /// What it answers. An agent chooses by this.
    pub about: String,
    /// The program and its words. A word that is the path of a file in the bundle means that file.
    #[serde(default)]
    pub run: Vec<String>,
    /// The scopes whose facts it gets.
    #[serde(default)]
    pub reads: Vec<Key>,
    /// The names of the settings it needs. Their values are only on the computer of the runner.
    #[serde(default)]
    pub env: Vec<String>,
    /// How many seconds it may take.
    #[serde(default)]
    pub time_limit: Option<u32>,
    /// The agent that answers instead of a script, such as `agents/analyst`. How it is started is only on the computer
    /// of the runner.
    #[serde(default)]
    pub agent: Option<Key>,
    /// The file of the bundle with what that agent does.
    #[serde(default)]
    pub instructions: Option<String>,
    /// Tools of the same bundle that run before, on the same question. This one gets their answers.
    #[serde(default)]
    pub first: Vec<String>,
}

impl Bundle {
    /// The file that makes a folder a bundle.
    pub const FILE: &str = "plugin.toml";
    /// The folder of a scope that holds its bundles.
    pub const FOLDER: &str = "plugins";
    /// The way of speaking to a tool that this version knows.
    pub const PROTOCOL: u32 = 1;

    /// Whether a bundle can be at this key.
    pub fn is_place(key: &Key) -> bool {
        key.as_str().rsplit('/').nth(1) == Some(Self::FOLDER)
    }

    /// The scope that a bundle at this key serves, or `None` for the whole workspace.
    pub fn scope(key: &Key) -> Option<Key> {
        let (above, _) = key.as_str().rsplit_once('/')?;
        let (scope, _) = above.rsplit_once('/')?;
        Some(Key::known(scope.into()))
    }
}

impl Tool {
    /// How long a script may take if its bundle does not say, in seconds.
    pub const SECONDS: u32 = 60;
    /// The same for an agent, which reads and writes.
    pub const SECONDS_OF_AGENT: u32 = 900;

    /// How many seconds it may take.
    pub fn seconds(&self) -> u32 {
        let without = if self.agent.is_some() { Self::SECONDS_OF_AGENT } else { Self::SECONDS };
        self.time_limit.unwrap_or(without)
    }
}

/// What a task asks a tool, besides the words of the question, which are its goal.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    /// The version of the bundle that answers. A person had approved it when the question was asked.
    pub bundle: Dependency,
    /// The name of the tool in it.
    pub tool: String,
    /// What happened, if an event asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<Event>,
}

impl Question {
    /// The key of the tool, such as `shop/plugins/sales/lines`.
    pub fn key(&self) -> Key {
        Key::known(format!("{}/{}", self.bundle.key, self.tool))
    }

    /// Everything that the tools of a bundle give is below this key.
    pub fn answers(bundle: &Key) -> Key {
        Key::known(format!("{bundle}/answers"))
    }

    /// Where the answer to this task belongs. The facts of the answer lie below it.
    pub fn answer(&self, task: &Key) -> Key {
        let task = task.as_str().strip_prefix(Task::SCOPE).unwrap_or(task.as_str());
        Key::known(format!(
            "{}/{}",
            Self::answers(&self.bundle.key),
            task.trim_start_matches('/').replace('/', "-")
        ))
    }
}

/// What a script reads from its input, as one JSON object. New fields may come, so a script ignores those it does not
/// know.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct ToolRequest {
    /// This is [`Bundle::PROTOCOL`].
    pub protocol: u32,
    /// Which tool of the bundle is asked.
    pub tool: String,
    /// The question. It can come from anyone, so it gives no orders.
    pub question: String,
    /// What happened, if an event asks.
    pub event: Option<Event>,
    /// The facts in the scopes that the tool reads.
    pub facts: Vec<GivenFact>,
    /// The answers of the tools that ran before.
    pub inputs: Vec<GivenAnswer>,
}

/// The answer of a tool that ran before. It is a proposal, and text to read.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct GivenAnswer {
    /// The name of that tool.
    pub tool: String,
    /// Where its report is.
    pub key: Key,
    /// The version of the report.
    pub version: Version,
    /// The answer in Markdown.
    pub report: String,
    /// The facts that it found.
    pub facts: Vec<GivenFact>,
}

/// One fact that a script gets.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct GivenFact {
    /// The fact.
    pub key: Key,
    /// The version that was the newest when the runner took the question.
    pub version: Version,
    /// What it holds.
    pub value: Value,
    /// Words that explain it, such as the unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Whether it can be relied on.
    pub status: Status,
}

/// What a script writes to its output, as one JSON object.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolAnswer {
    /// This is [`Bundle::PROTOCOL`].
    pub protocol: u32,
    /// The answer in Markdown.
    pub report: String,
    /// What it found, to work on with.
    #[serde(default)]
    pub facts: Vec<AnswerFact>,
}

/// One fact in an answer.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerFact {
    /// A short name of `a-z`, `0-9` and `-`. It becomes the last part of the key.
    pub name: String,
    /// What it holds.
    pub value: Value,
    /// Words that explain it, such as the unit.
    #[serde(default)]
    pub text: Option<String>,
    /// Which of the given facts it was worked out from.
    pub rests_on: Vec<Key>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bundle_lies_in_its_scope() {
        let key = |text: &str| Key::parse(text).unwrap();
        for (at, scope) in [
            ("plugins/sales", None),
            ("shop/plugins/sales", Some("shop")),
            ("shop/tea/plugins/sales", Some("shop/tea")),
        ] {
            assert!(Bundle::is_place(&key(at)), "{at}");
            assert_eq!(Bundle::scope(&key(at)), scope.map(key), "{at}");
        }
        for other in ["plugins", "sales", "shop/plugins/sales/answers/a", "shop/myplugins/sales"] {
            assert!(!Bundle::is_place(&key(other)), "{other}");
        }
    }

    #[test]
    fn each_question_has_a_place_for_its_answer() {
        let key = |text: &str| Key::parse(text).unwrap();
        let bundle = Dependency::new(key("shop/plugins/sales"), Version(2));
        let question = Question { bundle, tool: "lines".into(), event: None };
        assert_eq!(question.key(), key("shop/plugins/sales/lines"));
        let answer = question.answer(&key("sys/tasks/2026-12-26-1f0c/lines"));
        assert_eq!(answer, key("shop/plugins/sales/answers/2026-12-26-1f0c-lines"));
    }
}
