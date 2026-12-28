//! What happened in work that follows a page, and which pages can be followed.
//!
//! What happened is read from the versions of the run, of its tasks and of the decisions. Nothing of it is written a second
//! time, so nobody can write it.

use factkeep_contract::{Author, CommitId, Dependency, Key, Record, Review, Run, State, Steps, Store, Task};
use factkeep_core::{Approval, approval};

use crate::Error;
use crate::index::{Touched, by_a_person};
use crate::shapes::{Followable, Happened, News, ResultOfWork, Role, RunEvent, RunStory, SeenBy, Who};
use crate::team::{Team, is_ours};

impl<S: Store> Team<S> {
    /// Adds what the index does not know to the story of work that follows a page: the sentences, and what happened. A page
    /// has at most 20 steps, so that is no more than 22 histories, and one look at the decisions for each result.
    pub(crate) async fn as_it_went(&self, mut story: RunStory) -> Result<RunStory, Error> {
        if story.line.work.is_none() {
            return Ok(story);
        }
        let mut keys = vec![story.line.run.clone(), story.line.playbook.key.clone()];
        keys.extend(story.steps.iter().map(|step| step.task.clone()));
        let histories = self.history(&keys).await?;
        let [runs, steps, tasks @ ..] = histories.as_slice() else { return Ok(story) };

        let began = steps.iter().find(|record| record.version == story.line.playbook.version);
        let says = began.and_then(|record| Steps::read(&record.fact)).map(|steps| steps.steps);
        for (line, step) in story.steps.iter_mut().zip(says.unwrap_or_default()) {
            line.says = Some(step.says);
        }

        let mut told = self.all_told(runs, story.steps.iter().map(|step| step.name.as_str()).zip(tasks));
        self.what_was_signed(&story, &mut told).await?;
        story.happened = told.into_iter().map(|(_, one)| one).collect();
        Ok(story)
    }

    /// What the versions of a run and of the task of each step say, in order.
    fn all_told<'a>(
        &self,
        run: &[Record],
        steps: impl Iterator<Item = (&'a str, &'a Vec<Record>)>,
    ) -> Vec<(CommitId, Happened)> {
        let mut told = of_the_run(run);
        let back = told.iter().filter(|(_, one)| one.what == RunEvent::SentBack);
        let back: Vec<CommitId> = back.map(|(commit, _)| *commit).collect();
        for (name, records) in steps {
            let tasks = records.iter().filter_map(|record| Some((record, self.task_in(record)?)));
            told.extend(of_a_step(name, &tasks.collect::<Vec<_>>(), &back));
        }
        // The steps are in their order, so what one commit did stays in it.
        told.sort_by_key(|(commit, _)| *commit);
        told
    }

    /// The newest thing that others did in each work since this person looked. Nothing of work whose page, or the page that
    /// it follows, they may not read, and not that somebody only began a step.
    ///
    /// It needs the histories of each such work, so it reads those of the `most` that changed last.
    pub(crate) async fn news_of_work(
        &self,
        who: &Who,
        seen: &SeenBy,
        most: usize,
    ) -> Result<Vec<News>, Error> {
        let mut works = self.index().touched(seen);
        works.retain(|work| self.reads_page(who, &work.id) && self.reads_page(who, &work.follows));
        works.truncate(most);
        let keys = works.iter().flat_map(|work| {
            std::iter::once(&work.run).chain(work.steps.iter().map(|(_, task, _)| task)).cloned()
        });
        let histories = self.history(&keys.collect::<Vec<_>>()).await?;
        let mut left = histories.as_slice();
        let mut news = Vec::new();
        for Touched { run, page, title, steps, seen, .. } in works {
            let Some((own, rest)) = left.split_at_checked(steps.len() + 1) else { break };
            left = rest;
            let names = steps.iter().map(|(name, ..)| name.as_str());
            let told = self.all_told(&own[0], names.zip(&own[1..])).into_iter();
            let mut newest = told.filter(|(commit, one)| {
                *commit > seen && one.what != RunEvent::Taken && one.by != who.name.as_str()
            });
            let Some((_, happened)) = newest.next_back() else { continue };
            let its = steps.into_iter().find(|(name, ..)| Some(name) == happened.step.as_ref());
            news.push(News::Work { run, page, title, doing: its.map(|(.., doing)| doing), happened });
        }
        Ok(news)
    }

    /// The results of work that nobody has put anywhere, that of the newest work first. Nothing of work whose page, or the
    /// page that it follows, they may not read. Needs `read`.
    pub async fn results_of_work(&self, who: &Who) -> Result<Vec<ResultOfWork>, Error> {
        self.may(who, Role::Read, "looking for results of work")?;
        self.refresh().await?;
        let mut all = self.index().results_of_work();
        all.retain(|(one, follows)| {
            one.work.page.id.as_ref().is_some_and(|id| self.reads_page(who, id))
                && self.reads_page(who, follows)
        });
        Ok(all.into_iter().map(|(one, _)| one).collect())
    }

    /// A signature is one commit with the yes to each result. So the decisions of that commit say what was signed.
    async fn what_was_signed(
        &self,
        story: &RunStory,
        told: &mut [(CommitId, Happened)],
    ) -> Result<(), Error> {
        if told.iter().all(|(_, one)| one.what != RunEvent::Signed) {
            return Ok(());
        }
        let results: Vec<&Key> =
            story.steps.iter().flat_map(|step| &step.gave).map(|gave| &gave.key).collect();
        let decisions: Vec<Key> = results.iter().map(|key| Review::decision_key(key)).collect();
        let decisions = self.history(&decisions).await?;
        for (commit, one) in told.iter_mut().filter(|(_, one)| one.what == RunEvent::Signed) {
            for (key, records) in results.iter().zip(&decisions) {
                let yes = records.iter().find(|record| record.commit == *commit);
                let about = yes.and_then(|record| record.fact.rests_on.first());
                let signed = about.map(|about| Dependency::new((*key).clone(), about.version));
                one.gave.extend(signed.filter(|signed| !one.gave.contains(signed)));
            }
        }
        Ok(())
    }

    /// The pages whose steps a person approved, or those below a place, by their addresses. Needs `read`.
    pub async fn followable(&self, who: &Who, below: Option<&Key>) -> Result<Vec<Followable>, Error> {
        self.may(who, Role::Read, "looking at what can be followed")?;
        self.refresh().await?;
        let mut pages = self.index().with_steps();
        pages.retain(|_, (at, _)| !is_ours(&at.key) && below.is_none_or(|below| at.key.is_within(below)));
        let keys: Vec<Key> = pages.keys().flat_map(|key| [key.clone(), Review::decision_key(key)]).collect();
        let histories = self.history(&keys).await?;
        let mut all = Vec::new();
        for ((key, (page, title)), both) in pages.into_iter().zip(histories.chunks(2)) {
            let [records, decisions] = both else { continue };
            let Approval::Version(version) = approval(records, decisions, by_a_person) else { continue };
            let approved = records.iter().find(|record| record.version == version);
            let Some(steps) = approved.and_then(|record| Steps::read(&record.fact)) else { continue };
            let going = self.index().standing(&key, self.now()).len();
            all.push(Followable { page, title, steps: steps.steps.len(), going });
        }
        all.sort_by(|one, other| one.page.key.cmp(&other.page.key));
        Ok(all)
    }
}

fn name(by: &Author) -> String {
    by.agent.clone().or_else(|| by.person.clone()).unwrap_or_default()
}

fn event(record: &Record, what: RunEvent) -> (CommitId, Happened) {
    let (at, by) = (record.recorded_at, name(&record.by));
    let (step, to, why, gave) = (None, None, String::new(), Vec::new());
    (record.commit, Happened { what, at, by, step, to, why, gave })
}

/// What the versions of the run itself say: its start, each return, what was skipped, and the stop.
fn of_the_run(records: &[Record]) -> Vec<(CommitId, Happened)> {
    let mut told = Vec::new();
    let mut before: Option<Run> = None;
    for record in records {
        let Some(run) = Run::read(&record.fact) else { continue };
        let mut add = |what, step: Option<&String>, to: Option<&String>, why: &str, gave: &[Dependency]| {
            let (commit, one) = event(record, what);
            let (step, to, why, gave) = (step.cloned(), to.cloned(), why.to_owned(), gave.to_vec());
            told.push((commit, Happened { step, to, why, gave, ..one }));
        };
        let Some(old) = &before else {
            add(RunEvent::Started, None, None, &run.why, &[]);
            before = Some(run);
            continue;
        };
        for back in run.sent_back.iter().skip(old.sent_back.len()) {
            add(RunEvent::SentBack, Some(&back.from), Some(&back.to), &back.said.why, &back.gave);
        }
        for (step, said) in run.skipped.iter().filter(|(step, _)| !old.skipped.contains_key(*step)) {
            add(RunEvent::Skipped, Some(step), None, &said.why, &[]);
        }
        if let Some(said) = run.stopped.as_ref().filter(|_| old.stopped.is_none()) {
            add(RunEvent::Stopped, None, None, &said.why, &[]);
        }
        before = Some(run);
    }
    told
}

/// What the versions of one task say. `back` has the commits in which the work was sent back: the run tells of those.
fn of_a_step(name: &str, tasks: &[(&Record, Task)], back: &[CommitId]) -> Vec<(CommitId, Happened)> {
    let mut told = Vec::new();
    for two in tasks.windows(2) {
        let [(_, before), (record, task)] = two else { continue };
        let note = if task.note == before.note { "" } else { task.note.as_str() };
        let is_yes = task.step.as_ref().is_some_and(|step| step.is_yes);
        let is_a_person = record.by.agent.is_none();
        let begins_again = task.state == State::Open && task.tries == 0 && before.tries > 0;
        let mut add = |what, to: Option<String>, gave: &[Dependency]| {
            let (commit, one) = event(record, what);
            let (step, why, gave) = (Some(name.to_owned()), note.to_owned(), gave.to_vec());
            told.push((commit, Happened { step, to, why, gave, ..one }));
        };
        let is_done = before.state == State::Done;
        match &task.state {
            State::Claimed(now) => match &before.state {
                State::Claimed(old) if (&old.by, &old.instance) == (&now.by, &now.instance) => {}
                _ => add(RunEvent::Taken, None, &[]),
            },
            State::Done if !is_done && is_yes => add(RunEvent::Signed, None, &[]),
            State::Done if !is_done => add(RunEvent::Done, None, &task.outputs),
            _ if back.contains(&record.commit) => {}
            State::Open if is_done => add(RunEvent::Refused, None, &[]),
            _ if task.agent != before.agent || (is_a_person && begins_again) => {
                add(RunEvent::Given, task.agent.as_ref().map(ToString::to_string), &[]);
            }
            _ => {}
        }
    }
    told
}
