//! Questions under a page, the members of a team, and what happened there.

use factkeep_contract::{
    Asks, CommitId, Dependency, Face, FactId, Key, PageAnswer, Seat, Stands, Timestamp, Version,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Happened, Held, Judged, MandateDay, Sampled, Stage, TryDid, WaitsForMe};

/// Asks an agent something under a page. Needs `work`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskPage {
    /// The page, at the version that was read.
    pub page: Dependency,
    /// The agent that answers. Nobody else gets the question.
    #[serde(rename = "for")]
    pub agent: Key,
    /// The question.
    pub question: String,
}

/// Tells that a round of the program that keeps a folder outside in step has ended. Only the login that the rule names may
/// say so.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FolderRound {
    /// The rule of the folder, such as `sys/folders/shop`.
    pub folder: Key,
    /// The version of the rule that the round went by. It must be the one that counts.
    pub rule: Version,
    /// The commit up to which the round had read the space.
    pub upto: CommitId,
    /// Where the pages stood at `upto` that are not the same as their file, and those that the round itself made since.
    /// At most 1,000. What names no page is left out.
    #[serde(default)]
    pub apart: Vec<Key>,
    /// Where the pages stand whose files have the approved text while a newer one has no yes. Not those in `apart`. All
    /// three lists together name at most 1,000.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kept_back: Vec<Key>,
    /// Where the pages stand whose files have a text that nobody approved, because a person typed it there.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_approved: Vec<Key>,
    /// Whether there are more than fit into the lists. Then no page of this folder says whether it is in step.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cut: bool,
}

/// The task of a question that was asked.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct AskedPage {
    /// Its key.
    pub question: Key,
}

/// Answers a question under a page, and ends its task. It is all that an agent may write that only sees.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reply {
    /// The claim of the question.
    pub held: Held,
    /// The words, in Markdown.
    pub text: String,
    /// The pages that the answer rests on, at the versions that were read.
    #[serde(default)]
    pub rests_on: Vec<Dependency>,
}

/// Asks for what stands under a page.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnderAsk {
    /// The page.
    pub page: Key,
}

/// The questions under a page, without those that were closed, the newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Under {
    /// At most 100.
    pub questions: Vec<UnderPage>,
    /// How many there are.
    pub total: usize,
    /// The newest version of the page. An answer about an older one says so.
    pub newest: Option<Version>,
}

/// One question under a page.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct UnderPage {
    /// The task.
    pub question: Key,
    /// Its version. Name it when you do something with the answer.
    pub version: Version,
    /// The version of the page that it is about.
    pub about: Version,
    /// The words of the person.
    pub text: String,
    /// Who asked.
    pub asked_by: String,
    /// When.
    pub asked_at: Timestamp,
    /// The agent that answers.
    #[serde(rename = "for")]
    pub agent: Key,
    /// When that agent last asked the server for anything. Only a server knows this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heard_at: Option<Timestamp>,
    /// Whether that is more than 26 hours ago, so that the question may wait for long.
    #[serde(default)]
    pub quiet: bool,
    /// How far it is.
    pub stage: Stage,
    /// The answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<PageAnswer>,
    /// The tasks that a person made of the answer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub work: Vec<Key>,
}

/// Puts an answer into its page: a new version by the person who does it, which names the agent and rests on what the
/// answer rested on. Needs `work`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keep {
    /// The question.
    pub question: Key,
    /// Its version.
    pub saw: Version,
    /// The version of the page that was read.
    pub page: Version,
    /// The whole new text of the page, with the answer where the person wants it.
    pub text: String,
}

/// Makes a task of an answer. It gets the page and the answer at their versions. Needs `work`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MakeWork {
    /// The question.
    pub question: Key,
    /// Its version.
    pub saw: Version,
    /// Who does it. Without a name, any agent may.
    #[serde(default, rename = "for")]
    pub agent: Option<Key>,
    /// What a person calls it.
    pub title: String,
    /// What to do, and what done looks like.
    pub goal: String,
    /// Whether a person must approve the result before it has passed.
    #[serde(default)]
    pub needs_yes: bool,
}

/// Takes a question away from under its page. It stays in the history. Needs `work`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseQuestion {
    /// The question.
    pub question: Key,
    /// Its version.
    pub saw: Version,
}

/// Says how an agent stands in the team, or takes the newest decision about that back. Needs `approve`.
///
/// Exactly one of `stands` and `undo` is there.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetMember {
    /// The agent.
    pub agent: Key,
    /// In the team, on trial, or out. A trial begins anew with this, and its count at zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stands: Option<Stands>,
    /// The version of the decision to take back, which is `decided` in the line of this agent. It must still be the newest
    /// one. The agent stands as before it, and a trial counts on from where it was. Before the first decision it was in
    /// the team.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undo: Option<Version>,
}

/// The agents of a team, by key.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct AgentList {
    /// Each agent that has a folder, a login or work.
    pub agents: Vec<AgentLine>,
}

/// One agent.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct AgentLine {
    /// Its key, such as `agents/writer`.
    pub agent: Key,
    /// The version of its folder that counts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<Version>,
    /// A newer version that waits for a person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<Version>,
    /// Its place, its tools and whether it needs a window, from the version that counts, or else from the one that
    /// waits.
    pub seat: Seat,
    /// What it is there for: the first sentence of its handbook, from the same version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job: Option<String>,
    /// The sign, the colour and the cover that a person chose for it. Only a server says this.
    #[serde(default, skip_serializing_if = "Face::is_plain")]
    pub look: Face,
    /// The program in whose window it works, as a person said it. Only a server says this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    /// The profile that it gets, as a key. Only a server says this, from its assignment or from Default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// What people call that profile. Only a server says this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_name: Option<String>,
    /// How it stands.
    pub stands: Stands,
    /// The version of the newest decision about that. Nothing if nobody decided yet: then it is in the team.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided: Option<Version>,
    /// How its results did since the trial began.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trial: Option<TrialCount>,
    /// When it last asked the server for anything. Only a server knows this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heard_at: Option<Timestamp>,
    /// Whether that is more than 26 hours ago.
    #[serde(default)]
    pub quiet: bool,
}

/// The results of an agent on trial.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TrialCount {
    /// How many to read in all.
    pub results: u32,
    /// How many a person approved.
    pub good: u32,
    /// How many a person sent back, and that have not been approved since.
    pub sent_back: u32,
    /// Whether as many as wanted are good, so that a person decides now: into the team, more, or out.
    pub decide: bool,
}

/// What a person has to look at. All of it is worked out, and nothing here is a message that is stored.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Today {
    /// What needs the yes of this person, the oldest first, at most 50. Empty for someone who may not say yes.
    pub yes: Vec<NeedsYes>,
    /// How many there are.
    pub yes_total: usize,
    /// What a mandate covers and left to a person, each with the reason, the oldest first, at most 50. These come before
    /// all others, and are not among them. Empty for someone who may not say yes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stopped: Vec<NeedsYes>,
    /// How many there are.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub stopped_total: usize,
    /// What each mandate accepted, one line for each that did something lately, is paused or ends soon.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mandates: Vec<MandateDay>,
    /// Some accepted changes to look at afterwards, the newest first, at most 50. Nothing waits for that.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sample: Vec<Sampled>,
    /// How many there are.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub sample_total: usize,
    /// The approved pages that only this person changed since they approved them, the oldest first, at most 50. They
    /// ask for nothing, and are not among the others.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own: Vec<NeedsYes>,
    /// How many there are.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub own_total: usize,
    /// The work that waits for this person, the oldest first, at most 50.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mine: Vec<WaitsForMe>,
    /// How many there are.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub mine_total: usize,
    /// What agents ask, the oldest first, at most 50.
    pub questions: Vec<super::Line>,
    /// How many there are.
    pub questions_total: usize,
    /// The open threads in which someone named this person and they have said nothing since, the oldest first, at most
    /// 50.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mentions: Vec<super::Mentioned>,
    /// How many there are.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub mentions_total: usize,
    /// What would wait for this person if they had not put it aside, by the day on which it comes back, at most 50. It is
    /// not among the others and not counted there.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aside: Vec<super::Aside>,
    /// How many there are.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub aside_total: usize,
    /// The briefs of this person whose pages wait for them, the newest first, at most 20.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub briefs: Vec<super::BriefShown>,
    /// What others changed since this person last looked, the newest first, at most 100.
    pub news: Vec<News>,
    /// How many there are.
    pub news_total: usize,
    /// Up to where this looked. Give it to `seen` when the person has looked.
    pub upto: factkeep_contract::CommitId,
}

/// Something that needs a yes.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct NeedsYes {
    /// What it is.
    pub kind: Wants,
    /// What to approve.
    #[serde(flatten)]
    pub what: Dependency,
    /// What a person calls it.
    pub title: String,
    /// Who made this version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// When.
    pub at: Timestamp,
    /// The task that waits for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<Key>,
    /// Where a yes puts it, if it is a draft and the person chooses no other place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<Key>,
    /// The rule of the folder outside, if this version came from there. Then who wrote it only carried it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<Key>,
    /// Whether this version moved it to the trash, or asks for that.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trashed: bool,
    /// What someone wants for the page, which has not happened yet. A yes does it, and a no needs no reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asks: Option<Asks>,
    /// Why a mandate that covers it did not accept it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// The sentences of the checks of a kind that wait. A person says yes to each on the page of the kind.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<String>,
    /// How many steps it has, if it is a plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<usize>,
    /// How many of its questions have no answer yet, if it is a plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub questions: Option<usize>,
}

/// Why something needs a yes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wants {
    /// The result of a task that needs one.
    Result,
    /// The folder of an agent, with its handbook.
    Agent,
    /// The rule of a folder outside.
    Folder,
    /// A playbook.
    Playbook,
    /// An approved page that changed.
    Page,
    /// A page that all agents work by, and that nobody decided on: in the handbook, in the policies, or `how-we-work`.
    Rule,
    /// The steps that were read from a page.
    Steps,
    /// The plan of a task. A yes to it is given with `plan.start`.
    Plan,
    /// A mandate, which lets changes count ahead of time.
    Mandate,
    /// A change that a mandate covers and did not accept.
    Stopped,
    /// Other words that an agent tried, with all results that a person wants to read.
    Suggestion,
    /// Checks of a kind that nobody said yes to as they are now.
    Check,
}

/// Something new.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum News {
    /// A page that someone else made or changed.
    Page {
        /// The page.
        page: Dependency,
        /// What a person calls it.
        title: String,
        /// Who.
        by: Option<String>,
        /// When.
        at: Timestamp,
        /// Whether this version moved it to the trash.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        trashed: bool,
        /// What this version only asks for.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        asks: Option<Asks>,
    },
    /// Many pages that came from one folder outside. They are one line.
    Folder {
        /// The rule of the folder.
        folder: Key,
        /// How many pages.
        pages: usize,
        /// When the last one came.
        at: Timestamp,
        /// How many of them were here before and changed.
        #[serde(default, skip_serializing_if = "is_zero")]
        changed: usize,
        /// How many of them were moved to the trash.
        #[serde(default, skip_serializing_if = "is_zero")]
        trashed: usize,
    },
    /// An answer to a question of this person.
    Answer {
        /// The question.
        question: Key,
        /// The page that it stands under.
        page: Dependency,
        /// Who answered.
        by: String,
        /// When.
        at: Timestamp,
    },
    /// The newest thing that someone else did in work that follows a page. Each work is one line.
    Work {
        /// The run.
        run: Key,
        /// The page of the work.
        page: Dependency,
        /// What people call it, such as "Release 14".
        title: String,
        /// The step in a few words, if it is about one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        doing: Option<String>,
        /// What it was, who did it and when.
        #[serde(flatten)]
        happened: Happened,
    },
}

fn is_zero(count: &usize) -> bool {
    *count == 0
}

/// What a person has seen. A server keeps it for each person, and it is no fact.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeenBy {
    /// Everything up to here.
    pub upto: factkeep_contract::CommitId,
    /// Single pages, up to a later commit. A page is named by the address of its id, or by its key if it has none.
    pub pages: std::collections::BTreeMap<Key, factkeep_contract::CommitId>,
    /// What they put aside, by the key that it had then.
    pub aside: std::collections::BTreeMap<Key, super::PutAside>,
    /// The day for which they took a task of theirs.
    pub days: std::collections::BTreeMap<Key, String>,
}

/// Says that a person has looked. It is kept for this person alone, and is no fact.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeenAsk {
    /// Everything up to here, as [`Today::upto`] says.
    pub upto: factkeep_contract::CommitId,
    /// Only this page. Without it and without `id`, all.
    #[serde(default)]
    pub page: Option<Key>,
    /// The same, by what the page is, wherever it stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
}

/// How far a new space is. It is worked out from what is stored. What each agent needs stands in its own line.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Beginning {
    /// Whether the space got its admin less than 14 days ago. Later nobody needs to be led, and the rest is empty.
    pub is_new: bool,
    /// The folders that someone suggested, by key.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub folders: Vec<FolderSoFar>,
}

/// A folder outside, on its way into a space.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct FolderSoFar {
    /// Its rule, such as `sys/folders/shop`.
    pub key: Key,
    /// Whether a person approved a version of the rule.
    pub approved: bool,
    /// How many of its pages are here, without those in the trash.
    pub pages: usize,
}

/// Asks for a part of the journal.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct JournalAsk {
    /// Only what this name did, such as `agents/writer`.
    pub by: Option<String>,
    /// Only what came before this, as [`Journal::next`] says.
    pub before: Option<String>,
    /// How many, 1 to 200. Without it, 50.
    pub limit: Option<usize>,
}

/// Who did what, the newest first. It is worked out from versions, tasks and decisions, so nobody can write it.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Journal {
    /// The entries.
    pub entries: Vec<JournalEntry>,
    /// Give this as `before` for the next page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// One thing that someone did.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct JournalEntry {
    /// When.
    pub at: Timestamp,
    /// Who.
    pub by: String,
    /// What it was.
    pub act: Did,
    /// What a person calls it: the title of the task, the page or the tip.
    pub title: String,
    /// The words, if there are some: the note, the answer, the question or the reason.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub words: String,
    /// The pages that it is about.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<Dependency>,
    /// The rule of the folder outside that all these pages came from in one round, such as `sys/folders/shop`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<Key>,
    /// The task, if it was work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<Key>,
    /// The page that it is a question about, if the work was an answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub under: Option<Key>,
    /// What a person said, if it is a decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judged: Option<Judged>,
    /// Whether it moved all these pages to the trash.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trashed: bool,
    /// What it only asked for about all these pages. None of them went anywhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asks: Option<Asks>,
    /// What an agent tries, if it is about that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<Key>,
    /// What someone did with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tried: Option<TryDid>,
    /// Whether it wrote these versions of the pages, and did not only say something about them. This is for the server,
    /// which tells what changed in them.
    #[serde(skip)]
    pub wrote: bool,
}

/// What kind of thing someone did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Did {
    /// Finished work, answered, changed a page or decided.
    Did,
    /// Wrote down what it learned.
    Learned,
    /// Asked a person.
    NotSure,
}
