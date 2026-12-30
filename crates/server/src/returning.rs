//! A person brings an agent back: a new window takes the place of a running copy.
//!
//! The copies and what replaced them stand beside the logins and in no space, because they say who may write and are no
//! facts. A word for the new window is only in memory. It gives no right: whoever has it still needs the login of the agent.

use std::collections::{BTreeSet, HashMap};
use std::sync::{Mutex, MutexGuard, PoisonError};

use axum::http::StatusCode;
use factkeep_app::Error;
use factkeep_contract::{Key, Timestamp};
use factkeep_review::OnlyPeople;
use factkeep_team::shapes::{CopyHolds, LeftBehind, Role, TookOver, Who};
use pollster::block_on;
use rusqlite::{OptionalExtension, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::Server;
use crate::caller::Caller;
use crate::keys::{KeyLine, Keys, failed, hash, random};
use crate::refused::Refused;
use crate::start;

const MINUTE: i64 = 60_000;
/// How long the word for a new window works.
const LASTS: i64 = 10 * MINUTE;
/// How often a copy that asks all the time is written down.
const OFTEN: u64 = 60_000;
/// How long a silent copy is remembered: 30 days.
const KEPT: i64 = 30 * 24 * 60 * MINUTE;
/// How many copies of one name are remembered.
const MOST: i64 = 50;
/// How many are remembered in memory, so that a request needs no look at the file. Then it begins anew.
const MOST_IN_MEMORY: usize = 10_000;
/// A copy that holds nothing counts as one that works for so long.
const LATELY: i64 = 24 * 60 * MINUTE;
/// How the name begins that a program gives to all windows of a person that say none.
const WITHOUT_A_NAME: &str = "cli-";

/// When each copy was written down last, by workspace, name and copy.
pub(crate) type HeardCopies = HashMap<(String, Key, String), Timestamp>;

/// A copy as it was heard.
struct Copy {
    instance: String,
    at: Timestamp,
    /// The person through whose login it came in.
    owner: Option<Key>,
    computer: Option<String>,
}

impl Keys {
    /// Whether it is time to write down that this copy asked. It says yes once.
    pub(crate) fn is_time_to_hear_copy(&self, line: &KeyLine, instance: &str) -> bool {
        let now = self.now();
        let mut heard = self.copies();
        let who = (line.workspace.clone(), line.name.clone(), instance.to_owned());
        if heard.get(&who).is_some_and(|last| last.as_millis().abs_diff(now.as_millis()) < OFTEN) {
            return false;
        }
        if heard.len() >= MOST_IN_MEMORY {
            heard.clear();
        }
        heard.insert(who, now);
        true
    }

    /// Writes down that a copy of an agent asked just now, and forgets those that are silent for long.
    pub(crate) fn hear_copy(&self, line: &KeyLine, instance: &str) -> Result<(), Error> {
        let (now, space, name) = (self.now().as_millis(), &line.workspace, line.name.as_str());
        let mut connection = self.lock();
        let change = connection.transaction().map_err(failed)?;
        change
            .execute(
                "INSERT INTO copies (workspace, name, instance, key, at) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (workspace, name, instance) DO UPDATE SET at = excluded.at, key = excluded.key",
                params![space, name, instance, line.id, now],
            )
            .map_err(failed)?;
        change
            .execute(
                "DELETE FROM copies WHERE workspace = ?1 AND name = ?2 AND (at < ?3 OR instance NOT IN (
                    SELECT instance FROM copies WHERE workspace = ?1 AND name = ?2 ORDER BY at DESC LIMIT ?4))",
                params![space, name, now - KEPT, MOST],
            )
            .map_err(failed)?;
        change.commit().map_err(failed)
    }

    /// The copies of an agent, the one that was heard last first.
    fn copies_of(&self, workspace: &str, name: &Key) -> Result<Vec<Copy>, Error> {
        let since = self.now().as_millis() - KEPT;
        let connection = self.lock();
        let mut query = connection
            .prepare_cached(
                "SELECT c.instance, c.at, k.owner, p.computer FROM copies c
                    LEFT JOIN keys k ON k.id = c.key LEFT JOIN keys p ON p.id = k.parent
                 WHERE c.workspace = ?1 AND c.name = ?2 AND c.at >= ?3 ORDER BY c.at DESC, c.instance",
            )
            .map_err(failed)?;
        let rows = query
            .query_map(params![workspace, name.as_str(), since], |row| {
                Ok((row.get(0)?, row.get::<_, i64>(1)?, row.get::<_, Option<String>>(2)?, row.get(3)?))
            })
            .map_err(failed)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(failed)?;
        let copy = |(instance, at, owner, computer): (String, i64, Option<String>, Option<String>)| {
            let owner = owner.and_then(|owner| Key::parse(&owner).ok());
            Some(Copy { instance, at: Timestamp::from_millis(at).ok()?, owner, computer })
        };
        Ok(rows.into_iter().filter_map(copy).collect())
    }

    /// Who put another window in the place of this copy, and when.
    fn replaced(
        &self,
        workspace: &str,
        name: &Key,
        instance: &str,
    ) -> Result<Option<(String, Timestamp)>, Error> {
        let connection = self.lock();
        let mut query = connection
            .prepare_cached(
                "SELECT by, at FROM replaced WHERE workspace = ?1 AND name = ?2 AND instance = ?3",
            )
            .map_err(failed)?;
        let row = query
            .query_row([workspace, name.as_str(), instance], |row| Ok((row.get(0)?, row.get::<_, i64>(1)?)))
            .optional()
            .map_err(failed)?;
        Ok(row.and_then(|(by, at)| Some((by, Timestamp::from_millis(at).ok()?))))
    }

    /// Why this copy writes nothing more, if a person put another window in its place.
    pub(crate) fn why_replaced(&self, workspace: &str, who: &Who) -> Result<Option<String>, Error> {
        let found = self.replaced(workspace, &who.name, &who.instance)?;
        Ok(found.map(|(by, at)| {
            let nameless = if who.instance.starts_with(WITHOUT_A_NAME) {
                " If this is the new window, set the name that your order gave you."
            } else {
                ""
            };
            format!(
                "{by} brought this agent back in another window {}, so this one writes nothing more. What you did not \
                 hand in is still in your folder. Tell your person, and stop.{nameless}",
                in_words(at)
            )
        }))
    }

    /// From now on this copy writes nothing more.
    fn replace(&self, workspace: &str, name: &Key, instance: &str, by: &Key) -> Result<(), Error> {
        self.lock()
            .execute(
                "INSERT INTO replaced (workspace, name, instance, by, at) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (workspace, name, instance) DO NOTHING",
                params![workspace, name.as_str(), instance, by.as_str(), self.now().as_millis()],
            )
            .map(drop)
            .map_err(failed)
    }
}

/// A moment as a person reads it, such as "on 2026-12-30 at 09:12 UTC".
fn in_words(at: Timestamp) -> String {
    let text = at.to_string();
    match (text.get(..10), text.get(11..16)) {
        (Some(day), Some(time)) => format!("on {day} at {time} UTC"),
        _ => format!("at {text}"),
    }
}

/// The words that wait for a new window. There is one at most for each copy.
#[derive(Default)]
pub(crate) struct Returns(Mutex<HashMap<(String, Key, String), Return>>);

struct Return {
    /// The hash of the word.
    word: String,
    by: Key,
    ends: Timestamp,
    /// The tasks that the copy held when the person asked.
    held: Vec<Key>,
}

impl Returns {
    fn at(&self, now: Timestamp) -> MutexGuard<'_, HashMap<(String, Key, String), Return>> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|_, one| now < one.ends);
        all
    }

    /// Makes a word for the window that takes the place of this copy. An earlier one for it no longer works.
    fn promise(
        &self,
        copy: (String, Key, String),
        by: Key,
        held: Vec<Key>,
        now: Timestamp,
    ) -> Result<(String, Timestamp), Refused> {
        let word = random()?[..12].to_owned();
        let ends = Timestamp::from_millis(now.as_millis() + LASTS)
            .map_err(|_| Refused::broken("the clock is wrong"))?;
        let one = Return { word: hash(word.as_bytes()), by, ends, held };
        self.at(now).insert(copy, one);
        Ok((word, ends))
    }

    /// Takes the word, which then works no more. `None` if it does not work for this agent.
    fn take(
        &self,
        (space, name): (&str, &Key),
        own: &str,
        word: &str,
        now: Timestamp,
    ) -> Result<(String, Return), Refused> {
        let word = hash(word.trim().as_bytes());
        let mut all = self.at(now);
        let found =
            all.iter().find(|((in_space, of, _), one)| in_space == space && of == name && one.word == word);
        let copy = found.map(|(copy, _)| copy.clone()).ok_or_else(|| {
            Refused::new(
                StatusCode::NOT_FOUND,
                "not_found",
                format!(
                    "this line does not work, or no longer: it works once, for ten minutes, and only for the agent \
                     that it was made for. Nothing changed. Ask your person to press \"Bring it back\" on the page \
                     `{name}` again"
                ),
            )
        })?;
        if copy.2 == own {
            return Err(Refused::new(
                StatusCode::CONFLICT,
                "same_window",
                "the new window has the name of the one whose place it takes: choose another name for it, in the header \
                 `X-Factkeep-Instance`",
            ));
        }
        let one = all.remove(&copy).ok_or_else(|| Refused::broken("a word for a window is gone"))?;
        Ok((copy.2, one))
    }
}

/// Which agent.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct CopiesAsk {
    /// Such as `agents/writer`.
    agent: Key,
}

/// The running copies of an agent that count: those that hold a task or were heard lately, or else the last one that was
/// heard. Whether one of them still runs, nobody knows.
#[derive(JsonSchema, Serialize)]
pub(crate) struct CopyList {
    copies: Vec<CopyShown>,
}

/// A running copy of an agent.
#[derive(JsonSchema, Serialize)]
pub(crate) struct CopyShown {
    /// Its name, which its program chose.
    instance: String,
    /// When it was last heard, to the minute, if that is known.
    heard_at: Option<Timestamp>,
    /// The person through whose login it came in.
    #[serde(skip_serializing_if = "Option::is_none")]
    owner: Option<Key>,
    /// What that person calls the computer. Only whoever may replace the copy sees it.
    #[serde(skip_serializing_if = "Option::is_none")]
    computer: Option<String>,
    /// Whether it stands for every window on that computer that has no name of its own.
    nameless: bool,
    /// What it holds.
    holds: Vec<CopyHolds>,
    /// Whether whoever asks may put a new window in its place.
    may_replace: bool,
}

/// Whether this person may put a new window in the place of a copy that came in through this login.
fn may_replace(caller: &Caller, owner: Option<&Key>) -> bool {
    let role = caller.who.role;
    caller.key.is_own() && (role >= Role::Approve || (role >= Role::Work && owner == Some(&caller.key.name)))
}

pub(crate) fn copies(
    server: &Server,
    caller: &Caller,
    CopiesAsk { agent }: &CopiesAsk,
) -> Result<CopyList, Refused> {
    let (keys, space) = (server.folder.keys(), &caller.key.workspace);
    caller.must_see(agent)?;
    let mut holds: Vec<CopyHolds> = block_on(caller.workspace.team.copies_hold(agent))?;
    let heard = keys.copies_of(space, agent)?;
    let known: BTreeSet<&str> = heard.iter().map(|copy| copy.instance.as_str()).collect();
    let mut unheard: Vec<String> = holds.iter().map(|one| one.instance.clone()).collect();
    unheard.retain(|one| !known.contains(one.as_str()));
    unheard.sort();
    unheard.dedup();
    let mut all = Vec::new();
    for Copy { instance, at, owner, computer } in heard {
        all.push((instance, Some(at), owner, computer));
    }
    all.extend(unheard.into_iter().map(|instance| (instance, None, None, None)));

    let now = keys.now().as_millis();
    let mut copies = Vec::new();
    for (instance, heard_at, owner, computer) in all {
        let holds: Vec<_> = holds.extract_if(.., |one| one.instance == instance).collect();
        // One that was replaced holds something only if the new window was cut off. Then it can be asked again.
        if holds.is_empty() && keys.replaced(space, agent, &instance)?.is_some() {
            continue;
        }
        let may_replace = may_replace(caller, owner.as_ref());
        copies.push(CopyShown {
            nameless: instance.starts_with(WITHOUT_A_NAME),
            instance,
            heard_at,
            owner,
            computer: computer.filter(|_| may_replace),
            holds,
            may_replace,
        });
    }
    let counts = |one: &CopyShown| {
        !one.holds.is_empty() || one.heard_at.is_some_and(|at| now - at.as_millis() < LATELY)
    };
    if copies.iter().any(counts) {
        copies.retain(counts);
    } else {
        copies.truncate(1);
    }
    Ok(CopyList { copies })
}

/// Which copy of an agent a new window shall replace.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct BringBack {
    /// Such as `agents/writer`.
    agent: Key,
    /// The name of the copy, as `agent.copies` gives it. It may be left out if there is only one.
    #[serde(default)]
    copy: Option<String>,
}

/// What the new window needs. Nothing changed so far.
#[derive(JsonSchema, Serialize)]
pub(crate) struct WayBack {
    /// It works once, for this agent, in `factkeep start agent NAME --back WORD`. Without the login of the agent it does
    /// nothing.
    word: String,
    /// What the person pastes into the new window.
    text: String,
    /// Until when it works.
    until: Timestamp,
    /// The copy whose place the new window takes.
    copy: CopyShown,
}

pub(crate) fn bring_back(
    server: &Server,
    caller: &Caller,
    ask: BringBack,
    address: &str,
) -> Result<WayBack, Refused> {
    let BringBack { agent, copy } = ask;
    let who_can = "ask one who may, or the person through whose login that window came in, with their own key or in \
                   the app";
    if !caller.key.is_own() || caller.who.role < Role::Work {
        return Err(Refused::only_people(OnlyPeople::ReplaceWindow, who_can));
    }
    let known = block_on(caller.workspace.team.agents(&caller.who, &BTreeSet::new()))?;
    let known = known.agents.into_iter().find(|line| line.agent == agent);
    let line = known.ok_or_else(|| factkeep_team::Error::NotFound(agent.clone()))?;
    if line.seat.runs.is_some() {
        return Err(Refused::invalid(format!(
            "`{agent}` works by itself and has no window: it goes on when its computer does"
        )));
    }
    let CopyList { mut copies } = copies(server, caller, &CopiesAsk { agent: agent.clone() })?;
    if !copies.iter().any(|one| one.may_replace) {
        return Err(Refused::only_people(OnlyPeople::ReplaceWindow, who_can));
    }
    let at = match &copy {
        Some(copy) => copies.iter().position(|one| one.instance == *copy).ok_or_else(|| {
            Refused::not_found(format!(
                "`{agent}` has no window `{copy}` that can be replaced: look at `/v1/agent/copies`"
            ))
        })?,
        None if copies.is_empty() => {
            return Err(Refused::new(
                StatusCode::CONFLICT,
                "not_ready",
                format!(
                    "no window of `{agent}` was heard so far, so there is nothing to bring back: start it"
                ),
            ));
        }
        None if copies.len() > 1 => {
            let message = format!(
                "`{agent}` has {} windows, and only one is replaced: say which one in `copy`",
                copies.len()
            );
            return Err(Refused::with(StatusCode::CONFLICT, "several", &message, json!({"copies": copies})));
        }
        None => 0,
    };
    let copy = copies.swap_remove(at);
    if !copy.may_replace {
        return Err(Refused::only_people(OnlyPeople::ReplaceWindow, who_can));
    }
    let held = copy.holds.iter().map(|one| one.task.clone()).collect();
    let title = server.folder.keys().title(&caller.key.workspace)?;
    let name = agent.as_str().trim_start_matches("agents/").to_owned();
    let of = (caller.key.workspace.clone(), agent, copy.instance.clone());
    let (word, until) = server.returns.promise(of, caller.key.name.clone(), held, server.clock()())?;
    let text = start::back(address, &title, &name, &word);
    Ok(WayBack { word, text, until, copy })
}

/// What a new window says that takes the place of another one.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ComeBack {
    /// The word that the person got.
    word: String,
}

/// What the new window goes on with.
#[derive(JsonSchema, Serialize)]
pub(crate) struct CameBack {
    /// The person who brought the agent back.
    by: Key,
    /// The copy whose place this one took.
    copy: String,
    /// When that one was last heard, if it is known.
    heard_at: Option<Timestamp>,
    /// What the server calls its computer.
    #[serde(skip_serializing_if = "Option::is_none")]
    computer: Option<String>,
    /// The tasks that are now with this copy.
    took: Vec<CopyHolds>,
    /// The tasks that the other one had, and that did not come along.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    left: Vec<LeftBehind>,
}

pub(crate) fn come_back(server: &Server, caller: &Caller, ask: &ComeBack) -> Result<CameBack, Refused> {
    let (keys, space, who) = (server.folder.keys(), &caller.key.workspace, &caller.who);
    if !caller.key.is_agent() {
        return Err(Refused::invalid("this is for the new window of an agent: log in as the agent first"));
    }
    crate::api::actions::work::has_a_name(caller)?;
    if let Some(why) = keys.why_replaced(space, who)? {
        return Err(factkeep_team::Error::Replaced(why).into());
    }
    let (old, Return { by, held, .. }) =
        server.returns.take((space, &who.name), &who.instance, &ask.word, server.clock()())?;
    let heard = keys.copies_of(space, &who.name)?.into_iter().find(|copy| copy.instance == old);
    // First the old one writes nothing more, and then its work goes over. If this is cut off between the two, the page
    // still shows what the old one holds, and a person can ask again.
    keys.replace(space, &who.name, &old, &by)?;
    let TookOver { took, left } = block_on(caller.workspace.team.take_over(who, &old, &held))?;
    let (heard_at, computer) = heard.map_or((None, None), |copy| (Some(copy.at), copy.computer));
    Ok(CameBack { by, copy: old, heard_at, computer, took, left })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use super::*;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::from_millis(minutes * MINUTE).unwrap()
    }

    /// Scenario: agent-return: Nobody pasted the line
    /// Scenario: agent-return: The line is used twice
    #[test]
    fn a_word_works_once_and_for_ten_minutes() {
        let all = Returns::default();
        let writer = Key::parse("agents/writer").unwrap();
        let ana = Key::parse("people/ana").unwrap();
        let of = |old: &str| ("acme".to_owned(), writer.clone(), old.to_owned());
        let promise = |now| all.promise(of("old"), ana.clone(), Vec::new(), at(now)).unwrap().0;
        let take = |own: &str, word: &str, now| all.take(("acme", &writer), own, word, at(now));

        let word = promise(0);
        assert!(take("new", &word, 10).is_err_and(|no| no.is("not_found")), "it is over");
        let word = promise(20);
        assert!(take("old", &word, 21).is_err_and(|no| no.is("same_window")), "and it still works");
        assert!(all.take(("beta", &writer), "new", &word, at(21)).is_err(), "it is for one space");
        assert!(all.take(("acme", &ana), "new", &word, at(21)).is_err(), "and for one agent");
        assert_eq!(take("new", &word, 29).ok().unwrap().0, "old");
        assert!(take("other", &word, 29).is_err_and(|no| no.is("not_found")));
        // Whoever presses twice pastes the newer line.
        let (first, second) = (promise(40), promise(41));
        assert!(take("new", &first, 42).is_err());
        assert!(take("new", &second, 42).is_ok());
    }

    #[test]
    fn a_moment_is_said_as_people_say_it() {
        let at: Timestamp = "2026-12-30T09:12:44Z".parse().unwrap();
        assert_eq!(in_words(at), "on 2026-12-30 at 09:12 UTC");
    }
}
