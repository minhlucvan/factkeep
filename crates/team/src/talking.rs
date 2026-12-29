//! Threads: people and agents talk about a page in one place, and one of them can be asked there.
//!
//! A thread is a comment with what replies to it, or a question to an agent from before there were threads.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, At, Closed, Dependency, Expected, Fact, Input, Key, Kind, PageQuestion, Place, Record, Review,
    State, Status, Store, StoreError, Task, Version, Write,
};
use factkeep_core::{OnlyPeople, day_of};

use crate::Error;
use crate::asking::{for_someone, is_agent};
use crate::claiming::{needed, the_end};
use crate::index::by_a_person;
use crate::index::is_below;
use crate::index::talks::thread_on;
use crate::reviewing::{settled, stands, turned};
use crate::shapes::{
    AskedAgent, BeginThread, Mentioned, NewTask, PageAt, ReplyInThread, Role, Said, SaidInThread, Thread,
    Threads, ThreadsAsk, TurnThread, Who,
};
use crate::team::{ROUNDS, Team, role};
use crate::under::in_a_line;

/// How many threads one answer shows.
const SHOWN: usize = 100;
/// How many one comment may name.
const MOST_NAMED: usize = 10;
/// In how many threads one agent may name people on one day, in UTC.
const NAMED_A_DAY: usize = 20;

/// What began a thread.
enum Began {
    Comment { first: Box<Record>, said: Review },
    Question(Box<Task>),
}

/// A thread before something happens to it.
struct Standing {
    key: Key,
    /// The newest version of what began it.
    version: Version,
    page: Dependency,
    began: Began,
    is_open: bool,
}

/// Whom a comment names.
#[derive(Default)]
struct Names {
    all: Vec<Key>,
    agents: Vec<Key>,
}

/// What someone says, before it is written.
struct Words<'a> {
    page: &'a Dependency,
    /// The thread that it goes on with.
    to: Option<&'a Key>,
    text: &'a str,
    at: Option<Place>,
    named: &'a Names,
    /// What was said before.
    so_far: String,
}

/// A comment that is written with other things.
pub(crate) struct Beside {
    /// The version of the page that it begins a thread on.
    pub about: Option<Version>,
    /// Or the thread that it goes on with.
    pub to: Option<Key>,
    pub text: String,
    pub at: Option<Place>,
}

impl<S: Store> Team<S> {
    /// Begins a thread on a page, or on marked words of it. Needs `work`.
    pub async fn begin_thread(&self, who: &Who, ask: &BeginThread) -> Result<SaidInThread, Error> {
        self.may_work(who, "saying something about a page").await?;
        let text = needed(&ask.text, "the text")?;
        self.refresh().await?;
        let Some(asked) = &ask.key else {
            return Err(Error::Invalid("name the page that you mean, as `key`".into()));
        };
        let page = Dependency::new(self.a_page_for(who, asked)?, ask.saw);
        let named = self.names(who, &page.key, &ask.mentions)?;
        let versions = self.history(std::slice::from_ref(&page.key)).await?.concat();
        let seen = versions.iter().find(|record| record.version == ask.saw).ok_or_else(|| {
            Error::Invalid(format!("`{}` has no version {}: name the version you read", page.key, ask.saw.0))
        })?;
        if let Some(at) = &ask.at {
            stands(seen, at)?;
        }
        let words = || Words {
            page: &page,
            to: None,
            text: &text,
            at: ask.at.clone(),
            named: &named,
            so_far: ask.at.as_ref().map(marked).unwrap_or_default(),
        };
        for _ in 0..ROUNDS {
            if let Some(said) = self.say(who, words(), Vec::new(), Vec::new()).await? {
                return Ok(said);
            }
        }
        Err(Error::Busy)
    }

    /// Goes on with a thread. If it was resolved, a person opens it by that, and an agent does not. Needs `work`.
    pub async fn reply_in_thread(&self, who: &Who, ask: &ReplyInThread) -> Result<SaidInThread, Error> {
        self.may_work(who, "replying in a thread").await?;
        let text = needed(&ask.text, "the text")?;
        for _ in 0..ROUNDS {
            let thread = self.thread(who, &ask.thread).await?;
            let named = self.names(who, &thread.page.key, &ask.mentions)?;
            let mut writes = Vec::new();
            // What an agent says there leaves it resolved. Else two agents could keep a page open for ever.
            if !thread.is_open && !is_agent(who) {
                writes = self.turning(who, &thread, true).await?.0;
            }
            // Whoever resolves it now has not read this.
            let expected = vec![Expected { key: thread.key.clone(), version: Some(thread.version) }];
            let so_far =
                if named.agents.is_empty() { String::new() } else { self.so_far(who, &thread).await? };
            let words = Words {
                page: &thread.page,
                to: Some(&thread.key),
                text: &text,
                at: None,
                named: &named,
                so_far,
            };
            if let Some(said) = self.say(who, words, writes, expected).await? {
                return Ok(said);
            }
        }
        Err(Error::Busy)
    }

    /// Resolves a thread. Needs a person with `work`: whoever began it, or one who may approve. One that began with a
    /// question to an agent needs no more than `work`.
    pub async fn resolve_thread(&self, who: &Who, ask: &TurnThread) -> Result<Thread, Error> {
        self.turn_thread(who, &ask.thread, false).await
    }

    /// Opens it again. Needs the same.
    pub async fn open_thread_again(&self, who: &Who, ask: &TurnThread) -> Result<Thread, Error> {
        self.turn_thread(who, &ask.thread, true).await
    }

    async fn turn_thread(&self, who: &Who, key: &Key, open: bool) -> Result<Thread, Error> {
        self.may_as_a_person(who, OnlyPeople::ResolveThread)?;
        for _ in 0..ROUNDS {
            let thread = self.thread(who, key).await?;
            if !may_turn(who, &thread.began) {
                let by = match &thread.began {
                    Began::Comment { first, .. } => said_by(first),
                    Began::Question(task) => task.asked_by.clone(),
                };
                return Err(Error::Invalid(format!(
                    "{by} began this thread, so only they or someone who may approve resolves it or opens it again"
                )));
            }
            if thread.is_open != open {
                let (writes, expected) = self.turning(who, &thread, open).await?;
                if self.commit(who, writes, expected).await?.is_none() {
                    continue;
                }
            }
            let all = self.threads_on(who, &thread.page.key).await?;
            return all
                .into_iter()
                .find(|one| one.thread == thread.key)
                .ok_or_else(|| Error::NotFound(key.clone()));
        }
        Err(Error::Busy)
    }

    /// The threads of a page. Needs `read`.
    pub async fn threads(&self, who: &Who, ask: &ThreadsAsk) -> Result<Threads, Error> {
        self.may(who, Role::Read, "reading the threads of a page")?;
        self.refresh().await?;
        let page = self.a_page_for(who, &ask.page)?;
        let newest = self.index().newest(&page);
        let all = self.threads_on(who, &page).await?;
        let (resolved, open): (Vec<_>, Vec<_>) = all.into_iter().partition(|one| one.resolved.is_some());
        let counts = (open.len(), resolved.len());
        let mut threads = if ask.resolved { resolved } else { open };
        threads.truncate(SHOWN);
        Ok(Threads { threads, open: counts.0, resolved: counts.1, newest })
    }

    /// The open threads in which someone named this person, the last first.
    pub(crate) async fn mentions(&self, who: &Who) -> Result<Vec<Mentioned>, Error> {
        let named = {
            let index = self.index();
            let mut named = index.names_in_talks(&who.name);
            named.retain(|one| self.sees_place(who, &index, &one.page));
            named
        };
        let keys: Vec<Key> = named.iter().map(|one| one.said.clone()).collect();
        let histories = self.comments(keys).await?;
        let told = |one: crate::index::talks::Named| {
            let first = histories.get(&one.said)?.first()?;
            let page = self.index().names.about(&one.page, &first.fact.rests_on)?;
            let (by, at, text) = (said_by(first), first.recorded_at, first.fact.text.clone());
            Some(Mentioned { thread: one.thread, page, by, at, text })
        };
        let mut found: Vec<Mentioned> = named.into_iter().filter_map(told).collect();
        found.sort_by_key(|one| Reverse(one.at));
        Ok(found)
    }

    /// Comments on one page that name nobody, for a commit that does more. Each goes on with a thread, or begins one.
    pub(crate) async fn comments_beside(
        &self,
        who: &Who,
        page: &Key,
        all: Vec<Beside>,
    ) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let (mut writes, mut expected) = (Vec::new(), Vec::new());
        let taken = if all.is_empty() { BTreeSet::new() } else { self.reviews(page).await? };
        let free = (1..).map(|number| Review::comment_key(page, number)).filter(|key| !taken.contains(key));
        for (Beside { about, to, text, at }, said) in all.into_iter().zip(free) {
            let about = match (&to, about) {
                (Some(to), _) => {
                    let thread = self.thread(who, to).await?;
                    if thread.page.key != *page {
                        return Err(Error::Invalid(format!(
                            "`{to}` is no thread on `{page}`: name one of its own"
                        )));
                    }
                    expected.push(Expected { key: thread.key, version: Some(thread.version) });
                    thread.page
                }
                (None, Some(version)) => Dependency::new(page.clone(), version),
                (None, None) => continue,
            };
            let review = Review { at, to, ..Review::new(Act::Comment, who.name.to_string()) };
            let mut fact = Fact::new(review.to_value(), Kind::Asserted, Status::Proposed);
            fact.rests_on = vec![about];
            fact.text = text;
            // Another page could have stood here, with a comment of the same number.
            let there = self.store().history(std::slice::from_ref(&said), At::Latest).await?.concat();
            writes.push(Write { anew: !there.is_empty(), ..Write::new(said.clone(), fact) });
            expected.push(Expected { key: said, version: None });
        }
        // Two answers in one thread expect it once.
        expected.sort_by(|one, other| one.key.cmp(&other.key));
        expected.dedup();
        Ok((writes, expected))
    }

    /// Writes one comment, with the questions to the agents that it names. `None` means that something moved.
    async fn say(
        &self,
        who: &Who,
        words: Words<'_>,
        mut writes: Vec<Write>,
        mut expected: Vec<Expected>,
    ) -> Result<Option<SaidInThread>, Error> {
        let Words { page, to, text, at, named, so_far } = words;
        self.may_name_more(who, to, named)?;
        let said = self.free_comment(&page.key).await?;
        let thread = to.unwrap_or(&said).clone();
        let review = Review {
            at,
            to: to.cloned(),
            mentions: named.all.clone(),
            ..Review::new(Act::Comment, who.name.to_string())
        };
        let mut fact = Fact::new(review.to_value(), Kind::Asserted, Status::Proposed);
        fact.rests_on = vec![page.clone()];
        text.clone_into(&mut fact.text);
        // Another page could have stood here, with a comment of the same number.
        let anew = !self.store().history(std::slice::from_ref(&said), At::Latest).await?.concat().is_empty();
        writes.push(Write { anew, ..Write::new(said.clone(), fact) });
        expected.push(Expected { key: said.clone(), version: None });
        let mut questions = Vec::new();
        if !named.agents.is_empty() {
            let ask = |(number, agent): (usize, &Key)| NewTask {
                name: format!("question-{}", number + 1),
                title: in_a_line(text),
                goal: text.to_owned(),
                agent: Some(agent.clone()),
                after: Vec::new(),
                inputs: vec![Input { key: page.key.clone(), version: Some(page.version), newest: false }],
                scope: None,
                locks: Vec::new(),
                needs_tip: false,
                needs_yes: false,
                gives: Vec::new(),
                page: None,
                until: None,
                reason: None,
            };
            let new: Vec<NewTask> = named.agents.iter().enumerate().map(ask).collect();
            let making = self.make(who, &new, None).await?;
            let under = PageQuestion {
                page: page.clone(),
                answer: None,
                closed: None,
                thread: Some(thread.clone()),
                so_far: the_end(so_far),
            };
            for mut write in making.writes {
                if let Some(mut task) = Task::read(&write.fact) {
                    task.under = Some(under.clone());
                    write.fact = task.fact();
                }
                writes.push(write);
            }
            expected.extend(making.expected);
            questions = making.keys;
        }
        if self.commit(who, writes, expected).await?.is_none() {
            return Ok(None);
        }
        let id = self.index().id(&page.key).cloned();
        let page = PageAt { id, key: page.key.clone(), version: page.version };
        Ok(Some(SaidInThread { page, thread, said, questions }))
    }

    /// The writes that resolve a thread or open it again, with the questions in it.
    ///
    /// Nobody needs an answer in a thread that is resolved, so a question without one is over, and stays so.
    async fn turning(
        &self,
        who: &Who,
        thread: &Standing,
        open: bool,
    ) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let mut writes = Vec::new();
        if let Began::Comment { first, said } = &thread.began {
            writes.push(Write::new(thread.key.clone(), turned(first, said.clone(), who, open)));
        }
        let mut expected = vec![Expected { key: thread.key.clone(), version: Some(thread.version) }];
        let keys = self.index().questions_on(&thread.page.key);
        for (key, record) in self.newest(keys.into_iter().collect()).await? {
            let Some(mut task) = self.task_in(&record) else { continue };
            let Some(under) = &mut task.under else { continue };
            let is_first = key == thread.key;
            let in_it = under.thread.as_ref().is_some_and(|to| thread_on(&thread.page.key, to) == thread.key);
            if !is_first && !in_it || under.closed.is_none() == open {
                continue;
            }
            let by = who.name.to_string();
            if open {
                if under.answer.is_none() && !is_first {
                    continue;
                }
                under.closed = None;
            } else {
                under.closed = Some(Closed { by: by.clone(), at: self.now() });
                if !matches!(task.state, State::Done | State::Dropped(_)) {
                    task.state = State::Dropped(format!("{by} resolved the thread"));
                }
            }
            if !is_first {
                expected.push(Expected { key: key.clone(), version: Some(record.version) });
            }
            writes.push(Write::new(key, task.fact()));
        }
        Ok((writes, expected))
    }

    /// The thread with this key. Whoever may not read its page hears that there is none.
    async fn thread(&self, who: &Who, key: &Key) -> Result<Standing, Error> {
        self.refresh().await?;
        let missing = || Error::NotFound(key.clone());
        let may_read = |page: &Key| self.a_page_for(who, page).is_ok_and(|now| now == *page);
        if is_below(key, Task::SCOPE) {
            let (version, task) = self.read_task(key).await?;
            let Some(under) = task.under.clone().filter(|under| may_read(&under.page.key)) else {
                return Err(missing());
            };
            if let Some(thread) = under.thread {
                return Err(not_the_first(key, &thread_on(&under.page.key, &thread)));
            }
            let is_open = under.closed.is_none();
            let began = Began::Question(Box::new(task));
            return Ok(Standing { key: key.clone(), version, page: under.page, began, is_open });
        }
        let now = self.index().place_now(key);
        let (page, _) = Review::comments_on(&now).filter(|(page, _)| may_read(page)).ok_or_else(missing)?;
        let versions = self.comments(vec![now.clone()]).await?.remove(&now).unwrap_or_default();
        let (Some(first), Some(last)) = (versions.first(), versions.last()) else { return Err(missing()) };
        let said = Review::read(&first.fact).and_then(Result::ok).filter(|said| said.act == Act::Comment);
        let said = said.ok_or_else(missing)?;
        if let Some(to) = &said.to {
            return Err(not_the_first(key, &thread_on(&page, to)));
        }
        let about = self.index().names.about(&page, &first.fact.rests_on).ok_or_else(missing)?;
        Ok(Standing {
            key: now,
            version: last.version,
            page: about,
            is_open: settled(&versions).is_none(),
            began: Began::Comment { first: Box::new(first.clone()), said },
        })
    }

    /// Whom someone names. An agent is asked by it, so only a person does that, and a person must be able to read it.
    fn names(&self, who: &Who, page: &Key, mentions: &[Key]) -> Result<Names, Error> {
        let mut names = Names::default();
        for name in mentions {
            for_someone(name)?;
            if names.all.contains(name) {
                continue;
            }
            if is_below(name, "agents") {
                if is_agent(who) {
                    return Err(Error::Invalid(format!(
                        "only a person asks an agent in a thread, and `{}` is an agent: say it without `{name}` in \
                         `mentions`",
                        who.name
                    )));
                }
                names.agents.push(name.clone());
            }
            self.may_be_named(who, page, name)?;
            names.all.push(name.clone());
        }
        if names.all.len() > MOST_NAMED {
            return Err(Error::Invalid(format!("one comment names at most {MOST_NAMED}: name fewer")));
        }
        Ok(names)
    }

    /// Refuses a person or an agent that may not read the page: they would never see it, or learn what is on it.
    pub(crate) fn may_be_named(&self, who: &Who, page: &Key, name: &Key) -> Result<(), Error> {
        let them = Who { name: name.clone(), role: Role::Read, ..who.clone() };
        if self.a_fact_for(&them, page).is_ok() {
            return Ok(());
        }
        Err(Error::Invalid(format!(
            "`{name}` may not read this page, so they would never see it: name someone who may"
        )))
    }

    /// Whoever is named finds it in their day, so an agent names people in only so many threads a day.
    fn may_name_more(&self, who: &Who, thread: Option<&Key>, named: &Names) -> Result<(), Error> {
        if !is_agent(who) || named.all.is_empty() {
            return Ok(());
        }
        let threads = self.index().threads_naming_people(&who.name, &day_of(self.now()));
        if threads.len() < NAMED_A_DAY || thread.is_some_and(|thread| threads.contains(thread)) {
            return Ok(());
        }
        Err(Error::Invalid(format!(
            "`{}` has named people in {NAMED_A_DAY} threads today, and more would bury what matters: say it without \
             `mentions`, or in one of those threads",
            who.name
        )))
    }

    /// What was said in an open thread of this page, for whoever gets one more answer in it as their work.
    pub(crate) async fn said_so_far(&self, who: &Who, thread: &Key, page: &Key) -> Result<String, Error> {
        let thread = self.thread(who, thread).await?;
        if thread.page.key != *page {
            return Err(Error::Invalid(format!(
                "`{}` is no thread on `{page}`: name one of its own",
                thread.key
            )));
        }
        if !thread.is_open {
            return Err(Error::Invalid(format!(
                "`{}` is resolved: open it again first, or send your words without `thread`",
                thread.key
            )));
        }
        let said = self.so_far(who, &thread).await?;
        Ok(format!("it is an answer to this:\n\n{said}\n\nThe answer: "))
    }

    /// What was said in a thread, for an agent that is asked there.
    async fn so_far(&self, who: &Who, thread: &Standing) -> Result<String, Error> {
        let all = self.threads_on(who, &thread.page.key).await?;
        let Some(thread) = all.into_iter().find(|one| one.thread == thread.key) else {
            return Ok(String::new());
        };
        let mut text = thread.at.as_ref().map(marked).unwrap_or_default();
        for said in &thread.said {
            text += &format!("{}: {}\n\n", said.by, said.text);
        }
        Ok(text.trim_end().to_owned())
    }

    /// Every version of these comments that anyone can read.
    async fn comments(&self, mut keys: Vec<Key>) -> Result<BTreeMap<Key, Vec<Record>>, Error> {
        loop {
            match self.history(&keys).await {
                Err(StoreError::Unreadable(bad)) if bad.iter().any(|one| keys.contains(&one.key)) => {
                    keys.retain(|key| !bad.iter().any(|one| one.key == *key));
                }
                found => return Ok(keys.into_iter().zip(found?).collect()),
            }
        }
    }

    /// Every thread of this page, the one that began last first.
    async fn threads_on(&self, who: &Who, page: &Key) -> Result<Vec<Thread>, Error> {
        self.refresh().await?;
        let mut keys: Vec<(u64, Key)> = Vec::new();
        for key in self.reviews(page).await? {
            if let Some((of, number)) = Review::comments_on(&key)
                && of == *page
            {
                keys.push((number, key));
            }
        }
        let histories = self.comments(keys.into_iter().map(|(_, key)| key).collect()).await?;
        let questions = self.index().questions_on(page);
        let (questions, _) = self.readable(questions.into_iter().collect()).await?;
        let mut threads: BTreeMap<Key, Thread> = BTreeMap::new();
        let mut later: Vec<(Key, Said)> = Vec::new();
        for (key, versions) in &histories {
            let (Some(first), Some(last)) = (versions.first(), versions.last()) else { continue };
            let Some(said) = Review::read(&first.fact).and_then(Result::ok) else { continue };
            // What another page left here is not of this one.
            let Some(about) = self.index().names.about(page, &first.fact.rests_on) else { continue };
            if said.act != Act::Comment {
                continue;
            }
            let words = Said {
                key: key.clone(),
                version: last.version,
                by: said_by(first),
                at: first.recorded_at,
                text: first.fact.text.clone(),
                mentions: said.mentions.clone(),
                is_answer: false,
                rests_on: Vec::new(),
                work: Vec::new(),
                kept: None,
                doc: None,
                links: None,
            };
            if let Some(to) = &said.to {
                later.push((thread_on(page, to), words));
                continue;
            }
            let resolved =
                settled(versions).map(|record| Closed { by: said_by(record), at: record.recorded_at });
            let at = said.at.clone();
            let may_resolve = may_turn(who, &Began::Comment { first: Box::new(first.clone()), said });
            let thread = Thread {
                thread: key.clone(),
                about: about.version,
                at,
                said: vec![words],
                asked: Vec::new(),
                resolved,
                may_resolve,
            };
            threads.insert(key.clone(), thread);
        }
        let mut asked: Vec<(Key, AskedAgent)> = Vec::new();
        let now = self.now();
        for (key, record) in &questions {
            let Some(task) = self.task_in(record) else { continue };
            let Some(under) = &task.under else { continue };
            let thread = under.thread.as_ref().map_or_else(|| key.clone(), |to| thread_on(page, to));
            if under.thread.is_none() {
                let first = Said {
                    key: key.clone(),
                    version: record.version,
                    by: task.asked_by.clone(),
                    at: task.asked_at,
                    text: task.goal.clone(),
                    mentions: task.agent.iter().cloned().collect(),
                    is_answer: false,
                    rests_on: Vec::new(),
                    work: Vec::new(),
                    kept: None,
                    doc: None,
                    links: None,
                };
                let one = Thread {
                    thread: key.clone(),
                    about: under.page.version,
                    at: None,
                    said: vec![first],
                    asked: Vec::new(),
                    resolved: under.closed.clone(),
                    may_resolve: may_turn(who, &Began::Question(Box::new(task.clone()))),
                };
                threads.insert(key.clone(), one);
            }
            if let Some(answer) = &under.answer {
                let said = Said {
                    key: key.clone(),
                    version: record.version,
                    by: answer.by.clone(),
                    at: answer.at,
                    text: answer.text.clone(),
                    mentions: Vec::new(),
                    is_answer: true,
                    rests_on: answer.rests_on.clone(),
                    work: self.index().asked_from(key),
                    kept: None,
                    doc: None,
                    links: None,
                };
                later.push((thread, said));
            } else if let (Some(agent), false) = (&task.agent, matches!(task.state, State::Dropped(_))) {
                let Some(stage) = self.index().line(key, now).map(|line| line.stage) else { continue };
                let (agent, question) = (agent.clone(), key.clone());
                asked.push((thread, AskedAgent { agent, question, stage, heard_at: None, quiet: false }));
            }
        }
        for (thread, said) in later {
            if let Some(thread) = threads.get_mut(&thread) {
                thread.said.push(said);
            }
        }
        for (thread, agent) in asked {
            if let Some(thread) = threads.get_mut(&thread) {
                thread.asked.push(agent);
            }
        }
        let number = |said: &Said| Review::comments_on(&said.key).map(|(_, number)| number);
        for thread in threads.values_mut() {
            // Two in one moment have their numbers.
            thread.said[1..].sort_by_key(|said| (said.at, number(said)));
        }
        let mut threads: Vec<Thread> = threads.into_values().collect();
        threads.sort_by_key(|one| Reverse((one.said[0].at, number(&one.said[0]))));
        Ok(threads)
    }
}

/// Whether this caller may resolve a thread, and open it again.
fn may_turn(who: &Who, began: &Began) -> bool {
    if is_agent(who) || role(who) < Role::Work {
        return false;
    }
    let asks_an_agent = match began {
        Began::Question(_) => true,
        Began::Comment { first, said } => {
            let is_theirs = by_a_person(first) && first.by.person.as_deref() == Some(who.name.as_str());
            is_theirs || said.mentions.iter().any(|name| is_below(name, "agents"))
        }
    };
    asks_an_agent || role(who) >= Role::Approve
}

fn not_the_first(key: &Key, thread: &Key) -> Error {
    Error::Invalid(format!("`{key}` is a reply: name its thread, `{thread}`"))
}

pub(crate) fn said_by(record: &Record) -> String {
    let by = record.by.person.as_ref().or(record.by.agent.as_ref());
    by.cloned().unwrap_or_else(|| "someone".into())
}

/// The marked words, for one who does not see the page.
pub(crate) fn marked(at: &Place) -> String {
    match at {
        Place::Passage { quote, .. } => format!("It is about these words: \"{quote}\"\n\n"),
        Place::Cell { row, column, .. } => {
            format!("It is about a cell of a table, in the row \"{row}\" and the column \"{column}\"\n\n")
        }
        Place::Element(id) => format!("It is about the part \"{id}\"\n\n"),
    }
}
