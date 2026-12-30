//! Plans: an agent writes one as a page under its task, and the yes of a person makes the tasks from it.
//!
//! The words of the page are the plan. They are read again each time, so nobody can say yes to something else than what
//! stands there. The task of the job holds only what people said: the yes, and the answers.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Artifact, Body, Closed, Dependency, Expected, Fact, Handed, Input, Key, Kind, PageOrder, Plan,
    PlanAnswer, PlanYes, Planned, Record, State, Status, Store, Task, Timestamp, Version, Write,
};
use factkeep_core::{
    MOST_TRIES, OldStep, OnlyPeople, PlanDoubt, PlanRead, as_words, has_power, holds, put_below, read_plan,
    same_plan_words, same_steps, ticks,
};
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::asking::{a_title, count, is_agent, only_as_planned, too_long};
use crate::briefing::named;
use crate::by_hand::{keep_the_claim, name_for};
use crate::claiming::{Holding, needed, the_end};
use crate::following::words;
use crate::handing::{no_question_open, wants_a_yes, with_words, words_of};
use crate::index::Index;
use crate::members::is_an_agent;
use crate::placing::is_draft;
use crate::reviewing::stands;
use crate::shapes::{
    AnswerPlan, Around, BeginJob, ChangePlan, GivePlan, HandOver, JobAsk, JobIs, JobShown, JobTask, Line,
    NeedsYes, NewTask, PageAt, PageOfJob, PlanGoes, PlanPlace, PlanQuestion, PlanSaidYes, PlanShown,
    PlanStep, PlanWill, Push, Role, StartPlan, Thread, ThreadsAsk, UnsureStep, Wants, Who,
};
use crate::talking::{Beside, marked, said_by};
use crate::team::{ROUNDS, Team, is_ours, role};
use crate::under::in_a_line;
use crate::{Error, Moved};

/// Why a job waits whose plan has no yes. The index knows it by these words.
pub(crate) const PLAN_WAITS: &str = "its plan waits for a yes";
/// How the reason begins of a task that waits for an answer to its plan.
const NEEDS_ANSWER: &str = "It needs an answer: ";
/// The most lines that say when a job is done.
const MOST_DONE_WHEN: usize = 20;
/// The longest name of a step, so that a number still fits behind it.
const LONGEST_STEP: usize = 50;

/// A job as the store has it.
struct Job {
    key: Key,
    version: Version,
    task: Task,
}

/// A step that has a task.
struct Old {
    name: String,
    key: Key,
    version: Version,
    task: Task,
    /// What the approved plan says about it.
    said: Option<Said>,
}

/// What a plan says about one step, with other steps by their names. Two of them are equal if nothing changed.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Said {
    title: String,
    says: String,
    who: Option<Key>,
    writes: BTreeSet<Key>,
    after: BTreeSet<String>,
    needs: BTreeSet<String>,
    not_by: BTreeSet<String>,
}

/// The plan of a job, as it is read now.
struct PlanNow {
    page: Record,
    before: Option<Version>,
    read: PlanRead,
    /// The name of each step.
    names: Vec<String>,
    /// Which of `olds` each step is.
    same: Vec<Option<usize>>,
    will: Vec<PlanWill>,
    /// The tasks from the approved plan, in the order of its steps.
    olds: Vec<Old>,
    /// The agents that a yes lets in.
    agents: Vec<Dependency>,
    seal: String,
    /// Whether a person said yes to the words that stand there now.
    is_approved: bool,
}

impl PlanNow {
    /// The task that a step goes on with. None if it needs a new one.
    fn old(&self, step: usize) -> Option<&Old> {
        self.same[step].filter(|_| self.will[step] != PlanWill::Begin).map(|at| &self.olds[at])
    }

    /// The unfinished tasks whose steps are no longer in the plan.
    fn goes(&self) -> impl Iterator<Item = &Old> {
        let stays = |at: usize| self.same.contains(&Some(at));
        let olds = self.olds.iter().enumerate();
        olds.filter(move |(at, old)| !stays(*at) && !is_over(&old.task.state)).map(|(_, old)| old)
    }
}

/// What the agent does next with a job, as far as its plan is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobWants {
    /// A plan and no page, because a person asked for one.
    Plan,
    /// The work itself, or a plan if the handbook wants one or the job is bigger than one task.
    WorkOrPlan,
    /// Another version of its plan.
    OtherPlan,
    /// A look at what came of the tasks, which are over.
    LastLook,
}

impl JobWants {
    /// Nothing for a task that is no job.
    #[must_use]
    pub fn of(task: &Task) -> Option<Self> {
        let plan = task.plan.as_ref()?;
        Some(match &plan.page {
            None if plan.first => Self::Plan,
            None => Self::WorkOrPlan,
            // A wish for another plan takes away what the job waits for.
            Some(_) if plan.approved.is_some() && !task.after.is_empty() => Self::LastLook,
            Some(_) => Self::OtherPlan,
        })
    }
}

/// Whether this task waits only for the yes to its plan.
pub(crate) fn plan_waits(task: &Task) -> bool {
    let has_plan = task.plan.as_ref().is_some_and(|plan| plan.page.is_some());
    has_plan && matches!(&task.state, State::Waiting(why) if why == PLAN_WAITS)
}

fn is_over(state: &State) -> bool {
    matches!(state, State::Done | State::Dropped(_))
}

fn how_far(task: &Task, index: &Index, now: Timestamp) -> JobIs {
    let ended = |key: &Key| index.entry(key).is_none_or(|entry| is_over(entry.state()));
    // While it is planned again, its tasks go on and it does not wait for them.
    let is_started = task.plan.as_ref().is_some_and(|plan| plan.approved.is_some()) && !task.after.is_empty();
    let is_held = matches!(&task.state, State::Claimed(claim) if holds(claim.until, now));
    match &task.state {
        State::Done => JobIs::Done,
        State::Dropped(_) => JobIs::Dropped,
        _ if plan_waits(task) => JobIs::PlanWaits,
        _ if is_started && task.after.iter().all(ended) => JobIs::LastLook,
        _ if is_started => JobIs::Works,
        _ if is_held => JobIs::Plans,
        _ => JobIs::Asked,
    }
}

/// Whether the newest version of a page has the same title and words as this one.
pub(crate) fn still_says(versions: &[Record], then: Version) -> bool {
    let Some(newest) = versions.last() else { return false };
    let then = versions.iter().find(|record| record.version == then).and_then(words_of);
    then.is_some() && then == words_of(newest)
}

/// Whether the yes of this caller could count for the plan of this job.
fn may_start(who: &Who, task: &Task) -> bool {
    !is_agent(who) && role(who) >= Role::Approve && !is_over(&task.state)
}

/// Whoever worked on a task last.
pub(crate) fn last_holder(task: &Task) -> Option<Key> {
    let last = task.held_by.iter().max_by_key(|holder| holder.at)?;
    Key::parse(&last.by).ok()
}

/// The last part of a name, such as `writer`.
fn called(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}

impl<S: Store> Team<S> {
    /// Makes a task and its page out of what a person said. Needs `work`, and a person.
    pub async fn begin_job(&self, who: &Who, ask: &BeginJob) -> Result<JobShown, Error> {
        self.may_as_a_person(who, OnlyPeople::GiveJob)?;
        self.may_work(who, "giving a job").await?;
        if ask.writing {
            too_long(&ask.text, "the text")?;
        } else {
            needed(&ask.text, "the message")?;
        }
        self.refresh().await?;
        // What stands on a page is no message to anybody, so a name in front stays a word there.
        let (agent, rest) = if ask.writing { (None, ask.text.as_str()) } else { for_whom(&ask.text)? };
        if let Some(agent) = &agent {
            self.is_here(agent).await?;
        }
        let title = match &ask.title {
            Some(title) => a_title(title)?,
            None => in_a_line(rest),
        };
        let title = if title.is_empty() && ask.writing { "Untitled".into() } else { title };
        if title.is_empty() {
            return Err(Error::Invalid("there is only a name: say what you need".into()));
        }
        if ask.done_when.len() > MOST_DONE_WHEN {
            return Err(Error::Invalid(format!(
                "a job has at most {MOST_DONE_WHEN} lines that say when it is done: put the rest into the message"
            )));
        }
        let done_when = ask.done_when.iter().map(|line| needed(line, "a line that says when it is done"));
        let done_when = done_when.collect::<Result<Vec<_>, _>>()?;
        let text = if done_when.is_empty() {
            ask.text.clone()
        } else {
            put_below(&ask.text, &boxes(done_when.iter().map(String::as_str)))
        };
        let below = ask.below.as_ref().map(|below| self.a_page_for(who, below)).transpose()?;
        let inputs: BTreeSet<Key> =
            ask.inputs.iter().map(|input| self.a_fact_for(who, input)).collect::<Result<_, _>>()?;
        let new = NewTask {
            title: title.clone(),
            // A page that begins empty has no words yet, and every task needs some.
            goal: if ask.text.trim().is_empty() { title.clone() } else { ask.text.clone() },
            agent,
            page: below.clone(),
            inputs: inputs.into_iter().map(|key| Input { key, version: None, newest: false }).collect(),
            ..named("job")
        };
        let mut name = name_for(&title);
        // At the top, some names have a meaning.
        if below.is_none() && Key::parse(&name).is_ok_and(|key| has_power(&key) || is_ours(&key)) {
            name = format!("job-{name}");
        }
        for _ in 0..ROUNDS {
            let mut making = self.make(who, std::slice::from_ref(&new), None).await?;
            let own = self.a_place(below.as_ref(), &name, None).await?;
            let Some(mut write) = making.writes.pop() else { return Err(Error::Busy) };
            let Some(mut task) = Task::read(&write.fact) else { return Err(Error::Busy) };
            task.goal.clone_from(&ask.text);
            task.writing = ask.writing;
            // Sending a message hands it over, with the page that comes from it.
            if !ask.writing {
                wants_a_yes(&mut task);
            }
            task.order = (!ask.writing).then(|| PageOrder {
                page: Dependency::new(own.clone(), Version(1)),
                by: who.name.to_string(),
                at: self.now(),
                answers: Vec::new(),
                only_opened: false,
            });
            task.plan = Some(Plan { first: ask.plan, ..Plan::default() });
            task.own_page = Some(own.clone());
            task.inputs.push(Input { key: own.clone(), version: None, newest: true });
            write.fact = task.fact();
            let job = write.key.clone();
            making.expected.retain(|one| one.key != job);
            making.expected.push(Expected { key: own.clone(), version: None });
            let page = vec![Write::new(own, a_page(&title, &text))];
            let itself = Expected { key: job.clone(), version: None };
            if self.write_beside(who, page, making.expected, (write, itself)).await?.is_some() {
                return self.job_now(who, &job, &Around::default()).await;
            }
        }
        Err(Error::Busy)
    }

    /// A job as a whole, by any of its tasks. Needs `read`.
    pub async fn job(&self, who: &Who, ask: &JobAsk, around: &Around) -> Result<JobShown, Error> {
        self.may(who, Role::Read, "looking at a job")?;
        self.job_now(who, &ask.task, around).await
    }

    /// Hands in the plan of a job, and ends the claim. Needs `work`, and the claim.
    pub async fn give_plan(&self, who: &Who, ask: &GivePlan, around: &Around) -> Result<JobShown, Error> {
        self.may_work(who, "handing in a plan").await?;
        read_plan(&ask.text, &around.people, &around.links)
            .map_err(|problem| Error::Invalid(format!("this is no plan yet: {problem}")))?;
        let note = if ask.note.trim().is_empty() { String::new() } else { needed(&ask.note, "the note")? };
        for one in &ask.answers {
            needed(&one.text, "an answer")?;
        }
        for _ in 0..ROUNDS {
            let mut holding = self.held(who, &ask.held).await?;
            let (key, mut task) = (holding.key.clone(), holding.task.clone());
            let (Some(plan), Some(own)) = (task.plan.as_mut(), task.own_page.clone()) else {
                return Err(Error::Invalid(format!(
                    "`{key}` is no job with a page, so it has no plan: give its result with `push`"
                )));
            };
            let page = match &plan.page {
                Some(page) => page.clone(),
                None => self.a_place(Some(&own), "plan", None).await?,
            };
            let there = self.newest([page.clone()].into()).await?.remove(&page);
            let now = there.as_ref().map(|record| record.version);
            if now != ask.saw {
                return Err(Error::Conflict(vec![Moved { key: page, saw: ask.saw, now }]));
            }
            if let Some(there) = &there {
                no_question_open(there)?;
            }
            let known = there.as_ref().and_then(|record| Artifact::read(&record.fact)?.ok());
            let fact = match known {
                Some(known) => {
                    let body = Body::Markdown(ask.text.clone());
                    let new = Artifact { body, trashed: false, ..known };
                    Fact::new(new.to_value(), Kind::Asserted, Status::Proposed)
                }
                None => a_page(&in_a_line(&format!("Plan: {}", task.title)), &ask.text),
            };
            let mut writes = vec![Write::new(page.clone(), fact)];
            let mut expected = vec![Expected { key: page.clone(), version: now }];
            let answers = ask.answers.iter().map(|one| Beside {
                about: None,
                to: Some(one.thread.clone()),
                text: one.text.trim().to_owned(),
                at: None,
            });
            let (comments, unmoved) = self.comments_beside(who, &page, answers.collect()).await?;
            writes.extend(comments);
            expected.extend(unmoved);
            expected.extend(self.unlocked(std::slice::from_ref(&page), Some(&holding)).await?);

            plan.page = Some(page.clone());
            if !task.inputs.iter().any(|input| input.key == page) {
                task.inputs.push(Input { key: page, version: None, newest: true });
            }
            // Someone wrote what should be different while this was planned, so it is planned again.
            let is_late = matches!(&task.state, State::Claimed(claim) if claim.words.is_some());
            let kept = if is_late { task.note.as_str() } else { "" };
            task.note = joined([kept, &note]);
            task.state = if is_late { State::Open } else { State::Waiting(PLAN_WAITS.into()) };
            task.tries = 0;
            holding.task = task;
            writes.push(Write::new(key.clone(), holding.task.fact()));
            writes.extend(holding.locks(None, self.now()));
            expected.extend(holding.expected());
            if self.commit(who, writes, once(expected)).await?.is_some() {
                return self.job_now(who, &key, around).await;
            }
        }
        Err(Error::Busy)
    }

    /// What was said beside the plan of a job and is not resolved.
    pub(crate) async fn beside_the_plan(&self, who: &Who, task: &Task) -> Vec<Thread> {
        let Some(page) = task.plan.as_ref().and_then(|plan| plan.page.clone()) else { return Vec::new() };
        // The task is claimed, and its note has the wishes too. So a comment that nobody can read must not stop it.
        let found = self.threads(who, &ThreadsAsk { page, resolved: false }).await;
        found.unwrap_or_default().threads
    }

    /// Says what should be different, and gives the job back to its agent. Needs `work`, and a person.
    pub async fn change_plan(&self, who: &Who, ask: &ChangePlan, around: &Around) -> Result<JobShown, Error> {
        self.may_as_a_person(who, OnlyPeople::GiveJob)?;
        self.may_work(who, "saying what should be different in a plan").await?;
        let text = needed(&ask.text, "the text")?;
        for _ in 0..ROUNDS {
            let Job { key, version, mut task } = self.a_job(who, &ask.task).await?;
            let Some(page) = task.plan.as_ref().and_then(|plan| plan.page.clone()) else {
                return Err(no_plan(&key));
            };
            not_over(&key, &task)?;
            let versions = self.history(std::slice::from_ref(&page)).await?.concat();
            let seen = versions.iter().find(|record| record.version == ask.saw).ok_or_else(|| {
                Error::Invalid(format!("`{page}` has no version {}: name the version you read", ask.saw.0))
            })?;
            if let Some(at) = &ask.at {
                if ask.thread.is_some() {
                    return Err(Error::Invalid(
                        "a thread stands on its own words: send either `thread` or `at`".into(),
                    ));
                }
                stands(seen, at)?;
            }
            // What it is an answer to, so that the agent understands it.
            let so_far = match &ask.thread {
                Some(thread) => self.said_so_far(who, thread, &page).await?,
                None => String::new(),
            };
            let wish = Beside {
                about: ask.thread.is_none().then_some(ask.saw),
                to: ask.thread.clone(),
                text: text.clone(),
                at: ask.at.clone(),
            };
            let (mut writes, mut expected) = self.comments_beside(who, &page, vec![wish]).await?;

            let about = ask.at.as_ref().map(marked).unwrap_or(so_far);
            let wish = format!("{} wants the plan different: {about}{text}", called(who.name.as_str()));
            task.note = joined([&task.note, &wish]);
            task.changed = Some(Closed { by: who.name.to_string(), at: self.now() });
            if plan_waits(&task) {
                task.state = State::Open;
            }
            // It is planned again now, and not after the tasks that go on meanwhile.
            task.after.clear();
            if task.state == State::Open {
                task.tries = 0;
            }
            words_changed(&mut task, version);
            writes.push(Write::new(key.clone(), task.fact()));
            expected.push(Expected { key: key.clone(), version: Some(version) });
            if self.commit(who, writes, once(expected)).await?.is_some() {
                return self.job_now(who, &key, around).await;
            }
        }
        Err(Error::Busy)
    }

    /// Answers a question of a plan, and lets go on what waited only for that. Needs `approve`, and a person.
    pub async fn answer_plan(&self, who: &Who, ask: &AnswerPlan, around: &Around) -> Result<JobShown, Error> {
        self.may_as_a_person(who, OnlyPeople::StartPlan)?;
        let answer = needed(&ask.answer, "the answer")?;
        for _ in 0..ROUNDS {
            let job = self.a_job(who, &ask.task).await?;
            let Some(now) = self.plan_now(&job, around).await? else { return Err(no_plan(&job.key)) };
            not_over(&job.key, &job.task)?;
            let asked = now.read.questions.iter().map(|question| &question.text);
            let needs = now.olds.iter().filter_map(|old| old.task.planned.as_ref());
            let mut asked = asked.chain(needs.flat_map(|planned| &planned.needs));
            let Some(question) = asked.find(|question| same_plan_words(question, &ask.question)).cloned()
            else {
                return Err(Error::Invalid(format!(
                    "the plan does not ask “{}”: give the question in the words of the plan",
                    in_a_line(&ask.question)
                )));
            };
            let said = PlanAnswer {
                question: question.clone(),
                answer: answer.clone(),
                by: who.name.to_string(),
                at: self.now(),
            };
            let Job { key, version, mut task } = job;
            let plan = task.plan.get_or_insert_default();
            plan.answers.retain(|one| !same_plan_words(&one.question, &question));
            plan.answers.push(said.clone());
            let answers = plan.answers.clone();
            keep_the_claim(&mut task, version);
            let mut writes = vec![Write::new(key.clone(), task.fact())];
            let mut expected = vec![Expected { key: key.clone(), version: Some(version) }];
            for Old { key, version, mut task, .. } in now.olds {
                let needs = task.planned.as_ref().map(|planned| planned.needs.clone()).unwrap_or_default();
                if is_over(&task.state) || !needs.iter().any(|need| same_plan_words(need, &question)) {
                    continue;
                }
                task.note = joined([&task.note, &as_note(&said)]);
                waits_or_goes_on(&mut task, &needs, &answers);
                words_changed(&mut task, version);
                writes.push(Write::new(key.clone(), task.fact()));
                expected.push(Expected { key, version: Some(version) });
            }
            if self.commit(who, writes, once(expected)).await?.is_some() {
                return self.job_now(who, &key, around).await;
            }
        }
        Err(Error::Busy)
    }

    /// The yes to exactly the plan that was shown. Needs `approve`, and a person.
    pub async fn start_plan(&self, who: &Who, ask: &StartPlan, around: &Around) -> Result<JobShown, Error> {
        self.may_as_a_person(who, OnlyPeople::StartPlan)?;
        self.may_work(who, "starting a plan").await?;
        for _ in 0..ROUNDS {
            let job = self.a_job(who, &ask.task).await?;
            let Some(now) = self.plan_now(&job, around).await? else { return Err(no_plan(&job.key)) };
            let page = Dependency::new(now.page.key.clone(), ask.saw);
            let approved = job.task.plan.as_ref().and_then(|plan| plan.approved.as_ref());
            // The same yes again, also to a later version that says the same.
            let is_known = now.is_approved && now.read.stops.is_empty() && now.page.version == ask.saw;
            if is_known || approved.is_some_and(|yes| yes.page == page) {
                return self.job_now(who, &job.key, around).await;
            }
            not_over(&job.key, &job.task)?;
            if now.page.version != ask.saw || now.seal != ask.seal {
                let moved = Moved { key: page.key, saw: Some(ask.saw), now: Some(now.page.version) };
                return Err(Error::Conflict(vec![moved]));
            }
            if let Some(stop) = now.read.stops.first() {
                let step = stop.step.map(|at| format!("step {}: ", at + 1)).unwrap_or_default();
                return Err(Error::Invalid(format!("there is nothing to start, {step}{}", stop.why)));
            }
            if let Some(new) = now.agents.iter().find(|new| !ask.agents.contains(new)) {
                return Err(Error::Invalid(format!(
                    "the plan adds `{}`, and this yes does not name its handbook at version {}: read it, and name it in \
                     `agents`",
                    new.key, new.version.0
                )));
            }
            if let Some((writes, expected)) = self.starting(who, job, &now).await?
                && self.commit(who, writes, once(expected)).await?.is_some()
            {
                return self.job_now(who, &ask.task, around).await;
            }
        }
        Err(Error::Busy)
    }

    /// All that a yes to this plan writes. `None` means that something moved.
    async fn starting(
        &self,
        who: &Who,
        Job { key, version, mut task }: Job,
        now: &PlanNow,
    ) -> Result<Option<(Vec<Write>, Vec<Expected>)>, Error> {
        let page = Dependency::new(now.page.key.clone(), now.page.version);
        let brought = self.yes_to(who, &now.page).await?;
        let (mut writes, mut expected) = (brought.writes, brought.expected);
        for agent in &now.agents {
            let record = self.newest([agent.key.clone()].into()).await?.remove(&agent.key);
            let Some(record) = record.filter(|record| record.version == agent.version) else {
                return Ok(None);
            };
            let brought = self.yes_to(who, &record).await?;
            writes.extend(brought.writes);
            expected.extend(brought.expected);
        }

        let answers = task.plan.as_ref().map(|plan| plan.answers.clone()).unwrap_or_default();
        let steps = 0..now.read.steps.len();
        let begins: Vec<usize> = steps.clone().filter(|at| now.old(*at).is_none()).collect();
        let inputs = task.inputs.iter().filter(|input| input.key != page.key);
        let inputs: Vec<Input> =
            inputs.map(|input| Input { version: None, newest: false, ..input.clone() }).collect();
        let new = begins.iter().map(|&at| {
            let step = &now.read.steps[at];
            let first = |at: &usize| now.old(*at).map_or(now.names[*at].clone(), |old| old.key.to_string());
            NewTask {
                title: step.title.clone(),
                goal: step.says.clone(),
                agent: step.who.clone(),
                scope: above(&step.writes),
                after: step.after.iter().map(first).collect(),
                inputs: inputs.clone(),
                ..named(&now.names[at])
            }
        });
        let new: Vec<NewTask> = new.collect();
        self.can_do_tasks(new.iter().filter_map(|task| task.agent.as_ref())).await?;
        let making = self.make_as(who, &new, Some((&key, &task))).await?;
        let mut keys: BTreeMap<usize, Key> = begins.iter().copied().zip(making.keys).collect();
        keys.extend(steps.clone().filter_map(|at| Some((at, now.old(at)?.key.clone()))));

        let planned = |at: usize| Planned {
            plan: page.clone(),
            step: now.names[at].clone(),
            places: now.read.steps[at].writes.clone(),
            needs: now.needs(at),
            not_by: now.read.steps[at].not_by.iter().map(|other| now.names[*other].clone()).collect(),
        };
        for (mut write, &at) in making.writes.into_iter().zip(&begins) {
            let Some(mut task) = Task::read(&write.fact) else { return Ok(None) };
            let planned = planned(at);
            // Each page waits for its own yes. Whoever writes none has nothing that could get one.
            task.needs_yes = !planned.places.is_empty();
            task.note = joined(answered(&planned.needs, &answers).map(as_note));
            waits_or_goes_on(&mut task, &planned.needs, &answers);
            task.planned = Some(planned);
            write.fact = task.fact();
            writes.push(write);
        }
        expected.extend(making.expected);

        for at in steps.clone() {
            let Some(old) = now.old(at).filter(|old| !is_over(&old.task.state)) else { continue };
            let (planned, mut task) = (planned(at), old.task.clone());
            if now.will[at] == PlanWill::Change {
                let step = &now.read.steps[at];
                let before = task.planned.as_ref().map(|planned| planned.needs.clone()).unwrap_or_default();
                let new_needs = planned.needs.iter().filter(|need| !before.contains(need)).cloned();
                let new_needs: Vec<String> = new_needs.collect();
                let said = joined(answered(&new_needs, &answers).map(as_note));
                task.note = joined([&task.note, &said]);
                task.title.clone_from(&step.title);
                task.goal.clone_from(&step.says);
                // An agent that has it keeps it. Only a person is named by a plan.
                if old.said.as_ref().is_none_or(|said| said.who != step.who) {
                    task.agent.clone_from(&step.who);
                }
                task.scope = above(&step.writes);
                task.needs_yes = !step.writes.is_empty();
                task.after = step.after.iter().filter_map(|other| keys.get(other).cloned()).collect();
                task.changed = Some(Closed { by: who.name.to_string(), at: self.now() });
                waits_or_goes_on(&mut task, &planned.needs, &answers);
                words_changed(&mut task, old.version);
                let (parts, unmoved) = self.within(&old.key, &planned.places).await?;
                writes.extend(parts);
                expected.extend(unmoved);
            } else {
                keep_the_claim(&mut task, old.version);
            }
            task.planned = Some(planned);
            writes.push(Write::new(old.key.clone(), task.fact()));
            expected.push(Expected { key: old.key.clone(), version: Some(old.version) });
        }
        for old in now.goes() {
            let mut all = self.index().split_from(&old.key);
            all.insert(old.key.clone());
            let why = format!("{} approved a plan without this step", called(who.name.as_str()));
            let (dropped, unmoved) = self.dropping(all, &why).await?;
            writes.extend(dropped);
            expected.extend(unmoved);
        }

        // What must be true stands on the page of the job. If nobody wrote it there, it comes from the plan, because the
        // yes is about that too.
        if let Some(own) = task.own_page.clone().filter(|_| !now.read.done_when.is_empty()) {
            let there = self.newest([own.clone()].into()).await?.remove(&own);
            let text = there.as_ref().and_then(words_of).map(|(_, text)| text);
            if let (Some(there), Some(text)) = (there, text)
                && ticks(&text).is_empty()
            {
                let lines: Vec<String> = now.read.done_when.iter().map(|line| as_words(line)).collect();
                let text = put_below(&text, &boxes(lines.iter().map(String::as_str)));
                if let Some(fact) = with_words(&there, None, Some(text))? {
                    writes.push(Write::new(own.clone(), fact));
                    expected.push(Expected { key: own, version: Some(there.version) });
                }
            }
        }
        task.asked += count(begins.len());
        task.after = steps.clone().filter_map(|at| keys.get(&at).cloned()).collect();
        (task.state, task.tries, task.begun) = (State::Open, 0, None);
        let tasks = steps.filter_map(|at| Some((now.names[at].clone(), keys.get(&at)?.clone())));
        let yes = PlanYes { page, by: who.name.to_string(), at: self.now(), tasks: tasks.collect() };
        task.plan.get_or_insert_default().approved = Some(yes);
        writes.push(Write::new(key.clone(), task.fact()));
        expected.push(Expected { key, version: Some(version) });
        Ok(Some((writes, expected)))
    }

    /// Gives a task to another agent, with what was done so far. Needs `work`, and the claim.
    pub async fn hand_over(&self, who: &Who, ask: &HandOver) -> Result<Line, Error> {
        self.may_work(who, "handing a task over").await?;
        let why = needed(&ask.why, "the reason")?;
        if ask.to == who.name {
            return Err(Error::Invalid("this is you: go on with the task, or give it back".into()));
        }
        for _ in 0..ROUNDS {
            let mut holding = self.held(who, &ask.held).await?;
            let key = holding.key.clone();
            let task = &holding.task;
            let has_its_own_way = if task.step.is_some() {
                Some("a step of work that follows a page, and the page says who does it")
            } else if task.brief.is_some() {
                Some("a part of a brief")
            } else if task.under.is_some() || task.question.is_some() {
                Some("a question to one agent")
            } else {
                None
            };
            if let Some(what) = has_its_own_way {
                return Err(Error::Invalid(format!("`{key}` is {what}: give it back and say why")));
            }
            self.is_here(&ask.to).await?;
            let mut unmoved = Vec::new();
            if let Some(planned) = &task.planned {
                unmoved = self.unbarred_by_plan(&ask.to, &key, planned).await?;
            }
            let task = &mut holding.task;
            let handed =
                Handed { by: who.name.clone(), to: ask.to.clone(), why: why.clone(), at: self.now() };
            task.handed.push(handed);
            task.agent = Some(ask.to.clone());
            let told =
                format!("{} handed it to {}: {why}", called(who.name.as_str()), called(ask.to.as_str()));
            task.note = joined([&task.note, &told]);
            // An answer of a person lets it go on, and then it can be handed over again as often.
            let is_too_often =
                task.handed.len().is_multiple_of(MOST_TRIES as usize) && task.outputs.is_empty();
            task.state = if is_too_often {
                State::Waiting(format!(
                    "it was handed over {} times, and nobody gave a result",
                    task.handed.len()
                ))
            } else {
                State::Open
            };
            let mut writes = vec![Write::new(key.clone(), holding.task.fact())];
            writes.extend(holding.locks(None, self.now()));
            let expected = holding.expected().into_iter().chain(unmoved).collect();
            if self.commit(who, writes, once(expected)).await?.is_some() {
                return self.line(&key).await;
            }
        }
        Err(Error::Busy)
    }

    /// Refuses the name of an agent that cannot take a task here, so that nobody waits for it.
    async fn is_here(&self, agent: &Key) -> Result<(), Error> {
        self.refresh().await?;
        let has_a_folder = {
            let index = self.index();
            is_an_agent(agent) && index.newest(agent).is_some() && !index.is_trashed(agent)
        };
        if !has_a_folder {
            return Err(Error::Invalid(format!(
                "there is no agent `{agent}` in this space: name another one, or name none, and whoever can do it takes it"
            )));
        }
        if self.reads_nothing(agent).await? {
            return Err(Error::Invalid(format!(
                "a person took `{agent}` out of the team, so it can do no task: name another agent"
            )));
        }
        self.can_do_tasks(std::iter::once(agent)).await
    }

    /// Refuses whoever worked on a step that this one must not be done by. Else gives what must not have moved so that
    /// this still holds.
    pub(crate) async fn unbarred_by_plan(
        &self,
        name: &Key,
        key: &Key,
        planned: &Planned,
    ) -> Result<Vec<Expected>, Error> {
        if planned.not_by.is_empty() {
            return Ok(Vec::new());
        }
        self.refresh().await?;
        let others: BTreeMap<Key, String> = {
            let index = self.index();
            index.entry(key).map(|entry| index.not_with(entry)).unwrap_or_default()
        };
        let found = self.newest(others.keys().cloned().collect()).await?;
        for (other, record) in &found {
            let task = Task::read(&record.fact);
            let did = task.is_some_and(|task| task.held_by.iter().any(|holder| holder.by == name.as_str()));
            if did {
                return Err(Error::NotReady {
                    task: key.clone(),
                    why: format!(
                        "`{name}` worked on “{}”, and the plan says that whoever did that must not do this: it is for \
                         another one",
                        others.get(other).map(String::as_str).unwrap_or_default()
                    ),
                });
            }
        }
        let unmoved = |(key, record): (Key, Record)| Expected { key, version: Some(record.version) };
        Ok(found.into_iter().map(unmoved).collect())
    }

    /// The writes that end what came from a job that was dropped. Nobody would ask for its results any more.
    pub(crate) async fn end_with_job(
        &self,
        key: &Key,
        task: &Task,
    ) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let State::Dropped(why) = &task.state else { return Ok(Default::default()) };
        if task.plan.is_none() {
            return Ok(Default::default());
        }
        self.refresh().await?;
        let parts = self.index().split_from(key);
        self.dropping(parts, &format!("the job was dropped: {why}")).await
    }

    /// Drops those of these tasks that are not over.
    async fn dropping(&self, all: BTreeSet<Key>, why: &str) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let (mut writes, mut expected) = (Vec::new(), Vec::new());
        for (key, record) in self.newest(all).await? {
            let Some(mut task) = self.task_in(&record).filter(|task| !is_over(&task.state)) else { continue };
            task.state = State::Dropped(the_end(why.to_owned()));
            writes.push(Write::new(key.clone(), task.fact()));
            expected.push(Expected { key, version: Some(record.version) });
        }
        Ok((writes, expected))
    }

    /// Holds what the work on a step asked for to the new places of that step.
    async fn within(&self, step: &Key, places: &[Key]) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let parts = self.index().split_from(step);
        let (mut writes, mut expected) = (Vec::new(), Vec::new());
        for (key, record) in self.newest(parts).await? {
            let Some(mut task) = self.task_in(&record).filter(|task| !is_over(&task.state)) else { continue };
            let Some(planned) = &mut task.planned else { continue };
            let is_inside = |own: &Key| places.iter().any(|place| own.is_within(place));
            if planned.places.iter().all(is_inside) {
                continue;
            }
            planned.places.retain(is_inside);
            if planned.places.is_empty() {
                task.state = State::Dropped("the plan changed, and has no place for it any more".into());
            } else {
                keep_the_claim(&mut task, record.version);
            }
            writes.push(Write::new(key.clone(), task.fact()));
            expected.push(Expected { key, version: Some(record.version) });
        }
        Ok((writes, expected))
    }

    /// Refuses what a job or a task from a plan may not hand in. `asked` is as the agent sent it, and `push` as it would be
    /// stored.
    pub(crate) fn keeps_to_plan(holding: &Holding, asked: &Push, push: &Push) -> Result<(), Error> {
        let task = &holding.task;
        let job = task.plan.as_ref().filter(|plan| plan.first || plan.page.is_some());
        let places: &[Key] = match (&task.planned, job) {
            (Some(planned), _) => &planned.places,
            // Its own page says what came of it.
            (None, Some(plan)) if plan.approved.is_some() => task.own_page.as_slice(),
            (None, Some(_)) => &[],
            (None, None) => return Ok(()),
        };
        let is_inside = |key: &Key| places.iter().any(|place| key.is_within(place));
        // The page of the job is a place too, and the plan stands below it. A new version of that is handed in as one.
        let plan = task.planned.as_ref().map(|planned| &planned.plan.key);
        let is_inside = |key: &Key| is_inside(key) && plan != Some(key);
        // A draft can be named by its own key. Its place was looked at when it came.
        let is_own = |key: &Key| is_draft(key) && task.drafts.iter().any(|draft| draft.key == *key);
        let pages = asked.artifacts.iter().zip(&push.artifacts);
        let pages =
            pages.filter(|(_, made)| made.artifact.get("_tip").is_none()).map(|(asked, _)| &asked.key);
        let wrong = pages.filter(|key| !is_inside(key) && !is_own(key)).map(Key::to_string);
        let facts = push.facts.iter().map(|fact| fact["key"].as_str().unwrap_or("a fact").to_owned());
        let facts = facts.filter(|key| !Key::parse(key).is_ok_and(|key| is_inside(&key)));
        let Some(key) = wrong.chain(facts).next() else { return Ok(()) };
        Err(Error::Invalid(match (&task.planned, job.and_then(|plan| plan.approved.as_ref())) {
            (Some(planned), _) => format!("`{key}` is outside: {}", only_as_planned(planned)),
            (None, Some(_)) => format!(
                "`{key}` belongs to no step of the approved plan: hand in a new version of the plan with this page, and \
                 a person says yes to it"
            ),
            (None, None) => format!(
                "`{key}` cannot be written yet: a person must approve a plan first. Hand in the plan, and name this \
                 page there"
            ),
        }))
    }

    /// The job that this task belongs to, if this caller may know of both.
    async fn a_job(&self, who: &Who, key: &Key) -> Result<Job, Error> {
        self.read_task(key).await?;
        self.must_see(who, key)?;
        let job =
            self.index().job_of(key).cloned().ok_or_else(|| {
                Error::Invalid(format!("`{key}` belongs to no job: look at it with the tasks"))
            })?;
        let (version, task) = self.read_task(&job).await?;
        self.must_see(who, &job)?;
        let plan = task.plan.as_ref().and_then(|plan| plan.page.as_ref());
        if let Some(plan) = plan {
            let index = self.index();
            if !self.sees_place(who, &index, plan) {
                return Err(Error::NotFound(key.clone()));
            }
        }
        Ok(Job { key: job, version, task })
    }

    async fn job_now(&self, who: &Who, key: &Key, around: &Around) -> Result<JobShown, Error> {
        let job = self.a_job(who, key).await?;
        self.look_up_decisions().await?;
        let plan = self.plan_now(&job, around).await?;
        let done_when = self.boxes_of(&job.task).await?;
        let now = self.now();
        let Job { key, version, task } = job;
        let index = self.index();
        let at = |key: &Key, version| PageAt { id: index.id(key).cloned(), key: key.clone(), version };

        let mut tasks = Vec::new();
        for old in plan.iter().flat_map(|plan| &plan.olds) {
            let Some(entry) = index.entry(&old.key).filter(|entry| self.sees(who, &index, entry)) else {
                continue;
            };
            let Some(line) = index.line(&old.key, now).map(|shown| shown.line) else { continue };
            tasks.push(JobTask {
                plan_step: old.name.clone(),
                who: last_holder(&old.task),
                handed: old.task.handed.clone(),
                why: match (&line.state, entry.state()) {
                    (State::Waiting(why), _) | (_, State::Dropped(why)) => Some(why.clone()),
                    _ => None,
                },
                gave: old.task.outputs.clone(),
                line,
            });
        }
        let is = how_far(&task, &index, now);
        let note = match &task.state {
            State::Waiting(why) if !plan_waits(&task) => why.clone(),
            _ => task.note.clone(),
        };
        let may_say_yes = may_start(who, &task);
        let approved = task.plan.as_ref().and_then(|plan| plan.approved.clone());
        let answers = task.plan.as_ref().map(|plan| plan.answers.as_slice()).unwrap_or_default();
        let plan = plan.map(|plan| {
            let unsure = |all: &[PlanDoubt]| -> Vec<UnsureStep> {
                let one = |one: &PlanDoubt| UnsureStep {
                    step: one.step.map_or(0, |step| step + 1),
                    why: one.why.clone(),
                };
                all.iter().map(one).collect()
            };
            let in_work = |old: &Old| match &old.task.state {
                State::Claimed(claim) if holds(claim.until, now) => Key::parse(&claim.by).ok(),
                _ => None,
            };
            let goes = |old: &Old| PlanGoes {
                task: old.key.clone(),
                title: old.task.title.clone(),
                in_work: in_work(old),
            };
            PlanShown {
                page: at(&plan.page.key, plan.page.version),
                by: said_by(&plan.page),
                at: plan.page.recorded_at,
                seal: plan.seal.clone(),
                before: plan.before,
                approved,
                steps: (0..plan.read.steps.len())
                    .map(|at| plan.step(at, |key| index.newest(key).is_none()))
                    .collect(),
                goes: plan.goes().map(goes).collect(),
                questions: plan.questions(answers),
                agents: plan.agents.clone(),
                unsure: unsure(&plan.read.unsure),
                stops: unsure(&plan.read.stops),
                may_start: may_say_yes && !plan.is_approved && plan.read.stops.is_empty(),
            }
        });
        let page = task.own_page.as_ref().and_then(|own| Some(at(own, index.newest(own)?)));
        Ok(JobShown {
            who: last_holder(&task),
            task: key,
            version,
            title: task.title,
            want: task.goal,
            done_when,
            asked_by: task.asked_by,
            agent: task.agent,
            handed: task.handed,
            page,
            is,
            note,
            plan,
            tasks,
        })
    }

    /// The job of which this is the page or the plan, if this caller may know of it. Needs `read`.
    pub async fn job_of_page(&self, who: &Who, page: &Key) -> Result<Option<PageOfJob>, Error> {
        self.may(who, Role::Read, "looking at a page")?;
        self.refresh().await?;
        let found = {
            let index = self.index();
            let found = index
                .job_with_page(page)
                .filter(|(job, _)| index.entry(job).is_some_and(|entry| self.sees(who, &index, entry)));
            found.map(|(job, part)| (job.clone(), part))
        };
        let Some((job, part)) = found else { return Ok(None) };
        let (_, task) = self.read_task(&job).await?;
        let approved = task.plan.as_ref().and_then(|plan| plan.approved.clone());
        let versions = match task.plan.as_ref().and_then(|plan| plan.page.as_ref()) {
            Some(plan) => self.history(std::slice::from_ref(plan)).await?.concat(),
            None => Vec::new(),
        };
        let stays = |page: &Record| !Artifact::is_trashed(&page.fact) && Artifact::asks(&page.fact).is_none();
        let is_new = versions.last().is_some_and(stays)
            && !approved.as_ref().is_some_and(|yes| still_says(&versions, yes.page.version));
        let index = self.index();
        Ok(Some(PageOfJob {
            title: task.title.clone(),
            part,
            is: how_far(&task, &index, self.now()),
            may_start: is_new && may_start(who, &task),
            approved: approved.map(|yes| PlanSaidYes { version: yes.page.version, by: yes.by, at: yes.at }),
            task: job,
        }))
    }

    /// Says of each plan in a list how many steps it has, and how many questions nobody answered.
    pub async fn count_plans(&self, list: &mut [NeedsYes]) -> Result<(), Error> {
        for one in list.iter_mut().filter(|one| one.kind == Wants::Plan) {
            let Some(job) = &one.task else { continue };
            let found = self.newest([one.what.key.clone(), job.clone()].into()).await?;
            let Some(text) = found.get(&one.what.key).and_then(|record| words(record).ok()) else { continue };
            // Whom a step is for and where a link leads changes neither number.
            let Ok(read) = read_plan(&text, &[], &BTreeMap::new()) else { continue };
            let task = found.get(job).and_then(|record| self.task_in(record));
            let answers = task.and_then(|task| task.plan).map(|plan| plan.answers).unwrap_or_default();
            let is_open = |question: &&factkeep_core::PlannedQuestion| {
                !answers.iter().any(|one| same_plan_words(&one.question, &question.text))
            };
            one.steps = Some(read.steps.len());
            one.questions = Some(read.questions.iter().filter(is_open).count());
        }
        Ok(())
    }

    /// What must be true at the end of a job, as the boxes on its page say it.
    async fn boxes_of(&self, job: &Task) -> Result<Vec<String>, Error> {
        let Some(own) = &job.own_page else { return Ok(Vec::new()) };
        let page = self.newest([own.clone()].into()).await?.remove(own);
        let text = page.as_ref().and_then(words_of).map(|(_, text)| text).unwrap_or_default();
        Ok(ticks(&text).into_iter().map(|one| one.words).collect())
    }

    /// Reads the plan of a job from its page, and what a yes would do. `None` if there is none yet.
    async fn plan_now(&self, job: &Job, around: &Around) -> Result<Option<PlanNow>, Error> {
        let Some(plan) = &job.task.plan else { return Ok(None) };
        let Some(key) = &plan.page else { return Ok(None) };
        let versions = self.history(std::slice::from_ref(key)).await?.concat();
        let Some(page) = versions.last().cloned() else { return Ok(None) };
        let before = versions.iter().rev().nth(1).map(|record| record.version);
        // Whoever wrote the plan did not have to say where a step writes. Then it is the place of the job, and a person
        // sees that before they say yes. A person who does a step needs no place.
        let own = job.task.own_page.as_ref();
        let has_boxes = !self.boxes_of(&job.task).await?.is_empty();
        let has_no_place = |step: &factkeep_core::PlannedStep| step.writes.is_empty() && step.who.is_none();
        let read = |record: &Record| -> Result<PlanRead, String> {
            let text = words(record).map_err(|error| error.to_string())?;
            let mut read = read_plan(&text, &around.people, &around.links)?;
            let index = self.index();
            for place in read.steps.iter_mut().flat_map(|step| &mut step.writes) {
                *place = index.place_now(place);
            }
            let without = read.steps.iter_mut().enumerate().filter(|(_, step)| has_no_place(step));
            for ((at, step), own) in without.zip(std::iter::repeat(own)) {
                let Some(own) = own else { break };
                step.writes.push(own.clone());
                step.has_no_place = true;
                let why =
                    "it does not say where it writes, so it may write below the page of this job".into();
                read.unsure.push(PlanDoubt { step: Some(at), why });
            }
            if read.done_when.is_empty() && !has_boxes {
                let why = "I found nothing that says when the job is done".into();
                read.unsure.push(PlanDoubt { step: None, why });
            }
            Ok(read)
        };
        // Someone can have typed the steps away. Then the page says so, and nothing starts.
        let mut now = read(&page).unwrap_or_else(|why| PlanRead {
            stops: vec![PlanDoubt { step: None, why }],
            ..PlanRead::default()
        });

        // A yes to the plan is none to the trash, and what lies there starts nothing.
        let away = if Artifact::is_trashed(&page.fact) {
            Some("the plan is in the trash: bring it back first")
        } else if Artifact::asks(&page.fact).is_some() {
            Some(
                "somebody asks whether the plan may go to the trash: answer that first, in Today or on its page",
            )
        } else {
            None
        };
        now.stops.extend(away.map(|why| PlanDoubt { step: None, why: why.into() }));

        let mut olds = Vec::new();
        if let Some(yes) = &plan.approved {
            let found = self.newest(yes.tasks.values().cloned().collect()).await?;
            for (name, key) in &yes.tasks {
                let Some(record) = found.get(key) else { continue };
                let Some(task) = self.task_in(record) else { continue };
                let (name, key) = (name.clone(), key.clone());
                olds.push(Old { name, key, version: record.version, task, said: None });
            }
            let then = versions.iter().find(|record| record.version == yes.page.version);
            if let Some(then) = then.and_then(|record| read(record).ok()) {
                olds = in_order(&then, olds);
            }
        }
        let same = same_steps(&now.steps, &olds.iter().map(Old::as_step).collect::<Vec<_>>());
        let names = names(&now, &same, &olds);
        // A no to the trash writes the same words again.
        let is_approved = plan.approved.as_ref().is_some_and(|yes| still_says(&versions, yes.page.version));
        let will = same.iter().enumerate().map(|(at, old)| {
            let Some(old) = old.map(|old| &olds[old]) else { return PlanWill::Begin };
            match &old.task.state {
                State::Done => PlanWill::IsDone,
                _ if is_approved => PlanWill::Stay,
                // A person took its task away, and says yes to the step again.
                State::Dropped(_) => PlanWill::Begin,
                _ if old.said.as_ref() == Some(&said(&now, at, &names)) => PlanWill::Stay,
                _ => PlanWill::Change,
            }
        });
        let will = will.collect();
        let (agents, doubts) = self.new_agents(&now.agents).await?;
        now.unsure.extend(doubts);
        for (at, step) in now.steps.iter().enumerate().filter(|(_, step)| step.writes.len() > 1) {
            let place = above(&step.writes);
            if place.as_ref().is_none_or(|place| !step.writes.contains(place)) {
                let whose = place.map_or("no area".to_owned(), |place| format!("“{place}”"));
                let why = format!("its places are in several areas, so it gets the rules of {whose} only");
                now.unsure.push(PlanDoubt { step: Some(at), why });
            }
        }
        let seal = seal(&page, &now, &agents);
        Ok(Some(PlanNow { page, before, read: now, names, same, will, olds, agents, seal, is_approved }))
    }

    /// Those of these agents that a yes lets in, each with its newest handbook, and why others stay out.
    async fn new_agents(&self, names: &[Key]) -> Result<(Vec<Dependency>, Vec<PlanDoubt>), Error> {
        let (mut new, mut out) = (Vec::new(), Vec::new());
        for name in names {
            let book = match self.handbook(name).await {
                Ok(book) => book,
                Err(Error::Invalid(why)) => {
                    out.push(PlanDoubt { step: None, why: format!("`{name}` stays out: {why}") });
                    continue;
                }
                Err(error) => return Err(error),
            };
            match book.waits() {
                _ if book.is_approved() => {}
                Some(version) => new.push(Dependency::new(name.clone(), version)),
                None => out.push(PlanDoubt {
                    step: None,
                    why: format!(
                        "`{name}` stays out, because no handbook waits there for a yes: write one first"
                    ),
                }),
            }
        }
        Ok((new, out))
    }
}

impl Old {
    fn as_step(&self) -> OldStep<'_> {
        let writes = self.task.planned.as_ref().map(|planned| planned.places.as_slice()).unwrap_or_default();
        OldStep { title: &self.task.title, writes }
    }
}

impl PlanNow {
    /// The questions without whose answer this step does not begin.
    fn needs(&self, at: usize) -> Vec<String> {
        self.read.steps[at].needs.iter().map(|at| self.read.questions[*at].text.clone()).collect()
    }

    fn step(&self, at: usize, is_new: impl Fn(&Key) -> bool) -> PlanStep {
        let step = &self.read.steps[at];
        let from_one = |all: &[usize]| all.iter().map(|at| at + 1).collect();
        let was = self.same[at].map(|old| &self.olds[old]);
        let was = was.map(|old| old.said.as_ref().map_or(&old.task.title, |said| &said.title));
        PlanStep {
            name: self.names[at].clone(),
            title: step.title.clone(),
            says: step.says.clone(),
            who: step.who.clone(),
            writes: step
                .writes
                .iter()
                .map(|key| PlanPlace { key: key.clone(), is_new: is_new(key), proposed: step.has_no_place })
                .collect(),
            after: from_one(&step.after),
            needs: from_one(&step.needs),
            not_by: from_one(&step.not_by),
            was: was.filter(|was| **was != step.title).cloned(),
            will: self.will[at],
        }
    }

    fn questions(&self, answers: &[PlanAnswer]) -> Vec<PlanQuestion> {
        let steps = || self.read.steps.iter().enumerate();
        let one = |(at, question): (usize, &factkeep_core::PlannedQuestion)| PlanQuestion {
            number: at + 1,
            text: question.text.clone(),
            choices: question.choices.clone(),
            holds: steps().filter(|(_, step)| step.needs.contains(&at)).map(|(step, _)| step + 1).collect(),
            answer: answers.iter().find(|one| same_plan_words(&one.question, &question.text)).cloned(),
        };
        self.read.questions.iter().enumerate().map(one).collect()
    }
}

/// Whom a message is for, if it begins with a name, and the words after that.
fn for_whom(text: &str) -> Result<(Option<Key>, &str), Error> {
    let Some(rest) = text.trim_start().strip_prefix('@') else { return Ok((None, text)) };
    let end = rest.find(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '_'))).unwrap_or(rest.len());
    let (name, rest) = rest.split_at(end);
    let agent = Key::parse(&format!("agents/{}", name.to_lowercase())).map_err(|_| {
        Error::Invalid("the message begins with `@` and no name: name an agent, or leave the sign out".into())
    })?;
    Ok((Some(agent), rest.trim_start_matches([',', ':', '.', ' '])))
}

fn a_page(title: &str, text: &str) -> Fact {
    let page = Artifact {
        title: title.to_owned(),
        body: Body::Markdown(text.to_owned()),
        cites: Vec::new(),
        from_file: None,
        trashed: false,
        asks: None,
    };
    Fact::new(page.to_value(), Kind::Asserted, Status::Proposed)
}

/// These lines as boxes, none ticked.
fn boxes<'a>(lines: impl Iterator<Item = &'a str>) -> String {
    let one = |line: &str| format!("- [ ] {}\n", line.split_whitespace().collect::<Vec<_>>().join(" "));
    lines.map(one).collect()
}

/// The nearest place that holds all of these, whose rules count for the work. None if they have nothing in common.
fn above(places: &[Key]) -> Option<Key> {
    let mut at = places.first()?.clone();
    while !places.iter().all(|place| place.is_within(&at)) {
        at = Key::parse(at.as_str().rsplit_once('/')?.0).ok()?;
    }
    Some(at)
}

fn joined<T: AsRef<str>>(parts: impl IntoIterator<Item = T>) -> String {
    let parts: Vec<T> = parts.into_iter().collect();
    let parts = parts.iter().map(|part| part.as_ref().trim()).filter(|part| !part.is_empty());
    the_end(parts.collect::<Vec<_>>().join("\n\n"))
}

/// Several parts of one commit can expect the same.
fn once(mut expected: Vec<Expected>) -> Vec<Expected> {
    let mut known = Vec::new();
    expected.retain(|one| {
        let is_first = !known.contains(one);
        if is_first {
            known.push(one.clone());
        }
        is_first
    });
    expected
}

fn no_plan(job: &Key) -> Error {
    Error::Invalid(format!("`{job}` has no plan yet: wait until its agent hands one in"))
}

fn not_over(key: &Key, task: &Task) -> Result<(), Error> {
    if is_over(&task.state) {
        return Err(Error::Invalid(format!("`{key}` is over: give a new job instead")));
    }
    Ok(())
}

/// Lets whoever holds this go on, and tells them that a person changed it since.
fn words_changed(task: &mut Task, version: Version) {
    keep_the_claim(task, version);
    if let State::Claimed(claim) = &mut task.state {
        claim.words = claim.words.or(Some(version));
    }
}

fn answered<'a>(needs: &[String], answers: &'a [PlanAnswer]) -> impl Iterator<Item = &'a PlanAnswer> {
    answers.iter().filter(move |one| needs.iter().any(|need| same_plan_words(need, &one.question)))
}

fn as_note(one: &PlanAnswer) -> String {
    let between = if one.answer.contains('\n') { "\n" } else { " " };
    format!("{}\n{} answered:{between}{}", one.question, called(&one.by), one.answer)
}

/// Lets a task wait while one of its questions has no answer. One that someone works on goes on, and one that waits for
/// something else still does.
fn waits_or_goes_on(task: &mut Task, needs: &[String], answers: &[PlanAnswer]) {
    let is_answered = |need: &String| answers.iter().any(|one| same_plan_words(need, &one.question));
    let open: Vec<&str> = needs.iter().filter(|need| !is_answered(need)).map(String::as_str).collect();
    let for_answers = matches!(&task.state, State::Waiting(why) if why.starts_with(NEEDS_ANSWER));
    if task.state != State::Open && !for_answers {
        return;
    }
    task.state = if open.is_empty() {
        State::Open
    } else {
        State::Waiting(format!("{NEEDS_ANSWER}{}", open.join(" ")))
    };
}

fn said(read: &PlanRead, at: usize, names: &[String]) -> Said {
    let step = &read.steps[at];
    let others = |all: &[usize]| all.iter().map(|at| names[*at].clone()).collect();
    Said {
        title: step.title.clone(),
        says: step.says.clone(),
        who: step.who.clone(),
        writes: step.writes.iter().cloned().collect(),
        after: others(&step.after),
        needs: step.needs.iter().map(|at| read.questions[*at].text.clone()).collect(),
        not_by: others(&step.not_by),
    }
}

/// The tasks in the order of the plan that they come from, each with what that said about it.
fn in_order(then: &PlanRead, olds: Vec<Old>) -> Vec<Old> {
    let same = same_steps(&then.steps, &olds.iter().map(Old::as_step).collect::<Vec<_>>());
    let name = |old: &Option<usize>| old.map(|old| olds[old].name.clone()).unwrap_or_default();
    let names: Vec<String> = same.iter().map(name).collect();
    let mut left: Vec<Option<Old>> = olds.into_iter().map(Some).collect();
    let mut all = Vec::new();
    for (at, old) in same.iter().enumerate() {
        if let Some(old) = old.and_then(|old| left[old].take()) {
            all.push(Old { said: Some(said(then, at, &names)), ..old });
        }
    }
    all.extend(left.into_iter().flatten());
    all
}

/// What each step is known by: the name that its task has, or a new one that no task had.
fn names(read: &PlanRead, same: &[Option<usize>], olds: &[Old]) -> Vec<String> {
    let mut taken: BTreeSet<String> = olds.iter().map(|old| old.name.clone()).collect();
    let one = |(step, old): (&factkeep_core::PlannedStep, &Option<usize>)| {
        if let Some(old) = old {
            return olds[*old].name.clone();
        }
        let short: String = name_for(&step.title).chars().take(LONGEST_STEP).collect();
        let short = short.trim_end_matches('-');
        let mut name = short.to_owned();
        for number in 2.. {
            if taken.insert(name.clone()) {
                break;
            }
            name = format!("{short}-{number}");
        }
        name
    };
    read.steps.iter().zip(same).map(one).collect()
}

/// What a yes is about: the version, and how it was read. What the tasks did since is not in it.
fn seal(page: &Record, read: &PlanRead, agents: &[Dependency]) -> String {
    let steps = read.steps.iter().map(|step| {
        json!([step.title, step.says, step.who, step.writes, step.after, step.needs, step.not_by])
    });
    let questions = read.questions.iter().map(|question| &question.text);
    let all = json!([
        page.key,
        page.version,
        steps.collect::<Vec<_>>(),
        questions.collect::<Vec<_>>(),
        read.done_when,
        agents
    ]);
    Sha256::digest(all.to_string().as_bytes()).iter().take(16).map(|byte| format!("{byte:02x}")).collect()
}
