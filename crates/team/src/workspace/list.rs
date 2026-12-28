use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Cite, Drafted, Key, Version};
use serde::{Deserialize, Serialize};

use super::Aside;
use crate::files::Hash;
use crate::shapes::Held;

/// What a folder holds, and at which versions. It is kept in the folder as `.factkeep.task.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct List {
    /// The claim.
    pub held: Held,
    /// Where the task came from.
    pub from: From,
    /// Whether everything was brought. Until then nothing can be pushed.
    pub whole: bool,
    /// Whether the task was finished from here.
    #[serde(default)]
    pub finished: bool,
    /// The task in words, for the agent.
    pub task: OnDisk,
    /// The pages that apply to its scope, in one file, if there are any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<OnDisk>,
    /// The tips that came with it, in one file, if there are any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tips: Option<OnDisk>,
    /// What the agent does, if the task is a question to a tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<OnDisk>,
    /// That question.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<OnDisk>,
    /// What came with the start of a run, if the task is a step of one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_outside: Option<OnDisk>,
    /// What came with the task.
    pub inputs: Vec<Entry>,
    /// The agent that works, if it is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<Entry>,
    /// What was pushed from `outputs/`.
    #[serde(default)]
    pub outputs: Vec<Entry>,
    /// Files of an earlier claim that go when they were not changed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub going: Vec<OnDisk>,
    /// Versions of others that wait until someone has looked at them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asides: Vec<Aside>,
    /// The newest version of others that was looked at.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub looked_at: BTreeMap<Key, Version>,
    /// The drafts of the task that no person has put anywhere, each by the place where it should stand. The files here
    /// have the name of the place, and the store knows the draft.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub drafts: BTreeMap<Key, Key>,
    /// The changes to facts and the new tasks that were sent, each by the hash of its JSON.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub told: BTreeSet<Hash>,
    /// A push without an answer so far.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sending: Option<Sending>,
}

impl List {
    /// Notes the drafts of a task or of a push.
    pub(super) fn know(&mut self, drafts: &[Drafted]) {
        let open = drafts.iter().filter(|draft| draft.stands.is_none() && !draft.went_back);
        self.drafts.extend(open.map(|draft| (draft.place.clone(), draft.key.clone())));
    }

    /// The key under which the store knows what has this name here.
    pub(super) fn known_as(&self, key: Key) -> Key {
        self.drafts.get(&key).cloned().unwrap_or(key)
    }

    /// The files that lie beside the task, for the agent to read.
    pub(super) fn beside(&self) -> impl Iterator<Item = &OnDisk> {
        [&self.pages, &self.tips, &self.instructions, &self.question, &self.from_outside]
            .into_iter()
            .flatten()
    }
}

/// Where a task came from, and which running copy holds it. Whoever works in the folder goes on as that copy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct From {
    /// The address of the store or the server.
    pub store: String,
    /// The running copy that claimed the task.
    pub instance: String,
    /// The agent that claimed it with the login of this computer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<Key>,
}

/// A file of this folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OnDisk {
    /// Where it is, from the top of the folder.
    pub path: String,
    /// What it held.
    pub sha256: Hash,
    /// How many bytes.
    pub size: u64,
    /// What it held for an earlier claim. A file that still does is replaced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<Hash>,
}

/// A fact or artifact in this folder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// Which.
    pub key: Key,
    /// At which version.
    pub version: Version,
    /// Its file, or its folder.
    pub path: String,
    /// What it is.
    pub kind: Is,
    /// What a person calls it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// What it cites, as it came.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cites: Vec<Cite>,
    /// Its files.
    pub files: Vec<OnDisk>,
}

/// What an entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Is {
    /// A fact, only to read.
    Fact,
    /// An artifact of one file.
    File,
    /// An artifact of several files.
    Folder,
}

/// What a push sent. It is noted before, so that a push whose answer was lost is not made twice.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sending {
    /// The artifacts, with the versions they get.
    pub entries: Vec<Entry>,
    /// The changes to facts and the new tasks.
    pub told: BTreeSet<Hash>,
    /// Whether it ends the task.
    pub done: bool,
}
