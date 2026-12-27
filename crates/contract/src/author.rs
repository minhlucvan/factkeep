use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::StoreError;

/// How many characters each name of an [`Author`] may have.
pub const MAX_NAME: usize = 200;

/// Who wrote a commit, as far as they said. It helps to trace a change and proves nothing: never decide what
/// someone may see or approve from it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, JsonSchema, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Author {
    /// The program that wrote, such as `claude-code` or `nightly-import`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// The model it used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The conversation or run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// The person who wrote, or for whom the agent worked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
}

impl Author {
    /// Each name with what it is, in a fixed order.
    pub fn names(&self) -> [(&'static str, Option<&str>); 4] {
        [
            ("agent", self.agent.as_deref()),
            ("model", self.model.as_deref()),
            ("session", self.session.as_deref()),
            ("person", self.person.as_deref()),
        ]
    }

    /// Whether nothing is known.
    pub fn is_empty(&self) -> bool {
        self.names().iter().all(|(_, name)| name.is_none())
    }

    /// Refuses names that no store may accept. Every store calls this before it stores anything.
    pub fn check(&self) -> Result<(), StoreError> {
        match self.names().into_iter().find(|(_, name)| name.is_some_and(|name| !Self::fits(name))) {
            Some((what, _)) => Err(StoreError::WrongName(what.into())),
            None => Ok(()),
        }
    }

    /// Whether a text can be a name. A line break could pass for another line where a store writes it down.
    pub fn fits(name: &str) -> bool {
        !name.is_empty()
            && name.trim() == name
            && name.chars().count() <= MAX_NAME
            && !name.chars().any(char::is_control)
    }
}
