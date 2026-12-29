//! What changed in the page that a line is about.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use factkeep_contract::{Artifact, At, Body, CommitId, Dependency, Key, Record, Store, StoreError};
use factkeep_review::FieldChange;
use factkeep_team::shapes::SeenBy;
use pollster::block_on;
use schemars::JsonSchema;
use serde::Serialize;

use crate::caller::Caller;
use crate::comparing::{PropertyChanged, PropertyNames};
use crate::holds::{body, changes, is_own};
use crate::kept;
use crate::refused::Refused;

/// So many values stand in one line.
const SHOWN: usize = 3;

/// What changed in a page, as data. Whoever shows it finds the words.
#[derive(JsonSchema, Serialize)]
pub(crate) struct ChangedPage {
    /// The properties that hold something else, by name, at most three.
    values: Vec<PropertyChanged>,
    /// How many more there are.
    more: usize,
    /// Whether the title or the text changed. If no value did, only that did.
    text: bool,
}

/// A version of a page that a line is about.
pub(crate) struct Wrote {
    pub(crate) page: Dependency,
    pub(crate) before: Before,
}

/// With which version to compare it.
pub(crate) enum Before {
    /// The last one that whoever asks saw, or of their own.
    Seen(Rc<Seen>),
    /// The one before the act. All that a task wrote until then is one act.
    Act(Option<Key>),
}

/// What a person has seen. A page stands in it by what it is, so only its record says up to where that is.
pub(crate) struct Seen {
    pub(crate) pages: SeenBy,
    /// The same for the values of a page by themselves, such as with a yes.
    pub(crate) values: BTreeMap<Key, CommitId>,
    /// After a backup the store can be behind what they saw, and then that does not count.
    pub(crate) newest: CommitId,
}

impl Seen {
    fn of(&self, page: &Record) -> CommitId {
        let (key, id) = (page.now(), page.id.as_ref());
        let values = self.values.get(&kept::name(id, key)).copied().filter(|upto| *upto <= self.newest);
        self.pages.of(key, id, self.newest).max(values.unwrap_or_default())
    }
}

/// Tells it for each of these lines, which are those that are shown. All versions come in one call.
///
/// A line whose versions cannot be read tells nothing of this, and takes nothing from the others.
pub(crate) fn what_changed(
    caller: &Caller,
    lines: &[Option<&Wrote>],
) -> Result<Vec<Option<ChangedPage>>, Refused> {
    let keys = lines.iter().flatten().map(|wrote| wrote.page.key.clone()).collect();
    let versions = versions_of(caller, keys)?;
    let changed = lines.iter().map(|line| {
        let wrote = (*line)?;
        let (before, now) = both(caller, wrote, versions.get(&wrote.page.key)?)?;
        compare(caller, before, now).transpose()
    });
    changed.map(Option::transpose).collect()
}

/// Every version of these pages. It asks a second time only if something is damaged, and then without that.
fn versions_of(caller: &Caller, mut keys: BTreeSet<Key>) -> Result<BTreeMap<Key, Vec<Record>>, Refused> {
    let store = caller.store();
    while !keys.is_empty() {
        let asked: Vec<Key> = keys.iter().cloned().collect();
        match block_on(store.history(&asked, At::Latest)) {
            Err(StoreError::Unreadable(bad)) if bad.iter().any(|one| keys.contains(&one.key)) => {
                keys.retain(|key| !bad.iter().any(|one| one.key == *key));
            }
            // A store leads on from an address that a page left. The line is not about what is there.
            found => {
                let found = asked.into_iter().zip(found?);
                let stands = |(key, all): &(Key, Vec<Record>)| all.last().is_some_and(|one| one.now() == key);
                return Ok(found.filter(stands).collect());
            }
        }
    }
    Ok(BTreeMap::new())
}

/// The version that the line is about, and the one to compare it with. Nothing later is looked at.
fn both<'a>(caller: &Caller, wrote: &Wrote, versions: &'a [Record]) -> Option<(&'a Record, &'a Record)> {
    let place = versions.iter().position(|one| one.version == wrote.page.version)?;
    let (older, now) = (&versions[..place], &versions[place]);
    let before = match &wrote.before {
        Before::Seen(seen) => {
            let upto = seen.of(versions.last()?);
            older.iter().rfind(|one| one.commit <= upto || is_own(caller, &one.by))
        }
        Before::Act(None) => older.last(),
        Before::Act(Some(task)) => older.iter().rfind(|one| !is_made_for(one, task)),
    };
    Some((before?, now))
}

fn is_made_for(record: &Record, task: &Key) -> bool {
    record.fact.evidence.iter().any(|from| from.source == task.as_str())
}

fn compare(caller: &Caller, before: &Record, now: &Record) -> Result<Option<ChangedPage>, Refused> {
    let page = &now.key;
    let read = |record: &Record| Artifact::read(&record.fact)?.ok();
    let Some((before, now)) = read(before).zip(read(now)) else { return Ok(None) };
    let (mut values, is_other) = match (&before.body, &now.body) {
        (Body::Markdown(before), Body::Markdown(now)) => {
            let values = changes(before, now);
            // A remark above the text is no property, and it is all that changed then.
            let is_other =
                body(before).trim_start() != body(now).trim_start() || values.is_empty() && before != now;
            (values, is_other)
        }
        (before, now) => (Vec::new(), before != now),
    };
    let text = is_other || before.title != now.title;
    let more = values.len().saturating_sub(SHOWN);
    values.truncate(SHOWN);
    let values: Vec<PropertyChanged> = match (&before.body, &now.body) {
        (Body::Markdown(before), Body::Markdown(now)) if !values.is_empty() => {
            let names = PropertyNames::of(caller, page, [before, now])?;
            let one = |(name, was, now)| names.changed(FieldChange { name, was, now });
            values.into_iter().map(one).collect()
        }
        _ => Vec::new(),
    };
    Ok((text || !values.is_empty()).then_some(ChangedPage { values, more, text }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use factkeep_contract::{Author, Fact, FactId, Kind, Status, Timestamp, Value, Version};

    #[test]
    fn what_was_seen_after_a_backup_does_not_count() {
        let at = Timestamp::from_millis(0).unwrap();
        let id = FactId::begun(CommitId(1), at, &Key::parse("teas/green").unwrap());
        let page = Record {
            trashed: false,
            since: Vec::new(),
            id: Some(id.clone()),
            key: Key::parse("teas/green").unwrap(),
            version: Version(1),
            commit: CommitId(1),
            recorded_at: at,
            by: Author::default(),
            made: None,
            addresses: Vec::new(),
            before: Vec::new(),
            fact: Fact::new(Value::Null, Kind::Asserted, Status::Proposed),
        };
        let upto = |pages: u64, values: u64| {
            let pages = BTreeMap::from([(id.address(), CommitId(pages))]);
            let values = BTreeMap::from([(id.address(), CommitId(values))]);
            Seen {
                pages: SeenBy { upto: CommitId(2), pages, ..SeenBy::default() },
                values,
                newest: CommitId(5),
            }
            .of(&page)
            .0
        };
        assert_eq!([upto(3, 4), upto(4, 3)], [4, 4], "the later one counts");
        assert_eq!([upto(3, 9), upto(9, 3), upto(9, 9)], [3, 3, 2], "9 is not there any more");
    }
}
