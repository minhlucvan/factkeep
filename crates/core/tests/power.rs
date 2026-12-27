//! When a yes counts in a place that agents work by, on random moves. A slow check remembers what the person saw.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::BTreeMap;

use factkeep_contract::tree::{Asked, Tree};
use factkeep_contract::{Author, Change, CommitId, FactId, Key, Timestamp};
use factkeep_core::{has_power, needs_yes, yes_counts};

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn commit(tree: &mut Tree, changes: &[Change]) -> bool {
    let next = tree.last().0 + 1;
    let asked = Asked { changes, writes: &[], still: &[] };
    let time = Timestamp::from_millis(i64::try_from(next).unwrap()).unwrap();
    let Ok(planned) = tree.plan(&asked, CommitId(next), time, &Author::default()) else { return false };
    tree.take(&planned.entries).unwrap();
    true
}

fn go(from: &str, to: &str) -> Change {
    Change::Move { from: key(from), to: key(to) }
}

fn make(at: &str) -> Change {
    Change::Make { at: key(at), anew: true }
}

/// Whether a yes from this commit counts for the item where it stands now.
fn counts(tree: &Tree, item: &FactId, yes: CommitId) -> bool {
    let now = tree.now();
    yes_counts(&now.address(item).unwrap(), &now.since(item), item.commit(), yes)
}

/// The items from a place that gives power down to another item, each with its name.
type Line = Vec<(FactId, Key)>;

/// The names and the items from the highest place that gives power down to an item. Written apart from the code.
fn seen(tree: &Tree, item: &FactId) -> Option<Line> {
    let mut line: Line =
        tree.now().line(item).map(|(item, spot)| (item.clone(), spot.name.clone())).collect();
    line.reverse();
    let gives = |place: usize| {
        let (name, is_last) = (line[place].1.as_str(), place + 1 == line.len());
        match name {
            "handbook" | "agents" => place == 0,
            "types" => place == 0 && !is_last,
            "playbooks" | "tips" | "plugins" => !is_last,
            "how-we-work" => is_last,
            _ => false,
        }
    };
    let highest = (0..line.len()).find(|place| gives(*place))?;
    Some(line.split_off(highest))
}

/// Scenario: artifact-reviews: A page with rules below it moves
#[test]
fn a_yes_never_counts_for_what_nobody_saw() {
    let names =
        ["handbook", "agents", "types", "playbooks", "tips", "how-we-work", "sales", "shop", "a", "b"];
    let mut seed = 11_u64;
    let mut roll = |below: usize| {
        seed = seed.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
        usize::try_from(seed >> 33).unwrap() % below
    };
    let (mut asked, mut wrong, mut for_nothing) = (0, 0, 0);
    for _ in 0..150 {
        let mut tree = Tree::default();
        // What each person said yes to: when, and what stood there then.
        let mut said: BTreeMap<FactId, (CommitId, Option<Line>)> = BTreeMap::new();
        for _ in 0..120 {
            let all = tree.now().list(None, None, usize::MAX, |_| true);
            let name = names[roll(names.len())];
            let to = match all.get(roll(all.len() + 1)) {
                Some(above) => format!("{above}/{name}"),
                None => name.into(),
            };
            if all.is_empty() || roll(10) < 3 {
                commit(&mut tree, &[make(&to)]);
            } else if roll(10) < 6 {
                commit(&mut tree, &[Change::Move { from: all[roll(all.len())].clone(), to: key(&to) }]);
            } else {
                // Another commit stores the yes, so nothing moves in it.
                let other = format!("other-{}", tree.last().0);
                commit(&mut tree, &[make(&other)]);
                let item = tree.now().standing(&all[roll(all.len())]).unwrap();
                let now = seen(&tree, &item);
                said.insert(item, (tree.last(), now));
            }
            for (item, (when, then)) in &said {
                let Some(now) = seen(&tree, item) else {
                    assert!(counts(&tree, item, *when), "nothing asks for a yes in an ordinary place");
                    continue;
                };
                let same = then.as_ref().is_some_and(|then| then.ends_with(&now));
                let counts = counts(&tree, item, *when);
                asked += 1;
                wrong += usize::from(counts && !same);
                for_nothing += usize::from(same && !counts);
            }
        }
    }
    println!("{asked} questions, {wrong} yeses count for what nobody saw, {for_nothing} are asked for again");
    assert_eq!(wrong, 0);
    assert!(asked > 50_000, "{asked}");
    assert!(for_nothing * 20 < asked, "{for_nothing} of {asked} are asked for again for nothing");
}

/// Each row: an address, whether a move and the trash need the right to approve there, and whether it counts only with a
/// yes. Then each one goes into the places with power and comes out again.
/// Scenario: artifact-reviews: Views lie in a place with power
/// Scenario: artifact-reviews: A page moves among the types
#[test]
fn the_files_beside_a_page() {
    let rows = [
        ("types", false, false),
        ("types/product", true, true),
        ("types/product/notes", true, true),
        ("types/product/collection.views", true, false),
        ("types/collection.views", true, false),
        ("shop/types/product", false, false),
        ("shop/types/product/collection.views", false, false),
        ("handbook", true, true),
        ("handbook/collection.views", true, false),
        ("agents/writer", true, true),
        ("agents/writer/collection.views", true, false),
        ("teas", false, false),
        ("teas/collection.views", false, false),
        ("teas/collection.rules", true, false),
        ("handbook/collection.rules", true, true),
        ("types/product/collection.rules", true, true),
    ];
    for (address, power, needs) in rows {
        assert_eq!((has_power(&key(address)), needs_yes(&key(address))), (power, needs), "{address}");
        for place in ["types/one", "handbook/one", "agents/one", "sales/one", "shop/types/one"] {
            let mut tree = Tree::default();
            assert!(commit(&mut tree, &[make(address)]));
            let item = tree.now().standing(&key(address)).unwrap();
            let yes = CommitId(2);
            commit(&mut tree, &[make("said-yes")]);
            assert!(counts(&tree, &item, yes), "{address} where it was approved");
            // The page above goes, because these files never go alone.
            let top = address.rsplit_once('/').filter(|(_, name)| name.starts_with("collection."));
            let top = top.map_or(address, |(above, _)| above);
            if key(place).is_within(&key(top)) {
                continue;
            }
            assert!(commit(&mut tree, &[go(top, place)]));
            let there = tree.now().address(&item).unwrap();
            assert!(there.is_within(&key(place)));
            let gives = !place.starts_with("s");
            assert_eq!(needs_yes(&there), gives && !address.ends_with(".views"), "{there}");
            assert_eq!(counts(&tree, &item, yes), !needs_yes(&there), "{address} moved to {there}");
            assert!(commit(&mut tree, &[go(place, "teas-again")]));
            assert!(counts(&tree, &item, yes), "{address} came out again");
            assert!(commit(&mut tree, &[go("teas-again", place)]));
            assert_eq!(counts(&tree, &item, yes), !needs_yes(&there));
            assert!(counts(&tree, &item, CommitId(tree.last().0 + 1)), "a new yes at {there}");
        }
    }
}

/// A page may be stored together with the yes of the person who wrote it. One that comes from elsewhere may not.
#[test]
fn a_yes_in_the_same_commit_counts_only_for_a_new_page() {
    let mut tree = Tree::default();
    commit(&mut tree, &[make("handbook/new"), make("notes/old")]);
    let item = |tree: &Tree, name: &str| tree.now().standing(&key(name)).unwrap();
    assert!(counts(&tree, &item(&tree, "handbook/new"), CommitId(1)));
    commit(&mut tree, &[go("notes/old", "handbook/old"), go("handbook/new", "handbook/newer")]);
    for name in ["handbook/old", "handbook/newer"] {
        assert!(!counts(&tree, &item(&tree, name), CommitId(2)), "{name}");
        assert!(counts(&tree, &item(&tree, name), CommitId(3)), "{name}");
    }
}
