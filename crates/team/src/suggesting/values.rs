//! One value that waits in a suggestion, taken or refused by itself where it stands.
//!
//! A suggestion of other words waits until a person has read what they led to. A value has no such results: whoever sees it
//! on its page sees all of it. So it can be taken at once, and nothing else of the suggestion is taken with it.

use std::cmp::Reverse;

use factkeep_app::fits_their_kinds;
use factkeep_contract::{
    Artifact, Body, Dependency, Fact, Key, Property, SaidOfTry, Store, Suggestion, Timestamp, Tried, TryAct,
    TryState, Wrote,
};
use factkeep_core::{FieldValue, OnlyPeople, stand_without, value_alone};

use super::{Found, moved, next, saw_page, sources};
use crate::Error;
use crate::shapes::{Role, TakeValue, Who};
use crate::team::{ROUNDS, Team};

/// A value that an agent proposes, and nobody has decided about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingValue {
    /// The word of the property.
    pub field: String,
    /// The value.
    pub held: FieldValue,
    /// The agent.
    pub by: Key,
    /// When it began.
    pub at: Timestamp,
    /// Why, in its words.
    pub why: String,
    /// The suggestion.
    pub what: Dependency,
}

/// The edit of a suggestion that writes this value and nothing else, and the page after it.
fn edit_of<'a>(
    one: &'a Suggestion,
    property: &Property,
    text: &str,
) -> Option<(usize, &'a Tried, FieldValue)> {
    let edits: Vec<(&str, &str)> = one.edits.iter().map(|edit| (&*edit.old, &*edit.new)).collect();
    let mut all = one.edits.iter().enumerate().filter(|(at, _)| stand_without(text, &edits, *at));
    all.find_map(|(at, edit)| Some((at, edit, value_alone(property, text, &edit.old, &edit.new)?)))
}

/// The page of a suggestion and its text, if it is a page of text that is not in the trash.
fn text_of(found: &Found) -> Result<Option<(Artifact, String)>, Error> {
    let artifact = Artifact::read(&found.page.newest()?.fact).and_then(Result::ok);
    Ok(artifact.filter(|page| !page.trashed && found.one.path.is_none()).and_then(|page| {
        let Body::Markdown(text) = &page.body else { return None };
        let text = text.clone();
        Some((page, text))
    }))
}

impl<S: Store> Team<S> {
    /// The values of these properties that wait on a page. Needs `read`.
    pub async fn waiting_values(
        &self,
        who: &Who,
        page: &Key,
        properties: &[Property],
    ) -> Result<Vec<WaitingValue>, Error> {
        self.may(who, Role::Read, "looking at what waits")?;
        self.refresh().await?;
        let mut open = self.index().tries();
        open.retain(|one| one.page == *page && one.one.state() == TryState::Open);
        let mut waiting = Vec::new();
        for one in open {
            let found = self.find_try(who, &one.key).await?;
            let Some((_, text)) = text_of(&found)? else { continue };
            for property in properties {
                let Some((_, _, held)) = edit_of(&found.one, property, &text) else { continue };
                waiting.push(WaitingValue {
                    field: property.field.clone(),
                    held,
                    by: found.agent.clone(),
                    at: found.first.recorded_at,
                    why: found.one.why.clone(),
                    what: Dependency::new(found.key.clone(), found.version),
                });
            }
        }
        waiting.sort_by_key(|one| Reverse(one.at));
        Ok(waiting)
    }

    /// Says yes or no to one value that waits. Gives the page as it is after that.
    pub async fn take_value(
        &self,
        who: &Who,
        ask: &TakeValue,
        property: &Property,
    ) -> Result<Dependency, Error> {
        self.may(who, Role::Approve, OnlyPeople::DecideTry.words())?;
        for _ in 0..ROUNDS {
            let found = self.find_try(who, &ask.what).await?;
            self.decides(who, &found.agent)?;
            if found.page.key != ask.key {
                return Err(Error::NotFound(ask.what.clone()));
            }
            if found.version != ask.version {
                return Err(moved(&found.key, ask.version, found.version));
            }
            saw_page(&found.page, Some(ask.saw))?;
            let waits = text_of(&found)?.filter(|_| found.one.state() == TryState::Open);
            let waits = waits.and_then(|(page, text)| {
                let (at, edit, _) = edit_of(&found.one, property, &text)?;
                let text = text.replacen(&edit.old, &edit.new, 1);
                Some((at, Artifact { body: Body::Markdown(text), asks: None, ..page }))
            });
            let Some((at, artifact)) = waits else {
                return Err(Error::Invalid(format!(
                    "no value of `{}` waits there: open the page again and look at what does",
                    ask.name
                )));
            };
            let newest = found.page.newest()?;
            let (mut writes, mut expected, mut wrote) = (Vec::new(), vec![found.expected()], None);
            if ask.yes {
                let words = format!("{} proposed it: {}", found.agent, found.one.why);
                let mut fact = Fact { value: artifact.to_value(), ..newest.fact.clone() };
                fact.evidence = sources(&newest.fact.evidence, &found, words);
                let approved = found.page.approved().unwrap_or(false);
                let (new, unmoved) = self.written(who, &found.page, fact, approved)?;
                fits_their_kinds(self.store(), &new, Key::clone).await?;
                writes = new;
                expected.extend(unmoved);
                expected.extend(self.unlocked(std::slice::from_ref(&found.page.key), None).await?);
                wrote = Some(Wrote { version: next(newest.version), before: newest.version });
            }
            let mut one = found.one.clone();
            if one.edits.len() > 1 {
                one.edits.remove(at);
            } else {
                let (act, text) =
                    if ask.yes { (TryAct::Yes, "") } else { (TryAct::No, "A person said no to this value.") };
                one.said = Some(SaidOfTry {
                    act,
                    by: who.name.to_string(),
                    at: self.now(),
                    text: text.into(),
                    wrote,
                });
            }
            writes.insert(0, found.write(&one));
            if self.commit(who, writes, expected).await?.is_some() {
                let version = if ask.yes { next(newest.version) } else { newest.version };
                return Ok(Dependency::new(found.page.key, version));
            }
        }
        Err(Error::Busy)
    }
}
