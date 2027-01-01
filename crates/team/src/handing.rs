//! Work that begins as a page. A person writes it, hands over what is on the screen, and exactly that is the order.
//!
//! The order is one version of the page. A later one counts too, as long as each change since came from the person who handed
//! it over. Once anybody else wrote there, also one who may hand it over, nothing after that is an order before somebody
//! hands the page over again. So nobody gives an agent orders in the name of another one.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use factkeep_contract::{
    Applied, Artifact, At, Body, BoxSeen, CanvasElement, CanvasKind, Dependency, Expected, Fact, Follows,
    Input, Key, PageOrder, Plan, Record, Review, State, Status, Store, Task, Value, Version,
};
use factkeep_core::{OnlyPeople, applied, ticks, with_ticks};
use serde_json::json;

use crate::asking::is_agent;
use crate::by_hand::{keep_the_claim, said, written};
use crate::claiming::Holding;
use crate::index::{BriefPart, FOLLOWS_NOTHING, by_a_person};
use crate::leaving::{is_trashed, page_in};
use crate::names::{FOLDER, path_of};
use crate::planning::last_holder;
use crate::shapes::{
    Around, Assign, BoxShown, ChangedSince, FollowedPage, GiveCanvas, GiveTask, GivenCanvas, Line, Made,
    Missing, NewWords, NotHere, OrderShown, OrderText, PageAt, PageInside, Push, Role, SawBox, TaskIs, Who,
    WorkPage,
};
use crate::team::{ROUNDS, Team, role};
use crate::{Error, Moved};

/// So many pages inside a page of work come with it at once. The others can be read there.
const MOST_INSIDE: usize = 20;
/// So many of those that did not come are named.
const MOST_NOT_HERE: usize = 10;
/// So many pages come from the links on it.
const MOST_LINKS: usize = 20;
/// So many of the pages in what a task follows are named.
const MOST_NAMED: usize = 50;
/// The most characters that say what an agent saw for one box.
const LONGEST_SAW: usize = 500;

/// Below which page a result of work with this order is named: the page of the order, unless the scope lies elsewhere.
pub fn results_below<'a>(order: &'a Key, scope: Option<&'a Key>) -> &'a Key {
    scope.filter(|scope| !order.is_within(scope)).unwrap_or(order)
}

/// Why nobody writes a result over the order, and what to do instead. An agent reads it and does it, so both names are
/// there in full, with the ending that its file has.
fn is_the_order(page: &Key, scope: Option<&Key>, made: &Value) -> Error {
    let below = results_below(page, scope);
    let ending = ending_of(made);
    let at = path_of(page);
    Error::Invalid(format!(
        "`outputs/{at}{ending}`, like `inputs/{at}{ending}`, is the page with your order, and that stays as it is. Nothing \
         was written. Rename your file to `outputs/{}/result{ending}` and push again. Over MCP, send the same under the key \
         `{below}/result`",
        path_of(below)
    ))
}

/// How the name of a file ends that holds this.
fn ending_of(made: &Value) -> String {
    match page_in(made).map(|page| page.body) {
        Some(Body::Html(_)) => ".html".into(),
        Some(Body::Table(_)) => ".csv".into(),
        Some(Body::Json(_)) => ".json".into(),
        Some(Body::Canvas(_)) => ".json".into(),
        Some(Body::Folder(_)) => FOLDER.into(),
        Some(Body::File(file)) => {
            file.name.rsplit_once('.').map(|(_, ending)| format!(".{ending}")).unwrap_or_default()
        }
        Some(Body::Markdown(_)) | None => ".md".into(),
    }
}

/// What counts as the order of a task now.
pub(crate) struct OrderNow {
    pub order: PageOrder,
    /// Each version that was the order before that, since a person handed one over.
    before: Vec<PageOrder>,
    title: String,
    text: String,
    /// The first change since then that nobody stands for.
    pub other: Option<ChangedSince>,
}

impl OrderNow {
    /// Reads it from every version of the page. None if the page has no such version in words.
    fn of(task: &Task, versions: &[Record]) -> Option<Self> {
        let handed = task.order.clone()?;
        let from = versions.iter().position(|record| record.version == handed.page.version)?;
        let mut words = words_of(&versions[from])?;
        let (mut order, mut before, mut other) = (handed.clone(), Vec::new(), None);
        for record in &versions[from + 1..] {
            let new = words_of(record);
            // Whoever wrote it, it says the same as the order. So does a page that somebody put back as it was.
            if new.as_ref() == Some(&words) {
                other = None;
                continue;
            }
            let by = record.by.person.as_deref().filter(|name| by_a_person(record) && *name == handed.by);
            match (new, by) {
                (Some(new), Some(by)) if other.is_none() => {
                    let next = PageOrder {
                        page: Dependency::new(handed.page.key.clone(), record.version),
                        by: by.to_owned(),
                        at: record.recorded_at,
                        answers: handed.answers.clone(),
                        only_opened: handed.only_opened,
                    };
                    before.push(std::mem::replace(&mut order, next));
                    words = new;
                }
                _ if other.is_none() => {
                    let by = record.by.person.clone().or_else(|| record.by.agent.clone());
                    other = Some(ChangedSince {
                        version: record.version,
                        by: by.unwrap_or_default(),
                        at: record.recorded_at,
                    });
                }
                _ => {}
            }
        }
        let (title, text) = words;
        Some(Self { order, before, title, text, other })
    }

    pub(crate) fn in_words(&self) -> OrderText {
        shown(&self.order, self.title.clone(), self.text.clone(), self.other.is_some())
    }
}

/// The title and the words of a page. None for one that is no Markdown.
pub(crate) fn words_of(page: &Record) -> Option<(String, String)> {
    words_in(&page.fact)
}

/// The same for a page that is about to be written.
pub(crate) fn words_in(fact: &Fact) -> Option<(String, String)> {
    let Artifact { title, body: Body::Markdown(text), .. } = Artifact::read(fact)?.ok()? else {
        return None;
    };
    Some((title, text))
}

/// The order of a person is on the page of this task. What an agent makes of it waits for a yes, and what a person does
/// themself needs none.
pub(crate) fn wants_a_yes(task: &mut Task) {
    task.needs_yes |= !task.agent.as_ref().is_some_and(|name| name.as_str().starts_with("people/"));
}

/// Whether the page of this task is an order. One that somebody only opened, to look at it, is none.
pub(crate) fn is_ordered(task: &Task) -> bool {
    task.order.as_ref().is_some_and(|order| !order.only_opened)
}

/// A person wrote on the page of this task, so from now on its rules count.
pub(crate) fn has_words(task: &mut Task) {
    if let Some(order) = &mut task.order {
        order.only_opened = false;
        // What is over gave its results before that. If it begins again, it is asked for there.
        if !matches!(task.state, State::Done | State::Dropped(_)) {
            wants_a_yes(task);
        }
    }
}

/// Refuses to write on a page while someone asks whether it may go to the trash or come back: with other words, that
/// question would be gone, and nobody had answered it.
pub(crate) fn no_question_open(page: &Record) -> Result<(), Error> {
    if Artifact::asks(&page.fact).is_none() {
        return Ok(());
    }
    Err(Error::Invalid(format!(
        "someone asks about `{}` and the trash: say yes or no to that first, in Today or on the page. Nothing was written",
        page.key
    )))
}

/// The same page with other words. Nobody has approved these. None if it is no page.
pub(crate) fn with_words(
    page: &Record,
    title: Option<&str>,
    text: Option<String>,
) -> Result<Option<Fact>, Error> {
    no_question_open(page)?;
    let Some(Ok(mut artifact)) = Artifact::read(&page.fact) else { return Ok(None) };
    if let Some(title) = title {
        title.clone_into(&mut artifact.title);
    }
    if let Some(text) = text {
        artifact.body = Body::Markdown(text);
    }
    let mut fact = page.fact.clone();
    fact.value = artifact.to_value();
    fact.status = Status::Proposed;
    Ok(Some(fact))
}

fn shown(order: &PageOrder, title: String, text: String, other_words: bool) -> OrderText {
    OrderText {
        page: order.page.clone(),
        by: order.by.clone(),
        at: order.at,
        title,
        boxes: ticks(&text).into_iter().map(|one| one.words).collect(),
        text,
        answers: order.answers.clone(),
        other_words,
    }
}

/// The page that a task follows, at the version that counts.
pub(crate) struct FollowedNow {
    pub applied: Applied,
    title: String,
    text: String,
    /// What must not have moved so that it still counts.
    unmoved: Vec<Expected>,
}

impl FollowedNow {
    /// The text of a page of work with the boxes of this one. None if nothing is left to add, and no box of a page without
    /// a yes ever is: its words are not those of the person who chose it.
    pub(crate) fn with_boxes(&self, text: &str) -> Option<String> {
        if self.applied.approved { with_ticks(text, &self.text) } else { None }
    }

    /// How many of its boxes are not in this text.
    fn to_add(&self, text: &str) -> usize {
        self.with_boxes(text).map_or(0, |new| ticks(&new).len().saturating_sub(ticks(text).len()))
    }
}

fn nothing_there(missing: Missing) -> FollowedPage {
    FollowedPage {
        page: None,
        title: String::new(),
        approved: false,
        missing: Some(missing),
        works_by: None,
        inside: Vec::new(),
    }
}

impl<S: Store> Team<S> {
    /// Hands the page of a task over as it is on the screen. `around` says where the links on it lead: those pages come with
    /// the task as information. Needs `work`, and the same person as [`Team::move_task`].
    pub async fn give_task(&self, who: &Who, ask: &GiveTask, around: &Around) -> Result<Line, Error> {
        self.may_as_a_person(who, OnlyPeople::MoveTask)?;
        for _ in 0..ROUNDS {
            let (version, _) = self.read_task(&ask.task).await?;
            let mut holding = self.by_hand(who, &ask.task, version).await?;
            let wrong = |why: &str| Err(Error::Invalid(format!("`{}` {why}", ask.task)));
            let task = &mut holding.task;
            if task.planned.is_some() {
                return wrong(
                    "is a step of a plan that a person approved: change the words there, and say yes to the plan again",
                );
            }
            let Some(own) = task.own_page.clone() else {
                return wrong("has no page of its own: open it as a page first, and hand that over");
            };
            let versions = self.history(std::slice::from_ref(&own)).await?.concat();
            let newest = versions.last().filter(|page| !Artifact::is_trashed(&page.fact));
            let now = newest.map(|page| page.version);
            if now != Some(ask.saw) {
                return Err(Error::Conflict(vec![Moved { key: own, saw: Some(ask.saw), now }]));
            }
            if matches!(task.state, State::Done | State::Dropped(_)) {
                return wrong("is over: ask for a new task, or move it to `to_do` first");
            }
            if task.begun.is_some() {
                return wrong("is done by hand: move it to `to_do` first, and then hand it over");
            }
            let Some((_, text)) = newest.and_then(words_of) else {
                return wrong("has a page without words that an agent can read: write its text in Markdown");
            };
            let is_planned = task.plan.as_ref().is_some_and(|plan| plan.first || plan.page.is_some());
            let wants_plan = ask.plan && !is_planned;
            let is_worked_on = matches!(task.state, State::Claimed(_));
            if wants_plan && is_worked_on {
                return wrong("is worked on already: take it back first if you want to see a plan");
            }
            let stands = OrderNow::of(task, &versions).is_some_and(|now| now.other.is_none());
            if stands && !task.writing && !wants_plan && is_ordered(task) {
                return self.line(&ask.task).await;
            }
            if task.writing {
                task.goal.clone_from(&text);
            }
            wants_a_yes(task);
            if wants_plan {
                task.plan.get_or_insert_with(Plan::default).first = true;
            }
            task.writing = false;
            task.order = Some(PageOrder {
                page: Dependency::new(own.clone(), ask.saw),
                by: who.name.to_string(),
                at: self.now(),
                answers: Vec::new(),
                only_opened: false,
            });
            let mut linked = 0;
            for link in around.links.values() {
                let Ok(page) = self.a_fact_for(who, link) else { continue };
                let is_known = page.is_within(&own) || task.inputs.iter().any(|input| input.key == page);
                if linked < MOST_LINKS && !is_known {
                    task.inputs.push(Input { key: page, version: None, newest: false });
                    linked += 1;
                }
            }
            told_of_new_words(task, holding.version);
            task.changed = Some(said(who, self.now()));
            let expected = vec![Expected { key: own, version: now }];
            if self.write_beside(who, Vec::new(), expected, written(&holding)).await?.is_some() {
                return self.line(&ask.task).await;
            }
        }
        Err(Error::Busy)
    }

    /// What a page says about the task that it is. `None` for any other page. Needs `read`.
    pub async fn page_of_work(&self, who: &Who, page: &Key) -> Result<Option<WorkPage>, Error> {
        self.may(who, Role::Read, "looking at a page")?;
        self.refresh().await?;
        self.look_up_decisions().await?;
        let found = {
            let index = self.index();
            let task = index.opened_as(&index.place_now(page)).map(|(task, _)| task.clone());
            task.filter(|task| index.entry(task).is_some_and(|entry| self.sees(who, &index, entry)))
        };
        let Some(key) = found else { return Ok(None) };
        let (_, task) = self.read_task(&key).await?;
        let line = self.line(&key).await?;
        let Some(own) = &task.own_page else { return Ok(None) };
        let versions = self.history(std::slice::from_ref(own)).await?.concat();
        let text = versions.last().and_then(words_of).map(|(_, text)| text).unwrap_or_default();
        let now = OrderNow::of(&task, &versions).filter(|_| !task.writing);
        let is_over = matches!(task.state, State::Done | State::Dropped(_));
        let changed = now.as_ref().and_then(|now| now.other.clone()).filter(|_| !is_over);
        let part = self.index().part_of_brief(&key);
        let may_give = !is_agent(who)
            && role(who) >= Role::Work
            && is_theirs(who, &task)
            && task.step.is_none()
            && task.planned.is_none()
            && part.is_none_or(|part| part == BriefPart::Reads)
            && (line.writing || (changed.is_some() && task.begun.is_none()));
        let order = now.as_ref().map(|now| {
            let PageOrder { page, by, at, .. } = &now.order;
            OrderShown { version: page.version, by: by.clone(), at: *at }
        });
        let works_by = self.works_by(&key, &task).await?.map(|order| order.page.version);
        let (follows, boxes_to_add) = match &task.follows {
            Some(follows) => self.shown_follows(who, &key, &task, follows, &text).await?,
            None => (None, 0),
        };
        let seen = |words: &String| task.seen.iter().find(|one| one.words == *words).cloned();
        let boxes = ticks(&text).into_iter().map(|one| BoxShown {
            seen: seen(&one.words),
            words: one.words,
            heading: one.heading,
            ticked: one.ticked,
        });
        let asks = matches!(task.state, State::Waiting(_)) && !task.questions.is_empty();
        Ok(Some(WorkPage {
            is: line.is.unwrap_or(TaskIs::ToDo),
            writing: line.writing,
            task: line,
            may_give,
            order,
            changed,
            works_by,
            follows,
            boxes_to_add,
            boxes: boxes.collect(),
            questions_by: last_holder(&task).filter(|_| asks),
            questions: if asks { task.questions } else { Vec::new() },
        }))
    }

    /// The tasks that some of these pages are the own page of, by the page. Only those of which this caller may know.
    pub async fn tasks_of(&self, who: &Who, pages: &[Key]) -> Result<BTreeMap<Key, Key>, Error> {
        self.refresh().await?;
        let index = self.index();
        let task = |page: &Key| {
            let (task, _) = index.opened_as(page).filter(|_| !index.is_gone(page))?;
            let is_seen = index.entry(task).is_some_and(|entry| self.sees(who, &index, entry));
            is_seen.then(|| (page.clone(), task.clone()))
        };
        Ok(pages.iter().filter_map(task).collect())
    }

    /// The own pages of all tasks of which this caller may know.
    pub async fn pages_of_work(&self, who: &Who) -> Result<HashSet<String>, Error> {
        self.refresh().await?;
        let index = self.index();
        let is_seen = |task: &Key| index.entry(task).is_some_and(|entry| self.sees(who, &index, entry));
        let all = index.opened().filter(|(page, task)| !index.is_gone(page) && is_seen(task));
        Ok(all.map(|(page, _)| page.to_string()).collect())
    }

    /// The order of a task as it is now. None if its goal is the order.
    pub(crate) async fn order_now(&self, task: &Task) -> Result<Option<OrderNow>, Error> {
        let Some(order) = &task.order else { return Ok(None) };
        let page = &order.page;
        let versions = self.history(std::slice::from_ref(&page.key)).await?.concat();
        OrderNow::of(task, &versions).map(Some).ok_or_else(|| {
            Error::Invalid(format!(
                "the order of this task is version {} of `{}`, and that is not there: hand its page over again",
                page.version.0, page.key
            ))
        })
    }

    /// The order that whoever holds a task goes by, or that its result follows. None if nobody claimed it.
    pub(crate) async fn works_by(&self, key: &Key, task: &Task) -> Result<Option<PageOrder>, Error> {
        let words = match &task.state {
            State::Claimed(claim) => claim.words,
            State::Done if !task.held_by.is_empty() => task.by_words,
            _ => return Ok(None),
        };
        let Some(words) = words else { return Ok(task.order.clone()) };
        // Someone changed the task since its claim. What it said then is still there.
        let versions = self.history(std::slice::from_ref(key)).await?.concat();
        let then = versions.iter().find(|record| record.version == words);
        let then = then.and_then(|record| self.task_in(record)).and_then(|task| task.order);
        Ok(then.or_else(|| task.order.clone()))
    }

    /// The same with all its words, for whoever holds the task.
    pub(crate) async fn order_of_claim(&self, key: &Key, task: &Task) -> Result<Option<OrderText>, Error> {
        let Some(order) = self.works_by(key, task).await? else { return Ok(None) };
        let versions = self.history(std::slice::from_ref(&order.page.key)).await?.concat();
        let page = versions.iter().find(|record| record.version == order.page.version);
        let Some((title, text)) = page.and_then(words_of) else { return Ok(None) };
        let other = OrderNow::of(task, &versions).is_some_and(|now| now.other.is_some());
        Ok(Some(shown(&order, title, text, other)))
    }

    /// What a person changed about a task since it was claimed, also on its page.
    pub(crate) async fn words_since(
        &self,
        key: &Key,
        task: &Task,
        version: Version,
    ) -> Result<Option<NewWords>, Error> {
        let told = Self::new_words(task, version);
        if !matches!(task.state, State::Claimed(_)) {
            return Ok(told);
        }
        let Some(now) = self.order_now(task).await? else { return Ok(told) };
        let was = self.works_by(key, task).await?.map(|order| order.page.version);
        let order = now.order;
        let is_other = was.is_some_and(|was| was != order.page.version);
        let by = if is_other { Some(order.by) } else { told.map(|told| told.by) };
        let order = is_other.then_some(order.page.version);
        Ok(by.map(|by| NewWords { version, by, title: now.title, goal: now.text, order }))
    }

    /// Says by which version of its order the work goes on, if its holder names one.
    pub(crate) async fn follow_order(
        &self,
        holding: &mut Holding,
        order: Option<Version>,
    ) -> Result<(), Error> {
        let Some(version) = order else { return Ok(()) };
        let Some(now) = self.order_now(&holding.task).await? else {
            return Err(Error::Invalid(format!(
                "`{}` has no page that is its order: leave out `order`",
                holding.key
            )));
        };
        let was = self.works_by(&holding.key, &holding.task).await?;
        if was.is_some_and(|was| was.page.version == version) {
            return Ok(());
        }
        let Some(order) = now.before.iter().chain([&now.order]).find(|one| one.page.version == version)
        else {
            let Dependency { key, version: right, .. } = &now.order.page;
            return Err(Error::Invalid(format!(
                "`order` is {}, and no person handed over such a version of `{key}`: name {}, or leave it out if you \
                 followed the words of your claim",
                version.0, right.0
            )));
        };
        holding.task.order = Some(order.clone());
        if let State::Claimed(claim) = &mut holding.task.state {
            claim.words = None;
        }
        Ok(())
    }

    /// Notes what an agent says about the boxes of its order.
    pub(crate) async fn note_seen(
        &self,
        who: &Who,
        holding: &mut Holding,
        seen: &[SawBox],
    ) -> Result<(), Error> {
        if seen.is_empty() {
            return Ok(());
        }
        let order = self.order_of_claim(&holding.key, &holding.task).await?;
        let boxes = order.map(|order| order.boxes).unwrap_or_default();
        let now = self.now();
        let mut known = Vec::new();
        for SawBox { words, is, saw } in seen {
            let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
            if !boxes.contains(&words) {
                let there: Vec<String> = boxes.iter().map(|one| format!("“{one}”")).collect();
                let there = if there.is_empty() { "it has none".into() } else { there.join(", ") };
                return Err(Error::Invalid(format!(
                    "the order has no box “{words}”: name a box by its words. These are there: {there}"
                )));
            }
            if known.contains(&words) {
                return Err(Error::Invalid(format!("`seen` names the box “{words}” twice: keep one")));
            }
            if saw.chars().count() > LONGEST_SAW {
                return Err(Error::Invalid(format!(
                    "what you saw for the box “{words}” has more than {LONGEST_SAW} characters: say it shorter"
                )));
            }
            let all = &mut holding.task.seen;
            all.retain(|one| one.words != words);
            all.push(BoxSeen {
                words: words.clone(),
                is: *is,
                saw: saw.trim().to_owned(),
                by: who.name.to_string(),
                at: now,
            });
            known.push(words);
        }
        Ok(())
    }

    /// Whether this caller may read the page that stands here.
    fn may_read(&self, who: &Who, page: &Key) -> bool {
        let index = self.index();
        self.sees_place(who, &index, page)
    }

    /// The page that a task follows, at the version that counts: the approved one, or else the newest. None if it is gone.
    pub(crate) async fn followed(&self, page: &Key) -> Result<Option<FollowedNow>, Error> {
        let keys = [Review::decision_key(page), page.clone()];
        let histories = self.history(&keys).await?;
        let [decisions, versions] = histories.as_slice() else { return Ok(None) };
        if versions.last().is_none_or(|newest| Artifact::is_trashed(&newest.fact)) {
            return Ok(None);
        }
        let Some(applied) = applied(versions, decisions, by_a_person) else { return Ok(None) };
        let record = versions.iter().find(|record| record.version == applied.version);
        let artifact = record.and_then(|record| Artifact::read(&record.fact)?.ok());
        let Some(Artifact { title, body, .. }) = artifact else { return Ok(None) };
        let text = if let Body::Markdown(text) = body { text } else { String::new() };
        let newest = histories.iter().map(|versions| versions.last().map(|record| record.version));
        let unmoved = keys.into_iter().zip(newest).map(|(key, version)| Expected { key, version }).collect();
        Ok(Some(FollowedNow { applied, title, text, unmoved }))
    }

    /// What a task follows, for its page, and how many boxes one press would add there.
    async fn shown_follows(
        &self,
        who: &Who,
        key: &Key,
        task: &Task,
        follows: &Follows,
        text: &str,
    ) -> Result<(Option<FollowedPage>, usize), Error> {
        let then = self.follows_then(key, task).await?;
        let works_by = then.filter(|then| then.page == follows.page).and_then(|then| then.version);
        if !self.may_read(who, &follows.page) {
            return Ok((Some(nothing_there(Missing::Closed)), 0));
        }
        let Some(found) = self.followed(&follows.page).await? else {
            return Ok((Some(FollowedPage { works_by, ..nothing_there(Missing::Gone) }), 0));
        };
        let to_add = found.to_add(text);
        Ok((Some(FollowedPage { works_by, ..self.followed_page(found) }), to_add))
    }

    fn followed_page(&self, found: FollowedNow) -> FollowedPage {
        let Applied { key, version, approved } = found.applied;
        FollowedPage {
            page: Some(PageAt { id: self.index().id(&key).cloned(), key, version }),
            title: found.title,
            approved,
            missing: None,
            works_by: None,
            inside: Vec::new(),
        }
    }

    /// Fixes the version of what a task follows for whoever claims it now. An approved one is among the pages that apply,
    /// and any other one is only an input. Gives what must not have moved.
    pub(crate) async fn take_follows(
        &self,
        who: &Who,
        task: &mut Task,
    ) -> Result<(Option<FollowedPage>, Vec<Expected>), Error> {
        let Some(follows) = &mut task.follows else { return Ok((None, Vec::new())) };
        let page = follows.page.clone();
        (follows.version, follows.approved) = (None, false);
        if self.index().is_gone(&page) {
            return Err(Error::Invalid(FOLLOWS_NOTHING.into()));
        }
        // From a claim before this one, perhaps by somebody who could read it.
        task.inputs.retain(|input| input.key != page);
        if !self.may_read(who, &page) {
            return Ok((Some(nothing_there(Missing::Closed)), Vec::new()));
        }
        let Some(found) = self.followed(&page).await? else {
            return Err(Error::Invalid(FOLLOWS_NOTHING.into()));
        };
        (follows.version, follows.approved) = (Some(found.applied.version), found.applied.approved);
        if !found.applied.approved {
            task.inputs.push(Input { key: page, version: Some(found.applied.version), newest: false });
        } else if !task.applies.iter().any(|one| one.key == page) {
            task.applies.push(found.applied.clone());
        }
        let unmoved = found.unmoved.clone();
        Ok((Some(self.with_inside(who, self.followed_page(found))), unmoved))
    }

    /// What the task followed when it was last claimed. A person can choose another page since, and whoever works on it
    /// goes on by the first one.
    async fn follows_then(&self, key: &Key, task: &Task) -> Result<Option<Follows>, Error> {
        if task.held_by.is_empty() {
            return Ok(task.follows.clone());
        }
        // Pushes, more time and other words each made a version of the same claim. The first of them says it.
        let versions = self.history(std::slice::from_ref(key)).await?.concat();
        let (mut whose, mut then) = (None, None);
        for task in versions.iter().rev().filter_map(|record| self.task_in(record)) {
            let holder = match &task.state {
                State::Claimed(claim) => Some((claim.by.clone(), claim.instance.clone(), task.tries)),
                _ => None,
            };
            if whose.is_some() && holder != whose {
                break;
            }
            if holder.is_some() {
                (whose, then) = (holder, Some(task.follows));
            }
        }
        Ok(then.unwrap_or_else(|| task.follows.clone()))
    }

    /// The same as the claim said it, for whoever holds the task and asks again.
    pub(crate) async fn follows_of_claim(
        &self,
        who: &Who,
        key: &Key,
        task: &Task,
    ) -> Result<Option<FollowedPage>, Error> {
        let Some(follows) = self.follows_then(key, task).await? else { return Ok(None) };
        let Some(version) = follows.version else { return Ok(Some(nothing_there(Missing::Closed))) };
        if !self.may_read(who, &follows.page) {
            return Ok(Some(nothing_there(Missing::Closed)));
        }
        let versions = self.history(std::slice::from_ref(&follows.page)).await?.concat();
        let then = versions.iter().find(|record| record.version == version);
        let title = then.and_then(|record| Artifact::read(&record.fact)?.ok()).map(|page| page.title);
        let page = PageAt { id: self.index().id(&follows.page).cloned(), key: follows.page.clone(), version };
        Ok(Some(self.with_inside(
            who,
            FollowedPage {
                page: Some(page),
                title: title.unwrap_or_default(),
                approved: follows.approved,
                missing: None,
                works_by: None,
                inside: Vec::new(),
            },
        )))
    }

    /// Says which pages lie in it. Whoever needs one reads it.
    fn with_inside(&self, who: &Who, mut shown: FollowedPage) -> FollowedPage {
        let Some(page) = &shown.page else { return shown };
        let index = self.index();
        let all = index.inside(&page.key).into_iter().filter(|(key, _)| self.sees_place(who, &index, key));
        shown.inside = all.take(MOST_NAMED).map(|(key, title)| PageInside { key, title }).collect();
        shown
    }

    /// The page whose pages inside come with this task: its own, or for a step of a plan that of the job.
    fn page_with_more(&self, task: &Task) -> Option<Key> {
        let Some(planned) = &task.planned else {
            return task.own_page.clone().filter(|_| task.order.is_some());
        };
        let index = self.index();
        let job = index.entry(index.job_of_plan(&planned.plan.key)?)?;
        job.by_hand.as_ref()?.own_page.clone()
    }

    /// Refuses a push in this task that writes the page of its order. For a step of a plan that is the page of the job. To
    /// throw it away is another matter: that waits for a person.
    pub(crate) fn leaves_its_order(&self, task: &Task, push: &Push) -> Result<(), Error> {
        let Some(page) = self.page_with_more(task) else { return Ok(()) };
        let writes = |made: &Made| made.key == page && !is_trashed(&made.artifact);
        match push.artifacts.iter().find(|made| writes(made)) {
            Some(made) => Err(is_the_order(&page, task.scope.as_ref(), &made.artifact)),
            None => Ok(()),
        }
    }

    /// The same for an agent that works on it and does not name the task.
    pub(crate) async fn leaves_what_it_works_by(
        &self,
        who: &Who,
        page: &Key,
        value: &Value,
    ) -> Result<(), Error> {
        // Most pages are no order, and cost nothing here.
        if self.index().opened_as(page).is_none() {
            return Ok(());
        }
        let held: Vec<Key> = self.index().held(&who.name, &who.instance, self.now()).cloned().collect();
        for key in held {
            let (_, task) = self.read_task(&key).await?;
            if self.page_with_more(&task).as_ref() == Some(page) {
                return Err(is_the_order(page, task.scope.as_ref(), value));
            }
        }
        Ok(())
    }

    /// The pages that lie in this one, for whoever may read them. Not the plan of this step, since a step stands in its own
    /// words.
    fn inside_for(&self, who: &Who, task: &Task, own: &Key) -> Vec<(Key, String)> {
        let plan = task.planned.as_ref().map(|planned| &planned.plan.key);
        let index = self.index();
        let all = index.inside(own).into_iter();
        all.filter(|(key, _)| Some(key) != plan && self.sees_place(who, &index, key)).collect()
    }

    /// What lies in its page and did not come with it.
    pub(crate) fn not_here(&self, who: &Who, task: &Task) -> Option<NotHere> {
        let page = self.page_with_more(task)?;
        let mut left = self.inside_for(who, task, &page);
        left.retain(|(key, _)| task.inputs.iter().all(|input| input.key != *key));
        let more = left.len();
        let pages =
            left.into_iter().take(MOST_NOT_HERE).map(|(key, title)| PageInside { key, title }).collect();
        (more > 0).then_some(NotHere { page, more, pages })
    }

    /// Lets the pages that lie in the page of a task come with it as information. Whoever claims it may read each. A step
    /// takes them here too and not at the yes: until then nobody knows who does it, and Ana may read more than they.
    pub(crate) fn takes_pages_inside(&self, who: &Who, task: &mut Task) {
        let Some(own) = self.page_with_more(task) else { return };
        let all = self.inside_for(who, task, &own);
        let index = self.index();
        // One from a claim before this one may be gone since, or closed for this caller.
        task.inputs.retain(|input| {
            input.key == own
                || !input.key.is_within(&own)
                || (!index.is_gone(&input.key) && self.sees_place(who, &index, &input.key))
        });
        let known = |key: &Key| task.inputs.iter().any(|input| input.key == *key);
        let new = all.into_iter().map(|(key, _)| key).filter(|key| !known(key));
        let new: Vec<Key> = new.take(MOST_INSIDE).collect();
        task.inputs.extend(new.into_iter().map(|key| Input { key, version: None, newest: false }));
    }
}

/// Whether this person may move, change and hand over a task: it is for them or for nobody, they asked for it, or they may
/// approve.
pub(crate) fn is_theirs(who: &Who, task: &Task) -> bool {
    task.asked_by == who.name.as_str()
        || task.agent.as_ref().is_none_or(|agent| *agent == who.name)
        || role(who) >= Role::Approve
}

/// Whoever holds the task goes on by the words that it had in this version, and hears that there are others.
fn told_of_new_words(task: &mut Task, version: Version) {
    keep_the_claim(task, version);
    if let State::Claimed(claim) = &mut task.state {
        claim.words = claim.words.or(Some(version));
    }
}

impl<S: Store> Team<S> {
    /// Gives work from a canvas as an ordinary task. The task pins the canvas at the version that was read, a snapshot
    /// file of the selection, and each linked fact that the requester may read at its version. Needs `work`, and a person.
    pub async fn give_canvas(&self, who: &Who, ask: &GiveCanvas) -> Result<GivenCanvas, Error> {
        self.may(who, Role::Work, "giving work from a canvas")?;
        if is_agent(who) {
            return Err(Error::OnlyPeople { agent: who.name.clone(), what: "giving work from a canvas" });
        }
        self.refresh().await?;
        let (key, wanted) = (&ask.canvas.key, ask.canvas.version);
        let versions = self.history(std::slice::from_ref(key)).await?.concat();
        let record = versions
            .iter()
            .find(|record| record.version == wanted)
            .ok_or_else(|| Error::NotFound(key.clone()))?;
        let id = record.id.clone().ok_or_else(|| Error::NotFound(key.clone()))?;
        if !self.reads_page(who, &id) {
            return Err(Error::NotFound(key.clone()));
        }
        let artifact = Artifact::read(&record.fact)
            .ok_or_else(|| Error::NotFound(key.clone()))?
            .map_err(|problem| Error::Invalid(format!("`{key}` cannot be read: {problem}")))?;
        let Artifact { title, body, .. } = artifact;
        let Body::Canvas(canvas) = body else {
            return Err(Error::Invalid(format!("`{key}` is no canvas: only a canvas gives work this way")));
        };

        // The selection: the named elements and frames, their frames that hold them, and what a chosen frame holds.
        let elements = &canvas.elements;
        let by_id: BTreeMap<&str, &CanvasElement> =
            elements.iter().map(|one| (one.id.as_str(), one)).collect();
        for chosen in &ask.elements {
            if !by_id.contains_key(chosen.as_str()) {
                return Err(Error::Invalid(format!(
                    "`{chosen}` is not an element or frame of `{key}`: read the canvas first"
                )));
            }
        }
        let requested: BTreeSet<&str> = ask.elements.iter().map(String::as_str).collect();
        let mut chosen: BTreeSet<String> = BTreeSet::new();
        if ask.elements.is_empty() {
            chosen.extend(elements.iter().map(|one| one.id.clone()));
        } else {
            for element in elements {
                let mut seen = BTreeSet::new();
                let mut at = Some(element.id.as_str());
                while let Some(now) = at {
                    if !seen.insert(now) {
                        break;
                    }
                    if requested.contains(now) {
                        chosen.insert(element.id.clone());
                        break;
                    }
                    at = by_id.get(now).and_then(|one| one.frame.as_deref());
                }
            }
            let held: Vec<String> = chosen.iter().cloned().collect();
            for one in held {
                let mut seen = BTreeSet::new();
                let mut at = by_id.get(one.as_str()).and_then(|element| element.frame.as_deref());
                while let Some(now) = at {
                    if !seen.insert(now) {
                        break;
                    }
                    chosen.insert(now.to_owned());
                    at = by_id.get(now).and_then(|element| element.frame.as_deref());
                }
            }
        }

        // A card whose fact the requester may not read is left out, key and version and all.
        let mut needed: Vec<Key> = Vec::new();
        for element in elements.iter().filter(|one| chosen.contains(&one.id)) {
            if let CanvasKind::Card { key, version: None } = &element.kind
                && self.a_fact_for(who, key).is_ok()
                && !needed.contains(key)
            {
                needed.push(key.clone());
            }
        }
        let newest: BTreeMap<Key, Version> = self
            .store()
            .get_many(&needed, At::Latest)
            .await?
            .into_iter()
            .flatten()
            .map(|record| (record.now().clone(), record.version))
            .collect();

        let mut shown = Vec::new();
        let mut selected = Vec::new();
        let mut facts: BTreeMap<Key, Version> = BTreeMap::new();
        for element in elements {
            if !chosen.contains(&element.id) {
                continue;
            }
            let mut value =
                serde_json::to_value(element).map_err(|problem| Error::Invalid(problem.to_string()))?;
            if let CanvasKind::Card { key, version } = &element.kind {
                let readable = self.a_fact_for(who, key).is_ok();
                let pinned = if readable { version.or_else(|| newest.get(key).copied()) } else { None };
                if let Some(version) = pinned {
                    facts.insert(key.clone(), version);
                } else {
                    value["kind"] = json!({"card": {"readable": false}});
                }
            }
            selected.push(element.id.clone());
            shown.push(value);
        }
        let linked: Vec<Dependency> =
            facts.into_iter().map(|(key, version)| Dependency::new(key, version)).collect();

        let snapshot = json!({
            "canvas": {"key": key, "version": wanted, "title": title},
            "selected": selected,
            "elements": shown,
            "linked": linked.iter().map(|one| json!({"key": one.key, "version": one.version})).collect::<Vec<_>>(),
            "note": "A selection is context, not a wall: an agent key can still read the whole space, and this snapshot is readable by members of the space.",
        });
        let bytes =
            serde_json::to_vec_pretty(&snapshot).map_err(|problem| Error::Invalid(problem.to_string()))?;
        let encoded = BASE64_STANDARD.encode(&bytes);
        let snapshot_key = Key::parse(&format!("{key}/snapshots/{}", ask.task.name)).map_err(|problem| {
            Error::Invalid(format!("the snapshot cannot be named after `{}`: {problem}", ask.task.name))
        })?;
        let file = json!({"file": {"name": "snapshot.json", "media": "application/json", "bytes": {"base64": encoded}}});
        let artifact = json!({"_artifact": {"title": format!("Snapshot of {key} at version {}", wanted.0), "body": file}});
        let pushed = self
            .push(
                who,
                &Push {
                    artifacts: vec![Made { key: snapshot_key.clone(), saw: None, artifact }],
                    ..Push::default()
                },
            )
            .await?;
        let snapshot = match pushed.written.into_iter().find(|one| one.key == snapshot_key) {
            Some(one) => one,
            None => {
                let record = self
                    .store()
                    .get_many(std::slice::from_ref(&snapshot_key), At::Latest)
                    .await?
                    .into_iter()
                    .flatten()
                    .next()
                    .ok_or_else(|| Error::Invalid("the snapshot was not written".into()))?;
                Dependency::new(snapshot_key.clone(), record.version)
            }
        };

        let mut task = ask.task.clone();
        let mut inputs = vec![
            Input { key: key.clone(), version: Some(wanted), newest: false },
            Input { key: snapshot.key.clone(), version: Some(snapshot.version), newest: false },
        ];
        for one in &linked {
            if !inputs.iter().any(|input| input.key == one.key) {
                inputs.push(Input { key: one.key.clone(), version: Some(one.version), newest: false });
            }
        }
        for one in task.inputs.drain(..) {
            if !inputs.iter().any(|input| input.key == one.key) {
                inputs.push(one);
            }
        }
        task.inputs = inputs;
        let made = self.assign(who, &Assign { tasks: vec![task], from: None }).await?;
        let made =
            made.tasks.first().cloned().ok_or_else(|| Error::Invalid("the task was not made".into()))?;
        let task = self.line(&made).await?;
        Ok(GivenCanvas { task, snapshot, facts: linked })
    }
}
