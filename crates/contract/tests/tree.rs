//! The tree against a world without one, which keeps the whole address of every item and a picture of each commit. That
//! world is slow and easy to believe.
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a failure should stop the test")]

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::tree::{Asked, Found, Refused, Tree};
use factkeep_contract::{Author, Change, CommitId, Entry, FactId, Key, Spot, Still, Timestamp};

const SPACES: u64 = 200;
const STEPS: u64 = 120;

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn at(commit: u64) -> Timestamp {
    Timestamp::from_millis(1_798_000_000_000 + i64::try_from(commit).unwrap()).unwrap()
}

/// Numbers that look random and are the same in each run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, below: usize) -> usize {
        self.0 = self.0.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
        usize::try_from(self.0 >> 33).unwrap() % below
    }

    fn pick<'a, T>(&mut self, of: &'a [T]) -> &'a T {
        &of[self.roll(of.len())]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Thing {
    address: String,
    /// Everything above it and itself, the top first.
    line: Vec<FactId>,
    thrown_away: bool,
    shortcut: bool,
}

type Picture = BTreeMap<FactId, Thing>;

#[derive(Default)]
struct World {
    now: Picture,
    /// The picture after each commit. The first one is of commit 0.
    past: Vec<Picture>,
}

fn is_below(address: &str, top: &str) -> bool {
    address.strip_prefix(top).is_some_and(|rest| rest.starts_with('/'))
}

fn is_gone(picture: &Picture, thing: &Thing) -> bool {
    thing.line.iter().any(|id| picture[id].thrown_away)
}

fn who_stands(picture: &Picture, address: &str) -> Option<FactId> {
    let mut all = picture.iter().filter(|(_, thing)| thing.address == address && !is_gone(picture, thing));
    let one = all.next().map(|(id, _)| id.clone());
    assert!(all.next().is_none(), "two items at {address}");
    one
}

impl World {
    /// Who stood there last, up to a commit, and when that was.
    fn last(&self, address: &str, upto: usize) -> Option<(usize, FactId)> {
        (0..=upto).rev().find_map(|commit| Some((commit, who_stands(&self.past[commit], address)?)))
    }

    /// Makes what is missing above `address`. Gives the line of it, or `None` if that is refused.
    fn above(&mut self, address: &str, anew: bool, commit: u64) -> Option<Vec<FactId>> {
        let mut line = Vec::new();
        for (end, _) in address.match_indices('/') {
            let part = &address[..end];
            let id = match who_stands(&self.now, part) {
                Some(id) if self.now[&id].shortcut => return None,
                Some(id) => id,
                None if !anew && self.last(part, self.past.len() - 1).is_some() => return None,
                None => self.add(part, line.clone(), false, commit),
            };
            line.push(id);
        }
        Some(line)
    }

    fn add(&mut self, address: &str, mut line: Vec<FactId>, shortcut: bool, commit: u64) -> FactId {
        let id = FactId::begun(CommitId(commit), at(commit), &key(address));
        line.push(id.clone());
        let thing = Thing { address: address.into(), line, thrown_away: false, shortcut };
        assert!(self.now.insert(id.clone(), thing).is_none());
        id
    }

    /// Writes the new address into each item below, one by one.
    fn go(&mut self, id: &FactId, to: &str, line: &[FactId]) {
        let from = self.now[id].clone();
        for thing in self.now.values_mut().filter(|thing| thing.line.contains(id)) {
            thing.address = format!("{to}{}", &thing.address[from.address.len()..]);
            thing.line = line.iter().chain(&thing.line[from.line.len() - 1..]).cloned().collect();
        }
    }

    /// Whether the change is done. If not, nothing is left of it.
    fn change(&mut self, change: &Change, commit: u64) -> bool {
        let before = self.now.clone();
        let done = self.try_to(change, commit).is_some();
        if !done {
            self.now = before;
        }
        done
    }

    fn try_to(&mut self, change: &Change, commit: u64) -> Option<()> {
        match change {
            Change::Move { from, to } => {
                let id = who_stands(&self.now, from.as_str())?;
                let is_free = who_stands(&self.now, to.as_str()).is_none();
                if from == to || is_below(to.as_str(), from.as_str()) || !is_free {
                    return None;
                }
                let line = self.above(to.as_str(), false, commit)?;
                self.go(&id, to.as_str(), &line);
            }
            Change::Make { at, anew } => {
                let was_left = self.last(at.as_str(), self.past.len() - 1).is_some();
                if who_stands(&self.now, at.as_str()).is_some() || (was_left && !anew) {
                    return None;
                }
                let line = self.above(at.as_str(), *anew, commit)?;
                self.add(at.as_str(), line, false, commit);
            }
            Change::Shortcut { at, to, anew } => {
                let was_left = self.last(at.as_str(), self.past.len() - 1).is_some();
                let to = who_stands(&self.now, to.as_str())?;
                if who_stands(&self.now, at.as_str()).is_some()
                    || self.now[&to].shortcut
                    || (was_left && !anew)
                {
                    return None;
                }
                let line = self.above(at.as_str(), *anew, commit)?;
                self.add(at.as_str(), line, true, commit);
            }
            Change::Trash { at } => {
                let id = who_stands(&self.now, at.as_str())?;
                self.now.get_mut(&id).unwrap().thrown_away = true;
            }
            Change::BringBack { item, to } => {
                let thing = self.now.get(item).filter(|thing| thing.thrown_away)?.clone();
                if let Some(to) = to {
                    if who_stands(&self.now, to.as_str()).is_some() {
                        return None;
                    }
                    let line = self.above(to.as_str(), false, commit)?;
                    self.go(item, to.as_str(), &line);
                } else {
                    let above = &thing.line[..thing.line.len() - 1];
                    let is_in_the_way = who_stands(&self.now, &thing.address).is_some();
                    if is_in_the_way || above.iter().any(|id| self.now[id].thrown_away) {
                        return None;
                    }
                }
                self.now.get_mut(item).unwrap().thrown_away = false;
            }
        }
        Some(())
    }
}

/// A change that is often good and often not.
fn any_change(dice: &mut Dice, world: &World) -> Change {
    let names = ["a", "b", "c", "d", "a-b", "handbook"];
    let live: Vec<Key> = world
        .now
        .values()
        .filter(|thing| !is_gone(&world.now, thing))
        .map(|thing| key(&thing.address))
        .collect();
    let known: Vec<Key> =
        world.past.iter().flat_map(BTreeMap::values).map(|thing| key(&thing.address)).collect();
    let somewhere = |dice: &mut Dice, known: &[Key]| {
        let name = *dice.pick(&names);
        match dice.roll(3) {
            0 => key(name),
            _ if known.is_empty() => key(&format!("{name}/{}", dice.pick(&names))),
            _ => key(&format!("{}/{name}", dice.pick(known))),
        }
    };
    let there = |dice: &mut Dice| {
        if live.is_empty() || dice.roll(12) == 0 { key("d") } else { dice.pick(&live).clone() }
    };
    let good = if dice.roll(4) == 0 { &known } else { &live };
    match dice.roll(20) {
        0..=5 => Change::Make { at: somewhere(dice, good), anew: dice.roll(3) == 0 },
        6..=12 => Change::Move { from: there(dice), to: somewhere(dice, good) },
        13..=14 => Change::Shortcut { at: somewhere(dice, good), to: there(dice), anew: dice.roll(3) == 0 },
        15..=16 => Change::Trash { at: there(dice) },
        _ => {
            let gone: Vec<&FactId> =
                world.now.iter().filter(|(_, one)| one.thrown_away).map(|(id, _)| id).collect();
            if gone.is_empty() {
                return Change::Make { at: somewhere(dice, good), anew: true };
            }
            let to = (dice.roll(3) == 0).then(|| somewhere(dice, good));
            Change::BringBack { item: (*dice.pick(&gone)).clone(), to }
        }
    }
}

fn plan(
    tree: &Tree,
    changes: &[Change],
    writes: &[(&str, bool)],
    commit: u64,
) -> Result<Vec<Entry>, Refused> {
    let writes: Vec<(Key, bool)> = writes.iter().map(|(name, anew)| (key(name), *anew)).collect();
    let asked = Asked { changes, writes: &writes, still: &[] };
    Ok(tree.plan(&asked, CommitId(commit), at(commit), &Author::default())?.entries)
}

fn compare(tree: &Tree, world: &World, commit: usize, whole: bool) {
    let (picture, then) = (&world.past[commit], tree.at(CommitId(commit as u64)));
    for (id, thing) in picture {
        assert_eq!(then.address(id).unwrap().as_str(), thing.address, "commit {commit}");
        assert_eq!(then.trashed(id), is_gone(picture, thing), "{} at commit {commit}", thing.address);
        assert_eq!(tree.shortcut(id).is_some(), thing.shortcut);
        assert_eq!(then.since(id).len(), thing.line.len());
    }
    for later in world.now.keys().filter(|id| !picture.contains_key(*id)) {
        assert_eq!(then.address(later), None, "a view of commit {commit} tells of a later item");
    }
    let live: BTreeMap<Key, FactId> = picture
        .iter()
        .filter(|(_, thing)| !is_gone(picture, thing))
        .map(|(id, thing)| (key(&thing.address), id.clone()))
        .collect();
    let all = then.list(None, None, usize::MAX, |_| true);
    assert_eq!(all, live.keys().cloned().collect::<Vec<_>>(), "the list of commit {commit}");
    if !whole {
        return;
    }
    // In parts, and below each address.
    for (index, one) in all.iter().enumerate() {
        assert_eq!(
            then.list(None, Some(one), 3, |_| true),
            all[index + 1..all.len().min(index + 4)],
            "after {one}"
        );
        let below: Vec<Key> = all.iter().filter(|other| other.is_within(one)).cloned().collect();
        assert_eq!(then.list(Some(one), None, usize::MAX, |_| true), below, "below {one}");
    }
    // Every address that anybody ever had.
    let ever: BTreeSet<&String> =
        world.past.iter().flat_map(|one| one.values().map(|thing| &thing.address)).collect();
    for address in ever {
        let right = match world.last(address, commit) {
            None => Found::Nobody,
            Some((when, id)) if when == commit => Found::Here(id),
            Some((_, id)) if is_gone(picture, &picture[&id]) => Found::Trashed(id),
            Some((_, id)) => Found::Moved(id),
        };
        assert_eq!(then.find(&key(address)), right, "{address} at commit {commit}");
    }
}

/// Scenario: tree: Two moves would make a circle
#[test]
fn it_says_the_same_as_a_world_without_a_tree() {
    let (mut done, mut refused, mut old) = (0, 0, 0);
    for space in 0..SPACES {
        let (mut dice, mut tree, mut world) = (Dice(space * 7_919 + 1), Tree::default(), World::default());
        world.past.push(Picture::new());
        let mut log = Vec::new();
        for _ in 0..STEPS {
            let change = any_change(&mut dice, &world);
            let commit = world.past.len() as u64;
            let good = world.change(&change, commit);
            let entries = plan(&tree, std::slice::from_ref(&change), &[], commit);
            assert_eq!(entries.is_ok(), good, "space {space}, commit {commit}: {change:?}: {entries:?}");
            let Ok(entries) = entries else {
                refused += 1;
                continue;
            };
            done += 1;
            let moved = tree.take(&entries).unwrap();
            let before = world.past.last().unwrap().clone();
            world.past.push(world.now.clone());
            for (entry, steps) in entries.iter().zip(moved) {
                assert_eq!(
                    steps.was.map(String::from),
                    before.get(&entry.item).map(|one| one.address.clone())
                );
                assert_eq!(steps.now.as_str(), world.now[&entry.item].address);
            }
            log.extend(entries);
            compare(&tree, &world, world.past.len() - 1, false);
        }
        for commit in 0..world.past.len() {
            compare(&tree, &world, commit, commit % 10 == 0 || commit + 1 == world.past.len());
        }
        old += world.past.len();
        // One built anew from the list, all at once, gives the same.
        let mut again = Tree::default();
        again.take(&log).unwrap();
        compare(&again, &world, world.past.len() - 1, true);
        assert_eq!(again, tree);
    }
    println!("{done} changes done, {refused} refused, {old} pictures of the past compared");
    assert!(done > 5_000 && refused > 3_000, "{done} done, {refused} refused: the changes say too little");
}

/// Takes one commit, and gives the items with their addresses.
fn commit(tree: &mut Tree, changes: &[Change], writes: &[(&str, bool)]) -> Vec<Entry> {
    let entries = plan(tree, changes, writes, tree.last().0 + 1).unwrap();
    tree.take(&entries).unwrap();
    entries
}

fn go(from: &str, to: &str) -> Change {
    Change::Move { from: key(from), to: key(to) }
}

fn trash(at: &str) -> Change {
    Change::Trash { at: key(at) }
}

fn standing(tree: &Tree, name: &str) -> FactId {
    tree.now().standing(&key(name)).unwrap_or_else(|| panic!("nothing stands at {name}"))
}

fn names(tree: &Tree) -> Vec<String> {
    tree.now().list(None, None, usize::MAX, |_| true).into_iter().map(String::from).collect()
}

/// Scenario: tree: A page holds pages
#[test]
fn a_move_is_one_entry_however_much_is_below() {
    let mut tree = Tree::default();
    let pages: Vec<String> = (0..10_000).map(|number| format!("teas/{number}")).collect();
    let writes: Vec<(&str, bool)> = pages.iter().map(|name| (name.as_str(), false)).collect();
    assert_eq!(commit(&mut tree, &[], &writes).len(), 10_001);
    let one = standing(&tree, "teas/77");
    assert_eq!(commit(&mut tree, &[go("teas", "drinks")], &[]).len(), 1);
    assert_eq!(standing(&tree, "drinks/77"), one);
    assert_eq!(tree.now().since(&one), [CommitId(2), CommitId(1)]);
}

/// Scenario: tree: Two items trade their names
#[test]
fn two_items_trade_their_names() {
    let mut tree = Tree::default();
    commit(&mut tree, &[], &[("a/x", false), ("b/y", false)]);
    let (a, b) = (standing(&tree, "a"), standing(&tree, "b"));
    assert_eq!(commit(&mut tree, &[go("a", "b"), go("b", "a")], &[]).len(), 2);
    assert_eq!((standing(&tree, "b"), standing(&tree, "a")), (a, b));
    assert_eq!(names(&tree), ["a", "a/y", "b", "b/x"]);
}

/// Scenario: tree: One commit moves and writes
#[test]
fn one_commit_moves_and_writes() {
    let mut tree = Tree::default();
    commit(&mut tree, &[], &[("teas/green", false)]);
    let (teas, green) = (standing(&tree, "teas"), standing(&tree, "teas/green"));
    // An existing page is named as it stood before.
    let writes = [("teas/list", false), ("drinks/red", false), ("teas/green", false)];
    commit(&mut tree, &[go("teas", "drinks")], &writes);
    assert_eq!(names(&tree), ["drinks", "drinks/green", "drinks/red", "teas", "teas/list"]);
    assert_eq!((standing(&tree, "drinks"), standing(&tree, "drinks/green")), (teas.clone(), green));
    assert_ne!(standing(&tree, "teas"), teas);
}

/// Scenario: store: One commit moves a page and the one above it
#[test]
fn a_commit_never_names_an_address_where_a_page_never_stood() {
    let mut tree = Tree::default();
    commit(&mut tree, &[], &[("teas", false), ("page", false)]);
    let both = [go("teas", "drinks"), go("page", "drinks/page")];
    let entries = plan(&tree, &both, &[], 2).unwrap();
    let mut steps: Vec<(String, String)> = Vec::new();
    for step in tree.take(&entries).unwrap() {
        steps.push((step.was.unwrap().into(), step.now.into()));
    }
    steps.sort();
    assert_eq!(steps, [("page".into(), "drinks/page".into()), ("teas".into(), "drinks".into())]);
}

/// Scenario: identity: A slow save meets a page that moved
#[test]
fn a_slow_save_brings_nothing_back() {
    let mut tree = Tree::default();
    commit(&mut tree, &[], &[("teas/green", false), ("milk", false)]);
    commit(&mut tree, &[go("teas", "drinks"), trash("milk")], &[]);
    let refused = plan(&tree, &[], &[("teas/red", false)], 3).unwrap_err();
    assert_eq!(refused, Refused::Left { from: key("teas/red"), to: key("drinks/red") });
    let refused = plan(&tree, &[], &[("teas/green", false)], 3).unwrap_err();
    assert_eq!(refused, Refused::Left { from: key("teas/green"), to: key("drinks/green") });
    let refused = plan(&tree, &[go("drinks/green", "teas/green")], &[], 3).unwrap_err();
    assert_eq!(refused, Refused::Left { from: key("teas/green"), to: key("drinks/green") });
    for name in ["milk", "milk/oat"] {
        assert_eq!(plan(&tree, &[], &[(name, false)], 3), Err(Refused::InTrash(key("milk"))), "{name}");
    }
    commit(&mut tree, &[], &[("teas/red", true), ("milk", true)]);
    assert_eq!(names(&tree), ["drinks", "drinks/green", "milk", "teas", "teas/red"]);
    // The old address still means the page that left it.
    assert_eq!(tree.now().find(&key("teas/green")), Found::Moved(standing(&tree, "drinks/green")));
}

#[test]
fn nothing_goes_into_itself_also_not_in_two_steps_of_one_commit() {
    let mut tree = Tree::default();
    commit(&mut tree, &[], &[("a/x", false), ("b/y", false)]);
    for changes in [vec![go("a", "a/z")], vec![go("a", "a/x/a")], vec![go("a", "b/a"), go("b", "a/b")]] {
        assert!(matches!(plan(&tree, &changes, &[], 2), Err(Refused::Wrong { .. })), "{changes:?}");
    }
    // It is something else if the author asks for a new page above it.
    let anew = Change::Make { at: key("a"), anew: true };
    commit(&mut tree, &[go("a", "a/old"), anew], &[]);
    assert_eq!(names(&tree), ["a", "a/old", "a/old/x", "b", "b/y"]);
}

/// Scenario: tree: An address below gets too long
#[test]
fn an_address_below_that_gets_too_long_is_named() {
    let mut tree = Tree::default();
    let long = format!("a/{}/{}/end", "b".repeat(240), "c".repeat(240));
    commit(&mut tree, &[], &[(&long, false), ("a/short", false)]);
    commit(&mut tree, &[go("a", "aaaa")], &[]);
    let refused = plan(&tree, &[go("aaaa", "a-much-longer-name")], &[], 3).unwrap_err();
    assert!(
        matches!(&refused, Refused::Long { start, length: 504 } if start.starts_with("a-much-longer-name/bbb")),
        "{refused:?}"
    );
}

/// Scenario: tree: A page went before the one above it
/// Scenario: tree: Its name was taken
#[test]
fn what_was_thrown_away_before_stays_there() {
    let mut tree = Tree::default();
    commit(&mut tree, &[], &[("teas/green", false), ("teas/red", false)]);
    let (teas, green) = (standing(&tree, "teas"), standing(&tree, "teas/green"));
    let back = |item: &FactId, to: Option<&str>| Change::BringBack { item: item.clone(), to: to.map(key) };
    commit(&mut tree, &[trash("teas/green")], &[]);
    commit(&mut tree, &[trash("teas")], &[]);
    assert!(names(&tree).is_empty());
    assert!(matches!(plan(&tree, &[back(&green, None)], &[], 4), Err(Refused::InTrash(_))));
    let red = tree.now().find(&key("teas/red"));
    let Found::Trashed(red) = red else { panic!("{red:?}") };
    // Its own mark is not set, so there is nothing to take away.
    assert!(matches!(plan(&tree, &[back(&red, None)], &[], 4), Err(Refused::Wrong { .. })));
    commit(&mut tree, &[back(&teas, None)], &[]);
    assert_eq!(names(&tree), ["teas", "teas/red"]);
    commit(&mut tree, &[], &[("teas/green", true)]);
    assert_eq!(plan(&tree, &[back(&green, None)], &[], 6), Err(Refused::Taken(key("teas/green"))));
    commit(&mut tree, &[back(&green, Some("teas/old"))], &[]);
    assert_eq!(standing(&tree, "teas/old"), green);
}

/// Scenario: tree: A shortcut to a page above it
/// Scenario: tree: Someone writes through a shortcut
#[test]
fn nothing_leads_through_a_shortcut() {
    let mut tree = Tree::default();
    let there = Change::Shortcut { at: key("teas/green/up"), to: key("teas"), anew: false };
    commit(&mut tree, &[], &[("teas/green", false)]);
    commit(&mut tree, &[there], &[]);
    assert_eq!(names(&tree), ["teas", "teas/green", "teas/green/up"]);
    assert_eq!(tree.shortcut(&standing(&tree, "teas/green/up")), Some(&standing(&tree, "teas")));
    let through = key("teas/green/up/green");
    assert_eq!(tree.now().find(&through), Found::Nobody);
    for name in ["teas/green/up/green", "teas/green/up"] {
        assert!(matches!(plan(&tree, &[], &[(name, false)], 3), Err(Refused::Wrong { .. })), "{name}");
    }
    let again = Change::Shortcut { at: key("x"), to: key("teas/green/up"), anew: false };
    assert!(matches!(plan(&tree, &[again], &[], 3), Err(Refused::Wrong { .. })));
    // Nor does one make the page that it leads to.
    let nothing = Change::Shortcut { at: key("d/up"), to: key("d"), anew: false };
    assert_eq!(plan(&tree, &[nothing], &[], 3), Err(Refused::Nobody(key("d"))));
}

/// A page can leave a shortcut behind, and one commit can make a page and a shortcut to it.
#[test]
fn a_shortcut_takes_the_place_that_a_page_leaves() {
    let mut tree = Tree::default();
    commit(&mut tree, &[], &[("plan", false)]);
    let plan = standing(&tree, "plan");
    let shortcut = |at: &str, to: &str| Change::Shortcut { at: key(at), to: key(to), anew: false };
    commit(
        &mut tree,
        &[go("plan", "old/plan"), shortcut("plan", "plan"), shortcut("a", "new/page")],
        &[("new/page", false)],
    );
    assert_eq!(names(&tree), ["a", "new", "new/page", "old", "old/plan", "plan"]);
    assert_eq!(tree.shortcut(&standing(&tree, "plan")), Some(&plan));
    assert_eq!(tree.shortcut(&standing(&tree, "a")), Some(&standing(&tree, "new/page")));
}

/// Scenario: tree: A page above moves while someone writes
#[test]
fn what_was_checked_must_still_stand_there() {
    let mut tree = Tree::default();
    commit(&mut tree, &[], &[("drafts/page", false), ("other", false)]);
    let still = |tree: &Tree, name: &str, since: u64| {
        let still = [Still { key: key(name), since: CommitId(since) }];
        let asked = Asked { changes: &[], writes: &[], still: &still };
        let commit = tree.last().0 + 1;
        tree.plan(&asked, CommitId(commit), at(commit), &Author::default()).map(|_| ())
    };
    commit(&mut tree, &[go("other", "elsewhere")], &[]);
    for name in ["drafts", "drafts/page", "drafts/new", "new"] {
        assert_eq!(still(&tree, name, 1), Ok(()), "{name}");
    }
    let id = standing(&tree, "drafts/page").address();
    commit(&mut tree, &[go("drafts", "handbook")], &[]);
    for name in ["drafts", "drafts/page", "drafts/new", "handbook/page", id.as_str()] {
        assert_eq!(
            still(&tree, name, 2),
            Err(Refused::MovedSince { key: key(name), since: CommitId(2) }),
            "{name}"
        );
    }
    assert_eq!(still(&tree, "handbook/page", 3), Ok(()));
    assert_eq!(still(&tree, id.as_str(), 3), Ok(()));
    // Away and back is a move too: in between, its yes or its rights were others.
    commit(&mut tree, &[go("handbook", "drafts")], &[]);
    assert!(still(&tree, "drafts/page", 2).is_err());
    // A page that somebody made in the meantime at the place that was free.
    commit(&mut tree, &[], &[("new", false)]);
    assert!(still(&tree, "new/page", 4).is_err());
}

/// A reader takes them from a server, and a wrong one must not hang it or name two pages with one address.
#[test]
fn entries_that_do_not_fit_are_refused_and_change_nothing() {
    let mut tree = Tree::default();
    let made = commit(&mut tree, &[], &[("a/x", false), ("b", false)]);
    let entry = |name: &str| made.iter().find(|entry| entry.now.name == key(name)).unwrap().clone();
    let (a, x, b) = (entry("a"), entry("x"), entry("b"));
    let next = |of: &Entry, change: &dyn Fn(&mut Entry)| {
        let mut one = Entry { was: Some(of.now.clone()), commit: CommitId(2), ..of.clone() };
        change(&mut one);
        one
    };
    let stranger = FactId::begun(CommitId(9), at(9), &key("z"));
    let before = tree.clone();
    for (what, wrong) in [
        ("a circle", vec![next(&a, &|one| one.now.parent = Some(x.item.clone()))]),
        ("two at one address", vec![next(&b, &|one| one.now.name = key("a"))]),
        ("an unknown page above", vec![next(&b, &|one| one.now.parent = Some(stranger.clone()))]),
        ("a name with two parts", vec![next(&b, &|one| one.now.name = key("c/d"))]),
        ("an old commit", vec![next(&b, &|one| (one.commit, one.now.name) = (CommitId(1), key("c")))]),
        ("another place before", vec![next(&b, &|one| one.was = None)]),
        (
            "one item twice",
            vec![next(&b, &|one| one.now.name = key("c")), next(&b, &|one| one.now.name = key("d"))],
        ),
        ("a page that becomes a shortcut", vec![next(&b, &|one| one.shortcut = Some(a.item.clone()))]),
    ] {
        assert!(tree.take(&wrong).is_err(), "{what}");
        assert_eq!(tree, before, "{what}");
    }
}

/// A store that was damaged by hand can say anything. The answer is an error, and no loop that eats all memory.
#[test]
fn a_way_up_that_does_not_end_is_refused() {
    let mut tree = Tree::default();
    let mut parent: Option<FactId> = None;
    let entry = |parent: Option<FactId>, commit: u64| Entry {
        item: FactId::begun(CommitId(commit), at(commit), &key("a")),
        shortcut: None,
        was: None,
        now: Spot { parent, name: key("a"), trashed: false },
        commit: CommitId(commit),
        recorded_at: at(commit),
        by: Author::default(),
    };
    for commit in 1..=1_000 {
        let next = entry(parent, commit);
        parent = Some(next.item.clone());
        tree.take(&[next]).unwrap();
    }
    assert!(tree.now().address(parent.as_ref().unwrap()).is_some());
    let before = tree.clone();
    assert!(tree.take(&[entry(parent, 1_001)]).is_err());
    assert_eq!(tree, before);
}
