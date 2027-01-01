//! The agents of a team: what each may do here, how it stands, and how its first results did.

use std::collections::BTreeSet;

use factkeep_contract::{
    Act, Expected, Face, Key, Member, Review, Seat, Sees, Stands, Store, StoreError, Task, Timestamp,
    Version, Write,
};
use factkeep_core::{Approval, OnlyPeople, Standing, approval, artifacts, standing, that_stand};
use serde_json::Value;

use crate::asking::is_agent;
use crate::index::{by_a_person, is_below};
use crate::querying::folder_of;
use crate::shapes::{AgentLine, AgentList, Role, SetMember, Who};
use crate::team::{ROUNDS, Team};
use crate::{Error, Moved};

/// The most results that one trial can have.
const MOST_RESULTS: u32 = 100;

/// How many characters of its job a list shows.
const LONGEST_JOB: usize = 160;

/// What is known about the folder of an agent, for one version of it and of the decision about it.
#[derive(Clone, Default)]
pub(crate) struct Handbook {
    /// The version that a person approved.
    approved: Option<Version>,
    /// The newest version, if nobody has decided about it.
    waits: Option<Version>,
    /// What the version that counts says. An agent that lost every approval is still held to the last one, or it would
    /// gain by that.
    held: Option<Seat>,
    /// The same, or else what the one that waits says.
    shown: Seat,
    /// What the handbook of the same version says that it is there for.
    job: Option<String>,
}

impl Handbook {
    /// The bundle that runs it, by the version that counts.
    pub fn harness(&self) -> Option<&Key> {
        self.held.as_ref()?.runs.as_ref()
    }

    /// Whether it reads its messages in a window of its own. What runs an agent by itself counts more.
    pub fn has_a_window(&self) -> bool {
        self.is_approved() && self.held.as_ref().is_some_and(|seat| seat.window && seat.runs.is_none())
    }

    /// The newest version, if nobody has decided about it.
    pub fn waits(&self) -> Option<Version> {
        self.waits
    }

    /// Whether a person approved a version of it.
    pub fn is_approved(&self) -> bool {
        self.approved.is_some()
    }

    /// Whether a person gave it a place in which it does no tasks.
    pub fn only_sees(&self) -> bool {
        self.held.as_ref().is_some_and(|seat| seat.place == Sees::Sees)
    }
}

/// What such an agent is, as people say it.
pub(crate) const ONLY_READS: &str = "may only read";

impl<S: Store> Team<S> {
    /// Every agent that has a folder, a task or a decision about it, by key, and those among `more`, such as the names
    /// that have a login. Needs `read`.
    pub async fn agents(&self, who: &Who, more: &BTreeSet<Key>) -> Result<AgentList, Error> {
        self.may(who, Role::Read, "looking at the agents")?;
        self.refresh().await?;
        let mut names = self.index().agents();
        names.extend(agents_in(more.iter()));
        let mut agents = Vec::new();
        for name in &names {
            agents.push(self.agent_line(name).await?);
        }
        Ok(AgentList { agents })
    }

    /// Takes an agent into the team, puts it on trial, or takes it out, or takes the newest decision about that back.
    /// Needs `approve`.
    pub async fn set_member(&self, who: &Who, ask: &SetMember) -> Result<AgentLine, Error> {
        self.may(who, Role::Approve, OnlyPeople::PlaceAgent.words())?;
        let place = Member::key(&ask.agent).filter(|_| is_an_agent(&ask.agent)).ok_or_else(|| {
            Error::Invalid(format!("`{}` is no agent: name one such as `agents/writer`", ask.agent))
        })?;
        if let Some(Stands::Trial { results }) = ask.stands
            && !(1..=MOST_RESULTS).contains(&results)
        {
            return Err(Error::Invalid(format!(
                "a trial cannot have {results} results: say 1 to {MOST_RESULTS}, such as {}",
                Member::RESULTS
            )));
        }
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let version = self.index().member(&ask.agent).map(|(version, _)| version);
            let (stands, at) = match (ask.stands, ask.undo) {
                (Some(stands), None) => (stands, self.now()),
                (None, Some(undone)) => self.before(&place, version, undone).await?,
                _ => {
                    return Err(Error::Invalid(
                        "say either how the agent stands with `stands`, or which decision to take back with `undo`"
                            .into(),
                    ));
                }
            };
            let member = Member { stands, by: who.name.to_string(), at };
            let write = Write::new(place.clone(), member.fact());
            let expected = Expected { key: place.clone(), version };
            if self.commit(who, vec![write], vec![expected]).await?.is_some() {
                self.refresh().await?;
                return self.agent_line(&ask.agent).await;
            }
        }
        Err(Error::Busy)
    }

    /// How an agent stood before its newest decision, and since when. A trial counts from there, so its count goes on by
    /// itself. Before the first decision it was in the team.
    async fn before(
        &self,
        place: &Key,
        now: Option<Version>,
        undone: Version,
    ) -> Result<(Stands, Timestamp), Error> {
        if now != Some(undone) {
            return Err(Error::Conflict(vec![Moved { key: place.clone(), saw: Some(undone), now }]));
        }
        let versions = self.history(std::slice::from_ref(place)).await?.pop().unwrap_or_default();
        let Some(earlier) = versions.iter().rev().find(|record| record.version < undone) else {
            return Ok((Stands::Team, self.now()));
        };
        let earlier = Member::read(&earlier.fact).ok_or_else(|| {
            Error::Invalid(
                "the decision before this one cannot be read, so there is none to go back to: say with `stands` how \
                 the agent stands from now on"
                    .into(),
            )
        })?;
        Ok((earlier.stands, earlier.at))
    }

    /// Whether this caller may send files, before they are part of anything. Needs `work`.
    pub async fn may_send(&self, who: &Who) -> Result<(), Error> {
        self.may_work(who, "sending a file").await
    }

    async fn agent_line(&self, name: &Key) -> Result<AgentLine, Error> {
        // One that nobody can read is shown all the same, or one bad file would hide all agents.
        let book = self.handbook(name).await.unwrap_or_default();
        let index = self.index();
        let member = index.member(name);
        let stands = member.map_or(Stands::Team, |(_, member)| member.stands);
        let trial = match (stands, member) {
            (Stands::Trial { results }, Some((_, member))) => Some(index.trial(name, member.at, results)),
            _ => None,
        };
        Ok(AgentLine {
            agent: name.clone(),
            approved: book.approved,
            waits: book.waits,
            seat: book.shown,
            job: book.job,
            look: Face::default(),
            program: None,
            profile: None,
            profile_name: None,
            stands,
            decided: member.map(|(version, _)| version),
            trial,
            heard_at: None,
            quiet: false,
        })
    }

    /// Whether a person took the agent with this name out of the team. Then a server tells it nothing of the space.
    /// A person is never out: their login ends.
    pub async fn reads_nothing(&self, name: &Key) -> Result<bool, Error> {
        if !is_below(name, "agents") {
            return Ok(false);
        }
        self.refresh().await?;
        Ok(self.index().member(name).is_some_and(|(_, member)| member.stands == Stands::Out))
    }

    /// What this caller may do here, by the folder that a person approved. A person is held only to their role.
    pub(crate) async fn place(&self, who: &Who) -> Result<Sees, Error> {
        if !is_agent(who) {
            return Ok(Sees::Writes);
        }
        if self.reads_nothing(&who.name).await? {
            return Err(Error::Out(who.name.clone()));
        }
        Ok(self.handbook(&who.name).await?.held.map_or(Sees::Writes, |seat| seat.place))
    }

    /// Whether what this caller gives must wait for a person.
    pub(crate) fn is_on_trial(&self, who: &Who) -> bool {
        matches!(self.stands(who).0, Stands::Trial { .. })
    }

    /// How this caller stands in the team, and what must not have moved so that this is still so.
    pub(crate) fn stands(&self, who: &Who) -> (Stands, Option<Expected>) {
        let Some(key) = Member::key(&who.name) else { return (Stands::Team, None) };
        let index = self.index();
        let member = index.member(&who.name);
        let stands = member.map_or(Stands::Team, |(_, member)| member.stands);
        (stands, Some(Expected { key, version: member.map(|(version, _)| version) }))
    }

    /// Reads the folder of each agent that has a task, as far as it changed.
    pub(crate) async fn look_up_places(&self) -> Result<(), Error> {
        let unread = self.index().agents_to_read();
        for agent in unread {
            match self.handbook(&agent).await {
                // It is refused whatever it asks for then, and everyone else is not held up.
                Err(Error::Invalid(_) | Error::Store(StoreError::Unreadable(_))) => {}
                read => drop(read?),
            }
        }
        Ok(())
    }

    /// Refuses a task for an agent that may never do it. A question under a page is none.
    pub(crate) async fn can_do_tasks(&self, agents: impl Iterator<Item = &Key>) -> Result<(), Error> {
        self.refresh().await?;
        let agents: BTreeSet<&Key> = agents.filter(|name| is_an_agent(name)).collect();
        for agent in agents {
            if self.handbook(agent).await?.only_sees() {
                return Err(Error::Invalid(format!(
                    "`{agent}` {ONLY_READS}, so it can do no task: name another agent, or ask a person to give it \
                     `place = \"writes\"` in its `agent.toml` and approve that"
                )));
            }
        }
        Ok(())
    }

    /// Reads the folder of an agent, or remembers it.
    pub(crate) async fn handbook(&self, name: &Key) -> Result<Handbook, Error> {
        let (seen, known) = self.index().handbook(name);
        if seen.0.is_none() {
            return Ok(Handbook::default());
        }
        if let Some(known) = known {
            return Ok(known);
        }
        let histories = self.history(&[name.clone(), Review::decision_key(name)]).await?;
        let [versions, decisions] = histories.as_slice() else { return Ok(Handbook::default()) };
        let versions = artifacts(versions);
        let approved = match approval(&versions, decisions, by_a_person) {
            Approval::Version(version) => Some(version),
            Approval::Never | Approval::TakenBack => None,
        };
        let last = || {
            let said = that_stand(decisions, versions.last()?, by_a_person);
            said.into_iter().rev().find(|(_, act, _)| *act == Act::Approve).map(|(.., version)| version)
        };
        let waits = versions.last().filter(|newest| {
            matches!(standing(newest, &versions, decisions, by_a_person).standing, Standing::Waiting(_))
        });
        let waits = waits.map(|record| record.version);
        let seat = |version: Version| {
            let Some(record) = versions.iter().find(|record| record.version == version) else {
                return Ok(None);
            };
            self.seat(name, &record.fact.value).map(Some)
        };
        let held = match approved.or_else(last) {
            Some(version) => seat(version).map_err(|problem| {
                Error::Invalid(format!(
                    "{problem}. It says what `{name}` may do, so nothing was written: a person must approve a better \
                     version"
                ))
            })?,
            None => None,
        };
        // Nobody approved what waits, so a mistake in it stops nothing.
        let waiting = waits.and_then(|version| seat(version).ok().flatten());
        let shown = held.clone().or(waiting).unwrap_or_default();
        let counts = approved.or_else(last).or(waits);
        let counts = versions.iter().find(|record| Some(record.version) == counts);
        let job = counts.and_then(|record| self.job_words(&record.fact.value));
        let book = Handbook { approved, waits, held, shown, job };
        self.index().learn_handbook(name.clone(), seen, book.clone());
        Ok(book)
    }

    /// What the folder of an agent says about its place, or what is wrong with that.
    fn seat(&self, name: &Key, value: &Value) -> Result<Seat, String> {
        let Some(file) = folder_of(value).and_then(|mut files| files.remove(Seat::FILE)) else {
            return Ok(Seat::default());
        };
        let wrong = |problem: String| format!("`{}` in `{name}`: {problem}", Seat::FILE);
        let text = self.small_file(&file.sha256).map_err(wrong)?;
        let text = String::from_utf8(text).map_err(|_| wrong("it is no text in UTF-8".into()))?;
        factkeep_app::from_toml(&text).map_err(wrong)
    }

    /// What the handbook of an agent says first. One that cannot be read says nothing, and stops nobody.
    fn job_words(&self, value: &Value) -> Option<String> {
        let file = folder_of(value)?.remove("AGENTS.md")?;
        first_sentence(&String::from_utf8(self.small_file(&file.sha256).ok()?).ok()?)
    }

    /// Refuses the folder of an agent whose place nobody can read.
    pub(crate) fn is_handbook(&self, key: &Key, value: &Value) -> Result<(), Error> {
        if !is_an_agent(key) {
            return Ok(());
        }
        self.seat(key, value).map(drop).map_err(Error::Invalid)
    }
}

/// The first sentence of a text in Markdown that is no title, without its signs.
fn first_sentence(text: &str) -> Option<String> {
    let mut lines = text.lines().map(str::trim).peekable();
    if lines.next_if_eq(&"---").is_some() {
        lines.by_ref().find(|line| *line == "---");
    }
    let is_empty = |line: &&str| line.is_empty() || line.starts_with(['#', '<']);
    let words = lines.skip_while(is_empty).take_while(|line| !is_empty(line));
    let words = words.collect::<Vec<_>>().join(" ").replace(['*', '`'], "");
    let words = words.trim_start_matches(['-', '>', ' ']);
    let end = words.find(". ").map_or(words.len(), |end| end + 1);
    let sentence = &words[..end];
    match sentence.char_indices().nth(LONGEST_JOB) {
        Some((end, _)) => Some(format!("{}…", sentence[..end].trim_end())),
        None => Some(sentence.to_owned()).filter(|sentence| !sentence.is_empty()),
    }
}

/// Refuses one that only sees, unless this is a question under a page.
pub(crate) fn only_answers(who: &Who, place: Sees, task: &Task) -> Result<(), Error> {
    if place == Sees::Sees && task.under.is_none() {
        return Err(Error::OnlySees { agent: who.name.clone(), what: "work on a task that is no question" });
    }
    Ok(())
}

/// Whether this is the key of an agent, and not of something below it.
pub(crate) fn is_an_agent(key: &Key) -> bool {
    key.as_str().strip_prefix("agents/").is_some_and(|name| !name.contains('/'))
}

/// The agents among these names.
pub(crate) fn agents_in<'a>(names: impl Iterator<Item = &'a Key>) -> BTreeSet<Key> {
    names.filter(|name| is_an_agent(name)).cloned().collect()
}

/// How long ago an agent can have asked for something and is not called quiet: a day, and two hours for one that comes
/// once a day at another time.
const QUIET: i64 = 26 * 3_600_000;

/// Whether an agent that was last heard from then is quiet now.
pub fn is_quiet(heard_at: Option<Timestamp>, now: Timestamp) -> bool {
    heard_at.is_none_or(|at| now.as_millis() - at.as_millis() > QUIET)
}
