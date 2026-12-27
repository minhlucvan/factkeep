//! What a program before the tree wrote, read as entries. There a page moved or went into the trash alone, and what was
//! below it stayed.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::tree::{Did, Earlier, Meant, Tree};
use factkeep_contract::{Author, CommitId, Dependency, FactId, Key, Timestamp, Version};

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn wrote(at: &str, trashed: bool) -> Did {
    Did::Wrote { key: key(at), trashed }
}

fn moved(from: &str, to: &str) -> Did {
    Did::Moved { from: key(from), to: key(to) }
}

/// A store as it was, with the versions of each item.
#[derive(Default)]
struct Store {
    earlier: Earlier,
    tree: Tree,
    entries: usize,
    commits: u64,
    /// The commit of each version, the oldest first. The number of a version is where it is, and the first of a new page
    /// at an old address comes after the last one there.
    versions: BTreeMap<FactId, Vec<(u64, u64)>>,
    standing: BTreeMap<Key, (FactId, bool)>,
    left: BTreeMap<Key, u64>,
}

impl Store {
    fn commit(&mut self, did: &[Did]) {
        self.commits += 1;
        let commit = self.commits;
        let time = Timestamp::from_millis(1_798_000_000_000 + i64::try_from(commit).unwrap()).unwrap();
        let entries = self.earlier.commit(CommitId(commit), time, &Author::default(), did);
        self.entries += entries.len();
        self.tree.take(&entries).unwrap_or_else(|problem| panic!("{problem}: {did:?}"));
        for one in did {
            match one {
                Did::Wrote { key, trashed } => {
                    let item = self.earlier.item(key).unwrap().clone();
                    let start = self.left.get(key).copied().unwrap_or(0);
                    let versions = self.versions.entry(item.clone()).or_default();
                    versions.push((versions.last().map_or(start, |(version, _)| *version) + 1, commit));
                    self.standing.insert(key.clone(), (item, *trashed));
                }
                Did::Moved { from, to } => {
                    let (item, trashed) = self.standing.remove(from).unwrap();
                    self.left.insert(from.clone(), self.versions[&item].last().unwrap().0);
                    assert_eq!(self.earlier.item(to), Some(&item), "a page that moves keeps its id");
                    self.standing.insert(to.clone(), (item, trashed));
                }
            }
        }
    }

    fn written(&self, item: &FactId, version: Version) -> Option<CommitId> {
        self.versions
            .get(item)?
            .iter()
            .find(|(number, _)| *number == version.0)
            .map(|(_, commit)| CommitId(*commit))
    }

    fn whose(&self, at: &str, commit: u64) -> Option<FactId> {
        let has_words =
            |item: &FactId| self.versions.get(item).is_some_and(|versions| versions[0].1 <= commit);
        self.tree.whose(&key(at), CommitId(commit), has_words)
    }

    fn meant(&self, at: &str, version: u64) -> Meant {
        let link = Dependency { key: key(at), version: Version(version) };
        self.tree.now().meant(&link, |item, version| self.written(item, version))
    }

    fn check(&self) {
        let now = self.tree.now();
        let mut live = BTreeSet::new();
        for (key, (item, trashed)) in &self.standing {
            assert_eq!(now.address(item).as_ref(), Some(key));
            assert_eq!(now.trashed(item), *trashed, "{key}");
            if !trashed {
                live.insert(key.clone());
            }
        }
        let with_words = now.list(None, None, usize::MAX, |item| self.versions.contains_key(item));
        assert_eq!(with_words, live.into_iter().collect::<Vec<_>>());
        // A page without words is there only for what is below it.
        for empty in now.list(None, None, usize::MAX, |item| !self.versions.contains_key(item)) {
            let holds = self.standing.keys().any(|key| *key != empty && key.is_within(&empty));
            assert!(holds, "{empty} is there and has neither words nor anything below it");
        }
    }
}

/// Scenario: identity: Facts were written before ids existed
#[test]
fn what_was_below_a_page_stays_where_it_was() {
    let mut store = Store::default();
    store.commit(&[wrote("plan", false), wrote("plan/costs", false), wrote("old/plan/notes", false)]);
    let ids: Vec<FactId> = ["plan", "plan/costs", "old/plan/notes"]
        .map(|name| store.earlier.item(&key(name)).unwrap().clone())
        .into();
    store.commit(&[moved("plan", "old/plan")]);
    store.check();
    store.commit(&[wrote("plan/costs", true)]);
    store.check();
    store.commit(&[wrote("old/plan", true)]);
    store.check();
    store.commit(&[wrote("old/plan", false), wrote("plan/costs", false)]);
    store.check();
    for (name, id) in ["old/plan", "plan/costs", "old/plan/notes"].into_iter().zip(ids) {
        assert_eq!(store.earlier.item(&key(name)), Some(&id), "{name}");
    }
}

/// Scenario: identity: A page is read by its id
#[test]
fn an_old_comment_stays_with_its_page_when_a_new_one_stands_there() {
    let mut store = Store::default();
    store.commit(&[wrote("plan", false), wrote("plan/costs", false)]);
    let first = store.earlier.item(&key("plan")).unwrap().clone();
    store.commit(&[moved("plan", "archive/plan")]);
    store.commit(&[wrote("plan", false)]);
    let second = store.earlier.item(&key("plan")).unwrap().clone();
    assert_ne!(first, second);
    // Said before the move, at the new address after it, and at the old one while nobody had written there again. In
    // that time a page without words stood there, for `plan/costs`.
    for (at, commit, right) in
        [("plan", 1, &first), ("archive/plan", 2, &first), ("plan", 2, &first), ("plan", 3, &second)]
    {
        assert_eq!(store.whose(at, commit).as_ref(), Some(right), "{at} at commit {commit}");
    }
    assert_eq!(store.whose("plan/costs/x", 3), None);
    // Said about a page in the trash.
    store.commit(&[wrote("plan", true)]);
    store.commit(&[wrote("other", false)]);
    assert_eq!(store.whose("plan", 5), Some(second));
}

/// Scenario: identity: A new page takes the address
/// Scenario: identity: A version that nobody wrote there
/// Scenario: identity: A link could mean two pages
#[test]
fn a_link_without_an_id_means_the_page_that_had_the_version_there() {
    let mut store = Store::default();
    store.commit(&[wrote("plan", false)]);
    store.commit(&[wrote("plan", true)]);
    store.commit(&[wrote("plan", false)]);
    let first = store.earlier.item(&key("plan")).unwrap().clone();
    store.commit(&[moved("plan", "archive/plan")]);
    store.commit(&[wrote("archive/plan", true)]);
    assert_eq!(store.meant("plan", 4), Meant::Missing);
    store.commit(&[wrote("plan", false)]);
    let second = store.earlier.item(&key("plan")).unwrap().clone();
    let one = |id: &FactId| Meant::One(id.clone());
    assert_eq!(
        [1, 2, 3].map(|version| store.meant("plan", version)),
        [one(&first), one(&first), one(&first)]
    );
    assert_eq!(store.meant("plan", 4), one(&second));
    assert_eq!(store.meant("plan", 5), Meant::Missing);
    assert_eq!(store.meant("archive/plan", 2), one(&first));
    assert_eq!(store.meant("archive/plan", 4), one(&first));
    assert_eq!(store.meant(first.address().as_str(), 4), one(&first));
    assert_eq!(store.meant(first.address().as_str(), 9), Meant::Missing);
    // From now on versions start at 1 everywhere, so a link without an id can mean two.
    store.versions.insert(second.clone(), vec![(1, 6)]);
    assert_eq!(store.meant("plan", 1), Meant::Several(vec![first, second]));
}

/// Random moves, trash and writes of such a program.
#[test]
fn the_entries_say_what_the_store_said() {
    let names = ["a", "b", "a/b", "a/b/c", "a-b", "b/a", "b/a/c", "c/a/b", "c"];
    let mut seed = 7_u64;
    let mut roll = |below: usize| {
        seed = seed.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
        usize::try_from(seed >> 33).unwrap() % below
    };
    let mut entries = 0;
    for _ in 0..300 {
        let mut store = Store::default();
        for _ in 0..40 {
            let mut did: Vec<Did> = Vec::new();
            let mut used = BTreeSet::new();
            for _ in 0..=roll(3) {
                let name = names[roll(names.len())];
                let to = names[roll(names.len())];
                let is_there = store.standing.get(&key(name)).is_some_and(|(_, trashed)| !trashed);
                let is_free = !store.standing.contains_key(&key(to)) && !store.left.contains_key(&key(to));
                if roll(2) == 0 && is_there && is_free && !used.contains(name) && !used.contains(to) {
                    used.extend([name, to]);
                    did.push(moved(name, to));
                } else if used.insert(name) {
                    did.push(wrote(name, roll(4) == 0));
                }
            }
            store.commit(&did);
            store.check();
        }
        entries += store.entries;
    }
    println!("{entries} entries");
    assert!(entries > 5_000, "{entries} entries say too little");
}
