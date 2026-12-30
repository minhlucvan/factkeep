//! Throwing away what a person approved, and bringing back what a person threw away.
//!
//! Whoever may not decide that only asks. Their version keeps the words that stood there and says what they want, so the
//! page stays in every list, and it waits for a yes like each other change of an approved page. The answer of a person
//! writes the next version, together with the decision about it.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, Artifact, Asks, At, Dependency, Expected, Fact, Key, Kind, Mandate, Record, Review, Status, Store,
    Value, Version, Write, is_type,
};
use factkeep_core::{Approval, approval, artifacts, by_a_person, is_all_their_own};

use crate::asking::is_agent;
use crate::placing::{Placed, approved};
use crate::shapes::{Role, Who};
use crate::team::{Team, role};
use crate::{Error, Moved};

/// What someone wants to write as a page.
pub(crate) struct Wanted<'a> {
    /// Where it should stand.
    pub key: &'a Key,
    /// Where the page stands now, if it does.
    pub stood: Option<&'a Key>,
    pub value: &'a Value,
}

/// What is written instead of what someone sent.
pub(crate) struct Instead {
    pub value: Value,
    /// The version that stood there, if this only asks for something. Then all but the question stays as it was.
    pub before: Option<Fact>,
}

/// What becomes of the pages that someone writes, by their keys. All others are written as they are.
#[derive(Default)]
pub(crate) struct AskFirst {
    pub instead: BTreeMap<Key, Instead>,
    pub expected: Vec<Expected>,
}

impl AskFirst {
    /// The pages that wait now and did not go anywhere.
    pub fn waits(&self) -> BTreeSet<&Key> {
        self.instead.iter().filter(|(_, one)| one.before.is_some()).map(|(key, _)| key).collect()
    }

    /// What is written for these. Each stays at its place in the list.
    pub fn put(&self, writes: &[Write]) -> Vec<Write> {
        let put = |write: &Write| {
            let Some(Instead { value, before }) = self.instead.get(&write.key) else { return write.clone() };
            let mut new = write.clone();
            if let Some(before) = before {
                new.fact = Fact { status: write.fact.status, ..before.clone() };
            }
            new.fact.value.clone_from(value);
            new
        };
        writes.iter().map(put).collect()
    }
}

/// The page in this value, if it is one.
fn page_in(value: &Value) -> Option<Artifact> {
    Artifact::read(&Fact::new(value.clone(), Kind::Derived, Status::Proposed))?.ok()
}

fn is_trashed(value: &Value) -> bool {
    value["_artifact"]["trashed"] == true
}

fn unmoved(key: &Key, versions: &[Record]) -> Expected {
    Expected { key: key.clone(), version: versions.last().map(|record| record.version) }
}

impl<S: Store> Team<S> {
    /// Finds out which of these pages someone may only ask about: an agent, and a person who may not approve, for the
    /// trash of what has a yes, and an agent for the page of open work and for what a person put there. Everything else
    /// goes as it came, but without a question that someone wrote by hand.
    pub(crate) async fn ask_first(
        &self,
        who: &Who,
        wanted: Vec<Wanted<'_>>,
        known: Option<&BTreeMap<Key, Record>>,
    ) -> Result<AskFirst, Error> {
        let (agent, may_not) = (is_agent(who), role(who) < Role::Approve);
        let mut first = AskFirst::default();
        let is_page = |one: &Wanted<'_>| one.value.get("_artifact").is_some();
        let has_mark = |value: &Value| !value["_artifact"]["asks"].is_null();
        // Most are pages of a person that stay where they are, and cost nothing here.
        let may_only_ask = |value: &Value| if is_trashed(value) { may_not } else { agent };
        let concerns = |one: &Wanted<'_>| has_mark(one.value) || may_only_ask(one.value);
        let wanted: Vec<Wanted<'_>> =
            wanted.into_iter().filter(|one| is_page(one) && concerns(one)).collect();
        if wanted.is_empty() {
            return Ok(first);
        }
        let read;
        let known = if let Some(known) = known {
            known
        } else {
            read = self.newest(wanted.iter().filter_map(|one| one.stood.cloned()).collect()).await?;
            &read
        };
        for Wanted { key, stood, value } in wanted {
            let now = stood.and_then(|stood| Some((stood, known.get(stood)?)));
            if now.is_some_and(|(_, now)| now.fact.value == *value) {
                continue;
            }
            let before = now.and_then(|(at, now)| Some((at, now, Artifact::read(&now.fact)?.ok()?)));
            let turns = before.as_ref().is_some_and(|(_, _, page)| page.trashed != is_trashed(value));
            // Nobody asks for what an agent cannot have at all: whoever writes refuses that.
            let is_refused = agent && is_type(key) && is_trashed(value);
            if let Some((at, now, page)) = before.filter(|_| turns && !is_refused && may_only_ask(value)) {
                let both = [at.clone(), Review::decision_key(at)];
                let histories = self.store().history(&both, At::Latest).await?;
                let [versions, decisions] = histories.as_slice() else {
                    return Err(Error::NotFound(at.clone()));
                };
                // Someone was faster, and then all is looked at again.
                first.expected.extend([
                    Expected { key: both[0].clone(), version: Some(now.version) },
                    unmoved(&both[1], decisions),
                ]);
                // The yes to a page of work stands in its task, because a person handed it over.
                let is_order = agent && is_trashed(value) && {
                    self.refresh().await?;
                    self.index().is_order(at)
                };
                if let Some(page) = asking(agent, is_order, versions, decisions, page, value, key)? {
                    let instead = Instead { value: page.to_value(), before: Some(now.fact.clone()) };
                    first.instead.insert(key.clone(), instead);
                    continue;
                }
            }
            if has_mark(value)
                && let Some(page) = page_in(value)
            {
                let value = Artifact { asks: None, ..page }.to_value();
                first.instead.insert(key.clone(), Instead { value, before: None });
            }
        }
        Ok(first)
    }

    /// The same for writes that are no push. A decision that somebody writes by hand answers no question, because the page
    /// would not follow it.
    pub(crate) async fn ask_first_of(&self, who: &Who, writes: &[Write]) -> Result<AskFirst, Error> {
        let mut judged = BTreeMap::new();
        for write in writes.iter().filter(|write| write.from.is_none()) {
            let said = Review::read(&write.fact).and_then(Result::ok);
            let decides =
                said.is_some_and(|said| matches!(said.act, Act::Approve | Act::Refuse | Act::LetOn));
            if let Some(of) = Review::decides(&write.key).filter(|_| decides) {
                judged.insert(of, write);
            }
        }
        if !judged.is_empty() {
            let pages = self.newest(judged.keys().cloned().collect()).await?;
            let is_about = |of: &Key, page: &Record| {
                judged[of].fact.rests_on.iter().any(|link| link.version == page.version)
            };
            let asks =
                |(of, page): &(&Key, &Record)| Artifact::asks(&page.fact).is_some() && is_about(of, page);
            if let Some((of, _)) = pages.iter().find(asks) {
                return Err(Error::Invalid(format!(
                    "`{of}` waits for an answer about the trash, and this decision alone would not move it: answer in \
                     Today, or with `factkeep approve` or `factkeep refuse` and its version"
                )));
            }
        }
        let wanted = writes.iter().map(|write| Wanted {
            key: &write.key,
            stood: (!write.anew).then(|| write.from.as_ref().unwrap_or(&write.key)),
            value: &write.fact.value,
        });
        self.ask_first(who, wanted.collect(), None).await
    }

    /// Writes what a person answered about the newest version of this page: the next version, and the decision about that
    /// one. An older version names the address where it was written, so `key` says where the page stands now.
    pub(crate) async fn page_answered(
        &self,
        who: &Who,
        key: &Key,
        (versions, decisions): (&[Record], &[Record]),
        act: Act,
    ) -> Result<Placed, Error> {
        let Some((record, asks)) = versions.last().and_then(|one| Some((one, Artifact::asks(&one.fact)?)))
        else {
            return Err(Error::Busy);
        };
        let Some(Ok(page)) = Artifact::read(&record.fact) else {
            return Err(Error::NotFound(key.clone()));
        };
        let (key, decision) = (key.clone(), Review::decision_key(key));
        // What stood there before somebody asked.
        let before = versions.iter().rposition(|one| Artifact::asks(&one.fact).is_none());
        let pages = artifacts(versions);
        let was_approved = approval(&pages, decisions, by_a_person) != Approval::Never;
        let is_yes = act == Act::Approve;
        let turned = |trashed| Fact {
            value: Artifact { asks: None, trashed, ..page.clone() }.to_value(),
            ..record.fact.clone()
        };
        let as_before = |trashed| before.map_or_else(|| turned(trashed), |at| versions[at].fact.clone());
        let (mut fact, says_yes, words) = match (asks, is_yes) {
            // The page of open work stays without a yes to its words, also if it comes back.
            (Asks::Trash, true) => (turned(true), was_approved, ""),
            (Asks::Trash, false) => {
                let (fact, is_approved) = match before {
                    Some(at) => {
                        let is_approved = self.counts_as_approved(who, &versions[..=at], decisions).await?;
                        (versions[at].fact.clone(), is_approved)
                    }
                    None => (turned(false), true),
                };
                (fact, is_approved, "Said no to the trash: it stays.")
            }
            // What a mandate allows is looked at by itself, so it waits for a yes of its own.
            (Asks::Back, true) => (
                turned(false),
                was_approved && !Mandate::is_place(&key),
                "Said yes to bringing it back from the trash.",
            ),
            (Asks::Back, false) => (as_before(true), was_approved, "Said no to bringing it back."),
        };
        let next = Dependency::new(key.clone(), Version(record.version.0 + 1));
        let mut expected = self.unlocked(std::slice::from_ref(&key), None).await?;
        expected.extend([
            Expected { key: key.clone(), version: Some(record.version) },
            unmoved(&decision, decisions),
        ]);
        let mut writes = Vec::new();
        if says_yes {
            fact.status = Status::Supported;
            let mut yes = approved(who, next.clone());
            words.clone_into(&mut yes.text);
            // Another page stood here, and what people said about it went along.
            let anew = !record.before.is_empty();
            writes.push(Write { anew, ..Write::new(decision, yes) });
        }
        writes.push(Write::new(key, fact));
        Ok(Placed { writes, expected, stands: Some(next), ..Placed::default() })
    }

    /// Whether nothing waited for this person in the last of these versions: it was approved, or all since the yes are
    /// their own words.
    async fn counts_as_approved(
        &self,
        who: &Who,
        versions: &[Record],
        decisions: &[Record],
    ) -> Result<bool, Error> {
        let Some(last) = versions.last() else { return Ok(false) };
        if crate::reviewing::is_approved(last.version, versions, decisions) {
            return Ok(true);
        }
        let brought = self.brought(versions).await?;
        let is_brought = |version| brought.contains_key(&version);
        Ok(is_all_their_own(versions, decisions, by_a_person, is_brought, who.name.as_str()))
    }
}

/// The page with the question that this write amounts to, or nothing if it may go as it is.
fn asking(
    agent: bool,
    is_order: bool,
    versions: &[Record],
    decisions: &[Record],
    page: Artifact,
    value: &Value,
    key: &Key,
) -> Result<Option<Artifact>, Error> {
    if !page.trashed {
        let has_a_yes =
            matches!(approval(&artifacts(versions), decisions, by_a_person), Approval::Version(_));
        return Ok((has_a_yes || is_order).then_some(Artifact { asks: Some(Asks::Trash), ..page }));
    }
    // Whoever wrote the first version of those in the trash put it there.
    let put = versions.iter().rev().take_while(|one| Artifact::is_trashed(&one.fact)).last();
    if !agent || !put.is_some_and(by_a_person) {
        return Ok(None);
    }
    let Some(new) = page_in(value) else { return Ok(None) };
    let (asks, from_file) = (page.asks, new.from_file.clone().or_else(|| page.from_file.clone()));
    if (Artifact { trashed: true, asks, from_file, ..new }) != page {
        return Err(Error::Invalid(format!(
            "a person put `{key}` into the trash, so an agent writes no other words there. Nothing was written. First \
             bring it back with the words that it has, and when a person said yes to that, change it"
        )));
    }
    Ok(Some(Artifact { asks: Some(Asks::Back), ..page }))
}

/// Refuses an answer to a version that is not the newest any more.
pub(crate) fn is_newest(key: &Key, saw: Version, versions: &[Record]) -> Result<(), Error> {
    match versions.last() {
        Some(newest) if newest.version == saw => Ok(()),
        newest => Err(Error::Conflict(vec![Moved {
            key: key.clone(),
            saw: Some(saw),
            now: newest.map(|newest| newest.version),
        }])),
    }
}
