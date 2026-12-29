//! What people do with tasks by hand: moving them, changing what they ask for, and reading their own.
//!
//! An agent claims a task and hands it in, and a claim ends by itself. A person only says how far they are.

use std::cmp::Reverse;

use factkeep_contract::{
    Artifact, Closed, Dependency, Expected, Key, Lock, State, Store, Task, Timestamp, Version,
};
use factkeep_core::{OnlyPeople, holds};

use crate::asking::{a_day, a_title, for_someone, too_long};
use crate::claiming::{Holding, holder, needed};
use crate::error::{Error, Moved};
use crate::index::{Entry, Index};
use crate::shapes::{
    AddResult, ChangeTask, ChangedTask, Line, MoveTask, MovedTask, MyTasks, MyTasksAsk, NewWords, Role,
    TaskIs, Who,
};
use crate::team::{ROUNDS, Team, role};

/// So many tasks stand in each part of what is for one person.
const SHOWN: usize = 50;
const A_DAY: i64 = 24 * 60 * 60 * 1_000;

impl<S: Store> Team<S> {
    /// Moves a task by hand. Needs `work`, and a person: whoever it is for, whoever asked for it, anyone if it is for
    /// nobody, or one who may approve.
    pub async fn move_task(&self, who: &Who, ask: &MoveTask) -> Result<MovedTask, Error> {
        self.may_as_a_person(who, OnlyPeople::MoveTask)?;
        too_long(&ask.note, "the note")?;
        if ask.to == TaskIs::Waits {
            return Err(Error::Invalid(
                "nobody moves a task to `waits`: that comes from the work, when it needs an answer or a yes"
                    .into(),
            ));
        }
        if ask.for_nobody && ask.to != TaskIs::ToDo {
            return Err(Error::Invalid(
                "`for_nobody` goes only with `to_do`: someone has begun it else".into(),
            ));
        }
        for _ in 0..ROUNDS {
            let mut holding = self.by_hand(who, &ask.task, ask.saw).await?;
            let line = self.line(&ask.task).await?;
            let now = self.now();
            let drops = ask.to == TaskIs::Dropped;
            let task = &mut holding.task;
            if let State::Claimed(claim) = &task.state
                && holds(claim.until, now)
                && !drops
            {
                return Err(Error::Invalid(format!(
                    "{} works on `{}`, and moves it when it is done: change its words, or drop it",
                    holder(claim),
                    ask.task
                )));
            }
            match (&task.state, line.is) {
                (State::Done, TaskIs::Waits) => {
                    return Err(Error::Invalid(format!(
                        "what `{}` gave waits for a yes: say yes or no to that",
                        ask.task
                    )));
                }
                (_, TaskIs::Waits) if !drops => {
                    return Err(Error::Invalid(format!(
                        "`{}` waits for a person: answer it, or drop it",
                        ask.task
                    )));
                }
                _ => {}
            }
            if line.is == ask.to && !ask.for_nobody {
                return Ok(MovedTask { line, undo: None });
            }
            // What waited cannot wait again, and a claim that was ended is over.
            let mut undo = (line.is != TaskIs::Waits).then(|| MoveTask::to(&ask.task, ask.saw, line.is));
            if let (Some(undo), true) = (&mut undo, matches!(line.is, TaskIs::Done | TaskIs::Dropped)) {
                undo.note.clone_from(&task.note);
            }
            if matches!(&task.state, State::Claimed(claim) if holds(claim.until, now)) {
                undo = Some(MoveTask::to(&ask.task, ask.saw, TaskIs::ToDo));
            }
            match ask.to {
                TaskIs::ToDo | TaskIs::Waits => {
                    (task.state, task.begun, task.tries) = (State::Open, None, 0);
                    if ask.for_nobody {
                        task.agent = None;
                    }
                }
                TaskIs::InWork => {
                    match &task.agent {
                        Some(other) if other.as_str().starts_with("agents/") => {
                            return Err(Error::Invalid(format!(
                                "`{}` is for `{other}`, which begins it itself: say first that it is for you",
                                ask.task
                            )));
                        }
                        Some(_) => {}
                        None => {
                            task.agent = Some(who.name.clone());
                            if let Some(undo) = &mut undo {
                                undo.for_nobody = undo.to == TaskIs::ToDo;
                            }
                        }
                    }
                    (task.state, task.begun, task.tries) = (State::Open, Some(said(who, now)), 0);
                }
                TaskIs::Done => {
                    let missing: Vec<String> = task.missing().map(|key| format!("`{key}`")).collect();
                    if !missing.is_empty() && ask.note.trim().is_empty() {
                        return Err(Error::Invalid(format!(
                            "`{}` had to give {}: add that as its result, or say in `note` why there is none",
                            ask.task,
                            missing.join(", ")
                        )));
                    }
                    task.state = State::Done;
                }
                TaskIs::Dropped => {
                    let why = match ask.note.trim() {
                        "" => format!("{} dropped it", who.name),
                        why => why.to_owned(),
                    };
                    task.state = State::Dropped(why);
                }
            }
            if !ask.note.trim().is_empty() {
                ask.note.trim().clone_into(&mut task.note);
            }
            if let Some(version) = self.write_held(who, &holding, None).await? {
                let undo = undo.map(|undo| MoveTask { saw: version, ..undo });
                return Ok(MovedTask { line: self.line(&ask.task).await?, undo });
            }
        }
        Err(Error::Busy)
    }

    /// Changes what a task asks for. Needs the same person as [`Team::move_task`]. Whoever works on it goes on by the
    /// words from before, and hears of this.
    pub async fn change_task(&self, who: &Who, ask: &ChangeTask) -> Result<ChangedTask, Error> {
        self.may_as_a_person(who, OnlyPeople::MoveTask)?;
        let title = ask.title.as_deref().map(a_title).transpose()?;
        let goal = ask.goal.as_deref().map(|goal| needed(goal, "the text")).transpose()?;
        if let Some(Some(day)) = &ask.until {
            a_day(day)?;
        }
        if let Some(Some(to)) = &ask.agent {
            for_someone(to)?;
            self.can_do_tasks(std::iter::once(to)).await?;
        }
        if (&title, &goal, &ask.agent, &ask.page, &ask.until) == (&None, &None, &None, &None, &None) {
            return Err(Error::Invalid("there is nothing to change: name what shall be different".into()));
        }
        for _ in 0..ROUNDS {
            let mut holding = self.by_hand(who, &ask.task, ask.saw).await?;
            let (version, now) = (holding.version, self.now());
            let task = &mut holding.task;
            let mut undo = ChangeTask::of(&ask.task, ask.saw);
            let works = match &task.state {
                State::Claimed(claim) if holds(claim.until, now) => Some(claim.clone()),
                _ => None,
            };
            if let Some(to) = &ask.agent
                && *to != task.agent
            {
                if let Some(claim) = &works {
                    return Err(Error::Invalid(format!(
                        "{} works on `{}`: wait until it is done, or drop it and ask for a new one",
                        holder(claim),
                        ask.task
                    )));
                }
                undo.agent = Some(std::mem::replace(&mut task.agent, to.clone()));
                task.begun = None;
            }
            if let Some(to) = &ask.page {
                undo.page = Some(stands_on(task).cloned());
                let own = to.as_ref().is_some_and(|to| Some(to) == task.scope.as_ref());
                task.page = match to {
                    Some(to) if !own => Some(self.a_page_for(who, to)?),
                    _ => None,
                };
                task.on_no_page = to.is_none() && task.scope.is_some();
            }
            if let Some(until) = &ask.until {
                undo.until = Some(std::mem::replace(&mut task.until, until.clone()));
            }
            let mut other_words = false;
            for (new, old, back) in
                [(&title, &mut task.title, &mut undo.title), (&goal, &mut task.goal, &mut undo.goal)]
            {
                if let Some(new) = new.as_ref().filter(|new| *new != old) {
                    *back = Some(std::mem::replace(old, new.clone()));
                    other_words = true;
                }
            }
            if other_words {
                task.changed = Some(said(who, now));
                if task.state == State::Done && task.by_words.is_none() {
                    task.by_words = Some(version);
                }
            }
            if let State::Claimed(claim) = &mut task.state {
                // The number of a claim is a version of the task, and this makes the next one.
                claim.claim = claim.claim.or(Some(version));
                if other_words {
                    claim.words = claim.words.or(Some(version));
                }
            }
            // The locks stay as they are, so only the task is written.
            let writes = vec![factkeep_contract::Write::new(holding.key.clone(), holding.task.fact())];
            let expected = vec![Expected { key: holding.key.clone(), version: Some(version) }];
            if let Some(done) = self.commit(who, writes, expected).await? {
                undo.saw = done.versions[0];
                let works_by_older =
                    works.filter(|_| other_words).and_then(|claim| Key::parse(&claim.by).ok());
                return Ok(ChangedTask { line: self.line(&ask.task).await?, undo, works_by_older });
            }
        }
        Err(Error::Busy)
    }

    /// Says that a page came out of a task that a person does.
    pub async fn add_result(&self, who: &Who, ask: &AddResult) -> Result<Line, Error> {
        self.may_as_a_person(who, OnlyPeople::MoveTask)?;
        for _ in 0..ROUNDS {
            let mut holding = self.by_hand(who, &ask.task, ask.saw).await?;
            if let State::Claimed(claim) = &holding.task.state
                && holds(claim.until, self.now())
            {
                return Err(Error::Invalid(format!(
                    "{} works on `{}`, and hands in what it makes",
                    holder(claim),
                    ask.task
                )));
            }
            let key = self.a_page_for(who, &ask.page.key)?;
            let versions = self.history(std::slice::from_ref(&key)).await?.remove(0);
            let stands = versions.iter().find(|one| one.version == ask.page.version);
            if stands.is_none_or(|one| !matches!(Artifact::read(&one.fact), Some(Ok(_)))) {
                return Err(Error::Invalid(format!(
                    "`{key}` has no version {}: name one that is there",
                    ask.page.version.0
                )));
            }
            let task = &mut holding.task;
            task.outputs.retain(|output| output.key != key);
            task.outputs.push(Dependency::new(key.clone(), ask.page.version));
            if task.gives.iter().any(|wanted| wanted.key == key) && !task.given.contains(&key) {
                task.given.push(key);
            }
            if self.write_held(who, &holding, None).await?.is_some() {
                return self.line(&ask.task).await;
            }
        }
        Err(Error::Busy)
    }

    /// The tasks of this person: this week, later, what they asked others for, and what is done. Needs `read`.
    pub async fn my_tasks(&self, who: &Who, ask: &MyTasksAsk) -> Result<MyTasks, Error> {
        self.may(who, Role::Read, "looking at your tasks")?;
        let day = match &ask.day {
            Some(day) => a_day(day)?,
            None => self.now(),
        };
        let sunday = sunday(day);
        self.refresh().await?;
        self.look_up_decisions().await?;
        let (now, index) = (self.now(), self.index());
        let (mut week, mut later, mut asked, mut done) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (key, entry, stage) in index.stages(now) {
            let is_mine = entry.agent.as_ref() == Some(&who.name);
            // A question stands in its thread, and one to a tool where that was asked.
            let is_talk = entry.is_under || entry.question.is_some();
            let is_asked =
                !is_mine && entry.asked_by == who.name.as_str() && entry.agent.is_some() && !is_talk;
            if !(is_mine || is_asked) || !self.sees(who, &index, entry) {
                continue;
            }
            let is = index.is(entry, stage);
            let until = entry.by_hand.as_ref().and_then(|hand| hand.until.clone());
            let place = (until.is_none(), until.clone(), entry.asked_at, key);
            match is {
                TaskIs::Dropped => {}
                TaskIs::Done if is_mine => done.push((Reverse(entry.changed_at), key)),
                TaskIs::Done => {}
                _ if is_asked => asked.push(place),
                TaskIs::InWork => week.push(place),
                _ if until.is_some_and(|until| until <= sunday) => week.push(place),
                _ => later.push(place),
            }
        }
        done.sort();
        let lines = |mut all: Vec<(bool, Option<String>, Timestamp, &Key)>| {
            all.sort();
            let shown = all.iter().take(SHOWN).filter_map(|(.., key)| index.line(key, now));
            (shown.map(|shown| shown.line).collect::<Vec<Line>>(), all.len())
        };
        let ((this_week, this_week_total), (later, later_total)) = (lines(week), lines(later));
        let (asked, asked_total) = lines(asked);
        let done_total = done.len();
        let done = done.iter().take(SHOWN).filter_map(|(_, key)| index.line(key, now));
        let done = done.map(|shown| shown.line).collect();
        Ok(MyTasks { this_week, this_week_total, later, later_total, asked, asked_total, done, done_total })
    }

    /// The task as this person read it, if they may move and change it.
    async fn by_hand(&self, who: &Who, key: &Key, saw: Version) -> Result<Holding, Error> {
        let (version, task) = self.read_task(key).await?;
        {
            let index = self.index();
            let entry = index.entry(key).ok_or_else(|| Error::NotFound(key.clone()))?;
            if !self.sees(who, &index, entry) {
                return Err(Error::NotFound(key.clone()));
            }
        }
        if task.step.is_some() {
            return Err(Error::Invalid(format!(
                "`{key}` is a step of a run: hand it in, give it to someone or skip it there"
            )));
        }
        if task.under.is_some() || task.question.is_some() {
            return Err(Error::Invalid(format!(
                "`{key}` is a question, and ends with its answer: close it there, or ask another one"
            )));
        }
        let is_theirs = task.agent.as_ref().is_none_or(|agent| *agent == who.name)
            || task.asked_by == who.name.as_str()
            || role(who) >= Role::Approve;
        if !is_theirs {
            return Err(Error::Invalid(format!(
                "`{key}` is moved and changed by whoever it is for, whoever asked for it, or one who may approve: \
                 ask `{}`",
                task.asked_by
            )));
        }
        if version != saw {
            return Err(Error::Conflict(vec![Moved {
                key: key.clone(),
                saw: Some(saw),
                now: Some(version),
            }]));
        }
        let known = self.newest(task.locks.iter().map(Lock::key).collect()).await?;
        let own = known
            .values()
            .filter(|record| Lock::read(&record.fact).is_some_and(|lock| lock.task.as_ref() == Some(key)));
        let locks = own.map(|record| (record.key.clone(), record.version)).collect();
        Ok(Holding { key: key.clone(), version, task, locks })
    }

    /// The address of now of a page that this caller may read. Any other is refused as if it did not exist.
    pub(crate) fn a_page_for(&self, who: &Who, page: &Key) -> Result<Key, Error> {
        let index = self.index();
        let now = index.place_now(page);
        let may = index.id(&now).is_some_and(|id| !index.is_trashed(&now) && self.reads_page(who, id));
        if may { Ok(now) } else { Err(Error::NotFound(page.clone())) }
    }

    /// Whether this caller may know of a task: they may read every page that it is about, or work on it already.
    pub(crate) fn sees(&self, who: &Who, index: &Index, entry: &Entry) -> bool {
        let holds_it = matches!(entry.state(), State::Claimed(claim) if claim.by == who.name.as_str());
        holds_it || entry.places().all(|place| self.sees_place(who, index, place))
    }

    /// Whether this caller may know of a place. Where nothing stands, the nearest page above says so.
    pub(crate) fn sees_place(&self, who: &Who, index: &Index, place: &Key) -> bool {
        index.guard(place).is_none_or(|id| self.reads_page(who, id))
    }

    /// What a person changed about a task since it was claimed.
    pub(crate) fn new_words(task: &Task, now: Version) -> Option<NewWords> {
        let State::Claimed(claim) = &task.state else { return None };
        claim.words?;
        let by = task.changed.as_ref()?.by.clone();
        Some(NewWords { version: now, by, title: task.title.clone(), goal: task.goal.clone() })
    }

    /// Says by which words the work goes on, if its holder names some.
    pub(crate) async fn follow_words(
        &self,
        holding: &mut Holding,
        words: Option<Version>,
    ) -> Result<(), Error> {
        let Some(words) = words else { return Ok(()) };
        let versions = self.history(std::slice::from_ref(&holding.key)).await?.remove(0);
        let named = versions.iter().find(|one| one.version == words);
        let then = named.and_then(|one| Task::read(&one.fact));
        let is_newest =
            then.is_some_and(|then| (&then.title, &then.goal) == (&holding.task.title, &holding.task.goal));
        let State::Claimed(claim) = &mut holding.task.state else { return Ok(()) };
        // Between its claim and now, there can be more than one change.
        if named.is_none() || !is_newest && claim.words.is_none_or(|older| words < older) {
            return Err(Error::Invalid(format!(
                "`words` is {}, and `{}` has no such version since your claim: name the one that `new_words` gave",
                words.0, holding.key
            )));
        }
        claim.words = (!is_newest).then_some(words);
        Ok(())
    }
}

/// The page where a task stands.
fn stands_on(task: &Task) -> Option<&Key> {
    task.page.as_ref().or(task.scope.as_ref().filter(|_| !task.on_no_page))
}

fn said(who: &Who, at: Timestamp) -> Closed {
    Closed { by: who.name.to_string(), at }
}

/// The last day of the week of this moment, such as `2027-01-03`. Weeks begin on Monday.
fn sunday(at: Timestamp) -> String {
    let days = at.as_millis().div_euclid(A_DAY);
    // The first of January 1970 was a Thursday.
    let left = 6 - (days + 3).rem_euclid(7);
    let sunday = Timestamp::from_millis((days + left) * A_DAY).unwrap_or(at);
    sunday.to_string().chars().take(10).collect()
}
