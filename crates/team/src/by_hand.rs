//! What people do with tasks by hand: moving them, changing what they ask for, and reading their own.
//!
//! An agent claims a task and hands it in, and a claim ends by itself. A person only says how far they are.

use std::cmp::Reverse;

use factkeep_contract::{
    Artifact, At, Body, Closed, Dependency, Expected, Fact, Follows, Input, Key, Kind, Lock, PageOrder,
    Record, Review, State, Status, Store, Task, Timestamp, Version, Write, is_today, views_of,
};
use factkeep_core::{OnlyPeople, day_of, holds, ticks};

use crate::asking::{a_day, a_title, for_someone, is_agent, too_long};
use crate::claiming::{Holding, holder, needed};
use crate::day::day_there;
use crate::error::{Error, Moved};
use crate::handing::{has_words, is_ordered, is_theirs, wants_a_yes, with_words, words_in, words_of};
use crate::index::{BriefPart, Entry, Index};
use crate::shapes::{
    AddResult, ChangeTask, ChangedTask, Line, MoveTask, MovedTask, MyTasks, MyTasksAsk, NewWords, OpenTask,
    OpenedTask, Role, SeenBy, TakeForDay, TaskIs, WasTakenForDay, Who,
};
use crate::team::{ROUNDS, Team};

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
        if ask.writing && ask.to != TaskIs::ToDo {
            return Err(Error::Invalid(
                "`writing` goes only with `to_do`: a page that is still written is not begun".into(),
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
                && !ask.writing
            {
                return Err(Error::Invalid(format!(
                    "{} works on `{}`, and moves it when it is done: change its words, take it back, or drop it",
                    holder(claim),
                    ask.task
                )));
            }
            let is = line.is.ok_or_else(|| Error::NotFound(ask.task.clone()))?;
            match (&task.state, is) {
                (State::Done, TaskIs::Waits) => {
                    return Err(Error::Invalid(format!(
                        "what `{}` gave waits for a yes: say yes or no to that",
                        ask.task
                    )));
                }
                (_, TaskIs::Waits) if !drops && !ask.writing => {
                    return Err(Error::Invalid(format!(
                        "`{}` waits for a person: answer it, or drop it",
                        ask.task
                    )));
                }
                _ => {}
            }
            if ask.writing && task.own_page.is_none() {
                return Err(Error::Invalid(format!(
                    "`{}` has no page of its own to write on: open it as a page first",
                    ask.task
                )));
            }
            if ask.writing && task.planned.is_some() {
                return Err(Error::Invalid(format!(
                    "`{}` is a step of a plan that a person approved: change the plan, and say yes to it again",
                    ask.task
                )));
            }
            if is == ask.to && !ask.for_nobody && (!ask.writing || task.writing) {
                return Ok(MovedTask { line, undo: None });
            }
            // What waited cannot wait again, and a claim that was ended is over.
            let mut undo = (is != TaskIs::Waits).then(|| MoveTask::to(&ask.task, ask.saw, is));
            if let (Some(undo), true) = (&mut undo, matches!(is, TaskIs::Done | TaskIs::Dropped)) {
                undo.note.clone_from(&task.note);
            }
            if matches!(&task.state, State::Claimed(claim) if holds(claim.until, now)) {
                undo = Some(MoveTask::to(&ask.task, ask.saw, TaskIs::ToDo));
            }
            if ask.writing {
                // Only a look at the page hands it over again, so no other press does.
                undo = None;
                (task.writing, task.order) = (true, None);
                task.questions.clear();
            }
            match ask.to {
                TaskIs::ToDo | TaskIs::Waits => {
                    (task.state, task.begun, task.tries) = (State::Open, None, 0);
                    if ask.for_nobody {
                        task.agent = None;
                    }
                    if is_ordered(task) {
                        wants_a_yes(task);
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
        let nothing_else = ask.follows.is_none() && !ask.add_boxes;
        if (&title, &goal, &ask.agent, &ask.page, &ask.until) == (&None, &None, &None, &None, &None)
            && nothing_else
        {
            return Err(Error::Invalid("there is nothing to change: name what shall be different".into()));
        }
        for _ in 0..ROUNDS {
            let mut holding = self.by_hand(who, &ask.task, ask.saw).await?;
            let (version, now) = (holding.version, self.now());
            let task = &mut holding.task;
            if task.planned.is_some() && (title.is_some() || goal.is_some()) {
                return Err(Error::Invalid(format!(
                    "`{}` is a step of a plan that a person approved: change the words there, and say yes to the plan again",
                    ask.task
                )));
            }
            if goal.is_some() && task.own_page.is_some() && (task.writing || task.order.is_some()) {
                return Err(Error::Invalid(format!(
                    "the words of `{}` stand on its page: change them there",
                    ask.task
                )));
            }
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
                if is_ordered(task) {
                    wants_a_yes(task);
                }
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
            keep_the_claim(task, version);
            if let State::Claimed(claim) = &mut task.state
                && other_words
            {
                claim.words = claim.words.or(Some(version));
            }
            let (mut writes, mut expected) = (Vec::new(), Vec::new());
            let own = task.own_page.clone().filter(|own| self.index().newest(own).is_some());
            if let Some(to) = &ask.follows {
                let page = to.as_ref().map(|to| self.a_page_for(who, to)).transpose()?;
                if let Some(page) = page.as_ref().filter(|page| {
                    own.as_ref().is_some_and(|own| page.is_within(own))
                        || task.own_page.as_ref() == Some(*page)
                }) {
                    return Err(Error::Invalid(format!(
                        "`{page}` is a page of this task itself: choose one that says how such work is done"
                    )));
                }
                let new = page.map(|page| Follows { page, version: None, approved: false });
                undo.follows = Some(std::mem::replace(&mut task.follows, new).map(|old| old.page));
            }
            let there = match &own {
                Some(own) => self.newest([own.clone()].into()).await?.remove(own),
                None => None,
            };
            let new_text = self.with_boxes(who, ask, task, there.as_ref()).await?;
            if new_text.is_some() {
                has_words(task);
            }
            if let Some(own) = own {
                let above = own.as_str().rsplit_once('/').map(|(above, _)| above);
                let place = stands_on(task).cloned();
                if ask.page.is_some() && above != place.as_ref().map(Key::as_str) {
                    let (now, all, unmoved) = self.takes_along(&own, place.as_ref()).await?;
                    (writes, expected) = (all, unmoved);
                    task.inputs
                        .iter_mut()
                        .filter(|input| input.key == own)
                        .for_each(|input| input.key = now.clone());
                    task.own_page = Some(now);
                }
                let title = title.as_deref().filter(|_| undo.title.is_some());
                if title.is_some() || new_text.is_some() {
                    let Some(now) = there else { continue };
                    if let Some(fact) = with_words(&now, title, new_text)? {
                        // It can move in the same commit.
                        match writes.iter_mut().find(|write| write.from.as_ref() == Some(&own)) {
                            Some(write) => write.fact = fact,
                            None => {
                                writes.push(Write::new(own.clone(), fact));
                                expected.push(Expected { key: own, version: Some(now.version) });
                            }
                        }
                    }
                }
            }
            let place = writes.len();
            if let Some(done) = self.write_beside(who, writes, expected, written(&holding)).await? {
                undo.saw = done.versions[place];
                let works_by_older =
                    works.filter(|_| other_words).and_then(|claim| Key::parse(&claim.by).ok());
                return Ok(ChangedTask { line: self.line(&ask.task).await?, undo, works_by_older });
            }
        }
        Err(Error::Busy)
    }

    /// The text of the page of a task with the boxes of what it follows, if they come into it now.
    async fn with_boxes(
        &self,
        who: &Who,
        ask: &ChangeTask,
        task: &Task,
        there: Option<&Record>,
    ) -> Result<Option<String>, Error> {
        let chooses = matches!(ask.follows, Some(Some(_)));
        if !chooses && !ask.add_boxes {
            return Ok(None);
        }
        let wrong = |why: &str| Err(Error::Invalid(format!("`{}` {why}", ask.task)));
        let Some(page) = task.follows.as_ref().map(|follows| &follows.page) else {
            return wrong("follows no page, so there are no boxes to add: choose one first");
        };
        let page = self.a_page_for(who, page)?;
        let found = self.followed(&page).await?;
        let text = there.and_then(words_of).map(|(_, text)| text);
        let (Some(found), Some(text)) = (found, text) else {
            return if ask.add_boxes { wrong("has no page with words to add boxes to") } else { Ok(None) };
        };
        if !ask.add_boxes {
            // Whoever wrote boxes there has said already what must be true.
            return Ok(if ticks(&text).is_empty() { found.with_boxes(&text) } else { None });
        }
        if !found.applied.approved {
            return Err(Error::Invalid(format!(
                "nobody approved `{page}`, so its boxes are only a proposal: approve it first, or write your own"
            )));
        }
        match found.with_boxes(&text) {
            Some(text) => Ok(Some(text)),
            None => wrong("has each of these boxes already"),
        }
    }

    /// Makes a page of a task, or gives the one that it has. The page begins with the words of the task, and whoever does
    /// the task reads it. Needs the same person as [`Team::move_task`].
    pub async fn open_task(&self, who: &Who, ask: &OpenTask) -> Result<OpenedTask, Error> {
        self.may_as_a_person(who, OnlyPeople::MoveTask)?;
        for _ in 0..ROUNDS {
            let mut holding = self.by_hand(who, &ask.task, ask.saw).await?;
            let task = &mut holding.task;
            if let Some(own) = &task.own_page {
                let version = {
                    let index = self.index();
                    index.newest(own).filter(|_| !index.is_trashed(own))
                };
                if let Some(version) = version {
                    let page = Dependency::new(own.clone(), version);
                    return Ok(OpenedTask { line: self.line(&ask.task).await?, page });
                }
            }
            let own = self.a_place(stands_on(task), &name_for(&task.title), None).await?;
            let body = Body::Markdown(task.goal.clone());
            let page = Artifact {
                title: task.title.clone(),
                body,
                cites: Vec::new(),
                from_file: None,
                trashed: false,
                asks: None,
            };
            let fact = Fact::new(page.to_value(), Kind::Asserted, Status::Proposed);
            task.own_page = Some(own.clone());
            task.inputs.push(Input { key: own.clone(), version: None, newest: true });
            // Whoever opens it reads these words, and stands for them. Those of a step stand in its plan.
            if task.planned.is_none() && !task.writing {
                task.order = Some(PageOrder {
                    page: Dependency::new(own.clone(), Version(1)),
                    by: who.name.to_string(),
                    at: self.now(),
                    answers: Vec::new(),
                    only_opened: true,
                });
            }
            keep_the_claim(task, holding.version);
            let writes = vec![Write::new(own.clone(), fact)];
            let expected = vec![Expected { key: own.clone(), version: None }];
            if let Some(done) = self.write_beside(who, writes, expected, written(&holding)).await? {
                let page = Dependency::new(own, done.versions[0]);
                return Ok(OpenedTask { line: self.line(&ask.task).await?, page });
            }
        }
        Err(Error::Busy)
    }

    /// A free place below this one, or at the top. The page at `own` may go back to where it was.
    pub(crate) async fn a_place(
        &self,
        below: Option<&Key>,
        name: &str,
        own: Option<&Key>,
    ) -> Result<Key, Error> {
        // Also where a page stood once: its address leads on to where that went.
        for number in 1..=100 {
            let name = if number == 1 { name.to_owned() } else { format!("{name}-{number}") };
            let key = below.map_or(name.clone(), |below| format!("{below}/{name}"));
            let key = Key::parse(&key).map_err(|error| Error::Invalid(error.to_string()))?;
            let there = self.store().history(std::slice::from_ref(&key), At::Latest).await?.concat();
            if there.last().is_none_or(|last| Some(last.now()) == own) {
                return Ok(key);
            }
        }
        Err(Error::Invalid(format!("there are too many pages called `{name}` there: give it another title")))
    }

    /// The writes that take the own page of a task below another one, with all that belongs to it.
    async fn takes_along(
        &self,
        own: &Key,
        to: Option<&Key>,
    ) -> Result<(Key, Vec<Write>, Vec<Expected>), Error> {
        if to.is_some_and(|to| to.is_within(own)) {
            return Err(Error::Invalid(format!(
                "`{own}` is its own page, so the task cannot stand there or below: choose another page"
            )));
        }
        let name = own.as_str().rsplit('/').next().unwrap_or_default();
        let place = self.a_place(to, name, Some(own)).await?;
        let mut going = Vec::new();
        for page in self.index().page_and_below(own) {
            let rest = page.as_str().strip_prefix(own.as_str()).unwrap_or_default();
            let new =
                Key::parse(&format!("{place}{rest}")).map_err(|error| Error::Invalid(error.to_string()))?;
            going.push((page, new));
        }
        let mut all = going.clone();
        for (page, new) in &going {
            let (from, to) = (Review::scope(page), Review::scope(new));
            for beside in self.reviews(page).await? {
                let name =
                    beside.as_str().strip_prefix(from.as_str()).and_then(|name| name.strip_prefix('/'));
                // Those of the pages below lie there too, and come with their own page.
                if let Some(name) = name.filter(|name| !name.contains('/')) {
                    all.push((beside.clone(), crate::index::below(to.as_str(), name)));
                }
            }
            all.push((views_of(Some(page)), views_of(Some(new))));
        }
        let known = self.newest(all.iter().map(|(from, _)| from.clone()).collect()).await?;
        let (mut writes, mut expected) = (Vec::new(), Vec::new());
        for (from, to) in all {
            let Some(now) = known.get(&from) else { continue };
            writes.push(Write::new(to.clone(), now.fact.clone()).moved_from(from.clone()));
            expected.push(Expected { key: from, version: Some(now.version) });
            expected.push(Expected { key: to, version: None });
        }
        Ok((place, writes, expected))
    }

    /// If these writes change the title of a page that a task was opened as, the task that is not among them gets it too. And
    /// if a person writes the first words on such a page, the task hears that it is an order now.
    pub(crate) async fn same_titles(
        &self,
        who: &Who,
        writes: &[Write],
    ) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let others: Vec<(Key, Option<String>, Option<&Write>)> = {
            let index = self.index();
            let changed = writes.iter().filter_map(|write| {
                let title = title_of(write)?;
                let (task, old) = index.opened_as(&write.key)?;
                let title = (old != title).then_some(title);
                let first = (!is_agent(who) && index.is_only_opened(task)).then_some(write);
                let is_here = writes.iter().any(|one| one.key == *task);
                ((title.is_some() || first.is_some()) && !is_here).then(|| (task.clone(), title, first))
            });
            changed.collect()
        };
        let (mut more, mut unmoved) = (Vec::new(), Vec::new());
        for (key, title, first) in others {
            let asked = first.map(|write| write.key.clone()).into_iter().chain([key.clone()]);
            let mut known = self.newest(asked.collect()).await?;
            let Some(record) = known.remove(&key) else { continue };
            let Some(mut task) = self.task_in(&record) else { continue };
            // A new icon or property is no word.
            let is_new = |write: &Write| known.get(&write.key).and_then(words_of) != words_in(&write.fact);
            let has_first_words = first.is_some_and(is_new);
            if title.is_none() && !has_first_words {
                continue;
            }
            if let Some(title) = title {
                if a_title(&title).as_ref() != Ok(&title) {
                    return Err(Error::Invalid(format!(
                        "this page is the task `{key}`, and the title of a task is one short line: choose another one"
                    )));
                }
                task.title = title;
            }
            if has_first_words {
                has_words(&mut task);
            }
            keep_the_claim(&mut task, record.version);
            more.push(Write::new(key.clone(), task.fact()));
            unmoved.push(Expected { key, version: Some(record.version) });
        }
        Ok((more, unmoved))
    }

    /// The same for a task that these writes change already, such as with the push of its own page.
    pub(crate) fn same_title_here(&self, writes: &mut [Write]) {
        let titles: Vec<(Key, String)> = {
            let index = self.index();
            let title = |write: &Write| Some((index.opened_as(&write.key)?.0.clone(), title_of(write)?));
            writes.iter().filter_map(title).collect()
        };
        for (key, title) in titles {
            let Some(write) = writes.iter_mut().find(|write| write.key == key) else { continue };
            if let (Some(mut task), Ok(title)) = (Task::read(&write.fact), a_title(&title))
                && task.title != title
            {
                task.title = title;
                write.fact = task.fact();
            }
        }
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
    pub async fn my_tasks(&self, who: &Who, seen: &SeenBy, ask: &MyTasksAsk) -> Result<MyTasks, Error> {
        self.may(who, Role::Read, "looking at your tasks")?;
        let day = match &ask.day {
            Some(day) => a_day(day)?,
            None => self.now(),
        };
        let sunday = sunday(day);
        let today = ask.day.clone().unwrap_or_else(|| day_of(day));
        let taken_for = |key: &Key| seen.days.get(key).filter(|day| **day >= today).cloned();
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
            let until = until.into_iter().chain(taken_for(key).filter(|_| is_mine)).min();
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
        let shown = this_week.iter().chain(&later);
        let days = shown
            .filter_map(|line| Some(TakeForDay { day: Some(taken_for(&line.key)?), task: line.key.clone() }));
        let days = days.collect();
        let done_total = done.len();
        let done = done.iter().take(SHOWN).filter_map(|(_, key)| index.line(key, now));
        let done = done.map(|shown| shown.line).collect();
        Ok(MyTasks {
            this_week,
            this_week_total,
            later,
            later_total,
            asked,
            asked_total,
            days,
            done,
            done_total,
        })
    }

    /// Takes a task for a day, or for none. Nothing is written: whoever keeps what a person has seen keeps this too.
    /// Needs `read`, and the person that the task is for.
    pub async fn take_for_day(
        &self,
        who: &Who,
        seen: &SeenBy,
        ask: &TakeForDay,
    ) -> Result<WasTakenForDay, Error> {
        self.may(who, Role::Read, "taking a task for a day")?;
        if is_agent(who) {
            return Err(Error::Invalid(format!(
                "`{}` is no person, and only a person takes a task for a day: an agent claims it",
                who.name
            )));
        }
        self.refresh().await?;
        self.look_up_decisions().await?;
        let (now, index) = (self.now(), self.index());
        let entry = index.entry(&ask.task).filter(|entry| self.sees(who, &index, entry));
        let entry = entry.ok_or_else(|| Error::NotFound(ask.task.clone()))?;
        if let Some(day) = &ask.day {
            a_day(day)?;
            // Behind UTC it can still be yesterday.
            if *day < day_there(now, Some(-720)) {
                return Err(Error::Invalid(format!(
                    "`{day}` is over: take the task for today or a day to come"
                )));
            }
            let is = index.line(&ask.task, now).and_then(|shown| shown.line.is);
            if entry.agent.as_ref() != Some(&who.name) || matches!(is, Some(TaskIs::Done | TaskIs::Dropped)) {
                return Err(Error::Invalid(format!(
                    "`{}` is no open task of yours: take one that is for you",
                    ask.task
                )));
            }
        }
        let undo = TakeForDay { day: seen.days.get(&ask.task).cloned(), ..ask.clone() };
        Ok(WasTakenForDay { now: ask.clone(), undo })
    }

    /// The task as this person read it, if they may move and change it.
    pub(crate) async fn by_hand(&self, who: &Who, key: &Key, saw: Version) -> Result<Holding, Error> {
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
        if self.index().part_of_brief(key).is_some_and(|part| part != BriefPart::Reads) {
            return Err(Error::Invalid(format!(
                "`{key}` belongs to a brief: change that, let it be written, or drop it there"
            )));
        }
        if task.under.is_some() || task.question.is_some() {
            return Err(Error::Invalid(format!(
                "`{key}` is a question, and ends with its answer: close it there, or ask another one"
            )));
        }
        if !is_theirs(who, &task) {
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

    /// The address of now of a page or a plain fact that this caller may read. A fact has no wall of its own: the nearest
    /// page above it says who may know of it. Any other is refused as if it did not exist, and so is the Today of anyone.
    pub(crate) fn a_fact_for(&self, who: &Who, fact: &Key) -> Result<Key, Error> {
        let index = self.index();
        let now = index.place_now(fact);
        let stands = index.newest(&now).is_some() && !index.is_trashed(&now) && !is_today(&now);
        if stands && self.sees_place(who, &index, &now) {
            Ok(now)
        } else {
            Err(Error::NotFound(fact.clone()))
        }
    }

    /// Whether this caller may know of a task: they may read every page that it is about, or work on it now. A claim that
    /// is over opens nothing.
    pub(crate) fn sees(&self, who: &Who, index: &Index, entry: &Entry) -> bool {
        let holds_it = matches!(
            entry.state(),
            State::Claimed(claim) if claim.by == who.name.as_str() && claim.until > self.now()
        );
        holds_it || entry.places().all(|place| self.sees_place(who, index, place))
    }

    /// Refuses a task that this caller may not know of, in the same words as one that does not exist. One that the index
    /// does not know came after the last look: nobody can say yet what it is about.
    pub(crate) fn must_see(&self, who: &Who, task: &Key) -> Result<(), Error> {
        let index = self.index();
        let may = index.entry(task).is_some_and(|entry| self.sees(who, &index, entry));
        if may { Ok(()) } else { Err(Error::NotFound(task.clone())) }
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
        Some(NewWords { version: now, by, title: task.title.clone(), goal: task.goal.clone(), order: None })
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

/// Lets whoever holds a task go on by the number that they have, though someone else writes the task now.
pub(crate) fn keep_the_claim(task: &mut Task, version: Version) {
    if let State::Claimed(claim) = &mut task.state {
        claim.claim = claim.claim.or(Some(version));
    }
}

/// The task alone. Its locks stay as they are.
pub(crate) fn written(holding: &Holding) -> (Write, Expected) {
    let expected = Expected { key: holding.key.clone(), version: Some(holding.version) };
    (Write::new(holding.key.clone(), holding.task.fact()), expected)
}

/// What the page is called that this writes. Nothing for one that only moves.
fn title_of(write: &Write) -> Option<String> {
    if write.from.is_some() {
        return None;
    }
    Some(Artifact::read(&write.fact)?.ok()?.title.trim().to_owned())
}

/// The last part of the address of a page with this title.
pub(crate) fn name_for(title: &str) -> String {
    let lower = title.to_lowercase();
    let words = lower.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty());
    let name: String = words.collect::<Vec<_>>().join("-").chars().take(60).collect();
    match name.trim_end_matches('-') {
        "" => "task".into(),
        name => name.into(),
    }
}

/// The page where a task stands.
fn stands_on(task: &Task) -> Option<&Key> {
    task.page.as_ref().or(task.scope.as_ref().filter(|_| !task.on_no_page))
}

pub(crate) fn said(who: &Who, at: Timestamp) -> Closed {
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
