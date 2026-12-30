//! Making tasks: one, a sequence or a fan-out.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Dependency, Expected, Input, Key, MAX_KEY, Planned, State, StepOf, Store, Task, Timestamp, Tips, Wanted,
    Write,
};
use factkeep_core::{Brake, HOW_WE_WORK, MOST_ASKED, MOST_DEPTH, brake, circle};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::Error;
use crate::briefing::{asks_for_nothing, only_suggests};
use crate::index::{BriefPart, below, is_below};
use crate::shapes::{Assign, Assigned, BoardLine, Held, NewTask, Who};
use crate::team::{ROUNDS, Team, is_ours};

const LONGEST_NAME: usize = 60;
const LONGEST_TITLE: usize = 200;
/// The longest goal, note, question, answer or reason, in characters.
pub(crate) const LONGEST_TEXT: usize = 20_000;
const MOST_INPUTS: usize = 100;
const MOST_LOCKS: usize = 50;
const MOST_RESULTS: usize = 100;
/// How many unfinished tasks one agent may have asked for.
const MOST_UNFINISHED: usize = 1_000;

/// Tasks that are ready to be written.
#[derive(Default)]
pub(crate) struct Making {
    /// Their keys in the order asked, also of those that exist.
    pub keys: Vec<Key>,
    /// Those that exist.
    pub known: Vec<Key>,
    pub writes: Vec<Write>,
    pub expected: Vec<Expected>,
}

/// The task that new ones follow from.
#[derive(Clone)]
pub(crate) struct Origin {
    /// Not known if the agent does not say it. A guess would look like the truth.
    pub key: Option<Key>,
    pub depth: u32,
    /// How many it asked for before.
    pub asked: u32,
    /// The step of a run that they become a part of.
    pub step: Option<StepOf>,
    /// The step of a plan that they become a part of. They get no more than it has.
    pub planned: Option<Planned>,
}

/// The same step for a task that its work asks for.
fn part_of(step: &StepOf) -> StepOf {
    let StepOf { run, name, not_by, to, .. } = step.clone();
    let (reads, gives, stays, earlier) = Default::default();
    StepOf {
        run,
        name,
        part: true,
        reads,
        gives,
        needs_yes: false,
        not_by,
        stays,
        earlier,
        is_yes: false,
        to,
    }
}

/// How the reason begins of a task that an event makes. Nobody can give such a reason, or they could take the place of
/// a question before its event comes.
const EVENT: &str = "event: [";

/// The reason of a task that an event makes. The parts of it can never run into each other.
pub(crate) fn event_reason(parts: &Value) -> String {
    format!("event: {parts}")
}

impl<S: Store> Team<S> {
    /// Asks for tasks. All are made, or none. Needs `work`.
    pub async fn assign(&self, who: &Who, ask: &Assign) -> Result<Assigned, Error> {
        self.may_work(who, "asking for a task").await?;
        if ask.tasks.is_empty() {
            return Err(Error::Invalid("there is no task in the request: give at least one".into()));
        }
        self.can_do_tasks(ask.tasks.iter().filter_map(|task| task.agent.as_ref())).await?;
        for page in ask.tasks.iter().filter_map(|task| task.page.as_ref()) {
            self.a_page_for(who, page)?;
        }
        for _ in 0..ROUNDS {
            let mut plan = match &ask.from {
                Some(held) => Some(self.held(who, held).await?),
                None => None,
            };
            if let Some(held) = plan.as_ref().filter(|held| held.task.brief.is_some()) {
                return Err(match self.index().part_of_brief(&held.key) {
                    Some(BriefPart::Suggests) => only_suggests(&held.key),
                    _ => asks_for_nothing(&held.key),
                });
            }
            let parent = plan.as_ref().map(|held| (&held.key, &held.task));
            let making = self.make(who, &ask.tasks, parent).await?;
            let (mut writes, mut expected) = (making.writes, making.expected);
            if writes.is_empty() {
                let existed = self.existing(&making.known).await?;
                return Ok(Assigned { tasks: making.keys, existed, held: ask.from.clone() });
            }
            if let Some(held) = &mut plan {
                held.task.asked += count(writes.len());
                writes.push(Write::new(held.key.clone(), held.task.fact()));
                expected.extend(held.expected());
            }
            if let Some(done) = self.commit(who, writes, expected).await? {
                let claim =
                    |held: Held| Held { claim: done.versions.last().copied().unwrap_or(held.claim), ..held };
                let existed = self.existing(&making.known).await?;
                return Ok(Assigned { tasks: making.keys, existed, held: ask.from.clone().map(claim) });
            }
        }
        Err(Error::Busy)
    }

    /// Plans new tasks. Each call gives other keys, in case someone took one.
    pub(crate) async fn make(
        &self,
        who: &Who,
        new: &[NewTask],
        parent: Option<(&Key, &Task)>,
    ) -> Result<Making, Error> {
        if let Some(task) = new.iter().find(|task| task.reason.as_ref().is_some_and(|why| is_of_event(why))) {
            return Err(Error::Invalid(format!(
                "the reason of `{}` begins with `{EVENT}`, as only those of events do: use other words",
                short(&task.name)
            )));
        }
        if let Some((key, job)) = parent.filter(|_| !new.is_empty()) {
            asks_by_its_plan(key, job)?;
        }
        self.make_as(who, new, parent).await
    }

    /// The same for our own code, which can give the reason of an event.
    pub(crate) async fn make_as(
        &self,
        who: &Who,
        new: &[NewTask],
        parent: Option<(&Key, &Task)>,
    ) -> Result<Making, Error> {
        if new.is_empty() {
            return Ok(Making::default());
        }
        let asked = parent.map_or(0, |(_, task)| task.asked);
        // Before any other work, because a request can be as long as someone likes.
        if new.len() > MOST_ASKED as usize {
            return Err(too_many(asked, new.len()));
        }
        check(new)?;
        if parent.is_none() && !who.chosen {
            self.has_a_place(who, new).await?;
        }
        let origin = match parent {
            Some((key, task)) => {
                let step = task.step.as_ref().map(part_of);
                // A question of the plan held the step itself, and is answered by now.
                let planned = task.planned.clone().map(|planned| Planned { needs: Vec::new(), ..planned });
                Some(Origin { key: Some(key.clone()), depth: task.depth, asked, step, planned })
            }
            None => self.origin(who).await?,
        };
        let scope = parent.and_then(|(_, parent)| parent.scope.as_ref());
        self.make_from(who, new, origin, scope).await
    }

    /// The same for whoever knows what the tasks follow from, such as an event.
    pub(crate) async fn make_from(
        &self,
        who: &Who,
        new: &[NewTask],
        origin: Option<Origin>,
        belongs: Option<&Key>,
    ) -> Result<Making, Error> {
        self.refresh().await?;
        let new = &self.all_led_on(new);
        let now = self.now();
        let keys =
            keys(who, new, origin.as_ref().and_then(|origin| origin.key.as_ref()), now, self.next_request())?;
        let named: BTreeMap<&str, &Key> = new.iter().map(|task| task.name.as_str()).zip(&keys).collect();

        // Everything that the request names must exist.
        let after = |task: &NewTask| -> Result<Vec<Key>, Error> {
            let one = |name: &String| {
                match named.get(name.as_str()) {
                Some(key) => Ok((*key).clone()),
                None => Key::parse(name).ok().filter(|key| is_below(key, Task::SCOPE)).ok_or_else(|| {
                    Error::Invalid(format!(
                        "`{}` comes after `{name}`, which is neither a name in this request nor the key of a task",
                        task.name
                    ))
                }),
            }
            };
            let mut keys = Vec::new();
            for key in task.after.iter().map(one) {
                let key = key?;
                if !keys.contains(&key) {
                    keys.push(key);
                }
            }
            Ok(keys)
        };
        let after = new.iter().map(after).collect::<Result<Vec<_>, _>>()?;
        no_circle(new, &keys, &after)?;
        let inputs = new.iter().flat_map(|task| &task.inputs).map(|input| &input.key);
        let wanted: BTreeSet<Key> =
            keys.iter().chain(after.iter().flatten()).chain(inputs).cloned().collect();
        let known = self.newest(wanted).await?;

        let mut making = Making { keys: keys.clone(), ..Making::default() };
        for (number, ((task, key), after)) in new.iter().zip(&keys).zip(after).enumerate() {
            let state =
                |key: &Key| known.get(key).map(|record| Task::read(&record.fact).map(|task| task.state));
            match state(key) {
                Some(Some(_)) => {
                    making.known.push(key.clone());
                    continue;
                }
                Some(None) => {
                    return Err(Error::Invalid(format!(
                        "`{key}`, which the reason of `{}` leads to, holds something that is no task: a person must \
                         look at it",
                        task.name
                    )));
                }
                None => {}
            }
            // One that this request makes does not exist yet. One that has the same reason does.
            for first in after.iter().filter(|first| !keys.contains(first) || known.contains_key(first)) {
                let state = state(first).flatten();
                let wrong = match state {
                    None => "does not exist",
                    Some(State::Dropped(_)) => "was dropped",
                    Some(_) => continue,
                };
                return Err(Error::Invalid(format!("`{}` comes after `{first}`, which {wrong}", task.name)));
            }
            for Input { key, version, .. } in &task.inputs {
                let newest = known.get(key).map(|record| record.version);
                if newest.is_none() || version.is_some_and(|version| version.0 == 0 || Some(version) > newest)
                {
                    let which = version.map(|version| format!("@{}", version.0)).unwrap_or_default();
                    return Err(Error::Invalid(format!(
                        "the input `{key}{which}` of `{}` does not exist: write it first, or give another",
                        task.name
                    )));
                }
            }
            let input = |input: &Input| Input { newest: false, ..input.clone() };
            // Work that comes from a task belongs where that belongs, unless it says otherwise.
            let scope = task.scope.as_ref().or(belongs);
            let planned = origin.as_ref().and_then(|origin| origin.planned.as_ref());
            let planned = planned.map(|planned| a_part_of(planned, task)).transpose()?;
            if let Some(scope) = scope
                && let Some(Wanted { key, .. }) =
                    task.gives.iter().find(|wanted| !wanted.key.is_within(scope))
            {
                return Err(Error::Invalid(format!(
                    "`{}` must give `{key}`, and it may only write `{scope}` and what is below it: name a result \
                     there, or give the task another scope",
                    task.name
                )));
            }
            let task = Task {
                title: task.title.trim().to_owned(),
                goal: task.goal.clone(),
                agent: task.agent.clone(),
                asked_by: who.name.to_string(),
                asked_at: now,
                number: count(number),
                parent: origin.as_ref().and_then(|origin| origin.key.clone()),
                depth: origin.as_ref().map_or(0, |origin| origin.depth + 1),
                after,
                inputs: task.inputs.iter().map(input).collect(),
                scope: scope.cloned(),
                page: task.page.clone(),
                on_no_page: false,
                own_page: None,
                until: task.until.clone(),
                begun: None,
                changed: None,
                by_words: None,
                brief: None,
                done_when: Vec::new(),
                plan: None,
                needs_yes: task.needs_yes || planned.as_ref().is_some_and(|part| !part.places.is_empty()),
                planned,
                handed: Vec::new(),
                writing: false,
                order: None,
                follows: None,
                seen: Vec::new(),
                questions: Vec::new(),
                applies: Vec::new(),
                tips: Tips { needed: task.needs_tip, ..Tips::default() },
                question: None,
                step: origin.as_ref().and_then(|origin| origin.step.clone()),
                under: None,
                gives: task.gives.clone(),
                given: Vec::new(),
                earlier: Vec::new(),
                drafts: Vec::new(),
                reason: task.reason.clone(),
                locks: task.locks.iter().cloned().collect::<BTreeSet<_>>().into_iter().collect(),
                tries: 0,
                held_by: Vec::new(),
                asked: 0,
                state: State::Open,
                outputs: Vec::new(),
                note: String::new(),
            };
            making.writes.push(Write::new(key.clone(), task.fact()));
            making.expected.push(Expected { key: key.clone(), version: None });
        }
        let more = making.writes.len();
        // Then the depth can come from another program of the same agent.
        let by_name = !who.chosen && origin.as_ref().is_some_and(|origin| origin.key.is_none());
        let (depth, asked) = origin.map_or((0, 0), |origin| (origin.depth, origin.asked));
        match brake(depth, asked, more) {
            None => {}
            Some(Brake::Depth) => {
                let way_out = if by_name {
                    ". If this is other work: all programs of one agent without a name of their own count as one. \
                     Send `X-Factkeep-Instance` with a name that each run chooses once, such as `run-7f3a`"
                } else {
                    ""
                };
                return Err(Error::Invalid(format!(
                    "tasks have asked for each other {MOST_DEPTH} deep: a person must decide whether this goes on. \
                     Ask one with a question about your task{way_out}"
                )));
            }
            Some(Brake::Number) => return Err(too_many(asked, more)),
        }
        // An agent that names no claim is counted here only, because the task it finished counts no more.
        let unfinished = if is_agent(who) && more > 0 {
            self.refresh().await?;
            self.index().unfinished(who.name.as_str())
        } else {
            0
        };
        if unfinished + more > MOST_UNFINISHED {
            return Err(Error::Invalid(format!(
                "one agent may have {MOST_UNFINISHED} unfinished tasks that it asked for, and `{}` has {unfinished}: \
                 wait until some are finished, or let a person ask",
                who.name
            )));
        }
        Ok(making)
    }

    /// The same tasks with each page at its address of now. Whoever asks may know it by an earlier one.
    fn all_led_on(&self, new: &[NewTask]) -> Vec<NewTask> {
        let index = self.index();
        let mut new = new.to_vec();
        for task in &mut new {
            for input in &mut task.inputs {
                input.key = match input.version {
                    Some(version) => index.names.link(&Dependency::new(input.key.clone(), version)).key,
                    None => index.place_now(&input.key),
                };
            }
            let gives = task.gives.iter_mut().map(|wanted| &mut wanted.key);
            gives.chain(&mut task.locks).chain(&mut task.page).for_each(|key| *key = index.place_now(key));
        }
        new
    }

    /// Where the tasks that existed before stand now.
    pub(crate) async fn existing(&self, known: &[Key]) -> Result<Vec<BoardLine>, Error> {
        if known.is_empty() {
            return Ok(Vec::new());
        }
        self.refresh().await?;
        let (now, index) = (self.now(), self.index());
        Ok(known.iter().filter_map(|key| index.line(key, now)).collect())
    }

    /// Refuses a task without a scope from a program that may be working in one. A program that chose a name must name
    /// its claim anyway.
    async fn has_a_place(&self, who: &Who, new: &[NewTask]) -> Result<(), Error> {
        let Some(task) = new.iter().find(|task| task.scope.is_none()).filter(|_| is_agent(who)) else {
            return Ok(());
        };
        self.refresh().await?;
        let grips = self.index().grips(who, self.now());
        match grips.iter().find(|grip| grip.scope.is_some()) {
            None => Ok(()),
            Some(grip) => Err(Error::Invalid(format!(
                "`{}` has no scope, and `{}` holds `{}`, which has one: name that claim if it is yours, or say with \
                 \"scope\" where the new task belongs",
                task.name, who.name, grip.task
            ))),
        }
    }

    /// How deep the tasks of an agent are if it names no claim. Without this, it could always start again at depth 0.
    async fn origin(&self, who: &Who) -> Result<Option<Origin>, Error> {
        if !is_agent(who) {
            return Ok(None);
        }
        self.refresh().await?;
        let (now, index) = (self.now(), self.index());
        if let Some(task) = index.held(&who.name, &who.instance, now).next() {
            return Err(Error::Invalid(format!(
                "you work on `{task}`: name that claim when you ask for tasks, so that everyone can follow them"
            )));
        }
        Ok(index.deepest(who, now).map(|depth| Origin {
            key: None,
            depth,
            asked: 0,
            step: None,
            planned: None,
        }))
    }
}

/// Refuses work that a job asks for beside its plan.
fn asks_by_its_plan(key: &Key, job: &Task) -> Result<(), Error> {
    let plan = job.plan.as_ref().filter(|plan| plan.first || plan.page.is_some());
    match plan {
        None => Ok(()),
        Some(_) => Err(Error::Invalid(format!(
            "the tasks of `{key}` come from its plan, which a person approves: hand in a plan with these steps, or a new \
             version of it"
        ))),
    }
}

/// What a task may do that the work on a step of a plan asks for. It lies inside the places of that step.
fn a_part_of(planned: &Planned, task: &NewTask) -> Result<Planned, Error> {
    let Some(scope) = &task.scope else { return Ok(planned.clone()) };
    if !planned.places.iter().any(|place| scope.is_within(place)) {
        return Err(Error::Invalid(format!(
            "`{}` has the scope `{scope}`, and {}",
            task.name,
            only_as_planned(planned)
        )));
    }
    Ok(Planned { places: vec![scope.clone()], ..planned.clone() })
}

/// Where a step of a plan may write, and what to do if that is not enough.
pub(crate) fn only_as_planned(planned: &Planned) -> String {
    let places: Vec<_> = planned.places.iter().map(|place| format!("`{place}`")).collect();
    let places = match places.as_slice() {
        [] => "nothing".into(),
        places => format!("only {} and what is below", places.join(", ")),
    };
    format!(
        "the plan that a person approved lets this step write {places}. If more is needed, ask a person with a question \
         about your task, so that the plan can be changed"
    )
}

fn too_many(asked: u32, more: usize) -> Error {
    let left = MOST_ASKED.saturating_sub(asked);
    Error::Invalid(format!(
        "one task or request may ask for at most {MOST_ASKED} others, and this asks for {more}: it can ask for {left} \
         more. Make larger tasks, or let a person decide"
    ))
}

/// A title as it is stored.
pub(crate) fn a_title(title: &str) -> Result<String, Error> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > LONGEST_TITLE || title.chars().any(char::is_control) {
        return Err(Error::Invalid(format!("a title is one line of 1 to {LONGEST_TITLE} characters")));
    }
    Ok(title.to_owned())
}

/// The end of a day that a person named.
pub(crate) fn a_day(day: &str) -> Result<Timestamp, Error> {
    Timestamp::end_of_day(day, 0)
        .map_err(|_| Error::Invalid(format!("`{}` is no day: write it like `2026-12-31`", short(day))))
}

/// Refuses a name that is neither that of an agent nor that of a person.
pub(crate) fn for_someone(name: &Key) -> Result<(), Error> {
    if is_below(name, "agents") || is_below(name, "people") {
        return Ok(());
    }
    Err(Error::Invalid(format!(
        "`{name}` cannot do a task: name an agent such as `agents/writer`, or a person"
    )))
}

/// Refuses a text that would slow down everyone who lists tasks.
pub(crate) fn too_long(text: &str, what: &str) -> Result<(), Error> {
    // A character has at least one byte, so most texts need no counting.
    if text.len() <= LONGEST_TEXT || text.chars().count() <= LONGEST_TEXT {
        return Ok(());
    }
    Err(Error::Invalid(format!(
        "{what} has more than {LONGEST_TEXT} characters: push it as an artifact, and name that here"
    )))
}

pub(crate) fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

/// Whether the name on the key is that of an agent.
pub(crate) fn is_agent(who: &Who) -> bool {
    is_below(&who.name, "agents")
}

fn is_of_event(reason: &str) -> bool {
    reason.trim_start().starts_with(EVENT)
}

/// The nearest name that a task can have. The list of tools shows no example, so an agent learns from this one.
fn a_right_name(wrong: &str) -> String {
    let lower = wrong.to_lowercase();
    let words = lower.split(|c: char| !c.is_ascii_lowercase() && !c.is_ascii_digit());
    let name = words.filter(|word| !word.is_empty()).collect::<Vec<_>>().join("-");
    let name = name.chars().take(LONGEST_NAME).collect::<String>();
    match name.trim_end_matches('-') {
        "" => "check-may".into(),
        name => name.into(),
    }
}

/// Gives each task its key: from its reason, or else from the day, the request and its name.
fn keys(
    who: &Who,
    new: &[NewTask],
    parent: Option<&Key>,
    now: Timestamp,
    number: u64,
) -> Result<Vec<Key>, Error> {
    let names = new.iter().map(|task| task.name.as_str()).collect::<Vec<_>>().join(",");
    // With the parent in it, a task never gets the key of the one that asks for it.
    let parent = parent.map(Key::as_str).unwrap_or_default();
    let (name, instance, now_millis) = (&who.name, &who.instance, now.as_millis());
    let request = hash(&format!("{name}\n{instance}\n{now_millis}\n{number}\n{parent}\n{names}"));
    let day = now.to_string().chars().take(10).collect::<String>();
    let mut keys = Vec::with_capacity(new.len());
    for task in new {
        let letters = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
        let fits = task.name.starts_with(letters)
            && task.name.len() <= LONGEST_NAME
            && task.name.chars().all(|c| letters(c) || c == '-');
        if !fits {
            return Err(Error::Invalid(format!(
                "`{}` cannot be the name of a task: use 1 to {LONGEST_NAME} of a-z, 0-9 and `-`, such as `{}`",
                short(&task.name),
                a_right_name(&task.name)
            )));
        }
        let key = match task.reason.as_deref().map(str::trim) {
            Some("") => {
                return Err(Error::Invalid(format!("the reason of `{}` is empty: leave it out", task.name)));
            }
            Some(reason) => key_of_reason(reason),
            None => below(Task::SCOPE, &format!("{day}-{request}/{}", task.name)),
        };
        if keys.contains(&key) {
            return Err(Error::Invalid(format!(
                "the name or the reason of `{}` is there twice: each task needs its own",
                task.name
            )));
        }
        keys.push(key);
    }
    Ok(keys)
}

/// The key of the task with this reason.
pub(crate) fn key_of_reason(reason: &str) -> Key {
    below(Task::SCOPE, &format!("{}{}", slug(reason), hash(reason)))
}

/// The first words of a reason, so that a person can recognise the key.
fn slug(reason: &str) -> String {
    let words = reason.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty());
    let mut slug = String::new();
    for word in words.take_while(|word| word.len() <= 20).take(4) {
        slug.push_str(&word.to_ascii_lowercase());
        slug.push('-');
    }
    slug
}

fn hash(text: &str) -> String {
    Sha256::digest(text.as_bytes()).iter().take(6).map(|byte| format!("{byte:02x}")).collect()
}

/// Checks what can be checked without the store.
fn check(new: &[NewTask]) -> Result<(), Error> {
    for task in new {
        let wrong = |what: String| Err(Error::Invalid(format!("the task `{}` {what}", short(&task.name))));
        if a_title(&task.title).is_err() {
            return wrong(format!("needs a title: one line of 1 to {LONGEST_TITLE} characters"));
        }
        if let Some(day) = &task.until {
            a_day(day)?;
        }
        if task.goal.trim().is_empty() {
            return wrong("needs a goal: say what to do and what done looks like".into());
        }
        too_long(&task.goal, &format!("the goal of `{}`", short(&task.name)))?;
        too_long(
            task.reason.as_deref().unwrap_or_default(),
            &format!("the reason of `{}`", short(&task.name)),
        )?;
        for (what, has, most) in [
            ("inputs", task.inputs.len(), MOST_INPUTS),
            ("locks", task.locks.len(), MOST_LOCKS),
            ("results", task.gives.len(), MOST_RESULTS),
            ("tasks before it", task.after.len(), MOST_ASKED as usize),
        ] {
            if has > most {
                return wrong(format!(
                    "has {has} {what}, and at most {most} are allowed: split it into several"
                ));
            }
        }
        if let Some(scope) = &task.scope {
            if is_ours(scope) {
                return wrong(format!("has the scope `{scope}`: what is below `sys/` belongs to Factkeep"));
            }
            if scope.as_str().len() + 1 + HOW_WE_WORK.len() > MAX_KEY {
                return wrong(format!(
                    "has the scope `{}…`, which is too long: name one above",
                    short(scope.as_str())
                ));
            }
        }
        let named = task.agent.iter().chain(&task.locks).chain(task.inputs.iter().map(|input| &input.key));
        let named = named.chain(task.gives.iter().map(|wanted| &wanted.key));
        let mut named = named.map(Key::as_str).chain(task.after.iter().map(String::as_str));
        if let Some(long) = named.find(|name| name.len() > MAX_KEY) {
            let start = short(long);
            return wrong(format!("names `{start}…`, and a key has at most {MAX_KEY} characters"));
        }
        if let Some(agent) = &task.agent
            && !is_below(agent, "agents")
            && !is_below(agent, "people")
        {
            return wrong(format!("is for `{agent}`: name an agent such as `agents/writer`, or a person"));
        }
        if let Some(key) =
            task.locks.iter().chain(task.inputs.iter().map(|input| &input.key)).find(|key| is_ours(key))
        {
            return wrong(format!("names `{key}`: what is below `sys/` cannot be an input or a lock"));
        }
        let mut results = BTreeSet::new();
        for Wanted { key, form } in &task.gives {
            if is_ours(key) {
                return wrong(format!("must give `{key}`: what is below `sys/` is no result"));
            }
            if !results.insert(key) {
                return wrong(format!("must give `{key}` twice: keep one"));
            }
            too_long(form, &format!("the form of `{key}`"))?;
        }
        let mut inputs = BTreeSet::new();
        if let Some(twice) = task.inputs.iter().find(|input| !inputs.insert(&input.key)) {
            return wrong(format!("has the input `{}` twice: keep one", twice.key));
        }
    }
    Ok(())
}

/// The start of a name that may be far too long.
fn short(name: &str) -> String {
    name.chars().take(LONGEST_NAME).collect()
}

/// Refuses tasks that wait for each other. A task can be named by its full key too, if its reason gives the key.
fn no_circle(new: &[NewTask], keys: &[Key], after: &[Vec<Key>]) -> Result<(), Error> {
    let names: BTreeMap<&str, &str> =
        keys.iter().map(Key::as_str).zip(new.iter().map(|task| task.name.as_str())).collect();
    let after = keys.iter().zip(after).map(|(key, after)| {
        let known = after.iter().map(Key::as_str).filter(|key| names.contains_key(key));
        (key.as_str(), known.collect())
    });
    let Some(circle) = circle(&after.collect()) else { return Ok(()) };
    let names: Vec<_> =
        circle.iter().filter_map(|key| names.get(key)).map(|name| format!("`{name}`")).collect();
    Err(Error::Invalid(format!(
        "{} wait for each other in a circle, so none could ever start: take one `after` away",
        names.join(", ")
    )))
}
