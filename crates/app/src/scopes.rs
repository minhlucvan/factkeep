//! Keeps an agent in the scope of the tasks it holds, where no server does.

use factkeep_contract::{
    At, Author, Expected, Key, Page, Record, State, Store, StoreError, Task, Timestamp, Version,
};
use factkeep_core::{holds, outside};

use crate::Error;

/// How many tasks are read at once.
const PART: usize = 1_000;

/// A task that someone holds, as far as it says where they may write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grip {
    /// The task.
    pub task: Key,
    /// The version that says so.
    pub version: Version,
    /// Its scope, or `None` if it has none.
    pub scope: Option<Key>,
}

/// Refuses if one of the keys is in the scope of no task that is held. Else gives what the commit must expect, so that
/// a claim cannot end in between and still have let something through.
///
/// Whoever holds nothing, or a task without a scope, may write anywhere.
pub fn in_scope(keys: &[Key], held: &[Grip]) -> Result<Vec<Expected>, Error> {
    let scopes: Vec<Key> = held.iter().filter_map(|grip| grip.scope.clone()).collect();
    if scopes.is_empty() {
        return Ok(Vec::new());
    }
    let expect = |grip: &Grip| Expected { key: grip.task.clone(), version: Some(grip.version) };
    if let Some(free) = held.iter().find(|grip| grip.scope.is_none()) {
        return Ok(vec![expect(free)]);
    }
    if let Some(key) = outside(keys, &scopes) {
        return Err(Error::OutsideScope { key: key.clone(), scopes });
    }
    let used =
        |grip: &&Grip| grip.scope.as_ref().is_some_and(|scope| keys.iter().any(|key| key.is_within(scope)));
    Ok(held.iter().filter(used).map(expect).collect())
}

/// The name under which an author works on tasks in a store without a server, such as `agents/researcher`. `None` if
/// there is no author, or if no key can be made of the name.
pub fn worker(author: &Author) -> Option<Key> {
    let (place, name) = match (&author.agent, &author.person) {
        (Some(agent), _) => ("agents", agent),
        (None, Some(person)) => ("people", person),
        (None, None) => return None,
    };
    let letters =
        |c: char| if c.is_ascii_alphanumeric() || "._/".contains(c) { c.to_ascii_lowercase() } else { '-' };
    let plain: String = name.chars().map(letters).collect();
    let plain = plain.strip_prefix(&format!("{place}/")).unwrap_or(&plain).trim_matches('-');
    Key::parse(&format!("{place}/{plain}")).ok()
}

/// Those that can be read. A task that nobody can read is held by nobody, and must not stop every other write.
async fn readable<S: Store>(store: &S, keys: &[Key]) -> Result<Vec<Record>, Error> {
    let mut keys = keys.to_vec();
    loop {
        match store.get_many(&keys, At::Latest).await {
            Err(StoreError::Unreadable(bad)) if bad.iter().any(|one| keys.contains(&one.key)) => {
                keys.retain(|key| !bad.iter().any(|one| one.key == *key));
            }
            found => return Ok(found?.into_iter().flatten().collect()),
        }
    }
}

/// The tasks that this copy of an agent holds now. It reads every task, so it is for a store without a server.
pub(crate) async fn held_here<S: Store>(
    store: &S,
    by: &Author,
    instance: &str,
    now: Timestamp,
) -> Result<Vec<Grip>, Error> {
    let Some(name) = worker(by).filter(|_| by.agent.is_some()) else { return Ok(Vec::new()) };
    let place = Key::parse(Task::SCOPE).map_err(|error| Error::Invalid(error.to_string()))?;
    let (mut held, mut after) = (Vec::new(), None);
    loop {
        let keys = store.scan(Some(&place), Page { after, limit: PART }, At::Latest).await?;
        for record in readable(store, &keys).await? {
            let Some(task) = Task::read(&record.fact) else { continue };
            let State::Claimed(claim) = &task.state else { continue };
            if claim.by == name.as_str() && claim.instance == instance && holds(claim.until, now) {
                held.push(Grip { task: record.key, version: record.version, scope: task.scope });
            }
        }
        if keys.len() < PART {
            return Ok(held);
        }
        after = keys.last().cloned();
    }
}
