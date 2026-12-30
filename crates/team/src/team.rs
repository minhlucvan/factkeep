use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use factkeep_app::Facts;
use factkeep_contract::{
    Act, At, Author, Clock, CommitId, Committed, Expected, FactId, Follows, HandIn, Key, Lock, Marks, Record,
    Review, Sees, State, Store, StoreError, Tally, Task, Timestamp, Tip, Unreadable, Version, Write, is_desk,
    is_today,
};
use factkeep_core::{NeedsPerson as Person, OnlyPeople, Standing, is_all_their_own, standing};
use serde_json::Value;

use crate::Error;
use crate::asking::is_agent;
use crate::index::{Index, by_a_person, is_below};
use crate::journal::Log;
use crate::planning::still_says;
use crate::ruling::SeenByRules;
use crate::shapes::{
    Board, BoardAsk, ChangedFact, Changes, ForPerson, Inbox, Line, Outbox, Role, SaidNo, Stage, Step, Story,
    Who,
};

/// How often something is planned again because others wrote at the same moment. Each time, one of them got on.
pub(crate) const ROUNDS: usize = 100;
/// How many changes the index takes in at once.
const PART: usize = 5_000;
/// How many lines an inbox or an outbox shows.
pub(crate) const SHOWN: usize = 20;
const ASKED_SHOWN: usize = 100;
/// How long a no stands in the inbox of the agent that it is for, in milliseconds: a week.
const A_NO_IS_NEWS: u64 = 7 * 24 * 60 * 60 * 1000;
const MOST_CHANGES: usize = 1_000;
const MOST_LINES: usize = 200;

/// Says whether the files that an artifact names are there, and if not, what is wrong.
type Files = Arc<dyn Fn(&Key, &Value) -> Result<(), String> + Send + Sync>;
/// Reads a small file that an artifact names, or says why that failed.
type Reader = Arc<dyn Fn(&str) -> Result<Vec<u8>, String> + Send + Sync>;
/// Keeps a small file, so that an artifact can name it.
type Keeper = Arc<dyn Fn(&[u8]) -> Result<(), String> + Send + Sync>;
/// Says who looks after an agent, and what that person may do.
type Carers = Arc<dyn Fn(&Key) -> Result<Option<(Key, Role)>, String> + Send + Sync>;
/// Says whether this person could approve all the time since that moment, and still may.
type Approvers = Arc<dyn Fn(&Key, Timestamp) -> Result<bool, String> + Send + Sync>;
/// Says why this running copy of an agent may write nothing more, if a person put another window in its place.
type Replaced = Arc<dyn Fn(&Who) -> Result<Option<String>, String> + Send + Sync>;
/// Says whether this caller may read the page with this id.
type Walls = Arc<dyn Fn(&Who, &FactId) -> bool + Send + Sync>;

/// The tasks and artifacts of one workspace.
///
/// Make one for each store and keep it: it holds an index in memory, which follows the store. Several programs
/// may each have one over the same store.
pub struct Team<S> {
    store: Arc<S>,
    clock: Clock,
    files: Files,
    reader: Reader,
    opener: Reader,
    keeper: Keeper,
    carers: Carers,
    approvers: Approvers,
    walls: Walls,
    replaced: Replaced,
    /// Whether people decide on the pages of a server, and not with a command.
    has_pages: bool,
    index: Mutex<Index>,
    /// How many asked for the news, and up to which of them were answered. Whoever reads holds the lock.
    wanted: AtomicU64,
    reading: tokio::sync::Mutex<u64>,
    /// What everyone did, as far as someone asked for it.
    pub(crate) log: tokio::sync::Mutex<Log>,
    /// What the rules of kinds know of all pages, once one of them waits for a value that is worked out.
    pub(crate) seen: tokio::sync::Mutex<SeenByRules>,
    /// Counts the requests, so that two in one moment get different keys.
    requests: AtomicU64,
}

impl<S: Store> Team<S> {
    /// A team over a store. Give it the clock the store was opened with.
    pub fn new(store: Arc<S>, clock: Clock) -> Self {
        Self {
            store,
            clock,
            files: Arc::new(|_, _| Ok(())),
            reader: Arc::new(|sha256| Err(format!("the file {sha256} is not here"))),
            opener: Arc::new(|sha256| Err(format!("the file {sha256} is not here"))),
            keeper: Arc::new(|_| Err("no file can be kept here".into())),
            carers: Arc::new(|_| Ok(None)),
            approvers: Arc::new(|_, _| Ok(true)),
            walls: Arc::new(|_, _| true),
            replaced: Arc::new(|_| Ok(None)),
            has_pages: false,
            index: Mutex::default(),
            wanted: AtomicU64::new(0),
            reading: tokio::sync::Mutex::new(0),
            log: tokio::sync::Mutex::default(),
            seen: tokio::sync::Mutex::default(),
            requests: AtomicU64::new(0),
        }
    }

    /// The same team, which refuses an artifact if this function does.
    pub fn with_files(
        self,
        files: impl Fn(&Key, &Value) -> Result<(), String> + Send + Sync + 'static,
    ) -> Self {
        Self { files: Arc::new(files), ..self }
    }

    /// The same team, which reads small files with this function, by their SHA-256. Without it there are no
    /// bundles and no playbooks.
    pub fn with_reader(self, read: impl Fn(&str) -> Result<Vec<u8>, String> + Send + Sync + 'static) -> Self {
        Self { reader: Arc::new(read), ..self }
    }

    /// The same team, which reads whole documents with this function, by their SHA-256. Without it, no file is read or
    /// changed in parts.
    pub fn with_opener(self, open: impl Fn(&str) -> Result<Vec<u8>, String> + Send + Sync + 'static) -> Self {
        Self { opener: Arc::new(open), ..self }
    }

    /// The same team, which keeps small files with this function. Without it, no words in a folder change with a yes.
    pub fn with_keeper(self, keep: impl Fn(&[u8]) -> Result<(), String> + Send + Sync + 'static) -> Self {
        Self { keeper: Arc::new(keep), ..self }
    }

    /// The same team, which knows who looks after each agent. Without it nobody does, so anyone who may approve decides.
    /// If it cannot say who, nobody decides.
    pub fn with_carers(
        self,
        who: impl Fn(&Key) -> Result<Option<(Key, Role)>, String> + Send + Sync + 'static,
    ) -> Self {
        Self { carers: Arc::new(who), ..self }
    }

    /// The same team, which knows whether a person could approve all the time since a moment. Without it nobody has a role,
    /// so every yes to a mandate goes on. If it cannot say so, the mandate accepts nothing.
    pub fn with_approvers(
        self,
        still: impl Fn(&Key, Timestamp) -> Result<bool, String> + Send + Sync + 'static,
    ) -> Self {
        Self { approvers: Arc::new(still), ..self }
    }

    /// The same team, where not everyone who may read the workspace may read each page. Only suggestions and the news of pages and work ask this so far.
    pub fn with_walls(self, may_read: impl Fn(&Who, &FactId) -> bool + Send + Sync + 'static) -> Self {
        Self { walls: Arc::new(may_read), ..self }
    }

    /// The same team, which refuses every write of a running copy whose place another window took. The words say who did
    /// that and when. If it cannot be known, nothing is written.
    pub fn with_replaced(
        self,
        why: impl Fn(&Who) -> Result<Option<String>, String> + Send + Sync + 'static,
    ) -> Self {
        Self { replaced: Arc::new(why), ..self }
    }

    /// The same team behind a server, where people decide in the web app. There the command decides nothing with the login
    /// of a computer, so what is said here names the page.
    pub fn with_pages(self) -> Self {
        Self { has_pages: true, ..self }
    }

    /// What a person does to approve this version, to come after "and" or "to".
    pub(crate) fn how_to_approve(&self, key: &Key, version: Version) -> String {
        if self.has_pages {
            format!("approve it in the web app of the server, on the page `/w/{key}`")
        } else {
            format!("run `factkeep approve {key} --saw {}`", version.0)
        }
    }

    pub(crate) fn small_file(&self, sha256: &str) -> Result<Vec<u8>, String> {
        (self.reader)(sha256)
    }

    /// A file of a document, which can be large.
    pub(crate) fn whole_file(&self, sha256: &str) -> Result<Vec<u8>, String> {
        (self.opener)(sha256)
    }

    pub(crate) fn keep_file(&self, bytes: &[u8]) -> Result<(), String> {
        (self.keeper)(bytes)
    }

    /// The person who looks after an agent, and what they may do.
    pub(crate) fn carer(&self, agent: &Key) -> Result<Option<(Key, Role)>, String> {
        (self.carers)(agent)
    }

    /// Whether this person could approve all the time since that moment.
    pub(crate) fn still_approves(&self, person: &Key, since: Timestamp) -> Result<bool, String> {
        (self.approvers)(person, since)
    }

    /// Whether this caller may read the page with this id. All that tells of a suggestion asks here, and nowhere else, and so do the
    /// news of pages and of work.
    pub(crate) fn reads_page(&self, who: &Who, page: &FactId) -> bool {
        who.role >= Role::Read && (self.walls)(who, page)
    }

    /// Reads everything there is, so that the first question does not have to wait for it. Call it when a workspace
    /// opens. Nothing is wrong without it.
    pub async fn catch_up(&self) -> Result<(), Error> {
        self.refresh().await
    }

    /// What this caller holds, and what it can claim now. Needs the role `read`.
    pub async fn inbox(&self, who: &Who) -> Result<Inbox, Error> {
        self.may(who, Role::Read, "looking at an inbox")?;
        let agent = match self.working_as(who).await {
            Ok(agent) => agent.version,
            Err(Error::Withdrawn(_)) => None,
            Err(error) => return Err(error),
        };
        self.refresh().await?;
        // One that is out is offered nothing, and hears why when it claims.
        let place = match self.place(who).await {
            Err(Error::Out(_)) => None,
            place => Some(place?),
        };
        let person = if role(who) >= Role::Approve { Some(self.waits_for_people().await?) } else { None };
        let (holds, ready, ready_total) = {
            let (now, index) = (self.now(), self.index());
            let line = |key: &Key| index.line(key, now).map(|shown| shown.line);
            let holds: Vec<Line> = index.held(&who.name, &who.instance, now).filter_map(line).collect();
            let (mut ready, mut ready_total) = (Vec::new(), 0);
            if let Some(place) = place.filter(|_| role(who) >= Role::Work) {
                let seen = |key: &&Key| index.entry(key).is_some_and(|entry| self.sees(who, &index, entry));
                for key in index.ready(who, place, now).filter(seen) {
                    ready_total += 1;
                    if ready.len() < SHOWN {
                        ready.extend(line(key));
                    }
                }
            }
            (holds, ready, ready_total)
        };
        let mut inbox = Inbox {
            you: who.clone(),
            agent,
            holds,
            ready,
            ready_total,
            refused: Vec::new(),
            refused_total: 0,
            person,
            decide_at: None,
            new_words: BTreeMap::new(),
        };
        self.tell_new_words(&mut inbox).await?;
        if place.is_some() && is_agent(who) {
            (inbox.refused, inbox.refused_total) = self.said_no(who).await?;
        }
        Ok(inbox)
    }

    /// To what of this agent people said no in the last days, with their words. Only the newest are told, with how many there are.
    async fn said_no(&self, who: &Who) -> Result<(Vec<SaidNo>, usize), Error> {
        let now = self.now();
        let mut all = self.index().refused(who.name.as_str());
        all.retain(|(.., at)| now.as_millis().abs_diff(at.as_millis()) <= A_NO_IS_NEWS);
        let total = all.len();
        all.truncate(SHOWN);
        let both = all.iter().flat_map(|(what, ..)| [what.key.clone(), Review::decision_key(&what.key)]);
        let found = self.newest(both.collect()).await?;
        let mut told = Vec::new();
        for (what, no, at) in all {
            let both = (found.get(&what.key), found.get(&Review::decision_key(&what.key)));
            let (Some(about), Some(decision)) = both else { continue };
            // Someone can have written or decided again since the index was read.
            if (about.version, decision.version) != (what.version, no) {
                continue;
            }
            let words = self.words(about, Act::Refuse, decision).await?.unwrap_or_default();
            let title = self.index().title_or_name(&what.key);
            told.push(SaidNo { what, title, by: decision.by.person.clone().unwrap_or_default(), at, words });
        }
        Ok((told, total))
    }

    /// Adds what people changed about the tasks that are held. Most have no change, and then nothing is read.
    async fn tell_new_words(&self, inbox: &mut Inbox) -> Result<(), Error> {
        let keys: BTreeSet<Key> = {
            let index = self.index();
            let told = |line: &&Line| {
                matches!(&line.state, State::Claimed(claim) if claim.words.is_some())
                    || index.entry(&line.key).is_some_and(|entry| index.has_newer_page(entry))
            };
            inbox.holds.iter().filter(told).map(|line| line.key.clone()).collect()
        };
        if keys.is_empty() {
            return Ok(());
        }
        for (key, record) in self.newest(keys).await? {
            let Some(task) = self.task_in(&record) else { continue };
            let words = self.words_since(&key, &task, record.version).await?;
            inbox.new_words.extend(words.map(|words| (key, words)));
        }
        Ok(())
    }

    /// What only a person can move on. Whoever calls this knows that a person who may approve will see it.
    pub async fn waits_for_people(&self) -> Result<ForPerson, Error> {
        self.refresh().await?;
        self.look_up_decisions().await?;
        let mut doubted = self.doubts().await?;
        let checks = self.checks_that_ask().await?;
        let (now, index) = (self.now(), self.index());
        let mut person = ForPerson { doubted_total: doubted.len(), ..ForPerson::default() };
        doubted.truncate(SHOWN);
        person.doubted = doubted;
        // A change that a mandate stopped is told apart there, and waits for a yes all the same.
        let mut needs_yes: BTreeSet<Key> = index.needs_a_person().into_keys().collect();
        needs_yes.extend(index.stopped().into_iter().map(|one| one.what.key));
        needs_yes.extend(checks.into_keys());
        person.needs_yes_total = needs_yes.len();
        for key in index.questions(now) {
            person.questions_total += 1;
            if person.questions.len() < SHOWN {
                person.questions.extend(index.line(key, now).map(|shown| shown.line));
            }
        }
        for (at, _, artifact) in index.undecided() {
            person.tips_total += usize::from(Tip::is_place(&at.key) && !needs_yes.contains(&at.key));
            let (shown, total) = if artifact {
                (&mut person.artifacts, &mut person.artifacts_total)
            } else {
                (&mut person.facts, &mut person.facts_total)
            };
            *total += 1;
            if shown.len() < SHOWN {
                shown.push(at);
            }
        }
        Ok(person)
    }

    /// What this caller asked for, and what it made that waits for approval. Needs `read`.
    pub async fn outbox(&self, who: &Who) -> Result<Outbox, Error> {
        self.may(who, Role::Read, "looking at an outbox")?;
        self.refresh().await?;
        self.look_up_decisions().await?;
        let (now, index) = (self.now(), self.index());
        let (asked_total, asked) = index.asked(who.name.as_str());
        let asked = asked.take(ASKED_SHOWN).filter_map(|key| index.line(key, now)).map(|shown| shown.line);
        let mine = index.undecided().filter(|(_, by, artifact)| *artifact && *by == Some(who.name.as_str()));
        Ok(Outbox {
            asked: asked.collect(),
            asked_total,
            waits_for_approval: mine.map(|(at, ..)| at).collect(),
        })
    }

    /// One task with its versions, and its whole chain up and down. Needs `read`.
    pub async fn task(&self, who: &Who, key: &Key) -> Result<Story, Error> {
        self.may(who, Role::Read, "looking at a task")?;
        let history = self.store.history(std::slice::from_ref(key), At::Latest).await?;
        let versions: Vec<_> = history
            .into_iter()
            .flatten()
            .filter_map(|record| Task::read(&record.fact).map(|task| (record, task)))
            .collect();
        let mut steps = Vec::new();
        let mut before = "";
        for (record, task) in &versions {
            let note = if task.note == before { String::new() } else { task.note.clone() };
            before = &task.note;
            let (version, at, by) = (record.version, record.recorded_at, record.by.clone());
            steps.push(Step { version, at, by, state: task.state.clone(), note });
        }
        self.refresh().await?;
        let (now, index) = (self.now(), self.index());
        let missing = || Error::NotFound(key.clone());
        let line = index.line(key, now).ok_or_else(missing)?;
        if !index.entry(key).is_some_and(|entry| self.sees(who, &index, entry)) {
            return Err(missing());
        }
        let (record, task) = versions.into_iter().next_back().ok_or_else(missing)?;
        let mut task = index.task_now(task, record.commit);
        // The address of a page tells something of it already.
        let is_closed = |follows: &Follows| !self.sees_place(who, &index, &follows.page);
        if task.follows.as_ref().is_some_and(is_closed) {
            task.follows = None;
        }
        let lines = |keys: Vec<Key>| -> Vec<Line> {
            let seen = |key: &&Key| index.entry(key).is_some_and(|entry| self.sees(who, &index, entry));
            keys.iter().filter(seen).filter_map(|key| index.line(key, now)).map(|shown| shown.line).collect()
        };
        let ((above, cut_above), (below, cut_below)) = (index.above(key), index.below(key));
        Ok(Story { line, task, steps, above: lines(above), below: lines(below), cut: cut_above || cut_below })
    }

    /// The tasks whose title fits, at most so many: first those that are not over, and of each the newest first. Nothing
    /// of a task about a page that they may not read. Needs `read`.
    pub async fn tasks_named(
        &self,
        who: &Who,
        fits: impl Fn(&str) -> bool,
        most: usize,
    ) -> Result<Vec<Line>, Error> {
        self.may(who, Role::Read, "looking for tasks")?;
        self.refresh().await?;
        let (now, index) = (self.now(), self.index());
        let fitting =
            index.stages(now).filter(|(_, entry, _)| self.sees(who, &index, entry) && fits(&entry.title));
        let (over, mut found): (Vec<_>, Vec<_>) =
            fitting.partition(|(.., stage)| matches!(stage, Stage::Done | Stage::Dropped));
        found.extend(over);
        found.truncate(most);
        Ok(found.into_iter().filter_map(|(key, ..)| index.line(key, now)).map(|one| one.line).collect())
    }

    /// Every task by how far it is, in pages. Needs `read`.
    pub async fn board(&self, who: &Who, ask: &BoardAsk) -> Result<Board, Error> {
        self.may(who, Role::Read, "looking at the board")?;
        let limit = within(ask.limit.unwrap_or(50), MOST_LINES)?;
        self.refresh().await?;
        let (now, index) = (self.now(), self.index());
        let after = match &ask.after {
            Some(key) => Some(index.place(key).ok_or_else(|| Error::NotFound(key.clone()))?),
            None => None,
        };
        let all = [Stage::Ready, Stage::Blocked, Stage::Claimed, Stage::Waiting, Stage::Done, Stage::Dropped];
        let mut counts: BTreeMap<Stage, usize> = all.map(|stage| (stage, 0)).into();
        let (mut keys, mut total, mut more) = (Vec::new(), 0, false);
        for (key, entry, stage) in index.stages(now).filter(|(_, entry, _)| self.sees(who, &index, entry)) {
            *counts.entry(stage).or_default() += 1;
            if ask.stage.is_some_and(|wanted| wanted != stage)
                || (ask.questions && entry.question.is_none())
                || (ask.needs_yes && index.waits_for_yes(entry).is_empty())
                || ask
                    .scope
                    .as_ref()
                    .is_some_and(|wanted| entry.scope.as_ref().is_none_or(|scope| !scope.is_within(wanted)))
                || ask.page.as_ref().is_some_and(|wanted| {
                    entry.stands_on().is_none_or(|page| !page.is_within(wanted)) || entry.is_under
                })
                || (ask.for_nobody && entry.agent.is_some())
                || ask.is.is_some_and(|wanted| wanted != index.is(entry, stage))
                || ask.agent.as_ref().is_some_and(|wanted| Some(wanted) != entry.agent.as_ref())
                || ask.asked_by.as_ref().is_some_and(|wanted| *wanted != entry.asked_by)
            {
                continue;
            }
            total += 1;
            if keys.len() == limit {
                more = true;
            } else if after.as_ref().is_none_or(|after| index.place(key).as_ref() > Some(after)) {
                keys.push(key);
            }
        }
        let next = keys.last().filter(|_| more).map(|&key| key.clone());
        let [agents, askers, scopes] =
            if ask.names { index.names(|entry| self.sees(who, &index, entry)) } else { Default::default() };
        Ok(Board {
            counts,
            lines: keys.into_iter().filter_map(|key| index.line(key, now)).collect(),
            total,
            next,
            upto: index.upto,
            agents,
            askers,
            scopes,
        })
    }

    /// What changed after a commit, oldest change first, about `limit` at once and at most 1,000. Needs `read`.
    ///
    /// Locks are left out: they come and go with the claims, which are there. So is how far each trigger
    /// and each mandate is.
    pub async fn changed(&self, who: &Who, since: CommitId, limit: usize) -> Result<Changes, Error> {
        self.may(who, Role::Read, "watching")?;
        let limit = within(limit, MOST_CHANGES)?;
        let news = self.store.changed(since, limit).await?;
        let more = news.records.len() + news.unreadable.len() >= limit;
        // The Today and the desk of a person are for them alone, so nobody hears of them here, not even that something is
        // broken. What was handed in is read only as far as the rights of a reader go.
        let is_shut = |key: &Key| is_today(key) || is_desk(key) || is_below(key, HandIn::SCOPE);
        let unreadable = news.unreadable.into_iter().filter(|one| !is_shut(&one.key)).collect();
        let shown = news.records.into_iter().filter(|record| {
            ![Lock::SCOPE, Marks::SCOPE, Tally::SCOPE].iter().any(|place| is_below(&record.key, place))
                && !is_shut(&record.key)
        });
        let changed = shown.map(|record| ChangedFact {
            id: record.id,
            key: record.key,
            version: record.version,
            status: record.fact.status,
            commit: record.commit,
            at: record.recorded_at,
            by: record.by,
        });
        Ok(Changes { changed: changed.collect(), unreadable, upto: news.upto, more })
    }

    /// Refuses whoever may not write. An agent that only sees is one of them, whatever its key allows.
    pub(crate) async fn may_work(&self, who: &Who, what: &'static str) -> Result<(), Error> {
        match self.may_answer(who, what).await? {
            Sees::Writes => Ok(()),
            Sees::Sees => Err(Error::OnlySees { agent: who.name.clone(), what }),
        }
    }

    /// The same for what an agent that only sees may do with a question. The caller must look with `only_answers` that
    /// it is one.
    pub(crate) async fn may_answer(&self, who: &Who, what: &'static str) -> Result<Sees, Error> {
        self.may(who, Role::Work, what)?;
        self.place(who).await
    }

    /// Refuses every agent, whatever its role, and a person who may do less than this needs.
    pub(crate) fn may_as_a_person(&self, who: &Who, act: OnlyPeople) -> Result<(), Error> {
        if is_agent(who) {
            return Err(Error::OnlyPeople { agent: who.name.clone(), what: act.words() });
        }
        let needs = if act.needs() == Person::Writes { Role::Work } else { Role::Approve };
        self.may(who, needs, act.words())
    }

    pub(crate) fn may(&self, who: &Who, needs: Role, what: &'static str) -> Result<(), Error> {
        let has = role(who);
        if has < needs {
            return Err(Error::Forbidden { what, needs, has });
        }
        if matches!(who.name.as_str(), "agents" | "people") {
            return Err(Error::Invalid(format!(
                "`{0}` says only what you are, not who: use a name such as `{0}/ana`",
                who.name
            )));
        }
        if !Author::fits(&who.instance) {
            return Err(Error::Invalid(
                "the name of the instance cannot be used: give 1 to 200 characters, with no line break"
                    .into(),
            ));
        }
        // Every write asks here, and what only reads does not.
        if needs > Role::Read && is_agent(who) {
            let why = (self.replaced)(who).map_err(|why| Error::Store(StoreError::Backend(why)))?;
            return why.map_or(Ok(()), |why| Err(Error::Replaced(why)));
        }
        Ok(())
    }

    pub(crate) fn now(&self) -> Timestamp {
        (self.clock)()
    }

    /// A number that this team has not given before.
    pub(crate) fn next_request(&self) -> u64 {
        self.requests.fetch_add(1, Ordering::Relaxed)
    }

    pub(crate) fn store(&self) -> &S {
        &self.store
    }

    pub(crate) fn facts(&self) -> Facts<Arc<S>> {
        Facts::new(Arc::clone(&self.store), Arc::clone(&self.clock))
    }

    pub(crate) fn files(&self, key: &Key, artifact: &Value) -> Result<(), String> {
        (self.files)(key, artifact)
    }

    /// What nobody could read at the last look at the space, by key.
    pub fn unreadable(&self) -> Vec<Unreadable> {
        self.index().damages()
    }

    /// Whether `one` comes after `other` where the oldest task comes first. One that nobody knows comes after none.
    pub fn is_younger(&self, one: &Key, other: &Key) -> bool {
        let index = self.index();
        index.age(one).zip(index.age(other)).is_some_and(|(one, other)| one > other)
    }

    /// Never hold this while waiting for the store. A panic leaves at worst an old index, which does no harm.
    pub(crate) fn index(&self) -> MutexGuard<'_, Index> {
        self.index.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes in what anyone wrote since the last time, also from another program. Those who ask at the same moment
    /// share one reading.
    pub(crate) async fn refresh(&self) -> Result<(), Error> {
        let mine = self.wanted.fetch_add(1, Ordering::SeqCst) + 1;
        let mut answered = self.reading.lock().await;
        if *answered >= mine {
            return Ok(());
        }
        // Whoever asked before this moment is served by this reading, because it starts after they asked.
        let all = self.wanted.load(Ordering::SeqCst);
        let mut goal = None;
        loop {
            let from = self.index().upto;
            let news = self.store.changed(from, PART).await?;
            let upto = news.upto;
            // What others write during the reading is for the next one, or it may never end.
            let goal = *goal.get_or_insert(news.last);
            self.index().follow(from, news);
            // A store may give fewer than it was asked for, so that does not show the end.
            if upto >= goal || upto == from {
                break;
            }
        }
        // A file that gets its old text back is no change, so nothing else would tell.
        let mut again = self.index().unreadable();
        // Nor does a task change when a page moves that it names.
        again.extend(self.index().behind());
        if !again.is_empty() {
            let (found, _) = self.readable(again).await?;
            self.index().take_all(found.into_values().collect());
        }
        // Whether the next step is ready depends on what people decided about the artifacts of this one.
        let judged = self.index().judged();
        self.read_all(judged).await?;
        // And whose turn it is depends on the place of the agent.
        self.look_up_places().await?;
        *answered = all;
        Ok(())
    }

    /// The newest version of each fact that changed after a commit, in the order of the commits, and up to which commit
    /// that is. Only those that `is_wanted` are kept.
    pub(crate) async fn news(
        &self,
        since: CommitId,
        is_wanted: impl Fn(&Record) -> bool + Send,
    ) -> Result<(Vec<Record>, CommitId), Error> {
        let (mut from, mut goal, mut found) = (since, None, BTreeMap::new());
        loop {
            let news = self.store.changed(from, PART).await?;
            for record in news.records {
                // A fact can come again if it changed during the reading.
                found.remove(&record.key);
                if is_wanted(&record) {
                    found.insert(record.key.clone(), record);
                }
            }
            let goal = *goal.get_or_insert(news.last);
            if news.upto >= goal || news.upto == from {
                let mut found: Vec<Record> = found.into_values().collect();
                found.sort_by_key(|record| record.commit);
                return Ok((found, news.upto));
            }
            from = news.upto;
        }
    }

    /// Finds out about the drafts whose newest decision is about another version. That is rare, and each is looked up
    /// once.
    pub(crate) async fn look_up_decisions(&self) -> Result<(), Error> {
        let unsure = self.index().unsure();
        for (key, draft, decision) in unsure {
            let keys = [key.clone(), Review::decision_key(&key)];
            let histories = match self.store.history(&keys, At::Latest).await {
                // It still waits then, and everyone else is not held up.
                Err(StoreError::Unreadable(_)) => continue,
                histories => histories?,
            };
            let [versions, decisions] = histories.as_slice() else { continue };
            let Some(record) = versions.iter().find(|record| record.version == draft) else { continue };
            let stand = standing(record, versions, decisions, by_a_person).standing;
            let decided = matches!(stand, Standing::Approved | Standing::LetOn | Standing::Refused);
            self.index().looked_up(key, draft, decision, decided);
        }
        let plans = self.index().plans_to_compare();
        for (plan, yes, now) in plans {
            let versions = match self.history(std::slice::from_ref(&plan)).await {
                // It asks for a yes then, which is the safe side.
                Err(StoreError::Unreadable(_)) => continue,
                versions => versions?.concat(),
            };
            // Someone can be faster, and then the next look finds out.
            if versions.last().is_some_and(|record| record.version == now) {
                let same = still_says(&versions, yes);
                self.index().compared_plan(plan, yes, now, same);
            }
        }
        Ok(())
    }

    /// Finds out which approved pages only this person changed since their own approval. Each is looked up once.
    pub(crate) async fn look_up_own(&self, name: &str) -> Result<(), Error> {
        let unsure = self.index().maybe_their_own(name);
        for (key, draft, decision) in unsure {
            let histories =
                match self.store.history(&[key.clone(), Review::decision_key(&key)], At::Latest).await {
                    // They are asked then, which is the safe side.
                    Err(StoreError::Unreadable(_)) => continue,
                    histories => histories?,
                };
            let [versions, decisions] = histories.as_slice() else { continue };
            // Someone can be faster, and then the next look finds out.
            let is_seen = |all: &[Record], seen| all.last().is_some_and(|record| record.version == seen);
            if is_seen(versions, draft) && is_seen(decisions, decision) {
                let brought = self.brought(versions).await?;
                let is_brought = |version| brought.contains_key(&version);
                let own = is_all_their_own(versions, decisions, by_a_person, is_brought, name);
                self.index().looked_up_own(key, draft, decision, own);
            }
        }
        Ok(())
    }

    /// Reads the newest version of each of these that exists.
    pub(crate) async fn newest(&self, keys: BTreeSet<Key>) -> Result<BTreeMap<Key, Record>, Error> {
        let keys: Vec<Key> = keys.into_iter().collect();
        let found = self.store.get_many(&keys, At::Latest).await?;
        let found = keys.into_iter().zip(found).filter_map(|(key, record)| Some((key, record?)));
        Ok(found.filter(|(key, record)| record.key == *key).collect())
    }

    /// Every version of what stands at each of these addresses. A page that left one is not there any more, although a
    /// store leads on to it: nobody here may take it for what they asked for.
    pub(crate) async fn history(&self, keys: &[Key]) -> Result<Vec<Vec<Record>>, StoreError> {
        let mut histories = self.store.history(keys, At::Latest).await?;
        for (key, versions) in keys.iter().zip(&mut histories) {
            if versions.last().is_some_and(|newest| newest.now() != key) {
                versions.clear();
            }
            // A store names each version by the address where it was written.
            versions.iter_mut().for_each(|record| record.key.clone_from(key));
        }
        Ok(histories)
    }

    /// The task that a record holds, with each page where it stands now.
    pub(crate) fn task_in(&self, record: &Record) -> Option<Task> {
        Task::read(&record.fact).map(|task| self.index().task_now(task, record.commit))
    }

    /// The same, without those that nobody can read, which are named.
    pub(crate) async fn readable(
        &self,
        mut keys: BTreeSet<Key>,
    ) -> Result<(BTreeMap<Key, Record>, Vec<Unreadable>), Error> {
        let mut unreadable = Vec::new();
        loop {
            match self.newest(keys.clone()).await {
                Err(Error::Store(StoreError::Unreadable(bad)))
                    if bad.iter().any(|one| keys.contains(&one.key)) =>
                {
                    self.index().damaged(&bad);
                    keys.retain(|key| !bad.iter().any(|one| one.key == *key));
                    unreadable.extend(bad);
                }
                found => return Ok((found?, unreadable)),
            }
        }
    }

    pub(crate) async fn read_task(&self, key: &Key) -> Result<(Version, Task), Error> {
        self.refresh().await?;
        let found = self.newest([key.clone()].into()).await?.remove(key);
        let task = found.filter(|record| is_below(&record.key, Task::SCOPE));
        let task = task.and_then(|record| Some((record.version, self.task_in(&record)?)));
        task.ok_or_else(|| Error::NotFound(key.clone()))
    }

    pub(crate) async fn line(&self, key: &Key) -> Result<Line, Error> {
        self.refresh().await?;
        let line = self.index().line(key, self.now());
        line.map(|shown| shown.line).ok_or_else(|| Error::NotFound(key.clone()))
    }

    /// The same expectations in the words of a store. Where a page left an address, nothing stands for a team, and a
    /// store still names the version of that page, unless something is written there.
    pub(crate) fn as_the_store_sees(&self, writes: &[Write], mut expected: Vec<Expected>) -> Vec<Expected> {
        let index = self.index();
        for one in expected.iter_mut().filter(|one| one.version.is_none()) {
            if !writes.iter().any(|write| write.key == one.key) {
                one.version = index.names.went(&one.key).map(|page| page.version);
            }
        }
        expected
    }

    /// Writes all of it, or gives `None` if something moved since it was read.
    pub(crate) async fn commit(
        &self,
        who: &Who,
        writes: Vec<Write>,
        expected: Vec<Expected>,
    ) -> Result<Option<Committed>, Error> {
        let (views, unmoved) = self.along_with_views(who, &writes, &BTreeSet::new()).await?;
        // Whoever commits expects something of the page itself, and that comes first.
        let new = unmoved.into_iter().filter(|new| !expected.iter().any(|one| one.key == new.key));
        let new: Vec<Expected> = new.collect();
        let expected: Vec<Expected> = expected.into_iter().chain(new).collect();
        let accepting = self.by_mandates(who, &writes, &author(who)).await?;
        let own = writes.len();
        let mut writes = accepting.put(&writes);
        self.same_title_here(&mut writes);
        let (titles, unmoved) = self.same_titles(who, &writes).await?;
        let expected: Vec<Expected> = expected.into_iter().chain(unmoved).collect();
        let known = |key: &Key| expected.iter().any(|one| one.key == *key);
        let more: Vec<Expected> = accepting.expected.into_iter().filter(|new| !known(&new.key)).collect();
        let writes: Vec<Write> =
            writes.into_iter().chain(accepting.writes).chain(titles).chain(views).collect();
        let expected = self.as_the_store_sees(&writes, expected.into_iter().chain(more).collect());
        match self.store.commit(writes, expected, author(who)).await {
            Err(StoreError::Conflict { .. }) => Ok(None),
            done => {
                let mut done = done?;
                done.versions.truncate(own);
                self.stop_corrected(who).await;
                Ok(Some(done))
            }
        }
    }
}

/// What a caller may do. An agent never gets more than `work`, whatever its key says.
pub(crate) fn role(who: &Who) -> Role {
    if is_agent(who) { who.role.min(Role::Work) } else { who.role }
}

pub(crate) fn author(who: &Who) -> Author {
    let (name, session) = (Some(who.name.to_string()), Some(who.instance.clone()));
    let (agent, person) = if is_agent(who) { (name, None) } else { (None, name) };
    Author { agent, person, model: who.model.clone(), session }
}

pub(crate) fn is_ours(key: &Key) -> bool {
    key.as_str() == "sys" || is_below(key, "sys")
}

fn within(limit: usize, most: usize) -> Result<usize, Error> {
    if (1..=most).contains(&limit) {
        Ok(limit)
    } else {
        Err(Error::Invalid(format!("a limit of {limit} cannot be used: give 1 to {most}")))
    }
}
