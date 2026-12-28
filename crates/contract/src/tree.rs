//! The one tree in which every page, file and shortcut stands. Every store and every reader asks this, so none of them can
//! answer in its own way.

mod earlier;
mod plan;

use std::collections::{BTreeMap, HashMap, HashSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use self::earlier::{Did, Earlier, Meant};
pub use self::plan::{Asked, Planned, Refused};
use crate::{Author, CommitId, FactId, Key, Timestamp};

/// How many entries a search for an old address looks at. In 300 random spaces it was 16 at most.
const MOST: usize = 10_000;

/// How many items may stand above each other. An address of 500 characters has 250 parts at most. Every way up ends here,
/// so a damaged store gives an error and no loop that eats all memory.
const DEEPEST: usize = 1_000;

/// Where an item stands, as one entry says it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, JsonSchema, Serialize, Deserialize)]
pub struct Spot {
    /// The item above it. Without one it stands at the top of the space.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<FactId>,
    /// Its own name, which is one part of an address.
    pub name: Key,
    /// Whether it is in the trash by itself. All below it is there with it, and does not say so.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trashed: bool,
}

/// One change of the place of one item. A store only adds them. The newest one up to a commit says where the item stood
/// then.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Entry {
    /// The item.
    pub item: FactId,
    /// The item that this one points to, if it is a shortcut. It is the same in each entry of an item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<FactId>,
    /// Where it stood before. Without it the item is new.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<Spot>,
    /// Where it stands from this commit on.
    pub now: Spot,
    /// The commit.
    pub commit: CommitId,
    /// When the store recorded it.
    pub recorded_at: Timestamp,
    /// Who did it, as far as they said.
    #[serde(default, skip_serializing_if = "Author::is_empty")]
    pub by: Author,
}

/// What an author asks to change in the tree. An address of something that exists is the one before the commit.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    /// An item goes to another address, with all below it.
    Move {
        /// Where it stands.
        from: Key,
        /// Where it goes.
        to: Key,
    },
    /// A page in which nobody has written yet.
    Make {
        /// Its address.
        at: Key,
        /// It is meant that another item stood there before. Without this word that is refused.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        anew: bool,
    },
    /// A shortcut.
    Shortcut {
        /// Its own address.
        at: Key,
        /// The item it points to.
        to: Key,
        /// It is meant that another item stood there before.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        anew: bool,
    },
    /// An item goes into the trash, with all below it.
    Trash {
        /// Where it stands.
        at: Key,
    },
    /// An item comes back out of the trash.
    BringBack {
        /// The item, because two in the trash can have the same address.
        item: FactId,
        /// Another address, if it cannot go back to its own.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<Key>,
    },
}

/// What stands at `key` has not moved since a commit, nor has anything above it. Else the whole commit is refused.
///
/// It is what [`Expected`](crate::Expected) is for a version. Who checked a right, or read a page before they said yes,
/// names the commit at which they did.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Still {
    /// The address.
    pub key: Key,
    /// The commit that its author saw.
    pub since: CommitId,
}

/// Names an item, and no version of it. A type and a relation use it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pointer {
    /// The address as it was written. The item may have moved since.
    pub key: Key,
    /// The item. If it is there, it counts and not the address. The program that saves the pointer fills it in, except in
    /// a note of a vault, where only the address stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
}

/// Every entry up to a commit. It answers where each item stands, and where it stood at any commit before.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tree {
    items: HashMap<FactId, Item>,
    /// Everything that ever stood below an item, or at the top, by its name.
    ever: HashMap<Option<FactId>, BTreeMap<Key, Vec<FactId>>>,
    last: CommitId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Item {
    shortcut: Option<FactId>,
    /// The oldest first. There is always one.
    spots: Vec<(CommitId, Spot)>,
}

/// What one entry did to the address of its item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// Its address before the commit, or `None` if the item is new.
    pub was: Option<Key>,
    /// Its address after the commit.
    pub now: Key,
}

/// Entries that cannot follow those that a tree has.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "the entry of `{item}` in commit {commit} does not fit: {problem}. Read all entries again from the store"
)]
pub struct WrongEntry {
    item: FactId,
    commit: u64,
    problem: &'static str,
}

impl Tree {
    /// The newest commit that it has.
    pub fn last(&self) -> CommitId {
        self.last
    }

    /// Whether it has this item.
    pub fn has(&self, item: &FactId) -> bool {
        self.items.contains_key(item)
    }

    /// The item that this one points to, if it is a shortcut.
    pub fn shortcut(&self, item: &FactId) -> Option<&FactId> {
        self.items.get(item)?.shortcut.as_ref()
    }

    /// The first commit after this one that changed where an item stands, or how it is called.
    pub fn next_change(&self, item: &FactId, after: CommitId) -> Option<CommitId> {
        let spots = &self.items.get(item)?.spots;
        spots.get(spots.partition_point(|(commit, _)| *commit <= after)).map(|(commit, _)| *commit)
    }

    /// The tree as it is. What stands somewhere now stands there after every commit that added no entry, too.
    pub fn now(&self) -> Then<'_> {
        self.at(CommitId(u64::MAX))
    }

    /// The tree as it was after a commit. It knows nothing of anything later.
    pub fn at(&self, commit: CommitId) -> Then<'_> {
        Then { tree: self, at: commit }
    }

    /// The address of an item in a view by the public date. An item that was recorded later counts from its first entry.
    ///
    /// So two items can have one address here. Only who knows what the view shows can say which of them has it.
    pub fn public_address(&self, item: &FactId, at: CommitId) -> Option<Key> {
        self.address(item, |item| Some(spot_at(item, at).unwrap_or(&item.spots[0].1)))
    }

    /// Adds entries, the oldest first and each commit whole. Gives for each what it did to the address of its item.
    ///
    /// One entry after the other would name addresses where a page never stood. If a commit is refused, nothing of it is
    /// added, but the commits before it are.
    pub fn take(&mut self, entries: &[Entry]) -> Result<Vec<Step>, WrongEntry> {
        let mut steps = Vec::with_capacity(entries.len());
        for commit in entries.chunk_by(|one, next| one.commit == next.commit) {
            self.check(commit)?;
            let was: Vec<_> = commit.iter().map(|entry| self.now().address(&entry.item)).collect();
            for Entry { item, shortcut, now, commit, .. } in commit {
                let ever =
                    self.ever.entry(now.parent.clone()).or_default().entry(now.name.clone()).or_default();
                if !ever.contains(item) {
                    ever.push(item.clone());
                }
                let known = self.items.entry(item.clone());
                let item = known.or_insert_with(|| Item { shortcut: shortcut.clone(), spots: Vec::new() });
                item.spots.push((*commit, now.clone()));
                self.last = *commit;
            }
            for (entry, was) in commit.iter().zip(was) {
                steps.extend(self.now().address(&entry.item).map(|now| Step { was, now }));
            }
        }
        Ok(steps)
    }

    /// Refuses what would hang a reader or give two items one address. That a change is allowed was decided by the store.
    fn check(&self, commit: &[Entry]) -> Result<(), WrongEntry> {
        let after: HashMap<&FactId, &Entry> = commit.iter().map(|entry| (&entry.item, entry)).collect();
        let spot = |item: &FactId| {
            after.get(item).map(|entry| &entry.now).or_else(|| self.items.get(item).map(Item::newest))
        };
        let mut taken: HashMap<(&Option<FactId>, &Key), &FactId> = HashMap::new();
        for entry in commit {
            let Spot { parent, name, trashed } = &entry.now;
            let known = self.items.get(&entry.item);
            let others = self.ever.get(parent).and_then(|names| names.get(name)).into_iter().flatten();
            let is_taken = |other: &FactId| *other != entry.item && spot(other) == Some(&entry.now);
            let points = |item: &FactId| match after.get(item) {
                Some(entry) => entry.shortcut.is_some(),
                None => self.shortcut(item).is_some(),
            };
            let mut seen = HashSet::new();
            let mut above = Some(&entry.item);
            while let Some(item) = above.filter(|item| seen.insert(*item)) {
                above = spot(item).and_then(|spot| spot.parent.as_ref());
            }
            let problem = if entry.commit <= self.last {
                "that commit was read before"
            } else if after[&entry.item] != entry {
                "its commit has two for one item"
            } else if known.map(Item::newest) != entry.was.as_ref() {
                "the item stood somewhere else before"
            } else if known.is_some_and(|known| known.shortcut != entry.shortcut) {
                "whether an item is a shortcut never changes"
            } else if name.as_str().contains('/') {
                "a name is one part of an address"
            } else if parent.as_ref().is_some_and(|parent| spot(parent).is_none() || points(parent)) {
                "there is no page above it"
            } else if above.is_some() {
                "it would stand below itself"
            } else if seen.len() > DEEPEST {
                "too many pages stand above it"
            } else if !trashed
                && (others.clone().any(is_taken) || taken.insert((parent, name), &entry.item).is_some())
            {
                "another item has this address"
            } else {
                continue;
            };
            return Err(WrongEntry { item: entry.item.clone(), commit: entry.commit.0, problem });
        }
        Ok(())
    }

    /// The names from the top down to an item, if `spot` knows all of them.
    fn address<'a>(&'a self, item: &FactId, spot: impl Fn(&'a Item) -> Option<&'a Spot>) -> Option<Key> {
        let mut names = Vec::new();
        let mut above = Some(item);
        while let Some(item) = above {
            let spot = spot(self.items.get(item)?)?;
            names.push(spot.name.as_str());
            if names.len() > DEEPEST {
                return None;
            }
            above = spot.parent.as_ref();
        }
        names.reverse();
        Some(Key::known(names.join("/")))
    }
}

impl Item {
    fn newest(&self) -> &Spot {
        &self.spots[self.spots.len() - 1].1
    }

    fn upto(&self, at: CommitId) -> &[(CommitId, Spot)] {
        &self.spots[..self.spots.partition_point(|(commit, _)| *commit <= at)]
    }
}

fn spot_at(item: &Item, at: CommitId) -> Option<&Spot> {
    item.upto(at).last().map(|(_, spot)| spot)
}

/// What an address means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// This item stands there.
    Here(FactId),
    /// This one stood there last. It has another address now.
    Moved(FactId),
    /// This one stood there last. It is in the trash.
    Trashed(FactId),
    /// Nobody ever stood there.
    Nobody,
    /// So much stood there that the search was stopped.
    Unclear,
}

/// An item that stood at an address, not in the trash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stood {
    /// The item.
    pub item: FactId,
    /// The first and the last commit of each time that it was there, the oldest first. If it is there still, the last one
    /// is that of the view.
    pub times: Vec<(CommitId, CommitId)>,
}

/// The tree as it was after one commit.
#[derive(Clone, Copy, Debug)]
pub struct Then<'a> {
    tree: &'a Tree,
    at: CommitId,
}

impl<'a> Then<'a> {
    /// Where an item stands, or `None` if it was not there yet.
    pub fn spot(&self, item: &FactId) -> Option<&'a Spot> {
        spot_at(self.tree.items.get(item)?, self.at)
    }

    /// The whole address of an item, also of one in the trash.
    pub fn address(&self, item: &FactId) -> Option<Key> {
        self.tree.address(item, |item| spot_at(item, self.at))
    }

    /// The item and everything above it, the item first.
    pub fn line(&self, item: &FactId) -> impl Iterator<Item = (&'a FactId, &'a Spot)> + use<'a> {
        let then = *self;
        let first = self.tree.items.get_key_value(item).map(|(item, _)| item);
        std::iter::successors(first, move |item| then.spot(item)?.parent.as_ref())
            .map_while(move |item| Some((item, then.spot(item)?)))
            .take(DEEPEST + 1)
    }

    /// Whether an item is in the trash, by itself or with something above it. One whose way up does not end is no place to
    /// show, so it counts as there too.
    pub fn trashed(&self, item: &FactId) -> bool {
        let mut above = 0;
        self.line(item).any(|(_, spot)| {
            above += 1;
            spot.trashed || above > DEEPEST
        })
    }

    /// For each part of its address, the commit of the newest entry of what stands there. The top comes first.
    pub fn since(&self, item: &FactId) -> Vec<CommitId> {
        let newest = |(item, _): (&FactId, &Spot)| {
            self.tree.items[item].upto(self.at).last().map(|(commit, _)| *commit)
        };
        let mut since: Vec<CommitId> = self.line(item).filter_map(newest).collect();
        since.reverse();
        since
    }

    /// The item with this name below another one, or at the top.
    fn child(&self, parent: &Option<FactId>, name: &Key) -> Option<&'a FactId> {
        let ever = self.tree.ever.get(parent)?.get(name)?;
        ever.iter().find(|item| self.stands(item, parent, name))
    }

    fn stands(&self, item: &FactId, parent: &Option<FactId>, name: &Key) -> bool {
        self.spot(item).is_some_and(|spot| !spot.trashed && spot.parent == *parent && spot.name == *name)
    }

    /// The item that stands at exactly this address and is not in the trash.
    pub fn standing(&self, address: &Key) -> Option<FactId> {
        let mut above = None;
        for name in parts(address) {
            above = Some(self.child(&above, &name)?.clone());
        }
        above
    }

    /// What an address means: who stands at exactly this one, or else who stood there last.
    pub fn find(&self, address: &Key) -> Found {
        if let Some(item) = self.standing(address) {
            return Found::Here(item);
        }
        let Some(stood) = self.stood(address) else { return Found::Unclear };
        let last = stood.into_iter().max_by_key(|stood| stood.times.last().map(|(_, end)| *end));
        match last {
            Some(Stood { item, .. }) if self.trashed(&item) => Found::Trashed(item),
            Some(Stood { item, .. }) => Found::Moved(item),
            None => Found::Nobody,
        }
    }

    /// Every item that ever stood at exactly this address. `None` if there is too much to look at.
    ///
    /// It goes down over all that ever stood in each part, and keeps only the times at which all parts fit. Reading
    /// part by part is wrong: if `teas` became `drinks` and there is a new `teas`, `teas/green` would end below the new one.
    pub fn stood(&self, address: &Key) -> Option<Vec<Stood>> {
        self.search(address, false)
    }

    /// The same, also for the time that an item had this address in the trash.
    fn search(&self, address: &Key, with_trash: bool) -> Option<Vec<Stood>> {
        let mut looked = 0;
        let mut front = vec![(None, vec![(CommitId(0), self.at)])];
        for name in parts(address) {
            let mut next = Vec::new();
            for (parent, times) in front {
                for item in
                    self.tree.ever.get(&parent).and_then(|names| names.get(&name)).into_iter().flatten()
                {
                    let spots = self.tree.items[item].upto(self.at);
                    looked += spots.len() + times.len();
                    if looked > MOST {
                        return None;
                    }
                    let ends = spots.iter().skip(1).map(|(next, _)| CommitId(next.0 - 1)).chain([self.at]);
                    let own = spots.iter().zip(ends);
                    let own = own.filter(|((_, spot), _)| {
                        (with_trash || !spot.trashed) && spot.parent == parent && spot.name == name
                    });
                    let own = own.map(|((begin, _), end)| (*begin, end)).collect::<Vec<_>>();
                    let both = shared(&times, &own);
                    if !both.is_empty() {
                        next.push((Some(item.clone()), both));
                    }
                }
            }
            front = next;
        }
        let mut stood: Vec<Stood> =
            front.into_iter().filter_map(|(item, times)| Some(Stood { item: item?, times })).collect();
        stood.sort_by_key(|stood| stood.times[0]);
        Some(stood)
    }

    /// The addresses in order, without the trash: at most `limit` that come after `after`, and only `scope` with
    /// everything below it. `keep` says which items count.
    pub fn list(
        &self,
        scope: Option<&Key>,
        after: Option<&Key>,
        limit: usize,
        keep: impl Fn(&FactId) -> bool,
    ) -> Vec<Key> {
        let mut found = Vec::new();
        let mut wanted =
            Wanted { after: after.map_or("", Key::as_str), limit, keep: &keep, found: &mut found };
        match scope {
            None => self.list_below(&None, "", &mut wanted),
            Some(scope) => {
                if let Some(item) = self.standing(scope) {
                    wanted.add(&item, scope.as_str());
                    self.list_below(&Some(item), &format!("{scope}/"), &mut wanted);
                }
            }
        }
        found
    }

    fn list_below(&self, parent: &Option<FactId>, prefix: &str, wanted: &mut Wanted<'_>) {
        let names = self.tree.ever.get(parent).into_iter().flatten();
        let mut all = Vec::new();
        for (name, ever) in names {
            let Some(item) = ever.iter().find(|item| self.stands(item, parent, name)) else { continue };
            // `a-b` comes after `a` and before `a/b`, so an item and what is below it are two lines of the order.
            all.push((format!("{prefix}{name}"), item));
            if self.tree.ever.contains_key(&Some(item.clone())) {
                all.push((format!("{prefix}{name}/"), item));
            }
        }
        all.sort();
        for (address, item) in all {
            if wanted.found.len() >= wanted.limit {
                return;
            }
            if !address.ends_with('/') {
                wanted.add(item, &address);
            } else if wanted.after < address.as_str() || wanted.after.starts_with(&address) {
                self.list_below(&Some(item.clone()), &address, wanted);
            }
        }
    }
}

struct Wanted<'a> {
    after: &'a str,
    limit: usize,
    keep: &'a dyn Fn(&FactId) -> bool,
    found: &'a mut Vec<Key>,
}

impl Wanted<'_> {
    fn add(&mut self, item: &FactId, address: &str) {
        if self.found.len() < self.limit && address > self.after && (self.keep)(item) {
            self.found.push(Key::known(address.into()));
        }
    }
}

fn parts(address: &Key) -> impl Iterator<Item = Key> + '_ {
    address.as_str().split('/').map(|part| Key::known(part.into()))
}

/// The last part of an address, which is the name of what stands there.
fn last(key: &Key) -> Key {
    Key::known(key.as_str().rsplit('/').next().unwrap_or_default().into())
}

/// The times that are in both lists.
fn shared(some: &[(CommitId, CommitId)], others: &[(CommitId, CommitId)]) -> Vec<(CommitId, CommitId)> {
    let mut both = Vec::new();
    for (begin, end) in some {
        let other = others.iter().map(|(first, last)| (*begin.max(first), *end.min(last)));
        both.extend(other.filter(|(first, last)| first <= last));
    }
    both.sort();
    both
}
