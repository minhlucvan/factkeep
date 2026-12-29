//! What people said yes to in a kind, wherever it stood when they did.
//!
//! The fact about it is named by the address of the kind, and a kind can get another one. So each version of that fact
//! belongs to the kind that stood there when it was written, and to no other that came later. Everybody who asks whether a
//! rule or a check has a yes asks here.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    At, Collection, CommitId, Key, Mark, Marks, Record, Store, StoreError, Version, place_of_views, views_of,
};
use factkeep_core::{ApprovedCheck, HeldCheck, approved_check};

use crate::has_of_kind;

/// What people said yes to in one kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Yeses {
    /// Each yes, by the id of its sentence or its check.
    pub marks: Marks,
    /// The version of the fact at the address of now, also if it is about another kind that stood there before.
    pub version: Option<Version>,
    /// Those that only stand at an address that the kind left. Nobody acted by them since.
    pub left: BTreeSet<String>,
}

/// Whether the sentence or the check is still there that has this yes.
#[must_use]
pub fn has_what_it_approves(now: &Collection, id: &str) -> bool {
    match id.strip_prefix(Mark::CHECK) {
        Some(id) => now.kind.checks.iter().any(|one| one.id == id),
        None => now.kind.does.iter().any(|one| one.id == id),
    }
}

/// What people said yes to in the kind that stands at this address in the store.
///
/// # Errors
///
/// If the store cannot be read.
pub async fn yeses_of_kind<S: Store>(store: &S, kind: &Key) -> Result<Yeses, StoreError> {
    let views = views_of(Some(kind));
    let versions = store.history(std::slice::from_ref(&views), At::Latest).await?.pop().unwrap_or_default();
    // A store leads on from an address that was left, and nothing stands there any more.
    let ends = versions.first().zip(versions.last()).filter(|(_, newest)| *newest.now() == views);
    let Some((first, newest)) = ends else { return Ok(Yeses::default()) };
    let (mut stood, mut since) = (Vec::new(), first.commit);
    for left in &newest.addresses {
        stood.extend(place_of_views(&left.key).map(|place| (Marks::key(&place), since, left.commit)));
        since = left.commit;
    }
    let here = Marks::key(kind);
    stood.push((here.clone(), since, CommitId(u64::MAX)));
    let keys: Vec<Key> =
        stood.iter().map(|(at, ..)| at.clone()).collect::<BTreeSet<_>>().into_iter().collect();
    let found = store.get_many(&keys, At::Latest).await?;
    let known: Vec<Record> =
        keys.iter().zip(found).filter_map(|(key, one)| one.filter(|one| one.key == *key)).collect();
    let find = |at: &Key| known.iter().find(|one| one.key == *at);
    let mut all = Yeses { version: find(&here).map(|one| one.version), ..Yeses::default() };
    for (place, (at, since, until)) in stood.iter().enumerate() {
        let Some(there) = find(at) else { continue };
        // The commit that moves a kind away can bring another one here.
        let found = if there.commit < *until {
            Some(there.clone())
        } else {
            let versions =
                store.history(std::slice::from_ref(at), At::Latest).await?.pop().unwrap_or_default();
            versions.into_iter().rev().find(|one| one.commit < *until)
        };
        let marks = found.filter(|one| one.commit >= *since).and_then(|one| Marks::read(&one.fact));
        let is_here = place + 1 == stood.len();
        for (id, mark) in marks.unwrap_or_default().0 {
            if is_here {
                all.left.remove(&id);
            } else {
                all.left.insert(id.clone());
            }
            all.marks.0.insert(id, mark);
        }
    }
    if !all.left.is_empty() {
        let now = Collection::read(&newest.fact).and_then(Result::ok).unwrap_or_default();
        let left = &all.left;
        all.marks.0.retain(|id, _| !left.contains(id) || has_what_it_approves(&now, id));
        all.left.retain(|id| has_what_it_approves(&now, id));
    }
    Ok(all)
}

/// What a person read when they said yes to each check of the kind that stands at this address: the kind as it was then,
/// by the id of the check.
///
/// A yes ends when its check is taken away. One that comes back with the same id is another one.
///
/// # Errors
///
/// If the store cannot be read.
pub async fn approved_checks<S: Store>(
    store: &S,
    kind: &Key,
) -> Result<BTreeMap<String, Collection>, StoreError> {
    let marks = yeses_of_kind(store, kind).await?.marks;
    let yeses: Vec<(String, Version)> = marks
        .0
        .iter()
        .filter(|(_, mark)| mark.yes.is_some())
        .filter_map(|(id, mark)| Some((id.strip_prefix(Mark::CHECK)?.to_owned(), mark.approval)))
        .collect();
    if yeses.is_empty() {
        return Ok(BTreeMap::new());
    }
    let versions = store.history(&[views_of(Some(kind))], At::Latest).await?.pop().unwrap_or_default();
    let read = |record: &Record| Collection::read(&record.fact).and_then(Result::ok);
    let approved = yeses.into_iter().filter_map(|(id, version)| {
        let mut then = read(versions.iter().find(|one| one.version == version)?)?;
        let is_there = |one: &Collection| one.kind.checks.iter().any(|check| check.id == id);
        // What nobody can read says nothing of it.
        let later = versions.iter().filter(|one| one.version > version).filter_map(read);
        if !later.into_iter().all(|one| is_there(&one)) {
            return None;
        }
        then.properties = has_of_kind(kind, then.properties);
        Some((id, then))
    });
    Ok(approved.collect())
}

/// How the approved checks of a kind stand which is like this now. Give it with the things that come with Factkeep.
#[must_use]
pub fn checks_now(now: &Collection, approved: &BTreeMap<String, Collection>) -> Vec<ApprovedCheck> {
    let ids = now.kind.checks.iter().map(|one| &one.id);
    ids.filter_map(|id| approved_check(now, approved.get(id)?, id)).collect()
}

/// Only those that hold the pages of the kind: see [`checks_now`].
#[must_use]
pub fn held_checks(now: &Collection, approved: &BTreeMap<String, Collection>) -> Vec<HeldCheck> {
    checks_now(now, approved).into_iter().filter_map(ApprovedCheck::held).collect()
}
