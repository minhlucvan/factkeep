//! Questions of a person under a page: an agent answers in words, and a person puts the answer into the page, makes work
//! of it or closes it.

use std::collections::BTreeMap;

use factkeep_app::{Change, Fields, Source};
use factkeep_contract::{
    Artifact, Body, Closed, Dependency, Evidence, Expected, Fact, Input, Key, Kind, PageAnswer, PageQuestion,
    State, Status, Store, Task, Version, Write, is_today,
};

use crate::asking::{Making, is_agent};
use crate::claiming::needed;
use crate::index::is_below;
use crate::shapes::{
    AskPage, AskedPage, CloseQuestion, Keep, Line, MakeWork, NewTask, Reply, Role, Under, UnderAsk,
    UnderPage, Who,
};
use crate::team::{ROUNDS, Team, is_ours};
use crate::{Error, Moved};

/// How many questions one page shows.
const SHOWN: usize = 100;
/// How much of a question is the title of its task.
const TITLE: usize = 100;

impl<S: Store> Team<S> {
    /// Asks an agent something under a page. Needs `work`, and a person.
    pub async fn ask_page(&self, who: &Who, ask: &AskPage) -> Result<AskedPage, Error> {
        a_person(who, "asks under a page")?;
        self.may_work(who, "asking under a page").await?;
        let words = needed(&ask.question, "the question")?;
        if !is_below(&ask.agent, "agents") {
            return Err(Error::Invalid(format!(
                "`{}` is no agent: name the one that shall answer, such as `agents/writer`",
                ask.agent
            )));
        }
        let new = NewTask {
            name: "question".into(),
            title: in_a_line(&words),
            goal: words,
            agent: Some(ask.agent.clone()),
            after: Vec::new(),
            inputs: vec![at(&ask.page)],
            scope: None,
            locks: Vec::new(),
            needs_tip: false,
            needs_yes: false,
            gives: Vec::new(),
            page: None,
            until: None,
            reason: None,
        };
        self.refresh().await?;
        // One that is closed to them is refused like one that does not exist.
        let page = self.a_fact_for(who, &ask.page.key).map_err(|_| {
            Error::Invalid(format!("there is no page `{}`: ask under one that you can read", ask.page.key))
        })?;
        self.may_be_named(who, &page, &ask.agent)?;
        let new = NewTask { inputs: vec![at(&self.index().names.link(&ask.page))], ..new };
        let under = PageQuestion {
            page: self.index().names.link(&ask.page),
            answer: None,
            closed: None,
            thread: None,
            so_far: String::new(),
        };
        for _ in 0..ROUNDS {
            let making = self.make(who, std::slice::from_ref(&new), None).await?;
            let set = |task: &mut Task| task.under = Some(under.clone());
            if let Some(question) = self.write_made(who, making, set, Vec::new()).await? {
                return Ok(AskedPage { question });
            }
        }
        Err(Error::Busy)
    }

    /// Answers a question that the caller holds, and ends its task. Needs `work`.
    pub async fn reply(&self, who: &Who, reply: &Reply) -> Result<Line, Error> {
        self.may_answer(who, "answering a question").await?;
        let text = needed(&reply.text, "the answer")?;
        for _ in 0..ROUNDS {
            let mut holding = self.held(who, &reply.held).await?;
            let Some(under) = &mut holding.task.under else {
                return Err(Error::Invalid(format!(
                    "`{}` is no question under a page: give its result with `push`",
                    holding.key
                )));
            };
            let rests_on: Vec<Dependency> = {
                let index = self.index();
                reply.rests_on.iter().map(|one| index.names.link(one)).collect()
            };
            self.are_there(&rests_on).await?;
            let by = who.name.to_string();
            under.answer = Some(PageAnswer { text: text.clone(), rests_on, by, at: self.now() });
            holding.task.state = State::Done;
            if self.write_held(who, &holding, None).await?.is_some() {
                return self.line(&holding.key).await;
            }
        }
        Err(Error::Busy)
    }

    /// What stands under a page. Needs `read`.
    pub async fn under(&self, who: &Who, ask: &UnderAsk) -> Result<Under, Error> {
        Ok(self.under_after(who, &ask.page, None, SHOWN).await?.0)
    }

    /// The same, but only what comes after this question, and whether there is more.
    pub async fn under_after(
        &self,
        who: &Who,
        page: &Key,
        after: Option<&Key>,
        most: usize,
    ) -> Result<(Under, bool), Error> {
        self.may(who, Role::Read, "looking at the questions under a page")?;
        self.refresh().await?;
        let (mut keys, total, newest) = {
            let index = self.index();
            let page = &index.place_now(page);
            // Nobody asks anything under a Today, so it is told as if none stood there.
            let newest = index
                .newest(page)
                .filter(|_| !is_today(page))
                .ok_or_else(|| Error::NotFound(page.clone()))?;
            let (total, keys) = index.under(page);
            let after = after.and_then(|after| index.place(after));
            let later = |key: &&Key| after.is_none() || index.place(key) > after;
            (keys.filter(later).take(most + 1).cloned().collect::<Vec<_>>(), total, newest)
        };
        let more = keys.len() > most;
        keys.truncate(most);
        let mut found = self.newest(keys.iter().cloned().collect()).await?;
        let (now, index) = (self.now(), self.index());
        let one = |question: Key| {
            let record = found.remove(&question)?;
            let task = index.task_now(Task::read(&record.fact)?, record.commit);
            let under = task.under.filter(|under| under.closed.is_none())?;
            Some(UnderPage {
                version: record.version,
                about: under.page.version,
                text: task.goal,
                asked_by: task.asked_by,
                asked_at: task.asked_at,
                agent: task.agent?,
                heard_at: None,
                quiet: false,
                stage: index.line(&question, now)?.stage,
                answer: under.answer,
                work: index.asked_from(&question),
                question,
            })
        };
        let questions = keys.into_iter().filter_map(one).collect();
        Ok((Under { questions, total, newest: Some(newest) }, more))
    }

    /// Puts an answer into its page, as a version by this person. Needs `work`, and a person.
    pub async fn keep(&self, who: &Who, keep: &Keep) -> Result<Dependency, Error> {
        a_person(who, "puts an answer into a page")?;
        self.may_work(who, "putting an answer into a page").await?;
        // It is a whole page and no note: every byte of it stays, and it may be long.
        let text = &keep.text;
        if text.trim().is_empty() {
            return Err(Error::Invalid("the new text of the page is empty: give all of it".into()));
        }
        for _ in 0..ROUNDS {
            let (question, under) = self.standing_question(&keep.question, keep.saw).await?;
            let (key, answer) = (under.page.key.clone(), answered(&keep.question, &under)?);
            let record = self.newest([key.clone()].into()).await?.remove(&key);
            let record = record.ok_or_else(|| Error::NotFound(key.clone()))?;
            if record.version != keep.page {
                let moved = Moved { key, saw: Some(keep.page), now: Some(record.version) };
                return Err(Error::Conflict(vec![moved]));
            }
            let Some(Ok(page)) = Artifact::read(&record.fact)
                .filter(|page| matches!(page, Ok(Artifact { body: Body::Markdown(_), .. })))
            else {
                return Err(Error::Invalid(format!(
                    "`{key}` is no page of text, so nothing can be put into it: make work of the answer instead"
                )));
            };
            let mut rests_on: BTreeMap<Key, Version> = BTreeMap::new();
            let old: Vec<Dependency> = {
                let index = self.index();
                record.fact.rests_on.iter().map(|one| index.names.link(one)).collect()
            };
            for one in old.iter().chain(&answer.rests_on).filter(|one| one.key != key) {
                // What stood there before still rests on the older one, so the page must not look newer than it is.
                let known = rests_on.entry(one.key.clone()).or_insert(one.version);
                *known = one.version.min(*known);
            }
            let source = |(key, version)| Source { key, version: Some(version) };
            let named = |source: String| Evidence { source, quote: None };
            let set = Fields {
                value: Some(Artifact { body: Body::Markdown(text.clone()), asks: None, ..page }.to_value()),
                kind: Some(Kind::Derived),
                status: Some(Status::Supported),
                rests_on: Some(rests_on.into_iter().map(source).collect()),
                evidence: Some(vec![named(keep.question.to_string()), named(answer.by.clone())]),
                ..Fields::default()
            };
            let change = Change { key: key.clone(), saw: Some(keep.page), anew: false, set, made: None };
            let prepared = match self.facts().prepare(&[change], who.role < Role::Approve).await {
                Err(factkeep_app::Error::Conflict { .. }) => continue,
                prepared => prepared?,
            };
            let mut expected = prepared.expected;
            expected.push(question);
            expected.extend(self.unlocked(std::slice::from_ref(&key), None).await?);
            if let Some(done) = self.commit(who, prepared.writes, expected).await? {
                return Ok(Dependency::new(key, done.versions[0]));
            }
        }
        Err(Error::Busy)
    }

    /// Makes a task of an answer. Needs `work`, and a person.
    pub async fn make_work(&self, who: &Who, ask: &MakeWork) -> Result<Line, Error> {
        a_person(who, "makes work of an answer")?;
        self.may_work(who, "making work of an answer").await?;
        self.can_do_tasks(ask.agent.iter()).await?;
        let from = Dependency::new(ask.question.clone(), ask.saw);
        let new = |under: &PageQuestion| NewTask {
            name: "from-an-answer".into(),
            title: ask.title.clone(),
            goal: ask.goal.clone(),
            agent: ask.agent.clone(),
            after: Vec::new(),
            inputs: vec![at(&under.page)],
            scope: None,
            locks: Vec::new(),
            needs_tip: false,
            needs_yes: ask.needs_yes,
            gives: Vec::new(),
            page: Some(under.page.key.clone()),
            until: None,
            reason: None,
        };
        for _ in 0..ROUNDS {
            let (question, under) = self.standing_question(&ask.question, ask.saw).await?;
            answered(&ask.question, &under)?;
            let (_, task) = self.read_task(&ask.question).await?;
            let making = self.make(who, &[new(&under)], Some((&ask.question, &task))).await?;
            // Nobody else can give a task as an input: what is below `sys/` is refused in a request.
            let set = |task: &mut Task| task.inputs.push(at(&from));
            if let Some(task) = self.write_made(who, making, set, vec![question]).await? {
                return self.line(&task).await;
            }
        }
        Err(Error::Busy)
    }

    /// Takes a question away from under its page. One that nobody has answered is then over. Needs `work`, and a person.
    pub async fn close(&self, who: &Who, close: &CloseQuestion) -> Result<(), Error> {
        a_person(who, "closes a question")?;
        self.may_work(who, "closing a question").await?;
        let (expected, mut under) = self.standing_question(&close.question, close.saw).await?;
        let (_, mut task) = self.read_task(&close.question).await?;
        let by = who.name.to_string();
        if !matches!(task.state, State::Done | State::Dropped(_)) {
            task.state = State::Dropped(format!("{by} closed the question"));
        }
        under.closed = Some(Closed { by, at: self.now() });
        task.under = Some(under);
        let write = Write::new(close.question.clone(), task.fact());
        if self.commit(who, vec![write], vec![expected]).await?.is_some() {
            return Ok(());
        }
        // It can only be the question that moved.
        let (now, _) = self.read_task(&close.question).await?;
        Err(moved(&close.question, close.saw, now))
    }

    /// A question that still stands under its page, at the version that the person saw, and what must not move.
    async fn standing_question(&self, key: &Key, saw: Version) -> Result<(Expected, PageQuestion), Error> {
        let (version, task) = self.read_task(key).await?;
        let under = task
            .under
            .ok_or_else(|| Error::Invalid(format!("`{key}` is a task, and no question under a page")))?;
        if version != saw {
            return Err(moved(key, saw, version));
        }
        if let Some(closed) = under.closed {
            return Err(Error::Invalid(format!(
                "{} closed this question: ask again if you need it",
                closed.by
            )));
        }
        Ok((Expected { key: key.clone(), version: Some(saw) }, under))
    }

    /// Refuses an answer that rests on something nobody could have read.
    async fn are_there(&self, rests_on: &[Dependency]) -> Result<(), Error> {
        let known = self.newest(rests_on.iter().map(|one| one.key.clone()).collect()).await?;
        for (number, Dependency { key, version, .. }) in rests_on.iter().enumerate() {
            let wrong = |what: String| Err(Error::Invalid(format!("the answer rests on {what}")));
            if is_ours(key) {
                return wrong(format!("`{key}`, which is no page: name the pages that you read"));
            }
            if rests_on[..number].iter().any(|other| other.key == *key) {
                return wrong(format!("`{key}` twice: keep one version"));
            }
            match known.get(key).map(|record| record.version) {
                None => return wrong(format!("`{key}`, and there is nothing: name only what you read")),
                Some(newest) if version.0 == 0 || *version > newest => {
                    return wrong(format!(
                        "`{key}@{}`, and its newest version is {}: name the version that you read",
                        version.0, newest.0
                    ));
                }
                Some(_) => {}
            }
        }
        Ok(())
    }

    /// Writes the one task that was made, after a change to it. `None` means that something moved.
    pub(crate) async fn write_made(
        &self,
        who: &Who,
        making: Making,
        set: impl FnOnce(&mut Task),
        unmoved: Vec<Expected>,
    ) -> Result<Option<Key>, Error> {
        let Making { mut writes, mut expected, .. } = making;
        let Some(write) = writes.first_mut() else { return Ok(None) };
        let Some(mut task) = Task::read(&write.fact) else { return Ok(None) };
        set(&mut task);
        write.fact = task.fact();
        let key = write.key.clone();
        expected.extend(unmoved);
        Ok(self.commit(who, writes, expected).await?.map(|_| key))
    }
}

/// A question under a page and its answer as a text, for whoever gets it as an input. `None` for any other fact.
pub fn answer_in_words(fact: &Fact) -> Option<String> {
    let task = Task::read(fact)?;
    let PageQuestion { page, answer, .. } = task.under?;
    let answer = answer?;
    let mut text = format!(
        "# A question about `{}`, version {}\n\n{} asked:\n\n{}\n\n# The answer\n\n{} answered:\n\n{}\n",
        page.key, page.version.0, task.asked_by, task.goal, answer.by, answer.text
    );
    if !answer.rests_on.is_empty() {
        text += "\nIt rests on:\n\n";
        for one in &answer.rests_on {
            text += &format!("- `{}`, version {}\n", one.key, one.version.0);
        }
    }
    Some(text)
}

pub(crate) fn a_person(who: &Who, does: &str) -> Result<(), Error> {
    if is_agent(who) {
        return Err(Error::Invalid(format!("only a person {does}, and `{}` is an agent", who.name)));
    }
    Ok(())
}

fn answered<'a>(key: &Key, under: &'a PageQuestion) -> Result<&'a PageAnswer, Error> {
    under.answer.as_ref().ok_or_else(|| Error::Invalid(format!("`{key}` has no answer yet: wait for it")))
}

fn moved(key: &Key, saw: Version, now: Version) -> Error {
    Error::Conflict(vec![Moved { key: key.clone(), saw: Some(saw), now: Some(now) }])
}

fn at(one: &Dependency) -> Input {
    Input { key: one.key.clone(), version: Some(one.version), newest: false }
}

/// The start of a question as one line.
pub(crate) fn in_a_line(words: &str) -> String {
    let clean = words.split(|c: char| c.is_whitespace() || c.is_control()).filter(|word| !word.is_empty());
    let line = clean.collect::<Vec<_>>().join(" ");
    if line.chars().count() <= TITLE {
        return line;
    }
    line.chars().take(TITLE - 1).chain(['…']).collect()
}
