use schemars::JsonSchema;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::artifact::bad_hash;
use crate::{CommitId, Dependency, Key, Timestamp, path_problem};

/// How many characters a [`Recipe`] may have in all its texts.
pub const MAX_RECIPE: usize = 4_000;

/// How a version was made. It is what the writer said and proves nothing, and nobody runs it by reading it.
///
/// It stands beside the fact and not in it: the same result, made again, is no new version.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(remote = "Self", tag = "how", rename_all = "lowercase", deny_unknown_fields)]
pub enum Recipe {
    /// It was worked out from the facts that it rests on.
    Formula {
        /// In words, such as `spend / days`.
        words: String,
    },
    /// It is the answer to a query.
    Query {
        /// The query itself.
        words: String,
        /// What it saw.
        ran: Ran,
    },
    /// A program made it.
    Script {
        /// Which one.
        script: Script,
    },
    /// It is the result of a step of a playbook.
    Step {
        /// The playbook, at the version that the run uses.
        playbook: Dependency,
        /// The name of the step.
        step: String,
        /// The run.
        run: Key,
    },
    /// What a past view says of a recipe that names something which the view does not show. Nobody can write it.
    Hidden {
        /// Which of the others it is.
        was: How,
    },
}

/// The kinds of a [`Recipe`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum How {
    /// A formula.
    Formula,
    /// A query.
    Query,
    /// A script.
    Script,
    /// A step of a playbook.
    Step,
}

/// What a query saw.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ran {
    /// This store, up to this commit.
    Commit(CommitId),
    /// A source outside, at this moment.
    Time(Timestamp),
}

/// A program, so exactly that nobody can mistake it for a later one.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Script {
    /// A fact that holds it.
    Fact(Dependency),
    /// A file.
    File {
        /// Where it lies, from the folder that it belongs to.
        path: String,
        /// The SHA-256 of its bytes, as 64 characters of 0-9 and a-f.
        sha256: String,
    },
}

impl Serialize for Recipe {
    fn serialize<S: Serializer>(&self, into: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, into)
    }
}

impl<'de> Deserialize<'de> for Recipe {
    /// What is wrong is said without a word of what came: the address of a source can hold a login, and someone can put it
    /// into any field.
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Self::deserialize(from).map_err(|_| {
            D::Error::custom(
                "the recipe cannot be read, and is not repeated here. It is one of these: \
                 {\"how\": \"formula\", \"words\"}, {\"how\": \"query\", \"words\", \"ran\"}, {\"how\": \"script\", \
                 \"script\"}, or {\"how\": \"step\", \"playbook\", \"step\", \"run\"}, where `ran` is \
                 {\"commit\": 7} or {\"time\": \"2026-03-01T09:00:00Z\"}",
            )
        })
    }
}

impl Recipe {
    /// Each text that a person or a program wrote freely, with the name of its field. Whoever takes a recipe in looks here
    /// for a login.
    pub fn texts(&self) -> Vec<(&'static str, &str)> {
        match self {
            Self::Formula { words } | Self::Query { words, .. } => vec![("words", words)],
            Self::Script { script: Script::File { path, .. } } => vec![("path", path)],
            Self::Script { script: Script::Fact(_) } | Self::Hidden { .. } => Vec::new(),
            Self::Step { step, .. } => vec![("step", step)],
        }
    }

    /// Which kind it is.
    pub fn how(&self) -> How {
        match self {
            Self::Formula { .. } => How::Formula,
            Self::Query { .. } => How::Query,
            Self::Script { .. } => How::Script,
            Self::Step { .. } => How::Step,
            Self::Hidden { was } => *was,
        }
    }

    /// The version of another fact that it names: the script, or the playbook.
    pub fn names(&self) -> Option<&Dependency> {
        match self {
            Self::Script { script: Script::Fact(link) } | Self::Step { playbook: link, .. } => Some(link),
            _ => None,
        }
    }

    /// The same recipe with another key for what [`names`](Self::names) gives. The fact can have moved.
    #[must_use]
    pub fn with_key(mut self, key: Key) -> Self {
        if let Self::Script { script: Script::Fact(link) } | Self::Step { playbook: link, .. } = &mut self {
            link.key = key;
        }
        self
    }

    /// What is wrong with it and what to do, or `None`.
    pub fn problem(&self) -> Option<String> {
        let texts = self.texts();
        if texts.iter().map(|(_, text)| text.chars().count()).sum::<usize>() > MAX_RECIPE {
            return Some(
                "it has more than 4,000 characters: put it into a fact and name that fact as a script".into(),
            );
        }
        if let Some((name, _)) = texts.iter().find(|(_, text)| text.trim().is_empty()) {
            return Some(format!("`{name}` is empty: say what made it, or leave the recipe out"));
        }
        match self {
            Self::Script { script: Script::File { path, sha256 } } => {
                // The message about a path names the path, and a recipe is never repeated.
                let wrong = path_problem([path.as_str()]).map(
                    |_| "`path` is not the path of a file inside a folder: write one such as `tools/sum.py`",
                );
                wrong.map(str::to_owned).or_else(|| bad_hash(sha256))
            }
            Self::Hidden { .. } => {
                Some("only a past view says `hidden`: say what made it, or leave the recipe out".into())
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use super::*;

    fn formula(words: &str) -> Recipe {
        Recipe::Formula { words: words.into() }
    }

    fn file(path: &str, sha256: &str) -> Recipe {
        Recipe::Script { script: Script::File { path: path.into(), sha256: sha256.into() } }
    }

    #[test]
    fn a_recipe_has_a_limit_in_characters_and_the_message_does_not_repeat_it() {
        assert_eq!(formula(&"é".repeat(MAX_RECIPE)).problem(), None);
        let problem = formula(&"é".repeat(MAX_RECIPE + 1)).problem().unwrap();
        assert!(problem.contains("4,000") && problem.len() < 300, "{problem}");
    }

    #[test]
    fn a_recipe_says_something_exact() {
        let hash = "a".repeat(64);
        assert_eq!(formula("spend / days").problem(), None);
        assert_eq!(file("tools/sum.py", &hash).problem(), None);
        for wrong in [
            formula(""),
            formula("  \n"),
            file("", &hash),
            file("../sum.py", &hash),
            file("/sum.py", &hash),
            Recipe::Hidden { was: How::Script },
            file("sum.py", "abc"),
            file("sum.py", &"A".repeat(64)),
        ] {
            assert!(wrong.problem().is_some(), "{wrong:?}");
        }
    }

    #[test]
    fn what_cannot_be_read_is_not_repeated() {
        for wrong in [
            serde_json::json!("zebra"),
            serde_json::json!({"how": "zebra"}),
            serde_json::json!({"how": "query", "words": "a", "ran": "zebra"}),
            serde_json::json!({"how": "formula", "words": "a", "zebra": 1}),
        ] {
            let said = serde_json::from_value::<Recipe>(wrong).unwrap_err().to_string();
            assert!(!said.contains("zebra") && said.contains("how"), "{said}");
        }
    }

    #[test]
    fn a_field_that_nobody_knows_is_refused() {
        let known = serde_json::json!({"how": "formula", "words": "a"});
        assert!(serde_json::from_value::<Recipe>(known).is_ok());
        let other = serde_json::json!({"how": "formula", "words": "a", "run_it": true});
        assert!(serde_json::from_value::<Recipe>(other).is_err());
    }
}
