//! What a team remembers of its store, so that a question does not read every task.
//!
//! It only suggests. Whatever is written names the versions it was built on, so an old index never does harm.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use factkeep_app::Grip;
use factkeep_contract::{
    Act, Address, Artifact, Asks, Author, Body, Bundle, Changed, Closed, CommitId, Dependency, Drafted,
    FactId, HandIn, Holder, Key, Lock, Mandate, Marks, Member, Message, Plan, Planned, Playbook, Question,
    Record, Review, Ruling, Run, Sees, State, StepOf, Suggestion, Tally, Task, Timestamp, Tip, Unreadable,
    Version, is_today, is_views,
};
pub(crate) use factkeep_core::by_a_person;
use factkeep_core::{
    Approval, MOST_DEPTH, Outcome, Turn, Verdicts, came_to_power, holds, needs_a_yes, outcome, pages,
    that_stand, turn, verdicts, waits_for_a_yes,
};

use crate::asking::is_agent;
use crate::day::came_from;
use crate::following::drafts_under;
use crate::mandates::Given;
use crate::members::{Handbook, agents_in, is_an_agent};
use crate::placing::is_draft;
use crate::querying::folder_of;
use crate::shapes::{BoardLine, Line, Stage, StepAt, TaskIs, Who};
use crate::steps::{noes, with_noes};

mod day;
mod following;
pub(crate) use following::{Signer, Touched};
mod mandates;
mod messages;
pub(crate) mod names;
mod plans;
mod runs;
mod standing;
mod suggestions;
pub(crate) mod talks;

use names::Names;
pub(crate) use suggestions::TryAt;

/// How many tasks a chain shows in each direction.
const MOST_IN_CHAIN: usize = 500;
const REVIEWS: &str = "sys/reviews/";
/// Why a task waits whose handbook page is gone.
pub(crate) const FOLLOWS_NOTHING: &str =
    "the page that it follows was thrown away: choose another one for it, or none";
/// Why a task waits whose own page is gone.
const ORDER_AWAY: &str = "its page was thrown away: bring it back from the trash, or drop the work";
/// Why a task from a plan waits.
const PLAN_AWAY: &str =
    "the plan that it comes from was thrown away: bring it back from the trash, or drop the job";
/// Why a job waits whose plan nobody approved.
pub(crate) const OWN_PLAN_AWAY: &str =
    "its plan was thrown away before a person said yes: bring it back from the trash, or drop the job";
/// For so long do the tasks that an agent asks for count as following from what it worked on.
const FOLLOWS: u64 = 24 * 3_600_000;

/// Whether this was within a day. If a clock was wrong once, the future is no better than the past.
pub(crate) fn is_lately(at: Timestamp, now: Timestamp) -> bool {
    at.as_millis().abs_diff(now.as_millis()) <= FOLLOWS
}

/// When a task was asked for, and its place in the request. The first is the oldest.
type Age = (Timestamp, u32, Key);
/// The same with the newest request first. Inside a request the first task is still the first.
type Newest = (Reverse<Timestamp>, u32, Key);

/// A task without its words, which can be long.
pub(crate) struct Entry {
    version: Version,
    pub title: String,
    pub agent: Option<Key>,
    pub scope: Option<Key>,
    /// As it was asked. The place of the answer follows from it.
    pub question: Option<Box<Question>>,
    /// The bundle that it asks, where that stands now.
    pub bundle: Option<Dependency>,
    pub step: Option<Box<StepOf>>,
    /// The page that it is a question about, until someone closes it.
    under: Option<Dependency>,
    /// Whether it is such a question, also after that.
    pub is_under: bool,
    pub asked_by: String,
    pub asked_at: Timestamp,
    number: u32,
    parent: Option<Key>,
    depth: u32,
    pub after: Vec<Key>,
    inputs: Vec<Key>,
    /// Every input that it ever named, also after it is over, so that a canvas or page still sees it.
    all_inputs: Vec<Key>,
    locks: Vec<Key>,
    tries: u32,
    state: State,
    pub changed_at: Timestamp,
    pub held_by: Vec<Holder>,
    /// The tips that its work used.
    used: Vec<Dependency>,
    /// What it gave, if it used a tip, is a step of a run or needs a yes.
    outputs: Vec<Dependency>,
    /// The results that it had to give, if it ended without them, and the words with which it did.
    missing: Vec<Key>,
    note: String,
    /// Whether a person must approve all that it gave. A step says so itself.
    needs_yes: bool,
    /// How often a person refused what it gave.
    noes: usize,
    /// If it is a question under a page that was answered and stands there: the page, who answered, when, and in which
    /// commit.
    answered: Option<(Dependency, String, Timestamp, CommitId)>,
    /// The drafts that no person has put anywhere.
    drafts: Vec<Drafted>,
    /// What it is a question about, if someone closed it.
    was_under: Option<Key>,
    /// What it gave, if `outputs` does not hold it.
    made: Vec<Dependency>,
    /// The page where it stands, its own page, its last day, and what people did with it by hand.
    pub by_hand: Option<Box<ByHand>>,
    /// If it belongs to a brief.
    brief: Option<BriefPart>,
    /// Whether its work asked for other tasks.
    has_led_on: bool,
    /// What a person said about its plan, if it is a job.
    pub job: Option<Box<Plan>>,
    /// The step of a plan that it is, or that it is a part of.
    pub planned: Option<Box<Planned>>,
    /// Whether a person still writes its page.
    writing: bool,
    /// The page that is its order, at the version that whoever claimed it last goes by.
    order: Option<Dependency>,
    /// Whether that page is no order yet, because nobody wrote there or handed it over.
    only_opened: bool,
    /// The page that it follows.
    pub follows: Option<Key>,
    /// How many questions of an agent wait for an answer.
    asks: usize,
}

/// Which part of a brief a task is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BriefPart {
    /// It suggests the pages, and is known as the brief.
    Suggests,
    Writes,
    /// A person reads the drafts.
    Reads,
}

/// What only a task has that a person placed, dated, opened, began or changed. Most have none of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ByHand {
    pub page: Option<Key>,
    on_no_page: bool,
    pub own_page: Option<Key>,
    pub until: Option<String>,
    pub begun: Option<Closed>,
    changed: Option<Closed>,
    by_words: Option<Version>,
}

/// An artifact without what it holds. Tips are none.
struct Page {
    version: Version,
    commit: CommitId,
    at: Timestamp,
    by: Option<String>,
    title: String,
    /// The first sentence of its text, if it has one.
    about: Option<String>,
    /// The folder outside whose file this version holds.
    folder: Option<Key>,
    /// The folder outside that has a file for this page, also if someone changed the page here since.
    file_of: Option<Key>,
    /// What it is, wherever it stands.
    id: Option<FactId>,
    /// Whether it is in the trash.
    trashed: bool,
    /// What someone wants for it.
    asks: Option<Asks>,
}

impl Entry {
    pub fn state(&self) -> &State {
        &self.state
    }

    /// The places that it is about. Whoever may not know of one of them does not hear of the task.
    pub fn places(&self) -> impl Iterator<Item = &Key> {
        let hand = self.by_hand.as_deref();
        let pages = hand.into_iter().flat_map(|hand| hand.page.iter().chain(&hand.own_page));
        let under = self.under.iter().map(|page| &page.key).chain(&self.was_under);
        // Whoever may not read a plan does not hear of its tasks.
        let plan = self.planned.iter().map(|planned| &planned.plan.key);
        self.scope.iter().chain(pages).chain(under).chain(plan)
    }

    /// The page where it stands: the one that a person chose, or that of its scope.
    pub fn stands_on(&self) -> Option<&Key> {
        match self.by_hand.as_deref() {
            Some(ByHand { page: Some(page), .. }) => Some(page),
            Some(ByHand { on_no_page: true, .. }) => None,
            _ => self.scope.as_ref(),
        }
    }

    fn needs_a_yes(&self) -> Vec<Dependency> {
        needs_a_yes(self.step.as_deref(), self.needs_yes, &self.outputs)
    }

    /// What a decision about it can concern this task for.
    fn promised(&self) -> impl Iterator<Item = &Key> {
        let gave = self.outputs.iter().filter(|_| self.needs_yes).map(|output| &output.key);
        self.step.iter().flat_map(|step| &step.gives).chain(gave)
    }

    /// Whether it names one of these addresses.
    fn names(&self, left: &BTreeSet<Key>) -> bool {
        let links =
            self.used.iter().chain(&self.outputs).chain(&self.made).chain(&self.under).chain(&self.bundle);
        let links = links.chain(self.answered.iter().map(|(page, ..)| page)).map(|link| &link.key);
        let step = self.step.iter().flat_map(|step| step.gives.iter().chain(&step.reads));
        let stays = self.step.iter().flat_map(|step| &step.stays).map(|stays| &stays.key);
        let earlier = self.step.iter().flat_map(|step| &step.earlier).map(|link| &link.key);
        let hand = self.by_hand.as_deref();
        let hand = hand.into_iter().flat_map(|hand| hand.page.iter().chain(&hand.own_page));
        let keys =
            self.inputs.iter().chain(&self.locks).chain(&self.missing).chain(&self.was_under).chain(hand);
        let job = self
            .job
            .iter()
            .flat_map(|plan| plan.page.iter().chain(plan.approved.as_ref().map(|yes| &yes.page.key)));
        let planned = self.planned.iter();
        let planned = planned.flat_map(|planned| planned.places.iter().chain([&planned.plan.key]));
        links
            .chain(step)
            .chain(stays)
            .chain(earlier)
            .chain(keys)
            .chain(job)
            .chain(planned)
            .chain(&self.follows)
            .any(|key| left.contains(key))
    }
}

/// The newest decision about a fact.
struct Decision {
    version: Version,
    commit: CommitId,
    /// The version it is about, if a person made it.
    about: Option<Version>,
    /// Whether that person approved it.
    approves: bool,
    /// Who that was.
    by: Option<String>,
    at: Timestamp,
}

/// The newest version of a fact or an artifact that a person has yet to accept.
struct Draft {
    version: Version,
    commit: CommitId,
    at: Timestamp,
    by: Option<String>,
    artifact: bool,
}

/// The newest answer of a mandate about a fact.
struct Ruled {
    version: Version,
    /// The version of the fact that it is about.
    about: Option<Version>,
    at: Timestamp,
    ruling: Ruling,
}

#[derive(Default)]
pub(crate) struct Index {
    pub upto: CommitId,
    /// Where the pages stand that moved. All that is kept here names them there.
    pub names: Names,
    /// The addresses that pages left since the tasks and runs were last led on.
    just_left: BTreeSet<Key>,
    /// In boxes, because the table has room for more than there are.
    tasks: HashMap<Key, Box<Entry>>,
    /// Every task, the newest request first.
    all: BTreeSet<Newest>,
    /// The tasks that are not over, the oldest first.
    live: BTreeSet<Age>,
    /// The tasks that come after a task, or that its work asked for.
    below: HashMap<Key, BTreeSet<Age>>,
    asked_by: HashMap<String, BTreeSet<Newest>>,
    /// The questions that stand under a page.
    under: HashMap<Key, BTreeSet<Newest>>,
    /// The tasks that each name has claimed, the oldest first, also if the time of the claim is over.
    claimed_by: HashMap<String, BTreeSet<Age>>,
    /// What each name worked on, when, and in which instance.
    worked: HashMap<String, BTreeSet<(Timestamp, Key, String)>>,
    locks: HashMap<Key, Lock>,
    /// The task that gave the newest version of a fact, for those that a task gave.
    made: HashMap<Key, (Version, Key)>,
    /// The pages that tasks were opened as, each with its task.
    opened: HashMap<Key, Key>,
    /// The pages that hold a plan, each with its job.
    plans: HashMap<Key, Key>,
    /// The drafts that a fact rests on or cites, for the facts that do.
    rests_on_drafts: HashMap<Key, BTreeSet<Key>>,
    pages: HashMap<Key, Page>,
    pages_by_age: BTreeSet<(CommitId, Key)>,
    drafts: HashMap<Key, Draft>,
    drafts_by_age: BTreeSet<(CommitId, Key)>,
    /// The newest decision about each fact. An older one can be about another version.
    decided: HashMap<Key, Decision>,
    /// The newest answer of a mandate about each fact.
    ruled: HashMap<Key, Ruled>,
    /// What a person gave as a mandate, when it and its newest decision had these versions.
    mandates: BTreeMap<Key, (Seen, Option<Arc<Given>>)>,
    /// Whether people corrected a version, when the fact and its newest decision had these versions.
    corrected: HashMap<Dependency, (Seen, bool)>,
    /// What the older decisions say about a draft, for the versions of the draft and of the decision at that time.
    looked_up: HashMap<Key, (Version, Version, bool)>,
    /// Whether only the person who approved a page changed it since, and wrote its newest version. For the versions of
    /// the page and of the decision at that time.
    own: HashMap<Key, (Version, Version, bool)>,
    /// Whether the newest version of a plan has the same words as the approved one, for these two versions.
    same_plan: HashMap<Key, (Version, Version, bool)>,
    /// When a page came, as far as it was looked up: the last commit without it, and the first with it that is known.
    came: HashMap<Key, (Option<CommitId>, Option<CommitId>)>,
    /// The newest version of each fact, and below `sys` only of the rules of folders and of drafts.
    versions: HashMap<Key, Version>,
    /// What lies where tips are, whatever it holds.
    books: BTreeSet<Key>,
    /// The same for bundles of tools.
    bundles: BTreeSet<Key>,
    /// What lies where mandates are, and whether its newest version is a folder. Else it only groups others.
    suggested: BTreeMap<Key, bool>,
    /// The tasks that used a tip, in any version.
    uses: HashMap<Key, BTreeSet<Key>>,
    /// What was read about a tip, or about a result of a task that used one, when it and its newest decision had
    /// these versions.
    read: HashMap<Key, (Seen, Known)>,
    /// What was found out about an agent when it and its newest decision had these versions.
    approved: HashMap<Key, (Seen, Approval)>,
    unreadable: HashMap<Key, String>,
    /// The runs, by key. The day is in it, so they are in the order in which they started.
    runs: BTreeMap<Key, Run>,
    /// The commit that last wrote a run or one of its tasks.
    last_in_run: HashMap<Key, CommitId>,
    /// The tasks of each run, the oldest first.
    steps: HashMap<Key, BTreeSet<Age>>,
    /// The artifacts that rest on each key, and the keys that each artifact rests on.
    resting: HashMap<Key, BTreeSet<Key>>,
    rests: HashMap<Key, Vec<Key>>,
    /// The steps that promise each artifact, and the tasks that gave it and need a yes.
    promised: HashMap<Key, BTreeSet<Key>>,
    /// What lies where playbooks are, whatever it holds.
    playbooks: BTreeSet<Key>,
    /// What a person decided about each agent.
    members: HashMap<Key, (Version, Member)>,
    /// What the folder of an agent says, when it and its newest decision had these versions.
    handbooks: HashMap<Key, (Seen, Handbook)>,
    /// Who keeps a folder outside in step, or did, when its rule and its newest decision had these versions.
    keepers: HashMap<Key, (Seen, BTreeSet<String>)>,
    /// What agents try, each with the page as it was named.
    tries: HashMap<Key, (Dependency, TryAt)>,
    /// What was said about pages, by the key of each comment.
    talks: BTreeMap<Key, talks::Talk>,
    /// What lies there and is no whole suggestion, with what is wrong.
    broken_tries: HashMap<Key, String>,
    /// What was said to agents with a harness, without the words.
    messages: BTreeMap<Key, Message>,
}

/// The newest version of a fact, and of the decision about it.
pub(crate) type Seen = (Option<Version>, Option<Version>);

/// What a person said about each version of a fact, and which of its versions are tips, the oldest first, with who
/// wrote each.
#[derive(Clone, Default)]
pub(crate) struct Known {
    pub said: Verdicts,
    pub books: Arc<Vec<(Version, Option<String>, Tip)>>,
    /// When each version was written, and what people decided about which version and when, the oldest first.
    written: BTreeMap<Version, Timestamp>,
    decided: Vec<(Version, Timestamp)>,
}

impl Known {
    pub fn new(versions: &[Record], decisions: &[Record]) -> Self {
        let book = |record: &Record| {
            let tip = Tip::read(&record.fact)?.ok()?;
            Some((record.version, name(record.by.clone()), tip))
        };
        let books = Arc::new(versions.iter().filter_map(book).collect());
        let written = versions.iter().map(|record| (record.version, record.recorded_at)).collect();
        let newest = versions.last();
        let decided = newest.map(|newest| that_stand(decisions, newest, by_a_person)).unwrap_or_default();
        let decided = decided.iter().map(|(decision, _, version)| (*version, decision.recorded_at)).collect();
        Self { said: verdicts(versions, decisions, by_a_person), books, written, decided }
    }
}

impl Index {
    /// Takes in what changed after `from`. News for another moment than this one are left alone.
    pub fn follow(&mut self, from: CommitId, news: Changed) {
        if from != self.upto {
            return;
        }
        self.take_all(news.records);
        for bad in &news.unreadable {
            self.forget(&bad.key);
        }
        self.damaged(&news.unreadable);
        self.upto = news.upto;
    }

    /// Takes in the newest versions of these facts.
    pub fn take_all(&mut self, records: Vec<Record>) {
        // First of all where each page stands, because the tasks and decisions among them name the pages.
        for record in &records {
            for address in self.names.learn(record) {
                self.leave(&address, &record.key);
                self.just_left.insert(address.key);
            }
        }
        for record in records {
            self.take(record);
        }
    }

    /// The tasks and runs that name an address which a page left since the last time. They must be read again, because
    /// what is kept here does not tell all that they said.
    pub fn behind(&mut self) -> BTreeSet<Key> {
        let left = std::mem::take(&mut self.just_left);
        if left.is_empty() {
            return BTreeSet::new();
        }
        let tasks = self.tasks.iter().filter(|(_, entry)| entry.names(&left)).map(|(key, _)| key);
        let names =
            |run: &Run| run.works_on.values().chain([&run.playbook.key]).any(|key| left.contains(key));
        let runs = self.runs.iter().filter(|(_, run)| names(run)).map(|(key, _)| key);
        tasks.chain(runs).cloned().collect()
    }

    /// A page went from here to where it stands now. What is known of it by its versions alone goes along.
    fn leave(&mut self, address: &Address, now: &Key) {
        // Whether a yes counts can depend on when the page came to its place.
        for key in [&address.key, now] {
            self.forget_judged(key);
        }
        let Address { key, version: last, .. } = address;
        if key == now {
            return;
        }
        if Review::comments_on(key).is_some() {
            self.talks.remove(key);
            return;
        }
        if let Some(of) = Ruling::about(key) {
            if self.ruled.get(&of).is_some_and(|ruled| ruled.version <= *last) {
                self.ruled.remove(&of);
            }
            return;
        }
        if let Some(of) = Review::decides(key) {
            if self.decided.get(&of).is_some_and(|decision| decision.version <= *last) {
                self.decided.remove(&of);
            }
            return;
        }
        // The task that made it is read again, and then tells it of the address of now.
        if self.made.get(key).is_some_and(|(version, _)| version <= last) {
            self.made.remove(key);
        }
        // Another page can stand here already. Its versions are later ones.
        if self.versions.get(key).is_none_or(|version| version > last) {
            return;
        }
        self.forget(key);
        self.versions.remove(key);
        for places in [&mut self.books, &mut self.bundles, &mut self.playbooks] {
            places.remove(key);
        }
        self.suggested.remove(key);
        if let Some(came) = self.came.remove(key) {
            self.came.insert(now.clone(), came);
        }
    }

    fn forget_judged(&mut self, key: &Key) {
        self.looked_up.remove(key);
        self.same_plan.remove(key);
        self.own.remove(key);
        self.read.remove(key);
        self.approved.remove(key);
        self.handbooks.remove(key);
        self.mandates.remove(key);
    }

    /// The task with each page where it stands now, given the commit that wrote this version of it.
    pub fn task_now(&self, task: Task, commit: CommitId) -> Task {
        self.names.task(task, commit)
    }

    /// Where the page stands that was at this address, if it left and nothing stands there now.
    pub fn went(&self, key: &Key) -> Option<&Key> {
        if self.versions.contains_key(key) { None } else { self.names.went(key).map(|page| &page.key) }
    }

    /// The same key, or where the page went that left it, for whoever may read only some pages. Any other counts as if it
    /// had never been there, whether it stands there now or left it too.
    pub fn place_among(&self, key: &Key, may: impl Fn(&FactId) -> bool) -> Key {
        if self.id(key).is_some_and(&may) {
            return key.clone();
        }
        self.names.went_among(key, may).map_or(key, |page| &page.key).clone()
    }

    /// Where the answer to this question stands.
    pub fn answer_to(&self, task: &Key) -> Option<Key> {
        let question = self.entry(task)?.question.as_ref()?;
        Some(self.place_now(&question.answer(task)))
    }

    /// The same key, or where the page went that left it.
    pub fn place_now(&self, key: &Key) -> Key {
        self.went(key).unwrap_or(key).clone()
    }

    /// Takes in the newest version of a fact. Where it stands is known.
    fn take(&mut self, record: Record) {
        self.forget(&record.key);
        if is_below(&record.key, Task::SCOPE) {
            if let Some(task) = Task::read(&record.fact) {
                self.take_task(record, task);
            }
        } else if is_below(&record.key, Lock::SCOPE) {
            if let Some(lock) = Lock::read(&record.fact) {
                self.locks.insert(record.key, lock);
            }
        } else if Review::is_review_key(&record.key) {
            match Ruling::about(&record.key) {
                Some(of) => self.take_ruling(of, &record),
                None if Review::comments_on(&record.key).is_some() => self.take_talk(&record),
                None => self.take_decision(&record),
            }
        } else if is_below(&record.key, Run::SCOPE) {
            if let Some(run) = Run::read(&record.fact) {
                self.wrote_in_run(&record.key, record.commit);
                self.runs.insert(record.key, self.names.run(run, record.commit));
            }
        } else if is_below(&record.key, Member::SCOPE) {
            let agent = record.key.as_str().strip_prefix("sys/").and_then(|name| Key::parse(name).ok());
            if let (Some(agent), Some(member)) = (agent, Member::read(&record.fact)) {
                self.members.insert(agent, (record.version, member));
            }
        } else if is_below(&record.key, Message::SCOPE) {
            self.take_message(&record);
        } else if is_below(&record.key, Suggestion::SCOPE) {
            self.take_try(record);
        } else if ![Marks::SCOPE, Tally::SCOPE, HandIn::SCOPE]
            .iter()
            .any(|place| is_below(&record.key, place))
        {
            self.take_fact(record);
        }
    }

    pub fn entry(&self, key: &Key) -> Option<&Entry> {
        self.tasks.get(key).map(|entry| &**entry)
    }

    /// A new version can be something else, so nothing of the old one may stay.
    fn forget(&mut self, key: &Key) {
        if let Some(old) = self.rests.remove(key) {
            for source in old {
                if let Some(resting) = self.resting.get_mut(&source) {
                    resting.remove(key);
                }
            }
        }
        self.unreadable.remove(key);
        self.rests_on_drafts.remove(key);
        self.locks.remove(key);
        self.runs.remove(key);
        self.messages.remove(key);
        self.tries.remove(key);
        self.broken_tries.remove(key);
        if let Some(page) = self.pages.remove(key) {
            self.pages_by_age.remove(&(page.commit, key.clone()));
        }
        if let Some(draft) = self.drafts.remove(key) {
            self.drafts_by_age.remove(&(draft.commit, key.clone()));
        }
        let Some(entry) = self.tasks.remove(key) else { return };
        if let Some(own) = entry.by_hand.as_ref().and_then(|hand| hand.own_page.as_ref())
            && self.opened.get(own) == Some(key)
        {
            self.opened.remove(own);
        }
        if let Some(page) = entry.job.as_ref().and_then(|plan| plan.page.as_ref())
            && self.plans.get(page) == Some(key)
        {
            self.plans.remove(page);
        }
        let age = (entry.asked_at, entry.number, key.clone());
        let newest = (Reverse(entry.asked_at), entry.number, key.clone());
        self.live.remove(&age);
        if let State::Claimed(claim) = &entry.state
            && let Some(claimed) = self.claimed_by.get_mut(&claim.by)
        {
            claimed.remove(&age);
        }
        self.all.remove(&newest);
        for above in entry.after.iter().chain(&entry.parent) {
            if let Some(below) = self.below.get_mut(above) {
                below.remove(&age);
            }
        }
        if let Some(asked) = self.asked_by.get_mut(&entry.asked_by) {
            asked.remove(&newest);
        }
        if let Some(under) = entry.under.as_ref().and_then(|page| self.under.get_mut(&page.key)) {
            under.remove(&newest);
        }
        if let Some(steps) = entry.step.as_ref().and_then(|step| self.steps.get_mut(&step.run)) {
            steps.remove(&age);
        }
        for artifact in entry.promised() {
            if let Some(promised) = self.promised.get_mut(artifact) {
                promised.remove(key);
            }
        }
        for used in &entry.used {
            if let Some(tasks) = self.uses.get_mut(&used.key) {
                tasks.remove(key);
            }
        }
        for Holder { by, instance, at } in entry.held_by {
            if let Some(worked) = self.worked.get_mut(&by) {
                worked.remove(&(at, key.clone(), instance));
            }
        }
    }

    fn take_task(&mut self, record: Record, task: Task) {
        let Record { key, version, recorded_at, commit, .. } = record;
        let task = self.task_now(task, commit);
        let age = (task.asked_at, task.number, key.clone());
        let newest = (Reverse(task.asked_at), task.number, key.clone());
        let over = matches!(task.state, State::Done | State::Dropped(_));
        if !over {
            self.live.insert(age.clone());
        }
        if let State::Claimed(claim) = &task.state {
            self.claimed_by.entry(claim.by.clone()).or_default().insert(age.clone());
        }
        for above in task.after.iter().chain(&task.parent) {
            self.below.entry(above.clone()).or_default().insert(age.clone());
        }
        self.asked_by.entry(task.asked_by.clone()).or_default().insert(newest.clone());
        let (is_under, noes) = (task.under.is_some(), noes(&task));
        let missing: Vec<Key> = match task.state {
            State::Done => task.missing().cloned().collect(),
            _ => Vec::new(),
        };
        let was_under = task.under.as_ref().filter(|under| under.closed.is_some());
        let was_under = was_under.map(|under| under.page.key.clone());
        let under = task.under.filter(|under| under.closed.is_none());
        let answered = under.as_ref().and_then(|under| {
            let answer = under.answer.as_ref()?;
            Some((under.page.clone(), answer.by.clone(), answer.at, commit))
        });
        let under = under.map(|under| under.page);
        if let Some(page) = &under {
            self.under.entry(page.key.clone()).or_default().insert(newest.clone());
        }
        self.all.insert(newest);
        for Holder { by, instance, at } in &task.held_by {
            let worked = self.worked.entry(by.clone()).or_default();
            worked.insert((*at, key.clone(), instance.clone()));
        }
        if let Some(step) = &task.step {
            self.steps.entry(step.run.clone()).or_default().insert(age.clone());
            self.wrote_in_run(&step.run, commit);
        }
        for used in &task.tips.used {
            self.uses.entry(used.key.clone()).or_default().insert(key.clone());
        }
        for output in task.outputs.iter().chain(&task.tips.learned) {
            let made = self.made.entry(output.key.clone()).or_insert((output.version, key.clone()));
            if made.0 < output.version {
                *made = (output.version, key.clone());
            }
        }
        let is_asked_for = !task.tips.used.is_empty() || task.step.is_some() || task.needs_yes;
        let all_inputs: Vec<Key> = task.inputs.iter().map(|input| input.key.clone()).collect();
        let by_hand = ByHand {
            page: task.page,
            on_no_page: task.on_no_page,
            own_page: task.own_page,
            until: task.until,
            begun: task.begun,
            changed: task.changed,
            by_words: task.by_words,
        };
        let (outputs, made) =
            if is_asked_for { (task.outputs, Vec::new()) } else { (Vec::new(), task.outputs) };
        let is_for_a_person = task.agent.as_ref().is_some_and(|name| is_below(name, "people"));
        let brief = task.brief.map(|brief| match brief.from {
            None => BriefPart::Suggests,
            Some(_) if is_for_a_person => BriefPart::Reads,
            Some(_) => BriefPart::Writes,
        });
        let entry = Entry {
            brief,
            has_led_on: task.asked > 0,
            job: task.plan.map(Box::new),
            planned: task.planned.map(Box::new),
            writing: task.writing,
            only_opened: task.order.as_ref().is_some_and(|order| order.only_opened),
            order: task.order.map(|order| order.page),
            follows: task.follows.map(|follows| follows.page),
            asks: if matches!(task.state, State::Waiting(_)) { task.questions.len() } else { 0 },
            by_hand: (by_hand != ByHand::default()).then(|| Box::new(by_hand)),
            was_under,
            made,
            note: if missing.is_empty() { String::new() } else { task.note },
            missing,
            noes,
            answered,
            drafts: task.drafts.into_iter().filter(|draft| draft.stands.is_none()).collect(),
            needs_yes: task.needs_yes,
            outputs,
            used: task.tips.used,
            version,
            title: task.title,
            agent: task.agent,
            scope: task.scope,
            bundle: task.question.as_ref().map(|question| self.names.link(&question.bundle)),
            question: task.question.map(Box::new),
            step: task.step.map(Box::new),
            under,
            is_under,
            asked_by: task.asked_by,
            asked_at: task.asked_at,
            number: task.number,
            parent: task.parent,
            depth: task.depth,
            after: task.after,
            // Only a task that can still start is held up by an input.
            inputs: if over { Vec::new() } else { task.inputs.into_iter().map(|input| input.key).collect() },
            all_inputs,
            locks: task.locks,
            tries: task.tries,
            state: task.state,
            changed_at: recorded_at,
            held_by: task.held_by,
        };
        if let Some(own) = entry.by_hand.as_ref().and_then(|hand| hand.own_page.clone()) {
            self.opened.insert(own, key.clone());
        }
        if let Some(page) = entry.job.as_ref().and_then(|plan| plan.page.clone()) {
            self.plans.insert(page, key.clone());
        }
        for artifact in entry.promised() {
            self.promised.entry(artifact.clone()).or_default().insert(key.clone());
        }
        self.tasks.insert(key, Box::new(entry));
    }

    fn wrote_in_run(&mut self, run: &Key, commit: CommitId) {
        let last = self.last_in_run.entry(run.clone()).or_default();
        *last = commit.max(*last);
    }

    fn take_decision(&mut self, record: &Record) {
        let of = record.key.as_str().strip_prefix(REVIEWS).and_then(|rest| rest.strip_suffix("/decision"));
        let Some(of) = of.and_then(|of| Key::parse(of).ok()) else { return };
        let counts = by_a_person(record) && decides(record);
        let about =
            self.names.about(&of, &record.fact.rests_on).filter(|_| counts).map(|about| about.version);
        let said = Review::read(&record.fact).and_then(Result::ok);
        // What stands after a decision was taken back is what that says. Nobody said it with this one.
        let taken = said.as_ref().filter(|said| said.act == Act::TakeBack);
        let about = taken.map_or(about, |said| said.left.filter(|_| counts));
        let approves =
            counts && said.as_ref().is_some_and(|said| said.act == Act::Approve || said.left.is_some());
        let by = record.by.person.clone().filter(|_| taken.is_none());
        let (version, commit, at) = (record.version, record.commit, record.recorded_at);
        self.decided.insert(of, Decision { version, commit, about, approves, by, at });
    }

    fn take_fact(&mut self, record: Record) {
        let Record { key, id, version, commit, recorded_at: at, fact, by, .. } = record;
        self.versions.insert(key.clone(), version);
        let drafts = drafts_under(&fact);
        if !drafts.is_empty() {
            self.rests_on_drafts.insert(key.clone(), drafts);
        }
        // The Today of a person is for them alone: it waits for nobody, and it is news for nobody.
        if is_today(&key) {
            return;
        }
        if Tip::is_place(&key) {
            self.books.insert(key.clone());
        }
        if Bundle::is_place(&key) {
            self.bundles.insert(key.clone());
        }
        if Mandate::is_place(&key) {
            self.suggested.insert(key.clone(), folder_of(&fact.value).is_some());
        }
        if Playbook::is_place(&key) {
            self.playbooks.insert(key.clone());
        }
        let read = Artifact::read(&fact);
        let artifact = read.is_some();
        let by = name(by);
        if let Some(Ok(read)) = read {
            let folder = came_from(&read);
            let file_of = read.from_file.map(|file| file.folder);
            let page = Page {
                version,
                commit,
                at,
                by: by.clone(),
                about: match &read.body {
                    Body::Markdown(text) => following::about(text),
                    _ => None,
                },
                title: read.title,
                folder,
                file_of,
                trashed: read.trashed,
                asks: read.asks,
                id,
            };
            // A draft stands only with its task, and how a collection is shown is no page. So neither is news.
            if !is_draft(&key) && !is_views(&key) {
                self.pages_by_age.insert((commit, key.clone()));
            }
            self.pages.insert(key.clone(), page);
            let sources: Vec<Key> = fact.rests_on.iter().map(|link| link.key.clone()).collect();
            for source in &sources {
                self.resting.entry(source.clone()).or_default().insert(key.clone());
            }
            if !sources.is_empty() {
                self.rests.insert(key.clone(), sources);
            }
        }
        if waits_for_a_yes(&fact) {
            self.drafts_by_age.insert((commit, key.clone()));
            self.drafts.insert(key, Draft { version, commit, at, by, artifact });
        }
    }

    /// What nobody could read the last time.
    pub fn unreadable(&self) -> BTreeSet<Key> {
        self.unreadable.keys().cloned().collect()
    }

    /// The same, with what is wrong.
    pub fn damages(&self) -> Vec<Unreadable> {
        let all = self.unreadable.iter();
        let mut all: Vec<_> =
            all.map(|(key, problem)| Unreadable::new(key.clone(), problem.clone())).collect();
        all.sort_by(|one, two| one.key.cmp(&two.key));
        all
    }

    /// Remembers what a reading found out, until it can be read.
    pub fn damaged(&mut self, bad: &[Unreadable]) {
        // What was handed in is named only to those who may read it, and never with its words.
        let bad = bad.iter().filter(|one| !is_below(&one.key, HandIn::SCOPE));
        self.unreadable.extend(bad.map(|one| (one.key.clone(), one.problem.clone())));
    }

    /// What of an unfinished task nobody can read.
    fn broken(&self, entry: &Entry) -> Option<String> {
        if self.unreadable.is_empty() {
            return None;
        }
        let locks = entry.locks.iter().map(Lock::key);
        // Of a page, an agent must know what a person decided too.
        let pages = entry.scope.iter().flat_map(pages).flat_map(|page| [Review::decision_key(&page), page]);
        let mut needed = entry.inputs.iter().chain(&entry.after).cloned().chain(locks).chain(pages);
        needed.find_map(|key| self.unreadable.get(&key).map(|problem| cannot_be_read(&key, problem)))
    }

    fn turn(&self, key: &Key, entry: &Entry, now: Timestamp) -> Turn {
        // Nobody takes it and nobody is asked about it, until a person hands it over.
        if entry.writing && entry.state == State::Open {
            return Turn::Blocked(Vec::new());
        }
        // Drafts are read before anyone says yes to them, so whoever reads them waits only until they are written.
        let reads = entry.waits_for_work_only();
        let state = |key| if reads { Some(&self.entry(key)?.state) } else { self.counts_as(key) };
        let before = entry.after.iter().map(|key| (key, state(key)));
        let locks = entry.locks.iter().map(|key| self.locks.get(&Lock::key(key)));
        match turn(key, &entry.state, entry.tries, before, locks, now) {
            Turn::Ready | Turn::Blocked(_) if let Some(why) = self.broken(entry) => Turn::Person(why),
            Turn::Blocked(_) if let Some(why) = self.stuck(entry) => Turn::Person(why),
            Turn::Ready if let Some(why) = self.lacks(entry) => Turn::Person(why.into()),
            Turn::Person(_) if self.plan_is_away(entry) => Turn::Person(OWN_PLAN_AWAY.into()),
            Turn::Person(why) => Turn::Person(with_noes(why, entry.noes)),
            Turn::Ready
                if let Some(why) =
                    self.no_one_takes(entry.step.as_deref(), entry.agent.as_ref(), entry.is_under) =>
            {
                Turn::Person(why)
            }
            turn => turn,
        }
    }

    /// What was thrown away that this work needs before anybody begins it. A person who does it by hand has begun.
    fn lacks(&self, entry: &Entry) -> Option<&'static str> {
        let has_begun = entry.by_hand.as_deref().is_some_and(|hand| hand.begun.is_some());
        let order = entry.order.as_ref().map(|order| &order.key);
        let plan = entry.planned.as_ref().map(|planned| &planned.plan.key);
        self.thrown_away(entry.follows.as_ref(), order, plan).filter(|_| !has_begun)
    }

    /// The same for a task as it was just read.
    pub fn task_lacks(&self, task: &Task) -> Option<&'static str> {
        let follows = task.follows.as_ref().map(|follows| &follows.page);
        let order = task.order.as_ref().map(|order| &order.page.key);
        let plan = task.planned.as_ref().map(|planned| &planned.plan.key);
        self.thrown_away(follows, order, plan)
    }

    fn thrown_away(
        &self,
        follows: Option<&Key>,
        order: Option<&Key>,
        plan: Option<&Key>,
    ) -> Option<&'static str> {
        if order.is_some_and(|page| self.is_trashed(page)) {
            Some(ORDER_AWAY)
        } else if plan.is_some_and(|page| self.is_trashed(page)) {
            Some(PLAN_AWAY)
        } else if follows.is_some_and(|page| self.is_gone(page)) {
            Some(FOLLOWS_NOTHING)
        } else {
            None
        }
    }

    pub fn line(&self, key: &Key, now: Timestamp) -> Option<BoardLine> {
        let entry = self.entry(key)?;
        let (stage, state, blocked_by) = match self.turn(key, entry, now) {
            Turn::Ready => (Stage::Ready, State::Open, Vec::new()),
            Turn::Blocked(first) => (Stage::Blocked, State::Open, first),
            Turn::Held => (Stage::Claimed, entry.state.clone(), Vec::new()),
            Turn::Person(why) => (Stage::Waiting, State::Waiting(why), Vec::new()),
            Turn::Over => (over(&entry.state), entry.state.clone(), Vec::new()),
        };
        let (is, decide) = (self.is(entry, stage), self.to_decide(entry));
        let is_away = |why: &str| [ORDER_AWAY, PLAN_AWAY, OWN_PLAN_AWAY, FOLLOWS_NOTHING].contains(&why);
        let thrown_away = matches!(&state, State::Waiting(why) if is_away(why));
        let hand = entry.by_hand.as_deref();
        let line = Line {
            is: Some(is),
            page: entry.stands_on().cloned(),
            own_page: hand.and_then(|hand| hand.own_page.clone()),
            held_by: entry.held_by.last().map(|last| last.by.clone()),
            until: hand.and_then(|hand| hand.until.clone()),
            begun: hand.and_then(|hand| hand.begun.clone()),
            changed: hand.and_then(|hand| hand.changed.clone()),
            by_words: hand.and_then(|hand| hand.by_words),
            made: entry.outputs.iter().chain(&entry.made).cloned().collect(),
            of_brief: entry.brief.is_some(),
            nobody_took: false,
            thrown_away,
            writing: entry.writing && is == TaskIs::ToDo,
            asks: entry.asks,
            key: key.clone(),
            version: entry.version,
            title: entry.title.clone(),
            agent: entry.agent.clone(),
            scope: entry.scope.clone(),
            question: entry.question.as_deref().cloned(),
            step: entry.step.as_ref().map(|step| StepAt { run: step.run.clone(), step: step.name.clone() }),
            asked_by: entry.asked_by.clone(),
            state,
            blocked_by,
            decide,
            not_for: self.barred(entry).into_keys().collect(),
            missing: entry.missing.clone(),
            note: entry.note.clone(),
            changed_at: entry.changed_at,
        };
        Some(BoardLine { stage, line })
    }

    /// Where a task stands for people, in one word.
    pub fn is(&self, entry: &Entry, stage: Stage) -> TaskIs {
        match stage {
            Stage::Claimed => TaskIs::InWork,
            Stage::Waiting => TaskIs::Waits,
            Stage::Done if !self.to_decide(entry).is_empty() => TaskIs::Waits,
            // Its pages wait for the person who asked. When they have chosen, it has asked for other work.
            Stage::Done if entry.brief == Some(BriefPart::Suggests) && !entry.has_led_on => TaskIs::Waits,
            Stage::Done => TaskIs::Done,
            Stage::Dropped => TaskIs::Dropped,
            Stage::Ready | Stage::Blocked => {
                let begun = entry.by_hand.as_deref().is_some_and(|hand| hand.begun.is_some());
                if begun { TaskIs::InWork } else { TaskIs::ToDo }
            }
        }
    }

    pub fn part_of_brief(&self, key: &Key) -> Option<BriefPart> {
        self.entry(key)?.brief
    }

    /// The task that writes the pages of this brief, and the one of the person who reads them.
    pub fn led_on_from(&self, key: &Key) -> [Option<Key>; 2] {
        let find = |part| {
            let mut all = self.below.get(key).into_iter().flatten().map(|(.., key)| key);
            all.find(|key| self.part_of_brief(key) == Some(part)).cloned()
        };
        [find(BriefPart::Writes), find(BriefPart::Reads)]
    }

    /// Whether somebody wrote on the page of this task since the version that is its order.
    pub fn has_newer_page(&self, entry: &Entry) -> bool {
        let order = entry.order.as_ref();
        order.is_some_and(|order| self.newest(&order.key).is_some_and(|newest| newest > order.version))
    }

    /// Whether this is the page of open work. A person began it, also if they still write there.
    pub fn is_open_work(&self, page: &Key) -> bool {
        let task = self.opened.get(page).and_then(|task| self.entry(task));
        task.is_some_and(|task| !matches!(task.state, State::Done | State::Dropped(_)))
    }

    /// Whether this task has a page only because somebody looked at it.
    pub fn is_only_opened(&self, task: &Key) -> bool {
        self.entry(task).is_some_and(|entry| entry.only_opened)
    }

    /// Whether this page was thrown away, or is not there at all.
    pub fn is_gone(&self, page: &Key) -> bool {
        self.pages.get(page).is_none_or(|page| page.trashed)
    }

    /// Whether this page is one of work that a person still writes, or lies in such a page.
    pub fn is_still_written(&self, page: &Key) -> bool {
        let is_written = |page: &Key| {
            let task = self.opened.get(page).and_then(|task| self.entry(task));
            task.is_some_and(|task| task.writing)
        };
        let mut above = page.as_str();
        loop {
            if Key::parse(above).is_ok_and(|page| is_written(&page)) {
                return true;
            }
            let Some((more, _)) = above.rsplit_once('/') else { return false };
            above = more;
        }
    }

    /// The pages that lie in this one and are not in the trash, by their address, with what each is called.
    pub fn inside(&self, page: &Key) -> Vec<(Key, String)> {
        let is_inside = |key: &Key| key != page && key.is_within(page) && !is_draft(key) && !is_views(key);
        let all = self.pages.iter().filter(|(key, one)| !one.trashed && is_inside(key));
        let mut all: Vec<_> = all.map(|(key, one)| (key.clone(), one.title.clone())).collect();
        all.sort();
        all
    }

    /// Each page as which a task was opened, with that task.
    pub fn opened(&self) -> impl Iterator<Item = (&Key, &Key)> {
        self.opened.iter()
    }

    /// The task that was opened as this page, and what it is called.
    pub fn opened_as(&self, page: &Key) -> Option<(&Key, &str)> {
        let task = self.opened.get(page)?;
        Some((task, &self.entry(task)?.title))
    }

    /// This page and all below it.
    pub fn page_and_below(&self, page: &Key) -> Vec<Key> {
        let mut all: Vec<Key> = self.pages.keys().filter(|key| key.is_within(page)).cloned().collect();
        all.sort();
        all
    }

    /// The page that says who may know of this place: the one there, or else the nearest above.
    pub fn guard(&self, place: &Key) -> Option<&FactId> {
        let mut at = place.clone();
        loop {
            if let Some(id) = self.id(&at) {
                return Some(id);
            }
            at = Key::parse(at.as_str().rsplit_once('/')?.0).ok()?;
        }
    }

    /// The line of a task that waits for a person, with the reason as people say it.
    pub fn asks_people(&self, key: &Key, now: Timestamp) -> Option<Line> {
        let mut line = self.line(key, now)?.line;
        if let State::Waiting(why) = line.state {
            line.state = State::Waiting(self.for_people(self.entry(key)?, why));
        }
        Some(line)
    }

    /// The tasks that are not over, the oldest first.
    fn live(&self) -> impl Iterator<Item = (&Key, &Entry)> {
        self.live.iter().filter_map(|(.., key)| Some((key, self.entry(key)?)))
    }

    /// The tasks that are not over and name this key in their inputs, stand on it, or follow it. The oldest first.
    pub(crate) fn open_tasks_of(&self, key: &Key) -> impl Iterator<Item = (&Key, &Entry)> {
        let of = key.clone();
        self.live().filter(move |(_, entry)| {
            entry.inputs.contains(&of)
                || entry.by_hand.as_deref().is_some_and(|hand| {
                    hand.page.as_ref() == Some(&of) || hand.own_page.as_ref() == Some(&of)
                })
                || entry.follows.as_ref() == Some(&of)
        })
    }

    /// The tasks that name this key in an input, stand on it, were opened as it, at any stage, the newest first.
    pub(crate) fn tasks_naming(&self, key: &Key) -> impl Iterator<Item = (&Key, &Entry)> {
        let of = key.clone();
        self.all.iter().filter_map(move |(_, _, key)| {
            let entry = self.tasks.get(key)?;
            let names = entry.all_inputs.contains(&of)
                || entry.by_hand.as_deref().is_some_and(|hand| {
                    hand.page.as_ref() == Some(&of) || hand.own_page.as_ref() == Some(&of)
                });
            names.then_some((key, &**entry))
        })
    }

    /// The artifacts that rest on this key and are not in the trash, by key.
    pub(crate) fn resting_on(&self, key: &Key) -> Vec<Key> {
        self.resting.get(key).into_iter().flatten().filter(|page| !self.is_gone(page)).cloned().collect()
    }

    /// The tasks that this caller can claim now, the oldest first. One that only sees gets no more than questions.
    pub fn ready<'a>(&'a self, who: &'a Who, place: Sees, now: Timestamp) -> impl Iterator<Item = &'a Key> {
        let grips = self.grips(who, now);
        let fits = move |(key, entry): &(&Key, &Entry)| {
            // Only a runner takes a question to a script, and it names the task.
            (entry.question.is_none() || entry.agent.is_some())
                && (place == Sees::Writes || entry.is_under)
                && !entry
                    .step
                    .as_ref()
                    .is_some_and(|step| step.is_yes || self.is_by_hand(step, entry.agent.as_ref()))
                && entry.agent.as_ref().is_none_or(|agent| *agent == who.name)
                && self.turn(key, entry, now) == Turn::Ready
                && !self.barred(entry).contains_key(who.name.as_str())
                && self.way_out(who, &grips, entry).is_none()
        };
        self.live().filter(fits).map(|(key, _)| key)
    }

    /// The tasks that wait for a person, the oldest first.
    pub fn questions(&self, now: Timestamp) -> impl Iterator<Item = &Key> {
        // Today asks for the yes to a plan by itself.
        let waits = move |(key, entry): &(&Key, &Entry)| {
            (!entry.plan_waits() || self.plan_is_away(entry))
                && matches!(self.turn(key, entry, now), Turn::Person(_))
        };
        self.live().filter(waits).map(|(key, _)| key)
    }

    /// The tasks that this instance works on.
    pub fn held<'a>(
        &'a self,
        name: &'a Key,
        instance: &'a str,
        now: Timestamp,
    ) -> impl Iterator<Item = &'a Key> {
        self.claimed(name, now).filter(move |(.., held)| *held == instance).map(|(key, ..)| key)
    }

    /// The tasks that some instance of this name works on, the oldest first, and which instance.
    fn claimed(&self, name: &Key, now: Timestamp) -> impl Iterator<Item = (&Key, &Entry, &str)> {
        self.claimed_by.get(name.as_str()).into_iter().flatten().filter_map(move |(.., key)| {
            let entry = self.entry(key)?;
            let State::Claimed(claim) = &entry.state else { return None };
            holds(claim.until, now).then_some((key, entry, &*claim.instance))
        })
    }

    /// The tasks that a copy of this name claimed last, the oldest first. The claim can be over, and nobody else has it.
    pub fn ever_claimed(&self, name: &Key) -> Vec<Key> {
        self.claimed_by.get(name.as_str()).into_iter().flatten().map(|(.., key)| key.clone()).collect()
    }

    /// The tasks that say where this caller may write. Without a chosen name it can be any instance, so those of all
    /// with the same name count.
    pub fn grips(&self, who: &Who, now: Timestamp) -> Vec<Grip> {
        let own = self.claimed(&who.name, now).filter(|(.., held)| !who.chosen || *held == who.instance);
        // A question gives no right to write, so it takes no limit away.
        own.filter(|(_, entry, _)| !entry.is_under)
            .flat_map(|(key, entry, _)| {
                let grip = |scope| Grip { task: key.clone(), version: entry.version, scope };
                match entry.may_write() {
                    None => vec![grip(entry.scope.clone())],
                    // Its own address is no page, so a task that may write nowhere lets nothing through.
                    Some(places) => {
                        places.iter().chain([key]).map(|place| grip(Some(place.clone()))).collect()
                    }
                }
            })
            .collect()
    }

    /// The task that keeps this caller from claiming another one: it is held, it has a scope, and the caller asked from
    /// it for the other one, outside that scope. So nobody leaves a scope by a task of their own.
    pub fn kept_by(&self, who: &Who, task: &Key, now: Timestamp) -> Option<Key> {
        self.way_out(who, &self.grips(who, now), self.entry(task)?).cloned()
    }

    fn way_out<'a>(&'a self, who: &Who, grips: &[Grip], entry: &'a Entry) -> Option<&'a Key> {
        if entry.asked_by != who.name.as_str()
            || !is_agent(who)
            || grips.iter().any(|grip| grip.scope.is_none())
        {
            return None;
        }
        let holds = |scope: &Key| entry.scope.as_ref().is_some_and(|own| own.is_within(scope));
        if grips.iter().filter_map(|grip| grip.scope.as_ref()).any(holds) {
            return None;
        }
        let above = std::iter::successors(entry.parent.as_ref(), |key| self.entry(key)?.parent.as_ref());
        // Each parent is older than its child, but a store can be changed by hand.
        above.take(MOST_DEPTH as usize + 1).find(|key| grips.iter().any(|grip| grip.task == **key))
    }

    /// The tasks that this name asked for, the newest first.
    pub fn asked(&self, name: &str) -> (usize, impl Iterator<Item = &Key>) {
        let asked = self.asked_by.get(name);
        (asked.map_or(0, BTreeSet::len), asked.into_iter().flatten().map(|(.., key)| key))
    }

    /// The briefs that this name gave and whose pages are not chosen yet, the newest first.
    pub fn briefs_of(&self, name: &str) -> Vec<Key> {
        let is_open = |key: &&Key| {
            self.part_of_brief(key) == Some(BriefPart::Suggests)
                && self.entry(key).is_some_and(|entry| !matches!(entry.state(), State::Dropped(_)))
                && self.led_on_from(key)[0].is_none()
        };
        self.asked(name).1.filter(is_open).cloned().collect()
    }

    /// The questions that stand under a page, the newest first.
    pub fn under(&self, page: &Key) -> (usize, impl Iterator<Item = &Key>) {
        let under = self.under.get(page);
        (under.map_or(0, BTreeSet::len), under.into_iter().flatten().map(|(.., key)| key))
    }

    /// The tasks that a person made of an answer, the oldest first.
    pub fn asked_from(&self, question: &Key) -> Vec<Key> {
        let from = |key: &&Key| {
            let entry = self.entry(key);
            entry.is_some_and(|entry| {
                entry.parent.as_ref() == Some(question) && !entry.asked_by.starts_with("agents/")
            })
        };
        let below = self.below.get(question).into_iter().flatten().map(|(.., key)| key);
        below.filter(from).cloned().collect()
    }

    /// How many tasks that this name asked for are not over.
    pub fn unfinished(&self, name: &str) -> usize {
        self.live().filter(|(_, entry)| entry.asked_by == name).count()
    }

    /// Everyone that tasks are for, everyone who asked for some, and every scope, with how many of theirs are not over.
    pub fn names(&self, sees: impl Fn(&Entry) -> bool) -> [BTreeMap<String, usize>; 3] {
        let (mut agents, mut askers) = (BTreeMap::new(), BTreeMap::new());
        let shown: Vec<&Entry> =
            self.tasks.values().map(|entry| &**entry).filter(|entry| sees(entry)).collect();
        let named = shown.iter().filter_map(|entry| Some((entry.scope.as_ref()?.to_string(), 0)));
        let mut scopes: BTreeMap<String, usize> = named.collect();
        for entry in shown {
            let open = usize::from(!matches!(entry.state, State::Done | State::Dropped(_)));
            *askers.entry(entry.asked_by.clone()).or_default() += open;
            if let Some(agent) = &entry.agent {
                *agents.entry(agent.to_string()).or_default() += open;
            }
            // A task counts for its own scope and for each one above it that some task names.
            let mut place = entry.scope.as_ref().map(Key::as_str);
            while let Some(scope) = place {
                if let Some(count) = scopes.get_mut(scope) {
                    *count += open;
                }
                place = scope.rsplit_once('/').map(|(above, _)| above);
            }
        }
        [agents, askers, scopes]
    }

    /// The depth of the deepest task that this instance worked on lately, however that ended. Without a chosen name it
    /// can be another instance each time, so all of the same name count.
    pub fn deepest(&self, who: &Who, now: Timestamp) -> Option<u32> {
        let worked = self.worked.get(who.name.as_str())?.iter().rev();
        // They are sorted by time, so this does not read what is older.
        let lately = worked.skip_while(|(at, ..)| *at > now && !is_lately(*at, now));
        let lately = lately.take_while(|(at, ..)| is_lately(*at, now));
        let own = lately.filter(|(.., instance)| !who.chosen || *instance == who.instance);
        own.filter_map(|(_, key, _)| self.entry(key)).map(|entry| entry.depth).max()
    }

    /// The task whose work this version is, if it says so.
    pub fn maker(&self, key: &Key, version: Version) -> Option<&Key> {
        self.made.get(key).filter(|(made, _)| *made == version).map(|(_, task)| task)
    }

    /// The tasks that a version can come from. An agent that names no claim can have written it for any that it worked
    /// on in the day before: in that instance, or else in any, because a program can call its session as it likes.
    pub fn makers(&self, record: &Record) -> Vec<&Key> {
        if let Some(task) = self.maker(&record.key, record.version) {
            return vec![task];
        }
        let worked = record.by.agent.as_ref().and_then(|agent| self.worked.get(agent));
        let lately = |(at, ..): &&(Timestamp, Key, String)| {
            *at <= record.recorded_at && is_lately(*at, record.recorded_at)
        };
        let all: Vec<_> = worked.into_iter().flatten().filter(lately).collect();
        let is_own = |held: &str| record.by.session.as_deref() == Some(held);
        let has_own = all.iter().any(|(.., held)| is_own(held));
        all.into_iter().filter(|(.., held)| !has_own || is_own(held)).map(|(_, task, _)| task).collect()
    }

    pub fn depth(&self, task: &Key) -> Option<u32> {
        self.entry(task).map(|entry| entry.depth)
    }

    /// The bundle whose question led to this task: its own, or that of the nearest task above it that is one.
    pub fn bundle_of(&self, task: &Key) -> Option<&Key> {
        let above = std::iter::successors(self.entry(task), |entry| self.entry(entry.parent.as_ref()?));
        // Each parent is older than its child, but a store can be changed by hand.
        above.take(MOST_DEPTH as usize + 2).find_map(|entry| Some(&entry.bundle.as_ref()?.key))
    }

    /// The newest version of a fact, as far as this was read.
    pub fn newest(&self, key: &Key) -> Option<Version> {
        self.versions.get(key).copied()
    }

    /// Whether a person decided about this draft, or a mandate accepted it.
    ///
    /// `None` if the newest decision does not tell, because an older one can be about this draft.
    fn is_decided(&self, key: &Key, draft: &Draft) -> Option<bool> {
        if self.is_accepted(key, draft.version) {
            return Some(true);
        }
        let Some(decision) = self.decided.get(key) else { return Some(false) };
        // Agents work by what stands here, and the yes is from before it came.
        let came = self.names.page(key).and_then(came_to_power);
        if decision.approves && came.is_some_and(|came| decision.commit <= came) {
            return Some(false);
        }
        if decision.about == Some(draft.version) {
            return Some(true);
        }
        // Nobody can have decided about a version before there was one.
        if decision.commit <= draft.commit {
            return Some(false);
        }
        let known =
            self.looked_up.get(key).filter(|(of, by, _)| (*of, *by) == (draft.version, decision.version));
        known.map(|(.., decided)| *decided)
    }

    /// The drafts that only the older decisions can tell about, with the versions of the draft and the decision.
    pub fn unsure(&self) -> Vec<(Key, Version, Version)> {
        let unsure = self.drafts.iter().filter(|(key, draft)| self.is_decided(key, draft).is_none());
        unsure
            .filter_map(|(key, draft)| Some((key.clone(), draft.version, self.decided.get(key)?.version)))
            .collect()
    }

    pub fn looked_up(&mut self, key: Key, draft: Version, decision: Version, decided: bool) {
        self.looked_up.insert(key, (draft, decision, decided));
    }

    /// What nobody has approved or refused, the oldest first: who wrote it, and whether it is an artifact.
    pub fn undecided(&self) -> impl Iterator<Item = (Dependency, Option<&str>, bool)> {
        self.drafts_by_age.iter().filter_map(|(_, key)| {
            let draft = self.drafts.get(key)?;
            let decided = self.is_decided(key, draft).unwrap_or(false);
            let at = Dependency::new(key.clone(), draft.version);
            (!decided).then_some((at, draft.by.as_deref(), draft.artifact))
        })
    }

    /// To what of this agent a person said no, the newest first. What its task has to do again is not
    /// here: there the task says so. With each stands the version of the decision, and when it was made.
    pub fn refused(&self, agent: &str) -> Vec<(Dependency, Version, Timestamp)> {
        let is_told = |key: &Key, version| {
            let maker = self.maker(key, version).and_then(|task| self.entry(task));
            maker.is_some_and(|task| !matches!(task.state, State::Done | State::Dropped(_)))
        };
        let mut refused: Vec<_> = (self.drafts.iter())
            .filter(|(key, draft)| draft.by.as_deref() == Some(agent) && !self.is_trashed(key))
            .filter_map(|(key, draft)| {
                let no = self.decided.get(key)?;
                let is_no = !no.approves && no.by.is_some() && no.about == Some(draft.version);
                let is_meant = is_no && !is_told(key, draft.version);
                is_meant.then(|| (no.commit, Dependency::new(key.clone(), draft.version), no.version, no.at))
            })
            .collect();
        refused.sort_by(|(one, a, ..), (other, b, ..)| other.cmp(one).then_with(|| a.key.cmp(&b.key)));
        refused.into_iter().map(|(_, what, no, at)| (what, no, at)).collect()
    }

    /// The agents that have a folder, a task or a decision about them.
    pub fn agents(&self) -> BTreeSet<Key> {
        let for_them = self.tasks.values().filter_map(|entry| entry.agent.as_ref());
        let mut all = agents_in(self.versions.keys().chain(self.members.keys()).chain(for_them));
        all.extend(agents_in(
            self.worked.keys().filter_map(|name| Key::parse(name).ok()).collect::<Vec<_>>().iter(),
        ));
        all
    }

    /// What a person decided about an agent, and in which version.
    pub fn member(&self, agent: &Key) -> Option<(Version, &Member)> {
        self.members.get(agent).map(|(version, member)| (*version, member))
    }

    /// The newest versions of the folder of an agent and of the decision about it, and what is known about them.
    pub fn handbook(&self, agent: &Key) -> (Seen, Option<Handbook>) {
        let seen = self.seen(agent);
        let known = self.handbooks.get(agent).filter(|(then, _)| *then == seen);
        (seen, known.map(|(_, book)| book.clone()))
    }

    pub fn learn_handbook(&mut self, agent: Key, seen: Seen, book: Handbook) {
        self.handbooks.insert(agent, (seen, book));
    }

    /// Whether a person gave this agent a place in which it does no tasks. The folders of those with a task are read by
    /// then.
    pub fn only_sees(&self, agent: &Key) -> bool {
        let known = self.handbooks.get(agent).filter(|(then, _)| *then == self.seen(agent));
        known.is_some_and(|(_, book)| book.only_sees())
    }

    /// The agents with a task that is not over whose folder nobody read since it changed.
    pub fn agents_to_read(&self) -> BTreeSet<Key> {
        let agents: BTreeSet<&Key> = self.live().filter_map(|(_, entry)| entry.agent.as_ref()).collect();
        let is_unread = |agent: &&Key| {
            let seen = self.seen(agent);
            seen.0.is_some() && self.handbooks.get(*agent).is_none_or(|(then, _)| *then != seen)
        };
        agents.into_iter().filter(|agent| is_an_agent(agent)).filter(is_unread).cloned().collect()
    }

    /// The folders of which pages hold a file, and about which something changed since they were read.
    pub fn folders_to_read(&self) -> Vec<(Key, Seen)> {
        let folders: BTreeSet<&Key> = self.pages.values().filter_map(|page| page.file_of.as_ref()).collect();
        let all = folders.into_iter().map(|folder| (folder.clone(), self.seen(folder)));
        all.filter(|(folder, seen)| self.keepers.get(folder).is_none_or(|(then, _)| then != seen)).collect()
    }

    pub fn learn_folder(&mut self, folder: Key, seen: Seen, keepers: BTreeSet<String>) {
        self.keepers.insert(folder, (seen, keepers));
    }

    /// The folder outside that this version came from.
    fn came_from<'a>(&self, page: &'a Page) -> Option<&'a Key> {
        let folder = page.folder.as_ref()?;
        let (_, keepers) = self.keepers.get(folder)?;
        page.by.as_ref().is_some_and(|by| keepers.contains(by)).then_some(folder)
    }

    /// The newest versions of an agent and of the decision about it, and what is known about them.
    pub fn agent(&self, name: &Key) -> (Seen, Option<Approval>) {
        let seen = self.seen(name);
        let known = match seen.0 {
            None => Some(Approval::Never),
            Some(_) => {
                self.approved.get(name).filter(|(then, _)| *then == seen).map(|(_, approval)| *approval)
            }
        };
        (seen, known)
    }

    fn seen(&self, key: &Key) -> Seen {
        (self.versions.get(key).copied(), self.decided.get(key).map(|decision| decision.version))
    }

    /// What lies in these places for tips.
    pub fn books_in(&self, places: &[Key]) -> Vec<Key> {
        let place = |place: &Key| {
            let first = below(place.as_str(), "0");
            let all = self.books.range(first..).take_while(|key| is_below(key, place.as_str()));
            all.filter(|key| !key.as_str()[place.as_str().len() + 1..].contains('/'))
                .cloned()
                .collect::<Vec<_>>()
        };
        places.iter().flat_map(place).collect()
    }

    /// Everything that lies where tips are, in this scope or anywhere.
    pub fn all_books(&self, scope: Option<&Key>) -> Vec<Key> {
        self.books.iter().filter(|key| scope.is_none_or(|scope| key.is_within(scope))).cloned().collect()
    }

    /// What lies where bundles are.
    pub fn bundles(&self) -> Vec<Key> {
        self.bundles.iter().cloned().collect()
    }

    /// Every question to a tool, the newest first.
    pub fn questions_asked(&self) -> impl Iterator<Item = (&Key, &Entry)> {
        let all = self.all.iter().filter_map(|(.., key)| Some((key, self.entry(key)?)));
        all.filter(|(_, entry)| entry.question.is_some())
    }

    /// The questions that come after this one, and those after them.
    pub fn questions_after(&self, key: &Key) -> BTreeSet<Key> {
        let mut found = BTreeSet::from([key.clone()]);
        loop {
            let known = found.len();
            let after = self.live().filter(|(_, entry)| {
                entry.question.is_some() && entry.after.iter().any(|first| found.contains(first))
            });
            let after: Vec<Key> = after.map(|(key, _)| key.clone()).collect();
            found.extend(after);
            if found.len() == known {
                found.remove(key);
                return found;
            }
        }
    }

    /// Every fact in these scopes that is not within `without`, by key.
    pub fn within(&self, scopes: &[Key], without: &Key) -> Vec<Key> {
        let is_in = |key: &&Key| scopes.iter().any(|scope| key.is_within(scope)) && !key.is_within(without);
        let mut found: Vec<Key> = self.versions.keys().filter(is_in).cloned().collect();
        found.sort();
        found
    }

    /// The tips that some task used and that a person decided about.
    pub fn judged_books(&self) -> Vec<Key> {
        self.uses.keys().filter(|key| self.decided.contains_key(*key)).cloned().collect()
    }

    /// Those of these facts about which something changed since they were read.
    pub fn unread(&self, keys: Vec<Key>) -> Vec<Key> {
        let is_known = |key: &Key| self.read.get(key).is_some_and(|(then, _)| *then == self.seen(key));
        keys.into_iter().filter(|key| !is_known(key)).collect()
    }

    pub fn remember(&mut self, key: Key, seen: Seen, known: Known) {
        self.read.insert(key, (seen, known));
    }

    pub fn forget_read(&mut self, keys: &BTreeSet<Key>) {
        keys.iter().for_each(|key| drop(self.read.remove(key)));
    }

    /// What was read about a fact, and at which versions.
    pub fn known(&self, key: &Key) -> Option<&(Seen, Known)> {
        self.read.get(key)
    }

    fn tasks_with(&self, book: &Key) -> impl Iterator<Item = &Entry> {
        self.uses.get(book).into_iter().flatten().filter_map(|task| self.entry(task))
    }

    /// Who worked on tasks that used a tip, in any version, each with how many tasks.
    pub fn used_by(&self, book: &Key) -> BTreeMap<String, usize> {
        let mut used_by = BTreeMap::new();
        for entry in self.tasks_with(book) {
            // Several copies of one agent worked on one task, not on several.
            for name in entry.held_by.iter().map(|holder| &holder.by).collect::<BTreeSet<_>>() {
                *used_by.entry(name.clone()).or_default() += 1;
            }
        }
        used_by
    }

    /// The results that a person may have decided about, of all tasks that used one of these tips.
    pub fn judged_results(&self, books: &[Key]) -> Vec<Key> {
        let results = books.iter().flat_map(|book| self.tasks_with(book)).flat_map(|entry| &entry.outputs);
        let results: BTreeSet<_> = results.map(|one| &one.key).collect();
        results.into_iter().filter(|key| self.decided.contains_key(*key)).cloned().collect()
    }

    fn said_of(&self, result: &Dependency) -> Option<(Act, CommitId)> {
        self.read.get(&result.key)?.1.said.get(&result.version).copied()
    }

    /// How each task that used a tip ended, as far as a person decided.
    pub fn outcomes(&self, book: &Key) -> Vec<Outcome> {
        let ended = |entry: &Entry| outcome(entry.outputs.iter().filter_map(|result| self.said_of(result)));
        self.tasks_with(book).filter_map(ended).collect()
    }

    /// The results of tasks that used a version of a tip that a person refused, if no person has decided about the
    /// result since. Each is there once.
    pub fn doubts(&self, books: &[Key]) -> BTreeMap<Dependency, Dependency> {
        let mut doubts = BTreeMap::new();
        for book in books {
            let Some((_, known)) = self.read.get(book) else { continue };
            for entry in self.tasks_with(book) {
                for used in entry.used.iter().filter(|used| used.key == *book) {
                    let Some((Act::Refuse, since)) = known.said.get(&used.version).copied() else { continue };
                    let open = entry.outputs.iter();
                    let open = open.filter(|one| self.said_of(one).is_none_or(|(_, at)| at < since));
                    doubts.extend(open.map(|one| (one.clone(), used.clone())));
                }
            }
        }
        doubts
    }

    pub fn learn(&mut self, name: Key, seen: Seen, approval: Approval) {
        self.approved.insert(name, (seen, approval));
    }

    /// Goes through every task, the newest first, and says how far each is.
    pub fn stages(&self, now: Timestamp) -> impl Iterator<Item = (&Key, &Entry, Stage)> {
        self.all.iter().filter_map(move |(.., key)| {
            let entry = self.entry(key)?;
            let stage = match self.turn(key, entry, now) {
                Turn::Ready => Stage::Ready,
                Turn::Blocked(_) => Stage::Blocked,
                Turn::Held => Stage::Claimed,
                Turn::Person(_) => Stage::Waiting,
                Turn::Over => over(&entry.state),
            };
            Some((key, entry, stage))
        })
    }

    /// Where a task stands in [`Index::stages`]: a smaller place comes earlier.
    pub fn place(&self, key: &Key) -> Option<Newest> {
        self.entry(key).map(|entry| (Reverse(entry.asked_at), entry.number, key.clone()))
    }

    /// Where a task stands among all, the oldest first.
    pub fn age(&self, key: &Key) -> Option<Age> {
        self.entry(key).map(|entry| (entry.asked_at, entry.number, key.clone()))
    }

    /// Every task that led to this one, nearest first, and whether some were left out.
    pub fn above(&self, key: &Key) -> (Vec<Key>, bool) {
        chain(key, |key| {
            let entry = self.entry(key);
            entry.into_iter().flat_map(|entry| entry.after.iter().chain(&entry.parent)).collect()
        })
    }

    /// Every task that follows from this one, nearest first, and whether some were left out.
    pub fn below(&self, key: &Key) -> (Vec<Key>, bool) {
        chain(key, |key| self.below.get(key).into_iter().flatten().map(|(.., key)| key).collect())
    }
}

fn chain<'a>(start: &'a Key, next: impl Fn(&Key) -> Vec<&'a Key>) -> (Vec<Key>, bool) {
    let mut seen = HashSet::from([start]);
    let mut found: Vec<&Key> = vec![start];
    let mut at = 0;
    while let Some(key) = found.get(at).copied() {
        at += 1;
        for other in next(key) {
            if seen.insert(other) {
                if found.len() > MOST_IN_CHAIN {
                    return (found.into_iter().skip(1).cloned().collect(), true);
                }
                found.push(other);
            }
        }
    }
    (found.into_iter().skip(1).cloned().collect(), false)
}

fn over(state: &State) -> Stage {
    if *state == State::Done { Stage::Done } else { Stage::Dropped }
}

/// The name on the key of whoever wrote.
fn name(by: Author) -> Option<String> {
    by.agent.or(by.person)
}

/// Whether a review approves or refuses.
fn decides(record: &Record) -> bool {
    Review::read(&record.fact).and_then(Result::ok).is_some_and(|review| review.act != Act::Comment)
}

pub(crate) fn cannot_be_read(key: &Key, problem: &str) -> String {
    format!("`{key}` cannot be read: {problem}")
}

/// A key below a scope of ours. Both parts are checked before, so together they are a key.
pub(crate) fn below(scope: &str, rest: &str) -> Key {
    #[expect(clippy::expect_used, reason = "two keys joined by a slash are a key")]
    Key::parse(&format!("{scope}/{rest}")).expect("two keys joined by a slash are a key")
}

pub(crate) fn is_below(key: &Key, scope: &str) -> bool {
    key.as_str().strip_prefix(scope).is_some_and(|rest| rest.starts_with('/'))
}
