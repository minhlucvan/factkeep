//! What someone says about a version, and which task made it.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_app::Decision;
use factkeep_contract::{
    Act, Artifact, At, Bundle, Dependency, Expected, Fact, Folder, Key, Kind, Mandate, Page, Record, Review,
    Ruling, State, Status, Steps, Store, StoreError, Task, Tip, Version, Write, is_kept,
};
use factkeep_core::{
    Approval, OnlyPeople, Standing, about, accepts_at, approval, artifacts, blocks, find, ruling_on,
    standing, that_stand, verdicts,
};

use crate::asking::{is_agent, too_long};
use crate::index::{by_a_person, is_below};
use crate::leaving::is_newest;
use crate::mandates::Brought;
use crate::placing::{self, Placed, is_draft};
use crate::shapes::{Decided, Doubt, Judge, Origin, Role, StepAt, Who};
use crate::steps::No;
use crate::team::{ROUNDS, Team};
use crate::{Error, Moved};

fn at(record: &Record) -> Dependency {
    Dependency::new(record.key.clone(), record.version)
}

/// How many keys one listing gives.
const PAGE: usize = 1_000;

impl<S: Store> Team<S> {
    /// Approves or refuses one exact version, or says something about it. A decision needs `approve`, and a comment
    /// `work`. Gives the decision, or the comment.
    pub async fn review(&self, who: &Who, judge: &Judge) -> Result<Decided, Error> {
        let Judge { key, saw, act, text, at, unmoved, .. } = judge;
        match act {
            Act::Comment => self.may_work(who, "saying something about a version").await?,
            Act::LetOn => {
                return Err(Error::Invalid(format!(
                    "nobody says `let_on` themself: say `approve` to `{key}`, and Factkeep knows whether it is signed yet"
                )));
            }
            Act::TakeBack => {
                return Err(Error::Invalid(format!(
                    "a decision is taken back by its own number: name the one about `{key}` that shall not count"
                )));
            }
            Act::Approve | Act::Refuse => {
                let is_mandate = Mandate::is_place(&judge.key);
                let rule = if is_mandate { OnlyPeople::GiveMandate } else { OnlyPeople::Decide };
                self.may(who, Role::Approve, rule.words())?;
                if *act == Act::Approve && is_agent(who) && self.is_canvas_page(key).await? {
                    return Err(Error::OnlyPeople {
                        agent: who.name.clone(),
                        what: "approving a page made from a canvas",
                    });
                }
            }
        }
        let to = placing::to(judge)?;
        too_long(text, "the text")?;
        let text = text.trim();
        if text.is_empty() && *act == Act::Comment {
            return Err(Error::Invalid("the text is empty: say what you mean".into()));
        }
        if text.is_empty() && at.is_some() {
            return Err(Error::Invalid("there is a place without a text: say what you mean there".into()));
        }
        let is_ours = Folder::is_place(key) || Steps::page(key).is_some();
        if is_kept(key) && !is_ours && !is_draft(key) {
            return Err(Error::Invalid(format!(
                "`{key}` belongs to the team itself: name a fact or an artifact"
            )));
        }
        if matches!(act, Act::Approve | Act::Refuse) {
            self.refresh().await?;
            let index = self.index();
            // Whether it may go to the trash is a question like that about any page.
            let is_about_the_trash = index.asks(key).is_some() && index.newest(key) == Some(*saw);
            if let Some(job) = index.job_of_plan(key).filter(|_| !is_about_the_trash) {
                return Err(Error::Invalid(format!(
                    "`{key}` is the plan of `{job}`, and a yes to it starts the work: say it with `plan.start`, or say with \
                     `plan.change` what should be different"
                )));
            }
        }
        for _ in 0..ROUNDS {
            if is_draft(key) {
                self.is_open(key).await?;
                if *act == Act::Refuse {
                    self.before_the_signature(who, &Dependency::new(key.clone(), *saw), false).await?;
                }
            }
            let decision = Review::decision_key(key);
            let versions = self.store().history(std::slice::from_ref(key), At::Latest).await?.pop();
            let versions = versions.unwrap_or_default();
            let Some(newest) = versions.last() else { return Err(Error::NotFound(key.clone())) };
            if newest.now() != key {
                // Like every other write, so that nobody judges a page at a place where it is not.
                return Err(StoreError::Moved { from: key.clone(), to: newest.now().clone() }.into());
            }
            let decisions = self.history(std::slice::from_ref(&decision)).await?.pop().unwrap_or_default();
            // Another page stood here, and what people said about it went along.
            let is_later = !newest.before.is_empty();
            let new = |key: Key, fact| Write { anew: is_later, ..Write::new(key, fact) };
            let record = versions.iter().find(|record| record.version == *saw).ok_or_else(|| {
                Error::Invalid(format!("`{key}` has no version {}: name the version you read", saw.0))
            })?;
            if matches!(act, Act::Approve | Act::Refuse) && Artifact::asks(&record.fact).is_some() {
                is_newest(key, *saw, &versions)?;
                match self.answer_page(who, judge, &versions, &decisions).await? {
                    Some(done) => return Ok(done),
                    None => continue,
                }
            }
            let mut still = Vec::new();
            if *act == Act::Approve && Mandate::is_place(key) {
                self.is_mandate(key, &record.fact.value)?;
                // Whoever says yes ahead of time has seen the newest one.
                if newest.version != *saw {
                    let moved = Moved { key: key.clone(), saw: Some(*saw), now: Some(newest.version) };
                    return Err(Error::Conflict(vec![moved]));
                }
                still.push(Expected { key: key.clone(), version: Some(*saw) });
            }
            let placed = match to {
                Some(to) => self.placed(who, &Dependency::new(key.clone(), *saw), to).await?,
                None => Placed::default(),
            };
            let act = if placed.is_let_on { &Act::LetOn } else { act };
            let say = |act, at, status, text: &str| {
                let value = Review { at, ..Review::new(act, who.name.to_string()) }.to_value();
                let mut fact = Fact::new(value, Kind::Asserted, status);
                fact.rests_on = vec![Dependency::new(key.clone(), *saw)];
                text.clone_into(&mut fact.text);
                fact
            };
            let (mut writes, mut expected, mut said) = (Vec::new(), self.still(unmoved).await?, None);
            expected.extend(still);
            if *act == Act::Refuse && text.is_empty() {
                match self.open_comment(who, key, *saw).await? {
                    Some((comment, words)) => {
                        expected.push(comment);
                        said = Some(words);
                    }
                    // Nobody made the steps of a page: they were read from its words, and so nobody reads a reason.
                    None if Steps::page(key).is_some() => {}
                    None => {
                        return Err(Error::Invalid(
                            "the text is empty: say what is wrong, or comment on this version first".into(),
                        ));
                    }
                }
            }
            if *act != Act::Comment {
                let (status, words) = match act {
                    Act::Refuse if text.is_empty() && said.is_none() => {
                        (Status::Disputed, "Refused.".to_owned())
                    }
                    Act::Refuse => (
                        Status::Disputed,
                        format!(
                            "Refused. The open comments below `{}` say what is wrong.",
                            Review::scope(key)
                        ),
                    ),
                    _ => (Status::Supported, String::new()),
                };
                let mut fact = say(*act, None, status, &words);
                // A store keeps no second version of the same words. Here it matters that a person looked again.
                // So it does if the yes from before ended, such as with a move away and back.
                let has_ended = |last: &Record| {
                    let by = last.by.person.as_deref().unwrap_or_default();
                    Mandate::is_place(key) && self.no_giver(by, last.recorded_at).is_some()
                };
                let is_over = *act == Act::Approve
                    && (decisions.last().is_some_and(has_ended)
                        || standing(record, &versions, &decisions, by_a_person).standing
                            != Standing::Approved);
                if self.looks_again(newest, *saw, decisions.last(), *act, is_over).await? {
                    fact.text = format!("{words} Decided again at {}.", self.now()).trim_start().to_owned();
                }
                let last = decisions.last().map(|record| record.version);
                expected.push(Expected { key: decision.clone(), version: last });
                writes.push(new(decision, fact));
            }
            if !text.is_empty() {
                if let Some(at) = at {
                    stands(record, at)?;
                }
                let comment = self.free_comment(key).await?;
                expected.push(Expected { key: comment.clone(), version: None });
                let fact = say(Act::Comment, at.clone(), Status::Proposed, text);
                writes.push(new(comment, fact));
            }
            let mut no = No::default();
            if *act == Act::Refuse {
                let words = match text {
                    "" => said.unwrap_or_default(),
                    text => text.to_owned(),
                };
                no = self.no(who, &Dependency::new(key.clone(), *saw), &words).await?;
            }
            writes.extend(placed.writes);
            expected.extend(placed.expected);
            let mut brought = if *act == Act::Approve {
                self.brought_by(&Dependency::new(key.clone(), *saw), &record.fact.value).await?
            } else {
                Brought::default()
            };
            brought.mandates.extend(placed.mandates);
            writes.extend(brought.writes);
            expected.extend(brought.expected);
            let first = writes.first().map(|write| write.key.clone());
            writes.extend(no.writes);
            expected.extend(no.expected.into_iter().map(|(key, version)| Expected { key, version }));
            if let (Some(done), Some(key)) = (self.commit(who, writes, expected).await?, first) {
                let at = Dependency::new(key, done.versions[0]);
                let No { opened, begun, opened_tasks, begun_tasks, .. } = no;
                return Ok(Decided {
                    at,
                    opened,
                    begun,
                    opened_tasks,
                    begun_tasks,
                    let_on: placed.is_let_on,
                    stands: placed.stands,
                    mandates: brought.mandates,
                });
            }
        }
        Err(Error::Busy)
    }

    /// Answers whether a page may go to the trash, or come back. A no with words sends a task back that gave this, like
    /// each other no. One without words only ends the question. `None` means that something moved.
    async fn answer_page(
        &self,
        who: &Who,
        judge: &Judge,
        versions: &[Record],
        decisions: &[Record],
    ) -> Result<Option<Decided>, Error> {
        let Judge { key, saw, act, at, unmoved, .. } = judge;
        let (text, about) = (judge.text.trim(), Dependency::new(key.clone(), *saw));
        let mut done = self.page_answered(who, key, (versions, decisions), *act).await?;
        done.expected.extend(self.still(unmoved).await?);
        if !text.is_empty() {
            let record = versions.last().ok_or_else(|| Error::NotFound(key.clone()))?;
            if let Some(at) = at {
                stands(record, at)?;
            }
            let comment = self.free_comment(key).await?;
            let value = Review { at: at.clone(), ..Review::new(Act::Comment, who.name.to_string()) };
            let mut fact = Fact::new(value.to_value(), Kind::Asserted, Status::Proposed);
            fact.rests_on = vec![about.clone()];
            text.clone_into(&mut fact.text);
            done.expected.push(Expected { key: comment.clone(), version: None });
            done.writes.push(Write { anew: !record.before.is_empty(), ..Write::new(comment, fact) });
        }
        let mut no = No::default();
        if *act == Act::Refuse && !text.is_empty() {
            no = self.no(who, &about, text).await?;
        }
        let first = done.writes.first().map(|write| write.key.clone()).ok_or(Error::Busy)?;
        done.writes.extend(no.writes);
        done.expected.extend(no.expected.into_iter().map(|(key, version)| Expected { key, version }));
        let committed = self.commit(who, done.writes, done.expected).await?;
        Ok(committed.map(|committed| Decided {
            at: Dependency::new(first, committed.versions[0]),
            opened: no.opened,
            begun: no.begun,
            opened_tasks: no.opened_tasks,
            begun_tasks: no.begun_tasks,
            let_on: false,
            stands: done.stands,
            mandates: Vec::new(),
        }))
    }

    /// Whether a person says the same again about something for which that counts: a tip, which can have faded
    /// since, a bundle, whose triggers can have stopped, a result that a tip put in doubt, or anything whose yes is over.
    async fn looks_again(
        &self,
        newest: &Record,
        saw: Version,
        last: Option<&Record>,
        act: Act,
        is_over: bool,
    ) -> Result<bool, Error> {
        let key = &newest.key;
        let said = last.and_then(|last| {
            let said = Review::read(&last.fact)?.ok()?;
            Some((said.act, about(last, newest)?))
        });
        if said != Some((act, saw)) {
            return Ok(false);
        }
        if is_over {
            return Ok(true);
        }
        self.refresh().await?;
        let is_result = |doubt: &Doubt| doubt.result.key == *key && doubt.result.version == saw;
        Ok(Tip::is_place(key) || Bundle::is_place(key) || self.doubts().await?.iter().any(is_result))
    }

    /// What a person decided about exactly these versions, in the same order. Other versions of the same facts do not
    /// count, and neither does a decision that no person made. Needs `read`.
    pub async fn decisions(&self, who: &Who, about: &[Record]) -> Result<Vec<Option<Decision>>, Error> {
        self.may(who, Role::Read, "asking what was decided")?;
        self.refresh().await?;
        let about: Vec<Record> = {
            let index = self.index();
            // Another page can stand now where this one was read.
            let now = |record: &Record| index.names.link(&at(record)).key;
            about.iter().map(|record| Record { key: now(record), ..record.clone() }).collect()
        };
        let keys: Vec<Key> =
            about.iter().flat_map(|record| [record.key.clone(), Review::decision_key(&record.key)]).collect();
        let histories = self.history(&keys).await?;
        let mut found = Vec::new();
        for (record, both) in about.iter().zip(histories.chunks(2)) {
            let [versions, decisions] = both else { return Err(Error::NotFound(record.key.clone())) };
            let stand = standing(record, versions, decisions, by_a_person);
            let act = match stand.standing {
                Standing::Approved => Act::Approve,
                Standing::LetOn => Act::LetOn,
                Standing::Refused => Act::Refuse,
                Standing::Waiting(_) => {
                    found.push(None);
                    continue;
                }
            };
            let Some(decision) = stand.decision else { return Err(Error::NotFound(record.key.clone())) };
            let why = self.words(record, act, decision).await?;
            found.push(Some(Decision { act, by: decision.by.person.clone(), why }));
        }
        Ok(found)
    }

    /// What a mandate said about exactly these versions, in the same order. `None` also for one that it accepted and that
    /// stands now where only a person says yes. Whoever shows it shows it apart from what a person decided. Needs `read`.
    pub async fn rulings(&self, who: &Who, about: &[Record]) -> Result<Vec<Option<Ruling>>, Error> {
        self.may(who, Role::Read, "asking what a mandate said")?;
        self.refresh().await?;
        let about: Vec<(Key, Version)> = {
            let index = self.index();
            about.iter().map(|record| (index.names.link(&at(record)).key, record.version)).collect()
        };
        let keys: Vec<Key> = about.iter().flat_map(|(key, _)| [key.clone(), Ruling::key(key)]).collect();
        let histories = self.history(&keys).await?;
        let said = |((_, version), both): (&(Key, Version), &[Vec<Record>])| {
            let [versions, rulings] = both else { return None };
            let now = versions.last()?.now();
            let (_, ruling) = ruling_on(*version, versions, rulings)?;
            (!ruling.accepted || accepts_at(&ruling, now)).then_some(ruling)
        };
        Ok(about.iter().zip(histories.chunks(2)).map(said).collect())
    }

    /// The words that came with a decision. Those of an approval are written together with it. A refusal rests on the
    /// open comments of that person, and the newest one counts.
    pub(crate) async fn words(
        &self,
        about: &Record,
        act: Act,
        decision: &Record,
    ) -> Result<Option<String>, Error> {
        let (comments, _) = self.readable(self.reviews(&about.key).await?).await?;
        let with = |comment: &&Record| {
            let said = Review::read(&comment.fact).and_then(Result::ok);
            said.is_some_and(|said| said.act == Act::Comment && said.to.is_none())
                && self.index().names.about(&about.key, &comment.fact.rests_on) == Some(at(about))
                && by_a_person(comment)
                && comment.by.person == decision.by.person
                && match act {
                    Act::Refuse => comment.fact.status == Status::Proposed,
                    _ => comment.commit == decision.commit,
                }
        };
        let last = comments.values().filter(with).max_by_key(|comment| comment.commit);
        Ok(last.map(|comment| comment.fact.text.clone()))
    }

    /// Settles a comment, so that it is no longer open. Needs `approve`. Gives the version that says so.
    ///
    /// The person writes that version, so it repeats only what a person said.
    pub async fn settle(&self, who: &Who, comment: &Key) -> Result<Dependency, Error> {
        self.may(who, Role::Approve, OnlyPeople::Settle.words())?;
        for _ in 0..ROUNDS {
            let versions = self.store().history(std::slice::from_ref(comment), At::Latest).await?.pop();
            let versions = versions.unwrap_or_default();
            let (Some(first), Some(last)) = (versions.first(), versions.last()) else {
                return Err(Error::NotFound(comment.clone()));
            };
            let said = Review::read(&first.fact).and_then(Result::ok).filter(|said| said.act == Act::Comment);
            let Some(said) = said.filter(|_| Review::is_review_key(comment)) else {
                return Err(Error::Invalid(format!("`{comment}` is not a comment: name one that is")));
            };
            if last.now() != comment {
                return Err(StoreError::Moved { from: comment.clone(), to: last.now().clone() }.into());
            }
            let fact = turned(first, said, who, false);
            let write = Write::new(comment.clone(), fact);
            let expected = Expected { key: comment.clone(), version: Some(last.version) };
            if let Some(done) = self.commit(who, vec![write], vec![expected]).await? {
                return Ok(Dependency::new(comment.clone(), done.versions[0]));
            }
        }
        Err(Error::Busy)
    }

    /// Refuses if one of these has moved. Else gives what the commit must expect.
    async fn still(&self, unmoved: &[Dependency]) -> Result<Vec<Expected>, Error> {
        let known = self.newest(unmoved.iter().map(|one| one.key.clone()).collect()).await?;
        let now = |one: &Dependency| known.get(&one.key).map(|record| record.version);
        let moved = unmoved.iter().filter(|one| now(one) != Some(one.version));
        let moved: Vec<Moved> =
            moved.map(|one| Moved { key: one.key.clone(), saw: Some(one.version), now: now(one) }).collect();
        if !moved.is_empty() {
            return Err(Error::Conflict(moved));
        }
        Ok(unmoved.iter().map(|one| Expected { key: one.key.clone(), version: Some(one.version) }).collect())
    }

    /// An open comment of this person on this version, which must stay open until the commit, and its words.
    async fn open_comment(
        &self,
        who: &Who,
        of: &Key,
        saw: Version,
    ) -> Result<Option<(Expected, String)>, Error> {
        let keys: Vec<Key> = self.reviews(of).await?.into_iter().collect();
        let histories = self.history(&keys).await?;
        let theirs = |versions: &&Vec<Record>| {
            versions.first().is_some_and(|first| {
                let said = Review::read(&first.fact).and_then(Result::ok);
                // A reply is never open by itself.
                said.is_some_and(|said| said.act == Act::Comment && said.to.is_none())
                    && first.by.person.as_deref() == Some(who.name.as_str())
                    && by_a_person(first)
                    && self.index().names.about(of, &first.fact.rests_on).map(|about| about.version)
                        == Some(saw)
            }) && settled(versions).is_none()
        };
        // The newest says best what is wrong now.
        let open = histories.iter().filter(|versions| theirs(versions));
        let newest = open.max_by_key(|versions| versions.first().map(|first| first.commit));
        let both = newest.and_then(|versions| Some((versions.first()?, versions.last()?)));
        Ok(both.map(|(first, last)| {
            (Expected { key: last.key.clone(), version: Some(last.version) }, first.fact.text.clone())
        }))
    }

    /// The first number that no comment has.
    pub(crate) async fn free_comment(&self, of: &Key) -> Result<Key, Error> {
        let taken = self.reviews(of).await?;
        let free = (1..).map(|number| Review::comment_key(of, number)).find(|key| !taken.contains(key));
        free.ok_or(Error::Busy)
    }

    /// The decision and the comments about a fact, and about those below it.
    pub(crate) async fn reviews(&self, of: &Key) -> Result<BTreeSet<Key>, Error> {
        let scope = Review::scope(of);
        let mut found = BTreeSet::new();
        let mut after = None;
        loop {
            let keys = self.store().scan(Some(&scope), Page::next(after, PAGE), At::Latest).await?;
            after = keys.last().cloned();
            let last = keys.len() < PAGE;
            found.extend(keys);
            if last {
                return Ok(found);
            }
        }
    }

    /// Which task made each version of an artifact, the newest first. A version that no task made is left out. Needs
    /// `read`.
    ///
    /// An artifact only says which task it is from. Here the task must name that version too.
    pub async fn made_by(&self, who: &Who, key: &Key) -> Result<Vec<Origin>, Error> {
        self.may(who, Role::Read, "asking where an artifact comes from")?;
        let versions = self.store().history(std::slice::from_ref(key), At::Latest).await?.pop();
        let versions = versions.filter(|all| !all.is_empty()).ok_or_else(|| Error::NotFound(key.clone()))?;
        self.refresh().await?;
        let key = &versions.last().map_or(key, Record::now).clone();
        let task_of = |record: &Record| {
            let sources =
                record.fact.evidence.iter().filter_map(|evidence| Key::parse(&evidence.source).ok());
            sources.into_iter().find(|key| is_below(key, Task::SCOPE))
        };
        let tasks: BTreeSet<Key> = versions.iter().filter_map(task_of).collect();
        let tasks: Vec<Key> = tasks.into_iter().collect();
        let histories: BTreeMap<Key, Vec<Record>> =
            tasks.iter().cloned().zip(self.store().history(&tasks, At::Latest).await?).collect();
        let origin = |record: &Record| {
            let task = task_of(record)?;
            let steps = histories.get(&task)?;
            let pushed = steps.iter().position(|step| step.commit == record.commit)?;
            let output = Dependency::new(key.clone(), record.version);
            let made = self.task_in(&steps[pushed]).filter(|task| task.outputs.contains(&output))?;
            // The version before it holds the claim, also if this push finished the task.
            let before = self.task_in(&steps[pushed.checked_sub(1)?])?;
            let claim = match before.state {
                State::Claimed(claim) => claim,
                // A person put it here with a yes, so whoever ended the task before that made it.
                State::Done if made.drafts.iter().any(|draft| draft.stands.as_ref() == Some(&output)) => {
                    steps[..pushed].iter().rev().find_map(|step| match Task::read(&step.fact)?.state {
                        State::Claimed(claim) => Some(claim),
                        _ => None,
                    })?
                }
                _ => return None,
            };
            let step = before.step.map(|step| StepAt { run: step.run, step: step.name });
            Some(Origin {
                version: record.version,
                task,
                step,
                by: claim.by,
                instance: claim.instance,
                agent: claim.agent,
                inputs: before.inputs,
            })
        };
        Ok(versions.iter().rev().filter_map(origin).collect())
    }
}

/// The newest version of an agent that a person approved and did not take back, given every version of it and of the
/// decision about it, oldest first. A claim works with the same one.
pub fn approved_version(versions: &[Record], decisions: &[Record]) -> Option<Version> {
    let versions = artifacts(versions);
    match approval(&versions, decisions, by_a_person) {
        Approval::Version(version) => Some(version),
        Approval::Never | Approval::TakenBack => None,
    }
}

/// The last yes of a person to this version that nobody took back.
pub(crate) fn yes_to<'a>(
    version: Version,
    versions: &[Record],
    decisions: &'a [Record],
) -> Option<&'a Record> {
    let said = that_stand(decisions, versions.last()?, by_a_person);
    let mut yes = said.into_iter().rev().filter(|(_, act, about)| (*act, *about) == (Act::Approve, version));
    yes.next().map(|(decision, ..)| decision)
}

/// Whether a person approved this version and did not take it back, whatever they said about others.
pub fn is_approved(version: Version, versions: &[Record], decisions: &[Record]) -> bool {
    let said = verdicts(versions, decisions, by_a_person);
    said.get(&version).is_some_and(|(act, _)| *act == Act::Approve)
}

/// The version with which a person settled a comment, if no person opened it again since. What an agent writes there says
/// nothing.
pub(crate) fn settled(versions: &[Record]) -> Option<&Record> {
    let last = versions.iter().rev().find(|record| by_a_person(record))?;
    (last.fact.status != Status::Proposed).then_some(last)
}

/// The next version of a comment, which settles it or opens it again. This person writes that version, so it repeats only
/// what a person said.
pub(crate) fn turned(first: &Record, said: Review, who: &Who, open: bool) -> Fact {
    let mut fact = first.fact.clone();
    if !by_a_person(first) {
        let by = who.name.to_string();
        // Whom it names are no words of anyone, and Today asks for them.
        let empty = Review { at: None, by, seal: None, ..said };
        fact = Fact::new(empty.to_value(), Kind::Asserted, Status::Proposed);
        fact.rests_on.clone_from(&first.fact.rests_on);
        let what = if open { "Opened again" } else { "Settled" };
        fact.text = format!("{what}. No person wrote this comment. Its first version has the words.");
    }
    fact.status = if open { Status::Proposed } else { Status::Superseded };
    fact
}

/// Refuses a place that is not in this version, because nobody could find it again.
pub(crate) fn stands(record: &Record, at: &factkeep_contract::Place) -> Result<(), Error> {
    let artifact = Artifact::read(&record.fact).and_then(Result::ok);
    let found = artifact.and_then(|artifact| find(&artifact.body, &blocks(&artifact.body), at));
    found.map(|_| ()).ok_or_else(|| {
        Error::Invalid(
            "this place is not in that version, or could be more than one: speak about the whole artifact"
                .into(),
        )
    })
}
