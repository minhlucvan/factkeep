//! Who holds a task: claiming, renewing, asking a person and giving up.

use std::collections::{BTreeMap, HashSet};

use factkeep_contract::{
    Applied, Artifact, Claim, Dependency, Expected, Holder, Input, Key, Lock, Record, Review, State, Status,
    Store, StoreError, Task, Timestamp, Version, Write,
};
use factkeep_core::{
    Approval, LONGEST_CLAIM, OnlyPeople, Turn, applied, approval, artifacts, holds, inputs, pages, turn,
};

use crate::asking::{LONGEST_TEXT, is_agent, too_long};
use crate::index::{by_a_person, cannot_be_read, is_lately};
use crate::members::only_answers;
use crate::planning::plan_waits;
use crate::shapes::{Answer, Ask, ClaimAsk, Claimed, GiveUp, Given, Held, Line, Role, Who};
use crate::steps::{First, noes, refused, wanted as wanted_by, way_out, with_noes};
use crate::team::{ROUNDS, Team, is_ours};
use crate::{Error, Moved};

const MINUTES: u32 = 30;
/// How many of the oldest tasks one round tries, before it looks again.
const CHOICES: usize = 50;

/// The approved version of an agent, and what must not have moved so that it still is.
#[derive(Default)]
pub(crate) struct WorkingAs {
    pub version: Option<Dependency>,
    expected: Vec<Expected>,
}

/// A task that the caller holds, with what must not have moved.
pub(crate) struct Holding {
    pub key: Key,
    pub version: Version,
    pub task: Task,
    /// The facts of its locks, with their versions.
    pub locks: Vec<(Key, Version)>,
}

impl Holding {
    /// The claim and its locks must still be there when something is written.
    pub fn expected(&self) -> Vec<Expected> {
        let locks =
            self.locks.iter().map(|(key, version)| Expected { key: key.clone(), version: Some(*version) });
        std::iter::once(Expected { key: self.key.clone(), version: Some(self.version) })
            .chain(locks)
            .collect()
    }

    /// Writes that give the locks back, or hold them for longer.
    pub fn locks(&self, task: Option<&Key>, until: Timestamp) -> impl Iterator<Item = Write> {
        let lock = Lock { task: task.cloned(), until };
        self.locks.iter().map(move |(key, _)| Write::new(key.clone(), lock.fact()))
    }
}

impl<S: Store> Team<S> {
    /// Claims the task that is named, or the oldest that is ready. `None` if no task is ready. Needs `work`.
    ///
    /// An instance that names a task it already holds gets the same claim again. If it names the minutes too, the claim
    /// ends that long from now.
    pub async fn claim(&self, who: &Who, ask: &ClaimAsk) -> Result<Option<Claimed>, Error> {
        let place = self.may_answer(who, "claiming a task").await?;
        let time = (minutes(ask.minutes)?, ask.minutes);
        if ask.runner && ask.task.is_none() {
            return Err(Error::Invalid("a runner names the question that it takes: give its task".into()));
        }
        // What the index says is ready, and the store does not: without this, one bad task could use up all rounds.
        let mut refused = HashSet::new();
        for _ in 0..ROUNDS {
            let agent = self.working_as(who).await?;
            if let Some(task) = &ask.task {
                let (_, named) = self.read_task(task).await?;
                self.must_see(who, task)?;
                only_answers(who, place, &named)?;
                match self.claim_one(who, task, time, &agent, ask.runner).await? {
                    Some(claimed) => return Ok(Some(claimed)),
                    None => continue,
                }
            }
            let now = self.now();
            let oldest: Vec<Key> = {
                let index = self.index();
                let seen = |key: &&Key| index.entry(key).is_some_and(|entry| self.sees(who, &index, entry));
                let ready = index.ready(who, place, now).filter(|key| !refused.contains(*key)).filter(seen);
                ready.take(CHOICES).cloned().collect()
            };
            if oldest.is_empty() {
                return Ok(None);
            }
            for task in oldest {
                match self.claim_one(who, &task, time, &agent, false).await {
                    Ok(Some(claimed)) => return Ok(Some(claimed)),
                    // Someone was faster. The next one may still be free.
                    Ok(None) => {}
                    Err(
                        Error::Taken { .. }
                        | Error::NotReady { .. }
                        | Error::NotFound(_)
                        | Error::Store(StoreError::Unreadable(_)),
                    ) => {
                        refused.insert(task);
                    }
                    Err(error) => return Err(error),
                }
            }
        }
        Err(Error::Busy)
    }

    /// Claims one task for some minutes, or says why not. One that this instance holds gets a new end only if `again` gives
    /// one. `None` means that someone wrote at the same moment.
    async fn claim_one(
        &self,
        who: &Who,
        key: &Key,
        (minutes, again): (u32, Option<u32>),
        agent: &WorkingAs,
        runner: bool,
    ) -> Result<Option<Claimed>, Error> {
        let (version, mut task) = self.read_task(key).await?;
        self.must_see(who, key)?;
        let not_ready = |why: String| Error::NotReady { task: key.clone(), why };
        if let Some(other) = task.agent.as_ref().filter(|agent| **agent != who.name) {
            return Err(not_ready(format!("it is for `{other}`: claim another one")));
        }
        if let Some(step) = task.step.as_ref().filter(|_| self.is_free(&task)) {
            if step.is_yes {
                return Err(not_ready("it is the yes of a person, who signs it: claim another one".into()));
            }
            if let Some(why) = self.index().for_nobody(step, task.agent.as_ref()) {
                return Err(not_ready(format!("{why}. Claim another one")));
            }
            if self.index().is_by_hand(step, task.agent.as_ref()) {
                return Err(not_ready(
                    "a person does it, and says by hand that it is done: claim another one".into(),
                ));
            }
        }
        let (mut standing, mut instructions) = (None, None);
        match &task.question {
            Some(question) if !runner && task.agent.is_none() => {
                return Err(not_ready(format!(
                    "it asks the tool `{}`, and only `factkeep runner` takes that: claim another one",
                    question.key()
                )));
            }
            None if runner => {
                return Err(not_ready("it asks no tool, and a runner takes nothing else".into()));
            }
            // One that is held or over is refused below, or given again as it is.
            Some(question) if self.is_free(&task) => {
                let taking = self.taking(question).await.map_err(|error| match error {
                    // An agent that claims whatever is ready passes over it.
                    Error::Invalid(why) if !runner => not_ready(why),
                    error => error,
                })?;
                task.inputs = taking.inputs;
                instructions = taking.instructions;
                standing = Some(taking.unmoved);
            }
            _ => {}
        }
        // An artifact that was not there at the last claim can be there now.
        if let Some(step) = task.step.as_ref().filter(|step| !step.part && self.is_free(&task)) {
            task.inputs = wanted_by(step);
        }
        // Whoever takes it after a no changes what was refused, so they must have it. A step that is done again keeps what
        // it gave.
        let mut refused: Vec<Key> = refused(&task).map(|one| one.key.clone()).collect();
        if self.index().signer(key).is_some() {
            refused.extend(task.outputs.iter().map(|one| one.key.clone()));
        }
        for key in refused {
            if self.is_free(&task) && !task.inputs.iter().any(|input| input.key == key) {
                task.inputs.push(Input { key, version: None, newest: false });
            }
        }
        let from_outside = self.said_at_start(&task).await?;
        let lock_keys: Vec<Key> = task.locks.iter().map(Lock::key).collect();
        let wanted = task.after.iter().chain(&lock_keys).chain(task.inputs.iter().map(|input| &input.key));
        let (known, unreadable) = self.readable(wanted.cloned().collect()).await?;
        if let Some(bad) = unreadable.first() {
            let why = cannot_be_read(&bad.key, &bad.problem);
            return Err(not_ready(format!("{why}. A person must repair it, or drop the task")));
        }
        let before: BTreeMap<Key, Task> =
            task.after.iter().filter_map(|key| Some((key.clone(), self.task_in(known.get(key)?)?))).collect();
        let mut first = self.first(&before).await?;
        if task.plan.is_some() || task.planned.is_some() {
            first = first.waits_for_work_only(&before);
        }
        let locks: Vec<Option<Lock>> =
            lock_keys.iter().map(|key| Lock::read(&known.get(key)?.fact)).collect();
        let now = self.now();
        let states = task.after.iter().map(|key| (key, first.states.get(key)));
        match (turn(key, &task.state, task.tries, states, locks.iter().map(Option::as_ref), now), &task.state)
        {
            (Turn::Ready, _) => {}
            (Turn::Held, State::Claimed(claim)) if is_mine(claim, who) => {
                let mut version = version;
                if let Some(minutes) = again {
                    // Whoever names the minutes corrects the claim. It stays the same one, so it is no new try.
                    let holding = self.held(who, &Held { task: key.clone(), claim: version }).await?;
                    let Some((claim, corrected)) = self.set_until(who, holding, minutes).await? else {
                        return Ok(None);
                    };
                    (version, task) = (claim, corrected.task);
                }
                let tips = self.given(&task.tips).await?;
                let instructions = match task.question.as_ref().filter(|_| task.agent.is_some()) {
                    Some(question) => self.instructions(question).await?,
                    None => None,
                };
                let comments = self.beside_the_plan(who, &task).await;
                return Ok(Some(Claimed {
                    held: Held { task: key.clone(), claim: version },
                    new_words: Self::new_words(&task, version),
                    task,
                    tips,
                    instructions,
                    from_outside,
                    on_trial: self.is_on_trial(who),
                    trying: self.trying(who).filter(|_| !runner),
                    comments,
                    order: None,
                    follows: None,
                }));
            }
            (Turn::Held, State::Claimed(claim)) => {
                return Err(Error::Taken { task: key.clone(), by: holder(claim), until: claim.until });
            }
            (Turn::Blocked(_), _) if !first.stuck.is_empty() => {
                return Err(not_ready(
                    way_out(&first.stuck, task.outputs.is_empty()).unwrap_or_default()
                        + ": claim another one",
                ));
            }
            (Turn::Blocked(_), _) if !first.undecided.is_empty() => {
                let open = first.undecided.iter().map(|one| format!("`{}@{}`", one.key, one.version.0));
                return Err(not_ready(format!(
                    "a person must approve {} first: claim another one",
                    open.collect::<Vec<_>>().join(", ")
                )));
            }
            (Turn::Blocked(first), _) => {
                let first: Vec<_> = first.iter().take(5).map(|key| format!("`{key}`")).collect();
                return Err(not_ready(format!("it waits for {}: claim another one", first.join(", "))));
            }
            (Turn::Person(why), _) => {
                let why = with_noes(why, noes(&task));
                return Err(not_ready(format!("{why}. A person must answer first")));
            }
            (Turn::Over | Turn::Held, _) => return Err(not_ready("it is over: claim another one".into())),
        }

        // The tool sees the status of a fact, but nothing may rest on one that is known to be false.
        let is_false = |key: &Key| {
            let status = known.get(key).map(|record| record.fact.status);
            matches!(status, Some(Status::Wrong | Status::Superseded))
        };
        if task.question.is_some() {
            task.inputs.retain(|input| !is_false(&input.key));
        }
        if let Some(first) = self.index().kept_by(who, key, now) {
            return Err(not_ready(format!(
                "you asked for it from `{first}`, which you still hold, and it is outside the scope of that task. \
                 Finish that one first, or leave this one to others"
            )));
        }
        let others = self.unbarred(who, key, &task).await?;
        // A script reads neither pages nor tips. An agent does.
        let is_read = task.question.is_none() || task.agent.is_some();
        let (applies, unmoved) = match &task.scope {
            Some(scope) if is_read => self.applying(key, scope).await?,
            _ => Default::default(),
        };
        task.applies = applies;
        let (tips, more, same) = if is_read { self.fitting(who, &task).await? } else { Default::default() };
        let applied =
            |one: &Given| Applied { key: one.key.clone(), version: one.version, approved: one.approved };
        task.tips.given = tips.iter().map(applied).collect();
        task.tips.more = more;
        let mut given = first.given;
        if let Some(step) = &task.step {
            // What it changes, it changes in the newest version, or it would undo the work of others.
            let own = |key: &Key| step.gives.contains(key) || task.outputs.iter().any(|one| one.key == *key);
            given.retain(|one| !own(&one.key));
        }
        let newest = known.values().map(|record| (record.key.clone(), record.version)).collect();
        task.inputs = inputs(&task.inputs, &given, &newest);
        task.tries += 1;
        task.given.clear();
        (task.begun, task.by_words) = (None, None);
        let until = later(now, minutes)?;
        task.state = State::Claimed(Claim {
            by: who.name.to_string(),
            instance: who.instance.clone(),
            agent: agent.version.clone(),
            until,
            claim: None,
            words: None,
        });
        remember(&mut task, now);
        let mut writes = vec![Write::new(key.clone(), task.fact())];
        let mut expected = vec![Expected { key: key.clone(), version: Some(version) }];
        for lock in lock_keys {
            expected
                .push(Expected { version: known.get(&lock).map(|record| record.version), key: lock.clone() });
            writes.push(Write::new(lock, Lock { task: Some(key.clone()), until }.fact()));
        }
        expected.extend(agent.expected.iter().cloned().chain(standing).chain(first.unmoved).chain(others));
        // The instructions of an agent may lie where a page does.
        let unmoved = unmoved
            .into_iter()
            .chain(same)
            .filter(|page| !agent.expected.iter().any(|one| one.key == page.key));
        expected.extend(unmoved);
        let done = self.commit(who, writes, expected).await?;
        let comments = if done.is_some() { self.beside_the_plan(who, &task).await } else { Vec::new() };
        Ok(done.map(|done| Claimed {
            held: Held { task: key.clone(), claim: done.versions[0] },
            task,
            tips,
            instructions,
            from_outside,
            on_trial: self.is_on_trial(who),
            new_words: None,
            trying: self.trying(who).filter(|_| !runner),
            comments,
            order: None,
            follows: None,
        }))
    }

    fn for_nobody(&self, task: &Task) -> Option<String> {
        self.index().no_one_takes(task.step.as_ref(), task.agent.as_ref(), task.under.is_some())
    }

    fn is_free(&self, task: &Task) -> bool {
        match &task.state {
            State::Open => true,
            State::Claimed(claim) => !holds(claim.until, self.now()),
            State::Waiting(_) | State::Done | State::Dropped(_) => false,
        }
    }

    /// The pages that apply to a scope, and what must not have moved so that they still do. All are read at once.
    async fn applying(&self, task: &Key, scope: &Key) -> Result<(Vec<Applied>, Vec<Expected>), Error> {
        let not_ready = |key: &Key, problem: &str| Error::NotReady {
            task: task.clone(),
            why: format!(
                "{}. It can hold a limit for this work, so a person must repair it, or drop the task",
                cannot_be_read(key, problem)
            ),
        };
        let keys: Vec<Key> =
            pages(scope).into_iter().flat_map(|page| [Review::decision_key(&page), page]).collect();
        let histories = match self.history(&keys).await {
            Err(StoreError::Unreadable(bad)) => {
                self.index().damaged(&bad);
                let page = bad.iter().find(|one| keys.contains(&one.key));
                return Err(match page {
                    Some(page) => not_ready(&page.key, &page.problem),
                    None => StoreError::Unreadable(bad).into(),
                });
            }
            histories => histories?,
        };
        let mut found = Vec::new();
        for both in histories.chunks(2) {
            let [decisions, versions] = both else { continue };
            let Some(page) = applied(versions, decisions, by_a_person) else { continue };
            let record = versions.iter().find(|record| record.version == page.version);
            if let Some(Err(problem)) = record.and_then(|record| Artifact::read(&record.fact)) {
                return Err(not_ready(&page.key, &problem.to_string()));
            }
            found.push(page);
        }
        let newest = histories.iter().map(|versions| versions.last().map(|record| record.version));
        let unmoved = keys.into_iter().zip(newest).map(|(key, version)| Expected { key, version }).collect();
        Ok((found, unmoved))
    }

    /// Holds a task for longer, counted from now: 1 to 240 minutes, and 30 if none are given. Needs `work`.
    pub async fn renew(&self, who: &Who, held: &Held, minutes_more: Option<u32>) -> Result<Claimed, Error> {
        let place = self.may_answer(who, "renewing a claim").await?;
        let minutes = minutes(minutes_more)?;
        for _ in 0..ROUNDS {
            let holding = self.held(who, held).await?;
            only_answers(who, place, &holding.task)?;
            if let Some((version, holding)) = self.set_until(who, holding, minutes).await? {
                let new_words = Self::new_words(&holding.task, version);
                let held = Held { task: holding.key, claim: version };
                return Ok(Claimed {
                    held,
                    task: holding.task,
                    tips: Vec::new(),
                    instructions: None,
                    from_outside: None,
                    on_trial: self.is_on_trial(who),
                    new_words,
                    trying: None,
                    comments: Vec::new(),
                    order: None,
                    follows: None,
                });
            }
        }
        Err(Error::Busy)
    }

    /// Lets a claim end so many minutes from now. `None` means that someone wrote at the same moment.
    async fn set_until(
        &self,
        who: &Who,
        mut holding: Holding,
        minutes: u32,
    ) -> Result<Option<(Version, Holding)>, Error> {
        let until = later(self.now(), minutes)?;
        if let State::Claimed(claim) = &mut holding.task.state {
            claim.until = until;
        }
        remember(&mut holding.task, self.now());
        let written = self.write_held(who, &holding, Some(until)).await?;
        Ok(written.map(|version| (version, holding)))
    }

    /// Ends a claim with a question for a person. Needs `work`.
    pub async fn ask(&self, who: &Who, ask: &Ask) -> Result<Line, Error> {
        self.may_work(who, "asking about a task").await?;
        let question = needed(&ask.question, "the question")?;
        self.end(who, &ask.held, |task| task.state = State::Waiting(question.clone())).await
    }

    /// Ends a claim without a result. A question to a tool is then over. Needs `work`.
    pub async fn give_up(&self, who: &Who, give_up: &GiveUp) -> Result<Line, Error> {
        let place = self.may_answer(who, "giving a task back").await?;
        let note = needed(&give_up.note, "the note")?;
        let change = |task: &mut Task| {
            // A tool that cannot answer would be asked again at once, and could cost money each time.
            let is_over = give_up.drop || task.question.is_some();
            task.state = if is_over { State::Dropped(note.clone()) } else { State::Open };
            task.note.clone_from(&note);
        };
        only_answers(who, place, &self.read_task(&give_up.held.task).await?.1)?;
        self.end(who, &give_up.held, change).await
    }

    async fn end(&self, who: &Who, held: &Held, change: impl Fn(&mut Task) + Send) -> Result<Line, Error> {
        for _ in 0..ROUNDS {
            let mut holding = self.held(who, held).await?;
            change(&mut holding.task);
            if self.write_held(who, &holding, None).await?.is_some() {
                return self.line(&holding.key).await;
            }
        }
        Err(Error::Busy)
    }

    /// Answers for a task that waits, or drops any task that is not finished. Needs `approve`.
    pub async fn answer(&self, who: &Who, answer: &Answer) -> Result<Line, Error> {
        self.may(who, Role::Approve, OnlyPeople::Answer.words())?;
        let text = needed(&answer.text, "the answer")?;
        for _ in 0..ROUNDS {
            let (version, mut task) = self.read_task(&answer.task).await?;
            if version != answer.saw {
                let moved = Moved { key: answer.task.clone(), saw: Some(answer.saw), now: Some(version) };
                return Err(Error::Conflict(vec![moved]));
            }
            let wanted = task.after.iter().cloned().chain(task.locks.iter().map(Lock::key));
            let pages =
                task.scope.iter().flat_map(pages).flat_map(|page| [Review::decision_key(&page), page]);
            let inputs = task.inputs.iter().map(|input| input.key.clone()).chain(pages);
            let (known, unreadable) = self.readable(wanted.chain(inputs).collect()).await?;
            let before: BTreeMap<Key, Task> = task
                .after
                .iter()
                .filter_map(|key| Some((key.clone(), self.task_in(known.get(key)?)?)))
                .collect();
            let over = matches!(task.state, State::Done | State::Dropped(_));
            if let Some(bad) = unreadable.first().filter(|_| !over && !answer.drop) {
                let why = cannot_be_read(&bad.key, &bad.problem);
                return Err(Error::Invalid(format!(
                    "{why}. Repair it, and the task goes on, or drop the task"
                )));
            }
            // Whoever drops the task needs to know nothing about those that come first.
            let mut first = if answer.drop { First::default() } else { self.first(&before).await? };
            if task.plan.is_some() || task.planned.is_some() {
                first = first.waits_for_work_only(&before);
            }
            if !answer.drop && plan_waits(&task) {
                return Err(Error::Invalid(format!(
                    "the plan of `{}` waits for a yes: start it with `plan.start`, or say with `plan.change` what should \
                     be different",
                    answer.task
                )));
            }
            let before = first.states;
            let states = task.after.iter().map(|key| (key, before.get(key)));
            let why = match turn(&answer.task, &task.state, task.tries, states, [], self.now()) {
                Turn::Over => {
                    return Err(Error::Invalid(format!(
                        "`{}` is over: ask for a new task instead",
                        answer.task
                    )));
                }
                _ if answer.drop => String::new(),
                Turn::Person(why) => with_noes(why, noes(&task)),
                _ if !first.stuck.is_empty() => {
                    let why = way_out(&first.stuck, task.outputs.is_empty()).unwrap_or_default();
                    return Err(Error::Invalid(format!("an answer does not help here: {why}")));
                }
                _ if let Some(why) = self.for_nobody(&task) => {
                    return Err(Error::Invalid(format!("an answer does not help here: {why}")));
                }
                _ => {
                    return Err(Error::Invalid(format!(
                        "`{}` does not wait for a person: you can only drop it",
                        answer.task
                    )));
                }
            };
            if answer.drop {
                task.state = State::Dropped(text.clone());
                task.note.clone_from(&text);
            } else {
                task.state = State::Open;
                task.tries = 0;
                // The person lets it go on without what was dropped.
                task.after
                    .retain(|key| before.get(key).is_some_and(|state| !matches!(state, State::Dropped(_))));
                let last = [task.note.as_str(), why.as_str()].into_iter().filter(|words| !words.is_empty());
                let answered = format!("{} answered: {text}", who.name);
                let note = last.map(str::to_owned).chain([answered]).collect::<Vec<_>>().join("\n\n");
                task.note = the_end(note);
            }
            let mine = |record: &Record| {
                Lock::read(&record.fact).is_some_and(|lock| lock.task.as_ref() == Some(&answer.task))
            };
            let locks =
                task.locks.iter().map(Lock::key).filter_map(|key| known.get(&key)).filter(|lock| mine(lock));
            let locks = locks.map(|record| (record.key.clone(), record.version)).collect();
            let holding = Holding { key: answer.task.clone(), version, task, locks };
            if self.write_held(who, &holding, None).await?.is_some() {
                return self.line(&answer.task).await;
            }
        }
        Err(Error::Busy)
    }

    /// Reads a task that the caller says it holds, and refuses if it does not.
    pub(crate) async fn held(&self, who: &Who, held: &Held) -> Result<Holding, Error> {
        let (version, mut task) = self.read_task(&held.task).await?;
        let lost = |why: String| Err(Error::Lost { task: held.task.clone(), why });
        match &task.state {
            State::Claimed(claim)
                if is_mine(claim, who) && (version == held.claim || claim.claim == Some(held.claim)) => {}
            State::Claimed(claim) if is_mine(claim, who) => {
                return Err(Error::Invalid(format!(
                    "you hold `{}`, but `held.claim` is {} and your claim is {} now: nothing was written. Send \
                     \"task\": \"{0}\", \"claim\": {2}, and the rest of `held` as it is",
                    held.task, held.claim.0, version.0
                )));
            }
            State::Claimed(claim) => {
                return lost(format!("{} claimed it until {}", holder(claim), claim.until));
            }
            State::Open => return lost("it was given back".into()),
            State::Waiting(_) => return lost("it waits for a person".into()),
            State::Done => return lost("it is finished".into()),
            State::Dropped(why) => return lost(format!("it was dropped: {why}")),
        }
        if let Turn::Person(why) = turn(&held.task, &task.state, task.tries, [], [], self.now()) {
            return lost(format!("the claim ended, and {why}, so a person must answer first"));
        }
        let known = self.newest(task.locks.iter().map(Lock::key).collect()).await?;
        let mut locks = Vec::new();
        for key in &task.locks {
            let lock = known.get(&Lock::key(key));
            match lock.filter(|record| {
                Lock::read(&record.fact).is_some_and(|lock| lock.task.as_ref() == Some(&held.task))
            }) {
                Some(record) => locks.push((record.key.clone(), record.version)),
                None => return lost(format!("the claim ended, and another task has locked `{key}` since")),
            }
        }
        // Whatever its holder writes next has a number of its own again.
        if let State::Claimed(claim) = &mut task.state {
            claim.claim = None;
        }
        Ok(Holding { key: held.task.clone(), version, task, locks })
    }

    /// The task that this program works on, for one that did not name the claim.
    pub(crate) async fn works_on(&self, who: &Who) -> Result<Option<(Key, Version, Task)>, Error> {
        self.refresh().await?;
        let Some(key) = self.index().held(&who.name, &who.instance, self.now()).next().cloned() else {
            return Ok(None);
        };
        let (version, task) = self.read_task(&key).await?;
        // A person can have ended it since the index was read.
        let still = matches!(&task.state, State::Claimed(claim) if is_mine(claim, who));
        Ok(still.then_some((key, version, task)))
    }

    /// Writes a task and its locks. Without `until`, the locks are free again. `None` means that something moved.
    pub(crate) async fn write_held(
        &self,
        who: &Who,
        holding: &Holding,
        until: Option<Timestamp>,
    ) -> Result<Option<Version>, Error> {
        let mut writes = vec![Write::new(holding.key.clone(), holding.task.fact())];
        writes.extend(
            holding.locks(until.is_some().then_some(&holding.key), until.unwrap_or_else(|| self.now())),
        );
        let mut expected = holding.expected();
        let (after, unmoved) = self.end_after(&holding.key, &holding.task).await?;
        writes.extend(after);
        expected.extend(unmoved);
        let (tasks, unmoved) = self.end_with_job(&holding.key, &holding.task).await?;
        writes.extend(tasks);
        expected.extend(unmoved);
        let done = self.commit(who, writes, expected).await?;
        Ok(done.map(|done| done.versions[0]))
    }

    /// The newest version of this agent that a person approved. One that was never approved works without a version,
    /// and one whose approvals were all taken back does not work.
    pub(crate) async fn working_as(&self, who: &Who) -> Result<WorkingAs, Error> {
        self.refresh().await?;
        if !is_agent(who) {
            return Ok(WorkingAs::default());
        }
        let (name, decision) = (&who.name, Review::decision_key(&who.name));
        let ((newest, decided), known) = self.index().agent(name);
        let approval = match known {
            Some(approval) => approval,
            None => {
                let histories = self.history(&[name.clone(), decision.clone()]).await?;
                let [versions, decisions] = histories.as_slice() else { return Ok(WorkingAs::default()) };
                let versions = artifacts(versions);
                let approval = approval(&versions, decisions, by_a_person);
                self.index().learn(name.clone(), (newest, decided), approval);
                approval
            }
        };
        let version = match approval {
            Approval::Never => None,
            Approval::Version(version) => Some(Dependency::new(name.clone(), version)),
            Approval::TakenBack => return Err(Error::Withdrawn(name.clone())),
        };
        let expected = vec![
            Expected { key: name.clone(), version: newest },
            Expected { key: decision, version: decided },
        ];
        Ok(WorkingAs { version, expected })
    }
}

fn is_mine(claim: &Claim, who: &Who) -> bool {
    claim.by == who.name.as_str() && claim.instance == who.instance
}

/// Notes who holds a task. Those of more than a day ago are left out, unless it is a step of a run or of a plan.
fn remember(task: &mut Task, now: Timestamp) {
    let State::Claimed(Claim { by, instance, .. }) = &task.state else { return };
    // Of a step it stays known for good who worked on it, because they may not judge it. Each name is enough once.
    let (is_step, all) = (task.step.is_some() || task.planned.is_some(), task.held_by.clone());
    let last = |old: &Holder| !all.iter().any(|other| other.by == old.by && other.at > old.at);
    task.held_by.retain(|old| {
        (&old.by, &old.instance) != (by, instance) && (is_lately(old.at, now) || (is_step && last(old)))
    });
    task.held_by.push(Holder { by: by.clone(), instance: instance.clone(), at: now });
}

pub(crate) fn holder(claim: &Claim) -> String {
    format!("{} ({})", claim.by, claim.instance)
}

fn minutes(asked: Option<u32>) -> Result<u32, Error> {
    match asked.unwrap_or(MINUTES) {
        minutes @ 1..=LONGEST_CLAIM => Ok(minutes),
        wrong => {
            Err(Error::Invalid(format!("a claim cannot last {wrong} minutes: ask for 1 to {LONGEST_CLAIM}")))
        }
    }
}

fn later(now: Timestamp, minutes: u32) -> Result<Timestamp, Error> {
    Timestamp::from_millis(now.as_millis() + i64::from(minutes) * 60_000)
        .map_err(|error| Error::Invalid(error.to_string()))
}

pub(crate) fn needed(text: &str, what: &str) -> Result<String, Error> {
    match text.trim() {
        "" => Err(Error::Invalid(format!("{what} is empty: say what the next one must know"))),
        text => too_long(text, what).map(|()| text.to_owned()),
    }
}

/// Each answer adds to the note. The versions hold all of it, so the task keeps only the end.
pub(crate) fn the_end(note: String) -> String {
    let most = 2 * LONGEST_TEXT;
    let all = note.chars().count();
    if all <= most { note } else { format!("…{}", note.chars().skip(all - most).collect::<String>()) }
}

/// The versions that an output rests on: what the claim fixed, but not what the same task changes.
pub(crate) fn sources(inputs: &[Input], changed: impl Fn(&Key) -> bool) -> Vec<Dependency> {
    // A task among them, such as one with an answer, says where the work came from. It is nothing to rest on.
    let used = inputs.iter().filter(|input| !changed(&input.key) && !is_ours(&input.key));
    used.filter_map(|input| Some(Dependency::new(input.key.clone(), input.version?))).collect()
}
