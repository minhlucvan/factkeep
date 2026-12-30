//! What asks a tool by itself.
//!
//! A runner calls this, and it asks as the one who calls: with the name and the rights of that runner, and with no
//! others. Who approved the bundle allowed its triggers, and only the approved version has some.
//!
//! How far each trigger is stands in one fact, which is written in the same commit as its questions. So one event asks
//! once, also with two runners or after a restart. That a key follows from the event says it a second time.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, Dependency, Event, Expected, Key, Mark, Marks, On, Record, Review, State, Store, Task, Trigger,
    Version, Write,
};
use factkeep_core::{
    MOST_DEPTH, MOST_FAILURES, MOST_PER_DAY, Stop, day_of, is_of_a_bundle, newest_day, stop,
};
use serde_json::json;

use crate::Error;
use crate::asking::{Origin, event_reason};
use crate::index::names::Names;
use crate::index::{by_a_person, is_below};
use crate::querying::{Approved, From, fingerprint};
use crate::shapes::{NewTask, TriggerAsk, Triggered, Who};
use crate::team::{ROUNDS, Team, is_ours};

/// How far a trigger is gets written when it asks or stops. Else it is written only after so many commits, because each
/// one is news to every runner.
pub(crate) const BEHIND: u64 = 1_000;
/// So many characters of a failure are told.
pub(crate) const TOLD: usize = 300;
const REVIEWS: &str = "sys/reviews/";

/// Something that a trigger waited for.
struct Happened {
    event: Event,
    origin: Option<Origin>,
}

/// What is written for the triggers of one bundle.
#[derive(Default)]
struct Plan {
    writes: Vec<Write>,
    expected: Vec<Expected>,
    asked: Vec<Key>,
    stopped: Vec<Key>,
    quiet: Option<String>,
    /// Something was handled, so it must be remembered.
    moved: bool,
}

impl<S: Store> Team<S> {
    /// Asks what the triggers of these bundles ask, for all that happened since the last time. Needs `work`.
    ///
    /// Only the newest approved version of a bundle has triggers, and only if its files are those that may run where
    /// this is called from.
    pub async fn trigger(&self, who: &Who, ask: &TriggerAsk) -> Result<Triggered, Error> {
        self.may_work(who, "asking a tool").await?;
        let mut done = Triggered::default();
        for (key, sha256) in &ask.bundles {
            let approved = match self.approved(key, None).await {
                Ok(approved) => approved,
                Err(error @ (Error::Invalid(_) | Error::NotFound(_))) => {
                    done.quiet.insert(key.clone(), error.to_string());
                    continue;
                }
                Err(error) => return Err(error),
            };
            if approved.bundle.triggers.is_empty() {
                continue;
            }
            if fingerprint(&approved.files) != *sha256 {
                let version = approved.at.version.0;
                let why = format!(
                    "version {version} is approved, and may not run on this computer yet: read it with `factkeep \
                     runner allow {key}`"
                );
                done.quiet.insert(key.clone(), why);
                continue;
            }
            let plan = self.fire(who, key).await?;
            done.asked.extend(plan.asked);
            done.stopped.extend(plan.stopped);
            done.quiet.extend(plan.quiet.map(|why| (key.clone(), why)));
        }
        Ok(done)
    }

    /// Plans and writes all of one bundle in one commit.
    async fn fire(&self, who: &Who, bundle: &Key) -> Result<Plan, Error> {
        for _ in 0..ROUNDS {
            let approved = self.approved(bundle, None).await?;
            let mut plan = self.plan(who, &approved).await?;
            if !plan.moved {
                return Ok(plan);
            }
            plan.expected.push(approved.unmoved);
            let (writes, expected) = (std::mem::take(&mut plan.writes), std::mem::take(&mut plan.expected));
            if self.commit(who, writes, expected).await?.is_some() {
                return Ok(plan);
            }
        }
        Err(Error::Busy)
    }

    async fn plan(&self, who: &Who, approved: &Approved) -> Result<Plan, Error> {
        let mut plan = Plan::default();
        let Some(approval) = &approved.approval else { return Ok(plan) };
        let (at, now) = (Marks::key(&approved.at.key), self.now());
        let kept = self.newest([at.clone()].into()).await?.remove(&at);
        let old = kept.as_ref().and_then(|record| Marks::read(&record.fact)).unwrap_or_default();
        let mut marks: BTreeMap<String, Mark> = BTreeMap::new();
        for name in approved.bundle.triggers.keys() {
            let today = day_of(now);
            let known = old.0.get(name);
            let mut mark = match known.filter(|mark| mark.approval == approval.version) {
                Some(mark) => mark.clone(),
                // It counts from the approval. What was before that is no news, and a stop is over.
                None => Mark {
                    upto: approval.commit,
                    time: None,
                    day: today.clone(),
                    asked: known.filter(|mark| mark.day == today).map_or(0, |mark| mark.asked),
                    approval: approval.version,
                    last: Vec::new(),
                    yes: None,
                },
            };
            if mark.day != today {
                (mark.day, mark.asked) = (today, 0);
            }
            marks.insert(name.clone(), mark);
        }

        // A time of day needs no news.
        let looks = |name: &String| approved.bundle.triggers.get(name).is_some_and(|one| one.scope.is_some());
        let since = marks.iter().filter(|(name, _)| looks(name)).map(|(_, mark)| mark.upto).min();
        let since = since.unwrap_or(approval.commit);
        let scopes: Vec<&Key> =
            approved.bundle.triggers.values().filter_map(|trigger| trigger.scope.as_ref()).collect();
        let is_wanted = |record: &Record| {
            let about = decided(&record.key);
            let key = about.as_ref().unwrap_or(&record.key);
            scopes.iter().any(|scope| key.is_within(scope))
        };
        let (news, upto) =
            if scopes.is_empty() { (Vec::new(), since) } else { self.news(since, is_wanted).await? };
        // After the news, so that every task is known that made some of them.
        self.refresh().await?;
        for (name, trigger) in &approved.bundle.triggers {
            let Some(mut mark) = marks.remove(name) else { continue };
            let events = self.events(approved, name, trigger, &mark, &news, approval);
            let before = plan.moved;
            match self.ask_for(who, approved, name, trigger, &mut mark, events, &mut plan).await {
                Ok(()) if trigger.scope.is_some() => {
                    plan.moved |= upto.0.saturating_sub(mark.upto.0) > BEHIND;
                    mark.upto = upto.max(mark.upto);
                }
                Ok(()) => {}
                Err(Error::Invalid(why)) => {
                    // Nothing of it is written, so it is tried again.
                    plan.moved = before;
                    plan.quiet = Some(format!("the trigger `{name}` cannot ask: {why}"));
                    if let Some(old) = old.0.get(name) {
                        marks.insert(name.clone(), old.clone());
                    }
                    continue;
                }
                Err(error) => return Err(error),
            }
            marks.insert(name.clone(), mark);
        }
        if plan.moved {
            plan.expected.push(Expected { key: at.clone(), version: kept.map(|record| record.version) });
            plan.writes.push(Write::new(at, Marks(marks).fact()));
        }
        Ok(plan)
    }

    /// What happened that this trigger waits for, the oldest first.
    fn events(
        &self,
        approved: &Approved,
        name: &str,
        trigger: &Trigger,
        mark: &Mark,
        news: &[Record],
        approval: &Record,
    ) -> Vec<Happened> {
        let bundle = &approved.at.key;
        let trigger_name = || name.to_owned();
        if trigger.on == On::Time {
            let day = trigger
                .at
                .as_deref()
                .and_then(|at| newest_day(at, approval.recorded_at, self.now()))
                .filter(|day| mark.time.as_ref().is_none_or(|last| day > last));
            let event = day.map(|day| Event::Time { trigger: trigger_name(), day });
            return event.map(|event| Happened { event, origin: None }).into_iter().collect();
        }
        let index = self.index();
        let is_in = |key: &Key| {
            trigger.scope.as_ref().is_some_and(|scope| key.is_within(scope))
                && !is_ours(key)
                && !is_of_a_bundle(key)
        };
        let is_own = |task: &Key| index.bundle_of(task) == Some(bundle);
        let one = |record: &Record| {
            if trigger.on == On::Approved {
                let (key, version) = approves(record, &index.names)?;
                let own = index.maker(&key, version).is_some_and(is_own);
                let event = Event::Approved { trigger: trigger_name(), key: key.clone(), version };
                // A person decided it, so no chain goes on by itself.
                return (is_in(&key) && !own).then_some(Happened { event, origin: None });
            }
            let Record { key, version, .. } = record;
            // A newer version comes with the next news.
            if !is_in(key) || index.newest(key).is_some_and(|newest| newest > *version) {
                return None;
            }
            // Half a page is nothing to work on. The next change after it was handed over counts.
            if index.is_still_written(key) {
                return None;
            }
            let makers = index.makers(record);
            if makers.iter().any(|task| is_own(task)) {
                return None;
            }
            let depth = makers.iter().filter_map(|task| index.depth(task)).max();
            let known = index.maker(key, *version).cloned();
            let origin = depth.map(|depth| Origin { key: known, depth, asked: 0, step: None, planned: None });
            let event = Event::Changed { trigger: trigger_name(), key: key.clone(), version: *version };
            Some(Happened { event, origin })
        };
        news.iter().filter(|record| record.commit > mark.upto).filter_map(one).collect()
    }

    /// Asks for each event, until the trigger must stop.
    #[expect(clippy::too_many_arguments, reason = "all of it belongs to one trigger")]
    async fn ask_for(
        &self,
        who: &Who,
        approved: &Approved,
        name: &str,
        trigger: &Trigger,
        mark: &mut Mark,
        events: Vec<Happened>,
        plan: &mut Plan,
    ) -> Result<(), Error> {
        if events.is_empty() {
            return Ok(());
        }
        let (ended, why) = self.ended(mark).await?;
        let mut new = Plan::default();
        for Happened { event, origin } in events {
            new.moved = true;
            if let Event::Time { day, .. } = &event {
                mark.time = Some(day.clone());
            }
            let above = origin.as_ref().map(|origin| origin.depth);
            if let Some(stopped) = stop(&ended, mark.asked, trigger.per_day, above) {
                self.tell(who, approved, name, trigger, mark, stopped, &event, &why, &mut new).await?;
                if stopped == Stop::Depth {
                    continue;
                }
                // The same holds for all that came after it.
                break;
            }
            let from = From::Event(origin.map(Box::new));
            let making = self
                .question(who, approved, &trigger.ask, trigger.question.trim(), Some(&event), from)
                .await?;
            let Some(asked) = making.keys.last().filter(|key| !making.known.contains(key)) else { continue };
            mark.asked += 1;
            mark.last.push(asked.clone());
            new.asked.push(asked.clone());
            new.writes.extend(making.writes);
            new.expected.extend(making.expected);
        }
        plan.writes.append(&mut new.writes);
        plan.expected.append(&mut new.expected);
        plan.asked.append(&mut new.asked);
        plan.stopped.append(&mut new.stopped);
        plan.moved |= new.moved;
        Ok(())
    }

    /// Whether each of the last questions that are over went well, the oldest first, and why the last one did not.
    /// Those that count no more leave the mark.
    pub(crate) async fn ended(&self, mark: &mut Mark) -> Result<(Vec<bool>, String), Error> {
        let known = self.newest(mark.last.iter().cloned().collect()).await?;
        let tasks: BTreeMap<&Key, Task> =
            known.iter().filter_map(|(key, record)| Some((key, Task::read(&record.fact)?))).collect();
        let place = |key: &Key| {
            let place = tasks.get(key)?.question.as_ref()?.answer(key);
            Some(self.index().place_now(&place))
        };
        let places: Vec<Key> = mark.last.iter().filter_map(place).collect();
        let refused = self.refused(&places).await?;
        let (mut ended, mut why) = (Vec::new(), String::new());
        for key in &mark.last {
            let good = match tasks.get(key).map(|task| &task.state) {
                Some(State::Done) if place(key).is_some_and(|place| refused.contains(&place)) => {
                    "a person refused the answer".clone_into(&mut why);
                    false
                }
                Some(State::Done) => true,
                Some(State::Dropped(words)) => {
                    why.clone_from(words);
                    false
                }
                Some(State::Open | State::Claimed(_) | State::Waiting(_)) => continue,
                // Nobody can say how it went.
                None => continue,
            };
            ended.push((key.clone(), good));
        }
        let mut old = ended.len().saturating_sub(MOST_FAILURES);
        mark.last.retain(|key| {
            let is_old = old > 0 && ended.iter().any(|(over, _)| over == key);
            old -= usize::from(is_old);
            !is_old
        });
        Ok((ended.into_iter().map(|(_, good)| good).collect(), why))
    }

    /// Those of these answers that a person refused, as the newest decision says.
    pub(crate) async fn refused(&self, places: &[Key]) -> Result<BTreeSet<Key>, Error> {
        let decisions = self.newest(places.iter().map(Review::decision_key).collect()).await?;
        let refuses = |said: &Record| {
            let review = Review::read(&said.fact).and_then(Result::ok);
            by_a_person(said) && review.is_some_and(|review| review.act == Act::Refuse)
        };
        let all = decisions.into_values().filter(refuses);
        Ok(all.filter_map(|said| decided(&said.key)).collect())
    }

    /// Leaves one task that only a person can end, and that says why a trigger stopped. For each stop there is one.
    #[expect(clippy::too_many_arguments, reason = "all of it is said to the person")]
    async fn tell(
        &self,
        who: &Who,
        approved: &Approved,
        name: &str,
        trigger: &Trigger,
        mark: &Mark,
        stopped: Stop,
        event: &Event,
        why: &str,
        plan: &mut Plan,
    ) -> Result<(), Error> {
        let Dependency { key, version, .. } = &approved.at;
        let about = match event {
            Event::Changed { key, version, .. } | Event::Approved { key, version, .. } => {
                format!("`{key}@{}`", version.0)
            }
            Event::Time { day, .. } => day.clone(),
            Event::Query { name } => name.clone(),
        };
        let (kind, of, words) = match stopped {
            Stop::Failures => {
                let why: String = why.chars().filter(|c| !c.is_control()).take(TOLD).collect();
                let words = format!(
                    "its last {MOST_FAILURES} questions failed, or people refused the answers. The last time: {why}. It \
                     asks nothing more until a person approves the bundle again: correct what is wrong, and {}",
                    self.how_to_approve(key, *version)
                );
                ("failures", mark.approval.0.to_string(), words)
            }
            Stop::Day => {
                let most = trigger.per_day.unwrap_or(MOST_PER_DAY);
                let words = format!(
                    "it asked {} times on {}, and `per_day` is {most}. It asks nothing more on that day, and goes on \
                     with what happens on the next. The first that it did not ask about is {about}",
                    mark.asked, mark.day
                );
                ("day", mark.day.clone(), words)
            }
            Stop::Depth => {
                let words = format!(
                    "tasks asked for each other {MOST_DEPTH} deep before {about}, so it did not ask about that. See \
                     whether bundles start each other, and refuse one or change its `scope`"
                );
                ("depth", mark.day.clone(), words)
            }
        };
        let person = approved.approval.as_ref().and_then(|approval| approval.by.person.as_deref());
        let new = NewTask {
            name: name.to_owned(),
            title: format!("The trigger {name} stopped"),
            goal: format!(
                "Read why the trigger `{name}` of `{key}` stopped. This task only tells it: drop it when you have read it."
            ),
            // Then no agent gets it as work, whatever a person does with it.
            agent: person.and_then(|name| Key::parse(name).ok()).filter(|name| is_below(name, "people")),
            after: Vec::new(),
            inputs: Vec::new(),
            scope: None,
            locks: Vec::new(),
            needs_tip: false,
            needs_yes: false,
            gives: Vec::new(),
            page: None,
            until: None,
            reason: Some(note(key, name, kind, &of)),
        };
        let mut making = self.make_from(who, &[new], None, None).await?;
        if making.writes.is_empty() || plan.stopped.contains(&making.keys[0]) {
            return Ok(());
        }
        for write in &mut making.writes {
            if let Some(mut task) = Task::read(&write.fact) {
                task.state = State::Waiting(format!("the trigger `{name}` of `{key}` stopped: {words}."));
                write.fact = task.fact();
            }
        }
        plan.stopped.append(&mut making.keys);
        plan.writes.append(&mut making.writes);
        plan.expected.append(&mut making.expected);
        Ok(())
    }
}

/// The reason of the task that tells of a stop. There is one for each bundle, trigger, kind, and day or approval.
pub(crate) fn note(bundle: &Key, trigger: &str, kind: &str, of: &str) -> String {
    event_reason(&json!([bundle, trigger, kind, of]))
}

/// The fact that a decision is about, given the key of the decision.
pub(crate) fn decided(key: &Key) -> Option<Key> {
    Key::parse(key.as_str().strip_prefix(REVIEWS)?.strip_suffix("/decision")?).ok()
}

/// What a person approves with this decision.
pub(crate) fn approves(record: &Record, names: &Names) -> Option<(Key, Version)> {
    let of = decided(&record.key)?;
    let said = Review::read(&record.fact)?.ok()?;
    let version = names.about(&of, &record.fact.rests_on)?.version;
    (by_a_person(record) && said.act == Act::Approve).then_some((of, version))
}
