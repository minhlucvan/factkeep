//! Who wrote each value of a page, from what, and what waits there: worked out from the versions of the page.

use std::cell::OnceCell;
use std::collections::BTreeMap;

use factkeep_app::words_of;
use factkeep_contract::{Author, Key, Property, Recipe, Record, Suggestion, Version};
use factkeep_review::{Began, Field, fields, value_since, value_story};
use factkeep_team::WaitingValue;
use factkeep_team::shapes::{TakeValue, ValueFrom, ValueStory, ValueThen, ValueWaits};
use pollster::block_on;
use serde_json::json;

use crate::app;
use crate::caller::Caller;
use crate::collection::{meant_there, told};
use crate::editor::{self, gone};
use crate::holds;
use crate::properties::{by_now, meant};
use crate::refused::Refused;
use crate::today::may_change;

/// How many earlier values a story tells.
const MOST_BEFORE: usize = 20;

/// Each version of a page that has a text. Its fields are read once, and only if someone asks for them.
pub(crate) struct Texts<'a> {
    records: Vec<&'a Record>,
    says: Vec<OnceCell<Vec<Field>>>,
}

impl<'a> Texts<'a> {
    pub(crate) fn of(history: &'a [Record]) -> Self {
        let records: Vec<_> = history.iter().filter(|record| words_of(&record.fact).is_some()).collect();
        let says = records.iter().map(|_| OnceCell::new()).collect();
        Self { records, says }
    }

    fn said(&self, at: usize) -> &[Field] {
        let read = || self.records.get(at).and_then(|record| words_of(&record.fact)).map(fields);
        self.says.get(at).map(|said| &said.get_or_init(|| read().unwrap_or_default())[..]).unwrap_or_default()
    }

    /// The version that wrote the value of now, if there is one. It reads back to that one and no further.
    pub(crate) fn wrote(&self, property: &Property) -> Option<&'a Record> {
        let last = self.records.len().checked_sub(1)?;
        let back = value_since(property, (0..=last).rev().map(|at| self.said(at)))?;
        self.records.get(last - back).copied()
    }

    fn all(&self) -> Vec<Vec<Field>> {
        (0..self.records.len()).map(|at| self.said(at).to_vec()).collect()
    }
}

/// The values that wait on this page, as people see them.
pub(crate) fn waiting(
    caller: &Caller,
    page: &Key,
    properties: &[Property],
) -> Result<BTreeMap<String, Vec<ValueWaits>>, Refused> {
    let mut all: BTreeMap<String, Vec<ValueWaits>> = BTreeMap::new();
    let found = block_on(caller.workspace.team.waiting_values(&caller.who, page, properties))?;
    for WaitingValue { field, held, by, at, why, what } in found {
        let held = meant(properties, &field).map_or_else(|| held.clone(), |property| by_now(property, &held));
        all.entry(field).or_default().push(ValueWaits {
            held: json!(told(&held)),
            by: Author { agent: Some(by.to_string()), ..Author::default() },
            at,
            from: (!why.is_empty()).then_some(ValueFrom::Said(why)),
            what: what.key,
            version: what.version,
        });
    }
    Ok(all)
}

/// Where the values of some versions come from. Nothing is guessed: a version that says nothing has no source.
struct Sources {
    tasks: BTreeMap<Version, ValueFrom>,
    folders: BTreeMap<Version, Key>,
}

impl Sources {
    fn of(caller: &Caller, page: &Key, history: &[Record]) -> Result<Self, Refused> {
        let made = app::made(caller, page)?.made.into_iter().filter(|one| caller.may_see(&one.origin.task));
        let tasks = made.filter_map(|one| {
            Some((one.origin.version, ValueFrom::Task { key: one.origin.task, title: one.title? }))
        });
        Ok(Self { tasks: tasks.collect(), folders: holds::folders(caller, history)? })
    }

    fn from(&self, record: &Record) -> Option<ValueFrom> {
        if let Some(Recipe::Formula { words }) = &record.made {
            return Some(ValueFrom::Said(words.clone()));
        }
        // A value that a person took says who proposed it and why.
        let is_taken = |source: &str| source.starts_with(Suggestion::SCOPE);
        let taken = record.fact.evidence.iter().find(|from| is_taken(&from.source));
        if let Some(words) = taken.and_then(|from| from.quote.clone()) {
            return Some(ValueFrom::Said(words));
        }
        let folder = || self.folders.contains_key(&record.version).then_some(ValueFrom::Folder);
        self.tasks.get(&record.version).cloned().or_else(folder)
    }
}

/// The story of one value.
pub(crate) fn story(caller: &Caller, key: &Key, name: &str) -> Result<ValueStory, Refused> {
    let history = editor::history(caller, key)?;
    let first = history.first().ok_or_else(|| gone(key))?;
    let key = history.last().map_or(key, Record::now);
    let properties = meant_there(caller, key, None)?;
    let undescribed = Property::by_word(name);
    let property = meant(&properties, name).unwrap_or(&undescribed);
    let versions = Texts::of(&history);
    let mut all = value_story(property, &versions.all());
    let waits =
        waiting(caller, key, std::slice::from_ref(property))?.remove(&property.field).unwrap_or_default();
    if all.is_empty() && waits.is_empty() && meant(&properties, name).is_none() {
        return Err(Refused::not_found(format!(
            "`{key}` never had a property `{name}`: take a name from its properties"
        )));
    }
    let sources = Sources::of(caller, key, &history)?;
    let then = |record: &Record, held| ValueThen {
        held,
        by: record.by.clone(),
        at: record.recorded_at,
        version: record.version,
        from: sources.from(record),
    };
    let told_one = |Began { at, held }: Began| Some(then(versions.records.get(at)?, json!(told(&held))));
    let now = all.pop().and_then(told_one).unwrap_or_else(|| then(first, json!(null)));
    let more = all.len() > MOST_BEFORE;
    Ok(ValueStory {
        name: property.field.clone(),
        called: property.called().to_owned(),
        now,
        before: all.into_iter().rev().take(MOST_BEFORE).filter_map(told_one).collect(),
        more,
        used_in: Vec::new(),
        waits,
    })
}

/// Takes one waiting value, or says no to it.
pub(crate) fn take(caller: &Caller, key: &Key, ask: &TakeValue) -> Result<Version, Refused> {
    may_change(caller, key)?;
    let properties = meant_there(caller, key, None)?;
    let undescribed = Property::by_word(&ask.name);
    let property = meant(&properties, &ask.name).unwrap_or(&undescribed);
    let ask = TakeValue { key: key.clone(), ..ask.clone() };
    Ok(block_on(caller.workspace.team.take_value(&caller.who, &ask, property))?.version)
}
