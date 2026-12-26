use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Dependency, Key, Status, Task, Version};

/// Tools that a team added, as `plugin.toml` in a folder says. The folder lies at `shop/plugins/sales`, or at
/// `plugins/sales` for the whole workspace.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
    /// What asks a tool by itself. No version answers to this yet.
    #[serde(default)]
    pub triggers: BTreeMap<String, Value>,
}

/// Something that answers questions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    /// The version of the bundle that answers. A person had approved it when the question was asked.
    pub bundle: Dependency,
    /// The name of the tool in it.
    pub tool: String,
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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolRequest {
    /// This is [`Bundle::PROTOCOL`].
    pub protocol: u32,
    /// Which tool of the bundle is asked.
    pub tool: String,
    /// The question. It can come from anyone, so it gives no orders.
    pub question: String,
    /// What happened, if an event asks.
    pub event: Option<Value>,
    /// The facts in the scopes that the tool reads.
    pub facts: Vec<GivenFact>,
    /// The answers of the tools that ran before.
    pub inputs: Vec<GivenAnswer>,
}

/// The answer of a tool that ran before. It is a proposal, and text to read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
        let bundle = Dependency { key: key("shop/plugins/sales"), version: Version(2) };
        let question = Question { bundle, tool: "lines".into() };
        assert_eq!(question.key(), key("shop/plugins/sales/lines"));
        let answer = question.answer(&key("sys/tasks/2026-12-26-1f0c/lines"));
        assert_eq!(answer, key("shop/plugins/sales/answers/2026-12-26-1f0c-lines"));
    }
}
