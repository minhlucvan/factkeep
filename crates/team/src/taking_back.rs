//! What a person sees before they say yes, and how they take a yes or a no back.

use std::collections::BTreeMap;

use factkeep_app::Search;
use factkeep_contract::{
    Act, Artifact, At, CommitId, Dependency, Drafted, Event, Evidence, Expected, FactId, Key, Meant, Record,
    Review, Ruling, Run, State, Status, Store, StoreError, Tally, Task, Version, Write, place_of_views,
};
use factkeep_core::{Approval, OnlyPeople, PageChange, about, approval, artifacts, page_changes};

use crate::Error;
use crate::index::{by_a_person, is_below};
use crate::placing::is_draft;
use crate::shapes::{
    Alike, AllAlike, Change, HeldUp, NeedsYes, PageAt, Role, SeenBy, TakeBack, TookBack, Waiting, WaitingAsk,
    Wants, Who,
};
use crate::steps::refused;
use crate::team::{ROUNDS, SHOWN, Team};

/// So many properties does a small change have at most.
const SMALL: usize = 3;

/// What a decision was, as far as it can be taken back.
struct Said<'a> {
    act: Act,
    /// The version that it is about.
    about: Dependency,
    /// The decision itself.
    record: &'a Record,
}

/// What taking a decision back writes beside that.
#[derive(Default)]
struct Undone {
    writes: Vec<Write>,
    expected: Vec<Expected>,
    trashed: Option<Dependency>,
    closed_tasks: Vec<Key>,
}

impl<S: Store> Team<S> {
    /// Where a yes puts this draft, if it waits for one and goes to a place that this person may see.
    pub async fn goes_to(&self, who: &Who, draft: &Key) -> Result<Option<Key>, Error> {
        if !is_draft(draft) {
            return Ok(None);
        }
        self.refresh().await?;
        let index = self.index();
        let place = index.need(draft).and_then(|one| one.place);
        Ok(place.filter(|place| self.sees_place(who, &index, draft) && self.sees_place(who, &index, place)))
    }

    /// What a yes to something that waits would change, why it was made, and what rests on it. Needs `approve`.
    pub async fn waiting(&self, who: &Who, ask: &WaitingAsk) -> Result<Waiting, Error> {
        self.may(who, Role::Approve, OnlyPeople::Decide.words())?;
        self.refresh().await?;
        self.look_up_decisions().await?;
        let missing = || Error::NotFound(ask.key.clone());
        let one = {
            let index = self.index();
            // As if it was not there, so that nobody learns of a closed page.
            if !self.sees_place(who, &index, &ask.key) {
                return Err(missing());
            }
            let stopped = index.stopped().into_iter().find(|one| one.what.key == ask.key);
            let one = stopped.or_else(|| index.need(&ask.key));
            // Nor of a draft that goes to a closed place.
            let place = one.as_ref().and_then(|one| one.place.as_ref());
            if place.is_some_and(|place| !self.sees_place(who, &index, place)) {
                return Err(missing());
            }
            one
        };
        let both = [ask.key.clone(), Review::decision_key(&ask.key)];
        let histories = self.history(&both).await?;
        let [versions, decisions] = histories.as_slice() else { return Err(missing()) };
        if versions.is_empty() {
            return Err(missing());
        }
        let Some(one) = one else {
            if let Some(kind) = self.checks_that_ask().await?.remove(&ask.key).and(place_of_views(&ask.key)) {
                return Err(Error::Invalid(format!(
                    "checks of a kind wait here, and a person says yes to each on the page of the kind: open `{kind}`"
                )));
            }
            return Err(Error::Invalid(format!(
                "nothing about `{}` waits for a yes: look at Today again",
                ask.key
            )));
        };
        let all = self.all_facts().await?;
        self.with_changes(who, one, versions, decisions, &all).await
    }

    /// Small changes that wait for this person and that they can look at together: the same properties of approved pages, by
    /// one agent, on which nothing rests. Needs `approve`.
    pub async fn alike(&self, who: &Who, seen: &SeenBy) -> Result<AllAlike, Error> {
        self.may(who, Role::Approve, OnlyPeople::Decide.words())?;
        let waits = self.today(who, seen).await?.yes;
        let is_one = |one: &NeedsYes| {
            let by_an_agent = one.by.as_deref().and_then(|by| Key::parse(by).ok());
            one.kind == Wants::Page
                && one.why.is_none()
                && !one.trashed
                && by_an_agent.is_some_and(|by| is_below(&by, "agents"))
        };
        let waits: Vec<NeedsYes> = waits.into_iter().filter(is_one).collect();
        if waits.len() < 2 {
            return Ok(AllAlike::default());
        }
        let keys = waits.iter().flat_map(|one| [one.what.key.clone(), Review::decision_key(&one.what.key)]);
        let histories = self.history(&keys.collect::<Vec<_>>()).await?;
        let all = self.all_facts().await?;
        let mut groups: BTreeMap<(String, Vec<String>), Vec<Waiting>> = BTreeMap::new();
        for (one, both) in waits.into_iter().zip(histories.as_chunks::<2>().0) {
            let [versions, decisions] = both;
            // Changed since Today was read.
            if versions.last().is_none_or(|newest| newest.version != one.what.version) {
                continue;
            }
            let by = one.by.clone().unwrap_or_default();
            let one = self.with_changes(who, one, versions, decisions, &all).await?;
            let is_small = one.before.is_some() && one.changes.len() <= SMALL && one.reaches_total == 0;
            let of = |change: &Change| {
                change.property.clone().filter(|_| change.before.is_some() && change.after.is_some())
            };
            let properties: Option<Vec<String>> = one.changes.iter().map(of).collect();
            if let Some(mut properties) = properties.filter(|all| is_small && !all.is_empty()) {
                properties.sort();
                groups.entry((by, properties)).or_default().push(one);
            }
        }
        let groups = groups.into_iter().filter(|(_, of)| of.len() > 1);
        let mut groups: Vec<Alike> =
            groups.map(|((by, properties), of)| Alike { by, properties, of }).collect();
        groups.sort_by_key(|group| std::cmp::Reverse(group.of.len()));
        Ok(AllAlike { groups })
    }

    /// What a yes to this changes, why it was made, what waits for it and what rests on it.
    async fn with_changes(
        &self,
        who: &Who,
        one: NeedsYes,
        versions: &[Record],
        decisions: &[Record],
        all: &[Record],
    ) -> Result<Waiting, Error> {
        let missing = || Error::NotFound(one.what.key.clone());
        let find = |version: Version| versions.iter().find(|record| record.version == version);
        let read = |record: &Record| Artifact::read(&record.fact).and_then(Result::ok);
        let now = find(one.what.version).ok_or_else(missing)?;
        let before = match approval(&artifacts(versions), decisions, by_a_person) {
            Approval::Version(version) if version < one.what.version => find(version),
            _ => None,
        };
        let changes = match before.and_then(read).zip(read(now)) {
            Some((before, now)) => page_changes(&before, &now),
            None => Vec::new(),
        };
        let more = changes.len().saturating_sub(SHOWN);
        let changes = changes.into_iter().take(SHOWN);
        let changes = changes.map(|PageChange { property, before, after }| Change {
            property,
            called: None,
            kind: None,
            unit: None,
            before,
            after,
        });
        let reason = match &one.task {
            Some(task) => self.read_task(task).await?.1.note,
            None => String::new(),
        };
        let mut reaches = self.older_than(who, versions.last().ok_or_else(missing)?, one.what.version, all);
        let reaches_total = reaches.len();
        reaches.truncate(SHOWN);
        let (from, holds_up) = {
            let index = self.index();
            let from = now.fact.rests_on.iter().map(|link| index.names.link(link));
            let from = from.filter(|link| self.sees_place(who, &index, &link.key)).take(SHOWN).collect();
            let next = one.task.iter().flat_map(|task| index.next_of(task));
            let held = |task: Key| {
                let entry = index.entry(&task)?;
                let is_open = !matches!(entry.state(), State::Done | State::Dropped(_));
                (is_open && self.sees(who, &index, entry)).then(|| HeldUp {
                    title: entry.title.clone(),
                    agent: entry.agent.clone(),
                    task,
                })
            };
            (from, next.filter_map(held).take(SHOWN).collect())
        };
        Ok(Waiting {
            before: before.map(|record| record.version),
            changes: changes.collect(),
            more,
            reason,
            from,
            holds_up,
            reaches,
            reaches_total,
            shown: None,
            one,
        })
    }

    async fn all_facts(&self) -> Result<Vec<Record>, Error> {
        let found = self.facts().find(&Search::default(), usize::MAX).await?;
        Ok(found.facts.into_iter().map(|seen| seen.record).collect())
    }

    /// The pages that this person may read and that rest on a version of this one before `version`.
    fn older_than(&self, who: &Who, page: &Record, version: Version, all: &[Record]) -> Vec<Dependency> {
        let index = self.index();
        let rests = |record: &&Record| {
            let is_older = |link: &Dependency| link.version < version && page.meant_by(link) == Meant::This;
            let is_another = record.key != page.key;
            is_another && record.fact.rests_on.iter().any(is_older)
        };
        let records = all.iter().filter(rests).filter(|record| self.sees_place(who, &index, &record.key));
        records.map(|record| Dependency::new(record.key.clone(), record.version)).collect()
    }

    /// Takes back the newest decision about something, as if nobody had said it. Needs `approve`, and the person who said
    /// it. If something has followed from it, that is refused with what did.
    pub async fn take_back(&self, who: &Who, ask: &TakeBack) -> Result<TookBack, Error> {
        self.may(who, Role::Approve, OnlyPeople::Decide.words())?;
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let key = match (&ask.id, &ask.key) {
                (Some(id), None) => self.index().page_with(id),
                (None, Some(key)) => Some(key.clone()),
                _ => return Err(Error::Invalid("say what was decided on: give `id` or `key`".into())),
            };
            let named = || ask.id.as_ref().map(FactId::address).or(ask.key.clone());
            let Some(key) = key else { return Err(Error::NotFound(named().ok_or(Error::Busy)?)) };
            if self.index().id(&key).is_some_and(|id| !self.reads_page(who, id)) {
                return Err(Error::NotFound(key));
            }
            let versions = self.store().history(std::slice::from_ref(&key), At::Latest).await?.pop();
            let versions = versions.unwrap_or_default();
            let newest = versions.last().ok_or_else(|| Error::NotFound(key.clone()))?;
            if *newest.now() != key {
                return Err(StoreError::Moved { from: key, to: newest.now().clone() }.into());
            }
            let decision = Review::decision_key(&key);
            let decisions = self.history(std::slice::from_ref(&decision)).await?.pop().unwrap_or_default();
            let said = to_take_back(who, &key, newest, &decisions, ask.decision)?;
            let undone = match said.act {
                Act::Refuse => self.after_a_no(newest, &said).await?,
                _ => self.after_a_yes(who, &versions, &said).await?,
            };
            let earlier = &decisions[..decisions.len() - 1];
            let left = match approval(&artifacts(&versions), earlier, by_a_person) {
                Approval::Version(version) => Some(version),
                Approval::Never | Approval::TakenBack => None,
            };
            let fact = Review::taken_back(who.name.to_string(), &said.about, left);
            let anew = !newest.before.is_empty();
            let mut writes = vec![Write { anew, ..Write::new(decision.clone(), fact) }];
            let mut expected = vec![
                Expected { key: decision, version: Some(ask.decision) },
                Expected { key: key.clone(), version: Some(newest.version) },
            ];
            writes.extend(undone.writes);
            expected.extend(undone.expected);
            if self.commit(who, writes, expected).await?.is_some() {
                let index = self.index();
                let at = |of: Dependency| PageAt {
                    id: index.id(&of.key).cloned(),
                    key: of.key,
                    version: of.version,
                };
                return Ok(TookBack {
                    page: at(said.about),
                    trashed: undone.trashed.map(at),
                    closed_tasks: undone.closed_tasks,
                });
            }
        }
        Err(Error::Busy)
    }

    /// What goes back with a yes. Refuses if somebody has worked with it.
    async fn after_a_yes(&self, who: &Who, versions: &[Record], said: &Said<'_>) -> Result<Undone, Error> {
        let mut undone = Undone::default();
        let mut counts = said.about.clone();
        if is_draft(&said.about.key) {
            if let Some(stands) = self.unplace(who, said, &mut undone).await? {
                counts = stands;
            }
        } else if versions.iter().any(|one| one.version == counts.version && one.commit == said.record.commit)
        {
            return Err(Error::Invalid(self.came_with_its_yes(versions, &counts)));
        }
        let no = self.no(who, &counts, "").await?;
        if let Some(step) = no.begun.first() {
            return Err(followed(
                &said.about,
                &format!("the step `{}` of `{}` goes on with it", step.step, step.run),
            ));
        }
        if let Some(task) = no.begun_tasks.first() {
            return Err(followed(&said.about, &format!("`{task}` goes on with it")));
        }
        for (key, version) in no.expected {
            if !undone.expected.iter().any(|one| one.key == key) {
                undone.expected.push(Expected { key, version });
            }
        }
        if let Some(what) = self.used_since(&counts, said.record.commit).await? {
            return Err(followed(&said.about, &what));
        }
        Ok(undone)
    }

    /// Why a yes that was said in the same commit as its page is not taken back here.
    fn came_with_its_yes(&self, versions: &[Record], about: &Dependency) -> String {
        let record = versions.iter().find(|record| record.version == about.version);
        let sources = record.into_iter().flat_map(|record| &record.fact.evidence);
        let draft = sources.filter_map(|Evidence { source, .. }| Key::parse(source.split('@').next()?).ok());
        match draft.into_iter().find(is_draft) {
            Some(draft) => format!(
                "`{}` came with the yes to its draft: take back the decision about `{draft}`, and the page goes with it",
                about.key
            ),
            None if record.is_some_and(|record| Artifact::is_trashed(&record.fact)) => format!(
                "`{}` went to the trash together with this yes, so that alone is not taken back: take the page out of the \
                 trash",
                about.key
            ),
            None => format!(
                "version {} of `{}` came together with its yes, so that alone is not taken back: say no to it, or \
                 bring the version before it back",
                about.version.0, about.key
            ),
        }
    }

    /// The page that a yes made of a draft goes to the trash, and its task names the draft again. Gives that page.
    async fn unplace(
        &self,
        who: &Who,
        said: &Said<'_>,
        undone: &mut Undone,
    ) -> Result<Option<Dependency>, Error> {
        let missing = || Error::NotFound(said.about.key.clone());
        let of = Drafted::task(&said.about.key).ok_or_else(missing)?;
        let (version, mut task) = self.read_task(&of).await?;
        let draft = task.drafts.iter_mut().find(|one| one.key == said.about.key).ok_or_else(missing)?;
        let Some(stands) = draft.stands.take() else { return Ok(None) };
        if task.step.is_some() {
            return Err(followed(
                &said.about,
                "it was signed with its work, and that is sent back as a whole",
            ));
        }
        let both = [stands.key.clone(), Review::decision_key(&stands.key)];
        let histories = self.store().history(&both, At::Latest).await?;
        let [versions, decisions] = histories.as_slice() else { return Err(missing()) };
        let page = versions.last().ok_or_else(missing)?;
        let decision = decisions.last();
        if page.version != stands.version || *page.now() != stands.key {
            let by = page.by.agent.as_ref().or(page.by.person.as_ref()).map_or("someone", String::as_str);
            return Err(followed(&said.about, &format!("{by} changed or moved `{}` since", page.now())));
        }
        if decision.is_some_and(|decision| decision.commit > said.record.commit) {
            return Err(followed(&said.about, &format!("someone decided about `{}` since", stands.key)));
        }
        let Some(Ok(artifact)) = Artifact::read(&page.fact) else { return Err(missing()) };
        let mut gone = page.fact.clone();
        gone.value = Artifact { trashed: true, asks: None, ..artifact }.to_value();
        gone.status = Status::Proposed;
        undone.writes.push(Write::new(stands.key.clone(), gone));
        undone.expected.push(Expected { key: stands.key.clone(), version: Some(page.version) });
        undone.expected.extend(self.unlocked(std::slice::from_ref(&stands.key), None).await?);
        if let Some(decision) = decision {
            let key = Review::decision_key(&stands.key);
            undone
                .writes
                .push(Write::new(key.clone(), Review::taken_back(who.name.to_string(), &stands, None)));
            undone.expected.push(Expected { key, version: Some(decision.version) });
        }
        for output in task.outputs.iter_mut().filter(|output| **output == stands) {
            output.clone_from(&said.about);
        }
        undone.writes.push(Write::new(of.clone(), task.fact()));
        undone.expected.push(Expected { key: of, version: Some(version) });
        undone.trashed = Some(Dependency::new(stands.key.clone(), Version(page.version.0 + 1)));
        Ok(Some(stands))
    }

    /// Who has worked with this version since that commit, in words. `None` if nobody has.
    async fn used_since(&self, what: &Dependency, since: CommitId) -> Result<Option<String>, Error> {
        // A ruling stands among the reviews.
        let is_later = |record: &Record| {
            record.commit > since
                && (!Review::is_review_key(&record.key) || Ruling::about(&record.key).is_some())
        };
        let (news, _) = self.news(since, is_later).await?;
        let index = self.index();
        let is_it = |link: &Dependency| index.names.link(link) == *what;
        let settled =
            |record: &&Record| Ruling::read(&record.fact).is_some_and(|ruling| ruling.accepting().any(is_it));
        let settled = news.iter().filter(settled).count();
        if settled > 0 {
            let changes = if settled == 1 { "1 change".to_owned() } else { format!("{settled} changes") };
            return Err(Error::Invalid(format!(
                "`{}` has accepted {changes} since your yes, so that yes stays. Nothing changed. Stop the mandate \
                 instead: then it accepts nothing more, and you can take back what it accepted",
                what.key
            )));
        }
        for record in &news {
            let is_another = record.key != what.key;
            // What a mandate left for a person, and what it counted.
            if Ruling::read(&record.fact).is_some() || Tally::read(&record.fact).is_some() {
                continue;
            }
            if let Some(task) = Task::read(&record.fact).filter(|_| is_below(&record.key, Task::SCOPE)) {
                let has_begun = matches!(task.state, State::Claimed(_) | State::Done);
                let mut inputs = task.inputs.iter();
                let took = inputs.any(|input| {
                    input.version.is_some_and(|version| is_it(&Dependency::new(input.key.clone(), version)))
                });
                let event = task.question.as_ref().and_then(|question| question.event.as_ref());
                let asked = matches!(event, Some(Event::Approved { key, version, .. })
                    if is_it(&Dependency::new(key.clone(), *version)));
                if (took && has_begun) || asked {
                    return Ok(Some(format!("`{}` works with it", record.key)));
                }
            } else if Run::read(&record.fact).is_some_and(|run| is_it(&run.playbook))
                || is_another && record.fact.rests_on.iter().any(is_it)
            {
                return Ok(Some(format!("`{}` rests on it since", record.key)));
            }
        }
        Ok(None)
    }

    /// The tasks that a no opened are done again, with what they gave. Refuses if someone went on with one of them, or
    /// made a better version.
    async fn after_a_no(&self, newest: &Record, said: &Said<'_>) -> Result<Undone, Error> {
        let mut undone = Undone::default();
        if newest.version != said.about.version {
            let by = newest.by.agent.as_ref().or(newest.by.person.as_ref()).map_or("someone", String::as_str);
            return Err(followed(&said.about, &format!("{by} wrote version {} since", newest.version.0)));
        }
        let commit = said.record.commit;
        let is_task = |record: &Record| record.commit >= commit && is_below(&record.key, Task::SCOPE);
        let (news, _) = self.news(CommitId(commit.0.saturating_sub(1)), is_task).await?;
        for record in news {
            let Some(mut task) = self.task_in(&record) else { continue };
            if !refused(&task).any(|one| self.index().names.link(one) == said.about) {
                continue;
            }
            let history = self.history(std::slice::from_ref(&record.key)).await?.pop().unwrap_or_default();
            let Some(at) = history.iter().position(|one| one.commit == commit) else { continue };
            let Some(before) = at.checked_sub(1).and_then(|at| self.task_in(&history[at])) else { continue };
            match &task.state {
                State::Open => {}
                State::Claimed(claim) => {
                    return Err(followed(
                        &said.about,
                        &format!("{} has claimed `{}` again", claim.by, record.key),
                    ));
                }
                _ => {
                    return Err(followed(&said.about, &format!("`{}` went on since", record.key)));
                }
            }
            if let Some(step) = &task.step {
                let (version, run) = self.read_run(&step.run).await?;
                if run.stopped.is_some() || run.skipped.contains_key(&step.name) {
                    return Err(followed(&said.about, &format!("`{}` went on without it", step.run)));
                }
                undone.expected.push(Expected { key: step.run.clone(), version: Some(version) });
            }
            // What people changed by hand since, such as the title, stays.
            task.state = before.state;
            task.outputs = before.outputs;
            task.earlier = before.earlier;
            task.step = before.step;
            task.note = before.note;
            task.tries = before.tries;
            undone.expected.push(Expected { key: record.key.clone(), version: Some(record.version) });
            undone.writes.push(Write::new(record.key.clone(), task.fact()));
            undone.closed_tasks.push(record.key);
        }
        Ok(undone)
    }
}

/// The decision with this version, if this person may take it back.
fn to_take_back<'a>(
    who: &Who,
    key: &Key,
    newest: &Record,
    decisions: &'a [Record],
    version: Version,
) -> Result<Said<'a>, Error> {
    let wrong = |why: String| Err(Error::Invalid(why));
    let Some(record) = decisions.iter().find(|record| record.version == version) else {
        return wrong(format!("there is no decision {} about `{key}`: look at its history", version.0));
    };
    let act = Review::read(&record.fact).and_then(Result::ok).map(|said| said.act);
    let Some((act, of)) = act.filter(|act| *act != Act::Comment).zip(about(record, newest)) else {
        return wrong(format!("decision {} about `{key}` cannot be read, so it stays", version.0));
    };
    let last = decisions.last().unwrap_or(record);
    if act == Act::TakeBack || (last.version > version && takes_back(last, record)) {
        return wrong(format!("decision {} about `{key}` was taken back already", version.0));
    }
    if last.version != version {
        let by = last.by.person.as_deref().unwrap_or("someone");
        return wrong(format!(
            "{by} decided about `{key}` once more since: only the newest decision, {}, is taken back",
            last.version.0
        ));
    }
    if !by_a_person(record) || record.by.person.as_deref() != Some(who.name.as_str()) {
        let by = record.by.person.as_deref().unwrap_or("someone else");
        return wrong(format!(
            "{by} said this about `{key}`, so only they take it back: say yes or no yourself instead"
        ));
    }
    Ok(Said { act, about: Dependency::new(key.clone(), of), record })
}

/// Whether the one after a decision took it back.
fn takes_back(last: &Record, record: &Record) -> bool {
    let said = Review::read(&last.fact).and_then(Result::ok);
    said.is_some_and(|said| said.act == Act::TakeBack)
        && last.fact.rests_on.first() == record.fact.rests_on.first()
}

fn followed(about: &Dependency, what: &str) -> Error {
    Error::Invalid(format!(
        "something has followed from what you said about `{}`: {what}. Nothing changed. Say yes or no to its newest \
         version instead",
        about.key
    ))
}
