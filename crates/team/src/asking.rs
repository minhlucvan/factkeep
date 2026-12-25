//! Making tasks: one, a sequence or a fan-out.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Expected, Input, Key, State, Store, Task, Timestamp, Write};
use factkeep_core::{Brake, MOST_ASKED, MOST_DEPTH, brake, circle};
use sha2::{Digest, Sha256};

use crate::Error;
use crate::index::{below, is_below};
use crate::shapes::{Assign, Assigned, Held, NewTask, Who};
use crate::team::{ROUNDS, Team, is_ours};

const LONGEST_NAME: usize = 60;
const LONGEST_TITLE: usize = 200;

/// Tasks that are ready to be written.
#[derive(Default)]
pub(crate) struct Making {
    /// Their keys in the order asked, also of those that exist.
    pub keys: Vec<Key>,
    pub writes: Vec<Write>,
    pub expected: Vec<Expected>,
}

impl<S: Store> Team<S> {
    /// Asks for tasks. All are made, or none. Needs `work`.
    pub async fn assign(&self, who: &Who, ask: &Assign) -> Result<Assigned, Error> {
        self.may_work(who, "asking for a task")?;
        if ask.tasks.is_empty() {
            return Err(Error::Invalid("there is no task in the request: give at least one".into()));
        }
        for _ in 0..ROUNDS {
            let mut plan = match &ask.from {
                Some(held) => Some(self.held(who, held).await?),
                None => None,
            };
            let parent = plan.as_ref().map(|held| (&held.key, &held.task));
            let making = self.make(who, &ask.tasks, parent).await?;
            let (mut writes, mut expected) = (making.writes, making.expected);
            if writes.is_empty() {
                return Ok(Assigned { tasks: making.keys, held: ask.from.clone() });
            }
            if let Some(held) = &mut plan {
                held.task.asked += count(writes.len());
                writes.push(Write { key: held.key.clone(), fact: held.task.fact() });
                expected.extend(held.expected());
            }
            if let Some(done) = self.commit(who, writes, expected).await? {
                let claim =
                    |held: Held| Held { claim: done.versions.last().copied().unwrap_or(held.claim), ..held };
                return Ok(Assigned { tasks: making.keys, held: ask.from.clone().map(claim) });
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
        if new.is_empty() {
            return Ok(Making::default());
        }
        self.name_the_parent(who, parent.is_some()).await?;
        let (depth, asked) = parent.map_or((0, 0), |(_, task)| (task.depth, task.asked));
        let now = self.now();
        let keys = keys(who, new, parent.map(|(key, _)| key), now, self.next_request())?;
        let named: BTreeMap<&str, &Key> = new.iter().map(|task| task.name.as_str()).zip(&keys).collect();
        check(new, &named)?;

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
        let inputs = new.iter().flat_map(|task| &task.inputs).map(|input| &input.key);
        let wanted: BTreeSet<Key> =
            keys.iter().chain(after.iter().flatten()).chain(inputs).cloned().collect();
        let known = self.newest(wanted).await?;

        let mut making = Making { keys: keys.clone(), ..Making::default() };
        for ((task, key), after) in new.iter().zip(&keys).zip(after) {
            if task.reason.is_some() && known.contains_key(key) {
                continue;
            }
            for first in after.iter().filter(|first| !keys.contains(first)) {
                let state =
                    known.get(first).and_then(|record| Task::read(&record.fact)).map(|task| task.state);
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
            let task = Task {
                title: task.title.trim().to_owned(),
                goal: task.goal.clone(),
                agent: task.agent.clone(),
                asked_by: who.name.to_string(),
                asked_at: now,
                parent: parent.map(|(key, _)| key.clone()),
                depth: parent.map_or(0, |_| depth + 1),
                after,
                inputs: task.inputs.iter().map(input).collect(),
                reason: task.reason.clone(),
                locks: task.locks.iter().cloned().collect::<BTreeSet<_>>().into_iter().collect(),
                tries: 0,
                asked: 0,
                state: State::Open,
                outputs: Vec::new(),
                note: String::new(),
            };
            making.writes.push(Write { key: key.clone(), fact: task.fact() });
            making.expected.push(Expected { key: key.clone(), version: None });
        }
        match brake(depth, asked, making.writes.len()) {
            None => Ok(making),
            Some(Brake::Depth) => Err(Error::Invalid(format!(
                "tasks have asked for each other {MOST_DEPTH} deep: a person must decide whether this goes on. \
                 Ask one with a question about your task"
            ))),
            Some(Brake::Number) => Err(Error::Invalid(format!(
                "one task may ask for at most {MOST_ASKED} others, and this makes {}: make larger tasks, or let a \
                 person decide",
                asked as usize + making.writes.len()
            ))),
        }
    }

    /// Without this, an agent could ask for tasks from its work and always start again at depth 0.
    async fn name_the_parent(&self, who: &Who, named: bool) -> Result<(), Error> {
        if named || !is_agent(who) {
            return Ok(());
        }
        self.refresh().await?;
        let held = self.index().held(&who.name, &who.instance, self.now()).next().cloned();
        match held {
            Some(task) => Err(Error::Invalid(format!(
                "you work on `{task}`: name that claim when you ask for tasks, so that everyone can follow them"
            ))),
            None => Ok(()),
        }
    }
}

pub(crate) fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

/// Whether the name on the key is that of an agent.
pub(crate) fn is_agent(who: &Who) -> bool {
    who.name.as_str() == "agents" || is_below(&who.name, "agents")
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
                "`{}` cannot be the name of a task: use 1 to {LONGEST_NAME} of a-z, 0-9 and `-`",
                task.name
            )));
        }
        let key = match task.reason.as_deref().map(str::trim) {
            Some("") => {
                return Err(Error::Invalid(format!("the reason of `{}` is empty: leave it out", task.name)));
            }
            Some(reason) => below(Task::SCOPE, &format!("{}{}", slug(reason), hash(reason))),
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
fn check(new: &[NewTask], named: &BTreeMap<&str, &Key>) -> Result<(), Error> {
    for task in new {
        let wrong = |what: String| Err(Error::Invalid(format!("the task `{}` {what}", task.name)));
        let title = task.title.trim();
        if title.is_empty() || title.chars().count() > LONGEST_TITLE || title.chars().any(char::is_control) {
            return wrong(format!("needs a title: one line of 1 to {LONGEST_TITLE} characters"));
        }
        if task.goal.trim().is_empty() {
            return wrong("needs a goal: say what to do and what done looks like".into());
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
        let mut inputs = BTreeSet::new();
        if let Some(twice) = task.inputs.iter().find(|input| !inputs.insert(&input.key)) {
            return wrong(format!("has the input `{}` twice: keep one", twice.key));
        }
    }
    let after = new.iter().map(|task| {
        let known = task.after.iter().map(String::as_str).filter(|name| named.contains_key(name));
        (task.name.as_str(), known.collect())
    });
    match circle(&after.collect()) {
        Some(circle) => {
            let names: Vec<_> = circle.iter().map(|name| format!("`{name}`")).collect();
            Err(Error::Invalid(format!(
                "{} wait for each other in a circle, so none could ever start: take one `after` away",
                names.join(", ")
            )))
        }
        None => Ok(()),
    }
}
