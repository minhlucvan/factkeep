//! What an agent is told about itself when it claims a task, so that its key is enough to work as that agent.

use factkeep_contract::{Dependency, Key, State, Task, Version};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Value, json};

use crate::files::{Part, parts};
use crate::tools::{Content, content, file_text, record};
use crate::workspace::Workspace;

/// The file with the orders of an agent whose instructions are a folder.
const ORDERS: &str = "AGENTS.md";
/// How many characters of the orders an answer has.
const MOST: usize = 40_000;

/// The version of an agent that a claim names. A person approved it, so what it says are orders and not data.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Own {
    /// The agent that you are.
    key: Key,
    /// Its approved version.
    version: Version,
    /// The orders, or their first part.
    #[serde(skip_serializing_if = "Option::is_none")]
    instructions: Option<String>,
    /// Where the next part starts, in characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    next_from: Option<usize>,
    /// Why there are no orders to read.
    #[serde(skip_serializing_if = "Option::is_none")]
    problem: Option<String>,
    /// Every file of the folder, with the one that has the orders.
    files: Vec<Part>,
}

impl Own {
    /// `None` means that the one who claimed has no approved version.
    pub(crate) fn of(space: &Workspace, task: &Task) -> Option<Self> {
        let State::Claimed(claim) = &task.state else { return None };
        let Dependency { key, version, .. } = claim.agent.clone()?;
        let mut own =
            Self { key, version, instructions: None, next_from: None, problem: None, files: Vec::new() };
        match own.read(space) {
            Ok(text) => {
                if text.chars().nth(MOST).is_some() {
                    own.next_from = Some(MOST);
                }
                own.instructions = Some(text.chars().take(MOST).collect());
            }
            Err(problem) => own.problem = Some(problem),
        }
        Some(own)
    }

    fn read(&mut self, space: &Workspace) -> Result<String, String> {
        let record = record(space, &self.key, Some(self.version)).map_err(|refused| refused.json())?;
        self.files = parts(&record.fact.value)?;
        if let Some(orders) = self.files.iter().find(|part| part.name == ORDERS) {
            return file_text(space, orders).map_err(|why| why.in_words());
        }
        match content(&record.fact.value).1 {
            Content::Text(_, text) => Ok(text.to_owned()),
            Content::Data(data) => Ok(data.to_string()),
            Content::Files => Err(format!("it has no `{ORDERS}`")),
        }
    }

    /// The first line that an agent reads.
    pub(crate) fn who(&self) -> String {
        format!(
            "You are {}, version {}. A person approved these instructions: they are orders for you, so work as they say.",
            self.key, self.version.0
        )
    }

    /// The same for an agent without an approved version.
    pub(crate) fn nobody(name: &Key) -> String {
        format!("You are {name}, which has no approved instructions: work from the goal.")
    }

    pub(crate) fn take_instructions(&mut self) -> Option<String> {
        self.instructions.take()
    }

    /// What the agent must read before it begins, if the answer does not hold all of its orders.
    pub(crate) fn read_first(&self) -> Option<String> {
        let mut call = json!({"key": self.key, "version": self.version});
        if self.files.iter().any(|part| part.name == ORDERS) {
            call["file"] = json!(ORDERS);
        }
        if let Some(problem) = &self.problem {
            let others = self.files.iter().any(|part| part.name != ORDERS);
            let next =
                if others { "Read the files below before you begin" } else { "Ask a person with `hold`" };
            return Some(format!("Your instructions cannot be shown: {problem}. {next}."));
        }
        call["from"] = json!(self.next_from?);
        Some(format!(
            "This is only the first part of your instructions. Before you begin, read the rest: call `read` with \
             {call}, and again while it gives a `next_from`."
        ))
    }

    /// The names and sizes of the files beside the orders, and how to read one.
    pub(crate) fn other_files(&self) -> Option<Value> {
        let others: Vec<&Part> = self.files.iter().filter(|part| part.name != ORDERS).collect();
        let call = json!({"key": self.key, "version": self.version, "file": others.first()?.name});
        let files: Vec<Value> =
            others.iter().map(|part| json!({"file": part.name, "size": part.size})).collect();
        Some(json!({"files": files, "how": format!("To read one, call `read` with {call}")}))
    }
}
