//! Who did what, worked out from the versions of tasks, pages and decisions.
//!
//! What is remembered is only a list of places in the store, so it can be lost and made again, and nobody can write it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use factkeep_contract::{
    Act, Artifact, Asks, At, CommitId, Dependency, Folder, Key, Record, Review, Ruling, State, Store,
    StoreError, Suggestion, Task, Timestamp, Tip, TryAct, Version, is_views, place_of_views,
};
use factkeep_core::day_of;

use crate::Error;
use crate::asking::is_agent;
use crate::day::{came_from, day_there, may_be_ahead};
use crate::index::is_below;
use crate::index::names::Names;
use crate::mandates::name_in_words;
use crate::placing::is_draft;
use crate::shapes::{
    DayAsk, Did, Journal, JournalAsk, JournalEntry, Judged, PastDay, Role, TryDid, Who, WithoutThem,
};
use crate::team::{Team, is_ours};

/// How many entries one answer has, if nobody says, and the most.
const SHOWN: usize = 50;
const MOST: usize = 200;
/// How many entries of each kind a day that is over has.
const OF_A_DAY: usize = 100;
/// How many of what a mandate accepted on a day are named.
const SOME: usize = 3;
/// How many facts are read at once with all their versions.
const PART: usize = 500;
/// How many characters of a long text an entry has. The rest stands where it was written.
const LONGEST: usize = 2_000;
/// Who did it, if the store does not know.
const NOBODY: &str = "unknown";

/// What everyone did, up to a commit.
#[derive(Default)]
pub(crate) struct Log {
    upto: CommitId,
    /// The oldest first.
    done: Vec<Entry>,
    /// When each task last ended with a result. What it wrote until then stands in the entry of the task.
    ended: HashMap<Key, CommitId>,
    /// What mandates accepted, the oldest first. The journal does not tell of it.
    accepted: Vec<Accepted>,
}

/// A version that a mandate accepted.
struct Accepted {
    at: Timestamp,
    what: Dependency,
    mandate: Dependency,
}

impl Accepted {
    fn of(record: &Record) -> Option<Self> {
        let ruling = Ruling::read(&record.fact).filter(|ruling| ruling.accepted)?;
        let what = record.fact.rests_on.first()?.clone();
        Some(Self { at: record.recorded_at, what, mandate: ruling.mandate })
    }
}

/// One act of one commit.
struct Entry {
    commit: CommitId,
    /// Which one of its commit. It is the same whoever works it out, so a page of the journal can name it.
    place: usize,
    at: Timestamp,
    by: String,
    what: What,
}

enum What {
    /// A task that ended with a result or an answer.
    Ended(Dependency),
    /// A question to a person.
    Asked(Dependency),
    Learned(Dependency),
    /// The pages and facts of one commit.
    Changed(Vec<Change>),
    /// Pages that one commit moved to the trash. No task tells about them, or someone could hide them in their work.
    Trashed(Vec<Change>),
    /// How a collection is shown. No task tells about it either.
    Views(Dependency),
    /// A decision or a comment, and what it is about.
    Said {
        about: Dependency,
        act: Act,
        /// The comment with the words.
        words: Option<Dependency>,
        /// What it says itself, if it answers what someone wanted for a page.
        answer: Option<&'static str>,
        /// Whether the page went to the trash with it.
        went: bool,
    },
    /// Pages that somebody wants in the trash, or back from there. None of them went.
    Wanted(Asks, Vec<Change>),
    /// Something about other words that an agent tries.
    Tried {
        /// The suggestion.
        on: Dependency,
        did: TryDid,
        /// The page, in the version that this wrote, or else in the one that the agent read.
        page: Dependency,
        /// Whether it wrote that version.
        wrote: bool,
    },
}

/// A page or a fact that a commit wrote.
struct Change {
    at: Dependency,
    /// The task that it was made for.
    task: Option<Key>,
    /// The folder outside that it is a file of, as far as the bytes tell.
    folder: Option<Key>,
}

impl Entry {
    /// The same act with each page at its address of now.
    fn now(&self, names: &Names) -> Self {
        let link = |at: &Dependency| names.link(at);
        let all = |all: &[Change]| {
            let now = |change: &Change| Change {
                at: link(&change.at),
                task: change.task.clone(),
                folder: change.folder.clone(),
            };
            all.iter().map(now).collect()
        };
        let what = match &self.what {
            What::Ended(at) => What::Ended(at.clone()),
            What::Asked(at) => What::Asked(at.clone()),
            What::Learned(at) => What::Learned(link(at)),
            What::Changed(changes) => What::Changed(all(changes)),
            What::Trashed(changes) => What::Trashed(all(changes)),
            What::Wanted(asks, changes) => What::Wanted(*asks, all(changes)),
            What::Views(at) => What::Views(link(at)),
            What::Said { about, act, words, answer, went } => What::Said {
                about: link(about),
                act: *act,
                words: words.as_ref().map(link),
                answer: *answer,
                went: *went,
            },
            What::Tried { on, did, page, wrote } => {
                What::Tried { on: on.clone(), did: *did, page: link(page), wrote: *wrote }
            }
        };
        Self { commit: self.commit, place: self.place, at: self.at, by: self.by.clone(), what }
    }
}

/// What one commit did, sorted by what it is.
struct Commit {
    at: Timestamp,
    by: String,
    tasks: Vec<What>,
    learned: Vec<What>,
    changed: Vec<Change>,
    trashed: Vec<Change>,
    wanted: BTreeMap<Asks, Vec<Change>>,
    views: Vec<What>,
    tried: Vec<(Dependency, TryDid, Dependency)>,
    said: BTreeMap<Dependency, (Option<Act>, Option<Dependency>)>,
    /// What the answers of people say, by the version that each wrote.
    answered: BTreeMap<Dependency, &'static str>,
}

impl<S: Store> Team<S> {
    /// Who did what, the newest first. Needs `read`.
    pub async fn journal(&self, who: &Who, ask: &JournalAsk) -> Result<Journal, Error> {
        self.may(who, Role::Read, "looking at the journal")?;
        let limit = ask.limit.unwrap_or(SHOWN);
        if !(1..=MOST).contains(&limit) {
            return Err(Error::Invalid(format!("a limit of {limit} cannot be used: give 1 to {MOST}")));
        }
        let before = ask.before.as_deref().map(place).transpose()?;
        // Before the log, which then names each page as the index does.
        self.refresh().await?;
        let mut log = self.log.lock().await;
        self.go_on(&mut log).await?;
        let is_wanted = |entry: &&Entry| {
            before.is_none_or(|before| (entry.commit, entry.place) < before)
                && ask.by.as_ref().is_none_or(|by| *by == entry.by)
                && log.is_shown(entry)
                && self.may_hear(who, entry)
        };
        let mut shown: Vec<&Entry> = log.done.iter().rev().filter(is_wanted).take(limit + 1).collect();
        let has_more = shown.len() > limit;
        shown.truncate(limit);
        let next = shown.last().filter(|_| has_more).map(|last| format!("{}-{}", last.commit.0, last.place));
        let entries = self.in_words(&log, shown).await?;
        Ok(Journal { entries, next })
    }

    /// What a person did on a day that is over, and what mandates accepted then. Needs `read`, and a person. Nothing that
    /// came later is in it.
    pub async fn past_day(&self, who: &Who, ask: &DayAsk) -> Result<PastDay, Error> {
        self.may(who, Role::Read, "looking at a day")?;
        if is_agent(who) {
            return Err(Error::Invalid(format!(
                "`{}` is no person, and the day is one of a person: an agent looks at the journal",
                who.name
            )));
        }
        may_be_ahead(ask.offset)?;
        let day = ask.day.trim();
        let is_a_day = Timestamp::end_of_day(day, 0).is_ok_and(|end| day_of(end) == day);
        if !is_a_day || day >= day_there(self.now(), ask.offset).as_str() {
            return Err(Error::Invalid(format!(
                "`{day}` is no day that is over: give one before today, such as 2026-12-28"
            )));
        }
        self.refresh().await?;
        let mut log = self.log.lock().await;
        self.go_on(&mut log).await?;
        let is_then = |at: Timestamp| day_there(at, ask.offset) == day;
        let mine = |entry: &&Entry| {
            entry.by == who.name.as_str() && is_then(entry.at) && self.may_read_all(who, entry)
        };
        let mine: Vec<&Entry> = log.done.iter().rev().filter(mine).collect();
        let of = |is_one: fn(&What) -> bool| -> (Vec<&Entry>, usize) {
            let mut all: Vec<&Entry> = mine.iter().copied().filter(|entry| is_one(&entry.what)).collect();
            let total = all.len();
            all.truncate(OF_A_DAY);
            (all, total)
        };
        let (decided, decided_total) = of(decides);
        let (finished, finished_total) = of(|what| matches!(what, What::Ended(_)));
        Ok(PastDay {
            day: day.to_owned(),
            decided: self.in_words(&log, decided).await?,
            decided_total,
            finished: self.in_words(&log, finished).await?,
            finished_total,
            without: self.without_them(who, &log, &is_then).await?,
        })
    }

    /// What each mandate accepted on that day, as far as this person may read it.
    async fn without_them(
        &self,
        who: &Who,
        log: &Log,
        is_then: &(impl Fn(Timestamp) -> bool + Sync),
    ) -> Result<Vec<WithoutThem>, Error> {
        // The version of the mandate that accepted last on that day gives the title.
        let mut found: BTreeMap<Key, (Dependency, Vec<Dependency>)> = BTreeMap::new();
        {
            let index = self.index();
            let may = |key: &Key| self.sees_place(who, &index, key);
            let mut counted: BTreeSet<Dependency> = BTreeSet::new();
            for one in &log.accepted {
                let (what, mandate) = (index.names.link(&one.what), index.names.link(&one.mandate));
                // A page that moves takes its ruling along, and that accepts nothing new.
                if counted.insert(what.clone()) && is_then(one.at) && may(&what.key) && may(&mandate.key) {
                    let under = found.entry(mandate.key.clone()).or_insert((mandate.clone(), Vec::new()));
                    under.0 = mandate;
                    under.1.push(what);
                }
            }
        }
        let versions = self.versions_of(found.keys().cloned().collect()).await?;
        let without = found.into_iter().map(|(key, (at, mut all))| {
            let then = versions.get(&key).and_then(|all| all.iter().find(|one| one.version == at.version));
            let title = then.and_then(|then| Artifact::read(&then.fact)?.ok()).map(|page| page.title);
            let accepted = all.len();
            all.reverse();
            all.truncate(SOME);
            WithoutThem {
                title: title.unwrap_or_else(|| name_in_words(&key)),
                mandate: key,
                accepted,
                some: all,
            }
        });
        Ok(without.collect())
    }

    /// Whether this caller may read everything that an entry names.
    fn may_read_all(&self, who: &Who, entry: &Entry) -> bool {
        let index = self.index();
        let may = |at: &Dependency| self.sees_place(who, &index, &index.names.link(at).key);
        match &entry.what {
            What::Ended(at) | What::Asked(at) => {
                index.entry(&at.key).is_none_or(|entry| self.sees(who, &index, entry))
            }
            What::Learned(at) | What::Views(at) => may(at),
            What::Changed(all) | What::Trashed(all) | What::Wanted(_, all) => {
                all.iter().all(|change| may(&change.at))
            }
            What::Said { about, .. } => may(about),
            What::Tried { page, .. } => may(page) && self.may_hear(who, entry),
        }
    }

    /// These entries as people read them. Each has the titles that stood there then.
    async fn in_words(&self, log: &Log, shown: Vec<&Entry>) -> Result<Vec<JournalEntry>, Error> {
        // A page can have moved since the log named it.
        let shown: Vec<Entry> = {
            let index = self.index();
            shown.into_iter().map(|entry| entry.now(&index.names)).collect()
        };
        let named: BTreeSet<Key> =
            shown.iter().flat_map(|entry| log.reads(entry)).map(|at| at.key.clone()).collect();
        let versions = self.versions_of(named).await?;
        let mut keepers = BTreeMap::new();
        for folder in shown.iter().filter_map(|entry| log.folder(entry)) {
            if !keepers.contains_key(folder) {
                keepers.insert(folder.clone(), self.ever_kept(folder).await?);
            }
        }
        let index = self.index();
        let entries = shown.iter().filter_map(|entry| {
            // Anyone can write the same bytes again. Only who keeps the folder brings them from there.
            let folder = log.folder(entry).filter(|folder| keepers[*folder].contains(&entry.by)).cloned();
            Some(JournalEntry { folder, ..log.in_words(entry, &versions, &index.names)? })
        });
        Ok(entries.collect())
    }

    /// Whether this caller may read the page that an entry about a suggestion is for.
    fn may_hear(&self, who: &Who, entry: &Entry) -> bool {
        let What::Tried { on, .. } = &entry.what else { return true };
        Suggestion::of(&on.key).is_some_and(|(page, _)| self.reads_page(who, &page))
    }

    /// Adds what was written since the last time.
    async fn go_on(&self, log: &mut Log) -> Result<(), Error> {
        let is_wanted = |record: &Record| counts(&record.key) || Ruling::about(&record.key).is_some();
        let (news, upto) = self.news(log.upto, is_wanted).await?;
        let keys = news.into_iter().map(|record| record.key).collect();
        let mut commits: BTreeMap<CommitId, Commit> = BTreeMap::new();
        let mut accepted: Vec<(CommitId, Accepted)> = Vec::new();
        let all = self.versions_of(keys).await?;
        let index = self.index();
        for (key, versions) in &all {
            if Ruling::about(key).is_some() {
                let new = versions.iter().filter(|one| one.commit > log.upto && one.commit <= upto);
                accepted.extend(new.filter_map(|one| Some((one.commit, Accepted::of(one)?))));
                continue;
            }
            let mut before = None;
            for record in versions {
                // What came after this reading is for the next one.
                if record.commit > log.upto && record.commit <= upto {
                    commits.entry(record.commit).or_insert_with(|| Commit::of(record)).take(
                        record,
                        before,
                        &index.names,
                        &mut log.ended,
                    );
                }
                before = Some(record);
            }
        }
        for (commit, did) in commits {
            let (at, by) = (did.at, did.by.clone());
            let entry = |(place, what)| Entry { commit, place, at, by: by.clone(), what };
            log.done.extend(did.all().enumerate().map(entry));
        }
        accepted.sort_by_key(|(commit, _)| *commit);
        log.accepted.extend(accepted.into_iter().map(|(_, one)| one));
        log.upto = upto;
        Ok(())
    }

    /// Every version of these facts, without those that nobody can read.
    async fn versions_of(&self, keys: BTreeSet<Key>) -> Result<BTreeMap<Key, Vec<Record>>, Error> {
        let mut found = BTreeMap::new();
        let keys: Vec<Key> = keys.into_iter().collect();
        for part in keys.chunks(PART) {
            let mut part = part.to_vec();
            let histories = loop {
                match self.store().history(&part, At::Latest).await {
                    Err(StoreError::Unreadable(bad)) if bad.iter().any(|one| part.contains(&one.key)) => {
                        part.retain(|key| !bad.iter().any(|one| one.key == *key));
                    }
                    histories => break histories?,
                }
            };
            found.extend(part.into_iter().zip(histories));
        }
        Ok(found)
    }
}

/// Whether this is a decision of whoever did it.
fn decides(what: &What) -> bool {
    match what {
        What::Said { act, answer, .. } => *act != Act::Comment || answer.is_some(),
        What::Tried { did, .. } => !matches!(did, TryDid::Began | TryDid::Withdrew),
        _ => false,
    }
}

/// What a version says that answers whether its page may go to the trash, or come back. `None` if it is no answer, or if
/// the trash says it.
fn answer(before: &Record, record: &Record) -> Option<&'static str> {
    let asks = Artifact::asks(&before.fact)?;
    let page = |record: &Record| Artifact::read(&record.fact)?.ok();
    let (before, now) = (page(before)?, page(record)?);
    let trashed = now.trashed;
    // Someone who changed the words did more than answer.
    if now != (Artifact { asks: None, trashed, ..before }) {
        return None;
    }
    match (asks, trashed) {
        (Asks::Trash, true) => None,
        (Asks::Trash, false) => Some("Said no to the trash: it stays."),
        (Asks::Back, true) => Some("Said no to bringing it back: it stays in the trash."),
        (Asks::Back, false) => Some("Brought it back from the trash."),
    }
}

/// Whether the journal tells about this fact.
fn counts(key: &Key) -> bool {
    !is_ours(key)
        || [Task::SCOPE, Suggestion::SCOPE].iter().any(|scope| is_below(key, scope))
        || Review::is_review_key(key)
        || Folder::is_place(key)
}

fn at(record: &Record) -> Dependency {
    Dependency::new(record.key.clone(), record.version)
}

fn folder_of(record: &Record) -> Option<Key> {
    came_from(&Artifact::read(&record.fact)?.ok()?)
}

impl Commit {
    /// Nothing yet, by the one who wrote this record. All of a commit has one author and one time.
    fn of(record: &Record) -> Self {
        let by = record.by.agent.as_ref().or(record.by.person.as_ref());
        Self {
            at: record.recorded_at,
            by: by.map_or(NOBODY, String::as_str).to_owned(),
            tasks: Vec::new(),
            learned: Vec::new(),
            changed: Vec::new(),
            trashed: Vec::new(),
            wanted: BTreeMap::new(),
            views: Vec::new(),
            tried: Vec::new(),
            said: BTreeMap::new(),
            answered: BTreeMap::new(),
        }
    }

    fn take(
        &mut self,
        record: &Record,
        before: Option<&Record>,
        names: &Names,
        ended: &mut HashMap<Key, CommitId>,
    ) {
        if is_below(&record.key, Task::SCOPE) {
            let Some(task) = Task::read(&record.fact) else { return };
            let state = before.and_then(|before| Task::read(&before.fact)).map(|task| task.state);
            match task.state {
                State::Done if state != Some(State::Done) => {
                    ended.insert(record.key.clone(), record.commit);
                    self.tasks.push(What::Ended(at(record)));
                }
                State::Waiting(_) if !matches!(state, Some(State::Waiting(_))) => {
                    self.tasks.push(What::Asked(at(record)));
                }
                _ => {}
            }
        } else if is_below(&record.key, Suggestion::SCOPE) {
            let Some(one) = Suggestion::read(&record.fact) else { return };
            let Some(page) = record.fact.rests_on.first() else { return };
            let before = before.and_then(|before| Suggestion::read(&before.fact));
            // A result that is only named is no entry, and what a person says about it has one of its own.
            if let Some(did) = did_with(&one, before.as_ref()) {
                self.tried.push((at(record), did, page.clone()));
            }
        } else if Review::is_review_key(&record.key) {
            let Some(Ok(said)) = Review::read(&record.fact) else { return };
            let Some(about) = record.fact.rests_on.first() else { return };
            let known = self.said.entry(names.link(about)).or_default();
            match said.act {
                // A comment that someone settled has a new version, and says nothing new.
                Act::Comment if before.is_some() => {}
                Act::Comment => known.1 = Some(at(record)),
                act => known.0 = Some(act),
            }
        } else if Tip::read(&record.fact).is_some() {
            self.learned.push(What::Learned(at(record)));
        } else if is_views(&record.key) {
            self.views.push(What::Views(at(record)));
        } else if let Some(asks) = Artifact::asks(&record.fact) {
            let change = Change { at: at(record), task: None, folder: folder_of(record) };
            self.wanted.entry(asks).or_default().push(change);
        } else if let Some(answer) = before.and_then(|before| answer(before, record)) {
            // Often a decision in the same commit is about this version too, and both are one act.
            self.said.entry(at(record)).or_default();
            self.answered.insert(at(record), answer);
        } else if Artifact::is_trashed(&record.fact)
            && !before.is_some_and(|old| Artifact::is_trashed(&old.fact))
        {
            self.trashed.push(Change { at: at(record), task: None, folder: folder_of(record) });
        } else {
            let task =
                record.fact.evidence.iter().find_map(|from| {
                    Key::parse(&from.source).ok().filter(|task| is_below(task, Task::SCOPE))
                });
            self.changed.push(Change { at: at(record), task, folder: folder_of(record) });
        }
    }

    fn all(mut self) -> impl Iterator<Item = What> {
        // A yes to other words writes the page and its approval in the same commit. All of it is one act.
        let tried: Vec<What> = std::mem::take(&mut self.tried)
            .into_iter()
            .map(|(on, did, page)| {
                let wrote = matches!(did, TryDid::Yes | TryDid::TookBack);
                let new = self.changed.first().filter(|_| wrote).map(|change| change.at.clone());
                if wrote {
                    self.changed.clear();
                    self.said.clear();
                }
                What::Tried { on, did, wrote: new.is_some(), page: new.unwrap_or(page) }
            })
            .collect();
        let said_yes = |(_, (act, _)): &(&Dependency, &(Option<Act>, _))| *act == Some(Act::Approve);
        let approved: BTreeSet<Dependency> =
            self.said.iter().filter(said_yes).map(|(about, _)| about.clone()).collect();
        // A yes that puts a draft at its place is one act, and the page says it.
        let placed = self.changed.len();
        self.changed.retain(|change| !approved.contains(&change.at));
        if self.changed.len() < placed {
            self.said.retain(|about, _| !(is_draft(&about.key) && approved.contains(about)));
        }
        // So is a yes to the trash.
        let gone: BTreeSet<Dependency> = self
            .trashed
            .iter()
            .map(|change| &change.at)
            .filter(|at| approved.contains(at))
            .cloned()
            .collect();
        self.trashed.retain(|change| !gone.contains(&change.at));
        // Taking back a yes that put a draft at its place moves the page to the trash. That is one act too.
        let back: BTreeSet<Dependency> = self
            .said
            .iter()
            .filter(|(_, (act, _))| *act == Some(Act::TakeBack))
            .map(|(about, _)| about.clone())
            .collect();
        if back.iter().any(|about| is_draft(&about.key)) {
            // The trash comes right after the version that was at its place.
            let before =
                |at: &Dependency| Dependency::new(at.key.clone(), Version(at.version.0.saturating_sub(1)));
            self.trashed.retain(|change| !back.contains(&before(&change.at)));
            self.said.retain(|about, _| is_draft(&about.key) || !back.contains(about));
        }
        let changed = (!self.changed.is_empty()).then_some(What::Changed(self.changed));
        let trashed = (!self.trashed.is_empty()).then_some(What::Trashed(self.trashed));
        let wanted = self.wanted.into_iter().map(|(asks, all)| What::Wanted(asks, all));
        let answered = self.answered;
        let said = self.said.into_iter().filter_map(move |(about, (act, words))| {
            let answer = answered.get(&about).copied();
            // Settling a comment is neither.
            let act = act.or_else(|| (words.is_some() || answer.is_some()).then_some(Act::Comment))?;
            let went = gone.contains(&about);
            Some(What::Said { about, act, words, answer, went })
        });
        let work = self.tasks.into_iter().chain(self.learned).chain(changed).chain(trashed).chain(wanted);
        work.chain(self.views).chain(tried).chain(said)
    }
}

impl Log {
    /// What must be read to say this in words. Of many pages, only the first gives its title.
    fn reads<'a>(&self, entry: &'a Entry) -> Vec<&'a Dependency> {
        match &entry.what {
            What::Ended(at) | What::Asked(at) | What::Learned(at) | What::Views(at) => vec![at],
            What::Changed(all) => self.left(entry.commit, all).take(1).map(|change| &change.at).collect(),
            What::Trashed(all) | What::Wanted(_, all) => {
                all.iter().take(1).map(|change| &change.at).collect()
            }
            What::Said { about, words, .. } => std::iter::once(about).chain(words).collect(),
            What::Tried { on, page, .. } => vec![on, page],
        }
    }

    /// What no task tells about.
    fn left<'a>(&self, commit: CommitId, all: &'a [Change]) -> impl Iterator<Item = &'a Change> {
        all.iter().filter(move |change| !self.is_told(commit, change.task.as_ref()))
    }

    /// The folder that all pages of this entry are files of.
    fn folder<'a>(&self, entry: &'a Entry) -> Option<&'a Key> {
        let all: Vec<&Change> = match &entry.what {
            What::Changed(all) => self.left(entry.commit, all).collect(),
            What::Trashed(all) | What::Wanted(_, all) => all.iter().collect(),
            _ => return None,
        };
        let folder = all.first()?.folder.as_ref()?;
        all.iter().all(|change| change.folder.as_ref() == Some(folder)).then_some(folder)
    }

    /// What this version was made for is told by the task, once that ended.
    fn is_told(&self, commit: CommitId, task: Option<&Key>) -> bool {
        task.and_then(|task| self.ended.get(task)).is_some_and(|ended| commit <= *ended)
    }

    fn is_shown(&self, entry: &Entry) -> bool {
        match &entry.what {
            What::Changed(all) => self.left(entry.commit, all).next().is_some(),
            _ => true,
        }
    }

    fn in_words(
        &self,
        entry: &Entry,
        versions: &BTreeMap<Key, Vec<Record>>,
        names: &Names,
    ) -> Option<JournalEntry> {
        let read =
            |at: &Dependency| versions.get(&at.key)?.iter().find(|record| record.version == at.version);
        let new = |act, title| JournalEntry {
            at: entry.at,
            by: entry.by.clone(),
            act,
            title,
            words: String::new(),
            pages: Vec::new(),
            folder: None,
            task: None,
            under: None,
            judged: None,
            trashed: false,
            asks: None,
            suggestion: None,
            tried: None,
            wrote: false,
        };
        Some(match &entry.what {
            What::Ended(at) => {
                let record = read(at)?;
                let task = names.task(Task::read(&record.fact)?, record.commit);
                let under = task.under.as_ref().map(|under| under.page.key.clone());
                let answered = task.under.and_then(|under| Some((under.page, under.answer?)));
                let (words, pages) = match answered {
                    Some((page, answer)) => {
                        let others = answer.rests_on.into_iter().filter(|other| other.key != page.key);
                        (answer.text, std::iter::once(page.clone()).chain(others).collect())
                    }
                    // How a collection is shown has an entry of its own.
                    None => {
                        let pages = task.outputs.into_iter().filter(|page| !is_views(&page.key)).collect();
                        (task.note, pages)
                    }
                };
                let (task_key, wrote) = (Some(at.key.clone()), under.is_none());
                JournalEntry {
                    words: cut(words),
                    pages,
                    task: task_key,
                    under,
                    wrote,
                    ..new(Did::Did, task.title)
                }
            }
            What::Asked(at) => {
                let record = read(at)?;
                let task = names.task(Task::read(&record.fact)?, record.commit);
                let State::Waiting(question) = task.state else { return None };
                let pages = task.outputs;
                let task_key = Some(at.key.clone());
                JournalEntry { words: cut(question), pages, task: task_key, ..new(Did::NotSure, task.title) }
            }
            What::Learned(at) => {
                let record = read(at)?;
                let words = Tip::read(&record.fact)?.map(|tip| tip.what).unwrap_or_default();
                JournalEntry { words, pages: vec![at.clone()], ..new(Did::Learned, title(record)) }
            }
            What::Changed(all) => {
                let pages: Vec<Dependency> =
                    self.left(entry.commit, all).map(|change| change.at.clone()).collect();
                let record = read(pages.first()?)?;
                let title = title(record);
                JournalEntry { pages, wrote: true, ..new(Did::Did, title) }
            }
            What::Views(at) => {
                let title =
                    place_of_views(&at.key).map_or("the whole space".into(), |place| place.to_string());
                JournalEntry { words: format!("changed how {title} is shown"), ..new(Did::Did, title) }
            }
            What::Trashed(all) => {
                let title = title(read(&all.first()?.at)?);
                let pages = all.iter().map(|change| change.at.clone()).collect();
                JournalEntry { pages, trashed: true, ..new(Did::Did, title) }
            }
            What::Wanted(asks, all) => {
                let title = title(read(&all.first()?.at)?);
                let pages = all.iter().map(|change| change.at.clone()).collect();
                JournalEntry { pages, asks: Some(*asks), ..new(Did::Did, title) }
            }
            What::Said { about, act, words, answer, went } => {
                let (record, comment) = (read(about)?, words.as_ref().and_then(read));
                let judged = match act {
                    Act::Approve => Some(Judged::Approved),
                    Act::LetOn => Some(Judged::LetOn),
                    Act::Refuse => Some(Judged::Refused),
                    Act::TakeBack => Some(Judged::Waiting),
                    Act::Comment => None,
                };
                let words = comment.map(|comment| comment.fact.text.clone());
                let words = words.or(answer.map(str::to_owned)).unwrap_or_default();
                let pages = vec![about.clone()];
                JournalEntry {
                    words: cut(words),
                    pages,
                    judged,
                    trashed: *went,
                    ..new(Did::Did, title(record))
                }
            }
            What::Tried { on, did, page, wrote } => {
                let (one, record) = (Suggestion::read(&read(on)?.fact)?, read(page)?);
                let words = match did {
                    TryDid::Began => one.why,
                    // The page says how many results there were, and how many were good.
                    TryDid::Yes => {
                        let on = format!("{}@{}", on.key, on.version.0);
                        let from = record.fact.evidence.iter().find(|from| from.source == on);
                        from.and_then(|from| from.quote.clone()).unwrap_or_default()
                    }
                    TryDid::Withdrew => String::new(),
                    TryDid::Longer | TryDid::No | TryDid::TookBack => {
                        one.said.map(|said| said.text).unwrap_or_default()
                    }
                };
                JournalEntry {
                    words: cut(words),
                    pages: vec![page.clone()],
                    suggestion: Some(on.key.clone()),
                    tried: Some(*did),
                    wrote: *wrote,
                    ..new(Did::Did, title(record))
                }
            }
        })
    }
}

/// What this version of a suggestion says that the one before did not. `None` if it only names a result.
fn did_with(one: &Suggestion, before: Option<&Suggestion>) -> Option<TryDid> {
    let Some(before) = before else { return Some(TryDid::Began) };
    if one.withdrawn && !before.withdrawn {
        return Some(TryDid::Withdrew);
    }
    let said = one.said.as_ref().filter(|said| before.said.as_ref() != Some(said))?;
    Some(match said.act {
        TryAct::Yes => TryDid::Yes,
        TryAct::Longer => TryDid::Longer,
        TryAct::No => TryDid::No,
        TryAct::TakeBack => TryDid::TookBack,
    })
}

/// What a person calls a fact, in this version.
fn title(record: &Record) -> String {
    let named = Artifact::read(&record.fact).and_then(Result::ok).map(|page| page.title);
    let named = named.or_else(|| Tip::read(&record.fact).and_then(Result::ok).map(|tip| tip.title));
    let named = named.or_else(|| Some(record.fact.text.clone()).filter(|text| !text.trim().is_empty()));
    named.map_or_else(|| record.key.to_string(), cut)
}

fn cut(text: String) -> String {
    match text.char_indices().nth(LONGEST) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text,
    }
}

/// Reads `before`.
fn place(text: &str) -> Result<(CommitId, usize), Error> {
    let read = || {
        let (commit, place) = text.split_once('-')?;
        Some((CommitId(commit.parse().ok()?), place.parse().ok()?))
    };
    read().ok_or_else(|| {
        Error::Invalid(
            "`before` is not from here: give what `next` said, or leave it out for the newest".into(),
        )
    })
}
