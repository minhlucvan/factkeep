//! When a task may be claimed, what it works from, and when it must stop for a person.

use std::collections::BTreeMap;

use factkeep_contract::{Dependency, Input, Key, Lock, State, Timestamp, Version};

/// After so many claims without a result, a task waits for a person.
pub const MOST_TRIES: u32 = 3;
/// So many tasks above it may a task have that asked for each other.
pub const MOST_DEPTH: u32 = 10;
/// So many others may one task ask for.
pub const MOST_ASKED: u32 = 200;

/// So long may a claim last, in minutes.
pub const LONGEST_CLAIM: u32 = 240;
/// So many minutes may the clocks of two computers differ.
const CLOCKS_DIFFER: u32 = 5;

/// Whether a claim or a lock that ends at this time still holds.
///
/// One that would end much later than any claim can was made while a clock was wrong. It counts as ended, or it would
/// keep everyone out for as long as the clock was wrong.
pub fn holds(until: Timestamp, now: Timestamp) -> bool {
    let left = until.as_millis().saturating_sub(now.as_millis());
    0 < left && left <= i64::from(LONGEST_CLAIM + CLOCKS_DIFFER) * 60_000
}

/// Whose turn it is with a task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Turn {
    /// Anyone it is for may claim it.
    Ready,
    /// These tasks come first, or hold one of its locks.
    Blocked(Vec<Key>),
    /// Someone works on it.
    Held,
    /// A person must say how it goes on, for this reason.
    Person(String),
    /// It is finished or dropped.
    Over,
}

/// Why nobody claims a task any more that was claimed so often.
pub fn gave_up(tries: u32) -> String {
    format!("it was claimed {tries} times without a result")
}

/// Works out whose turn it is.
///
/// `before` holds each task that comes first with its state, or `None` if it does not exist. `locks` holds what is
/// stored for each key that the task wants to lock.
pub fn turn<'a>(
    task: &Key,
    state: &State,
    tries: u32,
    before: impl IntoIterator<Item = (&'a Key, Option<&'a State>)>,
    locks: impl IntoIterator<Item = Option<&'a Lock>>,
    now: Timestamp,
) -> Turn {
    match state {
        State::Done | State::Dropped(_) => return Turn::Over,
        State::Waiting(why) => return Turn::Person(why.clone()),
        State::Claimed(claim) if holds(claim.until, now) => return Turn::Held,
        State::Open | State::Claimed(_) => {}
    }
    let mut first = Vec::new();
    for (key, state) in before {
        match state {
            Some(State::Done) => {}
            Some(State::Dropped(_)) => {
                return Turn::Person(format!("`{key}`, which comes first, was dropped"));
            }
            None => return Turn::Person(format!("`{key}`, which comes first, does not exist")),
            Some(_) => first.push(key.clone()),
        }
    }
    if tries >= MOST_TRIES {
        return Turn::Person(gave_up(tries));
    }
    for holder in locks.into_iter().flatten().filter(|lock| holds(lock.until, now)) {
        if let Some(other) = holder.task.as_ref().filter(|other| *other != task && !first.contains(other)) {
            first.push(other.clone());
        }
    }
    if first.is_empty() { Turn::Ready } else { Turn::Blocked(first) }
}

/// Finds names that come after each other in a circle, in the order in which they wait. `after` holds what each
/// name comes after. Names that are not in it are ignored.
pub fn circle<'a>(after: &BTreeMap<&'a str, Vec<&'a str>>) -> Option<Vec<&'a str>> {
    let mut left = after.clone();
    loop {
        let free: Vec<_> = left
            .iter()
            .filter(|(_, before)| !before.iter().any(|name| left.contains_key(name)))
            .map(|(name, _)| *name)
            .collect();
        if free.is_empty() {
            break;
        }
        left.retain(|name, _| !free.contains(name));
    }
    // Everything left waits for something left, so following that always comes back to a name it has seen.
    let mut path = vec![*left.keys().next()?];
    loop {
        let next = left.get(path.last()?)?.iter().find(|name| left.contains_key(*name))?;
        if let Some(start) = path.iter().position(|name| name == next) {
            return Some(path.split_off(start));
        }
        path.push(next);
    }
}

/// The exact inputs of a claim: those that were asked for, then what the tasks before gave.
///
/// An input without a fixed version takes what a task before gave, or else the newest version. If two tasks gave
/// one key, the newer version counts. An input that is missing in `newest` is left out.
pub fn inputs(asked: &[Input], given: &[Dependency], newest: &BTreeMap<Key, Version>) -> Vec<Input> {
    let mut outputs: BTreeMap<&Key, Version> = BTreeMap::new();
    for output in given {
        let version = outputs.entry(&output.key).or_insert(output.version);
        *version = output.version.max(*version);
    }
    let fixed = |input: &Input| {
        if input.version.is_some() && !input.newest {
            return Some(input.clone());
        }
        let version = outputs.get(&input.key).or_else(|| newest.get(&input.key)).copied()?;
        Some(Input { version: Some(version), newest: true, ..input.clone() })
    };
    let mut all: Vec<Input> = asked.iter().filter_map(fixed).collect();
    for (key, version) in outputs {
        if !asked.iter().any(|input| input.key == *key) {
            all.push(Input { key: key.clone(), version: Some(version), newest: true });
        }
    }
    all
}

/// Why a task may not ask for more tasks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brake {
    /// Too many tasks above it asked for each other.
    Depth,
    /// It asked for too many.
    Number,
}

/// Says whether a task at this depth, that has asked for `asked` tasks, may ask for `more`.
pub fn brake(depth: u32, asked: u32, more: usize) -> Option<Brake> {
    let more = u32::try_from(more).unwrap_or(u32::MAX);
    if more > 0 && depth >= MOST_DEPTH {
        Some(Brake::Depth)
    } else if asked.saturating_add(more) > MOST_ASKED {
        Some(Brake::Number)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Claim;

    use super::*;

    fn key(text: &str) -> Key {
        Key::parse(text).unwrap()
    }

    fn time(minute: i64) -> Timestamp {
        Timestamp::from_millis(minute * 60_000).unwrap()
    }

    fn claimed(until: i64) -> State {
        State::Claimed(Claim {
            by: "a".into(),
            instance: "1".into(),
            agent: None,
            until: time(until),
            claim: None,
            words: None,
        })
    }

    fn lock(task: Option<&str>, until: i64) -> Lock {
        Lock { task: task.map(key), until: time(until) }
    }

    fn now(state: &State, tries: u32, before: &[(&str, Option<State>)], locks: &[Lock]) -> Turn {
        let before: Vec<_> = before.iter().map(|(name, state)| (key(name), state.clone())).collect();
        let before = before.iter().map(|(key, state)| (key, state.as_ref()));
        turn(&key("me"), state, tries, before, locks.iter().map(Some).chain([None]), time(10))
    }

    #[test]
    fn a_claim_ends_at_its_time() {
        assert_eq!(now(&claimed(11), 1, &[], &[]), Turn::Held);
        assert_eq!(now(&claimed(10), 1, &[], &[]), Turn::Ready);
        assert!(matches!(now(&claimed(10), MOST_TRIES, &[], &[]), Turn::Person(_)));
        assert_eq!(now(&claimed(11), MOST_TRIES, &[], &[]), Turn::Held, "the last try may go on");
    }

    #[test]
    fn a_wrong_clock_holds_nothing() {
        let longest = 10 + i64::from(LONGEST_CLAIM);
        assert!(holds(time(longest), time(10)));
        assert!(holds(time(longest + 5), time(10)), "the other clock may be a little ahead");
        assert!(!holds(time(longest + 6), time(10)));
        assert_eq!(now(&claimed(longest + 6), 1, &[], &[lock(Some("a"), longest + 6)]), Turn::Ready);
    }

    #[test]
    fn it_waits_for_what_comes_first() {
        let done = ("done", Some(State::Done));
        let open = |tries| now(&State::Open, tries, &[done.clone(), ("a", Some(State::Open))], &[]);
        assert_eq!(now(&State::Open, 0, std::slice::from_ref(&done), &[]), Turn::Ready);
        assert_eq!(open(0), Turn::Blocked(vec![key("a")]));
        assert!(matches!(open(MOST_TRIES), Turn::Person(_)));
        for gone in [None, Some(State::Dropped(String::new()))] {
            let turn = now(&State::Open, 0, &[("a", Some(State::Open)), ("gone", gone)], &[]);
            assert!(matches!(&turn, Turn::Person(why) if why.contains("`gone`")), "{turn:?}");
        }
        assert_eq!(now(&State::Waiting("why".into()), 0, &[], &[]), Turn::Person("why".into()));
        for over in [State::Done, State::Dropped(String::new())] {
            assert_eq!(now(&over, 0, &[("a", None)], &[]), Turn::Over);
        }
    }

    #[test]
    fn a_lock_counts_while_another_holds_it() {
        assert_eq!(now(&State::Open, 0, &[], &[lock(Some("a"), 11)]), Turn::Blocked(vec![key("a")]));
        for free in [lock(Some("a"), 10), lock(None, 11), lock(Some("me"), 11)] {
            assert_eq!(now(&State::Open, 0, &[], &[free]), Turn::Ready);
        }
    }

    #[test]
    fn names_only_the_circle() {
        let after = |all: &[(&'static str, &[&'static str])]| -> BTreeMap<&'static str, Vec<&'static str>> {
            all.iter().map(|(name, before)| (*name, before.to_vec())).collect()
        };
        assert_eq!(circle(&after(&[("a", &["b", "x"]), ("b", &["c"]), ("c", &[])])), None);
        let tail = after(&[("0", &["a"]), ("a", &["free", "b"]), ("b", &["a"]), ("free", &[])]);
        assert_eq!(circle(&tail), Some(vec!["a", "b"]));
        assert_eq!(circle(&after(&[("a", &["a"])])), Some(vec!["a"]));
    }

    #[test]
    fn inputs_are_exact() {
        let input = |name: &str, version: Option<u64>, newest| Input {
            key: key(name),
            version: version.map(Version),
            newest,
        };
        let output = |name: &str, version| Dependency::new(key(name), Version(version));
        let asked = [
            input("fixed", Some(1), false),
            input("newest", None, false),
            input("again", Some(2), true),
            input("given", None, false),
        ];
        let newest = ["fixed", "newest", "again", "given"].map(|name| (key(name), Version(9))).into();
        let given = [output("given", 3), output("more", 5), output("more", 4), output("fixed", 7)];
        assert_eq!(
            inputs(&asked, &given, &newest),
            [
                input("fixed", Some(1), false),
                input("newest", Some(9), true),
                input("again", Some(9), true),
                input("given", Some(3), true),
                input("more", Some(5), true),
            ]
        );
    }

    #[test]
    fn brakes_hold_at_their_limits() {
        assert_eq!(brake(MOST_DEPTH - 1, 0, 200), None);
        assert_eq!(brake(MOST_DEPTH - 1, 0, 201), Some(Brake::Number));
        assert_eq!(brake(MOST_DEPTH - 1, 150, 51), Some(Brake::Number));
        assert_eq!(brake(MOST_DEPTH, 0, 1), Some(Brake::Depth));
        assert_eq!(brake(MOST_DEPTH, 0, 0), None);
    }
}
