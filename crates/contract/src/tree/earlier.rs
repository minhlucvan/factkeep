//! Reads what a program before the tree wrote. No stored row and no Git history changes for it.
//!
//! There a page moved, or went into the trash, alone: what was below it stayed. So a page without words takes its place,
//! and what is below gets an entry with the same address.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::{DEEPEST, Entry, Spot, Then, Tree, last};
use crate::reserved::is_ours;
use crate::{Author, CommitId, Dependency, FactId, Key, Timestamp, Version};

/// One thing that a commit of an earlier program did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Did {
    /// It stored a version.
    Wrote {
        /// The address.
        key: Key,
        /// Whether its content had the mark `trashed`.
        trashed: bool,
    },
    /// It moved one page. If the same commit wrote its content too, that comes after this.
    Moved {
        /// The address it left.
        from: Key,
        /// Where it went.
        to: Key,
    },
}

/// Works out the entries of the commits of an earlier program, the oldest first.
#[derive(Clone, Debug, Default)]
pub struct Earlier {
    spots: HashMap<FactId, Spot>,
    below: HashMap<FactId, BTreeSet<FactId>>,
    live: HashMap<(Option<FactId>, Key), FactId>,
    /// The page with words at each address, also if it is in the trash.
    pages: HashMap<Key, FactId>,
    words: HashSet<FactId>,
}

/// One commit while it is worked out.
struct Commit {
    commit: CommitId,
    recorded_at: Timestamp,
    /// Where each item stood before, if this commit changed that.
    was: BTreeMap<FactId, Option<Spot>>,
}

impl Earlier {
    /// The page with words at an address, after the commits so far.
    pub fn item(&self, key: &Key) -> Option<&FactId> {
        self.pages.get(key)
    }

    /// The entries of the next commit, for [`Tree::take`]. There are none if it only wrote new versions.
    pub fn commit(
        &mut self,
        commit: CommitId,
        recorded_at: Timestamp,
        by: &Author,
        did: &[Did],
    ) -> Vec<Entry> {
        let mut now = Commit { commit, recorded_at, was: BTreeMap::new() };
        for did in did {
            match did {
                Did::Moved { from, to } if !is_ours(from) => {
                    let Some(item) = self.pages.remove(from) else { continue };
                    let trashed = self.spots[&item].trashed;
                    self.stay_behind(&mut now, &item);
                    // It has left before it arrives, so `a` can go to `a/b` and is not taken for the page above.
                    let gone = Spot { trashed: true, ..self.spots[&item].clone() };
                    self.put(&mut now, &item, gone);
                    self.settle(&mut now, &item, to, trashed);
                    self.pages.insert(to.clone(), item);
                }
                Did::Wrote { key, trashed } if !is_ours(key) => self.write(&mut now, key, *trashed),
                Did::Moved { .. } | Did::Wrote { .. } => {}
            }
        }
        self.tidy(&mut now);
        let entry = |(item, was): (FactId, Option<Spot>)| {
            let spot = self.spots.get(&item).filter(|spot| was.as_ref() != Some(*spot))?.clone();
            Some(Entry { item, shortcut: None, was, now: spot, commit, recorded_at, by: by.clone() })
        };
        now.was.into_iter().filter_map(entry).collect()
    }

    fn write(&mut self, now: &mut Commit, key: &Key, trashed: bool) {
        let item = if let Some(item) = self.pages.get(key) {
            item.clone()
        } else {
            // The first words of a page that stood there without any, or a new page.
            let parent = self.above(now, key);
            let standing = self.live.get(&(parent.clone(), last(key))).cloned();
            let item = standing.unwrap_or_else(|| self.add(now, key, parent));
            self.words.insert(item.clone());
            self.pages.insert(key.clone(), item.clone());
            item
        };
        if self.spots[&item].trashed != trashed {
            if trashed {
                self.stay_behind(now, &item);
            }
            self.settle(now, &item, key, trashed);
        }
    }

    /// Lets everything below an item stay where it is, below a page without words that takes its place.
    fn stay_behind(&mut self, now: &mut Commit, item: &FactId) {
        let below = self.below.get(item).cloned().unwrap_or_default();
        if below.is_empty() {
            return;
        }
        let key = self.address(item);
        let spot = self.spots[item].clone();
        self.put(now, item, Spot { trashed: true, ..spot.clone() });
        let other = self.add(now, &key, spot.parent);
        for one in below {
            let spot = Spot { parent: Some(other.clone()), ..self.spots[&one].clone() };
            self.put(now, &one, spot);
        }
    }

    /// Puts an item at an address. If a page without words stands there, it takes over what is below it.
    fn settle(&mut self, now: &mut Commit, item: &FactId, key: &Key, trashed: bool) {
        let spot = Spot { parent: self.above(now, key), name: last(key), trashed };
        let other =
            self.live.get(&(spot.parent.clone(), spot.name.clone())).filter(|other| *other != item).cloned();
        if let Some(other) = other.filter(|_| !trashed) {
            self.remove(now, &other);
            self.put(now, item, spot);
            // Asked only now, because the item itself can come from there.
            let below = self.below.get(&other).cloned().unwrap_or_default();
            for one in below {
                let spot = Spot { parent: Some(item.clone()), ..self.spots[&one].clone() };
                self.put(now, &one, spot);
            }
        } else {
            self.put(now, item, spot);
        }
    }

    /// Takes away the pages without words that have nothing below them any more, so that no list grows by them.
    fn tidy(&mut self, now: &mut Commit) {
        let above = now.was.values().flatten().filter_map(|spot| spot.parent.clone());
        let mut open: Vec<FactId> = above.chain(now.was.keys().cloned()).collect();
        while let Some(item) = open.pop() {
            let is_empty =
                self.below.get(&item).is_none_or(BTreeSet::is_empty) && !self.words.contains(&item);
            if let Some(spot) = self.spots.get(&item).filter(|spot| is_empty && !spot.trashed) {
                open.extend(spot.parent.clone());
                self.remove(now, &item);
            }
        }
    }

    /// Takes a page without words away. One that this commit made was never there.
    fn remove(&mut self, now: &mut Commit, item: &FactId) {
        let was = now.was.get(item).cloned().unwrap_or_else(|| self.spots.get(item).cloned());
        let Some(spot) = was else {
            self.forget(item);
            now.was.remove(item);
            return;
        };
        // It is thrown away where it stood before the commit: the page above it now can be one that goes away too.
        self.put(now, item, Spot { trashed: true, ..spot });
        // That one may be empty by this, so it is not counted there.
        if let Some(below) = self.spots[item].parent.as_ref().and_then(|parent| self.below.get_mut(parent)) {
            below.remove(item);
        }
    }

    fn forget(&mut self, item: &FactId) {
        let Some(spot) = self.spots.remove(item) else { return };
        if let Some(below) = spot.parent.as_ref().and_then(|parent| self.below.get_mut(parent)) {
            below.remove(item);
        }
        let place = (spot.parent, spot.name);
        if self.live.get(&place) == Some(item) {
            self.live.remove(&place);
        }
    }

    fn put(&mut self, now: &mut Commit, item: &FactId, spot: Spot) {
        now.was.entry(item.clone()).or_insert_with(|| self.spots.get(item).cloned());
        self.forget(item);
        if let Some(parent) = &spot.parent {
            self.below.entry(parent.clone()).or_default().insert(item.clone());
        }
        if !spot.trashed {
            self.live.insert((spot.parent.clone(), spot.name.clone()), item.clone());
        }
        self.spots.insert(item.clone(), spot);
    }

    fn add(&mut self, now: &mut Commit, key: &Key, parent: Option<FactId>) -> FactId {
        let mut item = FactId::begun(now.commit, now.recorded_at, key);
        let mut other = key.clone();
        for _ in 0..DEEPEST {
            if !self.spots.contains_key(&item) {
                break;
            }
            // A page began here in the same commit and went away again. No page has such an address, so no other id
            // changes by it.
            other = Key::known(format!("{}/{other}", FactId::SCOPE));
            item = FactId::begun(now.commit, now.recorded_at, &other);
        }
        self.put(now, &item, Spot { parent, name: last(key), trashed: false });
        item
    }

    fn above(&mut self, now: &mut Commit, key: &Key) -> Option<FactId> {
        let mut parent = None;
        for (end, _) in key.as_str().match_indices('/') {
            let part = Key::known(key.as_str()[..end].into());
            let standing = self.live.get(&(parent.clone(), last(&part))).cloned();
            parent = Some(standing.unwrap_or_else(|| self.add(now, &part, parent)));
        }
        parent
    }

    fn address(&self, item: &FactId) -> Key {
        let line = std::iter::successors(self.spots.get(item), |spot| self.spots.get(spot.parent.as_ref()?));
        let mut names: Vec<&str> = line.take(DEEPEST).map(|spot| spot.name.as_str()).collect();
        names.reverse();
        Key::known(names.join("/"))
    }
}

/// Which item a link means that names an address and a version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Meant {
    /// This one.
    One(FactId),
    /// Each of these had such a version there, the oldest first. Its author must say which one.
    Several(Vec<FactId>),
    /// None: nobody wrote this version there.
    Missing,
}

impl Tree {
    /// Whose a comment or a decision is that an earlier program stored below the address of its page.
    ///
    /// It is the page that this address meant at the commit that stored it, also one in the trash. A page without words
    /// had no comments then, so `has_words` says which items had a version by that commit.
    pub fn whose(
        &self,
        address: &Key,
        stored: CommitId,
        has_words: impl Fn(&FactId) -> bool,
    ) -> Option<FactId> {
        let stood = self.at(stored).search(address, true)?;
        let last = stood.into_iter().filter(|stood| has_words(&stood.item));
        last.max_by_key(|stood| stood.times.last().map(|(_, end)| *end)).map(|stood| stood.item)
    }
}

impl Then<'_> {
    /// Which item a link means. An id says it. Without one it is the item that had this version while it stood there.
    ///
    /// `written` gives the commit of a version. A version that an item got after it had left the address counts as
    /// missing there, so a link never changes its meaning when a new page takes the address.
    pub fn meant(&self, link: &Dependency, written: impl Fn(&FactId, Version) -> Option<CommitId>) -> Meant {
        let was_there =
            |item: &FactId, end: CommitId| written(item, link.version).is_some_and(|at| at <= end);
        if let Some(item) = FactId::at(&link.key) {
            return if was_there(&item, self.at) { Meant::One(item) } else { Meant::Missing };
        }
        let mut found: Vec<FactId> = Vec::new();
        for stood in self.search(&link.key, true).unwrap_or_default() {
            if stood.times.last().is_some_and(|(_, end)| was_there(&stood.item, *end)) {
                found.push(stood.item);
            }
        }
        match (found.pop(), found.is_empty()) {
            (None, _) => Meant::Missing,
            (Some(item), true) => Meant::One(item),
            (Some(item), false) => {
                found.push(item);
                Meant::Several(found)
            }
        }
    }
}
