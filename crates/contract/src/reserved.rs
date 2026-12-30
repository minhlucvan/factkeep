//! The names that belong to Factkeep, so that a later version can use one without taking it from anybody.
//!
//! A value that is an object with one single name starting with `_` is ours, and so are the key `sys` and every key below it.
//! A store refuses to write one that this version does not know. Reading never looks at this.

use serde_json::Value;

use crate::{
    Drafted, Folder, HandIn, Key, Lock, Marks, Member, Message, Ruling, Run, Steps, StoreError, Suggestion,
    Tally, Task, Tip,
};

pub(crate) const ARTIFACT: &str = "_artifact";
pub(crate) const REVIEW: &str = "_review";
pub(crate) const TASK: &str = "_task";
pub(crate) const LOCK: &str = "_lock";
pub(crate) const TIP: &str = "_tip";
pub(crate) const TRIGGERS: &str = "_triggers";
pub(crate) const RUN: &str = "_run";
pub(crate) const STEPS: &str = "_steps";
pub(crate) const FOLDER: &str = "_folder";
pub(crate) const MEMBER: &str = "_member";
pub(crate) const RULING: &str = "_ruling";
pub(crate) const TALLY: &str = "_tally";
pub(crate) const SUGGESTION: &str = "_suggestion";
pub(crate) const EDGE: &str = "_edge";
pub(crate) const MESSAGE: &str = "_message";
pub(crate) const HAND_IN: &str = "_hand_in";
pub(crate) const VIEW: &str = "_view";
pub(crate) const VIEW_SWITCH: &str = "_view_switch";
/// Whether the scripts of one version run, for whom, and who said so.
pub(crate) const TRUST: &str = "_script_trust";
/// The place of all that is kept of views beside their files.
pub(crate) const VIEWS_KEPT: &str = "sys/views";
/// The place of every decision about the scripts of a version.
pub(crate) const TRUSTS: &str = "sys/trusts";
/// The place of every review.
pub(crate) const REVIEWS: &str = "sys/reviews";
/// The one key that says what an edge is a copy of. There is no place below it.
pub(crate) const EDGE_KEY: &str = "sys/edge";

/// The page behind the Today of each person, at `sys/today/people/NAME`, with its views beside it. It is about the person
/// that the key names, and nobody else reads or writes it.
pub(crate) const TODAY: &str = "sys/today";

/// What a tip was called before 26 December 2026. A text that someone kept could still say it.
const OLD_TIP: &str = "_playbook";

/// The names a value may have. A new one is one more line here.
const VALUES: &[&str] = &[
    ARTIFACT,
    REVIEW,
    TASK,
    LOCK,
    TIP,
    EDGE,
    TRIGGERS,
    RUN,
    STEPS,
    FOLDER,
    MEMBER,
    RULING,
    TALLY,
    SUGGESTION,
    MESSAGE,
    HAND_IN,
    VIEW,
    VIEW_SWITCH,
    TRUST,
];
/// The places below `sys/` that a fact may be in. A new one is one more line here.
const PLACES: &[&str] = &[
    REVIEWS,
    Task::SCOPE,
    Lock::SCOPE,
    Marks::SCOPE,
    Run::SCOPE,
    Steps::SCOPE,
    Folder::SCOPE,
    Member::SCOPE,
    Drafted::SCOPE,
    Tally::SCOPE,
    Suggestion::SCOPE,
    Message::SCOPE,
    HandIn::SCOPE,
    VIEWS_KEPT,
    TRUSTS,
    TODAY,
];

/// Refuses a name of ours that this version does not know, and a tip or a rule of a folder that is not whole or in no place for one.
pub(crate) fn check(key: &Key, value: &Value) -> Result<(), StoreError> {
    if is_ours(key) && !is_kept(key) {
        return Err(StoreError::ReservedKey(key.clone()));
    }
    let problem = match Tip::read_value(value) {
        Some(Err(problem)) => Some(problem.to_string()),
        Some(Ok(_)) if !Tip::is_place(key) => {
            Some("a tip lies in its scope, such as `prices/tips/round-down`: use such a key".into())
        }
        _ => None,
    };
    if let Some(problem) = problem {
        return Err(StoreError::WrongTip { key: key.clone(), problem });
    }
    let problem = match (Folder::read_value(value), Folder::is_place(key)) {
        (Some(Err(problem)), _) => Some(problem.to_string()),
        (Some(Ok(_)), false) => Some(format!("the rule of a folder lies at `{}/NAME`", Folder::SCOPE)),
        (None, true) => Some(format!("only the rule of a folder lies here: write `{FOLDER}`")),
        _ => None,
    };
    if let Some(problem) = problem {
        return Err(StoreError::WrongFolder { key: key.clone(), problem });
    }
    if let Some(problem) = about_mandates(key, value) {
        return Err(StoreError::WrongMandate { key: key.clone(), problem });
    }
    let fields = value.as_object().filter(|fields| fields.len() == 1);
    match fields.and_then(|fields| fields.keys().next()) {
        Some(name) if name == OLD_TIP => Err(StoreError::WrongTip {
            key: key.clone(),
            problem: format!(
                "`{OLD_TIP}` is a tip now: write `{TIP}`, at a key such as `prices/tips/round-down`"
            ),
        }),
        Some(name) if name.starts_with('_') && !VALUES.contains(&name.as_str()) => {
            Err(StoreError::ReservedValue { key: key.clone(), name: name.clone() })
        }
        _ => Ok(()),
    }
}

/// What a mandate said and how far it is each have one place, and nothing else lies there. A store does not see the
/// files of the mandate itself, so the team looks at those.
fn about_mandates(key: &Key, value: &Value) -> Option<String> {
    let has = |name: &str| value.as_object().is_some_and(|it| it.len() == 1 && it.contains_key(name));
    let places = [(RULING, Ruling::about(key).is_some()), (TALLY, Tally::is_place(key))];
    places.into_iter().find(|&(name, is_place)| has(name) != is_place).map(|(name, is_place)| {
        if is_place {
            format!("only `{name}` lies here, and only the ledger writes it: use another key")
        } else {
            format!("`{name}` has a place of its own, and only the ledger writes it: use another value")
        }
    })
}

/// Whether a key is in a place where Factkeep keeps something, such as a review or a task. Other facts below `sys`
/// can only be those that someone had before.
pub fn is_kept(key: &Key) -> bool {
    key.as_str() == EDGE_KEY || PLACES.iter().any(|place| key.is_within(&Key::known((*place).into())))
}

/// Whether a key belongs to a task, a lock, a run, the steps of a page, a member, a draft, a suggestion, a message, a hand-in, the triggers of
/// a bundle, the tally of a mandate, what is kept of a view or the Today of a person. Only a team changes those, because each change has rules of
/// its own.
pub fn belongs_to_tasks(key: &Key) -> bool {
    [
        Task::SCOPE,
        Lock::SCOPE,
        Marks::SCOPE,
        Run::SCOPE,
        Steps::SCOPE,
        Member::SCOPE,
        Drafted::SCOPE,
        Suggestion::SCOPE,
        Message::SCOPE,
        HandIn::SCOPE,
        Tally::SCOPE,
        VIEWS_KEPT,
        TODAY,
    ]
    .iter()
    .any(|place| key.is_within(&Key::known((*place).into())))
}

/// Whether a key is the page behind the Today of a person, or stands beside it.
pub fn is_today(key: &Key) -> bool {
    key.is_within(&Key::known(TODAY.into()))
}

/// Where the page behind the Today of this person is, by the name on their key. An agent has none.
pub fn today_of(person: &Key) -> Option<Key> {
    let is_agent = person.is_within(&Key::known("agents".into()));
    (!is_agent).then(|| Key::known(format!("{TODAY}/{person}")))
}

/// The name of ours that an object holds, also beside other names. A store takes such an object as plain data, but
/// it looks like an artifact and is none.
pub fn mark(value: &Value) -> Option<&'static str> {
    let fields = value.as_object()?;
    VALUES.iter().copied().find(|name| fields.contains_key(*name))
}

pub(crate) fn is_ours(key: &Key) -> bool {
    key.is_within(&Key::known("sys".into()))
}

/// Refuses to move a fact into or out of `sys`. A store sees only the writes of a move, so whoever moves a fact
/// asks this first.
pub fn check_move(from: &Key, to: &Key) -> Result<(), StoreError> {
    if is_ours(from) == is_ours(to) {
        return Ok(());
    }
    Err(StoreError::ReservedMove { from: from.clone(), to: to.clone() })
}
