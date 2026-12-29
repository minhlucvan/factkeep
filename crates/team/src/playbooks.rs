//! Playbooks and their runs: what a playbook is, how one starts, and how a person skips a step or stops it.
//!
//! How far a run is stands nowhere. The index works it out.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::Value;
use factkeep_contract::{
    Dependency, Expected, FileRef, Key, MAX_KEY, Playbook, PlaybookStep, Record, Review, Run, Said, StepOf,
    Store, StoreError, Task, Version, Write,
};
use factkeep_core::{OnlyPeople, playbook_problem};

use crate::Error;
use crate::asking::{LONGEST_TEXT, too_long};
use crate::querying::folder_of;
use crate::reviewing::approved_version;
use crate::shapes::{
    NewTask, PlaybookLine, PlaybookList, PlaybooksAsk, Role, RunIs, RunList, RunStory, RunsAsk, Skip, Start,
    Started, StepCount, StepIs, Stop, Who,
};
use crate::steps::wanted;
use crate::team::{ROUNDS, Team};

/// A playbook that a person approved, and what must not have moved so that it still is.
struct Approved {
    at: Dependency,
    playbook: Playbook,
    /// More about a step, by its name.
    details: BTreeMap<String, String>,
    unmoved: Expected,
}

/// Reads the playbook at this key, and says what is wrong with it. `file` reads one of its files by the SHA-256.
///
/// Gives with it what the files say about the steps, by the name of the step. This is the only place that knows the form
/// of a playbook.
pub fn read_playbook(
    key: &Key,
    value: &Value,
    file: impl Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<(Playbook, BTreeMap<String, String>), String> {
    let named = Playbook::FILE;
    let files = folder_of(value)
        .ok_or_else(|| format!("it is no folder of files: hand in a folder with a `{named}`"))?;
    let text = files.get(named).ok_or_else(|| {
        format!(
            "a folder below `playbooks/` is a playbook, and it has no `{named}`: add one, or use another key"
        )
    })?;
    let read = |name: &str, given: &FileRef| -> Result<String, String> {
        let text = file(&given.sha256).map_err(|problem| format!("`{name}`: {problem}"))?;
        String::from_utf8(text).map_err(|_| format!("`{name}` is no text in UTF-8"))
    };
    let playbook: Playbook =
        factkeep_app::from_toml(&read(named, text)?).map_err(|error| format!("`{named}`: {error}"))?;
    if let Some(problem) = playbook_problem(key, &playbook) {
        return Err(format!("`{named}`: {problem}"));
    }
    let mut details = BTreeMap::new();
    for step in &playbook.steps {
        let Some(name) = &step.details else { continue };
        let given = files.get(name).ok_or_else(|| {
            format!(
                "`{named}`: the step `{}`: `details` names `{name}`, which is not in the folder",
                step.name
            )
        })?;
        let text = read(name, given)?;
        if text.chars().count() > LONGEST_TEXT {
            return Err(format!(
                "`{name}` has more than {LONGEST_TEXT} characters: say it shorter, or put it on a page of the scope"
            ));
        }
        if text.trim().is_empty() {
            return Err(format!(
                "`{name}` is empty: say more about the step `{}`, or leave it out",
                step.name
            ));
        }
        details.insert(step.name.clone(), text);
    }
    Ok((playbook, details))
}

/// What an agent reads of a step: what done looks like, what never happens, and which artifact is what.
fn goal(
    at: &Dependency,
    playbook: &Playbook,
    step: &PlaybookStep,
    works_on: &BTreeMap<String, Key>,
) -> String {
    let mut goal = format!(
        "The step `{}` of the playbook `{}@{}`.\n\nIt is done when: {}\n",
        step.name,
        at.key,
        at.version.0,
        step.done_when.trim()
    );
    if !playbook.never.is_empty() {
        goal += "\nNever:\n";
        playbook.never.iter().for_each(|line| goal += &format!("- {}\n", line.trim()));
    }
    for (what, kinds) in [
        ("It reads:", &step.reads),
        ("It gives a new version of each of these, or says why one stays as it is:", &step.gives),
    ] {
        if !kinds.is_empty() {
            goal += &format!("\n{what}\n");
        }
        for (kind, key) in kinds.iter().filter_map(|kind| Some((kind, works_on.get(kind)?))) {
            let about = playbook.works_on.get(kind).map(|about| about.trim()).unwrap_or_default();
            goal += &format!("- {kind}, `{key}`: {about}\n");
        }
    }
    goal
}

/// The keys of these kinds, each once.
fn keys_of(kinds: &[String], works_on: &BTreeMap<String, Key>) -> Vec<Key> {
    let keys: BTreeSet<&Key> = kinds.iter().filter_map(|kind| works_on.get(kind)).collect();
    keys.into_iter().cloned().collect()
}

/// Refuses a start that names too few artifacts, too many, or one outside the scope.
fn check_kinds(at: &Key, playbook: &Playbook, ask: &Start) -> Result<(), Error> {
    let wrong = |what: String| Err(Error::Invalid(what));
    if let Some((kind, about)) = playbook.works_on.iter().find(|(kind, _)| !ask.works_on.contains_key(*kind))
    {
        return wrong(format!(
            "`{at}` works on `{kind}` ({}), and the start does not say which artifact that is: give its key, such as \
             `{}/{kind}`. It need not exist yet",
            about.trim(),
            ask.scope
        ));
    }
    for (kind, key) in &ask.works_on {
        if !playbook.works_on.contains_key(kind) {
            return wrong(format!(
                "the start names an artifact for `{kind}`, and `{at}` has no such kind: leave it out"
            ));
        }
        if !key.is_within(&ask.scope) || *key == ask.scope || key.as_str().len() > MAX_KEY {
            return wrong(format!(
                "the artifact for `{kind}` is `{key}`, which is not below `{}`: name one in the scope of the run",
                ask.scope
            ));
        }
    }
    Ok(())
}

pub(crate) fn reason(why: &str, what: &str) -> Result<String, Error> {
    let why = why.trim();
    if why.is_empty() {
        return Err(Error::Invalid(format!("{what} needs a reason: say why, because everyone will read it")));
    }
    too_long(why, "the reason")?;
    Ok(why.to_owned())
}

impl<S: Store> Team<S> {
    /// Refuses a folder that lies where playbooks are and is none, before it is written.
    pub(crate) fn is_playbook(&self, key: &Key, value: &Value) -> Result<(), Error> {
        if !Playbook::is_place(key) || folder_of(value).is_none() {
            return Ok(());
        }
        let read = read_playbook(key, value, |sha256| self.small_file(sha256));
        read.map(|_| ()).map_err(|problem| Error::Invalid(format!("`{key}`: {problem}")))
    }

    /// The nearest playbook with this name that a person approved: that of the scope, or of the next one above.
    async fn nearest(&self, scope: &Key, name: &Key) -> Result<Approved, Error> {
        if name.as_str().contains('/') {
            return Err(Error::Invalid(format!(
                "`{name}` is a key: give only the name of the playbook, `{}`. The nearest one is used",
                name.as_str().rsplit('/').next().unwrap_or_default()
            )));
        }
        let places = Playbook::places(scope, name);
        let places: Vec<Key> = places.into_iter().filter(|place| place.as_str().len() <= MAX_KEY).collect();
        let both: Vec<Key> =
            places.iter().flat_map(|place| [place.clone(), Review::decision_key(place)]).collect();
        let histories = self.history(&both).await?;
        let mut proposed = None;
        for (place, both) in places.iter().zip(histories.chunks(2)) {
            let [versions, decisions] = both else { continue };
            let Some(version) = approved_version(versions, decisions) else {
                proposed = proposed.or_else(|| versions.last().map(|record| (place, record.version)));
                continue;
            };
            let Some(record) = versions.iter().find(|record| record.version == version) else { continue };
            let (playbook, details) =
                read_playbook(place, &record.fact.value, |sha256| self.small_file(sha256)).map_err(
                    |problem| Error::Invalid(format!("`{place}` version {}: {problem}", version.0)),
                )?;
            let last = decisions.last().map(|record| record.version);
            return Ok(Approved {
                at: Dependency::new(place.clone(), version),
                playbook,
                details,
                unmoved: Expected { key: Review::decision_key(place), version: last },
            });
        }
        if let Some((key, version)) = proposed {
            return Err(Error::Invalid(format!(
                "no version of `{key}` is approved, so nothing starts: read it with `factkeep artifact get {key}@{}`, \
                 and ask a person to {}",
                version.0,
                self.how_to_approve(key, version)
            )));
        }
        self.refresh().await?;
        let all = self.index().all_playbooks(None);
        let same = all.iter().filter(|key| key.as_str().rsplit('/').next() == Some(name.as_str()));
        let elsewhere: Vec<String> =
            same.filter_map(Playbook::scope).map(|scope| format!("`{scope}`")).collect();
        Err(Error::Invalid(if elsewhere.is_empty() {
            format!("there is no playbook `{name}`: look at the list with `factkeep playbook list`")
        } else {
            format!(
                "the playbook `{name}` applies in {}, and not in `{scope}`: start it there, or let a person approve one \
                 at `{scope}/{}/{name}`",
                elsewhere.join(", "),
                Playbook::FOLDER
            )
        }))
    }

    /// Starts a playbook: makes the run and the task of every step in one commit, from the newest approved version.
    /// Needs `work`.
    pub async fn start(&self, who: &Who, ask: &Start) -> Result<Started, Error> {
        self.may_work(who, "starting a playbook").await?;
        too_long(&ask.why, "the reason")?;
        for _ in 0..ROUNDS {
            let Approved { at, playbook, details, unmoved } = self.nearest(&ask.scope, &ask.playbook).await?;
            check_kinds(&at.key, &playbook, ask)?;
            self.refresh().await?;
            let mut here = ask.clone();
            here.works_on.values_mut().for_each(|key| *key = self.index().place_now(key));
            let ask = &here;
            // As with a question to a tool, whoever works on a task need not name the claim.
            let parent = self.works_on(who).await?;
            let new: Vec<NewTask> = playbook.steps.iter().map(|step| new_task(step, ask)).collect();
            self.can_do_tasks(new.iter().filter_map(|task| task.agent.as_ref())).await?;
            let parent = parent.as_ref().map(|(key, _, task)| (key, task));
            let making = self.make_as(who, &new, parent).await?;
            let Some(run_key) = making.keys.first().and_then(run_of) else { continue };
            let tasks: BTreeMap<String, Key> =
                playbook.steps.iter().map(|step| step.name.clone()).zip(making.keys).collect();
            let run = Run {
                playbook: at.clone(),
                scope: ask.scope.clone(),
                works_on: ask.works_on.clone(),
                started_by: who.name.to_string(),
                started_at: self.now(),
                why: ask.why.trim().to_owned(),
                tasks: tasks.clone(),
                skipped: BTreeMap::new(),
                stopped: None,
                page: None,
                list: None,
                sent_back: Vec::new(),
            };
            let mut writes = vec![Write::new(run_key.clone(), run.fact())];
            for (write, step) in making.writes.into_iter().zip(&playbook.steps) {
                let Some(mut task) = Task::read(&write.fact) else { continue };
                let of = StepOf {
                    run: run_key.clone(),
                    name: step.name.clone(),
                    part: false,
                    reads: keys_of(&step.reads, &ask.works_on),
                    gives: keys_of(&step.gives, &ask.works_on),
                    needs_yes: step.needs_yes,
                    not_by: step.not_by.clone(),
                    stays: Vec::new(),
                    earlier: Vec::new(),
                    is_yes: false,
                    to: None,
                };
                task.goal = goal(&at, &playbook, step, &ask.works_on);
                if let Some(more) = details.get(&step.name) {
                    task.goal += &format!("\n{}\n", more.trim());
                }
                task.inputs = wanted(&of);
                task.step = Some(of);
                writes.push(Write::new(write.key, task.fact()));
            }
            let mut expected = making.expected;
            expected.extend([unmoved, Expected { key: run_key.clone(), version: None }]);
            if self.commit(who, writes, expected).await?.is_some() {
                return Ok(Started { run: run_key, playbook: at, tasks });
            }
        }
        Err(Error::Busy)
    }

    /// Skips a step, which then counts as passed and gives nothing. Needs `approve`, and an agent never has it.
    pub async fn skip(&self, who: &Who, ask: &Skip) -> Result<RunStory, Error> {
        self.may(who, Role::Approve, OnlyPeople::SkipStep.words())?;
        let why = reason(&ask.why, "skipping a step")?;
        for _ in 0..ROUNDS {
            let (version, mut run) = self.read_run(&ask.run).await?;
            let story = self.story(&ask.run).await?;
            let refused = |what: String| Err(Error::Invalid(what));
            let Some(step) = story.steps.iter().find(|step| step.name == ask.step) else {
                let names: Vec<_> = story.steps.iter().map(|step| format!("`{}`", step.name)).collect();
                return refused(format!("this run has no step `{}`: it has {}", ask.step, names.join(", ")));
            };
            if story.line.stage == RunIs::Stopped {
                return refused("this run was stopped, so there is nothing to skip: start a new one".into());
            }
            match step.stage {
                StepIs::Passed => return refused(format!("the step `{}` has passed already", step.name)),
                StepIs::Skipped => return refused(format!("the step `{}` was skipped already", step.name)),
                _ => {}
            }
            let said = Said { by: who.name.to_string(), at: self.now(), why: why.clone() };
            run.skipped.insert(ask.step.clone(), said);
            let steps = Some(std::slice::from_ref(&ask.step));
            let why = format!("{} skipped this step: {why}", who.name);
            if self.write_run(who, &ask.run, version, &run, steps, &why).await? {
                return self.story(&ask.run).await;
            }
        }
        Err(Error::Busy)
    }

    /// Stops a run: nobody gets a task of it any more, and what was contributed stays. Needs `work`, and no agent
    /// can do it.
    pub async fn stop(&self, who: &Who, ask: &Stop) -> Result<RunStory, Error> {
        self.may_as_a_person(who, OnlyPeople::StopRun)?;
        let why = reason(&ask.why, "stopping a run")?;
        for _ in 0..ROUNDS {
            let (version, mut run) = self.read_run(&ask.run).await?;
            match self.story(&ask.run).await?.line.stage {
                RunIs::Going => {}
                RunIs::Stopped => return Err(Error::Invalid("this run was stopped already".into())),
                RunIs::Kept | RunIs::Skipped => {
                    return Err(Error::Invalid("this run has ended, so there is nothing to stop".into()));
                }
            }
            run.stopped = Some(Said { by: who.name.to_string(), at: self.now(), why: why.clone() });
            let why = format!("{} stopped the run: {why}", who.name);
            if self.write_run(who, &ask.run, version, &run, None, &why).await? {
                return self.story(&ask.run).await;
            }
        }
        Err(Error::Busy)
    }

    /// Writes a run and the end of these tasks. `false` means that something moved.
    async fn write_run(
        &self,
        who: &Who,
        key: &Key,
        version: Version,
        run: &Run,
        steps: Option<&[String]>,
        why: &str,
    ) -> Result<bool, Error> {
        let Some((mut writes, mut expected)) = self.dropped(key, steps, why).await? else {
            return Ok(false);
        };
        writes.insert(0, Write::new(key.clone(), run.fact()));
        expected.push(Expected { key: key.clone(), version: Some(version) });
        if self.commit(who, writes, expected).await?.is_none() {
            return Ok(false);
        }
        // A question to a tool does not change the task that asks, so one can have come right before the commit. None
        // comes after it, because the task that would ask is over.
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let Some((writes, expected)) = self.dropped(key, steps, why).await? else { continue };
            if writes.is_empty() || self.commit(who, writes, expected).await?.is_some() {
                break;
            }
        }
        // The run has ended in any case, and nobody waits for an answer that is left.
        Ok(true)
    }

    pub(crate) async fn read_run(&self, key: &Key) -> Result<(Version, Run), Error> {
        let found = self.newest([key.clone()].into()).await?.remove(key);
        let run = found.and_then(|record| Some((record.commit, record.version, Run::read(&record.fact)?)));
        let run = run.map(|(commit, version, run)| (version, self.index().names.run(run, commit)));
        run.ok_or_else(|| Error::NotFound(key.clone()))
    }

    /// How far a run is: each step with who did it, what it gave and what it waits for. Needs `read`.
    pub async fn run(&self, who: &Who, key: &Key) -> Result<RunStory, Error> {
        self.may(who, Role::Read, "looking at a run")?;
        self.story(key).await
    }

    pub(crate) async fn story(&self, key: &Key) -> Result<RunStory, Error> {
        self.refresh().await?;
        let artifacts = self.index().artifacts_of(std::slice::from_ref(key));
        self.read_all(artifacts).await?;
        let story = self.index().run_story(key, self.now());
        self.as_it_went(story.ok_or_else(|| Error::NotFound(key.clone()))?).await
    }

    /// Every run, or those in a scope and below it, the newest first. Needs `read`.
    pub async fn runs(&self, who: &Who, ask: &RunsAsk) -> Result<RunList, Error> {
        self.may(who, Role::Read, "looking at runs")?;
        self.refresh().await?;
        let (now, index) = (self.now(), self.index());
        let is_in = |run: &Run| ask.scope.as_ref().is_none_or(|scope| run.scope.is_within(scope));
        let is_of = |run: &Run| ask.of.as_ref().is_none_or(|page| index.is_run_of(run, page));
        let runs = index
            .runs()
            .filter(|(_, run)| is_in(run) && is_of(run))
            .filter_map(|(key, _)| index.run_line(key, now));
        Ok(RunList { runs: runs.filter(|line| !ask.going || line.stage == RunIs::Going).collect() })
    }

    /// Every playbook, or those of a scope and of all below it, with what became of their runs. Needs `read`.
    pub async fn playbooks(&self, who: &Who, ask: &PlaybooksAsk) -> Result<PlaybookList, Error> {
        self.may(who, Role::Read, "looking at playbooks")?;
        self.refresh().await?;
        let keys = self.index().all_playbooks(ask.scope.as_ref());
        let mut playbooks = Vec::new();
        for key in keys {
            let line = self.playbook_line(key).await?;
            // If a person approved it, it works until one agrees that it goes.
            if line.approved.is_some() || !self.index().is_trashed(&line.key) {
                playbooks.push(line);
            }
        }
        Ok(PlaybookList { playbooks })
    }

    /// One playbook, and what became of its runs. Needs `read`.
    pub async fn playbook(&self, who: &Who, key: &Key) -> Result<PlaybookLine, Error> {
        self.may(who, Role::Read, "looking at a playbook")?;
        self.refresh().await?;
        if !self.index().all_playbooks(None).contains(key) {
            return Err(Error::NotFound(key.clone()));
        }
        self.playbook_line(key.clone()).await
    }

    async fn playbook_line(&self, key: Key) -> Result<PlaybookLine, Error> {
        let runs = self.index().runs_of(&key);
        let artifacts = self.index().artifacts_of(&runs);
        self.read_all(artifacts).await?;
        let (count, mut steps) = self.index().counted(&runs, self.now());
        let mut line = PlaybookLine {
            key: key.clone(),
            approved: None,
            newer: None,
            playbook: None,
            problem: None,
            runs: count,
            steps: BTreeMap::new(),
        };
        let both = [key.clone(), Review::decision_key(&key)];
        let histories = match self.history(&both).await {
            Err(StoreError::Unreadable(bad)) => {
                line.problem = bad.first().map(|one| one.problem.clone());
                line.steps = steps;
                return Ok(line);
            }
            histories => histories?,
        };
        let [versions, decisions] = histories.as_slice() else { return Err(Error::NotFound(key)) };
        line.approved = approved_version(versions, decisions);
        let newest = versions.last().map(|record| record.version);
        line.newer = newest.filter(|_| newest != line.approved);
        let shown = |record: &&Record| Some(record.version) == line.approved.or(newest);
        if let Some(record) = versions.iter().find(shown) {
            match read_playbook(&key, &record.fact.value, |sha256| self.small_file(sha256)) {
                Ok((playbook, _)) => {
                    for step in &playbook.steps {
                        steps.entry(step.name.clone()).or_insert_with(StepCount::default);
                    }
                    line.playbook = Some(playbook);
                }
                Err(problem) => line.problem = Some(problem),
            }
        }
        line.steps = steps;
        Ok(line)
    }
}

/// The run of a task that was just planned: both have the day and the request in their keys.
pub(crate) fn run_of(task: &Key) -> Option<Key> {
    let request = task.as_str().strip_prefix(Task::SCOPE)?.strip_prefix('/')?.split('/').next()?;
    Key::parse(&format!("{}/{request}", Run::SCOPE)).ok()
}

/// The task of a step. What it reads and promises comes later, because that need not exist yet.
fn new_task(step: &PlaybookStep, ask: &Start) -> NewTask {
    NewTask {
        name: step.name.clone(),
        title: step.title.clone(),
        goal: step.done_when.clone(),
        agent: step.agent.clone(),
        after: step.after.clone(),
        inputs: Vec::new(),
        scope: Some(ask.scope.clone()),
        locks: keys_of(&step.gives, &ask.works_on),
        needs_tip: false,
        needs_yes: false,
        gives: Vec::new(),
        page: None,
        until: None,
        reason: None,
    }
}
